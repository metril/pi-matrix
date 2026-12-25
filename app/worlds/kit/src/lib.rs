//! What every Living Window world is built from. Worlds know only a canvas, time, weather,
//! wind and random streams.

pub mod events;
pub mod gfx;
pub mod m;
pub mod rng;
// JS value semantics, written to be read next to the generated code
#[allow(clippy::all)]
pub mod rt;
pub mod world;
