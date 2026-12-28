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
async fn printer_and_vacuum_blocks_roundtrip_validate_and_clear() {
    let s = start().await;
    let t = s.token().await;
    let before = data_files(&s);
    let (c, r) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({
            "printer": {"state": "printing", "progress_pct": 62, "eta_s": 5400, "layer": 142,
                "layers": 310, "nozzle_c": 215, "bed_c": 60, "stage": "Printing", "thumb_rev": 3},
            "vacuum": {"state": "docked", "activity": "emptying", "battery_pct": 80, "room": "unknown"},
        })),
    )
    .await;
    assert_eq!((c, r["rev"].as_u64()), (200, Some(1)));
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(g["printer"]["state"], "printing");
    assert_eq!(g["printer"]["thumb_rev"], 3);
    assert_eq!(g["vacuum"]["activity"], "emptying");
    assert!(g["vacuum"]["room"].is_null(), "unknown reads as null");
    assert!(g["ages"]["printer"].is_u64() && g["ages"]["vacuum"].is_u64());
    // Too long: refused with the field named, nothing stored.
    let (c, e) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"printer": {"state": "printing", "stage": "x".repeat(65)}})),
    )
    .await;
    assert_eq!((c, e["field"].as_str()), (422, Some("printer.stage")));
    // HA sends null once the entities go unavailable: the block is gone, the other stays.
    let (c, _) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"printer": null})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert!(g["printer"].is_null() && g["vacuum"]["state"] == "docked");
    // Both scenes can be pinned with `show`.
    let (_, cat) = call(&s, &t, Method::GET, "/lw/catalog", None).await;
    let scenes: Vec<&str> = cat["scenes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert!(scenes.contains(&"printer") && scenes.contains(&"vacuum"));
    assert_eq!(data_files(&s), before, "RAM only");
}

