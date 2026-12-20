//! Signed app bundles: verify, unpack and activate under a base dir such as `/data/app`.
//!
//! Layout: `<base>/<version>/{pi-matrix,pi-matrix-fans,manifest.json}`, symlinks `current` and
//! `previous`, and a `pending` marker (the version) until the new app has proven itself.

use base64::Engine as _;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::Deserialize;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{symlink, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

/// Cap on unpacked bytes (the real bundle is a few MiB).
const MAX_UNPACKED: u64 = 128 << 20;
/// DER prefix of an Ed25519 SubjectPublicKeyInfo; the 32 raw key bytes follow.
const SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];
const BUNDLE_FILE: &str = ".bundle.tar.gz";
const SIG_FILE: &str = ".bundle.sig";
const BINARIES: [&str; 2] = ["pi-matrix", "pi-matrix-fans"];

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Manifest {
    pub version: String,
    pub min_os: Option<String>,
    pub max_glibc: Option<String>,
}

/// Parse a PEM `PUBLIC KEY` holding an Ed25519 SubjectPublicKeyInfo.
pub fn parse_pubkey(pem: &str) -> Result<VerifyingKey, String> {
    let b64: String = pem.lines().filter(|l| !l.starts_with("-----")).collect();
    let der = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .map_err(|e| format!("public key: {e}"))?;
    if der.len() != 44 || der[..12] != SPKI_PREFIX {
        return Err("public key: not an Ed25519 key".into());
    }
    let raw: [u8; 32] = der[12..].try_into().map_err(|_| "public key length")?;
    VerifyingKey::from_bytes(&raw).map_err(|e| format!("public key: {e}"))
}

/// Check a raw 64-byte detached Ed25519 signature over `data`.
pub fn verify(key: &VerifyingKey, data: &[u8], sig: &[u8]) -> Result<(), String> {
    let sig = Signature::from_slice(sig).map_err(|_| "bad signature length".to_string())?;
    key.verify(data, &sig)
        .map_err(|_| "signature does not match".to_string())
}

/// Leading dotted-numeric part of a version (`2.41-167-gabc` is `[2, 41]`).
fn parts(v: &str) -> Option<Vec<u64>> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let lead: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let p = lead
        .split('.')
        .map(|x| x.parse().ok())
        .collect::<Option<Vec<u64>>>()?;
    (!p.is_empty()).then_some(p)
}

/// `a >= b`, missing components counting as zero. `None` if either does not parse.
fn at_least(a: &str, b: &str) -> Option<bool> {
    let (mut a, mut b) = (parts(a)?, parts(b)?);
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    Some(a >= b)
}

/// The bundle must fit this OS (`min_os`) and glibc (`max_glibc`). Unknown host values pass.
pub fn check_manifest(
    m: &Manifest,
    os_version: Option<&str>,
    glibc: Option<&str>,
) -> Result<(), String> {
    let Some(min) = m.min_os.as_deref() else {
        return Err("manifest lacks min_os".into());
    };
    if parts(min).is_none() {
        return Err(format!("bad min_os {min:?}"));
    }
    if let Some(os) = os_version {
        match at_least(os, min) {
            Some(true) => {}
            Some(false) => {
                return Err(format!("OS update required (needs os {min}, this is {os})"))
            }
            None if parts(min).is_none() => return Err(format!("bad min_os {min:?}")),
            None => {} // dev OS build without a version number
        }
    }
    if let (Some(max), Some(have)) = (m.max_glibc.as_deref(), glibc) {
        let max = max.strip_prefix("GLIBC_").unwrap_or(max);
        if at_least(have, max) == Some(false) {
            return Err(format!("needs glibc {max}, this OS has {have}"));
        }
    }
    Ok(())
}

/// Version of the running glibc.
pub fn system_glibc() -> Option<String> {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: returns a static NUL-terminated string.
        let p = unsafe { libc::gnu_get_libc_version() };
        (!p.is_null()).then(|| {
            unsafe { std::ffi::CStr::from_ptr(p) }
                .to_string_lossy()
                .into_owned()
        })
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    {
        None
    }
}

