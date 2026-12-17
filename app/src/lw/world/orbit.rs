//! Orbit (REF L1020-1067) and `EVD.orbit`.

use super::common::{wk, Mb, Wk};
use super::evfx::{ehalo, env, ep, shoot_draw, shoot_start, Shoot};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

#[derive(Default)]
pub struct Orbit {
    wk: Wk,
    hc: HCache,
}

const HC_BITS: u32 = 13;

/// Direct-mapped memo of `hsh` over integer lattice keys (exact: a hit returns the stored result).
struct HCache {
    key: Vec<i64>,
    val: Vec<f64>,
}

impl Default for HCache {
    fn default() -> Self {
        Self {
            key: vec![i64::MIN; 1 << HC_BITS],
            val: vec![0.0; 1 << HC_BITS],
        }
    }
}

impl HCache {
    #[inline]
    fn h(&mut self, n: f64) -> f64 {
        let k = n as i64;
        if k as f64 != n {
            return hsh(n);
        }
        let i = ((k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - HC_BITS)) as usize;
        if self.key[i] == k {
            return self.val[i];
        }
        let v = hsh(n);
        self.key[i] = k;
        self.val[i] = v;
        v
    }

    /// Same op order as `wnoise`.
    #[inline]
    fn noise(&mut self, x: f64, y: f64) -> f64 {
        let xi = m::floor(x);
        let yi = m::floor(y);
        let mut xf = x - xi;
        let mut yf = y - yi;
        xf = xf * xf * (3.0 - 2.0 * xf);
        yf = yf * yf * (3.0 - 2.0 * yf);
        let a = self.h(xi + yi * 57.0);
        let b = self.h(xi + 1.0 + yi * 57.0);
        let c = self.h(xi + (yi + 1.0) * 57.0);
        let d = self.h(xi + 1.0 + (yi + 1.0) * 57.0);
        a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf
    }

    /// Same as `wfbm`.
    fn fbm(&mut self, x: f64, y: f64) -> f64 {
        self.noise(x, y) * 0.55
            + self.noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3
            + self.noise(x * 4.3 + 9.1, y * 4.3 + 3.7) * 0.15
    }

    /// `clamp((wfbm - th) / 0.1, 0, 1)` with octaves skipped once the result is provably 0
    /// (each octave is a convex mix of values in [0,1)).
    fn cloud_alpha(&mut self, x: f64, y: f64, th: f64) -> f64 {
        let o0 = self.noise(x, y) * 0.55;
        if o0 + 0.45 + 1e-9 <= th {
            return 0.0;
        }
        let o1 = o0 + self.noise(x * 2.1 + 5.2, y * 2.1 + 1.3) * 0.3;
        if o1 + 0.15 + 1e-9 <= th {
            return 0.0;
        }
        let cn = o1 + self.noise(x * 4.3 + 9.1, y * 4.3 + 3.7) * 0.15;
        clamp((cn - th) / 0.1, 0.0, 1.0)
    }
}

impl Orbit {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 5] = [
    EvDef::new("meteor", 480.0, 1.0),
    EvDef::new("sat", 600.0, 20.0).night(),
    EvDef::new("thruster", 900.0, 2.0),
    EvDef::new("lightning", 1200.0, 2.0).ok(|q| q.storm),
    EvDef::new("comet", 3600.0, 120.0).night(),
];

