//! The unit's HTTPS certificate: loaded from `<data>/tls/{fullchain,privkey}.pem`, replaced at
//! runtime (hot-swapped for new handshakes), or generated self-signed when there is none.

use arc_swap::ArcSwap;
use rustls::crypto::ring::sign::any_supported_type;
use rustls::pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};
use utoipa::ToSchema;
use x509_parser::extensions::GeneralName;

const CHAIN: &str = "fullchain.pem";
const KEY: &str = "privkey.pem";
const MARK: &str = "self-signed.json";
/// Largest accepted `fullchain` + `key` request (bytes).
pub const MAX_BODY: usize = 64 * 1024;
const MAX_CHAIN: usize = 10;

/// Public facts about the certificate in use.
#[derive(Serialize, ToSchema, Clone, Debug, PartialEq, Eq)]
pub struct TlsInfo {
    /// SHA-256 of the leaf certificate (DER), lowercase hex.
    pub fingerprint_sha256: String,
    /// End of validity, RFC 3339 (UTC).
    pub not_after: String,
    /// DNS names and IP addresses the leaf certificate covers.
    pub names: Vec<String>,
    /// True while the certificate is the one the unit made itself.
    pub self_signed: bool,
    pub issuer: String,
}

#[derive(Serialize, Deserialize)]
struct Marker {
    hostname: String,
}

/// Why a replacement was refused (always a 422 for the caller).
#[derive(Debug, PartialEq, Eq)]
pub enum TlsError {
    Invalid(&'static str, String),
    Io(String),
}

impl TlsError {
    fn bad(field: &'static str, msg: impl Into<String>) -> Self {
        TlsError::Invalid(field, msg.into())
    }
}

impl From<io::Error> for TlsError {
    fn from(e: io::Error) -> Self {
        TlsError::Io(e.to_string())
    }
}

struct Loaded {
    key: Arc<CertifiedKey>,
    info: TlsInfo,
    chain_pem: String,
}

/// Hot-swappable certificate; also the rustls certificate resolver.
pub struct TlsStore {
    dir: PathBuf,
    cur: ArcSwap<Loaded>,
    write: Mutex<()>,
}

impl std::fmt::Debug for TlsStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TlsStore")
    }
}

impl ResolvesServerCert for TlsStore {
    fn resolve(&self, _: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        Some(self.cur.load().key.clone())
    }
}

/// `*.example.com` covers `a.example.com` only; names compare lowercase.
fn name_covers(san: &str, host: &str) -> bool {
    match san.strip_prefix("*.") {
        Some(rest) => host
            .split_once('.')
            .is_some_and(|(label, r)| !label.is_empty() && r == rest),
        None => san == host,
    }
}

