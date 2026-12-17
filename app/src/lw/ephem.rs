//! Sun and moon ephemeris (NOAA solar calculator formulas, Meeus ch. 47 moon elongation).
//! All times are UTC seconds since the Unix epoch; angles in degrees unless noted.

use super::world::Tod;

const J2000: f64 = 2451545.0;
/// Sunrise/sunset zenith (refraction plus solar radius), degrees.
const RISE_ZENITH: f64 = 90.833;

/// Whether the sun stays up or down all day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polar {
    /// Rises and sets.
    None,
    /// Midnight sun.
    Day,
    /// Polar night.
    Night,
}

/// Sun events of one day. `rise_s`/`set_s` are `None` for polar day or night.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunDay {
    pub rise_s: Option<f64>,
    pub set_s: Option<f64>,
    pub noon_s: f64,
    /// Geometric elevation at solar noon.
    pub max_el: f64,
    pub polar: Polar,
    /// Daylight length in seconds (86400 for midnight sun, 0 for polar night).
    pub len_s: f64,
}

/// Moon phase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// 0 = new, 0.25 = first quarter, 0.5 = full, 0.75 = last quarter.
    pub phase: f64,
    /// Illuminated fraction 0..1.
    pub illum: f64,
}

fn rad(d: f64) -> f64 {
    d.to_radians()
}

fn jc(utc_s: f64) -> f64 {
    (utc_s / 86400.0 + 2440587.5 - J2000) / 36525.0
}

/// (declination radians, equation of time minutes) at `utc_s`.
fn solar(utc_s: f64) -> (f64, f64) {
    let t = jc(utc_s);
    let l0 = (280.46646 + t * (36000.76983 + t * 0.0003032)).rem_euclid(360.0);
    let m = 357.52911 + t * (35999.05029 - 0.0001537 * t);
    let e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
    let mr = rad(m);
    let c = mr.sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + (2.0 * mr).sin() * (0.019993 - 0.000101 * t)
        + (3.0 * mr).sin() * 0.000289;
    let omega = 125.04 - 1934.136 * t;
    let lambda = l0 + c - 0.00569 - 0.00478 * rad(omega).sin();
    let eps0 = 23.0 + (26.0 + (21.448 - t * (46.815 + t * (0.00059 - t * 0.001813))) / 60.0) / 60.0;
    let eps = eps0 + 0.00256 * rad(omega).cos();
    let decl = (rad(eps).sin() * rad(lambda).sin()).asin();
    let y = rad(eps / 2.0).tan().powi(2);
    let l0r = rad(l0);
    let eqt = 4.0
        * (y * (2.0 * l0r).sin() - 2.0 * e * mr.sin() + 4.0 * e * y * mr.sin() * (2.0 * l0r).cos()
            - 0.5 * y * y * (4.0 * l0r).sin()
            - 1.25 * e * e * (2.0 * mr).sin())
        .to_degrees();
    (decl, eqt)
}

