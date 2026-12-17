//! orbit world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Orbit;

impl Orbit {
    pub fn new() -> Self {
        Orbit
    }
}

impl World for Orbit {
    fn id(&self) -> &'static str {
        "orbit"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
