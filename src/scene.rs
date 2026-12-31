//! Home's picture: the car on a moving road, with the effects of each driving mode.
//!
//! The camera and the road are worked out here; the car itself comes as ready-made pictures, because the graphics
//! chip of the head unit is untested (PLAN.md). Formulas and numbers are those of design/design-system/components/bundle.js.

use crate::canvas::{H, W};
use crate::engine::Values;
use crate::state::Mode;
use crate::theme::{Rgb, Theme, ZONE, mix};
use std::f32::consts::TAU;
use std::io;
use std::path::Path;

type P3 = [f32; 3];

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn dot(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How a mode looks: where the camera stands and how much there is of each effect.
#[derive(Clone, Copy)]
struct Look {
    /// how much faster than the real road the effects run
    pace: f32,
    air: f32,
    streak: f32,
    lanes: f32,
    /// the lane marks are one calm line instead of dashes
    solid: f32,
    grain: f32,
    under: f32,
    glide: f32,
}

fn look(mode: Mode) -> Look {
    match mode {
        Mode::Comfort => Look { pace: 1.0, air: 1.0, streak: 0.0, lanes: 0.55, solid: 0.0, grain: 0.10, under: 0.0, glide: 0.7 },
        Mode::Sport => Look { pace: 1.7, air: 0.0, streak: 1.0, lanes: 0.30, solid: 0.0, grain: 0.30, under: 1.0, glide: 1.0 },
        Mode::Eco => Look { pace: 1.0, air: 0.0, streak: 0.0, lanes: 0.45, solid: 1.0, grain: 0.0, under: 0.0, glide: 0.0 },
    }
}

/// The camera, 8.6 m from the car: x forwards, y to its left, z up, in metres.
#[derive(Clone, Copy)]
struct Camera {
    eye: P3,
    side: P3,
    up: P3,
    ahead: P3,
    focus: f32,
    lift: f32,
}

impl Camera {
    fn new(mode: Mode) -> Self {
        let (angle, height, zoom, lift): (f32, f32, f32, f32) = if mode == Mode::Eco { (1.22, 0.13, 0.72, 0.04) } else { (0.62, 0.2, 0.78, 0.07) };
        let (far, middle) = (8.6, 0.74);
        let eye = [far * angle.cos() * height.cos(), far * angle.sin() * height.cos(), middle + far * height.sin()];
        let ahead = [-eye[0] / far, -eye[1] / far, (middle - eye[2]) / far];
        let side = [-angle.sin(), angle.cos(), 0.0];
        let up = [side[1] * ahead[2] - side[2] * ahead[1], side[2] * ahead[0] - side[0] * ahead[2], side[0] * ahead[1] - side[1] * ahead[0]];
        let focus = (H as f32 / 2.35).min(W as f32 / 4.9) / H as f32 * 2.0 * far * zoom;
        Self { eye, side, up, ahead, focus, lift }
    }

    /// Metres to the side, up and away from the camera.
    fn seen(&self, p: P3) -> P3 {
        let d = [p[0] - self.eye[0], p[1] - self.eye[1], p[2] - self.eye[2]];
        [dot(d, self.side), dot(d, self.up), dot(d, self.ahead)]
    }

    fn pixel(&self, [x, y, far]: P3) -> (f32, f32) {
        let (wide, high) = (W as f32, H as f32);
        ((x * self.focus * high / wide / far * 0.5 + 0.5) * wide, (0.5 - (y * self.focus / far + self.lift) * 0.5) * high)
    }

    /// Both ends of a line on the screen, cut where it comes too close to the camera.
    fn segment(&self, a: P3, b: P3) -> Option<[(f32, f32); 2]> {
        const NEAR: f32 = 1.5;
        let (mut a, mut b) = (self.seen(a), self.seen(b));
        if a[2] < NEAR && b[2] < NEAR {
            return None;
        }
        let cut = |a: P3, b: P3| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * (NEAR - a[2]) / (b[2] - a[2]));
        if a[2] < NEAR {
            a = cut(a, b);
        } else if b[2] < NEAR {
            b = cut(b, a);
        }
        Some([self.pixel(a), self.pixel(b)])
    }

    /// The point of the road behind a pixel.
    fn road(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (wide, high) = (W as f32, H as f32);
        let (a, b) = ((x / wide * 2.0 - 1.0) * wide / high / self.focus, (1.0 - y / high * 2.0 - self.lift) / self.focus);
        let ray: P3 = std::array::from_fn(|i| self.ahead[i] + self.side[i] * a + self.up[i] * b);
        let far = -self.eye[2] / ray[2];
        (ray[2] < 0.0).then(|| (self.eye[0] + ray[0] * far, self.eye[1] + ray[1] * far))
    }
}

