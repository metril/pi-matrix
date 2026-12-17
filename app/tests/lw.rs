mod common;

use common::{start, Srv};
use pi_matrix::display::Drawable;
use pi_matrix::engine::EngineInputs as _;
use pi_matrix::lw::LwMode;
use reqwest::Method;
use serde_json::{json, Value};

async fn call(s: &Srv, t: &str, m: Method, path: &str, body: Option<Value>) -> (u16, Value) {
    let mut r = s.http.request(m, s.url(path)).bearer_auth(t);
    if let Some(b) = body {
        r = r.json(&b);
    }
    let r = r.send().await.unwrap();
    let code = r.status().as_u16();
    (code, r.json().await.unwrap_or(Value::Null))
}

fn data_files(s: &Srv) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(s._dir.path().join("data"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[tokio::test]
async fn disabled_by_default_and_ram_only() {
    let s = start().await;
    let t = s.token().await;
    let before = data_files(&s);
    let (c, st) = call(&s, &t, Method::GET, "/state", None).await;
    assert_eq!(c, 200);
    assert!(st["lw"].is_null());
    assert!(st["boot_id"].as_str().is_some_and(|b| !b.is_empty()));
    assert!(st["time"]["state"].is_string());
    let fi = s.state.frame_inputs();
    assert!(fi.lw.is_none());
    // Pushing data and reading it back writes nothing.
    let (c, r) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/state",
        Some(json!({"site": {"lat": 41.0, "lon": -72.0}, "lights_on": true})),
    )
    .await;
    assert_eq!((c, r["rev"].as_u64()), (200, Some(1)));
    assert_eq!(data_files(&s), before);
    assert!(s.state.frame_inputs().lw.is_none());
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(g["site"]["lat"], 41.0);
    assert_eq!(g["lights_on"], true);
    assert!(g["derived"].is_null());
}

#[tokio::test]
async fn patch_merges_and_derives() {
    let s = start().await;
    let t = s.token().await;
    let now = "2099-01-01T00:00:00Z";
    let (c, _) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"weather": {"condition": "rainy", "temp_c": 12.4,
            "today": {"hi_c": 17, "lo_c": 9},
            "hourly": [{"t": now, "condition": "sunny"}]}, "night_force": "unknown",
            "air": {"indoor_pm25": 3}})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(g["derived"]["wx"], "rain");
    assert_eq!(g["derived"]["caption"], "RAIN NOW");
    assert_eq!(g["derived"]["hi_lo_c"], json!([17.0, 9.0]));
    assert!(g["night_force"].is_null());
    // Null clears one block and keeps the rest.
    call(
        &s,
        &t,
        Method::PUT,
        "/lw/state",
        Some(json!({"lights_on": false})),
    )
    .await;
    let (_, r) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"weather": null})),
    )
    .await;
    assert_eq!(r["rev"], 3);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert!(g["weather"].is_null() && g["derived"].is_null());
    assert_eq!(g["lights_on"], false);
    // Limits.
    for body in [
        json!({"weather": {"condition": "x".repeat(65)}}),
        json!({"weather": {"hourly": [{"t": "bad"}]}}),
        json!({"site": {"lat": 100.0, "lon": 0.0}}),
    ] {
        let (c, _) = call(&s, &t, Method::PATCH, "/lw/state", Some(body)).await;
        assert_eq!(c, 422);
    }
}

#[tokio::test]
async fn control_gating_and_test_card() {
    let s = start().await;
    let t = s.token().await;
    for b in [
        json!({"action": "next_scene"}),
        json!({"action": "show", "scene": "weather"}),
    ] {
        let (c, _) = call(&s, &t, Method::POST, "/lw/control", Some(b)).await;
        assert_eq!(c, 409);
    }
    let (c, _) = call(
        &s,
        &t,
        Method::POST,
        "/lw/control",
        Some(json!({"action": "test_card", "id": "nope"})),
    )
    .await;
    assert_eq!(c, 422);
    let (c, _) = call(
        &s,
        &t,
        Method::POST,
        "/lw/control",
        Some(json!({"action": "test_card", "id": "seam", "hold_s": 30})),
    )
    .await;
    assert_eq!(c, 200);
    let fi = s.state.frame_inputs();
    assert!(fi.panel.on);
    assert!(fi.lw.is_some());
    assert!(matches!(fi.shown, Drawable::Lw(LwMode::TestCard { ref id, .. }) if id == "seam"));
    let (c, _) = call(
        &s,
        &t,
        Method::POST,
        "/lw/control",
        Some(json!({"action": "release"})),
    )
    .await;
    assert_eq!(c, 200);
    let fi = s.state.frame_inputs();
    assert!(fi.lw.is_none());
    assert!(!matches!(fi.shown, Drawable::Lw(_)));
}

