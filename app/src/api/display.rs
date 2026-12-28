use super::{ApiError, Body, ErrorBody, Shared};
use crate::display::{DisplayStatus, StepDir};
use crate::models::FieldError;
use crate::state::{StepAck, StepTarget};
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, Debug)]
pub struct StepReq {
    pub direction: StepDir,
    /// Default `auto`: a showing notification (next dismisses it), else the playlist page, else
    /// the Living Window: the world while the Weather scene shows one (the scene if the rotation
    /// has no other world), otherwise the scene.
    #[serde(default)]
    pub target: StepTarget,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, Debug)]
pub struct PauseReq {
    pub on: bool,
    /// 1-1440; a pause ends by itself after this long. Omit for no limit. Ignored when `on` is false.
    #[serde(default)]
    pub minutes: Option<u32>,
    /// -1440..1440; moves the end of a running timed pause by this many minutes (result clamped to
    /// 1-1440 minutes left). No-op when not paused or the pause has no limit. Exclusive with `minutes`.
    #[serde(default)]
    pub delta_minutes: Option<i32>,
}

/// Pause (or resume) the whole display: playlists and the Living Window hold what is on screen.
/// Notifications still show; the held item returns afterwards, still paused. Previous/Next keep working.
#[utoipa::path(post, path = "/display/pause", tag = "display", security(("bearer" = [])),
    request_body = PauseReq,
    responses((status = 200, body = DisplayStatus), (status = 401, body = ErrorBody),
        (status = 422, body = FieldError)))]
pub async fn post_pause(
    State(c): State<Shared>,
    Body(r): Body<PauseReq>,
) -> Result<Json<DisplayStatus>, ApiError> {
    if let Some(d) = r.delta_minutes {
        if !r.on {
            return Err(ApiError::Field(FieldError::new(
                "delta_minutes",
                "needs on: true",
            )));
        }
        if r.minutes.is_some() {
            return Err(ApiError::Field(FieldError::new(
                "delta_minutes",
                "cannot be combined with minutes",
            )));
        }
        return c
            .state
            .display_adjust_pause(d)
            .map(Json)
            .map_err(ApiError::Field);
    }
    c.state
        .display_pause(r.on, r.minutes)
        .map(Json)
        .map_err(ApiError::Field)
}

#[utoipa::path(post, path = "/display/step", tag = "display", security(("bearer" = [])),
    request_body = StepReq,
    responses((status = 200, body = StepAck), (status = 401, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "Nothing to step"),
        (status = 422, body = FieldError)))]
pub async fn post_step(
    State(c): State<Shared>,
    Body(r): Body<StepReq>,
) -> Result<Json<StepAck>, ApiError> {
    c.state
        .display_step(r.direction, r.target)
        .map(Json)
        .map_err(|_| ApiError::StatusMsg(StatusCode::CONFLICT, "nothing to step".into()))
}
