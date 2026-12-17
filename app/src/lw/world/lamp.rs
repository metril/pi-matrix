//! Lamp: Glow Lamp metaballs (REF L1688-1752) and `EVD.lamp`.

use super::common::{grain, sky_bands, wk, Wk};
use super::evfx::{eline, env, in_zone};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, mix_lab, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};
use std::f64::consts::{PI, TAU};

struct Blob {
    xc: f64,
    yc: f64,
    ax: f64,
    ay: f64,
    px: f64,
    py: f64,
    r: f64,
    x: f64,
    y: f64,
}

fn lamp_blob(ev: &mut dyn Rand) -> Blob {
    let xc = r_r(ev, 30.0, 84.0);
    let yc = r_r(ev, 30.0, 46.0);
    let ax = r_r(ev, 6.0, 14.0);
    let ay = r_r(ev, 9.0, 15.0);
    let px = r_r(ev, 0.0, TAU);
    let py = r_r(ev, 0.0, TAU);
    let r = r_r(ev, 5.0, 7.5);
    Blob {
        xc,
        yc,
        ax,
        ay,
        px,
        py,
        r,
        x: 60.0,
        y: 40.0,
    }
}

/// REF `lampFut(n)`: the forecast blobs are never drawn, only their draws matter.
fn lamp_fut(ev: &mut dyn Rand, n: usize) {
    for _ in 0..n {
        r_r(ev, -2.0, 2.0);
        r_r(ev, 18.0, 44.0);
        r_r(ev, 0.0, TAU);
        r_r(ev, 0.0, TAU);
    }
}

struct Drp {
    x: f64,
    y: f64,
    v: f64,
    r: f64,
}

struct LampSt {
    b: Vec<Blob>,
    fn_: usize,
    dr: Vec<Drp>,
    emb: [u8; 42 * 8],
    et: f64,
}

#[derive(Default)]
pub struct Lamp {
    wk: Wk,
    st: Option<LampSt>,
}

impl Lamp {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 3] = [
    EvDef::new("merge", 360.0, 8.0),
    EvDef::new("bubble", 600.0, 6.0),
    EvDef::new("settle", 1800.0, 60.0).night().ok(|q| q.night),
];

