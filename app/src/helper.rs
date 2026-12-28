//! Root helper protocol: a fixed set of verbs, each argument validated, sent over a Unix socket.
//!
//! The app (user `pi-matrix`) never runs privileged commands itself. `HelperOps` maps the
//! argv shapes the app uses onto `Req` verbs; `pi-matrix-helper` (root) re-validates every
//! verb and runs only fixed commands with fixed binaries. There is no arbitrary argv.

use crate::system::{valid_hostname, NetPriority, OsPaths, Primary, SystemOps};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_SOCK: &str = "/run/pi-matrix/helper.sock";
/// Prefix of every error caused by a missing or unreachable helper (the API answers 503).
/// `X.Y.Z`, digits only.
fn is_xyz(v: &str) -> bool {
    let p: Vec<&str> = v.split('.').collect();
    p.len() == 3
        && p.iter()
            .all(|x| !x.is_empty() && x.len() < 10 && x.bytes().all(|c| c.is_ascii_digit()))
}

/// `<prefix>{os-vX.Y.Z|vX.Y.Z}/{pi-matrix-rpi4.raucb|pi-matrix-rpi4-os-X.Y.Z.raucb}` of this repository.
fn valid_os_url(url: &str) -> bool {
    let Some((tag, asset)) = url
        .strip_prefix(OS_URL_PREFIX)
        .and_then(|r| r.split_once('/'))
    else {
        return false;
    };
    let tag_ok = is_xyz(
        tag.strip_prefix("os-v")
            .or_else(|| tag.strip_prefix('v'))
            .unwrap_or(""),
    );
    let asset_ok = asset == OS_ASSETS[0]
        || asset
            .strip_prefix(OS_ASSETS[1])
            .and_then(|a| a.strip_suffix(".raucb"))
            .is_some_and(is_xyz);
    tag_ok && asset_ok
}

pub const UNAVAILABLE: &str = "helper unavailable";
const MAX_DEADLINE: Duration = Duration::from_secs(1800);
const MAX_LINE: u64 = 64 * 1024;
const OS_URL_PREFIX: &str = "https://github.com/metril/pi-matrix/releases/download/";
const OS_ASSETS: [&str; 2] = ["pi-matrix-rpi4.raucb", "pi-matrix-rpi4-os-"];
const CONN_NAMES: [&str; 4] = ["wifi", "wifi-new", "wifi-new2", "setup-ap"];
const SYSTEMCTL: [&[&str]; 9] = [
    &["reboot"],
    &["poweroff"],
    &["restart", "pi-matrix-ptp.service"],
    &["stop", "pi-matrix-ptp.service"],
    &["restart", "chrony"],
    &["restart", "chrony.service"],
    &["restart", "pi-matrix-ssh.service"],
    &[
        "--no-block",
        "restart",
        "pi-matrix-fans.service",
        "pi-matrix.service",
    ],
    &["--no-block", "restart", "pi-matrix.service"],
];

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "verb", rename_all = "snake_case", deny_unknown_fields)]
pub enum Req {
    Systemctl {
        args: Vec<String>,
    },
    Iw {
        country: String,
    },
    Hostname {
        name: String,
    },
    Nmcli {
        args: Vec<String>,
    },
    OsUpdate {
        url: String,
    },
    RaucStatus,
    ChronyReload,
    Pmc {
        domain: u8,
    },
    /// `country` or `hostname` in the OS state dir.
    State {
        file: String,
        content: String,
    },
    Timezone {
        name: String,
    },
    SshKeys {
        keys: Option<String>,
    },
    /// The installed authorized keys (public keys only); empty when there are none. Since OS 0.7.5.
    SshKeysRead,
    /// `Some`: write the app-owned chrony sources file and reload; `None`: drop DHCP sources.
    ChronySources {
        content: Option<String>,
    },
    /// Primary connection and internet check (NetworkManager drop-in). Since OS 0.7.6.
    NetworkPriority {
        primary: Primary,
        internet_check: bool,
    },
    /// `ptp4l.conf`, `ptp.env` or `chrony.env` in the run dir.
    RunFile {
        name: String,
        content: String,
    },
    /// Verify (as root) the bundle and signature in the staging dir and install it under the
    /// app dir as `version`.
    AppInstall {
        version: String,
    },
    /// The running app version proved itself: clear its `pending` marker.
    AppConfirm {
        version: String,
    },
}

