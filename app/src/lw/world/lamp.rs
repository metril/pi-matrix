//! lamp world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Lamp;

impl Lamp {
    pub fn new() -> Self {
        Lamp
    }
}

impl World for Lamp {
    fn id(&self) -> &'static str {
        "lamp"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
