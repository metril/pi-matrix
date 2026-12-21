use super::{ApiError, ErrorBody, InUse, Shared};
use crate::media::MediaInfo;
use crate::models::FieldError;
use crate::state::MediaDelete;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use utoipa::IntoParams;

#[utoipa::path(get, path = "/media", tag = "media", security(("bearer" = [])),
    responses((status = 200, body = Vec<MediaInfo>), (status = 401, body = ErrorBody)))]
pub async fn list_media(State(c): State<Shared>) -> Json<Vec<MediaInfo>> {
    Json(c.state.media.list())
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UploadQuery {
    /// Display name, at most 64 characters.
    #[serde(default)]
    name: String,
    /// Temporary media is kept in memory only (at most 8 items).
    #[serde(default)]
    temporary: bool,
}

#[utoipa::path(post, path = "/media", tag = "media", security(("bearer" = [])),
    params(UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream",
        description = "PNG, JPEG or GIF bytes, at most 4 MiB"),
    responses((status = 201, body = MediaInfo), (status = 401, body = ErrorBody),
        (status = 413, body = ErrorBody), (status = 422, body = FieldError),
        (status = 500, body = ErrorBody),
        (status = 507, body = ErrorBody, description = "Not enough free space")))]
pub async fn upload_media(
    State(c): State<Shared>,
    Query(q): Query<UploadQuery>,
    body: Result<Bytes, BytesRejection>,
) -> Result<(StatusCode, Json<MediaInfo>), ApiError> {
    let body = body.map_err(|e| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            ApiError::TooLarge
        } else {
            ApiError::Field(FieldError::new("body", &e.body_text()))
        }
    })?;
    let info = tokio::task::spawn_blocking(move || c.state.add_media(&body, &q.name, q.temporary))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))??;
    Ok((StatusCode::CREATED, Json(info)))
}

#[utoipa::path(get, path = "/media/{id}", tag = "media", security(("bearer" = [])),
    params(("id" = String, Path)),
    responses((status = 200, content_type = "application/octet-stream", body = Vec<u8>,
            description = "The stored file with its own content type; immutable"),
        (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_media(State(c): State<Shared>, Path(id): Path<String>) -> Response {
    // The file read is blocking disk I/O.
    let file = match tokio::task::spawn_blocking(move || c.state.media.file(&id)).await {
        Ok(f) => f,
        Err(e) => return ApiError::Server(e.to_string()).into_response(),
    };
    match file {
        Some((bytes, mime)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "max-age=31536000, immutable"),
            ],
            bytes,
        )
            .into_response(),
        None => ApiError::Status(StatusCode::NOT_FOUND).into_response(),
    }
}

#[utoipa::path(delete, path = "/media/{id}", tag = "media", security(("bearer" = [])),
    params(("id" = String, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = InUse, description = "Pages that show it")))]
pub async fn delete_media(
    State(c): State<Shared>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    tokio::task::spawn_blocking(move || c.state.delete_media(&id))
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?
        .map_err(|e| match e {
            MediaDelete::InUse(r) => ApiError::InUse(r),
            MediaDelete::Media(m) => m.into(),
        })?;
    Ok(StatusCode::NO_CONTENT)
}
