//! Image fetch for the Gallery: a small HTTP/1.0 client with the policy the unit needs.
//! - Only the Mosaic host and `images.allowed_hosts`.
//! - `https` unless every resolved address is private (LAN); loopback, link-local, unspecified,
//!   multicast and the unit's own addresses are refused. The checked address is the one
//!   connected to (no second lookup, so no DNS rebinding).
//! - Redirects are followed at most 3 times and every hop is checked again.
//! - 10 s for the whole fetch, 4 MiB while streaming, `Content-Type: image/*` and a magic
//!   sniff (PNG, JPEG, GIF). The bytes stay in RAM.
//!
//! The Bearer key goes only to the Mosaic host.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use thiserror::Error;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REDIRECTS: usize = 3;
const MAX_HEADERS: usize = 16 * 1024;

#[derive(Debug, Error, PartialEq, Eq, Clone)]
pub enum FetchError {
    #[error("host not allowed")]
    Host,
    #[error("https required")]
    Scheme,
    #[error("bad url")]
    Url,
    #[error("host does not resolve")]
    Resolve,
    #[error("address not allowed")]
    Address,
    #[error("too many or unsafe redirects")]
    Redirect,
    #[error("http status {0}")]
    Status(u16),
    #[error("not an image type")]
    Type,
    #[error("not a PNG, JPEG or GIF")]
    Format,
    #[error("too large")]
    TooLarge,
    #[error("timed out")]
    Timeout,
    #[error("bad response")]
    Protocol,
    #[error("connection failed")]
    Io,
}

/// A parsed `http(s)://host[:port]/target` (no userinfo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub tls: bool,
    /// Lower case, IPv6 without brackets.
    pub host: String,
    pub port: u16,
    /// Path and query, starting with `/`.
    pub target: String,
}

pub fn parse_url(s: &str) -> Result<Url, FetchError> {
    if s.len() > 2048 || s.bytes().any(|b| b <= 0x20 || b == 0x7f) {
        return Err(FetchError::Url);
    }
    let (tls, rest) = if let Some(r) = s.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = s.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(FetchError::Url);
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (auth, tail) = rest.split_at(end);
    if auth.is_empty() || auth.contains('@') || tail.contains('#') {
        return Err(FetchError::Url);
    }
    let (host, port) = match auth.strip_prefix('[') {
        Some(v6) => {
            let (h, p) = v6.split_once(']').ok_or(FetchError::Url)?;
            (h, p.strip_prefix(':'))
        }
        None => match auth.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (auth, None),
        },
    };
    let port = match port {
        Some(p) => p.parse::<u16>().map_err(|_| FetchError::Url)?,
        None if tls => 443,
        None => 80,
    };
    if host.is_empty() {
        return Err(FetchError::Url);
    }
    let target = match tail.as_bytes().first() {
        None => "/".to_string(),
        Some(b'?') => format!("/{tail}"),
        _ => tail.to_string(),
    };
    Ok(Url {
        tls,
        host: host.to_ascii_lowercase(),
        port,
        target,
    })
}

