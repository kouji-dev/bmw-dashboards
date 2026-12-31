//! What iDrive tells us through plugin/plugin.rs, line by line, and what follows from it: the car's values, the knob,
//! and whether we may cover the screen. Formats: docs/car-log.md, section 3.
//!
//! - `{"gear":3}` and so on: a message of BMW's data service, as it is
//! - `focus 1`, `focus 0`: the driver opened or left our entry
//! - `open 2`, `press 2`: the knob was pressed on this row, before or after we started

use crate::engine::Values;
use crate::state::{MENU_CLOSE, Mode, State};

/// iDrive numbers the screens of added apps from here. Everything below is BMW's own: a call, a warning, the menu.
const ADDED_APPS: f32 = 50000.0;
/// BMW's own picture of a new driving mode. We show the mode ourselves, so this one screen we do cover.
const MODE_SCREEN: f32 = 1695.0;
/// Seconds that picture may keep the knob; the plugin has asked for it back by then.
const MODE_SECONDS: f32 = 10.0;
/// Seconds to learn why the knob was taken: iDrive names the new screen a moment later.
const WHY_SECONDS: f32 = 0.5;
const REVERSE: f32 = 2.0;
const PARKING_PICTURE: f32 = 1.0;
/// of iDrive's list behind us, the same as our menu
const ROWS: f32 = MENU_CLOSE as f32 + 1.0;

#[derive(Default)]
pub struct Idrive {
    pub values: Values,
    /// seconds since the start, set from outside
    pub clock: f32,
    /// until when we stay without the knob
    stay: f32,
    mode: Option<u8>,
    focus: bool,
    screen: Option<f32>,
    gear: Option<f32>,
    parking: Option<f32>,
}

