//! Running on the car's own screen. Until the iDrive plugin exists this program cannot see that reverse is engaged,
//! so it is for the parked car only: it always ends by itself, and at once when the car moves.

use crate::Options;
use crate::app::{App, Source};
use crate::canvas::{H, W};
use crate::layers;
use crate::sample::Sample;
use crate::state::{Mode, Screen};
use crate::wayland::Window;
use std::io::{self, BufRead, Write};
use std::sync::mpsc;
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
