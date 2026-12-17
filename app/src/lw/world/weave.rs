//! Truchet Weave (REF L1456-1603) and `EVD.weave`: Truchet tiles, a path graph, three current dots,
//! and events that write world state (`road` reads the graph, `cascade`/`knot` flip tiles).

use super::common::{drop_fall, grain, sky_bands, wk, zone_rect, Drop, Wk};
use super::evfx::{ehalo, ep, in_zone, smooth01};
use super::{Act, EvDef, EvQ, Fx, World, WorldOpts, Wx};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl, Rgb};
use crate::lw::m;
use crate::lw::rng::{r_p, Rand};
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

const ARC: usize = 0;
const DBL: usize = 1;
const DIAG: usize = 2;

fn masks() -> &'static Vec<Vec<u8>> {
    static T: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut out = Vec::new();
        for s in [4usize, 8, 16] {
            for o in 0..2 {
                for sty in [ARC, DBL, DIAG] {
                    out.push(wv_mask(s, o, sty));
                }
            }
        }
        out
    })
}

fn mask(s: i32, o: i32, sty: usize) -> &'static [u8] {
    let si = match s {
        4 => 0,
        8 => 1,
        _ => 2,
    };
    &masks()[(si * 2 + o as usize) * 3 + sty]
}

fn wv_mask(s: usize, o: usize, sty: usize) -> Vec<u8> {
    let mut m_ = vec![0u8; s * s];
    let sf = s as f64;
    let r = sf / 2.0;
    let cs = if o == 0 {
        [[0.0, 0.0], [sf, sf]]
    } else {
        [[sf, 0.0], [0.0, sf]]
    };
    for j in 0..s {
        for i in 0..s {
            let (px_, py_) = (i as f64 + 0.5, j as f64 + 0.5);
            let mut v = 0;
            if sty == DIAG {
                let hit = if o == 0 {
                    f64::abs(px_ - py_) < 0.75
                } else {
                    f64::abs(px_ + py_ - sf) < 0.75
                };
                v = hit as u8;
            } else {
                for c in cs {
                    let d = m::sqrt((px_ - c[0]) * (px_ - c[0]) + (py_ - c[1]) * (py_ - c[1]));
                    if sty == DBL && s >= 8 {
                        if f64::abs(d - (r - 0.9)) < 0.6 || f64::abs(d - (r + 0.9)) < 0.6 {
                            v = 1;
                        }
                    } else if f64::abs(d - r) < if s >= 8 { 0.62 } else { 0.7 } {
                        v = 1;
                    }
                }
            }
            m_[j * s + i] = v;
        }
    }
    m_
}

fn style_of(wx: Wx) -> usize {
    match wx {
        Wx::Cloudy => DBL,
        Wx::Rain => DIAG,
        _ => ARC,
    }
}

struct Tile {
    x: i32,
    y: i32,
    s: i32,
    o: i32,
    fl: i32,
    hl: bool,
    z: bool,
    e: Vec<usize>,
}

struct Edge {
    a: (i32, i32),
    b: (i32, i32),
    pts: Vec<[f64; 2]>,
    len: f64,
    t: usize,
    v: bool,
}

struct Dot {
    e: usize,
    d: f64,
    u: f64,
}

#[derive(Default)]
struct St {
    tiles: Vec<Tile>,
    edges: Vec<Edge>,
    nodes: HashMap<(i32, i32), Vec<usize>>,
    loops: Vec<u8>,
    dots: Vec<Dot>,
    wx: Option<Wx>,
    sty: usize,
    fsty: usize,
    fa: f64,
    dirty: bool,
    gen: u32,
    pp: Vec<Drop>,
}