/// Two neighbouring pixels of the road (nobody sees the difference, and it halves the work): how strongly each thing shows here, and where along the road it lies.
struct Spot {
    at: u32,
    /// places along the 9 m of a lane dash, the 8 m of a light rail and a dust track, 65536 for the whole length
    dash: u16,
    rail_at: u16,
    dust_at: u16,
    track: u16,
    shadow: u8,
    ring: u8,
    below: u8,
    mark: u8,
    rail: u8,
    dust: u8,
    away: u8,
}

const TRACKS: usize = 18 * 18;
const AWAY: f32 = 12.0; // metres, the reach of the ring of light when the mode changes

/// Every dust track has its own length and start.
fn track(i: usize) -> (f32, f32) {
    let k = ((i as f32 - 162.0) * 91.7).sin() * 437.5;
    let k = k - k.floor();
    (1.0 / (5.0 + 9.0 * k), k)
}

/// The road in the order of need: what every picture shows, what only dust touches, what only the ring of light touches.
struct Road {
    spots: Vec<Spot>,
    always: usize,
    with_dust: usize,
}

fn spots(cam: &Camera) -> Road {
    let turns = |x: f32| ((x - x.floor()) * 65536.0) as u16;
    let (mut always, mut dusty, mut ring_only) = (Vec::new(), Vec::new(), Vec::new());
    for py in 0..H {
        for px in (0..W).step_by(2) {
            let Some((x, y)) = cam.road(px as f32 + 1.0, py as f32 + 0.5) else { continue };
            if !(-26.0..14.0).contains(&x) || y.abs() >= 9.0 {
                continue;
            }
            // eight samples, so thin and far things do not flicker
            let mut sum = [0.0f32; 6];
            for (sx, sy) in [0.25, 0.75, 1.25, 1.75].into_iter().flat_map(|x| [(x, 0.25), (x, 0.75)]) {
                let Some((x, y)) = cam.road(px as f32 + sx, py as f32 + sy) else { continue };
                let (side, d) = (y.abs(), (x / 2.35).hypot(y / 1.05));
                let far = smooth(-24.0, -5.0, x) * (1.0 - smooth(4.0, 12.0, x)) * (1.0 - smooth(4.5, 8.5, side));
                let lane = y * 18.0;
                let (k, e) = (track((lane.floor() + 162.0).clamp(0.0, TRACKS as f32 - 1.0) as usize).1, lane - lane.floor());
                for (s, add) in sum.iter_mut().zip([
                    1.0 - smooth(0.55, 1.15, d),
                    (-((d - 1.2) * 8.0).powi(2)).exp(),
                    (-(d - 0.75).max(0.0).powi(2) * 2.6).exp(),
                    (1.0 - smooth(0.05, 0.10, (side - 1.95).abs())) * far,
                    (-(side - 3.0).abs() * 9.0).exp() * far,
                    if k > 0.5 { smooth(0.0, 0.3, e) * (1.0 - smooth(0.7, 1.0, e)) * far } else { 0.0 },
                ]) {
                    *s += add / 8.0;
                }
            }
            let [shadow, ring, below, mark, rail, dust] = sum.map(|s| (s * 255.0).round() as u8);
            let away = x.hypot(y);
            if shadow | ring | below | mark | rail | dust == 0 && away > AWAY {
                continue;
            }
            let track_id = (y * 18.0 + 162.0) as usize;
            let (per_metre, start) = track(track_id);
            let group = if shadow | ring | below | mark | rail > 0 { &mut always } else if dust > 0 { &mut dusty } else { &mut ring_only };
            group.push(Spot { at: (py * W + px) as u32, dash: turns(x / 9.0), rail_at: turns(x / 8.0), dust_at: turns(x * per_metre + start), track: track_id as u16, shadow, ring, below, mark, rail, dust, away: (away / AWAY * 255.0).min(255.0) as u8 });
        }
    }
    let (first, second) = (always.len(), always.len() + dusty.len());
    always.append(&mut dusty);
    always.append(&mut ring_only);
    Road { spots: always, always: first, with_dust: second }
}

/// A light passing by: across, height, where it starts, and how readily it shows.
struct Streak {
    x: f32,
    y: f32,
    z: f32,
    id: f32,
}

fn streaks() -> Vec<Streak> {
    let mut seed = 7u64;
    let mut next = || {
        seed = seed * 16807 % 2147483647;
        seed as f32 / 2147483647.0
    };
    (0..110)
        .map(|i| {
            let (x, high) = (next(), next() < 0.3);
            let y = if high { (next() - 0.5) * 5.0 } else { (if next() < 0.5 { -1.0 } else { 1.0 }) * (1.35 + next() * 2.2) };
            let z = if high { 1.95 + next() * 0.9 } else { 0.08 + next() * 1.9 };
            Streak { x, y, z, id: (i as f32 + 0.5) / 110.0 }
        })
        .collect()
}

