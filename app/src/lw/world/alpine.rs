//! Alpine Pass (REF L1754-1814) and `EVD.alpine` (incl. ALPSPR).

use super::common::{
    peaks_h, sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk, K,
};
use super::evfx::{ehalo, env, ep, er, esp, sil};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

const ALPF: [[f64; 3]; 5] = [
    [12.0, 24.0, 1.05],
    [38.0, 27.0, 1.15],
    [62.0, 20.0, 0.95],
    [88.0, 25.0, 1.1],
    [112.0, 22.0, 1.0],
];
const ALPN: [[f64; 3]; 3] = [[26.0, 9.0, 0.9], [74.0, 7.0, 0.8], [104.0, 10.0, 0.9]];
const ALPSPR_EAGLE: [[f64; 2]; 7] = [
    [-3.0, -1.0],
    [-2.0, -1.0],
    [-1.0, 0.0],
    [0.0, 0.0],
    [1.0, 0.0],
    [2.0, -1.0],
    [3.0, -1.0],
];

/// REF `snowMixC` (shared with rail and terrace).
pub(super) fn snow_mix_c(k: &K, col: Rgb, amt: f64) -> Rgb {
    if k.sa > 0.05 {
        mix(col, hex("#eef3ff"), clamp(k.sa * amt, 0.0, 1.0))
    } else {
        col
    }
}

fn alp_ridge(x: f64) -> f64 {
    let f = peaks_h(&ALPF, x);
    42.0 - m::floor(f.0 + hsh(x * 1.7) * 1.5)
}

pub struct Alpine {
    wk: Wk,
    gt: f64,
    init: bool,
}

impl Default for Alpine {
    fn default() -> Self {
        Alpine {
            wk: Wk::default(),
            gt: 2.0,
            init: false,
        }
    }
}

impl Alpine {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("eagle", 540.0, 25.0).ok(|q| q.day && q.clear),
    EvDef::new("avalanche", 2400.0, 6.0).ok(|q| q.snow),
    EvDef::new("marmot", 900.0, 8.0).ok(|q| q.day && !q.snow),
    EvDef::new("ibex", 1200.0, 30.0).night().ok(|q| q.dusk),
];

