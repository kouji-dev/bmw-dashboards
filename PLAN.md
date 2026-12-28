# Plan

Our own dashboards on the BMW X1's screen (1280 × 480), next to CarPlay. The car facts and the decisions come from
`docs/decisions.md` and `docs/car-log.md` (the raw log, kept out of the public repository). How to run everything: `README.md`.

**Where we are (2026-12-28):** steps 0, 1, 3, 3b and 7 are done on the computer. Steps 2, 4 and 6 are written and tested
against a pretend car; they still need one session in the real one. Step 5 is next.

| # | Step | Needs the car | Done when |
|---|---|---|---|
| 0 | **Design proposal** (`design/`) | no | You approve the look and the four screens |
| 1 | **Repository**: git, a Rust workspace, both documents in `docs/` | no | It builds on the computer |
| 2 | **Screen test**: `bmw-dashboards screen-test`, from the installer: a moving bar, then Home in Comfort and Sport, then exits | yes | It shows on the screen and leaves it clean, and we know how many pictures a second it draws |
| 3 | **Home and Drive on the computer**, 1280 × 480, replaying the values in the car log | no | They match the design in all three modes |
| 3b | **3D car**: the X1 with turning wheels and the effects of each mode, from pictures, with the road and effects drawn live | no | It runs smoothly on the computer within the car's budget |
| 4 | **Live engine data**: a read-only client, first from the Mac, then from the screen unit | yes | Speed, rpm and temperatures move on the car's screen |
| 5 | **iDrive plugin** (C++, tiny): menu entry, knob, reversing, driving mode | yes | "My Apps" opens it; reverse always hides it |
| 6 | **Installer**: check, back up, install, verify, undo, uninstall | yes | Install and uninstall leave the car as it was |
| 7 | Engine and Warm-up dashboards | yes | Same checks as Drive |

## Choices for now

- **Rust, static musl build, software drawing, speaking to Wayland directly.** Rust's normal ARM Linux build asks for
  glibc 2.17; the car has 2.15.
- **No UI library.** `tiny-skia` and `ab_glyph` draw shapes and text; the Wayland client is our own, about 250 lines.
- **The installer came forward** (asked for on 2026-12-28): Rust with Tauri, one plain HTML page, no web framework.
- **Fast and slow values.** One engine read takes about 30 ms: read rpm and speed often, temperatures and fuel rarely.
- **Data service first where it works.** Once the plugin runs, check whether it can replace most engine reads.

- **Colours follow `driving.mode`.** 4 and 5 are Sport, 2, 3 and 9 Comfort, 7 and 8 Eco Pro; unknown is Comfort.
- **Sport and Comfort share one layout and one camera; only the effects differ.** Eco Pro shows three values from the
  side. See "Driving modes" and "The car in 3D" in the design.
- **The 3D car is pictures and layers, drawn by the processor.** The camera stands still, so each view needs one picture
  of the body and a few of the wheels. The graphics chip is left alone; it is worth a second look only if the screen test
  is too slow.
- **Wheels must not seem to run backwards.** The rim's five double spokes end in 10 tips, so they turn less than 18° per
  frame: at 30 frames a second at most 9 rad/s (the mockup, at 60, uses 17). The blur shows the rest.

- **Only values read from this car are shown.** Today that is the engine list in `car-log.md`, section 2. Gear, range,
  outside temperature, doors and lights stay out until the plugin has really received them here.

## Tests

One per feature: decoding against the raw bytes in the car log, the read-only guard (every other request is refused),
and pictures of each dashboard compared with the approved ones.

## Risks and limits

- **The screen test can fail.** Then we try the car's own libraries with an older toolchain, or C++ for drawing.
- **Reading the engine from the screen unit is not proven.** Fallback: the data service through the plugin.
- **The plugin runs inside iDrive.** A crash can restart the screen, so it comes late and stays small.
- **Before the plugin exists the app cannot see reverse.** Steps 2 to 4 are tested parked only.
- **If the plugin connection drops, the app hides itself.**
- **The driving mode is not confirmed on this car,** and needs the plugin. Until step 5 the app stays in Comfort.
- **Drawing may be too slow in the car.** Then: fewer pictures a second, or the graphics chip, whose driver needs a second
  kind of build (against the car's glibc 2.15).
- **Effects can distract.** Try them parked and as a passenger first, with a switch to turn them off. Rules for moving
  pictures in the driver's view differ by country; check them before using this on the road.
- **Effects lag a little.** Speed and revs arrive about ten times a second and are smoothed, so they trail by some tenths
  of a second.
- **Pictures mean one fixed angle a view.** The car cannot be turned around on the screen.
- **The real car model needs a licence** that allows sharing it. Until then the model and its pictures stay out of git
  (`assets/car-model/`, `assets/car/x1/`, `design/car/shared/x1-model.js`); everything public uses the hand-made
  stand-in. `tools/paint_car.py` paints the model, `tools/pack_car.py` packs it for the design.
- **Read only.** Nothing is ever written to a control unit.
- **Space:** about 600 MB free on the system disk; `/tmp` is memory and is wiped by a restart.
- **Warning limits and the cold-oil rev limit in the design are proposals,** not BMW figures.
- Not in this plan: tyre pressures, updates by USB, other cars.

## Needed from you

1. For steps 2, 4 and 6: the car parked, the ENET cable and about half an hour.
2. Before sharing the real 3D car: a model whose licence allows it.
3. If you want another name than `bmw-dashboards`: say so before people use it.
