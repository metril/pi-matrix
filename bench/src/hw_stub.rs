//! Stand-in when built without the `hw` feature (host tests, clippy).
use crate::logic::Scene;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub static LIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const NO: &str = "built without the hw feature";

pub struct Panels {
    pub fps: Arc<Mutex<Vec<f32>>>,
}
impl Panels {
    pub fn finished(&self) -> bool {
        true
    }
    pub fn join(self) {}
}
pub fn start_panels(
    _: Vec<String>,
    _: Vec<(Scene, Duration)>,
    _: Option<Duration>,
    _: Arc<AtomicBool>,
) -> Result<Panels, String> {
    Err(NO.into())
}
pub struct Strip;
impl Strip {
    pub fn new(_: u8) -> Result<Strip, String> {
        Err(NO.into())
    }
    pub fn set(&mut self, _: usize, _: u32) {}
    pub fn fill(&mut self, _: u32) {}
    pub fn show(&mut self) {}
}