/// What the unit's address checks make of `ip`: `Ok(true)` private (LAN), `Ok(false)` public.
pub fn classify(ip: IpAddr, own: &[IpAddr], allow_loopback: bool) -> Result<bool, FetchError> {
    if own.contains(&ip) {
        return Err(FetchError::Address);
    }
    match ip {
        IpAddr::V4(a) => {
            if a.is_loopback() {
                return if allow_loopback {
                    Ok(true)
                } else {
                    Err(FetchError::Address)
                };
            }
            if a.is_unspecified()
                || a.is_link_local()
                || a.is_multicast()
                || a.is_broadcast()
                || a.octets()[0] == 0
            {
                return Err(FetchError::Address);
            }
            let o = a.octets();
            Ok(a.is_private() || (o[0] == 100 && (64..128).contains(&o[1])))
        }
        IpAddr::V6(a) => {
            if let Some(v4) = a.to_ipv4_mapped() {
                return classify(IpAddr::V4(v4), own, allow_loopback);
            }
            if a.is_loopback() {
                return if allow_loopback {
                    Ok(true)
                } else {
                    Err(FetchError::Address)
                };
            }
            let sg = a.segments();
            // Embedded IPv4: compatible (::a.b.c.d), NAT64 (64:ff9b::/96) and 6to4 (2002::/16).
            let v4 = |hi: u16, lo: u16| {
                Ipv4Addr::new((hi >> 8) as u8, hi as u8, (lo >> 8) as u8, lo as u8)
            };
            if sg[..6].iter().all(|x| *x == 0) && !a.is_unspecified() {
                return classify(IpAddr::V4(v4(sg[6], sg[7])), own, allow_loopback);
            }
            if sg[0] == 0x64 && sg[1] == 0xff9b && sg[2..6].iter().all(|x| *x == 0) {
                return classify(IpAddr::V4(v4(sg[6], sg[7])), own, allow_loopback);
            }
            if sg[0] == 0x2002 {
                return classify(IpAddr::V4(v4(sg[1], sg[2])), own, allow_loopback);
            }
            let seg = sg[0];
            if a.is_unspecified() || a.is_multicast() || (seg & 0xffc0) == 0xfe80 {
                return Err(FetchError::Address);
            }
            Ok((seg & 0xfe00) == 0xfc00)
        }
    }
}

/// The addresses of this unit's interfaces.
pub fn own_ips() -> Vec<IpAddr> {
    let mut out = Vec::new();
    // SAFETY: getifaddrs fills a list that is read only until freeifaddrs; every pointer is
    // checked for null and cast to the structure its `sa_family` names.
    unsafe {
        let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut head) != 0 {
            return out;
        }
        let mut p = head;
        while !p.is_null() {
            let a = &*p;
            if !a.ifa_addr.is_null() {
                match i32::from((*a.ifa_addr).sa_family) {
                    libc::AF_INET => {
                        let sa = &*(a.ifa_addr as *const libc::sockaddr_in);
                        out.push(IpAddr::V4(Ipv4Addr::from(u32::from_be(sa.sin_addr.s_addr))));
                    }
                    libc::AF_INET6 => {
                        let sa = &*(a.ifa_addr as *const libc::sockaddr_in6);
                        out.push(IpAddr::V6(Ipv6Addr::from(sa.sin6_addr.s6_addr)));
                    }
                    _ => {}
                }
            }
            p = a.ifa_next;
        }
        libc::freeifaddrs(head);
    }
    out
}

/// TLS with the system roots (ring, TLS 1.2 and 1.3).
pub fn tls_connector() -> TlsConnector {
    static CFG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    let cfg = CFG.get_or_init(|| {
        let mut roots = rustls::RootCertStore::empty();
        for c in rustls_native_certs::load_native_certs().certs {
            let _ = roots.add(c);
        }
        // `ring` is the only provider compiled in; rustls deprecates its ring provider for the
        // lack of post-quantum key exchange, which a LAN image fetch does not need.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        Arc::new(
            rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("ring supports the default TLS versions")
                .with_root_certificates(roots)
                .with_no_client_auth(),
        )
    });
    TlsConnector::from(cfg.clone())
}

/// Name lookup override (tests).
pub type Resolver = Arc<dyn Fn(&str) -> Vec<IpAddr> + Send + Sync>;

/// Fetch policy and client.
#[derive(Clone)]
pub struct Fetcher {
    /// Mosaic host (the only host that receives the key).
    base_host: String,
    allowed: Vec<String>,
    bearer: Option<String>,
    pub timeout: Duration,
    /// Tests only: lets a local server stand in for a LAN host.
    pub allow_loopback: bool,
    pub resolver: Option<Resolver>,
    pub own: Option<Vec<IpAddr>>,
}