impl World for Alpine {
    fn id(&self) -> &'static str {
        "alpine"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        if !self.init {
            self.init = true;
            r_r(&mut *f.ev, 0.0, 9.0); // st.ph (unused, but it draws)
        }
        sky_fill(cv, &k, 0.0, 44.0, 8, None);
        w_stars(cv, &k, 0.0, 28.0, 40, 31, None);
        w_body(cv, &k, Some(44.0));
        w_clouds(cv, &k, 0.0, None);
        let shade = if k.storm {
            hex("#1b2238")
        } else {
            hex("#2a3550")
        };
        let lit0 = mix(
            hex("#8fa0c0"),
            hex("#2a3550"),
            k.night_f * 0.6 + if k.storm { 0.5 } else { 0.0 },
        );
        let glow_a = k.dusk_f * if k.cloudy { 0.4 } else { 1.0 };
        let fade_s = o.haze * 0.55;
        for xi in 0..W {
            let x = xi as f64;
            let (fh, fi) = peaks_h(&ALPF, x);
            let h = m::floor(fh + hsh(x * 1.7) * 1.5);
            let pk = ALPF[fi];
            let top = 42.0 - h;
            let mut y = top;
            while y < 44.0 {
                let lit = (x - pk[0]) * (k.bx - pk[0]) >= 0.0 || k.night_f > 0.5;
                let cap = h > 17.0 && y < top + 3.0 + if k.snow { 2.0 } else { 0.0 } && y < 28.0;
                let mut col = if cap {
                    mix(hex("#fff1dc"), lit0, k.night_f * 0.5)
                } else if lit {
                    lit0
                } else {
                    mix(lit0, shade, 0.6)
                };
                if glow_a > 0.05 && y < top + 4.0 && lit {
                    col = mix(col, hex("#e0457b"), glow_a * 0.8 * (1.0 - (y - top) / 4.0));
                }
                col = mix(col, k.sky[2], fade_s);
                cv.px(x, y, col, 1.0);
                y += 1.0;
            }
        }
        for xi in 0..W {
            let x = xi as f64;
            let (nf, _) = peaks_h(&ALPN, x);
            let nh = m::floor(nf + hsh(x + 4.0) * 1.2);
            let nc = snow_mix_c(&k, w_tone(&k, hex("#2a4a44")), 0.8);
            if nh > 0.0 {
                let mut y = 44.0 - nh;
                while y < 46.0 {
                    cv.px(x, y, mix(nc, hex("#2a3550"), 0.35 + 0.3 * k.night_f), 1.0);
                    y += 1.0;
                }
            }
        }
        if k.cloudy {
            let off = (k.dr * 0.4) as i32;
            for y in 32..45 {
                for x in 0..W as i32 {
                    if bayer(x - off, y)
                        < (if k.storm { 0.55 } else { 0.4 })
                            * clamp((y as f64 - 31.0) / 8.0, 0.0, 1.0)
                    {
                        cv.px(x as f64, y as f64, hex("#d6deef"), 0.5);
                    }
                }
            }
        }
        for y in 44..H {
            for x in 0..W {
                let (fx, fy) = (x as f64, y as f64);
                let g = w_tone(
                    &k,
                    mix(
                        hex("#34c27e"),
                        hex("#1f8a5a"),
                        (fy - 44.0) / 20.0
                            + if hsh(fx * 3.0 + fy * 7.0) > 0.88 {
                                0.15
                            } else {
                                0.0
                            },
                    ),
                );
                cv.px(fx, fy, snow_mix_c(&k, g, 0.85), 1.0);
            }
        }
        let sway = m::sin(k.sw * 1.4);
        let gr = w_tone(&k, hex("#4ad88e"));
        let mut x = 1;
        while x < W {
            let gy = 48.0 + ((x * 7) % 14) as f64;
            let lean = m::round(k.wf * 3.0 + sway * k.wf * 1.2);
            cv.px(x as f64, gy, gr, 1.0);
            cv.px(x as f64 + lean, gy - 1.0, gr, 1.0);
            x += 3;
        }
        let cc = mix(hex("#2a3550"), hex("#8fa0c0"), 0.3 + 0.5 * k.night_f);
        cv.line(8.0, 44.0, 94.0, 22.0, cc, 1.0);
        cv.vl(8.0, 41.0, 5, hex("#2a3550"), 1.0);
        cv.vl(94.0, 19.0, 5, hex("#2a3550"), 1.0);
        cv.hl(6.0, 41.0, 5, hex("#2a3550"), 1.0);
        cv.hl(92.0, 19.0, 5, hex("#2a3550"), 1.0);
        let day = o.tod == super::Tod::Day;
        if day && !k.storm {
            self.gt += k.dt;
        }
        let mut u = (self.gt % 240.0) / 26.0;
        if u > 1.0 || !day {
            u = 0.0;
        }
        let gx = 8.0 + u * 86.0;
        let gy2 = 44.0 - u * 22.0;
        let sw = m::round(m::sin(t * 1.6) * (0.4 + k.wf * 1.3));
        let (rgx, rgy) = (m::round(gx), m::round(gy2));
        cv.vl(rgx, rgy, 3, hex("#2a3550"), 1.0);
        cv.rect(rgx - 2.0 + sw, rgy + 3.0, 5, 4, hex("#d6deef"), 1.0);
        cv.hl(rgx - 2.0 + sw, rgy + 3.0, 5, hex("#e0457b"), 1.0);
        let lamp = if o.lights || k.night_f > 0.3 {
            p::GLOW
        } else {
            hex("#2a3550")
        };
        cv.px(rgx - 1.0 + sw, rgy + 5.0, lamp, 1.0);
        cv.px(rgx + 1.0 + sw, rgy + 5.0, lamp, 1.0);
        if o.lights {
            cv.halo(rgx + sw, rgy + 5.0, 3.0, p::GLOW, 0.35);
        }
        let wall = w_tone(&k, hex("#8a5a3a"));
        let roof = snow_mix_c(&k, hex("#2a3550"), 1.0);
        cv.rect(70.0, 47.0, 14, 7, wall, 1.0);
        for i in 0..5 {
            cv.hl(69.0 + i as f64, 45.0 + i as f64, 16 - 2 * i, roof, 1.0);
        }
        if k.sa > 0.25 {
            for i in 0..5 {
                cv.hl(
                    69.0 + i as f64,
                    44.0 + i as f64,
                    16 - 2 * i,
                    hex("#eef4ff"),
                    0.9,
                );
            }
        }
        let wc = if o.lights { p::GLOW } else { hex("#1c2448") };
        cv.rect(73.0, 49.0, 2, 2, wc, 1.0);
        cv.rect(79.0, 49.0, 2, 2, wc, 1.0);
        cv.rect(76.0, 50.0, 2, 4, hex("#3a2a28"), 1.0);
        if o.lights {
            cv.halo(74.0, 50.0, 4.0, p::GLOW, 0.35);
            cv.halo(80.0, 50.0, 4.0, p::GLOW, 0.35);
        }
        if k.snow {
            for (n, pi_) in [1usize, 3, 0].into_iter().enumerate() {
                let pk = ALPF[pi_];
                let top_y = 42.0 - pk[1];
                for j in 0..7 {
                    let ph = (t * 0.45 + j as f64 / 7.0 + n as f64 * 0.3) % 1.0;
                    cv.px(
                        pk[0] + ph * 16.0 * (0.6 + k.wf * 1.5) + m::sin(t + j as f64) * 0.7,
                        top_y + 1.0 + ph * 3.0,
                        hex("#fff1dc"),
                        0.8 * (1.0 - ph),
                    );
                }
            }
        }
        w_haze(cv, &k, 40, 9, None, Some(0.8));
        if k.rain {
            w_precip(cv, &k, &mut self.wk, f.amb, 44.0, 62.0, false);
        } else if k.snow {
            w_precip(cv, &k, &mut self.wk, f.amb, 46.0, 62.0, false);
        } else {
            self.wk.p.clear();
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "eagle" => a.x = r_r(ev, 0.0, TAU),
            "marmot" => a.x = r_i(ev, 22.0, 62.0),
            "ibex" => {
                a.x = r_i(ev, 30.0, 60.0);
                super::evfx::dir_of(a, ev);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "eagle" => {
                let an = a.x + a.tt * 3.0 / 14.0;
                let x = 74.0 + 14.0 * m::cos(an);
                let y = 29.0 + 7.0 * m::sin(an);
                let up = (m::floor(a.tt * 4.0) as i64) % 2 == 0;
                let d = if up { -1.0 } else { 1.0 };
                let al = env(pr, 0.1, 0.9);
                for s in ALPSPR_EAGLE {
                    ep(
                        cv,
                        x + s[0],
                        y + if s[1] == -1.0 { d } else { 0.0 },
                        hex("#1c1a22"),
                        al,
                    );
                }
                ep(cv, x, y + 1.0, hex("#1c1a22"), al);
                ep(cv, x + 1.0, y - 1.0, hex("#fff1dc"), al * 0.8);
            }
            "avalanche" => {
                for i in 0..16 {
                    let ph = clamp(pr * 1.3 - i as f64 / 24.0, 0.0, 1.0);
                    if ph <= 0.0 {
                        continue;
                    }
                    ehalo(
                        cv,
                        44.0 + ph * 14.0 + (i % 3) as f64,
                        25.0 + ph * 15.0 + (i % 4) as f64,
                        1.0 + m::round(ph * 3.0),
                        hex("#fff1dc"),
                        0.7 * (1.0 - ph * 0.8),
                    );
                }
            }
            "marmot" => {
                let h = m::round(env(pr, 0.15, 0.85) * 4.0);
                if h < 1.0 {
                    return;
                }
                let look = ((m::floor(a.tt * 1.2) as i64) % 3 - 1) as f64;
                er(cv, a.x, 49.0 - h, 3, h as i32, hex("#8a5a3a"), 1.0);
                ep(cv, a.x + 1.0 + look, 49.0 - h - 1.0, hex("#6a4020"), 1.0);
                ep(cv, a.x + 1.0 + look, 49.0 - h, hex("#d8b890"), 1.0);
                ep(cv, a.x + look, 49.0 - h - 1.0, hex("#6a4020"), 1.0);
            }
            "ibex" => {
                let x = m::round(a.x + a.dir * a.dur * pr);
                let y = alp_ridge(x) - 4.0;
                let col = sil(q);
                let al = env(pr, 0.08, 0.92);
                esp(
                    cv,
                    &[".....#.", "....###", ".#####.", ".#####.", ".#...#."],
                    &[('#', col)],
                    x - 3.0,
                    y,
                    a.dir < 0.0,
                    al,
                );
            }
            _ => {}
        }
    }
}
