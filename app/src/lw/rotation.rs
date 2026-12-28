//! World rotation: which world the Home loop shows. State lives in RAM only.

use super::rng::Rand;
use super::world::WORLD_IDS;
use crate::models::{LwRotation, LwRotationMode};
use std::collections::VecDeque;

/// Worlds remembered for stepping back.
const HISTORY: usize = 32;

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
    /// Worlds stepped back from, the next one to return to last.
    forward: Vec<String>,
    /// Worlds of the running Weather turn (`worlds_in_a_row`).
    turn: Vec<String>,
}

impl Rotation {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether `step(Prev)` has a world to go back to.
    pub fn can_back(&self) -> bool {
        !self.history.is_empty()
    }

    /// A world has been shown.
    pub fn picked(&self) -> bool {
        self.cur.is_some()
    }

    /// A settings change: there is nothing to go forward to any more.
    pub fn clear_forward(&mut self) {
        self.forward.clear();
    }

    /// A new draw: what was stepped back from is forgotten.
    fn set_cur(&mut self, next: String) {
        if self.cur.as_ref() == Some(&next) {
            return;
        }
        self.forward.clear();
        if let Some(old) = self.cur.replace(next) {
            self.remember(old);
        }
    }

    fn remember(&mut self, old: String) {
        self.history.push_back(old);
        if self.history.len() > HISTORY {
            self.history.pop_front();
        }
    }

    /// Manual world change from the world `showing`. Prev returns through the history, Next goes
    /// forward again to where Prev came from, and either takes another world of the list when it
    /// has nowhere to return to: the next in pool order when fixed, else a fresh draw. Daily and
    /// seasonal modes keep it for the rest of the day; fixed, and a list with no other world,
    /// return at the next loop (`pick`).
    pub fn step(
        &mut self,
        cfg: &LwRotation,
        dir: Dir,
        date: Date,
        lat: Option<f64>,
        showing: &str,
        rng: &mut dyn Rand,
    ) -> Option<String> {
        // A world previewed or not yet picked still counts as the one stepped from.
        self.cur.get_or_insert_with(|| showing.to_string());
        let cur = self.cur.clone().unwrap_or_default();
        let back = match dir {
            Dir::Prev => self.history.pop_back(),
            Dir::Next => self.forward.pop(),
        };
        let next = match back {
            Some(w) => {
                match dir {
                    Dir::Prev => self.forward.push(cur),
                    Dir::Next => self.remember(cur),
                }
                w
            }
            None => {
                let list = choices(cfg, date, lat, &cur);
                let others: Vec<&String> = list.iter().filter(|w| **w != cur).collect();
                // Only if a single world existed at all.
                if others.is_empty() {
                    return None;
                }
                let w = match cfg.mode {
                    LwRotationMode::Fixed => {
                        let n = list.len();
                        let i = list.iter().position(|w| *w == cur);
                        let i = match (i, dir) {
                            (Some(i), Dir::Next) => (i + 1) % n,
                            (Some(i), Dir::Prev) => (i + n - 1) % n,
                            (None, Dir::Next) => 0,
                            (None, Dir::Prev) => n - 1,
                        };
                        list[i].clone()
                    }
                    LwRotationMode::RandomLoop => others[pick_idx(rng, others.len())].clone(),
                    _ => self.bag.draw(&list, Some(&cur), rng),
                };
                // Going further back keeps the one left to return to.
                match dir {
                    Dir::Prev => self.forward.push(cur),
                    Dir::Next => self.remember(cur),
                }
                w
            }
        };
        self.cur = Some(next.clone());
        match cfg.mode {
            LwRotationMode::DailyShuffle => self.day = Some((date, None)),
            LwRotationMode::Season => self.day = Some((date, Some(season_of(date.1, lat)))),
            _ => {}
        }
        self.turn.push(next.clone());
        Some(next)
    }

