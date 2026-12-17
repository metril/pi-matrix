//! RAM ring of 48 half-hour means of `house_w` for the Energy sparkline.
//! TODO(B): implement bucketing (a bucket per wall half-hour, mean of samples; gaps carry the last
//! value), `seed` from `energy.history_48` (only while the ring is empty), and tests.

/// Number of half-hour buckets (24 h).
pub const BUCKETS: usize = 48;

#[derive(Clone, Debug, Default)]
pub struct EnergyHist {
    /// Oldest first; at most `BUCKETS`.
    pub buckets: Vec<f64>,
}

impl EnergyHist {
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed from `energy.history_48` (oldest first) when nothing was recorded yet.
    pub fn seed(&mut self, history_48: &[f64]) {
        // TODO(B)
        if self.buckets.is_empty() {
            self.buckets = history_48
                .iter()
                .rev()
                .take(BUCKETS)
                .rev()
                .copied()
                .collect();
        }
    }

    /// Record a `house_w` sample at Unix time `utc_s`.
    pub fn push(&mut self, utc_s: f64, house_w: f64) {
        // TODO(B)
        let _ = (utc_s, house_w);
    }

    /// 48 values, oldest first, the last replaced by `current_w`; empty slots use `current_w`.
    pub fn series(&self, current_w: f64) -> Vec<f64> {
        // TODO(B)
        let mut v = vec![current_w; BUCKETS];
        let n = self.buckets.len().min(BUCKETS);
        v[BUCKETS - n..].copy_from_slice(&self.buckets[self.buckets.len() - n..]);
        v[BUCKETS - 1] = current_w;
        v
    }
}
