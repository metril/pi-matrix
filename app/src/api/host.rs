//! Host-header allowlist against DNS rebinding: the unit's hostname, `*.local`, `localhost`,
//! and the IP literals of its own interfaces. Anything else gets 421. Skipped while the
//! setup hotspot is up (captive-portal probes use arbitrary names). Extra names can be added
//! with `PI_MATRIX_ALLOWED_HOSTS` (comma separated) or the `network.allowed_hosts` setting,
//! e.g. for a reverse proxy. `<hostname>.<d>` is allowed for each DNS search domain `d` the
//! network handed out (read from files, no commands).

use super::{ApiError, Shared};
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const IP_TTL: Duration = Duration::from_secs(30);

/// Host part of a `Host` header value (port and IPv6 brackets removed), lowercased.
pub(crate) fn host_of(v: &str) -> String {
    let v = v.trim();
    let h = if let Some(r) = v.strip_prefix('[') {
        r.split(']').next().unwrap_or("")
    } else {
        v.rsplit_once(':').map_or(v, |(h, port)| {
            if port.bytes().all(|b| b.is_ascii_digit()) {
                h
            } else {
                v
            }
        })
    };
    h.trim_end_matches('.').to_ascii_lowercase()
}

pub(crate) fn allowed(
    host: &str,
    hostname: &str,
    extra: &[String],
    own: &[IpAddr],
    search: &[String],
) -> bool {
    if host.is_empty() {
        return false;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return ip.is_loopback() || own.contains(&ip);
    }
    host == "localhost"
        || host == hostname
        || search.iter().any(|d| {
            host.strip_prefix(hostname)
                .and_then(|r| r.strip_prefix('.'))
                == Some(d.as_str())
        })
        || host.ends_with(".local")
        || extra.iter().any(|e| e == host)
}

fn interface_ips() -> Vec<IpAddr> {
    let mut out = Vec::new();
    let mut ifa: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills a list we free with freeifaddrs; entries are only read.
    unsafe {
        if libc::getifaddrs(&mut ifa) != 0 {
            return out;
        }
        let mut p = ifa;
        while !p.is_null() {
            let a = (*p).ifa_addr;
            if !a.is_null() {
                match i32::from((*a).sa_family) {
                    libc::AF_INET => {
                        let s = &*(a as *const libc::sockaddr_in);
                        out.push(IpAddr::from(s.sin_addr.s_addr.to_ne_bytes()));
                    }
                    libc::AF_INET6 => {
                        let s = &*(a as *const libc::sockaddr_in6);
                        out.push(IpAddr::from(s.sin6_addr.s6_addr));
                    }
                    _ => {}
                }
            }
            p = (*p).ifa_next;
        }
        libc::freeifaddrs(ifa);
    }
    out
}

/// Search domains from `search`/`domain` lines of a resolv.conf.
pub(crate) fn parse_search(resolv: &str) -> Vec<String> {
    resolv
        .lines()
        .filter_map(|l| {
            let l = l.trim();
            l.strip_prefix("search ")
                .or_else(|| l.strip_prefix("domain "))
        })
        .flat_map(str::split_whitespace)
        .map(|d| d.trim_end_matches('.').to_ascii_lowercase())
        .filter(|d| !d.is_empty() && crate::models::valid_host(d))
        .collect()
}

/// `DOMAINS=` of a systemd-networkd link file; `~` entries only route queries.
pub(crate) fn parse_link_domains(link: &str) -> Vec<String> {
    link.lines()
        .filter_map(|l| l.strip_prefix("DOMAINS="))
        .flat_map(str::split_whitespace)
        .filter(|d| !d.starts_with('~'))
        .map(|d| d.trim_end_matches('.').to_ascii_lowercase())
        .filter(|d| crate::models::valid_host(d))
        .collect()
}

fn search_domains() -> Vec<String> {
    let resolv = std::env::var("PI_MATRIX_RESOLV")
        .unwrap_or_else(|_| "/run/systemd/resolve/resolv.conf".into());
    let mut out = std::fs::read_to_string(resolv)
        .map(|s| parse_search(&s))
        .unwrap_or_default();
    if out.is_empty() {
        if let Ok(rd) = std::fs::read_dir("/run/systemd/netif/links") {
            for e in rd.flatten() {
                if let Ok(s) = std::fs::read_to_string(e.path()) {
                    out.extend(parse_link_domains(&s));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[derive(Default)]
pub(crate) struct OwnIps(Mutex<Option<Cached>>);

type Cached = (Instant, Vec<IpAddr>, Vec<String>);

impl OwnIps {
    /// Own addresses and search domains, refreshed at most every `IP_TTL`.
    fn get(&self) -> (Vec<IpAddr>, Vec<String>) {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match &*g {
            Some((t, v, d)) if t.elapsed() < IP_TTL => (v.clone(), d.clone()),
            _ => {
                let (v, d) = (interface_ips(), search_domains());
                *g = Some((Instant::now(), v.clone(), d.clone()));
                (v, d)
            }
        }
    }
}

pub(crate) async fn check(State(c): State<Shared>, req: Request, next: Next) -> Response {
    if let Some(h) = req.headers().get(header::HOST) {
        if !c.setup.active() {
            let host = host_of(h.to_str().unwrap_or(""));
            let c2 = c.clone();
            let ok = tokio::task::spawn_blocking(move || {
                let name = crate::system::current_hostname(&c2.cfg.os);
                let (ips, search) = c2.own_ips.get();
                let mut extra = c2.extra_hosts.clone();
                extra.extend(
                    c2.state
                        .settings
                        .get_arc()
                        .network
                        .allowed_hosts
                        .iter()
                        .cloned(),
                );
                allowed(&host, &name, &extra, &ips, &search)
            })
            .await
            .unwrap_or(false);
            if !ok {
                return ApiError::StatusMsg(StatusCode::MISDIRECTED_REQUEST, "unknown host".into())
                    .into_response();
            }
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_host_values() {
        assert_eq!(host_of("Lyssa.local:8080"), "lyssa.local");
        assert_eq!(host_of("192.168.1.5:8080"), "192.168.1.5");
        assert_eq!(host_of("[fe80::1]:8080"), "fe80::1");
        assert_eq!(host_of("[::1]"), "::1");
        assert_eq!(host_of("evil.example."), "evil.example");
    }

    #[test]
    fn allowlist() {
        let own: Vec<IpAddr> = vec!["192.168.1.5".parse().unwrap()];
        let search = vec!["example.net".to_string()];
        let ok = |h: &str| allowed(h, "lyssa", &["matrix.lan".into()], &own, &search);
        assert!(ok("lyssa") && ok("lyssa.local") && ok("other.local") && ok("localhost"));
        assert!(ok("192.168.1.5") && ok("127.0.0.1") && ok("::1") && ok("matrix.lan"));
        assert!(ok("lyssa.example.net"), "hostname + search domain");
        assert!(!ok("lyssa.attacker.com") && !ok("evil.example.net"));
        assert!(!ok("notlyssa.example.net") && !ok("x.lyssa.example.net"));
        assert!(!ok("evil.example") && !ok("192.168.1.6") && !ok(""));
    }

    #[test]
    fn search_domains_parse() {
        let r = "# x\nnameserver 1.1.1.1\nsearch Example.NET. lan\n";
        assert_eq!(parse_search(r), ["example.net", "lan"]);
        assert!(parse_search("nameserver 1.1.1.1\n").is_empty());
        assert_eq!(
            parse_link_domains("DOMAINS=~. corp.example\nX=1\n"),
            ["corp.example"]
        );
    }
}
