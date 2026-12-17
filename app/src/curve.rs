//! Panel output curve: maps 8-bit input to the 11-bit PWM value.
//!
//! Brightness scales the input before the curve (as hzeller's CIE correction
//! does), so a low brightness stays usable at night. White balance scales the
//! resulting light output per channel.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Largest PWM value (11 bit planes).
pub const MAX_PWM: f32 = 2047.0;

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum OutputCurve {
    /// Pixel value maps straight to light output.
    Linear,
    /// CIE 1931 lightness, perceptually even steps.
    #[default]
    Cie1931,
    /// `x^gamma`, see the `gamma` setting.
    Gamma,
}

/// Light output (0..1) for input `x` (0..1).
pub fn f(curve: OutputCurve, gamma: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    match curve {
        OutputCurve::Linear => x,
        OutputCurve::Cie1931 => {
            let v = 100.0 * x;
            if v <= 8.0 {
                v / 902.3
            } else {
                ((v + 16.0) / 116.0).powi(3)
            }
        }
        OutputCurve::Gamma => x.powf(gamma),
    }
}

/// Light output fraction (0..1) per channel and input value, including brightness
/// (`brightness_pct`, 0..100) and white balance.
pub fn levels(
    curve: OutputCurve,
    gamma: f32,
    brightness_pct: f32,
    wb: [f32; 3],
) -> [[f32; 256]; 3] {
    let b = brightness_pct.clamp(0.0, 100.0) / 100.0;
    let mut base = [0.0f32; 256];
    for (v, o) in base.iter_mut().enumerate() {
        *o = f(curve, gamma, v as f32 / 255.0 * b);
    }
    let mut out = [[0.0f32; 256]; 3];
    for (c, row) in out.iter_mut().enumerate() {
        let g = wb[c].clamp(0.0, 1.0);
        for (o, v) in row.iter_mut().zip(base) {
            *o = v * g;
        }
    }
    out
}

/// The 3 x 256 table of 11-bit PWM values handed to the panel driver.
pub fn build_lut(
    curve: OutputCurve,
    gamma: f32,
    brightness_pct: f32,
    wb: [f32; 3],
) -> [[u16; 256]; 3] {
    levels(curve, gamma, brightness_pct, wb).map(|row| row.map(|l| (MAX_PWM * l).round() as u16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_and_monotonic() {
        for c in [
            OutputCurve::Linear,
            OutputCurve::Cie1931,
            OutputCurve::Gamma,
        ] {
            assert!(f(c, 2.2, 0.0).abs() < 1e-6);
            assert!((f(c, 2.2, 1.0) - 1.0).abs() < 1e-6);
            let mut prev = -1.0;
            for i in 0..=255 {
                let y = f(c, 2.2, i as f32 / 255.0);
                assert!(y >= prev);
                prev = y;
            }
        }
    }

    #[test]
    fn cie_matches_formula() {
        assert!((f(OutputCurve::Cie1931, 2.2, 0.5) - (66.0f32 / 116.0).powi(3)).abs() < 1e-6);
        assert!((f(OutputCurve::Cie1931, 2.2, 0.04) - 4.0 / 902.3).abs() < 1e-6);
        assert!((f(OutputCurve::Gamma, 2.0, 0.5) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn lut_linear_full() {
        let l = build_lut(OutputCurve::Linear, 2.2, 100.0, [1.0; 3]);
        assert_eq!(l[0][0], 0);
        assert_eq!(l[1][255], 2047);
        assert_eq!(l[2][128], 1028);
    }

    #[test]
    fn lut_brightness_and_wb() {
        let l = build_lut(OutputCurve::Linear, 2.2, 50.0, [1.0, 0.5, 0.0]);
        assert_eq!(l[0][255], 1024);
        assert_eq!(l[1][255], 512);
        assert_eq!(l[2][255], 0);
        // CIE brightness scales the input: 15 % still shows a usable level
        let c = build_lut(OutputCurve::Cie1931, 2.2, 15.0, [1.0; 3]);
        assert!(c[0][255] > 5 && c[0][255] < 100, "{}", c[0][255]);
        assert!(c[0][255] > c[0][128]);
    }
}
