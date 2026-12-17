//! Rail: Prairie Line (REF L1816-1868) and `EVD.rail` (incl. TRAIN).

use super::alpine::snow_mix_c;
use super::common::{sky_fill, w_body, w_clouds, w_precip, w_stars, w_tone, wk, Wk};
use super::evfx::{dir_of, ebird, env, ep, er, ering, leg_flip};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::{PI, TAU};

const POLEX: [i32; 5] = [16, 40, 64, 88, 112];

#[derive(Default)]
pub struct Rail {
    wk: Wk,
}

impl Rail {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Phs {
    vx: f64,
    vy: f64,
}

static EVD: [EvDef; 4] = [
    EvDef::new("freight", 720.0, 20.0).night(),
    EvDef::new("tumble", 600.0, 10.0).ok(|q| q.wind > 15.0),
    EvDef::new("heat", 1080.0, 2.0).ok(|q| q.storm || q.night),
    EvDef::new("pheasant", 1200.0, 3.0).ok(|q| q.day),
];

impl World for Rail {
    fn id(&self) -> &'static str {
        "rail"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 42.0;
        sky_fill(
            cv,
            &k,
            0.0,
            hy + 1.0,
            8,
            Some(&|col, tt| mix(col, hex("#ff9a50"), k.dusk_f * 0.25 * tt)),
        );
        w_stars(cv, &k, 0.0, 36.0, 40, 41, None);
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, -2.0, None);
        if k.cloudy {
            let mut ac = mix(
                mix(p::CLOUD, hex("#ffb08a"), k.dusk_f * 0.4),
                hex("#4a5aa0"),
                k.night_f * 0.7,
            );
            let mut sh = mix(p::SHADE, hex("#2f3a78"), k.night_f * 0.5);
            if k.storm {
                ac = mix(ac, hex("#59627e"), 0.6);
                sh = mix(sh, hex("#3a4268"), 0.5);
            }
            let ax = 40.0;
            cv.sprite(
                &[
                    ".......########.......",
                    "....#############.....",
                    "..###################.",
                    "########################",
                    "..sssssssssssssssssss..",
                    ".....sssssssssssss.....",
                ],
                &[('#', ac), ('s', sh)],
                ax,
                34.0,
                false,
                1.0,
            );
            cv.rect(ax + 8.0, 40.0, 8, 3, sh, 0.7);
        }
        let g1 = w_tone(&k, hex("#34c27e"));
        let g2 = w_tone(&k, hex("#6ae09a"));
        let spd = 0.8 + k.wind * 0.22;
        let amp = 0.3 + k.wf * 0.7;
        for y in hy as i32..H as i32 {
            let d = (y as f64 - hy) / 22.0;
            for x in 0..W {
                let (fx, fy) = (x as f64, y as f64);
                let rp = (m::sin(fx * (0.16 + d * 0.04) - t * spd + fy * 0.5) * 0.5 + 0.5) * amp;
                let row = if (y - hy as i32) % 3 == 0 { -0.12 } else { 0.0 };
                cv.px(
                    fx,
                    fy,
                    snow_mix_c(
                        &k,
                        mix(
                            g1,
                            g2,
                            clamp(rp * (1.0 - k.sa * 0.9) + row + d * 0.1, 0.0, 1.0),
                        ),
                        0.95,
                    ),
                    1.0,
                );
            }
        }
        cv.hl(0.0, 49.0, W as i32, hex("#2a3550"), 1.0);
        cv.hl(0.0, 52.0, W as i32, hex("#2a3550"), 1.0);
        let mut x = 1.0;
        while x < W as f64 {
            for (dx, yy) in [(0.0, 50.0), (0.0, 51.0), (1.0, 50.0), (1.0, 51.0)] {
                cv.px(x + dx, yy, hex("#1f5566"), 1.0);
            }
            x += 5.0;
        }
        cv.hl(0.0, 53.0, W as i32, hex("#1a2438"), 0.6);
        let ev = w_tone(&k, hex("#8fa0c0"));
        cv.rect(76.0, 28.0, 7, 15, ev, 1.0);
        cv.vl(76.0, 28.0, 15, scl(ev, 1.12), 1.0);
        cv.vl(82.0, 28.0, 15, scl(ev, 0.78), 1.0);
        cv.rect(77.0, 24.0, 5, 4, scl(ev, 0.9), 1.0);
        cv.hl(76.0, 23.0, 7, scl(ev, 0.7), 1.0);
        cv.rect(83.0, 36.0, 6, 7, scl(ev, 0.85), 1.0);
        cv.hl(83.0, 35.0, 6, scl(ev, 0.7), 1.0);
        cv.rect(
            79.0,
            31.0,
            2,
            2,
            if o.lights { p::GLOW } else { scl(ev, 0.55) },
            1.0,
        );
        let wall = w_tone(&k, hex("#c8a888"));
        cv.rect(20.0, 38.0, 9, 5, wall, 1.0);
        for i in 0..4 {
            cv.hl(
                19.0 + i as f64,
                35.0 + i as f64,
                11 - 2 * i,
                w_tone(&k, hex("#7a3a3a")),
                1.0,
            );
        }
        cv.rect(
            22.0,
            39.0,
            2,
            2,
            if o.lights { p::GLOW } else { hex("#2a3550") },
            1.0,
        );
        cv.rect(26.0, 40.0, 2, 3, hex("#4a3a30"), 1.0);
        if o.lights {
            cv.halo(23.0, 40.0, 4.0, p::GLOW, 0.4);
            cv.px(25.0, 38.0, hex("#ffe8a0"), 1.0);
            cv.halo(25.0, 38.0, 3.0, p::GLOW, 0.45);
        }
        let pc = mix(hex("#1f5566"), hex("#0f2a34"), k.night_f * 0.5);
        for (i, &pxx) in POLEX.iter().enumerate() {
            let lean = m::round(m::sin(k.sw + i as f64) * k.wf * 0.8);
            let pxf = pxx as f64;
            cv.vl(pxf + lean, 33.0, 21, pc, 1.0);
            cv.vl(pxf + lean, 33.0, 21, pc, 1.0);
            cv.hl(pxf - 2.0 + lean, 34.0, 5, pc, 1.0);
            cv.hl(pxf - 1.0 + lean, 38.0, 3, pc, 1.0);
            if i < POLEX.len() - 1 {
                for wr in 0..2 {
                    let nx = POLEX[i + 1];
                    for x in pxx + 2..nx - 1 {
                        let u = (x - pxx) as f64 / (nx - pxx) as f64;
                        let sag = (2.5
                            + k.wf * 2.0
                            + m::sin(t * 1.4 + i as f64 + wr as f64) * k.wf * 1.4)
                            * m::sin(u * PI);
                        cv.px(
                            x as f64,
                            34.0 + wr as f64 * 4.0 + sag,
                            mix(hex("#2a3550"), hex("#8fa0c0"), 0.3 + k.night_f * 0.2),
                            0.9,
                        );
                    }
                }
            }
        }
        if o.haze > 0.04 {
            let off = (k.dr * 0.3) as i32;
            for y in 36..50 {
                for x in 0..W as i32 {
                    if bayer(x + off, y) < o.haze * 0.8 * (1.0 - f64::abs(y as f64 - 43.0) / 8.0) {
                        cv.px(
                            x as f64,
                            y as f64,
                            mix(hex("#e8d8b8"), hex("#e0905a"), k.dusk_f),
                            0.5,
                        );
                    }
                }
            }
        }
        if k.rain {
            let ft = m::floor(t * 14.0) as i64;
            let mut x = 34;
            while x < 78 {
                for y in 41..62i64 {
                    if (y * 2 + x * 3 + ft) % 7 < 2 {
                        cv.px(
                            x as f64 + m::floor((y - 41) as f64 * (0.2 + k.wf)),
                            y as f64,
                            p::RAIN,
                            0.25 + 0.4 * (y - 41) as f64 / 21.0,
                        );
                    }
                }
                x += 2;
            }
        }
        if k.snow {
            w_precip(cv, &k, &mut self.wk, f.amb, 44.0, 62.0, false);
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "freight" => {
                dir_of(a, ev);
                if q.np {
                    a.dur = f64::max(a.dur, 50.0);
                }
            }
            "tumble" => a.x = r_r(ev, -4.0, 6.0),
            "heat" => a.x = r_i(ev, 6.0, 56.0),
            "pheasant" => {
                a.x = r_i(ev, 20.0, 60.0);
                let b0 = Phs {
                    vx: r_r(ev, 9.0, 14.0),
                    vy: -r_r(ev, 9.0, 13.0),
                };
                let b1 = Phs {
                    vx: r_r(ev, 13.0, 19.0),
                    vy: -r_r(ev, 7.0, 11.0),
                };
                a.set_ext([b0, b1]);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "freight" => {
                let l = 46.0;
                let tot = 128.0 + l;
                let x = if a.dir > 0.0 {
                    -l + pr * (tot + 14.0)
                } else {
                    128.0 - pr * (tot + 14.0)
                };
                let lit = q.night || q.dusk || q.lights;
                let lamp = if lit { p::GLOW } else { hex("#ffe8a0") };
                for i in 0..5 {
                    let fi = i as f64;
                    let cx = m::round(if a.dir > 0.0 {
                        x + (4.0 - fi) * 9.0
                    } else {
                        x + fi * 9.0
                    });
                    if i == 0 {
                        er(cv, cx, 43.0, 10, 6, hex("#1f3a8a"), 1.0);
                        er(
                            cv,
                            cx + if a.dir > 0.0 { 6.0 } else { 0.0 },
                            41.0,
                            3,
                            2,
                            hex("#1f3a8a"),
                            1.0,
                        );
                        ep(
                            cv,
                            cx + if a.dir > 0.0 { 8.0 } else { 1.0 },
                            45.0,
                            lamp,
                            1.0,
                        );
                    } else {
                        er(cv, cx, 43.0, 8, 6, hex("#3b82f6"), 1.0);
                        cv.hl(cx, 43.0, 8, hex("#6ab0ff"), 1.0);
                        let mut w2 = 1.0;
                        while w2 < 8.0 {
                            ep(cv, cx + w2, 45.0, lamp, 1.0);
                            ep(cv, cx + w2 + 1.0, 45.0, lamp, 1.0);
                            w2 += 3.0;
                        }
                    }
                    ep(cv, cx + 1.0, 49.0, hex("#10182a"), 1.0);
                    ep(cv, cx + 6.0, 49.0, hex("#10182a"), 1.0);
                }
            }
            "tumble" => {
                let x = a.x + pr * 100.0;
                let y = 48.0 - f64::abs(m::sin(a.tt * 5.2)) * 5.0;
                let an = a.tt * 6.0;
                ering(cv, x, y, 2.0, 2.0, hex("#a07a46"), 1.0);
                ep(cv, x + m::cos(an), y + m::sin(an), hex("#6a4a2a"), 1.0);
                ep(cv, x - m::cos(an), y - m::sin(an), hex("#6a4a2a"), 1.0);
            }
            "heat" => {
                let ph = a.tt * 1.5;
                let al = if ph < 2.0 {
                    0.5 - 0.5 * m::cos(ph * TAU)
                } else {
                    0.0
                };
                for j in 0..5 {
                    for i in 0..18 {
                        let dx = (i - 9) as f64;
                        let dy = (j - 2) as f64;
                        if dx * dx / 81.0 + dy * dy / 6.0 < 1.0
                            && bayer(a.x as i32 + i, 33 + j) < 0.8
                        {
                            let (px, py) = (a.x + i as f64, 33.0 + j as f64);
                            ep(cv, px, py, hex("#4a5a88"), 0.55 * env(pr, 0.1, 0.9));
                            ep(cv, px, py, hex("#b8c4ff"), 0.3 * al);
                        }
                    }
                }
            }
            "pheasant" => {
                let tt = a.tt;
                for (i, b) in a.ext::<[Phs; 2]>().iter().enumerate() {
                    let x = a.x + b.vx * tt + i as f64 * 3.0;
                    let y = 46.0 + b.vy * tt + 4.0 * tt * tt;
                    ebird(cv, x, y, leg_flip(tt, 10.0), hex("#8a5a3a"), 1.0);
                    ep(cv, x + 3.0, y, hex("#1f5566"), 1.0);
                }
            }
            _ => {
                let _ = q;
            }
        }
    }
}
