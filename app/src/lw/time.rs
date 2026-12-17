//! Time-sync status (adjtimex + timesyncd).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeSource {
    Ntp,
    #[default]
    None,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeState {
    Ok,
    #[default]
    Unsynced,
    Unconfigured,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct TimeStatus {
    pub synced: bool,
    pub source: TimeSource,
    pub state: TimeState,
    pub server: Option<String>,
    pub offset_ms: Option<f64>,
    pub last_update_s: Option<u64>,
}
