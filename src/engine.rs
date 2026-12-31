//! Reads the engine computer over HSFZ (docs/car-log.md, section 2). Read-only by construction: the only thing
//! that can be sent is `request(Pid)`, and every `Pid` is a service 01 question ("show current data").

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Everything the dashboards can show. `None`: not received, shown as a dash, never as an old value.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Values {
    pub rpm: Option<f32>,
    pub speed: Option<f32>,
    pub oil: Option<f32>,
    pub coolant: Option<f32>,
    /// percent of the tank
    pub fuel: Option<f32>,
    /// the same from BMW's data service, which does not know percent
    pub litres: Option<f32>,
    pub battery: Option<f32>,
    /// percent, from BMW's data service, which does not know volts
    pub charge: Option<f32>,
    /// bar above the air outside
    pub boost: Option<f32>,
    pub torque: Option<f32>,
    /// litres per hour
    pub fuel_use: Option<f32>,
    /// litres per 100 km, the average of the car's own trip computer
    pub average: Option<f32>,
    pub intake: Option<f32>,
    /// bar
    pub rail: Option<f32>,
    pub odometer: Option<f32>,
    /// minutes since the engine started
    pub running: Option<f32>,
}

impl Values {
    /// These, and from `other` what is missing here.
    pub fn or(self, other: Self) -> Self {
        Self {
            rpm: self.rpm.or(other.rpm),
            speed: self.speed.or(other.speed),
            oil: self.oil.or(other.oil),
            coolant: self.coolant.or(other.coolant),
            fuel: self.fuel.or(other.fuel),
            litres: self.litres.or(other.litres),
            battery: self.battery.or(other.battery),
            charge: self.charge.or(other.charge),
            boost: self.boost.or(other.boost),
            torque: self.torque.or(other.torque),
            fuel_use: self.fuel_use.or(other.fuel_use),
            average: self.average.or(other.average),
            intake: self.intake.or(other.intake),
            rail: self.rail.or(other.rail),
            odometer: self.odometer.or(other.odometer),
            running: self.running.or(other.running),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Pid {
    Coolant = 0x05,
    IntakePressure = 0x0B,
    Rpm = 0x0C,
    Speed = 0x0D,
    Intake = 0x0F,
    Running = 0x1F,
    Rail = 0x23,
    Fuel = 0x2F,
    OutsidePressure = 0x33,
    Battery = 0x42,
    Oil = 0x5C,
    TorquePercent = 0x62,
    TorqueReference = 0x63,
    FuelFlow = 0x9D,
    Odometer = 0xA6,
}

/// Asked in turn, one after each pair of rpm and speed. Boost and torque need two answers each.
const SLOW: [Pid; 13] = [
    Pid::IntakePressure,
    Pid::TorquePercent,
    Pid::FuelFlow,
    Pid::Oil,
    Pid::Coolant,
    Pid::Rail,
    Pid::Intake,
    Pid::Battery,
    Pid::Fuel,
    Pid::OutsidePressure,
    Pid::TorqueReference,
    Pid::Odometer,
    Pid::Running,
];

const REQUEST_OR_ANSWER: u16 = 1;
const US: u8 = 0xF4;
const ENGINE: u8 = 0x12;

fn request(pid: Pid) -> [u8; 10] {
    [0, 0, 0, 4, 0, 1, US, ENGINE, 0x01, pid as u8]
}

/// The value of an answer, or `None` when it is shorter than its formula needs.
fn decode(pid: Pid, d: &[u8]) -> Option<f32> {
    let a = *d.first()? as f32;
    let word = || Some(u16::from_be_bytes([d[0], *d.get(1)?]) as f32);
    Some(match pid {
        Pid::Coolant | Pid::Intake | Pid::Oil => a - 40.0,
        Pid::IntakePressure | Pid::OutsidePressure | Pid::Speed => a,
        Pid::Rpm => word()? / 4.0,
        Pid::Running => word()? / 60.0,
        Pid::Rail => word()? * 10.0 / 100.0,
        Pid::Fuel => a / 2.55,
        Pid::Battery => word()? / 1000.0,
        Pid::TorquePercent => a - 125.0,
        Pid::TorqueReference => word()?,
        Pid::FuelFlow => word()? / 50.0 * 3600.0 / 745.0,
        Pid::Odometer => u32::from_be_bytes(d.get(..4)?.try_into().ok()?) as f32 / 10.0,
    })
}

/// Reads one HSFZ message: its kind, then source, target and data.
fn message(from: &mut impl Read) -> io::Result<(u16, Vec<u8>)> {
    let mut head = [0; 6];
    from.read_exact(&mut head)?;
    let length = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
    if length > 4096 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message too long, not an engine answer"));
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body)?;
    Ok((u16::from_be_bytes([head[4], head[5]]), body))
}

/// Asks for one value. `Ok(None)`: the engine refused it or sent something unreadable.
fn ask(line: &mut (impl Read + Write), pid: Pid) -> io::Result<Option<f32>> {
    line.write_all(&request(pid))?;
    // receipts, "please wait" and late answers to an earlier question come in between
    for _ in 0..32 {
        let (kind, body) = message(line)?;
        if kind != REQUEST_OR_ANSWER || body.first() != Some(&ENGINE) {
            continue;
        }
        match body.get(2..).unwrap_or(&[]) {
            [0x41, id, data @ ..] if *id == pid as u8 => return Ok(decode(pid, data)),
            [0x7F, 0x01, 0x78, ..] => {}
            [0x7F, 0x01, ..] => return Ok(None),
            _ => {}
        }
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, "no answer among 32 messages"))
}

#[derive(Default)]
struct Reading {
    values: Values,
    intake_pressure: Option<f32>,
    outside_pressure: Option<f32>,
    torque_percent: Option<f32>,
    torque_reference: Option<f32>,
}

impl Reading {
    fn store(&mut self, pid: Pid, value: Option<f32>) {
        let v = &mut self.values;
        match pid {
            Pid::Rpm => v.rpm = value,
            Pid::Speed => v.speed = value,
            Pid::Coolant => v.coolant = value,
            Pid::Oil => v.oil = value,
            Pid::Intake => v.intake = value,
            Pid::Fuel => v.fuel = value,
            Pid::Battery => v.battery = value,
            Pid::Rail => v.rail = value,
            Pid::FuelFlow => v.fuel_use = value,
            Pid::Odometer => v.odometer = value,
            Pid::Running => v.running = value,
            Pid::IntakePressure => self.intake_pressure = value,
            Pid::OutsidePressure => self.outside_pressure = value,
            Pid::TorquePercent => self.torque_percent = value,
            Pid::TorqueReference => self.torque_reference = value,
        }
        v.boost = self.intake_pressure.zip(self.outside_pressure).map(|(inside, outside)| (inside - outside) / 100.0);
        v.torque = self.torque_percent.zip(self.torque_reference).map(|(percent, full)| percent / 100.0 * full);
    }
}

/// The live values, kept up to date by a thread of its own.
pub struct Engine(Arc<Mutex<Values>>);

impl Engine {
    pub fn connect(address: SocketAddr) -> Self {
        Self::keep_reading(move || Ok(address))
    }

