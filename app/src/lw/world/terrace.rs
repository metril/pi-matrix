//! Terrace: Rice Terraces (REF L1870-1908) and `EVD.terrace`.

use super::alpine::snow_mix_c;
use super::common::{sky_bands, sky_fill, w_body, w_clouds, w_precip, w_stars, w_tone, wk, Wk};
use super::evfx::{env, ep, er, ering, leg_flip, wing_bird};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

struct TerRip {
    x: f64,
    y: f64,
    a: f64,
}

struct TerSt {
    ph: [f64; 10],
    rp: Vec<TerRip>,
    acc: f64,
}

fn ter_bound(ph: &[f64; 10], i: usize, x: f64) -> f64 {
    24.0 + i as f64 * 4.4 + 2.2 * m::sin(x * 0.045 + ph[i]) + 1.2 * m::sin(x * 0.11 + ph[i] * 2.0)
}

#[derive(Default)]
pub struct Terrace {
    wk: Wk,
    st: Option<TerSt>,
}

impl Terrace {
    pub fn new() -> Self {
        Self::default()
    }
}

struct Fly {
    x: f64,
    y: f64,
    ph: f64,
    ax: f64,
}

static EVD: [EvDef; 3] = [
    EvDef::new("heron", 600.0, 15.0).ok(|q| q.day && !q.storm),
    EvDef::new("dragonfly", 480.0, 6.0).ok(|q| q.day && q.clear),
    EvDef::new("firefly", 900.0, 40.0)
        .nat()
        .ok(|q| q.night && q.clear),
];