/// True if any of `names` (as listed in `TlsInfo`) covers `host`.
pub fn covers(names: &[String], host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    match host.parse::<IpAddr>() {
        Ok(ip) => names.iter().any(|n| n.parse::<IpAddr>() == Ok(ip)),
        Err(_) => names
            .iter()
            .any(|n| n.parse::<IpAddr>().is_err() && name_covers(&n.to_ascii_lowercase(), &host)),
    }
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn parse(chain_pem: &str, key_pem: &str, strict: bool) -> Result<Loaded, TlsError> {
    let ders: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(chain_pem.as_bytes())
        .collect::<Result<_, _>>()
        .map_err(|e| TlsError::bad("fullchain", format!("not valid PEM: {e}")))?;
    if ders.is_empty() {
        return Err(TlsError::bad("fullchain", "no certificate found"));
    }
    if ders.len() > MAX_CHAIN {
        return Err(TlsError::bad("fullchain", "more than 10 certificates"));
    }
    for d in &ders {
        x509_parser::parse_x509_certificate(d)
            .map_err(|_| TlsError::bad("fullchain", "not a valid X.509 certificate"))?;
    }
    let (_, leaf) = x509_parser::parse_x509_certificate(&ders[0])
        .map_err(|_| TlsError::bad("fullchain", "not a valid X.509 certificate"))?;
    let key_der = PrivateKeyDer::from_pem_slice(key_pem.as_bytes())
        .map_err(|_| TlsError::bad("key", "no private key found"))?;
    let signing = any_supported_type(&key_der)
        .map_err(|_| TlsError::bad("key", "unsupported or invalid private key"))?;
    let ck = CertifiedKey::new(ders.clone(), signing);
    ck.keys_match()
        .map_err(|_| TlsError::bad("key", "does not match the first certificate"))?;
    let mut names = Vec::new();
    if let Ok(Some(san)) = leaf.subject_alternative_name() {
        for g in &san.value.general_names {
            match g {
                GeneralName::DNSName(n) => names.push(n.to_ascii_lowercase()),
                GeneralName::IPAddress(b) => {
                    if let Ok(a) = <[u8; 4]>::try_from(*b) {
                        names.push(IpAddr::from(a).to_string());
                    } else if let Ok(a) = <[u8; 16]>::try_from(*b) {
                        names.push(IpAddr::from(a).to_string());
                    }
                }
                _ => {}
            }
        }
    }
    let not_after = leaf.validity().not_after;
    let rfc = not_after
        .to_datetime()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    let info = TlsInfo {
        fingerprint_sha256: hex::encode(Sha256::digest(&ders[0])),
        not_after: rfc,
        names,
        self_signed: false,
        issuer: leaf.issuer().to_string(),
    };
    if strict && not_after.timestamp() < now_unix() {
        return Err(TlsError::bad("fullchain", "certificate has expired"));
    }
    Ok(Loaded {
        key: Arc::new(ck),
        info,
        chain_pem: chain_pem.to_string(),
    })
}

/// What is already on disk: an expired certificate still serves.
fn load_disk(dir: &Path) -> Option<Loaded> {
    let chain = fs::read_to_string(dir.join(CHAIN)).ok()?;
    let key = fs::read_to_string(dir.join(KEY)).ok()?;
    parse(&chain, &key, false).ok()
}

/// Fresh self-signed certificate and key (PEM) for `hostname`, `hostname.local` and `ips`.
pub fn generate_self_signed(hostname: &str, ips: &[IpAddr]) -> Result<(String, String), String> {
    let mut sans = vec![
        format!("{hostname}.local"),
        hostname.to_string(),
        "localhost".to_string(),
    ];
    sans.extend(ips.iter().map(IpAddr::to_string));
    let mut p = rcgen::CertificateParams::new(sans).map_err(|e| e.to_string())?;
    let mut dn = rcgen::DistinguishedName::new();
    dn.push(rcgen::DnType::CommonName, format!("{hostname}.local"));
    dn.push(rcgen::DnType::OrganizationName, "pi-matrix");
    p.distinguished_name = dn;
    p.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
    p.key_usages = vec![rcgen::KeyUsagePurpose::DigitalSignature];
    let now = time::OffsetDateTime::now_utc();
    p.not_before = now - time::Duration::days(1);
    p.not_after = now + time::Duration::days(3650);
    let key = rcgen::KeyPair::generate().map_err(|e| e.to_string())?;
    let cert = p.self_signed(&key).map_err(|e| e.to_string())?;
    Ok((cert.pem(), key.serialize_pem()))
}

/// Own addresses worth putting in a self-signed certificate.
pub fn usable_ips(all: Vec<IpAddr>) -> Vec<IpAddr> {
    all.into_iter()
        .filter(|ip| match ip {
            IpAddr::V4(a) => !a.is_loopback() && !a.is_link_local() && !a.is_unspecified(),
            IpAddr::V6(a) => {
                !a.is_loopback() && !a.is_unspecified() && (a.segments()[0] & 0xffc0) != 0xfe80
            }
        })
        .collect()
}

fn write_private(dir: &Path, name: &str, data: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = dir.join(format!("{name}.tmp"));
    let _ = fs::remove_file(&tmp);
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(tmp)
}

impl TlsStore {
    /// Opens `<data>/tls`, creating the directory (0700). Uses what is on disk if it is a
    /// usable pair; otherwise (or for a self-signed one made for another hostname) generates
    /// a self-signed certificate.
    pub fn open(data: &Path, hostname: &str, ips: &[IpAddr]) -> io::Result<TlsStore> {
        use std::os::unix::fs::DirBuilderExt;
        let dir = data.join("tls");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        let mark = marker_host(&dir);
        let loaded = load_disk(&dir)
            .filter(|_| mark.as_deref().is_none_or(|h| h == hostname))
            .map(|mut l| {
                l.info.self_signed = mark.is_some();
                l
            });
        let store = match loaded {
            Some(l) => TlsStore {
                dir,
                cur: ArcSwap::from_pointee(l),
                write: Mutex::new(()),
            },
            None => {
                let l = make_self_signed(&dir, hostname, ips)?;
                TlsStore {
                    dir,
                    cur: ArcSwap::from_pointee(l),
                    write: Mutex::new(()),
                }
            }
        };
        Ok(store)
    }

    /// Not persisted anywhere (when `<data>/tls` cannot be used); replacing it fails.
    pub fn in_memory(hostname: &str, ips: &[IpAddr]) -> TlsStore {
        let (c, k) = generate_self_signed(hostname, &usable_ips(ips.to_vec()))
            .expect("self-signed certificate");
        let mut l = parse(&c, &k, true).expect("generated certificate parses");
        l.info.self_signed = true;
        TlsStore {
            dir: PathBuf::from("/nonexistent/tls"),
            cur: ArcSwap::from_pointee(l),
            write: Mutex::new(()),
        }
    }

    pub fn info(&self) -> TlsInfo {
        self.cur.load().info.clone()
    }

    /// The certificate chain in use, PEM (public).
    pub fn chain_pem(&self) -> String {
        self.cur.load().chain_pem.clone()
    }

    /// For a self-signed certificate made for another hostname: regenerate. True if it did.
    pub fn ensure_hostname(&self, hostname: &str, ips: &[IpAddr]) -> io::Result<bool> {
        let _g = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        match marker_host(&self.dir) {
            Some(h) if h != hostname => {
                let l = make_self_signed(&self.dir, hostname, ips)?;
                self.cur.store(Arc::new(l));
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Back to a freshly generated self-signed certificate.
    pub fn reset_self_signed(&self, hostname: &str, ips: &[IpAddr]) -> io::Result<TlsInfo> {
        let _g = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let l = make_self_signed(&self.dir, hostname, ips)?;
        let info = l.info.clone();
        self.cur.store(Arc::new(l));
        Ok(info)
    }

    /// Validates and installs a certificate. At least one of `candidates` (host names the unit
    /// answers to) must be covered by it. Nothing changes on failure.
    pub fn install(
        &self,
        chain_pem: &str,
        key_pem: &str,
        candidates: &[String],
    ) -> Result<TlsInfo, TlsError> {
        let l = parse(chain_pem, key_pem, true)?;
        if !candidates.iter().any(|h| covers(&l.info.names, h)) {
            return Err(TlsError::bad(
                "fullchain",
                format!(
                    "certificate covers none of this unit's names ({})",
                    candidates.join(", ")
                ),
            ));
        }
        let _g = self.write.lock().unwrap_or_else(PoisonError::into_inner);
        let nl = |s: &str| format!("{}\n", s.trim_end());
        let (ct, kt) = (
            write_private(&self.dir, CHAIN, nl(chain_pem).as_bytes())?,
            write_private(&self.dir, KEY, nl(key_pem).as_bytes())?,
        );
        let _ = fs::remove_file(self.dir.join(MARK));
        fs::rename(&ct, self.dir.join(CHAIN))?;
        fs::rename(&kt, self.dir.join(KEY))?;
        fs::File::open(&self.dir)?.sync_all()?;
        let info = l.info.clone();
        self.cur.store(Arc::new(l));
        Ok(info)
    }
}

fn marker_host(dir: &Path) -> Option<String> {
    let b = fs::read(dir.join(MARK)).ok()?;
    serde_json::from_slice::<Marker>(&b)
        .ok()
        .map(|m| m.hostname)
}

fn make_self_signed(dir: &Path, hostname: &str, ips: &[IpAddr]) -> io::Result<Loaded> {
    let (cert, key) =
        generate_self_signed(hostname, &usable_ips(ips.to_vec())).map_err(io::Error::other)?;
    let mut l = parse(&cert, &key, true).map_err(|e| io::Error::other(format!("{e:?}")))?;
    let _ = fs::remove_file(dir.join(MARK));
    let (ct, kt) = (
        write_private(dir, CHAIN, cert.as_bytes())?,
        write_private(dir, KEY, key.as_bytes())?,
    );
    fs::rename(&ct, dir.join(CHAIN))?;
    fs::rename(&kt, dir.join(KEY))?;
    let m = write_private(
        dir,
        MARK,
        &serde_json::to_vec(&Marker {
            hostname: hostname.into(),
        })
        .map_err(io::Error::other)?,
    )?;
    fs::rename(&m, dir.join(MARK))?;
    fs::File::open(dir)?.sync_all()?;
    l.info.self_signed = true;
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ips() -> Vec<IpAddr> {
        vec!["192.168.1.5".parse().unwrap(), "127.0.0.1".parse().unwrap()]
    }

    #[test]
    fn first_open_generates_private_self_signed() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let s = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        let i = s.info();
        assert!(i.self_signed);
        for n in ["lyssa.local", "lyssa", "192.168.1.5"] {
            assert!(covers(&i.names, n), "{n}");
        }
        assert!(!covers(&i.names, "127.0.0.1") || i.names.iter().any(|n| n == "localhost"));
        let mode = |f: &str| {
            fs::metadata(d.path().join("tls").join(f))
                .unwrap()
                .permissions()
                .mode()
                & 0o777
        };
        assert_eq!((mode(""), mode(CHAIN), mode(KEY)), (0o700, 0o600, 0o600));
        // Same files and fingerprint on the next start.
        let again = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        assert_eq!(again.info(), i);
    }

    #[test]
    fn self_signed_follows_hostname_but_installed_does_not() {
        let d = tempfile::tempdir().unwrap();
        let s = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        let first = s.info().fingerprint_sha256;
        assert!(!s.ensure_hostname("lyssa", &ips()).unwrap());
        assert!(s.ensure_hostname("nova", &ips()).unwrap());
        assert_ne!(s.info().fingerprint_sha256, first);
        assert!(covers(&s.info().names, "nova.local"));
        // Restart under a new hostname regenerates too.
        let s2 = TlsStore::open(d.path(), "luna", &ips()).unwrap();
        assert!(covers(&s2.info().names, "luna.local"));
        // An installed certificate is left alone.
        let (c, k) = generate_self_signed("luna", &[]).unwrap();
        s2.install(&c, &k, &["luna".into()]).unwrap();
        assert!(!s2.info().self_signed);
        assert!(!s2.ensure_hostname("other", &ips()).unwrap());
        let s3 = TlsStore::open(d.path(), "other", &ips()).unwrap();
        assert_eq!(s3.info().fingerprint_sha256, s2.info().fingerprint_sha256);
    }

    #[test]
    fn broken_files_are_replaced() {
        let d = tempfile::tempdir().unwrap();
        let s = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        let fp = s.info().fingerprint_sha256;
        // Key of another certificate: a torn replacement.
        let (_, k2) = generate_self_signed("lyssa", &[]).unwrap();
        fs::write(d.path().join("tls").join(KEY), k2).unwrap();
        let s = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        assert_ne!(s.info().fingerprint_sha256, fp);
        assert!(s.info().self_signed);
    }

    #[test]
    fn install_checks_everything_and_keeps_the_old_cert_on_failure() {
        let d = tempfile::tempdir().unwrap();
        let s = TlsStore::open(d.path(), "lyssa", &ips()).unwrap();
        let before = s.info();
        let (c, k) = generate_self_signed("lyssa", &[]).unwrap();
        let (_, other) = generate_self_signed("lyssa", &[]).unwrap();
        let (far, fark) = generate_self_signed("far.example.com", &[]).unwrap();
        let names = ["lyssa".to_string()];
        let err = |r: Result<TlsInfo, TlsError>| match r {
            Err(TlsError::Invalid(f, _)) => f,
            o => panic!("{o:?}"),
        };
        assert_eq!(err(s.install("", &k, &names)), "fullchain");
        assert_eq!(err(s.install(&c, "", &names)), "key");
        assert_eq!(err(s.install(&c, &other, &names)), "key");
        assert_eq!(err(s.install(&far, &fark, &names)), "fullchain");
        assert_eq!(s.info(), before);
        assert_eq!(
            TlsStore::open(d.path(), "lyssa", &ips()).unwrap().info(),
            before
        );
        assert!(s.install(&c, &k, &names).is_ok());
    }

    #[test]
    fn wildcard_and_ip_matching() {
        let n = vec!["*.example.com".to_string(), "10.0.0.5".to_string()];
        assert!(covers(&n, "a.example.com") && covers(&n, "A.Example.com"));
        assert!(!covers(&n, "example.com") && !covers(&n, "a.b.example.com"));
        assert!(covers(&n, "10.0.0.5") && !covers(&n, "10.0.0.6"));
        assert!(!covers(&["10.0.0.5".to_string()], "10.0.0.5.example.com"));
    }
}
