//! Living Window: offline core (framebuffer, worlds, scenes) ported from `app/lw-ref/matrix-sim.js`.

pub mod chrony;
pub mod data;
pub mod director;
pub mod energy_hist;
pub mod ephem;
pub mod fetch;
pub mod gfx;
pub mod image;
pub mod mosaic;
#[cfg(test)]
mod parity;
pub mod ptp;
pub mod rotation;
pub mod scenes;
pub mod sched;
#[cfg(feature = "sim")]
pub mod sim_look;
pub mod sky;
pub mod testcards;
pub mod time;
pub use pi_matrix_worlds::{events, m, rng, world};

use crate::models::LwSettings;
use crate::pages::LocalTime;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use utoipa::ToSchema;

pub use data::LwData;
pub use director::Director;
pub use time::TimeStatus;

/// Built-in playlists the Director understands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LwPlaylist {
    Auto,
    Home,
    Night,
    Laundry,
    Ride,
}

/// What the Director is asked to show.
#[derive(Clone, PartialEq, Debug)]
pub enum LwMode {
    Playlist(LwPlaylist),
    TestCard { id: String, until: Instant },
}

/// One-shot control request; applied once per sequence number.
#[derive(Clone, PartialEq, Debug)]
pub enum LwControl {
    NextScene,
    PrevScene,
    /// Step the rotation to a new world / back to the previous one.
    NextWorld,
    PrevWorld,
    Show {
        scene: String,
        hold_s: u32,
        /// Switch the world too (Weather and Almanac only); `None` keeps the current one.
        world: Option<String>,
        /// Weather and time of day drawn for this hold only (Weather).
        sky: Option<world::Sky>,
        tod: Option<world::Tod>,
    },
    /// Fire a random event, or this one (event id of the current world).
    TriggerEvent {
        id: String,
    },
    TestCard {
        id: String,
        hold_s: u32,
    },
    Release,
}

/// Everything the Director reads besides the clock.
#[derive(Clone, Debug)]
pub struct LwInputs {
    pub settings: LwSettings,
    pub data: Arc<LwData>,
    /// Bumped whenever `data` or `settings` change.
    pub rev: u64,
    pub time: TimeStatus,
    pub control: Option<(u64, LwControl)>,
    /// The user paused the display: scene dwell and events hold.
    pub paused: bool,
    /// Unix seconds a timed pause ends (reported as `events_paused_until`).
    pub paused_until: Option<i64>,
    /// When the running `show` hold ends.
    pub show_until: Option<Instant>,
}

/// Wall clock for one frame.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub utc_s: f64,
    pub local: LocalTime,
}

/// Director output for one frame.
#[derive(Clone, Debug)]
pub struct LwOut {
    /// Ambient strip colours; `None` leaves the strip to its own effect.
    pub strip: Option<[[u8; 3]; crate::render::STRIP_LEDS]>,
    /// Multiplies panel brightness before the power limiter.
    pub brightness_scale: f32,
    /// Set when `strip` is a plain copy of the display: the scene's sampling rows (inclusive).
    /// The engine then re-samples the frame per the strip settings and smooths it.
    pub strip_rows: Option<(usize, usize)>,
    /// With `strip_rows`: snap each sampled colour to the nearest of these (Gallery photo palette).
    pub strip_palette: Option<Arc<[[u8; 3]]>>,
    /// Weather behind the drawn world, for strip effect `motion`; `None` for other scenes.
    pub motion: Option<MotionHint>,
}

/// What strip effect `motion` cannot read off the picture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MotionHint {
    /// `None` where there is no weather (space, underwater).
    pub sky: Option<world::Sky>,
    /// Wind speed, mph (0-40).
    pub wind: f32,
    pub tod: world::Tod,
    /// No dissolve or banner slide is running, so a jump in brightness is the world's own.
    pub settled: bool,
}

/// Published at 1 Hz; shown in `/state`.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct LwStatus {
    pub scene: String,
    pub world: Option<String>,
    /// Running event of the world, if any.
    pub event: Option<String>,
    pub playlist: String,
    pub render_us_p50: u32,
    pub render_us_p99: u32,
    pub brightness_scale: f32,
    /// Washer as the scheduler sees it: `idle|detecting|running|done`.
    #[serde(default)]
    pub washer: Option<String>,
    /// Active P0 interrupts (`alarm|leak|battery`).
    #[serde(default)]
    pub p0: Vec<String>,
    /// Active P1 interrupts (`garage|window|event|laundry`).
    #[serde(default)]
    pub p1: Vec<String>,
    /// Estimated FTP of the current or last ride, watts: the best 20 minute average times 0.95.
    /// Null until a ride has lasted 20 minutes.
    #[serde(default)]
    pub est_ftp_w: Option<u32>,
    /// Position of the showing slot in the current loop and the loop length.
    #[serde(default)]
    pub loop_index: Option<u8>,
    #[serde(default)]
    pub loop_len: Option<u8>,
    /// The rotation has an earlier world to go back to.
    #[serde(default)]
    pub world_back: bool,
    /// The rotation has no other world to step to.
    #[serde(skip)]
    pub world_stuck: bool,
    /// Deprecated: use `paused_until` in `DisplayStatus`. End of a timed display pause, unix
    /// seconds; null when not paused (or paused without an end).
    #[serde(default)]
    pub events_paused_until: Option<i64>,
}
