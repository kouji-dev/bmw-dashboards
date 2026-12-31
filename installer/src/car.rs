//! Everything that happens in the car, over SSH. Limits, on purpose:
//! - it writes to these places only: /tmp/bmw-dashboards (memory, gone after a restart), /opt/bmw-dashboards(.old/.new/.menu),
//!   and a folder of our own among iDrive's plugins. The menu entry itself notes its starts in /var/local/data/BmwDashboards
//! - it changes no file of BMW's or of another app, and restarts the car's screen only when asked to (`restart`)
//! - every word that ends up in a command comes from a fixed list or is a checked address

use russh::client::{self, KeyboardInteractiveAuthResponse};
use russh::keys::{Algorithm, HashAlg, PublicKeyOrCertificate};
use russh::{ChannelMsg, cipher, kex, mac};
use serde::Serialize;
use std::borrow::Cow;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::{TcpSocket, TcpStream};
use tokio::time::timeout;

/// What went wrong, as a word the page has a sentence for, and the details.
#[derive(Debug, Serialize, PartialEq)]
pub struct Problem {
    pub code: &'static str,
    pub detail: String,
}

pub fn problem(code: &'static str, detail: impl ToString) -> Problem {
    Problem { code, detail: detail.to_string() }
}

pub type Outcome<T> = Result<T, Problem>;

/// The car's own programs need these (docs/car-log.md, section 3).
const ENV: &str = "export XDG_RUNTIME_DIR=/run/system/0 WAYLAND_DISPLAY=wayland-0 LD_LIBRARY_PATH=/usr/local/lib:/opt/hmi/lib:/usr/lib:/lib\n";
const TEMPORARY: &str = "/tmp/bmw-dashboards";
const PROGRAM: &str = "bmw-dashboards";
pub const PICTURES: [&str; 9] = ["comfort.png", "comfort-wheels.png", "sport.png", "sport-wheels.png", "eco.png", "eco-wheels.png", "front-paint.png", "air.txt", "layout.txt"];

/// Looks, changes nothing.
const LOOK: &str = r#"
say() { echo "$1=$2"; }
version() { [ -x "$1/bmw-dashboards" ] && "$1/bmw-dashboards" --version 2>/dev/null; }
tool=/usr/bin/LayerManagerControl
say machine "$(uname -m)"
say screen "$($tool get screen 0x0 2>/dev/null | sed -n 's/.*x=\([0-9]*\), *y=\([0-9]*\).*/\1x\2/p' | head -n 1)"
say layer "$($tool get layer 0x80000000 2>/dev/null | grep -c 'surface render order')"
[ -S /run/system/0/wayland-0 ] && say window 1
say free "$(df -Pk / | awk 'NR == 2 { print $4 }')"
say memory "$(df -Pk /tmp | awk 'NR == 2 { print $4 }')"
say installed "$(version /opt/bmw-dashboards)"
say previous "$(version /opt/bmw-dashboards.old)"
say temporary "$(version /tmp/bmw-dashboards)"
[ -f /opt/bmw-dashboards/car/layout.txt ] && say pictures 1
# the menu entry: its files, and whether the running iDrive has them open; replaced or removed ones end with "(deleted)"
plugin=/opt/hmi/data/ro/Plugins/BmwDashboards
[ -f $plugin/BmwDashboards.manifest ] && say entry 1
for p in $(grep -lsx HmiMain3D /proc/[0-9]*/comm); do
  grep -qs "$plugin/[A-Za-z.]*$" "${p%comm}maps" && say loaded 1
  grep -qs "$plugin/.*(deleted)$" "${p%comm}maps" && say leftover 1
done
[ -f /var/local/data/BmwDashboards/starts ] && say starts "$(wc -c < /var/local/data/BmwDashboards/starts)"
exit 0
"#;

/// Nothing is changed under open dashboards.
const CLOSED: &str = "grep -qsx bmw-dashboards /proc/[0-9]*/comm && { echo 'the dashboards are open, close them first (opened from iDrive, they end 30 seconds after you leave them)'; exit 4; }\n";

