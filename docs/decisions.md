# BMW dashboards: what we decided to build

Car facts, data sources and formats are in `car-log.md`, next to this file.

## Decided

- **Goal:** our own full-screen dashboards and apps on the BMW X1's screen (1280x480), next to CarPlay, not through it.
- **Repository:** a new GitHub repository of our own. A light fork of [EntryNav2-CarPlay](https://github.com/oguzkarcan/EntryNav2-CarPlay) only for pull requests, such as making CarPlay step aside when our app opens.
- **Main app:** Rust. A native app, not web pages. It runs as its own program and does all the drawing.
- **iDrive plugin:** as small as possible. It adds an entry to the Media/Radio menu, starts the app, and passes on car data and events (open, close, reversing) over a local socket. Changed on 2026-12-28 from C++ to Rust without a standard library: see "Choices for now" in PLAN.md.
- **Engine data:** read from the engine computer (raw bytes plus formulas).
- **Other car data:** gear, doors, climate, range and so on come as JSON from BMW's data service, through the plugin.
- **Installer app:** modelled closely on the CarPlay project's desktop installer: download releases, check the car, back up, install, verify, undo, uninstall. It works over SSH with the ENET cable and uses its own file names and folders, so the two projects never touch each other.
- **Dashboards:** we design them ourselves. First one: car status, with speed, RPM, temperatures, fuel and battery voltage.

## Key details

**Car and screen unit**
- BMW X1 F48, 2020, EntryNav2 head unit, firmware 202012141616. CarPlay project installed and working.
- Screen: 1280x480 (8.8 inch). Controls: iDrive knob, steering wheel buttons; the CarPlay project also has touch code.
- 32-bit ARM (armv7l), 2 cores, 2 GB memory, Linux 3.12.25, glibc 2.15. About 600 MB free on the system disk.
- `/` is read-only until remounted. `/var/local` is writable, but programs cannot run from it. `/tmp` is memory: good for tests, wiped by a restart.

**Connection**
- ENET cable, then SSH as root to `169.254.1.0`. The owner types the password once; the installer keeps it in the computer's own password safe (asked for on 2026-12-31). It is not stored here.
- Engine gateway: TCP port 6801, `169.254.187.170` in the last run. Search for it each time.

**Drawing**
- Through Wayland, ivi-application and LayerManager, layer `0x80000000`. Not the framebuffer.
- Surface IDs `0x7ec00001` to `0x7ec00003` belong to CarPlay: use others.
- Example to follow: `src/platform/evo_splash.cpp` in the CarPlay project.
- EGL and OpenGL ES libraries are present, but the graphics chip is untested. Plan for software drawing first.
- Rust must work with glibc 2.15. A fully static build cannot load the car's own libraries, so test this early.

**Data**
- Engine: 47 values, about 30 ms each. Examples: RPM `0C`, speed `0D`, coolant `05`, oil `5C`, fuel `2F`, voltage `42`, odometer `A6`.
- BMW data service: 208 names known, formats for about 40. Seen for real in this car: `driving.keyPosition`, `engine.status`, `hmi.graphicalContext`, `sensors.PDCStatus`.
- Tyres: only a warning is known (`sensors.tirePressureWarning`), not the pressure of each wheel.
- 21 control units answered. Their IDs are in `car-log.md`; their data codes are not known.
- Possible shortcut without the plugin: BMW's local web server, port 80, `/service`. Untested.
- Not usable for drawing: Qt (no graphics parts). The built-in browser is old, and we do not want web pages.

**Plugin and install**
- A plugin loads only after a full restart (`systemctl reboot`); the screen can stay black for about three minutes.
- It runs inside iDrive, so a crash can restart the screen.
- CarPlay's plugin uses focus ID 32753 and Android Auto's uses 32752: use another.
- The CarPlay project builds with GCC 4.7.2 (C++11). Ours needs no C++ compiler.
- Ours uses focus ID 32750 and connector ID 200; the installer checks that no other app has them.
- Our app does not need signing to install over SSH. Signing matters only if we add updates from a USB stick.

**Tools**
- `bash ~/cowork/bmw-dashboards/run.sh names` runs the read-only check again and **replaces** `car-log.md`, including the notes added by hand. Copy the log first.

## Safety rules

- Only read from the car. Never write to its control units.
- Always give the screen back for the reversing camera.
- Install only when parked, always with a backup and a working uninstall.

## Still open

- **UI library:** Slint is the proposal, not confirmed. First prove that it can draw through the car's window system (Wayland).
- **Engine data from the car's own screen:** works from the Mac, not proven from the unit.
- **JSON formats:** most come from other BMWs. Confirm them on this car.
- **Licence:** if we copy code from the CarPlay project, its GPL licence applies, and some of its files forbid commercial use.
- **Names** for the project and the repository.

## Order of work

1. Create the repository.
2. Design the first dashboard and preview it on the computer with sample data.
3. Show a test gauge on the car's screen, started from `/tmp`, nothing installed.
4. Connect the live engine data.
5. Build the plugin: menu entry, then the JSON data.
6. Build the installer app.
7. Add more dashboards.
