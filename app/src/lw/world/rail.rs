//! rail world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Rail;

impl Rail {
    pub fn new() -> Self {
        Rail
    }
}

impl World for Rail {
    fn id(&self) -> &'static str {
        "rail"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