/// Makes / writable for the time of one change and leaves it as it was, also when the cable is pulled out.
const WRITABLE: &str = r#"
set -eu
here=/opt/bmw-dashboards
plugins=/opt/hmi/data/ro/Plugins
plugin=$plugins/BmwDashboards
was=$(awk '$2 == "/" { o = $4 } END { print o }' /proc/mounts)
leave() { rm -rf $here.new $here.menu; case ",$was," in *,ro,*) sync; mount -o remount,ro / || echo "note: / stayed writable until the next restart";; esac; }
trap leave EXIT
trap 'exit 5' HUP INT TERM
case ",$was," in *,ro,*) mount -o remount,rw / ;; esac
# The entry in the iDrive menu, of the version that is in $here now. Written elsewhere and then moved: iDrive has the
# old files open, and writing into them would crash it.
menu() {
  rm -rf $here.menu
  if $here/bmw-dashboards plugin $here.menu >/dev/null 2>&1; then chmod -R 755 $here.menu; rm -rf $plugin; mv $here.menu $plugin
  else rm -rf $plugin; fi # a version from before the menu entry
  rm -f /var/local/data/BmwDashboards/starts # the driver's choice about the effects stays
}
"#;

/// The new version is complete next to the old one before they change places. The old one stays for "go back".
const INSTALL: &str = r#"
from=/tmp/bmw-dashboards
"$from/bmw-dashboards" --version >/dev/null || { echo "this program does not run here"; exit 6; }
[ -d $plugins ] || { echo "iDrive's folder for added apps is missing: $plugins"; exit 10; }
# iDrive knows added apps by two numbers, and ours must be free
taken=$(grep -lsE '<id>200</id>|entryButtonFocusID="32750"' $plugins/*/*.manifest $plugins/*/*.xml | grep -v "^$plugin/" | head -n 1)
[ -z "$taken" ] || { echo "another app has the place of our menu entry: $taken"; exit 11; }
need=$(du -sk "$from" | awk '{ print $1 }'); free=$(df -Pk / | awk 'NR == 2 { print $4 }')
[ "$free" -gt $((need + 20480)) ] || { echo "only $free KB free, $need KB needed plus 20 MB in reserve"; exit 3; }
rm -rf $here.new; mkdir -p $here.new
cp -R "$from/." $here.new/
if [ ! -d $here.new/car ] && [ -d $here/car ]; then cp -R $here/car $here.new/car; fi
cmp "$from/bmw-dashboards" $here.new/bmw-dashboards
$here.new/bmw-dashboards --version >/dev/null
sync
if [ -d $here ]; then rm -rf $here.old; mv $here $here.old; fi
mv $here.new $here || { [ -d $here.old ] && mv $here.old $here; exit 7; }
rm -rf "$from"
menu
echo "installed $($here/bmw-dashboards --version)"
"#;

const GO_BACK: &str = r#"
[ -d $here.old ] || { echo "there is no earlier version"; exit 8; }
mv $here $here.new; mv $here.old $here; mv $here.new $here.old
rm -rf /tmp/bmw-dashboards
menu
echo "now $($here/bmw-dashboards --version)"
"#;

const REMOVE: &str = r#"
rm -rf $plugin /var/local/data/BmwDashboards $here $here.old $here.new /tmp/bmw-dashboards /tmp/bmw-dashboards*.log
[ ! -e $here ] && [ ! -e $plugin ] && echo "removed"
"#;

/// What the menu entry and the dashboards it opened have noted since the car's screen started.
const NOTES: &str = r#"
for f in /tmp/bmw-dashboards-menu.log /tmp/bmw-dashboards.log; do
  if [ -f $f ]; then echo "$f"; tail -n 60 $f; else echo "$f: nothing yet"; fi
done
"#;

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct Check {
    pub name: &'static str,
    /// good, bad (nothing can be installed or shown), or unsure
    pub state: &'static str,
    pub says: String,
}

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct Look {
    pub checks: Vec<Check>,
    pub installed: Option<String>,
    pub previous: Option<String>,
    pub temporary: Option<String>,
    pub pictures: bool,
    /// the entry in the iDrive menu: none, ready, restart (it comes with the screen's next start), leftover (it goes with
    /// the next start) or off (five starts in a row did not last, so it stays away)
    pub menu: &'static str,
}

