mod common;
use axum::extract::ConnectInfo;
use common::{start, Srv};
use pi_matrix::api::LocalAddr;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

fn cert(sans: &[&str], valid_days: i64) -> (String, String) {
    let mut p =
        rcgen::CertificateParams::new(sans.iter().map(|s| s.to_string()).collect::<Vec<_>>())
            .unwrap();
    let now = time::OffsetDateTime::now_utc();
    p.not_before = now - time::Duration::days(30);
    p.not_after = now + time::Duration::days(valid_days);
    let k = rcgen::KeyPair::generate().unwrap();
    (p.self_signed(&k).unwrap().pem(), k.serialize_pem())
}

/// The name the unit goes by (the machine's, as no hostname was set up).
fn me(s: &Srv) -> String {
    pi_matrix::system::current_hostname(&s.os)
}

fn fp(der: &[u8]) -> String {
    hex::encode(Sha256::digest(der))
}

async fn put(s: &Srv, t: &str, chain: &str, key: &str) -> common::HttpsReply {
    s.https(
        "PUT",
        "/system/tls",
        Some(t),
        Some(&json!({"fullchain": chain, "key": key})),
    )
    .await
}

#[tokio::test]
async fn serves_self_signed_and_reports_it() {
    let s = start().await;
    let t = s.token().await;
    let r = s.https("GET", "/system/tls", Some(&t), None).await;
    assert_eq!(r.status, 200);
    let v: Value = serde_json::from_str(&r.body).unwrap();
    assert_eq!(v["self_signed"], true);
    assert_eq!(v["fingerprint_sha256"], fp(&r.leaf));
    let names: Vec<_> = v["names"].as_array().unwrap().iter().collect();
    assert!(
        names.contains(&&json!(format!("{}.local", me(&s)))) && names.contains(&&json!(me(&s)))
    );
    assert!(v["not_after"].as_str().unwrap().ends_with('Z'));
    let r = s
        .https("GET", "/system/tls/certificate", Some(&t), None)
        .await;
    assert!(r.body.starts_with("-----BEGIN CERTIFICATE-----"));
}

