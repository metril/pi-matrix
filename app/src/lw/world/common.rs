//! Shared world helpers (REF L538-668 and L1264-1315). Worlds keep one `Wk` per instance (REF `c.st.wk`).
//! Random streams: `f.amb` is `Math.random` (`frac()`), the `ev` stream is `Rand::u()` (`r_r`/`r_i`/`r_p`).

use super::evfx::ep;
use super::skyline::{sky_at, CLOUDS};
use super::{Fx, WorldOpts, Wx};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, mix_lab, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_r, Rand};
use std::f64::consts::TAU;
use std::sync::OnceLock;

/// REF `rng(seed)`: mulberry32 as f64 in [0,1) (a private stream, not `Rand`).
pub struct Mb(pub u32);

impl Mb {
    pub fn frac(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let s = self.0;
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

/// A falling rain/snow particle (`yl` = landing line).
#[derive(Clone, Copy, Debug)]
pub struct Pq {
    pub x: f64,
    pub y: f64,
    pub v: f64,
    pub ph: f64,
    pub yl: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Rip {
    pub x: f64,
    pub y: f64,
    pub a: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Smk {
    pub x: f64,
    pub y: f64,
    pub a: f64,
    pub id: f64,
}

/// REF `c.st.wk`: per-world shared state. `Default` is uninitialised; `wk()` seeds it on first use.
#[derive(Default)]
pub struct Wk {
    pub init: bool,
    pub el: f64,
    pub bx: f64,
    pub by: f64,
    pub wind: f64,
    pub dr: f64,
    pub sw: f64,
    pub fl: f64,
    pub p: Vec<Pq>,
    pub acc: f64,
    pub rp: Vec<Rip>,
    pub sm: Vec<Smk>,
    pub smt: f64,
    pub lx: f64,
    pub ly: f64,
    pub sa: f64,
    pub rot: f64,
    pub cr: f64,
    pub hot: f64,
    pub tw: f64,
    /// Landing points `(x, yl)` of the last `w_precip` call with `rec = true`, in REF callback order.
    pub hits: Vec<(f64, f64)>,
}

/// REF `wk()` result (the snapshot half; the mutable half is `Wk`).
#[derive(Clone, Copy, Debug)]
pub struct K {
    pub t: f64,
    pub dt: f64,
    pub el: f64,
    pub sky: [Rgb; 3],
    pub sun_a: f64,
    pub bx: f64,
    pub by: f64,
    pub day_f: f64,
    pub night_f: f64,
    pub dusk_f: f64,
    pub wind: f64,
    pub wf: f64,
    pub dr: f64,
    pub sw: f64,
    pub fl: f64,
    pub wx: Wx,
    pub rain: bool,
    pub snow: bool,
    pub storm: bool,
    pub cloudy: bool,
    pub lights: bool,
    pub haze: f64,
    pub sa: f64,
}

/// REF `wk(c, o)`. Draws `amb` only when stormy (1 draw, +2 on a strike).
pub fn wk(s: &mut Wk, f: &mut Fx, o: &WorldOpts) -> K {
    let storm = o.wx == Wx::Storm;
    let (tel, tbx, tby) = o.tod.params();
    if !s.init {
        s.init = true;
        s.wind = o.wind;
        s.fl = if storm { 0.7 } else { 0.0 };
        s.sa = if o.wx == Wx::Snow { 0.8 } else { 0.0 };
        s.lx = 70.0;
        s.ly = 48.0;
        s.el = tel;
        s.bx = tbx;
        s.by = tby;
    }
    let dt = f64::min(0.1, f.dt);
    let kk = 1.0 - m::exp(-dt * 1.3);
    s.el += (tel - s.el) * kk;
    s.bx += (tbx - s.bx) * kk;
    s.by += (tby - s.by) * kk;
    s.wind += (o.wind - s.wind) * (1.0 - m::exp(-dt * 0.8));
    let wf = s.wind / 40.0;
    s.dr += dt * (0.9 + s.wind * 0.35);
    s.sw += dt * (0.7 + wf * 3.0);
    if storm && f.amb.frac() < dt * 0.45 {
        s.fl = 1.0;
        s.lx = 8.0 + f.amb.frac() * 110.0;
        s.ly = 42.0 + f.amb.frac() * 16.0;
    }
    s.fl = f64::max(0.0, s.fl - dt * 4.5);
    let rain = o.wx == Wx::Rain || storm;
    s.sa = clamp(
        s.sa + dt
            * (if o.wx == Wx::Snow {
                0.04
            } else if rain {
                -0.08
            } else {
                -0.015
            }),
        0.0,
        1.0,
    );
    let el = s.el;
    K {
        t: f.t,
        dt,
        el,
        sky: sky_at(el),
        sun_a: clamp((el + 0.12) / 0.15, 0.0, 1.0),
        bx: m::round(s.bx),
        by: m::round(s.by),
        day_f: clamp(el / 0.5, 0.0, 1.0),
        night_f: clamp(-el / 0.25, 0.0, 1.0),
        dusk_f: clamp(1.0 - f64::abs(el - 0.12) / 0.2, 0.0, 1.0),
        wind: s.wind,
        wf,
        dr: s.dr,
        sw: s.sw,
        fl: s.fl,
        wx: o.wx,
        rain,
        snow: o.wx == Wx::Snow,
        storm,
        cloudy: o.wx != Wx::Clear,
        lights: o.lights,
        haze: o.haze,
        sa: s.sa,
    }
}

/// REF `wTone`: daylight tint for ground colours.
pub fn w_tone(k: &K, col: Rgb) -> Rgb {
    let d = clamp((k.el + 0.25) / 0.6, 0.0, 1.0);
    let mut c1 = mix(col, hex("#2a3a78"), (1.0 - d) * 0.45);
    c1 = scl(c1, 0.6 + 0.4 * d);
    if k.dusk_f > 0.2 {
        c1 = mix(c1, hex("#ff9a60"), k.dusk_f * 0.14);
    }
    if k.cloudy {
        c1 = mix(c1, hex("#7a8498"), if k.storm { 0.25 } else { 0.12 });
    }
    c1
}

/// REF `skyFill`; `tint(col, tt)` is the optional per-band hook.
pub fn sky_fill(
    cv: &mut Canvas,
    k: &K,
    y0: f64,
    y1: f64,
    bands: usize,
    tint: Option<&dyn Fn(Rgb, f64) -> Rgb>,
) {
    let sky = k.sky;
    let n = bands as f64;
    let h = y1 - y0;
    for b in 0..bands {
        let bf = b as f64;
        let tt = (bf + 0.5) / n;
        let mut col = if tt < 0.5 {
            mix_lab(sky[0], sky[1], tt * 2.0)
        } else {
            mix_lab(sky[1], sky[2], (tt - 0.5) * 2.0)
        };
        if k.cloudy {
            col = mix(
                col,
                if k.storm {
                    hex("#59627e")
                } else {
                    hex("#8090b0")
                },
                clamp(k.el / 0.5, 0.0, 1.0) * if k.storm { 0.75 } else { 0.5 },
            );
        }
        if let Some(f) = tint {
            col = f(col, tt);
        }
        if k.fl > 0.0 {
            col = mix(col, hex("#e8ecff"), k.fl * 0.55);
        }
        let ya = m::round(bf * h / n);
        let yb = m::round((bf + 1.0) * h / n);
        cv.rect(0.0, y0 + ya, W as i32, (yb - ya) as i32, col, 1.0);
    }
}

/// REF `wStars` (`dim` None = 1).
pub fn w_stars(cv: &mut Canvas, k: &K, y0: f64, y1: f64, n: usize, seed: u32, dim: Option<f64>) {
    let mut a = clamp((0.08 - k.el) * 3.0, 0.0, 1.0) * dim.unwrap_or(1.0);
    a *= if k.storm {
        0.1
    } else if k.rain {
        0.2
    } else if k.snow {
        0.25
    } else if k.cloudy {
        0.45
    } else {
        1.0
    };
    if a < 0.03 {
        return;
    }
    let mut r = Mb(seed);
    for _ in 0..n {
        let sx = m::floor(r.frac() * W as f64);
        let sy = y0 + m::floor(r.frac() * (y1 - y0));
        let ph = r.frac();
        let br = 0.5 + r.frac() * 0.5;
        cv.px(
            sx,
            sy,
            if br > 0.85 {
                hex("#ffffff")
            } else {
                hex("#c8d0ff")
            },
            a * br * (0.65 + 0.35 * m::sin(k.t * 0.8 + ph * 9.0)),
        );
    }
}

/// REF `wBody`: sun and moon; `hy` caps the body above a horizon.
pub fn w_body(cv: &mut Canvas, k: &K, hy: Option<f64>) {
    let (el, bx) = (k.el, k.bx);
    let by = match hy {
        Some(h) => f64::min(k.by, h - 3.0),
        None => k.by,
    };
    let sun_a = k.sun_a;
    let br = 1.0 + 0.08 * m::sin(k.t * TAU / 6.0);
    if sun_a > 0.02 {
        cv.disc(bx, by, 8.0, p::SUN, 0.12 * sun_a * br);
        cv.disc(bx, by, 6.0, p::SUN, 0.22 * sun_a * br);
        cv.disc(
            bx,
            by,
            4.0,
            if el < 0.3 { hex("#ffb040") } else { p::SUN },
            sun_a,
        );
        cv.px(bx - 1.0, by - 1.0, hex("#fff6c0"), sun_a);
    }
    if sun_a < 0.98 {
        cv.moon_disc(
            bx - 4.0,
            by - 4.0,
            9,
            0.38,
            p::MOON,
            Some(hex("#2a3a6a")),
            1.0 - sun_a,
        );
    }
}

/// REF `wClouds`.
pub fn w_clouds(cv: &mut Canvas, k: &K, yo: f64, n_over: Option<usize>) {
    let n = n_over.unwrap_or(if k.storm {
        5
    } else if k.rain {
        4
    } else if k.snow || k.cloudy {
        3
    } else {
        1
    });
    let span = W as f64 + 50.0;
    let mut cc = mix(
        mix(p::CLOUD, hex("#ffb08a"), k.dusk_f * 0.5),
        hex("#4a5aa0"),
        k.night_f * 0.75,
    );
    let mut cs = mix(
        mix(p::SHADE, hex("#d070a0"), k.dusk_f * 0.4),
        hex("#2f3a78"),
        k.night_f * 0.6,
    );
    if k.cloudy {
        cc = mix(cc, p::SHADE, if k.storm { 0.65 } else { 0.35 });
        cs = mix(cs, hex("#4a5a88"), 0.4);
    }
    for cl in CLOUDS.iter().take(n) {
        let cx = (((cl.2 + m::floor(k.dr * cl.3)) % span + span) % span) - 25.0;
        cv.sprite(cl.0, &[('#', cc), ('s', cs)], cx, cl.1 + yo, false, 1.0);
    }
}

/// REF `wPrecip` (draws `amb`: x, v, ph, yl per new particle, in that order).
/// With `rec`, every particle that lands is appended to `s.hits` (REF's callback), in REF order.
pub fn w_precip(
    cv: &mut Canvas,
    k: &K,
    s: &mut Wk,
    amb: &mut dyn Rand,
    ya: f64,
    yb: f64,
    rec: bool,
) {
    s.hits.clear();
    if !(k.rain || k.snow) {
        s.p.clear();
        return;
    }
    let sl = if k.rain { 0.1 + k.wf * 0.8 } else { k.wf * 1.4 };
    s.acc += k.dt
        * if k.rain {
            if k.storm {
                320.0
            } else {
                230.0
            }
        } else {
            30.0
        };
    while s.acc >= 1.0 {
        s.acc -= 1.0;
        let x = amb.frac() * (W as f64 + sl * 70.0) - sl * 70.0;
        let v = if k.rain {
            80.0 + amb.frac() * 30.0
        } else {
            9.0 + amb.frac() * 9.0
        };
        let ph = amb.frac() * 6.0;
        let yl = ya + amb.frac() * (yb - ya);
        s.p.push(Pq {
            x,
            y: -2.0,
            v,
            ph,
            yl,
        });
    }
    let mut i = s.p.len();
    while i > 0 {
        i -= 1;
        let q = &mut s.p[i];
        q.y += q.v * k.dt;
        q.x += q.v * sl * k.dt;
        let q = *q;
        if q.y > q.yl {
            if rec {
                s.hits.push((q.x, q.yl));
            }
            s.p.remove(i);
            continue;
        }
        if k.rain {
            cv.px(q.x, q.y, hex("#ffffff"), 0.9);
            cv.px(q.x - sl, q.y - 1.0, hex("#cfe6ff"), 0.8);
            cv.px(q.x - sl * 2.0, q.y - 2.0, p::RAIN, 0.6);
        } else {
            cv.px(
                q.x + m::sin(k.t * 2.0 + q.ph) * 1.5,
                q.y,
                hex("#ffffff"),
                1.0,
            );
        }
    }
    if s.p.len() > 520 {
        let n = s.p.len() - 520;
        s.p.drain(..n);
    }
}

/// REF `wHaze` (`col` None = time-of-day haze, `mx` None = 0.7).
pub fn w_haze(cv: &mut Canvas, k: &K, yc: i32, half: i32, col: Option<Rgb>, mx: Option<f64>) {
    if k.haze < 0.04 {
        return;
    }
    let c0 = col.unwrap_or_else(|| {
        mix(
            mix(hex("#e8d8b8"), hex("#e0905a"), k.dusk_f * 0.8),
            hex("#6a5a98"),
            k.night_f,
        )
    });
    let dens = k.haze * mx.unwrap_or(0.7);
    let off = (k.dr * 0.3) as i32;
    for y in i32::max(0, yc - half)..i32::min(H as i32, yc + half) {
        let h = 1.0 - ((y - yc).abs() as f64) / half as f64;
        for x in 0..W as i32 {
            if bayer(x + off, y) < dens * h {
                cv.px(x as f64, y as f64, c0, 0.5);
            }
        }
    }
}

/// REF `mirror`: reflect the rows above `yh` into rows `y0..`, ruffled by `wob`. Reads the active buffer.
#[allow(clippy::too_many_arguments)]
pub fn mirror(
    cv: &mut Canvas,
    k: &K,
    yh: f64,
    y0: f64,
    wob: f64,
    tint: Rgb,
    amt: f64,
    comp: Option<f64>,
) {
    let comp = comp.unwrap_or(0.85);
    let mut y = y0 as i32;
    while y < H as i32 {
        let d = y as f64 - y0;
        let sy = m::floor(yh - 1.0 - d * comp);
        if sy < 0.0 {
            break;
        }
        let off = m::round(m::sin(d * 0.9 + k.t * 1.6) * wob * (0.4 + d * 0.06));
        for x in 0..W as i32 {
            let sx = clamp(x as f64 + off, 0.0, (W - 1) as f64) as usize;
            let i = (sy as usize * W + sx) * 3;
            let src = [cv.fb[i], cv.fb[i + 1], cv.fb[i + 2]];
            cv.px(x as f64, y as f64, mix(src, tint, amt + d * 0.004), 1.0);
        }
        y += 1;
    }
}

/// REF `pine`.
#[allow(clippy::too_many_arguments)]
pub fn pine(
    cv: &mut Canvas,
    cx: f64,
    by: f64,
    h: i32,
    col: Rgb,
    hi: Option<Rgb>,
    sway: f64,
    snow: Option<Rgb>,
) {
    let top = by - h as f64;
    let tl = if h < 12 { 3 } else { 4 };
    for j in 0..h {
        let tier = (j / tl) as f64;
        let jt = (j % tl) as f64;
        let hw = if j == 0 {
            0.0
        } else {
            m::round(0.5 + tier * 0.95 + jt * 0.5)
        };
        let hf = h as f64;
        let jf = j as f64;
        let off = m::round(sway * (1.0 - jf / hf) * (1.0 - jf / hf));
        cv.hl(cx - hw + off, top + jf, (hw * 2.0 + 1.0) as i32, col, 1.0);
        if let Some(hc) = hi {
            cv.px(cx - hw + off, top + jf, hc, 1.0);
        }
        if let Some(sc) = snow {
            if jt == 0.0 && j > 0 {
                cv.hl(cx - hw + off, top + jf, (hw * 2.0 + 1.0) as i32, sc, 1.0);
            }
        }
    }
    cv.vl(cx, by - 1.0, 1, hex("#4a3a2a"), 1.0);
}

/// REF `peaksH`: `(height, peak index)` of a ridge list `[x, h, slope]`.
pub fn peaks_h(l: &[[f64; 3]], x: f64) -> (f64, usize) {
    let (mut mx, mut b) = (0.0, 0);
    for (i, pk) in l.iter().enumerate() {
        let a = pk[1] - f64::abs(x - pk[0]) * pk[2];
        if a > mx {
            mx = a;
            b = i;
        }
    }
    (mx, b)
}

/// REF `smoke`.
pub fn smoke(cv: &mut Canvas, k: &K, s: &mut Wk, x0: f64, y0: f64, col: Rgb) {
    s.smt += k.dt;
    if s.smt > 0.3 {
        s.smt = 0.0;
        s.sm.push(Smk {
            x: x0,
            y: y0,
            a: 0.0,
            id: x0,
        });
    }
    let mut i = s.sm.len();
    while i > 0 {
        i -= 1;
        let q = &mut s.sm[i];
        if q.id != x0 {
            continue;
        }
        q.a += k.dt;
        q.y -= (4.4 - k.wf * 2.2) * k.dt;
        q.x += k.wind * 0.5 * (1.0 - m::exp(-q.a * 1.2)) * k.dt;
        if q.a > 4.4 {
            s.sm.remove(i);
            continue;
        }
        let al = 0.6 * (1.0 - q.a / 4.4);
        if q.a > 1.6 {
            cv.rect(m::round(q.x), m::round(q.y), 2, 2, col, al);
        } else {
            cv.px(q.x, q.y, col, al);
        }
    }
}

pub fn gull_sprite(cv: &mut Canvas, x: f64, y: f64, up: bool) {
    let a: [[f64; 2]; 5] = if up {
        [
            [-2.0, -1.0],
            [-1.0, 0.0],
            [0.0, 0.0],
            [1.0, 0.0],
            [2.0, -1.0],
        ]
    } else {
        [[-2.0, 1.0], [-1.0, 0.0], [0.0, 0.0], [1.0, 0.0], [2.0, 1.0]]
    };
    for q in a {
        cv.px(x + q[0], y + q[1], hex("#f4f6fa"), 1.0);
    }
    cv.px(x + 1.0, y + 1.0, hex("#c8ced8"), 1.0);
}

/// REF `ripples`.
pub fn ripples(cv: &mut Canvas, k: &K, s: &mut Wk, rx: f64, ry: f64, col: Rgb) {
    let mut i = s.rp.len();
    while i > 0 {
        i -= 1;
        s.rp[i].a += k.dt;
        let q = s.rp[i];
        if q.a > 0.9 {
            s.rp.remove(i);
            continue;
        }
        let r = q.a * 7.0;
        let al = 0.8 * (1.0 - q.a / 0.9);
        let mut a = 0.0;
        while a < TAU {
            cv.px(q.x + m::cos(a) * r * rx, q.y + m::sin(a) * r * ry, col, al);
            a += 0.32;
        }
    }
}

// ---- abstract-world helpers (REF L1264-1315) ----

/// REF `skyBands(k, n, hz)`.
pub fn sky_bands(k: &K, n: usize, hz: f64) -> Vec<Rgb> {
    let sky = k.sky;
    (0..n)
        .map(|b| {
            let tt = (b as f64 + 0.5) / n as f64;
            let mut col = if tt < 0.5 {
                mix_lab(sky[0], sky[1], tt * 2.0)
            } else {
                mix_lab(sky[1], sky[2], (tt - 0.5) * 2.0)
            };
            if hz != 0.0 {
                col = mix(col, hex("#8fa0c0"), hz * 0.4);
            }
            col
        })
        .collect()
}

/// REF `grain` (`x0`/`x1` None = 0/W).
pub fn grain(cv: &mut Canvas, k: &K, y0: i32, y1: i32, hz: f64, x0: Option<i32>, x1: Option<i32>) {
    if hz < 0.04 {
        return;
    }
    let dens = hz * 0.3;
    let off = (k.dr * 0.2) as i32;
    for y in y0..y1 {
        for x in x0.unwrap_or(0)..x1.unwrap_or(W as i32) {
            if bayer(x + off, y) < dens {
                cv.px(x as f64, y as f64, hex("#8fa0c0"), 0.35);
            }
        }
    }
}

/// REF `dropFall` particle (kept in `st.pp`).
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub x: f64,
    pub y: f64,
    pub ph: f64,
}

/// REF `dropFall(st, k, kind, n, yl, wslant)`; draws the `ev` stream (`rR` x, y, ph per new particle).
#[allow(clippy::too_many_arguments)]
pub fn drop_fall(
    cv: &mut Canvas,
    a: &mut Vec<Drop>,
    k: &K,
    ev: &mut dyn Rand,
    snow: bool,
    n: usize,
    yl: f64,
    wslant: f64,
) {
    while a.len() < n {
        let x = r_r(ev, -12.0, 140.0);
        let y = r_r(ev, -4.0, yl);
        let ph = r_r(ev, 0.0, 6.0);
        a.push(Drop { x, y, ph });
    }
    while a.len() > n {
        a.pop();
    }
    for q in a.iter_mut() {
        q.y += (if snow {
            5.0 + q.ph * 0.25
        } else {
            30.0 + q.ph * 2.5
        }) * k.dt;
        q.x += (if snow { wslant * 3.0 } else { wslant * 12.0 }) * k.dt;
        if q.y > yl {
            q.y = -2.0;
            q.x = r_r(ev, -12.0, 140.0);
        }
        if q.x > 140.0 {
            q.x -= 150.0;
        }
        ep(
            cv,
            q.x + if snow {
                m::round(m::sin(k.t * 1.3 + q.ph))
            } else {
                0.0
            },
            q.y,
            if snow { hex("#ffffff") } else { hex("#6fb4ff") },
            if snow { 0.9 } else { 0.85 },
        );
    }
}

fn lat_table() -> &'static [f32; 1024] {
    static T: OnceLock<[f32; 1024]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0f32; 1024];
        for (i, v) in t.iter_mut().enumerate() {
            *v = super::hsh(i as f64 * 1.37 + 3.1) as f32; // Float32Array store rounds
        }
        t
    })
}

