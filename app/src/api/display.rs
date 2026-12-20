use super::{ApiError, Body, ErrorBody, Shared};
use crate::display::StepDir;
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
    /// Default `auto`: a showing notification (next dismisses it), else the playlist page, else the Living Window scene.
    #[serde(default)]
    pub target: StepTarget,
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
