//! terrace world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Terrace;

impl Terrace {
    pub fn new() -> Self {
        Terrace
    }
}

impl World for Terrace {
    fn id(&self) -> &'static str {
        "terrace"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
