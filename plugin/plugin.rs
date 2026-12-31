//! The part that runs inside iDrive (HmiMain3D): an entry in the Media/Radio menu, and a messenger. It starts the
//! dashboards when the entry is opened and passes on what the car's data service says. All thinking is done by the
//! dashboards, in a process of their own (src/idrive.rs).
//!
//! A crash here takes the whole screen with it, so: no memory is allocated, nothing can panic, every function of
//! BMW's is looked up first, and after five starts in a row that did not last the plugin stays away.
//! It only listens to the data service and never sets anything.
//! Limit: an error thrown inside one of BMW's own functions cannot be caught here.
#![no_std]
#![allow(static_mut_refs)] // the statics are used under LOCK, or only while iDrive starts

use core::ffi::{CStr, c_char, c_int, c_uint, c_void};
use core::ptr::{null, null_mut};

type Pointer = *mut c_void;

const PROGRAM: &CStr = c"/opt/bmw-dashboards/bmw-dashboards";
/// what the dashboards print; new at every start
const SAID: &CStr = c"/tmp/bmw-dashboards.log";
/// what this plugin notes; in memory, gone when the car's screen restarts
const NOTES: &CStr = c"/tmp/bmw-dashboards-menu.log";
/// one letter for each start that has not lasted yet
const STARTS: &CStr = c"/var/local/data/BmwDashboards/starts";
const MAX_STARTS: usize = 5;
const LASTED: u32 = 20; // seconds
/// How long the dashboards wait out of sight, so that a phone call does not mean a new start.
const WAIT: u32 = 30; // seconds

/// iDrive's own picture of a new driving mode takes the knob from us. When it has not come back by itself after so many
/// seconds, and the driver has gone nowhere else, we ask for it.
const BACK: u32 = 6;
const MODE_PICTURE: &[u8] = b"\"visibleContext\":1695";
/// Media/Radio, where iDrive may land after it
const MEDIA: &[u8] = b"\"visibleContext\":20,";

/// The numbers in BmwDashboards.xml.
const OPEN: c_uint = 51;
const STATE: c_uint = 10;
const FIRST_ROW: c_uint = 20;
const ROWS: usize = 6;
/// the last row closes the dashboards, so it opens nothing
const CLOSE: u8 = 6;
const FOCUS: c_uint = 1;

/// What we listen to. Not every car sends everything: what is missing shows as a dash.
const NAMES: [&CStr; 15] = [
    c"driving.gear",
    c"sensors.PDCStatus",
    c"driving.speedActual",
    c"engine.RPMSpeed",
    c"engine.temperature",
    c"engine.torque",
    c"sensors.fuel",
    c"driving.odometer",
    c"driving.mode", // number MODE
    c"sensors.battery",
    c"driving.averageConsumption",
    // not shown yet: the notes tell whether this car sends them, and in which form
    c"sensors.temperatureExterior",
    c"sensors.doors",
    c"controls.lights",
    c"hmi.graphicalContext", // which screen of iDrive is open; the last one, see `listen`
];
const MODE: usize = 8;
const SCREEN: usize = NAMES.len() - 1;
const LONGEST: usize = 1000;
const KEPT: usize = 128;

unsafe extern "C" {
    fn dlsym(library: Pointer, name: *const c_char) -> Pointer;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn read(file: c_int, to: Pointer, most: usize) -> isize;
    fn write(file: c_int, from: *const c_void, long: usize) -> isize;
    fn close(file: c_int) -> c_int;
    fn mkdir(path: *const c_char, mode: c_uint) -> c_int;
    fn socketpair(domain: c_int, kind: c_int, protocol: c_int, ends: *mut c_int) -> c_int;
    fn send(line: c_int, from: *const c_void, long: usize, flags: c_int) -> isize;
    fn waitpid(pid: c_int, status: *mut c_int, flags: c_int) -> c_int;
    fn posix_spawn(pid: *mut c_int, path: *const c_char, actions: Pointer, how: Pointer, arguments: *const *const c_char, settings: *const *const c_char) -> c_int;
    fn posix_spawn_file_actions_init(actions: Pointer) -> c_int;
    fn posix_spawn_file_actions_adddup2(actions: Pointer, from: c_int, to: c_int) -> c_int;
    fn posix_spawn_file_actions_destroy(actions: Pointer) -> c_int;
    fn posix_spawnattr_init(how: Pointer) -> c_int;
    fn posix_spawnattr_setflags(how: Pointer, flags: i16) -> c_int;
    fn posix_spawnattr_setsigmask(how: Pointer, signals: *const c_void) -> c_int;
    fn posix_spawnattr_setsigdefault(how: Pointer, signals: *const c_void) -> c_int;
    fn pthread_mutex_lock(lock: Pointer) -> c_int;
    fn pthread_mutex_unlock(lock: Pointer) -> c_int;
    /// Exists nowhere. The builds check that it is not asked for: that proves nothing in here can panic.
    fn this_can_panic() -> !;
}

