//! The sky (one of twelve weather scenes) from a Home Assistant condition.

use super::rng::Rand;
use super::world::Sky;

/// Wind (mph) that makes a dry sky windy, and the speed below which it stops.
const WINDY_ON: f64 = 20.0;
const WINDY_OFF: f64 = 16.0;
/// Visibility (km) up to which fog is drawn, and above which it lifts.
const FOG_ON: f64 = 1.0;
const FOG_OFF: f64 = 1.5;
/// Rain rate (mm/h) of a downpour, and the rate below which it is rain again.
const DOWNPOUR_ON: f64 = 7.6;
const DOWNPOUR_OFF: f64 = 6.0;

/// `prev` is the sky shown before; it holds windy, fog and downpour through their lower
/// thresholds. `None` for an unknown condition.
pub fn sky_of(
    condition: &str,
    wind_mph: Option<f64>,
    precip_mm_h: Option<f64>,
    visibility_km: Option<f64>,
    prev: Option<Sky>,
) -> Option<Sky> {
    let was = |k: Sky| prev == Some(k);
    let sky = match condition {
        "sunny" | "clear-night" => Sky::Clear,
        "partlycloudy" => Sky::Partly,
        "cloudy" => Sky::Cloudy,
        "windy" | "windy-variant" => Sky::Windy,
        "fog" => {
            let lim = if was(Sky::Fog) { FOG_OFF } else { FOG_ON };
            if visibility_km.is_none_or(|v| v <= lim) {
                Sky::Fog
            } else {
                Sky::Cloudy
            }
        }
        "rainy" => {
            let lim = if was(Sky::Downpour) {
                DOWNPOUR_OFF
            } else {
                DOWNPOUR_ON
            };
            if precip_mm_h.is_some_and(|p| p >= lim) {
                Sky::Downpour
            } else {
                Sky::Rain
            }
        }
        "pouring" => Sky::Downpour,
        "hail" => Sky::Hail,
        "snowy" => Sky::Snow,
        "snowy-rainy" => Sky::Sleet,
        "lightning" if precip_mm_h == Some(0.0) => Sky::Lightning,
        "lightning" | "lightning-rainy" | "exceptional" => Sky::Storm,
        _ => return None,
    };
    let windy = if was(Sky::Windy) { WINDY_OFF } else { WINDY_ON };
    let dry = matches!(sky, Sky::Clear | Sky::Partly | Sky::Cloudy);
    Some(if dry && wind_mph.is_some_and(|w| w >= windy) {
        Sky::Windy
    } else {
        sky
    })
}

/// Shortest and longest shower, and the calm storm time between showers: at least `GAP_MIN`
/// plus an exponential of mean `GAP_MEAN`, for one shower per 25 minutes of storm on average.
const HAIL_MIN_S: f64 = 45.0;
const HAIL_MAX_S: f64 = 75.0;
const GAP_MIN_S: f64 = 60.0;
const GAP_MEAN_S: f64 = 1380.0;

/// Now-and-then hail while the sky is a storm.
#[derive(Default)]
pub struct HailShower {
    /// Storm seconds until the next shower; `None` before the first draw.
    pub(super) wait: Option<f64>,
    /// Seconds left of the running shower.
    pub(super) left: f64,
}

impl HailShower {
    /// Advances by `dt` and says whether it hails. A display pause freezes it; a sky that is no
    /// longer a storm ends the shower. Draws from `rng` only during a storm.
    pub fn step(&mut self, dt: f64, storm: bool, paused: bool, rng: &mut dyn Rand) -> bool {
        if !storm {
            self.left = 0.0;
            return false;
        }
        if paused {
            return self.left > 0.0;
        }
        if self.left > 0.0 {
            self.left -= dt;
        } else {
            let wait = self.wait.get_or_insert_with(|| gap(rng));
            *wait -= dt;
            if *wait <= 0.0 {
                self.left = HAIL_MIN_S + rng.u() * (HAIL_MAX_S - HAIL_MIN_S);
                self.wait = None;
            }
        }
        self.left > 0.0
    }
}

