//! OS-level setup (Wi-Fi, country, hostname, timezone) and SSH keys, behind `SystemOps`.

use crate::models::FieldError;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::{symlink, DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use utoipa::ToSchema;

#[derive(Clone, Debug)]
pub struct OsPaths {
    pub state: PathBuf,
    pub run: PathBuf,
    /// The app's runtime dir (`/run/pi-matrix`): ptp and chrony settings the helper writes.
    pub run_pim: PathBuf,
    pub zoneinfo: PathBuf,
    pub os_release: PathBuf,
    /// Base of the app versions (`current`, `previous`, `pending` live here).
    pub app: PathBuf,
    /// Ed25519 key app bundles must be signed with; absent means app updates are off.
    pub app_pub: PathBuf,
    /// Where the app downloads a bundle (`bundle`, `sig`) for the helper to verify and install.
    pub staging: PathBuf,
}

impl OsPaths {
    pub fn from_env() -> Self {
        let var = |k: &str, d: &str| PathBuf::from(std::env::var_os(k).unwrap_or_else(|| d.into()));
        Self {
            state: var("PI_MATRIX_OS_STATE", "/var/lib/pi-matrix-os"),
            run: var("PI_MATRIX_OS_RUN", "/run/pi-matrix-os"),
            run_pim: var("PI_MATRIX_RUN", "/run/pi-matrix"),
            zoneinfo: PathBuf::from("/usr/share/zoneinfo"),
            os_release: var("PI_MATRIX_OS_RELEASE", "/etc/os-release"),
            app: var("PI_MATRIX_APP_DIR", "/data/app"),
            app_pub: var("PI_MATRIX_APP_PUB", "/etc/pi-matrix/app-signing.pub"),
            staging: var("PI_MATRIX_APP_STAGING", "/var/lib/pi-matrix/app-staging"),
        }
    }
}

pub trait SystemOps: Send + Sync {
    fn run(&self, argv: &[&str]) -> Result<(), String>;

    /// Like `run`, but fails (and kills the command) if it outlives `deadline`.
    fn run_deadline(&self, argv: &[&str], _deadline: std::time::Duration) -> Result<(), String> {
        self.run(argv)
    }

    /// Run and return stdout. Defaults to `run` with empty output.
    fn output(&self, argv: &[&str]) -> Result<String, String> {
        self.run(argv).map(|()| String::new())
    }

    /// Like `output`, but fails (and kills the command) if it outlives `deadline`.
    fn output_deadline(
        &self,
        argv: &[&str],
        _deadline: std::time::Duration,
    ) -> Result<String, String> {
        self.output(argv)
    }

    /// A privileged file operation. Default: do it in this process (the helper itself, tests).
    fn privileged(&self, r: &crate::helper::Req, p: &OsPaths) -> Result<String, String> {
        crate::helper::run_local(r, p, std::time::Duration::from_secs(30))
    }

    /// Write a run-dir file for the OS units. Default: write `dir/name` here.
    fn run_file(&self, dir: &Path, name: &str, content: &str) -> Result<(), String> {
        let f = |e: io::Error| format!("{name}: {e}");
        fs::create_dir_all(dir).map_err(f)?;
        fs::write(dir.join(name), content).map_err(f)
    }

    /// Whether privileged operations can be done (the root helper is reachable).
    fn available(&self) -> bool {
        true
    }
}

/// Runs real commands; a non-zero exit is an error carrying stderr.
pub struct CommandOps;

impl SystemOps for CommandOps {
    fn run(&self, argv: &[&str]) -> Result<(), String> {
        self.output(argv).map(|_| ())
    }

    fn run_deadline(&self, argv: &[&str], deadline: std::time::Duration) -> Result<(), String> {
        use std::process::Stdio;
        let (cmd, args) = argv.split_first().ok_or("empty command")?;
        let mut child = Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit()) // installer errors reach the journal
            .spawn()
            .map_err(|e| format!("{cmd}: {e}"))?;
        let end = std::time::Instant::now() + deadline;
        loop {
            match child.try_wait().map_err(|e| format!("{cmd}: {e}"))? {
                Some(s) if s.success() => return Ok(()),
                Some(s) => return Err(format!("{cmd}: {s}")),
                None if std::time::Instant::now() >= end => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{cmd}: timed out"));
                }
                None => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
    }

    /// Runs with `LC_ALL=C` so parsed output is not localised.
    fn output_deadline(
        &self,
        argv: &[&str],
        deadline: std::time::Duration,
    ) -> Result<String, String> {
        use std::io::Read;
        use std::process::Stdio;
        let (cmd, args) = argv.split_first().ok_or("empty command")?;
        let mut child = Command::new(cmd)
            .args(args)
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{cmd}: {e}"))?;
        let mut pipe = child.stdout.take().ok_or("no stdout")?;
        let reader = std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = pipe.read_to_end(&mut b);
            b
        });
        let end = std::time::Instant::now() + deadline;
        let status = loop {
            match child.try_wait().map_err(|e| format!("{cmd}: {e}"))? {
                Some(s) => break s,
                None if std::time::Instant::now() >= end => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("{cmd}: timed out"));
                }
                None => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        };
        let out = reader.join().unwrap_or_default();
        if status.success() {
            Ok(String::from_utf8_lossy(&out).into_owned())
        } else {
            Err(format!("{cmd}: {status}"))
        }
    }

    fn output(&self, argv: &[&str]) -> Result<String, String> {
        let (cmd, args) = argv.split_first().ok_or("empty command")?;
        let out = Command::new(cmd)
            .args(args)
            .output()
            .map_err(|e| format!("{cmd}: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(format!(
                "{cmd}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
}

/// Records every argv and succeeds.
#[derive(Default)]
pub struct FakeOps {
    pub calls: Mutex<Vec<Vec<String>>>,
    /// Connection names reported as activated by `nmcli ... connection show NAME`.
    pub active: Mutex<Vec<String>>,
    /// Scripted results by `argv[0]` for `output` and `run`; the first match is returned every time.
    pub outputs: Mutex<Vec<(String, Result<String, String>)>>,
}

impl FakeOps {
    fn scripted(&self, argv: &[&str]) -> Option<Result<String, String>> {
        let o = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        o.iter()
            .find(|(c, _)| Some(c.as_str()) == argv.first().copied())
            .map(|(_, r)| r.clone())
    }
}

impl SystemOps for FakeOps {
    fn run(&self, argv: &[&str]) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(argv.iter().map(|s| s.to_string()).collect());
        self.scripted(argv).map_or(Ok(()), |r| r.map(|_| ()))
    }

    fn output(&self, argv: &[&str]) -> Result<String, String> {
        self.run(argv)?;
        if let Some(r) = self.scripted(argv) {
            return r;
        }
        let on = argv.last().is_some_and(|n| {
            self.active
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .iter()
                .any(|a| a == n)
        });
        Ok(if on {
            "activated\n".into()
        } else {
            String::new()
        })
    }
}

/// Not `Serialize`: the psk must never be echoed back.
#[derive(Deserialize, ToSchema, Clone, PartialEq)]
pub struct WifiCreds {
    pub ssid: String,
    pub psk: String,
}

impl std::fmt::Debug for WifiCreds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WifiCreds")
            .field("ssid", &self.ssid)
            .field("psk", &"<hidden>")
            .finish()
    }
}

