//! App and OS update status, manual trigger and the nightly auto-update, all through `SystemOps`.
//!
//! GitHub is contacted only by the nightly run (03:xx, automatic updates on) and by a user's check or
//! install. The updater thread does not tick: it sleeps on a wall-clock timer until the next window and
//! is woken by a change of the auto setting or the time zone, a clock step, or the handle going away.
//!
//! Two channels: the app (signed bundle in `/data/app`, tags `vX.Y.Z`) and the OS (RAUC bundle).
//! Both are discovered from the GitHub releases list. Separate streams: the OS bundle is an asset
//! (`pi-matrix-rpi4.raucb`) of an `os-vX.Y.Z` release; the OS bundle of a `vX.Y.Z` app release
//! (`pi-matrix-rpi4-os-X.Y.Z.raucb`, v0.1.70 to v0.1.7x) still counts.

use crate::appbundle;
use crate::models::UpdateSettings;
use crate::settings::SettingsError;
use crate::state::AppState;
use crate::system::{OsPaths, SystemOps};
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

const RELEASES_URL: &str = "https://api.github.com/repos/metril/pi-matrix/releases";
/// Releases per page, and the most pages read while looking for the newest `os-v*` release (app releases
/// are more frequent and can push it off the first page).
const RELEASES_PER_PAGE: usize = 100;
const RELEASES_MAX_PAGES: usize = 3;
const DOWNLOAD_URL: &str = "https://github.com/metril/pi-matrix/releases/download";
const APP_ASSET: &str = "pi-matrix-app-aarch64.tar.gz";
/// Bundle asset of a legacy `os-v*` release.
const OS_ASSET_LEGACY: &str = "pi-matrix-rpi4.raucb";
const OS_ASSET_PREFIX: &str = "pi-matrix-rpi4-os-";
/// First OS whose root helper accepts the bundle URL of an app release; older ones need one manual install.
const MIN_HELPER_OS: &str = "0.7.2";
const OS_ASSET_SUFFIX: &str = ".raucb";
/// Largest app bundle download (bytes).
const MAX_DOWNLOAD: &str = "134217728";
/// Prefix of the error for an app bundle whose `min_os` is above the running OS.
pub const OS_REQUIRED: &str = "OS update required";
const NIGHT_HOUR: i32 = 3;
/// Length of the nightly window (seconds).
const NIGHT_LEN: i64 = 3600;
/// Delay (seconds) before the first retry of a failed nightly check; doubles with each one.
const RETRY_BASE: i64 = 300;
/// Checks per night, the first included: 03:00, 03:05, 03:15 and 03:35.
const NIGHT_TRIES: u32 = 4;
/// Error shown on both channels when a manual check couldn't reach the releases.
const CHECK_ERR: &str = "couldn't check for updates";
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
    /// Git tag of the release that carries `latest` (for its release notes).
    pub release_tag: Option<String>,
    /// Why the update is not installed automatically (e.g. it needs a manual install once).
    pub note: Option<String>,
    pub state: UpdateState,
    /// Version that was installed but rolled back; not retried automatically.
    pub failed: Option<String>,
    /// Why the last install failed.
    pub error: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq, Default)]
pub struct UpdateStatus {
    /// Check for and install updates nightly (OS first, then app).
    pub auto: bool,
    pub app: ChannelStatus,
    pub os: ChannelStatus,
    /// Whether the last release check worked; absent before any check. Checks run at night while `auto`
    /// is on and when asked for, so the channels may hold nothing or old information.
    pub last_check_ok: Option<bool>,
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
    /// The unit's helper cannot install this OS; it needs a manual install once.
    ManualInstall,
    /// The check before the install failed, and nothing newer is known.
    CheckFailed,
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

/// `X.Y.Z` and nothing else (no suffix, no sign, no leading `v`).
fn exact(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.split('.');
    let mut part = || {
        let p = it.next()?;
        (!p.is_empty() && p.bytes().all(|c| c.is_ascii_digit())).then(|| p.parse().ok())?
    };
    let t = (part()?, part()?, part()?);
    it.next().is_none().then_some(t)
}

fn published(r: &serde_json::Value) -> bool {
    !r["draft"].as_bool().unwrap_or(false) && !r["prerelease"].as_bool().unwrap_or(false)
}

/// Newest published (not draft, not prerelease) `X.Y.Z` among tags starting with `prefix`
/// (`v` for the app). Returns it without the prefix.
pub fn latest_release(json: &str, prefix: &str) -> Option<String> {
    let v: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    v.iter()
        .filter(|r| published(r))
        .filter_map(|r| {
            let rest = r["tag_name"].as_str()?.strip_prefix(prefix)?;
            Some((exact(rest)?, rest))
        })
        .max_by_key(|(t, _)| *t)
        .map(|(_, rest)| rest.to_string())
}

/// The OS release a unit would install: its version and the tag of the release carrying it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsRelease {
    pub version: String,
    pub tag: String,
}

impl OsRelease {
    /// Download URL of the bundle: the versioned asset of an app release, or the legacy `os-v*` one.
    pub fn url(&self) -> String {
        let asset = if self.tag.starts_with("os-v") {
            OS_ASSET_LEGACY.to_string()
        } else {
            format!("{OS_ASSET_PREFIX}{}{OS_ASSET_SUFFIX}", self.version)
        };
        format!("{DOWNLOAD_URL}/{}/{asset}", self.tag)
    }
}

