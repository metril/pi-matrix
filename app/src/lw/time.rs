//! Time-sync status (chronyc, falling back to adjtimex + timesyncd).

use super::ptp::{PtpState, PtpStatus};
use crate::models::LwTime;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeSource {
    Ntp,
    /// A PTP grandmaster disciplines the clock.
    Ptp,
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
    /// `primary`, `backup` or `dhcp` (chrony only).
    pub server_role: Option<String>,
    pub offset_ms: Option<f64>,
    pub last_update_s: Option<u64>,
    #[serde(default)]
    pub ptp: PtpStatus,
}

const SLOW_EVERY: Duration = Duration::from_secs(30);
const FAST_EVERY: Duration = Duration::from_secs(1);
const CMD_TIMEOUT: Duration = Duration::from_secs(2);
const MARKER: &str = "/run/systemd/timesync/synchronized";

/// Details from timesyncd, refreshed off-thread every 30 s.
#[derive(Clone, Debug, Default, PartialEq)]
struct Slow {
    server: Option<String>,
    /// Seconds since the "synchronized" marker was touched (chrony: last reference update).
    last_update_s: Option<u64>,
    offset_ms: Option<f64>,
    /// chronyc answered but lists no sources.
    chrony_no_sources: bool,
    /// chronyc answered: its tracking leap status decides sync (chrony leaves the kernel
    /// STA_UNSYNC flag set unless `rtcsync` is configured).
    chrony: bool,
}

/// Role of `server` against the configured lists; anything else came from DHCP.
fn role_of(server: &str, t: &LwTime) -> &'static str {
    let has = |v: &[String]| v.iter().any(|h| h.eq_ignore_ascii_case(server));
    if has(&t.primary) {
        "primary"
    } else if has(&t.backup) {
        "backup"
    } else {
        "dhcp"
    }
}

/// Selected source (`*`) name from `chronyc -c sources`; `None` when no sources at all is
/// `Some(None)`'s complement: returns (any_sources, selected).
fn parse_sources(out: &str) -> (bool, Option<String>) {
    let mut any = false;
    let mut sel = None;
    for l in out.lines().filter(|l| !l.trim().is_empty()) {
        any = true;
        let f: Vec<&str> = l.split(',').collect();
        if f.len() > 2 && f[1] == "*" {
            sel = Some(f[2].chars().take(64).collect());
        }
    }
    (any, sel)
}