#[derive(Serialize, Deserialize)]
struct Envelope {
    deadline_ms: u64,
    req: Req,
}

#[derive(Serialize, Deserialize)]
struct Reply {
    ok: bool,
    out: String,
}

fn ssid_ok(s: &str) -> bool {
    (1..=32).contains(&s.len()) && !s.contains('\0')
}

fn psk_ok(s: &str) -> bool {
    (8..=63).contains(&s.len()) && s.bytes().all(|c| (0x20..=0x7e).contains(&c))
}

fn dev_ok(s: &str) -> bool {
    (1..=15).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
}

fn conn_ok(s: &str) -> bool {
    CONN_NAMES.contains(&s)
}

fn nmcli_ok(a: &[String]) -> bool {
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["-g", "GENERAL.STATE", "connection", "show", n] | ["connection", "delete", n] => {
            conn_ok(n)
        }
        ["--wait", "30", "connection", "down" | "up", n] => conn_ok(n),
        ["connection", "modify", n, "connection.id", "wifi"] => conn_ok(n),
        ["-t", "-f", "DEVICE,TYPE,STATE", "device", "status"]
        | ["-t", "-f", "ACTIVE,SSID,SIGNAL", "device", "wifi", "list", "--rescan", "no"] => true,
        ["-g", "IP4.ADDRESS", "device", "show", d] => dev_ok(d),
        ["-g", "802-11-wireless.ssid", "connection", "show", n] => conn_ok(n),
        ["--wait", "30", "connection", "add", "type", "wifi", "con-name", n, "ifname", "wlan0", "ssid", s, "wifi-sec.key-mgmt", "wpa-psk", "wifi-sec.psk", p, "connection.autoconnect-priority", "10"] => {
            conn_ok(n) && ssid_ok(s) && psk_ok(p)
        }
        _ => false,
    }
}

fn chrony_ok(c: &str) -> bool {
    c.len() <= 4096 && c.lines().all(|l| {
        let w: Vec<&str> = l.split(' ').collect();
        l.starts_with('#')
            || matches!(w.as_slice(), ["server", h, "iburst"] | ["server", h, "iburst", "prefer"]
                    if crate::models::valid_host(h))
    })
}

/// The exact files the app writes: `chrony.env`, `ptp.env` and `ptp4l.conf`.
fn run_file_ok(name: &str, c: &str) -> bool {
    if c.len() > 1024 || !c.ends_with('\n') {
        return false;
    }
    let lines: Vec<&str> = c[..c.len() - 1].split('\n').collect();
    match name {
        "chrony.env" => matches!(c, "PIM_CHRONY_ARGS=-x\n" | "PIM_CHRONY_ARGS=\n"),
        "ptp.env" => match lines.as_slice() {
            [i, t] => {
                i.strip_prefix("PIM_PTP_IFACE=")
                    .is_some_and(|v| v == "auto" || dev_ok(v))
                    && matches!(
                        *t,
                        "PIM_PTP_TRANSPORT=-2" | "PIM_PTP_TRANSPORT=-4" | "PIM_PTP_TRANSPORT=-6"
                    )
            }
            _ => false,
        },
        "ptp4l.conf" => {
            lines.len() == 10
                && lines[0] == "# managed by pi-matrix"
                && lines[1] == "[global]"
                && lines[2..].iter().zip(PTP_CONF_KEYS).all(|(l, (k, ok))| {
                    l.strip_prefix(k)
                        .and_then(|r| r.strip_prefix(' '))
                        .is_some_and(ok)
                })
        }
        _ => false,
    }
}

type Check = fn(&str) -> bool;

/// Keys of `ptp4l.conf` in the order the app writes them, with a check for each value.
const PTP_CONF_KEYS: [(&str, Check); 8] = [
    ("domainNumber", |v| {
        v.parse::<u8>().is_ok_and(|n| n <= 127) && !v.starts_with('+')
    }),
    ("free_running", |v| matches!(v, "0" | "1")),
    ("step_threshold", |v| v == "1.0"),
    ("first_step_threshold", |v| v == "0.001"),
    ("summary_interval", |v| v == "6"),
    ("uds_address", |v| v == "/run/pi-matrix/ptp4l.sock"),
    ("tx_timestamp_timeout", |v| v == "10"),
    ("logging_level", |v| v == "6"),
];

