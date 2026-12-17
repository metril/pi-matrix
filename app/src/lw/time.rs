//! Time-sync status (adjtimex + timesyncd).

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeSource {
    Ntp,
    #[default]
    None,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeState {
    Ok,
    #[default]
    Unsynced,
    Unconfigured,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct TimeStatus {
    pub synced: bool,
    pub source: TimeSource,
    pub state: TimeState,
    pub server: Option<String>,
    pub offset_ms: Option<f64>,
    pub last_update_s: Option<u64>,
}

const SLOW_EVERY: Duration = Duration::from_secs(30);
const FAST_EVERY: Duration = Duration::from_secs(1);
const CMD_TIMEOUT: Duration = Duration::from_secs(2);
const MARKER: &str = "/run/systemd/timesync/synchronized";

/// Details from timesyncd, refreshed off-thread every 30 s.
#[derive(Clone, Debug, Default, PartialEq)]
struct Slow {
    server: Option<String>,
    /// Seconds since the "synchronized" marker was touched.
    last_update_s: Option<u64>,
}

/// Kernel sync flag: STA_UNSYNC clear and maxerror under 1 s. False when unavailable.
fn kernel_synced() -> bool {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: a zeroed timex with modes = 0 only reads the kernel clock state.
        let mut t: libc::timex = unsafe { std::mem::zeroed() };
        t.modes = 0;
        let r = unsafe { libc::adjtimex(&mut t) };
        r >= 0
            && r != libc::TIME_ERROR
            && t.status & libc::STA_UNSYNC == 0
            && t.maxerror < 1_000_000
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// `ServerName=` / `ServerAddress=` lines of `timedatectl show-timesync`.
fn parse_server(out: &str) -> Option<String> {
    let get = |k: &str| {
        out.lines()
            .find_map(|l| l.strip_prefix(k))
            .map(str::trim)
            .filter(|v| !v.is_empty())
    };
    get("ServerName=")
        .or_else(|| get("ServerAddress="))
        .map(|s| s.chars().take(64).collect())
}

/// Combine the kernel flag and timesyncd details.
fn classify(synced: bool, slow: &Slow) -> TimeStatus {
    let has_server = slow.server.is_some();
    let state = if synced {
        TimeState::Ok
    } else if has_server {
        TimeState::Unsynced
    } else {
        TimeState::Unconfigured
    };
    TimeStatus {
        synced,
        source: if synced && (has_server || slow.last_update_s.is_some()) {
            TimeSource::Ntp
        } else {
            TimeSource::None
        },
        state,
        server: slow.server.clone(),
        offset_ms: None,
        last_update_s: slow.last_update_s,
    }
}

/// Runs `cmd` with a timeout; any failure (missing binary, timeout) is `None`.
fn run_timeout(cmd: &str, args: &[&str]) -> Option<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut ch = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let end = Instant::now() + CMD_TIMEOUT;
    loop {
        match ch.try_wait() {
            Ok(Some(st)) if st.success() => break,
            Ok(Some(_)) | Err(_) => return None,
            Ok(None) if Instant::now() >= end => {
                let _ = ch.kill();
                let _ = ch.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    let mut s = String::new();
    ch.stdout.take()?.read_to_string(&mut s).ok()?;
    Some(s)
}

fn query_slow() -> Slow {
    let server = run_timeout(
        "timedatectl",
        &["show-timesync", "-p", "ServerName,ServerAddress,NTPMessage"],
    )
    .and_then(|o| parse_server(&o));
    let last_update_s = std::fs::metadata(MARKER)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| t.elapsed().map_or(0, |d| d.as_secs()));
    Slow {
        server,
        last_update_s,
    }
}

/// Polled from the state poller; never blocks (the slow query runs on its own thread).
pub struct TimePoller {
    last_fast: Option<Instant>,
    last_slow: Option<Instant>,
    slow: Arc<Mutex<Slow>>,
    busy: Arc<AtomicBool>,
    status: TimeStatus,
}

impl Default for TimePoller {
    fn default() -> Self {
        Self::new()
    }
}

impl TimePoller {
    pub fn new() -> Self {
        Self {
            last_fast: None,
            last_slow: None,
            slow: Arc::default(),
            busy: Arc::default(),
            status: TimeStatus::default(),
        }
    }

    pub fn status(&self) -> &TimeStatus {
        &self.status
    }

    /// Refresh at most once a second; returns the current status.
    pub fn poll(&mut self, now: Instant) -> &TimeStatus {
        if self.last_fast.is_some_and(|t| now < t + FAST_EVERY) {
            return &self.status;
        }
        self.last_fast = Some(now);
        if self.last_slow.is_none_or(|t| now >= t + SLOW_EVERY)
            && !self.busy.swap(true, Ordering::AcqRel)
        {
            self.last_slow = Some(now);
            let (slow, busy) = (self.slow.clone(), self.busy.clone());
            let spawned = std::thread::Builder::new()
                .name("lw-time".into())
                .spawn(move || {
                    let s = query_slow();
                    *slow.lock().unwrap_or_else(PoisonError::into_inner) = s;
                    busy.store(false, Ordering::Release);
                });
            if spawned.is_err() {
                self.busy.store(false, Ordering::Release);
            }
        }
        let slow = self
            .slow
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        self.status = classify(kernel_synced(), &slow);
        &self.status
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slow(server: Option<&str>, age: Option<u64>) -> Slow {
        Slow {
            server: server.map(Into::into),
            last_update_s: age,
        }
    }

    #[test]
    fn classify_table() {
        let c = classify(true, &slow(Some("pool"), Some(60)));
        assert_eq!((c.state, c.source), (TimeState::Ok, TimeSource::Ntp));
        assert_eq!(c.last_update_s, Some(60));
        let c = classify(true, &slow(None, None));
        assert_eq!((c.state, c.source), (TimeState::Ok, TimeSource::None));
        let c = classify(false, &slow(Some("pool"), None));
        assert_eq!((c.state, c.source), (TimeState::Unsynced, TimeSource::None));
        assert!(!c.synced);
        let c = classify(false, &slow(None, None));
        assert_eq!(c.state, TimeState::Unconfigured);
    }

    #[test]
    fn parse_server_lines() {
        let o = "ServerName=0.pool.ntp.org\nServerAddress=1.2.3.4\nNTPMessage={ Leap=0 }\n";
        assert_eq!(parse_server(o).as_deref(), Some("0.pool.ntp.org"));
        assert_eq!(
            parse_server("ServerName=\nServerAddress=1.2.3.4\n").as_deref(),
            Some("1.2.3.4")
        );
        assert_eq!(parse_server("ServerName=\nServerAddress=\n"), None);
        assert_eq!(parse_server(""), None);
    }

    #[test]
    fn missing_binary_is_none() {
        assert!(run_timeout("/nonexistent/timedatectl", &[]).is_none());
    }

    #[test]
    fn poll_is_rate_limited_and_does_not_panic() {
        let mut p = TimePoller::new();
        let t0 = Instant::now();
        let a = p.poll(t0).clone();
        assert_eq!(p.poll(t0 + Duration::from_millis(500)), &a);
    }
}
