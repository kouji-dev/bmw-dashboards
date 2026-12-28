//! Our window in the car: just enough of the Wayland protocol to hand over finished pictures.
//!
//! Written by hand because the car's `ivi_surface` may be older than any published description of it. A library
//! gives up on an event it does not expect; this code skips it.

use crate::canvas::{H, W};
use crate::layers;
use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage, SendFlags, sendmsg};
use std::fs::File;
use std::io::{self, IoSlice, Read, Write};
use std::mem::MaybeUninit;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const BYTES: usize = W * H * 4;
const DISPLAY: u32 = 1;
const XRGB8888: u32 = 1;

/// Builds the arguments of a message.
#[derive(Default)]
struct Args(Vec<u8>);
impl Args {
    fn n(mut self, n: u32) -> Self {
        self.0.extend(n.to_ne_bytes());
        self
    }
    fn text(self, s: &str) -> Self {
        let mut a = self.n(s.len() as u32 + 1);
        a.0.extend(s.as_bytes());
        a.0.resize((a.0.len() / 4 + 1) * 4, 0); // ends with a zero, filled up to whole words
        a
    }
}

fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn text(b: &[u8], at: usize) -> String {
    let long = word(b, at).unwrap_or(0) as usize;
    String::from_utf8_lossy(b.get(at + 4..at + 4 + long.saturating_sub(1)).unwrap_or(&[])).into_owned()
}

pub struct Window {
    line: UnixStream,
    inbox: Vec<u8>,
    next_id: u32,
    free_ids: Vec<u32>,
    registry: u32,
    /// what the window system offers: number, name, version
    pub globals: Vec<(u32, String, u32)>,
    surface: u32,
    ivi_surface: u32,
    file: File,
    /// two pictures, so one can be drawn while the other is on the screen; true: the window system holds it
    buffers: [(u32, bool); 2],
    /// the sign we wait for before the next picture
    waiting: Option<u32>,
    shown: bool,
}

impl Window {
    pub fn open() -> io::Result<Self> {
        let var = |name: &str, other: &str| PathBuf::from(std::env::var_os(name).unwrap_or(other.into()));
        let path = var("XDG_RUNTIME_DIR", "/run/system/0").join(var("WAYLAND_DISPLAY", "wayland-0"));
        let line = UnixStream::connect(&path).map_err(|e| io::Error::new(e.kind(), format!("no window system at {}: {e}", path.display())))?;
        line.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut w = Self { line, inbox: Vec::new(), next_id: 2, free_ids: Vec::new(), registry: 0, globals: Vec::new(), surface: 0, ivi_surface: 0, file: memory()?, buffers: [(0, false); 2], waiting: None, shown: false };

        w.registry = w.new_id();
        w.send(DISPLAY, 1, Args::default().n(w.registry))?;
        w.settle()?;
        let (compositor, shm, ivi) = (w.bind("wl_compositor")?, w.bind("wl_shm")?, w.bind("ivi_application")?);

        let pool = w.new_id();
        w.send_with_file(shm, 0, Args::default().n(pool).n(2 * BYTES as u32))?;
        for i in 0..2 {
            let id = w.new_id();
            w.send(pool, 0, Args::default().n(id).n((i * BYTES) as u32).n(W as u32).n(H as u32).n(W as u32 * 4).n(XRGB8888))?;
            w.buffers[i].0 = id;
        }
        w.surface = w.new_id();
        w.send(compositor, 0, Args::default().n(w.surface))?;
        w.ivi_surface = w.new_id();
        w.send(ivi, 0, Args::default().n(layers::SURFACE).n(w.surface).n(w.ivi_surface))?;
        w.settle()?;
        Ok(w)
    }

    fn new_id(&mut self) -> u32 {
        self.free_ids.pop().unwrap_or_else(|| {
            self.next_id += 1;
            self.next_id - 1
        })
    }

    fn message(object: u32, request: u32, args: Args) -> Vec<u8> {
        let mut m = Args::default().n(object).n((args.0.len() as u32 + 8) << 16 | request).0;
        m.extend(args.0);
        m
    }

    fn send(&mut self, object: u32, request: u32, args: Args) -> io::Result<()> {
        // after an error the window system hangs up: say why instead of "broken pipe"
        self.line.write_all(&Self::message(object, request, args)).map_err(|e| self.receive(Duration::from_millis(100)).err().unwrap_or(e))
    }

    fn send_with_file(&mut self, object: u32, request: u32, args: Args) -> io::Result<()> {
        let (m, files) = (Self::message(object, request, args), [self.file.as_fd()]);
        let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
        let mut extra = SendAncillaryBuffer::new(&mut space);
        assert!(extra.push(SendAncillaryMessage::ScmRights(&files)), "there is room for one file");
        let sent = sendmsg(&self.line, &[IoSlice::new(&m)], &mut extra, SendFlags::NOSIGNAL)?;
        if sent == m.len() { Ok(()) } else { Err(io::Error::other("message cut short")) }
    }

