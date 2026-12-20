//! World rotation: which world the Home loop shows. State lives in RAM only.

use super::rng::Rand;
use crate::models::{LwRotation, LwRotationMode};
use std::collections::VecDeque;

/// Worlds remembered for stepping back.
const HISTORY: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Next,
    Prev,
}

/// Local calendar date (year, month, day).
pub type Date = (i32, u8, u8);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

/// Meteorological season; the southern hemisphere (lat < 0) is six months out of phase.
pub fn season_of(month: u8, lat: Option<f64>) -> Season {
    let m = if lat.is_some_and(|l| l < 0.0) {
        (month + 5) % 12 + 1
    } else {
        month
    };
    match m {
        12 | 1 | 2 => Season::Winter,
        3..=5 => Season::Spring,
        6..=8 => Season::Summer,
        _ => Season::Autumn,
    }
}

/// Shuffle bag over world ids.
#[derive(Default, Debug)]
struct Bag {
    items: Vec<String>,
    /// The list the bag was filled from; a changed list restarts the bag.
    src: Vec<String>,
}

impl Bag {
    /// Next id; a refill never starts with `last` (unless it is the only world).
    fn draw(&mut self, src: &[String], last: Option<&str>, rng: &mut dyn Rand) -> String {
        if self.src != src {
            self.src = src.to_vec();
            self.items.clear();
        }
        if self.items.is_empty() {
            self.items = src.to_vec();
        }
        let n = self.items.len();
        let mut i = pick_idx(rng, n);
        if n == src.len() && n > 1 && last == Some(self.items[i].as_str()) {
            i = (i + 1 + pick_idx(rng, n - 1)) % n;
        }
        self.items.swap_remove(i)
    }
}

fn pick_idx(rng: &mut dyn Rand, n: usize) -> usize {
    ((rng.frac() * n as f64) as usize).min(n.saturating_sub(1))
}

#[derive(Default, Debug)]
pub struct Rotation {
    bag: Bag,
    /// Day and season the current daily pick belongs to.
    day: Option<(Date, Option<Season>)>,
    cur: Option<String>,
    /// Worlds shown before `cur`, newest last.
    history: VecDeque<String>,
}

impl Rotation {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether `step(Prev)` has a world to go back to.
    pub fn can_back(&self) -> bool {
        !self.history.is_empty()
    }

    fn set_cur(&mut self, next: String) {
        if let Some(old) = self.cur.take() {
            if old != next {
                self.history.push_back(old);
                if self.history.len() > HISTORY {
                    self.history.pop_front();
                }
            }
        }
        self.cur = Some(next);
    }

    /// Manual world change. Next forces a fresh draw (the rest of the day stays on it); Prev
    /// returns to the previous world. `None` when fixed, empty or without history.
    pub fn step(
        &mut self,
        cfg: &LwRotation,
        dir: Dir,
        date: Date,
        lat: Option<f64>,
        rng: &mut dyn Rand,
    ) -> Option<String> {
        if cfg.mode == LwRotationMode::Fixed {
            return None;
        }
        if dir == Dir::Prev {
            let w = self.history.pop_back()?;
            self.cur = Some(w.clone());
            return Some(w);
        }
        let list = match (cfg.mode, season_of(date.1, lat)) {
            (LwRotationMode::Season, s) => match s {
                Season::Winter => &cfg.seasons.winter,
                Season::Spring => &cfg.seasons.spring,
                Season::Summer => &cfg.seasons.summer,
                Season::Autumn => &cfg.seasons.autumn,
            },
            _ => &cfg.pool,
        };
        let next = if cfg.mode == LwRotationMode::RandomLoop {
            let others: Vec<String> = list
                .iter()
                .filter(|w| Some(*w) != self.cur.as_ref())
                .cloned()
                .collect();
            if others.is_empty() {
                return None;
            }
            others[pick_idx(rng, others.len())].clone()
        } else {
            if list.is_empty() || (list.len() == 1 && self.cur.as_ref() == list.first()) {
                return None;
            }
            self.bag.draw(list, self.cur.as_deref(), rng)
        };
        self.set_cur(next.clone());
        Some(next)
    }

