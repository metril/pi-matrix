//! systemd readiness and watchdog (`sd_notify` over `NOTIFY_SOCKET`, no extra dependency).
//!
//! `WATCHDOG=1` is sent only while the render loop is showing frames and the HTTP side
//! (tokio) keeps ticking, so a hung renderer or a wedged runtime gets the unit restarted.

use std::os::unix::net::UnixDatagram;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

static FRAME_MS: AtomicU64 = AtomicU64::new(0);
static HTTP_MS: AtomicU64 = AtomicU64::new(0);

fn epoch() -> Instant {
    static E: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *E.get_or_init(Instant::now)
}

fn now_ms() -> u64 {
    epoch().elapsed().as_millis() as u64 + 1
}

/// The render loop has shown a frame.
pub fn frame_shown() {
    FRAME_MS.store(now_ms(), Relaxed);
}

/// The async runtime ran a task.
pub fn http_tick() {
    HTTP_MS.store(now_ms(), Relaxed);
}

/// Both sides ticked within `max_age` before `now_ms`.
fn healthy(frame: u64, http: u64, now: u64, max_age: Duration) -> bool {
    let m = max_age.as_millis() as u64;
    frame != 0 && http != 0 && now.saturating_sub(frame) <= m && now.saturating_sub(http) <= m
}

pub fn is_healthy(max_age: Duration) -> bool {
    healthy(
        FRAME_MS.load(Relaxed),
        HTTP_MS.load(Relaxed),
        now_ms(),
        max_age,
    )
}

/// Send `msg` to the service manager; false when not run by systemd or on error.
pub fn notify(msg: &str) -> bool {
    let Some(path) = std::env::var_os("NOTIFY_SOCKET") else {
        return false;
    };
    notify_to(&path, msg)
}

fn notify_to(path: &std::ffi::OsStr, msg: &str) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(s) = UnixDatagram::unbound() else {
        return false;
    };
    let b = path.as_bytes();
    if let Some(name) = b.strip_prefix(b"@") {
        use std::os::linux::net::SocketAddrExt;
        let Ok(a) = std::os::unix::net::SocketAddr::from_abstract_name(name) else {
            return false;
        };
        return s.send_to_addr(msg.as_bytes(), &a).is_ok();
    }
    s.send_to(msg.as_bytes(), std::path::Path::new(path))
        .is_ok()
}

/// Ping the watchdog every `WATCHDOG_USEC / 3` while healthy. No-op without `WATCHDOG_USEC`.
pub fn spawn_monitor() {
    let Some(us) = std::env::var("WATCHDOG_USEC")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    else {
        return;
    };
    let every = Duration::from_micros(us / 3).max(Duration::from_millis(500));
    let max_age = Duration::from_micros(us / 2);
    let _ = std::thread::Builder::new()
        .name("watchdog".into())
        .spawn(move || loop {
            if is_healthy(max_age) {
                notify("WATCHDOG=1");
            }
            std::thread::sleep(every);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_both_sides_fresh() {
        let w = Duration::from_secs(5);
        assert!(healthy(10_000, 10_000, 12_000, w));
        assert!(!healthy(0, 10_000, 12_000, w));
        assert!(!healthy(10_000, 0, 12_000, w));
        assert!(!healthy(1_000, 10_000, 12_000, w));
        assert!(!healthy(10_000, 1_000, 12_000, w));
    }

    #[test]
    fn notify_reaches_socket() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("n.sock");
        let l = UnixDatagram::bind(&p).unwrap();
        assert!(notify_to(p.as_os_str(), "READY=1"));
        let mut b = [0u8; 16];
        let n = l.recv(&mut b).unwrap();
        assert_eq!(&b[..n], b"READY=1");
        assert!(!notify_to(d.path().join("none").as_os_str(), "x"));
    }
}
