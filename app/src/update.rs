//! OS update status, manual trigger and the nightly auto-update, all through `SystemOps`.

use crate::models::UpdateSettings;
use crate::pages::LocalTime;
use crate::settings::SettingsError;
use crate::state::AppState;
use crate::system::{OsPaths, SystemOps};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

const LATEST_URL: &str = "https://github.com/metril/pi-matrix/releases/latest";
const CHECK_EVERY: Duration = Duration::from_secs(3600);
const NIGHT_HOUR: u8 = 3;
const REUSE_CHECK: Duration = Duration::from_secs(300);
const INSTALL_DEADLINE: Duration = Duration::from_secs(1800);

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UpdateState {
    #[default]
    Idle,
    Installing,
    Unsupported,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq, Default)]
pub struct UpdateStatus {
    /// Running OS version (no leading `v`).
    pub installed: Option<String>,
    /// Newest release found, if the last check worked.
    pub latest: Option<String>,
    pub state: UpdateState,
    pub auto: bool,
    /// Version that was installed but rolled back; not retried automatically.
    pub failed: Option<String>,
    /// Why the last install failed.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    Busy,
    Unconfirmed,
    Unsupported,
    NothingNewer,
}

fn version_id(os_release: &str) -> Option<String> {
    let v = os_release
        .lines()
        .find_map(|l| l.trim().strip_prefix("VERSION_ID="))?;
    let v = v.trim().trim_matches(|c| c == '"' || c == '\'');
    let v = v.strip_prefix('v').unwrap_or(v);
    (!v.is_empty()).then(|| v.to_string())
}

/// `VERSION_ID` of an os-release file, quotes and a leading `v` stripped.
pub fn parse_os_version(os_release: &str) -> Option<String> {
    version_id(os_release)
}

/// Version from the `Location` header of `releases/latest` (`.../tag/vX.Y.Z`).
pub fn parse_latest(curl_headers: &str) -> Option<String> {
    curl_headers.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if !k.trim().eq_ignore_ascii_case("location") {
            return None;
        }
        let tag = v.trim().rsplit_once("/tag/")?.1;
        let tag = tag.strip_prefix('v').unwrap_or(tag);
        (!tag.is_empty()).then(|| tag.to_string())
    })
}

/// Bundle version of a non-booted slot marked bad (a failed update that rolled back).
pub fn rolled_back(rauc_json: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(rauc_json).ok()?;
    let booted = v.get("booted").and_then(|b| b.as_str());
    let slots: Vec<&serde_json::Value> = match v.get("slots")? {
        serde_json::Value::Array(a) => a
            .iter()
            .filter_map(|m| m.as_object())
            .flat_map(|m| m.values())
            .collect(),
        serde_json::Value::Object(o) => o.values().collect(),
        _ => return None,
    };
    slots.into_iter().find_map(|s| {
        let is_booted = s.get("state").and_then(|x| x.as_str()) == Some("booted")
            || (booted.is_some() && s.get("bootname").and_then(|x| x.as_str()) == booted);
        if is_booted || s.get("boot_status")?.as_str()? != "bad" {
            return None;
        }
        let ver = s.pointer("/slot_status/bundle/version")?.as_str()?;
        let ver = ver.strip_prefix('v').unwrap_or(ver);
        (!ver.is_empty()).then(|| ver.to_string())
    })
}

fn triple(v: &str) -> Option<(u64, u64, u64)> {
    let lead: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let mut it = lead.split('.');
    let t = (
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    );
    it.next().is_none().then_some(t)
}

/// `latest` is a newer X.Y.Z than `installed` (suffixes like `-3-gabc` are ignored).
pub fn is_newer(latest: &str, installed: &str) -> bool {
    matches!((triple(latest), triple(installed)), (Some(l), Some(i)) if l > i)
}

fn day_key(t: &LocalTime) -> i32 {
    t.year * 10_000 + i32::from(t.month) * 100 + i32::from(t.day)
}

/// The nightly window (03:xx) is open and no attempt was made today.
pub fn due(now: LocalTime, last_attempt_day: Option<i32>, today: i32) -> bool {
    now.hour == NIGHT_HOUR && last_attempt_day != Some(today)
}

