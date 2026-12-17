//! Plasma Tide (REF L1316-1379) and `EVD.tide`.

use super::common::{dist8, drop_fall, grain, put_pal, sin8, sky_bands, wk, Drop};
use super::evfx::{edisc, ehalo, env, ep, in_zone};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::TAU;

const N8: usize = W * H;

struct St {
    p: [f64; 4],
    cyc: f64,
    buf: Vec<u8>,
    buf2: Vec<u8>,
    xa: [i16; W],
    ya: [i16; H],
    fx: [u8; W],
    d4: [u8; 256],
    pal: [u8; 48],
    zpal: [u8; 48],
    zone: Vec<bool>,
    pp: Vec<Drop>,
}

#[derive(Default)]
pub struct Tide {
    wk: super::common::Wk,
    st: Option<Box<St>>,
}

impl Tide {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("swell", 360.0, 8.0),
    EvDef::new("eddy", 540.0, 12.0),
    EvDef::new("glint", 720.0, 3.0).ok(|q| q.day),
    EvDef::new("moonpool", 1200.0, 30.0)
        .night()
        .ok(|q| q.night && q.clear),
];

fn tide_init(ev: &mut dyn Rand) -> St {
    let p = [
        r_r(ev, 0.0, TAU),
        r_r(ev, 0.0, TAU),
        r_r(ev, 0.0, TAU),
        r_r(ev, 0.0, TAU),
    ];
    let cyc = r_r(ev, 0.0, 16.0);
    St {
        p,
        cyc,
        buf: vec![0; N8],
        buf2: vec![0; N8],
        xa: [0; W],
        ya: [0; H],
        fx: [0; W],
        d4: [0; 256],
        pal: [0; 48],
        zpal: [0; 48],
        zone: (0..N8)
            .map(|i| in_zone((i % W) as i32, (i / W) as i32))
            .collect(),
        pp: Vec::new(),
    }
}

fn tide_pal(b8: &[Rgb], wx: Wx, out: &mut [u8; 48], zone: bool) {
    for i in 0..16usize {
        let bi = if i < 8 { i } else { 15 - i };
        let fb = bi as f64;
        let mut c = b8[bi];
        c = if bi < 4 {
            mix(c, hex("#06122e"), 0.62 * (1.0 - fb / 4.0))
        } else {
            mix(c, hex("#ffffff"), 0.28 * (fb - 3.0) / 4.0)
        };
        if i == 7 || i == 8 {
            c = mix(c, hex("#fff1dc"), 0.3);
        }
        match wx {
            Wx::Cloudy => c = mix(c, p::CLOUD, 0.32),
            Wx::Rain => c = mix(mix(c, p::CLOUD, 0.18), hex("#6fb4ff"), 0.12),
            Wx::Snow => c = mix(c, hex("#e8eefc"), 0.34),
            Wx::Storm => c = scl(mix(c, hex("#59627e"), 0.35), 0.8),
            Wx::Clear => {}
        }
        if zone {
            c = scl(mix(c, b8[3], 0.45), 0.62);
        }
        put_pal(out, i, c);
    }
}

