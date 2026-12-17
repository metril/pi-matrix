//! snowvillage world (stub: not ported yet; parity skips it).

use super::{Fx, World, WorldOpts};
use crate::lw::gfx::canvas::Canvas;

#[derive(Default)]
pub struct Snowvillage;

impl Snowvillage {
    pub fn new() -> Self {
        Snowvillage
    }
}

impl World for Snowvillage {
    fn id(&self) -> &'static str {
        "snowvillage"
    }
    fn ported(&self) -> bool {
        false
    }
    fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
}
