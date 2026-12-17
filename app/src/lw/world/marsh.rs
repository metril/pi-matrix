//! marsh world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Marsh;

impl Marsh {
    pub fn new() -> Self {
        Marsh
    }
}

impl World for Marsh {
    fn id(&self) -> &'static str {
        "marsh"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
