//! Harbor (REF L924-967) and `EVD.harbor`.

use super::common::{
    mirror, sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Rip, Wk,
};
use super::evfx::{dir_of, ebird, ehalo, env, ep, er, ering};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_p, r_r, Rand};

#[derive(Default)]
pub struct Harbor {
    wk: Wk,
}

impl Harbor {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Car {
    s: f64,
    d: f64,
    col: Rgb,
}

static EVD: [EvDef; 3] = [
    EvDef::new("ferry", 720.0, 60.0).night().ok(|q| !q.storm),
    EvDef::new("cars", 240.0, 8.0),
    EvDef::new("cormorant", 900.0, 4.0).ok(|q| q.day),
];

fn cab(x: f64) -> f64 {
    const TT: f64 = 24.0;
    if x < 24.0 {
        TT + (24.0 - x) * 0.58
    } else if x > 88.0 {
        TT + (x - 88.0) * 0.36
    } else {
        37.0 - 13.0 * m::pow((x - 56.0) / 32.0, 2.0)
    }
}

impl World for Harbor {
    fn id(&self) -> &'static str {
        "harbor"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 44.0;
        sky_fill(cv, &k, 0.0, hy, 8, None);
        w_stars(cv, &k, 0.0, 30.0, 40, 23, None);
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, 0.0, None);
        let hc = w_tone(&k, hex("#4a5a8a"));
        for xi in 0..W {
            let x = xi as f64;
            let h = m::round(5.0 + 2.5 * m::sin(x * 0.07 + 1.0) + 1.5 * m::sin(x * 0.2));
            cv.vl(x, 42.0 - h, (h + 3.0) as i32, hc, 1.0);
        }
        let mut x = 104.0;
        while x < 118.0 {
            cv.vl(x, 30.0, 12, hex("#3a4058"), 1.0);
            cv.hl(x - 3.0, 31.0, 9, hex("#3a4058"), 1.0);
            cv.vl(x + 5.0, 31.0, 4, hex("#3a4058"), 1.0);
            x += 5.0;
        }
        if k.lights {
            for i in 0..22 {
                let fi = i as f64;
                cv.px(
                    4.0 + hsh(fi * 3.0) * 120.0,
                    39.0 + hsh(fi * 7.0) * 3.0,
                    hex("#ffc860"),
                    1.0,
                );
            }
        }
        let steel = w_tone(&k, hex("#e0502a"));
        let steel_d = scl(steel, 0.7);
        let tx = [24.0, 88.0];
        let (tt, dk) = (24.0, 40.0);
        for xi in 0..W {
            let x = xi as f64;
            let cy = m::round(cab(x));
            cv.px(x, cy, steel, 1.0);
            if xi % 4 == 0 && cy < dk - 1.0 {
                cv.vl(x, cy + 1.0, (dk - cy - 1.0) as i32, steel_d, 0.8);
            }
        }
        cv.hl(0.0, dk, W as i32, steel, 1.0);
        cv.hl(0.0, dk + 1.0, W as i32, steel_d, 1.0);
        for tx in tx {
            cv.rect(tx - 2.0, tt - 1.0, 2, 22, steel, 1.0);
            cv.rect(tx + 1.0, tt - 1.0, 2, 22, steel_d, 1.0);
            cv.hl(tx - 2.0, tt + 4.0, 5, steel, 1.0);
            cv.hl(tx - 2.0, tt + 11.0, 5, steel, 1.0);
            cv.hl(tx - 2.0, tt - 1.0, 5, steel, 1.0);
        }
        if k.lights {
            let mut x = 3;
            while x < W as i32 {
                let yy = m::round(cab(x as f64));
                cv.px(x as f64, yy + 1.0, hex("#ffd890"), 1.0);
                if x % 6 == 0 {
                    cv.halo(x as f64, yy + 1.0, 2.0, hex("#ffc860"), 0.5);
                }
                x += 3;
            }
            let mut x = 6.0;
            while x < W as f64 {
                cv.px(x, dk - 1.0, hex("#fff0c0"), 1.0);
                cv.addpx(x, dk, hex("#fff0c0"), 0.5);
                x += 8.0;
            }
            for tx in tx {
                let on = (m::floor(t) as i64) % 2 == 0;
                cv.px(
                    tx - 1.0,
                    tt - 3.0,
                    if on { hex("#ff3a3a") } else { hex("#7a2020") },
                    1.0,
                );
                if on {
                    cv.halo(tx - 1.0, tt - 3.0, 3.0, hex("#ff3a3a"), 0.6);
                }
            }
        }
        mirror(
            cv,
            &k,
            hy - 1.0,
            hy,
            0.6 + k.wf * 2.2,
            mix(k.sky[1], hex("#1a3a6a"), 0.55),
            0.38,
            Some(0.9),
        );
        let mut y = hy + 2.0;
        while y < H as f64 {
            for xi in 0..W {
                let x = xi as f64;
                if hsh(x * 2.7 + y * 19.0 + m::floor(t * (1.0 + k.wf * 3.0))) > 0.94 - k.wf * 0.1 {
                    cv.px(x, y, hex("#e8f4ff"), 0.25 + 0.15 * k.day_f);
                }
            }
            y += 2.0;
        }
        // boat
        let bob = m::sin(t * 1.4) * (0.5 + k.wf * 0.9);
        let by = m::round(54.0 + bob);
        let tilt = m::round(m::sin(t * 1.4 + 1.0) * (0.5 + k.wf * 1.2));
        let bxx = 72.0;
        if k.lights {
            for i in 0..6 {
                let fi = i as f64;
                cv.addpx(
                    bxx + 5.0 + m::round(m::sin(t * 2.0 + fi) * 1.0),
                    by + 3.0 + fi,
                    hex("#ffc860"),
                    0.3 * (1.0 - fi / 6.0),
                );
            }
        }
        for i in 0..9 {
            cv.px(
                bxx + i as f64,
                by,
                if i == 0 || i == 8 {
                    scl(hex("#e8e0d0"), 0.8)
                } else {
                    w_tone(&k, hex("#e8e0d0"))
                },
                1.0,
            );
        }
        cv.hl(bxx + 1.0, by + 1.0, 7, w_tone(&k, hex("#8a3a2a")), 1.0);
        cv.vl(
            bxx + 4.0 + tilt,
            by - 9.0,
            9,
            w_tone(&k, hex("#6a5a4a")),
            1.0,
        );
        for i in 0..7 {
            let fi = i as f64;
            cv.hl(
                bxx + 5.0 + tilt,
                by - 8.0 + fi,
                f64::min(1.0 + fi * 0.7, 5.0) as i32,
                w_tone(&k, hex("#f4f4f4")),
                1.0,
            );
        }
        for i in 0..4 {
            let fi = i as f64;
            cv.hl(
                bxx + 3.0 + tilt,
                (by - 7.0 + fi * 1.6) as i32 as f64,
                1,
                w_tone(&k, hex("#e0e8f4")),
                1.0,
            );
        }
        if k.lights {
            cv.px(bxx + 4.0 + tilt, by - 10.0, hex("#ffe090"), 1.0);
            cv.halo(bxx + 4.0 + tilt, by - 10.0, 3.0, hex("#ffc860"), 0.5);
            cv.px(bxx, by - 1.0, hex("#ff3a3a"), 1.0);
            cv.px(bxx + 8.0, by - 1.0, hex("#3aff6a"), 1.0);
        }
        let bu = (m::floor(t * 1.5) as i64) % 2 == 0;
        cv.rect(40.0, 57.0, 2, 3, hex("#d84a3a"), 1.0);
        cv.px(
            40.0,
            56.0,
            if bu && k.lights {
                hex("#ff5050")
            } else {
                hex("#a03a3a")
            },
            1.0,
        );
        if bu && k.lights {
            cv.halo(40.0, 56.0, 3.0, hex("#ff5050"), 0.5);
        }
        // dimples
        let rp = &mut self.wk.rp;
        let mut i = rp.len();
        while i > 0 {
            i -= 1;
            rp[i].a += k.dt;
            let q = rp[i];
            if q.a > 0.5 {
                rp.remove(i);
                continue;
            }
            let al = 0.8 * (1.0 - q.a / 0.5);
            cv.px(q.x, q.y, hex("#ffffff"), al);
            if q.a > 0.12 {
                cv.px(q.x - 2.0, q.y, hex("#dff0ff"), al * 0.8);
                cv.px(q.x + 2.0, q.y, hex("#dff0ff"), al * 0.8);
            }
            if q.a > 0.3 {
                cv.px(q.x - 3.0, q.y, hex("#dff0ff"), al * 0.6);
                cv.px(q.x + 3.0, q.y, hex("#dff0ff"), al * 0.6);
            }
        }
        w_haze(cv, &k, hy as i32 - 1, 8, None, Some(0.9));
        w_precip(cv, &k, &mut self.wk, f.amb, hy + 3.0, 62.0, true);
        for i in 0..self.wk.hits.len() {
            let (qx, qy) = self.wk.hits[i];
            if self.wk.rp.len() < 50 {
                self.wk.rp.push(Rip {
                    x: m::round(qx),
                    y: m::round(qy),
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
            "ferry" => dir_of(a, ev),
            "cars" => {
                let mut v = Vec::with_capacity(6);
                for i in 0..6 {
                    let s = r_r(ev, 0.0, 5.0);
                    let d = if i % 2 == 1 { 1.0 } else { -1.0 };
                    let cols = [
                        hex("#e0457b"),
                        hex("#ffd23f"),
                        hex("#3b82f6"),
                        hex("#34c27e"),
                        hex("#d6deef"),
                    ];
                    let col = cols[r_p(ev, cols.len())];
                    v.push(Car { s, d, col });
                }
                a.set_ext(v);
            }
            "cormorant" => a.x = r_i(ev, 20.0, 60.0),
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "ferry" => {
                let x = m::round(if a.dir > 0.0 {
                    -10.0 + pr * 148.0
                } else {
                    138.0 - pr * 148.0
                });
                let y = 50.0;
                let lit = q.night || q.dusk;
                let al = env(pr, 0.03, 0.97);
                let col = if q.day {
                    hex("#d6deef")
                } else {
                    hex("#2a3560")
                };
                let hull = if q.day {
                    hex("#2a3550")
                } else {
                    hex("#10182a")
                };
                cv.hl(x - 7.0, y + 2.0, 15, hull, al);
                cv.hl(x - 6.0, y + 3.0, 13, hull, al * 0.9);
                er(cv, x - 4.0, y - 1.0, 9, 3, col, al);
                er(cv, x - 1.0, y - 3.0, 4, 2, col, al);
                er(cv, x + 1.0, y - 5.0, 2, 2, hex("#c04a3a"), al);
                let mut i = -3.0;
                while i < 5.0 {
                    ep(cv, x + i, y, if lit { p::GLOW } else { hex("#8fa0c0") }, al);
                    i += 2.0;
                }
                if lit {
                    ep(cv, x - 7.0, y + 1.0, hex("#ff3a3a"), al);
                    ep(cv, x + 7.0, y + 1.0, hex("#3aff6a"), al);
                    cv.hl(x - 6.0, y + 5.0, 13, p::GLOW, 0.15 * al);
                }
                cv.hl(x - 6.0, y + 4.0, 13, hex("#e8f4ff"), 0.18 * al);
            }
            "cars" => {
                for cr in a.ext::<Vec<Car>>() {
                    let t = a.tt - cr.s;
                    if t < 0.0 {
                        continue;
                    }
                    let x = if cr.d > 0.0 {
                        -4.0 + t * 16.0
                    } else {
                        130.0 - t * 16.0
                    };
                    let y = if cr.d > 0.0 { 38.0 } else { 37.0 };
                    if !(-4.0..=130.0).contains(&x) {
                        continue;
                    }
                    let rx = m::round(x);
                    cv.hl(rx, y, 3, cr.col, 1.0);
                    ep(
                        cv,
                        rx + if cr.d > 0.0 { 3.0 } else { -1.0 },
                        y,
                        if q.day {
                            hex("#fff0c0")
                        } else {
                            hex("#ffffff")
                        },
                        1.0,
                    );
                    if !q.day {
                        ehalo(
                            cv,
                            rx + if cr.d > 0.0 { 4.0 } else { -2.0 },
                            y,
                            2.0,
                            hex("#fff0c0"),
                            0.4,
                        );
                    }
                }
            }
            "cormorant" => {
                let col = hex("#1c2448");
                let flap = (m::floor(a.tt * 6.0) as i64) % 2 == 0;
                if pr < 0.35 {
                    let u = pr / 0.35;
                    ebird(
                        cv,
                        a.x - 14.0 + 14.0 * u,
                        24.0 + 20.0 * u * u,
                        flap,
                        col,
                        1.0,
                    );
                } else if pr < 0.55 {
                    ering(
                        cv,
                        a.x,
                        45.0,
                        (pr - 0.35) * 25.0,
                        (pr - 0.35) * 8.0,
                        hex("#ffffff"),
                        0.8 * (1.0 - (pr - 0.35) / 0.2),
                    );
                } else if pr > 0.72 {
                    let v = (pr - 0.72) / 0.28;
                    er(cv, a.x + 9.0, 45.0, 2, 1, col, 1.0 - v * 0.5);
                    ep(cv, a.x + 11.0, 44.0, col, 1.0 - v * 0.5);
                    ering(
                        cv,
                        a.x + 9.0,
                        46.0,
                        v * 6.0,
                        v * 2.0,
                        hex("#e0f0ff"),
                        0.5 * (1.0 - v),
                    );
                }
            }
            _ => {}
        }
    }
}