#[tokio::test]
async fn ride_block_roundtrips_and_est_ftp_and_the_pin_are_exposed() {
    let s = start().await;
    let t = s.token().await;
    let before = data_files(&s);
    let (c, _) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(
            json!({"ride": {"active": "on", "watts": 180, "cadence_rpm": "unknown",
            "speed_kph": 28.5, "started": "2026-01-01T11:35:00Z", "est_ftp_w": 999}}),
        ),
    )
    .await;
    assert_eq!(c, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(g["ride"]["active"], true);
    assert!(g["ride"]["cadence_rpm"].is_null(), "unknown reads as null");
    assert!(g["ride"]["est_ftp_w"].is_null(), "est_ftp_w is read only");
    assert!(g["ages"]["ride"].is_u64());
    let (c, e) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"ride": {"started": "x".repeat(65)}})),
    )
    .await;
    assert_eq!((c, e["field"].as_str()), (422, Some("ride.started")));
    // The scene and the playlist can be pinned.
    let (_, cat) = call(&s, &t, Method::GET, "/lw/catalog", None).await;
    let has = |k: &str, id: &str| {
        cat[k]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x.as_str() == Some(id) || x["id"].as_str() == Some(id))
    };
    assert!(has("scenes", "ride") && has("scenes", "ridesum"));
    assert!(has("playlists", "lw-ride"));
    assert_eq!(data_files(&s), before, "RAM only");
    // ftp_w is a setting: range-checked, and settings.json omits it again once back at the default.
    for (ftp, want) in [(5000, 422), (49, 422), (250, 200)] {
        let (c, _) = call(
            &s,
            &t,
            Method::PUT,
            "/lw/settings",
            Some(json!({"enabled": true, "ride": {"ftp_w": ftp}})),
        )
        .await;
        assert_eq!(c, want, "{ftp}");
    }
    let (_, g) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(g["ride"]["ftp_w"], 250);
    let path = s._dir.path().join("data/settings.json");
    s.state.flush();
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("\"ftp_w\""));
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": false, "ride": null})),
    )
    .await;
    assert_eq!(c, 200);
    s.state.flush();
    let txt = std::fs::read_to_string(&path).unwrap();
    assert!(!txt.contains("ftp_w") && !txt.contains("living_window"));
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
    assert_eq!(cat["test_cards"].as_array().unwrap().len(), 9);
    assert_eq!(cat["playlists"][0]["id"], "lw-auto");
    let worlds = cat["worlds"].as_array().unwrap();
    assert_eq!(worlds.len(), 100);
    assert_eq!(worlds[0]["id"], "skyline");
    assert_eq!(worlds[0]["style"], "classic");
    // The converted styles follow the classic worlds, ten each.
    let styles: Vec<&str> = worlds[20..]
        .iter()
        .step_by(10)
        .map(|w| w["style"].as_str().unwrap())
        .collect();
    assert_eq!(
        styles,
        [
            "cycled",
            "painted",
            "inside",
            "journeys",
            "papercut",
            "space",
            "tiny",
            "woodblock"
        ]
    );
    assert!(worlds[1]["events"].as_array().unwrap().len() == 4);

    // M3 controls and rotation settings.
    for (b, want) in [
        (json!({"action": "trigger_event"}), 200),
        (json!({"action": "trigger_event", "id": "fish"}), 200),
        (json!({"action": "trigger_event", "id": "nope"}), 422),
        (json!({"action": "pause_events", "on": true}), 200),
        (
            json!({"action": "pause_events", "on": true, "minutes": 0}),
            422,
        ),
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
    // The old pause_events action is an alias of the display pause.
    s.state.frame_inputs();
    let (_, st) = call(&s, &t, Method::GET, "/state", None).await;
    assert_eq!(st["display"]["paused"], true);
    call(
        &s,
        &t,
        Method::POST,
        "/lw/control",
        Some(json!({"action": "pause_events", "on": false})),
    )
    .await;
    s.state.frame_inputs();
    let (_, st) = call(&s, &t, Method::GET, "/state", None).await;
    assert_eq!(st["display"]["paused"], false);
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
        Some(json!({"enabled": true, "rotation": null})),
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
    s.state.flush();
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

fn png(w: u32, h: u32) -> Vec<u8> {
    let img =
        image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 7) as u8, (y * 5) as u8, 120]));
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

async fn put_img(s: &Srv, t: &str, slot: &str, body: Vec<u8>) -> (u16, Value) {
    let r = s
        .http
        .put(s.url(&format!("/lw/images/{slot}")))
        .bearer_auth(t)
        .body(body)
        .send()
        .await
        .unwrap();
    let code = r.status().as_u16();
    (code, r.json().await.unwrap_or(Value::Null))
}

/// Every file under the data dir with its size and mtime.
fn tree(dir: &std::path::Path) -> Vec<(String, u64, std::time::SystemTime)> {
    fn walk(d: &std::path::Path, out: &mut Vec<(String, u64, std::time::SystemTime)>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let m = e.metadata().unwrap();
            if m.is_dir() {
                walk(&e.path(), out);
            } else {
                out.push((
                    e.path().display().to_string(),
                    m.len(),
                    m.modified().unwrap(),
                ));
            }
        }
    }
    let mut v = Vec::new();
    walk(dir, &mut v);
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

