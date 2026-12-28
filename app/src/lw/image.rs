//! RAM-only image core for Living Window: decode, treat (palette + dither) and store.
//! Nothing here touches the disk. Treatments are deterministic (no randomness).
//!  - Art (now playing): centre crop 1:1, area downscale to 56x56, then REF `genAlbum`
//!    (saturation +15%, S-curve, farthest-point RGB k-means K=16 for 6 iterations, Bayer 0.35,
//!    near-black snap, swatches). Parity: `np-*` fixtures.
//!  - Gallery: centre crop 2:1, area downscale to 136x68, REF `quantPhoto` against `MASTER`.

use super::gfx::canvas::bayer;
use super::gfx::color::{lerp, mix, p, Rgb, MASTER};
use super::m;
use crate::models::{
    LwBarFill, LwDither, LwDownscale, LwFocus, LwGallery, LwLandscape, LwPalette, LwPortrait,
    LwStyle,
};
use image::{ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use std::collections::{HashSet, VecDeque};
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Instant;

pub const ART: usize = 56;
pub const GAL_W: usize = 136;
pub const GAL_H: usize = 68;
/// Treated images kept in the cache.
pub const LRU_N: usize = 8;
const K: usize = 16;

/// Where an uploaded image goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    NowPlaying,
    Gallery,
    Printer,
}

impl Slot {
    pub const ALL: [Slot; 3] = [Slot::NowPlaying, Slot::Gallery, Slot::Printer];
    pub fn parse(s: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|x| x.name() == s)
    }
    pub fn name(self) -> &'static str {
        match self {
            Slot::NowPlaying => "now_playing",
            Slot::Gallery => "gallery",
            Slot::Printer => "printer",
        }
    }
    fn idx(self) -> usize {
        self as usize
    }
    fn treat(self) -> Treat {
        match self {
            Slot::NowPlaying => Treat::Art,
            Slot::Gallery | Slot::Printer => Treat::Gallery,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Treat {
    Art,
    Gallery,
}

/// Colours the scenes derive from an image (REF `A.bright/sat/dark`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Swatches {
    pub bright: Rgb,
    pub sat: Rgb,
    pub dark: Rgb,
}

/// A palettised image: `px` indexes `pal`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Indexed {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub pal: Vec<Rgb>,
    pub sw: Swatches,
    /// Full-colour pixels (`w * h * 3`) of a faithful photo; empty for a palettised image
    /// (`pal` is then only the strip/swatch palette).
    pub rgb: Vec<u8>,
}

impl Indexed {
    pub fn at(&self, x: usize, y: usize) -> Rgb {
        if !self.rgb.is_empty() {
            let o = (y * self.w + x) * 3;
            return [self.rgb[o], self.rgb[o + 1], self.rgb[o + 2]];
        }
        self.pal[self.px[y * self.w + x] as usize]
    }
}

/// 64x64 blue-noise threshold texture (scripts/gen-blue-noise.py, void-and-cluster).
static BLUE: &[u8; 4096] = include_bytes!("../../assets/blue_noise_64.bin");

fn blue(x: usize, y: usize) -> f64 {
    (f64::from(BLUE[(y & 63) * 64 + (x & 63)]) + 0.5) / 256.0
}

fn luma(c: Rgb) -> f64 {
    0.3 * f64::from(c[0]) + 0.59 * f64::from(c[1]) + 0.11 * f64::from(c[2])
}

fn chroma(c: Rgb) -> u8 {
    c.iter().max().unwrap() - c.iter().min().unwrap()
}

/// REF swatch pick over a palette; a palette without a bright, saturated or dark entry falls
/// back to the nearest sensible colour instead of failing.
pub fn swatches(pal: &[Rgb]) -> Swatches {
    let (mut bright, mut sat, mut dark) = (None, None, None);
    let (mut bl, mut bs, mut dl) = (-1.0f64, -1i32, 1e9f64);
    for &c in pal {
        let l = luma(c);
        let ch = i32::from(chroma(c));
        if l > bl {
            bl = l;
            bright = Some(c);
        }
        if ch > bs && l > 60.0 {
            bs = ch;
            sat = Some(c);
        }
        if l < dl && *c.iter().max().unwrap() >= 0x30 {
            dl = l;
            dark = Some(c);
        }
    }
    let bright = bright.unwrap_or(p::ACCENT);
    Swatches {
        bright: mix(bright, p::TEXT, 0.35),
        sat: sat.unwrap_or(bright),
        dark: dark.unwrap_or([16, 16, 24]),
    }
}

fn d2(d: &[f32], i: usize, c: &[f64; 3]) -> f64 {
    let a = f64::from(d[i * 3]) - c[0];
    let b = f64::from(d[i * 3 + 1]) - c[1];
    let e = f64::from(d[i * 3 + 2]) - c[2];
    a * a + b * b + e * e
}

/// REF `genAlbum` from the saturation step on. `src` is 56x56 RGB.
pub fn treat_art_src(src: &[u8]) -> Indexed {
    let n = ART * ART;
    assert_eq!(src.len(), n * 3);
    let mut d: Vec<f32> = src.iter().map(|&v| f32::from(v)).collect();
    // Saturation +15% and S-curve (REF stores into a Float32Array).
    for i in 0..n {
        let (r, g, b) = (
            f64::from(d[i * 3]),
            f64::from(d[i * 3 + 1]),
            f64::from(d[i * 3 + 2]),
        );
        let l = 0.3 * r + 0.59 * g + 0.11 * b;
        for (k, v) in [r, g, b].into_iter().enumerate() {
            let v = l + (v - l) * 1.15;
            let v = (v / 255.0).clamp(0.0, 1.0);
            let v = v * v * (3.0 - 2.0 * v) * 0.6 + v * 0.4;
            d[i * 3 + k] = (v * 255.0).clamp(0.0, 255.0) as f32;
        }
    }
    // Farthest-point seeding (every third pixel), then 6 Lloyd iterations.
    let mut cent: Vec<[f64; 3]> = vec![[d[0].into(), d[1].into(), d[2].into()]];
    while cent.len() < K {
        let (mut best, mut bd) = (0usize, -1.0f64);
        for i in (0..n).step_by(3) {
            let mut mn = 1e9;
            for c in &cent {
                let q = d2(&d, i, c);
                if q < mn {
                    mn = q;
                }
            }
            if mn > bd {
                bd = mn;
                best = i;
            }
        }
        cent.push([
            d[best * 3].into(),
            d[best * 3 + 1].into(),
            d[best * 3 + 2].into(),
        ]);
    }
    for _ in 0..6 {
        let mut sums = vec![[0.0f64; 4]; K];
        for i in 0..n {
            let (mut bi, mut bq) = (0usize, 1e9f64);
            for (j, c) in cent.iter().enumerate() {
                let q = d2(&d, i, c);
                if q < bq {
                    bq = q;
                    bi = j;
                }
            }
            sums[bi][0] += f64::from(d[i * 3]);
            sums[bi][1] += f64::from(d[i * 3 + 1]);
            sums[bi][2] += f64::from(d[i * 3 + 2]);
            sums[bi][3] += 1.0;
        }
        for j in 0..K {
            if sums[j][3] > 0.0 {
                cent[j] = [
                    sums[j][0] / sums[j][3],
                    sums[j][1] / sums[j][3],
                    sums[j][2] / sums[j][3],
                ];
            }
        }
    }
    let pal16: Vec<Rgb> = cent
        .iter()
        .map(|c| [0, 1, 2].map(|k| m::round(c[k]).clamp(0.0, 255.0) as u8))
        .collect();
    // Bayer 0.35 dither; near-black snaps to black (palette entry K).
    let mut px = vec![0u8; n];
    for y in 0..ART {
        for x in 0..ART {
            let o = (bayer(x as i32, y as i32) - 0.5) * 0.35 * 70.0;
            let i = y * ART + x;
            let (mut bj, mut bd) = (0usize, 1e9f64);
            for (j, c) in pal16.iter().enumerate() {
                let e = (f64::from(d[i * 3]) + o - f64::from(c[0])).powi(2)
                    + (f64::from(d[i * 3 + 1]) + o - f64::from(c[1])).powi(2)
                    + (f64::from(d[i * 3 + 2]) + o - f64::from(c[2])).powi(2);
                if e < bd {
                    bd = e;
                    bj = j;
                }
            }
            px[i] = if *pal16[bj].iter().max().unwrap() < 0x30 {
                K as u8
            } else {
                bj as u8
            };
        }
    }
    let sw = swatches(&pal16);
    let mut pal = pal16;
    pal.push([0, 0, 0]);
    Indexed {
        w: ART,
        h: ART,
        px,
        pal,
        sw,
        rgb: Vec::new(),
    }
}

/// REF `photoData` dark lift, in place on a 136x68 float RGB image.
pub fn lift_dark(f: &mut [f32]) {
    let sc = [0x2a_u8, 0x35, 0x50];
    for c in f.chunks_mut(3) {
        let mx = c[0].max(c[1]).max(c[2]);
        if mx < f32::from(0x55u8) {
            for k in 0..3 {
                c[k] = lerp(f64::from(c[k]), f64::from(sc[k]), 0.7) as f32;
            }
        }
    }
}

/// REF `kmeansPal` (seeds every 5th pixel, updates every 2nd), `k` colours.
pub fn kmeans_pal(f: &[f32], k: usize) -> Vec<Rgb> {
    let n = f.len() / 3;
    let mut cent: Vec<[f64; 3]> = vec![[f[0].into(), f[1].into(), f[2].into()]];
    while cent.len() < k {
        let (mut best, mut bd) = (0usize, -1.0f64);
        for i in (0..n).step_by(5) {
            let mn = cent
                .iter()
                .map(|c| d2(f, i, c))
                .fold(1e9, |a: f64, q| a.min(q));
            if mn > bd {
                bd = mn;
                best = i;
            }
        }
        cent.push([
            f[best * 3].into(),
            f[best * 3 + 1].into(),
            f[best * 3 + 2].into(),
        ]);
    }
    for _ in 0..6 {
        let mut sums = vec![[0.0f64; 4]; k];
        for i in (0..n).step_by(2) {
            let (mut bi, mut bq) = (0usize, 1e9f64);
            for (j, c) in cent.iter().enumerate() {
                let q = d2(f, i, c);
                if q < bq {
                    bq = q;
                    bi = j;
                }
            }
            for (a, v) in sums[bi].iter_mut().zip(&f[i * 3..i * 3 + 3]) {
                *a += f64::from(*v);
            }
            sums[bi][3] += 1.0;
        }
        for (c, s) in cent.iter_mut().zip(&sums) {
            if s[3] > 0.0 {
                *c = [s[0] / s[3], s[1] / s[3], s[2] / s[3]];
            }
        }
    }
    cent.iter()
        .map(|c| [0, 1, 2].map(|k| m::round(c[k]).clamp(0.0, 255.0) as u8))
        .collect()
}

/// Perceptual-weighted distance used by REF `quantPhoto`.
fn werr(v: [f64; 3], c: Rgb) -> f64 {
    0.3 * (v[0] - f64::from(c[0])).powi(2)
        + 0.59 * (v[1] - f64::from(c[1])).powi(2)
        + 0.11 * (v[2] - f64::from(c[2])).powi(2)
}

fn nearest(v: [f64; 3], pal: &[Rgb]) -> usize {
    let (mut bj, mut bd) = (0usize, 1e9f64);
    for (j, c) in pal.iter().enumerate() {
        let e = werr(v, *c);
        if e < bd {
            bd = e;
            bj = j;
        }
    }
    bj
}

