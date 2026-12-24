//! S9 air scene (REF L2349-2408): world backdrop, outdoor haze dither, PM2.5 readout, fan, filter.
//! Parity: `sc-air-*`.
//! The backdrop is `world::skyline::draw_world` (tod day, wx clear, clouds 2, lit 0.1).

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::gfx::canvas::{bayer, strip_color, Canvas};
use crate::lw::gfx::color::{clamp, hex, p, Rgb};
use crate::lw::gfx::font::{measure, text, Align, FontId, TextOpts};
use crate::lw::m;
use crate::lw::world::skyline::{draw_world, DrawOpts, WState};
use crate::lw::world::{Sky, Tod, WorldOpts, Wx};
use std::f64::consts::TAU;
use std::time::Instant;

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct AirView {
    /// PM2.5 indoor / outdoor, ug/m3, rounded for display (REF 48 / 6).
    pub indoor: f64,
    pub outdoor: f64,
    /// Fan speed 1..3 = `ceil(pct / 33.4)` clamped (REF 3).
    pub fan: u8,
    /// Preset label (REF `Manual`); empty when unknown.
    pub preset: String,
    /// Filter life 0..100 (REF 23).
    pub filter: f64,
}

impl AirView {
    /// REF defaults `{indoor:48, outdoor:6, fan:3, preset:'Manual', filter:23}` with overrides.
    pub fn from_ref(indoor: f64, outdoor: f64, fan: u8, preset: &str, filter: f64) -> Self {
        AirView {
            indoor,
            outdoor,
            fan: fan.clamp(1, 3),
            preset: preset.to_string(),
            filter,
        }
    }

    pub fn fan_speed(pct: f64) -> u8 {
        (pct / 33.4).ceil().clamp(1.0, 3.0) as u8
    }

    /// Conditional card: indoor >= 12, outdoor >= 35, or fan speed 3. `None` when the block is
    /// missing/stale or the condition is false.
    pub fn from_data(d: &LwData, now: Instant) -> Option<Self> {
        // Missing fields count as 0 for the condition.
        let a = d.air(now)?;
        let v = AirView::from_ref(
            m::round(a.indoor_pm25.unwrap_or(0.0)),
            m::round(a.outdoor_pm25.unwrap_or(0.0)),
            Self::fan_speed(a.fan_pct.unwrap_or(0.0)),
            a.preset.as_deref().unwrap_or(""),
            m::round(a.filter_pct.unwrap_or(100.0)),
        );
        (v.indoor >= 12.0 || v.outdoor >= 35.0 || v.fan == 3).then_some(v)
    }
}

pub struct AirScene {
    pub view: AirView,
    t: f64,
    st: WState,
}

impl AirScene {
    pub fn new(view: AirView) -> Self {
        AirScene {
            view,
            t: 0.0,
            st: WState::default(),
        }
    }
}

fn pm_col(v: f64) -> Rgb {
    if v < 12.0 {
        p::OK
    } else if v < 35.0 {
        p::WARN
    } else {
        p::DANGER
    }
}

fn pm_word(v: f64) -> &'static str {
    if v < 12.0 {
        "GOOD"
    } else if v < 35.0 {
        "MODERATE"
    } else {
        "UNHEALTHY"
    }
}

fn mini_fan(cv: &mut Canvas, cx: f64, cy: f64, ang: f64, col: Rgb) {
    cv.ring(cx, cy, 5.0, hex("#4a5a80"), 1.0, 1.0);
    for k in 0..3 {
        let a = ang + k as f64 * TAU / 3.0;
        cv.poly_fill(
            &[
                [cx, cy],
                [cx + m::cos(a) * 4.6, cy + m::sin(a) * 4.6],
                [cx + m::cos(a + 0.9) * 3.8, cy + m::sin(a + 0.9) * 3.8],
            ],
            col,
            1.0,
        );
    }
    cv.px(cx, cy, hex("#000000"), 1.0);
}

fn house_icon(cv: &mut Canvas, x: f64, y: f64, tint: Rgb, dens: f64) {
    let wall = hex("#8fa0c0");
    cv.poly_fill(
        &[[x + 8.0, y], [x + 16.0, y + 6.0], [x, y + 6.0]],
        wall,
        1.0,
    );
    cv.rect(x + 1.0, y + 6.0, 14, 6, wall, 1.0);
    for j in 0..4 {
        for i in 0..6 {
            let (px, py) = (x + 2.0 + i as f64, y + 7.0 + j as f64);
            let c = if bayer(px as i32, py as i32) < dens {
                tint
            } else {
                hex("#14203a")
            };
            cv.px(px, py, c, 1.0);
        }
    }
    cv.rect(x + 10.0, y + 8.0, 3, 4, hex("#3b82f6"), 1.0);
}

/// Truncates `s` to at most `w` pixels of Mote.
fn fit(s: &str, w: usize) -> String {
    let mut o = s.to_string();
    while measure(FontId::Mote, &o, 1) > w && o.pop().is_some() {}
    o
}

fn int(v: f64) -> String {
    (m::round(v) as i64).to_string()
}

