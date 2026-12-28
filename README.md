# BMW dashboards

Our own full-screen dashboards for the screen of a BMW X1 F48 (2020, EntryNav2, 1280 x 480): Home with your car in 3D,
Drive, Engine and Warm-up, in Comfort, Sport and Eco Pro. Next to CarPlay, not through it.

A private hobby project, not made or approved by BMW. Changing your car's screen is at your own risk.

Two programs, nothing else to install:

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

The car gets `/opt/bmw-dashboards`, `/opt/bmw-dashboards.old` and, until the next restart, `/tmp/bmw-dashboards`. No BMW
file is changed. The disk is made writable for the change only.

### Limits

- **Parked only.** The program cannot see that reverse is engaged yet. It covers the reversing camera, so it always
  closes by itself: after the time you choose (20 minutes at most), 10 seconds after the cable is pulled, and with live
  values as soon as the car moves. With sample values it does not know that the car moves.
- **No entry in the iDrive menu yet.** The dashboards are opened from the installer. The menu, the real knob, reversing
  and the driving mode need the iDrive plugin (step 5 in [PLAN.md](PLAN.md)).
- **Not yet run in the real car.** It is tested against a pretend car (below). Whether the car's screen accepts our
  window, how fast it draws, and whether it can reach the engine from there are the first things to test:
  *Test the screen's speed*, then *Read live values only*.
- **The driving mode is the one you choose,** not the car's.
- **One car at a time, one step at a time.** The installer waits for the dashboards to close before it changes anything.
- **If the cable or power goes during an install,** one complete version stays in the car: connect again and look. If
  only the version before is left, *Go back* puts it in place.
- **The first connection trusts the car it finds** and remembers its key; a different key later is a question to you.
- **The SSH password is typed each time** and never saved.
- **Updates need internet; installing does not,** once a version is on this computer. GitHub answers 60 questions an
  hour. A new release can take a minute to appear. A release without GitHub's checksum is not listed.
- **The installer does not update itself:** `git pull`, then run it again.
- **On a Mac it has not been used with a car yet.** Its code is only checked for a Mac, from Windows.

## Your car's pictures

`assets/car/x1/` holds the pictures of the real model. They are private (see PLAN.md, risks): git ignores them, no
release contains them, and the installer copies them only from your computer to your car (*Car pictures, choose a
folder*; on another computer, copy the folder there first). Without them a plain stand-in car is shown.
`node tools/export_layers.mjs x1` makes them again.

## Develop

```
cargo test --bin bmw-dashboards <filter>     # the dashboards
cargo test -p bmw-installer --profile installer
cargo build --release --target armv7-unknown-linux-musleabihf   # for the car: one static file
```

- **A screen changed on purpose?** Renew its picture in `tests/pictures/` and look at it, for example
  `cargo run --release -- --car assets/car/standin --mode sport --sample 130 --after 2 --picture tests/pictures/home-sport.png`.
- **The pretend car** (`tests/fake-car/`, Docker) runs the real ARM program with a Wayland screen, SSH and a read-only
  disk. Its Dockerfile says how to start it; then
  `CAR_PROGRAM=<ARM program> cargo test -p bmw-installer --profile installer -- --ignored fake_car` goes the whole way:
  install, update, go back, show, pull the cable, remove.
  In the installer, connect to `127.0.0.1:2222` with the password `test`.

### Make a release

Releases hold one file: the program for the car (32-bit ARM, static). GitHub builds it, see
[release.yml](.github/workflows/release.yml); this is free for a public repository.

1. Set `version` in `Cargo.toml`, run `cargo check` (it updates `Cargo.lock`), commit and push.
2. `git tag v0.2.0` and `git push origin v0.2.0`. A tag such as `v0.2.0-beta.1` makes a test version.

The tag and `Cargo.toml` must agree, or no release is made. The dashboards' tests run first; the installer and its tests
are not part of the pipeline. The installer finds the release by itself.