/// REF `lat(x, y, z)`: hashed lattice value (the XOR wraps like ToInt32).
pub fn lat(x: f64, y: f64, z: f64) -> f64 {
    let h = ((x * 73856093.0) as i64 as i32)
        ^ ((y * 19349663.0) as i64 as i32)
        ^ ((z * 83492791.0) as i64 as i32);
    lat_table()[(h & 1023) as usize] as f64
}

/// REF `noise3`.
pub fn noise3(x: f64, y: f64, z: f64) -> f64 {
    let (xi, yi, zi) = (m::floor(x), m::floor(y), m::floor(z));
    let (mut xf, mut yf, mut zf) = (x - xi, y - yi, z - zi);
    xf = xf * xf * (3.0 - 2.0 * xf);
    yf = yf * yf * (3.0 - 2.0 * yf);
    zf = zf * zf * (3.0 - 2.0 * zf);
    let a = lat(xi, yi, zi);
    let b = lat(xi + 1.0, yi, zi);
    let c = lat(xi, yi + 1.0, zi);
    let d = lat(xi + 1.0, yi + 1.0, zi);
    let e = lat(xi, yi, zi + 1.0);
    let f = lat(xi + 1.0, yi, zi + 1.0);
    let g = lat(xi, yi + 1.0, zi + 1.0);
    let h = lat(xi + 1.0, yi + 1.0, zi + 1.0);
    let l0 = a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf;
    let l1 = e + (f - e) * xf + (g - e) * yf + (e - f - g + h) * xf * yf;
    l0 + (l1 - l0) * zf
}

