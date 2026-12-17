//! tide world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Tide;

impl Tide {
    pub fn new() -> Self {
        Tide
    }
}

impl World for Tide {
    fn id(&self) -> &'static str {
        "tide"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