    /// The next world of a Weather turn (`worlds_in_a_row`): one the turn has not shown, while
    /// the pool has one, and never the same twice in a row.
    pub fn advance(&mut self, cfg: &LwRotation, rng: &mut dyn Rand) -> Option<String> {
        let cur = self.cur.clone();
        let others: Vec<&String> = cfg
            .pool
            .iter()
            .filter(|w| Some(*w) != cur.as_ref())
            .collect();
        let fresh: Vec<&String> = others
            .iter()
            .copied()
            .filter(|w| !self.turn.contains(w))
            .collect();
        let from = if fresh.is_empty() { others } else { fresh };
        if from.is_empty() {
            return None;
        }
        let next = from[pick_idx(rng, from.len())].clone();
        self.turn.push(next.clone());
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
                    (season_list(cfg, s), Some(s))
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
        if loop_boundary {
            self.turn = vec![next.clone()];
        }
        self.set_cur(next.clone());
        next
    }
}

/// The worlds a step chooses from: the mode's list (the pool when fixed), or all worlds when that
/// has no world other than `cur`. The next `pick` returns to the list.
fn choices(cfg: &LwRotation, date: Date, lat: Option<f64>, cur: &str) -> Vec<String> {
    let list = match cfg.mode {
        LwRotationMode::Season => season_list(cfg, season_of(date.1, lat)),
        _ => &cfg.pool,
    };
    if list.iter().any(|w| w != cur) {
        list.clone()
    } else {
        WORLD_IDS.iter().map(|w| w.to_string()).collect()
    }
}

