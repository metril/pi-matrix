//! `/system/update`: status, trigger and the auto setting.

use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{FieldError, UpdateSettings};
use crate::update::{InstallRequest, UpdateError, UpdateStatus, UpdateTarget};
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

#[utoipa::path(get, path = "/system/update", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = UpdateStatus), (status = 401, body = ErrorBody)))]
pub async fn get_update(State(c): State<Shared>) -> Json<UpdateStatus> {
    Json(c.cfg.updater.status())
}

/// Check for a new release now. A request arriving during a running check joins it; a failed check comes back
/// as the status with `error` set on each channel, not as an HTTP error.
#[utoipa::path(post, path = "/system/update/check", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = UpdateStatus), (status = 401, body = ErrorBody)))]
pub async fn post_update_check(State(c): State<Shared>) -> Result<Json<UpdateStatus>, ApiError> {
    let u = c.cfg.updater.clone();
    tokio::task::spawn_blocking(move || u.check())
        .await
        .map(Json)
        .map_err(|e| ApiError::Server(e.to_string()))
}

#[utoipa::path(post, path = "/system/update", tag = "system", security(("bearer" = [])),
    request_body(content = Option<InstallRequest>, description = "Which channel to install; defaults to the OS"),
    responses((status = 202, description = "Installing; the app restarts or the Pi reboots when done"),
        (status = 401, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "Already installing, previous update not yet confirmed, nothing newer, or the check before the install failed"),
        (status = 503, body = ErrorBody, description = "Not a real OS image")))]
pub async fn post_update(
    State(c): State<Shared>,
    req: Option<axum::Json<InstallRequest>>,
) -> Result<StatusCode, ApiError> {
    let u = c.cfg.updater.clone();
    // No body means the OS, as before the app channel existed.
    let target = req.map_or(UpdateTarget::Os, |r| r.0.target);
    let r = tokio::task::spawn_blocking(move || u.install(target))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?;
    let err = |s, m: &str| ApiError::StatusMsg(s, m.into());
    match r {
        Ok(()) => Ok(StatusCode::ACCEPTED),
        Err(UpdateError::Busy) => Err(err(StatusCode::CONFLICT, "already installing")),
        Err(UpdateError::Unconfirmed) => Err(err(
            StatusCode::CONFLICT,
            "previous update not yet confirmed",
        )),
        Err(UpdateError::OsFirst) => Err(err(
            StatusCode::CONFLICT,
            "OS update available; install it first",
        )),
        Err(UpdateError::ManualInstall) => Err(err(
            StatusCode::CONFLICT,
            "this unit needs a manual OS install once (see the update note)",
        )),
        Err(UpdateError::NothingNewer) => Err(err(StatusCode::CONFLICT, "nothing newer")),
        Err(UpdateError::CheckFailed) => {
            Err(err(StatusCode::CONFLICT, "couldn't check for updates"))
        }
        Err(UpdateError::Unsupported) => {
            Err(err(StatusCode::SERVICE_UNAVAILABLE, "updates unsupported"))
        }
    }
}

/// Update the automatic-update setting.
///
/// Partial update (JSON merge-patch, RFC 7396): only the fields sent change. Objects merge
/// recursively; arrays and scalars replace; `null` resets a field to its default. The merged
/// result is validated as a whole (422 on failure, nothing changes). `PATCH` is an alias.
#[utoipa::path(put, path = "/system/update", tag = "system", security(("bearer" = [])),
    request_body = UpdateSettings,
    responses((status = 200, body = UpdateStatus), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_update(
    State(c): State<Shared>,
    Body(s): Body<serde_json::Value>,
) -> Result<Json<UpdateStatus>, ApiError> {
    let u = c.cfg.updater.clone();
    tokio::task::spawn_blocking(move || u.patch_settings(s))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?
        .map(Json)
        .map_err(Into::into)
}