// the same numbers on 32-bit ARM as on a PC
const O_WRONLY: c_int = 1;
const O_CREAT: c_int = 0o100;
const O_TRUNC: c_int = 0o1000;
const O_APPEND: c_int = 0o2000;
const O_CLOEXEC: c_int = 0o2000000;
/// The signals that a new program gets back to normal, as a sigset_t: the lowest bit is signal 1. Not sigfillset: it also
/// sets a signal 65, which does not exist. The car's glibc 2.15 tries that one too, fails, and ends the new program
/// silently (code 127) before it has begun. Without 9 and 19, which cannot be set, and 32 and 33, which are glibc's own.
const SIGNALS: [u64; 32] = {
    let mut set = [0; 32];
    set[0] = !(1 << (9 - 1) | 1 << (19 - 1) | 1 << (32 - 1) | 1 << (33 - 1));
    set
};

/// Text of BMW's framework: one pointer to letters that end with a zero.
#[repr(C)]
struct Text<T>(*const T);
type Parcel = c_void;

/// Something of ours that BMW's framework calls back. It keeps a copy of this.
#[repr(C)]
struct Delegate<T> {
    object: Pointer,
    stub: extern "C" fn(Pointer, *const T) -> bool,
}

/// Work to do later. BMW's framework finds the function through the table, as in any C++ object.
#[repr(C)]
struct Runnable {
    table: *const usize,
    functions: [usize; 5],
}

/// BMW's functions, found when iDrive starts the plugin.
#[derive(Clone, Copy)]
struct Bmw {
    new: extern "C" fn(usize) -> Pointer,
    text: extern "C" fn(*mut Text<c_char>, *const c_char),
    drop_text: extern "C" fn(*mut Text<c_char>),
    construct: extern "C" fn(Pointer, Pointer, *mut Text<c_char>, c_uint, c_uint, c_int, *const c_void, *const c_void),
    on_init: extern "C" fn(Pointer) -> bool,
    on_finalize: extern "C" fn(Pointer),
    on_action: extern "C" fn(Pointer, c_uint, *const Delegate<Parcel>),
    on_state: extern "C" fn(Pointer, c_uint, c_uint, *const Delegate<Parcel>),
    on_value: extern "C" fn(Pointer, *mut Text<c_char>, c_uint, *const Delegate<Text<u16>>),
    trigger: extern "C" fn(Pointer, c_uint),
    read_bool: extern "C" fn(*const Parcel, *mut bool),
    later: extern "C" fn(Pointer, *mut Runnable, c_uint),
    runnable: *const usize,
}

/// `None` when one of them is missing: other software in the car, so stay away.
fn find() -> Option<Bmw> {
    /// SAFETY: the callers below name a function together with its C++ declaration.
    unsafe fn get<T>(name: &CStr) -> Option<T> {
        let found = unsafe { dlsym(null_mut(), name.as_ptr()) };
        if found.is_null() {
            note(&[b"missing: ", name.to_bytes()]);
            return None;
        }
        Some(unsafe { core::mem::transmute_copy::<Pointer, T>(&found) })
    }
    unsafe {
        Some(Bmw {
            new: get(c"_Znwj")?,
            text: get(c"_ZN3bmw11BasicStringIcEC1EPKc")?,
            drop_text: get(c"_ZN3bmw11BasicStringIcED1Ev")?,
            construct: get(c"_ZN3bmw9PluginAppC1ERNS_11IDispatcherENS_11BasicStringIcEEjjNS_20RHMIInterfaceVersionERKNS_6BundleES8_")?,
            on_init: get(c"_ZN3bmw9PluginApp6onInitEv")?,
            on_finalize: get(c"_ZN3bmw9PluginApp10onFinalizeEv")?,
            on_action: get(c"_ZN3bmw9PluginApp10addHandlerEjRKNS_8DelegateIbRKNS_6ParcelEvvvEE")?,
            on_state: get(c"_ZN3bmw9PluginApp10addHandlerEjjRKNS_8DelegateIbRKNS_6ParcelEvvvEE")?,
            on_value: get(c"_ZN3bmw9PluginApp33cdsAddPropertyChangedEventHandlerERNS_11BasicStringIcEEjRKNS_8DelegateIbRKNS1_ItEEvvvEE")?,
            trigger: get(c"_ZN3bmw9PluginApp12triggerEventEj")?,
            read_bool: get(c"_ZNK3bmw6Parcel8readBoolERb")?,
            later: get(c"_ZN3bmw9PluginApp4postEPNS_8RunnableEj")?,
            runnable: get(c"_ZTVN3bmw8RunnableE")?,
        })
    }
}

