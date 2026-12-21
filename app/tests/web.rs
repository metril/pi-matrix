mod common;
use common::start;

async fn get(s: &common::Srv, p: &str) -> reqwest::Response {
    s.http
        .get(format!("http://{}{p}", s.addr))
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn index_served_without_token() {
    let s = start().await;
    let r = get(&s, "/").await;
    assert_eq!(r.status(), 200);
    assert!(r.text().await.unwrap().contains("/assets/app.js"));
}

#[tokio::test]
async fn setup_path_serves_index() {
    let s = start().await;
    let a = get(&s, "/").await.text().await.unwrap();
    let b = get(&s, "/setup").await.text().await.unwrap();
    assert_eq!(a, b);
}

#[tokio::test]
async fn assets_have_csp_and_types() {
    let s = start().await;
    for (p, ct) in [
        ("/assets/app.js", "text/javascript"),
        ("/assets/app.css", "text/css"),
        ("/", "text/html"),
    ] {
        let r = get(&s, p).await;
        assert_eq!(r.status(), 200, "{p}");
        let h = r.headers();
        assert!(h["content-type"].to_str().unwrap().starts_with(ct), "{p}");
        let csp = h["content-security-policy"].to_str().unwrap();
        assert!(csp.contains("default-src 'self'") && csp.contains("connect-src 'self'"));
        assert!(csp.contains("frame-ancestors 'none'"));
        assert_eq!(h["x-content-type-options"], "nosniff");
        assert_eq!(h["cache-control"], "no-cache");
        assert_eq!(h["etag"], concat!("\"", env!("CARGO_PKG_VERSION"), "\""));
    }
}

#[tokio::test]
async fn unknown_asset_404() {
    let s = start().await;
    assert_eq!(get(&s, "/assets/nope.js").await.status(), 404);
}

#[tokio::test]
async fn no_captive_redirect_without_hotspot() {
    let s = start().await;
    assert_eq!(get(&s, "/generate_204").await.status(), 404);
}
