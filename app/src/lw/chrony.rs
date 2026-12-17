//! Writes the app-owned chrony sources file and asks chrony to reload it.

use crate::models::LwTime;
use std::path::Path;

pub const DIR: &str = "/run/chrony.d";
const FILE: &str = "pi-matrix.sources";

/// `server h iburst prefer` per primary, `server h iburst` per backup.
/// Empty lists (or only invalid hosts) fall back to the seed so the unit is never left
/// without sources.
pub fn render(t: &LwTime) -> String {
    let ok = |v: &[String]| -> Vec<String> {
        v.iter()
            .filter(|h| crate::models::valid_host(h))
            .cloned()
            .collect()
    };
    let mut t = LwTime {
        primary: ok(&t.primary),
        backup: ok(&t.backup),
        dhcp_backups: t.dhcp_backups,
    };
    if t.primary.is_empty() && t.backup.is_empty() {
        t = LwTime::default();
    }
    let t = &t;
    let mut s = String::from("# managed by pi-matrix\n");
    for h in &t.primary {
        s.push_str(&format!("server {h} iburst prefer\n"));
    }
    for h in &t.backup {
        s.push_str(&format!("server {h} iburst\n"));
    }
    s
}

/// Writes `dir/pi-matrix.sources` (tmp + rename) unless it already holds `content`.
/// `Ok(false)` when `dir` is missing (old OS) or nothing changed.
pub fn write_if_changed(dir: &Path, content: &str) -> std::io::Result<bool> {
    if !dir.is_dir() {
        return Ok(false);
    }
    let path = dir.join(FILE);
    if std::fs::read_to_string(&path).is_ok_and(|c| c == content) {
        return Ok(false);
    }
    let tmp = dir.join(format!(".{FILE}.tmp"));
    std::fs::write(&tmp, content)?;
    std::fs::rename(&tmp, &path)?;
    Ok(true)
}

/// Background: refresh the sources file and reload chrony when it changed.
pub fn apply(t: &LwTime) {
    let content = render(t);
    let _ = std::thread::Builder::new()
        .name("lw-chrony".into())
        .spawn(move || match write_if_changed(Path::new(DIR), &content) {
            Ok(true) => {
                super::time::run_timeout("chronyc", &["reload", "sources"]);
            }
            Ok(false) => {}
            Err(e) => eprintln!("chrony sources: {e}"),
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_writes_once() {
        let t = LwTime::default();
        let c = render(&t);
        assert!(c.contains("server time1.google.com iburst prefer\n"));
        assert!(c.contains("server time3.google.com iburst\n"));
        let d = tempfile::tempdir().unwrap();
        let empty = LwTime {
            primary: vec![],
            backup: vec!["bad host".into()],
            dhcp_backups: true,
        };
        assert_eq!(render(&empty), c);
        assert!(write_if_changed(d.path(), &c).unwrap());
        assert!(!write_if_changed(d.path(), &c).unwrap());
        assert!(write_if_changed(d.path(), "x").unwrap());
        assert!(!write_if_changed(&d.path().join("none"), &c).unwrap());
    }
}
