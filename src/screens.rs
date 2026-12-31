//! Draws the values of each screen, with the measures of design/car/car.dc.html. The car and its effects are in scene.rs.

use crate::canvas::{Align, Canvas, H, Text, W};
use crate::state::{CHART_MINUTES, COOLANT, FUEL_USE, INTAKE, MENU_CLOSE, Metric, Mode, Notice, OIL, RAIL, Screen, State, TORQUE, fuel_number, number};
use crate::theme::{DANGER, ON_DANGER, Theme, ZONE};

const EDGE: f32 = 40.0;
const RIGHT: f32 = W as f32 - EDGE;

pub fn draw(c: &mut Canvas, s: &State, t: &Theme) {
    let p = Pen { t: *t, weight: if s.mode == Mode::Eco { 300 } else { 500 }, gauge: if s.mode == Mode::Eco { 10.0 } else { 26.0 } };
    match s.screen {
        Screen::Home if s.mode == Mode::Eco => p.home_eco(c, s),
        Screen::Home => p.home(c, s),
        Screen::Drive => p.drive(c, s),
        Screen::Engine => p.engine(c, s),
        Screen::WarmUp => p.warm_up(c, s),
        Screen::Menu => p.menu(c, s),
    }
}

/// The name of a new driving mode, passing over the car; `t` runs from 0 to 1.
pub fn mode_name(c: &mut Canvas, mode: Mode, theme: &Theme, t: f32) {
    let steps = [(0.0, 0.0, -90.0), (0.14, 1.0, -12.0), (0.62, 1.0, 12.0), (1.0, 0.0, 120.0)];
    let i = steps.windows(2).position(|s| t <= s[1].0).unwrap_or(2);
    let (a, b) = (steps[i], steps[i + 1]);
    let k = (t - a.0) / (b.0 - a.0);
    let look = Text { alpha: a.1 + (b.1 - a.1) * k, ..Text::new(150.0, if mode == Mode::Eco { 300 } else { 500 }, theme.ink).align(Align::Center).tracking(-0.03) };
    let y = c.centred(H as f32 / 2.0, 150.0);
    c.text(W as f32 / 2.0 + a.2 + (b.2 - a.2) * k, y, mode.name(), &look);
}

struct Pen {
    t: Theme,
    weight: u16,
    gauge: f32,
}

/// Fuel use as it is easiest to read: per 100 km on the move, per hour at a standstill. Without the engine computer the
/// average of the car's trip computer.
fn fuel_use(s: &State) -> (String, &'static str) {
    match (s.values.fuel_use, s.values.speed) {
        (Some(use_), Some(speed)) if speed > 5.0 => (number(Some(use_ / speed * 100.0), 1), "l/100 km"),
        (None, _) if s.values.average.is_some() => (number(s.values.average, 1), "l/100 km"),
        (use_, _) => (number(use_, 1), "l/h"),
    }
}

/// 45686 → "45 686"
fn thousands(value: Option<f32>) -> String {
    let n = number(value, 0);
    if n.len() > 3 && value.is_some() { format!("{} {}", &n[..n.len() - 3], &n[n.len() - 3..]) } else { n }
}

impl Pen {
    /// A label with its value below; 80.6 high.
    fn fact(&self, c: &mut Canvas, x: f32, top: f32, align: Align, label: &str, value: &str, unit: &str) {
        let t = &self.t;
        let (y1, y2) = (c.baseline(top, 30.0, 24.0), c.baseline(top + 30.0, 50.6, 46.0));
        c.text(x, y1, label, &Text::new(24.0, 400, t.ink_2).align(align));
        let (big, small) = (Text::new(46.0, self.weight, t.ink).tabular(), Text::new(26.0, 400, t.ink_2));
        let wide = c.width(value, &big) + if unit.is_empty() { 0.0 } else { 8.0 + c.width(unit, &small) };
        let end = c.text(if align == Align::Right { x - wide } else { x }, y2, value, &big);
        c.text(end + 8.0, y2, unit, &small);
    }