/// `chronyc -c tracking`: (offset_ms, seconds since ref time). Fields: 1 refid name, 3 ref
/// time, 4 system offset (s), 13 leap status. `None` when not synchronised.
fn parse_tracking(out: &str, now_unix: f64) -> Option<(f64, u64)> {
    let f: Vec<&str> = out.lines().next()?.split(',').collect();
    if f.len() < 14 || f[13].eq_ignore_ascii_case("Not synchronised") {
        return None;
    }
    let ref_t: f64 = f[3].parse().ok()?;
    let off: f64 = f[4].parse().ok()?;
    Some((off * 1000.0, (now_unix - ref_t).max(0.0) as u64))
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

/// chrony: synchronised iff tracking parsed (leap status not "Not synchronised"); else the
/// kernel flag.
fn synced_of(slow: &Slow, kernel: impl FnOnce() -> bool) -> bool {
    if slow.chrony {
        slow.offset_ms.is_some()
    } else {
        kernel()
    }
}

/// Combine the kernel flag and timesyncd details.
fn classify(synced: bool, slow: &Slow, cfg: &LwTime, ptp: &PtpStatus) -> TimeStatus {
    let has_server = slow.server.is_some();
    let state = if slow.chrony_no_sources {
        TimeState::Unconfigured
    } else if synced {
        TimeState::Ok
    } else if has_server {
        TimeState::Unsynced
    } else {
        TimeState::Unconfigured
    };
    TimeStatus {
        synced,
        source: if synced && ptp.state == PtpState::Ptp {
            TimeSource::Ptp
        } else if synced && (has_server || slow.last_update_s.is_some()) {
            TimeSource::Ntp
        } else {
            TimeSource::None
        },
        state,
        server: slow.server.clone(),
        server_role: slow.server.as_deref().map(|h| role_of(h, cfg).into()),
        offset_ms: slow.offset_ms,
        last_update_s: slow.last_update_s,
        ptp: ptp.clone(),
    }
}

/// While PTP disciplines the clock chrony runs `-x` (its leap status says nothing): trust the
/// kernel flag, or SLAVE with the offset under 1 ms.
fn ptp_synced(ptp: &PtpStatus, kernel: impl FnOnce() -> bool) -> bool {
    kernel()
        || (ptp.port_state.as_deref() == Some("slave")
            && ptp
                .offset_ns
                .is_some_and(|o| o.abs() < super::ptp::LOCK_OFFSET_NS))
}

/// Runs `cmd` with a timeout; any failure (missing binary, timeout) is `None`.
pub(crate) fn run_timeout(cmd: &str, args: &[&str]) -> Option<String> {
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

/// chrony view; `None` when chronyc is unavailable.
fn query_chrony() -> Option<Slow> {
    let src = run_timeout("chronyc", &["-c", "-N", "sources"])?;
    let (any, server) = parse_sources(&src);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let tr =
        run_timeout("chronyc", &["-c", "-N", "tracking"]).and_then(|o| parse_tracking(&o, now));
    Some(Slow {
        server,
        last_update_s: tr.map(|t| t.1),
        offset_ms: tr.map(|t| t.0),
        chrony_no_sources: !any,
        chrony: true,
    })
}

fn query_slow() -> Slow {
    if let Some(s) = query_chrony() {
        return s;
    }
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
        ..Slow::default()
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
    pub fn poll(&mut self, now: Instant, cfg: &LwTime, ptp: &PtpStatus) -> &TimeStatus {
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
        let synced = if ptp.state == PtpState::Ptp {
            ptp_synced(ptp, kernel_synced)
        } else {
            synced_of(&slow, kernel_synced)
        };
        self.status = classify(synced, &slow, cfg, ptp);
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
            ..Slow::default()
        }
    }

    #[test]
    fn classify_table() {
        let c = classify(
            true,
            &slow(Some("pool"), Some(60)),
            &LwTime::default(),
            &PtpStatus::default(),
        );
        assert_eq!((c.state, c.source), (TimeState::Ok, TimeSource::Ntp));
        assert_eq!(c.last_update_s, Some(60));
        let c = classify(
            true,
            &slow(None, None),
            &LwTime::default(),
            &PtpStatus::default(),
        );
        assert_eq!((c.state, c.source), (TimeState::Ok, TimeSource::None));
        let c = classify(
            false,
            &slow(Some("pool"), None),
            &LwTime::default(),
            &PtpStatus::default(),
        );
        assert_eq!((c.state, c.source), (TimeState::Unsynced, TimeSource::None));
        assert!(!c.synced);
        let c = classify(
            false,
            &slow(None, None),
            &LwTime::default(),
            &PtpStatus::default(),
        );
        assert_eq!(c.state, TimeState::Unconfigured);
    }

    #[test]
    fn chrony_parsing_and_roles() {
        let src = "^,*,time2.google.com,1,6,377,5,0.0,0.0,0.0\n^,+,192.168.1.1,2,6,377,5,0,0,0\n";
        let (any, sel) = parse_sources(src);
        assert!(any);
        assert_eq!(sel.as_deref(), Some("time2.google.com"));
        assert_eq!(parse_sources("\n"), (false, None));
        let tr =
            "D8EF2302,time2.google.com,1,1000.0,0.0021,0.0,0.0,1.0,0.0,0.0,0.0,0.0,64.0,Normal";
        let (off, age) = parse_tracking(tr, 1010.0).unwrap();
        assert!((off - 2.1).abs() < 1e-9 && age == 10);
        assert!(parse_tracking(&tr.replace("Normal", "Not synchronised"), 1010.0).is_none());
        let cfg = LwTime::default();
        assert_eq!(role_of("TIME1.google.com", &cfg), "primary");
        assert_eq!(role_of("time2.google.com", &cfg), "backup");
        assert_eq!(role_of("10.0.0.1", &cfg), "dhcp");
        let c = classify(
            true,
            &Slow {
                chrony_no_sources: true,
                ..Slow::default()
            },
            &cfg,
            &PtpStatus::default(),
        );
        assert_eq!(c.state, TimeState::Unconfigured);
    }

    #[test]
    fn chrony_sync_ignores_kernel_flag() {
        let on = Slow {
            chrony: true,
            offset_ms: Some(0.02),
            ..Slow::default()
        };
        assert!(synced_of(&on, || false));
        let off = Slow {
            chrony: true,
            ..Slow::default()
        };
        assert!(!synced_of(&off, || true));
        assert!(synced_of(&Slow::default(), || true));
        let cfg = LwTime::default();
        let (_, sel) = parse_sources("^,*,time1.google.com,1,10,377,303,-0.0017,-0.0017,0.0057\n");
        assert_eq!(role_of(sel.as_deref().unwrap(), &cfg), "primary");
    }

    #[test]
    fn ptp_source_and_sync() {
        let ptp = |state, port: &str, off| PtpStatus {
            enabled: true,
            available: true,
            state,
            port_state: Some(port.into()),
            offset_ns: Some(off),
            gm_identity: None,
            interface: None,
        };
        let on = ptp(PtpState::Ptp, "slave", 20_000);
        assert!(ptp_synced(&on, || false));
        assert!(!ptp_synced(&ptp(PtpState::Ptp, "slave", 2_000_000), || {
            false
        }));
        assert!(!ptp_synced(&ptp(PtpState::Ptp, "uncalibrated", 5), || {
            false
        }));
        assert!(ptp_synced(&ptp(PtpState::Ptp, "uncalibrated", 5), || true));
        let s = slow(Some("time1.google.com"), Some(5));
        let c = classify(true, &s, &LwTime::default(), &on);
        assert_eq!((c.source, c.state), (TimeSource::Ptp, TimeState::Ok));
        assert_eq!(c.ptp, on);
        // monitoring only: still NTP
        let mon = ptp(PtpState::Acquiring, "slave", 5);
        let c = classify(true, &s, &LwTime::default(), &mon);
        assert_eq!(c.source, TimeSource::Ntp);
        // unsynced PTP is not a source
        let c = classify(false, &s, &LwTime::default(), &on);
        assert_eq!(c.source, TimeSource::None);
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
        let a = p
            .poll(t0, &LwTime::default(), &PtpStatus::default())
            .clone();
        assert_eq!(
            p.poll(
                t0 + Duration::from_millis(500),
                &LwTime::default(),
                &PtpStatus::default()
            ),
            &a
        );
    }
}