fn wv_layout(wx: Wx, x0: i32, x1: i32, ev: &mut dyn Rand) -> Vec<Tile> {
    let mut tiles = Vec::new();
    fn add(tiles: &mut Vec<Tile>, ev: &mut dyn Rand, x: i32, y: i32, s: i32) {
        let o = if ev.u() < 0.5 { 0 } else { 1 };
        tiles.push(Tile {
            x,
            y,
            s,
            o,
            fl: 0,
            hl: false,
            z: false,
            e: Vec::new(),
        });
    }
    let mut y = 0;
    while y < H as i32 {
        let mut x = x0;
        while x < x1 {
            if wx == Wx::Storm {
                let r = ev.u();
                if r < 0.25 {
                    add(&mut tiles, ev, x, y, 16);
                } else if r < 0.7 {
                    for j in 0..2 {
                        for i in 0..2 {
                            if ev.u() < 0.3 {
                                for a in 0..2 {
                                    for b in 0..2 {
                                        add(
                                            &mut tiles,
                                            ev,
                                            x + i * 8 + b * 4,
                                            y + j * 8 + a * 4,
                                            4,
                                        );
                                    }
                                }
                            } else {
                                add(&mut tiles, ev, x + i * 8, y + j * 8, 8);
                            }
                        }
                    }
                } else {
                    for j in 0..4 {
                        for i in 0..4 {
                            add(&mut tiles, ev, x + i * 4, y + j * 4, 4);
                        }
                    }
                }
            } else if wx == Wx::Snow {
                for j in 0..2 {
                    for i in 0..2 {
                        if ev.u() < 0.5 {
                            for a in 0..2 {
                                for b in 0..2 {
                                    add(&mut tiles, ev, x + i * 8 + b * 4, y + j * 8 + a * 4, 4);
                                }
                            }
                        } else {
                            add(&mut tiles, ev, x + i * 8, y + j * 8, 8);
                        }
                    }
                }
            } else {
                for j in 0..2 {
                    for i in 0..2 {
                        add(&mut tiles, ev, x + i * 8, y + j * 8, 8);
                    }
                }
            }
            x += 16;
        }
        y += 16;
    }
    tiles
}

fn arc_e(t: usize, h: f64, c: [f64; 2], p_: [f64; 2], q: [f64; 2]) -> Edge {
    let a0 = m::atan2(p_[1] - c[1], p_[0] - c[0]);
    let a1 = m::atan2(q[1] - c[1], q[0] - c[0]);
    let mut da = a1 - a0;
    while da > PI {
        da -= TAU;
    }
    while da < -PI {
        da += TAU;
    }
    let n = f64::max(3.0, m::ceil(f64::abs(da) * h)) as usize;
    let mut pts = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let an = a0 + da * i as f64 / n as f64;
        pts.push([c[0] + m::cos(an) * h, c[1] + m::sin(an) * h]);
    }
    Edge {
        a: ((p_[0] * 2.0) as i32, (p_[1] * 2.0) as i32),
        b: ((q[0] * 2.0) as i32, (q[1] * 2.0) as i32),
        pts,
        len: f64::abs(da) * h,
        t,
        v: false,
    }
}

fn wv_edges(ti: usize, t: &Tile, sty: usize) -> Vec<Edge> {
    let s = t.s as f64;
    let h = s / 2.0;
    let (x, y) = (t.x as f64, t.y as f64);
    let tt = [x + h, y];
    let b = [x + h, y + s];
    let l = [x, y + h];
    let r = [x + s, y + h];
    if sty == DIAG {
        let (p0, q0) = if t.o == 0 {
            ([x, y], [x + s, y + s])
        } else {
            ([x + s, y], [x, y + s])
        };
        let n = t.s;
        let pts = (0..=n)
            .map(|i| {
                [
                    p0[0] + (q0[0] - p0[0]) * i as f64 / n as f64,
                    p0[1] + (q0[1] - p0[1]) * i as f64 / n as f64,
                ]
            })
            .collect();
        return vec![Edge {
            a: ((p0[0] * 2.0) as i32, (p0[1] * 2.0) as i32),
            b: ((q0[0] * 2.0) as i32, (q0[1] * 2.0) as i32),
            pts,
            len: s * 1.41,
            t: ti,
            v: false,
        }];
    }
    if t.o == 0 {
        vec![
            arc_e(ti, h, [x, y], tt, l),
            arc_e(ti, h, [x + s, y + s], b, r),
        ]
    } else {
        vec![
            arc_e(ti, h, [x + s, y], tt, r),
            arc_e(ti, h, [x, y + s], l, b),
        ]
    }
}

