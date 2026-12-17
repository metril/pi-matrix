//! weave world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Weave;

impl Weave {
    pub fn new() -> Self {
        Weave
    }
}

impl World for Weave {
    fn id(&self) -> &'static str {
        "weave"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
