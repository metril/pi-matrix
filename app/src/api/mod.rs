//! HTTP API under `/api/v1`: routes, auth, pairing, events and the OpenAPI document.

mod auth;
mod backup;
mod display;
mod events;
mod host;
mod library;
mod lw;
mod media;
mod notify;
mod preview;
mod routes;
mod setup;
mod tls;
mod update;
mod web;

pub use auth::LocalAddr;
#[doc(hidden)]
pub use preview::set_stream_timing;
pub use setup::SetupWatcher;

/// The `GET /lw/settings` JSON (Mosaic key redacted); also carried by `lw_settings` events.
pub fn lw_settings_view(s: &crate::models::LwSettings) -> serde_json::Value {
    lw::with_defaults(s)
}

use crate::library::LibError;
use crate::media::MediaError;
use crate::models::FieldError;
use crate::settings::SettingsError;
use crate::state::AppState;
use crate::system::{OsPaths, SystemOps};
use axum::extract::DefaultBodyLimit;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{middleware, Json, Router};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi, ToSchema};

#[derive(Clone)]
pub struct ApiConfig {
    pub data_dir: PathBuf,
    pub unit_id: String,
    /// Called (after 1 s) by `POST /system/reboot`.
    pub reboot: Arc<dyn Fn() + Send + Sync>,
    /// Called (after 1 s) by `POST /system/shutdown`.
    pub shutdown: Arc<dyn Fn() + Send + Sync>,
    pub os: OsPaths,
    pub ops: Arc<dyn SystemOps>,
    pub updater: crate::update::UpdaterHandle,
}

pub(crate) struct Ctx {
    pub state: Arc<AppState>,
    pub cfg: ApiConfig,
    pub tokens: auth::Tokens,
    pub pairing: auth::Pairing,
    pub setup: setup::Setup,
    /// Held while a setup request is applied.
    pub apply: std::sync::Mutex<()>,
    /// Held by a running backup export or restore (one at a time).
    pub backup: Arc<tokio::sync::Mutex<()>>,
    pub ws_open: std::sync::atomic::AtomicUsize,
    pub streams_open: std::sync::atomic::AtomicUsize,
    /// Pinged after a token is revoked so its event sockets can close.
    pub revoked: tokio::sync::broadcast::Sender<()>,
    /// Extra allowed `Host` names (`PI_MATRIX_ALLOWED_HOSTS`).
    pub extra_hosts: Vec<String>,
    pub own_ips: host::OwnIps,
    pub net: Arc<crate::netwatch::Handle>,
    pub tls: Arc<crate::tls::TlsStore>,
    /// Port the HTTPS listener answers on (for the port-80 redirect).
    pub tls_port: u16,
}

pub(crate) type Shared = Arc<Ctx>;

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: String,
}

/// 409 body: ids of what still uses the thing being deleted (`panel` when the panel shows it).
#[derive(Serialize, ToSchema)]
pub struct InUse {
    pub referrers: Vec<String>,
}

/// Error mapped to a status and JSON body.
pub(crate) enum ApiError {
    Field(FieldError),
    Server(String),
    Status(StatusCode),
    StatusMsg(StatusCode, String),
    InUse(Vec<String>),
    Full,
    TooLarge,
}

impl From<LibError> for ApiError {
    fn from(e: LibError) -> Self {
        match e {
            LibError::Invalid(f) => ApiError::Field(f),
            LibError::NotFound => ApiError::Status(StatusCode::NOT_FOUND),
            LibError::InUse(r) => ApiError::InUse(r),
            LibError::Full => {
                ApiError::StatusMsg(StatusCode::INSUFFICIENT_STORAGE, "library full".into())
            }
            LibError::Io(m) => ApiError::Server(m),
        }
    }
}

impl From<MediaError> for ApiError {
    fn from(e: MediaError) -> Self {
        match e {
            MediaError::Invalid(f) => ApiError::Field(f),
            MediaError::TooLarge => ApiError::TooLarge,
            MediaError::Full => ApiError::Full,
            MediaError::NotFound => ApiError::Status(StatusCode::NOT_FOUND),
            MediaError::Io(m) => ApiError::Server(m),
        }
    }
}

