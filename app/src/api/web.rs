//! The embedded web app: `index.html` and its two assets, served without a token.

use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

const INDEX: &str = include_str!("../../assets/web/index.html");
const JS: &str = include_str!("../../assets/web/app.js");
const CSS: &str = include_str!("../../assets/web/app.css");

// One sprite of world thumbnails per style, written by `lw-sim thumbs`.
include!(concat!(env!("OUT_DIR"), "/thumbs.rs"));
/// `style id` per line, in sheet order.
#[cfg(test)]
const THUMB_IDS: &str = include_str!("../../assets/thumbs/ids.txt");

const CSP: &str = "default-src 'self'; img-src 'self' blob: data:; connect-src 'self'; style-src 'self'; frame-ancestors 'none'";

fn serve(ct: &'static str, body: &'static [u8]) -> Response {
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
    serve("text/html; charset=utf-8", INDEX.as_bytes())
}

pub async fn asset(axum::extract::Path(name): axum::extract::Path<String>) -> Response {
    let thumb = name
        .strip_prefix("thumbs-")
        .and_then(|n| n.strip_suffix(".png"))
        .and_then(|style| THUMBS.iter().find(|t| t.0 == style));
    match name.as_str() {
        "app.js" => serve("text/javascript; charset=utf-8", JS.as_bytes()),
        "app.css" => serve("text/css; charset=utf-8", CSS.as_bytes()),
        _ => thumb.map_or_else(
            || StatusCode::NOT_FOUND.into_response(),
            |t| serve("image/png", t.1),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::world::WORLD_META;

    /// Fails when a world is added, removed or reordered without `lw-sim thumbs`.
    #[test]
    fn every_world_has_a_thumbnail() {
        let listed: std::collections::BTreeSet<&str> = THUMB_IDS.lines().collect();
        let want: Vec<String> = WORLD_META
            .iter()
            .map(|m| format!("{} {}", m.style, m.id))
            .collect();
        let hint = "run: cargo run --release --features sim --bin lw-sim -- thumbs";
        assert_eq!(listed, want.iter().map(String::as_str).collect(), "{hint}");
        for (style, png) in THUMBS {
            let ids: Vec<&str> = WORLD_META
                .iter()
                .filter(|m| m.style == *style)
                .map(|m| m.id)
                .collect();
            let order: Vec<&str> = THUMB_IDS
                .lines()
                .filter_map(|l| l.split_once(' '))
                .filter(|l| l.0 == *style)
                .map(|l| l.1)
                .collect();
            assert_eq!(order, ids, "{style}: {hint}");
            let img = image::load_from_memory(png).unwrap();
            assert_eq!(
                (img.width(), img.height() as usize),
                (128, 64 * ids.len()),
                "{style}: {hint}"
            );
        }
        let styles: std::collections::BTreeSet<&str> = WORLD_META.iter().map(|m| m.style).collect();
        assert_eq!(THUMBS.len(), styles.len(), "{hint}");
    }
}
