//! Reaction Script (REF L1381-1454) and `EVD.coral`: Gray-Scott on a Float32 grid.

use super::common::{sky_bands, wk, Wk};
use super::evfx::{ering, in_zone};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{bayer, Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_i, Rand};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};

const GW: usize = 64;
const GH: usize = 32;

fn gp(wx: Wx) -> (f64, f64) {
    match wx {
        Wx::Clear => (0.046, 0.0652),
        Wx::Cloudy => (0.03, 0.0575),
        Wx::Rain => (0.078, 0.061),
        Wx::Snow => (0.039, 0.058),
        Wx::Storm => (0.04, 0.0635),
    }
}

struct Gs {
    a: Vec<f32>,
    b: Vec<f32>,
    a2: Vec<f32>,
    b2: Vec<f32>,
}

fn gs_mk() -> Gs {
    let n = GW * GH;
    Gs {
        a: vec![1.0; n],
        b: vec![0.0; n],
        a2: vec![0.0; n],
        b2: vec![0.0; n],
    }
}

fn gs_seed(g: &mut Gs, cx: f64, cy: f64, r: i32) {
    for j in -r..=r {
        for i in -r..=r {
            let x = ((cx + i as f64 + GW as f64) % GW as f64) as usize;
            let y = ((cy + j as f64 + GH as f64) % GH as f64) as usize;
            g.b[y * GW + x] = 1.0;
            g.a[y * GW + x] = 0.0;
        }
    }
}

fn gs_step(g: &mut Gs, f: f64, kk: f64, ax: f64) {
    let (w, h) = (GW, GH);
    let mut wx = 0.09 * ax;
    let mut wy = 0.09 / ax;
    let mut wd = 0.0225;
    let tot = 2.0 * wx + 2.0 * wy + 4.0 * wd;
    let sc = if tot > 1.0 { 1.0 / tot } else { 1.0 };
    wx *= sc;
    wy *= sc;
    wd *= sc;
    let wc = 2.0 * wx + 2.0 * wy + 4.0 * wd;
    let (a, b) = (&g.a, &g.b);
    for y in 0..h {
        let yu = ((y + h - 1) % h) * w;
        let yd = ((y + 1) % h) * w;
        let yc = y * w;
        for x in 0..w {
            let xl = (x + w - 1) % w;
            let xr = (x + 1) % w;
            let i = yc + x;
            let (av, bv) = (a[i] as f64, b[i] as f64);
            let la = wx * (a[yc + xl] as f64 + a[yc + xr] as f64)
                + wy * (a[yu + x] as f64 + a[yd + x] as f64)
                + wd * (a[yu + xl] as f64
                    + a[yu + xr] as f64
                    + a[yd + xl] as f64
                    + a[yd + xr] as f64)
                - wc * av;
            let lb = wx * (b[yc + xl] as f64 + b[yc + xr] as f64)
                + wy * (b[yu + x] as f64 + b[yd + x] as f64)
                + wd * (b[yu + xl] as f64
                    + b[yu + xr] as f64
                    + b[yd + xl] as f64
                    + b[yd + xr] as f64)
                - wc * bv;
            let abb = av * bv * bv;
            let na = av + la - abb + f * (1.0 - av);
            let nb = bv + 0.5 * lb + abb - (kk + f) * bv;
            g.a2[i] = na.clamp(0.0, 1.0) as f32;
            g.b2[i] = nb.clamp(0.0, 1.0) as f32;
        }
    }
    std::mem::swap(&mut g.a, &mut g.a2);
    std::mem::swap(&mut g.b, &mut g.b2);
}

struct St {
    g: Gs,
    f: f64,
    k: f64,
    chk: f64,
}

/// Draws the seed points from the ev stream (the only RNG use of the init).
fn coral_pts(wx: Wx, ev: &mut dyn Rand) -> Vec<(f64, f64)> {
    let n = if wx == Wx::Storm { 44 } else { 26 };
    (0..n)
        .map(|_| {
            let x = r_i(ev, 2.0, GW as f64 - 3.0);
            let y = r_i(ev, 2.0, GH as f64 - 3.0);
            (x, y)
        })
        .collect()
}