#[derive(Deserialize, ToSchema, Clone, Default, PartialEq)]
pub struct SetupRequest {
    pub code: Option<String>,
    pub wifi: Option<WifiCreds>,
    pub country: Option<String>,
    pub hostname: Option<String>,
    pub timezone: Option<String>,
}

impl std::fmt::Debug for SetupRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetupRequest")
            .field("code", &self.code.as_ref().map(|_| "<hidden>"))
            .field("wifi", &self.wifi)
            .field("country", &self.country)
            .field("hostname", &self.hostname)
            .field("timezone", &self.timezone)
            .finish()
    }
}

/// Hostname as set via setup (state file), else the kernel's, else `pi-matrix`.
pub fn current_hostname(p: &OsPaths) -> String {
    let read = |f: &Path| {
        fs::read_to_string(f)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| valid_hostname(s))
    };
    read(&p.state.join("hostname"))
        .or_else(|| read(Path::new("/proc/sys/kernel/hostname")))
        .unwrap_or_else(|| "pi-matrix".into())
}

pub(crate) fn valid_hostname(h: &str) -> bool {
    let b = h.as_bytes();
    let ok = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    (1..=63).contains(&b.len())
        && ok(&b[0])
        && ok(&b[b.len() - 1])
        && b.iter().all(|c| ok(c) || *c == b'-')
}

pub(crate) fn valid_tz_name(t: &str) -> bool {
    !t.is_empty()
        && t.split('/').all(|seg| {
            !seg.is_empty()
                && seg
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'+' | b'-'))
        })
}