impl Req {
    /// Strict check of every field; the helper runs this on every request.
    pub fn validate(&self, p: &OsPaths) -> Result<(), String> {
        let ok = match self {
            Req::Systemctl { args } => SYSTEMCTL
                .iter()
                .any(|s| s.len() == args.len() && s.iter().zip(args).all(|(a, b)| a == b)),
            Req::Iw { country } => {
                country.len() == 2 && country.bytes().all(|b| b.is_ascii_uppercase())
            }
            Req::Hostname { name } => valid_hostname(name),
            Req::Nmcli { args } => nmcli_ok(args),
            Req::OsUpdate { url } => valid_os_url(url),
            Req::RaucStatus | Req::ChronyReload | Req::SshKeysRead => true,
            Req::NetworkPriority { .. } => true,
            Req::Pmc { .. } => true,
            Req::State { file, content } => match file.as_str() {
                "country" => {
                    content.len() == 3
                        && content.ends_with('\n')
                        && content[..2].bytes().all(|b| b.is_ascii_uppercase())
                }
                "hostname" => content.strip_suffix('\n').is_some_and(valid_hostname),
                _ => false,
            },
            Req::Timezone { name } => {
                crate::system::valid_tz_name(name) && p.zoneinfo.join(name).is_file()
            }
            Req::SshKeys { keys } => keys
                .as_deref()
                .is_none_or(|k| crate::system::validate_ssh_keys(k).is_ok_and(|n| n == k)),
            Req::ChronySources { content } => content.as_deref().is_none_or(chrony_ok),
            Req::AppInstall { version } | Req::AppConfirm { version } => {
                crate::appbundle::safe_version(version)
            }
            Req::RunFile { name, content } => run_file_ok(name, content),
        };
        if ok {
            Ok(())
        } else {
            Err("request refused".into())
        }
    }

    /// Map an argv the app uses onto a verb; anything else is refused.
    pub fn from_argv(argv: &[&str]) -> Result<Req, String> {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let r = match argv {
            ["systemctl", rest @ ..] => Req::Systemctl { args: s(rest) },
            ["iw", "reg", "set", c] => Req::Iw {
                country: c.to_string(),
            },
            ["hostnamectl", "set-hostname", "--transient", h] => Req::Hostname {
                name: h.to_string(),
            },
            ["nmcli", rest @ ..] => Req::Nmcli { args: s(rest) },
            ["pi-matrix-update", url] => Req::OsUpdate {
                url: url.to_string(),
            },
            ["rauc", "status", "--output-format=json"] => Req::RaucStatus,
            ["chronyc", "reload", "sources"] => Req::ChronyReload,
            [pmc, "-u", "-b", "0", "-d", d, "-s", _, "GET PORT_DATA_SET", "GET TIME_STATUS_NP"]
                if pmc.ends_with("pmc") =>
            {
                Req::Pmc {
                    domain: d.parse().map_err(|_| "bad domain")?,
                }
            }
            _ => return Err(format!("{}: not permitted", argv.first().unwrap_or(&""))),
        };
        Ok(r)
    }

    /// The fixed command line of an exec verb (`None` for file verbs).
    fn command(&self) -> Option<Vec<String>> {
        let v = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        Some(match self {
            Req::Systemctl { args } => [v(&["systemctl"]), args.clone()].concat(),
            Req::Iw { country } => v(&["iw", "reg", "set", country]),
            Req::Hostname { name } => v(&["hostnamectl", "set-hostname", "--transient", name]),
            Req::Nmcli { args } => [v(&["nmcli"]), args.clone()].concat(),
            Req::OsUpdate { url } => v(&["pi-matrix-update", url]),
            Req::RaucStatus => v(&["rauc", "status", "--output-format=json"]),
            Req::ChronyReload => v(&["chronyc", "reload", "sources"]),
            Req::Pmc { domain } => v(&[
                "pmc",
                "-u",
                "-b",
                "0",
                "-d",
                &domain.to_string(),
                "-s",
                "/run/pi-matrix/ptp4l.sock",
                "GET PORT_DATA_SET",
                "GET TIME_STATUS_NP",
            ]),
            _ => return None,
        })
    }
}

fn io_err(what: &str, e: std::io::Error) -> String {
    format!("{what}: {e}")
}

/// Write `file` atomically into `dir` (mode `mode`).
fn put(dir: &Path, file: &str, data: &[u8], mode: u32) -> Result<(), String> {
    crate::system::write_atomic(dir, file, data, mode).map_err(|e| io_err(file, e))
}

