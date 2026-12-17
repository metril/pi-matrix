//! Skyline world: sky, sun/moon, clouds, rain/snow, buildings. Port of REF L387-518.

use super::common::Mb;
use super::evfx::{
    dir_of, ebird, ehalo, eline, ep, er, esp, mk_flock, step_flock, win_blink, Boid,
};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, mix_lab, p, Rgb};
use crate::lw::gfx::particles::Particles;
use crate::lw::m;
use crate::lw::rng::{r_i, r_p, r_r, Rand};
use std::sync::OnceLock;

const TAU: f64 = std::f64::consts::PI * 2.0;
const GY: f64 = 56.0;

/// (elevation, [top, mid, bottom]).
const SKY_KEYS: [(f64, [Rgb; 3]); 4] = [
    (-0.3, [hex("#1c2a78"), hex("#2a2a7a"), hex("#3a2a7a")]),
    (-0.02, [hex("#26358a"), hex("#5a3a8a"), hex("#a04a8a")]),
    (0.14, [hex("#4a4ab0"), hex("#e0457b"), hex("#ff7a3d")]),
    (0.72, [hex("#4aa3ff"), hex("#86c4ff"), hex("#bfe3ff")]),
];

pub fn sky_at(el: f64) -> [Rgb; 3] {
    let k = &SKY_KEYS;
    if el <= k[0].0 {
        return k[0].1;
    }
    if el >= k[k.len() - 1].0 {
        return k[k.len() - 1].1;
    }
    for i in 1..k.len() {
        if el <= k[i].0 {
            let t = (el - k[i - 1].0) / (k[i].0 - k[i - 1].0);
            return [0, 1, 2].map(|n| mix_lab(k[i - 1].1[n], k[i].1[n], t));
        }
    }
    unreachable!()
}

const CL_S: [&str; 4] = ["...####....", ".#########.", "###########", ".sssssssss."];
const CL_M: [&str; 6] = [
    ".....#####.......",
    "...#########.##..",
    ".#############.##",
    "#################",
    ".sssssssssssssss.",
    "..sssssssssssss..",
];
const CL_L: [&str; 8] = [
    "........#####............",
    "......#########..####....",
    "...#####################.",
    ".#######################.",
    "#########################",
    "#########################",
    ".sssssssssssssssssssssss.",
    "...sssssssssssssssssss...",
];
/// (rows, y, x0, speed)
pub const CLOUDS: [(&[&str], f64, f64, f64); 5] = [
    (&CL_M, 6.0, 10.0, 1.0),
    (&CL_S, 22.0, 80.0, 0.8),
    (&CL_L, 12.0, 52.0, 1.2),
    (&CL_S, 2.0, 110.0, 0.6),
    (&CL_M, 26.0, 30.0, 0.9),
];

pub struct Win {
    pub x: i32,
    pub y: i32,
    pub v: f64,
}

pub enum Bldg {
    Tree {
        x: i32,
        r: i32,
    },
    House {
        x: i32,
        w: i32,
        h: i32,
        roof: bool,
        chim: bool,
        wins: Vec<Win>,
    },
}

/// REF `genSkyline` (`rng(11)`).
pub fn gen_skyline() -> Vec<Bldg> {
    let mut r = Mb(11);
    let mut x: i32 = -3;
    let mut out = Vec::new();
    while x < W as i32 + 2 {
        if r.frac() < 0.26 {
            let rad = 3 + (r.frac() * 2.0) as i32;
            out.push(Bldg::Tree { x: x + rad, r: rad });
            x += rad * 2 + (r.frac() * 3.0) as i32;
        } else {
            let w = 11 + (r.frac() * 7.0) as i32;
            let h = 7 + (r.frac() * 6.0) as i32;
            let mut wins = Vec::new();
            for ry in 0..2 {
                let mut cx = 2;
                while cx + 2 <= w - 2 {
                    wins.push(Win {
                        x: cx,
                        y: 2 + ry * 4,
                        v: r.frac(),
                    });
                    cx += 4;
                }
            }
            let roof = r.frac() < 0.72;
            let chim = r.frac() < 0.4;
            out.push(Bldg::House {
                x,
                w,
                h,
                roof,
                chim,
                wins,
            });
            x += w + (r.frac() * 2.0) as i32;
        }
    }
    out
}