    /// For the car itself: looks for the gateway, whose address may change.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn search() -> Self {
        Self::keep_reading(|| find("169.254.255.255:6811").or_else(|why| neighbour(&std::fs::read_to_string("/proc/net/arp")?).ok_or(why)))
    }

    fn keep_reading(address: impl Fn() -> io::Result<SocketAddr> + Send + 'static) -> Self {
        let shared = Arc::new(Mutex::new(Values::default()));
        let out = shared.clone();
        thread::spawn(move || {
            let mut pause = 1;
            loop {
                let Err(why) = address().and_then(|a| read_forever(a, &out));
                let before = std::mem::take(&mut *out.lock().unwrap()); // no data is better than old data
                pause = if before == Values::default() { (pause * 2).min(30) } else { 1 };
                eprintln!("engine: {why}; trying again in {pause} s");
                thread::sleep(Duration::from_secs(pause));
            }
        });
        Self(shared)
    }

    pub fn values(&self) -> Values {
        *self.0.lock().unwrap()
    }
}

/// Asks everyone on the car's network who they are, as BMW's own workshop software does; the gateway is number 10.
fn find(everyone: &str) -> io::Result<SocketAddr> {
    let line = UdpSocket::bind("0.0.0.0:0")?;
    line.set_broadcast(true)?;
    line.set_read_timeout(Some(Duration::from_secs(2)))?;
    line.send_to(&[0, 0, 0, 0, 0, 0x11], everyone)?;
    for _ in 0..16 {
        let mut answer = [0; 512];
        let (long, from) = line.recv_from(&mut answer).map_err(|e| io::Error::new(e.kind(), format!("no gateway answers ({e})")))?;
        if answer[..long].get(6..).is_some_and(|text| text.starts_with(b"DIAGADR10")) {
            return Ok(SocketAddr::new(from.ip(), 6801));
        }
    }
    Err(io::Error::other("only others answer, not the gateway"))
}