impl SetupRequest {
    pub fn validate(&self, p: &OsPaths) -> Result<(), FieldError> {
        if let Some(w) = &self.wifi {
            if w.ssid.is_empty() || w.ssid.len() > 32 {
                return Err(FieldError::new("wifi.ssid", "must be 1-32 bytes"));
            }
            if !(8..=63).contains(&w.psk.len())
                || !w.psk.bytes().all(|c| (0x20..=0x7e).contains(&c))
            {
                return Err(FieldError::new(
                    "wifi.psk",
                    "must be 8-63 printable ASCII characters",
                ));
            }
        }
        if let Some(c) = &self.country {
            if c.len() != 2 || !c.bytes().all(|b| b.is_ascii_uppercase()) {
                return Err(FieldError::new("country", "must be two capital letters"));
            }
        }
        if let Some(h) = &self.hostname {
            if !valid_hostname(h) {
                return Err(FieldError::new(
                    "hostname",
                    "must be lowercase letters, digits and hyphens (1-63, no leading or trailing hyphen)",
                ));
            }
        }
        if let Some(t) = &self.timezone {
            if !valid_tz_name(t) || !p.zoneinfo.join(t).is_file() {
                return Err(FieldError::new("timezone", "unknown timezone"));
            }
        }
        Ok(())
    }
}

/// Create `file` in `dir` atomically (temp, fsync, rename) with permission bits `mode`.
pub(crate) fn write_atomic(dir: &Path, file: &str, data: &[u8], mode: u32) -> io::Result<()> {
    let tmp = tmp_path(dir, file);
    let r = (|| {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, dir.join(file))?;
        File::open(dir)?.sync_all()
    })();
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// Unique per process and call, so concurrent writers never share a temp file.
fn tmp_path(dir: &Path, file: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    dir.join(format!(
        ".{file}.{}.{}.tmp",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ))
}

fn io_err(what: &str, e: io::Error) -> String {
    format!("{what}: {e}")
}

const NEW: &str = "wifi-new";
const NEW2: &str = "wifi-new2";

pub fn apply_setup(r: &SetupRequest, p: &OsPaths, ops: &dyn SystemOps) -> Result<(), String> {
    r.validate(p)
        .map_err(|e| format!("{}: {}", e.field, e.message))?;
    let state = |file: &str, v: &str| {
        let req = crate::helper::Req::State {
            file: file.into(),
            content: format!("{v}\n"),
        };
        ops.privileged(&req, p).map(|_| ())
    };
    if let Some(c) = &r.country {
        state("country", c)?;
        ops.run(&["iw", "reg", "set", c])?;
    }
    if let Some(h) = &r.hostname {
        state("hostname", h)?;
        ops.run(&["hostnamectl", "set-hostname", "--transient", h])?;
    }
    if let Some(t) = &r.timezone {
        ops.privileged(&crate::helper::Req::Timezone { name: t.clone() }, p)?;
    }
    if let Some(w) = &r.wifi {
        // Build the new profile beside the old one; only replace it once it works.
        // A live `wifi-new` (a rename that failed earlier) is the old profile: keep it
        // until the new one is up, and build under another name.
        let live_new = ops
            .output(&["nmcli", "-g", "GENERAL.STATE", "connection", "show", NEW])
            .is_ok_and(|o| o.contains("activated"));
        let tmp = if live_new { NEW2 } else { NEW };
        let _ = ops.run(&["nmcli", "connection", "delete", tmp]);
        ops.run(&[
            "nmcli",
            "--wait",
            "30",
            "connection",
            "add",
            "type",
            "wifi",
            "con-name",
            tmp,
            "ifname",
            "wlan0",
            "ssid",
            &w.ssid,
            "wifi-sec.key-mgmt",
            "wpa-psk",
            "wifi-sec.psk",
            &w.psk,
            "connection.autoconnect-priority",
            "10",
        ])?;
        let _ = ops.run(&["nmcli", "--wait", "30", "connection", "down", "setup-ap"]);
        if let Err(e) = ops.run(&["nmcli", "--wait", "30", "connection", "up", tmp]) {
            let _ = ops.run(&["nmcli", "connection", "delete", tmp]);
            // Bring the hotspot back at once; the setup watcher is the backstop.
            let _ = ops.run(&["nmcli", "--wait", "30", "connection", "up", "setup-ap"]);
            return Err(e);
        }
        let _ = ops.run(&["nmcli", "connection", "delete", "wifi"]);
        if live_new {
            let _ = ops.run(&["nmcli", "connection", "delete", NEW]);
        }
        let rename = [
            "nmcli",
            "connection",
            "modify",
            tmp,
            "connection.id",
            "wifi",
        ];
        // On a second failure the new profile stays active under its temporary name.
        ops.run(&rename).or_else(|_| ops.run(&rename))?;
    }
    Ok(())
}

