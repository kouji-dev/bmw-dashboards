# BMW dashboards

Our own full-screen dashboards for the screen of a BMW X1 F48 (2020, EntryNav2, 1280 x 480): Home with your car in 3D,
Drive, Engine and Warm-up, in Comfort, Sport and Eco Pro. Next to CarPlay, not through it.

A private hobby project, not made or approved by BMW. Changing your car's screen is at your own risk.

Two programs, nothing else to install (the first one carries a third, tiny part that runs inside iDrive, `plugin/`):

| | What | Where |
|---|---|---|
| `src/` | The dashboards | In the car; in a window on Windows or a Mac |
| `installer/` | Puts them on the car over the ENET cable | A Mac or Windows |

## Try it on a computer

```
cargo run --release                          # sample values, driving
cargo run --release -- --mode sport --sample 130
cargo run --release -- --help
```

| Keys | |
|---|---|
| Left, Right, Enter, Esc | turn the iDrive knob, press it, go back |
| 1 2 3 | Comfort, Sport, Eco Pro |
| D I C H N | driving, idle, cold, hot, no data |
| Up, Down | faster, slower |

## Put it on the car

The installer runs from this code, on a Mac or Windows; the releases hold only the program for the car. You need
[Rust](https://rustup.rs), and on a Mac Apple's tools too (`xcode-select --install`).

```
git clone https://github.com/kouji-dev/bmw-dashboards && cd bmw-dashboards
cargo run -p bmw-installer --profile installer
```

Do this at home first: it needs internet, and so does downloading a version for the car.

1. Park (P), ignition on, ENET cable in. Connect with the SSH password of `root` that you set for CarPlay.
2. The checks must all be good. They only look.
3. **Try first** copies a version into the car's memory and shows it; a restart of the screen removes every trace.
4. **Install** or **Update** keeps the version before; **Go back** swaps them; **Remove** deletes everything we put there.

5. **Restart the car's screen**: the installer asks after each change, and has a button for it as long as it is connected. iDrive reads its menu only then; ignition off and on is not enough.

The car gets `/opt/bmw-dashboards`, `/opt/bmw-dashboards.old`, `/opt/hmi/data/ro/Plugins/BmwDashboards` (the menu entry),
`/var/local/data/BmwDashboards` (counts its starts, keeps the choice about effects) and, until the next restart, files in `/tmp`. No BMW file is changed.
The disk is made writable for the change only.

## In the car

**Media/Radio, "BMW Dashboards"**, next to CarPlay. Turn the knob for the next dashboard, press it for the menu, choose
*iDrive* there or press Back to leave. Home moves: the road and wheels with the speed, and with the engine on in a
standing car a slow light over the paint and the ground. *Effects* in the menu stops all of that; the values go on.

| Shown | Comes from |
|---|---|
| Speed, revs, oil, coolant, torque, litres of fuel, average use, odometer, driving mode | BMW's data service, inside iDrive |
| Battery in percent, until the engine computer gives volts | BMW's data service, if this car sends it |
| The same faster, and battery in volts, boost, fuel in percent, fuel use, intake air, fuel pressure, engine time | The engine computer, if it answers |
| – | The car did not send it. Nothing is ever made up |

It gets out of the way by itself: in reverse, while the parking sensors show their picture, and when iDrive opens
anything of its own (a call, a warning). A new driving mode is the exception: the dashboards stay, change their colours
and cover BMW's own picture of it.

### Limits

- **Tried in one real car** (X1 F48, 2020, installed from a Mac): opening from the menu, speed and the driving mode work.
  Hiding in reverse is tested only against a stand-in for iDrive: try it parked first.
- **After a new driving mode** the dashboards stay for 10 seconds without the knob, and ask iDrive for it once after 6.
  Going to Media/Radio in those seconds brings you back once. BMW's list for choosing the mode is hidden behind them.
- **Fuel is shown in litres and percent.** BMW's data service sends whole litres, the engine computer percent in steps of
  0.4; each is worked out from the other with a tank of 61 litres (`TANK` in `src/state.rs`; an sDrive has 51), not read from the car.
  Decimals show only when the engine computer answers. Eco Pro always shows whole litres.
- **Average use** is that of the car's trip computer, only when the car is set to l/100 km, and takes the odometer's place on
  Home. Without the car sending it, the odometer stays.
- **Volts, boost and fuel use need the engine computer.** Whether it answers the car's own screen is not proven; the notes say
  why it does not (`engine: ...`).
- **It runs inside iDrive,** so a mistake in it can restart the car's screen. After five starts in a row that lasted under
  20 seconds it switches itself off; installing again switches it on. *Remove* takes it out; SSH does not depend on it.
- **Which values this car sends is not known yet.** *Read the menu entry's notes* in the installer lists each one the first
  time it arrives, or the car's refusal. Without the driving mode the colours stay Comfort. Without the gear, the
  dashboards close as soon as the car moves.
- **Outside temperature, doors and lights are asked for, not shown.** The notes tell whether this car sends them, and how.
- **Effects off is kept,** also through restarts and updates, until you switch it on or *Remove*. Opened from the installer,
  the effects always start on. The colours of a new driving mode still fade in.
- **With the engine on, Home is drawn all the time,** which keeps the processor busy; effects off ends that.
- **Back always leaves to iDrive,** also from the dashboards' own menu.
- **Leaving keeps them ready for 30 seconds,** then they end; opening again takes a moment longer.
- **Only this kind of iDrive:** if one of BMW's functions is missing, or another app uses our place in the menu, there is no entry.
- **Opened from the installer (*Show*): parked only.** Then nobody tells the program that reverse is engaged, and it covers
  the camera. So it always closes by itself: after the time you choose (20 minutes at most), 10 seconds after the cable is
  pulled, and with live values as soon as the car moves. The driving mode is the one you choose.
- **Not known yet: how fast the car draws.** *Test the screen's speed* tells.
- **One car at a time, one step at a time.** The installer waits for the dashboards to close before it changes anything.
- **If the cable or power goes during an install,** one complete version stays in the car: connect again and look. If
  only the version before is left, *Go back* puts it in place.
- **The first connection trusts the car it finds** and remembers its key; a different key later is a question to you.
- **The SSH password is kept after the first connection that works,** in the Keychain on a Mac or the Credential Manager on
  Windows, for one car: the last one it was typed for. *Forget it* deletes it. Whoever uses your account on this computer
  can then connect to your car. On a Mac the system asks again whether the app may read it after each new build.
- **Updates need internet; installing does not,** once a version is on this computer. GitHub answers 60 questions an
  hour. A new release can take a minute to appear. A release without GitHub's checksum is not listed.
- **The installer's window needs 1040 x 680.** With large text its two halves scroll by themselves.
- **Restarting ends the connection,** so the installer cannot see whether the screen came back: connect again after 4 minutes.
- **The installer does not update itself:** `git pull`, then run it again.

## Your car's pictures

`assets/car/x1/` holds the pictures of the X1, and every program carries them inside. They are made from
["BMW X1 M- Sport 2020" by Nieve5677](https://sketchfab.com/3d-models/bmw-x1-m-sport-2020-01bda82fcc0a4d40a0afd9c21464b792),
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), repainted and rendered; keep this credit when you share them.
*Car pictures, choose a folder* in the installer sends other pictures from your computer to your car, and these go before
the ones inside. The 3D model itself is not in git; `assets/car/standin/` is a hand-made shape for the tests.
`node tools/export_layers.mjs x1` makes them again.

## Develop

```
cargo test --bin bmw-dashboards <filter>     # the dashboards
cargo test -p bmw-installer --profile installer
cargo build --release --target armv7-unknown-linux-musleabihf   # for the car: one static file
```

- **A screen changed on purpose?** Renew its picture in `tests/pictures/` and look at it, for example
  `cargo run --release -- --car assets/car/standin --mode sport --sample 130 --after 2 --picture tests/pictures/home-sport.png`.
- **The menu entry:** `build.rs` builds `plugin/plugin.rs` into the ARM program. New texts or icon: `node tools/make_menu.mjs`.
- **The pretend car** (`tests/fake-car/`, Docker) runs the real ARM program with a Wayland screen, a stand-in for iDrive,
  SSH and a read-only disk. Its Dockerfile says how to start it; then
  `CAR_PROGRAM=<ARM program> cargo test -p bmw-installer --profile installer -- --ignored fake_car` goes the whole way:
  install, update, go back, open from iDrive, reverse, a call, show, pull the cable, remove.
  In the installer, connect to `127.0.0.1:2222` with the password `test`.

### Make a release

Releases hold one file: the program for the car (32-bit ARM, static). GitHub builds it, see
[release.yml](.github/workflows/release.yml); this is free for a public repository.

1. Set `version` in `Cargo.toml`, run `cargo check` (it updates `Cargo.lock`), commit and push.
2. `git tag v0.2.0` and `git push origin v0.2.0`. A tag such as `v0.2.0-beta.1` makes a test version.

The tag and `Cargo.toml` must agree, or no release is made. The dashboards' tests run first; the installer and its tests
are not part of the pipeline. The installer finds the release by itself.
