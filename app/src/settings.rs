//! Persistent settings store.

use crate::models::{FieldError, Settings, Validate};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const FILE: &str = "settings.json";

pub struct SettingsStore {
    dir: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsStore {
    /// Load `settings.json` from `dir`. A missing file yields defaults; an
    /// unreadable or invalid file is moved to `settings.json.bad` and defaults are used.
    pub fn open(dir: &Path) -> SettingsStore {
        let path = dir.join(FILE);
        let current = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Settings>(&bytes) {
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
        SettingsStore {
            dir: dir.to_path_buf(),
            current: Mutex::new(current),
        }
    }

    pub fn get(&self) -> Settings {
        self.current.lock().unwrap().clone()
    }

    /// Apply `f` to a copy, validate, persist atomically, then publish.
    pub fn update(&self, f: impl FnOnce(&mut Settings)) -> Result<Settings, FieldError> {
        let mut guard = self.current.lock().unwrap();
        let mut next = guard.clone();
        f(&mut next);
        next.validate()?;
        next.normalize();
        write_atomic(&self.dir, &next).map_err(|e| {
            eprintln!("settings: write failed: {e}");
            FieldError::new("", &format!("cannot persist settings: {e}"))
        })?;
        *guard = next.clone();
        Ok(next)
    }
}

fn write_atomic(dir: &Path, s: &Settings) -> io::Result<()> {
    let tmp = dir.join("settings.json.tmp");
    let json = serde_json::to_vec_pretty(s).map_err(io::Error::other)?;
    let mut f = File::create(&tmp)?;
    f.write_all(&json)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, dir.join(FILE))?;
    File::open(dir)?.sync_all()
}

#[cfg(test)]
mod tests {
    use crate::models::*;
    use crate::settings::*;
    use std::fs;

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
        let before = fs::read(dir.path().join("settings.json")).unwrap();
        assert!(store.update(|s| s.panel.brightness = 0).is_err());
        assert_eq!(fs::read(dir.path().join("settings.json")).unwrap(), before);
        assert_eq!(store.get().panel.brightness, 50);
    }
}