const KEY_TYPES: [&str; 6] = [
    "ssh-ed25519",
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "ssh-rsa",
    "sk-ssh-ed25519@openssh.com",
];

/// Returns the keys normalised (single spaces, one per line, trailing newline).
pub fn validate_ssh_keys(text: &str) -> Result<String, FieldError> {
    let bad = |m: &str| FieldError::new("ssh_keys", m);
    let mut out = String::new();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        n += 1;
        if n > 10 {
            return Err(bad("at most 10 keys"));
        }
        let mut it = line.split_whitespace();
        let (Some(ty), Some(b64)) = (it.next(), it.next()) else {
            return Err(bad("each line must be '<type> <base64> [comment]'"));
        };
        if !KEY_TYPES.contains(&ty) {
            return Err(bad("unsupported key type or options prefix"));
        }
        if !b64
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))
        {
            return Err(bad("key is not valid base64"));
        }
        out.push_str(ty);
        out.push(' ');
        out.push_str(b64);
        for w in it {
            out.push(' ');
            out.push_str(w);
        }
        out.push('\n');
    }
    if n == 0 {
        return Err(bad("at least one key required"));
    }
    Ok(out)
}

/// Install (`Some`) or remove (`None`) the authorized keys, then restart the SSH unit.
pub fn set_ssh_keys(keys: Option<&str>, p: &OsPaths, ops: &dyn SystemOps) -> Result<(), String> {
    if let Some(k) = keys {
        validate_ssh_keys(k).map_err(|e| format!("{}: {}", e.field, e.message))?;
    }
    let keys = keys.map(|k| validate_ssh_keys(k).unwrap_or_default());
    ops.privileged(&crate::helper::Req::SshKeys { keys }, p)?;
    ops.run(&["systemctl", "restart", "pi-matrix-ssh.service"])
}

/// Root side of the timezone verb: point `state/localtime` at the zone file.
pub(crate) fn set_localtime(p: &OsPaths, t: &str) -> Result<(), String> {
    fs::create_dir_all(&p.state).map_err(|e| io_err("state dir", e))?;
    let tmp = tmp_path(&p.state, "localtime");
    symlink(p.zoneinfo.join(t), &tmp).map_err(|e| io_err("timezone", e))?;
    fs::rename(&tmp, p.state.join("localtime")).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err("timezone", e)
    })
}

/// Root side of the SSH key verb.
pub(crate) fn write_ssh_keys(keys: Option<&str>, p: &OsPaths) -> Result<(), String> {
    let dir = p.state.join("ssh");
    match keys {
        Some(k) => {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(&dir)
                .map_err(|e| io_err("ssh dir", e))?;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
                .map_err(|e| io_err("ssh dir", e))?;
            write_atomic(&dir, "authorized_keys", k.as_bytes(), 0o600)
                .map_err(|e| io_err("authorized_keys", e))
        }
        None => match fs::remove_file(dir.join("authorized_keys")) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io_err("authorized_keys", e)),
        },
    }
}

/// Root side of reading the keys back: the app user cannot enter the `ssh` dir.
pub(crate) fn read_ssh_keys(p: &OsPaths) -> Result<String, String> {
    match fs::read_to_string(p.state.join("ssh/authorized_keys")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        r => r.map_err(|e| io_err("authorized_keys", e)),
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq)]
pub struct SetupAp {
    pub ssid: String,
    pub psk: String,
}

impl std::fmt::Debug for SetupAp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetupAp")
            .field("ssid", &self.ssid)
            .field("psk", &"<hidden>")
            .finish()
    }
}

/// The hotspot credentials, or None when missing or unparsable.
pub fn read_setup_ap(p: &OsPaths) -> Option<SetupAp> {
    serde_json::from_slice(&fs::read(p.run.join("setup-ap.json")).ok()?).ok()
}

#[derive(Serialize, ToSchema, Clone, Debug, PartialEq)]
pub struct SshKeyInfo {
    #[serde(rename = "type")]
    pub kind: String,
    pub comment: String,
    /// `SHA256:...`, as printed by `ssh-keygen -l`
    pub fingerprint: String,
}

#[derive(Serialize, ToSchema, Clone, Debug, PartialEq)]
pub struct SshStatus {
    pub enabled: bool,
    pub keys: Vec<SshKeyInfo>,
}