impl World for Terrace {
    fn id(&self) -> &'static str {
        "terrace"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let (t, dt) = (k.t, k.dt);
        if self.st.is_none() {
            let mut ph = [0.0; 10];
            for v in ph.iter_mut() {
                *v = r_r(&mut *f.ev, 0.0, TAU);
            }
            self.st = Some(TerSt {
                ph,
                rp: Vec::new(),
                acc: 0.0,
            });
        }
        let st = self.st.as_mut().expect("terrace state");
        sky_fill(cv, &k, 0.0, 30.0, 8, None);
        w_stars(cv, &k, 0.0, 22.0, 36, 37, None);
        w_body(cv, &k, Some(26.0));
        w_clouds(cv, &k, -3.0, None);
        let n = 9usize;
        let b8 = sky_bands(&k, 8, o.haze);
        let bank_t = w_tone(&k, hex("#34c27e"));
        let bank_s = scl(bank_t, 0.6);
        let (cx0, cx1) = (cv.clip.x0 as i32, cv.clip.x1 as i32);
        for xi in cx0..cx1 {
            let x = xi as f64;
            let mut bnd = [0.0; 10];
            for (i, b) in bnd.iter_mut().enumerate() {
                *b = ter_bound(&st.ph, i, x);
            }
            let mut idx = 0usize;
            for y in 22..H {
                let fy = y as f64;
                while idx < n && fy >= bnd[idx + 1] {
                    idx += 1;
                }
                if fy < bnd[0] {
                    continue;
                }
                let top_b = bnd[idx];
                let j = idx;
                let rel = fy - top_b;
                let far = clamp(j as f64 / (n - 1) as f64, 0.0, 1.0);
                let sc = b8[m::round((1.0 - far) * 4.0 + if rel > 2.0 { 0.0 } else { 1.0 })
                    .clamp(0.0, 7.0) as usize];
                let mut col = mix(
                    sc,
                    if j % 2 == 1 {
                        hex("#10305a")
                    } else {
                        hex("#1a4a6a")
                    },
                    0.22 + 0.12 * far,
                );
                col = scl(col, 0.8 + 0.25 * (j % 3) as f64 / 2.0 * k.day_f + 0.1);
                if hsh(x * 3.7 + fy * 11.0 + j as f64) + m::sin(t * 1.5 + x * 0.3 + fy) * 0.1
                    > 0.86 - k.wf * 0.12
                {
                    let sh = m::round(
                        m::sin((x + fy * 3.0) * 0.7 + t * (1.2 + k.wf * 4.0) + j as f64)
                            * (0.3 + k.wf * 1.4),
                    );
                    if sh >= 0.0 {
                        col = mix(col, hex("#ffffff"), 0.18 + 0.2 * k.day_f);
                    }
                }
                if rel < 1.6 {
                    col = bank_t;
                } else if rel < 2.6 {
                    col = mix(col, bank_s, 0.55);
                }
                if k.snow {
                    col = mix(col, hex("#eef3ff"), k.sa * 0.9);
                }
                cv.px(x, fy, col, 1.0);
            }
        }
        let hy = m::round(ter_bound(&st.ph, 3, 82.0)) - 1.0;
        cv.rect(77.0, hy, 11, 2, bank_t, 1.0);
        cv.rect(79.0, hy - 4.0, 7, 4, w_tone(&k, hex("#8a5a3a")), 1.0);
        for i in 0..4 {
            cv.hl(
                78.0 + i as f64,
                hy - 8.0 + i as f64,
                9 - 2 * i,
                snow_mix_c(&k, hex("#3a2a3a"), 1.0),
                1.0,
            );
        }
        cv.rect(
            81.0,
            hy - 3.0,
            2,
            2,
            if o.lights { p::GLOW } else { hex("#2a3550") },
            1.0,
        );
        if o.lights {
            cv.halo(82.0, hy - 2.0, 4.0, p::GLOW, 0.4);
            let ry = m::round(ter_bound(&st.ph, 5, 82.0)) + 3.0;
            for i in 0..4 {
                cv.px(
                    82.0 + m::round(m::sin(t * 2.0 + i as f64) * 0.7),
                    ry + i as f64,
                    p::GLOW,
                    0.6 - i as f64 * 0.14,
                );
            }
        }
        let md = (if k.cloudy {
            if k.storm {
                0.55
            } else {
                0.4
            }
        } else {
            0.1
        }) + o.haze * 0.5;
        let band = [30.0, 40.0, 50.0];
        for (i, &bd) in band.iter().enumerate() {
            let off = (t * 0.5 + i as f64 * 9.0) as i32;
            let wav: Vec<f64> = (0..W)
                .map(|x| 0.5 + 0.5 * m::sin(x as f64 * 0.05 + i as f64))
                .collect();
            let mut y = bd - 3.0;
            while y < bd + 3.0 {
                for x in 0..W as i32 {
                    if bayer(x - off, y as i32)
                        < md * (1.0 - f64::abs(y - bd) / 3.0) * wav[x as usize]
                    {
                        cv.px(x as f64, y - m::floor(o.haze * 3.0), p::CLOUD, 0.4);
                    }
                }
                y += 1.0;
            }
        }
        if k.rain {
            st.acc += dt * if k.storm { 14.0 } else { 8.0 };
            while st.acc >= 1.0 {
                st.acc -= 1.0;
                if st.rp.len() < 26 {
                    let x = r_r(&mut *f.ev, 2.0, 94.0);
                    let y = r_r(&mut *f.ev, 32.0, 62.0);
                    st.rp.push(TerRip { x, y, a: 0.0 });
                }
            }
        }
        for i in (0..st.rp.len()).rev() {
            let q = &mut st.rp[i];
            q.a += dt;
            if q.a > 1.1 {
                st.rp.remove(i);
                continue;
            }
            let r = q.a * 5.0;
            ering(
                cv,
                q.x,
                q.y,
                r,
                r * 0.35,
                hex("#e8f4ff"),
                0.8 * (1.0 - q.a / 1.1),
            );
            if q.a > 0.35 {
                ering(
                    cv,
                    q.x,
                    q.y,
                    (q.a - 0.35) * 5.0,
                    (q.a - 0.35) * 1.75,
                    hex("#e8f4ff"),
                    0.5 * (1.0 - q.a / 1.1),
                );
            }
        }
        if k.rain {
            w_precip(cv, &k, &mut self.wk, f.amb, 30.0, 62.0, false);
        } else if k.snow {
            w_precip(cv, &k, &mut self.wk, f.amb, 40.0, 62.0, false);
        } else {
            self.wk.p.clear();
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "heron" => {
                a.x = r_i(ev, 30.0, 62.0);
                let zero = [0.0; 10];
                let ph = self.st.as_ref().map_or(&zero, |s| &s.ph);
                a.y = m::round(ter_bound(ph, 5, a.x)) + 2.0;
            }
            "dragonfly" => {
                let mut pts = vec![[r_r(ev, 30.0, 80.0), r_r(ev, 28.0, 44.0)]];
                for i in 0..3 {
                    let nx = clamp(pts[i][0] + r_r(ev, -18.0, 18.0), 20.0, 90.0);
                    let ny = clamp(pts[i][1] + r_r(ev, -8.0, 8.0), 26.0, 46.0);
                    pts.push([nx, ny]);
                }
                a.set_ext(pts);
            }
            "firefly" => {
                let n = r_i(ev, 3.0, 6.0) as usize;
                let mut fl = Vec::with_capacity(n);
                for _ in 0..n {
                    let x = r_r(ev, 10.0, 88.0);
                    let y = r_r(ev, 30.0, 58.0);
                    let ph = r_r(ev, 0.0, 6.0);
                    let ax = r_r(ev, 2.0, 5.0);
                    fl.push(Fly { x, y, ph, ax });
                }
                a.set_ext(fl);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, _q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "heron" => {
                let col = hex("#d6deef");
                let up = leg_flip(a.tt, 2.0);
                let (sx, sy) = (a.x, a.y);
                if pr < 0.3 {
                    let u = pr / 0.3;
                    let x = 94.0 + (sx - 94.0) * u;
                    let y = 14.0 + (sy - 9.0 - 14.0) * u * u;
                    wing_bird(cv, x, y, up, col, 1.0, true);
                    ep(cv, x + 3.0, y + 1.0, hex("#e0a23a"), 1.0);
                } else if pr < 0.75 {
                    let hb = ((m::floor(a.tt * 1.5) as i64) % 2) as f64;
                    er(cv, sx, sy - 4.0, 3, 2, col, 1.0);
                    er(cv, sx + 2.0, sy - 8.0 + hb, 1, 4, col, 1.0);
                    ep(cv, sx + 3.0, sy - 8.0 + hb, hex("#e0a23a"), 1.0);
                    ep(cv, sx + 1.0, sy - 2.0, hex("#5a6a8a"), 1.0);
                    ep(cv, sx + 1.0, sy - 1.0, hex("#5a6a8a"), 1.0);
                    let r2 = a.tt % 2.0;
                    ering(
                        cv,
                        sx + 1.0,
                        sy + 1.0,
                        2.0 + r2 * 2.0,
                        0.8 + r2,
                        hex("#e8f4ff"),
                        0.4 * (1.0 - r2 / 2.0),
                    );
                } else {
                    let v = (pr - 0.75) / 0.25;
                    let x = sx - v * 60.0;
                    let y = sy - 9.0 - v * 16.0;
                    wing_bird(cv, x, y, up, col, 1.0, true);
                    ep(cv, x - 3.0, y + 1.0, hex("#e0a23a"), 1.0);
                }
            }
            "dragonfly" => {
                let pts = a.ext::<Vec<[f64; 2]>>();
                let h = f64::min(2.0, m::floor(pr / 0.22));
                let u = clamp((pr - h * 0.22) / 0.06, 0.0, 1.0);
                let pa = pts[h as usize];
                let pb = pts[usize::min(3, h as usize + 1)];
                let x = pa[0] + (pb[0] - pa[0]) * u;
                let y = pa[1]
                    + (pb[1] - pa[1]) * u
                    + if pr > 0.66 {
                        m::sin(a.tt * 3.0) * 0.8
                    } else {
                        0.0
                    };
                let w = ((m::floor(a.tt * 12.0) as i64) % 2) as f64;
                let al = env(pr, 0.06, 0.94);
                er(cv, x - 1.0, y, 3, 1, hex("#34c27e"), al);
                ep(cv, x - 2.0, y - 1.0 + w, hex("#d6deef"), al * 0.9);
                ep(cv, x + 2.0, y - 1.0 + w, hex("#d6deef"), al * 0.9);
            }
            "firefly" => {
                let al = env(pr, 0.15, 0.85);
                for fl in a.ext::<Vec<Fly>>() {
                    let aa = 0.3 + 0.25 * m::sin(a.tt * TAU * 0.5 + fl.ph);
                    ep(
                        cv,
                        fl.x + m::sin(a.tt * 0.2 + fl.ph) * fl.ax,
                        fl.y + m::sin(a.tt * 0.15 + fl.ph * 2.0) * 2.0,
                        hex("#e8ff70"),
                        aa * al,
                    );
                }
            }
            _ => {}
        }
    }
}