impl From<SettingsError> for ApiError {
    fn from(e: SettingsError) -> Self {
        match e {
            SettingsError::Invalid(f) => ApiError::Field(f),
            SettingsError::Io(m) => ApiError::Server(m),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::Field(f) => (StatusCode::UNPROCESSABLE_ENTITY, Json(f)).into_response(),
            ApiError::Server(error) => {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorBody { error })).into_response()
            }
            ApiError::InUse(referrers) => {
                (StatusCode::CONFLICT, Json(InUse { referrers })).into_response()
            }
            ApiError::Full => (
                StatusCode::INSUFFICIENT_STORAGE,
                Json(ErrorBody {
                    error: "storage full".into(),
                }),
            )
                .into_response(),
            ApiError::TooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(ErrorBody {
                    error: "body too large".into(),
                }),
            )
                .into_response(),
            ApiError::StatusMsg(s, error) => (s, Json(ErrorBody { error })).into_response(),
            ApiError::Status(s) => (
                s,
                Json(ErrorBody {
                    error: s.canonical_reason().unwrap_or("error").to_string(),
                }),
            )
                .into_response(),
        }
    }
}

/// JSON body extractor; any malformed body is a 422 `FieldError` with field `body`.
pub(crate) struct Body<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Body<T> {
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(Body(v)),
            Err(e) if e.status() == StatusCode::PAYLOAD_TOO_LARGE => Err(ApiError::TooLarge),
            Err(e) => Err(ApiError::Field(FieldError::new("body", &e.body_text()))),
        }
    }
}

struct Security;

impl Modify for Security {
    fn modify(&self, o: &mut utoipa::openapi::OpenApi) {
        let c = o.components.get_or_insert_with(Default::default);
        c.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(title = "pi-matrix", license(name = "Proprietary"), description = "Control API for the pi-matrix LED case. Malformed or invalid request bodies are answered with 422 and a FieldError."),
    paths(
        routes::health, auth::pair_start, auth::pair, auth::revoke_token, auth::list_tokens, auth::delete_token, auth::create_tls_token, auth::challenge, routes::state, routes::capabilities,
        routes::put_panel, routes::put_strip, routes::get_fan, routes::put_fan, routes::put_power, routes::get_telemetry, routes::put_telemetry, routes::get_network_settings, routes::put_network_settings,
        events::events, routes::licenses, routes::reboot, routes::shutdown, update::get_update, update::post_update, update::post_update_check, update::put_update,
        setup::post_setup, setup::put_ssh_key, setup::delete_ssh_key,
        setup::get_ssh_key, setup::get_network, setup::put_network_primary,
        tls::get_tls, tls::put_tls, tls::delete_tls, tls::get_tls_certificate,
        library::list_pages, library::get_page, library::put_page, library::patch_page_data, library::delete_page,
        library::list_playlists, library::put_playlist, library::delete_playlist,
        media::list_media, media::upload_media, media::get_media, media::delete_media,
        display::post_step,
        display::post_pause,
        notify::list, notify::post, notify::dismiss, notify::clear,
        preview::get_preview, preview::post_preview, preview::get_stream,
        backup::get_backup, backup::restore,
        lw::get_state, lw::put_state, lw::patch_state, lw::get_settings, lw::put_settings,
        lw::get_catalog, lw::get_time, lw::post_control, lw::post_gallery_reset, lw::put_image
    ),
    components(schemas(
        crate::state::Event, crate::state::FullState, FieldError, ErrorBody,
        routes::Health, routes::Capabilities, routes::PanelSize,
        auth::PairRequest, auth::PairResponse, auth::TokenInfo, auth::Scope, auth::TlsTokenRequest, auth::TlsTokenResponse, auth::ChallengeResponse, tls::TlsUpload, crate::tls::TlsInfo,
        InUse, routes::Limits, routes::MediaUsage,
        crate::library::Page, crate::library::PageKind, crate::library::PageData,
        crate::library::Playlist, library::PlaylistIn, crate::library::PlaylistItem, crate::media::MediaInfo,
        crate::display::Notification, crate::display::NotificationInfo, notify::Queued,
        display::StepReq, display::PauseReq, crate::state::StepAck, crate::state::StepTarget, crate::display::StepDir,
        crate::models::Settings,
        crate::models::UpdateSettings, crate::models::NetworkSettings, crate::update::UpdateStatus, crate::update::UpdateState,
        crate::update::ChannelStatus, crate::update::UpdateTarget, crate::update::InstallRequest,
        crate::system::SetupRequest, crate::system::WifiCreds, setup::SshKeys,
        crate::system::SshStatus, crate::system::SshKeyInfo, crate::system::NetworkStatus,
        crate::system::NetInterface,
        crate::models::LwSettings, crate::models::LwSite, crate::models::LwClock,
        crate::models::LwColon, crate::models::LwNight, crate::models::LwTempUnit,
        crate::lw::data::LwSnapshot, crate::lw::data::LwUnits, crate::lw::data::LwWeather, crate::lw::data::LwToday,
        crate::lw::data::LwTomorrow, crate::lw::data::LwHourly, crate::lw::data::LwAges,
        crate::lw::data::LwWasher, crate::lw::data::LwDryer, crate::lw::data::LwAir,
        crate::lw::data::LwEnergy, crate::lw::data::LwCircuit, crate::lw::data::LwUps,
        crate::lw::data::LwHouse, crate::lw::data::LwLeak, crate::lw::data::LwGarage,
        crate::lw::data::LwWindow, crate::lw::data::LwCalendar, crate::lw::data::LwCalEvent,
        crate::lw::data::WxDerived, crate::lw::LwStatus, crate::lw::TimeStatus,
        crate::lw::time::TimeSource, crate::lw::time::TimeState,
        crate::models::LwPtp, crate::models::LwPtpTransport, crate::lw::ptp::PtpStatus, crate::lw::ptp::PtpState,
        crate::state::LwControlReq, crate::state::LwControlAck,
        lw::LwRev, lw::LwImageAck, lw::LwMosaicView, crate::models::LwMosaic, crate::models::LwGallery, crate::models::LwGalleryRow, crate::models::LwGalleryKind, crate::models::LwLook, lw::LwLookInfo, crate::models::LwPalette, crate::models::LwDither, crate::models::LwPortrait, crate::models::LwLandscape, crate::models::LwBarFill, crate::models::LwFocus, crate::models::LwCropAspect, crate::models::LwMotion, crate::models::LwImages, lw::LwImageInfo, lw::LwImagesView, crate::lw::data::LwMedia, lw::LwStateView, lw::LwCatalog, lw::LwWorldInfo, lw::LwCardInfo, lw::LwPlaylistInfo
    )),
    modifiers(&Security),
    servers((url = "/api/v1"))
)]
struct ApiDoc;

