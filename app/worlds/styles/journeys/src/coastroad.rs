// Converted from the JS world "coastroad" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("coastroad.bin");
static BLOBS: [&[u8]; 12] = [include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("dolphins", 700.0, 9.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
    EvDef::new("meteor", 900.0, 4.0).night().ok(|q| (q.night && q.clear)),
];
pub struct S0 {
    tod_: Cell<Sym>,
    wx_: Cell<Sym>,
    wind_: Cell<f64>,
    haze_: Cell<f64>,
    lights_: Cell<bool>,
    future_: Cell<Sym>,
    fx_: Cell<f64>,
    fwind_: Cell<f64>,
    page_: Cell<Sym>,
}
impl Ld for S0 { fn ld(r: &mut Rd) -> Self { let _ = &r; S0 { tod_: Ld::ld(r), wx_: Ld::ld(r), wind_: Ld::ld(r), haze_: Ld::ld(r), lights_: Ld::ld(r), future_: Ld::ld(r), fx_: Ld::ld(r), fwind_: Ld::ld(r), page_: Ld::ld(r) } } }
pub struct S1 {
    d_: JC<R<S9>>,
    t0_: Cell<f64>,
    tt_: Cell<f64>,
    p_: Cell<f64>,
    dur_: Cell<f64>,
    skip_: Cell<bool>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r) } } }
pub struct S2 {
    o_: JC<R<S0>>,
    tod_: Cell<Sym>,
    day_: Cell<bool>,
    dusk_: Cell<bool>,
    night_: Cell<bool>,
    wx_: Cell<Sym>,
    wind_: Cell<f64>,
    haze_: Cell<f64>,
    lights_: Cell<bool>,
    rain_: Cell<bool>,
    snow_: Cell<bool>,
    storm_: Cell<bool>,
    clear_: Cell<bool>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    wf_: Cell<f64>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { o_: Ld::ld(r), tod_: Ld::ld(r), day_: Ld::ld(r), dusk_: Ld::ld(r), night_: Ld::ld(r), wx_: Ld::ld(r), wind_: Ld::ld(r), haze_: Ld::ld(r), lights_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), clear_: Ld::ld(r), t_: Ld::ld(r), dt_: Ld::ld(r), wf_: Ld::ld(r) } } }
pub struct S3 {
    A_: JC<Ta<u8>>,
    H_: JC<Ta<u8>>,
    U_: JC<Ta<u8>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r) } } }
pub struct S4 {
    n_: Cell<Sym>,
    f_: Cell<f64>,
    c_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
    b_: Cell<Sym>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { n_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r), r_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S5 {
    ev_: JC<R<S6>>,
    jcr3_: JC<R<S7>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), jcr3_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    /// tw V T v left stop hk tx hl br cl rb sh rw rt fq fa fn cs gh bt bk cv slu fld wet ha td fa2 tp fp st hg fg wp
    d: [Cell<f64>; 35],
    x: Extra<f64>,
    w_: JC<R<S15>>,
    pr_: JC<R<S16>>,
    h_: JC<Arr<f64>>,
    pg_: Cell<Sym>,
    m_: JC<NMap<f64>>,
    bo_: JC<Arr<f64>>,
    gu_: JC<Arr<f64>>,
    sl_: JC<Arr<f64>>,
    bu_: JC<Arr<R<S19>>>,
    sfr_: JC<R<S20>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), pr_: Ld::ld(r), h_: Ld::ld(r), pg_: Ld::ld(r), m_: Ld::ld(r), bo_: Ld::ld(r), gu_: Ld::ld(r), sl_: Ld::ld(r), bu_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S7: [Sym; 35] = [Sym(205), Sym(88), Sym(86), Sym(120), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(145), Sym(146), Sym(148), Sym(149), Sym(150), Sym(151), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(224)];
#[inline] fn K_S7_(k: Sym) -> Option<usize> { match k.0 { 205 => Some(0), 88 => Some(1), 86 => Some(2), 120 => Some(3), 206 => Some(4), 207 => Some(5), 208 => Some(6), 209 => Some(7), 210 => Some(8), 211 => Some(9), 212 => Some(10), 213 => Some(11), 214 => Some(12), 215 => Some(13), 216 => Some(14), 217 => Some(15), 218 => Some(16), 219 => Some(17), 220 => Some(18), 221 => Some(19), 222 => Some(20), 223 => Some(21), 145 => Some(22), 146 => Some(23), 148 => Some(24), 149 => Some(25), 150 => Some(26), 151 => Some(27), 153 => Some(28), 154 => Some(29), 155 => Some(30), 156 => Some(31), 157 => Some(32), 158 => Some(33), 224 => Some(34), _ => None } }
impl S7 {
    fn dg(&self, k: Sym) -> f64 { match K_S7_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S7_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S8 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S31>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S9 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S10 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S11 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 12] = [Sym(136), Sym(139), Sym(137), Sym(152), Sym(143), Sym(133), Sym(144), Sym(142), Sym(147), Sym(135), Sym(138), Sym(134)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 139 => Some(1), 137 => Some(2), 152 => Some(3), 143 => Some(4), 133 => Some(5), 144 => Some(6), 142 => Some(7), 147 => Some(8), 135 => Some(9), 138 => Some(10), 134 => Some(11), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> f64 { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    w_: Cell<f64>,
    y0_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { w_: Ld::ld(r), y0_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S14 {
    o_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { o_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S15 {
    /// storm rain downpour fog sleet lightning windy clear partly hail cloudy snow
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 12] = [Sym(134), Sym(133), Sym(144), Sym(143), Sym(147), Sym(138), Sym(137), Sym(136), Sym(139), Sym(142), Sym(152), Sym(135)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 134 => Some(0), 133 => Some(1), 144 => Some(2), 143 => Some(3), 147 => Some(4), 138 => Some(5), 137 => Some(6), 136 => Some(7), 139 => Some(8), 142 => Some(9), 152 => Some(10), 135 => Some(11), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// rain downpour storm sleet snow hail
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 6] = [Sym(133), Sym(144), Sym(134), Sym(147), Sym(135), Sym(142)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 144 => Some(1), 134 => Some(2), 147 => Some(3), 135 => Some(4), 142 => Some(5), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(139), Sym(137), Sym(152), Sym(143), Sym(133), Sym(144), Sym(142), Sym(147), Sym(135), Sym(138), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 139 => Some(1), 137 => Some(2), 152 => Some(3), 143 => Some(4), 133 => Some(5), 144 => Some(6), 142 => Some(7), 147 => Some(8), 135 => Some(9), 138 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    s_: JC<Arr<Arr<Arr<f64>>>>,
    q_: JC<Arr<Arr<f64>>>,
    a_: JC<Arr<Arr<f64>>>,
    r_: JC<Arr<Arr<f64>>>,
    l_: Cell<[f64; 3]>,
    v_: Cell<f64>,
    z_: Cell<f64>,
    u_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { s_: Ld::ld(r), q_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S19 {
    a_: Cell<f64>,
    x_: Cell<f64>,
    h_: Cell<f64>,
    n_: Cell<f64>,
    far_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { a_: Ld::ld(r), x_: Ld::ld(r), h_: Ld::ld(r), n_: Ld::ld(r), far_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<R<S25>>,
    c_: JC<Ta<f64>>,
    sl_: Cell<f64>,
    levels_: Cell<f64>,
    on_: Cell<f64>,
    X_: Cell<f64>,
    q_: JC<Arr<f64>>,
    tint_: Cell<f64>,
    row_: Cell<f64>,
    t_: Cell<f64>,
    id_: Cell<f64>,
    fresh_: Cell<f64>,
    rain_: Cell<f64>,
    ground_: Cell<f64>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    flash_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    haze_: Cell<f64>,
    bs_: Cell<f64>,
    ub_: Cell<f64>,
    bid_: Cell<f64>,
    nb_: Cell<f64>,
    storm_: Cell<f64>,
    pn_: Cell<f64>,
    free_: Cell<[f64; 2]>,
    px_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    pp_: JC<Ta<i16>>,
    pa_: JC<Ta<f32>>,
    bolt_: Cell<f64>,
    w_: Cell<f64>,
    born_: Cell<f64>,
    kind_: Cell<f64>,
    only_: Cell<Sym>,
    side_: Cell<f64>,
    clk_: Cell<f64>,
    tb_: Cell<f64>,
    u_: Cell<f64>,
    sx_: Cell<f64>,
    sa_: Cell<f64>,
    sy_: Cell<f64>,
    light_: Cell<f64>,
    rest_: Cell<f64>,
    base_: Cell<f64>,
    from_: Cell<f64>,
    last_: Cell<f64>,
    py_: Cell<f64>,
    gain_: Cell<f64>,
    top_: Cell<f64>,
    pt_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S21 {
    ord: Ord_,
    /// partly partly2 windy windy2
    d: [JC<R<S22>>; 4],
    x: Extra<R<S22>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 4] = [Sym(139), Sym(140), Sym(137), Sym(141)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 139 => Some(0), 140 => Some(1), 137 => Some(2), 141 => Some(3), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> R<S22> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S22>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S22 {
    x_: Cell<f64>,
    t_: JC<Arr<[f64; 2]>>,
    b_: JC<Arr<[f64; 2]>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), t_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S23 {
    /// rain downpour storm sleet hail
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 5] = [Sym(133), Sym(144), Sym(134), Sym(147), Sym(142)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 144 => Some(1), 134 => Some(2), 147 => Some(3), 142 => Some(4), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    id_: Cell<Sym>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    top_: Cell<f64>,
    base_: Cell<f64>,
    ground_: Cell<f64>,
    light_: Cell<f64>,
    from_: Cell<f64>,
    levels_: Cell<f64>,
    haze_: Cell<f64>,
    tint_: Cell<f64>,
    designs_: Cell<Sym>,
    free_: Cell<[f64; 2]>,
    rain_: Cell<f64>,
    flash_: Cell<f64>,
    storm_: Cell<f64>,
    size_: Cell<Sym>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S25 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    sx_: Cell<f64>,
    sy_: Cell<f64>,
    A_: JC<Ta<f32>>,
    H_: JC<Ta<f32>>,
    U_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    t_: JC<Ta<f32>>,
    by_: JC<Ta<i16>>,
    ty_: JC<Ta<i16>>,
    gx_: JC<Ta<f32>>,
    gy_: JC<Ta<f32>>,
    rn_: JC<Arr<[f64; 4]>>,
    fl_: Cell<bool>,
    L_: JC<Arr<f64>>,
    en_: JC<Arr<R<S26>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    /// cloudy rain downpour hail sleet snow storm
    d: [JC<Arr<[f64; 2]>>; 7],
    x: Extra<Arr<[f64; 2]>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 7] = [Sym(152), Sym(133), Sym(144), Sym(142), Sym(147), Sym(135), Sym(134)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 152 => Some(0), 133 => Some(1), 144 => Some(2), 142 => Some(3), 147 => Some(4), 135 => Some(5), 134 => Some(6), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<[f64; 2]> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 2]>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    _0_: JC<Arr<f64>>,
    _1_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S29 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S30 {
    /// C c P R r H h K
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 8] = [Sym(69), Sym(101), Sym(82), Sym(84), Sym(116), Sym(74), Sym(106), Sym(77)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 101 => Some(1), 82 => Some(2), 84 => Some(3), 116 => Some(4), 74 => Some(5), 106 => Some(6), 77 => Some(7), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S10>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S8>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S9>>,
    g_DATA_3697: Arr<R<S4>>,
    g_MAPS_3702: Arr<R<S3>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_HOUR_6379: R<S12>,
    g_SC_6380: R<S11>,
    g_PN_6381: Arr<Sym>,
    g_OPEN_6382: R<S17>,
    g_D_6383: Cell<f64>,
    g_U_6384: Cell<f64>,
    g_N_6385: Cell<f64>,
    g_S_6386: JC<R<S7>>,
    g_t_6387: Cell<f64>,
    g_dt_6388: Cell<f64>,
    g_w1_6389: JC<R<S15>>,
    g_pr_6390: JC<R<S16>>,
    g_SK_6391: JC<Arr<Arr<f64>>>,
    g_AMB_6392: JC<Arr<f64>>,
    g_DAMB_6393: JC<Arr<f64>>,
    g_WQ_6394: JC<Arr<f64>>,
    g_LMP_6395: Cell<f64>,
    g_HZ_6396: Cell<f64>,
    g_HZC_6397: JC<Arr<f64>>,
    g_SUN_6398: Cell<f64>,
    g_MOON_6399: Cell<f64>,
    g_WD_6400: Cell<f64>,
    g_LC_6401: JC<NMap<NMap<Arr<f64>>>>,
    g_RC_6402: JC<NMap<NMap<Arr<f64>>>>,
    g_RIM_6403: JC<Arr<f64>>,
    g_RIA_6404: Cell<f64>,
    g_NLIT_6405: Cell<f64>,
    g_BY_6406: Cell<f64>,
    g_cv_6407: Cell<f64>,
    g_slu_6408: Cell<f64>,
    g_fld_6409: Cell<f64>,
    g_wet_6410: Cell<f64>,
    g_chop_6411: Cell<f64>,
    g_fl_6412: Cell<f64>,
    g_V_6413: Cell<f64>,
    g_VS_6414: Cell<f64>,
    g_BEAM_6415: Cell<f64>,
    g_LN_6417: Cell<i64>,
    g_CLOUD_6426: R<S21>,
    g_EDGEP_6427: R<S27>,
    g_GUL_6436: Arr<[f64; 4]>,
    g_L0_6452: JC<R<S13>>,
    g_L1_6453: JC<R<S13>>,
    g_L2_6454: JC<R<S13>>,
    g_L3_6455: JC<R<S13>>,
    g_L4_6456: JC<R<S13>>,
    g_L5_6457: JC<R<S13>>,
    g_L6_6458: JC<R<S13>>,
    g_TUN_6459: JC<R<S14>>,
    g_FEET_6460: JC<Arr<[f64; 4]>>,
    g_FALL_6461: JC<Arr<[f64; 4]>>,
    g_BASE_6463: Arr<Arr<f64>>,
    g_SNOWY_6464: Arr<f64>,
    g_PB_6465: Arr<Ta<f64>>,
    g_SAIL_6477: Arr<R<S28>>,
    g_TREES_6480: Arr<R<S29>>,
    g_CAR_6491: Arr<Sym>,
    g_TOP_6493: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "coastroad";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_HOUR_6379: Ld::ld(r), g_SC_6380: Ld::ld(r), g_PN_6381: Ld::ld(r), g_OPEN_6382: Ld::ld(r), g_D_6383: Ld::ld(r), g_U_6384: Ld::ld(r), g_N_6385: Ld::ld(r), g_S_6386: Ld::ld(r), g_t_6387: Ld::ld(r), g_dt_6388: Ld::ld(r), g_w1_6389: Ld::ld(r), g_pr_6390: Ld::ld(r), g_SK_6391: Ld::ld(r), g_AMB_6392: Ld::ld(r), g_DAMB_6393: Ld::ld(r), g_WQ_6394: Ld::ld(r), g_LMP_6395: Ld::ld(r), g_HZ_6396: Ld::ld(r), g_HZC_6397: Ld::ld(r), g_SUN_6398: Ld::ld(r), g_MOON_6399: Ld::ld(r), g_WD_6400: Ld::ld(r), g_LC_6401: Ld::ld(r), g_RC_6402: Ld::ld(r), g_RIM_6403: Ld::ld(r), g_RIA_6404: Ld::ld(r), g_NLIT_6405: Ld::ld(r), g_BY_6406: Ld::ld(r), g_cv_6407: Ld::ld(r), g_slu_6408: Ld::ld(r), g_fld_6409: Ld::ld(r), g_wet_6410: Ld::ld(r), g_chop_6411: Ld::ld(r), g_fl_6412: Ld::ld(r), g_V_6413: Ld::ld(r), g_VS_6414: Ld::ld(r), g_BEAM_6415: Ld::ld(r), g_LN_6417: Ld::ld(r), g_CLOUD_6426: Ld::ld(r), g_EDGEP_6427: Ld::ld(r), g_GUL_6436: Ld::ld(r), g_L0_6452: Ld::ld(r), g_L1_6453: Ld::ld(r), g_L2_6454: Ld::ld(r), g_L3_6455: Ld::ld(r), g_L4_6456: Ld::ld(r), g_L5_6457: Ld::ld(r), g_L6_6458: Ld::ld(r), g_TUN_6459: Ld::ld(r), g_FEET_6460: Ld::ld(r), g_FALL_6461: Ld::ld(r), g_BASE_6463: Ld::ld(r), g_SNOWY_6464: Ld::ld(r), g_PB_6465: Ld::ld(r), g_SAIL_6477: Ld::ld(r), g_TREES_6480: Ld::ld(r), g_CAR_6491: Ld::ld(r), g_TOP_6493: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1043(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f_bit_593(&self, c_3769: i64, P_3759: &Ta<u16>, rng_3756: &Cell<i64>, code_3757: &Cell<f64>, B_3753: &Arr<f64>, at_3758: &Cell<i64>) -> i64 {
        let mut q_3770: i64 = 0;
        let mut b_3771: i64 = 0;
        let mut r_3772: i64 = 0;
        q_3770 = P_3759.geti(c_3769);
        b_3771 = (i64f(m::floor(((rng_3756.get() as f64) / 2048.0))) * q_3770);
        if (code_3757.get() < (b_3771 as f64)) {
            rng_3756.set(b_3771);;
            P_3759.seti(c_3769, (q_3770 + (i32i((2048 - q_3770)) >> (4 & 31))));;
            r_3772 = 0;;
        } else {
            code_3757.set((code_3757.get() - (b_3771 as f64)));;
            rng_3756.set((rng_3756.get() - b_3771));;
            P_3759.seti(c_3769, (q_3770 - (i32i(q_3770) >> (4 & 31))));;
            r_3772 = 1;;
        }
        'l1: while (rng_3756.get() < 16777216) {
            rng_3756.set((rng_3756.get() * 256));;
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3772;
    }

    fn f_sym_594(&self, c_3773: i64, n_3774: i64, P_3759: &Ta<u16>, rng_3756: &Cell<i64>, code_3757: &Cell<f64>, B_3753: &Arr<f64>, at_3758: &Cell<i64>) -> i64 {
        let mut m_3775: i64 = 0;
        let mut i_3776: i64 = 0;
        m_3775 = 1;
        i_3776 = 0;;
        'l1: while (i_3776 < n_3774) {
            m_3775 = (i32i(i32i(i32i(m_3775) << (1 & 31))) | i32i(self.f_bit_593((c_3773 + m_3775), &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758)));;
            i_3776 = i_3776 + 1;
        }
        return (m_3775 - i32i(i32i(1) << (n_3774 & 31)));
    }

    fn f_open_592(&self, n_3747: f64) -> R<S3> {
        let mut s_3748: Sym = Sym(0);
        let mut L_3749: NMap<f64> = <NMap<f64>>::u();
        let mut i_3750: i64 = 0;
        let mut x_3751: i64 = 0;
        let mut y_3752: i64 = 0;
        let mut B_3753: Arr<f64> = <Arr<f64>>::u();
        let mut v_3754: i64 = 0;
        let mut k_3755: i64 = 0;
        let rng_3756 = Cell::new(0);
        let code_3757 = Cell::new(f64::NAN);
        let at_3758 = Cell::new(0);
        let mut P_3759: Ta<u16> = <Ta<u16>>::u();
        let mut A_3760: Ta<u8> = <Ta<u8>>::u();
        let mut H_3761: Ta<u8> = <Ta<u8>>::u();
        let mut U_3762: Ta<u8> = <Ta<u8>>::u();
        let mut l_3763: i64 = 0;
        let mut u_3764: i64 = 0;
        let mut p_3765: i64 = 0;
        let mut a_3766: i64 = 0;
        let mut k_2_8521: i64 = 0;
        let mut k_3_8522: i64 = 0;
        let mut k_4_8523: i64 = 0;
        let mut i_2_8524: i64 = 0;
        let mut i_3_8525: i64 = 0;
        let mut i_4_8526: i64 = 0;
        let mut p_2_8531: i64 = 0;
        if self.g_MAPS_3702.getf(n_3747).some() {
            return self.g_MAPS_3702.getf(n_3747);
        }
        s_3748 = self.g_DATA_3697.atf(n_3747).b_.get();
        L_3749 = <NMap<f64>>::of();
        B_3753 = Arr::<f64>::of(vec![]);
        v_3754 = 0;
        k_3755 = 0;
        rng_3756.set(4294967295);
        code_3757.set(0.0);
        at_3758.set(1);
        P_3759 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3760 = Ta::<u8>::new(((148 * 40) as f64));
        H_3761 = Ta::<u8>::new(((148 * 40) as f64));
        U_3762 = Ta::<u8>::new(((148 * 40) as f64));
        i_3750 = 0;;
        'l1: while (i_3750 < 64) {
            L_3749.set((self.st.char_at(self.g_C64_3704, (i_3750 as f64)).0 as f64), (i_3750 as f64));;
            i_3750 = i_3750 + 1;
        }
        i_2_8524 = 0;;
        'l2: while (i_2_8524 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8524 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8524 = i_2_8524 + 1;
        }
        i_3_8525 = 0;;
        'l3: while (i_3_8525 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8525 = i_3_8525 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8526 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8526 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8526 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8526; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8526, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8526, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8521 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8526; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8521) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8522 = (H_3761.geti(i_4_8526) - p_3765);;
                    k_4_8523 = (if (k_3_8522 < (-1)) { 0 } else { (if (k_3_8522 < 0) { 1 } else { (if (k_3_8522 == 0) { 2 } else { (if (k_3_8522 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8531 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8526; let t6 = self.f_sym_594((4096 + (((p_2_8531 * 5) + k_4_8523) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
                }
                x_3751 = x_3751 + 1;
            }
            y_3752 = y_3752 + 1;
        }
        return { let t7 = n_3747; let t8 = R::new(S3 { A_: JC::new(A_3760.clone()), H_: JC::new(H_3761.clone()), U_: JC::new(U_3762.clone()) }); self.g_MAPS_3702.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4011: i64 = 0;
        i_4011 = 0;
        'l1: while (i_4011 < 11) {
            let _ = self.f_open_592((i_4011 as f64));
            i_4011 = i_4011 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S8>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1421.clone()), tod_: Cell::new(o_1421.tod_.get()), day_: Cell::new((o_1421.tod_.get() == Sym(130))), dusk_: Cell::new((o_1421.tod_.get() == Sym(131))), night_: Cell::new((o_1421.tod_.get() == Sym(132))), wx_: Cell::new(o_1421.wx_.get()), wind_: Cell::new(o_1421.wind_.get()), haze_: Cell::new(o_1421.haze_.get()), lights_: Cell::new(o_1421.lights_.get()), rain_: Cell::new(((o_1421.wx_.get() == Sym(133)) || (o_1421.wx_.get() == Sym(134)))), snow_: Cell::new((o_1421.wx_.get() == Sym(135))), storm_: Cell::new((o_1421.wx_.get() == Sym(134))), clear_: Cell::new((o_1421.wx_.get() == Sym(136))), t_: Cell::new(c_1422.t_.get()), dt_: Cell::new({ let t0 = c_1422.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1421.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_363: i64, y_364: i64, w_365: i64, h_366: i64) {
        self.g_clip_6.x0_.set((0.max(x_363) as f64));;
        self.g_clip_6.y0_.set((0.max(y_364) as f64));;
        self.g_clip_6.x1_.set((128.min((x_363 + w_365)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_364 + h_366)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_strip_972(&self, w_6802: i64, y0_6803: i64, y1_6804: i64) -> R<S13> {
        return R::new(S13 { w_: Cell::new((w_6802 as f64)), y0_: Cell::new((y0_6803 as f64)), h_: Cell::new(((y1_6804 - y0_6803) as f64)), m_: JC::new(Ta::<u8>::new(((w_6802 * (y1_6804 - y0_6803)) as f64))) });
    }

    fn f_lerp_937_0(&self, a_6519: f64, b_6520: f64, t_6521: f64) -> f64 {
        return (a_6519 + ((b_6520 - a_6519) * t_6521));
    }

    fn f_poly_957_0(&self, p_6639: &Arr<[f64; 2]>, x_6640: f64) -> f64 {
        let mut i_6641: i64 = 0;
        i_6641 = 1;
        'l1: while (i_6641 < p_6639.len()) {
            if (x_6640 <= p_6639.at(i_6641)[0]) {
                return self.f_lerp_937_0(p_6639.at((i_6641 - 1))[1], p_6639.at(i_6641)[1], ((x_6640 - p_6639.at((i_6641 - 1))[0]) / (p_6639.at(i_6641)[0] - p_6639.at((i_6641 - 1))[0])));
            }
            i_6641 = i_6641 + 1;
        }
        return p_6639.at((p_6639.len() - 1))[1];
    }

    fn f_hsh_938_0(&self, n_6522: i64) -> f64 {
        let mut n_2_9867: f64 = f64::NAN;
        n_2_9867 = (m::sin((((n_6522 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9867 - (i64f(m::floor(n_2_9867)) as f64));
    }

    fn f_n1_949_0(&self, x_6593: f64, s_6594: i64) -> f64 {
        let mut i_6595: i64 = 0;
        let mut f_6596: f64 = f64::NAN;
        let mut f_2_9892: f64 = f64::NAN;
        i_6595 = i64f(m::floor(x_6593));
        f_6596 = (x_6593 - (i_6595 as f64));
        f_2_9892 = ((f_6596 * f_6596) * (3.0 - (2.0 * f_6596)));;
        return self.f_lerp_937_0(self.f_hsh_938_0((i_6595 + (s_6594 * 131))), self.f_hsh_938_0(((i_6595 + 1) + (s_6594 * 131))), f_2_9892);
    }

    fn f_hsh_938_1(&self, n_6522: f64) -> f64 {
        let mut n_2_9867: f64 = f64::NAN;
        n_2_9867 = (m::sin(((n_6522 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9867 - (i64f(m::floor(n_2_9867)) as f64));
    }

    fn f_wrap_958_0(&self, v_6642: f64, n_6643: f64) -> f64 {
        return (((v_6642 % n_6643) + n_6643) % n_6643);
    }

    fn f_put_973_0(&self, s_6805: &R<S13>, x_6806: f64, y_6807: f64, v_6808: i64) {
        let mut y_6807 = y_6807;
        let mut x_2_9996: f64 = f64::NAN;
        y_6807 = (y_6807 - s_6805.y0_.get());;
        if ((y_6807 < 0.0) || (y_6807 >= s_6805.h_.get())) {
            return;
        }
        x_2_9996 = self.f_wrap_958_0(x_6806, s_6805.w_.get());;
        s_6805.m_.r().setif(((y_6807 * s_6805.w_.get()) + x_2_9996), v_6808);;
    }

    fn f_cliff_976(&self, s_6820: &R<S13>, p_6821: &Arr<[f64; 2]>, b_6822: i64, sd_6823: i64, gr_6824: i64, rough_6825: f64) {
        let mut x0_6826: f64 = f64::NAN;
        let mut x1_6827: f64 = f64::NAN;
        let mut x_6828: f64 = f64::NAN;
        let mut y_6829: f64 = f64::NAN;
        let mut tp_6830: f64 = f64::NAN;
        let mut sl_6831: f64 = f64::NAN;
        let mut q_6832: f64 = f64::NAN;
        let mut v_6833: f64 = f64::NAN;
        let mut d_6834: f64 = f64::NAN;
        let mut tops_6835: Arr<f64> = <Arr<f64>>::u();
        let mut r_6836: f64 = f64::NAN;
        let mut x_2_9998: f64 = f64::NAN;
        let mut v_2_10004: i64 = 0;
        x0_6826 = p_6821.at(0)[0];
        x1_6827 = p_6821.at((p_6821.len() - 1))[0];
        tops_6835 = Arr::<f64>::of(vec![]);
        r_6836 = (if rough_6825.is_nan() { 1.6 } else { rough_6825 });
        x_6828 = x0_6826;;
        'l1: while (x_6828 <= x1_6827) {
            let _ = tops_6835.clone().push((i64f(m::round(((self.f_poly_957_0(&p_6821, x_6828) + (r_6836 * (self.f_n1_949_0((x_6828 / 3.1), sd_6823) - 0.5))) + ((r_6836 * 0.8) * (self.f_n1_949_0((x_6828 / 8.0), (sd_6823 + 2)) - 0.5))))) as f64));
            x_6828 = x_6828 + 1.0;
        }
        x_2_9998 = x0_6826;;
        'l2: while (x_2_9998 <= x1_6827) {
            tp_6830 = tops_6835.getf((x_2_9998 - x0_6826));;
            sl_6831 = (self.f_poly_957_0(&p_6821, (x_2_9998 + 4.0)) - self.f_poly_957_0(&p_6821, (x_2_9998 - 4.0)));;
            y_6829 = tp_6830;;
            'l3: while (y_6829 < (b_6822 as f64)) {
                d_6834 = (y_6829 - tp_6830);;
                q_6832 = ((x_2_9998 + (d_6834 * 0.28)) + (2.0 * self.f_n1_949_0((y_6829 / 6.0), (sd_6823 + 5))));;
                v_6833 = ((((self.f_n1_949_0((q_6832 / 5.5), (sd_6823 + 7)) - self.f_n1_949_0(((q_6832 / 5.5) + 0.55), (sd_6823 + 7))) * 1.5) + (sl_6831 * 0.11)) + 0.1);;
                v_2_10004 = (if (v_6833 < (-0.22)) { 1 } else { (if (v_6833 < 0.24) { 2 } else { 3 }) });;
                if (d_6834 < (gr_6824 as f64)) {
                    v_2_10004 = (if ((d_6834 < ((gr_6824 - 1) as f64)) || (gr_6824 == 1)) { 4 } else { 5 });;
                } else {
                    if (((d_6834 > 3.0) && (self.f_hsh_938_1(((((i64f(m::floor((q_6832 / 6.0))) as f64) * 3.1) + ((i64f(m::floor(((y_6829 + ((i64f(m::floor((q_6832 / 6.0))) * 3) as f64)) / 7.0))) as f64) * 1.7)) + (sd_6823 as f64))) > 0.6)) && (((y_6829 + ((i64f(m::floor((q_6832 / 6.0))) * 3) as f64)) % 7.0) == 0.0)) {
                        v_2_10004 = 6;;
                    }
                }
                if ((y_6829 > ((b_6822 - 3) as f64)) && (v_2_10004 != 4)) {
                    v_2_10004 = 7;;
                }
                self.f_put_973_0(&s_6820, x_2_9998, y_6829, v_2_10004);
                y_6829 = y_6829 + 1.0;
            }
            x_2_9998 = x_2_9998 + 1.0;
        }
    }

    fn f_wrap_958_1(&self, v_6642: i64, n_6643: f64) -> f64 {
        return ((((v_6642 as f64) % n_6643) + n_6643) % n_6643);
    }

    fn f_got_974_0(&self, s_6809: &R<S13>, x_6810: i64, y_6811: f64) -> i64 {
        let mut y_6811 = y_6811;
        y_6811 = (y_6811 - s_6809.y0_.get());;
        return (if ((y_6811 < 0.0) || (y_6811 >= s_6809.h_.get())) { 0 } else { s_6809.m_.r().getif(((y_6811 * s_6809.w_.get()) + self.f_wrap_958_1(x_6810, s_6809.w_.get()))) });
    }

    fn f_put_973_1(&self, s_6805: &R<S13>, x_6806: i64, y_6807: f64, v_6808: i64) {
        let mut y_6807 = y_6807;
        let mut x_2_9996: f64 = f64::NAN;
        y_6807 = (y_6807 - s_6805.y0_.get());;
        if ((y_6807 < 0.0) || (y_6807 >= s_6805.h_.get())) {
            return;
        }
        x_2_9996 = self.f_wrap_958_1(x_6806, s_6805.w_.get());;
        s_6805.m_.r().setif(((y_6807 * s_6805.w_.get()) + x_2_9996), v_6808);;
    }

    fn f_edges_977(&self, s_6837: &R<S13>) {
        let mut o_6838: Ta<u8> = <Ta<u8>>::u();
        let mut x_6839: i64 = 0;
        let mut y_6840: i64 = 0;
        let mut v_6841: i64 = 0;
        let mut l_6842: i64 = 0;
        let mut r_6843: i64 = 0;
        let mut w_6844: f64 = f64::NAN;
        o_6838 = Ta::<u8>::conv(&s_6837.m_.r());
        w_6844 = s_6837.w_.get();
        y_6840 = 0;;
        'l1: while ((y_6840 as f64) < s_6837.h_.get()) {
            x_6839 = 0;;
            'l2: while ((x_6839 as f64) < w_6844) {
                'c2: {
                    v_6841 = o_6838.getif((((y_6840 as f64) * w_6844) + (x_6839 as f64)));;
                    if !(v_6841 != 0) {
                        break 'c2;
                    }
                    l_6842 = o_6838.getif((((y_6840 as f64) * w_6844) + ((((x_6839 as f64) + w_6844) - 1.0) % w_6844)));;
                    r_6843 = o_6838.getif((((y_6840 as f64) * w_6844) + (((x_6839 + 1) as f64) % w_6844)));;
                    if ((v_6841 < 4) || (v_6841 == 6)) {
                        if !(l_6842 != 0) {
                            s_6837.m_.r().setif((((y_6840 as f64) * w_6844) + (x_6839 as f64)), 9);;
                        } else {
                            if !(r_6843 != 0) {
                                s_6837.m_.r().setif((((y_6840 as f64) * w_6844) + (x_6839 as f64)), 10);;
                            }
                        }
                    } else {
                        if ((v_6841 > 10) && (v_6841 < 16)) {
                            if ((!(l_6842 != 0) || ((l_6842 > 3) && (l_6842 < 8))) || ((l_6842 > 15) && (l_6842 < 19))) {
                                s_6837.m_.r().setif((((y_6840 as f64) * w_6844) + (x_6839 as f64)), 40);;
                            } else {
                                if (!(r_6843 != 0) || ((r_6843 > 3) && (r_6843 < 8))) {
                                    s_6837.m_.r().setif((((y_6840 as f64) * w_6844) + (x_6839 as f64)), 41);;
                                }
                            }
                        }
                    }
                }
                x_6839 = x_6839 + 1;
            }
            y_6840 = y_6840 + 1;
        }
    }

    fn f_box_975_0(&self, s_6812: &R<S13>, x_6813: i64, y_6814: i64, w_6815: i64, h_6816: i64, v_6817: i64) {
        let mut j_6818: i64 = 0;
        let mut i_6819: i64 = 0;
        j_6818 = 0;
        'l1: while (j_6818 < h_6816) {
            i_6819 = 0;
            'l2: while (i_6819 < w_6815) {
                self.f_put_973_1(&s_6812, (x_6813 + i_6819), ((y_6814 + j_6818) as f64), v_6817);
                i_6819 = i_6819 + 1;
            }
            j_6818 = j_6818 + 1;
        }
    }

    fn f_hrow_979_0(&self, s_6855: &R<S13>, x_6856: i64, y_6857: i64, w_6858: i64, v_6859: i64) {
        let mut i_6860: i64 = 0;
        i_6860 = 0;
        'l1: while (i_6860 < w_6858) {
            self.f_put_973_1(&s_6855, (x_6856 + i_6860), (y_6857 as f64), v_6859);
            i_6860 = i_6860 + 1;
        }
    }

    fn f_home_978_0(&self, s_6845: &R<S13>, x_6846: i64, y_6847: i64, w_6848: i64, h_6849: i64, wall_6850: i64, roof_6851: i64, k_6852: i64) {
        let mut i_6853: i64 = 0;
        let mut j_6854: i64 = 0;
        self.f_box_975_0(&s_6845, x_6846, (y_6847 - h_6849), w_6848, h_6849, wall_6850);
        if (roof_6851 != 0) {
            self.f_hrow_979_0(&s_6845, (x_6846 - 1), ((y_6847 - h_6849) - 1), (w_6848 + 2), roof_6851);
            self.f_hrow_979_0(&s_6845, (x_6846 + 1), ((y_6847 - h_6849) - 2), (w_6848 - 2), 42);
        } else {
            self.f_hrow_979_0(&s_6845, x_6846, (y_6847 - h_6849), w_6848, 42);
        }
        j_6854 = (if (h_6849 > 8) { 3 } else { 2 });;
        'l1: while ((j_6854 + 3) <= h_6849) {
            i_6853 = 2;;
            'l2: while ((i_6853 + 2) < w_6848) {
                if (self.f_hsh_938_1(((((i_6853 as f64) * 3.1) + ((j_6854 as f64) * 1.7)) + ((k_6852 as f64) * 5.3))) > 0.16) {
                    self.f_box_975_0(&s_6845, (x_6846 + i_6853), ((y_6847 - h_6849) + j_6854), (if (w_6848 > 9) { 2 } else { 1 }), (if (w_6848 > 9) { 3 } else { 2 }), (19 + i64f(m::floor((self.f_hsh_938_1(((((i_6853 as f64) * 1.3) + (j_6854 as f64)) + ((k_6852 as f64) * 2.9))) * 3.99)))));
                }
                i_6853 = (i_6853 + (if (w_6848 > 9) { 4 } else { 3 }));;
            }
            j_6854 = (j_6854 + 6);;
        }
    }

    fn f_poly_957_1(&self, p_6639: &Arr<[f64; 2]>, x_6640: i64) -> f64 {
        let mut i_6641: i64 = 0;
        i_6641 = 1;
        'l1: while (i_6641 < p_6639.len()) {
            if ((x_6640 as f64) <= p_6639.at(i_6641)[0]) {
                return self.f_lerp_937_0(p_6639.at((i_6641 - 1))[1], p_6639.at(i_6641)[1], (((x_6640 as f64) - p_6639.at((i_6641 - 1))[0]) / (p_6639.at(i_6641)[0] - p_6639.at((i_6641 - 1))[0])));
            }
            i_6641 = i_6641 + 1;
        }
        return p_6639.at((p_6639.len() - 1))[1];
    }

    fn f_put_973_2(&self, s_6805: &R<S13>, x_6806: i64, y_6807: f64, v_6808: f64) {
        let mut y_6807 = y_6807;
        let mut x_2_9996: f64 = f64::NAN;
        y_6807 = (y_6807 - s_6805.y0_.get());;
        if ((y_6807 < 0.0) || (y_6807 >= s_6805.h_.get())) {
            return;
        }
        x_2_9996 = self.f_wrap_958_1(x_6806, s_6805.w_.get());;
        s_6805.m_.r().setf(((y_6807 * s_6805.w_.get()) + x_2_9996), v_6808);;
    }

    fn f_box_975_1(&self, s_6812: &R<S13>, x_6813: i64, y_6814: i64, w_6815: i64, h_6816: i64, v_6817: f64) {
        let mut j_6818: i64 = 0;
        let mut i_6819: i64 = 0;
        j_6818 = 0;
        'l1: while (j_6818 < h_6816) {
            i_6819 = 0;
            'l2: while (i_6819 < w_6815) {
                self.f_put_973_2(&s_6812, (x_6813 + i_6819), ((y_6814 + j_6818) as f64), v_6817);
                i_6819 = i_6819 + 1;
            }
            j_6818 = j_6818 + 1;
        }
    }

    fn f_home_978_1(&self, s_6845: &R<S13>, x_6846: i64, y_6847: i64, w_6848: i64, h_6849: i64, wall_6850: f64, roof_6851: i64, k_6852: i64) {
        let mut i_6853: i64 = 0;
        let mut j_6854: i64 = 0;
        self.f_box_975_1(&s_6845, x_6846, (y_6847 - h_6849), w_6848, h_6849, wall_6850);
        if (roof_6851 != 0) {
            self.f_hrow_979_0(&s_6845, (x_6846 - 1), ((y_6847 - h_6849) - 1), (w_6848 + 2), roof_6851);
            self.f_hrow_979_0(&s_6845, (x_6846 + 1), ((y_6847 - h_6849) - 2), (w_6848 - 2), 42);
        } else {
            self.f_hrow_979_0(&s_6845, x_6846, (y_6847 - h_6849), w_6848, 42);
        }
        j_6854 = (if (h_6849 > 8) { 3 } else { 2 });;
        'l1: while ((j_6854 + 3) <= h_6849) {
            i_6853 = 2;;
            'l2: while ((i_6853 + 2) < w_6848) {
                if (self.f_hsh_938_1(((((i_6853 as f64) * 3.1) + ((j_6854 as f64) * 1.7)) + ((k_6852 as f64) * 5.3))) > 0.16) {
                    self.f_box_975_0(&s_6845, (x_6846 + i_6853), ((y_6847 - h_6849) + j_6854), (if (w_6848 > 9) { 2 } else { 1 }), (if (w_6848 > 9) { 3 } else { 2 }), (19 + i64f(m::floor((self.f_hsh_938_1(((((i_6853 as f64) * 1.3) + (j_6854 as f64)) + ((k_6852 as f64) * 2.9))) * 3.99)))));
                }
                i_6853 = (i_6853 + (if (w_6848 > 9) { 4 } else { 3 }));;
            }
            j_6854 = (j_6854 + 6);;
        }
    }

    fn f_tree_980_0(&self, s_6861: &R<S13>, x_6862: i64, y_6863: i64, h_6864: i64) {
        let mut i_6865: i64 = 0;
        let mut r_6866: i64 = 0;
        i_6865 = 0;;
        'l1: while (i_6865 < h_6864) {
            r_6866 = (if (i_6865 > (h_6864 - 3)) { 0 } else { (if (((i_6865 as f64) > ((h_6864 as f64) * 0.7)) || (i_6865 < 2)) { 1 } else { (if (h_6864 > 9) { 2 } else { 1 }) }) });;
            if ((self.f_hsh_938_1((((i_6865 as f64) * 2.3) + (x_6862 as f64))) > 0.75) && (r_6866 != 0)) {
                r_6866 = r_6866 - 1;
            }
            self.f_hrow_979_0(&s_6861, (x_6862 - r_6866), (y_6863 - i_6865), ((r_6866 * 2) + 1), 26);
            self.f_hrow_979_0(&s_6861, (x_6862 - r_6866), (y_6863 - i_6865), r_6866, 27);
            i_6865 = i_6865 + 1;
        }
    }

    fn f_bush_981(&self, s_6867: &R<S13>, x_6868: i64, y_6869: i64, w_6870: i64, h_6871: i64, v_6872: i64, sd_6873: i64) {
        let mut i_6874: i64 = 0;
        let mut q_6875: f64 = f64::NAN;
        let mut e_6876: i64 = 0;
        let mut j_6877: i64 = 0;
        i_6874 = 0;;
        'l1: while (i_6874 < w_6870) {
            q_6875 = (1.0 - m::sq(((((i_6874 as f64) / (w_6870 as f64)) * 2.0) - 1.0)));;
            e_6876 = i64f(m::round((((h_6871 as f64) * m::pow(q_6875, 0.45)) * (0.5 + (0.75 * self.f_n1_949_0(((i_6874 as f64) / 2.1), sd_6873))))));;
            j_6877 = 0;
            'l2: while (j_6877 < e_6876) {
                self.f_put_973_1(&s_6867, (x_6868 + i_6874), ((y_6869 - j_6877) as f64), (if (((v_6872 != 0) && (self.f_hsh_938_1(((((i_6874 as f64) * 3.7) + ((j_6877 as f64) * 9.1)) + (sd_6873 as f64))) > 0.5)) && (j_6877 > 0)) { v_6872 } else { (if (j_6877 >= ((e_6876 - 1) - (i32i(i_6874) & i32i(1)))) { 27 } else { 26 }) }));
                j_6877 = j_6877 + 1;
            }
            i_6874 = i_6874 + 1;
        }
    }

    fn f_put_973_3(&self, s_6805: &R<S13>, x_6806: f64, y_6807: f64, v_6808: f64) {
        let mut y_6807 = y_6807;
        let mut x_2_9996: f64 = f64::NAN;
        y_6807 = (y_6807 - s_6805.y0_.get());;
        if ((y_6807 < 0.0) || (y_6807 >= s_6805.h_.get())) {
            return;
        }
        x_2_9996 = self.f_wrap_958_0(x_6806, s_6805.w_.get());;
        s_6805.m_.r().setf(((y_6807 * s_6805.w_.get()) + x_2_9996), v_6808);;
    }

    fn f_box_975_2(&self, s_6812: &R<S13>, x_6813: f64, y_6814: f64, w_6815: f64, h_6816: f64, v_6817: f64) {
        let mut j_6818: i64 = 0;
        let mut i_6819: i64 = 0;
        j_6818 = 0;
        'l1: while ((j_6818 as f64) < h_6816) {
            i_6819 = 0;
            'l2: while ((i_6819 as f64) < w_6815) {
                self.f_put_973_3(&s_6812, (x_6813 + (i_6819 as f64)), (y_6814 + (j_6818 as f64)), v_6817);
                i_6819 = i_6819 + 1;
            }
            j_6818 = j_6818 + 1;
        }
    }

    fn f_hrow_979_1(&self, s_6855: &R<S13>, x_6856: f64, y_6857: f64, w_6858: f64, v_6859: i64) {
        let mut i_6860: i64 = 0;
        i_6860 = 0;
        'l1: while ((i_6860 as f64) < w_6858) {
            self.f_put_973_0(&s_6855, (x_6856 + (i_6860 as f64)), y_6857, v_6859);
            i_6860 = i_6860 + 1;
        }
    }

    fn f_box_975_3(&self, s_6812: &R<S13>, x_6813: f64, y_6814: f64, w_6815: i64, h_6816: i64, v_6817: i64) {
        let mut j_6818: i64 = 0;
        let mut i_6819: i64 = 0;
        j_6818 = 0;
        'l1: while (j_6818 < h_6816) {
            i_6819 = 0;
            'l2: while (i_6819 < w_6815) {
                self.f_put_973_0(&s_6812, (x_6813 + (i_6819 as f64)), (y_6814 + (j_6818 as f64)), v_6817);
                i_6819 = i_6819 + 1;
            }
            j_6818 = j_6818 + 1;
        }
    }

    fn f_home_978_2(&self, s_6845: &R<S13>, x_6846: f64, y_6847: f64, w_6848: f64, h_6849: f64, wall_6850: f64, roof_6851: i64, k_6852: f64) {
        let mut i_6853: i64 = 0;
        let mut j_6854: i64 = 0;
        self.f_box_975_2(&s_6845, x_6846, (y_6847 - h_6849), w_6848, h_6849, wall_6850);
        if (roof_6851 != 0) {
            self.f_hrow_979_1(&s_6845, (x_6846 - 1.0), ((y_6847 - h_6849) - 1.0), (w_6848 + 2.0), roof_6851);
            self.f_hrow_979_1(&s_6845, (x_6846 + 1.0), ((y_6847 - h_6849) - 2.0), (w_6848 - 2.0), 42);
        } else {
            self.f_hrow_979_1(&s_6845, x_6846, (y_6847 - h_6849), w_6848, 42);
        }
        j_6854 = (if (h_6849 > 8.0) { 3 } else { 2 });;
        'l1: while (((j_6854 + 3) as f64) <= h_6849) {
            i_6853 = 2;;
            'l2: while (((i_6853 + 2) as f64) < w_6848) {
                if (self.f_hsh_938_1(((((i_6853 as f64) * 3.1) + ((j_6854 as f64) * 1.7)) + (k_6852 * 5.3))) > 0.16) {
                    self.f_box_975_3(&s_6845, (x_6846 + (i_6853 as f64)), ((y_6847 - h_6849) + (j_6854 as f64)), (if (w_6848 > 9.0) { 2 } else { 1 }), (if (w_6848 > 9.0) { 3 } else { 2 }), (19 + i64f(m::floor((self.f_hsh_938_1(((((i_6853 as f64) * 1.3) + (j_6854 as f64)) + (k_6852 * 2.9))) * 3.99)))));
                }
                i_6853 = (i_6853 + (if (w_6848 > 9.0) { 4 } else { 3 }));;
            }
            j_6854 = (j_6854 + 6);;
        }
    }

    fn f_build_982(&self) {
        let mut i_6878: i64 = 0;
        let mut j_6879: i64 = 0;
        let mut x_6880: i64 = 0;
        let mut y_6881: i64 = 0;
        let mut q_6882: f64 = f64::NAN;
        let mut e_6883: f64 = f64::NAN;
        let mut s_6884: R<S13> = <R<S13>>::u();
        let mut s_2_10015: R<S13> = <R<S13>>::u();
        let mut s_3_10016: R<S13> = <R<S13>>::u();
        let mut s_4_10017: R<S13> = <R<S13>>::u();
        let mut s_5_10018: R<S13> = <R<S13>>::u();
        let mut s_6_10019: R<S13> = <R<S13>>::u();
        let mut s_7_10020: R<S13> = <R<S13>>::u();
        let mut x_2_10021: i64 = 0;
        let mut x_3_10022: i64 = 0;
        let mut x_4_10023: i64 = 0;
        let mut x_5_10024: i64 = 0;
        let mut x_6_10025: i64 = 0;
        let mut x_7_10026: i64 = 0;
        let mut x_8_10027: i64 = 0;
        let mut x_9_10028: f64 = f64::NAN;
        let mut x_10_10029: i64 = 0;
        let mut x_11_10030: i64 = 0;
        let mut y_2_10031: i64 = 0;
        let mut y_3_10032: i64 = 0;
        let mut y_4_10033: i64 = 0;
        let mut y_5_10034: i64 = 0;
        let mut y_6_10035: i64 = 0;
        let mut y_7_10036: i64 = 0;
        let mut y_8_10037: i64 = 0;
        let mut y_9_10038: i64 = 0;
        let mut y_10_10039: i64 = 0;
        let mut y_11_10040: i64 = 0;
        let mut y_12_10041: i64 = 0;
        let mut y_13_10042: i64 = 0;
        let mut y_14_10043: i64 = 0;
        let mut i_3_10045: i64 = 0;
        let mut i_4_10046: i64 = 0;
        let mut i_5_10047: i64 = 0;
        let mut i_6_10048: bool = false;
        let mut i_7_10049: i64 = 0;
        let mut i_8_10050: bool = false;
        let mut i_9_10051: i64 = 0;
        let mut i_10_10052: i64 = 0;
        let mut i_11_10053: i64 = 0;
        let mut j_2_10054: i64 = 0;
        let mut j_3_10055: i64 = 0;
        let mut j_4_10056: i64 = 0;
        let mut j_5_10057: i64 = 0;
        let mut j_6_10058: i64 = 0;
        let mut j_7_10059: i64 = 0;
        let mut j_8_10060: i64 = 0;
        let mut j_9_10061: i64 = 0;
        let mut j_10_10062: i64 = 0;
        let mut j_11_10063: i64 = 0;
        let mut j_12_10064: f64 = f64::NAN;
        let mut e_3_10066: bool = false;
        let mut e_4_10067: bool = false;
        let mut e_5_10068: i64 = 0;
        let mut e_6_10069: f64 = f64::NAN;
        let mut q_3_10071: f64 = f64::NAN;
        let mut q_4_10072: f64 = f64::NAN;
        let mut q_5_10073: i64 = 0;
        let mut q_6_10074: f64 = f64::NAN;
        let mut q_7_10075: f64 = f64::NAN;
        let mut q_8_10076: f64 = f64::NAN;
        s_6884 = { let a_ = self.f_strip_972(300, 8, 27); self.g_L0_6452.set(a_.clone()); a_ };;
        self.f_cliff_976(&s_6884, &Arr::<[f64; 2]>::of(vec![[4.0, 27.0], [14.0, 23.0], [24.0, 22.0], [36.0, 18.0], [47.0, 19.0], [60.0, 22.0], [76.0, 21.0], [90.0, 23.0], [112.0, 25.0], [134.0, 27.0]]), 27, 5, 3, 1.4);
        self.f_cliff_976(&s_6884, &Arr::<[f64; 2]>::of(vec![[262.0, 27.0], [267.0, 24.0], [274.0, 25.0], [280.0, 27.0]]), 27, 12, 1, 1.0);
        x_6880 = 2;;
        'l1: while (x_6880 < 134) {
            if (self.f_got_974_0(&s_6884, x_6880, 25.0) != 0) {
                self.f_put_973_1(&s_6884, x_6880, 25.0, (if ((x_6880 % 5) == 2) { 3 } else { 29 }));
            }
            x_6880 = x_6880 + 1;
        }
        self.f_edges_977(&s_6884);
        s_2_10015 = { let a_ = self.f_strip_972(600, 2, 42); self.g_L1_6453.set(a_.clone()); a_ };;
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[18.0, 38.0], [21.0, 27.0], [27.0, 19.0], [36.0, 17.0], [54.0, 16.0], [68.0, 19.0], [80.0, 24.0], [92.0, 26.0], [106.0, 32.0], [126.0, 38.0]]), 38, 21, 3, f64::NAN);
        y_6881 = 3;;
        'l2: while (y_6881 < 17) {
            i_6878 = (if (y_6881 > 11) { 3 } else { 2 });;
            self.f_box_975_0(&s_2_10015, (41 - i_6878), y_6881, (i_6878 * 2), 1, (if (y_6881 < 4) { 33 } else { (if (y_6881 < 7) { 34 } else { (if (y_6881 == 7) { 33 } else { (if ((y_6881 > 9) && (y_6881 < 13)) { 33 } else { 11 }) }) }) }));
            if (y_6881 > 7) {
                self.f_put_973_1(&s_2_10015, (40 + i_6878), (y_6881 as f64), (if ((y_6881 > 9) && (y_6881 < 13)) { 33 } else { 12 }));
            }
            y_6881 = y_6881 + 1;
        }
        self.f_hrow_979_0(&s_2_10015, 38, 7, 7, 33);
        self.f_hrow_979_0(&s_2_10015, 40, 2, 2, 33);
        self.f_home_978_0(&s_2_10015, 49, 17, 10, 5, 11, 16, 3);
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[160.0, 39.0], [162.0, 30.0], [165.0, 17.0], [168.0, 12.0], [172.0, 11.0], [175.0, 18.0], [178.0, 28.0], [181.0, 39.0]]), 39, 31, 1, f64::NAN);
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[184.0, 41.0], [187.0, 30.0], [191.0, 23.0], [199.0, 21.0], [206.0, 24.0], [210.0, 34.0], [213.0, 41.0]]), 41, 33, 2, f64::NAN);
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[219.0, 40.0], [222.0, 33.0], [226.0, 31.0], [229.0, 35.0], [231.0, 40.0]]), 40, 35, 1, f64::NAN);
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[262.0, 38.0], [270.0, 32.0], [282.0, 27.0], [300.0, 18.0], [318.0, 13.0], [334.0, 15.0], [352.0, 22.0], [372.0, 28.0], [392.0, 33.0], [412.0, 38.0]]), 38, 41, 3, f64::NAN);
        j_6879 = 0;;
        'l3: while (j_6879 < 5) {
            x_2_10021 = ((276 + (j_6879 * 7)) + ((i32i(j_6879) & i32i(1)) * 3));;
            'l4: while (x_2_10021 < (398 - (j_6879 * 14))) {
                i_3_10045 = (6 + i64f(m::floor((self.f_hsh_938_1((((x_2_10021 as f64) * 1.3) + (j_6879 as f64))) * 4.0))));;
                y_2_10031 = ((37 - (j_6879 * 4)) - (if (j_6879 > 1) { 1 } else { 0 }));;
                e_6883 = self.f_poly_957_1(&Arr::<[f64; 2]>::of(vec![[262.0, 38.0], [300.0, 18.0], [318.0, 13.0], [334.0, 15.0], [372.0, 28.0], [412.0, 38.0]]), (x_2_10021 + 3));;
                if ((((y_2_10031 - 4) as f64) > e_6883) && (self.f_hsh_938_1((((x_2_10021 as f64) * 2.1) + ((j_6879 * 7) as f64))) > 0.14)) {
                    self.f_home_978_1(&s_2_10015, x_2_10021, y_2_10031, i_3_10045, 5, vg(&([11.0, 11.0, 13.0, 14.0, 15.0]), i64f(m::floor((self.f_hsh_938_1((((x_2_10021 as f64) * 3.3) + (j_6879 as f64))) * 4.99)))), (if (self.f_hsh_938_0((x_2_10021 + (j_6879 * 3))) > 0.45) { 16 } else { 0 }), (x_2_10021 + j_6879));
                } else {
                    if (((y_2_10031 - 6) as f64) > e_6883) {
                        self.f_tree_980_0(&s_2_10015, (x_2_10021 + 2), y_2_10031, 7);
                    }
                }
                x_2_10021 = (x_2_10021 + (i_3_10045 + 1));;
            }
            j_6879 = j_6879 + 1;
        }
        self.f_box_975_0(&s_2_10015, 316, 9, 7, 7, 11);
        self.f_box_975_0(&s_2_10015, 317, 7, 5, 2, 18);
        self.f_box_975_0(&s_2_10015, 318, 6, 3, 1, 18);
        self.f_box_975_0(&s_2_10015, 319, 4, 1, 2, 12);
        self.f_box_975_0(&s_2_10015, 319, 11, 1, 3, 20);
        self.f_box_975_0(&s_2_10015, 268, 36, 140, 4, 29);
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[432.0, 40.0], [436.0, 28.0], [441.0, 19.0], [450.0, 13.0], [466.0, 11.0], [482.0, 14.0], [490.0, 21.0], [496.0, 30.0], [500.0, 40.0]]), 40, 51, 2, f64::NAN);
        y_3_10032 = 17;;
        'l5: while (y_3_10032 < 40) {
            x_3_10022 = 455;;
            'l6: while (x_3_10022 < 489) {
                q_6882 = ((m::sq(((((x_3_10022 - 473) as f64) - (if (y_3_10032 < 30) { (((30 - y_3_10032) as f64) * 0.25) } else { 0.0 })) / 11.5)) + (if (y_3_10032 < 32) { m::sq((((y_3_10032 - 32) as f64) / 14.0)) } else { 0.0 })) + (0.12 * (self.f_n1_949_0((((x_3_10022 as f64) / 2.0) + ((y_3_10032 as f64) / 3.0)), 6) - 0.5)));;
                if (q_6882 < 1.0) {
                    self.f_put_973_1(&s_2_10015, x_3_10022, (y_3_10032 as f64), 0);
                } else {
                    if ((q_6882 < 1.32) && (x_3_10022 > 473)) {
                        self.f_put_973_1(&s_2_10015, x_3_10022, (y_3_10032 as f64), 3);
                    }
                }
                x_3_10022 = x_3_10022 + 1;
            }
            y_3_10032 = y_3_10032 + 1;
        }
        self.f_cliff_976(&s_2_10015, &Arr::<[f64; 2]>::of(vec![[532.0, 39.0], [536.0, 33.0], [544.0, 30.0], [558.0, 29.0], [570.0, 32.0], [576.0, 35.0], [580.0, 39.0]]), 39, 61, 2, f64::NAN);
        self.f_home_978_0(&s_2_10015, 546, 30, 8, 5, 11, 18, 5);
        self.f_box_975_0(&s_2_10015, 547, 21, 2, 4, 11);
        self.f_put_973_1(&s_2_10015, 547, 20.0, 18);
        self.f_put_973_1(&s_2_10015, 548, 20.0, 18);
        self.f_tree_980_0(&s_2_10015, 560, 30, 10);
        self.f_tree_980_0(&s_2_10015, 565, 31, 7);
        self.f_edges_977(&s_2_10015);
        s_3_10016 = { let a_ = self.f_strip_972(900, 10, 45); self.g_L2_6454.set(a_.clone()); a_ };;
        self.f_cliff_976(&s_3_10016, &Arr::<[f64; 2]>::of(vec![[24.0, 45.0], [34.0, 37.0], [52.0, 30.0], [74.0, 26.0], [104.0, 25.0], [128.0, 28.0], [146.0, 33.0], [160.0, 38.0], [176.0, 45.0]]), 45, 71, 3, f64::NAN);
        j_2_10054 = 0;;
        'l7: while (j_2_10054 < 4) {
            x_4_10023 = (44 + (j_2_10054 * 5));;
            'l8: while (x_4_10023 < (146 - (j_2_10054 * 6))) {
                if ((({ let a_ = ((31 + (j_2_10054 * 4)) + i64f(m::round((1.5 * m::sin(((x_4_10023 as f64) / 17.0)))))); y_4_10033 = a_; a_ } - 4) as f64) > self.f_poly_957_1(&Arr::<[f64; 2]>::of(vec![[24.0, 45.0], [52.0, 30.0], [74.0, 26.0], [104.0, 25.0], [146.0, 33.0], [176.0, 45.0]]), x_4_10023)) {
                    self.f_put_973_1(&s_3_10016, x_4_10023, (y_4_10033 as f64), (if ((x_4_10023 % 5) < 3) { 27 } else { 26 }));
                    self.f_put_973_1(&s_3_10016, x_4_10023, ((y_4_10033 + 1) as f64), 29);
                }
                x_4_10023 = x_4_10023 + 1;
            }
            j_2_10054 = j_2_10054 + 1;
        }
        self.f_home_978_0(&s_3_10016, 86, 27, 14, 7, 13, 16, 9);
        self.f_tree_980_0(&s_3_10016, 106, 27, 13);
        self.f_tree_980_0(&s_3_10016, 111, 27, 10);
        x_5_10024 = 176;;
        'l9: while (x_5_10024 < 330) {
            q_3_10071 = m::sin(((((x_5_10024 - 176) as f64) / 154.0) * 3.141592653589793));;
            y_5_10034 = i64f(m::round((45.0 - (6.0 * m::pow(q_3_10071, 0.6)))));;
            i_4_10046 = y_5_10034;;
            'l10: while (i_4_10046 < 45) {
                self.f_put_973_1(&s_3_10016, x_5_10024, (i_4_10046 as f64), (if (i_4_10046 == y_5_10034) { 25 } else { 24 }));
                i_4_10046 = i_4_10046 + 1;
            }
            x_5_10024 = x_5_10024 + 1;
        }
        self.f_bush_981(&s_3_10016, 300, 44, 36, 13, 0, 4);
        self.f_bush_981(&s_3_10016, 176, 44, 24, 9, 0, 5);
        self.f_cliff_976(&s_3_10016, &Arr::<[f64; 2]>::of(vec![[372.0, 45.0], [384.0, 38.0], [410.0, 34.0], [470.0, 33.0], [530.0, 35.0], [556.0, 40.0], [572.0, 45.0]]), 45, 81, 3, f64::NAN);
        (Arr::<[f64; 6]>::of(vec![[380.0, 44.0, 15.0, 12.0, 13.0, 1.0], [397.0, 45.0, 18.0, 18.0, 14.0, 2.0], [417.0, 43.0, 13.0, 13.0, 11.0, 3.0], [444.0, 45.0, 17.0, 21.0, 15.0, 4.0], [463.0, 44.0, 14.0, 14.0, 13.0, 5.0], [479.0, 45.0, 20.0, 17.0, 11.0, 6.0], [501.0, 45.0, 14.0, 21.0, 14.0, 7.0], [517.0, 44.0, 19.0, 13.0, 15.0, 8.0], [538.0, 45.0, 14.0, 10.0, 11.0, 10.0]])).for_each(|b0_: [f64; 6], b1_: i64| { let mut h_6885: [f64; 6] = b0_;         self.f_home_978_2(&s_3_10016, h_6885[0], h_6885[1], h_6885[2], h_6885[3], h_6885[4], 16, h_6885[5]);
 });
        self.f_box_975_0(&s_3_10016, 431, 18, 9, 27, 11);
        self.f_box_975_0(&s_3_10016, 438, 18, 2, 27, 12);
        self.f_hrow_979_0(&s_3_10016, 430, 26, 11, 12);
        self.f_box_975_0(&s_3_10016, 434, 20, 3, 5, 20);
        i_5_10047 = 0;;
        'l11: while (i_5_10047 < 4) {
            self.f_hrow_979_0(&s_3_10016, (431 + i_5_10047), (17 - i_5_10047), (9 - (i_5_10047 * 2)), 18);
            i_5_10047 = i_5_10047 + 1;
        }
        self.f_tree_980_0(&s_3_10016, 562, 44, 15);
        self.f_tree_980_0(&s_3_10016, 568, 45, 11);
        self.f_tree_980_0(&s_3_10016, 375, 45, 12);
        self.f_cliff_976(&s_3_10016, &Arr::<[f64; 2]>::of(vec![[618.0, 45.0], [622.0, 39.0], [632.0, 36.0], [642.0, 40.0], [648.0, 45.0]]), 45, 85, 1, f64::NAN);
        self.f_cliff_976(&s_3_10016, &Arr::<[f64; 2]>::of(vec![[694.0, 45.0], [700.0, 34.0], [708.0, 24.0], [722.0, 19.0], [748.0, 18.0], [768.0, 21.0], [786.0, 26.0], [806.0, 33.0], [822.0, 39.0], [836.0, 45.0]]), 45, 91, 3, f64::NAN);
        self.f_bush_981(&s_3_10016, 812, 44, 30, 9, 0, 14);
        self.f_edges_977(&s_3_10016);
        s_4_10017 = { let a_ = self.f_strip_972(1200, 14, 45); self.g_L3_6455.set(a_.clone()); a_ };;
        x_6_10025 = 0;;
        'l12: while (x_6_10025 < 1200) {
            e_3_10066 = ((x_6_10025 % 600) < 134);;
            i_6_10048 = ((x_6_10025 > 862) && (x_6_10025 < 982));;
            if ((!e_3_10066 && !i_6_10048) && !((x_6_10025 > 384) && (x_6_10025 < 500))) {
                y_6_10035 = i64f(m::round((1.4 + ((4.4 * self.f_n1_949_0(((x_6_10025 as f64) / 9.0), 12)) * self.f_n1_949_0(((x_6_10025 as f64) / 37.0), 14)))));;
                j_3_10055 = 0;;
                'l13: while (j_3_10055 < y_6_10035) {
                    self.f_put_973_1(&s_4_10017, x_6_10025, ((42 - j_3_10055) as f64), (if (j_3_10055 > (y_6_10035 - 2)) { 27 } else { 26 }));
                    j_3_10055 = j_3_10055 + 1;
                }
            }
            if (e_3_10066 || i_6_10048) {
                self.f_put_973_1(&s_4_10017, x_6_10025, 39.0, 38);
                self.f_put_973_1(&s_4_10017, x_6_10025, 42.0, 38);
                if ((x_6_10025 % 8) == 3) {
                    j_4_10056 = 39;;
                    'l14: while (j_4_10056 < 45) {
                        self.f_put_973_1(&s_4_10017, x_6_10025, (j_4_10056 as f64), 39);
                        j_4_10056 = j_4_10056 + 1;
                    }
                }
                self.f_put_973_1(&s_4_10017, x_6_10025, 44.0, 29);
            } else {
                if ((x_6_10025 > 384) && (x_6_10025 < 500)) {
                    self.f_box_975_0(&s_4_10017, x_6_10025, 41, 1, 4, (if ((x_6_10025 % 24) > 21) { 30 } else { 29 }));
                    self.f_put_973_1(&s_4_10017, x_6_10025, 40.0, (42 + 1));
                } else {
                    j_5_10057 = (x_6_10025 % 13);;
                    if (j_5_10057 < 9) {
                        self.f_box_975_0(&s_4_10017, x_6_10025, 41, 1, 4, (if (j_5_10057 == 8) { 30 } else { 29 }));
                        self.f_put_973_1(&s_4_10017, x_6_10025, 40.0, 43);
                    } else {
                        self.f_box_975_0(&s_4_10017, x_6_10025, 43, 1, 2, 30);
                    }
                }
            }
            x_6_10025 = x_6_10025 + 1;
        }
        self.f_bush_981(&s_4_10017, 744, 43, 34, 11, 36, 6);
        self.f_bush_981(&s_4_10017, 784, 43, 20, 8, 36, 8);
        self.f_bush_981(&s_4_10017, 820, 43, 26, 8, 35, 9);
        self.f_bush_981(&s_4_10017, 520, 43, 24, 7, 35, 3);
        self.f_bush_981(&s_4_10017, 1010, 43, 24, 8, 35, 7);
        x_7_10026 = 744;;
        'l15: while (x_7_10026 < 850) {
            if ((self.f_got_974_0(&s_4_10017, x_7_10026, 41.0) != 36) && (self.f_got_974_0(&s_4_10017, x_7_10026, 41.0) != 35)) {
                j_6_10058 = (x_7_10026 % 13);;
                if (j_6_10058 < 9) {
                    self.f_box_975_0(&s_4_10017, x_7_10026, 41, 1, 4, (if (j_6_10058 == 8) { 30 } else { 29 }));
                }
            }
            x_7_10026 = x_7_10026 + 1;
        }
        i_7_10049 = 0;;
        'l16: while (i_7_10049 < 112) {
            q_4_10072 = (((i_7_10049 as f64) - 55.5) / 55.5);;
            y_7_10036 = i64f(m::round((16.0 + ((26.0 * q_4_10072) * q_4_10072))));;
            j_7_10059 = 0;;
            'l17: while (j_7_10059 < 3) {
                self.f_put_973_1(&s_4_10017, (866 + i_7_10049), ((y_7_10036 + j_7_10059) as f64), (if (j_7_10059 > 1) { 30 } else { 43 }));
                j_7_10059 = j_7_10059 + 1;
            }
            if (((i_7_10049 % 11) == 5) && (y_7_10036 < 36)) {
                j_8_10060 = (y_7_10036 + 3);;
                'l18: while (j_8_10060 < 39) {
                    self.f_put_973_1(&s_4_10017, (866 + i_7_10049), (j_8_10060 as f64), 30);
                    j_8_10060 = j_8_10060 + 1;
                }
            }
            i_7_10049 = i_7_10049 + 1;
        }
        s_5_10018 = { let a_ = self.f_strip_972(1200, 54, 64); self.g_L4_6456.set(a_.clone()); a_ };;
        x_8_10027 = 0;;
        'l19: while (x_8_10027 < 1200) {
            e_4_10067 = ((x_8_10027 > 384) && (x_8_10027 < 500));;
            i_8_10050 = ((x_8_10027 > 866) && (x_8_10027 < 978));;
            if (e_4_10067 || i_8_10050) {
                y_8_10037 = 54;;
                'l20: while (y_8_10037 < 64) {
                    self.f_put_973_1(&s_5_10018, x_8_10027, (y_8_10037 as f64), (if (y_8_10037 > 60) { 32 } else { 31 }));
                    y_8_10037 = y_8_10037 + 1;
                }
                if e_4_10067 {
                    j_9_10061 = ((x_8_10027 - 385) % 23);;
                    q_5_10073 = (j_9_10061 - 11).abs();;
                    y_9_10038 = i64f(m::round((56.0 + (if (q_5_10073 > 8) { 9.0 } else { (5.0 - (5.0 * m::sqrt((1.0 - (((q_5_10073 * q_5_10073) as f64) / 72.0))))) }))));;
                    self.f_box_975_0(&s_5_10018, x_8_10027, 54, 1, 10.min((y_9_10038 - 54)), (if (q_5_10073 > 9) { 30 } else { 29 }));
                    self.f_put_973_1(&s_5_10018, x_8_10027, 54.0, 12);
                } else {
                    self.f_box_975_0(&s_5_10018, x_8_10027, 54, 1, 2, 12);
                    self.f_put_973_1(&s_5_10018, x_8_10027, 55.0, 30);
                    if ((x_8_10027 < 874) || (x_8_10027 > 970)) {
                        self.f_box_975_0(&s_5_10018, x_8_10027, 56, 1, 8, 29);
                    }
                }
            } else {
                q_6_10074 = (self.f_n1_949_0(((x_8_10027 as f64) / 13.0), 21) + (0.4 * self.f_n1_949_0(((x_8_10027 as f64) / 4.0), 22)));;
                y_10_10039 = 54;;
                'l21: while (y_10_10039 < 64) {
                    self.f_put_973_1(&s_5_10018, x_8_10027, (y_10_10039 as f64), (if (((y_10_10039 - 54) as f64) < (2.4 + (q_6_10074 * 2.2))) { 4 } else { (if (((y_10_10039 - 54) as f64) < (5.4 + (3.0 * self.f_n1_949_0(((x_8_10027 as f64) / 9.0), 25)))) { 5 } else { 44 }) }));
                    y_10_10039 = y_10_10039 + 1;
                }
                if (self.f_hsh_938_1(((x_8_10027 as f64) * 1.7)) > 0.93) {
                    self.f_put_973_1(&s_5_10018, x_8_10027, ((55 + (x_8_10027 % 3)) as f64), (if ((x_8_10027 % 2) != 0) { 35 } else { 36 }));
                }
            }
            x_8_10027 = x_8_10027 + 1;
        }
        i_9_10051 = 0;;
        'l22: while (i_9_10051 < 4) {
            x_9_10028 = vg(&([384.0, 499.0, 866.0, 977.0]), i_9_10051);;
            e_5_10068 = (if ((i32i(i_9_10051) & i32i(1)) != 0) { 1 } else { (-1) });;
            j_10_10062 = 0;;
            'l23: while (j_10_10062 < 12) {
                y_11_10040 = (54 + j_10_10062);;
                'l24: while (y_11_10040 < 64) {
                    if ((if ((i32i(i_9_10051) & i32i(1)) != 0) { ((j_10_10062 < 10) as i64) } else { 1 }) != 0) {
                        self.f_put_973_1(&s_5_10018, (i32f((x_9_10028 - (((e_5_10068 * j_10_10062) as f64) * 0.8))) | i32i(0)), (y_11_10040 as f64), (if (y_11_10040 == (54 + j_10_10062)) { 6 } else { 3 }));
                    }
                    y_11_10040 = y_11_10040 + 1;
                }
                j_10_10062 = j_10_10062 + 1;
            }
            i_9_10051 = i_9_10051 + 1;
        }
        s_6_10019 = { let a_ = self.f_strip_972(480, 55, 64); self.g_L6_6458.set(a_.clone()); a_ };;
        i_10_10052 = 0;;
        'l25: while (i_10_10052 < 480) {
            q_7_10075 = ((m::max(0.0, (self.f_n1_949_0(((i_10_10052 as f64) / 19.0), 95) - 0.42)) * 1.7) * (0.55 + (0.9 * self.f_n1_949_0(((i_10_10052 as f64) / 2.3), 96))));;
            y_12_10041 = i64f(m::round((8.4 * q_7_10075)));;
            j_11_10063 = 0;;
            'l26: while (j_11_10063 < y_12_10041) {
                self.f_put_973_1(&s_6_10019, i_10_10052, ((63 - j_11_10063) as f64), (if ((j_11_10063 == (y_12_10041 - 1)) && (self.f_n1_949_0(((i_10_10052 as f64) / 3.0), 97) > 0.4)) { 5 } else { 44 }));
                j_11_10063 = j_11_10063 + 1;
            }
            i_10_10052 = i_10_10052 + 1;
        }
        self.g_TUN_6459.set(R::new(S14 { o_: Cell::new(268.0), w_: Cell::new(104.0) }));;
        s_7_10020 = { let a_ = self.f_strip_972(104, 0, 64); self.g_L5_6457.set(a_.clone()); a_ };;
        self.f_cliff_976(&s_7_10020, &Arr::<[f64; 2]>::of(vec![[0.0, 54.0], [2.0, 36.0], [6.0, 22.0], [14.0, 13.0], [28.0, 8.0], [46.0, 6.0], [64.0, 9.0], [82.0, 14.0], [94.0, 23.0], [100.0, 36.0], [103.0, 54.0]]), 64, 101, 3, f64::NAN);
        y_13_10042 = 24;;
        'l27: while (y_13_10042 < 54) {
            x_10_10029 = 0;;
            'l28: while (x_10_10029 < 104) {
                i_11_10053 = 0;;
                'l29: while (i_11_10053 < 3) {
                    q_8_10076 = ((x_10_10029 as f64) - vg(&([21.0, 52.0, 83.0]), i_11_10053));;
                    e_6_10069 = (11.6 + (0.8 * self.f_n1_949_0(((y_13_10042 as f64) / 4.0), (i_11_10053 + 40))));;
                    j_12_10064 = (if (y_13_10042 > 36) { (m::abs(q_8_10076) / e_6_10069) } else { m::sqrt((((q_8_10076 * q_8_10076) / (e_6_10069 * e_6_10069)) + m::sq((((36 - y_13_10042) as f64) / 11.0)))) });;
                    if (j_12_10064 < 1.0) {
                        self.f_put_973_1(&s_7_10020, x_10_10029, (y_13_10042 as f64), (if ((j_12_10064 > 0.84) && (q_8_10076 > 0.0)) { 37 } else { 0 }));
                    }
                    i_11_10053 = i_11_10053 + 1;
                }
                x_10_10029 = x_10_10029 + 1;
            }
            y_13_10042 = y_13_10042 + 1;
        }
        y_14_10043 = 54;;
        'l30: while (y_14_10043 < 64) {
            x_11_10030 = 0;;
            'l31: while (x_11_10030 < 104) {
                self.f_put_973_1(&s_7_10020, x_11_10030, (y_14_10043 as f64), self.f_got_974_0(&self.g_L4_6456.get(), (200 + x_11_10030), (y_14_10043 as f64)));
                x_11_10030 = x_11_10030 + 1;
            }
            y_14_10043 = y_14_10043 + 1;
        }
        self.f_edges_977(&s_7_10020);
        self.g_FEET_6460.set(Arr::<[f64; 4]>::of(vec![[18.0, 108.0, 38.0, 9.0], [160.0, 21.0, 39.0, 14.0], [184.0, 29.0, 41.0, 11.0], [219.0, 12.0, 40.0, 7.0], [262.0, 150.0, 40.0, 0.0], [432.0, 25.0, 40.0, 13.0], [484.0, 16.0, 40.0, 12.0], [532.0, 48.0, 39.0, 8.0]]));;
        self.g_FALL_6461.set(Arr::<[f64; 4]>::of(vec![[1.0, 29.0, 19.0, 38.0], [1.0, 78.0, 24.0, 38.0], [1.0, 195.0, 23.0, 41.0], [1.0, 444.0, 18.0, 40.0], [1.0, 360.0, 25.0, 38.0], [2.0, 712.0, 22.0, 44.0], [2.0, 738.0, 19.0, 44.0], [2.0, 774.0, 23.0, 44.0], [2.0, 60.0, 29.0, 44.0], [2.0, 132.0, 30.0, 44.0]]));;
    }

    fn f_fresh_1027(&self, pg_7209: Sym, hr_7210: f64) -> R<S7> {
        let mut s_7211: R<S7> = <R<S7>>::u();
        let mut i_7212: i64 = 0;
        let mut n_7213: Sym = Sym(0);
        let mut i_2_10280: i64 = 0;
        let mut i_3_10281: i64 = 0;
        s_7211 = { let t0: R<S15> = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t1: R<S16> = R::new(S16 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); let t3: Sym = pg_7209; let t4: f64 = 99.0; let t5: f64 = ((vgf(&self.g_OPEN_6382.dg(pg_7209), hr_7210) + 3000000.0) + 0.001); let t6: f64 = 1e-9; let t7: f64 = (self.g_SC_6380.dg(pg_7209).v_.get() + 1e-9); let t8: f64 = 1e-9; let t9: f64 = 0.0; let t10: f64 = 0.0; let t11: f64 = 20.0; let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: NMap<f64> = <NMap<f64>>::of(); let t16: f64 = 0.0; let t17: f64 = 1e-9; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 2.5; let t21: f64 = 1e-9; let t22: f64 = 0.0; let t23: f64 = 60.0; let t24: Arr<f64> = Arr::<f64>::of(vec![22.01, (-39.99)]); let t25: Arr<f64> = Arr::<f64>::of(vec![0.01, 0.01, 0.01]); let t26: f64 = (-80.01); let t27: Arr<f64> = (if (pg_7209 == Sym(138)) { Arr::<f64>::of(vec![14.01, 52.01, (-14.01)]) } else { Arr::<f64>::of(vec![140.01, 140.01, 140.01]) }); let t28: Arr<R<S19>> = Arr::<R<S19>>::of(vec![]); let t29: f64 = 1e-9; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: f64 = 0.0; let t42: f64 = 0.0; let t43: f64 = 1e-9; R::new(S7 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t26), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43)], x: Default::default(), w_: JC::new(t0), pr_: JC::new(t1), h_: JC::new(t2), pg_: Cell::new(t3), m_: JC::new(t15), bo_: JC::new(t24), gu_: JC::new(t25), sl_: JC::new(t27), bu_: JC::new(t28), sfr_: JC::new(<R<S20>>::u()) }) };
        i_7212 = 0;;
        'l1: while (i_7212 < 12) {
            { let t44 = s_7211.w_.get(); let t45 = self.g_PN_6381.get(i_7212); let t46 = { let t47 = s_7211.pr_.get(); let t48 = self.g_PN_6381.get(i_7212); let t49 = ((if (self.g_PN_6381.get(i_7212) == pg_7209) { 1 } else { 0 }) as f64); t47.ds(t48, t49); t49 }; t44.ds(t45, t46); };
            i_7212 = i_7212 + 1;
        }
        s_7211.h_.r().setf(hr_7210, 1.0);;
        let t50 = self.g_CLOUD_6426.clone();
        'l2: for k_ in t50.ord.keys(&[Sym(139), Sym(140), Sym(137), Sym(141)]) {
            let on_ = match k_ { _ => t50.dg(k_).some() };
            if !on_ { continue; }
            n_7213 = k_;
                { let t51 = s_7211.m_.get(); let t52 = n_7213; let t53 = (if (self.st.replace(n_7213, "2", "") == pg_7209) { self.g_CLOUD_6426.dg(n_7213).x_.get() } else { 132.0 }); t51.set((t52.0 as f64), t53); };
        }
        i_2_10280 = 0;;
        'l3: while (i_2_10280 < 3) {
            let _ = s_7211.bu_.r().push(R::new(S19 { a_: Cell::new(9.01), x_: Cell::new(0.01), h_: Cell::new(20.01), n_: Cell::new((i_2_10280 as f64)), far_: Cell::new(0.0) }));
            i_2_10280 = i_2_10280 + 1;
        }
        if ((pg_7209 == Sym(138)) || (pg_7209 == Sym(142))) {
            s_7211.d[3].set(0.0);;
        }
        if (pg_7209 == Sym(143)) {
            s_7211.d[19].set(6.01);;
        }
        if (re_test("cloudy|rain|downpour|sleet|snow|lightning", &self.st.str(pg_7209)) || ((pg_7209 == Sym(136)) && (hr_7210 == 2.0))) {
            s_7211.bo_.set(Arr::<f64>::of(vec![-60.0, 30.01]));;
        }
        if re_test("storm|hail|fog", &self.st.str(pg_7209)) {
            s_7211.bo_.set(Arr::<f64>::of(vec![-60.0, -60.0]));;
        }
        i_3_10281 = 0;;
        'l4: while (i_3_10281 < 3) {
            s_7211.gu_.r().set(i_3_10281, (if ((hr_7210 == 0.0) && re_test("clear|windy|partly|cloudy", &self.st.str(pg_7209))) { self.g_GUL_6436.at(i_3_10281)[0] } else { (((-30) - (i_3_10281 * 7)) as f64) }));;
            i_3_10281 = i_3_10281 + 1;
        }
        return s_7211.clone();
    }

    fn f_clamp_936_0(&self, v_6516: f64, a_6517: i64, b_6518: i64) -> f64 {
        return (if (v_6516 < (a_6517 as f64)) { (a_6517 as f64) } else { (if (v_6516 > (b_6518 as f64)) { (b_6518 as f64) } else { v_6516 }) });
    }

    fn f_clamp_936_1(&self, v_6516: f64, a_6517: f64, b_6518: f64) -> f64 {
        return (if (v_6516 < a_6517) { a_6517 } else { (if (v_6516 > b_6518) { b_6518 } else { v_6516 }) });
    }

    fn f_sm_948(&self, q_6592: f64) -> f64 {
        let mut q_2_9891: f64 = f64::NAN;
        q_2_9891 = self.f_clamp_936_1(q_6592, 0.0, 1.0);;
        return ((q_2_9891 * q_2_9891) * (3.0 - (2.0 * q_2_9891)));
    }

    fn f_go_1028_0(&self, k_7214: Sym, to_7215: f64, up_7216: i64, dn_7217: i64, dly_7218: i64, first_7219: bool) -> f64 {
        if first_7219 {
            self.g_S_6386.r().ds(k_7214, to_7215);;
        } else {
            if (self.g_S_6386.r().dg(k_7214) < to_7215) {
                if (self.g_S_6386.r().d[0].get() > (dly_7218 as f64)) {
                    self.g_S_6386.r().ds(k_7214, m::min(to_7215, (self.g_S_6386.r().dg(k_7214) + (self.g_dt_6388.get() / (up_7216 as f64)))));;
                }
            } else {
                self.g_S_6386.r().ds(k_7214, m::max(to_7215, (self.g_S_6386.r().dg(k_7214) - (self.g_dt_6388.get() / (dn_7217 as f64)))));;
            }
        }
        return self.g_S_6386.r().dg(k_7214);
    }

    fn f_go_1028_1(&self, k_7214: Sym, to_7215: f64, up_7216: i64, dn_7217: i64, dly_7218: f64, first_7219: bool) -> f64 {
        if first_7219 {
            self.g_S_6386.r().ds(k_7214, to_7215);;
        } else {
            if (self.g_S_6386.r().dg(k_7214) < to_7215) {
                if (self.g_S_6386.r().d[0].get() > dly_7218) {
                    self.g_S_6386.r().ds(k_7214, m::min(to_7215, (self.g_S_6386.r().dg(k_7214) + (self.g_dt_6388.get() / (up_7216 as f64)))));;
                }
            } else {
                self.g_S_6386.r().ds(k_7214, m::max(to_7215, (self.g_S_6386.r().dg(k_7214) - (self.g_dt_6388.get() / (dn_7217 as f64)))));;
            }
        }
        return self.g_S_6386.r().dg(k_7214);
    }

    fn f_mixw_952(&self, f_6610: u16) -> f64 {
        let mut r_6611: f64 = f64::NAN;
        let mut i_6612: i64 = 0;
        let mut v_6613: f64 = f64::NAN;
        r_6611 = 0.0;
        i_6612 = 0;;
        'l1: while (i_6612 < 12) {
            if tr({ let a_ = self.g_w1_6389.r().dg(self.g_PN_6381.get(i_6612)); v_6613 = a_; a_ }) {
                r_6611 = (r_6611 + (self.call3(f_6610, &(self.g_SC_6380.dg(self.g_PN_6381.get(i_6612)))) * v_6613));;
            }
            i_6612 = i_6612 + 1;
        }
        return r_6611;
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mixc_953(&self, f_6614: &FnV<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>> + '_>) -> Arr<f64> {
        let mut r_6615: f64 = f64::NAN;
        let mut g_6616: f64 = f64::NAN;
        let mut b_6617: f64 = f64::NAN;
        let mut i_6618: i64 = 0;
        let mut j_6619: i64 = 0;
        let mut v_6620: f64 = f64::NAN;
        let mut e_6621: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6622: f64 = f64::NAN;
        let mut hw_6623: [f64; 3] = <[f64; 3]>::u();
        let mut c_6624: Arr<f64> = <Arr<f64>>::u();
        r_6615 = 0.0;
        g_6616 = 0.0;
        b_6617 = 0.0;
        hw_6623 = [self.g_D_6383.get(), self.g_U_6384.get(), self.g_N_6385.get()];
        i_6618 = 0;;
        'l1: while (i_6618 < 12) {
            if tr({ let a_ = self.g_w1_6389.r().dg(self.g_PN_6381.get(i_6618)); v_6620 = a_; a_ }) {
                e_6621 = (f_6614.f())(self, &(self.g_SC_6380.dg(self.g_PN_6381.get(i_6618))));;
                j_6619 = 0;;
                'l2: while (j_6619 < 3) {
                    if tr({ let a_ = (vg(&hw_6623, j_6619) * v_6620); q_6622 = a_; a_ }) {
                        c_6624 = self.f_C_1(&e_6621.get(j_6619));
                        r_6615 = (r_6615 + (c_6624.get(0) * q_6622));;
                        g_6616 = (g_6616 + (c_6624.get(1) * q_6622));;
                        b_6617 = (b_6617 + (c_6624.get(2) * q_6622));;
                    }
                    j_6619 = j_6619 + 1;
                }
            }
            i_6618 = i_6618 + 1;
        }
        return Arr::<f64>::of(vec![r_6615, g_6616, b_6617]);
    }

    fn f_mix_939(&self, a_6523: &Arr<f64>, b_6524: &Arr<f64>, t_6525: f64) -> Arr<f64> {
        let mut a_6523 = a_6523.clone();
        let mut b_6524 = b_6524.clone();
        return Arr::<f64>::of(vec![((i32f(((a_6523.get(0) + ((b_6524.get(0) - a_6523.get(0)) * t_6525)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6523.get(1) + ((b_6524.get(1) - a_6523.get(1)) * t_6525)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_6523.get(2) + ((b_6524.get(2) - a_6523.get(2)) * t_6525)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_idn_589(&self, s_3733: Sym) -> f64 {
        let mut i_3734: i64 = 0;
        let mut h_3735: f64 = f64::NAN;
        h_3735 = 7.0;
        i_3734 = 0;;
        'l1: while (i_3734 < self.st.len(s_3733)) {
            h_3735 = (((h_3735 * 31.0) + self.st.code_at(s_3733, (i_3734 as f64))) % 9973.0);;
            i_3734 = i_3734 + 1;
        }
        return h_3735;
    }

    fn f_make_595(&self, c_3777: &R<S24>) -> R<S20> {
        let mut f_3778: R<S20> = <R<S20>>::u();
        f_3778 = R::new(S20 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(162)) { 1.0 } else { (if (c_3777.size_.get() == Sym(163)) { 0.66 } else { (if (c_3777.size_.get() == Sym(160)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_cl_590_0(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_hs_588_0(&self, a_3730: f64, b_3731: i64) -> f64 {
        let mut n_3732: f64 = f64::NAN;
        n_3732 = (m::sin((((a_3730 * 127.1) + ((b_3731 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3732 - (i64f(m::floor(n_3732)) as f64));
    }

    fn f_deal_597(&self, b_3791: i64, K_3783: i64, id_3779: f64) -> Arr<f64> {
        let mut i_3792: i64 = 0;
        let mut j_3793: i64 = 0;
        let mut v_3794: f64 = f64::NAN;
        let mut o_3795: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8534: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8534 = (K_3783 - 1);;
        'l2: while (i_2_8534 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8534) * ((i_2_8534 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8534);;
            o_3795.set(i_2_8534, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8534 = i_2_8534 - 1;
        }
        return o_3795.clone();
    }

    fn f_hs_588_1(&self, a_3730: f64, b_3731: f64) -> f64 {
        let mut n_3732: f64 = f64::NAN;
        n_3732 = (m::sin((((a_3730 * 127.1) + (b_3731 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3732 - (i64f(m::floor(n_3732)) as f64));
    }

    fn f_pick_596(&self, id_3779: f64, n_3780: f64, only_3781: Sym) -> f64 {
        let mut L_3782: Sym = Sym(0);
        let mut K_3783: i64 = 0;
        let mut b_3784: i64 = 0;
        let mut i_3785: i64 = 0;
        let mut o_3786: Arr<f64> = <Arr<f64>>::u();
        let mut p_3787: f64 = f64::NAN;
        let mut v_3788: Sym = Sym(0);
        let mut V_3789: Arr<f64> = <Arr<f64>>::u();
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(164) } };
        K_3783 = self.st.len(L_3782);
        b_3784 = i64f(m::floor((n_3780 / (K_3783 as f64))));
        V_3789 = Arr::<f64>::of(vec![]);
        o_3786 = (if (K_3783 == 2) { Arr::<f64>::of(vec![(id_3779 % 2.0), (1.0 - (id_3779 % 2.0))]) } else { self.f_deal_597(b_3784, K_3783, id_3779) });;
        if ((K_3783 > 2) && (b_3784 > 0)) {
            p_3787 = (self.f_deal_597((b_3784 - 1), K_3783, id_3779)).get((K_3783 - 1));;
            if same(o_3786.get(0), p_3787) {
                o_3786.set(0, o_3786.get(1));;
                o_3786.set(1, p_3787);;
            }
        }
        v_3788 = self.st.char_at(L_3782, o_3786.getf((n_3780 - ((b_3784 * K_3783) as f64))));;
        i_3785 = 0;;
        'l1: while (i_3785 < 11) {
            if (self.st.char_at(self.g_DATA_3697.at(i_3785).n_.get(), 0.0) == v_3788) {
                let _ = V_3789.push((i_3785 as f64));
            }
            i_3785 = i_3785 + 1;
        }
        return V_3789.clone().getf((((b_3784 + i64f(m::floor((self.f_hs_588_1(id_3779, self.st.code_at(v_3788, 0.0)) * (V_3789.len() as f64))))) as f64) % (V_3789.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3736: f64, a_3737: i64, b_3738: i64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > (b_3738 as f64)) { (b_3738 as f64) } else { v_3736 }) });
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: f64, b_3738: i64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > (b_3738 as f64)) { (b_3738 as f64) } else { v_3736 }) });
    }

    fn f_nz_591(&self, x_3739: f64, y_3740: f64) -> f64 {
        let l_g_NZ_3703 = self.g_NZ_3703.sl();
        let mut i_3741: i64 = 0;
        let mut j_3742: i64 = 0;
        let mut f_3743: f64 = f64::NAN;
        let mut g_3744: f64 = f64::NAN;
        let mut a_3745: i64 = 0;
        let mut b_3746: i64 = 0;
        let mut j_2_8518: i64 = 0;
        let mut f_2_8519: f64 = f64::NAN;
        let mut g_2_8520: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8519 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8520 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8518 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8519)) + (l_g_NZ_3703.get((a_3745 + j_2_8518)) * f_2_8519)) * (1.0 - g_2_8520)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8519)) + (l_g_NZ_3703.get((b_3746 + j_2_8518)) * f_2_8519)) * g_2_8520));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S20>) {
        let mut k_3797: R<S4> = <R<S4>>::u();
        let mut M_3798: R<S3> = <R<S3>>::u();
        let mut v1_3799: f64 = f64::NAN;
        let mut v2_3800: f64 = f64::NAN;
        let mut v3_3801: f64 = f64::NAN;
        let mut u_3802: f64 = f64::NAN;
        let mut sx_3803: f64 = f64::NAN;
        let mut sy_3804: f64 = f64::NAN;
        let mut w_3805: i64 = 0;
        let mut h_3806: i64 = 0;
        let mut s_3807: i64 = 0;
        let mut fl_3808: bool = false;
        let mut x_3809: i64 = 0;
        let mut y_3810: i64 = 0;
        let mut i_3811: i64 = 0;
        let mut j_3812: i64 = 0;
        let mut a_3813: f64 = f64::NAN;
        let mut b_3814: f64 = f64::NAN;
        let mut c_3815: f64 = f64::NAN;
        let mut d_3816: f64 = f64::NAN;
        let mut e_3817: f64 = f64::NAN;
        let mut g_3818: i64 = 0;
        let mut p_3819: f64 = f64::NAN;
        let mut q_3820: f64 = f64::NAN;
        let mut A_3821: Ta<f32> = <Ta<f32>>::u();
        let mut H_3822: Ta<f32> = <Ta<f32>>::u();
        let mut U_3823: Ta<f32> = <Ta<f32>>::u();
        let mut m_3824: R<S25> = <R<S25>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8537: i64 = 0;
        let mut y_3_8538: i64 = 0;
        let mut y_4_8539: i64 = 0;
        let mut y_5_8540: i64 = 0;
        let mut y_6_8541: i64 = 0;
        let mut x_3_8543: i64 = 0;
        let mut x_4_8544: i64 = 0;
        let mut x_5_8545: i64 = 0;
        let mut d_3_8547: f64 = f64::NAN;
        let mut c_3_8549: i64 = 0;
        let mut c_4_8550: i64 = 0;
        let mut c_5_8551: i64 = 0;
        let mut b_3_8553: f64 = f64::NAN;
        let mut a_3_8555: f64 = f64::NAN;
        let mut a_4_8556: f64 = f64::NAN;
        let mut i_3_8558: i64 = 0;
        let mut i_4_8559: i64 = 0;
        let mut i_5_8560: i64 = 0;
        let mut p_3_8562: i64 = 0;
        let mut p_4_8563: f64 = f64::NAN;
        let mut j_3_8565: i64 = 0;
        let mut j_4_8566: i64 = 0;
        let mut q_3_8568: i64 = 0;
        let mut q_4_8569: f64 = f64::NAN;
        let mut g_3_8571: i64 = 0;
        let mut g_4_8572: f64 = f64::NAN;
        let mut g_5_8573: f64 = f64::NAN;
        let mut g_6_8574: f64 = f64::NAN;
        let mut g_7_8575: f64 = f64::NAN;
        let mut g_8_8576: f64 = f64::NAN;
        let mut e_3_8578: f64 = f64::NAN;
        let mut e_4_8579: R<S26> = <R<S26>>::u();
        let mut hi_3_8582: f64 = f64::NAN;
        let mut lo_3_8584: f64 = f64::NAN;
        k_3797 = self.g_DATA_3697.getf(f_3796.kind_.get());
        M_3798 = self.f_open_592(f_3796.kind_.get());
        v1_3799 = self.f_hs_588_0((f_3796.id_.get() + (f_3796.storm_.get() * 3.0)), 1);
        v2_3800 = self.f_hs_588_0((f_3796.id_.get() + (f_3796.storm_.get() * 3.0)), 2);
        v3_3801 = self.f_hs_588_0((f_3796.id_.get() + (f_3796.storm_.get() * 3.0)), 4);
        sx_3803 = ((if tr(k_3797.c_.get()) { f_3796.sx_.get() } else { f_3796.sa_.get() }) * (1.0 + (0.07 * v1_3799)));
        sy_3804 = (f_3796.sy_.get() * (0.95 + (0.07 * v2_3800)));
        w_3805 = i64f(m::ceil((148.0 * sx_3803)));
        h_3806 = i64f(m::ceil((40.0 * sy_3804)));
        s_3807 = (w_3805 + 2);
        fl_3808 = (f_3796.light_.get() > 0.0);
        A_3821 = Ta::<f32>::new(((s_3807 * (h_3806 + 2)) as f64));
        H_3822 = Ta::<f32>::new(((s_3807 * (h_3806 + 2)) as f64));
        U_3823 = Ta::<f32>::new(((s_3807 * (h_3806 + 2)) as f64));
        cw_3825 = (f_3796.x1_.get() - f_3796.x0_.get());
        y_3810 = 0;;
        'l1: while (y_3810 < h_3806) {
            x_3809 = 0;;
            'l2: while (x_3809 < w_3805) {
                a_3813 = { let a_ = { let a_ = { let a_ = 0.0; d_3816 = a_; a_ }; c_3815 = a_; a_ }; b_3814 = a_; a_ };;
                i_3811 = i64f(m::floor(((y_3810 as f64) / sy_3804)));;
                'l3: loop {
                    p_3819 = (m::min(((i_3811 + 1) as f64), (((y_3810 + 1) as f64) / sy_3804)) - m::max((i_3811 as f64), ((y_3810 as f64) / sy_3804)));;
                    if ((i_3811 < 40) && (p_3819 > 0.0)) {
                        j_3812 = i64f(m::floor(((x_3809 as f64) / sx_3803)));;
                        'l4: loop {
                            q_3820 = (m::min(((j_3812 + 1) as f64), (((x_3809 + 1) as f64) / sx_3803)) - m::max((j_3812 as f64), ((x_3809 as f64) / sx_3803)));;
                            if ((j_3812 < 148) && (q_3820 > 0.0)) {
                                g_3818 = ((i_3811 * 148) + (if fl_3808 { ((148 - 1) - j_3812) } else { j_3812 }));;
                                e_3817 = (((p_3819 * q_3820) * (M_3798.A_.r().geti(g_3818) as f64)) / 3.0);;
                                a_3813 = (a_3813 + e_3817);;
                                b_3814 = (b_3814 + (e_3817 * (M_3798.H_.r().geti(g_3818) as f64)));;
                                c_3815 = (c_3815 + (e_3817 * (M_3798.U_.r().geti(g_3818) as f64)));;
                                d_3816 = (d_3816 + (p_3819 * q_3820));;
                            }
                            j_3812 = j_3812 + 1;
                            if !(((j_3812 as f64) < (((x_3809 + 1) as f64) / sx_3803))) { break; }
                        }
                    }
                    i_3811 = i_3811 + 1;
                    if !(((i_3811 as f64) < (((y_3810 + 1) as f64) / sy_3804))) { break; }
                }
                g_3_8571 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8571, (a_3813 / d_3816));;
                    H_3822.set(g_3_8571, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8571, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8578 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8578 > 1.01) {
            i_3_8558 = 0;;
            'l5: while (i_3_8558 < A_3821.len()) {
                { let t0 = i_3_8558; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8558) - 0.45) * e_3_8578)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8558; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8558) - 0.4) * e_3_8578)), 0, 1); U_3823.set(t2, t3); };
                i_3_8558 = i_3_8558 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S25 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8543 = 0;;
        'l6: while (x_3_8543 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8543; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8543; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8537 = 0;;
            'l7: while (y_2_8537 < h_3806) {
                if (A_3821.get(((((y_2_8537 + 1) * s_3807) + x_3_8543) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8543) < 0) {
                        m_3824.ty_.r().seti(x_3_8543, y_2_8537);;
                    }
                    m_3824.by_.r().seti(x_3_8543, y_2_8537);;
                }
                y_2_8537 = y_2_8537 + 1;
            }
            x_3_8543 = x_3_8543 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8559 = 0;;
        'l8: while (i_4_8559 < 2) {
            c_3_8549 = 0;; y_3_8538 = 1;;
            'l9: while (y_3_8538 <= h_3806) {
                if (A_3821.get(((y_3_8538 * s_3807) + (if (i_4_8559 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8549 = c_3_8549 + 1;
                }
                y_3_8538 = y_3_8538 + 1;
            }
            q_3_8568 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8559; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8549 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8549 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8579 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8568 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8568 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8568 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8568 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8579.clone());
            d_3_8547 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8559 * 40) as f64));;
            x_4_8544 = 0;;
            'l10: while (x_4_8544 < q_3_8568) {
                u_3802 = (((x_4_8544 as f64) + 0.5) / (q_3_8568 as f64));;
                j_3_8565 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8544 as f64) * 1.35)))));;
                if (i_4_8559 != 0) {
                    j_3_8565 = ((w_3805 - 1) - j_3_8565);;
                }
                g_4_8572 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8555 = self.f_cl_590_2((m::pow(g_4_8572, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8544 as f64) * 0.17) / sx_3803) + d_3_8547), 3.0) * 2.0) + self.f_nz_591(((((x_4_8544 as f64) * 0.45) / sx_3803) + d_3_8547), 9.0))))), 0.05, 1);;
                a_4_8556 = (1.0 - ((1.0 - a_3_8555) * m::min(1.0, ((x_4_8544 as f64) / 3.0))));;
                b_3_8553 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8544 as f64) * 0.09) / sx_3803) + d_3_8547), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8539 = (h_3806 - 1);;
                'l11: while (y_4_8539 >= 0) {
                    if (A_3821.get(((((y_4_8539 + 1) * s_3807) + j_3_8565) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8539 as f64);;
                        }
                        lo_3826 = (y_4_8539 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8539 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8539 = y_4_8539 - 1;
                }
                if ((x_4_8544 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8544 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8579.m_.r().set(x_4_8544, (0.85 * m::min(1.0, (((x_4_8544 + 1) as f64) / 4.0))));;
                y_5_8540 = 0;;
                'l12: while (y_5_8540 < h_3806) {
                    'c12: {
                        g_5_8573 = (b_3_8553 + ((((y_5_8540 as f64) + 0.5) - b_3_8553) / (if ((y_5_8540 as f64) < b_3_8553) { a_4_8556 } else { (0.2 + (0.8 * a_4_8556)) })));;
                        p_3_8562 = i64f(m::floor(g_5_8573));;
                        if (((p_3_8562 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8562 > (-5))) {
                            p_3_8562 = 0;;
                        }
                        c_4_8550 = ((y_5_8540 * q_3_8568) + x_4_8544);;
                        if ((p_3_8562 < 0) || (p_3_8562 >= h_3806)) {
                            e_4_8579.k_.r().seti(c_4_8550, 0);;
                            break 'c12;
                        }
                        e_4_8579.p_.r().seti(c_4_8550, ((p_3_8562 * w_3805) + j_3_8565));;
                        g_6_8574 = ((0.5 + (self.f_nz_591((((((x_4_8544 as f64) * 0.1) / sx_3803) + ((y_5_8540 as f64) * 0.05)) + d_3_8547), ((((y_5_8540 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8544 as f64) * 0.31) / sx_3803) + d_3_8547), ((((y_5_8540 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8579.k_.get(); let t15 = c_4_8550; let t16 = self.f_cl_590_1((((g_6_8574 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8562 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8579.k_.get(); let t18 = c_4_8550; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8544 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8575 = self.f_cl_590_1((((p_3_8562 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8579.v_.get(); let t22 = c_4_8550; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8575)) + (0.4 * self.f_nz_591(((((x_4_8544 as f64) * 0.13) / sx_3803) + d_3_8547), ((((y_5_8540 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8559 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8540 = y_5_8540 + 1;
                }
                x_4_8544 = x_4_8544 + 1;
            }
            i_4_8559 = i_4_8559 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8560 = 0;;
        'l13: while (i_5_8560 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8560)) {
                y_6_8541 = 0;;
                'l14: while (y_6_8541 < h_3806) {
                    'c14: {
                        x_5_8545 = 0;;
                        'l15: while ((x_5_8545 < w_3805) && (A_3821.get((((y_6_8541 + 1) * s_3807) + (if (i_5_8560 != 0) { (w_3805 - x_5_8545) } else { (x_5_8545 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8541 * w_3805) + (if (i_5_8560 != 0) { ((w_3805 - 1) - x_5_8545) } else { x_5_8545 })), 1);;
                            x_5_8545 = x_5_8545 + 1;
                        }
                        if (x_5_8545 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8566 = 0;;
                        'l16: while ((j_4_8566 < 26) && ((x_5_8545 + j_4_8566) < w_3805)) {
                            c_5_8551 = (if (i_5_8560 != 0) { (((w_3805 - 1) - x_5_8545) - j_4_8566) } else { (x_5_8545 + j_4_8566) });;
                            g_8_8576 = ((0.45 + (self.f_nz_591(((((c_5_8551 as f64) * 0.09) / sx_3803) + ((i_5_8560 * 40) as f64)), ((((y_6_8541 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8551 as f64) * 0.3) / sx_3803), ((((y_6_8541 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8541 * w_3805) + c_5_8551); let t26 = m::max(m_3824.F_.r().get(((y_6_8541 * w_3805) + c_5_8551)), (1.0 - self.f_cl_590_1((((j_4_8566 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8576, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8541 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8551 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8541 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8566 = j_4_8566 + 1;
                        }
                    }
                    y_6_8541 = y_6_8541 + 1;
                }
            }
            i_5_8560 = i_5_8560 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8563 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8569 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8563) + (((v3_3801 - 0.5) * q_4_8569) * 0.4)));;
        lo_3_8584 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8582 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8584 = { let a_ = f_3796.rest_.get(); hi_3_8582 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8584, hi_3_8582))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S20>, w_3831: f64, t_3832: f64) -> R<S20> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S25> = <R<S25>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8585: f64 = f64::NAN;
        let mut p_2_8586: i64 = 0;
        let mut p_3_8587: f64 = f64::NAN;
        let mut p_4_8588: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8589: i64 = 0;
        let mut a_3_8590: f64 = f64::NAN;
        let mut u_2_8591: f64 = f64::NAN;
        let mut u_3_8592: f64 = f64::NAN;
        let mut u_4_8593: f64 = f64::NAN;
        let mut i_3_8595: i64 = 0;
        let mut k_3_8597: f64 = f64::NAN;
        let mut k_4_8598: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8585 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8585 < 0.004) {
                f_3830.born_.set(1.0);;
                return f_3830.clone();
            }
            f_3830.on_.set(1.0);;
            {  let t3 = f_3830.storm_.get(); let n_ = t3 + 1.0; f_3830.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3830.id_.get(), f_3830.storm_.get(), f_3830.only_.get()); f_3830.kind_.set(t4); };
            f_3830.side_.set(1.0);;
            f_3830.clk_.set(1e-9);;
            f_3830.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3830.id_.get(), f_3830.storm_.get()) * 1.6)); f_3830.tb_.set(t5); };
            f_3830.ub_.set(9.01);;
            f_3830.bid_.set(-1.0);;
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8585) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8585);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8585);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8585 < 0.004)) {
            f_3830.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3830.bolt_.set(t7); t7 }; f_3830.flash_.set(t6); };
            return f_3830.clone();
        }
        f_3830.sl_.set(u_3834);;
        if (u_3834 == 0.0) {
            f_3830.side_.set(-1.0);;
        }
        n_3841 = (f_3830.from_.get() * f_3830.side_.get());;
        f_3830.X_.set(((f_3830.rest_.get() + (if (n_3841 < 0.0) { ((-u_3834) * ((((f_3830.rest_.get() + m_3838.w_.get()) + m_3838.L_.r().get(1)) - f_3830.x0_.get()) + 1.0)) } else { (u_3834 * (((f_3830.x1_.get() - f_3830.rest_.get()) + m_3838.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3834) * 1.8) * m::sin(((t_3832 * 0.045) + f_3830.id_.get())))));;
        if ((w_2_8585 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8585 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8589 = 0;;
            'l1: while (a_2_8589 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8589 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8586 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8586 > 0) && ((p_2_8586 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8586) - m_3838.ty_.r().geti(p_2_8586)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8589 = a_2_8589 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8587 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8587) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8587) as f64)) + (((m_3838.by_.r().getif(p_3_8587) - m_3838.ty_.r().getif(p_3_8587)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8590 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8588 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8588 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8595 = 0;;
            'l2: while (i_3_8595 < p_4_8588.len()) {
                'c2: {
                    u_2_8591 = (f_3830.ub_.get() - p_4_8588.at(i_3_8595)[0]);;
                    if (u_2_8591 < 0.0) {
                        break 'c2;
                    }
                    u_3_8592 = ((if (u_2_8591 < 0.07) { (u_2_8591 / 0.07) } else { m::exp(((-(u_2_8591 - 0.07)) * 4.2)) }) * p_4_8588.at(i_3_8595)[1]);;
                    if (u_3_8592 >= a_3_8590) {
                        a_3_8590 = u_3_8592;;
                        {  let t16 = ((if (((i_3_8595 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8595) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8595 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8595 = i_3_8595 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8593 = ((f_3830.ub_.get() - p_4_8588.at(1)[0]) - 0.03);;
                k_3_8597 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8593 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8593 < k_3_8597) { 1.0 } else { m::exp(((-(u_4_8593 - k_3_8597)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8598 = (self.f_cl_590_1(((w_2_8585 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8590 < 0.02) { 1e-9 } else { (a_3_8590 * k_4_8598) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8598)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_weather_1029(&self, pg_7220: Sym, hr_7221: f64, first_7222: bool) {
        let mut i_7223: i64 = 0;
        let mut n_7224: Sym = Sym(0);
        let mut q_7225: f64 = f64::NAN;
        let mut sum_7226: f64 = f64::NAN;
        let mut sf_7228: R<S20> = <R<S20>>::u();
        let mut q_2_10283: f64 = f64::NAN;
        let mut q_3_10284: f64 = f64::NAN;
        let mut q_4_10285: f64 = f64::NAN;
        let mut q_5_10286: [f64; 3] = <[f64; 3]>::u();
        let mut q_6_10287: f64 = f64::NAN;
        let mut q_7_10288: f64 = f64::NAN;
        let mut q_8_10289: f64 = f64::NAN;
        let mut i_2_10290: i64 = 0;
        let mut i_3_10291: i64 = 0;
        let mut i_4_10292: i64 = 0;
        sum_7226 = 1e-9;
        if (self.g_S_6386.r().pg_.get() != pg_7220) {
            if ((((self.g_S_6386.r().pg_.get() == Sym(133)) || (self.g_S_6386.r().pg_.get() == Sym(144))) && (self.g_S_6386.r().d[0].get() > 6.0)) && ((pg_7220 == Sym(136)) || (pg_7220 == Sym(139)))) {
                self.g_S_6386.r().d[13].set(1.0);;
                self.g_S_6386.r().d[14].set(0.0);;
            } else {
                if ((pg_7220 != Sym(136)) && (pg_7220 != Sym(139))) {
                    self.g_S_6386.r().d[13].set(0.0);;
                }
            }
            self.g_S_6386.r().pg_.set(pg_7220);;
            self.g_S_6386.r().d[0].set(0.0);;
        }
        { let t0 = self.g_S_6386.get(); let t1 = t0.d[0].get(); let t2 = (t1 + self.g_dt_6388.get()); t0.d[0].set(t2);  };
        self.g_w1_6389.set(self.g_S_6386.r().w_.get());;
        self.g_pr_6390.set(self.g_S_6386.r().pr_.get());;
        q_7225 = (self.g_dt_6388.get() / 10.0);;
        i_7223 = 0;;
        'l1: while (i_7223 < 12) {
            n_7224 = self.g_PN_6381.get(i_7223);;
            self.g_w1_6389.r().ds(n_7224, (if (n_7224 == pg_7220) { m::min(1.0, (self.g_w1_6389.r().dg(n_7224) + q_7225)) } else { m::max(0.0, (self.g_w1_6389.r().dg(n_7224) - q_7225)) }));;
            sum_7226 = (sum_7226 + self.g_w1_6389.r().dg(n_7224));;
            self.g_pr_6390.r().ds(n_7224, (if (n_7224 == pg_7220) { (if (self.g_S_6386.r().d[0].get() > 3.2) { m::min(1.0, (self.g_pr_6390.r().dg(n_7224) + (self.g_dt_6388.get() / 8.0))) } else { self.g_pr_6390.r().dg(n_7224) }) } else { m::max(0.0, (self.g_pr_6390.r().dg(n_7224) - (self.g_dt_6388.get() / 6.0))) }));;
            i_7223 = i_7223 + 1;
        }
        i_2_10290 = 0;;
        'l2: while (i_2_10290 < 12) {
            { let t3 = self.g_w1_6389.get(); let t4 = self.g_PN_6381.get(i_2_10290); let t5 = t3.dg(t4); let t6 = (t5 / sum_7226); t3.ds(t4, t6);  };
            i_2_10290 = i_2_10290 + 1;
        }
        i_3_10291 = 0;;
        'l3: while (i_3_10291 < 3) {
            { let t7 = (self.g_S_6386.r().h_.get()); let t8 = i_3_10291; let t9 = self.f_clamp_936_0((self.g_S_6386.r().h_.r().get(i_3_10291) + ((if ((i_3_10291 as f64) == hr_7221) { self.g_dt_6388.get() } else { (-self.g_dt_6388.get()) }) / 9.0)), 0, 1); t7.set(t8, t9); };
            i_3_10291 = i_3_10291 + 1;
        }
        q_2_10283 = ((self.g_S_6386.r().h_.r().get(0) + self.g_S_6386.r().h_.r().get(1)) + self.g_S_6386.r().h_.r().get(2));;
        self.g_D_6383.set(self.f_sm_948((self.g_S_6386.r().h_.r().get(0) / q_2_10283)));;
        self.g_U_6384.set(self.f_sm_948((self.g_S_6386.r().h_.r().get(1) / q_2_10283)));;
        self.g_N_6385.set(self.f_sm_948((self.g_S_6386.r().h_.r().get(2) / q_2_10283)));;
        q_3_10284 = ((self.g_D_6383.get() + self.g_U_6384.get()) + self.g_N_6385.get());;
        self.g_D_6383.set((self.g_D_6383.get() / q_3_10284));;
        self.g_U_6384.set((self.g_U_6384.get() / q_3_10284));;
        self.g_N_6385.set((self.g_N_6385.get() / q_3_10284));;
        self.g_cv_6407.set(self.f_go_1028_0(Sym(145), ((if (pg_7220 == Sym(135)) { 1 } else { 0 }) as f64), 14, 13, 5, first_7222));;
        self.g_slu_6408.set(self.f_go_1028_0(Sym(146), ((if (pg_7220 == Sym(147)) { 1 } else { 0 }) as f64), 12, 12, 5, first_7222));;
        self.g_fld_6409.set(self.f_go_1028_0(Sym(148), (if (pg_7220 == Sym(144)) { 1.0 } else { (if (pg_7220 == Sym(134)) { 0.12 } else { 0.0 }) }), 14, 13, 4, first_7222));;
        self.g_wet_6410.set(self.f_go_1028_0(Sym(149), { let t10 = ({ let t11: f64 = 1.0; let t12: f64 = 1.0; let t13: f64 = 1.0; let t14: f64 = 0.6; let t15: f64 = 0.25; R::new(S23 { d: [Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15)], x: Default::default() }) }).dg(pg_7220); if tr(t10) { t10 } else { 0.0 } }, 10, 15, 4, first_7222));;
        let _ = self.f_go_1028_0(Sym(150), ((if (pg_7220 == Sym(142)) { 1 } else { 0 }) as f64), 10, 12, 5, first_7222);
        let _ = self.f_go_1028_0(Sym(151), ((if (pg_7220 == Sym(152)) { 1 } else { 0 }) as f64), 14, 12, 3, first_7222);
        let _ = self.f_go_1028_0(Sym(153), (if (pg_7220 == Sym(144)) { 1.0 } else { (if (pg_7220 == Sym(133)) { 0.45 } else { 0.0 }) }), 12, 12, 5, first_7222);
        let _ = self.f_go_1028_1(Sym(154), ((if re_test("rain|downpour|sleet|storm", &self.st.str(pg_7220)) { 1 } else { 0 }) as f64), 6, 9, 3.5, first_7222);
        let _ = self.f_go_1028_0(Sym(155), ((if (pg_7220 == Sym(134)) { 1 } else { 0 }) as f64), 6, 4, 9, first_7222);
        let _ = self.f_go_1028_0(Sym(156), ((if (pg_7220 == Sym(137)) { 1 } else { 0 }) as f64), 6, 5, 3, first_7222);
        let _ = self.f_go_1028_0(Sym(157), ((if (pg_7220 == Sym(142)) { 1 } else { 0 }) as f64), 26, 11, 6, first_7222);
        let _ = self.f_go_1028_0(Sym(158), ((if (pg_7220 == Sym(143)) { 1 } else { 0 }) as f64), 3, 3, 4, first_7222);
        q_4_10285 = self.f_clamp_936_0((((self.g_pr_6390.r().d[0].get() + self.g_pr_6390.r().d[1].get()) + self.g_pr_6390.r().d[2].get()) + self.g_pr_6390.r().d[3].get()), 0, 1);;
        if (q_4_10285 > 0.1) {
            self.g_S_6386.r().d[34].set(((self.g_S_6386.r().d[34].get() + (self.g_dt_6388.get() * ((2.6 + (0.8 * q_4_10285)) + (2.0 * self.g_pr_6390.r().d[1].get())))) % 6.283185307179586));;
        } else {
            if (self.g_S_6386.r().d[34].get() > 0.0) {
                self.g_S_6386.r().d[34].set((if ((self.g_S_6386.r().d[34].get() + (self.g_dt_6388.get() * 2.6)) >= 6.283185307179586) { 0.0 } else { (if (self.g_S_6386.r().d[34].get() > 0.01) { (self.g_S_6386.r().d[34].get() + (self.g_dt_6388.get() * 2.6)) } else { 0.0 }) }));;
            }
        }
        self.g_WD_6400.set(self.f_mixw_952(1030));;
        self.g_chop_6411.set(self.f_clamp_936_1(((self.g_WD_6400.get() - 0.38) * 1.45), 0.0, 1.0));;
        self.g_HZ_6396.set(self.f_mixw_952(1031));;
        self.g_SUN_6398.set(self.f_mixw_952(1032));;
        self.g_MOON_6399.set(self.f_mixw_952(1033));;
        self.g_SK_6391.set(Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut m_7233: f64 = b0_;         return self.f_mixc_953(&{ let m_7233 = m_7233.clone(); let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7234: R<S18> = a0_.clone();         return Arr::<Arr<f64>>::of(vec![e_7234.s_.r().at(0).getf(m_7233), e_7234.s_.r().at(1).getf(m_7233), e_7234.s_.r().at(2).getf(m_7233)]);
 } }); FnV::of(r_) });
 }));;
        self.g_WQ_6394.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7235: R<S18> = a0_.clone();         return e_7235.q_.get();
 } }); FnV::of(r_) }));;
        self.g_AMB_6392.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7236: R<S18> = a0_.clone();         return e_7236.a_.get();
 } }); FnV::of(r_) }));;
        self.g_DAMB_6393.set(self.f_mixc_953(&{  let r_: std::rc::Rc<dyn Fn(&W, &R<S18>) -> Arr<Arr<f64>>> = std::rc::Rc::new(move |w_: &W, a0_: &R<S18>| -> Arr<Arr<f64>> { { let mut e_7237: R<S18> = a0_.clone();         return e_7237.r_.get();
 } }); FnV::of(r_) }));;
        self.g_LMP_6395.set(0.0);;
        i_4_10292 = 0;;
        'l4: while (i_4_10292 < 12) {
            q_5_10286 = (self.g_SC_6380.dg(self.g_PN_6381.get(i_4_10292))).l_.get();;
            self.g_LMP_6395.set((self.g_LMP_6395.get() + (self.g_w1_6389.r().dg(self.g_PN_6381.get(i_4_10292)) * (((q_5_10286[0] * self.g_D_6383.get()) + (q_5_10286[1] * self.g_U_6384.get())) + (q_5_10286[2] * self.g_N_6385.get())))));;
            i_4_10292 = i_4_10292 + 1;
        }
        self.g_NLIT_6405.set(self.f_clamp_936_1((((self.g_U_6384.get() * 0.9) + (self.g_N_6385.get() * 0.9)) + ((self.g_D_6383.get() * ((((self.g_w1_6389.r().d[0].get() + self.g_w1_6389.r().d[1].get()) + self.g_w1_6389.r().d[2].get()) + self.g_w1_6389.r().d[3].get()) + self.g_w1_6389.r().d[4].get())) * 0.7)), 0.0, 1.0));;
        self.g_BEAM_6415.set(self.f_clamp_936_1(((((self.g_N_6385.get() * 0.42) + (self.g_U_6384.get() * 0.3)) + (self.g_D_6383.get() * (((self.g_w1_6389.r().d[3].get() * 0.75) + (self.g_w1_6389.r().d[0].get() * 0.4)) + (self.g_w1_6389.r().d[2].get() * 0.25)))) + ((self.g_w1_6389.r().d[3].get() * 0.25) * (self.g_U_6384.get() + self.g_N_6385.get()))), 0.0, 0.8));;
        self.g_HZC_6397.set(self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.55));;
        self.g_LC_6401.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RC_6402.set(<NMap<NMap<Arr<f64>>>>::of());;
        self.g_RIM_6403.set((if (self.g_N_6385.get() > 0.5) { self.f_C_1(&Arr::of(vec![208.0, 224.0, 255.0])) } else { self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 240.0, 184.0]), 0.4) }));;
        self.g_RIA_6404.set(m::max(((self.g_U_6384.get() * self.g_SUN_6398.get()) * 0.9), ((self.g_N_6385.get() * self.g_MOON_6399.get()) * 0.6)));;
        if ((pg_7220 == Sym(134)) || (pg_7220 == Sym(138))) {
            { let t16 = self.g_S_6386.get(); let t17 = t16.d[15].get(); let t18 = (t17 - self.g_dt_6388.get()); t16.d[15].set(t18);  };
            if (self.g_S_6386.r().d[15].get() <= 0.0) {
                { let t19 = self.g_S_6386.get(); let t20 = t19.d[17].get(); let n_ = t20 + 1.0; t19.d[17].set(n_);  };
                { let t21 = self.g_S_6386.get(); let t22 = (5.1 + (self.f_hsh_938_1((self.g_S_6386.r().d[17].get() * 7.0)) * 2.0)); t21.d[15].set(t22); };
                self.g_S_6386.r().d[16].set(0.95);;
            }
        }
        self.g_S_6386.r().d[16].set(m::max(0.0, (self.g_S_6386.r().d[16].get() - self.g_dt_6388.get())));;
        q_6_10287 = (if (self.g_S_6386.r().d[16].get() > 0.6) { ((0.95 - self.g_S_6386.r().d[16].get()) / 0.35) } else { (self.g_S_6386.r().d[16].get() / 0.6) });;
        self.g_fl_6412.set((self.f_sm_948(q_6_10287) * (self.g_w1_6389.r().d[0].get() * 0.35)));;
        sf_7228 = { let t23 = self.g_S_6386.r().sfr_.get(); if t23.some() { t23 } else { { let t24 = self.g_S_6386.get(); let t25 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(159)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(27.0), top_: Cell::new(2.0), base_: Cell::new(19.0), ground_: Cell::new(26.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.35), tint_: Cell::new(0.4), designs_: Cell::new(Sym(161)), free_: Cell::new([self.g_S_6386.r().d[7].get(), (self.g_S_6386.r().d[7].get() + 50.0)]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(160)) })); t24.sfr_.set(t25.clone()); t25 } } };
        if !tr(sf_7228.on_.get()) {
            sf_7228.free_.set([self.g_S_6386.r().d[7].get(), (self.g_S_6386.r().d[7].get() + 50.0)]);;
        }
        let _ = self.f_step_599(&sf_7228, self.g_w1_6389.r().d[5].get(), self.g_t_6387.get());
        self.g_fl_6412.set(m::max(self.g_fl_6412.get(), sf_7228.flash_.get()));;
        if (self.g_fl_6412.get() > 0.02) {
            { let t26 = self.g_SK_6391.get(); let t27 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 248.0, 240.0]), (self.g_fl_6412.get() * 0.4)); t26.set(2, t27); };
            { let t28 = self.g_SK_6391.get(); let t29 = self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![232.0, 228.0, 255.0]), (self.g_fl_6412.get() * 0.14)); t28.set(1, t29); };
        }
        if (self.g_w1_6389.r().d[5].get() > 0.1) {
            self.g_RIA_6404.set(m::max(self.g_RIA_6404.get(), (self.g_w1_6389.r().d[5].get() * ((0.35 * (self.g_U_6384.get() + self.g_N_6385.get())) + (0.6 * self.g_fl_6412.get())))));;
        }
        { let t30 = self.g_S_6386.get(); let t31 = t30.d[14].get(); let t32 = (t31 + self.g_dt_6388.get()); t30.d[14].set(t32);  };
        q_7_10288 = { let t33 = { let t34 = { let t35 = self.g_S_6386.r().d[13].get(); if tr(t35) { ((self.g_S_6386.r().d[14].get() > 8.0) as i64 as f64) } else { t35 } }; if tr(t34) { ((self.g_S_6386.r().d[14].get() < 85.0) as i64 as f64) } else { t34 } }; if tr(t33) { ((hr_7221 == 0.0) as i64 as f64) } else { t33 } };;
        { let t36 = self.g_S_6386.get(); let t37 = self.f_clamp_936_1((self.g_S_6386.r().d[11].get() + (if tr(q_7_10288) { (self.g_dt_6388.get() / 7.0) } else { ((-self.g_dt_6388.get()) / 10.0) })), 0.0, 1.0); t36.d[11].set(t37); };
        q_8_10289 = { let t38 = { let t39 = self.g_S_6386.r().d[13].get(); if tr(t39) { ((self.g_S_6386.r().d[14].get() < 96.0) as i64 as f64) } else { t39 } }; if tr(t38) { ((hr_7221 == 0.0) as i64 as f64) } else { t38 } };;
        { let t40 = self.g_S_6386.get(); let t41 = self.f_clamp_936_1((self.g_S_6386.r().d[12].get() + (if tr(q_8_10289) { (self.g_dt_6388.get() / 1.5) } else { (if (self.g_S_6386.r().d[11].get() > 0.0) { 0.0 } else { ((-self.g_dt_6388.get()) / 14.0) }) })), 0.0, 1.0); t40.d[12].set(t41); };
    }

    fn f_wrap_958_2(&self, v_6642: f64, n_6643: i64) -> f64 {
        return (((v_6642 % (n_6643 as f64)) + (n_6643 as f64)) % (n_6643 as f64));
    }

    fn f_openSky_1020(&self, v_7179: f64) -> i64 {
        let mut q_7180: f64 = f64::NAN;
        let mut x_7181: i64 = 0;
        let mut i_7182: i64 = 0;
        let mut y_7183: i64 = 0;
        let mut n_7184: f64 = f64::NAN;
        let mut b_7185: f64 = f64::NAN;
        let mut r_7186: i64 = 0;
        b_7185 = 1000000000.0;
        r_7186 = 20;
        x_7181 = 8;;
        'l1: while (x_7181 < 82) {
            n_7184 = (((x_7181 - 22).abs() as f64) * 0.4);;
            i_7182 = 0;;
            'l2: while (i_7182 < 44) {
                y_7183 = 4;;
                'l3: while (y_7183 < 27) {
                    q_7180 = (if (y_7183 < 21) { 3.0 } else { 0.5 });;
                    if (self.f_got_974_0(&self.g_L0_6452.get(), ((x_7181 + i_7182) + i64f(m::round((v_7179 * 0.1)))), (y_7183 as f64)) != 0) {
                        n_7184 = (n_7184 + (q_7180 * 0.6));;
                    }
                    if ((self.f_got_974_0(&self.g_L1_6453.get(), ((x_7181 + i_7182) + i64f(m::round((v_7179 * 0.3)))), (y_7183 as f64)) != 0) || (self.f_got_974_0(&self.g_L2_6454.get(), ((x_7181 + i_7182) + i64f(m::round((v_7179 * 0.6)))), (y_7183 as f64)) != 0)) {
                        n_7184 = (n_7184 + q_7180);;
                    }
                    y_7183 = (y_7183 + 2);;
                }
                i_7182 = (i_7182 + 2);;
            }
            if (n_7184 < b_7185) {
                b_7185 = n_7184;;
                r_7186 = x_7181;;
            }
            x_7181 = (x_7181 + 2);;
        }
        return (if (b_7185 > 25.0) { (-1) } else { r_7186 });
    }

    fn f_aim_1021(&self, pg_7187: Sym, first_7188: bool) -> f64 {
        let mut d_7189: f64 = f64::NAN;
        let mut j_7190: i64 = 0;
        let mut k_7191: i64 = 0;
        k_7191 = (if (pg_7187 == Sym(138)) { 2 } else { (if (pg_7187 == Sym(142)) { 1 } else { 0 }) });
        if !(k_7191 != 0) {
            self.g_S_6386.r().d[6].set(0.0);;
            return self.g_SC_6380.dg(pg_7187).v_.get();
        }
        if (self.g_S_6386.r().d[6].get() != (k_7191 as f64)) {
            self.g_S_6386.r().d[6].set((k_7191 as f64));;
            d_7189 = (if first_7188 { 0.0 } else { self.f_wrap_958_2(self.g_S_6386.r().d[1].get(), 600) });;
            if !first_7188 {
                if ((self.g_S_6386.r().d[3].get() < 0.05) && ((d_7189 < 0.5) || (d_7189 > 599.5))) {
                    d_7189 = 0.0;;
                } else {
                    if (d_7189 < (((self.g_S_6386.r().d[3].get() * self.g_S_6386.r().d[3].get()) / 34.0) + 3.0)) {
                        d_7189 = (d_7189 + 600.0);;
                    }
                }
            }
            if (k_7191 == 2) {
                j_7190 = 0;;
                'l1: while (((j_7190 < 4) && !first_7188) && (self.f_openSky_1020(self.f_wrap_958_2((self.g_S_6386.r().d[1].get() - d_7189), 6000)) < 0)) {
                    d_7189 = (d_7189 + 600.0);;
                    j_7190 = j_7190 + 1;
                }
            }
            self.g_S_6386.r().d[4].set(d_7189);;
            { let t0 = self.g_S_6386.get(); let t1 = self.f_wrap_958_2((self.g_S_6386.r().d[1].get() - d_7189), 6000); t0.d[5].set(t1); };
            if ((k_7191 == 2) && (first_7188 || (self.g_w1_6389.r().d[5].get() < 0.08))) {
                { let t2 = self.g_S_6386.get(); let t3 = (6.max(self.f_openSky_1020(self.g_S_6386.r().d[5].get())) as f64); t2.d[7].set(t3); };
            }
        }
        return (if (self.g_S_6386.r().d[4].get() > 0.02) { m::max(0.5, m::min(30.0, (m::sqrt((34.0 * self.g_S_6386.r().d[4].get())) + 1.0))) } else { 0.0 });
    }

    fn f_gust_956(&self, x_6636: f64) -> f64 {
        let mut u_6637: f64 = f64::NAN;
        let mut n_6638: i64 = 0;
        u_6637 = (((self.g_t_6387.get() * 34.0) - x_6636) / 170.0);
        n_6638 = i64f(m::floor(u_6637));
        u_6637 = (u_6637 - (n_6638 as f64));;
        return self.f_clamp_936_0((0.2 + ((0.6 + (0.35 * self.f_hsh_938_1(((n_6638 as f64) * 3.1)))) * (if (u_6637 < 0.22) { self.f_sm_948((u_6637 / 0.22)) } else { self.f_sm_948(((1.0 - u_6637) / 0.6)) }))), 0, 1);
    }

    fn f_drive_1039(&self, pg_7238: Sym, hr_7239: f64, first_7240: bool) {
        let mut q_7241: f64 = f64::NAN;
        let mut n_7242: f64 = f64::NAN;
        let mut a_7243: f64 = f64::NAN;
        let mut q_2_10294: bool = false;
        let mut q_3_10295: f64 = f64::NAN;
        let mut a_2_10296: f64 = f64::NAN;
        q_7241 = self.f_aim_1021(pg_7238, first_7240);
        n_7242 = self.g_S_6386.r().d[3].get();
        { let t0 = self.g_S_6386.get(); let t1 = t0.d[3].get(); let t2 = (t1 + self.f_clamp_936_1((q_7241 - self.g_S_6386.r().d[3].get()), (((-((if tr(self.g_S_6386.r().d[6].get()) { 20 } else { 6 }))) as f64) * self.g_dt_6388.get()), (((if tr(self.g_S_6386.r().d[6].get()) { 14 } else { 5 }) as f64) * self.g_dt_6388.get()))); t0.d[3].set(t2);  };
        if ((self.g_S_6386.r().d[3].get() < 0.02) && (q_7241 == 0.0)) {
            self.g_S_6386.r().d[3].set(0.0);;
        }
        a_7243 = (self.g_S_6386.r().d[3].get() * self.g_dt_6388.get());;
        if (tr(self.g_S_6386.r().d[6].get()) && !first_7240) {
            a_7243 = m::min(a_7243, self.g_S_6386.r().d[4].get());;
            { let t3 = self.g_S_6386.get(); let t4 = t3.d[4].get(); let t5 = (t4 - a_7243); t3.d[4].set(t5);  };
            if (self.g_S_6386.r().d[4].get() <= 0.02) {
                a_7243 = (a_7243 + self.g_S_6386.r().d[4].get());;
                self.g_S_6386.r().d[4].set(0.0);;
                self.g_S_6386.r().d[3].set(0.0);;
            }
        }
        { let t6 = self.g_S_6386.get(); let t7 = self.f_clamp_936_1((self.g_S_6386.r().d[9].get() + (if (self.g_S_6386.r().d[3].get() < (n_7242 - 0.01)) { (self.g_dt_6388.get() * 4.0) } else { ((-self.g_dt_6388.get()) * 4.0) })), 0.0, 1.0); t6.d[9].set(t7); };
        { let t8 = self.g_S_6386.get(); let t9 = self.f_wrap_958_2((self.g_S_6386.r().d[1].get() - a_7243), 6000000); t8.d[1].set(t9); };
        { let t10 = self.g_S_6386.get(); let t11 = t10.d[2].get(); let t12 = (t11 + a_7243); t10.d[2].set(t12);  };
        if (self.g_S_6386.r().d[2].get() > 244800.0) {
            { let t13 = self.g_S_6386.get(); let t14 = t13.d[2].get(); let t15 = (t14 - 244800.0); t13.d[2].set(t15);  };
        }
        self.g_VS_6414.set(self.g_S_6386.r().d[1].get());;
        self.g_V_6413.set((i64f(m::round(self.g_VS_6414.get())) as f64));;
        { let t16 = self.g_S_6386.get(); let t17 = t16.d[10].get(); let t18 = (t17 + (self.g_dt_6388.get() * (0.5 + (self.g_WD_6400.get() * 3.0)))); t16.d[10].set(t18);  };
        a_2_10296 = self.f_wrap_958_2(((self.g_V_6413.get() + 70.0) - self.g_TUN_6459.r().o_.get()), 1200);;
        q_2_10294 = (((self.g_LMP_6395.get() > 0.35) && !((self.g_S_6386.r().d[6].get() == 2.0) && (self.g_S_6386.r().d[3].get() == 0.0))) || ((a_2_10296 < 100.0) || (a_2_10296 > 1165.0)));;
        { let t19 = self.g_S_6386.get(); let t20 = (if first_7240 { ((if q_2_10294 { 1 } else { 0 }) as f64) } else { self.f_clamp_936_1((self.g_S_6386.r().d[8].get() + ((if q_2_10294 { self.g_dt_6388.get() } else { (-self.g_dt_6388.get()) }) / 0.7)), 0.0, 1.0) }); t19.d[8].set(t20); };
        self.g_BY_6406.set(((if ((self.g_S_6386.r().d[3].get() > 0.5) && ((self.f_n1_949_0((self.g_VS_6414.get() / 7.0), 3) > 0.8) || ((self.g_slu_6408.get() > 0.5) && (self.f_n1_949_0((self.g_VS_6414.get() / 3.0), 8) > 0.6)))) { (-1) } else { 0 }) as f64));;
        self.g_LN_6417.set(0);;
        if ((self.g_w1_6389.r().d[6].get() > 0.4) && (self.f_gust_956(90.0) > 0.55)) {
            self.g_LN_6417.set(1);;
        }
        if (self.g_w1_6389.r().d[0].get() > 0.5) {
            q_3_10295 = (m::sin((self.g_t_6387.get() * 3.1)) + (0.6 * m::sin((self.g_t_6387.get() * 1.9))));;
            self.g_BY_6406.set(((if (q_3_10295 > 0.75) { (-1) } else { 0 }) as f64));;
            self.g_LN_6417.set((if ((m::sin(((self.g_t_6387.get() * 3.1) - 1.3)) + (0.6 * m::sin(((self.g_t_6387.get() * 1.9) - 1.0)))) > 0.6) { 1 } else { 0 }));;
        }
    }

    fn f_nearSea_1019(&self, o_7173: i64, v_7174: f64) -> bool {
        let mut i_7175: i64 = 0;
        let mut n_7176: i64 = 0;
        let mut x_7177: i64 = 0;
        let mut g_7178: i64 = 0;
        n_7176 = 0;
        x_7177 = (o_7173 - i64f(m::round(v_7174)));
        i_7175 = (-12);;
        'l1: while (i_7175 < 13) {
            g_7178 = self.f_got_974_0(&self.g_L2_6454.get(), ((x_7177 + i_7175) + i64f(m::round((v_7174 * 0.6)))), 42.0);
            if (((g_7178 != 0) && (g_7178 != 24)) && (g_7178 != 25)) {
                n_7176 = n_7176 + 1;
            }
            i_7175 = (i_7175 + 3);;
        }
        return (n_7176 < 4);
    }

    fn f_traffic_1040(&self, pg_7244: Sym, hr_7245: f64, first_7246: bool) {
        let mut n_7247: Sym = Sym(0);
        let mut q_7248: f64 = f64::NAN;
        let mut a_7249: bool = false;
        let mut i_7250: i64 = 0;
        let mut q_3_10299: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_10300: f64 = f64::NAN;
        let mut q_5_10301: R<S19> = <R<S19>>::u();
        let mut a_2_10302: bool = false;
        let mut a_3_10303: bool = false;
        let mut i_2_10304: i64 = 0;
        let mut i_3_10305: i64 = 0;
        let mut i_4_10306: i64 = 0;
        let t0 = self.g_CLOUD_6426.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(139), Sym(140), Sym(137), Sym(141)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            n_7247 = k_;
                q_7248 = self.g_S_6386.r().m_.r().get((n_7247.0 as f64));;
                if (self.st.replace(n_7247, "2", "") == pg_7244) {
                    if (q_7248 > 131.0) {
                        q_7248 = { let t1 = (self.g_S_6386.r().m_.get()); let t2 = n_7247; let t3 = -72.0; t1.set((t2.0 as f64), t3); t3 };;
                    }
                    { let t4 = (self.g_S_6386.r().m_.get()); let t5 = n_7247; let t6 = (q_7248 + self.f_clamp_936_1((self.g_CLOUD_6426.dg(n_7247).x_.get() - q_7248), (-14.0 * self.g_dt_6388.get()), (14.0 * self.g_dt_6388.get()))); t4.set((t5.0 as f64), t6); };
                } else {
                    if (q_7248 < 131.0) {
                        self.g_S_6386.r().m_.r().set((n_7247.0 as f64), (q_7248 + (13.0 * self.g_dt_6388.get())));;
                    }
                }
        }
        q_3_10299 = self.g_S_6386.r().bo_.get();;
        a_7249 = ((((pg_7244 == Sym(136)) && (hr_7245 < 2.0)) || (pg_7244 == Sym(139))) || (pg_7244 == Sym(137)));;
        {  let t7 = q_3_10299.get(0); let t8 = (t7 + ((if a_7249 { self.f_clamp_936_0(((22.0 + (14.0 * m::sin((self.g_t_6387.get() * 0.05)))) - q_3_10299.get(0)), (-5), 7) } else { ((if (q_3_10299.get(0) > -40.0) { (-11) } else { 0 }) as f64) }) * self.g_dt_6388.get())); q_3_10299.set(0, t8);  };
        a_2_10302 = (re_test("cloudy|rain|downpour|sleet|snow|lightning", &self.st.str(pg_7244)) || ((pg_7244 == Sym(136)) && (hr_7245 == 2.0)));;
        {  let t9 = q_3_10299.get(1); let t10 = (t9 + ((if a_2_10302 { self.f_clamp_936_0(((28.0 + (16.0 * m::sin(((self.g_t_6387.get() * 0.06) + 2.0)))) - q_3_10299.get(1)), (-5), 6) } else { ((if (q_3_10299.get(1) > -40.0) { (-10) } else { 0 }) as f64) }) * self.g_dt_6388.get())); q_3_10299.set(1, t10);  };
        if (q_3_10299.get(0) < -40.0) {
            q_3_10299.set(0, -40.0);;
        }
        if (q_3_10299.get(1) < -40.0) {
            q_3_10299.set(1, -40.0);;
        }
        a_3_10303 = (((((pg_7244 == Sym(136)) || (pg_7244 == Sym(137))) || (pg_7244 == Sym(139))) || (pg_7244 == Sym(152))) && (hr_7245 == 0.0));;
        i_7250 = 0;;
        'l2: while (i_7250 < 3) {
            q_4_10300 = (if a_3_10303 { self.g_GUL_6436.at(i_7250)[0] } else { (((-30) - (i_7250 * 7)) as f64) });;
            { let t11 = (self.g_S_6386.r().gu_.get()); let t12 = i_7250; let t13 = t11.get(t12); let t14 = (t13 + (self.f_clamp_936_0((q_4_10300 - self.g_S_6386.r().gu_.r().get(i_7250)), (-13), 13) * self.g_dt_6388.get())); t11.set(t12, t14);  };
            i_7250 = i_7250 + 1;
        }
        i_2_10304 = 0;;
        'l3: while (i_2_10304 < 3) {
            if (self.g_S_6386.r().sl_.r().get(i_2_10304) < 135.0) {
                { let t15 = (self.g_S_6386.r().sl_.get()); let t16 = i_2_10304; let t17 = t15.get(t16); let t18 = (t17 + ((2.5 + ((i_2_10304 as f64) * 0.5)) * self.g_dt_6388.get())); t15.set(t16, t18);  };
            } else {
                if ((pg_7244 == Sym(138)) && (self.g_S_6386.r().d[0].get() > ((4 + (i_2_10304 * 6)) as f64))) {
                    self.g_S_6386.r().sl_.r().set(i_2_10304, (((-10) - (i_2_10304 * 9)) as f64));;
                }
            }
            i_2_10304 = i_2_10304 + 1;
        }
        if (pg_7244 == Sym(143)) {
            if (first_7246 || (self.g_S_6386.r().d[0].get() > 5.0)) {
                { let t19 = self.g_S_6386.get(); let t20 = t19.d[19].get(); let t21 = (t20 + (2.6 * self.g_dt_6388.get())); t19.d[19].set(t21);  };
            }
            if (self.g_S_6386.r().d[19].get() > 132.0) {
                self.g_S_6386.r().d[19].set(-62.0);;
            }
        } else {
            if ((self.g_S_6386.r().d[19].get() > -61.0) && (self.g_S_6386.r().d[19].get() < 132.0)) {
                { let t22 = self.g_S_6386.get(); let t23 = t22.d[19].get(); let t24 = (t23 + (12.0 * self.g_dt_6388.get())); t22.d[19].set(t24);  };
            } else {
                self.g_S_6386.r().d[19].set(-62.0);;
            }
        }
        if (self.g_w1_6389.r().d[0].get() > 0.35) {
            { let t25 = self.g_S_6386.get(); let t26 = t25.d[20].get(); let t27 = (t26 - self.g_dt_6388.get()); t25.d[20].set(t27);  };
            if (self.g_S_6386.r().d[20].get() <= 0.0) {
                { let t28 = self.g_S_6386.get(); let t29 = (2.1 + (self.f_hsh_938_0(i64f(m::floor((self.g_t_6387.get() * 3.0)))) * 1.2)); t28.d[20].set(t29); };
                i_3_10305 = 0;;
                'l4: while (i_3_10305 < 3) {
                    if (self.g_S_6386.r().bu_.r().at(i_3_10305).a_.get() > 2.3) {
                        q_5_10301 = self.g_S_6386.r().bu_.r().get(i_3_10305);;
                        q_5_10301.a_.set((-1.4));;
                        q_5_10301.n_.set(((i64f(m::floor((self.g_t_6387.get() * 11.0))) % 97) as f64));;
                        self.g_S_6386.r().d[21].set(((self.g_S_6386.r().d[21].get() + 1.0) % 3.0));;
                        {  let t30 = (((self.g_S_6386.r().d[1].get() + vgf(&([16.0, 52.0, 34.0]), self.g_S_6386.r().d[21].get())) - 14.0) + (self.f_hsh_938_1(q_5_10301.n_.get()) * 3.0)); q_5_10301.x_.set(t30); };
                        {  let t31 = (26.0 + (self.f_hsh_938_1((q_5_10301.n_.get() * 3.0)) * 9.0)); q_5_10301.h_.set(t31); };
                        {  let t32 = ((if self.f_nearSea_1019(i64f(m::round(q_5_10301.x_.get())), self.g_S_6386.r().d[1].get()) { 0 } else { 1 }) as f64); q_5_10301.far_.set(t32); };
                        break 'l4;
                    }
                    i_3_10305 = i_3_10305 + 1;
                }
            }
        }
        i_4_10306 = 0;;
        'l5: while (i_4_10306 < 3) {
            { let t33 = (self.g_S_6386.r().bu_.r().get(i_4_10306)); let t34 = t33.a_.get(); let t35 = (t34 + self.g_dt_6388.get()); t33.a_.set(t35);  };
            i_4_10306 = i_4_10306 + 1;
        }
        { let t36 = self.g_S_6386.get(); let t37 = self.f_wrap_958_2((self.g_S_6386.r().d[18].get() + (11.0 * self.g_dt_6388.get())), 300); t36.d[18].set(t37); };
    }

    fn f_A_954(&self, col_6625: &Arr<f64>, z_6626: f64) -> Arr<f64> {
        let mut k_6627: f64 = f64::NAN;
        let mut m_6628: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6629: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9903: Arr<f64> = <Arr<f64>>::u();
        k_6627 = { let t0 = z_6626; if tr(t0) { t0 } else { 0.0 } };
        m_6628 = { let t1 = self.g_LC_6401.r().get(k_6627); if t1.some() { t1 } else { { let t2 = self.g_LC_6401.get(); let t3 = k_6627; let t4 = <NMap<Arr<f64>>>::of(); t2.set(t3, t4.clone()); t4 } } };
        e_6629 = m_6628.get(ckey(&col_6625.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6629.clone().some() {
            return e_6629.clone();
        }
        e_2_9903 = self.f_C_1(&col_6625);;
        return { let t5 = col_6625.clone(); let t6 = self.f_mix_939(&Arr::<f64>::of(vec![((e_2_9903.get(0) * self.g_AMB_6392.r().get(0)) / 255.0), ((e_2_9903.get(1) * self.g_AMB_6392.r().get(1)) / 255.0), ((e_2_9903.get(2) * self.g_AMB_6392.r().get(2)) / 255.0)]), &self.g_HZC_6397.get(), self.f_clamp_936_1(((self.g_HZ_6396.get() * (0.36 + (0.64 * k_6627))) + (k_6627 * 0.36)), 0.0, 0.94)); m_6628.set(ckey(&t5.slice(f64::NAN, f64::NAN).arr3()), t6.clone()); t6 };
    }

    fn f_tones_984(&self, k_6886: i64, z_6887: f64) -> Ta<f64> {
        let mut P_6888: Ta<f64> = <Ta<f64>>::u();
        let mut i_6889: i64 = 0;
        let mut c_6890: Arr<f64> = <Arr<f64>>::u();
        let mut q_6891: f64 = f64::NAN;
        let mut wh_6892: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6893: f64 = f64::NAN;
        let mut on_6894: f64 = f64::NAN;
        let mut lx_6895: bool = false;
        let mut r_6896: f64 = f64::NAN;
        P_6888 = { let t0 = self.g_PB_6465.get(k_6886); if t0.some() { t0 } else { { let t1 = k_6886; let t2 = Ta::<f64>::new(135.0); self.g_PB_6465.set(t1, t2.clone()); t2 } } };
        wh_6892 = self.f_A_954(&Arr::of(vec![246.0, 249.0, 255.0]), z_6887);
        sn_6893 = self.f_sm_948(self.g_cv_6407.get());
        lx_6895 = (self.g_N_6385.get() > self.g_U_6384.get());
        r_6896 = (self.g_RIA_6404.get() * (1.0 - (0.6 * self.g_HZ_6396.get())));
        i_6889 = 1;;
        'l1: while (i_6889 < 45) {
            c_6890 = self.f_A_954(&self.g_BASE_6463.get(i_6889), z_6887);;
            q_6891 = (self.g_SNOWY_6464.get(i_6889) * m::max(sn_6893, (self.g_slu_6408.get() * 0.55)));;
            if (q_6891 > 0.0) {
                c_6890 = self.f_mix_939(&c_6890, &wh_6892, q_6891);;
            }
            if ((i_6889 > 18) && (i_6889 < 23)) {
                on_6894 = (self.f_sm_948(self.f_clamp_936_1((((self.g_NLIT_6405.get() - 0.12) - (((i_6889 - 19) as f64) * 0.13)) / 0.16), 0.0, 1.0)) * (1.0 - (self.g_HZ_6396.get() * 0.55)));;
                c_6890 = self.f_mix_939(&c_6890, &Arr::of(vec![255.0, 212.0, 104.0]), on_6894);;
            } else {
                if (i_6889 == 34) {
                    c_6890 = self.f_mix_939(&c_6890, &Arr::of(vec![255.0, 244.0, 184.0]), self.f_clamp_936_1((self.g_LMP_6395.get() * 1.2), 0.0, 1.0));;
                } else {
                    if ((i_6889 == 31) || (i_6889 == 32)) {
                        c_6890 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), (if (i_6889 == 31) { 0.18 } else { 0.36 })), &self.f_A_954(&self.g_BASE_6463.get(i_6889), z_6887), (0.35 * self.g_D_6383.get()));;
                    } else {
                        if ((i_6889 == 9) || (i_6889 == 40)) {
                            if !lx_6895 {
                                c_6890 = self.f_mix_939(&c_6890, &self.g_RIM_6403.get(), (0.75 * r_6896));;
                            }
                        } else {
                            if ((i_6889 == 10) || (i_6889 == 41)) {
                                if lx_6895 {
                                    c_6890 = self.f_mix_939(&c_6890, &self.g_RIM_6403.get(), (0.75 * r_6896));;
                                }
                            } else {
                                if ((((i_6889 == 1) || (i_6889 == 6)) && !lx_6895) || ((i_6889 == 3) && lx_6895)) {
                                    c_6890 = self.f_mix_939(&c_6890, &self.g_RIM_6403.get(), (0.2 * r_6896));;
                                }
                            }
                        }
                    }
                }
            }
            P_6888.set((i_6889 * 3), c_6890.get(0));;
            P_6888.set(((i_6889 * 3) + 1), c_6890.get(1));;
            P_6888.set(((i_6889 * 3) + 2), c_6890.get(2));;
            i_6889 = i_6889 + 1;
        }
        return P_6888.clone();
    }

    fn f_rect_941_0(&self, x_6528: i64, y_6529: i64, w_6530: i64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (y_6529 as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_0(&self, x_6549: i64, y_6550: i64, w_6551: i64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_0(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_px_942_0(&self, x_6544: i64, y_6545: i64, c_6546: [f64; 3], a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546;
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = x_6544;;
        y_2_9875 = y_6545;;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546[0]);;
            l_g_fb_5.set((p_6548 + 1), c_6546[1]);;
            l_g_fb_5.set((p_6548 + 2), c_6546[2]);;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546[0] - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546[1] - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546[2] - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_lerp_937_1(&self, a_6519: i64, b_6520: i64, t_6521: f64) -> f64 {
        return ((a_6519 as f64) + (((b_6520 - a_6519) as f64) * t_6521));
    }

    fn f_glow_947_0(&self, cx_6580: i64, cy_6581: i64, r_6582: i64, col_6583: &Arr<f64>, a_6584: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6585: i64 = 0;
        let mut j_6586: i64 = 0;
        let mut d_6587: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut y_6589: i64 = 0;
        let mut p_6590: i64 = 0;
        let mut r2_6591: i64 = 0;
        let mut cx_2_9882: i64 = 0;
        let mut cy_2_9883: i64 = 0;
        let mut col_2_9884: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9888: f64 = f64::NAN;
        if (a_6584 < 0.02) {
            return;
        }
        col_2_9884 = self.f_C_1(&col_6583);;
        cx_2_9882 = cx_6580;;
        cy_2_9883 = cy_6581;;
        r2_6591 = (r_6582 * r_6582);
        j_6586 = (-r_6582);;
        'l1: while (j_6586 <= r_6582) {
            'c1: {
                y_6589 = (cy_2_9883 + j_6586);;
                if ((y_6589 < 0) || (y_6589 >= 64)) {
                    break 'c1;
                }
                i_6585 = (-r_6582);;
                'l2: while (i_6585 <= r_6582) {
                    'c2: {
                        x_6588 = (cx_2_9882 + i_6585);;
                        d_6587 = ((i_6585 * i_6585) + (j_6586 * j_6586));;
                        if (((d_6587 > r2_6591) || (x_6588 < 0)) || (x_6588 >= 128)) {
                            break 'c2;
                        }
                        d_2_9888 = (a_6584 * (1.0 - (m::sqrt((d_6587 as f64)) / (r_6582 as f64))));;
                        p_6590 = (((y_6589 * 128) + x_6588) * 3);;
                        l_g_fb_5.set(p_6590, m::min(255.0, ((l_g_fb_5.geti(p_6590) as f64) + (col_2_9884.get(0) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 1)) as f64) + (col_2_9884.get(1) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 2)) as f64) + (col_2_9884.get(2) * d_2_9888))));;
                    }
                    i_6585 = i_6585 + 1;
                }
            }
            j_6586 = j_6586 + 1;
        }
    }

    fn f_disc_945_0(&self, cx_6559: i64, cy_6560: i64, r_6561: i64, c_6562: &Arr<f64>, a_6563: f64) {
        let mut rr_6564: f64 = f64::NAN;
        let mut j_6565: i64 = 0;
        let mut i_6566: i64 = 0;
        rr_6564 = (((r_6561 * r_6561) as f64) + ((r_6561 as f64) * 0.6));
        j_6565 = (-r_6561);;
        'l1: while (j_6565 <= r_6561) {
            i_6566 = r_6561;;
            'l2: while ((((i_6566 * i_6566) + (j_6565 * j_6565)) as f64) > rr_6564) {
                i_6566 = i_6566 - 1;
            }
            self.f_rect_941_0((cx_6559 - i_6566), (cy_6560 + j_6565), ((i_6566 * 2) + 1), 1, &c_6562, a_6563);
            j_6565 = j_6565 + 1;
        }
    }

    fn f_rect_941_1(&self, x_6528: i64, y_6529: i64, w_6530: i64, h_6531: i64, c_6532: [f64; 3], a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532;
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (y_6529 as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532[0];
        g_6542 = c_6532[1];
        b_6543 = c_6532[2];
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_n1_949_1(&self, x_6593: f64, s_6594: f64) -> f64 {
        let mut i_6595: i64 = 0;
        let mut f_6596: f64 = f64::NAN;
        let mut f_2_9892: f64 = f64::NAN;
        i_6595 = i64f(m::floor(x_6593));
        f_6596 = (x_6593 - (i_6595 as f64));
        f_2_9892 = ((f_6596 * f_6596) * (3.0 - (2.0 * f_6596)));;
        return self.f_lerp_937_0(self.f_hsh_938_1(((i_6595 as f64) + (s_6594 * 131.0))), self.f_hsh_938_1((((i_6595 + 1) as f64) + (s_6594 * 131.0))), f_2_9892);
    }

    fn f_vl_944_0(&self, x_6554: i64, y_6555: i64, h_6556: i64, c_6557: &Arr<f64>, a_6558: f64) {
        self.f_rect_941_0(x_6554, y_6555, 1, h_6556, &c_6557, a_6558);
    }

    fn f_mass_959(&self, x0_6644: i64, m_6645: &R<S22>, hi_6646: &Arr<f64>, md_6647: &Arr<f64>, lo_6648: &Arr<f64>, n_6649: f64) {
        let mut x_6650: i64 = 0;
        let mut a_6651: i64 = 0;
        let mut b_6652: i64 = 0;
        let mut w_6653: f64 = f64::NAN;
        let mut h_6654: i64 = 0;
        let mut a_3_9906: i64 = 0;
        w_6653 = m_6645.t_.r().at((m_6645.t_.r().len() - 1))[0];
        x_6650 = 0;;
        'l1: while ((x_6650 as f64) <= w_6653) {
            'c1: {
                if (((x0_6644 + x_6650) < 0) || ((x0_6644 + x_6650) >= 128)) {
                    break 'c1;
                }
                a_6651 = i64f(m::round(((self.f_poly_957_1(&m_6645.t_.get(), x_6650) + (3.4 * (self.f_n1_949_1(((x_6650 as f64) / 2.7), (n_6649 + 2.0)) - 0.5))) + (2.0 * (self.f_n1_949_1(((x_6650 as f64) / 7.0), (n_6649 + 4.0)) - 0.5)))));;
                b_6652 = i64f(m::round(((self.f_poly_957_1(&m_6645.b_.get(), x_6650) + (1.5 * self.f_n1_949_1(((x_6650 as f64) / 9.0), n_6649))) + (2.4 * (self.f_n1_949_1(((x_6650 as f64) / 3.3), (n_6649 + 6.0)) - 0.5)))));;
                if ((x_6650 < 7) || ((x_6650 as f64) > (w_6653 - 7.0))) {
                    if (self.f_n1_949_1(((x_6650 as f64) / 1.6), (n_6649 + 8.0)) < 0.36) {
                        break 'c1;
                    }
                }
                h_6654 = (b_6652 - a_6651);;
                if (h_6654 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0((x0_6644 + x_6650), a_6651, h_6654, &md_6647, f64::NAN);
                self.f_vl_944_0((x0_6644 + x_6650), a_6651, h_6654.min((if (h_6654 > 7) { 3 } else { (if (h_6654 > 3) { 2 } else { 1 }) })), &hi_6646, f64::NAN);
                if (h_6654 > 3) {
                    a_3_9906 = 1.max(i64f(m::round(((h_6654 as f64) * 0.3))));;
                    self.f_vl_944_0((x0_6644 + x_6650), (b_6652 - a_3_9906), a_3_9906, &lo_6648, f64::NAN);
                }
            }
            x_6650 = x_6650 + 1;
        }
    }

    fn f_streaks_961(&self, n_6664: i64, a_6665: f64, col_6666: &Arr<f64>, y0_6667: i64, y1_6668: i64, th_6669: f64, sd_6670: i64) {
        let mut i_6671: i64 = 0;
        let mut L_6672: f64 = f64::NAN;
        let mut x_6673: f64 = f64::NAN;
        let mut y_6674: f64 = f64::NAN;
        let mut b_6675: i64 = 0;
        let mut c_6676: f64 = f64::NAN;
        i_6671 = 0;
        'l1: while (i_6671 < n_6664) {
            L_6672 = (44.0 + (self.f_hsh_938_0(((i_6671 * 3) + sd_6670)) * 46.0));
            x_6673 = (self.f_wrap_958_2(((((i_6671 * 57) as f64) + (self.f_hsh_938_0((i_6671 + sd_6670)) * 40.0)) + (self.g_S_6386.r().d[10].get() * (1.2 + (self.f_hsh_938_0((i_6671 * 7)) * 1.1)))), 214) - 84.0);
            y_6674 = ((y0_6667 as f64) + (((y1_6668 - y0_6667) as f64) * self.f_hsh_938_1((((i_6671 as f64) * 5.3) + (sd_6670 as f64)))));
            b_6675 = 0;;
            'l2: while ((b_6675 as f64) < L_6672) {
                c_6676 = ((th_6669 * m::pow(m::sin((((b_6675 as f64) / L_6672) * 3.141592653589793)), 0.8)) * (0.5 + self.f_n1_949_0(((b_6675 as f64) / 9.0), (i_6671 + sd_6670))));;
                if (c_6676 > 0.4) {
                    self.f_vl_944_0(i64f(m::round((x_6673 + (b_6675 as f64)))), i64f(m::round(y_6674)), i64f(m::round(c_6676)), &col_6666, a_6665);
                }
                b_6675 = b_6675 + 1;
            }
            i_6671 = i_6671 + 1;
        }
    }

    fn f_sheet_960(&self, n_6655: Sym, a_6656: f64, c_6657: &Arr<f64>, c2_6658: &Arr<f64>, amp_6659: i64) {
        let mut p_6660: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6661: i64 = 0;
        let mut y_6662: i64 = 0;
        let mut u_6663: i64 = 0;
        p_6660 = self.g_EDGEP_6427.dg(n_6655);
        if (a_6656 < 0.02) {
            return;
        }
        x_6661 = 0;;
        'l1: while (x_6661 < 128) {
            'c1: {
                y_6662 = i64f(m::round(((self.f_poly_957_1(&p_6660, x_6661) + ((amp_6659 as f64) * (self.f_n1_949_0((((x_6661 as f64) + (self.g_S_6386.r().d[10].get() * 1.6)) / 17.0), 31) - 0.5))) - ((1.0 - self.f_sm_948(a_6656)) * 30.0))));;
                if (y_6662 < 1) {
                    break 'c1;
                }
                self.f_vl_944_0(x_6661, 0, y_6662, &c_6657, f64::NAN);
                u_6663 = i64f(m::round((2.0 + (2.0 * self.f_n1_949_0((((x_6661 as f64) + self.g_S_6386.r().d[10].get()) / 23.0), 9)))));;
                self.f_vl_944_0(x_6661, (y_6662 - u_6663), u_6663, &c2_6658, f64::NAN);
            }
            x_6661 = x_6661 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S20>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8615: f64 = f64::NAN;
        let mut u_4_8617: f64 = f64::NAN;
        let mut n_2_8619: i64 = 0;
        let mut n_3_8620: i64 = 0;
        c_3880 = f_3876.c_.get();
        i_3881 = 0;;
        'l1: while (i_3881 < 8) {
            if tones_3879.clone().some() {
                u_3883 = (((i_3881 as f64) / 7.0) * ((tones_3879.len() - 1) as f64));;
                k_3884 = (tones_3879.len() - 2).min(i64f(m::floor(u_3883)));;
                u_3883 = (u_3883 - (k_3884 as f64));;
                n_3882 = 0;;
                'l2: while (n_3882 < 3) {
                    c_3880.set(((i_3881 * 3) + n_3882), (tones_3879.at(k_3884).get(n_3882) + ((tones_3879.at((k_3884 + 1)).get(n_3882) - tones_3879.at(k_3884).get(n_3882)) * u_3883)));;
                    n_3882 = n_3882 + 1;
                }
            } else {
                n_2_8619 = 0;;
                'l3: while (n_2_8619 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8619), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8619) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8619) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8619) * hw_3877[2])));;
                    n_2_8619 = n_2_8619 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8615 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8615)) + (self.f_lum_601(&b_3886) * u_2_8615)));;
                    n_3_8620 = 0;;
                    'l4: while (n_3_8620 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8620) * (1.0 - u_2_8615)) + (b_3886.get(n_3_8620) * u_2_8615)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8620); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8620))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8620 = n_3_8620 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8617 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8617)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8617)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8617)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S20>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S25> = <R<S25>>::u();
        let mut w_3845: f64 = f64::NAN;
        let mut h_3846: f64 = f64::NAN;
        let mut s_3847: f64 = f64::NAN;
        let mut A_3848: Ta<f32> = <Ta<f32>>::u();
        let mut H_3849: Ta<f32> = <Ta<f32>>::u();
        let mut U_3850: Ta<f32> = <Ta<f32>>::u();
        let mut r_3851: f64 = f64::NAN;
        let mut x_3852: i64 = 0;
        let mut y_3853: f64 = f64::NAN;
        let mut p_3854: f64 = f64::NAN;
        let mut q_3855: f64 = f64::NAN;
        let mut X_3856: f64 = f64::NAN;
        let mut Y_3857: f64 = f64::NAN;
        let mut i_3858: i64 = 0;
        let mut j_3859: i64 = 0;
        let mut u_3860: f64 = f64::NAN;
        let mut v_3861: f64 = f64::NAN;
        let mut a_3862: f64 = f64::NAN;
        let mut b_3863: f64 = f64::NAN;
        let mut c_3864: f64 = f64::NAN;
        let mut d_3865: f64 = f64::NAN;
        let mut e_3866: f64 = f64::NAN;
        let mut t_3867: f64 = f64::NAN;
        let mut fx_3868: f64 = f64::NAN;
        let mut fy_3869: f64 = f64::NAN;
        let mut ax_3870: f64 = f64::NAN;
        let mut ay_3871: f64 = f64::NAN;
        let mut hu_3872: f64 = f64::NAN;
        let mut hd_3873: f64 = f64::NAN;
        let mut g_3874: f64 = f64::NAN;
        let mut q_2_8602: f64 = f64::NAN;
        m_3844 = f_3842.m_.get();
        w_3845 = m_3844.w_.get();
        h_3846 = m_3844.h_.get();
        s_3847 = (w_3845 + 2.0);
        A_3848 = m_3844.A_.get();
        H_3849 = m_3844.H_.get();
        U_3850 = m_3844.U_.get();
        r_3851 = f_3842.row_.get();
        t_3867 = (f_3842.t_.get() + f_3842.id_.get());
        fx_3868 = (0.17 / m_3844.sx_.get());
        fy_3869 = (0.17 / m_3844.sy_.get());
        ax_3870 = (2.5 * m_3844.sx_.get());
        ay_3871 = (2.1 * m_3844.sy_.get());
        hu_3872 = hw_3843[1];
        hd_3873 = (hw_3843[0] + hw_3843[2]);
        y_3853 = (if tr(f_3842.fresh_.get()) { 0.0 } else { r_3851 });;
        'l1: while (y_3853 < h_3846) {
            g_3874 = (1.0 - ((0.6 * y_3853) / h_3846));;
            x_3852 = 0;;
            'l2: while ((x_3852 as f64) < w_3845) {
                'c2: {
                    p_3854 = ((y_3853 * w_3845) + (x_3852 as f64));;
                    q_3855 = ((((y_3853 + 1.0) * s_3847) + (x_3852 as f64)) + 1.0);;
                    if (((((A_3848.getf(q_3855) + A_3848.getf((q_3855 - 1.0))) + A_3848.getf((q_3855 + 1.0))) + A_3848.getf((q_3855 - s_3847))) + A_3848.getf((q_3855 + s_3847))) == 0.0) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    X_3856 = (((x_3852 + 1) as f64) + ((self.f_nz_591(((x_3852 as f64) * fx_3868), ((y_3853 * fy_3869) + (t_3867 * 0.1))) * ax_3870) * g_3874));;
                    Y_3857 = ((y_3853 + 1.0) + ((self.f_nz_591((((x_3852 as f64) * fx_3868) + 31.0), (((y_3853 * fy_3869) + (t_3867 * 0.13)) + 9.0)) * ay_3871) * g_3874));;
                    if (X_3856 < 1.0) {
                        X_3856 = 1.0;;
                    } else {
                        if (X_3856 > w_3845) {
                            X_3856 = w_3845;;
                        }
                    }
                    if (Y_3857 < 1.0) {
                        Y_3857 = 1.0;;
                    } else {
                        if (Y_3857 > h_3846) {
                            Y_3857 = h_3846;;
                        }
                    }
                    i_3858 = (i32f(X_3856) | i32i(0));;
                    j_3859 = (i32f(Y_3857) | i32i(0));;
                    u_3860 = (X_3856 - (i_3858 as f64));;
                    v_3861 = (Y_3857 - (j_3859 as f64));;
                    q_2_8602 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8602) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8602 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8602 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8602 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8602) * a_3862) + (H_3849.getf((q_2_8602 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8602 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8602 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8602) * a_3862) + (U_3850.getf((q_2_8602 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8602 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8602 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S20>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S20>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S25> = <R<S25>>::u();
        let mut R_3898: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3899: i64 = 0;
        let mut x_3900: i64 = 0;
        let mut y_3901: f64 = f64::NAN;
        let mut r_3902: [f64; 4] = <[f64; 4]>::u();
        let mut a_3903: f64 = f64::NAN;
        let mut e_3904: f64 = f64::NAN;
        let mut j_3905: f64 = f64::NAN;
        let mut d_3906: i64 = 0;
        let mut xs_3907: i64 = 0;
        let mut x0_3908: f64 = f64::NAN;
        let mut x1_3909: f64 = f64::NAN;
        let mut sl_3910: f64 = f64::NAN;
        let mut n_3911: f64 = f64::NAN;
        let mut c_3912: Ta<f64> = <Ta<f64>>::u();
        let mut K_3913: f64 = f64::NAN;
        m_3897 = f_3891.m_.get();
        R_3898 = m_3897.rn_.get();
        c_3912 = f_3891.c_.get();
        K_3913 = (148.0 * m_3897.sx_.get());
        i_3899 = 0;;
        'l1: while (i_3899 < R_3898.len()) {
            r_3902 = R_3898.get(i_3899);;
            x0_3908 = ((if m_3897.fl_.get() { (((148 - 10) as f64) - r_3902[1]) } else { (r_3902[0] + 10.0) }) * m_3897.sx_.get());;
            x1_3909 = ((if m_3897.fl_.get() { (((148 - 10) as f64) - r_3902[0]) } else { (r_3902[1] + 10.0) }) * m_3897.sx_.get());;
            sl_3910 = (((if m_3897.fl_.get() { (-1) } else { 1 }) as f64) * r_3902[3]);;
            x_3900 = i64f(m::ceil(x0_3908));;
            'l2: while (((x_3900 as f64) < x1_3909) && ((x_3900 as f64) < K_3913)) {
                'c2: {
                    if (m_3897.by_.r().geti(x_3900) < 0) {
                        break 'c2;
                    }
                    e_3904 = ((m::min(m::min(1.0, ((((x_3900 as f64) - x0_3908) + 1.0) / (7.0 * m_3897.sx_.get()))), ((x1_3909 - (x_3900 as f64)) / (7.0 * m_3897.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3900 as f64) * 0.23) / m_3897.sx_.get()) + 7.0), ((f_3891.t_.get() * 0.14) + ((i_3899 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3900 as f64) * 0.7), ((f_3891.t_.get() * 0.3) + 20.0))))) * f_3891.rain_.get());;
                    if (e_3904 <= 0.02) {
                        break 'c2;
                    }
                    y_3901 = (m_3897.Y_.get() + (m_3897.by_.r().geti(x_3900) as f64));;
                    n_3911 = m::min((r_3902[2] * m_3897.sy_.get()), ((self.f_gnd_603_0(&f_3891, (x_3900 + X_3895)) - y_3901) + 1.0));;
                    d_3906 = 0;;
                    'l3: while ((d_3906 as f64) < n_3911) {
                        'c3: {
                            xs_3907 = ((X_3895 + x_3900) - i64f(m::round(((((y_3901 + (d_3906 as f64)) - m_3897.Y_.get()) - (26.0 * m_3897.sy_.get())) * sl_3910))));;
                            if (((((((xs_3907 as f64) < f_3891.x0_.get()) || ((xs_3907 as f64) >= f_3891.x1_.get())) || ((y_3901 + (d_3906 as f64)) < f_3891.y0_.get())) || ((y_3901 + (d_3906 as f64)) >= f_3891.y1_.get())) || ((y_3901 + (d_3906 as f64)) >= bh_3894)) || (mask_3896.clone().some() && !tr(mask_3896.getf((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64)))))) {
                                break 'c3;
                            }
                            a_3903 = (e_3904 * (1.0 - ((d_3906 as f64) / n_3911)));;
                            j_3905 = ((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64)) * 3.0);;
                            { let t0 = j_3905; let t1 = buf_3892.getif(t0); let t2 = ((t1 as f64) + ((c_3912.get(6) - (buf_3892.getif(j_3905) as f64)) * a_3903)); buf_3892.setf(t0, t2);  };
                            { let t3 = (j_3905 + 1.0); let t4 = buf_3892.getif(t3); let t5 = ((t4 as f64) + ((c_3912.get(7) - (buf_3892.getif((j_3905 + 1.0)) as f64)) * a_3903)); buf_3892.setf(t3, t5);  };
                            { let t6 = (j_3905 + 2.0); let t7 = buf_3892.getif(t6); let t8 = ((t7 as f64) + ((c_3912.get(8) - (buf_3892.getif((j_3905 + 2.0)) as f64)) * a_3903)); buf_3892.setf(t6, t8);  };
                        }
                        d_3906 = d_3906 + 1;
                    }
                }
                x_3900 = x_3900 + 1;
            }
            i_3899 = i_3899 + 1;
        }
    }

    fn f_R_607(&self, sd_3920: f64, r_3931: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3920, (50 + { let o_ = r_3931.get(); r_3931.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S20>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S20>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S25> = <R<S25>>::u();
        let mut sd_3920: f64 = f64::NAN;
        let mut i_3921: i64 = 0;
        let mut k_3922: i64 = 0;
        let mut x_3923: i64 = 0;
        let mut y_3924: f64 = f64::NAN;
        let mut y0_3925: f64 = f64::NAN;
        let mut g_3926: f64 = f64::NAN;
        let mut n_3927: i64 = 0;
        let mut d_3928: i64 = 0;
        let mut v_3929: f64 = f64::NAN;
        let mut run_3930: f64 = f64::NAN;
        let r_3931 = Cell::new(0);
        let mut bn_3932: i64 = 0;
        let mut bx_3933: f64 = f64::NAN;
        let mut by_3934: f64 = f64::NAN;
        let mut len_3935: f64 = f64::NAN;
        let mut ok_3936: i64 = 0;
        let mut S_3937: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3938: i64 = 0;
        let mut best_3939: i64 = 0;
        let mut bo_3940: f64 = f64::NAN;
        let mut xx_3941: f64 = f64::NAN;
        let mut lean_3942: f64 = f64::NAN;
        let mut lean_2_8638: f64 = f64::NAN;
        let mut run_2_8639: i64 = 0;
        let mut x_3_8641: i64 = 0;
        let mut k_3_8643: i64 = 0;
        let mut k_4_8644: f64 = f64::NAN;
        let mut k_5_8645: i64 = 0;
        let mut k_6_8646: i64 = 0;
        let mut k_7_8647: i64 = 0;
        let mut y0_3_8649: f64 = f64::NAN;
        let mut g_3_8651: f64 = f64::NAN;
        let mut n_3_8653: f64 = f64::NAN;
        let mut y_3_8656: f64 = f64::NAN;
        let mut y_4_8657: i64 = 0;
        let mut v_3_8659: f64 = f64::NAN;
        let mut v_4_8660: f64 = f64::NAN;
        let mut xx_2_8661: f64 = f64::NAN;
        let mut d_2_8662: i64 = 0;
        let mut i_3_8664: i64 = 0;
        let mut bn_3_8666: i64 = 0;
        m_3919 = f_3914.m_.get();
        sd_3920 = ((f_3914.id_.get() + (f_3914.storm_.get() * 31.0)) + (f_3914.nb_.get() * 7.0));
        r_3931.set(0);
        S_3937 = Arr::<[f64; 3]>::of(vec![]);
        best_3939 = (-1);
        bo_3940 = -1.0;
        f_3914.pn_.set(0.0);;
        f_3914.bid_.set(f_3914.nb_.get());;
        lean_3942 = ((f_3914.free_.get()[0] + f_3914.free_.get()[1]) / 2.0);;
        run_3930 = (((f_3914.free_.get()[1] - f_3914.free_.get()[0]) * 0.5) + 6.0);;
        tr_3938 = 0;;
        'l1: while (tr_3938 < 18) {
            'c1: {
                x_3923 = i64f(m::round((lean_3942 + (((self.f_R_607(sd_3920, &r_3931) * 2.0) - 1.0) * run_3930))));;
                if (((x_3923 as f64) < (f_3914.x0_.get() + 4.0)) || ((x_3923 as f64) > (f_3914.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3922 = (x_3923 - X_3915);;
                if (((k_3922 < 0) || ((k_3922 as f64) >= m_3919.w_.get())) || (m_3919.by_.r().geti(k_3922) < 0)) {
                    break 'c1;
                }
                y0_3925 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3922) as f64));;
                g_3926 = self.f_gnd_603_0(&f_3914, x_3923);;
                ok_3936 = { let a_ = 0; n_3927 = a_; a_ };;
                y_3924 = y0_3925;;
                'l2: while (y_3924 < g_3926) {
                    n_3927 = n_3927 + 1;
                    if (!mask_3918.clone().some() || ((tr(mask_3918.getf(((y_3924 * bw_3916) + (x_3923 as f64)))) && tr(mask_3918.getf((((y_3924 * bw_3916) + (x_3923 as f64)) + 2.0)))) && tr(mask_3918.getf((((y_3924 * bw_3916) + (x_3923 as f64)) - 2.0))))) {
                        ok_3936 = ok_3936 + 1;
                    }
                    y_3924 = y_3924 + 1.0;
                }
                if (n_3927 < 4) {
                    break 'c1;
                }
                v_3929 = (((((ok_3936 as f64) / (n_3927 as f64)) + (0.35 * m::min(1.0, (((m_3919.by_.r().geti(k_3922) - m_3919.ty_.r().geti(k_3922)) as f64) / (17.0 * m_3919.sy_.get()))))) - ((0.25 * m::abs(((x_3923 as f64) - f_3914.px_.get()))) / (f_3914.x1_.get() - f_3914.x0_.get()))) + (0.1 * self.f_R_607(sd_3920, &r_3931)));;
                if ((((ok_3936 as f64) / (n_3927 as f64)) > 0.6) && (v_3929 > bo_3940)) {
                    bo_3940 = v_3929;;
                    best_3939 = x_3923;;
                }
            }
            tr_3938 = tr_3938 + 1;
        }
        if (best_3939 < 0) {
            return;
        }
        x_3_8641 = best_3939;;
        k_3_8643 = (x_3_8641 - X_3915);;
        y0_3_8649 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8643) as f64));;
        g_3_8651 = self.f_gnd_603_0(&f_3914, x_3_8641);;
        f_3914.bx_.set((x_3_8641 as f64));;
        f_3914.by_.set(y0_3_8649);;
        n_3_8653 = (g_3_8651 - y0_3_8649);;
        lean_2_8638 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8659 = 0.0;;
        run_2_8639 = 0;;
        xx_3941 = (x_3_8641 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8656 = (y0_3_8649 - 3.0);;
        'l3: while (y_3_8656 < g_3_8651) {
            if ({ let o_ = run_2_8639; run_2_8639 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8641 as f64))) > (3.0 + (n_3_8653 * 0.2))) { (if (xx_3941 > (x_3_8641 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8644 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8659 = (((d_3928 as f64) * (if (k_4_8644 < 0.3) { 0.2 } else { (if (k_4_8644 < 0.65) { 0.5 } else { (if (k_4_8644 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8638);;
                run_2_8639 = (if ((v_3_8659 * v_3_8659) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8659), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8645 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8656, (if (y_3_8656 < y0_3_8649) { (0.35 + (0.2 * ((y_3_8656 - y0_3_8649) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8645 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8645 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8645) {
                    self.f_put_606(bn_3932, y_3_8656, (if (y_3_8656 < y0_3_8649) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8645 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8656, v_3_8659]);
            y_3_8656 = y_3_8656 + 1.0;
        }
        bn_3_8666 = (if (n_3_8653 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8664 = 0;;
        'l5: while (i_3_8664 < bn_3_8666) {
            'c5: {
                k_6_8646 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8664 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8666 as f64))) * n_3_8653))));;
                if (k_6_8646 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8646)[0];;
                by_3934 = S_3937.at(k_6_8646)[1];;
                d_2_8662 = (if ((i_3_8664 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8662 = (-d_2_8662);;
                }
                len_3935 = m::min(((g_3_8651 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8653)))) as f64));;
                v_4_8660 = ((d_2_8662 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8661 = (bx_3933 + (d_2_8662 as f64));;
                y_4_8657 = 1;;
                'l6: while ((y_4_8657 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8661)), (by_3934 + (y_4_8657 as f64)), (0.72 - ((0.5 * (y_4_8657 as f64)) / len_3935)), &f_3914);
                    k_7_8647 = i64f(m::round(xx_2_8661));;
                    xx_2_8661 = (xx_2_8661 + (v_4_8660 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8661)) - k_7_8647)).abs() > 1) && ((y_4_8657 as f64) < len_3935)) {
                        self.f_put_606((k_7_8647 + d_2_8662), (by_3934 + (y_4_8657 as f64)), (0.66 - ((0.5 * (y_4_8657 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8657 = y_4_8657 + 1;
                }
            }
            i_3_8664 = i_3_8664 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S20>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7291: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7291 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7291; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7291) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7291 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7291 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7291 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7291 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S20>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
        let mut i_3955: i64 = 0;
        let mut x_3956: i64 = 0;
        let mut y_3957: i64 = 0;
        let mut a_3958: f64 = f64::NAN;
        let mut k_3960: i64 = 0;
        let mut b_3961: f64 = f64::NAN;
        let mut core_3962: f64 = f64::NAN;
        let mut hr_3963: f64 = f64::NAN;
        let mut hg_3964: i64 = 0;
        let mut hb_3965: f64 = f64::NAN;
        let mut q_3966: f64 = f64::NAN;
        let mut q_2_8674: f64 = f64::NAN;
        b_3961 = f_3948.bolt_.get();
        core_3962 = m::min(1.0, (b_3961 * 1.25));
        hr_3963 = (210.0 + (45.0 * hw_3953[1]));
        hg_3964 = 200;
        hb_3965 = (255.0 - (40.0 * hw_3953[1]));
        if !same(f_3948.bid_.get(), f_3948.nb_.get()) {
            self.f_forge_605(&f_3948, X_3952, bw_3950, bh_3951, &mask_3954);
        }
        k_3960 = 0;;
        'l1: while (k_3960 < 2) {
            i_3955 = 0;;
            'l2: while ((i_3955 as f64) < f_3948.pn_.get()) {
                x_3956 = f_3948.pp_.r().geti((i_3955 * 2));;
                y_3957 = f_3948.pp_.r().geti(((i_3955 * 2) + 1));;
                a_3958 = f_3948.pa_.r().get(i_3955);;
                if !(k_3960 != 0) {
                    q_3966 = (((0.3 * b_3961) * a_3958) * a_3958);;
                    if (q_3966 > 0.02) {
                        self.f_dot_609((x_3956 - 1), y_3957, hr_3963, (hg_3964 as f64), hb_3965, q_3966, &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                        self.f_dot_609((x_3956 + 1), y_3957, hr_3963, (hg_3964 as f64), hb_3965, q_3966, &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                    }
                } else {
                    q_2_8674 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8674)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8674)), (hb_3965 + ((246.0 - hb_3965) * q_2_8674)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S20>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S25> = <R<S25>>::u();
        let mut c_3983: Ta<f64> = <Ta<f64>>::u();
        let mut w_3984: f64 = f64::NAN;
        let mut h_3985: f64 = f64::NAN;
        let mut X_3986: i64 = 0;
        let mut Y_3987: f64 = f64::NAN;
        let mut x_3988: f64 = f64::NAN;
        let mut y_3989: i64 = 0;
        let mut p_3990: f64 = f64::NAN;
        let mut a_3991: f64 = f64::NAN;
        let mut v_3992: f64 = f64::NAN;
        let mut g_3993: f64 = f64::NAN;
        let mut i_3994: i64 = 0;
        let mut j_3995: f64 = f64::NAN;
        let mut k_3996: f64 = f64::NAN;
        let mut q_3997: f64 = f64::NAN;
        let mut n_3998: f64 = f64::NAN;
        let mut H_3999: f64 = f64::NAN;
        let mut xa_4000: f64 = f64::NAN;
        let mut xb_4001: f64 = f64::NAN;
        let mut F_4002: f64 = f64::NAN;
        let mut e_4003: i64 = 0;
        let mut Z_4004: f64 = f64::NAN;
        let mut E_4005: R<S26> = <R<S26>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8676: f64 = f64::NAN;
        let mut R_2_8677: f64 = f64::NAN;
        let mut x_3_8680: f64 = f64::NAN;
        let mut x_4_8681: f64 = f64::NAN;
        let mut v_3_8683: f64 = f64::NAN;
        let mut v_4_8684: f64 = f64::NAN;
        let mut v_5_8685: f64 = f64::NAN;
        let mut v_6_8686: f64 = f64::NAN;
        let mut v_7_8687: f64 = f64::NAN;
        let mut v_8_8688: f64 = f64::NAN;
        let mut y_3_8690: f64 = f64::NAN;
        let mut y_4_8691: f64 = f64::NAN;
        let mut E_2_8693: R<S26> = <R<S26>>::u();
        let mut q_2_8694: f64 = f64::NAN;
        let mut p_3_8696: f64 = f64::NAN;
        let mut j_3_8699: f64 = f64::NAN;
        let mut i_3_8703: f64 = f64::NAN;
        m_3982 = f_3974.m_.get();
        c_3983 = f_3974.c_.get();
        e_4003 = 0;
        Z_4004 = m::min(1.0, (f_3974.sl_.get() * 7.0));
        lv_4009 = f_3974.levels_.get();
        if (!tr(f_3974.on_.get()) || !m_3982.clone().some()) {
            return;
        }
        w_3984 = m_3982.w_.get();;
        h_3985 = m_3982.h_.get();;
        L_4006 = m_3982.L_.r().get(0);;
        M_4007 = m_3982.L_.r().get(1);;
        X_3986 = i64f(m::round(f_3974.X_.get()));;
        Y_3987 = m_3982.Y_.get();;
        self.f_ramp_602(&f_3974, hw_3978, &sky_3979, &tones_3980);
        self.f_boil_600(&f_3974, hw_3978);
        hz_4010 = (if sky_3979.clone().some() { sky_3979.get((sky_3979.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3974.rain_.get() > 0.0) {
            self.f_rain_604(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &mask_3981);
        }
        F_4002 = f_3974.flash_.get();;
        if (F_4002 > 0.01) {
            R_4008 = ((15.0 * m_3982.sx_.get()) + 2.0);;
            x_3988 = (-L_4006);;
            'l1: while (x_3988 < (w_3984 + M_4007)) {
                v_3992 = (((x_3988 + (X_3986 as f64)) - f_3974.fx_.get()) / R_4008);;
                m_3982.gx_.r().setf((x_3988 + 50.0), m::exp(((-v_3992) * v_3992)));;
                x_3988 = x_3988 + 1.0;
            }
            R_2_8677 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8683 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8677);;
                if (v_3_8683 > 0.0) {
                    v_3_8683 = (v_3_8683 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8683) * v_3_8683)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8690 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8690 < h_3985) && ((y_3_8690 + Y_3987) < f_3974.y1_.get())) && ((y_3_8690 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8690 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8680 = xa_4000;;
            'l4: while (x_3_8680 < xb_4001) {
                'c4: {
                    e_2_8676 = 0.0;;
                    if ((x_3_8680 < 0.0) || (x_3_8680 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8680 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8680 < 0.0) { (((y_3_8690 * L_4006) - 1.0) - x_3_8680) } else { (((y_3_8690 * M_4007) + x_3_8680) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8676 = E_4005.m_.r().getf((if (x_3_8680 < 0.0) { (-1.0 - x_3_8680) } else { (x_3_8680 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8690 * w_3984) + x_3_8680);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8680 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8680));;
                            } else {
                                if (x_3_8680 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8680 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8690 + Y_3987) * bw_3976) + x_3_8680) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8684 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8676 != 0.0) {
                        v_4_8684 = (v_4_8684 + ((E_4005.v_.r().getf(q_3997) - v_4_8684) * e_2_8676));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8680 + 50.0)) * m_3982.gy_.r().getf(y_3_8690));;
                        v_4_8684 = (v_4_8684 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8684))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8685 = ((((i64f(m::floor(((v_4_8684 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8685 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8685 = 7.99;;
                        }
                        k_3996 = (v_5_8685 - ((i32f(v_5_8685) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8685) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8684) | i32i(0));;
                        v_4_8684 = (v_4_8684 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8684 } else { (if (v_4_8684 > 0.68) { ((v_4_8684 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3994 > 7) && (F_4002 == 0.0)) {
                        i_3994 = 7;;
                        k_3996 = 0.0;;
                    } else {
                        if (i_3994 > 8) {
                            i_3994 = 9;;
                            k_3996 = 0.0;;
                        }
                    }
                    q_3997 = ((i_3994 * 3) as f64);;
                    j_3995 = (j_3995 * 3.0);;
                    n_3998 = (H_3999 * (1.0 - g_3993));;
                    v_6_8686 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8686 = (v_6_8686 + ((hz_4010.get(0) - v_6_8686) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8686 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8687 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8687 = (v_7_8687 + ((hz_4010.get(1) - v_7_8687) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8687 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8688 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8688 = (v_8_8688 + ((hz_4010.get(2) - v_8_8688) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8688 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8680 = x_3_8680 + 1.0;
            }
            y_3_8690 = y_3_8690 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8691 = f_3974.y0_.get();;
            'l5: while (y_4_8691 < Y_3987) {
                x_4_8681 = f_3974.x0_.get();;
                'l6: while (x_4_8681 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8696 = (x_4_8681 - (X_3986 as f64));;
                        if ((p_3_8696 < (-L_4006)) || (p_3_8696 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8696 < 0.0) || (p_3_8696 >= w_3984)) {
                            E_2_8693 = m_3982.en_.r().get((if (p_3_8696 < 0.0) { 0 } else { 1 }));;
                            q_2_8694 = (if (p_3_8696 < 0.0) { (-1.0 - p_3_8696) } else { (p_3_8696 - w_3984) });;
                            if ((E_2_8693.k_.r().getf(q_2_8694) * m_3982.a_.r().get(E_2_8693.p_.r().getif(q_2_8694))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8696) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8699 = (((y_4_8691 * bw_3976) + x_4_8681) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8699 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8703 = (((Y_3987 * bw_3976) + x_4_8681) * 3.0);;
                        buf_3975.setif(j_3_8699, buf_3975.getif(i_3_8703));;
                        buf_3975.setif((j_3_8699 + 1.0), buf_3975.getif((i_3_8703 + 1.0)));;
                        buf_3975.setif((j_3_8699 + 2.0), buf_3975.getif((i_3_8703 + 2.0)));;
                    }
                    x_4_8681 = x_4_8681 + 1.0;
                }
                y_4_8691 = y_4_8691 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_sky_962(&self) {
        let mut y_6677: i64 = 0;
        let mut x_6678: i64 = 0;
        let mut q_6679: f64 = f64::NAN;
        let mut c_6680: Arr<f64> = <Arr<f64>>::u();
        let mut i_6681: i64 = 0;
        let mut a_6682: f64 = f64::NAN;
        let mut hi_6683: Arr<f64> = <Arr<f64>>::u();
        let mut md_6684: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6685: Arr<f64> = <Arr<f64>>::u();
        let mut m_6686: R<S22> = <R<S22>>::u();
        let mut n_6687: Sym = Sym(0);
        let mut y_2_9916: i64 = 0;
        let mut y_3_9917: i64 = 0;
        let mut y_4_9918: i64 = 0;
        let mut a_2_9921: f64 = f64::NAN;
        let mut a_3_9922: f64 = f64::NAN;
        let mut a_4_9923: f64 = f64::NAN;
        let mut a_5_9924: f64 = f64::NAN;
        let mut a_6_9925: f64 = f64::NAN;
        let mut i_3_9927: f64 = f64::NAN;
        let mut x_2_9928: i64 = 0;
        y_6677 = 0;;
        'l1: while (y_6677 < (26 + 1)) {
            q_6679 = (((y_6677 as f64) / 26.0) * 2.0);;
            c_6680 = (if (q_6679 < 1.0) { self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), q_6679) } else { self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), m::min(1.0, (q_6679 - 1.0))) });;
            self.f_hl_943_0(0, y_6677, 128, &c_6680, f64::NAN);
            y_6677 = y_6677 + 1;
        }
        a_6682 = (self.g_N_6385.get() * self.f_clamp_936_0((((self.g_w1_6389.r().d[7].get() + (self.g_w1_6389.r().d[8].get() * 0.7)) + (self.g_w1_6389.r().d[6].get() * 0.8)) + (self.g_w1_6389.r().d[9].get() * 0.3)), 0, 1));;
        if (a_6682 > 0.05) {
            i_6681 = 0;;
            'l2: while (i_6681 < 38) {
                self.f_px_942_0(i64f(m::floor((self.f_hsh_938_1((((i_6681 as f64) * 17.3) + 4.0)) * 128.0))), i64f(m::floor((self.f_hsh_938_1((((i_6681 as f64) * 29.7) + 8.0)) * 22.0))), (if ((i_6681 % 6) != 0) { [192.0, 204.0, 255.0] } else { [255.0, 255.0, 255.0] }), (a_6682 * ((0.3 + (0.4 * self.f_hsh_938_0(i_6681))) + (0.15 * m::sin(((self.g_t_6387.get() * 0.8) + (i_6681 as f64)))))));
                i_6681 = i_6681 + 1;
            }
        }
        a_2_9921 = ((self.g_SUN_6398.get() * (1.0 - self.g_N_6385.get())) * (1.0 - self.f_sm_948((self.g_w1_6389.r().d[5].get() * 2.0))));;
        x_6678 = i64f(m::round(self.f_lerp_937_1(82, 44, self.f_sm_948((self.g_U_6384.get() + self.g_N_6385.get())))));;
        y_2_9916 = i64f(m::round((((self.f_lerp_937_1(8, 23, self.f_sm_948((self.g_U_6384.get() + self.g_N_6385.get()))) + (self.g_N_6385.get() * 16.0)) + ((1.0 - self.f_clamp_936_0(((self.g_SUN_6398.get() - 0.3) * 2.5), 0, 1)) * ((if (self.g_U_6384.get() > 0.5) { 14 } else { (-60) }) as f64))) - ((60.0 * self.f_sm_948(self.g_S_6386.r().d[12].get())) * self.g_D_6383.get()))));;
        if (a_2_9921 > 0.02) {
            self.f_glow_947_0(x_6678, y_2_9916, (if (self.g_U_6384.get() > 0.3) { 32 } else { 13 }), &self.f_mix_939(&Arr::of(vec![255.0, 240.0, 176.0]), &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 152.0, 64.0]), 0.5), self.g_U_6384.get()), ((0.26 + (0.16 * self.g_U_6384.get())) * a_2_9921));
            self.f_disc_945_0(x_6678, y_2_9916, (5 + i64f(m::round(self.g_U_6384.get()))), &self.f_mix_939(&self.g_SK_6391.r().get(2), &self.f_mix_939(&Arr::of(vec![255.0, 244.0, 168.0]), &Arr::of(vec![255.0, 250.0, 216.0]), self.g_U_6384.get()), self.f_clamp_936_1((a_2_9921 * 1.3), 0.0, 1.0)), f64::NAN);
        }
        if ((self.g_N_6385.get() * self.g_MOON_6399.get()) > 0.03) {
            y_3_9917 = (15 + i64f(m::round(((1.0 - self.g_N_6385.get()) * 22.0))));;
            self.f_glow_947_0(119, y_3_9917, 15, &Arr::of(vec![144.0, 176.0, 240.0]), (((0.36 * self.g_N_6385.get()) * self.g_MOON_6399.get()) * (1.0 - self.f_sm_948((self.g_w1_6389.r().d[5].get() * 2.0)))));
            self.f_disc_945_0(119, y_3_9917, 4, &self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![255.0, 250.0, 224.0]), self.f_clamp_936_1((self.g_MOON_6399.get() * 1.2), 0.0, 1.0)), (1.0 - self.f_sm_948((self.g_w1_6389.r().d[5].get() * 2.0))));
            if ((self.g_MOON_6399.get() > 0.6) && (self.g_w1_6389.r().d[5].get() < 0.2)) {
                self.f_rect_941_1((119 - 1), (y_3_9917 - 2), 2, 2, [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_942_0((119 - 2), (y_3_9917 + 1), [224.0, 216.0, 200.0], f64::NAN);
                self.f_px_942_0((119 + 2), (y_3_9917 + 1), [236.0, 228.0, 204.0], f64::NAN);
            }
        }
        hi_6683 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.6), self.g_U_6384.get()), &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), self.g_N_6385.get());;
        md_6684 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![236.0, 246.0, 250.0])), &self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![184.0, 116.0, 120.0]), 0.55), self.g_U_6384.get()), &self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.5), self.g_N_6385.get());;
        lo_6685 = self.f_mix_939(&self.f_mix_939(&self.f_C_1(&Arr::of(vec![188.0, 216.0, 236.0])), &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 144.0, 104.0]), 0.45), self.g_U_6384.get()), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.8), self.g_N_6385.get());;
        let t0 = self.g_CLOUD_6426.clone();
        'l3: for k_ in t0.ord.keys(&[Sym(139), Sym(140), Sym(137), Sym(141)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            n_6687 = k_;
            'c3: {
                m_6686 = self.g_CLOUD_6426.dg(n_6687);;
                i_3_9927 = self.g_S_6386.r().m_.r().get((n_6687.0 as f64));;
                if ((i_3_9927 > 129.0) || (i_3_9927 < -75.0)) {
                    break 'c3;
                }
                self.f_mass_959(i64f(m::round((i_3_9927 + (m::sin(((self.g_t_6387.get() * 0.05) + m_6686.x_.get())) * 3.0)))), &m_6686, &hi_6683, &md_6684, &lo_6685, (m_6686.x_.get() + 9.0));
            }
        }
        a_3_9922 = self.g_w1_6389.r().d[7].get();;
        if (a_3_9922 > 0.03) {
            self.f_streaks_961(2, (a_3_9922 * 0.55), &self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 21, 25, 1.4, 3);
        }
        self.f_sheet_960(Sym(152), self.g_w1_6389.r().d[10].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(2), 0.4), 3);
        a_4_9923 = self.g_w1_6389.r().d[10].get();;
        if (a_4_9923 > 0.03) {
            self.f_streaks_961(4, (0.5 * a_4_9923), &self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.3), 3, 11, 2.0, 5);
        }
        self.f_sheet_960(Sym(147), self.g_w1_6389.r().d[4].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.2), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(2), 0.25), 4);
        self.f_sheet_960(Sym(133), self.g_w1_6389.r().d[1].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.25), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(2), 0.22), 3);
        a_5_9924 = self.g_w1_6389.r().d[1].get();;
        if (a_5_9924 > 0.03) {
            self.f_streaks_961(5, (0.5 * a_5_9924), &self.f_mix_939(&self.g_SK_6391.r().get(0), &Arr::of(vec![20.0, 32.0, 64.0]), 0.16), 1, 13, 3.4, 7);
        }
        self.f_sheet_960(Sym(144), self.g_w1_6389.r().d[2].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.3), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(2), 0.2), 2);
        self.f_sheet_960(Sym(142), self.g_w1_6389.r().d[9].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &Arr::of(vec![60.0, 88.0, 136.0]), 0.4), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), 0.55), 4);
        self.f_sheet_960(Sym(135), self.g_w1_6389.r().d[11].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.4), &self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.35), 2);
        self.f_sheet_960(Sym(134), self.g_w1_6389.r().d[0].get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &Arr::of(vec![24.0, 36.0, 56.0]), 0.16), &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(2), 0.24), 6);
        a_6_9925 = self.g_w1_6389.r().d[0].get();;
        if (a_6_9925 > 0.3) {
            x_2_9928 = 0;;
            'l4: while (x_2_9928 < 128) {
                y_4_9918 = i64f(m::round(((self.f_poly_957_1(&self.g_EDGEP_6427.d[6].get(), x_2_9928) * 0.5) + (4.0 * self.f_n1_949_0((((x_2_9928 as f64) - self.g_S_6386.r().d[10].get()) / 19.0), 8)))));;
                self.f_vl_944_0(x_2_9928, y_4_9918, 3, &self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.32), a_6_9925);
                x_2_9928 = x_2_9928 + 1;
            }
        }
        if tr(self.g_S_6386.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_S_6386.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D_6383.get(), self.g_U_6384.get(), self.g_N_6385.get()], &self.g_SK_6391.get(), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_rainbow_963(&self) {
        let mut a_6688: f64 = f64::NAN;
        let mut cols_6689: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6690: i64 = 0;
        let mut i_6691: i64 = 0;
        let mut r_6692: i64 = 0;
        let mut d_6693: i64 = 0;
        let mut y_6694: i64 = 0;
        a_6688 = (self.g_S_6386.r().d[11].get() * self.g_D_6383.get());
        if (a_6688 < 0.02) {
            return;
        }
        cols_6689 = Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 108.0], [255.0, 184.0, 80.0], [255.0, 240.0, 128.0], [112.0, 216.0, 144.0], [104.0, 176.0, 255.0], [176.0, 136.0, 244.0]]);;
        x_6690 = 0;;
        'l1: while (x_6690 < 92) {
            i_6691 = 0;;
            'l2: while (i_6691 < 6) {
                'c2: {
                    r_6692 = (45 - i_6691);;
                    d_6693 = ((r_6692 * r_6692) - ((x_6690 - 42) * (x_6690 - 42)));;
                    if (d_6693 < 0) {
                        break 'c2;
                    }
                    y_6694 = i64f(m::round((55.0 - m::sqrt((d_6693 as f64)))));;
                    if (y_6694 < (26 + 1)) {
                        self.f_px_942_0(x_6690, y_6694, cols_6689.get(i_6691), (a_6688 * 0.5));
                    }
                }
                i_6691 = i_6691 + 1;
            }
            x_6690 = x_6690 + 1;
        }
    }

    fn f_blit_985_0(&self, s_6897: &R<S13>, off_6898: i64, P_6899: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut p_6902: f64 = f64::NAN;
        let mut v_6903: i64 = 0;
        let mut r_6904: f64 = f64::NAN;
        let mut w_6905: f64 = f64::NAN;
        let mut m_6906: Ta<u8> = <Ta<u8>>::u();
        let mut o_6907: f64 = f64::NAN;
        let mut off_2_10080: f64 = f64::NAN;
        w_6905 = s_6897.w_.get();
        m_6906 = s_6897.m_.get();
        off_2_10080 = self.f_wrap_958_1(off_6898, w_6905);;
        y_6900 = 0;;
        'l1: while ((y_6900 as f64) < s_6897.h_.get()) {
            p_6902 = (((s_6897.y0_.get() + (y_6900 as f64)) * 128.0) * 3.0);;
            r_6904 = ((y_6900 as f64) * w_6905);;
            o_6907 = off_2_10080;;
            x_6901 = 0;;
            'l2: while (x_6901 < 128) {
                v_6903 = (m_6906.getif((r_6904 + o_6907)) * 3);;
                if (v_6903 != 0) {
                    l_g_fb_5.setf(p_6902, P_6899.get(v_6903));;
                    l_g_fb_5.setf((p_6902 + 1.0), P_6899.get((v_6903 + 1)));;
                    l_g_fb_5.setf((p_6902 + 2.0), P_6899.get((v_6903 + 2)));;
                }
                if ({ o_6907 = o_6907 + 1.0; o_6907 } == w_6905) {
                    o_6907 = 0.0;;
                }
                x_6901 = x_6901 + 1; p_6902 = (p_6902 + 3.0);;
            }
            y_6900 = y_6900 + 1;
        }
    }

    fn f_wrap_958_3(&self, v_6642: i64, n_6643: i64) -> f64 {
        return ((((v_6642 as f64) % (n_6643 as f64)) + (n_6643 as f64)) % (n_6643 as f64));
    }

    fn f_at_986_0(&self, o_6908: i64, f_6909: f64, L_6910: i64) -> f64 {
        let mut x_6911: f64 = f64::NAN;
        x_6911 = self.f_wrap_958_3((o_6908 - i64f(m::round((self.g_VS_6414.get() * f_6909)))), L_6910);
        return (if (x_6911 > ((L_6910 - 170) as f64)) { (x_6911 - (L_6910 as f64)) } else { x_6911 });
    }

    fn f_rect_941_2(&self, x_6528: f64, y_6529: i64, w_6530: i64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (y_6529 as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_1(&self, x_6554: f64, y_6555: i64, h_6556: i64, c_6557: &Arr<f64>, a_6558: f64) {
        self.f_rect_941_2(x_6554, y_6555, 1, h_6556, &c_6557, a_6558);
    }

    fn f_px_942_1(&self, x_6544: f64, y_6545: i64, c_6546: &Arr<f64>, a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546.clone();
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = i64f(m::floor(x_6544));;
        y_2_9875 = y_6545;;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546.get(0));;
            l_g_fb_5.set((p_6548 + 1), c_6546.get(1));;
            l_g_fb_5.set((p_6548 + 2), c_6546.get(2));;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546.get(0) - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546.get(1) - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546.get(2) - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_train_987(&self) {
        let mut q_6912: f64 = f64::NAN;
        let mut x_6913: i64 = 0;
        let mut i_6914: i64 = 0;
        let mut c_6915: Arr<f64> = <Arr<f64>>::u();
        let mut l_6916: Arr<f64> = <Arr<f64>>::u();
        let mut X_6917: i64 = 0;
        let mut X_2_10086: f64 = f64::NAN;
        q_6912 = self.f_wrap_958_2(((self.g_t_6387.get() * 4.2) + 60.0), 190);
        x_6913 = i64f(m::round((130.0 - q_6912)));
        c_6915 = self.f_A_954(&Arr::of(vec![244.0, 112.0, 92.0]), 0.6);
        l_6916 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![220.0, 236.0, 244.0]), 0.6), &Arr::of(vec![255.0, 220.0, 128.0]), self.g_NLIT_6405.get());
        i_6914 = 0;;
        'l1: while (i_6914 < 22) {
            'c1: {
                X_6917 = (x_6913 + i_6914);;
                if ((((X_6917 < 8) || (X_6917 > 124)) || ((X_6917 > 34) && (X_6917 < 46))) || ((X_6917 > 78) && (X_6917 < 88))) {
                    break 'c1;
                }
                X_2_10086 = self.f_at_986_0(X_6917, 0.1, 300);;
                if ((i_6914 % 6) == 5) {
                    break 'c1;
                }
                self.f_vl_944_1(X_2_10086, 23, 2, &c_6915, f64::NAN);
                if (((i_6914 % 6) > 0) && ((i_6914 % 2) != 0)) {
                    self.f_px_942_1(X_2_10086, 23, &l_6916, f64::NAN);
                }
            }
            i_6914 = i_6914 + 1;
        }
    }

    fn f_path_965_0(&self, x0_6705: i64, a_6706: f64, col_6707: &Arr<f64>) {
        let mut y_6708: i64 = 0;
        let mut q_6709: i64 = 0;
        let mut n_6710: f64 = f64::NAN;
        let mut m_6711: f64 = f64::NAN;
        let mut w_6712: i64 = 0;
        let mut s_6713: f64 = f64::NAN;
        y_6708 = (26 + 1);
        'l1: while (y_6708 < 45) {
            q_6709 = (y_6708 - 26);
            n_6710 = m::sin(((self.g_t_6387.get() * 1.2) + ((y_6708 as f64) * 1.7)));
            m_6711 = m::sin((((self.g_t_6387.get() * 0.9) + ((y_6708 as f64) * 2.9)) + 1.0));
            w_6712 = (5 + i64f(m::round((((q_6709 as f64) * 0.3) + (2.2 * n_6710)))));
            s_6713 = (1.0 - (self.g_chop_6411.get() * 0.35));
            self.f_hl_943_0(i64f(m::round((((x0_6705 as f64) - ((w_6712 as f64) / 2.0)) + (m_6711 * (0.4 + ((q_6709 as f64) * 0.09)))))), y_6708, w_6712, &col_6707, ((a_6706 * 0.85) * s_6713));
            if (((i32i(y_6708) & i32i(1)) != 0) && (m_6711 > 0.0)) {
                self.f_hl_943_0(i64f(m::round((((x0_6705 + (if (n_6710 > 0.0) { 6 } else { (-10) })) as f64) + ((q_6709 as f64) * 0.1)))), y_6708, 4, &col_6707, ((a_6706 * 0.5) * s_6713));
            }
            y_6708 = y_6708 + 1;
        }
    }

    fn f_hl_943_1(&self, x_6549: i64, y_6550: i64, w_6551: i64, c_6552: [f64; 3], a_6553: f64) {
        self.f_rect_941_1(x_6549, y_6550, w_6551, 1, c_6552, a_6553);
    }

    fn f_px_942_2(&self, x_6544: i64, y_6545: i64, c_6546: &Arr<f64>, a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546.clone();
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = x_6544;;
        y_2_9875 = y_6545;;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546.get(0));;
            l_g_fb_5.set((p_6548 + 1), c_6546.get(1));;
            l_g_fb_5.set((p_6548 + 2), c_6546.get(2));;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546.get(0) - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546.get(1) - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546.get(2) - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_wave_966(&self, i_6714: i64) {
        let mut q_6715: f64 = f64::NAN;
        let mut y_6716: i64 = 0;
        let mut z_6717: f64 = f64::NAN;
        let mut u_6718: f64 = f64::NAN;
        let mut x_6719: i64 = 0;
        let mut w_6720: i64 = 0;
        let mut h_6721: f64 = f64::NAN;
        let mut j_6722: i64 = 0;
        let mut f_6723: f64 = f64::NAN;
        let mut e_6724: i64 = 0;
        let mut bd_6725: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6726: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6727: Arr<f64> = <Arr<f64>>::u();
        let mut top_6728: i64 = 0;
        let mut cx_6729: i64 = 0;
        q_6715 = (((i_6714 as f64) + self.f_hsh_938_1(((i_6714 as f64) * 3.7))) / 18.0);
        y_6716 = i64f(m::round((((26 + 4) as f64) + ((q_6715 * q_6715) * 14.0))));
        z_6717 = (0.4 + (q_6715 * 1.1));
        u_6718 = (0.5 + (0.5 * m::sin(((self.g_t_6387.get() * 0.9) + ((i_6714 as f64) * 2.1)))));
        x_6719 = i64f(m::round((self.f_wrap_958_2((((self.f_hsh_938_1(((i_6714 as f64) * 5.1)) * 180.0) + (self.g_S_6386.r().d[2].get() * (0.18 + (0.35 * q_6715)))) + (self.g_t_6387.get() * (7.0 + (6.0 * z_6717)))), 180) - 34.0)));
        w_6720 = i64f(m::round((9.0 + (19.0 * z_6717))));
        h_6721 = ((self.g_chop_6411.get() * (0.35 + (0.65 * u_6718))) * (1.6 + (5.4 * z_6717)));
        if ((self.f_hsh_938_1(((i_6714 as f64) * 9.1)) > (self.g_chop_6411.get() * 1.1)) || (h_6721 < 1.0)) {
            return;
        }
        bd_6725 = self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(1), 0.42);;
        dk_6726 = self.f_mix_939(&self.g_WQ_6394.get(), &Arr::of(vec![16.0, 36.0, 72.0]), 0.42);;
        cr_6727 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7), &self.g_WQ_6394.get(), 0.12);;
        cx_6729 = i64f(m::round(((w_6720 as f64) * 0.7)));;
        j_6722 = 0;;
        'l1: while (j_6722 < w_6720) {
            f_6723 = (if (j_6722 < cx_6729) { m::pow(((j_6722 as f64) / (cx_6729 as f64)), 1.7) } else { (1.0 - (((j_6722 - cx_6729) as f64) / ((w_6720 - cx_6729) as f64))) });;
            e_6724 = i64f(m::round((h_6721 * f_6723)));;
            top_6728 = (y_6716 - e_6724);;
            if (j_6722 < cx_6729) {
                self.f_vl_944_0((x_6719 + j_6722), top_6728, (e_6724 + 1), &bd_6725, f64::NAN);
                if ((e_6724 > 0) && ((j_6722 as f64) > ((cx_6729 as f64) * 0.78))) {
                    self.f_vl_944_0((x_6719 + j_6722), top_6728, (1 + (if ((j_6722 > (cx_6729 - 4)) && (h_6721 > 3.0)) { 1 } else { 0 })), &cr_6727, f64::NAN);
                }
            } else {
                self.f_vl_944_0((x_6719 + j_6722), top_6728, (e_6724 + 1), &dk_6726, f64::NAN);
            }
            j_6722 = j_6722 + 1;
        }
        if (h_6721 > 2.4) {
            self.f_hl_943_0(((x_6719 + cx_6729) - 1), (y_6716 - i64f(m::round(h_6721))), 4, &cr_6727, f64::NAN);
            self.f_px_942_2(((x_6719 + cx_6729) + 3), ((y_6716 - i64f(m::round(h_6721))) + 1), &cr_6727, f64::NAN);
            if ((h_6721 > 4.5) && (u_6718 > 0.6)) {
                self.f_px_942_2(((x_6719 + cx_6729) + 1), ((y_6716 - i64f(m::round(h_6721))) - 1), &cr_6727, f64::NAN);
                self.f_px_942_2(((x_6719 + cx_6729) - 2), ((y_6716 - i64f(m::round(h_6721))) - 2), &cr_6727, f64::NAN);
                self.f_px_942_2(((x_6719 + cx_6729) - 5), ((y_6716 - i64f(m::round(h_6721))) - 1), &cr_6727, f64::NAN);
            }
        }
        self.f_hl_943_0((x_6719 + 2), (y_6716 + 1), (w_6720 - 3), &dk_6726, 0.55);
    }

    fn f_sea_964(&self) {
        let mut y_6695: i64 = 0;
        let mut q_6696: f64 = f64::NAN;
        let mut c_6697: Arr<f64> = <Arr<f64>>::u();
        let mut i_6698: i64 = 0;
        let mut x_6699: i64 = 0;
        let mut top_6701: Arr<f64> = <Arr<f64>>::u();
        let mut deep_6702: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6703: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6704: f64 = f64::NAN;
        let mut y_2_9935: i64 = 0;
        let mut y_3_9936: i64 = 0;
        let mut q_3_9938: f64 = f64::NAN;
        let mut q_4_9939: f64 = f64::NAN;
        let mut i_3_9942: i64 = 0;
        let mut i_4_9943: i64 = 0;
        let mut x_3_9945: f64 = f64::NAN;
        top_6701 = self.f_mix_939(&self.g_SK_6391.r().get(2), &self.g_WQ_6394.get(), 0.5);
        deep_6702 = self.f_mix_939(&self.g_WQ_6394.get(), &Arr::of(vec![16.0, 48.0, 104.0]), (0.12 + (0.1 * self.g_D_6383.get())));
        lt_6703 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        gl_6704 = self.f_clamp_936_0(((self.g_SUN_6398.get() * (self.g_D_6383.get() + self.g_U_6384.get())) + (self.g_MOON_6399.get() * self.g_N_6385.get())), 0, 1);
        y_6695 = (26 + 1);;
        'l1: while (y_6695 < 45) {
            q_6696 = ((i64f(m::floor((m::pow((((y_6695 - 26) as f64) / 18.0), 0.75) * 7.0))) as f64) / 7.0);;
            c_6697 = (if (q_6696 < 0.5) { self.f_mix_939(&top_6701, &self.g_WQ_6394.get(), (q_6696 * 2.0)) } else { self.f_mix_939(&self.g_WQ_6394.get(), &deep_6702, ((q_6696 * 2.0) - 1.0)) });;
            self.f_hl_943_0(0, y_6695, 128, &c_6697, f64::NAN);
            y_6695 = y_6695 + 1;
        }
        self.f_hl_943_0(0, (26 + 1), 128, &self.f_mix_939(&top_6701, &deep_6702, 0.35), 0.5);
        if ((self.g_U_6384.get() * self.g_SUN_6398.get()) > 0.05) {
            self.f_path_965_0(44, (self.g_U_6384.get() * self.g_SUN_6398.get()), &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 240.0, 168.0]), 0.5));
        }
        if ((self.g_N_6385.get() * self.g_MOON_6399.get()) > 0.05) {
            self.f_path_965_0(119, ((self.g_N_6385.get() * self.g_MOON_6399.get()) * 0.9), &self.f_C_1(&Arr::of(vec![220.0, 232.0, 255.0])));
        }
        if ((gl_6704 > 0.05) && (self.g_D_6383.get() > 0.02)) {
            i_6698 = 0;;
            'l2: while (i_6698 < 46) {
                y_2_9935 = ((26 + 2) + i64f(m::floor((self.f_hsh_938_1(((i_6698 as f64) * 7.7)) * 17.0))));;
                x_6699 = i64f(m::floor(((self.f_hsh_938_1(((i_6698 as f64) * 3.3)) * 74.0) + ((self.f_hsh_938_1(((i_6698 as f64) * 9.1)) - 0.5) * 30.0))));;
                q_3_9938 = m::sin(((self.g_t_6387.get() * (0.9 + self.f_hsh_938_0(i_6698))) + ((i_6698 as f64) * 2.4)));;
                if (q_3_9938 > 0.0) {
                    self.f_hl_943_1(x_6699, y_2_9935, ((2 + (i32i((y_2_9935 - 26)) >> (3 & 31))) + (if (self.f_hsh_938_0((i_6698 * 2)) > 0.6) { 2 } else { 0 })), [255.0, 255.0, 255.0], ((((q_3_9938 * 0.85) * gl_6704) * self.g_D_6383.get()) * (1.0 - (self.g_chop_6411.get() * 0.7))));
                }
                i_6698 = i_6698 + 1;
            }
        }
        i_3_9942 = 0;;
        'l3: while (i_3_9942 < 14) {
            q_4_9939 = self.f_hsh_938_1(((i_3_9942 as f64) * 5.7));;
            y_3_9936 = ((26 + 3) + i64f(m::floor((q_4_9939 * 15.0))));;
            x_3_9945 = (self.f_wrap_958_2((((self.f_hsh_938_1(((i_3_9942 as f64) * 3.9)) * 170.0) + (self.g_S_6386.r().d[2].get() * (0.18 + (0.3 * q_4_9939)))) + ((self.g_t_6387.get() * self.g_WD_6400.get()) * 4.0)), 170) - 26.0);;
            self.f_hl_943_0(i64f(m::round(x_3_9945)), y_3_9936, (6 + i64f(m::round((q_4_9939 * 13.0)))), &(if ((i32i(i_3_9942) & i32i(1)) != 0) { lt_6703.clone() } else { deep_6702.clone() }), ((if ((i32i(i_3_9942) & i32i(1)) != 0) { 0.24 } else { 0.3 }) * (1.0 - (self.g_chop_6411.get() * 0.5))));
            i_3_9942 = i_3_9942 + 1;
        }
        if (self.g_chop_6411.get() > 0.04) {
            i_4_9943 = 0;;
            'l4: while (i_4_9943 < 18) {
                if (((i_4_9943 % 3) != 0) || (self.g_chop_6411.get() < 0.8)) {
                    self.f_wave_966(i_4_9943);
                }
                i_4_9943 = i_4_9943 + 1;
            }
        }
    }

    fn f_ship_994(&self) {
        let mut x_6980: i64 = 0;
        let mut y_6981: i64 = 0;
        let mut c_6982: Arr<f64> = <Arr<f64>>::u();
        let mut i_6983: i64 = 0;
        let mut i_2_10115: i64 = 0;
        x_6980 = i64f(m::round(self.g_S_6386.r().d[19].get()));
        y_6981 = 31;
        c_6982 = self.f_mix_939(&self.g_HZC_6397.get(), &self.f_mix_939(&self.g_SK_6391.r().get(0), &Arr::of(vec![64.0, 84.0, 104.0]), 0.75), 0.42);
        if ((x_6980 < (-60)) || (x_6980 > (128 + 10))) {
            return;
        }
        i_6983 = 0;;
        'l1: while (i_6983 < 5) {
            self.f_hl_943_0((x_6980 + i_6983), ((y_6981 - 5) + i_6983), ((54 - (i_6983 * 2)) + (if (i_6983 < 2) { 1 } else { 0 })), &c_6982, f64::NAN);
            i_6983 = i_6983 + 1;
        }
        self.f_hl_943_0((x_6980 - 1), (y_6981 - 6), 9, &c_6982, f64::NAN);
        self.f_rect_941_0((x_6980 + 34), (y_6981 - 12), 14, 7, &c_6982, f64::NAN);
        self.f_rect_941_0((x_6980 + 37), (y_6981 - 15), 8, 3, &c_6982, f64::NAN);
        self.f_rect_941_0((x_6980 + 41), (y_6981 - 18), 4, 3, &c_6982, f64::NAN);
        self.f_vl_944_0((x_6980 + 14), (y_6981 - 14), 9, &c_6982, f64::NAN);
        self.f_vl_944_0((x_6980 + 15), (y_6981 - 14), 9, &c_6982, f64::NAN);
        self.f_glow_947_0((x_6980 + 14), (y_6981 - 14), 5, &Arr::of(vec![255.0, 224.0, 160.0]), 0.5);
        self.f_rect_941_1((x_6980 + 14), (y_6981 - 15), 2, 2, [255.0, 244.0, 208.0], f64::NAN);
        i_2_10115 = 0;;
        'l2: while (i_2_10115 < 3) {
            self.f_rect_941_1(((x_6980 + 36) + (i_2_10115 * 4)), (y_6981 - 10), 2, 2, [255.0, 232.0, 176.0], 0.85);
            i_2_10115 = i_2_10115 + 1;
        }
    }

    fn f_rect_941_3(&self, x_6528: i64, y_6529: f64, w_6530: i64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_2(&self, x_6549: i64, y_6550: f64, w_6551: i64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_3(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_fleet_995(&self) {
        let mut i_6984: i64 = 0;
        let mut j_6985: i64 = 0;
        let mut x_6986: i64 = 0;
        let mut y_6987: i64 = 0;
        let mut h_6988: f64 = f64::NAN;
        let mut c_6989: Arr<f64> = <Arr<f64>>::u();
        let mut q_6990: i64 = 0;
        let mut y_3_10119: i64 = 0;
        i_6984 = 0;;
        'l1: while (i_6984 < 3) {
            'c1: {
                x_6986 = i64f(m::round(self.g_S_6386.r().sl_.r().get(i_6984)));;
                if ((x_6986 < (-8)) || (x_6986 > (128 + 6))) {
                    break 'c1;
                }
                h_6988 = self.g_SAIL_6477.at(i_6984)._1_.get();;
                y_6987 = (29 + i_6984);;
                c_6989 = self.f_A_954(&self.g_SAIL_6477.at(i_6984)._0_.get(), 0.4);;
                j_6985 = 0;;
                'l2: while ((j_6985 as f64) < h_6988) {
                    self.f_hl_943_2((x_6986 - i64f(m::round(((j_6985 as f64) * 0.6)))), (((y_6987 as f64) - h_6988) + (j_6985 as f64)), (1 + i64f(m::round(((j_6985 as f64) * 0.6)))), &c_6989, f64::NAN);
                    j_6985 = j_6985 + 1;
                }
                self.f_hl_943_0((x_6986 - 4), y_6987, 6, &self.f_A_954(&(if ((i32i(i_6984) & i32i(1)) != 0) { Arr::of(vec![76.0, 132.0, 184.0]) } else { Arr::of(vec![208.0, 96.0, 88.0]) }), 0.4), f64::NAN);
                self.f_hl_943_0((x_6986 - 9), (y_6987 + 1), 9, &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.4);
            }
            i_6984 = i_6984 + 1;
        }
        if ((self.g_fl_6412.get() > 0.03) && (self.g_w1_6389.r().d[5].get() > 0.3)) {
            y_3_10119 = (26 + 2);;
            'l3: while (y_3_10119 < 44) {
                q_6990 = (9 + i64f(m::round(((((y_3_10119 - 26) as f64) * 0.5) + (3.0 * m::sin((((y_3_10119 as f64) * 2.3) + self.g_t_6387.get())))))));;
                if (((y_3_10119 * 7) % 5) < 3) {
                    self.f_hl_943_1(((i64f(m::round(self.g_S_6386.r().sfr_.r().fx_.get())) - (i32i(q_6990) >> (1 & 31))) + i64f(m::round((2.0 * m::sin(((y_3_10119 as f64) * 1.7)))))), y_3_10119, q_6990, [255.0, 244.0, 220.0], (0.55 * self.g_fl_6412.get()));
                }
                y_3_10119 = y_3_10119 + 1;
            }
        }
    }

    fn f_boats_993(&self) {
        let mut b_6974: Arr<f64> = <Arr<f64>>::u();
        let mut x_6975: i64 = 0;
        let mut i_6976: i64 = 0;
        let mut l_6977: i64 = 0;
        let mut y_6978: i64 = 0;
        let mut c_6979: i64 = 0;
        let mut x_2_10109: i64 = 0;
        let mut y_3_10111: i64 = 0;
        let mut i_3_10113: i64 = 0;
        b_6974 = self.g_S_6386.r().bo_.get();
        l_6977 = i64f(m::round((self.g_WD_6400.get() * 2.0)));
        x_6975 = i64f(m::round(b_6974.get(0)));;
        if ((x_6975 > (-16)) && (x_6975 < (128 + 12))) {
            y_6978 = (32 + (if (m::sin((self.g_t_6387.get() * 1.1)) > 0.3) { 1 } else { 0 }));;
            i_6976 = 0;;
            'l1: while (i_6976 < 8) {
                self.f_hl_943_0(((x_6975 + 1) + i64f(m::round((((l_6977 * (8 - i_6976)) as f64) / 8.0)))), ((y_6978 - 10) + i_6976), (1 + i64f(m::round(((i_6976 as f64) * 0.6)))), &self.f_A_954(&Arr::of(vec![255.0, 255.0, 255.0]), 0.25), f64::NAN);
                if (i_6976 > 1) {
                    c_6979 = i64f(m::round(((i_6976 as f64) * 0.5)));;
                    self.f_hl_943_0(((x_6975 - c_6979) + i64f(m::round((((l_6977 * (8 - i_6976)) as f64) / 8.0)))), ((y_6978 - 10) + i_6976), c_6979, &self.f_A_954(&Arr::of(vec![255.0, 156.0, 96.0]), 0.25), f64::NAN);
                }
                i_6976 = i_6976 + 1;
            }
            self.f_rect_941_0((x_6975 - 4), (y_6978 - 1), 9, 1, &self.f_A_954(&Arr::of(vec![232.0, 96.0, 76.0]), 0.25), f64::NAN);
            self.f_hl_943_0((x_6975 - 3), y_6978, 7, &self.f_A_954(&Arr::of(vec![244.0, 240.0, 232.0]), 0.25), f64::NAN);
            self.f_hl_943_0((x_6975 - 5), (y_6978 + 1), 12, &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.5);
            if (self.g_NLIT_6405.get() > 0.3) {
                self.f_glow_947_0((x_6975 + l_6977), (y_6978 - 11), 4, &Arr::of(vec![255.0, 184.0, 80.0]), (0.5 * self.g_NLIT_6405.get()));
            }
        }
        x_2_10109 = i64f(m::round(b_6974.get(1)));;
        if ((x_2_10109 > (-22)) && (x_2_10109 < (128 + 14))) {
            y_3_10111 = (34 + (if (m::sin(((self.g_t_6387.get() * 1.4) + 1.0)) > 0.2) { 1 } else { 0 }));;
            self.f_rect_941_0((x_2_10109 - 7), (y_3_10111 - 1), 15, 2, &self.f_A_954(&Arr::of(vec![76.0, 132.0, 184.0]), 0.25), f64::NAN);
            self.f_hl_943_0((x_2_10109 - 8), (y_3_10111 - 2), 4, &self.f_A_954(&Arr::of(vec![76.0, 132.0, 184.0]), 0.25), f64::NAN);
            self.f_hl_943_0((x_2_10109 - 6), (y_3_10111 + 1), 12, &self.f_A_954(&Arr::of(vec![208.0, 96.0, 88.0]), 0.25), f64::NAN);
            self.f_rect_941_0((x_2_10109 + 1), (y_3_10111 - 5), 5, 4, &self.f_A_954(&Arr::of(vec![255.0, 248.0, 236.0]), 0.25), f64::NAN);
            self.f_hl_943_0((x_2_10109 + 2), (y_3_10111 - 4), 3, &self.f_mix_939(&self.f_A_954(&Arr::of(vec![92.0, 124.0, 156.0]), 0.25), &Arr::of(vec![255.0, 216.0, 112.0]), self.g_NLIT_6405.get()), f64::NAN);
            self.f_hl_943_0(x_2_10109, (y_3_10111 - 6), 7, &self.f_A_954(&Arr::of(vec![224.0, 116.0, 84.0]), 0.25), f64::NAN);
            self.f_vl_944_0((x_2_10109 - 3), (y_3_10111 - 9), 8, &self.f_A_954(&Arr::of(vec![168.0, 128.0, 136.0]), 0.25), f64::NAN);
            if ((self.g_NLIT_6405.get() + (self.g_D_6383.get() * self.g_HZ_6396.get())) > 0.2) {
                self.f_rect_941_1((x_2_10109 - 4), (y_3_10111 - 10), 2, 2, [255.0, 240.0, 176.0], self.f_clamp_936_0((self.g_NLIT_6405.get() + self.g_HZ_6396.get()), 0, 1));
                self.f_glow_947_0((x_2_10109 - 3), (y_3_10111 - 9), 6, &Arr::of(vec![255.0, 184.0, 80.0]), (0.4 * self.f_clamp_936_0((self.g_NLIT_6405.get() + self.g_HZ_6396.get()), 0, 1)));
                i_3_10113 = 0;;
                'l2: while (i_3_10113 < 5) {
                    self.f_hl_943_1(((x_2_10109 - 5) + (i32i(i_3_10113) & i32i(1))), ((y_3_10111 + 3) + i_3_10113), (4 - (i32i(i_3_10113) >> (1 & 31))), [255.0, 200.0, 112.0], ((0.6 * self.g_NLIT_6405.get()) * (1.0 - ((i_3_10113 as f64) / 6.0))));
                    i_3_10113 = i_3_10113 + 1;
                }
            }
            self.f_hl_943_0((x_2_10109 - 9), (y_3_10111 + 2), 26, &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.45);
        }
    }

    fn f_bank_992(&self, y_6964: i64, th_6965: i64, sp_6966: f64, sd_6967: i64, a_6968: f64) {
        let mut x_6969: i64 = 0;
        let mut h_6970: i64 = 0;
        let mut c_6972: Arr<f64> = <Arr<f64>>::u();
        let mut u_6973: f64 = f64::NAN;
        c_6972 = self.f_mix_939(&self.g_HZC_6397.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 * self.g_D_6383.get()));
        if (a_6968 < 0.03) {
            return;
        }
        x_6969 = 0;;
        'l1: while (x_6969 < 128) {
            u_6973 = (((x_6969 as f64) - (self.g_V_6413.get() * sp_6966)) - (self.g_t_6387.get() * (2.0 + (sp_6966 * 3.0))));;
            h_6970 = i64f(m::round((((th_6965 as f64) * (0.25 + (0.9 * self.f_n1_949_0((u_6973 / 23.0), sd_6967)))) + (2.0 * self.f_n1_949_0((u_6973 / 5.5), (sd_6967 + 1))))));;
            self.f_vl_944_0(x_6969, (y_6964 - h_6970), h_6970, &c_6972, a_6968);
            self.f_vl_944_0(x_6969, ((y_6964 - h_6970) - 1), 1, &c_6972, (a_6968 * 0.45));
            x_6969 = x_6969 + 1;
        }
    }

    fn f_at_986_1(&self, o_6908: f64, f_6909: f64, L_6910: i64) -> f64 {
        let mut x_6911: f64 = f64::NAN;
        x_6911 = self.f_wrap_958_2((o_6908 - (i64f(m::round((self.g_VS_6414.get() * f_6909))) as f64)), L_6910);
        return (if (x_6911 > ((L_6910 - 170) as f64)) { (x_6911 - (L_6910 as f64)) } else { x_6911 });
    }

    fn f_px_942_3(&self, x_6544: f64, y_6545: f64, c_6546: &Arr<f64>, a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546.clone();
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = i64f(m::floor(x_6544));;
        y_2_9875 = i64f(m::floor(y_6545));;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546.get(0));;
            l_g_fb_5.set((p_6548 + 1), c_6546.get(1));;
            l_g_fb_5.set((p_6548 + 2), c_6546.get(2));;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546.get(0) - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546.get(1) - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546.get(2) - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_rect_941_4(&self, x_6528: f64, y_6529: f64, w_6530: i64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_3(&self, x_6549: f64, y_6550: f64, w_6551: i64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_4(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_falls_991(&self, l_6951: i64) {
        let mut a_6952: f64 = f64::NAN;
        let mut i_6953: i64 = 0;
        let mut e_6954: [f64; 4] = <[f64; 4]>::u();
        let mut x_6955: f64 = f64::NAN;
        let mut k_6956: i64 = 0;
        let mut y_6957: i64 = 0;
        let mut q_6958: f64 = f64::NAN;
        let mut h_6959: i64 = 0;
        let mut m_6960: i64 = 0;
        let mut c_6961: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6962: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6963: Arr<f64> = <Arr<f64>>::u();
        a_6952 = self.g_S_6386.r().d[28].get();
        c_6961 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        c2_6962 = self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);
        c3_6963 = self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.5);
        if (a_6952 < 0.03) {
            return;
        }
        i_6953 = 0;;
        'l1: while (i_6953 < self.g_FALL_6461.r().len()) {
            'c1: {
                e_6954 = self.g_FALL_6461.r().get(i_6953);;
                if (e_6954[0] != (l_6951 as f64)) {
                    break 'c1;
                }
                x_6955 = (if (l_6951 == 1) { self.f_at_986_1(e_6954[1], 0.3, 600) } else { self.f_at_986_1(e_6954[1], 0.6, 900) });;
                if ((x_6955 < -6.0) || (x_6955 > ((128 + 4) as f64))) {
                    break 'c1;
                }
                h_6959 = i64f(m::round(((e_6954[3] - e_6954[2]) * m::min(1.0, (a_6952 * 2.0)))));;
                k_6956 = 1.max(i64f(m::round((((if (l_6951 == 1) { 3 } else { 4 }) as f64) * a_6952))));;
                m_6960 = 0;;
                'l2: while (m_6960 < k_6956) {
                    y_6957 = 0;;
                    'l3: while (y_6957 < h_6959) {
                        'c3: {
                            q_6958 = self.f_n1_949_0((((y_6957 as f64) - (self.g_t_6387.get() * 20.0)) / 3.4), ((i_6953 * 5) + (m_6960 * 11)));;
                            if ((q_6958 < 0.3) && (m_6960 != 1)) {
                                break 'c3;
                            }
                            self.f_px_942_3(((x_6955 + (m_6960 as f64)) + ((if (((y_6957 as f64) > ((h_6959 as f64) * 0.55)) && (m_6960 == (k_6956 - 1))) { 1 } else { 0 }) as f64)), (e_6954[2] + (y_6957 as f64)), &(if (q_6958 > 0.62) { c_6961.clone() } else { (if (q_6958 > 0.42) { c2_6962.clone() } else { c3_6963.clone() }) }), f64::NAN);
                        }
                        y_6957 = y_6957 + 1;
                    }
                    m_6960 = m_6960 + 1;
                }
                if (a_6952 > 0.6) {
                    self.f_hl_943_3((x_6955 - 2.0), (e_6954[3] - 1.0), (k_6956 + 4), &c_6961, 0.6);
                }
            }
            i_6953 = i_6953 + 1;
        }
    }

    fn f_rect_941_5(&self, x_6528: f64, y_6529: i64, w_6530: i64, h_6531: i64, c_6532: [f64; 3], a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532;
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (y_6529 as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532[0];
        g_6542 = c_6532[1];
        b_6543 = c_6532[2];
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_2(&self, x_6554: f64, y_6555: i64, h_6556: i64, c_6557: [f64; 3], a_6558: f64) {
        self.f_rect_941_5(x_6554, y_6555, 1, h_6556, c_6557, a_6558);
    }

    fn f_glow_947_1(&self, cx_6580: f64, cy_6581: i64, r_6582: i64, col_6583: &Arr<f64>, a_6584: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6585: i64 = 0;
        let mut j_6586: i64 = 0;
        let mut d_6587: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut y_6589: i64 = 0;
        let mut p_6590: i64 = 0;
        let mut r2_6591: i64 = 0;
        let mut cx_2_9882: i64 = 0;
        let mut cy_2_9883: i64 = 0;
        let mut col_2_9884: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9888: f64 = f64::NAN;
        if (a_6584 < 0.02) {
            return;
        }
        col_2_9884 = self.f_C_1(&col_6583);;
        cx_2_9882 = i64f(m::round(cx_6580));;
        cy_2_9883 = cy_6581;;
        r2_6591 = (r_6582 * r_6582);
        j_6586 = (-r_6582);;
        'l1: while (j_6586 <= r_6582) {
            'c1: {
                y_6589 = (cy_2_9883 + j_6586);;
                if ((y_6589 < 0) || (y_6589 >= 64)) {
                    break 'c1;
                }
                i_6585 = (-r_6582);;
                'l2: while (i_6585 <= r_6582) {
                    'c2: {
                        x_6588 = (cx_2_9882 + i_6585);;
                        d_6587 = ((i_6585 * i_6585) + (j_6586 * j_6586));;
                        if (((d_6587 > r2_6591) || (x_6588 < 0)) || (x_6588 >= 128)) {
                            break 'c2;
                        }
                        d_2_9888 = (a_6584 * (1.0 - (m::sqrt((d_6587 as f64)) / (r_6582 as f64))));;
                        p_6590 = (((y_6589 * 128) + x_6588) * 3);;
                        l_g_fb_5.set(p_6590, m::min(255.0, ((l_g_fb_5.geti(p_6590) as f64) + (col_2_9884.get(0) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 1)) as f64) + (col_2_9884.get(1) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 2)) as f64) + (col_2_9884.get(2) * d_2_9888))));;
                    }
                    i_6585 = i_6585 + 1;
                }
            }
            j_6586 = j_6586 + 1;
        }
    }

    fn f_lighthouse_988(&self) {
        let mut x_6918: f64 = f64::NAN;
        let mut a_6919: f64 = f64::NAN;
        let mut ph_6920: f64 = f64::NAN;
        let mut c_6921: f64 = f64::NAN;
        let mut q_6922: i64 = 0;
        let mut L_6923: i64 = 0;
        let mut i_6924: i64 = 0;
        x_6918 = self.f_at_986_0(41, 0.3, 600);
        a_6919 = self.g_BEAM_6415.get();
        ph_6920 = ((self.g_t_6387.get() * 6.283185307179586) / 9.0);
        c_6921 = m::cos(ph_6920);
        if (((x_6918 < -90.0) || (x_6918 > ((128 + 90) as f64))) || (a_6919 < 0.03)) {
            return;
        }
        q_6922 = 0;;
        'l1: while (q_6922 < 2) {
            L_6923 = i64f(m::round(((if (q_6922 != 0) { (-c_6921) } else { c_6921 }) * (74.0 + (40.0 * self.g_w1_6389.r().d[3].get())))));;
            i_6924 = 3;;
            'l2: while (i_6924 < L_6923.abs()) {
                self.f_vl_944_2((x_6918 + ((if (L_6923 < 0) { (-i_6924) } else { i_6924 }) as f64)), (4 + i64f(m::round(((i_6924 as f64) * 0.02)))), (2 + i64f(m::round(((i_6924 as f64) * 0.11)))), [255.0, 240.0, 180.0], (((a_6919 * (0.62 + (0.38 * m::abs(c_6921)))) * (1.0 - ((i_6924 as f64) / (L_6923.abs() as f64)))) * (1.0 - ((i_6924 as f64) / 150.0))));
                i_6924 = i_6924 + 1;
            }
            q_6922 = q_6922 + 1;
        }
        self.f_glow_947_1(x_6918, 5, 8, &Arr::of(vec![255.0, 228.0, 156.0]), ((a_6919 * (1.0 - ((0.6 * self.g_w1_6389.r().d[3].get()) * self.g_D_6383.get()))) * (0.55 + (0.35 * m::abs(m::sin(ph_6920))))));
    }

    fn f_rect_941_6(&self, x_6528: f64, y_6529: f64, w_6530: f64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (i64f(m::ceil(w_6530)) as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_4(&self, x_6549: f64, y_6550: f64, w_6551: f64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_6(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_vl_944_3(&self, x_6554: f64, y_6555: f64, h_6556: i64, c_6557: &Arr<f64>, a_6558: f64) {
        self.f_rect_941_4(x_6554, y_6555, 1, h_6556, &c_6557, a_6558);
    }

    fn f_surf_990(&self, x_6938: f64, e_6939: [f64; 4], a_6940: f64, f_6941: &Arr<f64>, i_6942: i64) {
        let mut k_6943: i64 = 0;
        let mut q_6944: f64 = f64::NAN;
        let mut h_6945: f64 = f64::NAN;
        let mut y_6946: i64 = 0;
        let mut j_6947: i64 = 0;
        let mut n_6948: i64 = 0;
        let mut c2_6949: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6950: Arr<f64> = <Arr<f64>>::u();
        c2_6949 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);
        wh_6950 = self.f_mix_939(&f_6941, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        k_6943 = 0;;
        'l1: while (k_6943 < 2) {
            'c1: {
                q_6944 = self.f_wrap_958_2((((self.g_t_6387.get() * 0.27) + ((i_6942 as f64) * 0.37)) + ((k_6943 as f64) * 0.5)), 1);;
                if (q_6944 > 0.55) {
                    break 'c1;
                }
                n_6948 = i64f(m::floor((((self.g_t_6387.get() * 0.27) + ((i_6942 as f64) * 0.37)) + ((k_6943 as f64) * 0.5))));;
                q_6944 = (q_6944 / 0.55);;
                h_6945 = ((((((e_6939[3] * a_6940) * (0.7 + (0.5 * self.f_hsh_938_0(((i_6942 * 3) + k_6943))))) * 4.0) * q_6944) * (1.0 - q_6944)) * (1.0 + (0.4 * self.g_w1_6389.r().d[0].get())));;
                j_6947 = (-7);;
                'l2: while (j_6947 < 10) {
                    'c2: {
                        y_6946 = i64f(m::round((((h_6945 * m::pow((1.0 - (((j_6947 - 1).abs() as f64) / 9.0)), 1.1)) * (0.45 + (0.75 * self.f_n1_949_0(((j_6947 as f64) / 2.7), (n_6948 + (i_6942 * 7)))))) * (if ((j_6947 == (-2)) || (j_6947 == 3)) { 1.15 } else { 1.0 }))));;
                        if (y_6946 < 1) {
                            break 'c2;
                        }
                        self.f_vl_944_3(((x_6938 + ((if (k_6943 != 0) { 2 } else { (-1) }) as f64)) + (j_6947 as f64)), (e_6939[2] - (y_6946 as f64)), y_6946, &c2_6949, f64::NAN);
                        self.f_vl_944_3(((x_6938 + ((if (k_6943 != 0) { 2 } else { (-1) }) as f64)) + (j_6947 as f64)), (e_6939[2] - (y_6946 as f64)), 1.max(i64f(m::round(((y_6946 as f64) * (0.35 + (0.4 * self.f_n1_949_0(((j_6947 as f64) / 1.7), (n_6948 + 3)))))))), &wh_6950, f64::NAN);
                    }
                    j_6947 = j_6947 + 1;
                }
            }
            k_6943 = k_6943 + 1;
        }
    }

    fn f_feet_989(&self) {
        let mut i_6925: i64 = 0;
        let mut e_6926: [f64; 4] = <[f64; 4]>::u();
        let mut x_6927: f64 = f64::NAN;
        let mut q_6929: i64 = 0;
        let mut f_6931: Arr<f64> = <Arr<f64>>::u();
        let mut sa_6932: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6933: Arr<f64> = <Arr<f64>>::u();
        let mut br_6934: f64 = f64::NAN;
        let mut w_6935: f64 = f64::NAN;
        let mut a_6936: f64 = f64::NAN;
        let mut td_6937: f64 = f64::NAN;
        f_6931 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        sa_6932 = self.f_A_954(&Arr::of(vec![236.0, 216.0, 180.0]), 0.35);
        s2_6933 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![212.0, 188.0, 156.0]), 0.35), &self.g_SK_6391.r().get(1), 0.35);
        a_6936 = self.f_clamp_936_0(((self.g_chop_6411.get() - 0.35) * 1.5), 0, 1);
        td_6937 = self.g_S_6386.r().d[27].get();
        i_6925 = 0;;
        'l1: while (i_6925 < self.g_FEET_6460.r().len()) {
            'c1: {
                e_6926 = self.g_FEET_6460.r().get(i_6925);;
                x_6927 = self.f_at_986_1(e_6926[0], 0.3, 600);;
                w_6935 = e_6926[1];;
                if ((x_6927 > ((128 + 30) as f64)) || ((x_6927 + w_6935) < -30.0)) {
                    break 'c1;
                }
                br_6934 = (0.5 + (0.5 * m::sin(((self.g_t_6387.get() * 1.15) + ((i_6925 as f64) * 1.9)))));;
                if (td_6937 > 0.03) {
                    q_6929 = i64f(m::round((td_6937 * 15.0)));;
                    self.f_hl_943_4((x_6927 - (q_6929 as f64)), e_6926[2], (w_6935 + ((q_6929 * 2) as f64)), &sa_6932, f64::NAN);
                    self.f_hl_943_4((x_6927 - (i64f(m::round(((q_6929 as f64) * 1.6))) as f64)), (e_6926[2] + 1.0), (w_6935 + (i64f(m::round(((q_6929 as f64) * 2.8))) as f64)), &s2_6933, f64::NAN);
                    if (td_6937 > 0.6) {
                        self.f_hl_943_3(((x_6927 + 3.0) - (q_6929 as f64)), (e_6926[2] + 1.0), 12, &sa_6932, f64::NAN);
                    }
                }
                self.f_hl_943_4((((x_6927 - 2.0) - (i64f(m::round((br_6934 * 2.0))) as f64)) - (i64f(m::round((td_6937 * 20.0))) as f64)), (e_6926[2] + ((if (td_6937 > 0.5) { 2 } else { 0 }) as f64)), (((w_6935 + 4.0) + (i64f(m::round((br_6934 * 4.0))) as f64)) + (i64f(m::round((td_6937 * 40.0))) as f64)), &f_6931, 0.75);
                self.f_hl_943_3(((x_6927 + 2.0) - (i64f(m::round((br_6934 * 4.0))) as f64)), ((e_6926[2] + 1.0) + ((if (td_6937 > 0.5) { 1 } else { 0 }) as f64)), i64f(m::round((w_6935 * 0.6))), &f_6931, (0.4 * (1.0 - td_6937)));
                if ((a_6936 > 0.05) && tr(e_6926[3])) {
                    self.f_surf_990(x_6927, e_6926, a_6936, &f_6931, i_6925);
                }
            }
            i_6925 = i_6925 + 1;
        }
    }

    fn f_gulls_967(&self) {
        let mut i_6730: i64 = 0;
        let mut g_6731: f64 = f64::NAN;
        let mut e_6732: [f64; 4] = <[f64; 4]>::u();
        let mut x_6733: i64 = 0;
        let mut y_6734: i64 = 0;
        let mut q_6735: f64 = f64::NAN;
        let mut c_6736: Arr<f64> = <Arr<f64>>::u();
        let mut w_6737: i64 = 0;
        let mut u_6738: i64 = 0;
        i_6730 = 0;
        'l1: while (i_6730 < 3) {
            'c1: {
                g_6731 = self.g_S_6386.r().gu_.r().get(i_6730);
                e_6732 = self.g_GUL_6436.get(i_6730);
                x_6733 = i64f(m::round((g_6731 + (m::sin(((self.g_t_6387.get() * 0.5) + e_6732[3])) * 4.0))));
                y_6734 = i64f(m::round((e_6732[1] + (m::sin(((self.g_t_6387.get() * 0.8) + (e_6732[3] * 2.0))) * 2.0))));
                q_6735 = (m::sin(((self.g_t_6387.get() * 4.2) + e_6732[3])) * (if (m::sin(((self.g_t_6387.get() * 0.6) + e_6732[3])) > 0.0) { 1.0 } else { 0.15 }));
                c_6736 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * self.g_D_6383.get()));
                w_6737 = (i32f(e_6732[2]) >> (1 & 31));
                if ((x_6733 < (-8)) || (x_6733 > (128 + 8))) {
                    break 'c1;
                }
                self.f_hl_943_0((x_6733 - 1), y_6734, 3, &c_6736, f64::NAN);
                self.f_px_942_2((x_6733 - 2), y_6734, &self.f_A_954(&Arr::of(vec![240.0, 168.0, 72.0]), f64::NAN), f64::NAN);
                u_6738 = i64f(m::round((q_6735 * 1.6)));;
                self.f_hl_943_0(((x_6733 - w_6737) - 1), ((y_6734 - 1) - u_6738), w_6737, &c_6736, f64::NAN);
                self.f_hl_943_0((x_6733 + 2), ((y_6734 - 1) - u_6738), w_6737, &c_6736, f64::NAN);
                self.f_px_942_2(((x_6733 - w_6737) - 2), (((y_6734 - 1) - (i32i(u_6738) >> (1 & 31))) - u_6738), &self.f_A_954(&Arr::of(vec![140.0, 152.0, 176.0]), f64::NAN), f64::NAN);
                self.f_px_942_2(((x_6733 + w_6737) + 2), (((y_6734 - 1) - (i32i(u_6738) >> (1 & 31))) - u_6738), &self.f_A_954(&Arr::of(vec![140.0, 152.0, 176.0]), f64::NAN), f64::NAN);
            }
            i_6730 = i_6730 + 1;
        }
    }

    fn f_vl_944_4(&self, x_6554: i64, y_6555: i64, h_6556: i64, c_6557: [f64; 3], a_6558: f64) {
        self.f_rect_941_1(x_6554, y_6555, 1, h_6556, c_6557, a_6558);
    }

    fn f_burst_970(&self, b_6770: &R<S19>, a_6771: f64, up_6772: i64) {
        let mut q_6773: f64 = f64::NAN;
        let mut x0_6774: i64 = 0;
        let mut i_6775: i64 = 0;
        let mut j_6776: i64 = 0;
        let mut k_6777: i64 = 0;
        let mut u_6778: f64 = f64::NAN;
        let mut h_6779: f64 = f64::NAN;
        let mut w_6780: f64 = f64::NAN;
        let mut cx_6781: i64 = 0;
        let mut y_6782: i64 = 0;
        let mut n_6783: f64 = f64::NAN;
        let mut p_6784: f64 = f64::NAN;
        let mut e_6785: i64 = 0;
        let mut bt_6786: i64 = 0;
        let mut c_6787: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6788: Arr<f64> = <Arr<f64>>::u();
        let mut bd_6789: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6790: Arr<f64> = <Arr<f64>>::u();
        let mut G_6791: i64 = 0;
        let mut p_3_9972: f64 = f64::NAN;
        let mut w_3_9974: f64 = f64::NAN;
        let mut w_4_9975: f64 = f64::NAN;
        let mut h_3_9977: f64 = f64::NAN;
        let mut h_4_9978: i64 = 0;
        let mut cx_3_9981: f64 = f64::NAN;
        let mut i_3_9983: i64 = 0;
        let mut i_4_9984: i64 = 0;
        let mut u_3_9986: f64 = f64::NAN;
        let mut e_3_9988: f64 = f64::NAN;
        let mut j_3_9990: f64 = f64::NAN;
        let mut y_3_9993: f64 = f64::NAN;
        q_6773 = b_6770.a_.get();
        x0_6774 = i64f(m::round((b_6770.x_.get() - self.g_VS_6414.get())));
        c_6787 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_6788 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), 0.55), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);
        bd_6789 = self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), 0.3);
        dk_6790 = self.f_mix_939(&self.g_WQ_6394.get(), &Arr::of(vec![12.0, 32.0, 64.0]), 0.55);
        G_6791 = 34;
        if (((q_6773 > 2.3) || (x0_6774 < (-40))) || (x0_6774 > (128 + 40))) {
            return;
        }
        if (q_6773 < 0.5) {
            p_6784 = self.f_clamp_936_0(((q_6773 + 1.4) / 1.4), 0, 1);;
            w_6780 = (30.0 + (14.0 * p_6784));;
            h_6779 = (((3.0 + (9.0 * p_6784)) * a_6771) * (if (q_6773 > 0.0) { (1.0 - (q_6773 / 0.5)) } else { self.f_sm_948((p_6784 * 3.0)) }));;
            bt_6786 = i64f(m::round(((37.0 - ((up_6772 as f64) * 0.6)) + (8.0 * p_6784))));;
            cx_6781 = i64f(m::round((((x0_6774 - 16) as f64) + (18.0 * p_6784))));;
            i_6775 = 0;;
            'l1: while ((i_6775 as f64) < w_6780) {
                'c1: {
                    u_6778 = ((i_6775 as f64) / w_6780);;
                    e_6785 = i64f(m::round(((h_6779 * (if (u_6778 < 0.76) { m::pow((u_6778 / 0.76), 1.5) } else { (1.0 - ((u_6778 - 0.76) / 0.24)) })) - (0.6 * self.f_n1_949_0((((i_6775 as f64) / 2.0) + b_6770.n_.get()), 4)))));;
                    if (e_6785 < 1) {
                        break 'c1;
                    }
                    j_6776 = i64f(m::round((((cx_6781 as f64) - (w_6780 * 0.76)) + (i_6775 as f64))));;
                    self.f_vl_944_0(j_6776, (bt_6786 - e_6785), e_6785, &(if (u_6778 < 0.76) { bd_6789.clone() } else { dk_6790.clone() }), f64::NAN);
                    if (u_6778 > 0.42) {
                        self.f_vl_944_0(j_6776, (bt_6786 - e_6785), (if ((u_6778 > 0.66) && (u_6778 < 0.84)) { 2 } else { 1 }), &c_6787, f64::NAN);
                    }
                    if ((u_6778 < 0.7) && ((((i_6775 as f64) + b_6770.n_.get()) % 7.0) < 3.0)) {
                        self.f_px_942_2(j_6776, (bt_6786 - (i32i(e_6785) >> (1 & 31))), &c2_6788, f64::NAN);
                    }
                }
                i_6775 = i_6775 + 1;
            }
            if (h_6779 > 5.0) {
                self.f_hl_943_1((cx_6781 + 1), (bt_6786 - i64f(m::round(h_6779))), 4, [255.0, 255.0, 255.0], f64::NAN);
                self.f_hl_943_0((cx_6781 + 4), ((bt_6786 - i64f(m::round(h_6779))) + 1), 3, &c_6787, f64::NAN);
            }
        }
        if (q_6773 <= 0.0) {
            return;
        }
        k_6777 = 0;;
        'l2: while (k_6777 < 6) {
            'c2: {
                u_3_9986 = vg(&([-1.0, 0.95, (-0.55), 0.6, (-0.12), 0.25]), k_6777);;
                n_6783 = (0.46 + (0.24 * self.f_hsh_938_1((((k_6777 as f64) * 1.7) + b_6770.n_.get()))));;
                h_3_9977 = ((((b_6770.h_.get() * a_6771) * vg(&([0.42, 0.5, 0.72, 0.62, 1.0, 0.8]), k_6777)) * (0.8 + (0.35 * self.f_hsh_938_1((((k_6777 as f64) * 3.1) + b_6770.n_.get()))))) * m::max(0.0, (1.0 - m::sq(((q_6773 - n_6783) / n_6783)))));;
                if ((q_6773 > (n_6783 * 2.0)) || (h_3_9977 < 1.0)) {
                    break 'c2;
                }
                w_3_9974 = vg(&([3.0, 3.0, 3.6, 3.4, 4.2, 3.6]), k_6777);;
                y_6782 = 0;;
                'l3: while ((y_6782 as f64) < h_3_9977) {
                    'c3: {
                        p_3_9972 = ((y_6782 as f64) / h_3_9977);;
                        cx_3_9981 = ((((x0_6774 as f64) + (u_3_9986 * (9.0 + (((15 * y_6782) as f64) / b_6770.h_.get())))) + (9.0 * m::pow(((y_6782 as f64) / b_6770.h_.get()), 1.6))) + (1.2 * (self.f_n1_949_0((((y_6782 as f64) / 2.3) + ((k_6777 * 9) as f64)), 8) - 0.5)));;
                        j_3_9990 = ((w_3_9974 * m::pow((1.0 - p_3_9972), 0.85)) * (0.75 + (0.5 * self.f_n1_949_1((((y_6782 as f64) / 1.9) + ((k_6777 * 4) as f64)), b_6770.n_.get()))));;
                        if ((p_3_9972 > 0.7) && (((y_6782 + k_6777) % 3) == 0)) {
                            break 'c3;
                        }
                        self.f_hl_943_0(i64f(m::round((cx_3_9981 - j_3_9990))), ((43 - up_6772) - y_6782), 1.max(i64f(m::round((j_3_9990 * 2.0)))), &(if ((p_3_9972 > 0.55) || (k_6777 > 3)) { Arr::of(vec![255.0, 255.0, 255.0]) } else { c_6787.clone() }), f64::NAN);
                        if (j_3_9990 > 1.0) {
                            self.f_hl_943_0(i64f(m::round((cx_3_9981 + (j_3_9990 * 0.2)))), ((43 - up_6772) - y_6782), i64f(m::round((j_3_9990 * 0.85))), &c2_6788, f64::NAN);
                        }
                    }
                    y_6782 = y_6782 + 1;
                }
            }
            k_6777 = k_6777 + 1;
        }
        e_3_9988 = (m::min(1.0, (q_6773 / 0.18)) * (if (q_6773 > 0.9) { m::max(0.0, (1.0 - ((q_6773 - 0.9) / 0.9))) } else { 1.0 }));;
        i_3_9983 = (-20);;
        'l4: while (i_3_9983 < 24) {
            h_4_9978 = i64f(m::round((((((5.0 * self.f_n1_949_0((((i_3_9983 as f64) / 1.7) + b_6770.n_.get()), 6)) + 3.0) * m::pow((1.0 - (((i_3_9983 - 2).abs() as f64) / 24.0)), 0.6)) * e_3_9988) * a_6771)));;
            if (h_4_9978 > 0) {
                self.f_vl_944_0((x0_6774 + i_3_9983), ((44 - up_6772) - h_4_9978), h_4_9978, &(if (h_4_9978 > 3) { c2_6788.clone() } else { c_6787.clone() }), f64::NAN);
                self.f_vl_944_4((x0_6774 + i_3_9983), ((44 - up_6772) - h_4_9978), 1.max(i64f(m::round(((h_4_9978 as f64) * 0.6)))), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_3_9983 = i_3_9983 + 1;
        }
        i_4_9984 = 0;;
        'l5: while (i_4_9984 < 16) {
            'c5: {
                w_4_9975 = ((self.f_hsh_938_1((((i_4_9984 as f64) * 3.7) + b_6770.n_.get())) - 0.26) * 28.0);;
                y_3_9993 = ((44.0 - (((25.0 + (24.0 * self.f_hsh_938_1((((i_4_9984 as f64) * 9.1) + b_6770.n_.get())))) * a_6771) * q_6773)) + ((((G_6791 as f64) * q_6773) * q_6773) / 2.0));;
                if ((q_6773 < 0.4) || (y_3_9993 > ((if (up_6772 != 0) { 40 } else { 53 }) as f64))) {
                    break 'c5;
                }
                self.f_vl_944_0(i64f(m::round(((x0_6774 as f64) + (w_4_9975 * q_6773)))), i64f(m::round(y_3_9993)), (1 + (i_4_9984 % 3)), &(if ((i32i(i_4_9984) & i32i(1)) != 0) { c_6787.clone() } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
            }
            i_4_9984 = i_4_9984 + 1;
        }
    }

    fn f_smoke_996(&self) {
        let mut k_6991: i64 = 0;
        let mut i_6992: i64 = 0;
        let mut q_6993: f64 = f64::NAN;
        let mut x_6994: f64 = f64::NAN;
        let mut y_6995: i64 = 0;
        let mut w_6996: f64 = f64::NAN;
        let mut a_6997: f64 = f64::NAN;
        let mut c_6998: Arr<f64> = <Arr<f64>>::u();
        a_6997 = (self.f_clamp_936_0(((self.g_U_6384.get() + self.g_N_6385.get()) + (self.g_D_6383.get() * (((self.g_cv_6407.get() + self.g_slu_6408.get()) + self.g_w1_6389.r().d[10].get()) + self.g_w1_6389.r().d[1].get()))), 0, 1) * (1.0 - self.g_w1_6389.r().d[0].get()));
        c_6998 = self.f_mix_939(&self.g_HZC_6397.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        if (a_6997 < 0.05) {
            return;
        }
        k_6991 = 0;;
        'l1: while (k_6991 < 2) {
            'c1: {
                x_6994 = self.f_at_986_1(vg(&([406.0, 510.0]), k_6991), 0.6, 900);;
                if ((x_6994 < -14.0) || (x_6994 > ((128 + 14) as f64))) {
                    break 'c1;
                }
                y_6995 = (25 - (k_6991 * 3));;
                i_6992 = 0;;
                'l2: while (i_6992 < 13) {
                    q_6993 = ((i_6992 as f64) / 13.0);;
                    w_6996 = ((2.0 + (2.6 * q_6993)) + (1.6 * (self.f_n1_949_0((((i_6992 as f64) / 2.2) - (self.g_t_6387.get() * 1.5)), (k_6991 + 7)) - 0.5)));;
                    self.f_hl_943_0(i64f(m::round(((x_6994 + (((i_6992 as f64) * self.g_WD_6400.get()) * 0.9)) + (((4.5 * (self.f_n1_949_0((((i_6992 as f64) / 4.5) - (self.g_t_6387.get() * 0.8)), (k_6991 + 3)) - 0.5)) * q_6993) * 2.0)))), (y_6995 - i_6992), i64f(m::round(w_6996)), &c_6998, ((a_6997 * 0.62) * (1.0 - (q_6993 * q_6993))));
                    i_6992 = i_6992 + 1;
                }
            }
            k_6991 = k_6991 + 1;
        }
    }

    fn f_at_986_2(&self, o_6908: f64, f_6909: i64, L_6910: i64) -> f64 {
        let mut x_6911: f64 = f64::NAN;
        x_6911 = self.f_wrap_958_2((o_6908 - (i64f(m::round((self.g_VS_6414.get() * (f_6909 as f64)))) as f64)), L_6910);
        return (if (x_6911 > ((L_6910 - 170) as f64)) { (x_6911 - (L_6910 as f64)) } else { x_6911 });
    }

    fn f_pine_968(&self, x_6739: f64, h_6740: f64) {
        let mut b_6741: i64 = 0;
        let mut i_6742: i64 = 0;
        let mut u_6743: f64 = f64::NAN;
        let mut le_6744: f64 = f64::NAN;
        let mut sn_6745: f64 = f64::NAN;
        let mut g1_6746: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6747: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6748: Arr<f64> = <Arr<f64>>::u();
        let mut st_6749: Arr<f64> = <Arr<f64>>::u();
        let mut X_6750: i64 = 0;
        let mut wh_6751: Arr<f64> = <Arr<f64>>::u();
        let mut lx_6752: bool = false;
        let mut y_6753: f64 = f64::NAN;
        let mut n0_6754: f64 = f64::NAN;
        let mut t0_6755: i64 = 0;
        let mut b0_6756: i64 = 0;
        let mut i_2_9962: i64 = 0;
        let mut u_3_9964: f64 = f64::NAN;
        b_6741 = 44;
        le_6744 = (1.0 + (self.g_WD_6400.get() * (3.0 + (4.0 * self.f_gust_956(x_6739)))));
        sn_6745 = self.f_sm_948(self.g_cv_6407.get());
        g1_6746 = self.f_A_954(&Arr::of(vec![88.0, 172.0, 128.0]), f64::NAN);
        g2_6747 = self.f_A_954(&Arr::of(vec![116.0, 196.0, 144.0]), f64::NAN);
        g3_6748 = self.f_A_954(&Arr::of(vec![64.0, 144.0, 124.0]), f64::NAN);
        st_6749 = self.f_A_954(&Arr::of(vec![184.0, 128.0, 132.0]), f64::NAN);
        X_6750 = 0;
        wh_6751 = self.f_A_954(&Arr::of(vec![246.0, 249.0, 255.0]), f64::NAN);
        lx_6752 = (self.g_N_6385.get() > self.g_U_6384.get());
        i_6742 = 0;;
        'l1: while ((i_6742 as f64) < h_6740) {
            u_6743 = ((i_6742 as f64) / h_6740);;
            X_6750 = i64f(m::round((x_6739 + ((le_6744 * u_6743) * u_6743))));;
            self.f_rect_941_0(X_6750, (b_6741 - i_6742), 2, 1, &st_6749, f64::NAN);
            i_6742 = i_6742 + 1;
        }
        y_6753 = ((b_6741 as f64) - h_6740);
        i_2_9962 = (-11);;
        'l2: while (i_2_9962 < 12) {
            'c2: {
                u_3_9964 = (1.0 - (((i_2_9962 * i_2_9962) as f64) / 132.0));;
                n0_6754 = self.f_n1_949_0((((i_2_9962 as f64) / 1.9) + (h_6740 * 3.0)), 41);
                t0_6755 = i64f(m::round((((y_6753 - (3.6 * m::pow(u_3_9964, 0.7))) - (2.6 * n0_6754)) + ((if (i_2_9962 > 4) { 1 } else { 0 }) as f64))));
                b0_6756 = i64f(m::round(((y_6753 + 0.4) + ((2.6 * self.f_n1_949_0((((i_2_9962 as f64) / 1.6) + h_6740), 43)) * u_3_9964))));
                if (b0_6756 < t0_6755) {
                    break 'c2;
                }
                self.f_vl_944_0((X_6750 + i_2_9962), t0_6755, ((b0_6756 - t0_6755) + 1), &g1_6746, f64::NAN);
                self.f_vl_944_0((X_6750 + i_2_9962), (b0_6756 - 1), 2, &g3_6748, f64::NAN);
                self.f_vl_944_0((X_6750 + i_2_9962), t0_6755, (if (sn_6745 > 0.6) { 3 } else { (if ((n0_6754 > 0.45) || (sn_6745 > 0.3)) { 2 } else { 1 }) }), &(if (sn_6745 > 0.3) { wh_6751.clone() } else { g2_6747.clone() }), f64::NAN);
            }
            i_2_9962 = i_2_9962 + 1;
        }
        if (self.g_RIA_6404.get() > 0.1) {
            self.f_hl_943_2((if lx_6752 { (X_6750 + 5) } else { (X_6750 - 10) }), (y_6753 - 1.0), 6, &self.g_RIM_6403.get(), (0.75 * self.g_RIA_6404.get()));
            self.f_hl_943_2((if lx_6752 { (X_6750 + 4) } else { (X_6750 - 9) }), (y_6753 - 2.0), 6, &self.g_RIM_6403.get(), (0.6 * self.g_RIA_6404.get()));
        }
    }

    fn f_cypress_969(&self, x_6757: f64, h_6758: f64) {
        let mut b_6759: i64 = 0;
        let mut i_6760: i64 = 0;
        let mut u_6761: f64 = f64::NAN;
        let mut r_6762: i64 = 0;
        let mut le_6763: f64 = f64::NAN;
        let mut sn_6764: f64 = f64::NAN;
        let mut g1_6765: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6766: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6767: Arr<f64> = <Arr<f64>>::u();
        let mut X_6768: i64 = 0;
        let mut lx_6769: bool = false;
        b_6759 = 44;
        le_6763 = (self.g_WD_6400.get() * (2.4 + (3.0 * self.f_gust_956(x_6757))));
        sn_6764 = self.f_sm_948(self.g_cv_6407.get());
        g1_6765 = self.f_A_954(&Arr::of(vec![72.0, 152.0, 124.0]), f64::NAN);
        g2_6766 = self.f_A_954(&Arr::of(vec![104.0, 180.0, 140.0]), f64::NAN);
        wh_6767 = self.f_A_954(&Arr::of(vec![246.0, 249.0, 255.0]), f64::NAN);
        lx_6769 = (self.g_N_6385.get() > self.g_U_6384.get());
        i_6760 = 0;;
        'l1: while ((i_6760 as f64) < h_6758) {
            u_6761 = ((i_6760 as f64) / h_6758);;
            r_6762 = i64f(m::round((2.9 * m::pow(m::sin((3.141592653589793 * self.f_clamp_936_0((0.08 + (0.88 * u_6761)), 0, 1))), 0.7))));;
            X_6768 = (i64f(m::round((x_6757 + ((le_6763 * u_6761) * u_6761)))) + (if (self.f_hsh_938_1((((i_6760 as f64) * 1.9) + h_6758)) > 0.7) { 1 } else { 0 }));;
            if ((r_6762 > 1) && (self.f_hsh_938_1((((i_6760 as f64) * 2.7) + h_6758)) > 0.62)) {
                r_6762 = r_6762 - 1;
            }
            self.f_hl_943_0((X_6768 - r_6762), (b_6759 - i_6760), ((r_6762 * 2) + 1), &g1_6765, f64::NAN);
            self.f_hl_943_0((X_6768 - r_6762), (b_6759 - i_6760), r_6762, &(if ((sn_6764 > 0.4) && ((i_6760 % 5) > 2)) { wh_6767.clone() } else { g2_6766.clone() }), f64::NAN);
            if (self.g_RIA_6404.get() > 0.1) {
                self.f_px_942_2((if lx_6769 { (X_6768 + r_6762) } else { (X_6768 - r_6762) }), (b_6759 - i_6760), &self.g_RIM_6403.get(), self.g_RIA_6404.get());
            }
            i_6760 = i_6760 + 1;
        }
    }

    fn f_trees_997(&self) {
        let mut i_6999: i64 = 0;
        let mut e_7000: R<S29> = <R<S29>>::u();
        let mut x_7001: f64 = f64::NAN;
        i_6999 = 0;
        'l1: while (i_6999 < self.g_TREES_6480.len()) {
            'c1: {
                e_7000 = self.g_TREES_6480.get(i_6999);
                x_7001 = self.f_at_986_2(e_7000._0_.get(), 1, 1200);
                if ((x_7001 < -16.0) || (x_7001 > ((128 + 14) as f64))) {
                    break 'c1;
                }
                if (e_7000._1_.get() == Sym(114)) {
                    self.f_pine_968(x_7001, e_7000._2_.get());
                } else {
                    self.f_cypress_969(x_7001, e_7000._2_.get());
                }
            }
            i_6999 = i_6999 + 1;
        }
    }

    fn f_blit_985_1(&self, s_6897: &R<S13>, off_6898: f64, P_6899: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut p_6902: f64 = f64::NAN;
        let mut v_6903: i64 = 0;
        let mut r_6904: f64 = f64::NAN;
        let mut w_6905: f64 = f64::NAN;
        let mut m_6906: Ta<u8> = <Ta<u8>>::u();
        let mut o_6907: f64 = f64::NAN;
        let mut off_2_10080: f64 = f64::NAN;
        w_6905 = s_6897.w_.get();
        m_6906 = s_6897.m_.get();
        off_2_10080 = self.f_wrap_958_0(off_6898, w_6905);;
        y_6900 = 0;;
        'l1: while ((y_6900 as f64) < s_6897.h_.get()) {
            p_6902 = (((s_6897.y0_.get() + (y_6900 as f64)) * 128.0) * 3.0);;
            r_6904 = ((y_6900 as f64) * w_6905);;
            o_6907 = off_2_10080;;
            x_6901 = 0;;
            'l2: while (x_6901 < 128) {
                v_6903 = (m_6906.getif((r_6904 + o_6907)) * 3);;
                if (v_6903 != 0) {
                    l_g_fb_5.setf(p_6902, P_6899.get(v_6903));;
                    l_g_fb_5.setf((p_6902 + 1.0), P_6899.get((v_6903 + 1)));;
                    l_g_fb_5.setf((p_6902 + 2.0), P_6899.get((v_6903 + 2)));;
                }
                if ({ o_6907 = o_6907 + 1.0; o_6907 } == w_6905) {
                    o_6907 = 0.0;;
                }
                x_6901 = x_6901 + 1; p_6902 = (p_6902 + 3.0);;
            }
            y_6900 = y_6900 + 1;
        }
    }

    fn f_wetRoad_999(&self, a_7015: f64) {
        let mut x_7016: i64 = 0;
        let mut y_7017: i64 = 0;
        let mut h_7018: f64 = f64::NAN;
        let mut o_7019: f64 = f64::NAN;
        let mut wd_7020: Arr<f64> = <Arr<f64>>::u();
        let mut wt_7021: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10133: i64 = 0;
        wd_7020 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![136.0, 144.0, 168.0]), f64::NAN), &self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.4), 0.3);
        wt_7021 = self.f_mix_939(&self.g_SK_6391.r().get(1), &self.g_SK_6391.r().get(2), 0.6);
        y_7017 = 45;;
        'l1: while (y_7017 < 54) {
            self.f_hl_943_0(0, y_7017, 128, &wd_7020, (0.55 * a_7015));
            y_7017 = y_7017 + 1;
        }
        x_7016 = 0;;
        'l2: while (x_7016 < 128) {
            o_7019 = (self.g_V_6413.get() + (x_7016 as f64));;
            y_2_10133 = 0;;
            'l3: while (y_2_10133 < 3) {
                h_7018 = self.f_n1_949_0((o_7019 / ((11 + (y_2_10133 * 4)) as f64)), (60 + y_2_10133));;
                if (h_7018 > 0.5) {
                    self.f_vl_944_0(x_7016, (46 + (y_2_10133 * 3)), 2, &wt_7021, ((0.75 * a_7015) * m::min(1.0, ((h_7018 - 0.5) * 6.0))));
                }
                y_2_10133 = y_2_10133 + 1;
            }
            x_7016 = x_7016 + 1;
        }
    }

    fn f_slush_1000(&self) {
        let mut x_7022: i64 = 0;
        let mut y_7023: i64 = 0;
        let mut h_7024: f64 = f64::NAN;
        let mut o_7025: f64 = f64::NAN;
        let mut sl_7026: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7027: Arr<f64> = <Arr<f64>>::u();
        sl_7026 = self.f_A_954(&Arr::of(vec![240.0, 246.0, 248.0]), f64::NAN);
        wd_7027 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![136.0, 144.0, 168.0]), f64::NAN), &self.g_SK_6391.r().get(1), 0.3);
        x_7022 = 0;;
        'l1: while (x_7022 < 128) {
            o_7025 = (self.g_V_6413.get() + (x_7022 as f64));;
            y_7023 = 0;;
            'l2: while (y_7023 < 4) {
                h_7024 = self.f_n1_949_0((o_7025 / ((6 + (y_7023 * 2)) as f64)), (90 + y_7023));;
                if (h_7024 > (0.62 - (0.22 * self.g_slu_6408.get()))) {
                    self.f_vl_944_0(x_7022, (45 + i64f(m::round(((y_7023 as f64) * 2.4)))), (if (h_7024 > 0.6) { 2 } else { 1 }), &sl_7026, (0.9 * self.g_slu_6408.get()));
                }
                y_7023 = y_7023 + 1;
            }
            if (x_7022 > (70 + 10)) {
                self.f_hl_943_0(x_7022, 50, 1, &wd_7027, (0.8 * self.g_slu_6408.get()));
            }
            if (x_7022 > (70 + 34)) {
                self.f_hl_943_0(x_7022, 48, 1, &wd_7027, (0.6 * self.g_slu_6408.get()));
            }
            x_7022 = x_7022 + 1;
        }
    }

    fn f_flood_1001(&self) {
        let mut y_7028: i64 = 0;
        let mut i_7029: i64 = 0;
        let mut x_7030: f64 = f64::NAN;
        let mut q_7031: f64 = f64::NAN;
        let mut h_7032: i64 = 0;
        let mut c_7033: Arr<f64> = <Arr<f64>>::u();
        let mut l_7034: Arr<f64> = <Arr<f64>>::u();
        let mut d_7035: Arr<f64> = <Arr<f64>>::u();
        let mut n_7036: i64 = 0;
        let mut y_2_10139: i64 = 0;
        let mut y_3_10140: i64 = 0;
        let mut q_3_10142: f64 = f64::NAN;
        let mut x_3_10144: i64 = 0;
        c_7033 = self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), 0.42);
        l_7034 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        d_7035 = self.f_mix_939(&self.g_WQ_6394.get(), &Arr::of(vec![32.0, 72.0, 88.0]), 0.3);
        n_7036 = i64f(m::round((9.0 * self.g_fld_6409.get())));
        y_7028 = (54 - n_7036);;
        'l1: while (y_7028 < 54) {
            self.f_hl_943_0(0, y_7028, 128, &c_7033, (m::min(1.0, (self.g_fld_6409.get() * 5.0)) * (0.55 + (0.3 * self.g_fld_6409.get()))));
            y_7028 = y_7028 + 1;
        }
        i_7029 = 0;;
        'l2: while (i_7029 < 30) {
            'c2: {
                q_7031 = self.f_hsh_938_1(((i_7029 as f64) * 4.7));;
                y_2_10139 = (45 + i64f(m::floor((q_7031 * 9.0))));;
                if (y_2_10139 < (54 - n_7036)) {
                    break 'c2;
                }
                x_7030 = (self.f_wrap_958_2((((self.f_hsh_938_1(((i_7029 as f64) * 2.3)) * 176.0) - self.g_V_6413.get()) - (self.g_t_6387.get() * (13.0 + (9.0 * q_7031)))), 176) - 26.0);;
                self.f_hl_943_0(i64f(m::round(x_7030)), y_2_10139, (7 + i64f(m::round((q_7031 * 13.0)))), &(if ((i_7029 % 3) != 0) { l_7034.clone() } else { d_7035.clone() }), (0.62 * self.g_fld_6409.get()));
            }
            i_7029 = i_7029 + 1;
        }
        if (self.g_fld_6409.get() > 0.3) {
            x_3_10144 = 0;;
            'l3: while (x_3_10144 < 128) {
                'c3: {
                    q_3_10142 = self.f_wrap_958_2((self.g_V_6413.get() + (x_3_10144 as f64)), 1200);;
                    if (self.f_n1_949_0((q_3_10142 / 6.0), 33) < 0.62) {
                        break 'c3;
                    }
                    h_7032 = i64f(m::round((10.0 * m::min(1.0, ((self.g_fld_6409.get() - 0.3) * 2.0)))));;
                    y_3_10140 = 0;;
                    'l4: while (y_3_10140 < h_7032) {
                        if (self.f_n1_949_0(((((y_3_10140 as f64) - (self.g_t_6387.get() * 15.0)) / 2.6) + (q_3_10142 * 0.7)), 35) > 0.42) {
                            self.f_px_942_2(x_3_10144, (54 + y_3_10140), &(if ((i32f(q_3_10142) & i32i(1)) != 0) { l_7034.clone() } else { c_7033.clone() }), (0.5 * self.g_fld_6409.get()));
                        }
                        y_3_10140 = y_3_10140 + 1;
                    }
                }
                x_3_10144 = x_3_10144 + 1;
            }
        }
    }

    fn f_road_998(&self) {
        let mut x_7002: i64 = 0;
        let mut y_7003: i64 = 0;
        let mut c0_7006: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7007: Arr<f64> = <Arr<f64>>::u();
        let mut ln_7008: Arr<f64> = <Arr<f64>>::u();
        let mut wh_7009: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7010: f64 = f64::NAN;
        let mut k_7011: i64 = 0;
        let mut a_7013: f64 = f64::NAN;
        let mut c_7014: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10130: i64 = 0;
        c0_7006 = self.f_A_954(&Arr::of(vec![200.0, 196.0, 208.0]), f64::NAN);
        c1_7007 = self.f_A_954(&Arr::of(vec![216.0, 212.0, 220.0]), f64::NAN);
        ln_7008 = self.f_A_954(&Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        wh_7009 = self.f_A_954(&Arr::of(vec![248.0, 250.0, 255.0]), f64::NAN);
        sn_7010 = self.f_sm_948(self.g_cv_6407.get());
        if (sn_7010 > 0.0) {
            c0_7006 = self.f_mix_939(&c0_7006, &self.f_mix_939(&wh_7009, &self.g_SK_6391.r().get(0), 0.12), (0.94 * sn_7010));;
            c1_7007 = self.f_mix_939(&c1_7007, &wh_7009, (0.94 * sn_7010));;
            ln_7008 = self.f_mix_939(&ln_7008, &c1_7007, sn_7010);;
        }
        y_7003 = 45;;
        'l1: while (y_7003 < 54) {
            self.f_hl_943_0(0, y_7003, 128, &(if ((y_7003 == 45) || (y_7003 > 51)) { c0_7006.clone() } else { c1_7007.clone() }), f64::NAN);
            y_7003 = y_7003 + 1;
        }
        self.f_hl_943_0(0, 53, 128, &ln_7008, f64::NAN);
        x_7002 = 0;;
        'l2: while (x_7002 < 128) {
            if (self.f_wrap_958_2((self.g_V_6413.get() + (x_7002 as f64)), 16) < 8.0) {
                self.f_px_942_2(x_7002, 47, &ln_7008, f64::NAN);
            }
            x_7002 = x_7002 + 1;
        }
        if (sn_7010 > 0.1) {
            c_7014 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![148.0, 164.0, 200.0]), f64::NAN), &self.g_SK_6391.r().get(0), 0.25);;
            self.f_hl_943_0((70 + 10), 50, 128, &c_7014, (0.85 * sn_7010));
            self.f_hl_943_0((70 + 34), 48, 128, &c_7014, (0.6 * sn_7010));
            self.f_hl_943_0((70 + 10), 51, 128, &c_7014, (0.4 * sn_7010));
        }
        a_7013 = (self.g_wet_6410.get() * (1.0 - self.g_fld_6409.get()));;
        if (a_7013 > 0.03) {
            self.f_wetRoad_999(a_7013);
        }
        if (self.g_slu_6408.get() > 0.03) {
            self.f_slush_1000();
        }
        if (self.g_S_6386.r().d[26].get() > 0.02) {
            k_7011 = 0;;
            'l3: while (k_7011 < 130) {
                if (self.f_hsh_938_1(((k_7011 as f64) * 1.9)) < self.g_S_6386.r().d[26].get()) {
                    x_2_10130 = i64f(m::round(self.f_wrap_958_2(((self.f_hsh_938_1(((k_7011 as f64) * 5.7)) * 1200.0) - self.g_V_6413.get()), 200)));;
                    if (x_2_10130 < 128) {
                        self.f_rect_941_1(x_2_10130, (45 + ((k_7011 * 7) % 9)), (if ((k_7011 % 3) != 0) { 1 } else { 2 }), 1, [255.0, 255.0, 255.0], f64::NAN);
                    }
                }
                k_7011 = k_7011 + 1;
            }
        }
        if (self.g_fld_6409.get() > 0.03) {
            self.f_flood_1001();
        }
    }

    fn f_overrun_971(&self, b_6792: &R<S19>, a_6793: f64) {
        let mut q_6794: f64 = f64::NAN;
        let mut x0_6795: i64 = 0;
        let mut i_6796: i64 = 0;
        let mut x_6797: f64 = f64::NAN;
        let mut u_6798: f64 = f64::NAN;
        let mut k_6799: f64 = f64::NAN;
        let mut w_6800: f64 = f64::NAN;
        let mut c_6801: Arr<f64> = <Arr<f64>>::u();
        q_6794 = b_6792.a_.get();
        x0_6795 = i64f(m::round((b_6792.x_.get() - self.g_VS_6414.get())));
        c_6801 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if ((q_6794 < 0.7) || (q_6794 > 2.3)) {
            return;
        }
        u_6798 = self.f_sm_948(((q_6794 - 0.7) / 0.9));;
        k_6799 = self.f_clamp_936_0(((q_6794 - 1.2) / 1.1), 0, 1);;
        i_6796 = 0;;
        'l1: while ((i_6796 as f64) < (9.0 * u_6798)) {
            w_6800 = (20.0 - ((i_6796 as f64) * 0.8));;
            x_6797 = (-w_6800);;
            'l2: while (x_6797 < w_6800) {
                if (self.f_n1_949_0((((x_6797 / 4.2) + ((i_6796 as f64) * 5.3)) + b_6792.n_.get()), 5) > (((0.42 + (0.5 * k_6799)) + ((0.25 * m::abs(x_6797)) / w_6800)) + (if ((i32i(i_6796) & i32i(1)) != 0) { 0.1 } else { 0.0 }))) {
                    self.f_px_942_1((((x0_6795 as f64) + x_6797) + (i_6796 as f64)), (45 + i_6796), &c_6801, (a_6793 * (0.85 - (0.4 * k_6799))));
                }
                x_6797 = x_6797 + 1.0;
            }
            i_6796 = i_6796 + 1;
        }
    }

    fn f_at_986_3(&self, o_6908: i64, f_6909: i64, L_6910: i64) -> f64 {
        let mut x_6911: f64 = f64::NAN;
        x_6911 = self.f_wrap_958_3((o_6908 - i64f(m::round((self.g_VS_6414.get() * (f_6909 as f64))))), L_6910);
        return (if (x_6911 > ((L_6910 - 170) as f64)) { (x_6911 - (L_6910 as f64)) } else { x_6911 });
    }

    fn f_hl_943_5(&self, x_6549: f64, y_6550: i64, w_6551: i64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_2(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_inlet_1002(&self) {
        let mut i_7037: i64 = 0;
        let mut x_7038: f64 = f64::NAN;
        let mut y_7039: i64 = 0;
        let mut o_7040: i64 = 0;
        let mut l_7041: Arr<f64> = <Arr<f64>>::u();
        l_7041 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        i_7037 = 0;;
        'l1: while (i_7037 < 26) {
            'c1: {
                y_7039 = (56 + (i_7037 % 8));;
                o_7040 = i64f(m::round(((((if (i_7037 < 13) { 386 } else { 868 }) + ((i_7037 % 13) * 9)) as f64) + (3.0 * m::sin(((self.g_t_6387.get() * 0.8) + ((i_7037 * 2) as f64)))))));;
                x_7038 = self.f_at_986_3(o_7040, 1, 1200);;
                if (((((x_7038 < -6.0) || (x_7038 > 128.0)) || (self.f_got_974_0(&self.g_L4_6456.get(), o_7040, (y_7039 as f64)) < 31)) || (self.f_got_974_0(&self.g_L4_6456.get(), (o_7040 + 4), (y_7039 as f64)) < 31)) || (self.f_got_974_0(&self.g_L4_6456.get(), o_7040, (y_7039 as f64)) > 32)) {
                    break 'c1;
                }
                self.f_hl_943_5(x_7038, y_7039, 4, &l_7041, (0.3 + (0.2 * m::sin(((self.g_t_6387.get() * 1.3) + (i_7037 as f64))))));
            }
            i_7037 = i_7037 + 1;
        }
    }

    fn f_tunnelShade_1004(&self) {
        let mut x0_7049: f64 = f64::NAN;
        let mut x_7050: f64 = f64::NAN;
        let mut a_7051: f64 = f64::NAN;
        x0_7049 = self.f_at_986_2(self.g_TUN_6459.r().o_.get(), 1, 1200);
        if ((x0_7049 > 128.0) || (x0_7049 < -104.0)) {
            return;
        }
        x_7050 = m::max(0.0, (x0_7049 + 6.0));;
        'l1: while (x_7050 < m::min(128.0, (x0_7049 + 98.0))) {
            a_7051 = m::min(m::min(1.0, (((x_7050 - x0_7049) - 5.0) / 8.0)), (((x0_7049 + 98.0) - x_7050) / 8.0));;
            self.f_vl_944_2(x_7050, 41, 13, [56.0, 64.0, 104.0], (0.4 * a_7051));
            x_7050 = x_7050 + 1.0;
        }
    }

    fn f_vl_944_5(&self, x_6554: i64, y_6555: f64, h_6556: i64, c_6557: &Arr<f64>, a_6558: f64) {
        self.f_rect_941_3(x_6554, y_6555, 1, h_6556, &c_6557, a_6558);
    }

    fn f_beams_1012(&self) {
        let mut a_7127: f64 = f64::NAN;
        let mut i_7128: i64 = 0;
        let mut y_7129: i64 = 0;
        let mut q_7130: f64 = f64::NAN;
        let mut cy_7131: f64 = f64::NAN;
        let mut hh_7132: f64 = f64::NAN;
        let mut c_7133: Arr<f64> = <Arr<f64>>::u();
        let mut air_7134: f64 = f64::NAN;
        let mut i_2_10202: i64 = 0;
        let mut q_3_10204: f64 = f64::NAN;
        a_7127 = self.g_S_6386.r().d[8].get();
        c_7133 = self.f_C_1(&Arr::of(vec![255.0, 228.0, 160.0]));
        air_7134 = (0.1 + (0.34 * self.f_clamp_936_0((self.g_HZ_6396.get() + (0.4 * (((self.g_pr_6390.r().d[0].get() + self.g_pr_6390.r().d[1].get()) + self.g_pr_6390.r().d[4].get()) + self.g_pr_6390.r().d[3].get()))), 0, 1)));
        if (a_7127 < 0.03) {
            return;
        }
        i_7128 = 1;;
        'l1: while (i_7128 < 50) {
            q_7130 = (1.0 - ((i_7128 as f64) / 50.0));;
            self.f_vl_944_5((70 - i_7128), ((42.0 + self.g_BY_6406.get()) - (i64f(m::round(((i_7128 as f64) * 0.1))) as f64)), (3 + i64f(m::round(((i_7128 as f64) * 0.2)))), &c_7133, (((a_7127 * air_7134) * q_7130) * 1.4));
            i_7128 = i_7128 + 1;
        }
        i_2_10202 = 0;;
        'l2: while (i_2_10202 < 58) {
            q_3_10204 = (m::min(1.0, (((i_2_10202 + 2) as f64) / 12.0)) * m::pow((1.0 - ((i_2_10202 as f64) / 58.0)), 1.1));;
            cy_7131 = (48.0 + m::min(1.6, ((i_2_10202 as f64) * 0.1)));;
            hh_7132 = (1.0 + ((i_2_10202 as f64) * 0.07));;
            y_7129 = 45.max(i64f(m::floor((cy_7131 - hh_7132))));;
            'l3: while (y_7129 <= 53.min(i64f(m::ceil((cy_7131 + hh_7132))))) {
                self.f_px_942_2(((70 - 1) - i_2_10202), y_7129, &c_7133, (((a_7127 * 0.75) * q_3_10204) * m::max(0.0, (1.0 - (m::abs(((y_7129 as f64) - cy_7131)) / (hh_7132 + 1.0))))));
                y_7129 = y_7129 + 1;
            }
            i_2_10202 = i_2_10202 + 1;
        }
    }

    fn f_fogBeam_1009(&self) {
        let mut i_7096: i64 = 0;
        let mut h_7097: i64 = 0;
        let mut q_7098: f64 = f64::NAN;
        let mut a_7099: f64 = f64::NAN;
        a_7099 = self.g_S_6386.r().d[33].get();
        if (a_7099 < 0.03) {
            return;
        }
        i_7096 = 1;;
        'l1: while (i_7096 < 40) {
            q_7098 = (1.0 - ((i_7096 as f64) / 40.0));;
            h_7097 = (2 + i64f(m::round(((i_7096 as f64) * 0.1))));;
            self.f_vl_944_4((70 - i_7096), (47 + i64f(m::round(((i_7096 as f64) * 0.05)))), h_7097, [255.0, 216.0, 80.0], ((a_7099 * 0.62) * q_7098));
            i_7096 = i_7096 + 1;
        }
    }

    fn f_R_955(&self, col_6630: &Arr<f64>, L_6631: f64) -> Arr<f64> {
        let mut k_6632: i64 = 0;
        let mut m_6633: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut e_6634: Arr<f64> = <Arr<f64>>::u();
        let mut l_6635: f64 = f64::NAN;
        let mut e_2_9904: Arr<f64> = <Arr<f64>>::u();
        k_6632 = (if tr(L_6631) { i64f(m::round((L_6631 * 8.0))) } else { 0 });
        m_6633 = { let t0 = self.g_RC_6402.r().get((k_6632 as f64)); if t0.some() { t0 } else { { let t1 = self.g_RC_6402.get(); let t2 = k_6632; let t3 = <NMap<Arr<f64>>>::of(); t1.set((t2 as f64), t3.clone()); t3 } } };
        e_6634 = m_6633.get(ckey(&col_6630.clone().slice(f64::NAN, f64::NAN).arr3()));
        if e_6634.clone().some() {
            return e_6634.clone();
        }
        e_2_9904 = self.f_C_1(&col_6630);;
        l_6635 = (((k_6632 as f64) / 8.0) * self.g_LMP_6395.get());
        return { let t4 = col_6630.clone(); let t5 = Arr::<f64>::of(vec![m::min(255.0, (e_2_9904.get(0) * ((self.g_DAMB_6393.r().get(0) / 255.0) + (0.5 * l_6635)))), m::min(255.0, (e_2_9904.get(1) * ((self.g_DAMB_6393.r().get(1) / 255.0) + (0.36 * l_6635)))), m::min(255.0, (e_2_9904.get(2) * ((self.g_DAMB_6393.r().get(2) / 255.0) + (0.14 * l_6635))))]); m_6633.set(ckey(&t4.slice(f64::NAN, f64::NAN).arr3()), t5.clone()); t5 };
    }

    fn f_rect_941_7(&self, x_6528: f64, y_6529: i64, w_6530: f64, h_6531: i64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (y_6529 as f64);
        x1_6536 = (x0_6534 + (i64f(m::ceil(w_6530)) as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_6(&self, x_6549: f64, y_6550: i64, w_6551: f64, c_6552: &Arr<f64>, a_6553: f64) {
        self.f_rect_941_7(x_6549, y_6550, w_6551, 1, &c_6552, a_6553);
    }

    fn f_rect_941_8(&self, x_6528: i64, y_6529: f64, w_6530: i64, h_6531: f64, c_6532: &Arr<f64>, a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532.clone();
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (i64f(m::ceil(h_6531)) as f64));
        r_6541 = c_6532.get(0);
        g_6542 = c_6532.get(1);
        b_6543 = c_6532.get(2);
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_6(&self, x_6554: i64, y_6555: f64, h_6556: f64, c_6557: &Arr<f64>, a_6558: f64) {
        self.f_rect_941_8(x_6554, y_6555, 1, h_6556, &c_6557, a_6558);
    }

    fn f_px_942_4(&self, x_6544: i64, y_6545: f64, c_6546: &Arr<f64>, a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546.clone();
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = x_6544;;
        y_2_9875 = i64f(m::floor(y_6545));;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546.get(0));;
            l_g_fb_5.set((p_6548 + 1), c_6546.get(1));;
            l_g_fb_5.set((p_6548 + 2), c_6546.get(2));;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546.get(0) - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546.get(1) - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546.get(2) - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_luggage_1006(&self, L_7068: f64, b_7069: f64) {
        let mut x_7070: i64 = 0;
        let mut y_7071: f64 = f64::NAN;
        let mut i_7072: i64 = 0;
        let mut k_7073: i64 = 0;
        let mut n_7074: i64 = 0;
        let mut c1_7075: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7076: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7077: Arr<f64> = <Arr<f64>>::u();
        let mut h_7078: f64 = f64::NAN;
        let mut q_7079: f64 = f64::NAN;
        let mut k_2_10164: i64 = 0;
        let mut k_3_10165: i64 = 0;
        let mut h_3_10167: f64 = f64::NAN;
        let mut i_3_10169: i64 = 0;
        x_7070 = (70 + self.g_LN_6417.get());
        y_7071 = (33.0 + b_7069);
        n_7074 = i64f(m::round((self.g_S_6386.r().d[29].get() * 17.0)));
        c1_7075 = self.f_R_955(&Arr::of(vec![255.0, 240.0, 192.0]), L_7068);
        c2_7076 = self.f_R_955(&Arr::of(vec![248.0, 208.0, 120.0]), L_7068);
        c3_7077 = self.f_R_955(&Arr::of(vec![204.0, 152.0, 88.0]), L_7068);
        self.f_hl_943_2((x_7070 + 14), (y_7071 - 1.0), 14, &self.f_R_955(&Arr::of(vec![168.0, 180.0, 200.0]), L_7068), f64::NAN);
        self.f_rect_941_3((x_7070 + 15), (y_7071 - 5.0), 7, 4, &self.f_R_955(&Arr::of(vec![64.0, 168.0, 168.0]), L_7068), f64::NAN);
        self.f_hl_943_2((x_7070 + 15), (y_7071 - 5.0), 7, &self.f_R_955(&Arr::of(vec![116.0, 204.0, 196.0]), L_7068), f64::NAN);
        self.f_vl_944_5((x_7070 + 18), (y_7071 - 5.0), 4, &self.f_R_955(&Arr::of(vec![255.0, 240.0, 200.0]), L_7068), f64::NAN);
        self.f_rect_941_3((x_7070 + 23), (y_7071 - 4.0), 5, 3, &self.f_R_955(&Arr::of(vec![244.0, 144.0, 72.0]), L_7068), f64::NAN);
        self.f_hl_943_2((x_7070 + 23), (y_7071 - 4.0), 5, &self.f_R_955(&Arr::of(vec![255.0, 184.0, 120.0]), L_7068), f64::NAN);
        k_7073 = 0;;
        'l1: while (k_7073 < n_7074) {
            h_7078 = self.g_TOP_6493.get(k_7073);;
            self.f_vl_944_6(((x_7070 + 13) + k_7073), (y_7071 + h_7078), (-h_7078), &(if (((k_7073 == 5) || (k_7073 == 11)) || (k_7073 > 14)) { c3_7077.clone() } else { c2_7076.clone() }), f64::NAN);
            self.f_vl_944_5(((x_7070 + 13) + k_7073), (y_7071 + h_7078), (if (k_7073 > 14) { 1 } else { 2 }), &c1_7075, f64::NAN);
            k_7073 = k_7073 + 1;
        }
        if (n_7074 < 17) {
            self.f_rect_941_3(((x_7070 + 12) + n_7074), (y_7071 - 3.0), 2, 3, &c2_7076, f64::NAN);
            self.f_hl_943_2(((x_7070 + 12) + n_7074), (y_7071 - 3.0), 2, &c1_7075, f64::NAN);
        }
        if (self.g_S_6386.r().d[30].get() > 0.05) {
            k_2_10164 = i64f(m::round((6.0 * self.g_S_6386.r().d[30].get())));;
            i_7072 = 0;;
            'l2: while (i_7072 < k_2_10164) {
                h_3_10167 = vg(&([5.0, 4.0, 4.0, 3.0, 2.0, 1.0]), i_7072);;
                q_7079 = ((y_7071 - 4.0) + (i64f(m::round((((i_7072 as f64) * 0.35) + ((m::sin(((self.g_t_6387.get() * 8.0) - ((i_7072 as f64) * 0.7))) * (i_7072 as f64)) * 0.32)))) as f64));;
                self.f_vl_944_6(((x_7070 + 28) + i_7072), q_7079, h_3_10167, &c2_7076, f64::NAN);
                self.f_px_942_4(((x_7070 + 28) + i_7072), q_7079, &c1_7075, f64::NAN);
                if (i_7072 == 3) {
                    self.f_px_942_4(((x_7070 + 28) + i_7072), ((q_7079 + h_3_10167) - 1.0), &c3_7077, f64::NAN);
                }
                i_7072 = i_7072 + 1;
            }
        }
        if (self.g_S_6386.r().d[31].get() > 0.05) {
            k_3_10165 = i64f(m::round(((4.0 + (5.0 * self.f_gust_956(100.0))) * self.g_S_6386.r().d[31].get())));;
            i_3_10169 = 0;;
            'l3: while (i_3_10169 < k_3_10165) {
                self.f_px_942_4(((x_7070 + 28) + i_3_10169), ((y_7071 - 3.0) + (i64f(m::round((m::sin(((self.g_t_6387.get() * 7.0) - ((i_3_10169 as f64) * 0.9))) * m::min(1.6, (0.3 + ((i_3_10169 as f64) * 0.25)))))) as f64)), &self.f_R_955(&Arr::of(vec![255.0, 244.0, 220.0]), L_7068), f64::NAN);
                i_3_10169 = i_3_10169 + 1;
            }
        }
    }

    fn f_rect_941_9(&self, x_6528: i64, y_6529: f64, w_6530: i64, h_6531: i64, c_6532: [f64; 3], a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532;
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532[0];
        g_6542 = c_6532[1];
        b_6543 = c_6532[2];
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_7(&self, x_6549: i64, y_6550: f64, w_6551: i64, c_6552: [f64; 3], a_6553: f64) {
        self.f_rect_941_9(x_6549, y_6550, w_6551, 1, c_6552, a_6553);
    }

    fn f_px_942_5(&self, x_6544: i64, y_6545: f64, c_6546: [f64; 3], a_6547: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6546 = c_6546;
        let mut p_6548: i64 = 0;
        let mut x_2_9874: i64 = 0;
        let mut y_2_9875: i64 = 0;
        x_2_9874 = x_6544;;
        y_2_9875 = i64f(m::floor(y_6545));;
        if (((((x_2_9874 as f64) < self.g_clip_6.x0_.get()) || ((x_2_9874 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_9875 as f64) < self.g_clip_6.y0_.get())) || ((y_2_9875 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        p_6548 = (((y_2_9875 * 128) + x_2_9874) * 3);
        if (a_6547.is_nan() || (a_6547 >= 1.0)) {
            l_g_fb_5.set(p_6548, c_6546[0]);;
            l_g_fb_5.set((p_6548 + 1), c_6546[1]);;
            l_g_fb_5.set((p_6548 + 2), c_6546[2]);;
        } else {
            if (a_6547 > 0.0) {
                { let t0 = p_6548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6546[0] - (l_g_fb_5.geti(p_6548) as f64)) * a_6547)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6546[1] - (l_g_fb_5.geti((p_6548 + 1)) as f64)) * a_6547)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6546[2] - (l_g_fb_5.geti((p_6548 + 2)) as f64)) * a_6547)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_shine_1007(&self, b_7080: f64) {
        let mut j_7081: i64 = 0;
        let mut i_7082: i64 = 0;
        let mut q_7083: f64 = f64::NAN;
        let mut a_7084: f64 = f64::NAN;
        a_7084 = (self.g_w1_6389.r().d[7].get() * (((self.g_D_6383.get() * 0.75) + (self.g_U_6384.get() * 0.55)) + (self.g_N_6385.get() * 0.35)));
        if (a_7084 < 0.04) {
            return;
        }
        self.f_hl_943_7((70 + 10), (((33 + 9) as f64) + b_7080), 19, [255.0, 232.0, 220.0], (a_7084 * 0.45));
        self.f_hl_943_7(((70 + 14) + self.g_LN_6417.get()), (33.0 + b_7080), 13, [255.0, 255.0, 255.0], (a_7084 * 0.6));
        q_7083 = (self.f_wrap_958_2((self.g_t_6387.get() * 16.0), 100) - 6.0);;
        j_7081 = 9;;
        'l1: while (j_7081 < 14) {
            i_7082 = 0;;
            'l2: while (i_7082 < 5) {
                if (self.st.char_at(self.g_CAR_6491.get(j_7081), ((((i64f(m::floor(q_7083)) - j_7081) + 9) + i_7082) as f64)) == Sym(84)) {
                    self.f_px_942_5(((((70 + i64f(m::floor(q_7083))) - j_7081) + 9) + i_7082), (((33 + j_7081) as f64) + b_7080), [255.0, 250.0, 240.0], (a_7084 * (if (i_7082 == 4) { 0.35 } else { (if (i_7082 == 3) { 0.0 } else { 0.7 }) })));
                }
                i_7082 = i_7082 + 1;
            }
            j_7081 = j_7081 + 1;
        }
    }

    fn f_line_946(&self, x0_6567: i64, y0_6568: f64, x1_6569: i64, y1_6570: f64, c_6571: &Arr<f64>, a_6572: f64) {
        let mut dx_6573: i64 = 0;
        let mut dy_6574: i64 = 0;
        let mut sx_6575: i64 = 0;
        let mut sy_6576: i64 = 0;
        let mut e_6577: i64 = 0;
        let mut n_6578: i64 = 0;
        let mut q_6579: i64 = 0;
        let mut x0_2_9877: i64 = 0;
        let mut y0_2_9878: i64 = 0;
        let mut x1_2_9879: i64 = 0;
        let mut y1_2_9880: i64 = 0;
        x0_2_9877 = x0_6567;;
        y0_2_9878 = i64f(m::round(y0_6568));;
        x1_2_9879 = x1_6569;;
        y1_2_9880 = i64f(m::round(y1_6570));;
        dx_6573 = (x1_2_9879 - x0_2_9877).abs();
        dy_6574 = (-((y1_2_9880 - y0_2_9878).abs()));
        sx_6575 = (if (x0_2_9877 < x1_2_9879) { 1 } else { (-1) });
        sy_6576 = (if (y0_2_9878 < y1_2_9880) { 1 } else { (-1) });
        e_6577 = (dx_6573 + dy_6574);
        n_6578 = 0;
        'l1: loop {
            self.f_px_942_2(x0_2_9877, y0_2_9878, &c_6571, a_6572);
            if (((x0_2_9877 == x1_2_9879) && (y0_2_9878 == y1_2_9880)) || ({ let o_ = n_6578; n_6578 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            q_6579 = (2 * e_6577);;
            if (q_6579 >= dy_6574) {
                e_6577 = (e_6577 + dy_6574);;
                x0_2_9877 = (x0_2_9877 + sx_6575);;
            }
            if (q_6579 <= dx_6573) {
                e_6577 = (e_6577 + dx_6573);;
                y0_2_9878 = (y0_2_9878 + sy_6576);;
            }
        }
    }

    fn f_panes_1010(&self) {
        let mut i_7100: i64 = 0;
        let mut j_7101: i64 = 0;
        let mut r_7102: Sym = Sym(0);
        let mut y_7103: i64 = 0;
        let mut c_7104: Arr<f64> = <Arr<f64>>::u();
        let mut u_7105: f64 = f64::NAN;
        let mut hx_7106: f64 = f64::NAN;
        let mut tr_7107: bool = false;
        let mut b_7108: f64 = f64::NAN;
        let mut s0_7109: Arr<f64> = <Arr<f64>>::u();
        let mut s1_7110: Arr<f64> = <Arr<f64>>::u();
        let mut se_7111: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7112: Arr<f64> = <Arr<f64>>::u();
        let mut tc_7113: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7114: Arr<f64> = <Arr<f64>>::u();
        let mut w_7115: f64 = f64::NAN;
        let mut dr_7116: Arr<f64> = <Arr<f64>>::u();
        let mut lit_7117: f64 = f64::NAN;
        let mut j_2_10187: i64 = 0;
        let mut i_3_10190: i64 = 0;
        let mut u_3_10192: f64 = f64::NAN;
        let mut u_4_10193: f64 = f64::NAN;
        let mut hx_2_10194: f64 = f64::NAN;
        let mut y_3_10198: i64 = 0;
        b_7108 = self.g_BY_6406.get();
        s0_7109 = self.f_mix_939(&self.f_mix_939(&self.g_SK_6391.r().get(0), &self.g_SK_6391.r().get(1), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), (0.16 * self.g_D_6383.get()));
        s1_7110 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
        se_7111 = self.f_mix_939(&self.g_WQ_6394.get(), &Arr::of(vec![40.0, 72.0, 120.0]), 0.18);
        s2_7112 = self.f_mix_939(&se_7111, &self.g_SK_6391.r().get(2), 0.35);
        tc_7113 = self.f_mix_939(&self.f_A_954(&Arr::of(vec![72.0, 144.0, 124.0]), f64::NAN), &se_7111, 0.55);
        gl_7114 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        w_7115 = self.f_clamp_936_0((((self.g_pr_6390.r().d[0].get() + self.g_pr_6390.r().d[1].get()) + self.g_pr_6390.r().d[2].get()) + self.g_pr_6390.r().d[3].get()), 0, 1);
        dr_7116 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        lit_7117 = (self.g_NLIT_6405.get() * (1.0 - self.g_HZ_6396.get()));
        j_7101 = 3;;
        'l1: while (j_7101 < 8) {
            r_7102 = self.g_CAR_6491.get(j_7101);;
            i_7100 = 8;;
            'l2: while (i_7100 < 36) {
                'c2: {
                    if (self.st.char_at(r_7102, (i_7100 as f64)) != Sym(89)) {
                        break 'c2;
                    }
                    u_7105 = ((i_7100 as f64) - (self.g_VS_6414.get() * 0.55));;
                    hx_7106 = (5.4 - ((2.6 * self.f_n1_949_0((u_7105 / 11.0), 71)) * (if (self.f_n1_949_0((u_7105 / 37.0), 72) > 0.42) { 1.0 } else { 0.2 })));;
                    tr_7107 = ((j_7101 > 3) && (m::abs((self.f_wrap_958_2(u_7105, 31) - 15.0)) < (((j_7101 as f64) - 2.6) * 0.62)));;
                    y_7103 = j_7101;;
                    c_7104 = (if ((y_7103 as f64) < hx_7106) { (if (y_7103 < 4) { s0_7109.clone() } else { s1_7110.clone() }) } else { (if tr_7107 { tc_7113.clone() } else { (if (y_7103 == 7) { s2_7112.clone() } else { se_7111.clone() }) }) });;
                    if (tr_7107 && (y_7103 > 3)) {
                        c_7104 = tc_7113.clone();;
                    }
                    if (((lit_7117 > 0.3) && (y_7103 == 6)) && (self.f_hsh_938_1(((i64f(m::floor((u_7105 / 2.0))) as f64) * 3.3)) > 0.86)) {
                        c_7104 = self.f_mix_939(&c_7104, &Arr::of(vec![255.0, 208.0, 112.0]), lit_7117);;
                    }
                    hx_2_10194 = self.f_wrap_958_2((((i_7100 + j_7101) as f64) + (self.g_VS_6414.get() * (-0.9))), 46);;
                    if (hx_2_10194 < 2.0) {
                        c_7104 = self.f_mix_939(&c_7104, &gl_7114, 0.8);;
                    } else {
                        if ((hx_2_10194 > 4.0) && (hx_2_10194 < 5.0)) {
                            c_7104 = self.f_mix_939(&c_7104, &gl_7114, 0.5);;
                        }
                    }
                    self.f_px_942_4((70 + i_7100), (((33 + j_7101) as f64) + b_7108), &c_7104, f64::NAN);
                }
                i_7100 = i_7100 + 1;
            }
            j_7101 = j_7101 + 1;
        }
        if (w_7115 > 0.1) {
            i_3_10190 = 0;;
            'l3: while (i_3_10190 < 9) {
                u_3_10192 = self.f_wrap_958_2(((self.g_t_6387.get() * 0.7) + ((i_3_10190 as f64) * 0.37)), 1);;
                j_2_10187 = (3 + i64f(m::floor((u_3_10192 * 5.0))));;
                y_3_10198 = ((13 + ((i_3_10190 * 7) % 18)) + i64f(m::round((u_3_10192 * 2.0))));;
                if ((self.st.char_at(self.g_CAR_6491.get(j_2_10187), (y_3_10198 as f64)) == Sym(89)) && (self.f_hsh_938_0(i_3_10190) < w_7115)) {
                    self.f_px_942_4((70 + y_3_10198), (((33 + j_2_10187) as f64) + b_7108), &dr_7116, 0.8);
                }
                i_3_10190 = i_3_10190 + 1;
            }
        }
        u_4_10193 = (0.5 - (0.5 * m::cos(self.g_S_6386.r().d[34].get())));;
        self.f_line_946((70 + 10), (((33 + 7) as f64) + b_7108), ((70 + 9) + i64f(m::round((3.0 * u_4_10193)))), (((33 + (if (u_4_10193 < 0.05) { 5 } else { 4 })) as f64) + b_7108), &self.f_R_955(&Arr::of(vec![64.0, 56.0, 80.0]), 0.0), f64::NAN);
    }

    fn f_rect_941_10(&self, x_6528: f64, y_6529: f64, w_6530: i64, h_6531: i64, c_6532: [f64; 3], a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532;
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (i64f(m::floor(x_6528)) as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (h_6531 as f64));
        r_6541 = c_6532[0];
        g_6542 = c_6532[1];
        b_6543 = c_6532[2];
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_hl_943_8(&self, x_6549: f64, y_6550: f64, w_6551: i64, c_6552: [f64; 3], a_6553: f64) {
        self.f_rect_941_10(x_6549, y_6550, w_6551, 1, c_6552, a_6553);
    }

    fn f_glow_947_2(&self, cx_6580: i64, cy_6581: f64, r_6582: i64, col_6583: &Arr<f64>, a_6584: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6585: i64 = 0;
        let mut j_6586: i64 = 0;
        let mut d_6587: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut y_6589: i64 = 0;
        let mut p_6590: i64 = 0;
        let mut r2_6591: i64 = 0;
        let mut cx_2_9882: i64 = 0;
        let mut cy_2_9883: i64 = 0;
        let mut col_2_9884: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9888: f64 = f64::NAN;
        if (a_6584 < 0.02) {
            return;
        }
        col_2_9884 = self.f_C_1(&col_6583);;
        cx_2_9882 = cx_6580;;
        cy_2_9883 = i64f(m::round(cy_6581));;
        r2_6591 = (r_6582 * r_6582);
        j_6586 = (-r_6582);;
        'l1: while (j_6586 <= r_6582) {
            'c1: {
                y_6589 = (cy_2_9883 + j_6586);;
                if ((y_6589 < 0) || (y_6589 >= 64)) {
                    break 'c1;
                }
                i_6585 = (-r_6582);;
                'l2: while (i_6585 <= r_6582) {
                    'c2: {
                        x_6588 = (cx_2_9882 + i_6585);;
                        d_6587 = ((i_6585 * i_6585) + (j_6586 * j_6586));;
                        if (((d_6587 > r2_6591) || (x_6588 < 0)) || (x_6588 >= 128)) {
                            break 'c2;
                        }
                        d_2_9888 = (a_6584 * (1.0 - (m::sqrt((d_6587 as f64)) / (r_6582 as f64))));;
                        p_6590 = (((y_6589 * 128) + x_6588) * 3);;
                        l_g_fb_5.set(p_6590, m::min(255.0, ((l_g_fb_5.geti(p_6590) as f64) + (col_2_9884.get(0) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 1), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 1)) as f64) + (col_2_9884.get(1) * d_2_9888))));;
                        l_g_fb_5.set((p_6590 + 2), m::min(255.0, ((l_g_fb_5.geti((p_6590 + 2)) as f64) + (col_2_9884.get(2) * d_2_9888))));;
                    }
                    i_6585 = i_6585 + 1;
                }
            }
            j_6586 = j_6586 + 1;
        }
    }

    fn f_dressed_1008(&self, L_7085: f64, b_7086: f64) {
        let mut sn_7087: f64 = f64::NAN;
        let mut w_7088: Arr<f64> = <Arr<f64>>::u();
        let mut g_7089: Arr<f64> = <Arr<f64>>::u();
        let mut i_7090: i64 = 0;
        let mut k_7091: i64 = 0;
        let mut y_7092: i64 = 0;
        let mut x_7093: i64 = 0;
        let mut Y_7094: f64 = f64::NAN;
        let mut j_7095: i64 = 0;
        let mut k_2_10172: i64 = 0;
        let mut k_4_10174: i64 = 0;
        let mut k_5_10175: i64 = 0;
        let mut i_3_10177: i64 = 0;
        let mut i_4_10178: i64 = 0;
        let mut i_5_10179: i64 = 0;
        let mut y_3_10181: f64 = f64::NAN;
        let mut y_4_10182: i64 = 0;
        let mut y_5_10183: f64 = f64::NAN;
        sn_7087 = self.f_sm_948(self.g_cv_6407.get());
        w_7088 = self.f_mix_939(&self.f_R_955(&Arr::of(vec![250.0, 252.0, 255.0]), L_7085), &Arr::of(vec![244.0, 248.0, 255.0]), (0.5 * (self.g_U_6384.get() + self.g_N_6385.get())));
        g_7089 = self.f_mix_939(&self.f_R_955(&Arr::of(vec![164.0, 186.0, 224.0]), L_7085), &Arr::of(vec![192.0, 208.0, 240.0]), (0.4 * (self.g_U_6384.get() + self.g_N_6385.get())));
        x_7093 = (70 + self.g_LN_6417.get());
        Y_7094 = (33.0 + b_7086);
        if (sn_7087 > 0.05) {
            k_7091 = i64f(m::round((sn_7087 * 4.0)));;
            if (k_7091 != 0) {
                i_7090 = 14;;
                'l1: while (i_7090 < 29) {
                    y_7092 = (if (i_7090 < 22) { (-5) } else { (-4) });;
                    self.f_vl_944_5((x_7093 + i_7090), (((Y_7094 + (y_7092 as f64)) + 1.0) - (k_7091.min((if ((i_7090 == 14) || (i_7090 == 28)) { 1 } else { (if ((i_7090 == 15) || (i_7090 == 27)) { 3 } else { (if ((i_7090 > 20) && (i_7090 < 24)) { 3 } else { 4 }) }) })) as f64)), k_7091.min((if ((i_7090 == 14) || (i_7090 == 28)) { 1 } else { (if ((i_7090 == 15) || (i_7090 == 27)) { 3 } else { (if ((i_7090 > 20) && (i_7090 < 24)) { 3 } else { 4 }) }) })), &w_7088, f64::NAN);
                    if ((k_7091 > 3) && (((i_7090 == 17) || (i_7090 == 20)) || (i_7090 == 25))) {
                        self.f_px_942_4((x_7093 + i_7090), ((Y_7094 + (y_7092 as f64)) + 1.0), &w_7088, f64::NAN);
                    }
                    if ((k_7091 > 2) && ((i_7090 % 5) < 2)) {
                        self.f_px_942_4((x_7093 + i_7090), ((Y_7094 + (y_7092 as f64)) + 1.0), &g_7089, f64::NAN);
                    }
                    i_7090 = i_7090 + 1;
                }
            }
            k_2_10172 = i64f(m::round((sn_7087 * 3.0)));;
            if (k_2_10172 != 0) {
                self.f_rect_941_3((x_7093 + 12), ((Y_7094 + 1.0) - (2.min(k_2_10172) as f64)), 2, 2.min(k_2_10172), &w_7088, f64::NAN);
                self.f_rect_941_3((x_7093 + 28), ((Y_7094 + 1.0) - (2.min(k_2_10172) as f64)), 2, 2.min(k_2_10172), &w_7088, f64::NAN);
                self.f_hl_943_2((x_7093 + 11), (Y_7094 + 1.0), 2, &w_7088, f64::NAN);
                self.f_hl_943_2((x_7093 + 30), (Y_7094 + 1.0), 2, &w_7088, f64::NAN);
                if (k_2_10172 > 1) {
                    self.f_hl_943_2((x_7093 + 13), Y_7094, 16, &w_7088, f64::NAN);
                }
                if (k_2_10172 > 2) {
                    self.f_hl_943_2((x_7093 + 13), (Y_7094 + 1.0), 16, &g_7089, f64::NAN);
                }
                self.f_hl_943_2((70 + 3), (Y_7094 + 8.0), 5, &w_7088, f64::NAN);
                self.f_hl_943_2((70 + 34), (Y_7094 + 8.0), 4, &w_7088, f64::NAN);
                if (k_2_10172 > 1) {
                    self.f_hl_943_2((70 + 3), (Y_7094 + 7.0), 4, &w_7088, f64::NAN);
                    self.f_hl_943_2((70 + 1), (Y_7094 + 9.0), 6, &w_7088, f64::NAN);
                    self.f_hl_943_2((70 + 36), (Y_7094 + 9.0), 3, &w_7088, f64::NAN);
                    self.f_hl_943_2((70 + 35), (Y_7094 + 7.0), 2, &w_7088, f64::NAN);
                }
                if (k_2_10172 > 2) {
                    self.f_hl_943_2((70 + 4), (Y_7094 + 10.0), 2, &g_7089, f64::NAN);
                    self.f_px_942_4((70 + 2), (Y_7094 + 10.0), &w_7088, f64::NAN);
                    self.f_px_942_4((70 + 38), (Y_7094 + 10.0), &g_7089, f64::NAN);
                    self.f_hl_943_2((70 + 13), (Y_7094 + 14.0), 14, &g_7089, f64::NAN);
                }
            }
        }
        if (self.g_slu_6408.get() > 0.05) {
            i_3_10177 = 1;;
            'l2: while (i_3_10177 < 39) {
                'c2: {
                    y_3_10181 = self.f_hsh_938_1(((i_3_10177 as f64) * 1.7));;
                    if (y_3_10181 > self.g_slu_6408.get()) {
                        break 'c2;
                    }
                    k_4_10174 = (if ((self.g_slu_6408.get() > 0.6) && (self.f_hsh_938_1(((i64f(m::floor(((i_3_10177 as f64) / 2.0))) as f64) * 3.7)) > 0.45)) { 2 } else { 1 });;
                    if ((i_3_10177 > 11) && (i_3_10177 < 31)) {
                        self.f_vl_944_5((x_7093 + i_3_10177), (Y_7094 + ((if ((i_3_10177 < 13) || (i_3_10177 > 29)) { 1 } else { 0 }) as f64)), k_4_10174, &(if ((i32i(i_3_10177) & i32i(1)) != 0) { w_7088.clone() } else { g_7089.clone() }), f64::NAN);
                    }
                    if ((i_3_10177 > 2) && (i_3_10177 < 38)) {
                        self.f_px_942_4((70 + i_3_10177), (Y_7094 + 8.0), &(if ((i_3_10177 % 3) != 0) { w_7088.clone() } else { g_7089.clone() }), f64::NAN);
                    }
                    if ((i_3_10177 > 11) && (i_3_10177 < 28)) {
                        self.f_vl_944_5((70 + i_3_10177), (Y_7094 + 14.0), k_4_10174, &(if (k_4_10174 > 1) { g_7089.clone() } else { w_7088.clone() }), f64::NAN);
                    }
                    if ((((self.g_S_6386.r().d[29].get() > 0.9) && (i_3_10177 > 13)) && (i_3_10177 < 29)) && (k_4_10174 > 1)) {
                        self.f_px_942_4((x_7093 + i_3_10177), (Y_7094 - 1.0), &w_7088, f64::NAN);
                    }
                    if ((((self.g_S_6386.r().d[29].get() > 0.9) && (i_3_10177 > 13)) && (i_3_10177 < 29)) && (self.f_hsh_938_1(((i64f(m::floor(((i_3_10177 as f64) / 3.0))) as f64) * 5.3)) < (0.62 * self.g_slu_6408.get()))) {
                        self.f_px_942_4((x_7093 + i_3_10177), (Y_7094 + self.g_TOP_6493.get((i_3_10177 - 13))), &w_7088, f64::NAN);
                    }
                    if (((i_3_10177 > 0) && (i_3_10177 < 8)) && (self.g_slu_6408.get() > 0.4)) {
                        self.f_px_942_4((70 + i_3_10177), (Y_7094 + ((if (i_3_10177 < 3) { 10 } else { 9 }) as f64)), &(if ((i32i(i_3_10177) & i32i(1)) != 0) { w_7088.clone() } else { g_7089.clone() }), f64::NAN);
                    }
                    if ((i_3_10177 > 35) && (self.g_slu_6408.get() > 0.5)) {
                        self.f_px_942_4((70 + i_3_10177), (Y_7094 + 9.0), &w_7088, f64::NAN);
                    }
                }
                i_3_10177 = i_3_10177 + 1;
            }
        }
        if (self.g_S_6386.r().d[32].get() > 0.02) {
            i_4_10178 = 3;;
            'l3: while (i_4_10178 < 38) {
                'c3: {
                    k_5_10175 = i64f(m::round(((self.g_S_6386.r().d[32].get() * (if ((i_4_10178 > 14) && (i_4_10178 < 28)) { 2.4 } else { 1.9 })) + ((self.g_S_6386.r().d[32].get() * (self.f_n1_949_0(((i_4_10178 as f64) / 2.3), 88) - 0.5)) * 2.0))));;
                    if !(k_5_10175 != 0) {
                        break 'c3;
                    }
                    if (((i_4_10178 > 6) && (i_4_10178 < 11)) || ((i_4_10178 > 31) && (i_4_10178 < 35))) {
                        break 'c3;
                    }
                    y_4_10182 = (if ((i_4_10178 < 7) || (i_4_10178 > 34)) { 8 } else { (if ((i_4_10178 > 14) && (i_4_10178 < 22)) { (-5) } else { (if ((i_4_10178 > 22) && (i_4_10178 < 28)) { (-4) } else { (if (i_4_10178 == 22) { (-2) } else { (if ((i_4_10178 < 13) || (i_4_10178 > 29)) { 1 } else { 0 }) }) }) }) });;
                    if ((i_4_10178 < 7) || (i_4_10178 > 34)) {
                        k_5_10175 = k_5_10175.min(2);;
                    }
                    j_7095 = 0;
                    'l4: while (j_7095 < k_5_10175) {
                        self.f_px_942_4(((if (y_4_10182 == 8) { 70 } else { x_7093 }) + i_4_10178), (((Y_7094 + (y_4_10182 as f64)) - 1.0) - (j_7095 as f64)), &(if (self.f_hsh_938_1((((i_4_10178 as f64) * 3.1) + ((j_7095 as f64) * 7.7))) > 0.25) { w_7088.clone() } else { g_7089.clone() }), f64::NAN);
                        j_7095 = j_7095 + 1;
                    }
                }
                i_4_10178 = i_4_10178 + 1;
            }
        }
        if (self.g_S_6386.r().d[33].get() > 0.03) {
            self.f_rect_941_3(70, (Y_7094 + 12.0), 2, 2, &self.f_mix_939(&self.f_R_955(&Arr::of(vec![255.0, 224.0, 140.0]), 0.2), &Arr::of(vec![255.0, 232.0, 96.0]), self.g_S_6386.r().d[33].get()), f64::NAN);
            self.f_glow_947_2(70, (Y_7094 + 13.0), 6, &Arr::of(vec![255.0, 200.0, 56.0]), (0.55 * self.g_S_6386.r().d[33].get()));
        }
        if ((self.g_pr_6390.r().d[1].get() > 0.1) || (self.g_pr_6390.r().d[2].get() > 0.1)) {
            i_5_10179 = 0;;
            'l5: while (i_5_10179 < 4) {
                y_5_10183 = self.f_wrap_958_2(((self.g_t_6387.get() * 1.7) + ((i_5_10179 as f64) * 0.29)), 1);;
                if (self.f_hsh_938_0(i_5_10179) < (self.g_pr_6390.r().d[1].get() + (self.g_pr_6390.r().d[2].get() * 0.6))) {
                    self.f_vl_944_3(((x_7093 as f64) + vg(&([30.0, 12.0, 31.0, 11.0]), i_5_10179)), ((Y_7094 - 1.0) + ((y_5_10183 * y_5_10183) * 13.0)), 2, &self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.85);
                }
                i_5_10179 = i_5_10179 + 1;
            }
        }
    }

    fn f_wheel_1011(&self, cx_7118: i64, cy_7119: i64) {
        let mut j_7120: i64 = 0;
        let mut i_7121: i64 = 0;
        let mut d_7122: i64 = 0;
        let mut q_7123: f64 = f64::NAN;
        let mut T_7124: Arr<f64> = <Arr<f64>>::u();
        let mut w_7125: Arr<f64> = <Arr<f64>>::u();
        let mut h_7126: Arr<f64> = <Arr<f64>>::u();
        q_7123 = (self.g_VS_6414.get() / 4.0);
        T_7124 = self.f_R_955(&Arr::of(vec![84.0, 72.0, 106.0]), 0.0);
        w_7125 = self.f_R_955(&Arr::of(vec![244.0, 236.0, 228.0]), 0.1);
        h_7126 = self.f_R_955(&Arr::of(vec![164.0, 176.0, 196.0]), 0.1);
        j_7120 = (-4);;
        'l1: while (j_7120 <= 4) {
            i_7121 = (-4);;
            'l2: while (i_7121 <= 4) {
                'c2: {
                    d_7122 = ((i_7121 * i_7121) + (j_7120 * j_7120));;
                    if (d_7122 > 18) {
                        break 'c2;
                    }
                    self.f_px_942_2((cx_7118 + i_7121), (cy_7119 + j_7120), &(if (d_7122 > 5) { T_7124.clone() } else { (if (d_7122 > 2) { w_7125.clone() } else { h_7126.clone() }) }), f64::NAN);
                }
                i_7121 = i_7121 + 1;
            }
            j_7120 = j_7120 + 1;
        }
        self.f_px_942_2((cx_7118 + i64f(m::round((1.2 * m::cos(q_7123))))), (cy_7119 - i64f(m::round((1.2 * m::sin(q_7123))))), &self.f_R_955(&Arr::of(vec![255.0, 255.0, 255.0]), 0.3), f64::NAN);
        self.f_px_942_2((cx_7118 + i64f(m::round((3.4 * m::cos((q_7123 + 2.0)))))), (cy_7119 - i64f(m::round((3.4 * m::sin((q_7123 + 2.0)))))), &self.f_R_955(&Arr::of(vec![140.0, 130.0, 160.0]), 0.0), f64::NAN);
        if (self.f_sm_948(self.g_cv_6407.get()) > 0.3) {
            self.f_hl_943_0((cx_7118 - 2), (cy_7119 + 4), 5, &self.f_A_954(&Arr::of(vec![248.0, 250.0, 255.0]), f64::NAN), f64::NAN);
        }
    }

    fn f_car_1005(&self) {
        let mut i_7052: i64 = 0;
        let mut j_7053: i64 = 0;
        let mut r_7054: Sym = Sym(0);
        let mut ch_7055: Sym = Sym(0);
        let mut y_7057: i64 = 0;
        let mut c_7058: Arr<f64> = <Arr<f64>>::u();
        let mut b_7059: f64 = f64::NAN;
        let mut L_7060: f64 = f64::NAN;
        let mut a_7061: f64 = f64::NAN;
        let mut n_7062: i64 = 0;
        let mut sn_7063: f64 = f64::NAN;
        let mut lx_7064: bool = false;
        let mut q_7065: f64 = f64::NAN;
        let mut C0_7066: R<S30> = <R<S30>>::u();
        let mut ln_7067: i64 = 0;
        let mut c_2_10153: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10154: f64 = f64::NAN;
        let mut i_3_10157: i64 = 0;
        let mut i_4_10158: i64 = 0;
        let mut j_2_10159: i64 = 0;
        let mut r_3_10161: Sym = Sym(0);
        b_7059 = self.g_BY_6406.get();
        L_7060 = 0.25;
        sn_7063 = self.f_sm_948(self.g_cv_6407.get());
        lx_7064 = (self.g_N_6385.get() > self.g_U_6384.get());
        C0_7066 = { let t0: Arr<f64> = self.f_R_955(&Arr::of(vec![255.0, 244.0, 220.0]), L_7060); let t1: Arr<f64> = self.f_R_955(&Arr::of(vec![220.0, 207.0, 200.0]), L_7060); let t2: Arr<f64> = self.f_R_955(&Arr::of(vec![255.0, 148.0, 140.0]), L_7060); let t3: Arr<f64> = self.f_R_955(&Arr::of(vec![240.0, 96.0, 92.0]), L_7060); let t4: Arr<f64> = self.f_R_955(&Arr::of(vec![196.0, 72.0, 88.0]), L_7060); let t5: Arr<f64> = self.f_R_955(&Arr::of(vec![248.0, 252.0, 255.0]), L_7060); let t6: Arr<f64> = self.f_R_955(&Arr::of(vec![255.0, 240.0, 216.0]), L_7060); let t7: Arr<f64> = self.f_R_955(&Arr::of(vec![84.0, 64.0, 92.0]), 0.0); R::new(S30 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7)], x: Default::default() }) };
        a_7061 = self.f_clamp_936_0(((self.g_D_6383.get() + (self.g_U_6384.get() * self.g_SUN_6398.get())) + (self.g_N_6385.get() * self.g_MOON_6399.get())), 0, 1);;
        c_7058 = self.f_A_954(&Arr::of(vec![80.0, 84.0, 140.0]), f64::NAN);;
        q_7065 = (((1.0 - (0.5 * self.g_wet_6410.get())) * (1.0 - self.g_fld_6409.get())) * (0.45 + (0.3 * a_7061)));;
        y_7057 = 49;;
        'l1: while (y_7057 < 53) {
            n_7062 = i64f(m::round((((self.g_U_6384.get() * self.g_SUN_6398.get()) * ((y_7057 - 47) as f64)) * 3.0)));;
            i_7052 = i64f(m::round((((self.g_N_6385.get() * self.g_MOON_6399.get()) * ((y_7057 - 47) as f64)) * 3.0)));;
            self.f_hl_943_6(((70.0 + vg(&([3.0, 2.0, 2.0, 4.0]), (y_7057 - 49))) - (i_7052 as f64)), y_7057, ((vg(&([35.0, 37.0, 37.0, 33.0]), (y_7057 - 49)) + (n_7062 as f64)) + (i_7052 as f64)), &c_7058, (if (y_7057 == 52) { (q_7065 * 0.6) } else { q_7065 }));
            y_7057 = y_7057 + 1;
        }
        self.f_luggage_1006(L_7060, b_7059);
        j_7053 = 0;;
        'l2: while (j_7053 < 15) {
            r_7054 = self.g_CAR_6491.get(j_7053);;
            i_3_10157 = 0;;
            'l3: while (i_3_10157 < 40) {
                'c3: {
                    ch_7055 = self.st.char_at(r_7054, (i_3_10157 as f64));;
                    if ((ch_7055 == Sym(48)) || (ch_7055 == Sym(89))) {
                        break 'c3;
                    }
                    c_2_10153 = C0_7066.dg(ch_7055);;
                    self.f_px_942_4(((70 + i_3_10157) + (if (j_7053 < 3) { self.g_LN_6417.get() } else { 0 })), (((33 + j_7053) as f64) + b_7059), &c_2_10153, f64::NAN);
                }
                i_3_10157 = i_3_10157 + 1;
            }
            j_7053 = j_7053 + 1;
        }
        self.f_shine_1007(b_7059);
        self.f_panes_1010();
        if (self.g_RIA_6404.get() > 0.1) {
            j_2_10159 = 0;;
            'l4: while (j_2_10159 < 13) {
                r_3_10161 = self.g_CAR_6491.get(j_2_10159);;
                i_4_10158 = (if lx_7064 { 39 } else { 0 });;
                'l5: while (self.st.char_at(r_3_10161, (i_4_10158 as f64)) == Sym(48)) {
                    i_4_10158 = (i_4_10158 + (if lx_7064 { (-1) } else { 1 }));;
                }
                ln_7067 = (if (j_2_10159 < 3) { self.g_LN_6417.get() } else { 0 });
                self.f_px_942_4(((70 + ln_7067) + i_4_10158), (((33 + j_2_10159) as f64) + b_7059), &self.g_RIM_6403.get(), (0.8 * self.g_RIA_6404.get()));
                self.f_px_942_4((((70 + ln_7067) + i_4_10158) + (if lx_7064 { (-1) } else { 1 })), (((33 + j_2_10159) as f64) + b_7059), &self.g_RIM_6403.get(), (0.35 * self.g_RIA_6404.get()));
                j_2_10159 = j_2_10159 + 1;
            }
        }
        if (self.g_RIA_6404.get() > 0.1) {
            self.f_hl_943_2((70 + (if lx_7064 { 20 } else { 13 })), (33.0 + b_7059), 9, &self.g_RIM_6403.get(), (0.6 * self.g_RIA_6404.get()));
        }
        if ((self.g_D_6383.get() + self.g_U_6384.get()) > 0.3) {
            q_2_10154 = self.f_wrap_958_2((self.g_V_6413.get() * 1.3), 90);;
            if ((q_2_10154 < 26.0) && (self.g_SUN_6398.get() > 0.4)) {
                self.f_hl_943_8((((70 + 8) as f64) + q_2_10154), (((33 + 8) as f64) + b_7059), 3, [255.0, 255.0, 255.0], f64::NAN);
            }
        }
        self.f_rect_941_3(70, (((33 + 9) as f64) + b_7059), 2, 3, &(if (m::max(self.g_S_6386.r().d[8].get(), (self.g_w1_6389.r().d[10].get() * 0.6)) > 0.05) { self.f_mix_939(&self.f_R_955(&Arr::of(vec![255.0, 240.0, 192.0]), 0.3), &Arr::of(vec![255.0, 251.0, 224.0]), m::max(self.g_S_6386.r().d[8].get(), (self.g_w1_6389.r().d[10].get() * 0.6))) } else { self.f_R_955(&Arr::of(vec![255.0, 248.0, 220.0]), 0.3) }), f64::NAN);
        self.f_vl_944_5((70 + 2), (((33 + 9) as f64) + b_7059), 3, &C0_7066.d[5].get(), f64::NAN);
        self.f_rect_941_3((70 + 39), (((33 + 10) as f64) + b_7059), 1, 2, &(if ((self.g_S_6386.r().d[8].get() > 0.1) || (self.g_S_6386.r().d[9].get() > 0.1)) { Arr::of(vec![255.0, 84.0, 80.0]) } else { self.f_R_955(&Arr::of(vec![216.0, 56.0, 72.0]), 0.0) }), f64::NAN);
        if (self.g_S_6386.r().d[8].get() > 0.05) {
            self.f_glow_947_2(70, (((33 + 10) as f64) + b_7059), 8, &Arr::of(vec![255.0, 216.0, 128.0]), ((0.6 - (0.3 * self.g_D_6383.get())) * self.g_S_6386.r().d[8].get()));
            self.f_glow_947_2((70 + 40), (((33 + 11) as f64) + b_7059), 5, &Arr::of(vec![255.0, 76.0, 64.0]), (0.45 * self.g_S_6386.r().d[8].get()));
        }
        self.f_dressed_1008(L_7060, b_7059);
        self.f_wheel_1011((70 + 8), (46 + 0));
        self.f_wheel_1011((70 + 32), 46);
    }

    fn f_clamp_936_2(&self, v_6516: f64, a_6517: i64, b_6518: f64) -> f64 {
        return (if (v_6516 < (a_6517 as f64)) { (a_6517 as f64) } else { (if (v_6516 > b_6518) { b_6518 } else { v_6516 }) });
    }

    fn f_mirror_1013(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_7135: f64 = f64::NAN;
        let mut y_7136: i64 = 0;
        let mut x_7137: i64 = 0;
        let mut p_7138: i64 = 0;
        let mut q_7139: i64 = 0;
        let mut so_7140: i64 = 0;
        a_7135 = self.f_clamp_936_2((((self.g_wet_6410.get() * 0.55) + (self.g_fld_6409.get() * 0.15)) + (self.g_slu_6408.get() * 0.12)), 0, 0.62);
        if (a_7135 < 0.04) {
            return;
        }
        y_7136 = 51;;
        'l1: while (y_7136 < 54) {
            so_7140 = i64f(m::round((m::sin((((y_7136 as f64) * 1.9) + (self.g_t_6387.get() * 1.6))) * (0.5 + self.g_fld_6409.get()))));;
            x_7137 = 2;;
            'l2: while (x_7137 < 126) {
                q_7139 = (((((50 - ((y_7136 - 50) * 3)) * 128) + x_7137) + so_7140) * 3);;
                p_7138 = (((y_7136 * 128) + x_7137) * 3);;
                { let t0 = p_7138; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(q_7139) - l_g_fb_5.geti(p_7138)) as f64) * a_7135)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_7138 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((q_7139 + 1)) - l_g_fb_5.geti((p_7138 + 1))) as f64) * a_7135)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_7138 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((q_7139 + 2)) - l_g_fb_5.geti((p_7138 + 2))) as f64) * a_7135)); l_g_fb_5.set(t6, t8);  };
                x_7137 = x_7137 + 1;
            }
            y_7136 = y_7136 + 1;
        }
    }

    fn f_spray_1014(&self) {
        let mut a_7141: f64 = f64::NAN;
        let mut k_7142: i64 = 0;
        let mut i_7143: i64 = 0;
        let mut h_7144: i64 = 0;
        let mut x_7145: i64 = 0;
        let mut y_7146: i64 = 0;
        let mut c_7147: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7148: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10214: i64 = 0;
        let mut h_3_10216: i64 = 0;
        a_7141 = (self.f_clamp_936_0((self.g_S_6386.r().d[3].get() / 9.0), 0, 1) * self.f_clamp_936_2(((((self.g_wet_6410.get() * 0.55) + (self.g_fld_6409.get() * 1.1)) + (self.g_slu_6408.get() * 0.8)) + (self.f_sm_948(self.g_cv_6407.get()) * 0.45)), 0, 1.3));
        c_7147 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        c2_7148 = self.f_mix_939(&self.f_mix_939(&self.g_WQ_6394.get(), &self.g_SK_6391.r().get(2), 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        if (a_7141 < 0.05) {
            return;
        }
        k_7142 = 0;;
        'l1: while (k_7142 < 2) {
            x_7145 = (70 + (if (k_7142 != 0) { 35 } else { 11 }));;
            i_7143 = 0;;
            'l2: while ((i_7143 as f64) < (13.0 + (5.0 * self.g_fld_6409.get()))) {
                'c2: {
                    h_7144 = i64f(m::round((((1.4 + ((4.6 * a_7141) * (if (k_7142 != 0) { 1.0 } else { 0.7 }))) * m::pow((1.0 - ((i_7143 as f64) / (14.0 + (5.0 * self.g_fld_6409.get())))), 0.8)) * (0.35 + (1.0 * self.f_n1_949_0((((i_7143 as f64) / 1.6) - (self.g_t_6387.get() * 9.0)), (k_7142 + 51)))))));;
                    if (h_7144 < 1) {
                        break 'c2;
                    }
                    y_7146 = (51 - i64f(m::round(((i_7143 as f64) * 0.12))));;
                    self.f_vl_944_0((x_7145 + i_7143), (y_7146 - h_7144), h_7144, &c2_7148, 0.85);
                    self.f_vl_944_0((x_7145 + i_7143), (y_7146 - h_7144), (1 + (if (h_7144 > 3) { 1 } else { 0 })), &c_7147, 0.95);
                }
                i_7143 = i_7143 + 1;
            }
            k_7142 = k_7142 + 1;
        }
        if (self.g_fld_6409.get() > 0.2) {
            i_3_10214 = 0;;
            'l3: while (i_3_10214 < 16) {
                h_3_10216 = i64f(m::round((((self.g_fld_6409.get() * 6.0) * m::pow((1.0 - ((i_3_10214 as f64) / 16.0)), 0.7)) * (0.5 + (0.8 * self.f_n1_949_0((((i_3_10214 as f64) / 1.8) + (self.g_t_6387.get() * 7.0)), 57))))));;
                if (h_3_10216 > 0) {
                    self.f_vl_944_0(((70 + 5) - i_3_10214), (51 - h_3_10216), h_3_10216, &c2_7148, 0.9);
                    self.f_px_942_2(((70 + 5) - i_3_10214), (51 - h_3_10216), &c_7147, f64::NAN);
                }
                i_3_10214 = i_3_10214 + 1;
            }
        }
    }

    fn f_tunnel_1003(&self, P_7042: &Ta<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_7043: f64 = f64::NAN;
        let mut s_7044: R<S13> = <R<S13>>::u();
        let mut y_7045: i64 = 0;
        let mut x_7046: f64 = f64::NAN;
        let mut v_7047: i64 = 0;
        let mut p_7048: f64 = f64::NAN;
        x0_7043 = self.f_at_986_2(self.g_TUN_6459.r().o_.get(), 1, 1200);
        s_7044 = self.g_L5_6457.get();
        if ((x0_7043 > 128.0) || (x0_7043 < -104.0)) {
            return;
        }
        y_7045 = 0;;
        'l1: while (y_7045 < 64) {
            x_7046 = m::max(0.0, x0_7043);;
            'l2: while (x_7046 < m::min(128.0, (x0_7043 + 104.0))) {
                v_7047 = (s_7044.m_.r().getif(((((y_7045 * 104) as f64) + x_7046) - x0_7043)) * 3);;
                if (v_7047 != 0) {
                    p_7048 = ((((y_7045 * 128) as f64) + x_7046) * 3.0);;
                    l_g_fb_5.setf(p_7048, P_7042.get(v_7047));;
                    l_g_fb_5.setf((p_7048 + 1.0), P_7042.get((v_7047 + 1)));;
                    l_g_fb_5.setf((p_7048 + 2.0), P_7042.get((v_7047 + 2)));;
                }
                x_7046 = x_7046 + 1.0;
            }
            y_7045 = y_7045 + 1;
        }
    }

    fn f_inCar_1015_0(&self, x_7149: f64, y_7150: f64) -> bool {
        return ((((x_7149 > ((70 + 6) as f64)) && (x_7149 < ((70 + 36) as f64))) && (y_7150 > 33.0)) && (y_7150 < 50.0));
    }

    fn f_petals_1017(&self, a_7162: f64) {
        let mut i_7163: i64 = 0;
        let mut q_7164: f64 = f64::NAN;
        let mut x_7165: f64 = f64::NAN;
        let mut y_7166: f64 = f64::NAN;
        let mut g_7167: f64 = f64::NAN;
        i_7163 = 0;;
        'l1: while (i_7163 < 26) {
            'c1: {
                q_7164 = ((self.g_t_6387.get() * (0.34 + (0.16 * self.f_hsh_938_1(((i_7163 as f64) * 2.7))))) + self.f_hsh_938_1(((i_7163 as f64) * 5.1)));;
                q_7164 = (q_7164 - (i64f(m::floor(q_7164)) as f64));;
                x_7165 = ((q_7164 * 170.0) - 20.0);;
                g_7167 = self.f_gust_956(x_7165);;
                if (self.f_hsh_938_1(((i_7163 as f64) * 3.3)) > (a_7162 * (0.3 + g_7167))) {
                    break 'c1;
                }
                y_7166 = (((14.0 + (34.0 * self.f_hsh_938_1(((i_7163 as f64) * 8.7)))) + (7.0 * m::sin(((q_7164 * 9.0) + (i_7163 as f64))))) - (6.0 * g_7167));;
                if self.f_inCar_1015_0(x_7165, y_7166) {
                    break 'c1;
                }
                self.f_rect_941_0(i64f(m::round(x_7165)), i64f(m::round(y_7166)), 2, 1, &(if ((i_7163 % 3) != 0) { self.f_A_954(&Arr::of(vec![248.0, 132.0, 172.0]), f64::NAN) } else { self.f_A_954(&Arr::of(vec![255.0, 224.0, 140.0]), f64::NAN) }), f64::NAN);
            }
            i_7163 = i_7163 + 1;
        }
    }

    fn f_inCar_1015_1(&self, x_7149: i64, y_7150: i64) -> bool {
        return ((((x_7149 > (70 + 6)) && (x_7149 < (70 + 36))) && (y_7150 > 33)) && (y_7150 < 50));
    }

    fn f_inCar_1015_2(&self, x_7149: f64, y_7150: i64) -> bool {
        return ((((x_7149 > ((70 + 6) as f64)) && (x_7149 < ((70 + 36) as f64))) && (y_7150 > 33)) && (y_7150 < 50));
    }

    fn f_falling_1016(&self) {
        let mut i_7151: i64 = 0;
        let mut q_7152: f64 = f64::NAN;
        let mut n_7153: i64 = 0;
        let mut x_7154: f64 = f64::NAN;
        let mut y_7155: i64 = 0;
        let mut a_7156: f64 = f64::NAN;
        let mut c_7157: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7158: Arr<f64> = <Arr<f64>>::u();
        let mut j_7159: i64 = 0;
        let mut sf_7160: i64 = 0;
        let mut v_7161: f64 = f64::NAN;
        let mut a_2_10218: f64 = f64::NAN;
        let mut a_3_10219: f64 = f64::NAN;
        let mut a_4_10220: f64 = f64::NAN;
        let mut a_5_10221: f64 = f64::NAN;
        let mut a_6_10222: f64 = f64::NAN;
        let mut a_7_10223: f64 = f64::NAN;
        let mut i_2_10224: i64 = 0;
        let mut i_3_10225: i64 = 0;
        let mut i_4_10226: i64 = 0;
        let mut i_5_10227: i64 = 0;
        let mut i_6_10228: i64 = 0;
        let mut i_7_10229: i64 = 0;
        let mut q_3_10231: f64 = f64::NAN;
        let mut q_4_10232: f64 = f64::NAN;
        let mut q_5_10233: f64 = f64::NAN;
        let mut q_6_10234: f64 = f64::NAN;
        let mut q_7_10235: f64 = f64::NAN;
        let mut q_8_10236: f64 = f64::NAN;
        let mut q_9_10237: f64 = f64::NAN;
        let mut n_3_10239: i64 = 0;
        let mut n_4_10240: i64 = 0;
        let mut n_5_10241: i64 = 0;
        let mut n_6_10242: i64 = 0;
        let mut n_7_10243: i64 = 0;
        let mut n_8_10244: i64 = 0;
        let mut x_3_10246: f64 = f64::NAN;
        let mut x_4_10247: f64 = f64::NAN;
        let mut x_5_10248: i64 = 0;
        let mut x_6_10249: f64 = f64::NAN;
        let mut x_7_10250: f64 = f64::NAN;
        let mut x_8_10251: f64 = f64::NAN;
        let mut j_3_10253: i64 = 0;
        let mut j_4_10254: f64 = f64::NAN;
        let mut j_5_10255: f64 = f64::NAN;
        let mut y_3_10257: f64 = f64::NAN;
        let mut y_4_10258: i64 = 0;
        let mut y_5_10259: f64 = f64::NAN;
        c_7157 = self.f_mix_939(&self.g_SK_6391.r().get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        c2_7158 = self.f_mix_939(&self.g_SK_6391.r().get(1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        a_7156 = self.g_pr_6390.r().d[0].get();;
        i_7151 = 0;;
        'l1: while ((i_7151 as f64) < (44.0 * a_7156)) {
            q_7152 = ((self.g_t_6387.get() * 1.05) + self.f_hsh_938_1(((i_7151 as f64) * 3.1)));;
            n_7153 = i64f(m::floor(q_7152));;
            q_7152 = (q_7152 - (n_7153 as f64));;
            x_7154 = (((self.f_hsh_938_1((((i_7151 as f64) * 5.3) + ((n_7153 as f64) * 1.7))) * 142.0) - 14.0) + (q_7152 * 14.0));;
            if !self.f_inCar_1015_0(x_7154, (q_7152 * 66.0)) {
                j_7159 = 0;;
                'l2: while (j_7159 < 3) {
                    self.f_vl_944_3((x_7154 - ((j_7159 as f64) * 0.6)), ((q_7152 * 66.0) - ((j_7159 * 2) as f64)), 2, &(if ((i32i(i_7151) & i32i(1)) != 0) { c_7157.clone() } else { c2_7158.clone() }), (0.6 - ((j_7159 as f64) * 0.12)));
                    j_7159 = j_7159 + 1;
                }
            }
            i_7151 = i_7151 + 1;
        }
        a_2_10218 = self.g_pr_6390.r().d[2].get();;
        i_2_10224 = 0;;
        'l3: while ((i_2_10224 as f64) < (52.0 * a_2_10218)) {
            q_3_10231 = ((self.g_t_6387.get() * 1.6) + self.f_hsh_938_1(((i_2_10224 as f64) * 3.1)));;
            n_3_10239 = i64f(m::floor(q_3_10231));;
            q_3_10231 = (q_3_10231 - (n_3_10239 as f64));;
            x_3_10246 = (((self.f_hsh_938_1((((i_2_10224 as f64) * 5.3) + ((n_3_10239 as f64) * 1.7))) * 200.0) - 66.0) + (q_3_10231 * 66.0));;
            if !self.f_inCar_1015_0(x_3_10246, (q_3_10231 * 66.0)) {
                j_3_10253 = 0;;
                'l4: while (j_3_10253 < 6) {
                    self.f_px_942_3((x_3_10246 - ((j_3_10253 as f64) * 1.05)), ((q_3_10231 * 66.0) - (j_3_10253 as f64)), &(if ((i32i(i_2_10224) & i32i(1)) != 0) { c_7157.clone() } else { c2_7158.clone() }), (0.62 - ((j_3_10253 as f64) * 0.08)));
                    j_3_10253 = j_3_10253 + 1;
                }
            }
            i_2_10224 = i_2_10224 + 1;
        }
        a_3_10219 = self.g_pr_6390.r().d[1].get();;
        i_3_10225 = 0;;
        'l5: while ((i_3_10225 as f64) < (64.0 * a_3_10219)) {
            q_4_10232 = ((self.g_t_6387.get() * 1.55) + self.f_hsh_938_1(((i_3_10225 as f64) * 3.1)));;
            n_4_10240 = i64f(m::floor(q_4_10232));;
            q_4_10232 = (q_4_10232 - (n_4_10240 as f64));;
            x_4_10247 = (self.f_hsh_938_1((((i_3_10225 as f64) * 5.3) + ((n_4_10240 as f64) * 1.7))) * 128.0);;
            if !self.f_inCar_1015_0(x_4_10247, ((q_4_10232 * 74.0) - 4.0)) {
                self.f_vl_944_3(x_4_10247, ((q_4_10232 * 74.0) - 10.0), 9, &(if ((i32i(i_3_10225) & i32i(1)) != 0) { c_7157.clone() } else { c2_7158.clone() }), 0.5);
            }
            i_3_10225 = i_3_10225 + 1;
        }
        a_4_10220 = m::max(m::max(self.g_pr_6390.r().d[1].get(), (self.g_pr_6390.r().d[0].get() * 0.4)), (self.g_pr_6390.r().d[2].get() * 0.5));;
        if (a_4_10220 > 0.05) {
            i_4_10226 = 0;;
            'l6: while ((i_4_10226 as f64) < (24.0 * a_4_10220)) {
                q_5_10233 = ((self.g_t_6387.get() * 1.3) + self.f_hsh_938_1(((i_4_10226 as f64) * 4.3)));;
                n_5_10241 = i64f(m::floor(q_5_10233));;
                q_5_10233 = (q_5_10233 - (n_5_10241 as f64));;
                y_7155 = (46 + i64f(m::floor((self.f_hsh_938_1((((i_4_10226 as f64) * 7.1) + ((n_5_10241 as f64) * 1.7))) * 8.0))));;
                x_5_10248 = i64f(m::floor((self.f_hsh_938_1((((i_4_10226 as f64) * 3.3) + ((n_5_10241 as f64) * 2.3))) * 128.0)));;
                if self.f_inCar_1015_1(x_5_10248, (y_7155 - 2)) {
                    x_5_10248 = ((70 + 12) + (x_5_10248 % 18));;
                    y_7155 = (33 + 1);;
                }
                if (q_5_10233 < 0.3) {
                    self.f_vl_944_0(x_5_10248, (y_7155 - 1), 2, &c_7157, 0.8);
                } else {
                    self.f_hl_943_0(((x_5_10248 - 1) - i64f(m::round((q_5_10233 * 2.0)))), y_7155, (3 + i64f(m::round((q_5_10233 * 4.0)))), &c_7157, (0.6 * (1.0 - q_5_10233)));
                }
                i_4_10226 = i_4_10226 + 1;
            }
        }
        a_5_10221 = self.g_pr_6390.r().d[3].get();;
        i_5_10227 = 0;;
        'l7: while ((i_5_10227 as f64) < (46.0 * a_5_10221)) {
            'c7: {
                q_6_10234 = ((self.g_t_6387.get() * (if ((i32i(i_5_10227) & i32i(1)) != 0) { 0.85 } else { 0.5 })) + self.f_hsh_938_1(((i_5_10227 as f64) * 3.7)));;
                n_6_10242 = i64f(m::floor(q_6_10234));;
                q_6_10234 = (q_6_10234 - (n_6_10242 as f64));;
                x_6_10249 = (((self.f_hsh_938_1((((i_5_10227 as f64) * 5.9) + ((n_6_10242 as f64) * 1.3))) * 148.0) - 22.0) + (q_6_10234 * 22.0));;
                y_3_10257 = (q_6_10234 * 62.0);;
                if self.f_inCar_1015_0(x_6_10249, y_3_10257) {
                    break 'c7;
                }
                if ((i32i(i_5_10227) & i32i(1)) != 0) {
                    self.f_vl_944_3(x_6_10249, y_3_10257, 2, &c_7157, 0.7);
                    self.f_px_942_3((x_6_10249 - 1.0), (y_3_10257 - 1.0), &c_7157, 0.5);
                } else {
                    self.f_rect_941_10(x_6_10249, y_3_10257, 2, 2, [244.0, 248.0, 255.0], 0.9);
                }
            }
            i_5_10227 = i_5_10227 + 1;
        }
        a_6_10222 = self.g_pr_6390.r().d[4].get();;
        i_6_10228 = 0;;
        'l8: while ((i_6_10228 as f64) < (62.0 * a_6_10222)) {
            q_7_10235 = (self.f_hsh_938_1(((i_6_10228 as f64) * 3.9)) + (self.g_t_6387.get() * (0.1 + (0.07 * self.f_hsh_938_0((i_6_10228 * 2))))));;
            n_7_10243 = i64f(m::floor(q_7_10235));;
            q_7_10235 = (q_7_10235 - (n_7_10243 as f64));;
            x_7_10250 = self.f_wrap_958_2(((((self.f_hsh_938_1((((i_6_10228 as f64) * 9.7) + (n_7_10243 as f64))) * 128.0) + (m::sin(((self.g_t_6387.get() * 0.7) + (i_6_10228 as f64))) * 3.0)) + (q_7_10235 * 20.0)) + (self.g_S_6386.r().d[2].get() * 0.25)), 128);;
            y_4_10258 = i64f(m::round((q_7_10235 * ((if ((i_6_10228 % 4) != 0) { 63 } else { 48 }) as f64))));;
            if !self.f_inCar_1015_2(x_7_10250, y_4_10258) {
                self.f_rect_941_1(i64f(m::round(x_7_10250)), y_4_10258, (if ((i_6_10228 % 3) != 0) { 1 } else { 2 }), (if ((i_6_10228 % 3) != 0) { 1 } else { 2 }), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_6_10228 = i_6_10228 + 1;
        }
        a_7_10223 = self.g_pr_6390.r().d[5].get();;
        i_7_10229 = 0;;
        'l9: while ((i_7_10229 as f64) < (46.0 * a_7_10223)) {
            q_8_10236 = ((self.g_t_6387.get() * 0.72) + self.f_hsh_938_1(((i_7_10229 as f64) * 4.7)));;
            n_8_10244 = i64f(m::floor(q_8_10236));;
            q_9_10237 = ((q_8_10236 - (n_8_10244 as f64)) / 0.72);;
            x_8_10251 = (self.f_hsh_938_1((((i_7_10229 as f64) * 7.3) + ((n_8_10244 as f64) * 2.1))) * 128.0);;
            v_7161 = (self.f_hsh_938_0((i_7_10229 + (n_8_10244 * 5))) - 0.5);;
            sf_7160 = (if ((x_8_10251 > ((70 + 14) as f64)) && (x_8_10251 < ((70 + 28) as f64))) { (33 - 7) } else { (if ((x_8_10251 > ((70 + 11) as f64)) && (x_8_10251 < ((70 + 31) as f64))) { (33 - 1) } else { (46 + i64f(m::floor((self.f_hsh_938_0(((i_7_10229 * 3) + n_8_10244)) * 8.0)))) }) });;
            if (q_9_10237 < 0.4) {
                y_5_10259 = ((sf_7160 as f64) - ((0.4 - q_9_10237) * 130.0));;
            } else {
                if (q_9_10237 < 0.85) {
                    j_4_10254 = ((q_9_10237 - 0.4) / 0.45);;
                    y_5_10259 = ((sf_7160 as f64) - (m::sin((j_4_10254 * 3.141592653589793)) * 9.0));;
                    x_8_10251 = (x_8_10251 + ((v_7161 * 16.0) * j_4_10254));;
                } else {
                    j_5_10255 = ((q_9_10237 - 0.85) / 0.54);;
                    y_5_10259 = ((sf_7160 as f64) - (m::max(0.0, m::sin(((j_5_10255 * 2.0) * 3.141592653589793))) * 3.0));;
                    x_8_10251 = (x_8_10251 + (v_7161 * (16.0 + (8.0 * j_5_10255))));;
                }
            }
            if !self.f_inCar_1015_0(x_8_10251, y_5_10259) {
                self.f_rect_941_1(i64f(m::round(x_8_10251)), i64f(m::round(y_5_10259)), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
            }
            i_7_10229 = i_7_10229 + 1;
        }
    }

    fn f_rect_941_11(&self, x_6528: i64, y_6529: f64, w_6530: i64, h_6531: f64, c_6532: [f64; 3], a_6533: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_6532 = c_6532;
        let mut x0_6534: f64 = f64::NAN;
        let mut y0_6535: f64 = f64::NAN;
        let mut x1_6536: f64 = f64::NAN;
        let mut y1_6537: f64 = f64::NAN;
        let mut i_6538: f64 = f64::NAN;
        let mut j_6539: f64 = f64::NAN;
        let mut p_6540: f64 = f64::NAN;
        let mut r_6541: f64 = f64::NAN;
        let mut g_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut j_2_9868: f64 = f64::NAN;
        let mut i_3_9871: f64 = f64::NAN;
        let mut p_3_9873: f64 = f64::NAN;
        x0_6534 = (x_6528 as f64);
        y0_6535 = (i64f(m::floor(y_6529)) as f64);
        x1_6536 = (x0_6534 + (w_6530 as f64));
        y1_6537 = (y0_6535 + (i64f(m::ceil(h_6531)) as f64));
        r_6541 = c_6532[0];
        g_6542 = c_6532[1];
        b_6543 = c_6532[2];
        if (x0_6534 < self.g_clip_6.x0_.get()) {
            x0_6534 = self.g_clip_6.x0_.get();;
        }
        if (y0_6535 < self.g_clip_6.y0_.get()) {
            y0_6535 = self.g_clip_6.y0_.get();;
        }
        if (x1_6536 > self.g_clip_6.x1_.get()) {
            x1_6536 = self.g_clip_6.x1_.get();;
        }
        if (y1_6537 > self.g_clip_6.y1_.get()) {
            y1_6537 = self.g_clip_6.y1_.get();;
        }
        if (a_6533.is_nan() || (a_6533 >= 1.0)) {
            j_6539 = y0_6535;;
            'l1: while (j_6539 < y1_6537) {
                i_6538 = x0_6534;; p_6540 = (((j_6539 * 128.0) + x0_6534) * 3.0);;
                'l2: while (i_6538 < x1_6536) {
                    l_g_fb_5.setf(p_6540, r_6541);;
                    l_g_fb_5.setf((p_6540 + 1.0), g_6542);;
                    l_g_fb_5.setf((p_6540 + 2.0), b_6543);;
                    i_6538 = i_6538 + 1.0; p_6540 = (p_6540 + 3.0);;
                }
                j_6539 = j_6539 + 1.0;
            }
        } else {
            if (a_6533 > 0.0) {
                j_2_9868 = y0_6535;;
                'l3: while (j_2_9868 < y1_6537) {
                    i_3_9871 = x0_6534;; p_3_9873 = (((j_2_9868 * 128.0) + x0_6534) * 3.0);;
                    'l4: while (i_3_9871 < x1_6536) {
                        { let t0 = p_3_9873; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6541 - (l_g_fb_5.getif(p_3_9873) as f64)) * a_6533)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_3_9873 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6542 - (l_g_fb_5.getif((p_3_9873 + 1.0)) as f64)) * a_6533)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_3_9873 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6543 - (l_g_fb_5.getif((p_3_9873 + 2.0)) as f64)) * a_6533)); l_g_fb_5.setf(t6, t8);  };
                        i_3_9871 = i_3_9871 + 1.0; p_3_9873 = (p_3_9873 + 3.0);;
                    }
                    j_2_9868 = j_2_9868 + 1.0;
                }
            }
        }
    }

    fn f_vl_944_7(&self, x_6554: i64, y_6555: f64, h_6556: f64, c_6557: [f64; 3], a_6558: f64) {
        self.f_rect_941_11(x_6554, y_6555, 1, h_6556, c_6557, a_6558);
    }

    fn f_cloudShade_1018(&self, a_7168: f64) {
        let mut q_7169: i64 = 0;
        let mut i_7170: i64 = 0;
        let mut d_7171: f64 = f64::NAN;
        let mut y_7172: i64 = 0;
        q_7169 = i64f(m::round((150.0 - self.g_S_6386.r().d[18].get())));
        i_7170 = 0;;
        'l1: while (i_7170 < 84) {
            d_7171 = (a_7168 * self.f_sm_948(((i_7170.min((83 - i_7170)) as f64) / 12.0)));;
            y_7172 = 0;;
            'l2: while (y_7172 < 3) {
                self.f_vl_944_7(((q_7169 + i_7170) - (y_7172 * 9)), vg(&([((26 + 1) as f64), 38.0, 50.0]), y_7172), vg(&([11.0, 12.0, 14.0]), y_7172), [40.0, 76.0, 140.0], (0.33 * d_7171));
                y_7172 = y_7172 + 1;
            }
            i_7170 = i_7170 + 1;
        }
    }

    fn f_paint_1041(&self) {
        let mut i_7251: i64 = 0;
        let mut P0_7252: Ta<f64> = <Ta<f64>>::u();
        let mut P1_7253: Ta<f64> = <Ta<f64>>::u();
        let mut P2_7254: Ta<f64> = <Ta<f64>>::u();
        let mut P3_7255: Ta<f64> = <Ta<f64>>::u();
        let mut f_7256: f64 = f64::NAN;
        let mut st_7257: f64 = f64::NAN;
        let mut i_2_10307: i64 = 0;
        let mut i_3_10308: i64 = 0;
        f_7256 = self.g_w1_6389.r().d[3].get();
        st_7257 = self.f_clamp_936_0((self.g_w1_6389.r().d[0].get() * 1.2), 0, 1);
        P0_7252 = self.f_tones_984(0, 0.85);;
        P1_7253 = self.f_tones_984(1, 0.45);;
        P2_7254 = self.f_tones_984(2, 0.2);;
        P3_7255 = self.f_tones_984(3, 0.0);;
        self.f_sky_962();
        self.f_rainbow_963();
        self.f_blit_985_0(&self.g_L0_6452.get(), i64f(m::round((self.g_VS_6414.get() * 0.1))), &P0_7252);
        self.f_train_987();
        self.f_sea_964();
        if (self.g_S_6386.r().d[19].get() > -61.0) {
            self.f_ship_994();
        }
        if ((((self.g_S_6386.r().sl_.r().get(0) < 134.0) || (self.g_S_6386.r().sl_.r().get(1) < 134.0)) || (self.g_S_6386.r().sl_.r().get(2) < 134.0)) || (self.g_w1_6389.r().d[5].get() > 0.3)) {
            self.f_fleet_995();
        }
        self.f_boats_993();
        self.f_bank_992(33, 5, 0.15, 3, (0.5 * f_7256));
        self.f_blit_985_0(&self.g_L1_6453.get(), i64f(m::round((self.g_VS_6414.get() * 0.3))), &P1_7253);
        self.f_falls_991(1);
        self.f_lighthouse_988();
        self.f_feet_989();
        self.f_bank_992(42, 7, 0.4, 7, (0.55 * f_7256));
        self.f_gulls_967();
        i_7251 = 0;;
        'l1: while (i_7251 < 3) {
            if (tr(self.g_S_6386.r().bu_.r().at(i_7251).far_.get()) && (self.g_S_6386.r().bu_.r().at(i_7251).a_.get() < 2.3)) {
                self.f_burst_970(&self.g_S_6386.r().bu_.r().get(i_7251), st_7257, 6);
            }
            i_7251 = i_7251 + 1;
        }
        self.f_blit_985_0(&self.g_L2_6454.get(), i64f(m::round((self.g_VS_6414.get() * 0.6))), &P2_7254);
        self.f_falls_991(2);
        self.f_smoke_996();
        self.f_bank_992(46, 5, 0.8, 11, (0.5 * f_7256));
        i_2_10307 = 0;;
        'l2: while (i_2_10307 < 3) {
            if (!tr(self.g_S_6386.r().bu_.r().at(i_2_10307).far_.get()) && (self.g_S_6386.r().bu_.r().at(i_2_10307).a_.get() < 2.3)) {
                self.f_burst_970(&self.g_S_6386.r().bu_.r().get(i_2_10307), st_7257, 0);
            }
            i_2_10307 = i_2_10307 + 1;
        }
        self.f_trees_997();
        self.f_blit_985_1(&self.g_L3_6455.get(), self.g_V_6413.get(), &P3_7255);
        self.f_road_998();
        i_3_10308 = 0;;
        'l3: while (i_3_10308 < 3) {
            if (!tr(self.g_S_6386.r().bu_.r().at(i_3_10308).far_.get()) && (self.g_S_6386.r().bu_.r().at(i_3_10308).a_.get() < 2.3)) {
                self.f_overrun_971(&self.g_S_6386.r().bu_.r().get(i_3_10308), st_7257);
            }
            i_3_10308 = i_3_10308 + 1;
        }
        self.f_blit_985_1(&self.g_L4_6456.get(), self.g_V_6413.get(), &P3_7255);
        self.f_inlet_1002();
        self.f_tunnelShade_1004();
        self.f_beams_1012();
        self.f_fogBeam_1009();
        self.f_car_1005();
        self.f_mirror_1013();
        self.f_spray_1014();
        self.f_tunnel_1003(&P3_7255);
        self.f_blit_985_0(&self.g_L6_6458.get(), i64f(m::round((self.g_VS_6414.get() * 1.6))), &P3_7255);
        if (self.g_w1_6389.r().d[6].get() > 0.05) {
            self.f_petals_1017(self.g_w1_6389.r().d[6].get());
        }
        self.f_falling_1016();
        if ((self.g_w1_6389.r().d[8].get() * self.g_D_6383.get()) > 0.05) {
            self.f_cloudShade_1018((self.g_w1_6389.r().d[8].get() * self.g_D_6383.get()));
        }
    }

    fn f_anon_1026(&self, c_7204: &R<S8>, o_7205: &R<S0>) {
        let mut pg_7206: Sym = Sym(0);
        let mut first_7207: bool = false;
        let mut hr_7208: f64 = f64::NAN;
        pg_7206 = { let t0 = o_7205.page_.get(); if t0.some() { t0 } else { (if (o_7205.wx_.get() == Sym(136)) { (if (o_7205.wind_.get() > 20.0) { Sym(137) } else { Sym(136) }) } else { o_7205.wx_.get() }) } };
        if !self.g_SC_6380.dg(pg_7206).some() {
            pg_7206 = Sym(136);;
        }
        self.g_t_6387.set(c_7204.t_.get());;
        self.g_dt_6388.set(m::min(0.1, { let t1 = c_7204.dt_.get(); if tr(t1) { t1 } else { 0.0 } }));;
        first_7207 = !(c_7204.st_.r().jcr3_.get()).some();
        hr_7208 = { let t2 = self.g_HOUR_6379.dg(o_7205.tod_.get()); if tr(t2) { t2 } else { 0.0 } };
        if !self.g_L0_6452.get().some() {
            self.f_build_982();
        }
        if first_7207 {
            { let t3 = c_7204.st_.get(); let t4 = self.f_fresh_1027(pg_7206, hr_7208); t3.jcr3_.set(t4); };
        }
        self.g_S_6386.set(c_7204.st_.r().jcr3_.get());;
        self.f_weather_1029(pg_7206, hr_7208, first_7207);
        self.f_drive_1039(pg_7206, hr_7208, first_7207);
        self.f_traffic_1040(pg_7206, hr_7208, first_7207);
        self.f_paint_1041();
    }

    fn f___frame_1043(&self, op_7259: f64, t_7260: f64, dt_7261: f64, tod_7262: Sym, wx_7263: Sym, wind_7264: f64, page_7265: Sym, haze_7266: f64, lights_7267: bool, k_7268: f64, tt_7269: f64, p_7270: f64) {
        let mut o_7271: R<S0> = <R<S0>>::u();
        let mut a_7272: R<S1> = <R<S1>>::u();
        let mut q_7273: R<S2> = <R<S2>>::u();
        let mut q_2_10309: R<S2> = <R<S2>>::u();
        let mut q_4_10311: R<S2> = <R<S2>>::u();
        let mut a_2_10312: R<S1> = <R<S1>>::u();
        let mut a_3_10313: R<S1> = <R<S1>>::u();
        let mut a_4_10314: R<S1> = <R<S1>>::u();
        if (op_7259 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), jcr3_: JC::new(<R<S7>>::u()) }));;
            return;
        }
        o_7271 = R::new(S0 { tod_: Cell::new(tod_7262), wx_: Cell::new(wx_7263), wind_: Cell::new(wind_7264), haze_: Cell::new(haze_7266), lights_: Cell::new(lights_7267), future_: Cell::new(wx_7263), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7265) });
        self.g___c_308.t_.set(t_7260);;
        self.g___c_308.dt_.set(dt_7261);;
        if (op_7259 == 1.0) {
            q_7273 = self.f_evCtx_154(&o_7271, &self.g___c_308);;
            a_7272 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7268)), t0_: Cell::new(t_7260), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7269), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7272.clone());;
            if (a_7272.d_.r().start_.get()).some() {
                self.call0((a_7272.d_.r().start_.get()), &a_7272.clone(), &q_7273.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7272.skip_.get());;
            self.g___dur_311.set(a_7272.dur_.get());;
            if a_7272.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7259 == 2.0) {
            a_2_10312 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_10312.clone().some() {
                a_2_10312.tt_.set(tt_7269);;
                a_2_10312.p_.set(p_7270);;
                if (a_2_10312.d_.r().draw_.get()).some() {
                    q_2_10309 = self.f_evCtx_154(&o_7271, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_10312.d_.r().draw_.get()), &a_2_10312.clone(), &q_2_10309.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7259 == 3.0) {
            a_3_10313 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_10313.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10313.d_.r().end_.get()).some() {
                    q_4_10311 = self.f_evCtx_154(&o_7271, &self.g___c_308);;
                    self.call2((a_3_10313.d_.r().end_.get()), &a_3_10313.clone(), &q_4_10311.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_10314 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_10314.clone().some() {
            a_4_10314.tt_.set(tt_7269);;
            a_4_10314.p_.set(p_7270);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1026(&self.g___c_308, &o_7271);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_clamp_2(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7380: i64 = 0;
        let mut y_2_7381: i64 = 0;
        let mut c_2_7382: Arr<f64> = <Arr<f64>>::u();
        x_2_7380 = x_367;;
        y_2_7381 = y_368;;
        if (((((x_2_7380 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7380 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7381 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7381 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7382 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7381 * 128) + x_2_7380) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7382.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7382.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7382.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7382.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7382.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7382.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7777: i64 = 0;
        let mut y_2_7778: i64 = 0;
        x_2_7777 = i64f(m::floor(x_1316));;
        y_2_7778 = i64f(m::floor(y_1317));;
        if ((((x_2_7777 < 0) || (y_2_7778 < 0)) || (x_2_7777 >= 128)) || (y_2_7778 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7778 * 128) + x_2_7777)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7777, y_2_7778, &col_1318, a_1319);
    }

    fn f_anon_1025(&self, e_7201: &R<S1>) {
        let mut a_7202: f64 = f64::NAN;
        let mut i_7203: i64 = 0;
        a_7202 = self.f_env_151(e_7201.p_.get(), 0.15, 0.6);
        i_7203 = 0;;
        'l1: while (i_7203 < 12) {
            self.f_ep_141_0(((66.0 + (e_7201.p_.get() * 40.0)) - (i_7203 as f64)), ((4.0 + (e_7201.p_.get() * 8.0)) - ((i_7203 as f64) * 0.2)), &(if (i_7203 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![184.0, 200.0, 255.0]) }), (a_7202 * (1.0 - ((i_7203 as f64) / 12.0))));
            i_7203 = i_7203 + 1;
        }
    }

    fn f_ep_141_1(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7777: i64 = 0;
        let mut y_2_7778: i64 = 0;
        x_2_7777 = x_1316;;
        y_2_7778 = y_1317;;
        if ((((x_2_7777 < 0) || (y_2_7778 < 0)) || (x_2_7777 >= 128)) || (y_2_7778 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7778 * 128) + x_2_7777)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7777, y_2_7778, &col_1318, a_1319);
    }

    fn f_er_142(&self, x_1320: i64, y_1321: i64, w_1322: i64, h_1323: i64, col_1324: &Arr<f64>, a_1325: i64) {
        let mut j_1326: i64 = 0;
        let mut i_1327: i64 = 0;
        j_1326 = 0;
        'l1: while (j_1326 < h_1323) {
            i_1327 = 0;
            'l2: while (i_1327 < w_1322) {
                self.f_ep_141_1((x_1320 + i_1327), (y_1321 + j_1326), &col_1324, (a_1325 as f64));
                i_1327 = i_1327 + 1;
            }
            j_1326 = j_1326 + 1;
        }
    }

    fn f_anon_1023(&self, e_7193: &R<S1>) {
        let mut i_7194: i64 = 0;
        let mut j_7195: i64 = 0;
        let mut p_7196: f64 = f64::NAN;
        let mut u_7197: f64 = f64::NAN;
        let mut v_7198: f64 = f64::NAN;
        let mut x0_7199: i64 = 0;
        i_7194 = 0;;
        'l1: while (i_7194 < 3) {
            'c1: {
                p_7196 = (((e_7193.p_.get() * 3.0) + ((i_7194 as f64) * 0.22)) % 1.0);;
                if (p_7196 > 0.5) {
                    break 'c1;
                }
                u_7197 = (p_7196 / 0.5);;
                x0_7199 = ((8 + (i_7194 * 13)) + (i64f(m::floor(((e_7193.p_.get() * 3.0) + ((i_7194 as f64) * 0.22)))) * 4));;
                j_7195 = 0;;
                'l2: while (j_7195 < 9) {
                    v_7198 = (u_7197 - ((j_7195 as f64) * 0.045));;
                    if ((v_7198 > 0.0) && (v_7198 < 1.0)) {
                        self.f_er_142(i64f(m::round(((x0_7199 as f64) + (v_7198 * 15.0)))), i64f(m::round((39.0 - (m::sin((v_7198 * 3.141592653589793)) * ((6 + i_7194) as f64))))), 2, (if ((j_7195 > 1) && (j_7195 < 6)) { 2 } else { 1 }), &Arr::of(vec![64.0, 108.0, 152.0]), 1);
                    }
                    j_7195 = j_7195 + 1;
                }
            }
            i_7194 = i_7194 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {
            1025 => { self.f_anon_1025(a0_); },
            1023 => { self.f_anon_1023(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S8>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1030(&self, e_7229: &R<S18>) -> f64 {
        return e_7229.w_.get();
    }

    fn f_anon_1031(&self, e_7230: &R<S18>) -> f64 {
        return e_7230.z_.get();
    }

    fn f_anon_1032(&self, e_7231: &R<S18>) -> f64 {
        return e_7231.u_.get();
    }

    fn f_anon_1033(&self, e_7232: &R<S18>) -> f64 {
        return e_7232.m_.get();
    }

    fn call3(&self, f_: u16, a0_: &R<S18>) -> f64 {
        match f_ {
            1030 => self.f_anon_1030(a0_),
            1031 => self.f_anon_1031(a0_),
            1032 => self.f_anon_1032(a0_),
            1033 => self.f_anon_1033(a0_),
            _ => undef_fn(f_),
        }
    }
}
