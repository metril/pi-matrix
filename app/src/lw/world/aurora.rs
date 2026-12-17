//! aurora world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Aurora;

impl Aurora {
    pub fn new() -> Self {
        Aurora
    }
}

impl World for Aurora {
    fn id(&self) -> &'static str {
        "aurora"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
