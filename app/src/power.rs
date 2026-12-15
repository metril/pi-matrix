//! Power estimate and limit. Pure.

use crate::models::PowerSettings;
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

pub fn estimate(
    frame: &Frame,
    brightness: u8,
    strip: &[[u8; 3]; STRIP_LEDS],
    strip_brightness: u8,
    p: &PowerSettings,
) -> PowerEstimate {
    let mut panel_a = [0.0f32; 2];
    for (i, a) in panel_a.iter_mut().enumerate() {
        let mut sum = 0u64;
        for row in frame.px.as_chunks::<PANEL_W>().0 {
            for px in &row[i * 64..(i + 1) * 64] {
                sum += px.iter().map(|&v| u64::from(v)).sum::<u64>();
            }
        }
        let mean = sum as f32 / (PANEL_H * 64) as f32 / (3.0 * 255.0);
        *a = p.full_white_a_per_panel * f32::from(brightness) / 100.0 * mean;
    }
    let sum: u32 = strip
        .iter()
        .flat_map(|px| px.iter())
        .map(|&v| u32::from(v))
        .sum();
    let strip_a = sum as f32 / (3.0 * 255.0) * p.strip_ma_per_led / 1000.0
        * f32::from(strip_brightness)
        / 255.0;
    PowerEstimate { panel_a, strip_a }
}

/// Brightness scale in (0, 1] keeping J1 and both leads within budget.
pub fn limit(e: &PowerEstimate, p: &PowerSettings) -> f32 {
    let ratio = |budget: f32, load: f32| if load > 0.0 { budget / load } else { 1.0 };
    let [a, b] = e.panel_a;
    let s = ratio(p.j1_budget_a - p.pi_reserve_a, a + b + e.strip_a)
        .min(ratio(p.lead_budget_a, a))
        .min(ratio(p.lead_budget_a, b + e.strip_a))
        .min(1.0);
    s.max(1e-3)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn full_white_100_is_limited() {
        let p = PowerSettings::default();
        let fr = frame_of(|_| WHITE);
        let e = estimate(&fr, 100, &[WHITE; STRIP_LEDS], 255, &p);
        assert!(near(e.panel_a[0], 4.0) && near(e.panel_a[1], 4.0) && near(e.strip_a, 2.76));
        let s = limit(&e, &p);
        assert!(near(s, 5.5 / 10.76), "{s}");
        assert!(s * (e.panel_a[0] + e.panel_a[1] + e.strip_a) <= 5.5 + 1e-3);
        assert!(s * e.panel_a[0] <= p.lead_budget_a + 1e-3);
        assert!(s * (e.panel_a[1] + e.strip_a) <= p.lead_budget_a + 1e-3);
    }

    #[test]
    fn black_frame_scale_1() {
        let p = PowerSettings::default();
        let e = estimate(&Frame::blank(), 100, &[[0; 3]; STRIP_LEDS], 255, &p);
        assert_eq!(e.panel_a, [0.0, 0.0]);
        assert_eq!(e.strip_a, 0.0);
        assert_eq!(limit(&e, &p), 1.0);
    }

    #[test]
    fn typical_text_scale_1() {
        let p = PowerSettings::default();
        // ~10 % of pixels white
        let fr = frame_of(|x| if x % 10 == 0 { WHITE } else { [0; 3] });
        let e = estimate(&fr, 100, &[[0; 3]; STRIP_LEDS], 128, &p);
        assert_eq!(limit(&e, &p), 1.0);
    }

    #[test]
    fn lead_b_binds_with_bright_strip() {
        let p = PowerSettings::default();
        let fr = frame_of(|x| if x >= 64 { WHITE } else { [0; 3] });
        let e = estimate(&fr, 100, &[WHITE; STRIP_LEDS], 255, &p);
        assert!(near(e.panel_a[0], 0.0) && near(e.panel_a[1], 4.0));
        let s = limit(&e, &p);
        assert!(near(s, 3.8 / 6.76), "{s}");
        assert!(s < 5.5 / 6.76);
    }

    #[test]
    fn zero_denominators_and_floor() {
        let p = PowerSettings::default();
        let e = PowerEstimate {
            panel_a: [0.0; 2],
            strip_a: 0.0,
        };
        assert_eq!(limit(&e, &p), 1.0);
        let z = PowerSettings {
            j1_budget_a: 0.0,
            ..PowerSettings::default()
        };
        let e = PowerEstimate {
            panel_a: [1.0, 1.0],
            strip_a: 1.0,
        };
        assert!(limit(&e, &z) > 0.0);
    }
}
