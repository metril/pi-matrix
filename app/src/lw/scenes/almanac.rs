//! S2 almanac scene (REF L2298-2318).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::ephem::{self, Polar};
use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::{hex, p, Rgb};
use crate::lw::gfx::font::{text, Align, FontId, TextOpts};
use crate::lw::m;
use crate::lw::world::skyline::{draw_world, DrawOpts, WState};
use crate::lw::world::{Sky, Tod, WorldOpts, Wx};

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = PI * 2.0;

/// Data the almanac draws. `reference()` is REF's literals.
#[derive(Clone, Debug, PartialEq)]
pub struct AlmanacView {
    /// Sky class behind the arc.
    pub tod: Tod,
    /// Sun position along the arc, 0..1 (sunrise to sunset); outside 0..1 the sun is below the horizon.
    pub u0: f64,
    /// Moon phase 0..1 (0 = new).
    pub moon_phase: f64,
    pub illum_pct: i32,
    /// Local minutes since midnight; negative when the sun does not rise or set.
    pub rise: i32,
    pub set: i32,
    /// Day length in minutes.
    pub len: i32,
    /// Day length minus yesterday's, minutes.
    pub len_delta: i32,
    /// Show sunrise/sunset as 12-hour with AM/PM (the clock's setting).
    pub h12: bool,
}

impl AlmanacView {
    pub fn reference() -> Self {
        Self {
            tod: Tod::Day,
            u0: 0.58,
            moon_phase: 0.29,
            illum_pct: 62,
            rise: 6 * 60 + 41,
            set: 17 * 60 + 43,
            len: 11 * 60 + 2,
            len_delta: 1,
            h12: false,
        }
    }

    /// Real view for `utc_s` at (`lat`, `lon`); `tz_off_s` is local minus UTC.
    pub fn compute(utc_s: f64, tz_off_s: i64, lat: f64, lon: f64, h12: bool) -> Self {
        let tz = tz_off_s as f64;
        let midnight = m::floor((utc_s + tz) / 86400.0) * 86400.0 - tz;
        let rf = midnight + 43200.0;
        let day = ephem::sun_day(rf, lat, lon);
        let mins = |s: f64| m::round((s + tz).rem_euclid(86400.0) / 60.0) as i32 % 1440;
        let (rise, set, u0) = match (day.rise_s, day.set_s) {
            (Some(r), Some(s)) => (mins(r), mins(s), (utc_s - r) / (s - r)),
            _ if day.polar == Polar::Day => (-1, -1, (utc_s - midnight) / 86400.0),
            _ => (-1, -1, -1.0),
        };
        let moon = ephem::moon(utc_s);
        Self {
            tod: ephem::tod_from_el(ephem::sun_el(utc_s, lat, lon)),
            u0,
            moon_phase: moon.phase,
            illum_pct: m::round(moon.illum * 100.0) as i32,
            rise,
            set,
            len: m::round(day.len_s / 60.0) as i32,
            len_delta: m::round(ephem::day_length_delta_s(rf, lat, lon) / 60.0) as i32,
            h12,
        }
    }
}

fn hm(min: i32, h12: bool) -> String {
    if min < 0 {
        "--:--".into()
    } else if h12 {
        let h = min / 60 % 12;
        let ap = if min / 60 < 12 { "AM" } else { "PM" };
        format!("{}:{:02} {}", if h == 0 { 12 } else { h }, min % 60, ap)
    } else {
        format!("{}:{:02}", min / 60, min % 60)
    }
}

pub struct Almanac {
    pub view: AlmanacView,
    st: WState,
}

impl Almanac {
    pub fn new(view: AlmanacView) -> Self {
        Almanac {
            view,
            st: WState::default(),
        }
    }
}

