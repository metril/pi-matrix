//! Reef (REF L1069-1136) and `EVD.reef`.

use super::common::{Rip, Wk};
use super::evfx::{dir_of, env, ep, esp, mk_flock, step_flock, Boid};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, mix_lab, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};

#[derive(Default)]
pub struct Reef {
    wk: Wk,
}

impl Reef {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 5] = [
    EvDef::new("turtle", 900.0, 45.0).night(),
    EvDef::new("school", 360.0, 12.0).ok(|q| q.day),
    EvDef::new("bubbles", 300.0, 6.0),
    EvDef::new("ray", 1200.0, 30.0).night(),
    EvDef::new("whale", 2700.0, 40.0).ok(|q| q.day),
];

fn fish(cv: &mut Canvas, fx: f64, fy: f64, dir: f64, c1: Rgb, c2: Rgb) {
    let d = if dir > 0.0 { 1.0 } else { -1.0 };
    cv.px(fx, fy, c1, 1.0);
    cv.px(fx + d, fy, c1, 1.0);
    cv.px(fx - d, fy, c1, 1.0);
    cv.px(fx + d * 2.0, fy, c1, 1.0);
    cv.px(fx - d * 2.0, fy - 1.0, c2, 1.0);
    cv.px(fx - d * 2.0, fy + 1.0, c2, 1.0);
    cv.px(fx + d, fy - 1.0, scl(c1, 1.2), 1.0);
}