impl Fetcher {
    pub fn new(base_host: &str, allowed: &[String], bearer: Option<String>) -> Self {
        let host = |h: &str| h.trim_matches(['[', ']']).to_ascii_lowercase();
        Self {
            base_host: host(base_host),
            allowed: allowed.iter().map(|h| host(h)).collect(),
            bearer,
            timeout: TIMEOUT,
            allow_loopback: false,
            resolver: None,
            own: None,
        }
    }

    fn host_ok(&self, h: &str) -> bool {
        h == self.base_host || self.allowed.iter().any(|a| a == h)
    }

    /// Resolves `host` once and checks every address; returns the one to connect to. Plain
    /// http needs a private address.
    pub async fn resolve(&self, host: &str, port: u16, tls: bool) -> Result<IpAddr, FetchError> {
        let ips: Vec<IpAddr> = if let Ok(ip) = host.parse::<IpAddr>() {
            vec![ip]
        } else if let Some(r) = &self.resolver {
            r(host)
        } else {
            tokio::net::lookup_host((host, port))
                .await
                .map_err(|_| FetchError::Resolve)?
                .map(|a| a.ip())
                .collect()
        };
        let first = *ips.first().ok_or(FetchError::Resolve)?;
        let own = self.own.clone().unwrap_or_else(own_ips);
        let mut private = true;
        for ip in &ips {
            private &= classify(*ip, &own, self.allow_loopback)?;
        }
        if !tls && !private {
            return Err(FetchError::Scheme);
        }
        Ok(first)
    }

    /// Fetches `url`, following at most three checked redirects.
    pub async fn fetch(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        tokio::time::timeout(self.timeout, self.run(url))
            .await
            .map_err(|_| FetchError::Timeout)?
    }

    async fn run(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        let mut u = parse_url(url)?;
        for hop in 0..=MAX_REDIRECTS {
            if !self.host_ok(&u.host) {
                return Err(if hop == 0 {
                    FetchError::Host
                } else {
                    FetchError::Redirect
                });
            }
            let ip = self.resolve(&u.host, u.port, u.tls).await?;
            let tcp = TcpStream::connect(SocketAddr::new(ip, u.port))
                .await
                .map_err(|_| FetchError::Io)?;
            let key = (u.host == self.base_host)
                .then_some(self.bearer.as_deref())
                .flatten();
            let req = request(&u, key);
            let resp = if u.tls {
                let name = rustls::pki_types::ServerName::try_from(u.host.clone())
                    .map_err(|_| FetchError::Url)?;
                let mut s = tls_connector()
                    .connect(name, tcp)
                    .await
                    .map_err(|_| FetchError::Io)?;
                exchange(&mut s, &req).await?
            } else {
                let mut s = tcp;
                exchange(&mut s, &req).await?
            };
            match resp.status {
                200 => {
                    let t = resp.content_type.as_deref().unwrap_or("");
                    if !t.trim().to_ascii_lowercase().starts_with("image/") {
                        return Err(FetchError::Type);
                    }
                    return match image::guess_format(&resp.body) {
                        Ok(
                            image::ImageFormat::Png
                            | image::ImageFormat::Jpeg
                            | image::ImageFormat::Gif,
                        ) => Ok(resp.body),
                        _ => Err(FetchError::Format),
                    };
                }
                301 | 302 | 303 | 307 | 308 => {
                    let loc = resp.location.ok_or(FetchError::Redirect)?;
                    let next = if loc.starts_with('/') && !loc.starts_with("//") {
                        let tail = if loc.len() > 2000 {
                            return Err(FetchError::Redirect);
                        } else {
                            loc
                        };
                        parse_url(&format!(
                            "{}://{}:{}{tail}",
                            if u.tls { "https" } else { "http" },
                            if u.host.contains(':') {
                                format!("[{}]", u.host)
                            } else {
                                u.host.clone()
                            },
                            u.port
                        ))
                    } else {
                        parse_url(&loc)
                    };
                    u = next.map_err(|_| FetchError::Redirect)?;
                }
                s => return Err(FetchError::Status(s)),
            }
        }
        Err(FetchError::Redirect)
    }
}

