//! coast world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Coast;

impl Coast {
    pub fn new() -> Self {
        Coast
    }
}

impl World for Coast {
    fn id(&self) -> &'static str {
        "coast"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