/// A picture with premultiplied colour.
struct Picture {
    w: usize,
    /// 0xAARRGGBB
    pixels: Vec<u32>,
}

impl Picture {
    fn read(from: impl io::BufRead + io::Seek) -> io::Result<Self> {
        let bad = |e| io::Error::new(io::ErrorKind::InvalidData, format!("not a readable picture: {e}"));
        let mut reader = png::Decoder::new(from).read_info().map_err(bad)?;
        let info = reader.info();
        let (w, h) = (info.width as usize, info.height as usize);
        if (info.color_type, info.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) || w * h > 4_000_000 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "expected an RGBA picture of the export tool"));
        }
        let mut rgba = vec![0; w * h * 4];
        reader.next_frame(&mut rgba).map_err(bad)?;
        Ok(Self { w, pixels: rgba.chunks_exact(4).map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]])).collect() })
    }
    fn row(&self, x: usize, y: usize, w: usize) -> &[u32] {
        &self.pixels[y * self.w + x..][..w]
    }
}

struct View {
    camera: Camera,
    road: Road,
}

/// The pictures of one mode.
struct Body {
    whole: Picture,
    wheels: Picture,
    /// size of one wheel picture, and where the front and rear wheel sit
    size: (usize, usize),
    at: [(usize, usize); 2],
    /// the part of each row of the screen the car covers
    rows: Vec<(usize, usize)>,
}

/// The car's pictures, made by tools/export_layers.mjs.
struct Car {
    bodies: [Body; 3],
    paint: Picture,
    /// lines of air over the body: place, and whether it can be seen
    air: Vec<Vec<(f32, f32, bool)>>,
    frames: usize,
    wheel_radius: f32,
}

/// Built into the program: there when no other pictures are. Which car it is, build.rs says.
macro_rules! built_in {
    ($($name:literal),*) => { &[$(($name, include_bytes!(concat!("../assets/car/", env!("BUILT_IN_CAR"), "/", $name)) as &[u8])),*] };
}
static BUILT_IN: &[(&str, &[u8])] = built_in!("comfort.png", "comfort-wheels.png", "sport.png", "sport-wheels.png", "eco.png", "eco-wheels.png", "front-paint.png", "air.txt", "layout.txt");

impl Car {
    fn load(folder: Option<&Path>) -> io::Result<Self> {
        let bytes = |name: &str| match folder {
            Some(f) => std::fs::read(f.join(name)).map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", f.join(name).display()))),
            None => Ok(BUILT_IN.iter().find(|s| s.0 == name).expect("every picture is built in").1.to_vec()),
        };
        let text = |name: &str| String::from_utf8(bytes(name)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        let picture = |name: &str| Picture::read(io::Cursor::new(bytes(name)?));
        let layout = text("layout.txt")?;
        let numbers = |key: &str, count: usize| -> io::Result<Vec<f32>> {
            let line = layout.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(' '));
            let found: Vec<f32> = line.unwrap_or("").split(' ').filter_map(|n| n.parse().ok()).collect();
            if found.len() == count { Ok(found) } else { Err(io::Error::new(io::ErrorKind::InvalidData, format!("layout.txt: '{key}' needs {count} numbers"))) }
        };
        let frames = numbers("frames", 1)?[0] as usize;
        let body = |mode: &str| -> io::Result<Body> {
            let n: Vec<usize> = numbers(mode, 6)?.into_iter().map(|n| n as usize).collect();
            let mut b = Body { whole: picture(&format!("{mode}.png"))?, wheels: picture(&format!("{mode}-wheels.png"))?, size: (n[0], n[1]), at: [(n[2], n[3]), (n[4], n[5])], rows: Vec::new() };
            let fits = b.whole.pixels.len() == W * H && b.wheels.w == n[0] * 4 && b.wheels.pixels.len() == n[0] * 4 * n[1] * frames && b.at.iter().all(|a| a.0 + n[0] <= W && a.1 + n[1] <= H);
            if !fits || frames == 0 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, format!("the {mode} pictures do not fit layout.txt")));
            }
            b.rows = (0..H).map(|y| {
                let seen = |p: &u32| p >> 24 > 0;
                let row = b.whole.row(0, y, W);
                let (mut from, mut to) = (row.iter().position(seen).unwrap_or(W), row.iter().rposition(seen).map_or(0, |x| x + 1));
                for at in b.at.iter().filter(|at| (at.1..at.1 + b.size.1).contains(&y)) {
                    (from, to) = (from.min(at.0), to.max(at.0 + b.size.0));
                }
                (from.min(to), to)
            }).collect();
            Ok(b)
        };
        let paint = picture("front-paint.png")?;
        let points: Vec<(f32, f32, bool)> = text("air.txt")?.lines().filter_map(|l| { let mut n = l.split(' '); Some((n.next()?.parse().ok()?, n.next()?.parse().ok()?, n.next()? == "1")) }).collect();
        let per_line = numbers("air", 2)?[1] as usize;
        if paint.pixels.len() != W * H || per_line < 2 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "front-paint.png or air.txt does not fit"));
        }
        Ok(Self { bodies: [body("comfort")?, body("sport")?, body("eco")?], paint, air: points.chunks_exact(per_line).map(|c| c.to_vec()).collect(), frames, wheel_radius: numbers("hub", 1)?[0] })
    }
}

