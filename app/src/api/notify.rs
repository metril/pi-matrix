use super::{ApiError, Body, ErrorBody, Shared};
use crate::display::{Notification, NotificationInfo, NotifyError};
use crate::models::FieldError;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Queued {
    pub id: u64,
}

#[utoipa::path(get, path = "/notifications", tag = "notifications", security(("bearer" = [])),
    responses((status = 200, body = Vec<NotificationInfo>, description = "Showing one first, then queued"),
        (status = 401, body = ErrorBody)))]
pub async fn list(State(c): State<Shared>) -> Json<Vec<NotificationInfo>> {
    Json(c.state.notifications())
}

#[utoipa::path(post, path = "/notifications", tag = "notifications", security(("bearer" = [])),
    request_body = Notification,
    responses((status = 202, body = Queued), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError, description = "Invalid, or `icon`/`image` is unknown media"),
        (status = 429, body = ErrorBody, description = "Queue full (16)")))]
pub async fn post(
    State(c): State<Shared>,
    Body(n): Body<Notification>,
) -> Result<(StatusCode, Json<Queued>), ApiError> {
    match c.state.notify(n) {
        Ok(id) => Ok((StatusCode::ACCEPTED, Json(Queued { id }))),
        Err(NotifyError::Invalid(f)) => Err(ApiError::Field(f)),
        Err(NotifyError::Full(_)) => Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS)),
    }
}

#[utoipa::path(delete, path = "/notifications/{id}", tag = "notifications",
    security(("bearer" = [])), params(("id" = u64, Path)),
    responses((status = 204), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn dismiss(
    State(c): State<Shared>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    match id.parse::<u64>() {
        Ok(id) if c.state.dismiss(id) => Ok(StatusCode::NO_CONTENT),
        _ => Err(ApiError::Status(StatusCode::NOT_FOUND)),
    }
}

#[utoipa::path(delete, path = "/notifications", tag = "notifications",
    security(("bearer" = [])),
    responses((status = 204), (status = 401, body = ErrorBody)))]
pub async fn clear(State(c): State<Shared>) -> StatusCode {
    c.state.clear_notifications();
    StatusCode::NO_CONTENT
}