impl OsRelease {
    /// Why a unit running OS `installed` cannot install this by itself, if it cannot: its root helper
    /// predates app-release URLs and would refuse them.
    pub fn manual_note(&self, installed: Option<&str>) -> Option<String> {
        let old = installed.is_some_and(|i| is_newer(MIN_HELPER_OS, i));
        (old && !self.tag.starts_with("os-v")).then(|| {
            format!(
                "needs a manual install once: rauc install {}, then reboot",
                self.url()
            )
        })
    }
}

/// Whether an `os-v*` release carries its uploaded bundle (a release without it is not installable).
fn has_os_bundle(r: &serde_json::Value) -> bool {
    r["assets"].as_array().is_some_and(|a| {
        a.iter().any(|a| {
            a["name"].as_str() == Some(OS_ASSET_LEGACY) && a["state"].as_str() == Some("uploaded")
        })
    })
}

/// Whether the releases list holds a published `os-vX.Y.Z` release.
fn has_os_release(v: &[serde_json::Value]) -> bool {
    v.iter().filter(|r| published(r)).any(|r| {
        r["tag_name"]
            .as_str()
            .and_then(|t| t.strip_prefix("os-v"))
            .is_some_and(|ver| exact(ver).is_some())
            && has_os_bundle(r)
    })
}

/// Splits `curl -i` output into status code, ETag and body. Output without a status line counts as a bare 200 body.
fn parse_response(raw: &str) -> Option<(u16, Option<String>, String)> {
    if !raw.starts_with("HTTP/") {
        return Some((200, None, raw.to_string()));
    }
    let (head, body) = raw.split_once("\r\n\r\n")?;
    let mut lines = head.split("\r\n");
    let status = lines.next()?.split(' ').nth(1)?.parse().ok()?;
    let etag = lines.find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case("etag").then(|| v.trim().to_string())
    });
    Some((status, etag, body.to_string()))
}

/// Reads releases page by page (`fetch(page)` returns the page's JSON or None) until an `os-v*` release has
/// been seen, a page is short or `RELEASES_MAX_PAGES` is reached. Returns the pages joined into one JSON
/// array; None if any page fails or is not a list (a partial list could hide the newest OS).
pub fn collect_releases(mut fetch: impl FnMut(usize) -> Option<String>) -> Option<String> {
    let mut all: Vec<serde_json::Value> = Vec::new();
    for page in 1..=RELEASES_MAX_PAGES {
        let v: Vec<serde_json::Value> = serde_json::from_str(&fetch(page)?).ok()?;
        let n = v.len();
        all.extend(v);
        if n < RELEASES_PER_PAGE || has_os_release(&all) {
            break;
        }
    }
    serde_json::to_string(&all).ok()
}

/// Newest OS: from published `os-vX.Y.Z` releases, or `v*` releases that carry a `pi-matrix-rpi4-os-X.Y.Z.raucb`
/// asset (v0.1.70 to v0.1.7x). Highest version wins; at equal versions the app release does.
pub fn latest_os(json: &str) -> Option<OsRelease> {
    let v: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    // Newest listed first, and `max_by_key` keeps the last of equals: reverse so the newest release wins a tie.
    v.iter()
        .rev()
        .filter(|r| published(r))
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?;
            if let Some(ver) = tag.strip_prefix("os-v") {
                if !has_os_bundle(r) {
                    return None;
                }
                return Some((exact(ver)?, false, ver.to_string(), tag));
            }
            exact(tag.strip_prefix('v')?)?;
            r["assets"]
                .as_array()?
                .iter()
                .filter(|a| a["state"].as_str() == Some("uploaded"))
                .filter_map(|a| {
                    let ver = a["name"]
                        .as_str()?
                        .strip_prefix(OS_ASSET_PREFIX)?
                        .strip_suffix(OS_ASSET_SUFFIX)?;
                    Some((exact(ver)?, true, ver.to_string(), tag))
                })
                .max_by_key(|(t, ..)| *t)
        })
        .max_by_key(|(t, new, ..)| (*t, *new))
        .map(|(_, _, version, tag)| OsRelease {
            version,
            tag: tag.to_string(),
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

/// The local day holding an instant, with the start (unix seconds) of its nightly window and of the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Night {
    pub day: i32,
    pub start: i64,
    pub next: i64,
}

/// `Night` of `now` in the current time zone. A 03:00 skipped by a DST change moves to the hour after it.
pub fn night_of(now: i64) -> Night {
    let t = now as libc::time_t;
    // SAFETY: localtime_r and gmtime_r write only into our tm; mktime only reads and normalises its copy.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            libc::gmtime_r(&t, &mut tm);
        }
        let at = |days: i32| {
            let mut x = tm;
            x.tm_mday += days;
            x.tm_hour = NIGHT_HOUR;
            x.tm_min = 0;
            x.tm_sec = 0;
            x.tm_isdst = -1;
            libc::mktime(&mut x)
        };
        Night {
            day: (tm.tm_year + 1900) * 10_000 + (tm.tm_mon + 1) * 100 + tm.tm_mday,
            start: at(0),
            next: at(1),
        }
    }
}

/// What the nightly run has done, and so when it acts next.
#[derive(Default, Debug)]
struct Nightly {
    /// Day whose one attempt was made.
    done: Option<i32>,
    /// (day, checks that did not happen or failed, earliest time of the next).
    retry: Option<(i32, u32, i64)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Next {
    Run,
    /// Sleep until this time; `None`: until something changes.
    Wait(Option<i64>),
}

impl Nightly {
    fn next(&self, now: i64, auto: bool, n: Night) -> Next {
        if !auto {
            return Next::Wait(None);
        }
        if now < n.start {
            return Next::Wait(Some(n.start));
        }
        let end = n.start + NIGHT_LEN;
        if now < end && self.done != Some(n.day) {
            match self.retry {
                Some((day, tries, at)) if day == n.day => {
                    if tries < NIGHT_TRIES && at < end {
                        return if now >= at {
                            Next::Run
                        } else {
                            Next::Wait(Some(at))
                        };
                    }
                }
                _ => return Next::Run,
            }
        }
        Next::Wait(Some(n.next))
    }