/// How everything moves. Each number runs after what the car reports, so ten readings a second look smooth.
struct Motion {
    look: Look,
    speed: f32,
    rev: f32,
    /// metres driven, seen by the effects
    travel: f32,
    flow: f32,
    /// 1 while the engine runs in a car that stands: the light on the paint and the ring on the ground go on slowly
    idle: f32,
    breath: f32,
    /// radians
    wheel: f32,
    /// the flash of a gear change, from 1 down to 0
    kick: f32,
    ratio: f32,
    /// the ring of light of a new mode, from 0 to 1
    pulse: f32,
    /// how far the car has faded in after the camera changed place
    shown: f32,
}

pub struct Scene {
    car: Car,
    front: View,
    side: View,
    streaks: Vec<Streak>,
    motion: Motion,
    mode: Mode,
    /// frames a second the screen can show; fewer means the wheels must turn slower to not seem to run backwards
    pub rate: f32,
    /// off: the car and its road stand still
    pub effects: bool,
}

impl Scene {
    pub fn new(mode: Mode, pictures: Option<&Path>) -> io::Result<Self> {
        let view = |mode| {
            let camera = Camera::new(mode);
            View { camera, road: spots(&camera) }
        };
        let motion = Motion { look: look(mode), speed: 0.0, rev: 0.0, travel: 0.0, flow: 0.0, idle: 0.0, breath: 0.0, wheel: 0.0, kick: 0.0, ratio: 0.0, pulse: 1.0, shown: 1.0 };
        // the driver is waiting for the first picture: use every core
        let (car, front, side) = std::thread::scope(|s| {
            let (front, side) = (s.spawn(|| view(Mode::Comfort)), s.spawn(|| view(Mode::Eco)));
            (Car::load(pictures), front.join().unwrap(), side.join().unwrap())
        });
        Ok(Self { car: car?, front, side, streaks: streaks(), motion, mode, rate: 60.0, effects: true })
    }

    /// Moves everything on by `dt` seconds. False: nothing moves, the last picture still holds.
    pub fn step(&mut self, values: &Values, mode: Mode, dt: f32) -> bool {
        let still = Values::default();
        let values = if self.effects { values } else { &still };
        let m = &mut self.motion;
        if mode != self.mode {
            if (mode == Mode::Eco) != (self.mode == Mode::Eco) {
                m.shown = 0.0;
            }
            self.mode = mode;
            m.pulse = if self.effects { 0.0 } else { 1.0 };
        }
        let mut moving = false;
        let mut ease = |now: &mut f32, to: f32, speed: f32| {
            let next = if (to - *now).abs() < 1e-3 { to } else { *now + (to - *now) * (1.0 - (-dt * speed).exp()) };
            moving |= next != *now;
            *now = next;
        };
        let to = look(mode);
        for (now, to) in [(&mut m.look.pace, to.pace), (&mut m.look.air, to.air), (&mut m.look.streak, to.streak), (&mut m.look.lanes, to.lanes), (&mut m.look.solid, to.solid), (&mut m.look.grain, to.grain), (&mut m.look.under, to.under), (&mut m.look.glide, to.glide)] {
            ease(now, to, 4.0);
        }
        let (speed, rpm) = (values.speed.unwrap_or(0.0), values.rpm.unwrap_or(0.0));
        ease(&mut m.speed, speed, 5.0);
        // in steps: an idling engine must not redraw the road
        ease(&mut m.rev, (((rpm - 700.0) / 5800.0).clamp(0.0, 1.0) * 50.0).round() / 50.0, 6.0);
        ease(&mut m.kick, 0.0, 7.0);
        // revs that drop while the speed does not: a gear change
        let ratio = if speed > 15.0 { rpm / speed } else { 0.0 };
        if m.ratio > 0.0 && ratio > 0.0 && ratio < m.ratio * 0.88 {
            if mode == Mode::Sport {
                m.kick = 1.0;
            }
            m.ratio = ratio;
        } else {
            m.ratio = if m.ratio > 0.0 && ratio > 0.0 { m.ratio + (ratio - m.ratio) * (1.0 - (-dt * 3.0).exp()) } else { ratio };
        }
        for (now, seconds) in [(&mut m.pulse, 0.9), (&mut m.shown, 0.35)] {
            if *now < 1.0 {
                *now = (*now + dt / seconds).min(1.0);
                moving = true;
            }
        }
        m.idle += (((rpm > 0.0 && speed < 1.0) as u8 as f32) - m.idle) * (1.0 - (-dt * 3.0).exp());
        if m.idle > 0.01 {
            moving = true;
            m.travel = (m.travel + 5.0 * m.idle * dt) % 1e5;
            m.breath = (m.breath + dt * TAU / 4.0) % TAU;
        } else {
            m.idle = 0.0;
        }
        let metres = m.speed / 3.6 * dt;
        if metres > 0.0 {
            moving = true;
            m.travel = (m.travel + metres * m.look.pace) % 1e5;
            m.flow = (m.flow + dt * (m.speed / 12.0).min(1.0) * (0.12 + 0.75 * (m.speed / 130.0).min(1.5))) % 1.0;
            // the rim looks the same every 36°: stay under half of that per picture, the blur tells the rest
            let most = 0.28 * self.rate;
            m.wheel = (m.wheel + dt * most * (1.0 - (-(metres / dt / self.car.wheel_radius) / most).exp())) % TAU;
        }
        moving
    }