/// REF `scenes.air.draw`.
pub fn render(cv: &mut Canvas, t: f64, v: &AirView, st: &mut WState, c: &mut FrameCtx) {
    let (pin, pout, fan) = (v.indoor, v.outdoor, usize::from(v.fan.clamp(1, 3)));
    // REF: drawWorld(c, {tod:'day', wx:'clear', clouds:2, lit:0.1}); wind is undefined (4).
    let o = WorldOpts {
        tod: Tod::Day,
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
        body: true,
        clouds: Some(2),
        lit: Some(0.1),
    };
    draw_world(cv, st, &o, t, c.dt, c.amb, Some(&d));
    if pout >= 6.0 {
        let oc = if pout > 35.0 {
            hex("#ff8a3d")
        } else {
            hex("#e8c040")
        };
        let od = clamp(pout / 100.0, 0.06, 0.7);
        for y in 22..46 {
            for x in 0..128 {
                if bayer(x, y) < od * (0.4 + (y - 22) as f64 / 24.0 * 0.9) {
                    cv.px(x as f64, y as f64, oc, 0.5);
                }
            }
        }
    }
    let (col, ocol) = (pm_col(pin), pm_col(pout));
    let dflt = TextOpts::default();
    let ol = TextOpts {
        outline: Some(hex("#000000")),
        ..dflt
    };
    text(cv, FontId::Slab, &int(pin), 2.0, 3.0, col, &ol);
    text(cv, FontId::Mote, "PM2.5 IN", 2.0, 21.0, p::TEXT, &ol);
    text(cv, FontId::Glyph, pm_word(pin), 2.0, 28.0, col, &ol);
    let rps = [0.4, 1.0, 2.2][fan - 1];
    let fs = 12.0;
    let ang = m::floor(t * fs) * (TAU * rps / fs);
    cv.rect(66.0, 2.0, 60, 22, hex("#000000"), 0.55);
    mini_fan(cv, 74.0, 13.0, ang, p::TEXT);
    text(cv, FontId::Mote, "AIRMEGA", 84.0, 4.0, p::TEXT2, &dflt);
    let pc = if v.preset == "Manual" {
        p::ACCENT
    } else {
        p::OK
    };
    let preset = fit(&v.preset.to_uppercase(), 42);
    text(cv, FontId::Mote, &preset, 84.0, 11.0, pc, &dflt);
    for k in 0..3usize {
        let c = if k < fan { p::TEXT } else { hex("#2a3550") };
        cv.rect(
            84.0 + k as f64 * 6.0,
            19.0 - k as f64,
            4,
            2 + k as i32,
            c,
            1.0,
        );
    }
    cv.rect(0.0, 47.0, 62, 17, hex("#000000"), 0.5);
    house_icon(cv, 3.0, 49.0, col, clamp(pin / 50.0, 0.1, 0.95));
    text(
        cv,
        FontId::Glyph,
        &format!("IN {}", int(pin)),
        22.0,
        48.0,
        col,
        &dflt,
    );
    text(
        cv,
        FontId::Glyph,
        &format!("OUT {}", int(pout)),
        22.0,
        56.0,
        ocol,
        &dflt,
    );
    cv.rect(66.0, 47.0, 60, 17, hex("#000000"), 0.5);
    text(cv, FontId::Mote, "FILTER", 68.0, 49.0, p::TEXT2, &dflt);
    let low = v.filter < 20.0;
    let r = TextOpts {
        align: Align::Right,
        ..dflt
    };
    let fc = if low { p::WARN } else { p::TEXT };
    text(
        cv,
        FontId::Mote,
        &format!("{}%", int(v.filter)),
        124.0,
        49.0,
        fc,
        &r,
    );
    cv.rect(68.0, 56.0, 56, 4, hex("#14203a"), 1.0);
    let w = m::round(56.0 * clamp(v.filter / 100.0, 0.0, 1.0)) as i32;
    cv.rect(68.0, 56.0, w, 4, if low { p::WARN } else { p::OK }, 1.0);
}

/// REF `scenes.air.strip`.
pub fn strip(v: &AirView) -> Vec<Rgb> {
    let x = f64::max(v.indoor, v.outdoor);
    let c = if x > 35.0 {
        hex("#ff8a3d")
    } else if x >= 12.0 {
        hex("#e8c040")
    } else {
        hex("#34c27e")
    };
    strip_color(c, 0.6)
}

impl Scene for AirScene {
    fn id(&self) -> &'static str {
        "air"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            lint: LINT,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        render(cv, c.t, &self.view, &mut self.st, c);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        strip(&self.view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::{LwAir, LwSnapshot};

    fn show(a: LwAir) -> Option<AirView> {
        let now = Instant::now();
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                air: Some(Some(a)),
                ..Default::default()
            },
            now,
            true,
        );
        AirView::from_data(&d, now)
    }

    fn air(i: f64, o: f64, fan: f64) -> LwAir {
        LwAir {
            indoor_pm25: Some(i),
            outdoor_pm25: Some(o),
            fan_pct: Some(fan),
            ..Default::default()
        }
    }

    #[test]
    fn show_condition() {
        assert!(show(air(11.4, 34.0, 66.0)).is_none());
        assert!(show(air(11.6, 0.0, 10.0)).is_some());
        assert!(show(air(0.0, 35.0, 10.0)).is_some());
        assert!(show(air(0.0, 0.0, 70.0)).is_some());
        assert!(show(LwAir::default()).is_none());
        assert!(AirView::from_data(&LwData::default(), Instant::now()).is_none());
    }

    #[test]
    fn fan_speed_steps() {
        let s: Vec<u8> = [0.0, 1.0, 33.4, 33.5, 66.8, 66.9, 100.0]
            .iter()
            .map(|p| AirView::fan_speed(*p))
            .collect();
        assert_eq!(s, [1, 1, 1, 2, 2, 3, 3]);
    }
}