/// The OpenAPI document as pretty JSON (no trailing newline).
pub fn openapi_json() -> String {
    let mut doc = ApiDoc::openapi();
    doc.info.version = env!("CARGO_PKG_VERSION").to_string();
    serde_json::to_string_pretty(&doc).expect("openapi serializes")
}

/// The router without the setup watcher (it needs a tokio runtime); see `router_and_watcher`.
pub fn router(state: Arc<AppState>, cfg: ApiConfig) -> Router {
    router_and_watcher(state, cfg).0
}

/// The routers and shared handles of one unit.
pub struct Parts {
    /// Serves HTTPS (and tests): no redirect.
    pub https: Router,
    /// Port 80: like `https`, but sends browsers to HTTPS (see `host::redirect`).
    pub http: Router,
    pub watcher: SetupWatcher,
    /// Tell it about network changes (`netwatch::listen` does).
    pub net: Arc<crate::netwatch::Handle>,
    pub tls: Arc<crate::tls::TlsStore>,
}

/// The router plus the setup watcher. Call `SetupWatcher::spawn` from inside the runtime;
/// without it the setup screen never appears and the setup code is never made.
pub fn router_and_watcher(state: Arc<AppState>, cfg: ApiConfig) -> (Router, SetupWatcher) {
    let p = router_parts(state, cfg, 443);
    (p.https, p.watcher)
}