impl World for Tide {
    fn id(&self) -> &'static str {
        "tide"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        if self.st.is_none() {
            self.st = Some(Box::new(tide_init(f.ev)));
        }
        let swell_p = f.ev_of("swell").map(|a| a.p);
        let eddy = f.ev_of("eddy").map(|a| (a.p, a.tt, a.x as i32, a.y as i32));
        let moon = f.ev_of("moonpool").map(|a| a.p);
        let st = self.st.as_mut().unwrap();
        let (dt, wf) = (k.dt, k.wf);
        let sp = 0.05 + wf * 0.55;
        let fm = 1.0 + wf;
        st.p[0] += sp * dt;
        st.p[1] += sp * dt * 0.8;
        st.p[2] -= sp * dt * 1.2;
        st.p[3] += sp * dt * 0.6;
        st.cyc += dt / (8.0 - 6.0 * wf);
        let pp: Vec<i32> = st.p.iter().map(|v| (v / TAU * 256.0) as i32).collect();
        let (p1, p2, p3, p4) = (pp[0], pp[1], pp[2], pp[3]);
        for (x, v) in st.xa.iter_mut().enumerate() {
            *v = (x as f64 * 6.4 * fm) as i32 as i16;
        }
        for (y, v) in st.ya.iter_mut().enumerate() {
            *v = (y as f64 * 8.6 * fm) as i32 as i16;
        }
        for (i, v) in st.d4.iter_mut().enumerate() {
            *v = (((i as f64 * 3.0 * fm) as i32) & 255) as u8;
        }
        let f0 = if k.storm { 22.0 } else { 11.0 };
        for (x, v) in st.fx.iter_mut().enumerate() {
            let mut ff = f0;
            if let Some(sp_) = swell_p {
                let dx = x as f64 - (-24.0 + sp_ * 176.0);
                ff = f0 * (1.0 + 0.5 * m::exp(-dx * dx / 300.0));
            }
            *v = f64::min(250.0, m::round(ff)) as u8;
        }
        let s8 = sin8();
        let d8 = dist8();
        for y in 0..H {
            let yy = st.ya[y] as i32;
            let row = y * W;
            for x in 0..W {
                let xa = st.xa[x] as i32;
                let sum = s8[((xa + p1) & 255) as usize] as i32
                    + s8[((yy + p2) & 255) as usize] as i32
                    + s8[(((xa >> 1) + (yy >> 1) + (xa >> 2) + p3) & 255) as usize] as i32
                    + s8[((st.d4[d8[row + x] as usize] as i32 + p4) & 255) as usize] as i32;
                let u = (((sum * st.fx[x] as i32) >> 3) + 512) >> 7;
                st.buf[row + x] = u.clamp(0, 7) as u8;
            }
        }
        if let Some((ep_, ett, ecx, ecy)) = eddy {
            st.buf2.copy_from_slice(&st.buf);
            let r_ = 13;
            let rot = ett * 0.5 * TAU * env(ep_, 0.15, 0.85);
            for j in -r_..=r_ {
                for i in -r_..=r_ {
                    let r = m::sqrt((i * i + j * j) as f64);
                    if r > r_ as f64 {
                        continue;
                    }
                    let an = rot * (1.0 - r / r_ as f64) * (1.0 - r / r_ as f64);
                    let (cs, sn) = (m::cos(an), m::sin(an));
                    let (fi, fj) = (i as f64, j as f64);
                    let sx = m::round(ecx as f64 + fi * cs - fj * sn).clamp(0.0, (W - 1) as f64);
                    let sy = m::round(ecy as f64 + fi * sn + fj * cs).clamp(0.0, (H - 1) as f64);
                    st.buf[((ecy + j) as usize) * W + (ecx + i) as usize] =
                        st.buf2[sy as usize * W + sx as usize];
                }
            }
        }
        let b8 = sky_bands(&k, 8, o.haze);
        tide_pal(&b8, o.wx, &mut st.pal, false);
        tide_pal(&b8, o.wx, &mut st.zpal, true);
        let cy = (m::floor(st.cyc) as i64 & 15) as usize;
        for (i, px) in cv.fb.chunks_exact_mut(3).enumerate().take(N8) {
            let pal = if st.zone[i] { &st.zpal } else { &st.pal };
            let pi = ((st.buf[i] as usize + cy) & 15) * 3;
            px.copy_from_slice(&pal[pi..pi + 3]);
        }
        if k.lights {
            for y in 56..H {
                cv.hl(
                    0.0,
                    y as f64,
                    W as i32,
                    p::GLOW,
                    0.28 * (y as f64 - 55.0) / 8.0,
                );
            }
        }
        grain(cv, &k, 0, H as i32, o.haze, Some(0), Some(W as i32));
        if let Some(mp) = moon {
            let my = 74.0 - mp * 34.0;
            let a = env(mp, 0.25, 0.8);
            ehalo(cv, 82.0, my, 10.0, p::MOON, 0.25 * a);
            edisc(cv, 82.0, m::round(my), 5.0, p::MOON, 0.8 * a);
        }
        if k.rain {
            drop_fall(
                cv,
                &mut st.pp,
                &k,
                f.ev,
                false,
                if k.storm { 110 } else { 70 },
                H as f64,
                k.wf,
            );
        } else if k.snow {
            drop_fall(cv, &mut st.pp, &k, f.ev, true, 50, H as f64, k.wf * 0.5);
        } else {
            st.pp.clear();
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "eddy" => {
                a.x = r_i(ev, 26.0, 88.0);
                a.y = r_i(ev, 32.0, 40.0);
            }
            "glint" => {
                a.y = r_i(ev, 22.0, 46.0);
                a.x = r_r(ev, 0.0, 6.0);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, _q: &EvQ, _f: &mut Fx) {
        if a.id == "glint" {
            let x = 4.0 + a.p * 120.0;
            for i in 0..3 {
                let xx = x - i as f64;
                ep(
                    cv,
                    xx,
                    a.y + 6.0 * m::sin(xx * 0.07 + a.x),
                    hex("#fff1dc"),
                    1.0 - i as f64 * 0.28,
                );
            }
        }
    }
}
