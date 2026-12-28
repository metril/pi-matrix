//! Living Window API routes (/lw/*).

use super::{ApiError, Body, ErrorBody, Shared};
use crate::lw::data::{
    LwAges, LwAir, LwAmbient, LwCalendar, LwDryer, LwEnergy, LwHouse, LwMedia, LwPrinter, LwRide,
    LwSnapshot, LwVacuum, LwWasher, LwWeather, WxDerived,
};
use crate::lw::image::{ImageStore, Slot};
use crate::lw::world::{world_events, WORLD_META};
use crate::lw::{LwStatus, TimeStatus};
use crate::models::{FieldError, LwSettings, LwSite, LW_LOOKS};
use crate::state::{LwControlAck, LwControlReq, LwCtlError, LW_CARDS, LW_PLAYLISTS, LW_SCENES};
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use std::time::Instant;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwRev {
    pub rev: u64,
}

/// `GET /lw/state`: the stored blocks plus what the unit derived from them.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwStateView {
    pub rev: u64,
    pub site: Option<LwSite>,
    pub lights_on: Option<bool>,
    pub night_force: Option<bool>,
    pub weather: Option<LwWeather>,
    pub washer: Option<LwWasher>,
    pub dryer: Option<LwDryer>,
    pub air: Option<LwAir>,
    pub energy: Option<LwEnergy>,
    pub house: Option<LwHouse>,
    pub calendar: Option<LwCalendar>,
    pub ambient: Option<LwAmbient>,
    pub media: Option<LwMedia>,
    pub printer: Option<LwPrinter>,
    pub vacuum: Option<LwVacuum>,
    /// The stored ride block; `est_ftp_w` is the unit's estimate for the current or last ride
    /// (present even after the block has expired).
    pub ride: Option<LwRide>,
    /// Treated images held in RAM, by slot.
    pub images: LwImagesView,
    /// Mosaic display client; null while none runs (disabled or not configured). Never holds the key.
    pub mosaic: Option<LwMosaicView>,
    /// Null when the weather block is absent or expired (3 h).
    pub derived: Option<WxDerived>,
    /// Seconds since each block was received.
    pub ages: LwAges,
    pub status: Option<LwStatus>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwImageInfo {
    /// Revision to quote in `media.art_rev` or `printer.thumb_rev`.
    pub rev: u64,
    pub w: u32,
    pub h: u32,
    pub age_s: u64,
}

/// What each image slot holds (null while empty).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwImagesView {
    pub now_playing: Option<LwImageInfo>,
    pub gallery: Option<LwImageInfo>,
    pub printer: Option<LwImageInfo>,
}

