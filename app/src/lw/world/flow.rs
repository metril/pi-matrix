//! Flow: Wind Field (REF L1605-1686) and `EVD.flow`.

use super::common::{grain, noise3, sky_bands, wk, Wk};
use super::evfx::{ehalo, env, ep, in_zone};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};

const GW: usize = 34;
const GH: usize = 18;

struct Sys {
    x0: f64,
    x1: f64,
    n: usize,
    px: Vec<f32>,
    py: Vec<f32>,
    pa: Vec<f32>,
    pl: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    psi: Vec<f32>,
    act: usize,
}

impl Sys {
    fn new(ev: &mut dyn Rand, x0: f64, x1: f64, n: usize) -> Self {
        let mut s = Sys {
            x0,
            x1,
            n,
            px: vec![0.0; n],
            py: vec![0.0; n],
            pa: vec![0.0; n],
            pl: vec![0.0; n],
            vx: vec![0.0; GW * GH],
            vy: vec![0.0; GW * GH],
            psi: vec![0.0; (GW + 1) * (GH + 1)],
            act: n,
        };
        for i in 0..n {
            s.respawn(ev, i, true);
        }
        s
    }

    fn respawn(&mut self, ev: &mut dyn Rand, i: usize, first: bool) {
        self.px[i] = r_r(ev, self.x0, self.x1) as f32;
        self.py[i] = r_r(ev, 0.0, H as f64) as f32;
        self.pa[i] = if first { r_r(ev, 0.0, 4.0) as f32 } else { 0.0 };
        self.pl[i] = r_r(ev, 3.0, 8.0) as f32;
    }

    fn field(
        &mut self,
        off: &[f64; 3],
        time: f64,
        wind: f64,
        storm: bool,
        gust: Option<f64>,
        vort: Option<(f64, f64, f64)>,
    ) {
        let sc = (if storm { 0.1 } else { 0.05 }) * 4.0;
        let pw = GW + 1;
        for j in 0..=GH {
            for i in 0..=GW {
                let (fi, fj) = (i as f64, j as f64);
                self.psi[j * pw + i] =
                    (noise3(fi * sc + off[0], fj * sc + off[1], time * 0.25 + off[2])
                        + 0.5 * noise3(fi * sc * 2.1 + off[2], fj * sc * 2.1 + off[0], time * 0.4))
                        as f32;
            }
        }
        let s = 2.0 + wind / 40.0 * 28.0;
        for j in 0..GH {
            for i in 0..GW {
                let pp = |a: usize, b: usize| self.psi[a * pw + b] as f64;
                let dpy = pp(j + 1, i) - pp(j, i);
                let dpx = pp(j, i + 1) - pp(j, i);
                let mut cx = dpy * 3.4;
                let mut cy = -dpx * 3.4;
                let mg = m::sqrt(cx * cx + cy * cy);
                if mg > 1.3 {
                    cx *= 1.3 / mg;
                    cy *= 1.3 / mg;
                }
                let mut vx = (0.85 + cx * 0.9) * s;
                let mut vy = cy * 0.9 * s;
                let (xx, yy) = (i as f64 * 4.0, j as f64 * 4.0);
                if let Some(gx) = gust {
                    let gd = xx - gx;
                    if f64::abs(gd) < 14.0 {
                        let gk = 1.0 + 2.0 * (1.0 - f64::abs(gd) / 14.0);
                        vx *= gk;
                        vy *= gk;
                    }
                }
                if let Some((vxp, vyp, vk)) = vort {
                    let dx = xx - vxp;
                    let dy = yy - vyp;
                    let r = m::sqrt(dx * dx + dy * dy) + 0.01;
                    if r < 28.0 {
                        let w = vk * (1.0 - r / 28.0) * s * 1.6;
                        vx += -dy / r * w - dx / r * w * 0.35;
                        vy += dx / r * w - dy / r * w * 0.35;
                    }
                }
                self.vx[j * GW + i] = vx as f32;
                self.vy[j * GW + i] = vy as f32;
            }
        }
    }

