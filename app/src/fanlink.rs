//! Fans daemon and its client, linked by a Unix socket with newline-delimited JSON.
//!
//! Requests: `{"get":true}`, `{"set":[FanSettings, FanSettings]}`, `{"window_s":10}`
//! (RPM averaging window in seconds; live, not persisted: the app sends it on every connect).
//! Replies: a `FanStatus`, or `{"error":"..."}` for a rejected request.

use crate::fanlogic::{curve_percent_hyst, tenths, RpmWindow, RPM_WINDOW};
use crate::hw::FanIo;
use crate::models::{FanMode, FanSettings, Validate};
use crate::settings::write_json_atomic;
use crate::stats::StatsReader;
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};
use thiserror::Error;
use utoipa::ToSchema;

/// Longest request line accepted; longer ones drop the connection.
const MAX_LINE: usize = 64 * 1024;
const FANS_FILE: &str = "fans.json";

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct FanReading {
    pub mode: FanMode,
    pub percent: u8,
    pub rpm: u32,
    /// RPM zero for the fault window while the commanded percent is above zero.
    pub fault: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct FanStatus {
    pub fans: [FanReading; 2],
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Request {
    Get(bool),
    Set([FanSettings; 2]),
    WindowS(u32),
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum FanLinkError {
    #[error("fans daemon not connected")]
    Disconnected,
    #[error("fans link: {0}")]
    Io(String),
    #[error("fans daemon rejected the request: {0}")]
    Rejected(String),
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---- daemon ----

pub struct DaemonConfig {
    pub socket: PathBuf,
    pub data_dir: PathBuf,
    pub stats: StatsReader,
    /// Control loop period (1 s in production).
    pub tick: Duration,
    /// Time at zero rpm with percent > 0 before a fan is flagged (10 s in production).
    pub fault_after: Duration,
}

struct Hub {
    state: Mutex<Shared>,
    /// Serialises persisting writers; `state` is held only to read or swap.
    write: Mutex<()>,
}

struct Shared {
    settings: [FanSettings; 2],
    status: FanStatus,
    /// RPM averaging window in seconds (app-pushed; 10 until then).
    window_s: u32,
}

fn load_settings(dir: &Path) -> [FanSettings; 2] {
    let path = dir.join(FANS_FILE);
    match std::fs::read(&path) {
        Ok(b) => match serde_json::from_slice::<[FanSettings; 2]>(&b) {
            Ok(mut s) if s.iter().all(|f| f.validate().is_ok()) => {
                s.iter_mut().for_each(FanSettings::normalize);
                s
            }
            _ => {
                eprintln!("fans: invalid {}, using defaults", path.display());
                Default::default()
            }
        },
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                eprintln!("fans: cannot read {}: {e}", path.display());
            }
            Default::default()
        }
    }
}

fn reply(shared: &Hub, dir: &Path, line: &str) -> String {
    let err = |m: String| serde_json::json!({ "error": m }).to_string();
    match serde_json::from_str::<Request>(line) {
        Ok(Request::Get(_)) => {}
        Ok(Request::WindowS(w)) => {
            if !(2..=60).contains(&w) {
                return err("window_s must be 2 to 60".into());
            }
            lock(&shared.state).window_s = w;
        }
        Ok(Request::Set(mut s)) => {
            if let Some(e) = s.iter().find_map(|f| f.validate().err()) {
                return err(e.to_string());
            }
            s.iter_mut().for_each(FanSettings::normalize);
            let _w = lock(&shared.write);
            if lock(&shared.state).settings != s {
                if let Err(e) = write_json_atomic(dir, FANS_FILE, &s) {
                    return err(format!("cannot persist fan settings: {e}"));
                }
                lock(&shared.state).settings = s;
            }
        }
        Err(e) => return err(format!("bad request: {e}")),
    }
    serde_json::to_string(&lock(&shared.state).status).unwrap_or_default()
}

fn serve(stream: UnixStream, shared: &Hub, dir: &Path, stop: &AtomicBool) {
    if stream.set_nonblocking(false).is_err()
        || stream
            .set_read_timeout(Some(Duration::from_millis(100)))
            .is_err()
        || stream
            .set_write_timeout(Some(Duration::from_secs(1)))
            .is_err()
    {
        return;
    }
    let Ok(mut w) = stream.try_clone() else {
        return;
    };
    let mut r = BufReader::new(stream);
    let mut line = String::new();
    while !stop.load(Relaxed) {
        let room = (MAX_LINE + 1 - line.len()) as u64;
        match r.by_ref().take(room).read_line(&mut line) {
            Ok(0) => return,
            Ok(_) if line.len() > MAX_LINE && !line.ends_with('\n') => return,
            Ok(_) if line.ends_with('\n') => {
                let out = reply(shared, dir, line.trim());
                line.clear();
                if writeln!(w, "{out}").is_err() {
                    return;
                }
            }
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return,
        }
    }
}

fn accept_loop(l: UnixListener, shared: Arc<Hub>, dir: PathBuf, stop: Arc<AtomicBool>) {
    while !stop.load(Relaxed) {
        match l.accept() {
            Ok((s, _)) => {
                let (sh, d, st) = (shared.clone(), dir.clone(), stop.clone());
                // Detached: serve() ends within its read/write timeouts once `stop` is set.
                spawn(move || serve(s, &sh, &d, &st));
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => sleep(Duration::from_millis(10)),
            Err(e) => {
                eprintln!("fans: accept: {e}");
                sleep(Duration::from_millis(100));
            }
        }
    }
}

/// Run the fans daemon until `stop` is set; then set both fans to 100 % and clean up.
pub fn run_daemon(
    cfg: DaemonConfig,
    mut io: Box<dyn FanIo>,
    stop: Arc<AtomicBool>,
) -> io::Result<()> {
    if let Some(p) = cfg.socket.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::create_dir_all(&cfg.data_dir)?;
    let settings = load_settings(&cfg.data_dir);
    let reading = |s: &FanSettings| FanReading {
        mode: s.mode,
        percent: 100,
        rpm: 0,
        fault: false,
    };
    let shared = Arc::new(Hub {
        state: Mutex::new(Shared {
            status: FanStatus {
                fans: [reading(&settings[0]), reading(&settings[1])],
            },
            settings,
            window_s: RPM_WINDOW.as_secs() as u32,
        }),
        write: Mutex::new(()),
    });
    let _ = std::fs::remove_file(&cfg.socket);
    let listener = UnixListener::bind(&cfg.socket)?;
    // The app runs as `pi-matrix` and connects here. Without that group (tests, dev) the
    // socket keeps the creating user's access only.
    if crate::privs::group_gid("pi-matrix").is_some() {
        if let Err(e) = crate::privs::share_socket(&cfg.socket, "pi-matrix") {
            eprintln!("fans: socket: {e}");
        }
    }
    listener.set_nonblocking(true)?;
    let acceptor = {
        let (sh, d, st) = (shared.clone(), cfg.data_dir.clone(), stop.clone());
        spawn(move || accept_loop(listener, sh, d, st))
    };

    let mut last_pulses = [0, 1].map(|i| io.pulses(i));
    let mut windows = [0, 1].map(|i| RpmWindow::new(Instant::now(), last_pulses[i]));
    let mut zero_since: [Option<Instant>; 2] = [None, None];
    // Last auto percent per fan; `None` in manual mode, on an unreadable sensor, and at start.
    let mut auto_prev: [Option<u8>; 2] = [None, None];
    let slice = cfg.tick.min(Duration::from_millis(10));
    while !stop.load(Relaxed) {
        io.beat();
        // Unreadable sensor: Auto runs at full speed.
        let temp = cfg.stats.temp_c();
        let now = Instant::now();
        let mut g = lock(&shared.state);
        let window = Duration::from_secs(u64::from(g.window_s));
        for i in 0..2 {
            let s = &g.settings[i];
            let percent = match (s.mode, temp) {
                (FanMode::Auto, Some(t)) => {
                    curve_percent_hyst(&s.curve, t, s.hysteresis_c, auto_prev[i])
                }
                (FanMode::Auto, None) => 100,
                (FanMode::Manual { percent }, _) => percent,
            };
            auto_prev[i] = (matches!(s.mode, FanMode::Auto) && temp.is_some()).then_some(percent);
            let mode = s.mode;
            io.set_tenths(i, tenths(u32::from(percent)));
            let p = io.pulses(i);
            // Reported rpm is a rolling count over `window_s`; stall detection uses this tick alone.
            windows[i].set_window(window);
            let rpm = windows[i].push(now, p);
            let stalled = p == last_pulses[i];
            last_pulses[i] = p;
            let fault = if percent > 0 && stalled {
                let since = *zero_since[i].get_or_insert(now);
                now.duration_since(since) >= cfg.fault_after
            } else {
                zero_since[i] = None;
                false
            };
            g.status.fans[i] = FanReading {
                mode,
                percent,
                rpm: if fault { 0 } else { rpm },
                fault,
            };
        }
        drop(g);
        let end = Instant::now() + cfg.tick;
        while !stop.load(Relaxed) && Instant::now() < end {
            sleep(slice);
        }
    }
    io.set_tenths(0, 10);
    io.set_tenths(1, 10);
    let _ = acceptor.join();
    let _ = std::fs::remove_file(&cfg.socket);
    Ok(())
}

// ---- client ----

struct Conn {
    w: UnixStream,
    r: BufReader<UnixStream>,
}

impl Conn {
    fn open(path: &Path) -> io::Result<Conn> {
        let s = UnixStream::connect(path)?;
        s.set_read_timeout(Some(Duration::from_secs(1)))?;
        s.set_write_timeout(Some(Duration::from_secs(1)))?;
        Ok(Conn {
            r: BufReader::new(s.try_clone()?),
            w: s,
        })
    }

    fn request(&mut self, req: &Request) -> Result<FanStatus, FanLinkError> {
        let io = |e: io::Error| FanLinkError::Io(e.to_string());
        let mut line = serde_json::to_string(req).map_err(|e| FanLinkError::Io(e.to_string()))?;
        line.push('\n');
        self.w.write_all(line.as_bytes()).map_err(io)?;
        let mut out = String::new();
        if self.r.read_line(&mut out).map_err(io)? == 0 {
            return Err(FanLinkError::Io("closed".into()));
        }
        let v: serde_json::Value =
            serde_json::from_str(&out).map_err(|e| FanLinkError::Io(e.to_string()))?;
        if let Some(m) = v.get("error").and_then(|m| m.as_str()) {
            return Err(FanLinkError::Rejected(m.into()));
        }
        serde_json::from_value(v).map_err(|e| FanLinkError::Io(e.to_string()))
    }
}

struct ClientShared {
    conn: Mutex<Option<Conn>>,
    status: Mutex<Option<FanStatus>>,
    epoch: AtomicU64,
    stop: AtomicBool,
}

/// Talks to the fans daemon; reconnects and polls in the background.
pub struct FanClient {
    shared: Arc<ClientShared>,
    thread: Option<JoinHandle<()>>,
}

impl FanClient {
    /// Start the background thread; it connects and polls every `interval` (1 s in production).
    pub fn connect(path: &Path, interval: Duration) -> FanClient {
        let shared = Arc::new(ClientShared {
            conn: Mutex::new(None),
            status: Mutex::new(None),
            epoch: AtomicU64::new(0),
            stop: AtomicBool::new(false),
        });
        let (sh, path) = (shared.clone(), path.to_path_buf());
        let thread = spawn(move || {
            while !sh.stop.load(Relaxed) {
                let mut conn = lock(&sh.conn);
                if conn.is_none() {
                    if let Ok(c) = Conn::open(&path) {
                        *conn = Some(c);
                        sh.epoch.fetch_add(1, Relaxed);
                    }
                }
                if let Some(c) = conn.as_mut() {
                    match c.request(&Request::Get(true)) {
                        Ok(s) => *lock(&sh.status) = Some(s),
                        Err(_) => {
                            *conn = None;
                            *lock(&sh.status) = None;
                        }
                    }
                }
                drop(conn);
                let end = Instant::now() + interval;
                while !sh.stop.load(Relaxed) && Instant::now() < end {
                    sleep(Duration::from_millis(10).min(interval));
                }
            }
        });
        FanClient {
            shared,
            thread: Some(thread),
        }
    }

    /// Last polled status; None while disconnected.
    pub fn status(&self) -> Option<FanStatus> {
        lock(&self.shared.status).clone()
    }

    /// Increments on every successful (re)connect.
    pub fn connected_epoch(&self) -> u64 {
        self.shared.epoch.load(Relaxed)
    }

    /// Set the daemon's RPM averaging window (seconds); applies on its next tick.
    pub fn set_window(&self, secs: u32) -> Result<(), FanLinkError> {
        let mut conn = lock(&self.shared.conn);
        let c = conn.as_mut().ok_or(FanLinkError::Disconnected)?;
        match c.request(&Request::WindowS(secs)) {
            Ok(s) => {
                *lock(&self.shared.status) = Some(s);
                Ok(())
            }
            Err(e @ FanLinkError::Rejected(_)) => Err(e),
            Err(e) => {
                *conn = None;
                *lock(&self.shared.status) = None;
                Err(e)
            }
        }
    }

    /// Push fan settings to the daemon.
    pub fn set(&self, fans: [FanSettings; 2]) -> Result<(), FanLinkError> {
        let mut conn = lock(&self.shared.conn);
        let c = conn.as_mut().ok_or(FanLinkError::Disconnected)?;
        match c.request(&Request::Set(fans)) {
            Ok(s) => {
                *lock(&self.shared.status) = Some(s);
                Ok(())
            }
            Err(e @ FanLinkError::Rejected(_)) => Err(e),
            Err(e) => {
                *conn = None;
                *lock(&self.shared.status) = None;
                Err(e)
            }
        }
    }
}

impl Drop for FanClient {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