fn images_view(s: &ImageStore) -> LwImagesView {
    let f = |slot| {
        s.info(slot).map(|i| LwImageInfo {
            rev: i.rev,
            w: i.w as u32,
            h: i.h as u32,
            age_s: i.age_s,
        })
    };
    LwImagesView {
        now_playing: f(Slot::NowPlaying),
        gallery: f(Slot::Gallery),
        printer: f(Slot::Printer),
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwMosaicView {
    pub connected: bool,
    /// `connecting|connected|backoff|auth_failed|group_not_found|group_full|origin_refused`.
    pub state: String,
    pub last_error: Option<String>,
    /// Seconds since the gallery photo changed; null while there is none.
    pub image_age_s: Option<u64>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwImageAck {
    pub slot: String,
    /// Revision the image gets once the unit has treated it.
    pub rev: u64,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwCardInfo {
    pub id: String,
    pub title: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwPlaylistInfo {
    pub id: String,
    pub name: String,
    pub builtin: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwWorldInfo {
    pub id: String,
    pub name: String,
    /// One line on what the weather does to this world.
    pub how: String,
    /// Art style; `classic` for the first 20 worlds.
    pub style: String,
    /// Event ids of the world (empty until the world is ported).
    pub events: Vec<String>,
}

/// A photo look preset: its id, name and the gallery fields it writes (null for `custom`).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwLookInfo {
    pub id: String,
    pub name: String,
    #[schema(value_type = Option<Object>)]
    pub fields: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct LwCatalog {
    pub looks: Vec<LwLookInfo>,
    pub scenes: Vec<String>,
    pub worlds: Vec<LwWorldInfo>,
    pub test_cards: Vec<LwCardInfo>,
    pub playlists: Vec<LwPlaylistInfo>,
}

fn card_title(id: &str) -> &'static str {
    match id {
        "seam" => "Panel seam",
        "floor" => "Black floor",
        "palette" => "Palette",
        "sky" => "Sky ramps",
        "fonts" => "Fonts",
        "clock" => "Clock formats",
        "night" => "Night (15%)",
        _ => "Strip map",
    }
}

fn plain(s: &str) -> String {
    s.to_string()
}

pub(crate) fn catalog() -> LwCatalog {
    LwCatalog {
        looks: LW_LOOKS
            .iter()
            .map(|l| LwLookInfo {
                id: plain(l.id()),
                name: plain(l.name()),
                fields: l.fields(),
            })
            .collect(),
        scenes: LW_SCENES.map(plain).into(),
        worlds: WORLD_META
            .iter()
            .map(|m| LwWorldInfo {
                id: plain(m.id),
                name: plain(m.name),
                how: plain(m.how),
                style: plain(m.style),
                events: world_events(m.id).into_iter().map(plain).collect(),
            })
            .collect(),
        test_cards: LW_CARDS
            .iter()
            .map(|id| LwCardInfo {
                id: plain(id),
                title: card_title(id).into(),
            })
            .collect(),
        playlists: LW_PLAYLISTS
            .iter()
            .map(|id| LwPlaylistInfo {
                id: plain(id),
                name: match *id {
                    "lw-auto" => "Living Window: auto",
                    "lw-home" => "Living Window: home",
                    "lw-laundry" => "Living Window: laundry",
                    "lw-ride" => "Living Window: ride",
                    _ => "Living Window: night",
                }
                .into(),
                builtin: true,
            })
            .collect(),
    }
}

fn view(c: &Shared) -> LwStateView {
    let (data, rev) = c.state.lw_data();
    let now = Instant::now();
    let raw = data.raw();
    let status = c.state.snapshot().lw;
    let est = status.as_ref().and_then(|s| s.est_ftp_w);
    LwStateView {
        rev,
        site: raw.site.flatten(),
        lights_on: raw.lights_on.flatten(),
        night_force: raw.night_force.flatten(),
        weather: raw.weather.flatten(),
        washer: raw.washer.flatten(),
        dryer: raw.dryer.flatten(),
        air: raw.air.flatten(),
        energy: raw.energy.flatten(),
        house: raw.house.flatten(),
        calendar: raw.calendar.flatten(),
        ambient: raw.ambient.flatten(),
        media: raw.media.flatten(),
        printer: raw.printer.flatten(),
        vacuum: raw.vacuum.flatten(),
        ride: ride_view(raw.ride.flatten(), est),
        images: images_view(&data.images.0),
        mosaic: c.state.lw_mosaic_status().map(|m| LwMosaicView {
            connected: m.connected,
            state: m.state.into(),
            last_error: m.last_error,
            image_age_s: data.images.0.info(Slot::Gallery).map(|i| i.age_s),
        }),
        derived: data.derived(now, crate::state::utc_now_s()),
        ages: data.ages(now),
        status,
    }
}

/// The stored ride block with the unit's FTP estimate; the estimate alone when the block is gone.
fn ride_view(r: Option<LwRide>, est: Option<u32>) -> Option<LwRide> {
    match (r, est) {
        (Some(r), e) => Some(LwRide { est_ftp_w: e, ..r }),
        (None, Some(e)) => Some(LwRide {
            est_ftp_w: Some(e),
            ..LwRide::default()
        }),
        (None, None) => None,
    }
}

#[utoipa::path(get, path = "/lw/state", tag = "living-window", security(("bearer" = [])),
    responses((status = 200, body = LwStateView), (status = 401, body = ErrorBody)))]
pub async fn get_state(State(c): State<Shared>) -> Json<LwStateView> {
    Json(view(&c))
}

#[utoipa::path(put, path = "/lw/state", tag = "living-window", security(("bearer" = [])),
    request_body = LwSnapshot,
    responses((status = 200, body = LwRev), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError)))]
pub async fn put_state(
    State(c): State<Shared>,
    Body(s): Body<LwSnapshot>,
) -> Result<Json<LwRev>, ApiError> {
    Ok(Json(LwRev {
        rev: c.state.lw_push(&s, true).map_err(ApiError::Field)?,
    }))
}

#[utoipa::path(patch, path = "/lw/state", tag = "living-window", security(("bearer" = [])),
    request_body = LwSnapshot,
    responses((status = 200, body = LwRev), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError)))]
pub async fn patch_state(
    State(c): State<Shared>,
    Body(s): Body<LwSnapshot>,
) -> Result<Json<LwRev>, ApiError> {
    Ok(Json(LwRev {
        rev: c.state.lw_push(&s, false).map_err(ApiError::Field)?,
    }))
}

#[utoipa::path(get, path = "/lw/settings", tag = "living-window", security(("bearer" = [])),
    responses((status = 200, body = LwSettings), (status = 401, body = ErrorBody)))]
pub async fn get_settings(State(c): State<Shared>) -> Json<serde_json::Value> {
    Json(with_defaults(&c.state.settings.get().living_window))
}

