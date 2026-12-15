//! Hardware access. The `FanIo` seam lets the fans daemon run against a fake.

#[cfg(feature = "hw")]
pub mod fan_io;

use std::sync::{Arc, Mutex, PoisonError};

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
