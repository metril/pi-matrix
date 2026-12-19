//! Host-header allowlist against DNS rebinding: the unit's hostname, `*.local`, `localhost`,
//! and the IP literals of its own interfaces. Anything else gets 421. Skipped while the
//! setup hotspot is up (captive-portal probes use arbitrary names). Extra names can be added
//! with `PI_MATRIX_ALLOWED_HOSTS` (comma separated), e.g. for a reverse proxy.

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

pub(crate) fn allowed(host: &str, hostname: &str, extra: &[String], own: &[IpAddr]) -> bool {
    if host.is_empty() {
        return false;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return ip.is_loopback() || own.contains(&ip);
    }
    host == "localhost"
        || host == hostname
        || host
            .split('.')
            .next()
            .is_some_and(|l| l == hostname.to_ascii_lowercase())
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

#[derive(Default)]
pub(crate) struct OwnIps(Mutex<Option<(Instant, Vec<IpAddr>)>>);

impl OwnIps {
    fn get(&self) -> Vec<IpAddr> {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match &*g {
            Some((t, v)) if t.elapsed() < IP_TTL => v.clone(),
            _ => {
                let v = interface_ips();
                *g = Some((Instant::now(), v.clone()));
                v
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
                allowed(&host, &name, &c2.extra_hosts, &c2.own_ips.get())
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
        let ok = |h: &str| allowed(h, "lyssa", &["matrix.lan".into()], &own);
        assert!(ok("lyssa") && ok("lyssa.local") && ok("other.local") && ok("localhost"));
        assert!(ok("192.168.1.5") && ok("127.0.0.1") && ok("::1") && ok("matrix.lan"));
        assert!(
            !ok("evil.example")
                && !ok("192.168.1.6")
                && !ok("")
                && ok("Lyssa.example.net".to_ascii_lowercase().as_str())
                && !ok("notlyssa.example.net")
        );
    }
}