    /// The clock was stepped: retry times counted on the old one mean nothing.
    fn clock_stepped(&mut self) {
        self.retry = None;
    }

    fn failed(&mut self, now: i64, day: i32) {
        let tries = match self.retry {
            Some((d, t, _)) if d == day => t.saturating_add(1),
            _ => 1,
        };
        let wait = RETRY_BASE << (tries - 1).min(8);
        self.retry = Some((day, tries, now + wait));
    }
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// Takes ownership of a new descriptor; `None` if the call that made it failed.
fn owned(fd: libc::c_int) -> Option<OwnedFd> {
    // SAFETY: a non-negative fd just returned by the kernel is ours alone.
    (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })
}

/// Wakes the updater thread.
struct Wake(OwnedFd);

impl Wake {
    fn new() -> Option<Self> {
        // SAFETY: eventfd takes no pointers.
        owned(unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) }).map(Self)
    }

    fn wake(&self) {
        let one = 1u64.to_ne_bytes();
        // SAFETY: writes the 8 bytes of a live buffer.
        unsafe { libc::write(self.0.as_raw_fd(), one.as_ptr().cast(), one.len()) };
    }
}

/// Reads and discards what is queued on a non-blocking descriptor.
fn drain(fd: &OwnedFd, buf: &mut [u8]) -> isize {
    // SAFETY: reads into a live buffer of the given length.
    unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) }
}

#[derive(Default, Debug)]
struct Woke {
    clock_stepped: bool,
    zone_changed: bool,
}

/// The updater thread's sleep: a `CLOCK_REALTIME` timer that reports clock steps, the wake event and
/// a watch on the time zone link.
struct Waiter {
    timer: OwnedFd,
    wake: Arc<Wake>,
    zone: Option<OwnedFd>,
}

impl Waiter {
    /// `dir` holds the `localtime` link the helper replaces on a time zone change.
    fn new(wake: Arc<Wake>, dir: &std::path::Path) -> Option<Self> {
        // SAFETY: timerfd_create takes no pointers.
        let timer = owned(unsafe {
            libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_CLOEXEC | libc::TFD_NONBLOCK)
        })?;
        let zone = Self::watch(dir);
        if zone.is_none() {
            eprintln!(
                "pi-matrix: cannot watch {} for time zone changes",
                dir.display()
            );
        }
        Some(Self { timer, wake, zone })
    }

    fn watch(dir: &std::path::Path) -> Option<OwnedFd> {
        let path = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()).ok()?;
        // SAFETY: inotify_init1 takes no pointers; `path` is a live C string.
        unsafe {
            let fd = owned(libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK))?;
            let mask = libc::IN_MOVED_TO | libc::IN_CREATE | libc::IN_DELETE;
            (libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), mask) >= 0).then_some(fd)
        }
    }

    /// Sets the timer `secs` from now (`None` disarms it). True if the clock was stepped since the
    /// last sleep, so `secs` may be wrong.
    fn arm(&self, secs: Option<i64>) -> bool {
        // SAFETY: the structs are plain data, zero is valid, and both calls only use our own.
        unsafe {
            let mut it: libc::itimerspec = std::mem::zeroed();
            if let Some(secs) = secs {
                libc::clock_gettime(libc::CLOCK_REALTIME, &mut it.it_value);
                it.it_value.tv_sec += secs.max(1) as libc::time_t;
            }
            let flags = libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET;
            let set =
                || libc::timerfd_settime(self.timer.as_raw_fd(), flags, &it, std::ptr::null_mut());
            if set() >= 0 {
                return false;
            }
            // An unread clock step fails the call with ECANCELED; the next one arms the timer.
            let stepped = std::io::Error::last_os_error().raw_os_error() == Some(libc::ECANCELED);
            if set() < 0 {
                eprintln!(
                    "pi-matrix: update timer: {}",
                    std::io::Error::last_os_error()
                );
            }
            stepped
        }
    }

    /// Sleeps for at most `secs` (`None`: until an event).
    fn wait(&self, secs: Option<i64>) -> Woke {
        if self.arm(secs) {
            return Woke {
                clock_stepped: true,
                ..Woke::default()
            };
        }
        let mut fds = [
            self.timer.as_raw_fd(),
            self.wake.0.as_raw_fd(),
            // poll ignores negative descriptors.
            self.zone.as_ref().map_or(-1, |z| z.as_raw_fd()),
        ]
        .map(|fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        });
        loop {
            // SAFETY: `fds` is a live array of the given length.
            let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, -1) };
            let mut woke = Woke::default();
            if n < 0 {
                continue; // EINTR
            }
            let mut buf = [0u8; 4096];
            if fds[0].revents != 0 && drain(&self.timer, &mut buf) < 0 {
                woke.clock_stepped =
                    std::io::Error::last_os_error().raw_os_error() == Some(libc::ECANCELED);
            }
            if fds[1].revents != 0 {
                drain(&self.wake.0, &mut buf);
            }
            if let Some(z) = self.zone.as_ref().filter(|_| fds[2].revents != 0) {
                loop {
                    let len = drain(z, &mut buf);
                    if len <= 0 {
                        break;
                    }
                    woke.zone_changed |= names_localtime(&buf[..len as usize]);
                }
                // Other files of that directory are not our business.
                if !woke.zone_changed && fds[0].revents == 0 && fds[1].revents == 0 {
                    continue;
                }
            }
            return woke;
        }
    }
}

