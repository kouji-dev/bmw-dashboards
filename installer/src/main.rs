//! The installer: a window with one page (ui/) and the commands it can call.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod car;
mod releases;

use car::{Car, Look, Outcome, PICTURES, problem};
use releases::Release;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::{Mutex, mpsc};

/// Kept between starts. The password is not in here but in the system's own safe, see `safe`.
#[derive(Default, Serialize, Deserialize)]
struct Settings {
    /// the key each car showed at the first connection
    keys: BTreeMap<String, String>,
    pictures: Option<PathBuf>,
    /// the car whose password is in the safe
    #[serde(default)]
    saved: Option<String>,
}

#[derive(Default)]
struct App {
    car: Mutex<Option<Arc<Car>>>,
    /// one change in the car at a time
    job: Mutex<()>,
    releases: Mutex<Vec<Release>>,
    /// types words into the running dashboards
    knob: Mutex<Option<mpsc::Sender<&'static str>>>,
}

impl App {
    async fn car(&self) -> Outcome<Arc<Car>> {
        self.car.lock().await.clone().ok_or_else(|| problem("lost", "not connected"))
    }
    fn alone(&self) -> Outcome<tokio::sync::MutexGuard<'_, ()>> {
        self.job.try_lock().map_err(|_| problem("busy", ""))
    }
}

fn folder(app: &AppHandle) -> Outcome<PathBuf> {
    app.path().app_data_dir().map_err(|e| problem("disk", e))
}

