//! A pretend car for the computer. Idle is what the car log says; everything else is sample data.

use crate::engine::Values;
use crate::state::Mode;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sample {
    Idle,
    Driving,
    Cold,
    Hot,
    NoData,
    Speed(f32),
}

fn idle() -> Values {
    Values {
        rpm: Some(768.0),
        speed: Some(0.0),
        oil: Some(102.0),
        coolant: Some(96.0),
        fuel: Some(60.0),
        battery: Some(13.9),
        litres: None,
        charge: None,
        average: Some(8.1),
        boost: Some(-0.7),
        torque: Some(18.0),
        fuel_use: Some(0.8),
        intake: Some(67.0),
        rail: Some(134.0),
        odometer: Some(45685.7),
        running: Some(81.3),
    }
}

/// km/h per 1000 rpm in each gear.
const GEARS: [f32; 7] = [8.0, 14.0, 22.0, 31.0, 40.0, 48.0, 57.0];

/// The engine at a speed: Sport holds the gears, Eco Pro shifts early.
fn engine(speed: f32, pulling: bool, mode: Mode) -> Values {
    let shift = match (mode, pulling) {
        (Mode::Eco, true) => 2300.0,
        (Mode::Eco, false) => 1700.0,
        (Mode::Comfort, true) => 3700.0,
        (Mode::Comfort, false) => 2300.0,
        (Mode::Sport, true) => 6150.0,
        (Mode::Sport, false) => 4000.0,
    };
    let gear = GEARS.iter().find(|g| speed / **g * 1000.0 < shift).unwrap_or(&GEARS[6]);
    Values { speed: Some(speed), rpm: Some((speed / gear * 1000.0).max(900.0)), intake: Some(34.0), oil: Some(104.0), coolant: Some(98.0), ..idle() }
}

/// A 24 second loop: pull away through the gears, cruise, slow down.
fn driving(t: f32, mode: Mode) -> Values {
    let (top, time, hard) = match mode {
        Mode::Eco => (84.0, 5.5, 0.45),
        Mode::Comfort => (120.0, 4.5, 0.75),
        Mode::Sport => (178.0, 4.0, 1.0),
    };
    let (p, at) = (t.rem_euclid(24.0), |p: f32| top * (1.0 - (-p / time).exp()));
    let peak = at(12.0);
    let (speed, boost, torque, fuel_use, rail) = if p < 12.0 {
        (at(p), 1.2 * hard, 285.0 * hard, 30.0 * hard, 205.0)
    } else if p < 18.0 {
        (peak, 0.1, 70.0, 0.055 * peak, 140.0)
    } else {
        (peak * (1.0 - (p - 18.0) / 6.0), -0.7, 0.0, 0.0, 140.0)
    };
    Values { boost: Some(boost), torque: Some(torque), fuel_use: Some(fuel_use), rail: Some(rail), ..engine(speed, p < 12.0, mode) }
}

impl Sample {
    /// What the car would say `t` seconds after this sample started.
    pub fn values(self, t: f32, mode: Mode) -> Values {
        match self {
            Sample::Idle => Values { rpm: Some(768.0 + ((t * 1.7).sin() * 5.0).round()), ..idle() },
            Sample::Driving => driving(t, mode),
            Sample::Hot => Values { coolant: Some(118.0), oil: Some(126.0), ..driving(14.0, mode) },
            Sample::NoData => Values::default(),
            Sample::Cold => {
                let minutes = (1.5 + t * 6.0 / 60.0).min(15.0); // six times faster than real
                let (oil, coolant) = (12.0 + 90.0 * (1.0 - (-minutes / 6.0).exp()), 12.0 + 84.0 * (1.0 - (-minutes / 3.0).exp()));
                Values { rpm: Some(1150.0), oil: Some(oil), coolant: Some(coolant), intake: Some(9.0), running: Some(minutes), ..idle() }
            }
            Sample::Speed(speed) if speed <= 0.0 => idle(),
            Sample::Speed(speed) => {
                let load = (speed / 200.0).powi(2);
                Values { boost: Some(-0.6 + 1.5 * load), torque: Some(25.0 + 240.0 * load), fuel_use: Some(speed / 100.0 * (4.4 + 9.0 * load)), rail: Some(140.0 + 60.0 * load), ..engine(speed, false, mode) }
            }
        }
    }
}
