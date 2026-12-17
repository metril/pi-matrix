//! Marsh: Boardwalk Marsh (REF L1910-1955) and `EVD.marsh`.

use super::common::{sky_fill, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Rip, Wk};
use super::evfx::{dir_of, ebird, env, ep, er, ering, sil};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};

struct MarshSt {
    rp: Vec<Rip>,
    acc: f64,
    ph: f64,
}

#[derive(Default)]
pub struct Marsh {
    wk: Wk,
    st: Option<MarshSt>,
}

impl Marsh {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Goose {
    dx: f64,
    dy: f64,
    ph: f64,
}

static EVD: [EvDef; 4] = [
    EvDef::new("duck", 480.0, 30.0).night(),
    EvDef::new("frog", 360.0, 2.0).ok(|q| !q.snow),
    EvDef::new("geese", 1200.0, 15.0).ok(|q| q.day),
    EvDef::new("mist", 1800.0, 45.0)
        .night()
        .ok(|q| q.night && q.haze > 0.3),
];

fn blade_line(cv: &mut Canvas, x: f64, y0: f64, y1: f64, bend: f64, h: f64, col: Rgb) {
    let mut y = y0;
    while y >= y1 {
        let f = (y0 - y) / h;
        cv.px(x + m::round(bend * f * f), y, col, 1.0);
        y -= 1.0;
    }
}

impl World for Marsh {
    fn id(&self) -> &'static str {
        "marsh"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let (t, dt) = (k.t, k.dt);
        if self.st.is_none() {
            self.st = Some(MarshSt {
                rp: Vec::new(),
                acc: 0.0,
                ph: r_r(&mut *f.ev, 0.0, 6.0),
            });
        }
        let st = self.st.as_mut().expect("marsh state");
        sky_fill(cv, &k, 0.0, 40.0, 8, None);
        w_stars(cv, &k, 0.0, 28.0, 40, 43, None);
        w_body(cv, &k, Some(38.0));
        w_clouds(cv, &k, -2.0, None);
        let tc = mix(
            mix(hex("#1f5566"), k.sky[2], o.haze * 0.7),
            hex("#0f2a34"),
            k.night_f * 0.4,
        );
        for xi in 0..W {
            let x = xi as f64;
            let th = 3.0
                + m::round(2.0 * m::sin(x * 0.17 + st.ph) + 1.5 * m::sin(x * 0.43))
                + if hsh(x * 5.0) > 0.8 { 1.0 } else { 0.0 };
            cv.vl(x, 38.0 - th, th as i32 + 2, tc, 1.0);
        }
        let mut wt = mix(
            mix(k.sky[2], k.sky[1], 0.35),
            hex("#0a2a4a"),
            0.18 + 0.2 * k.night_f,
        );
        if k.cloudy {
            wt = mix(wt, hex("#586482"), 0.3);
        }
        for xi in 0..W {
            let x = xi as f64;
            let top = 38.0 + m::round(2.0 + 1.6 * m::sin(x * 0.07 + 1.0));
            let bot = 55.0 + m::round(1.8 * m::sin(x * 0.05));
            let mut y = top;
            while y < bot {
                let mut col = mix(wt, k.sky[0], clamp((y - top) / 18.0, 0.0, 1.0) * 0.3);
                let sh = hsh(x * 2.3 + y * 13.0 + m::floor(t * (1.5 + k.wf * 3.0)));
                if sh > if k.cloudy { 0.97 } else { 0.92 - k.wf * 0.05 } {
                    col = mix(col, hex("#e8f4ff"), 0.28);
                }
                if k.snow {
                    col = mix(col, hex("#d6e8f8"), k.sa * 0.85);
                    if hsh(x + y * 91.0) > 0.97 {
                        col = hex("#ffffff");
                    }
                }
                cv.px(x, y, col, 1.0);
                y += 1.0;
            }
            let mut y = bot;
            while y < H as f64 {
                cv.px(
                    x,
                    y,
                    w_tone(
                        &k,
                        if hsh(x * 3.0 + y) > 0.85 {
                            hex("#2a6a50")
                        } else {
                            hex("#1f5566")
                        },
                    ),
                    1.0,
                );
                y += 1.0;
            }
            let mut y = 36.0;
            while y < top {
                cv.px(x, y, tc, 1.0);
                y += 1.0;
            }
        }
        let bw = mix(
            hex("#8fa0c0"),
            hex("#2a3550"),
            0.25 + 0.3 * k.night_f + if k.cloudy { 0.1 } else { 0.0 },
        );
        for y in 47..H as i32 {
            let fy = y as f64;
            let hw = m::round(1.0 + (fy - 47.0) * 0.36);
            cv.hl(60.0 - hw, fy, hw as i32 * 2 + 1, bw, 1.0);
            if m::floor(m::pow((fy - 46.0) / 17.0, 1.7) * 10.0)
                != m::floor(m::pow((fy - 47.0) / 17.0, 1.7) * 10.0)
            {
                cv.hl(60.0 - hw, fy, hw as i32 * 2 + 1, scl(bw, 0.55), 1.0);
            }
            cv.px(60.0 - hw, fy, scl(bw, 0.7), 1.0);
            cv.px(60.0 + hw, fy, scl(bw, 0.7), 1.0);
        }
        cv.vl(60.0, 31.0, 17, hex("#2a3550"), 1.0);
        cv.rect(58.0, 29.0, 5, 3, hex("#2a3550"), 1.0);
        cv.rect(
            59.0,
            30.0,
            3,
            2,
            if o.lights { p::GLOW } else { hex("#46506a") },
            1.0,
        );
        if o.lights {
            cv.halo(60.0, 30.0, 7.0, p::GLOW, 0.5);
            for y in 49..55 {
                let fy = y as f64;
                cv.hl(
                    59.0 + m::round(m::sin(t * 2.0 + fy) * 0.8),
                    fy,
                    3,
                    p::GLOW,
                    0.5 * (1.0 - (fy - 49.0) / 6.0),
                );
            }
        }
        if k.rain {
            st.acc += dt * if k.storm { 12.0 } else { 7.0 };
            while st.acc >= 1.0 {
                st.acc -= 1.0;
                if st.rp.len() < 22 {
                    let x = r_r(&mut *f.ev, 3.0, 92.0);
                    let y = r_r(&mut *f.ev, 42.0, 54.0);
                    st.rp.push(Rip { x, y, a: 0.0 });
                }
            }
        }
        for i in (0..st.rp.len()).rev() {
            let q = &mut st.rp[i];
            q.a += dt;
            if q.a > 1.0 {
                st.rp.remove(i);
                continue;
            }
            ering(
                cv,
                q.x,
                q.y,
                q.a * 5.0,
                q.a * 1.7,
                hex("#e8f4ff"),
                0.75 * (1.0 - q.a),
            );
        }
        let reeds = |cv: &mut Canvas, x0: i32, x1: i32, seed: f64| {
            let mut rx = x0;
            while rx < x1 {
                let r = rx as f64;
                let h = 12.0 + m::floor(hsh(r * 1.9 + seed) * 14.0);
                let lash = if k.storm {
                    m::sin(t * 7.0 + r) * 1.5
                } else {
                    0.0
                };
                let bend = k.wf * 3.0
                    + m::sin(k.sw * 1.3 + r * 0.4) * k.wf * 1.2
                    + lash
                    + m::sin(t * 0.8 + r) * 0.4;
                let mut col = if hsh(r + seed) > 0.5 {
                    hex("#34c27e")
                } else {
                    hex("#1f5566")
                };
                if k.night_f > 0.3 {
                    col = mix(col, hex("#0f2a34"), 0.45);
                }
                blade_line(cv, r, 63.0, 63.0 - h, bend, h, w_tone(&k, col));
                if hsh(r * 3.0 + seed) > 0.62 {
                    let tx = r + m::round(bend);
                    let ty = 63.0 - h + m::round(m::sin(t * 1.2 + r) * 0.6);
                    cv.rect(
                        tx,
                        ty - 1.0,
                        2,
                        3,
                        if k.snow {
                            hex("#ffffff")
                        } else {
                            w_tone(&k, hex("#7a4a30"))
                        },
                        1.0,
                    );
                } else if k.snow {
                    cv.px(r + m::round(bend), 63.0 - h, hex("#ffffff"), 1.0);
                }
                rx += 2;
            }
        };
        reeds(cv, 0, 31, 0.0);
        reeds(cv, 70, 96, 50.0);
        w_haze(cv, &k, 36, 7, None, Some(0.8));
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
            "duck" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 10.0, 24.0)
                } else {
                    r_i(ev, 52.0, 66.0)
                };
                a.y = r_i(ev, 44.0, 50.0);
            }
            "frog" => {
                a.x = r_i(ev, 22.0, 90.0);
                a.y = r_i(ev, 42.0, 52.0);
            }
            "geese" => {
                dir_of(a, ev);
                a.y = r_r(ev, 12.0, 20.0);
                let mut o = Vec::with_capacity(7);
                for i in 0..7 {
                    let fi = i as f64;
                    let c = m::ceil(fi / 2.0);
                    let dx = -c * 4.0 * a.dir + r_r(ev, -0.8, 0.8);
                    let dy = (if i == 0 {
                        0.0
                    } else {
                        (if i % 2 == 1 { 1.0 } else { -1.0 }) * c * 2.4
                    }) + r_r(ev, -0.5, 0.5);
                    let ph = r_r(ev, 0.0, 6.0);
                    o.push(Goose { dx, dy, ph });
                }
                a.set_ext(o);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "duck" => {
                let x = a.x + a.dir * 45.0 * pr;
                let y = a.y;
                let al = env(pr, 0.06, 0.94);
                let col = if q.day { hex("#8a5a3a") } else { sil(q) };
                for i in 1..=9 {
                    let fi = i as f64;
                    let aa = 0.5 * (1.0 - fi / 9.0) * al;
                    ep(
                        cv,
                        x - a.dir * fi * 1.4,
                        y + 1.0 + fi * 0.35,
                        hex("#e8f4ff"),
                        aa,
                    );
                    ep(
                        cv,
                        x - a.dir * fi * 1.4,
                        y + 1.0 - fi * 0.35,
                        hex("#e8f4ff"),
                        aa,
                    );
                }
                er(cv, x - 2.0, y, 5, 2, col, al);
                ep(
                    cv,
                    x + a.dir * 3.0,
                    y - 1.0,
                    if q.day { hex("#34c27e") } else { col },
                    al,
                );
                ep(
                    cv,
                    x + a.dir * 4.0,
                    y - 1.0,
                    hex("#e0a23a"),
                    al * if q.day { 1.0 } else { 0.0 },
                );
                ep(cv, x - a.dir * 2.0, y - 1.0, col, al);
            }
            "frog" => {
                ering(
                    cv,
                    a.x,
                    a.y,
                    pr * 5.5,
                    pr * 2.0,
                    hex("#e8f4ff"),
                    0.85 * (1.0 - pr),
                );
                if pr < 0.3 {
                    ep(cv, a.x, a.y - 1.0, hex("#34c27e"), 1.0 - pr / 0.3);
                }
            }
            "geese" => {
                let lead = if a.dir > 0.0 {
                    -10.0 + pr * 150.0
                } else {
                    138.0 - pr * 150.0
                };
                let col = if q.day { hex("#2a3550") } else { sil(q) };
                for b in a.ext::<Vec<Goose>>() {
                    let up = (m::floor(a.tt * 3.0 + b.ph) as i64) % 2 == 0;
                    ebird(
                        cv,
                        lead + b.dx,
                        a.y + b.dy + m::sin(a.tt * 1.1 + b.ph),
                        up,
                        col,
                        1.0,
                    );
                }
            }
            "mist" => {
                let cx = -30.0 + pr * 135.0;
                let al = env(pr, 0.1, 0.9);
                let off = (a.tt * 3.0) as i32;
                for y in 39..55 {
                    for x in 0..95 {
                        let d = (x as f64 - cx) / 28.0;
                        if d * d < 1.0
                            && bayer(x - off, y)
                                < 0.55 * (1.0 - d * d) * (1.0 - f64::abs(y as f64 - 47.0) / 9.0)
                        {
                            ep(cv, x as f64, y as f64, hex("#c8d4e8"), 0.35 * al);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