impl World for Orbit {
    fn id(&self) -> &'static str {
        "orbit"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let r = 120.0;
        let cy = 36.0 + r;
        let s = &mut self.wk;
        let hc = &mut self.hc;
        s.rot += k.dt * (0.012 + k.wf * 0.02);
        s.cr += k.dt * (0.05 + k.wf * 0.35);
        let (rot, crr) = (s.rot, s.cr);
        let mut rg = Mb(21);
        for _ in 0..90 {
            let sx = m::floor(rg.frac() * W as f64);
            let sy = m::floor(rg.frac() * 56.0);
            let br = 0.4 + rg.frac() * 0.6;
            let ph = rg.frac();
            cv.px(
                sx,
                sy,
                if br > 0.85 {
                    hex("#ffffff")
                } else {
                    hex("#b8c4ff")
                },
                br * (0.7 + 0.3 * m::sin(t * 0.9 + ph * 9.0)),
            );
        }
        if k.sun_a > 0.3 {
            cv.halo(k.bx, k.by, 8.0, hex("#ffd870"), 0.35 * k.sun_a);
            cv.disc(k.bx, k.by, 3.0, hex("#fff4c0"), k.sun_a);
            for i in 5..14 {
                let rl = 0.5 * (1.0 - (i as f64 - 5.0) / 9.0) * k.sun_a;
                let fi = i as f64;
                cv.addpx(k.bx - fi, k.by, hex("#fff0c0"), rl);
                cv.addpx(k.bx + fi, k.by, hex("#fff0c0"), rl);
                cv.addpx(k.bx, k.by - fi, hex("#fff0c0"), rl * 0.8);
                cv.addpx(k.bx, k.by + fi, hex("#fff0c0"), rl * 0.8);
            }
        }
        if k.sun_a < 0.98 {
            cv.moon_disc(
                k.bx - 4.0,
                k.by - 4.0,
                9,
                0.38,
                p::MOON,
                Some(hex("#2a3a6a")),
                1.0 - k.sun_a,
            );
        }
        let txc = 70.0 + (0.12 - k.el) * 283.0;
        let th = if k.storm {
            0.45
        } else if k.rain {
            0.5
        } else if k.snow {
            0.52
        } else if k.cloudy {
            0.56
        } else {
            0.7
        };
        let cloud_c = if k.storm || k.rain {
            hex("#9aa4bc")
        } else {
            hex("#f2f6ff")
        };
        const C103E8A: Rgb = hex("#103e8a");
        const C2A78C0: Rgb = hex("#2a78c0");
        const C2AA07A: Rgb = hex("#2aa07a");
        const C3A8A48: Rgb = hex("#3a8a48");
        const C6AB8FF: Rgb = hex("#6ab8ff");
        const C7AC0FF: Rgb = hex("#7ac0ff");
        const CA08A50: Rgb = hex("#a08a50");
        const CB8D0E8: Rgb = hex("#b8d0e8");
        const CFF8A3A: Rgb = hex("#ff8a3a");
        const CFFB040: Rgb = hex("#ffb040");
        let (cx0, cx1) = (cv.clip.x0, cv.clip.x1);
        let mut x = cx0;
        while x < cx1 {
            let limb = cy - m::sqrt(r * r - (x - 64.0) * (x - 64.0));
            let y0 = m::ceil(limb);
            let dd0 = x - (txc + (y0 - 50.0) * 0.7);
            let l0 = clamp((dd0 + 5.0) / 10.0, 0.0, 1.0);
            let ar = 3 + m::round(k.haze * 3.0) as i32;
            for i in 1..=ar {
                let fi = i as f64;
                cv.px(
                    x,
                    y0 - fi,
                    mix(C2AA07A, if k.haze > 0.4 { CB8D0E8 } else { C6AB8FF }, l0),
                    (0.6 - fi * 0.6 / (ar as f64 + 1.0)) * (0.35 + 0.65 * l0),
                );
            }
            let mut y = y0;
            while y < H as f64 {
                let depth = y - limb;
                let u = (x - 64.0) / 64.0 * 1.6 + rot * 0.3;
                let v = m::sqrt(depth + 1.0) * 0.55;
                let n1 = hc.fbm(u * 1.3 + 3.1, v * 1.3 + 7.7);
                let land = n1 > 0.52;
                let base = if land {
                    mix(C3A8A48, CA08A50, clamp((n1 - 0.52) * 4.0, 0.0, 1.0))
                } else {
                    mix(C103E8A, C2A78C0, clamp((n1 - 0.4) * 6.0, 0.0, 1.0))
                };
                let dd = x - (txc + (y - 50.0) * 0.7);
                let mut l = clamp((dd + 5.0) / 10.0, 0.0, 1.0);
                l = l * l * (3.0 - 2.0 * l);
                let mut col = mix(scl(base, 0.12), base, l);
                if k.el < 0.5 {
                    col = mix(col, CFF8A3A, m::exp(-m::pow(dd / 5.0, 2.0)) * 0.5);
                }
                if depth < 3.0 {
                    col = mix(col, C7AC0FF, (1.0 - depth / 3.0) * 0.45 * (0.3 + 0.7 * l));
                }
                let cu = u * 1.5;
                let cvv = v * 1.9;
                let ca = hc.cloud_alpha(
                    cu * 1.4 + crr + 0.7 * m::sin(cvv * 2.2 + crr * 0.6),
                    cvv * 2.0 + 0.8 * m::cos(cu * 1.6 + crr * 0.4),
                    th,
                );
                if ca > 0.0 {
                    col = mix(col, mix(scl(cloud_c, 0.16), cloud_c, l), ca * 0.9);
                }
                if k.lights && land && l < 0.55 {
                    let cl = hc.fbm(u * 5.0 + 9.0, v * 5.0 + 2.0);
                    if cl > 0.5 && bayer(x as i32, y as i32) < (cl - 0.45) * 2.6 {
                        col = mix(
                            col,
                            CFFB040,
                            (1.0 - l / 0.55)
                                * (1.0 - ca * 0.75)
                                * (0.75 + 0.25 * m::sin(t * 2.0 + x)),
                        );
                    }
                }
                cv.px(x, y, col, 1.0);
                y += 1.0;
            }
            x += 1.0;
        }
        if k.storm && self.wk.fl > 0.05 {
            let (lx, ly, fl) = (self.wk.lx, self.wk.ly, self.wk.fl);
            cv.halo(m::round(lx), m::round(ly), 6.0, hex("#d8e0ff"), 0.9 * fl);
            cv.px(lx, ly, hex("#ffffff"), 1.0);
        }
        // station window frame
        let fr = hex("#3a4660");
        let fi = hex("#566285");
        let fd = hex("#232b44");
        let crn = 6.0;
        for y in 0..H {
            for x in 0..W {
                let ex = x.min(W - 1 - x) as f64;
                let ey = y.min(H - 1 - y) as f64;
                let in_c = ex < crn
                    && ey < crn
                    && m::sqrt(
                        (crn - ex - 0.5) * (crn - ex - 0.5) + (crn - ey - 0.5) * (crn - ey - 0.5),
                    ) > crn;
                let mn = ex.min(ey);
                if in_c {
                    cv.px(x as f64, y as f64, fr, 1.0);
                } else if mn == 0.0 {
                    cv.px(x as f64, y as f64, fi, 1.0);
                } else if mn == 1.0 {
                    cv.px(x as f64, y as f64, fr, 1.0);
                } else if mn == 2.0 && ex >= crn - 1.0 && ey >= crn - 1.0 {
                    cv.px(x as f64, y as f64, fd, 0.6);
                }
            }
        }
        let mut x = 16;
        while x < W - 8 {
            cv.px(x as f64, 0.0, hex("#aab4d0"), 1.0);
            cv.px(x as f64, (H - 1) as f64, hex("#aab4d0"), 1.0);
            x += 32;
        }
        let mut y = 16;
        while y < H - 8 {
            cv.px(0.0, y as f64, hex("#aab4d0"), 1.0);
            cv.px((W - 1) as f64, y as f64, hex("#aab4d0"), 1.0);
            y += 24;
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "meteor" => a.set_ext(shoot_start(ev)),
            "sat" => {
                a.x = r_r(ev, 6.0, 20.0);
                a.y = r_r(ev, 16.0, 30.0);
                let dy = r_r(ev, -0.3, 0.3);
                a.set_ext(dy);
            }
            "lightning" => {
                a.x = r_i(ev, 16.0, 80.0);
                a.y = r_i(ev, 48.0, 58.0);
            }
            "comet" => {
                a.x = r_r(ev, 8.0, 30.0);
                a.y = r_r(ev, 8.0, 14.0);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, _q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "meteor" => shoot_draw(cv, a.ext::<Shoot>(), pr, false, 0.0),
            "sat" => {
                let dy = *a.ext::<f64>();
                let x = a.x + pr * a.dur * 4.0;
                let y = a.y + dy * pr * a.dur * 2.0;
                let al = env(pr, 0.04, 0.96);
                ep(cv, x, y, hex("#ffffff"), al);
                if (m::floor(a.tt * 1.2) as i64) % 4 == 0 {
                    ep(cv, x - 1.0, y, hex("#8fa0c0"), al * 0.7);
                    ep(cv, x + 1.0, y, hex("#8fa0c0"), al * 0.7);
                }
            }
            "thruster" => {
                let al = env(pr, 0.15, 0.7);
                for i in 0..6 {
                    let fi = i as f64;
                    let d = pr * 7.0 + fi * 1.2;
                    ehalo(
                        cv,
                        4.0 + d,
                        30.0 + m::sin(fi * 2.3) * d * 0.35,
                        1.0 + m::round(d / 4.0),
                        hex("#e8f0ff"),
                        0.55 * al * (1.0 - fi / 7.0),
                    );
                }
            }
            "lightning" => {
                let ph = a.tt * 1.5;
                let al = if ph < 2.0 {
                    0.5 - 0.5 * m::cos(ph * TAU)
                } else {
                    0.0
                };
                ehalo(cv, a.x, a.y, 7.0, hex("#d8e0ff"), 0.3 * al);
            }
            "comet" => {
                let x = a.x + pr * 72.0;
                let y = a.y + pr * 20.0;
                let al = env(pr, 0.05, 0.95);
                for i in 1..13 {
                    let fi = i as f64;
                    ep(
                        cv,
                        x - fi,
                        y - fi * 0.28 + ((i % 2) as f64) * 0.4,
                        hex("#bfe3ff"),
                        al * 0.7 * (1.0 - fi / 13.0),
                    );
                }
                ep(cv, x, y, hex("#ffffff"), al);
                ep(cv, x + 1.0, y, hex("#e8f4ff"), al * 0.8);
            }
            _ => {}
        }
    }
}
