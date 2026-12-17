//! Event primitives (REF L1148-1192, L2005-2016). Pixels drawn here pass behind the overlay:
//! inside the overlay zones they are dimmed to 50%.

use super::Act;
use crate::lw::events::EvQ;
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_r, Rand};
use std::f64::consts::TAU;

/// Overlay zones: CLK 0,0,62,18  TMP 100,0,28,10  CAP 0,54,52,10.
pub fn in_zone(x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && x < W as i32
        && y < H as i32
        && ((x < 62 && y < 18) || (x >= 100 && y < 10) || (x < 52 && y >= 54))
}

/// REF `ep`: event pixel (`a` = 1.0 where REF omits it).
pub fn ep(cv: &mut Canvas, x: f64, y: f64, col: Rgb, a: f64) {
    let (xi, yi) = (m::floor(x), m::floor(y));
    if xi < 0.0 || yi < 0.0 || xi >= W as f64 || yi >= H as f64 {
        return;
    }
    let a = if in_zone(xi as i32, yi as i32) {
        a * 0.5
    } else {
        a
    };
    cv.px(xi, yi, col, a);
}

pub fn er(cv: &mut Canvas, x: f64, y: f64, w: i32, h: i32, col: Rgb, a: f64) {
    for j in 0..h {
        for i in 0..w {
            ep(cv, x + i as f64, y + j as f64, col, a);
        }
    }
}

pub fn eline(cv: &mut Canvas, x0: f64, y0: f64, x1: f64, y1: f64, col: Rgb, a: f64) {
    let (mut x0, mut y0) = (m::round(x0) as i64, m::round(y0) as i64);
    let (x1, y1) = (m::round(x1) as i64, m::round(y1) as i64);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut e = dx + dy;
    let mut n = 0;
    loop {
        ep(cv, x0 as f64, y0 as f64, col, a);
        if (x0 == x1 && y0 == y1) || n > 300 {
            break;
        }
        n += 1;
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

pub fn edisc(cv: &mut Canvas, cx: f64, cy: f64, r: f64, col: Rgb, a: f64) {
    let rr = r * r + r * 0.6;
    let mut j = -r;
    while j <= r {
        let mut i = -r;
        while i <= r {
            if i * i + j * j <= rr {
                ep(cv, cx + i, cy + j, col, a);
            }
            i += 1.0;
        }
        j += 1.0;
    }
}

pub fn ehalo(cv: &mut Canvas, cx: f64, cy: f64, r: f64, col: Rgb, a: f64) {
    let (rx, ry) = (m::round(cx), m::round(cy));
    let mut j = -r;
    while j <= r {
        let mut i = -r;
        while i <= r {
            let d = m::sqrt(i * i + j * j);
            if d <= r {
                ep(cv, rx + i, ry + j, col, a * (1.0 - d / r));
            }
            i += 1.0;
        }
        j += 1.0;
    }
}

pub fn ering(cv: &mut Canvas, cx: f64, cy: f64, rx: f64, ry: f64, col: Rgb, a: f64) {
    let n = f64::max(8.0, m::ceil(rx * 4.0)) as i32;
    for i in 0..n {
        let an = i as f64 / n as f64 * TAU;
        ep(cv, cx + m::cos(an) * rx, cy + m::sin(an) * ry, col, a);
    }
}

/// REF `esp`: `.` and space are transparent; `pal` maps the other characters.
pub fn esp(
    cv: &mut Canvas,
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
                ep(cv, x + i as f64, y + j as f64, *col, a);
            }
        }
    }
}

pub fn ebird(cv: &mut Canvas, x: f64, y: f64, up: bool, col: Rgb, a: f64) {
    let d = if up { -1.0 } else { 1.0 };
    ep(cv, x - 2.0, y + d, col, a);
    ep(cv, x - 1.0, y, col, a);
    ep(cv, x, y, col, a);
    ep(cv, x + 1.0, y, col, a);
    ep(cv, x + 2.0, y + d, col, a);
}

/// Silhouette colour by time of day.
pub fn sil(q: &EvQ) -> Rgb {
    if q.day {
        hex("#2a3550")
    } else if q.dusk {
        hex("#3a2a58")
    } else {
        hex("#1c2448")
    }
}

