//! Persistent settings store.

use crate::models::{FieldError, Settings, Validate};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use thiserror::Error;

const FILE: &str = "settings.json";

#[derive(Debug, Clone, PartialEq, Error)]
pub enum SettingsError {
    #[error("{0}")]
    Invalid(FieldError),
    #[error("cannot persist settings: {0}")]
    Io(String),
}

/// Quiet time after the last change before `settings.json` is written.
const DEBOUNCE: Duration = Duration::from_secs(2);
/// Longest a continuous stream of changes may delay a write.
const MAX_DELAY: Duration = Duration::from_secs(10);

/// Settings live in memory; changes apply at once and reach disk after a quiet period
/// (or on `flush`, which shutdown, reboot and update paths call).
pub struct SettingsStore {
    inner: Arc<Inner>,
}

struct Inner {
    dir: PathBuf,
    /// Current settings and their revision (bumped on every change).
    current: Mutex<(Arc<Settings>, u64)>,
    /// Serialises updates; `current` is held only to read or swap.
    write: Mutex<()>,
    /// Revision last written to disk; also serialises file writes.
    written: Mutex<u64>,
    dirty: Mutex<Dirty>,
    cv: Condvar,
    debounce: Duration,
}

#[derive(Default)]
struct Dirty {
    /// (first change, last change) since the last write.
    span: Option<(Instant, Instant)>,
    stop: bool,
}

impl Inner {
    fn snapshot(&self) -> (Arc<Settings>, u64) {
        lock(&self.current).clone()
    }

    fn flush(&self) -> io::Result<()> {
        let mut written = lock(&self.written);
        let (s, rev) = self.snapshot();
        if rev == *written {
            return Ok(());
        }
        to_disk_value(&s).and_then(|v| write_json_atomic(&self.dir, FILE, &v))?;
        *written = rev;
        Ok(())
    }

    /// `flush` that gives up instead of waiting for a lock.
    fn try_flush(&self) {
        let (Ok(mut written), Ok(cur)) = (self.written.try_lock(), self.current.try_lock()) else {
            return;
        };
        let (s, rev) = cur.clone();
        drop(cur);
        if rev != *written
            && to_disk_value(&s)
                .and_then(|v| write_json_atomic(&self.dir, FILE, &v))
                .is_ok()
        {
            *written = rev;
        }
    }

    fn mark_dirty(&self) {
        let now = Instant::now();
        let mut d = lock(&self.dirty);
        let first = d.span.map_or(now, |(f, _)| f);
        d.span = Some((first, now));
        self.cv.notify_all();
    }