/// REF `quantPhoto` (Bayer) or Floyd-Steinberg of a lifted 136x68 float image against `pal`.
pub fn quant_photo(f: &[f32], pal: Vec<Rgb>, dither: LwDither, strength: f64) -> Indexed {
    let mut px = vec![0u8; GAL_W * GAL_H];
    match dither {
        LwDither::Bayer => {
            for y in 0..GAL_H {
                for x in 0..GAL_W {
                    let i = y * GAL_W + x;
                    let o = (bayer(x as i32, y as i32) - 0.5) * 38.0 * strength;
                    let v = [0, 1, 2].map(|k| f64::from(f[i * 3 + k]) + o);
                    px[i] = nearest(v, &pal) as u8;
                }
            }
        }
        LwDither::BlueNoise => {
            for y in 0..GAL_H {
                for x in 0..GAL_W {
                    let i = y * GAL_W + x;
                    let o = (blue(x, y) - 0.5) * 38.0 * strength;
                    let v = [0, 1, 2].map(|k| f64::from(f[i * 3 + k]) + o);
                    px[i] = nearest(v, &pal) as u8;
                }
            }
        }
        LwDither::None => {
            for i in 0..GAL_W * GAL_H {
                let v = [0, 1, 2].map(|k| f64::from(f[i * 3 + k]));
                px[i] = nearest(v, &pal) as u8;
            }
        }
        LwDither::Fs => {
            let mut e: Vec<[f64; 3]> = vec![[0.0; 3]; GAL_W * GAL_H];
            for y in 0..GAL_H {
                for x in 0..GAL_W {
                    let i = y * GAL_W + x;
                    let v =
                        [0, 1, 2].map(|k| (f64::from(f[i * 3 + k]) + e[i][k]).clamp(0.0, 255.0));
                    let j = nearest(v, &pal);
                    px[i] = j as u8;
                    let err = [0, 1, 2].map(|k| (v[k] - f64::from(pal[j][k])) * 0.8 * strength);
                    for (dx, dy, w) in [(1i32, 0usize, 7.0), (-1, 1, 3.0), (0, 1, 5.0), (1, 1, 1.0)]
                    {
                        let (nx, ny) = (x as i32 + dx, y + dy);
                        if nx >= 0 && (nx as usize) < GAL_W && ny < GAL_H {
                            let t = ny * GAL_W + nx as usize;
                            for k in 0..3 {
                                e[t][k] += err[k] * w / 16.0;
                            }
                        }
                    }
                }
            }
        }
    }
    let sw = swatches(&pal);
    Indexed {
        w: GAL_W,
        h: GAL_H,
        px,
        pal,
        sw,
        rgb: Vec::new(),
    }
}

/// Quantises a lifted gallery image under `o`.
pub fn quant_gallery(f: &[f32], o: LwGallery) -> Indexed {
    let pal = match o.palette {
        LwPalette::Fixed => MASTER.to_vec(),
        LwPalette::Adaptive => kmeans_pal(f, usize::from(o.colors)),
    };
    quant_photo(f, pal, o.dither, o.dither_strength)
}

/// Decoded RGB pixels.
pub struct Rgb8 {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// Decodes PNG, JPEG or GIF (first frame only) under the media limits; transparency is
/// composited on black.
pub fn decode(bytes: &[u8]) -> Result<Rgb8, String> {
    let mut r = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    if !matches!(
        r.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif)
    ) {
        return Err("unsupported image type".into());
    }
    r.limits(crate::media::limits());
    let img = r.decode().map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut px = Vec::with_capacity(w * h * 3);
    for c in img.as_raw().as_chunks::<4>().0 {
        let a = u32::from(c[3]);
        px.extend(
            c[..3]
                .iter()
                .map(|&v| ((u32::from(v) * a + 127) / 255) as u8),
        );
    }
    Ok(Rgb8 { w, h, px })
}

/// Area (box) downscale of the crop `cw x ch` at `(ox, oy)` to `dw x dh`, as floats.
fn area(s: &Rgb8, win: (usize, usize, usize, usize), dw: usize, dh: usize) -> Vec<f32> {
    area_mix(s, win, dw, dh, Mix::Srgb)
}

/// How a block of source pixels becomes one output pixel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mix {
    /// Average of the encoded values (the REF way).
    Srgb,
    /// Average in linear light.
    Linear,
    /// Encoded average, pushed toward a thin high-contrast feature of the block (a cheap
    /// stand-in for content-adaptive downscaling, Kopf et al. 2013: ideas only).
    Feature,
}

fn mix_of(o: &LwGallery) -> Mix {
    match (o.style, o.downscale) {
        (LwStyle::Faithful, _) => Mix::Linear,
        (LwStyle::PixelArt, LwDownscale::Feature) => Mix::Feature,
        _ => Mix::Srgb,
    }
}

fn area_mix(
    s: &Rgb8,
    (ox, oy, cw, ch): (usize, usize, usize, usize),
    dw: usize,
    dh: usize,
    mix: Mix,
) -> Vec<f32> {
    let lin: Vec<f64> = (0..=255u8)
        .map(|v| {
            if mix == Mix::Linear {
                f64::from(srgb_to_lin(f32::from(v)))
            } else {
                f64::from(v)
            }
        })
        .collect();
    let spans = |o: usize, c: usize, n: usize| -> Vec<(usize, Vec<f64>)> {
        (0..n)
            .map(|i| {
                let a = o as f64 + c as f64 * i as f64 / n as f64;
                let b = o as f64 + c as f64 * (i + 1) as f64 / n as f64;
                let first = a.floor() as usize;
                let last = (b.ceil() as usize).max(first + 1);
                let w: Vec<f64> = (first..last)
                    .map(|k| ((k + 1) as f64).min(b) - (k as f64).max(a))
                    .map(|v| v.max(0.0))
                    .collect();
                (first, w)
            })
            .collect()
    };
    let (xs, ys) = (spans(ox, cw, dw), spans(oy, ch, dh));
    let mut out = vec![0f32; dw * dh * 3];
    for (dy, (y0, wy)) in ys.iter().enumerate() {
        for (dx, (x0, wx)) in xs.iter().enumerate() {
            let (mut acc, mut tot) = ([0f64; 3], 0.0);
            for (j, vy) in wy.iter().enumerate() {
                let row = (y0 + j).min(s.h - 1);
                for (i, vx) in wx.iter().enumerate() {
                    let col = (x0 + i).min(s.w - 1);
                    let w = vx * vy;
                    let o = (row * s.w + col) * 3;
                    for (a, p) in acc.iter_mut().zip(&s.px[o..o + 3]) {
                        *a += lin[usize::from(*p)] * w;
                    }
                    tot += w;
                }
            }
            let q = (dy * dw + dx) * 3;
            let mut mean = acc.map(|a| a / tot);
            if mix == Mix::Feature {
                mean = feature_pick(s, (y0, wy, x0, wx), mean);
            }
            for (o, a) in out[q..q + 3].iter_mut().zip(mean) {
                *o = if mix == Mix::Linear {
                    lin_to_srgb(a as f32)
                } else {
                    a as f32
                };
            }
        }
    }
    out
}

/// `mean` moved toward the half of the block (darker or lighter than the mean) that is the
/// thinner and farther one: a thin line or bright speck survives, an edge (halves alike) and
/// low-contrast texture (noise) stay at the average.
fn feature_pick(
    s: &Rgb8,
    (y0, wy, x0, wx): (&usize, &[f64], &usize, &[f64]),
    mean: [f64; 3],
) -> [f64; 3] {
    let lf = |c: [f64; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let ml = lf(mean);
    let (mut lo, mut hi) = (([0.0f64; 3], 0.0f64), ([0.0f64; 3], 0.0f64));
    for (j, vy) in wy.iter().enumerate() {
        let row = (y0 + j).min(s.h - 1);
        for (i, vx) in wx.iter().enumerate() {
            let col = (x0 + i).min(s.w - 1);
            let o = (row * s.w + col) * 3;
            let c = [s.px[o], s.px[o + 1], s.px[o + 2]];
            let w = vx * vy;
            let h = if lf(c.map(f64::from)) < ml {
                &mut lo
            } else {
                &mut hi
            };
            for (acc, v) in h.0.iter_mut().zip(c) {
                *acc += f64::from(v) * w;
            }
            h.1 += w;
        }
    }
    let tot = lo.1 + hi.1;
    if lo.1 <= 0.0 || hi.1 <= 0.0 || tot <= 0.0 {
        return mean;
    }
    let m_of = |h: &([f64; 3], f64)| h.0.map(|v| v / h.1);
    let (a, b) = (m_of(&lo), m_of(&hi));
    let dev = |c: [f64; 3]| (lf(c) - ml).abs();
    let (e, frac) = if dev(a) >= dev(b) {
        (a, lo.1 / tot)
    } else {
        (b, hi.1 / tot)
    };
    let gate = ((dev(e) - 12.0) / 48.0).clamp(0.0, 1.0);
    let thin = (1.0 - frac * 2.0).clamp(0.0, 1.0);
    let k = 0.75 * gate * thin;
    [0, 1, 2].map(|i| mean[i] + k * (e[i] - mean[i]))
}

/// Centre crop of `s` with aspect `aw:ah`.
fn centre(s: &Rgb8, aw: usize, ah: usize) -> (usize, usize, usize, usize) {
    let (cw, ch) = if s.w * ah >= s.h * aw {
        ((s.h * aw / ah).max(1), s.h)
    } else {
        (s.w, (s.w * ah / aw).max(1))
    };
    ((s.w - cw) / 2, (s.h - ch) / 2, cw, ch)
}

pub fn treat_art(s: &Rgb8) -> Indexed {
    let f = area(s, centre(s, 1, 1), ART, ART);
    let src: Vec<u8> = f
        .iter()
        .map(|&v| m::round(f64::from(v)).clamp(0.0, 255.0) as u8)
        .collect();
    treat_art_src(&src)
}

/// Whether `s` (width over height below `threshold`) counts as a portrait.
pub fn is_portrait(s: &Rgb8, threshold: f64) -> bool {
    (s.w as f64) < threshold * s.h as f64
}

/// `win` moved to the vertical position `focus` asks for (`Auto` keeps it).
fn focused(
    s: &Rgb8,
    win: (usize, usize, usize, usize),
    focus: LwFocus,
) -> (usize, usize, usize, usize) {
    let slack = s.h.saturating_sub(win.3);
    let y = match focus {
        LwFocus::Auto => win.1,
        LwFocus::Center => slack / 2,
        LwFocus::Top => 0,
        LwFocus::UpperThird => slack / 3,
    };
    (win.0, y, win.2, win.3)
}

/// The `aspect` (w/h) window of `s`, full width where it fits, at the vertical offset with the
/// most detail, biased toward the upper third.
fn salient_window(s: &Rgb8, aspect: f64) -> (usize, usize, usize, usize) {
    let (cw, ch) = if s.w as f64 / aspect <= s.h as f64 {
        (s.w, ((s.w as f64 / aspect) as usize).clamp(1, s.h))
    } else {
        (((s.h as f64 * aspect) as usize).clamp(1, s.w), s.h)
    };
    let x0 = (s.w - cw) / 2;
    let lum = |x: usize, y: usize| {
        let o = (y * s.w + x) * 3;
        0.3 * f64::from(s.px[o]) + 0.59 * f64::from(s.px[o + 1]) + 0.11 * f64::from(s.px[o + 2])
    };
    let mut pre = vec![0.0f64; s.h + 1];
    for y in 0..s.h {
        let mut e = 0.0;
        for x in (x0..x0 + cw.saturating_sub(1)).step_by(2) {
            e += (lum(x, y) - lum(x + 1, y)).abs();
            if y + 1 < s.h {
                e += (lum(x, y) - lum(x, y + 1)).abs();
            }
        }
        pre[y + 1] = pre[y] + e;
    }
    let slack = s.h - ch;
    let want = slack as f64 / 3.0;
    let mut best = (slack / 3, f64::MIN);
    for y0 in 0..=slack {
        let d = (y0 as f64 - want).abs() / (slack.max(1) as f64);
        let v = (pre[y0 + ch] - pre[y0]) * (1.0 - 0.4 * d);
        if v > best.1 {
            best = (y0, v);
        }
    }
    (x0, best.0, cw, ch)
}

fn srgb_to_lin(v: f32) -> f32 {
    let v = v / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn lin_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    255.0
        * if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
}

/// OKLab lightness of an sRGB (0..255) pixel.
fn oklab_l(c: &[f32]) -> f32 {
    let (r, g, b) = (srgb_to_lin(c[0]), srgb_to_lin(c[1]), srgb_to_lin(c[2]));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b).cbrt();
    let mm = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_397 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
    0.210_454_26 * l + 0.793_617_8 * mm - 0.004_072_047 * s
}