struct State {
    bmw: Option<Bmw>,
    app: Pointer,
    /// PluginApp has 34 virtual functions, after two words about its type
    table: [usize; 36],
    listen: Runnable,
    tick: Runnable,
    seconds: u32,
    focus: bool,
    /// seconds since the driver left our screen
    away: u32,
    /// seconds until we ask for the knob, 0: we do not
    back: u32,
    pid: c_int,
    /// dashboards that were told to end
    old: c_int,
    line: c_int,
    /// the newest value of each name, for dashboards that start later
    kept: [[u8; KEPT]; SCREEN],
    long: [usize; SCREEN],
    noted: [bool; SCREEN],
}

const LATER: Runnable = Runnable { table: null(), functions: [0; 5] };
static mut S: State = State {
    bmw: None,
    app: null_mut(),
    table: [0; 36],
    listen: LATER,
    tick: LATER,
    seconds: 0,
    focus: false,
    away: 0,
    back: 0,
    pid: 0,
    old: 0,
    line: -1,
    kept: [[0; KEPT]; SCREEN],
    long: [0; SCREEN],
    noted: [false; SCREEN],
};
/// A pthread_mutex_t: 24 bytes, all zero when new. BMW may call us from several threads.
static mut LOCK: [u32; 8] = [0; 8];

/// Never call BMW's framework in here: it may call back at once and wait for the lock for ever.
fn with<R>(work: impl FnOnce(&mut State) -> R) -> R {
    unsafe {
        pthread_mutex_lock((&raw mut LOCK).cast());
        let result = work(&mut *(&raw mut S));
        pthread_mutex_unlock((&raw mut LOCK).cast());
        result
    }
}

fn note(parts: &[&[u8]]) {
    unsafe {
        let file = open(NOTES.as_ptr(), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0o644 as c_int);
        if file < 0 {
            return;
        }
        for part in parts.iter().copied().chain([&b"\n"[..]]) {
            write(file, part.as_ptr().cast(), part.len());
        }
        close(file);
    }
}

/// Counts this start. False: the starts before did not last, so this plugin may be what breaks the screen.
fn may_start() -> bool {
    unsafe {
        mkdir(c"/var/local/data".as_ptr(), 0o755);
        mkdir(c"/var/local/data/BmwDashboards".as_ptr(), 0o755);
        let (mut before, mut seen) = ([0u8; MAX_STARTS], 0);
        let file = open(STARTS.as_ptr(), O_CLOEXEC);
        if file >= 0 {
            seen = read(file, before.as_mut_ptr().cast(), before.len());
            close(file);
        }
        if seen >= MAX_STARTS as isize {
            note(&[b"off: the last starts did not last. Installing again switches it on."]);
            return false;
        }
        let file = open(STARTS.as_ptr(), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0o644 as c_int);
        let counted = file >= 0 && write(file, b"x".as_ptr().cast(), 1) == 1;
        close(file);
        if !counted {
            note(&[b"off: cannot count the starts"]);
        }
        counted
    }
}

fn lasted() {
    unsafe { close(open(STARTS.as_ptr(), O_WRONLY | O_TRUNC | O_CLOEXEC)) };
}

