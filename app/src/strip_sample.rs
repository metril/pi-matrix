//! Ambient strip colour pick: samples a band of the panel frame into one colour per LED
//! (Hyperion-style), plus a linear-light smoother. Cheap enough to run at frame rate.

use crate::lw::gfx::color::{from_lab, to_lab};
use crate::models::SampleMethod;
use crate::render::{PANEL_H, PANEL_W, STRIP_LEDS};
use std::sync::OnceLock;
use std::time::Instant;

/// Chroma weight is `chroma^2`; this is the sharpness of the `vivid` pick.
const SAT_EPS: f32 = 0.0004;

/// Column range of LED `i` (the same split as the Living Window canvas).
fn zone(i: usize) -> (usize, usize) {
    let xa = i * PANEL_W / STRIP_LEDS;
    (xa, (xa + 1).max((i + 1) * PANEL_W / STRIP_LEDS))
}

fn chroma(p: [u8; 3]) -> f32 {
    let mx = p[0].max(p[1]).max(p[2]);
    let mn = p[0].min(p[1]).min(p[2]);
    f32::from(mx - mn) / 255.0
}

fn boost(c: [u8; 3], s: f32) -> [u8; 3] {
    let mut lab = to_lab(c);
    lab[1] *= f64::from(s);
    lab[2] *= f64::from(s);
    from_lab(lab)
}

/// One colour per LED from rows `y0..=y1` of `px` (row-major, `PANEL_W` wide).
pub fn sample(
    px: &[[u8; 3]],
    (y0, y1): (usize, usize),
    method: SampleMethod,
    saturation: f32,
) -> [[u8; 3]; STRIP_LEDS] {
    let mut out = [[0u8; 3]; STRIP_LEDS];
    if px.len() < PANEL_W * PANEL_H {
        return out;
    }
    let y1 = y1.min(PANEL_H - 1);
    let y0 = y0.min(y1);
    // Dominant: 4-bit RGB histogram, cleared via the touched list (a zone has <= 5 * PANEL_H px).
    let mut hist = [0u16; 4096];
    let mut touched = [0u16; 5 * PANEL_H];
    let mut n_touched = 0usize;
    for (i, o) in out.iter_mut().enumerate() {
        let (xa, xb) = zone(i);
        *o = match method {
            SampleMethod::Mean | SampleMethod::Vivid => {
                let vivid = method == SampleMethod::Vivid;
                let (mut acc, mut wsum) = ([0f32; 3], 0f32);
                for y in y0..=y1 {
                    for p in &px[y * PANEL_W + xa..y * PANEL_W + xb] {
                        let w = if vivid {
                            let c = chroma(*p);
                            c * c + SAT_EPS
                        } else {
                            1.0
                        };
                        for k in 0..3 {
                            acc[k] += w * f32::from(p[k]);
                        }
                        wsum += w;
                    }
                }
                acc.map(|v| (v / wsum).round() as u8)
            }
            SampleMethod::Dominant => {
                let (xa, xb) = (xa.saturating_sub(1), (xb + 1).min(PANEL_W));
                let key = |p: &[u8; 3]| {
                    usize::from(p[0] >> 4) << 8
                        | usize::from(p[1] >> 4) << 4
                        | usize::from(p[2] >> 4)
                };
                let (mut best, mut best_n) = (0usize, 0u16);
                for y in y0..=y1 {
                    for p in &px[y * PANEL_W + xa..y * PANEL_W + xb] {
                        let k = key(p);
                        if hist[k] == 0 {
                            touched[n_touched] = k as u16;
                            n_touched += 1;
                        }
                        hist[k] += 1;
                        if hist[k] > best_n {
                            (best, best_n) = (k, hist[k]);
                        }
                    }
                }
                for t in &touched[..n_touched] {
                    hist[usize::from(*t)] = 0;
                }
                n_touched = 0;
                let (mut acc, mut n) = ([0u32; 3], 0u32);
                for y in y0..=y1 {
                    for p in px[y * PANEL_W + xa..y * PANEL_W + xb]
                        .iter()
                        .filter(|p| key(p) == best)
                    {
                        for k in 0..3 {
                            acc[k] += u32::from(p[k]);
                        }
                        n += 1;
                    }
                }
                let n = n.max(1);
                acc.map(|v| ((v + n / 2) / n) as u8)
            }
        };
    }
    if (saturation - 1.0).abs() > 0.01 {
        for o in &mut out {
            *o = boost(*o, saturation);
        }
    }
    out
}

/// Snaps each colour to the nearest palette entry (squared RGB distance).
pub fn snap(px: &mut [[u8; 3]; STRIP_LEDS], pal: &[[u8; 3]]) {
    let d2 = |a: [u8; 3], b: [u8; 3]| -> i32 {
        (0..3)
            .map(|k| (i32::from(a[k]) - i32::from(b[k])).pow(2))
            .sum()
    };
    for p in px.iter_mut() {
        if let Some(n) = pal.iter().copied().min_by_key(|q| d2(*p, *q)) {
            *p = n;
        }
    }
}