#[tokio::test]
async fn images_refused_while_disabled_and_settings_untouched() {
    let s = start().await;
    let t = s.token().await;
    let data = s._dir.path().join("data");
    let before = tree(&data);
    let settings = std::fs::read(data.join("settings.json")).ok();
    let (c, b) = put_img(&s, &t, "now_playing", png(8, 8)).await;
    assert_eq!((c, b["error"].as_str()), (409, Some("lw_disabled")));
    // Media can still be pushed (RAM) and read back; nothing reaches the disk.
    let (c, _) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/state",
        Some(json!({"media": {"state": "playing", "title": "T", "artist": "A"}})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(g["media"]["title"], "T");
    assert!(g["images"]["now_playing"].is_null());
    assert_eq!(tree(&data), before);
    assert_eq!(std::fs::read(data.join("settings.json")).ok(), settings);
}

#[tokio::test]
async fn image_upload_limits_treatment_and_no_disk_writes() {
    let s = start().await;
    let t = s.token().await;
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    assert_eq!(c, 200);
    let data = s._dir.path().join("data");
    let before = tree(&data);
    assert_eq!(put_img(&s, &t, "nope", png(8, 8)).await.0, 404);
    assert_eq!(put_img(&s, &t, "gallery", b"hello".to_vec()).await.0, 415);
    let bmp = b"BM\x1e\0\0\0\0\0\0\0\x1a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
    assert_eq!(put_img(&s, &t, "gallery", bmp).await.0, 415);
    let mut big = png(8, 8);
    big.resize((4 << 20) + 1, 0);
    assert_eq!(put_img(&s, &t, "now_playing", big).await.0, 413);
    let (c, a) = put_img(&s, &t, "now_playing", png(300, 200)).await;
    assert_eq!((c, a["slot"].as_str()), (202, Some("now_playing")));
    let rev = a["rev"].as_u64().unwrap();
    assert_eq!(put_img(&s, &t, "gallery", png(400, 100)).await.0, 202);
    let mut info = Value::Null;
    for _ in 0..200 {
        let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
        if !g["images"]["now_playing"].is_null() && !g["images"]["gallery"].is_null() {
            info = g["images"].clone();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    assert_eq!(info["now_playing"]["rev"].as_u64(), Some(rev));
    assert_eq!(
        (
            info["now_playing"]["w"].as_u64(),
            info["now_playing"]["h"].as_u64()
        ),
        (Some(56), Some(56))
    );
    assert_eq!(
        (info["gallery"]["w"].as_u64(), info["gallery"]["h"].as_u64()),
        (Some(136), Some(68))
    );
    assert_eq!(info["printer"], Value::Null);
    assert_eq!(tree(&data), before, "no SD writes");
    // Disabling drops every image and refuses new ones.
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": false})),
    )
    .await;
    assert_eq!(c, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert!(g["images"]["now_playing"].is_null());
    assert_eq!(put_img(&s, &t, "now_playing", png(8, 8)).await.0, 409);
}

const KEY: &str = "sk_test_0123456789";

async fn lw_put(s: &Srv, t: &str, body: Value) -> (u16, Value) {
    call(s, t, Method::PUT, "/lw/settings", Some(body)).await
}

fn mosaic(key: Option<&str>) -> Value {
    let mut m = json!({"base_url": "http://mosaic.invalid", "group_id": "grp1"});
    if let Some(k) = key {
        m["api_key"] = json!(k);
    }
    m
}

#[tokio::test]
async fn mosaic_key_is_write_only_and_the_client_follows_the_settings() {
    let s = start().await;
    let t = s.token().await;
    let disk = s._dir.path().join("data/settings.json");
    let (c, v) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "mosaic": mosaic(Some(KEY)), "images": {"allowed_hosts": ["cdn.invalid"]}}),
    )
    .await;
    assert_eq!(c, 200, "{v}");
    assert_eq!(v["mosaic"]["has_api_key"], true);
    assert!(v["mosaic"].get("api_key").is_none());
    assert_eq!(v["mosaic"]["endpoint_id"], "pi-matrix");
    // Stored on the unit, returned nowhere.
    s.state.flush();
    assert!(std::fs::read_to_string(&disk).unwrap().contains(KEY));
    for p in ["/lw/settings", "/lw/state", "/backup"] {
        let r = s.http.get(s.url(p)).bearer_auth(&t).send().await.unwrap();
        let txt = r.text().await.unwrap();
        assert!(!txt.contains(KEY), "{p} leaks the key");
    }
    let (_, st) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert!(st["mosaic"]["state"].is_string(), "{st}");
    assert_eq!(st["mosaic"]["connected"], false);
    // A PUT without a key keeps it; clear_api_key forgets it and stops the client.
    let (_, v) = lw_put(&s, &t, json!({"enabled": true, "mosaic": mosaic(None)})).await;
    assert_eq!(v["mosaic"]["has_api_key"], true);
    assert_eq!(s.state.settings.get().living_window.mosaic.api_key, KEY);
    let mut m = mosaic(None);
    m["clear_api_key"] = json!(true);
    let (_, v) = lw_put(&s, &t, json!({"enabled": true, "mosaic": m})).await;
    assert!(v["mosaic"].get("has_api_key").is_none() || v["mosaic"]["has_api_key"] == false);
    let (_, st) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert!(st["mosaic"].is_null());
    s.state.flush();
    assert!(!std::fs::read_to_string(&disk).unwrap().contains(KEY));
}