impl Scene for Almanac {
    fn id(&self) -> &'static str {
        "almanac"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            strip_rows: Some((38, 44)),
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        let (t, v) = (c.t, &self.view);
        // REF: drawWorld(c, {tod, wx:'clear', body:false, clouds:1, lit:0.1}); wind is undefined (4).
        let o = WorldOpts {
            tod: v.tod,
            wx: Wx::Clear,
            wind: 4.0,
            haze: 0.0,
            lights: false,
            fx: None,
            fwind: None,
            sky: Sky::Clear,
            future_sky: None,
        };
        let d = DrawOpts {
            body: false,
            clouds: Some(1),
            lit: Some(0.1),
        };
        draw_world(cv, &mut self.st, &o, t, c.dt, c.amb, Some(&d));
        let u0 = v.u0;
        let n = 160;
        for i in (0..=n).step_by(3) {
            let u = i as f64 / n as f64;
            let x = 6.0 + u * 115.0;
            let y = 46.0 - 36.0 * m::sin(PI * u);
            cv.px(x, y, if u <= u0 { p::SUN } else { p::STRUCTURE }, 1.0);
        }
        if (0.0..=1.0).contains(&u0) {
            let sx = m::round(6.0 + u0 * 115.0);
            let sy = m::round(46.0 - 36.0 * m::sin(PI * u0));
            let br = 1.0 + 0.08 * m::sin(t * TAU / 6.0);
            cv.disc(sx, sy, 7.0, p::SUN, 0.14 * br);
            cv.disc(sx, sy, 5.0, p::SUN, 0.26 * br);
            cv.disc(sx, sy, 3.0, p::SUN, 1.0);
            cv.px(sx - 1.0, sy - 1.0, hex("#fff6c0"), 1.0);
        }
        cv.moon_disc(
            106.0,
            4.0,
            16,
            v.moon_phase,
            p::MOON,
            Some(hex("#3a4a78")),
            1.0,
        );
        let o = |align| TextOpts {
            align,
            outline: Some(p::VOID),
            ..TextOpts::default()
        };
        let pct = format!("{}%", v.illum_pct);
        text(
            cv,
            FontId::Mote,
            &pct,
            114.0,
            22.0,
            p::TEXT,
            &o(Align::Center),
        );
        text(
            cv,
            FontId::Mote,
            &hm(v.rise, v.h12),
            4.0,
            57.0,
            p::TEXT,
            &o(Align::Left),
        );
        let len = format!("{}H{:02} {:+}M", v.len / 60, v.len % 60, v.len_delta);
        text(
            cv,
            FontId::Mote,
            &len,
            if v.h12 { 64.0 } else { 41.0 },
            57.0,
            p::SUN,
            &o(Align::Center),
        );
        text(
            cv,
            FontId::Mote,
            &hm(v.set, v.h12),
            124.0,
            57.0,
            p::TEXT,
            &o(Align::Right),
        );
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(38, 44)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_new_york_equinox_noon() {
        // 2025-03-20 16:00Z = 12:00 EDT: sun up, 41% along the arc, rise about 6:58, set about 19:08.
        let v = AlmanacView::compute(1742486400.0, -4 * 3600, 40.7128, -74.0060, false);
        assert_eq!(v.tod, Tod::Day);
        assert!((0.38..0.45).contains(&v.u0), "{}", v.u0);
        assert!((v.rise - (6 * 60 + 58)).abs() <= 1, "{}", v.rise);
        assert!((v.set - (19 * 60 + 8)).abs() <= 1, "{}", v.set);
        assert!((12 * 60 + 8..=12 * 60 + 12).contains(&v.len), "{}", v.len);
        assert!((2..=3).contains(&v.len_delta));
    }

    #[test]
    fn compute_night_and_polar() {
        let v = AlmanacView::compute(1742428800.0 - 3600.0 * 20.0, 0, 51.5, -0.1, false);
        assert!(v.u0 < 0.0 || v.u0 > 1.0);
        assert_eq!(v.tod, Tod::Night);
        let p = AlmanacView::compute(1766313851.0, 3600, 69.6492, 18.9553, false);
        assert_eq!((p.rise, p.set, p.len), (-1, -1, 0));
        assert_eq!(hm(p.rise, false), "--:--");
    }

    #[test]
    fn hm_12h() {
        assert_eq!(hm(6 * 60 + 42, true), "6:42 AM");
        assert_eq!(hm(17 * 60 + 17, true), "5:17 PM");
        assert_eq!(hm(5, true), "12:05 AM");
        assert_eq!(hm(12 * 60 + 30, true), "12:30 PM");
        assert_eq!(hm(17 * 60 + 17, false), "17:17");
        assert_eq!(hm(-1, true), "--:--");
    }

    #[test]
    fn bottom_row_fits_12h() {
        use crate::lw::gfx::font::measure;
        let w = |s: &str| measure(FontId::Mote, s, 1) as i32;
        let l = w("12:59 PM");
        let mid = w("14H59 -12M");
        // Left text spans 4..4+l, middle centred on 64, right text ends at 124.
        let (mid_l, mid_r) = (64 - mid / 2, 64 + mid / 2);
        assert!(mid_l - (4 + l) >= 2, "left gap {}", mid_l - (4 + l));
        assert!((124 - l) - mid_r >= 2, "right gap {}", (124 - l) - mid_r);
    }
}