fn coral_build(wx: Wx, pts: &[(f64, f64)]) -> St {
    let (f, k) = gp(wx);
    let mut s = St {
        g: gs_mk(),
        f,
        k,
        chk: 0.0,
    };
    for &(x, y) in pts {
        gs_seed(&mut s.g, x, y, 2);
    }
    for _ in 0..4200 {
        gs_step(&mut s.g, s.f, s.k, 1.0);
    }
    s
}

#[derive(Default)]
pub struct Coral {
    wk: Wk,
    st: Option<Box<St>>,
    pending: Option<std::sync::mpsc::Receiver<St>>,
    failed: bool,
}

static BUILDING: AtomicBool = AtomicBool::new(false);

/// Frees the process-wide build slot when the build thread ends (or panics).
struct BuildSlot;
impl Drop for BuildSlot {
    fn drop(&mut self) {
        BUILDING.store(false, Ordering::Release);
    }
}

impl Coral {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 3] = [
    EvDef::new("bloom", 300.0, 20.0),
    EvDef::new("wipe", 1500.0, 6.0),
    EvDef::new("pulse", 900.0, 10.0).ok(|q| q.storm),
];

fn coral_colors(k: &super::common::K, haze: f64) -> Vec<[Rgb; 16]> {
    let b8 = sky_bands(k, 8, 0.0);
    let c1 = mix(hex("#34c27e"), hex("#e0457b"), k.dusk_f);
    let c2 = mix(hex("#3b82f6"), hex("#ff7a3d"), k.dusk_f);
    let mut res = Vec::with_capacity(8);
    for base in b8.iter().take(8) {
        let mut row = [[0u8; 3]; 16];
        for (l, slot) in row.iter_mut().enumerate() {
            let bl = l as f64 / 15.0;
            let mut cb = mix(c1, c2, bl);
            if haze > 0.04 {
                cb = mix(cb, hex("#8fa0c0"), haze * 0.5);
            }
            let mut col = mix(*base, cb, f64::min(1.0, bl * 1.15));
            if k.lights && l >= 12 {
                col = mix(col, p::GLOW, 0.32 * (l as f64 - 11.0) / 4.0);
            }
            *slot = col;
        }
        res.push(row);
    }
    res
}

