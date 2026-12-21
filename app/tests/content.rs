use futures_util::StreamExt;
use pi_matrix::engine::EngineInputs;
mod common;
use common::{start, Srv};
use reqwest::StatusCode;
use serde_json::{json, Value};
use std::time::Duration;

fn page(id: &str) -> Value {
    json!({"id": id, "name": "P", "duration_s": 5, "type": "text",
        "text": "hi", "color": {"r": 255, "g": 255, "b": 255}, "icon": null})
}

fn playlist(id: &str, pages: &[&str]) -> Value {
    json!({"id": id, "name": "L",
        "items": pages.iter().map(|p| json!({"page": p, "duration_s": null})).collect::<Vec<_>>()})
}

fn png() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

async fn put(s: &Srv, t: &str, path: &str, body: &Value) -> reqwest::Response {
    s.http
        .put(s.url(path))
        .bearer_auth(t)
        .json(body)
        .send()
        .await
        .unwrap()
}

async fn delete(s: &Srv, t: &str, path: &str) -> reqwest::Response {
    s.http
        .delete(s.url(path))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
}

async fn upload(s: &Srv, t: &str, bytes: Vec<u8>) -> reqwest::Response {
    s.http
        .post(s.url("/media?name=pic"))
        .bearer_auth(t)
        .body(bytes)
        .send()
        .await
        .unwrap()
}

async fn get_json(s: &Srv, t: &str, path: &str) -> Value {
    s.http
        .get(s.url(path))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

#[tokio::test]
async fn page_crud_and_event() {
    let s = start().await;
    let t = s.token().await;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events?token={t}", s.addr))
            .await
            .unwrap();
    ws.next().await.unwrap().unwrap(); // full state
    let r = put(&s, &t, "/pages/a", &page("a")).await;
    assert_eq!(r.status(), 201);
    assert_eq!(r.json::<Value>().await.unwrap(), page("a"));
    let seen = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let m = ws.next().await.unwrap().unwrap();
            if m.to_string().contains("\"library\"") {
                return m.to_string();
            }
        }
    })
    .await
    .unwrap();
    assert!(seen.contains("revision"));
    assert_eq!(put(&s, &t, "/pages/a", &page("a")).await.status(), 200);
    assert_eq!(get_json(&s, &t, "/pages").await, json!([page("a")]));
    assert_eq!(delete(&s, &t, "/pages/a").await.status(), 204);
    assert_eq!(delete(&s, &t, "/pages/a").await.status(), 404);
    assert_eq!(get_json(&s, &t, "/pages").await, json!([]));
}

#[tokio::test]
async fn path_body_id_mismatch_422() {
    let s = start().await;
    let t = s.token().await;
    let r = put(&s, &t, "/pages/b", &page("a")).await;
    assert_eq!(r.status(), 422);
    assert_eq!(r.json::<Value>().await.unwrap()["field"], "id");
    let r = put(&s, &t, "/playlists/b", &playlist("a", &[])).await;
    assert_eq!(r.status(), 422);
    assert_eq!(get_json(&s, &t, "/pages").await, json!([]));
}

