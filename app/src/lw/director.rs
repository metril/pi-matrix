//! Director: chooses scenes, owns render state, applies night scale and control requests.

use super::{LwInputs, LwMode, LwOut, Wall};
use crate::render::Frame;
use std::time::Instant;

pub struct Director {}

impl Director {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        todo!("T-C: Director::new")
    }

    pub fn render(
        &mut self,
        _now: Instant,
        _wall: Wall,
        _inputs: &LwInputs,
        _mode: &LwMode,
        _out: &mut Frame,
    ) -> LwOut {
        todo!("T-C: Director::render")
    }
}