#[tokio::test]
async fn mosaic_runs_only_while_enabled_and_fully_configured() {
    let s = start().await;
    let t = s.token().await;
    let disk = s._dir.path().join("data/settings.json");
    let mosaic_state =
        || async { call(&s, &t, Method::GET, "/lw/state", None).await.1["mosaic"].clone() };
    // Default blocks are omitted from settings.json, so the file does not change.
    lw_put(&s, &t, json!({"enabled": false})).await;
    s.state.flush();
    let plain = std::fs::read_to_string(&disk).unwrap();
    for k in ["mosaic", "gallery", "images", "api_key"] {
        assert!(!plain.contains(k), "{k} written while default");
    }
    lw_put(
        &s,
        &t,
        json!({"enabled": false, "mosaic": {}, "gallery": {}, "images": {}}),
    )
    .await;
    s.state.flush();
    assert!(
        std::fs::read_to_string(&disk).unwrap() == plain,
        "settings bytes changed"
    );
    // Disabled but configured: no task.
    let (c, _) = lw_put(
        &s,
        &t,
        json!({"enabled": false, "mosaic": mosaic(Some(KEY))}),
    )
    .await;
    assert_eq!(c, 200);
    assert!(mosaic_state().await.is_null());
    // Enabled but a field missing: no task.
    for m in [
        json!({"group_id": "g", "api_key": KEY}),
        json!({"base_url": "http://mosaic.invalid", "api_key": KEY}),
        json!({"base_url": "http://mosaic.invalid", "group_id": "g", "clear_api_key": true}),
    ] {
        lw_put(&s, &t, json!({"enabled": true, "mosaic": null})).await;
        lw_put(&s, &t, json!({"enabled": true, "mosaic": m})).await;
        assert!(mosaic_state().await.is_null());
    }
    lw_put(
        &s,
        &t,
        json!({"enabled": true, "mosaic": mosaic(Some(KEY))}),
    )
    .await;
    assert!(mosaic_state().await.is_object());
    // Disabling stops it and drops the images.
    lw_put(
        &s,
        &t,
        json!({"enabled": false, "mosaic": mosaic(Some(KEY))}),
    )
    .await;
    assert!(mosaic_state().await.is_null());
}

