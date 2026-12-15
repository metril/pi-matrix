use futures_util::StreamExt;
use pi_matrix::api::{router, ApiConfig};
use pi_matrix::engine::EngineInputs;
use pi_matrix::fanlink::FanClient;
use pi_matrix::models::Content;
use pi_matrix::settings::SettingsStore;
use pi_matrix::state::{AppState, Event};
use pi_matrix::stats::StatsReader;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

struct Srv {
    base: String,
    addr: std::net::SocketAddr,
    state: Arc<AppState>,
    http: reqwest::Client,
    _dir: tempfile::TempDir,
}

async fn start() -> Srv {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let root = dir.path().join("root");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let state = AppState::new(
        SettingsStore::open(&data),
        FanClient::connect(&dir.path().join("none.sock"), Duration::from_millis(20)),
        StatsReader::new(root, data.clone()),
    );
    let cfg = ApiConfig {
        data_dir: data,
        unit_id: "unit-test".into(),
        reboot: Arc::new(|| {}),
    };
    let app = router(state.clone(), cfg);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    Srv {
        base: format!("http://{addr}/api/v1"),
        addr,
        state,
        http: reqwest::Client::new(),
        _dir: dir,
    }
}

impl Srv {
    fn url(&self, p: &str) -> String {
        format!("{}{p}", self.base)
    }
    async fn code(&self) -> String {
        let r = self
            .http
            .post(self.url("/pair/start"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 204);
        self.shown_code()
    }
    fn shown_code(&self) -> String {
        match self.state.frame_inputs().0.content {
            Content::Text { text, .. } => text.strip_prefix("PAIR ").unwrap().to_string(),
            c => panic!("no pairing text: {c:?}"),
        }
    }
    async fn token(&self) -> String {
        let code = self.code().await;
        let r = self
            .http
            .post(self.url("/pair"))
            .json(&json!({"code": code, "name": "test"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        r.json::<Value>().await.unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

#[tokio::test]
async fn health_without_token() {
    let s = start().await;
    let r = s.http.get(s.url("/health")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v, json!({"ok": true, "version": env!("CARGO_PKG_VERSION")}));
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
        ("PUT", "/power"),
        ("POST", "/system/reboot"),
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
async fn capabilities_lists_content_types() {
    let s = start().await;
    let t = s.token().await;
    let v: Value = s
        .http
        .get(s.url("/capabilities"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        v,
        json!({
            "content_types": ["blank", "solid", "text", "test_pattern"],
            "strip_effects": ["solid", "rainbow", "breathe"],
            "panel": {"width": 128, "height": 64},
            "strip_leds": 46,
            "fans": 2,
            "api_version": 1,
            "unit_id": "unit-test"
        })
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
    let s = start().await;
    let t = s.token().await;
    let url = format!("ws://{}/api/v1/events?token={t}", s.addr);
    let mut open = Vec::new();
    for _ in 0..8 {
        open.push(tokio_tungstenite::connect_async(&url).await.unwrap().0);
    }
    assert!(tokio_tungstenite::connect_async(&url).await.is_err());
    drop(open.pop());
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
    let stored = s.state.frame_inputs().0.content;
    let code = s.code().await;
    let post = |c: String| {
        s.http
            .post(s.url("/pair"))
            .json(&json!({"code": c, "name": "x"}))
            .send()
    };
    assert_eq!(post(code).await.unwrap().status(), 200);
    assert_eq!(s.state.frame_inputs().0.content, stored);
    // cancelled by too many wrong codes
    let code = s.code().await;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for _ in 0..5 {
        post(wrong.into()).await.unwrap();
    }
    assert_eq!(s.state.frame_inputs().0.content, stored);
}

#[test]
fn corrupt_tokens_file_moved_aside() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tokens.json"), "{nope").unwrap();
    let cfg = ApiConfig {
        data_dir: dir.path().to_path_buf(),
        unit_id: "u".into(),
        reboot: Arc::new(|| {}),
    };
    let st = AppState::new(
        SettingsStore::open(dir.path()),
        FanClient::connect(&dir.path().join("none.sock"), Duration::from_millis(20)),
        StatsReader::new(dir.path().to_path_buf(), dir.path().to_path_buf()),
    );
    let _ = router(st, cfg);
    assert!(dir.path().join("tokens.json.bad").exists());
    assert!(!dir.path().join("tokens.json").exists());
}
