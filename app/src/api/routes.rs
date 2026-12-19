use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{
    FanSettings, FieldError, NetworkSettings, PanelSettings, PanelUpdate, PowerSettings,
    StripSettings, TelemetrySettings, CONTENT_TYPES, STRIP_EFFECTS,
};
use crate::settings::SettingsError;
use crate::state::FullState;
use axum::extract::{FromRequest, Path, Request, State};
use axum::http::{header, StatusCode};
use axum::Json;
use serde::Serialize;
use std::time::Duration;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Health {
    pub ok: bool,
    pub version: String,
    pub unit_id: String,
    pub hostname: String,
    pub setup_mode: bool,
}

#[utoipa::path(get, path = "/health", tag = "system", security(()),
    responses((status = 200, body = Health)))]
pub async fn health(State(c): State<Shared>) -> Json<Health> {
    Json(Health {
        ok: true,
        version: env!("CARGO_PKG_VERSION").into(),
        unit_id: c.cfg.unit_id.clone(),
        hostname: crate::system::current_hostname(&c.cfg.os),
        setup_mode: c.setup.active(),
    })
}

#[utoipa::path(get, path = "/state", tag = "state", security(("bearer" = [])),
    responses((status = 200, body = FullState), (status = 401, body = ErrorBody)))]
pub async fn state(State(c): State<Shared>) -> Json<FullState> {
    Json(c.state.snapshot())
}

#[derive(Serialize, ToSchema)]
pub struct PanelSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize, ToSchema)]
pub struct Limits {
    pub upload_bytes: u64,
    pub media_items: u32,
    pub media_bytes: u64,
    pub pages: u32,
    pub playlists: u32,
    pub playlist_items: u32,
    pub notifications: u32,
}

#[derive(Serialize, ToSchema)]
pub struct MediaUsage {
    pub items: u32,
    pub bytes: u64,
}

#[derive(Serialize, ToSchema)]
pub struct Capabilities {
    pub page_types: Vec<String>,
    pub limits: Limits,
    pub media_used: MediaUsage,
    pub content_types: Vec<String>,
    pub strip_effects: Vec<String>,
    pub panel: PanelSize,
    pub strip_leds: u32,
    pub fans: u32,
    pub api_version: u32,
    /// Living Window is built in (see `/lw/settings` for whether it is enabled).
    pub living_window: bool,
    pub unit_id: String,
    /// `PUT`/`PATCH` on the settings endpoints are JSON merge-patches.
    pub settings_patch: bool,
}

#[utoipa::path(get, path = "/capabilities", tag = "state", security(("bearer" = [])),
    responses((status = 200, body = Capabilities), (status = 401, body = ErrorBody)))]
pub async fn capabilities(State(c): State<Shared>) -> Json<Capabilities> {
    let quota = crate::media::Quota::default();
    let (items, bytes) = c.state.media.usage();
    let lw_on = c.state.settings.get().living_window.enabled;
    Json(Capabilities {
        page_types: crate::library::PAGE_TYPES.map(String::from).into(),
        limits: Limits {
            upload_bytes: crate::media::MAX_UPLOAD as u64,
            media_items: quota.items as u32,
            media_bytes: quota.bytes,
            pages: crate::library::MAX_PAGES as u32,
            playlists: crate::library::MAX_PLAYLISTS as u32,
            playlist_items: crate::library::MAX_ITEMS as u32,
            notifications: crate::display::MAX_QUEUE as u32,
        },
        media_used: MediaUsage { items, bytes },
        content_types: CONTENT_TYPES.map(String::from).into(),
        strip_effects: STRIP_EFFECTS
            .iter()
            .filter(|e| lw_on || **e != "scene")
            .map(|e| (*e).to_string())
            .collect(),
        panel: PanelSize {
            width: 128,
            height: 64,
        },
        strip_leds: 46,
        fans: 2,
        api_version: 2,
        living_window: true,
        unit_id: c.cfg.unit_id.clone(),
        settings_patch: true,
    })
}