    /// Draws the whole picture. `screen` holds W × H pixels, 0xRRGGBB below an unused byte.
    pub fn draw(&self, screen: &mut [u32], theme: &Theme) {
        let (m, view) = (&self.motion, if self.mode == Mode::Eco { &self.side } else { &self.front });
        let fast = (m.speed / 130.0).min(1.5);
        let road = (m.speed / 12.0).clamp(0.0, 1.0);
        // While drawing, the top byte of a pixel tells how much of the ground is covered. The design's canvas weakens
        // see-through things by exactly that a second time, and that is the approved look: soft things stay behind.
        screen.fill(pack(theme.bg));
        self.road(screen, view, theme, road, fast);
        let streak = m.look.streak * ((m.speed - 15.0) / 90.0).clamp(0.0, 1.0);
        // the trails of the tail lights and far lights lie behind the car, near and high lights in front of it
        let trail = m.look.streak * ((m.speed - 25.0) / 80.0).clamp(0.0, 1.0);
        if trail > 0.01 {
            for y in [0.72, -0.72] {
                let ends = view.camera.segment([-2.16 - (0.4 + 4.2 * fast) * 1.7, y, 0.97], [-2.16, y, 0.97]);
                if let Some([a, b]) = ends {
                    soft_line(screen, a, b, 6.0, |t| (ZONE, trail * t * t * 0.85));
                }
            }
        }
        self.lights(screen, &view.camera, theme, streak, fast, |s| s.y < 0.0 && s.z < 1.95);
        self.body(screen, m.look.glide * (road * (0.25 + fast).min(1.0)).max(m.idle * 0.5));
        self.lights(screen, &view.camera, theme, streak, fast, |s| s.y >= 0.0 || s.z >= 1.95);
        let air = m.look.air * road * (0.35 + 0.65 * fast.min(1.0));
        if air > 0.01 && self.mode != Mode::Eco {
            self.air(screen, theme, air);
        }
    }