fn clean_path(p: &Path) -> Result<PathBuf, String> {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(n) => out.push(n),
            Component::CurDir => {}
            _ => return Err(format!("unsafe path in bundle: {}", p.display())),
        }
    }
    Ok(out)
}

pub(crate) fn safe_version(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 64
        && !v.starts_with('.')
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'))
}

fn sync_dir(d: &Path) -> io::Result<()> {
    File::open(d)?.sync_all()
}

/// Unpack a `tar.gz` into `dest` (created). Only regular files and directories are accepted,
/// and any path escaping `dest` fails the whole bundle. Returns the validated manifest.
pub fn unpack(data: &[u8], dest: &Path) -> Result<Manifest, String> {
    let gz = flate2::read::GzDecoder::new(data).take(MAX_UNPACKED);
    let mut ar = tar::Archive::new(gz);
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let io = |e: io::Error| format!("unpack: {e}");
    for e in ar.entries().map_err(io)? {
        let mut e = e.map_err(io)?;
        let rel = clean_path(&e.path().map_err(io)?)?;
        let ty = e.header().entry_type();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dest.join(&rel);
        if ty.is_dir() {
            fs::create_dir_all(&target).map_err(io)?;
        } else if ty.is_file() {
            if let Some(d) = target.parent() {
                fs::create_dir_all(d).map_err(io)?;
            }
            let mode = if e.header().mode().map_err(io)? & 0o111 != 0 {
                0o755
            } else {
                0o644
            };
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(mode)
                .open(&target)
                .map_err(io)?;
            std::io::copy(&mut e, &mut f).map_err(io)?;
            f.sync_all().map_err(io)?;
        } else {
            return Err(format!("unsupported entry in bundle: {}", rel.display()));
        }
    }
    let m: Manifest = serde_json::from_slice(
        &fs::read(dest.join("manifest.json")).map_err(|e| format!("manifest.json: {e}"))?,
    )
    .map_err(|e| format!("manifest.json: {e}"))?;
    if !safe_version(&m.version) {
        return Err(format!("bad version {:?}", m.version));
    }
    for b in BINARIES {
        if !dest.join(b).is_file() {
            return Err(format!("bundle lacks {b}"));
        }
    }
    Ok(m)
}