impl State {
    /// Hands a line to the dashboards, never waits. A line that does not fit whole ends the connection, and they close.
    fn say(&mut self, parts: &[&[u8]]) {
        const QUIET: c_int = 0x4000 | 0x40; // no signal when nobody listens, no waiting
        for part in parts.iter().copied().chain([&b"\n"[..]]) {
            if self.line >= 0 && unsafe { send(self.line, part.as_ptr().cast(), part.len(), QUIET) } != part.len() as isize {
                self.hang_up();
            }
        }
    }

    /// The dashboards close when their line ends.
    fn hang_up(&mut self) {
        if self.line >= 0 {
            unsafe { close(self.line) };
            self.line = -1;
        }
    }

    /// Clears away dashboards that have ended.
    fn look_after(&mut self) {
        // anything but "still running", also when somebody else has cleared it away
        let mut status = 0;
        let mut ended = |pid| pid > 0 && unsafe { waitpid(pid, &mut status, 1) } != 0;
        if ended(self.old) {
            self.old = 0;
        }
        if ended(self.pid) {
            let digits = |n: c_int| [n / 100, n / 10, n].map(|n| b'0' + (n % 10) as u8);
            note(&[b"the dashboards ended, code ", &digits(status >> 8 & 0xff), b", signal ", &digits(status & 0x7f)]);
            self.pid = 0;
            self.hang_up();
        }
    }

    fn start(&mut self) {
        let argument = [PROGRAM.as_ptr(), c"idrive".as_ptr(), null()];
        let settings = [
            c"PATH=/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin".as_ptr(),
            c"LD_LIBRARY_PATH=/usr/local/lib:/opt/hmi/lib:/usr/lib:/lib".as_ptr(),
            c"XDG_RUNTIME_DIR=/run/system/0".as_ptr(),
            c"WAYLAND_DISPLAY=wayland-0".as_ptr(),
            c"HOME=/tmp".as_ptr(),
            null(),
        ];
        // larger than the car's own types: 76, 336 and 128 bytes
        let (mut actions, mut how, none) = ([0u64; 32], [0u64; 64], [0u64; 32]);
        let (actions, how) = (actions.as_mut_ptr().cast(), how.as_mut_ptr().cast());
        let (mut ends, mut pid) = ([-1; 2], 0);
        unsafe {
            if socketpair(1, 1 | O_CLOEXEC, 0, ends.as_mut_ptr()) != 0 {
                return note(&[b"no line to the dashboards"]);
            }
            let said = open(SAID.as_ptr(), O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0o644 as c_int);
            posix_spawn_file_actions_init(actions);
            posix_spawn_file_actions_adddup2(actions, ends[1], 0);
            if said >= 0 {
                posix_spawn_file_actions_adddup2(actions, said, 1);
                posix_spawn_file_actions_adddup2(actions, said, 2);
            }
            // a group of its own, and none of iDrive's settings for signals
            posix_spawnattr_init(how);
            posix_spawnattr_setflags(how, 2 | 4 | 8);
            posix_spawnattr_setsigmask(how, none.as_ptr().cast());
            posix_spawnattr_setsigdefault(how, SIGNALS.as_ptr().cast());
            let failed = posix_spawn(&mut pid, PROGRAM.as_ptr(), actions, how, argument.as_ptr(), settings.as_ptr());
            posix_spawn_file_actions_destroy(actions);
            close(ends[1]);
            close(said);
            if failed != 0 {
                close(ends[0]);
                return note(&[b"the dashboards cannot be started"]);
            }
        }
        note(&[b"the dashboards started"]);
        (self.old, self.pid, self.line) = (self.pid, pid, ends[0]);
        for i in 0..SCREEN {
            let (value, long) = (self.kept[i], self.long[i]);
            if let Some(value) = value.get(1..long) {
                self.say(&[value]);
            }
        }
        if self.focus {
            self.say(&[b"focus 1"]);
        }
    }
}

extern "C" fn focused(_: Pointer, parcel: *const Parcel) -> bool {
    let mut on = false;
    with(|s| s.bmw).inspect(|bmw| (bmw.read_bool)(parcel, &mut on));
    with(|s| {
        (s.focus, s.away) = (on, 0);
        s.look_after();
        if !on {
            s.say(&[b"focus 0"]);
            return;
        }
        s.back = 0;
        if s.line >= 0 {
            s.say(&[b"focus 1"]);
        } else {
            s.start();
        }
    });
    true
}