/// Whether a buffer of inotify events has one for `localtime`.
fn names_localtime(mut b: &[u8]) -> bool {
    const HEAD: usize = std::mem::size_of::<libc::inotify_event>();
    while b.len() >= HEAD {
        let len = u32::from_ne_bytes([b[12], b[13], b[14], b[15]]) as usize;
        let Some(name) = b.get(HEAD..HEAD + len) else {
            break;
        };
        if name.split(|c| *c == 0).next() == Some(b"localtime") {
            return true;
        }
        b = &b[HEAD + len..];
    }
    false
}

#[derive(Clone)]
pub struct UpdaterOpts {
    /// Wall clock, unix seconds.
    pub now: Arc<dyn Fn() -> i64 + Send + Sync>,
    /// Whether the clock is synchronised; `None` uses the unit's time status.
    pub synced: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// Makes libc read the time zone again.
    pub reread_zone: Arc<dyn Fn() + Send + Sync>,
}

impl Default for UpdaterOpts {
    fn default() -> Self {
        Self {
            now: Arc::new(unix_now),
            synced: None,
            reread_zone: Arc::new(crate::pages::refresh_timezone),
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
    now: Arc<dyn Fn() -> i64 + Send + Sync>,
    synced: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    reread_zone: Arc<dyn Fn() + Send + Sync>,
    /// `None` if the updater thread could not be set up (or is not needed).
    wake: Option<Arc<Wake>>,
    /// How often the updater thread has gone to sleep, and until when.
    parked: (Mutex<(u64, Option<i64>)>, Condvar),
    /// Single-flight guard for `refresh`.
    flight: SingleFlight,
}

#[derive(Default)]
struct Flight {
    running: bool,
    /// Bumped when a run finishes; waiters watch it.
    done: u64,
    last_ok: bool,
}

#[derive(Default)]
struct SingleFlight {
    state: Mutex<Flight>,
    done: Condvar,
}

/// Ends a run on drop, so waiters wake even if the run panics (counted as failed).
struct FlightEnd<'a> {
    sf: &'a SingleFlight,
    ok: bool,
}

impl Drop for FlightEnd<'_> {
    fn drop(&mut self) {
        let mut f = self.sf.state.lock().unwrap_or_else(PoisonError::into_inner);
        f.running = false;
        f.done += 1;
        f.last_ok = self.ok;
        self.sf.done.notify_all();
    }
}

impl SingleFlight {
    /// Run `f` unless a run is in progress; then wait for that one and share its result.
    fn run(&self, f: impl FnOnce() -> bool) -> bool {
        let mut st = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if st.running {
            let seen = st.done;
            while st.done == seen {
                st = self.done.wait(st).unwrap_or_else(PoisonError::into_inner);
            }
            return st.last_ok;
        }
        st.running = true;
        drop(st);
        let mut end = FlightEnd {
            sf: self,
            ok: false,
        };
        end.ok = f();
        end.ok
    }
}

#[derive(Default)]
struct Book {
    /// Release-list pages by URL: the last 200's ETag and body, for conditional requests.
    etags: HashMap<String, (String, String)>,
    /// When the last release check worked.
    last_check: Option<Instant>,
    /// Whether the last `rauc status` worked, so `os.failed` can be trusted.
    rauc_ok: bool,
    nightly: Nightly,
    /// App release that needs a newer OS than the running one; skipped by the nightly run.
    app_needs_os: Option<String>,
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
        let wanted = os_supported || app_supported;
        let wake = wanted.then(Wake::new).flatten().map(Arc::new);
        let waiter = wake.clone().and_then(|w| Waiter::new(w, &paths.state));
        if wanted && waiter.is_none() {
            eprintln!(
                "pi-matrix: automatic updates unavailable: {}",
                std::io::Error::last_os_error()
            );
        }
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
            synced: opts.synced,
            reread_zone: opts.reread_zone,
            wake,
            parked: Default::default(),
            flight: SingleFlight::default(),
        });
        if let Some(waiter) = waiter {
            let weak = Arc::downgrade(&inner);
            std::thread::spawn(move || run(weak, waiter));
        }
        UpdaterHandle(inner)
    }
}

