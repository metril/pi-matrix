//! `POST /lw/control show` with a previewed weather and time of day.

mod common;

use common::{start, Srv};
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

#[tokio::test]
async fn preview_values_are_checked_and_nothing_is_stored() {
    let s = start().await;
    let t = s.token().await;
    let (c, mut cfg) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(c, 200);
    cfg["enabled"] = json!(true);
    let (c, stored) = call(&s, &t, Method::PUT, "/lw/settings", Some(cfg)).await;
    assert_eq!(c, 200);
    let (_, data) = call(&s, &t, Method::GET, "/lw/state", None).await;

    let show = |extra: Value| {
        let mut b = json!({"action": "show", "scene": "weather", "world": "lakeside"});
        b.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        b
    };
    for good in [
        json!({}),
        json!({"sky": "sleet"}),
        json!({"tod": "dusk"}),
        json!({"sky": "partly", "tod": "night"}),
        json!({"sky": null, "tod": null}),
    ] {
        let (c, _) = call(
            &s,
            &t,
            Method::POST,
            "/lw/control",
            Some(show(good.clone())),
        )
        .await;
        assert_eq!(c, 200, "{good}");
    }
    for bad in [
        json!({"sky": "sunny"}),
        json!({"tod": "noon"}),
        json!({"sky": "rain", "scene": "almanac"}),
        json!({"tod": "day", "scene": "fonts"}),
    ] {
        let (c, _) = call(&s, &t, Method::POST, "/lw/control", Some(show(bad.clone()))).await;
        assert_eq!(c, 422, "{bad}");
    }
    let (_, after) = call(&s, &t, Method::GET, "/lw/settings", None).await;
    assert_eq!(after, stored);
    let (_, after) = call(&s, &t, Method::GET, "/lw/state", None).await;
    assert_eq!(after["weather"], data["weather"]);
    assert_eq!(after["derived"], data["derived"]);

    let (c, _) = call(
        &s,
        "nope",
        Method::POST,
        "/lw/control",
        Some(show(json!({}))),
    )
    .await;
    assert_eq!(c, 401);
    let thumb = s.url("/assets/thumbs-classic.png");
    let thumb = thumb.replace("/api/v1", "");
    let r = s.http.get(thumb).send().await.unwrap();
    assert_eq!(r.status().as_u16(), 200);
    assert_eq!(r.headers()["content-type"], "image/png");
}