    /// World for the loop starting now. `loop_boundary` marks a new Home loop; daily and seasonal
    /// modes change only when the local date does.
    pub fn pick(
        &mut self,
        cfg: &LwRotation,
        date: Date,
        lat: Option<f64>,
        loop_boundary: bool,
        rng: &mut dyn Rand,
    ) -> String {
        let fixed = || cfg.fixed_world.clone();
        let next = match cfg.mode {
            LwRotationMode::Fixed => fixed(),
            LwRotationMode::DailyShuffle | LwRotationMode::Season => {
                let (list, key) = if cfg.mode == LwRotationMode::Season {
                    let s = season_of(date.1, lat);
                    let l = match s {
                        Season::Winter => &cfg.seasons.winter,
                        Season::Spring => &cfg.seasons.spring,
                        Season::Summer => &cfg.seasons.summer,
                        Season::Autumn => &cfg.seasons.autumn,
                    };
                    (l, Some(s))
                } else {
                    (&cfg.pool, None)
                };
                if list.is_empty() {
                    fixed()
                } else if self.day == Some((date, key))
                    && self.cur.as_ref().is_some_and(|c| list.contains(c))
                {
                    self.cur.clone().unwrap_or_else(fixed)
                } else {
                    self.day = Some((date, key));
                    self.bag.draw(list, self.cur.as_deref(), rng)
                }
            }
            LwRotationMode::RandomLoop => {
                let cur = self.cur.clone().filter(|c| cfg.pool.contains(c));
                match cur {
                    Some(c) if !loop_boundary => c,
                    _ if cfg.pool.is_empty() => fixed(),
                    cur => {
                        let others: Vec<String> = cfg
                            .pool
                            .iter()
                            .filter(|w| Some(*w) != cur.as_ref())
                            .cloned()
                            .collect();
                        if others.is_empty() {
                            cfg.pool[0].clone()
                        } else {
                            others[pick_idx(rng, others.len())].clone()
                        }
                    }
                }
            }
        };
        self.set_cur(next.clone());
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::rng::Seq;
    use crate::lw::world::WORLD_IDS;
    use crate::models::LwSeasons;

    fn cfg(mode: LwRotationMode) -> LwRotation {
        LwRotation {
            mode,
            ..LwRotation::default()
        }
    }

    #[test]
    fn step_next_changes_world_and_prev_returns() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(3);
        let c = cfg(LwRotationMode::DailyShuffle);
        let date = (2026, 5, 5);
        let w0 = r.pick(&c, date, None, false, &mut rng);
        assert!(!r.can_back());
        let w1 = r.step(&c, Dir::Next, (2026, 5, 5), None, &mut rng).unwrap();
        assert_ne!(w0, w1);
        // The rest of the day stays on the stepped world.
        assert_eq!(r.pick(&c, date, None, true, &mut rng), w1);
        assert_eq!(
            r.step(&c, Dir::Prev, (2026, 5, 5), None, &mut rng)
                .as_deref(),
            Some(w0.as_str())
        );
        assert_eq!(r.pick(&c, date, None, true, &mut rng), w0);
        assert_eq!(r.step(&c, Dir::Prev, (2026, 5, 5), None, &mut rng), None);
    }