fn understand(text: &str) -> Look {
    let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=')).map(str::trim).filter(|v| !v.is_empty());
    let number = |key: &str| value(key).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    let check = |name, good: bool, says: String| Check { name, state: if good { "good" } else { "bad" }, says };
    let (machine, screen) = (value("machine").unwrap_or("unknown"), value("screen").unwrap_or("not readable"));
    let version = |key: &str| value(key).map(String::from);
    Look {
        checks: vec![
            check("Processor", machine == "armv7l", if machine == "armv7l" { "The right kind.".into() } else { format!("This is {machine}, the dashboards need armv7l.") }),
            check("Screen", screen == "1280x480", if screen == "1280x480" { "1280 x 480.".into() } else { format!("{screen}. The dashboards are made for 1280 x 480.") }),
            check("Window system", number("window") == 1 && number("layer") > 0, if number("window") != 1 { "It is not running.".into() } else if number("layer") == 0 { "The screen's layer cannot be read.".into() } else { "Running, and its layer can be read.".into() }),
            check("Space", number("free") > 30 * 1024, format!("{} MB free.", number("free") / 1024)),
            check("Memory", number("memory") > 20 * 1024, format!("{} MB free for trying things out.", number("memory") / 1024)),
        ],
        installed: version("installed"),
        previous: version("previous"),
        temporary: version("temporary"),
        pictures: number("pictures") == 1,
        menu: match (number("entry") == 1, number("loaded") == 1) {
            (false, _) => if number("leftover") == 1 { "leftover" } else { "none" },
            _ if number("starts") >= 5 => "off",
            (true, true) => "ready",
            (true, false) => "restart",
        },
    }
}

/// Checks the server's key against the one we know, and remembers the one it showed.
struct Gatekeeper {
    known: Option<String>,
    showed: Arc<Mutex<Option<String>>>,
}

impl client::Handler for Gatekeeper {
    type Error = russh::Error;
    async fn check_server_key(&mut self, key: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        let print = match key {
            PublicKeyOrCertificate::PublicKey { key, .. } => key.fingerprint(HashAlg::Sha256).to_string(),
            _ => return Ok(false),
        };
        let fine = self.known.as_ref().is_none_or(|known| *known == print);
        *self.showed.lock().unwrap() = Some(print);
        Ok(fine)
    }
}

/// Newest methods first, then the ones a 2020 car with older software may be limited to.
fn config() -> client::Config {
    let mut c = client::Config::default();
    (c.keepalive_interval, c.nodelay) = (Some(Duration::from_secs(5)), true);
    let p = &mut c.preferred;
    p.kex = Cow::Owned([&p.kex[..], &[kex::DH_GEX_SHA256, kex::DH_G14_SHA1, kex::DH_GEX_SHA1, kex::DH_G1_SHA1]].concat());
    p.key = Cow::Owned([&p.key[..], &[Algorithm::Rsa { hash: None }]].concat());
    p.cipher = Cow::Owned([&p.cipher[..], &[cipher::AES_256_CBC, cipher::AES_128_CBC, cipher::TRIPLE_DES_CBC]].concat());
    p.mac = Cow::Owned([&p.mac[..], &[mac::HMAC_SHA1]].concat());
    c
}

/// "169.254.1.0" or, for tests, "127.0.0.1:2222"
pub fn address(text: &str) -> Outcome<SocketAddr> {
    let text = text.trim();
    text.parse().or_else(|_| text.parse::<IpAddr>().map(|ip| SocketAddr::new(ip, 22))).map_err(|_| problem("address", text))
}

/// A computer with several network adapters may look for the car on the wrong one, so try them one by one.
async fn reach(to: SocketAddr) -> Outcome<TcpStream> {
    const PATIENCE: Duration = Duration::from_secs(4);
    let first = timeout(PATIENCE, TcpStream::connect(to)).await;
    if let Ok(Ok(line)) = first {
        return Ok(line);
    }
    let refused = |r: &Result<std::io::Result<TcpStream>, _>| matches!(r, Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused);
    let mut closed = refused(&first);
    let link_local = |ip: IpAddr| matches!(ip, IpAddr::V4(ip) if ip.is_link_local());
    let mut cable = false;
    if link_local(to.ip()) {
        for adapter in if_addrs::get_if_addrs().unwrap_or_default().iter().filter(|i| link_local(i.ip())) {
            cable = true;
            let Ok(socket) = TcpSocket::new_v4() else { continue };
            if socket.bind(SocketAddr::new(adapter.ip(), 0)).is_err() {
                continue;
            }
            // a Mac may send it over the Wi-Fi even so; if this is refused, the address above still helps
            #[cfg(target_os = "macos")]
            if let Some(index) = adapter.index.and_then(std::num::NonZero::new) {
                _ = socket2::SockRef::from(&socket).bind_device_by_index_v4(Some(index));
            }
            let result = timeout(PATIENCE, socket.connect(to)).await;
            closed |= refused(&result);
            if let Ok(Ok(line)) = result {
                return Ok(line);
            }
        }
    } else {
        cable = true;
    }
    Err(problem(if closed { "closed" } else if cable { "no-answer" } else { "no-cable" }, to))
}