    fn home(&self, c: &mut Canvas, s: &State) {
        let v = &s.values;
        if s.mode == Mode::Comfort {
            for side in [|x: f32| x, |x: f32| W as f32 - x] {
                c.line(&[(452.0, 22.0), (372.0, 22.0), (282.0, 212.0), (372.0, 402.0), (452.0, 402.0)].map(|(x, y)| (side(x), y)), 3.0, self.t.accent, 0.55, None);
            }
        }
        let rows = [97.1, 199.7, 302.3];
        let colored = Pen { t: Theme { ink: self.t.accent, ..self.t }, ..*self };
        colored.fact(c, EDGE, rows[0], Align::Left, "Driving mode", s.mode.name(), "");
        self.fact(c, EDGE, rows[1], Align::Left, "Fuel", &fuel_number((s.fuel().get)(v)), s.fuel().unit);
        let (battery, unit) = if v.battery.is_none() && v.charge.is_some() { (number(v.charge, 0), "%") } else { (number(v.battery, 1), "V") };
        self.fact(c, EDGE, rows[2], Align::Left, "Battery", &battery, unit);
        self.fact(c, 1030.0, rows[0], Align::Left, "Speed", &number(v.speed, 0), "km/h");
        self.fact(c, 1030.0, rows[1], Align::Left, "Oil", &number(v.oil, 0), "°C");
        match v.average {
            Some(_) => self.fact(c, 1030.0, rows[2], Align::Left, "Average use", &number(v.average, 1), "l/100 km"),
            None => self.fact(c, 1030.0, rows[2], Align::Left, "Odometer", &thousands(v.odometer), "km"),
        }
        self.health(c, s);
    }

    fn home_eco(&self, c: &mut Canvas, s: &State) {
        let big = |c: &mut Canvas, x, align, label: &str, value: &str| {
            let (y1, y2) = (c.baseline(108.0, 30.0, 24.0), c.baseline(138.0, 125.1, 136.0));
            c.text(x, y1, label, &Text::new(24.0, 400, self.t.ink_2).align(align));
            c.text(x, y2, value, &Text::new(136.0, self.weight, self.t.ink).align(align).tracking(-0.04).tabular());
        };
        big(c, EDGE, Align::Left, &format!("Fuel, {}", s.fuel().unit), &number((s.fuel().get)(&s.values), 0));
        big(c, RIGHT, Align::Right, "Speed, km/h", &number(s.values.speed, 0));
        let (value, unit) = fuel_use(s);
        self.fact(c, RIGHT, 285.1, Align::Right, "Fuel use", &value, unit);
        if !s.health().fine {
            self.health(c, s);
        }
    }

    fn health(&self, c: &mut Canvas, s: &State) {
        let h = s.health();
        let (first, then) = if h.warning { (ON_DANGER, ON_DANGER) } else { (self.t.ink, self.t.ink_2) };
        if h.warning {
            c.rect(0.0, 410.0, W as f32, 50.0, DANGER);
        }
        let (a, b) = (Text::new(24.0, 600, first), Text::new(24.0, 400, then));
        let wide = c.width(&h.what, &a) + 14.0 + c.width(&h.then, &b);
        let y = c.baseline(420.0 + if h.warning { 0.0 } else { 10.0 }, 30.0, 24.0);
        let end = c.text((W as f32 - wide) / 2.0, y, &h.what, &a);
        c.text(end + 14.0, y, &h.then, &b);
    }

    /// The strip above a dashboard when something is wrong. Gives back the height it takes.
    fn notice(&self, c: &mut Canvas, s: &State, top: f32) -> f32 {
        let (what, then, ground, ink) = match s.notice() {
            None => return 0.0,
            Some(Notice::TooHot) => ("Coolant is too hot.", "Ease off and let the engine cool.", DANGER, ON_DANGER),
            Some(Notice::NoData) => ("No data from the engine.", "Trying to reconnect.", self.t.ink, self.t.bg),
        };
        c.rect(0.0, top + 6.0, W as f32, 60.0, ground);
        let y = c.centred(top + 36.0, 30.0);
        let end = c.text(EDGE, y, what, &Text::new(30.0, 700, ink));
        c.text(end + 14.0, y, then, &Text::new(30.0, 400, ink));
        72.0
    }

    /// A value with its small scale; the thick part is the normal range. 128.8 high.
    fn readout(&self, c: &mut Canvas, x: f32, top: f32, w: f32, m: &Metric, s: &State) {
        let (v, t) = ((m.get)(&s.values), &self.t);
        let bad = m.is_bad(v);
        let (ink, ink_2, ink_3, track, mark) = if bad { (ON_DANGER, ON_DANGER, ON_DANGER, crate::theme::mix(DANGER, ON_DANGER, 0.4), ON_DANGER) } else { (t.ink, t.ink_2, t.ink_3, t.panel_2, t.accent) };
        if bad {
            c.rect(x - 12.0, top, w + 24.0, 128.8, DANGER);
        }
        let label = if !bad { m.label.into() } else if v >= Some(m.high) { format!("{} too hot", m.label) } else { format!("{} low", m.label) };
        let (y1, y2) = (c.baseline(top + 6.0, 28.8, 24.0), c.baseline(top + 34.8, 66.0, 60.0));
        c.text(x, y1, &label, &Text::new(24.0, 400, ink_2));
        let end = c.text(x, y2, &number(v, m.digits), &Text::new(60.0, self.weight, ink).tabular());
        c.text(end + 8.0, y2, m.unit, &Text::new(28.0, 400, ink_2));
        let (y, at) = (top + 100.8, |n: f32| x + (n.clamp(m.range.0, m.range.1) - m.range.0) / (m.range.1 - m.range.0) * w);
        c.rect(x, y + 6.0, w, 4.0, track);
        if let Some((a, b)) = m.normal {
            c.rect(at(a), y + 3.0, at(b) - at(a), 10.0, ink_3);
        }
        if let Some(v) = v {
            c.rect(at(v), y - 1.0, 7.0, 18.0, mark);
        }
    }

