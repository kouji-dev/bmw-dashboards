//! One picture after another: takes the newest values, moves everything on, and draws only when something changed.

use crate::canvas::{Canvas, H, W};
use crate::engine::{Engine, Values};
use crate::sample::Sample;
use crate::scene::{Scene, pack};
use crate::screens;
use crate::state::{Mode, Screen, State};
use crate::theme::Theme;
use std::io;
use std::path::Path;

pub enum Source {
    /// the car
    Engine(Engine),
    /// invented values, for trying things out
    Sample(Sample),
}

const FADE: f32 = 0.6; // seconds from one mode's colours to the next
const NAME: f32 = 1.7; // seconds the name of a new mode shows

/// The needles run after the car's values, which come in steps, and arrive within about a quarter of a second.
fn follow(now: &Values, to: Values, dt: f32) -> Values {
    let ease = |now: Option<f32>, to: Option<f32>, near: f32| match (now, to) {
        (Some(a), Some(b)) if (b - a).abs() > near => Some(a + (b - a) * (1.0 - (-dt * 12.0).exp())),
        _ => to,
    };
    Values { rpm: ease(now.rpm, to.rpm, 15.0), speed: ease(now.speed, to.speed, 0.4), torque: ease(now.torque, to.torque, 2.0), boost: ease(now.boost, to.boost, 0.02), ..to }
}

pub struct App {
    pub state: State,
    /// what BMW's data service says; the engine's own answers go before
    pub told: Values,
    source: Source,
    canvas: Canvas,
    /// the runs of pixels with something on the canvas: most of it is empty
    runs: Vec<std::ops::Range<usize>>,
    scene: Scene,
    pixels: Vec<u32>,
    theme: Theme,
    before: Theme,
    mode: Mode,
    fade: f32,
    name: f32,
    clock: f32,
    drawn: Option<(Values, Mode, Screen, usize, bool)>,
}

impl App {
    pub fn new(source: Source, mode: Mode, screen: Screen, pictures: Option<&Path>) -> io::Result<Self> {
        let theme = Theme::of(mode);
        Ok(Self {
            state: State::new(mode, screen),
            told: Values::default(),
            source,
            canvas: Canvas::new(),
            runs: Vec::new(),
            scene: Scene::new(mode, pictures)?,
            pixels: vec![pack(theme.bg); W * H],
            theme,
            before: theme,
            mode,
            fade: 1.0,
            name: 1.0,
            clock: 0.0,
            drawn: None,
        })
    }

    #[cfg_attr(target_os = "linux", allow(dead_code))]
    /// Another sample from its beginning. Does nothing when the values come from the car.
    pub fn sample(&mut self, sample: Sample) {
        if let Source::Sample(now) = &mut self.source {
            *now = sample;
            self.clock = 0.0;
        }
    }

    /// The car says it moves.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn rolling(&self) -> bool {
        matches!(self.source, Source::Engine(_)) && self.state.values.speed > Some(0.0)
    }

    /// The next picture, `dt` seconds after the last one: W × H pixels, 0xRRGGBB below an unused byte. `None`: nothing changed.
    pub fn frame(&mut self, dt: f32) -> Option<&[u32]> {
        self.clock += dt;
        let mode = self.state.mode;
        let values = match &self.source {
            Source::Engine(engine) => engine.values().or(self.told),
            // ten new values a second, about what the engine computer manages
            Source::Sample(sample) => sample.values((self.clock * 10.0).floor() / 10.0, mode),
        };
        let shown = if self.state.effects { follow(&self.state.values, values, dt) } else { values };
        self.state.update(shown);

        if mode != self.mode {
            self.mode = mode;
            self.before = self.theme;
            (self.fade, self.name) = (0.0, if self.state.effects { 0.0 } else { 1.0 });
        }
        let changing = self.fade < 1.0 || self.name < 1.0;
        self.fade = (self.fade + dt / FADE).min(1.0);
        self.name = (self.name + dt / NAME).min(1.0);
        self.theme = self.before.towards(Theme::of(mode), self.fade * self.fade * (3.0 - 2.0 * self.fade));

        let home = self.state.screen == Screen::Home;
        if dt > 0.0 {
            // a slow screen needs slower wheels, see Scene::rate
            self.scene.rate += ((1.0 / dt).clamp(10.0, 60.0) - self.scene.rate) * 0.1;
        }
        self.scene.effects = self.state.effects;
        let moving = home && self.scene.step(&values, mode, dt);
        let now = Some((shown, mode, self.state.screen, self.state.focus, self.state.effects));
        let changed = changing || now != self.drawn;
        if !moving && !changed {
            return None;
        }
        if changed {
            self.drawn = now;
            self.canvas.clear();
            screens::draw(&mut self.canvas, &self.state, &self.theme);
            if home && self.name < 1.0 {
                screens::mode_name(&mut self.canvas, mode, &self.theme, self.name);
            }
            self.runs.clear();
            let mut from = 0;
            for run in self.canvas.pixels.pixels().chunk_by(|a, b| (a.alpha() > 0) == (b.alpha() > 0)) {
                if run[0].alpha() > 0 {
                    self.runs.push(from..from + run.len());
                }
                from += run.len();
            }
        }
        if home {
            self.scene.draw(&mut self.pixels, &self.theme);
        } else {
            self.pixels.fill(pack(self.theme.bg));
        }
        let text = self.canvas.pixels.pixels();
        for (out, p) in self.runs.iter().flat_map(|r| r.clone()).map(|i| (i, text[i])) {
            let out = &mut self.pixels[out];
            let keep = 255 - p.alpha() as u32;
            if keep == 0 {
                *out = (p.red() as u32) << 16 | (p.green() as u32) << 8 | p.blue() as u32;
            } else {
                let mix = |shift: u32, c: u8| (c as u32 + (*out >> shift & 255) * keep / 255) << shift;
                *out = mix(16, p.red()) | mix(8, p.green()) | mix(0, p.blue());
            }
        }
        Some(&self.pixels)
    }

    /// The next picture is drawn even if nothing changed: a new window has none yet.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// The picture after so many seconds, for looking at and for the tests.
    pub fn after(&mut self, seconds: f32) -> &[u32] {
        for _ in 0..(seconds * 60.0) as usize {
            self.frame(1.0 / 60.0);
        }
        self.drawn = None;
        self.frame(0.0).expect("a forgotten picture is always drawn again")
    }
}