pub struct Car {
    line: client::Handle<Gatekeeper>,
    pub key: String,
}

impl Car {
    /// `known`: the key this car showed before.
    pub async fn connect(to: SocketAddr, password: &str, known: Option<String>) -> Outcome<Self> {
        let showed = Arc::new(Mutex::new(None));
        let stream = reach(to).await?;
        let keeper = Gatekeeper { known: known.clone(), showed: showed.clone() };
        // old servers look the client's name up first, which can take long without a network
        let line = timeout(Duration::from_secs(40), client::connect_stream(Arc::new(config()), stream, keeper)).await;
        let key = showed.lock().unwrap().clone();
        let mut line = match line {
            Ok(Ok(line)) => line,
            _ if key.is_some() && known.is_some() && key != known => return Err(problem("other-key", key.unwrap_or_default())),
            Ok(Err(e)) => return Err(problem("ssh", e)),
            Err(_) => return Err(problem("ssh", "it took too long to answer")),
        };
        let mut open = line.authenticate_password("root", password).await.map_err(|e| problem("ssh", e))?.success();
        if !open && !line.is_closed() {
            // some servers ask for the password as a question
            let mut reply = line.authenticate_keyboard_interactive_start("root", None).await;
            for _ in 0..3 {
                match reply {
                    Ok(KeyboardInteractiveAuthResponse::InfoRequest { ref prompts, .. }) => reply = line.authenticate_keyboard_interactive_respond(vec![password.into(); prompts.len()]).await,
                    Ok(KeyboardInteractiveAuthResponse::Success) => {
                        open = true;
                        break;
                    }
                    _ => break,
                }
            }
        }
        if open { Ok(Self { line, key: key.unwrap_or_default() }) } else { Err(problem("password", "")) }
    }

    /// Runs a command to its end. `Err("lost")` when the connection breaks before that.
    async fn run(&self, command: &str, input: &[u8], most: Duration) -> Outcome<(u32, String)> {
        let lost = |e: russh::Error| problem("lost", e);
        let work = async {
            let mut channel = self.line.channel_open_session().await.map_err(lost)?;
            channel.exec(true, command).await.map_err(lost)?;
            channel.data(input).await.map_err(lost)?;
            channel.eof().await.map_err(lost)?;
            let (mut code, mut out) = (None, Vec::new());
            while let Some(message) = channel.wait().await {
                match message {
                    ChannelMsg::Data { data } | ChannelMsg::ExtendedData { data, .. } if out.len() < 1_000_000 => out.extend_from_slice(&data),
                    ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                    _ => {}
                }
            }
            code.map(|c| (c, String::from_utf8_lossy(&out).into_owned())).ok_or_else(|| problem("lost", "the car hung up"))
        };
        timeout(most, work).await.unwrap_or_else(|_| Err(problem("lost", "no answer in time")))
    }

    /// Runs one of the scripts above; its last words are the result or the reason.
    async fn script(&self, parts: &[&str]) -> Outcome<String> {
        let (code, out) = self.run("sh -s", parts.concat().as_bytes(), Duration::from_secs(120)).await?;
        if code == 0 { Ok(out.trim().into()) } else { Err(problem("refused", out.trim())) }
    }

    pub async fn look(&self) -> Outcome<Look> {
        Ok(understand(&self.script(&[ENV, LOOK]).await?))
    }