impl World for Coral {
    fn id(&self) -> &'static str {
        "coral"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        if self.st.is_none() && self.pending.is_none() && !self.failed {
            let pts = coral_pts(o.wx, f.ev);
            if super::ASYNC_INIT.load(Ordering::Relaxed) {
                // at most one background build process-wide; others retry next frame
                if BUILDING
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
                    .is_ok()
                {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let wx = o.wx;
                    std::thread::spawn(move || {
                        let _free = BuildSlot;
                        let _ = tx.send(coral_build(wx, &pts));
                    });
                    self.pending = Some(rx);
                }
            } else {
                self.st = Some(Box::new(coral_build(o.wx, &pts)));
            }
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(s) => {
                    self.st = Some(Box::new(s));
                    self.pending = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(_) => {
                    // build thread died: keep the placeholder, never respawn
                    self.pending = None;
                    self.failed = true;
                }
            }
        }
        if self.st.is_none() {
            // seeding in progress: plain empty-field placeholder
            let cols = coral_colors(&k, o.haze);
            for y in 0..GH {
                let band = f64::min(7.0, m::floor(y as f64 / GH as f64 * 8.0)) as usize;
                for x in 0..GW {
                    cv.rect((x * 2) as f64, (y * 2) as f64, 2, 2, cols[band][0], 1.0);
                }
            }
            return;
        }
        let pu = f.ev_of("pulse").map(|a| a.p);
        let st = self.st.as_mut().unwrap();
        let (dt, wf) = (k.dt, k.wf);
        let tg = gp(o.wx);
        let mr = 1.0 - m::exp(-dt / 20.0);
        st.f += (tg.0 - st.f) * mr;
        st.k += (tg.1 - st.k) * mr;
        let f_eff = st.f
            + pu.map_or(0.0, |p| 0.012 * m::sin(PI * p))
            + if k.storm {
                0.005 * m::sin(k.t * 0.6)
            } else {
                0.0
            };
        let ax = 1.0 + 0.6 * wf;
        let n = clamp(m::round(dt * 240.0), 2.0, 8.0) as usize;
        for _ in 0..n {
            gs_step(&mut st.g, f_eff, st.k, ax);
        }
        st.chk += dt;
        if st.chk > 1.5 {
            st.chk = 0.0;
            let (mut sa, mut cvn) = (0.0f64, 0.0f64);
            for i in (0..GW * GH).step_by(2) {
                sa += st.g.a[i] as f64;
                if st.g.b[i] as f64 > 0.15 {
                    cvn += 1.0;
                }
            }
            let half = (GW * GH / 2) as f64;
            if cvn / half < 0.1 {
                for _ in 0..10 {
                    let x = r_i(f.ev, 2.0, GW as f64 - 3.0);
                    let y = r_i(f.ev, 2.0, GH as f64 - 3.0);
                    gs_seed(&mut st.g, x, y, 2);
                }
            } else if sa / half < 0.12 {
                for v in st.g.a.iter_mut() {
                    *v = f64::min(1.0, *v as f64 + 0.35) as f32;
                }
            }
        }
        let cols = coral_colors(&k, o.haze);
        let bw = 0.34;
        for y in 0..GH {
            let band = f64::min(7.0, m::floor(y as f64 / GH as f64 * 8.0)) as usize;
            for x in 0..GW {
                let bv = clamp(st.g.b[y * GW + x] as f64 / bw, 0.0, 1.0);
                let (px2, py2) = (x * 2, y * 2);
                let zone = in_zone(px2 as i32, py2 as i32);
                let lv = m::round(bv * if zone { 0.3 } else { 1.0 } * 5.0) as usize * 3;
                let mut col = cols[band][lv];
                if zone {
                    col = scl(col, 0.55);
                }
                cv.rect(px2 as f64, py2 as f64, 2, 2, col, 1.0);
            }
        }
        if o.haze > 0.04 {
            let off = (k.dr * 0.2) as i32;
            for y in 0..H as i32 {
                for x in 0..W as i32 {
                    if bayer(x + off, y) < o.haze * 0.3 {
                        cv.px(x as f64, y as f64, hex("#8fa0c0"), 0.3);
                    }
                }
            }
        }
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        if a.id == "bloom" {
            a.x = r_i(ev, 4.0, 58.0);
            a.y = r_i(ev, 10.0, 26.0);
            if let Some(st) = self.st.as_mut() {
                gs_seed(&mut st.g, a.x, a.y, 1);
            }
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, _q: &EvQ, _f: &mut Fx) {
        match a.id {
            "bloom" => {
                if a.tt < 3.0 {
                    let r = 3.0 + a.tt * 2.2;
                    ering(
                        cv,
                        a.x * 2.0 + 1.0,
                        a.y * 2.0 + 1.0,
                        r,
                        r,
                        hex("#fff1dc"),
                        0.55 * (1.0 - a.tt / 3.0),
                    );
                }
            }
            "wipe" => {
                let x = 4.0 + a.p * 120.0;
                if let Some(st) = self.st.as_mut() {
                    let gx = m::round(x / 2.0);
                    for i in -3i32..=3 {
                        let xx = gx + i as f64;
                        if xx < 0.0 || xx >= GW as f64 {
                            continue;
                        }
                        let w = if i.abs() > 2 { 0.4 } else { 1.0 };
                        for y in 0..GH {
                            let j = y * GW + xx as usize;
                            st.g.b[j] = (st.g.b[j] as f64 * (1.0 - w)) as f32;
                            let av = st.g.a[j] as f64;
                            st.g.a[j] = (av + (1.0 - av) * w) as f32;
                        }
                    }
                }
                let rx = m::round(x);
                cv.vl(rx, 0.0, H as i32, hex("#fff1dc"), 0.3);
                cv.vl(rx - 1.0, 0.0, H as i32, hex("#fff1dc"), 0.12);
                cv.vl(rx + 1.0, 0.0, H as i32, hex("#fff1dc"), 0.12);
            }
            _ => {}
        }
    }
}