pub fn save(file: &Path, pixels: &[u32]) -> io::Result<()> {
    let mut encoder = png::Encoder::new(io::BufWriter::new(std::fs::File::create(file)?), W as u32, H as u32);
    encoder.set_color(png::ColorType::Rgb);
    let rgb: Vec<u8> = pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
    encoder.write_header()?.write_image_data(&rgb)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// tests/pictures holds the approved look, with the hand-made car. After a wanted change make a picture again
    /// with the command in the README and look at it.
    #[test]
    fn screens_look_as_approved() {
        use Mode::*;
        use Screen::*;
        for (name, sample, mode, screen, seconds) in [
            ("home-comfort", Sample::Speed(130.0), Comfort, Home, 2.0),
            ("home-sport", Sample::Speed(130.0), Sport, Home, 2.0),
            ("home-eco", Sample::Speed(50.0), Eco, Home, 2.0),
            ("home-hot", Sample::Hot, Comfort, Home, 0.0),
            ("drive-sport", Sample::Speed(130.0), Sport, Drive, 0.0),
            ("drive-hot", Sample::Hot, Comfort, Drive, 0.0),
            ("drive-eco", Sample::Speed(50.0), Eco, Drive, 0.0),
            ("engine-comfort", Sample::Idle, Comfort, Engine, 0.0),
            ("warm-up-no-data", Sample::NoData, Comfort, WarmUp, 0.0),
            ("warm-up-cold", Sample::Cold, Sport, WarmUp, 12.0),
            ("menu", Sample::Idle, Comfort, Menu, 0.0),
        ] {
            let mut app = App::new(Source::Sample(sample), mode, screen, Some(Path::new("assets/car/standin"))).unwrap();
            let got = app.after(seconds);
            let file = format!("{}/tests/pictures/{name}.png", env!("CARGO_MANIFEST_DIR"));
            let mut reader = png::Decoder::new(io::BufReader::new(std::fs::File::open(&file).expect(&file))).read_info().unwrap();
            let mut want = vec![0; W * H * 3];
            reader.next_frame(&mut want).unwrap();
            let off = got.iter().zip(want.chunks_exact(3)).filter(|(g, w)| (0..3).any(|i| ((**g >> (16 - 8 * i) & 255) as i32 - w[i] as i32).abs() > 12)).count();
            assert!(off < 100, "{name}: {off} pixels look different");
        }
    }

    #[test]
    fn needles_run_after_the_values() {
        let (from, to) = (Values { rpm: Some(1000.0), ..Values::default() }, Values { rpm: Some(3000.0), speed: Some(50.0), ..Values::default() });
        let mut now = follow(&from, to, 0.05);
        assert!(now.rpm > Some(1500.0) && now.rpm < Some(2500.0) && now.speed == to.speed, "{now:?}");
        for _ in 0..20 {
            now = follow(&now, to, 0.05);
        }
        assert_eq!(now, to);
        assert_eq!(follow(&now, Values::default(), 0.05), Values::default(), "a value that is gone is gone at once");
    }

    #[test]
    fn draws_only_when_something_changes() {
        let mut app = App::new(Source::Sample(Sample::NoData), Mode::Comfort, Screen::Home, None).unwrap();
        app.after(3.0);
        assert!(app.frame(0.01).is_none(), "engine off, nothing new");
        app.state.mode = Mode::Sport;
        assert!(app.frame(0.01).is_some());
        app.after(3.0);
        assert!(app.frame(0.01).is_none());
        app.state.turn(1);
        assert!(app.frame(0.01).is_some());
        assert!(app.frame(0.01).is_none());
        // at speed, too, once the effects are off
        let mut app = App::new(Source::Sample(Sample::Speed(130.0)), Mode::Sport, Screen::Home, None).unwrap();
        app.after(1.0);
        assert!(app.frame(0.01).is_some());
        app.state.effects = false;
        app.after(4.0);
        assert!(app.frame(0.01).is_none());
    }
}