impl World for Lamp {
    fn id(&self) -> &'static str {
        "lamp"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let (t, dt) = (k.t, k.dt);
        if self.st.is_none() {
            let ev = &mut *f.ev;
            lamp_fut(ev, 1);
            let b = (0..9).map(|_| lamp_blob(ev)).collect();
            self.st = Some(LampSt {
                b,
                fn_: 1,
                dr: Vec::new(),
                emb: [0; 42 * 8],
                et: 0.0,
            });
        }
        let st = self.st.as_mut().expect("lamp state");
        let nb = usize::min(
            9,
            (if k.storm { 7 } else { 5 }) + m::floor(k.wf * 3.0) as usize,
        );
        let v = (1.0 + 5.0 * k.wf) * if k.storm { 1.5 } else { 1.0 };
        let mg = f.ev_of("merge").map(|a| (a.x as usize, a.y as usize, a.p));
        let se = f.ev_of("settle").map(|a| a.p);
        let bu = f.ev_of("bubble").map(|a| (a.x, a.p));
        let ws = se.map_or(0.0, |p| env(p, 0.2, 0.8));
        for (i, b) in st.b.iter_mut().take(nb).enumerate() {
            b.px += dt * v / b.ax;
            b.py += dt * v / b.ay * 0.8;
            let xx = b.xc + b.ax * m::sin(b.px);
            let mut yy = b.yc + b.ay * m::sin(b.py);
            if xx < 66.0 && yy < 28.0 {
                yy = 28.0 + (yy - 28.0) * 0.3;
            }
            if ws != 0.0 {
                yy += (52.0 - yy) * ws * 0.9 - ws * i as f64 * 1.2;
            }
            b.x = xx;
            b.y = yy;
        }
        if let Some((ia, ib, mp)) = mg {
            let w = m::sin(PI * mp);
            let (ax, ay, bx, by) = (st.b[ia].x, st.b[ia].y, st.b[ib].x, st.b[ib].y);
            let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
            st.b[ia].x += (mx - ax) * w * 0.95;
            st.b[ia].y += (my - ay) * w * 0.95;
            st.b[ib].x += (mx - bx) * w * 0.95;
            st.b[ib].y += (my - by) * w * 0.95;
        }
        if k.rain && st.dr.len() < 4 && f.ev.u() < dt * 0.8 {
            let pb = &st.b[r_i(&mut *f.ev, 0.0, nb as f64 - 1.0) as usize];
            st.dr.push(Drp {
                x: pb.x,
                y: pb.y + pb.r * 0.8,
                v: 6.0,
                r: 1.9,
            });
        }
        for i in (0..st.dr.len()).rev() {
            let d = &mut st.dr[i];
            d.y += d.v * dt * 2.2;
            d.v += dt * 10.0;
            if d.y > 66.0 || !k.rain {
                st.dr.remove(i);
            }
        }
        let want = match o.wx {
            Wx::Clear => 1,
            Wx::Storm => 3,
            _ => 2,
        };
        if st.fn_ != want {
            st.fn_ = want;
            lamp_fut(&mut *f.ev, want);
        }
        let (day_k, dusk_k) = (k.day_f, k.dusk_f);
        let mut ca = mix(
            mix(hex("#ff7a3d"), hex("#4aa3ff"), day_k),
            hex("#ff7a3d"),
            dusk_k * 0.7,
        );
        let mut cb = mix(
            mix(hex("#e0457b"), hex("#bfe3ff"), day_k),
            hex("#e0457b"),
            dusk_k * 0.7,
        );
        if k.cloudy {
            ca = mix(ca, hex("#7484a8"), 0.55);
            cb = mix(cb, hex("#7484a8"), 0.4);
        }
        if k.snow {
            ca = mix(ca, hex("#bfe3ff"), 0.4);
            cb = mix(cb, hex("#ffffff"), 0.4);
        }
        let cols: Vec<_> = (0..6).map(|l| mix(ca, cb, l as f64 / 5.0)).collect();
        let bg8 = sky_bands(&k, 8, 0.0);
        let soft = 0.32 + o.haze * 0.7;
        let mut blobs: Vec<[f64; 3]> = Vec::with_capacity(nb + st.dr.len() + 1);
        for (i, b) in st.b.iter().take(nb).enumerate() {
            let sc = match mg {
                Some((ia, ib, mp)) if i == ia || i == ib => 1.0 + 0.5 * m::sin(PI * mp),
                _ => 1.0,
            };
            blobs.push([b.x, b.y, b.r * b.r * sc]);
        }
        for d in &st.dr {
            blobs.push([d.x, d.y, d.r * d.r]);
        }
        if let Some((bx, bp)) = bu {
            let by = 62.0 - bp * 52.0;
            blobs.push([bx, by, 2.6 * 2.6 * env(bp, 0.1, 0.9)]);
        }
        for y in 0..H {
            let bgc = mix(scl(bg8[usize::min(7, y >> 3)], 0.5), hex("#2c1442"), 0.22);
            for x in 0..W {
                let mut fs = 0.0;
                for bl in &blobs {
                    let dx = x as f64 - bl[0];
                    let dy = y as f64 - bl[1];
                    fs += bl[2] / (dx * dx + dy * dy + 0.5);
                }
                let zone = in_zone(x as i32, y as i32);
                let cc = if fs > 0.9 - soft * 0.2 {
                    let mut e = clamp((fs - (1.0 - soft * 0.5)) / (soft + 0.1), 0.0, 1.0);
                    let lv =
                        f64::min(5.0, m::floor(clamp((fs - 1.0) / 3.2, 0.0, 1.0) * 5.99)) as usize;
                    e = m::round(e * 4.0) / 4.0;
                    mix(bgc, cols[lv], e * if zone { 0.35 } else { 1.0 })
                } else {
                    bgc
                };
                let jj = (y * W + x) * 3;
                cv.fb[jj..jj + 3].copy_from_slice(&cc);
            }
        }
        if k.snow {
            let fi = (m::floor(t / 7.0) as usize) % nb;
            let ph = t % 7.0;
            if ph < 1.6 {
                let fb_ = &st.b[fi];
                let rr = fb_.r * 1.1;
                let hp: Vec<[f64; 2]> = (0..6)
                    .map(|i| {
                        let a = i as f64 * TAU / 6.0;
                        [fb_.x + m::cos(a) * rr, fb_.y + m::sin(a) * rr]
                    })
                    .collect();
                for i in 0..6 {
                    let (h1, h2) = (hp[i], hp[(i + 1) % 6]);
                    eline(
                        cv,
                        h1[0],
                        h1[1],
                        h2[0],
                        h2[1],
                        hex("#eaf2ff"),
                        0.8 * env(ph / 1.6, 0.25, 0.75),
                    );
                }
            }
        }
        if k.lights {
            st.et += dt;
            if st.et > 0.1 {
                st.et = 0.0;
                for x in 0..42 {
                    st.emb[7 * 42 + x] = 30 + (f.ev.u() * 8.0) as u8;
                }
                for y in 0..7 {
                    for x in 0..42usize {
                        let dxx =
                            clamp(x as f64 + ((f.ev.u() * 3.0) as i32) as f64 - 1.0, 0.0, 41.0)
                                as usize;
                        let src = st.emb[(y + 1) * 42 + dxx] as i32;
                        st.emb[y * 42 + x] = i32::max(0, src - (f.ev.u() * 9.0) as i32) as u8;
                    }
                }
            }
            for y in 0..6 {
                for x in 0..42 {
                    let hv = st.emb[(y + 2) * 42 + x];
                    if hv < 7 {
                        continue;
                    }
                    let tt = hv as f64 / 36.0;
                    cv.px(
                        (54 + x) as f64,
                        (58 + y) as f64,
                        mix_lab(
                            hex("#e0457b"),
                            hex("#ffd23f"),
                            clamp(tt * 1.3 - 0.1, 0.0, 1.0),
                        ),
                        clamp(tt * 1.5, 0.0, 1.0) * 0.95,
                    );
                }
            }
        }
        grain(cv, &k, 0, H as i32, o.haze, Some(0), Some(W as i32));
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "merge" => {
                a.x = r_i(ev, 0.0, 3.0);
                a.y = a.x + 1.0;
            }
            "bubble" => a.x = r_r(ev, 66.0, 90.0),
            _ => {}
        }
    }
}