#[tokio::test]
async fn enable_disable_restores_content_and_strip() {
    let s = start().await;
    let t = s.token().await;
    let strip =
        json!({"on": true, "brightness": 50, "color": {"r":1,"g":2,"b":3}, "effect": "scene"});
    let (c, _) = call(&s, &t, Method::PUT, "/strip", Some(strip.clone())).await;
    assert_eq!(c, 422);
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/panel",
        Some(
            json!({"on": true, "brightness": 40, "content": {"type": "playlist", "id": "lw-auto"}}),
        ),
    )
    .await;
    assert_eq!(c, 422);
    let (_, cap) = call(&s, &t, Method::GET, "/capabilities", None).await;
    assert!(!cap["strip_effects"]
        .as_array()
        .unwrap()
        .contains(&json!("scene")));

    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/panel",
        Some(json!({"on": true, "brightness": 40, "content": {"type": "test_pattern"}})),
    )
    .await;
    assert_eq!(c, 200);
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, cap) = call(&s, &t, Method::GET, "/capabilities", None).await;
    assert!(cap["strip_effects"]
        .as_array()
        .unwrap()
        .contains(&json!("scene")));
    assert!(s.state.frame_inputs().lw.is_some());
    let (c, _) = call(&s, &t, Method::PUT, "/strip", Some(strip)).await;
    assert_eq!(c, 200);
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/panel",
        Some(json!({"on": true, "brightness": 40, "content": {"type": "playlist", "id": "lw-night"}})),
    )
    .await;
    assert_eq!(c, 200);
    let (c, _) = call(
        &s,
        &t,
        Method::POST,
        "/lw/control",
        Some(json!({"action": "next_scene"})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, cat) = call(&s, &t, Method::GET, "/lw/catalog", None).await;
    assert_eq!(cat["test_cards"].as_array().unwrap().len(), 8);
    assert_eq!(cat["playlists"][0]["id"], "lw-auto");
    let worlds = cat["worlds"].as_array().unwrap();
    assert_eq!(worlds.len(), 20);
    assert_eq!(worlds[0]["id"], "skyline");
    assert!(worlds[1]["events"].as_array().unwrap().len() == 4);

    // M3 controls and rotation settings.
    for (b, want) in [
        (json!({"action": "trigger_event"}), 200),
        (json!({"action": "trigger_event", "id": "fish"}), 200),
        (json!({"action": "trigger_event", "id": "nope"}), 422),
        (json!({"action": "pause_events", "on": true}), 200),
        (
            json!({"action": "show", "scene": "weather", "world": "lakeside"}),
            200,
        ),
        (
            json!({"action": "show", "scene": "weather", "world": "nope"}),
            422,
        ),
    ] {
        let (c, _) = call(&s, &t, Method::POST, "/lw/control", Some(b.clone())).await;
        assert_eq!(c, want, "{b}");
    }
    for (rot, want) in [
        (json!({"mode": "season"}), 200),
        (json!({"mode": "daily_shuffle", "pool": []}), 422),
        (json!({"mode": "fixed", "fixed_world": "nope"}), 422),
        (json!({"pool": ["tide", "tide2"]}), 422),
    ] {
        let (c, _) = call(
            &s,
            &t,
            Method::PUT,
            "/lw/settings",
            Some(json!({"enabled": true, "rotation": rot})),
        )
        .await;
        assert_eq!(c, want, "{rot}");
    }
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    assert_eq!(c, 200);

    // Disable: the panel returns to the saved content and the strip to solid.
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": false})),
    )
    .await;
    assert_eq!(c, 200);
    let st = s.state.snapshot();
    assert_eq!(st.panel.content, pi_matrix::models::Content::TestPattern);
    assert_eq!(st.strip.effect, pi_matrix::models::StripEffect::Solid);
    assert!(s.state.frame_inputs().lw.is_none());
    // Back to the default: the file no longer mentions living_window.
    let txt = std::fs::read_to_string(s._dir.path().join("data/settings.json")).unwrap();
    assert!(!txt.contains("living_window"));
}

#[tokio::test]
async fn disable_without_saved_content_goes_blank() {
    let s = start().await;
    let t = s.token().await;
    // Simulate settings loaded with an lw playlist but no saved content.
    call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    call(
        &s,
        &t,
        Method::PUT,
        "/panel",
        Some(
            json!({"on": true, "brightness": 40, "content": {"type": "playlist", "id": "lw-home"}}),
        ),
    )
    .await;
    call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": false})),
    )
    .await;
    assert_eq!(
        s.state.snapshot().panel.content,
        pi_matrix::models::Content::Blank
    );
}

#[tokio::test]
async fn time_endpoint_matches_state() {
    let s = start().await;
    let t = s.token().await;
    let (c, tm) = call(&s, &t, Method::GET, "/lw/time", None).await;
    assert_eq!(c, 200);
    assert!(tm["synced"].is_boolean() && tm["state"].is_string());
}

#[tokio::test]
async fn get_settings_always_includes_rotation() {
    let s = start().await;
    let t = s.token().await;
    let (c, v) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(c, 200);
    assert_eq!(v["rotation"]["mode"], "fixed");
    assert_eq!(v["rotation"]["fixed_world"], "skyline");
    let (_, v) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    assert_eq!(v["rotation"]["mode"], "fixed");
}