#[tokio::test]
async fn mosaic_gallery_and_image_settings_are_validated() {
    let s = start().await;
    let t = s.token().await;
    let bad = |m: Value| json!({"enabled": true, "mosaic": m});
    for m in [
        json!({"base_url": "ftp://x"}),
        json!({"base_url": "http://x/path"}),
        json!({"base_url": "http://u@x"}),
        json!({"group_id": "a b"}),
        json!({"endpoint_id": ""}),
        json!({"api_key": "has space"}),
        json!({"api_key": "x".repeat(300)}),
    ] {
        let (c, _) = lw_put(&s, &t, bad(m.clone())).await;
        assert_eq!(c, 422, "{m}");
    }
    let nine: Vec<String> = (0..9).map(|i| format!("h{i}.invalid")).collect();
    let (c, _) = lw_put(&s, &t, json!({"images": {"allowed_hosts": nine}})).await;
    assert_eq!(c, 422);
    let (c, _) = lw_put(&s, &t, json!({"images": {"allowed_hosts": ["bad host"]}})).await;
    assert_eq!(c, 422);
    let (c, v) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"palette": "fixed", "dither": "fs", "portrait": "skip", "shadow_gamma": 0.5}}),
    )
    .await;
    assert_eq!(
        (
            c,
            v["gallery"]["palette"].as_str(),
            v["gallery"]["dither"].as_str(),
            v["gallery"]["portrait"].as_str()
        ),
        (200, Some("fixed"), Some("floyd_steinberg"), Some("skip"))
    );
    let (_, v) = lw_put(&s, &t, json!({"enabled": true, "gallery": null})).await;
    assert_eq!(
        (
            v["gallery"]["palette"].as_str(),
            v["gallery"]["portrait"].as_str()
        ),
        (Some("adaptive"), Some("crop_fit"))
    );
    assert!(v["gallery"].get("shadow_gamma").is_some_and(|g| g == 0.85));
    assert_eq!(v["gallery"]["auto_levels"], true);
    for bad in [
        json!({"shadow_gamma": 0.2}),
        json!({"floor_day": 0.9}),
        json!({"portrait_crop_aspect": "2:1"}),
        json!({"bar_darken": 90}),
        json!({"motion_speed": 9.0}),
    ] {
        let (c, _) = lw_put(&s, &t, json!({"enabled": true, "gallery": bad})).await;
        assert_eq!(c, 422);
    }
}

#[tokio::test]
async fn gallery_photo_is_retreated_when_the_palette_changes() {
    let s = start().await;
    let t = s.token().await;
    lw_put(&s, &t, json!({"enabled": true})).await;
    let (c, ack) = put_img(&s, &t, "gallery", png(300, 200)).await;
    assert_eq!(c, 202);
    let store = s.state.lw_data().0.images.0.clone();
    let wait = |f: &dyn Fn() -> bool| {
        for _ in 0..200 {
            if f() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("timeout");
    };
    wait(&|| store.get(pi_matrix::lw::image::Slot::Gallery).is_some());
    let (rev, fixed) = store.get(pi_matrix::lw::image::Slot::Gallery).unwrap();
    assert_eq!(Some(rev), ack["rev"].as_u64());
    assert_eq!(fixed.pal.len(), 24);
    lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"palette": "fixed"}}),
    )
    .await;
    wait(&|| {
        store
            .get(pi_matrix::lw::image::Slot::Gallery)
            .is_some_and(|g| g.1.pal.len() == 32)
    });
    // Same photo, same revision: no new-image interrupt.
    assert_eq!(
        store.get(pi_matrix::lw::image::Slot::Gallery).unwrap().0,
        rev
    );
}

#[tokio::test]
async fn gallery_group_new_settings_validate_and_reset() {
    let s = start().await;
    let t = s.token().await;
    let (c, v) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"landscape": "fit", "bar_fill": "solid_dominant", "bar_darken": 60, "focus": "upper_third", "dither": "none", "dither_strength": 0.5, "min_hold_s": 20, "motion": "follow_mosaic", "motion_speed": 2.0, "portrait_crop_aspect": 0.8, "landscape_threshold": 1.5}}),
    )
    .await;
    assert_eq!(c, 200);
    let g = &v["gallery"];
    assert_eq!(
        (
            g["landscape"].as_str(),
            g["motion"].as_str(),
            g["portrait_crop_aspect"].as_str()
        ),
        (Some("fit"), Some("follow_mosaic"), Some("4:5"))
    );
    for bad in [
        json!({"landscape_threshold": 3.0}),
        json!({"dither_strength": 2.0}),
        json!({"min_hold_s": 99999}),
        json!({"motion": "spin"}),
    ] {
        let (c, _) = lw_put(&s, &t, json!({"enabled": true, "gallery": bad})).await;
        assert_eq!(c, 422);
    }
    let (c, _) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"motion": "ken_burns", "brightness": 0.1, "saturation": 1.5, "colors": 40, "sharpen": 0.6}}),
    )
    .await;
    assert_eq!(c, 200);
    for bad in [
        json!({"colors": 4}),
        json!({"brightness": 0.5}),
        json!({"saturation": 3.0}),
    ] {
        let (c, _) = lw_put(&s, &t, json!({"enabled": true, "gallery": bad})).await;
        assert_eq!(c, 422);
    }
    let (c, v) = call(&s, &t, Method::POST, "/lw/gallery/reset", None).await;
    assert_eq!(c, 200);
    for k in ["brightness", "saturation", "colors", "sharpen"] {
        assert!(v["gallery"].get(k).is_some(), "{k}");
    }
    assert_eq!(v["gallery"]["colors"], 24);
    assert_eq!(v["gallery"]["saturation"], 1.0);
    assert_eq!(
        (v["enabled"].clone(), v["gallery"]["motion"].as_str()),
        (json!(true), Some("off"))
    );
}