    fn bind(&mut self, name: &str) -> io::Result<u32> {
        let global = self.globals.iter().find(|g| g.1 == name).map(|g| g.0);
        let global = global.ok_or_else(|| io::Error::other(format!("the window system has no {name}")))?;
        let id = self.new_id();
        self.send(self.registry, 0, Args::default().n(global).text(name).n(1).n(id))?;
        Ok(id)
    }

    /// Waits until everything sent so far was handled, so that errors show up here.
    fn settle(&mut self) -> io::Result<()> {
        let id = self.new_id();
        self.waiting = Some(id);
        self.send(DISPLAY, 0, Args::default().n(id))?;
        if self.wait(Duration::from_secs(2))? { Ok(()) } else { Err(io::Error::new(io::ErrorKind::TimedOut, "the window system does not answer")) }
    }

    /// Handles what comes in until the awaited sign or for this long. True: the sign came.
    fn wait(&mut self, most: Duration) -> io::Result<bool> {
        let end = Instant::now() + most;
        while self.waiting.is_some() {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(false);
            }
            self.receive(left)?;
        }
        Ok(true)
    }

    fn receive(&mut self, most: Duration) -> io::Result<()> {
        self.line.set_read_timeout(Some(most.max(Duration::from_millis(1))))?;
        let mut part = [0; 4096];
        match self.line.read(&mut part) {
            Ok(0) => return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the window system closed the connection")),
            Ok(n) => self.inbox.extend(&part[..n]),
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => return Ok(()),
            Err(e) => return Err(e),
        }
        while let (Some(object), Some(head)) = (word(&self.inbox, 0), word(&self.inbox, 4)) {
            let (long, event) = ((head >> 16) as usize, head & 0xffff);
            if long < 8 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "unreadable message from the window system"));
            }
            if self.inbox.len() < long {
                break;
            }
            let body: Vec<u8> = self.inbox.drain(..long).skip(8).collect();
            match (object, event) {
                (DISPLAY, 0) => return Err(io::Error::other(format!("the window system refused: {} (object {}, code {})", text(&body, 8), word(&body, 0).unwrap_or(0), word(&body, 4).unwrap_or(0)))),
                (DISPLAY, 1) => self.free_ids.extend(word(&body, 0)),
                (id, 0) if id == self.registry => {
                    let name = text(&body, 4);
                    let version = word(&body, 8 + (name.len() + 4) / 4 * 4).unwrap_or(0);
                    self.globals.extend(word(&body, 0).map(|n| (n, name, version)));
                }
                (id, 0) if self.waiting == Some(id) => self.waiting = None,
                (id, 0) => {
                    if let Some(b) = self.buffers.iter_mut().find(|b| b.0 == id) {
                        b.1 = false;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Gives the window system time while nothing changes on our side.
    pub fn rest(&mut self) -> io::Result<()> {
        self.receive(Duration::from_millis(50))
    }

    /// Shows a picture. Waits for the screen, so calling this again and again runs at the screen's own pace.
    pub fn show(&mut self, pixels: &[u32]) -> io::Result<()> {
        // hidden windows get no sign, so never wait for long
        self.wait(Duration::from_millis(100))?;
        let mut free = self.buffers.iter().position(|b| !b.1);
        for _ in 0..10 {
            if free.is_some() {
                break;
            }
            self.receive(Duration::from_millis(20))?;
            free = self.buffers.iter().position(|b| !b.1);
        }
        let Some(i) = free else { return Ok(()) }; // both still in use: leave this picture out
        // SAFETY: every four bytes of a u32 are valid u8 values
        let (_, bytes, _) = unsafe { pixels.align_to::<u8>() };
        self.file.write_all_at(&bytes[..BYTES], (i * BYTES) as u64)?;
        let (surface, sign) = (self.surface, self.new_id());
        self.send(surface, 1, Args::default().n(self.buffers[i].0).n(0).n(0))?;
        self.send(surface, 2, Args::default().n(0).n(0).n(W as u32).n(H as u32))?;
        self.send(surface, 3, Args::default().n(sign))?;
        self.waiting = Some(sign);
        self.send(surface, 6, Args::default())?;
        self.buffers[i].1 = true;
        if !self.shown {
            // only now is there something to show, never an empty surface
            self.receive(Duration::from_millis(50))?;
            self.shown = true;
            layers::show(W, H)?;
        }
        Ok(())
    }
}

/// If the program ends without this, the window system removes the surface together with the connection.
impl Drop for Window {
    fn drop(&mut self) {
        if self.shown && let Err(e) = layers::hide() {
            eprintln!("could not tidy up the layer: {e}");
        }
        _ = self.send(self.ivi_surface, 0, Args::default());
        _ = self.send(self.surface, 0, Args::default());
        _ = self.settle();
    }
}

/// Memory shared with the window system: a file without a name. (memfd needs Linux 3.17, the car has 3.12.)
fn memory() -> io::Result<File> {
    let mut last = io::Error::other("no folder in memory");
    for folder in ["/dev/shm", "/tmp"] {
        let path = format!("{folder}/bmw-dashboards-{}", std::process::id());
        match File::options().read(true).write(true).create_new(true).open(&path) {
            Ok(file) => {
                std::fs::remove_file(&path)?;
                file.set_len(2 * BYTES as u64)?;
                return Ok(file);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}
