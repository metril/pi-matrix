//! Snow village (REF L880-922, `VILL`) and `EVD.snowvillage`.

use super::common::{pine, sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk};
use super::evfx::{dir_of, ebird, ehalo, env, ep, er, win_blink};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_p, Rand};

#[derive(Default)]
pub struct Snowvillage {
    wk: Wk,
}

impl Snowvillage {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Vill {
    x: i32,
    w: i32,
    wh: i32,
    rh: i32,
    ch: i32,
    wc: &'static str,
}

const fn v(x: i32, w: i32, wh: i32, rh: i32, ch: i32, wc: &'static str) -> Vill {
    Vill {
        x,
        w,
        wh,
        rh,
        ch,
        wc,
    }
}

static VILL: [Vill; 6] = [
    v(3, 15, 8, 6, 11, "#8a4a3a"),
    v(21, 14, 10, 6, 0, "#5a6a8a"),
    v(40, 17, 8, 7, 4, "#a07a3a"),
    v(68, 15, 9, 6, 10, "#6a8a6a"),
    v(87, 14, 8, 6, 0, "#8a5a7a"),
    v(106, 16, 10, 7, 5, "#7a6a4a"),
];

const GY: f64 = 53.0;
/// REF's event code sees the module-level `GY` (skyline's ground line), not the draw-local one.
const EV_GY: f64 = 56.0;

static EVD: [EvDef; 4] = [
    EvDef::new("sled", 900.0, 10.0).ok(|q| q.day),
    EvDef::new("puff", 360.0, 5.0).ok(|q| q.lights),
    EvDef::new("bird", 600.0, 8.0).ok(|q| q.day),
    EvDef::new("win", 300.0, 1.0).night().ok(|q| q.night),
];

impl World for Snowvillage {
    fn id(&self) -> &'static str {
        "snowvillage"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let acc = f64::max(0.2, k.sa);
        sky_fill(cv, &k, 0.0, GY, 8, None);
        w_stars(cv, &k, 0.0, 36.0, 44, 17, None);
        w_body(cv, &k, Some(46.0));
        w_clouds(cv, &k, 0.0, None);
        let h1 = w_tone(&k, hex("#aab8d8"));
        let h2 = w_tone(&k, hex("#cdd8ee"));
        let snow_c = w_tone(&k, hex("#eef3ff"));
        for xi in 0..W {
            let x = xi as f64;
            let a = m::round(40.0 + 3.0 * m::sin(x * 0.07) + 2.0 * m::sin(x * 0.19 + 1.0));
            cv.vl(x, a, (GY - a) as i32, h1, 1.0);
            let b2 = m::round(46.0 + 2.5 * m::sin(x * 0.05 + 2.0) + m::sin(x * 0.2));
            cv.vl(x, b2, (GY - b2) as i32, h2, 1.0);
        }
        let tc = w_tone(&k, hex("#2a5a48"));
        let sn = Some(hex("#eef3ff"));
        for (px, h, ph) in [
            (36.0, 13, 0.0),
            (65.0, 11, 1.0),
            (84.0, 15, 2.0),
            (124.0, 13, 3.0),
        ] {
            pine(
                cv,
                px,
                54.0,
                h,
                tc,
                None,
                m::sin(k.sw + ph) * k.wf * 1.5,
                sn,
            );
        }
        cv.rect(0.0, GY, W as i32, H as i32 - GY as i32, snow_c, 1.0);
        for xi in 0..W {
            let x = xi as f64;
            for yi in GY as i32..H as i32 {
                if bayer(xi as i32, yi) < 0.18 && yi as f64 - GY > 2.0 {
                    cv.px(x, yi as f64, scl(snow_c, 0.9), 1.0);
                }
            }
        }
        for xi in 0..W {
            let x = xi as f64;
            if k.night_f > 0.3 && hsh(x * 9.0 + m::floor(t * 2.0) * 3.1) > 0.97 {
                cv.px(x, GY + 2.0 + m::floor(hsh(x) * 8.0), hex("#ffffff"), 1.0);
            }
        }
        let roof_c = w_tone(&k, hex("#3e3a5c"));
        let mut puffs: Vec<[f64; 2]> = Vec::new();
        for hs in VILL.iter() {
            let (hx, hw, whh, rhh) = (hs.x as f64, hs.w as f64, hs.wh as f64, hs.rh as f64);
            let wy = GY - whh;
            let half_w = (hs.w >> 1) as f64;
            let apx = hx + half_w;
            let apy = wy - rhh;
            let wc = w_tone(&k, hex(hs.wc));
            cv.rect(hx, wy, hs.w, hs.wh, wc, 1.0);
            cv.hl(hx, wy, hs.w, scl(wc, 0.8), 1.0);
            let half = half_w + 1.0;
            let slope = rhh / half;
            let mut xx = apx - half;
            while xx <= apx + half {
                let ys = apy + f64::abs(xx - apx) * slope;
                let yi = m::round(ys);
                cv.vl(xx, yi, (wy - yi + 1.0) as i32, roof_c, 1.0);
                let ph = m::round(acc * 3.0) as i32;
                for j2 in 0..ph + 1 {
                    cv.px(xx, yi - j2 as f64, hex("#f4f8ff"), 1.0);
                }
                cv.px(xx, yi + 1.0, hex("#dce6f8"), 1.0);
                xx += 1.0;
            }
            if hs.ch != 0 {
                let cx = hx + hs.ch as f64 - 3.0;
                cv.rect(cx, apy + 2.0 - 3.0, 2, 5, hex("#5a4040"), 1.0);
                cv.hl(cx, apy - 1.0, 2, hex("#f4f8ff"), 1.0);
                puffs.push([cx + 1.0, apy - 2.0]);
            }
            let wl = if k.lights {
                p::GLOW
            } else {
                w_tone(&k, hex("#4a6a9a"))
            };
            for j in 0..2 {
                let mut wx2 = hx + 2.0 + j as f64 * m::floor((hw - 6.0) / 1.0);
                if hs.w < 15 && j != 0 {
                    wx2 = hx + hw - 4.0;
                }
                cv.rect(wx2, wy + 2.0, 2, 2, wl, 1.0);
                if k.lights {
                    cv.halo(wx2 + 1.0, wy + 3.0, 4.0, hex("#ff9a30"), 0.3);
                }
            }
            cv.rect(
                hx + half_w,
                wy + whh - 3.0,
                2,
                3,
                if k.lights {
                    hex("#c88a40")
                } else {
                    hex("#4a3030")
                },
                1.0,
            );
            if k.lights {
                for xx in hs.x..hs.x + hs.w {
                    for j in 0..3 {
                        cv.addpx(
                            xx as f64,
                            GY + j as f64,
                            hex("#ff9a30"),
                            0.14 * (1.0 - j as f64 / 3.0),
                        );
                    }
                }
            }
        }
        for (pi, pp) in puffs.iter().enumerate() {
            let pif = pi as f64;
            for i in 0..4 {
                let fi = i as f64;
                let ph2 = (t * 0.5 + pif * 0.37 + fi * 0.25) % 1.0;
                cv.px(
                    pp[0] + k.wf * 14.0 * ph2 + m::sin(t + pif + fi) * 0.6,
                    pp[1] - ph2 * 9.0,
                    hex("#dfe6f2"),
                    0.6 * (1.0 - ph2),
                );
            }
        }
        w_haze(cv, &k, 49, 7, None, Some(0.8));
        w_precip(cv, &k, &mut self.wk, f.amb, 54.0, 62.0, false);
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "sled" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 0.0, 24.0)
                } else {
                    r_i(ev, 60.0, 84.0)
                };
                a.y = r_i(ev, 57.0, 60.0);
            }
            "win" => {
                let pool: Vec<&Vill> = VILL.iter().filter(|v| v.x < 88).collect();
                let hs = pool[r_p(ev, pool.len())];
                a.set_ext((hs.x as f64 + 2.0, EV_GY - hs.wh as f64 + 2.0, !q.lights));
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "sled" => {
                let x = m::round(a.x + a.dir * 60.0 * pr);
                let al = env(pr, 0.04, 0.96);
                let y = a.y;
                for i in 3..20 {
                    let fi = i as f64;
                    ep(
                        cv,
                        x - a.dir * fi,
                        y + 2.0,
                        hex("#b8c8e8"),
                        0.3 * al * (1.0 - fi / 20.0),
                    );
                }
                cv.hl(x - 2.0, y + 2.0, 5, hex("#c04a3a"), al);
                er(cv, x - 1.0, y - 1.0, 2, 3, hex("#3b82f6"), al);
                ep(cv, x, y - 2.0, hex("#f0d0b0"), al);
                ep(cv, x - 1.0, y - 2.0, hex("#e0457b"), al);
            }
            "puff" => {
                for hs in VILL.iter() {
                    if hs.ch == 0 || hs.x > 90 {
                        continue;
                    }
                    let cx = (hs.x + hs.ch - 2) as f64;
                    let cy = EV_GY - hs.wh as f64 - hs.rh as f64 - 3.0;
                    for i in 0..6 {
                        let ph = clamp(pr * 1.4 - i as f64 * 0.12, 0.0, 1.0);
                        if ph <= 0.0 || ph >= 1.0 {
                            continue;
                        }
                        ehalo(
                            cv,
                            cx + q.wf * 18.0 * ph + m::sin(i as f64 + hs.x as f64) * 1.2,
                            cy - ph * 13.0,
                            1.0 + m::round(ph * 2.0),
                            hex("#dfe6f2"),
                            0.75 * (1.0 - ph),
                        );
                    }
                }
            }
            "bird" => {
                let (ax, ay) = (48.0, 36.0);
                let c = hex("#5a6a8a");
                let flap = (m::floor(a.tt * 6.0) as i64) % 2 == 0;
                if pr < 0.25 {
                    let u = pr / 0.25;
                    ebird(
                        cv,
                        94.0 + (ax - 94.0) * u,
                        20.0 + (ay - 20.0) * u * u,
                        flap,
                        c,
                        1.0,
                    );
                } else if pr < 0.75 {
                    let hop = ((m::floor(a.tt * 2.0) as i64) % 2) as f64;
                    er(cv, ax - 1.0, ay - hop, 3, 2, c, 1.0);
                    ep(cv, ax + 1.0, ay - hop - 1.0, c, 1.0);
                    ep(cv, ax + 2.0, ay - hop - 1.0, hex("#e0a23a"), 1.0);
                } else {
                    let vv = (pr - 0.75) / 0.25;
                    ebird(cv, ax + vv * 50.0, ay - 2.0 - vv * 18.0, flap, c, 1.0);
                }
            }
            "win" => win_blink(cv, pr, *a.ext::<(f64, f64, bool)>()),
            _ => {}
        }
    }
}
