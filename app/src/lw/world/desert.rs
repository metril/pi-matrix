//! Desert (REF L817-878) and `EVD.desert`.

use super::common::{sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk, K};
use super::evfx::{dir_of, ebird, env, ep, esp, shoot_draw, shoot_start, Shoot};
use super::{hsh, wfbm, Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::{PI, TAU};

#[derive(Default)]
pub struct Desert {
    wk: Wk,
}

impl Desert {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("hawk", 600.0, 30.0).ok(|q| q.day),
    EvDef::new("devil", 900.0, 12.0).ok(|q| q.day && q.wind >= 8.0 && q.wind <= 25.0),
    EvDef::new("coyote", 1500.0, 20.0)
        .night()
        .ok(|q| q.dusk || q.night),
    EvDef::new("shoot", 900.0, 1.0)
        .nat()
        .ok(|q| q.night && q.clear),
];

const MESA_COLS: [&str; 5] = ["#e0905a", "#c8603a", "#b04e34", "#d07045", "#a04030"];

fn mesa(cv: &mut Canvas, k: &K, x0: f64, x1: f64, top: f64, base: f64, far: bool) {
    let cols: Vec<Rgb> = MESA_COLS
        .iter()
        .map(|s| crate::lw::gfx::color::hex(s))
        .collect();
    let mut yy = top;
    while yy < base {
        let d = yy - top;
        let ex = if d > 3.0 {
            m::floor((d - 3.0) * 0.45)
        } else {
            0.0
        };
        let xa = x0 - ex;
        let xb = x1 + ex;
        let mut xx = xa;
        while xx <= xb {
            let mut cc = if d == 0.0 {
                cols[0]
            } else {
                cols[1 + (m::floor(d / 2.0) as usize) % (cols.len() - 1)]
            };
            if xx - xa > (xb - xa) * 0.72 {
                cc = scl(cc, 0.76);
            }
            cv.px(
                xx,
                yy,
                if far {
                    mix(w_tone(k, cc), k.sky[2], 0.4)
                } else {
                    w_tone(k, cc)
                },
                1.0,
            );
            xx += 1.0;
        }
        yy += 1.0;
    }
}

fn cactus(cv: &mut Canvas, k: &K, cx: f64, by: f64, h: f64, la: f64, ra: f64) {
    let g = w_tone(k, hex("#3a8a4a"));
    let gl = w_tone(k, hex("#5aaa5a"));
    let gd = w_tone(k, hex("#1f5a35"));
    cv.rect(cx, by - h, 2, h as i32, g, 1.0);
    cv.vl(cx, by - h, h as i32, gl, 1.0);
    cv.vl(cx + 1.0, by - h + 2.0, h as i32 - 2, gd, 1.0);
    cv.px(cx, by - h - 1.0, g, 1.0);
    cv.px(cx + 1.0, by - h - 1.0, g, 1.0);
    if la != 0.0 {
        cv.hl(cx - 3.0, by - la, 3, g, 1.0);
        cv.vl(cx - 3.0, by - la - 4.0, 5, g, 1.0);
        cv.px(cx - 3.0, by - la - 5.0, gl, 1.0);
    }
    if ra != 0.0 {
        cv.hl(cx + 2.0, by - ra, 3, g, 1.0);
        cv.vl(cx + 4.0, by - ra - 3.0, 4, g, 1.0);
        cv.px(cx + 4.0, by - ra - 4.0, gl, 1.0);
    }
    if k.sa > 0.25 {
        cv.px(cx, by - h - 1.0, hex("#eef4ff"), 1.0);
        cv.px(cx + 1.0, by - h - 1.0, hex("#eef4ff"), 1.0);
    }
}

impl World for Desert {
    fn id(&self) -> &'static str {
        "desert"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 46.0;
        let tint = |col: Rgb, tt: f64| {
            mix(
                col,
                hex("#ff9a50"),
                k.dusk_f * 0.35 * tt + k.day_f * 0.06 * tt,
            )
        };
        sky_fill(cv, &k, 0.0, hy, 8, Some(&tint));
        w_stars(cv, &k, 0.0, 44.0, 120, 13, None);
        let sa = clamp((0.0 - k.el) * 3.0, 0.0, 1.0) * if k.cloudy { 0.2 } else { 1.0 };
        if sa > 0.04 {
            for y in 0..46 {
                for x in 0..W {
                    let (xf, yf) = (x as f64, y as f64);
                    let dd = (yf - (52.0 - 0.45 * xf)) * 0.84;
                    let dens = m::exp(-dd * dd / 60.0);
                    if dens > 0.05 {
                        let nn = wfbm(xf * 0.13, yf * 0.13);
                        if bayer(x as i32, y) < dens * (0.25 + nn * 1.0) {
                            cv.px(xf, yf, mix(hex("#7a62b8"), hex("#e0d8ff"), nn), sa * 0.55);
                        }
                    }
                }
            }
        }
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, -2.0, None);
        mesa(cv, &k, 6.0, 26.0, 33.0, 47.0, true);
        mesa(cv, &k, 36.0, 48.0, 37.0, 47.0, true);
        mesa(cv, &k, 110.0, 122.0, 31.0, 47.0, true);
        mesa(cv, &k, 70.0, 84.0, 27.0, 49.0, false);
        mesa(cv, &k, 52.0, 58.0, 36.0, 49.0, false);
        if k.sa > 0.25 {
            cv.hl(70.0, 27.0, 15, hex("#eef4ff"), 1.0);
            cv.hl(6.0, 33.0, 21, hex("#eef4ff"), 0.8);
        }
        for yi in 46..H {
            let y = yi as f64;
            let tt = (y - 46.0) / 17.0;
            for xi in 0..W {
                let x = xi as f64;
                cv.px(
                    x,
                    y,
                    if (x * 5.0 + y * 9.0) % 13.0 == 0.0 {
                        w_tone(&k, hex("#b8844a"))
                    } else {
                        w_tone(&k, mix(hex("#f0c888"), hex("#d4a060"), tt))
                    },
                    1.0,
                );
            }
        }
        if k.sa > 0.25 {
            for yi in 46..H {
                let y = yi as f64;
                for xi in 0..W {
                    let x = xi as f64;
                    if hsh(x + y * 3.0) < k.sa * 0.7 {
                        cv.px(x, y, hex("#e8f0ff"), 0.8);
                    }
                }
            }
        }
        // heat shimmer
        let hot_t = k.day_f * (if k.wx == Wx::Clear { 1.0 } else { 0.0 }) * (1.0 - k.haze * 0.3);
        let s = &mut self.wk;
        s.hot += (hot_t - s.hot) * (1.0 - m::exp(-k.dt * 1.5));
        let hot = s.hot;
        if hot > 0.05 {
            for yi in 37..53 {
                let y = yi as f64;
                let amp = hot * 1.7 * f64::max(0.0, 1.0 - f64::abs(y - 46.0) / 8.0);
                let sh = m::round(m::sin(y * 1.1 + t * 3.5) * amp);
                if sh != 0.0 {
                    let row: Vec<Rgb> = (0..W).map(|x| cv.getpx(x as f64, y)).collect();
                    for x in 0..W {
                        let q = row[clamp(x as f64 - sh, 0.0, (W - 1) as f64) as usize];
                        cv.px(x as f64, y, q, 1.0);
                    }
                }
                if yi > 43 && yi < 49 {
                    for x in 0..W as i32 {
                        if bayer(x + m::floor(t * 6.0) as i32, yi) < hot * 0.12 {
                            cv.px(x as f64, y, hex("#fff0c8"), 0.25);
                        }
                    }
                }
            }
        }
        cactus(cv, &k, 28.0, 62.0, 19.0, 11.0, 8.0);
        cactus(cv, &k, 112.0, 60.0, 15.0, 0.0, 7.0);
        cactus(cv, &k, 50.0, 57.0, 11.0, 6.0, 0.0);
        // adobe + string lights
        let ad = w_tone(&k, hex("#c89870"));
        cv.rect(88.0, 51.0, 14, 7, ad, 1.0);
        cv.hl(87.0, 50.0, 16, scl(ad, 0.8), 1.0);
        for i in 0..3 {
            cv.px(89.0 + (i * 5) as f64, 49.0, hex("#7a5a40"), 1.0);
        }
        cv.rect(
            91.0,
            53.0,
            3,
            3,
            if k.lights { p::GLOW } else { hex("#2a3a5a") },
            1.0,
        );
        cv.rect(
            97.0,
            54.0,
            3,
            4,
            if k.lights {
                hex("#ffb040")
            } else {
                hex("#4a3a30")
            },
            1.0,
        );
        cv.vl(107.0, 47.0, 11, hex("#4a3a2a"), 1.0);
        if k.lights {
            cv.halo(92.0, 54.0, 5.0, hex("#ff9a30"), 0.4);
            cv.halo(98.0, 56.0, 4.0, hex("#ff9a30"), 0.3);
            for i in 0..4 {
                let fi = i as f64;
                let bx2 = 103.0 + fi;
                let by2 = 50.0 - m::round(m::sin(fi / 3.0 * PI) * -1.5) - fi * 0.6;
                cv.px(bx2, by2, hex("#ffe090"), 1.0);
                cv.halo(bx2, m::round(by2), 2.0, hex("#ffc860"), 0.5);
            }
        }
        // tumbleweed
        let s = &mut self.wk;
        s.tw += k.dt * (2.0 + k.wind * 1.6);
        let mut twx = (s.tw % 170.0) - 20.0;
        let twy = 58.0 - f64::abs(m::sin(s.tw * 0.3)) * (1.0 + k.wf * 3.0);
        if twx > 60.0 && twx < 64.0 {
            twx = 66.0;
        }
        cv.ring(
            m::round(twx),
            m::round(twy),
            2.0,
            w_tone(&k, hex("#a07a46")),
            1.0,
            0.0,
        );
        cv.px(twx, twy, w_tone(&k, hex("#7a5a30")), 1.0);
        cv.px(twx - 1.0, twy - 1.0, w_tone(&k, hex("#7a5a30")), 1.0);
        w_haze(
            cv,
            &k,
            46,
            9,
            Some(mix(hex("#e8c080"), hex("#8a6a98"), k.night_f)),
            Some(1.0),
        );
        w_precip(cv, &k, &mut self.wk, f.amb, 48.0, 62.0, false);
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "hawk" => a.x = r_r(ev, 0.0, TAU),
            "devil" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 6.0, 22.0)
                } else {
                    r_i(ev, 60.0, 84.0)
                };
            }
            "coyote" => a.x = r_i(ev, 72.0, 78.0),
            "shoot" => a.set_ext(shoot_start(ev)),
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "hawk" => {
                let an = a.x + a.tt * 3.6 / 16.0;
                let x = 70.0 + 16.0 * m::cos(an);
                let y = 24.0 + 6.0 * m::sin(an);
                let up = (m::floor(a.tt * 0.8) as i64) % 2 == 0;
                let al = env(pr, 0.06, 0.94);
                let c = hex("#3a2a22");
                let dy = if up { -1.0 } else { 1.0 };
                ebird(cv, x, y, up, c, al);
                ep(cv, x - 3.0, y + dy, c, al);
                ep(cv, x + 3.0, y + dy, c, al);
                ep(cv, x + 2.0, y + 1.0, hex("#c8602a"), al);
            }
            "devil" => {
                let bx = a.x + a.dir * 72.0 * pr;
                let al = env(pr, 0.1, 0.9);
                for i in 0..16 {
                    let h = i as f64 * 0.85;
                    let ph = a.tt * 7.0 + i as f64 * 0.7;
                    let rad = 1.0 + h * 0.28;
                    ep(
                        cv,
                        bx + m::sin(ph) * rad + h * 0.2 * a.dir,
                        59.0 - h,
                        hex("#e8c080"),
                        al * (0.5 + 0.4 * m::cos(ph) * 0.5 + 0.1),
                    );
                    ep(
                        cv,
                        bx - m::sin(ph) * rad * 0.7 + h * 0.2 * a.dir,
                        59.0 - h,
                        hex("#c8a060"),
                        al * 0.5,
                    );
                }
            }
            "coyote" => {
                let al = env(pr, 0.1, 0.9);
                let how = pr > 0.3 && pr < 0.7;
                let col = if q.night {
                    hex("#0a0f20")
                } else {
                    hex("#2a1a2a")
                };
                esp(
                    cv,
                    &[
                        "..........",
                        if how { "......##.." } else { ".......#.." },
                        ".....###..",
                        ".#######..",
                        ".#######..",
                        ".#.#.#.#..",
                    ],
                    &[('#', col)],
                    a.x,
                    22.0,
                    false,
                    al,
                );
                ep(cv, a.x - 1.0, 24.0, col, al);
                ep(cv, a.x - 2.0, 25.0, col, al);
            }
            "shoot" => shoot_draw(cv, a.ext::<Shoot>(), pr, false, 0.0),
            _ => {}
        }
    }
}
