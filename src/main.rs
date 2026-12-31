//! Our own dashboards for the BMW X1's screen. See README.md.

mod app;
mod canvas;
mod engine;
mod sample;
mod scene;
mod screens;
mod state;
mod theme;

#[cfg(target_os = "linux")]
mod car;
#[cfg(any(target_os = "linux", test))]
mod idrive;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod layers;
#[cfg(target_arch = "arm")]
mod plugin;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(not(target_os = "linux"))]
mod window;

use app::{App, Source};
use engine::Engine;
use sample::Sample;
use state::{Mode, Screen};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const HELP: &str = "\
Dashboards for the BMW X1's 1280 x 480 screen.

  bmw-dashboards                show the dashboards
      --screen NAME             home (default), drive, engine, warm-up, menu
      --mode NAME               comfort (default), sport, eco
      --effects on|off          off: the car on Home and its road stand still
      --engine ADDRESS          live values from the car's gateway, read only
      --sample NAME             invented values: driving (default), idle, cold, hot, no-data, or a speed in km/h
      --car FOLDER              pictures of the car (default: 'car' next to the program, then assets/car/x1)
      --seconds N               close after N seconds (in the car always, 60 if not given)
      --picture FILE            save one picture instead of showing anything
      --after SECONDS           ... taken this long after the start
  bmw-dashboards read           print live values, needs --engine
  bmw-dashboards screen-test    in the car, parked: does drawing work, and how fast?
  bmw-dashboards plugin FOLDER  in the car: write the entry for the iDrive menu there
  bmw-dashboards idrive         what that entry starts; reads iDrive's messages from its input
  bmw-dashboards --version

Keys in the window: left and right turn the knob, Enter presses it, Esc goes back.
  1 2 3 driving mode; D driving, I idle, C cold, H hot, N no data; up and down change the speed.
In the car, type a word and Enter instead: left, right, press, back, comfort, sport, eco, close.";

pub struct Options {
    command: String,
    screen: Screen,
    mode: Mode,
    effects: bool,
    engine: Option<IpAddr>,
    sample: Option<Sample>,
    car: Option<PathBuf>,
    pub seconds: Option<u64>,
    picture: Option<PathBuf>,
    after: f32,
    folder: Option<PathBuf>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options { command: String::new(), screen: Screen::Home, mode: Mode::Comfort, effects: true, engine: None, sample: None, car: None, seconds: None, picture: None, after: 0.0, folder: None };
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') && o.command.is_empty() {
            o.command = arg;
            continue;
        }
        if !arg.starts_with('-') && o.command == "plugin" && o.folder.is_none() {
            o.folder = Some(arg.into());
            continue;
        }
        if ["--help", "-h", "--version"].contains(&arg.as_str()) {
            o.command = arg.trim_start_matches('-').into();
            continue;
        }
        let value = args.next().ok_or(format!("{arg} needs a value"))?;
        let wrong = || format!("{arg} cannot be '{value}'");
        match arg.as_str() {
            "--screen" => {
                o.screen = match value.as_str() {
                    "home" => Screen::Home,
                    "drive" => Screen::Drive,
                    "engine" => Screen::Engine,
                    "warm-up" => Screen::WarmUp,
                    "menu" => Screen::Menu,
                    _ => return Err(wrong()),
                }
            }
            "--mode" => {
                o.mode = match value.as_str() {
                    "comfort" => Mode::Comfort,
                    "sport" => Mode::Sport,
                    "eco" => Mode::Eco,
                    _ => return Err(wrong()),
                }
            }
            "--effects" => {
                o.effects = match value.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(wrong()),
                }
            }
            "--sample" => {
                o.sample = Some(match value.as_str() {
                    "driving" => Sample::Driving,
                    "idle" => Sample::Idle,
                    "cold" => Sample::Cold,
                    "hot" => Sample::Hot,
                    "no-data" => Sample::NoData,
                    speed => Sample::Speed(speed.parse().ok().filter(|s| (0.0..=300.0).contains(s)).ok_or_else(wrong)?),
                })
            }
            "--engine" => o.engine = Some(value.parse().map_err(|_| wrong())?),
            "--seconds" => o.seconds = Some(value.parse().ok().filter(|s| *s > 0).ok_or_else(wrong)?),
            "--after" => o.after = value.parse().ok().filter(|s| (0.0..=600.0).contains(s)).ok_or_else(wrong)?,
            "--car" => o.car = Some(value.into()),
            "--picture" => o.picture = Some(value.into()),
            _ => return Err(format!("{arg} is unknown")),
        }
    }
    if o.engine.is_some() && o.sample.is_some() {
        return Err("--engine and --sample exclude each other".into());
    }
    Ok(o)
}

