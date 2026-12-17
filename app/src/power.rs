//! Power estimate and limit. Pure.

use crate::hw::PanelOutput;
use crate::models::{PanelCurvePoint, PowerSettings};
use crate::render::{Frame, PANEL_H, PANEL_W, STRIP_LEDS};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub struct PowerEstimate {
    pub panel_a: [f32; 2],
    pub strip_a: f32,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub struct PowerStatus {
    pub estimate: PowerEstimate,
    pub scale: f32,
}

/// Per-panel full-white current at `b` percent; linear between points, clamped at the ends.
pub fn curve_a(curve: &[PanelCurvePoint], b: f32) -> f32 {
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return 0.0;
    };
    if b <= first.brightness_pct {
        return first.amps;
    }
    if b >= last.brightness_pct {
        return last.amps;
    }
    for w in curve.windows(2) {
        let (lo, hi) = (&w[0], &w[1]);
        if b <= hi.brightness_pct {
            let t = (b - lo.brightness_pct) / (hi.brightness_pct - lo.brightness_pct);
            return lo.amps + (hi.amps - lo.amps) * t;
        }
    }
    last.amps
}

/// Per-half, per-channel value histograms of the (pre white balance) frame.
type Hist = [[[u32; 256]; 3]; 2];

fn histograms(frame: &Frame) -> Hist {
    let mut h: Hist = [[[0; 256]; 3]; 2];
    for row in frame.px.as_chunks::<PANEL_W>().0 {
        for (i, half) in h.iter_mut().enumerate() {
            for px in &row[i * 64..(i + 1) * 64] {
                for (c, &v) in px.iter().enumerate() {
                    half[c][usize::from(v)] += 1;
                }
            }
        }
    }
    h
}

/// Current of a panel at output `o` for its histogram `h`: the fixed draw `curve(0)` plus
/// the brightness-dependent part weighted by the mean light output relative to a full-white
/// pixel of the curve (no white balance). The linear curve gives the plain mean pixel level
/// at brightness b. Other curves use the measured current at the equivalent linear
/// brightness `100 * f(b/100)`, so they never estimate above linear. Off at brightness 0.
fn panel_current(
    curve: &[PanelCurvePoint],
    o: &PanelOutput,
    lv: &[[f32; 256]; 3],
    h: &[[u32; 256]; 3],
) -> f32 {
    if o.brightness <= 0.0 {
        return 0.0;
    }
    let fixed = curve_a(curve, 0.0);
    let light: f32 = (0..3)
        .map(|c| {
            h[c].iter()
                .zip(&lv[c])
                .map(|(&n, &l)| n as f32 * l)
                .sum::<f32>()
        })
        .sum();
    let m = light / (PANEL_H * 64 * 3) as f32;
    let b_eq = 100.0 * crate::curve::f(o.curve, o.gamma, o.brightness / 100.0);
    let rel = if b_eq > 1e-4 { m / (b_eq / 100.0) } else { 0.0 };
    fixed + (curve_a(curve, b_eq) - fixed) * rel
}

fn strip_current(strip: &[[u8; 3]; STRIP_LEDS], strip_brightness: u8, p: &PowerSettings) -> f32 {
    let sum: u32 = strip
        .iter()
        .flat_map(|px| px.iter())
        .map(|&v| u32::from(v))
        .sum();
    sum as f32 / (3.0 * 255.0) * p.strip_ma_per_led / 1000.0 * f32::from(strip_brightness) / 255.0
}

fn currents(h: &Hist, o: &PanelOutput, p: &PowerSettings) -> [f32; 2] {
    let lv = crate::curve::levels(o.curve, o.gamma, o.brightness, o.wb);
    [0, 1].map(|i| panel_current(&p.panel_curve, o, &lv, &h[i]))
}

/// Estimate for panel output `o` (brightness 0 = off).
pub fn estimate_out(
    frame: &Frame,
    o: &PanelOutput,
    strip: &[[u8; 3]; STRIP_LEDS],
    strip_brightness: u8,
    p: &PowerSettings,
) -> PowerEstimate {
    PowerEstimate {
        panel_a: currents(&histograms(frame), o, p),
        strip_a: strip_current(strip, strip_brightness, p),
    }
}

/// `estimate_out` with the linear curve and no white balance.
pub fn estimate(
    frame: &Frame,
    brightness: u8,
    strip: &[[u8; 3]; STRIP_LEDS],
    strip_brightness: u8,
    p: &PowerSettings,
) -> PowerEstimate {
    estimate_out(
        frame,
        &PanelOutput::linear(f32::from(brightness)),
        strip,
        strip_brightness,
        p,
    )
}

