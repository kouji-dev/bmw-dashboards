//! Running on the car's own screen. Opened from iDrive (`from_idrive`), the plugin tells us when to get out of the way.
//! Opened over the cable (`run`) nobody tells us that reverse is engaged, so that is for the parked car only: it always
//! ends by itself, and at once when the car moves.

use crate::Options;
use crate::app::{App, Source};
use crate::canvas::{H, W};
use crate::idrive::Idrive;
use crate::layers;
use crate::sample::Sample;
use crate::state::{Mode, Screen};
use crate::wayland::Window;
use std::fs;
use std::io::{self, BufRead, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

/// Like println, but goes on when nobody is listening any more: a pulled cable must not stop us from tidying up.
macro_rules! say {
    ($($text:tt)*) => { _ = writeln!(io::stdout(), $($text)*) };
}

/// Ends the program even if it hangs somewhere; the window system then takes our picture off the screen.
fn end_after(limit: Duration) {
    thread::spawn(move || {
        thread::sleep(limit);
        say!("time is up, closing the hard way");
        std::process::exit(1);
    });
}

fn check() -> io::Result<()> {
    let size = layers::screen()?;
    if size != (W as u32, H as u32) {
        return Err(io::Error::other(format!("this screen is {} x {}, the dashboards are made for {W} x {H}", size.0, size.1)));
    }
    if layers::surfaces()?.contains(&layers::SURFACE) {
        return Err(io::Error::other("the dashboards are already open"));
    }
    Ok(())
}

pub fn run(mut app: App, seconds: u64) -> io::Result<()> {
    let limit = Duration::from_secs(seconds);
    end_after(limit + Duration::from_secs(5));
    check()?;
    let mut window = Window::open()?;
    let (hear, typed) = mpsc::channel();
    thread::spawn(move || {
        io::stdin().lock().lines().map_while(Result::ok).all(|line| hear.send(line).is_ok());
        _ = hear.send("close".into()); // the computer is gone, and nobody can close us any more
    });
    say!("showing");
    let (start, mut last) = (Instant::now(), Instant::now());
    // The installer types "here" every two seconds. SSH does not notice a pulled cable by itself, so once we have
    // heard it, silence means that nobody can close us any more. Without the installer only the time limit counts.
    let mut here: Option<Instant> = None;
    while start.elapsed() < limit {
        let go_on = typed.try_iter().all(|line| match line.trim() {
            "here" => {
                here = Some(Instant::now());
                true
            }
            word => app.state.typed(word),
        });
        if !go_on {
            break;
        }
        if here.is_some_and(|t| t.elapsed() > Duration::from_secs(10)) {
            say!("the computer is gone: closing");
            break;
        }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        let picture = app.frame(dt);
        match picture {
            Some(pixels) => window.show(pixels)?,
            None => window.rest()?,
        }
        if app.rolling() {
            say!("the car is moving: closing, the reversing camera must stay free");
            break;
        }
    }
    drop(window);
    say!("closed");
    Ok(())
}

/// iDrive's open files came with us when it started this program. They are not ours, and one that stays open here
/// could keep iDrive from starting again. Must run before anything else opens a file.
pub fn close_idrives_files() -> io::Result<()> {
    let open: Vec<i32> = fs::read_dir("/proc/self/fd")?.filter_map(|f| f.ok()?.file_name().to_str()?.parse().ok()).collect();
    for file in open.into_iter().filter(|f| *f > 2 && Path::new(&format!("/proc/self/fd/{f}")).exists()) {
        // SAFETY: nothing in this program has opened a file yet, so nobody here uses it
        drop(unsafe { OwnedFd::from_raw_fd(file) });
    }
    Ok(())
}

/// There while the driver has switched the effects off. In the folder of the menu entry's notes, which *Remove* deletes.
const EFFECTS_OFF: &str = "/var/local/data/BmwDashboards/effects-off";

/// Opened from the iDrive menu. Stays until the plugin hangs up, on the screen only while `Idrive::may_show` allows it.
pub fn from_idrive(mut app: App) -> io::Result<()> {
    // If anything below hangs, end: the window system then takes our picture off the reversing camera.
    static ALIVE: AtomicU32 = AtomicU32::new(0);
    thread::spawn(|| {
        let mut before = u32::MAX;
        loop {
            let now = ALIVE.load(Ordering::Relaxed);
            if now == before {
                say!("stuck: closing the hard way");
                std::process::exit(1);
            }
            before = now;
            thread::sleep(Duration::from_secs(3));
        }
    });
    check()?;
    let mut effects = !Path::new(EFFECTS_OFF).exists();
    app.state.effects = effects;
    let (hear, told) = mpsc::channel();
    thread::spawn(move || io::stdin().lock().lines().map_while(Result::ok).all(|line| hear.send(line).is_ok()));
    let (mut idrive, mut window, mut last, mut why) = (Idrive::default(), None, Instant::now(), Ok(()));
    let (start, mut failed) = (Instant::now(), 0);
    say!("effects {}", if effects { "on" } else { "off" });
    loop {
        ALIVE.fetch_add(1, Ordering::Relaxed);
        idrive.clock = start.elapsed().as_secs_f32();
        // out of sight there is nothing to do but listen
        let mut next = if window.is_some() { told.try_recv() } else {
            told.recv_timeout(Duration::from_millis(500)).map_err(|e| if e == RecvTimeoutError::Timeout { TryRecvError::Empty } else { TryRecvError::Disconnected })
        };
        while let Ok(line) = next {
            if !idrive.hear(&line, &mut app.state) {
                say!("closed by the driver");
                return Ok(());
            }
            if app.state.effects != effects {
                effects = app.state.effects;
                let kept = if effects { fs::remove_file(EFFECTS_OFF) } else { fs::write(EFFECTS_OFF, "") };
                say!("effects {}{}", if effects { "on" } else { "off" }, kept.map_or_else(|e| format!(", for this time only: {e}"), |_| String::new()));
            }
            next = told.try_recv();
        }
        if next == Err(TryRecvError::Disconnected) {
            say!("iDrive hung up");
            return Ok(());
        }
        app.told = idrive.values;
        let may = idrive.may_show();
        if may != why {
            say!("{}", may.err().unwrap_or("showing"));
            why = may;
        }
        if may.is_err() {
            window = None;
            continue;
        }
        if window.is_none() {
            app.forget();
            last = Instant::now();
        }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        let mut draw = || {
            let window = match &mut window {
                Some(window) => window,
                None => window.insert(Window::open()?),
            };
            match app.frame(dt) {
                Some(pixels) => window.show(pixels),
                None => window.rest(),
            }
        };
        // the window system can refuse for a moment while iDrive changes its screens: that must not close us
        match draw() {
            Ok(()) => failed = 0,
            Err(e) if failed < 5 => {
                failed += 1;
                say!("{e}: trying again");
                window = None; // and wait for half a second, see above
            }
            Err(e) => return Err(e),
        }
    }
}

/// Shows `draw`'s pictures for some seconds and says how fast that went.
fn measure(window: &mut Window, what: &str, seconds: f32, mut draw: impl FnMut(f32, &mut Window) -> io::Result<()>) -> io::Result<()> {
    let (start, mut last, mut drawing, mut n) = (Instant::now(), Instant::now(), Duration::ZERO, 0);
    while start.elapsed().as_secs_f32() < seconds {
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        draw(dt, window)?;
        drawing += last.elapsed();
        n += 1;
    }
    say!("{what}: {:.1} pictures a second, {:.1} ms each", n as f32 / start.elapsed().as_secs_f32(), drawing.as_secs_f32() * 1000.0 / n as f32);
    Ok(())
}

pub fn test(o: &Options) -> io::Result<()> {
    end_after(Duration::from_secs(60));
    check()?;
    let before = layers::surfaces()?;
    say!("on the layer: {before:x?}");
    let mut window = Window::open()?;
    for (_, name, version) in &window.globals {
        say!("offers {name} {version}");
    }

    let (mut pixels, mut x) = (vec![0; W * H], 0.0);
    measure(&mut window, "moving rectangle", 5.0, |dt, window| {
        x = (x + dt * 400.0) % (W - 200) as f32;
        for (y, row) in pixels.chunks_exact_mut(W).enumerate() {
            row.fill(0x06_0a_10);
            if (140..340).contains(&y) {
                row[x as usize..x as usize + 200].fill(0x3d_9b_ff);
            }
        }
        window.show(&pixels)
    })?;

    for (mode, name) in [(Mode::Comfort, "Home, Comfort at 130 km/h"), (Mode::Sport, "Home, Sport at 130 km/h")] {
        let folder = o.car.as_deref();
        let mut app = App::new(Source::Sample(Sample::Speed(130.0)), mode, Screen::Home, folder)?;
        let mut drawing = (Duration::ZERO, 0);
        measure(&mut window, name, 8.0, |dt, window| {
            let start = Instant::now();
            let picture = app.frame(dt);
            drawing = (drawing.0 + start.elapsed(), drawing.1 + 1);
            picture.map_or(Ok(()), |p| window.show(p))
        })?;
        say!("  of which {:.1} ms to draw", drawing.0.as_secs_f32() * 1000.0 / drawing.1 as f32);
    }

    drop(window);
    let after = layers::surfaces()?;
    say!("{}", if after == before { "the layer is as it was" } else { "ATTENTION: the layer changed" });
    Ok(())
}