/// The number after `"key":`. BMW writes some numbers as text.
fn number(line: &str, key: &str) -> Option<f32> {
    let rest = line.split_once(&format!("\"{key}\""))?.1.trim_start().strip_prefix(':')?.trim_start_matches([' ', '"']);
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

impl Idrive {
    /// False: close.
    pub fn hear(&mut self, line: &str, state: &mut State) -> bool {
        // what BMW sends instead of a value is outside of these
        let known = |key: &str, from: f32, to: f32| number(line, key).filter(|n| (from..=to).contains(n));
        let word = line.split_once(' ').and_then(|(word, n)| Some((word, n.parse::<usize>().ok()?)));
        let v = &mut self.values;
        match (line.strip_prefix("{\"").and_then(|l| l.split('"').next()), word) {
            (Some("gear"), _) => self.gear = known("gear", 1.0, 16.0),
            (Some("PDCStatus"), _) => self.parking = known("PDCStatus", 0.0, 254.0),
            (Some("speedActual"), _) => v.speed = known("speedActual", 0.0, 400.0),
            (Some("RPMSpeed"), _) => v.rpm = known("RPMSpeed", 0.0, 10000.0),
            (Some("temperature"), _) => (v.coolant, v.oil) = (known("engine", -60.0, 200.0), known("oil", -60.0, 200.0)),
            (Some("torque"), _) => v.torque = known("torque", -1000.0, 1000.0),
            (Some("fuel"), _) => v.litres = known("tanklevel", 0.0, 200.0),
            (Some("odometer"), _) => v.odometer = known("odometer", 0.0, 2e6),
            // 1 stands for litres per 100 km; a car set to miles per gallon shows a dash
            (Some("averageConsumption"), _) => {
                let litres = number(line, "unit") == Some(1.0);
                v.average = known("averageConsumption1", 0.1, 99.9).or(known("averageConsumption2", 0.1, 99.9)).filter(|_| litres);
            }
            (Some("battery"), _) => v.charge = known("battery", 0.0, 100.0),
            (Some("mode"), _) => {
                let mode = known("mode", 2.0, 9.0).map(|m| m as u8);
                match mode {
                    Some(2 | 3 | 9) => state.mode = Mode::Comfort,
                    Some(4 | 5) => state.mode = Mode::Sport,
                    Some(7 | 8) => state.mode = Mode::Eco,
                    _ => {} // not known: stay as we are
                }
                if mode.is_some() && self.mode.is_some() && mode != self.mode {
                    self.new_mode();
                }
                self.mode = mode.or(self.mode);
            }
            (Some("graphicalContext"), _) => {
                self.screen = number(line, "visibleContext");
                if self.screen == Some(MODE_SCREEN) {
                    self.new_mode(); // the knob chooses the mode there, not our dashboard
                } else if let Some(row) = known("listIndex", 1.0, ROWS).filter(|_| self.may_show().is_ok()) {
                    state.row(row as usize);
                }
            }
            (None, Some(("focus", on))) => {
                if self.focus && on == 0 {
                    self.stay = self.stay.max(self.clock + WHY_SECONDS);
                }
                self.focus = on == 1;
                self.screen = None; // iDrive says which one is open a moment later
            }
            (None, Some(("open", row))) => state.row(row),
            (None, Some(("press", row))) if self.may_show().is_ok() => return state.press_row(row),
            _ => {} // also {"error":401}: this car does not have it
        }
        true
    }

    /// Stay through BMW's picture of it, if we are open.
    fn new_mode(&mut self) {
        if self.focus || self.clock < self.stay {
            self.stay = self.clock + MODE_SECONDS;
        }
    }

    /// Whether we may cover the screen, or why not. The reversing camera and iDrive's own screens always come first,
    /// but for the one that shows a new driving mode.
    pub fn may_show(&self) -> Result<(), &'static str> {
        if !self.focus && self.clock >= self.stay {
            Err("our entry is not open")
        } else if self.gear == Some(REVERSE) {
            Err("reverse gear")
        } else if self.parking == Some(PARKING_PICTURE) {
            Err("parking sensors")
        } else if self.screen.is_some_and(|s| s < ADDED_APPS && s != MODE_SCREEN) {
            Err("another screen of iDrive")
        } else if self.gear.is_none() && self.values.speed != Some(0.0) {
            Err("the car tells neither its gear nor that it stands still")
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{MENU_EFFECTS, Screen};

    fn told(lines: &[&str]) -> (Idrive, State) {
        let (mut i, mut s) = (Idrive::default(), State::new(Mode::Comfort, Screen::Home));
        lines.iter().for_each(|l| assert!(i.hear(l, &mut s), "{l}"));
        (i, s)
    }

    #[test]
    fn reads_the_cars_messages() {
        let (i, s) = told(&[
            r#"{"RPMSpeed":1929}"#, r#"{"speedActual":87}"#, r#"{"temperature":{"engine":96,"oil":102}}"#, r#"{"torque":-39}"#,
            r#"{"fuel":{"range":498,"reserve":0,"tanklevel":37}}"#, r#"{"odometer":45685}"#, r#"{"mode":4}"#, r#"{"battery":81}"#,
            r#"{"averageConsumption":{"averageConsumption1":8.1,"averageConsumption2":4093.0,"unit":1}}"#,
        ]);
        assert_eq!(i.values, Values { rpm: Some(1929.0), speed: Some(87.0), coolant: Some(96.0), oil: Some(102.0), torque: Some(-39.0), litres: Some(37.0), charge: Some(81.0), average: Some(8.1), odometer: Some(45685.0), ..Values::default() });
        assert_eq!(s.mode, Mode::Sport);
        // what stands for "no value" removes the old one, and nonsense changes nothing
        let (i, s) = told(&[
            r#"{"speedActual":87}"#, r#"{"speedActual":65535}"#, r#"{"temperature":{"engine":255,"oil":255}}"#, r#"{"torque":-32768}"#, r#"{"battery":255}"#, r#"{"averageConsumption":{"averageConsumption1":27.2,"averageConsumption2":4093.0,"unit":3}}"#, r#"{"mode":7}"#, r#"{"mode":15}"#,
            r#"{"error":401}"#, "", "focus", "focus x", "{", r#"{"gear""#, r#"{"odometer":}"#, r#"{"keyPosition":{"terminalStatus":10}}"#,
            // listened to for the notes only, see plugin.rs
            r#"{"temperatureExterior":9}"#, r#"{"doors":{"driver":1}}"#, r#"{"lights":3}"#,
        ]);
        assert_eq!((i.values, s.mode), (Values::default(), Mode::Eco));
    }

    #[test]
    fn covers_the_screen_only_when_it_may() {
        let open = ["focus 1", r#"{"gear":3}"#];
        for (then, may) in [
            (vec![], true),
            (vec![r#"{"gear":2}"#], false),
            (vec![r#"{"gear":2}"#, r#"{"gear":5}"#], true),
            (vec![r#"{"PDCStatus":1}"#], false),
            (vec![r#"{"PDCStatus":1}"#, r#"{"PDCStatus":2}"#], true),
            (vec![r#"{"graphicalContext":{"visibleContext":510,"listIndex":0}}"#], false),
            (vec![r#"{"graphicalContext":{"visibleContext":50000,"listIndex":0}}"#], true),
            // left for a call, and back again
            (vec![r#"{"graphicalContext":{"visibleContext":638}}"#, "focus 0", "focus 1"], true),
            (vec![r#"{"speedActual":130}"#], true),
        ] {
            let lines: Vec<_> = open.into_iter().chain(then).collect();
            assert_eq!(told(&lines).0.may_show().is_ok(), may, "{lines:?}");
        }
        // without the gear we could cover the camera: only at a standstill
        for (speed, may) in [(r#"{"speedActual":0}"#, true), (r#"{"speedActual":3}"#, false), (r#"{"error":401}"#, false)] {
            assert_eq!(told(&["focus 1", r#"{"gear":255}"#, speed]).0.may_show().is_ok(), may, "{speed}");
        }
    }

    #[test]
    fn a_new_driving_mode_does_not_close_us() {
        let popup = r#"{"graphicalContext":{"visibleContext":1695,"listIndex":3}}"#;
        let open = ["focus 1", r#"{"gear":5}"#, r#"{"mode":3}"#];
        for lines in [["focus 0", popup, r#"{"mode":4}"#], [r#"{"mode":4}"#, "focus 0", popup], [popup, r#"{"mode":4}"#, "focus 0"]] {
            let (mut i, mut s) = told(&open);
            i.clock = 5.0;
            for line in lines {
                assert!(i.hear(line, &mut s) && i.may_show().is_ok(), "{line}");
            }
            assert_eq!((s.mode, s.screen), (Mode::Sport, Screen::Home), "the knob chooses the mode, not the dashboard");
            i.clock = 14.0;
            assert!(i.may_show().is_ok());
            // the camera and a call still come first, and nobody stays for ever
            assert!(i.hear(r#"{"gear":2}"#, &mut s) && i.may_show().is_err() && i.hear(r#"{"gear":5}"#, &mut s));
            i.clock = 15.1;
            assert!(i.may_show().is_err());
            assert!(i.hear("focus 1", &mut s) && i.may_show().is_ok());
            assert!(i.hear(popup, &mut s) && i.hear(r#"{"graphicalContext":{"visibleContext":510}}"#, &mut s) && i.may_show().is_err());
        }
        // left by the driver: gone after a moment, and a new mode does not bring us back
        let (mut i, mut s) = told(&open);
        assert!(i.hear("focus 0", &mut s) && i.may_show().is_ok());
        i.clock = 0.6;
        assert!(i.hear(r#"{"mode":4}"#, &mut s) && i.hear(popup, &mut s) && i.may_show().is_err());
    }

    #[test]
    fn the_knob_moves_through_the_rows() {
        let row = |n: u8| format!(r#"{{"graphicalContext":{{"visibleContext":50000,"focusIndex":110000,"listIndex":{n},"widgetType":"LT_Button_A4A"}}}}"#);
        let (mut i, mut s) = told(&["focus 1", r#"{"gear":3}"#, "open 2"]);
        assert_eq!(s.screen, Screen::Drive);
        for (n, screen) in [(3, Screen::Engine), (4, Screen::WarmUp), (5, Screen::WarmUp), (6, Screen::WarmUp), (1, Screen::Home)] {
            assert!(i.hear(&row(n), &mut s) && s.screen == screen, "{n}");
        }
        assert!(i.hear("press 1", &mut s) && (s.screen, s.focus) == (Screen::Menu, 0));
        assert!(i.hear(&row(5), &mut s) && (s.screen, s.focus) == (Screen::Menu, MENU_EFFECTS));
        assert!(i.hear("press 5", &mut s) && !s.effects && s.screen == Screen::Menu);
        assert!(i.hear(&row(6), &mut s) && s.focus == MENU_CLOSE);
        assert!(!i.hear("press 6", &mut s), "the last row gives the screen back");
        assert!(i.hear("press 3", &mut s) && s.screen == Screen::Engine);
        // out of sight, the knob moves something else
        assert!(i.hear(r#"{"gear":2}"#, &mut s) && i.hear("press 3", &mut s) && i.hear(&row(1), &mut s));
        assert_eq!(s.screen, Screen::Engine);
    }
}
