use super::{ApiError, Body, ErrorBody, Shared};
use crate::library::{validate_page, Page};
use crate::media::{Decoded, MediaStore};
use crate::models::FieldError;
use crate::pages::{render_page, LocalTime, MediaSource, RenderCtx};
use crate::render::{apply_white_balance, Frame, PANEL_H, PANEL_W};
use axum::body::Bytes;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use image::{codecs::jpeg::JpegEncoder, codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use serde::Deserialize;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::{Relaxed, SeqCst};
use std::sync::Arc;
use std::time::Duration;
use utoipa::IntoParams;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PreviewQuery {
    /// Integer 1-8, default 4.
    #[param(value_type = Option<u32>)]
    scale: Option<String>,
}

fn scale_of(s: &str) -> Result<usize, ApiError> {
    match s.parse::<usize>() {
        Ok(n @ 1..=8) => Ok(n),
        _ => Err(ApiError::Field(FieldError::new("scale", "must be 1-8"))),
    }
}

fn scale(q: &PreviewQuery) -> Result<usize, ApiError> {
    q.scale.as_deref().map_or(Ok(4), scale_of)
}

/// Nearest-neighbour upscale to packed RGB8.
fn upscale(f: &Frame, k: usize) -> (Vec<u8>, u32, u32) {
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
    (raw, w as u32, h as u32)
}

#[derive(Clone, Copy, PartialEq)]
enum Fmt {
    Png,
    Jpeg,
}

impl Fmt {
    fn mime(self) -> &'static str {
        match self {
            Fmt::Png => "image/png",
            Fmt::Jpeg => "image/jpeg",
        }
    }
}

fn encode(f: &Frame, k: usize, fmt: Fmt) -> Result<Vec<u8>, ApiError> {
    let (raw, w, h) = upscale(f, k);
    let mut out = Vec::new();
    match fmt {
        Fmt::Png => PngEncoder::new(&mut out).write_image(&raw, w, h, ExtendedColorType::Rgb8),
        Fmt::Jpeg => JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY).write_image(
            &raw,
            w,
            h,
            ExtendedColorType::Rgb8,
        ),
    }
    .map_err(|e| ApiError::Server(e.to_string()))?;
    Ok(out)
}

fn to_png(f: &Frame, k: usize) -> Result<Response, ApiError> {
    Ok((
        [(header::CONTENT_TYPE, "image/png")],
        encode(f, k, Fmt::Png)?,
    )
        .into_response())
}

const JPEG_QUALITY: u8 = 90;
const MAX_STREAMS: usize = 6;
/// A part the client has not taken within this long ends the stream.
const SEND_TIMEOUT: Duration = Duration::from_secs(15);
static MIN_GAP_MS: AtomicU64 = AtomicU64::new(200);
static HEARTBEAT_MS: AtomicU64 = AtomicU64::new(5000);