#[derive(Clone)]
pub struct UpdaterOpts {
    pub tick: Duration,
    pub now: Arc<dyn Fn() -> LocalTime + Send + Sync>,
}

impl Default for UpdaterOpts {
    fn default() -> Self {
        Self {
            tick: Duration::from_secs(60),
            now: Arc::new(LocalTime::now),
        }
    }
}

struct Inner {
    state: Arc<AppState>,
    ops: Arc<dyn SystemOps>,
    supported: bool,
    /// Exists while the booted slot is not yet confirmed good.
    pending: std::path::PathBuf,
    installing: AtomicBool,
    book: Mutex<Book>,
    now: Arc<dyn Fn() -> LocalTime + Send + Sync>,
}

#[derive(Default)]
struct Book {
    last_check: Option<Instant>,
    last_attempt_day: Option<i32>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone)]
pub struct UpdaterHandle(Arc<Inner>);

pub struct Updater;

impl Updater {
    pub fn spawn(state: Arc<AppState>, ops: Arc<dyn SystemOps>, paths: OsPaths) -> UpdaterHandle {
        Self::spawn_with(state, ops, paths, UpdaterOpts::default())
    }

    pub fn spawn_with(
        state: Arc<AppState>,
        ops: Arc<dyn SystemOps>,
        paths: OsPaths,
        opts: UpdaterOpts,
    ) -> UpdaterHandle {
        let installed = std::fs::read_to_string(&paths.os_release)
            .ok()
            .and_then(|s| parse_os_version(&s));
        let supported = installed.is_some();
        state.modify_update(|u| {
            u.installed = installed;
            u.state = if supported {
                UpdateState::Idle
            } else {
                UpdateState::Unsupported
            };
        });
        let inner = Arc::new(Inner {
            state,
            ops,
            supported,
            pending: paths.state.join("update-pending"),
            installing: AtomicBool::new(false),
            book: Mutex::default(),
            now: opts.now,
        });
        if supported {
            let weak = Arc::downgrade(&inner);
            let tick = opts.tick;
            std::thread::spawn(move || run(weak, tick));
        }
        UpdaterHandle(inner)
    }
}

fn run(weak: Weak<Inner>, tick: Duration) {
    loop {
        let Some(i) = weak.upgrade() else { return };
        i.step();
        drop(i);
        std::thread::sleep(tick);
    }
}

impl Inner {
    fn step(&self) {
        if self.installing.load(SeqCst) {
            return;
        }
        let now = (self.now)();
        let today = day_key(&now);
        let stale = lock(&self.book)
            .last_check
            .is_none_or(|t| t.elapsed() >= CHECK_EVERY);
        let due_now = {
            let attempted = lock(&self.book).last_attempt_day;
            self.state.update_status().auto && due(now, attempted, today)
        };
        if stale || due_now {
            let fresh = self.refresh();
            if !due_now || !fresh {
                return;
            }
            lock(&self.book).last_attempt_day = Some(today);
            let s = self.state.update_status();
            let wanted = match (&s.latest, &s.installed) {
                (Some(l), Some(i)) => is_newer(l, i) && s.failed.as_deref() != Some(l),
                _ => false,
            };
            if wanted && !self.pending.exists() && !self.installing.swap(true, SeqCst) {
                self.start_install();
            }
        }
    }

    /// Re-read the latest release and rollback state. Returns whether the release check worked.
    fn refresh(&self) -> bool {
        lock(&self.book).last_check = Some(Instant::now());
        let latest = self
            .ops
            .output(&["curl", "-fsSI", "--max-time", "20", LATEST_URL])
            .ok()
            .map(|h| parse_latest(&h));
        let rauc = self
            .ops
            .output(&["rauc", "status", "--output-format=json"])
            .ok();
        let ok = latest.is_some();
        self.state.modify_update(|u| {
            if let Some(l) = latest {
                u.latest = l;
            }
            if let Some(r) = rauc {
                u.failed = rolled_back(&r)
                    .filter(|f| u.installed.as_deref().is_none_or(|i| is_newer(f, i)));
            }
        });
        ok
    }

