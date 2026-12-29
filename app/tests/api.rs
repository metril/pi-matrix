use futures_util::StreamExt;
mod common;
use common::{start, Srv};
use pi_matrix::engine::EngineInputs;
use pi_matrix::state::{AppState, Event};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn health_without_token() {
    let s = start().await;
    let r = s.http.get(s.url("/health")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(keys, ["hostname", "ok", "setup_mode", "unit_id", "version"]);
    assert_eq!(v["ok"], true);
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn health_reports_unit_id() {
    let s = start().await;
    let r = s.http.get(s.url("/health")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["unit_id"], "unit-test");
}

#[tokio::test]
async fn health_has_hostname_and_setup_mode() {
    let s = start().await;
    let get = || async {
        let r = s.http.get(s.url("/health")).send().await.unwrap();
        assert_eq!(r.status(), 200);
        r.json::<Value>().await.unwrap()
    };
    let v = get().await;
    assert_eq!(v["setup_mode"], false);
    assert!(!v["hostname"].as_str().unwrap().is_empty());
    std::fs::write(
        s.os.run.join("setup-ap.json"),
        r#"{"ssid":"pm-setup-ab12","psk":"hotspotpw9"}"#,
    )
    .unwrap();
    let t = std::time::Instant::now();
    while get().await["setup_mode"] != true {
        assert!(
            t.elapsed() < Duration::from_secs(2),
            "setup_mode never true"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn routes_need_token() {
    let s = start().await;
    for (m, p) in [
        ("GET", "/state"),
        ("GET", "/capabilities"),
        ("PUT", "/panel"),
        ("PUT", "/strip"),
        ("PUT", "/fans/1"),
        ("GET", "/fans/1"),
        ("PUT", "/power"),
        ("GET", "/telemetry"),
        ("PUT", "/telemetry"),
        ("POST", "/system/reboot"),
        ("GET", "/system/licenses"),
        ("POST", "/system/shutdown"),
        ("GET", "/events"),
    ] {
        let r = s
            .http
            .request(m.parse().unwrap(), s.url(p))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 401, "{m} {p}");
    }
    let r = s
        .http
        .get(s.url("/state"))
        .bearer_auth("bogus")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn pair_flow_issues_token() {
    let s = start().await;
    let t = s.token().await;
    assert_eq!(t.len(), 64);
    let r = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["panel"]["brightness"], 100);
    // code is single use
    let r = s
        .http
        .post(s.url("/pair"))
        .json(&json!({"code": "000000", "name": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
    // token persisted as a hash only
    let f = std::fs::read_to_string(s._dir.path().join("data/tokens.json")).unwrap();
    assert!(f.contains("sha256_hex") && !f.contains(&t));
}

#[tokio::test]
async fn wrong_code_403_and_lockout() {
    let s = start().await;
    let code = s.code().await;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for _ in 0..5 {
        let r = s
            .http
            .post(s.url("/pair"))
            .json(&json!({"code": wrong, "name": "x"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 403);
    }
    // code cancelled: even the right one fails now
    let r = s
        .http
        .post(s.url("/pair"))
        .json(&json!({"code": code, "name": "x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
    // a new start works again
    let t = s.token().await;
    assert_eq!(t.len(), 64);
}

#[tokio::test]
async fn pair_start_rate_limited() {
    let s = start().await;
    for _ in 0..5 {
        s.token().await;
    }
    let r = s.http.post(s.url("/pair/start")).send().await.unwrap();
    assert_eq!(r.status(), 429);
}

#[tokio::test]
async fn put_panel_persists_and_emits_event() {
    let s = start().await;
    let t = s.token().await;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events?token={t}", s.addr))
            .await
            .unwrap();
    let first = ws.next().await.unwrap().unwrap();
    let Message::Text(txt) = first else {
        panic!("not text")
    };
    let e: Event = serde_json::from_str(txt.as_str()).unwrap();
    assert!(matches!(e, Event::Full(_)));

    let mut panel = s.state.snapshot().panel;
    panel.brightness = 40;
    let r = s
        .http
        .put(s.url("/panel"))
        .bearer_auth(&t)
        .json(&panel)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["brightness"], 40);
    let next = tokio::time::timeout(Duration::from_secs(5), ws.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let Message::Text(txt) = next else {
        panic!("not text")
    };
    let v: Value = serde_json::from_str(txt.as_str()).unwrap();
    assert_eq!(v["type"], "panel");
    assert_eq!(v["data"]["brightness"], 40);
    assert_eq!(s.state.settings.get().panel.brightness, 40);
    s.state.flush();
    let saved = std::fs::read_to_string(s._dir.path().join("data/settings.json")).unwrap();
    assert!(saved.contains("40"));
}

#[tokio::test]
async fn ws_accepts_bearer_header() {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let s = start().await;
    let t = s.token().await;
    let mut req = format!("ws://{}/api/v1/events", s.addr)
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("authorization", format!("Bearer {t}").parse().unwrap());
    let (mut ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();
    assert!(matches!(
        ws.next().await.unwrap().unwrap(),
        Message::Text(_)
    ));
    assert!(
        tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events", s.addr))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn put_panel_without_cap_keeps_current() {
    let s = start().await;
    let t = s.token().await;
    let mut panel = serde_json::to_value(s.state.snapshot().panel).unwrap();
    panel["brightness_cap"] = json!(70);
    let put = |b: Value| s.http.put(s.url("/panel")).bearer_auth(&t).json(&b).send();
    assert_eq!(put(panel.clone()).await.unwrap().status(), 200);
    let mut nocap = panel.clone();
    nocap.as_object_mut().unwrap().remove("brightness_cap");
    nocap["brightness"] = json!(80);
    let r = put(nocap).await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["brightness_cap"], 70);
    panel["brightness_cap"] = json!(0);
    let r = put(panel).await.unwrap();
    assert_eq!(r.status(), 422);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["field"], "panel.brightness_cap");
}

#[tokio::test]
async fn invalid_brightness_422_state_unchanged() {
    let s = start().await;
    let t = s.token().await;
    let mut panel = serde_json::to_value(s.state.snapshot().panel).unwrap();
    panel["brightness"] = json!(0);
    let r = s
        .http
        .put(s.url("/panel"))
        .bearer_auth(&t)
        .json(&panel)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
    let v: Value = r.json().await.unwrap();
    assert!(v["field"].as_str().unwrap().contains("brightness"));
    assert!(v["message"].is_string());
    assert_eq!(s.state.snapshot().panel.brightness, 100);
    // malformed JSON is also 422
    let r = s
        .http
        .put(s.url("/panel"))
        .bearer_auth(&t)
        .header("content-type", "application/json")
        .body("{nope")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
}

#[tokio::test]
async fn fan_3_is_404() {
    let s = start().await;
    let t = s.token().await;
    let body = serde_json::to_value(s.state.settings.get().fans[0].clone()).unwrap();
    for (n, want) in [(0, 404), (3, 404), (1, 200), (2, 200)] {
        let r = s
            .http
            .put(s.url(&format!("/fans/{n}")))
            .bearer_auth(&t)
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), want, "fan {n}");
    }
}

#[tokio::test]
async fn get_fan_returns_stored_settings() {
    let s = start().await;
    let t = s.token().await;
    let want = serde_json::to_value(s.state.settings.get().fans[1].clone()).unwrap();
    let r = s
        .http
        .get(s.url("/fans/2"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap(), want);
    let r = s
        .http
        .get(s.url("/fans/3"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
}

#[tokio::test]
async fn capabilities_lists_content_types() {
    let s = start().await;
    let t = s.token().await;
    let mut v: Value = s
        .http
        .get(s.url("/capabilities"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(v["media_used"]
        .as_object_mut()
        .unwrap()
        .remove("free_bytes")
        .is_some());
    assert_eq!(
        v,
        json!({
            "content_types": ["blank", "solid", "text", "test_pattern", "page", "playlist"],
            "strip_effects": ["solid", "rainbow", "breathe", "motion"],
            "panel": {"width": 128, "height": 64},
            "strip_leds": 46,
            "fans": 2,
            "api_version": 2,
            "living_window": true,
            "unit_id": "unit-test",
            "settings_patch": true,
            "page_types": ["text", "value", "icon", "image", "progress", "graph", "clock"],
            "limits": {"upload_bytes": 4194304, "notifications": 16},
            "media_used": {"items": 0, "bytes": 0}
        })
    );
}

#[tokio::test]
async fn licenses_are_served() {
    let s = start().await;
    let t = s.token().await;
    let r = s
        .http
        .get(s.url("/system/licenses"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert!(r.headers()["content-type"]
        .to_str()
        .unwrap()
        .starts_with("text/plain"));
    let b = r.text().await.unwrap();
    assert!(
        b.contains("Fusion Pixel") && b.contains("Twemoji") && b.contains("SIL OPEN FONT LICENSE")
    );
}

#[tokio::test]
async fn reboot_is_accepted() {
    let s = start().await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/reboot"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
}

#[tokio::test]
async fn shutdown_is_accepted() {
    let s = start().await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/shutdown"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
}

#[test]
fn openapi_is_fresh() {
    let mut want = pi_matrix::api::openapi_json();
    want.push('\n');
    let have = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/openapi.json"))
        .unwrap_or_default();
    assert_eq!(
        have.trim_end(),
        want.trim_end(),
        "app/openapi.json is stale: run `cargo run --bin openapi > openapi.json` in app/"
    );
}

async fn post_pair(s: &Srv, code: &str) -> u16 {
    s.http
        .post(s.url("/pair"))
        .json(&json!({"code": code, "name": "x"}))
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

#[tokio::test]
async fn live_code_not_replaced() {
    let s = start().await;
    let code = s.code().await;
    let r = s.http.post(s.url("/pair/start")).send().await.unwrap();
    assert_eq!(r.status(), 409);
    assert_eq!(s.shown_code(), code);
    assert_eq!(post_pair(&s, &code).await, 200);
    // used: a new start is fine
    s.code().await;
}

#[tokio::test]
async fn wrong_budget_survives_restarts() {
    let s = start().await;
    // 4 rounds x 5 wrong = 20 wrong codes, each round cancelled and restarted
    for _ in 0..4 {
        let code = s.code().await;
        let wrong = if code == "000000" { "000001" } else { "000000" };
        for _ in 0..5 {
            assert_eq!(post_pair(&s, wrong).await, 403);
        }
    }
    // no code is shown while the budget is used up
    let r = s.http.post(s.url("/pair/start")).send().await.unwrap();
    assert_eq!(r.status(), 429);
    assert_eq!(post_pair(&s, "123456").await, 429);
}

#[tokio::test]
async fn tokens_file_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let s = start().await;
    s.token().await;
    let m = std::fs::metadata(s._dir.path().join("data/tokens.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(m & 0o777, 0o600);
}

#[tokio::test]
async fn invalid_bodies_422_state_unchanged() {
    let s = start().await;
    let t = s.token().await;
    let before: Value = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let panel = |f: &dyn Fn(&mut Value)| {
        let mut v = serde_json::to_value(s.state.snapshot().panel).unwrap();
        f(&mut v);
        ("/panel", v)
    };
    let fan = |f: &dyn Fn(&mut Value)| {
        let mut v = serde_json::to_value(s.state.settings.get().fans[0].clone()).unwrap();
        f(&mut v);
        ("/fans/1", v)
    };
    let pt = |t: f64, p: u32| json!({"temp_c": t, "percent": p});
    let cases = [
        ("brightness", panel(&|v| v["brightness"] = json!(101))),
        (
            "content",
            panel(&|v| {
                v["content"] = json!({"type": "text", "text": "x".repeat(10_000), "color": {"r":1,"g":2,"b":3}})
            }),
        ),
        (
            "mode",
            fan(&|v| v["mode"] = json!({"mode": "manual", "percent": 105})),
        ),
        (
            "curve",
            fan(&|v| v["curve"] = json!([pt(50.0, 30), pt(40.0, 50)])),
        ),
        ("curve", fan(&|v| v["curve"] = json!([]))),
        ("hysteresis_c", fan(&|v| v["hysteresis_c"] = json!(-1))),
        ("hysteresis_c", fan(&|v| v["hysteresis_c"] = json!(10.5))),
    ];
    for (field, (path, body)) in cases {
        let r = s
            .http
            .put(s.url(path))
            .bearer_auth(&t)
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 422, "{path} {field}");
        let v: Value = r.json().await.unwrap();
        assert!(v["field"].as_str().unwrap().contains(field), "{v}");
    }
    let after: Value = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(before, after);
}

#[tokio::test]
async fn fan_path_checked_before_body_and_bearer_case() {
    let s = start().await;
    let t = s.token().await;
    for n in ["3", "x", "-1"] {
        let r = s
            .http
            .put(s.url(&format!("/fans/{n}")))
            .bearer_auth(&t)
            .header("content-type", "application/json")
            .body("garbage")
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 404, "{n}");
        assert!(r.json::<Value>().await.unwrap()["error"].is_string());
    }
    let r = s
        .http
        .get(s.url("/state"))
        .header("authorization", format!("bearer {t}"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn event_sockets_capped_at_8() {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let s = start().await;
    let t = s.token().await;
    let url = format!("ws://{}/api/v1/events?token={t}", s.addr);
    let mut open = Vec::new();
    // Browsers (token in the URL) get 7; the last slot is for header-authenticated clients.
    for _ in 0..7 {
        open.push(tokio_tungstenite::connect_async(&url).await.unwrap().0);
    }
    let mut req = url.clone().into_client_request().unwrap();
    req.headers_mut()
        .insert("authorization", format!("Bearer {t}").parse().unwrap());
    open.push(tokio_tungstenite::connect_async(req).await.unwrap().0);
    assert!(tokio_tungstenite::connect_async(&url).await.is_err());
    drop(open.remove(0));
    drop(open.remove(0));
    // slot frees once the server notices the disconnect
    let mut ok = false;
    for _ in 0..50 {
        if tokio_tungstenite::connect_async(&url).await.is_ok() {
            ok = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(ok);
}

#[tokio::test]
async fn pairing_end_clears_code_from_panel() {
    let s = start().await;
    let stored = s.state.frame_inputs().shown;
    let code = s.code().await;
    let post = |c: String| {
        s.http
            .post(s.url("/pair"))
            .json(&json!({"code": c, "name": "x"}))
            .send()
    };
    assert_eq!(post(code).await.unwrap().status(), 200);
    assert_eq!(s.state.frame_inputs().shown, stored);
    // cancelled by too many wrong codes
    let code = s.code().await;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for _ in 0..5 {
        post(wrong.into()).await.unwrap();
    }
    assert_eq!(s.state.frame_inputs().shown, stored);
}

#[test]
fn corrupt_tokens_file_moved_aside() {
    use pi_matrix::api::{router, ApiConfig};
    use pi_matrix::fanlink::FanClient;
    use pi_matrix::settings::SettingsStore;
    use pi_matrix::stats::StatsReader;
    use pi_matrix::system::{FakeOps, OsPaths};
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tokens.json"), "{nope").unwrap();
    let st = AppState::new(
        SettingsStore::open(dir.path()),
        FanClient::connect(&dir.path().join("none.sock"), Duration::from_millis(20)),
        StatsReader::new(dir.path().to_path_buf(), dir.path().to_path_buf()),
        pi_matrix::library::LibraryStore::open(dir.path()),
        pi_matrix::media::MediaStore::open(dir.path()),
    );
    let ops = Arc::new(FakeOps::default());
    let cfg = ApiConfig {
        data_dir: dir.path().to_path_buf(),
        unit_id: "u".into(),
        reboot: Arc::new(|| {}),
        shutdown: Arc::new(|| {}),
        os: OsPaths::from_env(),
        ops: ops.clone(),
        updater: pi_matrix::update::Updater::spawn(st.clone(), ops, OsPaths::from_env()),
    };
    let _ = router(st, cfg);
    assert!(dir.path().join("tokens.json.bad").exists());
    assert!(!dir.path().join("tokens.json").exists());
}

#[tokio::test]
async fn ssh_and_network_need_token() {
    let s = start().await;
    for p in ["/system/ssh-key", "/system/network"] {
        let r = s.http.get(s.url(p)).send().await.unwrap();
        assert_eq!(r.status(), 401, "{p}");
    }
}

#[tokio::test]
async fn network_primary_put() {
    let s = start().await;
    std::fs::write(&s.os.os_release, "VERSION_ID=0.7.6\n").unwrap();
    let url = s.url("/system/network/primary");
    let body = serde_json::json!({ "primary": "wifi", "internet_check": true });
    let r = s.http.put(&url).json(&body).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let t = s.token().await;
    let put = |b: serde_json::Value| s.http.put(&url).bearer_auth(&t).json(&b).send();
    for bad in [
        serde_json::json!({ "primary": "usb", "internet_check": true }),
        serde_json::json!({ "internet_check": true }),
        serde_json::json!({ "primary": "wifi", "internet_check": true, "uri": "http://x" }),
    ] {
        assert_eq!(put(bad).await.unwrap().status(), 422);
    }
    assert_eq!(put(body.clone()).await.unwrap().status(), 204);
    let v: serde_json::Value = s
        .http
        .get(s.url("/system/network"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(v["primary"], "wifi");
    assert!(v.get("internet_check").is_none());
    assert_eq!(
        put(serde_json::json!({ "primary": "wifi" }))
            .await
            .unwrap()
            .status(),
        204
    );
    assert_eq!(v["can_choose"], true);
    assert_eq!(v["connections"].as_array().unwrap().len(), 2);
    std::fs::write(&s.os.os_release, "VERSION_ID=0.7.5\n").unwrap();
    let r = put(body).await.unwrap();
    assert_eq!(r.status(), 409);
    assert!(r.text().await.unwrap().contains("Needs OS 0.7.6"));
}

/// Records when `general reload conf` runs; a setup's `connection add` is slow.
struct SlowAdd(std::sync::Arc<pi_matrix::system::FakeOps>);
impl pi_matrix::system::SystemOps for SlowAdd {
    fn run(&self, a: &[&str]) -> Result<(), String> {
        if a.contains(&"add") {
            std::thread::sleep(std::time::Duration::from_millis(1500));
        }
        self.0.run(a)
    }
}

#[tokio::test]
async fn network_primary_waits_for_a_running_setup() {
    let s = common::start_with(|ops| Arc::new(SlowAdd(ops))).await;
    std::fs::write(&s.os.os_release, "VERSION_ID=0.7.6\n").unwrap();
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/setup"))
        .bearer_auth(&t)
        .json(&serde_json::json!({ "wifi": { "ssid": "Home", "psk": "secret123" } }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
    tokio::time::sleep(std::time::Duration::from_millis(900)).await;
    let r = s
        .http
        .put(s.url("/system/network/primary"))
        .bearer_auth(&t)
        .json(&serde_json::json!({ "primary": "wifi" }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let calls = s.ops.calls.lock().unwrap().clone();
    let at = |w: &str| calls.iter().position(|c| c.iter().any(|a| a == w));
    // The setup's last step (the rename) comes before the reload.
    assert!(
        at("connection.id").unwrap() < at("reload").unwrap(),
        "{calls:?}"
    );
}

#[tokio::test]
async fn ssh_status_roundtrip() {
    let s = start().await;
    let t = s.token().await;
    let key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDhx7Kn01L3wQ0nHDSV/TAKvGsUlhGkuNfN8BW9BJKS3 you@laptop";
    let get = || async {
        s.http
            .get(s.url("/system/ssh-key"))
            .bearer_auth(&t)
            .send()
            .await
            .unwrap()
            .json::<serde_json::Value>()
            .await
            .unwrap()
    };
    let r = s
        .http
        .put(s.url("/system/ssh-key"))
        .bearer_auth(&t)
        .json(&serde_json::json!({ "keys": key, "code": s.code().await }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let v = get().await;
    assert_eq!(v["enabled"], true);
    assert_eq!(v["keys"].as_array().unwrap().len(), 1);
    assert_eq!(v["keys"][0]["type"], "ssh-ed25519");
    let r = s
        .http
        .delete(s.url("/system/ssh-key"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    assert_eq!(get().await["enabled"], false);
}

#[tokio::test]
async fn settings_puts_are_merge_patches() {
    let s = start().await;
    let t = s.token().await;
    let put = |m: reqwest::Method, p: &'static str, b: Value| {
        let (s, t) = (&s, &t);
        async move {
            let r = s
                .http
                .request(m, s.url(p))
                .bearer_auth(t)
                .json(&b)
                .send()
                .await
                .unwrap();
            (
                r.status().as_u16(),
                r.json::<Value>().await.unwrap_or(Value::Null),
            )
        }
    };
    let (c, v) = put(
        reqwest::Method::PUT,
        "/strip",
        json!({"on": true, "brightness": 77, "color": {"r": 1, "g": 2, "b": 3}}),
    )
    .await;
    assert_eq!(c, 200, "{v}");
    let (_, v) = put(reqwest::Method::PUT, "/strip", json!({"color": {"g": 9}})).await;
    assert_eq!(
        (v["on"].clone(), v["brightness"].clone()),
        (json!(true), json!(77))
    );
    assert_eq!(v["color"], json!({"r": 1, "g": 9, "b": 3}));
    let (_, v) = put(
        reqwest::Method::PATCH,
        "/strip",
        json!({"brightness": null}),
    )
    .await;
    assert_eq!(v["brightness"], 128);
    let (c, _) = put(reqwest::Method::PUT, "/strip", json!({"brightness": 0})).await;
    assert_eq!(c, 422);
    assert_eq!(s.state.settings.get().strip.brightness, 128);
    // Panel: other fields and the caps stay; content switches variant cleanly.
    let (_, p0) = put(
        reqwest::Method::PUT,
        "/panel",
        json!({"on": true, "brightness": 40, "brightness_cap": 30}),
    )
    .await;
    let (c, v) = put(reqwest::Method::PUT, "/panel", json!({"brightness": 55})).await;
    assert_eq!(
        (c, v["brightness"].clone(), v["brightness_cap"].clone()),
        (200, json!(55), p0["brightness_cap"].clone())
    );
    assert_eq!(v["on"], true);
    // Fans, power, update.
    let (_, f) = put(
        reqwest::Method::PUT,
        "/fans/1",
        json!({"mode": {"mode": "auto"}}),
    )
    .await;
    let (_, f2) = put(
        reqwest::Method::PUT,
        "/fans/1",
        json!({"curve": f["curve"].clone()}),
    )
    .await;
    assert_eq!(f2["mode"], f["mode"]);
    let (c, _) = put(reqwest::Method::PUT, "/fans/3", json!({})).await;
    assert_eq!(c, 404);
    let (_, w) = put(reqwest::Method::PUT, "/power", json!({"j1_budget_a": 6.0})).await;
    let (_, w2) = put(
        reqwest::Method::PUT,
        "/power",
        json!({"limiter_enabled": false}),
    )
    .await;
    assert_eq!(
        (w2["j1_budget_a"].clone(), w2["limiter_enabled"].clone()),
        (w["j1_budget_a"].clone(), json!(false))
    );
    // Telemetry: defaults, merge-patch, 422 leaves it unchanged.
    let (c, t) = put(
        reqwest::Method::PATCH,
        "/telemetry",
        json!({"stats": {"temp_c_delta": 2.0}}),
    )
    .await;
    assert_eq!(c, 200);
    assert_eq!(
        t,
        json!({"stats": {"temp_c_delta": 2.0, "load_delta": 0.25, "mem_pct_delta": 0.5,
            "disk_pct_delta": 0.01, "heartbeat_s": 300}, "fans": {"rpm_window_s": 10}})
    );
    let (c, e) = put(
        reqwest::Method::PUT,
        "/telemetry",
        json!({"fans": {"rpm_window_s": 99}}),
    )
    .await;
    assert_eq!((c, e["field"].clone()), (422, json!("fans.rpm_window_s")));
    assert_eq!(s.state.settings.get().telemetry.fans.rpm_window_s, 10);
    let (c, _) = put(
        reqwest::Method::PUT,
        "/system/update",
        json!({"auto": false}),
    )
    .await;
    assert_eq!(c, 200);
    assert!(!s.state.settings.get().update.auto);
    let (c, _) = put(reqwest::Method::PUT, "/system/update", json!({})).await;
    assert_eq!(c, 200);
    assert!(!s.state.settings.get().update.auto);
}

#[tokio::test]
async fn delete_auth_token_revokes_only_that_token() {
    let s = start().await;
    let (a, b) = (s.token().await, s.token().await);
    let get = |t: String| {
        let (h, u) = (s.http.clone(), s.url("/state"));
        async move { h.get(u).bearer_auth(t).send().await.unwrap().status() }
    };
    assert_eq!(get(a.clone()).await, 200);
    let r = s
        .http
        .delete(s.url("/auth/token"))
        .bearer_auth(&a)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    assert_eq!(get(a.clone()).await, 401);
    assert_eq!(get(b).await, 200);
    let r = s.http.delete(s.url("/auth/token")).send().await.unwrap();
    assert_eq!(r.status(), 401);
    let r = s
        .http
        .delete(s.url("/auth/token"))
        .bearer_auth(&a)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn state_has_lw_settings_and_time() {
    let s = start().await;
    let t = s.token().await;
    let v: Value = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(v["lw_settings"].is_object());
    assert!(v["time"].is_object());
}

#[tokio::test]
async fn revoke_closes_that_tokens_event_sockets() {
    let s = start().await;
    let (a, b) = (s.token().await, s.token().await);
    let open = |t: String| {
        let url = format!("ws://{}/api/v1/events?token={t}", s.addr);
        async move { tokio_tungstenite::connect_async(url).await.unwrap().0 }
    };
    let (mut wa, mut wb) = (open(a.clone()).await, open(b).await);
    for w in [&mut wa, &mut wb] {
        assert!(matches!(w.next().await.unwrap().unwrap(), Message::Text(_)));
    }
    let r = s
        .http
        .delete(s.url("/auth/token"))
        .bearer_auth(&a)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let end = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match wa.next().await {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                _ => {}
            }
        }
    })
    .await;
    assert!(end.is_ok(), "revoked socket stayed open");
    // the other token's socket survives
    s.state.set_panel(s.state.settings.get().panel).ok();
    let r = tokio::time::timeout(Duration::from_millis(300), wb.next()).await;
    assert!(!matches!(r, Ok(None) | Ok(Some(Err(_)))));
}

fn hmac_hex(key: &str, msg: &str) -> String {
    use hmac_check::*;
    hmac(key.as_bytes(), msg.as_bytes())
}

#[tokio::test]
async fn challenge_proves_token_possession() {
    use sha2::{Digest, Sha256};
    let s = start().await;
    let t = s.token().await;
    let nonce = "ab".repeat(16);
    let get = |q: String| s.http.get(s.url(&format!("/auth/challenge{q}"))).send();
    let r = get(format!("?nonce={nonce}")).await.unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["unit_id"], "unit-test");
    let key = hex::encode(Sha256::digest(t.as_bytes()));
    // bound to the socket address the request arrived on
    assert_eq!(v["addr"], s.addr.to_string());
    let want = hmac_hex(&key, &format!("pi-matrix-challenge:{nonce}|{}", s.addr));
    assert_eq!(v["proofs"], json!([want]));
    let other = hmac_hex(&key, &format!("pi-matrix-challenge:{nonce}|192.0.2.1:1"));
    assert_ne!(v["proofs"], json!([other]));
    for bad in [
        "",
        "?nonce=abc",
        "?nonce=zz",
        &format!("?nonce={}", "a".repeat(129)),
    ] {
        assert_eq!(get(bad.to_string()).await.unwrap().status(), 422, "{bad}");
    }
}

mod hmac_check {
    use sha2::{Digest, Sha256};
    pub fn hmac(key: &[u8], msg: &[u8]) -> String {
        let mut k = [0u8; 64];
        k[..key.len()].copy_from_slice(key);
        let mut i = Sha256::new();
        i.update(k.map(|x| x ^ 0x36));
        i.update(msg);
        let mut o = Sha256::new();
        o.update(k.map(|x| x ^ 0x5c));
        o.update(i.finalize());
        hex::encode(o.finalize())
    }
}

#[tokio::test]
async fn panel_null_resets_cap_curve_gamma() {
    let s = start().await;
    let t = s.token().await;
    let put = |b: Value| s.http.put(s.url("/panel")).bearer_auth(&t).json(&b).send();
    let r = put(json!({"brightness_cap": 70, "gamma": 2.5}))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(
        (v["brightness_cap"].clone(), v["gamma"].clone()),
        (json!(70), json!(2.5))
    );
    let r = put(json!({"brightness_cap": null, "gamma": null, "output_curve": null}))
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    let d = serde_json::to_value(pi_matrix::models::PanelSettings::default()).unwrap();
    assert_eq!(v["brightness_cap"], d["brightness_cap"]);
    assert_eq!(v["output_curve"], d["output_curve"]);
    assert!((v["gamma"].as_f64().unwrap() - d["gamma"].as_f64().unwrap()).abs() < 1e-6);
}

#[tokio::test]
async fn browser_sockets_leave_a_slot_for_api_clients() {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let s = start().await;
    let t = s.token().await;
    let mut held = Vec::new();
    for _ in 0..7 {
        held.push(
            tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events?token={t}", s.addr))
                .await
                .unwrap(),
        );
    }
    assert!(
        tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events?token={t}", s.addr))
            .await
            .is_err()
    );
    let mut req = format!("ws://{}/api/v1/events", s.addr)
        .into_client_request()
        .unwrap();
    req.headers_mut()
        .insert("authorization", format!("Bearer {t}").parse().unwrap());
    let (mut ws, _) = tokio_tungstenite::connect_async(req).await.unwrap();
    assert!(matches!(
        ws.next().await.unwrap().unwrap(),
        Message::Text(_)
    ));
}

#[tokio::test]
async fn ssh_key_needs_the_code_on_the_panel() {
    let s = start().await;
    let t = s.token().await;
    let key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDhx7Kn01L3wQ0nHDSV/TAKvGsUlhGkuNfN8BW9BJKS3 you@laptop";
    let put = |code: Value| {
        let (s, t) = (&s, &t);
        async move {
            s.http
                .put(s.url("/system/ssh-key"))
                .bearer_auth(t)
                .json(&json!({"keys": key, "code": code}))
                .send()
                .await
                .unwrap()
                .status()
                .as_u16()
        }
    };
    // No code shown at all.
    assert_eq!(put(json!("000000")).await, 403);
    let code = s.code().await;
    assert_eq!(put(json!("999999")).await, 403);
    assert_eq!(put(json!(code.clone())).await, 204);
    // Single use.
    assert_eq!(put(json!(code)).await, 403);
    // Missing field is a 422.
    let r = s
        .http
        .put(s.url("/system/ssh-key"))
        .bearer_auth(&t)
        .json(&json!({"keys": key}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
}

#[tokio::test]
async fn token_list_and_revoke_by_id() {
    let s = start().await;
    let a = s.token().await;
    let b = s.token().await;
    let list = || async {
        s.http
            .get(s.url("/auth/tokens"))
            .bearer_auth(&a)
            .send()
            .await
            .unwrap()
    };
    let r = list().await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v.as_array().unwrap().len(), 2);
    let raw = v.to_string();
    assert!(!raw.contains(&a) && !raw.contains(&b) && !raw.contains("sha256"));
    let id = v[1]["id"].as_str().unwrap().to_string();
    assert_eq!(v[1]["name"], "test");
    assert!(v[0]["last_used_unix"].is_number(), "token a was just used");
    let r = s
        .http
        .delete(s.url(&format!("/auth/tokens/{id}")))
        .bearer_auth(&a)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let r = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&b)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401, "revoked token no longer works");
    let r = s
        .http
        .delete(s.url(&format!("/auth/tokens/{id}")))
        .bearer_auth(&a)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
    let r = s.http.get(s.url("/auth/tokens")).send().await.unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn unknown_host_header_is_421() {
    let s = start().await;
    let get = |h: &str| {
        let r = s.http.get(s.url("/health")).header("host", h.to_string());
        async move { r.send().await.unwrap().status().as_u16() }
    };
    assert_eq!(get("evil.example").await, 421);
    assert_eq!(get("evil.example:80").await, 421);
    assert_eq!(get("somewhere.local").await, 200);
    assert_eq!(get("localhost:80").await, 200);
    assert_eq!(get("127.0.0.1:80").await, 200);
    assert_eq!(get("8.8.8.8").await, 421);
}

struct Down(Arc<pi_matrix::system::FakeOps>);

impl pi_matrix::system::SystemOps for Down {
    fn run(&self, a: &[&str]) -> Result<(), String> {
        self.0.run(a)
    }
    fn available(&self) -> bool {
        false
    }
}

#[tokio::test]
async fn privileged_endpoints_are_503_without_the_helper() {
    let s = common::start_with(|f| Arc::new(Down(f))).await;
    let t = s.token().await;
    for (m, p) in [
        (reqwest::Method::POST, "/system/reboot"),
        (reqwest::Method::POST, "/system/shutdown"),
        (reqwest::Method::GET, "/system/ssh-key"),
        (reqwest::Method::DELETE, "/system/ssh-key"),
    ] {
        let r = s
            .http
            .request(m, s.url(p))
            .bearer_auth(&t)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 503, "{p}");
        let v: Value = r.json().await.unwrap();
        assert_eq!(v["error"], "helper unavailable");
    }
    // The rest keeps working.
    let r = s
        .http
        .get(s.url("/state"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn pairing_counts_wrong_codes_per_sender() {
    let s = start().await;
    let code = s.code().await;
    for _ in 0..3 {
        let r = s
            .http
            .post(s.url("/pair"))
            .json(&json!({"code": "x", "name": "t"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 403);
    }
    let r = s
        .http
        .post(s.url("/pair"))
        .json(&json!({"code": code, "name": "t"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn allowed_hosts_setting_extends_the_host_allowlist() {
    let s = start().await;
    let t = s.token().await;
    let get = |h: &'static str| {
        let r = s.http.get(s.url("/health")).header("host", h);
        async move { r.send().await.unwrap().status().as_u16() }
    };
    assert_eq!(get("matrix.example.org").await, 421);
    let patch = |v: Value| {
        let r = s
            .http
            .patch(s.url("/settings/network"))
            .bearer_auth(&t)
            .json(&v);
        async move { r.send().await.unwrap().status().as_u16() }
    };
    assert_eq!(patch(json!({"allowed_hosts": ["Bad Name"]})).await, 422);
    assert_eq!(
        patch(json!({"allowed_hosts": ["matrix.example.org"]})).await,
        200
    );
    assert_eq!(get("matrix.example.org:80").await, 200);
    assert_eq!(get("lyssa.attacker.com").await, 421);
}

#[tokio::test]
async fn network_status_is_pushed_and_follows_the_primary() {
    let s = start().await;
    std::fs::write(&s.os.os_release, "VERSION_ID=0.7.6\n").unwrap();
    let primary = || s.state.snapshot().network.map(|n| n.primary);
    let until = |want| async move {
        let t = std::time::Instant::now();
        while primary() != Some(want) {
            assert!(t.elapsed() < std::time::Duration::from_secs(5), "{want:?}");
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    };
    until(pi_matrix::system::Primary::Ethernet).await;
    let t = s.token().await;
    let r = s
        .http
        .put(s.url("/system/network/primary"))
        .bearer_auth(&t)
        .json(&serde_json::json!({ "primary": "wifi" }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    until(pi_matrix::system::Primary::Wifi).await;
}

/// Answers like a unit with one wired connection; `down` makes every nmcli read fail.
#[derive(Default)]
struct Wired {
    down: std::sync::atomic::AtomicBool,
    ip: std::sync::atomic::AtomicU8,
    reads: std::sync::atomic::AtomicUsize,
}

struct WiredOps(std::sync::Arc<Wired>);
impl pi_matrix::system::SystemOps for WiredOps {
    fn run(&self, _: &[&str]) -> Result<(), String> {
        Ok(())
    }
    fn output(&self, a: &[&str]) -> Result<String, String> {
        use std::sync::atomic::Ordering::SeqCst;
        if a.last() == Some(&"status") {
            self.0.reads.fetch_add(1, SeqCst);
        }
        if self.0.down.load(SeqCst) {
            return Err("nmcli: timed out".into());
        }
        Ok(if a.last() == Some(&"status") {
            "eth0:ethernet:connected\n".into()
        } else if a.contains(&"IP4.ADDRESS") {
            format!("192.0.2.{}/24\n", self.0.ip.load(SeqCst))
        } else {
            String::new()
        })
    }
}

/// A bus whose signals the test sends.
struct TestBus(std::sync::Mutex<Option<Signals>>);
type Signals = tokio::sync::mpsc::UnboundedReceiver<pi_matrix::netwatch::Signal>;
struct TestSession(Signals);
impl pi_matrix::netwatch::Bus for TestBus {
    type Session = TestSession;
    async fn connect(&self) -> Option<TestSession> {
        self.0.lock().unwrap().take().map(TestSession)
    }
}
impl pi_matrix::netwatch::Session for TestSession {
    async fn next(&mut self) -> Option<pi_matrix::netwatch::Signal> {
        self.0.recv().await
    }
    async fn active_aps(&mut self) -> pi_matrix::netwatch::Devices {
        pi_matrix::netwatch::Devices::Found(Default::default())
    }
}

#[tokio::test]
async fn a_failed_read_keeps_the_status_and_nm_restarts_are_waited_out() {
    use pi_matrix::netwatch::Signal;
    use std::sync::atomic::Ordering::SeqCst;
    use std::time::Duration;
    let w = std::sync::Arc::new(Wired::default());
    w.ip.store(1, SeqCst);
    let ops = w.clone();
    let s = common::start_with(move |_| Arc::new(WiredOps(ops))).await;
    let ip = || s.state.snapshot().network.and_then(|n| n.ipv4);
    let until = |want: &'static str| async move {
        let t = std::time::Instant::now();
        while ip().as_deref() != Some(want) {
            assert!(t.elapsed() < Duration::from_secs(8), "{want}: {:?}", ip());
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    until("192.0.2.1").await;

    w.down.store(true, SeqCst);
    w.ip.store(2, SeqCst);
    let before = w.reads.load(SeqCst);
    s.net.changed();
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(w.reads.load(SeqCst) > before);
    assert_eq!(ip().as_deref(), Some("192.0.2.1"), "kept");
    // No further change is signalled: the retry finds it.
    w.down.store(false, SeqCst);
    until("192.0.2.2").await;

    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(pi_matrix::netwatch::listen(
        TestBus(std::sync::Mutex::new(Some(rx))),
        s.net.clone(),
    ));
    tokio::time::sleep(Duration::from_millis(600)).await;
    tx.send(Signal::Owner { up: false }).unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let gone = w.reads.load(SeqCst);
    w.ip.store(3, SeqCst);
    s.net.changed();
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert_eq!(
        (w.reads.load(SeqCst), ip().as_deref()),
        (gone, Some("192.0.2.2"))
    );
    tx.send(Signal::Owner { up: true }).unwrap();
    until("192.0.2.3").await;
}