fn run(weak: Weak<Inner>, waiter: Waiter) {
    // Rollback state is local and only changes across boots: read it once, without a release check.
    match weak.upgrade() {
        Some(i) => i.read_local(),
        None => return,
    }
    loop {
        let Some(i) = weak.upgrade() else { return };
        let until = i.step();
        let secs = until.map(|t| t - (i.now)());
        let reread_zone = i.reread_zone.clone();
        {
            let mut p = lock(&i.parked.0);
            *p = (p.0 + 1, until);
            i.parked.1.notify_all();
        }
        drop(i);
        let woke = waiter.wait(secs);
        if woke.zone_changed {
            reread_zone();
        }
        if woke.clock_stepped {
            // Retry times counted on the old clock mean nothing now.
            if let Some(i) = weak.upgrade() {
                lock(&i.book).nightly.clock_stepped();
            }
        }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Some(w) = &self.wake {
            w.wake();
        }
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
            && c.note.is_none()
            && !(t == UpdateTarget::App
                && lock(&self.book).app_needs_os.as_deref() == c.latest.as_deref())
    }

    fn clock_synced(&self) -> bool {
        match &self.synced {
            Some(f) => f(),
            None => self.state.snapshot().time.synced,
        }
    }

    /// Does the nightly work if it is due and returns when to wake next (`None`: on an event only).
    fn step(&self) -> Option<i64> {
        loop {
            let now = (self.now)();
            let night = night_of(now);
            let auto = self.state.update_status().auto;
            let next = lock(&self.book).nightly.next(now, auto, night);
            match next {
                Next::Wait(until) => return until,
                Next::Run => {}
            }
            // An unsynchronised clock may not show the real time; nor is a check of use during an install.
            if !self.clock_synced() || self.installing.load(SeqCst) || !self.refresh() {
                lock(&self.book).nightly.failed(now, night.day);
                continue;
            }
            lock(&self.book).nightly.done = Some(night.day);
            // OS first: a newer app may need it (`min_os`), and the reboot ends the run anyway.
            for t in [UpdateTarget::Os, UpdateTarget::App] {
                // Switched off while checking or installing.
                if !self.state.update_status().auto {
                    break;
                }
                // Without rauc's word a rolled-back OS would look installable.
                if t == UpdateTarget::Os && !lock(&self.book).rauc_ok {
                    continue;
                }
                if self.wanted(t) && !self.installing.swap(true, SeqCst) && self.start_install(t) {
                    break;
                }
            }
        }
    }

    /// Why a user's install of `t` cannot start, checking for releases first unless just done.
    fn precheck(&self, t: UpdateTarget) -> Result<(), UpdateError> {
        let fresh = lock(&self.book)
            .last_check
            .is_some_and(|c| c.elapsed() < REUSE_CHECK);
        // A failed check leaves older information, good enough to install from but not to rule it out.
        let checked = fresh || self.refresh();
        if t == UpdateTarget::App && self.wanted(UpdateTarget::Os) {
            return Err(UpdateError::OsFirst);
        }
        if t == UpdateTarget::Os && self.state.update_status().os.note.is_some() {
            return Err(UpdateError::ManualInstall);
        }
        if !self.newer(t) {
            return Err(if checked {
                UpdateError::NothingNewer
            } else {
                UpdateError::CheckFailed
            });
        }
        Ok(())
    }

    fn rauc_status(&self) -> Option<String> {
        let r = self
            .ops
            .output(&["rauc", "status", "--output-format=json"])
            .ok();
        lock(&self.book).rauc_ok = r.is_some();
        r
    }

    /// Publish which versions were rolled back, from local state only.
    fn read_local(&self) {
        let rauc = self.rauc_status();
        let app_failed = appbundle::failed(&self.app_dir);
        self.state.modify_update(|u| {
            set_os_failed(u, rauc);
            u.app.failed = app_failed;
        });
    }

    /// Re-read the releases and rollback state. Returns whether the release check worked. Only one
    /// refresh runs at a time: a caller arriving mid-refresh waits for it and shares its result.
    fn refresh(&self) -> bool {
        self.flight.run(|| self.do_refresh())
    }

    /// One release-list page, using the cached copy when GitHub answers 304 to our ETag.
    fn fetch_page(&self, page: usize) -> Option<String> {
        let url = format!("{RELEASES_URL}?per_page={RELEASES_PER_PAGE}&page={page}");
        let cached = lock(&self.book).etags.get(&url).cloned();
        let inm = cached.as_ref().map(|(e, _)| format!("If-None-Match: {e}"));
        let mut argv = vec![
            "curl",
            "-fsS",
            "-i",
            "--proto",
            "=https",
            "--max-filesize",
            "4194304",
            "--max-time",
            "20",
            "-H",
            "Accept: application/vnd.github+json",
        ];
        if let Some(h) = &inm {
            argv.extend(["-H", h]);
        }
        argv.push(&url);
        let (status, etag, body) = parse_response(&self.ops.output(&argv).ok()?)?;
        match (status, cached) {
            (304, Some((_, body))) => Some(body),
            (200, _) => {
                let mut b = lock(&self.book);
                match etag {
                    Some(e) => b.etags.insert(url, (e, body.clone())),
                    None => b.etags.remove(&url),
                };
                Some(body)
            }
            _ => None,
        }
    }

    fn do_refresh(&self) -> bool {
        let releases = collect_releases(|page| self.fetch_page(page));
        let rauc = self.rauc_status();
        let ok = releases.is_some();
        lock(&self.book).last_check = ok.then(Instant::now);
        let app_failed = appbundle::failed(&self.app_dir);
        self.state.modify_update(|u| {
            if let Some(j) = &releases {
                u.app.latest = latest_release(j, "v");
                u.app.release_tag = u.app.latest.as_ref().map(|v| format!("v{v}"));
                let os = latest_os(j);
                u.os.latest = os.as_ref().map(|o| o.version.clone());
                u.os.note = os.as_ref().and_then(|o| {
                    o.manual_note(u.os.installed.as_deref())
                        .filter(|_| is_newer(&o.version, u.os.installed.as_deref().unwrap_or("0")))
                });
                u.os.release_tag = os.map(|o| o.tag);
            }
            set_os_failed(u, rauc);
            u.app.failed = app_failed;
            u.last_check_ok = Some(ok);
            for c in [&mut u.app, &mut u.os] {
                if !ok && c.state == UpdateState::Idle && c.error.is_none() {
                    c.error = Some(CHECK_ERR.into());
                } else if ok && c.error.as_deref() == Some(CHECK_ERR) {
                    c.error = None;
                }
            }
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
            (UpdateTarget::Os, Some(l)) => {
                let tag = self
                    .state
                    .update_status()
                    .os
                    .release_tag
                    .unwrap_or_default();
                self.install_os(&OsRelease { version: l, tag })
            }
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

    fn install_os(&self, rel: &OsRelease) -> Result<(), String> {
        let url = rel.url();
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
        if i.installing.swap(true, SeqCst) {
            return Err(UpdateError::Busy);
        }
        if let Err(e) = i.precheck(t) {
            i.installing.store(false, SeqCst);
            return Err(e);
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

    /// Check for releases now (blocking); joins a check already running. A failed check is
    /// reported in each channel's `error`; the next good check clears it.
    pub fn check(&self) -> UpdateStatus {
        let i = &self.0;
        if !i.installing.load(SeqCst) {
            i.refresh();
        }
        i.state.update_status()
    }

    pub fn patch_settings(&self, p: serde_json::Value) -> Result<UpdateStatus, SettingsError> {
        let r = self.0.state.patch_update_settings(p);
        self.wake();
        r
    }

    pub fn set_settings(&self, s: UpdateSettings) -> Result<UpdateStatus, SettingsError> {
        let r = self.0.state.set_update_settings(s);
        self.wake();
        r
    }

    /// Make the updater thread look at the clock and settings again.
    pub fn wake(&self) {
        if let Some(w) = &self.0.wake {
            w.wake();
        }
    }

    /// Waits until the updater thread has gone to sleep more than `after` times; returns the count and
    /// the wall-clock time it sleeps until. For tests; `None` on timeout.
    pub fn wait_parked(&self, after: u64, timeout: Duration) -> Option<(u64, Option<i64>)> {
        let (m, c) = &self.0.parked;
        let (p, r) = c
            .wait_timeout_while(lock(m), timeout, |p| p.0 <= after)
            .unwrap_or_else(PoisonError::into_inner);
        (!r.timed_out()).then_some(*p)
    }
}

/// `os.failed` from `rauc status`, if newer than what runs.
fn set_os_failed(u: &mut UpdateStatus, rauc: Option<String>) {
    if let Some(r) = rauc {
        u.os.failed =
            rolled_back(&r).filter(|f| u.os.installed.as_deref().is_none_or(|i| is_newer(f, i)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(latest_release("[]", "v"), None);
        assert_eq!(latest_release("nope", "v"), None);
        assert!(is_releases("[]") && !is_releases("{\"message\":\"rate limited\"}"));
    }

    fn rel(tag: &str, assets: &[&str], draft: bool, pre: bool) -> String {
        let a: Vec<String> = assets
            .iter()
            .map(|n| format!(r#"{{"name":"{n}","state":"uploaded"}}"#))
            .collect();
        format!(
            r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{pre},"assets":[{}]}}"#,
            a.join(",")
        )
    }

    fn os(list: &[String]) -> Option<(String, String)> {
        latest_os(&format!("[{}]", list.join(","))).map(|o| (o.version, o.tag))
    }

    fn page(tags: &[String]) -> String {
        format!("[{}]", tags.join(","))
    }

    fn app_pages(n: usize) -> Vec<String> {
        (0..n)
            .map(|i| {
                rel(
                    &format!("v0.1.{i}"),
                    &["pi-matrix-app-aarch64.tar.gz"],
                    false,
                    false,
                )
            })
            .collect()
    }

    #[test]
    fn pagination_stops_once_an_os_release_is_seen() {
        let mut calls = Vec::new();
        let got = collect_releases(|p| {
            calls.push(p);
            Some(match p {
                1 => page(&app_pages(RELEASES_PER_PAGE)),
                _ => {
                    let mut l = app_pages(5);
                    l.push(rel("os-v0.7.2", &["pi-matrix-rpi4.raucb"], false, false));
                    page(&l)
                }
            })
        })
        .unwrap();
        assert_eq!(calls, vec![1, 2]);
        let o = latest_os(&got).unwrap();
        assert_eq!((o.version.as_str(), o.tag.as_str()), ("0.7.2", "os-v0.7.2"));
    }

    #[test]
    fn pagination_is_capped_short_stops_and_fails_closed() {
        // Never an os-v release and always full pages: at most RELEASES_MAX_PAGES requests.
        let mut n = 0;
        let got = collect_releases(|_| {
            n += 1;
            Some(page(&app_pages(RELEASES_PER_PAGE)))
        })
        .unwrap();
        assert_eq!(n, RELEASES_MAX_PAGES);
        assert_eq!(latest_os(&got), None);
        // A short first page ends the walk.
        let mut n = 0;
        collect_releases(|_| {
            n += 1;
            Some(page(&app_pages(3)))
        })
        .unwrap();
        assert_eq!(n, 1);
        // A draft or malformed os-v tag does not count as seen.
        let mut n = 0;
        collect_releases(|_| {
            n += 1;
            let mut l = app_pages(RELEASES_PER_PAGE - 2);
            l.push(rel("os-v0.9.0", &[], true, false));
            l.push(rel("os-v0.9.0-rc1", &[], false, false));
            Some(page(&l))
        });
        assert_eq!(n, RELEASES_MAX_PAGES);
        // A failing or non-list page fails the whole check.
        assert_eq!(
            collect_releases(|p| (p == 1).then(|| page(&app_pages(RELEASES_PER_PAGE)))),
            None
        );
        assert_eq!(
            collect_releases(|_| Some("{\"message\":\"x\"}".into())),
            None
        );
    }

    #[test]
    fn os_from_app_release_assets() {
        let new = |t: &str, v: &str| {
            rel(
                t,
                &[&format!("pi-matrix-rpi4-os-{v}.raucb"), "x.tar.gz"],
                false,
                false,
            )
        };
        assert_eq!(
            os(&[new("v0.1.70", "0.7.1")]),
            Some(("0.7.1".into(), "v0.1.70".into()))
        );
        // No OS asset: not an OS release.
        assert_eq!(
            os(&[rel(
                "v0.1.71",
                &["pi-matrix-app-aarch64.tar.gz"],
                false,
                false
            )]),
            None
        );
        // The img asset alone does not count; the bundle does.
        assert_eq!(
            os(&[rel(
                "v0.1.71",
                &["pi-matrix-rpi4-os-0.8.0.img.xz"],
                false,
                false
            )]),
            None
        );
        // Newest OS version wins, not the newest release (an app-only release in between).
        assert_eq!(
            os(&[
                rel("v0.1.72", &[], false, false),
                new("v0.1.71", "0.8.0"),
                new("v0.1.70", "0.7.1"),
            ]),
            Some(("0.8.0".into(), "v0.1.71".into()))
        );
        // Same version on several releases: the newest listed.
        assert_eq!(
            os(&[new("v0.1.71", "0.8.0"), new("v0.1.70", "0.8.0")]),
            Some(("0.8.0".into(), "v0.1.71".into()))
        );
    }

    #[test]
    fn os_ignores_draft_prerelease_and_junk() {
        let a = "pi-matrix-rpi4-os-0.9.0.raucb";
        assert_eq!(
            os(&[
                rel("v0.1.73", &[a], true, false),
                rel("v0.1.72", &[a], false, true),
                rel("vjunk", &[a], false, false),
                rel("v0.1.71", &["pi-matrix-rpi4-os-junk.raucb"], false, false),
                rel("os-v0.9.0", &[], true, false),
            ]),
            None
        );
        assert_eq!(latest_os("nope"), None);
        assert_eq!(latest_os("[]"), None);
    }

    #[test]
    fn os_legacy_release_still_counts() {
        let a = rel("v0.1.70", &["pi-matrix-rpi4-os-0.7.1.raucb"], false, false);
        let old = rel("os-v0.7.0", &["pi-matrix-rpi4.raucb"], false, false);
        assert_eq!(
            os(&[a.clone(), old]),
            Some(("0.7.1".into(), "v0.1.70".into()))
        );
        let newer = rel("os-v0.7.2", &["pi-matrix-rpi4.raucb"], false, false);
        let o = latest_os(&format!("[{a},{newer}]")).unwrap();
        assert_eq!((o.version.as_str(), o.tag.as_str()), ("0.7.2", "os-v0.7.2"));
        assert_eq!(
            o.url(),
            "https://github.com/metril/pi-matrix/releases/download/os-v0.7.2/pi-matrix-rpi4.raucb"
        );
        // Equal version: the app release carrying the asset wins over the legacy tag.
        let same = rel("os-v0.7.1", &["pi-matrix-rpi4.raucb"], false, false);
        assert_eq!(os(&[same, a]), Some(("0.7.1".into(), "v0.1.70".into())));
    }

    #[test]
    fn os_requires_uploaded_assets_and_exact_versions() {
        let pending = r#"[{"tag_name":"v0.1.70","draft":false,"prerelease":false,
          "assets":[{"name":"pi-matrix-rpi4-os-0.7.2.raucb","state":"starter"}]}]"#;
        assert_eq!(latest_os(pending), None);
        let no_state = r#"[{"tag_name":"v0.1.70","draft":false,"prerelease":false,
          "assets":[{"name":"pi-matrix-rpi4-os-0.7.2.raucb"}]}]"#;
        assert_eq!(latest_os(no_state), None);
        let a = "pi-matrix-rpi4-os-0.7.2.raucb";
        for tag in ["v0.1.70-rc1", "v0.1", "v0.1.70.1", "v+1.2.3", "v0.1.7a"] {
            assert_eq!(os(&[rel(tag, &[a], false, false)]), None, "{tag}");
        }
        for asset in [
            "pi-matrix-rpi4-os-0.7.2-rc1.raucb",
            "pi-matrix-rpi4-os-0.7.raucb",
            "pi-matrix-rpi4-os-0.7.2.1.raucb",
        ] {
            assert_eq!(
                os(&[rel("v0.1.70", &[asset], false, false)]),
                None,
                "{asset}"
            );
        }
        assert_eq!(os(&[rel("os-v0.7.2-rc1", &[], false, false)]), None);
        // An os-v release without its uploaded bundle is ignored (the older one with it wins).
        let none = rel("os-v0.7.3", &[], false, false);
        let other = rel("os-v0.7.3", &["notes.txt"], false, false);
        let pending = r#"{"tag_name":"os-v0.7.3","draft":false,"prerelease":false,"assets":[{"name":"pi-matrix-rpi4.raucb","state":"starter"}]}"#.to_string();
        let ok = rel("os-v0.7.2", &["pi-matrix-rpi4.raucb"], false, false);
        for bad in [none, other, pending] {
            assert_eq!(os(std::slice::from_ref(&bad)), None);
            assert_eq!(
                os(&[bad, ok.clone()]),
                Some(("0.7.2".into(), "os-v0.7.2".into()))
            );
        }
        let j = r#"[{"tag_name":"v0.1.70-rc1","draft":false,"prerelease":false},
          {"tag_name":"v0.1.69","draft":false,"prerelease":false}]"#;
        assert_eq!(latest_release(j, "v"), Some("0.1.69".into()));
    }

    #[test]
    fn old_helpers_need_a_manual_install_for_app_release_bundles() {
        let new = OsRelease {
            version: "0.8.0".into(),
            tag: "v0.1.70".into(),
        };
        assert!(new
            .manual_note(Some("0.7.1"))
            .unwrap()
            .contains("manual install once"));
        assert!(new.manual_note(Some("0.7.2")).is_none());
        assert!(new.manual_note(Some("0.7.2-3-gabc")).is_none());
        assert!(new.manual_note(None).is_none());
        let legacy = OsRelease {
            version: "0.7.0".into(),
            tag: "os-v0.7.0".into(),
        };
        assert!(legacy.manual_note(Some("0.6.0")).is_none());
    }

    #[test]
    fn os_url_points_at_the_versioned_asset() {
        let o = OsRelease {
            version: "0.7.1".into(),
            tag: "v0.1.70".into(),
        };
        assert_eq!(
            o.url(),
            "https://github.com/metril/pi-matrix/releases/download/v0.1.70/pi-matrix-rpi4-os-0.7.1.raucb"
        );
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
    fn single_flight_recovers_from_panic() {
        let sf = SingleFlight::default();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sf.run(|| panic!("x"))));
        assert!(r.is_err());
        assert!(!sf.state.lock().unwrap().running);
        assert!(sf.run(|| true));
    }

    const NIGHT: Night = Night {
        day: 2,
        start: 100_000,
        next: 186_400,
    };

    #[test]
    fn auto_off_waits_for_an_event() {
        let n = Nightly::default();
        assert_eq!(n.next(100_000, false, NIGHT), Next::Wait(None));
    }

    #[test]
    fn sleeps_until_the_window_and_runs_once_in_it() {
        let mut n = Nightly::default();
        assert_eq!(n.next(99_000, true, NIGHT), Next::Wait(Some(100_000)));
        assert_eq!(n.next(100_000, true, NIGHT), Next::Run);
        assert_eq!(n.next(103_599, true, NIGHT), Next::Run);
        assert_eq!(n.next(103_600, true, NIGHT), Next::Wait(Some(186_400)));
        n.done = Some(2);
        assert_eq!(n.next(100_100, true, NIGHT), Next::Wait(Some(186_400)));
    }

    #[test]
    fn retries_with_growing_spacing_then_waits_for_the_next_night() {
        let mut n = Nightly::default();
        let mut now = NIGHT.start;
        let mut at = vec![now];
        loop {
            n.failed(now, NIGHT.day);
            match n.next(now, true, NIGHT) {
                Next::Wait(Some(t)) if t < NIGHT.next => {
                    assert_eq!(n.next(t, true, NIGHT), Next::Run);
                    now = t;
                    at.push(t);
                }
                other => {
                    assert_eq!(other, Next::Wait(Some(NIGHT.next)));
                    break;
                }
            }
        }
        let m: Vec<i64> = at.iter().map(|t| (t - NIGHT.start) / 60).collect();
        assert_eq!(m, [0, 5, 15, 35]);
        // Another day starts over.
        let next = Night { day: 3, ..NIGHT };
        assert_eq!(n.next(NIGHT.start, true, next), Next::Run);
        // A retry that would fall after the window is not made.
        let mut n = Nightly::default();
        n.failed(NIGHT.start + NIGHT_LEN - 60, NIGHT.day);
        assert_eq!(
            n.next(NIGHT.start + NIGHT_LEN - 60, true, NIGHT),
            Next::Wait(Some(NIGHT.next))
        );
    }

    /// Run in a child process with a DST zone in `TZ` (a POSIX rule, no tzdata needed).
    #[test]
    #[ignore = "helper of night_follows_dst"]
    fn dst_child() {
        let h = 3600;
        // 2026-03-29 00:00 UTC. EET: 03:00 jumps to 04:00 local at 01:00 UTC.
        let spring = 1_774_742_400;
        let n = night_of(spring - h);
        assert_eq!((n.day, n.start), (20260329, spring + h), "skipped 03:00");
        assert_eq!(n.next, spring + 24 * h, "03:00 EEST the next day");
        // The day before: the next window is 23 hours minus nothing away, not 24.
        let n = night_of(spring - 12 * h);
        assert_eq!(
            (n.day, n.start, n.next),
            (20260328, spring - 23 * h, spring + h)
        );
        // 2026-10-25: 04:00 EEST falls back to 03:00 EET at 01:00 UTC, so 03:xx happens twice.
        let autumn = 1_792_886_400;
        let n = night_of(autumn);
        assert!(
            n.start == autumn || n.start == autumn + h,
            "{}",
            n.start - autumn
        );
        assert_eq!(n.next, autumn + 25 * h);
        assert_eq!(night_of(autumn + h).day, n.day);
    }

    #[test]
    fn night_follows_dst() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .env("TZ", "EET-2EEST,M3.5.0/3,M10.5.0/4")
            .args(["--exact", "update::tests::dst_child", "--ignored"])
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success() && log.contains("1 passed"), "{log}");
    }

    #[test]
    fn a_clock_step_drops_the_retry_time() {
        let mut n = Nightly::default();
        n.failed(NIGHT.start, NIGHT.day);
        n.clock_stepped();
        assert_eq!(n.next(NIGHT.start, true, NIGHT), Next::Run);
    }

    #[test]
    fn the_timer_fires() {
        let dir = tempfile::tempdir().unwrap();
        let w = Waiter::new(Arc::new(Wake::new().unwrap()), dir.path()).unwrap();
        let start = Instant::now();
        let woke = w.wait(Some(1));
        assert!(start.elapsed() >= Duration::from_millis(900));
        assert!(!woke.clock_stepped && !woke.zone_changed);
    }

    #[test]
    fn inotify_events_name_localtime() {
        let ev = |name: &str| {
            let mut b = vec![0u8; 16];
            b[12..16].copy_from_slice(&16u32.to_ne_bytes());
            let mut n = name.as_bytes().to_vec();
            n.resize(16, 0);
            b.extend(n);
            b
        };
        assert!(names_localtime(
            &[ev("update-pending"), ev("localtime")].concat()
        ));
        assert!(!names_localtime(&ev("localtime.new")));
        assert!(!names_localtime(&[1, 2, 3]));
    }
}