/// Path -> (sha256, executable) of every file in the bundle; same rules as `unpack`.
fn bundle_files(
    data: &[u8],
) -> Result<std::collections::BTreeMap<PathBuf, (Vec<u8>, bool)>, String> {
    use sha2::{Digest, Sha256};
    let gz = flate2::read::GzDecoder::new(data).take(MAX_UNPACKED);
    let mut ar = tar::Archive::new(gz);
    let io = |e: io::Error| format!("bundle: {e}");
    let mut out = std::collections::BTreeMap::new();
    for e in ar.entries().map_err(io)? {
        let mut e = e.map_err(io)?;
        let rel = clean_path(&e.path().map_err(io)?)?;
        let ty = e.header().entry_type();
        if rel.as_os_str().is_empty() || ty.is_dir() {
            continue;
        }
        if !ty.is_file() {
            return Err(format!("unsupported entry in bundle: {}", rel.display()));
        }
        let exec = e.header().mode().map_err(io)? & 0o111 != 0;
        let mut h = Sha256::new();
        let mut buf = [0u8; 16384];
        loop {
            let n = e.read(&mut buf).map_err(io)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        out.insert(rel, (h.finalize().to_vec(), exec));
    }
    Ok(out)
}

fn walk(dir: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for e in fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
    {
        let r = rel.join(e.file_name());
        let t = e.file_type().map_err(|e| e.to_string())?;
        if t.is_dir() {
            walk(&e.path(), &r, out)?;
        } else if t.is_file() {
            out.push(r);
        } else {
            return Err(format!("unexpected entry {}", r.display()));
        }
    }
    Ok(())
}

/// Check that `dir` (an installed version) holds exactly the files of its signed bundle:
/// the stored bundle must carry a valid signature, and every file must match its entry
/// (content and executable bit) with nothing added. Returns the signed manifest.
pub fn verify_dir(dir: &Path, key: &VerifyingKey) -> Result<Manifest, String> {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;
    let rd = |n: &str| fs::read(dir.join(n)).map_err(|e| format!("{}: {e}", dir.join(n).display()));
    let (bundle, sig) = (rd(BUNDLE_FILE)?, rd(SIG_FILE)?);
    verify(key, &bundle, &sig)?;
    let want = bundle_files(&bundle)?;
    let mut have = Vec::new();
    walk(dir, Path::new(""), &mut have)?;
    have.retain(|p| p != Path::new(BUNDLE_FILE) && p != Path::new(SIG_FILE));
    if have.len() != want.len() {
        return Err("file set differs from the signed bundle".into());
    }
    for p in have {
        let Some((hash, exec)) = want.get(&p) else {
            return Err(format!("{} is not in the signed bundle", p.display()));
        };
        let path = dir.join(&p);
        let mut f = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut h = Sha256::new();
        io::copy(&mut f, &mut h).map_err(|e| format!("{}: {e}", path.display()))?;
        let is_exec = f
            .metadata()
            .map_err(|e| e.to_string())?
            .permissions()
            .mode()
            & 0o111
            != 0;
        if h.finalize().as_slice() != hash.as_slice() || is_exec != *exec {
            return Err(format!("{} differs from the signed bundle", p.display()));
        }
    }
    let m: Manifest =
        serde_json::from_slice(&rd("manifest.json")?).map_err(|e| format!("manifest.json: {e}"))?;
    check_manifest(&m, None, None)?;
    Ok(m)
}

fn set_link(base: &Path, name: &str, target: &Path) -> io::Result<()> {
    let tmp = base.join(format!(".{name}.tmp"));
    let _ = fs::remove_file(&tmp);
    symlink(target, &tmp)?;
    fs::rename(&tmp, base.join(name))
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut f = File::create(&tmp)?;
    f.write_all(content.as_bytes())?;
    f.sync_all()?;
    fs::rename(&tmp, path)
}

/// Point `current` at `<base>/<version>` (previous = the old target) and mark it pending.
pub fn activate(base: &Path, version: &str) -> io::Result<()> {
    let old = fs::read_link(base.join("current")).ok();
    let new = Path::new(version);
    match old.as_deref() {
        Some(o) if o == new => {}
        Some(o) => set_link(base, "previous", o)?,
        None => match fs::remove_file(base.join("previous")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        },
    }
    write_atomic(&base.join("pending"), version)?;
    let _ = fs::remove_file(base.join("failed"));
    set_link(base, "current", new)?;
    sync_dir(base)?;
    // Drop everything but the two versions a rollback can reach.
    let keep: Vec<_> = [Some(new.to_path_buf()), old]
        .into_iter()
        .flatten()
        .collect();
    for e in fs::read_dir(base)?.flatten() {
        let n = e.file_name();
        if !n.to_string_lossy().starts_with('.')
            && e.file_type().is_ok_and(|t| t.is_dir())
            && !keep.iter().any(|k| k.as_os_str() == n)
        {
            let _ = fs::remove_dir_all(e.path());
        }
    }
    Ok(())
}

/// Verify, unpack, check and activate a bundle; returns the installed version.
pub fn install(
    base: &Path,
    bundle: &[u8],
    sig: &[u8],
    key: &VerifyingKey,
    os_version: Option<&str>,
    glibc: Option<&str>,
    expect: Option<&str>,
) -> Result<String, String> {
    verify(key, bundle, sig)?;
    fs::create_dir_all(base).map_err(|e| format!("{}: {e}", base.display()))?;
    let tmp = base.join(".unpack");
    let _ = fs::remove_dir_all(&tmp);
    let res = (|| {
        let m = unpack(bundle, &tmp)?;
        check_manifest(&m, os_version, glibc)?;
        // Kept so `verify_dir` can prove at every start that the files are the signed ones.
        for (n, d) in [(BUNDLE_FILE, bundle), (SIG_FILE, sig)] {
            fs::write(tmp.join(n), d).map_err(|e| format!("{n}: {e}"))?;
        }
        if expect.is_some_and(|x| x.trim_start_matches('v') != m.version) {
            return Err(format!(
                "bundle is {}, expected {}",
                m.version,
                expect.unwrap_or("")
            ));
        }
        let dir = base.join(&m.version);
        let _ = fs::remove_dir_all(&dir);
        fs::rename(&tmp, &dir).map_err(|e| format!("install: {e}"))?;
        activate(base, &m.version).map_err(|e| format!("activate: {e}"))?;
        Ok(m.version)
    })();
    let _ = fs::remove_dir_all(&tmp);
    res
}

fn read_marker(base: &Path, name: &str) -> Option<String> {
    let s = fs::read_to_string(base.join(name)).ok()?;
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// Version installed but not yet confirmed by the running app.
pub fn pending(base: &Path) -> Option<String> {
    read_marker(base, "pending")
}

/// Version that was rolled back; written by the rollback script.
pub fn failed(base: &Path) -> Option<String> {
    read_marker(base, "failed")
}

/// Called by the app once it is serving: the version it runs is good.
/// Only the version that was installed may confirm it; the old process never confirms a new install.
pub fn confirm(base: &Path, running: &str) {
    if pending(base).as_deref() == Some(running) {
        let _ = fs::remove_file(base.join("pending"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn key() -> SigningKey {
        SigningKey::from_bytes(&[7u8; 32])
    }

    fn pem(k: &SigningKey) -> String {
        let mut der = SPKI_PREFIX.to_vec();
        der.extend_from_slice(k.verifying_key().as_bytes());
        format!(
            "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n",
            base64::engine::general_purpose::STANDARD.encode(der)
        )
    }

    /// (name, bytes, mode, entry type) -> tar.gz
    fn targz(entries: &[(&str, &[u8], u32, tar::EntryType)]) -> Vec<u8> {
        let mut b = tar::Builder::new(Vec::new());
        for (name, data, mode, ty) in entries {
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(*mode);
            h.set_entry_type(*ty);
            // set_path rejects `..`, so write the raw name field.
            let n = name.as_bytes();
            h.as_old_mut().name[..n.len()].copy_from_slice(n);
            if *ty == tar::EntryType::Symlink {
                h.set_link_name("/etc/passwd").unwrap();
            }
            h.set_cksum();
            b.append(&h, *data).unwrap();
        }
        let tar = b.into_inner().unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        gz.finish().unwrap()
    }

    fn good(version: &str, extra: &str) -> Vec<u8> {
        let m = format!(r#"{{"version":"{version}","min_os":"0.2.0","max_glibc":"2.41"{extra}}}"#);
        targz(&[
            ("./pi-matrix", b"bin", 0o755, tar::EntryType::Regular),
            ("./pi-matrix-fans", b"fans", 0o755, tar::EntryType::Regular),
            (
                "./manifest.json",
                m.as_bytes(),
                0o644,
                tar::EntryType::Regular,
            ),
        ])
    }

    #[test]
    fn pubkey_roundtrip_and_rejects() {
        let k = key();
        assert_eq!(parse_pubkey(&pem(&k)).unwrap(), k.verifying_key());
        assert!(
            parse_pubkey("-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----").is_err()
        );
        assert!(parse_pubkey("garbage!").is_err());
    }

    #[test]
    fn signature_good_and_bad() {
        let k = key();
        let sig = k.sign(b"data").to_bytes();
        let vk = k.verifying_key();
        assert!(verify(&vk, b"data", &sig).is_ok());
        assert!(verify(&vk, b"datA", &sig).is_err());
        assert!(verify(&vk, b"data", &sig[..63]).is_err());
        let other = SigningKey::from_bytes(&[9u8; 32]).verifying_key();
        assert!(verify(&other, b"data", &sig).is_err());
    }

    /// Key and signature made by `openssl genpkey` / `pkeyutl -sign -rawin`, as the release job does.
    #[test]
    fn verifies_openssl_signature() {
        let pem = "-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEAyyVW/AaN5UyYm1lw0NfGtWZUX990nCdnJe41IyyGsv8=\n-----END PUBLIC KEY-----";
        let sig = base64::engine::general_purpose::STANDARD
            .decode("o2mFx6BaRMNw9iYXtlY0RNGd7jOMRo06dJIVCMBPl3Gg8XG/Gj5TxsE4ILevtjgIZOOaRvaPwEmJQkIMuEsoCg==")
            .unwrap();
        let k = parse_pubkey(pem).unwrap();
        assert!(verify(&k, b"pi-matrix", &sig).is_ok());
        assert!(verify(&k, b"pi-matriX", &sig).is_err());
    }

    #[test]
    fn manifest_checks() {
        let m = |min: &str, max: &str| Manifest {
            version: "1".into(),
            min_os: Some(min.into()),
            max_glibc: Some(max.into()),
        };
        assert!(check_manifest(&m("0.2.0", "2.41"), Some("0.2.0-3-gabc"), Some("2.41")).is_ok());
        assert!(check_manifest(&m("0.2.0", "2.41"), Some("0.10.0"), Some("2.42")).is_ok());
        assert!(check_manifest(&m("0.3.0", "2.41"), Some("0.2.9"), Some("2.41")).is_err());
        assert!(check_manifest(&m("0.2.0", "GLIBC_2.42"), Some("0.2.0"), Some("2.41")).is_err());
        assert!(check_manifest(&m("0.2.0", "2.9"), Some("0.2.0"), Some("2.41")).is_ok());
        // dev OS build (hash version) and unknown glibc are not blocked
        assert!(check_manifest(&m("0.2.0", "2.41"), Some("abc1234"), None).is_ok());
        assert!(check_manifest(&m("x", "2.41"), Some("0.2.0"), None).is_err());
    }

    #[test]
    fn traversal_and_special_entries_rejected() {
        for name in ["../evil", "/abs/evil", "a/../../evil"] {
            let d = tempfile::tempdir().unwrap();
            let t = targz(&[(name, b"x", 0o644, tar::EntryType::Regular)]);
            let r = unpack(&t, &d.path().join("out"));
            assert!(r.unwrap_err().contains("unsafe path"), "{name}");
            assert!(!d.path().join("evil").exists());
        }
        let d = tempfile::tempdir().unwrap();
        let t = targz(&[("link", b"", 0o777, tar::EntryType::Symlink)]);
        assert!(unpack(&t, &d.path().join("out")).is_err());
    }

    #[test]
    fn unpack_requires_binaries_and_sane_version() {
        let d = tempfile::tempdir().unwrap();
        let t = targz(&[(
            "manifest.json",
            br#"{"version":"1.0.0"}"#,
            0o644,
            tar::EntryType::Regular,
        )]);
        assert!(unpack(&t, &d.path().join("a"))
            .unwrap_err()
            .contains("lacks"));
        let m = unpack(&good("1.2.3", ""), &d.path().join("b")).unwrap();
        assert_eq!(m.version, "1.2.3");
        assert!(unpack(&good("../x", ""), &d.path().join("c")).is_err());
    }

    #[test]
    fn install_swaps_symlinks_and_marks_pending() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("app");
        let k = key();
        let vk = k.verifying_key();
        let go = |v: &str| {
            let b = good(v, "");
            let s = k.sign(&b).to_bytes();
            install(&base, &b, &s, &vk, Some("0.2.0"), Some("2.41"), Some(v))
        };
        assert_eq!(go("1.0.0").unwrap(), "1.0.0");
        assert_eq!(
            fs::read_link(base.join("current")).unwrap(),
            Path::new("1.0.0")
        );
        assert!(!base.join("previous").exists());
        assert_eq!(pending(&base).as_deref(), Some("1.0.0"));
        assert!(base.join("current/pi-matrix").is_file());
        confirm(&base, "0.9.9");
        assert_eq!(
            pending(&base).as_deref(),
            Some("1.0.0"),
            "other versions do not confirm"
        );
        confirm(&base, "1.0.0");
        assert_eq!(pending(&base), None);

        assert_eq!(go("1.1.0").unwrap(), "1.1.0");
        assert_eq!(
            fs::read_link(base.join("current")).unwrap(),
            Path::new("1.1.0")
        );
        assert_eq!(
            fs::read_link(base.join("previous")).unwrap(),
            Path::new("1.0.0")
        );
        confirm(&base, "1.1.0");
        assert_eq!(go("1.2.0").unwrap(), "1.2.0");
        assert_eq!(
            fs::read_link(base.join("previous")).unwrap(),
            Path::new("1.1.0")
        );
        assert!(!base.join("1.0.0").exists(), "older versions are pruned");
        assert!(base.join("1.1.0").is_dir());
        assert!(!base.join(".unpack").exists());
    }

    #[test]
    fn install_rejects_bad_signature_and_mismatch() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("app");
        let k = key();
        let vk = k.verifying_key();
        let b = good("1.0.0", "");
        let mut s = k.sign(&b).to_bytes();
        assert!(install(&base, &b, &s, &vk, None, None, None).is_ok());
        confirm(&base, "1.0.0");
        s[0] ^= 1;
        let e = install(&base, &b, &s, &vk, None, None, None).unwrap_err();
        assert!(e.contains("signature"));
        let s = k.sign(&b).to_bytes();
        assert!(install(&base, &b, &s, &vk, None, None, Some("9.9.9")).is_err());
        let b2 = targz(&[
            ("pi-matrix", b"x", 0o755, tar::EntryType::Regular),
            ("pi-matrix-fans", b"x", 0o755, tar::EntryType::Regular),
            (
                "manifest.json",
                br#"{"version":"2.0.0","min_os":"9.0.0"}"#,
                0o644,
                tar::EntryType::Regular,
            ),
        ]);
        let s2 = k.sign(&b2).to_bytes();
        let e = install(&base, &b2, &s2, &vk, Some("0.2.0"), None, None).unwrap_err();
        assert!(e.contains("OS update required"));
        assert_eq!(
            fs::read_link(base.join("current")).unwrap(),
            Path::new("1.0.0")
        );
        assert!(!base.join("2.0.0").exists());
    }

    #[test]
    fn verify_dir_accepts_install_and_rejects_tampering() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("app");
        let k = key();
        let vk = k.verifying_key();
        let b = good("1.0.0", "");
        install(
            &base,
            &b,
            &k.sign(&b).to_bytes(),
            &vk,
            Some("0.2.0"),
            None,
            None,
        )
        .unwrap();
        let dir = base.join("1.0.0");
        assert_eq!(
            verify_dir(&dir, &vk).unwrap().min_os.as_deref(),
            Some("0.2.0")
        );
        // other key
        let other = SigningKey::from_bytes(&[9u8; 32]).verifying_key();
        assert!(verify_dir(&dir, &other).is_err());
        // extra file
        fs::write(dir.join("evil"), "x").unwrap();
        assert!(verify_dir(&dir, &vk).is_err());
        fs::remove_file(dir.join("evil")).unwrap();
        assert!(verify_dir(&dir, &vk).is_ok());
        // modified binary
        fs::write(dir.join("pi-matrix"), "bin2").unwrap();
        assert!(verify_dir(&dir, &vk).is_err());
        fs::write(dir.join("pi-matrix"), "bin").unwrap();
        assert!(verify_dir(&dir, &vk).is_ok());
        // swapped stored bundle (valid signature, different content)
        let b2 = good("2.0.0", "");
        fs::write(dir.join(BUNDLE_FILE), &b2).unwrap();
        assert!(verify_dir(&dir, &vk).is_err());
    }

    #[test]
    fn min_os_is_required() {
        let m = Manifest {
            version: "1".into(),
            min_os: None,
            max_glibc: None,
        };
        assert!(check_manifest(&m, Some("0.5.0"), None).is_err());
        let m = Manifest {
            min_os: Some("0.5.0".into()),
            ..m
        };
        let e = check_manifest(&m, Some("0.4.0"), None).unwrap_err();
        assert!(e.starts_with("OS update required (needs os 0.5.0"), "{e}");
    }
}