fn gap(rng: &mut dyn Rand) -> f64 {
    GAP_MIN_S - rng.u().ln() * GAP_MEAN_S
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::rng::Seq;

    #[test]
    fn condition_table() {
        use Sky::*;
        for (c, sky) in [
            ("sunny", Clear),
            ("clear-night", Clear),
            ("partlycloudy", Partly),
            ("cloudy", Cloudy),
            ("windy", Windy),
            ("windy-variant", Windy),
            ("fog", Fog),
            ("rainy", Rain),
            ("pouring", Downpour),
            ("hail", Hail),
            ("snowy", Snow),
            ("snowy-rainy", Sleet),
            ("lightning", Storm),
            ("lightning-rainy", Storm),
            ("exceptional", Storm),
        ] {
            assert_eq!(sky_of(c, None, None, None, None), Some(sky), "{c}");
        }
        assert_eq!(sky_of("bogus", Some(30.0), None, None, None), None);
    }

    #[test]
    fn thresholds_and_hysteresis() {
        use Sky::*;
        // (condition, wind, precip, visibility, previous, expected)
        type Case = (
            &'static str,
            Option<f64>,
            Option<f64>,
            Option<f64>,
            Option<Sky>,
            Sky,
        );
        let w = |c, wind, prev, sky| -> Case { (c, Some(wind), None, None, prev, sky) };
        let p = |c, precip, prev, sky| -> Case { (c, None, Some(precip), None, prev, sky) };
        let v = |vis, prev, sky| -> Case { ("fog", None, None, Some(vis), prev, sky) };
        let cases = [
            w("sunny", 20.0, None, Windy),
            w("partlycloudy", 25.0, None, Windy),
            w("cloudy", 20.0, None, Windy),
            w("cloudy", 19.9, None, Cloudy),
            w("cloudy", 16.0, Some(Windy), Windy),
            w("cloudy", 15.9, Some(Windy), Cloudy),
            w("rainy", 30.0, None, Rain),
            w("snowy", 30.0, Some(Windy), Snow),
            v(1.0, None, Fog),
            v(1.1, None, Cloudy),
            v(1.5, Some(Fog), Fog),
            v(1.6, Some(Fog), Cloudy),
            p("rainy", 7.6, None, Downpour),
            p("rainy", 7.5, None, Rain),
            p("rainy", 6.0, Some(Downpour), Downpour),
            p("rainy", 5.9, Some(Downpour), Rain),
            p("lightning", 0.0, None, Lightning),
            p("lightning", 0.1, None, Storm),
            p("lightning-rainy", 0.0, None, Storm),
        ];
        for (i, (c, wind, precip, vis, prev, sky)) in cases.into_iter().enumerate() {
            assert_eq!(sky_of(c, wind, precip, vis, prev), Some(sky), "case {i}");
        }
    }

    /// Runs `secs` seconds of storm and returns (start, length) of each shower.
    fn showers(h: &mut HailShower, rng: &mut dyn Rand, secs: u32) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        let mut was = false;
        for t in 0..secs {
            let on = h.step(1.0, true, false, rng);
            match (on, was, out.last_mut()) {
                (true, false, _) => out.push((t, 1)),
                (true, true, Some(s)) => s.1 += 1,
                _ => {}
            }
            was = on;
        }
        out
    }

    #[test]
    fn hail_showers_are_short_and_about_every_25_minutes() {
        let v = showers(&mut HailShower::default(), &mut Seq::new(3), 3_000_000);
        let mean = 3_000_000.0 / v.len() as f64;
        assert!((1350.0..1650.0).contains(&mean), "{mean}");
        assert!(v[..v.len() - 1].iter().all(|s| (45..=76).contains(&s.1)));
    }

    #[test]
    fn hail_pauses_and_ends_with_the_storm() {
        let (mut h, mut rng) = (HailShower::default(), Seq::new(3));
        assert!(!h.step(1.0, false, false, &mut rng));
        assert_eq!(rng.draws(), 0, "no draws outside a storm");
        while !h.step(1.0, true, false, &mut rng) {}
        for _ in 0..1000 {
            assert!(h.step(1.0, true, true, &mut rng), "paused shower holds");
        }
        assert!(!h.step(1.0, false, false, &mut rng));
        assert!(!h.step(1.0, true, false, &mut rng));
    }
}
