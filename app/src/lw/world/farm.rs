//! Farm (REF L969-1018) and `EVD.farm`.

use super::common::{sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk};
use super::evfx::{dir_of, ebird, env, ep, er};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

#[derive(Default)]
pub struct Farm {
    wk: Wk,
    tb: f64,
    wm: f64,
}

impl Farm {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("tractor", 1500.0, 40.0).ok(|q| q.day && !q.rain),
    EvDef::new("cat", 900.0, 6.0),
    EvDef::new("crows", 600.0, 10.0).ok(|q| q.day),
    EvDef::new("owl", 1800.0, 8.0).nat().ok(|q| q.night),
];

fn ra(x: f64) -> f64 {
    m::round(39.0 + 2.0 * m::sin(x * 0.05 + 0.5) + 1.2 * m::sin(x * 0.13))
}
fn rb(x: f64) -> f64 {
    m::round(46.0 + 2.5 * m::sin(x * 0.04 + 2.0) + 1.2 * m::sin(x * 0.11))
}
fn rc(x: f64) -> f64 {
    m::round(54.0 + 1.8 * m::sin(x * 0.06 + 4.0) + m::sin(x * 0.17))
}

impl World for Farm {
    fn id(&self) -> &'static str {
        "farm"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 36.0;
        let sa = k.sa;
        sky_fill(cv, &k, 0.0, hy + 2.0, 8, None);
        w_stars(cv, &k, 0.0, 30.0, 40, 29, None);
        w_body(cv, &k, Some(40.0));
        w_clouds(cv, &k, 0.0, None);
        let hc = mix(w_tone(&k, hex("#5a8a7a")), k.sky[2], 0.3);
        for xi in 0..W {
            let x = xi as f64;
            let h = m::round(4.0 + 2.0 * m::sin(x * 0.05 + 2.0) + m::sin(x * 0.14));
            cv.vl(x, 36.0 - h, (h + 4.0) as i32, hc, 1.0);
        }
        let snow_mix = |col: Rgb| -> Rgb {
            if sa > 0.05 {
                mix(col, hex("#e8f0ff"), sa * 0.85)
            } else {
                col
            }
        };
        let wsp = 0.8 + k.wind * 0.18;
        let wamp = 0.35 + k.wf * 0.65;
        let wa = w_tone(&k, hex("#b8902c"));
        let wa2 = w_tone(&k, hex("#f0d060"));
        let gb = w_tone(&k, hex("#4a9a3a"));
        let gb2 = w_tone(&k, hex("#3e8a34"));
        let pc = [
            w_tone(&k, hex("#6a4a30")),
            w_tone(&k, hex("#7a5a3a")),
            w_tone(&k, hex("#5a3a28")),
        ];
        for xi in 0..W {
            let x = xi as f64;
            let mut y = ra(x);
            while y < rb(x) {
                let wv = (m::sin(x * 0.35 - t * wsp + y * 0.5) * 0.5 + 0.5) * wamp;
                cv.px(
                    x,
                    y,
                    snow_mix(mix(
                        wa,
                        wa2,
                        wv * 0.9 + if hsh(x * 5.0 + y) > 0.85 { -0.15 } else { 0.0 },
                    )),
                    1.0,
                );
                y += 1.0;
            }
        }
        // turbine
        self.tb += k.dt * (0.4 + k.wind * 0.1);
        cv.vl(113.0, 28.0, 12, w_tone(&k, hex("#e8ecf4")), 1.0);
        for i in 0..3 {
            let an = self.tb + i as f64 * 2.094;
            cv.line(
                113.0,
                28.0,
                113.0 + m::cos(an) * 7.0,
                28.0 + m::sin(an) * 7.0,
                w_tone(&k, hex("#f4f6fa")),
                1.0,
            );
        }
        cv.px(113.0, 28.0, hex("#9aa4b8"), 1.0);
        for xi in 0..W {
            let x = xi as f64;
            let mut y = rb(x);
            while y < rc(x) {
                let c = if ((x + y * 2.0) as i64 >> 2) & 1 == 1 {
                    mix(gb, gb2, 0.0)
                } else {
                    mix(gb2, hex("#ffffff"), k.wf * 0.06)
                };
                cv.px(x, y, snow_mix(c), 1.0);
                y += 1.0;
            }
        }
        // barn + silo + house
        let br = w_tone(&k, hex("#b83a2a"));
        let brd = scl(br, 0.78);
        let tr = w_tone(&k, hex("#f0e8dc"));
        cv.rect(8.0, 42.0, 20, 9, br, 1.0);
        let mut x = 8.0;
        while x < 28.0 {
            cv.vl(x, 42.0, 9, brd, 1.0);
            x += 3.0;
        }
        let rf = w_tone(&k, hex("#4a3a4a"));
        for i in 0..4 {
            let fi = i as f64;
            cv.hl(8.0 - fi, 41.0 - fi, 20 + i * 2, rf, 1.0);
        }
        cv.hl(5.0, 41.0, 26, rf, 1.0);
        for i in 0..5 {
            cv.hl(9.0 + i as f64, 36.0 + i as f64, 18 - i * 2, rf, 1.0);
        }
        if sa > 0.25 {
            for i in 0..5 {
                cv.hl(
                    9.0 + i as f64,
                    36.0 + i as f64,
                    18 - i * 2,
                    hex("#eef4ff"),
                    0.9 * sa,
                );
            }
        }
        cv.rect(14.0, 44.0, 8, 7, tr, 1.0);
        cv.rect(15.0, 45.0, 6, 5, br, 1.0);
        cv.line(15.0, 45.0, 20.0, 49.0, tr, 1.0);
        cv.line(20.0, 45.0, 15.0, 49.0, tr, 1.0);
        cv.rect(
            16.0,
            39.0,
            3,
            2,
            if k.lights { p::GLOW } else { hex("#2a3a5a") },
            1.0,
        );
        if k.lights {
            cv.halo(17.0, 40.0, 4.0, hex("#ff9a30"), 0.4);
            for x in 13..23 {
                cv.addpx(x as f64, 51.0, hex("#ffa040"), 0.2);
            }
        }
        cv.rect(30.0, 38.0, 5, 13, w_tone(&k, hex("#aab4c4")), 1.0);
        cv.vl(30.0, 38.0, 13, w_tone(&k, hex("#cdd6e4")), 1.0);
        cv.disc(32.0, 38.0, 2.0, w_tone(&k, hex("#7a8498")), 1.0);
        cv.rect(40.0, 45.0, 12, 6, w_tone(&k, hex("#eadfc8")), 1.0);
        for i in 0..4 {
            cv.hl(
                39.0 + i as f64,
                41.0 + i as f64,
                14 - 2 * i,
                w_tone(&k, hex("#4a6a58")),
                1.0,
            );
        }
        let win = if k.lights { p::GLOW } else { hex("#2a3a5a") };
        cv.rect(42.0, 46.0, 2, 2, win, 1.0);
        cv.rect(47.0, 46.0, 2, 2, win, 1.0);
        if k.lights {
            cv.halo(43.0, 47.0, 3.0, hex("#ff9a30"), 0.35);
            cv.halo(48.0, 47.0, 3.0, hex("#ff9a30"), 0.35);
        }
        // windmill
        self.wm += k.dt * (0.15 + k.wind * 0.12);
        let (mx, my) = (82.0, 26.0);
        let steel = w_tone(&k, hex("#5a6070"));
        cv.line(mx - 4.0, 51.0, mx - 1.0, my + 2.0, steel, 1.0);
        cv.line(mx + 4.0, 51.0, mx + 1.0, my + 2.0, steel, 1.0);
        cv.line(mx - 3.0, 45.0, mx + 3.0, 45.0, steel, 0.8);
        cv.line(mx - 2.0, 38.0, mx + 2.0, 38.0, steel, 0.8);
        cv.line(mx - 3.0, 45.0, mx + 1.0, 38.0, steel, 0.6);
        cv.line(mx + 3.0, 45.0, mx - 1.0, 38.0, steel, 0.6);
        cv.line(mx, my, mx + 9.0, my, w_tone(&k, hex("#8a94a8")), 1.0);
        cv.rect(mx + 8.0, my - 2.0, 4, 4, w_tone(&k, hex("#c04a3a")), 1.0);
        for i in 0..8 {
            let an = self.wm + i as f64 * TAU / 8.0;
            cv.line(
                mx,
                my,
                mx + m::cos(an) * 7.5,
                my + m::sin(an) * 7.5,
                if i % 2 == 1 {
                    w_tone(&k, hex("#f4f6fa"))
                } else {
                    w_tone(&k, hex("#cfd6e4"))
                },
                1.0,
            );
        }
        cv.disc(mx, my, 1.0, hex("#8a94a8"), 1.0);
        for xi in 0..W {
            let x = xi as f64;
            let mut y = rc(x);
            while y < H as f64 {
                let idx = ((y as i64 + (xi as i64 >> 3)) % 3) as usize;
                cv.px(x, y, snow_mix(pc[idx]), 1.0);
                y += 1.0;
            }
        }
        // fence
        let fc = w_tone(&k, hex("#c8b898"));
        for x in 62..W {
            if x == 63 || x == 64 {
                continue;
            }
            cv.px(x as f64, 56.0, fc, 1.0);
            cv.px(x as f64, 59.0, fc, 1.0);
        }
        let mut x = 66;
        while x < W {
            cv.vl(x as f64, 54.0, 8, fc, 1.0);
            if sa > 0.25 {
                cv.px(x as f64, 53.0, hex("#eef4ff"), 1.0);
            }
            x += 7;
        }
        if sa > 0.25 {
            cv.hl(62.0, 55.0, W as i32 - 62, hex("#eef4ff"), 0.7 * sa);
        }
        w_haze(cv, &k, 40, 8, None, Some(0.7));
        w_precip(cv, &k, &mut self.wk, f.amb, 44.0, 62.0, false);
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "tractor" => dir_of(a, ev),
            "cat" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 24.0, 40.0)
                } else {
                    r_i(ev, 48.0, 56.0)
                };
            }
            "crows" => {
                dir_of(a, ev);
                a.y = r_r(ev, 22.0, 30.0);
                let d = a.dir;
                let mut v: Vec<(f64, f64, f64)> = Vec::with_capacity(3);
                for (ox, oy) in [(0.0, 0.0), (-5.0, 2.0), (-3.0, -3.0)] {
                    let ph = r_r(ev, 0.0, 6.0);
                    v.push((ox * d, oy, ph));
                }
                a.set_ext(v);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "tractor" => {
                let x = m::round(if a.dir > 0.0 {
                    -12.0 + pr * 128.0
                } else {
                    112.0 - pr * 128.0
                });
                let y = 51.0;
                let pos = a.dir > 0.0;
                let sel = |a: f64, b: f64| if pos { a } else { b };
                er(cv, x, y - 3.0, 8, 3, hex("#c8302a"), 1.0);
                er(cv, x + sel(0.0, 3.0), y - 6.0, 4, 3, hex("#a02020"), 1.0);
                ep(cv, x + sel(1.0, 4.0), y - 5.0, hex("#8fc8ff"), 1.0);
                let wx = x - sel(1.0, -7.0);
                er(cv, wx, y - 1.0, 5, 5, hex("#1a1a22"), 1.0);
                ep(cv, wx + 2.0, y + 1.0, hex("#6a6a7a"), 1.0);
                er(cv, x + sel(6.0, 0.0), y, 3, 3, hex("#1a1a22"), 1.0);
                ep(cv, x + sel(7.0, 1.0), y + 1.0, hex("#6a6a7a"), 1.0);
                ep(cv, x + sel(7.0, 1.0), y - 5.0, hex("#3a3a42"), 1.0);
            }
            "cat" => {
                let x = m::round(a.x + a.dir * 24.0 * pr);
                let al = env(pr, 0.08, 0.92);
                let col = if q.night {
                    hex("#2a2a3a")
                } else {
                    hex("#e08a3a")
                };
                let fl = ((m::floor(a.tt * 4.0) as i64) % 2) as f64;
                let d = a.dir;
                er(cv, x - 1.0, 49.0, 4, 2, col, al);
                er(cv, x + 2.0 * d, 48.0, 2, 2, col, al);
                ep(cv, x + 2.0 * d, 47.0, col, al);
                ep(cv, x - 3.0 * d, 48.0 - fl, col, al);
                ep(cv, x - 2.0 * d, 48.0 - fl, col, al);
                ep(cv, x - 1.0, 51.0, col, al);
                ep(cv, x + 2.0, 51.0, col, al);
            }
            "crows" => {
                let lead = if a.dir > 0.0 {
                    -8.0 + pr * 120.0
                } else {
                    124.0 - pr * 120.0
                };
                for b in a.ext::<Vec<(f64, f64, f64)>>() {
                    ebird(
                        cv,
                        lead + b.0,
                        a.y + b.1 + m::sin(a.tt + b.2),
                        (m::floor(a.tt * 4.0 + b.2) as i64) % 2 == 0,
                        hex("#1a1c28"),
                        1.0,
                    );
                }
            }
            "owl" => {
                if pr < 0.2 {
                    let e = env(pr, 0.05, 0.19);
                    er(cv, 16.0, 40.0, 1, 1, hex("#ffe060"), e);
                    er(cv, 18.0, 40.0, 1, 1, hex("#ffe060"), e);
                } else {
                    let u = (pr - 0.2) / 0.8;
                    let x = 17.0 + u * 80.0;
                    let y = 39.0 - m::sin(u * 2.4) * 12.0 - u * 6.0;
                    ebird(
                        cv,
                        x,
                        y,
                        (m::floor(a.tt * 3.0) as i64) % 2 == 0,
                        hex("#d6deef"),
                        0.9,
                    );
                    ep(cv, x, y + 1.0, hex("#8a7a70"), 0.9);
                }
            }
            _ => {}
        }
    }
}