/// Largest brightness scale in (0, 1] keeping J1 and both leads within budget when the
/// panels run at `scale * brightness` (strip dimmed by the same scale).
fn solve_scale(h: &Hist, o: &PanelOutput, strip_a: f32, p: &PowerSettings) -> f32 {
    let req = o.brightness;
    if req <= 0.0 {
        // Panels contribute nothing: only the strip loads J1 and lead B.
        if strip_a <= 0.0 {
            return 1.0;
        }
        let budget = (p.j1_budget_a - p.pi_reserve_a).min(p.lead_budget_a);
        return (budget / strip_a).clamp(1e-3, 1.0);
    }
    let fits = |b: f32| {
        let s = strip_a * b / req;
        let [a, c] = currents(
            h,
            &PanelOutput {
                brightness: b,
                ..*o
            },
            p,
        );
        a + c + s <= p.j1_budget_a - p.pi_reserve_a
            && a <= p.lead_budget_a
            && c + s <= p.lead_budget_a
    };
    if fits(req) {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0f32, req);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo / req).max(1e-3)
}

/// Estimate and brightness scale for a frame. With the limiter off the scale is 1
/// but the estimate is still computed.
pub fn assess_out(
    frame: &Frame,
    o: &PanelOutput,
    strip: &[[u8; 3]; STRIP_LEDS],
    strip_brightness: u8,
    p: &PowerSettings,
) -> PowerStatus {
    let h = histograms(frame);
    let strip_a = strip_current(strip, strip_brightness, p);
    let scale = if p.limiter_enabled {
        solve_scale(&h, o, strip_a, p)
    } else {
        1.0
    };
    PowerStatus {
        estimate: PowerEstimate {
            panel_a: currents(&h, o, p),
            strip_a,
        },
        scale,
    }
}