#[tokio::test]
async fn get_page_and_put_keeps_live_data_when_only_other_fields_change() {
    let s = start().await;
    let t = s.token().await;
    let v = json!({"id": "v", "name": "V", "duration_s": 5, "type": "value", "label": "T",
        "value": "1", "unit": "C", "color": {"r": 1, "g": 2, "b": 3}, "icon": null});
    assert_eq!(put(&s, &t, "/pages/v", &v).await.status(), 201);
    assert_eq!(get_json(&s, &t, "/pages/v").await["value"], "1");
    let r = s
        .http
        .patch(s.url("/pages/v/data"))
        .bearer_auth(&t)
        .json(&json!({"value": "42"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(get_json(&s, &t, "/pages/v").await["value"], "42");
    // A stale copy (the saved value) with a new name keeps the live value.
    let stale = json!({"id": "v", "name": "Renamed", "duration_s": 5, "type": "value",
        "label": "T", "value": "1", "unit": "C", "color": {"r": 1, "g": 2, "b": 3}, "icon": null});
    assert_eq!(put(&s, &t, "/pages/v", &stale).await.status(), 200);
    let now = get_json(&s, &t, "/pages/v").await;
    assert_eq!(
        (now["name"].as_str(), now["value"].as_str()),
        (Some("Renamed"), Some("42"))
    );
    // A changed value is an edit and wins.
    let edit = json!({"id": "v", "name": "Renamed", "duration_s": 5, "type": "value",
        "label": "T", "value": "7", "unit": "C", "color": {"r": 1, "g": 2, "b": 3}, "icon": null});
    assert_eq!(put(&s, &t, "/pages/v", &edit).await.status(), 200);
    assert_eq!(get_json(&s, &t, "/pages/v").await["value"], "7");
    let r = s
        .http
        .get(s.url("/pages/zz"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
}

#[tokio::test]
async fn patch_value_shows_in_get() {
    let s = start().await;
    let t = s.token().await;
    let v = json!({"id": "v", "name": "V", "duration_s": 5, "type": "value", "label": "T",
        "value": "1", "unit": "C", "color": {"r": 1, "g": 2, "b": 3}, "icon": null});
    assert_eq!(put(&s, &t, "/pages/v", &v).await.status(), 201);
    let r = s
        .http
        .patch(s.url("/pages/v/data"))
        .bearer_auth(&t)
        .json(&json!({"value": "42"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["value"], "42");
    assert_eq!(get_json(&s, &t, "/pages").await[0]["value"], "42");
    let r = s
        .http
        .patch(s.url("/pages/v/data"))
        .bearer_auth(&t)
        .json(&json!({"percent": 5}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
    let r = s
        .http
        .patch(s.url("/pages/zz/data"))
        .bearer_auth(&t)
        .json(&json!({"value": "1"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 404);
}

#[tokio::test]
async fn upload_png_then_fetch_bytes() {
    let s = start().await;
    let t = s.token().await;
    let bytes = png();
    let r = upload(&s, &t, bytes.clone()).await;
    assert_eq!(r.status(), 201);
    let info: Value = r.json().await.unwrap();
    assert_eq!(info["name"], "pic");
    assert_eq!(info["width"], 4);
    let id = info["id"].as_str().unwrap();
    let r = s
        .http
        .get(s.url(&format!("/media/{id}")))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["content-type"], "image/png");
    assert_eq!(r.headers()["cache-control"], "max-age=31536000, immutable");
    assert_eq!(r.bytes().await.unwrap().to_vec(), bytes);
    assert_eq!(
        get_json(&s, &t, "/media").await.as_array().unwrap().len(),
        1
    );
    assert_eq!(delete(&s, &t, &format!("/media/{id}")).await.status(), 204);
    assert_eq!(delete(&s, &t, &format!("/media/{id}")).await.status(), 404);
}

#[tokio::test]
async fn upload_5mb_413() {
    let s = start().await;
    let t = s.token().await;
    let r = upload(&s, &t, vec![0u8; 5 << 20]).await;
    assert_eq!(r.status(), 413);
    assert_eq!(get_json(&s, &t, "/media").await, json!([]));
}

#[tokio::test]
async fn upload_garbage_422() {
    let s = start().await;
    let t = s.token().await;
    let r = upload(&s, &t, b"not an image".to_vec()).await;
    assert_eq!(r.status(), 422);
    assert_eq!(r.json::<Value>().await.unwrap()["field"], "body");
}

#[tokio::test]
async fn delete_media_used_by_page_409() {
    let s = start().await;
    let t = s.token().await;
    let id = upload(&s, &t, png()).await.json::<Value>().await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let img = json!({"id": "pic", "name": "I", "duration_s": 5, "type": "image", "media": id});
    assert_eq!(put(&s, &t, "/pages/pic", &img).await.status(), 201);
    let r = delete(&s, &t, &format!("/media/{id}")).await;
    assert_eq!(r.status(), 409);
    assert_eq!(
        r.json::<Value>().await.unwrap(),
        json!({"referrers": ["pic"]})
    );
    assert_eq!(
        get_json(&s, &t, "/media").await.as_array().unwrap().len(),
        1
    );
    assert_eq!(delete(&s, &t, "/pages/pic").await.status(), 204);
    assert_eq!(delete(&s, &t, &format!("/media/{id}")).await.status(), 204);
}

#[tokio::test]
async fn delete_page_in_playlist_409() {
    let s = start().await;
    let t = s.token().await;
    put(&s, &t, "/pages/a", &page("a")).await;
    let r = put(&s, &t, "/playlists/l", &playlist("l", &["a"])).await;
    assert_eq!(r.status(), 201);
    let r = delete(&s, &t, "/pages/a").await;
    assert_eq!(r.status(), 409);
    assert_eq!(
        r.json::<Value>().await.unwrap(),
        json!({"referrers": ["l"]})
    );
    assert_eq!(delete(&s, &t, "/playlists/l").await.status(), 204);
    assert_eq!(delete(&s, &t, "/pages/a").await.status(), 204);
}

#[tokio::test]
async fn delete_page_on_panel_409() {
    let s = start().await;
    let t = s.token().await;
    put(&s, &t, "/pages/a", &page("a")).await;
    let r = put(
        &s,
        &t,
        "/panel",
        &json!({"on": true, "brightness": 100,
        "content": {"type": "page", "id": "a"}}),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = delete(&s, &t, "/pages/a").await;
    assert_eq!(r.status(), 409);
    assert_eq!(
        r.json::<Value>().await.unwrap(),
        json!({"referrers": ["panel"]})
    );
}

#[tokio::test]
async fn delete_active_playlist_409() {
    let s = start().await;
    let t = s.token().await;
    put(&s, &t, "/pages/a", &page("a")).await;
    put(&s, &t, "/playlists/l", &playlist("l", &["a"])).await;
    let r = put(
        &s,
        &t,
        "/panel",
        &json!({"on": true, "brightness": 100,
        "content": {"type": "playlist", "id": "l"}}),
    )
    .await;
    assert_eq!(r.status(), 200);
    let r = delete(&s, &t, "/playlists/l").await;
    assert_eq!(r.status(), 409);
    assert_eq!(
        r.json::<Value>().await.unwrap(),
        json!({"referrers": ["panel"]})
    );
    // switch away, then it can go
    put(
        &s,
        &t,
        "/panel",
        &json!({"on": true, "brightness": 100,
        "content": {"type": "blank"}}),
    )
    .await;
    assert_eq!(delete(&s, &t, "/playlists/l").await.status(), 204);
}

#[tokio::test]
async fn playlist_on_panel_via_put_panel() {
    let s = start().await;
    let t = s.token().await;
    let body = json!({"on": true, "brightness": 100, "content": {"type": "playlist", "id": "l"}});
    assert_eq!(put(&s, &t, "/panel", &body).await.status(), 422);
    put(&s, &t, "/pages/a", &page("a")).await;
    put(&s, &t, "/playlists/l", &playlist("l", &["a"])).await;
    assert_eq!(put(&s, &t, "/panel", &body).await.status(), 200);
    assert_eq!(
        get_json(&s, &t, "/state").await["panel"]["content"]["id"],
        "l"
    );
}

#[tokio::test]
async fn capabilities_lists_page_types_and_limits() {
    let s = start().await;
    let t = s.token().await;
    let c = get_json(&s, &t, "/capabilities").await;
    assert_eq!(c["page_types"].as_array().unwrap().len(), 7);
    assert_eq!(c["page_types"][0], "text");
    assert_eq!(
        c["limits"],
        json!({"upload_bytes": 4194304, "notifications": 16})
    );
    assert_eq!(c["media_used"]["items"], 0);
    assert_eq!(c["media_used"]["bytes"], 0);
    assert!(c["media_used"]["free_bytes"]
        .as_u64()
        .is_some_and(|f| f > 0));
    upload(&s, &t, png()).await;
    let c = get_json(&s, &t, "/capabilities").await;
    assert_eq!(c["media_used"]["items"], 1);
}

#[tokio::test]
async fn library_routes_need_token() {
    let s = start().await;
    for (m, p) in [
        ("GET", "/pages"),
        ("PUT", "/pages/a"),
        ("PATCH", "/pages/a/data"),
        ("DELETE", "/pages/a"),
        ("GET", "/playlists"),
        ("PUT", "/playlists/a"),
        ("DELETE", "/playlists/a"),
        ("GET", "/media"),
        ("POST", "/media"),
        ("GET", "/media/a"),
        ("DELETE", "/media/a"),
        ("POST", "/display/step"),
        ("POST", "/display/pause"),
        ("GET", "/notifications"),
        ("POST", "/notifications"),
        ("DELETE", "/notifications"),
        ("DELETE", "/notifications/1"),
        ("GET", "/preview"),
        ("GET", "/preview/stream"),
        ("POST", "/preview"),
        ("GET", "/system/backup"),
        ("POST", "/system/restore"),
    ] {
        let r = s
            .http
            .request(m.parse().unwrap(), s.url(p))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 401, "{m} {p}");
    }
}

/// The schema for `Page` must describe the real JSON: flattened kind with a `type` tag.
#[test]
fn page_schema_matches_json() {
    let doc: Value = serde_json::from_str(&pi_matrix::api::openapi_json()).unwrap();
    let page = &doc["components"]["schemas"]["Page"];
    let text = page.to_string();
    assert!(
        text.contains("PageKind") && text.contains("allOf"),
        "{text}"
    );
    let kind = doc["components"]["schemas"]["PageKind"].to_string();
    assert!(
        kind.contains("\"type\"") && kind.contains("progress"),
        "{kind}"
    );
}

/// The panel never keeps pointing at a deleted playlist, whatever the interleaving.
#[tokio::test]
async fn panel_vs_delete_race_is_atomic() {
    use pi_matrix::library::{Playlist, PlaylistItem};
    use pi_matrix::models::Content;
    for _ in 0..20 {
        let s = start().await;
        let p: pi_matrix::library::Page = serde_json::from_value(page("a")).unwrap();
        s.state.put_page(p).unwrap();
        let pl = Playlist {
            id: "l".into(),
            name: "L".into(),
            items: vec![PlaylistItem {
                page: "a".into(),
                duration_s: None,
            }],
            ha: false,
        };
        s.state.put_playlist(pl).unwrap();
        let (a, b) = (s.state.clone(), s.state.clone());
        let set = std::thread::spawn(move || {
            let mut p = a.settings.get().panel;
            p.content = Content::Playlist { id: "l".into() };
            let _ = a.set_panel(p);
        });
        let del = std::thread::spawn(move || {
            let _ = b.delete_playlist("l");
        });
        set.join().unwrap();
        del.join().unwrap();
        let on = matches!(
            s.state.settings.get().panel.content,
            Content::Playlist { .. }
        );
        let exists = !s.state.library.get().playlists.is_empty();
        assert!(!on || exists);
    }
}

async fn post_json(s: &Srv, t: &str, path: &str, body: &Value) -> reqwest::Response {
    s.http
        .post(s.url(path))
        .bearer_auth(t)
        .json(body)
        .send()
        .await
        .unwrap()
}

async fn source(s: &Srv, t: &str) -> String {
    pi_matrix::engine::EngineInputs::frame_inputs(&*s.state);
    get_json(s, t, "/state").await["display"]["source"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn notify_shows_then_expires() {
    let s = start().await;
    let t = s.token().await;
    let r = post_json(
        &s,
        &t,
        "/notifications",
        &json!({"text": "hi", "duration_s": 1}),
    )
    .await;
    assert_eq!(r.status(), 202);
    let id = r.json::<Value>().await.unwrap()["id"].as_u64().unwrap();
    assert_eq!(source(&s, &t).await, "notification");
    let list = get_json(&s, &t, "/notifications").await;
    assert_eq!(list[0]["id"], id);
    tokio::time::sleep(Duration::from_millis(1100)).await;
    assert_eq!(source(&s, &t).await, "content");
    assert_eq!(get_json(&s, &t, "/notifications").await, json!([]));
}

#[tokio::test]
async fn notify_17th_429() {
    let s = start().await;
    let t = s.token().await;
    for i in 0..16 {
        let r = post_json(&s, &t, "/notifications", &json!({"text": format!("n{i}")})).await;
        assert_eq!(r.status(), 202, "{i}");
    }
    let r = post_json(&s, &t, "/notifications", &json!({"text": "x"})).await;
    assert_eq!(r.status(), 429);
    assert!(r.json::<Value>().await.unwrap()["error"].is_string());
    assert_eq!(
        get_json(&s, &t, "/notifications")
            .await
            .as_array()
            .unwrap()
            .len(),
        16
    );
    let r = delete(&s, &t, "/notifications").await;
    assert_eq!(r.status(), 204);
    assert_eq!(get_json(&s, &t, "/notifications").await, json!([]));
}

#[tokio::test]
async fn notify_unknown_icon_422() {
    let s = start().await;
    let t = s.token().await;
    for (k, f) in [("icon", "icon"), ("image", "image")] {
        let r = post_json(
            &s,
            &t,
            "/notifications",
            &json!({"text": "a", k: "0".repeat(32)}),
        )
        .await;
        assert_eq!(r.status(), 422);
        assert_eq!(r.json::<Value>().await.unwrap()["field"], f);
    }
    let r = post_json(&s, &t, "/notifications", &json!({"duration_s": 0})).await;
    assert_eq!(r.status(), 422);
    assert_eq!(get_json(&s, &t, "/notifications").await, json!([]));
    let m = upload(&s, &t, png()).await.json::<Value>().await.unwrap();
    let r = post_json(&s, &t, "/notifications", &json!({"image": m["id"]})).await;
    assert_eq!(r.status(), 202);
}

#[tokio::test]
async fn dismiss_unknown_404() {
    let s = start().await;
    let t = s.token().await;
    assert_eq!(delete(&s, &t, "/notifications/99").await.status(), 404);
    assert_eq!(delete(&s, &t, "/notifications/abc").await.status(), 404);
    let id = post_json(&s, &t, "/notifications", &json!({"text": "a"}))
        .await
        .json::<Value>()
        .await
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    assert_eq!(
        delete(&s, &t, &format!("/notifications/{id}"))
            .await
            .status(),
        204
    );
}

fn decode_png(b: &[u8]) -> image::RgbImage {
    image::load_from_memory_with_format(b, image::ImageFormat::Png)
        .unwrap()
        .to_rgb8()
}

async fn get_png(s: &Srv, t: &str, q: &str) -> reqwest::Response {
    s.http
        .get(s.url(&format!("/preview{q}")))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn preview_png_is_128x64_times_scale() {
    let s = start().await;
    let t = s.token().await;
    let r = get_png(&s, &t, "").await;
    assert_eq!(r.headers()["content-type"], "image/png");
    assert_eq!(
        decode_png(&r.bytes().await.unwrap()).dimensions(),
        (512, 256)
    );
    let r = get_png(&s, &t, "?scale=1").await;
    assert_eq!(
        decode_png(&r.bytes().await.unwrap()).dimensions(),
        (128, 64)
    );
    let r = get_png(&s, &t, "?scale=8").await;
    assert_eq!(
        decode_png(&r.bytes().await.unwrap()).dimensions(),
        (1024, 512)
    );
}

#[tokio::test]
async fn preview_scale_9_422() {
    let s = start().await;
    let t = s.token().await;
    for q in ["?scale=9", "?scale=0", "?scale=x"] {
        let r = get_png(&s, &t, q).await;
        assert_eq!(r.status(), 422, "{q}");
        assert_eq!(r.json::<Value>().await.unwrap()["field"], "scale");
    }
    let r = s
        .http
        .post(s.url("/preview?scale=9"))
        .bearer_auth(&t)
        .json(&page("a"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 422);
}

#[tokio::test]
async fn post_preview_renders_page() {
    let s = start().await;
    let t = s.token().await;
    let clock = json!({"id": "c", "name": "C", "duration_s": 5, "type": "clock",
        "h24": true, "seconds": true, "date": true, "color": {"r": 255, "g": 255, "b": 255}});
    let r = post_json(&s, &t, "/preview?scale=1", &clock).await;
    let st = r.status();
    let b = r.bytes().await.unwrap();
    assert_eq!(st, 200, "{}", String::from_utf8_lossy(&b));
    let img = decode_png(&b);
    assert_eq!(img.dimensions(), (128, 64));
    assert!(img.pixels().any(|p| p.0 != [0, 0, 0]));
    // Not shown and not stored.
    assert_eq!(get_json(&s, &t, "/pages").await, json!([]));
    // Invalid page and unknown media/icon.
    let r = post_json(
        &s,
        &t,
        "/preview",
        &json!({"id": "i", "name": "I", "duration_s": 5,
        "type": "image", "media": "0".repeat(32)}),
    )
    .await;
    assert_eq!(
        (
            r.status(),
            r.json::<Value>().await.unwrap()["field"].clone()
        ),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("media"))
    );
    let r = post_json(
        &s,
        &t,
        "/preview",
        &json!({"id": "i", "name": "I", "duration_s": 5,
        "type": "text", "text": "x", "color": {"r": 1, "g": 1, "b": 1}, "icon": "0".repeat(32)}),
    )
    .await;
    assert_eq!(
        (
            r.status(),
            r.json::<Value>().await.unwrap()["field"].clone()
        ),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("icon"))
    );
    let r = post_json(&s, &t, "/preview", &json!({"nope": 1})).await;
    assert_eq!(r.status(), 422);
}

#[tokio::test]
async fn preview_image_page_draws_media() {
    let s = start().await;
    let t = s.token().await;
    let m = upload(&s, &t, png()).await.json::<Value>().await.unwrap();
    let r = post_json(
        &s,
        &t,
        "/preview?scale=1",
        &json!({"id": "i", "name": "I", "duration_s": 5,
        "type": "image", "media": m["id"]}),
    )
    .await;
    assert_eq!(r.status(), 200);
    let img = decode_png(&r.bytes().await.unwrap());
    assert!(img.pixels().any(|p| p.0[0] > 200));
}

#[tokio::test]
async fn too_large_bodies_are_json_413() {
    let s = start().await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/media"))
        .bearer_auth(&t)
        .body(vec![0u8; 5 << 20])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 413);
    assert!(r.json::<Value>().await.unwrap()["error"].is_string());
    // The default 2 MiB limit applies to other JSON routes.
    let big = json!({"id": "a", "name": "x".repeat(3 << 20)});
    let r = put(&s, &t, "/pages/a", &big).await;
    assert_eq!(r.status(), 413);
    assert!(r.json::<Value>().await.unwrap()["error"].is_string());
}

async fn backup_of(s: &Srv, t: &str) -> reqwest::Response {
    s.http
        .get(s.url("/system/backup"))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
}

/// The format 1 JSON of a unit's backup, rebuilt from the tar.
async fn legacy_of(s: &Srv, t: &str) -> Value {
    use base64::Engine;
    use std::io::Read;
    let bytes = backup_of(s, t).await.bytes().await.unwrap();
    let mut ar = tar::Archive::new(&bytes[..]);
    let mut manifest = Value::Null;
    let mut files = std::collections::HashMap::new();
    for e in ar.entries().unwrap() {
        let mut e = e.unwrap();
        let name = e.path().unwrap().to_string_lossy().into_owned();
        let mut b = Vec::new();
        e.read_to_end(&mut b).unwrap();
        if name == "manifest.json" {
            manifest = serde_json::from_slice(&b).unwrap();
        } else {
            files.insert(name, b);
        }
    }
    let media: Vec<Value> = manifest["media"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            let ext = if i["animated"] == true { "gif" } else { "png" };
            let b = &files[&format!("media/{}.{ext}", i["id"].as_str().unwrap())];
            json!({"info": i, "data_b64": base64::engine::general_purpose::STANDARD.encode(b)})
        })
        .collect();
    json!({"format": 1, "app_version": manifest["app_version"], "settings": manifest["settings"],
        "library": manifest["library"], "media": media})
}

async fn post_raw(s: &Srv, t: &str, body: Vec<u8>) -> reqwest::Response {
    s.http
        .post(s.url("/system/restore"))
        .bearer_auth(t)
        .header("content-type", "application/x-tar")
        .body(body)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn backup_restore_roundtrip() {
    let a = start().await;
    let ta = a.token().await;
    let m = upload(&a, &ta, png()).await.json::<Value>().await.unwrap();
    put(&a, &ta, "/pages/a", &page("a")).await;
    let img = json!({"id": "pic", "name": "P", "duration_s": 5, "type": "image", "media": m["id"]});
    assert_eq!(put(&a, &ta, "/pages/pic", &img).await.status(), 201);
    put(&a, &ta, "/playlists/l", &playlist("l", &["a", "pic"])).await;
    let mut fan = serde_json::to_value(a.state.settings.get().fans[0].clone()).unwrap();
    fan["curve"][0]["percent"] = json!(55);
    assert_eq!(put(&a, &ta, "/fans/1", &fan).await.status(), 200);
    let panel = json!({"on": true, "brightness": 40, "white_balance": [1.0, 0.5, 0.5],
        "content": {"type": "playlist", "id": "l"}});
    assert_eq!(put(&a, &ta, "/panel", &panel).await.status(), 200);

    let r = backup_of(&a, &ta).await;
    assert_eq!(
        r.headers()["content-disposition"],
        "attachment; filename=\"pi-matrix-backup.tar\""
    );
    let tar_bytes = r.bytes().await.unwrap().to_vec();
    let text = String::from_utf8_lossy(&tar_bytes);
    assert!(!text.contains("token") && !text.contains("wifi") && !text.contains("ssh"));
    assert_eq!(legacy_of(&a, &ta).await["format"], 1);

    let b = start().await;
    let tb = b.token().await;
    put(&b, &tb, "/pages/old", &page("old")).await;
    let (mut ws, _) =
        tokio_tungstenite::connect_async(format!("ws://{}/api/v1/events?token={tb}", b.addr))
            .await
            .unwrap();
    ws.next().await.unwrap().unwrap();
    let r = post_raw(&b, &tb, tar_bytes).await;
    assert_eq!(r.status(), 204);
    // Nothing of the upload is left in the data dir.
    assert!(!b._dir.path().join("data/restore-tmp/upload").exists());
    for path in ["/pages", "/playlists"] {
        assert_eq!(
            get_json(&a, &ta, path).await,
            get_json(&b, &tb, path).await,
            "{path}"
        );
    }
    let (sa, sb) = (
        get_json(&a, &ta, "/state").await,
        get_json(&b, &tb, "/state").await,
    );
    assert_eq!(sa["panel"], sb["panel"]);
    assert_eq!(a.state.settings.get(), b.state.settings.get());
    let ml = get_json(&b, &tb, "/media").await;
    assert_eq!(ml, get_json(&a, &ta, "/media").await);
    let fa = a
        .http
        .get(a.url(&format!("/media/{}", m["id"].as_str().unwrap())))
        .bearer_auth(&ta)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    let fb = b
        .http
        .get(b.url(&format!("/media/{}", m["id"].as_str().unwrap())))
        .bearer_auth(&tb)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    assert_eq!(fa, fb);
    // The pairing token of B survived; a full state event was published.
    let seen = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if ws
                .next()
                .await
                .unwrap()
                .unwrap()
                .to_string()
                .contains("\"full\"")
            {
                return;
            }
        }
    })
    .await;
    assert!(seen.is_ok());
}

type Before = (Value, Value, pi_matrix::models::Settings);

async fn check(b: &Srv, tb: &str, before: &Before, field: &str, bad: Value) {
    let r = post_json(b, tb, "/system/restore", &bad).await;
    assert_eq!(r.status(), 422, "{field}");
    assert_eq!(r.json::<Value>().await.unwrap()["field"], field);
    assert_eq!(get_json(b, tb, "/pages").await, before.0);
    assert_eq!(get_json(b, tb, "/media").await, before.1);
    assert_eq!(b.state.settings.get(), before.2);
}

#[tokio::test]
async fn restore_backup_without_telemetry_gives_defaults() {
    let a = start().await;
    let ta = a.token().await;
    let mut backup: Value = legacy_of(&a, &ta).await;
    assert!(backup["settings"]
        .as_object_mut()
        .unwrap()
        .remove("telemetry")
        .is_some());
    let b = start().await;
    let tb = b.token().await;
    b.state
        .patch_telemetry(json!({"stats": {"heartbeat_s": 60}}))
        .unwrap();
    let r = post_json(&b, &tb, "/system/restore", &backup).await;
    assert_eq!(r.status(), 204);
    assert_eq!(
        b.state.settings.get().telemetry,
        pi_matrix::models::TelemetrySettings::default()
    );
}

#[tokio::test]
async fn restore_pre_cap_backup_migrates() {
    let a = start().await;
    let ta = a.token().await;
    let mut backup: Value = legacy_of(&a, &ta).await;
    let p = backup["settings"]["panel"].as_object_mut().unwrap();
    p.remove("brightness_cap");
    p.insert("brightness".into(), json!(40));
    let b = start().await;
    let tb = b.token().await;
    let r = post_json(&b, &tb, "/system/restore", &backup).await;
    assert!(r.status().is_success());
    let panel = b.state.settings.get().panel;
    assert_eq!((panel.brightness_cap, panel.brightness), (50, 80));
}

#[tokio::test]
async fn restore_invalid_changes_nothing() {
    let a = start().await;
    let ta = a.token().await;
    put(&a, &ta, "/pages/a", &page("a")).await;
    let mut backup: Value = legacy_of(&a, &ta).await;

    let b = start().await;
    let tb = b.token().await;
    put(&b, &tb, "/pages/keep", &page("keep")).await;
    let before = (
        get_json(&b, &tb, "/pages").await,
        get_json(&b, &tb, "/media").await,
        b.state.settings.get(),
    );
    let mut v = backup.clone();
    v["library"]["pages"][0]["duration_s"] = json!(0);
    check(&b, &tb, &before, "library.duration_s", v).await;
    let mut v = backup.clone();
    v["format"] = json!(2);
    check(&b, &tb, &before, "format", v).await;
    let mut v = backup.clone();
    v["settings"]["panel"]["brightness"] = json!(0);
    check(&b, &tb, &before, "settings.panel.brightness", v).await;
    let mut v = backup.clone();
    v["media"] = json!([{"info": {"id": "0".repeat(32), "name": "x", "width": 1, "height": 1,
        "frames": 1, "bytes": 1, "animated": false, "temporary": false}, "data_b64": "AAAA"}]);
    check(&b, &tb, &before, "media.0", v).await;
    backup["settings"]["panel"]["content"] = json!({"type": "page", "id": "gone"});
    check(&b, &tb, &before, "settings.panel.content.id", backup).await;
    // Image page whose media is missing from the backup.
    let mut v: Value = legacy_of(&a, &ta).await;
    v["library"]["pages"] = json!([{"id": "i", "name": "I", "duration_s": 5, "type": "image", "media": "0".repeat(32)}]);
    check(&b, &tb, &before, "library.media", v).await;
}

#[tokio::test]
async fn put_page_unknown_icon_422() {
    let s = start().await;
    let t = s.token().await;
    let mut p = page("a");
    p["icon"] = json!("0".repeat(32));
    let r = put(&s, &t, "/pages/a", &p).await;
    assert_eq!(r.status(), 422);
    assert_eq!(r.json::<Value>().await.unwrap()["field"], "icon");
    let m = upload(&s, &t, png()).await.json::<Value>().await.unwrap();
    p["icon"] = m["id"].clone();
    assert_eq!(put(&s, &t, "/pages/a", &p).await.status(), 201);
}

#[tokio::test]
async fn delete_media_used_as_icon_409() {
    let s = start().await;
    let t = s.token().await;
    let m = upload(&s, &t, png()).await.json::<Value>().await.unwrap();
    let mut p = page("a");
    p["icon"] = m["id"].clone();
    assert_eq!(put(&s, &t, "/pages/a", &p).await.status(), 201);
    let r = delete(&s, &t, &format!("/media/{}", m["id"].as_str().unwrap())).await;
    assert_eq!(r.status(), 409);
    assert_eq!(r.json::<Value>().await.unwrap()["referrers"], json!(["a"]));
}

#[tokio::test]
async fn put_page_temporary_media_422() {
    let s = start().await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/media?temporary=true"))
        .bearer_auth(&t)
        .body(png())
        .send()
        .await
        .unwrap();
    let m = r.json::<Value>().await.unwrap();
    let mut p = page("a");
    p["icon"] = m["id"].clone();
    let r = put(&s, &t, "/pages/a", &p).await;
    assert_eq!(r.status(), 422);
    assert_eq!(r.json::<Value>().await.unwrap()["field"], "icon");
    let img = json!({"id": "i", "name": "I", "duration_s": 5, "type": "image", "media": m["id"]});
    let r = put(&s, &t, "/pages/i", &img).await;
    assert_eq!(r.status(), 422);
    assert_eq!(r.json::<Value>().await.unwrap()["field"], "media");
}

#[tokio::test]
async fn restore_rejects_oversize_garbage_and_truncated_uploads() {
    let a = start().await;
    let ta = a.token().await;
    let m = upload(&a, &ta, png()).await.json::<Value>().await.unwrap();
    assert!(m["id"].is_string());
    let tar = backup_of(&a, &ta).await.bytes().await.unwrap().to_vec();
    let b = start().await;
    let tb = b.token().await;
    put(&b, &tb, "/pages/keep", &page("keep")).await;
    let kept = get_json(&b, &tb, "/pages").await;
    // Over the cap: refused from the declared length, before anything is stored.
    let big = vec![0u8; (128 << 20) + 1];
    assert_eq!(post_raw(&b, &tb, big).await.status(), 413);
    // Not a backup at all, and a tar cut short.
    assert_eq!(post_raw(&b, &tb, b"hello".to_vec()).await.status(), 422);
    let cut = tar[..tar.len() - 700].to_vec();
    assert_eq!(post_raw(&b, &tb, cut).await.status(), 422);
    assert_eq!(get_json(&b, &tb, "/pages").await, kept);
    assert!(!b._dir.path().join("data/restore-tmp/upload").exists());
    // And the intact one still restores afterwards.
    assert_eq!(post_raw(&b, &tb, tar).await.status(), 204);
}

async fn step(s: &Srv, t: &str, body: &Value) -> (u16, Value) {
    let r = s
        .http
        .post(s.url("/display/step"))
        .bearer_auth(t)
        .json(body)
        .send()
        .await
        .unwrap();
    let c = r.status().as_u16();
    (c, r.json().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn display_step_walks_the_playlist_and_dismisses_notifications() {
    let s = start().await;
    let t = s.token().await;
    // Static page: nothing to step.
    put(&s, &t, "/pages/a", &page("a")).await;
    put(&s, &t, "/pages/b", &page("b")).await;
    let panel = |c: Value| json!({"on": true, "brightness": 100, "content": c});
    put(&s, &t, "/panel", &panel(json!({"type": "page", "id": "a"}))).await;
    s.state.frame_inputs();
    assert_eq!(step(&s, &t, &json!({"direction": "next"})).await.0, 409);
    // Bad direction.
    assert_eq!(step(&s, &t, &json!({"direction": "up"})).await.0, 422);

    put(&s, &t, "/playlists/l", &playlist("l", &["a", "b"])).await;
    put(
        &s,
        &t,
        "/panel",
        &panel(json!({"type": "playlist", "id": "l"})),
    )
    .await;
    s.state.frame_inputs();
    let st = get_json(&s, &t, "/state").await;
    assert_eq!(st["display"]["page_index"], 0);
    assert_eq!(st["display"]["page_count"], 2);
    let (c, a) = step(&s, &t, &json!({"direction": "next", "target": "page"})).await;
    assert_eq!((c, a["page"].as_str()), (200, Some("b")));
    assert_eq!(a["page_index"], 1);
    s.state.frame_inputs();
    let st = get_json(&s, &t, "/state").await;
    assert_eq!(st["display"]["page"], "b");
    let (c, a) = step(&s, &t, &json!({"direction": "prev"})).await;
    assert_eq!((c, a["page"].as_str()), (200, Some("a")));
    // Scene and world need the Living Window.
    assert_eq!(
        step(&s, &t, &json!({"direction": "next", "target": "scene"}))
            .await
            .0,
        409
    );
    assert_eq!(
        step(&s, &t, &json!({"direction": "next", "target": "world"}))
            .await
            .0,
        409
    );

    // A notification: next dismisses it, prev and page-target are refused.
    let n = json!({"text": "hi", "color": {"r": 1, "g": 2, "b": 3}, "duration_s": 60});
    let r = s
        .http
        .post(s.url("/notifications"))
        .bearer_auth(&t)
        .json(&n)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
    s.state.frame_inputs();
    assert_eq!(step(&s, &t, &json!({"direction": "prev"})).await.0, 409);
    assert_eq!(
        step(&s, &t, &json!({"direction": "next", "target": "page"}))
            .await
            .0,
        409
    );
    let (c, a) = step(&s, &t, &json!({"direction": "next"})).await;
    assert_eq!((c, a["target"].as_str()), (200, Some("notification")));
    s.state.frame_inputs();
    assert_eq!(
        get_json(&s, &t, "/state").await["display"]["source"],
        "playlist"
    );
}

async fn pause(s: &Srv, t: &str, body: &Value) -> (u16, Value) {
    let r = s
        .http
        .post(s.url("/display/pause"))
        .bearer_auth(t)
        .json(body)
        .send()
        .await
        .unwrap();
    let c = r.status().as_u16();
    (c, r.json().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn display_pause_holds_reports_and_still_steps() {
    let s = start().await;
    let t = s.token().await;
    put(&s, &t, "/pages/a", &page("a")).await;
    put(&s, &t, "/pages/b", &page("b")).await;
    put(&s, &t, "/playlists/l", &playlist("l", &["a", "b"])).await;
    let panel = json!({"on": true, "brightness": 100, "content": {"type": "playlist", "id": "l"}});
    put(&s, &t, "/panel", &panel).await;
    s.state.frame_inputs();
    // Bad minutes.
    assert_eq!(
        pause(&s, &t, &json!({"on": true, "minutes": 0})).await.0,
        422
    );
    assert_eq!(
        pause(&s, &t, &json!({"on": true, "minutes": 1441})).await.0,
        422
    );
    // An open pause is reported, with no end time.
    let (c, d) = pause(&s, &t, &json!({"on": true})).await;
    assert_eq!(
        (c, d["paused"].clone(), d["paused_until"].clone()),
        (200, json!(true), Value::Null)
    );
    s.state.frame_inputs();
    let st = get_json(&s, &t, "/state").await;
    assert_eq!(st["display"]["paused"], true);
    // Previous/Next still move one page and keep the pause.
    let (c, a) = step(&s, &t, &json!({"direction": "next"})).await;
    assert_eq!((c, a["page"].as_str()), (200, Some("b")));
    s.state.frame_inputs();
    let st = get_json(&s, &t, "/state").await;
    assert_eq!(
        (
            st["display"]["paused"].clone(),
            st["display"]["page"].clone()
        ),
        (json!(true), json!("b"))
    );
    // A timed pause reports its end; resume clears both.
    let (_, d) = pause(&s, &t, &json!({"on": true, "minutes": 30})).await;
    let until = d["paused_until"].as_i64().expect("timed pause has an end");
    let now = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap();
    assert!((until - now - 1800).abs() < 5);
    let (_, d) = pause(&s, &t, &json!({"on": false})).await;
    assert_eq!(
        (d["paused"].clone(), d["paused_until"].clone()),
        (json!(false), Value::Null)
    );
    s.state.frame_inputs();
    let st = get_json(&s, &t, "/state").await;
    assert_eq!(st["display"]["paused"], false);
}

#[tokio::test]
async fn display_pause_delta_adjusts_a_timed_pause() {
    let s = start().await;
    let t = s.token().await;
    let delta = |d: i64| json!({"on": true, "delta_minutes": d});
    let now = || {
        i64::try_from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        )
        .unwrap()
    };
    // Not paused: no-op.
    let (c, d) = pause(&s, &t, &delta(15)).await;
    assert_eq!((c, d["paused"].clone()), (200, json!(false)));
    // Open pause: no-op.
    pause(&s, &t, &json!({"on": true})).await;
    let (_, d) = pause(&s, &t, &delta(15)).await;
    assert_eq!(
        (d["paused"].clone(), d["paused_until"].clone()),
        (json!(true), Value::Null)
    );
    // Timed pause moves, clamps.
    pause(&s, &t, &json!({"on": true, "minutes": 30})).await;
    let (_, d) = pause(&s, &t, &delta(15)).await;
    assert!((d["paused_until"].as_i64().unwrap() - now() - 2700).abs() < 5);
    let (_, d) = pause(&s, &t, &delta(-1000)).await;
    assert!((d["paused_until"].as_i64().unwrap() - now() - 60).abs() < 5);
    let (_, d) = pause(&s, &t, &delta(1440)).await;
    assert!((d["paused_until"].as_i64().unwrap() - now() - 86400).abs() < 5);
    // Invalid.
    assert_eq!(pause(&s, &t, &delta(1441)).await.0, 422);
    let off = json!({"on": false, "delta_minutes": 5});
    assert_eq!(pause(&s, &t, &off).await.0, 422);
    let both = json!({"on": true, "minutes": 5, "delta_minutes": 5});
    assert_eq!(pause(&s, &t, &both).await.0, 422);
}

// ---- GET /preview/stream ----

async fn open_stream(s: &Srv, t: &str, q: &str) -> reqwest::Response {
    s.http
        .get(s.url(&format!("/preview/stream{q}")))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
}

/// Reads one multipart part: (content-type, body).
async fn next_part(
    r: &mut reqwest::Response,
    buf: &mut Vec<u8>,
    wait: Duration,
) -> Option<(String, Vec<u8>)> {
    fn find(h: &[u8], n: &[u8]) -> Option<usize> {
        h.windows(n.len()).position(|w| w == n)
    }
    loop {
        if let Some(end) = find(buf, b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).to_string();
            let len: usize = head
                .lines()
                .find_map(|l| l.strip_prefix("Content-Length: "))
                .unwrap()
                .parse()
                .unwrap();
            let ct = head
                .lines()
                .find_map(|l| l.strip_prefix("Content-Type: "))
                .unwrap()
                .to_string();
            if buf.len() >= end + 4 + len + 2 {
                let body = buf[end + 4..end + 4 + len].to_vec();
                buf.drain(..end + 4 + len + 2);
                return Some((ct, body));
            }
        }
        match tokio::time::timeout(wait, r.chunk()).await {
            Ok(Ok(Some(c))) => buf.extend_from_slice(&c),
            _ => return None,
        }
    }
}

fn fast_timing() {
    pi_matrix::api::set_stream_timing(Duration::from_millis(20), Duration::from_millis(700));
}

fn lit_frame(v: u8) -> pi_matrix::render::Frame {
    let mut f = pi_matrix::render::Frame::blank();
    f.px[0] = [v, 0, 0];
    f
}

#[tokio::test]
async fn stream_validation_and_auth() {
    let s = start().await;
    let t = s.token().await;
    for q in ["?scale=9", "?scale=0", "?format=gif"] {
        assert_eq!(open_stream(&s, &t, q).await.status(), 422, "{q}");
    }
    let r = s.http.get(s.url("/preview/stream")).send().await.unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn stream_formats_and_scale() {
    fast_timing();
    let s = start().await;
    let t = s.token().await;
    let mut r = open_stream(&s, &t, "").await;
    assert_eq!(
        r.headers()["content-type"],
        "multipart/x-mixed-replace; boundary=frame"
    );
    let mut buf = vec![];
    let (ct, body) = next_part(&mut r, &mut buf, Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(ct, "image/jpeg");
    let img = image::load_from_memory_with_format(&body, image::ImageFormat::Jpeg).unwrap();
    assert_eq!((img.width(), img.height()), (512, 256));
    let mut r = open_stream(&s, &t, "?format=png&scale=1").await;
    let mut buf = vec![];
    let (ct, body) = next_part(&mut r, &mut buf, Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(ct, "image/png");
    assert_eq!(decode_png(&body).dimensions(), (128, 64));
}

#[tokio::test]
async fn stream_sends_only_changes_then_heartbeat() {
    fast_timing();
    let s = start().await;
    let t = s.token().await;
    let mut r = open_stream(&s, &t, "?format=png&scale=1").await;
    let mut buf = vec![];
    next_part(&mut r, &mut buf, Duration::from_secs(2))
        .await
        .unwrap();
    // Identical frames: ticks happen but nothing is sent before the heartbeat.
    for _ in 0..3 {
        s.state.publish_frame(&pi_matrix::render::Frame::blank());
    }
    assert!(next_part(&mut r, &mut buf, Duration::from_millis(400))
        .await
        .is_none());
    // Heartbeat re-sends the same image.
    let (_, hb) = next_part(&mut r, &mut buf, Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(decode_png(&hb).get_pixel(0, 0).0, [0, 0, 0]);
    // A changed frame is sent promptly.
    s.state.publish_frame(&lit_frame(200));
    let (_, p) = next_part(&mut r, &mut buf, Duration::from_millis(500))
        .await
        .unwrap();
    assert_eq!(decode_png(&p).get_pixel(0, 0).0[0], 200);
}

#[tokio::test]
async fn stream_503_over_cap() {
    let s = start().await;
    let t = s.token().await;
    let mut open = vec![];
    for _ in 0..6 {
        let r = open_stream(&s, &t, "").await;
        assert_eq!(r.status(), 200);
        open.push(r);
    }
    assert_eq!(open_stream(&s, &t, "").await.status(), 503);
    open.pop();
    // Slot frees once the dropped connection is noticed.
    let mut ok = false;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        if open_stream(&s, &t, "").await.status() == 200 {
            ok = true;
            break;
        }
    }
    assert!(ok);
}

#[tokio::test]
async fn stream_ends_on_shutdown() {
    fast_timing();
    let s = start().await;
    let t = s.token().await;
    let mut r = open_stream(&s, &t, "?scale=1").await;
    let mut buf = vec![];
    next_part(&mut r, &mut buf, Duration::from_secs(2))
        .await
        .unwrap();
    s.state.shutdown();
    let end = tokio::time::timeout(Duration::from_secs(2), async {
        while r.chunk().await.ok().flatten().is_some() {}
    })
    .await;
    assert!(end.is_ok(), "stream still open after shutdown");
}

#[tokio::test]
async fn playlist_put_without_ha_keeps_stored_value() {
    let s = start().await;
    let t = s.token().await;
    put(&s, &t, "/pages/a", &page("a")).await;
    let ha = |v: Value| v["ha"].clone();
    let r = put(&s, &t, "/playlists/l", &playlist("l", &["a"])).await;
    assert_eq!(r.status(), 201);
    assert_eq!(ha(r.json().await.unwrap()), json!(true));
    let mut off = playlist("l", &["a"]);
    off["ha"] = json!(false);
    assert_eq!(put(&s, &t, "/playlists/l", &off).await.status(), 200);
    let r = put(&s, &t, "/playlists/l", &playlist("l", &["a"])).await;
    assert_eq!(ha(r.json().await.unwrap()), json!(false));
    assert_eq!(get_json(&s, &t, "/playlists").await[0]["ha"], json!(false));
}