    /// One main value with its unit below; 213.8 high.
    fn figure(&self, c: &mut Canvas, x: f32, top: f32, value: &str, unit: &str) {
        let (y1, y2) = (c.baseline(top, 174.8, 184.0), c.baseline(top + 174.8, 39.0, 30.0));
        c.text(x - 8.0, y1, value, &Text::new(184.0, self.weight, self.t.ink).tracking(-0.03).tabular());
        c.text(x, y2, unit, &Text::new(30.0, 400, self.t.ink_2));
    }

    fn drive(&self, c: &mut Canvas, s: &State) {
        let top = self.notice(c, s, 0.0);
        let (v, middle) = (&s.values, top + (H as f32 - top) / 2.0);
        if s.mode == Mode::Eco {
            self.figure(c, 210.0, middle - 106.9, &number(v.speed, 0), "km/h");
            let (value, unit) = fuel_use(s);
            self.fact(c, 810.0, middle - 94.6, Align::Left, "Fuel", &fuel_number((s.fuel().get)(v)), s.fuel().unit);
            self.fact(c, 810.0, middle + 14.0, Align::Left, "Fuel use", &value, unit);
            return;
        }
        let scale = (H as f32 - top - 28.0) / 452.0;
        let side = 225.0 * (1.0 - scale);
        self.gauge(c, (24.0 + side, top + 14.0), scale, false, v.speed, (240.0, 40.0, 1.0), None, "km/h");
        self.gauge(c, (806.0 + side, top + 14.0), scale, true, v.rpm.map(|r| (r / 50.0).round() * 50.0), (7000.0, 1000.0, 1000.0), Some(s.rev_limit()), "rpm");
        for (i, m) in [&COOLANT, &OIL, s.fuel()].into_iter().enumerate() {
            self.readout(c, 500.0, middle - 193.2 + i as f32 * 128.8, 280.0, m, s);
        }
    }

    /// The angular open gauge; the right one is the left one mirrored.
    #[allow(clippy::too_many_arguments)]
    fn gauge(&self, c: &mut Canvas, at: (f32, f32), k: f32, right: bool, value: Option<f32>, (max, step, div): (f32, f32, f32), limit: Option<f32>, unit: &str) {
        const P: [(f32, f32); 5] = [(372.0, 412.0), (150.0, 412.0), (44.0, 226.0), (150.0, 40.0), (372.0, 40.0)];
        const INWARD: [(f32, f32); 4] = [(0.0, -34.0), (46.0, -8.0), (46.0, 8.0), (0.0, 34.0)];
        let long: [f32; 4] = std::array::from_fn(|i| (P[i + 1].0 - P[i].0).hypot(P[i + 1].1 - P[i].1));
        let (sum, t) = (long.iter().sum::<f32>(), &self.t);
        let place = |(x, y): (f32, f32)| (at.0 + (if right { 450.0 - x } else { x }) * k, at.1 + y * k);
        // the point a part of the way along, and which of the four sides it is on
        let along = |f: f32| {
            let (mut d, mut i) = (f.clamp(0.0, 1.0) * sum, 0);
            while i < 3 && d > long[i] {
                d -= long[i];
                i += 1;
            }
            let q = d / long[i];
            ((P[i].0 + (P[i + 1].0 - P[i].0) * q, P[i].1 + (P[i + 1].1 - P[i].1) * q), i)
        };
        let part = |a: f32, b: f32| {
            let ((from, i), (to, j)) = (along(a), along(b));
            std::iter::once(from).chain(P[i + 1..=j].iter().copied()).chain([to]).map(place).collect::<Vec<_>>()
        };
        c.line(&part(0.0, 1.0), self.gauge * k, t.panel_2, 1.0, None);
        if let Some(limit) = limit {
            c.line(&part(limit / max, 1.0), self.gauge * k, ZONE, 1.0, Some([7.0 * k, 5.0 * k]));
        }
        if let Some(f) = value.map(|v| (v / max).clamp(0.0, 1.0)) {
            if f > 0.0 {
                c.line(&part(0.0, f), self.gauge * k, t.accent, 1.0, None);
            }
            let ((x, y), i) = along(f);
            let (nx, ny) = (-(P[i + 1].1 - P[i].1) / long[i] * 21.0, (P[i + 1].0 - P[i].0) / long[i] * 21.0);
            c.line(&[place((x - nx, y - ny)), place((x + nx, y + ny))], 7.0 * k, t.ink, 1.0, None);
        }
        for n in 0..=(max / step) as usize {
            let value = n as f32 * step;
            let ((x, y), i) = along(value / max);
            let (x, y) = place((x + INWARD[i].0, y + INWARD[i].1));
            let y = c.centred(y, 25.0 * k);
            c.text(x, y, &number(Some(value / div), 0), &Text::new(25.0 * k, 400, t.ink_2).align(Align::Center));
        }
        let ((x, y), (_, y2)) = (place((258.0, 216.0)), place((258.0, 296.0)));
        let (y, y2) = (c.centred(y, 118.0 * k), c.centred(y2, 28.0 * k));
        c.text(x, y, &number(value, 0), &Text::new(118.0 * k, self.weight, t.ink).align(Align::Center).tracking(-0.03).tabular());
        c.text(x, y2, unit, &Text::new(28.0 * k, 400, t.ink_2).align(Align::Center));
    }

