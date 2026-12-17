//! RAM ring of 48 half-hour means of `house_w` for the Energy sparkline (never persisted).
//! `buckets` is oldest first; the last element is the in-progress half hour. Gaps carry the last
//! value forward.

/// Number of half-hour buckets (24 h).
pub const BUCKETS: usize = 48;
const SLOT_S: f64 = 1800.0;

#[derive(Clone, Debug, Default)]
pub struct EnergyHist {
    /// Oldest first; at most `BUCKETS`.
    pub buckets: Vec<f64>,
    /// Half-hour index (`utc / 1800`) of the last bucket once a sample was pushed.
    cur: Option<i64>,
    sum: f64,
    n: u32,
}

impl EnergyHist {
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed from `energy.history_48` (oldest first) while nothing was recorded or seeded yet.
    pub fn seed(&mut self, history_48: &[f64]) {
        if self.buckets.is_empty() && self.cur.is_none() {
            self.buckets = history_48
                .iter()
                .rev()
                .take(BUCKETS)
                .rev()
                .copied()
                .filter(|v| v.is_finite())
                .collect();
        }
    }

    /// Record a `house_w` sample at Unix time `utc_s`.
    pub fn push(&mut self, utc_s: f64, house_w: f64) {
        if !utc_s.is_finite() || !house_w.is_finite() {
            return;
        }
        let idx = (utc_s / SLOT_S).floor() as i64;
        match self.cur {
            Some(c) if idx < c => return,
            Some(c) if idx == c => {
                self.sum += house_w;
                self.n += 1;
                if let Some(l) = self.buckets.last_mut() {
                    *l = self.sum / self.n as f64;
                }
                return;
            }
            Some(c) => {
                let carry = self.buckets.last().copied().unwrap_or(house_w);
                for _ in 0..(idx - c - 1).min(BUCKETS as i64) {
                    self.buckets.push(carry);
                }
                self.buckets.push(house_w);
            }
            None => {
                // First sample: it replaces a seeded in-progress bucket.
                if self.buckets.is_empty() {
                    self.buckets.push(house_w);
                } else {
                    *self.buckets.last_mut().unwrap() = house_w;
                }
            }
        }
        self.cur = Some(idx);
        self.sum = house_w;
        self.n = 1;
        if self.buckets.len() > BUCKETS {
            let d = self.buckets.len() - BUCKETS;
            self.buckets.drain(..d);
        }
    }

    /// 48 values, oldest first, the last replaced by `current_w`; empty slots use `current_w`.
    pub fn series(&self, current_w: f64) -> Vec<f64> {
        let mut v = vec![current_w; BUCKETS];
        let n = self.buckets.len().min(BUCKETS);
        v[BUCKETS - n..].copy_from_slice(&self.buckets[self.buckets.len() - n..]);
        v[BUCKETS - 1] = current_w;
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_uses_current() {
        let s = EnergyHist::new().series(5.0);
        assert_eq!(s, vec![5.0; 48]);
    }

    #[test]
    fn seed_once_and_trim() {
        let mut h = EnergyHist::new();
        let src: Vec<f64> = (0..60).map(f64::from).collect();
        h.seed(&src);
        assert_eq!(h.buckets.len(), 48);
        assert_eq!(h.buckets[0], 12.0);
        h.seed(&[1.0]);
        assert_eq!(h.buckets.len(), 48);
        let s = h.series(99.0);
        assert_eq!((s[0], s[46], s[47]), (12.0, 58.0, 99.0));
    }

    #[test]
    fn short_seed_right_aligned() {
        let mut h = EnergyHist::new();
        h.seed(&[1.0, 2.0, 3.0]);
        let s = h.series(9.0);
        assert_eq!(
            (s[0], s[44], s[45], s[46], s[47]),
            (9.0, 9.0, 1.0, 2.0, 9.0)
        );
    }

    #[test]
    fn mean_within_slot_and_rollover() {
        let mut h = EnergyHist::new();
        h.push(1800.0, 100.0);
        h.push(2000.0, 300.0);
        assert_eq!(h.buckets, vec![200.0]);
        h.push(3700.0, 50.0);
        assert_eq!(h.buckets, vec![200.0, 50.0]);
        assert_eq!(h.series(7.0)[46], 200.0);
    }

    #[test]
    fn gap_carries_last_value() {
        let mut h = EnergyHist::new();
        h.push(0.0, 100.0);
        h.push(4.0 * 1800.0, 40.0);
        assert_eq!(h.buckets, vec![100.0, 100.0, 100.0, 100.0, 40.0]);
    }

    #[test]
    fn caps_at_48_and_ignores_clock_back() {
        let mut h = EnergyHist::new();
        for k in 0..60 {
            h.push(k as f64 * 1800.0, k as f64);
        }
        assert_eq!(h.buckets.len(), 48);
        assert_eq!(*h.buckets.last().unwrap(), 59.0);
        h.push(0.0, 1e6);
        assert_eq!(*h.buckets.last().unwrap(), 59.0);
        h.push(200.0 * 1800.0, 1.0);
        assert_eq!(h.buckets.len(), 48);
    }

    #[test]
    fn first_push_replaces_seeded_tail() {
        let mut h = EnergyHist::new();
        h.seed(&[1.0, 2.0]);
        h.push(900.0, 10.0);
        assert_eq!(h.buckets, vec![1.0, 10.0]);
        h.seed(&[5.0]);
        assert_eq!(h.buckets, vec![1.0, 10.0]);
    }
}
