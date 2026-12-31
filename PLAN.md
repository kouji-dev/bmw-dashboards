# Plan

Our own dashboards on the BMW X1's screen (1280 × 480), next to CarPlay. The car facts and the decisions come from
`docs/decisions.md` and `docs/car-log.md` (the raw log, kept out of the public repository). How to run everything: `README.md`.

**Where we are (2026-12-28):** steps 0, 1, 3, 3b and 7 are done on the computer. Steps 2, 4 and 6 are written and tested
against a pretend car. In the real one, the install and the dashboards work; the screen's speed (2), live values (4) and
going back or removing (6) are still to be tried there. Step 5 opens in the real car since beta.4 (2026-12-31), with live
speed; reverse is still to be tried.

| # | Step | Needs the car | Done when |
|---|---|---|---|
| 0 | **Design proposal** (`design/`) | no | You approve the look and the four screens |
| 1 | **Repository**: git, a Rust workspace, both documents in `docs/` | no | It builds on the computer |
| 2 | **Screen test**: `bmw-dashboards screen-test`, from the installer: a moving bar, then Home in Comfort and Sport, then exits | yes | It shows on the screen and leaves it clean, and we know how many pictures a second it draws |
| 3 | **Home and Drive on the computer**, 1280 × 480, replaying the values in the car log | no | They match the design in all three modes |
| 3b | **3D car**: the X1 with turning wheels and the effects of each mode, from pictures, with the road and effects drawn live | no | It runs smoothly on the computer within the car's budget |
| 4 | **Live engine data**: a read-only client, first from the Mac, then from the screen unit | yes | Speed, rpm and temperatures move on the car's screen |
| 5 | **iDrive plugin** (Rust, 15 KB): menu entry, knob, reversing, driving mode, live values | yes | Media/Radio opens it; reverse always hides it |
| 6 | **Installer**: check, back up, install, verify, undo, uninstall | yes | Install and uninstall leave the car as it was |
| 7 | Engine and Warm-up dashboards | yes | Same checks as Drive |

## Choices for now

- **Rust, static musl build, software drawing, speaking to Wayland directly.** Rust's normal ARM Linux build asks for
  glibc 2.17; the car has 2.15.
- **No UI library.** `tiny-skia` and `ab_glyph` draw shapes and text; the Wayland client is our own, about 250 lines.
- **The installer came forward** (asked for on 2026-12-28): Rust with Tauri, one plain HTML page, no web framework.
- **Fast and slow values.** One engine read takes about 30 ms: read rpm and speed often, temperatures and fuel rarely.
- **Both sources at once.** The engine computer's answer goes first, being faster; the data service fills in what is missing.
- **The plugin only carries messages.** It starts the dashboards and passes on what iDrive says; they decide, in a process of
  their own. Rust without a standard library instead of C++: it builds on any computer, needs no old compiler, and the
  build proves that nothing in it can panic. The price: an error thrown inside BMW's own functions cannot be caught.
- **The knob moves through a list behind the picture.** iDrive tells which row it is on, so no other source is needed.

- **BMW's picture of a new driving mode (screen 1695) is covered,** the only screen of iDrive that is. It closed the dashboards
  at each change, and they show the mode themselves. The number comes from the CarPlay project, not from this car.
- **Colours follow `driving.mode`.** 4 and 5 are Sport, 2, 3 and 9 Comfort, 7 and 8 Eco Pro; unknown is Comfort.
- **Sport and Comfort share one layout and one camera; only the effects differ.** Eco Pro shows three values from the
  side. See "Driving modes" and "The car in 3D" in the design.
- **The 3D car is pictures and layers, drawn by the processor.** The camera stands still, so each view needs one picture
  of the body and a few of the wheels. The graphics chip is left alone; it is worth a second look only if the screen test
  is too slow.
- **Wheels must not seem to run backwards.** The rim's five double spokes end in 10 tips, so they turn less than 18° per
  frame: at 30 frames a second at most 9 rad/s (the mockup, at 60, uses 17). The blur shows the rest.

- **Only values read from this car are shown.** Today that is the engine list in `car-log.md`, section 2. Gear, range,
  outside temperature, doors and lights stay out until the plugin has really received them here. It already asks for them, so
  that the notes of one visit to the car tell.

## Tests

One per feature: decoding against the raw bytes in the car log, the read-only guard (every other request is refused),
and pictures of each dashboard compared with the approved ones.

## Risks and limits

- **The screen test can fail.** Then we try the car's own libraries with an older toolchain, or C++ for drawing.
- **Reading the engine from the screen unit is not proven.** Fallback: the data service through the plugin.
- **The plugin runs inside iDrive.** A crash can restart the screen, so it comes late and stays small.
- **Opened from the installer the app cannot see reverse.** That way is for the parked car only.
- **If the plugin connection drops, the app hides itself.**
- **The driving mode is not confirmed on this car;** another car with this screen refuses it. Then the app stays in Comfort.
- **iDrive may tell the gear a little late.** For that moment the picture still covers the camera. To be measured in the car.
- **Drawing may be too slow in the car.** Then: effects off (Home is then drawn only when a value changes), fewer pictures a second, or the graphics chip, whose driver needs a second
  kind of build (against the car's glibc 2.15).
- **Effects can distract.** Try them parked and as a passenger first; *Effects* in the menu turns them off. Rules for moving
  pictures in the driver's view differ by country; check them before using this on the road.
- **Effects lag a little.** Speed and revs arrive about ten times a second and are smoothed, so they trail by some tenths
  of a second.
- **Pictures mean one fixed angle a view.** The car cannot be turned around on the screen.
- **The real car model is published as CC BY** by its uploader (see README.md); the owner decided on 2026-12-31 to share its
  pictures with that credit. If someone else turns out to own the model, they must go: the stand-in is still there. The
  model itself stays out of git (`assets/car-model/`, `design/car/shared/x1-model.js`).
  `tools/paint_car.py` paints the model, `tools/pack_car.py` packs it for the design.
- **Read only.** Nothing is ever written to a control unit.
- **Space:** about 600 MB free on the system disk; `/tmp` is memory and is wiped by a restart.
- **Warning limits and the cold-oil rev limit in the design are proposals,** not BMW figures.
- Not in this plan: tyre pressures, updates by USB, other cars.

## Needed from you

1. For steps 2, 4 and 6: the car parked, the ENET cable and about half an hour.
2. If you want another name than `bmw-dashboards`: say so before people use it.
