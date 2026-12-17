//! 128x64 framebuffer and raster primitives (REF L67-138, L343-386, L538).
//! Byte stores truncate where REF truncates (`|0`, `Uint8Array`) and round where REF rounds; do not unify.

use super::color::{clamp, grad, mix, Rgb};
use crate::lw::m;
use std::f64::consts::TAU;

pub const W: usize = 128;
pub const H: usize = 64;
pub const STRIPN: usize = 46;
pub const PITCH: usize = 5;

#[derive(Clone, Copy)]
pub struct Clip {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

pub struct Canvas {
    pub fb: Vec<u8>,
    pub clip: Clip,
}

const FULL: Clip = Clip {
    x0: 0.0,
    y0: 0.0,
    x1: W as f64,
    y1: H as f64,
};

pub const BAY: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

pub fn bayer(x: i32, y: i32) -> f64 {
    (BAY[(((y & 3) << 2) | (x & 3)) as usize] as f64 + 0.5) / 16.0
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

impl Canvas {
    pub fn new() -> Self {
        Canvas {
            fb: vec![0; W * H * 3],
            clip: FULL,
        }
    }
    pub fn clr(&mut self) {
        self.fb.fill(0);
    }
    pub fn set_clip(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.clip = Clip {
            x0: x.max(0.0),
            y0: y.max(0.0),
            x1: (x + w).min(W as f64),
            y1: (y + h).min(H as f64),
        };
    }
    pub fn no_clip(&mut self) {
        self.clip = FULL;
    }

    /// `a >= 1` writes the colour, `0 < a < 1` blends with `+0.5` then truncates.
    pub fn px(&mut self, x: f64, y: f64, c: Rgb, a: f64) {
        let (x, y) = (m::floor(x), m::floor(y));
        let k = self.clip;
        if x < k.x0 || x >= k.x1 || y < k.y0 || y >= k.y1 {
            return;
        }
        let i = (y as usize * W + x as usize) * 3;
        if a >= 1.0 {
            self.fb[i..i + 3].copy_from_slice(&c);
        } else if a > 0.0 {
            for (d, &cj) in self.fb[i..i + 3].iter_mut().zip(c.iter()) {
                let v = *d as f64;
                *d = (v + (cj as f64 - v) * a + 0.5) as i32 as u8;
            }
        }
    }
    pub fn getpx(&self, x: f64, y: f64) -> Rgb {
        let x = clamp(m::floor(x), 0.0, (W - 1) as f64) as usize;
        let y = clamp(m::floor(y), 0.0, (H - 1) as f64) as usize;
        let i = (y * W + x) * 3;
        [self.fb[i], self.fb[i + 1], self.fb[i + 2]]
    }
    /// Additive; the result truncates (no rounding).
    pub fn addpx(&mut self, x: f64, y: f64, c: Rgb, a: f64) {
        let (x, y) = (m::floor(x), m::floor(y));
        let k = self.clip;
        if x < k.x0 || x >= k.x1 || y < k.y0 || y >= k.y1 {
            return;
        }
        let i = (y as usize * W + x as usize) * 3;
        for (d, &cj) in self.fb[i..i + 3].iter_mut().zip(c.iter()) {
            *d = (255.0f64).min(*d as f64 + cj as f64 * a) as u8;
        }
    }
    pub fn rect(&mut self, x: f64, y: f64, w: i32, h: i32, c: Rgb, a: f64) {
        for j in 0..h {
            for i in 0..w {
                self.px(x + i as f64, y + j as f64, c, a);
            }
        }
    }
    pub fn hl(&mut self, x: f64, y: f64, w: i32, c: Rgb, a: f64) {
        for i in 0..w {
            self.px(x + i as f64, y, c, a);
        }
    }
    pub fn vl(&mut self, x: f64, y: f64, h: i32, c: Rgb, a: f64) {
        for j in 0..h {
            self.px(x, y + j as f64, c, a);
        }
    }
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Rgb, a: f64) {
        let (mut x0, mut y0) = (m::round(x0) as i64, m::round(y0) as i64);
        let (x1, y1) = (m::round(x1) as i64, m::round(y1) as i64);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut e = dx + dy;
        let mut n = 0;
        loop {
            self.px(x0 as f64, y0 as f64, c, a);
            if (x0 == x1 && y0 == y1) || {
                n += 1;
                n - 1 > 400
            } {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x0 += sx;
            }
            if e2 <= dx {
                e += dx;
                y0 += sy;
            }
        }
    }
    pub fn disc(&mut self, cx: f64, cy: f64, r: f64, c: Rgb, a: f64) {
        let rr = r * r + r * 0.6;
        let mut j = -r;
        while j <= r {
            let mut i = -r;
            while i <= r {
                if i * i + j * j <= rr {
                    self.px(cx + i, cy + j, c, a);
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
    /// `th == 0` means 1 (REF `th || 1`).
    pub fn ring(&mut self, cx: f64, cy: f64, r: f64, c: Rgb, a: f64, th: f64) {
        let th = if th == 0.0 { 1.0 } else { th };
        let (big_r, k) = (r + 0.5, m::ceil(r + 1.0));
        let lo = big_r - th;
        let mut j = -k;
        while j <= k {
            let mut i = -k;
            while i <= k {
                let d = m::sqrt(i * i + j * j);
                if d <= big_r && d > lo {
                    self.px(cx + i, cy + j, c, a);
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, cx: f64, cy: f64, r: f64, a0: f64, a1: f64, c: Rgb, a: f64, th: f64) {
        let th = if th == 0.0 { 1.0 } else { th };
        let (big_r, k) = (r + 0.5, m::ceil(r + 1.0));
        let (lo, span) = (big_r - th, a1 - a0);
        let mut j = -k;
        while j <= k {
            let mut i = -k;
            while i <= k {
                let d = m::sqrt(i * i + j * j);
                if d <= big_r && d > lo {
                    let ang = m::atan2(j, i);
                    let rel = ((ang - a0) % TAU + TAU) % TAU;
                    if rel <= span {
                        self.px(cx + i, cy + j, c, a);
                    }
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
    /// `.` and space are transparent; other chars are looked up in `pal`.
    pub fn sprite(
        &mut self,
        rows: &[&str],
        pal: &[(char, Rgb)],
        x: f64,
        y: f64,
        flip: bool,
        a: f64,
    ) {
        for (j, row) in rows.iter().enumerate() {
            let chars: Vec<char> = row.chars().collect();
            let n = chars.len();
            for i in 0..n {
                let ch = chars[if flip { n - 1 - i } else { i }];
                if ch == '.' || ch == ' ' {
                    continue;
                }
                if let Some((_, col)) = pal.iter().find(|(k, _)| *k == ch) {
                    self.px(x + i as f64, y + j as f64, *col, a);
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn vgrad(
        &mut self,
        x: f64,
        y: f64,
        w: i32,
        h: i32,
        stops: &[(f64, Rgb)],
        bands: usize,
        a: f64,
    ) {
        let cols: Vec<Rgb> = (0..bands)
            .map(|b| grad(stops, (b as f64 + 0.5) / bands as f64, None))
            .collect();
        for j in 0..h {
            let bi =
                ((bands - 1) as f64).min(m::floor(j as f64 / h as f64 * bands as f64)) as usize;
            for i in 0..w {
                self.px(x + i as f64, y + j as f64, cols[bi], a);
            }
        }
    }
    pub fn poly_fill(&mut self, pts: &[[f64; 2]], col: Rgb, a: f64) {
        let (mut min_y, mut max_y) = (999.0f64, -999.0f64);
        for p in pts {
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
        }
        let mut y = m::floor(min_y);
        while y <= m::ceil(max_y) {
            let yy = y + 0.5;
            let mut xs: Vec<f64> = Vec::new();
            for i in 0..pts.len() {
                let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
                if (p[1] <= yy && q[1] > yy) || (q[1] <= yy && p[1] > yy) {
                    xs.push(p[0] + (yy - p[1]) / (q[1] - p[1]) * (q[0] - p[0]));
                }
            }
            xs.sort_by(|m, n| m.total_cmp(n));
            let mut i = 0;
            while i + 1 < xs.len() {
                let mut x = m::round(xs[i]);
                while x < m::round(xs[i + 1]) {
                    self.px(x, y, col, a);
                    x += 1.0;
                }
                i += 2;
            }
            y += 1.0;
        }
    }
    /// prog 0..1: 16 -> 8 -> 4 -> 2 blocks.
    pub fn block_resolve(&mut self, prog: f64) {
        if prog >= 1.0 {
            return;
        }
        let b = if prog < 0.3 {
            16
        } else if prog < 0.55 {
            8
        } else if prog < 0.8 {
            4
        } else {
            2
        };
        for by in (0..H).step_by(b) {
            for bx in (0..W).step_by(b) {
                let (ye, xe) = (H.min(by + b), W.min(bx + b));
                let (mut r, mut g, mut bl, mut n) = (0f64, 0f64, 0f64, 0f64);
                for y in by..ye {
                    for x in bx..xe {
                        let k = (y * W + x) * 3;
                        r += self.fb[k] as f64;
                        g += self.fb[k + 1] as f64;
                        bl += self.fb[k + 2] as f64;
                        n += 1.0;
                    }
                }
                let v = [
                    m::round(r / n) as u8,
                    m::round(g / n) as u8,
                    m::round(bl / n) as u8,
                ];
                for y in by..ye {
                    for x in bx..xe {
                        let k = (y * W + x) * 3;
                        self.fb[k..k + 3].copy_from_slice(&v);
                    }
                }
            }
        }
    }
    pub fn dim_all(&mut self, k: f64) {
        for v in self.fb.iter_mut() {
            *v = (*v as f64 * k + 0.5) as i32 as u8;
        }
    }
    /// REF `renderTo`: run `f` with `buf` as the framebuffer.
    pub fn render_to(&mut self, buf: &mut Vec<u8>, f: impl FnOnce(&mut Canvas)) {
        std::mem::swap(&mut self.fb, buf);
        f(self);
        std::mem::swap(&mut self.fb, buf);
    }
    /// 4x4 Bayer dissolve from `a` to `b` into the framebuffer.
    pub fn dissolve(&mut self, a: &[u8], b: &[u8], p: f64) {
        for y in 0..H {
            for x in 0..W {
                let i = (y * W + x) * 3;
                let s = if p > bayer(x as i32, y as i32) { b } else { a };
                self.fb[i..i + 3].copy_from_slice(&s[i..i + 3]);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn moon_disc(
        &mut self,
        x: f64,
        y: f64,
        d: i32,
        ph: f64,
        col: Rgb,
        dark: Option<Rgb>,
        a: f64,
    ) {
        let rr = d as f64 / 2.0;
        let crater = [[0.3, -0.2], [-0.2, 0.35], [0.1, 0.1]];
        for j in 0..d {
            for i in 0..d {
                let dx = (i as f64 + 0.5 - rr) / rr;
                let dy = (j as f64 + 0.5 - rr) / rr;
                if dx * dx + dy * dy > 1.0 {
                    continue;
                }
                let xt = m::cos(TAU * ph) * m::sqrt(1.0 - dy * dy);
                let lit = if ph <= 0.5 { dx > xt } else { dx < -xt };
                if lit {
                    let mut cc = col;
                    if d >= 10 {
                        for q in crater {
                            if (dx - q[0]).abs() < 0.18 && (dy - q[1]).abs() < 0.18 {
                                cc = mix(col, [0xa0, 0x9a, 0x80], 0.45);
                            }
                        }
                    }
                    self.px(x + i as f64, y + j as f64, cc, a);
                } else if let Some(dk) = dark {
                    self.px(x + i as f64, y + j as f64, dk, a);
                }
            }
        }
    }
    /// Additive radial glow (REF L538).
    pub fn halo(&mut self, cx: f64, cy: f64, r: f64, col: Rgb, a: f64) {
        let mut j = -r;
        while j <= r {
            let mut i = -r;
            while i <= r {
                let d = m::sqrt(i * i + j * j);
                if d <= r {
                    self.addpx(cx + i, cy + j, col, a * (1.0 - d / r));
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
    /// Mean of rows y0..=y1 per strip cell.
    pub fn sample_rows(&self, y0: usize, y1: usize) -> Vec<Rgb> {
        (0..STRIPN)
            .map(|i| {
                let xa = i * W / STRIPN;
                let xb = (xa + 1).max((i + 1) * W / STRIPN);
                let (mut r, mut g, mut b, mut n) = (0f64, 0f64, 0f64, 0f64);
                for y in y0..=y1 {
                    for x in xa..xb {
                        let k = (y * W + x) * 3;
                        r += self.fb[k] as f64;
                        g += self.fb[k + 1] as f64;
                        b += self.fb[k + 2] as f64;
                        n += 1.0;
                    }
                }
                [
                    m::round(r / n) as u8,
                    m::round(g / n) as u8,
                    m::round(b / n) as u8,
                ]
            })
            .collect()
    }
}

pub fn strip_fill(f: impl Fn(usize, f64) -> Rgb) -> Vec<Rgb> {
    (0..STRIPN)
        .map(|i| f(i, i as f64 / (STRIPN - 1) as f64))
        .collect()
}

pub fn strip_color(c: Rgb, k: f64) -> Vec<Rgb> {
    strip_fill(|_, _| super::color::scl(c, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bayer_table() {
        assert_eq!(bayer(0, 0), 0.5 / 16.0);
        assert_eq!(bayer(1, 0), 8.5 / 16.0);
        assert_eq!(bayer(3, 3), 5.5 / 16.0);
        assert_eq!(bayer(4, 4), bayer(0, 0));
    }

    #[test]
    fn px_blend_truncates_and_clips() {
        let mut c = Canvas::new();
        c.px(1.7, 2.2, [200, 100, 50], 1.0);
        c.px(1.0, 2.0, [0, 0, 0], 0.5);
        assert_eq!(c.getpx(1.0, 2.0), [100, 50, 25]);
        c.set_clip(0.0, 0.0, 1.0, 1.0);
        c.px(5.0, 5.0, [9, 9, 9], 1.0);
        c.no_clip();
        assert_eq!(c.getpx(5.0, 5.0), [0, 0, 0]);
        c.addpx(0.0, 0.0, [10, 10, 10], 0.99);
        assert_eq!(c.getpx(0.0, 0.0), [9, 9, 9]);
    }

    #[test]
    fn line_and_strip() {
        let mut c = Canvas::new();
        c.line(0.0, 0.0, 5.0, 0.0, [1, 2, 3], 1.0);
        assert_eq!(c.getpx(5.0, 0.0), [1, 2, 3]);
        assert_eq!(c.sample_rows(0, 0).len(), STRIPN);
        assert_eq!(strip_color([100, 100, 100], 0.5)[0], [50, 50, 50]);
    }
}