/// The gateway may not answer the question above from in here: then whoever is known on the car's network and listens
/// where only a gateway does. `known` is Linux's own list, one line each: address, kind, flags, and so on.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn neighbour(known: &str) -> Option<SocketAddr> {
    let addresses = known.lines().filter_map(|l| l.split_whitespace().next()?.parse::<std::net::Ipv4Addr>().ok());
    addresses.filter(|a| a.is_link_local()).map(|a| SocketAddr::new(a.into(), 6801)).find(|a| TcpStream::connect_timeout(a, Duration::from_millis(500)).is_ok())
}

fn read_forever(address: SocketAddr, out: &Mutex<Values>) -> io::Result<std::convert::Infallible> {
    let mut line = TcpStream::connect_timeout(&address, Duration::from_secs(2))?;
    line.set_read_timeout(Some(Duration::from_secs(1)))?;
    line.set_write_timeout(Some(Duration::from_secs(1)))?;
    line.set_nodelay(true)?;
    let mut now = Reading::default();
    for slow in SLOW.iter().cycle() {
        for pid in [Pid::Rpm, Pid::Speed, *slow] {
            let value = ask(&mut line, pid)?;
            now.store(pid, value);
        }
        *out.lock().unwrap() = now.values;
    }
    unreachable!("the cycle never ends")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// The answers the car really gave on 2026-12-28 (docs/car-log.md, section 2).
    const LOG: [(Pid, &[u8], f32); 15] = [
        (Pid::Coolant, &[0x88], 96.0),
        (Pid::IntakePressure, &[0x1e], 30.0),
        (Pid::Rpm, &[0x0b, 0xf6], 765.5),
        (Pid::Speed, &[0x00], 0.0),
        (Pid::Intake, &[0x6b], 67.0),
        (Pid::Running, &[0x13, 0x0f], 81.3),
        (Pid::Rail, &[0x05, 0x3e], 134.2),
        (Pid::Fuel, &[0x99], 60.0),
        (Pid::OutsidePressure, &[0x64], 100.0),
        (Pid::Battery, &[0x36, 0x88], 13.96),
        (Pid::Oil, &[0x8e], 102.0),
        (Pid::TorquePercent, &[0x83], 6.0),
        (Pid::TorqueReference, &[0x01, 0x33], 307.0),
        (Pid::FuelFlow, &[0x00, 0x08, 0x00, 0x08], 0.773),
        (Pid::Odometer, &[0x00, 0x06, 0xf8, 0x99], 45685.7),
    ];

    #[test]
    fn finds_the_gateway_among_others() {
        let car = UdpSocket::bind("127.0.0.1:0").unwrap();
        let everyone = car.local_addr().unwrap().to_string();
        let answers = thread::spawn(move || {
            let mut question = [0; 16];
            let (long, from) = car.recv_from(&mut question).unwrap();
            assert_eq!(question[..long], [0, 0, 0, 0, 0, 0x11]);
            for text in ["", "\0\0\0\x32\0\x11DIAGADR63BMWMAC", "\0\0\0\x32\0\x11DIAGADR10BMWMAC"] {
                car.send_to(text.as_bytes(), from).unwrap();
            }
        });
        assert_eq!(find(&everyone).unwrap(), "127.0.0.1:6801".parse().unwrap());
        answers.join().unwrap();
    }

    /// A pretend connection: remembers what was sent, gives the prepared bytes.
    #[derive(Default)]
    struct Line {
        sent: Vec<u8>,
        answers: VecDeque<u8>,
    }
    impl Read for Line {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            self.answers.read(out)
        }
    }
    impl Write for Line {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.sent.extend(data);
            Ok(data.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn answer(kind: u8, data: &[u8]) -> Vec<u8> {
        let mut m = vec![0, 0, 0, data.len() as u8 + 2, 0, kind, ENGINE, US];
        m.extend(data);
        m
    }

    #[test]
    fn decodes_what_the_car_sent() {
        for (pid, raw, expected) in LOG {
            let got = decode(pid, raw).unwrap();
            assert!((got - expected).abs() < expected.abs() * 0.001 + 0.05, "{pid:?}: {got}, the log says {expected}");
        }
    }

    #[test]
    fn a_short_answer_is_no_value() {
        for (pid, raw, _) in LOG {
            assert_eq!(decode(pid, &[]), None, "{pid:?}");
            if raw.len() == 2 {
                assert_eq!(decode(pid, &raw[..1]), None, "{pid:?}");
            }
        }
        assert_eq!(decode(Pid::Odometer, &[0, 6, 0xf8]), None);
    }

    #[test]
    fn only_ever_asks_for_current_data() {
        assert_eq!(request(Pid::Rpm), [0, 0, 0, 4, 0, 1, 0xF4, 0x12, 0x01, 0x0C]); // the log's own example
        for (pid, ..) in LOG {
            assert_eq!(request(pid)[..9], [0, 0, 0, 4, 0, 1, 0xF4, 0x12, 0x01]);
        }
        for pid in SLOW {
            assert!(LOG.iter().any(|(known, ..)| *known == pid), "{pid:?} was never read from this car");
        }
    }

    #[test]
    fn skips_receipts_waits_and_late_answers() {
        let mut line = Line::default();
        for part in [answer(2, &[0x01, 0x0C]), answer(1, &[0x7F, 0x01, 0x78]), answer(1, &[0x41, 0x0D, 0x32]), answer(1, &[0x41, 0x0C, 0x0b, 0xf6])] {
            line.answers.extend(part);
        }
        assert_eq!(ask(&mut line, Pid::Rpm).unwrap(), Some(765.5));
        assert_eq!(line.sent, request(Pid::Rpm));
    }

    #[test]
    fn a_refusal_is_no_value_and_a_cut_line_is_an_error() {
        let mut line = Line::default();
        line.answers.extend(answer(1, &[0x7F, 0x01, 0x12]));
        assert_eq!(ask(&mut line, Pid::Oil).unwrap(), None);
        assert!(ask(&mut line, Pid::Oil).is_err());
        line.answers.extend([0xFF, 0xFF, 0xFF, 0xFF, 0, 1]);
        assert!(ask(&mut line, Pid::Oil).is_err());
    }

    #[test]
    fn boost_and_torque_need_both_halves() {
        let mut now = Reading::default();
        now.store(Pid::IntakePressure, Some(30.0));
        now.store(Pid::TorquePercent, Some(6.0));
        assert_eq!((now.values.boost, now.values.torque), (None, None));
        now.store(Pid::OutsidePressure, Some(100.0));
        now.store(Pid::TorqueReference, Some(307.0));
        assert!((now.values.boost.unwrap() + 0.7).abs() < 0.001);
        assert!((now.values.torque.unwrap() - 18.42).abs() < 0.01);
    }
}
