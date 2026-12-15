use super::{ApiError, Body, ErrorBody, Shared};
use crate::backup::{Backup, BackupError};
use crate::models::FieldError;
use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

pub const MAX_RESTORE: usize = 96 << 20;

#[utoipa::path(get, path = "/system/backup", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = Backup,
            description = "Settings, library and persistent media. Never tokens, Wi-Fi or SSH keys."),
        (status = 401, body = ErrorBody),
        (status = 429, body = ErrorBody, description = "Another backup or restore is running")))]
pub async fn get_backup(State(c): State<Shared>) -> Result<Response, ApiError> {
    let b = tokio::task::spawn_blocking(move || {
        let _g = c.backup.try_lock().map_err(|_| busy())?;
        Ok::<_, ApiError>(crate::backup::export(&c.state))
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))??;
    Ok((
        [(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"pi-matrix-backup.json\"",
        )],
        Json(b),
    )
        .into_response())
}

#[utoipa::path(post, path = "/system/restore", tag = "system", security(("bearer" = [])),
    request_body = Backup,
    responses((status = 204, description = "Replaced settings, library and media"),
        (status = 401, body = ErrorBody), (status = 413, body = ErrorBody, description = "Over 96 MiB"),
        (status = 422, body = FieldError, description = "Nothing was changed"),
        (status = 429, body = ErrorBody, description = "Another backup or restore is running"),
        (status = 500, body = ErrorBody),
        (status = 507, body = ErrorBody, description = "Does not fit the quotas")))]
pub async fn restore(
    State(c): State<Shared>,
    Body(b): Body<Backup>,
) -> Result<StatusCode, ApiError> {
    tokio::task::spawn_blocking(move || {
        let _g = c.backup.try_lock().map_err(|_| busy())?;
        crate::backup::import(&c.state, b).map_err(|e| match e {
            BackupError::Invalid(f) => ApiError::Field(f),
            BackupError::Full => ApiError::Full,
            BackupError::TooLarge => ApiError::TooLarge,
            BackupError::Io(m) => ApiError::Server(m),
        })
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))??;
    Ok(StatusCode::NO_CONTENT)
}

fn busy() -> ApiError {
    ApiError::Status(StatusCode::TOO_MANY_REQUESTS)
}
