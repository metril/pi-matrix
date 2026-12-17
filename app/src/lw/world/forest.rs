//! forest world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Forest;

impl Forest {
    pub fn new() -> Self {
        Forest
    }
}

impl World for Forest {
    fn id(&self) -> &'static str {
        "forest"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