/// Geometric sun elevation (no refraction), degrees.
pub fn sun_el(utc_s: f64, lat: f64, lon: f64) -> f64 {
    let (decl, eqt) = solar(utc_s);
    let tst = (utc_s.rem_euclid(86400.0) / 60.0 + eqt + 4.0 * lon).rem_euclid(1440.0);
    let ha = rad(tst / 4.0 - 180.0);
    let la = rad(lat);
    let cz = la.sin() * decl.sin() + la.cos() * decl.cos() * ha.cos();
    90.0 - cz.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Solar noon (UTC s) nearest to `near_s`, using the equation of time at `near_s`.
fn noon_near(near_s: f64, lon: f64) -> f64 {
    let (_, eqt) = solar(near_s);
    let n = (near_s / 86400.0).floor() * 86400.0 + (720.0 - 4.0 * lon - eqt) * 60.0;
    n + ((near_s - n) / 86400.0).round() * 86400.0
}

/// Hour angle (degrees) of sunrise/sunset at `utc_s`, or the polar state.
fn hour_angle(utc_s: f64, lat: f64) -> Result<f64, Polar> {
    let (decl, _) = solar(utc_s);
    let la = rad(lat);
    let c = (rad(RISE_ZENITH).cos() - la.sin() * decl.sin()) / (la.cos() * decl.cos());
    if c > 1.0 {
        Err(Polar::Night)
    } else if c < -1.0 {
        Err(Polar::Day)
    } else {
        Ok(c.acos().to_degrees())
    }
}

/// Sun events of the day around `ref_s` (use local noon of the wanted day). Two refinement passes.
pub fn sun_day(ref_s: f64, lat: f64, lon: f64) -> SunDay {
    let mut noon = noon_near(ref_s, lon);
    noon = noon_near(noon, lon);
    let max_el = sun_el(noon, lat, lon);
    match hour_angle(noon, lat) {
        Err(polar) => SunDay {
            rise_s: None,
            set_s: None,
            noon_s: noon,
            max_el,
            polar,
            len_s: if polar == Polar::Day { 86400.0 } else { 0.0 },
        },
        Ok(ha0) => {
            let ev = |sign: f64| {
                let mut t = noon + sign * ha0 * 240.0;
                for _ in 0..2 {
                    let n = noon_near(t, lon);
                    let ha = hour_angle(t, lat).unwrap_or(ha0);
                    t = n + sign * ha * 240.0;
                }
                t
            };
            let (rise, set) = (ev(-1.0), ev(1.0));
            SunDay {
                rise_s: Some(rise),
                set_s: Some(set),
                noon_s: noon,
                max_el,
                polar: Polar::None,
                len_s: set - rise,
            }
        }
    }
}

/// Day length today minus yesterday, seconds (`ref_s` as in `sun_day`).
pub fn day_length_delta_s(ref_s: f64, lat: f64, lon: f64) -> f64 {
    sun_day(ref_s, lat, lon).len_s - sun_day(ref_s - 86400.0, lat, lon).len_s
}

/// Sky class from sun elevation: day above 6 degrees, dusk from -6 to 6, night below -6.
pub fn tod_from_el(el: f64) -> Tod {
    if el > 6.0 {
        Tod::Day
    } else if el >= -6.0 {
        Tod::Dusk
    } else {
        Tod::Night
    }
}

/// Moon phase and illumination from the (corrected) elongation, Meeus ch. 47.
pub fn moon(utc_s: f64) -> Moon {
    let t = jc(utc_s);
    let d = 297.8501921 + 445267.1114034 * t - 0.0018819 * t * t;
    let m = rad(357.5291092 + 35999.0502909 * t);
    let mp = rad(134.9633964 + 477198.8675055 * t + 0.0087414 * t * t);
    let dr = rad(d);
    let e = d + 6.289 * mp.sin() - 2.100 * m.sin()
        + 1.274 * (2.0 * dr - mp).sin()
        + 0.658 * (2.0 * dr).sin()
        + 0.214 * (2.0 * mp).sin()
        + 0.110 * dr.sin();
    let e = e.rem_euclid(360.0);
    Moon {
        phase: e / 360.0,
        illum: (1.0 - rad(e).cos()) / 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Expected values: independent high-accuracy ephemeris (astronomy-engine, agrees with the NOAA
    // solar calculator to well under a minute) for public cities on the 2025 solstices and equinoxes.
    // Row: (city, lat, lon, local-noon reference, rise, set, transit, max elevation incl. refraction).
    type Row = (&'static str, f64, f64, i64, i64, i64, i64, f64);
    const CASES: &[Row] = &[
        // New York: Mar 20 sunrise 10:58:54Z (6:58 EDT), sunset 23:08:26Z.
        (
            "NYC equinox",
            40.7128,
            -74.0060,
            1742489761,
            1742468334,
            1742512106,
            1742490199,
            49.43,
        ),
        (
            "NYC june", 40.7128, -74.0060, 1750524961, 1750497906, 1750552245, 1750525076, 72.73,
        ),
        (
            "NYC sept", 40.7128, -74.0060, 1758560161, 1758537832, 1758581558, 1758559715, 49.32,
        ),
        (
            "NYC dec", 40.7128, -74.0060, 1766336161, 1766319401, 1766352717, 1766336059, 25.88,
        ),
        (
            "London mar",
            51.5074,
            -0.1278,
            1742472031,
            1742450571,
            1742494434,
            1742472472,
            38.56,
        ),
        (
            "London june",
            51.5074,
            -0.1278,
            1750507231,
            1750477390,
            1750537293,
            1750507342,
            61.94,
        ),
        (
            "London sept",
            51.5074,
            -0.1278,
            1758542431,
            1758520013,
            1758563905,
            1758541989,
            38.62,
        ),
        (
            "London dec",
            51.5074,
            -0.1278,
            1766318431,
            1766304231,
            1766332413,
            1766318322,
            15.11,
        ),
        (
            "Sydney mar",
            -33.8688,
            151.2093,
            1742435710,
            1742414288,
            1742457997,
            1742436159,
            56.26,
        ),
        (
            "Sydney june",
            -33.8688,
            151.2093,
            1750470910,
            1750453202,
            1750488830,
            1750471016,
            32.72,
        ),
        (
            "Sydney sept",
            -33.8688,
            151.2093,
            1758506110,
            1758483901,
            1758527484,
            1758505677,
            55.87,
        ),
        (
            "Sydney dec",
            -33.8688,
            151.2093,
            1766282110,
            1766256044,
            1766307933,
            1766281988,
            79.57,
        ),
        (
            "Tromso mar",
            69.6492,
            18.9553,
            1742467451,
            1742445769,
            1742490148,
            1742467893,
            20.42,
        ),
        (
            "Tromso sept",
            69.6492,
            18.9553,
            1758537851,
            1758515097,
            1758559594,
            1758537410,
            20.52,
        ),
    ];

    #[test]
    fn sun_events_within_a_minute() {
        for &(n, la, lo, r, rise, set, noon, mx) in CASES {
            let d = sun_day(r as f64, la, lo);
            assert_eq!(d.polar, Polar::None, "{n}");
            assert!(
                (d.rise_s.unwrap() - rise as f64).abs() <= 60.0,
                "{n} rise {:?}",
                d.rise_s
            );
            assert!(
                (d.set_s.unwrap() - set as f64).abs() <= 60.0,
                "{n} set {:?}",
                d.set_s
            );
            assert!(
                (d.noon_s - noon as f64).abs() <= 60.0,
                "{n} noon {}",
                d.noon_s
            );
            assert!((d.max_el - mx).abs() <= 0.5, "{n} max_el {}", d.max_el);
            assert!((d.len_s - (set - rise) as f64).abs() <= 90.0, "{n} len");
        }
    }

    #[test]
    fn polar_cases() {
        // Tromso (69.6492N, 18.9553E): Dec 21 2025 polar night (noon max elevation about -2.5 to -3
        // degrees), Jun 21 2025 midnight sun (max elevation 43.8).
        let n = sun_day(1766313851.0, 69.6492, 18.9553);
        assert_eq!(n.polar, Polar::Night);
        assert!(n.rise_s.is_none() && n.set_s.is_none() && n.len_s == 0.0);
        assert!((n.max_el + 2.9).abs() < 0.7, "{}", n.max_el);
        let d = sun_day(1750502651.0, 69.6492, 18.9553);
        assert_eq!(d.polar, Polar::Day);
        assert_eq!(d.len_s, 86400.0);
        assert!((d.max_el - 43.8).abs() < 0.5);
    }

    #[test]
    fn elevation_values() {
        // astronomy-engine geometric altitude.
        let c = [
            (40.7128, -74.0060, 1750521600.0, 68.875), // NYC 2025-06-21 16:00Z
            (51.5074, -0.1278, 1766318400.0, 15.052),  // London 2025-12-21 12:00Z
            (-33.8688, 151.2093, 1742428800.0, 45.693), // Sydney 2025-03-20 00:00Z
        ];
        for (la, lo, t, want) in c {
            assert!(
                (sun_el(t, la, lo) - want).abs() < 0.1,
                "{la} {}",
                sun_el(t, la, lo)
            );
        }
    }

    #[test]
    fn day_length_delta() {
        // NYC around the March equinox gains about 2m50s/day; London in December changes < 1 min.
        let d = day_length_delta_s(1742489761.0, 40.7128, -74.0060);
        assert!((140.0..200.0).contains(&d), "{d}");
        assert!(day_length_delta_s(1766318431.0, 51.5074, -0.1278).abs() < 60.0);
        // Southern hemisphere in March the days shorten.
        assert!(day_length_delta_s(1742435710.0, -33.8688, 151.2093) < -100.0);
    }

    #[test]
    fn tod_thresholds() {
        assert_eq!(tod_from_el(6.1), Tod::Day);
        assert_eq!(tod_from_el(6.0), Tod::Dusk);
        assert_eq!(tod_from_el(-6.0), Tod::Dusk);
        assert_eq!(tod_from_el(-6.1), Tod::Night);
    }

    #[test]
    fn moon_known_phases() {
        // astronomy-engine: full moon 2025-01-13 22:27Z (illum 0.998), new moon 2025-01-29 12:36Z
        // (0.001), first quarter-ish 2025-01-06 12:56Z (phase 84 deg, illum 0.449),
        // 2025-06-21 12:00Z (305.75 deg, illum 0.209).
        let cases = [
            (1736807220.0, 0.5, 0.998),
            (1738154160.0, 0.0, 0.001),
            (1736168160.0, 84.01 / 360.0, 0.449),
            (1750507200.0, 305.75 / 360.0, 0.209),
        ];
        for (t, ph, il) in cases {
            let m = moon(t);
            let dp = (m.phase - ph + 0.5).rem_euclid(1.0) - 0.5;
            assert!(dp.abs() < 0.01, "{t} phase {} want {ph}", m.phase);
            assert!(
                (m.illum - il).abs() < 0.02,
                "{t} illum {} want {il}",
                m.illum
            );
        }
    }
}