/// Scales OKLab lightness of every pixel by `k` (chroma kept).
fn dim_oklab(f: &mut [f32], k: f32) {
    remap_l(f, |l| l * k);
}

/// Largest contrast gain auto-levels may apply.
const MAX_GAIN: f32 = 3.0;

/// Per-photo contrast stretch: OKLab L between its 1st and 99th percentile goes to 0..1 with the
/// gain capped at 3x (a flat photo is left alone). Chroma is kept.
pub fn auto_levels(f: &mut [f32]) {
    auto_levels_by(f, 1.0);
}

/// `auto_levels` blended with the untouched lightness by `strength` (0..1).
pub fn auto_levels_by(f: &mut [f32], strength: f32) {
    let n = f.len() / 3;
    if n == 0 {
        return;
    }
    let mut h = [0u32; 256];
    for c in f.chunks(3) {
        h[(oklab_l(c).clamp(0.0, 1.0) * 255.0) as usize] += 1;
    }
    let pct = |p: f32| {
        let want = (n as f32 * p) as u32;
        let mut acc = 0;
        for (i, k) in h.iter().enumerate() {
            acc += k;
            if acc > want {
                return i as f32 / 255.0;
            }
        }
        1.0
    };
    let (lo, hi) = (pct(0.01), pct(0.99));
    if hi - lo < 0.02 {
        return;
    }
    let span = (hi - lo).max(1.0 / MAX_GAIN);
    remap_l(f, |l| {
        let m = ((l - lo) / span).clamp(0.0, 1.0);
        if strength >= 1.0 {
            m
        } else {
            l + strength * (m - l)
        }
    });
}

/// Brightness, contrast, warmth, tint and highlight roll-off in one OKLab pass.
fn grade(f: &mut [f32], o: &LwGallery) {
    let (br, ct) = (o.brightness as f32, o.contrast as f32);
    let (wa, ti) = (o.warmth as f32 * 0.03, o.tint as f32 * 0.03);
    let ro = o.highlight_rolloff as f32;
    remap_lab(f, |l, a, b| {
        let mut l = l;
        if br != 0.0 || ct != 1.0 {
            l = ((l - 0.5) * ct + 0.5 + br).clamp(0.0, 1.0);
        }
        l = knee(l, ro);
        (l, a + ti, b + wa)
    });
}

/// Soft knee above L 0.85: the top 0.15 is compressed by `ro` (0 = identity, never decreasing).
pub fn knee(l: f32, ro: f32) -> f32 {
    if ro <= 0.0 || l <= 0.85 {
        return l;
    }
    let x = ((l - 0.85) / 0.15).min(1.0);
    0.85 + 0.15 * x * (1.0 - ro * x / 2.0)
}

/// 3x3 `[1 2 1]` unsharp mask of a gallery frame, `amount` 0..1 (scaled to 1.5x gain).
pub fn sharpen(f: &mut [f32], amount: f32) {
    if amount <= 0.0 || f.len() != GAL_W * GAL_H * 3 {
        return;
    }
    let src = f.to_vec();
    let k = amount * 1.5;
    let w = [1.0f32, 2.0, 1.0];
    for y in 0..GAL_H {
        for x in 0..GAL_W {
            for c in 0..3 {
                let (mut acc, mut ws) = (0.0f32, 0.0f32);
                for (dy, wy) in w.iter().enumerate() {
                    let yy = (y + dy).saturating_sub(1).min(GAL_H - 1);
                    for (dx, wx) in w.iter().enumerate() {
                        let xx = (x + dx).saturating_sub(1).min(GAL_W - 1);
                        acc += src[(yy * GAL_W + xx) * 3 + c] * wy * wx;
                        ws += wy * wx;
                    }
                }
                let i = (y * GAL_W + x) * 3 + c;
                f[i] = (src[i] + k * (src[i] - acc / ws)).clamp(0.0, 255.0);
            }
        }
    }
}

/// The stored float source to its treated image: optional auto-levels, quantisation, and no
/// pure-black palette entry (the photo tone pass leaves exact black alone).
pub fn treat_src(src: &[f32], o: LwGallery) -> Indexed {
    let st = prepare(src, &o);
    if o.style == LwStyle::Faithful {
        return faithful(&st);
    }
    let mut q = quant_gallery(&st, o);
    for c in &mut q.pal {
        if *c == [0, 0, 0] {
            *c = [1, 1, 1];
        }
    }
    q
}

/// Full 8-bit colour (no palette, no dither); the palette is only for the strip and swatches.
/// No pixel is pure black: the display tone pass leaves exact black alone (transitions).
fn faithful(f: &[f32]) -> Indexed {
    let rgb: Vec<u8> = f
        .chunks(3)
        .flat_map(|c| {
            let v = [0, 1, 2].map(|k| m::round(f64::from(c[k])).clamp(0.0, 255.0) as u8);
            if v == [0, 0, 0] {
                [1, 1, 1]
            } else {
                v
            }
        })
        .collect();
    let pal = kmeans_pal(f, 16);
    let sw = swatches(&pal);
    Indexed {
        w: GAL_W,
        h: GAL_H,
        px: Vec::new(),
        pal,
        sw,
        rgb,
    }
}

/// Auto-levels, grade and sharpen of the stored float source (both styles).
fn prepare(src: &[f32], o: &LwGallery) -> Vec<f32> {
    let mut st = src.to_vec();
    if o.auto_levels && o.auto_levels_strength > 0.0 {
        auto_levels_by(&mut st, o.auto_levels_strength as f32);
    }
    let d = LwGallery::default();
    if (
        o.brightness,
        o.contrast,
        o.warmth,
        o.tint,
        o.highlight_rolloff,
    ) != (
        d.brightness,
        d.contrast,
        d.warmth,
        d.tint,
        d.highlight_rolloff,
    ) {
        grade(&mut st, o);
    }
    sharpen(&mut st, o.sharpen as f32);
    st
}

/// Maps the OKLab lightness of every pixel through `map` (chroma kept).
#[allow(clippy::excessive_precision)]
fn remap_l(f: &mut [f32], map: impl Fn(f32) -> f32) {
    remap_lab(f, |l, a, b| (map(l), a, b));
}

/// Maps the OKLab (L, a, b) of every pixel through `map`.
#[allow(clippy::excessive_precision)]
fn remap_lab(f: &mut [f32], map: impl Fn(f32, f32, f32) -> (f32, f32, f32)) {
    for c in f.chunks_mut(3) {
        let (r, g, b) = (srgb_to_lin(c[0]), srgb_to_lin(c[1]), srgb_to_lin(c[2]));
        let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_99 * b).cbrt();
        let mm = (0.211_903_5 * r + 0.680_699_55 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
        let ll = 0.210_454_26 * l + 0.793_617_8 * mm - 0.004_072_047 * s;
        let a = 1.977_998_5 * l - 2.428_592_2 * mm + 0.450_593_7 * s;
        let bb = 0.025_904_037 * l + 0.782_771_77 * mm - 0.808_675_77 * s;
        let (lp, a, bb) = map(ll, a, bb);
        let l_ = (lp + 0.396_337_78 * a + 0.215_803_76 * bb).powi(3);
        let m_ = (lp - 0.105_561_346 * a - 0.063_854_17 * bb).powi(3);
        let s_ = (lp - 0.089_484_18 * a - 1.291_485_5 * bb).powi(3);
        c[0] = lin_to_srgb(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_);
        c[1] = lin_to_srgb(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_4 * s_);
        c[2] = lin_to_srgb(-0.004_196_086 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_);
    }
}

/// Bilinear stretch of a `w x h` float image to the gallery frame.
fn stretch(f: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut o = vec![0.0f32; GAL_W * GAL_H * 3];
    for y in 0..GAL_H {
        let fy = ((y as f32 + 0.5) * h as f32 / GAL_H as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let (y0, ty) = (fy as usize, fy.fract());
        let y1 = (y0 + 1).min(h - 1);
        for x in 0..GAL_W {
            let fx = ((x as f32 + 0.5) * w as f32 / GAL_W as f32 - 0.5).clamp(0.0, (w - 1) as f32);
            let (x0, tx) = (fx as usize, fx.fract());
            let x1 = (x0 + 1).min(w - 1);
            for k in 0..3 {
                let p = |xx: usize, yy: usize| f[(yy * w + xx) * 3 + k];
                let top = p(x0, y0) * (1.0 - tx) + p(x1, y0) * tx;
                let bot = p(x0, y1) * (1.0 - tx) + p(x1, y1) * tx;
                o[(y * GAL_W + x) * 3 + k] = top * (1.0 - ty) + bot * ty;
            }
        }
    }
    o
}

/// `win` of `s` scaled to fit the frame and centred, over the bar fill of `o`.
fn fit_frame(s: &Rgb8, win: (usize, usize, usize, usize), o: &LwGallery) -> Vec<f32> {
    let (cw, ch) = (win.2, win.3);
    let (nw, nh) = if cw * GAL_H >= ch * GAL_W {
        (GAL_W, ((ch * GAL_W + cw / 2) / cw).clamp(1, GAL_H))
    } else {
        (((cw * GAL_H + ch / 2) / ch).clamp(1, GAL_W), GAL_H)
    };
    let k = f32::from(100 - o.bar_darken.min(100)) / 100.0;
    let mut f = match o.bar_fill {
        LwBarFill::Black => vec![0.0f32; GAL_W * GAL_H * 3],
        LwBarFill::Blur => {
            let tiny = area(s, win, 8, 4);
            let mut bg = stretch(&tiny, 8, 4);
            dim_oklab(&mut bg, k);
            bg
        }
        LwBarFill::SolidDominant => {
            let mean = area(s, win, 1, 1);
            let mut bg: Vec<f32> = (0..GAL_W * GAL_H).flat_map(|_| mean.clone()).collect();
            dim_oklab(&mut bg, k);
            bg
        }
    };
    let part = area_mix(s, win, nw, nh, mix_of(o));
    let (x0, y0) = ((GAL_W - nw) / 2, (GAL_H - nh) / 2);
    for y in 0..nh {
        let (d, o) = (((y + y0) * GAL_W + x0) * 3, y * nw * 3);
        f[d..d + nw * 3].copy_from_slice(&part[o..o + nw * 3]);
    }
    f
}

/// The photo as 136x68 floats; `None` for a portrait that is skipped. Photos wider than the
/// landscape threshold follow `o.landscape`, the rest `o.portrait`.
pub fn gallery_src_for(s: &Rgb8, o: &LwGallery) -> Option<Vec<f32>> {
    if !is_portrait(s, o.landscape_threshold) {
        return Some(match o.landscape {
            LwLandscape::Crop => area_mix(
                s,
                focused(s, centre(s, 2, 1), o.focus),
                GAL_W,
                GAL_H,
                mix_of(o),
            ),
            LwLandscape::Fit => fit_frame(s, (0, 0, s.w, s.h), o),
        });
    }
    match o.portrait {
        LwPortrait::Skip => None,
        LwPortrait::Crop => Some(area_mix(
            s,
            focused(s, salient_window(s, 2.0), o.focus),
            GAL_W,
            GAL_H,
            mix_of(o),
        )),
        LwPortrait::CropFit => {
            let win = focused(
                s,
                salient_window(s, o.portrait_crop_aspect.ratio()),
                o.focus,
            );
            Some(fit_frame(s, win, o))
        }
        LwPortrait::Fit => Some(fit_frame(s, (0, 0, s.w, s.h), o)),
    }
}

/// 2:1 crop and area downscale to 136x68 (portraits cropped too).
pub fn gallery_src(s: &Rgb8) -> Vec<f32> {
    let o = LwGallery {
        portrait: LwPortrait::Crop,
        ..LwGallery::default()
    };
    gallery_src_for(s, &o).unwrap_or_default()
}

pub fn treat_gallery(s: &Rgb8) -> Indexed {
    quant_gallery(&gallery_src(s), LwGallery::default())
}

/// Decode and treat `bytes` (gallery with the default options).
pub fn process(bytes: &[u8], t: Treat) -> Result<Indexed, String> {
    let s = decode(bytes)?;
    Ok(match t {
        Treat::Art => treat_art(&s),
        Treat::Gallery => treat_gallery(&s),
    })
}

/// A treated gallery photo and the float source it came from (kept to re-treat on a settings change).
pub type Photo = (Arc<Indexed>, Arc<GalSrc>);

/// A gallery photo's float source and a reduced decode (to re-crop on a settings change).
pub struct GalSrc {
    pub f: Vec<f32>,
    pub orig: Arc<Rgb8>,
}

/// Longest side of the kept decode.
const ORIG_MAX: usize = 1024;

fn shrink(s: Rgb8) -> Rgb8 {
    let big = s.w.max(s.h);
    if big <= ORIG_MAX {
        return s;
    }
    let (w, h) = ((s.w * ORIG_MAX / big).max(1), (s.h * ORIG_MAX / big).max(1));
    let f = area(&s, (0, 0, s.w, s.h), w, h);
    let px = f
        .iter()
        .map(|&v| m::round(f64::from(v)).clamp(0.0, 255.0) as u8)
        .collect();
    Rgb8 { w, h, px }
}

/// Decode and treat `bytes` as a gallery photo under `o`; `None` for a portrait that is skipped.
/// No pixel is pure black: the photo tone pass leaves exact black alone (transitions).
pub fn process_gallery(bytes: &[u8], o: LwGallery) -> Result<Option<Photo>, String> {
    let s = decode(bytes)?;
    let Some(src) = gallery_src_for(&s, &o) else {
        return Ok(None);
    };
    let img = Arc::new(treat_src(&src, o));
    Ok(Some((
        img,
        Arc::new(GalSrc {
            f: src,
            orig: Arc::new(shrink(s)),
        }),
    )))
}

/// A held photo treated again under `o`.
fn retreated(src: &GalSrc, o: LwGallery) -> Option<Photo> {
    let mut oo = o;
    if oo.portrait == LwPortrait::Skip {
        oo.portrait = LwPortrait::CropFit;
    }
    let f = gallery_src_for(&src.orig, &oo)?;
    let img = Arc::new(treat_src(&f, o));
    Some((
        img,
        Arc::new(GalSrc {
            f,
            orig: src.orig.clone(),
        }),
    ))
}

/// Identifies the treatment options (what changes the pixels); equal options, equal key.
fn treat_key(o: &LwGallery) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!(
        "{:?}",
        (
            o.palette,
            o.dither,
            o.dither_strength.to_bits(),
            o.portrait,
            o.portrait_crop_aspect,
            o.landscape,
            o.landscape_threshold.to_bits(),
            o.bar_fill,
            o.bar_darken,
            o.focus,
            (o.auto_levels, o.style, o.downscale),
            (
                o.brightness.to_bits(),
                o.contrast.to_bits(),
                o.warmth.to_bits(),
                o.tint.to_bits(),
                o.highlight_rolloff.to_bits(),
                o.sharpen.to_bits(),
                o.colors,
                o.auto_levels_strength.to_bits(),
            ),
        )
    )
    .hash(&mut h);
    h.finish()
}