    fn road(&self, screen: &mut [u32], view: &View, theme: &Theme, road: f32, fast: f32) {
        let m = &self.motion;
        let (travel, blur) = (m.travel, (m.speed / 3.6 * 0.03).clamp(0.0, 2.5));
        let turn = |per_metre: f32| ((travel * per_metre).fract() * 65536.0) as u32 as u16;
        // what repeats along the road, once per picture: 256 steps, 0 to 256
        let table = |f: &dyn Fn(f32) -> f32| -> [i32; 256] { std::array::from_fn(|i| (f((i as f32 + 0.5) / 256.0) * 256.0) as i32) };
        let soft = 0.06 + blur;
        let marks = m.look.lanes * road;
        let dash = table(&|u| smooth(0.0, soft, u * 9.0) * (1.0 - smooth(3.0, 3.0 + soft, u * 9.0)) * marks * (1.0 - m.look.solid));
        let rail = table(&|u| (0.35 + 0.65 * smooth(0.45, 1.0, u)) * m.look.under * road);
        let grain = m.look.grain * (fast * 1.4).min(1.0) * road;
        let dust = table(&|q| smooth(0.0, 0.5, q) * (1.0 - smooth(0.5, 1.0, q)) * grain);
        let wave = table(&|r| if m.pulse < 1.0 { (-((r * AWAY - m.pulse * 10.0) * 1.3).powi(2)).exp() * (1.0 - m.pulse) * 0.9 } else { 0.0 });
        let tracks: Vec<u16> = (0..TRACKS).map(|i| turn(track(i).0)).collect();
        let ring = (0.22 * (1.0 - 0.8 * road) * (1.0 + 0.6 * m.idle * m.breath.sin()) * 256.0) as i32;
        let below = (m.look.under * (0.30 + 0.55 * (m.rev + m.kick * 0.5).min(1.4)) * 256.0) as i32;
        let line = (marks * m.look.solid * 256.0) as i32;
        let (dash_at, rail_at) = (turn(1.0 / 9.0), turn(1.0 / 8.0));
        let [tint, ink, bg] = [theme.accent, theme.ink, theme.bg].map(|c| c.map(|c| (c * 255.0) as i32));
        // dust weaker than this cannot be told from the ground
        let used = if m.pulse < 1.0 { view.road.spots.len() } else if grain > 0.12 { view.road.with_dust } else { view.road.always };
        for s in &view.road.spots[..used] {
            let at = |t: &[i32; 256], a: u16, b: u16| t[(a.wrapping_add(b) >> 8) as usize];
            let under = s.below as i32 * below;
            let colored = s.ring as i32 * ring + under + s.rail as i32 * at(&rail, s.rail_at, rail_at) + s.mark as i32 * line + (wave[s.away as usize] * 255);
            let white = s.mark as i32 * at(&dash, s.dash, dash_at) + s.dust as i32 * at(&dust, s.dust_at, tracks[s.track as usize]);
            if colored + white < 128 && s.shadow == 0 {
                continue;
            }
            let (colored, white) = (colored >> 8, white >> 8); // 0 to 255 and a little more
            let shade = s.shadow as i32 * 235 * (512 - (under >> 7).min(256)) / (255 * 512);
            let c: [i32; 3] = std::array::from_fn(|i| ((tint[i] * colored + ink[i] * white) >> 8).min(255));
            let a = shade.max(c[0]).max(c[1]).max(c[2]);
            let put = |i: usize| (c[i] * a + bg[i] * (255 - a)) * 257 >> 16;
            screen[s.at as usize..][..2].fill((a << 24 | put(0) << 16 | put(1) << 8 | put(2)) as u32);
        }
    }

    fn body(&self, screen: &mut [u32], glide: f32) {
        let (m, car) = (&self.motion, &self.car);
        let body = &car.bodies[self.mode as usize];
        let (w, h) = body.size;
        let shown = (m.shown * 256.0) as u32;
        // the light that slides over the paint, by its place along the wave
        let sweep = m.travel * 0.26 / TAU;
        let lamp: Option<[u32; 256]> = (glide > 0.01).then(|| std::array::from_fn(|i| (((0.5 + 0.5 * ((i as f32 / 256.0 + sweep) * TAU).sin()).powi(26) * glide * 0.5) * 256.0) as u32));
        let paint = |x: usize, y: usize, w: usize| lamp.as_ref().filter(|_| self.mode != Mode::Eco).map(|l| (car.paint.row(x, y, w), l));
        // the wheels: the two nearest pictures of the turn are not mixed, sharp and blurred are
        let part = (m.wheel / (TAU / 5.0)).fract();
        let frame = (part * car.frames as f32) as usize % car.frames;
        let turning = m.speed / 3.6 / car.wheel_radius;
        let blur = (((turning - 6.0) / 30.0).clamp(0.0, 1.0) * 256.0) as u32;
        let mut mixed = vec![0; w];
        for y in 0..H {
            let row = &mut screen[y * W..][..W];
            let (mut from, end) = body.rows[y];
            for (i, at) in body.at.iter().enumerate() {
                if !(at.1..at.1 + h).contains(&y) {
                    continue;
                }
                blend(&mut row[from..at.0], body.whole.row(from, y, at.0 - from), paint(from, y, at.0 - from), shown);
                let v = frame * h + y - at.1;
                let (sharp, soft) = (body.wheels.row(i * 2 * w, v, w), body.wheels.row((i * 2 + 1) * w, v, w));
                let wheel = match blur {
                    0 => sharp,
                    256 => soft,
                    _ => {
                        for ((o, a), b) in mixed.iter_mut().zip(sharp).zip(soft) {
                            // two of the four bytes at a time
                            let part = |p: u32, k: u32| ((p & 0xff_00_ff) * k, (p >> 8 & 0xff_00_ff) * k);
                            let ((a1, a2), (b1, b2)) = (part(*a, 256 - blur), part(*b, blur));
                            *o = ((a1 + b1) >> 8 & 0xff_00_ff) | ((a2 + b2) & 0xff_00_ff_00);
                        }
                        &mixed
                    }
                };
                blend(&mut row[at.0..at.0 + w], wheel, paint(at.0, y, w), shown);
                from = at.0 + w;
            }
            blend(&mut row[from..end], body.whole.row(from, y, end - from), paint(from, y, end - from), shown);
        }
    }

