//! Event scheduler (minimal). Only the draw REF's `evTick` makes on a fresh state is ported.

use super::rng::Rand;

/// Subset of REF `evCtx` that the skyline event list reads.
#[derive(Clone, Copy, Default)]
pub struct EvQ {
    pub day: bool,
    pub dusk: bool,
    pub night: bool,
    pub storm: bool,
    pub clear: bool,
}

pub struct EvState {
    /// Absolute time of the next event (REF `S.next`).
    pub next: f64,
}

/// (mean, night-capable, ok) for EVD.skyline: plane, wins, pigeons, heli.
fn skyline_sum(q: &EvQ, np: bool) -> f64 {
    let list: [(f64, bool, bool); 4] = [
        (480.0, true, !q.storm),
        (240.0, false, q.dusk || q.night),
        (720.0, true, q.day),
        (1800.0, false, q.clear),
    ];
    let mut sum = 0.0;
    for (mean, night, ok) in list {
        if (!np || night) && ok {
            let m = mean
                * if np {
                    3.0
                } else if q.night {
                    2.0
                } else if q.dusk {
                    0.8
                } else {
                    1.0
                };
            sum += 1.0 / m;
        }
    }
    sum
}

impl EvState {
    /// REF `S.next = t + evGap(...)`: one `rE()` draw (`-ln(rU())`) unless no event is eligible.
    pub fn new(t: f64, q: &EvQ, np: bool, ev: &mut dyn Rand) -> Self {
        let sum = skyline_sum(q, np);
        let gap = if sum <= 0.0 {
            60.0
        } else {
            let e = -crate::lw::m::ln(ev.u());
            f64::max(45.0, e / sum)
        };
        EvState { next: t + gap }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::rng::Seq;

    #[test]
    fn fresh_state_draws_once() {
        let mut s = Seq::new(3);
        let q = EvQ {
            day: true,
            clear: true,
            ..Default::default()
        };
        let e = EvState::new(0.0, &q, false, &mut s);
        assert_eq!(s.draws(), 1);
        assert!(e.next >= 45.0);
    }
}