fn request(u: &Url, bearer: Option<&str>) -> Vec<u8> {
    let host = if u.host.contains(':') {
        format!("[{}]", u.host)
    } else {
        u.host.clone()
    };
    let default = if u.tls { 443 } else { 80 };
    let hdr_host = if u.port == default {
        host
    } else {
        format!("{host}:{}", u.port)
    };
    let mut r = format!(
        "GET {} HTTP/1.0\r\nHost: {hdr_host}\r\nUser-Agent: pi-matrix\r\nAccept: image/*\r\nAccept-Encoding: identity\r\nConnection: close\r\n",
        u.target
    );
    if let Some(k) = bearer {
        r.push_str(&format!("Authorization: Bearer {k}\r\n"));
    }
    r.push_str("\r\n");
    r.into_bytes()
}

struct Response {
    status: u16,
    content_type: Option<String>,
    location: Option<String>,
    body: Vec<u8>,
}

async fn exchange<S: AsyncRead + AsyncWrite + Unpin>(
    s: &mut S,
    req: &[u8],
) -> Result<Response, FetchError> {
    s.write_all(req).await.map_err(|_| FetchError::Io)?;
    let mut buf: Vec<u8> = Vec::with_capacity(8192);
    let mut chunk = [0u8; 16 * 1024];
    let end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > MAX_HEADERS {
            return Err(FetchError::Protocol);
        }
        let n = s.read(&mut chunk).await.map_err(|_| FetchError::Io)?;
        if n == 0 {
            return Err(FetchError::Protocol);
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = std::str::from_utf8(&buf[..end]).map_err(|_| FetchError::Protocol)?;
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| {
            let mut p = l.split(' ');
            p.next().filter(|v| v.starts_with("HTTP/1."))?;
            p.next()?.parse::<u16>().ok()
        })
        .ok_or(FetchError::Protocol)?;
    let (mut ct, mut loc, mut len) = (None, None, None);
    for l in lines {
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.to_ascii_lowercase().as_str() {
            "content-type" => ct = Some(v.to_string()),
            "location" => loc = Some(v.to_string()),
            "content-length" => len = v.parse::<usize>().ok(),
            "transfer-encoding" => return Err(FetchError::Protocol),
            "content-encoding" if !v.eq_ignore_ascii_case("identity") => {
                return Err(FetchError::Protocol)
            }
            _ => {}
        }
    }
    let mut body = buf.split_off(end + 4);
    if status != 200 {
        return Ok(Response {
            status,
            content_type: ct,
            location: loc,
            body: Vec::new(),
        });
    }
    if len.is_some_and(|l| l > MAX_BYTES) || body.len() > MAX_BYTES {
        return Err(FetchError::TooLarge);
    }
    loop {
        let n = s.read(&mut chunk).await.map_err(|_| FetchError::Io)?;
        if n == 0 {
            break;
        }
        if body.len() + n > MAX_BYTES {
            return Err(FetchError::TooLarge);
        }
        body.extend_from_slice(&chunk[..n]);
    }
    if len.is_some_and(|l| l != body.len()) {
        return Err(FetchError::Protocol);
    }
    Ok(Response {
        status,
        content_type: ct,
        location: loc,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tokio::net::TcpListener;

    const LO: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    fn png() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(8, 8, image::Rgb([9, 99, 199]));
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    fn resp(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
        let mut r = format!("HTTP/1.0 {status}\r\n{headers}\r\n").into_bytes();
        r.extend_from_slice(body);
        r
    }

    /// Serves `replies` to successive connections; returns the port and the requests seen.
    async fn serve(replies: Vec<Vec<u8>>) -> (u16, Arc<Mutex<Vec<String>>>) {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        tokio::spawn(async move {
            for r in replies {
                let Ok((mut c, _)) = l.accept().await else {
                    return;
                };
                let mut b = vec![0u8; 4096];
                let n = c.read(&mut b).await.unwrap_or(0);
                s2.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&b[..n]).into());
                if r.is_empty() {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                    continue;
                }
                let _ = c.write_all(&r).await;
                let _ = c.shutdown().await;
            }
        });
        (port, seen)
    }

    fn fetcher(allowed: &[&str], key: Option<&str>) -> Fetcher {
        let a: Vec<String> = allowed.iter().map(|s| s.to_string()).collect();
        let mut f = Fetcher::new("mosaic.invalid", &a, key.map(Into::into));
        f.allow_loopback = true;
        f.own = Some(vec![]);
        f.resolver = Some(Arc::new(|_| vec![LO]));
        f
    }

    fn ok(ct: &str, body: &[u8]) -> Vec<u8> {
        resp("200 OK", &format!("Content-Type: {ct}\r\n"), body)
    }

    #[tokio::test]
    async fn fetches_an_image_and_sends_the_key_to_the_base_host_only() {
        let (port, seen) = serve(vec![ok("image/png", &png()), ok("image/png", &png())]).await;
        let f = fetcher(&["cdn.invalid"], Some("sk_secret"));
        let b = f
            .fetch(&format!("http://mosaic.invalid:{port}/a.png"))
            .await
            .unwrap();
        assert_eq!(b, png());
        f.fetch(&format!("http://cdn.invalid:{port}/b.png"))
            .await
            .unwrap();
        let s = seen.lock().unwrap();
        assert!(s[0].contains("Authorization: Bearer sk_secret"), "{}", s[0]);
        assert!(!s[1].contains("Authorization"), "{}", s[1]);
        assert!(s[0].starts_with("GET /a.png HTTP/1.0"));
    }

    #[tokio::test]
    async fn policy_table() {
        let f = fetcher(
            &[
                "127.0.0.1",
                "169.254.1.1",
                "0.0.0.0",
                "224.0.0.1",
                "::1",
                "192.0.2.1",
            ],
            None,
        );
        let strict = |mut x: Fetcher| {
            x.allow_loopback = false;
            x
        };
        // Off host: before any connection.
        assert_eq!(
            f.fetch("http://other.invalid/x.png").await,
            Err(FetchError::Host)
        );
        assert_eq!(
            f.fetch("ftp://mosaic.invalid/x").await,
            Err(FetchError::Url)
        );
        assert_eq!(
            f.fetch("http://u@mosaic.invalid/x").await,
            Err(FetchError::Url)
        );
        // Plain http to a public address (TEST-NET-1).
        assert_eq!(
            f.fetch("http://192.0.2.1/x.png").await,
            Err(FetchError::Scheme)
        );
        // Unsafe addresses, even when listed.
        let s = strict(f.clone());
        for u in [
            "http://127.0.0.1:9/x",
            "https://127.0.0.1/x",
            "http://169.254.1.1/x",
            "http://0.0.0.0/x",
            "http://224.0.0.1/x",
            "http://[::1]:9/x",
        ] {
            assert_eq!(s.fetch(u).await, Err(FetchError::Address), "{u}");
        }
        // The unit's own address.
        let mut o = f.clone();
        o.own = Some(vec!["192.0.2.1".parse().unwrap()]);
        assert_eq!(
            o.fetch("https://192.0.2.1/x").await,
            Err(FetchError::Address)
        );
    }

    #[test]
    fn classify_ranges() {
        let c = |s: &str| classify(s.parse().unwrap(), &[], false);
        assert_eq!(c("10.1.2.3"), Ok(true));
        assert_eq!(c("192.168.0.9"), Ok(true));
        assert_eq!(c("100.64.0.1"), Ok(true));
        assert_eq!(c("fd00::1"), Ok(true));
        assert_eq!(c("198.51.100.7"), Ok(false));
        assert_eq!(c("2001:db8::1"), Ok(false));
        assert_eq!(c("::ffff:127.0.0.1"), Err(FetchError::Address));
        assert_eq!(c("fe80::1"), Err(FetchError::Address));
        // Embedded IPv4 is unwrapped and judged as IPv4.
        assert_eq!(c("::7f00:1"), Err(FetchError::Address));
        assert_eq!(c("::a9fe:1"), Err(FetchError::Address));
        assert_eq!(c("64:ff9b::7f00:1"), Err(FetchError::Address));
        assert_eq!(c("2002:7f00:1::"), Err(FetchError::Address));
        assert_eq!(c("2002:a9fe:101::1"), Err(FetchError::Address));
        assert_eq!(c("64:ff9b::a00:1"), Ok(true));
        assert_eq!(c("2002:c633:6407::"), Ok(false));
        assert_eq!(c("::0a00:1"), Ok(true));
        assert_eq!(c("255.255.255.255"), Err(FetchError::Address));
    }

    #[tokio::test]
    async fn redirects_are_rechecked_and_bounded() {
        let to = |l: &str| resp("302 Found", &format!("Location: {l}\r\n"), b"");
        let (port, _) = serve(vec![to("http://evil.invalid/x.png")]).await;
        let f = fetcher(&[], None);
        assert_eq!(
            f.fetch(&format!("http://mosaic.invalid:{port}/a")).await,
            Err(FetchError::Redirect)
        );
        let (port, _) = serve(vec![to("/b"), ok("image/png", &png())]).await;
        assert!(f
            .fetch(&format!("http://mosaic.invalid:{port}/a"))
            .await
            .is_ok());
        let (port, _) = serve((0..5).map(|_| to("/loop")).collect()).await;
        assert_eq!(
            f.fetch(&format!("http://mosaic.invalid:{port}/a")).await,
            Err(FetchError::Redirect)
        );
        let (port, _) = serve(vec![to("//evil.invalid/x")]).await;
        assert_eq!(
            f.fetch(&format!("http://mosaic.invalid:{port}/a")).await,
            Err(FetchError::Redirect)
        );
    }

    #[tokio::test]
    async fn size_type_status_and_timeout() {
        let f = fetcher(&[], None);
        let url = |p: u16| format!("http://mosaic.invalid:{p}/a");
        let big = vec![0x89u8; MAX_BYTES + 1];
        let (p, _) = serve(vec![ok("image/png", &big)]).await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::TooLarge));
        let (p, _) = serve(vec![resp(
            "200 OK",
            &format!(
                "Content-Type: image/png\r\nContent-Length: {}\r\n",
                MAX_BYTES + 1
            ),
            b"",
        )])
        .await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::TooLarge));
        let (p, _) = serve(vec![ok("text/html", &png())]).await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::Type));
        let (p, _) = serve(vec![ok("image/png", b"<html>not an image</html>")]).await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::Format));
        let (p, _) = serve(vec![resp("404 Not Found", "", b"")]).await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::Status(404)));
        let (p, _) = serve(vec![resp(
            "200 OK",
            "Transfer-Encoding: chunked\r\nContent-Type: image/png\r\n",
            b"",
        )])
        .await;
        assert_eq!(f.fetch(&url(p)).await, Err(FetchError::Protocol));
        let (p, _) = serve(vec![Vec::new()]).await;
        let mut slow = f.clone();
        slow.timeout = Duration::from_millis(300);
        assert_eq!(slow.fetch(&url(p)).await, Err(FetchError::Timeout));
    }

    #[test]
    fn urls() {
        let u = parse_url("https://Mosaic.Invalid:8443/api/image/x?a=1").unwrap();
        assert_eq!(
            (u.tls, u.host.as_str(), u.port, u.target.as_str()),
            (true, "mosaic.invalid", 8443, "/api/image/x?a=1")
        );
        assert_eq!(parse_url("http://[::1]:81").unwrap().host, "::1");
        assert_eq!(parse_url("http://h?q=1").unwrap().target, "/?q=1");
        assert!(parse_url("http://h/a b").is_err());
    }
}