    fn lights(&self, screen: &mut [u32], cam: &Camera, theme: &Theme, amount: f32, fast: f32, which: impl Fn(&Streak) -> bool) {
        if amount <= 0.01 {
            return;
        }
        for s in self.streaks.iter().filter(|s| s.id <= amount && which(s)) {
            let x = 6.0 - (s.x * 24.0 + self.motion.travel * 1.1).rem_euclid(24.0);
            let end = (x + (0.4 + 4.2 * fast) * (0.6 + 0.8 * (s.id * 7.0).fract())).min(6.4);
            let strong = amount.min(1.0) * smooth(-18.0, -11.0, x) * (1.0 - smooth(3.5, 6.0, x)) * 0.9;
            if strong < 0.01 || end <= x {
                continue;
            }
            let Some([a, b]) = cam.segment([x, s.y, s.z], [end, s.y, s.z]) else { continue };
            soft_line(screen, a, b, 2.5, |t| (mix(theme.accent, [1.0, 0.93, 0.86], (1.0 - t).powi(5) * 0.8), strong * (1.0 - t) * smooth(0.0, 0.08, t)));
        }
    }

    fn air(&self, screen: &mut [u32], theme: &Theme, amount: f32) {
        for (l, line) in self.car.air.iter().enumerate() {
            let (n, phase) = ((line.len() - 1) as f32, l as f32 * 0.37 % 1.0);
            for (i, pair) in line.windows(2).enumerate() {
                let [(x0, y0, seen), (x1, y1, also)] = *pair else { continue };
                if !(seen || also) {
                    continue;
                }
                let hidden = if seen && also { 1.0 } else { 0.5 };
                soft_line(screen, (x0, y0), (x1, y1), 2.5, |t| {
                    let k = (i as f32 + t) / n;
                    let q = (k * 1.5 - self.motion.flow + phase).rem_euclid(1.0);
                    (mix(theme.accent, theme.ink, 0.25 + 0.5 * q.powi(8)), (0.16 + 0.84 * q.powi(3)) * smooth(0.0, 0.14, k) * (1.0 - smooth(0.70, 1.0, k)) * amount * hidden)
                });
            }
        }
    }
}

pub fn pack(c: Rgb) -> u32 {
    let [r, g, b] = c.map(|c| (c * 255.0).round() as u32);
    r << 16 | g << 8 | b
}

/// Puts premultiplied pixels over the screen, with the light on the paint if there is any.
fn blend(row: &mut [u32], picture: &[u32], paint: Option<(&[u32], &[u32; 256])>, shown: u32) {
    for (i, (out, &p)) in row.iter_mut().zip(picture).enumerate() {
        let a = p >> 24;
        if a == 0 {
            continue;
        }
        let light = paint.map_or(0, |(map, lamp)| lamp[(map[i] >> 16 & 255) as usize] * (map[i] >> 8 & 255) >> 8);
        if a == 255 && light == 0 && shown == 256 {
            *out = p;
            continue;
        }
        let keep = 256 - ((a + (a >> 7)) * shown >> 8);
        let covered = 255 - ((255 - (*out >> 24)) * keep >> 8);
        let put = |shift: u32| {
            let c = p >> shift & 255;
            let c = (c + ((a - c.min(a)) * light >> 8)) * shown >> 8;
            (c * covered / 255 + ((*out >> shift & 255) * keep >> 8)).min(255) << shift
        };
        *out = covered << 24 | put(16) | put(8) | put(0);
    }
}

