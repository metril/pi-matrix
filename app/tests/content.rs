use futures_util::StreamExt;
mod common;
use common::{start, Srv};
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
        json!({"upload_bytes": 4194304, "media_items": 200, "media_bytes": 67108864,
            "pages": 100, "playlists": 32, "playlist_items": 64, "notifications": 16})
    );
    assert_eq!(c["media_used"], json!({"items": 0, "bytes": 0}));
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
