//! The preview on a computer: a window as large as the car's screen.

use crate::app::App;
use crate::canvas::{H, W};
use crate::sample::Sample;
use crate::state::Mode;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use std::time::Instant;

pub fn run(mut app: App, seconds: Option<u64>) -> Result<(), minifb::Error> {
    let mut window = Window::new("BMW dashboards", W, H, WindowOptions::default())?;
    window.set_target_fps(60);
    let (start, mut last) = (Instant::now(), Instant::now());
    while window.is_open() && seconds.is_none_or(|s| start.elapsed().as_secs() < s) {
        for key in window.get_keys_pressed(KeyRepeat::Yes) {
            let speed = app.state.values.speed.unwrap_or(0.0);
            match key {
                Key::Right => app.state.turn(1),
                Key::Left => app.state.turn(-1),
                Key::Enter if !app.state.press() => return Ok(()),
                Key::Escape | Key::Backspace if !app.state.back() => return Ok(()),
                Key::Key1 => app.state.mode = Mode::Comfort,
                Key::Key2 => app.state.mode = Mode::Sport,
                Key::Key3 => app.state.mode = Mode::Eco,
                Key::D => app.sample(Sample::Driving),
                Key::I => app.sample(Sample::Idle),
                Key::C => app.sample(Sample::Cold),
                Key::H => app.sample(Sample::Hot),
                Key::N => app.sample(Sample::NoData),
                Key::Up => app.sample(Sample::Speed((speed + 10.0).min(250.0))),
                Key::Down => app.sample(Sample::Speed((speed - 10.0).max(0.0))),
                _ => {}
            }
        }
        let dt = last.elapsed().as_secs_f32().min(0.1);
        last = Instant::now();
        match app.frame(dt) {
            Some(pixels) => window.update_with_buffer(pixels, W, H)?,
            None => window.update(),
        }
    }
    Ok(())
}