    fn vel(&self, x: f64, y: f64) -> [f64; 2] {
        let gx = clamp(x / 4.0, 0.0, 32.99);
        let gy = clamp(y / 4.0, 0.0, 16.99);
        let (i, j) = (gx as usize, gy as usize);
        let (fx, fy) = (gx - i as f64, gy - j as f64);
        let a = j * GW + i;
        let (b, c2) = (a + 1, a + GW);
        let d = c2 + 1;
        let g = |v: &[f32]| {
            v[a] as f64 * (1.0 - fx) * (1.0 - fy)
                + v[b] as f64 * fx * (1.0 - fy)
                + v[c2] as f64 * (1.0 - fx) * fy
                + v[d] as f64 * fx * fy
        };
        [g(&self.vx), g(&self.vy)]
    }

    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        ev: &mut dyn Rand,
        t: f64,
        dt: f64,
        cloudy: bool,
        tb: &mut [u8],
        snow: bool,
        pull: Option<[f64; 2]>,
    ) {
        let act = m::round(self.n as f64 * if cloudy { 0.6 } else { 1.0 }) as usize;
        let sp = if snow { 0.35 } else { 1.0 };
        for i in 0..act {
            let v = self.vel(self.px[i] as f64, self.py[i] as f64);
            let (ox, oy) = (self.px[i] as f64, self.py[i] as f64);
            let wob = if snow {
                m::sin(t * 2.0 + i as f64) * 4.0
            } else {
                0.0
            };
            let mut vx = v[0] * sp;
            let mut vy = v[1] * sp + wob;
            if let Some(pl) = pull {
                let (dx, dy) = (pl[0] - ox, pl[1] - oy);
                let d = m::sqrt(dx * dx + dy * dy);
                if d < 34.0 && d > 1.0 {
                    vx += dx / d * 7.0 * (1.0 - d / 34.0);
                    vy += dy / d * 7.0 * (1.0 - d / 34.0);
                }
            }
            self.px[i] = (ox + vx * dt) as f32;
            self.py[i] = (oy + vy * dt) as f32;
            self.pa[i] = (self.pa[i] as f64 + dt) as f32;
            let (nx, ny) = (self.px[i] as f64, self.py[i] as f64);
            if nx < self.x0
                || nx >= self.x1
                || ny < 0.0
                || ny >= H as f64
                || self.pa[i] > self.pl[i]
            {
                self.respawn(ev, i, false);
                continue;
            }
            let n = f64::max(1.0, m::ceil(f64::max(f64::abs(nx - ox), f64::abs(ny - oy))));
            let mut q = 1.0;
            while q <= n {
                let xx = m::floor(ox + (nx - ox) * q / n);
                let yy = m::floor(oy + (ny - oy) * q / n);
                if xx >= self.x0 && xx < self.x1 && yy >= 0.0 && yy < H as f64 {
                    tb[yy as usize * W + xx as usize] = if snow { 170 } else { 255 };
                }
                q += 1.0;
            }
        }
        self.act = act;
    }
}

fn flow_lut(k: &super::common::K, cloudy: bool, haze: f64) -> Vec<Rgb> {
    let b8 = sky_bands(k, 8, haze);
    (0..16)
        .map(|l| {
            let t = l as f64 / 15.0;
            let mut c = mix(b8[4], b8[7], t);
            c = mix(
                mix(hex("#101a38"), c, 0.35 + 0.65 * t),
                hex("#fff1dc"),
                0.18 * t * t,
            );
            if cloudy {
                c = mix(c, hex("#8a93a8"), 0.45);
            }
            scl(c, 1.0 * (0.5 + 0.5 * m::pow(t, 0.6)))
        })
        .collect()
}

struct Rs {
    x: f64,
    y: f64,
    v: f64,
}

struct FlowSt {
    off: [f64; 3],
    m: Sys,
    f: Sys,
    tb: Vec<u8>,
    t: f64,
    rs: Vec<Rs>,
}

#[derive(Default)]
pub struct Flow {
    wk: Wk,
    st: Option<FlowSt>,
    /// REF `lan.x/lan.y`: the lantern drifts inside `draw`.
    lan: (f64, f64),
}

impl Flow {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 3] = [
    EvDef::new("gust", 420.0, 5.0),
    EvDef::new("vortex", 900.0, 20.0).ok(|q| q.wind < 20.0),
    EvDef::new("lantern", 1500.0, 40.0)
        .nat()
        .ok(|q| q.night || q.lights),
];