/// `assess_out` with the linear curve and no white balance.
pub fn assess(
    frame: &Frame,
    brightness: u8,
    strip: &[[u8; 3]; STRIP_LEDS],
    strip_brightness: u8,
    p: &PowerSettings,
) -> PowerStatus {
    assess_out(
        frame,
        &PanelOutput::linear(f32::from(brightness)),
        strip,
        strip_brightness,
        p,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::default_panel_curve;

    const WHITE: [u8; 3] = [255; 3];

    fn frame_of(f: impl Fn(usize) -> [u8; 3]) -> Frame {
        let mut fr = Frame::blank();
        for y in 0..PANEL_H {
            for x in 0..PANEL_W {
                fr.px[y * PANEL_W + x] = f(x);
            }
        }
        fr
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    const OFF: [[u8; 3]; STRIP_LEDS] = [[0; 3]; STRIP_LEDS];

    #[test]
    fn curve_interpolates_and_clamps() {
        let c = default_panel_curve();
        assert!(near(curve_a(&c, 0.0), 0.1));
        assert!(near(curve_a(&c, 25.0), 0.5));
        assert!(near(curve_a(&c, 37.5), 0.675));
        assert!(near(curve_a(&c, 100.0), 1.7));
        assert!(near(curve_a(&c, 150.0), 1.7));
        assert!(near(curve_a(&c, -5.0), 0.1));
        assert_eq!(curve_a(&[], 50.0), 0.0);
    }

    #[test]
    fn documented_measurements() {
        let p = PowerSettings::default();
        let fr = frame_of(|_| WHITE);
        for (b, a) in [(25, 0.5), (50, 0.85), (68, 1.15), (85, 1.4), (100, 1.7)] {
            let e = estimate(&fr, b, &OFF, 0, &p);
            assert!(near(e.panel_a[0], a) && near(e.panel_a[1], a), "{b}: {e:?}");
        }
    }

    #[test]
    fn estimate_is_fixed_plus_weighted_variable() {
        let p = PowerSettings::default();
        // half of the left panel white, right panel black
        let fr = frame_of(|x| {
            if !(32..64).contains(&x) {
                [0; 3]
            } else {
                WHITE
            }
        });
        let e = estimate(&fr, 50, &OFF, 0, &p);
        assert!(near(e.panel_a[0], 0.1 + (0.85 - 0.1) * 0.5), "{e:?}");
        assert!(near(e.panel_a[1], 0.1), "{e:?}");
        // brightness 0: panels are off
        let e = estimate(&fr, 0, &OFF, 0, &p);
        assert_eq!(e.panel_a, [0.0, 0.0]);
        // strip: 46 LEDs white at 60 mA
        let e = estimate(&fr, 50, &[WHITE; STRIP_LEDS], 255, &p);
        assert!(near(e.strip_a, 2.76));
    }

    #[test]
    fn full_white_100_is_limited() {
        let p = PowerSettings {
            j1_budget_a: 4.5,
            ..PowerSettings::default()
        };
        let fr = frame_of(|_| WHITE);
        let st = assess(&fr, 100, &[WHITE; STRIP_LEDS], 255, &p);
        let s = st.scale;
        assert!(s < 1.0 && s > 0.0, "{s}");
        // Re-evaluate the load at the limited brightness: within budget, and tight.
        let load = |s: f32| {
            let b = 100.0 * s;
            2.0 * curve_a(&p.panel_curve, b) + st.estimate.strip_a * s
        };
        assert!(
            load(s) <= p.j1_budget_a - p.pi_reserve_a + 1e-2,
            "{}",
            load(s)
        );
        assert!(load(s) > p.j1_budget_a - p.pi_reserve_a - 0.1);
    }

    #[test]
    fn no_strip_full_white_known_scale() {
        let p = PowerSettings::default();
        let fr = frame_of(|_| WHITE);
        // Defaults fit 2 x 1.7 A within J1 5.5 A: no limiting.
        assert_eq!(assess(&fr, 100, &OFF, 0, &p).scale, 1.0);
        // J1 4.5 A, reserve 1.5 A: 1.5 A/panel -> b = 90 %.
        let p = PowerSettings {
            j1_budget_a: 4.5,
            ..p
        };
        let st = assess(&fr, 100, &OFF, 0, &p);
        let b = 1.5;
        let want = (85.0 + (b - 1.4) / (1.7 - 1.4) * 15.0) / 100.0;
        assert!(near(st.scale, want), "{} vs {want}", st.scale);
    }

    #[test]
    fn black_frame_and_text_not_limited() {
        let p = PowerSettings::default();
        assert_eq!(assess(&Frame::blank(), 100, &OFF, 0, &p).scale, 1.0);
        // ~10 % of pixels white
        let fr = frame_of(|x| if x % 10 == 0 { WHITE } else { [0; 3] });
        assert_eq!(assess(&fr, 100, &OFF, 128, &p).scale, 1.0);
    }

    #[test]
    fn lead_b_binds_with_bright_strip() {
        let p = PowerSettings::default();
        let fr = frame_of(|x| if x >= 64 { WHITE } else { [0; 3] });
        let st = assess(&fr, 100, &[WHITE; STRIP_LEDS], 255, &p);
        let s = st.scale;
        let lead = curve_a(&p.panel_curve, 100.0 * s) + st.estimate.strip_a * s;
        assert!(lead <= p.lead_budget_a + 1e-2, "{lead}");
        assert!(lead > p.lead_budget_a - 0.1, "{lead}");
        // lead B binds before J1 (panel A idle but fixed).
        let j1 = 0.0 + lead;
        assert!(j1 < p.j1_budget_a - p.pi_reserve_a);
    }

    #[test]
    fn budget_below_fixed_uses_minimum() {
        let p = PowerSettings {
            j1_budget_a: 1.1,
            pi_reserve_a: 1.0,
            ..PowerSettings::default()
        };
        let fr = frame_of(|_| WHITE);
        let st = assess(&fr, 100, &OFF, 0, &p);
        assert!(near(st.scale, 1e-3), "{}", st.scale);
        let z = PowerSettings {
            lead_budget_a: 0.1,
            ..PowerSettings::default()
        };
        assert!(assess(&fr, 100, &OFF, 0, &z).scale > 0.0);
    }

    #[test]
    fn strip_limited_when_panels_off() {
        let p = PowerSettings::default();
        let fr = frame_of(|_| WHITE);
        let st = assess(&fr, 0, &[WHITE; STRIP_LEDS], 255, &p);
        assert_eq!(st.estimate.panel_a, [0.0, 0.0]);
        assert!(near(st.scale, 3.8 / 2.76) || st.scale == 1.0);
        let hot = PowerSettings {
            strip_ma_per_led: 120.0,
            ..PowerSettings::default()
        };
        let st = assess(&fr, 0, &[WHITE; STRIP_LEDS], 255, &hot);
        assert!(near(st.scale, 3.8 / 5.52), "{}", st.scale);
        assert_eq!(assess(&fr, 0, &OFF, 0, &p).scale, 1.0);
    }

    #[test]
    fn other_curves_estimate_no_higher() {
        use crate::curve::OutputCurve::{Cie1931, Gamma};
        let p = PowerSettings::default();
        let fr = frame_of(|x| [(x * 2) as u8, 128, 255]);
        for b in [10.0, 50.0, 100.0] {
            let lin = estimate_out(&fr, &PanelOutput::linear(b), &OFF, 0, &p).panel_a;
            for curve in [Cie1931, Gamma] {
                let o = PanelOutput {
                    curve,
                    ..PanelOutput::linear(b)
                };
                let e = estimate_out(&fr, &o, &OFF, 0, &p).panel_a;
                assert!(
                    e[0] <= lin[0] + 1e-4 && e[1] <= lin[1] + 1e-4,
                    "{b} {curve:?}"
                );
            }
        }
        // full white at 100 is the same for every curve
        let w = frame_of(|_| WHITE);
        let o = PanelOutput {
            curve: Cie1931,
            ..PanelOutput::linear(100.0)
        };
        assert!(near(estimate_out(&w, &o, &OFF, 0, &p).panel_a[0], 1.7));
    }

    #[test]
    fn limiter_off_scale_is_one_estimate_kept() {
        let p = PowerSettings {
            limiter_enabled: false,
            ..PowerSettings::default()
        };
        let fr = frame_of(|_| WHITE);
        let st = assess(&fr, 100, &[WHITE; STRIP_LEDS], 255, &p);
        assert_eq!(st.scale, 1.0);
        assert!(near(st.estimate.panel_a[0], 1.7));
    }
}