pub fn skyline() -> &'static [Bldg] {
    static S: OnceLock<Vec<Bldg>> = OnceLock::new();
    S.get_or_init(gen_skyline)
}

pub fn draw_skyline(cv: &mut Canvas, lit_p: f64, t: f64, wf: f64) {
    for i in 0..128 {
        let fi = i as f64;
        let hh = 5 + m::round(3.0 * m::sin(fi * 0.11) + 2.0 * m::sin(fi * 0.31 + 1.0)) as i32;
        cv.vl(fi, GY - hh as f64 - 3.0, hh + 3, hex("#2a3550"), 1.0);
    }
    for b in skyline() {
        match b {
            Bldg::Tree { x, r } => {
                let (x, r) = (*x as f64, *r as f64);
                cv.vl(x, GY - 3.0, 3, hex("#1a4a50"), 1.0);
                cv.disc(x, GY - 3.0 - r, r, hex("#1a6a5a"), 1.0);
                cv.px(x - 1.0, GY - 5.0 - r, hex("#238a6a"), 1.0);
            }
            Bldg::House {
                x,
                w,
                h,
                roof,
                chim,
                wins,
            } => {
                let (xf, wf_, hf) = (*x as f64, *w as f64, *h as f64);
                cv.rect(xf, GY - hf, *w, *h, p::SKYLINE, 1.0);
                if *roof {
                    let mut k = 0;
                    while k <= (*w >> 1) && k < 6 {
                        cv.hl(
                            xf + k as f64,
                            GY - hf - 1.0 - k as f64,
                            *w - 2 * k,
                            p::SKYLINE,
                            1.0,
                        );
                        k += 1;
                    }
                }
                if *chim {
                    let cym = GY - hf - if *roof { 5.0 } else { 3.0 };
                    cv.rect(xf + wf_ - 4.0, cym, 2, 4, hex("#1a4a58"), 1.0);
                    for q in 1..=4 {
                        let q = q as f64;
                        cv.px(
                            xf + wf_ - 4.0
                                + m::round(q * wf * 3.2 + m::sin(t * 1.4 + q * 0.9 + xf) * 0.8),
                            cym - q * 2.2,
                            hex("#c0c8d8"),
                            0.6 - q * 0.1,
                        );
                    }
                }
                for wn in wins {
                    let lit = wn.v < lit_p;
                    let c1 = if lit { p::GLOW } else { hex("#17424f") };
                    let c2 = if lit { hex("#e09a40") } else { hex("#17424f") };
                    let (wx, wy) = (xf + wn.x as f64, GY - hf + wn.y as f64);
                    cv.px(wx, wy, c1, 1.0);
                    cv.px(wx + 1.0, wy, c1, 1.0);
                    cv.px(wx, wy + 1.0, c2, 1.0);
                    cv.px(wx + 1.0, wy + 1.0, c2, 1.0);
                }
            }
        }
    }
    cv.rect(0.0, GY, W as i32, H as i32 - GY as i32, hex("#173f4d"), 1.0);
    cv.hl(0.0, GY, W as i32, hex("#2a6a80"), 1.0);
}

/// REF `haze(pm)` (PM2.5 smog; unused by the skyline adapter).
pub fn haze_pm(cv: &mut Canvas, pm: f64) {
    if pm < 12.0 {
        return;
    }
    let (col, dens) = if pm > 35.0 {
        (hex("#ff8a3d"), 0.5)
    } else {
        (hex("#e8c040"), 0.25)
    };
    for y in 32..56 {
        for x in 0..W as i32 {
            if bayer(x, y) < dens * (0.5 + (y as f64 - 32.0) / 24.0 * 0.8) {
                cv.px(x as f64, y as f64, col, 0.55);
            }
        }
    }
}

