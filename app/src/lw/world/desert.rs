//! desert world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Desert;

impl Desert {
    pub fn new() -> Self {
        Desert
    }
}

impl World for Desert {
    fn id(&self) -> &'static str {
        "desert"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
