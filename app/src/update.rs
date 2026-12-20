//! App and OS update status, manual trigger and the nightly auto-update, all through `SystemOps`.
//!
//! Two channels: the app (signed bundle in `/data/app`, tags `vX.Y.Z`) and the OS (RAUC bundle,
//! tags `os-vX.Y.Z`). Both are discovered from the GitHub releases list.

use crate::appbundle;
use crate::models::UpdateSettings;
use crate::pages::LocalTime;
use crate::settings::SettingsError;
use crate::state::AppState;
use crate::system::{OsPaths, SystemOps};
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

const RELEASES_URL: &str = "https://api.github.com/repos/metril/pi-matrix/releases?per_page=30";
const DOWNLOAD_URL: &str = "https://github.com/metril/pi-matrix/releases/download";
const APP_ASSET: &str = "pi-matrix-app-aarch64.tar.gz";
const OS_ASSET: &str = "pi-matrix-rpi4.raucb";
/// Largest app bundle download (bytes).
const MAX_DOWNLOAD: &str = "134217728";
/// Prefix of the error for an app bundle whose `min_os` is above the running OS.
pub const OS_REQUIRED: &str = "OS update required";
const CHECK_EVERY: Duration = Duration::from_secs(3600);
/// First retry delay after a failed check (no clock or network yet at boot); doubles up to `CHECK_EVERY`.
const RETRY_BASE: Duration = Duration::from_secs(60);
const NIGHT_HOUR: u8 = 3;
const REUSE_CHECK: Duration = Duration::from_secs(300);
const INSTALL_DEADLINE: Duration = Duration::from_secs(1800);
const DOWNLOAD_DEADLINE: Duration = Duration::from_secs(700);

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UpdateState {
    #[default]
    Idle,
    Installing,
    Unsupported,
}

/// Which part of the unit to update.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateTarget {
    App,
    Os,
}

#[derive(Deserialize, ToSchema, Clone, Copy, Debug)]
pub struct InstallRequest {
    pub target: UpdateTarget,
}

/// One update channel.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq, Default)]
pub struct ChannelStatus {
    /// Running version (no leading `v`).
    pub installed: Option<String>,
    /// Newest release found, if the last check worked.
    pub latest: Option<String>,
    pub state: UpdateState,
    /// Version that was installed but rolled back; not retried automatically.
    pub failed: Option<String>,
    /// Why the last install failed.
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq, Default)]
pub struct UpdateStatus {
    /// Install updates nightly (OS first, then app).
    pub auto: bool,
    pub app: ChannelStatus,
    pub os: ChannelStatus,
}

impl UpdateStatus {
    fn chan_mut(&mut self, t: UpdateTarget) -> &mut ChannelStatus {
        match t {
            UpdateTarget::App => &mut self.app,
            UpdateTarget::Os => &mut self.os,
        }
    }