    fn writer(&self) {
        let mut d = lock(&self.dirty);
        loop {
            if d.stop {
                return;
            }
            let Some((first, last)) = d.span else {
                d = self.cv.wait(d).unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            let due = (last + self.debounce).min(first + MAX_DELAY);
            let now = Instant::now();
            if now < due {
                d = self
                    .cv
                    .wait_timeout(d, due - now)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            }
            d.span = None;
            drop(d);
            if let Err(e) = self.flush() {
                eprintln!("settings: write failed: {e}");
                self.mark_dirty();
            }
            d = lock(&self.dirty);
        }
    }
}

impl Drop for SettingsStore {
    fn drop(&mut self) {
        lock(&self.inner.dirty).stop = true;
        self.inner.cv.notify_all();
        if let Err(e) = self.inner.flush() {
            eprintln!("settings: final write failed: {e}");
        }
    }
}

/// A `panel` without `brightness_cap` predates the cap: double its brightness (max 100)
/// so hardware output is unchanged at cap 50. A panel with no brightness at all gets
/// defaults (brightness 100, cap 50) on purpose (the safe direction).
pub(crate) fn migrate_value(v: &mut serde_json::Value) {
    // On-disk `living_window.strip_scene` stands for strip effect "scene" (see `to_disk_value`).
    // `strip_motion` wins: it is written beside `strip_scene`.
    let mut flag = |k: &str| {
        v.get_mut("living_window")
            .and_then(|l| l.as_object_mut())
            .and_then(|l| l.remove(k))
            .and_then(|b| b.as_bool())
            .unwrap_or(false)
    };
    let (motion, scene) = (flag("strip_motion"), flag("strip_scene"));
    if motion || scene {
        if let Some(st) = v.get_mut("strip").and_then(|p| p.as_object_mut()) {
            let e = if motion { "motion" } else { "scene" };
            st.insert("effect".into(), e.into());
        }
    }
    // The single-slope power model is replaced by `panel_curve`; stored settings
    // without a curve get the measured default one.
    if let Some(p) = v.get_mut("power").and_then(|p| p.as_object_mut()) {
        p.remove("full_white_a_per_panel");
        // The first default curve was whole-board current, not per panel: replace it
        // when untouched; a user-edited curve is kept.
        if let Some(c) = p.get("panel_curve") {
            if is_v018_default_curve(c) {
                if let Ok(n) = serde_json::to_value(crate::models::default_panel_curve()) {
                    p.insert("panel_curve".into(), n);
                }
            }
        }
    }
    if let Some(p) = v.get_mut("panel").and_then(|p| p.as_object_mut()) {
        if !p.contains_key("brightness_cap") {
            if let Some(b) = p.get("brightness").and_then(serde_json::Value::as_u64) {
                p.insert("brightness".into(), b.saturating_mul(2).min(100).into());
            }
        }
    }
}

fn is_v018_default_curve(c: &serde_json::Value) -> bool {
    const OLD: [(f64, f64); 6] = [
        (0.0, 0.75),
        (25.0, 1.5),
        (50.0, 2.3),
        (68.0, 2.8),
        (85.0, 3.3),
        (100.0, 3.75),
    ];
    let Some(a) = c.as_array().filter(|a| a.len() == OLD.len()) else {
        return false;
    };
    a.iter().zip(OLD).all(|(pt, (b, amps))| {
        let f = |k: &str| pt.get(k).and_then(serde_json::Value::as_f64);
        matches!((f("brightness_pct"), f("amps")), (Some(x), Some(y))
            if (x - b).abs() < 1e-4 && (y - amps).abs() < 1e-4)
    })
}

/// Settings as stored: strip effects "scene" and "motion" are written as the underlying "solid"
/// plus flags under `living_window`, so an older release (which lacks the variant) still
/// accepts the file on rollback. `motion` also sets `strip_scene` while Living Window is on, so
/// v0.1.78 shows it as `scene`.
pub(crate) fn to_disk_value(s: &Settings) -> io::Result<serde_json::Value> {
    let mut v = serde_json::to_value(s).map_err(io::Error::other)?;
    use crate::models::StripEffect::{Motion, Scene};
    let motion = s.strip.effect == Motion;
    if motion || s.strip.effect == Scene {
        if let Some(e) = v.pointer_mut("/strip/effect") {
            *e = "solid".into();
        }
        if let Some(o) = v.as_object_mut() {
            // A default `living_window` is not serialized: add it for the flags.
            let lw = o
                .entry("living_window")
                .or_insert_with(|| serde_json::json!({}));
            if let Some(l) = lw.as_object_mut() {
                if !motion || s.living_window.enabled {
                    l.insert("strip_scene".into(), true.into());
                }
                if motion {
                    l.insert("strip_motion".into(), true.into());
                }
            }
        }
    }
    Ok(v)
}

/// serde `deserialize_with` for `Settings` that applies the migration.
pub(crate) fn deserialize_migrated<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Settings, D::Error> {
    let mut v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
    migrate_value(&mut v);
    serde_json::from_value(v).map_err(serde::de::Error::custom)
}

fn parse_migrated(bytes: &[u8]) -> Result<Settings, serde_json::Error> {
    let mut v: serde_json::Value = serde_json::from_slice(bytes)?;
    migrate_value(&mut v);
    serde_json::from_value(v)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SettingsStore {
    /// Load `settings.json` from `dir`. A missing file yields defaults; an
    /// unreadable or invalid file is moved to `settings.json.bad` and defaults are used.
    pub fn open(dir: &Path) -> SettingsStore {
        let path = dir.join(FILE);
        let current = match fs::read(&path) {
            Ok(bytes) => match parse_migrated(&bytes) {
                Ok(mut s) if s.validate().is_ok() => {
                    s.normalize();
                    s
                }
                _ => {
                    eprintln!("settings: invalid {}, moving to .bad", path.display());
                    if let Err(e) = fs::rename(&path, dir.join("settings.json.bad")) {
                        eprintln!("settings: cannot move bad file: {e}");
                    }
                    Settings::default()
                }
            },
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("settings: cannot read {}: {e}", path.display());
                }
                Settings::default()
            }
        };
        Self::with_debounce(dir, current, DEBOUNCE)
    }