    /// The scale across the whole screen, with the notice below it when there is one. Always 168 high in all.
    #[allow(clippy::too_many_arguments)]
    fn scale(&self, c: &mut Canvas, s: &State, value: Option<f32>, (min, max): (f32, f32), (minor, every): (f32, usize), div: f32, limit: Option<f32>, unit: &str) {
        let compact = s.notice().is_some();
        let (band, t) = (if compact { 44.0 } else { 84.0 }, &self.t);
        let x = |n: f32| 40.0 + (n.clamp(min, max) - min) / (max - min) * 1200.0;
        c.rect(0.0, 0.0, W as f32, band, t.panel_2);
        if let Some(limit) = limit {
            c.stripes(x(limit), 0.0, W as f32 - x(limit), band, ZONE, t.panel_2);
        }
        let (zero, at) = (x(min.max(0.0)), value.map(x));
        // from the left edge, or from zero when the scale also goes below it
        let filled = at.map(|at| if min < 0.0 { (zero.min(at), zero.max(at)) } else { (0.0, at) });
        if let Some((a, b)) = filled {
            c.rect(a, 0.0, b - a, band, t.accent);
        }
        for i in 0..=((max - min) / minor).round() as usize {
            let (v, major) = (min + i as f32 * minor, i % every == 0);
            let px = x(v);
            let color = if filled.is_some_and(|(a, b)| px >= a.max(zero.min(b)) && px < b) { t.bg } else if limit.is_some_and(|l| v > l) { t.ink } else { t.ink_2 };
            let (w, top) = if major { (5.0, band * 0.35) } else { (2.0, band * 0.68) };
            c.rect(px - w / 2.0, top, w, band - top, color);
            if major {
                let v = v / div;
                let digits = if (v - v.round()).abs() > 0.01 { 1 } else { 0 };
                c.text(px, band + 42.0, &number(Some(v), digits), &Text::new(38.0, 500, t.ink).align(Align::Center));
            }
        }
        if let Some(at) = at {
            c.rect(at - 7.5, 0.0, 15.0, band + 11.5, t.bg);
            c.rect(at - 4.5, 0.0, 9.0, band + 8.5, t.ink);
        }
        if compact {
            self.notice(c, s, 96.0);
        } else {
            c.text(RIGHT, 160.0, unit, &Text::new(24.0, 400, t.ink_2).align(Align::Right));
        }
    }

    fn engine(&self, c: &mut Canvas, s: &State) {
        self.scale(c, s, s.values.boost, (-1.0, 1.5), (0.1, 5), 1.0, None, "Boost, bar");
        self.figure(c, EDGE, 209.1, &number(s.values.boost, 1), "bar of boost");
        for (i, m) in [&TORQUE, &FUEL_USE, &INTAKE, &RAIL].into_iter().enumerate() {
            self.readout(c, 560.0 + (i % 2) as f32 * 360.0, 177.6 + (i / 2) as f32 * 148.0, 320.0, m, s);
        }
    }

