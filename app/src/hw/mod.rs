//! Hardware access. The `FanIo` seam lets the fans daemon run against a fake.

#[cfg(feature = "hw")]
pub mod fan_io;
#[cfg(feature = "hw")]
pub mod panel;
#[cfg(feature = "hw")]
pub mod strip;

use crate::render::{Frame, STRIP_LEDS};
use std::sync::{Arc, Mutex, PoisonError};

/// The HUB75 panel pair (128x64 total).
pub trait Panel: Send {
    /// Show `f` at `brightness` (1..=100).
    fn show(&mut self, f: &Frame, brightness: u8);
    fn off(&mut self);
}

/// The WS281x strip.
pub trait Strip: Send {
    /// Show `px` at `brightness` (1..=255).
    fn show(&mut self, px: &[[u8; 3]; STRIP_LEDS], brightness: u8);
    fn off(&mut self);
}

/// Flags for the hzeller matrix library (linear output is set separately).
pub fn default_panel_flags() -> Vec<String> {
    [
        "--led-gpio-mapping=regular",
        "--led-rows=64",
        "--led-cols=64",
        "--led-chain=2",
        "--led-slowdown-gpio=5",
        "--led-panel-type=FM6126A",
        "--led-pwm-lsb-nanoseconds=130",
        "--led-no-drop-privs",
    ]
    .map(String::from)
    .to_vec()
}

/// Drive the shifter OE (GPIO 26) and HUB75 OE (GPIO 18) high, hold ~100 ms, then
/// return. The panels stay dark only if the kernel keeps the outputs after release.
#[cfg(feature = "hw")]
pub fn panels_off() -> Result<(), String> {
    panel::panels_off()
}

#[cfg(not(feature = "hw"))]
pub fn panels_off() -> Result<(), String> {
    Err("built without the hw feature".into())
}

/// What a fake saw last.
#[derive(Clone, PartialEq, Debug)]
pub enum PanelCall {
    Show(Frame, u8),
    Off,
}

#[derive(Clone, PartialEq, Debug)]
pub enum StripCall {
    Show([[u8; 3]; STRIP_LEDS], u8),
    Off,
}

/// Test doubles: clones share the last call.
#[derive(Clone, Default)]
pub struct FakePanel(Arc<Mutex<Option<PanelCall>>>);

#[derive(Clone, Default)]
pub struct FakeStrip(Arc<Mutex<Option<StripCall>>>);

impl FakePanel {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn last(&self) -> Option<PanelCall> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl FakeStrip {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn last(&self) -> Option<StripCall> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Panel for FakePanel {
    fn show(&mut self, f: &Frame, brightness: u8) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(PanelCall::Show(f.clone(), brightness));
    }
    fn off(&mut self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(PanelCall::Off);
    }
}

impl Strip for FakeStrip {
    fn show(&mut self, px: &[[u8; 3]; STRIP_LEDS], brightness: u8) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) =
            Some(StripCall::Show(*px, brightness));
    }
    fn off(&mut self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(StripCall::Off);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_flags_match_constraints() {
        let f = super::default_panel_flags();
        assert_eq!(f.len(), 8);
        assert!(f.contains(&"--led-panel-type=FM6126A".to_string()));
        assert!(f.contains(&"--led-chain=2".to_string()));
        assert!(f.contains(&"--led-no-drop-privs".to_string()));
    }

    #[cfg(not(feature = "hw"))]
    #[test]
    fn panels_off_errors_without_hw() {
        assert!(super::panels_off().is_err());
    }
}

/// Fan PWM output and tach input for two fans.
pub trait FanIo: Send {
    /// Duty in tenths, 1..=10 (10 = idle line, 100 %).
    fn set_tenths(&mut self, fan: usize, tenths: u8);
    /// Accepted tach pulses since start (two per revolution).
    fn pulses(&self, fan: usize) -> u64;
    /// Control loop liveness; implementations fall back to 100 % when it stops.
    fn beat(&mut self) {}
}

#[derive(Default)]
struct FakeState {
    tenths: [u8; 2],
    pulses: [u64; 2],
}

/// Test double: records the last tenths, returns scripted pulse counts.
/// Clones share state, so a test keeps a handle after boxing one into the daemon.
#[derive(Clone, Default)]
pub struct FakeFanIo(Arc<Mutex<FakeState>>);

impl FakeFanIo {
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Last tenths set for `fan` (0 = never set).
    pub fn last_tenths(&self, fan: usize) -> u8 {
        self.state().tenths[fan]
    }

    /// Script the total pulse count returned for `fan`.
    pub fn set_pulses(&self, fan: usize, total: u64) {
        self.state().pulses[fan] = total;
    }

    pub fn add_pulses(&self, fan: usize, n: u64) {
        self.state().pulses[fan] += n;
    }
}

impl FanIo for FakeFanIo {
    fn set_tenths(&mut self, fan: usize, tenths: u8) {
        self.state().tenths[fan] = tenths;
    }

    fn pulses(&self, fan: usize) -> u64 {
        self.state().pulses[fan]
    }
}
