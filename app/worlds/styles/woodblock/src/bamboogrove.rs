// Converted from the JS world "bamboogrove" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("bamboogrove.bin");
static BLOBS: [&[u8]; 20] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/66c9da8756.bin"), include_bytes!("blobs/d8378806fa.bin"), include_bytes!("blobs/a76cbd9db7.bin"), include_bytes!("blobs/ce2b250fac.bin"), include_bytes!("blobs/a87f600d59.bin"), include_bytes!("blobs/1389b31984.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("egrets", 900.0, 12.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    d_: JC<R<S10>>,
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
    wk_: JC<R<S7>>,
    bgv_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), bgv_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    wind_: Cell<f64>,
    dr_: Cell<f64>,
    sw_: Cell<f64>,
    fl_: Cell<f64>,
    p_: JC<Arr<f64>>,
    acc_: Cell<f64>,
    rp_: JC<Arr<f64>>,
    sm_: JC<Arr<f64>>,
    smt_: Cell<f64>,
    lx_: Cell<f64>,
    ly_: Cell<f64>,
    sa_: Cell<f64>,
    rot_: Cell<f64>,
    cr_: Cell<f64>,
    hot_: Cell<f64>,
    tw_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S8 {
    /// kd th tk t bt wr bow sun moon lamp wet sn ice pile load W ga gx gn gs gk fl cx cs lt tp fz f0 fn fa nb shw shn now pp
    d: [Cell<f64>; 35],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    g_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    mv_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    lf_: JC<Arr<Arr<f64>>>,
    b_: JC<Ta<f64>>,
    bv_: JC<Ta<f64>>,
    ld_: JC<Ta<f64>>,
    rel_: JC<Ta<f64>>,
    pts_: JC<Arr<Ta<f64>>>,
    pn_: JC<Ta<i32>>,
    fx_: JC<Arr<Arr<f64>>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    pk_: Cell<Sym>,
    sfr_: JC<R<S13>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), mv_: Ld::ld(r), hv_: Ld::ld(r), lf_: Ld::ld(r), b_: Ld::ld(r), bv_: Ld::ld(r), ld_: Ld::ld(r), rel_: Ld::ld(r), pts_: Ld::ld(r), pn_: Ld::ld(r), fx_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), pk_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 35] = [Sym(208), Sym(209), Sym(210), Sym(118), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(145), Sym(138), Sym(139), Sym(140), Sym(141), Sym(143), Sym(89), Sym(144), Sym(216), Sym(217), Sym(218), Sym(219), Sym(142), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 208 => Some(0), 209 => Some(1), 210 => Some(2), 118 => Some(3), 211 => Some(4), 212 => Some(5), 213 => Some(6), 214 => Some(7), 215 => Some(8), 145 => Some(9), 138 => Some(10), 139 => Some(11), 140 => Some(12), 141 => Some(13), 143 => Some(14), 89 => Some(15), 144 => Some(16), 216 => Some(17), 217 => Some(18), 218 => Some(19), 219 => Some(20), 142 => Some(21), 220 => Some(22), 221 => Some(23), 222 => Some(24), 223 => Some(25), 224 => Some(26), 225 => Some(27), 226 => Some(28), 227 => Some(29), 228 => Some(30), 229 => Some(31), 230 => Some(32), 231 => Some(33), 232 => Some(34), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S24>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S10 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S11 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S12 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S7>>,
    el_: Cell<f64>,
    sky_: JC<Arr<[f64; 3]>>,
    sunA_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    dayF_: Cell<f64>,
    nightF_: Cell<f64>,
    duskF_: Cell<f64>,
    wind_: Cell<f64>,
    wf_: Cell<f64>,
    dr_: Cell<f64>,
    sw_: Cell<f64>,
    fl_: Cell<f64>,
    wx_: Cell<Sym>,
    rain_: Cell<bool>,
    snow_: Cell<bool>,
    storm_: Cell<bool>,
    cloudy_: Cell<bool>,
    lights_: Cell<bool>,
    haze_: Cell<f64>,
    future_: Cell<Sym>,
    sa_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    m_: JC<R<S21>>,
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
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S14 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S15 {
    /// day dusk night
    d: [JC<R<S14>>; 3],
    x: Extra<R<S14>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(233), Sym(234), Sym(137), Sym(235), Sym(133), Sym(236), Sym(155), Sym(156), Sym(135), Sym(237), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 233 => Some(1), 234 => Some(2), 137 => Some(3), 235 => Some(4), 133 => Some(5), 236 => Some(6), 155 => Some(7), 156 => Some(8), 135 => Some(9), 237 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    /// ik lo sn s0 s1 s2 s3 h1 h2 h0 c1 c0 c2 cn g0 g2 ss g1 st sd b0 b1 t0 t1 t2 l0 l1 l2
    d: [JC<Arr<f64>>; 28],
    x: Extra<Arr<f64>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 28] = [Sym(205), Sym(206), Sym(139), Sym(181), Sym(182), Sym(183), Sym(184), Sym(186), Sym(187), Sym(185), Sym(189), Sym(188), Sym(190), Sym(191), Sym(195), Sym(197), Sym(207), Sym(196), Sym(198), Sym(199), Sym(203), Sym(204), Sym(200), Sym(201), Sym(202), Sym(192), Sym(193), Sym(194)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 205 => Some(0), 206 => Some(1), 139 => Some(2), 181 => Some(3), 182 => Some(4), 183 => Some(5), 184 => Some(6), 186 => Some(7), 187 => Some(8), 185 => Some(9), 189 => Some(10), 188 => Some(11), 190 => Some(12), 191 => Some(13), 195 => Some(14), 197 => Some(15), 207 => Some(16), 196 => Some(17), 198 => Some(18), 199 => Some(19), 203 => Some(20), 204 => Some(21), 200 => Some(22), 201 => Some(23), 202 => Some(24), 192 => Some(25), 193 => Some(26), 194 => Some(27), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S21 {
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
    en_: JC<Arr<R<S22>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S22 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S23 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S15>,
    g_SKY_KEYS_85: Arr<R<S16>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___L2_307: u16,
    g___L3_308: u16,
    g___c_313: R<S9>,
    g___skip_315: Cell<bool>,
    g___dur_316: Cell<f64>,
    g___evd_317: Arr<R<S10>>,
    g_DATA_3703: Arr<R<S4>>,
    g_MAPS_3708: Arr<R<S3>>,
    g_NZ_3709: Ta<f32>,
    g_C64_3710: Sym,
    g_RAMP_3712: Arr<Arr<[f64; 3]>>,
    g_GAP_3713: Arr<f64>,
    g_BLT_3714: Arr<f64>,
    g_PUL_3715: Arr<Arr<[f64; 2]>>,
    g_PH_4948: Ta<f32>,
    g_AM_4949: Ta<f32>,
    g_BEND_4951: Ta<f32>,
    g_NZ_4952: Ta<f32>,
    g_x_5142: Cell<i64>,
    g_y_5143: Cell<i64>,
    g_i_5144: Cell<i64>,
    g_v_5146: Cell<f64>,
    g_HL_5776: NMap<f64>,
    g_TB_5779: Ta<f32>,
    g_TM_5780: Ta<u8>,
    g_ton_5781: Cell<i64>,
    g_bx0_5782: Cell<f64>,
    g_bx1_5783: Cell<f64>,
    g_by0_5784: Cell<f64>,
    g_by1_5785: Cell<f64>,
    g_GM_5792: NMap<Ta<f32>>,
    g_PN_5798: Arr<Sym>,
    g_PAL_5799: Arr<Arr<Arr<[f64; 3]>>>,
    g_AIR_5800: Arr<Arr<f64>>,
    g_R1_5807: Arr<f64>,
    g_R2_5808: Arr<f64>,
    g_GC_5809: Ta<u8>,
    g_NZ_5810: Ta<f32>,
    g_GR_5811: Ta<f32>,
    g_FAN_5812: Ta<f32>,
    g_EDGE_5816: Arr<f64>,
    g_PTH_5817: Arr<[f64; 5]>,
    g_PM_5818: Ta<u8>,
    g_STM_5819: Arr<[f64; 4]>,
    g_SMK_5820: Ta<f32>,
    g_HR_5821: Arr<[f64; 4]>,
    g_SYC_5825: Arr<f64>,
    g_SHW_5826: Arr<f64>,
    g_CU_5827: Arr<Ta<f64>>,
    g_RK_5828: [f64; 6],
    g_PH_5830: Arr<f64>,
    g_ARC_5831: [f64; 5],
    g_LAN_5832: Arr<[f64; 4]>,
    g_s_5834: JC<R<S8>>,
    g_P_5835: JC<R<S18>>,
    g_t_5836: Cell<f64>,
    g_dt_5837: Cell<f64>,
    g_w_5838: JC<Ta<f64>>,
    g_r_5839: JC<Ta<f64>>,
    g_wd_5840: Cell<f64>,
    g_wu_5841: Cell<f64>,
    g_wn_5842: Cell<f64>,
    g_T3_5843: Cell<f64>,
    g_pg_5844: Cell<f64>,
    g_ik_5845: JC<Arr<f64>>,
    g_low_5846: JC<Arr<f64>>,
    g_snow_5847: JC<Arr<f64>>,
    g_GL_5848: JC<Arr<R<S19>>>,
    g_bg_5849: JC<Arr<Arr<f64>>>,
    g_stp_5850: Cell<i64>,
    g_toneInk_5851: JC<Arr<f64>>,
    g_toneA_5852: Cell<f64>,
    g_sunV_5853: Cell<f64>,
    g_moonV_5854: Cell<f64>,
    g_dark_5855: Cell<f64>,
    g_WHITE_5856: Arr<f64>,
    g_FIRE_5857: [f64; 3],
    g_LAMP_5858: Arr<f64>,
    g_WIND_5859: Arr<f64>,
    g_GUST_5860: Arr<f64>,
    g_LOADS_5861: Arr<f64>,
    g_WETS_5862: Arr<f64>,
    g_CP1_5874: Arr<[f64; 3]>,
    g_CP2_5875: Arr<[f64; 3]>,
    g_CH1_5876: Arr<[f64; 3]>,
    g_HU_5890: Ta<f64>,
    g_HNA_5891: Ta<i32>,
    g_HLA_5892: Ta<i32>,
    g_CAN_5908: Arr<[f64; 4]>,
    g_BE_5910: Arr<[f64; 3]>,
    g_OPEN_5914: Arr<f64>,
    g_CT_5918: Ta<f64>,
    g_GPX_5919: JC<Ta<i32>>,
    g_PUD_5925: Arr<[f64; 3]>,
    g_LS_5932: Arr<Arr<[f64; 2]>>,
    g_SV_5945: Arr<f64>,
    g_SKY_5946: Ta<u8>,
    g_x_6043: Cell<i64>,
    g_y_6044: Cell<i64>,
    g_u_6047: Cell<f64>,
    g_n_6049: Cell<i64>,
    g_a_6054: Cell<f64>,
    g_b_6055: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "bamboogrove";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___L3_308: Ld::ld(r), g___c_313: Ld::ld(r), g___skip_315: Ld::ld(r), g___dur_316: Ld::ld(r), g___evd_317: Ld::ld(r), g_DATA_3703: Ld::ld(r), g_MAPS_3708: Ld::ld(r), g_NZ_3709: Ld::ld(r), g_C64_3710: Ld::ld(r), g_RAMP_3712: Ld::ld(r), g_GAP_3713: Ld::ld(r), g_BLT_3714: Ld::ld(r), g_PUL_3715: Ld::ld(r), g_PH_4948: Ld::ld(r), g_AM_4949: Ld::ld(r), g_BEND_4951: Ld::ld(r), g_NZ_4952: Ld::ld(r), g_x_5142: Ld::ld(r), g_y_5143: Ld::ld(r), g_i_5144: Ld::ld(r), g_v_5146: Ld::ld(r), g_HL_5776: Ld::ld(r), g_TB_5779: Ld::ld(r), g_TM_5780: Ld::ld(r), g_ton_5781: Ld::ld(r), g_bx0_5782: Ld::ld(r), g_bx1_5783: Ld::ld(r), g_by0_5784: Ld::ld(r), g_by1_5785: Ld::ld(r), g_GM_5792: Ld::ld(r), g_PN_5798: Ld::ld(r), g_PAL_5799: Ld::ld(r), g_AIR_5800: Ld::ld(r), g_R1_5807: Ld::ld(r), g_R2_5808: Ld::ld(r), g_GC_5809: Ld::ld(r), g_NZ_5810: Ld::ld(r), g_GR_5811: Ld::ld(r), g_FAN_5812: Ld::ld(r), g_EDGE_5816: Ld::ld(r), g_PTH_5817: Ld::ld(r), g_PM_5818: Ld::ld(r), g_STM_5819: Ld::ld(r), g_SMK_5820: Ld::ld(r), g_HR_5821: Ld::ld(r), g_SYC_5825: Ld::ld(r), g_SHW_5826: Ld::ld(r), g_CU_5827: Ld::ld(r), g_RK_5828: Ld::ld(r), g_PH_5830: Ld::ld(r), g_ARC_5831: Ld::ld(r), g_LAN_5832: Ld::ld(r), g_s_5834: Ld::ld(r), g_P_5835: Ld::ld(r), g_t_5836: Ld::ld(r), g_dt_5837: Ld::ld(r), g_w_5838: Ld::ld(r), g_r_5839: Ld::ld(r), g_wd_5840: Ld::ld(r), g_wu_5841: Ld::ld(r), g_wn_5842: Ld::ld(r), g_T3_5843: Ld::ld(r), g_pg_5844: Ld::ld(r), g_ik_5845: Ld::ld(r), g_low_5846: Ld::ld(r), g_snow_5847: Ld::ld(r), g_GL_5848: Ld::ld(r), g_bg_5849: Ld::ld(r), g_stp_5850: Ld::ld(r), g_toneInk_5851: Ld::ld(r), g_toneA_5852: Ld::ld(r), g_sunV_5853: Ld::ld(r), g_moonV_5854: Ld::ld(r), g_dark_5855: Ld::ld(r), g_WHITE_5856: Ld::ld(r), g_FIRE_5857: Ld::ld(r), g_LAMP_5858: Ld::ld(r), g_WIND_5859: Ld::ld(r), g_GUST_5860: Ld::ld(r), g_LOADS_5861: Ld::ld(r), g_WETS_5862: Ld::ld(r), g_CP1_5874: Ld::ld(r), g_CP2_5875: Ld::ld(r), g_CH1_5876: Ld::ld(r), g_HU_5890: Ld::ld(r), g_HNA_5891: Ld::ld(r), g_HLA_5892: Ld::ld(r), g_CAN_5908: Ld::ld(r), g_BE_5910: Ld::ld(r), g_OPEN_5914: Ld::ld(r), g_CT_5918: Ld::ld(r), g_GPX_5919: Ld::ld(r), g_PUD_5925: Ld::ld(r), g_LS_5932: Ld::ld(r), g_SV_5945: Ld::ld(r), g_SKY_5946: Ld::ld(r), g_x_6043: Ld::ld(r), g_y_6044: Ld::ld(r), g_u_6047: Ld::ld(r), g_n_6049: Ld::ld(r), g_a_6054: Ld::ld(r), g_b_6055: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_315.get(), self.g___dur_316.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_941(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_940(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
        self.call3(self.g___L3_308);
    }

    fn f_bit_593(&self, c_3775: i64, P_3765: &Ta<u16>, rng_3762: &Cell<i64>, code_3763: &Cell<f64>, B_3759: &Arr<f64>, at_3764: &Cell<i64>) -> i64 {
        let mut q_3776: i64 = 0;
        let mut b_3777: i64 = 0;
        let mut r_3778: i64 = 0;
        q_3776 = P_3765.geti(c_3775);
        b_3777 = (i64f(m::floor(((rng_3762.get() as f64) / 2048.0))) * q_3776);
        if (code_3763.get() < (b_3777 as f64)) {
            rng_3762.set(b_3777);;
            P_3765.seti(c_3775, (q_3776 + (i32i((2048 - q_3776)) >> (4 & 31))));;
            r_3778 = 0;;
        } else {
            code_3763.set((code_3763.get() - (b_3777 as f64)));;
            rng_3762.set((rng_3762.get() - b_3777));;
            P_3765.seti(c_3775, (q_3776 - (i32i(q_3776) >> (4 & 31))));;
            r_3778 = 1;;
        }
        'l1: while (rng_3762.get() < 16777216) {
            rng_3762.set((rng_3762.get() * 256));;
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3778;
    }

    fn f_sym_594(&self, c_3779: i64, n_3780: i64, P_3765: &Ta<u16>, rng_3762: &Cell<i64>, code_3763: &Cell<f64>, B_3759: &Arr<f64>, at_3764: &Cell<i64>) -> i64 {
        let mut m_3781: i64 = 0;
        let mut i_3782: i64 = 0;
        m_3781 = 1;
        i_3782 = 0;;
        'l1: while (i_3782 < n_3780) {
            m_3781 = (i32i(i32i(i32i(m_3781) << (1 & 31))) | i32i(self.f_bit_593((c_3779 + m_3781), &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764)));;
            i_3782 = i_3782 + 1;
        }
        return (m_3781 - i32i(i32i(1) << (n_3780 & 31)));
    }

    fn f_open_592(&self, n_3753: f64) -> R<S3> {
        let mut s_3754: Sym = Sym(0);
        let mut L_3755: NMap<f64> = <NMap<f64>>::u();
        let mut i_3756: i64 = 0;
        let mut x_3757: i64 = 0;
        let mut y_3758: i64 = 0;
        let mut B_3759: Arr<f64> = <Arr<f64>>::u();
        let mut v_3760: i64 = 0;
        let mut k_3761: i64 = 0;
        let rng_3762 = Cell::new(0);
        let code_3763 = Cell::new(f64::NAN);
        let at_3764 = Cell::new(0);
        let mut P_3765: Ta<u16> = <Ta<u16>>::u();
        let mut A_3766: Ta<u8> = <Ta<u8>>::u();
        let mut H_3767: Ta<u8> = <Ta<u8>>::u();
        let mut U_3768: Ta<u8> = <Ta<u8>>::u();
        let mut l_3769: i64 = 0;
        let mut u_3770: i64 = 0;
        let mut p_3771: i64 = 0;
        let mut a_3772: i64 = 0;
        let mut k_2_7903: i64 = 0;
        let mut k_3_7904: i64 = 0;
        let mut k_4_7905: i64 = 0;
        let mut i_2_7906: i64 = 0;
        let mut i_3_7907: i64 = 0;
        let mut i_4_7908: i64 = 0;
        let mut p_2_7913: i64 = 0;
        if self.g_MAPS_3708.getf(n_3753).some() {
            return self.g_MAPS_3708.getf(n_3753);
        }
        s_3754 = self.g_DATA_3703.atf(n_3753).b_.get();
        L_3755 = <NMap<f64>>::of();
        B_3759 = Arr::<f64>::of(vec![]);
        v_3760 = 0;
        k_3761 = 0;
        rng_3762.set(4294967295);
        code_3763.set(0.0);
        at_3764.set(1);
        P_3765 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3766 = Ta::<u8>::new(((148 * 40) as f64));
        H_3767 = Ta::<u8>::new(((148 * 40) as f64));
        U_3768 = Ta::<u8>::new(((148 * 40) as f64));
        i_3756 = 0;;
        'l1: while (i_3756 < 64) {
            L_3755.set((self.st.char_at(self.g_C64_3710, (i_3756 as f64)).0 as f64), (i_3756 as f64));;
            i_3756 = i_3756 + 1;
        }
        i_2_7906 = 0;;
        'l2: while (i_2_7906 < self.st.len(s_3754)) {
            v_3760 = (i32i(i32i(i32i(v_3760) << (6 & 31))) | i32f(L_3755.get((self.st.char_at(s_3754, (i_2_7906 as f64)).0 as f64))));;
            k_3761 = (k_3761 + 6);;
            if (k_3761 >= 8) {
                k_3761 = (k_3761 - 8);;
                let _ = B_3759.push(((i32i((i32i(v_3760) >> (k_3761 & 31))) & i32i(255)) as f64));
                v_3760 = (i32i(v_3760) & i32i((i32i(i32i(1) << (k_3761 & 31)) - 1)));;
            }
            i_2_7906 = i_2_7906 + 1;
        }
        i_3_7907 = 0;;
        'l3: while (i_3_7907 < 4) {
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7907 = i_3_7907 + 1;
        }
        y_3758 = 0;;
        'l4: while (y_3758 < 40) {
            x_3757 = 0;;
            'l5: while (x_3757 < 148) {
                'c5: {
                    i_4_7908 = ((y_3758 * 148) + x_3757);;
                    l_3769 = (if (x_3757 != 0) { (i_4_7908 - 1) } else { (-1) });;
                    u_3770 = (if (y_3758 != 0) { (i_4_7908 - 148) } else { (-1) });;
                    a_3772 = { let t1 = i_4_7908; let t2 = self.f_sym_594((((((if (l_3769 < 0) { 0 } else { A_3766.geti(l_3769) }) * 16) + ((if (u_3770 < 0) { 0 } else { A_3766.geti(u_3770) }) * 4)) + (if ((u_3770 < 0) || (x_3757 == (148 - 1))) { 0 } else { A_3766.geti((u_3770 + 1)) })) * 4), 2, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); A_3766.seti(t1, t2); t2 };;
                    if !(a_3772 != 0) {
                        if (l_3769 >= 0) {
                            H_3767.seti(i_4_7908, H_3767.geti(l_3769));;
                            U_3768.seti(i_4_7908, U_3768.geti(l_3769));;
                        }
                        break 'c5;
                    }
                    p_3771 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { H_3767.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { H_3767.geti(l_3769) } else { (i32i(((H_3767.geti(l_3769) + H_3767.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    k_2_7903 = (if ((l_3769 < 0) || (u_3770 < 0)) { 0 } else { 3.min((H_3767.geti(l_3769) - H_3767.geti(u_3770)).abs()) });;
                    { let t3 = i_4_7908; let t4 = self.f_sym_594((1024 + (((p_3771 * 4) + k_2_7903) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); H_3767.seti(t3, t4); };
                    k_3_7904 = (H_3767.geti(i_4_7908) - p_3771);;
                    k_4_7905 = (if (k_3_7904 < (-1)) { 0 } else { (if (k_3_7904 < 0) { 1 } else { (if (k_3_7904 == 0) { 2 } else { (if (k_3_7904 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7913 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { U_3768.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { U_3768.geti(l_3769) } else { (i32i(((U_3768.geti(l_3769) + U_3768.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7908; let t6 = self.f_sym_594((4096 + (((p_2_7913 * 5) + k_4_7905) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); U_3768.seti(t5, t6); };
                }
                x_3757 = x_3757 + 1;
            }
            y_3758 = y_3758 + 1;
        }
        return { let t7 = n_3753; let t8 = R::new(S3 { A_: JC::new(A_3766.clone()), H_: JC::new(H_3767.clone()), U_: JC::new(U_3768.clone()) }); self.g_MAPS_3708.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4017: i64 = 0;
        i_4017 = 0;
        'l1: while (i_4017 < 11) {
            let _ = self.f_open_592((i_4017 as f64));
            i_4017 = i_4017 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1427: &R<S0>, c_1428: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1427.clone()), tod_: Cell::new(o_1427.tod_.get()), day_: Cell::new((o_1427.tod_.get() == Sym(130))), dusk_: Cell::new((o_1427.tod_.get() == Sym(131))), night_: Cell::new((o_1427.tod_.get() == Sym(132))), wx_: Cell::new(o_1427.wx_.get()), wind_: Cell::new(o_1427.wind_.get()), haze_: Cell::new(o_1427.haze_.get()), lights_: Cell::new(o_1427.lights_.get()), rain_: Cell::new(((o_1427.wx_.get() == Sym(133)) || (o_1427.wx_.get() == Sym(134)))), snow_: Cell::new((o_1427.wx_.get() == Sym(135))), storm_: Cell::new((o_1427.wx_.get() == Sym(134))), clear_: Cell::new((o_1427.wx_.get() == Sym(136))), t_: Cell::new(c_1428.t_.get()), dt_: Cell::new({ let t0 = c_1428.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1427.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_369: i64, y_370: i64, w_371: i64, h_372: i64) {
        self.g_clip_6.x0_.set((0.max(x_369) as f64));;
        self.g_clip_6.y0_.set((0.max(y_370) as f64));;
        self.g_clip_6.x1_.set((128.min((x_369 + w_371)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_370 + h_372)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_324: f64, a_325: i64, b_326: i64) -> f64 {
        return (if (v_324 < (a_325 as f64)) { (a_325 as f64) } else { (if (v_324 > (b_326 as f64)) { (b_326 as f64) } else { v_324 }) });
    }

    fn f_C_1(&self, h_321: [f64; 3]) -> [f64; 3] {
        let mut c_322: f64 = f64::NAN;
        let mut v_323: f64 = f64::NAN;
        return h_321;
    }

    fn f_lin9_6(&self, v_335: f64) -> f64 {
        let mut v_335 = v_335;
        v_335 = (v_335 / 255.0);;
        return (if (v_335 <= 0.04045) { (v_335 / 12.92) } else { m::pow(((v_335 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_341: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_341 >= 0.0) && (v_341 <= 255.0)) && (v_341 == (i64f(m::floor(v_341)) as f64))) { l_g_LIN9_17.getf(v_341) } else { self.f_lin9_6(v_341) });
    }

    fn f_toLab_11(&self, c_345: [f64; 3]) -> [f64; 3] {
        let mut r_346: f64 = f64::NAN;
        let mut g_347: f64 = f64::NAN;
        let mut b_348: f64 = f64::NAN;
        let mut l_349: f64 = f64::NAN;
        let mut m_350: f64 = f64::NAN;
        let mut s_351: f64 = f64::NAN;
        let mut c_2_6757: [f64; 3] = <[f64; 3]>::u();
        c_2_6757 = self.f_C_1(c_345);;
        r_346 = self.f_lin_9(c_2_6757[0]);
        g_347 = self.f_lin_9(c_2_6757[1]);
        b_348 = self.f_lin_9(c_2_6757[2]);
        l_349 = m::cbrt((((0.4122214708 * r_346) + (0.5363325363 * g_347)) + (0.0514459929 * b_348)));
        m_350 = m::cbrt((((0.2119034982 * r_346) + (0.6806995451 * g_347)) + (0.1073969566 * b_348)));
        s_351 = m::cbrt((((0.0883024619 * r_346) + (0.2817188376 * g_347)) + (0.6299787005 * b_348)));
        return [(((0.2104542553 * l_349) + (0.793617785 * m_350)) - (0.0040720468 * s_351)), (((1.9779984951 * l_349) - (2.428592205 * m_350)) + (0.4505937099 * s_351)), (((0.0259040371 * l_349) + (0.7827717662 * m_350)) - (0.808675766 * s_351))];
    }

    fn f_labOf_13(&self, h_356: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_356);
    }

    fn f_dlin_10(&self, v_342: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_343: i64 = 0;
        let mut i_344: i64 = 0;
        a_343 = 0;
        i_344 = 128;;
        'l1: while (i_344 >= 1) {
            if (v_342 >= l_g_DLI9_18.get(((a_343 + i_344) - 1))) {
                a_343 = (a_343 + i_344);;
            }
            i_344 = (i32i(i_344) >> (1 & 31));;
        }
        return a_343;
    }

    fn f_fromLab_12(&self, L_352: [f64; 3]) -> [f64; 3] {
        let mut l_353: f64 = f64::NAN;
        let mut m_354: f64 = f64::NAN;
        let mut s_355: f64 = f64::NAN;
        let mut l_2_6758: f64 = f64::NAN;
        let mut m_2_6759: f64 = f64::NAN;
        let mut s_2_6760: f64 = f64::NAN;
        l_353 = ((L_352[0] + (0.3963377774 * L_352[1])) + (0.2158037573 * L_352[2]));
        m_354 = ((L_352[0] - (0.1055613458 * L_352[1])) - (0.0638541728 * L_352[2]));
        s_355 = ((L_352[0] - (0.0894841775 * L_352[1])) - (1.291485548 * L_352[2]));
        l_2_6758 = ((l_353 * l_353) * l_353);;
        m_2_6759 = ((m_354 * m_354) * m_354);;
        s_2_6760 = ((s_355 * s_355) * s_355);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6758) - (3.3077115913 * m_2_6759)) + (0.2309699292 * s_2_6760))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6758) + (2.6097574011 * m_2_6759)) - (0.3413193965 * s_2_6760))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6758) - (0.7034186147 * m_2_6759)) + (1.707614701 * s_2_6760))) as f64)];
    }

    fn f_mixLab_14(&self, a_357: [f64; 3], b_358: [f64; 3], t_359: f64) -> [f64; 3] {
        let mut A_360: [f64; 3] = <[f64; 3]>::u();
        let mut B_361: [f64; 3] = <[f64; 3]>::u();
        A_360 = self.f_labOf_13(a_357);
        B_361 = self.f_labOf_13(b_358);
        return self.f_fromLab_12([(A_360[0] + ((B_361[0] - A_360[0]) * t_359)), (A_360[1] + ((B_361[1] - A_360[1]) * t_359)), (A_360[2] + ((B_361[2] - A_360[2]) * t_359))]);
    }

    fn f_skyAt_75(&self, el_721: f64) -> Arr<[f64; 3]> {
        let mut k_722: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_723: i64 = 0;
        let mut t_724: f64 = f64::NAN;
        k_722 = self.g_SKY_KEYS_85.clone();
        if (el_721 <= k_722.at(0).e_.get()) {
            return k_722.at(0).c_.get();
        }
        if (el_721 >= k_722.at((k_722.len() - 1)).e_.get()) {
            return k_722.at((k_722.len() - 1)).c_.get();
        }
        i_723 = 1;;
        'l1: while (i_723 < k_722.len()) {
            if (el_721 <= k_722.at(i_723).e_.get()) {
                t_724 = ((el_721 - k_722.at((i_723 - 1)).e_.get()) / (k_722.at(i_723).e_.get() - k_722.at((i_723 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_725: f64 = b0_;         return self.f_mixLab_14(k_722.at((i_723 - 1)).c_.r().getf(n_725), k_722.at(i_723).c_.r().getf(n_725), t_724);
 });
            }
            i_723 = i_723 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_819: &R<S9>, o_820: &R<S0>) -> R<S12> {
        let mut s_821: R<S7> = <R<S7>>::u();
        let mut T_822: R<S14> = <R<S14>>::u();
        let mut dt_823: f64 = f64::NAN;
        let mut t_824: f64 = f64::NAN;
        let mut storm_825: bool = false;
        let mut kk_826: f64 = f64::NAN;
        let mut wf_827: f64 = f64::NAN;
        let mut el_828: f64 = f64::NAN;
        s_821 = c_819.st_.r().wk_.get();
        if !s_821.clone().some() {
            s_821 = { let t0 = c_819.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_820.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_820.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_820.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_822 = { let t2 = self.g_TOD_84.dg(o_820.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_823 = m::min(0.1, { let t3 = c_819.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_824 = c_819.t_.get();
        storm_825 = (o_820.wx_.get() == Sym(134));
        if (s_821.el_.get().is_nan()) {
            s_821.el_.set(T_822.el_.get());;
            s_821.bx_.set(T_822.bx_.get());;
            s_821.by_.set(T_822.by_.get());;
        }
        kk_826 = (1.0 - m::exp(((-dt_823) * 1.3)));
        {  let t4 = s_821.el_.get(); let t5 = (t4 + ((T_822.el_.get() - s_821.el_.get()) * kk_826)); s_821.el_.set(t5);  };
        {  let t6 = s_821.bx_.get(); let t7 = (t6 + ((T_822.bx_.get() - s_821.bx_.get()) * kk_826)); s_821.bx_.set(t7);  };
        {  let t8 = s_821.by_.get(); let t9 = (t8 + ((T_822.by_.get() - s_821.by_.get()) * kk_826)); s_821.by_.set(t9);  };
        {  let t10 = s_821.wind_.get(); let t11 = (t10 + ((o_820.wind_.get() - s_821.wind_.get()) * (1.0 - m::exp(((-dt_823) * 0.8))))); s_821.wind_.set(t11);  };
        wf_827 = (s_821.wind_.get() / 40.0);
        {  let t12 = s_821.dr_.get(); let t13 = (t12 + (dt_823 * (0.9 + (s_821.wind_.get() * 0.35)))); s_821.dr_.set(t13);  };
        {  let t14 = s_821.sw_.get(); let t15 = (t14 + (dt_823 * (0.7 + (wf_827 * 3.0)))); s_821.sw_.set(t15);  };
        if (storm_825 && (self.rng.next() < (dt_823 * 0.45))) {
            s_821.fl_.set(1.0);;
            s_821.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_821.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_821.fl_.set(m::max(0.0, (s_821.fl_.get() - (dt_823 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_821.sa_.get() + (dt_823 * (if (o_820.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_820.wx_.get() == Sym(133)) || storm_825) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_821.sa_.set(t16); };
        el_828 = s_821.el_.get();
        return { let t17: f64 = t_824; let t18: f64 = dt_823; let t19: R<S7> = s_821.clone(); let t20: f64 = el_828; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_828); let t22: f64 = self.f_clamp_2(((el_828 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_821.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_821.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_828 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_828) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_828 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_821.wind_.get(); let t29: f64 = wf_827; let t30: f64 = s_821.dr_.get(); let t31: f64 = s_821.sw_.get(); let t32: f64 = s_821.fl_.get(); let t33: Sym = o_820.wx_.get(); let t34: bool = ((o_820.wx_.get() == Sym(133)) || storm_825); let t35: bool = (o_820.wx_.get() == Sym(135)); let t36: bool = storm_825; let t37: bool = (o_820.wx_.get() != Sym(136)); let t38: bool = o_820.lights_.get(); let t39: f64 = o_820.haze_.get(); let t40: Sym = o_820.future_.get(); let t41: f64 = s_821.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_933(&self, n_6677: f64) -> Ta<f64> {
        let mut r_6678: Ta<f64> = <Ta<f64>>::u();
        r_6678 = Ta::<f64>::new(12.0);
        r_6678.setif(n_6677, 1);;
        return r_6678.clone();
    }

    fn f_gust_886(&self, x_6269: f64) -> f64 {
        let mut u_6270: f64 = f64::NAN;
        u_6270 = ((x_6269 - self.g_s_5834.r().d[17].get()) / ((if (x_6269 > self.g_s_5834.r().d[17].get()) { 14 } else { 34 }) as f64));
        return (if ((u_6270 * u_6270) > 6.0) { 0.0 } else { (self.g_s_5834.r().d[16].get() * m::exp(((-u_6270) * u_6270))) });
    }

    fn f_clamp_828_0(&self, v_5952: f64, a_5953: f64, b_5954: f64) -> f64 {
        return (if (v_5952 < a_5953) { a_5953 } else { (if (v_5952 > b_5954) { b_5954 } else { v_5952 }) });
    }

    fn f_sway_887(&self) {
        let mut i_6271: i64 = 0;
        let mut z_6272: Ta<f64> = <Ta<f64>>::u();
        let mut W0_6273: f64 = f64::NAN;
        let mut g_6274: f64 = f64::NAN;
        let mut tg_6275: f64 = f64::NAN;
        let mut a_6276: f64 = f64::NAN;
        let mut ld_6277: f64 = f64::NAN;
        let mut G_6278: f64 = f64::NAN;
        W0_6273 = self.g_s_5834.r().d[15].get();
        i_6271 = 0;;
        'l1: while (i_6271 < 34) {
            z_6272 = self.g_CU_5827.get(i_6271);;
            G_6278 = self.f_gust_886(z_6272.get(0));;
            g_6274 = ((0.72 + (0.3 * m::sin((((self.g_t_5836.get() * (0.7 + (0.8 * m::min(1.0, W0_6273)))) - (z_6272.get(0) * 0.045)) - (z_6272.get(4) * 0.4))))) + (0.12 * m::sin(((self.g_t_5836.get() * (1.5 + (1.6 * m::min(1.0, W0_6273)))) + self.g_PH_5830.get(i_6271)))));;
            ld_6277 = (self.g_s_5834.r().d[14].get() * (if (self.g_s_5834.r().rel_.r().get(i_6271) > 0.0) { 0.12 } else { 1.0 }));;
            { let t0 = (self.g_s_5834.r().ld_.get()); let t1 = i_6271; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_828_0((ld_6277 - self.g_s_5834.r().ld_.r().get(i_6271)), ((-2.2) * self.g_dt_5837.get()), (0.13 * self.g_dt_5837.get()))); t0.set(t1, t3);  };
            if (self.g_s_5834.r().rel_.r().get(i_6271) > 0.0) {
                { let t4 = (self.g_s_5834.r().rel_.get()); let t5 = i_6271; let t6 = t4.get(t5); let t7 = (t6 - self.g_dt_5837.get()); t4.set(t5, t7);  };
            }
            tg_6275 = ((((z_6272.get(5) * z_6272.get(7)) + (z_6272.get(8) * ((W0_6273 * g_6274) + G_6278))) + (((z_6272.get(5) * z_6272.get(9)) * self.g_s_5834.r().ld_.r().get(i_6271)) * (1.0 - (0.4 * self.f_clamp_828_0(W0_6273, 0.0, 1.0))))) + (0.02 * m::sin(((self.g_t_5836.get() * 0.8) + self.g_PH_5830.get(i_6271)))));;
            a_6276 = (((tg_6275 - self.g_s_5834.r().b_.r().get(i_6271)) * ((if (z_6272.get(4) == 2.0) { 26 } else { 15 }) as f64)) - (self.g_s_5834.r().bv_.r().get(i_6271) * 1.5));;
            { let t8 = (self.g_s_5834.r().bv_.get()); let t9 = i_6271; let t10 = t8.get(t9); let t11 = (t10 + (a_6276 * self.g_dt_5837.get())); t8.set(t9, t11);  };
            { let t12 = (self.g_s_5834.r().b_.get()); let t13 = i_6271; let t14 = t12.get(t13); let t15 = (t14 + (self.g_s_5834.r().bv_.r().get(i_6271) * self.g_dt_5837.get())); t12.set(t13, t15);  };
            i_6271 = i_6271 + 1;
        }
    }

    fn f_hs_831_0(&self, n_5962: f64) -> f64 {
        let mut n_2_8927: f64 = f64::NAN;
        n_2_8927 = (m::sin(((n_5962 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8927 - (i64f(m::floor(n_2_8927)) as f64));
    }

    fn f_clamp_828_1(&self, v_5952: i64, a_5953: i64, b_5954: i64) -> i64 {
        return (if (v_5952 < a_5953) { a_5953 } else { (if (v_5952 > b_5954) { b_5954 } else { v_5952 }) });
    }

    fn f_clamp_828_2(&self, v_5952: f64, a_5953: i64, b_5954: i64) -> f64 {
        return (if (v_5952 < (a_5953 as f64)) { (a_5953 as f64) } else { (if (v_5952 > (b_5954 as f64)) { (b_5954 as f64) } else { v_5952 }) });
    }

    fn f_lerp_829(&self, a_5955: f64, b_5956: f64, t_5957: f64) -> f64 {
        return (a_5955 + ((b_5956 - a_5955) * t_5957));
    }

    fn f_along_846_0(&self, A_6038: &Arr<f64>, v_6039: f64) -> f64 {
        let mut i_6040: i64 = 0;
        i_6040 = 0;
        'l1: while (i_6040 < (A_6038.len() - 2)) {
            if (v_6039 < A_6038.get((i_6040 + 2))) {
                return self.f_lerp_829(A_6038.get((i_6040 + 1)), A_6038.get((i_6040 + 3)), self.f_clamp_828_2(((v_6039 - A_6038.get(i_6040)) / (A_6038.get((i_6040 + 2)) - A_6038.get(i_6040))), 0, 1));
            }
            i_6040 = (i_6040 + 2);;
        }
        return A_6038.get((A_6038.len() - 1));
    }

    fn f_litter_889(&self) {
        let l_g_SMK_5820 = self.g_SMK_5820.sl();
        let mut i_6283: i64 = 0;
        let mut p_6284: Arr<f64> = <Arr<f64>>::u();
        let mut y_6285: i64 = 0;
        let mut k_6286: f64 = f64::NAN;
        let mut G_6287: f64 = f64::NAN;
        let mut k_3_9050: i64 = 0;
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[17].get(); let t2 = (t1 + (self.g_dt_5837.get() * (34.0 + (34.0 * m::min(1.2, self.g_s_5834.r().d[15].get()))))); t0.d[17].set(t2);  };
        if (self.g_s_5834.r().d[17].get() > 250.0) {
            self.g_s_5834.r().d[17].set(-40.0);;
            { let t3 = self.g_s_5834.get(); let t4 = t3.d[18].get(); let n_ = t4 + 1.0; t3.d[18].set(n_);  };
        }
        if ((((self.g_s_5834.r().d[11].get() < 0.4) && (self.g_s_5834.r().d[17].get() > -10.0)) && (self.g_s_5834.r().d[17].get() < 135.0)) && (self.g_s_5834.r().d[16].get() > 0.1)) {
            { let t5 = self.g_s_5834.get(); let t6 = t5.d[19].get(); let t7 = (t6 + ((self.g_dt_5837.get() * 26.0) * m::min(1.0, (self.g_s_5834.r().d[16].get() * 3.0)))); t5.d[19].set(t7);  };
            'l1: while (self.g_s_5834.r().d[19].get() > 1.0) {
                { let t8 = self.g_s_5834.get(); let t9 = t8.d[19].get(); let t10 = (t9 - 1.0); t8.d[19].set(t10);  };
                k_6286 = { let t11 = self.g_s_5834.get(); let t12 = t11.d[20].get(); let n_ = t12 + 1.0; t11.d[20].set(n_); n_ };;
                if (self.g_s_5834.r().lf_.r().len() < 64) {
                    let _ = (self.g_s_5834.r().lf_.get()).push(Arr::<f64>::of(vec![((self.g_s_5834.r().d[17].get() - 24.0) + (34.0 * self.f_hs_831_0((k_6286 * 1.3)))), (-3.0 - (5.0 * self.f_hs_831_0((k_6286 * 2.1)))), 1e-9, (11.0 + (7.0 * self.f_hs_831_0((k_6286 * 3.7)))), (self.f_hs_831_0((k_6286 * 4.9)) * 6.0), (k_6286 % 5.0), (48.0 + (15.0 * self.f_hs_831_0((k_6286 * 6.3)))), (-(1e-9))]));
                }
            }
        }
        i_6283 = (self.g_s_5834.r().lf_.r().len() - 1);;
        'l2: while (i_6283 >= 0) {
            p_6284 = self.g_s_5834.r().lf_.r().get(i_6283);;
            if (p_6284.get(7) <= 0.0) {
                G_6287 = ((self.g_s_5834.r().d[15].get() * 40.0) + (50.0 * self.f_gust_886(p_6284.get(0))));;
                {  let t13 = p_6284.get(2); let t14 = (t13 + (((G_6287 - p_6284.get(2)) * self.g_dt_5837.get()) * 2.0)); p_6284.set(2, t14);  };
                {  let t15 = p_6284.get(0); let t16 = (t15 + ((p_6284.get(2) + (9.0 * m::cos((p_6284.get(4) + (p_6284.get(1) * 0.17))))) * self.g_dt_5837.get())); p_6284.set(0, t16);  };
                {  let t17 = p_6284.get(1); let t18 = (t17 + ((p_6284.get(3) * (1.0 + (0.5 * m::sin(((p_6284.get(4) * 2.0) + (p_6284.get(1) * 0.34)))))) * self.g_dt_5837.get())); p_6284.set(1, t18);  };
                if (p_6284.get(1) >= p_6284.get(6)) {
                    p_6284.set(7, (0.000001 + self.g_dt_5837.get()));;
                }
                if (p_6284.get(0) > 134.0) {
                    let _ = self.g_s_5834.r().lf_.r().splice((i_6283 as f64), 1.0, vec![]);
                }
            } else {
                {  let t19 = p_6284.get(7); let t20 = (t19 + self.g_dt_5837.get()); p_6284.set(7, t20);  };
                k_3_9050 = self.f_clamp_828_1(i64f(m::floor(p_6284.get(0))), 0, 127);;
                y_6285 = self.f_clamp_828_1(i64f(m::floor(p_6284.get(1))), 0, 63);;
                if ((l_g_SMK_5820.get(((y_6285 * 128) + k_3_9050)) > 0.0) && (l_g_SMK_5820.get(((y_6285 * 128) + k_3_9050)) < 1.2)) {
                    {  let t21 = p_6284.get(0); let t22 = (t21 - (self.g_dt_5837.get() * (6.0 + (5.0 * self.g_s_5834.r().d[10].get())))); p_6284.set(0, t22);  };
                    {  let t23 = self.f_along_846_0(&self.g_SYC_5825, p_6284.get(0)); p_6284.set(1, t23); };
                    if (p_6284.get(0) < -3.0) {
                        let _ = self.g_s_5834.r().lf_.r().splice((i_6283 as f64), 1.0, vec![]);
                    }
                } else {
                    if (p_6284.get(7) > (7.0 + p_6284.get(4))) {
                        let _ = self.g_s_5834.r().lf_.r().splice((i_6283 as f64), 1.0, vec![]);
                    }
                }
            }
            i_6283 = i_6283 - 1;
        }
    }

    fn f_setup_934(&self, c_6679: &R<S9>, lampOn_6680: i64) {
        let mut i_6681: i64 = 0;
        let mut T0_6682: f64 = f64::NAN;
        let mut i_2_9228: i64 = 0;
        self.g_s_5834.set({ let t0 = c_6679.st_.get(); let t1 = { let t2: Ta<f64> = self.f_one_933(self.g_pg_5844.get()); let t3: Ta<f64> = self.f_one_933(self.g_pg_5844.get()); let t4: Ta<f64> = self.f_one_933(self.g_pg_5844.get()); let t5: Ta<f64> = self.f_one_933(self.g_pg_5844.get()); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: f64 = self.g_pg_5844.get(); let t8: f64 = self.g_T3_5843.get(); let t9: f64 = 99.0; let t10: f64 = 1e-9; let t11: f64 = 1e-9; let t12: f64 = 0.0; let t13: f64 = 1e-9; let t14: f64 = (((if (self.g_T3_5843.get() == 1.0) { 37 } else { 60 }) as f64) + 1e-9); let t15: f64 = (((if (self.g_T3_5843.get() == 2.0) { 14 } else { (-14) }) as f64) + 1e-9); let t16: f64 = ((lampOn_6680 as f64) + 1e-9); let t17: f64 = (self.g_WETS_5862.getf(self.g_pg_5844.get()) + 1e-9); let t18: f64 = (((if (self.g_pg_5844.get() == 9.0) { 1 } else { 0 }) as f64) + 1e-9); let t19: f64 = (((if (self.g_pg_5844.get() == 8.0) { 1 } else { 0 }) as f64) + 1e-9); let t20: f64 = ((if (self.g_pg_5844.get() == 7.0) { 0.9 } else { 0.0 }) + 1e-9); let t21: f64 = (self.g_LOADS_5861.getf(self.g_pg_5844.get()) + 1e-9); let t22: f64 = (self.g_WIND_5859.getf(self.g_pg_5844.get()) + 1e-9); let t23: f64 = (self.g_GUST_5860.getf(self.g_pg_5844.get()) + 1e-9); let t24: f64 = (-50.0 + 1e-9); let t25: f64 = 0.0; let t26: f64 = 1e-9; let t27: f64 = 0.0; let t28: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t29: f64 = (((if (self.g_pg_5844.get() == 6.0) { 1 } else { 0 }) as f64) + 1e-9); let t30: f64 = (8.0 + 1e-9); let t31: f64 = (60.0 + 1e-9); let t32: f64 = 3.3; let t33: f64 = 0.35; let t34: f64 = 1.5; let t35: f64 = (9.0 + 1e-9); let t36: f64 = 0.0; let t37: f64 = 1e-9; let t38: f64 = 0.0; let t39: Ta<f64> = Ta::<f64>::new(34.0); let t40: Ta<f64> = Ta::<f64>::new(34.0); let t41: Ta<f64> = Ta::<f64>::new(34.0); let t42: Ta<f64> = Ta::<f64>::new(34.0); let t43: Arr<Ta<f64>> = Arr::<Ta<f64>>::of(vec![]); let t44: Ta<i32> = Ta::<i32>::new(34.0); let t45: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t46: f64 = 2.5; let t47: f64 = 0.0; let t48: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t49: NMap<f64> = <NMap<f64>>::of(); let t50: f64 = 0.0; let t51: Sym = Sym(1); let t52: f64 = f64::NAN; R::new(S8 { d: [Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t46), Cell::new(t47), Cell::new(t50), Cell::new(t52)], x: Default::default(), v_: JC::new(t2), g_: JC::new(t3), r_: JC::new(t4), mv_: JC::new(t5), hv_: JC::new(t6), lf_: JC::new(t28), b_: JC::new(t39), bv_: JC::new(t40), ld_: JC::new(t41), rel_: JC::new(t42), pts_: JC::new(t43), pn_: JC::new(t44), fx_: JC::new(t45), DF_: JC::new(t48), LV_: JC::new(t49), pk_: Cell::new(t51), sfr_: JC::new(<R<S13>>::u()) }) }; t0.bgv_.set(t1.clone()); t1 });;
        self.g_s_5834.r().hv_.r().setif(self.g_T3_5843.get(), 1);;
        T0_6682 = self.g_dt_5837.get();;
        self.g_dt_5837.set(0.05);;
        i_6681 = 0;;
        'l1: while (i_6681 < 34) {
            self.g_s_5834.r().ld_.r().set(i_6681, self.g_s_5834.r().d[14].get());;
            i_6681 = i_6681 + 1;
        }
        i_2_9228 = 0;;
        'l2: while (i_2_9228 < 300) {
            self.g_t_5836.set((((i_2_9228 as f64) * self.g_dt_5837.get()) - (300.0 * self.g_dt_5837.get())));;
            self.f_sway_887();
            if (i_2_9228 > 60) {
                self.f_litter_889();
            }
            i_2_9228 = i_2_9228 + 1;
        }
        if (self.g_s_5834.r().d[17].get() > 60.0) {
            self.g_s_5834.r().d[17].set(-45.0);;
        }
        self.g_dt_5837.set(T0_6682);;
    }

    fn f_share_862(&self, v_6086: &Ta<f64>) -> Ta<f64> {
        let mut z_6087: f64 = f64::NAN;
        let mut w_6088: Ta<f64> = <Ta<f64>>::u();
        z_6087 = 0.0;
        w_6088 = v_6086.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6089: f64 = b0_;         let mut q_2_8960: f64 = f64::NAN;
        q_2_8960 = (if (q_6089 < 0.005) { 0.0 } else { ((q_6089 * q_6089) * (3.0 - (2.0 * q_6089))) });;
        z_6087 = (z_6087 + q_2_8960);;
        return q_2_8960;
 });
        return w_6088.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_6090: f64 = b0_;         return (q_6090 / z_6087);
 });
    }

    fn f_weathers_935(&self, o_6683: &R<S0>) {
        let mut i_6684: i64 = 0;
        let mut j_6685: i64 = 0;
        let mut u_6686: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut a_6687: f64 = f64::NAN;
        let mut z_6688: i64 = 0;
        let mut e_6689: [f64; 3] = <[f64; 3]>::u();
        let mut id_6690: Sym = Sym(0);
        let mut h_6691: Ta<f64> = <Ta<f64>>::u();
        let mut c0_6692: f64 = f64::NAN;
        let mut c1_6693: f64 = f64::NAN;
        let mut c2_6694: f64 = f64::NAN;
        let mut ua_6695: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9229: i64 = 0;
        let mut i_3_9230: i64 = 0;
        let mut i_4_9231: i64 = 0;
        let mut a_3_9233: f64 = f64::NAN;
        if !same(self.g_s_5834.r().d[0].get(), self.g_pg_5844.get()) {
            self.g_s_5834.r().d[5].set(((if ((self.g_pg_5844.get() < 2.0) && (((self.g_s_5834.r().d[0].get() >= 5.0) && (self.g_s_5834.r().d[0].get() <= 8.0)) || tr(self.g_s_5834.r().d[5].get()))) { 1 } else { 0 }) as f64));;
            self.g_s_5834.r().d[2].set(0.0);;
            if ((self.g_s_5834.r().d[0].get() > 1.0) || (self.g_pg_5844.get() > 1.0)) {
                self.g_s_5834.r().d[4].set(0.0);;
            }
        }
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[2].get(); let t2 = (t1 + self.g_dt_5837.get()); t0.d[2].set(t2);  };
        { let t3 = self.g_s_5834.get(); let t4 = t3.d[4].get(); let t5 = (t4 + self.g_dt_5837.get()); t3.d[4].set(t5);  };
        self.g_s_5834.r().d[0].set(self.g_pg_5844.get());;
        self.g_s_5834.r().d[1].set(self.g_T3_5843.get());;
        i_6684 = 0;;
        'l1: while (i_6684 < 12) {
            { let t6 = (self.g_s_5834.r().v_.get()); let t7 = i_6684; let t8 = t6.get(t7); let t9 = (t8 + ((((if ((i_6684 as f64) == self.g_pg_5844.get()) { 1 } else { 0 }) as f64) - self.g_s_5834.r().v_.r().get(i_6684)) * (1.0 - m::exp(((-self.g_dt_5837.get()) * 0.27))))); t6.set(t7, t9);  };
            { let t10 = (self.g_s_5834.r().g_.get()); let t11 = i_6684; let t12 = t10.get(t11); let t13 = (t12 + ((self.g_s_5834.r().v_.r().get(i_6684) - self.g_s_5834.r().g_.r().get(i_6684)) * (1.0 - m::exp(((-self.g_dt_5837.get()) * 0.4))))); t10.set(t11, t13);  };
            { let t14 = (self.g_s_5834.r().mv_.get()); let t15 = i_6684; let t16 = self.f_clamp_828_2((self.g_s_5834.r().mv_.r().get(i_6684) + ((if ((i_6684 as f64) == self.g_pg_5844.get()) { self.g_dt_5837.get() } else { (-self.g_dt_5837.get()) }) / 9.0)), 0, 1); t14.set(t15, t16); };
            { let t17 = (self.g_s_5834.r().r_.get()); let t18 = i_6684; let t19 = self.f_clamp_828_2((self.g_s_5834.r().r_.r().get(i_6684) + (if ((i_6684 as f64) == self.g_pg_5844.get()) { (if (self.g_s_5834.r().d[2].get() > 3.0) { (self.g_dt_5837.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_5837.get()) / 8.0) })), 0, 1); t17.set(t18, t19); };
            i_6684 = i_6684 + 1;
        }
        self.g_w_5838.set(self.f_share_862(&self.g_s_5834.r().v_.get()));;
        self.g_r_5839.set(self.g_s_5834.r().r_.get());;
        i_2_9229 = 0;;
        'l2: while (i_2_9229 < 3) {
            { let t20 = (self.g_s_5834.r().hv_.get()); let t21 = i_2_9229; let t22 = self.f_clamp_828_2((self.g_s_5834.r().hv_.r().get(i_2_9229) + ((if ((i_2_9229 as f64) == self.g_T3_5843.get()) { self.g_dt_5837.get() } else { (-self.g_dt_5837.get()) }) / 10.0)), 0, 1); t20.set(t21, t22); };
            i_2_9229 = i_2_9229 + 1;
        }
        h_6691 = self.f_share_862(&self.g_s_5834.r().hv_.get());;
        self.g_wd_5840.set(h_6691.get(0));;
        self.g_wu_5841.set(h_6691.get(1));;
        self.g_wn_5842.set(h_6691.get(2));;
        ua_6695 = Arr::<f64>::of(vec![]);
        u_6686 = Arr::<Arr<[f64; 3]>>::of(vec![]);;
        id_6690 = Sym(1);;
        z_6688 = 0;;
        'l3: while (z_6688 < 3) {
            if (h_6691.get(z_6688) > 0.0) {
                i_3_9230 = 0;;
                'l4: while (i_3_9230 < 12) {
                    if (self.g_w_5838.r().get(i_3_9230) > 0.0) {
                        a_6687 = (h_6691.get(z_6688) * self.g_w_5838.r().get(i_3_9230));;
                        let _ = u_6686.push(self.g_PAL_5799.at(z_6688).get(i_3_9230));
                        let _ = ua_6695.push(a_6687);
                    }
                    i_3_9230 = i_3_9230 + 1;
                }
            }
            z_6688 = z_6688 + 1;
        }
        self.g_P_5835.set(R::new(S18 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        j_6685 = 0;;
        'l5: while (j_6685 < self.g_PN_5798.len()) {
            c0_6692 = { let a_ = { let a_ = 1e-7; c2_6694 = a_; a_ }; c1_6693 = a_; a_ };;
            i_4_9231 = 0;;
            'l6: while (i_4_9231 < u_6686.len()) {
                a_3_9233 = ua_6695.get(i_4_9231);;
                e_6689 = u_6686.at(i_4_9231).get(j_6685);;
                c0_6692 = (c0_6692 + (e_6689[0] * a_3_9233));;
                c1_6693 = (c1_6693 + (e_6689[1] * a_3_9233));;
                c2_6694 = (c2_6694 + (e_6689[2] * a_3_9233));;
                i_4_9231 = i_4_9231 + 1;
            }
            self.g_P_5835.r().ds(self.g_PN_5798.get(j_6685), Arr::<f64>::of(vec![c0_6692, c1_6693, c2_6694]));;
            j_6685 = j_6685 + 1;
        }
    }

    fn f_by_860(&self, A_6080: &Arr<f64>) -> f64 {
        let mut z_6081: f64 = f64::NAN;
        let mut i_6082: i64 = 0;
        z_6081 = 0.0;
        i_6082 = 0;
        'l1: while (i_6082 < 12) {
            z_6081 = (z_6081 + (A_6080.get(i_6082) * self.g_w_5838.r().get(i_6082)));;
            i_6082 = i_6082 + 1;
        }
        return z_6081;
    }

    fn f_go_861_0(&self, key_6083: Sym, to_6084: f64, sp_6085: f64) -> f64 {
        { let t0 = self.g_s_5834.get(); let t1 = key_6083; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_0((to_6084 - self.g_s_5834.r().dg(key_6083)), ((-sp_6085) * self.g_dt_5837.get()), (sp_6085 * self.g_dt_5837.get()))); t0.ds(t1, t3);  };
        return self.g_s_5834.r().dg(key_6083);
    }

    fn f_go_861_1(&self, key_6083: Sym, to_6084: i64, sp_6085: f64) -> f64 {
        { let t0 = self.g_s_5834.get(); let t1 = key_6083; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_828_0(((to_6084 as f64) - self.g_s_5834.r().dg(key_6083)), ((-sp_6085) * self.g_dt_5837.get()), (sp_6085 * self.g_dt_5837.get()))); t0.ds(t1, t3);  };
        return self.g_s_5834.r().dg(key_6083);
    }

    fn f_idn_589(&self, s_3739: Sym) -> f64 {
        let mut i_3740: i64 = 0;
        let mut h_3741: f64 = f64::NAN;
        h_3741 = 7.0;
        i_3740 = 0;;
        'l1: while (i_3740 < self.st.len(s_3739)) {
            h_3741 = (((h_3741 * 31.0) + self.st.code_at(s_3739, (i_3740 as f64))) % 9973.0);;
            i_3740 = i_3740 + 1;
        }
        return h_3741;
    }

    fn f_make_595(&self, c_3783: &R<S20>) -> R<S13> {
        let mut f_3784: R<S13> = <R<S13>>::u();
        f_3784 = R::new(S13 { m_: JC::new(<R<S21>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3783.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3783.tint_.get().is_nan()) { 0.45 } else { c_3783.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3783.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3783.rain_.get().is_nan()) { 1.0 } else { c_3783.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3783.ground_.get(); if tr(t7) { t7 } else { c_3783.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3783.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3783.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3783.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3783.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3783.haze_.get().is_nan()) { 0.2 } else { c_3783.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3783.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3783.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3783.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3783.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3783.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3783.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3783.flash_.get().is_nan()) { 1.0 } else { c_3783.flash_.get() })), top_: Cell::new((if (c_3783.top_.get().is_nan()) { 1.0 } else { c_3783.top_.get() })), pt_: Cell::new(0.0) });
        f_3784.sy_.set(((f_3784.base_.get() - f_3784.top_.get()) / 29.0));;
        f_3784.sa_.set(m::min((f_3784.sy_.get() * 1.08), 1.0));;
        if !f_3784.free_.get().some() {
            f_3784.free_.set([f_3784.x0_.get(), f_3784.x1_.get()]);;
        }
        f_3784.sx_.set((if (c_3783.size_.get() == Sym(149)) { 1.0 } else { (if (c_3783.size_.get() == Sym(147)) { 0.66 } else { (if (c_3783.size_.get() == Sym(150)) { 0.42 } else { ((c_3783.size_.get().some() || tr(m::min(1.0, (f_3784.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3784.sx_.set(m::max(f_3784.sx_.get(), (((f_3784.x1_.get() - f_3784.x0_.get()) + 12.0) / 148.0)));;
        return f_3784.clone();
    }

    fn f_cl_590_0(&self, v_3742: f64, a_3743: f64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { a_3743 } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_hs_588_0(&self, a_3736: f64, b_3737: i64) -> f64 {
        let mut n_3738: f64 = f64::NAN;
        n_3738 = (m::sin((((a_3736 * 127.1) + ((b_3737 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3738 - (i64f(m::floor(n_3738)) as f64));
    }

    fn f_deal_597(&self, b_3797: i64, K_3789: i64, id_3785: f64) -> Arr<f64> {
        let mut i_3798: i64 = 0;
        let mut j_3799: i64 = 0;
        let mut v_3800: f64 = f64::NAN;
        let mut o_3801: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7916: i64 = 0;
        o_3801 = Arr::<f64>::of(vec![]);
        i_3798 = 0;;
        'l1: while (i_3798 < K_3789) {
            let _ = o_3801.push((i_3798 as f64));
            i_3798 = i_3798 + 1;
        }
        i_2_7916 = (K_3789 - 1);;
        'l2: while (i_2_7916 > 0) {
            j_3799 = i64f(m::floor((self.f_hs_588_0((id_3785 + ((b_3797 * 17) as f64)), i_2_7916) * ((i_2_7916 + 1) as f64))));;
            v_3800 = o_3801.get(i_2_7916);;
            o_3801.set(i_2_7916, o_3801.get(j_3799));;
            o_3801.set(j_3799, v_3800);;
            i_2_7916 = i_2_7916 - 1;
        }
        return o_3801.clone();
    }

    fn f_hs_588_1(&self, a_3736: f64, b_3737: f64) -> f64 {
        let mut n_3738: f64 = f64::NAN;
        n_3738 = (m::sin((((a_3736 * 127.1) + (b_3737 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3738 - (i64f(m::floor(n_3738)) as f64));
    }

    fn f_pick_596(&self, id_3785: f64, n_3786: f64, only_3787: Sym) -> f64 {
        let mut L_3788: Sym = Sym(0);
        let mut K_3789: i64 = 0;
        let mut b_3790: i64 = 0;
        let mut i_3791: i64 = 0;
        let mut o_3792: Arr<f64> = <Arr<f64>>::u();
        let mut p_3793: f64 = f64::NAN;
        let mut v_3794: Sym = Sym(0);
        let mut V_3795: Arr<f64> = <Arr<f64>>::u();
        L_3788 = { let t0 = only_3787; if t0.some() { t0 } else { Sym(151) } };
        K_3789 = self.st.len(L_3788);
        b_3790 = i64f(m::floor((n_3786 / (K_3789 as f64))));
        V_3795 = Arr::<f64>::of(vec![]);
        o_3792 = (if (K_3789 == 2) { Arr::<f64>::of(vec![(id_3785 % 2.0), (1.0 - (id_3785 % 2.0))]) } else { self.f_deal_597(b_3790, K_3789, id_3785) });;
        if ((K_3789 > 2) && (b_3790 > 0)) {
            p_3793 = (self.f_deal_597((b_3790 - 1), K_3789, id_3785)).get((K_3789 - 1));;
            if same(o_3792.get(0), p_3793) {
                o_3792.set(0, o_3792.get(1));;
                o_3792.set(1, p_3793);;
            }
        }
        v_3794 = self.st.char_at(L_3788, o_3792.getf((n_3786 - ((b_3790 * K_3789) as f64))));;
        i_3791 = 0;;
        'l1: while (i_3791 < 11) {
            if (self.st.char_at(self.g_DATA_3703.at(i_3791).n_.get(), 0.0) == v_3794) {
                let _ = V_3795.push((i_3791 as f64));
            }
            i_3791 = i_3791 + 1;
        }
        return V_3795.clone().getf((((b_3790 + i64f(m::floor((self.f_hs_588_1(id_3785, self.st.code_at(v_3794, 0.0)) * (V_3795.len() as f64))))) as f64) % (V_3795.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3742: f64, a_3743: i64, b_3744: i64) -> f64 {
        return (if (v_3742 < (a_3743 as f64)) { (a_3743 as f64) } else { (if (v_3742 > (b_3744 as f64)) { (b_3744 as f64) } else { v_3742 }) });
    }

    fn f_cl_590_2(&self, v_3742: f64, a_3743: f64, b_3744: i64) -> f64 {
        return (if (v_3742 < a_3743) { a_3743 } else { (if (v_3742 > (b_3744 as f64)) { (b_3744 as f64) } else { v_3742 }) });
    }

    fn f_nz_591(&self, x_3745: f64, y_3746: f64) -> f64 {
        let l_g_NZ_3709 = self.g_NZ_3709.sl();
        let mut i_3747: i64 = 0;
        let mut j_3748: i64 = 0;
        let mut f_3749: f64 = f64::NAN;
        let mut g_3750: f64 = f64::NAN;
        let mut a_3751: i64 = 0;
        let mut b_3752: i64 = 0;
        let mut j_2_7900: i64 = 0;
        let mut f_2_7901: f64 = f64::NAN;
        let mut g_2_7902: f64 = f64::NAN;
        i_3747 = i64f(m::floor(x_3745));
        j_3748 = i64f(m::floor(y_3746));
        f_3749 = (x_3745 - (i_3747 as f64));
        g_3750 = (y_3746 - (j_3748 as f64));
        f_2_7901 = ((f_3749 * f_3749) * (3.0 - (2.0 * f_3749)));;
        g_2_7902 = ((g_3750 * g_3750) * (3.0 - (2.0 * g_3750)));;
        a_3751 = i32i(i32i((i32i(j_3748) & i32i(63))) << (6 & 31));;
        b_3752 = i32i(i32i((i32i((j_3748 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7900 = (i32i((i_3747 + 1)) & i32i(63));;
        i_3747 = (i32i(i_3747) & i32i(63));;
        return ((((l_g_NZ_3709.get((a_3751 + i_3747)) * (1.0 - f_2_7901)) + (l_g_NZ_3709.get((a_3751 + j_2_7900)) * f_2_7901)) * (1.0 - g_2_7902)) + (((l_g_NZ_3709.get((b_3752 + i_3747)) * (1.0 - f_2_7901)) + (l_g_NZ_3709.get((b_3752 + j_2_7900)) * f_2_7901)) * g_2_7902));
    }

    fn f_cl_590_3(&self, v_3742: f64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < (a_3743 as f64)) { (a_3743 as f64) } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_fit_598(&self, f_3802: &R<S13>) {
        let mut k_3803: R<S4> = <R<S4>>::u();
        let mut M_3804: R<S3> = <R<S3>>::u();
        let mut v1_3805: f64 = f64::NAN;
        let mut v2_3806: f64 = f64::NAN;
        let mut v3_3807: f64 = f64::NAN;
        let mut u_3808: f64 = f64::NAN;
        let mut sx_3809: f64 = f64::NAN;
        let mut sy_3810: f64 = f64::NAN;
        let mut w_3811: i64 = 0;
        let mut h_3812: i64 = 0;
        let mut s_3813: i64 = 0;
        let mut fl_3814: bool = false;
        let mut x_3815: i64 = 0;
        let mut y_3816: i64 = 0;
        let mut i_3817: i64 = 0;
        let mut j_3818: i64 = 0;
        let mut a_3819: f64 = f64::NAN;
        let mut b_3820: f64 = f64::NAN;
        let mut c_3821: f64 = f64::NAN;
        let mut d_3822: f64 = f64::NAN;
        let mut e_3823: f64 = f64::NAN;
        let mut g_3824: i64 = 0;
        let mut p_3825: f64 = f64::NAN;
        let mut q_3826: f64 = f64::NAN;
        let mut A_3827: Ta<f32> = <Ta<f32>>::u();
        let mut H_3828: Ta<f32> = <Ta<f32>>::u();
        let mut U_3829: Ta<f32> = <Ta<f32>>::u();
        let mut m_3830: R<S21> = <R<S21>>::u();
        let mut cw_3831: f64 = f64::NAN;
        let mut lo_3832: f64 = f64::NAN;
        let mut hi_3833: f64 = f64::NAN;
        let mut ma_3834: f64 = f64::NAN;
        let mut mb_3835: f64 = f64::NAN;
        let mut y_2_7919: i64 = 0;
        let mut y_3_7920: i64 = 0;
        let mut y_4_7921: i64 = 0;
        let mut y_5_7922: i64 = 0;
        let mut y_6_7923: i64 = 0;
        let mut x_3_7925: i64 = 0;
        let mut x_4_7926: i64 = 0;
        let mut x_5_7927: i64 = 0;
        let mut d_3_7929: f64 = f64::NAN;
        let mut c_3_7931: i64 = 0;
        let mut c_4_7932: i64 = 0;
        let mut c_5_7933: i64 = 0;
        let mut b_3_7935: f64 = f64::NAN;
        let mut a_3_7937: f64 = f64::NAN;
        let mut a_4_7938: f64 = f64::NAN;
        let mut i_3_7940: i64 = 0;
        let mut i_4_7941: i64 = 0;
        let mut i_5_7942: i64 = 0;
        let mut p_3_7944: i64 = 0;
        let mut p_4_7945: f64 = f64::NAN;
        let mut j_3_7947: i64 = 0;
        let mut j_4_7948: i64 = 0;
        let mut q_3_7950: i64 = 0;
        let mut q_4_7951: f64 = f64::NAN;
        let mut g_3_7953: i64 = 0;
        let mut g_4_7954: f64 = f64::NAN;
        let mut g_5_7955: f64 = f64::NAN;
        let mut g_6_7956: f64 = f64::NAN;
        let mut g_7_7957: f64 = f64::NAN;
        let mut g_8_7958: f64 = f64::NAN;
        let mut e_3_7960: f64 = f64::NAN;
        let mut e_4_7961: R<S22> = <R<S22>>::u();
        let mut hi_3_7964: f64 = f64::NAN;
        let mut lo_3_7966: f64 = f64::NAN;
        k_3803 = self.g_DATA_3703.getf(f_3802.kind_.get());
        M_3804 = self.f_open_592(f_3802.kind_.get());
        v1_3805 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 1);
        v2_3806 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 2);
        v3_3807 = self.f_hs_588_0((f_3802.id_.get() + (f_3802.storm_.get() * 3.0)), 4);
        sx_3809 = ((if tr(k_3803.c_.get()) { f_3802.sx_.get() } else { f_3802.sa_.get() }) * (1.0 + (0.07 * v1_3805)));
        sy_3810 = (f_3802.sy_.get() * (0.95 + (0.07 * v2_3806)));
        w_3811 = i64f(m::ceil((148.0 * sx_3809)));
        h_3812 = i64f(m::ceil((40.0 * sy_3810)));
        s_3813 = (w_3811 + 2);
        fl_3814 = (f_3802.light_.get() > 0.0);
        A_3827 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        H_3828 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        U_3829 = Ta::<f32>::new(((s_3813 * (h_3812 + 2)) as f64));
        cw_3831 = (f_3802.x1_.get() - f_3802.x0_.get());
        y_3816 = 0;;
        'l1: while (y_3816 < h_3812) {
            x_3815 = 0;;
            'l2: while (x_3815 < w_3811) {
                a_3819 = { let a_ = { let a_ = { let a_ = 0.0; d_3822 = a_; a_ }; c_3821 = a_; a_ }; b_3820 = a_; a_ };;
                i_3817 = i64f(m::floor(((y_3816 as f64) / sy_3810)));;
                'l3: loop {
                    p_3825 = (m::min(((i_3817 + 1) as f64), (((y_3816 + 1) as f64) / sy_3810)) - m::max((i_3817 as f64), ((y_3816 as f64) / sy_3810)));;
                    if ((i_3817 < 40) && (p_3825 > 0.0)) {
                        j_3818 = i64f(m::floor(((x_3815 as f64) / sx_3809)));;
                        'l4: loop {
                            q_3826 = (m::min(((j_3818 + 1) as f64), (((x_3815 + 1) as f64) / sx_3809)) - m::max((j_3818 as f64), ((x_3815 as f64) / sx_3809)));;
                            if ((j_3818 < 148) && (q_3826 > 0.0)) {
                                g_3824 = ((i_3817 * 148) + (if fl_3814 { ((148 - 1) - j_3818) } else { j_3818 }));;
                                e_3823 = (((p_3825 * q_3826) * (M_3804.A_.r().geti(g_3824) as f64)) / 3.0);;
                                a_3819 = (a_3819 + e_3823);;
                                b_3820 = (b_3820 + (e_3823 * (M_3804.H_.r().geti(g_3824) as f64)));;
                                c_3821 = (c_3821 + (e_3823 * (M_3804.U_.r().geti(g_3824) as f64)));;
                                d_3822 = (d_3822 + (p_3825 * q_3826));;
                            }
                            j_3818 = j_3818 + 1;
                            if !(((j_3818 as f64) < (((x_3815 + 1) as f64) / sx_3809))) { break; }
                        }
                    }
                    i_3817 = i_3817 + 1;
                    if !(((i_3817 as f64) < (((y_3816 + 1) as f64) / sy_3810))) { break; }
                }
                g_3_7953 = ((((y_3816 + 1) * s_3813) + x_3815) + 1);;
                if (a_3819 > 0.0) {
                    A_3827.set(g_3_7953, (a_3819 / d_3822));;
                    H_3828.set(g_3_7953, ((b_3820 / a_3819) / 15.0));;
                    U_3829.set(g_3_7953, ((c_3821 / a_3819) / 15.0));;
                }
                x_3815 = x_3815 + 1;
            }
            y_3816 = y_3816 + 1;
        }
        e_3_7960 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3809))));;
        if (e_3_7960 > 1.01) {
            i_3_7940 = 0;;
            'l5: while (i_3_7940 < A_3827.len()) {
                { let t0 = i_3_7940; let t1 = self.f_cl_590_1((0.45 + ((H_3828.get(i_3_7940) - 0.45) * e_3_7960)), 0, 1); H_3828.set(t0, t1); };
                { let t2 = i_3_7940; let t3 = self.f_cl_590_1((0.4 + ((U_3829.get(i_3_7940) - 0.4) * e_3_7960)), 0, 1); U_3829.set(t2, t3); };
                i_3_7940 = i_3_7940 + 1;
            }
        }
        m_3830 = {  let t4 = R::new(S21 { w_: Cell::new((w_3811 as f64)), h_: Cell::new((h_3812 as f64)), sx_: Cell::new(sx_3809), sy_: Cell::new(sy_3810), A_: JC::new(A_3827.clone()), H_: JC::new(H_3828.clone()), U_: JC::new(U_3829.clone()), a_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), t_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), by_: JC::new(Ta::<i16>::new((w_3811 as f64))), ty_: JC::new(Ta::<i16>::new((w_3811 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3811 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3812 as f64))), rn_: JC::new(k_3803.r_.get()), fl_: Cell::new(fl_3814), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S22>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3802.m_.set(t4.clone()); t4 };;
        x_3_7925 = 0;;
        'l6: while (x_3_7925 < w_3811) {
            { let t8 = m_3830.by_.get(); let t9 = x_3_7925; let t10 = { let t5 = m_3830.ty_.get(); let t6 = x_3_7925; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7919 = 0;;
            'l7: while (y_2_7919 < h_3812) {
                if (A_3827.get(((((y_2_7919 + 1) * s_3813) + x_3_7925) + 1)) > 0.6) {
                    if (m_3830.ty_.r().geti(x_3_7925) < 0) {
                        m_3830.ty_.r().seti(x_3_7925, y_2_7919);;
                    }
                    m_3830.by_.r().seti(x_3_7925, y_2_7919);;
                }
                y_2_7919 = y_2_7919 + 1;
            }
            x_3_7925 = x_3_7925 + 1;
        }
        ma_3834 = 0.0;
        mb_3835 = 0.0;
        m_3830.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3830.en_.set(Arr::<R<S22>>::of(vec![]));;
        i_4_7941 = 0;;
        'l8: while (i_4_7941 < 2) {
            c_3_7931 = 0;; y_3_7920 = 1;;
            'l9: while (y_3_7920 <= h_3812) {
                if (A_3827.get(((y_3_7920 * s_3813) + (if (i_4_7941 != 0) { (w_3811 - 1) } else { 2 }))) > 0.5) {
                    c_3_7931 = c_3_7931 + 1;
                }
                y_3_7920 = y_3_7920 + 1;
            }
            q_3_7950 = i64f({ let t11 = m_3830.L_.get(); let t12 = i_4_7941; let t13 = ((if (tr(k_3803.c_.get()) && ((c_3_7931 as f64) > (3.0 * sy_3810))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3809 * 1.1))) * self.f_cl_590_2((((c_3_7931 as f64) / 17.0) / sy_3810), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7961 = R::new(S22 { p_: JC::new(Ta::<i32>::new(((q_3_7950 * h_3812) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7950 * h_3812) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7950 * h_3812) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7950 as f64))) });;
            let _ = m_3830.en_.r().push(e_4_7961.clone());
            d_3_7929 = (((f_3802.storm_.get() * 5.0) + (f_3802.id_.get() % 97.0)) + ((i_4_7941 * 40) as f64));;
            x_4_7926 = 0;;
            'l10: while (x_4_7926 < q_3_7950) {
                u_3808 = (((x_4_7926 as f64) + 0.5) / (q_3_7950 as f64));;
                j_3_7947 = (w_3811 - 1).min((3 + i64f(m::round(((x_4_7926 as f64) * 1.35)))));;
                if (i_4_7941 != 0) {
                    j_3_7947 = ((w_3811 - 1) - j_3_7947);;
                }
                g_4_7954 = m::max(0.0, (1.0 - (1.12 * u_3808)));;
                a_3_7937 = self.f_cl_590_2((m::pow(g_4_7954, 0.95) * (1.0 + ((0.55 * u_3808) * ((self.f_nz_591(((((x_4_7926 as f64) * 0.17) / sx_3809) + d_3_7929), 3.0) * 2.0) + self.f_nz_591(((((x_4_7926 as f64) * 0.45) / sx_3809) + d_3_7929), 9.0))))), 0.05, 1);;
                a_4_7938 = (1.0 - ((1.0 - a_3_7937) * m::min(1.0, ((x_4_7926 as f64) / 3.0))));;
                b_3_7935 = (((25.5 - (4.0 * u_3808)) + (3.0 * self.f_nz_591(((((x_4_7926 as f64) * 0.09) / sx_3809) + d_3_7929), 20.0))) * sy_3810);;
                lo_3832 = { let a_ = -1.0; hi_3833 = a_; a_ };;
                y_4_7921 = (h_3812 - 1);;
                'l11: while (y_4_7921 >= 0) {
                    if (A_3827.get(((((y_4_7921 + 1) * s_3813) + j_3_7947) + 1)) > 0.5) {
                        if (hi_3833 < 0.0) {
                            hi_3833 = (y_4_7921 as f64);;
                        }
                        lo_3832 = (y_4_7921 as f64);;
                    } else {
                        if ((hi_3833 >= 0.0) && ((lo_3832 - (y_4_7921 as f64)) > (1.5 * sy_3810))) {
                            break 'l11;
                        }
                    }
                    y_4_7921 = y_4_7921 - 1;
                }
                if ((x_4_7926 != 0) && (hi_3833 >= 0.0)) {
                    lo_3832 = (ma_3834 + ((lo_3832 - ma_3834) * 0.25));;
                    hi_3833 = (mb_3835 + ((hi_3833 - mb_3835) * 0.25));;
                } else {
                    if (x_4_7926 != 0) {
                        lo_3832 = ma_3834;;
                        hi_3833 = mb_3835;;
                    }
                }
                ma_3834 = lo_3832;;
                mb_3835 = hi_3833;;
                e_4_7961.m_.r().set(x_4_7926, (0.85 * m::min(1.0, (((x_4_7926 + 1) as f64) / 4.0))));;
                y_5_7922 = 0;;
                'l12: while (y_5_7922 < h_3812) {
                    'c12: {
                        g_5_7955 = (b_3_7935 + ((((y_5_7922 as f64) + 0.5) - b_3_7935) / (if ((y_5_7922 as f64) < b_3_7935) { a_4_7938 } else { (0.2 + (0.8 * a_4_7938)) })));;
                        p_3_7944 = i64f(m::floor(g_5_7955));;
                        if (((p_3_7944 < 0) && (k_3803.c_.get() == 2.0)) && (p_3_7944 > (-5))) {
                            p_3_7944 = 0;;
                        }
                        c_4_7932 = ((y_5_7922 * q_3_7950) + x_4_7926);;
                        if ((p_3_7944 < 0) || (p_3_7944 >= h_3812)) {
                            e_4_7961.k_.r().seti(c_4_7932, 0);;
                            break 'c12;
                        }
                        e_4_7961.p_.r().seti(c_4_7932, ((p_3_7944 * w_3811) + j_3_7947));;
                        g_6_7956 = ((0.5 + (self.f_nz_591((((((x_4_7926 as f64) * 0.1) / sx_3809) + ((y_5_7922 as f64) * 0.05)) + d_3_7929), ((((y_5_7922 as f64) * 0.62) / sy_3810) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7926 as f64) * 0.31) / sx_3809) + d_3_7929), ((((y_5_7922 as f64) * 0.9) / sy_3810) + 31.0)) * 0.45));;
                        { let t14 = e_4_7961.k_.get(); let t15 = c_4_7932; let t16 = self.f_cl_590_1((((g_6_7956 + 0.62) - ((1.25 * u_3808) * m::sqrt(u_3808))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7944 as f64) < (lo_3832 - 1.0)) {
                            { let t17 = e_4_7961.k_.get(); let t18 = c_4_7932; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7926 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7957 = self.f_cl_590_1((((p_3_7944 as f64) - lo_3832) / m::max(1.0, (hi_3833 - lo_3832))), 0, 1);;
                        { let t21 = e_4_7961.v_.get(); let t22 = c_4_7932; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7957)) + (0.4 * self.f_nz_591(((((x_4_7926 as f64) * 0.13) / sx_3809) + d_3_7929), ((((y_5_7922 as f64) * 0.3) / sy_3810) + 50.0)))) + ((if ((((if (i_4_7941 != 0) { 1 } else { (-1) }) as f64) * f_3802.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3808 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7922 = y_5_7922 + 1;
                }
                x_4_7926 = x_4_7926 + 1;
            }
            i_4_7941 = i_4_7941 + 1;
        }
        m_3830.F_.set(Ta::<f32>::new(((w_3811 * h_3812) as f64)));;
        i_5_7942 = 0;;
        'l13: while (i_5_7942 < 2) {
            if !tr(m_3830.L_.r().get(i_5_7942)) {
                y_6_7923 = 0;;
                'l14: while (y_6_7923 < h_3812) {
                    'c14: {
                        x_5_7927 = 0;;
                        'l15: while ((x_5_7927 < w_3811) && (A_3827.get((((y_6_7923 + 1) * s_3813) + (if (i_5_7942 != 0) { (w_3811 - x_5_7927) } else { (x_5_7927 + 1) }))) < 0.3)) {
                            m_3830.F_.r().seti(((y_6_7923 * w_3811) + (if (i_5_7942 != 0) { ((w_3811 - 1) - x_5_7927) } else { x_5_7927 })), 1);;
                            x_5_7927 = x_5_7927 + 1;
                        }
                        if (x_5_7927 >= w_3811) {
                            break 'c14;
                        }
                        j_4_7948 = 0;;
                        'l16: while ((j_4_7948 < 26) && ((x_5_7927 + j_4_7948) < w_3811)) {
                            c_5_7933 = (if (i_5_7942 != 0) { (((w_3811 - 1) - x_5_7927) - j_4_7948) } else { (x_5_7927 + j_4_7948) });;
                            g_8_7958 = ((0.45 + (self.f_nz_591(((((c_5_7933 as f64) * 0.09) / sx_3809) + ((i_5_7942 * 40) as f64)), ((((y_6_7923 as f64) * 0.34) / sy_3810) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7933 as f64) * 0.3) / sx_3809), ((((y_6_7923 as f64) * 0.8) / sy_3810) + 90.0)) * 0.35));;
                            { let t24 = m_3830.F_.get(); let t25 = ((y_6_7923 * w_3811) + c_5_7933); let t26 = m::max(m_3830.F_.r().get(((y_6_7923 * w_3811) + c_5_7933)), (1.0 - self.f_cl_590_1((((j_4_7948 as f64) - (sx_3809 * ((6.5 * self.f_cl_590_3(g_8_7958, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7923 as f64) / sy_3810) - 25.5) - (2.0 * self.f_nz_591((((c_5_7933 as f64) * 0.1) / sx_3809), 7.0)))))) * self.f_cl_590_1(((((y_6_7923 as f64) / sy_3810) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7948 = j_4_7948 + 1;
                        }
                    }
                    y_6_7923 = y_6_7923 + 1;
                }
            }
            i_5_7942 = i_5_7942 + 1;
        }
        m_3830.c_.set(k_3803.c_.get());;
        p_4_7945 = ((if fl_3814 { (148.0 - (k_3803.f_.get() + 10.0)) } else { (k_3803.f_.get() + 10.0) }) * sx_3809);;
        q_4_7951 = (f_3802.free_.get()[1] - f_3802.free_.get()[0]);;
        f_3802.rest_.set(((((f_3802.free_.get()[0] + f_3802.free_.get()[1]) / 2.0) - p_4_7945) + (((v3_3807 - 0.5) * q_4_7951) * 0.4)));;
        lo_3_7966 = ((f_3802.x1_.get() - (w_3811 as f64)) + 4.0);;
        hi_3_7964 = (f_3802.x0_.get() - 4.0);;
        if !tr(k_3803.c_.get()) {
            lo_3_7966 = { let a_ = f_3802.rest_.get(); hi_3_7964 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3802.rest_.get(), lo_3_7966, hi_3_7964))) as f64); f_3802.rest_.set(t27); };
        m_3830.Y_.set((i64f(m::round(((f_3802.base_.get() - (30.0 * sy_3810)) + ((v2_3806 - 0.5) * 1.6)))) as f64));;
        f_3802.row_.set(0.0);;
        f_3802.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3742: i64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { (a_3743 as f64) } else { (if ((v_3742 as f64) > b_3744) { b_3744 } else { (v_3742 as f64) }) });
    }

    fn f_step_599(&self, f_3836: &R<S13>, w_3837: f64, t_3838: f64) -> R<S13> {
        let mut dt_3839: f64 = f64::NAN;
        let mut u_3840: f64 = f64::NAN;
        let mut i_3841: f64 = f64::NAN;
        let mut p_3842: f64 = f64::NAN;
        let mut a_3843: f64 = f64::NAN;
        let mut m_3844: R<S21> = <R<S21>>::u();
        let mut k_3845: f64 = f64::NAN;
        let mut x_3846: f64 = f64::NAN;
        let mut n_3847: f64 = f64::NAN;
        let mut w_2_7967: f64 = f64::NAN;
        let mut p_2_7968: i64 = 0;
        let mut p_3_7969: f64 = f64::NAN;
        let mut p_4_7970: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7971: i64 = 0;
        let mut a_3_7972: f64 = f64::NAN;
        let mut u_2_7973: f64 = f64::NAN;
        let mut u_3_7974: f64 = f64::NAN;
        let mut u_4_7975: f64 = f64::NAN;
        let mut i_3_7977: i64 = 0;
        let mut k_3_7979: f64 = f64::NAN;
        let mut k_4_7980: f64 = f64::NAN;
        dt_3839 = (t_3838 - f_3836.t_.get());
        f_3836.t_.set(t_3838);;
        if !((dt_3839 > 0.0) && (dt_3839 < 0.3)) {
            dt_3839 = (if (dt_3839 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7967 = self.f_cl_590_0(w_3837, 0.0, 1.0);;
        if !tr(f_3836.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3836.w_.set(t2); t2 }; f_3836.bolt_.set(t1); t1 }; f_3836.flash_.set(t0); };
            if (w_2_7967 < 0.004) {
                f_3836.born_.set(1.0);;
                return f_3836.clone();
            }
            f_3836.on_.set(1.0);;
            {  let t3 = f_3836.storm_.get(); let n_ = t3 + 1.0; f_3836.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3836.id_.get(), f_3836.storm_.get(), f_3836.only_.get()); f_3836.kind_.set(t4); };
            f_3836.side_.set(1.0);;
            f_3836.clk_.set(1e-9);;
            f_3836.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3836.id_.get(), f_3836.storm_.get()) * 1.6)); f_3836.tb_.set(t5); };
            f_3836.ub_.set(9.01);;
            f_3836.bid_.set(-1.0);;
            f_3836.u_.set((if tr(f_3836.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7967) + 1e-9) }));;
            self.f_fit_598(&f_3836);
        }
        m_3844 = f_3836.m_.get();;
        f_3836.born_.set(1.0);;
        p_3842 = (1.0 - w_2_7967);;
        a_3843 = (dt_3839 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3842 - f_3836.u_.get()))))), ((0.03 + (0.7 * (if (f_3836.side_.get() > 0.0) { (1.03 - f_3836.u_.get()) } else { (f_3836.u_.get() + 0.02) }))) + (if (f_3836.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3836.u_.set((if (p_3842 > f_3836.u_.get()) { m::min(p_3842, (f_3836.u_.get() + a_3843)) } else { m::max(p_3842, (f_3836.u_.get() - a_3843)) }));;
        f_3836.w_.set(w_2_7967);;
        u_3840 = self.f_cl_590_1(((f_3836.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3840 >= 0.999) && (w_2_7967 < 0.004)) {
            f_3836.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3836.bolt_.set(t7); t7 }; f_3836.flash_.set(t6); };
            return f_3836.clone();
        }
        f_3836.sl_.set(u_3840);;
        if (u_3840 == 0.0) {
            f_3836.side_.set(-1.0);;
        }
        n_3847 = (f_3836.from_.get() * f_3836.side_.get());;
        f_3836.X_.set(((f_3836.rest_.get() + (if (n_3847 < 0.0) { ((-u_3840) * ((((f_3836.rest_.get() + m_3844.w_.get()) + m_3844.L_.r().get(1)) - f_3836.x0_.get()) + 1.0)) } else { (u_3840 * (((f_3836.x1_.get() - f_3836.rest_.get()) + m_3844.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3840) * 1.8) * m::sin(((t_3838 * 0.045) + f_3836.id_.get())))));;
        if ((w_2_7967 > 0.8) && (u_3840 < 0.2)) {
            {  let t8 = f_3836.clk_.get(); let t9 = (t8 + dt_3839); f_3836.clk_.set(t9);  };
        }
        {  let t10 = f_3836.ub_.get(); let t11 = (t10 + dt_3839); f_3836.ub_.set(t11);  };
        if (((f_3836.clk_.get() >= f_3836.tb_.get()) && (w_2_7967 > 0.8)) && (u_3840 < 0.2)) {
            i_3841 = ((f_3836.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3836.id_.get() + 5.0), f_3836.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3836.tb_.get(); let t13 = (t12 + self.g_GAP_3713.getf(i_3841)); f_3836.tb_.set(t13);  };
            f_3836.bs_.set(i_3841);;
            f_3836.ub_.set(0.0);;
            k_3845 = f_3836.last_.get();;
            a_2_7971 = 0;;
            'l1: while (a_2_7971 < 6) {
                x_3846 = (0.08 + (0.84 * self.f_hs_588_1(((f_3836.id_.get() + (f_3836.storm_.get() * 7.0)) + ((a_2_7971 * 3) as f64)), f_3836.nb_.get())));;
                if (m::abs((x_3846 - k_3845)) > 0.2) {
                    p_2_7968 = i64f(m::round(((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))) - f_3836.X_.get())));;
                    if (((p_2_7968 > 0) && ((p_2_7968 as f64) < m_3844.w_.get())) && (((m_3844.by_.r().geti(p_2_7968) - m_3844.ty_.r().geti(p_2_7968)) as f64) > (5.0 * m_3844.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7971 = a_2_7971 + 1;
            }
            f_3836.last_.set(x_3846);;
            f_3836.px_.set((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))));;
            p_3_7969 = self.f_cl_590_4(i64f(m::round((f_3836.px_.get() - f_3836.X_.get()))), 0, (m_3844.w_.get() - 1.0));;
            {  let t14 = (if (m_3844.by_.r().getif(p_3_7969) < 0) { (f_3836.base_.get() - (8.0 * m_3844.sy_.get())) } else { ((m_3844.Y_.get() + (m_3844.ty_.r().getif(p_3_7969) as f64)) + (((m_3844.by_.r().getif(p_3_7969) - m_3844.ty_.r().getif(p_3_7969)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3836.nb_.get(), f_3836.id_.get()))))) }); f_3836.py_.set(t14); };
            {  let t15 = f_3836.nb_.get(); let n_ = t15 + 1.0; f_3836.nb_.set(n_);  };
        }
        a_3_7972 = 0.0;;
        f_3836.bolt_.set(1e-9);;
        if (f_3836.ub_.get() < 2.4) {
            p_4_7970 = self.g_PUL_3715.getf(((((f_3836.nb_.get() * 2.0) + f_3836.id_.get()) + f_3836.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                p_4_7970 = self.g_PUL_3715.get(((i32f(f_3836.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7977 = 0;;
            'l2: while (i_3_7977 < p_4_7970.len()) {
                'c2: {
                    u_2_7973 = (f_3836.ub_.get() - p_4_7970.at(i_3_7977)[0]);;
                    if (u_2_7973 < 0.0) {
                        break 'c2;
                    }
                    u_3_7974 = ((if (u_2_7973 < 0.07) { (u_2_7973 / 0.07) } else { m::exp(((-(u_2_7973 - 0.07)) * 4.2)) }) * p_4_7970.at(i_3_7977)[1]);;
                    if (u_3_7974 >= a_3_7972) {
                        a_3_7972 = u_3_7974;;
                        {  let t16 = ((if (((i_3_7977 != 0) && same(f_3836.bid_.get(), f_3836.nb_.get())) && tr(f_3836.pn_.get())) { f_3836.bx_.get() } else { f_3836.px_.get() }) + (((self.f_hs_588_0(f_3836.nb_.get(), i_3_7977) - 0.5) * 17.0) * m_3844.sx_.get())); f_3836.fx_.set(t16); };
                        {  let t17 = (f_3836.py_.get() + (((self.f_hs_588_0(f_3836.nb_.get(), (i_3_7977 + 5)) - 0.5) * 6.0) * m_3844.sy_.get())); f_3836.fy_.set(t17); };
                    }
                }
                i_3_7977 = i_3_7977 + 1;
            }
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                u_4_7975 = ((f_3836.ub_.get() - p_4_7970.at(1)[0]) - 0.03);;
                k_3_7979 = (0.11 + (0.09 * self.f_hs_588_0(f_3836.nb_.get(), 9)));;
                if (u_4_7975 >= 0.0) {
                    f_3836.bolt_.set((if (u_4_7975 < k_3_7979) { 1.0 } else { m::exp(((-(u_4_7975 - k_3_7979)) * 6.0)) }));;
                }
                if (f_3836.bolt_.get() < 0.03) {
                    f_3836.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7980 = (self.f_cl_590_1(((w_2_7967 - 0.7) * 5.0), 0, 1) * f_3836.gain_.get());;
        f_3836.flash_.set((if (a_3_7972 < 0.02) { 1e-9 } else { (a_3_7972 * k_4_7980) }));;
        {  let t18 = f_3836.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7980)); f_3836.bolt_.set(t19);  };
        return f_3836.clone();
    }

    fn f_mx_832(&self, a_5963: &Arr<f64>, b_5964: &Arr<f64>, t_5965: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5963.get(0) + ((b_5964.get(0) - a_5963.get(0)) * t_5965)), (a_5963.get(1) + ((b_5964.get(1) - a_5963.get(1)) * t_5965)), (a_5963.get(2) + ((b_5964.get(2) - a_5963.get(2)) * t_5965))]);
    }

    fn f_rows_843(&self, st_6031: &Arr<R<S23>>) -> Arr<Arr<f64>> {
        let mut o_6032: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6033: i64 = 0;
        let mut y_6034: i64 = 0;
        o_6032 = Arr::<Arr<f64>>::of(vec![]);
        i_6033 = 0;
        y_6034 = 0;;
        'l1: while (y_6034 < 64) {
            'l2: while ((i_6033 < (st_6031.len() - 2)) && ((y_6034 as f64) >= st_6031.at((i_6033 + 1))._0_.get())) {
                i_6033 = i_6033 + 1;
            }
            let _ = o_6032.clone().push(self.f_mx_832(&st_6031.at(i_6033)._1_.get(), &st_6031.at((i_6033 + 1))._1_.get(), self.f_clamp_828_0((((y_6034 as f64) - st_6031.at(i_6033)._0_.get()) / (st_6031.at((i_6033 + 1))._0_.get() - st_6031.at(i_6033)._0_.get())), 0.0, 1.0)));
            y_6034 = y_6034 + 1;
        }
        return o_6032.clone();
    }

    fn f_hs_831_1(&self, n_5962: i64) -> f64 {
        let mut n_2_8927: f64 = f64::NAN;
        n_2_8927 = (m::sin((((n_5962 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8927 - (i64f(m::floor(n_2_8927)) as f64));
    }

    fn f_fling_888(&self) {
        let mut i_6279: f64 = f64::NAN;
        let mut k_6280: i64 = 0;
        let mut p_6281: Ta<f64> = <Ta<f64>>::u();
        let mut z_6282: i64 = 0;
        let mut i_3_9044: i64 = 0;
        let mut p_3_9046: Arr<f64> = <Arr<f64>>::u();
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[31].get(); let t2 = (t1 - self.g_dt_5837.get()); t0.d[31].set(t2);  };
        if ((self.g_s_5834.r().d[14].get() > 0.85) && (self.g_s_5834.r().d[31].get() <= 0.0)) {
            i_6279 = vgf(&self.g_ARC_5831, (self.g_s_5834.r().d[32].get() % 5.0));;
            { let t3 = self.g_s_5834.get(); let t4 = t3.d[32].get(); let n_ = t4 + 1.0; t3.d[32].set(n_);  };
            if (self.g_s_5834.r().ld_.r().getf(i_6279) > 0.7) {
                self.g_s_5834.r().rel_.r().setf(i_6279, 3.4);;
                self.g_s_5834.r().d[31].set(6.5);;
                p_6281 = self.g_s_5834.r().pts_.r().getf(i_6279);;
                if p_6281.clone().some() {
                    k_6280 = 3;;
                    'l1: while (k_6280 < self.g_s_5834.r().pn_.r().getif(i_6279)) {
                        z_6282 = 0;;
                        'l2: while (z_6282 < 5) {
                            let _ = (self.g_s_5834.r().fx_.get()).push(Arr::<f64>::of(vec![(p_6281.get(k_6280) + (self.f_hs_831_0(((k_6280 as f64) + self.g_s_5834.r().d[32].get())) * 3.0)), p_6281.get((k_6280 + 1)), (((self.f_hs_831_1(((k_6280 * 3) + z_6282)) - 0.5) * 16.0) + (self.g_CU_5827.atf(i_6279).get(5) * -5.0)), (-10.0 - (22.0 * self.f_hs_831_0(((((k_6280 * 7) + z_6282) as f64) + self.g_s_5834.r().d[32].get())))), ((1 + ((k_6280 + z_6282) % 2)) as f64)]));
                            z_6282 = z_6282 + 1;
                        }
                        k_6280 = (k_6280 + 3);;
                    }
                }
            } else {
                self.g_s_5834.r().d[31].set(1.0);;
            }
        }
        i_3_9044 = (self.g_s_5834.r().fx_.r().len() - 1);;
        'l3: while (i_3_9044 >= 0) {
            p_3_9046 = self.g_s_5834.r().fx_.r().get(i_3_9044);;
            {  let t5 = p_3_9046.get(3); let t6 = (t5 + (60.0 * self.g_dt_5837.get())); p_3_9046.set(3, t6);  };
            {  let t7 = p_3_9046.get(0); let t8 = (t7 + (p_3_9046.get(2) * self.g_dt_5837.get())); p_3_9046.set(0, t8);  };
            {  let t9 = p_3_9046.get(1); let t10 = (t9 + (p_3_9046.get(3) * self.g_dt_5837.get())); p_3_9046.set(1, t10);  };
            if (p_3_9046.get(1) > (48.0 + (((i_3_9044 % 6) as f64) * 2.4))) {
                let _ = self.g_s_5834.r().fx_.r().splice((i_3_9044 as f64), 1.0, vec![]);
            }
            i_3_9044 = i_3_9044 - 1;
        }
    }

    fn f_skyFill_869(&self) {
        let l_g_GR_5811 = self.g_GR_5811.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6102: i64 = 0;
        let mut x_6103: i64 = 0;
        let mut u_6104: Arr<f64> = <Arr<f64>>::u();
        let mut i_6105: i64 = 0;
        let mut e_6106: i64 = 0;
        let mut g_6107: f64 = f64::NAN;
        y_6102 = 0;;
        'l1: while (y_6102 < 46) {
            u_6104 = self.g_bg_5849.r().get(y_6102);; i_6105 = ((y_6102 * 128) * 3);; e_6106 = (i_6105 + (128 * 3));; x_6103 = (y_6102 * 128);;
            'l2: while (i_6105 < e_6106) {
                g_6107 = (1.0 + l_g_GR_5811.get(x_6103));;
                l_g_fb_5.set(i_6105, m::min(255.0, (u_6104.get(0) * g_6107)));;
                l_g_fb_5.set((i_6105 + 1), m::min(255.0, (u_6104.get(1) * g_6107)));;
                l_g_fb_5.set((i_6105 + 2), m::min(255.0, (u_6104.get(2) * g_6107)));;
                i_6105 = (i_6105 + 3);; x_6103 = x_6103 + 1;
            }
            y_6102 = y_6102 + 1;
        }
    }

    fn f_q_836(&self, x_5976: f64, y_5977: f64, c_5978: &Arr<f64>, a_5979: f64) {
        let l_g_TM_5780 = self.g_TM_5780.sl();
        let l_g_TB_5779 = self.g_TB_5779.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_5980: i64 = 0;
        let mut i_5981: i64 = 0;
        let mut x_2_8930: i64 = 0;
        let mut y_2_8931: i64 = 0;
        x_2_8930 = i64f(m::floor(x_5976));;
        y_2_8931 = i64f(m::floor(y_5977));;
        if ((((x_2_8930 < 0) || (y_2_8931 < 0)) || (x_2_8930 >= 128)) || (y_2_8931 >= 64)) {
            return;
        }
        n_5980 = ((y_2_8931 * 128) + x_2_8930);
        i_5981 = (n_5980 * 3);
        if (self.g_ton_5781.get() != 0) {
            if !(l_g_TM_5780.geti(n_5980) != 0) {
                if (a_5979 < 1.0) {
                    return;
                }
                l_g_TM_5780.seti(n_5980, 1);;
                if ((x_2_8930 as f64) < self.g_bx0_5782.get()) {
                    self.g_bx0_5782.set((x_2_8930 as f64));;
                }
                if ((x_2_8930 as f64) > self.g_bx1_5783.get()) {
                    self.g_bx1_5783.set((x_2_8930 as f64));;
                }
                if ((y_2_8931 as f64) < self.g_by0_5784.get()) {
                    self.g_by0_5784.set((y_2_8931 as f64));;
                }
                if ((y_2_8931 as f64) > self.g_by1_5785.get()) {
                    self.g_by1_5785.set((y_2_8931 as f64));;
                }
            }
            if (a_5979.is_nan() || (a_5979 >= 1.0)) {
                l_g_TB_5779.set(i_5981, c_5978.get(0));;
                l_g_TB_5779.set((i_5981 + 1), c_5978.get(1));;
                l_g_TB_5779.set((i_5981 + 2), c_5978.get(2));;
            } else {
                if (a_5979 > 0.0) {
                    { let t0 = i_5981; let t1 = l_g_TB_5779.get(t0); let t2 = (t1 + ((c_5978.get(0) - l_g_TB_5779.get(i_5981)) * a_5979)); l_g_TB_5779.set(t0, t2);  };
                    { let t3 = (i_5981 + 1); let t4 = l_g_TB_5779.get(t3); let t5 = (t4 + ((c_5978.get(1) - l_g_TB_5779.get((i_5981 + 1))) * a_5979)); l_g_TB_5779.set(t3, t5);  };
                    { let t6 = (i_5981 + 2); let t7 = l_g_TB_5779.get(t6); let t8 = (t7 + ((c_5978.get(2) - l_g_TB_5779.get((i_5981 + 2))) * a_5979)); l_g_TB_5779.set(t6, t8);  };
                }
            }
        } else {
            if (a_5979.is_nan() || (a_5979 >= 1.0)) {
                l_g_fb_5.set(i_5981, c_5978.get(0));;
                l_g_fb_5.set((i_5981 + 1), c_5978.get(1));;
                l_g_fb_5.set((i_5981 + 2), c_5978.get(2));;
            } else {
                if (a_5979 > 0.0) {
                    { let t9 = i_5981; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_5978.get(0) - (l_g_fb_5.geti(i_5981) as f64)) * a_5979)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (i_5981 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_5978.get(1) - (l_g_fb_5.geti((i_5981 + 1)) as f64)) * a_5979)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (i_5981 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_5978.get(2) - (l_g_fb_5.geti((i_5981 + 2)) as f64)) * a_5979)); l_g_fb_5.set(t15, t17);  };
                }
            }
        }
    }

    fn f_skStars_873(&self, a_6145: f64) {
        let mut i_6146: i64 = 0;
        let mut x_6148: i64 = 0;
        let mut y_6149: i64 = 0;
        i_6146 = 0;;
        'l1: while (i_6146 < 26) {
            x_6148 = (38 + i64f(m::floor((self.f_hs_831_0(((i_6146 as f64) * 3.1)) * 52.0))));;
            y_6149 = i64f(m::floor((self.f_hs_831_0(((i_6146 as f64) * 7.7)) * 34.0)));;
            if ((((x_6148 - 66) * (x_6148 - 66)) + ((y_6149 - 14) * (y_6149 - 14))) > 90) {
                self.f_q_836((x_6148 as f64), (y_6149 as f64), &self.g_snow_5847.get(), ((a_6145 * (0.35 + (0.4 * self.f_hs_831_1(i_6146)))) * (0.85 + (0.15 * m::sin(((self.g_t_5836.get() * 0.7) + ((i_6146 * 2) as f64)))))));
            }
            i_6146 = i_6146 + 1;
        }
    }

    fn f_sm_830_0(&self, p_5958: f64, a_5959: i64, b_5960: f64) -> f64 {
        let mut t_5961: f64 = f64::NAN;
        t_5961 = self.f_clamp_828_2(((p_5958 - (a_5959 as f64)) / (b_5960 - (a_5959 as f64))), 0, 1);
        return ((t_5961 * t_5961) * (3.0 - (2.0 * t_5961)));
    }

    fn f_glo_842_0(&self, cx_6020: i64, cy_6021: f64, r_6022: i64, c_6023: &Arr<f64>, a_6024: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6025: Ta<f32> = <Ta<f32>>::u();
        let mut n_6026: i64 = 0;
        let mut x_6027: i64 = 0;
        let mut y_6028: i64 = 0;
        let mut d_6029: f64 = f64::NAN;
        let mut i_6030: i64 = 0;
        let mut cx_2_8947: i64 = 0;
        let mut cy_2_8948: i64 = 0;
        let mut y_3_8950: i64 = 0;
        let mut x_3_8952: i64 = 0;
        let mut d_3_8954: f64 = f64::NAN;
        cx_2_8947 = cx_6020;;
        cy_2_8948 = i64f(m::round(cy_6021));;
        g_6025 = self.g_GM_5792.get((r_6022 as f64));
        n_6026 = ((2 * r_6022) + 1);
        if (a_6024 <= 0.01) {
            return;
        }
        if !g_6025.clone().some() {
            g_6025 = { let t0 = r_6022; let t1 = Ta::<f32>::new(((n_6026 * n_6026) as f64)); self.g_GM_5792.set((t0 as f64), t1.clone()); t1 };;
            y_6028 = (-r_6022);;
            'l1: while (y_6028 <= r_6022) {
                x_6027 = (-r_6022);;
                'l2: while (x_6027 <= r_6022) {
                    d_6029 = m::max(0.0, (1.0 - (m::sqrt((((x_6027 * x_6027) + (y_6028 * y_6028)) as f64)) / (r_6022 as f64))));;
                    g_6025.set(((((y_6028 + r_6022) * n_6026) + x_6027) + r_6022), ((d_6029 * d_6029) * (1.6 - (0.6 * d_6029))));;
                    x_6027 = x_6027 + 1;
                }
                y_6028 = y_6028 + 1;
            }
        }
        y_3_8950 = 0.max((cy_2_8948 - r_6022));;
        'l3: while (y_3_8950 <= (64 - 1).min((cy_2_8948 + r_6022))) {
            x_3_8952 = 0.max((cx_2_8947 - r_6022));;
            'l4: while (x_3_8952 <= (128 - 1).min((cx_2_8947 + r_6022))) {
                'c4: {
                    d_3_8954 = (g_6025.get(((((((y_3_8950 - cy_2_8948) + r_6022) * n_6026) + x_3_8952) - cx_2_8947) + r_6022)) * a_6024);;
                    if !tr(d_3_8954) {
                        break 'c4;
                    }
                    i_6030 = (((y_3_8950 * 128) + x_3_8952) * 3);;
                    { let t2 = i_6030; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6023.get(0) * d_3_8954) * (1.0 - ((l_g_fb_5.geti(i_6030) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6030 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6023.get(1) * d_3_8954) * (1.0 - ((l_g_fb_5.geti((i_6030 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6030 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6023.get(2) * d_3_8954) * (1.0 - ((l_g_fb_5.geti((i_6030 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8952 = x_3_8952 + 1;
            }
            y_3_8950 = y_3_8950 + 1;
        }
    }

    fn f_dsc_839_0(&self, cx_5998: i64, cy_5999: i64, r_6000: f64, c_6001: &Arr<f64>, a_6002: f64, ymax_6003: i64) {
        let mut y_6004: i64 = 0;
        let mut h_6005: f64 = f64::NAN;
        let mut x_6006: i64 = 0;
        y_6004 = i64f(m::ceil(((cy_5999 as f64) - r_6000)));
        'l1: while ((y_6004 as f64) <= ((cy_5999 as f64) + r_6000)) {
            if (y_6004 > ymax_6003) {
                return;
            }
            h_6005 = m::sqrt(m::max(0.0, ((r_6000 * r_6000) - (((y_6004 - cy_5999) * (y_6004 - cy_5999)) as f64))));
            x_6006 = i64f(m::ceil(((cx_5998 as f64) - h_6005)));
            'l2: while ((x_6006 as f64) <= ((cx_5998 as f64) + h_6005)) {
                self.f_q_836((x_6006 as f64), (y_6004 as f64), &c_6001, a_6002);
                x_6006 = x_6006 + 1;
            }
            y_6004 = y_6004 + 1;
        }
    }

    fn f_dsc_839_1(&self, cx_5998: i64, cy_5999: i64, r_6000: i64, c_6001: &Arr<f64>, a_6002: f64, ymax_6003: i64) {
        let mut y_6004: i64 = 0;
        let mut h_6005: f64 = f64::NAN;
        let mut x_6006: i64 = 0;
        y_6004 = (cy_5999 - r_6000);
        'l1: while (y_6004 <= (cy_5999 + r_6000)) {
            if (y_6004 > ymax_6003) {
                return;
            }
            h_6005 = m::sqrt((0.max(((r_6000 * r_6000) - ((y_6004 - cy_5999) * (y_6004 - cy_5999)))) as f64));
            x_6006 = i64f(m::ceil(((cx_5998 as f64) - h_6005)));
            'l2: while ((x_6006 as f64) <= ((cx_5998 as f64) + h_6005)) {
                self.f_q_836((x_6006 as f64), (y_6004 as f64), &c_6001, a_6002);
                x_6006 = x_6006 + 1;
            }
            y_6004 = y_6004 + 1;
        }
    }

    fn f_glo_842_1(&self, cx_6020: i64, cy_6021: i64, r_6022: i64, c_6023: &Arr<f64>, a_6024: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6025: Ta<f32> = <Ta<f32>>::u();
        let mut n_6026: i64 = 0;
        let mut x_6027: i64 = 0;
        let mut y_6028: i64 = 0;
        let mut d_6029: f64 = f64::NAN;
        let mut i_6030: i64 = 0;
        let mut cx_2_8947: i64 = 0;
        let mut cy_2_8948: i64 = 0;
        let mut y_3_8950: i64 = 0;
        let mut x_3_8952: i64 = 0;
        let mut d_3_8954: f64 = f64::NAN;
        cx_2_8947 = cx_6020;;
        cy_2_8948 = cy_6021;;
        g_6025 = self.g_GM_5792.get((r_6022 as f64));
        n_6026 = ((2 * r_6022) + 1);
        if (a_6024 <= 0.01) {
            return;
        }
        if !g_6025.clone().some() {
            g_6025 = { let t0 = r_6022; let t1 = Ta::<f32>::new(((n_6026 * n_6026) as f64)); self.g_GM_5792.set((t0 as f64), t1.clone()); t1 };;
            y_6028 = (-r_6022);;
            'l1: while (y_6028 <= r_6022) {
                x_6027 = (-r_6022);;
                'l2: while (x_6027 <= r_6022) {
                    d_6029 = m::max(0.0, (1.0 - (m::sqrt((((x_6027 * x_6027) + (y_6028 * y_6028)) as f64)) / (r_6022 as f64))));;
                    g_6025.set(((((y_6028 + r_6022) * n_6026) + x_6027) + r_6022), ((d_6029 * d_6029) * (1.6 - (0.6 * d_6029))));;
                    x_6027 = x_6027 + 1;
                }
                y_6028 = y_6028 + 1;
            }
        }
        y_3_8950 = 0.max((cy_2_8948 - r_6022));;
        'l3: while (y_3_8950 <= (64 - 1).min((cy_2_8948 + r_6022))) {
            x_3_8952 = 0.max((cx_2_8947 - r_6022));;
            'l4: while (x_3_8952 <= (128 - 1).min((cx_2_8947 + r_6022))) {
                'c4: {
                    d_3_8954 = (g_6025.get(((((((y_3_8950 - cy_2_8948) + r_6022) * n_6026) + x_3_8952) - cx_2_8947) + r_6022)) * a_6024);;
                    if !tr(d_3_8954) {
                        break 'c4;
                    }
                    i_6030 = (((y_3_8950 * 128) + x_3_8952) * 3);;
                    { let t2 = i_6030; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6023.get(0) * d_3_8954) * (1.0 - ((l_g_fb_5.geti(i_6030) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_6030 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6023.get(1) * d_3_8954) * (1.0 - ((l_g_fb_5.geti((i_6030 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_6030 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6023.get(2) * d_3_8954) * (1.0 - ((l_g_fb_5.geti((i_6030 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8952 = x_3_8952 + 1;
            }
            y_3_8950 = y_3_8950 + 1;
        }
    }

    fn f_sm_830_1(&self, p_5958: f64, a_5959: i64, b_5960: i64) -> f64 {
        let mut t_5961: f64 = f64::NAN;
        t_5961 = self.f_clamp_828_2(((p_5958 - (a_5959 as f64)) / ((b_5960 - a_5959) as f64)), 0, 1);
        return ((t_5961 * t_5961) * (3.0 - (2.0 * t_5961)));
    }

    fn f_mod_833_0(&self, a_5966: f64, b_5967: i64) -> f64 {
        return (((a_5966 % (b_5967 as f64)) + (b_5967 as f64)) % (b_5967 as f64));
    }

    fn f_streak_870(&self, X_6108: f64, y_6109: i64, L_6110: i64, c_6111: &Arr<f64>, a_6112: f64, h_6113: i64) {
        let mut x_6114: i64 = 0;
        let mut u_6115: f64 = f64::NAN;
        let mut th_6116: f64 = f64::NAN;
        let mut j_6117: i64 = 0;
        x_6114 = 0.max(i64f(m::floor(X_6108)));;
        'l1: while ((x_6114 as f64) < m::min(128.0, (X_6108 + (L_6110 as f64)))) {
            u_6115 = (((x_6114 as f64) - X_6108) / (L_6110 as f64));;
            th_6116 = ((({ let t0 = h_6113; if (t0 != 0) { t0 } else { 2 } } as f64) * m::pow(m::sin((u_6115 * 3.141592653589793)), 0.5)) + (0.5 * m::sin(((u_6115 * 9.0) + (y_6109 as f64)))));;
            j_6117 = 0;;
            'l2: while ((j_6117 as f64) < th_6116) {
                self.f_q_836((x_6114 as f64), ((y_6109 + j_6117) as f64), &c_6111, a_6112);
                j_6117 = j_6117 + 1;
            }
            x_6114 = x_6114 + 1;
        }
    }

    fn f_skClear_878(&self, a_6186: f64) {
        let mut u_6191: Arr<f64> = <Arr<f64>>::u();
        u_6191 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_snow_5847.get(), 0.5);;
        self.f_streak_870((self.f_mod_833_0((70.0 + (self.g_s_5834.r().d[22].get() * 0.5)), 170) - 50.0), 22, 38, &u_6191, (0.55 * a_6186), 2);
        self.f_streak_870((self.f_mod_833_0((20.0 + (self.g_s_5834.r().d[22].get() * 0.6)), 170) - 50.0), 28, 46, &u_6191, (0.5 * a_6186), 1);
    }

    fn f_sl_865(&self, i_6091: i64) -> f64 {
        return (1.0 - self.f_sm_830_1(self.g_s_5834.r().mv_.r().get(i_6091), 0, 1));
    }

    fn f_mod_833_1(&self, a_5966: i64, b_5967: i64) -> f64 {
        return ((((a_5966 as f64) % (b_5967 as f64)) + (b_5967 as f64)) % (b_5967 as f64));
    }

    fn f_mass_871(&self, M_6118: &Arr<[f64; 3]>, X_6119: i64, Y_6120: i64, K_6121: &Arr<Arr<f64>>, a_6122: f64) {
        let l_g_NZ_5810 = self.g_NZ_5810.sl();
        let mut i_6123: i64 = 0;
        let mut x_6124: f64 = f64::NAN;
        let mut p_6125: [f64; 3] = <[f64; 3]>::u();
        let mut z_6126: [f64; 3] = <[f64; 3]>::u();
        let mut u_6127: f64 = f64::NAN;
        let mut tp_6128: i64 = 0;
        let mut bt_6129: i64 = 0;
        let mut y_6130: i64 = 0;
        let mut v_6131: f64 = f64::NAN;
        let mut u_2_8974: f64 = f64::NAN;
        i_6123 = 0;;
        'l1: while (i_6123 < (M_6118.len() - 1)) {
            p_6125 = M_6118.get(i_6123);;
            z_6126 = M_6118.get((i_6123 + 1));;
            x_6124 = p_6125[0];;
            'l2: while (x_6124 < z_6126[0]) {
                'c2: {
                    if ((((X_6119 as f64) + x_6124) < 0.0) || (((X_6119 as f64) + x_6124) >= 128.0)) {
                        break 'c2;
                    }
                    u_6127 = ((x_6124 - p_6125[0]) / (z_6126[0] - p_6125[0]));;
                    u_2_8974 = (if (u_6127 < 0.34) { 0.0 } else { (if (u_6127 < 0.67) { 0.5 } else { 1.0 }) });;
                    tp_6128 = i64f(m::round(self.f_lerp_829(p_6125[1], z_6126[1], u_2_8974)));;
                    bt_6129 = i64f(m::round(self.f_lerp_829(p_6125[2], z_6126[2], u_2_8974)));;
                    y_6130 = tp_6128;;
                    'l3: while (y_6130 < bt_6129) {
                        if ((Y_6120 + y_6130) >= 46) {
                            break 'l3;
                        }
                        v_6131 = (((((y_6130 - tp_6128) as f64) / (((bt_6129 - tp_6128) + 2) as f64)) + (0.75 * (l_g_NZ_5810.getf(((self.f_mod_833_1((y_6130 + 20), 44) * 128.0) + self.f_mod_833_0((x_6124 + 9.0), 128))) - 0.5))) + (x_6124 * 0.002));;
                        self.f_q_836(((X_6119 as f64) + x_6124), ((Y_6120 + y_6130) as f64), &(if (y_6130 >= (bt_6129 - 1)) { K_6121.get(3) } else { (if (v_6131 < 0.3) { K_6121.get(0) } else { (if (v_6131 < 0.52) { K_6121.get(1) } else { (if (v_6131 < 0.78) { K_6121.get(2) } else { K_6121.get(3) }) }) }) }), a_6122);
                        y_6130 = y_6130 + 1;
                    }
                }
                x_6124 = x_6124 + 1.0;
            }
            i_6123 = i_6123 + 1;
        }
    }

    fn f_skPartly_879(&self, a_6194: f64, c1_6195: &Arr<f64>, c2_6196: &Arr<f64>, c3_6197: &Arr<f64>) {
        let mut u_6202: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_6203: f64 = f64::NAN;
        X_6203 = (self.g_s_5834.r().d[22].get() * 0.35);;
        u_6202 = Arr::<Arr<f64>>::of(vec![c1_6195.clone(), c1_6195.clone(), c2_6196.clone(), c3_6197.clone()]);;
        self.f_mass_871(&self.g_CP1_5874, i64f(m::round(((self.f_mod_833_0((X_6203 + 84.0), 200) - 68.0) - (a_6194 * 100.0)))), 17, &u_6202, 1.0);
        self.f_mass_871(&self.g_CP2_5875, i64f(m::round(((self.f_mod_833_0(((X_6203 * 0.7) + 110.0), 170) - 40.0) + (a_6194 * 120.0)))), 12, &Arr::<Arr<f64>>::of(vec![c1_6195.clone(), c2_6196.clone(), c2_6196.clone(), c3_6197.clone()]), 1.0);
    }

    fn f_hl_834_0(&self, n_5968: i64) -> f64 {
        let mut v_5969: f64 = f64::NAN;
        v_5969 = self.g_HL_5776.get((n_5968 as f64));
        return (if v_5969.is_nan() { { let t0 = n_5968; let t1 = self.f_hs_831_1(n_5968); self.g_HL_5776.set((t0 as f64), t1); t1 } } else { v_5969 });
    }

    fn f_noise_835(&self, x_5970: f64, y_5971: f64) -> f64 {
        let mut i_5972: i64 = 0;
        let mut j_5973: i64 = 0;
        let mut u_5974: f64 = f64::NAN;
        let mut v_5975: f64 = f64::NAN;
        let mut u_2_8928: f64 = f64::NAN;
        let mut v_2_8929: f64 = f64::NAN;
        i_5972 = i64f(m::floor(x_5970));
        j_5973 = i64f(m::floor(y_5971));
        u_5974 = (x_5970 - (i_5972 as f64));
        v_5975 = (y_5971 - (j_5973 as f64));
        u_2_8928 = ((u_5974 * u_5974) * (3.0 - (2.0 * u_5974)));;
        v_2_8929 = ((v_5975 * v_5975) * (3.0 - (2.0 * v_5975)));;
        return self.f_lerp_829(self.f_lerp_829(self.f_hl_834_0((i_5972 + (j_5973 * 57))), self.f_hl_834_0(((i_5972 + 1) + (j_5973 * 57))), u_2_8928), self.f_lerp_829(self.f_hl_834_0(((i_5972 + (j_5973 * 57)) + 57)), self.f_hl_834_0(((i_5972 + 58) + (j_5973 * 57))), u_2_8928), v_2_8929);
    }

    fn f_skGale_872(&self, a_6133: f64, c1_6134: &Arr<f64>, c2_6135: &Arr<f64>, c3_6136: &Arr<f64>) {
        let mut i_6137: i64 = 0;
        let mut x_6138: i64 = 0;
        let mut u_6139: f64 = f64::NAN;
        let mut h_6140: f64 = f64::NAN;
        let mut X_6141: f64 = f64::NAN;
        let mut j_6142: i64 = 0;
        let mut n_6143: f64 = f64::NAN;
        let mut y_6144: f64 = f64::NAN;
        i_6137 = 0;;
        'l1: while (i_6137 < 3) {
            n_6143 = vg(&([74.0, 58.0, 90.0]), i_6137);;
            X_6141 = (self.f_mod_833_0((((i_6137 * 71) as f64) + (self.g_s_5834.r().d[22].get() * (1.6 + ((i_6137 as f64) * 0.2)))), 230) - 92.0);;
            x_6138 = 0.max(i64f(m::floor(X_6141)));;
            'l2: while ((x_6138 as f64) < m::min(128.0, (X_6141 + n_6143))) {
                u_6139 = (((x_6138 as f64) - X_6141) / n_6143);;
                h_6140 = ((vg(&([5.0, 4.0, 4.0]), i_6137) * m::pow(m::sin((3.141592653589793 * m::pow(u_6139, 1.6))), 0.8)) + (0.8 * self.f_noise_835(((((x_6138 as f64) / 6.0) - (X_6141 / 6.0)) + ((i_6137 * 9) as f64)), 2.5)));;
                y_6144 = (vg(&([20.0, 29.0, 9.0]), i_6137) - (i64f(m::floor((3.0 * u_6139))) as f64));;
                j_6142 = 0;;
                'l3: while ((j_6142 as f64) < h_6140) {
                    self.f_q_836((x_6138 as f64), (y_6144 - (j_6142 as f64)), &(if ((j_6142 as f64) > (h_6140 * 0.6)) { c1_6134.clone() } else { (if ((j_6142 as f64) > (h_6140 * 0.25)) { c2_6135.clone() } else { c3_6136.clone() }) }), (0.85 * a_6133));
                    j_6142 = j_6142 + 1;
                }
                x_6138 = x_6138 + 1;
            }
            i_6137 = i_6137 + 1;
        }
    }

    fn f_bar_837_0(&self, x_5982: i64, y_5983: i64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = x_5982;;
        y_2_8933 = y_5983;;
        w_2_8934 = w_5984;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_skDull_874(&self, a_6153: f64) {
        let mut x_6156: i64 = 0;
        let mut y_6157: i64 = 0;
        let mut u_6158: Arr<f64> = <Arr<f64>>::u();
        let mut h_6160: f64 = f64::NAN;
        let mut y_3_8991: i64 = 0;
        u_6158 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_P_5835.r().d[4].get(), 0.4);;
        x_6156 = 0;;
        'l1: while (x_6156 < 128) {
            h_6160 = ((9.0 + (2.6 * m::sin((((x_6156 as f64) * 0.035) + (self.g_s_5834.r().d[22].get() * 0.06))))) + (1.2 * m::sin((((x_6156 as f64) * 0.09) + 2.0))));;
            y_6157 = 0;;
            'l2: while ((y_6157 as f64) < h_6160) {
                self.f_q_836((x_6156 as f64), (y_6157 as f64), &self.g_P_5835.r().d[3].get(), (0.6 * a_6153));
                y_6157 = y_6157 + 1;
            }
            x_6156 = x_6156 + 1;
        }
        self.f_streak_870((self.f_mod_833_0((120.0 + (self.g_s_5834.r().d[22].get() * 0.5)), 210) - 90.0), 17, 72, &u_6158, (0.6 * a_6153), 4);
        self.f_streak_870((self.f_mod_833_0((20.0 + (self.g_s_5834.r().d[22].get() * 0.4)), 210) - 90.0), 26, 86, &u_6158, (0.45 * a_6153), 3);
        if (self.g_wu_5841.get() > 0.02) {
            y_3_8991 = 0;;
            'l3: while (y_3_8991 < 3) {
                self.f_bar_837_0((28 + (y_3_8991 * 3)), (33 + y_3_8991), (40 - (y_3_8991 * 7)), 1, &self.f_mx_832(&self.g_low_5846.get(), &Arr::<f64>::of(vec![255.0, 120.0, 60.0]), 0.25), ((0.8 * a_6153) * self.g_wu_5841.get()));
                y_3_8991 = y_3_8991 + 1;
            }
        }
    }

    fn f_hem_881(&self, a_6219: f64, k_6220: i64, d_6221: i64, am_6222: f64, sl0_6223: f64, n_6224: i64) {
        let mut x_6225: i64 = 0;
        let mut y_6226: i64 = 0;
        let mut h_6227: f64 = f64::NAN;
        let mut u_6228: Arr<f64> = <Arr<f64>>::u();
        let mut u2_6229: Arr<f64> = <Arr<f64>>::u();
        let mut X_6230: f64 = f64::NAN;
        let mut v_6231: f64 = f64::NAN;
        u_6228 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_ik_5845.get(), 0.12);
        u2_6229 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_P_5835.r().d[4].get(), 0.6);
        X_6230 = (self.g_s_5834.r().d[22].get() * 0.5);
        x_6225 = 0;;
        'l1: while (x_6225 < 128) {
            v_6231 = (((x_6225 as f64) + X_6230) / 4.3);;
            h_6227 = (((((d_6221 as f64) + ((sl0_6223 * ((if (k_6220 != 0) { (60 - x_6225) } else { (x_6225 - 50) }) as f64)) * 0.6)) + ((am_6222 * (self.f_hs_831_0((((i64f(m::floor(v_6231)) as f64) * 2.3) + (k_6220 as f64))) - 0.5)) * 2.0)) + (2.5 * m::sin((((x_6225 as f64) + X_6230) * 0.05)))) - (a_6219 * ((d_6221 + 20) as f64)));;
            y_6226 = 0;;
            'l2: while ((y_6226 as f64) < h_6227) {
                self.f_q_836((x_6225 as f64), (y_6226 as f64), &(if ((y_6226 as f64) > ((h_6227 - 2.0) - ((n_6224 as f64) * self.f_hs_831_1((i64f(m::floor((v_6231 / 2.0))) * 5))))) { u2_6229.clone() } else { u_6228.clone() }), 0.9);
                y_6226 = y_6226 + 1;
            }
            x_6225 = x_6225 + 1;
        }
    }

    fn f_skPour_875(&self, a_6161: f64) {
        let mut x_6164: i64 = 0;
        let mut y_6165: i64 = 0;
        let mut u_6166: f64 = f64::NAN;
        let mut X_6167: Arr<f64> = <Arr<f64>>::u();
        let mut h_6168: f64 = f64::NAN;
        let mut c5_6169: Arr<f64> = <Arr<f64>>::u();
        c5_6169 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[4].get(), 0.5);;
        x_6164 = 0;;
        'l1: while (x_6164 < 128) {
            u_6166 = self.f_hs_831_0(((i64f(m::floor((((x_6164 + i64f(m::floor((self.g_s_5834.r().d[22].get() * 0.7)))) as f64) / 5.0))) as f64) * 1.7));;
            h_6168 = (24.0 + (16.0 * u_6166));;
            X_6167 = (if (u_6166 > 0.5) { self.g_P_5835.r().d[3].get() } else { c5_6169.clone() });;
            y_6165 = 0;;
            'l2: while ((y_6165 as f64) < h_6168) {
                self.f_q_836((x_6164 as f64), (y_6165 as f64), &X_6167, ((0.34 * a_6161) * (1.0 - (((y_6165 as f64) / h_6168) * 0.6))));
                y_6165 = y_6165 + 1;
            }
            x_6164 = x_6164 + 1;
        }
    }

    fn f_skHail_876(&self, a_6170: f64) {
        let mut u_6175: Arr<f64> = <Arr<f64>>::u();
        u_6175 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_P_5835.r().d[4].get(), 0.55);;
        self.f_mass_871(&self.g_CH1_5876, i64f(m::round((-6.0 - (a_6170 * 90.0)))), 0, &Arr::<Arr<f64>>::of(vec![self.f_mx_832(&u_6175, &self.g_P_5835.r().d[5].get(), 0.42), self.f_mx_832(&u_6175, &self.g_P_5835.r().d[5].get(), 0.3), self.f_mx_832(&u_6175, &self.g_P_5835.r().d[5].get(), 0.16), self.f_mx_832(&u_6175, &self.g_ik_5845.get(), 0.12)]), 1.0);
    }

    fn f_skSnow_877(&self, a_6178: f64) {
        let mut u_6183: Arr<f64> = <Arr<f64>>::u();
        u_6183 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_WHITE_5856, (0.35 * self.g_wd_5840.get()));;
        self.f_streak_870((self.f_mod_833_0((90.0 + (self.g_s_5834.r().d[22].get() * 0.3)), 220) - 90.0), 12, 78, &u_6183, (0.5 * a_6178), 5);
        self.f_streak_870((self.f_mod_833_0((10.0 + (self.g_s_5834.r().d[22].get() * 0.3)), 220) - 90.0), 25, 90, &u_6183, (0.45 * a_6178), 4);
    }

    fn f_lum_601(&self, c_3881: &Arr<f64>) -> f64 {
        return ((((c_3881.get(0) * 0.3) + (c_3881.get(1) * 0.59)) + (c_3881.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3882: &R<S13>, hw_3883: [f64; 3], sky_3884: &Arr<Arr<f64>>, tones_3885: &Arr<Arr<f64>>) {
        let mut c_3886: Ta<f64> = <Ta<f64>>::u();
        let mut i_3887: i64 = 0;
        let mut n_3888: i64 = 0;
        let mut u_3889: f64 = f64::NAN;
        let mut k_3890: i64 = 0;
        let mut a_3891: Arr<f64> = <Arr<f64>>::u();
        let mut b_3892: Arr<f64> = <Arr<f64>>::u();
        let mut s_3893: f64 = f64::NAN;
        let mut g_3894: f64 = f64::NAN;
        let mut u_2_7997: f64 = f64::NAN;
        let mut u_4_7999: f64 = f64::NAN;
        let mut n_2_8001: i64 = 0;
        let mut n_3_8002: i64 = 0;
        c_3886 = f_3882.c_.get();
        i_3887 = 0;;
        'l1: while (i_3887 < 8) {
            if tones_3885.clone().some() {
                u_3889 = (((i_3887 as f64) / 7.0) * ((tones_3885.len() - 1) as f64));;
                k_3890 = (tones_3885.len() - 2).min(i64f(m::floor(u_3889)));;
                u_3889 = (u_3889 - (k_3890 as f64));;
                n_3888 = 0;;
                'l2: while (n_3888 < 3) {
                    c_3886.set(((i_3887 * 3) + n_3888), (tones_3885.at(k_3890).get(n_3888) + ((tones_3885.at((k_3890 + 1)).get(n_3888) - tones_3885.at(k_3890).get(n_3888)) * u_3889)));;
                    n_3888 = n_3888 + 1;
                }
            } else {
                n_2_8001 = 0;;
                'l3: while (n_2_8001 < 3) {
                    c_3886.set(((i_3887 * 3) + n_2_8001), (((vg(&self.g_RAMP_3712.at(0).at(i_3887), n_2_8001) * hw_3883[0]) + (vg(&self.g_RAMP_3712.at(1).at(i_3887), n_2_8001) * hw_3883[1])) + (vg(&self.g_RAMP_3712.at(2).at(i_3887), n_2_8001) * hw_3883[2])));;
                    n_2_8001 = n_2_8001 + 1;
                }
                if sky_3884.clone().some() {
                    a_3891 = sky_3884.get(0);;
                    b_3892 = sky_3884.get((sky_3884.len() - 1));;
                    f_3882.q_.r().set(0, c_3886.get((i_3887 * 3)));;
                    f_3882.q_.r().set(1, c_3886.get(((i_3887 * 3) + 1)));;
                    f_3882.q_.r().set(2, c_3886.get(((i_3887 * 3) + 2)));;
                    u_2_7997 = ((i_3887 as f64) / 7.0);;
                    g_3894 = (self.f_lum_601(&f_3882.q_.get()) / ((self.f_lum_601(&a_3891) * (1.0 - u_2_7997)) + (self.f_lum_601(&b_3892) * u_2_7997)));;
                    n_3_8002 = 0;;
                    'l4: while (n_3_8002 < 3) {
                        s_3893 = m::min(255.0, (((a_3891.get(n_3_8002) * (1.0 - u_2_7997)) + (b_3892.get(n_3_8002) * u_2_7997)) * g_3894));;
                        { let t0 = ((i_3887 * 3) + n_3_8002); let t1 = c_3886.get(t0); let t2 = (t1 + ((s_3893 - c_3886.get(((i_3887 * 3) + n_3_8002))) * f_3882.tint_.get())); c_3886.set(t0, t2);  };
                        n_3_8002 = n_3_8002 + 1;
                    }
                }
            }
            i_3887 = i_3887 + 1;
        }
        'l5: while (i_3887 < 11) {
            u_4_7999 = vg(&([0.5, 0.85, 1.0]), (i_3887 - 8));;
            c_3886.set((i_3887 * 3), (c_3886.get(21) + ((255.0 - c_3886.get(21)) * u_4_7999)));;
            c_3886.set(((i_3887 * 3) + 1), (c_3886.get(22) + ((251.0 - c_3886.get(22)) * u_4_7999)));;
            c_3886.set(((i_3887 * 3) + 2), (c_3886.get(23) + (((240.0 + (14.0 * hw_3883[2])) - c_3886.get(23)) * u_4_7999)));;
            i_3887 = i_3887 + 1;
        }
    }

    fn f_boil_600(&self, f_3848: &R<S13>, hw_3849: [f64; 3]) {
        let mut m_3850: R<S21> = <R<S21>>::u();
        let mut w_3851: f64 = f64::NAN;
        let mut h_3852: f64 = f64::NAN;
        let mut s_3853: f64 = f64::NAN;
        let mut A_3854: Ta<f32> = <Ta<f32>>::u();
        let mut H_3855: Ta<f32> = <Ta<f32>>::u();
        let mut U_3856: Ta<f32> = <Ta<f32>>::u();
        let mut r_3857: f64 = f64::NAN;
        let mut x_3858: i64 = 0;
        let mut y_3859: f64 = f64::NAN;
        let mut p_3860: f64 = f64::NAN;
        let mut q_3861: f64 = f64::NAN;
        let mut X_3862: f64 = f64::NAN;
        let mut Y_3863: f64 = f64::NAN;
        let mut i_3864: i64 = 0;
        let mut j_3865: i64 = 0;
        let mut u_3866: f64 = f64::NAN;
        let mut v_3867: f64 = f64::NAN;
        let mut a_3868: f64 = f64::NAN;
        let mut b_3869: f64 = f64::NAN;
        let mut c_3870: f64 = f64::NAN;
        let mut d_3871: f64 = f64::NAN;
        let mut e_3872: f64 = f64::NAN;
        let mut t_3873: f64 = f64::NAN;
        let mut fx_3874: f64 = f64::NAN;
        let mut fy_3875: f64 = f64::NAN;
        let mut ax_3876: f64 = f64::NAN;
        let mut ay_3877: f64 = f64::NAN;
        let mut hu_3878: f64 = f64::NAN;
        let mut hd_3879: f64 = f64::NAN;
        let mut g_3880: f64 = f64::NAN;
        let mut q_2_7984: f64 = f64::NAN;
        m_3850 = f_3848.m_.get();
        w_3851 = m_3850.w_.get();
        h_3852 = m_3850.h_.get();
        s_3853 = (w_3851 + 2.0);
        A_3854 = m_3850.A_.get();
        H_3855 = m_3850.H_.get();
        U_3856 = m_3850.U_.get();
        r_3857 = f_3848.row_.get();
        t_3873 = (f_3848.t_.get() + f_3848.id_.get());
        fx_3874 = (0.17 / m_3850.sx_.get());
        fy_3875 = (0.17 / m_3850.sy_.get());
        ax_3876 = (2.5 * m_3850.sx_.get());
        ay_3877 = (2.1 * m_3850.sy_.get());
        hu_3878 = hw_3849[1];
        hd_3879 = (hw_3849[0] + hw_3849[2]);
        y_3859 = (if tr(f_3848.fresh_.get()) { 0.0 } else { r_3857 });;
        'l1: while (y_3859 < h_3852) {
            g_3880 = (1.0 - ((0.6 * y_3859) / h_3852));;
            x_3858 = 0;;
            'l2: while ((x_3858 as f64) < w_3851) {
                'c2: {
                    p_3860 = ((y_3859 * w_3851) + (x_3858 as f64));;
                    q_3861 = ((((y_3859 + 1.0) * s_3853) + (x_3858 as f64)) + 1.0);;
                    if (((((A_3854.getf(q_3861) + A_3854.getf((q_3861 - 1.0))) + A_3854.getf((q_3861 + 1.0))) + A_3854.getf((q_3861 - s_3853))) + A_3854.getf((q_3861 + s_3853))) == 0.0) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    X_3862 = (((x_3858 + 1) as f64) + ((self.f_nz_591(((x_3858 as f64) * fx_3874), ((y_3859 * fy_3875) + (t_3873 * 0.1))) * ax_3876) * g_3880));;
                    Y_3863 = ((y_3859 + 1.0) + ((self.f_nz_591((((x_3858 as f64) * fx_3874) + 31.0), (((y_3859 * fy_3875) + (t_3873 * 0.13)) + 9.0)) * ay_3877) * g_3880));;
                    if (X_3862 < 1.0) {
                        X_3862 = 1.0;;
                    } else {
                        if (X_3862 > w_3851) {
                            X_3862 = w_3851;;
                        }
                    }
                    if (Y_3863 < 1.0) {
                        Y_3863 = 1.0;;
                    } else {
                        if (Y_3863 > h_3852) {
                            Y_3863 = h_3852;;
                        }
                    }
                    i_3864 = (i32f(X_3862) | i32i(0));;
                    j_3865 = (i32f(Y_3863) | i32i(0));;
                    u_3866 = (X_3862 - (i_3864 as f64));;
                    v_3867 = (Y_3863 - (j_3865 as f64));;
                    q_2_7984 = (((j_3865 as f64) * s_3853) + (i_3864 as f64));;
                    a_3868 = ((A_3854.getf(q_2_7984) * (1.0 - u_3866)) * (1.0 - v_3867));;
                    b_3869 = ((A_3854.getf((q_2_7984 + 1.0)) * u_3866) * (1.0 - v_3867));;
                    c_3870 = ((A_3854.getf((q_2_7984 + s_3853)) * (1.0 - u_3866)) * v_3867);;
                    d_3871 = ((A_3854.getf(((q_2_7984 + s_3853) + 1.0)) * u_3866) * v_3867);;
                    e_3872 = (((a_3868 + b_3869) + c_3870) + d_3871);;
                    if (e_3872 < 0.05) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    m_3850.a_.r().setf(p_3860, (if (e_3872 > 0.72) { 1.0 } else { ((e_3872 - 0.05) * 1.49) }));;
                    m_3850.t_.r().setf(p_3860, (((((((H_3855.getf(q_2_7984) * a_3868) + (H_3855.getf((q_2_7984 + 1.0)) * b_3869)) + (H_3855.getf((q_2_7984 + s_3853)) * c_3870)) + (H_3855.getf(((q_2_7984 + s_3853) + 1.0)) * d_3871)) * hd_3879) + (((((U_3856.getf(q_2_7984) * a_3868) + (U_3856.getf((q_2_7984 + 1.0)) * b_3869)) + (U_3856.getf((q_2_7984 + s_3853)) * c_3870)) + (U_3856.getf(((q_2_7984 + s_3853) + 1.0)) * d_3871)) * hu_3878)) / e_3872));;
                }
                x_3858 = x_3858 + 1;
            }
            y_3859 = (y_3859 + ((if tr(f_3848.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3848.row_.set(((r_3857 + 1.0) % 3.0));;
        f_3848.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3895: &R<S13>, x_3896: i64) -> f64 {
        return f_3895.ground_.get();
    }

    fn f_rain_604(&self, f_3897: &R<S13>, buf_3898: &Ta<u8>, bw_3899: f64, bh_3900: f64, X_3901: i64, mask_3902: &Arr<f64>) {
        let mut m_3903: R<S21> = <R<S21>>::u();
        let mut R_3904: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3905: i64 = 0;
        let mut x_3906: i64 = 0;
        let mut y_3907: f64 = f64::NAN;
        let mut r_3908: [f64; 4] = <[f64; 4]>::u();
        let mut a_3909: f64 = f64::NAN;
        let mut e_3910: f64 = f64::NAN;
        let mut j_3911: f64 = f64::NAN;
        let mut d_3912: i64 = 0;
        let mut xs_3913: i64 = 0;
        let mut x0_3914: f64 = f64::NAN;
        let mut x1_3915: f64 = f64::NAN;
        let mut sl_3916: f64 = f64::NAN;
        let mut n_3917: f64 = f64::NAN;
        let mut c_3918: Ta<f64> = <Ta<f64>>::u();
        let mut K_3919: f64 = f64::NAN;
        m_3903 = f_3897.m_.get();
        R_3904 = m_3903.rn_.get();
        c_3918 = f_3897.c_.get();
        K_3919 = (148.0 * m_3903.sx_.get());
        i_3905 = 0;;
        'l1: while (i_3905 < R_3904.len()) {
            r_3908 = R_3904.get(i_3905);;
            x0_3914 = ((if m_3903.fl_.get() { (((148 - 10) as f64) - r_3908[1]) } else { (r_3908[0] + 10.0) }) * m_3903.sx_.get());;
            x1_3915 = ((if m_3903.fl_.get() { (((148 - 10) as f64) - r_3908[0]) } else { (r_3908[1] + 10.0) }) * m_3903.sx_.get());;
            sl_3916 = (((if m_3903.fl_.get() { (-1) } else { 1 }) as f64) * r_3908[3]);;
            x_3906 = i64f(m::ceil(x0_3914));;
            'l2: while (((x_3906 as f64) < x1_3915) && ((x_3906 as f64) < K_3919)) {
                'c2: {
                    if (m_3903.by_.r().geti(x_3906) < 0) {
                        break 'c2;
                    }
                    e_3910 = ((m::min(m::min(1.0, ((((x_3906 as f64) - x0_3914) + 1.0) / (7.0 * m_3903.sx_.get()))), ((x1_3915 - (x_3906 as f64)) / (7.0 * m_3903.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3906 as f64) * 0.23) / m_3903.sx_.get()) + 7.0), ((f_3897.t_.get() * 0.14) + ((i_3905 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3906 as f64) * 0.7), ((f_3897.t_.get() * 0.3) + 20.0))))) * f_3897.rain_.get());;
                    if (e_3910 <= 0.02) {
                        break 'c2;
                    }
                    y_3907 = (m_3903.Y_.get() + (m_3903.by_.r().geti(x_3906) as f64));;
                    n_3917 = m::min((r_3908[2] * m_3903.sy_.get()), ((self.f_gnd_603_0(&f_3897, (x_3906 + X_3901)) - y_3907) + 1.0));;
                    d_3912 = 0;;
                    'l3: while ((d_3912 as f64) < n_3917) {
                        'c3: {
                            xs_3913 = ((X_3901 + x_3906) - i64f(m::round(((((y_3907 + (d_3912 as f64)) - m_3903.Y_.get()) - (26.0 * m_3903.sy_.get())) * sl_3916))));;
                            if (((((((xs_3913 as f64) < f_3897.x0_.get()) || ((xs_3913 as f64) >= f_3897.x1_.get())) || ((y_3907 + (d_3912 as f64)) < f_3897.y0_.get())) || ((y_3907 + (d_3912 as f64)) >= f_3897.y1_.get())) || ((y_3907 + (d_3912 as f64)) >= bh_3900)) || (mask_3902.clone().some() && !tr(mask_3902.getf((((y_3907 + (d_3912 as f64)) * bw_3899) + (xs_3913 as f64)))))) {
                                break 'c3;
                            }
                            a_3909 = (e_3910 * (1.0 - ((d_3912 as f64) / n_3917)));;
                            j_3911 = ((((y_3907 + (d_3912 as f64)) * bw_3899) + (xs_3913 as f64)) * 3.0);;
                            { let t0 = j_3911; let t1 = buf_3898.getif(t0); let t2 = ((t1 as f64) + ((c_3918.get(6) - (buf_3898.getif(j_3911) as f64)) * a_3909)); buf_3898.setf(t0, t2);  };
                            { let t3 = (j_3911 + 1.0); let t4 = buf_3898.getif(t3); let t5 = ((t4 as f64) + ((c_3918.get(7) - (buf_3898.getif((j_3911 + 1.0)) as f64)) * a_3909)); buf_3898.setf(t3, t5);  };
                            { let t6 = (j_3911 + 2.0); let t7 = buf_3898.getif(t6); let t8 = ((t7 as f64) + ((c_3918.get(8) - (buf_3898.getif((j_3911 + 2.0)) as f64)) * a_3909)); buf_3898.setf(t6, t8);  };
                        }
                        d_3912 = d_3912 + 1;
                    }
                }
                x_3906 = x_3906 + 1;
            }
            i_3905 = i_3905 + 1;
        }
    }

    fn f_R_607(&self, sd_3926: f64, r_3937: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3926, (50 + { let o_ = r_3937.get(); r_3937.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3951: i64, y_3952: f64, a_3953: f64, f_3920: &R<S13>) {
        if (f_3920.pn_.get() < 200.0) {
            f_3920.pp_.r().setif((f_3920.pn_.get() * 2.0), x_3951);;
            f_3920.pp_.r().setf(((f_3920.pn_.get() * 2.0) + 1.0), y_3952);;
            { let t0 = f_3920.pa_.get(); let t2 = {  let t1 = f_3920.pn_.get(); let n_ = t1 + 1.0; f_3920.pn_.set(n_); t1 }; let t3 = a_3953; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3920: &R<S13>, X_3921: i64, bw_3922: f64, bh_3923: f64, mask_3924: &Arr<f64>) {
        let mut m_3925: R<S21> = <R<S21>>::u();
        let mut sd_3926: f64 = f64::NAN;
        let mut i_3927: i64 = 0;
        let mut k_3928: i64 = 0;
        let mut x_3929: i64 = 0;
        let mut y_3930: f64 = f64::NAN;
        let mut y0_3931: f64 = f64::NAN;
        let mut g_3932: f64 = f64::NAN;
        let mut n_3933: i64 = 0;
        let mut d_3934: i64 = 0;
        let mut v_3935: f64 = f64::NAN;
        let mut run_3936: f64 = f64::NAN;
        let r_3937 = Cell::new(0);
        let mut bn_3938: i64 = 0;
        let mut bx_3939: f64 = f64::NAN;
        let mut by_3940: f64 = f64::NAN;
        let mut len_3941: f64 = f64::NAN;
        let mut ok_3942: i64 = 0;
        let mut S_3943: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3944: i64 = 0;
        let mut best_3945: i64 = 0;
        let mut bo_3946: f64 = f64::NAN;
        let mut xx_3947: f64 = f64::NAN;
        let mut lean_3948: f64 = f64::NAN;
        let mut lean_2_8020: f64 = f64::NAN;
        let mut run_2_8021: i64 = 0;
        let mut x_3_8023: i64 = 0;
        let mut k_3_8025: i64 = 0;
        let mut k_4_8026: f64 = f64::NAN;
        let mut k_5_8027: i64 = 0;
        let mut k_6_8028: i64 = 0;
        let mut k_7_8029: i64 = 0;
        let mut y0_3_8031: f64 = f64::NAN;
        let mut g_3_8033: f64 = f64::NAN;
        let mut n_3_8035: f64 = f64::NAN;
        let mut y_3_8038: f64 = f64::NAN;
        let mut y_4_8039: i64 = 0;
        let mut v_3_8041: f64 = f64::NAN;
        let mut v_4_8042: f64 = f64::NAN;
        let mut xx_2_8043: f64 = f64::NAN;
        let mut d_2_8044: i64 = 0;
        let mut i_3_8046: i64 = 0;
        let mut bn_3_8048: i64 = 0;
        m_3925 = f_3920.m_.get();
        sd_3926 = ((f_3920.id_.get() + (f_3920.storm_.get() * 31.0)) + (f_3920.nb_.get() * 7.0));
        r_3937.set(0);
        S_3943 = Arr::<[f64; 3]>::of(vec![]);
        best_3945 = (-1);
        bo_3946 = -1.0;
        f_3920.pn_.set(0.0);;
        f_3920.bid_.set(f_3920.nb_.get());;
        lean_3948 = ((f_3920.free_.get()[0] + f_3920.free_.get()[1]) / 2.0);;
        run_3936 = (((f_3920.free_.get()[1] - f_3920.free_.get()[0]) * 0.5) + 6.0);;
        tr_3944 = 0;;
        'l1: while (tr_3944 < 18) {
            'c1: {
                x_3929 = i64f(m::round((lean_3948 + (((self.f_R_607(sd_3926, &r_3937) * 2.0) - 1.0) * run_3936))));;
                if (((x_3929 as f64) < (f_3920.x0_.get() + 4.0)) || ((x_3929 as f64) > (f_3920.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3928 = (x_3929 - X_3921);;
                if (((k_3928 < 0) || ((k_3928 as f64) >= m_3925.w_.get())) || (m_3925.by_.r().geti(k_3928) < 0)) {
                    break 'c1;
                }
                y0_3931 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3928) as f64));;
                g_3932 = self.f_gnd_603_0(&f_3920, x_3929);;
                ok_3942 = { let a_ = 0; n_3933 = a_; a_ };;
                y_3930 = y0_3931;;
                'l2: while (y_3930 < g_3932) {
                    n_3933 = n_3933 + 1;
                    if (!mask_3924.clone().some() || ((tr(mask_3924.getf(((y_3930 * bw_3922) + (x_3929 as f64)))) && tr(mask_3924.getf((((y_3930 * bw_3922) + (x_3929 as f64)) + 2.0)))) && tr(mask_3924.getf((((y_3930 * bw_3922) + (x_3929 as f64)) - 2.0))))) {
                        ok_3942 = ok_3942 + 1;
                    }
                    y_3930 = y_3930 + 1.0;
                }
                if (n_3933 < 4) {
                    break 'c1;
                }
                v_3935 = (((((ok_3942 as f64) / (n_3933 as f64)) + (0.35 * m::min(1.0, (((m_3925.by_.r().geti(k_3928) - m_3925.ty_.r().geti(k_3928)) as f64) / (17.0 * m_3925.sy_.get()))))) - ((0.25 * m::abs(((x_3929 as f64) - f_3920.px_.get()))) / (f_3920.x1_.get() - f_3920.x0_.get()))) + (0.1 * self.f_R_607(sd_3926, &r_3937)));;
                if ((((ok_3942 as f64) / (n_3933 as f64)) > 0.6) && (v_3935 > bo_3946)) {
                    bo_3946 = v_3935;;
                    best_3945 = x_3929;;
                }
            }
            tr_3944 = tr_3944 + 1;
        }
        if (best_3945 < 0) {
            return;
        }
        x_3_8023 = best_3945;;
        k_3_8025 = (x_3_8023 - X_3921);;
        y0_3_8031 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3_8025) as f64));;
        g_3_8033 = self.f_gnd_603_0(&f_3920, x_3_8023);;
        f_3920.bx_.set((x_3_8023 as f64));;
        f_3920.by_.set(y0_3_8031);;
        n_3_8035 = (g_3_8033 - y0_3_8031);;
        lean_2_8020 = ((self.f_R_607(sd_3926, &r_3937) - 0.5) * 0.7);;
        v_3_8041 = 0.0;;
        run_2_8021 = 0;;
        xx_3947 = (x_3_8023 as f64);;
        d_3934 = (if (self.f_R_607(sd_3926, &r_3937) < 0.5) { (-1) } else { 1 });;
        y_3_8038 = (y0_3_8031 - 3.0);;
        'l3: while (y_3_8038 < g_3_8033) {
            if ({ let o_ = run_2_8021; run_2_8021 = o_ - 1; o_ } <= 0) {
                d_3934 = (if (m::abs((xx_3947 - (x_3_8023 as f64))) > (3.0 + (n_3_8035 * 0.2))) { (if (xx_3947 > (x_3_8023 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3926, &r_3937) < 0.72) { (-d_3934) } else { d_3934 }) });;
                k_4_8026 = self.f_R_607(sd_3926, &r_3937);;
                v_3_8041 = (((d_3934 as f64) * (if (k_4_8026 < 0.3) { 0.2 } else { (if (k_4_8026 < 0.65) { 0.5 } else { (if (k_4_8026 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8020);;
                run_2_8021 = (if ((v_3_8041 * v_3_8041) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 3.6)))) });;
            }
            i_3927 = i64f(m::round(xx_3947));;
            xx_3947 = self.f_cl_590_0((xx_3947 + v_3_8041), (f_3920.x0_.get() + 1.0), (f_3920.x1_.get() - 2.0));;
            k_5_8027 = i64f(m::round(xx_3947));;
            self.f_put_606(i_3927, y_3_8038, (if (y_3_8038 < y0_3_8031) { (0.35 + (0.2 * ((y_3_8038 - y0_3_8031) + 3.0))) } else { 1.0 }), &f_3920);
            if ((k_5_8027 - i_3927).abs() > 1) {
                bn_3938 = (i_3927 + (if (k_5_8027 > i_3927) { 1 } else { (-1) }));;
                'l4: while (bn_3938 != k_5_8027) {
                    self.f_put_606(bn_3938, y_3_8038, (if (y_3_8038 < y0_3_8031) { 0.4 } else { 1.0 }), &f_3920);
                    bn_3938 = (bn_3938 + (if (k_5_8027 > i_3927) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3943.push([(i_3927 as f64), y_3_8038, v_3_8041]);
            y_3_8038 = y_3_8038 + 1.0;
        }
        bn_3_8048 = (if (n_3_8035 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 2.99)))) });;
        i_3_8046 = 0;;
        'l5: while (i_3_8046 < bn_3_8048) {
            'c5: {
                k_6_8028 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8046 as f64) + (self.f_R_607(sd_3926, &r_3937) * 0.8))) / (bn_3_8048 as f64))) * n_3_8035))));;
                if (k_6_8028 >= (S_3943.len() - 2)) {
                    break 'c5;
                }
                bx_3939 = S_3943.at(k_6_8028)[0];;
                by_3940 = S_3943.at(k_6_8028)[1];;
                d_2_8044 = (if ((i_3_8046 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3926, 3) < 0.5) {
                    d_2_8044 = (-d_2_8044);;
                }
                len_3941 = m::min(((g_3_8033 - 1.0) - by_3940), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3926, &r_3937))) * n_3_8035)))) as f64));;
                v_4_8042 = ((d_2_8044 as f64) * (0.8 + (self.f_R_607(sd_3926, &r_3937) * 0.7)));;
                xx_2_8043 = (bx_3939 + (d_2_8044 as f64));;
                y_4_8039 = 1;;
                'l6: while ((y_4_8039 as f64) <= len_3941) {
                    self.f_put_606(i64f(m::round(xx_2_8043)), (by_3940 + (y_4_8039 as f64)), (0.72 - ((0.5 * (y_4_8039 as f64)) / len_3941)), &f_3920);
                    k_7_8029 = i64f(m::round(xx_2_8043));;
                    xx_2_8043 = (xx_2_8043 + (v_4_8042 * (0.45 + (1.0 * self.f_R_607(sd_3926, &r_3937)))));;
                    if ((((i64f(m::round(xx_2_8043)) - k_7_8029)).abs() > 1) && ((y_4_8039 as f64) < len_3941)) {
                        self.f_put_606((k_7_8029 + d_2_8044), (by_3940 + (y_4_8039 as f64)), (0.66 - ((0.5 * (y_4_8039 as f64)) / len_3941)), &f_3920);
                    }
                    y_4_8039 = y_4_8039 + 1;
                }
            }
            i_3_8046 = i_3_8046 + 1;
        }
    }

    fn f_dot_609(&self, x_3974: i64, y_3975: i64, r_3976: f64, g_3977: f64, bl_3978: f64, a_3979: f64, f_3954: &R<S13>, bh_3957: f64, mask_3960: &Arr<f64>, bw_3956: f64, buf_3955: &Ta<u8>) {
        let mut j_6748: f64 = f64::NAN;
        if ((((((x_3974 as f64) < f_3954.x0_.get()) || ((x_3974 as f64) >= f_3954.x1_.get())) || ((y_3975 as f64) < f_3954.y0_.get())) || ((y_3975 as f64) >= bh_3957)) || (mask_3960.clone().some() && !tr(mask_3960.getf((((y_3975 as f64) * bw_3956) + (x_3974 as f64)))))) {
            return;
        }
        j_6748 = ((((y_3975 as f64) * bw_3956) + (x_3974 as f64)) * 3.0);;
        { let t0 = j_6748; let t1 = buf_3955.getif(t0); let t2 = ((t1 as f64) + ((r_3976 - (buf_3955.getif(j_6748) as f64)) * a_3979)); buf_3955.setf(t0, t2);  };
        { let t3 = (j_6748 + 1.0); let t4 = buf_3955.getif(t3); let t5 = ((t4 as f64) + ((g_3977 - (buf_3955.getif((j_6748 + 1.0)) as f64)) * a_3979)); buf_3955.setf(t3, t5);  };
        { let t6 = (j_6748 + 2.0); let t7 = buf_3955.getif(t6); let t8 = ((t7 as f64) + ((bl_3978 - (buf_3955.getif((j_6748 + 2.0)) as f64)) * a_3979)); buf_3955.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3954: &R<S13>, buf_3955: &Ta<u8>, bw_3956: f64, bh_3957: f64, X_3958: i64, hw_3959: [f64; 3], mask_3960: &Arr<f64>) {
        let mut i_3961: i64 = 0;
        let mut x_3962: i64 = 0;
        let mut y_3963: i64 = 0;
        let mut a_3964: f64 = f64::NAN;
        let mut k_3966: i64 = 0;
        let mut b_3967: f64 = f64::NAN;
        let mut core_3968: f64 = f64::NAN;
        let mut hr_3969: f64 = f64::NAN;
        let mut hg_3970: i64 = 0;
        let mut hb_3971: f64 = f64::NAN;
        let mut q_3972: f64 = f64::NAN;
        let mut q_2_8056: f64 = f64::NAN;
        b_3967 = f_3954.bolt_.get();
        core_3968 = m::min(1.0, (b_3967 * 1.25));
        hr_3969 = (210.0 + (45.0 * hw_3959[1]));
        hg_3970 = 200;
        hb_3971 = (255.0 - (40.0 * hw_3959[1]));
        if !same(f_3954.bid_.get(), f_3954.nb_.get()) {
            self.f_forge_605(&f_3954, X_3958, bw_3956, bh_3957, &mask_3960);
        }
        k_3966 = 0;;
        'l1: while (k_3966 < 2) {
            i_3961 = 0;;
            'l2: while ((i_3961 as f64) < f_3954.pn_.get()) {
                x_3962 = f_3954.pp_.r().geti((i_3961 * 2));;
                y_3963 = f_3954.pp_.r().geti(((i_3961 * 2) + 1));;
                a_3964 = f_3954.pa_.r().get(i_3961);;
                if !(k_3966 != 0) {
                    q_3972 = (((0.3 * b_3967) * a_3964) * a_3964);;
                    if (q_3972 > 0.02) {
                        self.f_dot_609((x_3962 - 1), y_3963, hr_3969, (hg_3970 as f64), hb_3971, q_3972, &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                        self.f_dot_609((x_3962 + 1), y_3963, hr_3969, (hg_3970 as f64), hb_3971, q_3972, &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                    }
                } else {
                    q_2_8056 = self.f_cl_590_1(((b_3967 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3962, y_3963, (hr_3969 + ((255.0 - hr_3969) * q_2_8056)), ((hg_3970 as f64) + (((254 - hg_3970) as f64) * q_2_8056)), (hb_3971 + ((246.0 - hb_3971) * q_2_8056)), (core_3968 * a_3964), &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                }
                i_3961 = i_3961 + 1;
            }
            k_3966 = k_3966 + 1;
        }
    }

    fn f_draw_610(&self, f_3980: &R<S13>, buf_3981: &Ta<u8>, bw_3982: f64, bh_3983: f64, hw_3984: [f64; 3], sky_3985: &Arr<Arr<f64>>, tones_3986: &Arr<Arr<f64>>, mask_3987: &Arr<f64>) {
        let mut m_3988: R<S21> = <R<S21>>::u();
        let mut c_3989: Ta<f64> = <Ta<f64>>::u();
        let mut w_3990: f64 = f64::NAN;
        let mut h_3991: f64 = f64::NAN;
        let mut X_3992: i64 = 0;
        let mut Y_3993: f64 = f64::NAN;
        let mut x_3994: f64 = f64::NAN;
        let mut y_3995: i64 = 0;
        let mut p_3996: f64 = f64::NAN;
        let mut a_3997: f64 = f64::NAN;
        let mut v_3998: f64 = f64::NAN;
        let mut g_3999: f64 = f64::NAN;
        let mut i_4000: i64 = 0;
        let mut j_4001: f64 = f64::NAN;
        let mut k_4002: f64 = f64::NAN;
        let mut q_4003: f64 = f64::NAN;
        let mut n_4004: f64 = f64::NAN;
        let mut H_4005: f64 = f64::NAN;
        let mut xa_4006: f64 = f64::NAN;
        let mut xb_4007: f64 = f64::NAN;
        let mut F_4008: f64 = f64::NAN;
        let mut e_4009: i64 = 0;
        let mut Z_4010: f64 = f64::NAN;
        let mut E_4011: R<S22> = <R<S22>>::u();
        let mut L_4012: f64 = f64::NAN;
        let mut M_4013: f64 = f64::NAN;
        let mut R_4014: f64 = f64::NAN;
        let mut lv_4015: f64 = f64::NAN;
        let mut hz_4016: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8058: f64 = f64::NAN;
        let mut R_2_8059: f64 = f64::NAN;
        let mut x_3_8062: f64 = f64::NAN;
        let mut x_4_8063: f64 = f64::NAN;
        let mut v_3_8065: f64 = f64::NAN;
        let mut v_4_8066: f64 = f64::NAN;
        let mut v_5_8067: f64 = f64::NAN;
        let mut v_6_8068: f64 = f64::NAN;
        let mut v_7_8069: f64 = f64::NAN;
        let mut v_8_8070: f64 = f64::NAN;
        let mut y_3_8072: f64 = f64::NAN;
        let mut y_4_8073: f64 = f64::NAN;
        let mut E_2_8075: R<S22> = <R<S22>>::u();
        let mut q_2_8076: f64 = f64::NAN;
        let mut p_3_8078: f64 = f64::NAN;
        let mut j_3_8081: f64 = f64::NAN;
        let mut i_3_8085: f64 = f64::NAN;
        m_3988 = f_3980.m_.get();
        c_3989 = f_3980.c_.get();
        e_4009 = 0;
        Z_4010 = m::min(1.0, (f_3980.sl_.get() * 7.0));
        lv_4015 = f_3980.levels_.get();
        if (!tr(f_3980.on_.get()) || !m_3988.clone().some()) {
            return;
        }
        w_3990 = m_3988.w_.get();;
        h_3991 = m_3988.h_.get();;
        L_4012 = m_3988.L_.r().get(0);;
        M_4013 = m_3988.L_.r().get(1);;
        X_3992 = i64f(m::round(f_3980.X_.get()));;
        Y_3993 = m_3988.Y_.get();;
        self.f_ramp_602(&f_3980, hw_3984, &sky_3985, &tones_3986);
        self.f_boil_600(&f_3980, hw_3984);
        hz_4016 = (if sky_3985.clone().some() { sky_3985.get((sky_3985.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3980.rain_.get() > 0.0) {
            self.f_rain_604(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, &mask_3987);
        }
        F_4008 = f_3980.flash_.get();;
        if (F_4008 > 0.01) {
            R_4014 = ((15.0 * m_3988.sx_.get()) + 2.0);;
            x_3994 = (-L_4012);;
            'l1: while (x_3994 < (w_3990 + M_4013)) {
                v_3998 = (((x_3994 + (X_3992 as f64)) - f_3980.fx_.get()) / R_4014);;
                m_3988.gx_.r().setf((x_3994 + 50.0), m::exp(((-v_3998) * v_3998)));;
                x_3994 = x_3994 + 1.0;
            }
            R_2_8059 = ((10.0 * m_3988.sy_.get()) + 1.5);;
            y_3995 = 0;;
            'l2: while ((y_3995 as f64) < h_3991) {
                v_3_8065 = ((((y_3995 as f64) + Y_3993) - f_3980.fy_.get()) / R_2_8059);;
                if (v_3_8065 > 0.0) {
                    v_3_8065 = (v_3_8065 * 1.15);;
                }
                m_3988.gy_.r().set(y_3995, m::exp(((-v_3_8065) * v_3_8065)));;
                y_3995 = y_3995 + 1;
            }
        } else {
            F_4008 = 0.0;;
        }
        xa_4006 = m::max((-L_4012), (f_3980.x0_.get() - (X_3992 as f64)));;
        xb_4007 = m::min((w_3990 + M_4013), (f_3980.x1_.get() - (X_3992 as f64)));;
        y_3_8072 = m::max(0.0, (f_3980.y0_.get() - Y_3993));;
        'l3: while (((y_3_8072 < h_3991) && ((y_3_8072 + Y_3993) < f_3980.y1_.get())) && ((y_3_8072 + Y_3993) < bh_3983)) {
            H_4005 = (if hz_4016.clone().some() { (f_3980.haze_.get() * self.f_cl_590_1(((y_3_8072 - (20.0 * m_3988.sy_.get())) / (14.0 * m_3988.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8062 = xa_4006;;
            'l4: while (x_3_8062 < xb_4007) {
                'c4: {
                    e_2_8058 = 0.0;;
                    if ((x_3_8062 < 0.0) || (x_3_8062 >= w_3990)) {
                        E_4011 = m_3988.en_.r().get((if (x_3_8062 < 0.0) { 0 } else { 1 }));;
                        q_4003 = (if (x_3_8062 < 0.0) { (((y_3_8072 * L_4012) - 1.0) - x_3_8062) } else { (((y_3_8072 * M_4013) + x_3_8062) - w_3990) });;
                        if (E_4011.k_.r().getf(q_4003) == 0.0) {
                            break 'c4;
                        }
                        p_3996 = (E_4011.p_.r().getif(q_4003) as f64);;
                        a_3997 = (m_3988.a_.r().getf(p_3996) * E_4011.k_.r().getf(q_4003));;
                        e_2_8058 = E_4011.m_.r().getf((if (x_3_8062 < 0.0) { (-1.0 - x_3_8062) } else { (x_3_8062 - w_3990) }));;
                    } else {
                        p_3996 = ((y_3_8072 * w_3990) + x_3_8062);;
                        a_3997 = m_3988.a_.r().getf(p_3996);;
                        if (Z_4010 > 0.0) {
                            a_3997 = (a_3997 * (1.0 - (Z_4010 * m_3988.F_.r().getf(p_3996))));;
                            if (x_3_8062 < 3.0) {
                                p_3996 = (p_3996 + (3.0 - x_3_8062));;
                            } else {
                                if (x_3_8062 > (w_3990 - 4.0)) {
                                    p_3996 = (p_3996 - ((x_3_8062 - w_3990) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3997 == 0.0) {
                        break 'c4;
                    }
                    j_4001 = ((((y_3_8072 + Y_3993) * bw_3982) + x_3_8062) + (X_3992 as f64));;
                    if (mask_3987.clone().some() && !tr(mask_3987.getf(j_4001))) {
                        break 'c4;
                    }
                    v_4_8066 = (m_3988.t_.r().getf(p_3996) * 7.4);;
                    if (e_2_8058 != 0.0) {
                        v_4_8066 = (v_4_8066 + ((E_4011.v_.r().getf(q_4003) - v_4_8066) * e_2_8058));;
                    }
                    g_3999 = 0.0;;
                    if (F_4008 > 0.0) {
                        g_3999 = (m_3988.gx_.r().getf((x_3_8062 + 50.0)) * m_3988.gy_.r().getf(y_3_8072));;
                        v_4_8066 = (v_4_8066 + ((F_4008 * ((g_3999 * (2.1 + (0.5 * v_4_8066))) + 0.45)) * (if tr(lv_4015) { 0.55 } else { 1.0 })));;
                        g_3999 = (g_3999 * (F_4008 * 0.35));;
                    }
                    if tr(lv_4015) {
                        if (a_3997 < 0.5) {
                            break 'c4;
                        }
                        a_3997 = 1.0;;
                        v_5_8067 = ((((i64f(m::floor(((v_4_8066 / 8.0) * lv_4015))) as f64) + 0.5) / lv_4015) * 7.99);;
                        if ((v_5_8067 > 7.99) && (F_4008 == 0.0)) {
                            v_5_8067 = 7.99;;
                        }
                        k_4002 = (v_5_8067 - ((i32f(v_5_8067) | i32i(0)) as f64));;
                        i_4000 = (i32f(v_5_8067) | i32i(0));;
                    } else {
                        i_4000 = (i32f(v_4_8066) | i32i(0));;
                        v_4_8066 = (v_4_8066 - (i_4000 as f64));;
                        k_4002 = (if (i_4000 > 6) { v_4_8066 } else { (if (v_4_8066 > 0.68) { ((v_4_8066 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_4000 > 7) && (F_4008 == 0.0)) {
                        i_4000 = 7;;
                        k_4002 = 0.0;;
                    } else {
                        if (i_4000 > 8) {
                            i_4000 = 9;;
                            k_4002 = 0.0;;
                        }
                    }
                    q_4003 = ((i_4000 * 3) as f64);;
                    j_4001 = (j_4001 * 3.0);;
                    n_4004 = (H_4005 * (1.0 - g_3999));;
                    v_6_8068 = (c_3989.getf(q_4003) + ((c_3989.getf((q_4003 + 3.0)) - c_3989.getf(q_4003)) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_6_8068 = (v_6_8068 + ((hz_4016.get(0) - v_6_8068) * n_4004));;
                    }
                    { let t0 = j_4001; let t1 = buf_3981.getif(t0); let t2 = ((t1 as f64) + ((v_6_8068 - (buf_3981.getif(j_4001) as f64)) * a_3997)); buf_3981.setf(t0, t2);  };
                    v_7_8069 = (c_3989.getf((q_4003 + 1.0)) + ((c_3989.getf((q_4003 + 4.0)) - c_3989.getf((q_4003 + 1.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_7_8069 = (v_7_8069 + ((hz_4016.get(1) - v_7_8069) * n_4004));;
                    }
                    { let t3 = (j_4001 + 1.0); let t4 = buf_3981.getif(t3); let t5 = ((t4 as f64) + ((v_7_8069 - (buf_3981.getif((j_4001 + 1.0)) as f64)) * a_3997)); buf_3981.setf(t3, t5);  };
                    v_8_8070 = (c_3989.getf((q_4003 + 2.0)) + ((c_3989.getf((q_4003 + 5.0)) - c_3989.getf((q_4003 + 2.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_8_8070 = (v_8_8070 + ((hz_4016.get(2) - v_8_8070) * n_4004));;
                    }
                    { let t6 = (j_4001 + 2.0); let t7 = buf_3981.getif(t6); let t8 = ((t7 as f64) + ((v_8_8070 - (buf_3981.getif((j_4001 + 2.0)) as f64)) * a_3997)); buf_3981.setf(t6, t8);  };
                }
                x_3_8062 = x_3_8062 + 1.0;
            }
            y_3_8072 = y_3_8072 + 1.0;
        }
        if ((m_3988.c_.get() == 2.0) && (Y_3993 > f_3980.y0_.get())) {
            y_4_8073 = f_3980.y0_.get();;
            'l5: while (y_4_8073 < Y_3993) {
                x_4_8063 = f_3980.x0_.get();;
                'l6: while (x_4_8063 < f_3980.x1_.get()) {
                    'c6: {
                        p_3_8078 = (x_4_8063 - (X_3992 as f64));;
                        if ((p_3_8078 < (-L_4012)) || (p_3_8078 >= (w_3990 + M_4013))) {
                            break 'c6;
                        }
                        if ((p_3_8078 < 0.0) || (p_3_8078 >= w_3990)) {
                            E_2_8075 = m_3988.en_.r().get((if (p_3_8078 < 0.0) { 0 } else { 1 }));;
                            q_2_8076 = (if (p_3_8078 < 0.0) { (-1.0 - p_3_8078) } else { (p_3_8078 - w_3990) });;
                            if ((E_2_8075.k_.r().getf(q_2_8076) * m_3988.a_.r().get(E_2_8075.p_.r().getif(q_2_8076))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3988.a_.r().getf(p_3_8078) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8081 = (((y_4_8073 * bw_3982) + x_4_8063) * 3.0);;
                        if (mask_3987.clone().some() && !tr(mask_3987.getf((j_3_8081 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8085 = (((Y_3993 * bw_3982) + x_4_8063) * 3.0);;
                        buf_3981.setif(j_3_8081, buf_3981.getif(i_3_8085));;
                        buf_3981.setif((j_3_8081 + 1.0), buf_3981.getif((i_3_8085 + 1.0)));;
                        buf_3981.setif((j_3_8081 + 2.0), buf_3981.getif((i_3_8085 + 2.0)));;
                    }
                    x_4_8063 = x_4_8063 + 1.0;
                }
                y_4_8073 = y_4_8073 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3714.getf(f_3980.bs_.get())) && (f_3980.ub_.get() < 0.3)) && !same(f_3980.bid_.get(), f_3980.nb_.get())) {
            self.f_forge_605(&f_3980, X_3992, bw_3982, bh_3983, &mask_3987);
        }
        if (f_3980.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, hw_3984, &mask_3987);
        }
    }

    fn f_thunder_882(&self) {
        let mut hi_6232: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6233: Arr<f64> = <Arr<f64>>::u();
        let mut ft_6234: Arr<f64> = <Arr<f64>>::u();
        let mut md_6235: Arr<f64> = <Arr<f64>>::u();
        hi_6232 = self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![255.0, 252.0, 232.0]), &Arr::<f64>::of(vec![255.0, 206.0, 158.0]), self.g_wu_5841.get()), &Arr::<f64>::of(vec![214.0, 176.0, 238.0]), self.g_wn_5842.get()), &self.g_P_5835.r().d[5].get(), 0.04);
        dk_6233 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![84.0, 116.0, 192.0]), &Arr::<f64>::of(vec![126.0, 76.0, 150.0]), self.g_wu_5841.get()), &Arr::<f64>::of(vec![66.0, 44.0, 128.0]), self.g_wn_5842.get());
        ft_6234 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![70.0, 102.0, 174.0]), &Arr::<f64>::of(vec![86.0, 56.0, 128.0]), self.g_wu_5841.get()), &Arr::<f64>::of(vec![44.0, 28.0, 96.0]), self.g_wn_5842.get());
        md_6235 = self.f_mx_832(&self.f_mx_832(&Arr::<f64>::of(vec![176.0, 192.0, 222.0]), &Arr::<f64>::of(vec![226.0, 136.0, 146.0]), self.g_wu_5841.get()), &Arr::<f64>::of(vec![140.0, 100.0, 192.0]), self.g_wn_5842.get());
        self.f_draw_610(&self.g_s_5834.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_wd_5840.get(), self.g_wu_5841.get(), self.g_wn_5842.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_5835.r().d[3].get(), self.g_P_5835.r().d[5].get()]), &Arr::<Arr<f64>>::of(vec![ft_6234.clone(), self.f_mx_832(&md_6235, &dk_6233, 0.6), md_6235.clone(), self.f_mx_832(&hi_6232, &md_6235, 0.5), hi_6232.clone()]), &<Arr<f64>>::u());
    }

    fn f_blackMass_883(&self, a_6236: f64) {
        let mut x_6237: i64 = 0;
        let mut y_6238: i64 = 0;
        let mut b_6239: f64 = f64::NAN;
        let mut up_6240: f64 = f64::NAN;
        let mut c1_6241: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6242: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6243: Arr<f64> = <Arr<f64>>::u();
        let mut gap_6244: Arr<f64> = <Arr<f64>>::u();
        let mut v_6245: f64 = f64::NAN;
        let mut d_6246: f64 = f64::NAN;
        let mut X_6247: f64 = f64::NAN;
        let mut x_2_9018: i64 = 0;
        let mut b_3_9020: f64 = f64::NAN;
        let mut y_3_9022: i64 = 0;
        let mut v_2_9023: f64 = f64::NAN;
        up_6240 = (a_6236 * 52.0);
        c1_6241 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_ik_5845.get(), 0.3);
        c2_6242 = self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_P_5835.r().d[4].get(), 0.7);
        c3_6243 = self.g_P_5835.r().d[5].get();
        gap_6244 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &(if (self.g_wd_5840.get() > 0.5) { Arr::<f64>::of(vec![250.0, 214.0, 120.0]) } else { self.g_low_5846.get() }), (((self.g_wd_5840.get() * 0.8) + (self.g_wu_5841.get() * 0.4)) + (self.g_wn_5842.get() * 0.1)));
        X_6247 = (self.g_s_5834.r().d[22].get() * 0.6);
        x_6237 = 16;;
        'l1: while (x_6237 < 90) {
            b_6239 = (27.0 + (5.0 * self.f_hs_831_0(((i64f(m::floor(((x_6237 as f64) / 6.0))) as f64) * 3.1))));;
            y_6238 = i64f(m::floor(b_6239));;
            'l2: while (y_6238 < 46) {
                self.f_q_836((x_6237 as f64), (y_6238 as f64), &gap_6244, (((1.0 - a_6236) * self.f_sm_830_1((x_6237 as f64), 16, 24)) * (if ((y_6238 as f64) < (b_6239 + 2.0)) { 0.5 } else { 1.0 })));
                y_6238 = y_6238 + 1;
            }
            x_6237 = x_6237 + 1;
        }
        x_2_9018 = 0;;
        'l3: while (x_2_9018 < 128) {
            v_6245 = (((x_2_9018 as f64) + X_6247) / 4.0);;
            b_3_9020 = ((((((37.0 - (0.22 * ((x_2_9018 - 78).abs() as f64))) + (4.0 * self.f_sm_830_1((x_2_9018 as f64), 48, 72))) - (5.0 * self.f_sm_830_1((x_2_9018 as f64), 18, 40))) + ((self.f_hs_831_0(((i64f(m::floor(v_6245)) as f64) * 1.9)) - 0.5) * 5.0)) + ((if (self.f_mod_833_0(v_6245, 1) < 0.5) { 1 } else { 0 }) as f64)) - up_6240);;
            y_3_9022 = 0;;
            'l4: while (((y_3_9022 as f64) < b_3_9020) && (y_3_9022 < 46)) {
                d_6246 = (b_3_9020 - (y_3_9022 as f64));;
                v_2_9023 = self.f_noise_835((((((x_2_9018 * 1) as f64) + ((y_3_9022 as f64) * 1.9)) - (X_6247 * 1.6)) / 27.0), ((((y_3_9022 as f64) - ((x_2_9018 as f64) * 0.2)) / 5.4) + 7.0));;
                self.f_q_836((x_2_9018 as f64), (y_3_9022 as f64), &(if (d_6246 < 2.4) { c1_6241.clone() } else { (if (v_2_9023 < 0.44) { c1_6241.clone() } else { (if (v_2_9023 < 0.64) { c2_6242.clone() } else { c3_6243.clone() }) }) }), f64::NAN);
                y_3_9022 = y_3_9022 + 1;
            }
            x_2_9018 = x_2_9018 + 1;
        }
    }

    fn f_heavens_880(&self) {
        let mut a_6205: f64 = f64::NAN;
        let mut x_6208: i64 = 0;
        let mut y_6209: i64 = 0;
        let mut u_6210: f64 = f64::NAN;
        let mut X_6211: i64 = 0;
        let mut c1_6213: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6214: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6215: Arr<f64> = <Arr<f64>>::u();
        let mut c4_6216: Arr<f64> = <Arr<f64>>::u();
        let mut RB_6218: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_2_8996: f64 = f64::NAN;
        let mut a_3_8997: i64 = 0;
        let mut a_4_8998: f64 = f64::NAN;
        let mut a_5_8999: f64 = f64::NAN;
        let mut a_6_9000: f64 = f64::NAN;
        let mut a_7_9001: f64 = f64::NAN;
        let mut a_8_9002: f64 = f64::NAN;
        let mut a_9_9003: f64 = f64::NAN;
        let mut a_10_9004: f64 = f64::NAN;
        let mut a_11_9005: f64 = f64::NAN;
        let mut a_12_9006: f64 = f64::NAN;
        let mut a_13_9007: f64 = f64::NAN;
        let mut y_3_9010: i64 = 0;
        let mut x_3_9012: i64 = 0;
        a_6205 = (self.g_wn_5842.get() * self.f_by_860(&Arr::<f64>::of(vec![1.0, 0.7, 0.9, 0.0, 0.15, 0.0, 0.0, 0.9, 0.0, 0.0, 0.5, 0.0])));;
        if (a_6205 > 0.03) {
            self.f_skStars_873(a_6205);
        }
        if (((self.g_sunV_5853.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5834.r().d[7].get() < 54.0)) {
            self.f_glo_842_0(62, self.g_s_5834.r().d[7].get(), 36, &self.g_low_5846.get(), (0.66 * (self.g_sunV_5853.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5)))));
            a_2_8996 = ((self.g_wu_5841.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5))) * self.f_by_860(&Arr::<f64>::of(vec![1.0, 0.9, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0])));;
            self.f_dsc_839_0(62, i64f(m::round(self.g_s_5834.r().d[7].get())), 7.4, &self.f_mx_832(&self.g_low_5846.get(), &Arr::<f64>::of(vec![255.0, 150.0, 60.0]), 0.35), m::min(1.0, (a_2_8996 * 1.6)), 45);
            self.f_dsc_839_1(62, i64f(m::round(self.g_s_5834.r().d[7].get())), 6, &self.f_mx_832(&self.g_low_5846.get(), &Arr::<f64>::of(vec![255.0, 246.0, 200.0]), 0.45), m::min(1.0, (a_2_8996 * 1.6)), 45);
        }
        if (((self.g_moonV_5854.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_5834.r().d[8].get() > -8.0)) {
            X_6211 = i64f(m::round(self.g_s_5834.r().d[8].get()));;
            self.f_glo_842_1(66, X_6211, 22, &self.g_P_5835.r().d[6].get(), (0.5 * (self.g_moonV_5854.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5)))));
            y_6209 = (-6);;
            'l1: while (y_6209 <= 6) {
                x_6208 = (-6);;
                'l2: while (x_6208 <= 6) {
                    if ((((x_6208 * x_6208) + (y_6209 * y_6209)) < 41) && (((((x_6208 as f64) - 3.4) * ((x_6208 as f64) - 3.4)) + (((y_6209 as f64) + 1.8) * ((y_6209 as f64) + 1.8))) > 27.0)) {
                        self.f_q_836(((66 + x_6208) as f64), ((X_6211 + y_6209) as f64), &Arr::<f64>::of(vec![252.0, 248.0, 228.0]), m::min(1.0, ((self.g_moonV_5854.get() * (1.0 - self.f_sm_830_0(self.g_w_5838.r().get(10), 0, 0.5))) * 1.7)));
                    }
                    x_6208 = x_6208 + 1;
                }
                y_6209 = y_6209 + 1;
            }
        }
        a_3_8997 = (if ((((tr(self.g_s_5834.r().d[5].get()) && (self.g_T3_5843.get() == 0.0)) && (self.g_pg_5844.get() < 2.0)) && (self.g_s_5834.r().d[4].get() > 14.0)) && (self.g_s_5834.r().d[4].get() < 95.0)) { 1 } else { 0 });;
        { let t0 = self.g_s_5834.get(); let t1 = self.f_clamp_828_0((self.g_s_5834.r().d[6].get() + (if (a_3_8997 != 0) { (self.g_dt_5837.get() / 6.0) } else { ((-self.g_dt_5837.get()) / 10.0) })), 0.0, 1.0); t0.d[6].set(t1); };
        if (self.g_s_5834.r().d[6].get() > 0.0) {
            RB_6218 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![150.0, 110.0, 210.0]), Arr::<f64>::of(vec![90.0, 150.0, 230.0]), Arr::<f64>::of(vec![110.0, 200.0, 130.0]), Arr::<f64>::of(vec![250.0, 236.0, 120.0]), Arr::<f64>::of(vec![250.0, 180.0, 80.0]), Arr::<f64>::of(vec![240.0, 90.0, 80.0])]);
            y_3_9010 = 2;;
            'l3: while (y_3_9010 < 46) {
                x_3_9012 = 30;;
                'l4: while (x_3_9012 < 100) {
                    u_6210 = (m::sqrt(((((x_3_9012 - 80) * (x_3_9012 - 80)) + ((y_3_9010 - 60) * (y_3_9010 - 60))) as f64)) - 45.0);;
                    if ((u_6210 >= 0.0) && (u_6210 < 6.0)) {
                        self.f_q_836((x_3_9012 as f64), (y_3_9010 as f64), &RB_6218.get(i64f(m::floor(u_6210))), (0.6 * self.f_sm_830_1(self.g_s_5834.r().d[6].get(), 0, 1)));
                    }
                    x_3_9012 = x_3_9012 + 1;
                }
                y_3_9010 = y_3_9010 + 1;
            }
        }
        c1_6213 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[6].get(), 0.12), &self.g_low_5846.get(), (0.4 * self.g_wu_5841.get()));;
        c2_6214 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[4].get(), 0.34), &self.g_low_5846.get(), (0.25 * self.g_wu_5841.get()));;
        c3_6215 = self.f_mx_832(&self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[4].get(), 0.62), &self.g_low_5846.get(), (0.2 * self.g_wu_5841.get()));;
        c4_6216 = self.f_mx_832(&self.g_P_5835.r().d[4].get(), &self.g_P_5835.r().d[3].get(), 0.35);;
        a_4_8998 = self.g_w_5838.r().get(0);;
        if (a_4_8998 > 0.02) {
            self.f_skClear_878(a_4_8998);
        }
        a_5_8999 = self.f_sl_865(1);;
        if (a_5_8999 < 0.99) {
            self.f_skPartly_879(a_5_8999, &c1_6213, &c2_6214, &c3_6215);
        }
        a_6_9000 = self.g_w_5838.r().get(2);;
        if (a_6_9000 > 0.02) {
            self.f_skGale_872(a_6_9000, &c1_6213, &c2_6214, &c3_6215);
        }
        a_7_9001 = self.g_w_5838.r().get(3);;
        if (a_7_9001 > 0.02) {
            self.f_skDull_874(a_7_9001);
        }
        a_8_9002 = self.f_sl_865(5);;
        if (a_8_9002 < 0.99) {
            self.f_hem_881(a_8_9002, 0, 16, 3.4, 0.26, 3);
        }
        a_9_9003 = self.f_sl_865(8);;
        if (a_9_9003 < 0.99) {
            self.f_hem_881(a_9_9003, 1, 22, 2.0, 0.12, 6);
        }
        a_10_9004 = self.g_w_5838.r().get(6);;
        if (a_10_9004 > 0.02) {
            self.f_skPour_875(a_10_9004);
        }
        a_11_9005 = self.f_sl_865(7);;
        if (a_11_9005 < 0.99) {
            self.f_skHail_876(a_11_9005);
        }
        a_12_9006 = self.g_w_5838.r().get(9);;
        if (a_12_9006 > 0.02) {
            self.f_skSnow_877(a_12_9006);
        }
        if tr(self.g_s_5834.r().sfr_.r().on_.get()) {
            self.f_thunder_882();
        }
        a_13_9007 = self.f_sl_865(11);;
        if (a_13_9007 < 0.99) {
            self.f_blackMass_883(a_13_9007);
        }
    }

    fn f_bar_837_1(&self, x_5982: f64, y_5983: i64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = i64f(m::round(x_5982));;
        y_2_8933 = y_5983;;
        w_2_8934 = w_5984;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_hills_884(&self) {
        let mut x_6248: i64 = 0;
        let mut y_6249: i64 = 0;
        let mut a_6250: f64 = f64::NAN;
        let mut c0_6251: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6252: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6253: Arr<f64> = <Arr<f64>>::u();
        let mut l1_6254: Arr<f64> = <Arr<f64>>::u();
        let mut l0_6255: Arr<f64> = <Arr<f64>>::u();
        let mut b_6256: i64 = 0;
        let mut b_2_9026: i64 = 0;
        let mut y_2_9028: i64 = 0;
        a_6250 = self.f_by_860(&Arr::<f64>::of(vec![0.2, 0.1, 0.12, 0.3, 0.9, 0.4, 0.6, 0.06, 0.42, 0.18, 0.1, 0.25]));
        c1_6252 = self.f_mx_832(&self.g_P_5835.r().d[7].get(), &self.g_P_5835.r().d[6].get(), (a_6250 * 0.6));
        c2_6253 = self.f_mx_832(&self.g_P_5835.r().d[8].get(), &self.g_P_5835.r().d[6].get(), (a_6250 * 0.5));
        c0_6251 = self.f_mx_832(&self.g_P_5835.r().d[9].get(), &self.g_P_5835.r().d[6].get(), a_6250);;
        l0_6255 = self.f_mx_832(&c0_6251, &self.g_low_5846.get(), (((0.5 * self.g_sunV_5853.get()) + (0.3 * self.g_moonV_5854.get())) + (0.5 * self.g_s_5834.r().d[29].get())));;
        l1_6254 = self.f_mx_832(&c1_6252, &self.g_P_5835.r().d[9].get(), 0.35);;
        x_6248 = 32;;
        'l1: while (x_6248 < 96) {
            b_6256 = i64f(m::round(self.g_R1_5807.get(x_6248)));;
            y_6249 = b_6256;;
            'l2: while (y_6249 < 44) {
                self.f_q_836((x_6248 as f64), (y_6249 as f64), &(if (y_6249 < (b_6256 + 1)) { l0_6255.clone() } else { c0_6251.clone() }), f64::NAN);
                y_6249 = y_6249 + 1;
            }
            b_2_9026 = i64f(m::round(self.g_R2_5808.get(x_6248)));;
            y_2_9028 = b_2_9026;;
            'l3: while (y_2_9028 < 44) {
                self.f_q_836((x_6248 as f64), (y_2_9028 as f64), &(if (y_2_9028 < (b_2_9026 + 1)) { l1_6254.clone() } else { c1_6252.clone() }), f64::NAN);
                y_2_9028 = y_2_9028 + 1;
            }
            self.f_bar_837_1((x_6248 as f64), 43, 1, 5, &c2_6253, f64::NAN);
            x_6248 = x_6248 + 1;
        }
    }

    fn f_haze_885(&self) {
        let l_g_HU_5890 = self.g_HU_5890.sl();
        let l_g_HNA_5891 = self.g_HNA_5891.sl();
        let l_g_HLA_5892 = self.g_HLA_5892.sl();
        let mut i_6257: i64 = 0;
        let mut n_6258: i64 = 0;
        let mut m_6259: i64 = 0;
        let mut y_6260: i64 = 0;
        let mut k_6261: i64 = 0;
        let mut u_6262: Arr<f64> = <Arr<f64>>::u();
        let mut d_6263: Ta<u8> = <Ta<u8>>::u();
        let mut g_6264: f64 = f64::NAN;
        let mut g2_6265: f64 = f64::NAN;
        let mut a_6266: Arr<f64> = <Arr<f64>>::u();
        let mut b_6267: Arr<f64> = <Arr<f64>>::u();
        let mut c_6268: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9034: i64 = 0;
        d_6263 = self.g_fb_5.clone();
        g_6264 = self.f_by_860(&self.g_AIR_5800.get(0));
        g2_6265 = self.f_by_860(&Arr::<f64>::of(vec![0.12, 0.05, 0.08, 0.22, 0.72, 0.26, 0.36, 0.04, 0.26, 0.2, 0.1, 0.2]));
        a_6266 = self.f_mx_832(&self.g_P_5835.r().d[10].get(), &self.g_P_5835.r().d[11].get(), 0.45);
        b_6267 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[12].get(), &self.g_P_5835.r().d[10].get(), 0.1), &self.g_ik_5845.get(), ((0.1 * self.g_wd_5840.get()) * (1.0 - self.g_w_5838.r().get(4))));
        y_6260 = 0;;
        'l1: while (y_6260 < 47) {
            u_6262 = self.g_bg_5849.r().get(45.min((y_6260 + 8)));;
            k_6261 = 0;;
            'l2: while (k_6261 < 6) {
                c_6268 = self.f_mx_832(&self.f_mx_832(&a_6266, &b_6267, m::min(1.0, ((k_6261 as f64) * 0.3))), &u_6262, self.f_lerp_829(g_6264, g2_6265, m::min(1.0, ((k_6261 as f64) / 4.0))));;
                i_6257 = (((y_6260 * 6) + k_6261) * 3);;
                l_g_HU_5890.set(i_6257, c_6268.get(0));;
                l_g_HU_5890.set((i_6257 + 1), c_6268.get(1));;
                l_g_HU_5890.set((i_6257 + 2), c_6268.get(2));;
                k_6261 = k_6261 + 1;
            }
            y_6260 = y_6260 + 1;
        }
        i_3_9034 = 0;;
        'l3: while (i_3_9034 < self.g_HNA_5891.len()) {
            n_6258 = l_g_HNA_5891.geti(i_3_9034);;
            m_6259 = l_g_HLA_5892.geti(i_3_9034);;
            d_6263.set(n_6258, l_g_HU_5890.get(m_6259));;
            d_6263.set((n_6258 + 1), l_g_HU_5890.get((m_6259 + 1)));;
            d_6263.set((n_6258 + 2), l_g_HU_5890.get((m_6259 + 2)));;
            i_3_9034 = i_3_9034 + 1;
        }
    }

    fn f_stemInks_898(&self, az_6398: f64, bk_6399: i64) -> Arr<Arr<f64>> {
        let mut g_6400: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6401: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6402: Arr<f64> = <Arr<f64>>::u();
        let mut K_6403: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        g_6400 = (if (bk_6399 != 0) { self.f_mx_832(&self.g_bg_5849.r().get(24), &self.f_mx_832(&self.g_P_5835.r().d[10].get(), &self.g_P_5835.r().d[12].get(), 0.35), (0.62 * (1.0 - self.g_w_5838.r().get(4)))) } else { self.g_bg_5849.r().get(24) });
        hi_6401 = self.f_mx_832(&self.g_P_5835.r().d[11].get(), &self.g_low_5846.get(), (0.45 * self.g_sunV_5853.get()));
        if (self.g_moonV_5854.get() > 0.02) {
            hi_6401 = self.f_mx_832(&hi_6401, &self.g_snow_5847.get(), (0.32 * self.g_moonV_5854.get()));;
        }
        if (self.g_s_5834.r().d[29].get() > 0.02) {
            hi_6401 = self.f_mx_832(&hi_6401, &Arr::<f64>::of(vec![255.0, 246.0, 206.0]), (0.6 * self.g_s_5834.r().d[29].get()));;
        }
        if (bk_6399 != 0) {
            hi_6401 = self.f_mx_832(&hi_6401, &self.g_P_5835.r().d[10].get(), 0.3);;
        }
        dk_6402 = self.f_mx_832(&self.g_P_5835.r().d[12].get(), &self.g_ik_5845.get(), (0.12 + (0.1 * (1.0 - self.g_wd_5840.get()))));;
        K_6403 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&hi_6401, &g_6400, az_6398), self.f_mx_832(&self.g_P_5835.r().d[10].get(), &g_6400, az_6398), self.f_mx_832(&self.g_P_5835.r().d[12].get(), &g_6400, az_6398), self.f_mx_832(&(if (bk_6399 != 0) { self.f_mx_832(&self.g_P_5835.r().d[13].get(), &self.g_P_5835.r().d[10].get(), 0.55) } else { self.g_P_5835.r().d[13].get() }), &g_6400, (az_6398 * 0.8)), self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[11].get(), &self.g_snow_5847.get(), 0.5), &g_6400, az_6398), self.f_mx_832(&dk_6402, &g_6400, az_6398)]);;
        return K_6403.clone();
    }

    fn f_mod_833_2(&self, a_5966: f64, b_5967: f64) -> f64 {
        return (((a_5966 % b_5967) + b_5967) % b_5967);
    }

    fn f_bar_837_2(&self, x_5982: i64, y_5983: f64, w_5984: f64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = x_5982;;
        y_2_8933 = i64f(m::round(y_5983));;
        w_2_8934 = i64f(m::round(w_5984));;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_bar_837_3(&self, x_5982: i64, y_5983: f64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = x_5982;;
        y_2_8933 = i64f(m::round(y_5983));;
        w_2_8934 = w_5984;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_side_891(&self, K_6296: &Arr<Arr<f64>>, X_6297: f64, Y_6298: f64, h_6299: i64, w1_6300: f64, f_6301: i64, sd_6302: i64, shine_6303: i64) {
        let mut j_6304: i64 = 0;
        let mut tw_6305: i64 = 0;
        let mut c_6306: Arr<f64> = <Arr<f64>>::u();
        let mut u_6307: f64 = f64::NAN;
        let mut u_2_9061: f64 = f64::NAN;
        j_6304 = 0;;
        'l1: while ((j_6304 as f64) < w1_6300) {
            u_6307 = (if (sd_6302 < 0) { (j_6304 as f64) } else { ((w1_6300 - 1.0) - (j_6304 as f64)) });;
            if (w1_6300 > 5.0) {
                u_2_9061 = ((u_6307 + 0.5) / w1_6300);;
                tw_6305 = (if (u_2_9061 < 0.1) { 1 } else { (if (u_2_9061 < 0.36) { 0 } else { (if (u_2_9061 < 0.66) { 1 } else { (if (u_2_9061 < 0.9) { 2 } else { 5 }) }) }) });;
            } else {
                tw_6305 = (if (u_6307 == 0.0) { 0 } else { (if ((u_6307 == (w1_6300 - 1.0)) && (w1_6300 > 2.0)) { 2 } else { 1 }) });;
            }
            c_6306 = (if (f_6301 == 3) { (if ((tw_6305 == 2) || (tw_6305 == 5)) { K_6296.get(1) } else { K_6296.get(3) }) } else { (if (f_6301 == 2) { (if (tw_6305 == 0) { K_6296.get(1) } else { (if (tw_6305 == 5) { K_6296.get(5) } else { K_6296.get(2) }) }) } else { K_6296.get(tw_6305) }) });;
            if ((((shine_6303 != 0) && (f_6301 == 0)) && (w1_6300 > 2.0)) && ((j_6304 as f64) == (if (sd_6302 < 0) { (i64f(m::floor((w1_6300 * 0.2))) as f64) } else { ((w1_6300 - 1.0) - (i64f(m::floor((w1_6300 * 0.2))) as f64)) }))) {
                c_6306 = K_6296.get(4);;
            }
            self.f_q_836(((X_6297 - (h_6299 as f64)) + (j_6304 as f64)), Y_6298, &c_6306, f64::NAN);
            j_6304 = j_6304 + 1;
        }
    }

    fn f_bar_837_4(&self, x_5982: f64, y_5983: f64, w_5984: f64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = i64f(m::round(x_5982));;
        y_2_8933 = i64f(m::round(y_5983));;
        w_2_8934 = i64f(m::round(w_5984));;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_knot_892(&self, K_6308: &Arr<Arr<f64>>, X_6309: f64, Y_6310: f64, h_6311: i64, w1_6312: f64, kk_6313: f64, f_6314: i64, sd_6315: i64, ca_6316: f64, sa_6317: f64, i_6318: i64, k_6319: i64, d_6320: f64, sn_6321: f64, shine_6322: i64) {
        let mut j_6323: i64 = 0;
        let mut c_6324: Arr<f64> = <Arr<f64>>::u();
        let mut v_6325: f64 = f64::NAN;
        if (m::abs(ca_6316) > 0.62) {
            self.f_side_891(&K_6308, X_6309, Y_6310, h_6311, w1_6312, f_6314, sd_6315, shine_6322);
        } else {
            j_6323 = 0;;
            'l1: while ((j_6323 as f64) < w1_6312) {
                c_6324 = (if (f_6314 == 3) { K_6308.get(3) } else { (if (f_6314 == 2) { K_6308.get(2) } else { K_6308.get((if (j_6323 == 0) { 0 } else { (if (((j_6323 as f64) == (w1_6312 - 1.0)) && (w1_6312 > 2.0)) { 2 } else { 1 }) })) }) });;
                self.f_q_836(X_6309, ((Y_6310 - (h_6311 as f64)) + (j_6323 as f64)), &c_6324, f64::NAN);
                j_6323 = j_6323 + 1;
            }
        }
        if ((sn_6321 > 0.1) && tr(d_6320)) {
            v_6325 = ((self.f_hs_831_0((((k_6319 as f64) * 1.3) + ((i_6318 as f64) * 7.1))) * 0.4) - 0.1);;
            if (sn_6321 < (0.2 + v_6325)) {
                return;
            }
            if (m::abs(sa_6317) > 0.42) {
                self.f_q_836(X_6309, ((Y_6310 - (h_6311 as f64)) - 1.0), &self.g_snow_5847.get(), f64::NAN);
                if (sn_6321 > (0.45 + v_6325)) {
                    self.f_q_836(X_6309, (Y_6310 - (h_6311 as f64)), &self.g_snow_5847.get(), f64::NAN);
                    if ((sn_6321 > (0.65 + v_6325)) && (self.f_hs_831_1((i64f(m::floor(((k_6319 as f64) / 3.0))) + i_6318)) < 0.7)) {
                        self.f_q_836(X_6309, ((Y_6310 - (h_6311 as f64)) - 2.0), &self.g_snow_5847.get(), f64::NAN);
                    }
                }
            } else {
                if (kk_6313 == 0.0) {
                    self.f_bar_837_4((X_6309 - (h_6311 as f64)), (Y_6310 - 1.0), w1_6312, 1, &self.g_snow_5847.get(), f64::NAN);
                }
            }
        }
    }

    fn f_culm_893(&self, i_6326: i64, K_6327: &Arr<Arr<f64>>) {
        let mut z_6328: Ta<f64> = <Ta<f64>>::u();
        let mut b_6329: f64 = f64::NAN;
        let mut L_6330: f64 = f64::NAN;
        let mut x_6331: f64 = f64::NAN;
        let mut y_6332: f64 = f64::NAN;
        let mut wi_6333: f64 = f64::NAN;
        let mut nd_6334: f64 = f64::NAN;
        let mut k_6335: i64 = 0;
        let mut u_6336: f64 = f64::NAN;
        let mut a_6337: f64 = f64::NAN;
        let mut sa_6338: f64 = f64::NAN;
        let mut ca_6339: f64 = f64::NAN;
        let mut X_6340: i64 = 0;
        let mut Y_6341: i64 = 0;
        let mut h_6342: i64 = 0;
        let mut w1_6343: f64 = f64::NAN;
        let mut n0_6344: f64 = f64::NAN;
        let mut sd_6345: i64 = 0;
        let mut sn_6346: f64 = f64::NAN;
        let mut d_6347: f64 = f64::NAN;
        let mut pt_6348: Ta<f64> = <Ta<f64>>::u();
        let mut np_6349: i64 = 0;
        let mut wt_6350: f64 = f64::NAN;
        let mut kk_6351: f64 = f64::NAN;
        let mut f_6352: i64 = 0;
        let mut d1_6353: f64 = f64::NAN;
        let mut d2_6354: f64 = f64::NAN;
        let mut X_3_9069: i64 = 0;
        z_6328 = self.g_CU_5827.get(i_6326);
        b_6329 = self.g_s_5834.r().b_.r().get(i_6326);
        L_6330 = z_6328.get(3);
        x_6331 = z_6328.get(0);
        y_6332 = z_6328.get(1);
        wi_6333 = z_6328.get(2);
        nd_6334 = z_6328.get(6);
        n0_6344 = ((i64f(m::floor((self.g_PH_5830.get(i_6326) * 3.0))) as f64) % nd_6334);
        sd_6345 = (if (x_6331 < 62.0) { 1 } else { (-1) });
        sn_6346 = (m::max(self.g_s_5834.r().d[11].get(), (self.g_s_5834.r().d[12].get() * 0.55)) * self.f_clamp_828_2((self.g_s_5834.r().ld_.r().get(i_6326) * 1.2), 0, 1));
        d_6347 = z_6328.get(4);
        pt_6348 = (if tr(d_6347) { { let t0 = self.g_s_5834.r().pts_.r().get(i_6326); if t0.some() { t0 } else { { let t1 = (self.g_s_5834.r().pts_.get()); let t2 = i_6326; let t3 = Ta::<f64>::new(240.0); t1.set(t2, t3.clone()); t3 } } } } else { <Ta<f64>>::u() });
        np_6349 = 0;
        wt_6350 = (if tr(d_6347) { self.g_s_5834.r().d[10].get() } else { 0.0 });
        d1_6353 = (L_6330 - self.f_mod_833_2(((self.g_t_5836.get() * 13.0) + (self.g_PH_5830.get(i_6326) * 20.0)), (L_6330 * 1.3)));
        d2_6354 = (L_6330 - self.f_mod_833_2(((self.g_t_5836.get() * 8.0) + (self.g_PH_5830.get(i_6326) * 31.0)), (L_6330 * 1.5)));
        if ((d_6347 == 1.0) || ((d_6347 == 2.0) && (y_6332 < 64.0))) {
            X_6340 = i64f(m::round(x_6331));;
            self.f_bar_837_2(((X_6340 - i64f(m::floor((wi_6333 / 2.0)))) - 1), y_6332, (wi_6333 + 2.0), 1, &K_6327.get(2), f64::NAN);
            if (d_6347 == 2.0) {
                self.f_bar_837_2(((X_6340 - i64f(m::floor((wi_6333 / 2.0)))) - 2), (y_6332 + 1.0), (wi_6333 + 4.0), 1, &K_6327.get(5), f64::NAN);
                self.f_bar_837_3(((X_6340 - i64f(m::floor((wi_6333 / 2.0)))) - 3), (y_6332 + 2.0), 3, 1, &K_6327.get(5), f64::NAN);
                self.f_bar_837_3(((X_6340 + i64f(m::floor((wi_6333 / 2.0)))) + 1), (y_6332 + 2.0), 3, 1, &K_6327.get(5), f64::NAN);
            }
        }
        k_6335 = 0;;
        'l1: while ((k_6335 as f64) <= L_6330) {
            'c1: {
                u_6336 = ((k_6335 as f64) / L_6330);;
                a_6337 = (b_6329 * (0.07 + (0.93 * m::pow(u_6336, 1.7))));;
                sa_6338 = m::sin(a_6337);;
                ca_6339 = m::cos(a_6337);;
                x_6331 = (x_6331 + sa_6338);;
                y_6332 = (y_6332 - ca_6339);;
                if ((y_6332 < -14.0) && (a_6337 < 1.0)) {
                    break 'l1;
                }
                if (y_6332 > 64.0) {
                    break 'c1;
                }
                w1_6343 = m::max((if tr(d_6347) { 2.0 } else { wi_6333 }), (i64f(m::round((wi_6333 * (1.0 - (((if (d_6347 == 2.0) { 0.14 } else { 0.5 }) * u_6336) * u_6336))))) as f64));;
                kk_6351 = (((k_6335 as f64) + n0_6344) % nd_6334);;
                X_3_9069 = i64f(m::round(x_6331));;
                Y_6341 = i64f(m::round(y_6332));;
                if ((kk_6351 == 1.0) && tr(d_6347)) {
                    w1_6343 = (w1_6343 + d_6347);;
                }
                h_6342 = i64f(m::floor((w1_6343 / 2.0)));;
                f_6352 = (if (kk_6351 == 0.0) { 3 } else { (if (kk_6351 == (nd_6334 - 1.0)) { 2 } else { 0 }) });;
                self.f_knot_892(&K_6327, (X_3_9069 as f64), (Y_6341 as f64), h_6342, w1_6343, kk_6351, f_6352, sd_6345, ca_6339, sa_6338, i_6326, k_6335, d_6347, sn_6346, (if (((wt_6350 > 0.2) && (kk_6351 > 2.0)) && (kk_6351 < (nd_6334 - 2.0))) { 1 } else { 0 }));
                if ((wt_6350 > 0.5) && (d_6347 == 2.0)) {
                    if (((k_6335 as f64) >= d1_6353) && ((k_6335 as f64) < (d1_6353 + 3.0))) {
                        self.f_q_836(((X_3_9069 + (if (wi_6333 > 6.0) { (-1) } else { 0 })) as f64), (Y_6341 as f64), &self.g_snow_5847.get(), f64::NAN);
                        if ((wi_6333 > 6.0) && ((k_6335 as f64) < (d1_6353 + 1.0))) {
                            self.f_q_836((X_3_9069 as f64), (Y_6341 as f64), &self.g_snow_5847.get(), f64::NAN);
                        }
                    } else {
                        if ((((k_6335 as f64) > d1_6353) && ((k_6335 as f64) < (d1_6353 + 11.0))) && (wi_6333 > 6.0)) {
                            self.f_q_836(((X_3_9069 - 1) as f64), (Y_6341 as f64), &K_6327.get(4), 0.8);
                        }
                    }
                    if (((wi_6333 > 6.0) && ((k_6335 as f64) >= d2_6354)) && ((k_6335 as f64) < (d2_6354 + 2.0))) {
                        self.f_bar_837_3((X_3_9069 + 2), (Y_6341 as f64), 2, 1, &self.g_snow_5847.get(), f64::NAN);
                    }
                }
                if ((tr(d_6347) && (kk_6351 == 0.0)) && (u_6336 > (if (wi_6333 > 9.0) { 0.62 } else { (if (d_6347 == 2.0) { 0.55 } else { 0.36 }) }))) {
                    pt_6348.set({ let o_ = np_6349; np_6349 = o_ + 1; o_ }, x_6331);;
                    pt_6348.set({ let o_ = np_6349; np_6349 = o_ + 1; o_ }, y_6332);;
                    pt_6348.set({ let o_ = np_6349; np_6349 = o_ + 1; o_ }, a_6337);;
                }
            }
            k_6335 = k_6335 + 1;
        }
        self.g_s_5834.r().pn_.r().seti(i_6326, np_6349);;
    }

    fn f_mist_929(&self, k_6657: i64) {
        let mut a_6658: f64 = f64::NAN;
        let mut c_6659: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6660: Arr<f64> = <Arr<f64>>::u();
        let mut B_6661: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut i_6662: i64 = 0;
        let mut b_6663: [f64; 5] = <[f64; 5]>::u();
        let mut X_6664: f64 = f64::NAN;
        let mut x_6665: i64 = 0;
        let mut y_6666: i64 = 0;
        let mut u_6667: f64 = f64::NAN;
        let mut h_6668: f64 = f64::NAN;
        a_6658 = self.g_w_5838.r().get(4);
        c_6659 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_P_5835.r().d[5].get(), (0.1 + (0.12 * (k_6657 as f64))));
        hi_6660 = self.f_mx_832(&c_6659, &self.g_WHITE_5856, ((0.2 * self.g_wd_5840.get()) + 0.06));
        B_6661 = (Arr::<Arr<[f64; 5]>>::of(vec![Arr::<[f64; 5]>::of(vec![[10.0, 34.0, 96.0, 11.0, 1.6], [100.0, 26.0, 80.0, 8.0, 1.1], [160.0, 40.0, 90.0, 9.0, 2.0]]), Arr::<[f64; 5]>::of(vec![[30.0, 44.0, 90.0, 8.0, 3.0], [130.0, 36.0, 74.0, 7.0, 2.2]]), Arr::<[f64; 5]>::of(vec![[0.0, 54.0, 80.0, 7.0, 3.8], [120.0, 60.0, 96.0, 6.0, 3.0]])])).get(k_6657);
        if (a_6658 < 0.02) {
            return;
        }
        i_6662 = 0;;
        'l1: while (i_6662 < B_6661.len()) {
            b_6663 = B_6661.get(i_6662);;
            X_6664 = (self.f_mod_833_0(((b_6663[0] + (self.g_t_5836.get() * b_6663[4])) + 110.0), 250) - 110.0);;
            x_6665 = 0.max(i64f(m::floor(X_6664)));;
            'l2: while ((x_6665 as f64) < m::min(128.0, (X_6664 + b_6663[2]))) {
                u_6667 = (((x_6665 as f64) - X_6664) / b_6663[2]);;
                h_6668 = (((b_6663[3] * m::min(1.0, (m::min(u_6667, (1.0 - u_6667)) * 5.0))) + (0.9 * m::sin((((x_6665 as f64) * 0.11) + ((i_6662 * 2) as f64))))) + (self.f_hs_831_1((i64f(m::floor(((x_6665 as f64) / 3.0))) + i_6662)) - 0.5));;
                y_6666 = 0;;
                'l3: while ((y_6666 as f64) < h_6668) {
                    self.f_q_836((x_6665 as f64), ((b_6663[1] + (y_6666 as f64)) - (h_6668 * 0.4)), &(if (y_6666 < 1) { hi_6660.clone() } else { c_6659.clone() }), (((if (k_6657 == 2) { 0.45 } else { 0.66 }) * a_6658) * m::min(1.0, (m::min(u_6667, (1.0 - u_6667)) * 8.0))));
                    y_6666 = y_6666 + 1;
                }
                x_6665 = x_6665 + 1;
            }
            i_6662 = i_6662 + 1;
        }
    }

    fn f_ink3_907(&self, o_6446: i64, c_6447: &Arr<f64>) {
        let l_g_CT_5918 = self.g_CT_5918.sl();
        l_g_CT_5918.set(o_6446, c_6447.get(0));;
        l_g_CT_5918.set((o_6446 + 1), c_6447.get(1));;
        l_g_CT_5918.set((o_6446 + 2), c_6447.get(2));;
    }

    fn f_paint_908(&self, sn_6448: f64, ice_6449: f64, wet_6450: f64, fa_6451: f64) {
        let l_g_GC_5809 = self.g_GC_5809.sl();
        let mut i_6452: i64 = 0;
        let mut n_6453: i64 = 0;
        let mut z_6454: i64 = 0;
        let mut a_6455: f64 = f64::NAN;
        let mut f_6456: f64 = f64::NAN;
        let mut x_6457: i64 = 0;
        let mut y_6458: i64 = 0;
        let mut l_6459: Arr<f64> = <Arr<f64>>::u();
        let mut T_6460: Ta<f64> = <Ta<f64>>::u();
        let mut A_6461: Ta<f32> = <Ta<f32>>::u();
        let mut F_6462: Ta<f32> = <Ta<f32>>::u();
        let mut G_6463: Ta<i32> = <Ta<i32>>::u();
        let mut d_6464: Ta<u8> = <Ta<u8>>::u();
        T_6460 = self.g_CT_5918.clone();
        A_6461 = self.g_NZ_5810.clone();
        F_6462 = self.g_FAN_5812.clone();
        d_6464 = self.g_fb_5.clone();
        if !self.g_GPX_5919.get().some() {
            l_6459 = Arr::<f64>::of(vec![]);;
            y_6458 = 44;;
            'l1: while (y_6458 < 64) {
                x_6457 = 0;;
                'l2: while (x_6457 < 128) {
                    if ((y_6458 as f64) >= self.g_EDGE_5816.get(x_6457)) {
                        let _ = l_6459.push((((y_6458 * 128) + x_6457) as f64));
                    }
                    x_6457 = x_6457 + 1;
                }
                y_6458 = y_6458 + 1;
            }
            self.g_GPX_5919.set(Ta::<i32>::from(&l_6459));;
        }
        G_6463 = self.g_GPX_5919.get();;
        i_6452 = 0;;
        'l3: while (i_6452 < G_6463.len()) {
            n_6453 = G_6463.geti(i_6452);;
            a_6455 = A_6461.get(n_6453);;
            z_6454 = ((l_g_GC_5809.geti(n_6453) * 3) - 3);;
            if ((sn_6448 > 0.01) && (a_6455 < (sn_6448 * 1.12))) {
                z_6454 = (if (a_6455 > (sn_6448 * 0.86)) { 9 } else { 12 });;
            } else {
                if ((ice_6449 > 0.01) && (a_6455 < (ice_6449 * 0.62))) {
                    z_6454 = (if (a_6455 < (0.3 * ice_6449)) { 15 } else { 18 });;
                } else {
                    if ((wet_6450 > 0.01) && (a_6455 < wet_6450)) {
                        z_6454 = 21;;
                    }
                }
            }
            f_6456 = (fa_6451 * F_6462.get(n_6453));;
            if (f_6456 <= 0.01) {
                f_6456 = 0.0;;
            }
            n_6453 = (n_6453 * 3);;
            d_6464.set(n_6453, (T_6460.get(z_6454) + ((T_6460.get(24) - T_6460.get(z_6454)) * f_6456)));;
            d_6464.set((n_6453 + 1), (T_6460.get((z_6454 + 1)) + ((T_6460.get(25) - T_6460.get((z_6454 + 1))) * f_6456)));;
            d_6464.set((n_6453 + 2), (T_6460.get((z_6454 + 2)) + ((T_6460.get(26) - T_6460.get((z_6454 + 2))) * f_6456)));;
            i_6452 = i_6452 + 1;
        }
    }

    fn f_bar_837_5(&self, x_5982: f64, y_5983: i64, w_5984: f64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = i64f(m::round(x_5982));;
        y_2_8933 = y_5983;;
        w_2_8934 = i64f(m::round(w_5984));;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_stream_910(&self) {
        let mut i_6471: i64 = 0;
        let mut m_6472: [f64; 4] = <[f64; 4]>::u();
        let mut n_6473: f64 = f64::NAN;
        let mut lv_6474: f64 = f64::NAN;
        let mut c_6475: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6476: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6477: Arr<f64> = <Arr<f64>>::u();
        let mut sp_6478: f64 = f64::NAN;
        let mut rim_6479: Arr<f64> = <Arr<f64>>::u();
        let mut fz_6480: f64 = f64::NAN;
        let mut u_6481: Arr<f64> = <Arr<f64>>::u();
        let mut u_3_9125: f64 = f64::NAN;
        lv_6474 = ((1.0 + (0.35 * self.g_s_5834.r().d[10].get())) + (1.1 * self.g_s_5834.r().d[21].get()));
        c_6475 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[3].get(), &self.g_P_5835.r().d[4].get(), 0.3), &self.g_P_5835.r().d[12].get(), (0.2 - (0.14 * self.g_s_5834.r().d[21].get())));
        c2_6476 = self.f_mx_832(&c_6475, &self.g_P_5835.r().d[15].get(), 0.45);
        hi_6477 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_snow_5847.get(), 0.55);
        sp_6478 = ((9.0 + (6.0 * self.g_s_5834.r().d[10].get())) + (14.0 * self.g_s_5834.r().d[21].get()));
        rim_6479 = self.f_mx_832(&self.g_P_5835.r().d[15].get(), &self.g_ik_5845.get(), 0.18);
        fz_6480 = m::max(self.g_s_5834.r().d[11].get(), (0.6 * self.g_s_5834.r().d[12].get()));
        if (self.g_sunV_5853.get() > 0.05) {
            hi_6477 = self.f_mx_832(&hi_6477, &self.g_low_5846.get(), (0.6 * self.g_sunV_5853.get()));;
        }
        if (self.g_s_5834.r().d[21].get() > 0.01) {
            u_6481 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[17].get(), 0.12), &Arr::<f64>::of(vec![150.0, 200.0, 230.0]), (0.3 * (1.0 - (0.6 * self.g_wn_5842.get()))));;
            c_6475 = self.f_mx_832(&c_6475, &u_6481, (0.75 * self.g_s_5834.r().d[21].get()));;
            c2_6476 = self.f_mx_832(&c2_6476, &self.f_mx_832(&u_6481, &self.g_P_5835.r().d[15].get(), 0.4), self.g_s_5834.r().d[21].get());;
        }
        i_6471 = 0;;
        'l1: while (i_6471 < self.g_STM_5819.len()) {
            'c1: {
                m_6472 = self.g_STM_5819.get(i_6471);;
                u_3_9125 = m_6472[2];;
                if (u_3_9125 > (lv_6474 + 0.45)) {
                    break 'c1;
                }
                if (u_3_9125 > lv_6474) {
                    if ((self.g_s_5834.r().d[11].get() < 0.5) && (m_6472[3] < 0.0)) {
                        self.f_q_836(m_6472[0], m_6472[1], &rim_6479, 0.7);
                    }
                    break 'c1;
                }
                if ((fz_6480 > 0.1) && (u_3_9125 > (1.12 - (0.62 * fz_6480)))) {
                    self.f_q_836(m_6472[0], m_6472[1], &(if (u_3_9125 > (1.3 - (0.62 * fz_6480))) { self.g_snow_5847.get() } else { self.g_P_5835.r().d[16].get() }), f64::NAN);
                    break 'c1;
                }
                n_6473 = self.f_mod_833_0((((m_6472[0] + ((self.g_t_5836.get() * sp_6478) * (if tr((m_6472[3] % 2.0)) { 0.8 } else { 1.0 }))) + ((m_6472[3] + 9.0) * 11.0)) + (7.0 * m::sin((m_6472[0] * 0.13)))), 27);;
                self.f_q_836(m_6472[0], m_6472[1], &(if ((n_6473 < (5.0 + (((if (u_3_9125 < 1.2) { 2 } else { (-2) }) as f64) * self.g_s_5834.r().d[21].get()))) && ((u_3_9125 < 0.7) || (self.g_s_5834.r().d[21].get() > 0.3))) { hi_6477.clone() } else { (if ((n_6473 > 12.0) && (n_6473 < 20.0)) { c2_6476.clone() } else { c_6475.clone() }) }), f64::NAN);
            }
            i_6471 = i_6471 + 1;
        }
    }

    fn f_path_911(&self) {
        let l_g_NZ_5810 = self.g_NZ_5810.sl();
        let mut i_6482: i64 = 0;
        let mut m_6483: [f64; 5] = <[f64; 5]>::u();
        let mut a_6484: f64 = f64::NAN;
        let mut c_6485: Arr<f64> = <Arr<f64>>::u();
        let mut st_6486: Arr<f64> = <Arr<f64>>::u();
        let mut k1_6487: Arr<f64> = <Arr<f64>>::u();
        let mut top_6488: Arr<f64> = <Arr<f64>>::u();
        let mut jo_6489: Arr<f64> = <Arr<f64>>::u();
        let mut wa_6490: Arr<f64> = <Arr<f64>>::u();
        let mut wb_6491: Arr<f64> = <Arr<f64>>::u();
        let mut f_6492: f64 = f64::NAN;
        let mut cw_6493: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6494: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6495: Arr<f64> = <Arr<f64>>::u();
        let mut ph_6496: f64 = f64::NAN;
        st_6486 = self.f_mx_832(&self.g_P_5835.r().d[18].get(), &self.g_low_5846.get(), (0.35 * self.g_sunV_5853.get()));
        k1_6487 = self.f_mx_832(&st_6486, &self.g_P_5835.r().d[19].get(), 0.3);
        top_6488 = self.f_mx_832(&st_6486, &self.g_WHITE_5856, (0.35 * self.g_wd_5840.get()));
        jo_6489 = self.f_mx_832(&self.g_P_5835.r().d[19].get(), &self.g_P_5835.r().d[15].get(), 0.6);
        wa_6490 = self.f_mx_832(&st_6486, &self.g_P_5835.r().d[5].get(), (0.35 * self.g_s_5834.r().d[10].get()));
        wb_6491 = self.f_mx_832(&st_6486, &self.g_snow_5847.get(), (0.7 * self.g_s_5834.r().d[10].get()));
        f_6492 = self.g_s_5834.r().d[21].get();
        cw_6493 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[17].get(), 0.12), &Arr::<f64>::of(vec![150.0, 200.0, 230.0]), (0.3 * (1.0 - (0.6 * self.g_wn_5842.get()))));
        hi_6494 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_snow_5847.get(), 0.8);
        dk_6495 = self.f_mx_832(&cw_6493, &self.g_P_5835.r().d[15].get(), 0.45);
        if (self.g_moonV_5854.get() > 0.02) {
            top_6488 = self.f_mx_832(&top_6488, &self.g_snow_5847.get(), (0.5 * self.g_moonV_5854.get()));;
            wb_6491 = self.f_mx_832(&wb_6491, &self.g_snow_5847.get(), (0.4 * self.g_moonV_5854.get()));;
        }
        i_6482 = 0;;
        'l1: while (i_6482 < self.g_PTH_5817.len()) {
            'c1: {
                m_6483 = self.g_PTH_5817.get(i_6482);;
                a_6484 = l_g_NZ_5810.getf((((m_6483[1] - 12.0) * 128.0) + m_6483[0]));;
                if ((f_6492 > 0.02) && (a_6484 < ((f_6492 * 1.25) - 0.12))) {
                    ph_6496 = self.f_mod_833_0(((m_6483[4] - (self.g_t_5836.get() * 11.0)) + (self.f_hs_831_0((m_6483[3] * 3.3)) * 13.0)), 9);;
                    self.f_q_836(m_6483[0], m_6483[1], &(if (ph_6496 < 1.7) { hi_6494.clone() } else { (if (ph_6496 > 6.6) { dk_6495.clone() } else { cw_6493.clone() }) }), f64::NAN);
                    break 'c1;
                }
                c_6485 = (if (m_6483[2] == 4.0) { jo_6489.clone() } else { (if (m_6483[2] == 2.0) { self.g_P_5835.r().d[19].get() } else { (if (m_6483[2] == 3.0) { top_6488.clone() } else { (if (m_6483[2] == 5.0) { (if (self.g_s_5834.r().d[10].get() > 0.2) { wb_6491.clone() } else { k1_6487.clone() }) } else { (if ((a_6484 < 0.36) && (self.g_s_5834.r().d[10].get() > 0.2)) { wb_6491.clone() } else { wa_6490.clone() }) }) }) }) });;
                if (((self.g_s_5834.r().d[11].get() > 0.05) && (m_6483[2] != 2.0)) && (a_6484 < (self.g_s_5834.r().d[11].get() * 1.3))) {
                    c_6485 = (if (m_6483[2] == 4.0) { self.g_P_5835.r().d[16].get() } else { self.g_snow_5847.get() });;
                } else {
                    if (((self.g_s_5834.r().d[12].get() > 0.05) && (m_6483[2] != 2.0)) && (a_6484 < (self.g_s_5834.r().d[12].get() * 0.42))) {
                        c_6485 = self.g_P_5835.r().d[16].get();;
                    }
                }
                self.f_q_836(m_6483[0], m_6483[1], &c_6485, f64::NAN);
            }
            i_6482 = i_6482 + 1;
        }
    }

    fn f_bar_837_6(&self, x_5982: f64, y_5983: f64, w_5984: i64, h_5985: i64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = i64f(m::round(x_5982));;
        y_2_8933 = i64f(m::round(y_5983));;
        w_2_8934 = w_5984;;
        j_5988 = 0;
        'l1: while (j_5988 < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_puddles_912(&self) {
        let mut i_6497: i64 = 0;
        let mut z_6498: [f64; 3] = <[f64; 3]>::u();
        let mut y_6499: i64 = 0;
        let mut b_6500: f64 = f64::NAN;
        let mut u_6501: f64 = f64::NAN;
        let mut x_6502: f64 = f64::NAN;
        let mut c_6503: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6504: Arr<f64> = <Arr<f64>>::u();
        let mut a_6505: f64 = f64::NAN;
        let mut F_6506: f64 = f64::NAN;
        let mut b_3_9135: i64 = 0;
        c_6503 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[17].get(), (0.32 - (0.2 * self.g_s_5834.r().d[21].get()))), &self.g_ik_5845.get(), 0.06);
        hi_6504 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_snow_5847.get(), 0.5);
        a_6505 = (m::max((if (self.g_s_5834.r().d[10].get() > 0.6) { ((self.g_s_5834.r().d[10].get() - 0.6) * 2.5) } else { 0.0 }), self.g_s_5834.r().d[12].get()) * (1.0 - self.g_s_5834.r().d[21].get()));
        F_6506 = m::max(m::max(self.g_r_5839.r().get(5), self.g_r_5839.r().get(6)), self.g_r_5839.r().get(11));
        i_6497 = 0;;
        'l1: while (i_6497 < 4) {
            z_6498 = self.g_PUD_5925.get(i_6497);;
            if (a_6505 > 0.05) {
                y_6499 = (-1);;
                'l2: while (y_6499 <= 1) {
                    b_6500 = ((z_6498[2] * a_6505) * (if (y_6499 != 0) { 0.72 } else { 1.0 }));;
                    self.f_bar_837_4(((z_6498[0] - b_6500) + (y_6499 as f64)), (z_6498[1] + (y_6499 as f64)), (b_6500 * 2.0), 1, &(if ((self.g_s_5834.r().d[12].get() > 0.4) && (y_6499 < 0)) { self.g_snow_5847.get() } else { c_6503.clone() }), f64::NAN);
                    y_6499 = y_6499 + 1;
                }
            }
            if (self.g_s_5834.r().d[12].get() > 0.4) {
                self.f_bar_837_6((z_6498[0] - (z_6498[2] * a_6505)), z_6498[1], 2, 1, &self.g_snow_5847.get(), f64::NAN);
                self.f_bar_837_6(((z_6498[0] + (z_6498[2] * a_6505)) - 2.0), z_6498[1], 2, 1, &self.g_snow_5847.get(), f64::NAN);
            }
            if (F_6506 > 0.2) {
                b_3_9135 = 0;;
                'l3: while (b_3_9135 < 2) {
                    u_6501 = self.f_mod_833_0((((self.g_t_5836.get() * 0.9) + ((i_6497 as f64) * 0.37)) + ((b_3_9135 as f64) * 0.5)), 1);;
                    x_6502 = (z_6498[0] + ((self.f_hs_831_0(((((i64f(m::floor((((self.g_t_5836.get() * 0.9) + ((i_6497 as f64) * 0.37)) + ((b_3_9135 as f64) * 0.5)))) as f64) * 3.1) + (i_6497 as f64)) + (b_3_9135 as f64))) - 0.5) * z_6498[2]));;
                    self.f_q_836(((x_6502 - 1.0) - (u_6501 * 2.0)), z_6498[1], &hi_6504, (1.0 - u_6501));
                    self.f_q_836(((x_6502 + 1.0) + (u_6501 * 2.0)), z_6498[1], &hi_6504, (1.0 - u_6501));
                    self.f_bar_837_4((x_6502 - u_6501), (z_6498[1] - 1.0), (1.0 + (u_6501 * 2.0)), 1, &hi_6504, (0.8 * (1.0 - u_6501)));
                    b_3_9135 = b_3_9135 + 1;
                }
            }
            i_6497 = i_6497 + 1;
        }
    }

    fn f_ground_909(&self) {
        let mut K0_6465: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6466: Arr<f64> = <Arr<f64>>::u();
        let mut Sg_6467: Arr<f64> = <Arr<f64>>::u();
        let mut fa_6468: f64 = f64::NAN;
        let mut y_6469: i64 = 0;
        let mut b_6470: f64 = f64::NAN;
        let mut y_3_9121: i64 = 0;
        let mut b_3_9123: f64 = f64::NAN;
        K0_6465 = self.f_mx_832(&self.g_P_5835.r().d[14].get(), &self.g_low_5846.get(), (0.4 * self.g_sunV_5853.get()));
        sh_6466 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[15].get(), &self.g_ik_5845.get(), 0.22), &self.g_P_5835.r().d[16].get(), (0.6 * self.g_s_5834.r().d[11].get()));
        Sg_6467 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[16].get(), 0.4);
        fa_6468 = (((self.g_sunV_5853.get() * 0.62) + (self.g_wd_5840.get() * self.f_by_860(&Arr::<f64>::of(vec![0.5, 0.42, 0.45, 0.12, 0.0, 0.0, 0.0, 0.4, 0.0, 0.45, 0.4, 0.0])))) + (self.g_moonV_5854.get() * 0.5));
        if (self.g_moonV_5854.get() > 0.02) {
            K0_6465 = self.f_mx_832(&K0_6465, &self.g_snow_5847.get(), (0.12 * self.g_moonV_5854.get()));;
        }
        if (self.g_s_5834.r().d[29].get() > 0.02) {
            K0_6465 = self.f_mx_832(&K0_6465, &self.g_low_5846.get(), (0.3 * self.g_s_5834.r().d[29].get()));;
        }
        self.f_ink3_907(0, &K0_6465);
        self.f_ink3_907(3, &self.g_P_5835.r().d[17].get());
        self.f_ink3_907(6, &self.g_P_5835.r().d[15].get());
        self.f_ink3_907(9, &Sg_6467);
        self.f_ink3_907(12, &self.g_snow_5847.get());
        self.f_ink3_907(15, &self.g_P_5835.r().d[16].get());
        self.f_ink3_907(18, &self.f_mx_832(&self.g_P_5835.r().d[16].get(), &self.g_P_5835.r().d[17].get(), 0.25));
        self.f_ink3_907(21, &self.f_mx_832(&self.g_P_5835.r().d[17].get(), &self.g_P_5835.r().d[4].get(), 0.42));
        self.f_ink3_907(24, &sh_6466);
        self.f_paint_908(self.g_s_5834.r().d[11].get(), self.g_s_5834.r().d[12].get(), (self.g_s_5834.r().d[10].get() * 0.42), fa_6468);
        if (self.g_sunV_5853.get() > 0.03) {
            y_6469 = 46;;
            'l1: while (y_6469 < 62) {
                b_6470 = (6.0 + (((y_6469 - 46) as f64) * 1.1));;
                self.f_bar_837_5(((62.0 - (b_6470 / 2.0)) + (0.8 * m::sin(((y_6469 as f64) * 1.7)))), y_6469, b_6470, 1, &self.g_low_5846.get(), ((0.36 * self.g_sunV_5853.get()) * (1.0 - (((y_6469 - 46) as f64) / 24.0))));
                y_6469 = y_6469 + 1;
            }
        }
        self.f_stream_910();
        self.f_path_911();
        if ((self.g_s_5834.r().d[10].get() > 0.6) || (self.g_s_5834.r().d[12].get() > 0.05)) {
            self.f_puddles_912();
        }
        if (self.g_s_5834.r().d[13].get() > 0.02) {
            y_3_9121 = 0;;
            'l2: while (y_3_9121 < 110) {
                if (self.f_hs_831_0(((y_3_9121 as f64) * 2.7)) < self.g_s_5834.r().d[13].get()) {
                    b_3_9123 = (self.f_hs_831_0(((y_3_9121 as f64) * 7.1)) * 128.0);;
                    self.f_bar_837_1(b_3_9123, (47 + i64f(m::floor((self.f_hs_831_0(((y_3_9121 as f64) * 3.9)) * 16.0)))), (1 + (if ((y_3_9121 % 3) != 0) { 1 } else { 0 })), (if ((y_3_9121 % 5) != 0) { 1 } else { 2 }), &self.g_snow_5847.get(), f64::NAN);
                }
                y_3_9121 = y_3_9121 + 1;
            }
        }
    }

    fn f_gate_917(&self) {
        let l_g_NZ_5810 = self.g_NZ_5810.sl();
        let mut g_6544: f64 = f64::NAN;
        let mut li_6545: Arr<f64> = <Arr<f64>>::u();
        let mut x_6546: i64 = 0;
        let mut y_6547: i64 = 0;
        let mut i_6548: i64 = 0;
        let mut m_6549: [f64; 4] = <[f64; 4]>::u();
        let mut a_6550: f64 = f64::NAN;
        let mut sk_6551: Arr<f64> = <Arr<f64>>::u();
        let mut w0_6552: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6553: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6554: f64 = f64::NAN;
        let mut K_6555: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fc_6556: Arr<f64> = <Arr<f64>>::u();
        let mut fd_6557: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6558: Arr<f64> = <Arr<f64>>::u();
        let mut sw_6559: f64 = f64::NAN;
        let mut x_2_9153: i64 = 0;
        let mut x_3_9154: f64 = f64::NAN;
        let mut x_4_9155: i64 = 0;
        let mut x_5_9156: i64 = 0;
        let mut x_6_9157: f64 = f64::NAN;
        let mut x_7_9158: i64 = 0;
        let mut x_8_9159: f64 = f64::NAN;
        let mut y_3_9161: i64 = 0;
        let mut y_4_9162: i64 = 0;
        let mut i_2_9163: i64 = 0;
        let mut i_3_9164: i64 = 0;
        let mut m_3_9166: Arr<f64> = <Arr<f64>>::u();
        g_6544 = (self.g_s_5834.r().d[9].get() * ((self.g_wn_5842.get() + (0.8 * self.g_wu_5841.get())) + (0.4 * self.g_wd_5840.get())));
        li_6545 = Arr::<f64>::of(vec![255.0, 186.0, 96.0]);
        a_6550 = (self.f_by_860(&Arr::<f64>::of(vec![0.06, 0.02, 0.02, 0.1, 0.52, 0.14, 0.26, 0.0, 0.14, 0.08, 0.0, 0.1])) + ((self.g_w_5838.r().get(4) * 0.16) * m::sin((self.g_t_5836.get() * 0.4))));
        sk_6551 = self.g_bg_5849.r().get(34);
        w0_6552 = self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[20].get(), &self.g_low_5846.get(), (0.3 * self.g_sunV_5853.get())), &li_6545, (0.25 * g_6544)), &sk_6551, a_6550);
        w1_6553 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[21].get(), &li_6545, (0.2 * g_6544)), &sk_6551, a_6550);
        wt_6554 = (0.22 * self.g_s_5834.r().d[10].get());
        K_6555 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_P_5835.r().d[4].get(), wt_6554), &self.g_low_5846.get(), (0.25 * self.g_sunV_5853.get())), &sk_6551, a_6550), self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[23].get(), &self.g_P_5835.r().d[3].get(), wt_6554), &sk_6551, a_6550), self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[24].get(), &self.g_P_5835.r().d[3].get(), (wt_6554 * 0.6)), &sk_6551, a_6550), self.f_mx_832(&self.g_P_5835.r().d[10].get(), &sk_6551, a_6550)]);
        fc_6556 = self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[11].get(), &self.g_P_5835.r().d[22].get(), 0.4), &sk_6551, a_6550);
        fd_6557 = self.f_mx_832(&self.g_P_5835.r().d[12].get(), &sk_6551, a_6550);
        sn_6558 = self.f_mx_832(&self.g_snow_5847.get(), &sk_6551, (a_6550 * 0.4));
        x_6546 = 66;;
        'l1: while (x_6546 < 104) {
            'c1: {
                if ((x_6546 > 78) && (x_6546 < 90)) {
                    break 'c1;
                }
                self.f_q_836((x_6546 as f64), 40.0, &(if ((x_6546 % 3) != 0) { fd_6557.clone() } else { fc_6556.clone() }), f64::NAN);
                self.f_q_836((x_6546 as f64), 41.0, &fc_6556, f64::NAN);
                self.f_q_836((x_6546 as f64), 44.0, &fc_6556, f64::NAN);
                if ((x_6546 % 3) == 0) {
                    self.f_bar_837_1((x_6546 as f64), 40, 1, 6, &fd_6557, f64::NAN);
                }
                if (self.g_s_5834.r().d[11].get() > (0.3 + (0.4 * self.f_hs_831_0((x_6546 as f64))))) {
                    self.f_q_836((x_6546 as f64), 39.0, &sn_6558, f64::NAN);
                }
            }
            x_6546 = x_6546 + 1;
        }
        if (g_6544 > 0.02) {
            y_6547 = 35;;
            'l2: while (y_6547 < 46) {
                x_2_9153 = 80;;
                'l3: while (x_2_9153 < 89) {
                    self.f_q_836((x_2_9153 as f64), (y_6547 as f64), &li_6545, (0.3 * g_6544));
                    x_2_9153 = x_2_9153 + 1;
                }
                y_6547 = y_6547 + 1;
            }
        }
        self.f_bar_837_0(78, 34, 2, 12, &w0_6552, f64::NAN);
        self.f_bar_837_0(79, 34, 1, 12, &w1_6553, f64::NAN);
        self.f_bar_837_0(89, 34, 2, 12, &w0_6552, f64::NAN);
        self.f_bar_837_0(90, 34, 1, 12, &w1_6553, f64::NAN);
        self.f_bar_837_0(76, 36, 17, 1, &w1_6553, f64::NAN);
        self.f_bar_837_0(77, 46, 4, 1, &self.f_mx_832(&self.g_P_5835.r().d[19].get(), &sk_6551, a_6550), f64::NAN);
        self.f_bar_837_0(88, 46, 4, 1, &self.f_mx_832(&self.g_P_5835.r().d[19].get(), &sk_6551, a_6550), f64::NAN);
        i_6548 = 0;;
        'l4: while (i_6548 < self.g_HR_5821.len()) {
            m_6549 = self.g_HR_5821.get(i_6548);;
            x_3_9154 = ((l_g_NZ_5810.getf(((((m_6549[1] + 8.0) * 128.0) + m_6549[0]) - 40.0)) * 0.7) + ((m_6549[1] - 25.0) * 0.02));;
            self.f_q_836(m_6549[0], m_6549[1], &(if ((m_6549[1] < 34.0) && (x_3_9154 < (self.g_s_5834.r().d[11].get() * 1.1))) { (if (m_6549[1] > 31.0) { self.f_mx_832(&sn_6558, &self.g_P_5835.r().d[16].get(), 0.5) } else { sn_6558.clone() }) } else { (if ((m_6549[1] < 34.0) && (x_3_9154 < (0.4 * self.g_s_5834.r().d[12].get()))) { self.g_P_5835.r().d[16].get() } else { (if (tr(m_6549[3]) && (self.g_sunV_5853.get() > 0.05)) { self.f_mx_832(&K_6555.get(0), &self.g_low_5846.get(), (0.7 * self.g_sunV_5853.get())) } else { (if (tr(m_6549[3]) && (self.g_moonV_5854.get() > 0.05)) { self.f_mx_832(&K_6555.get(0), &self.g_snow_5847.get(), (0.45 * self.g_moonV_5854.get())) } else { K_6555.getf(m_6549[2]) }) }) }) }), f64::NAN);
            i_6548 = i_6548 + 1;
        }
        self.f_bar_837_0(78, 24, 12, 1, &(if (self.g_s_5834.r().d[11].get() > 0.5) { sn_6558.clone() } else { self.f_mx_832(&self.g_P_5835.r().d[12].get(), &sk_6551, a_6550) }), f64::NAN);
        x_4_9155 = 80;;
        'l5: while (x_4_9155 < 90) {
            self.f_q_836((x_4_9155 as f64), 23.0, &(if (self.g_s_5834.r().d[11].get() > 0.5) { sn_6558.clone() } else { w1_6553.clone() }), f64::NAN);
            x_4_9155 = (x_4_9155 + 4);;
        }
        if (self.g_s_5834.r().d[13].get() > 0.02) {
            i_2_9163 = 0;;
            'l6: while (i_2_9163 < 20) {
                if (self.f_hs_831_0(((i_2_9163 as f64) * 3.3)) < self.g_s_5834.r().d[13].get()) {
                    y_3_9161 = (26 + i64f(m::floor((self.f_hs_831_1((i_2_9163 * 9)) * 7.0))));;
                    self.f_q_836((84.0 + ((self.f_hs_831_1((i_2_9163 * 5)) - 0.5) * (12.0 + (((y_3_9161 - 26) as f64) * 1.4)))), (y_3_9161 as f64), &self.g_snow_5847.get(), f64::NAN);
                }
                i_2_9163 = i_2_9163 + 1;
            }
        }
        if ((self.g_s_5834.r().d[12].get() > 0.05) || (self.g_s_5834.r().d[11].get() > 0.5)) {
            x_5_9156 = 73;;
            'l7: while (x_5_9156 < 96) {
                self.f_bar_837_0(x_5_9156, 35, 1, (1 + i64f(m::floor(((2.4 * self.f_hs_831_1(x_5_9156)) * m::max(self.g_s_5834.r().d[12].get(), (self.g_s_5834.r().d[11].get() * 0.7)))))), &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[5].get(), 0.2), f64::NAN);
                x_5_9156 = (x_5_9156 + 3);;
            }
        }
        x_6_9157 = m::max(m::max(self.g_r_5839.r().get(6), (0.5 * self.g_r_5839.r().get(11))), (0.35 * self.g_r_5839.r().get(5)));;
        if (x_6_9157 > 0.05) {
            i_3_9164 = 72;;
            'l8: while (i_3_9164 < 97) {
                if (self.f_hs_831_0((i_3_9164 as f64)) < (x_6_9157 * 1.2)) {
                    y_4_9162 = 35;;
                    'l9: while (y_4_9162 < 46) {
                        if (self.f_mod_833_1(((y_4_9162 - i64f(m::floor((self.g_t_5836.get() * 24.0)))) + (i_3_9164 * 5)), 9) > 4.0) {
                            self.f_q_836((i_3_9164 as f64), (y_4_9162 as f64), &self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_snow_5847.get(), 0.6), 0.75);
                        }
                        y_4_9162 = y_4_9162 + 1;
                    }
                }
                i_3_9164 = (i_3_9164 + 3);;
            }
        }
        sw_6559 = (((self.g_s_5834.r().d[15].get() * 1.4) + (2.0 * self.f_gust_886(84.0))) + (m::sin((self.g_t_5836.get() * (1.1 + (1.6 * m::min(1.0, self.g_s_5834.r().d[15].get()))))) * (0.25 + m::min(1.0, self.g_s_5834.r().d[15].get()))));;
        x_7_9158 = (84 + i64f(m::round(self.f_clamp_828_2(sw_6559, (-2), 2))));;
        self.f_q_836(84.0, 37.0, &w1_6553, f64::NAN);
        m_3_9166 = self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[18].get(), &Arr::<f64>::of(vec![255.0, 120.0, 80.0]), 0.5), &sk_6551, (a_6550 * 0.6)), &self.g_LAMP_5858, self.g_s_5834.r().d[9].get());;
        self.f_bar_837_0((x_7_9158 - 1), 38, 3, 3, &m_3_9166, f64::NAN);
        self.f_q_836(((x_7_9158 + 1) as f64), 39.0, &self.f_mx_832(&m_3_9166, &Arr::<f64>::of(vec![240.0, 130.0, 60.0]), 0.5), f64::NAN);
        self.f_q_836((x_7_9158 as f64), 41.0, &w1_6553, f64::NAN);
        if (self.g_s_5834.r().d[9].get() > 0.02) {
            x_8_9159 = ((self.g_s_5834.r().d[9].get() * (1.0 - (self.g_wd_5840.get() * 0.55))) * (1.0 + (0.05 * m::sin((self.g_t_5836.get() * 4.0)))));;
            let _ = self.g_GL_5848.r().push(R::new(S19 { _0_: Cell::new(84.0), _1_: Cell::new(40.0), _2_: Cell::new(17.0), _3_: Cell::new(self.g_FIRE_5857), _4_: Cell::new(((0.5 + (0.2 * self.g_wn_5842.get())) * x_8_9159)) }));
            let _ = self.g_GL_5848.r().push(R::new(S19 { _0_: Cell::new(80.0), _1_: Cell::new(48.0), _2_: Cell::new(12.0), _3_: Cell::new(self.g_FIRE_5857), _4_: Cell::new((0.3 * x_8_9159)) }));
        }
    }

    fn f_lampAt_866(&self, x_6092: f64) -> f64 {
        let mut a_6093: f64 = f64::NAN;
        let mut i_6094: i64 = 0;
        let mut d_6095: f64 = f64::NAN;
        let mut d_3_8962: f64 = f64::NAN;
        a_6093 = 0.0;
        i_6094 = 0;;
        'l1: while (i_6094 < 3) {
            d_6095 = (1.0 - (m::abs((x_6092 - self.g_LAN_5832.at(i_6094)[0])) / self.g_LAN_5832.at(i_6094)[3]));;
            if (d_6095 > 0.0) {
                a_6093 = m::max(a_6093, (0.5 * d_6095));;
            }
            i_6094 = i_6094 + 1;
        }
        d_3_8962 = (1.0 - (m::abs((x_6092 - 84.0)) / 16.0));;
        return (self.g_s_5834.r().d[9].get() * m::max(a_6093, (if (d_3_8962 > 0.0) { (0.5 * d_3_8962) } else { 0.0 })));
    }

    fn f_set_867_0(&self, x_6096: f64, L_6097: f64) {
        self.g_stp_5850.set(self.g_stp_5850.get() + 1);
        self.g_toneInk_5851.set(self.f_mx_832(&self.g_ik_5845.get(), &self.g_P_5835.r().d[7].get(), 0.4));;
        self.g_toneA_5852.set(self.f_clamp_828_0(((self.g_dark_5855.get() - (self.f_lampAt_866(x_6096) * ((self.g_wn_5842.get() + (0.7 * self.g_wu_5841.get())) + (0.3 * self.g_wd_5840.get())))) - { let t0 = L_6097; if tr(t0) { t0 } else { 0.0 } }), 0.0, 0.8));;
    }

    fn f_cutOn_840(&self) {
        self.g_ton_5781.set(1);;
        self.g_bx0_5782.set(999.0);;
        self.g_by0_5784.set(999.0);;
        self.g_bx1_5783.set(-1.0);;
        self.g_by1_5785.set(-1.0);;
    }

    fn f_tn_859(&self, c_6079: &Arr<f64>) -> Arr<f64> {
        return self.f_mx_832(&c_6079, &self.g_toneInk_5851.get(), self.g_toneA_5852.get());
    }

    fn f_cutOff_841(&self, ink_6007: &Arr<f64>, ia_6008: f64, rim_6009: &Arr<f64>, ra_6010: f64, side_6011: i64) {
        let l_g_TM_5780 = self.g_TM_5780.sl();
        let l_g_TB_5779 = self.g_TB_5779.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6012: f64 = f64::NAN;
        let mut y_6013: f64 = f64::NAN;
        let mut n_6014: f64 = f64::NAN;
        let mut i_6015: f64 = f64::NAN;
        let mut x0_6016: f64 = f64::NAN;
        let mut x1_6017: f64 = f64::NAN;
        let mut y0_6018: f64 = f64::NAN;
        let mut y1_6019: f64 = f64::NAN;
        let mut y_2_8942: f64 = f64::NAN;
        let mut x_3_8944: f64 = f64::NAN;
        self.g_ton_5781.set(0);;
        if (self.g_bx1_5783.get() < 0.0) {
            return;
        }
        x0_6016 = m::max(0.0, (self.g_bx0_5782.get() - 1.0));
        x1_6017 = m::min(((128 - 1) as f64), (self.g_bx1_5783.get() + 1.0));
        y0_6018 = m::max(0.0, (self.g_by0_5784.get() - 1.0));
        y1_6019 = m::min(((64 - 1) as f64), (self.g_by1_5785.get() + 1.0));
        y_6013 = y0_6018;;
        'l1: while (y_6013 <= y1_6019) {
            x_6012 = x0_6016;;
            'l2: while (x_6012 <= x1_6017) {
                n_6014 = ((y_6013 * 128.0) + x_6012);;
                i_6015 = (n_6014 * 3.0);;
                if (l_g_TM_5780.getif(n_6014) != 0) {
                    l_g_fb_5.setf(i_6015, l_g_TB_5779.getf(i_6015));;
                    l_g_fb_5.setf((i_6015 + 1.0), l_g_TB_5779.getf((i_6015 + 1.0)));;
                    l_g_fb_5.setf((i_6015 + 2.0), l_g_TB_5779.getf((i_6015 + 2.0)));;
                    if ((ra_6010 > 0.03) && ((((x_6012 + (side_6011 as f64)) < 0.0) || ((x_6012 + (side_6011 as f64)) >= 128.0)) || !(l_g_TM_5780.getif((n_6014 + (side_6011 as f64))) != 0))) {
                        { let t0 = i_6015; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((rim_6009.get(0) - (l_g_fb_5.getif(i_6015) as f64)) * ra_6010)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (i_6015 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((rim_6009.get(1) - (l_g_fb_5.getif((i_6015 + 1.0)) as f64)) * ra_6010)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (i_6015 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((rim_6009.get(2) - (l_g_fb_5.getif((i_6015 + 2.0)) as f64)) * ra_6010)); l_g_fb_5.setf(t6, t8);  };
                    }
                } else {
                    if (((((x_6012 > 0.0) && (l_g_TM_5780.getif((n_6014 - 1.0)) != 0)) || ((x_6012 < ((128 - 1) as f64)) && (l_g_TM_5780.getif((n_6014 + 1.0)) != 0))) || ((y_6013 > 0.0) && (l_g_TM_5780.getif((n_6014 - 128.0)) != 0))) || ((y_6013 < ((64 - 1) as f64)) && (l_g_TM_5780.getif((n_6014 + 128.0)) != 0))) {
                        { let t9 = i_6015; let t10 = l_g_fb_5.getif(t9); let t11 = ((t10 as f64) + ((ink_6007.get(0) - (l_g_fb_5.getif(i_6015) as f64)) * ia_6008)); l_g_fb_5.setf(t9, t11);  };
                        { let t12 = (i_6015 + 1.0); let t13 = l_g_fb_5.getif(t12); let t14 = ((t13 as f64) + ((ink_6007.get(1) - (l_g_fb_5.getif((i_6015 + 1.0)) as f64)) * ia_6008)); l_g_fb_5.setf(t12, t14);  };
                        { let t15 = (i_6015 + 2.0); let t16 = l_g_fb_5.getif(t15); let t17 = ((t16 as f64) + ((ink_6007.get(2) - (l_g_fb_5.getif((i_6015 + 2.0)) as f64)) * ia_6008)); l_g_fb_5.setf(t15, t17);  };
                    }
                }
                x_6012 = x_6012 + 1.0;
            }
            y_6013 = y_6013 + 1.0;
        }
        y_2_8942 = self.g_by0_5784.get();;
        'l3: while (y_2_8942 <= self.g_by1_5785.get()) {
            x_3_8944 = self.g_bx0_5782.get();;
            'l4: while (x_3_8944 <= self.g_bx1_5783.get()) {
                l_g_TM_5780.setif(((y_2_8942 * 128.0) + x_3_8944), 0);;
                x_3_8944 = x_3_8944 + 1.0;
            }
            y_2_8942 = y_2_8942 + 1.0;
        }
    }

    fn f_done_868_0(&self, ia_6098: f64, x_6099: f64) {
        let mut L_6100: f64 = f64::NAN;
        let mut sd_6101: i64 = 0;
        L_6100 = m::max((self.g_sunV_5853.get() * 0.6), (self.g_s_5834.r().d[29].get() * 0.75));
        sd_6101 = (if x_6099.is_nan() { (-1) } else { (if (x_6099 < ((if (self.g_moonV_5854.get() > self.g_sunV_5853.get()) { 66 } else { 62 }) as f64)) { 1 } else { (-1) }) });
        if (L_6100 > (self.g_moonV_5854.get() * 0.5)) {
            self.f_cutOff_841(&self.g_ik_5845.get(), ia_6098, &self.g_low_5846.get(), L_6100, sd_6101);
        } else {
            self.f_cutOff_841(&self.g_ik_5845.get(), ia_6098, &self.g_snow_5847.get(), (self.g_moonV_5854.get() * 0.5), sd_6101);
        }
    }

    fn f_lantern_918(&self, n_6560: i64) {
        let mut z_6561: [f64; 4] = <[f64; 4]>::u();
        let mut S_6562: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_6563: i64 = 0;
        let mut x_6564: f64 = f64::NAN;
        let mut y_6565: f64 = f64::NAN;
        let mut m_6566: [f64; 2] = <[f64; 2]>::u();
        let mut c_6567: Arr<f64> = <Arr<f64>>::u();
        let mut st_6568: Arr<f64> = <Arr<f64>>::u();
        let mut sk_6569: Arr<f64> = <Arr<f64>>::u();
        let mut a_6570: f64 = f64::NAN;
        let mut K_6571: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fl0_6572: f64 = f64::NAN;
        let mut mo_6573: Arr<f64> = <Arr<f64>>::u();
        let mut m_3_9168: f64 = f64::NAN;
        let mut x_3_9170: f64 = f64::NAN;
        z_6561 = self.g_LAN_5832.get(n_6560);
        S_6562 = self.g_LS_5932.get(n_6560);
        y_6565 = ((z_6561[1] - (S_6562.len() as f64)) + 1.0);
        st_6568 = self.f_mx_832(&self.g_P_5835.r().d[18].get(), &self.g_low_5846.get(), (0.4 * self.g_sunV_5853.get()));
        sk_6569 = self.g_bg_5849.r().get(36);
        a_6570 = ((self.f_by_860(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.05, 0.4, 0.05, 0.1, 0.0, 0.05, 0.0, 0.0, 0.05])) * (n_6560 as f64)) * 0.6);
        K_6571 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&st_6568, &self.g_WHITE_5856, (0.2 * self.g_wd_5840.get())), self.f_mx_832(&st_6568, &self.g_P_5835.r().d[19].get(), 0.35), self.f_mx_832(&self.g_P_5835.r().d[19].get(), &self.g_ik_5845.get(), 0.08), self.f_mx_832(&st_6568, &self.g_P_5835.r().d[19].get(), 0.6)]);
        fl0_6572 = (self.g_s_5834.r().d[9].get() * (1.0 + (((0.05 + (0.12 * self.g_w_5838.r().get(11))) * m::sin(((self.g_t_5836.get() * 6.0) + ((n_6560 * 2) as f64)))) * 0.6)));
        mo_6573 = self.f_mx_832(&self.g_P_5835.r().d[14].get(), &st_6568, 0.25);
        self.f_set_867_0(z_6561[0], f64::NAN);
        self.f_cutOn_840();
        i_6563 = 0;;
        'l1: while (i_6563 < S_6562.len()) {
            m_6566 = S_6562.get(i_6563);;
            x_6564 = (-(m_6566[0]));;
            'l2: while (x_6564 <= m_6566[0]) {
                c_6567 = (if (m_6566[1] == 4.0) { (if (m::abs(x_6564) < m_6566[0]) { self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[19].get(), &self.g_ik_5845.get(), 0.45), &self.g_LAMP_5858, self.f_clamp_828_0(fl0_6572, 0.0, 1.0)) } else { K_6571.get(3) }) } else { (if (((((m_6566[1] == 0.0) && (n_6560 < 1)) && (i_6563 > 0)) && (i_6563 < 4)) && (x_6564 < (((-i_6563) + 3) as f64))) { mo_6573.clone() } else { (if ((m_6566[0] > 0.0) && same(x_6564, m_6566[0])) { K_6571.get(0) } else { (if ((x_6564 < 0.0) && (m_6566[1] < 2.0)) { self.f_mx_832(&K_6571.getf(m_6566[1]), &self.g_P_5835.r().d[19].get(), 0.35) } else { K_6571.getf(m_6566[1]) }) }) }) });;
                self.f_q_836((z_6561[0] + x_6564), (y_6565 + (i_6563 as f64)), &(if (m_6566[1] == 4.0) { self.f_mx_832(&c_6567, &sk_6569, (a_6570 * (1.0 - self.g_s_5834.r().d[9].get()))) } else { self.f_mx_832(&self.f_tn_859(&c_6567), &sk_6569, a_6570) }), f64::NAN);
                x_6564 = x_6564 + 1.0;
            }
            i_6563 = i_6563 + 1;
        }
        self.f_done_868_0((vg(&([0.6, 0.3, 0.12]), n_6560) * (1.0 - a_6570)), z_6561[0]);
        if (self.g_s_5834.r().d[11].get() > 0.25) {
            m_3_9168 = S_6562.at((if (n_6560 > 1) { 0 } else { (if (n_6560 != 0) { 1 } else { 3 }) }))[0];;
            if (n_6560 < 1) {
                self.f_bar_837_6((z_6561[0] - 4.0), (y_6565 + 2.0), 9, 1, &self.g_snow_5847.get(), f64::NAN);
                self.f_bar_837_6((z_6561[0] - 2.0), (y_6565 + 1.0), 5, 1, &self.g_snow_5847.get(), f64::NAN);
                self.f_bar_837_6((z_6561[0] - 1.0), y_6565, 3, 1, &self.g_snow_5847.get(), f64::NAN);
                self.f_bar_837_6((z_6561[0] - 3.0), (y_6565 + 8.0), 1, 1, &self.g_snow_5847.get(), f64::NAN);
                self.f_bar_837_6((z_6561[0] + 3.0), (y_6565 + 8.0), 1, 1, &self.g_snow_5847.get(), f64::NAN);
            } else {
                self.f_bar_837_4((z_6561[0] - m_3_9168), (y_6565 + ((if (n_6560 > 1) { (-1) } else { 0 }) as f64)), ((m_3_9168 * 2.0) + 1.0), 1, &self.g_snow_5847.get(), f64::NAN);
            }
        }
        if (self.g_s_5834.r().d[9].get() > 0.02) {
            x_3_9170 = (fl0_6572 * (1.0 - (self.g_wd_5840.get() * 0.6)));;
            let _ = self.g_GL_5848.r().push(R::new(S19 { _0_: Cell::new(z_6561[0]), _1_: Cell::new(z_6561[2]), _2_: Cell::new(vg(&([20.0, 12.0, 7.0]), n_6560)), _3_: Cell::new(self.g_FIRE_5857), _4_: Cell::new(((0.44 + (0.2 * self.g_wn_5842.get())) * x_3_9170)) }));
            if (n_6560 < 2) {
                let _ = self.g_GL_5848.r().push(R::new(S19 { _0_: Cell::new(((z_6561[0] + 5.0) - (n_6560 as f64))), _1_: Cell::new((z_6561[1] + 2.0)), _2_: Cell::new(vg(&([15.0, 10.0]), n_6560)), _3_: Cell::new(self.g_FIRE_5857), _4_: Cell::new((0.4 * x_3_9170)) }));
            }
        }
    }

    fn f_leafInks_899(&self, az_6404: f64) -> Arr<Arr<f64>> {
        let mut g_6405: Arr<f64> = <Arr<f64>>::u();
        g_6405 = self.g_bg_5849.r().get(20);
        return Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.f_mx_832(&self.g_P_5835.r().d[25].get(), &self.g_low_5846.get(), ((0.3 * self.g_sunV_5853.get()) + (0.4 * self.g_s_5834.r().d[29].get()))), &g_6405, az_6404), self.f_mx_832(&self.g_P_5835.r().d[26].get(), &g_6405, az_6404), self.f_mx_832(&self.g_P_5835.r().d[27].get(), &g_6405, az_6404)]);
    }

    fn f_calm_896(&self, K1_6383: &Arr<Arr<f64>>) -> Arr<Arr<f64>> {
        let mut g_6384: Arr<f64> = <Arr<f64>>::u();
        g_6384 = self.f_mx_832(&self.g_P_5835.r().d[10].get(), &self.g_bg_5849.r().get(12), 0.3);
        return Arr::<Arr<f64>>::of(vec![self.f_mx_832(&K1_6383.get(0), &g_6384, 0.45), self.f_mx_832(&K1_6383.get(1), &g_6384, 0.36), self.f_mx_832(&K1_6383.get(2), &g_6384, 0.42)]);
    }

    fn f_clamp_828_3(&self, v_5952: f64, a_5953: i64, b_5954: f64) -> f64 {
        return (if (v_5952 < (a_5953 as f64)) { (a_5953 as f64) } else { (if (v_5952 > b_5954) { b_5954 } else { v_5952 }) });
    }

    fn f_leaf_894_0(&self, x_6355: f64, y_6356: f64, a_6357: f64, L_6358: f64, c_6359: &Arr<f64>, fat_6360: i64) {
        let mut dx_6361: f64 = f64::NAN;
        let mut dy_6362: f64 = f64::NAN;
        let mut k_6363: i64 = 0;
        let mut X_6364: i64 = 0;
        let mut Y_6365: i64 = 0;
        let mut v_6366: bool = false;
        dx_6361 = m::sin(a_6357);
        dy_6362 = m::cos(a_6357);
        v_6366 = (m::abs(dy_6362) > m::abs(dx_6361));
        k_6363 = 0;;
        'l1: while ((k_6363 as f64) < L_6358) {
            X_6364 = i64f(m::round((x_6355 + (dx_6361 * (k_6363 as f64)))));;
            Y_6365 = i64f(m::round((y_6356 + (dy_6362 * (k_6363 as f64)))));;
            self.f_q_836((X_6364 as f64), (Y_6365 as f64), &c_6359, f64::NAN);
            if (((fat_6360 != 0) && (k_6363 > 0)) && ((k_6363 as f64) < (L_6358 * 0.62))) {
                if v_6366 {
                    self.f_q_836(((X_6364 + 1) as f64), (Y_6365 as f64), &c_6359, f64::NAN);
                } else {
                    self.f_q_836((X_6364 as f64), ((Y_6365 + 1) as f64), &c_6359, f64::NAN);
                }
            }
            k_6363 = k_6363 + 1;
        }
    }

    fn f_spray_895(&self, x_6367: f64, y_6368: f64, sd_6369: f64, seed_6370: f64, L_6371: f64, K_6372: &Arr<Arr<f64>>, W0_6373: f64, ld_6374: f64) {
        let mut n_6375: f64 = f64::NAN;
        let mut j_6376: i64 = 0;
        let mut a_6377: f64 = f64::NAN;
        let mut l_6378: f64 = f64::NAN;
        let mut u_6379: f64 = f64::NAN;
        let mut X_6380: f64 = f64::NAN;
        let mut Y_6381: f64 = f64::NAN;
        let mut g_6382: f64 = f64::NAN;
        let mut a_2_9081: f64 = f64::NAN;
        let mut l_3_9084: f64 = f64::NAN;
        n_6375 = (3.0 + (seed_6370 % 2.0));
        u_6379 = (self.f_hs_831_0((seed_6370 * 2.3)) * 0.3);
        X_6380 = (x_6367 + (sd_6369 * 3.0));
        Y_6381 = ((y_6368 + 1.0) - ((if (ld_6374 > (0.1 + u_6379)) { 0 } else { 1 }) as f64));
        g_6382 = ((0.16 * m::sin(((self.g_t_5836.get() * (1.3 + (2.2 * W0_6373))) + (seed_6370 * 1.3)))) * (0.5 + W0_6373));
        self.f_q_836((x_6367 + sd_6369), y_6368, &K_6372.get(2), f64::NAN);
        self.f_q_836((x_6367 + (sd_6369 * 2.0)), (i64f(m::round(Y_6381)) as f64), &K_6372.get(2), f64::NAN);
        j_6376 = 0;;
        'l1: while ((j_6376 as f64) < n_6375) {
            a_6377 = ((sd_6369 * ((1.42 - ((j_6376 as f64) * 0.62)) - (self.f_hs_831_0((seed_6370 + (j_6376 as f64))) * 0.2))) * (1.0 - (0.5 * ld_6374)));;
            a_2_9081 = ((a_6377 + ((self.f_clamp_828_3((W0_6373 * 1.25), 0, 1.4) * (1.55 - a_6377)) * 0.85)) + g_6382);;
            l_6378 = ((L_6371 - (((j_6376 % 2) as f64) * 1.4)) - (self.f_hs_831_0(((seed_6370 * 3.0) + (j_6376 as f64))) * 1.2));;
            self.f_leaf_894_0(X_6380, Y_6381, a_2_9081, l_6378, &K_6372.get((if ((((j_6376 as f64) + seed_6370) % 3.0) == 0.0) { 0 } else { (if ((j_6376 % 2) != 0) { 2 } else { 1 }) })), 1);
            if (((ld_6374 > (0.35 + u_6379)) && (self.g_s_5834.r().d[11].get() > (0.2 + (u_6379 * 2.0)))) || ((self.g_s_5834.r().d[12].get() > (0.1 + (u_6379 * 2.6))) && (j_6376 == 0))) {
                self.f_leaf_894_0(X_6380, (Y_6381 - 1.0), a_2_9081, (l_6378 * 0.7), &self.g_snow_5847.get(), 0);
            }
            j_6376 = j_6376 + 1;
        }
        if ((((self.g_r_5839.r().get(5) > 0.05) || (self.g_r_5839.r().get(6) > 0.05)) || (self.g_r_5839.r().get(8) > 0.05)) && (W0_6373 < 0.62)) {
            l_3_9084 = self.f_mod_833_0(((self.g_t_5836.get() * (0.7 + (0.4 * self.f_hs_831_0(seed_6370)))) + self.f_hs_831_0((seed_6370 * 5.0))), 1);;
            self.f_q_836((X_6380 + (sd_6369 * 2.0)), (((Y_6381 + L_6371) - 1.0) + (if (l_3_9084 < 0.4) { 0.0 } else { (((l_3_9084 - 0.4) * (l_3_9084 - 0.4)) * 60.0) })), &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[5].get(), 0.2), (m::max(m::max(self.g_r_5839.r().get(5), self.g_r_5839.r().get(6)), self.g_r_5839.r().get(8)) * self.f_clamp_828_2(((0.62 - W0_6373) * 5.0), 0, 1)));
        }
    }

    fn f_leaves_897_0(&self, i0_6385: f64, i1_6386: f64, K1_6387: &Arr<Arr<f64>>, L_6388: f64) {
        let mut i_6389: f64 = f64::NAN;
        let mut k_6390: i64 = 0;
        let mut p_6391: Ta<f64> = <Ta<f64>>::u();
        let mut z_6392: Ta<f64> = <Ta<f64>>::u();
        let mut e_6393: i64 = 0;
        let mut K_6394: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut KP_6395: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W1_6396: f64 = f64::NAN;
        let mut off_6397: i64 = 0;
        KP_6395 = self.f_calm_896(&K1_6387);
        i_6389 = i0_6385;;
        'l1: while (i_6389 < i1_6386) {
            'c1: {
                p_6391 = self.g_s_5834.r().pts_.r().getf(i_6389);;
                if !p_6391.clone().some() {
                    break 'c1;
                }
                z_6392 = self.g_CU_5827.getf(i_6389);;
                k_6390 = 0;;
                'l2: while (k_6390 < self.g_s_5834.r().pn_.r().getif(i_6389)) {
                    'c2: {
                        e_6393 = i64f(m::floor(((k_6390 as f64) / 3.0)));;
                        if ((p_6391.get((k_6390 + 1)) > 44.0) || (p_6391.get((k_6390 + 1)) < -8.0)) {
                            break 'c2;
                        }
                        K_6394 = (if (((p_6391.get((k_6390 + 1)) < 18.0) && (p_6391.get(k_6390) < 62.0)) || ((p_6391.get((k_6390 + 1)) < 9.0) && (p_6391.get(k_6390) > 96.0))) { KP_6395.clone() } else { K1_6387.clone() });;
                        W1_6396 = (self.g_s_5834.r().d[15].get() + self.f_gust_886(p_6391.get(k_6390)));;
                        off_6397 = (if (z_6392.get(2) > 6.0) { (i64f(m::floor((z_6392.get(2) * 0.4))) * (if ((e_6393 % 2) != 0) { 1 } else { (-1) })) } else { 0 });;
                        self.f_spray_895((p_6391.get(k_6390) + (off_6397 as f64)), p_6391.get((k_6390 + 1)), ((if ((e_6393 % 2) != 0) { 1 } else { (-1) }) as f64), ((i_6389 * 7.0) + (e_6393 as f64)), L_6388, &K_6394, W1_6396, self.g_s_5834.r().ld_.r().getf(i_6389));
                        if (e_6393 > 2) {
                            self.f_spray_895(((p_6391.get(k_6390) + 1.0) - (off_6397 as f64)), (p_6391.get((k_6390 + 1)) + 1.0), ((if ((e_6393 % 2) != 0) { (-1) } else { 1 }) as f64), ((i_6389 * 11.0) + (e_6393 as f64)), (L_6388 - 1.0), &K_6394, W1_6396, self.g_s_5834.r().ld_.r().getf(i_6389));
                        }
                    }
                    k_6390 = (k_6390 + 3);;
                }
            }
            i_6389 = i_6389 + 1.0;
        }
    }

    fn f_canopy_900(&self, K1_6406: &Arr<Arr<f64>>) {
        let mut i_6407: i64 = 0;
        let mut z_6408: [f64; 4] = <[f64; 4]>::u();
        let mut g_6409: f64 = f64::NAN;
        let mut K_6410: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut KP_6411: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W1_6412: f64 = f64::NAN;
        KP_6411 = self.f_calm_896(&K1_6406);
        i_6407 = 0;;
        'l1: while (i_6407 < self.g_CAN_5908.len()) {
            z_6408 = self.g_CAN_5908.get(i_6407);;
            K_6410 = (if ((z_6408[0] < 62.0) || (z_6408[0] > 97.0)) { KP_6411.clone() } else { K1_6406.clone() });;
            W1_6412 = (self.g_s_5834.r().d[15].get() + self.f_gust_886(z_6408[0]));;
            g_6409 = m::min(12.0, (W1_6412 * (6.0 + (3.0 * m::sin(((self.g_t_5836.get() * (1.0 + m::min(1.0, self.g_s_5834.r().d[15].get()))) - (z_6408[0] * 0.05)))))));;
            self.f_spray_895((z_6408[0] + g_6409), z_6408[1], z_6408[2], ((60 + (i_6407 * 3)) as f64), z_6408[3], &K_6410, W1_6412, (self.g_s_5834.r().d[14].get() * 0.6));
            self.f_spray_895(((z_6408[0] + 3.0) + g_6409), (z_6408[1] - 1.0), (-(z_6408[2])), ((61 + (i_6407 * 5)) as f64), (z_6408[3] - 1.0), &K_6410, W1_6412, (self.g_s_5834.r().d[14].get() * 0.6));
            i_6407 = i_6407 + 1;
        }
    }

    fn f_beamPow_904(&self) -> f64 {
        return (((self.g_wd_5840.get() * self.f_by_860(&Arr::<f64>::of(vec![0.95, 0.85, 0.7, 0.0, 0.1, 0.0, 0.0, 0.5, 0.0, 0.42, 0.2, 0.0]))) * (1.0 - ((0.6 * self.g_w_5838.r().get(1)) * (0.5 + (0.5 * m::sin((self.g_t_5836.get() * 0.35))))))) + (self.g_moonV_5854.get() * 0.6));
    }

    fn f_clamp_828_4(&self, v_5952: f64, a_5953: f64, b_5954: i64) -> f64 {
        return (if (v_5952 < a_5953) { a_5953 } else { (if (v_5952 > (b_5954 as f64)) { (b_5954 as f64) } else { v_5952 }) });
    }

    fn f_beamX_901(&self, i_6413: i64) -> f64 {
        return (((self.g_BE_5910.at(i_6413)[0] + (6.0 * m::sin(((self.g_t_5836.get() * 0.17) + ((i_6413 as f64) * 2.1))))) + (3.0 * m::sin(((self.g_t_5836.get() * 0.41) + (i_6413 as f64))))) + ((16.0 * self.f_clamp_828_4(self.g_s_5834.r().b_.r().get(31), (-0.2), 1)) * 0.5));
    }

    fn f_beamA_902(&self, i_6414: i64) -> f64 {
        return (self.g_BE_5910.at(i_6414)[2] * (0.66 + (0.34 * m::sin(((self.g_t_5836.get() * 0.37) + ((i_6414 as f64) * 2.4))))));
    }

    fn f_pools_906(&self, a_6435: f64, c_6436: &Arr<f64>) {
        let l_g_NZ_5810 = self.g_NZ_5810.sl();
        let mut i_6437: i64 = 0;
        let mut j_6438: i64 = 0;
        let mut x_6439: i64 = 0;
        let mut y_6440: f64 = f64::NAN;
        let mut X_6441: f64 = f64::NAN;
        let mut Y_6442: f64 = f64::NAN;
        let mut rx_6443: f64 = f64::NAN;
        let mut u_6444: f64 = f64::NAN;
        let mut h_6445: f64 = f64::NAN;
        if (a_6435 < 0.01) {
            return;
        }
        i_6437 = 0;;
        'l1: while (i_6437 < 9) {
            if (i_6437 < 6) {
                X_6441 = self.f_beamX_901(i_6437);;
                Y_6442 = (((56 + ((i_6437 % 3) * 2)) - 1) as f64);;
                rx_6443 = (self.g_BE_5910.at(i_6437)[1] * 1.35);;
                u_6444 = self.f_beamA_902(i_6437);;
            } else {
                X_6441 = (vg(&([60.0, 78.0, 98.0]), (i_6437 - 6)) + (8.0 * m::sin(((self.g_t_5836.get() * 0.21) + ((i_6437 * 2) as f64)))));;
                Y_6442 = vg(&([50.0, 60.0, 60.0]), (i_6437 - 6));;
                rx_6443 = vg(&([5.0, 8.0, 7.0]), (i_6437 - 6));;
                u_6444 = (0.7 + (0.3 * m::sin(((self.g_t_5836.get() * 0.5) + (i_6437 as f64)))));;
            }
            j_6438 = (-3);;
            'l2: while (j_6438 <= 3) {
                'c2: {
                    y_6440 = (Y_6442 + (j_6438 as f64));;
                    if ((y_6440 < 47.0) || (y_6440 > 63.0)) {
                        break 'c2;
                    }
                    h_6445 = ((rx_6443 * m::sqrt((1.0 - (((j_6438 * j_6438) as f64) / 11.0)))) + (2.4 * (self.f_hs_831_0((((j_6438 as f64) * 3.1) + (i_6437 as f64))) - 0.5)));;
                    X_6441 = (X_6441 + 0.5);;
                    x_6439 = 0.max(i64f(m::round((X_6441 - h_6445))));;
                    'l3: while ((x_6439 as f64) < m::min(128.0, (X_6441 + h_6445))) {
                        if (l_g_NZ_5810.getf((((y_6440 - 20.0) * 128.0) + (x_6439 as f64))) > 0.3) {
                            self.f_q_836((x_6439 as f64), y_6440, &c_6436, ((a_6435 * u_6444) * (if (((m::abs(((x_6439 as f64) - X_6441)) < (h_6445 * 0.6)) && (j_6438 > (-2))) && (j_6438 < 2)) { 1.0 } else { 0.55 })));
                        }
                        x_6439 = x_6439 + 1;
                    }
                }
                j_6438 = j_6438 + 1;
            }
            i_6437 = i_6437 + 1;
        }
    }

    fn f_ray_903(&self, y_6415: i64, x_6416: i64, x1_6417: i64, e0_6418: f64, r0_6419: f64, g0_6420: f64, b0_6421: f64) {
        let mut x_6416 = x_6416;
        let mut x1_6417 = x1_6417;
        let mut n_6422: i64 = 0;
        let mut d_6423: Ta<u8> = <Ta<u8>>::u();
        let mut e_6424: f64 = f64::NAN;
        d_6423 = self.g_fb_5.clone();
        if (x_6416 < 0) {
            x_6416 = 0;;
        }
        if (x1_6417 > 128) {
            x1_6417 = 128;;
        }
        'l1: while (x_6416 < x1_6417) {
            n_6422 = (((y_6415 * 128) + x_6416) * 3);;
            e_6424 = (if (y_6415 > 43) { e0_6418 } else { (e0_6418 * self.g_OPEN_5914.get(x_6416)) });;
            { let t0 = n_6422; let t1 = d_6423.geti(t0); let t2 = ((t1 as f64) + ((r0_6419 - (d_6423.geti(n_6422) as f64)) * e_6424)); d_6423.set(t0, t2);  };
            { let t3 = (n_6422 + 1); let t4 = d_6423.geti(t3); let t5 = ((t4 as f64) + ((g0_6420 - (d_6423.geti((n_6422 + 1)) as f64)) * e_6424)); d_6423.set(t3, t5);  };
            { let t6 = (n_6422 + 2); let t7 = d_6423.geti(t6); let t8 = ((t7 as f64) + ((b0_6421 - (d_6423.geti((n_6422 + 2)) as f64)) * e_6424)); d_6423.set(t6, t8);  };
            x_6416 = x_6416 + 1;
        }
    }

    fn f_shafts_905(&self, a_6425: f64, c_6426: &Arr<f64>) {
        let mut i_6427: i64 = 0;
        let mut y_6428: i64 = 0;
        let mut X_6429: f64 = f64::NAN;
        let mut X1_6430: f64 = f64::NAN;
        let mut wi_6431: f64 = f64::NAN;
        let mut e_6432: f64 = f64::NAN;
        let mut f_6433: f64 = f64::NAN;
        let mut v_6434: f64 = f64::NAN;
        if (a_6425 < 0.01) {
            return;
        }
        i_6427 = 0;;
        'l1: while (i_6427 < 6) {
            X1_6430 = self.f_beamX_901(i_6427);;
            f_6433 = (a_6425 * self.f_beamA_902(i_6427));;
            y_6428 = 0;;
            'l2: while (y_6428 < 57) {
                v_6434 = ((y_6428 as f64) / 58.0);;
                wi_6431 = ((self.g_BE_5910.at(i_6427)[1] * (0.55 + (0.45 * v_6434))) * 0.62);;
                e_6432 = (f_6433 * (1.0 - ((y_6428 as f64) / 130.0)));;
                X_6429 = self.f_lerp_829((self.g_BE_5910.at(i_6427)[0] - 34.0), X1_6430, v_6434);;
                self.f_ray_903(y_6428, i64f(m::round((X_6429 - wi_6431))), i64f(m::round((X_6429 + wi_6431))), m::min(0.66, (e_6432 * 0.7)), c_6426.get(0), c_6426.get(1), c_6426.get(2));
                self.f_ray_903(y_6428, i64f(m::round((X_6429 - (wi_6431 * 0.45)))), i64f(m::round((X_6429 + (wi_6431 * 0.5)))), m::min(0.62, (e_6432 * 0.72)), c_6426.get(0), c_6426.get(1), c_6426.get(2));
                y_6428 = y_6428 + 1;
            }
            i_6427 = i_6427 + 1;
        }
    }

    fn f_rock_913(&self, x_6507: i64, y_6508: i64, w1_6509: i64, h_6510: i64, sd_6511: i64) {
        let mut j_6512: i64 = 0;
        let mut i_6513: i64 = 0;
        let mut l_6514: i64 = 0;
        let mut rr_6515: i64 = 0;
        let mut c_6516: Arr<f64> = <Arr<f64>>::u();
        let mut st_6517: Arr<f64> = <Arr<f64>>::u();
        st_6517 = self.f_mx_832(&self.g_P_5835.r().d[18].get(), &self.g_low_5846.get(), (0.35 * self.g_sunV_5853.get()));
        j_6512 = 0;;
        'l1: while (j_6512 < h_6510) {
            l_6514 = i64f(m::round(((w1_6509 as f64) * vg(&([0.24, 0.1, 0.0, 0.0, 0.04]), 4.min(i64f(m::floor((((j_6512 * 5) as f64) / (h_6510 as f64)))))))));;
            rr_6515 = (w1_6509 - i64f(m::round(((w1_6509 as f64) * vg(&([0.36, 0.14, 0.04, 0.0, 0.0]), 4.min(i64f(m::floor((((j_6512 * 5) as f64) / (h_6510 as f64))))))))));;
            i_6513 = l_6514;;
            'l2: while (i_6513 < rr_6515) {
                c_6516 = (if ((j_6512 == 0) || ((j_6512 == 1) && ((i_6513 % 5) < 3))) { (if (self.g_s_5834.r().d[11].get() > 0.3) { self.g_snow_5847.get() } else { (if ((i_6513 % 4) == 3) { st_6517.clone() } else { self.g_P_5835.r().d[14].get() }) }) } else { (if ((if (sd_6511 > 0) { ((i_6513 as f64) > ((w1_6509 as f64) * 0.62)) } else { ((i_6513 as f64) < ((w1_6509 as f64) * 0.4)) }) && (j_6512 < (h_6510 - 1))) { st_6517.clone() } else { (if ((j_6512 > (h_6510 - 2)) || (if (sd_6511 > 0) { ((i_6513 as f64) < ((w1_6509 as f64) * 0.25)) } else { ((i_6513 as f64) > ((w1_6509 as f64) * 0.75)) })) { self.f_mx_832(&self.g_P_5835.r().d[19].get(), &self.g_ik_5845.get(), 0.15) } else { self.f_mx_832(&st_6517, &self.g_P_5835.r().d[19].get(), 0.6) }) }) });;
                self.f_q_836(((x_6507 + i_6513) as f64), ((y_6508 + j_6512) as f64), &c_6516, f64::NAN);
                i_6513 = i_6513 + 1;
            }
            j_6512 = j_6512 + 1;
        }
    }

    fn f_floorBits_914(&self) {
        self.f_rock_913(36, 50, 7, 4, 1);
        self.f_rock_913(86, 48, 8, 4, (-1));
        self.f_rock_913(107, 54, 8, 5, (-1));
        self.f_rock_913(48, 60, 6, 3, 1);
        if ((self.g_s_5834.r().d[10].get() > 0.7) && (self.g_s_5834.r().d[11].get() < 0.2)) {
            self.f_q_836(87.0, 48.0, &self.g_snow_5847.get(), f64::NAN);
            self.f_q_836(109.0, 54.0, &self.g_snow_5847.get(), f64::NAN);
        }
    }

    fn f_set_867_1(&self, x_6096: i64, L_6097: f64) {
        self.g_stp_5850.set(self.g_stp_5850.get() + 1);
        self.g_toneInk_5851.set(self.f_mx_832(&self.g_ik_5845.get(), &self.g_P_5835.r().d[7].get(), 0.4));;
        self.g_toneA_5852.set(self.f_clamp_828_0(((self.g_dark_5855.get() - (self.f_lampAt_866((x_6096 as f64)) * ((self.g_wn_5842.get() + (0.7 * self.g_wu_5841.get())) + (0.3 * self.g_wd_5840.get())))) - { let t0 = L_6097; if tr(t0) { t0 } else { 0.0 } }), 0.0, 0.8));;
    }

    fn f_done_868_1(&self, ia_6098: f64, x_6099: i64) {
        let mut L_6100: f64 = f64::NAN;
        let mut sd_6101: i64 = 0;
        L_6100 = m::max((self.g_sunV_5853.get() * 0.6), (self.g_s_5834.r().d[29].get() * 0.75));
        sd_6101 = (if false { (-1) } else { (if (x_6099 < (if (self.g_moonV_5854.get() > self.g_sunV_5853.get()) { 66 } else { 62 })) { 1 } else { (-1) }) });
        if (L_6100 > (self.g_moonV_5854.get() * 0.5)) {
            self.f_cutOff_841(&self.g_ik_5845.get(), ia_6098, &self.g_low_5846.get(), L_6100, sd_6101);
        } else {
            self.f_cutOff_841(&self.g_ik_5845.get(), ia_6098, &self.g_snow_5847.get(), (self.g_moonV_5854.get() * 0.5), sd_6101);
        }
    }

    fn f_tipper_916(&self) {
        let mut ox_6527: i64 = 0;
        let mut oy_6528: i64 = 0;
        let mut fz_6529: f64 = f64::NAN;
        let mut sp_6530: f64 = f64::NAN;
        let mut u_6531: f64 = f64::NAN;
        let mut an_6532: f64 = f64::NAN;
        let mut x_6533: i64 = 0;
        let mut y_6534: i64 = 0;
        let mut i_6535: i64 = 0;
        let mut c_6536: Arr<f64> = <Arr<f64>>::u();
        let mut st_6537: Arr<f64> = <Arr<f64>>::u();
        let mut o_6538: f64 = f64::NAN;
        let mut wa_6539: Arr<f64> = <Arr<f64>>::u();
        let mut T0_6540: Arr<f64> = <Arr<f64>>::u();
        let mut T1_6541: Arr<f64> = <Arr<f64>>::u();
        let mut T2_6542: Arr<f64> = <Arr<f64>>::u();
        let mut ts_6543: f64 = f64::NAN;
        let mut y_2_9145: i64 = 0;
        let mut y_4_9147: i64 = 0;
        let mut y_5_9148: f64 = f64::NAN;
        let mut i_2_9149: i64 = 0;
        let mut x_3_9151: i64 = 0;
        let mut x_4_9152: f64 = f64::NAN;
        ox_6527 = 28;
        oy_6528 = 2;
        fz_6529 = m::max(self.g_s_5834.r().d[11].get(), (0.8 * self.g_s_5834.r().d[12].get()));
        sp_6530 = self.f_by_860(&Arr::<f64>::of(vec![0.13, 0.15, 0.16, 0.14, 0.13, 0.24, 0.5, 0.18, 0.1, 0.05, 0.13, 0.42]));
        c_6536 = self.f_mx_832(&self.g_P_5835.r().d[6].get(), &self.g_WHITE_5856, 0.45);
        st_6537 = self.f_mx_832(&self.g_P_5835.r().d[18].get(), &self.g_low_5846.get(), (0.35 * self.g_sunV_5853.get()));
        o_6538 = (self.g_r_5839.r().get(6) + (0.7 * self.g_r_5839.r().get(11)));
        wa_6539 = self.f_mx_832(&self.g_P_5835.r().d[5].get(), &self.g_P_5835.r().d[9].get(), 0.25);
        T0_6540 = self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_P_5835.r().d[13].get(), 0.35);
        T1_6541 = self.f_mx_832(&self.g_P_5835.r().d[23].get(), &self.g_P_5835.r().d[10].get(), 0.15);
        T2_6542 = self.f_mx_832(&self.g_P_5835.r().d[24].get(), &self.g_P_5835.r().d[12].get(), 0.3);
        if (self.g_s_5834.r().d[11].get() > 0.7) {
            sp_6530 = 0.0;;
        }
        { let t0 = self.g_s_5834.get(); let t1 = t0.d[25].get(); let t2 = (t1 + (self.g_dt_5837.get() * sp_6530)); t0.d[25].set(t2);  };
        if (self.g_s_5834.r().d[25].get() >= 1.0) {
            { let t3 = self.g_s_5834.get(); let t4 = t3.d[25].get(); let t5 = (t4 - 1.0); t3.d[25].set(t5);  };
        }
        u_6531 = self.g_s_5834.r().d[25].get();;
        ts_6543 = ((1.0 - u_6531) / m::max(sp_6530, 0.05));;
        an_6532 = (if (ts_6543 > 1.7) { (0.5 - (0.1 * u_6531)) } else { (if (ts_6543 > 1.3) { self.f_lerp_829((-0.62), 0.4, ((ts_6543 - 1.3) / 0.4)) } else { (if (ts_6543 > 0.45) { (-0.62) } else { (if (ts_6543 > 0.2) { self.f_lerp_829(0.62, (-0.62), ((ts_6543 - 0.2) / 0.25)) } else { (0.5 + (0.12 * m::sin((ts_6543 * 15.0)))) }) }) }) });;
        self.f_set_867_1((74 + ox_6527), f64::NAN);
        self.f_cutOn_840();
        self.f_bar_837_0((84 + ox_6527), (36 + oy_6528), 2, 17, &T1_6541, f64::NAN);
        self.f_bar_837_0((85 + ox_6527), (36 + oy_6528), 1, 17, &T2_6542, f64::NAN);
        self.f_bar_837_0((72 + ox_6527), (38 + oy_6528), 14, 1, &T0_6540, f64::NAN);
        self.f_bar_837_0((72 + ox_6527), (39 + oy_6528), 14, 1, &T1_6541, f64::NAN);
        self.f_bar_837_0((77 + ox_6527), (38 + oy_6528), 1, 2, &T2_6542, f64::NAN);
        self.f_bar_837_0((82 + ox_6527), (38 + oy_6528), 1, 2, &T2_6542, f64::NAN);
        self.f_done_868_1(0.6, (80 + ox_6527));
        if (self.g_s_5834.r().d[11].get() > 0.3) {
            self.f_bar_837_0((72 + ox_6527), (37 + oy_6528), 14, 1, &self.g_snow_5847.get(), f64::NAN);
        }
        if (fz_6529 < 0.7) {
            y_6534 = 40;;
            'l1: while (y_6534 < (if (an_6532 > 0.0) { 44 } else { 52 })) {
                self.f_q_836(((72 + ox_6527) as f64), ((y_6534 + oy_6528) as f64), &(if (self.f_mod_833_0(((y_6534 as f64) - (self.g_t_5836.get() * 16.0)), 4) < 3.0) { c_6536.clone() } else { wa_6539.clone() }), f64::NAN);
                y_6534 = y_6534 + 1;
            }
            if (o_6538 > 0.2) {
                y_2_9145 = 40;;
                'l2: while (y_2_9145 < 51) {
                    self.f_q_836(((71 + ox_6527) as f64), ((y_2_9145 + oy_6528) as f64), &c_6536, 0.8);
                    y_2_9145 = y_2_9145 + 1;
                }
            }
        } else {
            self.f_bar_837_0((72 + ox_6527), (40 + oy_6528), 1, 3, &self.f_mx_832(&self.g_snow_5847.get(), &self.g_P_5835.r().d[4].get(), 0.2), f64::NAN);
            self.f_q_836(((73 + ox_6527) as f64), ((40 + oy_6528) as f64), &self.g_snow_5847.get(), f64::NAN);
        }
        self.f_bar_837_0((81 + ox_6527), (51 + oy_6528), 5, 2, &self.g_P_5835.r().d[19].get(), f64::NAN);
        self.f_bar_837_0((81 + ox_6527), (51 + oy_6528), 3, 1, &st_6537, f64::NAN);
        self.f_bar_837_0((79 + ox_6527), (47 + oy_6528), 1, 6, &T2_6542, f64::NAN);
        self.f_cutOn_840();
        i_6535 = (-8);;
        'l3: while (i_6535 <= 5) {
            x_6533 = ((79 + ox_6527) + i_6535);;
            y_4_9147 = i64f(m::round((((46 + oy_6528) as f64) + (((i_6535 as f64) * an_6532) * 0.86))));;
            self.f_q_836((x_6533 as f64), ((y_4_9147 - 1) as f64), &(if ((i_6535 == (-1)) || (i_6535 == 4)) { T2_6542.clone() } else { T0_6540.clone() }), f64::NAN);
            self.f_q_836((x_6533 as f64), (y_4_9147 as f64), &(if (i_6535 == (-8)) { T2_6542.clone() } else { (if (i_6535 == (-1)) { T2_6542.clone() } else { T0_6540.clone() }) }), f64::NAN);
            self.f_q_836((x_6533 as f64), ((y_4_9147 + 1) as f64), &T1_6541, f64::NAN);
            i_6535 = i_6535 + 1;
        }
        self.f_done_868_1(0.7, (79 + ox_6527));
        if (self.g_s_5834.r().d[11].get() > 0.4) {
            i_2_9149 = (-8);;
            'l4: while (i_2_9149 <= 5) {
                self.f_q_836((((79 + ox_6527) + i_2_9149) as f64), ((i64f(m::round((((46 + oy_6528) as f64) + (((i_2_9149 as f64) * an_6532) * 0.86)))) - 2) as f64), &self.g_snow_5847.get(), f64::NAN);
                i_2_9149 = i_2_9149 + 1;
            }
        }
        self.f_bar_837_0((78 + ox_6527), (46 + oy_6528), 3, 1, &self.g_P_5835.r().d[21].get(), f64::NAN);
        if (((ts_6543 < 1.4) && (ts_6543 > 0.45)) && (sp_6530 > 0.02)) {
            x_3_9151 = (70 + ox_6527);;
            self.f_bar_837_0((x_3_9151 - 2), 52, 6, 1, &self.g_WHITE_5856, 0.9);
            self.f_bar_837_0(x_3_9151, 51, 2, 1, &self.g_WHITE_5856, f64::NAN);
            self.f_q_836((((x_3_9151 - 2) as f64) - ((1.4 - ts_6543) * 3.0)), ((51 - (if (ts_6543 > 0.9) { 1 } else { 0 })) as f64), &c_6536, f64::NAN);
            self.f_q_836((((x_3_9151 + 4) as f64) + ((1.4 - ts_6543) * 2.0)), 51.0, &c_6536, f64::NAN);
        }
        if ((((ts_6543 > 0.45) || (ts_6543 < 0.45)) && (ts_6543 < 1.4)) || ((u_6531 / m::max(sp_6530, 0.05)) < 1.6)) {
            x_4_9152 = (if (ts_6543 < 1.4) { (1.4 - ts_6543) } else { (1.4 + (u_6531 / m::max(sp_6530, 0.05))) });;
            y_5_9148 = (1.0 - (x_4_9152 / 3.0));;
            if (y_5_9148 > 0.0) {
                self.f_bar_837_1((98.0 - (x_4_9152 * 5.0)), 53, 2, 1, &c_6536, y_5_9148);
                self.f_bar_837_1((98.0 + (x_4_9152 * 2.4)), 53, 2, 1, &c_6536, y_5_9148);
            }
        }
    }

    fn f_litterDraw_890(&self, up_6288: bool) {
        let l_g_PM_5818 = self.g_PM_5818.sl();
        let l_g_SMK_5820 = self.g_SMK_5820.sl();
        let mut i_6289: i64 = 0;
        let mut p_6290: Arr<f64> = <Arr<f64>>::u();
        let mut x_6291: i64 = 0;
        let mut y_6292: i64 = 0;
        let mut c_6293: Arr<f64> = <Arr<f64>>::u();
        let mut k_6294: i64 = 0;
        let mut A_6295: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k_3_9059: f64 = f64::NAN;
        let mut k_4_9060: f64 = f64::NAN;
        A_6295 = Arr::<Arr<f64>>::of(vec![self.f_mx_832(&self.g_P_5835.r().d[25].get(), &self.g_P_5835.r().d[22].get(), 0.5), self.f_mx_832(&self.g_P_5835.r().d[25].get(), &self.g_WHITE_5856, (0.25 * self.g_wd_5840.get())), self.g_P_5835.r().d[26].get(), self.f_mx_832(&self.g_P_5835.r().d[22].get(), &self.g_P_5835.r().d[25].get(), 0.2), self.g_P_5835.r().d[25].get()]);
        i_6289 = 0;;
        'l1: while (i_6289 < self.g_s_5834.r().lf_.r().len()) {
            'c1: {
                p_6290 = self.g_s_5834.r().lf_.r().get(i_6289);;
                if ((p_6290.get(7) <= 0.0) != up_6288) {
                    break 'c1;
                }
                x_6291 = i64f(m::round(p_6290.get(0)));;
                y_6292 = i64f(m::round(p_6290.get(1)));;
                c_6293 = A_6295.getf(p_6290.get(5));;
                if !up_6288 {
                    k_6294 = ((y_6292 * 128) + x_6291);;
                    if ((((((x_6291 >= 0) && (x_6291 < 128)) && (y_6292 < 64)) && (l_g_PM_5818.geti(k_6294) != 0)) && (l_g_SMK_5820.get(k_6294) > 0.0)) && (l_g_SMK_5820.get(k_6294) < 1.2)) {
                        break 'c1;
                    }
                    k_3_9059 = ((7.0 + p_6290.get(4)) - p_6290.get(7));;
                    self.f_bar_837_6((x_6291 as f64), (y_6292 as f64), (if (k_3_9059 > 1.0) { 2 } else { 1 }), 1, &c_6293, f64::NAN);
                    break 'c1;
                }
                k_4_9060 = m::sin(((p_6290.get(4) * 2.0) + (p_6290.get(1) * 0.34)));;
                self.f_q_836((x_6291 as f64), (y_6292 as f64), &c_6293, f64::NAN);
                self.f_q_836(((x_6291 + 1) as f64), ((y_6292 + (if (k_4_9060 > 0.5) { 1 } else { (if (k_4_9060 < (-0.5)) { (-1) } else { 0 }) })) as f64), &c_6293, f64::NAN);
                if ((k_4_9060 <= 0.5) && (k_4_9060 >= (-0.5))) {
                    self.f_q_836(((x_6291 + 2) as f64), (y_6292 as f64), &c_6293, f64::NAN);
                }
            }
            i_6289 = i_6289 + 1;
        }
    }

    fn f_leaves_897_1(&self, i0_6385: i64, i1_6386: i64, K1_6387: &Arr<Arr<f64>>, L_6388: f64) {
        let mut i_6389: i64 = 0;
        let mut k_6390: i64 = 0;
        let mut p_6391: Ta<f64> = <Ta<f64>>::u();
        let mut z_6392: Ta<f64> = <Ta<f64>>::u();
        let mut e_6393: i64 = 0;
        let mut K_6394: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut KP_6395: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W1_6396: f64 = f64::NAN;
        let mut off_6397: i64 = 0;
        KP_6395 = self.f_calm_896(&K1_6387);
        i_6389 = i0_6385;;
        'l1: while (i_6389 < i1_6386) {
            'c1: {
                p_6391 = self.g_s_5834.r().pts_.r().get(i_6389);;
                if !p_6391.clone().some() {
                    break 'c1;
                }
                z_6392 = self.g_CU_5827.get(i_6389);;
                k_6390 = 0;;
                'l2: while (k_6390 < self.g_s_5834.r().pn_.r().geti(i_6389)) {
                    'c2: {
                        e_6393 = i64f(m::floor(((k_6390 as f64) / 3.0)));;
                        if ((p_6391.get((k_6390 + 1)) > 44.0) || (p_6391.get((k_6390 + 1)) < -8.0)) {
                            break 'c2;
                        }
                        K_6394 = (if (((p_6391.get((k_6390 + 1)) < 18.0) && (p_6391.get(k_6390) < 62.0)) || ((p_6391.get((k_6390 + 1)) < 9.0) && (p_6391.get(k_6390) > 96.0))) { KP_6395.clone() } else { K1_6387.clone() });;
                        W1_6396 = (self.g_s_5834.r().d[15].get() + self.f_gust_886(p_6391.get(k_6390)));;
                        off_6397 = (if (z_6392.get(2) > 6.0) { (i64f(m::floor((z_6392.get(2) * 0.4))) * (if ((e_6393 % 2) != 0) { 1 } else { (-1) })) } else { 0 });;
                        self.f_spray_895((p_6391.get(k_6390) + (off_6397 as f64)), p_6391.get((k_6390 + 1)), ((if ((e_6393 % 2) != 0) { 1 } else { (-1) }) as f64), (((i_6389 * 7) + e_6393) as f64), L_6388, &K_6394, W1_6396, self.g_s_5834.r().ld_.r().get(i_6389));
                        if (e_6393 > 2) {
                            self.f_spray_895(((p_6391.get(k_6390) + 1.0) - (off_6397 as f64)), (p_6391.get((k_6390 + 1)) + 1.0), ((if ((e_6393 % 2) != 0) { (-1) } else { 1 }) as f64), (((i_6389 * 11) + e_6393) as f64), (L_6388 - 1.0), &K_6394, W1_6396, self.g_s_5834.r().ld_.r().get(i_6389));
                        }
                    }
                    k_6390 = (k_6390 + 3);;
                }
            }
            i_6389 = i_6389 + 1;
        }
    }

    fn f_leaf_894_1(&self, x_6355: f64, y_6356: i64, a_6357: f64, L_6358: i64, c_6359: &Arr<f64>, fat_6360: i64) {
        let mut dx_6361: f64 = f64::NAN;
        let mut dy_6362: f64 = f64::NAN;
        let mut k_6363: i64 = 0;
        let mut X_6364: i64 = 0;
        let mut Y_6365: i64 = 0;
        let mut v_6366: bool = false;
        dx_6361 = m::sin(a_6357);
        dy_6362 = m::cos(a_6357);
        v_6366 = (m::abs(dy_6362) > m::abs(dx_6361));
        k_6363 = 0;;
        'l1: while (k_6363 < L_6358) {
            X_6364 = i64f(m::round((x_6355 + (dx_6361 * (k_6363 as f64)))));;
            Y_6365 = i64f(m::round(((y_6356 as f64) + (dy_6362 * (k_6363 as f64)))));;
            self.f_q_836((X_6364 as f64), (Y_6365 as f64), &c_6359, f64::NAN);
            if (((fat_6360 != 0) && (k_6363 > 0)) && ((k_6363 as f64) < ((L_6358 as f64) * 0.62))) {
                if v_6366 {
                    self.f_q_836(((X_6364 + 1) as f64), (Y_6365 as f64), &c_6359, f64::NAN);
                } else {
                    self.f_q_836((X_6364 as f64), ((Y_6365 + 1) as f64), &c_6359, f64::NAN);
                }
            }
            k_6363 = k_6363 + 1;
        }
    }

    fn f_leaf_894_2(&self, x_6355: f64, y_6356: i64, a_6357: f64, L_6358: f64, c_6359: &Arr<f64>, fat_6360: i64) {
        let mut dx_6361: f64 = f64::NAN;
        let mut dy_6362: f64 = f64::NAN;
        let mut k_6363: i64 = 0;
        let mut X_6364: i64 = 0;
        let mut Y_6365: i64 = 0;
        let mut v_6366: bool = false;
        dx_6361 = m::sin(a_6357);
        dy_6362 = m::cos(a_6357);
        v_6366 = (m::abs(dy_6362) > m::abs(dx_6361));
        k_6363 = 0;;
        'l1: while ((k_6363 as f64) < L_6358) {
            X_6364 = i64f(m::round((x_6355 + (dx_6361 * (k_6363 as f64)))));;
            Y_6365 = i64f(m::round(((y_6356 as f64) + (dy_6362 * (k_6363 as f64)))));;
            self.f_q_836((X_6364 as f64), (Y_6365 as f64), &c_6359, f64::NAN);
            if (((fat_6360 != 0) && (k_6363 > 0)) && ((k_6363 as f64) < (L_6358 * 0.62))) {
                if v_6366 {
                    self.f_q_836(((X_6364 + 1) as f64), (Y_6365 as f64), &c_6359, f64::NAN);
                } else {
                    self.f_q_836((X_6364 as f64), ((Y_6365 + 1) as f64), &c_6359, f64::NAN);
                }
            }
            k_6363 = k_6363 + 1;
        }
    }

    fn f_dwarf_915(&self, x_6518: f64, y_6519: i64, n_6520: i64, sd_6521: i64, L_6522: i64, K_6523: &Arr<Arr<f64>>) {
        let mut j_6524: i64 = 0;
        let mut a_6525: f64 = f64::NAN;
        let mut b_6526: f64 = f64::NAN;
        let mut a_2_9142: f64 = f64::NAN;
        let mut a_3_9143: f64 = f64::NAN;
        b_6526 = m::min(1.0, (self.g_s_5834.r().d[15].get() + self.f_gust_886(x_6518)));
        j_6524 = 0;;
        'l1: while (j_6524 < n_6520) {
            a_6525 = ((self.f_lerp_829((-2.5), 2.3, (if (n_6520 > 1) { ((j_6524 as f64) / ((n_6520 - 1) as f64)) } else { 0.0 })) + (0.3 * self.f_hs_831_0((x_6518 + (j_6524 as f64))))) + (0.12 * m::sin(((self.g_t_5836.get() * (1.1 + (b_6526 * 2.0))) + (j_6524 as f64)))));;
            a_2_9142 = ((((if (a_6525 < 0.0) { (-1) } else { 1 }) as f64) * (std::f64::consts::PI - (m::abs(a_6525) * 0.72))) * 1.0);;
            a_3_9143 = (a_2_9142 * 0.95);;
            a_3_9143 = (a_3_9143 + ((if (a_3_9143 < 0.0) { 0.5 } else { (-0.2) }) * b_6526));;
            self.f_leaf_894_1((x_6518 + (((j_6524 as f64) * 1.5) * (sd_6521 as f64))), (y_6519 - (j_6524 % 2)), a_3_9143, (L_6522 - (j_6524 % 3)), &K_6523.get((j_6524 % 3)), 1);
            if ((self.g_s_5834.r().d[11].get() > 0.5) && ((j_6524 % 2) != 0)) {
                self.f_leaf_894_2((x_6518 + (((j_6524 as f64) * 1.5) * (sd_6521 as f64))), ((y_6519 - 1) - (j_6524 % 2)), a_3_9143, ((L_6522 as f64) * 0.6), &self.g_snow_5847.get(), 0);
            }
            j_6524 = j_6524 + 1;
        }
    }

    fn f_leaves_897_2(&self, i0_6385: f64, i1_6386: i64, K1_6387: &Arr<Arr<f64>>, L_6388: f64) {
        let mut i_6389: f64 = f64::NAN;
        let mut k_6390: i64 = 0;
        let mut p_6391: Ta<f64> = <Ta<f64>>::u();
        let mut z_6392: Ta<f64> = <Ta<f64>>::u();
        let mut e_6393: i64 = 0;
        let mut K_6394: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut KP_6395: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut W1_6396: f64 = f64::NAN;
        let mut off_6397: i64 = 0;
        KP_6395 = self.f_calm_896(&K1_6387);
        i_6389 = i0_6385;;
        'l1: while (i_6389 < (i1_6386 as f64)) {
            'c1: {
                p_6391 = self.g_s_5834.r().pts_.r().getf(i_6389);;
                if !p_6391.clone().some() {
                    break 'c1;
                }
                z_6392 = self.g_CU_5827.getf(i_6389);;
                k_6390 = 0;;
                'l2: while (k_6390 < self.g_s_5834.r().pn_.r().getif(i_6389)) {
                    'c2: {
                        e_6393 = i64f(m::floor(((k_6390 as f64) / 3.0)));;
                        if ((p_6391.get((k_6390 + 1)) > 44.0) || (p_6391.get((k_6390 + 1)) < -8.0)) {
                            break 'c2;
                        }
                        K_6394 = (if (((p_6391.get((k_6390 + 1)) < 18.0) && (p_6391.get(k_6390) < 62.0)) || ((p_6391.get((k_6390 + 1)) < 9.0) && (p_6391.get(k_6390) > 96.0))) { KP_6395.clone() } else { K1_6387.clone() });;
                        W1_6396 = (self.g_s_5834.r().d[15].get() + self.f_gust_886(p_6391.get(k_6390)));;
                        off_6397 = (if (z_6392.get(2) > 6.0) { (i64f(m::floor((z_6392.get(2) * 0.4))) * (if ((e_6393 % 2) != 0) { 1 } else { (-1) })) } else { 0 });;
                        self.f_spray_895((p_6391.get(k_6390) + (off_6397 as f64)), p_6391.get((k_6390 + 1)), ((if ((e_6393 % 2) != 0) { 1 } else { (-1) }) as f64), ((i_6389 * 7.0) + (e_6393 as f64)), L_6388, &K_6394, W1_6396, self.g_s_5834.r().ld_.r().getf(i_6389));
                        if (e_6393 > 2) {
                            self.f_spray_895(((p_6391.get(k_6390) + 1.0) - (off_6397 as f64)), (p_6391.get((k_6390 + 1)) + 1.0), ((if ((e_6393 % 2) != 0) { (-1) } else { 1 }) as f64), ((i_6389 * 11.0) + (e_6393 as f64)), (L_6388 - 1.0), &K_6394, W1_6396, self.g_s_5834.r().ld_.r().getf(i_6389));
                        }
                    }
                    k_6390 = (k_6390 + 3);;
                }
            }
            i_6389 = i_6389 + 1.0;
        }
    }

    fn f_sm_830_2(&self, p_5958: f64, a_5959: f64, b_5960: f64) -> f64 {
        let mut t_5961: f64 = f64::NAN;
        t_5961 = self.f_clamp_828_2(((p_5958 - a_5959) / (b_5960 - a_5959)), 0, 1);
        return ((t_5961 * t_5961) * (3.0 - (2.0 * t_5961)));
    }

    fn f_live_920(&self, id_6580: Sym, qn_6581: f64) -> bool {
        return ((qn_6581 > 0.01) || (self.g_s_5834.r().LV_.r().get((id_6580.0 as f64)) >= (self.g_s_5834.r().d[33].get() - 1.0)));
    }

    fn f_drops_919_0(&self, id_6574: Sym, i_6575: i64, lap_6576: i64, qn_6577: f64) -> f64 {
        let mut a_6578: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6579: Arr<f64> = <Arr<f64>>::u();
        a_6578 = { let t0 = self.g_s_5834.r().DF_.r().get((id_6574.0 as f64)); if t0.some() { t0 } else { { let t1 = (self.g_s_5834.r().DF_.get()); let t2 = id_6574; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6579 = a_6578.get(i_6575);
        if !e_6579.clone().some() {
            e_6579 = { let t4 = i_6575; let t5 = Arr::<f64>::of(vec![(lap_6576 as f64), ({ let t6 = (self.g_s_5834.r().d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6575 as f64) * 5.3) + 2.0)) < qn_6577) } else { t6 } } as i64 as f64)]); a_6578.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6579.get(0) != (lap_6576 as f64)) {
                e_6579.set(0, (lap_6576 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6575 as f64) * 5.3) + 2.0) + ((lap_6576 as f64) * 0.7))) < qn_6577) as i64 as f64); e_6579.set(1, t7); };
            }
        }
        if tr(e_6579.get(1)) {
            self.g_s_5834.r().LV_.r().set((id_6574.0 as f64), self.g_s_5834.r().d[33].get());;
        }
        return e_6579.get(1);
    }

    fn f_flying_928(&self) {
        let mut a_6646: f64 = f64::NAN;
        let mut i_6647: i64 = 0;
        let mut u_6648: f64 = f64::NAN;
        let mut l_6649: i64 = 0;
        let mut x_6650: f64 = f64::NAN;
        let mut y_6651: f64 = f64::NAN;
        let mut c_6652: Arr<f64> = <Arr<f64>>::u();
        let mut W0_6653: f64 = f64::NAN;
        let mut sp_6654: f64 = f64::NAN;
        let mut k_6655: i64 = 0;
        let mut n_6656: i64 = 0;
        let mut x_2_9213: i64 = 0;
        let mut y_2_9215: i64 = 0;
        a_6646 = (0.16 + (1.1 * self.f_sm_830_2(self.g_s_5834.r().d[15].get(), 0.2, 0.8)));
        W0_6653 = self.g_s_5834.r().d[15].get();
        n_6656 = 34;
        if (self.g_s_5834.r().d[11].get() > 0.5) {
            a_6646 = 0.05;;
        }
        i_6647 = 0;;
        'l1: while (i_6647 < n_6656) {
            'c1: {
                sp_6654 = (if (i_6647 < 9) { (0.07 + (0.012 * ((i_6647 % 4) as f64))) } else { (0.5 + (((i_6647 % 5) as f64) * 0.05)) });;
                if (((i_6647 > 8) && (W0_6653 < 0.2)) && !self.f_live_920(Sym(152), 0.0)) {
                    break 'l1;
                }
                u_6648 = ((self.g_s_5834.r().d[24].get() * sp_6654) + ((i_6647 as f64) * 0.618));;
                l_6649 = i64f(m::floor(u_6648));;
                if !tr(self.f_drops_919_0(Sym(152), i_6647, l_6649, (if (i_6647 < 9) { (0.5 + a_6646) } else { (a_6646 - 0.25) }))) {
                    break 'c1;
                }
                u_6648 = (u_6648 - (l_6649 as f64));;
                if (i_6647 < 9) {
                    x_6650 = (((self.f_hs_831_1(((i_6647 * 5) + l_6649)) * 120.0) + (5.0 * m::sin(((u_6648 * 14.0) + (i_6647 as f64))))) + ((u_6648 * W0_6653) * 50.0));;
                    y_6651 = ((u_6648 * 66.0) - 3.0);;
                    k_6655 = (if (m::cos(((u_6648 * 14.0) + (i_6647 as f64))) > 0.0) { 1 } else { (-1) });;
                } else {
                    x_6650 = ((u_6648 * 150.0) - 12.0);;
                    y_6651 = (((6.0 + (self.f_hs_831_0((((i_6647 * 3) as f64) + ((l_6649 as f64) * 1.7))) * 46.0)) + (5.0 * m::sin(((u_6648 * 9.0) + (i_6647 as f64))))) + (u_6648 * 8.0));;
                    k_6655 = (if (m::sin(((u_6648 * 40.0) + ((i_6647 * 2) as f64))) > 0.0) { 1 } else { (-1) });;
                }
                c_6652 = (if ((i_6647 % 3) != 0) { self.f_mx_832(&self.g_P_5835.r().d[25].get(), &self.g_P_5835.r().d[22].get(), 0.35) } else { self.g_P_5835.r().d[26].get() });;
                x_2_9213 = i64f(m::round(x_6650));;
                y_2_9215 = i64f(m::round(y_6651));;
                self.f_q_836((x_2_9213 as f64), (y_2_9215 as f64), &c_6652, f64::NAN);
                if (k_6655 > 0) {
                    self.f_q_836(((x_2_9213 + 1) as f64), (y_2_9215 as f64), &c_6652, f64::NAN);
                    self.f_q_836(((x_2_9213 + 2) as f64), (y_2_9215 as f64), &c_6652, f64::NAN);
                } else {
                    self.f_q_836(((x_2_9213 + 1) as f64), ((y_2_9215 + 1) as f64), &c_6652, f64::NAN);
                }
            }
            i_6647 = i_6647 + 1;
        }
    }

    fn f_shade_932(&self, a_6671: f64) {
        let l_g_SKY_5946 = self.g_SKY_5946.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6672: i64 = 0;
        let mut y_6673: i64 = 0;
        let mut v_6674: f64 = f64::NAN;
        let mut n_6675: i64 = 0;
        let mut k_6676: i64 = 0;
        k_6676 = 0;;
        'l1: while (k_6676 <= 1580) {
            { let t0 = k_6676; let t1 = (self.f_sm_830_2(m::sin((((((k_6676 as f64) / 10.0) - self.g_s_5834.r().d[23].get()) * 6.283185307179586) / 116.0)), (-0.05), 0.2) * a_6671); self.g_SV_5945.set(t0, t1); };
            k_6676 = k_6676 + 1;
        }
        y_6673 = 0;;
        'l2: while (y_6673 < 64) {
            x_6672 = 0;;
            'l3: while (x_6672 < 128) {
                'c3: {
                    if (l_g_SKY_5946.geti(((y_6673 * 128) + x_6672)) != 0) {
                        break 'c3;
                    }
                    v_6674 = self.g_SV_5945.get(((10 * x_6672) + (9 * 0.max((y_6673 - 34)))));;
                    if (v_6674 < 0.01) {
                        break 'c3;
                    }
                    n_6675 = (((y_6673 * 128) + x_6672) * 3);;
                    { let t2 = n_6675; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * (1.0 - (v_6674 * 1.05))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (n_6675 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_6674 * 0.9))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (n_6675 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (1.0 - (v_6674 * 0.66))); l_g_fb_5.set(t8, t10);  };
                }
                x_6672 = x_6672 + 1;
            }
            y_6673 = y_6673 + 1;
        }
    }

    fn f_glo_842_2(&self, cx_6020: f64, cy_6021: f64, r_6022: f64, c_6023: [f64; 3], a_6024: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_6025: Ta<f32> = <Ta<f32>>::u();
        let mut n_6026: f64 = f64::NAN;
        let mut x_6027: f64 = f64::NAN;
        let mut y_6028: f64 = f64::NAN;
        let mut d_6029: f64 = f64::NAN;
        let mut i_6030: f64 = f64::NAN;
        let mut cx_2_8947: i64 = 0;
        let mut cy_2_8948: i64 = 0;
        let mut y_3_8950: f64 = f64::NAN;
        let mut x_3_8952: f64 = f64::NAN;
        let mut d_3_8954: f64 = f64::NAN;
        cx_2_8947 = i64f(m::round(cx_6020));;
        cy_2_8948 = i64f(m::round(cy_6021));;
        g_6025 = self.g_GM_5792.get(r_6022);
        n_6026 = ((2.0 * r_6022) + 1.0);
        if (a_6024 <= 0.01) {
            return;
        }
        if !g_6025.clone().some() {
            g_6025 = { let t0 = r_6022; let t1 = Ta::<f32>::new((n_6026 * n_6026)); self.g_GM_5792.set(t0, t1.clone()); t1 };;
            y_6028 = (-r_6022);;
            'l1: while (y_6028 <= r_6022) {
                x_6027 = (-r_6022);;
                'l2: while (x_6027 <= r_6022) {
                    d_6029 = m::max(0.0, (1.0 - (m::sqrt(((x_6027 * x_6027) + (y_6028 * y_6028))) / r_6022)));;
                    g_6025.setf(((((y_6028 + r_6022) * n_6026) + x_6027) + r_6022), ((d_6029 * d_6029) * (1.6 - (0.6 * d_6029))));;
                    x_6027 = x_6027 + 1.0;
                }
                y_6028 = y_6028 + 1.0;
            }
        }
        y_3_8950 = m::max(0.0, ((cy_2_8948 as f64) - r_6022));;
        'l3: while (y_3_8950 <= m::min(((64 - 1) as f64), ((cy_2_8948 as f64) + r_6022))) {
            x_3_8952 = m::max(0.0, ((cx_2_8947 as f64) - r_6022));;
            'l4: while (x_3_8952 <= m::min(((128 - 1) as f64), ((cx_2_8947 as f64) + r_6022))) {
                'c4: {
                    d_3_8954 = (g_6025.getf(((((((y_3_8950 - (cy_2_8948 as f64)) + r_6022) * n_6026) + x_3_8952) - (cx_2_8947 as f64)) + r_6022)) * a_6024);;
                    if !tr(d_3_8954) {
                        break 'c4;
                    }
                    i_6030 = (((y_3_8950 * 128.0) + x_3_8952) * 3.0);;
                    { let t2 = i_6030; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_6023[0] * d_3_8954) * (1.0 - ((l_g_fb_5.getif(i_6030) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_6030 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_6023[1] * d_3_8954) * (1.0 - ((l_g_fb_5.getif((i_6030 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_6030 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_6023[2] * d_3_8954) * (1.0 - ((l_g_fb_5.getif((i_6030 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8952 = x_3_8952 + 1.0;
            }
            y_3_8950 = y_3_8950 + 1.0;
        }
    }

    fn f_fRain_921(&self, pale_6582: &Arr<f64>, dk_6583: &Arr<f64>) {
        let mut i_6584: i64 = 0;
        let mut j_6585: i64 = 0;
        let mut u_6586: f64 = f64::NAN;
        let mut l_6587: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut y_6589: i64 = 0;
        let mut v_6590: i64 = 0;
        i_6584 = 0;;
        'l1: while (i_6584 < 70) {
            'c1: {
                v_6590 = (if ((i_6584 % 2) != 0) { 70 } else { 58 });;
                u_6586 = (((self.g_t_5836.get() * (v_6590 as f64)) / 86.0) + (((i_6584 as f64) * 0.618034) % 1.0));;
                l_6587 = i64f(m::floor(u_6586));;
                if !tr(self.f_drops_919_0(Sym(133), i_6584, l_6587, self.g_r_5839.r().get(5))) {
                    break 'c1;
                }
                y_6589 = (i64f(m::floor(((u_6586 - (l_6587 as f64)) * 86.0))) - 14);;
                x_6588 = i64f(m::floor((((self.f_hs_831_0((((i_6584 as f64) * 1.9) + ((l_6587 as f64) * 3.7))) * 150.0) - 22.0) + (((y_6589 + 14) as f64) * 0.26))));;
                if (y_6589 > (62 - ((i_6584 * 7) % 14))) {
                    break 'c1;
                }
                j_6585 = 0;;
                'l2: while (j_6585 < 8) {
                    self.f_q_836(((x_6588 + i64f(m::floor(((j_6585 as f64) * 0.26)))) as f64), ((y_6589 + j_6585) as f64), &(if ((i_6584 % 2) != 0) { pale_6582.clone() } else { dk_6583.clone() }), (if ((i_6584 % 2) != 0) { 0.6 } else { 0.4 }));
                    j_6585 = j_6585 + 1;
                }
            }
            i_6584 = i_6584 + 1;
        }
    }

    fn f_fPour_922(&self, pale_6592: &Arr<f64>, dk_6593: &Arr<f64>) {
        let mut i_6594: i64 = 0;
        let mut j_6595: i64 = 0;
        let mut u_6596: f64 = f64::NAN;
        let mut l_6597: i64 = 0;
        let mut x_6598: i64 = 0;
        let mut y_6599: i64 = 0;
        let mut v_6600: i64 = 0;
        i_6594 = 0;;
        'l1: while (i_6594 < 120) {
            'c1: {
                v_6600 = (if ((i_6594 % 3) != 0) { 104 } else { 84 });;
                u_6596 = (((self.g_t_5836.get() * (v_6600 as f64)) / 90.0) + (((i_6594 as f64) * 0.618034) % 1.0));;
                l_6597 = i64f(m::floor(u_6596));;
                if !tr(self.f_drops_919_0(Sym(153), i_6594, l_6597, self.g_r_5839.r().get(6))) {
                    break 'c1;
                }
                y_6599 = (i64f(m::floor(((u_6596 - (l_6597 as f64)) * 90.0))) - 14);;
                x_6598 = i64f(m::floor((self.f_hs_831_0((((i_6594 as f64) * 1.9) + ((l_6597 as f64) * 3.7))) * 128.0)));;
                j_6595 = 0;;
                'l2: while (j_6595 < (if ((i_6594 % 3) != 0) { 13 } else { 8 })) {
                    if ((y_6599 + j_6595) < (63 - ((i_6594 * 5) % 14))) {
                        self.f_q_836((x_6598 as f64), ((y_6599 + j_6595) as f64), &(if ((i_6594 % 3) != 0) { pale_6592.clone() } else { dk_6593.clone() }), (if ((i_6594 % 3) != 0) { 0.5 } else { 0.3 }));
                    }
                    j_6595 = j_6595 + 1;
                }
                if ((y_6599 > 44) && ((i_6594 % 3) != 0)) {
                    self.f_q_836(((x_6598 - 1) as f64), ((60 - ((i_6594 * 5) % 12)) as f64), &pale_6592, 0.8);
                    self.f_q_836(((x_6598 + 1) as f64), ((60 - ((i_6594 * 5) % 12)) as f64), &pale_6592, 0.8);
                }
            }
            i_6594 = i_6594 + 1;
        }
    }

    fn f_fGale_923(&self, pale_6602: &Arr<f64>, dk_6603: &Arr<f64>) {
        let mut i_6604: i64 = 0;
        let mut j_6605: i64 = 0;
        let mut u_6606: f64 = f64::NAN;
        let mut l_6607: i64 = 0;
        let mut x_6608: i64 = 0;
        let mut y_6609: i64 = 0;
        let mut v_6610: i64 = 0;
        i_6604 = 0;;
        'l1: while (i_6604 < 90) {
            'c1: {
                v_6610 = (if ((i_6604 % 3) != 0) { 92 } else { 76 });;
                u_6606 = (((self.g_t_5836.get() * (v_6610 as f64)) / 88.0) + (((i_6604 as f64) * 0.618034) % 1.0));;
                l_6607 = i64f(m::floor(u_6606));;
                if !tr(self.f_drops_919_0(Sym(154), i_6604, l_6607, self.g_r_5839.r().get(11))) {
                    break 'c1;
                }
                y_6609 = (i64f(m::floor(((u_6606 - (l_6607 as f64)) * 88.0))) - 14);;
                x_6608 = i64f(m::floor((((self.f_hs_831_0((((i_6604 as f64) * 1.9) + ((l_6607 as f64) * 3.7))) * 220.0) - 96.0) + (((y_6609 + 14) as f64) * 1.2))));;
                if (y_6609 > (62 - ((i_6604 * 7) % 14))) {
                    break 'c1;
                }
                j_6605 = 0;;
                'l2: while (j_6605 < 8) {
                    self.f_q_836(((x_6608 + i64f(m::floor(((j_6605 as f64) * 1.2)))) as f64), ((y_6609 + j_6605) as f64), &(if ((i_6604 % 3) != 0) { pale_6602.clone() } else { dk_6603.clone() }), (if ((i_6604 % 3) != 0) { 0.5 } else { 0.4 }));
                    j_6605 = j_6605 + 1;
                }
            }
            i_6604 = i_6604 + 1;
        }
    }

    fn f_fHail_924(&self, pale_6612: &Arr<f64>, dk_6613: &Arr<f64>) {
        let mut i_6614: i64 = 0;
        let mut j_6615: f64 = f64::NAN;
        let mut u_6616: f64 = f64::NAN;
        let mut l_6617: i64 = 0;
        let mut x_6618: f64 = f64::NAN;
        let mut y_6619: f64 = f64::NAN;
        let mut v_6620: f64 = f64::NAN;
        let mut a_6621: f64 = f64::NAN;
        let mut u_2_9190: f64 = f64::NAN;
        i_6614 = 0;;
        'l1: while (i_6614 < 50) {
            'c1: {
                u_6616 = ((self.g_t_5836.get() * (0.95 + (((i_6614 % 5) as f64) * 0.06))) + (((i_6614 as f64) * 0.618034) % 1.0));;
                l_6617 = i64f(m::floor(u_6616));;
                if !tr(self.f_drops_919_0(Sym(155), i_6614, l_6617, self.g_r_5839.r().get(7))) {
                    break 'c1;
                }
                u_6616 = (u_6616 - (l_6617 as f64));;
                x_6618 = ((self.f_hs_831_0((((i_6614 as f64) * 1.9) + ((l_6617 as f64) * 3.7))) * 134.0) - 6.0);;
                y_6619 = (if ((x_6618 > 88.0) && (x_6618 < 120.0)) { (20.0 + (self.f_hs_831_0((((i_6614 as f64) * 2.3) + (l_6617 as f64))) * 11.0)) } else { (50.0 + (self.f_hs_831_0((((i_6614 as f64) * 2.3) + (l_6617 as f64))) * 12.0)) });;
                v_6620 = 0.62;;
                if (u_6616 < v_6620) {
                    a_6621 = (-4.0 + (((y_6619 + 3.0) * u_6616) / v_6620));;
                    j_6615 = (x_6618 + ((5.0 * u_6616) / v_6620));;
                } else {
                    u_2_9190 = ((u_6616 - v_6620) / (1.0 - v_6620));;
                    a_6621 = ((y_6619 - 1.0) - (((((7 * 4) as f64) * u_2_9190) * (1.0 - u_2_9190)) * (0.6 + (0.6 * self.f_hs_831_1(i_6614)))));;
                    j_6615 = ((x_6618 + 5.0) + (((self.f_hs_831_1(((i_6614 * 3) + l_6617)) - 0.4) * 9.0) * u_2_9190));;
                }
                self.f_bar_837_6(j_6615, a_6621, 2, 2, &pale_6612, f64::NAN);
            }
            i_6614 = i_6614 + 1;
        }
    }

    fn f_fSleet_925(&self, pale_6622: &Arr<f64>, dk_6623: &Arr<f64>) {
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut u_6626: f64 = f64::NAN;
        let mut l_6627: i64 = 0;
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut v_6630: i64 = 0;
        i_6624 = 0;;
        'l1: while (i_6624 < 70) {
            'c1: {
                v_6630 = (if ((i_6624 % 2) != 0) { 40 } else { 54 });;
                u_6626 = (((self.g_t_5836.get() * (v_6630 as f64)) / 84.0) + (((i_6624 as f64) * 0.618034) % 1.0));;
                l_6627 = i64f(m::floor(u_6626));;
                if !tr(self.f_drops_919_0(Sym(156), i_6624, l_6627, self.g_r_5839.r().get(8))) {
                    break 'c1;
                }
                y_6629 = (i64f(m::floor(((u_6626 - (l_6627 as f64)) * 84.0))) - 10);;
                x_6628 = i64f(m::floor((((self.f_hs_831_0((((i_6624 as f64) * 1.9) + ((l_6627 as f64) * 3.7))) * 160.0) - 32.0) + (((y_6629 + 10) as f64) * 0.4))));;
                if (y_6629 > (61 - ((i_6624 * 7) % 14))) {
                    break 'c1;
                }
                if ((i_6624 % 2) != 0) {
                    self.f_q_836((x_6628 as f64), (y_6629 as f64), &pale_6622, 0.9);
                    self.f_q_836(((x_6628 + 1) as f64), (y_6629 as f64), &pale_6622, 0.9);
                    self.f_q_836(((x_6628 + 1) as f64), ((y_6629 + 1) as f64), &pale_6622, 0.7);
                } else {
                    j_6625 = 0;;
                    'l2: while (j_6625 < 4) {
                        self.f_q_836(((x_6628 + i64f(m::floor(((j_6625 as f64) * 0.5)))) as f64), ((y_6629 + j_6625) as f64), &pale_6622, 0.55);
                        j_6625 = j_6625 + 1;
                    }
                }
            }
            i_6624 = i_6624 + 1;
        }
    }

    fn f_fSnow_926(&self, pale_6632: &Arr<f64>, dk_6633: &Arr<f64>) {
        let mut i_6634: i64 = 0;
        let mut u_6636: f64 = f64::NAN;
        let mut l_6637: i64 = 0;
        let mut x_6638: f64 = f64::NAN;
        let mut y_6639: f64 = f64::NAN;
        let mut v_6640: i64 = 0;
        i_6634 = 0;;
        'l1: while (i_6634 < 74) {
            'c1: {
                v_6640 = (7 + (i_6634 % 6));;
                u_6636 = (((self.g_t_5836.get() * (v_6640 as f64)) / 74.0) + (((i_6634 as f64) * 0.7549) % 1.0));;
                l_6637 = i64f(m::floor(u_6636));;
                if !tr(self.f_drops_919_0(Sym(135), i_6634, l_6637, self.g_r_5839.r().get(9))) {
                    break 'c1;
                }
                y_6639 = (((u_6636 - (l_6637 as f64)) * 74.0) - 4.0);;
                x_6638 = ((((self.f_hs_831_0((((i_6634 as f64) * 1.9) + ((l_6637 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((self.g_t_5836.get() * 0.7) + (i_6634 as f64))) * 2.4)) + (y_6639 * 0.06));;
                if (y_6639 > ((62 - ((i_6634 * 7) % 14)) as f64)) {
                    break 'c1;
                }
                if ((i_6634 % 5) < 2) {
                    self.f_bar_837_6(x_6638, y_6639, 2, 2, &pale_6632, f64::NAN);
                } else {
                    self.f_q_836(x_6638, y_6639, &pale_6632, 0.95);
                }
            }
            i_6634 = i_6634 + 1;
        }
    }

    fn f_bar_837_7(&self, x_5982: f64, y_5983: f64, w_5984: f64, h_5985: f64, c_5986: &Arr<f64>, a_5987: f64) {
        let mut j_5988: i64 = 0;
        let mut i_5989: i64 = 0;
        let mut x_2_8932: i64 = 0;
        let mut y_2_8933: i64 = 0;
        let mut w_2_8934: i64 = 0;
        x_2_8932 = i64f(m::round(x_5982));;
        y_2_8933 = i64f(m::round(y_5983));;
        w_2_8934 = i64f(m::round(w_5984));;
        j_5988 = 0;
        'l1: while ((j_5988 as f64) < h_5985) {
            i_5989 = 0;
            'l2: while (i_5989 < w_2_8934) {
                self.f_q_836(((x_2_8932 + i_5989) as f64), ((y_2_8933 + j_5988) as f64), &c_5986, a_5987);
                i_5989 = i_5989 + 1;
            }
            j_5988 = j_5988 + 1;
        }
    }

    fn f_fall_927(&self) {
        let mut pale_6642: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6643: Arr<f64> = <Arr<f64>>::u();
        let mut i_6644: i64 = 0;
        let mut u_6645: Arr<f64> = <Arr<f64>>::u();
        pale_6642 = self.f_mx_832(&self.g_snow_5847.get(), &self.g_WHITE_5856, (0.4 * self.g_wd_5840.get()));
        dk_6643 = self.f_mx_832(&self.g_ik_5845.get(), &self.g_P_5835.r().d[3].get(), 0.4);
        if self.f_live_920(Sym(133), self.g_r_5839.r().get(5)) {
            self.f_fRain_921(&pale_6642, &dk_6643);
        }
        if self.f_live_920(Sym(153), self.g_r_5839.r().get(6)) {
            self.f_fPour_922(&pale_6642, &dk_6643);
        }
        if self.f_live_920(Sym(154), self.g_r_5839.r().get(11)) {
            self.f_fGale_923(&pale_6642, &dk_6643);
        }
        if self.f_live_920(Sym(155), self.g_r_5839.r().get(7)) {
            self.f_fHail_924(&pale_6642, &dk_6643);
        }
        if self.f_live_920(Sym(156), self.g_r_5839.r().get(8)) {
            self.f_fSleet_925(&pale_6642, &dk_6643);
        }
        if self.f_live_920(Sym(135), self.g_r_5839.r().get(9)) {
            self.f_fSnow_926(&pale_6642, &dk_6643);
        }
        i_6644 = 0;;
        'l1: while (i_6644 < self.g_s_5834.r().fx_.r().len()) {
            u_6645 = self.g_s_5834.r().fx_.r().get(i_6644);;
            self.f_bar_837_7(u_6645.get(0), u_6645.get(1), (1.0 + u_6645.get(4)), u_6645.get(4), &(if ((i_6644 % 4) == 3) { self.g_P_5835.r().d[16].get() } else { self.g_snow_5847.get() }), f64::NAN);
            i_6644 = i_6644 + 1;
        }
    }

    fn f_anon_938(&self, c_6703: &R<S9>, o_6704: &R<S0>) {
        let mut k_6705: R<S12> = <R<S12>>::u();
        let mut i_6706: i64 = 0;
        let mut j_6707: f64 = f64::NAN;
        let mut a_6708: f64 = f64::NAN;
        let mut lampOn_6709: i64 = 0;
        let mut K_6710: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L_6711: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut bc_6712: Arr<f64> = <Arr<f64>>::u();
        let mut bp_6713: f64 = f64::NAN;
        let mut sf_6714: R<S13> = <R<S13>>::u();
        let mut a_2_9240: f64 = f64::NAN;
        let mut a_3_9241: f64 = f64::NAN;
        let mut a_4_9242: f64 = f64::NAN;
        let mut a_5_9243: f64 = f64::NAN;
        let mut K_2_9244: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut K_3_9245: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut K_4_9246: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut K_5_9247: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_2_9248: i64 = 0;
        let mut L_2_9249: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L_3_9250: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        k_6705 = self.f_wk_88(&c_6703, &o_6704);
        self.g_pg_5844.set(({ let t0: f64 = 0.0; let t1: f64 = 1.0; let t2: f64 = 2.0; let t3: f64 = 3.0; let t4: f64 = 4.0; let t5: f64 = 5.0; let t6: f64 = 6.0; let t7: f64 = 7.0; let t8: f64 = 8.0; let t9: f64 = 9.0; let t10: f64 = 10.0; let t11: f64 = 11.0; R::new(S17 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11)], x: Default::default() }) }).dg(o_6704.page_.get()));;
        self.g_s_5834.set(c_6703.st_.r().bgv_.get());;
        self.g_dt_5837.set(k_6705.dt_.get());;
        if (self.g_pg_5844.get().is_nan()) {
            self.g_pg_5844.set(((if (o_6704.wx_.get() == Sym(134)) { 11 } else { (if (o_6704.wx_.get() == Sym(133)) { 5 } else { (if (o_6704.wx_.get() == Sym(135)) { 9 } else { (if (o_6704.wind_.get() >= ((if (self.g_s_5834.get().some() && (self.g_s_5834.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6704.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_5843.set(((if (o_6704.tod_.get() == Sym(132)) { 2 } else { (if (o_6704.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        lampOn_6709 = (if (tr(self.g_T3_5843.get()) || ((((self.g_pg_5844.get() > 3.0) && (self.g_pg_5844.get() != 7.0)) && (self.g_pg_5844.get() != 9.0)) && (self.g_pg_5844.get() != 10.0))) { 1 } else { 0 });;
        if !self.g_s_5834.get().some() {
            self.f_setup_934(&c_6703, lampOn_6709);
        }
        { let t12 = self.g_s_5834.get(); let t13 = t12.d[3].get(); let t14 = (t13 + self.g_dt_5837.get()); t12.d[3].set(t14);  };
        { let t15 = self.g_s_5834.get(); let t16 = t15.d[33].get(); let n_ = t16 + 1.0; t15.d[33].set(n_);  };
        self.g_t_5836.set(self.g_s_5834.r().d[3].get());;
        self.f_weathers_935(&o_6704);
        self.g_ik_5845.set(self.g_P_5835.r().d[0].get());;
        self.g_low_5846.set(self.g_P_5835.r().d[1].get());;
        self.g_snow_5847.set(self.g_P_5835.r().d[2].get());;
        self.g_GL_5848.set(Arr::<R<S19>>::of(vec![]));;
        self.g_sunV_5853.set((self.g_wu_5841.get() * self.f_by_860(&Arr::<f64>::of(vec![1.0, 0.8, 1.0, 0.0, 0.3, 0.0, 0.0, 1.0, 0.0, 0.45, 0.6, 0.0]))));;
        self.g_moonV_5854.set((self.g_wn_5842.get() * self.f_by_860(&Arr::<f64>::of(vec![1.0, 0.9, 0.95, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_dark_5855.set((((self.g_wu_5841.get() * self.f_by_860(&Arr::<f64>::of(vec![0.26, 0.26, 0.28, 0.24, 0.16, 0.24, 0.24, 0.24, 0.22, 0.14, 0.15, 0.3]))) + (self.g_wn_5842.get() * self.f_by_860(&Arr::<f64>::of(vec![0.3, 0.3, 0.28, 0.3, 0.24, 0.3, 0.26, 0.2, 0.26, 0.18, 0.08, 0.3])))) + (self.g_wd_5840.get() * self.f_by_860(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.03, 0.1, 0.05, 0.05, 0.0, 0.05, 0.0, 0.0, 0.1])))));;
        j_6707 = (if (self.g_s_5834.r().d[2].get() > 5.0) { 0.09 } else { 0.0 });;
        let _ = self.f_go_861_0(Sym(138), self.g_WETS_5862.getf(self.g_pg_5844.get()), j_6707);
        let _ = self.f_go_861_1(Sym(139), (if (self.g_pg_5844.get() == 9.0) { 1 } else { 0 }), j_6707);
        let _ = self.f_go_861_1(Sym(140), (if (self.g_pg_5844.get() == 8.0) { 1 } else { 0 }), j_6707);
        let _ = self.f_go_861_1(Sym(141), (if (self.g_pg_5844.get() == 7.0) { 1 } else { 0 }), j_6707);
        let _ = self.f_go_861_1(Sym(142), (if (self.g_pg_5844.get() == 6.0) { 1 } else { 0 }), j_6707);
        let _ = self.f_go_861_0(Sym(143), self.g_LOADS_5861.getf(self.g_pg_5844.get()), (if (self.g_s_5834.r().d[2].get() > 4.0) { 0.08 } else { 0.0 }));
        let _ = self.f_go_861_0(Sym(89), self.g_WIND_5859.getf(self.g_pg_5844.get()), 0.12);
        let _ = self.f_go_861_0(Sym(144), self.g_GUST_5860.getf(self.g_pg_5844.get()), 0.08);
        let _ = self.f_go_861_1(Sym(145), lampOn_6709, 0.3);
        { let t17 = self.g_s_5834.get(); let t18 = t17.d[22].get(); let t19 = (t18 + (self.g_dt_5837.get() * (0.7 + ((5.0 * self.g_s_5834.r().d[15].get()) * self.g_s_5834.r().d[15].get())))); t17.d[22].set(t19);  };
        { let t20 = self.g_s_5834.get(); let t21 = t20.d[23].get(); let t22 = (t21 + (self.g_dt_5837.get() * 6.5)); t20.d[23].set(t22);  };
        { let t23 = self.g_s_5834.get(); let t24 = t23.d[24].get(); let t25 = (t24 + (self.g_dt_5837.get() * (0.9 + (0.5 * self.g_s_5834.r().d[15].get())))); t23.d[24].set(t25);  };
        { let t26 = self.g_s_5834.get(); let t27 = t26.d[7].get(); let t28 = (t27 + (self.f_clamp_828_2(((((if (self.g_T3_5843.get() == 1.0) { 37 } else { 60 }) as f64) - self.g_s_5834.r().d[7].get()) * 0.5), (-3), 3) * self.g_dt_5837.get())); t26.d[7].set(t28);  };
        { let t29 = self.g_s_5834.get(); let t30 = t29.d[8].get(); let t31 = (t30 + (self.f_clamp_828_2(((((if (self.g_T3_5843.get() == 2.0) { 14 } else { (-14) }) as f64) - self.g_s_5834.r().d[8].get()) * 0.5), (-5), 5) * self.g_dt_5837.get())); t29.d[8].set(t31);  };
        sf_6714 = { let t32 = self.g_s_5834.r().sfr_.get(); if t32.some() { t32 } else { { let t33 = self.g_s_5834.get(); let t34 = self.f_make_595(&R::new(S20 { id_: Cell::new(Sym(146)), x0_: Cell::new(22.0), x1_: Cell::new(106.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(1.0), base_: Cell::new(22.0), ground_: Cell::new(34.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(148)), free_: Cell::new([36.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(147)) })); t33.sfr_.set(t34.clone()); t34 } } };
        let _ = self.f_step_599(&sf_6714, self.g_w_5838.r().get(10), self.g_t_5836.get());
        self.g_s_5834.r().d[29].set(sf_6714.flash_.get());;
        self.g_bg_5849.set(self.f_rows_843(&Arr::<R<S23>>::of(vec![R::new(S23 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_5835.r().d[3].get()) }), R::new(S23 { _0_: Cell::new(14.0), _1_: JC::new(self.g_P_5835.r().d[4].get()) }), R::new(S23 { _0_: Cell::new(28.0), _1_: JC::new(self.g_P_5835.r().d[5].get()) }), R::new(S23 { _0_: Cell::new(43.0), _1_: JC::new(self.g_P_5835.r().d[6].get()) })])));;
        self.f_sway_887();
        self.f_fling_888();
        self.f_litter_889();
        self.f_skyFill_869();
        self.f_heavens_880();
        self.f_hills_884();
        self.f_haze_885();
        a_6708 = ((0.05 * m::sin((self.g_t_5836.get() * 0.3))) * self.g_w_5838.r().get(4));;
        K_6710 = self.f_stemInks_898((self.f_by_860(&self.g_AIR_5800.get(0)) + a_6708), 1);;
        i_6706 = 0;;
        'l1: while ((i_6706 as f64) < self.g_RK_5828[1]) {
            self.f_culm_893(i_6706, &K_6710);
            i_6706 = i_6706 + 1;
        }
        self.f_mist_929(0);
        K_2_9244 = self.f_stemInks_898((self.f_by_860(&self.g_AIR_5800.get(1)) + a_6708), 1);;
        'l2: while ((i_6706 as f64) < self.g_RK_5828[2]) {
            self.f_culm_893(i_6706, &K_2_9244);
            i_6706 = i_6706 + 1;
        }
        self.f_ground_909();
        self.f_gate_917();
        self.f_lantern_918(2);
        self.f_lantern_918(1);
        self.f_mist_929(1);
        a_2_9240 = (self.f_by_860(&self.g_AIR_5800.get(2)) + (2.0 * a_6708));;
        L_6711 = self.f_leafInks_899((a_2_9240 + 0.06));;
        K_3_9245 = self.f_stemInks_898(a_2_9240, 1);;
        'l3: while ((i_6706 as f64) < self.g_RK_5828[3]) {
            self.f_culm_893(i_6706, &K_3_9245);
            i_6706 = i_6706 + 1;
        }
        self.f_leaves_897_0(self.g_RK_5828[2], self.g_RK_5828[3], &L_6711, 7.0);
        self.f_canopy_900(&L_6711);
        bp_6713 = self.f_beamPow_904();;
        bc_6712 = self.f_mx_832(&Arr::<f64>::of(vec![255.0, 252.0, 196.0]), &Arr::<f64>::of(vec![170.0, 214.0, 250.0]), self.g_wn_5842.get());;
        self.f_pools_906((bp_6713 * 0.9), &bc_6712);
        self.f_shafts_905(bp_6713, &bc_6712);
        self.f_floorBits_914();
        self.f_lantern_918(0);
        self.f_tipper_916();
        self.f_litterDraw_890(false);
        a_3_9241 = self.f_by_860(&self.g_AIR_5800.get(3));;
        K_4_9246 = self.f_stemInks_898(a_3_9241, 0);;
        L_2_9249 = self.f_leafInks_899(a_3_9241);;
        self.f_culm_893(i_6706, &K_4_9246);
        self.f_leaves_897_1(i_6706, (i_6706 + 1), &L_2_9249, 8.0);
        i_6706 = i_6706 + 1;
        self.f_dwarf_915(17.0, 60, 4, 1, 7, &L_2_9249);
        self.f_dwarf_915(107.0, 61, 4, 1, 7, &L_2_9249);
        a_4_9242 = self.f_by_860(&self.g_AIR_5800.get(4));;
        K_5_9247 = self.f_stemInks_898(a_4_9242, 0);;
        L_3_9250 = self.f_leafInks_899(a_4_9242);;
        'l4: while (i_6706 < 34) {
            self.f_culm_893(i_6706, &K_5_9247);
            i_6706 = i_6706 + 1;
        }
        self.f_leaves_897_2(self.g_RK_5828[4], 34, &L_3_9250, 8.0);
        self.f_mist_929(2);
        self.f_flying_928();
        self.f_litterDraw_890(true);
        a_5_9243 = (self.g_w_5838.r().get(1) * (((0.3 * self.g_wd_5840.get()) + (0.2 * self.g_wn_5842.get())) + (0.18 * self.g_wu_5841.get())));;
        if (a_5_9243 > 0.02) {
            self.f_shade_932(a_5_9243);
        }
        i_2_9248 = 0;;
        'l5: while (i_2_9248 < self.g_GL_5848.r().len()) {
            self.f_glo_842_2(self.g_GL_5848.r().at(i_2_9248)._0_.get(), self.g_GL_5848.r().at(i_2_9248)._1_.get(), self.g_GL_5848.r().at(i_2_9248)._2_.get(), self.g_GL_5848.r().at(i_2_9248)._3_.get(), self.g_GL_5848.r().at(i_2_9248)._4_.get());
            i_2_9248 = i_2_9248 + 1;
        }
        self.f_fall_927();
    }

    fn f___frame_941(&self, op_6716: f64, t_6717: f64, dt_6718: f64, tod_6719: Sym, wx_6720: Sym, wind_6721: f64, page_6722: Sym, haze_6723: f64, lights_6724: bool, k_6725: f64, tt_6726: f64, p_6727: f64) {
        let mut o_6728: R<S0> = <R<S0>>::u();
        let mut a_6729: R<S1> = <R<S1>>::u();
        let mut q_6730: R<S2> = <R<S2>>::u();
        let mut q_2_9251: R<S2> = <R<S2>>::u();
        let mut q_4_9253: R<S2> = <R<S2>>::u();
        let mut a_2_9254: R<S1> = <R<S1>>::u();
        let mut a_3_9255: R<S1> = <R<S1>>::u();
        let mut a_4_9256: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_940();
        }
        if (op_6716 == 9.0) {
            self.f_anon_611();
            self.g___c_313.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), bgv_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6728 = R::new(S0 { tod_: Cell::new(tod_6719), wx_: Cell::new(wx_6720), wind_: Cell::new(wind_6721), haze_: Cell::new(haze_6723), lights_: Cell::new(lights_6724), future_: Cell::new(wx_6720), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6722) });
        self.g___c_313.t_.set(t_6717);;
        self.g___c_313.dt_.set(dt_6718);;
        if (op_6716 == 1.0) {
            q_6730 = self.f_evCtx_154(&o_6728, &self.g___c_313);;
            a_6729 = R::new(S1 { d_: JC::new(self.g___evd_317.getf(k_6725)), t0_: Cell::new(t_6717), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6726), skip_: Cell::new(false) });;
            self.g___c_313.st_.r().ev_.r().act_.set(a_6729.clone());;
            if (a_6729.d_.r().start_.get()).some() {
                self.call4((a_6729.d_.r().start_.get()), &a_6729.clone(), &q_6730.clone(), &self.g___c_313.clone());
            }
            self.g___skip_315.set(a_6729.skip_.get());;
            self.g___dur_316.set(a_6729.dur_.get());;
            if a_6729.skip_.get() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6716 == 2.0) {
            a_2_9254 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_2_9254.clone().some() {
                a_2_9254.tt_.set(tt_6726);;
                a_2_9254.p_.set(p_6727);;
                if (a_2_9254.d_.r().draw_.get()).some() {
                    q_2_9251 = self.f_evCtx_154(&o_6728, &self.g___c_313);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call5((a_2_9254.d_.r().draw_.get()), &a_2_9254.clone(), &q_2_9251.clone(), &self.g___c_313.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6716 == 3.0) {
            a_3_9255 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_3_9255.clone().some() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9255.d_.r().end_.get()).some() {
                    q_4_9253 = self.f_evCtx_154(&o_6728, &self.g___c_313);;
                    self.call6((a_3_9255.d_.r().end_.get()), &a_3_9255.clone(), &q_4_9253.clone(), &self.g___c_313.clone());
                }
            }
            return;
        }
        a_4_9256 = self.g___c_313.st_.r().ev_.r().act_.get();;
        if a_4_9256.clone().some() {
            a_4_9256.tt_.set(tt_6726);;
            a_4_9256.p_.set(p_6727);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_938(&self.g___c_313, &o_6728);
        self.f_noClip_19();
    }

    fn f_cyc_735(&self, y_5133: f64) -> f64 {
        return (m::log((2.3 + ((y_5133 - 41.0) * 0.3))) / 0.3);
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4951 = self.g_BEND_4951.sl();
        let l_g_PH_4948 = self.g_PH_4948.sl();
        let l_g_AM_4949 = self.g_AM_4949.sl();
        self.g_y_5143.set(41);;
        'l1: while (self.g_y_5143.get() < 64) {
            self.g_x_5142.set(0);;
            'l2: while (self.g_x_5142.get() < 128) {
                self.g_i_5144.set(((self.g_y_5143.get() * 128) + self.g_x_5142.get()));;
                { let t0 = self.g_i_5144.get(); let t1 = ((self.f_cyc_735(((self.g_y_5143.get() as f64) + 0.5)) + l_g_BEND_4951.get(self.g_x_5142.get())) + 40.0); l_g_PH_4948.set(t0, t1); };
                self.g_v_5146.set((0.5 + ((0.5 * m::sin((((self.g_x_5142.get() as f64) * (0.5 - (((self.g_y_5143.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5143.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5142.get() as f64) * 0.11) + ((self.g_y_5143.get() as f64) * 1.3))))));;
                l_g_AM_4949.set(self.g_i_5144.get(), (0.35 + (0.75 * self.g_v_5146.get())));;
                self.g_x_5142.set(self.g_x_5142.get() + 1);
            }
            self.g_y_5143.set(self.g_y_5143.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_722(&self, n_5076: f64) -> f64 {
        let mut n_2_8483: f64 = f64::NAN;
        n_2_8483 = (m::sin(((n_5076 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8483 - (i64f(m::floor(n_2_8483)) as f64));
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4952 = self.g_NZ_4952.sl();
        self.g_i_5144.set(0);;
        'l1: while (self.g_i_5144.get() < 8192) {
            { let t0 = self.g_i_5144.get(); let t1 = self.f_hs_722(((self.g_i_5144.get() as f64) * 1.37)); l_g_NZ_4952.set(t0, t1); };
            self.g_i_5144.set(self.g_i_5144.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_850(&self) {
        let l_g_NZ_5810 = self.g_NZ_5810.sl();
        let l_g_GR_5811 = self.g_GR_5811.sl();
        self.g_y_6044.set(0);;
        'l1: while (self.g_y_6044.get() < 64) {
            self.g_x_6043.set(0);;
            'l2: while (self.g_x_6043.get() < 128) {
                self.g_n_6049.set(((self.g_y_6044.get() * 128) + self.g_x_6043.get()));;
                { let t0 = self.g_n_6049.get(); let t1 = self.f_clamp_828_0((0.5 + ((self.f_noise_835(((self.g_x_6043.get() as f64) / 8.0), ((self.g_y_6044.get() as f64) / 1.6)) - 0.5) * 1.2)), 0.02, 0.98); l_g_NZ_5810.set(t0, t1); };
                { let t2 = self.g_n_6049.get(); let t3 = (0.012 * m::sin((((self.g_y_6044.get() as f64) + (4.0 * self.f_noise_835(((self.g_x_6043.get() as f64) / 40.0), ((self.g_y_6044.get() as f64) / 13.0)))) * 2.1))); l_g_GR_5811.set(t2, t3); };
                self.g_x_6043.set(self.g_x_6043.get() + 1);
            }
            self.g_y_6044.set(self.g_y_6044.get() + 1);
        }
    }

    fn call2(&self, f_: u16) {
        match f_ {
            850 => { self.f_anon_850(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_851(&self) {
        let l_g_SMK_5820 = self.g_SMK_5820.sl();
        self.g_x_6043.set(0);;
        'l1: while (self.g_x_6043.get() < 128) {
            self.g_a_6054.set((self.f_along_846_0(&self.g_SYC_5825, (self.g_x_6043.get() as f64)) + (0.4 * m::sin(((self.g_x_6043.get() as f64) * 0.3)))));;
            self.g_b_6055.set(self.f_along_846_0(&self.g_SHW_5826, (self.g_x_6043.get() as f64)));;
            self.g_y_6044.set(45);;
            'l2: while (self.g_y_6044.get() < 64) {
                self.g_u_6047.set((m::abs(((self.g_y_6044.get() as f64) - self.g_a_6054.get())) / self.g_b_6055.get()));;
                if (self.g_u_6047.get() < 2.6) {
                    self.g_n_6049.set(((self.g_y_6044.get() * 128) + self.g_x_6043.get()));;
                    l_g_SMK_5820.set(self.g_n_6049.get(), self.g_u_6047.get());;
                    let _ = self.g_STM_5819.push([(self.g_x_6043.get() as f64), (self.g_y_6044.get() as f64), self.g_u_6047.get(), ((self.g_y_6044.get() - i64f(m::round(self.g_a_6054.get()))) as f64)]);
                }
                self.g_y_6044.set(self.g_y_6044.get() + 1);
            }
            self.g_x_6043.set(self.g_x_6043.get() + 1);
        }
    }

    fn call3(&self, f_: u16) {
        match f_ {
            851 => { self.f_anon_851(); },
            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_373: i64, y_374: i64, c_375: [f64; 3], a_376: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_377: i64 = 0;
        let mut x_2_6762: i64 = 0;
        let mut y_2_6763: i64 = 0;
        let mut c_2_6764: [f64; 3] = <[f64; 3]>::u();
        x_2_6762 = x_373;;
        y_2_6763 = y_374;;
        if (((((x_2_6762 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6762 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6763 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6763 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6764 = self.f_C_1(c_375);;
        i_377 = (((y_2_6763 * 128) + x_2_6762) * 3);
        if (a_376.is_nan() || (a_376 >= 1.0)) {
            l_g_fb_5.set(i_377, c_2_6764[0]);;
            l_g_fb_5.set((i_377 + 1), c_2_6764[1]);;
            l_g_fb_5.set((i_377 + 2), c_2_6764[2]);;
        } else {
            if (a_376 > 0.0) {
                l_g_fb_5.seti(i_377, (i32f((((l_g_fb_5.geti(i_377) as f64) + ((c_2_6764[0] - (l_g_fb_5.geti(i_377) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 1), (i32f((((l_g_fb_5.geti((i_377 + 1)) as f64) + ((c_2_6764[1] - (l_g_fb_5.geti((i_377 + 1)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 2), (i32f((((l_g_fb_5.geti((i_377 + 2)) as f64) + ((c_2_6764[2] - (l_g_fb_5.geti((i_377 + 2)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1322: i64, y_1323: i64, col_1324: [f64; 3], a_1325: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1325 = a_1325;
        let mut x_2_7159: i64 = 0;
        let mut y_2_7160: i64 = 0;
        x_2_7159 = x_1322;;
        y_2_7160 = y_1323;;
        if ((((x_2_7159 < 0) || (y_2_7160 < 0)) || (x_2_7159 >= 128)) || (y_2_7160 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7160 * 128) + x_2_7159)) != 0) {
            a_1325 = ((if a_1325.is_nan() { 1.0 } else { a_1325 }) * 0.5);;
        }
        self.f_px_20(x_2_7159, y_2_7160, col_1324, a_1325);
    }

    fn f_ebird_148(&self, x_1384: i64, y_1385: i64, up_1386: i64, col_1387: [f64; 3], a_1388: i64) {
        let mut d_1389: i64 = 0;
        d_1389 = (if (up_1386 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1384 - 2), (y_1385 + d_1389), col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 - 1), y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0(x_1384, y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 + 1), y_1385, col_1387, (a_1388 as f64));
        self.f_ep_141_0((x_1384 + 2), (y_1385 + d_1389), col_1387, (a_1388 as f64));
    }

    fn f_anon_937(&self, e_6697: &R<S1>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6698: i64 = 0;
        let mut x_6699: i64 = 0;
        let mut y_6700: i64 = 0;
        let mut n_6701: i64 = 0;
        let mut B_6702: Ta<u8> = <Ta<u8>>::u();
        B_6702 = self.g_fb_5.slice((((20 * 128) * 3) as f64), (((34 * 128) * 3) as f64));
        i_6698 = 0;;
        'l1: while (i_6698 < 4) {
            self.f_ebird_148(i64f(m::round(((20.0 + (e_6697.p_.get() * 100.0)) - ((i_6698 * 7) as f64)))), i64f(m::round(((27.0 - (e_6697.p_.get() * 5.0)) + (((i_6698 % 2) * 3) as f64)))), (i64f(m::floor(((e_6697.tt_.get() * 2.0) + ((i_6698 as f64) * 0.6)))) % 2), [255.0, 255.0, 255.0], 1);
            i_6698 = i_6698 + 1;
        }
        y_6700 = 20;;
        'l2: while (y_6700 < 34) {
            x_6699 = 0;;
            'l3: while (x_6699 < 128) {
                if (((x_6699 < 43) || (x_6699 > 82)) || ((x_6699 > 72) && (y_6700 > 22))) {
                    n_6701 = 0;;
                    'l4: while (n_6701 < 3) {
                        l_g_fb_5.seti(((((y_6700 * 128) + x_6699) * 3) + n_6701), B_6702.geti((((((y_6700 - 20) * 128) + x_6699) * 3) + n_6701)));;
                        n_6701 = n_6701 + 1;
                    }
                }
                x_6699 = x_6699 + 1;
            }
            y_6700 = y_6700 + 1;
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            937 => { self.f_anon_937(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call6(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