/// Validate and run `r` as the current user (root, inside the helper; tests elsewhere).
pub fn run_local(r: &Req, p: &OsPaths, deadline: Duration) -> Result<String, String> {
    r.validate(p)?;
    let deadline = deadline.min(MAX_DEADLINE);
    if let Some(argv) = r.command() {
        let a: Vec<&str> = argv.iter().map(String::as_str).collect();
        return crate::system::CommandOps.output_deadline(&a, deadline);
    }
    match r {
        Req::State { file, content } => {
            std::fs::create_dir_all(&p.state).map_err(|e| io_err("state dir", e))?;
            put(&p.state, file, content.as_bytes(), 0o644)?;
        }
        Req::Timezone { name } => crate::system::set_localtime(p, name)?,
        Req::SshKeys { keys } => crate::system::write_ssh_keys(keys.as_deref(), p)?,
        Req::SshKeysRead => return crate::system::read_ssh_keys(p),
        Req::ChronySources { content } => {
            let dir = Path::new(crate::lw::chrony::DIR);
            let changed = match content {
                Some(c) => {
                    crate::lw::chrony::write_if_changed(dir, c).map_err(|e| io_err("chrony", e))?
                }
                None => crate::lw::chrony::remove_dhcp_sources(dir),
            };
            if changed {
                let _ = crate::system::CommandOps
                    .output_deadline(&["chronyc", "reload", "sources"], Duration::from_secs(10));
            }
        }
        Req::NetworkPriority {
            primary,
            internet_check,
        } => {
            let n = NetPriority {
                primary: *primary,
                internet_check: *internet_check,
            };
            crate::system::apply_priority(&n, p, &|a| {
                crate::system::CommandOps.output_deadline(a, Duration::from_secs(20))
            })?;
        }
        Req::RunFile { name, content } => {
            std::fs::create_dir_all(&p.run_pim).map_err(|e| io_err("run dir", e))?;
            put(&p.run_pim, name, content.as_bytes(), 0o644)?;
        }
        Req::AppInstall { version } => install_staged(p, version)?,
        Req::AppConfirm { version } => crate::appbundle::confirm(&p.app, version),
        _ => {}
    }
    Ok(String::new())
}

