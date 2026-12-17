//! coral world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Coral;

impl Coral {
    pub fn new() -> Self {
        Coral
    }
}

impl World for Coral {
    fn id(&self) -> &'static str {
        "coral"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