    fn with_debounce(dir: &Path, current: Settings, debounce: Duration) -> SettingsStore {
        let inner = Arc::new(Inner {
            dir: dir.to_path_buf(),
            current: Mutex::new((Arc::new(current), 0)),
            write: Mutex::new(()),
            written: Mutex::new(0),
            dirty: Mutex::new(Dirty::default()),
            cv: Condvar::new(),
            debounce,
        });
        let w = inner.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("settings-writer".into())
            .spawn(move || w.writer())
        {
            eprintln!("settings: cannot start writer: {e}");
        }
        SettingsStore { inner }
    }

    /// Whether the periodic panel re-send is enabled (no clone).
    pub fn panel_reinit(&self) -> bool {
        lock(&self.inner.current).0.power.panel_reinit
    }

    /// Shared snapshot and its revision; cheap enough for every frame.
    pub fn snapshot(&self) -> (Arc<Settings>, u64) {
        self.inner.snapshot()
    }

    /// Bumped by every change.
    pub fn revision(&self) -> u64 {
        lock(&self.inner.current).1
    }

    pub fn get_arc(&self) -> Arc<Settings> {
        self.inner.snapshot().0
    }

    pub fn get(&self) -> Settings {
        (*self.get_arc()).clone()
    }

    /// On panic (the release profile aborts) write pending changes first, best effort: never
    /// blocks, then chains to the previous hook. Replaces the store a former call registered.
    pub fn install_panic_flush(&self) {
        static CUR: Mutex<Option<std::sync::Weak<Inner>>> = Mutex::new(None);
        static ONCE: std::sync::Once = std::sync::Once::new();
        *lock(&CUR) = Some(Arc::downgrade(&self.inner));
        ONCE.call_once(|| {
            let prev = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                if let Ok(g) = CUR.try_lock() {
                    if let Some(i) = g.as_ref().and_then(std::sync::Weak::upgrade) {
                        i.try_flush();
                    }
                }
                prev(info);
            }));
        });
    }

    /// Write pending changes to disk now (shutdown, reboot, update).
    pub fn flush(&self) -> Result<(), SettingsError> {
        self.inner
            .flush()
            .map_err(|e| SettingsError::Io(e.to_string()))
    }

    /// Apply `f` to a copy, validate, then publish in memory. Disk follows after a quiet period.
    pub fn update(&self, f: impl FnOnce(&mut Settings)) -> Result<Settings, SettingsError> {
        let _w = lock(&self.inner.write);
        let mut next = self.get();
        f(&mut next);
        next.validate().map_err(SettingsError::Invalid)?;
        next.normalize();
        {
            let mut c = lock(&self.inner.current);
            *c = (Arc::new(next.clone()), c.1 + 1);
        }
        self.inner.mark_dirty();
        Ok(next)
    }
}

/// Write `value` as pretty JSON to `dir/file` via temp file, fsync and rename.
pub(crate) fn write_json_atomic<T: Serialize>(dir: &Path, file: &str, value: &T) -> io::Result<()> {
    write_json_atomic_mode(dir, file, value, 0o644)
}

/// Like `write_json_atomic`, creating the file with permission bits `mode` (before umask).
pub(crate) fn write_json_atomic_mode<T: Serialize>(
    dir: &Path,
    file: &str,
    value: &T,
    mode: u32,
) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = dir.join(format!("{file}.tmp"));
    let json = serde_json::to_vec_pretty(value).map_err(io::Error::other)?;
    // A stale temp file would keep its old mode.
    let _ = fs::remove_file(&tmp);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&tmp)?;
    f.write_all(&json)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, dir.join(file))?;
    File::open(dir)?.sync_all()
}