fn settings(folder: &Path) -> Settings {
    std::fs::read(folder.join("settings.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

fn save(folder: &Path, settings: &Settings) -> Outcome<()> {
    let text = serde_json::to_vec_pretty(settings).map_err(|e| problem("disk", e))?;
    std::fs::create_dir_all(folder).and_then(|_| std::fs::write(folder.join("settings.json"), text)).map_err(|e| problem("disk", e))
}

/// Does something with the password's place in the system's safe. That can wait for the person to allow it.
async fn safe<T: Send + 'static>(work: impl FnOnce(keyring::Entry) -> keyring::Result<T> + Send + 'static) -> Outcome<T> {
    let work = || keyring::Entry::new("BMW Dashboards Installer", "root").and_then(work);
    tokio::task::spawn_blocking(work).await.map_err(|e| problem("internal", e))?.map_err(|e| problem("safe", e))
}

/// The car whose password is known. The password itself never goes to the page.
#[tauri::command]
fn saved(app: AppHandle) -> Outcome<Option<String>> {
    Ok(settings(&folder(&app)?).saved)
}

#[tauri::command]
async fn forget(app: AppHandle) -> Outcome<()> {
    let folder = folder(&app)?;
    safe(|entry| match entry.delete_credential() {
        Err(keyring::Error::NoEntry) => Ok(()),
        other => other,
    }).await?;
    save(&folder, &Settings { saved: None, ..settings(&folder) })
}

/// No `password`: the saved one, only for the car it belongs to. `trust`: the new key the person has agreed to.
#[tauri::command]
async fn connect(app: AppHandle, state: State<'_, App>, address: String, password: String, trust: Option<String>) -> Outcome<Look> {
    let (to, folder) = (car::address(&address)?, folder(&app)?);
    let mut settings = settings(&folder);
    let known = trust.or_else(|| settings.keys.get(&to.to_string()).cloned());
    let typed = !password.is_empty();
    let password = if !typed && settings.saved == Some(to.to_string()) { safe(|entry| entry.get_password()).await? } else { password };
    let car = Arc::new(Car::connect(to, &password, known).await?);
    let new = settings.keys.insert(to.to_string(), car.key.clone()).as_ref() != Some(&car.key);
    if typed {
        // a safe that refuses must not keep anyone from their car: then it is typed again next time
        settings.saved = safe(move |entry| entry.set_password(&password)).await.is_ok().then(|| to.to_string());
    }
    if new || typed {
        save(&folder, &settings)?;
    }
    let look = car.look().await?;
    *state.car.lock().await = Some(car);
    Ok(look)
}

#[tauri::command]
async fn disconnect(state: State<'_, App>) -> Outcome<()> {
    *state.knob.lock().await = None;
    *state.car.lock().await = None;
    Ok(())
}

#[tauri::command]
async fn look(state: State<'_, App>) -> Outcome<Look> {
    state.car().await?.look().await
}

#[derive(Serialize)]
struct Versions {
    list: Vec<Release>,
    why: Option<&'static str>,
}

#[tauri::command]
async fn versions(app: AppHandle, state: State<'_, App>) -> Outcome<Versions> {
    let folder = folder(&app)?;
    let (list, why) = tokio::task::spawn_blocking(move || releases::list(&folder)).await.map_err(|e| problem("internal", e))?;
    *state.releases.lock().await = list.clone();
    Ok(Versions { list, why })
}

#[tauri::command]
async fn download(app: AppHandle, state: State<'_, App>, version: String) -> Outcome<()> {
    let folder = folder(&app)?;
    let release = state.releases.lock().await.iter().find(|r| r.version.to_string() == version).cloned().ok_or_else(|| problem("internal", version))?;
    if release.here {
        return Ok(());
    }
    tokio::task::spawn_blocking(move || releases::download(&folder, &release)).await.map_err(|e| problem("internal", e))?
}

/// Lets the person pick a program for the car that is not a release.
#[tauri::command]
async fn choose_program() -> Option<PathBuf> {
    Some(rfd::AsyncFileDialog::new().set_title("The program for the car").pick_file().await?.path().into())
}

#[tauri::command]
fn pictures(app: AppHandle) -> Outcome<Option<PathBuf>> {
    Ok(settings(&folder(&app)?).pictures)
}

/// The folder with pictures of the person's own car. They go straight to their car and nowhere else.
#[tauri::command]
async fn choose_pictures(app: AppHandle) -> Outcome<Option<PathBuf>> {
    let folder = folder(&app)?;
    let mut settings = settings(&folder);
    if let Some(chosen) = rfd::AsyncFileDialog::new().set_title("Pictures of your car").pick_folder().await {
        own_pictures(chosen.path())?;
        settings.pictures = Some(chosen.path().into());
        save(&folder, &settings)?;
    }
    Ok(settings.pictures)
}

fn own_pictures(folder: &Path) -> Outcome<Vec<(String, Vec<u8>)>> {
    PICTURES.iter().map(|name| std::fs::read(folder.join(name)).map(|data| (name.to_string(), data)).map_err(|e| problem("pictures", format!("{name}: {e}")))).collect()
}

/// Brings a version (a release's number, or a file) into the car's memory and, if wanted, installs it.
#[tauri::command]
async fn put(app: AppHandle, state: State<'_, App>, version: Option<String>, file: Option<PathBuf>, install: bool) -> Outcome<String> {
    let _alone = state.alone()?;
    let (car, folder) = (state.car().await?, folder(&app)?);
    let path = match (version, file) {
        (Some(version), None) => releases::file(&folder, &semver::Version::parse(&version).map_err(|e| problem("internal", e))?),
        (None, Some(file)) => file,
        _ => return Err(problem("internal", "a version or a file")),
    };
    let program = std::fs::read(&path).map_err(|e| problem("disk", format!("{}: {e}", path.display())))?;
    // a 32-bit ARM program for Linux, so that a wrong file never leaves this computer
    if program.get(..5) != Some(b"\x7fELF\x01") || program.get(18..20) != Some(&[40, 0]) {
        return Err(problem("wrong-file", path.display()));
    }
    let pictures = settings(&folder).pictures.map(|p| own_pictures(&p)).transpose()?.unwrap_or_default();
    car.bring(&program, &pictures, |done| _ = app.emit("progress", done)).await?;
    if install { car.install().await } else { Ok("ready to try, until the car's screen restarts".into()) }
}

#[tauri::command]
async fn go_back(state: State<'_, App>) -> Outcome<String> {
    let _alone = state.alone()?;
    state.car().await?.go_back().await
}

#[tauri::command]
async fn remove(state: State<'_, App>) -> Outcome<String> {
    let _alone = state.alone()?;
    state.car().await?.remove().await
}

/// Starts the car's screen again, so that iDrive reads its menu.
#[tauri::command]
async fn restart(state: State<'_, App>) -> Outcome<()> {
    let _alone = state.alone()?;
    state.car().await?.restart().await?;
    *state.car.lock().await = None;
    Ok(())
}

#[tauri::command]
async fn notes(state: State<'_, App>) -> Outcome<String> {
    state.car().await?.notes().await
}

/// Runs the program in the car until it ends. `what`: show, screen-test or read.
#[tauri::command]
async fn open(app: AppHandle, state: State<'_, App>, what: String, screen: String, mode: String, values: String, gateway: String, seconds: u32) -> Outcome<()> {
    let arguments = match what.as_str() {
        "show" => car::arguments(&screen, &mode, &values, &gateway, seconds)?,
        "read" => format!("read --engine {} --seconds 10", car::gateway(&gateway)?),
        "screen-test" => "screen-test".into(),
        _ => return Err(problem("internal", what)),
    };
    let _alone = state.alone()?;
    let car = state.car().await?;
    let (say, words) = mpsc::channel(8);
    *state.knob.lock().await = Some(say);
    let result = car.open(&arguments, words, |line| _ = app.emit("line", line)).await;
    *state.knob.lock().await = None;
    match result? {
        0 => Ok(()),
        9 => Err(problem("nothing-there", "")),
        _ => Err(problem("ended", "")),
    }
}

#[tauri::command]
async fn knob(state: State<'_, App>, word: String) -> Outcome<()> {
    let word = ["left", "right", "press", "back", "comfort", "sport", "eco", "close"].into_iter().find(|w| *w == word).ok_or_else(|| problem("internal", word))?;
    if let Some(say) = state.knob.lock().await.as_ref() {
        _ = say.try_send(word);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_system_keeps_a_password() {
        let entry = || keyring::Entry::new("BMW Dashboards Installer test", "root").unwrap();
        entry().set_password("pässword").unwrap();
        let got = entry().get_password();
        entry().delete_credential().unwrap();
        assert_eq!(got.unwrap(), "pässword");
        assert!(matches!(entry().get_password(), Err(keyring::Error::NoEntry)));
    }

    #[test]
    fn settings_from_before_still_load() {
        let old: super::Settings = serde_json::from_str(r#"{"keys":{"169.254.1.0:22":"x"},"pictures":null}"#).unwrap();
        assert_eq!((old.keys.len(), old.saved), (1, None));
    }
}

fn main() {
    tauri::Builder::default()
        .manage(App::default())
        .invoke_handler(tauri::generate_handler![saved, forget, connect, disconnect, look, versions, download, choose_program, pictures, choose_pictures, put, go_back, remove, restart, notes, open, knob])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