impl Options {
    fn app(&self) -> Result<App, String> {
        let source = match (self.engine, self.sample) {
            (Some(address), _) => Source::Engine(Engine::connect(SocketAddr::new(address, 6801))),
            (None, Some(sample)) => Source::Sample(sample),
            #[cfg(target_os = "linux")]
            (None, None) if self.command == "idrive" => Source::Engine(Engine::search()),
            // invented values on the car's own screen must be asked for by name
            (None, None) if cfg!(target_os = "linux") => return Err("say --engine ADDRESS for live values or --sample NAME for invented ones".into()),
            (None, None) => Source::Sample(Sample::Driving),
        };
        let beside = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("car")));
        let folder = self.car.clone().or_else(|| beside.into_iter().chain([PathBuf::from("assets/car/x1")]).find(|f| f.join("layout.txt").exists()));
        let mut app = App::new(source, self.mode, self.screen, folder.as_deref()).map_err(|e| format!("cannot load the car's pictures: {e}"))?;
        app.state.effects = self.effects;
        Ok(app)
    }
}

fn read(o: &Options) -> Result<(), String> {
    let address = o.engine.ok_or("read needs --engine ADDRESS")?;
    let engine = Engine::connect(SocketAddr::new(address, 6801));
    for _ in 0..o.seconds.unwrap_or(30) {
        std::thread::sleep(Duration::from_secs(1));
        println!("{:?}", engine.values());
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let o = options(std::env::args().skip(1))?;
    match o.command.as_str() {
        "help" | "h" => println!("{HELP}"),
        "version" => println!("{}", env!("CARGO_PKG_VERSION")),
        "read" => read(&o)?,
        #[cfg(target_os = "linux")]
        "screen-test" => car::test(&o).map_err(|e| e.to_string())?,
        #[cfg(target_os = "linux")]
        "idrive" => {
            car::close_idrives_files().map_err(|e| e.to_string())?;
            car::from_idrive(o.app()?).map_err(|e| e.to_string())?;
        }
        #[cfg(target_arch = "arm")]
        "plugin" => plugin::write(o.folder.as_deref().ok_or("plugin needs a FOLDER")?).map_err(|e| e.to_string())?,
        "" => {
            let mut app = o.app()?;
            if let Some(file) = &o.picture {
                return app::save(file, app.after(o.after)).map_err(|e| format!("cannot save {}: {e}", file.display()));
            }
            #[cfg(target_os = "linux")]
            car::run(app, o.seconds.unwrap_or(60)).map_err(|e| e.to_string())?;
            #[cfg(not(target_os = "linux"))]
            window::run(app, o.seconds).map_err(|e| e.to_string())?;
        }
        other => return Err(format!("'{other}' is not a command here")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}\n(--help shows how to use this program)");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Options, String> {
        options(line.split_whitespace().map(String::from))
    }

    #[test]
    fn reads_the_command_line() {
        let o = parse("--screen warm-up --mode eco --sample 87.5 --seconds 5").unwrap();
        assert!((o.screen, o.mode, o.sample, o.seconds) == (Screen::WarmUp, Mode::Eco, Some(Sample::Speed(87.5)), Some(5)));
        assert!(parse("read --engine 169.254.187.170").unwrap().engine.is_some());
        for wrong in ["--mode", "--mode fast", "--effects maybe", "--sample -4", "--sample NaN", "--seconds 0", "--engine here", "--engine 1.2.3.4 --sample idle", "--what 1"] {
            assert!(parse(wrong).is_err(), "{wrong}");
        }
    }
}
