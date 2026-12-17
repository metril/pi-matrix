//! Living Window: offline core (framebuffer, worlds, scenes) ported from `app/lw-ref/matrix-sim.js`.

pub mod events;
pub mod gfx;
pub mod m;
#[cfg(test)]
mod parity;
pub mod rng;
pub mod scenes;
#[cfg(feature = "sim")]
pub mod sim_look;
pub mod world;