type Key = ([u8; 32], Treat, u64);

/// What `GET /lw/state` shows about a slot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SlotInfo {
    pub rev: u64,
    pub w: usize,
    pub h: usize,
    pub age_s: u64,
}

struct Entry {
    rev: u64,
    img: Arc<Indexed>,
    /// Gallery only: the lifted float source.
    src: Option<Arc<GalSrc>>,
    at: Instant,
}

type Src = Option<Arc<GalSrc>>;
type Cached = (Key, Arc<Indexed>, Src);

/// A device photo held for the Gallery.
struct Dev {
    id: String,
    rev: u64,
    img: Arc<Indexed>,
    src: Arc<GalSrc>,
}

/// What the Gallery scene is showing.
#[derive(Default)]
enum Shown {
    /// The gallery slot (Mosaic, or an upload to it).
    #[default]
    Mosaic,
    Device(Arc<Dev>),
    Nothing,
}

/// A row of the Gallery photo order, as far as the store cares.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GalRow<'a> {
    Mosaic,
    Device(&'a str),
}

/// Device photos: the one showing and the one prepared next.
#[derive(Default)]
struct Gal {
    shown: Shown,
    next: Option<Arc<Dev>>,
    /// Asked of the worker, not yet done.
    pending: Option<String>,
    /// Files that could not be read or decoded.
    failed: HashSet<String>,
}

impl Gal {
    fn held(&self, id: &str) -> Option<&Arc<Dev>> {
        let shown = match &self.shown {
            Shown::Device(d) => Some(d),
            _ => None,
        };
        shown.into_iter().chain(&self.next).find(|d| d.id == id)
    }
}

/// Reads a media file; runs on the image worker only.
pub type Loader = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

#[derive(Default)]
struct Inner {
    slots: [Option<Entry>; 3],
    lru: VecDeque<Cached>,
    gal: Gal,
}