    fn warm_up(&self, c: &mut Canvas, s: &State) {
        self.scale(c, s, s.values.rpm, (0.0, 7000.0), (250.0, 4), 1000.0, Some(s.rev_limit()), "1000 rpm");
        self.figure(c, EDGE, 209.1, &number(s.values.oil, 0), "°C oil");
        let say = match (s.notice(), s.minutes_left()) {
            (Some(Notice::TooHot), _) => "Too hot. Keep the revs low.".into(),
            (_, None) => "Warm-up starts again when data is back".into(),
            (_, Some(0)) => "Oil is warm. Full revs are fine.".into(),
            (_, Some(left)) => format!("Oil is warm in about {left} min"),
        };
        let (t, y) = (&self.t, c.baseline(168.0, 36.0, 30.0));
        c.text(560.0, y, &say, &Text::new(30.0, 700, t.ink));
        const K: f32 = 680.0 / 720.0;
        let (x, y) = (|m: f32| 560.0 + (60.0 + m / CHART_MINUTES * 600.0) * K, |d: f32| 210.0 + (200.0 - d / 120.0 * 190.0) * K);
        let (small, name) = (Text::new(24.0 * K, 400, t.ink_2), Text::new(24.0 * K, 700, t.ink));
        c.line(&[(x(0.0), y(0.0)), (x(15.0), y(0.0))], 2.0, t.line, 1.0, None);
        c.line(&[(x(0.0), y(80.0)), (x(15.0), y(80.0))], 3.0, t.ink_3, 1.0, None);
        for (d, label) in [(80.0, "80°"), (0.0, "0°")] {
            c.text(x(0.0) - 10.0, y(d) + 7.0, label, &small.align(Align::Right));
        }
        for (m, label, align) in [(5.0, "5", Align::Center), (10.0, "10", Align::Center), (15.0, "15 min", Align::Right)] {
            c.text(x(m), 210.0 + 230.0 * K, label, &small.align(align));
        }
        // solid: measured by this app; dashed: our estimate
        let Some(now) = s.values.running.map(|m| m.min(CHART_MINUTES)) else { return };
        type Pick = fn((f32, f32)) -> f32;
        for (pick, color, width) in [((|v| v.1) as Pick, t.ink_3, 4.0), ((|v| v.0) as Pick, t.ink, 7.0)] {
            let measured: Vec<_> = s.history.iter().map(|&(m, oil, coolant)| (x(m), y(pick((oil, coolant))))).collect();
            if measured.len() > 1 {
                c.line(&measured, width * K, color, 1.0, None);
            }
            let ahead: Vec<_> = (0..).map(|i| now + i as f32 * 0.25).take_while(|m| *m <= CHART_MINUTES).filter_map(|m| Some((x(m), y(pick(s.estimate(m - now)?))))).collect();
            if ahead.len() > 1 {
                c.line(&ahead, width * K, color, 1.0, Some([4.0, 12.0]));
            }
        }
        if let Some((oil, coolant)) = s.estimate(0.0) {
            c.dot(x(now), y(oil), 11.0 * K, t.accent);
            // the names stand clear of each other, next to where the lines are now
            let (at, align) = if now > 11.0 { (x(now) - 20.0, Align::Right) } else { (x(now) + 20.0, Align::Left) };
            c.text(at, y(oil.min(coolant - 14.0)) + 24.0, "Oil", &name.align(align));
            let (line, name) = (y(80.0), y(coolant.max(oil + 4.0)) - 14.0);
            let name = if (line - 6.0..line + 24.0).contains(&name) { line - 10.0 } else { name };
            c.text(at, name, "Coolant", &small.align(align));
        }
    }

    fn menu(&self, c: &mut Canvas, s: &State) {
        const WIDE: f32 = W as f32 / (MENU_CLOSE + 1) as f32;
        let t = &self.t;
        for (i, (name, note)) in s.menu().into_iter().enumerate() {
            let (x, on) = (i as f32 * WIDE, i == s.focus);
            if on {
                c.rect(x, 0.0, WIDE, H as f32, t.accent);
            }
            if i < MENU_CLOSE {
                c.rect(x + WIDE - 2.0, 0.0, 2.0, H as f32, t.line);
            }
            let (y1, y2) = (c.baseline(358.3, 43.7, 38.0), c.baseline(410.0, 30.0, 24.0));
            c.text(x + 16.0, y1, name, &Text::new(38.0, 700, if on { t.on_accent } else { t.ink }));
            c.text(x + 16.0, y2, note, &Text::new(24.0, 400, if on { t.on_accent } else { t.ink_2 }));
        }
    }
}
