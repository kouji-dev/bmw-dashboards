//! What the app knows and which screen it shows. No drawing here.

use crate::engine::Values;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Comfort,
    Sport,
    Eco,
}

impl Mode {
    #[cfg(test)]
    pub const ALL: [Mode; 3] = [Mode::Comfort, Mode::Sport, Mode::Eco];
    pub fn name(self) -> &'static str {
        ["Comfort", "Sport", "Eco Pro"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Drive,
    Engine,
    WarmUp,
    Menu,
}

pub const DASHBOARDS: [Screen; 4] = [Screen::Home, Screen::Drive, Screen::Engine, Screen::WarmUp];
/// The menu shows the dashboards, a switch for the moving effects, and one entry that gives the screen back to BMW.
pub const MENU_EFFECTS: usize = DASHBOARDS.len();
pub const MENU_CLOSE: usize = MENU_EFFECTS + 1;

/// A value with its range on a scale, its normal range, and where it becomes a warning.
/// The normal ranges and warnings are proposals, not BMW figures.
pub struct Metric {
    pub label: &'static str,
    pub unit: &'static str,
    pub digits: usize,
    pub range: (f32, f32),
    pub normal: Option<(f32, f32)>,
    pub high: f32,
    pub low: f32,
    pub get: fn(&Values) -> Option<f32>,
}

const NONE: Metric = Metric { label: "", unit: "", digits: 0, range: (0.0, 1.0), normal: None, high: f32::INFINITY, low: f32::NEG_INFINITY, get: |_| None };
pub const COOLANT: Metric = Metric { label: "Coolant", unit: "°C", range: (0.0, 150.0), normal: Some((80.0, 110.0)), high: 115.0, get: |v| v.coolant, ..NONE };
pub const OIL: Metric = Metric { label: "Oil", unit: "°C", range: (0.0, 150.0), normal: Some((80.0, 120.0)), high: 130.0, get: |v| v.oil, ..NONE };
pub const BATTERY: Metric = Metric { label: "Battery", unit: "V", digits: 1, range: (10.0, 16.0), normal: Some((12.2, 15.0)), low: 11.8, get: |v| v.battery, ..NONE };
pub const FUEL: Metric = Metric { label: "Fuel", unit: "%", range: (0.0, 100.0), normal: Some((15.0, 100.0)), low: 8.0, get: |v| v.fuel, ..NONE };
/// Litres in a full tank of an X1 F48 xDrive (an sDrive has 51). Not read from the car.
const TANK: f32 = 61.0;
pub const LITRES: Metric = Metric { label: "Fuel", unit: "l", range: (0.0, TANK), normal: Some((8.0, TANK)), low: 5.0, get: |v| v.litres, ..NONE };
pub const TORQUE: Metric = Metric { label: "Torque", unit: "Nm", range: (0.0, 350.0), get: |v| v.torque, ..NONE };
pub const FUEL_USE: Metric = Metric { label: "Fuel use", unit: "l/h", digits: 1, range: (0.0, 40.0), get: |v| v.fuel_use, ..NONE };
pub const INTAKE: Metric = Metric { label: "Intake air", unit: "°C", range: (0.0, 100.0), normal: Some((0.0, 70.0)), get: |v| v.intake, ..NONE };
pub const RAIL: Metric = Metric { label: "Fuel pressure", unit: "bar", range: (0.0, 250.0), get: |v| v.rail, ..NONE };

impl Metric {
    pub fn is_bad(&self, value: Option<f32>) -> bool {
        value.is_some_and(|v| v >= self.high || v <= self.low)
    }
}

/// The value as text, a dash when there is none.
pub fn number(value: Option<f32>, digits: usize) -> String {
    let text = value.map_or("–".into(), |v| format!("{v:.digits$}"));
    let zero = text.trim_start_matches('-').chars().all(|c| c == '0' || c == '.');
    if zero { text.replace('-', "") } else { text.replace('-', "−") }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    TooHot,
    NoData,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Health {
    pub what: String,
    pub then: String,
    pub warning: bool,
    pub fine: bool,
}

/// How the oil and coolant warm up: they close in on these temperatures, with these times in minutes.
const OIL_WARM: (f32, f32) = (102.0, 6.0);
const COOLANT_WARM: (f32, f32) = (96.0, 3.0);
const OIL_READY: f32 = 80.0;
pub const CHART_MINUTES: f32 = 15.0;

pub struct State {
    pub values: Values,
    pub mode: Mode,
    pub screen: Screen,
    pub focus: usize,
    /// off: the car on Home and its road stand still, only the values change
    pub effects: bool,
    last: Screen,
    /// minutes, oil, coolant: measured since the app started
    pub history: Vec<(f32, f32, f32)>,
}

impl State {
    pub fn new(mode: Mode, screen: Screen) -> Self {
        Self { values: Values::default(), mode, screen, focus: 0, effects: true, last: Screen::Home, history: Vec::new() }
    }

    pub fn update(&mut self, values: Values) {
        self.values = values;
        if let (Some(minutes), Some(oil), Some(coolant)) = (values.running, values.oil, values.coolant) {
            let before = self.history.last().map(|p| p.0);
            if before.is_some_and(|b| minutes < b) {
                self.history.clear(); // the engine was started again
            }
            if minutes <= CHART_MINUTES && before.is_none_or(|b| minutes < b || minutes - b > 0.08) {
                self.history.push((minutes, oil, coolant));
            }
        }
    }

    pub fn notice(&self) -> Option<Notice> {
        if self.values == Values::default() {
            Some(Notice::NoData)
        } else if COOLANT.is_bad(self.values.coolant) {
            Some(Notice::TooHot)
        } else {
            None
        }
    }

    /// Revs to stay under: from 3000 with oil at 20 °C or less to 6500 at 80 °C (a proposal).
    pub fn rev_limit(&self) -> f32 {
        self.values.oil.map_or(6500.0, |oil| 3000.0 + ((oil - 20.0) / 60.0).clamp(0.0, 1.0) * 3500.0)
    }

    /// Home's one line: the first thing that needs attention.
    pub fn health(&self) -> Health {
        let say = |what: &str, then: &str, warning, fine| Health { what: what.into(), then: then.into(), warning, fine };
        if self.values == Values::default() {
            return say("No data from the engine.", "Trying to reconnect.", false, false);
        }
        for m in [&COOLANT, &OIL, &BATTERY, self.fuel()] {
            let value = (m.get)(&self.values);
            if m.is_bad(value) {
                let how = if value >= Some(m.high) { "too hot" } else { "low" };
                return say(&format!("{} is {how}.", m.label), "Ease off and check it.", true, false);
            }
        }
        if self.values.oil.is_none() || self.values.coolant.is_none() {
            return say("Reading the engine.", "Some values are still missing.", false, false);
        }
        if self.values.oil < Some(OIL_READY) {
            return say("Engine is cold.", "Keep the revs low for now.", false, false);
        }
        // names only what was read
        let read: Vec<_> = [&OIL, &COOLANT, &BATTERY, self.fuel()].iter().filter(|m| (m.get)(&self.values).is_some()).map(|m| m.label.to_lowercase()).collect();
        let (last, first) = read.split_last().expect("oil was read");
        let mut then = format!("{} and {last} are fine.", first.join(", "));
        then[..1].make_ascii_uppercase();
        say("Ready to drive.", &then, false, true)
    }

    /// The tank in litres, and its unit with the percent. The engine computer's percent is finer than BMW's whole litres.
    pub fn fuel_shown(&self) -> (String, String) {
        let (percent, litres) = (self.values.fuel, self.values.litres);
        let litres = percent.map(|p| p / 100.0 * TANK).or(litres);
        let Some(l) = litres else { return (number(None, 0), "l".into()) };
        (number(litres, if l.fract() == 0.0 { 0 } else { 2 }), format!("l · {:.0} %", percent.unwrap_or(l / TANK * 100.0).min(100.0)))
    }

    /// The tank as this car tells it.
    pub fn fuel(&self) -> &'static Metric {
        if self.values.fuel.is_none() && self.values.litres.is_some() { &LITRES } else { &FUEL }
    }

    /// Minutes until the oil is warm, by our own estimate. `Some(0)`: it is warm.
    pub fn minutes_left(&self) -> Option<u32> {
        let (goal, time) = OIL_WARM;
        self.values.oil.map(|oil| if oil >= OIL_READY { 0 } else { (time * ((goal - oil) / (goal - OIL_READY)).ln()).ceil() as u32 })
    }

    /// Oil and coolant so many minutes from now, by the same estimate.
    pub fn estimate(&self, ahead: f32) -> Option<(f32, f32)> {
        let to = |now: f32, (goal, time): (f32, f32)| goal + (now - goal) * (-ahead / time).exp();
        Some((to(self.values.oil?, OIL_WARM), to(self.values.coolant?, COOLANT_WARM)))
    }

    pub fn menu(&self) -> [(&'static str, &'static str); MENU_CLOSE + 1] {
        let oil = match self.values.oil {
            None => "No data",
            Some(oil) if oil >= OIL_READY => "Oil is warm",
            Some(_) => "Oil is cold",
        };
        [("Home", "Your X1"), ("Drive", "Speed and revs"), ("Engine", "Boost and torque"), ("Warm-up", oil), ("Effects", if self.effects { "On" } else { "Off" }), ("iDrive", "Close my apps")]
    }

    /// What someone typed, in place of the knob when opened from the installer. False: close the app.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn typed(&mut self, word: &str) -> bool {
        match word {
            "left" => self.turn(-1),
            "right" => self.turn(1),
            "press" => return self.press(),
            "back" => return self.back(),
            "comfort" => self.mode = Mode::Comfort,
            "sport" => self.mode = Mode::Sport,
            "eco" => self.mode = Mode::Eco,
            "close" => return false,
            _ => eprintln!("'{word}' is unknown: left, right, press, back, comfort, sport, eco, close"),
        }
        true
    }