fn season_list(cfg: &LwRotation, s: Season) -> &Vec<String> {
    match s {
        Season::Winter => &cfg.seasons.winter,
        Season::Spring => &cfg.seasons.spring,
        Season::Summer => &cfg.seasons.summer,
        Season::Autumn => &cfg.seasons.autumn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::rng::Seq;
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
        let w1 = r
            .step(&c, Dir::Next, (2026, 5, 5), None, "skyline", &mut rng)
            .unwrap();
        assert_ne!(w0, w1);
        // The rest of the day stays on the stepped world.
        assert_eq!(r.pick(&c, date, None, true, &mut rng), w1);
        assert_eq!(
            r.step(&c, Dir::Prev, (2026, 5, 5), None, "skyline", &mut rng)
                .as_deref(),
            Some(w0.as_str())
        );
        assert_eq!(r.pick(&c, date, None, true, &mut rng), w0);
        assert!(!r.can_back());
    }

    #[test]
    fn step_random_loop_picks_another() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(5);
        let c = cfg(LwRotationMode::RandomLoop);
        let mut w = r.pick(&c, (2026, 1, 1), None, true, &mut rng);
        for _ in 0..20 {
            let n = r
                .step(&c, Dir::Next, (2026, 5, 5), None, "skyline", &mut rng)
                .unwrap();
            assert_ne!(n, w);
            w = n;
        }
    }

    #[test]
    fn step_in_season_mode_draws_from_the_dates_season() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(2);
        let mut c = cfg(LwRotationMode::Season);
        c.seasons.summer = vec!["tide".into(), "lakeside".into()];
        // No pick yet: the season comes from the date.
        let w = r
            .step(&c, Dir::Next, (2026, 7, 1), None, "skyline", &mut rng)
            .unwrap();
        assert!(c.seasons.summer.contains(&w), "{w}");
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

    const DAY: Date = (2026, 5, 5);

    #[test]
    fn fixed_steps_through_the_pool_and_the_boundary_returns_home() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(1);
        let mut c = cfg(LwRotationMode::Fixed);
        c.fixed_world = "tide".into();
        c.pool = vec!["reef".into(), "tide".into(), "farm".into()];
        r.pick(&c, DAY, None, true, &mut rng);
        let mut go = |r: &mut Rotation, d| r.step(&c, d, DAY, None, "skyline", &mut rng);
        assert_eq!(go(&mut r, Dir::Next).as_deref(), Some("farm"));
        assert_eq!(go(&mut r, Dir::Next).as_deref(), Some("reef"));
        assert_eq!(go(&mut r, Dir::Prev).as_deref(), Some("farm"));
        assert_eq!(go(&mut r, Dir::Next).as_deref(), Some("reef"));
        assert_eq!(r.pick(&c, DAY, None, true, &mut rng), "tide");
    }

    #[test]
    fn fixed_with_no_other_pool_world_steps_through_all_worlds() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(1);
        let mut c = cfg(LwRotationMode::Fixed);
        c.fixed_world = "tide".into();
        c.pool = vec!["tide".into()];
        r.pick(&c, DAY, None, true, &mut rng);
        let w = r
            .step(&c, Dir::Next, DAY, None, "skyline", &mut rng)
            .unwrap();
        assert_ne!(w, "tide");
        assert!(WORLD_IDS.contains(&w.as_str()));
        assert_eq!(
            r.step(&c, Dir::Prev, DAY, None, "skyline", &mut rng)
                .as_deref(),
            Some("tide")
        );
    }

    #[test]
    fn prev_without_history_picks_another_and_next_returns() {
        for mode in [LwRotationMode::RandomLoop, LwRotationMode::DailyShuffle] {
            let mut r = Rotation::new();
            let mut rng = Seq::new(4);
            let c = cfg(mode);
            let w = r.pick(&c, DAY, None, true, &mut rng);
            let p = r
                .step(&c, Dir::Prev, DAY, None, "skyline", &mut rng)
                .unwrap();
            assert_ne!(p, w, "{mode:?}");
            assert_eq!(
                r.step(&c, Dir::Next, DAY, None, "skyline", &mut rng),
                Some(w)
            );
        }
    }

    #[test]
    fn history_holds_32_and_next_walks_forward_again() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(5);
        let c = cfg(LwRotationMode::RandomLoop);
        let mut seen = vec![r.pick(&c, DAY, None, true, &mut rng)];
        for _ in 0..40 {
            seen.push(
                r.step(&c, Dir::Next, DAY, None, "skyline", &mut rng)
                    .unwrap(),
            );
        }
        let mut n = 0;
        while r.can_back() {
            n += 1;
            let w = r
                .step(&c, Dir::Prev, DAY, None, "skyline", &mut rng)
                .unwrap();
            assert_eq!(w, seen[seen.len() - 1 - n]);
        }
        assert_eq!(n, 32);
        for k in (0..32).rev() {
            let w = r
                .step(&c, Dir::Next, DAY, None, "skyline", &mut rng)
                .unwrap();
            assert_eq!(w, seen[seen.len() - 1 - k]);
        }
    }

    #[test]
    fn a_step_before_the_days_pick_holds_for_the_day() {
        let mut r = Rotation::new();
        let mut rng = Seq::new(6);
        let c = cfg(LwRotationMode::DailyShuffle);
        r.pick(&c, (2026, 5, 4), None, true, &mut rng);
        let w = r
            .step(&c, Dir::Next, DAY, None, "skyline", &mut rng)
            .unwrap();
        assert_eq!(r.pick(&c, DAY, None, true, &mut rng), w);
    }

    #[test]
    fn a_one_world_list_steps_through_all_worlds_and_the_pick_comes_back() {
        for mode in [LwRotationMode::RandomLoop, LwRotationMode::DailyShuffle] {
            let mut r = Rotation::new();
            let mut rng = Seq::new(8);
            let mut c = cfg(mode);
            c.pool = vec!["tide".into()];
            r.pick(&c, DAY, None, true, &mut rng);
            for dir in [Dir::Next, Dir::Next, Dir::Prev] {
                let was = r.cur.clone();
                let w = r.step(&c, dir, DAY, None, "tide", &mut rng);
                assert!(w.is_some() && w != was, "{mode:?}");
            }
            assert_eq!(r.pick(&c, DAY, None, true, &mut rng), "tide", "{mode:?}");
        }
    }
}
