//! harbor world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Harbor;

impl Harbor {
    pub fn new() -> Self {
        Harbor
    }
}

impl World for Harbor {
    fn id(&self) -> &'static str {
        "harbor"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