    /// Brings a version into the car's memory. `step` hears how much is done, 0 to 1.
    pub async fn bring(&self, program: &[u8], pictures: &[(String, Vec<u8>)], step: impl Fn(f32)) -> Outcome<()> {
        self.script(&[CLOSED, "rm -rf /tmp/bmw-dashboards && mkdir -p /tmp/bmw-dashboards\n"]).await?;
        let files = pictures.iter().map(|(name, data)| (format!("car/{name}"), &data[..])).chain([(PROGRAM.to_string(), program)]);
        let all = (program.len() + pictures.iter().map(|p| p.1.len()).sum::<usize>()) as f32;
        let mut done = 0;
        for (name, data) in files {
            let path = format!("{TEMPORARY}/{name}");
            let command = format!("mkdir -p $(dirname {path}) && cat > {path} && wc -c < {path}");
            let (code, out) = self.run(&command, data, Duration::from_secs(120)).await?;
            if code != 0 || out.trim().parse() != Ok(data.len()) {
                return Err(problem("refused", format!("{name} did not arrive whole: {}", out.trim())));
            }
            done += data.len();
            step(done as f32 / all);
        }
        let version = self.script(&["chmod 755 /tmp/bmw-dashboards/bmw-dashboards && /tmp/bmw-dashboards/bmw-dashboards --version\n"]).await;
        version.map(|_| ()).map_err(|e| if e.code == "refused" { problem("wrong-file", e.detail) } else { e })
    }

    pub async fn install(&self) -> Outcome<String> {
        self.script(&[ENV, CLOSED, WRITABLE, INSTALL]).await
    }
    pub async fn go_back(&self) -> Outcome<String> {
        self.script(&[ENV, CLOSED, WRITABLE, GO_BACK]).await
    }
    pub async fn remove(&self) -> Outcome<String> {
        self.script(&[ENV, CLOSED, WRITABLE, REMOVE]).await
    }

    pub async fn notes(&self) -> Outcome<String> {
        self.script(&[NOTES]).await
    }
    /// iDrive reads its menu only when it starts. In the foreground, as the CarPlay installer does it: what is left in the
    /// background can end together with the connection, before it has done anything.
    pub async fn restart(&self) -> Outcome<()> {
        self.script(&["true"]).await?; // a line that is dead already is no restart
        match self.run("sync; systemctl reboot </dev/null", b"", Duration::from_secs(20)).await {
            Ok((code, out)) if code != 0 => Err(problem("restart", format!("{code} {}", out.trim()))),
            _ => Ok(()), // the restart may take the connection away before the answer
        }
    }

    /// Starts the dashboards; `hear` gets every line they print, `words` are typed into them. Ends with them.
    pub async fn open(&self, arguments: &str, mut words: tokio::sync::mpsc::Receiver<&'static str>, hear: impl Fn(String)) -> Outcome<u32> {
        let lost = |e: russh::Error| problem("lost", e);
        let mut channel = self.line.channel_open_session().await.map_err(lost)?;
        // what lies in memory was brought to be tried, so it goes before what is installed
        let command = format!("{ENV}cd {TEMPORARY} 2>/dev/null || cd /opt/bmw-dashboards || exit 9\nexec ./{PROGRAM} {arguments} 2>&1");
        channel.exec(true, command).await.map_err(lost)?;
        let (mut rest, mut code) = (Vec::new(), None);
        let mut beat = tokio::time::interval(Duration::from_secs(2));
        loop {
            tokio::select! {
                // a sign of life: without it the dashboards close, so a pulled cable does not leave them on the screen
                _ = beat.tick(), if code.is_none() => { _ = channel.data(&b"here\n"[..]).await }
                Some(word) = words.recv() => channel.data(format!("{word}\n").as_bytes()).await.map_err(lost)?,
                message = channel.wait() => match message {
                    Some(ChannelMsg::Data { data }) => {
                        rest.extend_from_slice(&data);
                        while let Some(end) = rest.iter().position(|b| *b == b'\n') {
                            hear(String::from_utf8_lossy(&rest.drain(..=end).collect::<Vec<_>>()).trim_end().into());
                        }
                    }
                    Some(ChannelMsg::ExitStatus { exit_status }) => code = Some(exit_status),
                    Some(_) => {}
                    None => return code.ok_or_else(|| problem("lost", "the car hung up")),
                }
            }
        }
    }
}