/// Test hook: shorten the part spacing and the idle re-send interval.
#[doc(hidden)]
pub fn set_stream_timing(min_gap: Duration, heartbeat: Duration) {
    MIN_GAP_MS.store(min_gap.as_millis() as u64, Relaxed);
    HEARTBEAT_MS.store(heartbeat.as_millis() as u64, Relaxed);
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct StreamQuery {
    /// `jpeg` (default) or `png`.
    format: Option<String>,
    /// Integer 1-8, default 4.
    #[param(value_type = Option<u32>)]
    scale: Option<String>,
}

/// Holds one of the `MAX_STREAMS` slots until dropped.
struct StreamSlot(Shared);

impl Drop for StreamSlot {
    fn drop(&mut self) {
        self.0.streams_open.fetch_sub(1, SeqCst);
    }
}

struct Stream {
    c: Shared,
    _slot: StreamSlot,
    token: String,
    k: usize,
    fmt: Fmt,
    rx: tokio::sync::watch::Receiver<u64>,
    revoked: tokio::sync::broadcast::Receiver<()>,
    /// Raw frame and white balance behind `part`.
    last: Option<(Frame, [f32; 3])>,
    part: Bytes,
    sent_at: tokio::time::Instant,
}

impl Stream {
    /// The next part to send, or None when the stream is over.
    async fn next_part(&mut self) -> Option<Bytes> {
        let first = self.last.is_none();
        loop {
            let ms = |a: &AtomicU64| Duration::from_millis(a.load(Relaxed));
            let mut heartbeat = false;
            if !first {
                tokio::select! {
                    r = self.rx.changed() => if r.is_err() { return None },
                    _ = tokio::time::sleep_until(self.sent_at + ms(&HEARTBEAT_MS)) => heartbeat = true,
                    _ = self.revoked.recv() => {}
                }
            }
            if self.c.state.is_stopped() || !self.c.tokens.valid(&self.token) {
                return None;
            }
            if heartbeat {
                self.sent_at = tokio::time::Instant::now();
                return Some(self.part.clone());
            }
            if !first {
                tokio::time::sleep_until(self.sent_at + ms(&MIN_GAP_MS)).await;
                if self.c.state.is_stopped() {
                    return None;
                }
            }
            let frame = self.c.state.preview_frame();
            let wb = self.c.state.settings.get().panel.white_balance;
            if self
                .last
                .as_ref()
                .is_some_and(|(f, w)| *f == frame && *w == wb)
            {
                continue;
            }
            let (k, fmt) = (self.k, self.fmt);
            let shown = frame.clone();
            let body = tokio::task::spawn_blocking(move || {
                let mut f = shown;
                apply_white_balance(&mut f, wb);
                encode(&f, k, fmt)
            })
            .await
            .ok()?
            .ok()?;
            let mut part = Vec::with_capacity(body.len() + 96);
            part.extend_from_slice(
                format!(
                    "--frame\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n",
                    fmt.mime(),
                    body.len()
                )
                .as_bytes(),
            );
            part.extend_from_slice(&body);
            part.extend_from_slice(b"\r\n");
            self.part = part.into();
            self.last = Some((frame, wb));
            self.sent_at = tokio::time::Instant::now();
            return Some(self.part.clone());
        }
    }
}

/// Live preview as `multipart/x-mixed-replace` (boundary `frame`): one JPEG or PNG part
/// per changed frame, at most 5 per second, and the last part again after 5 s of
/// quiet. Slow readers skip frames. The stream ends on shutdown or token revoke.
#[utoipa::path(get, path = "/preview/stream", tag = "preview", security(("bearer" = [])),
    params(StreamQuery),
    responses((status = 200, content_type = "multipart/x-mixed-replace", body = Vec<u8>,
            description = "Frames after white balance, before the power limit"),
        (status = 401, body = ErrorBody), (status = 422, body = FieldError),
        (status = 503, body = ErrorBody, description = "Already 6 preview streams open")))]
pub async fn get_stream(
    State(c): State<Shared>,
    headers: HeaderMap,
    Query(q): Query<StreamQuery>,
) -> Result<Response, ApiError> {
    let k = match q.scale.as_deref() {
        None => 4,
        Some(s) => scale_of(s)?,
    };
    let fmt = match q.format.as_deref() {
        None | Some("jpeg") => Fmt::Jpeg,
        Some("png") => Fmt::Png,
        _ => {
            return Err(ApiError::Field(FieldError::new(
                "format",
                "must be jpeg or png",
            )))
        }
    };
    if c.streams_open.fetch_add(1, SeqCst) >= MAX_STREAMS {
        c.streams_open.fetch_sub(1, SeqCst);
        return Err(ApiError::Status(StatusCode::SERVICE_UNAVAILABLE));
    }
    let slot = StreamSlot(c.clone());
    let st = Stream {
        token: super::auth::bearer_in(&headers).unwrap_or_default(),
        rx: c.state.frame_ticks(),
        revoked: c.revoked.subscribe(),
        c,
        _slot: slot,
        k,
        fmt,
        last: None,
        part: Bytes::new(),
        sent_at: tokio::time::Instant::now(),
    };
    // A producer task behind a one-part channel: a client that stops reading (or half-open
    // TCP) fills it, the send times out and the task ends, freeing the slot.
    let (tx, rx) = tokio::sync::mpsc::channel::<Bytes>(1);
    tokio::spawn(async move {
        let mut st = st;
        loop {
            let part = tokio::select! {
                p = st.next_part() => p,
                () = tx.closed() => None,
            };
            let Some(part) = part else { break };
            if tx.send_timeout(part, SEND_TIMEOUT).await.is_err() {
                break;
            }
        }
    });
    let body = futures_util::stream::unfold(rx, |mut rx| async move {
        let part = rx.recv().await?;
        Some((Ok::<_, std::convert::Infallible>(part), rx))
    });
    Ok((
        [
            (
                header::CONTENT_TYPE,
                "multipart/x-mixed-replace; boundary=frame",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        axum::body::Body::from_stream(body),
    )
        .into_response())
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
    tokio::task::spawn_blocking(move || to_png(&f, k))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?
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
