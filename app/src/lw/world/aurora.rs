//! Aurora: Taiga Aurora (REF L1957-2003) and `EVD.aurora`.

use super::common::{
    mirror, pine, sky_fill, smoke, w_body, w_haze, w_precip, w_stars, w_tone, wk, Wk,
};
use super::evfx::{dir_of, env, ep, er, esp, in_zone, sil};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};

struct Bs {
    x: f64,
    y: f64,
}

struct AurSt {
    ph: f64,
    bs: Vec<Bs>,
}

#[derive(Default)]
pub struct Aurora {
    wk: Wk,
    st: Option<AurSt>,
}

impl Aurora {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("corona", 1200.0, 30.0)
        .night()
        .ok(|q| q.night && q.clear),
    EvDef::new("fox", 900.0, 20.0),
    EvDef::new("moose", 1800.0, 40.0).night().ok(|q| q.dusk),
    EvDef::new("sat", 720.0, 25.0)
        .nat()
        .ok(|q| q.night && q.clear),
];

impl World for Aurora {
    fn id(&self) -> &'static str {
        "aurora"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let (t, dt) = (k.t, k.dt);
        if self.st.is_none() {
            self.st = Some(AurSt {
                ph: r_r(&mut *f.ev, 0.0, 20.0),
                bs: Vec::new(),
            });
        }
        let st = self.st.as_mut().expect("aurora state");
        let a_k = clamp((-0.03 - k.el) * 4.5, 0.0, 1.0)
            * match o.wx {
                Wx::Clear => 1.0,
                Wx::Snow => 0.35,
                Wx::Storm => 0.15,
                _ => 0.0,
            };
        let el = k.el;
        sky_fill(
            cv,
            &k,
            0.0,
            50.0,
            8,
            Some(&|col, _| {
                if el > 0.3 {
                    mix(col, hex("#eef3ff"), 0.35)
                } else {
                    col
                }
            }),
        );
        w_stars(cv, &k, 0.0, 36.0, 70, 47, Some(1.0));
        w_body(cv, &k, Some(40.0));
        let bo = f
            .ev_of("corona")
            .map_or(1.0, |c| 1.0 + 0.25 * env(c.p, 0.4, 0.7));
        let fold = 0.5 + k.wf * 2.5;
        let hz = 1.0 - o.haze * 0.6;
        if a_k > 0.02 || o.wx == Wx::Cloudy {
            for xi in 0..W {
                let x = xi as f64;
                let yb = 29.0
                    + 4.0 * m::sin(x * 0.08 - t * fold * 0.5 + st.ph)
                    + 3.0 * m::sin(x * 0.19 + t * fold * 0.35);
                let ray = 0.5
                    + 0.5
                        * m::sin(
                            x * 0.45 + 2.2 * m::sin(x * 0.07 + t * 0.3 * fold) - t * 2.5 * 0.6,
                        );
                let yt = 6.0 + 3.0 * m::sin(x * 0.05 + t * 0.2);
                let mut y = m::floor(yt);
                while y <= yb {
                    let v = f64::max(0.0, (y - yt) / (yb - yt));
                    let prof = m::pow(v, 1.6) * (0.4 + 0.6 * ray);
                    let zk = if in_zone(xi as i32, y as i32) {
                        0.35
                    } else {
                        1.0
                    };
                    let mut a = a_k * bo * prof * zk;
                    a = m::round(a * 6.0) / 6.0;
                    if a >= 0.04 {
                        let mut col = if v > 0.9 {
                            mix(hex("#e0457b"), hex("#34c27e"), 0.3)
                        } else {
                            mix(hex("#3b82f6"), hex("#34c27e"), clamp(v * 1.4, 0.0, 1.0))
                        };
                        if v > 0.82 {
                            col = mix(col, hex("#e0457b"), (v - 0.82) / 0.18 * 0.8);
                        }
                        col = mix(col, hex("#8fa0c0"), (1.0 - hz) * 0.8);
                        cv.addpx(x, y, col, f64::min(1.0, a * 1.15));
                    }
                    y += 1.0;
                }
            }
        }
        if o.wx == Wx::Cloudy {
            for y in 4..38 {
                let step = m::floor(y as f64 / 5.0);
                let gcol = mix(
                    hex("#3a4260"),
                    hex("#8a93a8"),
                    step / 8.0 * (0.6 + 0.4 * k.day_f),
                );
                for x in 0..W {
                    if hsh(step * 9.0 + m::floor(x as f64 / 11.0) * 0.7) > 0.25 {
                        cv.px(x as f64, y as f64, gcol, 0.8);
                    }
                }
            }
        }
        if k.el > 0.1 {
            for i in 0..30 {
                let fi = i as f64;
                let gx = m::floor(hsh(fi * 3.3) * 94.0);
                let gy = 4.0 + m::floor(hsh(fi * 7.7) * 36.0);
                let tw = f64::max(0.0, m::sin(t * 2.0 + fi * 2.1));
                if tw > 0.6 {
                    cv.px(gx, gy, hex("#ffffff"), 0.6 * (tw - 0.6) * 2.5);
                }
            }
        }
        for y in 49..51 {
            cv.hl(
                0.0,
                y as f64,
                W as i32,
                mix(hex("#d6deef"), hex("#4a5a88"), k.night_f * 0.55),
                0.6,
            );
        }
        let sc = mix(hex("#1f5566"), hex("#0d2630"), k.night_f * 0.6);
        let sn = if k.sa > 0.3 || k.el > 0.3 {
            Some(hex("#e8f0ff"))
        } else {
            None
        };
        let mut x = 2.0;
        while x < W as f64 + 5.0 {
            pine(
                cv,
                x,
                50.0,
                8 + m::floor(hsh(x * 1.3) * 4.0) as i32,
                sc,
                None,
                m::sin(k.sw + x) * k.wf * 1.5,
                if k.sa > 0.3 { sn } else { None },
            );
            x += 5.0;
        }
        cv.rect(72.0, 44.0, 14, 6, w_tone(&k, hex("#6a4a3a")), 1.0);
        for i in 0..4 {
            cv.hl(
                71.0 + i as f64,
                41.0 + i as f64,
                16 - 2 * i,
                w_tone(&k, hex("#2a2a3a")),
                1.0,
            );
        }
        if sn.is_some() {
            for i in 0..4 {
                cv.hl(
                    71.0 + i as f64,
                    40.0 + i as f64,
                    16 - 2 * i,
                    hex("#e8f0ff"),
                    0.9,
                );
            }
        }
        let wc = if o.lights { p::GLOW } else { hex("#1c2448") };
        cv.rect(75.0, 46.0, 2, 2, wc, 1.0);
        cv.rect(81.0, 46.0, 2, 2, wc, 1.0);
        cv.rect(78.0, 47.0, 2, 3, hex("#2a1a1a"), 1.0);
        cv.rect(82.0, 38.0, 2, 4, hex("#4a3a3a"), 1.0);
        if o.lights {
            cv.halo(76.0, 47.0, 4.0, p::GLOW, 0.35);
            cv.halo(82.0, 47.0, 4.0, p::GLOW, 0.35);
            smoke(cv, &k, &mut self.wk, 83.0, 38.0, hex("#c8d0e0"));
        }
        let lake = mix(mix(k.sky[2], hex("#1a3a5a"), 0.55), hex("#d6deef"), 0.15);
        for y in 51..H {
            cv.hl(0.0, y as f64, W as i32, lake, 1.0);
        }
        mirror(cv, &k, 40.0, 51.0, 0.3, hex("#2a4a7a"), 0.3, Some(0.8));
        let mut y = 52;
        while y < H {
            for x in 0..W {
                if hsh(x as f64 * 5.0 + y as f64 * 3.0) > 0.96 {
                    cv.px(x as f64, y as f64, hex("#eef4ff"), 0.3);
                }
            }
            y += 3;
        }
        for y in 51..H {
            for x in 0..W {
                if !k.cloudy && a_k < 0.02 && hsh(x as f64 + y as f64 * 17.0) > 0.985 {
                    cv.px(x as f64, y as f64, hex("#ffffff"), 0.5);
                }
            }
        }
        w_haze(cv, &k, 46, 6, None, Some(0.6));
        if k.storm {
            while st.bs.len() < 70 {
                let x = r_r(&mut *f.ev, -30.0, 100.0);
                let y = r_r(&mut *f.ev, -10.0, 60.0);
                st.bs.push(Bs { x, y });
            }
            for b in st.bs.iter_mut() {
                b.x += 34.0 * dt;
                b.y += 34.0 * dt;
                if b.y > 62.0 || b.x > 98.0 {
                    b.x = r_r(&mut *f.ev, -40.0, 60.0);
                    b.y = r_r(&mut *f.ev, -14.0, 0.0);
                }
                ep(cv, b.x, b.y, hex("#ffffff"), 0.85);
                ep(cv, b.x - 1.0, b.y - 1.0, hex("#d6deef"), 0.5);
            }
        } else {
            st.bs.clear();
            if k.snow {
                w_precip(cv, &k, &mut self.wk, f.amb, 46.0, 62.0, false);
            } else {
                self.wk.p.clear();
            }
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "fox" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 2.0, 12.0)
                } else {
                    r_i(ev, 70.0, 92.0)
                };
            }
            "moose" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 6.0, 30.0)
                } else {
                    r_i(ev, 50.0, 74.0)
                };
            }
            "sat" => {
                let x0 = r_r(ev, 2.0, 14.0);
                let y0 = r_r(ev, 26.0, 36.0);
                let s = r_r(ev, -0.4, 0.1);
                a.set_ext((x0, y0, s));
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "fox" => {
                let x = m::round(a.x + a.dir * 80.0 * pr);
                let y = 47.0;
                let fl = ((m::floor(a.tt * 3.0) as i64) % 2) as f64;
                let col = if q.night {
                    hex("#8a4a2a")
                } else {
                    hex("#d8602a")
                };
                let d = a.dir;
                let al = env(pr, 0.05, 0.95);
                er(cv, x - 2.0, y, 5, 2, col, al);
                er(cv, x + 2.0 * d, y - 1.0, 2, 2, col, al);
                ep(cv, x + 3.0 * d, y - 1.0, hex("#fff1dc"), al);
                er(cv, x - 4.0 * d, y, 3, 1, col, al);
                ep(cv, x - 5.0 * d, y, hex("#fff1dc"), al);
                ep(cv, x - 2.0 + fl * 3.0, y + 2.0, hex("#3a2a28"), al);
                ep(cv, x - 1.0 + fl * 2.0, y + 2.0, hex("#3a2a28"), al);
            }
            "moose" => {
                let x = m::round(a.x + a.dir * 40.0 * pr);
                let al = env(pr, 0.06, 0.94);
                esp(
                    cv,
                    &[
                        "#.#.......",
                        "###.......",
                        ".##...###.",
                        ".######### ",
                        "..########",
                        "..########",
                        "..#.#..#.#",
                        "..#.#..#.#",
                    ],
                    &[('#', sil(q))],
                    x,
                    44.0,
                    a.dir < 0.0,
                    al,
                );
            }
            "sat" => {
                let (x0, y0, s) = *a.ext::<(f64, f64, f64)>();
                let x = x0 + 4.0 * a.dur * pr * 0.96;
                let y = y0 + s * 4.0 * a.dur * pr * 0.4 - pr * 8.0;
                ep(cv, x, y, hex("#fff1dc"), 0.9 * env(pr, 0.04, 0.96));
            }
            _ => {}
        }
    }
}