/// REF `wstate`.
pub struct WState {
    pub el: Option<f64>,
    pub bx: f64,
    pub by: f64,
    pub p: Particles,
    pub acc: f64,
    pub dr: f64,
    pub ws: Option<f64>,
    pub fl: f64,
}

impl Default for WState {
    fn default() -> Self {
        WState {
            el: None,
            bx: 0.0,
            by: 0.0,
            p: Particles::default(),
            acc: 0.0,
            dr: 0.0,
            ws: None,
            fl: 0.0,
        }
    }
}

/// REF `drawWorld` extras (`o.body`, `o.clouds`, `o.lit`). `None` keeps the weather-world behaviour.
#[derive(Clone, Copy, Debug)]
pub struct DrawOpts {
    /// Draw the sun and moon.
    pub body: bool,
    /// Number of clouds; `None` derives it from the weather.
    pub clouds: Option<usize>,
    /// Window lit probability; `None` derives it from `lights`.
    pub lit: Option<f64>,
}

/// REF `drawWorld` as called by `worlds.skyline.draw` (storm is rendered as rain + storm flag).
#[allow(clippy::too_many_arguments)]
pub fn draw_world(
    cv: &mut Canvas,
    s: &mut WState,
    o: &WorldOpts,
    t: f64,
    dt: f64,
    amb: &mut dyn Rand,
    d: Option<&DrawOpts>,
) {
    let storm = o.wx == Wx::Storm;
    let wx = if storm { Wx::Rain } else { o.wx };
    let (tel, tbx, tby) = o.tod.params();
    let dt = f64::min(0.1, dt);
    let mut el = match s.el {
        Some(e) => e,
        None => {
            s.bx = tbx;
            s.by = tby;
            tel
        }
    };
    let k = 1.0 - m::exp(-dt * 1.3);
    el += (tel - el) * k;
    s.el = Some(el);
    s.bx += (tbx - s.bx) * k;
    s.by += (tby - s.by) * k;
    let wnd = o.wind;
    let ws = match s.ws {
        None => wnd,
        Some(w) => w + (wnd - w) * (1.0 - m::exp(-dt * 0.8)),
    };
    s.ws = Some(ws);
    let wf = ws / 40.0;
    s.dr += dt * (0.9 + ws * 0.35);
    if storm && amb.frac() < dt * 0.45 {
        s.fl = 1.0;
    }
    s.fl = f64::max(0.0, s.fl - dt * 4.5);
    let sky = sky_at(el);
    // sky: 8 OKLab bands
    for b in 0..8 {
        let bf = b as f64;
        let tt = (bf + 0.5) / 8.0;
        let mut col = if tt < 0.5 {
            mix_lab(sky[0], sky[1], tt * 2.0)
        } else {
            mix_lab(sky[1], sky[2], (tt - 0.5) * 2.0)
        };
        if wx != Wx::Clear {
            col = mix(
                col,
                if storm {
                    hex("#59627e")
                } else {
                    hex("#8090b0")
                },
                clamp(el / 0.5, 0.0, 1.0) * if storm { 0.75 } else { 0.5 },
            );
        }
        if s.fl > 0.0 {
            col = mix(col, hex("#e8ecff"), s.fl * 0.55);
        }
        let y0 = m::round(bf * 46.0 / 8.0);
        let y1 = m::round((bf + 1.0) * 46.0 / 8.0);
        cv.rect(0.0, y0, W as i32, (y1 - y0) as i32, col, 1.0);
    }
    // stars
    let star_a = clamp((0.08 - el) * 3.0, 0.0, 1.0);
    if star_a > 0.02 {
        let mut r = Mb(5);
        for _ in 0..22 {
            let sx = m::floor(r.frac() * 128.0);
            let sy = m::floor(r.frac() * 34.0);
            let ph = r.frac();
            if sx > 90.0 && sy > 18.0 {
                continue;
            }
            let tw = 0.6 + 0.4 * m::sin(t * 0.8 + ph * 9.0);
            cv.px(sx, sy, hex("#c8d0ff"), star_a * tw);
        }
    }
    // sun / moon
    let sun_a = clamp((el + 0.12) / 0.15, 0.0, 1.0);
    let bx = m::round(s.bx);
    let by = m::round(s.by);
    let body = d.is_none_or(|d| d.body);
    if body && sun_a > 0.02 {
        let br = 1.0 + 0.08 * m::sin(t * TAU / 6.0);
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
    if body && sun_a < 0.98 {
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
    // clouds
    let n_c = match d.and_then(|d| d.clouds) {
        Some(n) => n,
        None if storm => 5,
        None => match wx {
            Wx::Rain => 4,
            Wx::Snow | Wx::Cloudy => 3,
            _ => 1,
        },
    };
    let night_f = clamp(-el / 0.25, 0.0, 1.0);
    let dusk_f = clamp(1.0 - f64::abs(el - 0.12) / 0.2, 0.0, 1.0);
    let mut cc = mix(
        mix(p::CLOUD, hex("#ffb08a"), dusk_f * 0.5),
        hex("#4a5aa0"),
        night_f * 0.75,
    );
    let mut cs = mix(
        mix(p::SHADE, hex("#d070a0"), dusk_f * 0.4),
        hex("#2f3a78"),
        night_f * 0.6,
    );
    if wx != Wx::Clear {
        cc = mix(cc, p::SHADE, if storm { 0.65 } else { 0.35 });
        cs = mix(cs, hex("#4a5a88"), 0.4);
    }
    for cl in CLOUDS.iter().take(n_c) {
        let span = W as f64 + 50.0;
        let cx = (((cl.2 + m::floor(s.dr * cl.3)) % span + span) % span) - 25.0;
        cv.sprite(cl.0, &[('#', cc), ('s', cs)], cx, cl.1, false, 1.0);
    }
    // precipitation
    if wx == Wx::Rain || wx == Wx::Snow {
        let rain = wx == Wx::Rain;
        s.acc += dt
            * if rain {
                if storm {
                    320.0
                } else {
                    230.0
                }
            } else {
                28.0
            };
        let sl = if rain { 0.1 + wf * 0.8 } else { wf * 1.4 };
        while s.acc >= 1.0 {
            s.acc -= 1.0;
            let x = amb.frac() * (128.0 + sl * 70.0) - sl * 70.0;
            let v = if rain {
                80.0 + amb.frac() * 30.0
            } else {
                9.0 + amb.frac() * 9.0
            };
            let ph = amb.frac() * 6.0;
            s.p.push(x, -2.0, v, ph);
        }
        let mut i = s.p.len();
        while i > 0 {
            i -= 1;
            s.p.y[i] += s.p.v[i] * dt;
            s.p.x[i] += s.p.v[i] * sl * dt;
            let (qx, qy) = (s.p.x[i], s.p.y[i]);
            if qy > 56.0 {
                s.p.remove(i);
                continue;
            }
            if rain {
                cv.px(qx, qy, hex("#ffffff"), 1.0);
                cv.px(qx - sl, qy - 1.0, hex("#cfe6ff"), 1.0);
                cv.px(qx - sl * 2.0, qy - 2.0, p::RAIN, 0.7);
            } else {
                cv.px(
                    qx + m::sin(t * 2.0 + s.p.ph[i]) * 2.0,
                    qy,
                    hex("#ffffff"),
                    1.0,
                );
            }
        }
        s.p.trim();
    } else {
        s.p.clear();
    }
    // skyline with window glow
    let lit_p = match d.and_then(|d| d.lit) {
        Some(l) => l,
        None if o.lights => 0.9,
        None => 0.04,
    };
    draw_skyline(cv, lit_p, t, wf);
    if o.haze > 0.04 {
        let hc2 = mix(
            mix(
                hex("#e8d8b8"),
                hex("#e0905a"),
                clamp(1.0 - f64::abs(el - 0.12) / 0.2, 0.0, 1.0) * 0.8,
            ),
            hex("#6a5a98"),
            night_f,
        );
        let off = (s.dr * 0.3) as i32;
        for y in 28..56 {
            for x in 0..W as i32 {
                if bayer(x + off, y) < o.haze * 0.7 * (1.0 - f64::abs(y as f64 - 48.0) / 20.0) {
                    cv.px(x as f64, y as f64, hc2, 0.5);
                }
            }
        }
    }
}

/// `worlds.skyline`: the original town (REF L669) and its four events (`EVD.skyline`).
#[derive(Default)]
pub struct Skyline {
    w: WState,
}

impl Skyline {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("plane", 480.0, 20.0).night().ok(|q| !q.storm),
    EvDef::new("wins", 240.0, 1.0).ok(|q| q.dusk || q.night),
    EvDef::new("pigeons", 720.0, 8.0).ok(|q| q.day),
    EvDef::new("heli", 1800.0, 25.0).ok(|q| q.clear),
];

impl World for Skyline {
    fn id(&self) -> &'static str {
        "skyline"
    }
    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        draw_world(cv, &mut self.w, o, f.t, f.dt, f.amb, None);
    }
    fn events(&self) -> &'static [EvDef] {
        &EVD
    }
    fn ev_start(&mut self, a: &mut Act, q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "plane" => {
                dir_of(a, ev);
                a.y = r_i(ev, 21.0, 30.0);
            }
            "wins" => {
                let bs: Vec<&Bldg> = skyline()
                    .iter()
                    .filter(|b| matches!(b, Bldg::House { x, .. } if *x > 2 && *x < 88))
                    .collect();
                if let Bldg::House { x, h, wins, .. } = bs[r_p(ev, bs.len())] {
                    let w = &wins[r_p(ev, wins.len())];
                    let lit_p = if q.lights { 0.9 } else { 0.04 };
                    a.set_ext(((*x + w.x) as f64, GY - *h as f64 + w.y as f64, w.v >= lit_p));
                }
            }
            "pigeons" => {
                dir_of(a, ev);
                let x = if a.dir > 0.0 { -6.0 } else { 134.0 };
                let y = r_r(ev, 26.0, 36.0);
                a.set_ext(mk_flock(ev, 7, x, y, a.dir * 15.0, 0.0, 5.0));
            }
            "heli" => {
                dir_of(a, ev);
                a.y = r_i(ev, 22.0, 30.0);
            }
            _ => {}
        }
    }
    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, f: &mut Fx) {
        let (p, tt, d) = (a.p, a.tt, a.dir);
        match a.id {
            "plane" => {
                let x = if d > 0.0 {
                    -6.0 + p * 138.0
                } else {
                    134.0 - p * 138.0
                };
                let y = a.y;
                let body = if q.day {
                    hex("#e8eef8")
                } else if q.dusk {
                    hex("#8a8aa8")
                } else {
                    hex("#2a3560")
                };
                let (rx, ry) = (m::round(x), m::round(y));
                esp(
                    cv,
                    &["....#", "######", "..#.."],
                    &[('#', body)],
                    rx - 3.0,
                    ry - 1.0,
                    d < 0.0,
                    0.95,
                );
                if m::floor(tt * 2.0) as i64 % 2 == 0 {
                    ep(cv, rx, ry + 1.0, hex("#ff3a3a"), 1.0);
                    ehalo(cv, rx, ry + 1.0, 2.0, hex("#ff3a3a"), 0.5);
                }
            }
            "wins" => win_blink(cv, p, *a.ext::<(f64, f64, bool)>()),
            "pigeons" => {
                let dt = if f.dt == 0.0 { 0.05 } else { f.dt };
                let fl = a.ext_mut::<Vec<Boid>>();
                step_flock(fl, dt, d * 15.0, m::sin(tt) * 2.0, 20.0);
                for b in fl.iter() {
                    ebird(
                        cv,
                        b.x,
                        b.y,
                        m::floor(tt * 6.0 + b.ph) as i64 % 2 == 0,
                        hex("#5a6a8a"),
                        1.0,
                    );
                }
            }
            "heli" => {
                let x = m::round(if d > 0.0 {
                    -8.0 + p * 142.0
                } else {
                    136.0 - p * 142.0
                });
                let y = a.y;
                let col = if q.day {
                    hex("#2a3550")
                } else {
                    hex("#1c2448")
                };
                let tx = hex("#8fa0c0");
                er(cv, x - 2.0, y, 5, 3, col, 1.0);
                er(cv, x - 6.0 * d, y + 1.0, 4, 1, col, 1.0);
                ep(cv, x - 7.0 * d, y, col, 1.0);
                ep(cv, x + 2.0 * d, y + 1.0, tx, 1.0);
                cv.vl(x, y - 1.0, 1, col, 1.0);
                if m::floor(tt * 12.0) as i64 % 2 == 0 {
                    eline(cv, x - 5.0, y - 2.0, x + 5.0, y - 2.0, tx, 0.7);
                } else {
                    ep(cv, x - 4.0, y - 2.0, tx, 0.6);
                    ep(cv, x + 4.0, y - 2.0, tx, 0.6);
                    ep(cv, x, y - 2.0, tx, 0.6);
                }
                if m::floor(tt * 2.0) as i64 % 2 == 0 {
                    ep(cv, x - 7.0 * d, y + 1.0, hex("#ff3a3a"), 1.0);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::rng::Seq;
    use crate::lw::world::{wnorm, world_frame, Tod, WorldCtx, WorldIn, WorldState};

    fn run(wx: Wx, tod: Tod, frames: usize) -> (u64, u64, u64, usize) {
        let o = wnorm(&WorldIn {
            tod: Some(tod),
            wx: Some(wx),
            ..Default::default()
        });
        let mut cv = Canvas::new();
        let mut st = WorldState::default();
        let (mut ev, mut amb) = (Seq::new(7), Seq::new(8));
        for i in 0..frames {
            world_frame(
                &mut cv,
                i as f64 * 0.05,
                0.05,
                &mut st,
                &WorldCtx::default(),
                &o,
                &mut ev,
                &mut amb,
            );
        }
        let h = cv.fb.iter().fold(1469598103934665603u64, |h, b| {
            (h ^ *b as u64).wrapping_mul(1099511628211)
        });
        (h, ev.draws(), amb.draws(), usize::from(st.ev.is_some()))
    }

    #[test]
    fn deterministic_and_draw_counts() {
        for (wx, tod) in [
            (Wx::Rain, Tod::Day),
            (Wx::Storm, Tod::Night),
            (Wx::Snow, Tod::Dusk),
            (Wx::Clear, Tod::Day),
        ] {
            let a = run(wx, tod, 40);
            assert_eq!(a, run(wx, tod, 40));
            assert_eq!(a.1, 1, "one ev draw on fresh state");
        }
        let (_, _, amb, n) = run(Wx::Rain, Tod::Day, 40);
        assert_eq!(amb % 3, 0);
        assert_eq!(n, 1);
        assert_eq!(run(Wx::Clear, Tod::Day, 10).2, 0);
    }

    #[test]
    fn mb_matches_seq() {
        let mut a = Mb(11);
        let mut b = Seq::new(11);
        for _ in 0..5 {
            assert_eq!(a.frac(), b.frac());
        }
    }

    #[test]
    fn skyline_gen_covers_width() {
        let s = skyline();
        assert!(s.len() > 5);
    }
}
