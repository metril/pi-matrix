//! farm world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Farm;

impl Farm {
    pub fn new() -> Self {
        Farm
    }
}

impl World for Farm {
    fn id(&self) -> &'static str {
        "farm"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