extern "C" fn pressed<const ROW: u8>(_: Pointer, _: *const Parcel) -> bool {
    with(|s| {
        s.look_after();
        let row = [b'0' + ROW];
        if s.line >= 0 {
            s.say(&[b"press ", &row]);
        } else if ROW != CLOSE {
            s.start();
            s.say(&[b"open ", &row]);
        }
    });
    true
}

extern "C" fn value<const N: usize>(_: Pointer, text: *const Text<u16>) -> bool {
    let (mut line, mut long) = ([0u8; LONGEST], 0);
    // SAFETY: BMW's text ends with a zero
    unsafe {
        let from = if text.is_null() { null() } else { (*text).0 };
        if from.is_null() {
            return true;
        }
        for (i, to) in line.iter_mut().enumerate() {
            let letter = *from.add(i);
            if letter == 0 {
                break;
            }
            *to = if (32..127).contains(&letter) { letter as u8 } else { b'?' };
            long = i + 1;
        }
    }
    let Some(line) = line.get(..long).filter(|l| l.len() < LONGEST) else { return true };
    with(|s| {
        let has = |what: &[u8]| line.windows(what.len()).any(|w| w == what);
        let picture = N == SCREEN && has(MODE_PICTURE);
        let new = N == MODE && s.long.get(N).is_some_and(|long| *long > 0) && s.kept.get(N).and_then(|k| k.get(1..=line.len())) != Some(line);
        if picture || new {
            if s.focus || s.away <= 1 || s.back > 0 {
                s.back = BACK;
            }
        } else if N == SCREEN && !has(MEDIA) {
            s.back = 0;
        }
        if let (Some(kept), Some(size), Some(noted)) = (s.kept.get_mut(N), s.long.get_mut(N), s.noted.get_mut(N)) {
            // kept[0] stays empty, so that a length of 0 means "nothing yet"
            if let Some(to) = kept.get_mut(1..=line.len()) {
                to.iter_mut().zip(line).for_each(|(to, from)| *to = *from);
                *size = line.len() + 1;
            }
            // once each, to learn what this car sends
            if !core::mem::replace(noted, true) {
                note(&[NAMES.get(N).map_or(b"", |n| n.to_bytes()), b" ", line]);
            }
        }
        s.say(&[line]);
    });
    true
}

fn after(bmw: &Bmw, app: Pointer, what: *mut Runnable, milliseconds: c_uint, run: extern "C" fn(Pointer)) {
    extern "C" fn nothing(_: Pointer) {}
    unsafe {
        let functions = &raw mut (*what).functions;
        *functions = core::ptr::read(bmw.runnable.cast());
        (*functions)[2] = nothing as *const () as usize;
        (*functions)[3] = nothing as *const () as usize;
        (*functions)[4] = run as *const () as usize;
        (*what).table = (functions as *const usize).add(2);
    }
    (bmw.later)(app, what, milliseconds);
}

/// Once, a moment after the start: BMW's data service is not ready before.
extern "C" fn listen(_: Pointer) {
    let (Some(bmw), app) = with(|s| (s.bmw, s.app)) else { return };
    if app.is_null() {
        return;
    }
    let stubs: [extern "C" fn(Pointer, *const Text<u16>) -> bool; NAMES.len()] =
        [value::<0>, value::<1>, value::<2>, value::<3>, value::<4>, value::<5>, value::<6>, value::<7>, value::<8>, value::<9>, value::<10>, value::<11>, value::<12>, value::<13>, value::<14>];
    for (name, stub) in NAMES.iter().zip(stubs) {
        let mut text = Text(null());
        (bmw.text)(&mut text, name.as_ptr());
        (bmw.on_value)(app, &mut text, 0, &Delegate { object: app, stub });
        (bmw.drop_text)(&mut text);
    }
    note(&[b"listening to the car"]);
}

/// Every second.
extern "C" fn tick(_: Pointer) {
    let (bmw, app, ask) = with(|s| {
        s.seconds = s.seconds.saturating_add(1);
        if s.seconds == LASTED {
            lasted();
        }
        s.look_after();
        s.away = if s.focus { 0 } else { s.away.saturating_add(1) };
        if s.away == WAIT {
            s.hang_up();
        }
        let ask = s.back == 1 && !s.focus && s.line >= 0;
        s.back = s.back.saturating_sub(1);
        (s.bmw, s.app, ask)
    });
    if let Some(bmw) = bmw.filter(|_| !app.is_null()) {
        if ask {
            note(&[b"back after a new driving mode"]);
            (bmw.trigger)(app, OPEN);
        }
        after(&bmw, app, unsafe { &raw mut S.tick }, 1000, tick);
    }
}