#[tokio::test]
async fn put_swaps_cert_for_new_handshakes_and_persists() {
    let s = start().await;
    let t = s.token().await;
    let (c, k) = cert(&[&format!("{}.local", me(&s)), "other.example.com"], 90);
    let r = put(&s, &t, &c, &k).await;
    assert_eq!(r.status, 200, "{}", r.body);
    let v: Value = serde_json::from_str(&r.body).unwrap();
    assert_eq!(v["self_signed"], false);
    let r2 = s.https("GET", "/system/tls", Some(&t), None).await;
    assert_eq!(r2.leaf, {
        use rustls::pki_types::{pem::PemObject, CertificateDer};
        CertificateDer::from_pem_slice(c.as_bytes())
            .unwrap()
            .to_vec()
    });
    assert_eq!(
        serde_json::from_str::<Value>(&r2.body).unwrap()["fingerprint_sha256"],
        v["fingerprint_sha256"]
    );
    // Persisted: a restart (a new store on the same directory) finds it.
    let dir = s._dir.path().join("data");
    let again = pi_matrix::tls::TlsStore::open(&dir, "unit-test", &[]).unwrap();
    assert_eq!(
        again.info().fingerprint_sha256,
        v["fingerprint_sha256"].as_str().unwrap()
    );
    assert!(!again.info().self_signed);
    use std::os::unix::fs::PermissionsExt;
    for f in ["fullchain.pem", "privkey.pem"] {
        let m = std::fs::metadata(dir.join("tls/current").join(f)).unwrap();
        assert_eq!(m.permissions().mode() & 0o777, 0o600, "{f}");
    }
    assert_eq!(
        std::fs::metadata(dir.join("tls"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
}

#[tokio::test]
async fn bad_uploads_leave_the_old_cert() {
    let s = start().await;
    let t = s.token().await;
    let before = s.https("GET", "/system/tls", Some(&t), None).await.leaf;
    let (c, k) = cert(&[&format!("{}.local", me(&s))], 90);
    let (_, other_key) = cert(&[&format!("{}.local", me(&s))], 90);
    let (expired, expired_k) = cert(&[&format!("{}.local", me(&s))], -1);
    let (wrong_name, wrong_k) = cert(&["nothere.example.com"], 90);
    for (chain, key, field) in [
        ("garbage", k.as_str(), "fullchain"),
        (c.as_str(), "garbage", "key"),
        (c.as_str(), other_key.as_str(), "key"),
        (expired.as_str(), expired_k.as_str(), "fullchain"),
        (wrong_name.as_str(), wrong_k.as_str(), "fullchain"),
    ] {
        let r = put(&s, &t, chain, key).await;
        assert_eq!(r.status, 422, "{field}: {}", r.body);
        assert_eq!(
            serde_json::from_str::<Value>(&r.body).unwrap()["field"],
            field
        );
    }
    let r = s.https("GET", "/system/tls", Some(&t), None).await;
    assert_eq!(r.leaf, before);
    // Too large.
    let big = "A".repeat(70 * 1024);
    assert_eq!(put(&s, &t, &big, &k).await.status, 413);
    assert_eq!(
        s.https("GET", "/system/tls", Some(&t), None).await.leaf,
        before
    );
}

#[tokio::test]
async fn allowed_hosts_name_is_accepted() {
    let s = start().await;
    let t = s.token().await;
    let (c, k) = cert(&["matrix.example.com"], 90);
    assert_eq!(put(&s, &t, &c, &k).await.status, 422);
    let r = s
        .http
        .patch(s.url("/settings/network"))
        .bearer_auth(&t)
        .json(&json!({"allowed_hosts": ["matrix.example.com"]}))
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "{}", r.status());
    assert_eq!(put(&s, &t, &c, &k).await.status, 200);
}

#[tokio::test]
async fn delete_returns_to_self_signed() {
    let s = start().await;
    let t = s.token().await;
    let first = s.https("GET", "/system/tls", Some(&t), None).await.leaf;
    let (c, k) = cert(&[&me(&s)], 90);
    assert_eq!(put(&s, &t, &c, &k).await.status, 200);
    let r = s.https("DELETE", "/system/tls", Some(&t), None).await;
    assert_eq!(r.status, 200);
    let v: Value = serde_json::from_str(&r.body).unwrap();
    assert_eq!(v["self_signed"], true);
    let now = s.https("GET", "/system/tls", Some(&t), None).await.leaf;
    assert_ne!(now, first, "a fresh key");
    assert_eq!(v["fingerprint_sha256"], fp(&now));
}

#[tokio::test]
async fn tls_token_is_scoped() {
    let s = start().await;
    let admin = s.token().await;
    let r = s
        .http
        .post(s.url("/auth/tokens/tls"))
        .bearer_auth(&admin)
        .json(&json!({"name": "certforge"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    let (tok, id) = (v["token"].as_str().unwrap(), v["id"].as_str().unwrap());
    assert_eq!(tok.len(), 64);
    // The listing shows scope and never the secret.
    let list: Value = s
        .http
        .get(s.url("/auth/tokens"))
        .bearer_auth(&admin)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let e = list
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == id)
        .unwrap();
    assert_eq!(e["scope"], "tls");
    assert!(list
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["scope"] == "full"));
    // Persisted with its scope.
    let stored = std::fs::read_to_string(s._dir.path().join("data/tokens.json")).unwrap();
    assert!(stored.contains("\"scope\": \"tls\"") && !stored.contains(tok));

    let get = s.https("GET", "/system/tls", Some(tok), None).await;
    assert_eq!(get.status, 200);
    let (c, k) = cert(&[&format!("{}.local", me(&s))], 90);
    assert_eq!(put(&s, tok, &c, &k).await.status, 200);
    for (m, p) in [
        ("GET", "/state"),
        ("PUT", "/panel"),
        ("POST", "/system/reboot"),
        ("GET", "/system/tls/certificate"),
        ("GET", "/auth/tokens"),
        ("POST", "/auth/tokens/tls"),
        ("DELETE", "/auth/token"),
        ("GET", "/events"),
        ("GET", "/events?token=x"),
    ] {
        let r = s.https(m, p, Some(tok), Some(&json!({"name": "x"}))).await;
        assert_eq!(r.status, 403, "{m} {p}");
    }
    // Not a setup credential, not a challenge key.
    assert_eq!(
        s.https("POST", "/setup", Some(tok), Some(&json!({})))
            .await
            .status,
        401
    );
    let ch: Value = s
        .http
        .get(s.url(&format!("/auth/challenge?nonce={}", "ab".repeat(16))))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let full_tokens = list
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["scope"] == "full")
        .count();
    assert_eq!(ch["proofs"].as_array().unwrap().len(), full_tokens);
    // The event socket refuses it with the token in the query too.
    let url = format!("ws://{}/api/v1/events?token={tok}", s.addr);
    assert!(tokio_tungstenite::connect_async(url).await.is_err());
    // Revoking it (admin) makes it 401.
    let r = s
        .http
        .delete(s.url(&format!("/auth/tokens/{id}")))
        .bearer_auth(&admin)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    assert_eq!(
        s.https("GET", "/system/tls", Some(tok), None).await.status,
        401
    );
    // A bad name is a 422.
    let r = s
        .http
        .post(s.url("/auth/tokens/tls"))
        .bearer_auth(&admin)
        .json(&json!({"name": " "}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
}

#[tokio::test]
async fn tls_connect_info_is_the_socket_address() {
    let s = start().await;
    let r = s
        .https(
            "GET",
            &format!("/auth/challenge?nonce={}", "cd".repeat(16)),
            None,
            None,
        )
        .await;
    assert_eq!(r.status, 200);
    let v: Value = serde_json::from_str(&r.body).unwrap();
    assert_eq!(v["addr"], s.tls_addr.to_string());
}

async fn redirect_reply(
    s: &Srv,
    host: &str,
    peer: &str,
    local: &str,
    method: &str,
    uri: &str,
) -> (u16, Option<String>) {
    let mut req = axum::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("host", host)
        .body(axum::body::Body::empty())
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(LocalAddr(
        local.parse().unwrap(),
        peer.parse().unwrap(),
    )));
    let r = s.redirect.clone().oneshot(req).await.unwrap();
    (
        r.status().as_u16(),
        r.headers()
            .get("location")
            .map(|v| v.to_str().unwrap().to_string()),
    )
}

#[tokio::test]
async fn port_80_redirects_to_https_with_exceptions() {
    let s = start().await;
    let port = s.tls_addr.port();
    let lan = ("192.168.1.9:51000", "192.168.1.5:80");
    let (st, loc) = redirect_reply(&s, "unit-test.local", lan.0, lan.1, "GET", "/a?b=1").await;
    assert_eq!(st, 307);
    assert_eq!(
        loc.unwrap(),
        format!("https://unit-test.local:{port}/a?b=1")
    );
    // The port in the Host header is replaced, methods keep their body (307).
    let (st, loc) =
        redirect_reply(&s, "unit-test.local:80", lan.0, lan.1, "PUT", "/api/v1/x").await;
    assert_eq!(st, 307);
    assert_eq!(
        loc.unwrap(),
        format!("https://unit-test.local:{port}/api/v1/x")
    );
    // Unknown hosts still get 421, not a redirect (no open redirect).
    let (st, loc) = redirect_reply(&s, "evil.example.org", lan.0, lan.1, "GET", "/").await;
    assert_eq!((st, loc), (421, None));
    // Loopback callers (OS health checks) are served directly.
    let (st, loc) = redirect_reply(
        &s,
        "127.0.0.1",
        "127.0.0.1:50000",
        "127.0.0.1:80",
        "GET",
        "/api/v1/health",
    )
    .await;
    assert_eq!((st, loc), (200, None));
    // So is everything while the setup hotspot is up.
    std::fs::write(
        s.os.run.join("setup-ap.json"),
        r#"{"ssid":"pm-setup-ab12","psk":"hotspotpw9"}"#,
    )
    .unwrap();
    let t = std::time::Instant::now();
    loop {
        let (st, _) =
            redirect_reply(&s, "unit-test.local", lan.0, lan.1, "GET", "/api/v1/health").await;
        if st == 200 {
            break;
        }
        assert!(
            t.elapsed().as_secs() < 3,
            "setup mode never exempted the redirect"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    // The hotspot address is served directly too.
    let (st, loc) = redirect_reply(
        &s,
        "10.42.0.1",
        "10.42.0.7:50000",
        "10.42.0.1:80",
        "GET",
        "/api/v1/health",
    )
    .await;
    assert_eq!((st, loc), (200, None));
}