/// Installed authorized keys (no key material beyond the fingerprint). Only root can read them,
/// so they come from the helper.
pub fn ssh_status(p: &OsPaths, ops: &dyn SystemOps) -> Result<SshStatus, String> {
    use base64::{
        engine::general_purpose::STANDARD, engine::general_purpose::STANDARD_NO_PAD, Engine,
    };
    use sha2::{Digest, Sha256};
    let text = ops.privileged(&crate::helper::Req::SshKeysRead, p)?;
    let keys: Vec<SshKeyInfo> = text
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let (kind, b64) = (it.next()?, it.next()?);
            let blob = STANDARD.decode(b64).ok()?;
            Some(SshKeyInfo {
                kind: kind.into(),
                comment: it.collect::<Vec<_>>().join(" "),
                fingerprint: format!("SHA256:{}", STANDARD_NO_PAD.encode(Sha256::digest(blob))),
            })
        })
        .collect();
    Ok(SshStatus {
        enabled: !keys.is_empty(),
        keys,
    })
}

#[derive(Serialize, ToSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NetInterface {
    Ethernet,
    Wifi,
    None,
}

#[derive(Serialize, ToSchema, Clone, Debug, PartialEq)]
pub struct NetworkStatus {
    pub interface: NetInterface,
    pub ssid: Option<String>,
    pub signal_pct: Option<u8>,
    pub ipv4: Option<String>,
    pub country: Option<String>,
    pub timezone: Option<String>,
}

/// Split an `nmcli -t` line on unescaped `:`; `\:` and `\\` are unescaped.
pub fn nm_split(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut it = line.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => match it.next() {
                Some(n) => out.last_mut().unwrap().push(n),
                None => out.last_mut().unwrap().push('\\'),
            },
            ':' => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// First connected ethernet device, else first connected wifi device.
pub fn parse_devices(out: &str) -> Option<(String, NetInterface)> {
    let rows: Vec<Vec<String>> = out.lines().map(nm_split).collect();
    let find = |ty: &str| {
        rows.iter()
            .find(|r| r.len() >= 3 && r[1] == ty && r[2] == "connected")
            .map(|r| r[0].clone())
    };
    find("ethernet")
        .map(|d| (d, NetInterface::Ethernet))
        .or_else(|| find("wifi").map(|d| (d, NetInterface::Wifi)))
}

/// SSID and signal of the active access point.
pub fn parse_wifi(out: &str) -> Option<(String, u8)> {
    out.lines().map(nm_split).find_map(|r| {
        (r.len() >= 3 && r[0] == "yes").then(|| Some((r[1].clone(), r[2].parse().ok()?)))?
    })
}

/// First address, without the prefix length.
pub fn parse_ipv4(out: &str) -> Option<String> {
    let first = out.lines().next()?.split('|').next()?.trim();
    let ip = first.split('/').next()?.trim();
    (!ip.is_empty()).then(|| ip.to_string())
}

pub fn network_status(p: &OsPaths, ops: &dyn SystemOps) -> NetworkStatus {
    let dl = std::time::Duration::from_secs(3);
    let dev = ops
        .output_deadline(
            &["nmcli", "-t", "-f", "DEVICE,TYPE,STATE", "device", "status"],
            dl,
        )
        .ok()
        .and_then(|o| parse_devices(&o));
    let (interface, ssid, signal_pct, ipv4) = match dev {
        None => (NetInterface::None, None, None, None),
        Some((dev, kind)) => {
            let wifi = (kind == NetInterface::Wifi)
                .then(|| {
                    ops.output_deadline(
                        &[
                            "nmcli",
                            "-t",
                            "-f",
                            "ACTIVE,SSID,SIGNAL",
                            "device",
                            "wifi",
                            "list",
                            "--rescan",
                            "no",
                        ],
                        dl,
                    )
                    .ok()
                    .and_then(|o| parse_wifi(&o))
                })
                .flatten();
            let ip = ops
                .output_deadline(&["nmcli", "-g", "IP4.ADDRESS", "device", "show", &dev], dl)
                .ok()
                .and_then(|o| parse_ipv4(&o));
            let (ssid, sig) = wifi.unzip();
            (kind, ssid, sig, ip)
        }
    };
    let country = fs::read_to_string(p.state.join("country"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let timezone = fs::read_link(p.state.join("localtime")).ok().and_then(|t| {
        t.strip_prefix(&p.zoneinfo)
            .ok()
            .map(|z| z.to_string_lossy().into_owned())
    });
    NetworkStatus {
        interface,
        ssid,
        signal_pct,
        ipv4,
        country,
        timezone,
    }
}
