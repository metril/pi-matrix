//! Coast (REF L720-776) and `EVD.coast`.

use super::common::{
    gull_sprite, sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk,
};
use super::evfx::{dir_of, ebird, env, ep, er, ering};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

#[derive(Default)]
pub struct Coast {
    wk: Wk,
}

impl Coast {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("ship", 900.0, 90.0).night(),
    EvDef::new("gulls", 360.0, 10.0).ok(|q| q.day),
    EvDef::new("spray", 600.0, 3.0).ok(|q| q.wind > 15.0),
    EvDef::new("seal", 1200.0, 12.0).ok(|q| q.day),
];

impl World for Coast {
    fn id(&self) -> &'static str {
        "coast"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 33.0;
        let hh = H as f64;
        sky_fill(cv, &k, 0.0, hy, 8, None);
        w_stars(cv, &k, 0.0, 28.0, 40, 3, None);
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, -2.0, None);
        let hz = mix(k.sky[2], hex("#2a7ab0"), 0.4);
        let mut deep = mix(
            mix(hex("#0a3a78"), hex("#2a2a68"), k.dusk_f * 0.6),
            hex("#0a1440"),
            k.night_f,
        );
        if k.cloudy {
            deep = mix(deep, hex("#2a4458"), if k.storm { 0.5 } else { 0.25 });
        }
        let oc = |yy: f64| {
            mix(
                hz,
                deep,
                m::pow(clamp((yy - hy) / (hh - hy), 0.0, 1.0), 0.6),
            )
        };
        for y in hy as i32..H as i32 {
            cv.hl(0.0, y as f64, W as i32, oc(y as f64), 1.0);
        }
        // sun / moon glitter
        let up = if k.sun_a > 0.5 {
            k.sun_a
        } else {
            (1.0 - k.sun_a) * 0.8
        };
        let bcol = if k.sun_a > 0.5 {
            hex("#ffe0a0")
        } else {
            hex("#d8e4ff")
        };
        for yi in (hy as i32 + 1)..(hy as i32 + 17) {
            let y = yi as f64;
            for dxi in -3..=3 {
                let dx = dxi as f64;
                if hsh(y * 13.0 + dx * 7.0 + m::floor(t * 5.0 + dx)) > 0.5 {
                    cv.px(
                        m::round(
                            k.bx + m::sin(y * 0.9 + t * 2.5) * 1.5 + dx * (0.8 + (y - hy) * 0.1),
                        ),
                        y,
                        bcol,
                        0.6 * up * (1.0 - (y - hy) / 17.0),
                    );
                }
            }
        }
        // 3 wave rows
        let amp = 0.5 + k.wf * 2.2;
        let sp = 0.7 + k.wf * 2.2;
        for i in 0..3 {
            let fi = i as f64;
            let yb = 37.0 + fi * 6.0 + if i == 2 { 1.0 } else { 0.0 };
            for xi in 0..W {
                let x = xi as f64;
                let yy = m::round(
                    yb + amp
                        * (0.4 + fi * 0.3)
                        * m::sin(x * (0.17 + 0.03 * fi) + t * sp * (1.0 + fi * 0.4) + fi * 1.9),
                );
                cv.px(
                    x,
                    yy,
                    mix(
                        mix(oc(yy), hex("#ffffff"), 0.3 + 0.5 * k.wf),
                        hex("#6a80c0"),
                        k.night_f * 0.55,
                    ),
                    1.0,
                );
                cv.px(
                    x,
                    yy + 1.0,
                    mix(oc(yy + 1.0), hex("#ffffff"), 0.12 + 0.12 * k.wf),
                    1.0,
                );
                cv.px(x, yy + 2.0, scl(oc(yy + 2.0), 0.82), 1.0);
            }
        }
        // headland + lighthouse
        let rk = w_tone(&k, hex("#6a5a60"));
        for xi in 68..98 {
            let x = xi as f64;
            let ry = m::round(51.0 - 6.0 * m::exp(-m::pow((x - 83.0) / 8.0, 2.0)));
            cv.vl(
                x,
                ry,
                (60.0 - ry) as i32,
                if (x + ry) % 5.0 == 0.0 {
                    scl(rk, 0.8)
                } else {
                    rk
                },
                1.0,
            );
        }
        let (lx, ly) = (83.0, 21.0);
        let wl = w_tone(&k, hex("#e8ecf4"));
        for yi in 25..47 {
            let y = yi as f64;
            let hw = 2.0 + m::floor((y - 25.0) * 0.1);
            let red = (30..=32).contains(&yi) || (38..=40).contains(&yi);
            let c = if red { w_tone(&k, hex("#d84a3a")) } else { wl };
            cv.hl(lx - hw, y, (hw * 2.0 + 1.0) as i32, c, 1.0);
            cv.px(lx + hw, y, scl(c, 0.72), 1.0);
        }
        cv.hl(lx - 4.0, 24.0, 9, hex("#3a3a48"), 1.0);
        cv.rect(
            lx - 2.0,
            20.0,
            5,
            4,
            if k.lights {
                hex("#ffe9a0")
            } else {
                hex("#6a7a90")
            },
            1.0,
        );
        for i in 0..3 {
            let fi = i as f64;
            cv.hl(
                lx - 2.0 - fi,
                17.0 + fi,
                5 + 2 * i,
                w_tone(&k, hex("#c03a2a")),
                1.0,
            );
        }
        cv.px(lx, 16.0, hex("#c03a2a"), 1.0);
        cv.px(lx, 41.0, hex("#2a2a38"), 1.0);
        cv.px(lx, 42.0, hex("#2a2a38"), 1.0);
        if k.lights {
            let ba = clamp((0.25 - k.el) * 4.0, 0.0, 1.0);
            let th = t * TAU / 6.0;
            let cs = m::cos(th);
            let dir = if cs >= 0.0 { 1.0 } else { -1.0 };
            let len = f64::abs(cs) * 66.0 + 4.0;
            cv.halo(lx, ly, 4.0, hex("#ffe9a0"), 0.5 * ba + 0.15);
            let mut d = 1.0;
            while d < len {
                let hh2 = 0.6 + d * 0.07;
                let c = m::ceil(hh2) as i32;
                for j in -c..=c {
                    cv.addpx(
                        lx + dir * d,
                        ly + 1.0 + m::round(d * 0.03) + j as f64,
                        hex("#fff0b0"),
                        0.4 * ba * (1.0 - d / len) * (1.0 - (j.abs() as f64) / (hh2 + 0.6)),
                    );
                }
                d += 1.0;
            }
            if f64::abs(cs) < 0.2 {
                cv.halo(
                    lx,
                    ly,
                    6.0,
                    hex("#fff4c0"),
                    0.8 * ba * (1.0 - f64::abs(cs) / 0.2),
                );
            }
        }
        // dunes + beach
        let sand = w_tone(&k, hex("#e8c890"));
        let sand_d = scl(sand, 0.8);
        for xi in 0..W {
            let x = xi as f64;
            let dy = m::round(
                60.0 - 13.0 * m::exp(-m::pow((x - 14.0) / 20.0, 2.0))
                    - 6.0 * m::exp(-m::pow((x - 118.0) / 16.0, 2.0))
                    - 3.0 * m::exp(-m::pow((x - 52.0) / 14.0, 2.0)),
            );
            let mut y = dy;
            while y < hh {
                cv.px(
                    x,
                    y,
                    if (x * 7.0 + y * 3.0) % 11.0 == 0.0 {
                        sand_d
                    } else if y == dy {
                        mix(sand, hex("#ffffff"), 0.15)
                    } else {
                        sand
                    },
                    1.0,
                );
                y += 1.0;
            }
            let mut fy = 59.0 + m::round(m::sin(x * 0.3 + t * 1.2) * 0.8);
            if fy < dy + 3.0 {
                fy = dy;
            }
            if dy > 55.0 {
                cv.px(x, fy, mix(hex("#dff0ff"), sand, 0.3), 0.7);
            }
            if [4, 10, 17, 23, 112, 118, 124].contains(&xi) && dy < 58.0 {
                let ln = m::round(k.wf * 3.0 + m::sin(k.sw + x) * k.wf * 1.2);
                let gc = w_tone(&k, hex("#6a9a4a"));
                cv.px(x, dy - 1.0, gc, 1.0);
                cv.px(x + m::round(ln * 0.5), dy - 2.0, gc, 1.0);
                cv.px(x + ln, dy - 3.0, gc, 1.0);
            }
        }
        if k.sun_a > 0.4 && !k.rain && !k.snow {
            for i in 0..4 {
                let fi = i as f64;
                let gx =
                    ((t * (5.0 + k.wind * 0.5) * (0.8 + fi * 0.15) + fi * 41.0) % 170.0) - 20.0;
                let gy = 24.0 + fi * 2.2 + m::sin(t + fi) * 1.5;
                gull_sprite(
                    cv,
                    m::round(gx),
                    m::round(gy),
                    (m::floor(t * 3.0 + fi) as i64) % 2 == 0,
                );
            }
        }
        w_haze(cv, &k, hy as i32, 8, None, Some(0.8));
        w_precip(cv, &k, &mut self.wk, f.amb, 36.0, 58.0, false);
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "ship" => dir_of(a, ev),
            "gulls" => {
                dir_of(a, ev);
                a.y = r_r(ev, 20.0, 28.0);
            }
            "spray" => {
                let mut v: Vec<(f64, f64, f64)> = Vec::with_capacity(16);
                for _ in 0..16 {
                    let vx = r_r(ev, -8.0, 12.0);
                    let vy = -r_r(ev, 12.0, 26.0);
                    let d = r_r(ev, 0.0, 0.4);
                    v.push((vx, vy, d));
                }
                a.set_ext(v);
            }
            "seal" => a.x = r_i(ev, 18.0, 56.0),
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "ship" => {
                let x = m::round(if a.dir > 0.0 {
                    -10.0 + pr * 148.0
                } else {
                    138.0 - pr * 148.0
                });
                let y = 31.0;
                let lit = q.night || q.dusk;
                let al = env(pr, 0.03, 0.97);
                let col = if q.day {
                    hex("#3a4560")
                } else {
                    hex("#1c2448")
                };
                cv.hl(x - 4.0, y + 1.0, 9, col, al);
                ep(cv, x - 5.0, y, col, al);
                ep(cv, x + 5.0, y, col, al);
                er(
                    cv,
                    x - 1.0,
                    y - 2.0,
                    3,
                    2,
                    if q.day { hex("#d6deef") } else { col },
                    al,
                );
                ep(cv, x + 3.0, y - 1.0, hex("#c04a3a"), al);
                er(cv, x + 3.0, y - 2.0, 1, 2, hex("#c04a3a"), al);
                if lit {
                    ep(cv, x, y - 1.0, p::GLOW, al);
                    ep(cv, x - 3.0, y, p::GLOW, al * 0.8);
                    ep(cv, x + 2.0, y, hex("#ff3a3a"), al * 0.8);
                }
            }
            "gulls" => {
                let x = if a.dir > 0.0 {
                    -6.0 + pr * 138.0
                } else {
                    134.0 - pr * 138.0
                };
                for (i, g) in [(0.0, 0.0), (-6.0 * a.dir, 3.0)].iter().enumerate() {
                    let fi = i as f64;
                    ebird(
                        cv,
                        x + g.0,
                        a.y + g.1 + m::sin(a.tt + fi) * 1.2,
                        (m::floor(a.tt * 3.0 + fi) as i64) % 2 == 0,
                        hex("#f4f6fa"),
                        1.0,
                    );
                }
            }
            "spray" => {
                for s in a.ext::<Vec<(f64, f64, f64)>>() {
                    let t = f64::max(0.0, a.tt - s.2);
                    if t <= 0.0 {
                        continue;
                    }
                    let y = 50.0 + s.1 * t + 16.0 * t * t;
                    if y > 52.0 {
                        continue;
                    }
                    ep(cv, 76.0 + s.0 * t, y, hex("#ffffff"), 0.9 * (1.0 - t / 2.6));
                }
            }
            "seal" => {
                let h = env(pr, 0.15, 0.85);
                let bob = m::sin(a.tt * 1.6) * 0.8;
                let y = 46.0 - m::round(h * 2.0 + bob);
                if h < 0.1 {
                    return;
                }
                let x = a.x;
                er(cv, x - 1.0, y, 3, 2, hex("#5a4a50"), h);
                ep(cv, x - 1.0, y, hex("#2a2028"), h);
                ep(cv, x + 1.0, y, hex("#2a2028"), h);
                ep(cv, x, y + 1.0, hex("#d8c8c0"), h * 0.8);
                let m3 = a.tt % 3.0;
                ering(
                    cv,
                    x,
                    48.0,
                    3.0 + m3,
                    1.0 + m3 * 0.3,
                    hex("#e0f0ff"),
                    0.4 * h * (1.0 - m3 / 3.0),
                );
            }
            _ => {}
        }
    }
}
