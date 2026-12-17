//! alpine world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Alpine;

impl Alpine {
    pub fn new() -> Self {
        Alpine
    }
}

impl World for Alpine {
    fn id(&self) -> &'static str {
        "alpine"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