/// API view of the settings: `rotation` and `floor` are always present (persistence omits them while default).
pub(crate) fn with_defaults(s: &LwSettings) -> serde_json::Value {
    let mut shown = s.clone();
    shown.mosaic = s.mosaic.redacted();
    let mut v = serde_json::to_value(&shown).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.insert(
            "rotation".into(),
            serde_json::to_value(&s.rotation).unwrap_or_default(),
        );
        o.insert(
            "home_loop".into(),
            serde_json::to_value(&s.home_loop).unwrap_or_default(),
        );
        o.insert(
            "gallery_order".into(),
            serde_json::to_value(&s.gallery_order).unwrap_or_default(),
        );
        o.insert(
            "floor".into(),
            serde_json::to_value(s.floor).unwrap_or_default(),
        );
        o.insert(
            "mosaic".into(),
            serde_json::to_value(&shown.mosaic).unwrap_or_default(),
        );
        o.insert(
            "gallery".into(),
            serde_json::to_value(s.gallery).unwrap_or_default(),
        );
        o.insert(
            "images".into(),
            serde_json::to_value(&s.images).unwrap_or_default(),
        );
    }
    v
}

/// Update the Living Window settings.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
/// The Mosaic `api_key` is write-only and kept unless `api_key` or `clear_api_key` is sent.
#[utoipa::path(put, path = "/lw/settings", tag = "living-window", security(("bearer" = [])),
    request_body = LwSettings,
    responses((status = 200, body = LwSettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_settings(
    State(c): State<Shared>,
    Body(s): Body<serde_json::Value>,
) -> Result<Json<serde_json::Value>, ApiError> {
    tokio::task::spawn_blocking(move || c.state.patch_lw_settings(s))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?
        .map(|s| Json(with_defaults(&s)))
        .map_err(Into::into)
}

#[utoipa::path(post, path = "/lw/gallery/reset", tag = "living-window", security(("bearer" = [])),
    responses((status = 200, body = LwSettings), (status = 401, body = ErrorBody),
        (status = 500, body = ErrorBody)))]
pub async fn post_gallery_reset(
    State(c): State<Shared>,
) -> Result<Json<serde_json::Value>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let mut s = c.state.settings.get().living_window;
        s.gallery = Default::default();
        c.state.set_lw_settings(s)
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))?
    .map(|s| Json(with_defaults(&s)))
    .map_err(Into::into)
}

#[utoipa::path(get, path = "/lw/catalog", tag = "living-window", security(("bearer" = [])),
    responses((status = 200, body = LwCatalog), (status = 401, body = ErrorBody)))]
pub async fn get_catalog() -> Json<LwCatalog> {
    Json(catalog())
}

#[utoipa::path(get, path = "/lw/time", tag = "living-window", security(("bearer" = [])),
    responses((status = 200, body = TimeStatus), (status = 401, body = ErrorBody)))]
pub async fn get_time(State(c): State<Shared>) -> Json<TimeStatus> {
    Json(c.state.snapshot().time)
}

#[utoipa::path(post, path = "/lw/control", tag = "living-window", security(("bearer" = [])),
    request_body = LwControlReq,
    responses((status = 200, body = LwControlAck), (status = 401, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "Living Window is disabled"),
        (status = 422, body = FieldError)))]
pub async fn post_control(
    State(c): State<Shared>,
    Body(r): Body<LwControlReq>,
) -> Result<Json<LwControlAck>, ApiError> {
    match c.state.lw_control(r) {
        Ok(a) => Ok(Json(a)),
        Err(LwCtlError::Disabled) => Err(ApiError::StatusMsg(
            StatusCode::CONFLICT,
            "living window is disabled".into(),
        )),
        Err(LwCtlError::Invalid(f)) => Err(ApiError::Field(f)),
    }
}

#[utoipa::path(put, path = "/lw/images/{slot}", tag = "living-window", security(("bearer" = [])),
    params(("slot" = String, Path, description = "now_playing, gallery or printer")),
    request_body(content = Vec<u8>, content_type = "application/octet-stream",
        description = "PNG, JPEG or GIF bytes, at most 4 MiB. Held in RAM only."),
    responses((status = 202, body = LwImageAck), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "Unknown slot"),
        (status = 409, body = ErrorBody, description = "lw_disabled"),
        (status = 413, body = ErrorBody), (status = 415, body = ErrorBody)))]
pub async fn put_image(
    State(c): State<Shared>,
    Path(slot): Path<String>,
    body: Result<Bytes, BytesRejection>,
) -> Result<(StatusCode, Json<LwImageAck>), ApiError> {
    let Some(sl) = Slot::parse(&slot) else {
        return Err(ApiError::Status(StatusCode::NOT_FOUND));
    };
    if !c.state.settings.get().living_window.enabled {
        return Err(ApiError::StatusMsg(
            StatusCode::CONFLICT,
            "lw_disabled".into(),
        ));
    }
    let body = body.map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ApiError::TooLarge
        } else {
            ApiError::Field(FieldError::new("body", &e.body_text()))
        }
    })?;
    if !matches!(
        image::guess_format(&body),
        Ok(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::Gif)
    ) {
        return Err(ApiError::StatusMsg(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "only PNG, JPEG and GIF are supported".into(),
        ));
    }
    let rev = c
        .state
        .lw_put_image(sl, body.into())
        .map_err(|_| ApiError::StatusMsg(StatusCode::CONFLICT, "lw_disabled".into()))?;
    Ok((StatusCode::ACCEPTED, Json(LwImageAck { slot, rev })))
}