/// All of it. `tls_port` is where the port-80 redirect points.
pub fn router_parts(state: Arc<AppState>, cfg: ApiConfig, tls_port: u16) -> Parts {
    backup::sweep(&cfg.data_dir);
    let tokens = auth::Tokens::load(&cfg.data_dir);
    let (name, ips) = (
        crate::system::current_hostname(&cfg.os),
        host::interface_ips(),
    );
    let tls = Arc::new(
        match crate::tls::TlsStore::open(&cfg.data_dir, &name, &ips) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("tls: cannot prepare {}/tls: {e}", cfg.data_dir.display());
                // Keep the unit reachable: an in-memory self-signed certificate.
                crate::tls::TlsStore::in_memory(&name, &ips)
            }
        },
    );
    let net = crate::netwatch::Handle::new();
    let ctx: Shared = Arc::new(Ctx {
        state,
        cfg,
        tokens,
        pairing: auth::Pairing::default(),
        setup: Default::default(),
        apply: Default::default(),
        backup: Default::default(),
        ws_open: Default::default(),
        streams_open: Default::default(),
        revoked: tokio::sync::broadcast::channel(16).0,
        extra_hosts: std::env::var("PI_MATRIX_ALLOWED_HOSTS")
            .unwrap_or_default()
            .split(',')
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| !h.is_empty())
            .collect(),
        own_ips: Default::default(),
        net: net.clone(),
        tls: tls.clone(),
        tls_port,
    });
    let protected = Router::new()
        .route("/state", get(routes::state))
        .route("/capabilities", get(routes::capabilities))
        .route("/auth/token", delete(auth::revoke_token))
        .route("/auth/tokens", get(auth::list_tokens))
        .route("/auth/tokens/{id}", delete(auth::delete_token))
        .route("/panel", put(routes::put_panel).patch(routes::put_panel))
        .route("/strip", put(routes::put_strip).patch(routes::put_strip))
        .route(
            "/fans/{n}",
            get(routes::get_fan)
                .put(routes::put_fan)
                .patch(routes::put_fan),
        )
        .route("/power", put(routes::put_power).patch(routes::put_power))
        .route(
            "/telemetry",
            get(routes::get_telemetry)
                .put(routes::put_telemetry)
                .patch(routes::put_telemetry),
        )
        .route(
            "/settings/network",
            get(routes::get_network_settings)
                .put(routes::put_network_settings)
                .patch(routes::put_network_settings),
        )
        .route("/events", get(events::events))
        .route("/pages", get(library::list_pages))
        .route(
            "/pages/{id}",
            get(library::get_page)
                .put(library::put_page)
                .delete(library::delete_page),
        )
        .route("/pages/{id}/data", patch(library::patch_page_data))
        .route("/playlists", get(library::list_playlists))
        .route(
            "/playlists/{id}",
            put(library::put_playlist).delete(library::delete_playlist),
        )
        .route("/media", get(media::list_media))
        .route(
            "/media",
            post(media::upload_media).layer(DefaultBodyLimit::max(crate::media::MAX_UPLOAD)),
        )
        .route(
            "/media/{id}",
            get(media::get_media).delete(media::delete_media),
        )
        .route(
            "/notifications",
            get(notify::list).post(notify::post).delete(notify::clear),
        )
        .route("/notifications/{id}", delete(notify::dismiss))
        .route("/display/step", post(display::post_step))
        .route("/display/pause", post(display::post_pause))
        .route(
            "/preview",
            get(preview::get_preview).post(preview::post_preview),
        )
        .route("/preview/stream", get(preview::get_stream))
        .route("/system/backup", get(backup::get_backup))
        .route(
            "/system/restore",
            post(backup::restore).layer(DefaultBodyLimit::disable()),
        )
        .route("/system/licenses", get(routes::licenses))
        .route("/system/reboot", post(routes::reboot))
        .route("/system/shutdown", post(routes::shutdown))
        .route("/system/update/check", post(update::post_update_check))
        .route(
            "/system/update",
            get(update::get_update)
                .post(update::post_update)
                .put(update::put_update)
                .patch(update::put_update),
        )
        .route(
            "/system/ssh-key",
            get(setup::get_ssh_key)
                .put(setup::put_ssh_key)
                .delete(setup::delete_ssh_key),
        )
        .route("/system/network", get(setup::get_network))
        .route("/system/network/primary", put(setup::put_network_primary))
        .route(
            "/system/tls",
            get(tls::get_tls)
                .put(tls::put_tls)
                .delete(tls::delete_tls)
                .layer(DefaultBodyLimit::max(crate::tls::MAX_BODY)),
        )
        .route("/system/tls/certificate", get(tls::get_tls_certificate))
        .route("/auth/tokens/tls", post(auth::create_tls_token))
        .route(
            "/lw/state",
            get(lw::get_state).put(lw::put_state).patch(lw::patch_state),
        )
        .route(
            "/lw/settings",
            get(lw::get_settings)
                .put(lw::put_settings)
                .patch(lw::put_settings),
        )
        .route("/lw/catalog", get(lw::get_catalog))
        .route("/lw/time", get(lw::get_time))
        .route("/lw/control", post(lw::post_control))
        .route("/lw/gallery/reset", post(lw::post_gallery_reset))
        .route(
            "/lw/images/{slot}",
            put(lw::put_image).layer(DefaultBodyLimit::max(crate::media::MAX_UPLOAD)),
        )
        .route_layer(middleware::from_fn_with_state(ctx.clone(), auth::require));
    let open = Router::new()
        .route("/health", get(routes::health))
        .route("/auth/challenge", get(auth::challenge))
        .route("/pair/start", post(auth::pair_start))
        .route("/pair", post(auth::pair))
        .route("/setup", post(setup::post_setup));
    let build = |redirect: bool| {
        let mut app = Router::new()
            .nest("/api/v1", open.clone().merge(protected.clone()))
            .route("/", get(web::index))
            .route("/setup", get(web::index))
            .route("/assets/{name}", get(web::asset))
            .fallback(setup::fallback);
        if redirect {
            app = app.layer(middleware::from_fn_with_state(ctx.clone(), host::redirect));
        }
        app.layer(middleware::from_fn_with_state(ctx.clone(), host::check))
            .with_state(ctx.clone())
    };
    Parts {
        https: build(false),
        http: build(true),
        watcher: SetupWatcher(ctx),
        net,
        tls,
    }
}