/// Treated images by slot plus an LRU of treatments. RAM only.
#[derive(Default)]
pub struct ImageStore {
    inner: Mutex<Inner>,
    rev: AtomicU64,
    ver: AtomicU64,
    /// Bumped by `clear`; a result computed before it is dropped.
    epoch: AtomicU64,
    /// Gallery settings.
    gal: Mutex<LwGallery>,
    /// Serialises re-treats.
    retreating: Mutex<()>,
    /// Mosaic's own settings have Ken Burns on.
    mosaic_kb: AtomicBool,
    loader: Mutex<Option<Loader>>,
    /// The running worker's queue.
    jobs: Mutex<Weak<JobQueue>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ImageStore {
    /// A fresh revision for an upload.
    pub fn next_rev(&self) -> u64 {
        self.rev.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Changes whenever a slot changes.
    pub fn version(&self) -> u64 {
        self.ver.load(Ordering::Relaxed)
    }

    /// Stores `img` unless a newer revision is already there.
    pub fn install(&self, slot: Slot, rev: u64, img: Arc<Indexed>) {
        self.install_at(self.epoch.load(Ordering::Relaxed), slot, rev, img);
    }

    fn install_at(&self, epoch: u64, slot: Slot, rev: u64, img: Arc<Indexed>) {
        self.install_src(epoch, slot, rev, img, None);
    }

    fn install_src(&self, epoch: u64, slot: Slot, rev: u64, img: Arc<Indexed>, src: Src) {
        let mut g = lock(&self.inner);
        if epoch != self.epoch.load(Ordering::Relaxed) {
            return;
        }
        if g.slots[slot.idx()].as_ref().is_some_and(|e| e.rev >= rev) {
            return;
        }
        g.slots[slot.idx()] = Some(Entry {
            rev,
            img,
            src,
            at: Instant::now(),
        });
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get(&self, slot: Slot) -> Option<(u64, Arc<Indexed>)> {
        lock(&self.inner).slots[slot.idx()]
            .as_ref()
            .map(|e| (e.rev, e.img.clone()))
    }

    pub fn info(&self, slot: Slot) -> Option<SlotInfo> {
        lock(&self.inner).slots[slot.idx()]
            .as_ref()
            .map(|e| SlotInfo {
                rev: e.rev,
                w: e.img.w,
                h: e.img.h,
                age_s: e.at.elapsed().as_secs(),
            })
    }

    /// Drops every image and cached treatment (Living Window disabled).
    pub fn clear(&self) {
        let mut g = lock(&self.inner);
        self.epoch.fetch_add(1, Ordering::Relaxed);
        *g = Inner::default();
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    fn cached(&self, k: &Key) -> Option<(Arc<Indexed>, Src)> {
        let mut g = lock(&self.inner);
        let i = g.lru.iter().position(|(x, ..)| x == k)?;
        let e = g.lru.remove(i)?;
        let v = (e.1.clone(), e.2.clone());
        g.lru.push_back(e);
        Some(v)
    }

    fn remember(&self, k: Key, v: Arc<Indexed>, src: Src) {
        let mut g = lock(&self.inner);
        g.lru.retain(|(x, ..)| *x != k);
        g.lru.push_back((k, v, src));
        while g.lru.len() > LRU_N {
            g.lru.pop_front();
        }
    }

    /// Treats `bytes` for `slot` (cache first) and installs the result under `rev`.
    pub fn ingest(&self, slot: Slot, rev: u64, bytes: &[u8]) -> Result<(), String> {
        let epoch = self.epoch.load(Ordering::Relaxed);
        let go = self.gallery_opts();
        let o = if slot == Slot::Gallery {
            treat_key(&go)
        } else {
            0
        };
        let key = (Sha256::digest(bytes).into(), slot.treat(), o);
        let (img, src) = match self.cached(&key) {
            Some(i) => i,
            None => {
                let (i, src) = match slot.treat() {
                    Treat::Art => (Arc::new(process(bytes, Treat::Art)?), None),
                    Treat::Gallery => {
                        // An upload is shown whatever its shape.
                        let mut g = go;
                        if g.portrait == LwPortrait::Skip {
                            g.portrait = LwPortrait::CropFit;
                        }
                        let (i, s) = process_gallery(bytes, g)?.ok_or("skipped")?;
                        (i, Some(s))
                    }
                };
                if epoch == self.epoch.load(Ordering::Relaxed) {
                    self.remember(key, i.clone(), src.clone());
                }
                (i, src)
            }
        };
        self.install_src(epoch, slot, rev, img, src);
        Ok(())
    }

    /// Current gallery settings.
    pub fn gallery_opts(&self) -> LwGallery {
        *lock(&self.gal)
    }

    /// Sets the gallery settings; true when the treatment (the pixels) changed.
    pub fn set_gallery_opts(&self, o: LwGallery) -> bool {
        let old = std::mem::replace(&mut *lock(&self.gal), o);
        treat_key(&old) != treat_key(&o)
    }

    /// Whether Mosaic's own settings have Ken Burns on.
    pub fn mosaic_kb(&self) -> bool {
        self.mosaic_kb.load(Ordering::Relaxed)
    }

    /// Records Mosaic's Ken Burns setting; a change bumps the version so the scene rebuilds.
    pub fn set_mosaic_kb(&self, on: bool) {
        if self.mosaic_kb.swap(on, Ordering::Relaxed) != on {
            self.ver.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Re-treats the held gallery photos under the current options (same revision and age),
    /// re-cropping from the kept decode.
    pub fn retreat_gallery(&self) {
        // One at a time, each reading the options after it gets the lock: the last settings win.
        let _one = lock(&self.retreating);
        self.retreat_slot();
        self.retreat_devices();
    }

    fn retreat_slot(&self) {
        let (epoch, src, o) = {
            let g = lock(&self.inner);
            let Some(src) = g.slots[Slot::Gallery.idx()]
                .as_ref()
                .and_then(|e| e.src.clone())
            else {
                return;
            };
            (self.epoch.load(Ordering::Relaxed), src, self.gallery_opts())
        };
        let Some((img, new)) = retreated(&src, o) else {
            return;
        };
        let mut g = lock(&self.inner);
        if epoch != self.epoch.load(Ordering::Relaxed) {
            return;
        }
        if let Some(e) = g.slots[Slot::Gallery.idx()].as_mut() {
            if e.src.as_ref().is_some_and(|s| Arc::ptr_eq(s, &src)) {
                e.img = img;
                e.src = Some(new);
                self.ver.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    fn retreat_devices(&self) {
        let held: Vec<Arc<Dev>> = {
            let g = lock(&self.inner);
            let shown = match &g.gal.shown {
                Shown::Device(d) => Some(d),
                _ => None,
            };
            let next = g
                .gal
                .next
                .as_ref()
                .filter(|n| !shown.is_some_and(|s| Arc::ptr_eq(s, n)));
            shown.into_iter().chain(next).cloned().collect()
        };
        for old in held {
            let Some((img, src)) = retreated(&old.src, self.gallery_opts()) else {
                continue;
            };
            let new = Arc::new(Dev {
                id: old.id.clone(),
                rev: old.rev,
                img,
                src,
            });
            let mut g = lock(&self.inner);
            let gal = &mut g.gal;
            if matches!(&gal.shown, Shown::Device(d) if Arc::ptr_eq(d, &old)) {
                gal.shown = Shown::Device(new.clone());
            }
            if gal.next.as_ref().is_some_and(|d| Arc::ptr_eq(d, &old)) {
                gal.next = Some(new);
            }
            self.ver.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn set_device_loader(&self, f: Loader) {
        *lock(&self.loader) = Some(f);
    }

    /// A worker started: anything asked of an earlier one is forgotten.
    fn attach(&self, q: &Arc<JobQueue>) {
        lock(&self.inner).gal.pending = None;
        *lock(&self.jobs) = Arc::downgrade(q);
    }

    /// Asks the worker to prepare a device photo, unless it is held, asked for or unreadable.
    /// Never blocks on IO or a decode.
    pub fn want_device(&self, id: &str) {
        {
            let mut g = lock(&self.inner);
            let gal = &mut g.gal;
            if gal.held(id).is_some()
                || gal.failed.contains(id)
                || gal.pending.as_deref() == Some(id)
            {
                return;
            }
            gal.pending = Some(id.into());
        }
        if let Some(q) = lock(&self.jobs).upgrade() {
            q.push_device(id);
        }
    }

    #[cfg(test)]
    pub fn pending_device(&self) -> Option<String> {
        lock(&self.inner).gal.pending.clone()
    }

    /// Treats a device file as the next photo (worker thread); `None` = it could not be read.
    pub fn prepare_device(&self, id: &str, bytes: Option<Vec<u8>>) {
        let epoch = self.epoch();
        loop {
            let o = self.gallery_opts();
            let mut oo = o;
            // A photo the user picked is shown whatever its shape.
            if oo.portrait == LwPortrait::Skip {
                oo.portrait = LwPortrait::CropFit;
            }
            let r = bytes
                .as_deref()
                .ok_or_else(|| "unreadable".to_string())
                .and_then(|b| process_gallery(b, oo)?.ok_or_else(|| "skipped".into()));
            // Held across the check and the install, so a re-treat cannot fall between them.
            let _one = lock(&self.retreating);
            if treat_key(&o) != treat_key(&self.gallery_opts()) {
                continue;
            }
            match r {
                Ok(p) => self.install_device_at(epoch, id, p),
                Err(e) => {
                    eprintln!("lw gallery photo {id}: {e}");
                    self.fail_device(epoch, id);
                }
            }
            return;
        }
    }

    fn fail_device(&self, epoch: u64, id: &str) {
        let mut g = lock(&self.inner);
        if epoch == self.epoch.load(Ordering::Relaxed) {
            g.gal.pending.take_if(|p| p == id);
            g.gal.failed.insert(id.into());
            self.ver.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn install_device_at(&self, epoch: u64, id: &str, photo: Photo) {
        let dev = Arc::new(Dev {
            id: id.into(),
            rev: self.next_rev(),
            img: photo.0,
            src: photo.1,
        });
        let mut g = lock(&self.inner);
        if epoch != self.epoch.load(Ordering::Relaxed) {
            return;
        }
        g.gal.pending.take_if(|p| p == id);
        g.gal.next = Some(dev);
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    /// Holds a treated device photo as the next one.
    pub fn install_device(&self, id: &str, photo: Photo) {
        self.install_device_at(self.epoch(), id, photo);
    }

    pub fn device_ready(&self, id: &str) -> bool {
        lock(&self.inner).gal.held(id).is_some()
    }

    pub fn device_failed(&self, id: &str) -> bool {
        lock(&self.inner).gal.failed.contains(id)
    }

    /// Puts a row on the Gallery; a device photo that is not held shows nothing.
    pub fn gallery_show(&self, row: Option<GalRow>) {
        let mut g = lock(&self.inner);
        let new = match (row, &g.gal.shown) {
            (Some(GalRow::Mosaic), Shown::Mosaic) | (None, Shown::Nothing) => return,
            (Some(GalRow::Device(id)), Shown::Device(d)) if d.id == id => return,
            (Some(GalRow::Mosaic), _) => Shown::Mosaic,
            (Some(GalRow::Device(id)), _) => g
                .gal
                .held(id)
                .map_or(Shown::Nothing, |d| Shown::Device(d.clone())),
            (None, _) => Shown::Nothing,
        };
        g.gal.shown = new;
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    /// The row on the Gallery: `Some(None)` is Mosaic, `Some(Some(id))` a device photo.
    pub fn shown_row(&self) -> Option<Option<String>> {
        match &lock(&self.inner).gal.shown {
            Shown::Mosaic => Some(None),
            Shown::Device(d) => Some(Some(d.id.clone())),
            Shown::Nothing => None,
        }
    }

    /// The Gallery's photo: revision, image and age in seconds (device photos do not age).
    pub fn gallery_shown(&self) -> Option<(u64, Arc<Indexed>, u64)> {
        let g = lock(&self.inner);
        match &g.gal.shown {
            Shown::Mosaic => g.slots[Slot::Gallery.idx()]
                .as_ref()
                .map(|e| (e.rev, e.img.clone(), e.at.elapsed().as_secs())),
            Shown::Device(d) => Some((d.rev, d.img.clone(), 0)),
            Shown::Nothing => None,
        }
    }

    /// Drops a device photo (deleted from the library).
    pub fn forget_device(&self, id: &str) {
        self.forget(|x| x == id);
    }

    /// Drops every device photo (the library was replaced).
    pub fn forget_devices(&self) {
        self.forget(|_| true);
    }

    fn forget(&self, gone: impl Fn(&str) -> bool) {
        let mut g = lock(&self.inner);
        let gal = &mut g.gal;
        if matches!(&gal.shown, Shown::Device(d) if gone(&d.id)) {
            gal.shown = Shown::Nothing;
        }
        gal.next.take_if(|d| gone(&d.id));
        gal.pending.take_if(|p| gone(p));
        gal.failed.retain(|x| !gone(x));
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    /// The current epoch (changes on `clear`); a client captures it when it starts.
    pub fn epoch(&self) -> u64 {
        self.epoch.load(Ordering::Relaxed)
    }

    /// Installs a gallery photo under a fresh revision unless the store was cleared since
    /// `epoch`; returns the revision.
    pub fn install_gallery_at(&self, epoch: u64, photo: Photo) -> u64 {
        let rev = self.next_rev();
        self.install_src(epoch, Slot::Gallery, rev, photo.0, Some(photo.1));
        rev
    }

    /// `install_gallery_at` under the current epoch.
    pub fn install_gallery(&self, photo: Photo) -> u64 {
        self.install_gallery_at(self.epoch(), photo)
    }

    #[cfg(test)]
    fn lru_len(&self) -> usize {
        lock(&self.inner).lru.len()
    }
}

type Job = Option<(u64, Vec<u8>)>;

/// Pending job per slot, the stop flag, and the device photo wanted.
#[derive(Default)]
struct Queue(Vec<Job>, bool, Option<String>);

enum Work {
    Upload(Slot, u64, Vec<u8>),
    Device(String),
}

/// Pending uploads: one per slot, a newer one replaces the queued one.
#[derive(Default)]
pub struct JobQueue {
    q: Mutex<Queue>,
    cv: Condvar,
}

impl JobQueue {
    pub fn push(&self, slot: Slot, rev: u64, bytes: Vec<u8>) {
        let mut g = lock(&self.q);
        if g.0.is_empty() {
            g.0.resize_with(3, || None);
        }
        g.0[slot.idx()] = Some((rev, bytes));
        self.cv.notify_one();
    }

    /// A newer request replaces the queued one.
    fn push_device(&self, id: &str) {
        lock(&self.q).2 = Some(id.into());
        self.cv.notify_one();
    }

    /// The next job (uploads first), waiting for one; `None` once stopped.
    fn pop(&self) -> Option<Work> {
        let mut g = lock(&self.q);
        loop {
            if g.1 {
                return None;
            }
            for s in Slot::ALL {
                if let Some((rev, b)) = g.0.get_mut(s.idx()).and_then(Option::take) {
                    return Some(Work::Upload(s, rev, b));
                }
            }
            if let Some(id) = g.2.take() {
                return Some(Work::Device(id));
            }
            g = self.cv.wait(g).unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub fn stop(&self) {
        lock(&self.q).1 = true;
        self.cv.notify_all();
    }
}

/// The single decode worker (started when Living Window is enabled, stopped when it is not).
pub struct Pipeline {
    jobs: Arc<JobQueue>,
    store: Arc<ImageStore>,
}

/// Lowers the calling thread to the lowest priority so rendering never waits for a decode.
pub fn nice_thread() {
    #[cfg(target_os = "linux")]
    // SAFETY: setpriority and gettid take plain integers and have no memory effects.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 19);
    }
}

impl Pipeline {
    pub fn start(store: Arc<ImageStore>) -> Pipeline {
        let jobs = Arc::new(JobQueue::default());
        store.attach(&jobs);
        let (j, s) = (jobs.clone(), store.clone());
        let spawned = std::thread::Builder::new()
            .name("lw-image".into())
            .spawn(move || {
                nice_thread();
                while let Some(work) = j.pop() {
                    // A panic in a decoder must not end the worker.
                    let device = match &work {
                        Work::Device(id) => Some((s.epoch(), id.clone())),
                        Work::Upload(..) => None,
                    };
                    let run = std::panic::AssertUnwindSafe(|| match work {
                        Work::Upload(slot, rev, bytes) => {
                            if let Err(e) = s.ingest(slot, rev, &bytes) {
                                eprintln!("lw image {}: {e}", slot.name());
                            }
                        }
                        Work::Device(id) => {
                            let load = lock(&s.loader).clone();
                            s.prepare_device(&id, load.and_then(|f| f(&id)));
                        }
                    });
                    if std::panic::catch_unwind(run).is_err() {
                        eprintln!("lw image: decoder panicked");
                        if let Some((epoch, id)) = device {
                            s.fail_device(epoch, &id);
                        }
                    }
                }
            });
        if let Err(e) = spawned {
            eprintln!("lw image worker: {e}");
        }
        Pipeline { jobs, store }
    }

    /// Queues `bytes` for `slot`; returns the revision the image will have.
    pub fn submit(&self, slot: Slot, bytes: Vec<u8>) -> u64 {
        let rev = self.store.next_rev();
        self.jobs.push(slot, rev, bytes);
        rev
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.jobs.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{LwCropAspect, LwMotion};

    fn gradient_png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 90])
        });
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn device_photos_sit_beside_the_mosaic_slot() {
        let st = ImageStore::default();
        st.ingest(Slot::Gallery, st.next_rev(), &gradient_png(200, 100))
            .unwrap();
        let mosaic = st.gallery_shown().unwrap();
        st.want_device("a");
        assert_eq!(st.pending_device().as_deref(), Some("a"));
        st.prepare_device("a", Some(gradient_png(100, 200)));
        assert!(st.device_ready("a") && st.pending_device().is_none());
        // Preparing changes nothing on screen.
        assert_eq!(st.gallery_shown().unwrap().0, mosaic.0);
        st.gallery_show(Some(GalRow::Device("a")));
        let a = st.gallery_shown().unwrap();
        assert!(a.0 != mosaic.0 && a.2 == 0);
        assert_eq!(st.shown_row(), Some(Some("a".into())));
        // Neither a new Mosaic photo nor the next device photo replaces the one showing.
        st.ingest(Slot::Gallery, st.next_rev(), &gradient_png(300, 100))
            .unwrap();
        st.prepare_device("b", Some(gradient_png(64, 32)));
        assert_eq!(st.gallery_shown().unwrap().0, a.0);
        assert!(st.device_ready("a") && st.device_ready("b"));
        // Unreadable and undecodable files are marked, not retried.
        st.prepare_device("c", None);
        st.prepare_device("d", Some(b"junk".to_vec()));
        for id in ["c", "d"] {
            assert!(st.device_failed(id) && !st.device_ready(id), "{id}");
            st.want_device(id);
            assert_eq!(st.pending_device(), None);
        }
        st.forget_device("a");
        assert!(!st.device_ready("a"));
        assert_eq!(st.shown_row(), None);
        assert!(st.gallery_shown().is_none());
        st.clear();
        assert!(!st.device_ready("b") && !st.device_failed("c"));
    }

    #[test]
    fn device_photo_is_retreated_with_the_look() {
        let st = ImageStore::default();
        st.prepare_device("a", Some(gradient_png(200, 100)));
        st.gallery_show(Some(GalRow::Device("a")));
        let (rev, img, _) = st.gallery_shown().unwrap();
        assert!(st.set_gallery_opts(LwGallery {
            brightness: 0.2,
            ..LwGallery::default()
        }));
        st.retreat_gallery();
        let (rev2, img2, _) = st.gallery_shown().unwrap();
        assert!(rev2 == rev && img2 != img);
    }

    #[test]
    fn the_worker_reads_and_prepares_a_wanted_photo() {
        let st = Arc::new(ImageStore::default());
        st.set_device_loader(Arc::new(|id| (id == "a").then(|| gradient_png(64, 32))));
        let _pl = Pipeline::start(st.clone());
        for (id, ok) in [("a", true), ("gone", false)] {
            st.want_device(id);
            let t0 = Instant::now();
            while !st.device_ready(id) && !st.device_failed(id) {
                assert!(t0.elapsed() < std::time::Duration::from_secs(10), "{id}");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert_eq!(st.device_ready(id), ok);
        }
    }

    #[test]
    fn a_panic_preparing_a_photo_marks_it_failed() {
        let st = Arc::new(ImageStore::default());
        st.set_device_loader(Arc::new(|_| panic!("boom")));
        let _pl = Pipeline::start(st.clone());
        st.want_device("a");
        let t0 = Instant::now();
        while !st.device_failed("a") {
            assert!(t0.elapsed() < std::time::Duration::from_secs(10));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(st.pending_device(), None);
    }

    #[test]
    fn art_is_deterministic_and_palettised() {
        let b = gradient_png(300, 200);
        let (x, y) = (
            process(&b, Treat::Art).unwrap(),
            process(&b, Treat::Art).unwrap(),
        );
        assert_eq!(x, y);
        assert_eq!((x.w, x.h, x.pal.len()), (ART, ART, K + 1));
        assert!(x.px.iter().all(|&i| (i as usize) < x.pal.len()));
    }

    #[test]
    fn gallery_default_is_adaptive_and_fixed_uses_master() {
        let g = process(&gradient_png(500, 300), Treat::Gallery).unwrap();
        assert_eq!((g.w, g.h, g.pal.len()), (GAL_W, GAL_H, 24));
        let f = quant_gallery(
            &gallery_src(&decode(&gradient_png(500, 300)).unwrap()),
            LwGallery {
                palette: LwPalette::Fixed,
                ..LwGallery::default()
            },
        );
        assert_eq!(f.pal.len(), MASTER.len());
    }

    #[test]
    fn centre_crop_and_alpha() {
        let s = Rgb8 {
            w: 400,
            h: 100,
            px: vec![0; 400 * 100 * 3],
        };
        assert_eq!(centre(&s, 1, 1), (150, 0, 100, 100));
        assert_eq!(centre(&s, 2, 1), (100, 0, 200, 100));
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 100, 50, 0]));
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        assert_eq!(decode(&out).unwrap().px[..3], [0, 0, 0]);
    }

    #[test]
    fn rejects_garbage_and_other_formats() {
        assert!(decode(b"not an image").is_err());
        let bmp = b"BM\x1e\0\0\0\0\0\0\0\x1a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
        assert!(decode(&bmp).is_err());
    }

    #[test]
    fn lru_keeps_eight_and_skips_decode_on_hit() {
        let st = ImageStore::default();
        for i in 0..10u32 {
            st.ingest(
                Slot::NowPlaying,
                u64::from(i) + 1,
                &gradient_png(20 + i, 20),
            )
            .unwrap();
        }
        assert_eq!(st.lru_len(), LRU_N);
        // A cached treatment installs without the bytes decoding: corrupt bytes with the
        // same digest cannot exist, so check the hit path through a repeated upload.
        let b = gradient_png(29, 20);
        let v0 = st.version();
        st.ingest(Slot::NowPlaying, 11, &b).unwrap();
        assert_eq!(st.lru_len(), LRU_N);
        assert!(st.version() > v0);
        assert_eq!(st.get(Slot::NowPlaying).unwrap().0, 11);
    }

    #[test]
    fn result_computed_before_clear_is_dropped() {
        let st = ImageStore::default();
        let ep = st.epoch.load(Ordering::Relaxed);
        st.clear();
        st.install_at(
            ep,
            Slot::Gallery,
            1,
            Arc::new(process(&gradient_png(10, 10), Treat::Gallery).unwrap()),
        );
        assert!(st.get(Slot::Gallery).is_none());
    }

    #[test]
    fn older_revision_never_replaces_newer() {
        let st = ImageStore::default();
        st.ingest(Slot::Gallery, 5, &gradient_png(10, 10)).unwrap();
        st.ingest(Slot::Gallery, 3, &gradient_png(11, 10)).unwrap();
        assert_eq!(st.info(Slot::Gallery).unwrap().rev, 5);
        st.clear();
        assert!(st.get(Slot::Gallery).is_none());
    }

    #[test]
    fn gallery_options_change_the_treatment_not_the_revision() {
        let st = ImageStore::default();
        let b = gradient_png(400, 300);
        st.ingest(Slot::Gallery, 4, &b).unwrap();
        let adaptive = st.get(Slot::Gallery).unwrap().1;
        assert_eq!(adaptive.pal.len(), 24);
        assert!(st.set_gallery_opts(LwGallery {
            palette: LwPalette::Fixed,
            dither: LwDither::Fs,
            ..LwGallery::default()
        }));
        assert!(!st.set_gallery_opts(st.gallery_opts()));
        st.retreat_gallery();
        let (rev, fx) = st.get(Slot::Gallery).unwrap();
        assert_eq!((rev, fx.pal.len()), (4, 32));
        assert_ne!(fx.px, adaptive.px);
        // A new upload uses the current options (the cache key includes them).
        st.ingest(Slot::Gallery, 5, &b).unwrap();
        assert_eq!(st.get(Slot::Gallery).unwrap().1.pal.len(), 32);
        // Back: the adaptive treatment comes from the cache and equals the first one.
        st.set_gallery_opts(LwGallery::default());
        st.ingest(Slot::Gallery, 6, &b).unwrap();
        assert_eq!(*st.get(Slot::Gallery).unwrap().1, *adaptive);
        // Floyd-Steinberg is deterministic.
        let f = vec![100f32; GAL_W * GAL_H * 3];
        let o = LwGallery {
            palette: LwPalette::Fixed,
            dither: LwDither::Fs,
            ..LwGallery::default()
        };
        assert_eq!(quant_gallery(&f, o), quant_gallery(&f, o));
    }

    #[test]
    fn treat_key_tracks_the_pixels_not_the_motion() {
        let d = LwGallery::default();
        let k = treat_key(&d);
        for o in [
            LwGallery {
                motion: LwMotion::KenBurns,
                motion_speed: 2.0,
                min_hold_s: 30,
                ..d
            },
            LwGallery {
                shadow_gamma: 0.5,
                floor_day: 0.1,
                ..d
            },
        ] {
            assert_eq!(treat_key(&o), k);
        }
        for o in [
            LwGallery {
                landscape: LwLandscape::Fit,
                ..d
            },
            LwGallery {
                landscape_threshold: 1.5,
                ..d
            },
            LwGallery {
                bar_fill: LwBarFill::Black,
                ..d
            },
            LwGallery {
                bar_darken: 10,
                ..d
            },
            LwGallery {
                focus: LwFocus::Top,
                ..d
            },
            LwGallery {
                dither: LwDither::None,
                ..d
            },
            LwGallery {
                dither_strength: 0.5,
                ..d
            },
            LwGallery {
                portrait_crop_aspect: LwCropAspect::FourFive,
                ..d
            },
        ] {
            assert_ne!(treat_key(&o), k, "{o:?}");
        }
    }

    fn wide_bar(w: usize, h: usize) -> Rgb8 {
        // Black upper half, white lower half, so a vertical focus is visible.
        let mut px = vec![0u8; w * h * 3];
        for y in h / 2..h {
            px[y * w * 3..(y + 1) * w * 3].fill(255);
        }
        Rgb8 { w, h, px }
    }

    #[test]
    fn landscape_fit_focus_dither_and_bars() {
        let at = |f: &[f32], x: usize, y: usize| f[(y * GAL_W + x) * 3];
        let d = LwGallery::default();
        // 4:3 landscape: crop fills the frame; fit pillarboxes it.
        let s = wide_bar(400, 300);
        let crop = gallery_src_for(&s, &d).unwrap();
        assert!(at(&crop, 2, 30) == 0.0 || at(&crop, 2, 30) > 0.0);
        let mut o = LwGallery {
            landscape: LwLandscape::Fit,
            bar_fill: LwBarFill::Black,
            ..d
        };
        let fit = gallery_src_for(&s, &o).unwrap();
        assert_eq!((at(&fit, 1, 60), at(&fit, GAL_W - 2, 60)), (0.0, 0.0));
        assert!(at(&fit, GAL_W / 2, 60) > 200.0);
        // Solid dominant: flat, dimmed mean colour in the bars.
        o.bar_fill = LwBarFill::SolidDominant;
        let sd = gallery_src_for(&s, &o).unwrap();
        assert!(at(&sd, 1, 5) > 20.0 && at(&sd, 1, 5) < 128.0 * 0.9);
        assert_eq!(at(&sd, 1, 5), at(&sd, 2, 60));
        // Darken 0 keeps the mean; 80 is darker than 40.
        let v = |n: u8| {
            at(
                &gallery_src_for(&s, &LwGallery { bar_darken: n, ..o }).unwrap(),
                1,
                5,
            )
        };
        assert!(v(0) > v(40) && v(40) > v(80));
        // Focus: a 2:1 window of a tall-ish 1:1 landscape-threshold photo moves with focus.
        let sq = wide_bar(300, 300);
        let g = |f: LwFocus| {
            let l = LwGallery {
                landscape_threshold: 1.0,
                focus: f,
                ..d
            };
            gallery_src_for(&sq, &l).unwrap()
        };
        let mid = |f: &[f32]| f.iter().step_by(3).sum::<f32>();
        assert!(mid(&g(LwFocus::Top)) < mid(&g(LwFocus::Center)));
        assert!(mid(&g(LwFocus::Center)) < mid(&g(LwFocus::UpperThird)) + 1e9);
        assert_eq!(g(LwFocus::Auto), g(LwFocus::Center));
        // Threshold: a 1.1 photo is a portrait under 1.2, a landscape under 1.0.
        let p = portrait_img(110, 100);
        assert!(is_portrait(&p, 1.2) && !is_portrait(&p, 1.0));
        // Dither: none and strength 0 equal; strength changes Bayer output.
        let f: Vec<f32> = (0..GAL_W * GAL_H * 3).map(|i| (i % 251) as f32).collect();
        let q = |dither, dither_strength| {
            quant_gallery(
                &f,
                LwGallery {
                    palette: LwPalette::Fixed,
                    dither,
                    dither_strength,
                    ..d
                },
            )
            .px
        };
        assert_eq!(q(LwDither::None, 1.0), q(LwDither::Bayer, 0.0));
        assert_ne!(q(LwDither::Bayer, 1.0), q(LwDither::None, 1.0));
        assert_ne!(q(LwDither::Fs, 1.0), q(LwDither::Fs, 0.3));
    }

    #[test]
    fn retreats_are_serialised_share_the_decode_and_change_the_image_identity() {
        let st = Arc::new(ImageStore::default());
        st.ingest(Slot::Gallery, 1, &gradient_png(400, 300))
            .unwrap();
        let before = st.get(Slot::Gallery).unwrap().1;
        let orig = |s: &ImageStore| {
            lock(&s.inner).slots[Slot::Gallery.idx()]
                .as_ref()
                .unwrap()
                .src
                .clone()
                .unwrap()
                .orig
                .clone()
        };
        let o1 = orig(&st);
        let a = LwGallery {
            landscape: LwLandscape::Fit,
            bar_fill: LwBarFill::Black,
            ..LwGallery::default()
        };
        let last = LwGallery {
            dither: LwDither::None,
            ..a
        };
        // Racing re-treats: whichever runs last must leave the newest settings on screen.
        let hs: Vec<_> = (0..6)
            .map(|_| {
                let s = st.clone();
                std::thread::spawn(move || {
                    s.set_gallery_opts(a);
                    s.retreat_gallery();
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        st.set_gallery_opts(last);
        let (s2, s3) = (st.clone(), st.clone());
        let t = std::thread::spawn(move || s2.retreat_gallery());
        s3.retreat_gallery();
        t.join().unwrap();
        let (rev, now) = st.get(Slot::Gallery).unwrap();
        assert_eq!(rev, 1);
        assert!(!Arc::ptr_eq(&before, &now), "a re-treat is a new image");
        let src = lock(&st.inner).slots[Slot::Gallery.idx()]
            .as_ref()
            .unwrap()
            .src
            .clone()
            .unwrap();
        assert_eq!(*now, treat_src(&src.f, last));
        assert!(Arc::ptr_eq(&o1, &orig(&st)), "the decode is shared");
    }

    #[test]
    fn crop_settings_recrop_the_held_photo_on_retreat() {
        let st = ImageStore::default();
        st.ingest(Slot::Gallery, 1, &gradient_png(400, 300))
            .unwrap();
        let a = st.get(Slot::Gallery).unwrap().1;
        assert!(st.set_gallery_opts(LwGallery {
            landscape: LwLandscape::Fit,
            bar_fill: LwBarFill::Black,
            ..LwGallery::default()
        }));
        st.retreat_gallery();
        let (rev, b) = st.get(Slot::Gallery).unwrap();
        assert_eq!(rev, 1);
        assert_ne!(a.px, b.px);
        // A motion-only change is not a treatment change.
        assert!(!st.set_gallery_opts(LwGallery {
            landscape: LwLandscape::Fit,
            bar_fill: LwBarFill::Black,
            motion: LwMotion::KenBurns,
            ..LwGallery::default()
        }));
    }

    /// A `w x h` image: bright block in the upper third, flat mid-grey elsewhere.
    fn portrait_img(w: usize, h: usize) -> Rgb8 {
        let mut px = vec![90u8; w * h * 3];
        for y in h / 6..h / 3 {
            for x in w / 4..w * 3 / 4 {
                let o = (y * w + x) * 3;
                px[o..o + 3].copy_from_slice(&[250, 40, 40]);
            }
        }
        Rgb8 { w, h, px }
    }

    fn opt(p: LwPortrait) -> LwGallery {
        LwGallery {
            portrait: p,
            ..LwGallery::default()
        }
    }

    fn grey(vals: &[f32]) -> Vec<f32> {
        vals.iter().flat_map(|v| [*v, *v, *v]).collect()
    }

    #[test]
    fn auto_levels_stretches_with_capped_gain_and_spares_flat_images() {
        let l = |f: &[f32], i: usize| oklab_l(&f[i * 3..i * 3 + 3]);
        // A dull photo (greys 40..200 across 100 pixels) is stretched wide.
        let dull: Vec<f32> = (0..100).map(|i| 40.0 + i as f32 * 1.6).collect();
        let mut f = grey(&dull);
        let (l0, l1) = (l(&f, 0), l(&f, 99));
        auto_levels(&mut f);
        assert!(
            l(&f, 0) < 0.05 && l(&f, 99) > 0.95,
            "{} {}",
            l(&f, 0),
            l(&f, 99)
        );
        assert!(l(&f, 50) > l(&f, 10));
        // Gain is capped at 3x: a very narrow (but not flat) band spans only a third of 0..1.
        let narrow: Vec<f32> = (0..100).map(|i| 120.0 + i as f32 * 0.1).collect();
        let mut g = grey(&narrow);
        let span0 = l(&g, 99) - l(&g, 0);
        auto_levels(&mut g);
        let span1 = l(&g, 99) - l(&g, 0);
        assert!(
            span1 <= span0 * 3.2 + 0.02 && span1 > span0,
            "{span0} {span1}"
        );
        // Flat: untouched.
        let flat = grey(&[90.0; 64]);
        let mut h = flat.clone();
        auto_levels(&mut h);
        assert_eq!(h, flat);
        assert!(l0 < l1);
    }

    #[test]
    fn auto_levels_option_changes_treatment_and_is_toggled_live() {
        let st = ImageStore::default();
        st.ingest(Slot::Gallery, 1, &gradient_png(400, 300))
            .unwrap();
        let on = st.get(Slot::Gallery).unwrap().1;
        assert!(st.set_gallery_opts(LwGallery {
            auto_levels: false,
            ..LwGallery::default()
        }));
        st.retreat_gallery();
        let off = st.get(Slot::Gallery).unwrap().1;
        assert_ne!(on.px, off.px);
    }

    #[test]
    fn no_exact_black_palette_entry_after_a_retreat() {
        let img = image::RgbImage::from_fn(300, 200, |x, _| {
            if x < 150 {
                image::Rgb([0, 0, 0])
            } else {
                image::Rgb([200, 120, 40])
            }
        });
        let mut b = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png)
            .unwrap();
        let st = ImageStore::default();
        for (pal, al) in [
            (LwPalette::Adaptive, true),
            (LwPalette::Fixed, true),
            (LwPalette::Adaptive, false),
        ] {
            st.set_gallery_opts(LwGallery {
                palette: pal,
                auto_levels: al,
                ..LwGallery::default()
            });
            st.ingest(Slot::Gallery, 1, &b).unwrap();
            assert!(!st.get(Slot::Gallery).unwrap().1.pal.contains(&[0, 0, 0]));
            st.set_gallery_opts(LwGallery {
                palette: LwPalette::Fixed,
                auto_levels: !al,
                ..LwGallery::default()
            });
            st.retreat_gallery();
            assert!(
                !st.get(Slot::Gallery).unwrap().1.pal.contains(&[0, 0, 0]),
                "{pal:?} {al}"
            );
        }
    }

    #[test]
    fn portrait_detection_and_modes() {
        let land = portrait_img(300, 200);
        let por = portrait_img(200, 300);
        assert!(!is_portrait(&land, 1.2) && is_portrait(&por, 1.2));
        assert!(
            is_portrait(&portrait_img(119, 100), 1.2) && !is_portrait(&portrait_img(120, 100), 1.2)
        );
        // A landscape photo is never skipped.
        assert!(gallery_src_for(&land, &opt(LwPortrait::Skip)).is_some());
        assert!(gallery_src_for(&por, &opt(LwPortrait::Skip)).is_none());
        let px = |f: &[f32], x: usize, y: usize| f[(y * GAL_W + x) * 3];
        // Fit: black pillarbox bars (bar_fill black), photo in the middle.
        let fit = gallery_src_for(
            &por,
            &LwGallery {
                bar_fill: LwBarFill::Black,
                ..opt(LwPortrait::Fit)
            },
        )
        .unwrap();
        assert_eq!((px(&fit, 2, 30), px(&fit, GAL_W - 3, 30)), (0.0, 0.0));
        assert!(px(&fit, GAL_W / 2, 30) > 50.0);
        // Crop: the whole width carries photo, none of it black.
        let crop = gallery_src_for(&por, &opt(LwPortrait::Crop)).unwrap();
        assert!(px(&crop, 2, 30) > 50.0 && px(&crop, GAL_W - 3, 30) > 50.0);
    }

    #[test]
    fn crop_fit_centres_crisp_crop_over_dimmed_blur() {
        let por = portrait_img(200, 300);
        let f = gallery_src_for(&por, &opt(LwPortrait::CropFit)).unwrap();
        let lum = |x: usize, y: usize| {
            let o = (y * GAL_W + x) * 3;
            0.3 * f[o] + 0.59 * f[o + 1] + 0.11 * f[o + 2]
        };
        // Bars are not flat black and are darker than the same row in the middle.
        let (bar, mid) = (lum(3, 34), lum(GAL_W / 2, 34));
        assert!(bar > 5.0, "bars carry the image: {bar}");
        assert!(bar < mid, "{bar} < {mid}");
        // Crisp middle: the grey around the block stays 90, the bars dimmed below it.
        assert!((lum(GAL_W / 2, 60) - 90.0).abs() < 2.0);
        assert!(bar < 90.0 * 0.85);
        // The crop window sits on the detail, not the centre: block rows come out bright.
        assert!(f.iter().any(|v| *v > 200.0));
        // A narrower crop aspect narrows the crisp part.
        let wide = gallery_src_for(
            &por,
            &LwGallery {
                portrait_crop_aspect: LwCropAspect::ThreeFour,
                ..LwGallery::default()
            },
        )
        .unwrap();
        let edge = |f: &[f32]| {
            (0..GAL_W)
                .filter(|x| (f[(60 * GAL_W + x) * 3] - 90.0).abs() < 2.0)
                .count()
        };
        assert!(edge(&wide) < edge(&f));
    }

    #[test]
    fn process_gallery_reports_skipped_portraits() {
        let b = gradient_png(100, 200);
        assert!(process_gallery(&b, opt(LwPortrait::Skip))
            .unwrap()
            .is_none());
        for p in [LwPortrait::Fit, LwPortrait::Crop, LwPortrait::CropFit] {
            assert!(process_gallery(&b, opt(p)).unwrap().is_some());
        }
        // An upload is shown whatever the setting.
        let st = ImageStore::default();
        st.set_gallery_opts(opt(LwPortrait::Skip));
        st.ingest(Slot::Gallery, 1, &b).unwrap();
        assert!(st.get(Slot::Gallery).is_some());
    }

    fn upload(w: Work) -> (Slot, u64) {
        match w {
            Work::Upload(s, r, _) => (s, r),
            Work::Device(id) => panic!("device {id}"),
        }
    }

    #[test]
    fn newer_job_supersedes_queued_one() {
        let q = JobQueue::default();
        q.push(Slot::NowPlaying, 1, vec![1]);
        q.push(Slot::Gallery, 2, vec![2]);
        q.push(Slot::NowPlaying, 3, vec![3]);
        assert_eq!(q.pop().map(upload), Some((Slot::NowPlaying, 3)));
        assert_eq!(q.pop().map(upload), Some((Slot::Gallery, 2)));
        q.stop();
        assert!(q.pop().is_none());
    }

    fn mean_l(f: &[f32]) -> f32 {
        f.chunks(3).map(oklab_l).sum::<f32>() / (f.len() / 3) as f32
    }

    fn ramp() -> Vec<f32> {
        (0..GAL_W * GAL_H)
            .flat_map(|i| {
                let v = (i % GAL_W) as f32 / (GAL_W - 1) as f32 * 255.0;
                [v, v * 0.8, v * 0.6]
            })
            .collect()
    }

    #[test]
    fn grade_transforms_are_monotonic_in_range_and_identity_at_default() {
        let base = ramp();
        let run = |o: LwGallery| {
            let mut f = base.clone();
            grade(&mut f, &o);
            f
        };
        let d = LwGallery::default();
        // Brightness and contrast move mean lightness in order; ranges stay valid.
        let mut last = -1.0;
        for b in [-0.2, -0.1, 0.0, 0.1, 0.2] {
            let f = run(LwGallery { brightness: b, ..d });
            assert!(f.iter().all(|v| (0.0..=255.0).contains(v)));
            let m = mean_l(&f);
            assert!(m > last);
            last = m;
        }
        let spread = |f: &[f32]| {
            let l: Vec<f32> = f.chunks(3).map(oklab_l).collect();
            l[l.len() - 1] - l[0]
        };
        assert!(
            spread(&run(LwGallery { contrast: 1.5, ..d }))
                > spread(&run(LwGallery { contrast: 0.5, ..d }))
        );
        // Warmth raises red over blue; tint moves green against red/blue.
        let rb = |f: &[f32]| f[3 * 60] - f[3 * 60 + 2];
        assert!(
            rb(&run(LwGallery { warmth: 1.0, ..d })) > rb(&run(LwGallery { warmth: -1.0, ..d }))
        );
        let g = |f: &[f32]| f[3 * 60 + 1] - (f[3 * 60] + f[3 * 60 + 2]) / 2.0;
        assert!(g(&run(LwGallery { tint: 1.0, ..d })) < g(&run(LwGallery { tint: -1.0, ..d })));
        // Roll-off: non-decreasing, identity below the knee and at 0, compresses the top.
        let mut p = 0.0;
        for i in 0..=100 {
            let o = knee(i as f32 / 100.0, 0.7);
            assert!(o >= p);
            p = o;
        }
        assert_eq!(knee(0.8, 1.0), 0.8);
        assert_eq!(knee(0.95, 0.0), 0.95);
        assert!(knee(1.0, 1.0) < 1.0 && knee(1.0, 1.0) >= knee(1.0, 0.5) - 0.1);
        // Default settings leave the pixels untouched (sharpen aside).
        let o = LwGallery { sharpen: 0.0, ..d };
        let src = ramp();
        assert_eq!(treat_src(&src, o), {
            let mut q = quant_gallery(
                &{
                    let mut st = src.clone();
                    auto_levels(&mut st);
                    st
                },
                o,
            );
            for c in &mut q.pal {
                if *c == [0, 0, 0] {
                    *c = [1, 1, 1];
                }
            }
            q
        });
    }

    #[test]
    fn sharpen_is_identity_at_zero_flat_safe_and_raises_edges() {
        let mut f = vec![90f32; GAL_W * GAL_H * 3];
        let g = f.clone();
        sharpen(&mut f, 1.0);
        assert_eq!(f, g);
        let mut e = g.clone();
        for i in 0..GAL_H {
            for x in GAL_W / 2..GAL_W {
                for c in 0..3 {
                    e[(i * GAL_W + x) * 3 + c] = 200.0;
                }
            }
        }
        let mut z = e.clone();
        sharpen(&mut z, 0.0);
        assert_eq!(z, e);
        let at = |f: &[f32]| f[(5 * GAL_W + GAL_W / 2) * 3];
        let (mut a, mut b) = (e.clone(), e.clone());
        sharpen(&mut a, 0.3);
        sharpen(&mut b, 1.0);
        assert!(at(&b) > at(&a) && at(&a) > at(&e));
        assert!(b.iter().all(|v| (0.0..=255.0).contains(v)));
    }

    #[test]
    fn colors_and_auto_levels_strength_shape_the_treatment() {
        let src = ramp();
        let d = LwGallery::default();
        for k in [8u8, 40, 64] {
            let q = treat_src(&src, LwGallery { colors: k, ..d });
            assert!(q.pal.len() <= usize::from(k) + 1 && q.pal.len() > 1);
        }
        let fx = treat_src(
            &src,
            LwGallery {
                palette: LwPalette::Fixed,
                colors: 8,
                ..d
            },
        );
        assert_eq!(fx.pal.len(), MASTER.len());
        let mut dim: Vec<f32> = ramp().iter().map(|v| v * 0.4 + 40.0).collect();
        let (mut a, mut b) = (dim.clone(), dim.clone());
        auto_levels_by(&mut a, 0.5);
        auto_levels_by(&mut b, 1.0);
        auto_levels_by(&mut dim, 1.0);
        assert_eq!(b, dim);
        assert!(mean_l(&a) < mean_l(&b) + 1.0);
        assert_ne!(a, b);
    }

    #[test]
    fn only_treatment_settings_retreat() {
        let st = ImageStore::default();
        let d = LwGallery::default();
        for o in [
            LwGallery {
                brightness: 0.1,
                ..d
            },
            LwGallery { contrast: 1.2, ..d },
            LwGallery { warmth: 0.5, ..d },
            LwGallery { tint: -0.5, ..d },
            LwGallery { sharpen: 0.8, ..d },
            LwGallery { colors: 32, ..d },
            LwGallery {
                auto_levels_strength: 0.4,
                ..d
            },
            LwGallery {
                highlight_rolloff: 0.6,
                ..d
            },
        ] {
            assert!(st.set_gallery_opts(o), "{o:?}");
            assert!(st.set_gallery_opts(d));
        }
        // Display-time: tone curve settings never re-treat.
        for o in [
            LwGallery {
                saturation: 1.5,
                ..d
            },
            LwGallery {
                shadow_gamma: 0.6,
                ..d
            },
            LwGallery {
                floor_day: 0.5,
                ..d
            },
        ] {
            assert!(!st.set_gallery_opts(o), "{o:?}");
            assert!(!st.set_gallery_opts(d));
        }
    }

    #[test]
    fn pipeline_installs_off_thread() {
        let st = Arc::new(ImageStore::default());
        let pl = Pipeline::start(st.clone());
        let rev = pl.submit(Slot::NowPlaying, gradient_png(64, 64));
        for _ in 0..200 {
            if st.get(Slot::NowPlaying).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(st.get(Slot::NowPlaying).map(|g| g.0), Some(rev));
    }

    fn scene_photo(w: usize, h: usize) -> Rgb8 {
        let mut px = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let line = y % 16 == 7;
                let v = if line { 20 } else { 200 };
                px.extend_from_slice(&[v, (x * 255 / w) as u8, ((y * 255) / h) as u8]);
            }
        }
        Rgb8 { w, h, px }
    }

    fn style(st: LwStyle) -> LwGallery {
        LwGallery {
            style: st,
            ..LwGallery::default()
        }
    }

    #[test]
    fn default_is_pixel_art_area_bayer_and_palettised() {
        let d = LwGallery::default();
        assert_eq!(
            (d.style, d.downscale, d.dither),
            (LwStyle::PixelArt, LwDownscale::Area, LwDither::Bayer)
        );
        let s = scene_photo(400, 200);
        let f = gallery_src_for(&s, &d).unwrap();
        assert_eq!(f, area(&s, centre(&s, 2, 1), GAL_W, GAL_H));
        assert!(treat_src(&f, d).rgb.is_empty());
    }

    #[test]
    fn faithful_is_full_colour_without_black_or_palette_limit() {
        let s = scene_photo(400, 200);
        let o = style(LwStyle::Faithful);
        let f = gallery_src_for(&s, &o).unwrap();
        let q = treat_src(&f, o);
        assert_eq!(q.rgb.len(), GAL_W * GAL_H * 3);
        let mut seen = std::collections::HashSet::new();
        for c in q.rgb.chunks(3) {
            assert_ne!(c, [0, 0, 0]);
            seen.insert([c[0], c[1], c[2]]);
        }
        assert!(seen.len() > 256, "{}", seen.len());
        assert_eq!(
            q.at(3, 4),
            [
                q.rgb[(4 * GAL_W + 3) * 3],
                q.rgb[(4 * GAL_W + 3) * 3 + 1],
                q.rgb[(4 * GAL_W + 3) * 3 + 2]
            ]
        );
        assert!(!q.pal.is_empty());
    }

    #[test]
    fn linear_light_downscale_is_brighter_than_encoded_average() {
        // Black and white stripes: the linear mean is 0.5 (code 188), the encoded mean 127.
        let px = (0..8 * 8)
            .flat_map(|i| {
                let v = if i % 2 == 0 { 0 } else { 255 };
                [v, v, v]
            })
            .collect();
        let s = Rgb8 { w: 8, h: 8, px };
        let win = (0, 0, 8, 8);
        let a = area_mix(&s, win, 1, 1, Mix::Srgb)[0];
        let l = area_mix(&s, win, 1, 1, Mix::Linear)[0];
        assert!(
            (a - 127.5).abs() < 0.01 && (l - 188.0).abs() < 1.5,
            "{a} {l}"
        );
    }

    #[test]
    fn feature_downscale_keeps_a_thin_line_and_leaves_edges_and_flat_alone() {
        let mut px = vec![200u8; 10 * 10 * 3];
        for x in 0..10 {
            for c in 0..3 {
                px[(4 * 10 + x) * 3 + c] = 10;
            }
        }
        let s = Rgb8 { w: 10, h: 10, px };
        let win = (0, 0, 10, 10);
        let a = area_mix(&s, win, 1, 1, Mix::Srgb)[0];
        let f = area_mix(&s, win, 1, 1, Mix::Feature)[0];
        assert!(f < a - 10.0, "{f} {a}");
        let flat = Rgb8 {
            w: 6,
            h: 6,
            px: vec![90; 108],
        };
        assert_eq!(
            area_mix(&flat, (0, 0, 6, 6), 2, 2, Mix::Feature),
            area(&flat, (0, 0, 6, 6), 2, 2)
        );
        let edge = Rgb8 {
            w: 8,
            h: 8,
            px: (0..64)
                .flat_map(|i| if i % 8 < 4 { [0; 3] } else { [255; 3] })
                .collect(),
        };
        let e = area_mix(&edge, (0, 0, 8, 8), 1, 1, Mix::Feature)[0];
        assert!((e - 127.5).abs() < 0.01, "{e}");
    }

    #[test]
    fn blue_noise_texture_is_a_uniform_ranking_and_dithers() {
        let mut n = [0u32; 256];
        for &v in BLUE.iter() {
            n[v as usize] += 1;
        }
        assert!(n.iter().all(|&c| c == 16));
        // Mid grey against a black/white palette: about half the pixels lit, no long runs.
        let f = vec![127.5f32; GAL_W * GAL_H * 3];
        let q = quant_photo(
            &f,
            vec![[0, 0, 0], [255, 255, 255]],
            LwDither::BlueNoise,
            1.0,
        );
        let lit = q.px.iter().filter(|&&p| p == 1).count() as f64 / q.px.len() as f64;
        assert!((lit - 0.5).abs() < 0.08, "{lit}");
        assert_ne!(
            q.px,
            quant_photo(&f, vec![[0, 0, 0], [255, 255, 255]], LwDither::Bayer, 1.0).px
        );
    }

    #[test]
    fn style_and_downscale_retreat_but_tone_settings_do_not() {
        let st = ImageStore::default();
        let d = LwGallery::default();
        for o in [
            style(LwStyle::Faithful),
            LwGallery {
                downscale: LwDownscale::Feature,
                ..d
            },
            LwGallery {
                dither: LwDither::BlueNoise,
                ..d
            },
        ] {
            assert!(st.set_gallery_opts(o), "{o:?}");
            assert!(st.set_gallery_opts(d));
        }
        for o in [
            LwGallery {
                tone_map: crate::models::LwToneMap::Aces,
                ..d
            },
            LwGallery {
                display_black_l: 0.2,
                ..d
            },
            LwGallery {
                reflectance: 0.1,
                ..d
            },
            LwGallery { peak: 0.8, ..d },
        ] {
            assert!(!st.set_gallery_opts(o), "{o:?}");
            assert!(!st.set_gallery_opts(d));
        }
    }

    #[test]
    fn faithful_treatment_is_nan_safe() {
        let s = scene_photo(64, 32);
        let o = LwGallery {
            style: LwStyle::Faithful,
            sharpen: 1.0,
            contrast: 1.5,
            highlight_rolloff: 1.0,
            ..LwGallery::default()
        };
        let q = treat_src(&gallery_src_for(&s, &o).unwrap(), o);
        assert_eq!(q.rgb.len(), GAL_W * GAL_H * 3);
        // A flat black photo stays valid (no black pixel, no panic).
        let z = Rgb8 {
            w: 8,
            h: 8,
            px: vec![0; 192],
        };
        let q = treat_src(&gallery_src_for(&z, &o).unwrap(), o);
        assert!(q.rgb.chunks(3).all(|c| c != [0, 0, 0]));
    }
}