pub fn smooth01(p: f64, a: f64, b: f64) -> f64 {
    let t = clamp((p - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Fade in over 0..a, out over b..1.
pub fn env(p: f64, a: f64, b: f64) -> f64 {
    smooth01(p, 0.0, a) * (1.0 - smooth01(p, b, 1.0))
}

#[derive(Clone, Copy, Debug)]
pub struct Boid {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub ph: f64,
}

/// REF `mkFlock` (draw order per boid: x, y, vx, vy, ph).
pub fn mk_flock(
    ev: &mut dyn Rand,
    n: usize,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    sp: f64,
) -> Vec<Boid> {
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        let bx = x + r_r(ev, -sp, sp);
        let by = y + r_r(ev, -sp * 0.5, sp * 0.5);
        let bvx = vx * r_r(ev, 0.85, 1.15);
        let bvy = vy + r_r(ev, -2.0, 2.0);
        let ph = r_r(ev, 0.0, 6.0);
        a.push(Boid {
            x: bx,
            y: by,
            vx: bvx,
            vy: bvy,
            ph,
        });
    }
    a
}

/// REF `stepFlock`: separation / alignment / cohesion.
pub fn step_flock(f: &mut [Boid], dt: f64, gx: f64, gy: f64, sp: f64) {
    let n = f.len();
    for i in 0..n {
        let b = f[i];
        let (mut cx, mut cy, mut ax, mut ay, mut sx, mut sy, mut mm) =
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for (j, o) in f.iter().enumerate() {
            if j == i {
                continue;
            }
            let (dx, dy) = (o.x - b.x, o.y - b.y);
            let d2 = dx * dx + dy * dy;
            if d2 < 1200.0 {
                cx += o.x;
                cy += o.y;
                ax += o.vx;
                ay += o.vy;
                mm += 1.0;
                if d2 < 12.0 {
                    sx -= dx / (d2 + 1.0);
                    sy -= dy / (d2 + 1.0);
                }
            }
        }
        let b = &mut f[i];
        if mm > 0.0 {
            b.vx += ((cx / mm - b.x) * 0.5 + (ax / mm - b.vx) * 1.5 + sx * 14.0) * dt;
            b.vy += ((cy / mm - b.y) * 0.5 + (ay / mm - b.vy) * 1.5 + sy * 14.0) * dt;
        }
        b.vx += (gx - b.vx) * dt * 0.9;
        b.vy += (gy - b.vy) * dt * 0.9;
        let v = m::sqrt(b.vx * b.vx + b.vy * b.vy);
        if v > sp {
            b.vx *= sp / v;
            b.vy *= sp / v;
        }
    }
    for b in f.iter_mut() {
        b.x += b.vx * dt;
        b.y += b.vy * dt;
    }
}

/// Shooting star state (`shootStart` writes it into the event).
#[derive(Clone, Copy, Debug, Default)]
pub struct Shoot {
    pub x0: f64,
    pub y0: f64,
    pub dx: f64,
    pub dy: f64,
}

pub fn shoot_start(ev: &mut dyn Rand) -> Shoot {
    let a = r_r(ev, 0.3, 0.7);
    let dr = if ev.u() < 0.5 { 1.0 } else { -1.0 };
    let x0 = r_r(ev, 34.0, 92.0);
    let y0 = r_r(ev, 3.0, 14.0);
    Shoot {
        x0,
        y0,
        dx: dr * m::cos(a),
        dy: m::sin(a),
    }
}

pub fn shoot_draw(cv: &mut Canvas, e: &Shoot, pr: f64, refl: bool, hy: f64) {
    let a = m::sin(std::f64::consts::PI * clamp(pr, 0.0, 1.0));
    let hx = e.x0 + e.dx * 62.0 * pr;
    let hyy = e.y0 + e.dy * 62.0 * pr;
    for i in 0..9 {
        let fi = i as f64;
        let tx = hx - e.dx * fi * 1.3;
        let ty = hyy - e.dy * fi * 1.3;
        let al = a * (1.0 - fi / 9.0);
        ep(
            cv,
            tx,
            ty,
            if i == 0 {
                hex("#ffffff")
            } else {
                hex("#c8d0ff")
            },
            al,
        );
        if refl {
            ep(cv, tx, hy + (hy - ty) * 0.8, hex("#c8d0ff"), al * 0.4);
        }
    }
}

/// REF `winBlink` for the first window `(x, y, lit)`.
pub fn win_blink(cv: &mut Canvas, pr: f64, w: (f64, f64, bool)) {
    let a = env(pr, 0.25, 0.75);
    er(
        cv,
        w.0,
        w.1,
        2,
        2,
        if w.2 { p::GLOW } else { hex("#17424f") },
        a,
    );
    if w.2 {
        ehalo(cv, w.0 + 1.0, w.1 + 1.0, 3.0, p::GLOW, 0.3 * a);
    }
}

pub fn wing_bird(cv: &mut Canvas, x: f64, y: f64, up: bool, col: Rgb, a: f64, w3: bool) {
    if w3 {
        let d = if up { -1.0 } else { 1.0 };
        ep(cv, x - 3.0, y + d, col, a);
        ep(cv, x + 3.0, y + d, col, a);
    }
    ebird(cv, x, y, up, col, a);
}

/// REF `dirOf`: draws one `rU`, sets `a.dir` to +1 or -1.
pub fn dir_of(a: &mut Act, ev: &mut dyn Rand) {
    a.dir = if ev.u() < 0.5 { 1.0 } else { -1.0 };
}

pub fn leg_flip(tt: f64, hz: f64) -> bool {
    (m::floor(tt * hz) as i64) % 2 == 0
}

/// REF `sunk(q, a, b)`.
pub fn sunk(q: &EvQ, a: Rgb, b: Rgb) -> Rgb {
    if q.day {
        a
    } else if q.dusk {
        mix(a, b, 0.5)
    } else {
        b
    }
}