/// A line that fades to both sides. `look` gives colour and strength for a place along it, 0 to 1.
fn soft_line(screen: &mut [u32], a: (f32, f32), b: (f32, f32), half: f32, look: impl Fn(f32) -> (Rgb, f32)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypot(dy);
    if long < 0.01 || !long.is_finite() {
        return;
    }
    // walk along the longer direction; at every step cover the line's width across it
    let flat = dx.abs() >= dy.abs();
    let (main_a, main_d, cross_a, cross_d, main_n, cross_n) = if flat { (a.0, dx, a.1, dy, W, H) } else { (a.1, dy, a.0, dx, H, W) };
    let reach = half * long / main_d.abs();
    let (from, to) = (main_a.min(main_a + main_d).max(0.0), main_a.max(main_a + main_d).min(main_n as f32));
    for m in from.round() as usize..(to.round().max(0.0) as usize).min(main_n) {
        let t = (m as f32 + 0.5 - main_a) / main_d;
        let middle = cross_a + cross_d * t;
        let (color, strength) = look(t.clamp(0.0, 1.0));
        if strength < 0.004 || middle + reach < 0.0 {
            continue;
        }
        let c = color.map(|c| (c * 255.0) as u32);
        for k in (middle - reach).max(0.0).round() as usize..((middle + reach).round() as usize).min(cross_n) {
            let off = (k as f32 + 0.5 - middle) / reach;
            let cover = (((1.0 - off * off) * strength).max(0.0) * 256.0) as u32;
            let at = if flat { k * W + m } else { m * W + k };
            let old = screen[at];
            let covered = (cover * 255 + (old >> 24) * (256 - cover)) >> 8;
            let put = |shift: u32, c: u32| ((c * cover * covered >> 16) + ((old >> shift & 255) * (256 - cover) >> 8)) << shift;
            screen[at] = covered << 24 | put(16, c[0]) | put(8, c[1]) | put(0, c[2]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample::Sample;

    fn scene(mode: Mode) -> Scene {
        Scene::new(mode, None).unwrap()
    }
    fn run(s: &mut Scene, sample: Sample, mode: Mode, seconds: f32) -> Vec<bool> {
        (0..(seconds * 60.0) as usize).map(|i| s.step(&sample.values(i as f32 / 60.0, mode), mode, 1.0 / 60.0)).collect()
    }

    #[test]
    fn the_road_and_the_screen_agree() {
        for mode in [Mode::Comfort, Mode::Eco] {
            let cam = Camera::new(mode);
            for p in [[0.0, 0.0, 0.0], [1.37, 0.9, 0.0], [-6.0, -2.0, 0.0]] {
                let (x, y) = cam.pixel(cam.seen(p));
                let (rx, ry) = cam.road(x, y).unwrap();
                assert!((rx - p[0]).abs() < 0.01 && (ry - p[1]).abs() < 0.01, "{p:?} came back as {rx} {ry}");
            }
        }
    }

    #[test]
    fn wheels_follow_the_speed_and_never_seem_to_run_backwards() {
        for rate in [30.0, 60.0] {
            let mut last = 0.0;
            for speed in [5.0, 20.0, 60.0, 200.0] {
                let mut s = scene(Mode::Sport);
                s.rate = rate;
                for _ in 0..200 {
                    s.step(&Sample::Speed(speed).values(0.0, Mode::Sport), Mode::Sport, 1.0 / rate);
                }
                let before = s.motion.wheel;
                s.step(&Sample::Speed(speed).values(0.0, Mode::Sport), Mode::Sport, 1.0 / rate);
                let step = (s.motion.wheel - before).rem_euclid(TAU);
                assert!(step > last && step < TAU / 20.0, "{speed} km/h at {rate}: {step}");
                last = step;
            }
        }
    }

    #[test]
    fn a_parked_car_costs_nothing() {
        let mut s = scene(Mode::Sport);
        assert!(run(&mut s, Sample::Idle, Mode::Sport, 5.0).iter().all(|m| *m), "the lights go on while the engine runs");
        assert_eq!(s.motion.wheel, 0.0);
        assert!(!run(&mut s, Sample::NoData, Mode::Sport, 5.0)[200..].iter().any(|m| *m), "with the engine off nothing is drawn again");
    }

    #[test]
    fn without_effects_the_car_stands_still() {
        let mut s = scene(Mode::Sport);
        assert!(run(&mut s, Sample::Speed(130.0), Mode::Sport, 2.0).iter().all(|m| *m));
        s.effects = false;
        assert!(!run(&mut s, Sample::Driving, Mode::Sport, 5.0)[200..].iter().any(|m| *m));
        s.step(&Sample::Speed(130.0).values(0.0, Mode::Comfort), Mode::Comfort, 0.01);
        assert_eq!((s.motion.pulse, s.motion.kick, s.motion.speed), (1.0, 0.0, 0.0), "no ring of light for the new mode");
    }

    #[test]
    fn gear_changes_flash_in_sport_only() {
        let flashes = |mode| {
            let (mut s, mut n) = (scene(mode), 0);
            for i in 0..13 * 60 {
                let before = s.motion.kick;
                s.step(&Sample::Driving.values((i / 6) as f32 / 10.0, mode), mode, 1.0 / 60.0);
                n += (s.motion.kick > before) as usize;
            }
            n
        };
        assert_eq!((flashes(Mode::Sport), flashes(Mode::Comfort)), (4, 0));
    }

    #[test]
    fn draws_every_mode_at_any_speed() {
        let mut screen = vec![0; W * H];
        for mode in Mode::ALL {
            let mut s = scene(mode);
            for speed in [0.0, 3.0, 90.0, 400.0] {
                for _ in 0..90 {
                    s.step(&Sample::Speed(speed).values(0.0, mode), mode, 1.0 / 30.0);
                }
                s.draw(&mut screen, &Theme::of(mode));
                                assert_ne!(screen[240 * W + 640] & 0xff_ff_ff, pack(Theme::of(mode).bg), "the car stands in the middle, {mode:?} at {speed}");
            }
        }
    }

    #[test]
    fn says_what_is_wrong_with_the_pictures() {
        let Err(e) = Scene::new(Mode::Comfort, Some(Path::new("no/such/folder"))) else { panic!("must fail") };
        assert!(e.to_string().contains("layout.txt"), "{e}");
    }
}
