//! The embedded web app: `index.html` and its two assets, served without a token.

use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

const INDEX: &str = include_str!("../../assets/web/index.html");
const JS: &str = include_str!("../../assets/web/app.js");
const CSS: &str = include_str!("../../assets/web/app.css");

const CSP: &str = "default-src 'self'; img-src 'self' blob: data:; connect-src 'self'; style-src 'self'; frame-ancestors 'none'";

fn serve(ct: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(ct)),
            (
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(CSP),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            (
                header::ETAG,
                HeaderValue::from_static(concat!("\"", env!("CARGO_PKG_VERSION"), "\"")),
            ),
        ],
        body,
    )
        .into_response()
}

pub async fn index() -> Response {
    serve("text/html; charset=utf-8", INDEX)
}

pub async fn asset(axum::extract::Path(name): axum::extract::Path<String>) -> Response {
    match name.as_str() {
        "app.js" => serve("text/javascript; charset=utf-8", JS),
        "app.css" => serve("text/css; charset=utf-8", CSS),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