    /// Run the installer (blocking). The caller holds the `installing` flag.
    fn start_install(&self) {
        self.state.modify_update(|u| {
            u.state = UpdateState::Installing;
            u.error = None;
        });
        if let Err(e) = self
            .ops
            .run_deadline(&["pi-matrix-update"], INSTALL_DEADLINE)
        {
            self.installing.store(false, SeqCst);
            self.state.modify_update(|u| {
                u.state = UpdateState::Idle;
                u.error = Some(e);
            });
        }
    }
}

impl UpdaterHandle {
    /// Start an install of the latest release (blocking while it checks for one).
    pub fn install(&self) -> Result<(), UpdateError> {
        let i = &self.0;
        if !i.supported {
            return Err(UpdateError::Unsupported);
        }
        // The other slot is the only known-good fallback until this one is confirmed.
        if i.pending.exists() {
            return Err(UpdateError::Unconfirmed);
        }
        if i.installing.swap(true, SeqCst) {
            return Err(UpdateError::Busy);
        }
        let fresh = lock(&i.book)
            .last_check
            .is_some_and(|t| t.elapsed() < REUSE_CHECK);
        if !fresh {
            i.refresh();
        }
        let s = i.state.update_status();
        let newer = matches!((&s.latest, &s.installed), (Some(l), Some(c)) if is_newer(l, c));
        if !newer {
            i.installing.store(false, SeqCst);
            return Err(UpdateError::NothingNewer);
        }
        let inner = self.0.clone();
        std::thread::spawn(move || inner.start_install());
        Ok(())
    }

    pub fn status(&self) -> UpdateStatus {
        self.0.state.update_status()
    }

    pub fn set_settings(&self, s: UpdateSettings) -> Result<UpdateStatus, SettingsError> {
        self.0.state.set_update_settings(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(hour: u8) -> LocalTime {
        LocalTime {
            year: 2026,
            month: 12,
            day: 15,
            weekday: 2,
            hour,
            minute: if hour == 3 { 10 } else { 0 },
            second: 0,
        }
    }

    #[test]
    fn latest_from_redirect_headers() {
        let h = "HTTP/2 302 \r\nserver: GitHub.com\r\nLocation: https://github.com/metril/pi-matrix/releases/tag/v0.3.0\r\n\r\n";
        assert_eq!(parse_latest(h), Some("0.3.0".into()));
        assert_eq!(
            parse_latest("HTTP/2 302\r\nlocation: https://x/tag/v1.2.3\r\n"),
            Some("1.2.3".into())
        );
        assert_eq!(parse_latest("HTTP/2 404 \r\nserver: GitHub.com\r\n"), None);
    }

    #[test]
    fn os_version() {
        assert_eq!(
            parse_os_version("VERSION_ID=\"v0.2.0-3-gabc\"\n"),
            Some("0.2.0-3-gabc".into())
        );
        assert_eq!(
            parse_os_version("ID=x\nVERSION_ID=0.1.0\n"),
            Some("0.1.0".into())
        );
        assert_eq!(parse_os_version("ID=x\n"), None);
    }

    #[test]
    fn newer() {
        assert!(is_newer("0.3.0", "0.2.0-3-gabc"));
        assert!(!is_newer("0.2.0", "0.2.0-3-gabc"));
        assert!(!is_newer("x", "0.1.0"));
        assert!(!is_newer("0.1.0", "y"));
        assert!(is_newer("0.10.0", "0.9.9"));
    }

    #[test]
    fn rollback_from_rauc() {
        let j = r#"{"booted":"A","slots":[
          {"rootfs.0":{"state":"booted","bootname":"A","boot_status":"good",
            "slot_status":{"bundle":{"version":"v0.2.0"}}}},
          {"rootfs.1":{"state":"inactive","bootname":"B","boot_status":"bad",
            "slot_status":{"bundle":{"version":"v0.3.0"}}}}]}"#;
        assert_eq!(rolled_back(j), Some("0.3.0".into()));
        let ok = j.replace("\"bad\"", "\"good\"");
        assert_eq!(rolled_back(&ok), None);
        assert_eq!(rolled_back("nope"), None);
    }

    #[test]
    fn nightly_window() {
        assert!(due(t(3), None, 1));
        assert!(!due(t(3), Some(1), 1));
        assert!(due(t(3), Some(0), 1));
        assert!(!due(t(4), None, 1));
    }
}