#[cfg(test)]
mod tests {
    use crate::models::*;
    use crate::settings::*;
    use std::fs;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn pt(t: f32, p: u8) -> CurvePoint {
        CurvePoint {
            temp_c: t,
            percent: p,
        }
    }

    #[test]
    fn defaults_valid() {
        assert!(Settings::default().validate().is_ok());
    }

    #[test]
    fn brightness_0_and_101_rejected() {
        let mut s = Settings::default();
        s.panel.brightness = 0;
        assert_eq!(s.validate().unwrap_err().field, "panel.brightness");
        s.panel.brightness = 101;
        assert!(s.validate().is_err());
        s.panel.brightness = 100;
        assert!(s.validate().is_ok());
        s.strip.brightness = 0;
        assert_eq!(s.validate().unwrap_err().field, "strip.brightness");
    }

    #[test]
    fn curve_unsorted_or_empty_rejected() {
        let mut s = Settings::default();
        s.fans[0].curve = vec![];
        assert!(s.validate().is_err());
        s.fans[0].curve = vec![pt(40.0, 30)];
        assert!(s.validate().is_err());
        s.fans[0].curve = vec![pt(50.0, 30), pt(40.0, 50)];
        assert!(s.validate().is_err());
        s.fans[0].curve = vec![pt(40.0, 30), pt(40.0, 50)];
        assert!(s.validate().is_err());
        s.fans[0].curve = (0..9).map(|i| pt(30.0 + i as f32, 50)).collect();
        assert!(s.validate().is_err());
        s.fans[0].curve = vec![pt(40.0, 30), pt(50.0, 101)];
        assert!(s.validate().is_err());
        s.fans[0].curve = vec![pt(40.0, 30), pt(50.0, 60)];
        assert!(s.validate().is_ok());
    }

    #[test]
    fn text_over_200_chars_rejected() {
        let mut s = Settings::default();
        let c = Rgb { r: 1, g: 2, b: 3 };
        s.panel.content = Content::Text {
            text: "a".repeat(200),
            color: c,
        };
        assert!(s.validate().is_ok());
        s.panel.content = Content::Text {
            text: "a".repeat(201),
            color: c,
        };
        assert_eq!(s.validate().unwrap_err().field, "panel.content.text");
    }

    #[test]
    fn white_balance_range_rejected() {
        let mut s = Settings::default();
        s.panel.white_balance = [1.0, 0.5, 1.2];
        assert!(s.validate().is_err());
    }