/// Run a blocking setter off the async runtime.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, SettingsError> + Send + 'static,
) -> Result<Json<T>, ApiError> {
    match tokio::task::spawn_blocking(f).await {
        Ok(r) => Ok(Json(r?)),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

/// Update the panel settings.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
#[utoipa::path(put, path = "/panel", tag = "settings", security(("bearer" = [])),
    request_body = PanelUpdate,
    responses((status = 200, body = PanelSettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_panel(
    State(c): State<Shared>,
    Body(p): Body<serde_json::Value>,
) -> Result<Json<PanelSettings>, ApiError> {
    blocking(move || c.state.patch_panel(p)).await
}

/// Update the LED strip settings.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
#[utoipa::path(put, path = "/strip", tag = "settings", security(("bearer" = [])),
    request_body = StripSettings,
    responses((status = 200, body = StripSettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_strip(
    State(c): State<Shared>,
    Body(p): Body<serde_json::Value>,
) -> Result<Json<StripSettings>, ApiError> {
    blocking(move || c.state.patch_strip(p)).await
}

/// Update the power limiter settings.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
#[utoipa::path(put, path = "/power", tag = "settings", security(("bearer" = [])),
    request_body = PowerSettings,
    responses((status = 200, body = PowerSettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_power(
    State(c): State<Shared>,
    Body(p): Body<serde_json::Value>,
) -> Result<Json<PowerSettings>, ApiError> {
    blocking(move || c.state.patch_power(p)).await
}

/// Get the network access settings.
#[utoipa::path(get, path = "/settings/network", tag = "settings", security(("bearer" = [])),
    responses((status = 200, body = NetworkSettings), (status = 401, body = ErrorBody)))]
pub async fn get_network_settings(State(c): State<Shared>) -> Json<NetworkSettings> {
    Json(c.state.settings.get().network)
}

/// Update the network access settings (extra allowed `Host` names).
///
/// Partial update (JSON merge-patch, RFC 7396); arrays replace. 422 on invalid names.
/// `PATCH` is an alias.
#[utoipa::path(put, path = "/settings/network", tag = "settings", security(("bearer" = [])),
    request_body = NetworkSettings,
    responses((status = 200, body = NetworkSettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_network_settings(
    State(c): State<Shared>,
    Body(p): Body<serde_json::Value>,
) -> Result<Json<NetworkSettings>, ApiError> {
    blocking(move || c.state.patch_network(p)).await
}

/// Get the reporting thresholds.
#[utoipa::path(get, path = "/telemetry", tag = "settings", security(("bearer" = [])),
    responses((status = 200, body = TelemetrySettings), (status = 401, body = ErrorBody)))]
pub async fn get_telemetry(State(c): State<Shared>) -> Json<TelemetrySettings> {
    Json(c.state.settings.get().telemetry)
}

/// Update the reporting thresholds.
///
/// How much a Pi reading must move before a `stats` event is sent, the heartbeat, and the fan
/// RPM averaging window (also the minimum gap between RPM-only `fans` events). Partial update
/// (JSON merge-patch, RFC 7396): only the fields sent change; objects merge recursively; `null`
/// resets a field to its default. The merged result is validated as a whole (422 on failure,
/// nothing changes). The fan window applies live. `PATCH` is an alias.
#[utoipa::path(put, path = "/telemetry", tag = "settings", security(("bearer" = [])),
    request_body = TelemetrySettings,
    responses((status = 200, body = TelemetrySettings), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_telemetry(
    State(c): State<Shared>,
    Body(p): Body<serde_json::Value>,
) -> Result<Json<TelemetrySettings>, ApiError> {
    blocking(move || c.state.patch_telemetry(p)).await
}

#[utoipa::path(get, path = "/fans/{n}", tag = "settings", security(("bearer" = [])),
    params(("n" = u32, Path, description = "Fan number, 1 or 2")),
    responses((status = 200, body = FanSettings), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "n is not 1 or 2")))]
pub async fn get_fan(
    State(c): State<Shared>,
    Path(n): Path<String>,
) -> Result<Json<FanSettings>, ApiError> {
    match n.parse::<usize>() {
        Ok(n @ 1..=2) => Ok(Json(c.state.settings.get().fans[n - 1].clone())),
        _ => Err(ApiError::Status(StatusCode::NOT_FOUND)),
    }
}

/// Update one fan's settings.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
#[utoipa::path(put, path = "/fans/{n}", tag = "settings", security(("bearer" = [])),
    params(("n" = u32, Path, description = "Fan number, 1 or 2; checked before the body")),
    request_body = FanSettings,
    responses((status = 200, body = FanSettings), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "n is not 1 or 2 (also when non-numeric)"),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_fan(
    State(c): State<Shared>,
    Path(n): Path<String>,
    req: Request,
) -> Result<Json<FanSettings>, ApiError> {
    // Check n before the body so a bad fan is a 404 whatever the body says.
    let n = match n.parse::<usize>() {
        Ok(n @ 1..=2) => n,
        _ => return Err(ApiError::Status(StatusCode::NOT_FOUND)),
    };
    let Body(f) = Body::<serde_json::Value>::from_request(req, &()).await?;
    blocking(move || c.state.patch_fan(n - 1, f)).await
}

/// Third-party notices (fonts, emoji) embedded in the binary so they travel with the device.
#[utoipa::path(get, path = "/system/licenses", tag = "system", security(("bearer" = [])),
    responses((status = 200, content_type = "text/plain", body = String,
        description = "THIRD_PARTY.md: licences and attributions of the bundled fonts and emoji"),
        (status = 401, body = ErrorBody)))]
pub async fn licenses() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        include_str!("../../assets/THIRD_PARTY.md"),
    )
}

#[utoipa::path(post, path = "/system/reboot", tag = "system", security(("bearer" = [])),
    responses((status = 202, description = "Rebooting in about 1 s"), (status = 401, body = ErrorBody), (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn reboot(State(c): State<Shared>) -> Result<StatusCode, ApiError> {
    super::setup::need_helper(&c)?;
    let f = c.cfg.reboot.clone();
    let st = c.state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ = tokio::task::spawn_blocking(move || {
            st.flush();
            f()
        })
        .await;
    });
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(post, path = "/system/shutdown", tag = "system", security(("bearer" = [])),
    responses((status = 202, description = "Powering off in about 1 s"), (status = 401, body = ErrorBody), (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn shutdown(State(c): State<Shared>) -> Result<StatusCode, ApiError> {
    super::setup::need_helper(&c)?;
    let f = c.cfg.shutdown.clone();
    let st = c.state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let _ = tokio::task::spawn_blocking(move || {
            st.flush();
            f()
        })
        .await;
    });
    Ok(StatusCode::ACCEPTED)
}