    #[test]
    fn step_random_loop_picks_another_and_history_is_capped() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(5);
        let c = cfg(LwRotationMode::RandomLoop);
        let mut w = r.pick(&c, (2026, 1, 1), None, true, &mut rng);
        for _ in 0..20 {
            let n = r.step(&c, Dir::Next, (2026, 5, 5), None, &mut rng).unwrap();
            assert_ne!(n, w);
            w = n;
        }
        let mut back = 0;
        while r
            .step(&c, Dir::Prev, (2026, 5, 5), None, &mut rng)
            .is_some()
        {
            back += 1;
        }
        assert_eq!(back, HISTORY);
    }

    #[test]
    fn step_in_season_mode_draws_from_the_dates_season() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(2);
        let mut c = cfg(LwRotationMode::Season);
        c.seasons.summer = vec!["tide".into(), "lakeside".into()];
        // No pick yet: the season comes from the date.
        let w = r.step(&c, Dir::Next, (2026, 7, 1), None, &mut rng).unwrap();
        assert!(c.seasons.summer.contains(&w), "{w}");
    }

    #[test]
    fn step_fixed_is_none() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(1);
        let mut c = cfg(LwRotationMode::Fixed);
        c.fixed_world = "tide".into();
        r.pick(&c, (2026, 1, 1), None, true, &mut rng);
        assert_eq!(r.step(&c, Dir::Next, (2026, 5, 5), None, &mut rng), None);
        assert_eq!(r.step(&c, Dir::Prev, (2026, 5, 5), None, &mut rng), None);
    }

    #[test]
    fn season_boundaries_and_hemisphere() {
        assert_eq!(season_of(12, None), Season::Winter);
        assert_eq!(season_of(2, Some(40.0)), Season::Winter);
        assert_eq!(season_of(3, None), Season::Spring);
        assert_eq!(season_of(8, None), Season::Summer);
        assert_eq!(season_of(11, None), Season::Autumn);
        assert_eq!(season_of(12, Some(-33.0)), Season::Summer);
        assert_eq!(season_of(7, Some(-33.0)), Season::Winter);
        assert_eq!(season_of(3, Some(-33.0)), Season::Autumn);
    }

    #[test]
    fn fixed_ignores_everything() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(1);
        let mut c = cfg(LwRotationMode::Fixed);
        c.fixed_world = "tide".into();
        assert_eq!(r.pick(&c, (2026, 1, 1), None, true, &mut rng), "tide");
    }

    #[test]
    fn daily_shuffle_is_stable_within_a_day_and_never_repeats_before_the_bag_empties() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(7);
        let c = cfg(LwRotationMode::DailyShuffle);
        let mut seen = Vec::new();
        let mut last = String::new();
        for d in 0..100u32 {
            let date = (2026, 1 + (d / 28 % 12) as u8, 1 + (d % 28) as u8);
            let w = r.pick(&c, date, None, false, &mut rng);
            for _ in 0..3 {
                assert_eq!(r.pick(&c, date, None, true, &mut rng), w);
            }
            assert_ne!(w, last, "repeat on day {d}");
            if seen.len() == 20 {
                seen.clear();
            }
            assert!(!seen.contains(&w), "repeat inside a bag on day {d}");
            seen.push(w.clone());
            last = w;
        }
    }

    #[test]
    fn season_picks_from_the_season_and_flips_south() {
        let mut c = cfg(LwRotationMode::Season);
        c.seasons = LwSeasons {
            winter: vec!["snowvillage".into()],
            summer: vec!["coast".into()],
            spring: vec!["farm".into()],
            autumn: vec!["forest".into()],
        };
        let mut rng = Seq::new(3);
        let mut r = Rotation::new();
        assert_eq!(
            r.pick(&c, (2026, 12, 17), Some(40.0), true, &mut rng),
            "snowvillage"
        );
        assert_eq!(
            r.pick(&c, (2026, 12, 17), Some(-40.0), true, &mut rng),
            "coast"
        );
        assert_eq!(
            r.pick(&c, (2026, 12, 17), None, true, &mut rng),
            "snowvillage"
        );
        assert_eq!(r.pick(&c, (2026, 4, 1), None, true, &mut rng), "farm");
        assert_eq!(r.pick(&c, (2026, 10, 1), None, true, &mut rng), "forest");
    }

    #[test]
    fn random_loop_changes_only_at_boundaries_and_never_repeats() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(9);
        let c = cfg(LwRotationMode::RandomLoop);
        let mut prev = r.pick(&c, (2026, 1, 1), None, true, &mut rng);
        for _ in 0..200 {
            assert_eq!(r.pick(&c, (2026, 1, 1), None, false, &mut rng), prev);
            let w = r.pick(&c, (2026, 1, 1), None, true, &mut rng);
            assert_ne!(w, prev);
            assert!(WORLD_IDS.contains(&w.as_str()));
            prev = w;
        }
        let mut one = c.clone();
        one.pool = vec!["reef".into()];
        assert_eq!(r.pick(&one, (2026, 1, 1), None, true, &mut rng), "reef");
        assert_eq!(r.pick(&one, (2026, 1, 1), None, true, &mut rng), "reef");
    }

    #[test]
    fn day_rollover_draws_a_new_world() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(5);
        let c = cfg(LwRotationMode::DailyShuffle);
        let a = r.pick(&c, (2026, 12, 31), None, false, &mut rng);
        let b = r.pick(&c, (2027, 1, 1), None, false, &mut rng);
        assert_ne!(a, b);
    }
}