extern "C" fn on_init(app: Pointer) -> bool {
    let Some(bmw) = with(|s| {
        s.app = app;
        s.bmw
    }) else { return false };
    let rows: [extern "C" fn(Pointer, *const Parcel) -> bool; ROWS] = [pressed::<1>, pressed::<2>, pressed::<3>, pressed::<4>, pressed::<5>, pressed::<6>];
    for (i, stub) in rows.into_iter().enumerate() {
        (bmw.on_action)(app, FIRST_ROW + i as c_uint, &Delegate { object: app, stub });
    }
    (bmw.on_state)(app, STATE, FOCUS, &Delegate { object: app, stub: focused });
    let fine = (bmw.on_init)(app);
    after(&bmw, app, unsafe { &raw mut S.listen }, 1500, listen);
    after(&bmw, app, unsafe { &raw mut S.tick }, 1000, tick);
    note(&[if fine { b"in the menu" } else { b"iDrive refused the menu entry" }]);
    fine
}

extern "C" fn on_finalize(app: Pointer) {
    let bmw = with(|s| {
        s.app = null_mut();
        s.hang_up();
        s.bmw
    });
    bmw.inspect(|bmw| (bmw.on_finalize)(app));
}

extern "C" fn on_error(_: Pointer, code: c_uint, _: *const c_void) {
    let digits = [code / 100, code / 10, code].map(|n| b'0' + (n % 10) as u8);
    note(&[b"iDrive reports error ", &digits]);
}

extern "C" fn create(dispatcher: Pointer, name: *const c_char, parameters: *const c_void, config: *const c_void) -> Pointer {
    if with(|s| s.bmw.is_some()) {
        return null_mut(); // one is enough
    }
    let Some(bmw) = find().filter(|_| may_start()) else { return null_mut() };
    let app = (bmw.new)(0x200);
    if app.is_null() {
        return null_mut();
    }
    let mut text = Text(null());
    // SAFETY: the memory is ours and large enough; a C++ object starts with the pointer to its functions
    unsafe {
        app.cast::<[u32; 0x80]>().write([0; 0x80]);
        (bmw.text)(&mut text, if name.is_null() { c"BmwDashboards".as_ptr() } else { name });
        (bmw.construct)(app, dispatcher, &mut text, 1, 0, 1, parameters, config);
        (bmw.drop_text)(&mut text);
        let theirs = app.cast::<*const usize>();
        with(|s| {
            s.table = (*theirs).sub(2).cast::<[usize; 36]>().read();
            s.table[2 + 21] = on_error as *const () as usize;
            s.table[2 + 22] = on_init as *const () as usize;
            s.table[2 + 23] = on_finalize as *const () as usize;
            s.bmw = Some(bmw);
        });
        theirs.write((&raw const S.table).cast::<usize>().add(2));
    }
    app
}

extern "C" fn destroy(app: Pointer) {
    if !app.is_null() {
        // SAFETY: the second function of the table deletes the object
        unsafe {
            let table = *app.cast::<*const extern "C" fn(Pointer)>();
            (*table.add(1))(app);
        }
        with(|s| s.bmw = None);
    }
}

#[repr(C)]
pub struct Info {
    major: u16,
    minor: u16,
    name: *const c_char,
    vendor: *const c_char,
    menu_version: u32,
    create: extern "C" fn(Pointer, *const c_char, *const c_void, *const c_void) -> Pointer,
    destroy: extern "C" fn(Pointer),
}
unsafe impl Sync for Info {}

/// What iDrive looks for in the file.
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static pluginAppInfo: Info = Info { major: 1, minor: 0, name: c"BMW Dashboards".as_ptr(), vendor: c"BmwDashboards".as_ptr(), menu_version: 1, create, destroy };

/// The compiler wants these two for errors that cannot happen here.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { this_can_panic() }
}
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr0() {}
#[unsafe(no_mangle)]
extern "C" fn __aeabi_unwind_cpp_pr1() {}