impl World for Reef {
    fn id(&self) -> &'static str {
        "reef"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = super::common::wk(&mut self.wk, f, o);
        let t = k.t;
        let s = &mut self.wk;
        let lf = clamp(0.2 + 0.8 * clamp((k.el + 0.1) / 0.7, 0.0, 1.0), 0.0, 1.0)
            * if k.cloudy {
                if k.storm {
                    0.7
                } else {
                    0.85
                }
            } else {
                1.0
            };
        let top_c = mix_lab(hex("#0e2a6a"), hex("#58d8e0"), lf);
        let bot_c = mix_lab(hex("#04103a"), hex("#0e4a8a"), lf);
        let bands = 12.0;
        for i in 0..12 {
            let fi = i as f64;
            let y0 = m::round(fi * H as f64 / bands);
            let y1 = m::round((fi + 1.0) * H as f64 / bands);
            cv.rect(
                0.0,
                y0,
                W as i32,
                (y1 - y0) as i32,
                mix_lab(top_c, bot_c, m::pow((fi + 0.5) / bands, 0.8)),
                1.0,
            );
        }
        if k.fl > 0.0 {
            for y in 0..30 {
                cv.hl(
                    0.0,
                    y as f64,
                    W as i32,
                    hex("#e8ecff"),
                    k.fl * 0.25 * (1.0 - y as f64 / 30.0),
                );
            }
        }
        // sun rays
        let r_a =
            clamp(k.el / 0.6, 0.1, 1.0) * if k.cloudy { 0.65 } else { 1.0 } * (1.0 - k.haze * 0.4);
        for i in 0..7 {
            let fi = i as f64;
            let bx = fi * 20.0 - 6.0 + m::sin(t * 0.3 + fi * 1.7) * 3.0;
            let slant = 0.4 + m::sin(t * 0.2 + fi) * 0.08;
            let wd = 3 + (i % 3);
            let pu = 0.6 + 0.4 * m::sin(t * 0.7 + fi * 2.1);
            for y in 3..54 {
                let fy = y as f64;
                for j in 0..wd {
                    cv.addpx(
                        bx + fy * slant + j as f64,
                        fy,
                        hex("#9ae8ff"),
                        0.3 * r_a
                            * pu
                            * (1.0 - fy / 56.0)
                            * if j == 0 || j == wd - 1 { 0.5 } else { 1.0 },
                    );
                }
            }
        }
        // surface
        let amp = 0.7 * (1.0 + k.wf * 1.5 + if k.storm { 1.0 } else { 0.0 });
        let air = mix(k.sky[2], hex("#ffffff"), 0.2);
        for xi in 0..W {
            let x = xi as f64;
            let ys = 2.0
                + m::round(
                    m::sin(x * 0.2 + t * 1.5) * amp + m::sin(x * 0.07 - t * 0.9) * amp * 0.6,
                );
            let mut y = 0.0;
            while y < ys {
                cv.px(x, y, air, 1.0);
                y += 1.0;
            }
            cv.px(
                x,
                ys,
                mix(hex("#e8fcff"), top_c, 0.2 + 0.4 * (1.0 - lf)),
                1.0,
            );
            cv.px(
                x,
                ys + 1.0,
                mix(hex("#a8f0ff"), top_c, 0.3 + 0.4 * (1.0 - lf)),
                0.6,
            );
            if k.snow && hsh(x * 3.0 + m::floor(t)) > 0.8 {
                cv.px(x, ys + 1.0, hex("#ffffff"), 1.0);
            }
        }
        let mut i = s.rp.len();
        while i > 0 {
            i -= 1;
            s.rp[i].a += k.dt;
            let q = s.rp[i];
            if q.a > 0.9 {
                s.rp.remove(i);
                continue;
            }
            let rr = q.a * 8.0;
            let al = 0.85 * (1.0 - q.a / 0.9);
            cv.px(q.x - rr, 2.0, hex("#ffffff"), al);
            cv.px(q.x + rr, 2.0, hex("#ffffff"), al);
            cv.px(q.x - rr * 0.6, 3.0, hex("#d8f8ff"), al * 0.7);
            cv.px(q.x + rr * 0.6, 3.0, hex("#d8f8ff"), al * 0.7);
        }
        if k.rain {
            let rate = if k.storm { 14.0 } else { 8.0 };
            s.acc += k.dt * rate;
            while s.acc >= 1.0 {
                s.acc -= 1.0;
                if s.rp.len() < 30 {
                    s.rp.push(Rip {
                        x: f.amb.frac() * W as f64,
                        y: 0.0,
                        a: 0.0,
                    });
                }
            }
            for i in 0..(if k.storm { 14 } else { 8 }) {
                let fi = i as f64;
                let dpx = (t * 90.0 + fi * 37.0) % 90.0;
                if dpx < 6.0 {
                    cv.px(
                        (fi * 29.0 + m::floor(t * 3.0)) % W as f64,
                        dpx - 3.0,
                        hex("#ffffff"),
                        0.7,
                    );
                }
            }
        } else if k.snow {
            for i in 0..22 {
                let fi = i as f64;
                let sy2 = (t * (2 + (i % 3)) as f64 + fi * 7.3) % 60.0;
                cv.px(
                    (fi * 31.7 + m::sin(t * 0.5 + fi) * 3.0) % W as f64,
                    4.0 + sy2,
                    hex("#ffffff"),
                    0.55 * (1.0 - sy2 / 60.0),
                );
            }
        }
        // far fish school
        let cur = 7.0 + k.wind * 0.55;
        for i in 0..7 {
            let fi = i as f64;
            let fx = 128.0 - ((t * cur * 0.6 + fi * 6.0 + 10.0) % 170.0) + 20.0;
            let fy = 41.0 + ((i * 5) % 7) as f64 + m::sin(t * 1.2 + fi) * 1.2;
            fish(
                cv,
                m::round(fx),
                m::round(fy),
                -1.0,
                scl(hex("#5a9aff"), 0.35 + 0.65 * lf),
                scl(hex("#3a6ad0"), 0.35 + 0.65 * lf),
            );
        }
        // seabed
        for y in 56..H {
            let fy = y as f64;
            for xi in 0..W {
                let x = xi as f64;
                cv.px(
                    x,
                    fy,
                    scl(
                        mix(
                            hex("#c8b080"),
                            hex("#8a7a58"),
                            (fy - 56.0) / 8.0 + if hsh(x * 3.0 + fy) > 0.85 { 0.2 } else { 0.0 },
                        ),
                        0.25 + 0.75 * lf,
                    ),
                    1.0,
                );
            }
        }
        // coral
        let corals: [(f64, Rgb, f64); 5] = [
            (22.0, hex("#e8508a"), 7.0),
            (62.0, hex("#f0a030"), 9.0),
            (94.0, hex("#a860d8"), 8.0),
            (110.0, hex("#e8708a"), 6.0),
            (38.0, hex("#f07040"), 5.0),
        ];
        for (cx, base, ch) in corals {
            let ccol = scl(base, 0.28 + 0.72 * lf);
            let glow = if k.lights {
                mix(ccol, hex("#60ffe0"), clamp(0.9 - lf, 0.0, 0.8))
            } else {
                ccol
            };
            for b in -1..=1 {
                let fb = b as f64;
                let ty = 58.0 - ch + f64::abs(fb) * 2.0;
                cv.line(cx, 58.0, cx + fb * 3.0, ty, ccol, 1.0);
                cv.px(cx + fb * 3.0, ty, glow, 1.0);
                if k.lights && lf < 0.6 {
                    cv.halo(cx + fb * 3.0, ty, 2.0, hex("#60ffe0"), 0.4);
                }
            }
            cv.rect(cx - 2.0, 57.0, 5, 2, ccol, 1.0);
        }
        // kelp
        for (ki, kx) in [4.0, 14.0, 30.0, 52.0, 78.0, 104.0, 120.0]
            .iter()
            .enumerate()
        {
            let fk = ki as f64;
            let kh = (16 + (ki * 5) % 11) as f64;
            let am = 0.8 + k.wf * 3.4;
            for jj in 0..kh as i32 {
                let fj = jj as f64;
                let fr = fj / kh;
                let xo = m::round(
                    m::sin(k.sw * 1.2 + fj * 0.28 + fk) * am * m::pow(fr, 1.2)
                        + k.wf * 4.0 * m::pow(fr, 1.5),
                );
                let g = scl(mix(hex("#2a8a4a"), hex("#6ac86a"), fr), 0.3 + 0.7 * lf);
                cv.px(kx + xo, 63.0 - fj, g, 1.0);
                if fj < kh * 0.7 {
                    cv.px(kx + xo + 1.0, 63.0 - fj, scl(g, 0.8), 1.0);
                }
            }
        }
        // bubble vents
        for (vi, vx) in [30.0, 70.0, 102.0].iter().enumerate() {
            for b in 0..5 {
                let fb = b as f64;
                let ph = (t * 0.45 + fb / 5.0 + vi as f64 * 0.3) % 1.0;
                cv.px(
                    vx + m::sin(ph * 14.0 + fb) * 1.5 + ph * k.wf * 8.0,
                    56.0 - ph * 50.0,
                    hex("#d8f8ff"),
                    0.8 * (1.0 - ph * 0.5),
                );
            }
        }
        // near school
        let lx = (t * cur) % 190.0 - 30.0;
        let ly = 26.0 + 8.0 * m::sin(t * 0.4);
        for i in 0..11 {
            let fi = i as f64;
            let ox = -((i % 4) as f64) * 5.0 - hsh(fi) * 3.0;
            let oy = (((i * 7) % 5) as f64 - 2.0) * 3.0 + m::sin(t * 1.3 + fi) * 1.2;
            fish(
                cv,
                m::round(lx + ox),
                m::round(ly + oy),
                1.0,
                scl(
                    if i % 2 == 1 {
                        hex("#ffb030")
                    } else {
                        hex("#ffe060")
                    },
                    0.35 + 0.65 * lf,
                ),
                scl(hex("#ff7a30"), 0.35 + 0.65 * lf),
            );
        }
        // turbidity
        if k.haze > 0.04 {
            let off = (k.dr * 0.3) as i32;
            for y in 6..56 {
                for x in 0..W as i32 {
                    if bayer(x + off, y) < k.haze * 0.5 {
                        cv.px(x as f64, y as f64, hex("#7ab8c0"), 0.35);
                    }
                }
            }
        }
        // bioluminescence
        if k.lights {
            let g_a = clamp(1.1 - lf, 0.15, 1.0);
            for i in 0..44 {
                let fi = i as f64;
                let pxx = (hsh(fi) * W as f64 + m::sin(t * 0.3 + fi) * 5.0 + t * 1.5 * k.wf * 4.0)
                    % W as f64;
                let pyy = 8.0 + hsh(fi * 5.0) * 46.0 + m::sin(t * 0.4 + fi * 2.0) * 3.0;
                let tw = 0.4 + 0.6 * f64::max(0.0, m::sin(t * 1.6 + fi * 3.1));
                cv.px(
                    pxx,
                    pyy,
                    if i % 3 != 0 {
                        hex("#60ffd8")
                    } else {
                        hex("#8ab0ff")
                    },
                    g_a * tw,
                );
            }
            let jx = 88.0 + m::sin(t * 0.2) * 8.0;
            let jy = 28.0 + m::sin(t * 0.5) * 3.0;
            let pu2 = 0.5 + 0.5 * m::sin(t * 1.8);
            cv.halo(m::round(jx), m::round(jy), 7.0, hex("#8a7aff"), 0.4 * g_a);
            for i in -3..=3 {
                let fi = i as f64;
                cv.px(
                    jx + fi,
                    jy - m::round(m::sqrt(f64::max(0.0, 9.0 - fi * fi)) * (0.6 + 0.4 * pu2)),
                    hex("#c0b0ff"),
                    g_a,
                );
            }
            cv.hl(m::round(jx) - 3.0, m::round(jy), 7, hex("#a090ff"), g_a);
            for i in [-2.0, 0.0, 2.0] {
                for j in 1..7 {
                    let fj = j as f64;
                    cv.px(
                        jx + i + m::sin(t * 2.0 + fj * 0.7 + i) * 0.9,
                        jy + fj,
                        hex("#a0a0ff"),
                        g_a * (1.0 - fj / 8.0),
                    );
                }
            }
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "turtle" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, -6.0, 6.0)
                } else {
                    r_i(ev, 90.0, 100.0)
                };
                a.y = r_i(ev, 20.0, 32.0);
            }
            "school" => {
                dir_of(a, ev);
                let y = r_r(ev, 20.0, 38.0);
                let x = if a.dir > 0.0 { -8.0 } else { 136.0 };
                a.set_ext(mk_flock(ev, 14, x, y, a.dir * 14.0, 0.0, 6.0));
            }
            "bubbles" => a.x = r_i(ev, 8.0, 88.0),
            "ray" => {
                dir_of(a, ev);
                a.y = r_i(ev, 16.0, 30.0);
                a.x = if a.dir > 0.0 { -10.0 } else { 105.0 };
            }
            "whale" => {
                dir_of(a, ev);
                a.y = r_i(ev, 5.0, 12.0);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let (pr, tt, d) = (a.p, a.tt, a.dir);
        match a.id {
            "turtle" => {
                let x = m::round(a.x + d * 135.0 * pr * 0.9);
                let al = env(pr, 0.04, 0.96);
                let k = if q.day { 1.0 } else { 0.55 };
                let fl = m::floor(tt) % 2.0;
                let y = a.y;
                let lg = scl(hex("#8ac86a"), k);
                esp(
                    cv,
                    &["..####..", ".######.", "########"],
                    &[('#', scl(hex("#3a8a4a"), k))],
                    x - 4.0,
                    y,
                    d < 0.0,
                    al,
                );
                cv.hl(x - 3.0, y + 3.0, 7, lg, al * 0.8);
                ep(cv, x + 5.0 * d, y + 1.0, lg, al);
                ep(cv, x + 6.0 * d, y + 1.0, lg, al);
                ep(cv, x - 1.0, y + 4.0 + fl, lg, al);
                ep(cv, x + 2.0, y - 1.0 - fl, lg, al);
                ep(cv, x - 5.0 * d, y + 2.0, lg, al);
            }
            "school" => {
                let dt = q.dt;
                let fl = a.ext_mut::<Vec<Boid>>();
                step_flock(fl, dt, d * 14.0, m::sin(tt * 0.7) * 3.0, 18.0);
                for b in fl.iter() {
                    let dd = if b.vx >= 0.0 { 1.0 } else { -1.0 };
                    ep(cv, b.x, b.y, hex("#ffd060"), 1.0);
                    ep(cv, b.x + dd, b.y, hex("#ffb030"), 1.0);
                    ep(
                        cv,
                        b.x - dd,
                        b.y - (m::floor(tt * 6.0 + b.ph) % 2.0),
                        hex("#ff7a30"),
                        1.0,
                    );
                }
            }
            "bubbles" => {
                let al = env(pr, 0.15, 0.85);
                for i in 0..10 {
                    let fi = i as f64;
                    let ph = (tt * 0.5 + fi / 10.0) % 1.0;
                    ep(
                        cv,
                        a.x + m::sin(ph * 10.0 + fi) * 1.6,
                        56.0 - ph * 50.0,
                        hex("#d8f8ff"),
                        0.85 * al * (1.0 - ph * 0.5),
                    );
                }
            }
            "ray" => {
                let x = m::round(a.x + d * 115.0 * pr);
                let fl = m::floor(tt) % 2.0 != 0.0;
                let al = env(pr, 0.04, 0.96);
                let col = if q.day {
                    hex("#2a3a6a")
                } else {
                    hex("#141c3a")
                };
                let r2 = if fl { "..#########.." } else { "###########.." };
                let r3 = if fl { "###########.." } else { "..#########.." };
                esp(
                    cv,
                    &["......#......", "....#####....", r2, r3, ".....###....."],
                    &[('#', col)],
                    x - 6.0,
                    a.y,
                    d < 0.0,
                    al,
                );
                cv.hl(x - d * 7.0, a.y + 3.0, 5, col, al * 0.8);
            }
            "whale" => {
                let x = m::round(if d > 0.0 {
                    -22.0 + pr * 124.0
                } else {
                    118.0 - pr * 124.0
                });
                let al = env(pr, 0.06, 0.94) * 0.55;
                esp(
                    cv,
                    &[
                        "...........####.......",
                        ".......###########.....",
                        ".###############.###...",
                        "######################.",
                        "..##########...........",
                    ],
                    &[('#', hex("#2a4a8a"))],
                    x,
                    a.y,
                    d < 0.0,
                    al,
                );
            }
            _ => {}
        }
    }
}