/// The command line for showing the dashboards. Anything unknown is refused, never passed on.
pub fn arguments(screen: &str, mode: &str, values: &str, gateway: &str, seconds: u32) -> Outcome<String> {
    let one_of = |list: &[&'static str], word: &str| list.iter().find(|w| **w == word).copied().ok_or_else(|| problem("internal", word));
    let screen = one_of(&["home", "drive", "engine", "warm-up", "menu"], screen)?;
    let mode = one_of(&["comfort", "sport", "eco"], mode)?;
    let values = if values == "live" { format!("--engine {}", self::gateway(gateway)?) } else { format!("--sample {}", one_of(&["driving", "idle", "cold", "hot", "no-data"], values)?) };
    Ok(format!("--screen {screen} --mode {mode} {values} --seconds {}", seconds.clamp(10, 1800)))
}

pub fn gateway(text: &str) -> Outcome<IpAddr> {
    text.trim().parse().map_err(|_| problem("address", text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_what_the_car_says() {
        let good = "machine=armv7l\nscreen=1280x480\nlayer=1\nwindow=1\nfree=614400\nmemory=160000\ninstalled=0.1.0\nprevious=\ntemporary=\npictures=1\n";
        let look = understand(good);
        assert!(look.checks.iter().all(|c| c.state == "good"), "{look:?}");
        assert_eq!((look.installed.as_deref(), look.previous, look.pictures), (Some("0.1.0"), None, true));
        for (from, to, wrong) in [("1280x480", "800x480", "Screen"), ("armv7l", "x86_64", "Processor"), ("layer=1", "layer=0", "Window system"), ("free=614400", "free=900", "Space")] {
            let look = understand(&good.replace(from, to));
            let bad: Vec<_> = look.checks.iter().filter(|c| c.state == "bad").map(|c| c.name).collect();
            assert_eq!(bad, [wrong]);
        }
        for (more, menu) in [("", "none"), ("entry=1\n", "restart"), ("entry=1\nleftover=1\n", "restart"), ("entry=1\nloaded=1\nstarts=1\n", "ready"), ("entry=1\nstarts=5\n", "off"), ("leftover=1\n", "leftover")] {
            assert_eq!(understand(&format!("{good}{more}")).menu, menu);
        }
        assert!(understand("").checks.iter().all(|c| c.state == "bad"), "silence is never good news");
    }

    #[test]
    fn only_known_words_reach_the_car() {
        assert_eq!(arguments("drive", "sport", "idle", "", 60).unwrap(), "--screen drive --mode sport --sample idle --seconds 60");
        assert_eq!(arguments("home", "eco", "live", " 169.254.187.170 ", 9999).unwrap(), "--screen home --mode eco --engine 169.254.187.170 --seconds 1800");
        for (screen, mode, values, gateway) in [("home; reboot", "eco", "idle", ""), ("home", "$(x)", "idle", ""), ("home", "eco", "a b", ""), ("home", "eco", "live", "1.2.3.4; reboot")] {
            assert!(arguments(screen, mode, values, gateway, 60).is_err());
        }
    }

    #[test]
    fn reads_addresses() {
        assert_eq!(address(" 169.254.1.0 ").unwrap(), "169.254.1.0:22".parse().unwrap());
        assert_eq!(address("127.0.0.1:2222").unwrap().port(), 2222);
        assert_eq!(address("car").unwrap_err().code, "address");
    }
}

/// The whole way against the pretend car, with the real program (tests/fake-car/Dockerfile says how to start it):
///   CAR_PROGRAM=<path to the ARM program> cargo test -p bmw-installer -- --ignored fake_car
#[cfg(test)]
mod fake_car {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    async fn connect(password: &str, known: Option<String>) -> Outcome<Car> {
        Car::connect(address("127.0.0.1:2222").unwrap(), password, known).await
    }

    async fn shell(car: &Car, command: &str) -> String {
        car.run(command, b"", Duration::from_secs(20)).await.unwrap().1.trim().into()
    }

    #[test]
    #[ignore = "needs the pretend car"]
    fn installs_shows_and_removes() {
        tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap().block_on(async {
            assert_eq!(connect("wrong", None).await.err().unwrap().code, "password");
            assert_eq!(connect("test", Some("SHA256:another".into())).await.err().unwrap().code, "other-key");
            assert_eq!(Car::connect("127.0.0.1:2299".parse().unwrap(), "test", None).await.err().unwrap().code, "closed");
            let car = connect("test", None).await.unwrap();
            let car = connect("test", Some(car.key.clone())).await.unwrap();
            const OPEN: &str = "grep -qsx bmw-dashboards /proc/[0-9]*/comm && echo open || echo closed";
            let read_only = async || assert!(shell(&car, "touch /x 2>&1").await.contains("Read-only"), "/ must be read-only again");
            car.remove().await.unwrap(); // also on a car with nothing of ours in it
            read_only().await;

            let look = car.look().await.unwrap();
            assert!(look.checks.iter().all(|c| c.state == "good"), "{look:?}");
            assert_eq!((&look.installed, &look.previous, &look.temporary), (&None, &None, &None));

            // a file that is no program of ours is refused before anything is installed
            assert_eq!(car.bring(b"hello", &[], |_| ()).await.unwrap_err().code, "wrong-file");

            let program = std::fs::read(std::env::var("CAR_PROGRAM").expect("CAR_PROGRAM")).unwrap();
            let pictures: Vec<_> = PICTURES.iter().map(|n| (n.to_string(), std::fs::read(format!("../assets/car/standin/{n}")).unwrap())).collect();
            car.bring(&program, &pictures, |done| assert!(done <= 1.0)).await.unwrap();
            let version = car.look().await.unwrap().temporary;
            assert!(version.is_some());
            car.install().await.unwrap();
            let look = car.look().await.unwrap();
            assert_eq!((&look.installed, &look.previous, &look.temporary, look.pictures), (&version, &None, &None, true));
            read_only().await;

            // another app with our number in the menu: nothing is changed
            const OTHER: &str = "/opt/hmi/data/ro/Plugins/EntryCarPlay/EntryCarPlay.manifest";
            let number = async |n: u32| shell(&car, &format!("mount -o remount,rw / && echo '<id>{n}</id>' > {OTHER}; mount -o remount,ro /")).await;
            number(200).await;
            car.bring(&program, &[], |_| ()).await.unwrap();
            assert!(car.install().await.unwrap_err().detail.contains(OTHER));
            number(210).await;
            read_only().await;

            // an update without pictures keeps those in the car, and the version before
            car.bring(&program, &[], |_| ()).await.unwrap();
            car.install().await.unwrap();
            let look = car.look().await.unwrap();
            assert_eq!((&look.installed, &look.previous, look.pictures, look.menu), (&version, &version, true, "restart"));
            car.go_back().await.unwrap();
            read_only().await;

            // iDrive starts with the entry in its menu, and the driver opens it
            shell(&car, "rm -f /tmp/in; mkfifo /tmp/in; (HmiMain3D < /tmp/in > /tmp/hmi.log 2>&1 &); (sleep 90 > /tmp/in 2>&1 &); sleep 2").await;
            assert_eq!(car.look().await.unwrap().menu, "ready", "{}", shell(&car, "cat /tmp/hmi.log /tmp/bmw-dashboards-menu.log").await);
            let idrive = async |commands: &str| _ = shell(&car, &format!("printf '{commands}\\n' > /tmp/in")).await;
            let covered = async |yes: bool, why: &str| {
                for left in (0..40).rev() {
                    if shell(&car, "cat /run/order").await.contains("0x7ec10001") == yes { return }
                    assert!(left > 0, "{why}: {}", car.notes().await.unwrap());
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            };
            idrive(r#"cds driving.gear {"gear":3}\ncds sensors.PDCStatus {"PDCStatus":2}\nfocus 1"#).await;
            covered(true, "opened").await;
            idrive(r#"cds driving.gear {"gear":2}"#).await;
            covered(false, "reverse gear").await;
            idrive(r#"cds driving.gear {"gear":5}"#).await;
            covered(true, "forward again").await;
            // a new driving mode: we stay, and get the knob back by ourselves
            idrive(r#"cds driving.mode {"mode":3}\ncds driving.mode {"mode":4}\nfocus 0\ncds hmi.graphicalContext {"graphicalContext":{"visibleContext":1695}}"#).await;
            for left in (0..40).rev() {
                assert!(shell(&car, "cat /run/order").await.contains("0x7ec10001"), "{}", car.notes().await.unwrap());
                if shell(&car, "cat /tmp/hmi.log").await.contains("asked for its page") { break }
                assert!(left > 0, "{}", car.notes().await.unwrap());
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            // the switch for the effects, in our menu: it is kept
            const CHOICE: &str = "ls /var/local/data/BmwDashboards";
            idrive("press 1\\npress 5").await;
            for left in (0..40).rev() {
                if shell(&car, CHOICE).await.contains("effects-off") { break }
                assert!(left > 0, "{}", car.notes().await.unwrap());
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            idrive(r#"cds hmi.graphicalContext {"graphicalContext":{"visibleContext":638}}"#).await;
            covered(false, "a call").await;
            idrive("focus 0\\nfocus 1").await;
            covered(true, "after the call").await;
            idrive("quit").await;
            covered(false, "iDrive has ended").await;
            let notes = car.notes().await.unwrap();
            assert!(notes.contains(r#"driving.mode {"error":401}"#) && notes.contains("effects off\n") && notes.contains("reverse gear"), "{notes}");
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert_eq!(shell(&car, OPEN).await, "closed");

            // a plugin that never lasts stays away after five starts, and installing again brings it back
            shell(&car, "for i in 1 2 3 4 5 6; do echo quit | HmiMain3D; done > /tmp/hmi.log").await;
            assert!(shell(&car, "tail -n 1 /tmp/hmi.log").await.contains("stays away"));
            assert_eq!(car.look().await.unwrap().menu, "off");
            car.bring(&program, &[], |_| ()).await.unwrap();
            car.install().await.unwrap();
            assert_eq!(car.look().await.unwrap().menu, "restart");
            assert_eq!(shell(&car, CHOICE).await, "effects-off", "an update keeps the choice, but not the counted starts");
            car.restart().await.unwrap();
            assert_eq!(shell(&car, "cat /run/systemctl.log").await, "reboot");

            // shown, turned to the next dashboard, closed by a word
            let (say, words) = tokio::sync::mpsc::channel(8);
            let shown = AtomicBool::new(false);
            let code = car.open("--sample idle --seconds 60", words, |line| {
                if line == "showing" {
                    shown.store(true, Ordering::Relaxed);
                    _ = say.try_send("right");
                    _ = say.try_send("close");
                }
            });
            assert_eq!(timeout(Duration::from_secs(50), code).await.expect("must close at once").unwrap(), 0);
            assert!(shown.load(Ordering::Relaxed));

            // the cable is pulled out while they are open, so the car hears nothing any more: they close by themselves,
            // and the layer is as before
            let before = shell(&car, "cat /run/order").await;
            let other = connect("test", None).await.unwrap();
            let (_say, words) = tokio::sync::mpsc::channel(8);
            let seen = tokio::sync::Notify::new();
            let mut open = Box::pin(other.open("--sample idle --seconds 60", words, |line| if line == "showing" { seen.notify_one() }));
            tokio::select! {
                end = &mut open => panic!("{end:?}"),
                _ = async {
                    seen.notified().await;
                    tokio::time::sleep(Duration::from_secs(13)).await;
                    assert_eq!(shell(&car, OPEN).await, "open", "open as long as the installer is there");
                    let refused = car.install().await.unwrap_err();
                    assert!(refused.detail.contains("close them first"), "{refused:?}");
                } => {}
            }
            // `open` is still there but no longer running: the connection stands, and nothing comes through it
            for left in (0..20).rev() {
                tokio::time::sleep(Duration::from_secs(1)).await;
                if shell(&car, OPEN).await == "closed" { break }
                assert!(left > 0, "still open");
            }
            assert_eq!(shell(&car, "cat /run/order").await, before);

            car.remove().await.unwrap();
            let look = car.look().await.unwrap();
            assert_eq!((look.installed, look.previous, look.pictures, look.menu), (None, None, false, "none"));
            assert_eq!(shell(&car, "ls /opt /opt/hmi/data/ro/Plugins /var/local/data").await.split_whitespace().collect::<Vec<_>>().join(" "), "/opt: hmi /opt/hmi/data/ro/Plugins: EntryCarPlay /var/local/data:");
            read_only().await;
        });
    }
}
