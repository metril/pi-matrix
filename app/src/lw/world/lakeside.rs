//! Lakeside (REF L675-718) and `EVD.lakeside`: the worked example of a ported world.

use super::common::{
    mirror, peaks_h, pine, ripples, sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone,
    wk, Rip, Wk,
};
use super::evfx::{dir_of, env, ep, er, ering, shoot_draw, shoot_start, sil, Shoot};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, Rand};
use std::f64::consts::PI;

#[derive(Default)]
pub struct Lakeside {
    wk: Wk,
}

impl Lakeside {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Fish {
    x: f64,
    y0: f64,
    dr: f64,
}

static EVD: [EvDef; 4] = [
    EvDef::new("fish", 420.0, 2.0).ok(|q| !q.snow),
    EvDef::new("loon", 900.0, 40.0).night().ok(|q| q.day),
    EvDef::new("canoe", 1500.0, 60.0).night().ok(|q| q.clear),
    EvDef::new("shoot", 1080.0, 1.0)
        .nat()
        .ok(|q| q.night && q.clear),
];

impl World for Lakeside {
    fn id(&self) -> &'static str {
        "lakeside"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 38.0;
        sky_fill(cv, &k, 0.0, hy, 8, None);
        w_stars(cv, &k, 0.0, 28.0, 40, 7, None);
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, 0.0, None);
        let far = [
            [12.0, 13.0, 0.8],
            [50.0, 19.0, 0.85],
            [92.0, 15.0, 0.8],
            [124.0, 12.0, 0.9],
        ];
        let near = [[30.0, 9.0, 0.7], [72.0, 11.0, 0.65], [112.0, 8.0, 0.7]];
        let mut fc = mix(
            mix(hex("#6a7aaa"), hex("#3a4a90"), k.night_f),
            hex("#9a5a8a"),
            k.dusk_f * 0.45,
        );
        let mut nc = mix(
            mix(hex("#2f6a62"), hex("#1c3a5a"), k.night_f),
            hex("#5a3a6a"),
            k.dusk_f * 0.5,
        );
        if k.cloudy {
            fc = mix(fc, hex("#5a6078"), 0.3);
            nc = mix(nc, hex("#3a4a58"), 0.25);
        }
        for xi in 0..W {
            let x = xi as f64;
            let (fh, fi) = peaks_h(&far, x);
            let h = m::floor(fh + hsh(x) * 1.3);
            let pk = far[fi];
            if h > 0.0 {
                let mut y = hy - h;
                while y < hy {
                    let lit = (x - pk[0]) * (k.bx - pk[0]) >= 0.0;
                    let cap = (h > 11.0 && y < hy - h + 2.0 + if k.snow { 3.0 } else { 0.0 })
                        || (k.sa > 0.3 && h > 8.0 && y < hy - h + 2.0);
                    let col = if cap {
                        mix(hex("#f4f8ff"), fc, k.night_f * 0.6)
                    } else if lit {
                        mix(fc, hex("#ffffff"), 0.14 * k.day_f)
                    } else {
                        scl(fc, 0.82)
                    };
                    cv.px(x, y, col, 1.0);
                    y += 1.0;
                }
            }
            let (nh, ni) = peaks_h(&near, x);
            let h = m::floor(nh + hsh(x + 9.0) * 1.2);
            let pk = near[ni];
            if h > 0.0 {
                let mut y = hy - h;
                while y < hy {
                    let col = if (x - pk[0]) * (k.bx - pk[0]) >= 0.0 {
                        mix(nc, hex("#ffffff"), 0.08 * k.day_f)
                    } else {
                        scl(nc, 0.8)
                    };
                    cv.px(x, y, col, 1.0);
                    y += 1.0;
                }
            }
        }
        // far shore treeline + cabin
        let tl = mix(nc, hex("#000000"), 0.25);
        for xi in 0..W {
            let x = xi as f64;
            let ht = 2 + i32::from(hsh(x * 3.0) > 0.55) + i32::from(hsh(x * 7.0) > 0.8);
            cv.vl(x, hy - ht as f64, ht, tl, 1.0);
        }
        let wall = w_tone(&k, hex("#7a4a30"));
        cv.rect(74.0, hy - 5.0, 8, 4, wall, 1.0);
        for i in [0.0, 2.0] {
            cv.hl(
                74.0,
                hy - 5.0 + i,
                8,
                scl(w_tone(&k, hex("#7a4a30")), 0.8),
                1.0,
            );
        }
        for i in 0..4 {
            let fi = i as f64;
            cv.hl(
                77.0 - fi,
                hy - 9.0 + fi,
                2 * i + 3,
                w_tone(&k, hex("#4a3040")),
                1.0,
            );
        }
        cv.px(80.0, hy - 9.0, hex("#2a2030"), 1.0);
        cv.px(80.0, hy - 8.0, hex("#2a2030"), 1.0);
        cv.rect(
            75.0,
            hy - 4.0,
            2,
            2,
            if k.lights { p::GLOW } else { hex("#2a3a5a") },
            1.0,
        );
        cv.rect(79.0, hy - 4.0, 2, 3, hex("#2a1a1a"), 1.0);
        if k.lights {
            cv.halo(76.0, hy - 3.0, 4.0, hex("#ff9a30"), 0.35);
            cv.px(79.0, hy - 3.0, hex("#ffc860"), 1.0);
        }
        // dawn mist drifting over the far shore
        let md = clamp(
            0.12 + k.dusk_f * 0.55 + if k.el < 0.3 { 0.15 } else { 0.0 } + k.haze * 0.6,
            0.0,
            0.8,
        );
        let mist = mix(hex("#d8e0f0"), k.sky[2], 0.3);
        let off = (k.dr * 0.4) as i32;
        for y in (hy as i32 - 6)..(hy as i32 + 3) {
            for x in 0..W as i32 {
                if bayer(x - off, y) < md * (1.0 - f64::abs(y as f64 - (hy - 1.0)) / 5.0) {
                    cv.px(x as f64, y as f64, mist, 0.5);
                }
            }
        }
        // lake = mirrored sky, ruffled by wind
        let lake = mix(
            mix(k.sky[2], hex("#1a4a7a"), 0.6),
            hex("#0a1a40"),
            k.night_f * 0.5,
        );
        for y in hy as i32..H as i32 {
            cv.hl(0.0, y as f64, W as i32, lake, 1.0);
        }
        mirror(
            cv,
            &k,
            hy,
            hy,
            0.5 + k.wf * 2.4,
            mix(k.sky[1], hex("#2a5a90"), 0.5),
            0.4,
            Some(0.6),
        );
        if k.sun_a < 0.9 {
            let mut y = hy + 3.0;
            while y < 60.0 {
                let mw = 2.0 + (y - hy) * 0.08;
                cv.hl(
                    m::round(k.bx - mw / 2.0 + m::sin(t * 2.0 + y) * (0.6 + k.wf * 2.0)),
                    y,
                    m::round(mw) as i32,
                    hex("#e8ecff"),
                    (1.0 - k.sun_a) * 0.5 * (1.0 - (y - hy) / 24.0),
                );
                y += 2.0;
            }
        }
        let step = m::floor(t * (1.0 + k.wf * 3.0));
        let mut y = hy + 1.0;
        while y < H as f64 {
            for xi in 0..W {
                let x = xi as f64;
                if hsh(x * 3.1 + y * 17.0 + step) > 0.93 - k.wf * 0.1 {
                    cv.px(x, y, hex("#e8f4ff"), 0.28 + 0.2 * k.day_f);
                }
            }
            y += 2.0;
        }
        ripples(cv, &k, &mut self.wk, 1.0, 0.4, hex("#e0f0ff"));
        // foreground pines
        let pc = mix(hex("#10403a"), hex("#06141c"), k.night_f);
        let sw = m::sin(k.sw) * k.wf * 2.4;
        let snow = if k.sa > 0.3 {
            Some(hex("#e8f0ff"))
        } else {
            None
        };
        pine(
            cv,
            119.0,
            63.0,
            26,
            w_tone(&k, hex("#144a3a")),
            None,
            sw,
            snow,
        );
        pine(cv, 126.0, 63.0, 20, pc, None, sw * 0.8, snow);
        w_haze(cv, &k, hy as i32 - 1, 8, None, Some(0.5));
        w_precip(cv, &k, &mut self.wk, f.amb, hy + 3.0, 62.0, true);
        for i in 0..self.wk.hits.len() {
            let (hx, hyl) = self.wk.hits[i];
            if self.wk.rp.len() < 36 {
                self.wk.rp.push(Rip {
                    x: hx,
                    y: hyl,
                    a: 0.0,
                });
            }
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "fish" => {
                let x = r_i(ev, 12.0, 88.0);
                let y0 = r_i(ev, 44.0, 56.0);
                let dr = if ev.u() < 0.5 { 1.0 } else { -1.0 };
                a.set_ext(Fish { x, y0, dr });
            }
            "loon" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 6.0, 30.0)
                } else {
                    r_i(ev, 50.0, 80.0)
                };
                a.y = r_i(ev, 43.0, 50.0);
            }
            "canoe" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 6.0, 30.0)
                } else {
                    r_i(ev, 50.0, 80.0)
                };
                a.y = r_i(ev, 46.0, 52.0);
            }
            "shoot" => a.set_ext(shoot_start(ev)),
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "fish" => {
                let e = a.ext::<Fish>();
                let y = e.y0 - 7.0 * m::sin(PI * pr);
                let x = e.x + e.dr * 6.0 * pr;
                let tilt = m::cos(PI * pr);
                if pr < 0.88 && pr > 0.04 {
                    ep(cv, x, y, hex("#d6e8f8"), 1.0);
                    ep(cv, x + e.dr, y - m::round(tilt * 0.7), hex("#d6e8f8"), 1.0);
                    ep(cv, x - e.dr, y + m::round(tilt * 0.7), hex("#9ac8e8"), 1.0);
                    ep(
                        cv,
                        x - 2.0 * e.dr,
                        y + m::round(tilt * 1.2),
                        hex("#9ac8e8"),
                        1.0,
                    );
                }
                if pr < 0.15 {
                    ering(
                        cv,
                        e.x,
                        e.y0 + 1.0,
                        pr * 20.0,
                        pr * 7.0,
                        hex("#e0f0ff"),
                        0.7,
                    );
                }
                if pr > 0.8 {
                    ering(
                        cv,
                        x,
                        e.y0 + 1.0,
                        (pr - 0.8) * 25.0,
                        (pr - 0.8) * 9.0,
                        hex("#e0f0ff"),
                        0.7 * (1.0 - pr),
                    );
                }
            }
            "loon" => {
                let x = m::round(a.x + a.dir * 40.0 * pr);
                let y = a.y;
                let al = env(pr, 0.06, 0.94);
                let col = if q.day { hex("#1c2448") } else { sil(q) };
                let d = a.dir;
                let dayf = if q.day { 1.0 } else { 0.0 };
                er(cv, x - 3.0, y, 6, 2, col, al);
                ep(cv, x + 3.0 * d, y - 1.0, col, al);
                ep(cv, x + 4.0 * d, y - 2.0, col, al);
                ep(cv, x + 5.0 * d, y - 2.0, hex("#c04a3a"), al * dayf);
                ep(cv, x - 1.0, y, hex("#e8f0ff"), al * 0.8 * dayf);
                er(cv, x - 3.0, y + 3.0, 6, 1, col, al * 0.3);
            }
            "canoe" => {
                let x = m::round(a.x + a.dir * 38.0 * pr);
                let y = a.y;
                let al = env(pr, 0.04, 0.96);
                let hull = if q.day { hex("#7a4a30") } else { sil(q) };
                cv.hl(x - 4.0, y + 1.0, 9, hull, al);
                ep(cv, x - 5.0, y, hull, al);
                ep(cv, x + 5.0, y, hull, al);
                er(
                    cv,
                    x - 1.0,
                    y - 2.0,
                    2,
                    3,
                    if q.day { hex("#c04a3a") } else { sil(q) },
                    al,
                );
                cv.hl(x - 4.0, y + 2.0, 9, hex("#e8f4ff"), 0.25 * al);
            }
            "shoot" => shoot_draw(cv, a.ext::<Shoot>(), pr, true, 38.0),
            _ => {}
        }
    }
}