/// Read a staged file without following a symlink; at most `MAX` bytes. The staging dir
/// itself must not be a symlink either, and the file must be a regular file (checked on the
/// open descriptor, so a FIFO or device cannot block or surprise us).
fn read_staged(dir: &Path, name: &str) -> Result<Vec<u8>, String> {
    use std::os::unix::fs::OpenOptionsExt;
    const MAX: u64 = 130 << 20;
    let d = std::fs::symlink_metadata(dir).map_err(|e| io_err("staging", e))?;
    if !d.file_type().is_dir() {
        return Err("staging is not a directory".into());
    }
    let path = dir.join(name);
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
        .map_err(|e| io_err(&path.display().to_string(), e))?;
    let m = f.metadata().map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > MAX {
        return Err("staged file is not a regular file of sane size".into());
    }
    let mut b = Vec::with_capacity(m.len() as usize);
    f.take(MAX).read_to_end(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// The root side of an app update: the bytes are read once, verified against the OS-image
/// public key and only then unpacked; nothing the app process checked is trusted.
fn install_staged(p: &OsPaths, version: &str) -> Result<(), String> {
    let key = std::fs::read_to_string(&p.app_pub)
        .map_err(|e| format!("{}: {e}", p.app_pub.display()))
        .and_then(|s| crate::appbundle::parse_pubkey(&s))?;
    let bundle = read_staged(&p.staging, "bundle")?;
    let sig = read_staged(&p.staging, "sig")?;
    let os = std::fs::read_to_string(&p.os_release)
        .ok()
        .and_then(|s| crate::update::parse_os_version(&s));
    crate::appbundle::install(
        &p.app,
        &bundle,
        &sig,
        &key,
        os.as_deref(),
        crate::appbundle::system_glibc().as_deref(),
        Some(version),
    )?;
    let _ = std::fs::remove_file(p.staging.join("bundle"));
    let _ = std::fs::remove_file(p.staging.join("sig"));
    Ok(())
}

fn handle(conn: UnixStream, p: &OsPaths) {
    let _ = conn.set_read_timeout(Some(Duration::from_secs(10)));
    let mut line = String::new();
    let mut rd = BufReader::new((&conn).take(MAX_LINE));
    let reply = match rd.read_line(&mut line) {
        Ok(n) if n > 0 => match serde_json::from_str::<Envelope>(&line) {
            Ok(e) => match run_local(&e.req, p, Duration::from_millis(e.deadline_ms)) {
                Ok(out) => Reply { ok: true, out },
                Err(out) => Reply { ok: false, out },
            },
            Err(_) => Reply {
                ok: false,
                out: "bad request".into(),
            },
        },
        _ => return,
    };
    let _ = (&conn)
        .write_all(format!("{}\n", serde_json::to_string(&reply).unwrap_or_default()).as_bytes());
}

/// Accept loop for the helper binary: one thread per connection, at most 8 at once.
pub fn serve(l: std::os::unix::net::UnixListener, p: OsPaths) {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::Arc;
    let live = Arc::new(AtomicUsize::new(0));
    for c in l.incoming().flatten() {
        if live.fetch_add(1, SeqCst) >= 8 {
            live.fetch_sub(1, SeqCst);
            continue;
        }
        let (p, live) = (p.clone(), live.clone());
        std::thread::spawn(move || {
            handle(c, &p);
            live.fetch_sub(1, SeqCst);
        });
    }
}

/// Client: privileged operations go to the helper; everything else is refused.
pub struct HelperOps {
    sock: PathBuf,
}

impl HelperOps {
    pub fn new(sock: PathBuf) -> Self {
        Self { sock }
    }

    pub fn from_env() -> Self {
        Self::new(
            std::env::var_os("PI_MATRIX_HELPER").map_or_else(|| DEFAULT_SOCK.into(), Into::into),
        )
    }

    pub fn call(&self, req: Req, deadline: Duration) -> Result<String, String> {
        let deadline = deadline.min(MAX_DEADLINE);
        let down = |e: std::io::Error| format!("{UNAVAILABLE}: {e}");
        let mut c = UnixStream::connect(&self.sock).map_err(down)?;
        let to = Some(deadline + Duration::from_secs(5));
        let _ = c.set_read_timeout(to);
        let _ = c.set_write_timeout(to);
        let e = Envelope {
            deadline_ms: deadline.as_millis() as u64,
            req,
        };
        let mut msg = serde_json::to_string(&e).map_err(|e| e.to_string())?;
        msg.push('\n');
        c.write_all(msg.as_bytes()).map_err(down)?;
        let mut line = String::new();
        BufReader::new(c.take(MAX_LINE * 16))
            .read_line(&mut line)
            .map_err(down)?;
        let r: Reply =
            serde_json::from_str(&line).map_err(|_| format!("{UNAVAILABLE}: bad reply"))?;
        if r.ok {
            Ok(r.out)
        } else {
            Err(r.out)
        }
    }

    fn argv(&self, argv: &[&str], d: Duration) -> Result<String, String> {
        if argv.first() == Some(&"curl") {
            // Unprivileged: runs as the app user.
            return crate::system::CommandOps.output_deadline(argv, d);
        }
        self.call(Req::from_argv(argv)?, d)
    }
}

impl SystemOps for HelperOps {
    fn run(&self, argv: &[&str]) -> Result<(), String> {
        self.argv(argv, Duration::from_secs(60)).map(|_| ())
    }
    fn run_deadline(&self, argv: &[&str], d: Duration) -> Result<(), String> {
        self.argv(argv, d).map(|_| ())
    }
    fn output(&self, argv: &[&str]) -> Result<String, String> {
        self.argv(argv, Duration::from_secs(60))
    }
    fn output_deadline(&self, argv: &[&str], d: Duration) -> Result<String, String> {
        self.argv(argv, d)
    }
    fn privileged(&self, r: &Req, _p: &OsPaths) -> Result<String, String> {
        let d = match r {
            Req::NetworkPriority { .. } => Duration::from_secs(90),
            _ => Duration::from_secs(30),
        };
        self.call(r.clone(), d)
    }
    fn run_file(&self, _dir: &Path, name: &str, content: &str) -> Result<(), String> {
        self.call(
            Req::RunFile {
                name: name.into(),
                content: content.into(),
            },
            Duration::from_secs(10),
        )
        .map(|_| ())
    }
    fn available(&self) -> bool {
        UnixStream::connect(&self.sock).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(d: &Path) -> OsPaths {
        let mut p = OsPaths::from_env();
        p.state = d.join("state");
        p.run_pim = d.join("run");
        p.zoneinfo = d.join("zi");
        p
    }

    #[test]
    fn argv_shapes_map_and_others_refused() {
        let d = tempfile::tempdir().unwrap();
        let p = paths(d.path());
        for argv in [
            &["systemctl", "reboot"][..],
            &["iw", "reg", "set", "US"],
            &["hostnamectl", "set-hostname", "--transient", "lyssa"],
            &["nmcli", "connection", "delete", "wifi-new"],
            &["rauc", "status", "--output-format=json"],
            &["chronyc", "reload", "sources"],
        ] {
            Req::from_argv(argv).unwrap().validate(&p).unwrap();
        }
        for argv in [
            &["sh", "-c", "id"][..],
            &["systemctl", "restart", "sshd"],
            &["systemctl", "--user", "reboot"],
            &["iw", "reg", "set", "us"],
            &["nmcli", "connection", "delete", "other"],
            &["nmcli", "connection", "delete", "wifi", "x"],
            &["nmcli", "general", "hostname", "x"],
            &["rauc", "install", "/x"],
        ] {
            let ok = Req::from_argv(argv).and_then(|r| r.validate(&p));
            assert!(ok.is_err(), "{argv:?}");
        }
    }

    #[test]
    fn network_priority_takes_only_fixed_values() {
        let p = paths(Path::new("/nonexistent"));
        let ok = r#"{"verb":"network_priority","primary":"wifi","internet_check":true}"#;
        serde_json::from_str::<Req>(ok)
            .unwrap()
            .validate(&p)
            .unwrap();
        for bad in [
            r#"{"verb":"network_priority","primary":"wifi\n[main]","internet_check":true}"#,
            r#"{"verb":"network_priority","primary":"wifi","internet_check":"http://x"}"#,
            r#"{"verb":"network_priority","primary":"wifi","internet_check":true,"uri":"x"}"#,
        ] {
            assert!(serde_json::from_str::<Req>(bad).is_err(), "{bad}");
        }
        let ssid = |n: &str| {
            Req::from_argv(&[
                "nmcli",
                "-g",
                "802-11-wireless.ssid",
                "connection",
                "show",
                n,
            ])
            .and_then(|r| r.validate(&p))
        };
        ssid("wifi").unwrap();
        assert!(ssid("Wired connection 1").is_err());
        // The app cannot reconfigure devices through the nmcli passthrough.
        for argv in [
            &["nmcli", "general", "reload", "conf"][..],
            &[
                "nmcli",
                "device",
                "modify",
                "eth0",
                "ipv4.route-metric",
                "1",
            ],
        ] {
            assert!(Req::from_argv(argv).and_then(|r| r.validate(&p)).is_err());
        }
    }

    #[test]
    fn nmcli_add_validates_secrets_and_name() {
        let add = |ssid: &str, psk: &str, con: &str| {
            Req::from_argv(&[
                "nmcli",
                "--wait",
                "30",
                "connection",
                "add",
                "type",
                "wifi",
                "con-name",
                con,
                "ifname",
                "wlan0",
                "ssid",
                ssid,
                "wifi-sec.key-mgmt",
                "wpa-psk",
                "wifi-sec.psk",
                psk,
                "connection.autoconnect-priority",
                "10",
            ])
            .unwrap()
            .validate(&OsPaths::from_env())
        };
        assert!(add("net", "password1", "wifi-new").is_ok());
        assert!(add("", "password1", "wifi-new").is_err());
        assert!(add("net", "short", "wifi-new").is_err());
        assert!(add("net", "password1", "evil").is_err());
        assert!(add(&"x".repeat(33), "password1", "wifi-new").is_err());
    }

    #[test]
    fn update_url_must_be_release_download() {
        let p = OsPaths::from_env();
        let u = |s: &str| Req::OsUpdate { url: s.into() }.validate(&p).is_ok();
        assert!(u(
            "https://github.com/metril/pi-matrix/releases/download/os-v0.5.0/pi-matrix-rpi4.raucb"
        ));
        assert!(u(
            "https://github.com/metril/pi-matrix/releases/download/v0.1.70/pi-matrix-rpi4-os-0.7.1.raucb"
        ));
        assert!(u(
            "https://github.com/metril/pi-matrix/releases/download/v0.1.70/pi-matrix-rpi4.raucb"
        ));
        let base = "https://github.com/metril/pi-matrix/releases/download";
        for bad in [
            "v0.1.70/x.raucb",
            "v0.1/pi-matrix-rpi4.raucb",
            "v0.1.70-rc1/pi-matrix-rpi4.raucb",
            "latest/pi-matrix-rpi4.raucb",
            "x0.1.70/pi-matrix-rpi4.raucb",
            "v0.1.70/pi-matrix-rpi4-os-0.7.raucb",
            "v0.1.70/pi-matrix-rpi4-os-0.7.2.raucb/x",
            "v0.1.70/pi-matrix-rpi4-os-0.7.2.raucb?x=1",
            "v0.1.70/pi-matrix-rpi4-os-0.7.2.img.xz",
            "v0.1.70/a/pi-matrix-rpi4.raucb",
            "v0.1.70/",
            "",
        ] {
            assert!(!u(&format!("{base}/{bad}")), "{bad}");
        }
        assert!(!u("https://evil.example/os-v0.5.0/x"));
        assert!(!u(
            "https://github.com/metril/other/releases/download/v0.1.70/pi-matrix-rpi4.raucb"
        ));
        assert!(!u(
            "https://github.com/metril/pi-matrix/releases/download/os-v0.5.0/../../x"
        ));
        assert!(!u("file:///etc/passwd"));
    }

    #[test]
    fn file_verbs_validate_content() {
        let p = OsPaths::from_env();
        let ok = |r: Req| r.validate(&p).is_ok();
        assert!(ok(Req::State {
            file: "country".into(),
            content: "DE\n".into()
        }));
        assert!(!ok(Req::State {
            file: "country".into(),
            content: "de\n".into()
        }));
        assert!(!ok(Req::State {
            file: "passwd".into(),
            content: "DE\n".into()
        }));
        assert!(ok(Req::State {
            file: "hostname".into(),
            content: "lyssa\n".into()
        }));
        assert!(!ok(Req::State {
            file: "hostname".into(),
            content: "a b\n".into()
        }));
        assert!(!ok(Req::SshKeys {
            keys: Some("command=\"x\" ssh-ed25519 AAAA\n".into())
        }));
        assert!(ok(Req::ChronySources {
            content: Some("# managed\nserver time.example iburst prefer\n".into())
        }));
        assert!(!ok(Req::ChronySources {
            content: Some("server a iburst\nincludedir /\n".into())
        }));
        assert!(!ok(Req::RunFile {
            name: "../x".into(),
            content: String::new()
        }));
        assert!(ok(Req::RunFile {
            name: "chrony.env".into(),
            content: "PIM_CHRONY_ARGS=-x\n".into()
        }));
    }

    #[test]
    fn roundtrip_over_socket_writes_state_and_refuses_bad() {
        let d = tempfile::tempdir().unwrap();
        let p = paths(d.path());
        let sock = d.path().join("h.sock");
        let l = std::os::unix::net::UnixListener::bind(&sock).unwrap();
        let pp = p.clone();
        std::thread::spawn(move || serve(l, pp));
        let h = HelperOps::new(sock);
        assert!(h.available());
        h.privileged(
            &Req::State {
                file: "country".into(),
                content: "FR\n".into(),
            },
            &p,
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(p.state.join("country")).unwrap(),
            "FR\n"
        );
        h.run_file(
            &p.run_pim,
            "ptp.env",
            "PIM_PTP_IFACE=auto\nPIM_PTP_TRANSPORT=-4\n",
        )
        .unwrap();
        assert!(p.run_pim.join("ptp.env").exists());
        assert_eq!(h.privileged(&Req::SshKeysRead, &p).unwrap(), "");
        let keys = "ssh-ed25519 AAAA you@laptop\n";
        let set = Req::SshKeys {
            keys: Some(keys.into()),
        };
        h.privileged(&set, &p).unwrap();
        assert_eq!(h.privileged(&Req::SshKeysRead, &p).unwrap(), keys);
        assert!(h.run(&["sh", "-c", "touch x"]).is_err());
        assert!(h.run(&["systemctl", "restart", "sshd"]).is_err());
    }

    #[test]
    fn missing_socket_is_unavailable() {
        let h = HelperOps::new("/nonexistent/helper.sock".into());
        assert!(!h.available());
        let e = h.run(&["systemctl", "reboot"]).unwrap_err();
        assert!(e.starts_with(UNAVAILABLE));
    }
}
