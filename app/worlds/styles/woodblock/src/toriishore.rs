// Converted from the JS world "toriishore" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("toriishore.bin");
static BLOBS: [&[u8]; 16] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/e5fcfe60ee.bin"), include_bytes!("blobs/0cbaf85131.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    tori2_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), tori2_: Ld::ld(r) } } }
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
    /// kd th tk t bt wr bow sun moon lamp lit wet sn ice pile A W t0 td q cx cs fz f0 fn fa nb sf load dip now pp
    d: [Cell<f64>; 32],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    r_: JC<Ta<f64>>,
    mv_: JC<Ta<f64>>,
    hv_: JC<Ta<f64>>,
    B_: JC<R<S17>>,
    H_: JC<R<S18>>,
    ln_: JC<Arr<f64>>,
    DF_: JC<R<S19>>,
    LV_: JC<R<S20>>,
    pk_: Cell<Sym>,
    sfr_: JC<R<S21>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), r_: Ld::ld(r), mv_: Ld::ld(r), hv_: Ld::ld(r), B_: Ld::ld(r), H_: Ld::ld(r), ln_: Ld::ld(r), DF_: Ld::ld(r), LV_: Ld::ld(r), pk_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 32] = [Sym(227), Sym(228), Sym(229), Sym(118), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(143), Sym(144), Sym(138), Sym(139), Sym(140), Sym(141), Sym(67), Sym(89), Sym(142), Sym(235), Sym(115), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 227 => Some(0), 228 => Some(1), 229 => Some(2), 118 => Some(3), 230 => Some(4), 231 => Some(5), 232 => Some(6), 233 => Some(7), 234 => Some(8), 143 => Some(9), 144 => Some(10), 138 => Some(11), 139 => Some(12), 140 => Some(13), 141 => Some(14), 67 => Some(15), 89 => Some(16), 142 => Some(17), 235 => Some(18), 115 => Some(19), 236 => Some(20), 237 => Some(21), 238 => Some(22), 239 => Some(23), 240 => Some(24), 241 => Some(25), 242 => Some(26), 243 => Some(27), 244 => Some(28), 245 => Some(29), 246 => Some(30), 247 => Some(31), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S42>>,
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
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S13>>; 3],
    x: Extra<R<S13>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S13> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S13>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(136), Sym(248), Sym(249), Sym(137), Sym(250), Sym(133), Sym(251), Sym(180), Sym(181), Sym(135), Sym(252), Sym(134)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 248 => Some(1), 249 => Some(2), 137 => Some(3), 250 => Some(4), 133 => Some(5), 251 => Some(6), 180 => Some(7), 181 => Some(8), 135 => Some(9), 252 => Some(10), 134 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    x_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S18 {
    on_: Cell<f64>,
    u_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { on_: Ld::ld(r), u_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S19 {
    /// rain pour gale hail sleet snow
    d: [JC<Arr<Arr<f64>>>; 6],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 6] = [Sym(133), Sym(178), Sym(179), Sym(180), Sym(181), Sym(135)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 178 => Some(1), 179 => Some(2), 180 => Some(3), 181 => Some(4), 135 => Some(5), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// rain pour gale hail sleet snow
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 6] = [Sym(133), Sym(178), Sym(179), Sym(180), Sym(181), Sym(135)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 178 => Some(1), 179 => Some(2), 180 => Some(3), 181 => Some(4), 135 => Some(5), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> f64 { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S22 {
    ord: Ord_,
    /// ik lo sn fo fs ca rh wk sd st sh b0 n2 wl s0 s1 s2 s3 w0 w1 w2 hi is rk rd n1 sk n0
    d: [JC<Arr<f64>>; 28],
    x: Extra<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 28] = [Sym(150), Sym(151), Sym(139), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 150 => Some(0), 151 => Some(1), 139 => Some(2), 152 => Some(3), 153 => Some(4), 154 => Some(5), 155 => Some(6), 156 => Some(7), 157 => Some(8), 158 => Some(9), 159 => Some(10), 160 => Some(11), 161 => Some(12), 162 => Some(13), 163 => Some(14), 164 => Some(15), 165 => Some(16), 166 => Some(17), 167 => Some(18), 168 => Some(19), 169 => Some(20), 170 => Some(21), 171 => Some(22), 172 => Some(23), 173 => Some(24), 174 => Some(25), 175 => Some(26), 176 => Some(27), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S23 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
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
    /// fr go wt bn ft sk b1 b2 n3 str st2 mo lo2 leg hw hg hd hb
    d: [JC<Arr<f64>>; 18],
    x: Extra<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 18] = [Sym(206), Sym(207), Sym(209), Sym(208), Sym(210), Sym(175), Sym(211), Sym(177), Sym(212), Sym(253), Sym(254), Sym(255), Sym(256), Sym(217), Sym(213), Sym(214), Sym(215), Sym(216)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 206 => Some(0), 207 => Some(1), 209 => Some(2), 208 => Some(3), 210 => Some(4), 175 => Some(5), 211 => Some(6), 177 => Some(7), 212 => Some(8), 253 => Some(9), 254 => Some(10), 255 => Some(11), 256 => Some(12), 217 => Some(13), 213 => Some(14), 214 => Some(15), 215 => Some(16), 216 => Some(17), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S29 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S31 {
    /// n s d S y c k r w
    d: [JC<Arr<f64>>; 9],
    x: Extra<Arr<f64>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 9] = [Sym(112), Sym(117), Sym(102), Sym(85), Sym(123), Sym(101), Sym(109), Sym(116), Sym(121)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 112 => Some(0), 117 => Some(1), 102 => Some(2), 85 => Some(3), 123 => Some(4), 101 => Some(5), 109 => Some(6), 116 => Some(7), 121 => Some(8), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
    _3_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S33 {
    /// w g d o l
    d: [Cell<Sym>; 5],
    x: Extra<Sym>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 5] = [Sym(121), Sym(105), Sym(102), Sym(113), Sym(110)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 105 => Some(1), 102 => Some(2), 113 => Some(3), 110 => Some(4), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Sym { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S35 {
    /// a b d m
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 4] = [Sym(99), Sym(100), Sym(102), Sym(111)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), 102 => Some(2), 111 => Some(3), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S37 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S38 {
    /// s d k w
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 4] = [Sym(117), Sym(102), Sym(109), Sym(121)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 102 => Some(1), 109 => Some(2), 121 => Some(3), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S40 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    c_: JC<Arr<R<S41>>>,
    k_: Cell<f64>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { x_: Ld::ld(r), y_: Ld::ld(r), c_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S41 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
    _3_: Cell<f64>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S42 {
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___L2_307: u16,
    g___c_312: R<S9>,
    g___skip_314: Cell<bool>,
    g___dur_315: Cell<f64>,
    g___evd_316: Arr<R<S10>>,
    g_DATA_3702: Arr<R<S4>>,
    g_MAPS_3707: Arr<R<S3>>,
    g_NZ_3708: Ta<f32>,
    g_C64_3709: Sym,
    g_RAMP_3711: Arr<Arr<[f64; 3]>>,
    g_GAP_3712: Arr<f64>,
    g_BLT_3713: Arr<f64>,
    g_PUL_3714: Arr<Arr<[f64; 2]>>,
    g_GM_4926: NMap<Ta<f32>>,
    g_PN_4930: Arr<Sym>,
    g_PAL_4931: Arr<Arr<Arr<[f64; 3]>>>,
    g_GATE_4932: Arr<R<S32>>,
    g_GMAP_4933: Ta<u8>,
    g_SHR_4934: Arr<R<S30>>,
    g_SMAP_4935: Ta<u8>,
    g_QUAY_4936: Arr<R<S36>>,
    g_LAN_4937: Arr<R<S37>>,
    g_BOAT_4938: Arr<R<S34>>,
    g_TRUNK_4939: Arr<R<S39>>,
    g_PADS_4940: Arr<R<S40>>,
    g_HILL_4941: Arr<[f64; 2]>,
    g_ISL_4942: Arr<R<S29>>,
    g_TOPS_4943: Arr<[f64; 2]>,
    g_SHTOP_4944: Arr<[f64; 2]>,
    g_QTOP_4945: Arr<[f64; 2]>,
    g_PH_4947: Ta<f32>,
    g_AM_4948: Ta<f32>,
    g_SHORE_4949: Ta<f32>,
    g_BEND_4950: Ta<f32>,
    g_NZ_4951: Ta<f32>,
    g_WL_4952: Ta<i16>,
    g_LVD_4953: Ta<f32>,
    g_FIRE_4960: [f64; 3],
    g_LAMP_4961: Arr<f64>,
    g_WHITE_4962: Arr<f64>,
    g_s_4965: JC<R<S8>>,
    g_P_4966: JC<R<S22>>,
    g_K_4967: R<S27>,
    g_t_4968: Cell<f64>,
    g_dt_4969: Cell<f64>,
    g_w_4970: JC<Ta<f64>>,
    g_r_4971: JC<Ta<f64>>,
    g_wd_4972: Cell<f64>,
    g_wu_4973: Cell<f64>,
    g_wn_4974: Cell<f64>,
    g_T3_4975: Cell<f64>,
    g_pg_4976: Cell<f64>,
    g_ik_4977: JC<Arr<f64>>,
    g_low_4978: JC<Arr<f64>>,
    g_snow_4979: JC<Arr<f64>>,
    g_fo_4980: JC<Arr<f64>>,
    g_fs_4981: JC<Arr<f64>>,
    g_bg_4982: JC<Arr<Arr<f64>>>,
    g_sea_4983: JC<Arr<Arr<f64>>>,
    g_RW_4984: Arr<Arr<Arr<f64>>>,
    g_sunV_4985: Cell<f64>,
    g_moonV_4986: Cell<f64>,
    g_Q0_4987: Cell<f64>,
    g_yW_4988: Cell<i64>,
    g_GX_4989: JC<Arr<R<S23>>>,
    g_AMP_4990: Arr<f64>,
    g_PER_4991: Arr<f64>,
    g_WIND_4992: Arr<f64>,
    g_TIDE_4993: Arr<f64>,
    g_WETS_4994: Arr<f64>,
    g_LITS_4995: Arr<f64>,
    g_HUSH_4996: Arr<f64>,
    g_FOUR_4997: [f64; 4],
    g_HEAPA_5006: Arr<Arr<f64>>,
    g_HEAPB_5007: Arr<Arr<f64>>,
    g_RB_5009: Arr<[f64; 3]>,
    g_HKEY_5040: R<S33>,
    g_HERA_5041: Arr<Sym>,
    g_HERB_5042: Arr<Sym>,
    g_FT_5054: Ta<f32>,
    g_SV_5057: Ta<f32>,
    g_PGS_5061: R<S16>,
    g_x_5141: Cell<i64>,
    g_y_5142: Cell<i64>,
    g_i_5143: Cell<i64>,
    g_v_5145: Cell<f64>,
    g_SUN_5800: Ta<f32>,
    g_MOON_5801: Ta<f32>,
    g_SHORE_5802: Arr<f64>,
    g_LACE_5803: Ta<f32>,
    g_RK_5804: Ta<u8>,
    g_TOP_5805: Arr<f64>,
    g_RUN_5807: Arr<Arr<f64>>,
}
impl Core for W {
    const ID: &'static str = "toriishore";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___L2_307: Ld::ld(r), g___c_312: Ld::ld(r), g___skip_314: Ld::ld(r), g___dur_315: Ld::ld(r), g___evd_316: Ld::ld(r), g_DATA_3702: Ld::ld(r), g_MAPS_3707: Ld::ld(r), g_NZ_3708: Ld::ld(r), g_C64_3709: Ld::ld(r), g_RAMP_3711: Ld::ld(r), g_GAP_3712: Ld::ld(r), g_BLT_3713: Ld::ld(r), g_PUL_3714: Ld::ld(r), g_GM_4926: Ld::ld(r), g_PN_4930: Ld::ld(r), g_PAL_4931: Ld::ld(r), g_GATE_4932: Ld::ld(r), g_GMAP_4933: Ld::ld(r), g_SHR_4934: Ld::ld(r), g_SMAP_4935: Ld::ld(r), g_QUAY_4936: Ld::ld(r), g_LAN_4937: Ld::ld(r), g_BOAT_4938: Ld::ld(r), g_TRUNK_4939: Ld::ld(r), g_PADS_4940: Ld::ld(r), g_HILL_4941: Ld::ld(r), g_ISL_4942: Ld::ld(r), g_TOPS_4943: Ld::ld(r), g_SHTOP_4944: Ld::ld(r), g_QTOP_4945: Ld::ld(r), g_PH_4947: Ld::ld(r), g_AM_4948: Ld::ld(r), g_SHORE_4949: Ld::ld(r), g_BEND_4950: Ld::ld(r), g_NZ_4951: Ld::ld(r), g_WL_4952: Ld::ld(r), g_LVD_4953: Ld::ld(r), g_FIRE_4960: Ld::ld(r), g_LAMP_4961: Ld::ld(r), g_WHITE_4962: Ld::ld(r), g_s_4965: Ld::ld(r), g_P_4966: Ld::ld(r), g_K_4967: Ld::ld(r), g_t_4968: Ld::ld(r), g_dt_4969: Ld::ld(r), g_w_4970: Ld::ld(r), g_r_4971: Ld::ld(r), g_wd_4972: Ld::ld(r), g_wu_4973: Ld::ld(r), g_wn_4974: Ld::ld(r), g_T3_4975: Ld::ld(r), g_pg_4976: Ld::ld(r), g_ik_4977: Ld::ld(r), g_low_4978: Ld::ld(r), g_snow_4979: Ld::ld(r), g_fo_4980: Ld::ld(r), g_fs_4981: Ld::ld(r), g_bg_4982: Ld::ld(r), g_sea_4983: Ld::ld(r), g_RW_4984: Ld::ld(r), g_sunV_4985: Ld::ld(r), g_moonV_4986: Ld::ld(r), g_Q0_4987: Ld::ld(r), g_yW_4988: Ld::ld(r), g_GX_4989: Ld::ld(r), g_AMP_4990: Ld::ld(r), g_PER_4991: Ld::ld(r), g_WIND_4992: Ld::ld(r), g_TIDE_4993: Ld::ld(r), g_WETS_4994: Ld::ld(r), g_LITS_4995: Ld::ld(r), g_HUSH_4996: Ld::ld(r), g_FOUR_4997: Ld::ld(r), g_HEAPA_5006: Ld::ld(r), g_HEAPB_5007: Ld::ld(r), g_RB_5009: Ld::ld(r), g_HKEY_5040: Ld::ld(r), g_HERA_5041: Ld::ld(r), g_HERB_5042: Ld::ld(r), g_FT_5054: Ld::ld(r), g_SV_5057: Ld::ld(r), g_PGS_5061: Ld::ld(r), g_x_5141: Ld::ld(r), g_y_5142: Ld::ld(r), g_i_5143: Ld::ld(r), g_v_5145: Ld::ld(r), g_SUN_5800: Ld::ld(r), g_MOON_5801: Ld::ld(r), g_SHORE_5802: Ld::ld(r), g_LACE_5803: Ld::ld(r), g_RK_5804: Ld::ld(r), g_TOP_5805: Ld::ld(r), g_RUN_5807: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_314.get(), self.g___dur_315.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_918(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_917(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
        self.call2(self.g___L2_307);
    }

    fn f_bit_593(&self, c_3774: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut q_3775: i64 = 0;
        let mut b_3776: i64 = 0;
        let mut r_3777: i64 = 0;
        q_3775 = P_3764.geti(c_3774);
        b_3776 = (i64f(m::floor(((rng_3761.get() as f64) / 2048.0))) * q_3775);
        if (code_3762.get() < (b_3776 as f64)) {
            rng_3761.set(b_3776);;
            P_3764.seti(c_3774, (q_3775 + (i32i((2048 - q_3775)) >> (4 & 31))));;
            r_3777 = 0;;
        } else {
            code_3762.set((code_3762.get() - (b_3776 as f64)));;
            rng_3761.set((rng_3761.get() - b_3776));;
            P_3764.seti(c_3774, (q_3775 - (i32i(q_3775) >> (4 & 31))));;
            r_3777 = 1;;
        }
        'l1: while (rng_3761.get() < 16777216) {
            rng_3761.set((rng_3761.get() * 256));;
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3777;
    }

    fn f_sym_594(&self, c_3778: i64, n_3779: i64, P_3764: &Ta<u16>, rng_3761: &Cell<i64>, code_3762: &Cell<f64>, B_3758: &Arr<f64>, at_3763: &Cell<i64>) -> i64 {
        let mut m_3780: i64 = 0;
        let mut i_3781: i64 = 0;
        m_3780 = 1;
        i_3781 = 0;;
        'l1: while (i_3781 < n_3779) {
            m_3780 = (i32i(i32i(i32i(m_3780) << (1 & 31))) | i32i(self.f_bit_593((c_3778 + m_3780), &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763)));;
            i_3781 = i_3781 + 1;
        }
        return (m_3780 - i32i(i32i(1) << (n_3779 & 31)));
    }

    fn f_open_592(&self, n_3752: f64) -> R<S3> {
        let mut s_3753: Sym = Sym(0);
        let mut L_3754: NMap<f64> = <NMap<f64>>::u();
        let mut i_3755: i64 = 0;
        let mut x_3756: i64 = 0;
        let mut y_3757: i64 = 0;
        let mut B_3758: Arr<f64> = <Arr<f64>>::u();
        let mut v_3759: i64 = 0;
        let mut k_3760: i64 = 0;
        let rng_3761 = Cell::new(0);
        let code_3762 = Cell::new(f64::NAN);
        let at_3763 = Cell::new(0);
        let mut P_3764: Ta<u16> = <Ta<u16>>::u();
        let mut A_3765: Ta<u8> = <Ta<u8>>::u();
        let mut H_3766: Ta<u8> = <Ta<u8>>::u();
        let mut U_3767: Ta<u8> = <Ta<u8>>::u();
        let mut l_3768: i64 = 0;
        let mut u_3769: i64 = 0;
        let mut p_3770: i64 = 0;
        let mut a_3771: i64 = 0;
        let mut k_2_7702: i64 = 0;
        let mut k_3_7703: i64 = 0;
        let mut k_4_7704: i64 = 0;
        let mut i_2_7705: i64 = 0;
        let mut i_3_7706: i64 = 0;
        let mut i_4_7707: i64 = 0;
        let mut p_2_7712: i64 = 0;
        if self.g_MAPS_3707.getf(n_3752).some() {
            return self.g_MAPS_3707.getf(n_3752);
        }
        s_3753 = self.g_DATA_3702.atf(n_3752).b_.get();
        L_3754 = <NMap<f64>>::of();
        B_3758 = Arr::<f64>::of(vec![]);
        v_3759 = 0;
        k_3760 = 0;
        rng_3761.set(4294967295);
        code_3762.set(0.0);
        at_3763.set(1);
        P_3764 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3765 = Ta::<u8>::new(((148 * 40) as f64));
        H_3766 = Ta::<u8>::new(((148 * 40) as f64));
        U_3767 = Ta::<u8>::new(((148 * 40) as f64));
        i_3755 = 0;;
        'l1: while (i_3755 < 64) {
            L_3754.set((self.st.char_at(self.g_C64_3709, (i_3755 as f64)).0 as f64), (i_3755 as f64));;
            i_3755 = i_3755 + 1;
        }
        i_2_7705 = 0;;
        'l2: while (i_2_7705 < self.st.len(s_3753)) {
            v_3759 = (i32i(i32i(i32i(v_3759) << (6 & 31))) | i32f(L_3754.get((self.st.char_at(s_3753, (i_2_7705 as f64)).0 as f64))));;
            k_3760 = (k_3760 + 6);;
            if (k_3760 >= 8) {
                k_3760 = (k_3760 - 8);;
                let _ = B_3758.push(((i32i((i32i(v_3759) >> (k_3760 & 31))) & i32i(255)) as f64));
                v_3759 = (i32i(v_3759) & i32i((i32i(i32i(1) << (k_3760 & 31)) - 1)));;
            }
            i_2_7705 = i_2_7705 + 1;
        }
        i_3_7706 = 0;;
        'l3: while (i_3_7706 < 4) {
            code_3762.set(((code_3762.get() * 256.0) + { let t0 = B_3758.get({ let o_ = at_3763.get(); at_3763.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7706 = i_3_7706 + 1;
        }
        y_3757 = 0;;
        'l4: while (y_3757 < 40) {
            x_3756 = 0;;
            'l5: while (x_3756 < 148) {
                'c5: {
                    i_4_7707 = ((y_3757 * 148) + x_3756);;
                    l_3768 = (if (x_3756 != 0) { (i_4_7707 - 1) } else { (-1) });;
                    u_3769 = (if (y_3757 != 0) { (i_4_7707 - 148) } else { (-1) });;
                    a_3771 = { let t1 = i_4_7707; let t2 = self.f_sym_594((((((if (l_3768 < 0) { 0 } else { A_3765.geti(l_3768) }) * 16) + ((if (u_3769 < 0) { 0 } else { A_3765.geti(u_3769) }) * 4)) + (if ((u_3769 < 0) || (x_3756 == (148 - 1))) { 0 } else { A_3765.geti((u_3769 + 1)) })) * 4), 2, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); A_3765.seti(t1, t2); t2 };;
                    if !(a_3771 != 0) {
                        if (l_3768 >= 0) {
                            H_3766.seti(i_4_7707, H_3766.geti(l_3768));;
                            U_3767.seti(i_4_7707, U_3767.geti(l_3768));;
                        }
                        break 'c5;
                    }
                    p_3770 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { H_3766.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { H_3766.geti(l_3768) } else { (i32i(((H_3766.geti(l_3768) + H_3766.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    k_2_7702 = (if ((l_3768 < 0) || (u_3769 < 0)) { 0 } else { 3.min((H_3766.geti(l_3768) - H_3766.geti(u_3769)).abs()) });;
                    { let t3 = i_4_7707; let t4 = self.f_sym_594((1024 + (((p_3770 * 4) + k_2_7702) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); H_3766.seti(t3, t4); };
                    k_3_7703 = (H_3766.geti(i_4_7707) - p_3770);;
                    k_4_7704 = (if (k_3_7703 < (-1)) { 0 } else { (if (k_3_7703 < 0) { 1 } else { (if (k_3_7703 == 0) { 2 } else { (if (k_3_7703 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7712 = (if ((l_3768 < 0) || !(A_3765.geti(l_3768) != 0)) { (if (u_3769 < 0) { 0 } else { U_3767.geti(u_3769) }) } else { (if ((u_3769 < 0) || !(A_3765.geti(u_3769) != 0)) { U_3767.geti(l_3768) } else { (i32i(((U_3767.geti(l_3768) + U_3767.geti(u_3769)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7707; let t6 = self.f_sym_594((4096 + (((p_2_7712 * 5) + k_4_7704) * 16)), 4, &P_3764, &rng_3761, &code_3762, &B_3758, &at_3763); U_3767.seti(t5, t6); };
                }
                x_3756 = x_3756 + 1;
            }
            y_3757 = y_3757 + 1;
        }
        return { let t7 = n_3752; let t8 = R::new(S3 { A_: JC::new(A_3765.clone()), H_: JC::new(H_3766.clone()), U_: JC::new(U_3767.clone()) }); self.g_MAPS_3707.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4016: i64 = 0;
        i_4016 = 0;
        'l1: while (i_4016 < 11) {
            let _ = self.f_open_592((i_4016 as f64));
            i_4016 = i_4016 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1426: &R<S0>, c_1427: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1426.clone()), tod_: Cell::new(o_1426.tod_.get()), day_: Cell::new((o_1426.tod_.get() == Sym(130))), dusk_: Cell::new((o_1426.tod_.get() == Sym(131))), night_: Cell::new((o_1426.tod_.get() == Sym(132))), wx_: Cell::new(o_1426.wx_.get()), wind_: Cell::new(o_1426.wind_.get()), haze_: Cell::new(o_1426.haze_.get()), lights_: Cell::new(o_1426.lights_.get()), rain_: Cell::new(((o_1426.wx_.get() == Sym(133)) || (o_1426.wx_.get() == Sym(134)))), snow_: Cell::new((o_1426.wx_.get() == Sym(135))), storm_: Cell::new((o_1426.wx_.get() == Sym(134))), clear_: Cell::new((o_1426.wx_.get() == Sym(136))), t_: Cell::new(c_1427.t_.get()), dt_: Cell::new({ let t0 = c_1427.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1426.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_368: i64, y_369: i64, w_370: i64, h_371: i64) {
        self.g_clip_6.x0_.set((0.max(x_368) as f64));;
        self.g_clip_6.y0_.set((0.max(y_369) as f64));;
        self.g_clip_6.x1_.set((128.min((x_368 + w_370)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_369 + h_371)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_323: f64, a_324: i64, b_325: i64) -> f64 {
        return (if (v_323 < (a_324 as f64)) { (a_324 as f64) } else { (if (v_323 > (b_325 as f64)) { (b_325 as f64) } else { v_323 }) });
    }

    fn f_C_1(&self, h_320: [f64; 3]) -> [f64; 3] {
        let mut c_321: f64 = f64::NAN;
        let mut v_322: f64 = f64::NAN;
        return h_320;
    }

    fn f_lin9_6(&self, v_334: f64) -> f64 {
        let mut v_334 = v_334;
        v_334 = (v_334 / 255.0);;
        return (if (v_334 <= 0.04045) { (v_334 / 12.92) } else { m::pow(((v_334 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_340: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_340 >= 0.0) && (v_340 <= 255.0)) && (v_340 == (i64f(m::floor(v_340)) as f64))) { l_g_LIN9_17.getf(v_340) } else { self.f_lin9_6(v_340) });
    }

    fn f_toLab_11(&self, c_344: [f64; 3]) -> [f64; 3] {
        let mut r_345: f64 = f64::NAN;
        let mut g_346: f64 = f64::NAN;
        let mut b_347: f64 = f64::NAN;
        let mut l_348: f64 = f64::NAN;
        let mut m_349: f64 = f64::NAN;
        let mut s_350: f64 = f64::NAN;
        let mut c_2_6556: [f64; 3] = <[f64; 3]>::u();
        c_2_6556 = self.f_C_1(c_344);;
        r_345 = self.f_lin_9(c_2_6556[0]);
        g_346 = self.f_lin_9(c_2_6556[1]);
        b_347 = self.f_lin_9(c_2_6556[2]);
        l_348 = m::cbrt((((0.4122214708 * r_345) + (0.5363325363 * g_346)) + (0.0514459929 * b_347)));
        m_349 = m::cbrt((((0.2119034982 * r_345) + (0.6806995451 * g_346)) + (0.1073969566 * b_347)));
        s_350 = m::cbrt((((0.0883024619 * r_345) + (0.2817188376 * g_346)) + (0.6299787005 * b_347)));
        return [(((0.2104542553 * l_348) + (0.793617785 * m_349)) - (0.0040720468 * s_350)), (((1.9779984951 * l_348) - (2.428592205 * m_349)) + (0.4505937099 * s_350)), (((0.0259040371 * l_348) + (0.7827717662 * m_349)) - (0.808675766 * s_350))];
    }

    fn f_labOf_13(&self, h_355: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_355);
    }

    fn f_dlin_10(&self, v_341: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_342: i64 = 0;
        let mut i_343: i64 = 0;
        a_342 = 0;
        i_343 = 128;;
        'l1: while (i_343 >= 1) {
            if (v_341 >= l_g_DLI9_18.get(((a_342 + i_343) - 1))) {
                a_342 = (a_342 + i_343);;
            }
            i_343 = (i32i(i_343) >> (1 & 31));;
        }
        return a_342;
    }

    fn f_fromLab_12(&self, L_351: [f64; 3]) -> [f64; 3] {
        let mut l_352: f64 = f64::NAN;
        let mut m_353: f64 = f64::NAN;
        let mut s_354: f64 = f64::NAN;
        let mut l_2_6557: f64 = f64::NAN;
        let mut m_2_6558: f64 = f64::NAN;
        let mut s_2_6559: f64 = f64::NAN;
        l_352 = ((L_351[0] + (0.3963377774 * L_351[1])) + (0.2158037573 * L_351[2]));
        m_353 = ((L_351[0] - (0.1055613458 * L_351[1])) - (0.0638541728 * L_351[2]));
        s_354 = ((L_351[0] - (0.0894841775 * L_351[1])) - (1.291485548 * L_351[2]));
        l_2_6557 = ((l_352 * l_352) * l_352);;
        m_2_6558 = ((m_353 * m_353) * m_353);;
        s_2_6559 = ((s_354 * s_354) * s_354);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6557) - (3.3077115913 * m_2_6558)) + (0.2309699292 * s_2_6559))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6557) + (2.6097574011 * m_2_6558)) - (0.3413193965 * s_2_6559))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6557) - (0.7034186147 * m_2_6558)) + (1.707614701 * s_2_6559))) as f64)];
    }

    fn f_mixLab_14(&self, a_356: [f64; 3], b_357: [f64; 3], t_358: f64) -> [f64; 3] {
        let mut A_359: [f64; 3] = <[f64; 3]>::u();
        let mut B_360: [f64; 3] = <[f64; 3]>::u();
        A_359 = self.f_labOf_13(a_356);
        B_360 = self.f_labOf_13(b_357);
        return self.f_fromLab_12([(A_359[0] + ((B_360[0] - A_359[0]) * t_358)), (A_359[1] + ((B_360[1] - A_359[1]) * t_358)), (A_359[2] + ((B_360[2] - A_359[2]) * t_358))]);
    }

    fn f_skyAt_75(&self, el_720: f64) -> Arr<[f64; 3]> {
        let mut k_721: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_722: i64 = 0;
        let mut t_723: f64 = f64::NAN;
        k_721 = self.g_SKY_KEYS_85.clone();
        if (el_720 <= k_721.at(0).e_.get()) {
            return k_721.at(0).c_.get();
        }
        if (el_720 >= k_721.at((k_721.len() - 1)).e_.get()) {
            return k_721.at((k_721.len() - 1)).c_.get();
        }
        i_722 = 1;;
        'l1: while (i_722 < k_721.len()) {
            if (el_720 <= k_721.at(i_722).e_.get()) {
                t_723 = ((el_720 - k_721.at((i_722 - 1)).e_.get()) / (k_721.at(i_722).e_.get() - k_721.at((i_722 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_724: f64 = b0_;         return self.f_mixLab_14(k_721.at((i_722 - 1)).c_.r().getf(n_724), k_721.at(i_722).c_.r().getf(n_724), t_723);
 });
            }
            i_722 = i_722 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_818: &R<S9>, o_819: &R<S0>) -> R<S12> {
        let mut s_820: R<S7> = <R<S7>>::u();
        let mut T_821: R<S13> = <R<S13>>::u();
        let mut dt_822: f64 = f64::NAN;
        let mut t_823: f64 = f64::NAN;
        let mut storm_824: bool = false;
        let mut kk_825: f64 = f64::NAN;
        let mut wf_826: f64 = f64::NAN;
        let mut el_827: f64 = f64::NAN;
        s_820 = c_818.st_.r().wk_.get();
        if !s_820.clone().some() {
            s_820 = { let t0 = c_818.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_819.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_819.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_819.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_821 = { let t2 = self.g_TOD_84.dg(o_819.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_822 = m::min(0.1, { let t3 = c_818.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_823 = c_818.t_.get();
        storm_824 = (o_819.wx_.get() == Sym(134));
        if (s_820.el_.get().is_nan()) {
            s_820.el_.set(T_821.el_.get());;
            s_820.bx_.set(T_821.bx_.get());;
            s_820.by_.set(T_821.by_.get());;
        }
        kk_825 = (1.0 - m::exp(((-dt_822) * 1.3)));
        {  let t4 = s_820.el_.get(); let t5 = (t4 + ((T_821.el_.get() - s_820.el_.get()) * kk_825)); s_820.el_.set(t5);  };
        {  let t6 = s_820.bx_.get(); let t7 = (t6 + ((T_821.bx_.get() - s_820.bx_.get()) * kk_825)); s_820.bx_.set(t7);  };
        {  let t8 = s_820.by_.get(); let t9 = (t8 + ((T_821.by_.get() - s_820.by_.get()) * kk_825)); s_820.by_.set(t9);  };
        {  let t10 = s_820.wind_.get(); let t11 = (t10 + ((o_819.wind_.get() - s_820.wind_.get()) * (1.0 - m::exp(((-dt_822) * 0.8))))); s_820.wind_.set(t11);  };
        wf_826 = (s_820.wind_.get() / 40.0);
        {  let t12 = s_820.dr_.get(); let t13 = (t12 + (dt_822 * (0.9 + (s_820.wind_.get() * 0.35)))); s_820.dr_.set(t13);  };
        {  let t14 = s_820.sw_.get(); let t15 = (t14 + (dt_822 * (0.7 + (wf_826 * 3.0)))); s_820.sw_.set(t15);  };
        if (storm_824 && (self.rng.next() < (dt_822 * 0.45))) {
            s_820.fl_.set(1.0);;
            s_820.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_820.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_820.fl_.set(m::max(0.0, (s_820.fl_.get() - (dt_822 * 4.5))));;
        {  let t16 = self.f_clamp_2((s_820.sa_.get() + (dt_822 * (if (o_819.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_819.wx_.get() == Sym(133)) || storm_824) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_820.sa_.set(t16); };
        el_827 = s_820.el_.get();
        return { let t17: f64 = t_823; let t18: f64 = dt_822; let t19: R<S7> = s_820.clone(); let t20: f64 = el_827; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_827); let t22: f64 = self.f_clamp_2(((el_827 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_820.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_820.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_827 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_827) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_827 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_820.wind_.get(); let t29: f64 = wf_826; let t30: f64 = s_820.dr_.get(); let t31: f64 = s_820.sw_.get(); let t32: f64 = s_820.fl_.get(); let t33: Sym = o_819.wx_.get(); let t34: bool = ((o_819.wx_.get() == Sym(133)) || storm_824); let t35: bool = (o_819.wx_.get() == Sym(135)); let t36: bool = storm_824; let t37: bool = (o_819.wx_.get() != Sym(136)); let t38: bool = o_819.lights_.get(); let t39: f64 = o_819.haze_.get(); let t40: Sym = o_819.future_.get(); let t41: f64 = s_820.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_one_800(&self, n_5567: f64) -> Ta<f64> {
        let mut r_5568: Ta<f64> = <Ta<f64>>::u();
        r_5568 = Ta::<f64>::new(12.0);
        r_5568.setif(n_5567, 1);;
        return r_5568.clone();
    }

    fn f_setup_801(&self, c_5569: &R<S9>) {
        self.g_s_4965.set({ let t0 = c_5569.st_.get(); let t1 = { let t2: Ta<f64> = self.f_one_800(self.g_pg_4976.get()); let t3: Ta<f64> = self.f_one_800(self.g_pg_4976.get()); let t4: Ta<f64> = self.f_one_800(self.g_pg_4976.get()); let t5: Ta<f64> = Ta::<f64>::new(3.0); let t6: f64 = self.g_pg_4976.get(); let t7: f64 = self.g_T3_4975.get(); let t8: f64 = (99.0 + 1e-9); let t9: f64 = (11.0 + 1e-9); let t10: f64 = 1e-9; let t11: f64 = 0.0; let t12: f64 = 1e-9; let t13: f64 = ((if (self.g_T3_4975.get() == 1.0) { 37.5 } else { ((if (self.g_T3_4975.get() == 0.0) { 20 } else { 54 }) as f64) }) + 1e-9); let t14: f64 = (((if (self.g_T3_4975.get() == 2.0) { 22 } else { (-14) }) as f64) + 1e-9); let t15: f64 = (((if (tr(self.g_T3_4975.get()) || tr(self.g_LITS_4995.getf(self.g_pg_4976.get()))) { 1 } else { 0 }) as f64) + 1e-9); let t16: f64 = (((if (tr(self.g_T3_4975.get()) || tr(self.g_LITS_4995.getf(self.g_pg_4976.get()))) { 1 } else { 0 }) as f64) + 1e-9); let t17: f64 = (self.g_WETS_4994.getf(self.g_pg_4976.get()) + 1e-9); let t18: f64 = (((if (self.g_pg_4976.get() == 9.0) { 1 } else { 0 }) as f64) + 1e-9); let t19: f64 = (((if (self.g_pg_4976.get() == 8.0) { 1 } else { 0 }) as f64) + 1e-9); let t20: f64 = ((if (self.g_pg_4976.get() == 7.0) { 0.9 } else { 0.0 }) + 1e-9); let t21: f64 = (self.g_AMP_4990.getf(self.g_pg_4976.get()) + 1e-9); let t22: f64 = (self.g_WIND_4992.getf(self.g_pg_4976.get()) + 1e-9); let t23: f64 = (self.g_TIDE_4993.getf(self.g_pg_4976.get()) + 1e-9); let t24: f64 = 1e-9; let t25: f64 = ((14.2 + (self.g_pg_4976.get() * 1.37)) + 1e-9); let t26: f64 = (8.0 + 1e-9); let t27: f64 = (60.0 + 1e-9); let t28: f64 = (1.5 + 1e-9); let t29: f64 = (9.0 + 1e-9); let t30: f64 = 0.0; let t31: f64 = 1e-9; let t32: f64 = 0.0; let t33: R<S17> = R::new(S17 { x_: Cell::new(((44.0 + ((self.g_pg_4976.get() % 3.0) * 7.0)) + 1e-9)), n_: Cell::new(self.g_pg_4976.get()) }); let t34: R<S18> = R::new(S18 { on_: Cell::new(0.0), u_: Cell::new(1e-9), w_: Cell::new((9.0 + 1e-9)) }); let t35: Arr<f64> = (if ((self.g_T3_4975.get() == 2.0) && !tr(self.g_HUSH_4996.getf(self.g_pg_4976.get()))) { Arr::<f64>::of(vec![0.45, 0.02]) } else { Arr::<f64>::of(vec![0.0, 0.0]) }); let t36: f64 = (3.0 + 1e-9); let t37: f64 = (1.0 + 1e-9); let t38: f64 = 1e-9; let t45: R<S19> = { let t39: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t40: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t41: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t42: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t43: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t44: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); R::new(S19 { d: [JC::new(t39), JC::new(t40), JC::new(t41), JC::new(t42), JC::new(t43), JC::new(t44)], x: Default::default() }) }; let t52: R<S20> = { let t46: f64 = -9.0; let t47: f64 = -9.0; let t48: f64 = -9.0; let t49: f64 = -9.0; let t50: f64 = -9.0; let t51: f64 = -9.0; R::new(S20 { d: [Cell::new(t46), Cell::new(t47), Cell::new(t48), Cell::new(t49), Cell::new(t50), Cell::new(t51)], x: Default::default() }) }; let t53: f64 = 0.0; let t54: Sym = Sym(1); let t55: f64 = f64::NAN; R::new(S8 { d: [Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t53), Cell::new(t55)], x: Default::default(), v_: JC::new(t2), r_: JC::new(t3), mv_: JC::new(t4), hv_: JC::new(t5), B_: JC::new(t33), H_: JC::new(t34), ln_: JC::new(t35), DF_: JC::new(t45), LV_: JC::new(t52), pk_: Cell::new(t54), sfr_: JC::new(<R<S21>>::u()) }) }; t0.tori2_.set(t1.clone()); t1 });;
        self.g_s_4965.r().hv_.r().setif(self.g_T3_4975.get(), 1);;
    }

    fn f_clamp_719_0(&self, v_5065: f64, a_5066: i64, b_5067: i64) -> f64 {
        return (if (v_5065 < (a_5066 as f64)) { (a_5066 as f64) } else { (if (v_5065 > (b_5067 as f64)) { (b_5067 as f64) } else { v_5065 }) });
    }

    fn f_share_750(&self, v_5191: &Ta<f64>) -> Ta<f64> {
        let mut z_5192: f64 = f64::NAN;
        let mut w_5193: Ta<f64> = <Ta<f64>>::u();
        let mut i_5194: i64 = 0;
        let mut a_5195: f64 = f64::NAN;
        let mut i_2_8321: i64 = 0;
        z_5192 = 0.0;
        w_5193 = Ta::<f64>::new((v_5191.len() as f64));
        i_5194 = 0;;
        'l1: while (i_5194 < v_5191.len()) {
            a_5195 = (if (v_5191.get(i_5194) < 0.005) { 0.0 } else { ((v_5191.get(i_5194) * v_5191.get(i_5194)) * (3.0 - (2.0 * v_5191.get(i_5194)))) });;
            w_5193.set(i_5194, a_5195);;
            z_5192 = (z_5192 + a_5195);;
            i_5194 = i_5194 + 1;
        }
        i_2_8321 = 0;;
        'l2: while (i_2_8321 < v_5191.len()) {
            { let t0 = i_2_8321; let t1 = w_5193.get(t0); let t2 = (t1 / z_5192); w_5193.set(t0, t2);  };
            i_2_8321 = i_2_8321 + 1;
        }
        return w_5193.clone();
    }

    fn f_mixing_802(&self, h_5570: &Ta<f64>) {
        let mut ua_5571: Arr<f64> = <Arr<f64>>::u();
        let mut u_5572: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut id_5573: Sym = Sym(0);
        let mut z_5574: i64 = 0;
        let mut i_5575: i64 = 0;
        let mut j_5576: i64 = 0;
        let mut a_5577: f64 = f64::NAN;
        let mut e_5578: [f64; 3] = <[f64; 3]>::u();
        let mut c0_5579: f64 = f64::NAN;
        let mut c1_5580: f64 = f64::NAN;
        let mut c2_5581: f64 = f64::NAN;
        let mut i_3_8632: i64 = 0;
        let mut a_3_8634: f64 = f64::NAN;
        ua_5571 = Arr::<f64>::of(vec![]);
        u_5572 = Arr::<Arr<[f64; 3]>>::of(vec![]);
        id_5573 = Sym(1);
        z_5574 = 0;;
        'l1: while (z_5574 < 3) {
            if (h_5570.get(z_5574) > 0.0) {
                i_5575 = 0;;
                'l2: while (i_5575 < 12) {
                    if (self.g_w_4970.r().get(i_5575) > 0.0) {
                        a_5577 = (h_5570.get(z_5574) * self.g_w_4970.r().get(i_5575));;
                        let _ = u_5572.push(self.g_PAL_4931.at(z_5574).get(i_5575));
                        let _ = ua_5571.push(a_5577);
                    }
                    i_5575 = i_5575 + 1;
                }
            }
            z_5574 = z_5574 + 1;
        }
        self.g_P_4966.set(R::new(S22 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default(), ord: Ord_::of(vec![]) }));;
        j_5576 = 0;;
        'l3: while (j_5576 < self.g_PN_4930.len()) {
            c0_5579 = { let a_ = { let a_ = 1e-7; c2_5581 = a_; a_ }; c1_5580 = a_; a_ };;
            i_3_8632 = 0;;
            'l4: while (i_3_8632 < u_5572.len()) {
                a_3_8634 = ua_5571.get(i_3_8632);;
                e_5578 = u_5572.at(i_3_8632).get(j_5576);;
                c0_5579 = (c0_5579 + (e_5578[0] * a_3_8634));;
                c1_5580 = (c1_5580 + (e_5578[1] * a_3_8634));;
                c2_5581 = (c2_5581 + (e_5578[2] * a_3_8634));;
                i_3_8632 = i_3_8632 + 1;
            }
            self.g_P_4966.r().ds(self.g_PN_4930.get(j_5576), Arr::<f64>::of(vec![c0_5579, c1_5580, c2_5581]));;
            j_5576 = j_5576 + 1;
        }
    }

    fn f_by_748(&self, A_5185: &Arr<f64>) -> f64 {
        let mut z_5186: f64 = f64::NAN;
        let mut i_5187: i64 = 0;
        z_5186 = 0.0;
        i_5187 = 0;
        'l1: while (i_5187 < 12) {
            z_5186 = (z_5186 + (A_5185.get(i_5187) * self.g_w_4970.r().get(i_5187)));;
            i_5187 = i_5187 + 1;
        }
        return z_5186;
    }

    fn f_clamp_719_1(&self, v_5065: f64, a_5066: f64, b_5067: f64) -> f64 {
        return (if (v_5065 < a_5066) { a_5066 } else { (if (v_5065 > b_5067) { b_5067 } else { v_5065 }) });
    }

    fn f_go_749_0(&self, key_5188: Sym, to_5189: f64, sp_5190: f64) -> f64 {
        { let t0 = self.g_s_4965.get(); let t1 = key_5188; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_719_1((to_5189 - self.g_s_4965.r().dg(key_5188)), ((-sp_5190) * self.g_dt_4969.get()), (sp_5190 * self.g_dt_4969.get()))); t0.ds(t1, t3);  };
        return self.g_s_4965.r().dg(key_5188);
    }

    fn f_go_749_1(&self, key_5188: Sym, to_5189: i64, sp_5190: f64) -> f64 {
        { let t0 = self.g_s_4965.get(); let t1 = key_5188; let t2 = t0.dg(t1); let t3 = (t2 + self.f_clamp_719_1(((to_5189 as f64) - self.g_s_4965.r().dg(key_5188)), ((-sp_5190) * self.g_dt_4969.get()), (sp_5190 * self.g_dt_4969.get()))); t0.ds(t1, t3);  };
        return self.g_s_4965.r().dg(key_5188);
    }

    fn f_idn_589(&self, s_3738: Sym) -> f64 {
        let mut i_3739: i64 = 0;
        let mut h_3740: f64 = f64::NAN;
        h_3740 = 7.0;
        i_3739 = 0;;
        'l1: while (i_3739 < self.st.len(s_3738)) {
            h_3740 = (((h_3740 * 31.0) + self.st.code_at(s_3738, (i_3739 as f64))) % 9973.0);;
            i_3739 = i_3739 + 1;
        }
        return h_3740;
    }

    fn f_make_595(&self, c_3782: &R<S24>) -> R<S21> {
        let mut f_3783: R<S21> = <R<S21>>::u();
        f_3783 = R::new(S21 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3782.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3782.tint_.get().is_nan()) { 0.45 } else { c_3782.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3782.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3782.rain_.get().is_nan()) { 1.0 } else { c_3782.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3782.ground_.get(); if tr(t7) { t7 } else { c_3782.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3782.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3782.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3782.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3782.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3782.haze_.get().is_nan()) { 0.2 } else { c_3782.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3782.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3782.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3782.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3782.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3782.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3782.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3782.flash_.get().is_nan()) { 1.0 } else { c_3782.flash_.get() })), top_: Cell::new((if (c_3782.top_.get().is_nan()) { 1.0 } else { c_3782.top_.get() })), pt_: Cell::new(0.0) });
        f_3783.sy_.set(((f_3783.base_.get() - f_3783.top_.get()) / 29.0));;
        f_3783.sa_.set(m::min((f_3783.sy_.get() * 1.08), 1.0));;
        if !f_3783.free_.get().some() {
            f_3783.free_.set([f_3783.x0_.get(), f_3783.x1_.get()]);;
        }
        f_3783.sx_.set((if (c_3782.size_.get() == Sym(146)) { 1.0 } else { (if (c_3782.size_.get() == Sym(147)) { 0.66 } else { (if (c_3782.size_.get() == Sym(148)) { 0.42 } else { ((c_3782.size_.get().some() || tr(m::min(1.0, (f_3783.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3783.sx_.set(m::max(f_3783.sx_.get(), (((f_3783.x1_.get() - f_3783.x0_.get()) + 12.0) / 148.0)));;
        return f_3783.clone();
    }

    fn f_cl_590_0(&self, v_3741: f64, a_3742: f64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_hs_588_0(&self, a_3735: f64, b_3736: i64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + ((b_3736 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_deal_597(&self, b_3796: i64, K_3788: i64, id_3784: f64) -> Arr<f64> {
        let mut i_3797: i64 = 0;
        let mut j_3798: i64 = 0;
        let mut v_3799: f64 = f64::NAN;
        let mut o_3800: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7715: i64 = 0;
        o_3800 = Arr::<f64>::of(vec![]);
        i_3797 = 0;;
        'l1: while (i_3797 < K_3788) {
            let _ = o_3800.push((i_3797 as f64));
            i_3797 = i_3797 + 1;
        }
        i_2_7715 = (K_3788 - 1);;
        'l2: while (i_2_7715 > 0) {
            j_3798 = i64f(m::floor((self.f_hs_588_0((id_3784 + ((b_3796 * 17) as f64)), i_2_7715) * ((i_2_7715 + 1) as f64))));;
            v_3799 = o_3800.get(i_2_7715);;
            o_3800.set(i_2_7715, o_3800.get(j_3798));;
            o_3800.set(j_3798, v_3799);;
            i_2_7715 = i_2_7715 - 1;
        }
        return o_3800.clone();
    }

    fn f_hs_588_1(&self, a_3735: f64, b_3736: f64) -> f64 {
        let mut n_3737: f64 = f64::NAN;
        n_3737 = (m::sin((((a_3735 * 127.1) + (b_3736 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3737 - (i64f(m::floor(n_3737)) as f64));
    }

    fn f_pick_596(&self, id_3784: f64, n_3785: f64, only_3786: Sym) -> f64 {
        let mut L_3787: Sym = Sym(0);
        let mut K_3788: i64 = 0;
        let mut b_3789: i64 = 0;
        let mut i_3790: i64 = 0;
        let mut o_3791: Arr<f64> = <Arr<f64>>::u();
        let mut p_3792: f64 = f64::NAN;
        let mut v_3793: Sym = Sym(0);
        let mut V_3794: Arr<f64> = <Arr<f64>>::u();
        L_3787 = { let t0 = only_3786; if t0.some() { t0 } else { Sym(149) } };
        K_3788 = self.st.len(L_3787);
        b_3789 = i64f(m::floor((n_3785 / (K_3788 as f64))));
        V_3794 = Arr::<f64>::of(vec![]);
        o_3791 = (if (K_3788 == 2) { Arr::<f64>::of(vec![(id_3784 % 2.0), (1.0 - (id_3784 % 2.0))]) } else { self.f_deal_597(b_3789, K_3788, id_3784) });;
        if ((K_3788 > 2) && (b_3789 > 0)) {
            p_3792 = (self.f_deal_597((b_3789 - 1), K_3788, id_3784)).get((K_3788 - 1));;
            if same(o_3791.get(0), p_3792) {
                o_3791.set(0, o_3791.get(1));;
                o_3791.set(1, p_3792);;
            }
        }
        v_3793 = self.st.char_at(L_3787, o_3791.getf((n_3785 - ((b_3789 * K_3788) as f64))));;
        i_3790 = 0;;
        'l1: while (i_3790 < 11) {
            if (self.st.char_at(self.g_DATA_3702.at(i_3790).n_.get(), 0.0) == v_3793) {
                let _ = V_3794.push((i_3790 as f64));
            }
            i_3790 = i_3790 + 1;
        }
        return V_3794.clone().getf((((b_3789 + i64f(m::floor((self.f_hs_588_1(id_3784, self.st.code_at(v_3793, 0.0)) * (V_3794.len() as f64))))) as f64) % (V_3794.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3741: f64, a_3742: i64, b_3743: i64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_cl_590_2(&self, v_3741: f64, a_3742: f64, b_3743: i64) -> f64 {
        return (if (v_3741 < a_3742) { a_3742 } else { (if (v_3741 > (b_3743 as f64)) { (b_3743 as f64) } else { v_3741 }) });
    }

    fn f_nz_591(&self, x_3744: f64, y_3745: f64) -> f64 {
        let l_g_NZ_3708 = self.g_NZ_3708.sl();
        let mut i_3746: i64 = 0;
        let mut j_3747: i64 = 0;
        let mut f_3748: f64 = f64::NAN;
        let mut g_3749: f64 = f64::NAN;
        let mut a_3750: i64 = 0;
        let mut b_3751: i64 = 0;
        let mut j_2_7699: i64 = 0;
        let mut f_2_7700: f64 = f64::NAN;
        let mut g_2_7701: f64 = f64::NAN;
        i_3746 = i64f(m::floor(x_3744));
        j_3747 = i64f(m::floor(y_3745));
        f_3748 = (x_3744 - (i_3746 as f64));
        g_3749 = (y_3745 - (j_3747 as f64));
        f_2_7700 = ((f_3748 * f_3748) * (3.0 - (2.0 * f_3748)));;
        g_2_7701 = ((g_3749 * g_3749) * (3.0 - (2.0 * g_3749)));;
        a_3750 = i32i(i32i((i32i(j_3747) & i32i(63))) << (6 & 31));;
        b_3751 = i32i(i32i((i32i((j_3747 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7699 = (i32i((i_3746 + 1)) & i32i(63));;
        i_3746 = (i32i(i_3746) & i32i(63));;
        return ((((l_g_NZ_3708.get((a_3750 + i_3746)) * (1.0 - f_2_7700)) + (l_g_NZ_3708.get((a_3750 + j_2_7699)) * f_2_7700)) * (1.0 - g_2_7701)) + (((l_g_NZ_3708.get((b_3751 + i_3746)) * (1.0 - f_2_7700)) + (l_g_NZ_3708.get((b_3751 + j_2_7699)) * f_2_7700)) * g_2_7701));
    }

    fn f_cl_590_3(&self, v_3741: f64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < (a_3742 as f64)) { (a_3742 as f64) } else { (if (v_3741 > b_3743) { b_3743 } else { v_3741 }) });
    }

    fn f_fit_598(&self, f_3801: &R<S21>) {
        let mut k_3802: R<S4> = <R<S4>>::u();
        let mut M_3803: R<S3> = <R<S3>>::u();
        let mut v1_3804: f64 = f64::NAN;
        let mut v2_3805: f64 = f64::NAN;
        let mut v3_3806: f64 = f64::NAN;
        let mut u_3807: f64 = f64::NAN;
        let mut sx_3808: f64 = f64::NAN;
        let mut sy_3809: f64 = f64::NAN;
        let mut w_3810: i64 = 0;
        let mut h_3811: i64 = 0;
        let mut s_3812: i64 = 0;
        let mut fl_3813: bool = false;
        let mut x_3814: i64 = 0;
        let mut y_3815: i64 = 0;
        let mut i_3816: i64 = 0;
        let mut j_3817: i64 = 0;
        let mut a_3818: f64 = f64::NAN;
        let mut b_3819: f64 = f64::NAN;
        let mut c_3820: f64 = f64::NAN;
        let mut d_3821: f64 = f64::NAN;
        let mut e_3822: f64 = f64::NAN;
        let mut g_3823: i64 = 0;
        let mut p_3824: f64 = f64::NAN;
        let mut q_3825: f64 = f64::NAN;
        let mut A_3826: Ta<f32> = <Ta<f32>>::u();
        let mut H_3827: Ta<f32> = <Ta<f32>>::u();
        let mut U_3828: Ta<f32> = <Ta<f32>>::u();
        let mut m_3829: R<S25> = <R<S25>>::u();
        let mut cw_3830: f64 = f64::NAN;
        let mut lo_3831: f64 = f64::NAN;
        let mut hi_3832: f64 = f64::NAN;
        let mut ma_3833: f64 = f64::NAN;
        let mut mb_3834: f64 = f64::NAN;
        let mut y_2_7718: i64 = 0;
        let mut y_3_7719: i64 = 0;
        let mut y_4_7720: i64 = 0;
        let mut y_5_7721: i64 = 0;
        let mut y_6_7722: i64 = 0;
        let mut x_3_7724: i64 = 0;
        let mut x_4_7725: i64 = 0;
        let mut x_5_7726: i64 = 0;
        let mut d_3_7728: f64 = f64::NAN;
        let mut c_3_7730: i64 = 0;
        let mut c_4_7731: i64 = 0;
        let mut c_5_7732: i64 = 0;
        let mut b_3_7734: f64 = f64::NAN;
        let mut a_3_7736: f64 = f64::NAN;
        let mut a_4_7737: f64 = f64::NAN;
        let mut i_3_7739: i64 = 0;
        let mut i_4_7740: i64 = 0;
        let mut i_5_7741: i64 = 0;
        let mut p_3_7743: i64 = 0;
        let mut p_4_7744: f64 = f64::NAN;
        let mut j_3_7746: i64 = 0;
        let mut j_4_7747: i64 = 0;
        let mut q_3_7749: i64 = 0;
        let mut q_4_7750: f64 = f64::NAN;
        let mut g_3_7752: i64 = 0;
        let mut g_4_7753: f64 = f64::NAN;
        let mut g_5_7754: f64 = f64::NAN;
        let mut g_6_7755: f64 = f64::NAN;
        let mut g_7_7756: f64 = f64::NAN;
        let mut g_8_7757: f64 = f64::NAN;
        let mut e_3_7759: f64 = f64::NAN;
        let mut e_4_7760: R<S26> = <R<S26>>::u();
        let mut hi_3_7763: f64 = f64::NAN;
        let mut lo_3_7765: f64 = f64::NAN;
        k_3802 = self.g_DATA_3702.getf(f_3801.kind_.get());
        M_3803 = self.f_open_592(f_3801.kind_.get());
        v1_3804 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 1);
        v2_3805 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 2);
        v3_3806 = self.f_hs_588_0((f_3801.id_.get() + (f_3801.storm_.get() * 3.0)), 4);
        sx_3808 = ((if tr(k_3802.c_.get()) { f_3801.sx_.get() } else { f_3801.sa_.get() }) * (1.0 + (0.07 * v1_3804)));
        sy_3809 = (f_3801.sy_.get() * (0.95 + (0.07 * v2_3805)));
        w_3810 = i64f(m::ceil((148.0 * sx_3808)));
        h_3811 = i64f(m::ceil((40.0 * sy_3809)));
        s_3812 = (w_3810 + 2);
        fl_3813 = (f_3801.light_.get() > 0.0);
        A_3826 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        H_3827 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        U_3828 = Ta::<f32>::new(((s_3812 * (h_3811 + 2)) as f64));
        cw_3830 = (f_3801.x1_.get() - f_3801.x0_.get());
        y_3815 = 0;;
        'l1: while (y_3815 < h_3811) {
            x_3814 = 0;;
            'l2: while (x_3814 < w_3810) {
                a_3818 = { let a_ = { let a_ = { let a_ = 0.0; d_3821 = a_; a_ }; c_3820 = a_; a_ }; b_3819 = a_; a_ };;
                i_3816 = i64f(m::floor(((y_3815 as f64) / sy_3809)));;
                'l3: loop {
                    p_3824 = (m::min(((i_3816 + 1) as f64), (((y_3815 + 1) as f64) / sy_3809)) - m::max((i_3816 as f64), ((y_3815 as f64) / sy_3809)));;
                    if ((i_3816 < 40) && (p_3824 > 0.0)) {
                        j_3817 = i64f(m::floor(((x_3814 as f64) / sx_3808)));;
                        'l4: loop {
                            q_3825 = (m::min(((j_3817 + 1) as f64), (((x_3814 + 1) as f64) / sx_3808)) - m::max((j_3817 as f64), ((x_3814 as f64) / sx_3808)));;
                            if ((j_3817 < 148) && (q_3825 > 0.0)) {
                                g_3823 = ((i_3816 * 148) + (if fl_3813 { ((148 - 1) - j_3817) } else { j_3817 }));;
                                e_3822 = (((p_3824 * q_3825) * (M_3803.A_.r().geti(g_3823) as f64)) / 3.0);;
                                a_3818 = (a_3818 + e_3822);;
                                b_3819 = (b_3819 + (e_3822 * (M_3803.H_.r().geti(g_3823) as f64)));;
                                c_3820 = (c_3820 + (e_3822 * (M_3803.U_.r().geti(g_3823) as f64)));;
                                d_3821 = (d_3821 + (p_3824 * q_3825));;
                            }
                            j_3817 = j_3817 + 1;
                            if !(((j_3817 as f64) < (((x_3814 + 1) as f64) / sx_3808))) { break; }
                        }
                    }
                    i_3816 = i_3816 + 1;
                    if !(((i_3816 as f64) < (((y_3815 + 1) as f64) / sy_3809))) { break; }
                }
                g_3_7752 = ((((y_3815 + 1) * s_3812) + x_3814) + 1);;
                if (a_3818 > 0.0) {
                    A_3826.set(g_3_7752, (a_3818 / d_3821));;
                    H_3827.set(g_3_7752, ((b_3819 / a_3818) / 15.0));;
                    U_3828.set(g_3_7752, ((c_3820 / a_3818) / 15.0));;
                }
                x_3814 = x_3814 + 1;
            }
            y_3815 = y_3815 + 1;
        }
        e_3_7759 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3808))));;
        if (e_3_7759 > 1.01) {
            i_3_7739 = 0;;
            'l5: while (i_3_7739 < A_3826.len()) {
                { let t0 = i_3_7739; let t1 = self.f_cl_590_1((0.45 + ((H_3827.get(i_3_7739) - 0.45) * e_3_7759)), 0, 1); H_3827.set(t0, t1); };
                { let t2 = i_3_7739; let t3 = self.f_cl_590_1((0.4 + ((U_3828.get(i_3_7739) - 0.4) * e_3_7759)), 0, 1); U_3828.set(t2, t3); };
                i_3_7739 = i_3_7739 + 1;
            }
        }
        m_3829 = {  let t4 = R::new(S25 { w_: Cell::new((w_3810 as f64)), h_: Cell::new((h_3811 as f64)), sx_: Cell::new(sx_3808), sy_: Cell::new(sy_3809), A_: JC::new(A_3826.clone()), H_: JC::new(H_3827.clone()), U_: JC::new(U_3828.clone()), a_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), t_: JC::new(Ta::<f32>::new(((w_3810 * h_3811) as f64))), by_: JC::new(Ta::<i16>::new((w_3810 as f64))), ty_: JC::new(Ta::<i16>::new((w_3810 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3810 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3811 as f64))), rn_: JC::new(k_3802.r_.get()), fl_: Cell::new(fl_3813), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3801.m_.set(t4.clone()); t4 };;
        x_3_7724 = 0;;
        'l6: while (x_3_7724 < w_3810) {
            { let t8 = m_3829.by_.get(); let t9 = x_3_7724; let t10 = { let t5 = m_3829.ty_.get(); let t6 = x_3_7724; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7718 = 0;;
            'l7: while (y_2_7718 < h_3811) {
                if (A_3826.get(((((y_2_7718 + 1) * s_3812) + x_3_7724) + 1)) > 0.6) {
                    if (m_3829.ty_.r().geti(x_3_7724) < 0) {
                        m_3829.ty_.r().seti(x_3_7724, y_2_7718);;
                    }
                    m_3829.by_.r().seti(x_3_7724, y_2_7718);;
                }
                y_2_7718 = y_2_7718 + 1;
            }
            x_3_7724 = x_3_7724 + 1;
        }
        ma_3833 = 0.0;
        mb_3834 = 0.0;
        m_3829.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3829.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_7740 = 0;;
        'l8: while (i_4_7740 < 2) {
            c_3_7730 = 0;; y_3_7719 = 1;;
            'l9: while (y_3_7719 <= h_3811) {
                if (A_3826.get(((y_3_7719 * s_3812) + (if (i_4_7740 != 0) { (w_3810 - 1) } else { 2 }))) > 0.5) {
                    c_3_7730 = c_3_7730 + 1;
                }
                y_3_7719 = y_3_7719 + 1;
            }
            q_3_7749 = i64f({ let t11 = m_3829.L_.get(); let t12 = i_4_7740; let t13 = ((if (tr(k_3802.c_.get()) && ((c_3_7730 as f64) > (3.0 * sy_3809))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3808 * 1.1))) * self.f_cl_590_2((((c_3_7730 as f64) / 17.0) / sy_3809), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7760 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_7749 * h_3811) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7749 * h_3811) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7749 * h_3811) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7749 as f64))) });;
            let _ = m_3829.en_.r().push(e_4_7760.clone());
            d_3_7728 = (((f_3801.storm_.get() * 5.0) + (f_3801.id_.get() % 97.0)) + ((i_4_7740 * 40) as f64));;
            x_4_7725 = 0;;
            'l10: while (x_4_7725 < q_3_7749) {
                u_3807 = (((x_4_7725 as f64) + 0.5) / (q_3_7749 as f64));;
                j_3_7746 = (w_3810 - 1).min((3 + i64f(m::round(((x_4_7725 as f64) * 1.35)))));;
                if (i_4_7740 != 0) {
                    j_3_7746 = ((w_3810 - 1) - j_3_7746);;
                }
                g_4_7753 = m::max(0.0, (1.0 - (1.12 * u_3807)));;
                a_3_7736 = self.f_cl_590_2((m::pow(g_4_7753, 0.95) * (1.0 + ((0.55 * u_3807) * ((self.f_nz_591(((((x_4_7725 as f64) * 0.17) / sx_3808) + d_3_7728), 3.0) * 2.0) + self.f_nz_591(((((x_4_7725 as f64) * 0.45) / sx_3808) + d_3_7728), 9.0))))), 0.05, 1);;
                a_4_7737 = (1.0 - ((1.0 - a_3_7736) * m::min(1.0, ((x_4_7725 as f64) / 3.0))));;
                b_3_7734 = (((25.5 - (4.0 * u_3807)) + (3.0 * self.f_nz_591(((((x_4_7725 as f64) * 0.09) / sx_3808) + d_3_7728), 20.0))) * sy_3809);;
                lo_3831 = { let a_ = -1.0; hi_3832 = a_; a_ };;
                y_4_7720 = (h_3811 - 1);;
                'l11: while (y_4_7720 >= 0) {
                    if (A_3826.get(((((y_4_7720 + 1) * s_3812) + j_3_7746) + 1)) > 0.5) {
                        if (hi_3832 < 0.0) {
                            hi_3832 = (y_4_7720 as f64);;
                        }
                        lo_3831 = (y_4_7720 as f64);;
                    } else {
                        if ((hi_3832 >= 0.0) && ((lo_3831 - (y_4_7720 as f64)) > (1.5 * sy_3809))) {
                            break 'l11;
                        }
                    }
                    y_4_7720 = y_4_7720 - 1;
                }
                if ((x_4_7725 != 0) && (hi_3832 >= 0.0)) {
                    lo_3831 = (ma_3833 + ((lo_3831 - ma_3833) * 0.25));;
                    hi_3832 = (mb_3834 + ((hi_3832 - mb_3834) * 0.25));;
                } else {
                    if (x_4_7725 != 0) {
                        lo_3831 = ma_3833;;
                        hi_3832 = mb_3834;;
                    }
                }
                ma_3833 = lo_3831;;
                mb_3834 = hi_3832;;
                e_4_7760.m_.r().set(x_4_7725, (0.85 * m::min(1.0, (((x_4_7725 + 1) as f64) / 4.0))));;
                y_5_7721 = 0;;
                'l12: while (y_5_7721 < h_3811) {
                    'c12: {
                        g_5_7754 = (b_3_7734 + ((((y_5_7721 as f64) + 0.5) - b_3_7734) / (if ((y_5_7721 as f64) < b_3_7734) { a_4_7737 } else { (0.2 + (0.8 * a_4_7737)) })));;
                        p_3_7743 = i64f(m::floor(g_5_7754));;
                        if (((p_3_7743 < 0) && (k_3802.c_.get() == 2.0)) && (p_3_7743 > (-5))) {
                            p_3_7743 = 0;;
                        }
                        c_4_7731 = ((y_5_7721 * q_3_7749) + x_4_7725);;
                        if ((p_3_7743 < 0) || (p_3_7743 >= h_3811)) {
                            e_4_7760.k_.r().seti(c_4_7731, 0);;
                            break 'c12;
                        }
                        e_4_7760.p_.r().seti(c_4_7731, ((p_3_7743 * w_3810) + j_3_7746));;
                        g_6_7755 = ((0.5 + (self.f_nz_591((((((x_4_7725 as f64) * 0.1) / sx_3808) + ((y_5_7721 as f64) * 0.05)) + d_3_7728), ((((y_5_7721 as f64) * 0.62) / sy_3809) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7725 as f64) * 0.31) / sx_3808) + d_3_7728), ((((y_5_7721 as f64) * 0.9) / sy_3809) + 31.0)) * 0.45));;
                        { let t14 = e_4_7760.k_.get(); let t15 = c_4_7731; let t16 = self.f_cl_590_1((((g_6_7755 + 0.62) - ((1.25 * u_3807) * m::sqrt(u_3807))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7743 as f64) < (lo_3831 - 1.0)) {
                            { let t17 = e_4_7760.k_.get(); let t18 = c_4_7731; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7725 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7756 = self.f_cl_590_1((((p_3_7743 as f64) - lo_3831) / m::max(1.0, (hi_3832 - lo_3831))), 0, 1);;
                        { let t21 = e_4_7760.v_.get(); let t22 = c_4_7731; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7756)) + (0.4 * self.f_nz_591(((((x_4_7725 as f64) * 0.13) / sx_3808) + d_3_7728), ((((y_5_7721 as f64) * 0.3) / sy_3809) + 50.0)))) + ((if ((((if (i_4_7740 != 0) { 1 } else { (-1) }) as f64) * f_3801.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3807 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7721 = y_5_7721 + 1;
                }
                x_4_7725 = x_4_7725 + 1;
            }
            i_4_7740 = i_4_7740 + 1;
        }
        m_3829.F_.set(Ta::<f32>::new(((w_3810 * h_3811) as f64)));;
        i_5_7741 = 0;;
        'l13: while (i_5_7741 < 2) {
            if !tr(m_3829.L_.r().get(i_5_7741)) {
                y_6_7722 = 0;;
                'l14: while (y_6_7722 < h_3811) {
                    'c14: {
                        x_5_7726 = 0;;
                        'l15: while ((x_5_7726 < w_3810) && (A_3826.get((((y_6_7722 + 1) * s_3812) + (if (i_5_7741 != 0) { (w_3810 - x_5_7726) } else { (x_5_7726 + 1) }))) < 0.3)) {
                            m_3829.F_.r().seti(((y_6_7722 * w_3810) + (if (i_5_7741 != 0) { ((w_3810 - 1) - x_5_7726) } else { x_5_7726 })), 1);;
                            x_5_7726 = x_5_7726 + 1;
                        }
                        if (x_5_7726 >= w_3810) {
                            break 'c14;
                        }
                        j_4_7747 = 0;;
                        'l16: while ((j_4_7747 < 26) && ((x_5_7726 + j_4_7747) < w_3810)) {
                            c_5_7732 = (if (i_5_7741 != 0) { (((w_3810 - 1) - x_5_7726) - j_4_7747) } else { (x_5_7726 + j_4_7747) });;
                            g_8_7757 = ((0.45 + (self.f_nz_591(((((c_5_7732 as f64) * 0.09) / sx_3808) + ((i_5_7741 * 40) as f64)), ((((y_6_7722 as f64) * 0.34) / sy_3809) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7732 as f64) * 0.3) / sx_3808), ((((y_6_7722 as f64) * 0.8) / sy_3809) + 90.0)) * 0.35));;
                            { let t24 = m_3829.F_.get(); let t25 = ((y_6_7722 * w_3810) + c_5_7732); let t26 = m::max(m_3829.F_.r().get(((y_6_7722 * w_3810) + c_5_7732)), (1.0 - self.f_cl_590_1((((j_4_7747 as f64) - (sx_3808 * ((6.5 * self.f_cl_590_3(g_8_7757, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7722 as f64) / sy_3809) - 25.5) - (2.0 * self.f_nz_591((((c_5_7732 as f64) * 0.1) / sx_3808), 7.0)))))) * self.f_cl_590_1(((((y_6_7722 as f64) / sy_3809) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7747 = j_4_7747 + 1;
                        }
                    }
                    y_6_7722 = y_6_7722 + 1;
                }
            }
            i_5_7741 = i_5_7741 + 1;
        }
        m_3829.c_.set(k_3802.c_.get());;
        p_4_7744 = ((if fl_3813 { (148.0 - (k_3802.f_.get() + 10.0)) } else { (k_3802.f_.get() + 10.0) }) * sx_3808);;
        q_4_7750 = (f_3801.free_.get()[1] - f_3801.free_.get()[0]);;
        f_3801.rest_.set(((((f_3801.free_.get()[0] + f_3801.free_.get()[1]) / 2.0) - p_4_7744) + (((v3_3806 - 0.5) * q_4_7750) * 0.4)));;
        lo_3_7765 = ((f_3801.x1_.get() - (w_3810 as f64)) + 4.0);;
        hi_3_7763 = (f_3801.x0_.get() - 4.0);;
        if !tr(k_3802.c_.get()) {
            lo_3_7765 = { let a_ = f_3801.rest_.get(); hi_3_7763 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3801.rest_.get(), lo_3_7765, hi_3_7763))) as f64); f_3801.rest_.set(t27); };
        m_3829.Y_.set((i64f(m::round(((f_3801.base_.get() - (30.0 * sy_3809)) + ((v2_3805 - 0.5) * 1.6)))) as f64));;
        f_3801.row_.set(0.0);;
        f_3801.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3741: i64, a_3742: i64, b_3743: f64) -> f64 {
        return (if (v_3741 < a_3742) { (a_3742 as f64) } else { (if ((v_3741 as f64) > b_3743) { b_3743 } else { (v_3741 as f64) }) });
    }

    fn f_step_599(&self, f_3835: &R<S21>, w_3836: f64, t_3837: f64) -> R<S21> {
        let mut dt_3838: f64 = f64::NAN;
        let mut u_3839: f64 = f64::NAN;
        let mut i_3840: f64 = f64::NAN;
        let mut p_3841: f64 = f64::NAN;
        let mut a_3842: f64 = f64::NAN;
        let mut m_3843: R<S25> = <R<S25>>::u();
        let mut k_3844: f64 = f64::NAN;
        let mut x_3845: f64 = f64::NAN;
        let mut n_3846: f64 = f64::NAN;
        let mut w_2_7766: f64 = f64::NAN;
        let mut p_2_7767: i64 = 0;
        let mut p_3_7768: f64 = f64::NAN;
        let mut p_4_7769: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7770: i64 = 0;
        let mut a_3_7771: f64 = f64::NAN;
        let mut u_2_7772: f64 = f64::NAN;
        let mut u_3_7773: f64 = f64::NAN;
        let mut u_4_7774: f64 = f64::NAN;
        let mut i_3_7776: i64 = 0;
        let mut k_3_7778: f64 = f64::NAN;
        let mut k_4_7779: f64 = f64::NAN;
        dt_3838 = (t_3837 - f_3835.t_.get());
        f_3835.t_.set(t_3837);;
        if !((dt_3838 > 0.0) && (dt_3838 < 0.3)) {
            dt_3838 = (if (dt_3838 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7766 = self.f_cl_590_0(w_3836, 0.0, 1.0);;
        if !tr(f_3835.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3835.w_.set(t2); t2 }; f_3835.bolt_.set(t1); t1 }; f_3835.flash_.set(t0); };
            if (w_2_7766 < 0.004) {
                f_3835.born_.set(1.0);;
                return f_3835.clone();
            }
            f_3835.on_.set(1.0);;
            {  let t3 = f_3835.storm_.get(); let n_ = t3 + 1.0; f_3835.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3835.id_.get(), f_3835.storm_.get(), f_3835.only_.get()); f_3835.kind_.set(t4); };
            f_3835.side_.set(1.0);;
            f_3835.clk_.set(1e-9);;
            f_3835.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3835.id_.get(), f_3835.storm_.get()) * 1.6)); f_3835.tb_.set(t5); };
            f_3835.ub_.set(9.01);;
            f_3835.bid_.set(-1.0);;
            f_3835.u_.set((if tr(f_3835.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7766) + 1e-9) }));;
            self.f_fit_598(&f_3835);
        }
        m_3843 = f_3835.m_.get();;
        f_3835.born_.set(1.0);;
        p_3841 = (1.0 - w_2_7766);;
        a_3842 = (dt_3838 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3841 - f_3835.u_.get()))))), ((0.03 + (0.7 * (if (f_3835.side_.get() > 0.0) { (1.03 - f_3835.u_.get()) } else { (f_3835.u_.get() + 0.02) }))) + (if (f_3835.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3835.u_.set((if (p_3841 > f_3835.u_.get()) { m::min(p_3841, (f_3835.u_.get() + a_3842)) } else { m::max(p_3841, (f_3835.u_.get() - a_3842)) }));;
        f_3835.w_.set(w_2_7766);;
        u_3839 = self.f_cl_590_1(((f_3835.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3839 >= 0.999) && (w_2_7766 < 0.004)) {
            f_3835.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3835.bolt_.set(t7); t7 }; f_3835.flash_.set(t6); };
            return f_3835.clone();
        }
        f_3835.sl_.set(u_3839);;
        if (u_3839 == 0.0) {
            f_3835.side_.set(-1.0);;
        }
        n_3846 = (f_3835.from_.get() * f_3835.side_.get());;
        f_3835.X_.set(((f_3835.rest_.get() + (if (n_3846 < 0.0) { ((-u_3839) * ((((f_3835.rest_.get() + m_3843.w_.get()) + m_3843.L_.r().get(1)) - f_3835.x0_.get()) + 1.0)) } else { (u_3839 * (((f_3835.x1_.get() - f_3835.rest_.get()) + m_3843.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3839) * 1.8) * m::sin(((t_3837 * 0.045) + f_3835.id_.get())))));;
        if ((w_2_7766 > 0.8) && (u_3839 < 0.2)) {
            {  let t8 = f_3835.clk_.get(); let t9 = (t8 + dt_3838); f_3835.clk_.set(t9);  };
        }
        {  let t10 = f_3835.ub_.get(); let t11 = (t10 + dt_3838); f_3835.ub_.set(t11);  };
        if (((f_3835.clk_.get() >= f_3835.tb_.get()) && (w_2_7766 > 0.8)) && (u_3839 < 0.2)) {
            i_3840 = ((f_3835.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3835.id_.get() + 5.0), f_3835.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3835.tb_.get(); let t13 = (t12 + self.g_GAP_3712.getf(i_3840)); f_3835.tb_.set(t13);  };
            f_3835.bs_.set(i_3840);;
            f_3835.ub_.set(0.0);;
            k_3844 = f_3835.last_.get();;
            a_2_7770 = 0;;
            'l1: while (a_2_7770 < 6) {
                x_3845 = (0.08 + (0.84 * self.f_hs_588_1(((f_3835.id_.get() + (f_3835.storm_.get() * 7.0)) + ((a_2_7770 * 3) as f64)), f_3835.nb_.get())));;
                if (m::abs((x_3845 - k_3844)) > 0.2) {
                    p_2_7767 = i64f(m::round(((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))) - f_3835.X_.get())));;
                    if (((p_2_7767 > 0) && ((p_2_7767 as f64) < m_3843.w_.get())) && (((m_3843.by_.r().geti(p_2_7767) - m_3843.ty_.r().geti(p_2_7767)) as f64) > (5.0 * m_3843.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7770 = a_2_7770 + 1;
            }
            f_3835.last_.set(x_3845);;
            f_3835.px_.set((f_3835.x0_.get() + (x_3845 * (f_3835.x1_.get() - f_3835.x0_.get()))));;
            p_3_7768 = self.f_cl_590_4(i64f(m::round((f_3835.px_.get() - f_3835.X_.get()))), 0, (m_3843.w_.get() - 1.0));;
            {  let t14 = (if (m_3843.by_.r().getif(p_3_7768) < 0) { (f_3835.base_.get() - (8.0 * m_3843.sy_.get())) } else { ((m_3843.Y_.get() + (m_3843.ty_.r().getif(p_3_7768) as f64)) + (((m_3843.by_.r().getif(p_3_7768) - m_3843.ty_.r().getif(p_3_7768)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3835.nb_.get(), f_3835.id_.get()))))) }); f_3835.py_.set(t14); };
            {  let t15 = f_3835.nb_.get(); let n_ = t15 + 1.0; f_3835.nb_.set(n_);  };
        }
        a_3_7771 = 0.0;;
        f_3835.bolt_.set(1e-9);;
        if (f_3835.ub_.get() < 2.4) {
            p_4_7769 = self.g_PUL_3714.getf(((((f_3835.nb_.get() * 2.0) + f_3835.id_.get()) + f_3835.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                p_4_7769 = self.g_PUL_3714.get(((i32f(f_3835.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7776 = 0;;
            'l2: while (i_3_7776 < p_4_7769.len()) {
                'c2: {
                    u_2_7772 = (f_3835.ub_.get() - p_4_7769.at(i_3_7776)[0]);;
                    if (u_2_7772 < 0.0) {
                        break 'c2;
                    }
                    u_3_7773 = ((if (u_2_7772 < 0.07) { (u_2_7772 / 0.07) } else { m::exp(((-(u_2_7772 - 0.07)) * 4.2)) }) * p_4_7769.at(i_3_7776)[1]);;
                    if (u_3_7773 >= a_3_7771) {
                        a_3_7771 = u_3_7773;;
                        {  let t16 = ((if (((i_3_7776 != 0) && same(f_3835.bid_.get(), f_3835.nb_.get())) && tr(f_3835.pn_.get())) { f_3835.bx_.get() } else { f_3835.px_.get() }) + (((self.f_hs_588_0(f_3835.nb_.get(), i_3_7776) - 0.5) * 17.0) * m_3843.sx_.get())); f_3835.fx_.set(t16); };
                        {  let t17 = (f_3835.py_.get() + (((self.f_hs_588_0(f_3835.nb_.get(), (i_3_7776 + 5)) - 0.5) * 6.0) * m_3843.sy_.get())); f_3835.fy_.set(t17); };
                    }
                }
                i_3_7776 = i_3_7776 + 1;
            }
            if tr(self.g_BLT_3713.getf(f_3835.bs_.get())) {
                u_4_7774 = ((f_3835.ub_.get() - p_4_7769.at(1)[0]) - 0.03);;
                k_3_7778 = (0.11 + (0.09 * self.f_hs_588_0(f_3835.nb_.get(), 9)));;
                if (u_4_7774 >= 0.0) {
                    f_3835.bolt_.set((if (u_4_7774 < k_3_7778) { 1.0 } else { m::exp(((-(u_4_7774 - k_3_7778)) * 6.0)) }));;
                }
                if (f_3835.bolt_.get() < 0.03) {
                    f_3835.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7779 = (self.f_cl_590_1(((w_2_7766 - 0.7) * 5.0), 0, 1) * f_3835.gain_.get());;
        f_3835.flash_.set((if (a_3_7771 < 0.02) { 1e-9 } else { (a_3_7771 * k_4_7779) }));;
        {  let t18 = f_3835.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7779)); f_3835.bolt_.set(t19);  };
        return f_3835.clone();
    }

    fn f_ease_803(&self) {
        let mut late_5582: f64 = f64::NAN;
        let mut L_5583: i64 = 0;
        let mut sf_5584: R<S21> = <R<S21>>::u();
        late_5582 = (if (self.g_s_4965.r().d[2].get() > 5.0) { 0.09 } else { 0.0 });
        L_5583 = (if (tr(self.g_T3_4975.get()) || tr(self.g_LITS_4995.getf(self.g_pg_4976.get()))) { 1 } else { 0 });
        let _ = self.f_go_749_0(Sym(138), self.g_WETS_4994.getf(self.g_pg_4976.get()), late_5582);
        let _ = self.f_go_749_1(Sym(139), (if (self.g_pg_4976.get() == 9.0) { 1 } else { 0 }), late_5582);
        let _ = self.f_go_749_1(Sym(140), (if (self.g_pg_4976.get() == 8.0) { 1 } else { 0 }), late_5582);
        let _ = self.f_go_749_1(Sym(141), (if (self.g_pg_4976.get() == 7.0) { 1 } else { 0 }), late_5582);
        let _ = self.f_go_749_0(Sym(89), self.g_WIND_4992.getf(self.g_pg_4976.get()), 0.1);
        let _ = self.f_go_749_0(Sym(67), self.g_AMP_4990.getf(self.g_pg_4976.get()), 0.5);
        let _ = self.f_go_749_0(Sym(142), self.g_TIDE_4993.getf(self.g_pg_4976.get()), 0.22);
        let _ = self.f_go_749_1(Sym(143), L_5583, 0.4);
        let _ = self.f_go_749_1(Sym(144), L_5583, 0.25);
        self.g_s_4965.r().d[18].set((self.g_s_4965.r().d[17].get() + (1.3 * m::sin(((self.g_t_4968.get() * 6.283185307179586) / 46.0)))));;
        { let t0 = self.g_s_4965.get(); let t1 = t0.d[20].get(); let t2 = (t1 + (self.g_dt_4969.get() * (1.1 + ((5.0 * self.g_s_4965.r().d[16].get()) * self.g_s_4965.r().d[16].get())))); t0.d[20].set(t2);  };
        { let t3 = self.g_s_4965.get(); let t4 = t3.d[21].get(); let t5 = (t4 + (self.g_dt_4969.get() * 6.5)); t3.d[21].set(t5);  };
        self.g_Q0_4987.set(self.f_by_748(&self.g_PER_4991));;
        { let t6 = self.g_s_4965.get(); let t7 = t6.d[19].get(); let t8 = (t7 + (self.g_dt_4969.get() / self.g_Q0_4987.get())); t6.d[19].set(t8);  };
        { let t9 = self.g_s_4965.get(); let t10 = t9.d[7].get(); let t11 = (t10 + (self.f_clamp_719_0((((if (self.g_T3_4975.get() == 0.0) { 20.0 } else { (if (self.g_T3_4975.get() == 1.0) { 37.5 } else { 54.0 }) }) - self.g_s_4965.r().d[7].get()) * 0.5), (-3), 3) * self.g_dt_4969.get())); t9.d[7].set(t11);  };
        { let t12 = self.g_s_4965.get(); let t13 = t12.d[8].get(); let t14 = (t13 + (self.f_clamp_719_0(((((if (self.g_T3_4975.get() == 2.0) { 22 } else { (-14) }) as f64) - self.g_s_4965.r().d[8].get()) * 0.5), (-5), 5) * self.g_dt_4969.get())); t12.d[8].set(t14);  };
        sf_5584 = { let t15 = self.g_s_4965.r().sfr_.get(); if t15.some() { t15 } else { { let t16 = self.g_s_4965.get(); let t17 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(145)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(((41 + 1) as f64)), top_: Cell::new(1.0), base_: Cell::new(25.0), ground_: Cell::new(41.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(5.0), haze_: Cell::new(0.0), tint_: Cell::new(0.4), designs_: Cell::new(Sym(0)), free_: Cell::new([4.0, 62.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(146)) })); t16.sfr_.set(t17.clone()); t17 } } };
        let _ = self.f_step_599(&sf_5584, self.g_w_4970.r().get(10), self.g_t_4968.get());
        self.g_s_4965.r().d[25].set(sf_5584.flash_.get());;
    }

    fn f_mx_723(&self, a_5076: &Arr<f64>, b_5077: &Arr<f64>, t_5078: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5076.get(0) + ((b_5077.get(0) - a_5076.get(0)) * t_5078)), (a_5076.get(1) + ((b_5077.get(1) - a_5076.get(1)) * t_5078)), (a_5076.get(2) + ((b_5077.get(2) - a_5076.get(2)) * t_5078))]);
    }

    fn f_palette_775(&self) {
        let mut o_5383: R<S27> = <R<S27>>::u();
        let mut a_5384: Sym = Sym(0);
        o_5383 = self.g_K_4967.clone();
        let t0 = self.g_P_4966.get();
        'l1: for k_ in t0.ord.keys(&[Sym(150), Sym(151), Sym(139), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            a_5384 = k_;
                o_5383.ds(a_5384, self.g_P_4966.r().dg(a_5384));;
        }
        {  let t1 = self.f_mx_723(&self.g_P_4966.r().d[5].get(), &self.g_ik_4977.get(), 0.35); o_5383.d[0].set(t1); };
        {  let t2 = self.f_mx_723(&Arr::<f64>::of(vec![250.0, 214.0, 120.0]), &self.g_P_4966.r().d[6].get(), ((0.25 * self.g_wu_4973.get()) + (0.36 * self.g_wn_4974.get()))); o_5383.d[1].set(t2); };
        {  let t3 = self.f_mx_723(&self.g_P_4966.r().d[6].get(), &self.g_P_4966.r().d[7].get(), 0.35); o_5383.d[2].set(t3); };
        {  let t4 = self.f_mx_723(&self.g_P_4966.r().d[8].get(), &self.g_P_4966.r().d[9].get(), 0.5); o_5383.d[3].set(t4); };
        {  let t5 = self.f_mx_723(&self.g_P_4966.r().d[10].get(), &self.g_P_4966.r().d[6].get(), 0.3); o_5383.d[4].set(t5); };
        {  let t6 = self.f_mx_723(&self.g_P_4966.r().d[10].get(), &self.g_ik_4977.get(), 0.3); o_5383.d[5].set(t6); };
        {  let t7 = self.f_mx_723(&self.g_P_4966.r().d[11].get(), &self.g_P_4966.r().d[6].get(), 0.45); o_5383.d[6].set(t7); };
        {  let t8 = self.f_mx_723(&self.g_P_4966.r().d[11].get(), &self.g_ik_4977.get(), 0.6); o_5383.d[7].set(t8); };
        {  let t9 = self.f_mx_723(&self.g_P_4966.r().d[12].get(), &self.g_ik_4977.get(), 0.45); o_5383.d[8].set(t9); };
        {  let t10 = self.f_mx_723(&self.f_mx_723(&Arr::<f64>::of(vec![244.0, 214.0, 130.0]), &self.g_P_4966.r().d[8].get(), 0.35), &self.g_ik_4977.get(), ((0.12 * self.g_wu_4973.get()) + (0.3 * self.g_wn_4974.get()))); o_5383.d[9].set(t10); };
        {  let t11 = self.f_mx_723(&o_5383.d[9].get(), &self.g_P_4966.r().d[6].get(), 0.45); o_5383.d[10].set(t11); };
        {  let t12 = self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[13].get(), 0.3); o_5383.d[11].set(t12); };
        {  let t13 = self.f_mx_723(&self.g_low_4978.get(), &self.g_WHITE_4962, 0.1); o_5383.d[12].set(t13); };
    }

    fn f_row_736(&self, c_5133: f64) -> f64 {
        return (41.0 + ((m::exp((0.3 * c_5133)) - 2.3) / 0.3));
    }

    fn f_mod_724_0(&self, a_5079: i64, b_5080: i64) -> f64 {
        return ((((a_5079 as f64) % (b_5080 as f64)) + (b_5080 as f64)) % (b_5080 as f64));
    }

    fn f_hs_722_0(&self, n_5075: f64) -> f64 {
        let mut n_2_8282: f64 = f64::NAN;
        n_2_8282 = (m::sin(((n_5075 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8282 - (i64f(m::floor(n_2_8282)) as f64));
    }

    fn f_tall_752_0(&self, i_5197: i64) -> f64 {
        return ((self.g_s_4965.r().d[15].get() * vgf(&self.g_FOUR_4997, self.f_mod_724_0(i_5197, 4))) * (0.85 + (0.3 * self.f_hs_722_0(((i_5197 as f64) * 1.7)))));
    }

    fn f_bell_725(&self, u_5081: f64, c_5082: f64, r_5083: f64) -> f64 {
        let mut u_2_8283: f64 = f64::NAN;
        u_2_8283 = ((u_5081 - c_5082) / r_5083);;
        return m::exp(((-u_2_8283) * u_2_8283));
    }

    fn f_lift_772(&self, x_5346: i64, y0_5347: f64) -> f64 {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut i_5348: i64 = 0;
        let mut u_5349: f64 = f64::NAN;
        let mut y_5350: f64 = f64::NAN;
        u_5349 = 0.0;
        i_5348 = i64f(m::ceil((self.g_s_4965.r().d[19].get() - 7.4)));;
        'l1: while ((i_5348 as f64) < (self.g_s_4965.r().d[19].get() - 2.0)) {
            y_5350 = self.f_row_736(((self.g_s_4965.r().d[19].get() - (i_5348 as f64)) - l_g_BEND_4950.get(x_5346)));;
            u_5349 = m::max(u_5349, (self.f_tall_752_0(i_5348) * self.f_bell_725(y_5350, y0_5347, 2.4)));;
            i_5348 = i_5348 + 1;
        }
        return u_5349;
    }

    fn f_rows_731(&self, st_5125: &Arr<R<S28>>) -> Arr<Arr<f64>> {
        let mut o_5126: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_5127: i64 = 0;
        let mut y_5128: i64 = 0;
        o_5126 = Arr::<Arr<f64>>::of(vec![]);
        i_5127 = 0;
        y_5128 = 0;;
        'l1: while (y_5128 < 64) {
            'l2: while ((i_5127 < (st_5125.len() - 2)) && ((y_5128 as f64) >= st_5125.at((i_5127 + 1))._0_.get())) {
                i_5127 = i_5127 + 1;
            }
            let _ = o_5126.clone().push(self.f_mx_723(&st_5125.at(i_5127)._1_.get(), &st_5125.at((i_5127 + 1))._1_.get(), self.f_clamp_719_1((((y_5128 as f64) - st_5125.at(i_5127)._0_.get()) / (st_5125.at((i_5127 + 1))._0_.get() - st_5125.at(i_5127)._0_.get())), 0.0, 1.0)));
            y_5128 = y_5128 + 1;
        }
        return o_5126.clone();
    }

    fn f_sm_721_0(&self, p_5071: i64, a_5072: i64, b_5073: i64) -> f64 {
        let mut t_5074: f64 = f64::NAN;
        t_5074 = self.f_clamp_719_0((((p_5071 - a_5072) as f64) / ((b_5073 - a_5072) as f64)), 0, 1);
        return ((t_5074 * t_5074) * (3.0 - (2.0 * t_5074)));
    }

    fn f_tones_766(&self) {
        let mut y_5291: i64 = 0;
        let mut a_5292: f64 = f64::NAN;
        let mut d_5293: f64 = f64::NAN;
        d_5293 = self.f_by_748(&Arr::<f64>::of(vec![0.55, 0.65, 0.7, 0.4, 0.3, 0.5, 0.45, 0.6, 0.5, 0.5, 0.5, 0.7]));
        y_5291 = 41;;
        'l1: while (y_5291 < 64) {
            a_5292 = (d_5293 * (0.5 + (0.5 * self.f_sm_721_0(y_5291, 41, 52))));;
            { let t0 = y_5291; let t1 = Arr::<Arr<f64>>::of(vec![self.g_sea_4983.r().get(y_5291), self.f_mx_723(&self.g_sea_4983.r().get(y_5291), &self.g_P_4966.r().d[13].get(), a_5292), self.f_mx_723(&self.g_sea_4983.r().get(y_5291), &self.g_P_4966.r().d[7].get(), (a_5292 * 0.9)), self.f_mx_723(&self.g_P_4966.r().d[13].get(), &self.g_fo_4980.get(), 0.8)]); self.g_RW_4984.set(t0, t1); };
            y_5291 = y_5291 + 1;
        }
    }

    fn f_skyFill_753(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_5198: i64 = 0;
        let mut i_5199: i64 = 0;
        let mut e_5200: i64 = 0;
        let mut u_5201: Arr<f64> = <Arr<f64>>::u();
        y_5198 = 0;
        'l1: while (y_5198 < 41) {
            u_5201 = self.g_bg_4982.r().get(y_5198);; i_5199 = ((y_5198 * 128) * 3);; e_5200 = (i_5199 + (128 * 3));;
            'l2: while (i_5199 < e_5200) {
                l_g_fb_5.set(i_5199, u_5201.get(0));;
                l_g_fb_5.set((i_5199 + 1), u_5201.get(1));;
                l_g_fb_5.set((i_5199 + 2), u_5201.get(2));;
                i_5199 = (i_5199 + 3);;
            }
            y_5198 = y_5198 + 1;
        }
    }

    fn f_hs_722_1(&self, n_5075: i64) -> f64 {
        let mut n_2_8282: f64 = f64::NAN;
        n_2_8282 = (m::sin((((n_5075 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8282 - (i64f(m::floor(n_2_8282)) as f64));
    }

    fn f_q_726_0(&self, x_5084: i64, y_5085: i64, c_5086: &Arr<f64>, a_5087: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5088: i64 = 0;
        let mut x_2_8284: i64 = 0;
        let mut y_2_8285: i64 = 0;
        x_2_8284 = x_5084;;
        y_2_8285 = y_5085;;
        if ((((x_2_8284 < 0) || (y_2_8285 < 0)) || (x_2_8284 >= 128)) || (y_2_8285 >= 64)) {
            return;
        }
        i_5088 = (((y_2_8285 * 128) + x_2_8284) * 3);
        if (a_5087.is_nan() || (a_5087 >= 1.0)) {
            l_g_fb_5.set(i_5088, c_5086.get(0));;
            l_g_fb_5.set((i_5088 + 1), c_5086.get(1));;
            l_g_fb_5.set((i_5088 + 2), c_5086.get(2));;
        } else {
            if (a_5087 > 0.0) {
                { let t0 = i_5088; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5086.get(0) - (l_g_fb_5.geti(i_5088) as f64)) * a_5087)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5088 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5086.get(1) - (l_g_fb_5.geti((i_5088 + 1)) as f64)) * a_5087)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5088 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5086.get(2) - (l_g_fb_5.geti((i_5088 + 2)) as f64)) * a_5087)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_sm_721_1(&self, p_5071: f64, a_5072: i64, b_5073: f64) -> f64 {
        let mut t_5074: f64 = f64::NAN;
        t_5074 = self.f_clamp_719_0(((p_5071 - (a_5072 as f64)) / (b_5073 - (a_5072 as f64))), 0, 1);
        return ((t_5074 * t_5074) * (3.0 - (2.0 * t_5074)));
    }

    fn f_glo_730_0(&self, cx_5114: i64, cy_5115: f64, r_5116: i64, c_5117: &Arr<f64>, a_5118: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5119: Ta<f32> = <Ta<f32>>::u();
        let mut n_5120: i64 = 0;
        let mut x_5121: i64 = 0;
        let mut y_5122: i64 = 0;
        let mut d_5123: f64 = f64::NAN;
        let mut i_5124: i64 = 0;
        let mut cx_2_8296: i64 = 0;
        let mut cy_2_8297: i64 = 0;
        let mut y_3_8299: i64 = 0;
        let mut x_3_8301: i64 = 0;
        let mut d_3_8303: f64 = f64::NAN;
        cx_2_8296 = cx_5114;;
        cy_2_8297 = i64f(m::round(cy_5115));;
        g_5119 = self.g_GM_4926.get((r_5116 as f64));
        n_5120 = ((2 * r_5116) + 1);
        if (a_5118 <= 0.01) {
            return;
        }
        if !g_5119.clone().some() {
            g_5119 = { let t0 = r_5116; let t1 = Ta::<f32>::new(((n_5120 * n_5120) as f64)); self.g_GM_4926.set((t0 as f64), t1.clone()); t1 };;
            y_5122 = (-r_5116);;
            'l1: while (y_5122 <= r_5116) {
                x_5121 = (-r_5116);;
                'l2: while (x_5121 <= r_5116) {
                    d_5123 = m::max(0.0, (1.0 - (m::sqrt((((x_5121 * x_5121) + (y_5122 * y_5122)) as f64)) / (r_5116 as f64))));;
                    g_5119.set(((((y_5122 + r_5116) * n_5120) + x_5121) + r_5116), ((d_5123 * d_5123) * (1.6 - (0.6 * d_5123))));;
                    x_5121 = x_5121 + 1;
                }
                y_5122 = y_5122 + 1;
            }
        }
        y_3_8299 = 0.max((cy_2_8297 - r_5116));;
        'l3: while (y_3_8299 <= (64 - 1).min((cy_2_8297 + r_5116))) {
            x_3_8301 = 0.max((cx_2_8296 - r_5116));;
            'l4: while (x_3_8301 <= (128 - 1).min((cx_2_8296 + r_5116))) {
                'c4: {
                    d_3_8303 = (g_5119.get(((((((y_3_8299 - cy_2_8297) + r_5116) * n_5120) + x_3_8301) - cx_2_8296) + r_5116)) * a_5118);;
                    if !tr(d_3_8303) {
                        break 'c4;
                    }
                    i_5124 = (((y_3_8299 * 128) + x_3_8301) * 3);;
                    { let t2 = i_5124; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_5117.get(0) * d_3_8303) * (1.0 - ((l_g_fb_5.geti(i_5124) as f64) / 255.0)))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (i_5124 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_5117.get(1) * d_3_8303) * (1.0 - ((l_g_fb_5.geti((i_5124 + 1)) as f64) / 255.0)))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (i_5124 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_5117.get(2) * d_3_8303) * (1.0 - ((l_g_fb_5.geti((i_5124 + 2)) as f64) / 255.0)))); l_g_fb_5.set(t8, t10);  };
                }
                x_3_8301 = x_3_8301 + 1;
            }
            y_3_8299 = y_3_8299 + 1;
        }
    }

    fn f_dsc_729_0(&self, cx_5105: i64, cy_5106: i64, r_5107: f64, c_5108: &Arr<f64>, a_5109: f64, ymax_5110: i64) {
        let mut y_5111: i64 = 0;
        let mut h_5112: f64 = f64::NAN;
        let mut x_5113: i64 = 0;
        y_5111 = i64f(m::ceil(((cy_5106 as f64) - r_5107)));
        'l1: while ((y_5111 as f64) <= ((cy_5106 as f64) + r_5107)) {
            if (y_5111 > ymax_5110) {
                return;
            }
            h_5112 = m::sqrt(m::max(0.0, ((r_5107 * r_5107) - (((y_5111 - cy_5106) * (y_5111 - cy_5106)) as f64))));
            x_5113 = i64f(m::ceil(((cx_5105 as f64) - h_5112)));
            'l2: while ((x_5113 as f64) <= ((cx_5105 as f64) + h_5112)) {
                self.f_q_726_0(x_5113, y_5111, &c_5108, a_5109);
                x_5113 = x_5113 + 1;
            }
            y_5111 = y_5111 + 1;
        }
    }

    fn f_dsc_729_1(&self, cx_5105: i64, cy_5106: i64, r_5107: i64, c_5108: &Arr<f64>, a_5109: f64, ymax_5110: i64) {
        let mut y_5111: i64 = 0;
        let mut h_5112: f64 = f64::NAN;
        let mut x_5113: i64 = 0;
        y_5111 = (cy_5106 - r_5107);
        'l1: while (y_5111 <= (cy_5106 + r_5107)) {
            if (y_5111 > ymax_5110) {
                return;
            }
            h_5112 = m::sqrt((0.max(((r_5107 * r_5107) - ((y_5111 - cy_5106) * (y_5111 - cy_5106)))) as f64));
            x_5113 = i64f(m::ceil(((cx_5105 as f64) - h_5112)));
            'l2: while ((x_5113 as f64) <= ((cx_5105 as f64) + h_5112)) {
                self.f_q_726_0(x_5113, y_5111, &c_5108, a_5109);
                x_5113 = x_5113 + 1;
            }
            y_5111 = y_5111 + 1;
        }
    }

    fn f_q_726_1(&self, x_5084: i64, y_5085: i64, c_5086: [f64; 3], a_5087: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5088: i64 = 0;
        let mut x_2_8284: i64 = 0;
        let mut y_2_8285: i64 = 0;
        x_2_8284 = x_5084;;
        y_2_8285 = y_5085;;
        if ((((x_2_8284 < 0) || (y_2_8285 < 0)) || (x_2_8284 >= 128)) || (y_2_8285 >= 64)) {
            return;
        }
        i_5088 = (((y_2_8285 * 128) + x_2_8284) * 3);
        if (a_5087.is_nan() || (a_5087 >= 1.0)) {
            l_g_fb_5.set(i_5088, c_5086[0]);;
            l_g_fb_5.set((i_5088 + 1), c_5086[1]);;
            l_g_fb_5.set((i_5088 + 2), c_5086[2]);;
        } else {
            if (a_5087 > 0.0) {
                { let t0 = i_5088; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5086[0] - (l_g_fb_5.geti(i_5088) as f64)) * a_5087)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5088 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5086[1] - (l_g_fb_5.geti((i_5088 + 1)) as f64)) * a_5087)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5088 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5086[2] - (l_g_fb_5.geti((i_5088 + 2)) as f64)) * a_5087)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_dsc_729_2(&self, cx_5105: i64, cy_5106: i64, r_5107: f64, c_5108: [f64; 3], a_5109: f64, ymax_5110: i64) {
        let mut y_5111: i64 = 0;
        let mut h_5112: f64 = f64::NAN;
        let mut x_5113: i64 = 0;
        y_5111 = i64f(m::ceil(((cy_5106 as f64) - r_5107)));
        'l1: while ((y_5111 as f64) <= ((cy_5106 as f64) + r_5107)) {
            if (y_5111 > ymax_5110) {
                return;
            }
            h_5112 = m::sqrt(m::max(0.0, ((r_5107 * r_5107) - (((y_5111 - cy_5106) * (y_5111 - cy_5106)) as f64))));
            x_5113 = i64f(m::ceil(((cx_5105 as f64) - h_5112)));
            'l2: while ((x_5113 as f64) <= ((cx_5105 as f64) + h_5112)) {
                self.f_q_726_1(x_5113, y_5111, c_5108, a_5109);
                x_5113 = x_5113 + 1;
            }
            y_5111 = y_5111 + 1;
        }
    }

    fn f_bar_727_0(&self, x_5089: i64, y_5090: i64, w_5091: i64, h_5092: i64, c_5093: [f64; 3], a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = x_5089;;
        y_2_8287 = y_5090;;
        w_2_8288 = w_5091;;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_1((x_2_8286 + i_5096), (y_2_8287 + j_5095), c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_sm_721_2(&self, p_5071: f64, a_5072: i64, b_5073: i64) -> f64 {
        let mut t_5074: f64 = f64::NAN;
        t_5074 = self.f_clamp_719_0(((p_5071 - (a_5072 as f64)) / ((b_5073 - a_5072) as f64)), 0, 1);
        return ((t_5074 * t_5074) * (3.0 - (2.0 * t_5074)));
    }

    fn f_bow_757(&self) {
        let mut x_5231: i64 = 0;
        let mut y_5232: i64 = 0;
        let mut u_5233: f64 = f64::NAN;
        y_5232 = 2;;
        'l1: while (y_5232 < 41) {
            x_5231 = 0;;
            'l2: while (x_5231 < 100) {
                u_5233 = (m::sqrt(((((x_5231 - 44) * (x_5231 - 44)) + ((y_5232 - 47) * (y_5232 - 47))) as f64)) - 36.0);;
                if ((u_5233 >= 0.0) && (u_5233 < 6.0)) {
                    self.f_q_726_1(x_5231, y_5232, self.g_RB_5009.get(i64f(m::floor(u_5233))), (0.6 * self.f_sm_721_2(self.g_s_4965.r().d[6].get(), 0, 1)));
                }
                x_5231 = x_5231 + 1;
            }
            y_5232 = y_5232 + 1;
        }
    }

    fn f_lights_758(&self) {
        let mut a_5234: f64 = f64::NAN;
        let mut i_5235: i64 = 0;
        let mut x_5236: i64 = 0;
        let mut y_5237: i64 = 0;
        let mut X_5238: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8338: i64 = 0;
        let mut X_3_8343: i64 = 0;
        a_5234 = (self.g_wn_4974.get() * self.f_by_748(&Arr::<f64>::of(vec![1.0, 0.8, 0.9, 0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.3, 0.0])));;
        if (a_5234 > 0.03) {
            i_5235 = 0;;
            'l1: while (i_5235 < 40) {
                x_5236 = i64f(m::floor((self.f_hs_722_0(((i_5235 as f64) * 3.1)) * 128.0)));;
                y_5237 = i64f(m::floor((self.f_hs_722_0(((i_5235 as f64) * 7.7)) * 34.0)));;
                if ((((x_5236 - 50) * (x_5236 - 50)) + ((y_5237 - 22) * (y_5237 - 22))) > 90) {
                    self.f_q_726_0(x_5236, y_5237, &self.g_snow_4979.get(), ((a_5234 * (0.35 + (0.4 * self.f_hs_722_1(i_5235)))) * (0.85 + (0.15 * m::sin(((self.g_t_4968.get() * 0.7) + ((i_5235 * 2) as f64)))))));
                }
                i_5235 = i_5235 + 1;
            }
        }
        if (((self.g_sunV_4985.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_4965.r().d[7].get() < 50.0)) {
            X_5238 = self.f_mx_723(&self.g_low_4978.get(), &Arr::<f64>::of(vec![255.0, 120.0, 50.0]), 0.35);;
            self.f_glo_730_0(87, self.g_s_4965.r().d[7].get(), 26, &X_5238, (0.5 * (self.g_sunV_4985.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5)))));
            self.f_dsc_729_0(87, i64f(m::round(self.g_s_4965.r().d[7].get())), 6.4, &X_5238, (self.g_sunV_4985.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))), (41 - 1));
            self.f_dsc_729_1(87, i64f(m::round(self.g_s_4965.r().d[7].get())), 5, &self.f_mx_723(&self.g_low_4978.get(), &self.g_WHITE_4962, 0.45), (self.g_sunV_4985.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))), (41 - 1));
        }
        if (((self.g_moonV_4986.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))) > 0.02) && (self.g_s_4965.r().d[8].get() > -8.0)) {
            self.f_glo_730_0(50, self.g_s_4965.r().d[8].get(), 20, &self.g_P_4966.r().d[17].get(), (0.55 * (self.g_moonV_4986.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5)))));
            X_3_8343 = i64f(m::round(self.g_s_4965.r().d[8].get()));;
            self.f_dsc_729_2(50, X_3_8343, 4.5, [252.0, 246.0, 222.0], m::min(1.0, ((self.g_moonV_4986.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))) * 1.7)), 41);
            self.f_bar_727_0((50 - 2), (X_3_8343 - 2), 2, 1, [226.0, 218.0, 200.0], (self.g_moonV_4986.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))));
            self.f_bar_727_0((50 + 1), (X_3_8343 + 1), 2, 2, [226.0, 218.0, 200.0], (self.g_moonV_4986.get() * (1.0 - self.f_sm_721_1(self.g_w_4970.r().get(10), 0, 0.5))));
        }
        a_2_8338 = (if ((((tr(self.g_s_4965.r().d[5].get()) && (self.g_T3_4975.get() == 0.0)) && (self.g_pg_4976.get() < 2.0)) && (self.g_s_4965.r().d[4].get() > 14.0)) && (self.g_s_4965.r().d[4].get() < 95.0)) { 1 } else { 0 });;
        { let t0 = self.g_s_4965.get(); let t1 = self.f_clamp_719_1((self.g_s_4965.r().d[6].get() + (if (a_2_8338 != 0) { (self.g_dt_4969.get() / 6.0) } else { ((-self.g_dt_4969.get()) / 10.0) })), 0.0, 1.0); t0.d[6].set(t1); };
        if (self.g_s_4965.r().d[6].get() > 0.0) {
            self.f_bow_757();
        }
    }

    fn f_mod_724_1(&self, a_5079: f64, b_5080: i64) -> f64 {
        return (((a_5079 % (b_5080 as f64)) + (b_5080 as f64)) % (b_5080 as f64));
    }

    fn f_bar_727_1(&self, x_5089: f64, y_5090: i64, w_5091: f64, h_5092: i64, c_5093: &Arr<f64>, a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = i64f(m::round(x_5089));;
        y_2_8287 = y_5090;;
        w_2_8288 = i64f(m::round(w_5091));;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_0((x_2_8286 + i_5096), (y_2_8287 + j_5095), &c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_band_755(&self, X_5212: f64, y_5213: i64, L_5214: i64, c_5215: &Arr<f64>, c2_5216: &Arr<f64>, a_5217: f64) {
        let mut j_5218: i64 = 0;
        let mut e_5219: f64 = f64::NAN;
        let mut X_2_8329: i64 = 0;
        X_2_8329 = i64f(m::round(X_5212));;
        j_5218 = 0;;
        'l1: while (j_5218 < 4) {
            e_5219 = vg(&([9.0, 0.0, 4.0, 16.0]), j_5218);;
            self.f_bar_727_1(((X_2_8329 as f64) + e_5219), (y_5213 + j_5218), (((L_5214 as f64) - (e_5219 * (if (j_5218 == 1) { 1.0 } else { 1.7 }))) - ((if (j_5218 == 1) { 7 } else { 0 }) as f64)), 1, &(if (j_5218 > 1) { c2_5216.clone() } else { c_5215.clone() }), a_5217);
            j_5218 = j_5218 + 1;
        }
    }

    fn f_sl_751(&self, i_5196: i64) -> f64 {
        return (1.0 - self.f_sm_721_2(self.g_s_4965.r().mv_.r().get(i_5196), 0, 1));
    }

    fn f_q_726_2(&self, x_5084: f64, y_5085: i64, c_5086: &Arr<f64>, a_5087: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5088: i64 = 0;
        let mut x_2_8284: i64 = 0;
        let mut y_2_8285: i64 = 0;
        x_2_8284 = i64f(m::floor(x_5084));;
        y_2_8285 = y_5085;;
        if ((((x_2_8284 < 0) || (y_2_8285 < 0)) || (x_2_8284 >= 128)) || (y_2_8285 >= 64)) {
            return;
        }
        i_5088 = (((y_2_8285 * 128) + x_2_8284) * 3);
        if (a_5087.is_nan() || (a_5087 >= 1.0)) {
            l_g_fb_5.set(i_5088, c_5086.get(0));;
            l_g_fb_5.set((i_5088 + 1), c_5086.get(1));;
            l_g_fb_5.set((i_5088 + 2), c_5086.get(2));;
        } else {
            if (a_5087 > 0.0) {
                { let t0 = i_5088; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5086.get(0) - (l_g_fb_5.geti(i_5088) as f64)) * a_5087)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5088 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5086.get(1) - (l_g_fb_5.geti((i_5088 + 1)) as f64)) * a_5087)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5088 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5086.get(2) - (l_g_fb_5.geti((i_5088 + 2)) as f64)) * a_5087)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_heap_756(&self, Z_5220: &Arr<Arr<f64>>, X_5221: f64, y0_5222: i64, c1_5223: &Arr<f64>, c2_5224: &Arr<f64>, c3_5225: &Arr<f64>) {
        let mut k_5226: i64 = 0;
        let mut i_5227: i64 = 0;
        let mut v_5228: i64 = 0;
        let mut x_5229: f64 = f64::NAN;
        let mut z_5230: Arr<f64> = <Arr<f64>>::u();
        let mut X_2_8331: i64 = 0;
        X_2_8331 = i64f(m::round(X_5221));;
        k_5226 = 0;;
        'l1: while (k_5226 < Z_5220.len()) {
            z_5230 = Z_5220.get(k_5226);;
            x_5229 = ((X_2_8331 as f64) + z_5230.get(0));;
            i_5227 = 1;;
            'l2: while (i_5227 < z_5230.len()) {
                v_5228 = 0;;
                'l3: while ((v_5228 as f64) < z_5230.get((i_5227 + 1))) {
                    self.f_q_726_2({ let o_ = x_5229; x_5229 = o_ + 1.0; o_ }, (y0_5222 + k_5226), &(if (z_5230.get(i_5227) == 3.0) { c1_5223.clone() } else { (if (z_5230.get(i_5227) == 2.0) { c2_5224.clone() } else { c3_5225.clone() }) }), f64::NAN);
                    v_5228 = v_5228 + 1;
                }
                i_5227 = (i_5227 + 2);;
            }
            k_5226 = k_5226 + 1;
        }
    }

    fn f_q_726_3(&self, x_5084: f64, y_5085: f64, c_5086: &Arr<f64>, a_5087: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5088: i64 = 0;
        let mut x_2_8284: i64 = 0;
        let mut y_2_8285: i64 = 0;
        x_2_8284 = i64f(m::floor(x_5084));;
        y_2_8285 = i64f(m::floor(y_5085));;
        if ((((x_2_8284 < 0) || (y_2_8285 < 0)) || (x_2_8284 >= 128)) || (y_2_8285 >= 64)) {
            return;
        }
        i_5088 = (((y_2_8285 * 128) + x_2_8284) * 3);
        if (a_5087.is_nan() || (a_5087 >= 1.0)) {
            l_g_fb_5.set(i_5088, c_5086.get(0));;
            l_g_fb_5.set((i_5088 + 1), c_5086.get(1));;
            l_g_fb_5.set((i_5088 + 2), c_5086.get(2));;
        } else {
            if (a_5087 > 0.0) {
                { let t0 = i_5088; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5086.get(0) - (l_g_fb_5.geti(i_5088) as f64)) * a_5087)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5088 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5086.get(1) - (l_g_fb_5.geti((i_5088 + 1)) as f64)) * a_5087)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5088 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5086.get(2) - (l_g_fb_5.geti((i_5088 + 2)) as f64)) * a_5087)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_overcast_759(&self, a_5239: f64) {
        let mut u_5240: Arr<f64> = <Arr<f64>>::u();
        let mut x_5241: i64 = 0;
        let mut y_5242: i64 = 0;
        let mut h_5243: f64 = f64::NAN;
        u_5240 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &self.g_ik_4977.get(), 0.2);
        x_5241 = 0;;
        'l1: while (x_5241 < 128) {
            h_5243 = (((6.0 + (2.0 * m::sin((((x_5241 as f64) * 0.041) + (self.g_s_4965.r().d[20].get() * 0.05))))) + (1.4 * m::sin(((x_5241 as f64) * 0.09)))) * a_5239);;
            y_5242 = 0;;
            'l2: while ((y_5242 as f64) < (h_5243 + 7.0)) {
                self.f_q_726_0(x_5241, y_5242, &u_5240, ((if ((y_5242 as f64) < h_5243) { 0.6 } else { (if ((y_5242 as f64) < (h_5243 + 3.0)) { 0.34 } else { 0.15 }) }) * a_5239));
                y_5242 = y_5242 + 1;
            }
            x_5241 = x_5241 + 1;
        }
    }

    fn f_streak_754(&self, X_5202: f64, y_5203: i64, L_5204: i64, c_5205: &Arr<f64>, a_5206: f64, h_5207: i64) {
        let mut x_5208: i64 = 0;
        let mut u_5209: f64 = f64::NAN;
        let mut th_5210: f64 = f64::NAN;
        let mut j_5211: i64 = 0;
        x_5208 = 0.max(i64f(m::floor(X_5202)));;
        'l1: while ((x_5208 as f64) < m::min(128.0, (X_5202 + (L_5204 as f64)))) {
            u_5209 = (((x_5208 as f64) - X_5202) / (L_5204 as f64));;
            th_5210 = ((({ let t0 = h_5207; if (t0 != 0) { t0 } else { 2 } } as f64) * m::pow(m::sin((u_5209 * 3.141592653589793)), 0.5)) + (0.5 * m::sin(((u_5209 * 9.0) + (y_5203 as f64)))));;
            j_5211 = 0;;
            'l2: while ((j_5211 as f64) < th_5210) {
                self.f_q_726_0(x_5208, (y_5203 + j_5211), &c_5205, a_5206);
                j_5211 = j_5211 + 1;
            }
            x_5208 = x_5208 + 1;
        }
    }

    fn f_bar_727_2(&self, x_5089: i64, y_5090: i64, w_5091: i64, h_5092: i64, c_5093: &Arr<f64>, a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = x_5089;;
        y_2_8287 = y_5090;;
        w_2_8288 = w_5091;;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_0((x_2_8286 + i_5096), (y_2_8287 + j_5095), &c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_shower_761(&self, a_5255: f64) {
        let mut x_5256: i64 = 0;
        let mut y_5257: i64 = 0;
        let mut b_5258: f64 = f64::NAN;
        let mut d_5259: f64 = f64::NAN;
        let mut c1_5260: Arr<f64> = <Arr<f64>>::u();
        let mut c2_5261: Arr<f64> = <Arr<f64>>::u();
        let mut c3_5262: Arr<f64> = <Arr<f64>>::u();
        let mut X_5263: f64 = f64::NAN;
        let mut x_2_8364: i64 = 0;
        let mut y_3_8368: i64 = 0;
        c1_5260 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &self.g_ik_4977.get(), 0.22);
        c2_5261 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &self.g_P_4966.r().d[15].get(), 0.55);
        c3_5262 = self.f_mx_723(&self.g_P_4966.r().d[15].get(), &self.g_snow_4979.get(), 0.45);
        X_5263 = (a_5255 * 90.0);
        x_5256 = 0.max(i64f(m::floor((34.0 + X_5263))));;
        'l1: while (x_5256 < 128) {
            d_5259 = (((x_5256 as f64) - X_5263) - 34.0);;
            b_5258 = (((17.0 * m::pow(m::min(1.0, (d_5259 / 46.0)), 0.55)) + ((self.f_hs_722_0(((i64f(m::floor((d_5259 / 4.0))) as f64) * 1.7)) - 0.5) * 2.6)) + ((self.f_hs_722_0(((i64f(m::floor((d_5259 / 9.0))) as f64) * 2.9)) - 0.5) * 2.4));;
            y_5257 = 0;;
            'l2: while ((y_5257 as f64) < b_5258) {
                self.f_q_726_0(x_5256, y_5257, &(if ((b_5258 - (y_5257 as f64)) < 2.0) { c3_5262.clone() } else { (if ((b_5258 - (y_5257 as f64)) < 5.0) { c2_5261.clone() } else { c1_5260.clone() }) }), f64::NAN);
                y_5257 = y_5257 + 1;
            }
            x_5256 = x_5256 + 1;
        }
        x_2_8364 = 0.max(i64f(m::floor((72.0 + X_5263))));;
        'l3: while (x_2_8364 < 128) {
            if (self.f_hs_722_0(((x_2_8364 as f64) * 1.9)) < 0.4) {
                y_3_8368 = 16;;
                'l4: while (y_3_8368 < 41) {
                    if (self.f_mod_724_1((((y_3_8368 as f64) - (self.g_t_4968.get() * 9.0)) + (self.f_hs_722_1(x_2_8364) * 31.0)), 9) < 4.0) {
                        self.f_q_726_2(((x_2_8364 as f64) - (((y_3_8368 - 16) as f64) * 0.3)), y_3_8368, &c3_5262, 0.4);
                    }
                    y_3_8368 = y_3_8368 + 1;
                }
            }
            x_2_8364 = x_2_8364 + 1;
        }
    }

    fn f_lum_601(&self, c_3880: &Arr<f64>) -> f64 {
        return ((((c_3880.get(0) * 0.3) + (c_3880.get(1) * 0.59)) + (c_3880.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3881: &R<S21>, hw_3882: [f64; 3], sky_3883: &Arr<Arr<f64>>, tones_3884: &Arr<Arr<f64>>) {
        let mut c_3885: Ta<f64> = <Ta<f64>>::u();
        let mut i_3886: i64 = 0;
        let mut n_3887: i64 = 0;
        let mut u_3888: f64 = f64::NAN;
        let mut k_3889: i64 = 0;
        let mut a_3890: Arr<f64> = <Arr<f64>>::u();
        let mut b_3891: Arr<f64> = <Arr<f64>>::u();
        let mut s_3892: f64 = f64::NAN;
        let mut g_3893: f64 = f64::NAN;
        let mut u_2_7796: f64 = f64::NAN;
        let mut u_4_7798: f64 = f64::NAN;
        let mut n_2_7800: i64 = 0;
        let mut n_3_7801: i64 = 0;
        c_3885 = f_3881.c_.get();
        i_3886 = 0;;
        'l1: while (i_3886 < 8) {
            if tones_3884.clone().some() {
                u_3888 = (((i_3886 as f64) / 7.0) * ((tones_3884.len() - 1) as f64));;
                k_3889 = (tones_3884.len() - 2).min(i64f(m::floor(u_3888)));;
                u_3888 = (u_3888 - (k_3889 as f64));;
                n_3887 = 0;;
                'l2: while (n_3887 < 3) {
                    c_3885.set(((i_3886 * 3) + n_3887), (tones_3884.at(k_3889).get(n_3887) + ((tones_3884.at((k_3889 + 1)).get(n_3887) - tones_3884.at(k_3889).get(n_3887)) * u_3888)));;
                    n_3887 = n_3887 + 1;
                }
            } else {
                n_2_7800 = 0;;
                'l3: while (n_2_7800 < 3) {
                    c_3885.set(((i_3886 * 3) + n_2_7800), (((vg(&self.g_RAMP_3711.at(0).at(i_3886), n_2_7800) * hw_3882[0]) + (vg(&self.g_RAMP_3711.at(1).at(i_3886), n_2_7800) * hw_3882[1])) + (vg(&self.g_RAMP_3711.at(2).at(i_3886), n_2_7800) * hw_3882[2])));;
                    n_2_7800 = n_2_7800 + 1;
                }
                if sky_3883.clone().some() {
                    a_3890 = sky_3883.get(0);;
                    b_3891 = sky_3883.get((sky_3883.len() - 1));;
                    f_3881.q_.r().set(0, c_3885.get((i_3886 * 3)));;
                    f_3881.q_.r().set(1, c_3885.get(((i_3886 * 3) + 1)));;
                    f_3881.q_.r().set(2, c_3885.get(((i_3886 * 3) + 2)));;
                    u_2_7796 = ((i_3886 as f64) / 7.0);;
                    g_3893 = (self.f_lum_601(&f_3881.q_.get()) / ((self.f_lum_601(&a_3890) * (1.0 - u_2_7796)) + (self.f_lum_601(&b_3891) * u_2_7796)));;
                    n_3_7801 = 0;;
                    'l4: while (n_3_7801 < 3) {
                        s_3892 = m::min(255.0, (((a_3890.get(n_3_7801) * (1.0 - u_2_7796)) + (b_3891.get(n_3_7801) * u_2_7796)) * g_3893));;
                        { let t0 = ((i_3886 * 3) + n_3_7801); let t1 = c_3885.get(t0); let t2 = (t1 + ((s_3892 - c_3885.get(((i_3886 * 3) + n_3_7801))) * f_3881.tint_.get())); c_3885.set(t0, t2);  };
                        n_3_7801 = n_3_7801 + 1;
                    }
                }
            }
            i_3886 = i_3886 + 1;
        }
        'l5: while (i_3886 < 11) {
            u_4_7798 = vg(&([0.5, 0.85, 1.0]), (i_3886 - 8));;
            c_3885.set((i_3886 * 3), (c_3885.get(21) + ((255.0 - c_3885.get(21)) * u_4_7798)));;
            c_3885.set(((i_3886 * 3) + 1), (c_3885.get(22) + ((251.0 - c_3885.get(22)) * u_4_7798)));;
            c_3885.set(((i_3886 * 3) + 2), (c_3885.get(23) + (((240.0 + (14.0 * hw_3882[2])) - c_3885.get(23)) * u_4_7798)));;
            i_3886 = i_3886 + 1;
        }
    }

    fn f_boil_600(&self, f_3847: &R<S21>, hw_3848: [f64; 3]) {
        let mut m_3849: R<S25> = <R<S25>>::u();
        let mut w_3850: f64 = f64::NAN;
        let mut h_3851: f64 = f64::NAN;
        let mut s_3852: f64 = f64::NAN;
        let mut A_3853: Ta<f32> = <Ta<f32>>::u();
        let mut H_3854: Ta<f32> = <Ta<f32>>::u();
        let mut U_3855: Ta<f32> = <Ta<f32>>::u();
        let mut r_3856: f64 = f64::NAN;
        let mut x_3857: i64 = 0;
        let mut y_3858: f64 = f64::NAN;
        let mut p_3859: f64 = f64::NAN;
        let mut q_3860: f64 = f64::NAN;
        let mut X_3861: f64 = f64::NAN;
        let mut Y_3862: f64 = f64::NAN;
        let mut i_3863: i64 = 0;
        let mut j_3864: i64 = 0;
        let mut u_3865: f64 = f64::NAN;
        let mut v_3866: f64 = f64::NAN;
        let mut a_3867: f64 = f64::NAN;
        let mut b_3868: f64 = f64::NAN;
        let mut c_3869: f64 = f64::NAN;
        let mut d_3870: f64 = f64::NAN;
        let mut e_3871: f64 = f64::NAN;
        let mut t_3872: f64 = f64::NAN;
        let mut fx_3873: f64 = f64::NAN;
        let mut fy_3874: f64 = f64::NAN;
        let mut ax_3875: f64 = f64::NAN;
        let mut ay_3876: f64 = f64::NAN;
        let mut hu_3877: f64 = f64::NAN;
        let mut hd_3878: f64 = f64::NAN;
        let mut g_3879: f64 = f64::NAN;
        let mut q_2_7783: f64 = f64::NAN;
        m_3849 = f_3847.m_.get();
        w_3850 = m_3849.w_.get();
        h_3851 = m_3849.h_.get();
        s_3852 = (w_3850 + 2.0);
        A_3853 = m_3849.A_.get();
        H_3854 = m_3849.H_.get();
        U_3855 = m_3849.U_.get();
        r_3856 = f_3847.row_.get();
        t_3872 = (f_3847.t_.get() + f_3847.id_.get());
        fx_3873 = (0.17 / m_3849.sx_.get());
        fy_3874 = (0.17 / m_3849.sy_.get());
        ax_3875 = (2.5 * m_3849.sx_.get());
        ay_3876 = (2.1 * m_3849.sy_.get());
        hu_3877 = hw_3848[1];
        hd_3878 = (hw_3848[0] + hw_3848[2]);
        y_3858 = (if tr(f_3847.fresh_.get()) { 0.0 } else { r_3856 });;
        'l1: while (y_3858 < h_3851) {
            g_3879 = (1.0 - ((0.6 * y_3858) / h_3851));;
            x_3857 = 0;;
            'l2: while ((x_3857 as f64) < w_3850) {
                'c2: {
                    p_3859 = ((y_3858 * w_3850) + (x_3857 as f64));;
                    q_3860 = ((((y_3858 + 1.0) * s_3852) + (x_3857 as f64)) + 1.0);;
                    if (((((A_3853.getf(q_3860) + A_3853.getf((q_3860 - 1.0))) + A_3853.getf((q_3860 + 1.0))) + A_3853.getf((q_3860 - s_3852))) + A_3853.getf((q_3860 + s_3852))) == 0.0) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    X_3861 = (((x_3857 + 1) as f64) + ((self.f_nz_591(((x_3857 as f64) * fx_3873), ((y_3858 * fy_3874) + (t_3872 * 0.1))) * ax_3875) * g_3879));;
                    Y_3862 = ((y_3858 + 1.0) + ((self.f_nz_591((((x_3857 as f64) * fx_3873) + 31.0), (((y_3858 * fy_3874) + (t_3872 * 0.13)) + 9.0)) * ay_3876) * g_3879));;
                    if (X_3861 < 1.0) {
                        X_3861 = 1.0;;
                    } else {
                        if (X_3861 > w_3850) {
                            X_3861 = w_3850;;
                        }
                    }
                    if (Y_3862 < 1.0) {
                        Y_3862 = 1.0;;
                    } else {
                        if (Y_3862 > h_3851) {
                            Y_3862 = h_3851;;
                        }
                    }
                    i_3863 = (i32f(X_3861) | i32i(0));;
                    j_3864 = (i32f(Y_3862) | i32i(0));;
                    u_3865 = (X_3861 - (i_3863 as f64));;
                    v_3866 = (Y_3862 - (j_3864 as f64));;
                    q_2_7783 = (((j_3864 as f64) * s_3852) + (i_3863 as f64));;
                    a_3867 = ((A_3853.getf(q_2_7783) * (1.0 - u_3865)) * (1.0 - v_3866));;
                    b_3868 = ((A_3853.getf((q_2_7783 + 1.0)) * u_3865) * (1.0 - v_3866));;
                    c_3869 = ((A_3853.getf((q_2_7783 + s_3852)) * (1.0 - u_3865)) * v_3866);;
                    d_3870 = ((A_3853.getf(((q_2_7783 + s_3852) + 1.0)) * u_3865) * v_3866);;
                    e_3871 = (((a_3867 + b_3868) + c_3869) + d_3870);;
                    if (e_3871 < 0.05) {
                        m_3849.a_.r().setif(p_3859, 0);;
                        break 'c2;
                    }
                    m_3849.a_.r().setf(p_3859, (if (e_3871 > 0.72) { 1.0 } else { ((e_3871 - 0.05) * 1.49) }));;
                    m_3849.t_.r().setf(p_3859, (((((((H_3854.getf(q_2_7783) * a_3867) + (H_3854.getf((q_2_7783 + 1.0)) * b_3868)) + (H_3854.getf((q_2_7783 + s_3852)) * c_3869)) + (H_3854.getf(((q_2_7783 + s_3852) + 1.0)) * d_3870)) * hd_3878) + (((((U_3855.getf(q_2_7783) * a_3867) + (U_3855.getf((q_2_7783 + 1.0)) * b_3868)) + (U_3855.getf((q_2_7783 + s_3852)) * c_3869)) + (U_3855.getf(((q_2_7783 + s_3852) + 1.0)) * d_3870)) * hu_3877)) / e_3871));;
                }
                x_3857 = x_3857 + 1;
            }
            y_3858 = (y_3858 + ((if tr(f_3847.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3847.row_.set(((r_3856 + 1.0) % 3.0));;
        f_3847.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3894: &R<S21>, x_3895: i64) -> f64 {
        return f_3894.ground_.get();
    }

    fn f_rain_604(&self, f_3896: &R<S21>, buf_3897: &Ta<u8>, bw_3898: f64, bh_3899: f64, X_3900: i64, mask_3901: &Arr<f64>) {
        let mut m_3902: R<S25> = <R<S25>>::u();
        let mut R_3903: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3904: i64 = 0;
        let mut x_3905: i64 = 0;
        let mut y_3906: f64 = f64::NAN;
        let mut r_3907: [f64; 4] = <[f64; 4]>::u();
        let mut a_3908: f64 = f64::NAN;
        let mut e_3909: f64 = f64::NAN;
        let mut j_3910: f64 = f64::NAN;
        let mut d_3911: i64 = 0;
        let mut xs_3912: i64 = 0;
        let mut x0_3913: f64 = f64::NAN;
        let mut x1_3914: f64 = f64::NAN;
        let mut sl_3915: f64 = f64::NAN;
        let mut n_3916: f64 = f64::NAN;
        let mut c_3917: Ta<f64> = <Ta<f64>>::u();
        let mut K_3918: f64 = f64::NAN;
        m_3902 = f_3896.m_.get();
        R_3903 = m_3902.rn_.get();
        c_3917 = f_3896.c_.get();
        K_3918 = (148.0 * m_3902.sx_.get());
        i_3904 = 0;;
        'l1: while (i_3904 < R_3903.len()) {
            r_3907 = R_3903.get(i_3904);;
            x0_3913 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[1]) } else { (r_3907[0] + 10.0) }) * m_3902.sx_.get());;
            x1_3914 = ((if m_3902.fl_.get() { (((148 - 10) as f64) - r_3907[0]) } else { (r_3907[1] + 10.0) }) * m_3902.sx_.get());;
            sl_3915 = (((if m_3902.fl_.get() { (-1) } else { 1 }) as f64) * r_3907[3]);;
            x_3905 = i64f(m::ceil(x0_3913));;
            'l2: while (((x_3905 as f64) < x1_3914) && ((x_3905 as f64) < K_3918)) {
                'c2: {
                    if (m_3902.by_.r().geti(x_3905) < 0) {
                        break 'c2;
                    }
                    e_3909 = ((m::min(m::min(1.0, ((((x_3905 as f64) - x0_3913) + 1.0) / (7.0 * m_3902.sx_.get()))), ((x1_3914 - (x_3905 as f64)) / (7.0 * m_3902.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3905 as f64) * 0.23) / m_3902.sx_.get()) + 7.0), ((f_3896.t_.get() * 0.14) + ((i_3904 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3905 as f64) * 0.7), ((f_3896.t_.get() * 0.3) + 20.0))))) * f_3896.rain_.get());;
                    if (e_3909 <= 0.02) {
                        break 'c2;
                    }
                    y_3906 = (m_3902.Y_.get() + (m_3902.by_.r().geti(x_3905) as f64));;
                    n_3916 = m::min((r_3907[2] * m_3902.sy_.get()), ((self.f_gnd_603_0(&f_3896, (x_3905 + X_3900)) - y_3906) + 1.0));;
                    d_3911 = 0;;
                    'l3: while ((d_3911 as f64) < n_3916) {
                        'c3: {
                            xs_3912 = ((X_3900 + x_3905) - i64f(m::round(((((y_3906 + (d_3911 as f64)) - m_3902.Y_.get()) - (26.0 * m_3902.sy_.get())) * sl_3915))));;
                            if (((((((xs_3912 as f64) < f_3896.x0_.get()) || ((xs_3912 as f64) >= f_3896.x1_.get())) || ((y_3906 + (d_3911 as f64)) < f_3896.y0_.get())) || ((y_3906 + (d_3911 as f64)) >= f_3896.y1_.get())) || ((y_3906 + (d_3911 as f64)) >= bh_3899)) || (mask_3901.clone().some() && !tr(mask_3901.getf((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)))))) {
                                break 'c3;
                            }
                            a_3908 = (e_3909 * (1.0 - ((d_3911 as f64) / n_3916)));;
                            j_3910 = ((((y_3906 + (d_3911 as f64)) * bw_3898) + (xs_3912 as f64)) * 3.0);;
                            { let t0 = j_3910; let t1 = buf_3897.getif(t0); let t2 = ((t1 as f64) + ((c_3917.get(6) - (buf_3897.getif(j_3910) as f64)) * a_3908)); buf_3897.setf(t0, t2);  };
                            { let t3 = (j_3910 + 1.0); let t4 = buf_3897.getif(t3); let t5 = ((t4 as f64) + ((c_3917.get(7) - (buf_3897.getif((j_3910 + 1.0)) as f64)) * a_3908)); buf_3897.setf(t3, t5);  };
                            { let t6 = (j_3910 + 2.0); let t7 = buf_3897.getif(t6); let t8 = ((t7 as f64) + ((c_3917.get(8) - (buf_3897.getif((j_3910 + 2.0)) as f64)) * a_3908)); buf_3897.setf(t6, t8);  };
                        }
                        d_3911 = d_3911 + 1;
                    }
                }
                x_3905 = x_3905 + 1;
            }
            i_3904 = i_3904 + 1;
        }
    }

    fn f_R_607(&self, sd_3925: f64, r_3936: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3925, (50 + { let o_ = r_3936.get(); r_3936.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3950: i64, y_3951: f64, a_3952: f64, f_3919: &R<S21>) {
        if (f_3919.pn_.get() < 200.0) {
            f_3919.pp_.r().setif((f_3919.pn_.get() * 2.0), x_3950);;
            f_3919.pp_.r().setf(((f_3919.pn_.get() * 2.0) + 1.0), y_3951);;
            { let t0 = f_3919.pa_.get(); let t2 = {  let t1 = f_3919.pn_.get(); let n_ = t1 + 1.0; f_3919.pn_.set(n_); t1 }; let t3 = a_3952; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3919: &R<S21>, X_3920: i64, bw_3921: f64, bh_3922: f64, mask_3923: &Arr<f64>) {
        let mut m_3924: R<S25> = <R<S25>>::u();
        let mut sd_3925: f64 = f64::NAN;
        let mut i_3926: i64 = 0;
        let mut k_3927: i64 = 0;
        let mut x_3928: i64 = 0;
        let mut y_3929: f64 = f64::NAN;
        let mut y0_3930: f64 = f64::NAN;
        let mut g_3931: f64 = f64::NAN;
        let mut n_3932: i64 = 0;
        let mut d_3933: i64 = 0;
        let mut v_3934: f64 = f64::NAN;
        let mut run_3935: f64 = f64::NAN;
        let r_3936 = Cell::new(0);
        let mut bn_3937: i64 = 0;
        let mut bx_3938: f64 = f64::NAN;
        let mut by_3939: f64 = f64::NAN;
        let mut len_3940: f64 = f64::NAN;
        let mut ok_3941: i64 = 0;
        let mut S_3942: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3943: i64 = 0;
        let mut best_3944: i64 = 0;
        let mut bo_3945: f64 = f64::NAN;
        let mut xx_3946: f64 = f64::NAN;
        let mut lean_3947: f64 = f64::NAN;
        let mut lean_2_7819: f64 = f64::NAN;
        let mut run_2_7820: i64 = 0;
        let mut x_3_7822: i64 = 0;
        let mut k_3_7824: i64 = 0;
        let mut k_4_7825: f64 = f64::NAN;
        let mut k_5_7826: i64 = 0;
        let mut k_6_7827: i64 = 0;
        let mut k_7_7828: i64 = 0;
        let mut y0_3_7830: f64 = f64::NAN;
        let mut g_3_7832: f64 = f64::NAN;
        let mut n_3_7834: f64 = f64::NAN;
        let mut y_3_7837: f64 = f64::NAN;
        let mut y_4_7838: i64 = 0;
        let mut v_3_7840: f64 = f64::NAN;
        let mut v_4_7841: f64 = f64::NAN;
        let mut xx_2_7842: f64 = f64::NAN;
        let mut d_2_7843: i64 = 0;
        let mut i_3_7845: i64 = 0;
        let mut bn_3_7847: i64 = 0;
        m_3924 = f_3919.m_.get();
        sd_3925 = ((f_3919.id_.get() + (f_3919.storm_.get() * 31.0)) + (f_3919.nb_.get() * 7.0));
        r_3936.set(0);
        S_3942 = Arr::<[f64; 3]>::of(vec![]);
        best_3944 = (-1);
        bo_3945 = -1.0;
        f_3919.pn_.set(0.0);;
        f_3919.bid_.set(f_3919.nb_.get());;
        lean_3947 = ((f_3919.free_.get()[0] + f_3919.free_.get()[1]) / 2.0);;
        run_3935 = (((f_3919.free_.get()[1] - f_3919.free_.get()[0]) * 0.5) + 6.0);;
        tr_3943 = 0;;
        'l1: while (tr_3943 < 18) {
            'c1: {
                x_3928 = i64f(m::round((lean_3947 + (((self.f_R_607(sd_3925, &r_3936) * 2.0) - 1.0) * run_3935))));;
                if (((x_3928 as f64) < (f_3919.x0_.get() + 4.0)) || ((x_3928 as f64) > (f_3919.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3927 = (x_3928 - X_3920);;
                if (((k_3927 < 0) || ((k_3927 as f64) >= m_3924.w_.get())) || (m_3924.by_.r().geti(k_3927) < 0)) {
                    break 'c1;
                }
                y0_3930 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3927) as f64));;
                g_3931 = self.f_gnd_603_0(&f_3919, x_3928);;
                ok_3941 = { let a_ = 0; n_3932 = a_; a_ };;
                y_3929 = y0_3930;;
                'l2: while (y_3929 < g_3931) {
                    n_3932 = n_3932 + 1;
                    if (!mask_3923.clone().some() || ((tr(mask_3923.getf(((y_3929 * bw_3921) + (x_3928 as f64)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) + 2.0)))) && tr(mask_3923.getf((((y_3929 * bw_3921) + (x_3928 as f64)) - 2.0))))) {
                        ok_3941 = ok_3941 + 1;
                    }
                    y_3929 = y_3929 + 1.0;
                }
                if (n_3932 < 4) {
                    break 'c1;
                }
                v_3934 = (((((ok_3941 as f64) / (n_3932 as f64)) + (0.35 * m::min(1.0, (((m_3924.by_.r().geti(k_3927) - m_3924.ty_.r().geti(k_3927)) as f64) / (17.0 * m_3924.sy_.get()))))) - ((0.25 * m::abs(((x_3928 as f64) - f_3919.px_.get()))) / (f_3919.x1_.get() - f_3919.x0_.get()))) + (0.1 * self.f_R_607(sd_3925, &r_3936)));;
                if ((((ok_3941 as f64) / (n_3932 as f64)) > 0.6) && (v_3934 > bo_3945)) {
                    bo_3945 = v_3934;;
                    best_3944 = x_3928;;
                }
            }
            tr_3943 = tr_3943 + 1;
        }
        if (best_3944 < 0) {
            return;
        }
        x_3_7822 = best_3944;;
        k_3_7824 = (x_3_7822 - X_3920);;
        y0_3_7830 = (m_3924.Y_.get() + (m_3924.by_.r().geti(k_3_7824) as f64));;
        g_3_7832 = self.f_gnd_603_0(&f_3919, x_3_7822);;
        f_3919.bx_.set((x_3_7822 as f64));;
        f_3919.by_.set(y0_3_7830);;
        n_3_7834 = (g_3_7832 - y0_3_7830);;
        lean_2_7819 = ((self.f_R_607(sd_3925, &r_3936) - 0.5) * 0.7);;
        v_3_7840 = 0.0;;
        run_2_7820 = 0;;
        xx_3946 = (x_3_7822 as f64);;
        d_3933 = (if (self.f_R_607(sd_3925, &r_3936) < 0.5) { (-1) } else { 1 });;
        y_3_7837 = (y0_3_7830 - 3.0);;
        'l3: while (y_3_7837 < g_3_7832) {
            if ({ let o_ = run_2_7820; run_2_7820 = o_ - 1; o_ } <= 0) {
                d_3933 = (if (m::abs((xx_3946 - (x_3_7822 as f64))) > (3.0 + (n_3_7834 * 0.2))) { (if (xx_3946 > (x_3_7822 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3925, &r_3936) < 0.72) { (-d_3933) } else { d_3933 }) });;
                k_4_7825 = self.f_R_607(sd_3925, &r_3936);;
                v_3_7840 = (((d_3933 as f64) * (if (k_4_7825 < 0.3) { 0.2 } else { (if (k_4_7825 < 0.65) { 0.5 } else { (if (k_4_7825 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7819);;
                run_2_7820 = (if ((v_3_7840 * v_3_7840) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 3.6)))) });;
            }
            i_3926 = i64f(m::round(xx_3946));;
            xx_3946 = self.f_cl_590_0((xx_3946 + v_3_7840), (f_3919.x0_.get() + 1.0), (f_3919.x1_.get() - 2.0));;
            k_5_7826 = i64f(m::round(xx_3946));;
            self.f_put_606(i_3926, y_3_7837, (if (y_3_7837 < y0_3_7830) { (0.35 + (0.2 * ((y_3_7837 - y0_3_7830) + 3.0))) } else { 1.0 }), &f_3919);
            if ((k_5_7826 - i_3926).abs() > 1) {
                bn_3937 = (i_3926 + (if (k_5_7826 > i_3926) { 1 } else { (-1) }));;
                'l4: while (bn_3937 != k_5_7826) {
                    self.f_put_606(bn_3937, y_3_7837, (if (y_3_7837 < y0_3_7830) { 0.4 } else { 1.0 }), &f_3919);
                    bn_3937 = (bn_3937 + (if (k_5_7826 > i_3926) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3942.push([(i_3926 as f64), y_3_7837, v_3_7840]);
            y_3_7837 = y_3_7837 + 1.0;
        }
        bn_3_7847 = (if (n_3_7834 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3925, &r_3936) * 2.99)))) });;
        i_3_7845 = 0;;
        'l5: while (i_3_7845 < bn_3_7847) {
            'c5: {
                k_6_7827 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7845 as f64) + (self.f_R_607(sd_3925, &r_3936) * 0.8))) / (bn_3_7847 as f64))) * n_3_7834))));;
                if (k_6_7827 >= (S_3942.len() - 2)) {
                    break 'c5;
                }
                bx_3938 = S_3942.at(k_6_7827)[0];;
                by_3939 = S_3942.at(k_6_7827)[1];;
                d_2_7843 = (if ((i_3_7845 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3925, 3) < 0.5) {
                    d_2_7843 = (-d_2_7843);;
                }
                len_3940 = m::min(((g_3_7832 - 1.0) - by_3939), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3925, &r_3936))) * n_3_7834)))) as f64));;
                v_4_7841 = ((d_2_7843 as f64) * (0.8 + (self.f_R_607(sd_3925, &r_3936) * 0.7)));;
                xx_2_7842 = (bx_3938 + (d_2_7843 as f64));;
                y_4_7838 = 1;;
                'l6: while ((y_4_7838 as f64) <= len_3940) {
                    self.f_put_606(i64f(m::round(xx_2_7842)), (by_3939 + (y_4_7838 as f64)), (0.72 - ((0.5 * (y_4_7838 as f64)) / len_3940)), &f_3919);
                    k_7_7828 = i64f(m::round(xx_2_7842));;
                    xx_2_7842 = (xx_2_7842 + (v_4_7841 * (0.45 + (1.0 * self.f_R_607(sd_3925, &r_3936)))));;
                    if ((((i64f(m::round(xx_2_7842)) - k_7_7828)).abs() > 1) && ((y_4_7838 as f64) < len_3940)) {
                        self.f_put_606((k_7_7828 + d_2_7843), (by_3939 + (y_4_7838 as f64)), (0.66 - ((0.5 * (y_4_7838 as f64)) / len_3940)), &f_3919);
                    }
                    y_4_7838 = y_4_7838 + 1;
                }
            }
            i_3_7845 = i_3_7845 + 1;
        }
    }

    fn f_dot_609(&self, x_3973: i64, y_3974: i64, r_3975: f64, g_3976: f64, bl_3977: f64, a_3978: f64, f_3953: &R<S21>, bh_3956: f64, mask_3959: &Arr<f64>, bw_3955: f64, buf_3954: &Ta<u8>) {
        let mut j_6547: f64 = f64::NAN;
        if ((((((x_3973 as f64) < f_3953.x0_.get()) || ((x_3973 as f64) >= f_3953.x1_.get())) || ((y_3974 as f64) < f_3953.y0_.get())) || ((y_3974 as f64) >= bh_3956)) || (mask_3959.clone().some() && !tr(mask_3959.getf((((y_3974 as f64) * bw_3955) + (x_3973 as f64)))))) {
            return;
        }
        j_6547 = ((((y_3974 as f64) * bw_3955) + (x_3973 as f64)) * 3.0);;
        { let t0 = j_6547; let t1 = buf_3954.getif(t0); let t2 = ((t1 as f64) + ((r_3975 - (buf_3954.getif(j_6547) as f64)) * a_3978)); buf_3954.setf(t0, t2);  };
        { let t3 = (j_6547 + 1.0); let t4 = buf_3954.getif(t3); let t5 = ((t4 as f64) + ((g_3976 - (buf_3954.getif((j_6547 + 1.0)) as f64)) * a_3978)); buf_3954.setf(t3, t5);  };
        { let t6 = (j_6547 + 2.0); let t7 = buf_3954.getif(t6); let t8 = ((t7 as f64) + ((bl_3977 - (buf_3954.getif((j_6547 + 2.0)) as f64)) * a_3978)); buf_3954.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3953: &R<S21>, buf_3954: &Ta<u8>, bw_3955: f64, bh_3956: f64, X_3957: i64, hw_3958: [f64; 3], mask_3959: &Arr<f64>) {
        let mut i_3960: i64 = 0;
        let mut x_3961: i64 = 0;
        let mut y_3962: i64 = 0;
        let mut a_3963: f64 = f64::NAN;
        let mut k_3965: i64 = 0;
        let mut b_3966: f64 = f64::NAN;
        let mut core_3967: f64 = f64::NAN;
        let mut hr_3968: f64 = f64::NAN;
        let mut hg_3969: i64 = 0;
        let mut hb_3970: f64 = f64::NAN;
        let mut q_3971: f64 = f64::NAN;
        let mut q_2_7855: f64 = f64::NAN;
        b_3966 = f_3953.bolt_.get();
        core_3967 = m::min(1.0, (b_3966 * 1.25));
        hr_3968 = (210.0 + (45.0 * hw_3958[1]));
        hg_3969 = 200;
        hb_3970 = (255.0 - (40.0 * hw_3958[1]));
        if !same(f_3953.bid_.get(), f_3953.nb_.get()) {
            self.f_forge_605(&f_3953, X_3957, bw_3955, bh_3956, &mask_3959);
        }
        k_3965 = 0;;
        'l1: while (k_3965 < 2) {
            i_3960 = 0;;
            'l2: while ((i_3960 as f64) < f_3953.pn_.get()) {
                x_3961 = f_3953.pp_.r().geti((i_3960 * 2));;
                y_3962 = f_3953.pp_.r().geti(((i_3960 * 2) + 1));;
                a_3963 = f_3953.pa_.r().get(i_3960);;
                if !(k_3965 != 0) {
                    q_3971 = (((0.3 * b_3966) * a_3963) * a_3963);;
                    if (q_3971 > 0.02) {
                        self.f_dot_609((x_3961 - 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                        self.f_dot_609((x_3961 + 1), y_3962, hr_3968, (hg_3969 as f64), hb_3970, q_3971, &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                    }
                } else {
                    q_2_7855 = self.f_cl_590_1(((b_3966 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3961, y_3962, (hr_3968 + ((255.0 - hr_3968) * q_2_7855)), ((hg_3969 as f64) + (((254 - hg_3969) as f64) * q_2_7855)), (hb_3970 + ((246.0 - hb_3970) * q_2_7855)), (core_3967 * a_3963), &f_3953, bh_3956, &mask_3959, bw_3955, &buf_3954);
                }
                i_3960 = i_3960 + 1;
            }
            k_3965 = k_3965 + 1;
        }
    }

    fn f_draw_610(&self, f_3979: &R<S21>, buf_3980: &Ta<u8>, bw_3981: f64, bh_3982: f64, hw_3983: [f64; 3], sky_3984: &Arr<Arr<f64>>, tones_3985: &Arr<Arr<f64>>, mask_3986: &Arr<f64>) {
        let mut m_3987: R<S25> = <R<S25>>::u();
        let mut c_3988: Ta<f64> = <Ta<f64>>::u();
        let mut w_3989: f64 = f64::NAN;
        let mut h_3990: f64 = f64::NAN;
        let mut X_3991: i64 = 0;
        let mut Y_3992: f64 = f64::NAN;
        let mut x_3993: f64 = f64::NAN;
        let mut y_3994: i64 = 0;
        let mut p_3995: f64 = f64::NAN;
        let mut a_3996: f64 = f64::NAN;
        let mut v_3997: f64 = f64::NAN;
        let mut g_3998: f64 = f64::NAN;
        let mut i_3999: i64 = 0;
        let mut j_4000: f64 = f64::NAN;
        let mut k_4001: f64 = f64::NAN;
        let mut q_4002: f64 = f64::NAN;
        let mut n_4003: f64 = f64::NAN;
        let mut H_4004: f64 = f64::NAN;
        let mut xa_4005: f64 = f64::NAN;
        let mut xb_4006: f64 = f64::NAN;
        let mut F_4007: f64 = f64::NAN;
        let mut e_4008: i64 = 0;
        let mut Z_4009: f64 = f64::NAN;
        let mut E_4010: R<S26> = <R<S26>>::u();
        let mut L_4011: f64 = f64::NAN;
        let mut M_4012: f64 = f64::NAN;
        let mut R_4013: f64 = f64::NAN;
        let mut lv_4014: f64 = f64::NAN;
        let mut hz_4015: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7857: f64 = f64::NAN;
        let mut R_2_7858: f64 = f64::NAN;
        let mut x_3_7861: f64 = f64::NAN;
        let mut x_4_7862: f64 = f64::NAN;
        let mut v_3_7864: f64 = f64::NAN;
        let mut v_4_7865: f64 = f64::NAN;
        let mut v_5_7866: f64 = f64::NAN;
        let mut v_6_7867: f64 = f64::NAN;
        let mut v_7_7868: f64 = f64::NAN;
        let mut v_8_7869: f64 = f64::NAN;
        let mut y_3_7871: f64 = f64::NAN;
        let mut y_4_7872: f64 = f64::NAN;
        let mut E_2_7874: R<S26> = <R<S26>>::u();
        let mut q_2_7875: f64 = f64::NAN;
        let mut p_3_7877: f64 = f64::NAN;
        let mut j_3_7880: f64 = f64::NAN;
        let mut i_3_7884: f64 = f64::NAN;
        m_3987 = f_3979.m_.get();
        c_3988 = f_3979.c_.get();
        e_4008 = 0;
        Z_4009 = m::min(1.0, (f_3979.sl_.get() * 7.0));
        lv_4014 = f_3979.levels_.get();
        if (!tr(f_3979.on_.get()) || !m_3987.clone().some()) {
            return;
        }
        w_3989 = m_3987.w_.get();;
        h_3990 = m_3987.h_.get();;
        L_4011 = m_3987.L_.r().get(0);;
        M_4012 = m_3987.L_.r().get(1);;
        X_3991 = i64f(m::round(f_3979.X_.get()));;
        Y_3992 = m_3987.Y_.get();;
        self.f_ramp_602(&f_3979, hw_3983, &sky_3984, &tones_3985);
        self.f_boil_600(&f_3979, hw_3983);
        hz_4015 = (if sky_3984.clone().some() { sky_3984.get((sky_3984.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3979.rain_.get() > 0.0) {
            self.f_rain_604(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, &mask_3986);
        }
        F_4007 = f_3979.flash_.get();;
        if (F_4007 > 0.01) {
            R_4013 = ((15.0 * m_3987.sx_.get()) + 2.0);;
            x_3993 = (-L_4011);;
            'l1: while (x_3993 < (w_3989 + M_4012)) {
                v_3997 = (((x_3993 + (X_3991 as f64)) - f_3979.fx_.get()) / R_4013);;
                m_3987.gx_.r().setf((x_3993 + 50.0), m::exp(((-v_3997) * v_3997)));;
                x_3993 = x_3993 + 1.0;
            }
            R_2_7858 = ((10.0 * m_3987.sy_.get()) + 1.5);;
            y_3994 = 0;;
            'l2: while ((y_3994 as f64) < h_3990) {
                v_3_7864 = ((((y_3994 as f64) + Y_3992) - f_3979.fy_.get()) / R_2_7858);;
                if (v_3_7864 > 0.0) {
                    v_3_7864 = (v_3_7864 * 1.15);;
                }
                m_3987.gy_.r().set(y_3994, m::exp(((-v_3_7864) * v_3_7864)));;
                y_3994 = y_3994 + 1;
            }
        } else {
            F_4007 = 0.0;;
        }
        xa_4005 = m::max((-L_4011), (f_3979.x0_.get() - (X_3991 as f64)));;
        xb_4006 = m::min((w_3989 + M_4012), (f_3979.x1_.get() - (X_3991 as f64)));;
        y_3_7871 = m::max(0.0, (f_3979.y0_.get() - Y_3992));;
        'l3: while (((y_3_7871 < h_3990) && ((y_3_7871 + Y_3992) < f_3979.y1_.get())) && ((y_3_7871 + Y_3992) < bh_3982)) {
            H_4004 = (if hz_4015.clone().some() { (f_3979.haze_.get() * self.f_cl_590_1(((y_3_7871 - (20.0 * m_3987.sy_.get())) / (14.0 * m_3987.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7861 = xa_4005;;
            'l4: while (x_3_7861 < xb_4006) {
                'c4: {
                    e_2_7857 = 0.0;;
                    if ((x_3_7861 < 0.0) || (x_3_7861 >= w_3989)) {
                        E_4010 = m_3987.en_.r().get((if (x_3_7861 < 0.0) { 0 } else { 1 }));;
                        q_4002 = (if (x_3_7861 < 0.0) { (((y_3_7871 * L_4011) - 1.0) - x_3_7861) } else { (((y_3_7871 * M_4012) + x_3_7861) - w_3989) });;
                        if (E_4010.k_.r().getf(q_4002) == 0.0) {
                            break 'c4;
                        }
                        p_3995 = (E_4010.p_.r().getif(q_4002) as f64);;
                        a_3996 = (m_3987.a_.r().getf(p_3995) * E_4010.k_.r().getf(q_4002));;
                        e_2_7857 = E_4010.m_.r().getf((if (x_3_7861 < 0.0) { (-1.0 - x_3_7861) } else { (x_3_7861 - w_3989) }));;
                    } else {
                        p_3995 = ((y_3_7871 * w_3989) + x_3_7861);;
                        a_3996 = m_3987.a_.r().getf(p_3995);;
                        if (Z_4009 > 0.0) {
                            a_3996 = (a_3996 * (1.0 - (Z_4009 * m_3987.F_.r().getf(p_3995))));;
                            if (x_3_7861 < 3.0) {
                                p_3995 = (p_3995 + (3.0 - x_3_7861));;
                            } else {
                                if (x_3_7861 > (w_3989 - 4.0)) {
                                    p_3995 = (p_3995 - ((x_3_7861 - w_3989) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3996 == 0.0) {
                        break 'c4;
                    }
                    j_4000 = ((((y_3_7871 + Y_3992) * bw_3981) + x_3_7861) + (X_3991 as f64));;
                    if (mask_3986.clone().some() && !tr(mask_3986.getf(j_4000))) {
                        break 'c4;
                    }
                    v_4_7865 = (m_3987.t_.r().getf(p_3995) * 7.4);;
                    if (e_2_7857 != 0.0) {
                        v_4_7865 = (v_4_7865 + ((E_4010.v_.r().getf(q_4002) - v_4_7865) * e_2_7857));;
                    }
                    g_3998 = 0.0;;
                    if (F_4007 > 0.0) {
                        g_3998 = (m_3987.gx_.r().getf((x_3_7861 + 50.0)) * m_3987.gy_.r().getf(y_3_7871));;
                        v_4_7865 = (v_4_7865 + ((F_4007 * ((g_3998 * (2.1 + (0.5 * v_4_7865))) + 0.45)) * (if tr(lv_4014) { 0.55 } else { 1.0 })));;
                        g_3998 = (g_3998 * (F_4007 * 0.35));;
                    }
                    if tr(lv_4014) {
                        if (a_3996 < 0.5) {
                            break 'c4;
                        }
                        a_3996 = 1.0;;
                        v_5_7866 = ((((i64f(m::floor(((v_4_7865 / 8.0) * lv_4014))) as f64) + 0.5) / lv_4014) * 7.99);;
                        if ((v_5_7866 > 7.99) && (F_4007 == 0.0)) {
                            v_5_7866 = 7.99;;
                        }
                        k_4001 = (v_5_7866 - ((i32f(v_5_7866) | i32i(0)) as f64));;
                        i_3999 = (i32f(v_5_7866) | i32i(0));;
                    } else {
                        i_3999 = (i32f(v_4_7865) | i32i(0));;
                        v_4_7865 = (v_4_7865 - (i_3999 as f64));;
                        k_4001 = (if (i_3999 > 6) { v_4_7865 } else { (if (v_4_7865 > 0.68) { ((v_4_7865 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3999 > 7) && (F_4007 == 0.0)) {
                        i_3999 = 7;;
                        k_4001 = 0.0;;
                    } else {
                        if (i_3999 > 8) {
                            i_3999 = 9;;
                            k_4001 = 0.0;;
                        }
                    }
                    q_4002 = ((i_3999 * 3) as f64);;
                    j_4000 = (j_4000 * 3.0);;
                    n_4003 = (H_4004 * (1.0 - g_3998));;
                    v_6_7867 = (c_3988.getf(q_4002) + ((c_3988.getf((q_4002 + 3.0)) - c_3988.getf(q_4002)) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_6_7867 = (v_6_7867 + ((hz_4015.get(0) - v_6_7867) * n_4003));;
                    }
                    { let t0 = j_4000; let t1 = buf_3980.getif(t0); let t2 = ((t1 as f64) + ((v_6_7867 - (buf_3980.getif(j_4000) as f64)) * a_3996)); buf_3980.setf(t0, t2);  };
                    v_7_7868 = (c_3988.getf((q_4002 + 1.0)) + ((c_3988.getf((q_4002 + 4.0)) - c_3988.getf((q_4002 + 1.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_7_7868 = (v_7_7868 + ((hz_4015.get(1) - v_7_7868) * n_4003));;
                    }
                    { let t3 = (j_4000 + 1.0); let t4 = buf_3980.getif(t3); let t5 = ((t4 as f64) + ((v_7_7868 - (buf_3980.getif((j_4000 + 1.0)) as f64)) * a_3996)); buf_3980.setf(t3, t5);  };
                    v_8_7869 = (c_3988.getf((q_4002 + 2.0)) + ((c_3988.getf((q_4002 + 5.0)) - c_3988.getf((q_4002 + 2.0))) * k_4001));;
                    if (n_4003 > 0.0) {
                        v_8_7869 = (v_8_7869 + ((hz_4015.get(2) - v_8_7869) * n_4003));;
                    }
                    { let t6 = (j_4000 + 2.0); let t7 = buf_3980.getif(t6); let t8 = ((t7 as f64) + ((v_8_7869 - (buf_3980.getif((j_4000 + 2.0)) as f64)) * a_3996)); buf_3980.setf(t6, t8);  };
                }
                x_3_7861 = x_3_7861 + 1.0;
            }
            y_3_7871 = y_3_7871 + 1.0;
        }
        if ((m_3987.c_.get() == 2.0) && (Y_3992 > f_3979.y0_.get())) {
            y_4_7872 = f_3979.y0_.get();;
            'l5: while (y_4_7872 < Y_3992) {
                x_4_7862 = f_3979.x0_.get();;
                'l6: while (x_4_7862 < f_3979.x1_.get()) {
                    'c6: {
                        p_3_7877 = (x_4_7862 - (X_3991 as f64));;
                        if ((p_3_7877 < (-L_4011)) || (p_3_7877 >= (w_3989 + M_4012))) {
                            break 'c6;
                        }
                        if ((p_3_7877 < 0.0) || (p_3_7877 >= w_3989)) {
                            E_2_7874 = m_3987.en_.r().get((if (p_3_7877 < 0.0) { 0 } else { 1 }));;
                            q_2_7875 = (if (p_3_7877 < 0.0) { (-1.0 - p_3_7877) } else { (p_3_7877 - w_3989) });;
                            if ((E_2_7874.k_.r().getf(q_2_7875) * m_3987.a_.r().get(E_2_7874.p_.r().getif(q_2_7875))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3987.a_.r().getf(p_3_7877) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7880 = (((y_4_7872 * bw_3981) + x_4_7862) * 3.0);;
                        if (mask_3986.clone().some() && !tr(mask_3986.getf((j_3_7880 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7884 = (((Y_3992 * bw_3981) + x_4_7862) * 3.0);;
                        buf_3980.setif(j_3_7880, buf_3980.getif(i_3_7884));;
                        buf_3980.setif((j_3_7880 + 1.0), buf_3980.getif((i_3_7884 + 1.0)));;
                        buf_3980.setif((j_3_7880 + 2.0), buf_3980.getif((i_3_7884 + 2.0)));;
                    }
                    x_4_7862 = x_4_7862 + 1.0;
                }
                y_4_7872 = y_4_7872 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3713.getf(f_3979.bs_.get())) && (f_3979.ub_.get() < 0.3)) && !same(f_3979.bid_.get(), f_3979.nb_.get())) {
            self.f_forge_605(&f_3979, X_3991, bw_3981, bh_3982, &mask_3986);
        }
        if (f_3979.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3979, &buf_3980, bw_3981, bh_3982, X_3991, hw_3983, &mask_3986);
        }
    }

    fn f_thunder_762(&self) {
        let mut n1_5264: Arr<f64> = <Arr<f64>>::u();
        let mut dk_5265: Arr<f64> = <Arr<f64>>::u();
        let mut cool_5266: Arr<f64> = <Arr<f64>>::u();
        n1_5264 = self.f_mx_723(&self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[17].get(), (0.12 + (0.2 * self.g_wn_4974.get()))), &self.g_low_4978.get(), (0.4 * self.g_wu_4973.get()));
        dk_5265 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &Arr::<f64>::of(vec![(84.0 + (14.0 * self.g_wd_4972.get())), (70.0 + (46.0 * self.g_wd_4972.get())), (140.0 + (56.0 * self.g_wd_4972.get()))]), 0.75);
        cool_5266 = self.f_mx_723(&dk_5265, &n1_5264, 0.55);
        self.f_draw_610(&self.g_s_4965.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_wd_4972.get(), self.g_wu_4973.get(), self.g_wn_4974.get()], &Arr::<Arr<f64>>::of(vec![self.g_P_4966.r().d[14].get(), self.g_P_4966.r().d[16].get()]), &Arr::<Arr<f64>>::of(vec![self.f_mx_723(&dk_5265, &self.g_ik_4977.get(), 0.2), self.f_mx_723(&cool_5266, &dk_5265, 0.6), self.f_mx_723(&cool_5266, &dk_5265, 0.1), self.f_mx_723(&n1_5264, &cool_5266, 0.55), n1_5264.clone()]), &<Arr<f64>>::u());
    }

    fn f_blackMass_763(&self, a_5267: f64) {
        let mut x_5268: i64 = 0;
        let mut y_5269: i64 = 0;
        let mut b_5270: f64 = f64::NAN;
        let mut d_5271: f64 = f64::NAN;
        let mut v_5272: f64 = f64::NAN;
        let mut up_5273: f64 = f64::NAN;
        let mut c1_5274: Arr<f64> = <Arr<f64>>::u();
        let mut c2_5275: Arr<f64> = <Arr<f64>>::u();
        let mut c3_5276: Arr<f64> = <Arr<f64>>::u();
        let mut c4_5277: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8369: f64 = f64::NAN;
        up_5273 = (a_5267 * 48.0);
        c1_5274 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &self.g_ik_4977.get(), 0.3);
        c2_5275 = self.g_P_4966.r().d[14].get();
        c3_5276 = self.f_mx_723(&self.g_P_4966.r().d[15].get(), &self.g_P_4966.r().d[16].get(), 0.4);
        c4_5277 = self.f_mx_723(&self.g_P_4966.r().d[15].get(), &self.g_P_4966.r().d[16].get(), 0.9);
        x_5268 = 0;;
        'l1: while (x_5268 < 128) {
            v_5272 = ((x_5268 as f64) + (self.g_s_4965.r().d[20].get() * 0.35));;
            b_5270 = (((((38.0 - (15.0 * self.f_sm_721_0(x_5268, 40, 78))) + (5.0 * self.f_sm_721_0(x_5268, 98, 127))) + ((self.f_hs_722_0(((i64f(m::floor((v_5272 / 5.0))) as f64) * 1.9)) - 0.5) * 3.0)) + ((self.f_hs_722_0(((i64f(m::floor((v_5272 / 13.0))) as f64) * 2.7)) - 0.5) * 3.0)) - up_5273);;
            y_5269 = 0;;
            'l2: while (((y_5269 as f64) < b_5270) && (y_5269 < 41)) {
                d_5271 = (b_5270 - (y_5269 as f64));;
                v_2_8369 = ((m::sin(((((x_5268 as f64) - (self.g_s_4965.r().d[20].get() * 1.2)) * 0.05) + ((y_5269 as f64) * 0.16))) + (0.7 * m::sin((((((x_5268 as f64) - (self.g_s_4965.r().d[20].get() * 0.8)) * 0.023) - ((y_5269 as f64) * 0.31)) + 1.0)))) + (0.4 * m::sin(((((x_5268 as f64) * 0.13) + ((y_5269 as f64) * 0.4)) + (self.g_s_4965.r().d[20].get() * 0.1)))));;
                self.f_q_726_0(x_5268, y_5269, &(if (d_5271 < 2.4) { c4_5277.clone() } else { (if (v_2_8369 < (-0.5)) { c1_5274.clone() } else { (if (v_2_8369 < 0.35) { c2_5275.clone() } else { c3_5276.clone() }) }) }), f64::NAN);
                y_5269 = y_5269 + 1;
            }
            x_5268 = x_5268 + 1;
        }
    }

    fn f_heavens_760(&self) {
        let mut a_5245: f64 = f64::NAN;
        let mut i_5246: i64 = 0;
        let mut x_5247: i64 = 0;
        let mut y_5248: f64 = f64::NAN;
        let mut u_5249: Arr<f64> = <Arr<f64>>::u();
        let mut X_5250: Arr<f64> = <Arr<f64>>::u();
        let mut c1_5251: Arr<f64> = <Arr<f64>>::u();
        let mut c2_5252: Arr<f64> = <Arr<f64>>::u();
        let mut c3_5253: Arr<f64> = <Arr<f64>>::u();
        let mut h_5254: f64 = f64::NAN;
        let mut a_2_8346: f64 = f64::NAN;
        let mut a_3_8347: f64 = f64::NAN;
        let mut a_4_8348: f64 = f64::NAN;
        let mut a_5_8349: f64 = f64::NAN;
        let mut a_6_8350: f64 = f64::NAN;
        let mut a_7_8351: f64 = f64::NAN;
        let mut a_8_8352: f64 = f64::NAN;
        let mut u_3_8354: f64 = f64::NAN;
        let mut u_4_8355: Arr<f64> = <Arr<f64>>::u();
        let mut u_5_8356: Arr<f64> = <Arr<f64>>::u();
        let mut X_3_8358: f64 = f64::NAN;
        let mut y_3_8362: i64 = 0;
        self.f_lights_758();
        c1_5251 = self.f_mx_723(&self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[17].get(), 0.12), &self.g_low_4978.get(), (0.4 * self.g_wu_4973.get()));;
        c2_5252 = self.f_mx_723(&self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[15].get(), 0.38), &self.g_low_4978.get(), (0.25 * self.g_wu_4973.get()));;
        c3_5253 = self.f_mx_723(&self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[15].get(), 0.7), &self.g_low_4978.get(), (0.22 * self.g_wu_4973.get()));;
        a_5245 = self.g_w_4970.r().get(0);;
        if (a_5245 > 0.02) {
            u_5249 = self.f_mx_723(&self.g_P_4966.r().d[17].get(), &self.g_snow_4979.get(), 0.45);;
            X_5250 = self.f_mx_723(&u_5249, &self.g_P_4966.r().d[15].get(), 0.35);;
            self.f_band_755((self.f_mod_724_1((20.0 + (self.g_s_4965.r().d[20].get() * 0.8)), 200) - 60.0), 30, 46, &u_5249, &X_5250, (0.8 * a_5245));
            self.f_band_755((self.f_mod_724_1((96.0 + (self.g_s_4965.r().d[20].get() * 0.8)), 200) - 60.0), 20, 52, &u_5249, &X_5250, (0.55 * a_5245));
            self.f_band_755((self.f_mod_724_1((168.0 + (self.g_s_4965.r().d[20].get() * 0.8)), 200) - 60.0), 31, 40, &u_5249, &X_5250, (0.8 * a_5245));
        }
        a_2_8346 = self.f_sl_751(1);;
        if (a_2_8346 < 0.99) {
            X_3_8358 = (self.g_s_4965.r().d[20].get() * 0.5);;
            self.f_heap_756(&self.g_HEAPA_5006, ((self.f_mod_724_1((X_3_8358 + 62.0), 210) - 60.0) - (a_2_8346 * 100.0)), 17, &c1_5251, &c2_5252, &c3_5253);
            self.f_heap_756(&self.g_HEAPB_5007, ((self.f_mod_724_1((X_3_8358 + 158.0), 210) - 60.0) + (a_2_8346 * 150.0)), 27, &c1_5251, &c2_5252, &c3_5253);
        }
        a_3_8347 = self.g_w_4970.r().get(2);;
        if (a_3_8347 > 0.02) {
            i_5246 = 0;;
            'l1: while (i_5246 < 4) {
                u_3_8354 = (self.f_mod_724_1((((i_5246 * 61) as f64) + (self.g_s_4965.r().d[20].get() * (1.5 + ((i_5246 as f64) * 0.2)))), 210) - 60.0);;
                x_5247 = 0;;
                'l2: while (x_5247 < (34 + (i_5246 * 5))) {
                    y_5248 = (vg(&([29.0, 22.0, 34.0, 19.0]), i_5246) - ((x_5247 as f64) * 0.07));;
                    h_5254 = ((3.4 * m::pow(((x_5247 as f64) / ((34 + (i_5246 * 5)) as f64)), 0.7)) - (if (self.f_hs_722_1((i64f(m::floor(((x_5247 as f64) / 3.0))) + (i_5246 * 9))) < 0.35) { 1.4 } else { 0.0 }));;
                    if (x_5247 > (30 + (i_5246 * 5))) {
                        h_5254 = (h_5254 - (((x_5247 - 30) - (i_5246 * 5)) as f64));;
                    }
                    y_5248 = (y_5248 - 0.0);;
                    'l3: while (h_5254 > 0.0) {
                        self.f_q_726_3((u_3_8354 + (x_5247 as f64)), (y_5248 - h_5254), &(if (h_5254 > 2.0) { c1_5251.clone() } else { c2_5252.clone() }), (0.9 * a_3_8347));
                        h_5254 = h_5254 - 1.0;
                    }
                    x_5247 = x_5247 + 1;
                }
                i_5246 = i_5246 + 1;
            }
        }
        a_4_8348 = self.g_w_4970.r().get(3);;
        if (a_4_8348 > 0.02) {
            u_4_8355 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &self.g_P_4966.r().d[15].get(), 0.4);;
            self.f_overcast_759((0.6 * a_4_8348));
            self.f_streak_754((self.f_mod_724_1((150.0 + (self.g_s_4965.r().d[20].get() * 0.5)), 230) - 90.0), 14, 80, &u_4_8355, (0.6 * a_4_8348), 2);
            self.f_streak_754((self.f_mod_724_1((60.0 + (self.g_s_4965.r().d[20].get() * 0.6)), 230) - 90.0), 25, 66, &u_4_8355, (0.5 * a_4_8348), 3);
            self.f_streak_754((self.f_mod_724_1((190.0 + (self.g_s_4965.r().d[20].get() * 0.4)), 230) - 90.0), 31, 84, &u_4_8355, (0.4 * a_4_8348), 2);
            if (self.g_wu_4973.get() > 0.02) {
                y_3_8362 = 0;;
                'l4: while (y_3_8362 < 3) {
                    self.f_bar_727_2((70 + (y_3_8362 * 4)), (35 + y_3_8362), (40 - (y_3_8362 * 5)), 1, &self.f_mx_723(&self.g_low_4978.get(), &Arr::<f64>::of(vec![255.0, 110.0, 60.0]), 0.3), ((0.85 * a_4_8348) * self.g_wu_4973.get()));
                    y_3_8362 = y_3_8362 + 1;
                }
            }
        }
        a_5_8349 = self.g_w_4970.r().get(9);;
        if (a_5_8349 > 0.02) {
            u_5_8356 = self.f_mx_723(&self.g_P_4966.r().d[15].get(), &self.g_WHITE_4962, (0.3 * self.g_wd_4972.get()));;
            self.f_streak_754((self.f_mod_724_1((20.0 + (self.g_s_4965.r().d[20].get() * 0.4)), 250) - 100.0), 20, 90, &u_5_8356, (0.5 * a_5_8349), 3);
            self.f_streak_754((self.f_mod_724_1((150.0 + (self.g_s_4965.r().d[20].get() * 0.4)), 250) - 100.0), 29, 74, &u_5_8356, (0.4 * a_5_8349), 2);
        }
        a_6_8350 = m::max(m::max(self.g_w_4970.r().get(5), (0.5 * self.g_w_4970.r().get(6))), (0.6 * self.g_w_4970.r().get(8)));;
        if (a_6_8350 > 0.02) {
            self.f_overcast_759(a_6_8350);
        }
        a_7_8351 = self.f_sl_751(7);;
        if (a_7_8351 < 0.99) {
            self.f_shower_761(a_7_8351);
        }
        if tr(self.g_s_4965.r().sfr_.r().on_.get()) {
            self.f_thunder_762();
        }
        a_8_8352 = self.f_sl_751(11);;
        if (a_8_8352 < 0.99) {
            self.f_blackMass_763(a_8_8352);
        }
    }

    fn f_sail_765(&self) {
        let mut B_5284: R<S17> = <R<S17>>::u();
        let mut on_5285: bool = false;
        let mut x_5286: i64 = 0;
        let mut y_5287: i64 = 0;
        let mut v_5288: f64 = f64::NAN;
        let mut c1_5289: Arr<f64> = <Arr<f64>>::u();
        let mut c2_5290: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8377: i64 = 0;
        let mut v_3_8378: i64 = 0;
        B_5284 = self.g_s_4965.r().B_.get();
        on_5285 = !((((self.g_pg_4976.get() == 4.0) || (self.g_pg_4976.get() == 6.0)) || (self.g_pg_4976.get() == 7.0)) || (self.g_pg_4976.get() == 11.0));
        v_5288 = (1.5 + (2.2 * self.g_s_4965.r().d[16].get()));
        {  let t0 = B_5284.x_.get(); let t1 = (t0 + ((if on_5285 { v_5288 } else { 9.0 }) * self.g_dt_4969.get())); B_5284.x_.set(t1);  };
        if (B_5284.x_.get() > 140.0) {
            if !on_5285 {
                B_5284.x_.set(140.0);;
            } else {
                {  let t2 = (-14.0 - (26.0 * self.f_hs_722_0({  let t3 = B_5284.n_.get(); let n_ = t3 + 1.0; B_5284.n_.set(n_); n_ }))); B_5284.x_.set(t2); };
            }
        }
        if ((B_5284.x_.get() > 136.0) || (B_5284.x_.get() < -10.0)) {
            return;
        }
        x_5286 = i64f(m::round(B_5284.x_.get()));;
        y_5287 = (41 + 1);;
        c1_5289 = self.f_mx_723(&self.f_mx_723(&self.f_mx_723(&self.g_snow_4979.get(), &Arr::<f64>::of(vec![255.0, 206.0, 120.0]), (0.2 + (0.5 * self.g_wu_4973.get()))), &self.g_ik_4977.get(), ((0.12 * self.g_wu_4973.get()) + (0.3 * self.g_wn_4974.get()))), &self.g_P_4966.r().d[17].get(), 0.06);;
        c2_5290 = self.f_mx_723(&c1_5289, &self.g_P_4966.r().d[23].get(), 0.3);;
        self.f_bar_727_2((x_5286 - 4), y_5287, 9, 1, &self.g_P_4966.r().d[6].get(), f64::NAN);
        self.f_bar_727_2((x_5286 - 3), (y_5287 + 1), 7, 1, &self.f_mx_723(&self.g_P_4966.r().d[6].get(), &self.g_ik_4977.get(), 0.4), f64::NAN);
        self.f_bar_727_2((x_5286 + 1), (y_5287 - 10), 1, 10, &self.g_P_4966.r().d[6].get(), f64::NAN);
        v_2_8377 = 0;;
        'l1: while (v_2_8377 < 7) {
            self.f_bar_727_2(((x_5286 - 1) - i64f(m::floor(((v_2_8377 as f64) / 3.0)))), ((y_5287 - 9) + v_2_8377), (4 + i64f(m::floor(((v_2_8377 as f64) / 2.0)))), 1, &(if ((v_2_8377 % 3) == 2) { c2_5290.clone() } else { c1_5289.clone() }), f64::NAN);
            v_2_8377 = v_2_8377 + 1;
        }
        if ((self.g_wn_4974.get() + self.g_wu_4973.get()) > 0.1) {
            self.f_q_726_0((x_5286 - 4), (y_5287 - 1), &self.g_LAMP_4961, (self.g_wn_4974.get() + self.g_wu_4973.get()));
            let _ = self.g_GX_4989.r().push(R::new(S23 { _0_: Cell::new(((x_5286 - 4) as f64)), _1_: Cell::new(((y_5287 - 1) as f64)), _2_: Cell::new(5.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new((0.5 * (self.g_wn_4974.get() + self.g_wu_4973.get()))) }));
            v_3_8378 = 2;;
            'l2: while (v_3_8378 < 7) {
                self.f_bar_727_0(((x_5286 - 5) + i64f(m::floor((m::sin(((self.g_t_4968.get() * 1.6) + (v_3_8378 as f64))) + 0.5)))), (y_5287 + v_3_8378), 2, 1, self.g_FIRE_4960, (0.7 * self.g_wn_4974.get()));
                v_3_8378 = (v_3_8378 + 2);;
            }
        }
    }

    fn f_land_764(&self) {
        let mut i_5278: i64 = 0;
        let mut m_5279: [f64; 2] = <[f64; 2]>::u();
        let mut c_5280: Arr<f64> = <Arr<f64>>::u();
        let mut e_5281: Arr<f64> = <Arr<f64>>::u();
        let mut g_5282: Arr<f64> = <Arr<f64>>::u();
        let mut f_5283: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8374: i64 = 0;
        let mut m_3_8376: R<S29> = <R<S29>>::u();
        c_5280 = self.g_P_4966.r().d[21].get();
        e_5281 = self.f_mx_723(&self.f_mx_723(&self.g_P_4966.r().d[21].get(), &self.g_P_4966.r().d[17].get(), 0.42), &self.g_snow_4979.get(), (0.4 * self.g_s_4965.r().d[12].get()));
        g_5282 = self.f_mx_723(&self.g_P_4966.r().d[21].get(), &self.g_P_4966.r().d[17].get(), 0.22);
        f_5283 = self.f_mx_723(&self.f_mx_723(&self.g_P_4966.r().d[22].get(), &self.g_P_4966.r().d[17].get(), 0.3), &self.g_snow_4979.get(), (0.7 * self.g_s_4965.r().d[12].get()));
        i_5278 = 0;;
        'l1: while (i_5278 < self.g_HILL_4941.len()) {
            m_5279 = self.g_HILL_4941.get(i_5278);;
            self.f_q_726_3(m_5279[0], m_5279[1], &c_5280, f64::NAN);
            i_5278 = i_5278 + 1;
        }
        self.f_sail_765();
        i_2_8374 = 0;;
        'l2: while (i_2_8374 < self.g_ISL_4942.len()) {
            m_3_8376 = self.g_ISL_4942.get(i_2_8374);;
            self.f_q_726_3(m_3_8376._0_.get(), m_3_8376._1_.get(), &(if (m_3_8376._2_.get() == Sym(105)) { f_5283.clone() } else { (if (m_3_8376._2_.get() == Sym(116)) { e_5281.clone() } else { g_5282.clone() }) }), f64::NAN);
            i_2_8374 = i_2_8374 + 1;
        }
    }

    fn f_sm_721_3(&self, p_5071: f64, a_5072: f64, b_5073: i64) -> f64 {
        let mut t_5074: f64 = f64::NAN;
        t_5074 = self.f_clamp_719_0(((p_5071 - a_5072) / ((b_5073 as f64) - a_5072)), 0, 1);
        return ((t_5074 * t_5074) * (3.0 - (2.0 * t_5074)));
    }

    fn f_surface_767(&self) {
        let l_g_PH_4947 = self.g_PH_4947.sl();
        let l_g_LVD_4953 = self.g_LVD_4953.sl();
        let l_g_AM_4948 = self.g_AM_4948.sl();
        let mut n_5294: i64 = 0;
        let mut y_5295: i64 = 0;
        let mut x_5296: i64 = 0;
        let mut p_5297: f64 = f64::NAN;
        let mut v_5298: f64 = f64::NAN;
        let mut c_5299: Arr<f64> = <Arr<f64>>::u();
        let mut R_5300: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut z_5301: f64 = f64::NAN;
        let mut tf_5302: f64 = f64::NAN;
        let mut fb0_5303: Ta<u8> = <Ta<u8>>::u();
        let mut p_2_8382: i64 = 0;
        z_5301 = self.g_s_4965.r().d[19].get();
        tf_5302 = ((1.5 - (0.62 * self.f_sm_721_3(self.g_s_4965.r().d[15].get(), 2.4, 7))) - (0.5 * self.g_w_4970.r().get(2)));
        fb0_5303 = self.g_fb_5.clone();
        y_5295 = 41;; n_5294 = (41 * 128);;
        'l1: while (y_5295 < 64) {
            R_5300 = self.g_RW_4984.get(y_5295);; x_5296 = 0;;
            'l2: while (x_5296 < 128) {
                p_5297 = (l_g_PH_4947.get(n_5294) - z_5301);;
                p_5297 = (p_5297 - (i64f(m::floor(p_5297)) as f64));;
                v_5298 = (l_g_LVD_4953.get(i64f(m::floor((p_5297 * 64.0)))) * l_g_AM_4948.get(n_5294));;
                c_5299 = (if (v_5298 > tf_5302) { R_5300.get(3) } else { (if (v_5298 > 0.42) { R_5300.get(1) } else { (if (v_5298 < (-0.42)) { R_5300.get(2) } else { R_5300.get(0) }) }) });;
                p_2_8382 = (n_5294 * 3);;
                fb0_5303.set(p_2_8382, c_5299.get(0));;
                fb0_5303.set((p_2_8382 + 1), c_5299.get(1));;
                fb0_5303.set((p_2_8382 + 2), c_5299.get(2));;
                x_5296 = x_5296 + 1; n_5294 = n_5294 + 1;
            }
            y_5295 = y_5295 + 1;
        }
        self.f_bar_727_2(0, 41, 128, 1, &self.f_mx_723(&self.g_P_4966.r().d[18].get(), &self.g_P_4966.r().d[13].get(), 0.4), f64::NAN);
    }

    fn f_cyc_735_0(&self, y_5132: i64) -> f64 {
        return (m::log((2.3 + (((y_5132 - 41) as f64) * 0.3))) / 0.3);
    }

    fn f_bar_727_3(&self, x_5089: f64, y_5090: i64, w_5091: i64, h_5092: i64, c_5093: &Arr<f64>, a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = i64f(m::round(x_5089));;
        y_2_8287 = y_5090;;
        w_2_8288 = w_5091;;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_0((x_2_8286 + i_5096), (y_2_8287 + j_5095), &c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_road_769(&self) {
        let mut y_5314: i64 = 0;
        let mut v_5315: f64 = f64::NAN;
        let mut h_5316: f64 = f64::NAN;
        let mut i_5318: i64 = 0;
        let mut x_5319: f64 = f64::NAN;
        let mut a_5320: f64 = f64::NAN;
        let mut y_2_8398: i64 = 0;
        let mut v_3_8400: f64 = f64::NAN;
        let mut v_4_8401: f64 = f64::NAN;
        let mut h_3_8403: f64 = f64::NAN;
        let mut h_4_8404: i64 = 0;
        y_5314 = 41;;
        'l1: while (y_5314 < 62) {
            if (self.g_sunV_4985.get() > 0.03) {
                v_5315 = self.f_mod_724_1(((self.f_cyc_735_0(y_5314) - self.g_s_4965.r().d[19].get()) + (self.f_hs_722_1(y_5314) * 0.2)), 1);;
                h_5316 = ((3.2 + (((y_5314 - 41) as f64) * 0.42)) + (1.4 * m::sin((((y_5314 as f64) * 2.1) + (self.g_t_4968.get() * 1.4)))));;
                if (v_5315 > 0.24) {
                    self.f_bar_727_1(((87.0 - h_5316) + (m::sin((((y_5314 as f64) * 1.3) - self.g_t_4968.get())) * 1.2)), y_5314, ((h_5316 * 2.0) - ((if (v_5315 > 0.7) { 0 } else { 2 }) as f64)), 1, &self.f_mx_723(&self.g_low_4978.get(), &self.g_WHITE_4962, 0.18), (self.g_sunV_4985.get() * 0.86));
                }
            }
            if (((self.g_moonV_4986.get() > 0.03) && (y_5314 > 46)) && ((y_5314 % 2) != 0)) {
                v_3_8400 = self.f_mod_724_1(((self.f_cyc_735_0(y_5314) - self.g_s_4965.r().d[19].get()) + (self.f_hs_722_1(y_5314) * 0.3)), 1);;
                h_3_8403 = ((2.2 + (((y_5314 - 41) as f64) * 0.24)) + (m::sin((((y_5314 as f64) * 2.1) + (self.g_t_4968.get() * 1.3))) * 1.2));;
                if (v_3_8400 > 0.2) {
                    self.f_bar_727_1(((((50 + 1) as f64) - h_3_8403) + (m::sin((((y_5314 as f64) * 1.3) - self.g_t_4968.get())) * 0.9)), y_5314, (h_3_8403 * 2.0), 1, &self.f_mx_723(&self.g_P_4966.r().d[13].get(), &Arr::<f64>::of(vec![255.0, 246.0, 214.0]), 0.6), (self.g_moonV_4986.get() * 0.85));
                }
            }
            y_5314 = y_5314 + 1;
        }
        a_5320 = (self.g_wd_4972.get() * self.f_by_748(&Arr::<f64>::of(vec![1.0, 1.0, 0.8, 0.25, 0.0, 0.0, 0.0, 0.8, 0.0, 0.35, 0.6, 0.0])));;
        if (a_5320 > 0.03) {
            i_5318 = 0;;
            'l2: while (i_5318 < 46) {
                'c2: {
                    v_4_8401 = ((self.g_t_4968.get() * (0.32 + (0.14 * self.f_hs_722_1(i_5318)))) + self.f_hs_722_0(((i_5318 as f64) * 7.1)));;
                    h_4_8404 = i64f(m::floor(v_4_8401));;
                    v_4_8401 = (v_4_8401 - (h_4_8404 as f64));;
                    if (v_4_8401 > 0.55) {
                        break 'c2;
                    }
                    y_2_8398 = (43 + i64f(m::floor((15.0 * m::pow(self.f_hs_722_0((((i_5318 as f64) * 2.3) + ((h_4_8404 as f64) * 1.7))), 1.3)))));;
                    x_5319 = (if ((i_5318 % 3) != 0) { (88.0 + ((self.f_hs_722_0((((i_5318 as f64) * 5.1) + ((h_4_8404 as f64) * 3.1))) - 0.5) * (22.0 + (((y_2_8398 - 41) as f64) * 2.2)))) } else { (self.f_hs_722_0((((i_5318 as f64) * 5.1) + ((h_4_8404 as f64) * 3.1))) * 128.0) });;
                    self.f_bar_727_3(x_5319, y_2_8398, (2 + i64f(m::floor((((y_2_8398 - 41) as f64) / 7.0)))), 1, &self.g_fo_4980.get(), (a_5320 * m::min(m::min(1.0, (v_4_8401 * 5.0)), ((0.55 - v_4_8401) * 5.0))));
                }
                i_5318 = i_5318 + 1;
            }
        }
    }

    fn f_mirror_768(&self) {
        let l_g_GMAP_4933 = self.g_GMAP_4933.sl();
        let l_g_SMAP_4935 = self.g_SMAP_4935.sl();
        let mut x_5304: i64 = 0;
        let mut y_5305: i64 = 0;
        let mut u_5306: i64 = 0;
        let mut sy_5307: i64 = 0;
        let mut id_5308: i64 = 0;
        let mut c_5309: Arr<f64> = <Arr<f64>>::u();
        let mut sh_5310: i64 = 0;
        let mut a_5311: f64 = f64::NAN;
        let mut n_5312: i64 = 0;
        let mut g_5313: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_2_8386: i64 = 0;
        let mut sy_3_8388: i64 = 0;
        let mut sh_3_8391: i64 = 0;
        let mut x_3_8394: i64 = 0;
        let mut id_3_8396: i64 = 0;
        a_5311 = (((0.84 - (0.3 * self.f_sm_721_3(self.g_s_4965.r().d[15].get(), 2.4, 7))) - (0.2 * self.g_s_4965.r().r_.r().get(6))) - (0.4 * self.g_w_4970.r().get(4)));
        g_5313 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.g_P_4966.r().d[5].get(), self.g_P_4966.r().d[24].get(), self.g_P_4966.r().d[23].get(), self.g_P_4966.r().d[6].get(), self.g_P_4966.r().d[6].get(), self.g_K_4967.d[1].get(), self.g_P_4966.r().d[23].get(), self.g_P_4966.r().d[23].get(), self.g_P_4966.r().d[23].get()]);
        if (a_5311 < 0.04) {
            return;
        }
        y_5305 = self.g_yW_4988.get();;
        'l1: while (y_5305 < 63) {
            'c1: {
                sy_5307 = i64f(m::round((((self.g_yW_4988.get() as f64) - (((y_5305 - self.g_yW_4988.get()) as f64) * 2.5)) - 1.0)));;
                if (sy_5307 < 8) {
                    break 'l1;
                }
                u_5306 = (y_5305 - self.g_yW_4988.get());;
                sh_5310 = i64f(m::round(((((m::sin((((y_5305 as f64) * 1.9) + (self.g_t_4968.get() * 1.5))) * 0.9) + (m::sin((((y_5305 as f64) * 0.8) - (self.g_t_4968.get() * 1.1))) * 0.8)) * (0.4 + ((u_5306 as f64) * 0.12))) * (0.8 + (self.g_s_4965.r().d[16].get() * 0.7)))));;
                if (self.f_hs_722_0((((y_5305 as f64) * 3.3) + (i64f(m::floor(((self.g_t_4968.get() * 0.7) + (self.f_hs_722_1(y_5305) * 5.0)))) as f64))) > 0.93) {
                    break 'c1;
                }
                c_5309 = self.f_mx_723(&self.g_P_4966.r().d[24].get(), &self.g_RW_4984.at(y_5305).get(0), 0.32);;
                x_5304 = 52;;
                'l2: while (x_5304 < 123) {
                    'c2: {
                        id_5308 = l_g_GMAP_4933.geti(((sy_5307 * 128) + x_5304));;
                        if !(id_5308 != 0) {
                            break 'c2;
                        }
                        n_5312 = (x_5304 + sh_5310);;
                        if ((n_5312 < 0) || (n_5312 >= 128)) {
                            break 'c2;
                        }
                        self.f_q_726_0(n_5312, y_5305, &(if ((id_5308 > 1) && (id_5308 < 5)) { self.f_mx_723(&g_5313.get(id_5308), &self.g_RW_4984.at(y_5305).get(0), 0.22) } else { g_5313.get(id_5308) }), a_5311);
                    }
                    x_5304 = x_5304 + 1;
                }
            }
            y_5305 = y_5305 + 1;
        }
        y_2_8386 = 47;;
        'l3: while (y_2_8386 < 54) {
            sy_3_8388 = i64f(m::round((46.0 - (((y_2_8386 - 47) as f64) * 2.7))));;
            sh_3_8391 = i64f(m::round((m::sin((((y_2_8386 as f64) * 2.3) + (self.g_t_4968.get() * 1.3))) * 1.2)));;
            x_3_8394 = 29;;
            'l4: while (x_3_8394 < 56) {
                id_3_8396 = l_g_SMAP_4935.geti(((sy_3_8388 * 128) + x_3_8394));;
                if (id_3_8396 != 0) {
                    self.f_q_726_0((x_3_8394 + sh_3_8391), y_2_8386, &(if (id_3_8396 == 2) { self.f_mx_723(&self.g_P_4966.r().d[7].get(), &self.g_LAMP_4961, self.g_s_4965.r().d[10].get()) } else { (if (id_3_8396 == 3) { self.g_P_4966.r().d[23].get() } else { (if (id_3_8396 == 4) { self.g_P_4966.r().d[5].get() } else { self.g_P_4966.r().d[10].get() }) }) }), ((if (id_3_8396 == 2) { (0.3 + (0.5 * self.g_s_4965.r().d[10].get())) } else { 0.34 }) * (1.0 - (0.7 * self.g_w_4970.r().get(4)))));
                }
                x_3_8394 = x_3_8394 + 1;
            }
            y_2_8386 = y_2_8386 + 1;
        }
    }

    fn f_bar_727_4(&self, x_5089: f64, y_5090: f64, w_5091: i64, h_5092: i64, c_5093: &Arr<f64>, a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = i64f(m::round(x_5089));;
        y_2_8287 = i64f(m::round(y_5090));;
        w_2_8288 = w_5091;;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_0((x_2_8286 + i_5096), (y_2_8287 + j_5095), &c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_bar_727_5(&self, x_5089: f64, y_5090: f64, w_5091: f64, h_5092: i64, c_5093: &Arr<f64>, a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = i64f(m::round(x_5089));;
        y_2_8287 = i64f(m::round(y_5090));;
        w_2_8288 = i64f(m::round(w_5091));;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_0((x_2_8286 + i_5096), (y_2_8287 + j_5095), &c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_skin_790(&self) {
        let mut i_5500: i64 = 0;
        let mut u_5501: f64 = f64::NAN;
        let mut l_5502: i64 = 0;
        let mut x_5503: f64 = f64::NAN;
        let mut y_5504: f64 = f64::NAN;
        let mut g_5505: f64 = f64::NAN;
        let mut a_5506: f64 = f64::NAN;
        let mut i_3_8551: i64 = 0;
        let mut u_2_8552: f64 = f64::NAN;
        let mut u_4_8554: f64 = f64::NAN;
        let mut l_2_8555: f64 = f64::NAN;
        let mut l_4_8557: i64 = 0;
        let mut g_3_8559: f64 = f64::NAN;
        let mut y_3_8561: f64 = f64::NAN;
        let mut x_3_8563: f64 = f64::NAN;
        a_5506 = m::max(m::max(self.g_r_4971.r().get(5), (0.6 * self.g_r_4971.r().get(8))), (0.5 * self.g_r_4971.r().get(11)));;
        if (a_5506 > 0.03) {
            i_5500 = 0;;
            'l1: while ((i_5500 as f64) < (30.0 * a_5506)) {
                u_5501 = ((self.g_t_4968.get() * 0.9) + ((i_5500 as f64) * 0.618));;
                l_5502 = i64f(m::floor(u_5501));;
                g_5505 = (u_5501 - (l_5502 as f64));;
                y_5504 = (44.0 + (self.f_hs_722_0((((i_5500 as f64) * 3.1) + ((l_5502 as f64) * 1.7))) * 14.0));;
                x_5503 = (self.f_hs_722_0((((i_5500 as f64) * 1.7) + ((l_5502 as f64) * 2.3))) * 128.0);;
                l_2_8555 = ((1.0 + (g_5505 * 3.4)) * (0.5 + ((y_5504 - 41.0) / 22.0)));;
                u_2_8552 = (0.8 * (1.0 - g_5505));;
                self.f_bar_727_4((x_5503 - l_2_8555), y_5504, 1, 1, &self.g_P_4966.r().d[13].get(), u_2_8552);
                self.f_bar_727_4((x_5503 + l_2_8555), y_5504, 1, 1, &self.g_P_4966.r().d[13].get(), u_2_8552);
                self.f_bar_727_5((x_5503 - (l_2_8555 * 0.6)), (y_5504 - 1.0), (l_2_8555 * 1.2), 1, &self.g_P_4966.r().d[13].get(), u_2_8552);
                self.f_bar_727_5((x_5503 - (l_2_8555 * 0.6)), (y_5504 + 1.0), (l_2_8555 * 1.2), 1, &self.g_P_4966.r().d[13].get(), u_2_8552);
                i_5500 = i_5500 + 1;
            }
        }
        if (self.g_r_4971.r().get(6) > 0.03) {
            i_3_8551 = 0;;
            'l2: while ((i_3_8551 as f64) < (110.0 * self.g_r_4971.r().get(6))) {
                u_4_8554 = ((self.g_t_4968.get() * 2.1) + ((i_3_8551 as f64) * 0.618));;
                l_4_8557 = i64f(m::floor(u_4_8554));;
                g_3_8559 = (u_4_8554 - (l_4_8557 as f64));;
                y_3_8561 = (43.0 + (self.f_hs_722_0((((i_3_8551 as f64) * 3.1) + ((l_4_8557 as f64) * 1.7))) * 18.0));;
                x_3_8563 = (self.f_hs_722_0((((i_3_8551 as f64) * 1.7) + ((l_4_8557 as f64) * 2.3))) * 128.0);;
                if (g_3_8559 < 0.35) {
                    self.f_bar_727_4(x_3_8563, ((y_3_8561 - 1.0) - (g_3_8559 * 5.0)), 1, 2, &self.g_fo_4980.get(), 0.9);
                } else {
                    self.f_bar_727_4((x_3_8563 - 1.0), y_3_8561, 3, 1, &self.g_P_4966.r().d[13].get(), (0.7 * (1.0 - g_3_8559)));
                }
                i_3_8551 = i_3_8551 + 1;
            }
        }
    }

    fn f_sm_721_4(&self, p_5071: f64, a_5072: f64, b_5073: f64) -> f64 {
        let mut t_5074: f64 = f64::NAN;
        t_5074 = self.f_clamp_719_0(((p_5071 - a_5072) / (b_5073 - a_5072)), 0, 1);
        return ((t_5074 * t_5074) * (3.0 - (2.0 * t_5074)));
    }

    fn f_wall_770(&self, i_5321: i64, cr_5322: f64) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut h_5323: f64 = f64::NAN;
        let mut x_5324: i64 = 0;
        let mut y_5325: i64 = 0;
        let mut yb_5326: f64 = f64::NAN;
        let mut hh_5327: f64 = f64::NAN;
        let mut y0_5328: i64 = 0;
        let mut g_5329: f64 = f64::NAN;
        let mut br_5330: f64 = f64::NAN;
        let mut cw_5331: f64 = f64::NAN;
        let mut pr_5332: f64 = f64::NAN;
        let mut c_5333: i64 = 0;
        let mut f1_5334: Arr<f64> = <Arr<f64>>::u();
        let mut f2_5335: Arr<f64> = <Arr<f64>>::u();
        let mut f3_5336: Arr<f64> = <Arr<f64>>::u();
        let mut k_5337: i64 = 0;
        let mut v_5338: f64 = f64::NAN;
        let mut pk_5339: f64 = f64::NAN;
        let mut hh_3_8411: f64 = f64::NAN;
        h_5323 = self.f_tall_752_0(i_5321);
        f1_5334 = self.f_mx_723(&self.g_P_4966.r().d[7].get(), &self.g_P_4966.r().d[19].get(), 0.25);
        f2_5335 = self.g_P_4966.r().d[7].get();
        f3_5336 = self.f_mx_723(&self.g_P_4966.r().d[19].get(), &self.g_P_4966.r().d[13].get(), 0.35);
        k_5337 = i_5321;
        pk_5339 = (80.0 + (16.0 * self.f_hs_722_0(((k_5337 as f64) * 3.1))));
        if (h_5323 < 1.5) {
            return;
        }
        x_5324 = 0;;
        'l1: while (x_5324 < 128) {
            'c1: {
                yb_5326 = self.f_row_736((cr_5322 - l_g_BEND_4950.get(x_5324)));;
                if (yb_5326 < ((41 + 2) as f64)) {
                    break 'c1;
                }
                g_5329 = (self.f_sm_721_1(yb_5326, 43, 50.5) * (1.0 - (0.75 * self.f_sm_721_2(yb_5326, 53, 58))));;
                pr_5332 = (((0.5 + (0.3 * m::sin((((x_5324 as f64) * 0.061) + ((k_5337 as f64) * 2.1))))) + (0.2 * m::sin(((((x_5324 as f64) * 0.147) + ((k_5337 as f64) * 1.3)) + (self.g_t_4968.get() * 0.25))))) + (0.24 * (if ((x_5324 as f64) < pk_5339) { m::exp((((x_5324 as f64) - pk_5339) / 26.0)) } else { m::exp(((pk_5339 - (x_5324 as f64)) / 14.0)) })));;
                if (pr_5332 > 0.6) {
                    pr_5332 = (0.6 + ((pr_5332 - 0.6) * 0.42));;
                }
                pr_5332 = (pr_5332 * ((0.58 + (0.42 * self.f_sm_721_0(x_5324, 50, 74))) * (1.0 - (0.35 * self.f_sm_721_0(x_5324, 108, 127)))));;
                hh_5327 = (((h_5323 * 1.75) * g_5329) * pr_5332);;
                if (hh_5327 < 1.2) {
                    break 'c1;
                }
                hh_3_8411 = m::min(hh_5327, (((hh_5327 - 1.2) * 3.0) + 1.0));;
                br_5330 = (self.f_sm_721_3(yb_5326, 43.5, 49) * self.f_sm_721_4(h_5323, 1.6, 4.2));;
                cw_5331 = ((((self.f_hs_722_0((((i64f(m::floor(((x_5324 as f64) / 3.0))) as f64) * 1.7) + (k_5337 as f64))) - 0.4) * 2.2) * self.f_sm_721_3(h_5323, 2.4, 7)) + ((if ((x_5324 % 3) == 1) { 0.7 } else { 0.0 }) * br_5330));;
                y0_5328 = i64f(m::round(((yb_5326 - hh_3_8411) - cw_5331)));;
                v_5338 = (((1.0 + (br_5330 * (0.8 + (hh_3_8411 * 0.12)))) + (if (self.f_hs_722_0((((i64f(m::floor(((x_5324 as f64) / 2.0))) as f64) * 2.3) + ((k_5337 * 3) as f64))) > 0.62) { ((hh_3_8411 * 0.24) * br_5330) } else { 0.0 })) + ((hh_3_8411 * 0.3) * self.f_sm_721_2(yb_5326, 53, 57)));;
                y_5325 = y0_5328;;
                'l2: while ((y_5325 as f64) <= yb_5326) {
                    c_5333 = (y_5325 - y0_5328);;
                    self.f_q_726_0(x_5324, y_5325, &(if ((c_5333 as f64) < v_5338) { (if (br_5330 > 0.3) { (if (((c_5333 as f64) > (v_5338 - 1.3)) && (br_5330 > 0.4)) { self.g_fs_4981.get() } else { self.g_fo_4980.get() }) } else { self.g_P_4966.r().d[13].get() }) } else { (if ((self.f_mod_724_1((((((x_5324 as f64) * 0.8) + (((c_5333 * c_5333) as f64) * 0.06)) + ((c_5333 as f64) * 0.2)) + (2.5 * m::sin((((x_5324 as f64) * 0.09) + (k_5337 as f64))))), 7) < 1.8) && ((c_5333 as f64) < (hh_3_8411 * 0.9))) { f3_5336.clone() } else { (if ((c_5333 as f64) > (hh_3_8411 * 0.7)) { f1_5334.clone() } else { f2_5335.clone() }) }) }), f64::NAN);
                    y_5325 = y_5325 + 1;
                }
            }
            x_5324 = x_5324 + 1;
        }
    }

    fn f_walls_771_0(&self, a_5340: i64, b_5341: i64, i0_5342: f64) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut i_5343: i64 = 0;
        let mut cr_5344: f64 = f64::NAN;
        let mut y_5345: f64 = f64::NAN;
        i_5343 = i64f(m::ceil(((self.g_s_4965.r().d[19].get() - 7.4) + 0.000001)));
        'l1: while ((i_5343 as f64) < (self.g_s_4965.r().d[19].get() - 2.0)) {
            cr_5344 = (self.g_s_4965.r().d[19].get() - (i_5343 as f64));;
            y_5345 = self.f_row_736((cr_5344 - l_g_BEND_4950.get(87)));;
            if ((y_5345 >= (a_5340 as f64)) && (y_5345 < (b_5341 as f64))) {
                self.f_wall_770(i_5343, cr_5344);
            }
            i_5343 = i_5343 + 1;
        }
    }

    fn f_shrine_779(&self) {
        let mut i_5411: i64 = 0;
        let mut m_5412: R<S30> = <R<S30>>::u();
        let mut lw_5414: Arr<f64> = <Arr<f64>>::u();
        let mut Kc_5415: R<S31> = <R<S31>>::u();
        let mut y1_5416: i64 = 0;
        let mut i_2_8458: i64 = 0;
        let mut i_3_8459: i64 = 0;
        let mut i_4_8460: i64 = 0;
        let mut m_3_8462: [f64; 2] = <[f64; 2]>::u();
        let mut m_4_8463: [f64; 2] = <[f64; 2]>::u();
        lw_5414 = self.f_mx_723(&self.f_mx_723(&self.g_P_4966.r().d[6].get(), &self.g_ik_4977.get(), 0.3), &self.g_LAMP_4961, self.g_s_4965.r().d[10].get());
        Kc_5415 = { let t0: Arr<f64> = self.f_mx_723(&self.f_mx_723(&self.g_P_4966.r().d[25].get(), &self.g_P_4966.r().d[9].get(), 0.35), &self.g_snow_4979.get(), self.g_s_4965.r().d[12].get()); let t1: Arr<f64> = self.g_P_4966.r().d[9].get(); let t2: Arr<f64> = self.g_P_4966.r().d[10].get(); let t3: Arr<f64> = self.f_mx_723(&self.g_P_4966.r().d[9].get(), &self.g_snow_4979.get(), (0.35 * self.g_wd_4972.get())); let t4: Arr<f64> = self.g_K_4967.d[1].get(); let t5: Arr<f64> = self.g_P_4966.r().d[5].get(); let t6: Arr<f64> = self.g_P_4966.r().d[6].get(); let t7: Arr<f64> = self.g_P_4966.r().d[24].get(); let t8: Arr<f64> = lw_5414.clone(); R::new(S31 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8)], x: Default::default() }) };
        y1_5416 = ((46 - (if (self.g_s_4965.r().d[18].get() > 2.0) { 1 } else { 0 })) - i64f(m::floor((self.f_lift_772(42, 47.0) * 0.4))));
        i_5411 = 0;;
        'l1: while (i_5411 < self.g_SHR_4934.len()) {
            'c1: {
                m_5412 = self.g_SHR_4934.get(i_5411);;
                if (m_5412._1_.get() >= (y1_5416 as f64)) {
                    break 'c1;
                }
                self.f_q_726_3(m_5412._0_.get(), m_5412._1_.get(), &Kc_5415.dg(m_5412._2_.get()), f64::NAN);
            }
            i_5411 = i_5411 + 1;
        }
        if ((self.g_moonV_4986.get() + self.g_sunV_4985.get()) > 0.05) {
            i_2_8458 = 0;;
            'l2: while (i_2_8458 < self.g_SHTOP_4944.len()) {
                m_3_8462 = self.g_SHTOP_4944.get(i_2_8458);;
                if (if (self.g_sunV_4985.get() > 0.05) { (m_3_8462[0] > 44.0) } else { (m_3_8462[0] > 40.0) }) {
                    self.f_q_726_3(m_3_8462[0], m_3_8462[1], &(if (self.g_sunV_4985.get() > 0.05) { self.g_low_4978.get() } else { self.g_K_4967.d[11].get() }), (0.5 * m::max(self.g_moonV_4986.get(), self.g_sunV_4985.get())));
                }
                i_2_8458 = i_2_8458 + 1;
            }
        }
        if (self.g_s_4965.r().d[12].get() > 0.02) {
            i_3_8459 = 0;;
            'l3: while (i_3_8459 < self.g_SHTOP_4944.len()) {
                m_4_8463 = self.g_SHTOP_4944.get(i_3_8459);;
                if (self.f_hs_722_0((m_4_8463[0] * 2.1)) < (self.g_s_4965.r().d[12].get() * 1.2)) {
                    self.f_q_726_3(m_4_8463[0], m_4_8463[1], &self.g_snow_4979.get(), f64::NAN);
                    if ((m_4_8463[1] < 33.0) && (self.g_s_4965.r().d[12].get() > 0.7)) {
                        self.f_q_726_3(m_4_8463[0], (m_4_8463[1] - 1.0), &self.g_snow_4979.get(), f64::NAN);
                    }
                }
                i_3_8459 = i_3_8459 + 1;
            }
        }
        i_4_8460 = 28;;
        'l4: while (i_4_8460 < 57) {
            if (self.f_hs_722_0((((i_4_8460 as f64) * 1.9) + (i64f(m::floor(((self.g_t_4968.get() * 0.9) + ((i_4_8460 as f64) * 0.3)))) as f64))) > 0.2) {
                self.f_q_726_0(i_4_8460, y1_5416, &self.g_fo_4980.get(), f64::NAN);
            }
            i_4_8460 = i_4_8460 + 1;
        }
        let _ = { let t9 = self.g_GX_4989.get(); t9.push(R::new(S23 { _0_: Cell::new(41.0), _1_: Cell::new(34.0), _2_: Cell::new(13.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new((0.42 * self.g_s_4965.r().d[10].get())) })); t9.push(R::new(S23 { _0_: Cell::new(31.0), _1_: Cell::new(38.0), _2_: Cell::new(5.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new((0.45 * self.g_s_4965.r().d[10].get())) })); t9.push(R::new(S23 { _0_: Cell::new(52.0), _1_: Cell::new(38.0), _2_: Cell::new(5.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new((0.45 * self.g_s_4965.r().d[10].get())) })); t9.len() };
    }

    fn f_walls_771_1(&self, a_5340: i64, b_5341: f64, i0_5342: f64) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut i_5343: i64 = 0;
        let mut cr_5344: f64 = f64::NAN;
        let mut y_5345: f64 = f64::NAN;
        i_5343 = i64f(m::ceil(((self.g_s_4965.r().d[19].get() - 7.4) + 0.000001)));
        'l1: while ((i_5343 as f64) < (self.g_s_4965.r().d[19].get() - 2.0)) {
            cr_5344 = (self.g_s_4965.r().d[19].get() - (i_5343 as f64));;
            y_5345 = self.f_row_736((cr_5344 - l_g_BEND_4950.get(87)));;
            if ((y_5345 >= (a_5340 as f64)) && (y_5345 < b_5341)) {
                self.f_wall_770(i_5343, cr_5344);
            }
            i_5343 = i_5343 + 1;
        }
    }

    fn f_gate_776(&self) {
        let l_g_WL_4952 = self.g_WL_4952.sl();
        let mut i_5385: i64 = 0;
        let mut m_5386: R<S32> = <R<S32>>::u();
        let mut c_5387: Arr<f64> = <Arr<f64>>::u();
        let mut e_5388: f64 = f64::NAN;
        let mut lm_5390: f64 = f64::NAN;
        let mut ls_5391: f64 = f64::NAN;
        let mut fa_5392: f64 = f64::NAN;
        let mut E_5393: [f64; 6] = <[f64; 6]>::u();
        let mut mc_5394: Arr<f64> = <Arr<f64>>::u();
        let mut EC_5395: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        lm_5390 = (self.g_moonV_4986.get() * 0.62);
        ls_5391 = (self.g_sunV_4985.get() * 0.75);
        fa_5392 = (self.g_s_4965.r().d[25].get() * 0.7);
        E_5393 = [0.0, m::max(lm_5390, fa_5392), ls_5391, m::max(ls_5391, 0.0), 0.0, ((0.3 * m::max(lm_5390, fa_5392)) + (0.1 * self.g_wd_4972.get()))];
        mc_5394 = self.g_K_4967.d[11].get();
        EC_5395 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), (if (self.g_s_4965.r().d[25].get() > 0.1) { Arr::<f64>::of(vec![255.0, 246.0, 214.0]) } else { mc_5394.clone() }), self.g_low_4978.get(), (if (self.g_sunV_4985.get() > 0.05) { self.g_low_4978.get() } else { mc_5394.clone() }), self.g_low_4978.get(), mc_5394.clone()]);
        if (self.g_sunV_4985.get() < 0.05) {
            E_5393[3] = m::max(lm_5390, fa_5392);;
        }
        if (self.g_wd_4972.get() > 0.5) {
            E_5393[1] = m::max(E_5393[1], (0.26 * self.g_wd_4972.get()));;
            E_5393[3] = m::max(E_5393[3], (0.26 * self.g_wd_4972.get()));;
            {  let t0 = {  let t1 = self.g_snow_4979.get(); EC_5395.set(3, t1.clone()); t1 }; EC_5395.set(1, t0); };
        }
        i_5385 = 0;;
        'l1: while (i_5385 < self.g_GATE_4932.len()) {
            'c1: {
                m_5386 = self.g_GATE_4932.get(i_5385);;
                if (m_5386._1_.get() >= (l_g_WL_4952.getif(m_5386._0_.get()) as f64)) {
                    break 'c1;
                }
                c_5387 = self.g_K_4967.dg(m_5386._2_.get());;
                e_5388 = m_5386._3_.get();;
                if (tr(e_5388) && (vgf(&E_5393, e_5388) > 0.03)) {
                    c_5387 = self.f_mx_723(&c_5387, &EC_5395.getf(e_5388), vgf(&E_5393, e_5388));;
                }
                self.f_q_726_3(m_5386._0_.get(), m_5386._1_.get(), &c_5387, f64::NAN);
            }
            i_5385 = i_5385 + 1;
        }
    }

    fn f_rope_777(&self) {
        let mut i_5396: i64 = 0;
        let mut x_5397: i64 = 0;
        let mut y_5398: i64 = 0;
        let mut j_5399: i64 = 0;
        let mut u_5400: f64 = f64::NAN;
        let mut wv_5401: f64 = f64::NAN;
        let mut c_5402: Arr<f64> = <Arr<f64>>::u();
        let mut d_5403: Arr<f64> = <Arr<f64>>::u();
        let mut e_5404: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_8448: f64 = f64::NAN;
        let mut u_3_8450: f64 = f64::NAN;
        let mut y_3_8452: i64 = 0;
        wv_5401 = self.g_s_4965.r().d[16].get();
        c_5402 = self.g_K_4967.d[9].get();
        d_5403 = self.f_mx_723(&self.g_K_4967.d[9].get(), &self.g_P_4966.r().d[6].get(), 0.25);
        e_5404 = self.g_K_4967.d[10].get();
        x_5397 = 74;;
        'l1: while (x_5397 < 100) {
            u_5400 = (((x_5397 as f64) - 86.5) / 13.0);;
            y_5398 = (28 + i64f(m::round((2.0 * (1.0 - (u_5400 * u_5400))))));;
            self.f_q_726_0(x_5397, y_5398, &c_5402, f64::NAN);
            self.f_q_726_0(x_5397, (y_5398 + 1), &(if (self.f_mod_724_0(x_5397, 4) == 1.0) { d_5403.clone() } else { c_5402.clone() }), f64::NAN);
            self.f_q_726_0(x_5397, (y_5398 + 2), &e_5404, f64::NAN);
            if (self.g_s_4965.r().d[12].get() > 0.5) {
                self.f_q_726_0(x_5397, y_5398, &self.g_snow_4979.get(), f64::NAN);
            }
            if ((self.g_s_4965.r().d[13].get() > 0.5) && ((x_5397 % 4) == 1)) {
                self.f_bar_727_2(x_5397, (y_5398 + 2), 1, (1 + (x_5397 % 3)), &self.g_snow_4979.get(), 0.8);
            }
            x_5397 = x_5397 + 1;
        }
        i_5396 = 0;;
        'l2: while (i_5396 < 2) {
            x_2_8448 = vg(&([79.0, 93.0]), i_5396);;
            y_3_8452 = 31;;
            j_5399 = 0;;
            'l3: while (j_5399 < 4) {
                u_3_8450 = ((((m::sin((((self.g_t_4968.get() * (1.1 + (wv_5401 * 1.6))) + ((i_5396 as f64) * 1.4)) - ((j_5399 as f64) * 0.25))) * (0.25 + (wv_5401 * 0.5))) + ((wv_5401 * wv_5401) * 1.3)) * (j_5399 as f64)) * 0.45);;
                self.f_bar_727_3(((x_2_8448 + u_3_8450) - ((if (j_5399 > 1) { 1 } else { 0 }) as f64)), (y_3_8452 + j_5399), (if (j_5399 > 1) { 4 } else { 2 }), 1, &(if (j_5399 == 1) { e_5404.clone() } else { c_5402.clone() }), f64::NAN);
                if (j_5399 > 1) {
                    self.f_q_726_0((i64f(m::round((x_2_8448 + u_3_8450))) + 2), (y_3_8452 + j_5399), &d_5403, f64::NAN);
                }
                j_5399 = j_5399 + 1;
            }
            i_5396 = i_5396 + 1;
        }
    }

    fn f_plume_773(&self, tb_5351: f64, hg_5352: f64, sd_5353: f64, X_5354: f64, Y_5355: i64, sp_5356: f64, le0_5357: f64) {
        let mut Tr_5358: f64 = f64::NAN;
        let mut tt_5359: f64 = f64::NAN;
        let mut n_5360: i64 = 0;
        let mut i_5361: i64 = 0;
        let mut l_5362: i64 = 0;
        let mut u_5363: f64 = f64::NAN;
        let mut a_5364: f64 = f64::NAN;
        let mut b_5365: f64 = f64::NAN;
        let mut bx_5366: f64 = f64::NAN;
        let mut Hh_5367: f64 = f64::NAN;
        let mut le_5368: f64 = f64::NAN;
        let mut wd0_5369: f64 = f64::NAN;
        let mut r0_5370: f64 = f64::NAN;
        let mut k_5371: i64 = 0;
        let mut hw_5372: f64 = f64::NAN;
        let mut cx_5373: f64 = f64::NAN;
        let mut v_5374: f64 = f64::NAN;
        let mut pk_5375: f64 = f64::NAN;
        let mut wi_5376: f64 = f64::NAN;
        let mut i_3_8422: i64 = 0;
        let mut a_3_8424: f64 = f64::NAN;
        let mut b_3_8426: f64 = f64::NAN;
        let mut v_2_8427: f64 = f64::NAN;
        let mut u_3_8430: f64 = f64::NAN;
        let mut Hh_3_8433: f64 = f64::NAN;
        Tr_5358 = (0.46 + (0.034 * hg_5352));
        tt_5359 = (tb_5351 / Tr_5358);
        n_5360 = (3 + i64f(m::floor((sp_5356 / 2.6))));
        pk_5375 = (0.3 + (0.4 * self.f_hs_722_0((sd_5353 * 2.3))));
        wi_5376 = (self.g_s_4965.r().d[16].get() * 0.4);
        if (((tt_5359 > 2.2) || (tb_5351 < 0.0)) || (hg_5352 < 1.0)) {
            return;
        }
        l_5362 = 0;;
        'l1: while (l_5362 < 2) {
            i_5361 = 0;;
            'l2: while (i_5361 < n_5360) {
                'c2: {
                    a_5364 = self.f_hs_722_0((((sd_5353 * 7.1) + ((i_5361 as f64) * 3.3)) + ((l_5362 * 50) as f64)));;
                    b_5365 = self.f_hs_722_0((((sd_5353 * 3.7) + ((i_5361 as f64) * 9.1)) + ((l_5362 * 31) as f64)));;
                    v_5374 = ((((i_5361 as f64) + 0.3) + (0.4 * b_5365)) / (n_5360 as f64));;
                    u_5363 = ((tt_5359 - (b_5365 * 0.3)) - (if (l_5362 != 0) { 0.0 } else { 0.06 }));;
                    if ((u_5363 <= 0.0) || (u_5363 >= 2.0)) {
                        break 'c2;
                    }
                    bx_5366 = (X_5354 + ((v_5374 - 0.5) * sp_5356));;
                    Hh_5367 = (((((hg_5352 * (if (l_5362 != 0) { 0.86 } else { 1.06 })) * (0.2 + (0.95 * a_5364))) * (0.28 + (0.9 * self.f_bell_725(v_5374, pk_5375, 0.28)))) * ((2.0 * u_5363) - (u_5363 * u_5363))) + 1.0);;
                    le_5368 = (((((v_5374 - 0.55) * 0.9) + ((b_5365 - 0.5) * 0.25)) * le0_5357) + ((wi_5376 * 0.5) * u_5363));;
                    wd0_5369 = ((0.8 + (sp_5356 * 0.085)) + (hg_5352 * 0.035));;
                    r0_5370 = (if (u_5363 > 1.0) { ((Hh_5367 * (u_5363 - 1.0)) * 0.65) } else { 0.0 });;
                    k_5371 = i64f(m::floor(r0_5370));;
                    'l3: while ((k_5371 as f64) <= Hh_5367) {
                        'c3: {
                            v_2_8427 = ((k_5371 as f64) / (Hh_5367 + 1.0));;
                            if (((u_5363 > 0.9) && (v_2_8427 > 0.45)) && (self.f_hs_722_0(((((i64f(m::floor(((k_5371 as f64) / 2.0))) as f64) * 1.31) + ((i_5361 * 7) as f64)) + (l_5362 as f64))) < ((u_5363 - 0.9) * 0.6))) {
                                break 'c3;
                            }
                            hw_5372 = (((wd0_5369 * (1.0 - (0.5 * self.f_clamp_719_0((u_5363 - 1.0), 0, 1)))) * m::pow((1.0 - v_2_8427), 0.7)) * (1.0 + (0.22 * m::sin((((k_5371 as f64) * 1.1) + (i_5361 as f64))))));;
                            cx_5373 = (bx_5366 + ((le_5368 * (k_5371 as f64)) * (0.6 + (0.8 * v_2_8427))));;
                            self.f_bar_727_1(((cx_5373 - hw_5372) + (if (((k_5371 % 2) != 0) && (u_5363 > 1.1)) { 0.6 } else { 0.0 })), (Y_5355 - k_5371), m::max(1.0, (hw_5372 * 2.0)), 1, &(if (l_5362 != 0) { self.g_fo_4980.get() } else { self.g_fs_4981.get() }), f64::NAN);
                            if ((l_5362 != 0) && (hw_5372 > 1.6)) {
                                self.f_q_726_2(((cx_5373 + hw_5372) - 1.0), (Y_5355 - k_5371), &self.g_fs_4981.get(), f64::NAN);
                            }
                        }
                        k_5371 = k_5371 + 1;
                    }
                }
                i_5361 = i_5361 + 1;
            }
            l_5362 = l_5362 + 1;
        }
        i_3_8422 = 0;;
        'l4: while ((i_3_8422 as f64) < (2.0 + (hg_5352 * 0.26))) {
            a_3_8424 = self.f_hs_722_0(((sd_5353 * 5.0) + ((i_3_8422 as f64) * 2.9)));;
            b_3_8426 = self.f_hs_722_0((sd_5353 + ((i_3_8422 as f64) * 7.3)));;
            u_3_8430 = ((tb_5351 - 0.12) / Tr_5358);;
            Hh_3_8433 = (((Y_5355 - 1) as f64) - (((hg_5352 * 1.12) * (0.55 + (0.55 * a_3_8424))) * ((2.0 * u_3_8430) - (u_3_8430 * u_3_8430))));;
            if ((u_3_8430 > 0.35) && (Hh_3_8433 < ((Y_5355 - 1) as f64))) {
                self.f_bar_727_4(((X_5354 + ((b_3_8426 - 0.5) * (sp_5356 + (((hg_5352 * 0.8) * u_3_8430) * le0_5357)))) + (((wi_5376 * hg_5352) * 0.4) * u_3_8430)), Hh_3_8433, (1 + (i_3_8422 % 2)), 1, &self.g_fo_4980.get(), f64::NAN);
            }
            i_3_8422 = i_3_8422 + 1;
        }
    }

    fn f_onGate_789(&self) {
        let mut i_5492: i64 = 0;
        let mut m_5493: [f64; 2] = <[f64; 2]>::u();
        let mut a_5494: f64 = f64::NAN;
        let mut u_5495: f64 = f64::NAN;
        let mut x_5496: i64 = 0;
        let mut y_5497: i64 = 0;
        let mut l_5498: i64 = 0;
        let mut n_5499: i64 = 0;
        let mut a_2_8522: f64 = f64::NAN;
        let mut i_3_8524: i64 = 0;
        let mut i_4_8525: i64 = 0;
        let mut i_5_8526: i64 = 0;
        let mut i_6_8527: i64 = 0;
        let mut i_7_8528: i64 = 0;
        let mut i_8_8529: i64 = 0;
        let mut m_3_8531: [f64; 2] = <[f64; 2]>::u();
        let mut m_4_8532: [f64; 2] = <[f64; 2]>::u();
        let mut m_5_8533: i64 = 0;
        let mut n_3_8535: i64 = 0;
        let mut n_4_8536: i64 = 0;
        let mut y_3_8538: f64 = f64::NAN;
        let mut y_4_8539: f64 = f64::NAN;
        let mut y_5_8540: i64 = 0;
        let mut x_3_8542: f64 = f64::NAN;
        let mut x_4_8543: f64 = f64::NAN;
        let mut x_5_8544: f64 = f64::NAN;
        let mut l_3_8546: i64 = 0;
        let mut u_3_8548: f64 = f64::NAN;
        let mut u_4_8549: f64 = f64::NAN;
        a_5494 = self.g_s_4965.r().d[12].get();
        if (a_5494 > 0.02) {
            i_5492 = 0;;
            'l1: while (i_5492 < self.g_TOPS_4943.len()) {
                m_5493 = self.g_TOPS_4943.get(i_5492);;
                n_5499 = (if (m_5493[1] < 18.0) { 3 } else { 2 });;
                y_5497 = 0;;
                'l2: while (y_5497 < n_5499) {
                    if (self.f_hs_722_0(((m_5493[0] * 1.3) + m_5493[1])) < ((a_5494 * 1.4) - ((y_5497 as f64) * 0.18))) {
                        self.f_q_726_3(m_5493[0], (m_5493[1] - (y_5497 as f64)), &(if ((y_5497 == 0) && (n_5499 > 2)) { self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[15].get(), 0.25) } else { self.g_snow_4979.get() }), f64::NAN);
                    }
                    y_5497 = y_5497 + 1;
                }
                i_5492 = i_5492 + 1;
            }
        }
        if (self.g_s_4965.r().d[14].get() > 0.05) {
            i_3_8524 = 0;;
            'l3: while (i_3_8524 < self.g_TOPS_4943.len()) {
                m_3_8531 = self.g_TOPS_4943.get(i_3_8524);;
                if (self.f_hs_722_0(((m_3_8531[0] * 3.3) + m_3_8531[1])) < (self.g_s_4965.r().d[14].get() * 0.55)) {
                    self.f_q_726_3(m_3_8531[0], (m_3_8531[1] - 1.0), &self.g_snow_4979.get(), f64::NAN);
                }
                i_3_8524 = i_3_8524 + 1;
            }
        }
        if (self.g_s_4965.r().d[13].get() > 0.03) {
            i_4_8525 = 0;;
            'l4: while (i_4_8525 < self.g_TOPS_4943.len()) {
                m_4_8532 = self.g_TOPS_4943.get(i_4_8525);;
                if (self.f_hs_722_0((((i64f(m::floor((m_4_8532[0] / 4.0))) as f64) * 2.3) + m_4_8532[1])) < (0.62 * self.g_s_4965.r().d[13].get())) {
                    self.f_q_726_3(m_4_8532[0], m_4_8532[1], &self.g_snow_4979.get(), f64::NAN);
                    if (self.f_hs_722_0(m_4_8532[0]) > 0.5) {
                        self.f_q_726_3(m_4_8532[0], (m_4_8532[1] - 1.0), &self.g_snow_4979.get(), f64::NAN);
                    }
                }
                i_4_8525 = i_4_8525 + 1;
            }
            i_5_8526 = 0;;
            'l5: while (i_5_8526 < 14) {
                x_5496 = ((60 + (i_5_8526 * 4)) + (i_5_8526 % 3));;
                if (((x_5496 > 74) && (x_5496 < 100)) || ((i_5_8526 % 2) != 0)) {
                    l_5498 = i64f(m::round(((1.0 + (3.0 * self.f_hs_722_0(((i_5_8526 as f64) * 2.7)))) * self.g_s_4965.r().d[13].get())));;
                    self.f_bar_727_2(x_5496, 28, 1, l_5498, &self.g_snow_4979.get(), 0.9);
                }
                i_5_8526 = i_5_8526 + 1;
            }
            i_6_8527 = 0;;
            'l6: while (i_6_8527 < 5) {
                u_5495 = ((self.g_t_4968.get() * 0.16) + self.f_hs_722_0(((i_6_8527 as f64) * 3.7)));;
                l_3_8546 = i64f(m::floor(u_5495));;
                u_5495 = (u_5495 - (l_3_8546 as f64));;
                x_3_8542 = vg(&([57.0, 78.0, 96.0, 63.0, 117.0]), i_6_8527);;
                m_5_8533 = (if (i_6_8527 < 3) { 16 } else { 28 });;
                if (u_5495 < 0.55) {
                    self.f_bar_727_3(x_3_8542, m_5_8533, 2, (1 + i64f(m::round((u_5495 * 3.0)))), &self.g_snow_4979.get(), self.g_s_4965.r().d[13].get());
                } else {
                    if (u_5495 < 0.8) {
                        y_3_8538 = (((m_5_8533 + 3) as f64) + (((((self.g_yW_4988.get() - m_5_8533) as f64) * (u_5495 - 0.55)) * (u_5495 - 0.55)) * 16.0));;
                        if (y_3_8538 < (self.g_yW_4988.get() as f64)) {
                            self.f_bar_727_4(x_3_8542, y_3_8538, 2, 2, &self.g_snow_4979.get(), self.g_s_4965.r().d[13].get());
                        }
                    } else {
                        self.f_bar_727_1(((x_3_8542 - 1.0) - ((u_5495 - 0.8) * 8.0)), (self.g_yW_4988.get() + 1), (4.0 + ((u_5495 - 0.8) * 16.0)), 1, &self.g_fo_4980.get(), ((self.g_s_4965.r().d[13].get() * (1.0 - u_5495)) * 5.0));
                    }
                }
                i_6_8527 = i_6_8527 + 1;
            }
        }
        a_2_8522 = m::max(m::max((0.35 * self.g_r_4971.r().get(5)), self.g_r_4971.r().get(6)), (0.5 * self.g_r_4971.r().get(11)));;
        if (a_2_8522 > 0.03) {
            i_7_8528 = 0;;
            'l7: while (i_7_8528 < 26) {
                'c7: {
                    x_4_8543 = (if (i_7_8528 < 13) { (58.0 + ((i_7_8528 as f64) * 1.3)) } else { (100.0 + (((i_7_8528 - 13) as f64) * 1.3)) });;
                    if (self.f_hs_722_0(((i_7_8528 as f64) * 3.1)) > (a_2_8522 * 1.2)) {
                        break 'c7;
                    }
                    u_3_8548 = self.f_mod_724_1(((self.g_t_4968.get() * 1.6) + (self.f_hs_722_1(i_7_8528) * 3.0)), 1);;
                    y_4_8539 = (28.0 + ((u_3_8548 * u_3_8548) * ((self.g_yW_4988.get() - 28) as f64)));;
                    self.f_bar_727_4(x_4_8543, y_4_8539, 1, (2 + i64f(m::floor((a_2_8522 * 2.0)))), &self.g_P_4966.r().d[13].get(), 0.8);
                }
                i_7_8528 = i_7_8528 + 1;
            }
            if (self.g_r_4971.r().get(6) > 0.05) {
                n_3_8535 = 0;;
                'l8: while (n_3_8535 < 2) {
                    y_5_8540 = 10;;
                    'l9: while (y_5_8540 < (self.g_yW_4988.get() + 2)) {
                        u_4_8549 = (((y_5_8540 - 10) as f64) / 40.0);;
                        x_5_8544 = (if (n_3_8535 != 0) { (120.0 + (3.0 * m::sqrt(u_4_8549))) } else { (52.0 - (3.0 * m::sqrt(u_4_8549))) });;
                        i_8_8529 = 0;;
                        'l10: while (i_8_8529 < 3) {
                            if (self.f_mod_724_1((((((y_5_8540 as f64) * 0.5) - (self.g_t_4968.get() * 9.0)) + ((i_8_8529 as f64) * 2.7)) + (self.f_hs_722_1(i_8_8529) * 5.0)), 7) < (5.2 - (i_8_8529 as f64))) {
                                self.f_q_726_2((x_5_8544 + ((if (n_3_8535 != 0) { i_8_8529 } else { (-i_8_8529) }) as f64)), y_5_8540, &(if (i_8_8529 == 1) { self.g_fo_4980.get() } else { self.g_P_4966.r().d[13].get() }), (0.9 * self.g_r_4971.r().get(6)));
                            }
                            i_8_8529 = i_8_8529 + 1;
                        }
                        y_5_8540 = y_5_8540 + 1;
                    }
                    n_3_8535 = n_3_8535 + 1;
                }
            }
            if (self.g_r_4971.r().get(6) > 0.05) {
                n_4_8536 = 0;;
                'l11: while (n_4_8536 < 2) {
                    self.f_plume_773((self.f_mod_724_1(((self.g_t_4968.get() * 1.7) + ((n_4_8536 as f64) * 0.4)), 1) * 0.7), (3.4 * self.g_r_4971.r().get(6)), ((i64f(m::floor(((self.g_t_4968.get() * 1.7) + ((n_4_8536 as f64) * 0.4)))) + n_4_8536) as f64), ((if (n_4_8536 != 0) { 124 } else { 49 }) as f64), (self.g_yW_4988.get() + 2), 4.0, 0.8);
                    n_4_8536 = n_4_8536 + 1;
                }
            }
        }
    }

    fn f_collars_778(&self) {
        let l_g_WL_4952 = self.g_WL_4952.sl();
        let mut i_5405: i64 = 0;
        let mut X_5406: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_5407: i64 = 0;
        let mut x_5408: i64 = 0;
        let mut y_5409: i64 = 0;
        let mut u_5410: f64 = f64::NAN;
        let mut x_2_8456: i64 = 0;
        X_5406 = Arr::<[f64; 2]>::of(vec![[61.0, 14.0], [98.0, 14.0], [58.0, 5.0], [112.0, 5.0]]);
        u_5410 = self.f_lift_772(87, 49.5);
        i_5405 = 0;;
        'l1: while (i_5405 < 4) {
            y_5409 = l_g_WL_4952.getif((X_5406.at(i_5405)[0] + 2.0));;
            a_5407 = i64f(m::round(((m::sin(((self.g_t_4968.get() * 1.3) + (i_5405 as f64))) * 0.8) + (u_5410 * 0.35))));;
            x_5408 = ((-a_5407) - 1);;
            'l2: while ((x_5408 as f64) < ((X_5406.at(i_5405)[1] + (a_5407 as f64)) + 1.0)) {
                if (self.f_hs_722_0(((((x_5408 as f64) * 1.7) + ((i_5405 * 9) as f64)) + (i64f(m::floor(((self.g_t_4968.get() * 1.2) + ((x_5408 as f64) * 0.21)))) as f64))) > 0.14) {
                    self.f_q_726_2((X_5406.at(i_5405)[0] + (x_5408 as f64)), y_5409, &self.g_fo_4980.get(), f64::NAN);
                }
                x_5408 = x_5408 + 1;
            }
            x_2_8456 = (1 - a_5407);;
            'l3: while ((x_2_8456 as f64) < ((X_5406.at(i_5405)[1] + (a_5407 as f64)) - 1.0)) {
                if (self.f_hs_722_0(((((x_2_8456 as f64) * 2.7) + ((i_5405 * 5) as f64)) + (i64f(m::floor(((self.g_t_4968.get() * 0.8) + ((x_2_8456 as f64) * 0.17)))) as f64))) > 0.6) {
                    self.f_q_726_2((X_5406.at(i_5405)[0] + (x_2_8456 as f64)), (y_5409 + 1), &self.g_fs_4981.get(), f64::NAN);
                }
                x_2_8456 = x_2_8456 + 1;
            }
            i_5405 = i_5405 + 1;
        }
    }

    fn f_bursts_774(&self) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut i_5377: i64 = 0;
        let mut j_5378: i64 = 0;
        let mut h_5379: f64 = f64::NAN;
        let mut tb_5380: f64 = f64::NAN;
        let mut X_5381: [f64; 4] = <[f64; 4]>::u();
        let mut g_5382: f64 = f64::NAN;
        X_5381 = [70.0, 104.0, 60.0, 114.0];
        i_5377 = i64f(m::ceil((self.g_s_4965.r().d[19].get() - 7.4)));;
        'l1: while ((i_5377 as f64) < (self.g_s_4965.r().d[19].get() - 2.0)) {
            'c1: {
                h_5379 = self.f_tall_752_0(i_5377);;
                if (h_5379 < 2.3) {
                    break 'c1;
                }
                j_5378 = 0;;
                'l2: while (j_5378 < 4) {
                    'c2: {
                        tb_5380 = ((((self.g_s_4965.r().d[19].get() - (i_5377 as f64)) - 5.263262349831306) - l_g_BEND_4950.getf(vg(&X_5381, j_5378))) * self.g_Q0_4987.get());;
                        if ((tb_5380 < 0.0) || (tb_5380 > 4.0)) {
                            break 'c2;
                        }
                        g_5382 = (((h_5379 - 1.2) * (if (j_5378 > 1) { 1.1 } else { 2.5 })) * (0.8 + (0.4 * self.f_hs_722_0((((i_5377 as f64) * 2.9) + (j_5378 as f64))))));;
                        self.f_plume_773(tb_5380, m::min(g_5382, ((if (j_5378 > 1) { 6 } else { 27 }) as f64)), ((i_5377 as f64) + ((j_5378 as f64) * 0.3)), vg(&X_5381, j_5378), self.g_yW_4988.get(), (if (j_5378 > 1) { 4.0 } else { (8.0 + (h_5379 * 0.3)) }), (if (j_5378 > 1) { 0.4 } else { 1.1 }));
                    }
                    j_5378 = j_5378 + 1;
                }
            }
            i_5377 = i_5377 + 1;
        }
    }

    fn f_lerp_720_0(&self, a_5068: i64, b_5069: i64, t_5070: f64) -> f64 {
        return ((a_5068 as f64) + (((b_5069 - a_5068) as f64) * t_5070));
    }

    fn f_heron_786(&self) {
        let mut B_5469: R<S18> = <R<S18>>::u();
        let mut ok_5470: bool = false;
        let mut x_5471: i64 = 0;
        let mut y_5472: i64 = 0;
        let mut c_5473: Arr<f64> = <Arr<f64>>::u();
        let mut d_5474: Arr<f64> = <Arr<f64>>::u();
        let mut u_5475: Arr<f64> = <Arr<f64>>::u();
        let mut m_5476: Arr<Sym> = <Arr<Sym>>::u();
        let mut a_5477: Sym = Sym(0);
        let mut u_2_8509: f64 = f64::NAN;
        let mut u_3_8510: f64 = f64::NAN;
        let mut y_2_8511: f64 = f64::NAN;
        let mut y_3_8512: i64 = 0;
        let mut x_3_8514: f64 = f64::NAN;
        let mut x_4_8515: i64 = 0;
        B_5469 = self.g_s_4965.r().H_.get();
        ok_5470 = (((self.g_pg_4976.get() < 5.0) || (self.g_pg_4976.get() == 10.0)) && (self.g_T3_4975.get() < 2.0));
        c_5473 = self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[15].get(), 0.12);
        d_5474 = self.f_mx_723(&self.g_P_4966.r().d[5].get(), &self.g_ik_4977.get(), 0.3);
        if !tr(B_5469.on_.get()) {
            {  let t0 = B_5469.w_.get(); let t1 = (t0 + self.g_dt_4969.get()); B_5469.w_.set(t1);  };
            if (ok_5470 && (B_5469.w_.get() > 14.0)) {
                B_5469.on_.set(1.0);;
                B_5469.u_.set(0.0);;
            }
            return;
        }
        if (B_5469.on_.get() == 2.0) {
            {  let t2 = B_5469.w_.get(); let t3 = (t2 + self.g_dt_4969.get()); B_5469.w_.set(t3);  };
            if ((B_5469.w_.get() > 17.0) || (!ok_5470 && (B_5469.w_.get() > 1.0))) {
                B_5469.on_.set(3.0);;
                B_5469.u_.set(0.0);;
                B_5469.w_.set(0.0);;
            }
        } else {
            {  let t4 = B_5469.u_.get(); let t5 = (t4 + (self.g_dt_4969.get() / (if (B_5469.on_.get() == 1.0) { 4.6 } else { 5.5 }))); B_5469.u_.set(t5);  };
            if (B_5469.u_.get() >= 1.0) {
                if (B_5469.on_.get() == 1.0) {
                    B_5469.on_.set(2.0);;
                    B_5469.w_.set(0.0);;
                } else {
                    B_5469.on_.set(0.0);;
                    B_5469.w_.set(0.0);;
                }
                return;
            }
        }
        if (B_5469.on_.get() == 2.0) {
            u_5475 = self.g_bg_4982.r().get(9);;
            u_2_8509 = self.f_sm_721_2((((u_5475.get(0) * 0.2126) + (u_5475.get(1) * 0.7152)) + (u_5475.get(2) * 0.0722)), 96, 112);;
            {  let t6 = self.f_mx_723(&Arr::<f64>::of(vec![246.0, 178.0, 104.0]), &self.f_mx_723(&self.g_ik_4977.get(), &Arr::<f64>::of(vec![40.0, 30.0, 60.0]), 0.5), u_2_8509); self.g_K_4967.d[13].set(t6); };
            self.g_K_4967.d[14].set(c_5473.clone());;
            {  let t7 = self.f_mx_723(&self.g_P_4966.r().d[14].get(), &c_5473, 0.45); self.g_K_4967.d[15].set(t7); };
            self.g_K_4967.d[16].set(d_5474.clone());;
            self.g_K_4967.d[17].set(Arr::<f64>::of(vec![246.0, 176.0, 60.0]));;
            m_5476 = (if (m::sin((B_5469.w_.get() * 0.8)) > 0.55) { self.g_HERB_5042.clone() } else { self.g_HERA_5041.clone() });;
            y_5472 = 0;;
            'l1: while (y_5472 < m_5476.len()) {
                x_5471 = 0;;
                'l2: while (x_5471 < self.st.len(m_5476.get(y_5472))) {
                    a_5477 = self.g_HKEY_5040.dg(self.st.char_at(m_5476.get(y_5472), (x_5471 as f64)));;
                    if a_5477.some() {
                        self.f_q_726_0((67 + x_5471), (1 + y_5472), &self.g_K_4967.dg(a_5477), f64::NAN);
                    }
                    x_5471 = x_5471 + 1;
                }
                y_5472 = y_5472 + 1;
            }
            return;
        }
        u_3_8510 = B_5469.u_.get();;
        if (B_5469.on_.get() == 1.0) {
            x_3_8514 = self.f_lerp_720_0((-10), 72, ((1.0 - (((1.0 - u_3_8510) * (1.0 - u_3_8510)) * 0.35)) - ((1.0 - u_3_8510) * 0.65)));;
            y_2_8511 = ((6.0 + (((14.0 * (1.0 - u_3_8510)) * (1.0 - u_3_8510)) * (1.0 - (0.4 * u_3_8510)))) - ((if (u_3_8510 > 0.8) { 0 } else { 0 }) as f64));;
        } else {
            x_3_8514 = self.f_lerp_720_0(72, 140, (((u_3_8510 * u_3_8510) * 0.4) + (u_3_8510 * 0.6)));;
            y_2_8511 = (5.4 - (1.4 * m::sin((u_3_8510 * 3.141592653589793))));;
        }
        x_4_8515 = i64f(m::round(x_3_8514));;
        y_3_8512 = i64f(m::round(y_2_8511));;
        self.f_bar_727_2(x_4_8515, y_3_8512, 6, 2, &c_5473, f64::NAN);
        self.f_bar_727_2((x_4_8515 + 6), (y_3_8512 - 1), 2, 1, &c_5473, f64::NAN);
        self.f_bar_727_0((x_4_8515 + 8), (y_3_8512 - 1), 2, 1, [240.0, 176.0, 60.0], f64::NAN);
        self.f_bar_727_2((x_4_8515 - 4), (y_3_8512 + 1), 4, 1, &d_5474, f64::NAN);
        if (self.f_mod_724_1((self.g_t_4968.get() * 1.5), 1) < 0.5) {
            self.f_bar_727_2((x_4_8515 + 1), (y_3_8512 - 3), 3, 3, &c_5473, f64::NAN);
            self.f_bar_727_2(x_4_8515, (y_3_8512 - 4), 3, 1, &d_5474, f64::NAN);
        } else {
            self.f_bar_727_2((x_4_8515 + 1), (y_3_8512 + 2), 3, 2, &c_5473, f64::NAN);
            self.f_bar_727_2(x_4_8515, (y_3_8512 + 4), 3, 1, &d_5474, f64::NAN);
        }
    }

    fn f_fog_797(&self) {
        let l_g_FT_5054 = self.g_FT_5054.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_5544: f64 = f64::NAN;
        let mut x_5545: i64 = 0;
        let mut y_5546: i64 = 0;
        let mut v_5547: f64 = f64::NAN;
        let mut n_5548: i64 = 0;
        let mut c_5549: Arr<f64> = <Arr<f64>>::u();
        let mut d_5550: Arr<f64> = <Arr<f64>>::u();
        let mut e_5551: Arr<f64> = <Arr<f64>>::u();
        let mut z_5552: f64 = f64::NAN;
        let mut x_2_8618: i64 = 0;
        let mut v_2_8619: f64 = f64::NAN;
        a_5544 = self.g_w_4970.r().get(4);
        c_5549 = self.f_mx_723(&self.g_P_4966.r().d[17].get(), &self.g_P_4966.r().d[16].get(), 0.35);
        d_5550 = self.f_mx_723(&c_5549, &self.g_WHITE_4962, ((0.18 * self.g_wd_4972.get()) + 0.05));
        z_5552 = (5.0 * m::sq(m::max(0.0, m::sin(((self.g_t_4968.get() * 6.283185307179586) / 26.0)))));
        if (a_5544 < 0.02) {
            return;
        }
        x_5545 = 0;;
        'l1: while (x_5545 < 128) {
            l_g_FT_5054.set(x_5545, ((((17.0 + z_5552) + (2.2 * m::sin((((x_5545 as f64) * 0.055) - (self.g_t_4968.get() * 0.21))))) + (1.4 * m::sin((((x_5545 as f64) * 0.13) + (self.g_t_4968.get() * 0.17))))) + (2.0 * m::sin((((x_5545 as f64) * 0.021) + (self.g_t_4968.get() * 0.1))))));;
            x_5545 = x_5545 + 1;
        }
        y_5546 = 12;;
        'l2: while (y_5546 < 62) {
            x_2_8618 = 0;;
            'l3: while (x_2_8618 < 128) {
                'c3: {
                    v_5547 = ((y_5546 as f64) - l_g_FT_5054.get(x_2_8618));;
                    if (v_5547 <= 0.0) {
                        break 'c3;
                    }
                    e_5551 = (if (((v_5547 > 9.0) && (v_5547 < 11.0)) || ((v_5547 > 19.0) && (v_5547 < 20.5))) { d_5550.clone() } else { c_5549.clone() });;
                    v_2_8619 = ((if (v_5547 < 3.0) { 0.3 } else { (if (v_5547 < 6.0) { 0.52 } else { (if (v_5547 < 10.0) { 0.7 } else { (if (y_5546 < 45) { 0.84 } else { (if (y_5546 < 52) { 0.72 } else { 0.5 }) }) }) }) }) * a_5544);;
                    n_5548 = (((y_5546 * 128) + x_2_8618) * 3);;
                    { let t0 = n_5548; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((e_5551.get(0) - (l_g_fb_5.geti(n_5548) as f64)) * v_2_8619)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_5548 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((e_5551.get(1) - (l_g_fb_5.geti((n_5548 + 1)) as f64)) * v_2_8619)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_5548 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((e_5551.get(2) - (l_g_fb_5.geti((n_5548 + 2)) as f64)) * v_2_8619)); l_g_fb_5.set(t6, t8);  };
                }
                x_2_8618 = x_2_8618 + 1;
            }
            y_5546 = y_5546 + 1;
        }
    }

    fn f_walls_771_2(&self, a_5340: f64, b_5341: i64, i0_5342: f64) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let mut i_5343: i64 = 0;
        let mut cr_5344: f64 = f64::NAN;
        let mut y_5345: f64 = f64::NAN;
        i_5343 = i64f(m::ceil(((self.g_s_4965.r().d[19].get() - 7.4) + 0.000001)));
        'l1: while ((i_5343 as f64) < (self.g_s_4965.r().d[19].get() - 2.0)) {
            cr_5344 = (self.g_s_4965.r().d[19].get() - (i_5343 as f64));;
            y_5345 = self.f_row_736((cr_5344 - l_g_BEND_4950.get(87)));;
            if ((y_5345 >= a_5340) && (y_5345 < (b_5341 as f64))) {
                self.f_wall_770(i_5343, cr_5344);
            }
            i_5343 = i_5343 + 1;
        }
    }

    fn f_lamp_787_0(&self, x_5478: i64, y_5479: i64, w_5480: i64, h_5481: i64, c_5482: &Arr<f64>) {
        let l_g_SMAP_4935 = self.g_SMAP_4935.sl();
        let mut j_5483: i64 = 0;
        let mut i_5484: i64 = 0;
        j_5483 = y_5479;
        'l1: while (j_5483 < (y_5479 + h_5481)) {
            i_5484 = x_5478;
            'l2: while (i_5484 < (x_5478 + w_5480)) {
                if ((j_5483 > 46) || !(l_g_SMAP_4935.geti(((j_5483 * 128) + i_5484)) != 0)) {
                    self.f_q_726_0(i_5484, j_5483, &c_5482, f64::NAN);
                }
                i_5484 = i_5484 + 1;
            }
            j_5483 = j_5483 + 1;
        }
    }

    fn f_lamp_787_1(&self, x_5478: i64, y_5479: i64, w_5480: i64, h_5481: i64, c_5482: [f64; 3]) {
        let l_g_SMAP_4935 = self.g_SMAP_4935.sl();
        let mut j_5483: i64 = 0;
        let mut i_5484: i64 = 0;
        j_5483 = y_5479;
        'l1: while (j_5483 < (y_5479 + h_5481)) {
            i_5484 = x_5478;
            'l2: while (i_5484 < (x_5478 + w_5480)) {
                if ((j_5483 > 46) || !(l_g_SMAP_4935.geti(((j_5483 * 128) + i_5484)) != 0)) {
                    self.f_q_726_1(i_5484, j_5483, c_5482, f64::NAN);
                }
                i_5484 = i_5484 + 1;
            }
            j_5483 = j_5483 + 1;
        }
    }

    fn f_lanterns_788(&self) {
        let mut i_5485: i64 = 0;
        let mut u_5486: f64 = f64::NAN;
        let mut x_5487: i64 = 0;
        let mut y_5488: i64 = 0;
        let mut on_5489: bool = false;
        let mut g_5490: i64 = 0;
        let mut L_5491: Arr<f64> = <Arr<f64>>::u();
        on_5489 = ((self.g_wn_4974.get() > 0.6) && !tr(self.g_HUSH_4996.getf(self.g_pg_4976.get())));
        L_5491 = self.g_s_4965.r().ln_.get();
        if ((on_5489 && (L_5491.get(0) <= 0.0)) && (L_5491.get(1) <= 0.0)) {
            L_5491.set(0, 0.000001);;
        }
        if (((on_5489 && (L_5491.get(1) <= 0.0)) && (L_5491.get(0) > 0.4)) && (L_5491.get(0) < 0.6)) {
            L_5491.set(1, 0.000001);;
        }
        if (((on_5489 && (L_5491.get(0) <= 0.0)) && (L_5491.get(1) > 0.4)) && (L_5491.get(1) < 0.6)) {
            L_5491.set(0, 0.000001);;
        }
        i_5485 = 0;;
        'l1: while (i_5485 < 2) {
            'c1: {
                if (L_5491.get(i_5485) <= 0.0) {
                    break 'c1;
                }
                { let t0 = i_5485; let t1 = L_5491.get(t0); let t2 = (t1 + (self.g_dt_4969.get() / 40.0)); L_5491.set(t0, t2);  };
                if (L_5491.get(i_5485) >= 1.0) {
                    L_5491.set(i_5485, 0.0);;
                    break 'c1;
                }
                u_5486 = L_5491.get(i_5485);;
                x_5487 = i64f(m::round(self.f_lerp_720_0(45, 123, u_5486)));;
                y_5488 = i64f(m::round(((((45.5 + (11.5 * m::pow(u_5486, 0.8))) + (0.8 * m::sin(((self.g_t_4968.get() * 0.9) + (i_5485 as f64))))) - (self.f_lift_772(x_5487, 51.0) * 0.7)) - (self.g_s_4965.r().d[18].get() * 0.6))));;
                self.f_lamp_787_0((x_5487 - 1), (y_5488 - 3), 3, 3, &self.f_mx_723(&self.g_LAMP_4961, &self.g_WHITE_4962, 0.2));
                self.f_lamp_787_1((x_5487 - 1), (y_5488 - 4), 3, 1, self.g_FIRE_4960);
                self.f_lamp_787_0((x_5487 - 2), y_5488, 5, 1, &self.g_P_4966.r().d[23].get());
                g_5490 = 2;;
                'l2: while (g_5490 < 6) {
                    self.f_bar_727_0(((x_5487 - 1) + i64f(m::round(m::sin(((self.g_t_4968.get() * 1.5) + (g_5490 as f64)))))), (y_5488 + g_5490), 2, 1, self.g_FIRE_4960, 0.7);
                    g_5490 = (g_5490 + 2);;
                }
                let _ = self.g_GX_4989.r().push(R::new(S23 { _0_: Cell::new((x_5487 as f64)), _1_: Cell::new(((y_5488 - 2) as f64)), _2_: Cell::new(8.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new((0.6 * m::min(m::min(1.0, (u_5486 * 7.0)), ((1.0 - u_5486) * 7.0)))) }));
            }
            i_5485 = i_5485 + 1;
        }
    }

    fn f_cyc_735_1(&self, y_5132: f64) -> f64 {
        return (m::log((2.3 + ((y_5132 - 41.0) * 0.3))) / 0.3);
    }

    fn f_lerp_720_1(&self, a_5068: f64, b_5069: f64, t_5070: f64) -> f64 {
        return (a_5068 + ((b_5069 - a_5068) * t_5070));
    }

    fn f_beach_781(&self) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let l_g_SHORE_4949 = self.g_SHORE_4949.sl();
        let mut TS_5423: f64 = f64::NAN;
        let mut x_5424: i64 = 0;
        let mut y_5425: i64 = 0;
        let mut z_5426: f64 = f64::NAN;
        let mut u_5427: f64 = f64::NAN;
        let mut i_5428: i64 = 0;
        let mut e1_5430: i64 = 0;
        let mut A_5432: f64 = f64::NAN;
        let mut S_5433: f64 = f64::NAN;
        let mut edge_5434: f64 = f64::NAN;
        let mut reach_5435: f64 = f64::NAN;
        let mut wetY_5436: f64 = f64::NAN;
        let mut c_5437: Arr<f64> = <Arr<f64>>::u();
        let mut sd_5438: Arr<f64> = <Arr<f64>>::u();
        let mut sk_5439: Arr<f64> = <Arr<f64>>::u();
        let mut rip_5440: Arr<f64> = <Arr<f64>>::u();
        let mut CS_5441: f64 = f64::NAN;
        let mut snc_5442: Arr<f64> = <Arr<f64>>::u();
        let mut sl0_5443: Arr<f64> = <Arr<f64>>::u();
        let mut v_5444: f64 = f64::NAN;
        let mut d_5445: i64 = 0;
        let mut x_2_8468: f64 = f64::NAN;
        let mut i_3_8471: i64 = 0;
        let mut v_2_8475: f64 = f64::NAN;
        let mut y_2_8480: i64 = 0;
        let mut y_4_8482: f64 = f64::NAN;
        TS_5423 = ((self.g_s_4965.r().d[18].get() * 1.15) + (m::max(0.0, (self.g_s_4965.r().d[18].get() - 1.7)) * 1.1));
        z_5426 = self.g_s_4965.r().d[19].get();
        sd_5438 = self.g_P_4966.r().d[8].get();
        sk_5439 = self.g_P_4966.r().d[26].get();
        rip_5440 = self.f_mx_723(&self.g_P_4966.r().d[8].get(), &self.g_P_4966.r().d[26].get(), 0.45);
        CS_5441 = self.f_cyc_735_1(57.5);
        snc_5442 = self.g_snow_4979.get();
        sl0_5443 = self.f_mx_723(&self.g_snow_4979.get(), &self.g_P_4966.r().d[7].get(), 0.42);
        x_5424 = 0;;
        'l1: while (x_5424 < 128) {
            u_5427 = ((z_5426 - CS_5441) - l_g_BEND_4950.get(x_5424));;
            i_5428 = i64f(m::floor(u_5427));;
            u_5427 = (u_5427 - (i_5428 as f64));;
            A_5432 = m::min(4.6, (1.0 + (0.72 * self.f_tall_752_0(i_5428))));;
            S_5433 = (if (u_5427 < 0.26) { (1.0 - ((1.0 - (u_5427 / 0.26)) * (1.0 - (u_5427 / 0.26)))) } else { (1.0 - m::pow(((u_5427 - 0.26) / 0.74), 1.25)) });;
            edge_5434 = (((l_g_SHORE_4949.get(x_5424) + TS_5423) + (A_5432 * S_5433)) + ((0.5 * m::sin((((x_5424 as f64) * 0.33) + ((i_5428 * 2) as f64)))) * S_5433));;
            v_5444 = m::min(4.6, (1.0 + (0.72 * self.f_tall_752_0((i_5428 - 1)))));;
            reach_5435 = (((l_g_SHORE_4949.get(x_5424) + TS_5423) + 1.0) + self.f_lerp_720_1(v_5444, A_5432, self.f_sm_721_1(u_5427, 0, 0.26)));;
            e1_5430 = i64f(m::round(edge_5434));;
            wetY_5436 = m::max(edge_5434, reach_5435);;
            y_5425 = 41.max((e1_5430 - i64f(m::round((1.0 + (((0.8 * A_5432) * S_5433) * (1.0 - (0.4 * u_5427))))))));;
            'l2: while ((y_5425 < e1_5430) && (y_5425 < 64)) {
                d_5445 = (e1_5430 - y_5425);;
                v_2_8475 = self.f_hs_722_0((((i64f(m::floor(((((x_5424 + (y_5425 * 3)) + (i_5428 * 7)) as f64) / 3.0))) as f64) * 1.9) + ((y_5425 as f64) * 5.1)));;
                if (d_5445 < 2) {
                    self.f_q_726_0(x_5424, y_5425, &self.g_fo_4980.get(), f64::NAN);
                } else {
                    if (v_2_8475 > (0.45 + (0.4 * u_5427))) {
                        self.f_q_726_0(x_5424, y_5425, &(if (v_2_8475 > 0.86) { self.g_fo_4980.get() } else { self.g_fs_4981.get() }), f64::NAN);
                    }
                }
                y_5425 = y_5425 + 1;
            }
            y_2_8480 = 41.max(e1_5430);;
            'l3: while (y_2_8480 < 64) {
                c_5437 = (if (((y_2_8480 as f64) < wetY_5436) || ((self.g_s_4965.r().d[11].get() > 0.5) && (self.f_hs_722_0(((i64f(m::floor((((x_5424 + (y_2_8480 * 5)) as f64) / 9.0))) as f64) + ((y_2_8480 as f64) * 3.1))) < (self.g_s_4965.r().d[11].get() * 0.7)))) { sk_5439.clone() } else { (if ((((x_5424 + (y_2_8480 * 5)) % 11) < 6) && (self.f_hs_722_0(((i64f(m::floor((((x_5424 + (y_2_8480 * 5)) as f64) / 11.0))) as f64) + ((y_2_8480 as f64) * 7.3))) > 0.55)) { rip_5440.clone() } else { sd_5438.clone() }) });;
                if ((self.g_s_4965.r().d[12].get() > 0.01) && ((y_2_8480 as f64) > ((reach_5435 - 1.0) + ((1.0 - self.g_s_4965.r().d[12].get()) * 5.0)))) {
                    c_5437 = self.f_mx_723(&c_5437, &snc_5442, self.g_s_4965.r().d[12].get());;
                } else {
                    if ((self.g_s_4965.r().d[13].get() > 0.02) && (self.f_hs_722_0((((i64f(m::floor((((x_5424 + (y_2_8480 * 4)) as f64) / 6.0))) as f64) * 1.7) + (y_2_8480 as f64))) < (0.5 * self.g_s_4965.r().d[13].get()))) {
                        c_5437 = sl0_5443.clone();;
                    }
                }
                self.f_q_726_0(x_5424, y_2_8480, &c_5437, f64::NAN);
                y_2_8480 = y_2_8480 + 1;
            }
            if ((((self.g_s_4965.r().d[11].get() > 0.3) && (e1_5430 < 61)) && ((x_5424 % 9) < 6)) && (self.f_hs_722_1((i64f(m::floor(((x_5424 as f64) / 9.0))) * 3)) > 0.4)) {
                self.f_q_726_0(x_5424, 62, &self.f_mx_723(&self.g_P_4966.r().d[19].get(), &self.g_P_4966.r().d[13].get(), 0.4), self.g_s_4965.r().d[11].get());
            }
            x_5424 = x_5424 + 1;
        }
        if (self.g_s_4965.r().d[14].get() > 0.02) {
            i_3_8471 = 0;;
            'l4: while ((i_3_8471 as f64) < (120.0 * self.g_s_4965.r().d[14].get())) {
                x_2_8468 = (self.f_hs_722_0(((i_3_8471 as f64) * 1.7)) * 128.0);;
                y_4_8482 = (59.0 + (self.f_hs_722_0(((i_3_8471 as f64) * 3.9)) * 5.0));;
                if (y_4_8482 > ((l_g_SHORE_4949.get(i64f(m::floor(x_2_8468))) + TS_5423) + 1.5)) {
                    self.f_bar_727_4(x_2_8468, y_4_8482, (1 + (i_3_8471 % 2)), 1, &self.g_snow_4979.get(), f64::NAN);
                }
                i_3_8471 = i_3_8471 + 1;
            }
        }
    }

    fn f_clamp_719_2(&self, v_5065: i64, a_5066: i64, b_5067: i64) -> i64 {
        return (if (v_5065 < a_5066) { a_5066 } else { (if (v_5065 > b_5067) { b_5067 } else { v_5065 }) });
    }

    fn f_ln_728(&self, x0_5097: i64, y0_5098: i64, x1_5099: i64, y1_5100: i64, c_5101: &Arr<f64>, a_5102: f64) {
        let mut n_5103: i64 = 0;
        let mut i_5104: i64 = 0;
        let mut x0_2_8290: i64 = 0;
        let mut y0_2_8291: i64 = 0;
        let mut x1_2_8292: i64 = 0;
        let mut y1_2_8293: i64 = 0;
        x0_2_8290 = x0_5097;;
        y0_2_8291 = y0_5098;;
        x1_2_8292 = x1_5099;;
        y1_2_8293 = y1_5100;;
        n_5103 = ((x1_2_8292 - x0_2_8290).abs()).max((y1_2_8293 - y0_2_8291).abs());
        i_5104 = 0;;
        'l1: while (i_5104 <= n_5103) {
            self.f_q_726_0(i64f(m::round(self.f_lerp_720_0(x0_2_8290, x1_2_8292, (if (n_5103 != 0) { ((i_5104 as f64) / (n_5103 as f64)) } else { 0.0 })))), i64f(m::round(self.f_lerp_720_0(y0_2_8291, y1_2_8293, (if (n_5103 != 0) { ((i_5104 as f64) / (n_5103 as f64)) } else { 0.0 })))), &c_5101, a_5102);
            i_5104 = i_5104 + 1;
        }
    }

    fn f_boat_780(&self) {
        let mut u_5417: f64 = f64::NAN;
        let mut x_5418: i64 = 0;
        let mut y_5419: i64 = 0;
        let mut i_5420: i64 = 0;
        let mut m_5421: R<S34> = <R<S34>>::u();
        let mut Kb_5422: R<S35> = <R<S35>>::u();
        let mut y_2_8464: i64 = 0;
        let mut i_2_8465: i64 = 0;
        let mut i_3_8466: i64 = 0;
        u_5417 = self.f_lift_772(38, 52.5);
        x_5418 = (25 + i64f(m::round(((m::sin((self.g_t_4968.get() * 0.31)) * 1.2) + ((self.g_s_4965.r().d[16].get() * 1.4) * m::sin((self.g_t_4968.get() * 0.9)))))));
        y_5419 = i64f(m::round((((50.0 - (self.g_s_4965.r().d[18].get() * 0.75)) - (u_5417 * 0.75)) + (0.5 * m::sin((self.g_t_4968.get() * 0.9))))));
        Kb_5422 = { let t0: Arr<f64> = self.f_mx_723(&self.g_P_4966.r().d[11].get(), &self.g_P_4966.r().d[8].get(), 0.45); let t1: Arr<f64> = self.g_P_4966.r().d[11].get(); let t2: Arr<f64> = self.f_mx_723(&self.g_P_4966.r().d[11].get(), &self.g_ik_4977.get(), 0.55); let t3: Arr<f64> = self.f_mx_723(&self.g_K_4967.d[9].get(), &self.g_snow_4979.get(), self.g_s_4965.r().d[12].get()); R::new(S35 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };
        y_2_8464 = self.f_clamp_719_2(y_5419, 42, 53);;
        self.f_ln_728((x_5418 + 1), (y_2_8464 + 2), 14, i64f(m::round((57.0 - (self.g_s_4965.r().d[18].get() * 0.3)))), &self.f_mx_723(&self.g_K_4967.d[9].get(), &self.g_ik_4977.get(), 0.3), 0.9);
        i_5420 = 0;;
        'l1: while (i_5420 < self.g_BOAT_4938.len()) {
            m_5421 = self.g_BOAT_4938.get(i_5420);;
            self.f_q_726_3(((x_5418 as f64) + m_5421._0_.get()), ((y_2_8464 as f64) + m_5421._1_.get()), &Kb_5422.dg(m_5421._2_.get()), f64::NAN);
            if (((self.g_s_4965.r().d[12].get() > 0.5) && (((m_5421._1_.get() == 3.0) && (m_5421._0_.get() > 3.0)) || (m_5421._1_.get() == 0.0))) && (m_5421._2_.get() != Sym(111))) {
                self.f_q_726_3(((x_5418 as f64) + m_5421._0_.get()), ((y_2_8464 as f64) + m_5421._1_.get()), &self.g_snow_4979.get(), f64::NAN);
            }
            i_5420 = i_5420 + 1;
        }
        if (self.g_s_4965.r().r_.r().get(6) > 0.5) {
            self.f_bar_727_2((x_5418 + 12), (y_2_8464 + 2), 5, 1, &self.g_P_4966.r().d[13].get(), self.g_s_4965.r().r_.r().get(6));
        }
        if ((self.g_sunV_4985.get() + self.g_moonV_4986.get()) > 0.05) {
            i_2_8465 = 2;;
            'l2: while (i_2_8465 < 19) {
                self.f_q_726_0((x_5418 + i_2_8465), (y_2_8464 + 3), &(if (self.g_sunV_4985.get() > 0.05) { self.g_low_4978.get() } else { self.g_K_4967.d[11].get() }), (0.4 * m::max(self.g_sunV_4985.get(), self.g_moonV_4986.get())));
                i_2_8465 = i_2_8465 + 1;
            }
        }
        i_3_8466 = 2;;
        'l3: while (i_3_8466 < 20) {
            if (self.f_hs_722_0((((i_3_8466 as f64) * 1.3) + (i64f(m::floor(((self.g_t_4968.get() * 1.1) + ((i_3_8466 as f64) * 0.2)))) as f64))) > 0.3) {
                self.f_q_726_0((x_5418 + i_3_8466), (y_2_8464 + 6), &(if ((i_3_8466 % 5) != 0) { self.g_P_4966.r().d[7].get() } else { self.g_fs_4981.get() }), 0.8);
            }
            i_3_8466 = i_3_8466 + 1;
        }
    }

    fn f_bar_727_6(&self, x_5089: f64, y_5090: f64, w_5091: i64, h_5092: i64, c_5093: [f64; 3], a_5094: f64) {
        let mut j_5095: i64 = 0;
        let mut i_5096: i64 = 0;
        let mut x_2_8286: i64 = 0;
        let mut y_2_8287: i64 = 0;
        let mut w_2_8288: i64 = 0;
        x_2_8286 = i64f(m::round(x_5089));;
        y_2_8287 = i64f(m::round(y_5090));;
        w_2_8288 = w_5091;;
        j_5095 = 0;
        'l1: while (j_5095 < h_5092) {
            i_5096 = 0;
            'l2: while (i_5096 < w_2_8288) {
                self.f_q_726_1((x_2_8286 + i_5096), (y_2_8287 + j_5095), c_5093, a_5094);
                i_5096 = i_5096 + 1;
            }
            j_5095 = j_5095 + 1;
        }
    }

    fn f_steps_782(&self) {
        let mut i_5446: i64 = 0;
        let mut m_5447: R<S36> = <R<S36>>::u();
        let mut c_5448: f64 = f64::NAN;
        let mut a_5449: f64 = f64::NAN;
        let mut i_2_8485: i64 = 0;
        let mut i_3_8486: i64 = 0;
        let mut i_4_8487: i64 = 0;
        let mut m_3_8489: [f64; 2] = <[f64; 2]>::u();
        let mut m_4_8490: [f64; 2] = <[f64; 2]>::u();
        a_5449 = self.g_s_4965.r().d[12].get();
        i_5446 = 0;;
        'l1: while (i_5446 < self.g_QUAY_4936.len()) {
            m_5447 = self.g_QUAY_4936.get(i_5446);;
            self.f_q_726_3(m_5447._0_.get(), m_5447._1_.get(), &self.g_K_4967.dg(m_5447._2_.get()), f64::NAN);
            i_5446 = i_5446 + 1;
        }
        i_2_8485 = 0;;
        'l2: while (i_2_8485 < self.g_QTOP_4945.len()) {
            m_3_8489 = self.g_QTOP_4945.get(i_2_8485);;
            if ((a_5449 > 0.02) && (self.f_hs_722_0((m_3_8489[0] * 1.3)) < (a_5449 * 1.3))) {
                self.f_q_726_3(m_3_8489[0], m_3_8489[1], &self.g_snow_4979.get(), f64::NAN);
                if (a_5449 > 0.6) {
                    self.f_q_726_3(m_3_8489[0], (m_3_8489[1] - 1.0), &self.g_snow_4979.get(), f64::NAN);
                }
            } else {
                if ((self.g_s_4965.r().d[14].get() > 0.1) && (self.f_hs_722_0((m_3_8489[0] * 3.1)) < (self.g_s_4965.r().d[14].get() * 0.6))) {
                    self.f_q_726_3(m_3_8489[0], (m_3_8489[1] - 1.0), &self.g_snow_4979.get(), f64::NAN);
                } else {
                    if ((self.g_s_4965.r().d[13].get() > 0.1) && (self.f_hs_722_0(((i64f(m::floor((m_3_8489[0] / 2.0))) as f64) * 3.1)) < (self.g_s_4965.r().d[13].get() * 0.8))) {
                        self.f_q_726_3(m_3_8489[0], m_3_8489[1], &self.g_snow_4979.get(), 0.8);
                    } else {
                        if (self.g_s_4965.r().d[11].get() > 0.4) {
                            self.f_q_726_3(m_3_8489[0], m_3_8489[1], &self.g_P_4966.r().d[13].get(), (0.4 * self.g_s_4965.r().d[11].get()));
                        }
                    }
                }
            }
            i_2_8485 = i_2_8485 + 1;
        }
        if (self.g_s_4965.r().r_.r().get(6) > 0.05) {
            i_3_8486 = 0;;
            'l3: while (i_3_8486 < 26) {
                m_4_8490 = (Arr::<[f64; 2]>::of(vec![[110.0, 53.0], [104.0, 56.0], [98.0, 59.0]])).get((i_3_8486 % 3));;
                c_5448 = self.f_mod_724_1(((self.g_t_4968.get() * 2.2) + ((i_3_8486 as f64) * 0.37)), 1);;
                self.f_bar_727_4((((m_4_8490[0] + 4.0) + (self.f_hs_722_1(i_3_8486) * 3.0)) - (c_5448 * 1.2)), (m_4_8490[1] + (c_5448 * 3.0)), 1, 2, &self.g_fo_4980.get(), (self.g_s_4965.r().r_.r().get(6) * 0.85));
                i_3_8486 = i_3_8486 + 1;
            }
        }
        if (self.g_s_4965.r().d[9].get() > 0.02) {
            i_4_8487 = 0;;
            'l4: while (i_4_8487 < 3) {
                self.f_bar_727_6(vg(&([116.0, 110.0, 104.0]), i_4_8487), vg(&([52.0, 55.0, 58.0]), i_4_8487), (if (i_4_8487 != 0) { 6 } else { 12 }), 2, self.g_FIRE_4960, (((0.55 - ((i_4_8487 as f64) * 0.16)) * self.g_s_4965.r().d[9].get()) * (1.0 - (0.6 * self.g_wd_4972.get()))));
                i_4_8487 = i_4_8487 + 1;
            }
        }
    }

    fn f_flood_783(&self) {
        let mut e_5450: f64 = f64::NAN;
        let mut x_5451: i64 = 0;
        let mut y_5452: i64 = 0;
        let mut z_5453: i64 = 0;
        e_5450 = (62.6 - ((self.g_s_4965.r().d[18].get() - 3.0) * 1.5));
        if (self.g_s_4965.r().d[18].get() < 2.6) {
            return;
        }
        x_5451 = 0;;
        'l1: while (x_5451 < 128) {
            'c1: {
                z_5453 = i64f(m::round(((e_5450 + (0.8 * m::sin((((x_5451 as f64) * 0.21) + (self.g_t_4968.get() * 0.9))))) + (0.5 * m::sin((((x_5451 as f64) * 0.09) - (self.g_t_4968.get() * 0.6)))))));;
                if (z_5453 > 63) {
                    break 'c1;
                }
                self.f_q_726_0(x_5451, z_5453, &(if (self.f_hs_722_1((i64f(m::floor(((x_5451 as f64) / 3.0))) + i64f(m::floor((self.g_t_4968.get() * 0.8))))) > 0.4) { self.g_P_4966.r().d[13].get() } else { self.g_P_4966.r().d[19].get() }), f64::NAN);
                y_5452 = (z_5453 + 1);;
                'l2: while (y_5452 < 64) {
                    self.f_q_726_0(x_5451, y_5452, &(if ((((x_5451 + (y_5452 * 3)) + i64f(m::floor((self.g_t_4968.get() * 2.0)))) % 13) < 4) { self.g_P_4966.r().d[19].get() } else { self.g_P_4966.r().d[20].get() }), f64::NAN);
                    y_5452 = y_5452 + 1;
                }
            }
            x_5451 = x_5451 + 1;
        }
    }

    fn f_q_726_4(&self, x_5084: i64, y_5085: f64, c_5086: &Arr<f64>, a_5087: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_5088: i64 = 0;
        let mut x_2_8284: i64 = 0;
        let mut y_2_8285: i64 = 0;
        x_2_8284 = x_5084;;
        y_2_8285 = i64f(m::floor(y_5085));;
        if ((((x_2_8284 < 0) || (y_2_8285 < 0)) || (x_2_8284 >= 128)) || (y_2_8285 >= 64)) {
            return;
        }
        i_5088 = (((y_2_8285 * 128) + x_2_8284) * 3);
        if (a_5087.is_nan() || (a_5087 >= 1.0)) {
            l_g_fb_5.set(i_5088, c_5086.get(0));;
            l_g_fb_5.set((i_5088 + 1), c_5086.get(1));;
            l_g_fb_5.set((i_5088 + 2), c_5086.get(2));;
        } else {
            if (a_5087 > 0.0) {
                { let t0 = i_5088; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5086.get(0) - (l_g_fb_5.geti(i_5088) as f64)) * a_5087)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_5088 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5086.get(1) - (l_g_fb_5.geti((i_5088 + 1)) as f64)) * a_5087)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_5088 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5086.get(2) - (l_g_fb_5.geti((i_5088 + 2)) as f64)) * a_5087)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_wisps_798(&self) {
        let mut a_5553: f64 = f64::NAN;
        let mut i_5554: i64 = 0;
        let mut X_5555: f64 = f64::NAN;
        let mut x_5556: i64 = 0;
        let mut u_5557: f64 = f64::NAN;
        let mut h_5558: f64 = f64::NAN;
        let mut y_5559: i64 = 0;
        let mut c_5560: Arr<f64> = <Arr<f64>>::u();
        a_5553 = self.g_w_4970.r().get(4);
        c_5560 = self.f_mx_723(&self.g_P_4966.r().d[17].get(), &self.g_WHITE_4962, (0.12 * self.g_wd_4972.get()));
        if (a_5553 < 0.02) {
            return;
        }
        i_5554 = 0;;
        'l1: while (i_5554 < 3) {
            X_5555 = (self.f_mod_724_1(((vg(&([20.0, 120.0, 75.0]), i_5554) + (self.g_t_4968.get() * vg(&([3.0, 2.0, 3.8]), i_5554))) + 110.0), 250) - 110.0);;
            x_5556 = 0.max(i64f(m::floor(X_5555)));;
            'l2: while ((x_5556 as f64) < m::min(128.0, (X_5555 + 84.0))) {
                u_5557 = (((x_5556 as f64) - X_5555) / 84.0);;
                h_5558 = ((4.0 * m::min(1.0, (m::min(u_5557, (1.0 - u_5557)) * 5.0))) + (0.8 * m::sin((((x_5556 as f64) * 0.11) + ((i_5554 * 2) as f64)))));;
                y_5559 = 0;;
                'l3: while ((y_5559 as f64) < h_5558) {
                    self.f_q_726_4(x_5556, ((vg(&([47.0, 55.0, 39.0]), i_5554) + (y_5559 as f64)) - (h_5558 * 0.4)), &c_5560, (0.5 * a_5553));
                    y_5559 = y_5559 + 1;
                }
                x_5556 = x_5556 + 1;
            }
            i_5554 = i_5554 + 1;
        }
    }

    fn f_lantern_784(&self) {
        let mut i_5454: i64 = 0;
        let mut m_5455: R<S37> = <R<S37>>::u();
        let mut Kl_5456: R<S38> = <R<S38>>::u();
        let mut i_2_8494: i64 = 0;
        let mut m_3_8496: R<S37> = <R<S37>>::u();
        Kl_5456 = { let t0: Arr<f64> = self.g_P_4966.r().d[9].get(); let t1: Arr<f64> = self.g_P_4966.r().d[10].get(); let t2: Arr<f64> = self.g_K_4967.d[5].get(); let t3: Arr<f64> = self.f_mx_723(&self.f_mx_723(&self.g_P_4966.r().d[10].get(), &self.g_ik_4977.get(), 0.5), &self.g_LAMP_4961, self.g_s_4965.r().d[9].get()); R::new(S38 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) };
        i_5454 = 0;;
        'l1: while (i_5454 < self.g_LAN_4937.len()) {
            m_5455 = self.g_LAN_4937.get(i_5454);;
            self.f_q_726_3(m_5455._0_.get(), m_5455._1_.get(), &Kl_5456.dg(m_5455._2_.get()), f64::NAN);
            i_5454 = i_5454 + 1;
        }
        if (self.g_s_4965.r().d[12].get() > 0.02) {
            self.f_bar_727_2(120, 33, 4, 1, &self.g_snow_4979.get(), self.g_s_4965.r().d[12].get());
            self.f_bar_727_2(119, 36, 6, 1, &self.g_snow_4979.get(), self.g_s_4965.r().d[12].get());
            self.f_bar_727_2(117, 38, 9, 2, &self.g_snow_4979.get(), self.g_s_4965.r().d[12].get());
        }
        if (self.g_sunV_4985.get() > 0.05) {
            i_2_8494 = 0;;
            'l2: while (i_2_8494 < self.g_LAN_4937.len()) {
                m_3_8496 = self.g_LAN_4937.get(i_2_8494);;
                if (((m_3_8496._0_.get() < 121.0) && (m_3_8496._2_.get() == Sym(117))) && ((i_2_8494 == 0) || !same(self.g_LAN_4937.at((i_2_8494 - 1))._1_.get(), m_3_8496._1_.get()))) {
                    self.f_q_726_3(m_3_8496._0_.get(), m_3_8496._1_.get(), &self.g_low_4978.get(), (0.6 * self.g_sunV_4985.get()));
                }
                i_2_8494 = i_2_8494 + 1;
            }
        }
        let _ = self.g_GX_4989.r().push(R::new(S23 { _0_: Cell::new(122.0), _1_: Cell::new(42.0), _2_: Cell::new(17.0), _3_: Cell::new(self.g_FIRE_4960), _4_: Cell::new(((0.62 * self.g_s_4965.r().d[9].get()) * (1.0 - (0.45 * self.g_wd_4972.get())))) }));
    }

    fn f_pine_785(&self) {
        let mut i_5457: i64 = 0;
        let mut j_5458: i64 = 0;
        let mut m_5459: R<S39> = <R<S39>>::u();
        let mut p_5460: R<S40> = <R<S40>>::u();
        let mut X_5461: f64 = f64::NAN;
        let mut Y_5462: f64 = f64::NAN;
        let mut sw_5463: f64 = f64::NAN;
        let mut c_5465: Arr<f64> = <Arr<f64>>::u();
        let mut a_5466: f64 = f64::NAN;
        let mut gu_5467: f64 = f64::NAN;
        let mut i_2_8497: i64 = 0;
        let mut i_3_8498: i64 = 0;
        let mut m_3_8500: R<S39> = <R<S39>>::u();
        let mut m_4_8501: R<S41> = <R<S41>>::u();
        let mut X_2_8503: i64 = 0;
        let mut Y_2_8505: i64 = 0;
        sw_5463 = self.g_s_4965.r().d[16].get();
        a_5466 = self.g_s_4965.r().d[12].get();
        gu_5467 = (0.55 + (0.45 * m::sin((self.g_t_4968.get() * 0.9))));
        i_5457 = 0;;
        'l1: while (i_5457 < self.g_TRUNK_4939.len()) {
            m_5459 = self.g_TRUNK_4939.get(i_5457);;
            self.f_q_726_3(m_5459._0_.get(), m_5459._1_.get(), &self.g_K_4967.dg(m_5459._2_.get()), f64::NAN);
            i_5457 = i_5457 + 1;
        }
        if ((self.g_sunV_4985.get() + self.g_moonV_4986.get()) > 0.05) {
            i_2_8497 = 0;;
            'l2: while (i_2_8497 < self.g_TRUNK_4939.len()) {
                m_3_8500 = self.g_TRUNK_4939.get(i_2_8497);;
                if (((m_3_8500._2_.get() == Sym(177)) && (m_3_8500._1_.get() < 58.0)) && tr((m_3_8500._1_.get() % 5.0))) {
                    self.f_q_726_3(m_3_8500._0_.get(), m_3_8500._1_.get(), &(if (self.g_sunV_4985.get() > 0.05) { self.g_low_4978.get() } else { self.g_K_4967.d[11].get() }), (0.5 * m::max(self.g_sunV_4985.get(), (self.g_moonV_4986.get() * 0.7))));
                }
                i_2_8497 = i_2_8497 + 1;
            }
        }
        i_3_8498 = 0;;
        'l3: while (i_3_8498 < 4) {
            p_5460 = self.g_PADS_4940.getf(vg(&([2.0, 3.0, 1.0, 0.0]), i_3_8498));;
            X_5461 = (p_5460.x_.get() + (((m::sin(((self.g_t_4968.get() * (0.6 + (sw_5463 * 1.1))) + (p_5460.k_.get() * 1.7))) * (0.5 + (1.0 * sw_5463))) + (((sw_5463 * sw_5463) * 1.6) * gu_5467)) * (0.5 + ((p_5460.k_.get() % 3.0) * 0.25))));;
            Y_5462 = ((p_5460.y_.get() + (m::sin(((self.g_t_4968.get() * (0.5 + sw_5463)) + (p_5460.k_.get() * 2.3))) * (0.35 + (0.6 * sw_5463)))) + (0.9 * a_5466));;
            if (p_5460.k_.get() == 1.0) {
                Y_5462 = (Y_5462 + self.g_s_4965.r().d[29].get());;
            }
            X_2_8503 = i64f(m::round(X_5461));;
            Y_2_8505 = i64f(m::round(Y_5462));;
            j_5458 = 0;;
            'l4: while (j_5458 < p_5460.c_.r().len()) {
                m_4_8501 = p_5460.c_.r().get(j_5458);;
                c_5465 = self.g_K_4967.dg(m_4_8501._2_.get());;
                if (((m_4_8501._3_.get() < 2.0) && (a_5466 > 0.02)) && (self.f_hs_722_0((((m_4_8501._0_.get() * 1.7) + p_5460.k_.get()) + (m_4_8501._3_.get() * 3.0))) < ((a_5466 * (if tr(m_4_8501._3_.get()) { 0.75 } else { 1.2 })) * (if (p_5460.k_.get() == 1.0) { self.g_s_4965.r().d[28].get() } else { 1.0 })))) {
                    c_5465 = self.g_snow_4979.get();;
                } else {
                    if (((m_4_8501._3_.get() == 0.0) && (self.g_s_4965.r().d[13].get() > 0.1)) && (self.f_hs_722_0(((m_4_8501._0_.get() * 2.7) + p_5460.k_.get())) < (0.6 * self.g_s_4965.r().d[13].get()))) {
                        c_5465 = self.g_snow_4979.get();;
                    } else {
                        if ((m_4_8501._3_.get() == 0.0) && ((self.g_sunV_4985.get() > 0.05) || (self.g_moonV_4986.get() > 0.05))) {
                            c_5465 = self.f_mx_723(&c_5465, &(if (self.g_sunV_4985.get() > 0.05) { self.g_low_4978.get() } else { self.g_K_4967.d[11].get() }), (0.5 * m::max(self.g_sunV_4985.get(), self.g_moonV_4986.get())));;
                        }
                    }
                }
                self.f_q_726_3(((X_2_8503 as f64) + m_4_8501._0_.get()), ((Y_2_8505 as f64) + m_4_8501._1_.get()), &c_5465, f64::NAN);
                j_5458 = j_5458 + 1;
            }
            i_3_8498 = i_3_8498 + 1;
        }
    }

    fn f_slide_796(&self) {
        let mut a_5540: f64 = f64::NAN;
        let mut u_5541: f64 = f64::NAN;
        let mut i_5542: i64 = 0;
        let mut y_5543: f64 = f64::NAN;
        a_5540 = self.g_s_4965.r().d[12].get();
        if (a_5540 > 0.7) {
            { let t0 = self.g_s_4965.get(); let t1 = t0.d[27].get(); let t2 = (t1 + self.g_dt_4969.get()); t0.d[27].set(t2);  };
            if (self.g_s_4965.r().d[27].get() > 13.0) {
                self.g_s_4965.r().d[27].set(0.0);;
            }
        } else {
            if (self.g_s_4965.r().d[27].get() > 3.0) {
                self.g_s_4965.r().d[27].set(3.001);;
            }
        }
        u_5541 = self.g_s_4965.r().d[27].get();;
        { let t3 = self.g_s_4965.get(); let t4 = (if (u_5541 < 0.4) { (1.0 - u_5541) } else { self.f_clamp_719_1((0.1 + ((u_5541 - 2.0) * 0.12)), 0.1, 1.0) }); t3.d[28].set(t4); };
        if ((a_5540 < 0.7) && (u_5541 > 3.0)) {
            self.g_s_4965.r().d[28].set(m::max(self.g_s_4965.r().d[28].get(), 0.5));;
        }
        self.g_s_4965.r().d[29].set((a_5540 * (if (u_5541 < 0.3) { 1.0 } else { (if (u_5541 < 1.6) { (((-1.3) * m::cos((u_5541 * 5.0))) * (1.6 - u_5541)) } else { self.g_s_4965.r().d[28].get() }) })));;
        if ((u_5541 < 1.3) && (a_5540 > 0.3)) {
            i_5542 = 0;;
            'l1: while (i_5542 < 16) {
                y_5543 = ((30.0 + (40.0 * m::sq(m::max(0.0, (u_5541 - (0.03 * ((i_5542 % 5) as f64))))))) + (self.f_hs_722_1(i_5542) * 3.0));;
                if (y_5543 < 52.0) {
                    self.f_bar_727_4((17.0 + (self.f_hs_722_0(((i_5542 as f64) * 3.1)) * 10.0)), y_5543, (2 + (i_5542 % 2)), (1 + (i_5542 % 2)), &self.g_snow_4979.get(), f64::NAN);
                } else {
                    if (u_5541 < 1.2) {
                        self.f_bar_727_3(((14.0 + ((i_5542 as f64) * 1.1)) - ((u_5541 - 0.7) * 6.0)), 52, 2, 1, &self.g_fo_4980.get(), f64::NAN);
                    }
                }
                i_5542 = i_5542 + 1;
            }
        }
    }

    fn f_blown_795(&self) {
        let mut i_5533: i64 = 0;
        let mut u_5534: f64 = f64::NAN;
        let mut l_5535: i64 = 0;
        let mut x_5536: f64 = f64::NAN;
        let mut y_5537: f64 = f64::NAN;
        let mut a_5538: f64 = f64::NAN;
        let mut i_2_8607: i64 = 0;
        let mut u_3_8609: f64 = f64::NAN;
        let mut l_3_8611: i64 = 0;
        let mut x_3_8613: f64 = f64::NAN;
        let mut y_3_8615: f64 = f64::NAN;
        a_5538 = self.f_sm_721_3(self.g_s_4965.r().d[16].get(), 0.5, 1);
        if (a_5538 < 0.03) {
            return;
        }
        i_5533 = 0;;
        'l1: while (i_5533 < 26) {
            'c1: {
                u_5534 = ((self.g_t_4968.get() * (0.5 + (0.2 * self.f_hs_722_1(i_5533)))) + ((i_5533 as f64) * 0.618));;
                l_5535 = i64f(m::floor(u_5534));;
                u_5534 = (u_5534 - (l_5535 as f64));;
                if (self.f_hs_722_0(((i_5533 as f64) + ((l_5535 as f64) * 1.3))) > a_5538) {
                    break 'c1;
                }
                x_5536 = (((self.f_hs_722_0((((i_5533 as f64) * 1.9) + ((l_5535 as f64) * 2.7))) * 150.0) - 40.0) + (u_5534 * 44.0));;
                y_5537 = ((44.0 + (self.f_hs_722_0((((i_5533 as f64) * 3.3) + (l_5535 as f64))) * 13.0)) - (4.0 * m::sin((u_5534 * 3.141592653589793))));;
                self.f_bar_727_4(x_5536, y_5537, (3 + (i_5533 % 3)), 1, &(if ((i_5533 % 3) != 0) { self.g_fo_4980.get() } else { self.g_fs_4981.get() }), (0.9 * m::min(m::min(1.0, (u_5534 * 6.0)), ((1.0 - u_5534) * 4.0))));
            }
            i_5533 = i_5533 + 1;
        }
        i_2_8607 = 0;;
        'l2: while (i_2_8607 < 12) {
            'c2: {
                u_3_8609 = ((self.g_t_4968.get() * (0.24 + (0.08 * self.f_hs_722_1(i_2_8607)))) + ((i_2_8607 as f64) * 0.618));;
                l_3_8611 = i64f(m::floor(u_3_8609));;
                u_3_8609 = (u_3_8609 - (l_3_8611 as f64));;
                if (self.f_hs_722_0((((i_2_8607 * 2) as f64) + ((l_3_8611 as f64) * 1.3))) > a_5538) {
                    break 'c2;
                }
                x_3_8613 = (14.0 + (u_3_8609 * 122.0));;
                y_3_8615 = (((28.0 + (self.f_hs_722_0((((i_2_8607 as f64) * 3.3) + (l_3_8611 as f64))) * 10.0)) + (7.0 * m::sin(((u_3_8609 * 5.0) + (i_2_8607 as f64))))) + (u_3_8609 * 6.0));;
                self.f_bar_727_4(x_3_8613, y_3_8615, 2, 1, &(if ((i_2_8607 % 2) != 0) { self.g_P_4966.r().d[25].get() } else { self.g_P_4966.r().d[27].get() }), f64::NAN);
            }
            i_2_8607 = i_2_8607 + 1;
        }
    }

    fn f_shade_799(&self, a_5561: f64) {
        let l_g_SV_5057 = self.g_SV_5057.sl();
        let l_g_GMAP_4933 = self.g_GMAP_4933.sl();
        let l_g_SMAP_4935 = self.g_SMAP_4935.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_5562: i64 = 0;
        let mut y_5563: i64 = 0;
        let mut v_5564: f64 = f64::NAN;
        let mut n_5565: i64 = 0;
        let mut k_5566: i64 = 0;
        k_5566 = 0;;
        'l1: while (k_5566 < 2048) {
            { let t0 = k_5566; let t1 = (self.f_sm_721_4(m::sin(((((((k_5566 as f64) / 10.0) - 20.0) - self.g_s_4965.r().d[21].get()) * 6.283185307179586) / 104.0)), (-0.05), 0.22) * a_5561); l_g_SV_5057.set(t0, t1); };
            k_5566 = k_5566 + 1;
        }
        y_5563 = 8;;
        'l2: while (y_5563 < 64) {
            x_5562 = 0;;
            'l3: while (x_5562 < 128) {
                'c3: {
                    n_5565 = ((y_5563 * 128) + x_5562);;
                    if (((y_5563 < 41) && !(l_g_GMAP_4933.geti(n_5565) != 0)) && !(l_g_SMAP_4935.geti(n_5565) != 0)) {
                        break 'c3;
                    }
                    v_5564 = l_g_SV_5057.get(i64f(m::floor(((((300 + (10 * x_5562)) + (8 * (y_5563 - 30))) as f64) + (if (y_5563 < 41) { 60.0 } else { ((18.0 * m::sin(((y_5563 as f64) * 0.7))) + (10.0 * m::sin(((x_5562 as f64) * 0.3)))) })))));;
                    if (v_5564 < 0.01) {
                        break 'c3;
                    }
                    n_5565 = (n_5565 * 3);;
                    { let t2 = n_5565; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * (1.0 - (v_5564 * 1.05))); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (n_5565 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * (1.0 - (v_5564 * 0.95))); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (n_5565 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (1.0 - (v_5564 * 0.7))); l_g_fb_5.set(t8, t10);  };
                }
                x_5562 = x_5562 + 1;
            }
            y_5563 = y_5563 + 1;
        }
    }

    fn f_glo_730_1(&self, cx_5114: f64, cy_5115: f64, r_5116: f64, c_5117: [f64; 3], a_5118: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut g_5119: Ta<f32> = <Ta<f32>>::u();
        let mut n_5120: f64 = f64::NAN;
        let mut x_5121: f64 = f64::NAN;
        let mut y_5122: f64 = f64::NAN;
        let mut d_5123: f64 = f64::NAN;
        let mut i_5124: f64 = f64::NAN;
        let mut cx_2_8296: i64 = 0;
        let mut cy_2_8297: i64 = 0;
        let mut y_3_8299: f64 = f64::NAN;
        let mut x_3_8301: f64 = f64::NAN;
        let mut d_3_8303: f64 = f64::NAN;
        cx_2_8296 = i64f(m::round(cx_5114));;
        cy_2_8297 = i64f(m::round(cy_5115));;
        g_5119 = self.g_GM_4926.get(r_5116);
        n_5120 = ((2.0 * r_5116) + 1.0);
        if (a_5118 <= 0.01) {
            return;
        }
        if !g_5119.clone().some() {
            g_5119 = { let t0 = r_5116; let t1 = Ta::<f32>::new((n_5120 * n_5120)); self.g_GM_4926.set(t0, t1.clone()); t1 };;
            y_5122 = (-r_5116);;
            'l1: while (y_5122 <= r_5116) {
                x_5121 = (-r_5116);;
                'l2: while (x_5121 <= r_5116) {
                    d_5123 = m::max(0.0, (1.0 - (m::sqrt(((x_5121 * x_5121) + (y_5122 * y_5122))) / r_5116)));;
                    g_5119.setf(((((y_5122 + r_5116) * n_5120) + x_5121) + r_5116), ((d_5123 * d_5123) * (1.6 - (0.6 * d_5123))));;
                    x_5121 = x_5121 + 1.0;
                }
                y_5122 = y_5122 + 1.0;
            }
        }
        y_3_8299 = m::max(0.0, ((cy_2_8297 as f64) - r_5116));;
        'l3: while (y_3_8299 <= m::min(((64 - 1) as f64), ((cy_2_8297 as f64) + r_5116))) {
            x_3_8301 = m::max(0.0, ((cx_2_8296 as f64) - r_5116));;
            'l4: while (x_3_8301 <= m::min(((128 - 1) as f64), ((cx_2_8296 as f64) + r_5116))) {
                'c4: {
                    d_3_8303 = (g_5119.getf(((((((y_3_8299 - (cy_2_8297 as f64)) + r_5116) * n_5120) + x_3_8301) - (cx_2_8296 as f64)) + r_5116)) * a_5118);;
                    if !tr(d_3_8303) {
                        break 'c4;
                    }
                    i_5124 = (((y_3_8299 * 128.0) + x_3_8301) * 3.0);;
                    { let t2 = i_5124; let t3 = l_g_fb_5.getif(t2); let t4 = ((t3 as f64) + ((c_5117[0] * d_3_8303) * (1.0 - ((l_g_fb_5.getif(i_5124) as f64) / 255.0)))); l_g_fb_5.setf(t2, t4);  };
                    { let t5 = (i_5124 + 1.0); let t6 = l_g_fb_5.getif(t5); let t7 = ((t6 as f64) + ((c_5117[1] * d_3_8303) * (1.0 - ((l_g_fb_5.getif((i_5124 + 1.0)) as f64) / 255.0)))); l_g_fb_5.setf(t5, t7);  };
                    { let t8 = (i_5124 + 2.0); let t9 = l_g_fb_5.getif(t8); let t10 = ((t9 as f64) + ((c_5117[2] * d_3_8303) * (1.0 - ((l_g_fb_5.getif((i_5124 + 2.0)) as f64) / 255.0)))); l_g_fb_5.setf(t8, t10);  };
                }
                x_3_8301 = x_3_8301 + 1.0;
            }
            y_3_8299 = y_3_8299 + 1.0;
        }
    }

    fn f_live_792(&self, id_5513: Sym, qn_5514: f64) -> bool {
        return ((qn_5514 > 0.01) || (self.g_s_4965.r().LV_.r().dg(id_5513) >= (self.g_s_4965.r().d[30].get() - 1.0)));
    }

    fn f_drops_791_0(&self, id_5507: Sym, i_5508: i64, lap_5509: i64, qn_5510: f64) -> f64 {
        let mut a_5511: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut e_5512: Arr<f64> = <Arr<f64>>::u();
        a_5511 = self.g_s_4965.r().DF_.r().dg(id_5507);
        e_5512 = a_5511.get(i_5508);
        if !e_5512.clone().some() {
            e_5512 = { let t0 = i_5508; let t1 = Arr::<f64>::of(vec![(lap_5509 as f64), ({ let t2 = (self.g_s_4965.r().d[2].get() > 50.0); if t2 { (self.f_hs_722_0((((i_5508 as f64) * 5.3) + 2.0)) < qn_5510) } else { t2 } } as i64 as f64)]); a_5511.set(t0, t1.clone()); t1 };;
        } else {
            if (e_5512.get(0) != (lap_5509 as f64)) {
                e_5512.set(0, (lap_5509 as f64));;
                {  let t3 = ((self.f_hs_722_0(((((i_5508 as f64) * 5.3) + 2.0) + ((lap_5509 as f64) * 0.7))) < qn_5510) as i64 as f64); e_5512.set(1, t3); };
            }
        }
        if tr(e_5512.get(1)) {
            self.g_s_4965.r().LV_.r().ds(id_5507, self.g_s_4965.r().d[30].get());;
        }
        return e_5512.get(1);
    }

    fn f_fallHail_793(&self, pale_5515: &Arr<f64>) {
        let l_g_SHORE_4949 = self.g_SHORE_4949.sl();
        let mut i_5516: i64 = 0;
        let mut u_5517: f64 = f64::NAN;
        let mut l_5518: i64 = 0;
        let mut x_5519: f64 = f64::NAN;
        let mut y_5520: f64 = f64::NAN;
        let mut v_5521: f64 = f64::NAN;
        let mut a_5522: f64 = f64::NAN;
        let mut j_5523: f64 = f64::NAN;
        let mut u_2_8564: f64 = f64::NAN;
        let mut a_2_8570: f64 = f64::NAN;
        i_5516 = 0;;
        'l1: while (i_5516 < 64) {
            'c1: {
                u_5517 = ((self.g_t_4968.get() * (0.95 + (((i_5516 % 5) as f64) * 0.06))) + (((i_5516 as f64) * 0.618034) % 1.0));;
                l_5518 = i64f(m::floor(u_5517));;
                if !tr(self.f_drops_791_0(Sym(180), i_5516, l_5518, self.g_r_4971.r().get(7))) {
                    break 'c1;
                }
                u_5517 = (u_5517 - (l_5518 as f64));;
                x_5519 = ((self.f_hs_722_0((((i_5516 as f64) * 1.9) + ((l_5518 as f64) * 3.7))) * 134.0) - 6.0);;
                y_5520 = (if (x_5519 > 111.0) { 51.0 } else { (if (((i_5516 % 3) == 0) && (x_5519 > 50.0)) { ((if (((x_5519 > 54.0) && (x_5519 < 112.0)) && ((i_5516 % 2) != 0)) { 22 } else { 9 }) as f64) } else { (43.0 + (self.f_hs_722_0((((i_5516 as f64) * 2.3) + (l_5518 as f64))) * 19.0)) }) });;
                v_5521 = 0.62;;
                if (u_5517 < v_5521) {
                    a_5522 = (-4.0 + (((y_5520 + 3.0) * u_5517) / v_5521));;
                    j_5523 = (x_5519 + ((5.0 * u_5517) / v_5521));;
                } else {
                    if (((y_5520 > 42.0) && (y_5520 < (l_g_SHORE_4949.get(self.f_clamp_719_2(i64f(m::floor((x_5519 + 5.0))), 0, 127)) + self.g_s_4965.r().d[18].get()))) && (x_5519 < 111.0)) {
                        a_2_8570 = ((u_5517 - v_5521) / 0.38);;
                        self.f_bar_727_5(((x_5519 + 4.0) - (a_2_8570 * 2.0)), y_5520, (3.0 + (a_2_8570 * 4.0)), 1, &self.g_fo_4980.get(), (1.0 - a_2_8570));
                        if (a_2_8570 < 0.4) {
                            self.f_bar_727_4((x_5519 + 5.0), (y_5520 - 2.0), 1, 2, &self.g_fo_4980.get(), f64::NAN);
                        }
                        break 'c1;
                    } else {
                        u_2_8564 = ((u_5517 - v_5521) / (1.0 - v_5521));;
                        a_5522 = ((y_5520 - 1.0) - (((((7 * 4) as f64) * u_2_8564) * (1.0 - u_2_8564)) * (0.6 + (0.6 * self.f_hs_722_1(i_5516)))));;
                        j_5523 = ((x_5519 + 5.0) + (((self.f_hs_722_1(((i_5516 * 3) + l_5518)) - 0.4) * 9.0) * u_2_8564));;
                    }
                }
                self.f_bar_727_4(j_5523, a_5522, 2, 2, &pale_5515, f64::NAN);
            }
            i_5516 = i_5516 + 1;
        }
    }

    fn f_fall_794(&self) {
        let mut pale_5524: Arr<f64> = <Arr<f64>>::u();
        let mut dk_5525: Arr<f64> = <Arr<f64>>::u();
        let mut i_5526: i64 = 0;
        let mut j_5527: i64 = 0;
        let mut u_5528: f64 = f64::NAN;
        let mut l_5529: i64 = 0;
        let mut x_5530: i64 = 0;
        let mut y_5531: i64 = 0;
        let mut v_5532: i64 = 0;
        let mut i_3_8574: i64 = 0;
        let mut i_4_8575: i64 = 0;
        let mut i_5_8576: i64 = 0;
        let mut i_6_8577: i64 = 0;
        let mut v_3_8579: i64 = 0;
        let mut v_4_8580: i64 = 0;
        let mut v_5_8581: i64 = 0;
        let mut v_6_8582: i64 = 0;
        let mut u_3_8584: f64 = f64::NAN;
        let mut u_4_8585: f64 = f64::NAN;
        let mut u_5_8586: f64 = f64::NAN;
        let mut u_6_8587: f64 = f64::NAN;
        let mut l_3_8589: i64 = 0;
        let mut l_4_8590: i64 = 0;
        let mut l_5_8591: i64 = 0;
        let mut l_6_8592: i64 = 0;
        let mut y_3_8594: i64 = 0;
        let mut y_4_8595: i64 = 0;
        let mut y_5_8596: i64 = 0;
        let mut y_6_8597: f64 = f64::NAN;
        let mut x_3_8599: i64 = 0;
        let mut x_4_8600: i64 = 0;
        let mut x_5_8601: i64 = 0;
        let mut x_6_8602: f64 = f64::NAN;
        let mut j_3_8604: i64 = 0;
        let mut j_4_8605: i64 = 0;
        let mut j_5_8606: i64 = 0;
        pale_5524 = self.f_mx_723(&self.g_snow_4979.get(), &self.g_WHITE_4962, (0.4 * self.g_wd_4972.get()));
        dk_5525 = self.f_mx_723(&self.g_ik_4977.get(), &self.g_P_4966.r().d[14].get(), 0.4);
        if self.f_live_792(Sym(133), self.g_r_4971.r().get(5)) {
            i_5526 = 0;;
            'l1: while (i_5526 < 74) {
                'c1: {
                    v_5532 = (if ((i_5526 % 2) != 0) { 70 } else { 58 });;
                    u_5528 = (((self.g_t_4968.get() * (v_5532 as f64)) / 86.0) + (((i_5526 as f64) * 0.618034) % 1.0));;
                    l_5529 = i64f(m::floor(u_5528));;
                    if !tr(self.f_drops_791_0(Sym(133), i_5526, l_5529, self.g_r_4971.r().get(5))) {
                        break 'c1;
                    }
                    y_5531 = (i64f(m::floor(((u_5528 - (l_5529 as f64)) * 86.0))) - 14);;
                    x_5530 = i64f(m::floor((((self.f_hs_722_0((((i_5526 as f64) * 1.9) + ((l_5529 as f64) * 3.7))) * 150.0) - 22.0) + (((y_5531 + 14) as f64) * 0.26))));;
                    if (y_5531 > (60 - ((i_5526 * 7) % 16))) {
                        break 'c1;
                    }
                    j_5527 = 0;;
                    'l2: while (j_5527 < 9) {
                        self.f_q_726_0((x_5530 + i64f(m::floor(((j_5527 as f64) * 0.26)))), (y_5531 + j_5527), &(if ((i_5526 % 2) != 0) { pale_5524.clone() } else { dk_5525.clone() }), (if ((i_5526 % 2) != 0) { 0.6 } else { 0.45 }));
                        j_5527 = j_5527 + 1;
                    }
                }
                i_5526 = i_5526 + 1;
            }
        }
        if self.f_live_792(Sym(178), self.g_r_4971.r().get(6)) {
            i_3_8574 = 0;;
            'l3: while (i_3_8574 < 112) {
                'c3: {
                    v_3_8579 = (if ((i_3_8574 % 3) != 0) { 104 } else { 84 });;
                    u_3_8584 = (((self.g_t_4968.get() * (v_3_8579 as f64)) / 90.0) + (((i_3_8574 as f64) * 0.618034) % 1.0));;
                    l_3_8589 = i64f(m::floor(u_3_8584));;
                    if !tr(self.f_drops_791_0(Sym(178), i_3_8574, l_3_8589, self.g_r_4971.r().get(6))) {
                        break 'c3;
                    }
                    y_3_8594 = (i64f(m::floor(((u_3_8584 - (l_3_8589 as f64)) * 90.0))) - 14);;
                    x_3_8599 = i64f(m::floor((self.f_hs_722_0((((i_3_8574 as f64) * 1.9) + ((l_3_8589 as f64) * 3.7))) * 128.0)));;
                    j_3_8604 = 0;;
                    'l4: while (j_3_8604 < (if ((i_3_8574 % 3) != 0) { 12 } else { 8 })) {
                        if ((y_3_8594 + j_3_8604) < (62 - ((i_3_8574 * 5) % 17))) {
                            self.f_q_726_0(x_3_8599, (y_3_8594 + j_3_8604), &(if ((i_3_8574 % 3) != 0) { pale_5524.clone() } else { dk_5525.clone() }), (if ((i_3_8574 % 3) != 0) { 0.5 } else { 0.3 }));
                        }
                        j_3_8604 = j_3_8604 + 1;
                    }
                }
                i_3_8574 = i_3_8574 + 1;
            }
        }
        if self.f_live_792(Sym(179), self.g_r_4971.r().get(11)) {
            i_4_8575 = 0;;
            'l5: while (i_4_8575 < 84) {
                'c5: {
                    v_4_8580 = (if ((i_4_8575 % 3) != 0) { 92 } else { 76 });;
                    u_4_8585 = (((self.g_t_4968.get() * (v_4_8580 as f64)) / 88.0) + (((i_4_8575 as f64) * 0.618034) % 1.0));;
                    l_4_8590 = i64f(m::floor(u_4_8585));;
                    if !tr(self.f_drops_791_0(Sym(179), i_4_8575, l_4_8590, self.g_r_4971.r().get(11))) {
                        break 'c5;
                    }
                    y_4_8595 = (i64f(m::floor(((u_4_8585 - (l_4_8590 as f64)) * 88.0))) - 14);;
                    x_4_8600 = i64f(m::floor((((self.f_hs_722_0((((i_4_8575 as f64) * 1.9) + ((l_4_8590 as f64) * 3.7))) * 210.0) - 82.0) + ((y_4_8595 + 14) as f64))));;
                    if (y_4_8595 > (60 - ((i_4_8575 * 7) % 16))) {
                        break 'c5;
                    }
                    j_4_8605 = 0;;
                    'l6: while (j_4_8605 < 8) {
                        self.f_q_726_0((x_4_8600 + j_4_8605), (y_4_8595 + j_4_8605), &(if ((i_4_8575 % 3) != 0) { pale_5524.clone() } else { dk_5525.clone() }), (if ((i_4_8575 % 3) != 0) { 0.5 } else { 0.38 }));
                        j_4_8605 = j_4_8605 + 1;
                    }
                }
                i_4_8575 = i_4_8575 + 1;
            }
        }
        if self.f_live_792(Sym(180), self.g_r_4971.r().get(7)) {
            self.f_fallHail_793(&pale_5524);
        }
        if self.f_live_792(Sym(181), self.g_r_4971.r().get(8)) {
            i_5_8576 = 0;;
            'l7: while (i_5_8576 < 70) {
                'c7: {
                    v_5_8581 = (if ((i_5_8576 % 2) != 0) { 40 } else { 54 });;
                    u_5_8586 = (((self.g_t_4968.get() * (v_5_8581 as f64)) / 84.0) + (((i_5_8576 as f64) * 0.618034) % 1.0));;
                    l_5_8591 = i64f(m::floor(u_5_8586));;
                    if !tr(self.f_drops_791_0(Sym(181), i_5_8576, l_5_8591, self.g_r_4971.r().get(8))) {
                        break 'c7;
                    }
                    y_5_8596 = (i64f(m::floor(((u_5_8586 - (l_5_8591 as f64)) * 84.0))) - 10);;
                    x_5_8601 = i64f(m::floor((((self.f_hs_722_0((((i_5_8576 as f64) * 1.9) + ((l_5_8591 as f64) * 3.7))) * 160.0) - 32.0) + (((y_5_8596 + 10) as f64) * 0.4))));;
                    if (y_5_8596 > (60 - ((i_5_8576 * 7) % 16))) {
                        break 'c7;
                    }
                    if ((i_5_8576 % 2) != 0) {
                        self.f_q_726_0(x_5_8601, y_5_8596, &pale_5524, 0.9);
                        self.f_q_726_0((x_5_8601 + 1), y_5_8596, &pale_5524, 0.9);
                        self.f_q_726_0((x_5_8601 + 1), (y_5_8596 + 1), &pale_5524, 0.7);
                    } else {
                        j_5_8606 = 0;;
                        'l8: while (j_5_8606 < 4) {
                            self.f_q_726_0((x_5_8601 + i64f(m::floor(((j_5_8606 as f64) * 0.5)))), (y_5_8596 + j_5_8606), &pale_5524, 0.55);
                            j_5_8606 = j_5_8606 + 1;
                        }
                    }
                }
                i_5_8576 = i_5_8576 + 1;
            }
        }
        if self.f_live_792(Sym(135), self.g_r_4971.r().get(9)) {
            i_6_8577 = 0;;
            'l9: while (i_6_8577 < 76) {
                'c9: {
                    v_6_8582 = (7 + (i_6_8577 % 6));;
                    u_6_8587 = (((self.g_t_4968.get() * (v_6_8582 as f64)) / 74.0) + (((i_6_8577 as f64) * 0.7549) % 1.0));;
                    l_6_8592 = i64f(m::floor(u_6_8587));;
                    if !tr(self.f_drops_791_0(Sym(135), i_6_8577, l_6_8592, self.g_r_4971.r().get(9))) {
                        break 'c9;
                    }
                    y_6_8597 = (((u_6_8587 - (l_6_8592 as f64)) * 74.0) - 4.0);;
                    x_6_8602 = ((((self.f_hs_722_0((((i_6_8577 as f64) * 1.9) + ((l_6_8592 as f64) * 3.7))) * 134.0) - 6.0) + (m::sin(((self.g_t_4968.get() * 0.7) + (i_6_8577 as f64))) * 2.4)) + (y_6_8597 * 0.06));;
                    if (y_6_8597 > ((61 - ((i_6_8577 * 7) % 16)) as f64)) {
                        break 'c9;
                    }
                    if ((i_6_8577 % 5) < 2) {
                        self.f_bar_727_4(x_6_8602, y_6_8597, 2, 2, &pale_5524, f64::NAN);
                    } else {
                        self.f_q_726_3(x_6_8602, y_6_8597, &pale_5524, 0.95);
                    }
                }
                i_6_8577 = i_6_8577 + 1;
            }
        }
    }

    fn f_anon_806(&self, c_5588: &R<S9>, o_5589: &R<S0>) {
        let l_g_WL_4952 = self.g_WL_4952.sl();
        let mut k_5590: R<S12> = <R<S12>>::u();
        let mut i_5591: i64 = 0;
        let mut a_5592: f64 = f64::NAN;
        let mut h_5593: Ta<f64> = <Ta<f64>>::u();
        let mut x_5594: i64 = 0;
        let mut u_5595: f64 = f64::NAN;
        let mut i_2_8639: i64 = 0;
        let mut i_3_8640: i64 = 0;
        k_5590 = self.f_wk_88(&c_5588, &o_5589);
        self.g_pg_4976.set(self.g_PGS_5061.dg(o_5589.page_.get()));;
        self.g_s_4965.set(c_5588.st_.r().tori2_.get());;
        self.g_dt_4969.set(k_5590.dt_.get());;
        if (self.g_pg_4976.get().is_nan()) {
            self.g_pg_4976.set(((if (o_5589.wx_.get() == Sym(134)) { 11 } else { (if (o_5589.wx_.get() == Sym(133)) { 5 } else { (if (o_5589.wx_.get() == Sym(135)) { 9 } else { (if (o_5589.wind_.get() >= ((if (self.g_s_4965.get().some() && (self.g_s_4965.r().d[0].get() == 2.0)) { 16 } else { 20 }) as f64)) { 2 } else { (if (o_5589.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) as f64));;
        }
        self.g_T3_4975.set(((if (o_5589.tod_.get() == Sym(132)) { 2 } else { (if (o_5589.tod_.get() == Sym(131)) { 1 } else { 0 }) }) as f64));;
        if !self.g_s_4965.get().some() {
            self.f_setup_801(&c_5588);
        }
        { let t0 = self.g_s_4965.get(); let t1 = t0.d[3].get(); let t2 = (t1 + self.g_dt_4969.get()); t0.d[3].set(t2);  };
        { let t3 = self.g_s_4965.get(); let t4 = t3.d[30].get(); let n_ = t4 + 1.0; t3.d[30].set(n_);  };
        self.g_t_4968.set(self.g_s_4965.r().d[3].get());;
        if !same(self.g_s_4965.r().d[0].get(), self.g_pg_4976.get()) {
            self.g_s_4965.r().d[5].set(((if ((self.g_pg_4976.get() < 2.0) && (((self.g_s_4965.r().d[0].get() >= 5.0) && (self.g_s_4965.r().d[0].get() <= 8.0)) || tr(self.g_s_4965.r().d[5].get()))) { 1 } else { 0 }) as f64));;
            self.g_s_4965.r().d[2].set(1e-9);;
            if ((self.g_s_4965.r().d[0].get() > 1.0) || (self.g_pg_4976.get() > 1.0)) {
                self.g_s_4965.r().d[4].set(1e-9);;
            }
        }
        { let t5 = self.g_s_4965.get(); let t6 = t5.d[2].get(); let t7 = (t6 + self.g_dt_4969.get()); t5.d[2].set(t7);  };
        { let t8 = self.g_s_4965.get(); let t9 = t8.d[4].get(); let t10 = (t9 + self.g_dt_4969.get()); t8.d[4].set(t10);  };
        self.g_s_4965.r().d[0].set(self.g_pg_4976.get());;
        self.g_s_4965.r().d[1].set(self.g_T3_4975.get());;
        i_5591 = 0;;
        'l1: while (i_5591 < 12) {
            { let t11 = (self.g_s_4965.r().v_.get()); let t12 = i_5591; let t13 = t11.get(t12); let t14 = (t13 + ((((if ((i_5591 as f64) == self.g_pg_4976.get()) { 1 } else { 0 }) as f64) - self.g_s_4965.r().v_.r().get(i_5591)) * (1.0 - m::exp(((-self.g_dt_4969.get()) * 0.27))))); t11.set(t12, t14);  };
            { let t15 = (self.g_s_4965.r().mv_.get()); let t16 = i_5591; let t17 = self.f_clamp_719_0((self.g_s_4965.r().mv_.r().get(i_5591) + ((if ((i_5591 as f64) == self.g_pg_4976.get()) { self.g_dt_4969.get() } else { (-self.g_dt_4969.get()) }) / 9.0)), 0, 1); t15.set(t16, t17); };
            { let t18 = (self.g_s_4965.r().r_.get()); let t19 = i_5591; let t20 = self.f_clamp_719_0((self.g_s_4965.r().r_.r().get(i_5591) + (if ((i_5591 as f64) == self.g_pg_4976.get()) { (if (self.g_s_4965.r().d[2].get() > 3.0) { (self.g_dt_4969.get() / 8.0) } else { 0.0 }) } else { ((-self.g_dt_4969.get()) / 8.0) })), 0, 1); t18.set(t19, t20); };
            i_5591 = i_5591 + 1;
        }
        self.g_w_4970.set(self.f_share_750(&self.g_s_4965.r().v_.get()));;
        self.g_r_4971.set(self.g_s_4965.r().r_.get());;
        i_2_8639 = 0;;
        'l2: while (i_2_8639 < 3) {
            { let t21 = (self.g_s_4965.r().hv_.get()); let t22 = i_2_8639; let t23 = self.f_clamp_719_0((self.g_s_4965.r().hv_.r().get(i_2_8639) + ((if ((i_2_8639 as f64) == self.g_T3_4975.get()) { self.g_dt_4969.get() } else { (-self.g_dt_4969.get()) }) / 10.0)), 0, 1); t21.set(t22, t23); };
            i_2_8639 = i_2_8639 + 1;
        }
        h_5593 = self.f_share_750(&self.g_s_4965.r().hv_.get());;
        self.g_wd_4972.set(h_5593.get(0));;
        self.g_wu_4973.set(h_5593.get(1));;
        self.g_wn_4974.set(h_5593.get(2));;
        self.f_mixing_802(&h_5593);
        self.g_ik_4977.set(self.g_P_4966.r().d[0].get());;
        self.g_low_4978.set(self.g_P_4966.r().d[1].get());;
        self.g_snow_4979.set(self.g_P_4966.r().d[2].get());;
        self.g_fo_4980.set(self.g_P_4966.r().d[3].get());;
        self.g_fs_4981.set(self.g_P_4966.r().d[4].get());;
        self.g_GX_4989.set(Arr::<R<S23>>::of(vec![]));;
        self.g_sunV_4985.set((self.g_wu_4973.get() * self.f_by_748(&Arr::<f64>::of(vec![1.0, 0.95, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        self.g_moonV_4986.set((self.g_wn_4974.get() * self.f_by_748(&Arr::<f64>::of(vec![1.0, 0.9, 0.95, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]))));;
        self.f_ease_803();
        self.f_palette_775();
        self.g_yW_4988.set(i64f(m::round((49.0 - self.g_s_4965.r().d[18].get()))));;
        u_5595 = self.f_lift_772(87, 49.5);;
        x_5594 = 0;;
        'l3: while (x_5594 < 128) {
            l_g_WL_4952.seti(x_5594, (i64f(m::round((((49.2 - self.g_s_4965.r().d[18].get()) - (u_5595 * 0.8)) + (0.5 * m::sin((((x_5594 as f64) * 0.3) + (self.g_t_4968.get() * 1.1))))))) + (if ((x_5594 < 63) || (x_5594 > 111)) { (-1) } else { 0 })));;
            x_5594 = x_5594 + 1;
        }
        self.g_bg_4982.set(self.f_rows_731(&Arr::<R<S28>>::of(vec![R::new(S28 { _0_: Cell::new(0.0), _1_: JC::new(self.g_P_4966.r().d[14].get()) }), R::new(S28 { _0_: Cell::new(13.0), _1_: JC::new(self.g_P_4966.r().d[15].get()) }), R::new(S28 { _0_: Cell::new(27.0), _1_: JC::new(self.g_P_4966.r().d[16].get()) }), R::new(S28 { _0_: Cell::new(40.0), _1_: JC::new(self.g_P_4966.r().d[17].get()) })])));;
        self.g_sea_4983.set(self.f_rows_731(&Arr::<R<S28>>::of(vec![R::new(S28 { _0_: Cell::new(41.0), _1_: JC::new(self.g_P_4966.r().d[18].get()) }), R::new(S28 { _0_: Cell::new(49.0), _1_: JC::new(self.g_P_4966.r().d[19].get()) }), R::new(S28 { _0_: Cell::new(61.0), _1_: JC::new(self.g_P_4966.r().d[20].get()) })])));;
        self.f_tones_766();
        self.f_skyFill_753();
        self.f_heavens_760();
        self.f_land_764();
        self.f_surface_767();
        self.f_road_769();
        self.f_mirror_768();
        self.f_skin_790();
        self.f_walls_771_0(41, 48, f64::NAN);
        self.f_shrine_779();
        self.f_walls_771_1(48, 49.6, f64::NAN);
        self.f_gate_776();
        self.f_rope_777();
        self.f_onGate_789();
        self.f_collars_778();
        self.f_bursts_774();
        self.f_heron_786();
        self.f_fog_797();
        self.f_walls_771_2(49.6, 53, f64::NAN);
        self.f_lanterns_788();
        self.f_walls_771_0(53, 64, f64::NAN);
        self.f_beach_781();
        self.f_boat_780();
        self.f_steps_782();
        self.f_flood_783();
        self.f_wisps_798();
        self.f_lantern_784();
        self.f_pine_785();
        self.f_slide_796();
        self.f_blown_795();
        a_5592 = (self.g_w_4970.r().get(1) * (((0.4 * self.g_wd_4972.get()) + (0.36 * self.g_wn_4974.get())) + (0.3 * self.g_wu_4973.get())));;
        if (a_5592 > 0.02) {
            self.f_shade_799(a_5592);
        }
        i_3_8640 = 0;;
        'l4: while (i_3_8640 < self.g_GX_4989.r().len()) {
            self.f_glo_730_1(self.g_GX_4989.r().at(i_3_8640)._0_.get(), self.g_GX_4989.r().at(i_3_8640)._1_.get(), self.g_GX_4989.r().at(i_3_8640)._2_.get(), self.g_GX_4989.r().at(i_3_8640)._3_.get(), self.g_GX_4989.r().at(i_3_8640)._4_.get());
            i_3_8640 = i_3_8640 + 1;
        }
        self.f_fall_794();
    }

    fn f___frame_918(&self, op_6515: f64, t_6516: f64, dt_6517: f64, tod_6518: Sym, wx_6519: Sym, wind_6520: f64, page_6521: Sym, haze_6522: f64, lights_6523: bool, k_6524: f64, tt_6525: f64, p_6526: f64) {
        let mut o_6527: R<S0> = <R<S0>>::u();
        let mut a_6528: R<S1> = <R<S1>>::u();
        let mut q_6529: R<S2> = <R<S2>>::u();
        let mut q_2_9140: R<S2> = <R<S2>>::u();
        let mut q_4_9142: R<S2> = <R<S2>>::u();
        let mut a_2_9143: R<S1> = <R<S1>>::u();
        let mut a_3_9144: R<S1> = <R<S1>>::u();
        let mut a_4_9145: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_917();
        }
        if (op_6515 == 9.0) {
            self.f_anon_611();
            self.g___c_312.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), tori2_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6527 = R::new(S0 { tod_: Cell::new(tod_6518), wx_: Cell::new(wx_6519), wind_: Cell::new(wind_6520), haze_: Cell::new(haze_6522), lights_: Cell::new(lights_6523), future_: Cell::new(wx_6519), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6521) });
        self.g___c_312.t_.set(t_6516);;
        self.g___c_312.dt_.set(dt_6517);;
        if (op_6515 == 1.0) {
            q_6529 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
            a_6528 = R::new(S1 { d_: JC::new(self.g___evd_316.getf(k_6524)), t0_: Cell::new(t_6516), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6525), skip_: Cell::new(false) });;
            self.g___c_312.st_.r().ev_.r().act_.set(a_6528.clone());;
            if (a_6528.d_.r().start_.get()).some() {
                self.call3((a_6528.d_.r().start_.get()), &a_6528.clone(), &q_6529.clone(), &self.g___c_312.clone());
            }
            self.g___skip_314.set(a_6528.skip_.get());;
            self.g___dur_315.set(a_6528.dur_.get());;
            if a_6528.skip_.get() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6515 == 2.0) {
            a_2_9143 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_2_9143.clone().some() {
                a_2_9143.tt_.set(tt_6525);;
                a_2_9143.p_.set(p_6526);;
                if (a_2_9143.d_.r().draw_.get()).some() {
                    q_2_9140 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call4((a_2_9143.d_.r().draw_.get()), &a_2_9143.clone(), &q_2_9140.clone(), &self.g___c_312.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6515 == 3.0) {
            a_3_9144 = self.g___c_312.st_.r().ev_.r().act_.get();;
            if a_3_9144.clone().some() {
                self.g___c_312.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9144.d_.r().end_.get()).some() {
                    q_4_9142 = self.f_evCtx_154(&o_6527, &self.g___c_312);;
                    self.call5((a_3_9144.d_.r().end_.get()), &a_3_9144.clone(), &q_4_9142.clone(), &self.g___c_312.clone());
                }
            }
            return;
        }
        a_4_9145 = self.g___c_312.st_.r().ev_.r().act_.get();;
        if a_4_9145.clone().some() {
            a_4_9145.tt_.set(tt_6525);;
            a_4_9145.p_.set(p_6526);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_806(&self.g___c_312, &o_6527);
        self.f_noClip_19();
    }

    fn f_anon_746(&self) {
        let l_g_BEND_4950 = self.g_BEND_4950.sl();
        let l_g_PH_4947 = self.g_PH_4947.sl();
        let l_g_AM_4948 = self.g_AM_4948.sl();
        self.g_y_5142.set(41);;
        'l1: while (self.g_y_5142.get() < 64) {
            self.g_x_5141.set(0);;
            'l2: while (self.g_x_5141.get() < 128) {
                self.g_i_5143.set(((self.g_y_5142.get() * 128) + self.g_x_5141.get()));;
                { let t0 = self.g_i_5143.get(); let t1 = ((self.f_cyc_735_1(((self.g_y_5142.get() as f64) + 0.5)) + l_g_BEND_4950.get(self.g_x_5141.get())) + 40.0); l_g_PH_4947.set(t0, t1); };
                self.g_v_5145.set((0.5 + ((0.5 * m::sin((((self.g_x_5141.get() as f64) * (0.5 - (((self.g_y_5142.get() - 41) as f64) * 0.013))) + ((i64f(m::floor(((self.g_y_5142.get() as f64) / 2.0))) as f64) * 2.7)))) * m::sin((((self.g_x_5141.get() as f64) * 0.11) + ((self.g_y_5142.get() as f64) * 1.3))))));;
                l_g_AM_4948.set(self.g_i_5143.get(), (0.35 + (0.75 * self.g_v_5145.get())));;
                self.g_x_5141.set(self.g_x_5141.get() + 1);
            }
            self.g_y_5142.set(self.g_y_5142.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            746 => { self.f_anon_746(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_747(&self) {
        let l_g_NZ_4951 = self.g_NZ_4951.sl();
        self.g_i_5143.set(0);;
        'l1: while (self.g_i_5143.get() < 8192) {
            { let t0 = self.g_i_5143.get(); let t1 = self.f_hs_722_0(((self.g_i_5143.get() as f64) * 1.37)); l_g_NZ_4951.set(t0, t1); };
            self.g_i_5143.set(self.g_i_5143.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            747 => { self.f_anon_747(); },
            _ => undef_fn(f_),
        }
    }

    fn f_hs_831(&self, n_5906: f64) -> f64 {
        let mut n_2_8726: f64 = f64::NAN;
        n_2_8726 = (m::sin(((n_5906 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8726 - (i64f(m::floor(n_2_8726)) as f64));
    }

    fn f_h_853(&self, a_6062: i64, b_6063: i64, p_6055: i64, s_6056: i64) -> f64 {
        return self.f_hs_831((((((((a_6062 as f64) % (p_6055 as f64)) + (p_6055 as f64)) % (p_6055 as f64)) * 7.13) + ((b_6063 as f64) * 57.7)) + (s_6056 as f64)));
    }

    fn f_lerp_829(&self, a_5899: f64, b_5900: f64, t_5901: f64) -> f64 {
        return (a_5899 + ((b_5900 - a_5899) * t_5901));
    }

    fn f_n2_852(&self, x_6053: f64, y_6054: f64, p_6055: i64, s_6056: i64) -> f64 {
        let mut i_6057: i64 = 0;
        let mut j_6058: i64 = 0;
        let mut f_6059: f64 = f64::NAN;
        let mut g_6060: f64 = f64::NAN;
        let mut f_2_8790: f64 = f64::NAN;
        let mut g_2_8791: f64 = f64::NAN;
        i_6057 = i64f(m::floor(x_6053));
        j_6058 = i64f(m::floor(y_6054));
        f_6059 = (x_6053 - (i_6057 as f64));
        g_6060 = (y_6054 - (j_6058 as f64));
        f_2_8790 = ((f_6059 * f_6059) * (3.0 - (2.0 * f_6059)));;
        g_2_8791 = ((g_6060 * g_6060) * (3.0 - (2.0 * g_6060)));;
        return self.f_lerp_829(self.f_lerp_829(self.f_h_853(i_6057, j_6058, p_6055, s_6056), self.f_h_853((i_6057 + 1), j_6058, p_6055, s_6056), f_2_8790), self.f_lerp_829(self.f_h_853(i_6057, (j_6058 + 1), p_6055, s_6056), self.f_h_853((i_6057 + 1), (j_6058 + 1), p_6055, s_6056), f_2_8790), g_2_8791);
    }

    fn f_fp_839(&self, R_5958: &Ta<u8>, p_5959: &Arr<[f64; 2]>, id_5960: i64, only_5961: f64) {
        let mut y_5962: i64 = 0;
        let mut i_5963: i64 = 0;
        let mut j_5964: i64 = 0;
        let mut n_5965: i64 = 0;
        let mut xs_5966: Arr<f64> = <Arr<f64>>::u();
        let mut a_5967: [f64; 2] = <[f64; 2]>::u();
        let mut b_5968: [f64; 2] = <[f64; 2]>::u();
        let mut x_5969: i64 = 0;
        let mut y0_5970: f64 = f64::NAN;
        let mut y1_5971: f64 = f64::NAN;
        let mut i_2_8751: i64 = 0;
        let mut i_3_8752: i64 = 0;
        let mut b_3_8757: i64 = 0;
        n_5965 = p_5959.len();
        y0_5970 = 1000000000.0;
        y1_5971 = -1000000000.0;
        i_5963 = 0;;
        'l1: while (i_5963 < n_5965) {
            y0_5970 = m::min(y0_5970, p_5959.at(i_5963)[1]);;
            y1_5971 = m::max(y1_5971, p_5959.at(i_5963)[1]);;
            i_5963 = i_5963 + 1;
        }
        y_5962 = 0.max(i64f(m::floor(y0_5970)));;
        'l2: while (y_5962 < 64.min(i64f(m::ceil(y1_5971)))) {
            xs_5966 = Arr::<f64>::of(vec![]);;
            i_2_8751 = 0;; j_5964 = (n_5965 - 1);;
            'l3: while (i_2_8751 < n_5965) {
                a_5967 = p_5959.get(i_2_8751);;
                b_5968 = p_5959.get(j_5964);;
                if ((a_5967[1] > ((y_5962 as f64) + 0.5)) != (b_5968[1] > ((y_5962 as f64) + 0.5))) {
                    let _ = xs_5966.push((a_5967[0] + (((((y_5962 as f64) + 0.5) - a_5967[1]) * (b_5968[0] - a_5967[0])) / (b_5968[1] - a_5967[1]))));
                }
                j_5964 = { let o_ = i_2_8751; i_2_8751 = o_ + 1; o_ };;
            }
            if (xs_5966.len() > 2) {
                let _ = xs_5966.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut m_5972: f64 = b0_; let mut q_5973: f64 = b1_;         return (m_5972 - q_5973);
 });
            } else {
                if (xs_5966.get(0) > xs_5966.get(1)) {
                    let _ = xs_5966.reverse();
                }
            }
            i_3_8752 = 0;;
            'l4: while ((i_3_8752 + 1) < xs_5966.len()) {
                x_5969 = 0.max(i64f(m::round(xs_5966.get(i_3_8752))));; b_3_8757 = 128.min(i64f(m::round(xs_5966.get((i_3_8752 + 1)))));;
                'l5: while (x_5969 < b_3_8757) {
                    if (only_5961.is_nan() || ((R_5958.geti(((y_5962 * 128) + x_5969)) as f64) == only_5961)) {
                        R_5958.seti(((y_5962 * 128) + x_5969), id_5960);;
                    }
                    x_5969 = x_5969 + 1;
                }
                i_3_8752 = (i_3_8752 + 2);;
            }
            y_5962 = y_5962 + 1;
        }
    }

    fn f_anon_855(&self) {
        let l_g_SUN_5800 = self.g_SUN_5800.sl();
        let l_g_MOON_5801 = self.g_MOON_5801.sl();
        let l_g_LACE_5803 = self.g_LACE_5803.sl();
        let l_g_RK_5804 = self.g_RK_5804.sl();
        let mut x_6064: i64 = 0;
        let mut y_6065: i64 = 0;
        let mut d_6066: f64 = f64::NAN;
        let mut j_6067: i64 = 0;
        let mut y_2_8792: i64 = 0;
        let mut y_3_8793: i64 = 0;
        let mut x_3_8795: i64 = 0;
        let mut x_4_8796: i64 = 0;
        let mut x_5_8797: i64 = 0;
        let mut d_2_8798: f64 = f64::NAN;
        let mut d_4_8800: f64 = f64::NAN;
        y_6065 = 0;;
        'l1: while (y_6065 < 64) {
            x_6064 = 0;;
            'l2: while (x_6064 < 128) {
                d_6066 = m::sqrt(((((x_6064 - 73) * (x_6064 - 73)) as f64) + ((((y_6065 - 42) * (y_6065 - 42)) as f64) * 1.3)));;
                l_g_SUN_5800.set(((y_6065 * 128) + x_6064), m::pow(m::max(0.0, (1.0 - (d_6066 / 46.0))), 1.4));;
                d_2_8798 = m::sqrt((((((x_6064 - 63) * (x_6064 - 63)) as f64) * 0.6) + (((y_6065 - 21) * (y_6065 - 21)) as f64)));;
                l_g_MOON_5801.set(((y_6065 * 128) + x_6064), m::pow(m::max(0.0, (1.0 - (d_2_8798 / 66.0))), 1.2));;
                x_6064 = x_6064 + 1;
            }
            y_6065 = y_6065 + 1;
        }
        x_3_8795 = 0;;
        'l3: while (x_3_8795 < 128) {
            let _ = self.g_SHORE_5802.clone().push(((if ((x_3_8795 < 22) || (x_3_8795 > 78)) { 0 } else { ((1 + (if (self.f_hs_831(((i64f(m::floor(((x_3_8795 as f64) / 3.0))) as f64) * 3.7)) > 0.45) { 1 } else { 0 })) + (if ((((x_3_8795 % 13) > 3) && ((x_3_8795 % 13) < 8)) && (x_3_8795 < 68)) { 1 } else { 0 })) }) as f64));
            x_3_8795 = x_3_8795 + 1;
        }
        y_2_8792 = 0;;
        'l4: while (y_2_8792 < 16) {
            x_4_8796 = 0;;
            'l5: while (x_4_8796 < 128) {
                d_4_8800 = ((0.62 * self.f_n2_852(((x_4_8796 as f64) / 8.0), ((y_2_8792 as f64) / 2.6), 16, 3)) + (0.38 * self.f_n2_852(((x_4_8796 as f64) / 4.0), ((y_2_8792 as f64) / 1.6), 32, 9)));;
                l_g_LACE_5803.set(((y_2_8792 * 128) + x_4_8796), (1.0 - m::min(1.0, (m::abs((d_4_8800 - 0.5)) * 4.6))));;
                x_4_8796 = x_4_8796 + 1;
            }
            y_2_8792 = y_2_8792 + 1;
        }
        self.f_fp_839(&self.g_RK_5804, &Arr::<[f64; 2]>::of(vec![[-2.0, 37.0], [2.0, 37.0], [2.0, 36.0], [14.0, 36.0], [15.0, 35.0], [24.0, 35.0], [25.0, 38.0], [29.0, 38.6], [30.0, 42.0], [35.0, 43.0], [35.6, 47.0], [37.0, 49.0], [41.0, 50.0], [42.0, 54.0], [40.0, 58.0], [42.0, 66.0], [-2.0, 66.0]]), 14, f64::NAN);
        (Arr::<Arr<[f64; 2]>>::of(vec![Arr::<[f64; 2]>::of(vec![[-2.0, 40.0], [3.0, 38.0], [5.0, 42.0], [3.0, 48.0], [5.0, 55.0], [4.0, 66.0], [-2.0, 66.0]]), Arr::<[f64; 2]>::of(vec![[8.0, 41.0], [12.0, 39.0], [13.0, 45.0], [11.0, 50.0], [14.0, 56.0], [13.0, 66.0], [7.0, 66.0], [9.0, 50.0]]), Arr::<[f64; 2]>::of(vec![[18.0, 39.0], [22.0, 37.6], [24.0, 41.0], [22.0, 47.0], [24.0, 54.0], [22.0, 66.0], [16.0, 66.0], [19.0, 52.0]]), Arr::<[f64; 2]>::of(vec![[25.0, 41.0], [29.0, 41.0], [29.4, 46.0], [28.0, 52.0], [30.0, 58.0], [29.0, 66.0], [25.0, 66.0], [26.0, 52.0]]), Arr::<[f64; 2]>::of(vec![[31.0, 45.0], [35.0, 45.0], [35.0, 50.0], [36.0, 53.0], [35.0, 66.0], [32.0, 66.0]]), Arr::<[f64; 2]>::of(vec![[38.0, 54.0], [42.0, 53.6], [40.0, 58.0], [41.0, 66.0], [37.0, 66.0]])])).for_each(|b0_: Arr<[f64; 2]>, b1_: i64| { let mut o_6069: Arr<[f64; 2]> = b0_;         self.f_fp_839(&self.g_RK_5804, &o_6069, 13, 14.0);
 });
        (Arr::<Arr<[f64; 2]>>::of(vec![Arr::<[f64; 2]>::of(vec![[3.0, 37.0], [14.0, 37.0], [14.0, 38.4], [10.0, 39.4], [4.0, 38.6]]), Arr::<[f64; 2]>::of(vec![[15.0, 35.0], [24.0, 35.0], [24.6, 37.6], [19.0, 37.6], [15.0, 38.6]]), Arr::<[f64; 2]>::of(vec![[5.6, 42.0], [8.0, 41.0], [8.4, 48.0], [6.0, 49.0]]), Arr::<[f64; 2]>::of(vec![[15.0, 41.0], [17.0, 40.0], [18.0, 49.0], [15.6, 52.0]]), Arr::<[f64; 2]>::of(vec![[24.0, 38.0], [29.6, 38.4], [30.0, 41.0], [25.0, 40.6]]), Arr::<[f64; 2]>::of(vec![[23.0, 47.0], [25.4, 45.0], [25.6, 54.0], [24.0, 55.0]]), Arr::<[f64; 2]>::of(vec![[30.0, 42.0], [35.4, 43.0], [35.4, 45.0], [30.4, 45.0]]), Arr::<[f64; 2]>::of(vec![[29.6, 48.0], [31.6, 47.0], [32.0, 58.0], [30.0, 58.0]]), Arr::<[f64; 2]>::of(vec![[36.0, 49.0], [41.0, 50.4], [41.6, 53.6], [37.0, 53.4]])])).for_each(|b0_: Arr<[f64; 2]>, b1_: i64| { let mut o_6070: Arr<[f64; 2]> = b0_;         self.f_fp_839(&self.g_RK_5804, &o_6070, 15, 14.0);
 });
        x_5_8797 = 0;;
        'l6: while (x_5_8797 < 44) {
            y_3_8793 = 1;;
            'l7: while (y_3_8793 < 64) {
                if ((l_g_RK_5804.geti(((y_3_8793 * 128) + x_5_8797)) != 0) && !(l_g_RK_5804.geti((((y_3_8793 - 1) * 128) + x_5_8797)) != 0)) {
                    self.g_TOP_5805.set(x_5_8797, (y_3_8793 as f64));;
                    break 'l7;
                }
                y_3_8793 = y_3_8793 + 1;
            }
            x_5_8797 = x_5_8797 + 1;
        }
        j_6067 = 0;;
        'l8: while (j_6067 < self.g_RUN_5807.len()) {
            self.g_RUN_5807.at(j_6067).set(1, m::max((self.g_RUN_5807.at(j_6067).get(1) - 3.0), { let t0 = self.g_TOP_5805.getf(self.g_RUN_5807.at(j_6067).get(0)); if tr(t0) { t0 } else { 0.0 } }));;
            j_6067 = j_6067 + 1;
        }
    }

    fn f_anon_854(&self) {
        self.f_anon_855();
    }

    fn call2(&self, f_: u16) {
        match f_ {
            854 => { self.f_anon_854(); },
            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_372: i64, y_373: i64, c_374: [f64; 3], a_375: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_376: i64 = 0;
        let mut x_2_6561: i64 = 0;
        let mut y_2_6562: i64 = 0;
        let mut c_2_6563: [f64; 3] = <[f64; 3]>::u();
        x_2_6561 = x_372;;
        y_2_6562 = y_373;;
        if (((((x_2_6561 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6561 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6562 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6562 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6563 = self.f_C_1(c_374);;
        i_376 = (((y_2_6562 * 128) + x_2_6561) * 3);
        if (a_375.is_nan() || (a_375 >= 1.0)) {
            l_g_fb_5.set(i_376, c_2_6563[0]);;
            l_g_fb_5.set((i_376 + 1), c_2_6563[1]);;
            l_g_fb_5.set((i_376 + 2), c_2_6563[2]);;
        } else {
            if (a_375 > 0.0) {
                l_g_fb_5.seti(i_376, (i32f((((l_g_fb_5.geti(i_376) as f64) + ((c_2_6563[0] - (l_g_fb_5.geti(i_376) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 1), (i32f((((l_g_fb_5.geti((i_376 + 1)) as f64) + ((c_2_6563[1] - (l_g_fb_5.geti((i_376 + 1)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_376 + 2), (i32f((((l_g_fb_5.geti((i_376 + 2)) as f64) + ((c_2_6563[2] - (l_g_fb_5.geti((i_376 + 2)) as f64)) * a_375)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141_0(&self, x_1321: i64, y_1322: i64, col_1323: [f64; 3], a_1324: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1324 = a_1324;
        let mut x_2_6958: i64 = 0;
        let mut y_2_6959: i64 = 0;
        x_2_6958 = x_1321;;
        y_2_6959 = y_1322;;
        if ((((x_2_6958 < 0) || (y_2_6959 < 0)) || (x_2_6958 >= 128)) || (y_2_6959 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_6959 * 128) + x_2_6958)) != 0) {
            a_1324 = ((if a_1324.is_nan() { 1.0 } else { a_1324 }) * 0.5);;
        }
        self.f_px_20(x_2_6958, y_2_6959, col_1323, a_1324);
    }

    fn f_ebird_148(&self, x_1383: i64, y_1384: i64, up_1385: i64, col_1386: [f64; 3], a_1387: i64) {
        let mut d_1388: i64 = 0;
        d_1388 = (if (up_1385 != 0) { (-1) } else { 1 });
        self.f_ep_141_0((x_1383 - 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 - 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0(x_1383, y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 1), y_1384, col_1386, (a_1387 as f64));
        self.f_ep_141_0((x_1383 + 2), (y_1384 + d_1388), col_1386, (a_1387 as f64));
    }

    fn f_anon_805(&self, e_5586: &R<S1>) {
        let mut i_5587: i64 = 0;
        i_5587 = 0;
        'l1: while (i_5587 < 5) {
            self.f_ebird_148(i64f(m::round(((-6.0 + (e_5586.p_.get() * 150.0)) - (((i_5587 - 2).abs() * 6) as f64)))), i64f(m::round(((26.0 - (e_5586.p_.get() * 8.0)) + (((i_5587 - 2) * 3) as f64)))), (i64f(m::floor(((e_5586.tt_.get() * 2.0) + ((i_5587 as f64) * 0.6)))) % 2), [56.0, 80.0, 140.0], 1);
            i_5587 = i_5587 + 1;
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            805 => { self.f_anon_805(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call5(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