#[tokio::test]
async fn look_presets_in_catalog_and_applied_on_put() {
    let s = start().await;
    let t = s.token().await;
    let (c, v) = call(&s, &t, Method::GET, "/lw/catalog", None).await;
    assert_eq!(c, 200);
    let ids: Vec<_> = v["looks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids, ["natural", "vivid", "pixel_art", "custom"]);
    assert_eq!(v["looks"][1]["fields"]["saturation"], 1.3);
    assert!(v["looks"][3]["fields"].is_null());
    let (_, v) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(v["gallery"]["look"], "pixel_art");
    let (c, v) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"look": "natural"}}),
    )
    .await;
    assert_eq!(c, 200);
    assert_eq!(v["gallery"]["style"], "faithful");
    assert_eq!(v["gallery"]["look"], "natural");
    let (_, v) = lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"look": "natural", "style": "faithful", "tone_map": "hable", "sharpen": 0.2, "highlight_rolloff": 0.2, "auto_levels_strength": 0.6, "saturation": 1.1}}),
    )
    .await;
    assert_eq!(v["gallery"]["look"], "custom");
}

#[tokio::test]
async fn lw_settings_put_is_a_merge_patch() {
    let s = start().await;
    let t = s.token().await;
    let disk = s._dir.path().join("data/settings.json");
    let full = json!({
        "enabled": true, "dryer_typical_min": 90,
        "floor": {"day": 0.1, "adaptive": false},
        "mosaic": mosaic(Some(KEY)),
        "gallery": {"look": "custom"},
        "time": {"primary": ["a.invalid"], "backup": ["b.invalid", "c.invalid"]},
    });
    let (c, before) = lw_put(&s, &t, full).await;
    assert_eq!(c, 200, "{before}");
    // Only `time` sent: every other setting stays, and arrays replace.
    let (c, v) = lw_put(&s, &t, json!({"time": {"backup": ["d.invalid"]}})).await;
    assert_eq!(c, 200, "{v}");
    assert_eq!(v["time"]["backup"], json!(["d.invalid"]));
    assert_eq!(v["time"]["primary"], json!(["a.invalid"]));
    for k in ["enabled", "dryer_typical_min", "floor", "mosaic", "gallery"] {
        assert_eq!(v[k], before[k], "{k}");
    }
    // Nested: one floor field.
    let (_, v) = lw_put(&s, &t, json!({"floor": {"adaptive": true}})).await;
    assert_eq!(v["floor"]["adaptive"], true);
    assert_eq!(v["floor"]["day"], before["floor"]["day"]);
    // null resets to the default.
    let (c, v) = lw_put(
        &s,
        &t,
        json!({"dryer_typical_min": null, "floor": {"day": null}}),
    )
    .await;
    assert_eq!(c, 200, "{v}");
    assert!(v["dryer_typical_min"].is_null(), "omitted while default");
    assert_eq!(v["floor"]["day"], pi_matrix::models::LwFloor::default().day);
    assert_eq!(v["floor"]["adaptive"], true);
    // Invalid merged result: 422 and nothing changes.
    s.state.flush();
    let stored = std::fs::read_to_string(&disk).unwrap();
    let (c, e) = lw_put(
        &s,
        &t,
        json!({"dryer_typical_min": 9999, "time": {"primary": []}}),
    )
    .await;
    assert_eq!(c, 422, "{e}");
    let (c, _) = lw_put(&s, &t, json!([1])).await;
    assert_eq!(c, 422);
    let (_, g) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert!(g["dryer_typical_min"].is_null());
    assert_eq!(g["time"]["primary"], json!(["a.invalid"]));
    s.state.flush();
    assert_eq!(std::fs::read_to_string(&disk).unwrap(), stored);
    // The key is neither exposed nor clobbered by patches that touch mosaic.
    let (_, v) = lw_put(&s, &t, json!({"mosaic": {"group_id": "grp2"}})).await;
    assert_eq!(v["mosaic"]["group_id"], "grp2");
    assert_eq!(v["mosaic"]["has_api_key"], true);
    assert!(!v.to_string().contains(KEY));
    assert_eq!(s.state.settings.get().living_window.mosaic.api_key, KEY);
    let (_, v) = lw_put(&s, &t, json!({"mosaic": {"has_api_key": false}})).await;
    assert_eq!(v["mosaic"]["has_api_key"], true);
    // PATCH is an alias.
    let (c, v) = call(
        &s,
        &t,
        Method::PATCH,
        "/lw/settings",
        Some(json!({"enabled": false})),
    )
    .await;
    assert_eq!((c, v["enabled"].as_bool()), (200, Some(false)), "{v}");
    assert_eq!(v["floor"]["adaptive"], true);
}

