//! reef world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Reef;

impl Reef {
    pub fn new() -> Self {
        Reef
    }
}

impl World for Reef {
    fn id(&self) -> &'static str {
        "reef"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
