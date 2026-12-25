// Converted from the JS world "redpeak" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("redpeak.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/a4b0bfd78d.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("geese", 900.0, 12.0).ok(|q| ((q.day && !q.storm) && !q.rain)),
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
    rpk_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), rpk_: Ld::ld(r) } } }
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
    /// kd th tk ck t bt wr bow sun moon lamp wet snl sn ice pile W rou mir rp sc rd bp wv cx cs nb fz f0 fn fa now
    d: [Cell<f64>; 32],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    sg_: JC<Ta<f64>>,
    mv_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    hw_: JC<Ta<f64>>,
    B_: JC<R<S20>>,
    DF_: JC<NMap<Arr<Arr<f64>>>>,
    LV_: JC<NMap<f64>>,
    sfr_: JC<R<S15>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), r_: Ld::ld(r), sg_: Ld::ld(r), mv_: Ld::ld(r), hv_: Ld::ld(r), w_: Ld::ld(r), hw_: Ld::ld(r), B_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 32] = [Sym(221), Sym(222), Sym(223), Sym(224), Sym(118), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(145), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(89), Sym(143), Sym(144), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(209), Sym(239), Sym(240), Sym(241)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 221 => Some(0), 222 => Some(1), 223 => Some(2), 224 => Some(3), 118 => Some(4), 225 => Some(5), 226 => Some(6), 227 => Some(7), 228 => Some(8), 229 => Some(9), 145 => Some(10), 138 => Some(11), 139 => Some(12), 140 => Some(13), 141 => Some(14), 142 => Some(15), 89 => Some(16), 143 => Some(17), 144 => Some(18), 230 => Some(19), 231 => Some(20), 232 => Some(21), 233 => Some(22), 234 => Some(23), 235 => Some(24), 236 => Some(25), 237 => Some(26), 238 => Some(27), 209 => Some(28), 239 => Some(29), 240 => Some(30), 241 => Some(31), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S28>>,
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
    /// ik lo sn s0 s1 s2 s3 m0 m1 m2 mk ss f0 f1 g w1 w0 t0 t1 wb wa
    d: [JC<Arr<f64>>; 21],
    x: Extra<Arr<f64>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 21] = [Sym(213), Sym(214), Sym(140), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(105), Sym(212), Sym(211), Sym(151), Sym(152), Sym(216), Sym(215)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 213 => Some(0), 214 => Some(1), 140 => Some(2), 200 => Some(3), 201 => Some(4), 202 => Some(5), 203 => Some(6), 204 => Some(7), 205 => Some(8), 206 => Some(9), 207 => Some(10), 208 => Some(11), 209 => Some(12), 210 => Some(13), 105 => Some(14), 212 => Some(15), 211 => Some(16), 151 => Some(17), 152 => Some(18), 216 => Some(19), 215 => Some(20), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S15 {
    m_: JC<R<S23>>,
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
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S16 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S17 {
    /// day dusk night
    d: [JC<R<S16>>; 3],
    x: Extra<R<S16>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> R<S16> { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S16>) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S19 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 12] = [Sym(136), Sym(242), Sym(243), Sym(137), Sym(244), Sym(133), Sym(245), Sym(165), Sym(166), Sym(135), Sym(246), Sym(134)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 242 => Some(1), 243 => Some(2), 137 => Some(3), 244 => Some(4), 133 => Some(5), 245 => Some(6), 165 => Some(7), 166 => Some(8), 135 => Some(9), 246 => Some(10), 134 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    on_: Cell<f64>,
    x_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { on_: Ld::ld(r), x_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S21 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S22 {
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S23 {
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
    en_: JC<Arr<R<S24>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S24 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S25 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S26 {
    ord: Ord_,
    /// t0 t1 t3 t2 rg tl wl po dk pl ps rf
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 151 => Some(0), 152 => Some(1), 153 => Some(2), 154 => Some(3), 155 => Some(4), 156 => Some(5), 157 => Some(6), 158 => Some(7), 159 => Some(8), 160 => Some(9), 161 => Some(10), 162 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S27 {
    /// w s h y k r T D
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 8] = [Sym(121), Sym(117), Sym(106), Sym(123), Sym(109), Sym(116), Sym(86), Sym(70)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 117 => Some(1), 106 => Some(2), 123 => Some(3), 109 => Some(4), 116 => Some(5), 86 => Some(6), 70 => Some(7), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S17>,
    g_SKY_KEYS_85: Arr<R<S18>>,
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
    g_NH_5777: Ta<f32>,
    g_TB_5779: Ta<f32>,
    g_TM_5780: Ta<u8>,
    g_ton_5781: Cell<i64>,
    g_bx0_5782: Cell<f64>,
    g_bx1_5783: Cell<f64>,
    g_by0_5784: Cell<f64>,
    g_by1_5785: Cell<f64>,
    g_GM_5792: NMap<Ta<f32>>,
    g_FLY_5797: Arr<Arr<Sym>>,
    g_HL_5798: NMap<f64>,
    g_MAT_5800: R<S27>,
    g_FIRE_5801: Arr<f64>,
    g_LAMP_5802: Arr<f64>,
    g_WHITE_5803: Arr<f64>,
    g_WXN_5804: R<S19>,
    g_PN_5805: Arr<Sym>,
    g_PAL_5806: Arr<Arr<Arr<[f64; 3]>>>,
    g_AIR_5807: Arr<[f64; 4]>,
    g_WET_5808: Arr<f64>,
    g_SNL_5809: Arr<f64>,
    g_WND_5810: Arr<f64>,
    g_MIR_5811: Arr<f64>,
    g_ROU_5812: Arr<f64>,
    g_SL_5821: Ta<i16>,
    g_MI_5822: Arr<f64>,
    g_MY9_5823: Arr<f64>,
    g_MK_5824: Arr<f64>,
    g_MT_5825: Arr<f64>,
    g_EDGE_5826: Arr<[f64; 2]>,
    g_WOOD_5827: Arr<f64>,
    g_GR_5828: Ta<f32>,
    g_NZ_5829: Ta<f32>,
    g_WN_5830: Ta<f32>,
    g_GUL_5831: Arr<Arr<[f64; 2]>>,
    g_HS_5832: Arr<R<S25>>,
    g_stp_5835: Cell<i64>,
    g_toneInk_5836: JC<Arr<f64>>,
    g_toneA_5837: Cell<f64>,
    g_RA_5841: Arr<Arr<Arr<f64>>>,
    g_SA_5842: Arr<Arr<Arr<f64>>>,
    g_CE_5851: Ta<f32>,
    g_x_5951: Cell<i64>,
    g_y_5952: Cell<i64>,
    g_u_5955: Cell<f64>,
    g_a_5961: Cell<f64>,
    g_b_5962: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "redpeak";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___L3_308: Ld::ld(r), g___c_313: Ld::ld(r), g___skip_315: Ld::ld(r), g___dur_316: Ld::ld(r), g___evd_317: Ld::ld(r), g_DATA_3703: Ld::ld(r), g_MAPS_3708: Ld::ld(r), g_NZ_3709: Ld::ld(r), g_C64_3710: Ld::ld(r), g_RAMP_3712: Ld::ld(r), g_GAP_3713: Ld::ld(r), g_BLT_3714: Ld::ld(r), g_PUL_3715: Ld::ld(r), g_PH_4948: Ld::ld(r), g_AM_4949: Ld::ld(r), g_BEND_4951: Ld::ld(r), g_NZ_4952: Ld::ld(r), g_x_5142: Ld::ld(r), g_y_5143: Ld::ld(r), g_i_5144: Ld::ld(r), g_v_5146: Ld::ld(r), g_NH_5777: Ld::ld(r), g_TB_5779: Ld::ld(r), g_TM_5780: Ld::ld(r), g_ton_5781: Ld::ld(r), g_bx0_5782: Ld::ld(r), g_bx1_5783: Ld::ld(r), g_by0_5784: Ld::ld(r), g_by1_5785: Ld::ld(r), g_GM_5792: Ld::ld(r), g_FLY_5797: Ld::ld(r), g_HL_5798: Ld::ld(r), g_MAT_5800: Ld::ld(r), g_FIRE_5801: Ld::ld(r), g_LAMP_5802: Ld::ld(r), g_WHITE_5803: Ld::ld(r), g_WXN_5804: Ld::ld(r), g_PN_5805: Ld::ld(r), g_PAL_5806: Ld::ld(r), g_AIR_5807: Ld::ld(r), g_WET_5808: Ld::ld(r), g_SNL_5809: Ld::ld(r), g_WND_5810: Ld::ld(r), g_MIR_5811: Ld::ld(r), g_ROU_5812: Ld::ld(r), g_SL_5821: Ld::ld(r), g_MI_5822: Ld::ld(r), g_MY9_5823: Ld::ld(r), g_MK_5824: Ld::ld(r), g_MT_5825: Ld::ld(r), g_EDGE_5826: Ld::ld(r), g_WOOD_5827: Ld::ld(r), g_GR_5828: Ld::ld(r), g_NZ_5829: Ld::ld(r), g_WN_5830: Ld::ld(r), g_GUL_5831: Ld::ld(r), g_HS_5832: Ld::ld(r), g_stp_5835: Ld::ld(r), g_toneInk_5836: Ld::ld(r), g_toneA_5837: Ld::ld(r), g_RA_5841: Ld::ld(r), g_SA_5842: Ld::ld(r), g_CE_5851: Ld::ld(r), g_x_5951: Ld::ld(r), g_y_5952: Ld::ld(r), g_u_5955: Ld::ld(r), g_a_5961: Ld::ld(r), g_b_5962: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_315.get(), self.g___dur_316.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_933(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_932(&self) {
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
        let mut k_2_7783: i64 = 0;
        let mut k_3_7784: i64 = 0;
        let mut k_4_7785: i64 = 0;
        let mut i_2_7786: i64 = 0;
        let mut i_3_7787: i64 = 0;
        let mut i_4_7788: i64 = 0;
        let mut p_2_7793: i64 = 0;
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
        i_2_7786 = 0;;
        'l2: while (i_2_7786 < self.st.len(s_3754)) {
            v_3760 = (i32i(i32i(i32i(v_3760) << (6 & 31))) | i32f(L_3755.get((self.st.char_at(s_3754, (i_2_7786 as f64)).0 as f64))));;
            k_3761 = (k_3761 + 6);;
            if (k_3761 >= 8) {
                k_3761 = (k_3761 - 8);;
                let _ = B_3759.push(((i32i((i32i(v_3760) >> (k_3761 & 31))) & i32i(255)) as f64));
                v_3760 = (i32i(v_3760) & i32i((i32i(i32i(1) << (k_3761 & 31)) - 1)));;
            }
            i_2_7786 = i_2_7786 + 1;
        }
        i_3_7787 = 0;;
        'l3: while (i_3_7787 < 4) {
            code_3763.set(((code_3763.get() * 256.0) + { let t0 = B_3759.get({ let o_ = at_3764.get(); at_3764.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7787 = i_3_7787 + 1;
        }
        y_3758 = 0;;
        'l4: while (y_3758 < 40) {
            x_3757 = 0;;
            'l5: while (x_3757 < 148) {
                'c5: {
                    i_4_7788 = ((y_3758 * 148) + x_3757);;
                    l_3769 = (if (x_3757 != 0) { (i_4_7788 - 1) } else { (-1) });;
                    u_3770 = (if (y_3758 != 0) { (i_4_7788 - 148) } else { (-1) });;
                    a_3772 = { let t1 = i_4_7788; let t2 = self.f_sym_594((((((if (l_3769 < 0) { 0 } else { A_3766.geti(l_3769) }) * 16) + ((if (u_3770 < 0) { 0 } else { A_3766.geti(u_3770) }) * 4)) + (if ((u_3770 < 0) || (x_3757 == (148 - 1))) { 0 } else { A_3766.geti((u_3770 + 1)) })) * 4), 2, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); A_3766.seti(t1, t2); t2 };;
                    if !(a_3772 != 0) {
                        if (l_3769 >= 0) {
                            H_3767.seti(i_4_7788, H_3767.geti(l_3769));;
                            U_3768.seti(i_4_7788, U_3768.geti(l_3769));;
                        }
                        break 'c5;
                    }
                    p_3771 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { H_3767.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { H_3767.geti(l_3769) } else { (i32i(((H_3767.geti(l_3769) + H_3767.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    k_2_7783 = (if ((l_3769 < 0) || (u_3770 < 0)) { 0 } else { 3.min((H_3767.geti(l_3769) - H_3767.geti(u_3770)).abs()) });;
                    { let t3 = i_4_7788; let t4 = self.f_sym_594((1024 + (((p_3771 * 4) + k_2_7783) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); H_3767.seti(t3, t4); };
                    k_3_7784 = (H_3767.geti(i_4_7788) - p_3771);;
                    k_4_7785 = (if (k_3_7784 < (-1)) { 0 } else { (if (k_3_7784 < 0) { 1 } else { (if (k_3_7784 == 0) { 2 } else { (if (k_3_7784 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7793 = (if ((l_3769 < 0) || !(A_3766.geti(l_3769) != 0)) { (if (u_3770 < 0) { 0 } else { U_3768.geti(u_3770) }) } else { (if ((u_3770 < 0) || !(A_3766.geti(u_3770) != 0)) { U_3768.geti(l_3769) } else { (i32i(((U_3768.geti(l_3769) + U_3768.geti(u_3770)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7788; let t6 = self.f_sym_594((4096 + (((p_2_7793 * 5) + k_4_7785) * 16)), 4, &P_3765, &rng_3762, &code_3763, &B_3759, &at_3764); U_3768.seti(t5, t6); };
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
        let mut c_2_6637: [f64; 3] = <[f64; 3]>::u();
        c_2_6637 = self.f_C_1(c_345);;
        r_346 = self.f_lin_9(c_2_6637[0]);
        g_347 = self.f_lin_9(c_2_6637[1]);
        b_348 = self.f_lin_9(c_2_6637[2]);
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
        let mut l_2_6638: f64 = f64::NAN;
        let mut m_2_6639: f64 = f64::NAN;
        let mut s_2_6640: f64 = f64::NAN;
        l_353 = ((L_352[0] + (0.3963377774 * L_352[1])) + (0.2158037573 * L_352[2]));
        m_354 = ((L_352[0] - (0.1055613458 * L_352[1])) - (0.0638541728 * L_352[2]));
        s_355 = ((L_352[0] - (0.0894841775 * L_352[1])) - (1.291485548 * L_352[2]));
        l_2_6638 = ((l_353 * l_353) * l_353);;
        m_2_6639 = ((m_354 * m_354) * m_354);;
        s_2_6640 = ((s_355 * s_355) * s_355);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6638) - (3.3077115913 * m_2_6639)) + (0.2309699292 * s_2_6640))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6638) + (2.6097574011 * m_2_6639)) - (0.3413193965 * s_2_6640))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6638) - (0.7034186147 * m_2_6639)) + (1.707614701 * s_2_6640))) as f64)];
    }

    fn f_mixLab_14(&self, a_357: [f64; 3], b_358: [f64; 3], t_359: f64) -> [f64; 3] {
        let mut A_360: [f64; 3] = <[f64; 3]>::u();
        let mut B_361: [f64; 3] = <[f64; 3]>::u();
        A_360 = self.f_labOf_13(a_357);
        B_361 = self.f_labOf_13(b_358);
        return self.f_fromLab_12([(A_360[0] + ((B_361[0] - A_360[0]) * t_359)), (A_360[1] + ((B_361[1] - A_360[1]) * t_359)), (A_360[2] + ((B_361[2] - A_360[2]) * t_359))]);
    }

    fn f_skyAt_75(&self, el_721: f64) -> Arr<[f64; 3]> {
        let mut k_722: Arr<R<S18>> = <Arr<R<S18>>>::u();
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
        let mut T_822: R<S16> = <R<S16>>::u();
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

    fn f_one_874(&self, n_6229: f64) -> Ta<f64> {
        let mut r_6230: Ta<f64> = <Ta<f64>>::u();
        r_6230 = Ta::<f64>::new(12.0);
        if (n_6229 >= 0.0) {
            r_6230.setif(n_6229, 1);;
        }
        return r_6230.clone();
    }

    fn f_clamp_828_0(&self, v_5855: f64, a_5856: i64, b_5857: i64) -> f64 {
        return (if (v_5855 < (a_5856 as f64)) { (a_5856 as f64) } else { (if (v_5855 > (b_5857 as f64)) { (b_5857 as f64) } else { v_5855 }) });
    }

    fn f_share_875(&self, v_6231: &Ta<f64>, w_6232: &Ta<f64>) -> Ta<f64> {
        let mut z_6233: f64 = f64::NAN;
        let mut i_6234: i64 = 0;
        let mut q_6235: f64 = f64::NAN;
        let mut i_2_8921: i64 = 0;
        z_6233 = 0.0;
        i_6234 = 0;;
        'l1: while (i_6234 < v_6231.len()) {
            q_6235 = (if (v_6231.get(i_6234) < 0.005) { 0.0 } else { ((v_6231.get(i_6234) * v_6231.get(i_6234)) * (3.0 - (2.0 * v_6231.get(i_6234)))) });;
            w_6232.set(i_6234, q_6235);;
            z_6233 = (z_6233 + q_6235);;
            i_6234 = i_6234 + 1;
        }
        i_2_8921 = 0;;
        'l2: while (i_2_8921 < v_6231.len()) {
            { let t0 = i_2_8921; let t1 = w_6232.get(t0); let t2 = (t1 / z_6233); w_6232.set(t0, t2);  };
            i_2_8921 = i_2_8921 + 1;
        }
        return w_6232.clone();
    }

    fn f_by_876(&self, A_6236: &Arr<f64>, w_6162: &Ta<f64>) -> f64 {
        let mut z_6237: f64 = f64::NAN;
        let mut i_6238: i64 = 0;
        z_6237 = 0.0;
        i_6238 = 0;
        'l1: while (i_6238 < 12) {
            z_6237 = (z_6237 + (A_6236.get(i_6238) * w_6162.get(i_6238)));;
            i_6238 = i_6238 + 1;
        }
        return z_6237;
    }

    fn f_clamp_828_1(&self, v_5855: f64, a_5856: f64, b_5857: f64) -> f64 {
        return (if (v_5855 < a_5856) { a_5856 } else { (if (v_5855 > b_5857) { b_5857 } else { v_5855 }) });
    }

    fn f_go_877(&self, key_6239: Sym, to_6240: f64, sp_6241: f64, s_6144: &R<S8>, dt_6145: f64) -> f64 {
        { let t0 = key_6239; let t1 = s_6144.dg(t0); let t2 = (t1 + self.f_clamp_828_1((to_6240 - s_6144.dg(key_6239)), ((-sp_6241) * dt_6145), (sp_6241 * dt_6145))); s_6144.ds(t0, t2);  };
        return s_6144.dg(key_6239);
    }

    fn f_mx_832(&self, a_5866: &Arr<f64>, b_5867: &Arr<f64>, t_5868: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5866.get(0) + ((b_5867.get(0) - a_5866.get(0)) * t_5868)), (a_5866.get(1) + ((b_5867.get(1) - a_5866.get(1)) * t_5868)), (a_5866.get(2) + ((b_5867.get(2) - a_5866.get(2)) * t_5868))]);
    }

    fn f_rows_844(&self, st_5938: &Arr<R<S21>>) -> Arr<Arr<f64>> {
        let mut o_5939: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_5940: i64 = 0;
        let mut y_5941: i64 = 0;
        o_5939 = Arr::<Arr<f64>>::of(vec![]);
        i_5940 = 0;
        y_5941 = 0;;
        'l1: while (y_5941 < 64) {
            'l2: while ((i_5940 < (st_5938.len() - 2)) && ((y_5941 as f64) >= st_5938.at((i_5940 + 1))._0_.get())) {
                i_5940 = i_5940 + 1;
            }
            let _ = o_5939.clone().push(self.f_mx_832(&st_5938.at(i_5940)._1_.get(), &st_5938.at((i_5940 + 1))._1_.get(), self.f_clamp_828_1((((y_5941 as f64) - st_5938.at(i_5940)._0_.get()) / (st_5938.at((i_5940 + 1))._0_.get() - st_5938.at(i_5940)._0_.get())), 0.0, 1.0)));
            y_5941 = y_5941 + 1;
        }
        return o_5939.clone();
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

    fn f_make_595(&self, c_3783: &R<S22>) -> R<S15> {
        let mut f_3784: R<S15> = <R<S15>>::u();
        f_3784 = R::new(S15 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3783.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3783.tint_.get().is_nan()) { 0.45 } else { c_3783.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3783.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3783.rain_.get().is_nan()) { 1.0 } else { c_3783.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3783.ground_.get(); if tr(t7) { t7 } else { c_3783.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3783.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3783.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3783.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3783.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3783.haze_.get().is_nan()) { 0.2 } else { c_3783.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3783.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3783.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3783.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3783.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3783.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3783.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3783.flash_.get().is_nan()) { 1.0 } else { c_3783.flash_.get() })), top_: Cell::new((if (c_3783.top_.get().is_nan()) { 1.0 } else { c_3783.top_.get() })), pt_: Cell::new(0.0) });
        f_3784.sy_.set(((f_3784.base_.get() - f_3784.top_.get()) / 29.0));;
        f_3784.sa_.set(m::min((f_3784.sy_.get() * 1.08), 1.0));;
        if !f_3784.free_.get().some() {
            f_3784.free_.set([f_3784.x0_.get(), f_3784.x1_.get()]);;
        }
        f_3784.sx_.set((if (c_3783.size_.get() == Sym(147)) { 1.0 } else { (if (c_3783.size_.get() == Sym(148)) { 0.66 } else { (if (c_3783.size_.get() == Sym(149)) { 0.42 } else { ((c_3783.size_.get().some() || tr(m::min(1.0, (f_3784.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7796: i64 = 0;
        o_3801 = Arr::<f64>::of(vec![]);
        i_3798 = 0;;
        'l1: while (i_3798 < K_3789) {
            let _ = o_3801.push((i_3798 as f64));
            i_3798 = i_3798 + 1;
        }
        i_2_7796 = (K_3789 - 1);;
        'l2: while (i_2_7796 > 0) {
            j_3799 = i64f(m::floor((self.f_hs_588_0((id_3785 + ((b_3797 * 17) as f64)), i_2_7796) * ((i_2_7796 + 1) as f64))));;
            v_3800 = o_3801.get(i_2_7796);;
            o_3801.set(i_2_7796, o_3801.get(j_3799));;
            o_3801.set(j_3799, v_3800);;
            i_2_7796 = i_2_7796 - 1;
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
        L_3788 = { let t0 = only_3787; if t0.some() { t0 } else { Sym(150) } };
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
        let mut j_2_7780: i64 = 0;
        let mut f_2_7781: f64 = f64::NAN;
        let mut g_2_7782: f64 = f64::NAN;
        i_3747 = i64f(m::floor(x_3745));
        j_3748 = i64f(m::floor(y_3746));
        f_3749 = (x_3745 - (i_3747 as f64));
        g_3750 = (y_3746 - (j_3748 as f64));
        f_2_7781 = ((f_3749 * f_3749) * (3.0 - (2.0 * f_3749)));;
        g_2_7782 = ((g_3750 * g_3750) * (3.0 - (2.0 * g_3750)));;
        a_3751 = i32i(i32i((i32i(j_3748) & i32i(63))) << (6 & 31));;
        b_3752 = i32i(i32i((i32i((j_3748 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7780 = (i32i((i_3747 + 1)) & i32i(63));;
        i_3747 = (i32i(i_3747) & i32i(63));;
        return ((((l_g_NZ_3709.get((a_3751 + i_3747)) * (1.0 - f_2_7781)) + (l_g_NZ_3709.get((a_3751 + j_2_7780)) * f_2_7781)) * (1.0 - g_2_7782)) + (((l_g_NZ_3709.get((b_3752 + i_3747)) * (1.0 - f_2_7781)) + (l_g_NZ_3709.get((b_3752 + j_2_7780)) * f_2_7781)) * g_2_7782));
    }

    fn f_cl_590_3(&self, v_3742: f64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < (a_3743 as f64)) { (a_3743 as f64) } else { (if (v_3742 > b_3744) { b_3744 } else { v_3742 }) });
    }

    fn f_fit_598(&self, f_3802: &R<S15>) {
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
        let mut m_3830: R<S23> = <R<S23>>::u();
        let mut cw_3831: f64 = f64::NAN;
        let mut lo_3832: f64 = f64::NAN;
        let mut hi_3833: f64 = f64::NAN;
        let mut ma_3834: f64 = f64::NAN;
        let mut mb_3835: f64 = f64::NAN;
        let mut y_2_7799: i64 = 0;
        let mut y_3_7800: i64 = 0;
        let mut y_4_7801: i64 = 0;
        let mut y_5_7802: i64 = 0;
        let mut y_6_7803: i64 = 0;
        let mut x_3_7805: i64 = 0;
        let mut x_4_7806: i64 = 0;
        let mut x_5_7807: i64 = 0;
        let mut d_3_7809: f64 = f64::NAN;
        let mut c_3_7811: i64 = 0;
        let mut c_4_7812: i64 = 0;
        let mut c_5_7813: i64 = 0;
        let mut b_3_7815: f64 = f64::NAN;
        let mut a_3_7817: f64 = f64::NAN;
        let mut a_4_7818: f64 = f64::NAN;
        let mut i_3_7820: i64 = 0;
        let mut i_4_7821: i64 = 0;
        let mut i_5_7822: i64 = 0;
        let mut p_3_7824: i64 = 0;
        let mut p_4_7825: f64 = f64::NAN;
        let mut j_3_7827: i64 = 0;
        let mut j_4_7828: i64 = 0;
        let mut q_3_7830: i64 = 0;
        let mut q_4_7831: f64 = f64::NAN;
        let mut g_3_7833: i64 = 0;
        let mut g_4_7834: f64 = f64::NAN;
        let mut g_5_7835: f64 = f64::NAN;
        let mut g_6_7836: f64 = f64::NAN;
        let mut g_7_7837: f64 = f64::NAN;
        let mut g_8_7838: f64 = f64::NAN;
        let mut e_3_7840: f64 = f64::NAN;
        let mut e_4_7841: R<S24> = <R<S24>>::u();
        let mut hi_3_7844: f64 = f64::NAN;
        let mut lo_3_7846: f64 = f64::NAN;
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
                g_3_7833 = ((((y_3816 + 1) * s_3813) + x_3815) + 1);;
                if (a_3819 > 0.0) {
                    A_3827.set(g_3_7833, (a_3819 / d_3822));;
                    H_3828.set(g_3_7833, ((b_3820 / a_3819) / 15.0));;
                    U_3829.set(g_3_7833, ((c_3821 / a_3819) / 15.0));;
                }
                x_3815 = x_3815 + 1;
            }
            y_3816 = y_3816 + 1;
        }
        e_3_7840 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3809))));;
        if (e_3_7840 > 1.01) {
            i_3_7820 = 0;;
            'l5: while (i_3_7820 < A_3827.len()) {
                { let t0 = i_3_7820; let t1 = self.f_cl_590_1((0.45 + ((H_3828.get(i_3_7820) - 0.45) * e_3_7840)), 0, 1); H_3828.set(t0, t1); };
                { let t2 = i_3_7820; let t3 = self.f_cl_590_1((0.4 + ((U_3829.get(i_3_7820) - 0.4) * e_3_7840)), 0, 1); U_3829.set(t2, t3); };
                i_3_7820 = i_3_7820 + 1;
            }
        }
        m_3830 = {  let t4 = R::new(S23 { w_: Cell::new((w_3811 as f64)), h_: Cell::new((h_3812 as f64)), sx_: Cell::new(sx_3809), sy_: Cell::new(sy_3810), A_: JC::new(A_3827.clone()), H_: JC::new(H_3828.clone()), U_: JC::new(U_3829.clone()), a_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), t_: JC::new(Ta::<f32>::new(((w_3811 * h_3812) as f64))), by_: JC::new(Ta::<i16>::new((w_3811 as f64))), ty_: JC::new(Ta::<i16>::new((w_3811 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3811 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3812 as f64))), rn_: JC::new(k_3803.r_.get()), fl_: Cell::new(fl_3814), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3802.m_.set(t4.clone()); t4 };;
        x_3_7805 = 0;;
        'l6: while (x_3_7805 < w_3811) {
            { let t8 = m_3830.by_.get(); let t9 = x_3_7805; let t10 = { let t5 = m_3830.ty_.get(); let t6 = x_3_7805; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7799 = 0;;
            'l7: while (y_2_7799 < h_3812) {
                if (A_3827.get(((((y_2_7799 + 1) * s_3813) + x_3_7805) + 1)) > 0.6) {
                    if (m_3830.ty_.r().geti(x_3_7805) < 0) {
                        m_3830.ty_.r().seti(x_3_7805, y_2_7799);;
                    }
                    m_3830.by_.r().seti(x_3_7805, y_2_7799);;
                }
                y_2_7799 = y_2_7799 + 1;
            }
            x_3_7805 = x_3_7805 + 1;
        }
        ma_3834 = 0.0;
        mb_3835 = 0.0;
        m_3830.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3830.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_7821 = 0;;
        'l8: while (i_4_7821 < 2) {
            c_3_7811 = 0;; y_3_7800 = 1;;
            'l9: while (y_3_7800 <= h_3812) {
                if (A_3827.get(((y_3_7800 * s_3813) + (if (i_4_7821 != 0) { (w_3811 - 1) } else { 2 }))) > 0.5) {
                    c_3_7811 = c_3_7811 + 1;
                }
                y_3_7800 = y_3_7800 + 1;
            }
            q_3_7830 = i64f({ let t11 = m_3830.L_.get(); let t12 = i_4_7821; let t13 = ((if (tr(k_3803.c_.get()) && ((c_3_7811 as f64) > (3.0 * sy_3810))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3809 * 1.1))) * self.f_cl_590_2((((c_3_7811 as f64) / 17.0) / sy_3810), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7841 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_7830 * h_3812) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7830 * h_3812) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7830 * h_3812) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7830 as f64))) });;
            let _ = m_3830.en_.r().push(e_4_7841.clone());
            d_3_7809 = (((f_3802.storm_.get() * 5.0) + (f_3802.id_.get() % 97.0)) + ((i_4_7821 * 40) as f64));;
            x_4_7806 = 0;;
            'l10: while (x_4_7806 < q_3_7830) {
                u_3808 = (((x_4_7806 as f64) + 0.5) / (q_3_7830 as f64));;
                j_3_7827 = (w_3811 - 1).min((3 + i64f(m::round(((x_4_7806 as f64) * 1.35)))));;
                if (i_4_7821 != 0) {
                    j_3_7827 = ((w_3811 - 1) - j_3_7827);;
                }
                g_4_7834 = m::max(0.0, (1.0 - (1.12 * u_3808)));;
                a_3_7817 = self.f_cl_590_2((m::pow(g_4_7834, 0.95) * (1.0 + ((0.55 * u_3808) * ((self.f_nz_591(((((x_4_7806 as f64) * 0.17) / sx_3809) + d_3_7809), 3.0) * 2.0) + self.f_nz_591(((((x_4_7806 as f64) * 0.45) / sx_3809) + d_3_7809), 9.0))))), 0.05, 1);;
                a_4_7818 = (1.0 - ((1.0 - a_3_7817) * m::min(1.0, ((x_4_7806 as f64) / 3.0))));;
                b_3_7815 = (((25.5 - (4.0 * u_3808)) + (3.0 * self.f_nz_591(((((x_4_7806 as f64) * 0.09) / sx_3809) + d_3_7809), 20.0))) * sy_3810);;
                lo_3832 = { let a_ = -1.0; hi_3833 = a_; a_ };;
                y_4_7801 = (h_3812 - 1);;
                'l11: while (y_4_7801 >= 0) {
                    if (A_3827.get(((((y_4_7801 + 1) * s_3813) + j_3_7827) + 1)) > 0.5) {
                        if (hi_3833 < 0.0) {
                            hi_3833 = (y_4_7801 as f64);;
                        }
                        lo_3832 = (y_4_7801 as f64);;
                    } else {
                        if ((hi_3833 >= 0.0) && ((lo_3832 - (y_4_7801 as f64)) > (1.5 * sy_3810))) {
                            break 'l11;
                        }
                    }
                    y_4_7801 = y_4_7801 - 1;
                }
                if ((x_4_7806 != 0) && (hi_3833 >= 0.0)) {
                    lo_3832 = (ma_3834 + ((lo_3832 - ma_3834) * 0.25));;
                    hi_3833 = (mb_3835 + ((hi_3833 - mb_3835) * 0.25));;
                } else {
                    if (x_4_7806 != 0) {
                        lo_3832 = ma_3834;;
                        hi_3833 = mb_3835;;
                    }
                }
                ma_3834 = lo_3832;;
                mb_3835 = hi_3833;;
                e_4_7841.m_.r().set(x_4_7806, (0.85 * m::min(1.0, (((x_4_7806 + 1) as f64) / 4.0))));;
                y_5_7802 = 0;;
                'l12: while (y_5_7802 < h_3812) {
                    'c12: {
                        g_5_7835 = (b_3_7815 + ((((y_5_7802 as f64) + 0.5) - b_3_7815) / (if ((y_5_7802 as f64) < b_3_7815) { a_4_7818 } else { (0.2 + (0.8 * a_4_7818)) })));;
                        p_3_7824 = i64f(m::floor(g_5_7835));;
                        if (((p_3_7824 < 0) && (k_3803.c_.get() == 2.0)) && (p_3_7824 > (-5))) {
                            p_3_7824 = 0;;
                        }
                        c_4_7812 = ((y_5_7802 * q_3_7830) + x_4_7806);;
                        if ((p_3_7824 < 0) || (p_3_7824 >= h_3812)) {
                            e_4_7841.k_.r().seti(c_4_7812, 0);;
                            break 'c12;
                        }
                        e_4_7841.p_.r().seti(c_4_7812, ((p_3_7824 * w_3811) + j_3_7827));;
                        g_6_7836 = ((0.5 + (self.f_nz_591((((((x_4_7806 as f64) * 0.1) / sx_3809) + ((y_5_7802 as f64) * 0.05)) + d_3_7809), ((((y_5_7802 as f64) * 0.62) / sy_3810) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7806 as f64) * 0.31) / sx_3809) + d_3_7809), ((((y_5_7802 as f64) * 0.9) / sy_3810) + 31.0)) * 0.45));;
                        { let t14 = e_4_7841.k_.get(); let t15 = c_4_7812; let t16 = self.f_cl_590_1((((g_6_7836 + 0.62) - ((1.25 * u_3808) * m::sqrt(u_3808))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7824 as f64) < (lo_3832 - 1.0)) {
                            { let t17 = e_4_7841.k_.get(); let t18 = c_4_7812; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7806 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7837 = self.f_cl_590_1((((p_3_7824 as f64) - lo_3832) / m::max(1.0, (hi_3833 - lo_3832))), 0, 1);;
                        { let t21 = e_4_7841.v_.get(); let t22 = c_4_7812; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7837)) + (0.4 * self.f_nz_591(((((x_4_7806 as f64) * 0.13) / sx_3809) + d_3_7809), ((((y_5_7802 as f64) * 0.3) / sy_3810) + 50.0)))) + ((if ((((if (i_4_7821 != 0) { 1 } else { (-1) }) as f64) * f_3802.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3808 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7802 = y_5_7802 + 1;
                }
                x_4_7806 = x_4_7806 + 1;
            }
            i_4_7821 = i_4_7821 + 1;
        }
        m_3830.F_.set(Ta::<f32>::new(((w_3811 * h_3812) as f64)));;
        i_5_7822 = 0;;
        'l13: while (i_5_7822 < 2) {
            if !tr(m_3830.L_.r().get(i_5_7822)) {
                y_6_7803 = 0;;
                'l14: while (y_6_7803 < h_3812) {
                    'c14: {
                        x_5_7807 = 0;;
                        'l15: while ((x_5_7807 < w_3811) && (A_3827.get((((y_6_7803 + 1) * s_3813) + (if (i_5_7822 != 0) { (w_3811 - x_5_7807) } else { (x_5_7807 + 1) }))) < 0.3)) {
                            m_3830.F_.r().seti(((y_6_7803 * w_3811) + (if (i_5_7822 != 0) { ((w_3811 - 1) - x_5_7807) } else { x_5_7807 })), 1);;
                            x_5_7807 = x_5_7807 + 1;
                        }
                        if (x_5_7807 >= w_3811) {
                            break 'c14;
                        }
                        j_4_7828 = 0;;
                        'l16: while ((j_4_7828 < 26) && ((x_5_7807 + j_4_7828) < w_3811)) {
                            c_5_7813 = (if (i_5_7822 != 0) { (((w_3811 - 1) - x_5_7807) - j_4_7828) } else { (x_5_7807 + j_4_7828) });;
                            g_8_7838 = ((0.45 + (self.f_nz_591(((((c_5_7813 as f64) * 0.09) / sx_3809) + ((i_5_7822 * 40) as f64)), ((((y_6_7803 as f64) * 0.34) / sy_3810) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7813 as f64) * 0.3) / sx_3809), ((((y_6_7803 as f64) * 0.8) / sy_3810) + 90.0)) * 0.35));;
                            { let t24 = m_3830.F_.get(); let t25 = ((y_6_7803 * w_3811) + c_5_7813); let t26 = m::max(m_3830.F_.r().get(((y_6_7803 * w_3811) + c_5_7813)), (1.0 - self.f_cl_590_1((((j_4_7828 as f64) - (sx_3809 * ((6.5 * self.f_cl_590_3(g_8_7838, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7803 as f64) / sy_3810) - 25.5) - (2.0 * self.f_nz_591((((c_5_7813 as f64) * 0.1) / sx_3809), 7.0)))))) * self.f_cl_590_1(((((y_6_7803 as f64) / sy_3810) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7828 = j_4_7828 + 1;
                        }
                    }
                    y_6_7803 = y_6_7803 + 1;
                }
            }
            i_5_7822 = i_5_7822 + 1;
        }
        m_3830.c_.set(k_3803.c_.get());;
        p_4_7825 = ((if fl_3814 { (148.0 - (k_3803.f_.get() + 10.0)) } else { (k_3803.f_.get() + 10.0) }) * sx_3809);;
        q_4_7831 = (f_3802.free_.get()[1] - f_3802.free_.get()[0]);;
        f_3802.rest_.set(((((f_3802.free_.get()[0] + f_3802.free_.get()[1]) / 2.0) - p_4_7825) + (((v3_3807 - 0.5) * q_4_7831) * 0.4)));;
        lo_3_7846 = ((f_3802.x1_.get() - (w_3811 as f64)) + 4.0);;
        hi_3_7844 = (f_3802.x0_.get() - 4.0);;
        if !tr(k_3803.c_.get()) {
            lo_3_7846 = { let a_ = f_3802.rest_.get(); hi_3_7844 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3802.rest_.get(), lo_3_7846, hi_3_7844))) as f64); f_3802.rest_.set(t27); };
        m_3830.Y_.set((i64f(m::round(((f_3802.base_.get() - (30.0 * sy_3810)) + ((v2_3806 - 0.5) * 1.6)))) as f64));;
        f_3802.row_.set(0.0);;
        f_3802.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3742: i64, a_3743: i64, b_3744: f64) -> f64 {
        return (if (v_3742 < a_3743) { (a_3743 as f64) } else { (if ((v_3742 as f64) > b_3744) { b_3744 } else { (v_3742 as f64) }) });
    }

    fn f_step_599(&self, f_3836: &R<S15>, w_3837: f64, t_3838: f64) -> R<S15> {
        let mut dt_3839: f64 = f64::NAN;
        let mut u_3840: f64 = f64::NAN;
        let mut i_3841: f64 = f64::NAN;
        let mut p_3842: f64 = f64::NAN;
        let mut a_3843: f64 = f64::NAN;
        let mut m_3844: R<S23> = <R<S23>>::u();
        let mut k_3845: f64 = f64::NAN;
        let mut x_3846: f64 = f64::NAN;
        let mut n_3847: f64 = f64::NAN;
        let mut w_2_7847: f64 = f64::NAN;
        let mut p_2_7848: i64 = 0;
        let mut p_3_7849: f64 = f64::NAN;
        let mut p_4_7850: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7851: i64 = 0;
        let mut a_3_7852: f64 = f64::NAN;
        let mut u_2_7853: f64 = f64::NAN;
        let mut u_3_7854: f64 = f64::NAN;
        let mut u_4_7855: f64 = f64::NAN;
        let mut i_3_7857: i64 = 0;
        let mut k_3_7859: f64 = f64::NAN;
        let mut k_4_7860: f64 = f64::NAN;
        dt_3839 = (t_3838 - f_3836.t_.get());
        f_3836.t_.set(t_3838);;
        if !((dt_3839 > 0.0) && (dt_3839 < 0.3)) {
            dt_3839 = (if (dt_3839 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7847 = self.f_cl_590_0(w_3837, 0.0, 1.0);;
        if !tr(f_3836.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3836.w_.set(t2); t2 }; f_3836.bolt_.set(t1); t1 }; f_3836.flash_.set(t0); };
            if (w_2_7847 < 0.004) {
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
            f_3836.u_.set((if tr(f_3836.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7847) + 1e-9) }));;
            self.f_fit_598(&f_3836);
        }
        m_3844 = f_3836.m_.get();;
        f_3836.born_.set(1.0);;
        p_3842 = (1.0 - w_2_7847);;
        a_3843 = (dt_3839 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3842 - f_3836.u_.get()))))), ((0.03 + (0.7 * (if (f_3836.side_.get() > 0.0) { (1.03 - f_3836.u_.get()) } else { (f_3836.u_.get() + 0.02) }))) + (if (f_3836.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3836.u_.set((if (p_3842 > f_3836.u_.get()) { m::min(p_3842, (f_3836.u_.get() + a_3843)) } else { m::max(p_3842, (f_3836.u_.get() - a_3843)) }));;
        f_3836.w_.set(w_2_7847);;
        u_3840 = self.f_cl_590_1(((f_3836.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3840 >= 0.999) && (w_2_7847 < 0.004)) {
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
        if ((w_2_7847 > 0.8) && (u_3840 < 0.2)) {
            {  let t8 = f_3836.clk_.get(); let t9 = (t8 + dt_3839); f_3836.clk_.set(t9);  };
        }
        {  let t10 = f_3836.ub_.get(); let t11 = (t10 + dt_3839); f_3836.ub_.set(t11);  };
        if (((f_3836.clk_.get() >= f_3836.tb_.get()) && (w_2_7847 > 0.8)) && (u_3840 < 0.2)) {
            i_3841 = ((f_3836.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3836.id_.get() + 5.0), f_3836.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3836.tb_.get(); let t13 = (t12 + self.g_GAP_3713.getf(i_3841)); f_3836.tb_.set(t13);  };
            f_3836.bs_.set(i_3841);;
            f_3836.ub_.set(0.0);;
            k_3845 = f_3836.last_.get();;
            a_2_7851 = 0;;
            'l1: while (a_2_7851 < 6) {
                x_3846 = (0.08 + (0.84 * self.f_hs_588_1(((f_3836.id_.get() + (f_3836.storm_.get() * 7.0)) + ((a_2_7851 * 3) as f64)), f_3836.nb_.get())));;
                if (m::abs((x_3846 - k_3845)) > 0.2) {
                    p_2_7848 = i64f(m::round(((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))) - f_3836.X_.get())));;
                    if (((p_2_7848 > 0) && ((p_2_7848 as f64) < m_3844.w_.get())) && (((m_3844.by_.r().geti(p_2_7848) - m_3844.ty_.r().geti(p_2_7848)) as f64) > (5.0 * m_3844.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7851 = a_2_7851 + 1;
            }
            f_3836.last_.set(x_3846);;
            f_3836.px_.set((f_3836.x0_.get() + (x_3846 * (f_3836.x1_.get() - f_3836.x0_.get()))));;
            p_3_7849 = self.f_cl_590_4(i64f(m::round((f_3836.px_.get() - f_3836.X_.get()))), 0, (m_3844.w_.get() - 1.0));;
            {  let t14 = (if (m_3844.by_.r().getif(p_3_7849) < 0) { (f_3836.base_.get() - (8.0 * m_3844.sy_.get())) } else { ((m_3844.Y_.get() + (m_3844.ty_.r().getif(p_3_7849) as f64)) + (((m_3844.by_.r().getif(p_3_7849) - m_3844.ty_.r().getif(p_3_7849)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3836.nb_.get(), f_3836.id_.get()))))) }); f_3836.py_.set(t14); };
            {  let t15 = f_3836.nb_.get(); let n_ = t15 + 1.0; f_3836.nb_.set(n_);  };
        }
        a_3_7852 = 0.0;;
        f_3836.bolt_.set(1e-9);;
        if (f_3836.ub_.get() < 2.4) {
            p_4_7850 = self.g_PUL_3715.getf(((((f_3836.nb_.get() * 2.0) + f_3836.id_.get()) + f_3836.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                p_4_7850 = self.g_PUL_3715.get(((i32f(f_3836.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7857 = 0;;
            'l2: while (i_3_7857 < p_4_7850.len()) {
                'c2: {
                    u_2_7853 = (f_3836.ub_.get() - p_4_7850.at(i_3_7857)[0]);;
                    if (u_2_7853 < 0.0) {
                        break 'c2;
                    }
                    u_3_7854 = ((if (u_2_7853 < 0.07) { (u_2_7853 / 0.07) } else { m::exp(((-(u_2_7853 - 0.07)) * 4.2)) }) * p_4_7850.at(i_3_7857)[1]);;
                    if (u_3_7854 >= a_3_7852) {
                        a_3_7852 = u_3_7854;;
                        {  let t16 = ((if (((i_3_7857 != 0) && same(f_3836.bid_.get(), f_3836.nb_.get())) && tr(f_3836.pn_.get())) { f_3836.bx_.get() } else { f_3836.px_.get() }) + (((self.f_hs_588_0(f_3836.nb_.get(), i_3_7857) - 0.5) * 17.0) * m_3844.sx_.get())); f_3836.fx_.set(t16); };
                        {  let t17 = (f_3836.py_.get() + (((self.f_hs_588_0(f_3836.nb_.get(), (i_3_7857 + 5)) - 0.5) * 6.0) * m_3844.sy_.get())); f_3836.fy_.set(t17); };
                    }
                }
                i_3_7857 = i_3_7857 + 1;
            }
            if tr(self.g_BLT_3714.getf(f_3836.bs_.get())) {
                u_4_7855 = ((f_3836.ub_.get() - p_4_7850.at(1)[0]) - 0.03);;
                k_3_7859 = (0.11 + (0.09 * self.f_hs_588_0(f_3836.nb_.get(), 9)));;
                if (u_4_7855 >= 0.0) {
                    f_3836.bolt_.set((if (u_4_7855 < k_3_7859) { 1.0 } else { m::exp(((-(u_4_7855 - k_3_7859)) * 6.0)) }));;
                }
                if (f_3836.bolt_.get() < 0.03) {
                    f_3836.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7860 = (self.f_cl_590_1(((w_2_7847 - 0.7) * 5.0), 0, 1) * f_3836.gain_.get());;
        f_3836.flash_.set((if (a_3_7852 < 0.02) { 1e-9 } else { (a_3_7852 * k_4_7860) }));;
        {  let t18 = f_3836.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7860)); f_3836.bolt_.set(t19);  };
        return f_3836.clone();
    }

    fn f_skyFill_859(&self, bg_5994: &Arr<Arr<f64>>, y1_5995: i64) {
        let l_g_GR_5828 = self.g_GR_5828.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_5996: i64 = 0;
        let mut x_5997: i64 = 0;
        let mut u_5998: Arr<f64> = <Arr<f64>>::u();
        let mut i_5999: i64 = 0;
        let mut e_6000: i64 = 0;
        let mut g_6001: f64 = f64::NAN;
        y_5996 = 0;;
        'l1: while (y_5996 < y1_5995) {
            u_5998 = bg_5994.get(y_5996);; i_5999 = ((y_5996 * 128) * 3);; e_6000 = (i_5999 + (128 * 3));; x_5997 = (y_5996 * 128);;
            'l2: while (i_5999 < e_6000) {
                g_6001 = (1.0 + l_g_GR_5828.get(x_5997));;
                l_g_fb_5.set(i_5999, m::min(255.0, (u_5998.get(0) * g_6001)));;
                l_g_fb_5.set((i_5999 + 1), m::min(255.0, (u_5998.get(1) * g_6001)));;
                l_g_fb_5.set((i_5999 + 2), m::min(255.0, (u_5998.get(2) * g_6001)));;
                i_5999 = (i_5999 + 3);; x_5997 = x_5997 + 1;
            }
            y_5996 = y_5996 + 1;
        }
    }

    fn f_hs_831_0(&self, n_5865: f64) -> f64 {
        let mut n_2_8807: f64 = f64::NAN;
        n_2_8807 = (m::sin(((n_5865 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8807 - (i64f(m::floor(n_2_8807)) as f64));
    }

    fn f_hl_847_0(&self, n_5945: f64) -> f64 {
        let mut v_5946: f64 = f64::NAN;
        v_5946 = self.g_HL_5798.get(n_5945);
        return (if v_5946.is_nan() { { let t0 = n_5945; let t1 = self.f_hs_831_0(n_5945); self.g_HL_5798.set(t0, t1); t1 } } else { v_5946 });
    }

    fn f_hs_831_1(&self, n_5865: i64) -> f64 {
        let mut n_2_8807: f64 = f64::NAN;
        n_2_8807 = (m::sin((((n_5865 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8807 - (i64f(m::floor(n_2_8807)) as f64));
    }

    fn f_hl_847_1(&self, n_5945: i64) -> f64 {
        let mut v_5946: f64 = f64::NAN;
        v_5946 = self.g_HL_5798.get((n_5945 as f64));
        return (if v_5946.is_nan() { { let t0 = n_5945; let t1 = self.f_hs_831_1(n_5945); self.g_HL_5798.set((t0 as f64), t1); t1 } } else { v_5946 });
    }

    fn f_q_837(&self, x_5884: f64, y_5885: f64, c_5886: &Arr<f64>, a_5887: f64) {
        let l_g_TM_5780 = self.g_TM_5780.sl();
        let l_g_TB_5779 = self.g_TB_5779.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_5888: i64 = 0;
        let mut i_5889: i64 = 0;
        let mut x_2_8811: i64 = 0;
        let mut y_2_8812: i64 = 0;
        x_2_8811 = i64f(m::floor(x_5884));;
        y_2_8812 = i64f(m::floor(y_5885));;
        if ((((x_2_8811 < 0) || (y_2_8812 < 0)) || (x_2_8811 >= 128)) || (y_2_8812 >= 64)) {
            return;
        }
        n_5888 = ((y_2_8812 * 128) + x_2_8811);
        i_5889 = (n_5888 * 3);
        if (self.g_ton_5781.get() != 0) {
            if !(l_g_TM_5780.geti(n_5888) != 0) {
                if (a_5887 < 1.0) {
                    return;
                }
                l_g_TM_5780.seti(n_5888, 1);;
                if ((x_2_8811 as f64) < self.g_bx0_5782.get()) {
                    self.g_bx0_5782.set((x_2_8811 as f64));;
                }
                if ((x_2_8811 as f64) > self.g_bx1_5783.get()) {
                    self.g_bx1_5783.set((x_2_8811 as f64));;
                }
                if ((y_2_8812 as f64) < self.g_by0_5784.get()) {
                    self.g_by0_5784.set((y_2_8812 as f64));;
                }
                if ((y_2_8812 as f64) > self.g_by1_5785.get()) {
                    self.g_by1_5785.set((y_2_8812 as f64));;
                }
            }
            if (a_5887.is_nan() || (a_5887 >= 1.0)) {
                l_g_TB_5779.set(i_5889, c_5886.get(0));;
                l_g_TB_5779.set((i_5889 + 1), c_5886.get(1));;
                l_g_TB_5779.set((i_5889 + 2), c_5886.get(2));;
            } else {
                if (a_5887 > 0.0) {
                    { let t0 = i_5889; let t1 = l_g_TB_5779.get(t0); let t2 = (t1 + ((c_5886.get(0) - l_g_TB_5779.get(i_5889)) * a_5887)); l_g_TB_5779.set(t0, t2);  };
                    { let t3 = (i_5889 + 1); let t4 = l_g_TB_5779.get(t3); let t5 = (t4 + ((c_5886.get(1) - l_g_TB_5779.get((i_5889 + 1))) * a_5887)); l_g_TB_5779.set(t3, t5);  };
                    { let t6 = (i_5889 + 2); let t7 = l_g_TB_5779.get(t6); let t8 = (t7 + ((c_5886.get(2) - l_g_TB_5779.get((i_5889 + 2))) * a_5887)); l_g_TB_5779.set(t6, t8);  };
                }
            }
        } else {
            if (a_5887.is_nan() || (a_5887 >= 1.0)) {
                l_g_fb_5.set(i_5889, c_5886.get(0));;
                l_g_fb_5.set((i_5889 + 1), c_5886.get(1));;
                l_g_fb_5.set((i_5889 + 2), c_5886.get(2));;
            } else {
                if (a_5887 > 0.0) {
                    { let t9 = i_5889; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_5886.get(0) - (l_g_fb_5.geti(i_5889) as f64)) * a_5887)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (i_5889 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_5886.get(1) - (l_g_fb_5.geti((i_5889 + 1)) as f64)) * a_5887)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (i_5889 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_5886.get(2) - (l_g_fb_5.geti((i_5889 + 2)) as f64)) * a_5887)); l_g_fb_5.set(t15, t17);  };
                }
            }
        }
    }

    fn f_sm_830_0(&self, p_5861: f64, a_5862: i64, b_5863: f64) -> f64 {
        let mut t_5864: f64 = f64::NAN;
        t_5864 = self.f_clamp_828_0(((p_5861 - (a_5862 as f64)) / (b_5863 - (a_5862 as f64))), 0, 1);
        return ((t_5864 * t_5864) * (3.0 - (2.0 * t_5864)));
    }

    fn f_glo_843_0(&self, cx_5927: i64, cy_5928: f64, r_5929: i64, c_5930: &Arr<f64>, a_5931: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5932: Ta<f32> = <Ta<f32>>::u();
        let mut n_5933: i64 = 0;
        let mut x_5934: i64 = 0;
        let mut y_5935: i64 = 0;
        let mut d_5936: f64 = f64::NAN;
        let mut i_5937: i64 = 0;
        let mut cx_2_8828: i64 = 0;
        let mut cy_2_8829: i64 = 0;
        let mut y_3_8831: i64 = 0;
        let mut x_3_8833: i64 = 0;
        let mut d_3_8835: f64 = f64::NAN;
        cx_2_8828 = cx_5927;;
        cy_2_8829 = i64f(m::round(cy_5928));;
        g_5932 = self.g_GM_5792.get((r_5929 as f64));
        n_5933 = ((2 * r_5929) + 1);
        if (a_5931 <= 0.01) {
            return;
        }
        if !g_5932.clone().some() {
            g_5932 = { let t0 = r_5929; let t1 = Ta::<f32>::new(((n_5933 * n_5933) as f64)); self.g_GM_5792.set((t0 as f64), t1.clone()); t1 };;
            y_5935 = (-r_5929);;
            'l1: while (y_5935 <= r_5929) {
                x_5934 = (-r_5929);;
                'l2: while (x_5934 <= r_5929) {
                    d_5936 = m::max(0.0, (1.0 - (m::sqrt((((x_5934 * x_5934) + (y_5935 * y_5935)) as f64)) / (r_5929 as f64))));;
                    g_5932.set(((((y_5935 + r_5929) * n_5933) + x_5934) + r_5929), ((d_5936 * d_5936) * (1.6 - (0.6 * d_5936))));;
                    x_5934 = x_5934 + 1;
                }
                y_5935 = y_5935 + 1;
            }
        }
        y_3_8831 = 0.max((cy_2_8829 - r_5929));;
        'l3: while (y_3_8831 <= (64 - 1).min((cy_2_8829 + r_5929))) {
            x_3_8833 = 0.max((cx_2_8828 - r_5929));;
            'l4: while (x_3_8833 <= (128 - 1).min((cx_2_8828 + r_5929))) {
                'c4: {
                    d_3_8835 = (g_5932.get(((((((y_3_8831 - cy_2_8829) + r_5929) * n_5933) + x_3_8833) - cx_2_8828) + r_5929)) * a_5931);;
                    if !tr(d_3_8835) {
                        break 'c4;
                    }
                    i_5937 = (((y_3_8831 * 128) + x_3_8833) * 3);;
                    { let t2 = i_5937; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5930.get(0) * d_3_8835) * (1.0 - ((l_g_fb_5.geti(i_5937) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5937 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5930.get(1) * d_3_8835) * (1.0 - ((l_g_fb_5.geti((i_5937 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5937 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5930.get(2) * d_3_8835) * (1.0 - ((l_g_fb_5.geti((i_5937 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8833 = x_3_8833 + 1;
            }
            y_3_8831 = y_3_8831 + 1;
        }
    }

    fn f_dsc_840_0(&self, cx_5906: i64, cy_5907: i64, r_5908: f64, c_5909: &Arr<f64>, a_5910: f64) {
        let mut y_5911: i64 = 0;
        let mut h_5912: f64 = f64::NAN;
        let mut x_5913: i64 = 0;
        y_5911 = i64f(m::ceil(((cy_5907 as f64) - r_5908)));
        'l1: while ((y_5911 as f64) <= ((cy_5907 as f64) + r_5908)) {
            h_5912 = m::sqrt(m::max(0.0, ((r_5908 * r_5908) - (((y_5911 - cy_5907) * (y_5911 - cy_5907)) as f64))));
            x_5913 = i64f(m::ceil(((cx_5906 as f64) - h_5912)));
            'l2: while ((x_5913 as f64) <= ((cx_5906 as f64) + h_5912)) {
                self.f_q_837((x_5913 as f64), (y_5911 as f64), &c_5909, a_5910);
                x_5913 = x_5913 + 1;
            }
            y_5911 = y_5911 + 1;
        }
    }

    fn f_dsc_840_1(&self, cx_5906: i64, cy_5907: f64, r_5908: f64, c_5909: &Arr<f64>, a_5910: f64) {
        let mut y_5911: i64 = 0;
        let mut h_5912: f64 = f64::NAN;
        let mut x_5913: i64 = 0;
        y_5911 = i64f(m::ceil((cy_5907 - r_5908)));
        'l1: while ((y_5911 as f64) <= (cy_5907 + r_5908)) {
            h_5912 = m::sqrt(m::max(0.0, ((r_5908 * r_5908) - (((y_5911 as f64) - cy_5907) * ((y_5911 as f64) - cy_5907)))));
            x_5913 = i64f(m::ceil(((cx_5906 as f64) - h_5912)));
            'l2: while ((x_5913 as f64) <= ((cx_5906 as f64) + h_5912)) {
                self.f_q_837((x_5913 as f64), (y_5911 as f64), &c_5909, a_5910);
                x_5913 = x_5913 + 1;
            }
            y_5911 = y_5911 + 1;
        }
    }

    fn f_bar_838_0(&self, x_5890: i64, y_5891: f64, w_5892: i64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = x_5890;;
        y_2_8814 = i64f(m::round(y_5891));;
        w_2_8815 = w_5892;;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_heavens_879(&self, wn_6167: f64, w_6162: &Ta<f64>, y_6149: &Cell<f64>, snow_6177: &Arr<f64>, t_6160: f64, sunV_6178: f64, s_6144: &R<S8>, low_6176: &Arr<f64>, sunD_6180: f64, moonV_6179: f64, P_6171: &R<S13>, moonD_6181: f64) {
        let l_g_SL_5821 = self.g_SL_5821.sl();
        let mut a_6570: f64 = f64::NAN;
        let mut i_6578: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut a_2_8923: f64 = f64::NAN;
        a_6570 = (wn_6167 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.7, 0.9, 0.0, 0.5, 0.0, 0.0, 0.7, 0.0, 0.0, 0.4, 0.0]), &w_6162));;
        if (a_6570 > 0.03) {
            i_6578 = 0;;
            'l1: while (i_6578 < 40) {
                x_6588 = i64f(m::floor((self.f_hl_847_0(((i_6578 as f64) * 3.1)) * 128.0)));;
                y_6149.set((i64f(m::floor((self.f_hl_847_0(((i_6578 as f64) * 7.7)) * 30.0))) as f64));;
                if ((y_6149.get() < ((l_g_SL_5821.geti(x_6588) - 1) as f64)) && (((((x_6588 - 111) * (x_6588 - 111)) as f64) + ((y_6149.get() - 13.0) * (y_6149.get() - 13.0))) > 90.0)) {
                    self.f_q_837((x_6588 as f64), y_6149.get(), &snow_6177, ((a_6570 * (0.35 + (0.4 * self.f_hl_847_1(i_6578)))) * (0.85 + (0.15 * m::sin(((t_6160 * 0.7) + ((i_6578 * 2) as f64)))))));
                }
                i_6578 = i_6578 + 1;
            }
        }
        if (((sunV_6178 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))) > 0.02) && (s_6144.d[8].get() < 48.0)) {
            self.f_glo_843_0(27, s_6144.d[8].get(), 38, &low_6176, (0.5 * m::min(1.0, ((sunV_6178 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))) * 1.3))));
            a_2_8923 = m::min(1.0, ((sunD_6180 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))) * 1.3));;
            self.f_dsc_840_0(27, i64f(m::round(s_6144.d[8].get())), 7.4, &self.f_mx_832(&low_6176, &Arr::<f64>::of(vec![255.0, 120.0, 50.0]), 0.35), (0.55 * a_2_8923));
            self.f_dsc_840_0(27, i64f(m::round(s_6144.d[8].get())), 5.6, &self.f_mx_832(&low_6176, &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), 0.6), a_2_8923);
        }
        if (((moonV_6179 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))) > 0.02) && (s_6144.d[9].get() > -8.0)) {
            y_6149.set((i64f(m::round(s_6144.d[9].get())) as f64));;
            self.f_glo_843_0(111, y_6149.get(), 26, &P_6171.d[6].get(), (0.5 * (moonV_6179 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5)))));
            self.f_dsc_840_1(111, y_6149.get(), 5.8, &Arr::<f64>::of(vec![250.0, 244.0, 222.0]), m::min(1.0, ((moonD_6181 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))) * 1.6)));
            self.f_bar_838_0((111 - 3), (y_6149.get() - 3.0), 3, 1, &Arr::<f64>::of(vec![220.0, 214.0, 202.0]), (moonD_6181 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))));
            self.f_bar_838_0((111 - 4), (y_6149.get() - 2.0), 2, 2, &Arr::<f64>::of(vec![224.0, 218.0, 206.0]), (moonD_6181 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))));
            self.f_bar_838_0((111 + 2), y_6149.get(), 2, 2, &Arr::<f64>::of(vec![224.0, 218.0, 206.0]), (moonD_6181 * (1.0 - self.f_sm_830_0(w_6162.get(10), 0, 0.5))));
        }
    }

    fn f_mod_833_0(&self, a_5869: f64, b_5870: i64) -> f64 {
        return (((a_5869 % (b_5870 as f64)) + (b_5870 as f64)) % (b_5870 as f64));
    }

    fn f_band_863(&self, X_6020: f64, y0_6021: f64, L_6022: f64, h_6023: i64, c1_6024: &Arr<f64>, c2_6025: &Arr<f64>, c3_6026: &Arr<f64>, a_6027: f64, sd_6028: i64, sh_6029: f64, ik_6030: &Arr<f64>) {
        let l_g_SL_5821 = self.g_SL_5821.sl();
        let mut x_6031: i64 = 0;
        let mut u_6032: i64 = 0;
        let mut e_6033: f64 = f64::NAN;
        let mut t_6034: f64 = f64::NAN;
        let mut b_6035: i64 = 0;
        let mut y_6036: f64 = f64::NAN;
        let mut k_6037: i64 = 0;
        let mut X_2_8858: i64 = 0;
        let mut t_2_8862: i64 = 0;
        let mut y_2_8865: f64 = f64::NAN;
        X_2_8858 = i64f(m::round(X_6020));;
        x_6031 = 0.max(X_2_8858);;
        'l1: while ((x_6031 as f64) < m::min(128.0, ((X_2_8858 as f64) + L_6022))) {
            u_6032 = (x_6031 - X_2_8858);;
            k_6037 = i64f(m::floor((((u_6032 as f64) / 5.0) + (0.4 * self.f_hl_847_1(sd_6028)))));;
            e_6033 = m::min((u_6032 as f64), ((L_6022 - 1.0) - (u_6032 as f64)));;
            t_6034 = (((h_6023 as f64) * (0.55 + (0.45 * self.f_hl_847_0((((k_6037 as f64) * 3.7) + (sd_6028 as f64)))))) * m::min(1.0, (0.3 + (e_6033 / (L_6022 * 0.2)))));;
            b_6035 = (if (self.f_hl_847_0((((i64f(m::floor(((u_6032 as f64) / 7.0))) as f64) * 5.1) + (sd_6028 as f64))) < 0.4) { 1 } else { 0 });;
            if (e_6033 < 4.0) {
                b_6035 = 0;;
            }
            t_2_8862 = 1.max(i64f(m::round(t_6034)));;
            y_6036 = (y0_6021 - (t_2_8862 as f64));;
            'l2: while (y_6036 <= (y0_6021 + (b_6035 as f64))) {
                self.f_q_837((x_6031 as f64), y_6036, &(if (y_6036 < (y0_6021 - ((t_2_8862 as f64) * 0.45))) { c1_6024.clone() } else { (if (y_6036 < y0_6021) { c2_6025.clone() } else { c3_6026.clone() }) }), a_6027);
                y_6036 = y_6036 + 1.0;
            }
            if (sh_6029 > 0.02) {
                y_2_8865 = ((y0_6021 + (b_6035 as f64)) + 1.0);;
                'l3: while (y_2_8865 < (((y0_6021 + (b_6035 as f64)) + 3.0) + ((if (e_6033 > 8.0) { 1 } else { 0 }) as f64))) {
                    if ((((x_6031 + 2) < 128) && (y_2_8865 >= (l_g_SL_5821.geti((x_6031 + 2)) as f64))) && (y_2_8865 < 43.0)) {
                        self.f_q_837(((x_6031 + 2) as f64), y_2_8865, &ik_6030, sh_6029);
                    }
                    y_2_8865 = y_2_8865 + 1.0;
                }
            }
            x_6031 = x_6031 + 1;
        }
    }

    fn f_streak_880(&self, X_6244: f64, y_6245: f64, L_6246: i64, c_6247: &Arr<f64>, a_6248: f64, h_6249: i64) {
        let mut x_6250: i64 = 0;
        let mut u_6251: f64 = f64::NAN;
        let mut th_6252: f64 = f64::NAN;
        let mut j_6253: i64 = 0;
        x_6250 = 0.max(i64f(m::floor(X_6244)));;
        'l1: while ((x_6250 as f64) < m::min(128.0, (X_6244 + (L_6246 as f64)))) {
            u_6251 = (((x_6250 as f64) - X_6244) / (L_6246 as f64));;
            th_6252 = ((({ let t0 = h_6249; if (t0 != 0) { t0 } else { 2 } } as f64) * m::pow(m::sin((u_6251 * 3.141592653589793)), 0.5)) + (0.5 * m::sin(((u_6251 * 9.0) + y_6245))));;
            j_6253 = 0;
            'l2: while ((j_6253 as f64) < th_6252) {
                self.f_q_837((x_6250 as f64), (y_6245 + (j_6253 as f64)), &c_6247, a_6248);
                j_6253 = j_6253 + 1;
            }
            x_6250 = x_6250 + 1;
        }
    }

    fn f_lid_881(&self, a_6254: f64, d_6255: i64, c_6256: &Arr<f64>, s_6144: &R<S8>, y_6149: &Cell<f64>) {
        let mut x_6589: i64 = 0;
        let mut u_6599: f64 = f64::NAN;
        x_6589 = 0;;
        'l1: while (x_6589 < 128) {
            u_6599 = (((d_6255 as f64) + (2.0 * m::sin((((x_6589 as f64) * 0.035) + (s_6144.d[24].get() * 0.03))))) + (0.9 * m::sin(((x_6589 as f64) * 0.09))));;
            y_6149.set(0.0);;
            'l2: while (y_6149.get() < (u_6599 + 6.0)) {
                self.f_q_837((x_6589 as f64), y_6149.get(), &c_6256, ((if (y_6149.get() < u_6599) { 0.7 } else { (if (y_6149.get() < (u_6599 + 3.0)) { 0.4 } else { 0.18 }) }) * a_6254));
                y_6149.set(y_6149.get() + 1.0);
            }
            x_6589 = x_6589 + 1;
        }
    }

    fn f_bar_838_1(&self, x_5890: i64, y_5891: f64, w_5892: f64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = x_5890;;
        y_2_8814 = i64f(m::round(y_5891));;
        w_2_8815 = i64f(m::round(w_5892));;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_sm_830_1(&self, p_5861: f64, a_5862: i64, b_5863: i64) -> f64 {
        let mut t_5864: f64 = f64::NAN;
        t_5864 = self.f_clamp_828_0(((p_5861 - (a_5862 as f64)) / ((b_5863 - a_5862) as f64)), 0, 1);
        return ((t_5864 * t_5864) * (3.0 - (2.0 * t_5864)));
    }

    fn f_sl_878(&self, i_6242: i64, s_6144: &R<S8>) -> f64 {
        let mut e_6243: f64 = f64::NAN;
        e_6243 = self.f_sm_830_1(s_6144.mv_.r().get(i_6242), 0, 1);
        if (e_6243 < 0.01) {
            s_6144.sg_.r().seti(i_6242, (-1));;
        } else {
            if (e_6243 > 0.99) {
                s_6144.sg_.r().seti(i_6242, 1);;
            }
        }
        return (s_6144.sg_.r().get(i_6242) * (1.0 - e_6243));
    }

    fn f_clamp_828_2(&self, v_5855: i64, a_5856: i64, b_5857: i64) -> i64 {
        return (if (v_5855 < a_5856) { a_5856 } else { (if (v_5855 > b_5857) { b_5857 } else { v_5855 }) });
    }

    fn f_mass_869(&self, x0_6112: f64, x1_6113: f64, top_6114: &FnV<dyn Fn(&W, f64) -> f64 + 'static>, bot_6115: &FnV<dyn Fn(&W, f64) -> f64 + 'static>, c1_6116: &Arr<f64>, c2_6117: &Arr<f64>, c3_6118: &Arr<f64>, m1_6119: &FnV<dyn Fn(&W, f64) -> f64 + 'static>, m2_6120: &FnV<dyn Fn(&W, f64) -> f64 + 'static>) {
        let mut x_6121: i64 = 0;
        let mut y_6122: i64 = 0;
        let mut t_6123: f64 = f64::NAN;
        let mut b_6124: f64 = f64::NAN;
        let mut h_6125: f64 = f64::NAN;
        let mut p_6126: f64 = f64::NAN;
        let mut e_6127: f64 = f64::NAN;
        x_6121 = 0.max(i64f(m::floor(x0_6112)));;
        'l1: while ((x_6121 as f64) < m::min(128.0, x1_6113)) {
            'c1: {
                t_6123 = (top_6114.f())(self, (x_6121 as f64));;
                b_6124 = (bot_6115.f())(self, (x_6121 as f64));;
                h_6125 = (b_6124 - t_6123);;
                if (h_6125 < 0.6) {
                    break 'c1;
                }
                p_6126 = (t_6123 + (h_6125 * (m1_6119.f())(self, (x_6121 as f64))));;
                e_6127 = (t_6123 + (h_6125 * (m2_6120.f())(self, (x_6121 as f64))));;
                y_6122 = 0.max(i64f(m::round(t_6123)));;
                'l2: while (((y_6122 as f64) < b_6124) && (y_6122 < 64)) {
                    self.f_q_837((x_6121 as f64), (y_6122 as f64), &(if ((y_6122 as f64) < p_6126) { c1_6116.clone() } else { (if ((y_6122 as f64) < e_6127) { c2_6117.clone() } else { c3_6118.clone() }) }), f64::NAN);
                    y_6122 = y_6122 + 1;
                }
            }
            x_6121 = x_6121 + 1;
        }
    }

    fn f_heap_883(&self, a_6261: f64, s_6144: &R<S8>, snow_6177: &Arr<f64>, low_6176: &Arr<f64>, wu_6166: f64, P_6171: &R<S13>) {
        let mut X_6262: f64 = f64::NAN;
        let mut l_6263: Arr<f64> = <Arr<f64>>::u();
        let mut m1_6264: Arr<f64> = <Arr<f64>>::u();
        let mut d1_6265: Arr<f64> = <Arr<f64>>::u();
        let mut T_6266: Arr<f64> = <Arr<f64>>::u();
        X_6262 = ((self.f_mod_833_0(((8.0 + (s_6144.d[24].get() * 0.12)) + 60.0), 210) - 60.0) + (a_6261 * 70.0));
        l_6263 = self.f_mx_832(&snow_6177, &low_6176, (0.3 * wu_6166));
        m1_6264 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.3), &low_6176, (0.25 * wu_6166));
        d1_6265 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.6), &low_6176, (0.3 * wu_6166));
        T_6266 = Arr::<f64>::of(vec![2.0, 3.0, 3.0, 5.0, 6.0, 6.0, 8.0, 9.0, 9.0, 8.0, 6.0, 7.0, 7.0, 5.0, 3.0, 3.0, 2.0, 1.0]);
        self.f_mass_869(X_6262, (X_6262 + 40.0), &{ let T_6266 = T_6266.clone(); let X_6262 = X_6262.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6267: f64 = a0_;         return (27.0 - T_6266.clone().get(w_.f_clamp_828_2(i64f(m::floor(((x_6267 - X_6262) / 2.3))), 0, 17)));
 } }); FnV::of(r_) }, &{  let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { {          return 28.0;
 } }); FnV::of(r_) }, &l_6263, &m1_6264, &d1_6265, &{ let X_6262 = X_6262.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6268: f64 = a0_;         return (0.5 + (0.2 * w_.f_hl_847_1((i64f(m::floor(((x_6268 - X_6262) / 4.0))) + 60))));
 } }); FnV::of(r_) }, &{  let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { {          return 0.84;
 } }); FnV::of(r_) });
    }

    fn f_mod_833_1(&self, a_5869: i64, b_5870: i64) -> f64 {
        return ((((a_5869 as f64) % (b_5870 as f64)) + (b_5870 as f64)) % (b_5870 as f64));
    }

    fn f_shower_888(&self, a_6269: f64, snow_6177: &Arr<f64>, low_6176: &Arr<f64>, wu_6166: f64, P_6171: &R<S13>, y_6149: &Cell<f64>) {
        let l_g_SL_5821 = self.g_SL_5821.sl();
        let mut X_6270: f64 = f64::NAN;
        let mut l_6271: Arr<f64> = <Arr<f64>>::u();
        let mut m1_6272: Arr<f64> = <Arr<f64>>::u();
        let mut d1_6273: Arr<f64> = <Arr<f64>>::u();
        let mut T_6274: Arr<f64> = <Arr<f64>>::u();
        let mut x_6591: i64 = 0;
        let mut m_6610: f64 = f64::NAN;
        X_6270 = (94.0 + (a_6269 * 46.0));
        l_6271 = self.f_mx_832(&snow_6177, &low_6176, (0.35 * wu_6166));
        m1_6272 = self.f_mx_832(&l_6271, &P_6171.d[4].get(), 0.4);
        d1_6273 = self.f_mx_832(&l_6271, &P_6171.d[3].get(), 0.72);
        T_6274 = Arr::<f64>::of(vec![2.0, 4.0, 5.0, 5.0, 8.0, 9.0, 11.0, 11.0, 10.0, 12.0, 13.0, 13.0, 11.0, 12.0, 9.0, 9.0, 8.0, 8.0]);
        x_6591 = 0.max(i64f(m::round((X_6270 + 3.0))));;
        'l1: while (x_6591 < 128) {
            y_6149.set(14.0);;
            'l2: while (y_6149.get() < 30.0) {
                if (y_6149.get() <= (l_g_SL_5821.geti(x_6591) as f64)) {
                    m_6610 = self.f_mod_833_1(i64f(m::floor((((x_6591 as f64) - X_6270) + (y_6149.get() * 0.4)))), 4);;
                    self.f_q_837((x_6591 as f64), y_6149.get(), &(if (m_6610 == 0.0) { l_6271.clone() } else { d1_6273.clone() }), (if (m_6610 == 0.0) { 0.6 } else { 0.4 }));
                }
                y_6149.set(y_6149.get() + 1.0);
            }
            x_6591 = x_6591 + 1;
        }
        self.f_mass_869(X_6270, (X_6270 + 40.0), &{ let T_6274 = T_6274.clone(); let X_6270 = X_6270.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6275: f64 = a0_;         return (15.0 - T_6274.clone().get(w_.f_clamp_828_2(i64f(m::floor(((x_6275 - X_6270) / 2.1))), 0, 17)));
 } }); FnV::of(r_) }, &{ let X_6270 = X_6270.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6276: f64 = a0_;         return ((16 - (if ((x_6276 - X_6270) < 4.0) { 1 } else { 0 })) as f64);
 } }); FnV::of(r_) }, &l_6271, &m1_6272, &d1_6273, &{ let X_6270 = X_6270.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6277: f64 = a0_;         return (0.42 + (0.22 * w_.f_hl_847_1((i64f(m::floor(((x_6277 - X_6270) / 4.0))) + 80))));
 } }); FnV::of(r_) }, &{  let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { {          return 0.8;
 } }); FnV::of(r_) });
    }

    fn f_lum_601(&self, c_3881: &Arr<f64>) -> f64 {
        return ((((c_3881.get(0) * 0.3) + (c_3881.get(1) * 0.59)) + (c_3881.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3882: &R<S15>, hw_3883: [f64; 3], sky_3884: &Arr<Arr<f64>>, tones_3885: &Arr<Arr<f64>>) {
        let mut c_3886: Ta<f64> = <Ta<f64>>::u();
        let mut i_3887: i64 = 0;
        let mut n_3888: i64 = 0;
        let mut u_3889: f64 = f64::NAN;
        let mut k_3890: i64 = 0;
        let mut a_3891: Arr<f64> = <Arr<f64>>::u();
        let mut b_3892: Arr<f64> = <Arr<f64>>::u();
        let mut s_3893: f64 = f64::NAN;
        let mut g_3894: f64 = f64::NAN;
        let mut u_2_7877: f64 = f64::NAN;
        let mut u_4_7879: f64 = f64::NAN;
        let mut n_2_7881: i64 = 0;
        let mut n_3_7882: i64 = 0;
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
                n_2_7881 = 0;;
                'l3: while (n_2_7881 < 3) {
                    c_3886.set(((i_3887 * 3) + n_2_7881), (((vg(&self.g_RAMP_3712.at(0).at(i_3887), n_2_7881) * hw_3883[0]) + (vg(&self.g_RAMP_3712.at(1).at(i_3887), n_2_7881) * hw_3883[1])) + (vg(&self.g_RAMP_3712.at(2).at(i_3887), n_2_7881) * hw_3883[2])));;
                    n_2_7881 = n_2_7881 + 1;
                }
                if sky_3884.clone().some() {
                    a_3891 = sky_3884.get(0);;
                    b_3892 = sky_3884.get((sky_3884.len() - 1));;
                    f_3882.q_.r().set(0, c_3886.get((i_3887 * 3)));;
                    f_3882.q_.r().set(1, c_3886.get(((i_3887 * 3) + 1)));;
                    f_3882.q_.r().set(2, c_3886.get(((i_3887 * 3) + 2)));;
                    u_2_7877 = ((i_3887 as f64) / 7.0);;
                    g_3894 = (self.f_lum_601(&f_3882.q_.get()) / ((self.f_lum_601(&a_3891) * (1.0 - u_2_7877)) + (self.f_lum_601(&b_3892) * u_2_7877)));;
                    n_3_7882 = 0;;
                    'l4: while (n_3_7882 < 3) {
                        s_3893 = m::min(255.0, (((a_3891.get(n_3_7882) * (1.0 - u_2_7877)) + (b_3892.get(n_3_7882) * u_2_7877)) * g_3894));;
                        { let t0 = ((i_3887 * 3) + n_3_7882); let t1 = c_3886.get(t0); let t2 = (t1 + ((s_3893 - c_3886.get(((i_3887 * 3) + n_3_7882))) * f_3882.tint_.get())); c_3886.set(t0, t2);  };
                        n_3_7882 = n_3_7882 + 1;
                    }
                }
            }
            i_3887 = i_3887 + 1;
        }
        'l5: while (i_3887 < 11) {
            u_4_7879 = vg(&([0.5, 0.85, 1.0]), (i_3887 - 8));;
            c_3886.set((i_3887 * 3), (c_3886.get(21) + ((255.0 - c_3886.get(21)) * u_4_7879)));;
            c_3886.set(((i_3887 * 3) + 1), (c_3886.get(22) + ((251.0 - c_3886.get(22)) * u_4_7879)));;
            c_3886.set(((i_3887 * 3) + 2), (c_3886.get(23) + (((240.0 + (14.0 * hw_3883[2])) - c_3886.get(23)) * u_4_7879)));;
            i_3887 = i_3887 + 1;
        }
    }

    fn f_boil_600(&self, f_3848: &R<S15>, hw_3849: [f64; 3]) {
        let mut m_3850: R<S23> = <R<S23>>::u();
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
        let mut q_2_7864: f64 = f64::NAN;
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
                    q_2_7864 = (((j_3865 as f64) * s_3853) + (i_3864 as f64));;
                    a_3868 = ((A_3854.getf(q_2_7864) * (1.0 - u_3866)) * (1.0 - v_3867));;
                    b_3869 = ((A_3854.getf((q_2_7864 + 1.0)) * u_3866) * (1.0 - v_3867));;
                    c_3870 = ((A_3854.getf((q_2_7864 + s_3853)) * (1.0 - u_3866)) * v_3867);;
                    d_3871 = ((A_3854.getf(((q_2_7864 + s_3853) + 1.0)) * u_3866) * v_3867);;
                    e_3872 = (((a_3868 + b_3869) + c_3870) + d_3871);;
                    if (e_3872 < 0.05) {
                        m_3850.a_.r().setif(p_3860, 0);;
                        break 'c2;
                    }
                    m_3850.a_.r().setf(p_3860, (if (e_3872 > 0.72) { 1.0 } else { ((e_3872 - 0.05) * 1.49) }));;
                    m_3850.t_.r().setf(p_3860, (((((((H_3855.getf(q_2_7864) * a_3868) + (H_3855.getf((q_2_7864 + 1.0)) * b_3869)) + (H_3855.getf((q_2_7864 + s_3853)) * c_3870)) + (H_3855.getf(((q_2_7864 + s_3853) + 1.0)) * d_3871)) * hd_3879) + (((((U_3856.getf(q_2_7864) * a_3868) + (U_3856.getf((q_2_7864 + 1.0)) * b_3869)) + (U_3856.getf((q_2_7864 + s_3853)) * c_3870)) + (U_3856.getf(((q_2_7864 + s_3853) + 1.0)) * d_3871)) * hu_3878)) / e_3872));;
                }
                x_3858 = x_3858 + 1;
            }
            y_3859 = (y_3859 + ((if tr(f_3848.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3848.row_.set(((r_3857 + 1.0) % 3.0));;
        f_3848.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3895: &R<S15>, x_3896: i64) -> f64 {
        return f_3895.ground_.get();
    }

    fn f_rain_604(&self, f_3897: &R<S15>, buf_3898: &Ta<u8>, bw_3899: f64, bh_3900: f64, X_3901: i64, mask_3902: &Arr<f64>) {
        let mut m_3903: R<S23> = <R<S23>>::u();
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

    fn f_put_606(&self, x_3951: i64, y_3952: f64, a_3953: f64, f_3920: &R<S15>) {
        if (f_3920.pn_.get() < 200.0) {
            f_3920.pp_.r().setif((f_3920.pn_.get() * 2.0), x_3951);;
            f_3920.pp_.r().setf(((f_3920.pn_.get() * 2.0) + 1.0), y_3952);;
            { let t0 = f_3920.pa_.get(); let t2 = {  let t1 = f_3920.pn_.get(); let n_ = t1 + 1.0; f_3920.pn_.set(n_); t1 }; let t3 = a_3953; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3920: &R<S15>, X_3921: i64, bw_3922: f64, bh_3923: f64, mask_3924: &Arr<f64>) {
        let mut m_3925: R<S23> = <R<S23>>::u();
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
        let mut lean_2_7900: f64 = f64::NAN;
        let mut run_2_7901: i64 = 0;
        let mut x_3_7903: i64 = 0;
        let mut k_3_7905: i64 = 0;
        let mut k_4_7906: f64 = f64::NAN;
        let mut k_5_7907: i64 = 0;
        let mut k_6_7908: i64 = 0;
        let mut k_7_7909: i64 = 0;
        let mut y0_3_7911: f64 = f64::NAN;
        let mut g_3_7913: f64 = f64::NAN;
        let mut n_3_7915: f64 = f64::NAN;
        let mut y_3_7918: f64 = f64::NAN;
        let mut y_4_7919: i64 = 0;
        let mut v_3_7921: f64 = f64::NAN;
        let mut v_4_7922: f64 = f64::NAN;
        let mut xx_2_7923: f64 = f64::NAN;
        let mut d_2_7924: i64 = 0;
        let mut i_3_7926: i64 = 0;
        let mut bn_3_7928: i64 = 0;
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
        x_3_7903 = best_3945;;
        k_3_7905 = (x_3_7903 - X_3921);;
        y0_3_7911 = (m_3925.Y_.get() + (m_3925.by_.r().geti(k_3_7905) as f64));;
        g_3_7913 = self.f_gnd_603_0(&f_3920, x_3_7903);;
        f_3920.bx_.set((x_3_7903 as f64));;
        f_3920.by_.set(y0_3_7911);;
        n_3_7915 = (g_3_7913 - y0_3_7911);;
        lean_2_7900 = ((self.f_R_607(sd_3926, &r_3937) - 0.5) * 0.7);;
        v_3_7921 = 0.0;;
        run_2_7901 = 0;;
        xx_3947 = (x_3_7903 as f64);;
        d_3934 = (if (self.f_R_607(sd_3926, &r_3937) < 0.5) { (-1) } else { 1 });;
        y_3_7918 = (y0_3_7911 - 3.0);;
        'l3: while (y_3_7918 < g_3_7913) {
            if ({ let o_ = run_2_7901; run_2_7901 = o_ - 1; o_ } <= 0) {
                d_3934 = (if (m::abs((xx_3947 - (x_3_7903 as f64))) > (3.0 + (n_3_7915 * 0.2))) { (if (xx_3947 > (x_3_7903 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3926, &r_3937) < 0.72) { (-d_3934) } else { d_3934 }) });;
                k_4_7906 = self.f_R_607(sd_3926, &r_3937);;
                v_3_7921 = (((d_3934 as f64) * (if (k_4_7906 < 0.3) { 0.2 } else { (if (k_4_7906 < 0.65) { 0.5 } else { (if (k_4_7906 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7900);;
                run_2_7901 = (if ((v_3_7921 * v_3_7921) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 3.6)))) });;
            }
            i_3927 = i64f(m::round(xx_3947));;
            xx_3947 = self.f_cl_590_0((xx_3947 + v_3_7921), (f_3920.x0_.get() + 1.0), (f_3920.x1_.get() - 2.0));;
            k_5_7907 = i64f(m::round(xx_3947));;
            self.f_put_606(i_3927, y_3_7918, (if (y_3_7918 < y0_3_7911) { (0.35 + (0.2 * ((y_3_7918 - y0_3_7911) + 3.0))) } else { 1.0 }), &f_3920);
            if ((k_5_7907 - i_3927).abs() > 1) {
                bn_3938 = (i_3927 + (if (k_5_7907 > i_3927) { 1 } else { (-1) }));;
                'l4: while (bn_3938 != k_5_7907) {
                    self.f_put_606(bn_3938, y_3_7918, (if (y_3_7918 < y0_3_7911) { 0.4 } else { 1.0 }), &f_3920);
                    bn_3938 = (bn_3938 + (if (k_5_7907 > i_3927) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3943.push([(i_3927 as f64), y_3_7918, v_3_7921]);
            y_3_7918 = y_3_7918 + 1.0;
        }
        bn_3_7928 = (if (n_3_7915 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3926, &r_3937) * 2.99)))) });;
        i_3_7926 = 0;;
        'l5: while (i_3_7926 < bn_3_7928) {
            'c5: {
                k_6_7908 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7926 as f64) + (self.f_R_607(sd_3926, &r_3937) * 0.8))) / (bn_3_7928 as f64))) * n_3_7915))));;
                if (k_6_7908 >= (S_3943.len() - 2)) {
                    break 'c5;
                }
                bx_3939 = S_3943.at(k_6_7908)[0];;
                by_3940 = S_3943.at(k_6_7908)[1];;
                d_2_7924 = (if ((i_3_7926 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3926, 3) < 0.5) {
                    d_2_7924 = (-d_2_7924);;
                }
                len_3941 = m::min(((g_3_7913 - 1.0) - by_3940), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3926, &r_3937))) * n_3_7915)))) as f64));;
                v_4_7922 = ((d_2_7924 as f64) * (0.8 + (self.f_R_607(sd_3926, &r_3937) * 0.7)));;
                xx_2_7923 = (bx_3939 + (d_2_7924 as f64));;
                y_4_7919 = 1;;
                'l6: while ((y_4_7919 as f64) <= len_3941) {
                    self.f_put_606(i64f(m::round(xx_2_7923)), (by_3940 + (y_4_7919 as f64)), (0.72 - ((0.5 * (y_4_7919 as f64)) / len_3941)), &f_3920);
                    k_7_7909 = i64f(m::round(xx_2_7923));;
                    xx_2_7923 = (xx_2_7923 + (v_4_7922 * (0.45 + (1.0 * self.f_R_607(sd_3926, &r_3937)))));;
                    if ((((i64f(m::round(xx_2_7923)) - k_7_7909)).abs() > 1) && ((y_4_7919 as f64) < len_3941)) {
                        self.f_put_606((k_7_7909 + d_2_7924), (by_3940 + (y_4_7919 as f64)), (0.66 - ((0.5 * (y_4_7919 as f64)) / len_3941)), &f_3920);
                    }
                    y_4_7919 = y_4_7919 + 1;
                }
            }
            i_3_7926 = i_3_7926 + 1;
        }
    }

    fn f_dot_609(&self, x_3974: i64, y_3975: i64, r_3976: f64, g_3977: f64, bl_3978: f64, a_3979: f64, f_3954: &R<S15>, bh_3957: f64, mask_3960: &Arr<f64>, bw_3956: f64, buf_3955: &Ta<u8>) {
        let mut j_6566: f64 = f64::NAN;
        if ((((((x_3974 as f64) < f_3954.x0_.get()) || ((x_3974 as f64) >= f_3954.x1_.get())) || ((y_3975 as f64) < f_3954.y0_.get())) || ((y_3975 as f64) >= bh_3957)) || (mask_3960.clone().some() && !tr(mask_3960.getf((((y_3975 as f64) * bw_3956) + (x_3974 as f64)))))) {
            return;
        }
        j_6566 = ((((y_3975 as f64) * bw_3956) + (x_3974 as f64)) * 3.0);;
        { let t0 = j_6566; let t1 = buf_3955.getif(t0); let t2 = ((t1 as f64) + ((r_3976 - (buf_3955.getif(j_6566) as f64)) * a_3979)); buf_3955.setf(t0, t2);  };
        { let t3 = (j_6566 + 1.0); let t4 = buf_3955.getif(t3); let t5 = ((t4 as f64) + ((g_3977 - (buf_3955.getif((j_6566 + 1.0)) as f64)) * a_3979)); buf_3955.setf(t3, t5);  };
        { let t6 = (j_6566 + 2.0); let t7 = buf_3955.getif(t6); let t8 = ((t7 as f64) + ((bl_3978 - (buf_3955.getif((j_6566 + 2.0)) as f64)) * a_3979)); buf_3955.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3954: &R<S15>, buf_3955: &Ta<u8>, bw_3956: f64, bh_3957: f64, X_3958: i64, hw_3959: [f64; 3], mask_3960: &Arr<f64>) {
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
        let mut q_2_7936: f64 = f64::NAN;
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
                    q_2_7936 = self.f_cl_590_1(((b_3967 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3962, y_3963, (hr_3969 + ((255.0 - hr_3969) * q_2_7936)), ((hg_3970 as f64) + (((254 - hg_3970) as f64) * q_2_7936)), (hb_3971 + ((246.0 - hb_3971) * q_2_7936)), (core_3968 * a_3964), &f_3954, bh_3957, &mask_3960, bw_3956, &buf_3955);
                }
                i_3961 = i_3961 + 1;
            }
            k_3966 = k_3966 + 1;
        }
    }

    fn f_draw_610(&self, f_3980: &R<S15>, buf_3981: &Ta<u8>, bw_3982: f64, bh_3983: f64, hw_3984: [f64; 3], sky_3985: &Arr<Arr<f64>>, tones_3986: &Arr<Arr<f64>>, mask_3987: &Arr<f64>) {
        let mut m_3988: R<S23> = <R<S23>>::u();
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
        let mut E_4011: R<S24> = <R<S24>>::u();
        let mut L_4012: f64 = f64::NAN;
        let mut M_4013: f64 = f64::NAN;
        let mut R_4014: f64 = f64::NAN;
        let mut lv_4015: f64 = f64::NAN;
        let mut hz_4016: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7938: f64 = f64::NAN;
        let mut R_2_7939: f64 = f64::NAN;
        let mut x_3_7942: f64 = f64::NAN;
        let mut x_4_7943: f64 = f64::NAN;
        let mut v_3_7945: f64 = f64::NAN;
        let mut v_4_7946: f64 = f64::NAN;
        let mut v_5_7947: f64 = f64::NAN;
        let mut v_6_7948: f64 = f64::NAN;
        let mut v_7_7949: f64 = f64::NAN;
        let mut v_8_7950: f64 = f64::NAN;
        let mut y_3_7952: f64 = f64::NAN;
        let mut y_4_7953: f64 = f64::NAN;
        let mut E_2_7955: R<S24> = <R<S24>>::u();
        let mut q_2_7956: f64 = f64::NAN;
        let mut p_3_7958: f64 = f64::NAN;
        let mut j_3_7961: f64 = f64::NAN;
        let mut i_3_7965: f64 = f64::NAN;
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
            R_2_7939 = ((10.0 * m_3988.sy_.get()) + 1.5);;
            y_3995 = 0;;
            'l2: while ((y_3995 as f64) < h_3991) {
                v_3_7945 = ((((y_3995 as f64) + Y_3993) - f_3980.fy_.get()) / R_2_7939);;
                if (v_3_7945 > 0.0) {
                    v_3_7945 = (v_3_7945 * 1.15);;
                }
                m_3988.gy_.r().set(y_3995, m::exp(((-v_3_7945) * v_3_7945)));;
                y_3995 = y_3995 + 1;
            }
        } else {
            F_4008 = 0.0;;
        }
        xa_4006 = m::max((-L_4012), (f_3980.x0_.get() - (X_3992 as f64)));;
        xb_4007 = m::min((w_3990 + M_4013), (f_3980.x1_.get() - (X_3992 as f64)));;
        y_3_7952 = m::max(0.0, (f_3980.y0_.get() - Y_3993));;
        'l3: while (((y_3_7952 < h_3991) && ((y_3_7952 + Y_3993) < f_3980.y1_.get())) && ((y_3_7952 + Y_3993) < bh_3983)) {
            H_4005 = (if hz_4016.clone().some() { (f_3980.haze_.get() * self.f_cl_590_1(((y_3_7952 - (20.0 * m_3988.sy_.get())) / (14.0 * m_3988.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7942 = xa_4006;;
            'l4: while (x_3_7942 < xb_4007) {
                'c4: {
                    e_2_7938 = 0.0;;
                    if ((x_3_7942 < 0.0) || (x_3_7942 >= w_3990)) {
                        E_4011 = m_3988.en_.r().get((if (x_3_7942 < 0.0) { 0 } else { 1 }));;
                        q_4003 = (if (x_3_7942 < 0.0) { (((y_3_7952 * L_4012) - 1.0) - x_3_7942) } else { (((y_3_7952 * M_4013) + x_3_7942) - w_3990) });;
                        if (E_4011.k_.r().getf(q_4003) == 0.0) {
                            break 'c4;
                        }
                        p_3996 = (E_4011.p_.r().getif(q_4003) as f64);;
                        a_3997 = (m_3988.a_.r().getf(p_3996) * E_4011.k_.r().getf(q_4003));;
                        e_2_7938 = E_4011.m_.r().getf((if (x_3_7942 < 0.0) { (-1.0 - x_3_7942) } else { (x_3_7942 - w_3990) }));;
                    } else {
                        p_3996 = ((y_3_7952 * w_3990) + x_3_7942);;
                        a_3997 = m_3988.a_.r().getf(p_3996);;
                        if (Z_4010 > 0.0) {
                            a_3997 = (a_3997 * (1.0 - (Z_4010 * m_3988.F_.r().getf(p_3996))));;
                            if (x_3_7942 < 3.0) {
                                p_3996 = (p_3996 + (3.0 - x_3_7942));;
                            } else {
                                if (x_3_7942 > (w_3990 - 4.0)) {
                                    p_3996 = (p_3996 - ((x_3_7942 - w_3990) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3997 == 0.0) {
                        break 'c4;
                    }
                    j_4001 = ((((y_3_7952 + Y_3993) * bw_3982) + x_3_7942) + (X_3992 as f64));;
                    if (mask_3987.clone().some() && !tr(mask_3987.getf(j_4001))) {
                        break 'c4;
                    }
                    v_4_7946 = (m_3988.t_.r().getf(p_3996) * 7.4);;
                    if (e_2_7938 != 0.0) {
                        v_4_7946 = (v_4_7946 + ((E_4011.v_.r().getf(q_4003) - v_4_7946) * e_2_7938));;
                    }
                    g_3999 = 0.0;;
                    if (F_4008 > 0.0) {
                        g_3999 = (m_3988.gx_.r().getf((x_3_7942 + 50.0)) * m_3988.gy_.r().getf(y_3_7952));;
                        v_4_7946 = (v_4_7946 + ((F_4008 * ((g_3999 * (2.1 + (0.5 * v_4_7946))) + 0.45)) * (if tr(lv_4015) { 0.55 } else { 1.0 })));;
                        g_3999 = (g_3999 * (F_4008 * 0.35));;
                    }
                    if tr(lv_4015) {
                        if (a_3997 < 0.5) {
                            break 'c4;
                        }
                        a_3997 = 1.0;;
                        v_5_7947 = ((((i64f(m::floor(((v_4_7946 / 8.0) * lv_4015))) as f64) + 0.5) / lv_4015) * 7.99);;
                        if ((v_5_7947 > 7.99) && (F_4008 == 0.0)) {
                            v_5_7947 = 7.99;;
                        }
                        k_4002 = (v_5_7947 - ((i32f(v_5_7947) | i32i(0)) as f64));;
                        i_4000 = (i32f(v_5_7947) | i32i(0));;
                    } else {
                        i_4000 = (i32f(v_4_7946) | i32i(0));;
                        v_4_7946 = (v_4_7946 - (i_4000 as f64));;
                        k_4002 = (if (i_4000 > 6) { v_4_7946 } else { (if (v_4_7946 > 0.68) { ((v_4_7946 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7948 = (c_3989.getf(q_4003) + ((c_3989.getf((q_4003 + 3.0)) - c_3989.getf(q_4003)) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_6_7948 = (v_6_7948 + ((hz_4016.get(0) - v_6_7948) * n_4004));;
                    }
                    { let t0 = j_4001; let t1 = buf_3981.getif(t0); let t2 = ((t1 as f64) + ((v_6_7948 - (buf_3981.getif(j_4001) as f64)) * a_3997)); buf_3981.setf(t0, t2);  };
                    v_7_7949 = (c_3989.getf((q_4003 + 1.0)) + ((c_3989.getf((q_4003 + 4.0)) - c_3989.getf((q_4003 + 1.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_7_7949 = (v_7_7949 + ((hz_4016.get(1) - v_7_7949) * n_4004));;
                    }
                    { let t3 = (j_4001 + 1.0); let t4 = buf_3981.getif(t3); let t5 = ((t4 as f64) + ((v_7_7949 - (buf_3981.getif((j_4001 + 1.0)) as f64)) * a_3997)); buf_3981.setf(t3, t5);  };
                    v_8_7950 = (c_3989.getf((q_4003 + 2.0)) + ((c_3989.getf((q_4003 + 5.0)) - c_3989.getf((q_4003 + 2.0))) * k_4002));;
                    if (n_4004 > 0.0) {
                        v_8_7950 = (v_8_7950 + ((hz_4016.get(2) - v_8_7950) * n_4004));;
                    }
                    { let t6 = (j_4001 + 2.0); let t7 = buf_3981.getif(t6); let t8 = ((t7 as f64) + ((v_8_7950 - (buf_3981.getif((j_4001 + 2.0)) as f64)) * a_3997)); buf_3981.setf(t6, t8);  };
                }
                x_3_7942 = x_3_7942 + 1.0;
            }
            y_3_7952 = y_3_7952 + 1.0;
        }
        if ((m_3988.c_.get() == 2.0) && (Y_3993 > f_3980.y0_.get())) {
            y_4_7953 = f_3980.y0_.get();;
            'l5: while (y_4_7953 < Y_3993) {
                x_4_7943 = f_3980.x0_.get();;
                'l6: while (x_4_7943 < f_3980.x1_.get()) {
                    'c6: {
                        p_3_7958 = (x_4_7943 - (X_3992 as f64));;
                        if ((p_3_7958 < (-L_4012)) || (p_3_7958 >= (w_3990 + M_4013))) {
                            break 'c6;
                        }
                        if ((p_3_7958 < 0.0) || (p_3_7958 >= w_3990)) {
                            E_2_7955 = m_3988.en_.r().get((if (p_3_7958 < 0.0) { 0 } else { 1 }));;
                            q_2_7956 = (if (p_3_7958 < 0.0) { (-1.0 - p_3_7958) } else { (p_3_7958 - w_3990) });;
                            if ((E_2_7955.k_.r().getf(q_2_7956) * m_3988.a_.r().get(E_2_7955.p_.r().getif(q_2_7956))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3988.a_.r().getf(p_3_7958) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7961 = (((y_4_7953 * bw_3982) + x_4_7943) * 3.0);;
                        if (mask_3987.clone().some() && !tr(mask_3987.getf((j_3_7961 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7965 = (((Y_3993 * bw_3982) + x_4_7943) * 3.0);;
                        buf_3981.setif(j_3_7961, buf_3981.getif(i_3_7965));;
                        buf_3981.setif((j_3_7961 + 1.0), buf_3981.getif((i_3_7965 + 1.0)));;
                        buf_3981.setif((j_3_7961 + 2.0), buf_3981.getif((i_3_7965 + 2.0)));;
                    }
                    x_4_7943 = x_4_7943 + 1.0;
                }
                y_4_7953 = y_4_7953 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3714.getf(f_3980.bs_.get())) && (f_3980.ub_.get() < 0.3)) && !same(f_3980.bid_.get(), f_3980.nb_.get())) {
            self.f_forge_605(&f_3980, X_3992, bw_3982, bh_3983, &mask_3987);
        }
        if (f_3980.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3980, &buf_3981, bw_3982, bh_3983, X_3992, hw_3984, &mask_3987);
        }
    }

    fn f_thunder_893(&self, snow_6177: &Arr<f64>, P_6171: &R<S13>, wn_6167: f64, low_6176: &Arr<f64>, wu_6166: f64, wd_6165: f64, ik_6175: &Arr<f64>, s_6144: &R<S8>) {
        let mut n1_6278: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6279: Arr<f64> = <Arr<f64>>::u();
        let mut cool_6280: Arr<f64> = <Arr<f64>>::u();
        n1_6278 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[5].get(), (0.1 + (0.26 * wn_6167))), &low_6176, (0.42 * wu_6166));
        dk_6279 = self.f_mx_832(&P_6171.d[3].get(), &Arr::<f64>::of(vec![(70.0 + (22.0 * wd_6165)), (50.0 + (56.0 * wd_6165)), (116.0 + (68.0 * wd_6165))]), 0.82);
        if (wn_6167 > 0.3) {
            dk_6279 = self.f_mx_832(&dk_6279, &ik_6175, (0.3 * wn_6167));;
        }
        cool_6280 = self.f_mx_832(&dk_6279, &n1_6278, 0.55);;
        self.f_draw_610(&s_6144.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [wd_6165, wu_6166, wn_6167], &Arr::<Arr<f64>>::of(vec![P_6171.d[3].get(), P_6171.d[5].get()]), &Arr::<Arr<f64>>::of(vec![self.f_mx_832(&dk_6279, &ik_6175, 0.12), self.f_mx_832(&cool_6280, &dk_6279, 0.55), self.f_mx_832(&cool_6280, &dk_6279, 0.08), self.f_mx_832(&n1_6278, &cool_6280, 0.52), n1_6278.clone()]), &<Arr<f64>>::u());
    }

    fn f_sm_830_2(&self, p_5861: i64, a_5862: i64, b_5863: i64) -> f64 {
        let mut t_5864: f64 = f64::NAN;
        t_5864 = self.f_clamp_828_0((((p_5861 - a_5862) as f64) / ((b_5863 - a_5862) as f64)), 0, 1);
        return ((t_5864 * t_5864) * (3.0 - (2.0 * t_5864)));
    }

    fn f_behind_882(&self, snow_6177: &Arr<f64>, P_6171: &R<S13>, low_6176: &Arr<f64>, wu_6166: f64, w_6162: &Ta<f64>, s_6144: &R<S8>, ik_6175: &Arr<f64>, y_6149: &Cell<f64>, wn_6167: f64, wd_6165: f64) {
        let mut lt_6257: Arr<f64> = <Arr<f64>>::u();
        let mut md_6258: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6259: Arr<f64> = <Arr<f64>>::u();
        let mut a_6571: f64 = f64::NAN;
        let mut i_6579: i64 = 0;
        let mut x_6590: i64 = 0;
        let mut z_6608: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8930: f64 = f64::NAN;
        let mut a_3_8931: f64 = f64::NAN;
        let mut a_4_8932: f64 = f64::NAN;
        let mut a_5_8933: f64 = f64::NAN;
        let mut a_6_8934: f64 = f64::NAN;
        let mut a_7_8935: f64 = f64::NAN;
        let mut a_8_8936: f64 = f64::NAN;
        lt_6257 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[6].get(), 0.15), &low_6176, (0.4 * wu_6166));
        md_6258 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.3), &low_6176, (0.35 * wu_6166));
        sh_6259 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.55), &low_6176, (0.3 * wu_6166));
        a_6571 = w_6162.get(0);;
        if (a_6571 > 0.02) {
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.5) + 20.0), 220) - 60.0), 21.0, 46.0, 3, &lt_6257, &md_6258, &sh_6259, a_6571, 3, 0.0, &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.4) + 128.0), 220) - 60.0), 13.0, 40.0, 3, &lt_6257, &md_6258, &sh_6259, a_6571, 8, 0.0, &ik_6175);
        }
        a_2_8930 = w_6162.get(2);;
        if (a_2_8930 > 0.02) {
            i_6579 = 0;;
            'l1: while (i_6579 < 3) {
                self.f_streak_880((self.f_mod_833_0((((i_6579 * 74) as f64) + (s_6144.d[24].get() * (1.1 + ((i_6579 as f64) * 0.15)))), 210) - 60.0), vg(&([22.0, 13.0, 27.0]), i_6579), (44 + (i_6579 * 6)), &lt_6257, (0.85 * a_2_8930), (1 + (i_6579 % 2)));
                i_6579 = i_6579 + 1;
            }
        }
        a_3_8931 = w_6162.get(3);;
        if (a_3_8931 > 0.02) {
            self.f_lid_881(a_3_8931, 5, &P_6171.d[3].get(), &s_6144, &y_6149);
            if (wu_6166 > 0.02) {
                y_6149.set(0.0);;
                'l2: while (y_6149.get() < 4.0) {
                    self.f_bar_838_1(0, (27.0 + y_6149.get()), (26.0 - (y_6149.get() * 3.0)), 1, &self.f_mx_832(&low_6176, &Arr::<f64>::of(vec![255.0, 110.0, 60.0]), 0.3), ((0.85 * a_3_8931) * wu_6166));
                    y_6149.set(y_6149.get() + 1.0);
                }
            }
        }
        a_4_8932 = w_6162.get(9);;
        if (a_4_8932 > 0.02) {
            self.f_streak_880((self.f_mod_833_0((90.0 + (s_6144.d[24].get() * 0.3)), 230) - 90.0), 5.0, 86, &P_6171.d[3].get(), (0.4 * a_4_8932), 3);
            self.f_streak_880((self.f_mod_833_0((200.0 + (s_6144.d[24].get() * 0.3)), 230) - 90.0), 15.0, 70, &P_6171.d[3].get(), (0.3 * a_4_8932), 2);
        }
        a_5_8933 = m::max(m::max(w_6162.get(5), (0.8 * w_6162.get(6))), (0.6 * w_6162.get(8)));;
        if (a_5_8933 > 0.02) {
            self.f_lid_881(a_5_8933, 6, &self.f_mx_832(&P_6171.d[3].get(), &ik_6175, 0.25), &s_6144, &y_6149);
        }
        a_6_8934 = self.f_sl_878(1, &s_6144);;
        if (m::abs(a_6_8934) < 0.99) {
            self.f_heap_883(a_6_8934, &s_6144, &snow_6177, &low_6176, wu_6166, &P_6171);
        }
        a_7_8935 = self.f_sl_878(7, &s_6144);;
        if (m::abs(a_7_8935) < 0.99) {
            self.f_shower_888(m::abs(a_7_8935), &snow_6177, &low_6176, wu_6166, &P_6171, &y_6149);
        }
        if tr(s_6144.sfr_.r().on_.get()) {
            self.f_thunder_893(&snow_6177, &P_6171, wn_6167, &low_6176, wu_6166, wd_6165, &ik_6175, &s_6144);
        }
        a_8_8936 = self.f_sl_878(11, &s_6144);;
        if (m::abs(a_8_8936) < 0.99) {
            z_6608 = self.f_mx_832(&P_6171.d[6].get(), &Arr::<f64>::of(vec![255.0, 214.0, 120.0]), (0.5 * wd_6165));;
            x_6590 = 0;;
            'l3: while (x_6590 < 72) {
                y_6149.set(6.0);;
                'l4: while (y_6149.get() < 43.0) {
                    self.f_q_837((x_6590 as f64), y_6149.get(), &self.f_mx_832(&P_6171.d[5].get(), &z_6608, self.f_sm_830_1(y_6149.get(), 14, 26)), (((1.0 - m::abs(a_8_8936)) * self.f_sm_830_2((72 - x_6590), 0, 40)) * self.f_sm_830_1(y_6149.get(), 7, 19)));
                    y_6149.set(y_6149.get() + 1.0);
                }
                x_6590 = x_6590 + 1;
            }
        }
    }

    fn f_sm_830_3(&self, p_5861: f64, a_5862: f64, b_5863: f64) -> f64 {
        let mut t_5864: f64 = f64::NAN;
        t_5864 = self.f_clamp_828_0(((p_5861 - a_5862) / (b_5863 - a_5862)), 0, 1);
        return ((t_5864 * t_5864) * (3.0 - (2.0 * t_5864)));
    }

    fn f_peak_861(&self, R_6004: &Arr<Arr<Arr<f64>>>, S_6005: &Arr<Arr<Arr<f64>>>, lvl_6006: f64) {
        let l_g_GR_5828 = self.g_GR_5828.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut n_6007: i64 = 0;
        let mut k_6008: f64 = f64::NAN;
        let mut c_6009: Arr<f64> = <Arr<f64>>::u();
        let mut i_6010: f64 = f64::NAN;
        let mut g_6011: f64 = f64::NAN;
        let mut L_6012: i64 = 0;
        L_6012 = self.g_MI_5822.len();
        n_6007 = 0;;
        'l1: while (n_6007 < L_6012) {
            k_6008 = self.g_MK_5824.get(n_6007);;
            c_6009 = ((if (self.g_MT_5825.get(n_6007) < lvl_6006) { S_6005.clone() } else { R_6004.clone() })).atf(k_6008).getf(self.g_MY9_5823.get(n_6007));;
            i_6010 = self.g_MI_5822.get(n_6007);;
            g_6011 = (1.0 + l_g_GR_5828.getf(i_6010));;
            i_6010 = (i_6010 * 3.0);;
            l_g_fb_5.setf(i_6010, m::min(255.0, (c_6009.get(0) * g_6011)));;
            l_g_fb_5.setf((i_6010 + 1.0), m::min(255.0, (c_6009.get(1) * g_6011)));;
            l_g_fb_5.setf((i_6010 + 2.0), m::min(255.0, (c_6009.get(2) * g_6011)));;
            n_6007 = n_6007 + 1;
        }
    }

    fn f_streams_895(&self, a_6290: f64, t_6160: f64, snow_6177: &Arr<f64>, bg_6183: &Arr<Arr<f64>>, AR_6185: &Arr<f64>) {
        let mut i_6291: i64 = 0;
        let mut j_6292: i64 = 0;
        let mut m_6293: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut y_6294: f64 = f64::NAN;
        let mut u_6295: f64 = f64::NAN;
        let mut v_6296: f64 = f64::NAN;
        let mut cc_6297: Arr<f64> = <Arr<f64>>::u();
        i_6291 = 0;;
        'l1: while (i_6291 < 8) {
            m_6293 = self.g_GUL_5831.get(i_6291);;
            v_6296 = ((m_6293.len() as f64) * self.f_sm_830_3(a_6290, ((i_6291 as f64) * 0.05), (0.6 + ((i_6291 as f64) * 0.05))));;
            j_6292 = ((i_6291 % 3) * 2);;
            'l2: while ((j_6292 as f64) < v_6296) {
                y_6294 = m_6293.at(j_6292)[1];;
                u_6295 = (0.72 + (0.28 * m::sin((((y_6294 * 1.1) - (t_6160 * 9.0)) + ((i_6291 * 2) as f64)))));;
                cc_6297 = self.f_mx_832(&snow_6177, &bg_6183.getf(y_6294), (AR_6185.getf(y_6294) * 0.7));;
                self.f_q_837(m_6293.at(j_6292)[0], y_6294, &cc_6297, u_6295);
                if (y_6294 > 19.0) {
                    self.f_q_837((m_6293.at(j_6292)[0] + 1.0), y_6294, &cc_6297, (u_6295 * 0.85));
                }
                if (y_6294 > 29.0) {
                    self.f_q_837((m_6293.at(j_6292)[0] - 1.0), y_6294, &cc_6297, (u_6295 * 0.7));
                }
                j_6292 = j_6292 + 1;
            }
            i_6291 = i_6291 + 1;
        }
    }

    fn f_puff_870(&self, x_6128: f64, y_6129: f64, rx_6130: f64, ry_6131: f64, c_6132: &Arr<f64>, a_6133: f64, sd_6134: i64) {
        let mut i_6135: i64 = 0;
        let mut j_6136: i64 = 0;
        let mut e_6137: f64 = f64::NAN;
        j_6136 = (-(i64f(m::floor(ry_6131))));;
        'l1: while ((j_6136 as f64) <= ry_6131) {
            i_6135 = (-(i64f(m::floor(rx_6130))));;
            'l2: while ((i_6135 as f64) <= rx_6130) {
                e_6137 = ((((i_6135 * i_6135) as f64) / ((rx_6130 * rx_6130) + 0.1)) + (((j_6136 * j_6136) as f64) / ((ry_6131 * ry_6131) + 0.1)));;
                if (e_6137 < (0.6 + (0.6 * self.f_hl_847_0(((((sd_6134 * 7) as f64) + ((i_6135 as f64) * 3.1)) + ((j_6136 as f64) * 11.3)))))) {
                    self.f_q_837(((i64f(m::round(x_6128)) + i_6135) as f64), ((i64f(m::round(y_6129)) + j_6136) as f64), &c_6132, a_6133);
                }
                i_6135 = i_6135 + 1;
            }
            j_6136 = j_6136 + 1;
        }
    }

    fn f_slide_896(&self, t_6160: f64, s_6144: &R<S8>, w_6162: &Ta<f64>, P_6171: &R<S13>, snow_6177: &Arr<f64>, wu_6166: f64, low_6176: &Arr<f64>, ik_6175: &Arr<f64>) {
        let mut n_6298: i64 = 0;
        let mut p_6299: f64 = f64::NAN;
        let mut g_6300: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut cold_6301: f64 = f64::NAN;
        let mut i_6302: i64 = 0;
        let mut u_6303: f64 = f64::NAN;
        let mut j_6304: i64 = 0;
        let mut a_6305: f64 = f64::NAN;
        let mut cc_6306: Arr<f64> = <Arr<f64>>::u();
        let mut big_6307: f64 = f64::NAN;
        let mut h_6618: f64 = f64::NAN;
        let mut v_6621: f64 = f64::NAN;
        let mut i_2_8960: i64 = 0;
        let mut u_3_8962: f64 = f64::NAN;
        let mut j_2_8963: i64 = 0;
        let mut j_4_8965: i64 = 0;
        n_6298 = i64f(m::floor((t_6160 / 17.0)));
        p_6299 = ((t_6160 - ((n_6298 * 17) as f64)) - 4.0);
        g_6300 = self.g_GUL_5831.getf(vg(&([2.0, 6.0, 3.0, 5.0, 4.0, 7.0, 3.0]), (n_6298 % 7)));
        cold_6301 = m::min(1.0, ((s_6144.d[13].get() + s_6144.d[14].get()) + (s_6144.d[15].get() * 0.8)));
        big_6307 = (1.0 + (cold_6301 * 0.7));
        if (((p_6299 < 0.0) || (p_6299 > 12.0)) || !(g_6300.len() != 0)) {
            return;
        }
        a_6305 = (1.0 - m::max(m::max(m::max(w_6162.get(6), (0.8 * w_6162.get(4))), (0.5 * w_6162.get(5))), w_6162.get(11)));;
        if (a_6305 < 0.05) {
            return;
        }
        cc_6306 = self.f_mx_832(&self.f_mx_832(&P_6171.d[9].get(), &snow_6177, 0.58), &snow_6177, cold_6301);;
        if (wu_6166 > 0.0) {
            cc_6306 = self.f_mx_832(&cc_6306, &low_6176, (0.3 * wu_6166));;
        }
        i_6302 = 0;;
        'l1: while (i_6302 < 22) {
            'c1: {
                u_6303 = (p_6299 - ((i_6302 as f64) * 0.24));;
                if (u_6303 < 0.0) {
                    break 'l1;
                }
                j_6304 = i64f(m::floor((((9.0 - (6.0 * cold_6301)) + ((u_6303 * u_6303) * 1.6)) + (u_6303 * 1.4))));;
                v_6621 = self.f_clamp_828_0(((((g_6300.len() + 7) - j_6304) as f64) / 8.0), 0, 1);;
                j_2_8963 = (g_6300.len() - 1).min(j_6304);;
                h_6618 = ((self.f_clamp_828_0((1.0 - (((p_6299 - 6.5) - ((i_6302 as f64) * 0.07)) / 4.5)), 0, 1) * m::min(1.0, (u_6303 * 2.0))) * v_6621);;
                if (h_6618 < 0.02) {
                    break 'c1;
                }
                self.f_puff_870((g_6300.at(j_2_8963)[0] + ((self.f_hl_847_0((((i_6302 as f64) * 3.3) + (n_6298 as f64))) - 0.5) * (1.0 + ((j_2_8963 as f64) * 0.16)))), ((g_6300.at(j_2_8963)[1] - 0.5) - m::min(2.0, (u_6303 * 0.3))), ((if (cold_6301 > 0.5) { (0.9 + ((j_2_8963 as f64) * 0.09)) } else { (0.5 + ((j_2_8963 as f64) * 0.06)) }) * big_6307), (0.6 + (((j_2_8963 as f64) * 0.03) * big_6307)), &(if (((i_6302 % 3) != 0) || (cold_6301 < 0.5)) { cc_6306.clone() } else { self.f_mx_832(&cc_6306, &P_6171.d[10].get(), 0.22) }), ((a_6305 * h_6618) * (0.5 + (0.35 * cold_6301))), i_6302);
            }
            i_6302 = i_6302 + 1;
        }
        if (cold_6301 < 0.5) {
            i_2_8960 = 0;;
            'l2: while (i_2_8960 < 3) {
                u_3_8962 = ((p_6299 + 0.5) - ((i_2_8960 as f64) * 0.22));;
                j_4_8965 = i64f(m::floor(((10.0 + ((u_3_8962 * u_3_8962) * 1.7)) + (u_3_8962 * 1.6))));;
                if ((u_3_8962 > 0.0) && (j_4_8965 < g_6300.len())) {
                    self.f_q_837(((g_6300.at(j_4_8965)[0] + ((i_2_8960 % 3) as f64)) - 1.0), (g_6300.at(j_4_8965)[1] + ((if ((i64f(m::floor(((u_3_8962 * 5.0) + (i_2_8960 as f64)))) % 3) == 0) { (-1) } else { 0 }) as f64)), &self.f_mx_832(&P_6171.d[10].get(), &ik_6175, 0.3), a_6305);
                }
                i_2_8960 = i_2_8960 + 1;
            }
        }
    }

    fn f_mid_899(&self, u_6331: f64, t_6160: f64) -> f64 {
        return ((7.4 + (3.4 * u_6331)) + ((1.1 * m::sin(((u_6331 * 8.8) - (t_6160 * 3.0)))) * u_6331));
    }

    fn f_plume_898(&self, a_6317: f64, cc_6318: &Arr<f64>, t_6160: f64, P_6171: &R<S13>) {
        let mut L_6319: f64 = f64::NAN;
        let mut i_6320: i64 = 0;
        let mut j_6321: i64 = 0;
        let mut m_6322: i64 = 0;
        let mut u_6323: f64 = f64::NAN;
        let mut y_6324: f64 = f64::NAN;
        let mut th_6325: f64 = f64::NAN;
        let mut p_6326: f64 = f64::NAN;
        let mut n_6327: f64 = f64::NAN;
        let mut x_6328: f64 = f64::NAN;
        let mut v_6329: f64 = f64::NAN;
        let mut i_2_8974: i64 = 0;
        let mut u_3_8976: f64 = f64::NAN;
        let mut y_3_8979: f64 = f64::NAN;
        L_6319 = (40.0 * a_6317);
        i_6320 = 0;;
        'l1: while ((i_6320 as f64) < (L_6319 * 0.62)) {
            u_6323 = ((i_6320 as f64) / L_6319);;
            th_6325 = (1.2 + ((3.0 * m::sin((m::min(1.0, (u_6323 / 0.62)) * 3.141592653589793))) * (0.8 + (0.25 * m::sin((((i_6320 as f64) * 0.2) - (t_6160 * 2.4)))))));;
            y_6324 = (self.f_mid_899(u_6323, t_6160) - (th_6325 * 0.5));;
            j_6321 = 0;;
            'l2: while ((j_6321 as f64) < th_6325) {
                self.f_q_837((84.5 + (i_6320 as f64)), (y_6324 + (j_6321 as f64)), &(if (((j_6321 as f64) > (th_6325 * 0.62)) && (th_6325 > 2.0)) { self.f_mx_832(&cc_6318, &P_6171.d[4].get(), 0.26) } else { cc_6318.clone() }), (a_6317 * (1.0 - (0.7 * u_6323))));
                j_6321 = j_6321 + 1;
            }
            i_6320 = i_6320 + 1;
        }
        i_2_8974 = 0;;
        'l3: while (i_2_8974 < 9) {
            p_6326 = self.f_mod_833_0(((t_6160 * 0.42) + ((i_2_8974 as f64) * 0.382)), 1);;
            n_6327 = (6.0 + (5.0 * self.f_hl_847_0(((i_2_8974 as f64) * 3.7))));;
            u_3_8976 = (0.28 + (0.5 * p_6326));;
            x_6328 = (84.5 + (L_6319 * u_3_8976));;
            y_3_8979 = (self.f_mid_899(u_3_8976, t_6160) + (((((i_2_8974 * 5) % 9) - 4) as f64) * (0.3 + (0.75 * p_6326))));;
            v_6329 = ((a_6317 * m::sin((p_6326 * 3.141592653589793))) * 0.8);;
            m_6322 = 0;;
            'l4: while ((m_6322 as f64) < n_6327) {
                self.f_q_837((x_6328 + (m_6322 as f64)), (y_3_8979 + ((m_6322 as f64) * 0.24)), &cc_6318, (v_6329 * (1.0 - ((0.85 * (m_6322 as f64)) / n_6327))));
                m_6322 = m_6322 + 1;
            }
            i_2_8974 = i_2_8974 + 1;
        }
    }

    fn f_steam_897(&self, s_6144: &R<S8>, snow_6177: &Arr<f64>, P_6171: &R<S13>, low_6176: &Arr<f64>, wu_6166: f64, w_6162: &Ta<f64>, t_6160: f64) {
        let mut L_6308: f64 = f64::NAN;
        let mut i_6309: i64 = 0;
        let mut j_6310: i64 = 0;
        let mut u_6311: f64 = f64::NAN;
        let mut b_6312: f64 = f64::NAN;
        let mut y_6313: f64 = f64::NAN;
        let mut th_6314: f64 = f64::NAN;
        let mut cc_6315: Arr<f64> = <Arr<f64>>::u();
        let mut a_6316: f64 = f64::NAN;
        let mut b_2_8969: f64 = f64::NAN;
        L_6308 = (15.0 + (26.0 * m::min(1.0, s_6144.d[16].get())));
        cc_6315 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[5].get(), 0.12), &low_6176, (0.4 * wu_6166));
        a_6316 = ((1.0 - m::max(m::max(m::max(m::max((w_6162.get(4) * 0.2), (w_6162.get(1) * 0.9)), (w_6162.get(11) * 0.7)), (w_6162.get(5) * 0.5)), (w_6162.get(6) * 0.7))) * (1.0 - self.f_sm_830_0(w_6162.get(2), 0, 0.7)));
        if (w_6162.get(2) > 0.02) {
            self.f_plume_898(self.f_sm_830_0(w_6162.get(2), 0, 0.9), &cc_6315, t_6160, &P_6171);
        }
        if (a_6316 < 0.03) {
            return;
        }
        i_6309 = 0;;
        'l1: while ((i_6309 as f64) < L_6308) {
            'c1: {
                u_6311 = ((i_6309 as f64) / L_6308);;
                b_6312 = (0.5 + (0.5 * m::sin((((t_6160 - ((i_6309 as f64) / (3.0 + (9.0 * s_6144.d[16].get())))) * 6.283185307179586) / 11.0))));;
                b_2_8969 = (0.16 + ((1.05 * b_6312) * b_6312));;
                y_6313 = (7.0 - (6.0 * (1.0 - m::exp(((-u_6311) * 2.6)))));;
                th_6314 = ((2.2 + (4.4 * m::pow(u_6311, 0.7))) * b_2_8969);;
                if (th_6314 < 0.5) {
                    break 'c1;
                }
                j_6310 = 0;;
                'l2: while ((j_6310 as f64) < th_6314) {
                    'c2: {
                        if ((u_6311 > 0.45) && (self.f_hl_847_1(((i64f(m::floor((((i_6309 as f64) - (t_6160 * 6.0)) / 2.0))) * 3) + (j_6310 * 7))) < ((u_6311 - 0.45) * 1.3))) {
                            break 'c2;
                        }
                        self.f_q_837((84.5 + (i_6309 as f64)), ((y_6313 - (th_6314 * 0.5)) + (j_6310 as f64)), &(if (((j_6310 as f64) > (th_6314 * 0.62)) && (th_6314 > 2.0)) { self.f_mx_832(&cc_6315, &P_6171.d[4].get(), 0.3) } else { cc_6315.clone() }), (a_6316 * (1.0 - ((0.6 * u_6311) * u_6311))));
                    }
                    j_6310 = j_6310 + 1;
                }
            }
            i_6309 = i_6309 + 1;
        }
    }

    fn f_dim_862(&self, a_6013: f64, sh_6014: f64, c_6015: &Arr<f64>) {
        let l_g_SL_5821 = self.g_SL_5821.sl();
        let l_g_NZ_5829 = self.g_NZ_5829.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6016: i64 = 0;
        let mut y_6017: i64 = 0;
        let mut v_6018: f64 = f64::NAN;
        let mut n_6019: i64 = 0;
        y_6017 = 6;;
        'l1: while (y_6017 < 43) {
            x_6016 = 0;;
            'l2: while (x_6016 < 128) {
                'c2: {
                    if (y_6017 < l_g_SL_5821.geti(x_6016)) {
                        break 'c2;
                    }
                    v_6018 = (self.f_sm_830_3(m::sin(((((((x_6016 as f64) + ((y_6017 as f64) * 0.9)) + (3.0 * l_g_NZ_5829.get((((i32i(y_6017) >> (2 & 31)) * 128) + x_6016)))) - sh_6014) * 6.283185307179586) / 96.0)), (-0.25), 0.12) * a_6013);;
                    if (v_6018 < 0.01) {
                        break 'c2;
                    }
                    n_6019 = (((y_6017 * 128) + x_6016) * 3);;
                    { let t0 = n_6019; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_6015.get(0) * (0.35 + ((l_g_fb_5.geti(n_6019) as f64) / 260.0))) - (l_g_fb_5.geti(n_6019) as f64)) * v_6018)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_6019 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_6015.get(1) * (0.35 + ((l_g_fb_5.geti((n_6019 + 1)) as f64) / 260.0))) - (l_g_fb_5.geti((n_6019 + 1)) as f64)) * v_6018)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_6019 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_6015.get(2) * (0.35 + ((l_g_fb_5.geti((n_6019 + 2)) as f64) / 260.0))) - (l_g_fb_5.geti((n_6019 + 2)) as f64)) * v_6018)); l_g_fb_5.set(t6, t8);  };
                }
                x_6016 = x_6016 + 1;
            }
            y_6017 = y_6017 + 1;
        }
    }

    fn f_mountain_894(&self, P_6171: &R<S13>, wd_6165: f64, wu_6166: f64, wn_6167: f64, moonV_6179: f64, y_6149: &Cell<f64>, edge_6188: f64, sunV_6178: f64, AR_6185: &Arr<f64>, w_6162: &Ta<f64>, low_6176: &Arr<f64>, snow_6177: &Arr<f64>, bg_6183: &Arr<Arr<f64>>, s_6144: &R<S8>, ik_6175: &Arr<f64>, r_6163: &Ta<f64>, t_6160: f64) {
        let mut q0_6282: f64 = f64::NAN;
        let mut lit_6283: f64 = f64::NAN;
        let mut sA_6284: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut gl_6285: [f64; 4] = <[f64; 4]>::u();
        let mut base_6286: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6287: f64 = f64::NAN;
        let mut El_6288: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut Er_6289: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6572: f64 = f64::NAN;
        let mut i_6580: i64 = 0;
        let mut u_6600: f64 = f64::NAN;
        let mut m_6611: f64 = f64::NAN;
        let mut j_6614: i64 = 0;
        let mut h_6617: f64 = f64::NAN;
        let mut v_6620: f64 = f64::NAN;
        let mut a_3_8942: f64 = f64::NAN;
        let mut m_3_8944: [f64; 2] = <[f64; 2]>::u();
        let mut i_3_8950: i64 = 0;
        let mut u_3_8952: Arr<f64> = <Arr<f64>>::u();
        sA_6284 = Arr::<[f64; 4]>::of(vec![[0.0, 0.5, 0.2, 0.72], [0.1, 0.5, 0.5, 0.85], [0.5, 0.85, 0.0, 0.55]]);
        gl_6285 = [1.0, 0.4, 0.3, 0.0];
        base_6286 = self.f_rows_844(&Arr::<R<S21>>::of(vec![R::new(S21 { _0_: Cell::new(8.0), _1_: JC::new(P_6171.d[7].get()) }), R::new(S21 { _0_: Cell::new(22.0), _1_: JC::new(P_6171.d[8].get()) }), R::new(S21 { _0_: Cell::new(40.0), _1_: JC::new(P_6171.d[9].get()) })]));
        j_6614 = 0;;
        'l1: while (j_6614 < 4) {
            a_6572 = (((wd_6165 * vg(&sA_6284.at(0), j_6614)) + (wu_6166 * vg(&sA_6284.at(1), j_6614))) + (wn_6167 * vg(&sA_6284.at(2), j_6614)));;
            m_6611 = (if (j_6614 == 2) { (0.16 * moonV_6179) } else { 0.0 });;
            y_6149.set(6.0);;
            'l2: while (y_6149.get() < 43.0) {
                e_6287 = (1.0 - self.f_sm_830_3(y_6149.get(), (edge_6188 - 2.0), (edge_6188 + 3.0)));;
                lit_6283 = ((vg(&gl_6285, j_6614) * sunV_6178) * e_6287);;
                q0_6282 = AR_6185.getf(y_6149.get());;
                h_6617 = m::min(1.0, (a_6572 + (((wu_6166 * 0.34) * (1.0 - e_6287)) * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.7, 0.8, 0.2, 0.0, 0.0, 0.0, 0.7, 0.0, 0.6, 0.5, 0.0]), &w_6162))));;
                i_6580 = 0;;
                'l3: while (i_6580 < 3) {
                    u_6600 = base_6286.atf(y_6149.get()).get(i_6580);;
                    u_6600 = (u_6600 + (((P_6171.d[10].r().get(i_6580) - u_6600) * h_6617) * 0.72));;
                    u_6600 = (u_6600 + (((low_6176.get(i_6580) - u_6600) * lit_6283) * 0.36));;
                    u_6600 = (u_6600 + ((snow_6177.get(i_6580) - u_6600) * m_6611));;
                    v_6620 = snow_6177.get(i_6580);;
                    v_6620 = (v_6620 + ((P_6171.d[11].r().get(i_6580) - v_6620) * h_6617));;
                    v_6620 = (v_6620 + (((low_6176.get(i_6580) - v_6620) * lit_6283) * 0.4));;
                    self.g_RA_5841.at(j_6614).atf(y_6149.get()).set(i_6580, (u_6600 + ((bg_6183.atf(y_6149.get()).get(i_6580) - u_6600) * q0_6282)));;
                    self.g_SA_5842.at(j_6614).atf(y_6149.get()).set(i_6580, (v_6620 + ((bg_6183.atf(y_6149.get()).get(i_6580) - v_6620) * q0_6282)));;
                    i_6580 = i_6580 + 1;
                }
                y_6149.set(y_6149.get() + 1.0);
            }
            j_6614 = j_6614 + 1;
        }
        self.f_peak_861(&self.g_RA_5841, &self.g_SA_5842, s_6144.d[12].get());
        El_6288 = Arr::<Arr<f64>>::of(vec![]);
        Er_6289 = Arr::<Arr<f64>>::of(vec![]);
        y_6149.set(6.0);;
        'l4: while (y_6149.get() < 43.0) {
            u_3_8952 = self.f_mx_832(&ik_6175, &bg_6183.getf(y_6149.get()), m::min(1.0, (AR_6185.getf(y_6149.get()) * 1.1)));;
            { let t0 = y_6149.get(); let t1 = (if (sunV_6178 > 0.05) { self.f_mx_832(&u_3_8952, &low_6176, ((sunV_6178 * 0.8) * (1.0 - (self.f_sm_830_3(y_6149.get(), edge_6188, (edge_6188 + 6.0)) * 0.7)))) } else { u_3_8952.clone() }); El_6288.setf(t0, t1); };
            if (s_6144.d[30].get() > 0.01) {
                { let t2 = y_6149.get(); let t3 = self.f_mx_832(&El_6288.getf(y_6149.get()), &Arr::<f64>::of(vec![255.0, 246.0, 214.0]), s_6144.d[30].get()); El_6288.setf(t2, t3); };
            }
            { let t4 = y_6149.get(); let t5 = (if (moonV_6179 > 0.05) { self.f_mx_832(&u_3_8952, &snow_6177, (moonV_6179 * 0.6)) } else { u_3_8952.clone() }); Er_6289.setf(t4, t5); };
            y_6149.set(y_6149.get() + 1.0);
        }
        i_3_8950 = 0;;
        'l5: while (i_3_8950 < self.g_EDGE_5826.len()) {
            m_3_8944 = self.g_EDGE_5826.get(i_3_8950);;
            self.f_q_837(m_3_8944[0], m_3_8944[1], &(if (m_3_8944[0] < 86.0) { El_6288.clone() } else { Er_6289.clone() }).getf(m_3_8944[1]), f64::NAN);
            i_3_8950 = i_3_8950 + 1;
        }
        if (r_6163.get(6) > 0.02) {
            self.f_streams_895(r_6163.get(6), t_6160, &snow_6177, &bg_6183, &AR_6185);
        }
        self.f_slide_896(t_6160, &s_6144, &w_6162, &P_6171, &snow_6177, wu_6166, &low_6176, &ik_6175);
        self.f_steam_897(&s_6144, &snow_6177, &P_6171, &low_6176, wu_6166, &w_6162, t_6160);
        a_3_8942 = (w_6162.get(1) * (((0.86 * wd_6165) + (0.55 * wu_6166)) + (0.5 * wn_6167)));;
        if (a_3_8942 > 0.02) {
            self.f_dim_862(a_3_8942, s_6144.d[25].get(), &self.f_mx_832(&P_6171.d[10].get(), &ik_6175, 0.12));
        }
    }

    fn f_cap_901(&self, a_6338: f64, c1_6339: &Arr<f64>, c2_6340: &Arr<f64>, c3_6341: &Arr<f64>, t_6160: f64) {
        let mut g_6342: f64 = f64::NAN;
        let mut hf_6343: f64 = f64::NAN;
        let mut X_6344: f64 = f64::NAN;
        let mut L_6345: f64 = f64::NAN;
        let mut up_6346: f64 = f64::NAN;
        let mut dn_6347: f64 = f64::NAN;
        g_6342 = (0.5 - (0.5 * m::cos((((t_6160 * 6.283185307179586) / 34.0) + 2.6))));
        hf_6343 = (17.0 + (9.0 * g_6342));
        X_6344 = ((85.0 - hf_6343) + (a_6338 * 110.0));
        L_6345 = (((hf_6343 * 2.0) + 10.0) + (10.0 * g_6342));
        up_6346 = (3.4 + (2.4 * g_6342));
        dn_6347 = (4.0 + (5.0 * g_6342));
        self.f_mass_869(X_6344, (X_6344 + L_6345), &{ let X_6344 = X_6344.clone(); let L_6345 = L_6345.clone(); let up_6346 = up_6346.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6348: f64 = a0_;         let mut u_6602: f64 = f64::NAN;
        let mut v_6623: i64 = 0;
        u_6602 = ((x_6348 - X_6344) / L_6345);;
        v_6623 = i64f(m::floor(((x_6348 - X_6344) / 4.0)));;
        return (i64f(m::round((((8.4 + (9.0 * m::pow((m::abs((u_6602 - 0.42)) / 0.58), 1.5))) - (up_6346 * m::pow(m::max(0.0, (1.0 - m::sq((m::abs((u_6602 - 0.42)) / 0.58)))), 0.9))) - (1.6 * w_.f_hl_847_0((((v_6623 as f64) * 1.7) + 5.0)))))) as f64);
 } }); FnV::of(r_) }, &{ let X_6344 = X_6344.clone(); let L_6345 = L_6345.clone(); let dn_6347 = dn_6347.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6349: f64 = a0_;         let mut u_6603: f64 = f64::NAN;
        let mut v_6624: f64 = f64::NAN;
        u_6603 = ((x_6349 - X_6344) / L_6345);;
        v_6624 = w_.f_hl_847_0((((i64f(m::floor(((x_6349 - X_6344) / 3.0))) as f64) * 2.3) + 9.0));;
        return (i64f(m::round(((9.0 + (8.0 * m::pow((m::abs((u_6603 - 0.42)) / 0.58), 1.5))) + (if (u_6603 < 0.72) { ((dn_6347 * m::pow(m::max(0.0, m::sin((m::min(1.0, (u_6603 / 0.72)) * 3.141592653589793))), 0.85)) * (0.6 + (0.5 * v_6624))) } else { (((1.6 * (1.0 - u_6603)) / 0.28) + v_6624) })))) as f64);
 } }); FnV::of(r_) }, &c1_6339, &c2_6340, &c3_6341, &{ let X_6344 = X_6344.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6350: f64 = a0_;         return (0.46 + (0.14 * w_.f_hl_847_1((i64f(m::floor(((x_6350 - X_6344) / 5.0))) + 30))));
 } }); FnV::of(r_) }, &{ let X_6344 = X_6344.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { { let mut x_6351: f64 = a0_;         return (0.78 + (0.1 * w_.f_hl_847_1((i64f(m::floor(((x_6351 - X_6344) / 6.0))) + 44))));
 } }); FnV::of(r_) });
    }

    fn f_noise_836_0(&self, x_5875: f64, y_5876: f64) -> f64 {
        let l_g_NH_5777 = self.g_NH_5777.sl();
        let mut i_5877: i64 = 0;
        let mut j_5878: i64 = 0;
        let mut u_5879: f64 = f64::NAN;
        let mut v_5880: f64 = f64::NAN;
        let mut n_5881: i64 = 0;
        let mut a_5882: f64 = f64::NAN;
        let mut b_5883: f64 = f64::NAN;
        let mut u_2_8809: f64 = f64::NAN;
        let mut v_2_8810: f64 = f64::NAN;
        i_5877 = i64f(m::floor(x_5875));
        j_5878 = i64f(m::floor(y_5876));
        u_5879 = (x_5875 - (i_5877 as f64));
        v_5880 = (y_5876 - (j_5878 as f64));
        n_5881 = (i_5877 + (j_5878 * 57));
        u_2_8809 = ((u_5879 * u_5879) * (3.0 - (2.0 * u_5879)));;
        v_2_8810 = ((v_5880 * v_5880) * (3.0 - (2.0 * v_5880)));;
        a_5882 = l_g_NH_5777.get((i32i(n_5881) & i32i(4095)));;
        b_5883 = l_g_NH_5777.get((i32i((n_5881 + 57)) & i32i(4095)));;
        a_5882 = (a_5882 + ((l_g_NH_5777.get((i32i((n_5881 + 1)) & i32i(4095))) - a_5882) * u_2_8809));;
        b_5883 = (b_5883 + ((l_g_NH_5777.get((i32i((n_5881 + 58)) & i32i(4095))) - b_5883) * u_2_8809));;
        return (a_5882 + ((b_5883 - a_5882) * v_2_8810));
    }

    fn f_curtain_868(&self, t_6101: f64, v_6102: i64, c_6103: &Arr<f64>, a_6104: f64, L_6105: i64, sl_6106: f64, sky_6107: f64) {
        let l_g_CE_5851 = self.g_CE_5851.sl();
        let l_g_SL_5821 = self.g_SL_5821.sl();
        let mut x_6108: i64 = 0;
        let mut y_6109: i64 = 0;
        let mut e_6110: f64 = f64::NAN;
        let mut k_6111: i64 = 0;
        let mut k_2_8900: i64 = 0;
        k_6111 = 0;;
        'l1: while (k_6111 < (128 + 64)) {
            { let t0 = k_6111; let t1 = (self.f_sm_830_3(self.f_noise_836_0(((((k_6111 as f64) - (t_6101 * (v_6102 as f64))) / (L_6105 as f64)) + 400.0), 4.5), 0.36, 0.66) * a_6104); l_g_CE_5851.set(t0, t1); };
            k_6111 = k_6111 + 1;
        }
        y_6109 = 0;;
        'l2: while (y_6109 < (43 - 1)) {
            k_2_8900 = i64f(m::floor(((y_6109 as f64) * sl_6106)));; x_6108 = 0;;
            'l3: while (x_6108 < 128) {
                e_6110 = l_g_CE_5851.get((x_6108 + k_2_8900));;
                if (y_6109 < l_g_SL_5821.geti(x_6108)) {
                    e_6110 = (e_6110 * sky_6107);;
                }
                if (e_6110 > 0.01) {
                    self.f_q_837((x_6108 as f64), (y_6109 as f64), &c_6103, e_6110);
                }
                x_6108 = x_6108 + 1;
            }
            y_6109 = y_6109 + 1;
        }
    }

    fn f_bell_834_0(&self, u_5871: i64, c_5872: i64, r_5873: i64) -> f64 {
        let mut u_2_8808: f64 = f64::NAN;
        u_2_8808 = (((u_5871 - c_5872) as f64) / (r_5873 as f64));;
        return m::exp(((-u_2_8808) * u_2_8808));
    }

    fn f_bell_834_1(&self, u_5871: f64, c_5872: f64, r_5873: f64) -> f64 {
        let mut u_2_8808: f64 = f64::NAN;
        u_2_8808 = ((u_5871 - c_5872) / r_5873);;
        return m::exp(((-u_2_8808) * u_2_8808));
    }

    fn f_black_906(&self, up_6352: f64, P_6171: &R<S13>, ik_6175: &Arr<f64>, s_6144: &R<S8>, t_6160: f64, y_6149: &Cell<f64>) {
        let mut b_6353: f64 = f64::NAN;
        let mut c1_6354: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6355: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6356: Arr<f64> = <Arr<f64>>::u();
        let mut VN_6357: Arr<f64> = <Arr<f64>>::u();
        let mut d_6358: f64 = f64::NAN;
        let mut k1_6359: f64 = f64::NAN;
        let mut a_6574: f64 = f64::NAN;
        let mut i_6582: i64 = 0;
        let mut x_6593: i64 = 0;
        let mut u_6604: f64 = f64::NAN;
        let mut v_6625: f64 = f64::NAN;
        let mut x_2_9004: f64 = f64::NAN;
        c1_6354 = self.f_mx_832(&P_6171.d[3].get(), &ik_6175, 0.3);
        c2_6355 = self.f_mx_832(&P_6171.d[3].get(), &P_6171.d[4].get(), 0.9);
        c3_6356 = self.f_mx_832(&P_6171.d[4].get(), &P_6171.d[5].get(), 0.8);
        VN_6357 = Arr::<f64>::of(vec![]);
        x_6593 = 0;;
        'l1: while (x_6593 < 128) {
            k1_6359 = (((x_6593 as f64) - (s_6144.d[24].get() * 0.6)) / 5.0);;
            b_6353 = ((((((16.0 + (2.0 * self.f_sm_830_2(x_6593, 20, 60))) + (5.0 * self.f_bell_834_0(x_6593, 108, 26))) + ((self.f_hl_847_1((i32i(i64f(m::floor(k1_6359))) & i32i(255))) - 0.5) * 4.0)) + (5.5 * (self.f_noise_836_0((((x_6593 as f64) - (s_6144.d[24].get() * 0.8)) / 17.0), 6.5) - 0.5))) + (((3.4 * m::sin((t_6160 * 0.3))) - 4.5) * self.f_bell_834_0(x_6593, 84, 13))) - up_6352);;
            y_6149.set(0.0);;
            'l2: while ((y_6149.get() < b_6353) && (y_6149.get() < 43.0)) {
                d_6358 = (b_6353 - y_6149.get());;
                if (((x_6593 % 2) == 0) || ((VN_6357.getf(y_6149.get())).is_nan())) {
                    { let t0 = y_6149.get(); let t1 = self.f_noise_836_0((((((x_6593 as f64) + (y_6149.get() * 1.6)) - (s_6144.d[24].get() * 1.1)) / 30.0) + 300.0), (((y_6149.get() - ((x_6593 as f64) * 0.1)) / 5.0) + 14.0)); VN_6357.setf(t0, t1); };
                }
                v_6625 = VN_6357.getf(y_6149.get());;
                self.f_q_837((x_6593 as f64), y_6149.get(), &(if (d_6358 < 1.6) { c2_6355.clone() } else { (if (v_6625 < 0.42) { c1_6354.clone() } else { (if (v_6625 < 0.6) { c2_6355.clone() } else { c3_6356.clone() }) }) }), f64::NAN);
                y_6149.set(y_6149.get() + 1.0);
            }
            x_6593 = x_6593 + 1;
        }
        a_6574 = self.f_clamp_828_0((1.0 - (up_6352 / 30.0)), 0, 1);;
        i_6582 = 0;;
        'l3: while (i_6582 < 9) {
            u_6604 = self.f_mod_833_0(((((i_6582 as f64) * 0.117) * 7.0) + (t_6160 * (0.13 + (0.02 * ((i_6582 % 3) as f64))))), 1);;
            x_2_9004 = (64.0 + (70.0 * u_6604));;
            y_6149.set(((21.0 - (8.0 * self.f_bell_834_1(u_6604, 0.35, 0.3))) + (((i_6582 % 4) as f64) * 2.6)));;
            self.f_puff_870(x_2_9004, y_6149.get(), (5.0 + (4.0 * u_6604)), 1.9, &(if ((i_6582 % 2) != 0) { c2_6355.clone() } else { c1_6354.clone() }), ((a_6574 * 0.9) * m::sin((u_6604 * 3.141592653589793))), i_6582);
            i_6582 = i_6582 + 1;
        }
    }

    fn f_noise_836_1(&self, x_5875: f64, y_5876: i64) -> f64 {
        let l_g_NH_5777 = self.g_NH_5777.sl();
        let mut i_5877: i64 = 0;
        let mut j_5878: i64 = 0;
        let mut u_5879: f64 = f64::NAN;
        let mut v_5880: i64 = 0;
        let mut n_5881: i64 = 0;
        let mut a_5882: f64 = f64::NAN;
        let mut b_5883: f64 = f64::NAN;
        let mut u_2_8809: f64 = f64::NAN;
        let mut v_2_8810: i64 = 0;
        i_5877 = i64f(m::floor(x_5875));
        j_5878 = y_5876;
        u_5879 = (x_5875 - (i_5877 as f64));
        v_5880 = (y_5876 - j_5878);
        n_5881 = (i_5877 + (j_5878 * 57));
        u_2_8809 = ((u_5879 * u_5879) * (3.0 - (2.0 * u_5879)));;
        v_2_8810 = ((v_5880 * v_5880) * (3 - (2 * v_5880)));;
        a_5882 = l_g_NH_5777.get((i32i(n_5881) & i32i(4095)));;
        b_5883 = l_g_NH_5777.get((i32i((n_5881 + 57)) & i32i(4095)));;
        a_5882 = (a_5882 + ((l_g_NH_5777.get((i32i((n_5881 + 1)) & i32i(4095))) - a_5882) * u_2_8809));;
        b_5883 = (b_5883 + ((l_g_NH_5777.get((i32i((n_5881 + 58)) & i32i(4095))) - b_5883) * u_2_8809));;
        return (a_5882 + ((b_5883 - a_5882) * (v_2_8810 as f64)));
    }

    fn f_swell_867_0(&self, y0_6089: i64, amp_6090: i64, L_6091: i64, sh_6092: f64, c1_6093: &Arr<f64>, c2_6094: &Arr<f64>, a_6095: f64, y1_6096: i64, sd_6097: i64) {
        let mut x_6098: i64 = 0;
        let mut y_6099: i64 = 0;
        let mut t_6100: f64 = f64::NAN;
        x_6098 = 0;;
        'l1: while (x_6098 < 128) {
            t_6100 = ((y0_6089 as f64) - ((amp_6090 as f64) * ((self.f_noise_836_1((((x_6098 as f64) + sh_6092) / (L_6091 as f64)), sd_6097) + (0.35 * self.f_noise_836_1((((x_6098 as f64) + (sh_6092 * 1.4)) / ((L_6091 as f64) * 0.3)), (sd_6097 + 5)))) - 0.6)));;
            y_6099 = i64f(m::floor(t_6100));;
            'l2: while (y_6099 < y1_6096) {
                self.f_q_837((x_6098 as f64), (y_6099 as f64), &(if ((y_6099 as f64) < (t_6100 + 1.6)) { c1_6093.clone() } else { c2_6094.clone() }), (a_6095 * (if ((y_6099 as f64) < t_6100) { ((1.0 - t_6100) + (y_6099 as f64)) } else { 1.0 })));
                y_6099 = y_6099 + 1;
            }
            x_6098 = x_6098 + 1;
        }
    }

    fn f_before_900(&self, snow_6177: &Arr<f64>, P_6171: &R<S13>, low_6176: &Arr<f64>, wu_6166: f64, wd_6165: f64, wn_6167: f64, w_6162: &Ta<f64>, s_6144: &R<S8>, ik_6175: &Arr<f64>, t_6160: f64, y_6149: &Cell<f64>, T3_6158: i64, pg_6157: f64, dt_6145: f64) {
        let mut lt_6332: Arr<f64> = <Arr<f64>>::u();
        let mut md_6333: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6334: Arr<f64> = <Arr<f64>>::u();
        let mut L_6336: f64 = f64::NAN;
        let mut RB_6337: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6573: f64 = f64::NAN;
        let mut i_6581: i64 = 0;
        let mut x_6592: i64 = 0;
        let mut u_6601: Arr<f64> = <Arr<f64>>::u();
        let mut v_6622: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8986: f64 = f64::NAN;
        let mut a_3_8987: f64 = f64::NAN;
        let mut a_4_8988: f64 = f64::NAN;
        let mut a_5_8989: f64 = f64::NAN;
        let mut a_6_8990: f64 = f64::NAN;
        let mut a_7_8991: f64 = f64::NAN;
        let mut a_8_8992: f64 = f64::NAN;
        let mut a_9_8993: f64 = f64::NAN;
        let mut a_10_8994: f64 = f64::NAN;
        let mut a_11_8995: f64 = f64::NAN;
        let mut a_12_8996: f64 = f64::NAN;
        let mut a_13_8997: i64 = 0;
        let mut u_3_9000: f64 = f64::NAN;
        lt_6332 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[6].get(), 0.1), &low_6176, (0.34 * wu_6166));
        md_6333 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.24), &low_6176, (0.32 * wu_6166));
        sh_6334 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.5), &low_6176, (0.36 * wu_6166));
        L_6336 = (0.3 * ((wd_6165 + (0.7 * wu_6166)) + (0.6 * wn_6167)));
        a_6573 = w_6162.get(0);;
        if (a_6573 > 0.02) {
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.9) + 78.0), 250) - 76.0), 24.0, 66.0, 4, &lt_6332, &md_6333, &sh_6334, a_6573, 11, (L_6336 * a_6573), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.9) + 206.0), 250) - 76.0), 21.0, 44.0, 3, &lt_6332, &md_6333, &sh_6334, a_6573, 14, (L_6336 * a_6573), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 1.25) + 10.0), 236) - 82.0), 33.0, 74.0, 4, &lt_6332, &md_6333, &sh_6334, a_6573, 21, (L_6336 * a_6573), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 1.25) + 142.0), 236) - 82.0), 32.0, 52.0, 3, &lt_6332, &md_6333, &sh_6334, a_6573, 27, (L_6336 * a_6573), &ik_6175);
        }
        a_2_8986 = w_6162.get(2);;
        if (a_2_8986 > 0.02) {
            i_6581 = 0;;
            'l1: while (i_6581 < 4) {
                self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * (1.5 + ((i_6581 as f64) * 0.13))) + ((i_6581 * 53) as f64)), 210) - 50.0), vg(&([30.0, 21.0, 35.0, 26.0]), i_6581), vg(&([26.0, 18.0, 34.0, 15.0]), i_6581), 2, &lt_6332, &md_6333, &md_6333, a_2_8986, (31 + (i_6581 * 4)), ((0.6 * L_6336) * a_2_8986), &ik_6175);
                i_6581 = i_6581 + 1;
            }
        }
        a_3_8987 = w_6162.get(3);;
        if (a_3_8987 > 0.02) {
            u_6601 = self.f_mx_832(&P_6171.d[6].get(), &snow_6177, 0.25);;
            v_6622 = self.f_mx_832(&P_6171.d[5].get(), &P_6171.d[6].get(), 0.5);;
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.55) + 40.0), 270) - 110.0), 18.0, 108.0, 4, &u_6601, &v_6622, &P_6171.d[5].get(), a_3_8987, 41, (0.12 * a_3_8987), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.55) + 168.0), 270) - 110.0), 20.0, 90.0, 3, &u_6601, &v_6622, &P_6171.d[5].get(), a_3_8987, 44, (0.12 * a_3_8987), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.8) + 96.0), 260) - 100.0), 31.0, 96.0, 4, &u_6601, &v_6622, &P_6171.d[5].get(), a_3_8987, 47, (0.12 * a_3_8987), &ik_6175);
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.8) + 226.0), 260) - 100.0), 30.0, 70.0, 3, &u_6601, &v_6622, &P_6171.d[5].get(), a_3_8987, 52, (0.12 * a_3_8987), &ik_6175);
        }
        a_4_8988 = w_6162.get(9);;
        if (a_4_8988 > 0.02) {
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.7) + 30.0), 250) - 100.0), 30.0, 84.0, 3, &self.f_mx_832(&P_6171.d[6].get(), &snow_6177, 0.5), &P_6171.d[6].get(), &P_6171.d[5].get(), a_4_8988, 61, (0.14 * a_4_8988), &ik_6175);
        }
        a_5_8989 = w_6162.get(10);;
        if (a_5_8989 > 0.02) {
            self.f_band_863((self.f_mod_833_0(((s_6144.d[24].get() * 0.45) + 160.0), 220) - 60.0), 34.0, 50.0, 2, &lt_6332, &md_6333, &sh_6334, a_5_8989, 66, (0.2 * a_5_8989), &ik_6175);
        }
        a_6_8990 = self.f_sl_878(1, &s_6144);;
        if (m::abs(a_6_8990) < 0.99) {
            self.f_cap_901(a_6_8990, &self.f_mx_832(&snow_6177, &low_6176, (0.24 * wu_6166)), &self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.24), &low_6176, (0.3 * wu_6166)), &self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[4].get(), 0.48), &low_6176, (0.42 * wu_6166)), t_6160);
        }
        a_7_8991 = w_6162.get(5);;
        if (a_7_8991 > 0.02) {
            self.f_curtain_868(t_6160, 6, &self.f_mx_832(&P_6171.d[4].get(), &P_6171.d[5].get(), 0.6), (0.94 * a_7_8991), 24, 0.5, 0.3);
        }
        a_8_8992 = w_6162.get(6);;
        if (a_8_8992 > 0.02) {
            self.f_curtain_868(t_6160, 11, &self.f_mx_832(&P_6171.d[4].get(), &P_6171.d[5].get(), 0.7), (0.62 * a_8_8992), 15, 0.15, 0.4);
        }
        a_9_8993 = w_6162.get(8);;
        if (a_9_8993 > 0.02) {
            self.f_curtain_868(t_6160, 5, &P_6171.d[4].get(), (0.8 * a_9_8993), 34, 0.7, 0.4);
        }
        a_10_8994 = w_6162.get(11);;
        if (a_10_8994 > 0.02) {
            self.f_curtain_868(t_6160, 24, &self.f_mx_832(&P_6171.d[4].get(), &P_6171.d[5].get(), 0.4), (0.6 * a_10_8994), 26, 0.9, 0.0);
        }
        a_11_8995 = self.f_sl_878(11, &s_6144);;
        if (m::abs(a_11_8995) < 0.99) {
            self.f_black_906((m::abs(a_11_8995) * 48.0), &P_6171, &ik_6175, &s_6144, t_6160, &y_6149);
        }
        a_12_8996 = w_6162.get(4);;
        if (a_12_8996 > 0.02) {
            self.f_swell_867_0(22, 9, 26, (t_6160 * 2.6), &self.f_mx_832(&P_6171.d[5].get(), &snow_6177, 0.7), &self.f_mx_832(&P_6171.d[5].get(), &P_6171.d[6].get(), 0.35), (0.93 * a_12_8996), 43, 3);
            self.f_swell_867_0(28, 8, 34, ((t_6160 * 3.6) + 40.0), &self.f_mx_832(&P_6171.d[6].get(), &snow_6177, 0.7), &self.f_mx_832(&P_6171.d[5].get(), &P_6171.d[6].get(), 0.65), (0.92 * a_12_8996), 43, 13);
            self.f_swell_867_0(34, 6, 42, ((t_6160 * 4.8) + 90.0), &self.f_mx_832(&P_6171.d[6].get(), &snow_6177, 0.8), &P_6171.d[6].get(), (0.9 * a_12_8996), 43, 23);
        }
        a_13_8997 = (if ((((tr(s_6144.d[6].get()) && (T3_6158 == 0)) && (pg_6157 < 2.0)) && (s_6144.d[5].get() > 9.0)) && (s_6144.d[5].get() < 90.0)) { 1 } else { 0 });;
        {  let t0 = self.f_clamp_828_1((s_6144.d[7].get() + (if (a_13_8997 != 0) { (dt_6145 / 6.0) } else { ((-dt_6145) / 10.0) })), 0.0, 1.0); s_6144.d[7].set(t0); };
        if (s_6144.d[7].get() > 0.001) {
            RB_6337 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![150.0, 110.0, 210.0]), Arr::<f64>::of(vec![90.0, 150.0, 230.0]), Arr::<f64>::of(vec![110.0, 200.0, 130.0]), Arr::<f64>::of(vec![250.0, 236.0, 120.0]), Arr::<f64>::of(vec![250.0, 180.0, 80.0]), Arr::<f64>::of(vec![240.0, 90.0, 80.0])]);
            y_6149.set(4.0);;
            'l2: while (y_6149.get() < 43.0) {
                x_6592 = 56;;
                'l3: while (x_6592 < 128) {
                    u_3_9000 = (m::sqrt(((((x_6592 - 104) * (x_6592 - 104)) as f64) + ((y_6149.get() - 46.0) * (y_6149.get() - 46.0)))) - 29.0);;
                    if ((u_3_9000 >= 0.0) && (u_3_9000 < 7.2)) {
                        self.f_q_837((x_6592 as f64), y_6149.get(), &RB_6337.get(5.min(i64f(m::floor((u_3_9000 / 1.2))))), (0.5 * self.f_sm_830_1(s_6144.d[7].get(), 0, 1)));
                    }
                    x_6592 = x_6592 + 1;
                }
                y_6149.set(y_6149.get() + 1.0);
            }
        }
    }

    fn f_lowland_907(&self, w_6162: &Ta<f64>, bg_6183: &Arr<Arr<f64>>, s_6144: &R<S8>, P_6171: &R<S13>, low_6176: &Arr<f64>, sunV_6178: f64, snow_6177: &Arr<f64>, y_6149: &Cell<f64>, t_6160: f64, ik_6175: &Arr<f64>, r_6163: &Ta<f64>) {
        let mut az_6360: f64 = f64::NAN;
        let mut hz_6361: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6362: f64 = f64::NAN;
        let mut f0_6363: Arr<f64> = <Arr<f64>>::u();
        let mut f1_6364: Arr<f64> = <Arr<f64>>::u();
        let mut ft_6365: Arr<f64> = <Arr<f64>>::u();
        let mut tp_6366: f64 = f64::NAN;
        let mut sw_6367: f64 = f64::NAN;
        let mut g_6368: i64 = 0;
        let mut k1_6369: f64 = f64::NAN;
        let mut i_6583: i64 = 0;
        let mut x_6594: i64 = 0;
        let mut u_6605: Arr<f64> = <Arr<f64>>::u();
        let mut m_6612: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut v_6626: f64 = f64::NAN;
        let mut d_6629: Arr<f64> = <Arr<f64>>::u();
        let mut g_3_9011: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9013: i64 = 0;
        let mut x_4_9014: f64 = f64::NAN;
        let mut k1_3_9017: Arr<f64> = <Arr<f64>>::u();
        az_6360 = self.f_by_876(&Arr::<f64>::of(vec![0.04, 0.04, 0.05, 0.1, 0.72, 0.3, 0.3, 0.03, 0.2, 0.1, 0.04, 0.2]), &w_6162);
        hz_6361 = bg_6183.get(36);
        cv_6362 = self.f_sm_830_3(s_6144.d[13].get(), 0.1, 0.9);
        f0_6363 = self.f_mx_832(&self.f_mx_832(&P_6171.d[12].get(), &low_6176, (0.2 * sunV_6178)), &hz_6361, az_6360);
        f1_6364 = self.f_mx_832(&P_6171.d[13].get(), &hz_6361, az_6360);
        ft_6365 = self.f_mx_832(&self.f_mx_832(&P_6171.d[12].get(), &snow_6177, m::max(m::max(cv_6362, (0.55 * s_6144.d[14].get())), 0.14)), &hz_6361, az_6360);
        sw_6367 = (m::max(0.0, (s_6144.d[16].get() - 0.5)) * 2.2);
        if (sunV_6178 > 0.1) {
            ft_6365 = self.f_mx_832(&ft_6365, &low_6176, (0.35 * sunV_6178));;
        }
        y_6149.set(28.0);;
        'l1: while (y_6149.get() < 43.0) {
            g_6368 = (if (sw_6367 > 0.05) { i64f(m::round((((sw_6367 * (42.0 - y_6149.get())) / 9.0) * (0.6 + (0.6 * m::sin(((t_6160 * 2.2) - (y_6149.get() * 0.1)))))))) } else { 0 });;
            x_6594 = 0;;
            'l2: while (x_6594 < 128) {
                'c2: {
                    tp_6366 = self.g_WOOD_5827.get(((x_6594 + 4) - 4.min(g_6368)));;
                    if (y_6149.get() < tp_6366) {
                        break 'c2;
                    }
                    k1_6369 = (y_6149.get() - tp_6366);;
                    self.f_q_837((x_6594 as f64), y_6149.get(), &(if (k1_6369 == 0.0) { ft_6365.clone() } else { (if ((k1_6369 < (1.0 + (2.4 * cv_6362))) && tr((((x_6594 as f64) + y_6149.get()) % 3.0))) { ft_6365.clone() } else { (if ((k1_6369 < 3.0) && tr((((x_6594 as f64) + tp_6366) % 2.0))) { f0_6363.clone() } else { f1_6364.clone() }) }) }), f64::NAN);
                }
                x_6594 = x_6594 + 1;
            }
            y_6149.set(y_6149.get() + 1.0);
        }
        az_6360 = (az_6360 * 0.6);;
        g_3_9011 = self.f_mx_832(&self.f_mx_832(&P_6171.d[14].get(), &hz_6361, az_6360), &snow_6177, cv_6362);;
        k1_3_9017 = self.f_mx_832(&self.f_mx_832(&self.f_mx_832(&P_6171.d[14].get(), &ik_6175, 0.25), &hz_6361, az_6360), &P_6171.d[11].get(), cv_6362);;
        d_6629 = self.f_mx_832(&self.f_mx_832(&P_6171.d[6].get(), &P_6171.d[14].get(), 0.5), &snow_6177, (cv_6362 * 0.7));;
        x_3_9013 = 0;;
        'l3: while (x_3_9013 < 128) {
            if (x_3_9013 > 52) {
                self.f_q_837((x_3_9013 as f64), 42.0, &d_6629, 0.7);
            } else {
                y_6149.set(((if (x_3_9013 > 49) { 42 } else { 41 }) as f64));;
                'l4: while (y_6149.get() < 43.0) {
                    u_6605 = (if (y_6149.get() < 42.0) { g_3_9011.clone() } else { (if (((x_3_9013 * 3) % 7) < 3) { k1_3_9017.clone() } else { g_3_9011.clone() }) });;
                    if ((s_6144.d[15].get() * 1.2) > self.f_hl_847_0((((x_3_9013 as f64) * 3.3) + (y_6149.get() * 1.7)))) {
                        u_6605 = self.f_mx_832(&snow_6177, &P_6171.d[11].get(), 0.2);;
                    } else {
                        if ((s_6144.d[14].get() * 0.7) > self.f_hl_847_0((((i64f(m::floor(((x_3_9013 as f64) / 3.0))) as f64) * 1.7) + y_6149.get()))) {
                            u_6605 = self.f_mx_832(&snow_6177, &P_6171.d[14].get(), 0.35);;
                        }
                    }
                    self.f_q_837((x_3_9013 as f64), y_6149.get(), &u_6605, f64::NAN);
                    y_6149.set(y_6149.get() + 1.0);
                }
            }
            x_3_9013 = x_3_9013 + 1;
        }
        if (r_6163.get(6) > 0.02) {
            i_6583 = 0;;
            'l5: while (i_6583 < 8) {
                'c5: {
                    m_6612 = self.g_GUL_5831.get(i_6583);;
                    if !(m_6612.len() != 0) {
                        break 'c5;
                    }
                    x_4_9014 = m_6612.at((m_6612.len() - 1))[0];;
                    if ((x_4_9014 < 54.0) || (m_6612.at((m_6612.len() - 1))[1] < 36.0)) {
                        break 'c5;
                    }
                    v_6626 = self.f_sm_830_3(r_6163.get(6), 0.5, 0.9);;
                    y_6149.set(37.0);;
                    'l6: while (y_6149.get() < 43.0) {
                        self.f_q_837((x_4_9014 + 1.0), y_6149.get(), &snow_6177, (v_6626 * (0.7 + (0.3 * m::sin((((y_6149.get() * 1.2) - (t_6160 * 9.0)) + (i_6583 as f64)))))));
                        self.f_q_837((x_4_9014 + 2.0), y_6149.get(), &snow_6177, (v_6626 * 0.8));
                        y_6149.set(y_6149.get() + 1.0);
                    }
                }
                i_6583 = i_6583 + 1;
            }
        }
    }

    fn f_lampAt_908(&self, i_6370: i64, s_6144: &R<S8>, wn_6167: f64, t_6160: f64) -> f64 {
        let mut a_6371: f64 = f64::NAN;
        a_6371 = self.f_sm_830_3(s_6144.d[10].get(), (0.12 + ((i_6370 as f64) * 0.2)), (0.3 + ((i_6370 as f64) * 0.2)));
        return (a_6371 * (1.0 - (wn_6167 * self.f_sm_830_3(m::sin(((t_6160 * 0.055) + ((i_6370 as f64) * 1.9))), 0.8, 0.92))));
    }

    fn f_bar_838_2(&self, x_5890: f64, y_5891: i64, w_5892: i64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = i64f(m::round(x_5890));;
        y_2_8814 = y_5891;;
        w_2_8815 = w_5892;;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_smoke_910(&self, x0_6383: i64, y0_6384: i64, ph_6385: f64, a0_6386: f64, snow_6177: &Arr<f64>, P_6171: &R<S13>, low_6176: &Arr<f64>, wu_6166: f64, s_6144: &R<S8>, t_6160: f64, w_6162: &Ta<f64>, y_6149: &Cell<f64>) {
        let mut h_6387: i64 = 0;
        let mut i_6388: i64 = 0;
        let mut w0_6389: f64 = f64::NAN;
        let mut X_6390: f64 = f64::NAN;
        let mut cc_6391: Arr<f64> = <Arr<f64>>::u();
        let mut n_6392: i64 = 0;
        let mut W0_6393: f64 = f64::NAN;
        let mut a_6394: f64 = f64::NAN;
        let mut k1_6395: f64 = f64::NAN;
        cc_6391 = self.f_mx_832(&self.f_mx_832(&snow_6177, &P_6171.d[5].get(), 0.25), &low_6176, (0.35 * wu_6166));
        n_6392 = 15;
        W0_6393 = s_6144.d[16].get();
        h_6387 = 0;;
        'l1: while (h_6387 < n_6392) {
            k1_6395 = ((h_6387 as f64) / (n_6392 as f64));;
            X_6390 = ((((x0_6383 as f64) + (((W0_6393 * 14.0) * m::pow(k1_6395, 0.8)) * (1.0 + (0.5 * W0_6393)))) + ((0.6 + (1.2 * k1_6395)) * m::sin(((((h_6387 as f64) * 0.42) - (t_6160 * 1.1)) + ph_6385)))) + (3.0 * k1_6395));;
            w0_6389 = (1.0 + (2.6 * k1_6395));;
            a_6394 = ((((0.62 * a0_6386) * (1.0 - k1_6395)) * (1.0 - (0.6 * w_6162.get(11)))) * (1.0 - (0.5 * w_6162.get(4))));;
            y_6149.set(((y0_6384 as f64) - ((h_6387 as f64) * (1.0 - (0.45 * m::min(1.0, W0_6393))))));;
            i_6388 = 0;;
            'l2: while ((i_6388 as f64) < w0_6389) {
                if ((k1_6395 < 0.4) || (self.f_hl_847_1((((h_6387 * 3) + (i_6388 * 7)) + i64f(m::floor(((t_6160 * 1.6) + ph_6385))))) > (k1_6395 - 0.35))) {
                    self.f_q_837(((i64f(m::round((X_6390 - (w0_6389 / 2.0)))) + i_6388) as f64), y_6149.get(), &cc_6391, a_6394);
                }
                i_6388 = i_6388 + 1;
            }
            h_6387 = h_6387 + 1;
        }
    }

    fn f_hamlet_909(&self, w_6162: &Ta<f64>, bg_6183: &Arr<Arr<f64>>, s_6144: &R<S8>, P_6171: &R<S13>, snow_6177: &Arr<f64>, wn_6167: f64, t_6160: f64, ik_6175: &Arr<f64>, sunV_6178: f64, low_6176: &Arr<f64>, wd_6165: f64, GL_6184: &Arr<R<S14>>, wu_6166: f64, y_6149: &Cell<f64>, r_6163: &Ta<f64>) {
        let l_g_NZ_5829 = self.g_NZ_5829.sl();
        let mut az_6372: f64 = f64::NAN;
        let mut hz_6373: Arr<f64> = <Arr<f64>>::u();
        let mut n_6374: i64 = 0;
        let mut m_6375: R<S25> = <R<S25>>::u();
        let mut u_6376: Arr<f64> = <Arr<f64>>::u();
        let mut C1_6377: R<S26> = <R<S26>>::u();
        let mut cv_6378: f64 = f64::NAN;
        let mut pa_6379: Arr<f64> = <Arr<f64>>::u();
        let mut Lp_6380: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6381: Arr<f64> = <Arr<f64>>::u();
        let mut kk_6382: Sym = Sym(0);
        let mut a_6575: f64 = f64::NAN;
        let mut i_6584: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut z_6609: Arr<f64> = <Arr<f64>>::u();
        let mut h_6619: f64 = f64::NAN;
        let mut sd_2_9022: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9023: i64 = 0;
        let mut i_3_9024: i64 = 0;
        let mut i_4_9025: i64 = 0;
        let mut i_5_9026: i64 = 0;
        let mut u_3_9030: f64 = f64::NAN;
        let mut a_3_9033: f64 = f64::NAN;
        let mut a_4_9034: f64 = f64::NAN;
        let mut x_3_9036: i64 = 0;
        az_6372 = self.f_by_876(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.02, 0.42, 0.14, 0.14, 0.0, 0.08, 0.03, 0.0, 0.1]), &w_6162);
        hz_6373 = bg_6183.get(36);
        cv_6378 = self.f_sm_830_3(s_6144.d[13].get(), 0.1, 0.9);
        pa_6379 = self.f_mx_832(&P_6171.d[15].get(), &P_6171.d[16].get(), 0.2);
        Lp_6380 = Arr::<f64>::of(vec![]);
        sd_6381 = self.f_mx_832(&P_6171.d[11].get(), &snow_6177, 0.4);
        i_6584 = 0;;
        'l1: while (i_6584 < 4) {
            { let t0 = i_6584; let t1 = self.f_lampAt_908(i_6584, &s_6144, wn_6167, t_6160); Lp_6380.set(t0, t1); };
            i_6584 = i_6584 + 1;
        }
        C1_6377 = { let t2: Arr<f64> = P_6171.d[17].get(); let t3: Arr<f64> = self.f_mx_832(&P_6171.d[18].get(), &ik_6175, 0.2); let t4: Arr<f64> = self.f_mx_832(&P_6171.d[17].get(), &P_6171.d[18].get(), 0.35); let t5: Arr<f64> = self.f_mx_832(&P_6171.d[17].get(), &P_6171.d[18].get(), 0.55); let t6: Arr<f64> = self.f_mx_832(&P_6171.d[18].get(), &ik_6175, 0.3); let t7: Arr<f64> = self.f_mx_832(&P_6171.d[17].get(), &snow_6177, 0.3); let t8: Arr<f64> = P_6171.d[16].get(); let t9: Arr<f64> = self.f_mx_832(&P_6171.d[15].get(), &ik_6175, 0.3); let t10: Arr<f64> = self.f_mx_832(&P_6171.d[15].get(), &ik_6175, 0.45); let t11: Arr<f64> = self.f_mx_832(&snow_6177, &P_6171.d[16].get(), (0.16 + (0.2 * wn_6167))); let t12: Arr<f64> = self.f_mx_832(&P_6171.d[11].get(), &P_6171.d[15].get(), 0.3); let t13: Arr<f64> = self.f_mx_832(&P_6171.d[15].get(), &P_6171.d[3].get(), 0.35); R::new(S26 { d: [JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8), JC::new(t9), JC::new(t10), JC::new(t11), JC::new(t12), JC::new(t13)], x: Default::default(), ord: Ord_::of(vec![Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162)]) }) };;
        if (sunV_6178 > 0.05) {
            {  let t14 = self.f_mx_832(&C1_6377.d[5].get(), &low_6176, (0.7 * sunV_6178)); C1_6377.d[5].set(t14); };
            {  let t15 = self.f_mx_832(&C1_6377.d[9].get(), &low_6176, (0.4 * sunV_6178)); C1_6377.d[9].set(t15); };
        }
        if (s_6144.d[11].get() > 0.05) {
            {  let t16 = self.f_mx_832(&C1_6377.d[0].get(), &P_6171.d[18].get(), (0.3 * s_6144.d[11].get())); C1_6377.d[0].set(t16); };
            {  let t17 = self.f_mx_832(&C1_6377.d[5].get(), &P_6171.d[5].get(), (0.3 * s_6144.d[11].get())); C1_6377.d[5].set(t17); };
        }
        i_2_9023 = 0;;
        'l2: while (i_2_9023 < 4) {
            { let t18 = self.st.cat(Sym(89), self.st.num((i_2_9023 as f64))); let t19 = self.f_mx_832(&self.f_mx_832(&pa_6379, &snow_6177, (0.2 * wd_6165)), &self.g_LAMP_5802, (Lp_6380.get(i_2_9023) * (1.0 - (0.25 * wd_6165)))); C1_6377.ds(t18, t19); };
            i_2_9023 = i_2_9023 + 1;
        }
        let t20 = C1_6377.clone();
        'l3: for k_ in t20.ord.keys(&[Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162)]) {
            let on_ = match k_ { _ => t20.dg(k_).some() };
            if !on_ { continue; }
            kk_6382 = k_;
                { let t21 = kk_6382; let t22 = self.f_mx_832(&C1_6377.dg(kk_6382), &hz_6373, (if (self.st.char_at(kk_6382, 0.0) == Sym(89)) { (az_6372 * 0.4) } else { az_6372 })); C1_6377.ds(t21, t22); };
        }
        sd_2_9022 = self.f_mx_832(&sd_6381, &hz_6373, az_6372);;
        z_6609 = self.f_mx_832(&snow_6177, &hz_6373, az_6372);;
        n_6374 = 0;;
        'l4: while (n_6374 < self.g_HS_5832.len()) {
            m_6375 = self.g_HS_5832.get(n_6374);;
            u_6376 = C1_6377.dg(m_6375._1_.get());;
            if (((self.st.char_at(m_6375._1_.get(), 0.0) == Sym(118)) || (m_6375._1_.get() == Sym(155))) || (m_6375._1_.get() == Sym(162))) {
                h_6619 = ((m_6375._3_.get() - 25.0) / 10.0);;
                if (((cv_6378 > 0.02) && (self.f_hl_847_0((((i64f(m::floor((m_6375._2_.get() / 2.0))) as f64) * 1.3) + (m_6375._3_.get() * 2.9))) < (cv_6378 * 1.5))) && (m_6375._1_.get() != Sym(152))) {
                    u_6376 = (if ((m_6375._1_.get() == Sym(154)) && (cv_6378 > 0.6)) { sd_2_9022.clone() } else { z_6609.clone() });;
                } else {
                    if ((s_6144.d[14].get() > 0.02) && (l_g_NZ_5829.getf(m_6375._0_.get()) < (s_6144.d[14].get() * 0.5))) {
                        u_6376 = sd_2_9022.clone();;
                    } else {
                        if ((s_6144.d[15].get() > 0.02) && (l_g_NZ_5829.getf(m_6375._0_.get()) < (s_6144.d[15].get() * (0.3 + (0.03 * (m_6375._3_.get() - 25.0)))))) {
                            u_6376 = z_6609.clone();;
                        }
                    }
                }
            }
            n_6374 = n_6374;;
            self.f_q_837(m_6375._2_.get(), m_6375._3_.get(), &u_6376, f64::NAN);
            n_6374 = n_6374 + 1;
        }
        i_3_9024 = 0;;
        'l5: while (i_3_9024 < 4) {
            if (Lp_6380.get(i_3_9024) > 0.03) {
                let _ = GL_6184.push(R::new(S14 { _0_: Cell::new(vg(&([11.0, 16.0, 33.0, 37.0]), i_3_9024)), _1_: Cell::new(38.0), _2_: Cell::new(8.0), _3_: JC::new(self.g_FIRE_5801.clone()), _4_: Cell::new(((0.4 * Lp_6380.get(i_3_9024)) * (1.0 - (0.75 * wd_6165)))) }));
            }
            i_3_9024 = i_3_9024 + 1;
        }
        if ((wu_6166 + wn_6167) > 0.02) {
            a_6575 = (0.55 * (wu_6166 + wn_6167));;
            i_4_9025 = 0;;
            'l6: while (i_4_9025 < 4) {
                self.f_bar_838_2(vg(&([10.0, 15.0, 32.0, 36.0]), i_4_9025), 41, (if (i_4_9025 < 2) { 3 } else { 2 }), 1, &self.g_FIRE_5801, (a_6575 * Lp_6380.get(i_4_9025)));
                i_4_9025 = i_4_9025 + 1;
            }
        }
        self.f_smoke_910(17, 25, 0.0, 1.0, &snow_6177, &P_6171, &low_6176, wu_6166, &s_6144, t_6160, &w_6162, &y_6149);
        self.f_smoke_910(37, 29, 3.1, 0.8, &snow_6177, &P_6171, &low_6176, wu_6166, &s_6144, t_6160, &w_6162, &y_6149);
        a_3_9033 = m::max(m::max((r_6163.get(5) * 0.8), r_6163.get(8)), (r_6163.get(11) * 0.6));;
        if (a_3_9033 > 0.04) {
            i_5_9026 = 0;;
            'l7: while (i_5_9026 < 9) {
                x_6595 = (if (i_5_9026 < 6) { (6 + (i_5_9026 * 4)) } else { (29 + ((i_5_9026 - 6) * 5)) });;
                u_3_9030 = (((t_6160 * 0.8) + self.f_hl_847_1(i_5_9026)) % 1.0);;
                self.f_q_837((x_6595 as f64), (((if (i_5_9026 < 6) { 35 } else { 36 }) as f64) + ((u_3_9030 * u_3_9030) * 6.0)), &snow_6177, (0.9 * a_3_9033));
                i_5_9026 = i_5_9026 + 1;
            }
        }
        a_4_9034 = r_6163.get(6);;
        if (a_4_9034 > 0.04) {
            x_3_9036 = 6;;
            'l8: while (x_3_9036 < 42) {
                if ((x_3_9036 < 26) || (x_3_9036 > 28)) {
                    y_6149.set(((if (x_3_9036 < 27) { 35 } else { 36 }) as f64));;
                    'l9: while (y_6149.get() < 42.0) {
                        if (self.f_mod_833_0(((y_6149.get() - (i64f(m::floor((t_6160 * 20.0))) as f64)) + ((x_3_9036 * 5) as f64)), 7) > 1.0) {
                            self.f_q_837((x_3_9036 as f64), y_6149.get(), &snow_6177, (0.6 * a_4_9034));
                        }
                        y_6149.set(y_6149.get() + 1.0);
                    }
                }
                x_3_9036 = (x_3_9036 + 3);;
            }
        }
    }

    fn f_lake_864(&self, t_6038: f64, sc_6039: f64, wa_6040: &Arr<f64>, wb_6041: &Arr<f64>, mir_6042: f64, rou_6043: f64, paw_6044: f64, px_6045: f64, py_6046: f64, tint_6047: [f64; 3]) {
        let l_g_WN_5830 = self.g_WN_5830.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut j_6048: i64 = 0;
        let mut y_6049: i64 = 0;
        let mut x_6050: i64 = 0;
        let mut i_6051: i64 = 0;
        let mut a_6052: i64 = 0;
        let mut b_6053: i64 = 0;
        let mut sx_6054: i64 = 0;
        let mut p_6055: f64 = f64::NAN;
        let mut m_6056: i64 = 0;
        let mut n_6057: f64 = f64::NAN;
        let mut n1_6058: i64 = 0;
        let mut sh_6059: i64 = 0;
        let mut q0_6060: f64 = f64::NAN;
        let mut r_6061: f64 = f64::NAN;
        let mut g_6062: f64 = f64::NAN;
        let mut l_6063: f64 = f64::NAN;
        let mut u_6064: f64 = f64::NAN;
        let mut d_6065: f64 = f64::NAN;
        let mut k_6066: i64 = 0;
        let mut pw_6067: f64 = f64::NAN;
        let mut base_6068: [f64; 3] = <[f64; 3]>::u();
        let mut k_2_8871: f64 = f64::NAN;
        let mut pw_2_8879: f64 = f64::NAN;
        let mut sx_2_8881: i64 = 0;
        let mut i_2_8884: i64 = 0;
        base_6068 = [0.0, 0.0, 0.0];
        j_6048 = 0;;
        'l1: while (j_6048 < 21) {
            y_6049 = (43 + j_6048);;
            if (y_6049 >= 64) {
                break 'l1;
            }
            a_6052 = (0.max(((43 - 1) - (2 * j_6048))) * 128);;
            b_6053 = (0.max(((43 - 2) - (2 * j_6048))) * 128);;
            u_6064 = ((j_6048 as f64) / 20.0);;
            k_6066 = 0;;
            'l2: while (k_6066 < 3) {
                base_6068[k_6066 as usize] = (wb_6041.get(k_6066) + ((wa_6040.get(k_6066) - wb_6041.get(k_6066)) * (0.2 + (0.8 * u_6064))));;
                k_6066 = k_6066 + 1;
            }
            d_6065 = ((m::sin((((j_6048 as f64) * 1.9) + (t_6038 * 1.3))) * (0.35 + (rou_6043 * 2.4))) + ((m::sin((((j_6048 as f64) * 0.8) - (t_6038 * 0.7))) * rou_6043) * 1.6));;
            sh_6059 = (i32i(i64f(m::floor(((sc_6039 * (0.6 + u_6064)) + ((j_6048 * 37) as f64))))) & i32i(255));;
            n1_6058 = (y_6049 * 256);;
            q0_6060 = (m::exp((((-((y_6049 as f64) - py_6046)) * ((y_6049 as f64) - py_6046)) / 9.0)) * paw_6044);;
            x_6050 = 0;;
            'l3: while (x_6050 < 128) {
                n_6057 = l_g_WN_5830.get((n1_6058 + (i32i(((x_6050 + 256) - sh_6059)) & i32i(255))));;
                pw_6067 = 0.0;;
                if (q0_6060 > 0.05) {
                    pw_2_8879 = (((x_6050 as f64) - px_6045) / 24.0);;
                    pw_6067 = (q0_6060 * m::exp(((-pw_2_8879) * pw_2_8879)));;
                }
                sx_6054 = (x_6050 + i64f(m::round((d_6065 + ((pw_6067 * (n_6057 - 0.5)) * 16.0)))));;
                sx_2_8881 = (if (sx_6054 < 0) { 0 } else { (if (sx_6054 > 127) { 127 } else { sx_6054 }) });;
                p_6055 = ((mir_6042 * (1.0 - (0.75 * pw_6067))) * (1.0 - (0.12 * u_6064)));;
                i_6051 = ((a_6052 + sx_2_8881) * 3);;
                m_6056 = ((b_6053 + sx_2_8881) * 3);;
                r_6061 = (base_6068[0] + ((((((l_g_fb_5.geti(i_6051) + l_g_fb_5.geti(m_6056)) as f64) * 0.5) * tint_6047[0]) - base_6068[0]) * p_6055));;
                g_6062 = (base_6068[1] + ((((((l_g_fb_5.geti((i_6051 + 1)) + l_g_fb_5.geti((m_6056 + 1))) as f64) * 0.5) * tint_6047[1]) - base_6068[1]) * p_6055));;
                l_6063 = (base_6068[2] + ((((((l_g_fb_5.geti((i_6051 + 2)) + l_g_fb_5.geti((m_6056 + 2))) as f64) * 0.5) * tint_6047[2]) - base_6068[2]) * p_6055));;
                k_2_8871 = ((rou_6043 * 0.28) + (pw_6067 * 0.3));;
                if (n_6057 > (0.86 - k_2_8871)) {
                    r_6061 = (r_6061 + ((wb_6041.get(0) - r_6061) * 0.55));;
                    g_6062 = (g_6062 + ((wb_6041.get(1) - g_6062) * 0.55));;
                    l_6063 = (l_6063 + ((wb_6041.get(2) - l_6063) * 0.55));;
                } else {
                    if (n_6057 < (0.1 + (k_2_8871 * 0.7))) {
                        r_6061 = (r_6061 + ((wa_6040.get(0) - r_6061) * 0.5));;
                        g_6062 = (g_6062 + ((wa_6040.get(1) - g_6062) * 0.5));;
                        l_6063 = (l_6063 + ((wa_6040.get(2) - l_6063) * 0.5));;
                    }
                }
                i_2_8884 = (((y_6049 * 128) + x_6050) * 3);;
                l_g_fb_5.set(i_2_8884, r_6061);;
                l_g_fb_5.set((i_2_8884 + 1), g_6062);;
                l_g_fb_5.set((i_2_8884 + 2), l_6063);;
                x_6050 = x_6050 + 1;
            }
            j_6048 = j_6048 + 1;
        }
    }

    fn f_skins_865(&self, sn_6069: f64, ice_6070: f64, t_6071: f64, snow_6072: &Arr<f64>, ss_6073: &Arr<f64>, sl_6074: &Arr<f64>) {
        let l_g_NZ_5829 = self.g_NZ_5829.sl();
        let l_g_WN_5830 = self.g_WN_5830.sl();
        let mut x_6075: i64 = 0;
        let mut y_6076: i64 = 0;
        let mut n_6077: f64 = f64::NAN;
        let mut e_6078: f64 = f64::NAN;
        let mut sh_6079: i64 = 0;
        sh_6079 = (i32i(i64f(m::floor((t_6071 * 0.8)))) & i32i(255));
        y_6076 = 43;;
        'l1: while (y_6076 < 64) {
            x_6075 = 0;;
            'l2: while (x_6075 < 128) {
                'c2: {
                    e_6078 = ((43.0 + (sn_6069 * (2.0 + (4.0 * l_g_NZ_5829.get(((20 * 128) + x_6075)))))) + (ice_6070 * 1.6));;
                    if (x_6075 > 92) {
                        e_6078 = (if ((y_6076 as f64) > (63.0 - (((sn_6069 * ((x_6075 - 92) as f64)) * 0.3) * (0.6 + l_g_NZ_5829.get(((30 * 128) + x_6075)))))) { 99.0 } else { e_6078 });;
                    }
                    if ((y_6076 as f64) < e_6078) {
                        self.f_q_837((x_6075 as f64), (y_6076 as f64), &(if ((y_6076 as f64) > (e_6078 - 1.2)) { ss_6073.clone() } else { snow_6072.clone() }), f64::NAN);
                        break 'c2;
                    }
                    n_6077 = l_g_WN_5830.get(((((i32i(y_6076) >> (1 & 31)) + 9) * 256) + (i32i(((x_6075 + 256) - sh_6079)) & i32i(255))));;
                    if (n_6077 < ((ice_6070 * 0.36) + (sn_6069 * 0.16))) {
                        self.f_q_837((x_6075 as f64), (y_6076 as f64), &(if ((n_6077 > (((ice_6070 * 0.36) + (sn_6069 * 0.16)) - 0.03)) || (((y_6076 % 2) != 0) && (n_6077 > 0.2))) { ss_6073.clone() } else { (if (ice_6070 > sn_6069) { sl_6074.clone() } else { snow_6072.clone() }) }), 0.94);
                    }
                }
                x_6075 = x_6075 + 1;
            }
            y_6076 = y_6076 + 1;
        }
    }

    fn f_bar_838_3(&self, x_5890: f64, y_5891: f64, w_5892: f64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = i64f(m::round(x_5890));;
        y_2_8814 = i64f(m::round(y_5891));;
        w_2_8815 = i64f(m::round(w_5892));;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_bar_838_4(&self, x_5890: f64, y_5891: f64, w_5892: i64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = i64f(m::round(x_5890));;
        y_2_8814 = i64f(m::round(y_5891));;
        w_2_8815 = w_5892;;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_rings_912(&self, a_6405: f64, c_6406: &Arr<f64>, t_6160: f64) {
        let mut i_6407: i64 = 0;
        let mut j_6408: i64 = 0;
        let mut u_6409: f64 = f64::NAN;
        let mut m_6410: i64 = 0;
        let mut x_6411: f64 = f64::NAN;
        let mut y_6412: f64 = f64::NAN;
        let mut v_6413: f64 = f64::NAN;
        i_6407 = 0;;
        'l1: while ((i_6407 as f64) < (a_6405 * 15.0)) {
            u_6409 = ((t_6160 * 0.8) + ((i_6407 as f64) * 0.618));;
            m_6410 = i64f(m::floor(u_6409));;
            u_6409 = (u_6409 - (m_6410 as f64));;
            x_6411 = (self.f_hl_847_0((((i_6407 as f64) * 7.31) + (((i32i(m_6410) & i32i(63)) as f64) * 2.17))) * 126.0);;
            y_6412 = (45.0 + (self.f_hl_847_0((((i_6407 as f64) * 3.77) + (((i32i(m_6410) & i32i(63)) as f64) * 5.13))) * 17.0));;
            v_6413 = (1.0 + (u_6409 * (2.0 + ((y_6412 - 43.0) * 0.16))));;
            j_6408 = 0;;
            'l2: while (j_6408 < 12) {
                self.f_q_837((x_6411 + (m::cos(((j_6408 as f64) * 0.524)) * v_6413)), (y_6412 + ((m::sin(((j_6408 as f64) * 0.524)) * v_6413) * 0.32)), &c_6406, (0.75 * (1.0 - u_6409)));
                j_6408 = j_6408 + 1;
            }
            i_6407 = i_6407 + 1;
        }
    }

    fn f_bar_838_5(&self, x_5890: i64, y_5891: i64, w_5892: i64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = x_5890;;
        y_2_8814 = y_5891;;
        w_2_8815 = w_5892;;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_bar_838_6(&self, x_5890: f64, y_5891: i64, w_5892: f64, h_5893: i64, c_5894: &Arr<f64>, a_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut x_2_8813: i64 = 0;
        let mut y_2_8814: i64 = 0;
        let mut w_2_8815: i64 = 0;
        x_2_8813 = i64f(m::round(x_5890));;
        y_2_8814 = y_5891;;
        w_2_8815 = i64f(m::round(w_5892));;
        j_5896 = 0;
        'l1: while (j_5896 < h_5893) {
            i_5897 = 0;
            'l2: while (i_5897 < w_2_8815) {
                self.f_q_837(((x_2_8813 + i_5897) as f64), ((y_2_8814 + j_5896) as f64), &c_5894, a_5895);
                i_5897 = i_5897 + 1;
            }
            j_5896 = j_5896 + 1;
        }
    }

    fn f_splash_913(&self, a_6414: f64, c_6415: &Arr<f64>, foam_6416: i64, t_6160: f64, r_6163: &Ta<f64>) {
        let mut i_6417: i64 = 0;
        let mut u_6418: f64 = f64::NAN;
        let mut m_6419: i64 = 0;
        let mut x_6420: i64 = 0;
        let mut y_6421: i64 = 0;
        let mut v_6422: i64 = 0;
        let mut i_2_9057: i64 = 0;
        let mut m_3_9060: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_3_9062: f64 = f64::NAN;
        let mut y_3_9064: i64 = 0;
        let mut v_3_9066: f64 = f64::NAN;
        i_6417 = 0;;
        'l1: while ((i_6417 as f64) < (a_6414 * 46.0)) {
            'c1: {
                u_6418 = ((t_6160 * 1.6) + ((i_6417 as f64) * 0.618));;
                m_6419 = i64f(m::floor(u_6418));;
                u_6418 = (u_6418 - (m_6419 as f64));;
                if (u_6418 > 0.6) {
                    break 'c1;
                }
                m_6419 = (i32i(m_6419) & i32i(63));;
                x_6420 = i64f(m::round((self.f_hl_847_0((((i_6417 as f64) * 7.31) + ((m_6419 as f64) * 2.17))) * 126.0)));;
                y_6421 = i64f(m::round((45.0 + (self.f_hl_847_0((((i_6417 as f64) * 3.77) + ((m_6419 as f64) * 5.13))) * 17.0))));;
                v_6422 = (if (u_6418 < 0.3) { 1 } else { 2 });;
                self.f_q_837(((x_6420 - v_6422) as f64), ((y_6421 - v_6422) as f64), &c_6415, 0.85);
                self.f_q_837(((x_6420 + v_6422) as f64), ((y_6421 - v_6422) as f64), &c_6415, 0.85);
                self.f_bar_838_5((x_6420 - 1), y_6421, 3, 1, &c_6415, 0.55);
            }
            i_6417 = i_6417 + 1;
        }
        if (foam_6416 != 0) {
            i_2_9057 = 0;;
            'l2: while (i_2_9057 < 8) {
                'c2: {
                    m_3_9060 = self.g_GUL_5831.get(i_2_9057);;
                    if !(m_3_9060.len() != 0) {
                        break 'c2;
                    }
                    x_3_9062 = (m_3_9060.at((m_3_9060.len() - 1))[0] + 1.0);;
                    if ((x_3_9062 < 54.0) || (m_3_9060.at((m_3_9060.len() - 1))[1] < 36.0)) {
                        break 'c2;
                    }
                    y_3_9064 = 0;;
                    'l3: while (y_3_9064 < 5) {
                        v_3_9066 = (2.0 + ((y_3_9064 as f64) * 1.4));;
                        self.f_bar_838_6(((x_3_9062 - v_3_9066) + (i64f(m::round(m::sin((((t_6160 * 2.0) + ((y_3_9064 as f64) * 1.8)) + (i_2_9057 as f64))))) as f64)), (43 + y_3_9064), ((v_3_9066 * 2.0) - ((if (y_3_9064 > 2) { 3 } else { 0 }) as f64)), 1, &c_6415, (r_6163.get(6) * (0.9 - ((y_3_9064 as f64) * 0.15))));
                        y_3_9064 = y_3_9064 + 1;
                    }
                }
                i_2_9057 = i_2_9057 + 1;
            }
        }
    }

    fn f_plop_914(&self, a_6423: f64, c_6424: &Arr<f64>, t_6160: f64) {
        let mut i_6425: i64 = 0;
        let mut u_6426: f64 = f64::NAN;
        let mut m_6427: i64 = 0;
        let mut x_6428: i64 = 0;
        let mut y_6429: i64 = 0;
        let mut j_6615: i64 = 0;
        let mut j_2_9071: i64 = 0;
        i_6425 = 0;;
        'l1: while ((i_6425 as f64) < (a_6423 * 26.0)) {
            u_6426 = ((t_6160 * 1.1) + ((i_6425 as f64) * 0.618));;
            m_6427 = i64f(m::floor(u_6426));;
            u_6426 = (u_6426 - (m_6427 as f64));;
            m_6427 = (i32i(m_6427) & i32i(63));;
            x_6428 = i64f(m::round((self.f_hl_847_0((((i_6425 as f64) * 5.31) + ((m_6427 as f64) * 2.17))) * 126.0)));;
            y_6429 = i64f(m::round((46.0 + (self.f_hl_847_0((((i_6425 as f64) * 3.77) + ((m_6427 as f64) * 5.13))) * 16.0))));;
            if (u_6426 < 0.4) {
                j_6615 = (if (u_6426 < 0.2) { 3 } else { 2 });;
                self.f_bar_838_5(x_6428, (y_6429 - j_6615), 1, j_6615, &c_6424, f64::NAN);
                self.f_q_837(((x_6428 - 1) as f64), ((y_6429 - 1) as f64), &c_6424, 0.7);
                self.f_q_837(((x_6428 + 1) as f64), ((y_6429 - 1) as f64), &c_6424, 0.7);
            } else {
                j_2_9071 = (1 + i64f(m::floor(((u_6426 - 0.4) * 5.0))));;
                self.f_q_837(((x_6428 - j_2_9071) as f64), (y_6429 as f64), &c_6424, (1.0 - u_6426));
                self.f_q_837(((x_6428 + j_2_9071) as f64), (y_6429 as f64), &c_6424, (1.0 - u_6426));
                self.f_bar_838_5(((x_6428 - j_2_9071) + 1), (y_6429 + 1), ((j_2_9071 * 2) - 1), 1, &c_6424, (0.7 * (1.0 - u_6426)));
            }
            i_6425 = i_6425 + 1;
        }
    }

    fn f_sm_830_4(&self, p_5861: f64, a_5862: f64, b_5863: i64) -> f64 {
        let mut t_5864: f64 = f64::NAN;
        t_5864 = self.f_clamp_828_0(((p_5861 - a_5862) / ((b_5863 as f64) - a_5862)), 0, 1);
        return ((t_5864 * t_5864) * (3.0 - (2.0 * t_5864)));
    }

    fn f_wave_866(&self, x_6080: f64, y_6081: f64, w_6082: f64, foam_6083: &Arr<f64>, a_6084: f64, sd_6085: i64) {
        let mut i_6086: i64 = 0;
        let mut u_6087: f64 = f64::NAN;
        let mut n_6088: i64 = 0;
        let mut x_2_8893: i64 = 0;
        let mut y_2_8894: i64 = 0;
        let mut w_2_8895: i64 = 0;
        let mut i_2_8896: i64 = 0;
        x_2_8893 = i64f(m::round(x_6080));;
        y_2_8894 = i64f(m::round(y_6081));;
        w_2_8895 = 4.max(i64f(m::round(w_6082)));;
        i_6086 = 0;;
        'l1: while (i_6086 < w_2_8895) {
            u_6087 = ((i_6086 as f64) / ((w_2_8895 - 1) as f64));;
            self.f_q_837(((x_2_8893 + i_6086) as f64), ((y_2_8894 - (if ((u_6087 > 0.3) && (u_6087 < 0.78)) { 1 } else { 0 })) as f64), &foam_6083, (a_6084 * (if (u_6087 < 0.3) { (0.35 + (2.0 * u_6087)) } else { 1.0 })));
            i_6086 = i_6086 + 1;
        }
        n_6088 = i64f(m::round(((w_2_8895 as f64) * 0.9)));;
        i_2_8896 = 1;;
        'l2: while (i_2_8896 < n_6088) {
            if (self.f_hl_847_0((((i64f(m::floor((((i_2_8896 + (sd_6085 * 3)) as f64) / 3.0))) as f64) * 1.9) + (sd_6085 as f64))) < 0.62) {
                self.f_q_837((((x_2_8893 + i64f(m::round(((w_2_8895 as f64) * 0.7)))) + i_2_8896) as f64), ((y_2_8894 + (if ((i_2_8896 as f64) > ((n_6088 as f64) * 0.55)) { 1 } else { 0 })) as f64), &foam_6083, ((a_6084 * 0.6) * (1.0 - ((i_2_8896 as f64) / (n_6088 as f64)))));
            }
            i_2_8896 = i_2_8896 + 1;
        }
    }

    fn f_waves_915(&self, a_6430: f64, foam_6431: &Arr<f64>, wd_6165: f64, t_6160: f64, w_6162: &Ta<f64>, s_6144: &R<S8>) {
        let mut i_6432: i64 = 0;
        let mut y_6433: f64 = f64::NAN;
        let mut u_6434: f64 = f64::NAN;
        let mut h_6435: f64 = f64::NAN;
        let mut f_6436: Arr<f64> = <Arr<f64>>::u();
        f_6436 = self.f_mx_832(&foam_6431, &self.g_WHITE_5803, (0.4 * wd_6165));
        i_6432 = 0;;
        'l1: while (i_6432 < 16) {
            'c1: {
                u_6434 = (((((i_6432 * 7) % 16) as f64) + 0.5) / 16.0);;
                y_6433 = (46.0 + (u_6434 * 16.0));;
                h_6435 = ((a_6430 * (0.5 + (0.5 * m::sin(((t_6160 * 0.7) + ((i_6432 as f64) * 2.4)))))) * (if (i_6432 < 10) { 1.0 } else { w_6162.get(11) }));;
                if (h_6435 < 0.12) {
                    break 'c1;
                }
                self.f_wave_866((self.f_mod_833_0((((i_6432 * 57) as f64) + (s_6144.d[23].get() * 12.0)), 176) - 36.0), y_6433, ((7.0 + ((10.0 + (6.0 * w_6162.get(11))) * u_6434)) * (0.5 + (0.5 * h_6435))), &f_6436, m::min(1.0, (h_6435 * 1.6)), i_6432);
            }
            i_6432 = i_6432 + 1;
        }
    }

    fn f_burst_916(&self, a_6437: f64, c_6438: &Arr<f64>, t_6160: f64) {
        let mut n_6439: i64 = 0;
        let mut k1_6440: i64 = 0;
        let mut u_6441: f64 = f64::NAN;
        let mut i_6442: i64 = 0;
        let mut h_6443: f64 = f64::NAN;
        let mut x_6444: f64 = f64::NAN;
        let mut j_6445: i64 = 0;
        let mut u_2_9076: f64 = f64::NAN;
        n_6439 = 0;;
        'l1: while (n_6439 < 2) {
            'c1: {
                u_6441 = ((t_6160 * 0.24) + ((n_6439 as f64) * 0.5));;
                k1_6440 = i64f(m::floor(u_6441));;
                u_2_9076 = ((u_6441 - (k1_6440 as f64)) * 4.2);;
                if (u_2_9076 > 1.6) {
                    break 'c1;
                }
                x_6444 = (6.0 + (38.0 * self.f_hl_847_0(((((i32i(k1_6440) & i32i(63)) as f64) * 3.3) + (n_6439 as f64)))));;
                i_6442 = (-4);;
                'l2: while (i_6442 < 5) {
                    h_6443 = (((a_6437 * (8.0 - ((i_6442.abs() as f64) * 1.2))) * (0.5 + (0.6 * self.f_hl_847_0((((i_6442 as f64) * 2.7) + ((k1_6440 % 7) as f64)))))) * m::sin((m::min(1.0, (u_2_9076 / 1.6)) * 3.141592653589793)));;
                    j_6445 = 0;;
                    'l3: while ((j_6445 as f64) < h_6443) {
                        self.f_q_837((((x_6444 + ((i_6442 as f64) * (0.7 + (0.35 * u_2_9076)))) + ((((j_6445 as f64) / 4.0) * (i_6442 as f64)) * 0.35)) + ((j_6445 as f64) * 0.25)), ((44 - j_6445) as f64), &c_6438, (if ((j_6445 as f64) > (h_6443 - 2.0)) { 0.7 } else { 0.95 }));
                        j_6445 = j_6445 + 1;
                    }
                    i_6442 = i_6442 + 1;
                }
                self.f_bar_838_2((x_6444 - 6.0), 44, 13, 1, &c_6438, (a_6437 * m::max(0.0, (1.0 - (u_2_9076 * 0.5)))));
            }
            n_6439 = n_6439 + 1;
        }
    }

    fn f_water_911(&self, t_6160: f64, wd_6165: f64, P_6171: &R<S13>, snow_6177: &Arr<f64>, w_6162: &Ta<f64>, s_6144: &R<S8>, sunV_6178: f64, moonV_6179: f64, y_6149: &Cell<f64>, wu_6166: f64, wn_6167: f64, low_6176: &Arr<f64>, r_6163: &Ta<f64>) {
        let mut u0_6396: i64 = 0;
        let mut p_6397: f64 = f64::NAN;
        let mut paw_6398: f64 = f64::NAN;
        let mut px_6399: f64 = f64::NAN;
        let mut py_6400: f64 = f64::NAN;
        let mut tint_6401: [f64; 3] = <[f64; 3]>::u();
        let mut hi_6402: Arr<f64> = <Arr<f64>>::u();
        let mut m_6404: f64 = f64::NAN;
        let mut a_6576: f64 = f64::NAN;
        let mut i_6585: i64 = 0;
        let mut x_6596: i64 = 0;
        let mut u_6606: f64 = f64::NAN;
        let mut a_2_9042: f64 = f64::NAN;
        let mut a_3_9043: f64 = f64::NAN;
        let mut a_4_9044: f64 = f64::NAN;
        let mut a_5_9045: f64 = f64::NAN;
        let mut u_3_9049: f64 = f64::NAN;
        u0_6396 = i64f(m::floor((t_6160 / 19.0)));
        p_6397 = ((t_6160 - ((u0_6396 * 19) as f64)) / 12.0);
        paw_6398 = (if (p_6397 < 1.0) { m::sin((p_6397 * 3.141592653589793)) } else { 0.0 });
        px_6399 = (-24.0 + (p_6397 * 176.0));
        py_6400 = (49.0 + (8.0 * self.f_hl_847_0(((u0_6396 as f64) * 1.3))));
        tint_6401 = [(0.88 + (0.06 * wd_6165)), 0.92, 0.98];
        hi_6402 = self.f_mx_832(&P_6171.d[19].get(), &snow_6177, 0.5);
        paw_6398 = (paw_6398 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 1.0, 0.0, 1.0, 0.5, 0.4, 0.0, 0.6, 0.3, 0.9, 1.0, 0.0]), &w_6162));;
        self.f_lake_864(s_6144.d[19].get(), s_6144.d[20].get(), &P_6171.d[20].get(), &P_6171.d[19].get(), s_6144.d[18].get(), s_6144.d[17].get(), paw_6398, px_6399, py_6400, tint_6401);
        if ((s_6144.d[13].get() > 0.02) || (s_6144.d[14].get() > 0.02)) {
            self.f_skins_865(s_6144.d[13].get(), s_6144.d[14].get(), t_6160, &self.f_mx_832(&snow_6177, &P_6171.d[11].get(), 0.12), &self.f_mx_832(&P_6171.d[11].get(), &P_6171.d[19].get(), 0.3), &self.f_mx_832(&snow_6177, &P_6171.d[19].get(), 0.45));
        }
        a_6576 = m::max((sunV_6178 * (1.0 - (0.4 * s_6144.d[17].get()))), moonV_6179);;
        if (a_6576 > 0.05) {
            y_6149.set(((43 + 1) as f64));;
            'l1: while (y_6149.get() < 64.0) {
                m_6404 = (2.0 + ((y_6149.get() - 43.0) * (0.22 + (0.12 * s_6144.d[17].get()))));;
                x_6596 = ((if (wu_6166 > wn_6167) { (27 + 1) } else { (111 - 2) }) + i64f(m::round((m::sin(((y_6149.get() * 2.3) + (t_6160 * 1.4))) * (1.0 + (1.4 * s_6144.d[17].get()))))));;
                u_6606 = (0.5 + (0.5 * m::sin(((y_6149.get() * 1.7) - (t_6160 * 1.1)))));;
                if (u_6606 > 0.22) {
                    self.f_bar_838_3(((x_6596 as f64) - (m_6404 * u_6606)), y_6149.get(), (((2.0 * m_6404) * u_6606) + 1.0), 1, &(if (wu_6166 > wn_6167) { self.f_mx_832(&low_6176, &self.g_WHITE_5803, 0.25) } else { Arr::<f64>::of(vec![240.0, 236.0, 214.0]) }), (((if ((wu_6166 > wn_6167) && (y_6149.get() > 53.0)) { 0.4 } else { 0.62 }) * a_6576) * u_6606));
                }
                y_6149.set(y_6149.get() + 1.0);
            }
        }
        a_2_9042 = ((((wu_6166 * 0.7) + wn_6167) * s_6144.d[10].get()) * (1.0 - (0.6 * s_6144.d[13].get())));;
        if (a_2_9042 > 0.03) {
            i_6585 = 0;;
            'l2: while (i_6585 < 4) {
                u_3_9049 = self.f_lampAt_908(i_6585, &s_6144, wn_6167, t_6160);;
                y_6149.set(((43 + 1) as f64));;
                'l3: while (y_6149.get() < ((43 + 9) as f64)) {
                    self.f_bar_838_4((vg(&([10.0, 15.0, 32.0, 36.0]), i_6585) + (i64f(m::round((m::sin((((y_6149.get() * 1.7) + (t_6160 * 1.6)) + (i_6585 as f64))) * (0.5 + s_6144.d[17].get())))) as f64)), y_6149.get(), (if (i_6585 < 2) { 3 } else { 2 }), 1, &self.g_LAMP_5802, (((0.55 * a_2_9042) * u_3_9049) * (1.0 - ((y_6149.get() - 43.0) / 10.0))));
                    y_6149.set(y_6149.get() + 1.0);
                }
                i_6585 = i_6585 + 1;
            }
        }
        if (s_6144.d[30].get() > 0.02) {
            y_6149.set(((43 + 1) as f64));;
            'l4: while (y_6149.get() < 58.0) {
                self.f_bar_838_1((18 + i64f(m::round((3.0 * m::sin((y_6149.get() * 2.1)))))), y_6149.get(), (12.0 - ((y_6149.get() - 43.0) * 0.4)), 1, &Arr::<f64>::of(vec![255.0, 244.0, 210.0]), (0.45 * s_6144.d[30].get()));
                y_6149.set((y_6149.get() + 2.0));;
            }
        }
        a_3_9043 = m::max(r_6163.get(5), (0.5 * r_6163.get(8)));;
        if (a_3_9043 > 0.02) {
            self.f_rings_912(a_3_9043, &hi_6402, t_6160);
        }
        a_4_9044 = m::max(r_6163.get(6), (0.55 * r_6163.get(11)));;
        if (a_4_9044 > 0.02) {
            self.f_splash_913(a_4_9044, &hi_6402, (if (r_6163.get(6) > 0.02) { 1 } else { 0 }), t_6160, &r_6163);
        }
        if (r_6163.get(7) > 0.02) {
            self.f_plop_914(r_6163.get(7), &self.f_mx_832(&hi_6402, &self.g_WHITE_5803, (0.5 * wd_6165)), t_6160);
        }
        a_5_9045 = self.f_sm_830_4(s_6144.d[17].get(), 0.62, 1);;
        if (a_5_9045 > 0.02) {
            self.f_waves_915(a_5_9045, &hi_6402, wd_6165, t_6160, &w_6162, &s_6144);
        }
        if (r_6163.get(11) > 0.05) {
            self.f_burst_916(r_6163.get(11), &self.f_mx_832(&hi_6402, &snow_6177, 0.5), t_6160);
        }
    }

    fn f_tn_857(&self, c_5983: &Arr<f64>) -> Arr<f64> {
        return self.f_mx_832(&c_5983, &self.g_toneInk_5836.get(), self.g_toneA_5837.get());
    }

    fn f_cutOn_841(&self) {
        self.g_ton_5781.set(1);;
        self.g_bx0_5782.set(999.0);;
        self.g_by0_5784.set(999.0);;
        self.g_bx1_5783.set(-1.0);;
        self.g_by1_5785.set(-1.0);;
    }

    fn f_cutOff_842(&self, ink_5914: &Arr<f64>, ia_5915: f64, rim_5916: &Arr<f64>, ra_5917: f64, side_5918: i64) {
        let l_g_TM_5780 = self.g_TM_5780.sl();
        let l_g_TB_5779 = self.g_TB_5779.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_5919: f64 = f64::NAN;
        let mut y_5920: f64 = f64::NAN;
        let mut n_5921: f64 = f64::NAN;
        let mut i_5922: f64 = f64::NAN;
        let mut x0_5923: f64 = f64::NAN;
        let mut x1_5924: f64 = f64::NAN;
        let mut y0_5925: f64 = f64::NAN;
        let mut y1_5926: f64 = f64::NAN;
        let mut y_2_8823: f64 = f64::NAN;
        let mut x_3_8825: f64 = f64::NAN;
        self.g_ton_5781.set(0);;
        if (self.g_bx1_5783.get() < 0.0) {
            return;
        }
        x0_5923 = m::max(0.0, (self.g_bx0_5782.get() - 1.0));
        x1_5924 = m::min(((128 - 1) as f64), (self.g_bx1_5783.get() + 1.0));
        y0_5925 = m::max(0.0, (self.g_by0_5784.get() - 1.0));
        y1_5926 = m::min(((64 - 1) as f64), (self.g_by1_5785.get() + 1.0));
        y_5920 = y0_5925;;
        'l1: while (y_5920 <= y1_5926) {
            x_5919 = x0_5923;;
            'l2: while (x_5919 <= x1_5924) {
                n_5921 = ((y_5920 * 128.0) + x_5919);;
                i_5922 = (n_5921 * 3.0);;
                if (l_g_TM_5780.getif(n_5921) != 0) {
                    l_g_fb_5.setf(i_5922, l_g_TB_5779.getf(i_5922));;
                    l_g_fb_5.setf((i_5922 + 1.0), l_g_TB_5779.getf((i_5922 + 1.0)));;
                    l_g_fb_5.setf((i_5922 + 2.0), l_g_TB_5779.getf((i_5922 + 2.0)));;
                    if ((ra_5917 > 0.03) && ((((x_5919 + (side_5918 as f64)) < 0.0) || ((x_5919 + (side_5918 as f64)) >= 128.0)) || !(l_g_TM_5780.getif((n_5921 + (side_5918 as f64))) != 0))) {
                        { let t0 = i_5922; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((rim_5916.get(0) - (l_g_fb_5.getif(i_5922) as f64)) * ra_5917)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (i_5922 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((rim_5916.get(1) - (l_g_fb_5.getif((i_5922 + 1.0)) as f64)) * ra_5917)); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (i_5922 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((rim_5916.get(2) - (l_g_fb_5.getif((i_5922 + 2.0)) as f64)) * ra_5917)); l_g_fb_5.setf(t6, t8);  };
                    }
                } else {
                    if (((((x_5919 > 0.0) && (l_g_TM_5780.getif((n_5921 - 1.0)) != 0)) || ((x_5919 < ((128 - 1) as f64)) && (l_g_TM_5780.getif((n_5921 + 1.0)) != 0))) || ((y_5920 > 0.0) && (l_g_TM_5780.getif((n_5921 - 128.0)) != 0))) || ((y_5920 < ((64 - 1) as f64)) && (l_g_TM_5780.getif((n_5921 + 128.0)) != 0))) {
                        { let t9 = i_5922; let t10 = l_g_fb_5.getif(t9); let t11 = ((t10 as f64) + ((ink_5914.get(0) - (l_g_fb_5.getif(i_5922) as f64)) * ia_5915)); l_g_fb_5.setf(t9, t11);  };
                        { let t12 = (i_5922 + 1.0); let t13 = l_g_fb_5.getif(t12); let t14 = ((t13 as f64) + ((ink_5914.get(1) - (l_g_fb_5.getif((i_5922 + 1.0)) as f64)) * ia_5915)); l_g_fb_5.setf(t12, t14);  };
                        { let t15 = (i_5922 + 2.0); let t16 = l_g_fb_5.getif(t15); let t17 = ((t16 as f64) + ((ink_5914.get(2) - (l_g_fb_5.getif((i_5922 + 2.0)) as f64)) * ia_5915)); l_g_fb_5.setf(t15, t17);  };
                    }
                }
                x_5919 = x_5919 + 1.0;
            }
            y_5920 = y_5920 + 1.0;
        }
        y_2_8823 = self.g_by0_5784.get();;
        'l3: while (y_2_8823 <= self.g_by1_5785.get()) {
            x_3_8825 = self.g_bx0_5782.get();;
            'l4: while (x_3_8825 <= self.g_bx1_5783.get()) {
                l_g_TM_5780.setif(((y_2_8823 * 128.0) + x_3_8825), 0);;
                x_3_8825 = x_3_8825 + 1.0;
            }
            y_2_8823 = y_2_8823 + 1.0;
        }
    }

    fn f_lerp_829(&self, a_5858: i64, b_5859: i64, t_5860: f64) -> f64 {
        return ((a_5858 as f64) + (((b_5859 - a_5858) as f64) * t_5860));
    }

    fn f_ln_839(&self, x0_5898: i64, y0_5899: i64, x1_5900: i64, y1_5901: i64, c_5902: &Arr<f64>, a_5903: f64) {
        let mut n_5904: i64 = 0;
        let mut i_5905: i64 = 0;
        let mut x0_2_8817: i64 = 0;
        let mut y0_2_8818: i64 = 0;
        let mut x1_2_8819: i64 = 0;
        let mut y1_2_8820: i64 = 0;
        x0_2_8817 = x0_5898;;
        y0_2_8818 = y0_5899;;
        x1_2_8819 = x1_5900;;
        y1_2_8820 = y1_5901;;
        n_5904 = ((x1_2_8819 - x0_2_8817).abs()).max((y1_2_8820 - y0_2_8818).abs());
        i_5905 = 0;;
        'l1: while (i_5905 <= n_5904) {
            self.f_q_837((i64f(m::round(self.f_lerp_829(x0_2_8817, x1_2_8819, (if (n_5904 != 0) { ((i_5905 as f64) / (n_5904 as f64)) } else { 0.0 })))) as f64), (i64f(m::round(self.f_lerp_829(y0_2_8818, y1_2_8820, (if (n_5904 != 0) { ((i_5905 as f64) / (n_5904 as f64)) } else { 0.0 })))) as f64), &c_5902, a_5903);
            i_5905 = i_5905 + 1;
        }
    }

    fn f_boat_917(&self, s_6144: &R<S8>, w_6162: &Ta<f64>, t_6160: f64, ik_6175: &Arr<f64>, P_6171: &R<S13>, bg_6183: &Arr<Arr<f64>>, dark_6182: f64, snow_6177: &Arr<f64>, y_6149: &Cell<f64>, low_6176: &Arr<f64>, sunV_6178: f64) {
        let mut up_6446: i64 = 0;
        let mut b_6447: f64 = f64::NAN;
        let mut y0_6448: i64 = 0;
        let mut az_6449: f64 = f64::NAN;
        let mut n_6450: i64 = 0;
        let mut tl_6451: f64 = f64::NAN;
        let mut cv_6452: f64 = f64::NAN;
        let mut x_6597: i64 = 0;
        let mut d_6630: i64 = 0;
        let mut n_2_9083: i64 = 0;
        up_6446 = (-(i64f(m::round((s_6144.d[11].get() * 1.2)))));
        b_6447 = (m::sin(s_6144.d[22].get()) * (0.5 + (0.8 * m::min(1.0, s_6144.d[17].get()))));
        y0_6448 = ((46 + up_6446) + i64f(m::round(b_6447)));
        az_6449 = self.f_by_876(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.02, 0.4, 0.12, 0.14, 0.0, 0.08, 0.03, 0.0, 0.1]), &w_6162);
        tl_6451 = (if (s_6144.d[17].get() > 0.6) { m::sin((t_6160 * 1.9)) } else { 0.0 });
        cv_6452 = s_6144.d[13].get();
        self.g_stp_5835.set(self.g_stp_5835.get() + 1);
        self.g_toneInk_5836.set(self.f_mx_832(&self.f_mx_832(&ik_6175, &P_6171.d[10].get(), 0.4), &bg_6183.get(36), az_6449));;
        self.g_toneA_5837.set(self.f_clamp_828_1((dark_6182 + (az_6449 * 0.8)), 0.0, 0.8));;
        n_6450 = 0;;
        'l1: while (n_6450 < 3) {
            self.f_bar_838_5((41 + (n_6450 * 5)), 44, 1, (3 - i64f(m::round((s_6144.d[11].get() * 1.5)))), &self.f_tn_857(&self.g_MAT_5800.d[7].get()), f64::NAN);
            n_6450 = n_6450 + 1;
        }
        self.f_bar_838_5(39, 43, 14, 1, &(if ((cv_6452 > 0.4) || (s_6144.d[15].get() > 0.5)) { snow_6177.clone() } else { self.f_tn_857(&self.g_MAT_5800.d[6].get()) }), f64::NAN);
        self.f_bar_838_5(39, 44, 14, 1, &self.f_tn_857(&self.g_MAT_5800.d[7].get()), f64::NAN);
        self.f_cutOn_841();
        n_2_9083 = 0;;
        'l2: while (n_2_9083 < 12) {
            d_6630 = i64f(m::round(((tl_6451 * ((n_2_9083 - 6) as f64)) * 0.16)));;
            x_6597 = (55 + n_2_9083);;
            y_6149.set(((y0_6448 + d_6630) as f64));;
            self.f_q_837((x_6597 as f64), (y_6149.get() - ((if ((n_2_9083 < 1) || (n_2_9083 > 10)) { 2 } else { (if ((n_2_9083 < 3) || (n_2_9083 > 9)) { 1 } else { 0 }) }) as f64)), &(if (((cv_6452 > 0.4) && (n_2_9083 > 0)) && (n_2_9083 < 11)) { snow_6177.clone() } else { self.f_tn_857(&self.g_MAT_5800.d[3].get()) }), f64::NAN);
            if ((n_2_9083 > 0) && (n_2_9083 < 11)) {
                self.f_q_837((x_6597 as f64), ((y_6149.get() + 1.0) - ((if ((n_2_9083 < 3) || (n_2_9083 > 9)) { 1 } else { 0 }) as f64)), &self.f_tn_857(&self.g_MAT_5800.d[6].get()), f64::NAN);
            }
            if ((n_2_9083 > 1) && (n_2_9083 < 10)) {
                self.f_q_837((x_6597 as f64), (y_6149.get() + 1.0), &self.f_tn_857(&self.g_MAT_5800.d[7].get()), f64::NAN);
            }
            n_2_9083 = n_2_9083 + 1;
        }
        self.f_bar_838_5(59, ((y0_6448 - 1) + i64f(m::round((tl_6451 * (-0.3))))), 1, 1, &self.f_tn_857(&self.g_MAT_5800.d[6].get()), f64::NAN);
        self.f_bar_838_5(62, (y0_6448 - 1), 1, 1, &self.f_tn_857(&self.g_MAT_5800.d[6].get()), f64::NAN);
        self.f_cutOff_842(&self.g_toneInk_5836.get(), 0.55, &low_6176, (sunV_6178 * 0.5), (-1));
        self.f_ln_839(52, 43, 55, (y0_6448 - 2), &self.f_tn_857(&self.g_MAT_5800.d[7].get()), f64::NAN);
        self.f_bar_838_5(56, (y0_6448 + 2), 10, 1, &self.f_mx_832(&P_6171.d[20].get(), &ik_6175, 0.3), 0.6);
    }

    fn f_spr_858(&self, S_5984: &Arr<Sym>, x_5985: i64, y_5986: i64, f_5987: i64, M_5988: &R<S27>) {
        let mut j_5989: i64 = 0;
        let mut i_5990: i64 = 0;
        let mut r_5991: Sym = Sym(0);
        let mut ch_5992: Sym = Sym(0);
        let mut n_5993: i64 = 0;
        j_5989 = 0;;
        'l1: while (j_5989 < S_5984.len()) {
            r_5991 = S_5984.get(j_5989);;
            n_5993 = self.st.len(r_5991);;
            i_5990 = 0;;
            'l2: while (i_5990 < n_5993) {
                ch_5992 = self.st.char_at(r_5991, ((if (f_5987 > 0) { i_5990 } else { ((n_5993 - 1) - i_5990) }) as f64));;
                if (ch_5992 != Sym(48)) {
                    self.f_q_837(((x_5985 + i_5990) as f64), ((y_5986 + j_5989) as f64), &self.f_tn_857(&M_5988.dg(ch_5992)), f64::NAN);
                }
                i_5990 = i_5990 + 1;
            }
            j_5989 = j_5989 + 1;
        }
    }

    fn f_cranes_918(&self, s_6144: &R<S8>, pg_6157: f64, T3_6158: i64, dt_6145: f64, t_6160: f64, ik_6175: &Arr<f64>, P_6171: &R<S13>, dark_6182: f64, w_6162: &Ta<f64>, low_6176: &Arr<f64>, sunV_6178: f64) {
        let mut b_6453: R<S20> = <R<S20>>::u();
        let mut on_6454: bool = false;
        let mut i_6455: i64 = 0;
        let mut x_6456: f64 = f64::NAN;
        let mut y_6457: f64 = f64::NAN;
        let mut S_6458: Arr<Sym> = <Arr<Sym>>::u();
        b_6453 = s_6144.B_.get();
        on_6454 = (((((pg_6157 == 0.0) || (pg_6157 == 1.0)) || (pg_6157 == 3.0)) || (pg_6157 == 9.0)) || ((pg_6157 == 4.0) && (T3_6158 < 2)));
        if (T3_6158 == 2) {
            on_6454 = (pg_6157 == 0.0);;
        }
        if !tr(b_6453.on_.get()) {
            {  let t0 = b_6453.w_.get(); let t1 = (t0 - dt_6145); b_6453.w_.set(t1);  };
            if (!on_6454 || (b_6453.w_.get() > 0.0)) {
                return;
            }
            b_6453.on_.set(1.0);;
            b_6453.x_.set((-18.0 + 1e-9));;
        }
        {  let t2 = b_6453.x_.get(); let t3 = (t2 + (dt_6145 * (if on_6454 { 7.5 } else { 14.0 }))); b_6453.x_.set(t3);  };
        if (b_6453.x_.get() > 172.0) {
            b_6453.on_.set(0.0);;
            {  let t4 = (24.0 + (9.0 * self.f_hs_831_1(i64f(m::floor(t_6160))))); b_6453.w_.set(t4); };
            return;
        }
        i_6455 = 0;;
        'l1: while (i_6455 < 2) {
            x_6456 = ((132.0 - b_6453.x_.get()) + ((i_6455 * 15) as f64));;
            y_6457 = (((29.0 - (b_6453.x_.get() * 0.09)) - ((i_6455 * 4) as f64)) + (1.2 * m::sin(((t_6160 * 0.8) + ((i_6455 * 2) as f64)))));;
            S_6458 = self.g_FLY_5797.getf(vg(&([0.0, 1.0, 2.0, 1.0]), (i64f(m::floor(((t_6160 * (3.1 + ((i_6455 as f64) * 0.35))) + ((i_6455 as f64) * 1.4)))) % 4)));;
            self.g_stp_5835.set(self.g_stp_5835.get() + 1);
            self.g_toneInk_5836.set(self.f_mx_832(&ik_6175, &P_6171.d[10].get(), 0.35));;
            self.g_toneA_5837.set(self.f_clamp_828_1(((dark_6182 * 0.8) + (0.5 * w_6162.get(4))), 0.0, 0.8));;
            self.f_cutOn_841();
            self.f_spr_858(&S_6458, i64f(m::round(x_6456)), i64f(m::round(y_6457)), (-1), &self.g_MAT_5800);
            self.f_cutOff_842(&ik_6175, 0.0, &low_6176, (sunV_6178 * 0.5), (-1));
            i_6455 = i_6455 + 1;
        }
    }

    fn f_swell_867_1(&self, y0_6089: f64, amp_6090: i64, L_6091: i64, sh_6092: f64, c1_6093: &Arr<f64>, c2_6094: &Arr<f64>, a_6095: f64, y1_6096: i64, sd_6097: i64) {
        let mut x_6098: i64 = 0;
        let mut y_6099: i64 = 0;
        let mut t_6100: f64 = f64::NAN;
        x_6098 = 0;;
        'l1: while (x_6098 < 128) {
            t_6100 = (y0_6089 - ((amp_6090 as f64) * ((self.f_noise_836_1((((x_6098 as f64) + sh_6092) / (L_6091 as f64)), sd_6097) + (0.35 * self.f_noise_836_1((((x_6098 as f64) + (sh_6092 * 1.4)) / ((L_6091 as f64) * 0.3)), (sd_6097 + 5)))) - 0.6)));;
            y_6099 = i64f(m::floor(t_6100));;
            'l2: while (y_6099 < y1_6096) {
                self.f_q_837((x_6098 as f64), (y_6099 as f64), &(if ((y_6099 as f64) < (t_6100 + 1.6)) { c1_6093.clone() } else { c2_6094.clone() }), (a_6095 * (if ((y_6099 as f64) < t_6100) { ((1.0 - t_6100) + (y_6099 as f64)) } else { 1.0 })));
                y_6099 = y_6099 + 1;
            }
            x_6098 = x_6098 + 1;
        }
    }

    fn f_low2_921(&self, w_6162: &Ta<f64>, P_6171: &R<S13>, snow_6177: &Arr<f64>, t_6160: f64) {
        let mut a_6577: f64 = f64::NAN;
        let mut u_6607: f64 = f64::NAN;
        let mut v_6628: Arr<f64> = <Arr<f64>>::u();
        a_6577 = w_6162.get(4);;
        if (a_6577 < 0.02) {
            return;
        }
        v_6628 = self.f_mx_832(&P_6171.d[6].get(), &snow_6177, 0.4);;
        u_6607 = (0.5 + (0.5 * m::sin((t_6160 * 0.3))));;
        self.f_swell_867_1((41.0 + (3.0 * u_6607)), 6, 38, ((t_6160 * 6.0) + 20.0), &v_6628, &P_6171.d[6].get(), ((0.5 + (0.14 * u_6607)) * a_6577), 51, 33);
        self.f_swell_867_0(56, 5, 50, ((t_6160 * 7.5) + 70.0), &v_6628, &P_6171.d[6].get(), (0.5 * a_6577), 64, 43);
    }

    fn f_reeds_919(&self, P_6171: &R<S13>, w_6162: &Ta<f64>, snow_6177: &Arr<f64>, low_6176: &Arr<f64>, wu_6166: f64, s_6144: &R<S8>, r_6163: &Ta<f64>, y_6149: &Cell<f64>, ik_6175: &Arr<f64>, sunV_6178: f64) {
        let mut L_6459: f64 = f64::NAN;
        let mut k1_6460: Arr<f64> = <Arr<f64>>::u();
        let mut k2_6461: Arr<f64> = <Arr<f64>>::u();
        let mut RD_6462: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n_6463: i64 = 0;
        let mut u_6464: f64 = f64::NAN;
        let mut b_6465: f64 = f64::NAN;
        let mut gr_6466: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6467: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6468: Arr<f64> = <Arr<f64>>::u();
        let mut W0_6469: f64 = f64::NAN;
        let mut hv_6470: f64 = f64::NAN;
        let mut cv_6471: f64 = f64::NAN;
        let mut i_6586: i64 = 0;
        let mut x_6598: f64 = f64::NAN;
        let mut m_6613: f64 = f64::NAN;
        let mut j_6616: i64 = 0;
        let mut v_6627: f64 = f64::NAN;
        let mut d_6631: f64 = f64::NAN;
        let mut x_2_9089: f64 = f64::NAN;
        let mut b_3_9091: f64 = f64::NAN;
        let mut b_4_9092: f64 = f64::NAN;
        let mut n_2_9093: i64 = 0;
        let mut j_3_9097: i64 = 0;
        let mut u_3_9099: f64 = f64::NAN;
        RD_6462 = Arr::<[f64; 3]>::of(vec![[114.0, 21.0, 1.0], [118.0, 29.0, -1.0], [122.0, 24.0, 2.0], [110.0, 14.0, -2.0], [125.0, 33.0, -2.0], [105.0, 9.0, -1.0]]);
        gr_6466 = self.f_mx_832(&self.f_mx_832(&P_6171.d[14].get(), &P_6171.d[13].get(), 0.45), &P_6171.d[6].get(), (0.25 * w_6162.get(4)));
        c2_6467 = self.f_mx_832(&self.f_mx_832(&P_6171.d[17].get(), &snow_6177, 0.55), &low_6176, (0.35 * wu_6166));
        c3_6468 = self.f_mx_832(&c2_6467, &P_6171.d[18].get(), 0.4);
        W0_6469 = m::min(1.1, s_6144.d[16].get());
        hv_6470 = (((s_6144.d[13].get() * 0.7) + (s_6144.d[14].get() * 0.4)) + (0.35 * r_6163.get(6)));
        cv_6471 = s_6144.d[13].get();
        x_6598 = 96.0;;
        'l1: while (x_6598 < 128.0) {
            b_6465 = ((63.4 - (4.6 * self.f_sm_830_1(x_6598, 96, 124))) - ((if (self.f_hl_847_0(((i64f(m::floor((x_6598 / 3.0))) as f64) * 1.3)) < 0.4) { 1 } else { 0 }) as f64));;
            y_6149.set((i64f(m::round(b_6465)) as f64));;
            'l2: while (y_6149.get() < 64.0) {
                self.f_q_837(x_6598, y_6149.get(), &(if (y_6149.get() < (b_6465 + 0.8)) { self.f_mx_832(&gr_6466, &snow_6177, m::max(m::max(cv_6471, (0.7 * s_6144.d[14].get())), 0.12)) } else { self.f_mx_832(&self.f_mx_832(&gr_6466, &ik_6175, 0.18), &snow_6177, (cv_6471 * 0.8)) }), f64::NAN);
                y_6149.set(y_6149.get() + 1.0);
            }
            x_6598 = x_6598 + 1.0;
        }
        k1_6460 = self.f_mx_832(&gr_6466, &ik_6175, 0.28);;
        k2_6461 = self.f_mx_832(&self.f_mx_832(&gr_6466, &P_6171.d[6].get(), 0.22), &low_6176, (0.3 * sunV_6178));;
        n_6463 = 0;;
        'l3: while (n_6463 < 13) {
            L_6459 = (9.0 + (9.0 * self.f_hl_847_0(((n_6463 as f64) * 3.3))));;
            d_6631 = (((((n_6463 * 5) % 13) as f64) / 6.0) - 1.1);;
            b_3_9091 = (((d_6631 * 5.0) + (W0_6469 * 7.0)) + (m::sin((s_6144.d[21].get() - ((n_6463 as f64) * 0.5))) * (0.4 + (1.8 * W0_6469))));;
            j_6616 = 0;;
            'l4: while ((j_6616 as f64) < L_6459) {
                u_6464 = ((j_6616 as f64) / L_6459);;
                x_6598 = ((102.0 + ((n_6463 as f64) * 2.1)) + ((b_3_9091 * u_6464) * u_6464));;
                y_6149.set((((62 - j_6616) as f64) + ((((m::abs(b_3_9091) * 0.4) + (hv_6470 * 4.0)) * u_6464) * u_6464)));;
                self.f_q_837((i64f(m::round(x_6598)) as f64), (i64f(m::round(y_6149.get())) as f64), &(if ((n_6463 % 3) == 1) { k2_6461.clone() } else { (if ((n_6463 % 3) != 0) { gr_6466.clone() } else { k1_6460.clone() }) }), f64::NAN);
                if (u_6464 < 0.45) {
                    self.f_q_837(((i64f(m::round(x_6598)) + 1) as f64), (i64f(m::round(y_6149.get())) as f64), &(if ((n_6463 % 3) == 1) { gr_6466.clone() } else { k1_6460.clone() }), f64::NAN);
                }
                j_6616 = j_6616 + 1;
            }
            if ((cv_6471 > 0.5) && ((n_6463 % 2) != 0)) {
                self.f_bar_838_4((x_6598 - 1.0), y_6149.get(), 2, 1, &snow_6177, f64::NAN);
            }
            n_6463 = n_6463 + 1;
        }
        n_2_9093 = 0;;
        'l5: while (n_2_9093 < 5) {
            b_4_9092 = ((((1.5 + (RD_6462.at(n_2_9093)[2] * 0.4)) + (W0_6469 * 6.0)) + (m::sin((s_6144.d[21].get() - ((n_2_9093 as f64) * 0.6))) * (0.5 + (2.2 * W0_6469)))) + (hv_6470 * 5.0));;
            if (RD_6462.at(n_2_9093)[0] > 120.0) {
                b_4_9092 = (b_4_9092 * 0.4);;
            }
            j_3_9097 = 0;;
            'l6: while ((j_3_9097 as f64) <= RD_6462.at(n_2_9093)[1]) {
                u_3_9099 = ((j_3_9097 as f64) / RD_6462.at(n_2_9093)[1]);;
                x_2_9089 = ((RD_6462.at(n_2_9093)[0] - 5.0) + ((b_4_9092 * u_3_9099) * u_3_9099));;
                y_6149.set((((61 - j_3_9097) as f64) + (((hv_6470 * 4.0) * u_3_9099) * u_3_9099)));;
                if (u_3_9099 < 0.66) {
                    self.f_q_837((i64f(m::round(x_2_9089)) as f64), (i64f(m::round(y_6149.get())) as f64), &(if ((n_2_9093 % 2) != 0) { gr_6466.clone() } else { k2_6461.clone() }), f64::NAN);
                } else {
                    v_6627 = ((u_3_9099 - 0.66) / 0.34);;
                    m_6613 = (if (v_6627 < 0.5) { (1.0 + (v_6627 * 4.0)) } else { ((3.4 * (1.0 - v_6627)) + 0.8) });;
                    x_2_9089 = (x_2_9089 + ((v_6627 * v_6627) * (2.0 + (3.0 * W0_6469))));;
                    y_6149.set((y_6149.get() + ((v_6627 * v_6627) * 3.0)));;
                    i_6586 = 0;;
                    'l7: while ((i_6586 as f64) < m_6613) {
                        self.f_q_837(((i64f(m::round(x_2_9089)) + i_6586) as f64), (i64f(m::round(y_6149.get())) as f64), &(if ((i_6586 as f64) > (m_6613 * 0.55)) { c3_6468.clone() } else { (if ((cv_6471 > 0.5) || (s_6144.d[14].get() > 0.7)) { snow_6177.clone() } else { c2_6467.clone() }) }), f64::NAN);
                        i_6586 = i_6586 + 1;
                    }
                }
                j_3_9097 = j_3_9097 + 1;
            }
            n_2_9093 = n_2_9093 + 1;
        }
    }

    fn f_glo_843_1(&self, cx_5927: f64, cy_5928: f64, r_5929: f64, c_5930: &Arr<f64>, a_5931: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5932: Ta<f32> = <Ta<f32>>::u();
        let mut n_5933: f64 = f64::NAN;
        let mut x_5934: f64 = f64::NAN;
        let mut y_5935: f64 = f64::NAN;
        let mut d_5936: f64 = f64::NAN;
        let mut i_5937: f64 = f64::NAN;
        let mut cx_2_8828: i64 = 0;
        let mut cy_2_8829: i64 = 0;
        let mut y_3_8831: f64 = f64::NAN;
        let mut x_3_8833: f64 = f64::NAN;
        let mut d_3_8835: f64 = f64::NAN;
        cx_2_8828 = i64f(m::round(cx_5927));;
        cy_2_8829 = i64f(m::round(cy_5928));;
        g_5932 = self.g_GM_5792.get(r_5929);
        n_5933 = ((2.0 * r_5929) + 1.0);
        if (a_5931 <= 0.01) {
            return;
        }
        if !g_5932.clone().some() {
            g_5932 = { let t0 = r_5929; let t1 = Ta::<f32>::new((n_5933 * n_5933)); self.g_GM_5792.set(t0, t1.clone()); t1 };;
            y_5935 = (-r_5929);;
            'l1: while (y_5935 <= r_5929) {
                x_5934 = (-r_5929);;
                'l2: while (x_5934 <= r_5929) {
                    d_5936 = m::max(0.0, (1.0 - (m::sqrt(((x_5934 * x_5934) + (y_5935 * y_5935))) / r_5929)));;
                    g_5932.setf(((((y_5935 + r_5929) * n_5933) + x_5934) + r_5929), ((d_5936 * d_5936) * (1.6 - (0.6 * d_5936))));;
                    x_5934 = x_5934 + 1.0;
                }
                y_5935 = y_5935 + 1.0;
            }
        }
        y_3_8831 = m::max(0.0, ((cy_2_8829 as f64) - r_5929));;
        'l3: while (y_3_8831 <= m::min(((64 - 1) as f64), ((cy_2_8829 as f64) + r_5929))) {
            x_3_8833 = m::max(0.0, ((cx_2_8828 as f64) - r_5929));;
            'l4: while (x_3_8833 <= m::min(((128 - 1) as f64), ((cx_2_8828 as f64) + r_5929))) {
                'c4: {
                    d_3_8835 = (g_5932.getf(((((((y_3_8831 - (cy_2_8829 as f64)) + r_5929) * n_5933) + x_3_8833) - (cx_2_8828 as f64)) + r_5929)) * a_5931);;
                    if !tr(d_3_8835) {
                        break 'c4;
                    }
                    i_5937 = (((y_3_8831 * 128.0) + x_3_8833) * 3.0);;
                    { let t2 = i_5937; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_5930.get(0) * d_3_8835) * (1.0 - ((l_g_fb_5.getif(i_5937) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_5937 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_5930.get(1) * d_3_8835) * (1.0 - ((l_g_fb_5.getif((i_5937 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_5937 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_5930.get(2) * d_3_8835) * (1.0 - ((l_g_fb_5.getif((i_5937 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8833 = x_3_8833 + 1.0;
            }
            y_3_8831 = y_3_8831 + 1.0;
        }
    }

    fn f_live_923(&self, id_6478: Sym, qn_6479: f64, s_6144: &R<S8>) -> bool {
        return ((qn_6479 > 0.01) || (s_6144.LV_.r().get((id_6478.0 as f64)) >= (s_6144.d[31].get() - 1.0)));
    }

    fn f_drops_922(&self, id_6472: Sym, i_6473: i64, lap_6474: i64, qn_6475: f64, s_6144: &R<S8>) -> f64 {
        let mut a_6476: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_6477: Arr<f64> = <Arr<f64>>::u();
        a_6476 = { let t0 = s_6144.DF_.r().get((id_6472.0 as f64)); if t0.some() { t0 } else { { let t1 = s_6144.DF_.get(); let t2 = id_6472; let t3 = Arr::<Arr<f64>>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };
        e_6477 = a_6476.get(i_6473);
        if !e_6477.clone().some() {
            e_6477 = { let t4 = i_6473; let t5 = Arr::<f64>::of(vec![(lap_6474 as f64), ({ let t6 = (s_6144.d[2].get() > 50.0); if t6 { (self.f_hs_831_0((((i_6473 as f64) * 5.3) + 2.0)) < qn_6475) } else { t6 } } as i64 as f64)]); a_6476.set(t4, t5.clone()); t5 };;
        } else {
            if (e_6477.get(0) != (lap_6474 as f64)) {
                e_6477.set(0, (lap_6474 as f64));;
                {  let t7 = ((self.f_hs_831_0(((((i_6473 as f64) * 5.3) + 2.0) + ((lap_6474 as f64) * 0.7))) < qn_6475) as i64 as f64); e_6477.set(1, t7); };
            }
        }
        if tr(e_6477.get(1)) {
            s_6144.LV_.r().set((id_6472.0 as f64), s_6144.d[31].get());;
        }
        return e_6477.get(1);
    }

    fn f_fRain_925(&self, pale_6482: &Arr<f64>, dk_6483: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6484: i64 = 0;
        let mut j_6485: i64 = 0;
        let mut v_6486: i64 = 0;
        let mut u_6487: f64 = f64::NAN;
        let mut l_6488: i64 = 0;
        let mut x_6489: i64 = 0;
        let mut y_6490: i64 = 0;
        i_6484 = 0;;
        'l1: while (i_6484 < 80) {
            'c1: {
                v_6486 = (if ((i_6484 % 2) != 0) { 70 } else { 58 });;
                u_6487 = (((t_6160 * (v_6486 as f64)) / 86.0) + (((i_6484 as f64) * 0.618034) % 1.0));;
                l_6488 = i64f(m::floor(u_6487));;
                if !tr(self.f_drops_922(Sym(133), i_6484, l_6488, r_6163.get(5), &s_6144)) {
                    break 'c1;
                }
                y_6490 = (i64f(m::floor(((u_6487 - (l_6488 as f64)) * 86.0))) - 14);;
                x_6489 = i64f(m::floor((((self.f_hs_831_0((((i_6484 as f64) * 1.9) + ((l_6488 as f64) * 3.7))) * 150.0) - 22.0) + (((y_6490 + 14) as f64) * 0.26))));;
                if (y_6490 > (60 - ((i_6484 * 7) % 15))) {
                    break 'c1;
                }
                j_6485 = 0;;
                'l2: while (j_6485 < 8) {
                    self.f_q_837(((x_6489 + i64f(m::floor(((j_6485 as f64) * 0.26)))) as f64), ((y_6490 + j_6485) as f64), &(if ((i_6484 % 2) != 0) { pale_6482.clone() } else { dk_6483.clone() }), (if ((i_6484 % 2) != 0) { 0.55 } else { 0.42 }));
                    j_6485 = j_6485 + 1;
                }
            }
            i_6484 = i_6484 + 1;
        }
    }

    fn f_fPour_926(&self, pale_6491: &Arr<f64>, dk_6492: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6493: i64 = 0;
        let mut j_6494: i64 = 0;
        let mut v_6495: i64 = 0;
        let mut u_6496: f64 = f64::NAN;
        let mut l_6497: i64 = 0;
        let mut x_6498: i64 = 0;
        let mut y_6499: i64 = 0;
        i_6493 = 0;;
        'l1: while (i_6493 < 118) {
            'c1: {
                v_6495 = (if ((i_6493 % 3) != 0) { 104 } else { 84 });;
                u_6496 = (((t_6160 * (v_6495 as f64)) / 90.0) + (((i_6493 as f64) * 0.618034) % 1.0));;
                l_6497 = i64f(m::floor(u_6496));;
                if !tr(self.f_drops_922(Sym(163), i_6493, l_6497, r_6163.get(6), &s_6144)) {
                    break 'c1;
                }
                y_6499 = (i64f(m::floor(((u_6496 - (l_6497 as f64)) * 90.0))) - 14);;
                x_6498 = i64f(m::floor((self.f_hs_831_0((((i_6493 as f64) * 1.9) + ((l_6497 as f64) * 3.7))) * 128.0)));;
                j_6494 = 0;;
                'l2: while (j_6494 < (if ((i_6493 % 3) != 0) { 12 } else { 8 })) {
                    if ((y_6499 + j_6494) < (62 - ((i_6493 * 5) % 16))) {
                        self.f_q_837((x_6498 as f64), ((y_6499 + j_6494) as f64), &(if ((i_6493 % 3) != 0) { pale_6491.clone() } else { dk_6492.clone() }), (if ((i_6493 % 3) != 0) { 0.46 } else { 0.3 }));
                    }
                    j_6494 = j_6494 + 1;
                }
            }
            i_6493 = i_6493 + 1;
        }
    }

    fn f_fGale_927(&self, pale_6500: &Arr<f64>, dk_6501: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6502: i64 = 0;
        let mut j_6503: i64 = 0;
        let mut v_6504: i64 = 0;
        let mut u_6505: f64 = f64::NAN;
        let mut l_6506: i64 = 0;
        let mut x_6507: i64 = 0;
        let mut y_6508: i64 = 0;
        i_6502 = 0;;
        'l1: while (i_6502 < 100) {
            'c1: {
                v_6504 = (if ((i_6502 % 3) != 0) { 92 } else { 76 });;
                u_6505 = (((t_6160 * (v_6504 as f64)) / 88.0) + (((i_6502 as f64) * 0.618034) % 1.0));;
                l_6506 = i64f(m::floor(u_6505));;
                if !tr(self.f_drops_922(Sym(164), i_6502, l_6506, r_6163.get(11), &s_6144)) {
                    break 'c1;
                }
                y_6508 = (i64f(m::floor(((u_6505 - (l_6506 as f64)) * 88.0))) - 14);;
                x_6507 = i64f(m::floor((((self.f_hs_831_0((((i_6502 as f64) * 1.9) + ((l_6506 as f64) * 3.7))) * 210.0) - 82.0) + ((y_6508 + 14) as f64))));;
                if (y_6508 > (60 - ((i_6502 * 7) % 14))) {
                    break 'c1;
                }
                j_6503 = 0;;
                'l2: while (j_6503 < 8) {
                    self.f_q_837(((x_6507 + j_6503) as f64), ((y_6508 + j_6503) as f64), &(if ((i_6502 % 3) != 0) { pale_6500.clone() } else { dk_6501.clone() }), (if ((i_6502 % 3) != 0) { 0.5 } else { 0.4 }));
                    j_6503 = j_6503 + 1;
                }
            }
            i_6502 = i_6502 + 1;
        }
    }

    fn f_fHail_928(&self, pale_6509: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6510: i64 = 0;
        let mut u_6511: f64 = f64::NAN;
        let mut l_6512: i64 = 0;
        let mut x_6513: f64 = f64::NAN;
        let mut y_6514: f64 = f64::NAN;
        let mut v_6515: f64 = f64::NAN;
        let mut a_6516: f64 = f64::NAN;
        let mut u_2_9121: f64 = f64::NAN;
        i_6510 = 0;;
        'l1: while (i_6510 < 48) {
            'c1: {
                u_6511 = ((t_6160 * (0.95 + (((i_6510 % 5) as f64) * 0.06))) + (((i_6510 as f64) * 0.618034) % 1.0));;
                l_6512 = i64f(m::floor(u_6511));;
                if !tr(self.f_drops_922(Sym(165), i_6510, l_6512, r_6163.get(7), &s_6144)) {
                    break 'c1;
                }
                u_6511 = (u_6511 - (l_6512 as f64));;
                x_6513 = ((self.f_hs_831_0((((i_6510 as f64) * 1.9) + ((l_6512 as f64) * 3.7))) * 134.0) - 6.0);;
                a_6516 = self.f_hs_831_0((((i_6510 as f64) * 2.3) + (l_6512 as f64)));;
                v_6515 = 0.62;;
                y_6514 = (if ((x_6513 > 3.0) && (x_6513 < 21.0)) { 28.0 } else { (if ((x_6513 > 24.0) && (x_6513 < 40.0)) { 32.0 } else { (if (x_6513 < 48.0) { 43.0 } else { (46.0 + (a_6516 * 15.0)) }) }) });;
                if (u_6511 < v_6515) {
                    self.f_bar_838_4((x_6513 + ((5.0 * u_6511) / v_6515)), (-4.0 + (((y_6514 + 3.0) * u_6511) / v_6515)), 2, 2, &pale_6509, f64::NAN);
                } else {
                    if (x_6513 < 48.0) {
                        u_2_9121 = ((u_6511 - v_6515) / (1.0 - v_6515));;
                        self.f_bar_838_4(((x_6513 + 5.0) + (((a_6516 - 0.4) * 9.0) * u_2_9121)), ((y_6514 - 1.0) - (((20.0 * u_2_9121) * (1.0 - u_2_9121)) * (0.6 + (0.6 * a_6516)))), 2, 2, &pale_6509, f64::NAN);
                    }
                }
            }
            i_6510 = i_6510 + 1;
        }
    }

    fn f_fSleet_929(&self, pale_6518: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6519: i64 = 0;
        let mut j_6520: i64 = 0;
        let mut v_6521: i64 = 0;
        let mut u_6522: f64 = f64::NAN;
        let mut l_6523: i64 = 0;
        let mut x_6524: i64 = 0;
        let mut y_6525: i64 = 0;
        i_6519 = 0;;
        'l1: while (i_6519 < 74) {
            'c1: {
                v_6521 = (if ((i_6519 % 2) != 0) { 40 } else { 54 });;
                u_6522 = (((t_6160 * (v_6521 as f64)) / 84.0) + (((i_6519 as f64) * 0.618034) % 1.0));;
                l_6523 = i64f(m::floor(u_6522));;
                if !tr(self.f_drops_922(Sym(166), i_6519, l_6523, r_6163.get(8), &s_6144)) {
                    break 'c1;
                }
                y_6525 = (i64f(m::floor(((u_6522 - (l_6523 as f64)) * 84.0))) - 10);;
                x_6524 = i64f(m::floor((((self.f_hs_831_0((((i_6519 as f64) * 1.9) + ((l_6523 as f64) * 3.7))) * 160.0) - 32.0) + (((y_6525 + 10) as f64) * 0.4))));;
                if (y_6525 > (60 - ((i_6519 * 7) % 15))) {
                    break 'c1;
                }
                if ((i_6519 % 2) != 0) {
                    self.f_q_837((x_6524 as f64), (y_6525 as f64), &pale_6518, 0.9);
                    self.f_q_837(((x_6524 + 1) as f64), (y_6525 as f64), &pale_6518, 0.9);
                    self.f_q_837(((x_6524 + 1) as f64), ((y_6525 + 1) as f64), &pale_6518, 0.7);
                } else {
                    j_6520 = 0;;
                    'l2: while (j_6520 < 4) {
                        self.f_q_837(((x_6524 + i64f(m::floor(((j_6520 as f64) * 0.5)))) as f64), ((y_6525 + j_6520) as f64), &pale_6518, 0.55);
                        j_6520 = j_6520 + 1;
                    }
                }
            }
            i_6519 = i_6519 + 1;
        }
    }

    fn f_fSnow_930(&self, pale_6526: &Arr<f64>, t_6160: f64, s_6144: &R<S8>, r_6163: &Ta<f64>) {
        let mut i_6527: i64 = 0;
        let mut v_6528: i64 = 0;
        let mut u_6529: f64 = f64::NAN;
        let mut l_6530: i64 = 0;
        let mut x_6531: f64 = f64::NAN;
        let mut y_6532: f64 = f64::NAN;
        i_6527 = 0;;
        'l1: while (i_6527 < 76) {
            'c1: {
                v_6528 = (7 + (i_6527 % 6));;
                u_6529 = (((t_6160 * (v_6528 as f64)) / 74.0) + (((i_6527 as f64) * 0.7549) % 1.0));;
                l_6530 = i64f(m::floor(u_6529));;
                if !tr(self.f_drops_922(Sym(135), i_6527, l_6530, r_6163.get(9), &s_6144)) {
                    break 'c1;
                }
                y_6532 = (((u_6529 - (l_6530 as f64)) * 74.0) - 4.0);;
                x_6531 = ((((self.f_hs_831_0((((i_6527 as f64) * 1.9) + ((l_6530 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((t_6160 * 0.7) + (i_6527 as f64))) * 2.4)) + (y_6532 * 0.06));;
                if (y_6532 > ((61 - ((i_6527 * 7) % 15)) as f64)) {
                    break 'c1;
                }
                if ((i_6527 % 5) < 2) {
                    self.f_bar_838_4(x_6531, y_6532, 2, 2, &pale_6526, f64::NAN);
                } else {
                    self.f_q_837(x_6531, y_6532, &pale_6526, 0.95);
                }
            }
            i_6527 = i_6527 + 1;
        }
    }

    fn f_fall_924(&self, snow_6177: &Arr<f64>, wd_6165: f64, ik_6175: &Arr<f64>, P_6171: &R<S13>, s_6144: &R<S8>, r_6163: &Ta<f64>, t_6160: f64) {
        let mut pale_6480: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6481: Arr<f64> = <Arr<f64>>::u();
        pale_6480 = self.f_mx_832(&snow_6177, &self.g_WHITE_5803, (0.4 * wd_6165));
        dk_6481 = self.f_mx_832(&ik_6175, &P_6171.d[3].get(), 0.4);
        if self.f_live_923(Sym(133), r_6163.get(5), &s_6144) {
            self.f_fRain_925(&pale_6480, &dk_6481, t_6160, &s_6144, &r_6163);
        }
        if self.f_live_923(Sym(163), r_6163.get(6), &s_6144) {
            self.f_fPour_926(&pale_6480, &dk_6481, t_6160, &s_6144, &r_6163);
        }
        if self.f_live_923(Sym(164), r_6163.get(11), &s_6144) {
            self.f_fGale_927(&pale_6480, &dk_6481, t_6160, &s_6144, &r_6163);
        }
        if self.f_live_923(Sym(165), r_6163.get(7), &s_6144) {
            self.f_fHail_928(&pale_6480, t_6160, &s_6144, &r_6163);
        }
        if self.f_live_923(Sym(166), r_6163.get(8), &s_6144) {
            self.f_fSleet_929(&pale_6480, t_6160, &s_6144, &r_6163);
        }
        if self.f_live_923(Sym(135), r_6163.get(9), &s_6144) {
            self.f_fSnow_930(&pale_6480, t_6160, &s_6144, &r_6163);
        }
    }

    fn f_front_920(&self, GL_6184: &Arr<R<S14>>, snow_6177: &Arr<f64>, wd_6165: f64, ik_6175: &Arr<f64>, P_6171: &R<S13>, s_6144: &R<S8>, r_6163: &Ta<f64>, t_6160: f64) {
        let mut i_6587: i64 = 0;
        i_6587 = 0;;
        'l1: while (i_6587 < GL_6184.len()) {
            self.f_glo_843_1(GL_6184.at(i_6587)._0_.get(), GL_6184.at(i_6587)._1_.get(), GL_6184.at(i_6587)._2_.get(), &GL_6184.at(i_6587)._3_.get(), GL_6184.at(i_6587)._4_.get());
            i_6587 = i_6587 + 1;
        }
        self.f_fall_924(&snow_6177, wd_6165, &ik_6175, &P_6171, &s_6144, &r_6163, t_6160);
    }

    fn f_anon_873(&self, c_6141: &R<S9>, o_6142: &R<S0>) {
        let mut k_6143: R<S12> = <R<S12>>::u();
        let mut s_6144: R<S8> = <R<S8>>::u();
        let mut dt_6145: f64 = f64::NAN;
        let mut i_6146: i64 = 0;
        let mut j_6147: i64 = 0;
        let y_6149 = Cell::new(f64::NAN);
        let mut a_6150: f64 = f64::NAN;
        let mut u_6151: [f64; 3] = <[f64; 3]>::u();
        let mut h_6156: i64 = 0;
        let mut pg_6157: f64 = f64::NAN;
        let mut T3_6158: i64 = 0;
        let mut t_6160: f64 = f64::NAN;
        let mut w_6162: Ta<f64> = <Ta<f64>>::u();
        let mut r_6163: Ta<f64> = <Ta<f64>>::u();
        let mut hw_6164: Ta<f64> = <Ta<f64>>::u();
        let mut wd_6165: f64 = f64::NAN;
        let mut wu_6166: f64 = f64::NAN;
        let mut wn_6167: f64 = f64::NAN;
        let mut P_6171: R<S13> = <R<S13>>::u();
        let mut c0_6172: f64 = f64::NAN;
        let mut c1_6173: f64 = f64::NAN;
        let mut c2_6174: f64 = f64::NAN;
        let mut ik_6175: Arr<f64> = <Arr<f64>>::u();
        let mut low_6176: Arr<f64> = <Arr<f64>>::u();
        let mut snow_6177: Arr<f64> = <Arr<f64>>::u();
        let mut sunV_6178: f64 = f64::NAN;
        let mut moonV_6179: f64 = f64::NAN;
        let mut sunD_6180: f64 = f64::NAN;
        let mut moonD_6181: f64 = f64::NAN;
        let mut dark_6182: f64 = f64::NAN;
        let mut bg_6183: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut GL_6184: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut AR_6185: Arr<f64> = <Arr<f64>>::u();
        let mut AK_6186: [f64; 4] = <[f64; 4]>::u();
        let mut sf_6187: R<S15> = <R<S15>>::u();
        let mut edge_6188: f64 = f64::NAN;
        let mut wl_6189: f64 = f64::NAN;
        let mut i_2_8911: i64 = 0;
        let mut i_3_8912: i64 = 0;
        let mut i_4_8913: i64 = 0;
        let mut j_2_8914: i64 = 0;
        k_6143 = self.f_wk_88(&c_6141, &o_6142);
        s_6144 = c_6141.st_.r().rpk_.get();
        dt_6145 = k_6143.dt_.get();
        pg_6157 = self.g_WXN_5804.dg(o_6142.page_.get());
        if pg_6157.is_nan() {
            pg_6157 = ((if (o_6142.wx_.get() == Sym(134)) { 11 } else { (if (o_6142.wx_.get() == Sym(133)) { 5 } else { (if (o_6142.wx_.get() == Sym(135)) { 9 } else { (if (o_6142.wind_.get() >= ((if (s_6144.clone().some() && (s_6144.d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_6142.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64);;
        }
        T3_6158 = (if (o_6142.tod_.get() == Sym(132)) { 2 } else { (if (o_6142.tod_.get() == Sym(131)) { 1 } else { 0 }) });
        if !s_6144.clone().some() {
            s_6144 = { let t0 = c_6141.st_.get(); let t1 = { let t2: Ta<f64> = self.f_one_874(pg_6157); let t3: Ta<f64> = self.f_one_874(pg_6157); let t4: Ta<f64> = (Ta::<f64>::new(12.0)).fill(-1.0, f64::NAN, f64::NAN); let t5: Ta<f64> = self.f_one_874(pg_6157); let t6: Ta<f64> = Ta::<f64>::new(3.0); let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: Ta<f64> = Ta::<f64>::new(3.0); let t9: f64 = pg_6157; let t10: f64 = (T3_6158 as f64); let t11: f64 = (99.0 + 1e-9); let t12: f64 = (99.0 + 1e-9); let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 0.0; let t16: f64 = 1e-9; let t17: f64 = (((if (T3_6158 == 1) { 22 } else { 50 }) as f64) + 1e-9); let t18: f64 = (((if (T3_6158 == 2) { 13 } else { (-14) }) as f64) + 1e-9); let t19: f64 = (if ((T3_6158 != 0) || ((((pg_6157 > 4.0) && (pg_6157 != 7.0)) && (pg_6157 != 9.0)) && (pg_6157 != 10.0))) { 1.0 } else { 1e-9 }); let t20: f64 = (self.g_WET_5808.getf(pg_6157) + 1e-9); let t21: f64 = (self.g_SNL_5809.getf(pg_6157) + 1e-9); let t22: f64 = (if (pg_6157 == 9.0) { 1.0 } else { 1e-9 }); let t23: f64 = (if (pg_6157 == 8.0) { 1.0 } else { 1e-9 }); let t24: f64 = (if (pg_6157 == 7.0) { 0.9 } else { 1e-9 }); let t25: f64 = (self.g_WND_5810.getf(pg_6157) + 1e-9); let t26: f64 = (self.g_ROU_5812.getf(pg_6157) + 1e-9); let t27: f64 = (self.g_MIR_5811.getf(pg_6157) + 1e-9); let t28: f64 = 1e-9; let t29: f64 = 1e-9; let t30: f64 = 1e-9; let t31: f64 = 1e-9; let t32: f64 = 1e-9; let t33: f64 = 1e-9; let t34: f64 = (40.0 + 1e-9); let t35: f64 = 0.0; let t36: f64 = (2.0 + 1e-9); let t37: f64 = (9.0 + 1e-9); let t38: f64 = 0.0; let t39: f64 = 1e-9; let t40: f64 = 0.0; let t41: R<S20> = R::new(S20 { on_: Cell::new(0.0), x_: Cell::new((-20.0 + 1e-9)), w_: Cell::new((7.0 + 1e-9)) }); let t42: NMap<Arr<Arr<f64>>> = <NMap<Arr<Arr<f64>>>>::of(); let t43: NMap<f64> = <NMap<f64>>::of(); R::new(S8 { d: [Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40)], x: Default::default(), v_: JC::new(t2), r_: JC::new(t3), sg_: JC::new(t4), mv_: JC::new(t5), hv_: JC::new(t6), w_: JC::new(t7), hw_: JC::new(t8), B_: JC::new(t41), DF_: JC::new(t42), LV_: JC::new(t43), sfr_: JC::new(<R<S15>>::u()) }) }; t0.rpk_.set(t1.clone()); t1 };;
            s_6144.hv_.r().seti(T3_6158, 1);;
        }
        {  let t44 = s_6144.d[4].get(); let t45 = (t44 + dt_6145); s_6144.d[4].set(t45);  };
        {  let t46 = s_6144.d[31].get(); let n_ = t46 + 1.0; s_6144.d[31].set(n_);  };
        t_6160 = s_6144.d[4].get();
        if !same(s_6144.d[0].get(), pg_6157) {
            s_6144.d[6].set(((if (((s_6144.d[0].get() >= 5.0) && (s_6144.d[0].get() <= 8.0)) && (pg_6157 < 2.0)) { 1 } else { (if (tr(s_6144.d[6].get()) && (pg_6157 < 2.0)) { 1 } else { 0 }) }) as f64));;
            s_6144.d[2].set(0.0);;
            s_6144.d[5].set(0.0);;
        }
        if (!same(s_6144.d[0].get(), pg_6157) || (s_6144.d[1].get() != (T3_6158 as f64))) {
            s_6144.d[3].set(0.0);;
        }
        {  let t47 = s_6144.d[2].get(); let t48 = (t47 + dt_6145); s_6144.d[2].set(t48);  };
        {  let t49 = s_6144.d[3].get(); let t50 = (t49 + dt_6145); s_6144.d[3].set(t50);  };
        {  let t51 = s_6144.d[5].get(); let t52 = (t51 + dt_6145); s_6144.d[5].set(t52);  };
        s_6144.d[0].set(pg_6157);;
        s_6144.d[1].set((T3_6158 as f64));;
        i_6146 = 0;;
        'l1: while (i_6146 < 12) {
            { let t53 = s_6144.v_.get(); let t54 = i_6146; let t55 = t53.get(t54); let t56 = (t55 + ((((if ((i_6146 as f64) == pg_6157) { 1 } else { 0 }) as f64) - s_6144.v_.r().get(i_6146)) * (1.0 - m::exp(((-dt_6145) * 0.27))))); t53.set(t54, t56);  };
            { let t57 = s_6144.mv_.get(); let t58 = i_6146; let t59 = self.f_clamp_828_0((s_6144.mv_.r().get(i_6146) + ((if ((i_6146 as f64) == pg_6157) { dt_6145 } else { (-dt_6145) }) / 9.0)), 0, 1); t57.set(t58, t59); };
            { let t60 = s_6144.r_.get(); let t61 = i_6146; let t62 = self.f_clamp_828_0((s_6144.r_.r().get(i_6146) + (if ((i_6146 as f64) == pg_6157) { (if (s_6144.d[2].get() > 3.0) { (dt_6145 / 8.0) } else { 0.0 }) } else { ((-dt_6145) / 8.0) })), 0, 1); t60.set(t61, t62); };
            i_6146 = i_6146 + 1;
        }
        w_6162 = self.f_share_875(&s_6144.v_.get(), &s_6144.w_.get());
        r_6163 = s_6144.r_.get();
        i_2_8911 = 0;;
        'l2: while (i_2_8911 < 3) {
            { let t63 = s_6144.hv_.get(); let t64 = i_2_8911; let t65 = self.f_clamp_828_0((s_6144.hv_.r().get(i_2_8911) + ((if (i_2_8911 == T3_6158) { dt_6145 } else { (-dt_6145) }) / 10.0)), 0, 1); t63.set(t64, t65); };
            i_2_8911 = i_2_8911 + 1;
        }
        hw_6164 = self.f_share_875(&s_6144.hv_.get(), &s_6144.hw_.get());
        wd_6165 = hw_6164.get(0);
        wu_6166 = hw_6164.get(1);
        wn_6167 = hw_6164.get(2);
        P_6171 = R::new(S13 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() });
        j_6147 = 0;;
        'l3: while (j_6147 < self.g_PN_5805.len()) {
            c0_6172 = 1e-7;;
            c1_6173 = 1e-7;;
            c2_6174 = 1e-7;;
            h_6156 = 0;;
            'l4: while (h_6156 < 3) {
                if (hw_6164.get(h_6156) > 0.0) {
                    i_3_8912 = 0;;
                    'l5: while (i_3_8912 < 12) {
                        if (w_6162.get(i_3_8912) > 0.0) {
                            a_6150 = (hw_6164.get(h_6156) * w_6162.get(i_3_8912));;
                            u_6151 = self.g_PAL_5806.at(h_6156).at(i_3_8912).get(j_6147);;
                            c0_6172 = (c0_6172 + (u_6151[0] * a_6150));;
                            c1_6173 = (c1_6173 + (u_6151[1] * a_6150));;
                            c2_6174 = (c2_6174 + (u_6151[2] * a_6150));;
                        }
                        i_3_8912 = i_3_8912 + 1;
                    }
                }
                h_6156 = h_6156 + 1;
            }
            P_6171.ds(self.g_PN_5805.get(j_6147), Arr::<f64>::of(vec![c0_6172, c1_6173, c2_6174]));;
            j_6147 = j_6147 + 1;
        }
        ik_6175 = P_6171.d[0].get();
        low_6176 = P_6171.d[1].get();
        snow_6177 = P_6171.d[2].get();
        sunV_6178 = (wu_6166 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.15, 0.6, 0.0, 0.0, 1.0, 0.0, 0.55, 0.6, 0.25]), &w_6162));
        moonV_6179 = (wn_6167 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.6, 0.0, 0.0, 1.0, 0.0, 0.4, 0.5, 0.0]), &w_6162));
        sunD_6180 = (wu_6166 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.6, 0.0, 0.0, 1.0, 0.0, 0.0, 0.6, 0.0]), &w_6162));
        moonD_6181 = (wn_6167 * self.f_by_876(&Arr::<f64>::of(vec![1.0, 0.95, 0.95, 0.0, 0.6, 0.0, 0.0, 1.0, 0.0, 0.0, 0.5, 0.0]), &w_6162));
        dark_6182 = ((wu_6166 * self.f_by_876(&Arr::<f64>::of(vec![0.3, 0.26, 0.32, 0.26, 0.2, 0.26, 0.28, 0.28, 0.26, 0.2, 0.36, 0.34]), &w_6162)) + (wn_6167 * self.f_by_876(&Arr::<f64>::of(vec![0.3, 0.3, 0.32, 0.34, 0.3, 0.3, 0.32, 0.24, 0.32, 0.24, 0.36, 0.36]), &w_6162)));
        let _ = self.f_go_877(Sym(138), self.g_WET_5808.getf(pg_6157), (if (s_6144.d[2].get() > 5.0) { 0.09 } else { 0.0 }), &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(139), self.g_SNL_5809.getf(pg_6157), (if (s_6144.d[2].get() > 4.0) { 0.085 } else { 0.0 }), &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(140), ((if (pg_6157 == 9.0) { 1 } else { 0 }) as f64), (if (s_6144.d[2].get() > 5.0) { 0.09 } else { 0.0 }), &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(141), ((if (pg_6157 == 8.0) { 1 } else { 0 }) as f64), (if (s_6144.d[2].get() > 5.0) { 0.09 } else { 0.0 }), &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(142), ((if (pg_6157 == 7.0) { 1 } else { 0 }) as f64), (if (s_6144.d[2].get() > 5.0) { 0.09 } else { 0.0 }), &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(89), self.g_WND_5810.getf(pg_6157), 0.09, &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(143), self.g_ROU_5812.getf(pg_6157), 0.09, &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(144), self.g_MIR_5811.getf(pg_6157), 0.08, &s_6144, dt_6145);
        let _ = self.f_go_877(Sym(145), ((if ((T3_6158 != 0) || ((((pg_6157 > 4.0) && (pg_6157 != 7.0)) && (pg_6157 != 9.0)) && (pg_6157 != 10.0))) { 1 } else { 0 }) as f64), 0.1, &s_6144, dt_6145);
        {  let t66 = s_6144.d[24].get(); let t67 = (t66 + (dt_6145 * (3.4 + ((9.0 * s_6144.d[16].get()) * s_6144.d[16].get())))); s_6144.d[24].set(t67);  };
        {  let t68 = s_6144.d[25].get(); let t69 = (t68 + (dt_6145 * 6.5)); s_6144.d[25].set(t69);  };
        {  let t70 = s_6144.d[19].get(); let t71 = (t70 + (dt_6145 * (0.8 + (3.0 * s_6144.d[17].get())))); s_6144.d[19].set(t71);  };
        {  let t72 = s_6144.d[20].get(); let t73 = (t72 + ((dt_6145 * (0.8 + (3.0 * s_6144.d[17].get()))) * (1.2 + (7.0 * s_6144.d[17].get())))); s_6144.d[20].set(t73);  };
        {  let t74 = s_6144.d[21].get(); let t75 = (t74 + (dt_6145 * (1.0 + (2.5 * m::min(1.1, s_6144.d[16].get()))))); s_6144.d[21].set(t75);  };
        {  let t76 = s_6144.d[22].get(); let t77 = (t76 + (dt_6145 * (1.0 + (1.4 * s_6144.d[17].get())))); s_6144.d[22].set(t77);  };
        {  let t78 = s_6144.d[23].get(); let t79 = (t78 + (dt_6145 * (1.0 + (0.3 * w_6162.get(11))))); s_6144.d[23].set(t79);  };
        if ((T3_6158 == 1) || (wu_6166 > 0.02)) {
            {  let t80 = s_6144.d[8].get(); let t81 = (t80 + (self.f_clamp_828_0(((((if (T3_6158 == 1) { 22 } else { 50 }) as f64) - s_6144.d[8].get()) * 0.5), (-6), 6) * dt_6145)); s_6144.d[8].set(t81);  };
        }
        {  let t82 = s_6144.d[9].get(); let t83 = (t82 + (self.f_clamp_828_0(((((if (T3_6158 == 2) { 13 } else { (-14) }) as f64) - s_6144.d[9].get()) * 0.5), (-5), 5) * dt_6145)); s_6144.d[9].set(t83);  };
        bg_6183 = self.f_rows_844(&Arr::<R<S21>>::of(vec![R::new(S21 { _0_: Cell::new(0.0), _1_: JC::new(P_6171.d[3].get()) }), R::new(S21 { _0_: Cell::new(12.0), _1_: JC::new(P_6171.d[4].get()) }), R::new(S21 { _0_: Cell::new(24.0), _1_: JC::new(P_6171.d[5].get()) }), R::new(S21 { _0_: Cell::new(36.0), _1_: JC::new(P_6171.d[6].get()) })]));
        GL_6184 = Arr::<R<S14>>::of(vec![]);
        AR_6185 = Arr::<f64>::of(vec![]);
        AK_6186 = [0.0, 0.0, 0.0, 0.0];
        i_4_8913 = 0;;
        'l6: while (i_4_8913 < 4) {
            j_2_8914 = 0;;
            'l7: while (j_2_8914 < 12) {
                { let t84 = i_4_8913; let t85 = vg(&AK_6186, t84); let t86 = (t85 + (vg(&self.g_AIR_5807.at(j_2_8914), i_4_8913) * w_6162.get(j_2_8914))); AK_6186[t84 as usize] = t86;  };
                j_2_8914 = j_2_8914 + 1;
            }
            i_4_8913 = i_4_8913 + 1;
        }
        y_6149.set(0.0);;
        'l8: while (y_6149.get() < 64.0) {
            { let t87 = y_6149.get(); let t88 = (((AK_6186[0] + ((AK_6186[1] - AK_6186[0]) * self.f_clamp_828_0(((y_6149.get() - 8.0) / 12.0), 0, 1))) + ((AK_6186[2] - AK_6186[1]) * self.f_clamp_828_0(((y_6149.get() - 20.0) / 12.0), 0, 1))) + ((AK_6186[3] - AK_6186[2]) * self.f_clamp_828_0(((y_6149.get() - 32.0) / 12.0), 0, 1))); AR_6185.setf(t87, t88); };
            y_6149.set(y_6149.get() + 1.0);
        }
        sf_6187 = { let t89 = s_6144.sfr_.get(); if t89.some() { t89 } else { {  let t90 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(146)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(43.0), top_: Cell::new(1.0), base_: Cell::new(26.0), ground_: Cell::new(((43 - 4) as f64)), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([2.0, 54.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(147)) })); s_6144.sfr_.set(t90.clone()); t90 } } };
        let _ = self.f_step_599(&sf_6187, w_6162.get(10), t_6160);
        s_6144.d[30].set(sf_6187.flash_.get());;
        edge_6188 = (24.0 + (9.0 * m::sin(((t_6160 * 0.16) + 0.6))));
        wl_6189 = ((wd_6165 * 0.9) + (wn_6167 * 0.55));
        self.f_skyFill_859(&bg_6183, 43);
        self.f_heavens_879(wn_6167, &w_6162, &y_6149, &snow_6177, t_6160, sunV_6178, &s_6144, &low_6176, sunD_6180, moonV_6179, &P_6171, moonD_6181);
        self.f_behind_882(&snow_6177, &P_6171, &low_6176, wu_6166, &w_6162, &s_6144, &ik_6175, &y_6149, wn_6167, wd_6165);
        self.f_mountain_894(&P_6171, wd_6165, wu_6166, wn_6167, moonV_6179, &y_6149, edge_6188, sunV_6178, &AR_6185, &w_6162, &low_6176, &snow_6177, &bg_6183, &s_6144, &ik_6175, &r_6163, t_6160);
        self.f_before_900(&snow_6177, &P_6171, &low_6176, wu_6166, wd_6165, wn_6167, &w_6162, &s_6144, &ik_6175, t_6160, &y_6149, T3_6158, pg_6157, dt_6145);
        self.f_lowland_907(&w_6162, &bg_6183, &s_6144, &P_6171, &low_6176, sunV_6178, &snow_6177, &y_6149, t_6160, &ik_6175, &r_6163);
        self.f_hamlet_909(&w_6162, &bg_6183, &s_6144, &P_6171, &snow_6177, wn_6167, t_6160, &ik_6175, sunV_6178, &low_6176, wd_6165, &GL_6184, wu_6166, &y_6149, &r_6163);
        self.f_water_911(t_6160, wd_6165, &P_6171, &snow_6177, &w_6162, &s_6144, sunV_6178, moonV_6179, &y_6149, wu_6166, wn_6167, &low_6176, &r_6163);
        self.f_boat_917(&s_6144, &w_6162, t_6160, &ik_6175, &P_6171, &bg_6183, dark_6182, &snow_6177, &y_6149, &low_6176, sunV_6178);
        self.f_cranes_918(&s_6144, pg_6157, T3_6158, dt_6145, t_6160, &ik_6175, &P_6171, dark_6182, &w_6162, &low_6176, sunV_6178);
        self.f_low2_921(&w_6162, &P_6171, &snow_6177, t_6160);
        self.f_reeds_919(&P_6171, &w_6162, &snow_6177, &low_6176, wu_6166, &s_6144, &r_6163, &y_6149, &ik_6175, sunV_6178);
        self.f_front_920(&GL_6184, &snow_6177, wd_6165, &ik_6175, &P_6171, &s_6144, &r_6163, t_6160);
    }

    fn f___frame_933(&self, op_6534: f64, t_6535: f64, dt_6536: f64, tod_6537: Sym, wx_6538: Sym, wind_6539: f64, page_6540: Sym, haze_6541: f64, lights_6542: bool, k_6543: f64, tt_6544: f64, p_6545: f64) {
        let mut o_6546: R<S0> = <R<S0>>::u();
        let mut a_6547: R<S1> = <R<S1>>::u();
        let mut q_6548: R<S2> = <R<S2>>::u();
        let mut q_2_9139: R<S2> = <R<S2>>::u();
        let mut q_4_9141: R<S2> = <R<S2>>::u();
        let mut a_2_9142: R<S1> = <R<S1>>::u();
        let mut a_3_9143: R<S1> = <R<S1>>::u();
        let mut a_4_9144: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_932();
        }
        if (op_6534 == 9.0) {
            self.f_anon_611();
            self.g___c_313.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), rpk_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6546 = R::new(S0 { tod_: Cell::new(tod_6537), wx_: Cell::new(wx_6538), wind_: Cell::new(wind_6539), haze_: Cell::new(haze_6541), lights_: Cell::new(lights_6542), future_: Cell::new(wx_6538), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6540) });
        self.g___c_313.t_.set(t_6535);;
        self.g___c_313.dt_.set(dt_6536);;
        if (op_6534 == 1.0) {
            q_6548 = self.f_evCtx_154(&o_6546, &self.g___c_313);;
            a_6547 = R::new(S1 { d_: JC::new(self.g___evd_317.getf(k_6543)), t0_: Cell::new(t_6535), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6544), skip_: Cell::new(false) });;
            self.g___c_313.st_.r().ev_.r().act_.set(a_6547.clone());;
            if (a_6547.d_.r().start_.get()).some() {
                self.call4((a_6547.d_.r().start_.get()), &a_6547.clone(), &q_6548.clone(), &self.g___c_313.clone());
            }
            self.g___skip_315.set(a_6547.skip_.get());;
            self.g___dur_316.set(a_6547.dur_.get());;
            if a_6547.skip_.get() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6534 == 2.0) {
            a_2_9142 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_2_9142.clone().some() {
                a_2_9142.tt_.set(tt_6544);;
                a_2_9142.p_.set(p_6545);;
                if (a_2_9142.d_.r().draw_.get()).some() {
                    q_2_9139 = self.f_evCtx_154(&o_6546, &self.g___c_313);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call5((a_2_9142.d_.r().draw_.get()), &a_2_9142.clone(), &q_2_9139.clone(), &self.g___c_313.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6534 == 3.0) {
            a_3_9143 = self.g___c_313.st_.r().ev_.r().act_.get();;
            if a_3_9143.clone().some() {
                self.g___c_313.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9143.d_.r().end_.get()).some() {
                    q_4_9141 = self.f_evCtx_154(&o_6546, &self.g___c_313);;
                    self.call6((a_3_9143.d_.r().end_.get()), &a_3_9143.clone(), &q_4_9141.clone(), &self.g___c_313.clone());
                }
            }
            return;
        }
        a_4_9144 = self.g___c_313.st_.r().ev_.r().act_.get();;
        if a_4_9144.clone().some() {
            a_4_9144.tt_.set(tt_6544);;
            a_4_9144.p_.set(p_6545);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_873(&self.g___c_313, &o_6546);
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
        let mut n_2_8363: f64 = f64::NAN;
        n_2_8363 = (m::sin(((n_5076 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8363 - (i64f(m::floor(n_2_8363)) as f64));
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

    fn f_anon_853(&self) {
        let l_g_NZ_5829 = self.g_NZ_5829.sl();
        let l_g_GR_5828 = self.g_GR_5828.sl();
        self.g_y_5952.set(0);;
        'l1: while (self.g_y_5952.get() < 64) {
            self.g_x_5951.set(0);;
            'l2: while (self.g_x_5951.get() < 128) {
                { let t0 = ((self.g_y_5952.get() * 128) + self.g_x_5951.get()); let t1 = self.f_clamp_828_1((0.5 + ((self.f_noise_836_0(((self.g_x_5951.get() as f64) / 9.0), ((self.g_y_5952.get() as f64) / 1.7)) - 0.5) * 1.15)), 0.02, 0.98); l_g_NZ_5829.set(t0, t1); };
                { let t2 = ((self.g_y_5952.get() * 128) + self.g_x_5951.get()); let t3 = (0.014 * m::sin((((self.g_y_5952.get() as f64) + (5.0 * self.f_noise_836_0(((self.g_x_5951.get() as f64) / 34.0), ((self.g_y_5952.get() as f64) / 13.0)))) * 2.1))); l_g_GR_5828.set(t2, t3); };
                self.g_x_5951.set(self.g_x_5951.get() + 1);
            }
            self.g_y_5952.set(self.g_y_5952.get() + 1);
        }
    }

    fn call2(&self, f_: u16) {
        match f_ {
            853 => { self.f_anon_853(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_854(&self) {
        let l_g_WN_5830 = self.g_WN_5830.sl();
        self.g_y_5952.set(0);;
        'l1: while (self.g_y_5952.get() < 64) {
            self.g_x_5951.set(0);;
            'l2: while (self.g_x_5951.get() < 256) {
                self.g_a_5961.set(self.f_noise_836_0(((self.g_x_5951.get() as f64) / 13.0), (((self.g_y_5952.get() as f64) * 0.9) + 3.0)));;
                self.g_b_5962.set(self.f_noise_836_0((((self.g_x_5951.get() - 256) as f64) / 13.0), (((self.g_y_5952.get() as f64) * 0.9) + 3.0)));;
                self.g_u_5955.set(self.f_sm_830_2(self.g_x_5951.get(), 200, 255));;
                l_g_WN_5830.set(((self.g_y_5952.get() * 256) + self.g_x_5951.get()), ((self.g_a_5961.get() * (1.0 - self.g_u_5955.get())) + (self.g_b_5962.get() * self.g_u_5955.get())));;
                self.g_x_5951.set(self.g_x_5951.get() + 1);
            }
            self.g_y_5952.set(self.g_y_5952.get() + 1);
        }
    }

    fn call3(&self, f_: u16) {
        match f_ {
            854 => { self.f_anon_854(); },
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
        let mut x_2_6642: i64 = 0;
        let mut y_2_6643: i64 = 0;
        let mut c_2_6644: [f64; 3] = <[f64; 3]>::u();
        x_2_6642 = x_373;;
        y_2_6643 = y_374;;
        if (((((x_2_6642 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6642 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6643 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6643 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6644 = self.f_C_1(c_375);;
        i_377 = (((y_2_6643 * 128) + x_2_6642) * 3);
        if (a_376.is_nan() || (a_376 >= 1.0)) {
            l_g_fb_5.set(i_377, c_2_6644[0]);;
            l_g_fb_5.set((i_377 + 1), c_2_6644[1]);;
            l_g_fb_5.set((i_377 + 2), c_2_6644[2]);;
        } else {
            if (a_376 > 0.0) {
                l_g_fb_5.seti(i_377, (i32f((((l_g_fb_5.geti(i_377) as f64) + ((c_2_6644[0] - (l_g_fb_5.geti(i_377) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 1), (i32f((((l_g_fb_5.geti((i_377 + 1)) as f64) + ((c_2_6644[1] - (l_g_fb_5.geti((i_377 + 1)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_377 + 2), (i32f((((l_g_fb_5.geti((i_377 + 2)) as f64) + ((c_2_6644[2] - (l_g_fb_5.geti((i_377 + 2)) as f64)) * a_376)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1322: i64, y_1323: i64, col_1324: [f64; 3], a_1325: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1325 = a_1325;
        let mut x_2_7039: i64 = 0;
        let mut y_2_7040: i64 = 0;
        x_2_7039 = x_1322;;
        y_2_7040 = y_1323;;
        if ((((x_2_7039 < 0) || (y_2_7040 < 0)) || (x_2_7039 >= 128)) || (y_2_7040 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7040 * 128) + x_2_7039)) != 0) {
            a_1325 = ((if a_1325.is_nan() { 1.0 } else { a_1325 }) * 0.5);;
        }
        self.f_px_20(x_2_7039, y_2_7040, col_1324, a_1325);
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

    fn f_anon_872(&self, e_6139: &R<S1>) {
        let mut i_6140: i64 = 0;
        i_6140 = 0;
        'l1: while (i_6140 < 5) {
            self.f_ebird_148(i64f(m::round(((134.0 - (e_6139.p_.get() * 150.0)) + (((i_6140 - 2).abs() * 6) as f64)))), i64f(m::round(((17.0 - (e_6139.p_.get() * 6.0)) + (((i_6140 - 2) * 3) as f64)))), (i64f(m::floor(((e_6139.tt_.get() * 2.0) + ((i_6140 as f64) * 0.6)))) % 2), [56.0, 80.0, 140.0], 1);
            i_6140 = i_6140 + 1;
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            872 => { self.f_anon_872(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call6(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