#[tokio::test]
async fn lw_settings_patch_keeps_disable_handling() {
    let s = start().await;
    let t = s.token().await;
    lw_put(
        &s,
        &t,
        json!({"enabled": true, "gallery": {"look": "custom"}}),
    )
    .await;
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/strip",
        Some(json!({"on": true, "effect": "scene"})),
    )
    .await;
    assert_eq!(c, 200);
    let (c, _) = lw_put(&s, &t, json!({"enabled": false})).await;
    assert_eq!(c, 200);
    let (_, st) = call(&s, &t, Method::GET, "/state", None).await;
    assert_eq!(st["strip"]["effect"], "solid");
    assert_eq!(st["strip"]["on"], true);
}

#[test]
fn concurrent_lw_patches_lose_no_updates() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let s = rt.block_on(start());
    for i in 0..20u32 {
        let (a, b) = (s.state.clone(), s.state.clone());
        let ta =
            std::thread::spawn(move || a.patch_lw_settings(json!({"dryer_typical_min": 100 + i})));
        let tb = std::thread::spawn(move || {
            b.patch_lw_settings(json!({"temp_unit": if i % 2 == 0 { "f" } else { "c" }}))
        });
        ta.join().unwrap().unwrap();
        tb.join().unwrap().unwrap();
        let lw = s.state.settings.get().living_window;
        assert_eq!(lw.dryer_typical_min, 100 + i);
        assert_eq!(
            serde_json::to_value(lw.temp_unit).unwrap(),
            if i % 2 == 0 { "f" } else { "c" }
        );
    }
}