    fn chan(&self, t: UpdateTarget) -> &ChannelStatus {
        match t {
            UpdateTarget::App => &self.app,
            UpdateTarget::Os => &self.os,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    Busy,
    Unconfirmed,
    Unsupported,
    NothingNewer,
    /// An OS update is available; it goes first.
    OsFirst,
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

/// Whether `json` is a releases list at all (a failed check must not erase `latest`).
pub fn is_releases(json: &str) -> bool {
    serde_json::from_str::<Vec<serde_json::Value>>(json).is_ok()
}

/// Newest published (not draft, not prerelease) `X.Y.Z` among tags starting with `prefix`
/// (`v` for the app, `os-v` for the OS). Returns it without the prefix.
pub fn latest_release(json: &str, prefix: &str) -> Option<String> {
    let v: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    v.iter()
        .filter(|r| {
            !r["draft"].as_bool().unwrap_or(false) && !r["prerelease"].as_bool().unwrap_or(false)
        })
        .filter_map(|r| {
            let rest = r["tag_name"].as_str()?.strip_prefix(prefix)?;
            Some((triple(rest)?, rest))
        })
        .max_by_key(|(t, _)| *t)
        .map(|(_, rest)| rest.to_string())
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
/// A pre-release (`-rc1`, `-beta.2`) ranks below the same plain version; `-3-gabc` (git describe) does not.
pub fn is_newer(latest: &str, installed: &str) -> bool {
    fn pre(v: &str) -> bool {
        let rest = v.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        rest.strip_prefix('-')
            .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_alphabetic()))
    }
    match (triple(latest), triple(installed)) {
        (Some(l), Some(i)) => l > i || (l == i && pre(installed) && !pre(latest)),
        _ => false,
    }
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
    /// Delay after the first failed check, doubling up to `every`.
    pub retry_base: Duration,
    /// Delay after a successful check.
    pub every: Duration,
    pub now: Arc<dyn Fn() -> LocalTime + Send + Sync>,
}

impl Default for UpdaterOpts {
    fn default() -> Self {
        Self {
            tick: Duration::from_secs(60),
            retry_base: RETRY_BASE,
            every: CHECK_EVERY,
            now: Arc::new(LocalTime::now),
        }
    }
}

struct Inner {
    state: Arc<AppState>,
    ops: Arc<dyn SystemOps>,
    os_supported: bool,
    /// Exists while the booted OS slot is not yet confirmed good.
    os_pending: PathBuf,
    /// Base of the app versions (`/data/app`); `pending` inside it marks an unconfirmed app.
    app_dir: PathBuf,
    paths: OsPaths,
    /// `None` disables app updates.
    app_key: Option<VerifyingKey>,
    /// One install at a time, either channel.
    installing: AtomicBool,
    book: Mutex<Book>,
    now: Arc<dyn Fn() -> LocalTime + Send + Sync>,
    retry_base: Duration,
    every: Duration,
}

#[derive(Default)]
struct Book {
    last_check: Option<Instant>,
    /// Consecutive failed release checks.
    failures: u32,
    last_attempt_day: Option<i32>,
    /// App release that needs a newer OS than the running one; skipped by the nightly run.
    app_needs_os: Option<String>,
}

/// How long to wait after the last check before the next one.
fn check_wait(failures: u32, base: Duration, every: Duration) -> Duration {
    if failures == 0 {
        return every;
    }
    base.saturating_mul(1u32 << (failures - 1).min(16))
        .min(every)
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
        let os_version = std::fs::read_to_string(&paths.os_release)
            .ok()
            .and_then(|s| parse_os_version(&s));
        let os_supported = os_version.is_some();
        let app_key =
            std::fs::read_to_string(&paths.app_pub).ok().and_then(
                |p| match appbundle::parse_pubkey(&p) {
                    Ok(k) => Some(k),
                    Err(e) => {
                        eprintln!("pi-matrix: {}: {e}", paths.app_pub.display());
                        None
                    }
                },
            );
        let app_supported = app_key.is_some();
        let idle = |ok| {
            if ok {
                UpdateState::Idle
            } else {
                UpdateState::Unsupported
            }
        };
        state.modify_update(|u| {
            u.os.installed = os_version.clone();
            u.os.state = idle(os_supported);
            u.app.installed = Some(env!("CARGO_PKG_VERSION").to_string());
            u.app.state = idle(app_supported);
            u.app.failed = appbundle::failed(&paths.app);
        });
        let inner = Arc::new(Inner {
            state,
            ops,
            os_supported,
            os_pending: paths.state.join("update-pending"),
            app_dir: paths.app.clone(),
            paths,
            app_key,
            installing: AtomicBool::new(false),
            book: Mutex::default(),
            now: opts.now,
            retry_base: opts.retry_base,
            every: opts.every,
        });
        if os_supported || app_supported {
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
    fn supported(&self, t: UpdateTarget) -> bool {
        match t {
            UpdateTarget::App => self.app_key.is_some(),
            UpdateTarget::Os => self.os_supported,
        }
    }

    /// An earlier install of this channel is still waiting for confirmation.
    fn unconfirmed(&self, t: UpdateTarget) -> bool {
        match t {
            UpdateTarget::App => appbundle::pending(&self.app_dir).is_some(),
            UpdateTarget::Os => self.os_pending.exists(),
        }
    }

    fn newer(&self, t: UpdateTarget) -> bool {
        let s = self.state.update_status();
        let c = s.chan(t);
        matches!((&c.latest, &c.installed), (Some(l), Some(i)) if is_newer(l, i))
    }

    /// Newer than installed, not a rolled-back version, and nothing waiting for confirmation.
    fn wanted(&self, t: UpdateTarget) -> bool {
        let s = self.state.update_status();
        let c = s.chan(t);
        self.supported(t)
            && self.newer(t)
            && c.failed.as_deref() != c.latest.as_deref()
            && !self.unconfirmed(t)
            && !(t == UpdateTarget::App
                && lock(&self.book).app_needs_os.as_deref() == c.latest.as_deref())
    }

    fn step(&self) {
        if self.installing.load(SeqCst) {
            return;
        }
        let now = (self.now)();
        let today = day_key(&now);
        let stale = {
            let b = lock(&self.book);
            b.last_check
                .is_none_or(|t| t.elapsed() >= check_wait(b.failures, self.retry_base, self.every))
        };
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
            // OS first: a newer app may need it (`min_os`), and the reboot ends the run anyway.
            for t in [UpdateTarget::Os, UpdateTarget::App] {
                if self.wanted(t) && !self.installing.swap(true, SeqCst) && self.start_install(t) {
                    return;
                }
            }
        }
    }

    /// Re-read the releases and rollback state. Returns whether the release check worked.
    fn refresh(&self) -> bool {
        lock(&self.book).last_check = Some(Instant::now());
        let releases = self
            .ops
            .output(&[
                "curl",
                "-fsS",
                "--proto",
                "=https",
                "--max-filesize",
                "4194304",
                "--max-time",
                "20",
                "-H",
                "Accept: application/vnd.github+json",
                RELEASES_URL,
            ])
            .ok()
            .filter(|j| is_releases(j));
        let rauc = self
            .ops
            .output(&["rauc", "status", "--output-format=json"])
            .ok();
        let ok = releases.is_some();
        {
            let mut b = lock(&self.book);
            b.failures = if ok { 0 } else { b.failures.saturating_add(1) };
        }
        let app_failed = appbundle::failed(&self.app_dir);
        self.state.modify_update(|u| {
            if let Some(j) = &releases {
                u.app.latest = latest_release(j, "v");
                u.os.latest = latest_release(j, "os-v");
            }
            if let Some(r) = rauc {
                u.os.failed = rolled_back(&r)
                    .filter(|f| u.os.installed.as_deref().is_none_or(|i| is_newer(f, i)));
            }
            u.app.failed = app_failed;
        });
        ok
    }

    /// Run the installer (blocking); false if it failed. The caller holds the `installing` flag.
    fn start_install(&self, t: UpdateTarget) -> bool {
        self.state.modify_update(|u| {
            let c = u.chan_mut(t);
            c.state = UpdateState::Installing;
            c.error = None;
        });
        let latest = self.state.update_status().chan(t).latest.clone();
        let r = match (t, latest) {
            (_, None) => Err("no release to install".to_string()),
            (UpdateTarget::Os, Some(l)) => self.install_os(&l),
            (UpdateTarget::App, Some(l)) => self.install_app(&l),
        };
        let ok = r.is_ok();
        if let Err(e) = r {
            if t == UpdateTarget::App && e.starts_with(OS_REQUIRED) {
                lock(&self.book).app_needs_os = self.state.update_status().app.latest.clone();
            }
            self.installing.store(false, SeqCst);
            self.state.modify_update(|u| {
                let c = u.chan_mut(t);
                c.state = UpdateState::Idle;
                c.error = Some(e);
            });
        }
        ok
    }

    fn install_os(&self, latest: &str) -> Result<(), String> {
        let url = format!("{DOWNLOAD_URL}/os-v{latest}/{OS_ASSET}");
        // The install reboots the unit: settings still in the debounce window go to disk first.
        self.state.flush();
        self.ops
            .run_deadline(&["pi-matrix-update", &url], INSTALL_DEADLINE)
    }

    /// Download, verify and activate the app bundle, then restart the services onto it.
    fn install_app(&self, latest: &str) -> Result<(), String> {
        self.app_key.as_ref().ok_or("app updates are disabled")?;
        let stage = self.paths.staging.clone();
        let _ = std::fs::remove_dir_all(&stage);
        std::fs::create_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
        let res = (|| {
            for (name, url) in [
                ("bundle", format!("{DOWNLOAD_URL}/v{latest}/{APP_ASSET}")),
                ("sig", format!("{DOWNLOAD_URL}/v{latest}/{APP_ASSET}.sig")),
            ] {
                let path = stage.join(name);
                let p = path.to_string_lossy();
                self.ops
                    .run_deadline(
                        &[
                            "curl",
                            "-fsSL",
                            "--proto",
                            "=https",
                            "--max-filesize",
                            MAX_DOWNLOAD,
                            "--max-time",
                            "600",
                            "-o",
                            &p,
                            &url,
                        ],
                        DOWNLOAD_DEADLINE,
                    )
                    .map_err(|e| format!("download failed: {e}"))?;
            }
            // Verified and unpacked by the root helper, not by this process.
            let req = crate::helper::Req::AppInstall {
                version: latest.trim_start_matches('v').to_string(),
            };
            self.ops.privileged(&req, &self.paths).map(|_| ())
        })();
        let _ = std::fs::remove_dir_all(&stage);
        res?;
        self.state.flush();
        // Fans first; the restart also stops this process.
        self.ops.run(&[
            "systemctl",
            "--no-block",
            "restart",
            "pi-matrix-fans.service",
            "pi-matrix.service",
        ])
    }
}

impl UpdaterHandle {
    /// Start an install of the latest release of `t` (blocking while it checks for one).
    pub fn install(&self, t: UpdateTarget) -> Result<(), UpdateError> {
        let i = &self.0;
        if !i.supported(t) {
            return Err(UpdateError::Unsupported);
        }
        // The previous version is the only known-good fallback until this one is confirmed.
        if i.unconfirmed(t) {
            return Err(UpdateError::Unconfirmed);
        }
        if t == UpdateTarget::App && i.wanted(UpdateTarget::Os) {
            return Err(UpdateError::OsFirst);
        }
        if i.installing.swap(true, SeqCst) {
            return Err(UpdateError::Busy);
        }
        let fresh = lock(&i.book)
            .last_check
            .is_some_and(|c| c.elapsed() < REUSE_CHECK);
        if !fresh {
            i.refresh();
        }
        if !i.newer(t) {
            i.installing.store(false, SeqCst);
            return Err(UpdateError::NothingNewer);
        }
        let inner = self.0.clone();
        std::thread::spawn(move || {
            inner.start_install(t);
        });
        Ok(())
    }

    pub fn status(&self) -> UpdateStatus {
        self.0.state.update_status()
    }

    pub fn patch_settings(&self, p: serde_json::Value) -> Result<UpdateStatus, SettingsError> {
        self.0.state.patch_update_settings(p)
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

    const RELEASES: &str = r#"[
      {"tag_name":"os-v0.4.0","draft":false,"prerelease":false},
      {"tag_name":"v0.3.1-rc1","draft":false,"prerelease":true},
      {"tag_name":"v0.10.0","draft":true,"prerelease":false},
      {"tag_name":"v0.3.0","draft":false,"prerelease":false},
      {"tag_name":"v0.9.2","draft":false,"prerelease":false},
      {"tag_name":"os-v0.2.0","draft":false,"prerelease":false},
      {"tag_name":"vjunk","draft":false,"prerelease":false}]"#;

    #[test]
    fn newest_release_per_channel() {
        assert_eq!(latest_release(RELEASES, "v"), Some("0.9.2".into()));
        assert_eq!(latest_release(RELEASES, "os-v"), Some("0.4.0".into()));
        assert_eq!(latest_release("[]", "v"), None);
        assert_eq!(latest_release("nope", "v"), None);
        assert!(is_releases("[]") && !is_releases("{\"message\":\"rate limited\"}"));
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
        assert!(is_newer("0.3.0", "0.3.0-rc1"));
        assert!(!is_newer("0.3.0-rc1", "0.3.0"));
        assert!(!is_newer("0.3.0-rc2", "0.3.0-rc1"));
        assert!(!is_newer("0.3.0", "0.3.0-3-gabc"));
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
    fn check_backoff() {
        let s = Duration::from_secs;
        let w = |f| check_wait(f, RETRY_BASE, CHECK_EVERY);
        assert_eq!(w(0), CHECK_EVERY);
        assert_eq!(w(1), s(60));
        assert_eq!(w(2), s(120));
        assert_eq!(w(3), s(240));
        assert_eq!(w(7), CHECK_EVERY);
        assert_eq!(w(u32::MAX), CHECK_EVERY);
    }

    #[test]
    fn nightly_window() {
        assert!(due(t(3), None, 1));
        assert!(!due(t(3), Some(1), 1));
        assert!(due(t(3), Some(0), 1));
        assert!(!due(t(4), None, 1));
    }
}