/// REF `zoneRect`: does a rect overlap an overlay zone?
pub fn zone_rect(x: f64, y: f64, w: f64, h: f64) -> bool {
    (x < 62.0 && y < 18.0) || (x + w > 100.0 && y < 10.0) || (x < 52.0 && y + h > 54.0)
}

/// REF `SIN8` (Int16Array).
pub fn sin8() -> &'static [i16; 256] {
    static T: OnceLock<[i16; 256]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0i16; 256];
        for (i, v) in t.iter_mut().enumerate() {
            *v = m::round(m::sin(i as f64 / 256.0 * TAU) * 127.0) as i16;
        }
        t
    })
}

/// REF `DIST8` (Uint8Array, distance from the centre x1.6, W*H).
pub fn dist8() -> &'static [u8] {
    static T: OnceLock<Vec<u8>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![0u8; W * H];
        for y in 0..H {
            for x in 0..W {
                let (dx, dy) = (x as f64 - 64.0, y as f64 - 32.0);
                t[y * W + x] = f64::min(255.0, m::round(m::sqrt(dx * dx + dy * dy) * 1.6)) as u8;
            }
        }
        t
    })
}

/// REF `putPal`.
pub fn put_pal(arr: &mut [u8], i: usize, c: Rgb) {
    arr[i * 3..i * 3 + 3].copy_from_slice(&c);
}