#[tokio::test]
async fn display_step_drives_lw_scene_and_world() {
    let s = start().await;
    let t = s.token().await;
    let step = |b: Value| call(&s, &t, Method::POST, "/display/step", Some(b));
    let (c, _) = call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true})),
    )
    .await;
    assert_eq!(c, 200);
    let panel =
        json!({"on": true, "brightness": 40, "content": {"type": "playlist", "id": "lw-home"}});
    let (c, _) = call(&s, &t, Method::PUT, "/panel", Some(panel)).await;
    assert_eq!(c, 200);
    s.state.frame_inputs();
    let (c, a) = step(json!({"direction": "next"})).await;
    assert_eq!((c, a["target"].as_str()), (200, Some("scene")));
    let (c, _) = step(json!({"direction": "prev", "target": "scene"})).await;
    assert_eq!(c, 200);
    assert_eq!(
        step(json!({"direction": "next", "target": "page"})).await.0,
        409
    );
    // A fixed world steps too.
    let (c, a) = step(json!({"direction": "next", "target": "world"})).await;
    assert_eq!((c, a["target"].as_str()), (200, Some("world")));
    let rot = json!({"mode": "random_loop", "pool": ["skyline", "lakeside"]});
    call(
        &s,
        &t,
        Method::PUT,
        "/lw/settings",
        Some(json!({"enabled": true, "rotation": rot})),
    )
    .await;
    let (c, a) = step(json!({"direction": "next", "target": "world"})).await;
    assert_eq!((c, a["target"].as_str()), (200, Some("world")));
    // With no history it goes to another world.
    assert_eq!(
        step(json!({"direction": "prev", "target": "world"}))
            .await
            .0,
        200
    );
}

#[tokio::test]
async fn display_step_auto_follows_what_shows() {
    use pi_matrix::lw::LwStatus;
    let s = start().await;
    let t = s.token().await;
    let step = |b: Value| call(&s, &t, Method::POST, "/display/step", Some(b));
    let settings = |rot: Value| {
        call(
            &s,
            &t,
            Method::PUT,
            "/lw/settings",
            Some(json!({"enabled": true, "rotation": rot})),
        )
    };
    assert_eq!(settings(json!({"mode": "fixed"})).await.0, 200);
    let panel =
        json!({"on": true, "brightness": 40, "content": {"type": "playlist", "id": "lw-home"}});
    assert_eq!(
        call(&s, &t, Method::PUT, "/panel", Some(panel)).await.0,
        200
    );
    s.state.frame_inputs();
    let show = |scene: &str, len| {
        s.state.publish_lw(&LwStatus {
            scene: scene.into(),
            loop_index: Some(0),
            loop_len: Some(len),
            ..LwStatus::default()
        })
    };
    for dir in ["next", "prev"] {
        show("weather", 1);
        let (c, a) = step(json!({"direction": dir})).await;
        assert_eq!((c, a["target"].as_str()), (200, Some("world")));
    }
    show("almanac", 2);
    let (c, a) = step(json!({"direction": "next", "target": "auto"})).await;
    assert_eq!((c, a["target"].as_str()), (200, Some("scene")));
    // One world to choose from: the step still changes the world.
    let one = json!({"mode": "random_loop", "pool": ["skyline"]});
    assert_eq!(settings(one).await.0, 200);
    for (len, target) in [(2, "auto"), (1, "auto"), (1, "world")] {
        show("weather", len);
        let (c, a) = step(json!({"direction": "next", "target": target})).await;
        assert_eq!((c, a["target"].as_str()), (200, Some("world")));
    }
    // One scene: nothing for a scene step to move to.
    assert_eq!(
        step(json!({"direction": "next", "target": "scene"}))
            .await
            .0,
        409
    );
    // Under an alert the loop is hidden: nothing moves.
    show("alert", 2);
    for target in ["auto", "scene", "world"] {
        let (c, _) = step(json!({"direction": "next", "target": target})).await;
        assert_eq!(c, 409, "{target}");
    }
}

#[tokio::test]
async fn worlds_in_a_row_is_validated_and_kept() {
    let s = start().await;
    let t = s.token().await;
    let put = |n: i64| {
        call(
            &s,
            &t,
            Method::PUT,
            "/lw/settings",
            Some(json!({"rotation": {"mode": "random_loop", "worlds_in_a_row": n}})),
        )
    };
    for bad in [0, 21] {
        let (c, e) = put(bad).await;
        assert_eq!(c, 422, "{bad}");
        assert_eq!(e["field"], "rotation.worlds_in_a_row");
    }
    assert_eq!(put(20).await.0, 200);
    let (_, g) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(g["rotation"]["worlds_in_a_row"], 20);
}