impl World for Flow {
    fn id(&self) -> &'static str {
        "flow"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let (t, dt) = (k.t, k.dt);
        if self.st.is_none() {
            let ev = &mut *f.ev;
            let off = [
                r_r(ev, 0.0, 500.0),
                r_r(ev, 0.0, 500.0),
                r_r(ev, 0.0, 500.0),
            ];
            let sm = Sys::new(ev, 0.0, 96.0, 300);
            let sf = Sys::new(ev, 96.0, 128.0, 70);
            self.st = Some(FlowSt {
                off,
                m: sm,
                f: sf,
                tb: vec![0; W * H],
                t: 0.0,
                rs: Vec::new(),
            });
        }
        let gust = f.ev_of("gust").map(|a| -14.0 + a.p * 156.0);
        let vor = f.ev_of("vortex").map(|a| (a.x, a.y, env(a.p, 0.2, 0.8)));
        let lan_p = f.ev_of("lantern").map(|a| a.p);
        let st = self.st.as_mut().expect("flow state");
        st.t = t;
        st.m.field(&st.off, t, o.wind, k.storm, gust, vor);
        st.f.field(
            &st.off,
            t + 7.0,
            o.fwind.unwrap_or(o.wind),
            o.wx == super::Wx::Storm,
            None,
            None,
        );
        let dec = m::round(256.0 * m::exp(-dt * 2.0 * (1.0 + o.haze * 1.2))) as i32;
        for v in st.tb.iter_mut() {
            if *v != 0 {
                *v = ((*v as i32 * dec) >> 8) as u8;
            }
        }
        let pull = if k.lights { Some([8.0, 48.0]) } else { None };
        let snow = o.wx == super::Wx::Snow;
        let cloudy = o.wx == super::Wx::Cloudy;
        st.m.step(&mut *f.ev, st.t, dt, cloudy, &mut st.tb, snow, pull);
        st.f.step(&mut *f.ev, st.t, dt, cloudy, &mut st.tb, snow, None);
        let lut = flow_lut(&k, cloudy, o.haze);
        let bgb = sky_bands(&k, 8, 0.0);
        for y in 0..H {
            let bgc = scl(
                mix(bgb[usize::min(7, y >> 3)], hex("#06141a"), 0.55),
                0.6 + 0.2 * k.day_f,
            );
            for x in 0..W {
                let i = y * W + x;
                let mut vv = st.tb[i] as i32;
                if in_zone(x as i32, y as i32) {
                    vv = (vv as f64 * 0.35) as i32;
                }
                let cc = if vv < 6 { bgc } else { lut[(vv >> 4) as usize] };
                cv.fb[i * 3..i * 3 + 3].copy_from_slice(&cc);
            }
        }
        if k.lights {
            cv.halo(8.0, 48.0, 9.0, p::GLOW, 0.3);
            cv.px(8.0, 48.0, p::GLOW, 0.7);
        }
        for sy in [&st.m, &st.f] {
            for i in 0..sy.act {
                if sy.pa[i] < 0.05 {
                    continue;
                }
                let hx = m::floor(sy.px[i] as f64);
                let hy = m::floor(sy.py[i] as f64);
                let zz = hy < H as f64 && hx < W as f64 && in_zone(hx as i32, hy as i32);
                cv.px(
                    hx,
                    hy,
                    if snow { hex("#ffffff") } else { hex("#fff1dc") },
                    if zz {
                        0.3
                    } else if snow {
                        0.9
                    } else {
                        0.85
                    },
                );
            }
        }
        if o.wx == super::Wx::Rain || k.storm {
            while st.rs.len() < 120 {
                let x = r_r(&mut *f.ev, 0.0, 96.0);
                let y = r_r(&mut *f.ev, 0.0, H as f64);
                let v = r_r(&mut *f.ev, 30.0, 46.0);
                st.rs.push(Rs { x, y, v });
            }
            for r in st.rs.iter_mut() {
                r.y += r.v * dt;
                r.x += k.wf * 8.0 * dt;
                if r.y > H as f64 + 3.0 {
                    r.y = -3.0;
                    r.x = r_r(&mut *f.ev, 0.0, 96.0);
                }
                for j in 0..3 {
                    ep(cv, r.x, r.y - j as f64, p::RAIN, 0.6 - j as f64 * 0.18);
                }
            }
        } else {
            st.rs.clear();
        }
        if let Some(lp) = lan_p {
            let lv = st.m.vel(self.lan.0, self.lan.1);
            let lm = m::sqrt(lv[0] * lv[0] + lv[1] * lv[1]) + 0.01;
            self.lan.0 += lv[0] / lm * 2.0 * dt;
            self.lan.1 += lv[1] / lm * 2.0 * dt;
            let la = env(lp, 0.15, 0.8);
            ehalo(cv, self.lan.0, self.lan.1, 5.0, p::GLOW, 0.5 * la);
            ep(cv, self.lan.0, self.lan.1, hex("#fff1dc"), la);
        }
        grain(cv, &k, 0, H as i32, o.haze, Some(0), Some(W as i32));
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "vortex" => {
                a.x = r_i(ev, 24.0, 78.0);
                a.y = r_i(ev, 24.0, 44.0);
            }
            "lantern" => {
                a.x = r_r(ev, 4.0, 34.0);
                a.y = r_r(ev, 22.0, 46.0);
                self.lan = (a.x, a.y);
            }
            _ => {}
        }
    }
}