fn lin_lut() -> &'static [f32; 256] {
    static L: OnceLock<[f32; 256]> = OnceLock::new();
    L.get_or_init(|| std::array::from_fn(|i| (i as f32 / 255.0).powf(2.2)))
}

/// Per-LED exponential moving average in linear light.
#[derive(Default)]
pub struct Smoother {
    state: Option<([[f32; 3]; STRIP_LEDS], Instant)>,
}

impl Smoother {
    /// Forgets history; the next `step` passes its input through.
    pub fn reset(&mut self) {
        self.state = None;
    }

    /// Blends `px` into the state with time constant `tau_ms` (0 = off) and writes the result back.
    pub fn step(&mut self, now: Instant, tau_ms: u32, px: &mut [[u8; 3]; STRIP_LEDS]) {
        let lut = lin_lut();
        let cur: [[f32; 3]; STRIP_LEDS] =
            std::array::from_fn(|i| px[i].map(|v| lut[usize::from(v)]));
        let (prev, last) = match self.state {
            Some((s, t)) if tau_ms > 0 => (s, t),
            _ => {
                self.state = Some((cur, now));
                return;
            }
        };
        let dt = now.saturating_duration_since(last).as_secs_f32();
        let alpha = 1.0 - (-dt * 1000.0 / tau_ms as f32).exp();
        let mut next = cur;
        for i in 0..STRIP_LEDS {
            for k in 0..3 {
                next[i][k] = prev[i][k] + (cur[i][k] - prev[i][k]) * alpha;
                px[i][k] = (next[i][k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
            }
        }
        self.state = Some((next, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn frame(f: impl Fn(usize, usize) -> [u8; 3]) -> Vec<[u8; 3]> {
        (0..PANEL_H * PANEL_W)
            .map(|i| f(i % PANEL_W, i / PANEL_W))
            .collect()
    }

    const GREY: [u8; 3] = [90, 90, 90];
    const RED: [u8; 3] = [220, 20, 20];

    /// Mostly grey with a thin red stripe in every third column.
    fn mixed() -> Vec<[u8; 3]> {
        frame(|x, _| if x % 3 == 0 { RED } else { GREY })
    }

    #[test]
    fn vivid_beats_mean_on_mixed_zone() {
        let f = mixed();
        let m = sample(&f, (56, 63), SampleMethod::Mean, 1.0)[10];
        let v = sample(&f, (56, 63), SampleMethod::Vivid, 1.0)[10];
        assert!(chroma(v) > chroma(m) * 1.5, "{v:?} {m:?}");
    }

    #[test]
    fn mean_matches_plain_average() {
        let f = frame(|x, _| if x < 64 { [100, 0, 0] } else { [0, 100, 0] });
        let o = sample(&f, (60, 63), SampleMethod::Mean, 1.0);
        assert_eq!(o[0], [100, 0, 0]);
        assert_eq!(o[45], [0, 100, 0]);
    }

    #[test]
    fn dominant_picks_majority_bin() {
        // Zone 10 spans x 27..30; widened to 26..31. Mostly blue, one red column.
        let f = frame(|x, _| if x == 27 { [250, 0, 0] } else { [10, 20, 200] });
        let d = sample(&f, (56, 63), SampleMethod::Dominant, 1.0)[10];
        assert_eq!(d, [10, 20, 200]);
    }

    #[test]
    fn saturation_identity_and_monotonic() {
        let f = frame(|_, _| [180, 100, 80]);
        let one = sample(&f, (56, 63), SampleMethod::Mean, 1.0)[0];
        assert_eq!(one, [180, 100, 80]);
        let lo = sample(&f, (56, 63), SampleMethod::Mean, 0.0)[0];
        let hi = sample(&f, (56, 63), SampleMethod::Mean, 2.0)[0];
        assert!(chroma(lo) < chroma(one) && chroma(one) < chroma(hi));
    }

    #[test]
    fn snap_picks_nearest() {
        let mut px = [[200u8, 10, 10]; STRIP_LEDS];
        snap(&mut px, &[[255, 0, 0], [0, 0, 255]]);
        assert_eq!(px[0], [255, 0, 0]);
    }

    #[test]
    fn smoother_step_response_and_off() {
        let t0 = Instant::now();
        let mut s = Smoother::default();
        let mut px = [[0u8; 3]; STRIP_LEDS];
        s.step(t0, 200, &mut px);
        let mut px = [[255u8; 3]; STRIP_LEDS];
        s.step(t0 + Duration::from_millis(200), 200, &mut px);
        let lin = (f32::from(px[0][0]) / 255.0).powf(2.2);
        assert!((lin - 0.632).abs() < 0.02, "{lin}");
        // tau 0 passes through.
        let mut s = Smoother::default();
        let mut a = [[10u8; 3]; STRIP_LEDS];
        s.step(t0, 0, &mut a);
        let mut b = [[200u8; 3]; STRIP_LEDS];
        s.step(t0 + Duration::from_millis(33), 0, &mut b);
        assert_eq!(b[0], [200; 3]);
    }
}
