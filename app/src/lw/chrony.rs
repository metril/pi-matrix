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
        ptp: Default::default(),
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

type Backend = (
    std::sync::Arc<dyn crate::system::SystemOps>,
    crate::system::OsPaths,
);
static BACKEND: std::sync::OnceLock<Backend> = std::sync::OnceLock::new();

/// Route the root-owned parts (sources file, reload) through `ops` (the helper). Without
/// this (tools, tests) they run in this process.
pub fn use_ops(ops: std::sync::Arc<dyn crate::system::SystemOps>, paths: crate::system::OsPaths) {
    let _ = BACKEND.set((ops, paths));
}

fn via_helper(content: Option<String>) -> bool {
    let Some((ops, p)) = BACKEND.get() else {
        return false;
    };
    if let Err(e) = ops.privileged(&crate::helper::Req::ChronySources { content }, p) {
        eprintln!("chrony sources: {e}");
    }
    true
}

/// Background: refresh the sources file and reload chrony when it changed.
pub fn apply(t: &LwTime) {
    let content = render(t);
    let _ = std::thread::Builder::new()
        .name("lw-chrony".into())
        .spawn(move || {
            if via_helper(Some(content.clone())) {
                return;
            }
            match write_if_changed(Path::new(DIR), &content) {
                Ok(true) => {
                    super::time::run_timeout("chronyc", &["reload", "sources"]);
                }
                Ok(false) => {}
                Err(e) => eprintln!("chrony sources: {e}"),
            }
        });
}

/// Removes `dir/dhcp-*.sources`; returns whether any were deleted.
pub fn remove_dhcp_sources(dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    let mut any = false;
    for e in rd.flatten() {
        let n = e.file_name();
        let n = n.to_string_lossy();
        if n.starts_with("dhcp-")
            && n.ends_with(".sources")
            && std::fs::remove_file(e.path()).is_ok()
        {
            any = true;
        }
    }
    any
}

/// `dhcp_backups` switched off: drop DHCP-provided sources now (background). Switching it
/// on needs nothing here; the OS dispatcher reads the setting at the next DHCP lease event.
pub fn dhcp_backups_off() {
    let _ = std::thread::Builder::new()
        .name("lw-chrony-dhcp".into())
        .spawn(|| {
            if via_helper(None) {
                return;
            }
            if remove_dhcp_sources(Path::new(DIR)) {
                super::time::run_timeout("chronyc", &["reload", "sources"]);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_dhcp_sources() {
        let d = tempfile::tempdir().unwrap();
        for f in [
            "dhcp-eth0.sources",
            "dhcp-wlan0.sources",
            "pi-matrix.sources",
        ] {
            std::fs::write(d.path().join(f), "x").unwrap();
        }
        assert!(remove_dhcp_sources(d.path()));
        assert!(!d.path().join("dhcp-eth0.sources").exists());
        assert!(d.path().join("pi-matrix.sources").exists());
        assert!(!remove_dhcp_sources(d.path()));
    }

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
            ptp: Default::default(),
        };
        assert_eq!(render(&empty), c);
        assert!(write_if_changed(d.path(), &c).unwrap());
        assert!(!write_if_changed(d.path(), &c).unwrap());
        assert!(write_if_changed(d.path(), "x").unwrap());
        assert!(!write_if_changed(&d.path().join("none"), &c).unwrap());
    }
}
