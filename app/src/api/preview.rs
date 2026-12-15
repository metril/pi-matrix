use super::{ApiError, Body, ErrorBody, Shared};
use crate::library::{validate_page, Page, PageKind};
use crate::media::{Decoded, MediaStore};
use crate::models::FieldError;
use crate::pages::{render_page, LocalTime, MediaSource, RenderCtx};
use crate::render::{apply_white_balance, Frame, PANEL_H, PANEL_W};
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use serde::Deserialize;
use std::sync::Arc;
use utoipa::IntoParams;

#[derive(Deserialize, IntoParams)]
pub struct PreviewQuery {
    /// Integer 1-8, default 4.
    #[param(value_type = Option<u32>)]
    scale: Option<String>,
}

fn scale(q: &PreviewQuery) -> Result<usize, ApiError> {
    match q.scale.as_deref() {
        None => Ok(4),
        Some(s) => match s.parse::<usize>() {
            Ok(n @ 1..=8) => Ok(n),
            _ => Err(ApiError::Field(FieldError::new("scale", "must be 1-8"))),
        },
    }
}

fn to_png(f: &Frame, k: usize) -> Result<Response, ApiError> {
    let (w, h) = (PANEL_W * k, PANEL_H * k);
    let mut raw = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let row = &f.px[(y / k) * PANEL_W..][..PANEL_W];
        for p in row {
            for _ in 0..k {
                raw.extend_from_slice(p);
            }
        }
    }
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(&raw, w as u32, h as u32, ExtendedColorType::Rgb8)
        .map_err(|e| ApiError::Server(e.to_string()))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], out).into_response())
}

#[utoipa::path(get, path = "/preview", tag = "preview", security(("bearer" = [])),
    params(PreviewQuery),
    responses((status = 200, content_type = "image/png", body = Vec<u8>,
            description = "Last frame, after white balance, before the power limit"),
        (status = 401, body = ErrorBody), (status = 422, body = FieldError)))]
pub async fn get_preview(
    State(c): State<Shared>,
    Query(q): Query<PreviewQuery>,
) -> Result<Response, ApiError> {
    let k = scale(&q)?;
    let mut f = c.state.preview_frame();
    apply_white_balance(&mut f, c.state.settings.get().panel.white_balance);
    to_png(&f, k)
}

/// Decodes on demand so a one-off preview is complete at once.
struct Blocking<'a>(&'a MediaStore);

impl MediaSource for Blocking<'_> {
    fn get(&self, id: &str) -> Option<Arc<Decoded>> {
        self.0.get_blocking(id)
    }
}

#[utoipa::path(post, path = "/preview", tag = "preview", security(("bearer" = [])),
    params(PreviewQuery), request_body = Page,
    responses((status = 200, content_type = "image/png", body = Vec<u8>,
            description = "The page at t=0, white balanced; not shown on the panel"),
        (status = 401, body = ErrorBody),
        (status = 422, body = FieldError, description = "Invalid page, or unknown `media`/`icon`")))]
pub async fn post_preview(
    State(c): State<Shared>,
    Query(q): Query<PreviewQuery>,
    Body(page): Body<Page>,
) -> Result<Response, ApiError> {
    let k = scale(&q)?;
    tokio::task::spawn_blocking(move || {
        let m = &c.state.media;
        validate_page(&page, &|id| m.exists(id))?;
        let icon = match &page.kind {
            PageKind::Text { icon, .. } | PageKind::Value { icon, .. } => icon.as_deref(),
            PageKind::Icon { icon, .. } => Some(icon.as_str()),
            _ => None,
        };
        if icon.is_some_and(|i| !m.exists(i)) {
            return Err(ApiError::Field(FieldError::new("icon", "unknown media")));
        }
        let mut f = Frame::blank();
        let ctx = RenderCtx {
            media: &Blocking(m),
            now: LocalTime::now(),
        };
        render_page(&page.kind, &ctx, 0, &mut f);
        apply_white_balance(&mut f, c.state.settings.get().panel.white_balance);
        to_png(&f, k)
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))?
}