    /// The knob: turn changes the dashboard, or the choice in the menu.
    pub fn turn(&mut self, step: i32) {
        let n = DASHBOARDS.len() as i32;
        match DASHBOARDS.iter().position(|s| *s == self.screen) {
            Some(i) => self.screen = DASHBOARDS[(i as i32 + step).rem_euclid(n) as usize],
            None => self.focus = (self.focus as i32 + step).clamp(0, MENU_CLOSE as i32) as usize,
        }
    }

    /// The knob is on this row of iDrive's own list behind us: the same as our menu.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn row(&mut self, row: usize) {
        let i = row.saturating_sub(1);
        match self.screen {
            Screen::Menu => self.focus = i.min(MENU_CLOSE),
            _ => self.screen = DASHBOARDS[i.min(DASHBOARDS.len() - 1)],
        }
    }

    /// The knob pressed on a row. False: close the app.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn press_row(&mut self, row: usize) -> bool {
        self.row(row);
        let go_on = self.press();
        self.row(row);
        go_on
    }

    /// The knob pressed. False: close the app.
    pub fn press(&mut self) -> bool {
        match DASHBOARDS.iter().position(|s| *s == self.screen) {
            Some(i) => {
                self.last = self.screen;
                self.focus = i;
                self.screen = Screen::Menu;
            }
            None if self.focus == MENU_CLOSE => return false,
            None if self.focus == MENU_EFFECTS => self.effects = !self.effects,
            None => self.screen = DASHBOARDS[self.focus],
        }
        true
    }

    /// The back button. False: close the app.
    pub fn back(&mut self) -> bool {
        let menu = self.screen == Screen::Menu;
        if menu {
            self.screen = self.last;
        }
        menu
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(change: impl Fn(&mut Values)) -> State {
        let mut v = Values { rpm: Some(768.0), speed: Some(0.0), oil: Some(102.0), coolant: Some(96.0), fuel: Some(60.0), battery: Some(13.9), ..Values::default() };
        change(&mut v);
        let mut s = State::new(Mode::Comfort, Screen::Home);
        s.update(v);
        s
    }

    #[test]
    fn health_says_the_most_important_thing() {
        assert!(with(|_| {}).health().fine);
        assert_eq!(with(|v| (v.coolant, v.fuel) = (Some(118.0), Some(5.0))).health().what, "Coolant is too hot.");
        assert_eq!(with(|v| v.battery = Some(11.6)).health().what, "Battery is low.");
        assert_eq!(with(|v| v.oil = Some(30.0)).health().what, "Engine is cold.");
        // never "fine" about something we have not read
        let missing = with(|v| v.oil = None).health();
        assert!(!missing.fine && !missing.warning);
        assert_eq!(with(|_| {}).health().then, "Oil, coolant, battery and fuel are fine.");
        assert_eq!(with(|v| (v.battery, v.fuel) = (None, None)).health().then, "Oil and coolant are fine.");
        assert_eq!(with(|v| (v.fuel, v.litres) = (None, Some(4.0))).health().what, "Fuel is low.");
        assert_eq!(State::new(Mode::Sport, Screen::Home).health().what, "No data from the engine.");
    }

    #[test]
    fn cold_oil_lowers_the_rev_limit() {
        assert_eq!(with(|v| v.oil = Some(-10.0)).rev_limit(), 3000.0);
        assert_eq!(with(|v| v.oil = Some(50.0)).rev_limit(), 4750.0);
        assert_eq!(with(|v| v.oil = Some(110.0)).rev_limit(), 6500.0);
    }

    #[test]
    fn the_knob_reaches_every_screen_and_closes_only_when_asked() {
        let mut s = with(|_| {});
        for expected in [Screen::Drive, Screen::Engine, Screen::WarmUp, Screen::Home] {
            s.turn(1);
            assert_eq!(s.screen, expected);
        }
        s.turn(-1);
        assert!(s.press() && s.screen == Screen::Menu && s.focus == 3);
        assert!(s.back() && s.screen == Screen::WarmUp);
        assert!(s.press());
        s.turn(9);
        assert_eq!(s.focus, MENU_CLOSE);
        assert!(!s.press());
        s.turn(-9);
        assert!(s.press() && s.screen == Screen::Home);
        assert!(!s.back());
        // the same by typing
        assert!(s.typed("right") && s.screen == Screen::Drive);
        assert!(s.typed("press") && s.typed("left") && s.typed("press") && s.screen == Screen::Home);
        assert!(s.typed("eco") && s.mode == Mode::Eco && s.typed("nonsense"));
        assert!(!s.typed("back") && !s.typed("close"));
    }

    #[test]
    fn the_menu_switches_the_effects() {
        let mut s = with(|_| {});
        assert!(s.effects && s.press_row(1) && s.press_row(MENU_EFFECTS + 1));
        assert!(!s.effects && s.screen == Screen::Menu && s.menu()[MENU_EFFECTS] == ("Effects", "Off"));
        assert!(s.press() && s.effects && s.back());
    }

    #[test]
    fn warm_up_keeps_measurements_and_restarts_with_the_engine() {
        let mut s = with(|v| (v.running, v.oil, v.coolant) = (Some(2.0), Some(37.5), Some(53.0)));
        let left = s.minutes_left().unwrap();
        assert!((6..=7).contains(&left), "{left}");
        s.update(Values { running: Some(2.01), ..s.values });
        s.update(Values { running: Some(3.0), ..s.values });
        assert_eq!(s.history.len(), 2);
        s.update(Values { running: Some(0.1), ..s.values });
        assert_eq!(s.history.len(), 1);
        assert_eq!(with(|_| {}).minutes_left(), Some(0));
        assert_eq!(with(|v| v.oil = None).minutes_left(), None);
    }

    #[test]
    fn numbers_never_invent_a_value() {
        assert_eq!(number(None, 1), "–");
        assert_eq!(number(Some(-0.7), 1), "−0.7");
        assert_eq!(number(Some(-0.04), 1), "0.0");
        assert_eq!(number(Some(13.96), 1), "14.0");
        let shown = |fuel, litres| with(|v| (v.fuel, v.litres) = (fuel, litres)).fuel_shown();
        assert_eq!(shown(None, Some(37.0)), ("37".into(), "l · 61 %".into()), "whole litres stay whole");
        assert_eq!(shown(Some(59.607), Some(37.0)), ("36.36".into(), "l · 60 %".into()), "the engine is finer");
        assert_eq!(shown(None, None), ("–".into(), "l".into()));
    }
}