fn wv_graph(st: &mut St) {
    st.edges.clear();
    st.nodes.clear();
    for ti in 0..st.tiles.len() {
        let sty = if st.tiles[ti].x >= 96 {
            st.fsty
        } else {
            st.sty
        };
        let es = wv_edges(ti, &st.tiles[ti], sty);
        let mut idx = Vec::with_capacity(es.len());
        for e in es {
            let ei = st.edges.len();
            st.nodes.entry(e.a).or_default().push(ei);
            st.nodes.entry(e.b).or_default().push(ei);
            idx.push(ei);
            st.edges.push(e);
        }
        st.tiles[ti].e = idx;
    }
    let mut loops: Vec<Vec<usize>> = Vec::new();
    for e0 in 0..st.edges.len() {
        if st.edges[e0].v {
            continue;
        }
        let mut path = vec![e0];
        let mut cur = e0;
        let mut node = st.edges[e0].b;
        let mut ok = true;
        st.edges[e0].v = true;
        for _ in 0..400 {
            let ls = match st.nodes.get(&node) {
                Some(l) if l.len() == 2 => l,
                _ => {
                    ok = false;
                    break;
                }
            };
            let nx = if ls[0] == cur { ls[1] } else { ls[0] };
            if nx == e0 {
                break;
            }
            if st.edges[nx].v {
                ok = false;
                break;
            }
            st.edges[nx].v = true;
            path.push(nx);
            node = if st.edges[nx].a == node {
                st.edges[nx].b
            } else {
                st.edges[nx].a
            };
            cur = nx;
        }
        if ok && path.len() >= 3 {
            loops.push(path);
        }
    }
    for e in st.edges.iter_mut() {
        e.v = false;
    }
    let mut mk = vec![0u8; W * H];
    for path in &loops {
        let mut pts: Vec<[f64; 2]> = Vec::new();
        for &e in path {
            pts.extend_from_slice(&st.edges[e].pts);
        }
        let (mut min_y, mut max_y) = (99.0f64, -1.0f64);
        for pp in &pts {
            min_y = f64::min(min_y, pp[1]);
            max_y = f64::max(max_y, pp[1]);
        }
        let y0 = f64::max(0.0, m::floor(min_y)) as i32;
        let y1 = f64::min((H - 1) as f64, m::ceil(max_y)) as i32;
        for y in y0..=y1 {
            let yf = y as f64 + 0.5;
            let mut xs: Vec<f64> = Vec::new();
            for a in 0..pts.len() {
                let (p_, q) = (pts[a], pts[(a + 1) % pts.len()]);
                if (p_[1] <= yf && q[1] > yf) || (q[1] <= yf && p_[1] > yf) {
                    xs.push(p_[0] + (yf - p_[1]) / (q[1] - p_[1]) * (q[0] - p_[0]));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut a = 0;
            while a + 1 < xs.len() {
                let mut b = m::round(xs[a]);
                while b < m::round(xs[a + 1]) {
                    if b >= 0.0 && b < W as f64 {
                        mk[y as usize * W + b as usize] = 1;
                    }
                    b += 1.0;
                }
                a += 2;
            }
        }
    }
    st.loops = mk;
}

fn wv_build(st: &mut St, wx: Wx, ev: &mut dyn Rand) {
    st.sty = style_of(wx);
    st.fsty = style_of(wx);
    st.wx = Some(wx);
    let mut tiles = wv_layout(wx, 0, 96, ev);
    tiles.extend(wv_layout(wx, 96, 128, ev));
    for t in tiles.iter_mut() {
        t.z = zone_rect(t.x as f64, t.y as f64, t.s as f64, t.s as f64);
    }
    st.tiles = tiles;
    st.dots.clear();
    st.gen += 1;
    wv_graph(st);
}

fn wv_flip(st: &mut St, ti: usize) {
    let t = &mut st.tiles[ti];
    t.o = 1 - t.o;
    t.fl = 2;
    st.dirty = true;
}

fn wv_dot(st: &St, ev: &mut dyn Rand) -> Dot {
    let e = r_p(ev, st.edges.len());
    let d = if ev.u() < 0.5 { 1.0 } else { -1.0 };
    Dot { e, d, u: 0.0 }
}

/// REF `wvLongest`: the points of the longest path found by walking from every edge.
fn wv_longest(st: &St) -> Option<Vec<[f64; 2]>> {
    let mut best: Option<Vec<(usize, f64)>> = None;
    let mut bl = 0.0;
    let mut used = vec![false; st.edges.len()];
    for start in 0..st.edges.len() {
        used.iter_mut().for_each(|u| *u = false);
        let (mut e, mut d, mut len) = (start, 1.0, 0.0);
        let mut seq = Vec::new();
        for _ in 0..600 {
            if used[e] {
                break;
            }
            used[e] = true;
            seq.push((e, d));
            len += st.edges[e].len;
            let node = if d > 0.0 {
                st.edges[e].b
            } else {
                st.edges[e].a
            };
            let nx = st
                .nodes
                .get(&node)
                .and_then(|ls| ls.iter().copied().find(|&l| l != e && !used[l]));
            match nx {
                None => break,
                Some(nx) => {
                    d = if st.edges[nx].a == node { 1.0 } else { -1.0 };
                    e = nx;
                }
            }
        }
        if len > bl {
            bl = len;
            best = Some(seq);
        }
    }
    best.map(|seq| {
        let mut pts = Vec::new();
        for (e, d) in seq {
            if d > 0.0 {
                pts.extend_from_slice(&st.edges[e].pts);
            } else {
                pts.extend(st.edges[e].pts.iter().rev().copied());
            }
        }
        pts
    })
}

#[derive(Default)]
pub struct Weave {
    wk: Wk,
    st: St,
}

impl Weave {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 3] = [
    EvDef::new("road", 480.0, 15.0),
    EvDef::new("cascade", 720.0, 4.0).ok(|q| q.wind > 10.0),
    EvDef::new("knot", 1200.0, 30.0).night(),
];

struct Knot {
    tl: Vec<usize>,
    tg: [i32; 8],
    done: [bool; 8],
    gen: u32,
}

impl World for Weave {
    fn id(&self) -> &'static str {
        "weave"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let st = &mut self.st;
        let dt = k.dt;
        if st.wx != Some(o.wx) {
            wv_build(st, o.wx, f.ev);
        }
        let rate = 0.25 + 2.75 * k.wf;
        st.fa += rate * dt;
        let mut tries = 0;
        while st.fa >= 1.0 && {
            tries += 1;
            tries - 1 < 40
        } {
            let tt = r_p(f.ev, st.tiles.len());
            if st.tiles[tt].z {
                continue;
            }
            wv_flip(st, tt);
            st.fa -= 1.0;
        }
        if st.fa > 3.0 {
            st.fa = 0.0;
        }
        if st.dirty {
            for t in st.tiles.iter_mut() {
                t.e.clear();
            }
            wv_graph(st);
            st.dirty = false;
            st.dots.clear();
        }
        let b8 = sky_bands(&k, 8, o.haze);
        let (top, bot, night) = (b8[0], b8[7], k.night_f);
        let arc_c = mix(
            mix(top, hex("#c8d4ff"), 0.4 + 0.3 * night),
            hex("#ffffff"),
            0.08,
        );
        let bg_c = scl(bot, 0.5);
        let acc_c = if night > 0.4 {
            hex("#f0ead0")
        } else {
            hex("#ffd23f")
        };
        let hz = o.haze;
        let lw = 1.0 - hz * 0.4;
        let arc_arr = scl(mix(arc_c, bg_c, 1.0 - lw), 1.0);
        let bg_a = bg_c;
        for tile in st.tiles.iter_mut() {
            let s = tile.s;
            let sty = if tile.x >= 96 { st.fsty } else { st.sty };
            let cc = if tile.hl { acc_c } else { arc_arr };
            let kz = if tile.z { 0.3 } else { 1.0 };
            let mut fg_c: Rgb = [0; 3];
            for (i, v) in fg_c.iter_mut().enumerate() {
                *v = m::round(bg_a[i] as f64 + (cc[i] as f64 - bg_a[i] as f64) * kz) as u8;
            }
            let bgd = if ((tile.x + tile.y) >> 3) & 1 != 0 {
                bg_a
            } else {
                scl(bg_a, 1.12)
            };
            let su = s as usize;
            if tile.fl > 0 {
                tile.fl -= 1;
                let (ma, mb) = (mask(s, 0, sty), mask(s, 1, sty));
                for j in 0..su {
                    for x in 0..su {
                        let on = ma[j * su + x] | mb[j * su + x];
                        cv.px(
                            (tile.x + x as i32) as f64,
                            (tile.y + j as i32) as f64,
                            if on != 0 { mix(bgd, fg_c, 0.45) } else { bgd },
                            1.0,
                        );
                    }
                }
                continue;
            }
            let mm = mask(s, tile.o, sty);
            for j in 0..su {
                for x in 0..su {
                    cv.px(
                        (tile.x + x as i32) as f64,
                        (tile.y + j as i32) as f64,
                        if mm[j * su + x] != 0 { fg_c } else { bgd },
                        1.0,
                    );
                }
            }
        }
        if k.lights {
            for y in 0..H {
                for x in 0..W {
                    if st.loops[y * W + x] != 0 && !in_zone(x as i32, y as i32) {
                        let q = (y * W + x) * 3;
                        if (cv.fb[q] as i32 + cv.fb[q + 1] as i32 + cv.fb[q + 2] as i32) < 440 {
                            cv.px(x as f64, y as f64, p::GLOW, 0.25);
                        }
                    }
                }
            }
        }
        // three current dots
        while st.dots.len() < 3 {
            let d = wv_dot(st, f.ev);
            st.dots.push(d);
        }
        for i in 0..3 {
            st.dots[i].u += 6.0 * dt;
            if st.dots[i].u >= st.edges[st.dots[i].e].len {
                let dd = &st.dots[i];
                let node = if dd.d > 0.0 {
                    st.edges[dd.e].b
                } else {
                    st.edges[dd.e].a
                };
                let cand: Vec<usize> = st
                    .nodes
                    .get(&node)
                    .map(|l| l.iter().copied().filter(|&e| e != dd.e).collect())
                    .unwrap_or_default();
                if !cand.is_empty() {
                    let ne = cand[r_p(f.ev, cand.len())];
                    let nd = if st.edges[ne].a == node { 1.0 } else { -1.0 };
                    st.dots[i] = Dot {
                        e: ne,
                        d: nd,
                        u: 0.0,
                    };
                } else {
                    st.dots[i].d = -st.dots[i].d;
                    st.dots[i].u = 0.0;
                }
            }
            let dd = &st.dots[i];
            let e = &st.edges[dd.e];
            let fr = clamp(dd.u / e.len, 0.0, 1.0);
            let n1 = (e.pts.len() - 1) as f64;
            let pi = m::round((if dd.d > 0.0 { fr } else { 1.0 - fr }) * n1);
            let pp = e.pts[pi as usize];
            let zz = if st.tiles[e.t].z { 0.3 } else { 1.0 };
            let tp = e.pts[clamp(pi - dd.d * 2.0, 0.0, n1) as usize];
            cv.px(tp[0], tp[1], acc_c, 0.4 * zz);
            cv.px(pp[0], pp[1], acc_c, zz);
        }
        if k.rain {
            drop_fall(cv, &mut st.pp, &k, f.ev, false, 60, H as f64, k.wf * 0.4);
        } else if k.snow {
            drop_fall(cv, &mut st.pp, &k, f.ev, true, 40, H as f64, 0.0);
        } else {
            st.pp.clear();
        }
        grain(cv, &k, 0, H as i32, hz, Some(0), Some(W as i32));
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        let st = &mut self.st;
        match a.id {
            "road" => {
                let path = if st.tiles.is_empty() {
                    None
                } else {
                    wv_longest(st)
                };
                match path {
                    Some(p) if p.len() >= 6 => a.set_ext(p),
                    _ => a.skip = true,
                }
            }
            "cascade" => a.set_ext(Vec::<bool>::new()),
            "knot" => {
                if st.tiles.is_empty() {
                    a.skip = true;
                    return;
                }
                let map: HashMap<(i32, i32), usize> = st
                    .tiles
                    .iter()
                    .enumerate()
                    .map(|(i, t)| ((t.x, t.y), i))
                    .collect();
                let mut tl: Vec<usize> = Vec::new();
                let mut tries = 0;
                while {
                    tries += 1;
                    tries - 1 < 60
                } && tl.is_empty()
                {
                    let t0 = r_p(ev, st.tiles.len());
                    let (x0, y0, s) = (st.tiles[t0].x, st.tiles[t0].y, st.tiles[t0].s);
                    if x0 + s * 4 > 96 {
                        continue;
                    }
                    let mut row = Vec::new();
                    let mut ok = true;
                    'o: for jj in 0..2 {
                        for ii in 0..4 {
                            match map.get(&(x0 + ii * s, y0 + jj * s)) {
                                Some(&ti) if st.tiles[ti].s == s && !st.tiles[ti].z => row.push(ti),
                                _ => {
                                    ok = false;
                                    break 'o;
                                }
                            }
                        }
                    }
                    if ok {
                        tl = row;
                    }
                }
                if tl.is_empty() {
                    a.skip = true;
                    return;
                }
                let sty = if st.tiles[tl[0]].x >= 96 {
                    st.fsty
                } else {
                    st.sty
                };
                let tg = if sty == DIAG {
                    [1, 0, 1, 0, 0, 1, 0, 1]
                } else {
                    [0, 1, 0, 1, 1, 0, 1, 0]
                };
                a.set_ext(Knot {
                    tl,
                    tg,
                    done: [false; 8],
                    gen: st.gen,
                });
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let st = &mut self.st;
        match a.id {
            "road" => {
                let pts = a.ext::<Vec<[f64; 2]>>();
                let n = m::floor(a.p * f64::min(pts.len() as f64 - 1.0, 12.0 * a.dur)) as i64;
                let al = 1.0 - smooth01(a.p, 0.88, 1.0);
                let col = if q.night {
                    hex("#f0ead0")
                } else {
                    hex("#ffd23f")
                };
                for i in 0..=n {
                    ep(
                        cv,
                        pts[i as usize][0],
                        pts[i as usize][1],
                        col,
                        al * if i > n - 4 { 1.0 } else { 0.85 },
                    );
                }
                ehalo(
                    cv,
                    pts[n as usize][0],
                    pts[n as usize][1],
                    2.0,
                    col,
                    0.6 * al,
                );
            }
            "cascade" => {
                let n = m::floor(a.tt / 0.12);
                let set = a.ext_mut::<Vec<bool>>();
                for i in 0..st.tiles.len() {
                    let t = &st.tiles[i];
                    if t.z || t.x >= 96 || set.get(i).copied().unwrap_or(false) {
                        continue;
                    }
                    if ((t.x + t.y) >> 3) as f64 <= n {
                        if set.len() <= i {
                            set.resize(i + 1, false);
                        }
                        set[i] = true;
                        wv_flip(st, i);
                    }
                }
            }
            "knot" => {
                let p_ = a.p;
                let kn = a.ext_mut::<Knot>();
                let live = kn.gen == st.gen;
                for i in 0..8 {
                    let ti = kn.tl[i];
                    let fi = i as f64 / 8.0 * 0.25;
                    // a stale tile (world rebuilt mid-event) only marks the graph dirty
                    let cur_o = if live { st.tiles[ti].o } else { -1 };
                    if p_ < 0.25 {
                        if p_ > fi && cur_o != kn.tg[i] {
                            flip_k(st, live, ti);
                        }
                    } else if p_ < 0.7 {
                        if live {
                            st.tiles[ti].hl = true;
                        }
                    } else {
                        if live {
                            st.tiles[ti].hl = false;
                        }
                        if !kn.done[i] && p_ > 0.7 + fi {
                            kn.done[i] = true;
                            if cur_o == kn.tg[i] {
                                flip_k(st, live, ti);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn ev_end(&mut self, a: &Act) {
        if a.id == "knot" {
            if let Some(kn) = a.ext.downcast_ref::<Knot>() {
                if kn.gen == self.st.gen {
                    for &ti in &kn.tl {
                        self.st.tiles[ti].hl = false;
                    }
                }
            }
        }
    }
}

fn flip_k(st: &mut St, live: bool, ti: usize) {
    if live {
        wv_flip(st, ti);
    } else {
        st.dirty = true;
    }
}