    #[test]
    fn manual_percent_validated_and_rounded_to_10() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        assert!(store
            .update(|s| s.fans[0].mode = FanMode::Manual { percent: 101 })
            .is_err());
        let s = store
            .update(|s| s.fans[0].mode = FanMode::Manual { percent: 47 })
            .unwrap();
        assert_eq!(s.fans[0].mode, FanMode::Manual { percent: 50 });
        let s = store
            .update(|s| s.fans[1].mode = FanMode::Manual { percent: 100 })
            .unwrap();
        assert_eq!(s.fans[1].mode, FanMode::Manual { percent: 100 });
    }

    #[test]
    fn nan_rejected() {
        let mut s = Settings::default();
        s.panel.white_balance = [1.0, f32::NAN, 1.0];
        assert!(s.validate().is_err());
        let mut s = Settings::default();
        s.fans[1].curve[1].temp_c = f32::NAN;
        assert!(s.validate().is_err());
        let mut s = Settings::default();
        s.power.j1_budget_a = f32::NAN;
        assert!(s.validate().is_err());
    }

    #[test]
    fn panicking_closure_leaves_store_usable() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        let r = catch_unwind(AssertUnwindSafe(|| {
            let _ = store.update(|_| panic!("boom"));
        }));
        assert!(r.is_err());
        assert_eq!(store.get(), Settings::default());
        assert_eq!(
            store
                .update(|s| s.panel.brightness = 7)
                .unwrap()
                .panel
                .brightness,
            7
        );
    }

    #[test]
    fn missing_cap_migrates() {
        for (old, new) in [(40, 80), (70, 100), (1, 2)] {
            let dir = tempfile::tempdir().unwrap();
            let mut v = serde_json::to_value(Settings::default()).unwrap();
            v["panel"].as_object_mut().unwrap().remove("brightness_cap");
            v["panel"]["brightness"] = old.into();
            fs::write(dir.path().join("settings.json"), v.to_string()).unwrap();
            let s = SettingsStore::open(dir.path()).get();
            assert_eq!(s.panel.brightness_cap, 50);
            assert_eq!(s.panel.brightness, new);
        }
        let dir = tempfile::tempdir().unwrap();
        let mut v = serde_json::to_value(Settings::default()).unwrap();
        v["panel"]["brightness_cap"] = 70.into();
        v["panel"]["brightness"] = 40.into();
        fs::write(dir.path().join("settings.json"), v.to_string()).unwrap();
        let s = SettingsStore::open(dir.path()).get();
        assert_eq!((s.panel.brightness_cap, s.panel.brightness), (70, 40));
    }

    #[test]
    fn old_default_curve_replaced_but_edited_kept() {
        let old = [
            (0.0, 0.75),
            (25.0, 1.5),
            (50.0, 2.3),
            (68.0, 2.8),
            (85.0, 3.3),
            (100.0, 3.75),
        ];
        let mk = |pts: &[(f64, f64)]| {
            let dir = tempfile::tempdir().unwrap();
            let mut v = serde_json::to_value(Settings::default()).unwrap();
            v["power"]["panel_curve"] = pts
                .iter()
                .map(|(b, a)| serde_json::json!({"brightness_pct": b, "amps": a}))
                .collect();
            fs::write(dir.path().join("settings.json"), v.to_string()).unwrap();
            SettingsStore::open(dir.path()).get().power.panel_curve
        };
        assert_eq!(mk(&old), crate::models::default_panel_curve());
        let mut edited = old;
        edited[5].1 = 3.5;
        let got = mk(&edited);
        assert_eq!(got.len(), 6);
        assert_eq!(got[5].amps, 3.5);
        assert_eq!(got[0].amps, 0.75);
    }

    #[test]
    fn old_power_slope_migrates_to_curve() {
        let dir = tempfile::tempdir().unwrap();
        let mut v = serde_json::to_value(Settings::default()).unwrap();
        let p = v["power"].as_object_mut().unwrap();
        p.remove("panel_curve");
        p.remove("limiter_enabled");
        p.remove("panel_reinit");
        p.insert("full_white_a_per_panel".into(), 4.0.into());
        p.insert("j1_budget_a".into(), 6.5.into());
        fs::write(dir.path().join("settings.json"), v.to_string()).unwrap();
        let s = SettingsStore::open(dir.path()).get();
        assert_eq!(s.power.panel_curve, crate::models::default_panel_curve());
        assert!(s.power.limiter_enabled);
        assert!(s.power.panel_reinit);
        assert_eq!(s.power.j1_budget_a, 6.5);
        assert!(!dir.path().join("settings.json.bad").exists());
        let out = serde_json::to_value(&s).unwrap();
        assert!(out["power"].get("full_white_a_per_panel").is_none());
    }

    #[test]
    fn missing_field_loads_default() {
        let dir = tempfile::tempdir().unwrap();
        let mut v = serde_json::to_value(Settings::default()).unwrap();
        v["panel"].as_object_mut().unwrap().remove("white_balance");
        v["panel"]["brightness"] = 30.into();
        fs::write(dir.path().join("settings.json"), v.to_string()).unwrap();
        let s = SettingsStore::open(dir.path()).get();
        assert_eq!(s.panel.white_balance, [1.0, 1.0, 1.0]);
        assert_eq!(s.panel.brightness, 30);
        assert!(!dir.path().join("settings.json.bad").exists());
    }

    #[test]
    fn invalid_error_variant() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        let e = store.update(|s| s.panel.brightness = 0).unwrap_err();
        assert!(matches!(e, SettingsError::Invalid(ref f) if f.field == "panel.brightness"));
    }

    #[test]
    fn strip_scene_is_stored_as_solid() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        let s = store
            .update(|s| {
                s.living_window.enabled = true;
                s.strip.effect = StripEffect::Scene;
            })
            .unwrap();
        store.flush().unwrap();
        let raw: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.path().join("settings.json")).unwrap()).unwrap();
        assert_eq!(raw["strip"]["effect"], "solid");
        assert_eq!(raw["living_window"]["strip_scene"], true);
        assert!(!raw.to_string().contains("\"scene\""));
        assert_eq!(SettingsStore::open(dir.path()).get(), s);
        store
            .update(|s| s.strip.effect = StripEffect::Rainbow)
            .unwrap();
        store.flush().unwrap();
        let raw = fs::read_to_string(dir.path().join("settings.json")).unwrap();
        assert!(!raw.contains("strip_scene"));
    }

    #[test]
    fn strip_motion_is_stored_as_solid_and_rolls_back_to_scene() {
        for lw_on in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let store = SettingsStore::open(dir.path());
            let s = store
                .update(|s| {
                    s.living_window.enabled = lw_on;
                    s.strip.effect = StripEffect::Motion;
                    s.strip.motion_intensity = 40;
                })
                .unwrap();
            store.flush().unwrap();
            let mut raw: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.path().join("settings.json")).unwrap())
                    .unwrap();
            assert_eq!(raw["strip"]["effect"], "solid");
            assert_eq!(raw["living_window"]["strip_motion"], true);
            // What v0.1.78 reads: it knows `strip_scene` only, and only with Living Window on.
            assert_eq!(raw["living_window"]["strip_scene"] == true, lw_on, "{raw}");
            assert_eq!(SettingsStore::open(dir.path()).get(), s);
            raw["living_window"]
                .as_object_mut()
                .unwrap()
                .remove("strip_motion");
            migrate_value(&mut raw);
            assert_eq!(
                raw["strip"]["effect"],
                if lw_on { "scene" } else { "solid" }
            );
        }
    }

    #[test]
    fn roundtrip_persists() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        let s = store
            .update(|s| {
                s.panel.brightness = 42;
                s.strip.effect = StripEffect::Rainbow;
            })
            .unwrap();
        assert_eq!(store.get(), s);
        store.flush().unwrap();
        let again = SettingsStore::open(dir.path());
        assert_eq!(again.get(), s);
        assert!(!dir.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn corrupt_file_falls_back() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), "{").unwrap();
        let store = SettingsStore::open(dir.path());
        assert_eq!(store.get(), Settings::default());
        assert!(dir.path().join("settings.json.bad").exists());
    }

    #[test]
    fn failed_validation_leaves_file_unchanged() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        store.update(|s| s.panel.brightness = 50).unwrap();
        store.flush().unwrap();
        let before = fs::read(dir.path().join("settings.json")).unwrap();
        assert!(store.update(|s| s.panel.brightness = 0).is_err());
        assert_eq!(fs::read(dir.path().join("settings.json")).unwrap(), before);
        assert_eq!(store.get().panel.brightness, 50);
    }

    #[test]
    fn writes_after_quiet_period_and_coalesces() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::with_debounce(
            dir.path(),
            Settings::default(),
            Duration::from_millis(150),
        );
        let r0 = store.revision();
        for b in [10, 20, 30] {
            store.update(|s| s.panel.brightness = b).unwrap();
        }
        assert_eq!(store.revision(), r0 + 3);
        assert_eq!(store.get().panel.brightness, 30);
        assert!(!dir.path().join("settings.json").exists());
        std::thread::sleep(Duration::from_millis(600));
        let again = SettingsStore::open(dir.path());
        assert_eq!(again.get().panel.brightness, 30);
    }

    #[test]
    fn drop_flushes_pending() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        store.update(|s| s.panel.brightness = 33).unwrap();
        drop(store);
        assert_eq!(SettingsStore::open(dir.path()).get().panel.brightness, 33);
    }

    #[test]
    fn try_flush_writes_without_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        store.update(|s| s.panel.brightness = 44).unwrap();
        store.inner.try_flush();
        assert_eq!(SettingsStore::open(dir.path()).get().panel.brightness, 44);
        // A held lock means give up, not wait.
        let _g = lock(&store.inner.written);
        store.inner.try_flush();
    }
}
