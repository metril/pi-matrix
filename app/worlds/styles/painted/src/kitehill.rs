// Converted from the JS world "kitehill" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("kitehill.bin");
static BLOBS: [&[u8]; 13] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 0] = [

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
    A_: JC<Ta<u8>>,
    H_: JC<Ta<u8>>,
    U_: JC<Ta<u8>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r) } } }
pub struct S2 {
    n_: Cell<Sym>,
    f_: Cell<f64>,
    c_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
    b_: Cell<Sym>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { n_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r), r_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S3 {
    ev_: JC<R<S4>>,
    wk_: JC<R<S5>>,
    kh9_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), kh9_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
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
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S6 {
    /// on td ct ca el cov fw wet9 wn rg ic drp stn fg lamp klt gp wp kp sw gq am px lt lnx li lx ly wet bt bw hold fr live wh ro hi hf ha
    d: [Cell<f64>; 39],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    k_: JC<R<S16>>,
    I_: JC<Ta<f64>>,
    dp_: JC<Arr<R<S18>>>,
    sp_: JC<Arr<Arr<f64>>>,
    lv_: JC<Arr<Arr<f64>>>,
    cx_: JC<Ta<f64>>,
    hs_: JC<Ta<f32>>,
    lo_: JC<R<S19>>,
    bo_: JC<Arr<Arr<f64>>>,
    kb_: JC<Ta<f32>>,
    sf9_: JC<R<S20>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), k_: Ld::ld(r), I_: Ld::ld(r), dp_: Ld::ld(r), sp_: Ld::ld(r), lv_: Ld::ld(r), cx_: Ld::ld(r), hs_: Ld::ld(r), lo_: Ld::ld(r), bo_: Ld::ld(r), kb_: Ld::ld(r), sf9_: Ld::ld(r) } } }
static K_S6: [Sym; 39] = [Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220)];
#[inline] fn K_S6_(k: Sym) -> Option<usize> { match k.0 { 193 => Some(0), 194 => Some(1), 195 => Some(2), 196 => Some(3), 197 => Some(4), 138 => Some(5), 139 => Some(6), 140 => Some(7), 141 => Some(8), 142 => Some(9), 143 => Some(10), 144 => Some(11), 145 => Some(12), 146 => Some(13), 147 => Some(14), 148 => Some(15), 198 => Some(16), 199 => Some(17), 200 => Some(18), 201 => Some(19), 202 => Some(20), 203 => Some(21), 204 => Some(22), 205 => Some(23), 206 => Some(24), 207 => Some(25), 208 => Some(26), 209 => Some(27), 210 => Some(28), 211 => Some(29), 212 => Some(30), 213 => Some(31), 214 => Some(32), 215 => Some(33), 216 => Some(34), 217 => Some(35), 218 => Some(36), 219 => Some(37), 220 => Some(38), _ => None } }
impl S6 {
    fn dg(&self, k: Sym) -> f64 { match K_S6_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S6_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S32>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S8 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S5>>,
    el_: Cell<f64>,
    sky_: JC<Arr<Arr<f64>>>,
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
    dw_: Cell<f64>,
    nW_: Cell<f64>,
    uW_: Cell<f64>,
    sl_: Cell<f64>,
    clr_: Cell<f64>,
    shade_: Cell<f64>,
    sun_: Cell<f64>,
    moon_: Cell<f64>,
    tc_: JC<NMap<Arr<f64>>>,
    kc_: JC<NMap<Arr<f64>>>,
    wl_: Cell<f64>,
    G_: JC<Arr<R<S10>>>,
    M_: JC<Arr<f64>>,
    A_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sc2_: JC<Arr<f64>>,
    sc3_: JC<Arr<f64>>,
    shq_: JC<Arr<f64>>,
    pth_: JC<Arr<f64>>,
    str_: JC<Arr<f64>>,
    gq_: JC<Arr<f64>>,
    r1_: JC<Arr<f64>>,
    r2_: JC<Arr<f64>>,
    lf1_: JC<Arr<f64>>,
    lf2_: JC<Arr<f64>>,
    wf9_: JC<Arr<f64>>,
    wn9_: JC<Arr<f64>>,
    wl9_: JC<Arr<f64>>,
    sand_: JC<Arr<f64>>,
    gl1_: JC<Arr<f64>>,
    gl2_: JC<Arr<f64>>,
    LQ_: JC<Arr<f64>>,
    kt_: Cell<f64>,
    klt_: Cell<f64>,
    kw_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), sl_: Ld::ld(r), clr_: Ld::ld(r), shade_: Ld::ld(r), sun_: Ld::ld(r), moon_: Ld::ld(r), tc_: Ld::ld(r), kc_: Ld::ld(r), wl_: Ld::ld(r), G_: Ld::ld(r), M_: Ld::ld(r), A_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), sc2_: Ld::ld(r), sc3_: Ld::ld(r), shq_: Ld::ld(r), pth_: Ld::ld(r), str_: Ld::ld(r), gq_: Ld::ld(r), r1_: Ld::ld(r), r2_: Ld::ld(r), lf1_: Ld::ld(r), lf2_: Ld::ld(r), wf9_: Ld::ld(r), wn9_: Ld::ld(r), wl9_: Ld::ld(r), sand_: Ld::ld(r), gl1_: Ld::ld(r), gl2_: Ld::ld(r), LQ_: Ld::ld(r), kt_: Ld::ld(r), klt_: Ld::ld(r), kw_: Ld::ld(r) } } }
pub struct S10 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S11 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S12 {
    /// day dusk night
    d: [JC<R<S11>>; 3],
    x: Extra<R<S11>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 3] = [Sym(221), Sym(222), Sym(223)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 221 => Some(0), 222 => Some(1), 223 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 12] = [Sym(133), Sym(224), Sym(225), Sym(226), Sym(227), Sym(132), Sym(228), Sym(229), Sym(230), Sym(131), Sym(231), Sym(130)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 224 => Some(1), 225 => Some(2), 226 => Some(3), 227 => Some(4), 132 => Some(5), 228 => Some(6), 229 => Some(7), 230 => Some(8), 131 => Some(9), 231 => Some(10), 130 => Some(11), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    d_: JC<Ta<f32>>,
    v_: JC<Arr<Ta<f32>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S16 {
    /// X D
    d: [JC<R<S17>>; 2],
    x: Extra<R<S17>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 2] = [Sym(90), Sym(70)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 90 => Some(0), 70 => Some(1), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> R<S17> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S17>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    u_: Cell<f64>,
    e_: Cell<f64>,
    a_: Cell<f64>,
    to_: Cell<f64>,
    dl_: Cell<f64>,
    kd_: Cell<f64>,
    fl_: Cell<f64>,
    wt_: Cell<f64>,
    hid_: Cell<f64>,
    pull_: Cell<f64>,
    ox_: Cell<f64>,
    oy_: Cell<f64>,
    tx_: Cell<f64>,
    ty_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), u_: Ld::ld(r), e_: Ld::ld(r), a_: Ld::ld(r), to_: Ld::ld(r), dl_: Ld::ld(r), kd_: Ld::ld(r), fl_: Ld::ld(r), wt_: Ld::ld(r), hid_: Ld::ld(r), pull_: Ld::ld(r), ox_: Ld::ld(r), oy_: Ld::ld(r), tx_: Ld::ld(r), ty_: Ld::ld(r) } } }
pub struct S18 {
    k_: Cell<f64>,
    w_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    v_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S19 {
    p_: Cell<f64>,
    k_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { p_: Ld::ld(r), k_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<R<S22>>,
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S22 {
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
    en_: JC<Arr<R<S23>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S23 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S24 {
    /// W D X T
    d: [Cell<[f64; 4]>; 4],
    x: Extra<[f64; 4]>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 4] = [Sym(89), Sym(70), Sym(90), Sym(86)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 70 => Some(1), 90 => Some(2), 86 => Some(3), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> [f64; 4] { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 4]) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// W D X T
    d: [Cell<[f64; 2]>; 4],
    x: Extra<[f64; 2]>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 4] = [Sym(89), Sym(70), Sym(90), Sym(86)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 70 => Some(1), 90 => Some(2), 86 => Some(3), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// W D X T
    d: [Cell<[f64; 2]>; 4],
    x: Extra<[f64; 2]>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 4] = [Sym(89), Sym(70), Sym(90), Sym(86)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 70 => Some(1), 90 => Some(2), 86 => Some(3), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S28 {
    _0_: JC<Arr<f64>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S29 {
    /// W D X T
    d: [JC<R<S28>>; 4],
    x: Extra<R<S28>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 4] = [Sym(89), Sym(70), Sym(90), Sym(86)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 70 => Some(1), 90 => Some(2), 86 => Some(3), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> R<S28> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S28>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    /// W D X T
    d: [Cell<[f64; 4]>; 4],
    x: Extra<[f64; 4]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 4] = [Sym(89), Sym(70), Sym(90), Sym(86)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 70 => Some(1), 90 => Some(2), 86 => Some(3), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> [f64; 4] { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 4]) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// Y G R D W K T
    d: [JC<Arr<f64>>; 7],
    x: Extra<Arr<f64>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 7] = [Sym(91), Sym(73), Sym(84), Sym(70), Sym(89), Sym(77), Sym(86)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 91 => Some(0), 73 => Some(1), 84 => Some(2), 70 => Some(3), 89 => Some(4), 77 => Some(5), 86 => Some(6), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S7>,
    g_DATA_3700: Arr<R<S2>>,
    g_MAPS_3705: Arr<R<S1>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_IX_6464: R<S14>,
    g_PD_6466: Arr<Arr<[f64; 3]>>,
    g_PU_6467: Arr<Arr<[f64; 3]>>,
    g_PN_6468: Arr<Arr<[f64; 3]>>,
    g_NV_6473: JC<Ta<f32>>,
    g_HX_6477: Ta<f32>,
    g_GT_6478: JC<Ta<u8>>,
    g_GA_6479: JC<Ta<f32>>,
    g_GB_6480: JC<Ta<f32>>,
    g_GD_6481: JC<Ta<f32>>,
    g_GN_6482: JC<Ta<f32>>,
    g_GC9_6483: JC<Ta<f32>>,
    g_GP_6484: JC<Ta<f32>>,
    g_GS_6485: JC<Ta<f32>>,
    g_GU_6486: JC<Ta<f32>>,
    g_CM_6493: Arr<R<S15>>,
    g_LD_6495: Arr<[f64; 3]>,
    g_WARM_6502: [f64; 3],
    g_X0_6503: Cell<i64>,
    g_X1_6504: Cell<i64>,
    g_Y1_6506: Cell<i64>,
    g_CDF_6512: Arr<f64>,
    g_SO_6514: Arr<f64>,
    g_DR9_6516: Ta<f64>,
    g_VR9_6517: Ta<f64>,
    g_AR9_6518: Ta<f64>,
    g_PR9_6519: Ta<i16>,
    g_PS9_6520: Ta<i16>,
    g_FR9_6521: Ta<f64>,
    g_HW9_6523: Arr<f64>,
    g_KID_6547: Arr<Sym>,
    g_FLY_6548: Arr<Arr<Sym>>,
    g_AIR_6549: R<S24>,
    g_HOME_6550: R<S25>,
    g_TIE_6551: R<S30>,
    g_AT_6552: Arr<R<S26>>,
    g_NO_6553: [f64; 2],
    g_WS_6562: [f64; 8],
    g_WTP_6563: [f64; 8],
    g_WBT_6564: [f64; 8],
    g_LX9_6565: Ta<f64>,
    g_HD_6567: Arr<Sym>,
    g_HDC_6568: R<S31>,
    g_X9_6570: Ta<f32>,
    g_DC_6572: Arr<Arr<Arr<f64>>>,
    g_DP_6573: [f64; 4],
    g_TP_6574: Ta<f64>,
    g_XK_6579: Arr<u16>,
    g_ROPE_6582: Arr<Sym>,
    g_KG_6587: R<S29>,
    g_RATE_6589: Arr<f64>,
    g_KIND_6590: Arr<f64>,
    g_SLN_6591: [f64; 6],
    g_VEL_6592: [f64; 6],
    g_FNB_6600: Ta<f32>,
    g_FXI_6601: Ta<i16>,
    g_FXF_6602: Ta<f64>,
    g_DFA_6606: JC<Ta<f64>>,
    g_DFB_6607: JC<Ta<f64>>,
    g_RQ_6612: JC<Arr<Arr<f64>>>,
    g_COV_6614: Arr<f64>,
    g_FWS_6615: Arr<f64>,
    g_WET_6616: Arr<f64>,
    g_WIN_6617: Arr<f64>,
    g_LMP_6618: Arr<f64>,
    g_DRP_6619: Arr<f64>,
    g_ICE_6620: Arr<f64>,
    g_CLR_6621: Arr<f64>,
    g_SHD_6622: Arr<f64>,
    g_RGH_6623: Arr<f64>,
    g_FG_6627: [f64; 7],
    g_FS_6628: Arr<[f64; 2]>,
    g_LM_6630: Ta<u8>,
    g_LB_6631: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "kitehill";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_IX_6464: Ld::ld(r), g_PD_6466: Ld::ld(r), g_PU_6467: Ld::ld(r), g_PN_6468: Ld::ld(r), g_NV_6473: Ld::ld(r), g_HX_6477: Ld::ld(r), g_GT_6478: Ld::ld(r), g_GA_6479: Ld::ld(r), g_GB_6480: Ld::ld(r), g_GD_6481: Ld::ld(r), g_GN_6482: Ld::ld(r), g_GC9_6483: Ld::ld(r), g_GP_6484: Ld::ld(r), g_GS_6485: Ld::ld(r), g_GU_6486: Ld::ld(r), g_CM_6493: Ld::ld(r), g_LD_6495: Ld::ld(r), g_WARM_6502: Ld::ld(r), g_X0_6503: Ld::ld(r), g_X1_6504: Ld::ld(r), g_Y1_6506: Ld::ld(r), g_CDF_6512: Ld::ld(r), g_SO_6514: Ld::ld(r), g_DR9_6516: Ld::ld(r), g_VR9_6517: Ld::ld(r), g_AR9_6518: Ld::ld(r), g_PR9_6519: Ld::ld(r), g_PS9_6520: Ld::ld(r), g_FR9_6521: Ld::ld(r), g_HW9_6523: Ld::ld(r), g_KID_6547: Ld::ld(r), g_FLY_6548: Ld::ld(r), g_AIR_6549: Ld::ld(r), g_HOME_6550: Ld::ld(r), g_TIE_6551: Ld::ld(r), g_AT_6552: Ld::ld(r), g_NO_6553: Ld::ld(r), g_WS_6562: Ld::ld(r), g_WTP_6563: Ld::ld(r), g_WBT_6564: Ld::ld(r), g_LX9_6565: Ld::ld(r), g_HD_6567: Ld::ld(r), g_HDC_6568: Ld::ld(r), g_X9_6570: Ld::ld(r), g_DC_6572: Ld::ld(r), g_DP_6573: Ld::ld(r), g_TP_6574: Ld::ld(r), g_XK_6579: Ld::ld(r), g_ROPE_6582: Ld::ld(r), g_KG_6587: Ld::ld(r), g_RATE_6589: Ld::ld(r), g_KIND_6590: Ld::ld(r), g_SLN_6591: Ld::ld(r), g_VEL_6592: Ld::ld(r), g_FNB_6600: Ld::ld(r), g_FXI_6601: Ld::ld(r), g_FXF_6602: Ld::ld(r), g_DFA_6606: Ld::ld(r), g_DFB_6607: Ld::ld(r), g_RQ_6612: Ld::ld(r), g_COV_6614: Ld::ld(r), g_FWS_6615: Ld::ld(r), g_WET_6616: Ld::ld(r), g_WIN_6617: Ld::ld(r), g_LMP_6618: Ld::ld(r), g_DRP_6619: Ld::ld(r), g_ICE_6620: Ld::ld(r), g_CLR_6621: Ld::ld(r), g_SHD_6622: Ld::ld(r), g_RGH_6623: Ld::ld(r), g_FG_6627: Ld::ld(r), g_FS_6628: Ld::ld(r), g_LM_6630: Ld::ld(r), g_LB_6631: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1045(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_1044(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
    }

    fn f_bit_593(&self, c_3772: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut q_3773: i64 = 0;
        let mut b_3774: i64 = 0;
        let mut r_3775: i64 = 0;
        q_3773 = P_3762.geti(c_3772);
        b_3774 = (i64f(m::floor(((rng_3759.get() as f64) / 2048.0))) * q_3773);
        if (code_3760.get() < (b_3774 as f64)) {
            rng_3759.set(b_3774);;
            P_3762.seti(c_3772, (q_3773 + (i32i((2048 - q_3773)) >> (4 & 31))));;
            r_3775 = 0;;
        } else {
            code_3760.set((code_3760.get() - (b_3774 as f64)));;
            rng_3759.set((rng_3759.get() - b_3774));;
            P_3762.seti(c_3772, (q_3773 - (i32i(q_3773) >> (4 & 31))));;
            r_3775 = 1;;
        }
        'l1: while (rng_3759.get() < 16777216) {
            rng_3759.set((rng_3759.get() * 256));;
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3775;
    }

    fn f_sym_594(&self, c_3776: i64, n_3777: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut m_3778: i64 = 0;
        let mut i_3779: i64 = 0;
        m_3778 = 1;
        i_3779 = 0;;
        'l1: while (i_3779 < n_3777) {
            m_3778 = (i32i(i32i(i32i(m_3778) << (1 & 31))) | i32i(self.f_bit_593((c_3776 + m_3778), &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761)));;
            i_3779 = i_3779 + 1;
        }
        return (m_3778 - i32i(i32i(1) << (n_3777 & 31)));
    }

    fn f_open_592(&self, n_3750: f64) -> R<S1> {
        let mut s_3751: Sym = Sym(0);
        let mut L_3752: NMap<f64> = <NMap<f64>>::u();
        let mut i_3753: i64 = 0;
        let mut x_3754: i64 = 0;
        let mut y_3755: i64 = 0;
        let mut B_3756: Arr<f64> = <Arr<f64>>::u();
        let mut v_3757: i64 = 0;
        let mut k_3758: i64 = 0;
        let rng_3759 = Cell::new(0);
        let code_3760 = Cell::new(f64::NAN);
        let at_3761 = Cell::new(0);
        let mut P_3762: Ta<u16> = <Ta<u16>>::u();
        let mut A_3763: Ta<u8> = <Ta<u8>>::u();
        let mut H_3764: Ta<u8> = <Ta<u8>>::u();
        let mut U_3765: Ta<u8> = <Ta<u8>>::u();
        let mut l_3766: i64 = 0;
        let mut u_3767: i64 = 0;
        let mut p_3768: i64 = 0;
        let mut a_3769: i64 = 0;
        let mut k_2_8744: i64 = 0;
        let mut k_3_8745: i64 = 0;
        let mut k_4_8746: i64 = 0;
        let mut i_2_8747: i64 = 0;
        let mut i_3_8748: i64 = 0;
        let mut i_4_8749: i64 = 0;
        let mut p_2_8754: i64 = 0;
        if self.g_MAPS_3705.getf(n_3750).some() {
            return self.g_MAPS_3705.getf(n_3750);
        }
        s_3751 = self.g_DATA_3700.atf(n_3750).b_.get();
        L_3752 = <NMap<f64>>::of();
        B_3756 = Arr::<f64>::of(vec![]);
        v_3757 = 0;
        k_3758 = 0;
        rng_3759.set(4294967295);
        code_3760.set(0.0);
        at_3761.set(1);
        P_3762 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3763 = Ta::<u8>::new(((148 * 40) as f64));
        H_3764 = Ta::<u8>::new(((148 * 40) as f64));
        U_3765 = Ta::<u8>::new(((148 * 40) as f64));
        i_3753 = 0;;
        'l1: while (i_3753 < 64) {
            L_3752.set((self.st.char_at(self.g_C64_3707, (i_3753 as f64)).0 as f64), (i_3753 as f64));;
            i_3753 = i_3753 + 1;
        }
        i_2_8747 = 0;;
        'l2: while (i_2_8747 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8747 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8747 = i_2_8747 + 1;
        }
        i_3_8748 = 0;;
        'l3: while (i_3_8748 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8748 = i_3_8748 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8749 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8749 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8749 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8749; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8749, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8749, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8744 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8749; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8744) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8745 = (H_3764.geti(i_4_8749) - p_3768);;
                    k_4_8746 = (if (k_3_8745 < (-1)) { 0 } else { (if (k_3_8745 < 0) { 1 } else { (if (k_3_8745 == 0) { 2 } else { (if (k_3_8745 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8754 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8749; let t6 = self.f_sym_594((4096 + (((p_2_8754 * 5) + k_4_8746) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S1 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_C_1(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
    }

    fn f_lin9_6(&self, v_332: f64) -> f64 {
        let mut v_332 = v_332;
        v_332 = (v_332 / 255.0);;
        return (if (v_332 <= 0.04045) { (v_332 / 12.92) } else { m::pow(((v_332 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_338: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_338 >= 0.0) && (v_338 <= 255.0)) && (v_338 == (i64f(m::floor(v_338)) as f64))) { l_g_LIN9_17.getf(v_338) } else { self.f_lin9_6(v_338) });
    }

    fn f_toLab_11(&self, c_342: &Arr<f64>) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_7598: Arr<f64> = <Arr<f64>>::u();
        c_2_7598 = self.f_C_1(&c_342);;
        r_343 = self.f_lin_9(c_2_7598.get(0));
        g_344 = self.f_lin_9(c_2_7598.get(1));
        b_345 = self.f_lin_9(c_2_7598.get(2));
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_353);
    }

    fn f_dlin_10(&self, v_339: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_340: i64 = 0;
        let mut i_341: i64 = 0;
        a_340 = 0;
        i_341 = 128;;
        'l1: while (i_341 >= 1) {
            if (v_339 >= l_g_DLI9_18.get(((a_340 + i_341) - 1))) {
                a_340 = (a_340 + i_341);;
            }
            i_341 = (i32i(i_341) >> (1 & 31));;
        }
        return a_340;
    }

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> Arr<f64> {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_7599: f64 = f64::NAN;
        let mut m_2_7600: f64 = f64::NAN;
        let mut s_2_7601: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7599 = ((l_350 * l_350) * l_350);;
        m_2_7600 = ((m_351 * m_351) * m_351);;
        s_2_7601 = ((s_352 * s_352) * s_352);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7599) - (3.3077115913 * m_2_7600)) + (0.2309699292 * s_2_7601))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7599) + (2.6097574011 * m_2_7600)) - (0.3413193965 * s_2_7601))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7599) - (0.7034186147 * m_2_7600)) + (1.707614701 * s_2_7601))) as f64)]);
    }

    fn f_mixLab_14(&self, a_354: &Arr<f64>, b_355: &Arr<f64>, t_356: f64) -> Arr<f64> {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(&a_354);
        B_358 = self.f_labOf_13(&b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<Arr<f64>> {
        let mut k_719: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut i_720: i64 = 0;
        let mut t_721: f64 = f64::NAN;
        k_719 = self.g_SKY_KEYS_85.clone();
        if (el_718 <= k_719.at(0).e_.get()) {
            return k_719.at(0).c_.get();
        }
        if (el_718 >= k_719.at((k_719.len() - 1)).e_.get()) {
            return k_719.at((k_719.len() - 1)).c_.get();
        }
        i_720 = 1;;
        'l1: while (i_720 < k_719.len()) {
            if (el_718 <= k_719.at(i_720).e_.get()) {
                t_721 = ((el_718 - k_719.at((i_720 - 1)).e_.get()) / (k_719.at(i_720).e_.get() - k_719.at((i_720 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_722: f64 = b0_;         return self.f_mixLab_14(&k_719.at((i_720 - 1)).c_.r().getf(n_722), &k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S11> = <R<S11>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(130));
        if (s_818.el_.get().is_nan()) {
            s_818.el_.set(T_819.el_.get());;
            s_818.bx_.set(T_819.bx_.get());;
            s_818.by_.set(T_819.by_.get());;
        }
        kk_823 = (1.0 - m::exp(((-dt_820) * 1.3)));
        {  let t4 = s_818.el_.get(); let t5 = (t4 + ((T_819.el_.get() - s_818.el_.get()) * kk_823)); s_818.el_.set(t5);  };
        {  let t6 = s_818.bx_.get(); let t7 = (t6 + ((T_819.bx_.get() - s_818.bx_.get()) * kk_823)); s_818.bx_.set(t7);  };
        {  let t8 = s_818.by_.get(); let t9 = (t8 + ((T_819.by_.get() - s_818.by_.get()) * kk_823)); s_818.by_.set(t9);  };
        {  let t10 = s_818.wind_.get(); let t11 = (t10 + ((o_817.wind_.get() - s_818.wind_.get()) * (1.0 - m::exp(((-dt_820) * 0.8))))); s_818.wind_.set(t11);  };
        wf_824 = (s_818.wind_.get() / 40.0);
        {  let t12 = s_818.dr_.get(); let t13 = (t12 + (dt_820 * (0.9 + (s_818.wind_.get() * 0.35)))); s_818.dr_.set(t13);  };
        {  let t14 = s_818.sw_.get(); let t15 = (t14 + (dt_820 * (0.7 + (wf_824 * 3.0)))); s_818.sw_.set(t15);  };
        if (storm_822 && (self.rng.next() < (dt_820 * 0.45))) {
            s_818.fl_.set(1.0);;
            s_818.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_818.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_818.fl_.set(m::max(0.0, (s_818.fl_.get() - (dt_820 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(132)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), sl_: Cell::new(f64::NAN), clr_: Cell::new(f64::NAN), shade_: Cell::new(f64::NAN), sun_: Cell::new(f64::NAN), moon_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), kc_: JC::new(<NMap<Arr<f64>>>::u()), wl_: Cell::new(f64::NAN), G_: JC::new(<Arr<R<S10>>>::u()), M_: JC::new(<Arr<f64>>::u()), A_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sc2_: JC::new(<Arr<f64>>::u()), sc3_: JC::new(<Arr<f64>>::u()), shq_: JC::new(<Arr<f64>>::u()), pth_: JC::new(<Arr<f64>>::u()), str_: JC::new(<Arr<f64>>::u()), gq_: JC::new(<Arr<f64>>::u()), r1_: JC::new(<Arr<f64>>::u()), r2_: JC::new(<Arr<f64>>::u()), lf1_: JC::new(<Arr<f64>>::u()), lf2_: JC::new(<Arr<f64>>::u()), wf9_: JC::new(<Arr<f64>>::u()), wn9_: JC::new(<Arr<f64>>::u()), wl9_: JC::new(<Arr<f64>>::u()), sand_: JC::new(<Arr<f64>>::u()), gl1_: JC::new(<Arr<f64>>::u()), gl2_: JC::new(<Arr<f64>>::u()), LQ_: JC::new(<Arr<f64>>::u()), kt_: Cell::new(f64::NAN), klt_: Cell::new(f64::NAN), kw_: Cell::new(f64::NAN) }) };
    }

    fn f_hill_948_0(&self, x_6654: i64) -> f64 {
        let mut u_6655: f64 = f64::NAN;
        if (x_6654 >= 94) {
            return (45.6 - (0.5 * m::sin((((x_6654 - 94) as f64) * 0.11))));
        }
        u_6655 = (((94 - x_6654) as f64) / 60.0);;
        return (45.6 + (m::pow(u_6655, 1.42) * 13.0));
    }

    fn f_cape_951(&self, x_6660: i64) -> f64 {
        if (x_6660 < 37) {
            return (((39.0 - 0.4) - (4.6 * m::pow(self.f_clamp_2_0((((37 - x_6660) as f64) / 30.0), 0, 1), 0.7))) - (if ((x_6660 > 8) && (x_6660 < 24)) { (0.8 * m::sin(((((x_6660 - 8) as f64) / 16.0) * 3.141592653589793))) } else { 0.0 }));
        }
        if (x_6660 > 84) {
            return ((39.0 - 0.3) - (2.2 * m::sin((self.f_clamp_2_0((((x_6660 - 84) as f64) / 60.0), 0, 1) * 3.141592653589793))));
        }
        return 99.0;
    }

    fn f_pn_945_0(&self, x_6638: f64, y_6639: f64, p_6640: i64) -> f64 {
        let mut i_6641: i64 = 0;
        let mut j_6642: i64 = 0;
        let mut f_6643: f64 = f64::NAN;
        let mut g_6644: f64 = f64::NAN;
        let mut a_6645: f64 = f64::NAN;
        let mut b_6646: i64 = 0;
        let mut u_6647: f64 = f64::NAN;
        let mut v_6648: f64 = f64::NAN;
        let mut i_2_9704: f64 = f64::NAN;
        let mut j_2_9705: i64 = 0;
        let mut f_2_9706: f64 = f64::NAN;
        let mut g_2_9707: f64 = f64::NAN;
        i_6641 = i64f(m::floor(x_6638));
        j_6642 = i64f(m::floor(y_6639));
        f_6643 = (x_6638 - (i_6641 as f64));
        g_6644 = (y_6639 - (j_6642 as f64));
        f_2_9706 = ((f_6643 * f_6643) * (3.0 - (2.0 * f_6643)));;
        g_2_9707 = ((g_6644 * g_6644) * (3.0 - (2.0 * g_6644)));;
        i_2_9704 = ((((i_6641 as f64) % (p_6640 as f64)) + (p_6640 as f64)) % (p_6640 as f64));;
        a_6645 = ((i_2_9704 + 1.0) % (p_6640 as f64));;
        b_6646 = i32i(i32i((i32i((j_6642 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9705 = i32i(i32i((i32i(j_6642) & i32i(63))) << (6 & 31));;
        u_6647 = self.g_NV_6473.r().getf(((j_2_9705 as f64) + i_2_9704));
        v_6648 = self.g_NV_6473.r().getf(((b_6646 as f64) + i_2_9704));
        u_6647 = (u_6647 + ((self.g_NV_6473.r().getf(((j_2_9705 as f64) + a_6645)) - u_6647) * f_2_9706));;
        v_6648 = (v_6648 + ((self.g_NV_6473.r().getf(((b_6646 as f64) + a_6645)) - v_6648) * f_2_9706));;
        return (u_6647 + ((v_6648 - u_6647) * g_2_9707));
    }

    fn f_n2_946(&self, x_6649: f64, y_6650: f64) -> f64 {
        return self.f_pn_945_0(x_6649, y_6650, 64);
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_pathx_949(&self, d_6656: i64) -> f64 {
        return ((101.0 - ((d_6656 as f64) * 1.25)) + (m::sin(((d_6656 as f64) * 0.34)) * 3.0));
    }

    fn f_streak_950(&self, x_6657: i64, r_6658: f64) -> f64 {
        let mut q_6659: i64 = 0;
        q_6659 = i64f(m::floor(r_6658));
        return self.f_clamp_2_0(((0.4 + ((r_6658 - (q_6659 as f64)) * 0.5)) + ((self.f_pn_945_0((((x_6657 as f64) * 0.075) + ((q_6659 as f64) * 5.3)), (((q_6659 as f64) * 3.7) + 0.5), 64) - 0.5) * 1.5)), 0, 1);
    }

    fn f_place_952(&self) {
        let l_g_HX_6477 = self.g_HX_6477.sl();
        let mut x_6661: i64 = 0;
        let mut y_6662: i64 = 0;
        let mut i_6663: i64 = 0;
        let mut u_6664: f64 = f64::NAN;
        let mut v_6665: f64 = f64::NAN;
        let mut d_6666: i64 = 0;
        let mut c_6667: f64 = f64::NAN;
        let mut fold_6668: f64 = f64::NAN;
        let mut x_2_9708: i64 = 0;
        if self.g_GT_6478.get().some() {
            return;
        }
        self.g_GT_6478.set(Ta::<u8>::new(8192.0));;
        self.g_GA_6479.set(Ta::<f32>::new(8192.0));;
        self.g_GB_6480.set(Ta::<f32>::new(8192.0));;
        self.g_GD_6481.set(Ta::<f32>::new(8192.0));;
        self.g_GN_6482.set(Ta::<f32>::new(8192.0));;
        self.g_GC9_6483.set(Ta::<f32>::new(8192.0));;
        self.g_GP_6484.set(Ta::<f32>::new(8192.0));;
        self.g_GS_6485.set(Ta::<f32>::new(8192.0));;
        self.g_GU_6486.set(Ta::<f32>::new(8192.0));;
        x_6661 = 0;;
        'l1: while (x_6661 < (128 + 2)) {
            { let t0 = x_6661; let t1 = self.f_hill_948_0(x_6661); l_g_HX_6477.set(t0, t1); };
            x_6661 = x_6661 + 1;
        }
        y_6662 = 30;;
        'l2: while (y_6662 < 64) {
            x_2_9708 = 0;;
            'l3: while (x_2_9708 < 128) {
                i_6663 = ((y_6662 * 128) + x_2_9708);;
                d_6666 = (y_6662 - i64f(m::round(l_g_HX_6477.get(x_2_9708))));;
                c_6667 = self.f_cape_951(x_2_9708);;
                { let t2 = self.g_GC9_6483.get(); let t3 = i_6663; let t4 = self.f_clamp_2_0((0.5 + ((((self.f_pn_945_0(((x_2_9708 as f64) * 0.075), (((y_6662 as f64) * 0.17) + 3.0), 64) * 0.75) + (self.f_pn_945_0((((x_2_9708 as f64) * 0.19) + 5.0), ((y_6662 as f64) * 0.36), 64) * 0.25)) - 0.5) * 1.35)), 0, 1); t2.set(t3, t4); };
                if (d_6666 >= 0) {
                    self.g_GT_6478.r().seti(i_6663, 4);;
                    u_6664 = self.f_clamp_2_0(((d_6666 as f64) / 18.0), 0, 1);;
                    v_6665 = (self.f_n2_946((((x_2_9708 as f64) * 0.055) + ((y_6662 as f64) * 0.03)), (((y_6662 as f64) * 0.09) + 4.0)) - 0.5);;
                    fold_6668 = m::sin((((((x_2_9708 - 60) as f64) * 0.052) + ((d_6666 as f64) * 0.12)) + (v_6665 * 2.0)));
                    self.g_GA_6479.r().set(i_6663, (((0.98 - (u_6664 * 0.5)) + (v_6665 * 0.24)) + (fold_6668 * 0.12)));;
                    { let t5 = self.g_GB_6480.get(); let t6 = i_6663; let t7 = ((self.f_clamp_2_1(((1.12 - (self.f_clamp_2_0((((x_2_9708 - 48) as f64) / 74.0), 0, 1) * 0.5)) - (u_6664 * 0.5)), 0, 1.1) + (v_6665 * 0.2)) + (fold_6668 * 0.14)); t5.set(t6, t7); };
                    self.g_GN_6482.r().set(i_6663, (((0.92 - (u_6664 * 0.56)) + (v_6665 * 0.26)) + (fold_6668 * 0.1)));;
                    { let t8 = self.g_GP_6484.get(); let t9 = i_6663; let t10 = (if (d_6666 > 2) { self.f_clamp_2_0((1.35 - (m::abs(((x_2_9708 as f64) - self.f_pathx_949(d_6666))) / (1.1 + ((d_6666 as f64) * 0.07)))), 0, 1) } else { 0.0 }); t8.set(t9, t10); };
                    self.g_GD_6481.r().seti(i_6663, d_6666);;
                    { let t11 = self.g_GS_6485.get(); let t12 = i_6663; let t13 = self.f_streak_950(x_2_9708, ((((d_6666 as f64) + (((x_2_9708 - 60) as f64) * 0.03)) / 3.1) + 40.0)); t11.set(t12, t13); };
                } else {
                    if (((d_6666 >= (-3)) && (x_2_9708 < 58)) && (y_6662 > (39 + 6))) {
                        self.g_GT_6478.r().seti(i_6663, 5);;
                        self.g_GD_6481.r().seti(i_6663, d_6666);;
                    } else {
                        if (y_6662 >= 39) {
                            self.g_GT_6478.r().seti(i_6663, 3);;
                            self.g_GA_6479.r().set(i_6663, m::pow((((y_6662 - 39) as f64) / 22.0), 0.75));;
                            self.g_GD_6481.r().seti(i_6663, (-d_6666));;
                        } else {
                            if ((y_6662 as f64) >= c_6667) {
                                self.g_GT_6478.r().seti(i_6663, 1);;
                                { let t14 = self.g_GA_6479.get(); let t15 = i_6663; let t16 = self.f_clamp_2_0((((y_6662 as f64) - c_6667) / 4.0), 0, 1); t14.set(t15, t16); };
                            }
                        }
                    }
                }
                x_2_9708 = x_2_9708 + 1;
            }
            y_6662 = y_6662 + 1;
        }
    }

    fn f_fbm_947(&self, x_6651: f64, y_6652: f64, p_6653: i64) -> f64 {
        return (((self.f_pn_945_0(x_6651, y_6652, p_6653) * 0.56) + (self.f_pn_945_0(((x_6651 * 2.0) + 7.0), ((y_6652 * 2.0) + 3.0), (p_6653 * 2)) * 0.29)) + (self.f_pn_945_0(((x_6651 * 4.0) + 3.0), ((y_6652 * 4.0) + 9.0), (if ((p_6653 * 4) > 64) { 64 } else { (p_6653 * 4) })) * 0.15));
    }

    fn f_cmap_953(&self) -> R<S15> {
        return R::new(S15 { d_: JC::new((Ta::<f32>::new(((192 * 38) as f64))).fill(-1.0, f64::NAN, f64::NAN)), v_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(((192 * 38) as f64)), Ta::<f32>::new(((192 * 38) as f64)), Ta::<f32>::new(((192 * 38) as f64))])) });
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_sheet9_955(&self, f_6693: &FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + '_>) -> R<S15> {
        let mut m_6694: R<S15> = <R<S15>>::u();
        let mut x_6695: i64 = 0;
        let mut y_6696: i64 = 0;
        let mut i_6697: i64 = 0;
        let mut q_6698: [f64; 2] = <[f64; 2]>::u();
        let mut j_6699: i64 = 0;
        m_6694 = self.f_cmap_953();
        y_6696 = 0;;
        'l1: while (y_6696 < 38) {
            x_6695 = 0;;
            'l2: while (x_6695 < 192) {
                i_6697 = ((y_6696 * 192) + x_6695);;
                q_6698 = (f_6693.f())(self, (x_6695 as f64), (y_6696 as f64));;
                { let t0 = m_6694.d_.get(); let t1 = i_6697; let t2 = self.f_clamp_2_0(q_6698[0], (-1), 1); t0.set(t1, t2); };
                j_6699 = 0;;
                'l3: while (j_6699 < 3) {
                    { let t3 = (m_6694.v_.r().get(j_6699)); let t4 = i_6697; let t5 = self.f_clamp_2_2((q_6698[1] + (if (j_6699 == 1) { ((((y_6696 as f64) / 38.0) - 0.45) * 0.34) } else { 0.0 })), 0.02, 0.99); t3.set(t4, t5); };
                    j_6699 = j_6699 + 1;
                }
                x_6695 = x_6695 + 1;
            }
            y_6696 = y_6696 + 1;
        }
        return m_6694.clone();
    }

    fn f_smooth01_150_0(&self, p_1388: i64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0((((p_1388 as f64) - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_heap9_954(&self, m_6669: &R<S15>, E_6670: &Arr<[f64; 4]>, base_6671: f64, sd_6672: i64, wr_6673: i64, soft9_6674: f64, wv_6675: f64) -> R<S15> {
        let mut w_6676: i64 = 0;
        let mut n_6677: i64 = 0;
        let mut z_6678: Ta<f32> = <Ta<f32>>::u();
        let mut e_6679: Ta<f32> = <Ta<f32>>::u();
        let mut x_6680: i64 = 0;
        let mut y_6681: i64 = 0;
        let mut i_6682: i64 = 0;
        let mut j_6683: i64 = 0;
        let mut k9_6684: i64 = 0;
        let mut p_6685: [f64; 4] = <[f64; 4]>::u();
        let mut u_6686: f64 = f64::NAN;
        let mut v_6687: f64 = f64::NAN;
        let mut r_6688: f64 = f64::NAN;
        let mut a_6689: f64 = f64::NAN;
        let mut b_6690: f64 = f64::NAN;
        let mut q_6691: f64 = f64::NAN;
        let mut z2_6692: Ta<f32> = <Ta<f32>>::u();
        let mut y_2_9715: i64 = 0;
        let mut y_3_9716: i64 = 0;
        let mut x_3_9718: i64 = 0;
        let mut x_4_9719: i64 = 0;
        let mut a_3_9721: f64 = f64::NAN;
        let mut b_3_9723: f64 = f64::NAN;
        let mut i_3_9725: i64 = 0;
        let mut i_4_9726: i64 = 0;
        let mut j_3_9728: i64 = 0;
        let mut u_3_9731: f64 = f64::NAN;
        let mut v_3_9733: f64 = f64::NAN;
        let mut r_2_9734: f64 = f64::NAN;
        let mut r_4_9736: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9738: f64 = f64::NAN;
        let mut q_4_9739: f64 = f64::NAN;
        w_6676 = 192;
        n_6677 = (192 * 38);
        z_6678 = Ta::<f32>::new((n_6677 as f64));
        e_6679 = Ta::<f32>::new((n_6677 as f64));
        y_6681 = 0;;
        'l1: while (y_6681 < 38) {
            x_6680 = 0;;
            'l2: while (x_6680 < w_6676) {
                a_6689 = (((x_6680 as f64) + ((self.f_fbm_947((((x_6680 as f64) * 0.17) + (sd_6672 as f64)), (((y_6681 as f64) * 0.19) + (sd_6672 as f64)), 64) - 0.5) * (wr_6673 as f64))) + (((self.f_n2_946((((x_6680 as f64) * 0.42) + (sd_6672 as f64)), ((y_6681 as f64) * 0.46)) - 0.5) * (wr_6673 as f64)) * 0.42));;
                b_6690 = ((y_6681 as f64) + (((self.f_fbm_947(((((x_6680 as f64) * 0.15) + 9.0) + (sd_6672 as f64)), (((y_6681 as f64) * 0.2) + 5.0), 64) - 0.5) * (wr_6673 as f64)) * 0.8));;
                i_6682 = ((y_6681 * w_6676) + x_6680);;
                e_6679.seti(i_6682, (-1));;
                j_6683 = 0;;
                'l3: while (j_6683 < E_6670.len()) {
                    p_6685 = E_6670.get(j_6683);;
                    u_6686 = (a_6689 - p_6685[0]);;
                    if (u_6686 > ((w_6676 as f64) / 2.0)) {
                        u_6686 = (u_6686 - (w_6676 as f64));;
                    }
                    if (u_6686 < (((-w_6676) as f64) / 2.0)) {
                        u_6686 = (u_6686 + (w_6676 as f64));;
                    }
                    u_6686 = (u_6686 / p_6685[2]);;
                    v_6687 = ((b_6690 - p_6685[1]) / p_6685[3]);;
                    r_6688 = ((u_6686 * u_6686) + (v_6687 * v_6687));;
                    if (r_6688 < 1.0) {
                        q_6691 = (m::sqrt((1.0 - r_6688)) * m::min(p_6685[2], p_6685[3]));;
                        if ((q_6691 + { let t0 = f64::NAN; if tr(t0) { t0 } else { 0.0 } }) > z_6678.get(i_6682)) {
                            z_6678.set(i_6682, (q_6691 + { let t1 = f64::NAN; if tr(t1) { t1 } else { 0.0 } }));;
                        }
                    }
                    r_2_9734 = (((1.0 - m::sqrt(r_6688)) * m::min(p_6685[2], p_6685[3])) * soft9_6674);;
                    if (r_2_9734 > e_6679.get(i_6682)) {
                        e_6679.set(i_6682, r_2_9734);;
                    }
                    j_6683 = j_6683 + 1;
                }
                q_3_9738 = (((base_6671 - (y_6681 as f64)) + ((self.f_n2_946((((x_6680 as f64) * 0.12) + (sd_6672 as f64)), 3.0) - 0.5) * 1.6)) * 0.9);;
                if (q_3_9738 < e_6679.get(i_6682)) {
                    e_6679.set(i_6682, q_3_9738);;
                }
                x_6680 = x_6680 + 1;
            }
            y_6681 = y_6681 + 1;
        }
        k9_6684 = 0;;
        'l4: while (k9_6684 < 2) {
            z2_6692 = Ta::<f32>::new((n_6677 as f64));
            y_2_9715 = 0;;
            'l5: while (y_2_9715 < 38) {
                x_3_9718 = 0;;
                'l6: while (x_3_9718 < w_6676) {
                    i_3_9725 = ((y_2_9715 * w_6676) + x_3_9718);;
                    z2_6692.set(i_3_9725, ((((((z_6678.get(i_3_9725) * 2.0) + z_6678.getf((((y_2_9715 * w_6676) as f64) + (((x_3_9718 + 1) as f64) % (w_6676 as f64))))) + z_6678.getf((((y_2_9715 * w_6676) as f64) + ((((x_3_9718 + w_6676) - 1) as f64) % (w_6676 as f64))))) + z_6678.get((((38 - 1).min((y_2_9715 + 1)) * w_6676) + x_3_9718))) + z_6678.get(((0.max((y_2_9715 - 1)) * w_6676) + x_3_9718))) / 6.0));;
                    x_3_9718 = x_3_9718 + 1;
                }
                y_2_9715 = y_2_9715 + 1;
            }
            z_6678 = z2_6692.clone();;
            k9_6684 = k9_6684 + 1;
        }
        y_3_9716 = 0;;
        'l7: while (y_3_9716 < 38) {
            x_4_9719 = 0;;
            'l8: while (x_4_9719 < w_6676) {
                'c8: {
                    i_4_9726 = ((y_3_9716 * w_6676) + x_4_9719);;
                    if (e_6679.get(i_4_9726) <= m_6669.d_.r().get(i_4_9726)) {
                        break 'c8;
                    }
                    m_6669.d_.r().set(i_4_9726, m::min(1.0, e_6679.get(i_4_9726)));;
                    u_3_9731 = (z_6678.getf((((y_3_9716 * w_6676) as f64) + ((((x_4_9719 + w_6676) - 1) as f64) % (w_6676 as f64)))) - z_6678.getf((((y_3_9716 * w_6676) as f64) + (((x_4_9719 + 1) as f64) % (w_6676 as f64)))));;
                    v_3_9733 = (z_6678.get(((0.max((y_3_9716 - 1)) * w_6676) + x_4_9719)) - z_6678.get((((38 - 1).min((y_3_9716 + 1)) * w_6676) + x_4_9719)));;
                    q_4_9739 = m::sqrt((((u_3_9731 * u_3_9731) + (v_3_9733 * v_3_9733)) + 1.7));;
                    u_3_9731 = (u_3_9731 / q_4_9739);;
                    v_3_9733 = (v_3_9733 / q_4_9739);;
                    a_3_9721 = (1.3 / q_4_9739);;
                    j_3_9728 = 0;;
                    'l9: while (j_3_9728 < 3) {
                        r_4_9736 = self.g_LD_6495.get(j_3_9728);;
                        b_3_9723 = ((0.36 + (0.62 * (((u_3_9731 * r_4_9736[0]) + (v_3_9733 * r_4_9736[1])) + ((a_3_9721 * r_4_9736[2]) * 0.7)))) + ((self.f_fbm_947((((x_4_9719 as f64) * 0.09) + (sd_6672 as f64)), ((y_3_9716 as f64) * 0.12), 64) - 0.5) * 0.16));;
                        if (j_3_9728 != 1) {
                            b_3_9723 = (b_3_9723 - (0.42 * self.f_smooth01_150_0(y_3_9716, (base_6671 - { let t2 = wv_6675; if tr(t2) { t2 } else { 7.0 } }), base_6671)));;
                        } else {
                            b_3_9723 = (b_3_9723 - (0.1 * self.f_smooth01_150_0(y_3_9716, (base_6671 - 5.0), base_6671)));;
                        }
                        { let t3 = (m_6669.v_.r().get(j_3_9728)); let t4 = i_4_9726; let t5 = self.f_clamp_2_2(b_3_9723, 0.02, 0.99); t3.set(t4, t5); };
                        j_3_9728 = j_3_9728 + 1;
                    }
                }
                x_4_9719 = x_4_9719 + 1;
            }
            y_3_9716 = y_3_9716 + 1;
        }
        return m_6669.clone();
    }

    fn f_deck_959(&self, sx_6711: i64, sy_6712: f64, sl_6713: f64, lo_6714: f64, k9_6715: f64, sd_6716: i64) -> FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + 'static> {
        return { let sl_6713 = sl_6713.clone(); let sx_6711 = sx_6711.clone(); let sd_6716 = sd_6716.clone(); let sy_6712 = sy_6712.clone(); let lo_6714 = lo_6714.clone(); let k9_6715 = k9_6715.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6717: f64 = a0_; let mut y_6718: f64 = a1_;         let mut a_6719: f64 = f64::NAN;
        a_6719 = ((w_.f_pn_945_0(((((x_6717 + (y_6718 * sl_6713)) * (sx_6711 as f64)) / 192.0) + (sd_6716 as f64)), ((y_6718 * sy_6712) + (sd_6716 as f64)), sx_6711) * 0.62) + (w_.f_pn_945_0((((((x_6717 + (y_6718 * sl_6713)) * (sx_6711 as f64)) * 3.0) / 192.0) + 5.0), (((y_6718 * sy_6712) * 2.1) + (sd_6716 as f64)), (sx_6711 * 3)) * 0.38));
        return [1.0, ((lo_6714 + ((a_6719 - 0.5) * k9_6715)) + ((y_6718 / 38.0) * 0.16))];
 } }); FnV::of(r_) };
    }

    fn f_smooth01_150_1(&self, p_1388: f64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_pn_945_1(&self, x_6638: f64, y_6639: i64, p_6640: i64) -> f64 {
        let mut i_6641: i64 = 0;
        let mut j_6642: i64 = 0;
        let mut f_6643: f64 = f64::NAN;
        let mut g_6644: i64 = 0;
        let mut a_6645: f64 = f64::NAN;
        let mut b_6646: i64 = 0;
        let mut u_6647: f64 = f64::NAN;
        let mut v_6648: f64 = f64::NAN;
        let mut i_2_9704: f64 = f64::NAN;
        let mut j_2_9705: i64 = 0;
        let mut f_2_9706: f64 = f64::NAN;
        let mut g_2_9707: i64 = 0;
        i_6641 = i64f(m::floor(x_6638));
        j_6642 = y_6639;
        f_6643 = (x_6638 - (i_6641 as f64));
        g_6644 = (y_6639 - j_6642);
        f_2_9706 = ((f_6643 * f_6643) * (3.0 - (2.0 * f_6643)));;
        g_2_9707 = ((g_6644 * g_6644) * (3 - (2 * g_6644)));;
        i_2_9704 = ((((i_6641 as f64) % (p_6640 as f64)) + (p_6640 as f64)) % (p_6640 as f64));;
        a_6645 = ((i_2_9704 + 1.0) % (p_6640 as f64));;
        b_6646 = i32i(i32i((i32i((j_6642 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9705 = i32i(i32i((i32i(j_6642) & i32i(63))) << (6 & 31));;
        u_6647 = self.g_NV_6473.r().getf(((j_2_9705 as f64) + i_2_9704));
        v_6648 = self.g_NV_6473.r().getf(((b_6646 as f64) + i_2_9704));
        u_6647 = (u_6647 + ((self.g_NV_6473.r().getf(((j_2_9705 as f64) + a_6645)) - u_6647) * f_2_9706));;
        v_6648 = (v_6648 + ((self.g_NV_6473.r().getf(((b_6646 as f64) + a_6645)) - v_6648) * f_2_9706));;
        return (u_6647 + ((v_6648 - u_6647) * (g_2_9707 as f64)));
    }

    fn f_smooth01_150_2(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_skies9_956(&self) {
        let mut S6_6700: f64 = f64::NAN;
        if (self.g_CM_6493.len() != 0) {
            return;
        }
        S6_6700 = (192.0 / 64.0);
        {  let t0 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6702: f64 = a0_; let mut y_6703: f64 = a1_;         let mut a_6704: f64 = f64::NAN;
        let mut e_6705: f64 = f64::NAN;
        a_6704 = w_.f_fbm_947((((x_6702 + (y_6703 * 1.7)) * 8.0) / 192.0), ((y_6703 * 0.34) + 2.0), 8);
        e_6705 = m::min(m::min(1.0, (y_6703 / 4.0)), ((24.0 - y_6703) / 7.0));
        return [((((a_6704 - 0.58) * 3.2) * e_6705) - (1.0 - e_6705)), 0.86];
 } }); FnV::of(r_) }); self.g_CM_6493.set(0, t0); };
        {  let t1 = self.f_heap9_954(&self.f_heap9_954(&self.f_cmap_953(), &Arr::<[f64; 4]>::of(vec![[34.0, 24.0, 17.0, 6.0], [44.0, 19.0, 10.0, 8.4], [27.0, 22.0, 8.0, 6.0], [54.0, 23.0, 9.0, 5.0], [20.0, 26.0, 8.0, 3.4], [63.0, 26.0, 7.0, 2.6]]), 27.4, 11, 5, 0.8, f64::NAN), &Arr::<[f64; 4]>::of(vec![[118.0, 15.0, 22.0, 5.0], [128.0, 10.5, 12.0, 7.0], [108.0, 13.0, 9.0, 4.4], [140.0, 15.0, 12.0, 3.4], [100.0, 17.0, 8.0, 2.4]]), 18.0, 23, 5, 0.8, f64::NAN); self.g_CM_6493.set(1, t1); };
        {  let t2 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6706: f64 = a0_; let mut y_6707: f64 = a1_;         let mut q_6708: f64 = f64::NAN;
        let mut a_6709: f64 = f64::NAN;
        let mut e_6710: f64 = f64::NAN;
        q_6708 = (x_6706 + (y_6707 * 2.6));
        a_6709 = ((w_.f_pn_945_0(((q_6708 * 5.0) / 192.0), ((y_6707 * 0.26) + 7.0), 5) * 0.62) + (w_.f_pn_945_0((((q_6708 * 15.0) / 192.0) + 3.0), (y_6707 * 0.62), 15) * 0.38));
        e_6710 = m::min(1.0, ((27.0 - y_6707) / 8.0));
        return [((((a_6709 - 0.56) * 4.0) * e_6710) - (1.0 - e_6710)), (0.55 + ((a_6709 - 0.5) * 1.3))];
 } }); FnV::of(r_) }); self.g_CM_6493.set(2, t2); };
        {  let t3 = self.f_sheet9_955(&self.f_deck_959(4, 0.2, 1.4, 0.56, 0.95, 5)); self.g_CM_6493.set(3, t3); };
        {  let t4 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6720: f64 = a0_; let mut y_6721: f64 = a1_;         return [0.5, 0.7];
 } }); FnV::of(r_) }); self.g_CM_6493.set(4, t4); };
        {  let t5 = self.f_sheet9_955(&self.f_deck_959(5, 0.16, (-1.2), 0.42, 1.05, 21)); self.g_CM_6493.set(5, t5); };
        {  let t6 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6722: f64 = a0_; let mut y_6723: f64 = a1_;         let mut a_6724: f64 = f64::NAN;
        let mut b_6725: f64 = f64::NAN;
        a_6724 = w_.f_pn_945_0(((x_6722 * 6.0) / 192.0), ((y_6723 * 0.07) + 3.0), 6);
        b_6725 = w_.f_pn_945_0((((x_6722 * 17.0) / 192.0) + 2.0), ((y_6723 * 0.05) + 8.0), 17);
        return [1.0, (((0.36 + ((a_6724 - 0.5) * 0.8)) + (((b_6725 - 0.5) * 0.24) * w_.f_smooth01_150_1(y_6723, 8, 26))) + (0.2 * w_.f_smooth01_150_1(y_6723, 20, 36)))];
 } }); FnV::of(r_) }); self.g_CM_6493.set(6, t6); };
        {  let t7 = self.f_heap9_954(&self.f_cmap_953(), &Arr::<[f64; 4]>::of(vec![[96.0, 12.0, 30.0, 9.0], [84.0, 7.0, 14.0, 9.0], [108.0, 5.0, 17.0, 9.0], [124.0, 11.0, 15.0, 7.0], [68.0, 15.0, 12.0, 4.4], [140.0, 15.0, 12.0, 3.0]]), 20.0, 31, 6, 0.7, 9.0); self.g_CM_6493.set(7, t7); };
        {  let t8 = self.f_sheet9_955(&self.f_deck_959(3, 0.24, 1.8, 0.44, 0.8, 33)); self.g_CM_6493.set(8, t8); };
        {  let t9 = self.f_sheet9_955(&self.f_deck_959(3, 0.13, 2.0, 0.6, 0.72, 47)); self.g_CM_6493.set(9, t9); };
        {  let t10 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6726: f64 = a0_; let mut y_6727: f64 = a1_;         let mut a_6728: f64 = f64::NAN;
        let mut e_6729: f64 = f64::NAN;
        a_6728 = ((w_.f_pn_945_0((((x_6726 * 4.0) / 192.0) + 1.0), ((y_6727 * 0.5) + 3.0), 4) * 0.7) + (w_.f_pn_945_0(((x_6726 * 12.0) / 192.0), (y_6727 * 0.9), 12) * 0.3));
        e_6729 = (1.0 - (m::abs((y_6727 - 29.0)) / 5.0));
        return [((((a_6728 - 0.56) * 4.0) * e_6729) - m::max(0.0, (1.0 - (e_6729 * 2.0)))), 0.5];
 } }); FnV::of(r_) }); self.g_CM_6493.set(10, t10); };
        {  let t11 = self.f_sheet9_955(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6730: f64 = a0_; let mut y_6731: f64 = a1_;         let mut q_6732: f64 = f64::NAN;
        let mut hem_6733: f64 = f64::NAN;
        let mut u_6734: f64 = f64::NAN;
        let mut u2_6735: f64 = f64::NAN;
        let mut a_6736: f64 = f64::NAN;
        q_6732 = (m::abs((((x_6730 + 150.0) % 192.0) - 96.0)) / 96.0);
        hem_6733 = ((30.4 + ((w_.f_pn_945_1(((x_6730 * 32.0) / 192.0), 2, 32) - 0.5) * 1.6)) + ((w_.f_pn_945_1(((x_6730 * 64.0) / 192.0), 5, 64) - 0.5) * 2.6));
        u_6734 = ((y_6731 + (x_6730 * 0.22)) + ((w_.f_pn_945_0(((x_6730 * 4.0) / 192.0), (y_6731 * 0.1), 4) - 0.5) * 12.0));
        u2_6735 = ((y_6731 - (14.0 * m::sin((((x_6730 * 6.283185307179586) / 192.0) + 1.0)))) + ((w_.f_pn_945_0(((x_6730 * 4.0) / 192.0), (y_6731 * 0.1), 4) - 0.5) * 12.0));
        a_6736 = ((w_.f_pn_945_0((((x_6730 * 4.0) / 192.0) + 3.0), (u2_6735 * 0.13), 4) * 0.7) + (w_.f_pn_945_0((((x_6730 * 12.0) / 192.0) + 3.0), ((u2_6735 * 0.27) + 5.0), 12) * 0.3));
        return [((hem_6733 - y_6731) * 0.6), ((0.44 + ((a_6736 - 0.5) * 1.25)) - (0.2 * w_.f_smooth01_150_2(y_6731, (hem_6733 - 8.0), (hem_6733 - 1.0))))];
 } }); FnV::of(r_) }); self.g_CM_6493.set(11, t11); };
    }

    fn f_idn_589(&self, s_3736: Sym) -> f64 {
        let mut i_3737: i64 = 0;
        let mut h_3738: f64 = f64::NAN;
        h_3738 = 7.0;
        i_3737 = 0;;
        'l1: while (i_3737 < self.st.len(s_3736)) {
            h_3738 = (((h_3738 * 31.0) + self.st.code_at(s_3736, (i_3737 as f64))) % 9973.0);;
            i_3737 = i_3737 + 1;
        }
        return h_3738;
    }

    fn f_make_595(&self, c_3780: &R<S21>) -> R<S20> {
        let mut f_3781: R<S20> = <R<S20>>::u();
        f_3781 = R::new(S20 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(135)) { 1.0 } else { (if (c_3780.size_.get() == Sym(136)) { 0.66 } else { (if (c_3780.size_.get() == Sym(137)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_near_1034(&self, a_7487: f64, b_7488: f64, r_7489: f64) -> f64 {
        return (a_7487 + self.f_clamp_2_2((b_7488 - a_7487), (-r_7489), r_7489));
    }

    fn f_go_1036(&self, n_7501: Sym, to_7502: f64, r_7503: f64, d_7504: f64, fresh_7493: bool, S_7491: &R<S6>, dt_7497: f64) {
        if fresh_7493 {
            S_7491.ds(n_7501, to_7502);;
        } else {
            if (S_7491.d[2].get() > d_7504) {
                { let t0 = n_7501; let t1 = self.f_near_1034(S_7491.dg(n_7501), to_7502, (r_7503 * dt_7497)); S_7491.ds(t0, t1); };
            }
        }
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_hs_588_0(&self, a_3733: f64, b_3734: i64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + ((b_3734 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_deal_597(&self, b_3794: i64, K_3786: i64, id_3782: f64) -> Arr<f64> {
        let mut i_3795: i64 = 0;
        let mut j_3796: i64 = 0;
        let mut v_3797: f64 = f64::NAN;
        let mut o_3798: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8757: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8757 = (K_3786 - 1);;
        'l2: while (i_2_8757 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8757) * ((i_2_8757 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8757);;
            o_3798.set(i_2_8757, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8757 = i_2_8757 - 1;
        }
        return o_3798.clone();
    }

    fn f_hs_588_1(&self, a_3733: f64, b_3734: f64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + (b_3734 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_pick_596(&self, id_3782: f64, n_3783: f64, only_3784: Sym) -> f64 {
        let mut L_3785: Sym = Sym(0);
        let mut K_3786: i64 = 0;
        let mut b_3787: i64 = 0;
        let mut i_3788: i64 = 0;
        let mut o_3789: Arr<f64> = <Arr<f64>>::u();
        let mut p_3790: f64 = f64::NAN;
        let mut v_3791: Sym = Sym(0);
        let mut V_3792: Arr<f64> = <Arr<f64>>::u();
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(149) } };
        K_3786 = self.st.len(L_3785);
        b_3787 = i64f(m::floor((n_3783 / (K_3786 as f64))));
        V_3792 = Arr::<f64>::of(vec![]);
        o_3789 = (if (K_3786 == 2) { Arr::<f64>::of(vec![(id_3782 % 2.0), (1.0 - (id_3782 % 2.0))]) } else { self.f_deal_597(b_3787, K_3786, id_3782) });;
        if ((K_3786 > 2) && (b_3787 > 0)) {
            p_3790 = (self.f_deal_597((b_3787 - 1), K_3786, id_3782)).get((K_3786 - 1));;
            if same(o_3789.get(0), p_3790) {
                o_3789.set(0, o_3789.get(1));;
                o_3789.set(1, p_3790);;
            }
        }
        v_3791 = self.st.char_at(L_3785, o_3789.getf((n_3783 - ((b_3787 * K_3786) as f64))));;
        i_3788 = 0;;
        'l1: while (i_3788 < 11) {
            if (self.st.char_at(self.g_DATA_3700.at(i_3788).n_.get(), 0.0) == v_3791) {
                let _ = V_3792.push((i_3788 as f64));
            }
            i_3788 = i_3788 + 1;
        }
        return V_3792.clone().getf((((b_3787 + i64f(m::floor((self.f_hs_588_1(id_3782, self.st.code_at(v_3791, 0.0)) * (V_3792.len() as f64))))) as f64) % (V_3792.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_nz_591(&self, x_3742: f64, y_3743: f64) -> f64 {
        let l_g_NZ_3706 = self.g_NZ_3706.sl();
        let mut i_3744: i64 = 0;
        let mut j_3745: i64 = 0;
        let mut f_3746: f64 = f64::NAN;
        let mut g_3747: f64 = f64::NAN;
        let mut a_3748: i64 = 0;
        let mut b_3749: i64 = 0;
        let mut j_2_8741: i64 = 0;
        let mut f_2_8742: f64 = f64::NAN;
        let mut g_2_8743: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8742 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8743 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8741 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8742)) + (l_g_NZ_3706.get((a_3748 + j_2_8741)) * f_2_8742)) * (1.0 - g_2_8743)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8742)) + (l_g_NZ_3706.get((b_3749 + j_2_8741)) * f_2_8742)) * g_2_8743));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S20>) {
        let mut k_3800: R<S2> = <R<S2>>::u();
        let mut M_3801: R<S1> = <R<S1>>::u();
        let mut v1_3802: f64 = f64::NAN;
        let mut v2_3803: f64 = f64::NAN;
        let mut v3_3804: f64 = f64::NAN;
        let mut u_3805: f64 = f64::NAN;
        let mut sx_3806: f64 = f64::NAN;
        let mut sy_3807: f64 = f64::NAN;
        let mut w_3808: i64 = 0;
        let mut h_3809: i64 = 0;
        let mut s_3810: i64 = 0;
        let mut fl_3811: bool = false;
        let mut x_3812: i64 = 0;
        let mut y_3813: i64 = 0;
        let mut i_3814: i64 = 0;
        let mut j_3815: i64 = 0;
        let mut a_3816: f64 = f64::NAN;
        let mut b_3817: f64 = f64::NAN;
        let mut c_3818: f64 = f64::NAN;
        let mut d_3819: f64 = f64::NAN;
        let mut e_3820: f64 = f64::NAN;
        let mut g_3821: i64 = 0;
        let mut p_3822: f64 = f64::NAN;
        let mut q_3823: f64 = f64::NAN;
        let mut A_3824: Ta<f32> = <Ta<f32>>::u();
        let mut H_3825: Ta<f32> = <Ta<f32>>::u();
        let mut U_3826: Ta<f32> = <Ta<f32>>::u();
        let mut m_3827: R<S22> = <R<S22>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8760: i64 = 0;
        let mut y_3_8761: i64 = 0;
        let mut y_4_8762: i64 = 0;
        let mut y_5_8763: i64 = 0;
        let mut y_6_8764: i64 = 0;
        let mut x_3_8766: i64 = 0;
        let mut x_4_8767: i64 = 0;
        let mut x_5_8768: i64 = 0;
        let mut d_3_8770: f64 = f64::NAN;
        let mut c_3_8772: i64 = 0;
        let mut c_4_8773: i64 = 0;
        let mut c_5_8774: i64 = 0;
        let mut b_3_8776: f64 = f64::NAN;
        let mut a_3_8778: f64 = f64::NAN;
        let mut a_4_8779: f64 = f64::NAN;
        let mut i_3_8781: i64 = 0;
        let mut i_4_8782: i64 = 0;
        let mut i_5_8783: i64 = 0;
        let mut p_3_8785: i64 = 0;
        let mut p_4_8786: f64 = f64::NAN;
        let mut j_3_8788: i64 = 0;
        let mut j_4_8789: i64 = 0;
        let mut q_3_8791: i64 = 0;
        let mut q_4_8792: f64 = f64::NAN;
        let mut g_3_8794: i64 = 0;
        let mut g_4_8795: f64 = f64::NAN;
        let mut g_5_8796: f64 = f64::NAN;
        let mut g_6_8797: f64 = f64::NAN;
        let mut g_7_8798: f64 = f64::NAN;
        let mut g_8_8799: f64 = f64::NAN;
        let mut e_3_8801: f64 = f64::NAN;
        let mut e_4_8802: R<S23> = <R<S23>>::u();
        let mut hi_3_8805: f64 = f64::NAN;
        let mut lo_3_8807: f64 = f64::NAN;
        k_3800 = self.g_DATA_3700.getf(f_3799.kind_.get());
        M_3801 = self.f_open_592(f_3799.kind_.get());
        v1_3802 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 1);
        v2_3803 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 2);
        v3_3804 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 4);
        sx_3806 = ((if tr(k_3800.c_.get()) { f_3799.sx_.get() } else { f_3799.sa_.get() }) * (1.0 + (0.07 * v1_3802)));
        sy_3807 = (f_3799.sy_.get() * (0.95 + (0.07 * v2_3803)));
        w_3808 = i64f(m::ceil((148.0 * sx_3806)));
        h_3809 = i64f(m::ceil((40.0 * sy_3807)));
        s_3810 = (w_3808 + 2);
        fl_3811 = (f_3799.light_.get() > 0.0);
        A_3824 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        H_3825 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        U_3826 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        cw_3828 = (f_3799.x1_.get() - f_3799.x0_.get());
        y_3813 = 0;;
        'l1: while (y_3813 < h_3809) {
            x_3812 = 0;;
            'l2: while (x_3812 < w_3808) {
                a_3816 = { let a_ = { let a_ = { let a_ = 0.0; d_3819 = a_; a_ }; c_3818 = a_; a_ }; b_3817 = a_; a_ };;
                i_3814 = i64f(m::floor(((y_3813 as f64) / sy_3807)));;
                'l3: loop {
                    p_3822 = (m::min(((i_3814 + 1) as f64), (((y_3813 + 1) as f64) / sy_3807)) - m::max((i_3814 as f64), ((y_3813 as f64) / sy_3807)));;
                    if ((i_3814 < 40) && (p_3822 > 0.0)) {
                        j_3815 = i64f(m::floor(((x_3812 as f64) / sx_3806)));;
                        'l4: loop {
                            q_3823 = (m::min(((j_3815 + 1) as f64), (((x_3812 + 1) as f64) / sx_3806)) - m::max((j_3815 as f64), ((x_3812 as f64) / sx_3806)));;
                            if ((j_3815 < 148) && (q_3823 > 0.0)) {
                                g_3821 = ((i_3814 * 148) + (if fl_3811 { ((148 - 1) - j_3815) } else { j_3815 }));;
                                e_3820 = (((p_3822 * q_3823) * (M_3801.A_.r().geti(g_3821) as f64)) / 3.0);;
                                a_3816 = (a_3816 + e_3820);;
                                b_3817 = (b_3817 + (e_3820 * (M_3801.H_.r().geti(g_3821) as f64)));;
                                c_3818 = (c_3818 + (e_3820 * (M_3801.U_.r().geti(g_3821) as f64)));;
                                d_3819 = (d_3819 + (p_3822 * q_3823));;
                            }
                            j_3815 = j_3815 + 1;
                            if !(((j_3815 as f64) < (((x_3812 + 1) as f64) / sx_3806))) { break; }
                        }
                    }
                    i_3814 = i_3814 + 1;
                    if !(((i_3814 as f64) < (((y_3813 + 1) as f64) / sy_3807))) { break; }
                }
                g_3_8794 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8794, (a_3816 / d_3819));;
                    H_3825.set(g_3_8794, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8794, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8801 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8801 > 1.01) {
            i_3_8781 = 0;;
            'l5: while (i_3_8781 < A_3824.len()) {
                { let t0 = i_3_8781; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8781) - 0.45) * e_3_8801)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8781; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8781) - 0.4) * e_3_8801)), 0, 1); U_3826.set(t2, t3); };
                i_3_8781 = i_3_8781 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S22 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8766 = 0;;
        'l6: while (x_3_8766 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8766; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8766; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8760 = 0;;
            'l7: while (y_2_8760 < h_3809) {
                if (A_3824.get(((((y_2_8760 + 1) * s_3810) + x_3_8766) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8766) < 0) {
                        m_3827.ty_.r().seti(x_3_8766, y_2_8760);;
                    }
                    m_3827.by_.r().seti(x_3_8766, y_2_8760);;
                }
                y_2_8760 = y_2_8760 + 1;
            }
            x_3_8766 = x_3_8766 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8782 = 0;;
        'l8: while (i_4_8782 < 2) {
            c_3_8772 = 0;; y_3_8761 = 1;;
            'l9: while (y_3_8761 <= h_3809) {
                if (A_3824.get(((y_3_8761 * s_3810) + (if (i_4_8782 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8772 = c_3_8772 + 1;
                }
                y_3_8761 = y_3_8761 + 1;
            }
            q_3_8791 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8782; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8772 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8772 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8802 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8791 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8791 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8791 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8791 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8802.clone());
            d_3_8770 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8782 * 40) as f64));;
            x_4_8767 = 0;;
            'l10: while (x_4_8767 < q_3_8791) {
                u_3805 = (((x_4_8767 as f64) + 0.5) / (q_3_8791 as f64));;
                j_3_8788 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8767 as f64) * 1.35)))));;
                if (i_4_8782 != 0) {
                    j_3_8788 = ((w_3808 - 1) - j_3_8788);;
                }
                g_4_8795 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8778 = self.f_cl_590_1((m::pow(g_4_8795, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8767 as f64) * 0.17) / sx_3806) + d_3_8770), 3.0) * 2.0) + self.f_nz_591(((((x_4_8767 as f64) * 0.45) / sx_3806) + d_3_8770), 9.0))))), 0.05, 1);;
                a_4_8779 = (1.0 - ((1.0 - a_3_8778) * m::min(1.0, ((x_4_8767 as f64) / 3.0))));;
                b_3_8776 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8767 as f64) * 0.09) / sx_3806) + d_3_8770), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8762 = (h_3809 - 1);;
                'l11: while (y_4_8762 >= 0) {
                    if (A_3824.get(((((y_4_8762 + 1) * s_3810) + j_3_8788) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8762 as f64);;
                        }
                        lo_3829 = (y_4_8762 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8762 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8762 = y_4_8762 - 1;
                }
                if ((x_4_8767 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8767 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8802.m_.r().set(x_4_8767, (0.85 * m::min(1.0, (((x_4_8767 + 1) as f64) / 4.0))));;
                y_5_8763 = 0;;
                'l12: while (y_5_8763 < h_3809) {
                    'c12: {
                        g_5_8796 = (b_3_8776 + ((((y_5_8763 as f64) + 0.5) - b_3_8776) / (if ((y_5_8763 as f64) < b_3_8776) { a_4_8779 } else { (0.2 + (0.8 * a_4_8779)) })));;
                        p_3_8785 = i64f(m::floor(g_5_8796));;
                        if (((p_3_8785 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8785 > (-5))) {
                            p_3_8785 = 0;;
                        }
                        c_4_8773 = ((y_5_8763 * q_3_8791) + x_4_8767);;
                        if ((p_3_8785 < 0) || (p_3_8785 >= h_3809)) {
                            e_4_8802.k_.r().seti(c_4_8773, 0);;
                            break 'c12;
                        }
                        e_4_8802.p_.r().seti(c_4_8773, ((p_3_8785 * w_3808) + j_3_8788));;
                        g_6_8797 = ((0.5 + (self.f_nz_591((((((x_4_8767 as f64) * 0.1) / sx_3806) + ((y_5_8763 as f64) * 0.05)) + d_3_8770), ((((y_5_8763 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8767 as f64) * 0.31) / sx_3806) + d_3_8770), ((((y_5_8763 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8802.k_.get(); let t15 = c_4_8773; let t16 = self.f_cl_590_0((((g_6_8797 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8785 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8802.k_.get(); let t18 = c_4_8773; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8767 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8798 = self.f_cl_590_0((((p_3_8785 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8802.v_.get(); let t22 = c_4_8773; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8798)) + (0.4 * self.f_nz_591(((((x_4_8767 as f64) * 0.13) / sx_3806) + d_3_8770), ((((y_5_8763 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8782 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8763 = y_5_8763 + 1;
                }
                x_4_8767 = x_4_8767 + 1;
            }
            i_4_8782 = i_4_8782 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8783 = 0;;
        'l13: while (i_5_8783 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8783)) {
                y_6_8764 = 0;;
                'l14: while (y_6_8764 < h_3809) {
                    'c14: {
                        x_5_8768 = 0;;
                        'l15: while ((x_5_8768 < w_3808) && (A_3824.get((((y_6_8764 + 1) * s_3810) + (if (i_5_8783 != 0) { (w_3808 - x_5_8768) } else { (x_5_8768 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8764 * w_3808) + (if (i_5_8783 != 0) { ((w_3808 - 1) - x_5_8768) } else { x_5_8768 })), 1);;
                            x_5_8768 = x_5_8768 + 1;
                        }
                        if (x_5_8768 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8789 = 0;;
                        'l16: while ((j_4_8789 < 26) && ((x_5_8768 + j_4_8789) < w_3808)) {
                            c_5_8774 = (if (i_5_8783 != 0) { (((w_3808 - 1) - x_5_8768) - j_4_8789) } else { (x_5_8768 + j_4_8789) });;
                            g_8_8799 = ((0.45 + (self.f_nz_591(((((c_5_8774 as f64) * 0.09) / sx_3806) + ((i_5_8783 * 40) as f64)), ((((y_6_8764 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8774 as f64) * 0.3) / sx_3806), ((((y_6_8764 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8764 * w_3808) + c_5_8774); let t26 = m::max(m_3827.F_.r().get(((y_6_8764 * w_3808) + c_5_8774)), (1.0 - self.f_cl_590_0((((j_4_8789 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8799, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8764 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8774 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8764 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8789 = j_4_8789 + 1;
                        }
                    }
                    y_6_8764 = y_6_8764 + 1;
                }
            }
            i_5_8783 = i_5_8783 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8786 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8792 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8786) + (((v3_3804 - 0.5) * q_4_8792) * 0.4)));;
        lo_3_8807 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8805 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8807 = { let a_ = f_3799.rest_.get(); hi_3_8805 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8807, hi_3_8805))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S20>, w_3834: f64, t_3835: f64) -> R<S20> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S22> = <R<S22>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8808: f64 = f64::NAN;
        let mut p_2_8809: i64 = 0;
        let mut p_3_8810: f64 = f64::NAN;
        let mut p_4_8811: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8812: i64 = 0;
        let mut a_3_8813: f64 = f64::NAN;
        let mut u_2_8814: f64 = f64::NAN;
        let mut u_3_8815: f64 = f64::NAN;
        let mut u_4_8816: f64 = f64::NAN;
        let mut i_3_8818: i64 = 0;
        let mut k_3_8820: f64 = f64::NAN;
        let mut k_4_8821: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8808 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8808 < 0.004) {
                f_3833.born_.set(1.0);;
                return f_3833.clone();
            }
            f_3833.on_.set(1.0);;
            {  let t3 = f_3833.storm_.get(); let n_ = t3 + 1.0; f_3833.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3833.id_.get(), f_3833.storm_.get(), f_3833.only_.get()); f_3833.kind_.set(t4); };
            f_3833.side_.set(1.0);;
            f_3833.clk_.set(1e-9);;
            f_3833.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3833.id_.get(), f_3833.storm_.get()) * 1.6)); f_3833.tb_.set(t5); };
            f_3833.ub_.set(9.01);;
            f_3833.bid_.set(-1.0);;
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8808) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8808);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8808);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8808 < 0.004)) {
            f_3833.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3833.bolt_.set(t7); t7 }; f_3833.flash_.set(t6); };
            return f_3833.clone();
        }
        f_3833.sl_.set(u_3837);;
        if (u_3837 == 0.0) {
            f_3833.side_.set(-1.0);;
        }
        n_3844 = (f_3833.from_.get() * f_3833.side_.get());;
        f_3833.X_.set(((f_3833.rest_.get() + (if (n_3844 < 0.0) { ((-u_3837) * ((((f_3833.rest_.get() + m_3841.w_.get()) + m_3841.L_.r().get(1)) - f_3833.x0_.get()) + 1.0)) } else { (u_3837 * (((f_3833.x1_.get() - f_3833.rest_.get()) + m_3841.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3837) * 1.8) * m::sin(((t_3835 * 0.045) + f_3833.id_.get())))));;
        if ((w_2_8808 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8808 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8812 = 0;;
            'l1: while (a_2_8812 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8812 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8809 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8809 > 0) && ((p_2_8809 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8809) - m_3841.ty_.r().geti(p_2_8809)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8812 = a_2_8812 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8810 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8810) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8810) as f64)) + (((m_3841.by_.r().getif(p_3_8810) - m_3841.ty_.r().getif(p_3_8810)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8813 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8811 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8811 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8818 = 0;;
            'l2: while (i_3_8818 < p_4_8811.len()) {
                'c2: {
                    u_2_8814 = (f_3833.ub_.get() - p_4_8811.at(i_3_8818)[0]);;
                    if (u_2_8814 < 0.0) {
                        break 'c2;
                    }
                    u_3_8815 = ((if (u_2_8814 < 0.07) { (u_2_8814 / 0.07) } else { m::exp(((-(u_2_8814 - 0.07)) * 4.2)) }) * p_4_8811.at(i_3_8818)[1]);;
                    if (u_3_8815 >= a_3_8813) {
                        a_3_8813 = u_3_8815;;
                        {  let t16 = ((if (((i_3_8818 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8818) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8818 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8818 = i_3_8818 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8816 = ((f_3833.ub_.get() - p_4_8811.at(1)[0]) - 0.03);;
                k_3_8820 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8816 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8816 < k_3_8820) { 1.0 } else { m::exp(((-(u_4_8816 - k_3_8820)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8821 = (self.f_cl_590_0(((w_2_8808 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8813 < 0.02) { 1e-9 } else { (a_3_8813 * k_4_8821) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8821)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_clock_1035(&self, k_7490: &R<S9>, S_7491: &R<S6>, on_7492: f64, fresh_7493: bool) {
        let mut i_7494: i64 = 0;
        let mut e_7495: f64 = f64::NAN;
        let mut w_7496: Ta<f64> = <Ta<f64>>::u();
        let mut dt_7497: f64 = f64::NAN;
        let mut td_7498: i64 = 0;
        let mut z_7499: f64 = f64::NAN;
        let mut i_2_10120: i64 = 0;
        let mut i_3_10121: i64 = 0;
        let mut i_4_10122: i64 = 0;
        let mut i_5_10123: f64 = f64::NAN;
        e_7495 = (1.0 - m::exp(((-k_7490.dt_.get()) * 0.5)));
        w_7496 = S_7491.w_.get();
        dt_7497 = k_7490.dt_.get();
        z_7499 = 0.0;
        i_7494 = 0;;
        'l1: while (i_7494 < 12) {
            { let t0 = S_7491.v_.get(); let t1 = i_7494; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7494 as f64) == on_7492) { 1 } else { 0 }) as f64) - S_7491.v_.r().get(i_7494)) * e_7495)); t0.set(t1, t3);  };
            { let t4 = i_7494; let t5 = w_7496.get(t4); let t6 = (t5 + ((S_7491.v_.r().get(i_7494) - w_7496.get(i_7494)) * e_7495)); w_7496.set(t4, t6);  };
            if ((w_7496.get(i_7494) < 0.0015) && ((i_7494 as f64) != on_7492)) {
                w_7496.seti(i_7494, 0);;
            }
            z_7499 = (z_7499 + w_7496.get(i_7494));;
            i_7494 = i_7494 + 1;
        }
        i_2_10120 = 0;;
        'l2: while (i_2_10120 < 12) {
            { let t7 = i_2_10120; let t8 = w_7496.get(t7); let t9 = (t8 / z_7499); w_7496.set(t7, t9);  };
            i_2_10120 = i_2_10120 + 1;
        }
        {  let t10 = S_7491.d[4].get(); let t11 = (t10 + ((k_7490.el_.get() - S_7491.d[4].get()) * (1.0 - m::exp(((-dt_7497) * 0.35))))); S_7491.d[4].set(t11);  };
        k_7490.el_.set(S_7491.d[4].get());;
        td_7498 = (if (k_7490.el_.get() > (if (S_7491.d[1].get() == 0.0) { 0.32 } else { 0.4 })) { 0 } else { (if (k_7490.el_.get() > (if (S_7491.d[1].get() == 2.0) { (-0.08) } else { (-0.16) })) { 1 } else { 2 }) });;
        if ((td_7498 as f64) != S_7491.d[1].get()) {
            S_7491.d[1].set((td_7498 as f64));;
            S_7491.d[3].set(0.0);;
        }
        {  let t12 = self.f_clamp_2_0(((k_7490.el_.get() - 0.12) / 0.5), 0, 1); k_7490.dw_.set(t12); };
        if (k_7490.dw_.get() > 0.996) {
            k_7490.dw_.set(1.0);;
        }
        if (k_7490.dw_.get() < 0.004) {
            k_7490.dw_.set(0.0);;
        }
        {  let t13 = (if (k_7490.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7490.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7490.nW_.set(t13); };
        if (k_7490.nW_.get() > 0.996) {
            k_7490.nW_.set(1.0);;
        }
        k_7490.uW_.set(((1.0 - k_7490.dw_.get()) - k_7490.nW_.get()));;
        self.f_go_1036(Sym(138), self.g_COV_6614.getf(on_7492), 0.085, (if ((on_7492 > 6.0) && (on_7492 < 10.0)) { 5.0 } else { 2.5 }), fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(139), self.g_FWS_6615.getf(on_7492), 0.09, 4.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(140), self.g_WET_6616.getf(on_7492), 0.1, 4.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(141), self.g_WIN_6617.getf(on_7492), 0.15, 0.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(142), self.g_RGH_6623.getf(on_7492), 0.09, 0.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(143), self.g_ICE_6620.getf(on_7492), 0.09, 5.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(144), self.g_DRP_6619.getf(on_7492), 0.12, 4.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(145), ((if (on_7492 == 7.0) { 1 } else { 0 }) as f64), (if (on_7492 == 7.0) { 0.12 } else { 0.09 }), (if (on_7492 == 7.0) { 5.0 } else { 1.5 }), fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(146), ((if (on_7492 == 4.0) { 1 } else { 0 }) as f64), 0.13, 0.5, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(147), (if (td_7498 > 0) { 1.0 } else { self.g_LMP_6618.getf(on_7492) }), 0.4, 2.0, fresh_7493, &S_7491, dt_7497);
        self.f_go_1036(Sym(148), ((if (td_7498 == 2) { 1 } else { 0 }) as f64), 0.5, 0.0, fresh_7493, &S_7491, dt_7497);
        {  let t14 = S_7491.d[16].get(); let t15 = (t14 + (dt_7497 * (0.12 + (S_7491.d[8].get() * 0.9)))); S_7491.d[16].set(t15);  };
        {  let t16 = S_7491.d[17].get(); let t17 = (t16 + (dt_7497 * (0.55 + (S_7491.d[8].get() * 1.5)))); S_7491.d[17].set(t17);  };
        {  let t18 = S_7491.d[18].get(); let t19 = (t18 + (dt_7497 * (0.8 + m::min(1.0, S_7491.d[8].get())))); S_7491.d[18].set(t19);  };
        {  let t20 = S_7491.d[19].get(); let t21 = (t20 + (dt_7497 * (0.22 + (S_7491.d[9].get() * 0.9)))); S_7491.d[19].set(t21);  };
        S_7491.d[21].set(((0.2 * m::min(1.0, (S_7491.d[8].get() * 5.0))) + ((S_7491.d[8].get() * 1.7) * ((0.75 + (0.35 * m::sin((k_7490.t_.get() * 0.6)))) + (0.14 * m::sin((k_7490.t_.get() * 1.3)))))));;
        {  let t22 = S_7491.d[22].get(); let t23 = (t22 - (dt_7497 * 4.6)); S_7491.d[22].set(t23);  };
        if (S_7491.d[22].get() < 34.0) {
            {  let t24 = S_7491.d[22].get(); let t25 = (t24 + 66.0); S_7491.d[22].set(t25);  };
        }
        {  let t26 = S_7491.d[35].get(); let t27 = (t26 + dt_7497); S_7491.d[35].set(t27);  };
        {  let t28 = S_7491.d[20].get(); let t29 = (t28 + dt_7497); S_7491.d[20].set(t29);  };
        if (S_7491.d[20].get() > ((if (S_7491.d[8].get() > 0.6) { 9 } else { 16 }) as f64)) {
            S_7491.d[20].set((-0.3));;
        }
        i_3_10121 = 0;;
        'l3: while (i_3_10121 < 12) {
            { let t30 = S_7491.cx_.get(); let t31 = i_3_10121; let t32 = t30.get(t31); let t33 = (t32 + (dt_7497 * self.g_CDF_6512.get(i_3_10121))); t30.set(t31, t33);  };
            i_3_10121 = i_3_10121 + 1;
        }
        {  let t34 = self.f_smooth01_150_2(w_7496.get(8), 0.02, 0.6); k_7490.sl_.set(t34); };
        k_7490.clr_.set(0.0);;
        k_7490.shade_.set(0.0);;
        i_4_10122 = 0;;
        'l4: while (i_4_10122 < 12) {
            {  let t35 = k_7490.clr_.get(); let t36 = (t35 + (w_7496.get(i_4_10122) * self.g_CLR_6621.get(i_4_10122))); k_7490.clr_.set(t36);  };
            {  let t37 = k_7490.shade_.get(); let t38 = (t37 + (w_7496.get(i_4_10122) * self.g_SHD_6622.get(i_4_10122))); k_7490.shade_.set(t38);  };
            i_4_10122 = i_4_10122 + 1;
        }
        {  let t39 = k_7490.shade_.get(); let t40 = (t39 * (1.0 - (0.4 * k_7490.nW_.get()))); k_7490.shade_.set(t40);  };
        k_7490.sun_.set(((k_7490.uW_.get() * k_7490.clr_.get()) * (1.0 - (w_7496.get(1) * 0.1))));;
        k_7490.moon_.set((k_7490.nW_.get() * k_7490.clr_.get()));;
        let _ = self.f_step_599(&S_7491.sf9_.get(), self.f_smooth01_150_2(w_7496.get(10), 0.03, 0.9), k_7490.t_.get());
        i_5_10123 = (1.0 - self.f_smooth01_150_2(m::max(w_7496.get(10), (if tr(S_7491.sf9_.r().on_.get()) { (1.0 - S_7491.sf9_.r().u_.get()) } else { 0.0 })), 0.04, 0.5));;
        {  let t41 = k_7490.sun_.get(); let t42 = (t41 * i_5_10123); k_7490.sun_.set(t42);  };
        {  let t43 = k_7490.moon_.get(); let t44 = (t43 * i_5_10123); k_7490.moon_.set(t44);  };
    }

    fn f_tints_965(&self, k_6737: &R<S9>, w_6738: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_6739: i64 = 0;
        let mut j_6740: i64 = 0;
        let mut n_6741: i64 = 0;
        let mut q_6742: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6743: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6744: [f64; 3] = <[f64; 3]>::u();
        let mut b_6745: [f64; 3] = <[f64; 3]>::u();
        let mut c_6746: [f64; 3] = <[f64; 3]>::u();
        Q_6743 = Arr::<Arr<f64>>::of(vec![]);
        j_6740 = 0;;
        'l1: while (j_6740 < 14) {
            q_6742 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 1e-7; q_6742.set(2, t2); t2 }; q_6742.set(1, t1); t1 }; q_6742.set(0, t0); };
            i_6739 = 0;;
            'l2: while (i_6739 < 12) {
                if (w_6738.get(i_6739) > 0.002) {
                    a_6744 = self.g_PD_6466.at(i_6739).get(j_6740);;
                    b_6745 = self.g_PU_6467.at(i_6739).get(j_6740);;
                    c_6746 = self.g_PN_6468.at(i_6739).get(j_6740);;
                    n_6741 = 0;;
                    'l3: while (n_6741 < 3) {
                        { let t3 = n_6741; let t4 = q_6742.get(t3); let t5 = (t4 + (w_6738.get(i_6739) * (((vg(&a_6744, n_6741) * k_6737.dw_.get()) + (vg(&b_6745, n_6741) * k_6737.uW_.get())) + (vg(&c_6746, n_6741) * k_6737.nW_.get())))); q_6742.set(t3, t5);  };
                        n_6741 = n_6741 + 1;
                    }
                }
                i_6739 = i_6739 + 1;
            }
            Q_6743.set(j_6740, q_6742.clone());;
            j_6740 = j_6740 + 1;
        }
        return Q_6743.clone();
    }

    fn f_mix_615(&self, a_4139: &Arr<f64>, b_4140: &Arr<f64>, t_4141: f64) -> Arr<f64> {
        let mut a_4139 = a_4139.clone();
        let mut b_4140 = b_4140.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4139.get(0) + ((b_4140.get(0) - a_4139.get(0)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(1) + ((b_4140.get(1) - a_4139.get(1)) * t_4141)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4139.get(2) + ((b_4140.get(2) - a_4139.get(2)) * t_4141)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4199: &R<S9>, d_4200: &Arr<f64>, u_4201: &Arr<f64>, n_4202: &Arr<f64>) -> Arr<f64> {
        return (if (k_4199.el_.get() >= 0.12) { self.f_mix_615(&u_4201, &d_4200, self.f_clamp_2_0(((k_4199.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4202, &u_4201, self.f_clamp_2_0(((k_4199.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_nq_967(&self, k_6754: &R<S9>, h_6755: &Arr<f64>) -> Arr<f64> {
        let mut q_6756: Arr<f64> = <Arr<f64>>::u();
        let mut c_6757: Arr<f64> = <Arr<f64>>::u();
        let mut v_6758: i64 = 0;
        let mut l_6759: f64 = f64::NAN;
        let mut q_2_9754: Arr<f64> = <Arr<f64>>::u();
        q_6756 = k_6754.tc_.r().get(ckey(&h_6755.clone().slice(f64::NAN, f64::NAN).arr3()));
        l_6759 = k_6754.wl_.get();
        if (q_6756.clone().some() && (l_6759 == 0.0)) {
            return q_6756.clone();
        }
        c_6757 = self.f_C_1(&h_6755);;
        q_2_9754 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        v_6758 = 0;;
        'l1: while (v_6758 < 3) {
            q_2_9754.set(v_6758, ((c_6757.get(v_6758) * k_6754.M_.r().get(v_6758)) + k_6754.A_.r().get(v_6758)));;
            if (l_6759 > 0.0) {
                { let t0 = v_6758; let t1 = q_2_9754.get(t0); let t2 = (t1 + ((((c_6757.get(v_6758) * vg(&self.g_WARM_6502, v_6758)) + 8.0) - q_2_9754.get(v_6758)) * l_6759)); q_2_9754.set(t0, t2);  };
            }
            q_2_9754.set(v_6758, ((if (q_2_9754.get(v_6758) > 255.0) { 255 } else { (i32f(q_2_9754.get(v_6758)) | i32i(0)) }) as f64));;
            v_6758 = v_6758 + 1;
        }
        if (l_6759 == 0.0) {
            k_6754.tc_.r().set(ckey(&h_6755.clone().slice(f64::NAN, f64::NAN).arr3()), q_2_9754.clone());;
        }
        return q_2_9754.clone();
    }

    fn f_palette9_1037(&self, k_7505: &R<S9>, S_7506: &R<S6>, Q_7507: &Arr<Arr<f64>>) {
        let mut i_7508: i64 = 0;
        let mut w_7509: Ta<f64> = <Ta<f64>>::u();
        let mut dull_7510: f64 = f64::NAN;
        let mut d_7511: f64 = f64::NAN;
        let mut u_7512: f64 = f64::NAN;
        let mut n_7513: f64 = f64::NAN;
        let mut g_7514: f64 = f64::NAN;
        let mut dp_7515: Arr<f64> = <Arr<f64>>::u();
        let mut MD_7516: [f64; 3] = <[f64; 3]>::u();
        let mut MU_7517: [f64; 3] = <[f64; 3]>::u();
        let mut MN_7518: [f64; 3] = <[f64; 3]>::u();
        let mut AD_7519: [f64; 3] = <[f64; 3]>::u();
        let mut AU_7520: [f64; 3] = <[f64; 3]>::u();
        let mut AN_7521: [f64; 3] = <[f64; 3]>::u();
        let mut hz_7522: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10124: i64 = 0;
        w_7509 = S_7506.w_.get();
        dull_7510 = 0.0;
        d_7511 = k_7505.dw_.get();
        u_7512 = k_7505.uW_.get();
        n_7513 = k_7505.nW_.get();
        g_7514 = ((((w_7509.get(6) * 0.5) + (w_7509.get(11) * 0.7)) + (w_7509.get(5) * 0.3)) + (w_7509.get(8) * 0.2));
        i_7508 = 3;;
        'l1: while (i_7508 < 12) {
            dull_7510 = (dull_7510 + (w_7509.get(i_7508) * (Arr::<f64>::of(vec![0.1, 0.3, 0.2, 0.28, 0.0, 0.24, 0.05, 0.04, 0.28])).get((i_7508 - 3))));;
            i_7508 = i_7508 + 1;
        }
        k_7505.tc_.set(<NMap<Arr<f64>>>::of());;
        k_7505.kc_.set(<NMap<Arr<f64>>>::of());;
        k_7505.wl_.set(0.0);;
        k_7505.G_.set(Arr::<R<S10>>::of(vec![]));;
        k_7505.M_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        k_7505.A_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        MD_7516 = [1.0, 1.0, 1.0];
        MU_7517 = [0.98, 0.78, 0.7];
        MN_7518 = [0.5, 0.58, 0.8];
        AD_7519 = [0.0, 0.0, 0.0];
        AU_7520 = [8.0, 6.0, 16.0];
        AN_7521 = [14.0, 20.0, 36.0];
        hz_7522 = Q_7507.get(2);
        i_2_10124 = 0;;
        'l2: while (i_2_10124 < 3) {
            k_7505.M_.r().set(i_2_10124, (((((vg(&MD_7516, i_2_10124) * d_7511) + (vg(&MU_7517, i_2_10124) * u_7512)) + (vg(&MN_7518, i_2_10124) * n_7513)) * (1.0 - dull_7510)) * (1.0 - (0.12 * g_7514))));;
            k_7505.A_.r().set(i_2_10124, ((((vg(&AD_7519, i_2_10124) * d_7511) + (vg(&AU_7520, i_2_10124) * u_7512)) + (vg(&AN_7521, i_2_10124) * n_7513)) + (((Q_7507.at(4).get(i_2_10124) * 0.5) + (hz_7522.get(i_2_10124) * 0.42)) * dull_7510)));;
            i_2_10124 = i_2_10124 + 1;
        }
        {  let t0 = self.f_T3_624(&k_7505, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7505.wt_.set(t0); };
        {  let t1 = self.f_mix_615(&self.f_T3_624(&k_7505, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 230.0, 220.0]), &Arr::of(vec![204.0, 220.0, 250.0])), &Q_7507.get(2), (w_7509.get(8) * (0.45 - (0.33 * u_7512)))); k_7505.sc_.set(t1); };
        {  let t2 = self.f_mix_615(&self.f_T3_624(&k_7505, &Arr::of(vec![223.0, 232.0, 250.0]), &Arr::of(vec![212.0, 180.0, 204.0]), &Arr::of(vec![148.0, 168.0, 220.0])), &Q_7507.get(4), (w_7509.get(8) * (0.35 - (0.2 * u_7512)))); k_7505.sc2_.set(t2); };
        {  let t3 = self.f_mix_615(&self.f_T3_624(&k_7505, &Arr::of(vec![184.0, 200.0, 232.0]), &Arr::of(vec![144.0, 136.0, 192.0]), &Arr::of(vec![100.0, 120.0, 180.0])), &Q_7507.get(4), (w_7509.get(8) * 0.35)); k_7505.sc3_.set(t3); };
        {  let t4 = self.f_mix_615(&self.f_T3_624(&k_7505, &Arr::of(vec![84.0, 104.0, 168.0]), &Arr::of(vec![76.0, 72.0, 136.0]), &Arr::of(vec![24.0, 36.0, 88.0])), &Q_7507.get(9), 0.35); k_7505.shq_.set(t4); };
        {  let t5 = self.f_nq_967(&k_7505, &Arr::of(vec![236.0, 208.0, 160.0])); k_7505.pth_.set(t5); };
        {  let t6 = self.f_T3_624(&k_7505, &Arr::of(vec![255.0, 250.0, 240.0]), &Arr::of(vec![255.0, 240.0, 200.0]), &Arr::of(vec![196.0, 208.0, 244.0])); k_7505.str_.set(t6); };
        {  let t7 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 240.0, 196.0]), &Arr::of(vec![255.0, 232.0, 216.0]), u_7512), &Arr::of(vec![232.0, 228.0, 255.0]), n_7513); k_7505.gq_.set(t7); };
        {  let t8 = self.f_mix_615(&self.f_nq_967(&k_7505, &Arr::of(vec![244.0, 250.0, 255.0])), &k_7505.wt_.get(), 0.4); k_7505.r1_.set(t8); };
        {  let t9 = self.f_mix_615(&self.f_nq_967(&k_7505, &Arr::of(vec![196.0, 212.0, 240.0])), &Q_7507.get(5), 0.35); k_7505.r2_.set(t9); };
        {  let t10 = self.f_nq_967(&k_7505, &Arr::of(vec![132.0, 204.0, 92.0])); k_7505.lf1_.set(t10); };
        {  let t11 = self.f_nq_967(&k_7505, &Arr::of(vec![224.0, 208.0, 88.0])); k_7505.lf2_.set(t11); };
        dp_7515 = self.f_mix_615(&self.f_nq_967(&k_7505, &Arr::of(vec![28.0, 152.0, 204.0])), &Q_7507.get(1), ((0.16 + (dull_7510 * 0.9)) + (w_7509.get(9) * 0.3)));;
        {  let t12 = self.f_mix_615(&self.f_mix_615(&Q_7507.get(10), &Q_7507.get(2), 0.35), &dp_7515, 0.3); k_7505.wf9_.set(t12); };
        {  let t13 = self.f_mix_615(&dp_7515, &Q_7507.get(9), 0.22); k_7505.wn9_.set(t13); };
        {  let t14 = self.f_mix_615(&Q_7507.get(10), &k_7505.wt_.get(), 0.35); k_7505.wl9_.set(t14); };
        {  let t15 = self.f_mix_615(&self.f_nq_967(&k_7505, &Arr::of(vec![244.0, 220.0, 168.0])), &Q_7507.get(4), (dull_7510 * 0.6)); k_7505.sand_.set(t15); };
        {  let t16 = self.f_C_1(&Arr::of(vec![255.0, 228.0, 156.0])); k_7505.gl1_.set(t16); };
        {  let t17 = self.f_C_1(&Arr::of(vec![216.0, 232.0, 255.0])); k_7505.gl2_.set(t17); };
        {  let t18 = self.f_C_1(&Arr::of(vec![255.0, 240.0, 176.0])); k_7505.LQ_.set(t18); };
        k_7505.kt_.set(((0.75 * u_7512) * k_7505.clr_.get()));;
        k_7505.klt_.set(S_7506.d[15].get());;
        k_7505.kw_.set(((0.12 * n_7513) * S_7506.d[15].get()));;
    }

    fn f_flash_1038(&self, k_7523: &R<S9>, S_7524: &R<S6>, on_7525: f64, fresh_7526: bool) -> f64 {
        let mut w_7527: Ta<f64> = <Ta<f64>>::u();
        let mut p_7528: [f64; 2] = <[f64; 2]>::u();
        let mut lf_7529: f64 = f64::NAN;
        w_7527 = S_7524.w_.get();
        {  let t0 = S_7524.d[24].get(); let t1 = (t0 - k_7523.dt_.get()); S_7524.d[24].set(t1);  };
        if (((S_7524.d[24].get() < 0.0) && (on_7525 == 11.0)) && (w_7527.get(11) > 0.8)) {
            {  let t2 = S_7524.d[25].get(); let n_ = t2 + 1.0; S_7524.d[25].set(n_);  };
            p_7528 = self.g_FS_6628.getf((S_7524.d[25].get() % 7.0));;
            S_7524.d[23].set(1.0);;
            S_7524.d[24].set(vgf(&self.g_FG_6627, (S_7524.d[25].get() % 7.0)));;
            S_7524.d[26].set(p_7528[0]);;
            S_7524.d[27].set(p_7528[1]);;
        }
        S_7524.d[23].set(m::max(0.0, (S_7524.d[23].get() - (k_7523.dt_.get() * 0.6))));;
        lf_7529 = (((m::sq(m::sin((S_7524.d[23].get() * 3.141592653589793))) * (0.76 + (0.24 * m::sin(((S_7524.d[23].get() * 11.0) + S_7524.d[25].get()))))) * w_7527.get(11)) * 0.6);;
        if (lf_7529 < 0.004) {
            lf_7529 = 0.0;;
        }
        if tr(S_7524.sf9_.r().on_.get()) {
            lf_7529 = m::max(lf_7529, (S_7524.sf9_.r().flash_.get() * 0.9));;
        }
        if ((((on_7525 == 5.0) || (on_7525 == 6.0)) || (on_7525 == 7.0)) || (on_7525 == 8.0)) {
            S_7524.d[28].set(m::min(10.0, (S_7524.d[28].get() + k_7523.dt_.get())));;
            S_7524.d[29].set(-1.0);;
        } else {
            if ((on_7525 > 1.0) || (k_7523.dw_.get() < 0.6)) {
                S_7524.d[28].set(0.0);;
                S_7524.d[29].set(-1.0);;
            } else {
                if (S_7524.d[28].get() >= 6.0) {
                    S_7524.d[29].set(0.0);;
                    S_7524.d[31].set(74.0);;
                }
                S_7524.d[28].set(0.0);;
            }
        }
        if (S_7524.d[29].get() >= 0.0) {
            {  let t3 = S_7524.d[29].get(); let t4 = (t3 + k_7523.dt_.get()); S_7524.d[29].set(t4);  };
            if (S_7524.d[29].get() > S_7524.d[31].get()) {
                S_7524.d[29].set(-1.0);;
            }
        }
        {  let t5 = self.f_clamp_2_0((S_7524.d[30].get() + (k_7523.dt_.get() * (if (S_7524.d[29].get() > 5.0) { 0.17 } else { (if ((on_7525 < 2.0) && (k_7523.dw_.get() > 0.6)) { (-0.1) } else { (-0.3) }) }))), 0, 1); S_7524.d[30].set(t5); };
        return lf_7529;
    }

    fn f_flies_996(&self, S_7069: &R<S6>, id_7070: Sym) -> bool {
        return (self.st.index_of(self.g_FLY_6548.atf(S_7069.d[0].get()).getf(S_7069.d[1].get()), id_7070) >= 0);
    }

    fn f_gustat_987(&self, S_6988: &R<S6>, x_6989: f64) -> f64 {
        let mut q_6990: f64 = f64::NAN;
        q_6990 = (S_6988.d[20].get() - ((127.0 - x_6989) * 0.02));
        return q_6990;
    }

    fn f_smooth01_150_3(&self, p_1388: f64, a_1389: i64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / (b_1390 - (a_1389 as f64))), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_bez_998(&self, a_7074: f64, b_7075: i64, c_7076: f64, u_7077: f64) -> f64 {
        return (((((1.0 - u_7077) * (1.0 - u_7077)) * a_7074) + (((2.0 * u_7077) * (1.0 - u_7077)) * (b_7075 as f64))) + ((u_7077 * u_7077) * c_7076));
    }

    fn f_kitestep_999(&self, k_7078: &R<S9>, S_7079: &R<S6>, id_7080: Sym, n_7081: i64, fresh_7082: bool) {
        let mut K_7083: R<S17> = <R<S17>>::u();
        let mut dt_7084: f64 = f64::NAN;
        let mut A_7085: [f64; 4] = <[f64; 4]>::u();
        let mut Hm_7086: [f64; 2] = <[f64; 2]>::u();
        let mut w_7087: Ta<f64> = <Ta<f64>>::u();
        let mut x_7088: f64 = f64::NAN;
        let mut y_7089: f64 = f64::NAN;
        let mut i_7090: f64 = f64::NAN;
        let mut q_7092: [f64; 2] = <[f64; 2]>::u();
        let mut g_7093: f64 = f64::NAN;
        let mut u_7094: f64 = f64::NAN;
        let mut t_7096: f64 = f64::NAN;
        let mut to_7097: i64 = 0;
        let mut a_7098: f64 = f64::NAN;
        let mut m_7099: f64 = f64::NAN;
        let mut p_7100: f64 = f64::NAN;
        let mut ox_7101: f64 = f64::NAN;
        let mut oy_7102: f64 = f64::NAN;
        let mut ox_2_9924: f64 = f64::NAN;
        let mut oy_2_9925: f64 = f64::NAN;
        let mut q_3_9927: f64 = f64::NAN;
        let mut q_4_9928: f64 = f64::NAN;
        let mut p_2_9930: f64 = f64::NAN;
        let mut p_3_9931: f64 = f64::NAN;
        let mut m_3_9933: f64 = f64::NAN;
        let mut m_4_9934: f64 = f64::NAN;
        K_7083 = S_7079.k_.r().dg(id_7080);
        dt_7084 = k_7078.dt_.get();
        A_7085 = self.g_AIR_6549.dg(id_7080);
        Hm_7086 = self.g_HOME_6550.dg(id_7080);
        w_7087 = S_7079.w_.get();
        t_7096 = (S_7079.d[18].get() + ((n_7081 as f64) * 7.3));
        to_7097 = (if self.f_flies_996(&S_7079, id_7080) { 1 } else { 0 });
        a_7098 = 0.0;
        ox_7101 = 1e-9;
        oy_7102 = 1e-9;
        if (id_7080 == Sym(90)) {
            if (((S_7079.d[0].get() < 3.0) && (to_7097 != 0)) && (K_7083.e_.get() > 0.99)) {
                {  let t0 = K_7083.fl_.get(); let t1 = (t0 + dt_7084); K_7083.fl_.set(t1);  };
            } else {
                if (S_7079.d[0].get() > 2.0) {
                    K_7083.fl_.set(m::min(K_7083.fl_.get(), 8.0));;
                }
            }
            if (((K_7083.fl_.get() > ((if (S_7079.d[0].get() == 2.0) { 24 } else { 34 }) as f64)) && ((k_7078.dw_.get() + k_7078.uW_.get()) > 0.4)) && (S_7079.lo_.r().p_.get() >= 1.0)) {
                S_7079.lo_.r().p_.set(0.0);;
                S_7079.lo_.r().k_.set(K_7083.kd_.get());;
                S_7079.lo_.r().x_.set(K_7083.x_.get());;
                S_7079.lo_.r().y_.set(K_7083.y_.get());;
                S_7079.lo_.r().a_.set(K_7083.a_.get());;
                K_7083.kd_.set(((K_7083.kd_.get() + 1.0) % 3.0));;
                K_7083.e_.set(0.0);;
                K_7083.fl_.set(0.0);;
                K_7083.wt_.set(9.0);;
                K_7083.hid_.set(1.0);;
            }
            if (K_7083.wt_.get() > 0.0) {
                {  let t2 = K_7083.wt_.get(); let t3 = (t2 - dt_7084); K_7083.wt_.set(t3);  };
                to_7097 = 0;;
            }
            if ((K_7083.hid_.get() > 0.0) && ((K_7083.wt_.get() <= 0.0) || (!(to_7097 != 0) && (S_7079.d[0].get() > 2.0)))) {
                K_7083.hid_.set(m::max(0.0, (K_7083.hid_.get() - (dt_7084 * 0.7))));;
            }
            if (K_7083.hid_.get() > 0.05) {
                to_7097 = 0;;
            }
        }
        if fresh_7082 {
            K_7083.e_.set((to_7097 as f64));;
        } else {
            if ((to_7097 as f64) != K_7083.to_.get()) {
                K_7083.to_.set((to_7097 as f64));;
                K_7083.dl_.set((if (S_7079.d[3].get() < 3.0) { (if (to_7097 != 0) { (5.0 + ((n_7081 as f64) * 1.5)) } else { (if (S_7079.d[0].get() == 7.0) { vg(&([0.2, 3.2, 1.2, 2.2]), n_7081) } else { (0.6 + ((n_7081 as f64) * 1.7)) }) }) } else { 0.0 }));;
            }
            if (K_7083.dl_.get() > 0.0) {
                {  let t4 = K_7083.dl_.get(); let t5 = (t4 - dt_7084); K_7083.dl_.set(t5);  };
            } else {
                K_7083.e_.set((if (to_7097 != 0) { m::min(1.0, (K_7083.e_.get() + (dt_7084 * 0.105))) } else { m::max(0.0, (K_7083.e_.get() - (dt_7084 * (if (S_7079.d[0].get() == 7.0) { 0.3 } else { 0.12 })))) }));;
            }
        }
        K_7083.to_.set((to_7097 as f64));;
        u_7094 = self.f_smooth01_150_1(K_7083.e_.get(), 0, 1);;
        K_7083.u_.set(u_7094);;
        if (((to_7097 != 0) && (fresh_7082 || (S_7079.d[3].get() > 7.0))) || (K_7083.e_.get() < 0.02)) {
            q_7092 = { let t6 = self.g_AT_6552.atf(S_7079.d[0].get()).dg(id_7080); if t6.some() { t6 } else { self.g_NO_6553 } };;
            i_7090 = (if (fresh_7082 || (K_7083.e_.get() < 0.02)) { 1.0 } else { (1.0 - m::exp(((-dt_7084) * 0.4))) });;
            {  let t7 = K_7083.ox_.get(); let t8 = (t7 + ((q_7092[0] - K_7083.ox_.get()) * i_7090)); K_7083.ox_.set(t8);  };
            {  let t9 = K_7083.oy_.get(); let t10 = (t9 + ((q_7092[1] - K_7083.oy_.get()) * i_7090)); K_7083.oy_.set(t10);  };
        }
        ox_2_9924 = K_7083.ox_.get();;
        oy_2_9925 = K_7083.oy_.get();;
        x_7088 = ((A_7085[0] + ox_2_9924) + (m::sin(((t_7096 * 0.46) + ((n_7081 * 2) as f64))) * A_7085[2]));;
        y_7089 = ((A_7085[1] + oy_2_9925) + (m::sin(((t_7096 * 0.7) + (n_7081 as f64))) * A_7085[3]));;
        if (w_7087.get(4) > 0.01) {
            y_7089 = (y_7089 + ((m::sin(((t_7096 * 0.34) + ((n_7081 as f64) * 1.9))) * 3.2) * w_7087.get(4)));;
            x_7088 = (x_7088 - ((m::sin((((t_7096 * 0.34) + ((n_7081 as f64) * 1.9)) + 0.8)) * 2.4) * w_7087.get(4)));;
        }
        g_7093 = self.f_gustat_987(&S_7079, x_7088);;
        q_3_9927 = 0.0;;
        if ((g_7093 > 0.0) && (g_7093 < 6.5)) {
            q_3_9927 = (if (g_7093 < 1.5) { (m::sin(((g_7093 / 1.5) * 3.141592653589793)) * 0.9) } else { ((-(m::sin((((g_7093 - 1.5) / 5.0) * 3.141592653589793)))) * 0.8) });;
        }
        p_7100 = ((1.6 + m::min(1.6, (S_7079.d[8].get() * 2.2))) * (1.0 - (w_7087.get(4) * 0.85)));;
        y_7089 = (y_7089 + ((q_3_9927 * p_7100) * (if (id_7080 == Sym(89)) { 1.5 } else { (if (id_7080 == Sym(86)) { 1.3 } else { 1.9 }) })));;
        x_7088 = (x_7088 - ((m::max(0.0, q_3_9927) * p_7100) * 1.2));;
        K_7083.pull_.set(m::max(0.0, q_3_9927));;
        if (id_7080 == Sym(70)) {
            p_2_9930 = (S_7079.d[18].get() % 19.0);;
            if (((((S_7079.w_.r().get(0) + S_7079.w_.r().get(1)) + S_7079.w_.r().get(2)) > 0.6) && (p_2_9930 > 9.0)) && (p_2_9930 < (9.0 + { let a_ = (1.7 * (0.8 + m::min(1.0, S_7079.d[8].get()))); m_7099 = a_; a_ }))) {
                m_3_9933 = ((((0.5 * (p_2_9930 - 9.0)) / m_7099) + (0.5 * self.f_smooth01_150_3(p_2_9930, 9, (9.0 + m_7099)))) * 6.283185307179586);;
                x_7088 = (x_7088 + ((m::sin(m_3_9933) * 8.5) - (m::sin((m_3_9933 / 2.0)) * 6.0)));;
                y_7089 = (y_7089 - ((1.0 - m::cos(m_3_9933)) * 4.6));;
            }
        }
        if (id_7080 == Sym(90)) {
            p_3_9931 = (S_7079.d[18].get() % 15.0);;
            if ((p_3_9931 > 3.0) && (p_3_9931 < 9.0)) {
                m_4_9934 = (((p_3_9931 - 3.0) / 6.0) * 6.283185307179586);;
                q_4_9928 = m::sin((((p_3_9931 - 3.0) / 6.0) * 3.141592653589793));;
                x_7088 = (x_7088 + ((m::sin(m_4_9934) * 2.2) * q_4_9928));;
                y_7089 = (y_7089 + ((m::sin((m_4_9934 * 2.0)) * 2.0) * q_4_9928));;
                a_7098 = (a_7098 + ((m::cos(m_4_9934) * 0.3) * q_4_9928));;
            }
        }
        if (y_7089 < (if (id_7080 == Sym(89)) { 12.4 } else { 12.0 })) {
            y_7089 = ((if (id_7080 == Sym(89)) { 12.4 } else { 12.0 }) - ((1.0 - m::exp(((-(((if (id_7080 == Sym(89)) { 12.4 } else { 12.0 }) - y_7089))) * 0.5))) * 1.2));;
        }
        a_7098 = (a_7098 + (((-0.12) + (m::sin((((t_7096 * 0.7) + (n_7081 as f64)) + 1.0)) * 0.1)) + (K_7083.pull_.get() * 0.25)));;
        if (u_7094 < 1.0) {
            {  let t11 = self.f_bez_998(Hm_7086[0], 99, x_7088, u_7094); K_7083.x_.set(t11); };
            {  let t12 = (self.f_bez_998((Hm_7086[1] + (K_7083.hid_.get() * 9.0)), 50, y_7089, u_7094) - (m::sin((u_7094 * 3.141592653589793)) * 1.0)); K_7083.y_.set(t12); };
            K_7083.a_.set(((a_7098 * u_7094) + ((1.0 - u_7094) * (if (id_7080 == Sym(90)) { 0.04 } else { 0.0 }))));;
        } else {
            K_7083.x_.set(x_7088);;
            K_7083.y_.set(y_7089);;
            K_7083.a_.set(a_7098);;
        }
    }

    fn f_history_1007(&self, k_7203: &R<S9>, S_7204: &R<S6>, fresh_7205: bool) {
        let mut K_7206: R<S17> = <R<S17>>::u();
        let mut i_7207: i64 = 0;
        K_7206 = S_7204.k_.r().d[1].get();
        if fresh_7205 {
            i_7207 = 0;;
            'l1: while (i_7207 < 128) {
                S_7204.hs_.r().set((i_7207 * 2), K_7206.x_.get());;
                S_7204.hs_.r().set(((i_7207 * 2) + 1), K_7206.y_.get());;
                i_7207 = i_7207 + 1;
            }
        }
        {  let t0 = S_7204.d[38].get(); let t1 = (t0 + k_7203.dt_.get()); S_7204.d[38].set(t1);  };
        'l2: while (S_7204.d[38].get() >= 0.05) {
            {  let t2 = S_7204.d[38].get(); let t3 = (t2 - 0.05); S_7204.d[38].set(t3);  };
            S_7204.d[36].set(((i32f((S_7204.d[36].get() + 1.0)) & i32i(127)) as f64));;
            S_7204.hs_.r().setf((S_7204.d[36].get() * 2.0), K_7206.x_.get());;
            S_7204.hs_.r().setf(((S_7204.d[36].get() * 2.0) + 1.0), K_7206.y_.get());;
        }
        S_7204.d[37].set((S_7204.d[38].get() / 0.05));;
    }

    fn f_skyrow_974(&self, Q_6809: &Arr<Arr<f64>>, y_6810: i64, o_6811: &Arr<f64>) {
        let mut t_6812: f64 = f64::NAN;
        let mut a_6813: Arr<f64> = <Arr<f64>>::u();
        let mut b_6814: Arr<f64> = <Arr<f64>>::u();
        let mut c_6815: i64 = 0;
        let mut t_2_9773: f64 = f64::NAN;
        t_6812 = self.f_clamp_2_0(((y_6810 as f64) / 35.0), 0, 1);
        t_2_9773 = m::pow(t_6812, 0.9);;
        if (t_2_9773 < 0.55) {
            a_6813 = Q_6809.get(0);;
            b_6814 = Q_6809.get(1);;
            t_2_9773 = (t_2_9773 / 0.55);;
        } else {
            a_6813 = Q_6809.get(1);;
            b_6814 = Q_6809.get(2);;
            t_2_9773 = ((t_2_9773 - 0.55) / 0.45);;
        }
        c_6815 = 0;;
        'l1: while (c_6815 < 3) {
            o_6811.set(c_6815, (a_6813.get(c_6815) + ((b_6814.get(c_6815) - a_6813.get(c_6815)) * t_2_9773)));;
            c_6815 = c_6815 + 1;
        }
    }

    fn f_skyfill_975(&self, k_6816: &R<S9>, S_6817: &R<S6>, Q_6818: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6819: i64 = 0;
        let mut x_6820: i64 = 0;
        let mut j_6821: i64 = 0;
        y_6819 = 0;;
        'l1: while (y_6819 < 40) {
            self.f_skyrow_974(&Q_6818, y_6819, &self.g_SO_6514);
            x_6820 = 0;; j_6821 = ((y_6819 * 128) * 3);;
            'l2: while (x_6820 < 128) {
                l_g_fb_5.set(j_6821, self.g_SO_6514.get(0));;
                l_g_fb_5.set((j_6821 + 1), self.g_SO_6514.get(1));;
                l_g_fb_5.set((j_6821 + 2), self.g_SO_6514.get(2));;
                x_6820 = x_6820 + 1; j_6821 = (j_6821 + 3);;
            }
            y_6819 = y_6819 + 1;
        }
    }

    fn f_hsh_84_0(&self, n_795: i64) -> f64 {
        let mut n_2_7744: f64 = f64::NAN;
        n_2_7744 = (m::sin((((n_795 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7744 - (i64f(m::floor(n_2_7744)) as f64));
    }

    fn f_dot9_969_0(&self, x_6772: i64, y_6773: i64, q_6774: &Arr<f64>, a_6775: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6775 = a_6775;
        let mut n_6776: i64 = 0;
        let mut x_2_9757: i64 = 0;
        let mut y_2_9758: i64 = 0;
        x_2_9757 = x_6772;;
        y_2_9758 = y_6773;;
        if ((((x_2_9757 < self.g_X0_6503.get()) || (x_2_9757 >= self.g_X1_6504.get())) || (y_2_9758 < 0)) || (y_2_9758 >= self.g_Y1_6506.get())) {
            return;
        }
        n_6776 = (((y_2_9758 * 128) + x_2_9757) * 3);
        if a_6775.is_nan() {
            a_6775 = 1.0;;
        }
        { let t0 = n_6776; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6774.get(0) - (l_g_fb_5.geti(n_6776) as f64)) * a_6775)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6776 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6774.get(1) - (l_g_fb_5.geti((n_6776 + 1)) as f64)) * a_6775)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6776 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6774.get(2) - (l_g_fb_5.geti((n_6776 + 2)) as f64)) * a_6775)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_starry_979(&self, k_6868: &R<S9>, S_6869: &R<S6>) {
        let mut i_6870: i64 = 0;
        let mut v_6871: f64 = f64::NAN;
        let mut x_6872: i64 = 0;
        let mut y_6873: i64 = 0;
        v_6871 = (k_6868.nW_.get() * k_6868.clr_.get());
        if (v_6871 < 0.05) {
            return;
        }
        i_6870 = 0;;
        'l1: while (i_6870 < 44) {
            'c1: {
                x_6872 = (i32f((self.f_hsh_84_0(((i_6870 * 7) + 1)) * 128.0)) | i32i(0));;
                y_6873 = (i32f((self.f_hsh_84_0(((i_6870 * 5) + 2)) * 30.0)) | i32i(0));;
                if (((x_6872 - 11).abs() < 8) && ((y_6873 - 24).abs() < 8)) {
                    break 'c1;
                }
                self.f_dot9_969_0(x_6872, y_6873, &self.f_C_1(&(if ((i_6870 % 5) != 0) { Arr::of(vec![196.0, 212.0, 252.0]) } else { Arr::of(vec![255.0, 244.0, 216.0]) })), ((v_6871 * (0.4 + (0.35 * self.f_hsh_84_0(i_6870)))) * (0.85 + (0.15 * m::sin(((k_6868.t_.get() * 0.7) + (i_6870 as f64)))))));
            }
            i_6870 = i_6870 + 1;
        }
    }

    fn f_halo_621_0(&self, cx_4177: i64, cy_4178: i64, r_4179: i64, q_4180: &Arr<f64>, a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: i64 = 0;
        let mut j_4183: i64 = 0;
        let mut rr_4184: i64 = 0;
        let mut v_4185: i64 = 0;
        let mut n_4186: i64 = 0;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8932: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8934: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8932 = self.f_C_1(&q_4180);;
        cx_4177 = (i32i(cx_4177) | i32i(0));;
        cy_4178 = (i32i(cy_4178) | i32i(0));;
        j_4183 = (-r_4179).max((-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64)) {
            i_4182 = (-r_4179).max((-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8934 = (1.0 - (m::sqrt((v_4185 as f64)) / (r_4179 as f64)));;
                    v_2_8934 = (v_2_8934 * ((a_4181 * (0.5 + (0.5 * v_2_8934))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128) + cx_4177) + i_4182) * 3);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4186)) as f64) * q_2_8932.get(0)) * f_4187) * v_2_8934)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4186 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 1))) as f64) * q_2_8932.get(1)) * f_4187) * v_2_8934)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4186 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4186 + 2))) as f64) * q_2_8932.get(2)) * f_4187) * v_2_8934)); l_g_fb_5.set(t6, t8);  };
                }
                i_4182 = i_4182 + 1;
            }
            j_4183 = j_4183 + 1;
        }
    }

    fn f_lights9_978(&self, k_6859: &R<S9>, S_6860: &R<S6>, Q_6861: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6862: f64 = f64::NAN;
        let mut x_6863: i64 = 0;
        let mut y_6864: i64 = 0;
        let mut d_6865: f64 = f64::NAN;
        let mut q_6866: Arr<f64> = <Arr<f64>>::u();
        let mut j_6867: i64 = 0;
        let mut v_2_9803: f64 = f64::NAN;
        let mut q_3_9805: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9806: i64 = 0;
        let mut y_4_9808: i64 = 0;
        let mut x_3_9810: i64 = 0;
        let mut x_4_9811: i64 = 0;
        let mut d_2_9812: f64 = f64::NAN;
        let mut d_4_9814: f64 = f64::NAN;
        let mut d_5_9815: f64 = f64::NAN;
        v_6862 = k_6859.sun_.get();
        if (v_6862 > 0.03) {
            q_6866 = Q_6861.get(2);;
            y_6864 = 16;;
            'l1: while (y_6864 < 40) {
                x_6863 = 0;;
                'l2: while (x_6863 < 66) {
                    d_6865 = (1.0 - (m::sqrt((((((x_6863 - 22) * (x_6863 - 22)) as f64) * 0.7) + ((((y_6864 - 33) * (y_6864 - 33)) * 2) as f64))) / 26.0));;
                    if (d_6865 > 0.0) {
                        j_6867 = (((y_6864 * 128) + x_6863) * 3);;
                        d_2_9812 = (((d_6865 * d_6865) * 0.75) * v_6862);;
                        { let t0 = j_6867; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(j_6867)) as f64) * d_2_9812)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6867 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((236 - l_g_fb_5.geti((j_6867 + 1))) as f64) * d_2_9812)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6867 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((((170 - l_g_fb_5.geti((j_6867 + 2))) as f64) * d_2_9812) * 0.7)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_6863 = x_6863 + 1;
                }
                y_6864 = y_6864 + 1;
            }
            y_2_9806 = (-5);;
            'l3: while (y_2_9806 <= 5) {
                x_3_9810 = (-5);;
                'l4: while (x_3_9810 <= 5) {
                    d_4_9814 = (4.6 - m::sqrt((((x_3_9810 * x_3_9810) + (y_2_9806 * y_2_9806)) as f64)));;
                    if (d_4_9814 > 0.0) {
                        self.f_dot9_969_0((22 + x_3_9810), (33 + y_2_9806), &self.f_C_1(&Arr::of(vec![255.0, 246.0, 204.0])), (m::min(1.0, d_4_9814) * v_6862));
                    }
                    x_3_9810 = x_3_9810 + 1;
                }
                y_2_9806 = y_2_9806 + 1;
            }
        }
        v_2_9803 = k_6859.moon_.get();;
        if (v_2_9803 > 0.03) {
            self.f_halo_621_0(11, 24, 15, &Arr::of(vec![108.0, 136.0, 208.0]), (0.34 * v_2_9803));
            y_4_9808 = (-5);;
            'l5: while (y_4_9808 <= 5) {
                x_4_9811 = (-5);;
                'l6: while (x_4_9811 <= 5) {
                    d_5_9815 = (4.5 - m::sqrt((((x_4_9811 * x_4_9811) + (y_4_9808 * y_4_9808)) as f64)));;
                    if (d_5_9815 > 0.0) {
                        self.f_dot9_969_0((11 + x_4_9811), (24 + y_4_9808), &self.f_C_1(&Arr::of(vec![255.0, 248.0, 224.0])), (m::min(1.0, d_5_9815) * v_2_9803));
                    }
                    x_4_9811 = x_4_9811 + 1;
                }
                y_4_9808 = y_4_9808 + 1;
            }
            q_3_9805 = self.f_C_1(&Arr::of(vec![216.0, 216.0, 220.0]));;
            self.f_dot9_969_0((11 - 1), (24 - 1), &q_3_9805, v_2_9803);
            self.f_dot9_969_0((11 - 2), (24 - 1), &q_3_9805, v_2_9803);
            self.f_dot9_969_0((11 + 1), (24 + 1), &q_3_9805, v_2_9803);
            self.f_dot9_969_0((11 + 1), (24 + 2), &q_3_9805, (v_2_9803 * 0.8));
        }
    }

    fn f_rampF_966(&self, st_6747: &Arr<Arr<f64>>, n_6748: i64) -> Ta<f32> {
        let mut o_6749: Ta<f32> = <Ta<f32>>::u();
        let mut i_6750: i64 = 0;
        let mut j_6751: i64 = 0;
        let mut t_6752: f64 = f64::NAN;
        let mut c_6753: i64 = 0;
        o_6749 = Ta::<f32>::new(((n_6748 * 3) as f64));
        i_6750 = 0;;
        'l1: while (i_6750 < n_6748) {
            t_6752 = (((i_6750 as f64) / ((n_6748 - 1) as f64)) * ((st_6747.len() - 1) as f64));;
            j_6751 = (st_6747.len() - 2).min(i64f(m::floor(t_6752)));;
            t_6752 = (t_6752 - (j_6751 as f64));;
            c_6753 = 0;;
            'l2: while (c_6753 < 3) {
                o_6749.set(((i_6750 * 3) + c_6753), (st_6747.at(j_6751).get(c_6753) + ((st_6747.at((j_6751 + 1)).get(c_6753) - st_6747.at(j_6751).get(c_6753)) * t_6752)));;
                c_6753 = c_6753 + 1;
            }
            i_6750 = i_6750 + 1;
        }
        return o_6749.clone();
    }

    fn f_clouds_976(&self, k_6822: &R<S9>, S_6823: &R<S6>, Q_6824: &Arr<Arr<f64>>, lf_6825: f64) {
        let l_g_PR9_6519 = self.g_PR9_6519.sl();
        let l_g_PS9_6520 = self.g_PS9_6520.sl();
        let l_g_FR9_6521 = self.g_FR9_6521.sl();
        let l_g_DR9_6516 = self.g_DR9_6516.sl();
        let l_g_VR9_6517 = self.g_VR9_6517.sl();
        let l_g_AR9_6518 = self.g_AR9_6518.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_6826: Ta<f64> = <Ta<f64>>::u();
        let mut act_6827: Arr<f64> = <Arr<f64>>::u();
        let mut i_6828: i64 = 0;
        let mut x_6829: i64 = 0;
        let mut y_6830: i64 = 0;
        let mut n_6831: i64 = 0;
        let mut m_6832: R<S15> = <R<S15>>::u();
        let mut R_6833: Ta<f32> = <Ta<f32>>::u();
        let mut d_6834: f64 = f64::NAN;
        let mut v_6835: f64 = f64::NAN;
        let mut a_6836: f64 = f64::NAN;
        let mut j_6837: i64 = 0;
        let mut p_6838: i64 = 0;
        let mut q_6839: i64 = 0;
        let mut f_6840: f64 = f64::NAN;
        let mut ox_6841: f64 = f64::NAN;
        let mut dv_6842: f64 = f64::NAN;
        let mut uv_6843: f64 = f64::NAN;
        let mut nv_6844: f64 = f64::NAN;
        let mut L_6845: f64 = f64::NAN;
        let mut M_6846: f64 = f64::NAN;
        let mut g_6847: i64 = 0;
        let mut e_6848: f64 = f64::NAN;
        let mut u_6849: f64 = f64::NAN;
        let mut wi_6850: f64 = f64::NAN;
        let mut md_6851: Ta<f32> = <Ta<f32>>::u();
        let mut m0_6852: Ta<f32> = <Ta<f32>>::u();
        let mut m1_6853: Ta<f32> = <Ta<f32>>::u();
        let mut m2_6854: Ta<f32> = <Ta<f32>>::u();
        let mut p2_6855: i64 = 0;
        let mut i_2_9776: f64 = f64::NAN;
        let mut n_2_9777: i64 = 0;
        let mut n_3_9778: i64 = 0;
        let mut n_4_9779: i64 = 0;
        let mut x_3_9782: i64 = 0;
        let mut x_4_9783: i64 = 0;
        let mut p_3_9785: i64 = 0;
        let mut f_3_9795: f64 = f64::NAN;
        w_6826 = S_6823.w_.get();
        act_6827 = Arr::<f64>::of(vec![]);
        R_6833 = self.f_rampF_966(&Arr::<Arr<f64>>::of(vec![Q_6824.get(3), Q_6824.get(4), Q_6824.get(4), Q_6824.get(5), Q_6824.get(5), Q_6824.get(6)]), 24);
        dv_6842 = k_6822.dw_.get();
        uv_6843 = k_6822.uW_.get();
        nv_6844 = k_6822.nW_.get();
        L_6845 = S_6823.d[26].get();
        M_6846 = S_6823.d[27].get();
        i_6828 = 0;;
        'l1: while (i_6828 < 12) {
            if (w_6826.get(i_6828) > 0.01) {
                let _ = act_6827.push((i_6828 as f64));
            }
            i_6828 = i_6828 + 1;
        }
        n_6831 = 0;;
        'l2: while (n_6831 < act_6827.len()) {
            ox_6841 = S_6823.cx_.r().getf(act_6827.get(n_6831));;
            x_6829 = 0;;
            'l3: while (x_6829 < 128) {
                p_6838 = (i32i((i64f(m::floor(((x_6829 as f64) + ox_6841))) % 192)) | i32i(0));;
                if (p_6838 < 0) {
                    p_6838 = (p_6838 + 192);;
                }
                l_g_PR9_6519.seti(((n_6831 * 128) + x_6829), p_6838);;
                l_g_PS9_6520.seti(((n_6831 * 128) + x_6829), (if ((p_6838 + 1) == 192) { 0 } else { (p_6838 + 1) }));;
                l_g_FR9_6521.set(((n_6831 * 128) + x_6829), (((x_6829 as f64) + ox_6841) - (i64f(m::floor(((x_6829 as f64) + ox_6841))) as f64)));;
                x_6829 = x_6829 + 1;
            }
            n_6831 = n_6831 + 1;
        }
        y_6830 = 0;;
        'l4: while (y_6830 < 38) {
            let _ = self.g_DR9_6516.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_VR9_6517.fill(1e-7, f64::NAN, f64::NAN);
            let _ = self.g_AR9_6518.fill(1e-7, f64::NAN, f64::NAN);
            n_2_9777 = 0;;
            'l5: while (n_2_9777 < act_6827.len()) {
                i_2_9776 = act_6827.get(n_2_9777);;
                m_6832 = self.g_CM_6493.getf(i_2_9776);;
                wi_6850 = w_6826.getf(i_2_9776);;
                md_6851 = m_6832.d_.get();;
                m0_6852 = m_6832.v_.r().get(0);;
                m1_6853 = m_6832.v_.r().get(1);;
                m2_6854 = m_6832.v_.r().get(2);;
                x_3_9782 = 0;;
                'l6: while (x_3_9782 < 128) {
                    g_6847 = ((n_2_9777 * 128) + x_3_9782);;
                    p_3_9785 = ((y_6830 * 192) + l_g_PR9_6519.geti(g_6847));;
                    p2_6855 = ((y_6830 * 192) + l_g_PS9_6520.geti(g_6847));;
                    f_6840 = l_g_FR9_6521.get(g_6847);;
                    e_6848 = (md_6851.get(p_3_9785) + ((md_6851.get(p2_6855) - md_6851.get(p_3_9785)) * f_6840));;
                    { let t0 = x_3_9782; let t1 = l_g_DR9_6516.get(t0); let t2 = (t1 + (wi_6850 * e_6848)); l_g_DR9_6516.set(t0, t2);  };
                    if (e_6848 > (-0.95)) {
                        q_6839 = (if (f_6840 < 0.5) { p_3_9785 } else { p2_6855 });;
                        u_6849 = (wi_6850 * (e_6848 + 1.0));;
                        { let t3 = x_3_9782; let t4 = l_g_VR9_6517.get(t3); let t5 = (t4 + (u_6849 * (((m0_6852.get(q_6839) * dv_6842) + (m1_6853.get(q_6839) * uv_6843)) + (m2_6854.get(q_6839) * nv_6844)))); l_g_VR9_6517.set(t3, t5);  };
                        { let t6 = x_3_9782; let t7 = l_g_AR9_6518.get(t6); let t8 = (t7 + u_6849); l_g_AR9_6518.set(t6, t8);  };
                    }
                    x_3_9782 = x_3_9782 + 1;
                }
                n_2_9777 = n_2_9777 + 1;
            }
            x_4_9783 = 0;; j_6837 = ((y_6830 * 128) * 3);;
            'l7: while (x_4_9783 < 128) {
                'c7: {
                    d_6834 = l_g_DR9_6516.get(x_4_9783);;
                    v_6835 = l_g_VR9_6517.get(x_4_9783);;
                    a_6836 = l_g_AR9_6518.get(x_4_9783);;
                    d_6834 = (d_6834 * 1.5);;
                    if (d_6834 <= 0.02) {
                        break 'c7;
                    }
                    if (d_6834 > 1.0) {
                        d_6834 = 1.0;;
                    }
                    v_6835 = (v_6835 / a_6836);;
                    if (lf_6825 > 0.0) {
                        f_3_9795 = (1.0 - (m::sqrt(((((x_4_9783 as f64) - L_6845) * ((x_4_9783 as f64) - L_6845)) + ((((y_6830 as f64) - M_6846) * ((y_6830 as f64) - M_6846)) * 2.4))) / 34.0));;
                        if (f_3_9795 > 0.0) {
                            v_6835 = (v_6835 + ((f_3_9795 * lf_6825) * 0.8));;
                        }
                    }
                    n_3_9778 = (i32f((v_6835 * 24.0)) | i32i(0));;
                    n_4_9779 = (if (n_3_9778 < 0) { 0 } else { (if (n_3_9778 > 23) { 23 } else { n_3_9778 }) });;
                    n_4_9779 = (n_4_9779 * 3);;
                    { let t9 = j_6837; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((R_6833.get(n_4_9779) - (l_g_fb_5.geti(j_6837) as f64)) * d_6834)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (j_6837 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((R_6833.get((n_4_9779 + 1)) - (l_g_fb_5.geti((j_6837 + 1)) as f64)) * d_6834)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (j_6837 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((R_6833.get((n_4_9779 + 2)) - (l_g_fb_5.geti((j_6837 + 2)) as f64)) * d_6834)); l_g_fb_5.set(t15, t17);  };
                }
                x_4_9783 = x_4_9783 + 1; j_6837 = (j_6837 + 3);;
            }
            y_6830 = y_6830 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S20>, hw_3880: &Arr<f64>, sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8838: f64 = f64::NAN;
        let mut u_4_8840: f64 = f64::NAN;
        let mut n_2_8842: i64 = 0;
        let mut n_3_8843: i64 = 0;
        c_3883 = f_3879.c_.get();
        i_3884 = 0;;
        'l1: while (i_3884 < 8) {
            if tones_3882.clone().some() {
                u_3886 = (((i_3884 as f64) / 7.0) * ((tones_3882.len() - 1) as f64));;
                k_3887 = (tones_3882.len() - 2).min(i64f(m::floor(u_3886)));;
                u_3886 = (u_3886 - (k_3887 as f64));;
                n_3885 = 0;;
                'l2: while (n_3885 < 3) {
                    c_3883.set(((i_3884 * 3) + n_3885), (tones_3882.at(k_3887).get(n_3885) + ((tones_3882.at((k_3887 + 1)).get(n_3885) - tones_3882.at(k_3887).get(n_3885)) * u_3886)));;
                    n_3885 = n_3885 + 1;
                }
            } else {
                n_2_8842 = 0;;
                'l3: while (n_2_8842 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8842), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8842) * hw_3880.get(0)) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8842) * hw_3880.get(1))) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8842) * hw_3880.get(2))));;
                    n_2_8842 = n_2_8842 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8838 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8838)) + (self.f_lum_601(&b_3889) * u_2_8838)));;
                    n_3_8843 = 0;;
                    'l4: while (n_3_8843 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8843) * (1.0 - u_2_8838)) + (b_3889.get(n_3_8843) * u_2_8838)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8843); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8843))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8843 = n_3_8843 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8840 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8840)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8840)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880.get(2))) - c_3883.get(23)) * u_4_8840)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S20>, hw_3846: &Arr<f64>) {
        let mut m_3847: R<S22> = <R<S22>>::u();
        let mut w_3848: f64 = f64::NAN;
        let mut h_3849: f64 = f64::NAN;
        let mut s_3850: f64 = f64::NAN;
        let mut A_3851: Ta<f32> = <Ta<f32>>::u();
        let mut H_3852: Ta<f32> = <Ta<f32>>::u();
        let mut U_3853: Ta<f32> = <Ta<f32>>::u();
        let mut r_3854: f64 = f64::NAN;
        let mut x_3855: i64 = 0;
        let mut y_3856: f64 = f64::NAN;
        let mut p_3857: f64 = f64::NAN;
        let mut q_3858: f64 = f64::NAN;
        let mut X_3859: f64 = f64::NAN;
        let mut Y_3860: f64 = f64::NAN;
        let mut i_3861: i64 = 0;
        let mut j_3862: i64 = 0;
        let mut u_3863: f64 = f64::NAN;
        let mut v_3864: f64 = f64::NAN;
        let mut a_3865: f64 = f64::NAN;
        let mut b_3866: f64 = f64::NAN;
        let mut c_3867: f64 = f64::NAN;
        let mut d_3868: f64 = f64::NAN;
        let mut e_3869: f64 = f64::NAN;
        let mut t_3870: f64 = f64::NAN;
        let mut fx_3871: f64 = f64::NAN;
        let mut fy_3872: f64 = f64::NAN;
        let mut ax_3873: f64 = f64::NAN;
        let mut ay_3874: f64 = f64::NAN;
        let mut hu_3875: f64 = f64::NAN;
        let mut hd_3876: f64 = f64::NAN;
        let mut g_3877: f64 = f64::NAN;
        let mut q_2_8825: f64 = f64::NAN;
        m_3847 = f_3845.m_.get();
        w_3848 = m_3847.w_.get();
        h_3849 = m_3847.h_.get();
        s_3850 = (w_3848 + 2.0);
        A_3851 = m_3847.A_.get();
        H_3852 = m_3847.H_.get();
        U_3853 = m_3847.U_.get();
        r_3854 = f_3845.row_.get();
        t_3870 = (f_3845.t_.get() + f_3845.id_.get());
        fx_3871 = (0.17 / m_3847.sx_.get());
        fy_3872 = (0.17 / m_3847.sy_.get());
        ax_3873 = (2.5 * m_3847.sx_.get());
        ay_3874 = (2.1 * m_3847.sy_.get());
        hu_3875 = hw_3846.get(1);
        hd_3876 = (hw_3846.get(0) + hw_3846.get(2));
        y_3856 = (if tr(f_3845.fresh_.get()) { 0.0 } else { r_3854 });;
        'l1: while (y_3856 < h_3849) {
            g_3877 = (1.0 - ((0.6 * y_3856) / h_3849));;
            x_3855 = 0;;
            'l2: while ((x_3855 as f64) < w_3848) {
                'c2: {
                    p_3857 = ((y_3856 * w_3848) + (x_3855 as f64));;
                    q_3858 = ((((y_3856 + 1.0) * s_3850) + (x_3855 as f64)) + 1.0);;
                    if (((((A_3851.getf(q_3858) + A_3851.getf((q_3858 - 1.0))) + A_3851.getf((q_3858 + 1.0))) + A_3851.getf((q_3858 - s_3850))) + A_3851.getf((q_3858 + s_3850))) == 0.0) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    X_3859 = (((x_3855 + 1) as f64) + ((self.f_nz_591(((x_3855 as f64) * fx_3871), ((y_3856 * fy_3872) + (t_3870 * 0.1))) * ax_3873) * g_3877));;
                    Y_3860 = ((y_3856 + 1.0) + ((self.f_nz_591((((x_3855 as f64) * fx_3871) + 31.0), (((y_3856 * fy_3872) + (t_3870 * 0.13)) + 9.0)) * ay_3874) * g_3877));;
                    if (X_3859 < 1.0) {
                        X_3859 = 1.0;;
                    } else {
                        if (X_3859 > w_3848) {
                            X_3859 = w_3848;;
                        }
                    }
                    if (Y_3860 < 1.0) {
                        Y_3860 = 1.0;;
                    } else {
                        if (Y_3860 > h_3849) {
                            Y_3860 = h_3849;;
                        }
                    }
                    i_3861 = (i32f(X_3859) | i32i(0));;
                    j_3862 = (i32f(Y_3860) | i32i(0));;
                    u_3863 = (X_3859 - (i_3861 as f64));;
                    v_3864 = (Y_3860 - (j_3862 as f64));;
                    q_2_8825 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8825) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8825 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8825 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8825 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8825) * a_3865) + (H_3852.getf((q_2_8825 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8825 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8825 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8825) * a_3865) + (U_3853.getf((q_2_8825 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8825 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8825 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3892: &R<S20>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S20>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S22> = <R<S22>>::u();
        let mut R_3901: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3902: i64 = 0;
        let mut x_3903: i64 = 0;
        let mut y_3904: f64 = f64::NAN;
        let mut r_3905: [f64; 4] = <[f64; 4]>::u();
        let mut a_3906: f64 = f64::NAN;
        let mut e_3907: f64 = f64::NAN;
        let mut j_3908: f64 = f64::NAN;
        let mut d_3909: i64 = 0;
        let mut xs_3910: i64 = 0;
        let mut x0_3911: f64 = f64::NAN;
        let mut x1_3912: f64 = f64::NAN;
        let mut sl_3913: f64 = f64::NAN;
        let mut n_3914: f64 = f64::NAN;
        let mut c_3915: Ta<f64> = <Ta<f64>>::u();
        let mut K_3916: f64 = f64::NAN;
        m_3900 = f_3894.m_.get();
        R_3901 = m_3900.rn_.get();
        c_3915 = f_3894.c_.get();
        K_3916 = (148.0 * m_3900.sx_.get());
        i_3902 = 0;;
        'l1: while (i_3902 < R_3901.len()) {
            r_3905 = R_3901.get(i_3902);;
            x0_3911 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[1]) } else { (r_3905[0] + 10.0) }) * m_3900.sx_.get());;
            x1_3912 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[0]) } else { (r_3905[1] + 10.0) }) * m_3900.sx_.get());;
            sl_3913 = (((if m_3900.fl_.get() { (-1) } else { 1 }) as f64) * r_3905[3]);;
            x_3903 = i64f(m::ceil(x0_3911));;
            'l2: while (((x_3903 as f64) < x1_3912) && ((x_3903 as f64) < K_3916)) {
                'c2: {
                    if (m_3900.by_.r().geti(x_3903) < 0) {
                        break 'c2;
                    }
                    e_3907 = ((m::min(m::min(1.0, ((((x_3903 as f64) - x0_3911) + 1.0) / (7.0 * m_3900.sx_.get()))), ((x1_3912 - (x_3903 as f64)) / (7.0 * m_3900.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3903 as f64) * 0.23) / m_3900.sx_.get()) + 7.0), ((f_3894.t_.get() * 0.14) + ((i_3902 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3903 as f64) * 0.7), ((f_3894.t_.get() * 0.3) + 20.0))))) * f_3894.rain_.get());;
                    if (e_3907 <= 0.02) {
                        break 'c2;
                    }
                    y_3904 = (m_3900.Y_.get() + (m_3900.by_.r().geti(x_3903) as f64));;
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603_0(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
                    d_3909 = 0;;
                    'l3: while ((d_3909 as f64) < n_3914) {
                        'c3: {
                            xs_3910 = ((X_3898 + x_3903) - i64f(m::round(((((y_3904 + (d_3909 as f64)) - m_3900.Y_.get()) - (26.0 * m_3900.sy_.get())) * sl_3913))));;
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !tr(mask_3899.getf((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)))))) {
                                break 'c3;
                            }
                            a_3906 = (e_3907 * (1.0 - ((d_3909 as f64) / n_3914)));;
                            j_3908 = ((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)) * 3.0);;
                            { let t0 = j_3908; let t1 = buf_3895.getif(t0); let t2 = ((t1 as f64) + ((c_3915.get(6) - (buf_3895.getif(j_3908) as f64)) * a_3906)); buf_3895.setf(t0, t2);  };
                            { let t3 = (j_3908 + 1.0); let t4 = buf_3895.getif(t3); let t5 = ((t4 as f64) + ((c_3915.get(7) - (buf_3895.getif((j_3908 + 1.0)) as f64)) * a_3906)); buf_3895.setf(t3, t5);  };
                            { let t6 = (j_3908 + 2.0); let t7 = buf_3895.getif(t6); let t8 = ((t7 as f64) + ((c_3915.get(8) - (buf_3895.getif((j_3908 + 2.0)) as f64)) * a_3906)); buf_3895.setf(t6, t8);  };
                        }
                        d_3909 = d_3909 + 1;
                    }
                }
                x_3903 = x_3903 + 1;
            }
            i_3902 = i_3902 + 1;
        }
    }

    fn f_R_607(&self, sd_3923: f64, r_3934: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3923, (50 + { let o_ = r_3934.get(); r_3934.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S20>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S20>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S22> = <R<S22>>::u();
        let mut sd_3923: f64 = f64::NAN;
        let mut i_3924: i64 = 0;
        let mut k_3925: i64 = 0;
        let mut x_3926: i64 = 0;
        let mut y_3927: f64 = f64::NAN;
        let mut y0_3928: f64 = f64::NAN;
        let mut g_3929: f64 = f64::NAN;
        let mut n_3930: i64 = 0;
        let mut d_3931: i64 = 0;
        let mut v_3932: f64 = f64::NAN;
        let mut run_3933: f64 = f64::NAN;
        let r_3934 = Cell::new(0);
        let mut bn_3935: i64 = 0;
        let mut bx_3936: f64 = f64::NAN;
        let mut by_3937: f64 = f64::NAN;
        let mut len_3938: f64 = f64::NAN;
        let mut ok_3939: i64 = 0;
        let mut S_3940: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3941: i64 = 0;
        let mut best_3942: i64 = 0;
        let mut bo_3943: f64 = f64::NAN;
        let mut xx_3944: f64 = f64::NAN;
        let mut lean_3945: f64 = f64::NAN;
        let mut lean_2_8861: f64 = f64::NAN;
        let mut run_2_8862: i64 = 0;
        let mut x_3_8864: i64 = 0;
        let mut k_3_8866: i64 = 0;
        let mut k_4_8867: f64 = f64::NAN;
        let mut k_5_8868: i64 = 0;
        let mut k_6_8869: i64 = 0;
        let mut k_7_8870: i64 = 0;
        let mut y0_3_8872: f64 = f64::NAN;
        let mut g_3_8874: f64 = f64::NAN;
        let mut n_3_8876: f64 = f64::NAN;
        let mut y_3_8879: f64 = f64::NAN;
        let mut y_4_8880: i64 = 0;
        let mut v_3_8882: f64 = f64::NAN;
        let mut v_4_8883: f64 = f64::NAN;
        let mut xx_2_8884: f64 = f64::NAN;
        let mut d_2_8885: i64 = 0;
        let mut i_3_8887: i64 = 0;
        let mut bn_3_8889: i64 = 0;
        m_3922 = f_3917.m_.get();
        sd_3923 = ((f_3917.id_.get() + (f_3917.storm_.get() * 31.0)) + (f_3917.nb_.get() * 7.0));
        r_3934.set(0);
        S_3940 = Arr::<[f64; 3]>::of(vec![]);
        best_3942 = (-1);
        bo_3943 = -1.0;
        f_3917.pn_.set(0.0);;
        f_3917.bid_.set(f_3917.nb_.get());;
        lean_3945 = ((f_3917.free_.get()[0] + f_3917.free_.get()[1]) / 2.0);;
        run_3933 = (((f_3917.free_.get()[1] - f_3917.free_.get()[0]) * 0.5) + 6.0);;
        tr_3941 = 0;;
        'l1: while (tr_3941 < 18) {
            'c1: {
                x_3926 = i64f(m::round((lean_3945 + (((self.f_R_607(sd_3923, &r_3934) * 2.0) - 1.0) * run_3933))));;
                if (((x_3926 as f64) < (f_3917.x0_.get() + 4.0)) || ((x_3926 as f64) > (f_3917.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3925 = (x_3926 - X_3918);;
                if (((k_3925 < 0) || ((k_3925 as f64) >= m_3922.w_.get())) || (m_3922.by_.r().geti(k_3925) < 0)) {
                    break 'c1;
                }
                y0_3928 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3925) as f64));;
                g_3929 = self.f_gnd_603_0(&f_3917, x_3926);;
                ok_3939 = { let a_ = 0; n_3930 = a_; a_ };;
                y_3927 = y0_3928;;
                'l2: while (y_3927 < g_3929) {
                    n_3930 = n_3930 + 1;
                    if (!mask_3921.clone().some() || ((tr(mask_3921.getf(((y_3927 * bw_3919) + (x_3926 as f64)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0))))) {
                        ok_3939 = ok_3939 + 1;
                    }
                    y_3927 = y_3927 + 1.0;
                }
                if (n_3930 < 4) {
                    break 'c1;
                }
                v_3932 = (((((ok_3939 as f64) / (n_3930 as f64)) + (0.35 * m::min(1.0, (((m_3922.by_.r().geti(k_3925) - m_3922.ty_.r().geti(k_3925)) as f64) / (17.0 * m_3922.sy_.get()))))) - ((0.25 * m::abs(((x_3926 as f64) - f_3917.px_.get()))) / (f_3917.x1_.get() - f_3917.x0_.get()))) + (0.1 * self.f_R_607(sd_3923, &r_3934)));;
                if ((((ok_3939 as f64) / (n_3930 as f64)) > 0.6) && (v_3932 > bo_3943)) {
                    bo_3943 = v_3932;;
                    best_3942 = x_3926;;
                }
            }
            tr_3941 = tr_3941 + 1;
        }
        if (best_3942 < 0) {
            return;
        }
        x_3_8864 = best_3942;;
        k_3_8866 = (x_3_8864 - X_3918);;
        y0_3_8872 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8866) as f64));;
        g_3_8874 = self.f_gnd_603_0(&f_3917, x_3_8864);;
        f_3917.bx_.set((x_3_8864 as f64));;
        f_3917.by_.set(y0_3_8872);;
        n_3_8876 = (g_3_8874 - y0_3_8872);;
        lean_2_8861 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8882 = 0.0;;
        run_2_8862 = 0;;
        xx_3944 = (x_3_8864 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8879 = (y0_3_8872 - 3.0);;
        'l3: while (y_3_8879 < g_3_8874) {
            if ({ let o_ = run_2_8862; run_2_8862 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8864 as f64))) > (3.0 + (n_3_8876 * 0.2))) { (if (xx_3944 > (x_3_8864 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8867 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8882 = (((d_3931 as f64) * (if (k_4_8867 < 0.3) { 0.2 } else { (if (k_4_8867 < 0.65) { 0.5 } else { (if (k_4_8867 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8861);;
                run_2_8862 = (if ((v_3_8882 * v_3_8882) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8882), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8868 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8879, (if (y_3_8879 < y0_3_8872) { (0.35 + (0.2 * ((y_3_8879 - y0_3_8872) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8868 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8868 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8868) {
                    self.f_put_606(bn_3935, y_3_8879, (if (y_3_8879 < y0_3_8872) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8868 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8879, v_3_8882]);
            y_3_8879 = y_3_8879 + 1.0;
        }
        bn_3_8889 = (if (n_3_8876 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8887 = 0;;
        'l5: while (i_3_8887 < bn_3_8889) {
            'c5: {
                k_6_8869 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8887 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8889 as f64))) * n_3_8876))));;
                if (k_6_8869 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8869)[0];;
                by_3937 = S_3940.at(k_6_8869)[1];;
                d_2_8885 = (if ((i_3_8887 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8885 = (-d_2_8885);;
                }
                len_3938 = m::min(((g_3_8874 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8876)))) as f64));;
                v_4_8883 = ((d_2_8885 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8884 = (bx_3936 + (d_2_8885 as f64));;
                y_4_8880 = 1;;
                'l6: while ((y_4_8880 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8884)), (by_3937 + (y_4_8880 as f64)), (0.72 - ((0.5 * (y_4_8880 as f64)) / len_3938)), &f_3917);
                    k_7_8870 = i64f(m::round(xx_2_8884));;
                    xx_2_8884 = (xx_2_8884 + (v_4_8883 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8884)) - k_7_8870)).abs() > 1) && ((y_4_8880 as f64) < len_3938)) {
                        self.f_put_606((k_7_8870 + d_2_8885), (by_3937 + (y_4_8880 as f64)), (0.66 - ((0.5 * (y_4_8880 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8880 = y_4_8880 + 1;
                }
            }
            i_3_8887 = i_3_8887 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S20>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7588: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_7588 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7588; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7588) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7588 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7588 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7588 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7588 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S20>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: &Arr<f64>, mask_3957: &Arr<f64>) {
        let mut i_3958: i64 = 0;
        let mut x_3959: i64 = 0;
        let mut y_3960: i64 = 0;
        let mut a_3961: f64 = f64::NAN;
        let mut k_3963: i64 = 0;
        let mut b_3964: f64 = f64::NAN;
        let mut core_3965: f64 = f64::NAN;
        let mut hr_3966: f64 = f64::NAN;
        let mut hg_3967: i64 = 0;
        let mut hb_3968: f64 = f64::NAN;
        let mut q_3969: f64 = f64::NAN;
        let mut q_2_8897: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956.get(1)));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956.get(1)));
        if !same(f_3951.bid_.get(), f_3951.nb_.get()) {
            self.f_forge_605(&f_3951, X_3955, bw_3953, bh_3954, &mask_3957);
        }
        k_3963 = 0;;
        'l1: while (k_3963 < 2) {
            i_3958 = 0;;
            'l2: while ((i_3958 as f64) < f_3951.pn_.get()) {
                x_3959 = f_3951.pp_.r().geti((i_3958 * 2));;
                y_3960 = f_3951.pp_.r().geti(((i_3958 * 2) + 1));;
                a_3961 = f_3951.pa_.r().get(i_3958);;
                if !(k_3963 != 0) {
                    q_3969 = (((0.3 * b_3964) * a_3961) * a_3961);;
                    if (q_3969 > 0.02) {
                        self.f_dot_609((x_3959 - 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                        self.f_dot_609((x_3959 + 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                    }
                } else {
                    q_2_8897 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8897)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8897)), (hb_3968 + ((246.0 - hb_3968) * q_2_8897)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S20>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: &Arr<f64>, sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S22> = <R<S22>>::u();
        let mut c_3986: Ta<f64> = <Ta<f64>>::u();
        let mut w_3987: f64 = f64::NAN;
        let mut h_3988: f64 = f64::NAN;
        let mut X_3989: i64 = 0;
        let mut Y_3990: f64 = f64::NAN;
        let mut x_3991: f64 = f64::NAN;
        let mut y_3992: i64 = 0;
        let mut p_3993: f64 = f64::NAN;
        let mut a_3994: f64 = f64::NAN;
        let mut v_3995: f64 = f64::NAN;
        let mut g_3996: f64 = f64::NAN;
        let mut i_3997: i64 = 0;
        let mut j_3998: f64 = f64::NAN;
        let mut k_3999: f64 = f64::NAN;
        let mut q_4000: f64 = f64::NAN;
        let mut n_4001: f64 = f64::NAN;
        let mut H_4002: f64 = f64::NAN;
        let mut xa_4003: f64 = f64::NAN;
        let mut xb_4004: f64 = f64::NAN;
        let mut F_4005: f64 = f64::NAN;
        let mut e_4006: i64 = 0;
        let mut Z_4007: f64 = f64::NAN;
        let mut E_4008: R<S23> = <R<S23>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8899: f64 = f64::NAN;
        let mut R_2_8900: f64 = f64::NAN;
        let mut x_3_8903: f64 = f64::NAN;
        let mut x_4_8904: f64 = f64::NAN;
        let mut v_3_8906: f64 = f64::NAN;
        let mut v_4_8907: f64 = f64::NAN;
        let mut v_5_8908: f64 = f64::NAN;
        let mut v_6_8909: f64 = f64::NAN;
        let mut v_7_8910: f64 = f64::NAN;
        let mut v_8_8911: f64 = f64::NAN;
        let mut y_3_8913: f64 = f64::NAN;
        let mut y_4_8914: f64 = f64::NAN;
        let mut E_2_8916: R<S23> = <R<S23>>::u();
        let mut q_2_8917: f64 = f64::NAN;
        let mut p_3_8919: f64 = f64::NAN;
        let mut j_3_8922: f64 = f64::NAN;
        let mut i_3_8926: f64 = f64::NAN;
        m_3985 = f_3977.m_.get();
        c_3986 = f_3977.c_.get();
        e_4006 = 0;
        Z_4007 = m::min(1.0, (f_3977.sl_.get() * 7.0));
        lv_4012 = f_3977.levels_.get();
        if (!tr(f_3977.on_.get()) || !m_3985.clone().some()) {
            return;
        }
        w_3987 = m_3985.w_.get();;
        h_3988 = m_3985.h_.get();;
        L_4009 = m_3985.L_.r().get(0);;
        M_4010 = m_3985.L_.r().get(1);;
        X_3989 = i64f(m::round(f_3977.X_.get()));;
        Y_3990 = m_3985.Y_.get();;
        self.f_ramp_602(&f_3977, &hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, &hw_3981);
        hz_4013 = (if sky_3982.clone().some() { sky_3982.get((sky_3982.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3977.rain_.get() > 0.0) {
            self.f_rain_604(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &mask_3984);
        }
        F_4005 = f_3977.flash_.get();;
        if (F_4005 > 0.01) {
            R_4011 = ((15.0 * m_3985.sx_.get()) + 2.0);;
            x_3991 = (-L_4009);;
            'l1: while (x_3991 < (w_3987 + M_4010)) {
                v_3995 = (((x_3991 + (X_3989 as f64)) - f_3977.fx_.get()) / R_4011);;
                m_3985.gx_.r().setf((x_3991 + 50.0), m::exp(((-v_3995) * v_3995)));;
                x_3991 = x_3991 + 1.0;
            }
            R_2_8900 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8906 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8900);;
                if (v_3_8906 > 0.0) {
                    v_3_8906 = (v_3_8906 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8906) * v_3_8906)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8913 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8913 < h_3988) && ((y_3_8913 + Y_3990) < f_3977.y1_.get())) && ((y_3_8913 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8913 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8903 = xa_4003;;
            'l4: while (x_3_8903 < xb_4004) {
                'c4: {
                    e_2_8899 = 0.0;;
                    if ((x_3_8903 < 0.0) || (x_3_8903 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8903 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8903 < 0.0) { (((y_3_8913 * L_4009) - 1.0) - x_3_8903) } else { (((y_3_8913 * M_4010) + x_3_8903) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8899 = E_4008.m_.r().getf((if (x_3_8903 < 0.0) { (-1.0 - x_3_8903) } else { (x_3_8903 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8913 * w_3987) + x_3_8903);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8903 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8903));;
                            } else {
                                if (x_3_8903 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8903 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8913 + Y_3990) * bw_3979) + x_3_8903) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8907 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8899 != 0.0) {
                        v_4_8907 = (v_4_8907 + ((E_4008.v_.r().getf(q_4000) - v_4_8907) * e_2_8899));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8903 + 50.0)) * m_3985.gy_.r().getf(y_3_8913));;
                        v_4_8907 = (v_4_8907 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8907))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8908 = ((((i64f(m::floor(((v_4_8907 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8908 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8908 = 7.99;;
                        }
                        k_3999 = (v_5_8908 - ((i32f(v_5_8908) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8908) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8907) | i32i(0));;
                        v_4_8907 = (v_4_8907 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8907 } else { (if (v_4_8907 > 0.68) { ((v_4_8907 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3997 > 7) && (F_4005 == 0.0)) {
                        i_3997 = 7;;
                        k_3999 = 0.0;;
                    } else {
                        if (i_3997 > 8) {
                            i_3997 = 9;;
                            k_3999 = 0.0;;
                        }
                    }
                    q_4000 = ((i_3997 * 3) as f64);;
                    j_3998 = (j_3998 * 3.0);;
                    n_4001 = (H_4002 * (1.0 - g_3996));;
                    v_6_8909 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8909 = (v_6_8909 + ((hz_4013.get(0) - v_6_8909) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8909 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8910 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8910 = (v_7_8910 + ((hz_4013.get(1) - v_7_8910) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8910 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8911 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8911 = (v_8_8911 + ((hz_4013.get(2) - v_8_8911) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8911 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8903 = x_3_8903 + 1.0;
            }
            y_3_8913 = y_3_8913 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8914 = f_3977.y0_.get();;
            'l5: while (y_4_8914 < Y_3990) {
                x_4_8904 = f_3977.x0_.get();;
                'l6: while (x_4_8904 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8919 = (x_4_8904 - (X_3989 as f64));;
                        if ((p_3_8919 < (-L_4009)) || (p_3_8919 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8919 < 0.0) || (p_3_8919 >= w_3987)) {
                            E_2_8916 = m_3985.en_.r().get((if (p_3_8919 < 0.0) { 0 } else { 1 }));;
                            q_2_8917 = (if (p_3_8919 < 0.0) { (-1.0 - p_3_8919) } else { (p_3_8919 - w_3987) });;
                            if ((E_2_8916.k_.r().getf(q_2_8917) * m_3985.a_.r().get(E_2_8916.p_.r().getif(q_2_8917))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8919) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8922 = (((y_4_8914 * bw_3979) + x_4_8904) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8922 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8926 = (((Y_3990 * bw_3979) + x_4_8904) * 3.0);;
                        buf_3978.setif(j_3_8922, buf_3978.getif(i_3_8926));;
                        buf_3978.setif((j_3_8922 + 1.0), buf_3978.getif((i_3_8926 + 1.0)));;
                        buf_3978.setif((j_3_8922 + 2.0), buf_3978.getif((i_3_8926 + 2.0)));;
                    }
                    x_4_8904 = x_4_8904 + 1.0;
                }
                y_4_8914 = y_4_8914 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &hw_3981, &mask_3984);
        }
    }

    fn f_front9_977(&self, k_6856: &R<S9>, S_6857: &R<S6>, Q_6858: &Arr<Arr<f64>>) {
        if !tr(S_6857.sf9_.r().on_.get()) {
            return;
        }
        self.g_HW9_6523.set(0, k_6856.dw_.get());;
        self.g_HW9_6523.set(1, k_6856.uW_.get());;
        self.g_HW9_6523.set(2, k_6856.nW_.get());;
        self.f_draw_610(&S_6857.sf9_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HW9_6523, &Arr::<Arr<f64>>::of(vec![Q_6858.get(0), Q_6858.get(1), Q_6858.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
    }

    fn f_rainbow_1033(&self, k_7481: &R<S9>, S_7482: &R<S6>) {
        let mut a_7483: f64 = f64::NAN;
        let mut x_7484: i64 = 0;
        let mut y_7485: i64 = 0;
        let mut d_7486: f64 = f64::NAN;
        a_7483 = S_7482.d[30].get();
        if (a_7483 < 0.02) {
            return;
        }
        if !self.g_RQ_6612.get().some() {
            self.g_RQ_6612.set((Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) }));;
        }
        y_7485 = 6;;
        'l1: while (y_7485 < 50) {
            x_7484 = 20;;
            'l2: while (x_7484 < 128) {
                d_7486 = m::sqrt(((((x_7484 - 86) * (x_7484 - 86)) + ((y_7485 - 54) * (y_7485 - 54))) as f64));;
                if ((d_7486 < 48.0) && (d_7486 >= 41.0)) {
                    self.f_dot9_969_0(x_7484, y_7485, &self.g_RQ_6612.r().get(5.min((i32f((((48.0 - d_7486) / 7.0) * 6.0)) | i32i(0)))), ((0.58 * a_7483) * m::min(m::min(1.0, ((48.0 - d_7486) * 1.2)), ((d_7486 - 40.4) * 1.2))));
                }
                x_7484 = x_7484 + 1;
            }
            y_7485 = y_7485 + 1;
        }
    }

    fn f_pool_982(&self, S_6920: &R<S6>, x_6921: i64, y_6922: i64) -> f64 {
        let mut a_6923: f64 = f64::NAN;
        let mut b_6924: f64 = f64::NAN;
        let mut d_6925: f64 = f64::NAN;
        a_6923 = ((((x_6921 as f64) + (((y_6922 - 44) as f64) * 0.8)) - S_6920.d[22].get()) / 21.0);
        b_6924 = (((((x_6921 as f64) + (((y_6922 - 40) as f64) * 0.8)) - S_6920.d[22].get()) - 66.0) / 26.0);
        d_6925 = m::min(m::min(m::abs(a_6923), m::abs(b_6924)), m::abs((((((x_6921 as f64) + (((y_6922 - 40) as f64) * 0.8)) - S_6920.d[22].get()) + 66.0) / 21.0)));;
        return (0.44 * self.f_smooth01_150_2(d_6925, 0.72, 1.12));
    }

    fn f_bay_980(&self, k_6874: &R<S9>, S_6875: &R<S6>, Q_6876: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6877: i64 = 0;
        let mut x_6878: i64 = 0;
        let mut i_6879: i64 = 0;
        let mut j_6880: i64 = 0;
        let mut t_6881: f64 = f64::NAN;
        let mut a_6882: f64 = f64::NAN;
        let mut b_6883: f64 = f64::NAN;
        let mut n_6884: i64 = 0;
        let mut q0_6885: f64 = f64::NAN;
        let mut q1_6886: f64 = f64::NAN;
        let mut q2_6887: f64 = f64::NAN;
        let mut f_6888: f64 = f64::NAN;
        let mut FR_6889: Arr<f64> = <Arr<f64>>::u();
        let mut GR9_6890: Arr<f64> = <Arr<f64>>::u();
        let mut WF_6891: Arr<f64> = <Arr<f64>>::u();
        let mut WN_6892: Arr<f64> = <Arr<f64>>::u();
        let mut WL_6893: Arr<f64> = <Arr<f64>>::u();
        let mut FM_6894: Arr<f64> = <Arr<f64>>::u();
        let mut rg_6895: f64 = f64::NAN;
        let mut sun_6896: f64 = f64::NAN;
        let mut mo_6897: f64 = f64::NAN;
        let mut sx_6898: i64 = 0;
        let mut G_6899: Arr<f64> = <Arr<f64>>::u();
        let mut gv_6900: f64 = f64::NAN;
        let mut wd_6901: f64 = f64::NAN;
        let mut cv_6902: f64 = f64::NAN;
        let mut sc_6903: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6904: f64 = f64::NAN;
        let mut D_6905: Arr<f64> = <Arr<f64>>::u();
        let mut SD_6906: Arr<f64> = <Arr<f64>>::u();
        let mut swash_6907: f64 = f64::NAN;
        let mut a_2_9825: f64 = f64::NAN;
        let mut a_3_9826: f64 = f64::NAN;
        let mut a_4_9827: f64 = f64::NAN;
        let mut a_5_9828: f64 = f64::NAN;
        let mut a_6_9829: f64 = f64::NAN;
        let mut a_7_9830: f64 = f64::NAN;
        let mut a_8_9831: f64 = f64::NAN;
        let mut a_9_9832: f64 = f64::NAN;
        let mut a_10_9833: f64 = f64::NAN;
        let mut a_11_9834: f64 = f64::NAN;
        let mut b_2_9839: f64 = f64::NAN;
        let mut b_3_9840: f64 = f64::NAN;
        let mut b_4_9841: f64 = f64::NAN;
        t_6881 = k_6874.t_.get();
        FR_6889 = Q_6876.get(7);
        GR9_6890 = Q_6876.get(9);
        WF_6891 = k_6874.wf9_.get();
        WN_6892 = k_6874.wn9_.get();
        WL_6893 = k_6874.wl9_.get();
        FM_6894 = k_6874.wt_.get();
        rg_6895 = S_6875.d[9].get();
        sun_6896 = k_6874.sun_.get();
        mo_6897 = k_6874.moon_.get();
        G_6899 = (if (sun_6896 > mo_6897) { k_6874.gl1_.get() } else { k_6874.gl2_.get() });
        gv_6900 = (if (sun_6896 > mo_6897) { (sun_6896 - mo_6897) } else { ((mo_6897 - sun_6896) * 0.8) });
        cv_6902 = S_6875.d[5].get();
        sc_6903 = k_6874.sc_.get();
        sh_6904 = k_6874.shade_.get();
        D_6905 = k_6874.shq_.get();
        SD_6906 = k_6874.sand_.get();
        swash_6907 = (((m::sin((t_6881 * 0.55)) * 0.8) + (rg_6895 * 0.9)) - 0.1);
        sx_6898 = (if (sun_6896 > mo_6897) { 22 } else { 11 });;
        y_6877 = 33;;
        'l1: while (y_6877 < 64) {
            f_6888 = m::pow(self.f_clamp_2_0((((y_6877 - 39) as f64) / 22.0), 0, 1), 0.75);;
            wd_6901 = (2.2 + (((y_6877 - 39) as f64) * 0.34));;
            x_6878 = 0;; i_6879 = (y_6877 * 128);; j_6880 = (i_6879 * 3);;
            'l2: while (x_6878 < 128) {
                'c2: {
                    n_6884 = self.g_GT_6478.r().geti(i_6879);;
                    if (n_6884 == 1) {
                        a_6882 = (1.0 - self.g_GA_6479.r().get(i_6879));;
                        q0_6885 = (FR_6889.get(0) + (((GR9_6890.get(0) - FR_6889.get(0)) * 0.45) * a_6882));;
                        q1_6886 = (FR_6889.get(1) + (((GR9_6890.get(1) - FR_6889.get(1)) * 0.45) * a_6882));;
                        q2_6887 = (FR_6889.get(2) + (((GR9_6890.get(2) - FR_6889.get(2)) * 0.45) * a_6882));;
                        if (cv_6902 > 0.02) {
                            a_2_9825 = (((cv_6902 * 0.62) * a_6882) + (cv_6902 * 0.2));;
                            q0_6885 = (q0_6885 + ((sc_6903.get(0) - q0_6885) * a_2_9825));;
                            q1_6886 = (q1_6886 + ((sc_6903.get(1) - q1_6886) * a_2_9825));;
                            q2_6887 = (q2_6887 + ((sc_6903.get(2) - q2_6887) * a_2_9825));;
                        }
                    } else {
                        if (n_6884 == 3) {
                            a_3_9826 = self.g_GA_6479.r().get(i_6879);;
                            q0_6885 = (WF_6891.get(0) + ((WN_6892.get(0) - WF_6891.get(0)) * a_3_9826));;
                            q1_6886 = (WF_6891.get(1) + ((WN_6892.get(1) - WF_6891.get(1)) * a_3_9826));;
                            q2_6887 = (WF_6891.get(2) + ((WN_6892.get(2) - WF_6891.get(2)) * a_3_9826));;
                            b_6883 = (self.f_n2_946((((x_6878 as f64) * (0.11 - (f_6888 * 0.045))) + (S_6875.d[19].get() * (0.5 + (f_6888 * 0.5)))), (((y_6877 as f64) * (1.25 - (f_6888 * 0.4))) + 3.0)) - 0.5);;
                            b_2_9839 = (if (b_6883 > 0.12) { ((b_6883 - 0.12) * (1.5 + (rg_6895 * 2.0))) } else { (if (b_6883 < (-0.14)) { ((b_6883 + 0.14) * (0.45 + (rg_6895 * 0.6))) } else { 0.0 }) });;
                            if (b_2_9839 > 0.0) {
                                if (b_2_9839 > 0.7) {
                                    b_2_9839 = 0.7;;
                                }
                                q0_6885 = (q0_6885 + ((WL_6893.get(0) - q0_6885) * b_2_9839));;
                                q1_6886 = (q1_6886 + ((WL_6893.get(1) - q1_6886) * b_2_9839));;
                                q2_6887 = (q2_6887 + ((WL_6893.get(2) - q2_6887) * b_2_9839));;
                            } else {
                                b_3_9840 = (1.0 + (b_2_9839 * 0.7));;
                                q0_6885 = (q0_6885 * b_3_9840);;
                                q1_6886 = (q1_6886 * b_3_9840);;
                                q2_6887 = (q2_6887 * b_3_9840);;
                            }
                            if (gv_6900 > 0.03) {
                                a_4_9827 = (1.0 - (m::abs((((x_6878 - sx_6898) as f64) + ((self.f_n2_946(((x_6878 as f64) * 0.11), (((y_6877 as f64) * 0.9) + (t_6881 * 0.7))) - 0.5) * 7.0))) / wd_6901));;
                                if (a_4_9827 > 0.0) {
                                    a_5_9828 = (m::min(0.85, (a_4_9827 * 1.5)) * gv_6900);;
                                    q0_6885 = (q0_6885 + ((G_6899.get(0) - q0_6885) * a_5_9828));;
                                    q1_6886 = (q1_6886 + ((G_6899.get(1) - q1_6886) * a_5_9828));;
                                    q2_6887 = (q2_6887 + ((G_6899.get(2) - q2_6887) * a_5_9828));;
                                }
                            }
                            if (sh_6904 > 0.02) {
                                a_6_9829 = ((self.f_pool_982(&S_6875, x_6878, y_6877) * sh_6904) * 0.7);;
                                q0_6885 = (q0_6885 + ((D_6905.get(0) - q0_6885) * a_6_9829));;
                                q1_6886 = (q1_6886 + ((D_6905.get(1) - q1_6886) * a_6_9829));;
                                q2_6887 = (q2_6887 + ((D_6905.get(2) - q2_6887) * a_6_9829));;
                            }
                            if ((x_6878 < 58) && (y_6877 > 45)) {
                                a_7_9830 = (self.g_GD_6481.r().get(i_6879) - 3.0);;
                                b_4_9841 = (1.6 + swash_6907);;
                                if (a_7_9830 < b_4_9841) {
                                    a_8_9831 = (if (a_7_9830 < (b_4_9841 - 1.3)) { 0.35 } else { 0.85 });;
                                    q0_6885 = (q0_6885 + ((FM_6894.get(0) - q0_6885) * a_8_9831));;
                                    q1_6886 = (q1_6886 + ((FM_6894.get(1) - q1_6886) * a_8_9831));;
                                    q2_6887 = (q2_6887 + ((FM_6894.get(2) - q2_6887) * a_8_9831));;
                                }
                            }
                        } else {
                            if (n_6884 == 5) {
                                q0_6885 = SD_6906.get(0);;
                                q1_6886 = SD_6906.get(1);;
                                q2_6887 = SD_6906.get(2);;
                                a_9_9832 = ((-3.0 - self.g_GD_6481.r().get(i_6879)) + swash_6907);;
                                if (a_9_9832 > (-1.4)) {
                                    a_10_9833 = (if (a_9_9832 > (-0.4)) { 0.8 } else { 0.3 });;
                                    q0_6885 = (q0_6885 + ((FM_6894.get(0) - q0_6885) * a_10_9833));;
                                    q1_6886 = (q1_6886 + ((FM_6894.get(1) - q1_6886) * a_10_9833));;
                                    q2_6887 = (q2_6887 + ((FM_6894.get(2) - q2_6887) * a_10_9833));;
                                } else {
                                    if (cv_6902 > 0.3) {
                                        a_11_9834 = ((cv_6902 - 0.3) * 1.2);;
                                        q0_6885 = (q0_6885 + ((sc_6903.get(0) - q0_6885) * a_11_9834));;
                                        q1_6886 = (q1_6886 + ((sc_6903.get(1) - q1_6886) * a_11_9834));;
                                        q2_6887 = (q2_6887 + ((sc_6903.get(2) - q2_6887) * a_11_9834));;
                                    }
                                }
                            } else {
                                break 'c2;
                            }
                        }
                    }
                    l_g_fb_5.set(j_6880, q0_6885);;
                    l_g_fb_5.set((j_6880 + 1), q1_6886);;
                    l_g_fb_5.set((j_6880 + 2), q2_6887);;
                }
                x_6878 = x_6878 + 1; i_6879 = i_6879 + 1; j_6880 = (j_6880 + 3);;
            }
            y_6877 = y_6877 + 1;
        }
    }

    fn f_R9_968_0(&self, x_6760: f64, y_6761: f64, w_6762: f64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: f64 = f64::NAN;
        let mut b_6766: f64 = f64::NAN;
        let mut c_6767: f64 = f64::NAN;
        let mut d_6768: f64 = f64::NAN;
        let mut i_6769: f64 = f64::NAN;
        let mut j_6770: f64 = f64::NAN;
        let mut n_6771: f64 = f64::NAN;
        a_6765 = m::max((self.g_X0_6503.get() as f64), x_6760);
        b_6766 = m::min((self.g_X1_6504.get() as f64), (x_6760 + w_6762));
        c_6767 = m::max(0.0, y_6761);
        d_6768 = m::min((self.g_Y1_6506.get() as f64), (y_6761 + (h_6763 as f64)));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while (i_6769 < b_6766) {
                n_6771 = (((j_6770 * 128.0) + i_6769) * 3.0);
                l_g_fb_5.setf(n_6771, q_6764.get(0));;
                l_g_fb_5.setf((n_6771 + 1.0), q_6764.get(1));;
                l_g_fb_5.setf((n_6771 + 2.0), q_6764.get(2));;
                i_6769 = i_6769 + 1.0;
            }
            j_6770 = j_6770 + 1.0;
        }
    }

    fn f_dot9_969_1(&self, x_6772: f64, y_6773: f64, q_6774: &Arr<f64>, a_6775: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6775 = a_6775;
        let mut n_6776: i64 = 0;
        let mut x_2_9757: i64 = 0;
        let mut y_2_9758: i64 = 0;
        x_2_9757 = i64f(m::round(x_6772));;
        y_2_9758 = i64f(m::round(y_6773));;
        if ((((x_2_9757 < self.g_X0_6503.get()) || (x_2_9757 >= self.g_X1_6504.get())) || (y_2_9758 < 0)) || (y_2_9758 >= self.g_Y1_6506.get())) {
            return;
        }
        n_6776 = (((y_2_9758 * 128) + x_2_9757) * 3);
        if a_6775.is_nan() {
            a_6775 = 1.0;;
        }
        { let t0 = n_6776; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6774.get(0) - (l_g_fb_5.geti(n_6776) as f64)) * a_6775)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6776 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6774.get(1) - (l_g_fb_5.geti((n_6776 + 1)) as f64)) * a_6775)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6776 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6774.get(2) - (l_g_fb_5.geti((n_6776 + 2)) as f64)) * a_6775)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_hamlet9_983(&self, k_6926: &R<S9>, S_6927: &R<S6>, Q_6928: &Arr<Arr<f64>>) {
        let mut a_6929: Arr<f64> = <Arr<f64>>::u();
        let mut r_6930: Arr<f64> = <Arr<f64>>::u();
        let mut s_6931: Arr<f64> = <Arr<f64>>::u();
        let mut v_6932: f64 = f64::NAN;
        let mut sn_6933: bool = false;
        a_6929 = self.f_mix_615(&self.f_nq_967(&k_6926, &Arr::of(vec![255.0, 240.0, 220.0])), &Q_6928.get(7), 0.25);
        r_6930 = self.f_mix_615(&self.f_nq_967(&k_6926, &Arr::of(vec![232.0, 112.0, 92.0])), &Q_6928.get(7), 0.3);
        s_6931 = self.f_mix_615(&self.f_nq_967(&k_6926, &Arr::of(vec![108.0, 124.0, 172.0])), &Q_6928.get(7), 0.3);
        v_6932 = m::max((1.0 - k_6926.dw_.get()), (S_6927.d[14].get() * 0.7));
        sn_6933 = (S_6927.d[5].get() > 0.42);
        if sn_6933 {
            r_6930 = { let a_ = self.f_mix_615(&k_6926.sc_.get(), &Q_6928.get(7), 0.2); s_6931 = a_.clone(); a_ };;
        }
        (Arr::<R<S27>>::of(vec![R::new(S27 { _0_: Cell::new(5.0), _1_: Cell::new(36.0), _2_: Cell::new(3.0), _3_: JC::new(r_6930.clone()) }), R::new(S27 { _0_: Cell::new(10.0), _1_: Cell::new(35.0), _2_: Cell::new(4.0), _3_: JC::new(s_6931.clone()) }), R::new(S27 { _0_: Cell::new(16.0), _1_: Cell::new(36.0), _2_: Cell::new(3.0), _3_: JC::new(r_6930.clone()) }), R::new(S27 { _0_: Cell::new(21.0), _1_: Cell::new(37.0), _2_: Cell::new(3.0), _3_: JC::new(r_6930.clone()) })])).for_each(|b0_: R<S27>, b1_: i64| { let mut h_6934: R<S27> = b0_; let mut n_6935: i64 = b1_;         self.f_R9_968_0(h_6934._0_.get(), h_6934._1_.get(), h_6934._2_.get(), 2, &a_6929);
        self.f_R9_968_0(h_6934._0_.get(), (h_6934._1_.get() - 1.0), h_6934._2_.get(), 1, &h_6934._3_.get());
        if (v_6932 > 0.1) {
            self.f_dot9_969_1((h_6934._0_.get() + 1.0), (h_6934._1_.get() + 1.0), &self.f_C_1(&Arr::of(vec![255.0, 212.0, 104.0])), v_6932);
        }
 });
    }

    fn f_meadow_986(&self, k_6951: &R<S9>, S_6952: &R<S6>, Q_6953: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut R_6954: Ta<f32> = <Ta<f32>>::u();
        let mut i_6955: i64 = 0;
        let mut j_6956: i64 = 0;
        let mut x_6957: i64 = 0;
        let mut y_6958: i64 = 0;
        let mut n_6959: i64 = 0;
        let mut a_6960: f64 = f64::NAN;
        let mut v_6961: f64 = f64::NAN;
        let mut d_6962: f64 = f64::NAN;
        let mut g_6963: f64 = f64::NAN;
        let mut am_6964: f64 = f64::NAN;
        let mut dw_6965: f64 = f64::NAN;
        let mut uw_6966: f64 = f64::NAN;
        let mut nw_6967: f64 = f64::NAN;
        let mut sc_6968: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6969: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6970: Arr<f64> = <Arr<f64>>::u();
        let mut cov_6971: f64 = f64::NAN;
        let mut sh_6972: f64 = f64::NAN;
        let mut D_6973: Arr<f64> = <Arr<f64>>::u();
        let mut P_6974: Arr<f64> = <Arr<f64>>::u();
        let mut wet_6975: f64 = f64::NAN;
        let mut WA_6976: Arr<f64> = <Arr<f64>>::u();
        let mut t_6977: f64 = f64::NAN;
        let mut q0_6978: f64 = f64::NAN;
        let mut q1_6979: f64 = f64::NAN;
        let mut q2_6980: f64 = f64::NAN;
        let mut c_6981: f64 = f64::NAN;
        let mut sl_6982: f64 = f64::NAN;
        let mut fw_6983: f64 = f64::NAN;
        let mut gx_6984: f64 = f64::NAN;
        let mut ga_6985: f64 = f64::NAN;
        let mut u_6986: f64 = f64::NAN;
        let mut w_6987: f64 = f64::NAN;
        let mut v_2_9862: f64 = f64::NAN;
        let mut a_2_9864: f64 = f64::NAN;
        let mut a_3_9865: f64 = f64::NAN;
        let mut a_4_9866: f64 = f64::NAN;
        let mut a_5_9867: f64 = f64::NAN;
        let mut a_6_9868: f64 = f64::NAN;
        let mut a_7_9869: f64 = f64::NAN;
        let mut a_8_9870: f64 = f64::NAN;
        let mut a_9_9871: f64 = f64::NAN;
        let mut a_10_9872: f64 = f64::NAN;
        let mut u_3_9875: f64 = f64::NAN;
        let mut u_4_9876: f64 = f64::NAN;
        let mut u_5_9877: f64 = f64::NAN;
        let mut n_2_9878: i64 = 0;
        let mut c_3_9884: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9885: f64 = f64::NAN;
        let mut w_2_9886: f64 = f64::NAN;
        R_6954 = self.f_rampF_966(&Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_6953.get(13), &Q_6953.get(3), 0.18), Q_6953.get(13), Q_6953.get(12), Q_6953.get(12), Q_6953.get(11), self.f_mix_615(&Q_6953.get(11), &k_6951.wt_.get(), 0.22)]), 24);
        g_6963 = S_6952.d[16].get();
        am_6964 = (0.09 + m::min(0.34, (S_6952.d[8].get() * 0.4)));
        dw_6965 = k_6951.dw_.get();
        uw_6966 = k_6951.uW_.get();
        nw_6967 = k_6951.nW_.get();
        sc_6968 = k_6951.sc_.get();
        s2_6969 = k_6951.sc2_.get();
        s3_6970 = k_6951.sc3_.get();
        cov_6971 = S_6952.d[5].get();
        sh_6972 = k_6951.shade_.get();
        D_6973 = k_6951.shq_.get();
        P_6974 = k_6951.pth_.get();
        wet_6975 = S_6952.d[7].get();
        WA_6976 = Q_6953.get(10);
        t_6977 = k_6951.t_.get();
        sl_6982 = k_6951.sl_.get();
        fw_6983 = S_6952.d[6].get();
        gx_6984 = (150.0 - (S_6952.d[20].get() * 46.0));
        ga_6985 = (if (S_6952.d[20].get() < 4.5) { ((0.2 + m::min(0.25, (S_6952.d[8].get() * 0.3))) * (1.0 - cov_6971)) } else { 0.0 });
        y_6958 = 44;;
        'l1: while (y_6958 < 64) {
            x_6957 = 0;; i_6955 = (y_6958 * 128);; j_6956 = (i_6955 * 3);;
            'l2: while (x_6957 < 128) {
                'c2: {
                    if (self.g_GT_6478.r().geti(i_6955) != 4) {
                        break 'c2;
                    }
                    d_6962 = self.g_GD_6481.r().get(i_6955);;
                    v_6961 = (((self.g_GA_6479.r().get(i_6955) * dw_6965) + (self.g_GB_6480.r().get(i_6955) * uw_6966)) + (self.g_GN_6482.r().get(i_6955) * nw_6967));;
                    a_6960 = self.f_n2_946(((((x_6957 as f64) * 0.052) + g_6963) + (d_6962 * 0.045)), (((d_6962 * 0.11) + ((x_6957 as f64) * 0.018)) + 3.0));;
                    a_2_9864 = (if (a_6960 > 0.56) { ((a_6960 - 0.56) * 3.6) } else { ((a_6960 - 0.56) * 1.1) });;
                    v_6961 = (v_6961 + (((a_2_9864 * am_6964) * (1.0 - cov_6971)) * 2.0));;
                    if (ga_6985 > 0.0) {
                        u_6986 = ((((x_6957 as f64) - gx_6984) + (d_6962 * 0.9)) - ((d_6962 * d_6962) * 0.03));;
                        if ((u_6986 > -4.0) && (u_6986 < 16.0)) {
                            v_6961 = (v_6961 + (ga_6985 * (if (u_6986 < 0.0) { (1.0 + (u_6986 / 4.0)) } else { (1.0 - (u_6986 / 16.0)) })));;
                        }
                    }
                    n_6959 = (i32f((v_6961 * 21.0)) | i32i(0));;
                    n_2_9878 = (if (n_6959 < 0) { 0 } else { (if (n_6959 > 23) { 23 } else { n_6959 }) });;
                    n_2_9878 = (n_2_9878 * 3);;
                    q0_6978 = R_6954.get(n_2_9878);;
                    q1_6979 = R_6954.get((n_2_9878 + 1));;
                    q2_6980 = R_6954.get((n_2_9878 + 2));;
                    a_3_9865 = self.g_GP_6484.r().get(i_6955);;
                    if (a_3_9865 > 0.0) {
                        a_3_9865 = (a_3_9865 * 0.5);;
                        q0_6978 = (q0_6978 + ((P_6974.get(0) - q0_6978) * a_3_9865));;
                        q1_6979 = (q1_6979 + ((P_6974.get(1) - q1_6979) * a_3_9865));;
                        q2_6980 = (q2_6980 + ((P_6974.get(2) - q2_6980) * a_3_9865));;
                    }
                    if (cov_6971 > 0.02) {
                        a_4_9866 = self.f_clamp_2_0((((((cov_6971 * 1.5) - self.g_GC9_6483.r().get(i_6955)) - ((self.g_GS_6485.r().get(i_6955) - self.g_GC9_6483.r().get(i_6955)) * sl_6982)) - (if ((self.g_GP_6484.r().get(i_6955) > 0.4) && (cov_6971 < 0.8)) { 0.3 } else { 0.0 })) * (5.0 + (sl_6982 * 9.0))), 0, 1);;
                        if (sl_6982 > 0.0) {
                            c_6981 = (1.0 - ((0.14 * sl_6982) * (1.0 - a_4_9866)));;
                            q0_6978 = (q0_6978 * c_6981);;
                            q1_6979 = (q1_6979 * c_6981);;
                            q2_6980 = (q2_6980 * c_6981);;
                        }
                        if (a_4_9866 > 0.0) {
                            v_2_9862 = (((self.g_GA_6479.r().get(i_6955) * dw_6965) + (self.g_GB_6480.r().get(i_6955) * uw_6966)) + (self.g_GN_6482.r().get(i_6955) * nw_6967));;
                            c_3_9884 = (if (v_2_9862 > 0.72) { sc_6968.clone() } else { (if (v_2_9862 > 0.44) { s2_6969.clone() } else { s3_6970.clone() }) });;
                            q0_6978 = (q0_6978 + ((c_3_9884.get(0) - q0_6978) * a_4_9866));;
                            q1_6979 = (q1_6979 + ((c_3_9884.get(1) - q1_6979) * a_4_9866));;
                            q2_6980 = (q2_6980 + ((c_3_9884.get(2) - q2_6980) * a_4_9866));;
                        }
                    }
                    if ((wet_6975 > 0.04) && (self.g_GP_6484.r().get(i_6955) > 0.15)) {
                        a_5_9867 = ((self.g_GP_6484.r().get(i_6955) * wet_6975) * (0.55 + (0.45 * self.f_n2_946(((x_6957 as f64) * 0.5), ((d_6962 * 0.5) - (t_6977 * 3.4))))));;
                        if (a_5_9867 > 0.9) {
                            a_5_9867 = 0.9;;
                        }
                        q0_6978 = (q0_6978 + ((WA_6976.get(0) - q0_6978) * a_5_9867));;
                        q1_6979 = (q1_6979 + ((WA_6976.get(1) - q1_6979) * a_5_9867));;
                        q2_6980 = (q2_6980 + ((WA_6976.get(2) - q2_6980) * a_5_9867));;
                    }
                    if ((fw_6983 > 0.03) && (y_6958 > 53)) {
                        u_3_9875 = (((x_6957 - 104) as f64) / 17.0);;
                        w_6987 = (((y_6958 - 59) as f64) / 2.8);;
                        a_6_9868 = ((u_3_9875 * u_3_9875) + (w_6987 * w_6987));;
                        u_4_9876 = (((x_6957 - 72) as f64) / 13.0);;
                        w_2_9886 = (((y_6958 - 61) as f64) / 2.2);;
                        a_7_9869 = m::min(a_6_9868, ((u_4_9876 * u_4_9876) + (w_2_9886 * w_2_9886)));;
                        a_8_9870 = ((((fw_6983 * 1.15) - a_7_9869) - ((self.g_GC9_6483.r().get(i_6955) - 0.5) * 0.5)) * 5.0);;
                        if (a_8_9870 > 0.0) {
                            a_9_9871 = m::min(0.86, a_8_9870);;
                            c_4_9885 = (if (self.f_n2_946((((x_6957 as f64) * 0.24) + (t_6977 * 0.8)), ((y_6958 as f64) * 1.3)) > 0.6) { 0.3 } else { 0.0 });;
                            u_5_9877 = (WA_6976.get(0) * (0.9 - (0.1 * c_4_9885)));;
                            q0_6978 = (q0_6978 + (((WA_6976.get(0) + ((k_6951.wt_.r().get(0) - WA_6976.get(0)) * c_4_9885)) - q0_6978) * a_9_9871));;
                            q1_6979 = (q1_6979 + (((WA_6976.get(1) + ((k_6951.wt_.r().get(1) - WA_6976.get(1)) * c_4_9885)) - q1_6979) * a_9_9871));;
                            q2_6980 = (q2_6980 + (((WA_6976.get(2) + ((k_6951.wt_.r().get(2) - WA_6976.get(2)) * c_4_9885)) - q2_6980) * a_9_9871));;
                        }
                    }
                    if (sh_6972 > 0.02) {
                        a_10_9872 = (self.f_pool_982(&S_6952, x_6957, y_6958) * sh_6972);;
                        q0_6978 = (q0_6978 + ((D_6973.get(0) - q0_6978) * a_10_9872));;
                        q1_6979 = (q1_6979 + ((D_6973.get(1) - q1_6979) * a_10_9872));;
                        q2_6980 = (q2_6980 + ((D_6973.get(2) - q2_6980) * a_10_9872));;
                    }
                    l_g_fb_5.set(j_6956, q0_6978);;
                    l_g_fb_5.set((j_6956 + 1), q1_6979);;
                    l_g_fb_5.set((j_6956 + 2), q2_6980);;
                }
                x_6957 = x_6957 + 1; i_6955 = i_6955 + 1; j_6956 = (j_6956 + 3);;
            }
            y_6958 = y_6958 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1388: f64, a_1389: f64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / ((b_1390 as f64) - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_crests_981(&self, k_6908: &R<S9>, S_6909: &R<S6>) {
        let mut v_6910: f64 = f64::NAN;
        let mut i_6911: i64 = 0;
        let mut x_6912: f64 = f64::NAN;
        let mut y_6913: i64 = 0;
        let mut n_6914: f64 = f64::NAN;
        let mut j_6915: i64 = 0;
        let mut h_6916: f64 = f64::NAN;
        let mut p_6917: f64 = f64::NAN;
        let mut a_6918: f64 = f64::NAN;
        let mut i2_6919: i64 = 0;
        v_6910 = self.f_smooth01_150_4(S_6909.d[9].get(), 0.25, 1);
        if (v_6910 < 0.03) {
            return;
        }
        i_6911 = 0;;
        'l1: while (i_6911 < 16) {
            'c1: {
                h_6916 = self.f_hsh_84_0(((i_6911 * 13) + 5));;
                if (h_6916 > (v_6910 * 1.1)) {
                    break 'c1;
                }
                y_6913 = (41 + ((i_6911 * 7) % 20));;
                p_6917 = (0.4 + (((y_6913 - 40) as f64) * 0.05));;
                x_6912 = (128.0 - ((((S_6909.d[19].get() * 11.0) * p_6917) + ((i_6911 * 37) as f64)) % 150.0));;
                n_6914 = ((3.0 + (((y_6913 - 40) as f64) * 0.28)) + (v_6910 * 3.0));;
                a_6918 = (m::sin((self.f_clamp_2_0(((((S_6909.d[19].get() * 0.9) + (h_6916 * 7.0)) % 3.0) / 2.0), 0, 1) * 3.141592653589793)) * 0.95);;
                if (a_6918 < 0.08) {
                    break 'c1;
                }
                y_6913 = (y_6913 + i64f(m::round((m::sin(((S_6909.d[19].get() * 2.0) + (i_6911 as f64))) * 0.6))));;
                j_6915 = 0;;
                'l2: while ((j_6915 as f64) < n_6914) {
                    'c2: {
                        i2_6919 = i64f(m::round((x_6912 + (j_6915 as f64))));;
                        if (((i2_6919 < 0) || (i2_6919 > 127)) || (self.g_GT_6478.r().geti((((y_6913 + 1) * 128) + i2_6919)) != 3)) {
                            break 'c2;
                        }
                        self.f_dot9_969_0(i2_6919, ((y_6913 - (if (((j_6915 as f64) < (n_6914 * 0.4)) && (y_6913 > 45)) { 0 } else { 0 })) + (if ((j_6915 as f64) > (n_6914 * 0.6)) { 1 } else { 0 })), &k_6908.wt_.get(), (a_6918 * (1.0 - (((j_6915 as f64) / n_6914) * 0.5))));
                        if ((y_6913 > 47) && (j_6915 < 3)) {
                            self.f_dot9_969_0((i2_6919 + 1), (y_6913 - 1), &k_6908.wt_.get(), ((a_6918 * 0.7) * v_6910));
                        }
                    }
                    j_6915 = j_6915 + 1;
                }
            }
            i_6911 = i_6911 + 1;
        }
    }

    fn f_R9_968_1(&self, x_6760: i64, y_6761: f64, w_6762: i64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: i64 = 0;
        let mut b_6766: i64 = 0;
        let mut c_6767: f64 = f64::NAN;
        let mut d_6768: f64 = f64::NAN;
        let mut i_6769: i64 = 0;
        let mut j_6770: f64 = f64::NAN;
        let mut n_6771: f64 = f64::NAN;
        a_6765 = self.g_X0_6503.get().max(x_6760);
        b_6766 = self.g_X1_6504.get().min((x_6760 + w_6762));
        c_6767 = m::max(0.0, y_6761);
        d_6768 = m::min((self.g_Y1_6506.get() as f64), (y_6761 + (h_6763 as f64)));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while (i_6769 < b_6766) {
                n_6771 = (((j_6770 * 128.0) + (i_6769 as f64)) * 3.0);
                l_g_fb_5.setf(n_6771, q_6764.get(0));;
                l_g_fb_5.setf((n_6771 + 1.0), q_6764.get(1));;
                l_g_fb_5.setf((n_6771 + 2.0), q_6764.get(2));;
                i_6769 = i_6769 + 1;
            }
            j_6770 = j_6770 + 1.0;
        }
    }

    fn f_R9_968_2(&self, x_6760: i64, y_6761: f64, w_6762: f64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: i64 = 0;
        let mut b_6766: f64 = f64::NAN;
        let mut c_6767: f64 = f64::NAN;
        let mut d_6768: f64 = f64::NAN;
        let mut i_6769: i64 = 0;
        let mut j_6770: f64 = f64::NAN;
        let mut n_6771: f64 = f64::NAN;
        a_6765 = self.g_X0_6503.get().max(x_6760);
        b_6766 = m::min((self.g_X1_6504.get() as f64), ((x_6760 as f64) + w_6762));
        c_6767 = m::max(0.0, y_6761);
        d_6768 = m::min((self.g_Y1_6506.get() as f64), (y_6761 + (h_6763 as f64)));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while ((i_6769 as f64) < b_6766) {
                n_6771 = (((j_6770 * 128.0) + (i_6769 as f64)) * 3.0);
                l_g_fb_5.setf(n_6771, q_6764.get(0));;
                l_g_fb_5.setf((n_6771 + 1.0), q_6764.get(1));;
                l_g_fb_5.setf((n_6771 + 2.0), q_6764.get(2));;
                i_6769 = i_6769 + 1;
            }
            j_6770 = j_6770 + 1.0;
        }
    }

    fn f_dot9_969_2(&self, x_6772: i64, y_6773: f64, q_6774: &Arr<f64>, a_6775: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6775 = a_6775;
        let mut n_6776: i64 = 0;
        let mut x_2_9757: i64 = 0;
        let mut y_2_9758: i64 = 0;
        x_2_9757 = x_6772;;
        y_2_9758 = i64f(m::round(y_6773));;
        if ((((x_2_9757 < self.g_X0_6503.get()) || (x_2_9757 >= self.g_X1_6504.get())) || (y_2_9758 < 0)) || (y_2_9758 >= self.g_Y1_6506.get())) {
            return;
        }
        n_6776 = (((y_2_9758 * 128) + x_2_9757) * 3);
        if a_6775.is_nan() {
            a_6775 = 1.0;;
        }
        { let t0 = n_6776; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6774.get(0) - (l_g_fb_5.geti(n_6776) as f64)) * a_6775)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6776 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6774.get(1) - (l_g_fb_5.geti((n_6776 + 1)) as f64)) * a_6775)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6776 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6774.get(2) - (l_g_fb_5.geti((n_6776 + 2)) as f64)) * a_6775)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_sails_985(&self, k_6936: &R<S9>, S_6937: &R<S6>, on_6938: f64, fresh_6939: bool) {
        let mut i_6940: i64 = 0;
        let mut b_6941: Arr<f64> = <Arr<f64>>::u();
        let mut foul_6942: bool = false;
        let mut v_6943: f64 = f64::NAN;
        let mut x_6944: i64 = 0;
        let mut y_6945: f64 = f64::NAN;
        let mut h_6946: f64 = f64::NAN;
        let mut q_6947: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6948: Arr<f64> = <Arr<f64>>::u();
        let mut d_6949: Arr<f64> = <Arr<f64>>::u();
        let mut n_6950: i64 = 0;
        let mut v_2_9852: f64 = f64::NAN;
        foul_6942 = (((on_6938 > 4.0) && (on_6938 != 9.0)) || (on_6938 == 4.0));
        q_6947 = self.f_mix_615(&self.f_nq_967(&k_6936, &Arr::of(vec![255.0, 250.0, 240.0])), &k_6936.wf9_.get(), 0.12);
        q2_6948 = self.f_mix_615(&self.f_nq_967(&k_6936, &Arr::of(vec![255.0, 176.0, 128.0])), &k_6936.wf9_.get(), 0.2);
        d_6949 = self.f_mix_615(&self.f_nq_967(&k_6936, &Arr::of(vec![92.0, 76.0, 128.0])), &k_6936.wf9_.get(), 0.2);
        i_6940 = 0;;
        'l1: while (i_6940 < 4) {
            'c1: {
                b_6941 = S_6937.bo_.r().get(i_6940);;
                if (fresh_6939 && foul_6942) {
                    b_6941.set(0, -9.0);;
                }
                v_6943 = (if foul_6942 { 6.5 } else { ((0.7 + ((i_6940 as f64) * 0.22)) * (1.0 + (S_6937.d[8].get() * 1.6))) });;
                if (b_6941.get(0) > -8.0) {
                    {  let t0 = b_6941.get(0); let t1 = (t0 - (v_6943 * k_6936.dt_.get())); b_6941.set(0, t1);  };
                } else {
                    if !foul_6942 {
                        {  let t2 = b_6941.get(2); let t3 = (t2 - k_6936.dt_.get()); b_6941.set(2, t3);  };
                        if (b_6941.get(2) < 0.0) {
                            b_6941.set(0, 131.0);;
                            b_6941.set(2, ((3 + (i_6940 * 5)) as f64));;
                        }
                    }
                }
                x_6944 = i64f(m::round(b_6941.get(0)));;
                y_6945 = b_6941.get(1);;
                h_6946 = b_6941.get(3);;
                if ((x_6944 < (-6)) || (x_6944 > 131)) {
                    break 'c1;
                }
                n_6950 = 0;;
                'l2: while ((n_6950 as f64) < h_6946) {
                    self.f_R9_968_1(((x_6944 - (i32f(((n_6950 as f64) * 0.6)) | i32i(0))) - 1), ((y_6945 - h_6946) + (n_6950 as f64)), (1 + (i32f(((n_6950 as f64) * 0.6)) | i32i(0))), 1, &(if ((i32i(i_6940) & i32i(1)) != 0) { q2_6948.clone() } else { q_6947.clone() }));
                    if ((n_6950 > 0) && (h_6946 > 3.0)) {
                        self.f_R9_968_1((x_6944 + 1), ((y_6945 - h_6946) + (n_6950 as f64)), (1 + (if (n_6950 > 2) { 1 } else { 0 })), 1, &(if ((i32i(i_6940) & i32i(1)) != 0) { q_6947.clone() } else { q2_6948.clone() }));
                    }
                    n_6950 = n_6950 + 1;
                }
                self.f_R9_968_2((x_6944 - 2), y_6945, h_6946, 1, &d_6949);
                if (k_6936.dw_.get() < 0.6) {
                    v_2_9852 = (1.0 - (k_6936.dw_.get() * 1.6));;
                    self.f_dot9_969_2((x_6944 + 1), (y_6945 - 1.0), &self.f_C_1(&Arr::of(vec![255.0, 216.0, 124.0])), v_2_9852);
                    self.f_dot9_969_2((x_6944 + 1), (y_6945 + 1.0), &self.f_C_1(&Arr::of(vec![255.0, 192.0, 96.0])), (v_2_9852 * 0.5));
                    self.f_dot9_969_2((x_6944 + 1), (y_6945 + 2.0), &self.f_C_1(&Arr::of(vec![255.0, 192.0, 96.0])), (v_2_9852 * 0.3));
                }
            }
            i_6940 = i_6940 + 1;
        }
    }

    fn f_dot9_969_3(&self, x_6772: f64, y_6773: i64, q_6774: &Arr<f64>, a_6775: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6775 = a_6775;
        let mut n_6776: i64 = 0;
        let mut x_2_9757: i64 = 0;
        let mut y_2_9758: i64 = 0;
        x_2_9757 = i64f(m::round(x_6772));;
        y_2_9758 = y_6773;;
        if ((((x_2_9757 < self.g_X0_6503.get()) || (x_2_9757 >= self.g_X1_6504.get())) || (y_2_9758 < 0)) || (y_2_9758 >= self.g_Y1_6506.get())) {
            return;
        }
        n_6776 = (((y_2_9758 * 128) + x_2_9757) * 3);
        if a_6775.is_nan() {
            a_6775 = 1.0;;
        }
        { let t0 = n_6776; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6774.get(0) - (l_g_fb_5.geti(n_6776) as f64)) * a_6775)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6776 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6774.get(1) - (l_g_fb_5.geti((n_6776 + 1)) as f64)) * a_6775)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6776 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6774.get(2) - (l_g_fb_5.geti((n_6776 + 2)) as f64)) * a_6775)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_plumes_1032(&self, k_7468: &R<S9>, S_7469: &R<S6>) {
        let mut v_7470: f64 = f64::NAN;
        let mut n_7471: i64 = 0;
        let mut p_7472: f64 = f64::NAN;
        let mut i_7473: i64 = 0;
        let mut h_7474: f64 = f64::NAN;
        let mut x_7475: f64 = f64::NAN;
        let mut j_7476: i64 = 0;
        let mut m_7477: f64 = f64::NAN;
        let mut w_7478: f64 = f64::NAN;
        let mut e_7479: f64 = f64::NAN;
        let mut b_7480: f64 = f64::NAN;
        let mut j_2_10112: i64 = 0;
        v_7470 = self.f_smooth01_150_2(S_7469.d[9].get(), 0.6, 0.95);
        if (v_7470 < 0.03) {
            return;
        }
        n_7471 = 0;;
        'l1: while (n_7471 < 2) {
            i_7473 = 0;;
            'l2: while (i_7473 < 4) {
                'c2: {
                    p_7472 = ((((k_7468.t_.get() + ((n_7471 as f64) * 2.9)) - ((i_7473 as f64) * 0.13)) % 5.8) / 2.4);;
                    if ((p_7472 <= 0.0) || (p_7472 >= 1.0)) {
                        break 'c2;
                    }
                    h_7474 = (((vg(&([5.0, 9.5, 6.5, 3.5]), i_7473) * (if (n_7471 != 0) { 0.75 } else { 1.0 })) * m::sin((p_7472 * 3.141592653589793))) * v_7470);;
                    b_7480 = ((vg(&([34.0, 12.0]), n_7471) - 5.0) + ((i_7473 as f64) * 3.1));;
                    j_7476 = 0;;
                    'l3: while ((j_7476 as f64) < h_7474) {
                        w_7478 = ((((1.0 - ((j_7476 as f64) / h_7474)) * 2.2) + (self.f_hsh_84_0((((i_7473 * 5) + (j_7476 * 3)) + n_7471)) * 0.9)) - 0.3);;
                        x_7475 = (b_7480 - ((j_7476 as f64) * (0.45 + (p_7472 * 0.5))));;
                        m_7477 = (-w_7478);;
                        'l4: while (m_7477 <= w_7478) {
                            self.f_dot9_969_3((x_7475 + m_7477), (40 - j_7476), &(if (m_7477 > (w_7478 * 0.3)) { k_7468.r2_.get() } else { k_7468.wt_.get() }), (0.92 - ((0.35 * (j_7476 as f64)) / h_7474)));
                            m_7477 = (m_7477 + 0.7);;
                        }
                        j_7476 = j_7476 + 1;
                    }
                    j_2_10112 = 0;;
                    'l5: while (j_2_10112 < 2) {
                        e_7479 = ((h_7474 + 1.0) + (self.f_hsh_84_0((i_7473 + (j_2_10112 * 9))) * 3.0));;
                        self.f_dot9_969_1(((b_7480 - (e_7479 * (0.5 + (p_7472 * 0.6)))) - ((j_2_10112 * 2) as f64)), ((40.0 - e_7479) + (((p_7472 * p_7472) * 5.0) * ((j_2_10112 + 1) as f64))), &k_7468.wt_.get(), (0.8 * (1.0 - p_7472)));
                        j_2_10112 = j_2_10112 + 1;
                    }
                }
                i_7473 = i_7473 + 1;
            }
            n_7471 = n_7471 + 1;
        }
    }

    fn f_fogcol_1026(&self, n_7402: i64, a_7403: f64, b_7404: f64) {
        let l_g_FXF_6602 = self.g_FXF_6602.sl();
        let l_g_FXI_6601 = self.g_FXI_6601.sl();
        let mut x_7405: i64 = 0;
        let mut i_7406: i64 = 0;
        let mut f_7407: f64 = f64::NAN;
        let mut g_7408: f64 = f64::NAN;
        let mut i_2_10064: i64 = 0;
        x_7405 = 0;;
        'l1: while (x_7405 < 128) {
            g_7408 = (((x_7405 as f64) * a_7403) + b_7404);;
            i_7406 = i64f(m::floor(g_7408));;
            f_7407 = (g_7408 - (i_7406 as f64));;
            l_g_FXF_6602.set(((n_7402 * 128) + x_7405), ((f_7407 * f_7407) * (3.0 - (2.0 * f_7407))));;
            i_2_10064 = (i32i((((i_7406 % 64) + 64) % 64)) | i32i(0));;
            l_g_FXI_6601.seti(((n_7402 * 128) + x_7405), i_2_10064);;
            l_g_FXI_6601.seti((((n_7402 + 2) * 128) + x_7405), ((i_2_10064 + 1) % 64));;
            x_7405 = x_7405 + 1;
        }
    }

    fn f_fognoise_1027(&self, k_7409: &R<S9>, S_7410: &R<S6>) {
        let l_g_FXI_6601 = self.g_FXI_6601.sl();
        let l_g_FXF_6602 = self.g_FXF_6602.sl();
        let l_g_FNB_6600 = self.g_FNB_6600.sl();
        let mut x_7411: i64 = 0;
        let mut y_7412: i64 = 0;
        let mut t_7413: f64 = f64::NAN;
        let mut z_7414: i64 = 0;
        let mut on_7415: i64 = 0;
        let mut yy_7416: f64 = f64::NAN;
        let mut j_7417: i64 = 0;
        let mut g_7418: f64 = f64::NAN;
        let mut b_7419: i64 = 0;
        let mut j2_7420: i64 = 0;
        let mut g2_7421: f64 = f64::NAN;
        let mut b2_7422: i64 = 0;
        let mut u_7423: f64 = f64::NAN;
        let mut v_7424: f64 = f64::NAN;
        let mut u2_7425: f64 = f64::NAN;
        let mut v2_7426: f64 = f64::NAN;
        let mut yy_2_10067: f64 = f64::NAN;
        let mut j_2_10069: i64 = 0;
        let mut g_2_10071: f64 = f64::NAN;
        let mut j2_2_10074: i64 = 0;
        let mut g2_2_10076: f64 = f64::NAN;
        t_7413 = k_7409.t_.get();
        z_7414 = (if (S_7410.d[32].get() < 3.0) { 1 } else { 2 });
        on_7415 = 0;
        y_7412 = (if (z_7414 == 1) { 0 } else { (i32i((i32f(S_7410.d[32].get()) >> (1 & 31))) & i32i(1)) });;
        'l1: while (y_7412 < 64) {
            if !(on_7415 != 0) {
                on_7415 = 1;;
                self.f_fogcol_1026(0, 0.042, (t_7413 * 0.11));
                self.f_fogcol_1026(1, 0.11, (t_7413 * 0.17));
            }
            yy_7416 = (((y_7412 as f64) * 0.1) + (t_7413 * 0.02));;
            j_7417 = i64f(m::floor(yy_7416));;
            g_7418 = (yy_7416 - (j_7417 as f64));;
            g_2_10071 = ((g_7418 * g_7418) * (3.0 - (2.0 * g_7418)));;
            b_7419 = i32i(i32i((i32i((j_7417 + 1)) & i32i(63))) << (6 & 31));;
            j_2_10069 = i32i(i32i((i32i(j_7417) & i32i(63))) << (6 & 31));;
            yy_2_10067 = ((y_7412 as f64) * 0.24);;
            j2_7420 = i64f(m::floor(yy_2_10067));;
            g2_7421 = (yy_2_10067 - (j2_7420 as f64));;
            g2_2_10076 = ((g2_7421 * g2_7421) * (3.0 - (2.0 * g2_7421)));;
            b2_7422 = i32i(i32i((i32i((j2_7420 + 1)) & i32i(63))) << (6 & 31));;
            j2_2_10074 = i32i(i32i((i32i(j2_7420) & i32i(63))) << (6 & 31));;
            x_7411 = 0;;
            'l2: while (x_7411 < 128) {
                u_7423 = self.g_NV_6473.r().get((j_2_10069 + l_g_FXI_6601.geti(x_7411)));;
                v_7424 = self.g_NV_6473.r().get((b_7419 + l_g_FXI_6601.geti(x_7411)));;
                u_7423 = (u_7423 + ((self.g_NV_6473.r().get((j_2_10069 + l_g_FXI_6601.geti(((2 * 128) + x_7411)))) - u_7423) * l_g_FXF_6602.get(x_7411)));;
                v_7424 = (v_7424 + ((self.g_NV_6473.r().get((b_7419 + l_g_FXI_6601.geti(((2 * 128) + x_7411)))) - v_7424) * l_g_FXF_6602.get(x_7411)));;
                u2_7425 = self.g_NV_6473.r().get((j2_2_10074 + l_g_FXI_6601.geti((128 + x_7411))));;
                v2_7426 = self.g_NV_6473.r().get((b2_7422 + l_g_FXI_6601.geti((128 + x_7411))));;
                u2_7425 = (u2_7425 + ((self.g_NV_6473.r().get((j2_2_10074 + l_g_FXI_6601.geti(((3 * 128) + x_7411)))) - u2_7425) * l_g_FXF_6602.get((128 + x_7411))));;
                v2_7426 = (v2_7426 + ((self.g_NV_6473.r().get((b2_7422 + l_g_FXI_6601.geti(((3 * 128) + x_7411)))) - v2_7426) * l_g_FXF_6602.get((128 + x_7411))));;
                l_g_FNB_6600.set(((y_7412 * 128) + x_7411), (((u_7423 + ((v_7424 - u_7423) * g_2_10071)) * 0.7) + ((u2_7425 + ((v2_7426 - u2_7425) * g2_2_10076)) * 0.3)));;
                x_7411 = x_7411 + 1;
            }
            y_7412 = (y_7412 + z_7414);;
        }
    }

    fn f_whitesea_1028(&self, k_7427: &R<S9>, S_7428: &R<S6>, Q_7429: &Arr<Arr<f64>>) {
        let l_g_FNB_6600 = self.g_FNB_6600.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7430: f64 = f64::NAN;
        let mut x_7431: i64 = 0;
        let mut y_7432: i64 = 0;
        let mut z_7433: f64 = f64::NAN;
        let mut b_7434: f64 = f64::NAN;
        let mut a_7435: f64 = f64::NAN;
        let mut j_7436: i64 = 0;
        let mut i_7437: i64 = 0;
        let mut q_7438: Arr<f64> = <Arr<f64>>::u();
        v_7430 = S_7428.d[13].get();
        q_7438 = self.f_mix_615(&Q_7429.get(2), &Q_7429.get(6), 0.5);
        if (v_7430 < 0.02) {
            return;
        }
        self.f_fognoise_1027(&k_7427, &S_7428);
        y_7432 = 20;;
        'l1: while (y_7432 < 64) {
            x_7431 = 0;; i_7437 = (y_7432 * 128);; j_7436 = (i_7437 * 3);;
            'l2: while (x_7431 < 128) {
                b_7434 = l_g_FNB_6600.get(i_7437);;
                a_7435 = (if (self.g_GT_6478.r().geti(i_7437) == 4) { (self.f_clamp_2_0((((60 - x_7431) as f64) / 40.0), 0, 1) * 0.55) } else { (if (self.g_GT_6478.r().geti(i_7437) == 5) { 0.7 } else { (0.95 - self.f_clamp_2_1((((y_7432 - 44) as f64) / 40.0), 0, 0.35)) }) });;
                if (self.g_GT_6478.r().geti(i_7437) == 4) {
                    a_7435 = (a_7435 * (1.0 - (0.7 * k_7427.uW_.get())));;
                }
                a_7435 = (a_7435 * (if (y_7432 > 42) { v_7430 } else { (v_7430 * self.f_smooth01_150_1(((y_7432 as f64) + ((b_7434 - 0.5) * 10.0)), 20, 37)) }));;
                z_7433 = ((b_7434 - 0.5) * 24.0);;
                { let t0 = j_7436; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((m::min(254.0, (q_7438.get(0) + z_7433)) - (l_g_fb_5.geti(j_7436) as f64)) * a_7435)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_7436 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((m::min(254.0, (q_7438.get(1) + z_7433)) - (l_g_fb_5.geti((j_7436 + 1)) as f64)) * a_7435)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_7436 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((m::min(254.0, (q_7438.get(2) + z_7433)) - (l_g_fb_5.geti((j_7436 + 2)) as f64)) * a_7435)); l_g_fb_5.set(t6, t8);  };
                x_7431 = x_7431 + 1; i_7437 = i_7437 + 1; j_7436 = (j_7436 + 3);;
            }
            y_7432 = y_7432 + 1;
        }
    }

    fn f_hill_948_1(&self, x_6654: f64) -> f64 {
        let mut u_6655: f64 = f64::NAN;
        if (x_6654 >= 94.0) {
            return (45.6 - (0.5 * m::sin(((x_6654 - 94.0) * 0.11))));
        }
        u_6655 = ((94.0 - x_6654) / 60.0);;
        return (45.6 + (m::pow(u_6655, 1.42) * 13.0));
    }

    fn f_underkites_1018(&self, k_7323: &R<S9>, S_7324: &R<S6>, Q_7325: &Arr<Arr<f64>>) {
        let mut i_7326: i64 = 0;
        let mut id_7327: Sym = Sym(0);
        let mut K_7328: R<S17> = <R<S17>>::u();
        let mut x_7329: f64 = f64::NAN;
        let mut y_7330: i64 = 0;
        let mut a_7331: f64 = f64::NAN;
        let mut v_7332: f64 = f64::NAN;
        let mut d_7333: f64 = f64::NAN;
        let mut q_7334: Arr<f64> = <Arr<f64>>::u();
        let mut r_7335: f64 = f64::NAN;
        let mut cx_7336: f64 = f64::NAN;
        let mut cy_7337: f64 = f64::NAN;
        let mut j_7338: i64 = 0;
        let mut sh_7339: Arr<f64> = <Arr<f64>>::u();
        let mut g_7340: R<S28> = <R<S28>>::u();
        v_7332 = k_7323.sun_.get();
        d_7333 = (k_7323.dw_.get() * ((S_7324.w_.r().get(0) + S_7324.w_.r().get(2)) + (S_7324.w_.r().get(1) * 0.5)));
        sh_7339 = self.f_mix_615(&Q_7325.get(13), &Arr::of(vec![40.0, 40.0, 80.0]), 0.2);
        if ((v_7332 < 0.04) && (d_7333 < 0.04)) {
            return;
        }
        i_7326 = 0;;
        'l1: while (i_7326 < 4) {
            'c1: {
                id_7327 = self.g_KID_6547.get(i_7326);;
                K_7328 = S_7324.k_.r().dg(id_7327);;
                if (K_7328.u_.get() < 0.5) {
                    break 'c1;
                }
                g_7340 = self.g_KG_6587.dg(id_7327);;
                r_7335 = g_7340._1_.get();;
                cx_7336 = ((g_7340._2_.get() + ((K_7328.x_.get() - self.g_AIR_6549.dg(id_7327)[0]) * 1.4)) + ((if (v_7332 > 0.04) { 6 } else { 2 }) as f64));;
                cy_7337 = (vg(&([58.0, 55.0, 58.0, 60.0]), i_7326) + ((K_7328.y_.get() - self.g_AIR_6549.dg(id_7327)[1]) * 0.25));;
                q_7334 = (if (v_7332 > 0.04) { self.f_C_1(&g_7340._0_.get()) } else { sh_7339.clone() });;
                y_7330 = (-2);;
                'l2: while (y_7330 <= 2) {
                    x_7329 = (-r_7335);;
                    'l3: while (x_7329 <= r_7335) {
                        'c3: {
                            a_7331 = (1.0 - m::sqrt((((x_7329 * x_7329) / (r_7335 * r_7335)) + (((y_7330 * y_7330) as f64) / 6.5))));;
                            if (a_7331 <= 0.0) {
                                break 'c3;
                            }
                            j_7338 = (i64f(m::round(cy_7337)) + y_7330);;
                            if (((cx_7336 + x_7329) < 78.0) || ((j_7338 as f64) < (self.f_hill_948_1((cx_7336 + x_7329)) + 1.0))) {
                                break 'c3;
                            }
                            self.f_dot9_969_3((cx_7336 + x_7329), j_7338, &q_7334, ((m::min(1.0, (a_7331 * 2.0)) * (if (v_7332 > 0.04) { (0.4 * v_7332) } else { (0.26 * d_7333) })) * self.f_smooth01_150_4(K_7328.u_.get(), 0.5, 1)));
                        }
                        x_7329 = x_7329 + 1.0;
                    }
                    y_7330 = y_7330 + 1;
                }
            }
            i_7326 = i_7326 + 1;
        }
    }

    fn f_brow_988(&self, k_6991: &R<S9>, S_6992: &R<S6>, Q_6993: &Arr<Arr<f64>>) {
        let l_g_HX_6477 = self.g_HX_6477.sl();
        let mut x_6994: i64 = 0;
        let mut y_6995: i64 = 0;
        let mut l_6996: f64 = f64::NAN;
        let mut h_6997: i64 = 0;
        let mut q_6998: Arr<f64> = <Arr<f64>>::u();
        let mut n_6999: f64 = f64::NAN;
        let mut j_7000: i64 = 0;
        q_6998 = self.f_mix_615(&Q_6993.get(11), &k_6991.sc_.get(), self.f_clamp_2_0(((S_6992.d[5].get() * 1.4) - 0.3), 0, 1));
        x_6994 = 22;;
        'l1: while (x_6994 < 127) {
            'c1: {
                if ((x_6994 > 39) && (x_6994 < 74)) {
                    break 'c1;
                }
                n_6999 = self.f_hsh_84_0((x_6994 * 3));;
                h_6997 = (1 + (i32f((n_6999 * 2.4)) | i32i(0)));;
                if ((S_6992.d[5].get() > 0.7) && (h_6997 > 1)) {
                    h_6997 = 1;;
                }
                l_6996 = ((S_6992.d[21].get() * (0.7 + (0.5 * n_6999))) + (m::sin(((S_6992.d[17].get() * 2.0) + ((x_6994 as f64) * 0.16))) * (0.25 + (S_6992.d[8].get() * 0.9))));;
                y_6995 = i64f(m::round(l_g_HX_6477.get(x_6994)));;
                j_7000 = 1;;
                'l2: while (j_7000 <= h_6997) {
                    self.f_dot9_969_3(((x_6994 as f64) - ((l_6996 * (j_7000 as f64)) * 0.5)), (y_6995 - j_7000), &q_6998, f64::NAN);
                    j_7000 = j_7000 + 1;
                }
            }
            x_6994 = (x_6994 + 3);;
        }
    }

    fn f_R9_968_3(&self, x_6760: i64, y_6761: i64, w_6762: i64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: i64 = 0;
        let mut b_6766: i64 = 0;
        let mut c_6767: i64 = 0;
        let mut d_6768: i64 = 0;
        let mut i_6769: i64 = 0;
        let mut j_6770: i64 = 0;
        let mut n_6771: i64 = 0;
        a_6765 = self.g_X0_6503.get().max(x_6760);
        b_6766 = self.g_X1_6504.get().min((x_6760 + w_6762));
        c_6767 = 0.max(y_6761);
        d_6768 = self.g_Y1_6506.get().min((y_6761 + h_6763));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while (i_6769 < b_6766) {
                n_6771 = (((j_6770 * 128) + i_6769) * 3);
                l_g_fb_5.set(n_6771, q_6764.get(0));;
                l_g_fb_5.set((n_6771 + 1), q_6764.get(1));;
                l_g_fb_5.set((n_6771 + 2), q_6764.get(2));;
                i_6769 = i_6769 + 1;
            }
            j_6770 = j_6770 + 1;
        }
    }

    fn f_fence_990(&self, k_7015: &R<S9>, S_7016: &R<S6>) {
        let l_g_HX_6477 = self.g_HX_6477.sl();
        let mut a_7017: Arr<f64> = <Arr<f64>>::u();
        let mut b_7018: Arr<f64> = <Arr<f64>>::u();
        let mut s_7019: f64 = f64::NAN;
        let mut i_7020: i64 = 0;
        let mut x_7021: i64 = 0;
        let mut y_7022: i64 = 0;
        let mut i_2_9901: i64 = 0;
        let mut x_3_9903: i64 = 0;
        a_7017 = self.f_nq_967(&k_7015, &Arr::of(vec![216.0, 168.0, 136.0]));
        b_7018 = self.f_nq_967(&k_7015, &Arr::of(vec![160.0, 116.0, 136.0]));
        s_7019 = S_7016.d[5].get();
        i_7020 = 0;;
        'l1: while (i_7020 < 4) {
            x_7021 = (107 + (i_7020 * 6));;
            y_7022 = i64f(m::round(l_g_HX_6477.get(x_7021)));;
            self.f_R9_968_3(x_7021, (y_7022 - 6), 2, 8, &b_7018);
            i_7020 = i_7020 + 1;
        }
        x_3_9903 = 105;;
        'l2: while (x_3_9903 < 128) {
            i_2_9901 = i64f(m::round(l_g_HX_6477.get(x_3_9903)));;
            self.f_R9_968_3(x_3_9903, (i_2_9901 - 6), 1, 2, &a_7017);
            self.f_R9_968_3(x_3_9903, (i_2_9901 - 2), 1, 1, &a_7017);
            if (s_7019 > 0.35) {
                self.f_R9_968_3(x_3_9903, (i_2_9901 - 7), 1, 1, &k_7015.sc_.get());
            }
            x_3_9903 = x_3_9903 + 1;
        }
    }

    fn f_shedback_991(&self, k_7023: &R<S9>, S_7024: &R<S6>) {
        let mut a_7025: Arr<f64> = <Arr<f64>>::u();
        let mut b_7026: Arr<f64> = <Arr<f64>>::u();
        let mut d_7027: Arr<f64> = <Arr<f64>>::u();
        let mut i_7028: i64 = 0;
        let mut l_7029: f64 = f64::NAN;
        a_7025 = self.f_nq_967(&k_7023, &Arr::of(vec![184.0, 136.0, 160.0]));
        b_7026 = self.f_nq_967(&k_7023, &Arr::of(vec![148.0, 104.0, 140.0]));
        d_7027 = self.f_nq_967(&k_7023, &Arr::of(vec![124.0, 88.0, 128.0]));
        l_7029 = (S_7024.d[14].get() * (1.0 - (0.7 * k_7023.dw_.get())));
        if (l_7029 > 0.02) {
            a_7025 = self.f_mix_615(&a_7025, &Arr::of(vec![255.0, 192.0, 112.0]), (0.42 * l_7029));;
            b_7026 = self.f_mix_615(&b_7026, &Arr::of(vec![240.0, 152.0, 88.0]), (0.36 * l_7029));;
            d_7027 = self.f_mix_615(&d_7027, &Arr::of(vec![192.0, 112.0, 80.0]), (0.3 * l_7029));;
        }
        self.f_R9_968_3(45, 48, 25, 7, &a_7025);
        i_7028 = 0;;
        'l1: while (i_7028 < 3) {
            self.f_R9_968_3(45, (49 + (i_7028 * 2)), 25, 1, &b_7026);
            i_7028 = i_7028 + 1;
        }
        self.f_R9_968_3(45, 43, 1, 12, &d_7027);
        self.f_R9_968_3(70, 43, 1, 12, &d_7027);
        self.f_R9_968_3(59, 43, 1, 5, &d_7027);
        self.f_R9_968_3(45, 54, 25, 2, &d_7027);
        self.f_R9_968_3(46, 46, 14, 1, &d_7027);
        self.f_R9_968_3(49, 44, 4, 2, &self.f_nq_967(&k_7023, &Arr::of(vec![60.0, 176.0, 136.0])));
        self.f_R9_968_3(54, 44, 4, 2, &self.f_nq_967(&k_7023, &Arr::of(vec![240.0, 124.0, 88.0])));
        self.f_R9_968_3(49, 45, 4, 1, &self.f_nq_967(&k_7023, &Arr::of(vec![44.0, 140.0, 128.0])));
        self.f_R9_968_3(54, 45, 4, 1, &self.f_nq_967(&k_7023, &Arr::of(vec![200.0, 88.0, 104.0])));
    }

    fn f_stones_1025(&self, k_7396: &R<S9>, S_7397: &R<S6>) {
        let mut i_7398: i64 = 0;
        let mut v_7399: f64 = f64::NAN;
        let mut x_7400: f64 = f64::NAN;
        let mut y_7401: f64 = f64::NAN;
        v_7399 = S_7397.d[12].get();
        if (v_7399 < 0.03) {
            return;
        }
        i_7398 = 0;;
        'l1: while (i_7398 < 36) {
            'c1: {
                if (self.f_hsh_84_0(((i_7398 * 3) + 9)) > v_7399) {
                    break 'c1;
                }
                x_7400 = (26.0 + (self.f_hsh_84_0(((i_7398 * 7) + 2)) * 100.0));;
                y_7401 = ((self.f_hill_948_1(x_7400) + 2.0) + (self.f_hsh_84_0((i_7398 * 11)) * 17.0));;
                if ((x_7400 > 42.0) && (x_7400 < 78.0)) {
                    y_7401 = m::max(y_7401, 57.0);;
                }
                if (y_7401 > 62.0) {
                    break 'c1;
                }
                self.f_R9_968_3((i32f(x_7400) | i32i(0)), (i32f(y_7401) | i32i(0)), 2, 1, &k_7396.wt_.get());
                if ((i32i(i_7398) & i32i(1)) != 0) {
                    self.f_R9_968_3(((i32f(x_7400) | i32i(0)) - 1), ((i32f(y_7401) | i32i(0)) + 1), 4, 1, &k_7396.sc2_.get());
                }
            }
            i_7398 = i_7398 + 1;
        }
    }

    fn f_lerp_3_0(&self, a_324: f64, b_325: i64, t_326: f64) -> f64 {
        return (a_324 + (((b_325 as f64) - a_324) * t_326));
    }

    fn f_loose_1012(&self, k_7278: &R<S9>, S_7279: &R<S6>) {
        let mut L_7280: R<S19> = <R<S19>>::u();
        let mut p_7281: f64 = f64::NAN;
        let mut x_7282: f64 = f64::NAN;
        let mut y_7283: f64 = f64::NAN;
        let mut s_7284: f64 = f64::NAN;
        let mut f_7285: f64 = f64::NAN;
        L_7280 = S_7279.lo_.get();
        if (L_7280.p_.get() >= 1.0) {
            return;
        }
        L_7280.p_.set(m::min(1.0, (L_7280.p_.get() + (k_7278.dt_.get() / 13.0))));;
        p_7281 = L_7280.p_.get();;
        s_7284 = (1.0 - (self.f_smooth01_150_2(p_7281, 0.1, 0.95) * 0.72));;
        f_7285 = (((p_7281 * p_7281) * 0.45) + (p_7281 * 0.55));;
        x_7282 = self.f_lerp_3_0(L_7280.x_.get(), (-12), f_7285);;
        y_7283 = (((L_7280.y_.get() - (m::sin((m::min(1.0, (p_7281 * 1.7)) * 3.141592653589793)) * 7.0)) + (p_7281 * 5.0)) + ((m::sin((p_7281 * 21.0)) * 1.4) * (1.0 - p_7281)));;
        self.call1((self.g_XK_6579.getf(L_7280.k_.get())), &k_7278.clone(), &S_7279.clone(), x_7282, y_7283, ((L_7280.a_.get() + ((m::sin((p_7281 * 17.0)) * 0.6) * (1.0 - p_7281))) - (((p_7281 * 1.1) * m::min(1.0, (p_7281 * 5.0))) * 0.4)), s_7284, 1.0);
    }

    fn f_string9_1000_0(&self, k_7103: &R<S9>, x0_7104: f64, y0_7105: f64, x1_7106: f64, y1_7107: f64, sg_7108: f64, a_7109: f64) {
        let mut n_7110: i64 = 0;
        let mut i_7111: i64 = 0;
        let mut f_7112: f64 = f64::NAN;
        let mut x_7113: f64 = f64::NAN;
        let mut y_7114: f64 = f64::NAN;
        let mut q_7115: Arr<f64> = <Arr<f64>>::u();
        n_7110 = { let t0 = i64f(m::ceil(m::max(m::abs((x1_7106 - x0_7104)), m::abs((y1_7107 - y0_7105))))); if (t0 != 0) { t0 } else { 1 } };
        q_7115 = k_7103.str_.get();
        i_7111 = 0;;
        'l1: while (i_7111 <= n_7110) {
            f_7112 = ((i_7111 as f64) / (n_7110 as f64));;
            x_7113 = (x0_7104 + ((x1_7106 - x0_7104) * f_7112));;
            y_7114 = ((y0_7105 + ((y1_7107 - y0_7105) * f_7112)) + (((4.0 * f_7112) * (1.0 - f_7112)) * sg_7108));;
            if ((x_7113 > 77.0) && (y_7114 > (self.f_hill_948_1(x_7113) + 6.0))) {
                y_7114 = (self.f_hill_948_1(x_7113) + 6.0);;
            }
            self.f_dot9_969_1(x_7113, y_7114, &q_7115, { let t1 = a_7109; if tr(t1) { t1 } else { 0.8 } });
            i_7111 = i_7111 + 1;
        }
    }

    fn f_string9_1000_1(&self, k_7103: &R<S9>, x0_7104: f64, y0_7105: f64, x1_7106: i64, y1_7107: i64, sg_7108: i64, a_7109: f64) {
        let mut n_7110: i64 = 0;
        let mut i_7111: i64 = 0;
        let mut f_7112: f64 = f64::NAN;
        let mut x_7113: f64 = f64::NAN;
        let mut y_7114: f64 = f64::NAN;
        let mut q_7115: Arr<f64> = <Arr<f64>>::u();
        n_7110 = { let t0 = i64f(m::ceil(m::max(m::abs(((x1_7106 as f64) - x0_7104)), m::abs(((y1_7107 as f64) - y0_7105))))); if (t0 != 0) { t0 } else { 1 } };
        q_7115 = k_7103.str_.get();
        i_7111 = 0;;
        'l1: while (i_7111 <= n_7110) {
            f_7112 = ((i_7111 as f64) / (n_7110 as f64));;
            x_7113 = (x0_7104 + (((x1_7106 as f64) - x0_7104) * f_7112));;
            y_7114 = ((y0_7105 + (((y1_7107 as f64) - y0_7105) * f_7112)) + (((4.0 * f_7112) * (1.0 - f_7112)) * (sg_7108 as f64)));;
            if ((x_7113 > 77.0) && (y_7114 > (self.f_hill_948_1(x_7113) + 6.0))) {
                y_7114 = (self.f_hill_948_1(x_7113) + 6.0);;
            }
            self.f_dot9_969_1(x_7113, y_7114, &q_7115, { let t1 = a_7109; if tr(t1) { t1 } else { 0.8 } });
            i_7111 = i_7111 + 1;
        }
    }

    fn f_slackline_1013(&self, k_7286: &R<S9>, S_7287: &R<S6>, K_7288: &R<S17>) {
        let mut p_7289: f64 = f64::NAN;
        let mut f_7290: f64 = f64::NAN;
        let mut T_7291: [f64; 4] = <[f64; 4]>::u();
        p_7289 = S_7287.lo_.r().p_.get();
        f_7290 = self.f_smooth01_150_3(p_7289, 0, 0.16);
        T_7291 = self.g_TIE_6551.d[2].get();
        if ((p_7289 < 1.0) && (f_7290 < 1.0)) {
            self.f_string9_1000_0(&k_7286, T_7291[0], T_7291[1], self.f_lerp_3_0((S_7287.lo_.r().x_.get() + 3.0), 75, f_7290), self.f_lerp_3_0(S_7287.lo_.r().y_.get(), 50, f_7290), (4.0 + (5.0 * f_7290)), 0.8);
        } else {
            self.f_string9_1000_1(&k_7286, T_7291[0], (T_7291[1] + 1.0), 74, 52, 7, 0.6);
        }
    }

    fn f_lerp_3_1(&self, a_324: f64, b_325: f64, t_326: f64) -> f64 {
        return (a_324 + ((b_325 - a_324) * t_326));
    }

    fn f_lerp_3_2(&self, a_324: i64, b_325: f64, t_326: f64) -> f64 {
        return ((a_324 as f64) + ((b_325 - (a_324 as f64)) * t_326));
    }

    fn f_kites_1017(&self, k_7314: &R<S9>, S_7315: &R<S6>) {
        let mut i_7316: i64 = 0;
        let mut id_7317: Sym = Sym(0);
        let mut K_7318: R<S17> = <R<S17>>::u();
        let mut T_7319: [f64; 4] = <[f64; 4]>::u();
        let mut sg_7320: f64 = f64::NAN;
        let mut L_7321: f64 = f64::NAN;
        let mut e_7322: f64 = f64::NAN;
        self.f_loose_1012(&k_7314, &S_7315);
        i_7316 = 0;;
        'l1: while (i_7316 < 4) {
            'c1: {
                id_7317 = self.g_KID_6547.get(i_7316);;
                K_7318 = S_7315.k_.r().dg(id_7317);;
                T_7319 = self.g_TIE_6551.dg(id_7317);;
                self.g_X0_6503.set((if ((K_7318.u_.get() < 0.3) && !((id_7317 == Sym(70)) && (S_7315.w_.r().get(11) > 0.01))) { 45 } else { 0 }));;
                self.g_X1_6504.set((if (K_7318.u_.get() < 0.03) { 71 } else { 128 }));;
                if (id_7317 == Sym(90)) {
                    if (K_7318.hid_.get() > 0.0) {
                        self.g_Y1_6506.set(53);;
                    }
                    self.call1((self.g_XK_6579.getf(K_7318.kd_.get())), &k_7314.clone(), &S_7315.clone(), K_7318.x_.get(), K_7318.y_.get(), K_7318.a_.get(), 1.0, K_7318.u_.get());
                    self.g_Y1_6506.set(64);;
                    K_7318.tx_.set((K_7318.x_.get() + 3.0));;
                    K_7318.ty_.set((K_7318.y_.get() + ((if tr(K_7318.kd_.get()) { 1 } else { 5 }) as f64)));;
                } else {
                    self.call2(((if (id_7317 == Sym(86)) { 1008 } else { (if (id_7317 == Sym(89)) { 1005 } else { 1006 }) })), &k_7314.clone(), &S_7315.clone(), &K_7318.clone());
                }
                self.g_X0_6503.set(0);;
                self.g_X1_6504.set(128);;
                if (id_7317 == Sym(86)) {
                    break 'c1;
                }
                if ((((id_7317 == Sym(90)) && (K_7318.u_.get() < 0.1)) && self.f_flies_996(&S_7315, Sym(90))) && (S_7315.d[0].get() < 3.0)) {
                    if (((S_7315.lo_.r().p_.get() < 1.0) || (K_7318.u_.get() > 0.0)) || (K_7318.hid_.get() > 0.0)) {
                        self.f_slackline_1013(&k_7314, &S_7315, &K_7318);
                        break 'c1;
                    }
                }
                e_7322 = self.f_smooth01_150_2(K_7318.e_.get(), 0.04, 0.3);;
                if (e_7322 < 0.02) {
                    break 'c1;
                }
                if (e_7322 > 0.98) {
                    e_7322 = 1.0;;
                }
                L_7321 = (m::abs((K_7318.tx_.get() - T_7319[0])) + m::abs((K_7318.ty_.get() - T_7319[1])));;
                sg_7320 = ((((L_7321 * (if (id_7317 == Sym(70)) { 0.6 } else { 1.0 })) * (((0.13 + (0.12 * S_7315.w_.r().get(8))) + (0.26 * S_7315.w_.r().get(4))) - m::min(0.12, (S_7315.d[8].get() * 0.16)))) * (1.0 - (0.8 * K_7318.pull_.get()))) + ((1.0 - K_7318.u_.get()) * 6.0));;
                if (id_7317 == Sym(90)) {
                    self.f_string9_1000_0(&k_7314, T_7319[0], T_7319[1], self.f_lerp_3_1(T_7319[0], K_7318.tx_.get(), e_7322), self.f_lerp_3_1(T_7319[1], K_7318.ty_.get(), e_7322), (sg_7320 * e_7322), f64::NAN);
                } else {
                    self.f_string9_1000_0(&k_7314, self.f_lerp_3_2(74, T_7319[0], e_7322), self.f_lerp_3_2(48, T_7319[1], e_7322), K_7318.tx_.get(), K_7318.ty_.get(), (sg_7320 * e_7322), f64::NAN);
                }
            }
            i_7316 = i_7316 + 1;
        }
    }

    fn f_lantern_993(&self, k_7049: &R<S9>, S_7050: &R<S6>) {
        let mut x_7051: i64 = 0;
        let mut l_7052: f64 = f64::NAN;
        x_7051 = (66 + i64f(m::round((m::sin((k_7049.t_.get() * 1.3)) * m::min(1.4, (S_7050.d[8].get() * 1.6))))));
        l_7052 = S_7050.d[14].get();
        self.f_R9_968_3(66, 43, 1, 1, &self.f_nq_967(&k_7049, &Arr::of(vec![108.0, 88.0, 120.0])));
        self.f_R9_968_3(x_7051, 44, 1, 1, &self.f_nq_967(&k_7049, &Arr::of(vec![108.0, 88.0, 120.0])));
        self.f_R9_968_3((x_7051 - 1), 45, 3, 3, &self.f_mix_615(&self.f_nq_967(&k_7049, &Arr::of(vec![224.0, 208.0, 184.0])), &Arr::of(vec![255.0, 224.0, 136.0]), l_7052));
        self.f_R9_968_3(x_7051, 46, 1, 1, &self.f_mix_615(&self.f_nq_967(&k_7049, &Arr::of(vec![224.0, 208.0, 184.0])), &Arr::of(vec![255.0, 250.0, 224.0]), l_7052));
        self.f_R9_968_3((x_7051 - 1), 48, 3, 1, &self.f_nq_967(&k_7049, &Arr::of(vec![108.0, 88.0, 120.0])));
    }

    fn f_shedfront_992(&self, k_7033: &R<S9>, S_7034: &R<S6>) {
        let mut a_7035: Arr<f64> = <Arr<f64>>::u();
        let mut b_7036: Arr<f64> = <Arr<f64>>::u();
        let mut r1_7037: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7038: Arr<f64> = <Arr<f64>>::u();
        let mut r3_7039: Arr<f64> = <Arr<f64>>::u();
        let mut i_7040: i64 = 0;
        let mut x_7041: i64 = 0;
        let mut y_7042: i64 = 0;
        let mut s_7043: f64 = f64::NAN;
        let mut bl_7044: f64 = f64::NAN;
        let mut fl_7045: f64 = f64::NAN;
        let mut x0_7046: i64 = 0;
        let mut x1_7047: i64 = 0;
        let mut q_7048: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9905: i64 = 0;
        let mut y_3_9907: i64 = 0;
        let mut x_3_9911: i64 = 0;
        a_7035 = self.f_nq_967(&k_7033, &Arr::of(vec![236.0, 168.0, 116.0]));
        b_7036 = self.f_nq_967(&k_7033, &Arr::of(vec![180.0, 112.0, 92.0]));
        r1_7037 = self.f_nq_967(&k_7033, &Arr::of(vec![108.0, 144.0, 192.0]));
        r2_7038 = self.f_nq_967(&k_7033, &Arr::of(vec![80.0, 112.0, 164.0]));
        r3_7039 = self.f_nq_967(&k_7033, &Arr::of(vec![148.0, 188.0, 224.0]));
        s_7043 = S_7034.d[5].get();
        bl_7044 = S_7034.w_.r().get(11);
        self.f_R9_968_3(43, 43, 2, 14, &a_7035);
        self.f_R9_968_3(44, 43, 1, 14, &b_7036);
        self.f_R9_968_3(71, 43, 2, 14, &a_7035);
        self.f_R9_968_3(72, 43, 1, 14, &b_7036);
        self.f_R9_968_3(43, 53, 30, 1, &a_7035);
        self.f_R9_968_3(43, 54, 30, 1, &b_7036);
        self.f_dot9_969_0(45, 44, &b_7036, f64::NAN);
        self.f_dot9_969_0(46, 43, &b_7036, f64::NAN);
        self.f_dot9_969_0(70, 44, &b_7036, f64::NAN);
        self.f_dot9_969_0(69, 43, &b_7036, f64::NAN);
        i_7040 = 0;;
        'l1: while (i_7040 < 7) {
            y_7042 = (36 + i_7040);;
            x0_7046 = i64f(m::round((46.0 - ((i_7040 as f64) * 0.8))));;
            x1_7047 = i64f(m::round((70.0 + ((i_7040 as f64) * 0.8))));;
            x_7041 = x0_7046;;
            'l2: while (x_7041 < x1_7047) {
                q_7048 = (if (i_7040 == 0) { r3_7039.clone() } else { (if (i_7040 == 6) { r2_7038.clone() } else { (if (((x_7041 + ((i32i(i_7040) >> (1 & 31)) * 3)) % 6) == 0) { r2_7038.clone() } else { (if ((i32i(i_7040) & i32i(1)) != 0) { r1_7037.clone() } else { self.f_mix_615(&r1_7037, &r2_7038, 0.32) }) }) }) });
                if ((s_7043 > 0.03) && ((s_7043 * 1.35) > ((self.f_hsh_84_0(((x_7041 * 3) + (y_7042 * 17))) * 0.45) + ((i_7040 as f64) * 0.1)))) {
                    q_7048 = (if (i_7040 > 5) { k_7033.sc2_.get() } else { k_7033.sc_.get() });;
                }
                self.f_dot9_969_0(x_7041, y_7042, &q_7048, f64::NAN);
                x_7041 = x_7041 + 1;
            }
            i_7040 = i_7040 + 1;
        }
        if (s_7043 > 0.5) {
            self.f_R9_968_3(47, 35, 22, 1, &k_7033.sc_.get());
        }
        if (bl_7044 > 0.05) {
            i_2_9905 = 0;;
            'l3: while (i_2_9905 < 6) {
                fl_7045 = (m::max(0.0, m::sin(((S_7034.d[17].get() * 3.0) - ((i_2_9905 as f64) * 0.9)))) * bl_7044);;
                x_3_9911 = (67 - (i_2_9905 * 5));;
                y_3_9907 = i64f(m::round((41.0 - (fl_7045 * 2.6))));;
                if (fl_7045 > 0.25) {
                    self.f_R9_968_3(x_3_9911, 41, 4, 2, &r2_7038);
                    self.f_R9_968_3(x_3_9911, y_3_9907, 4, 1, &r3_7039);
                    self.f_R9_968_3((x_3_9911 + 1), (y_3_9907 + 1), 3, 1, &r1_7037);
                }
                i_2_9905 = i_2_9905 + 1;
            }
        }
    }

    fn f_R9_968_4(&self, x_6760: f64, y_6761: f64, w_6762: i64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: f64 = f64::NAN;
        let mut b_6766: f64 = f64::NAN;
        let mut c_6767: f64 = f64::NAN;
        let mut d_6768: f64 = f64::NAN;
        let mut i_6769: f64 = f64::NAN;
        let mut j_6770: f64 = f64::NAN;
        let mut n_6771: f64 = f64::NAN;
        a_6765 = m::max((self.g_X0_6503.get() as f64), x_6760);
        b_6766 = m::min((self.g_X1_6504.get() as f64), (x_6760 + (w_6762 as f64)));
        c_6767 = m::max(0.0, y_6761);
        d_6768 = m::min((self.g_Y1_6506.get() as f64), (y_6761 + (h_6763 as f64)));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while (i_6769 < b_6766) {
                n_6771 = (((j_6770 * 128.0) + i_6769) * 3.0);
                l_g_fb_5.setf(n_6771, q_6764.get(0));;
                l_g_fb_5.setf((n_6771 + 1.0), q_6764.get(1));;
                l_g_fb_5.setf((n_6771 + 2.0), q_6764.get(2));;
                i_6769 = i_6769 + 1.0;
            }
            j_6770 = j_6770 + 1.0;
        }
    }

    fn f_coil_1014(&self, k_7292: &R<S9>, x_7293: f64, y_7294: f64, v_7295: f64) {
        let mut i_7296: i64 = 0;
        let mut j_7297: i64 = 0;
        let mut q_7298: Sym = Sym(0);
        let mut n_7299: i64 = 0;
        let mut a_7300: Arr<f64> = <Arr<f64>>::u();
        let mut b_7301: Arr<f64> = <Arr<f64>>::u();
        n_7299 = i64f(m::round((v_7295 * 8.0)));
        a_7300 = self.f_nq_967(&k_7292, &Arr::of(vec![255.0, 224.0, 160.0]));
        b_7301 = self.f_nq_967(&k_7292, &Arr::of(vec![204.0, 144.0, 88.0]));
        j_7297 = 0;;
        'l1: while (j_7297 < n_7299) {
            i_7296 = 0;;
            'l2: while (i_7296 < 4) {
                q_7298 = self.st.char_at(self.g_ROPE_6582.get(j_7297), (i_7296 as f64));;
                if (q_7298 != Sym(48)) {
                    self.f_R9_968_4((x_7293 + (i_7296 as f64)), (y_7294 + (j_7297 as f64)), 1, 1, &(if (q_7298 == Sym(99)) { a_7300.clone() } else { b_7301.clone() }));
                }
                i_7296 = i_7296 + 1;
            }
            j_7297 = j_7297 + 1;
        }
    }

    fn f_coils_1015(&self, k_7302: &R<S9>, S_7303: &R<S6>) {
        let mut i_7304: i64 = 0;
        let mut id_7305: Sym = Sym(0);
        let mut T_7306: [f64; 4] = <[f64; 4]>::u();
        i_7304 = 0;;
        'l1: while (i_7304 < 3) {
            id_7305 = self.st.char_at(Sym(150), (i_7304 as f64));;
            T_7306 = self.g_TIE_6551.dg(id_7305);;
            self.f_coil_1014(&k_7302, T_7306[2], T_7306[3], (1.0 - self.f_smooth01_150_2((S_7303.k_.r().dg(id_7305)).e_.get(), 0.1, 0.5)));
            i_7304 = i_7304 + 1;
        }
    }

    fn f_winch_994(&self, k_7053: &R<S9>, S_7054: &R<S6>) {
        let mut a_7055: Arr<f64> = <Arr<f64>>::u();
        let mut b_7056: Arr<f64> = <Arr<f64>>::u();
        let mut d_7057: Arr<f64> = <Arr<f64>>::u();
        let mut l_7058: Arr<f64> = <Arr<f64>>::u();
        let mut i_7059: i64 = 0;
        let mut x_7060: i64 = 0;
        let mut y_7061: i64 = 0;
        let mut r_7062: f64 = f64::NAN;
        let mut an_7063: f64 = f64::NAN;
        let mut c_7064: f64 = f64::NAN;
        let mut s_7065: f64 = f64::NAN;
        let mut sn_7066: f64 = f64::NAN;
        let mut j_7067: f64 = f64::NAN;
        let mut i_2_9914: i64 = 0;
        let mut i_3_9915: i64 = 0;
        let mut x_3_9917: i64 = 0;
        let mut x_4_9918: i64 = 0;
        a_7055 = self.f_nq_967(&k_7053, &Arr::of(vec![232.0, 164.0, 112.0]));
        b_7056 = self.f_nq_967(&k_7053, &Arr::of(vec![180.0, 108.0, 88.0]));
        d_7057 = self.f_nq_967(&k_7053, &Arr::of(vec![128.0, 80.0, 108.0]));
        l_7058 = self.f_nq_967(&k_7053, &Arr::of(vec![255.0, 216.0, 160.0]));
        an_7063 = S_7054.d[34].get();
        sn_7066 = S_7054.d[5].get();
        i_7059 = 0;;
        'l1: while (i_7059 < 9) {
            self.f_R9_968_3(i64f(m::round((((98 + 2) as f64) - ((i_7059 as f64) * 0.45)))), ((43 + 1) + i_7059), 1, 1, &d_7057);
            self.f_R9_968_3(i64f(m::round((((98 + 2) as f64) + ((i_7059 as f64) * 0.45)))), ((43 + 1) + i_7059), 1, 1, &d_7057);
            i_7059 = i_7059 + 1;
        }
        y_7061 = (-6);;
        'l2: while (y_7061 <= 6) {
            x_7060 = (-6);;
            'l3: while (x_7060 <= 6) {
                'c3: {
                    r_7062 = m::sqrt((((x_7060 * x_7060) + (y_7061 * y_7061)) as f64));;
                    if ((r_7062 > 5.6) || (r_7062 < 4.2)) {
                        break 'c3;
                    }
                    self.f_dot9_969_0((98 + x_7060), (43 + y_7061), &(if ((y_7061 < (-1)) || (x_7060 > 3)) { l_7058.clone() } else { (if (y_7061 > 2) { b_7056.clone() } else { a_7055.clone() }) }), f64::NAN);
                }
                x_7060 = x_7060 + 1;
            }
            y_7061 = y_7061 + 1;
        }
        i_2_9914 = 0;;
        'l4: while (i_2_9914 < 5) {
            c_7064 = m::cos((an_7063 + (((i_2_9914 as f64) * 6.283185307179586) / 5.0)));;
            s_7065 = m::sin((an_7063 + (((i_2_9914 as f64) * 6.283185307179586) / 5.0)));;
            j_7067 = 1.0;;
            'l5: while (j_7067 <= 4.4) {
                self.f_dot9_969_1((98.0 + (c_7064 * j_7067)), (43.0 + (s_7065 * j_7067)), &(if (i_2_9914 != 0) { a_7055.clone() } else { l_7058.clone() }), f64::NAN);
                j_7067 = (j_7067 + 0.5);;
            }
            i_2_9914 = i_2_9914 + 1;
        }
        self.f_R9_968_3((98 - 1), (43 - 1), 3, 3, &b_7056);
        self.f_R9_968_3(98, 43, 1, 1, &l_7058);
        i_3_9915 = 0;;
        'l6: while (i_3_9915 < 9) {
            x_3_9917 = i64f(m::round((((98 - 1) as f64) - ((i_3_9915 as f64) * 0.55))));;
            self.f_R9_968_3(x_3_9917, ((43 + 1) + i_3_9915), 2, 1, &a_7055);
            self.f_R9_968_3((x_3_9917 + 1), ((43 + 1) + i_3_9915), 1, 1, &b_7056);
            x_4_9918 = i64f(m::round((98.0 + ((i_3_9915 as f64) * 0.55))));;
            self.f_R9_968_3(x_4_9918, ((43 + 1) + i_3_9915), 2, 1, &a_7055);
            self.f_R9_968_3((x_4_9918 + 1), ((43 + 1) + i_3_9915), 1, 1, &b_7056);
            i_3_9915 = i_3_9915 + 1;
        }
        self.f_R9_968_3((98 - 7), (43 + 9), 15, 2, &a_7055);
        self.f_R9_968_3((98 - 7), (43 + 10), 15, 1, &b_7056);
        if (sn_7066 > 0.4) {
            self.f_R9_968_3((98 - 3), (43 - 6), 7, 1, &k_7053.sc_.get());
            self.f_R9_968_3((98 - 7), (43 + 8), 4, 1, &k_7053.sc_.get());
            self.f_R9_968_3((98 + 4), (43 + 8), 4, 1, &k_7053.sc_.get());
        }
    }

    fn f_stakes_1016(&self, k_7307: &R<S9>, S_7308: &R<S6>) {
        let mut a_7309: Arr<f64> = <Arr<f64>>::u();
        let mut b_7310: Arr<f64> = <Arr<f64>>::u();
        let mut i_7311: i64 = 0;
        let mut T_7312: [f64; 4] = <[f64; 4]>::u();
        let mut id_7313: Sym = Sym(0);
        a_7309 = self.f_nq_967(&k_7307, &Arr::of(vec![240.0, 184.0, 128.0]));
        b_7310 = self.f_nq_967(&k_7307, &Arr::of(vec![168.0, 100.0, 84.0]));
        i_7311 = 0;;
        'l1: while (i_7311 < 3) {
            id_7313 = self.st.char_at(Sym(150), (i_7311 as f64));;
            T_7312 = self.g_TIE_6551.dg(id_7313);;
            self.f_R9_968_4(T_7312[0], (T_7312[1] - 1.0), 1, 4, &a_7309);
            self.f_R9_968_4((T_7312[0] + 1.0), (T_7312[1] - 1.0), 1, 4, &b_7310);
            if (S_7308.d[5].get() > 0.4) {
                self.f_R9_968_4(T_7312[0], (T_7312[1] - 2.0), 2, 1, &k_7307.sc_.get());
            }
            i_7311 = i_7311 + 1;
        }
    }

    fn f_rollers_1024(&self, k_7384: &R<S9>, S_7385: &R<S6>) {
        let mut v_7386: f64 = f64::NAN;
        let mut i_7387: i64 = 0;
        let mut x_7388: f64 = f64::NAN;
        let mut y_7389: f64 = f64::NAN;
        let mut p_7390: f64 = f64::NAN;
        let mut d_7391: f64 = f64::NAN;
        let mut h_7392: f64 = f64::NAN;
        let mut j_7393: i64 = 0;
        let mut a_7394: Arr<f64> = <Arr<f64>>::u();
        let mut b_7395: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10051: i64 = 0;
        let mut x_3_10055: i64 = 0;
        let mut y_3_10057: i64 = 0;
        let mut h_3_10059: i64 = 0;
        v_7386 = S_7385.d[12].get();
        a_7394 = k_7384.wt_.get();
        b_7395 = self.f_mix_615(&k_7384.sc2_.get(), &Arr::of(vec![88.0, 104.0, 160.0]), 0.25);
        if (v_7386 < 0.03) {
            return;
        }
        i_7387 = 0;;
        'l1: while (i_7387 < 20) {
            'c1: {
                if (self.f_hsh_84_0(((i_7387 * 11) + 4)) > v_7386) {
                    break 'c1;
                }
                p_7390 = ((((S_7385.d[35].get() * (0.75 + (self.f_hsh_84_0((i_7387 * 3)) * 0.6))) + (self.f_hsh_84_0((i_7387 * 7)) * 9.0)) % 9.0) / 9.0);;
                d_7391 = (vg(&([2.5, 12.0, 5.0, 15.0, 8.0]), (i_7387 % 5)) + (self.f_hsh_84_0((i_7387 * 5)) * 2.0));;
                x_7388 = (128.0 - (m::pow(p_7390, 1.35) * 118.0));;
                if (((d_7391 < 11.0) && (x_7388 > 40.0)) && (x_7388 < 78.0)) {
                    break 'c1;
                }
                y_7389 = (self.f_hill_948_1(x_7388) + d_7391);;
                if (y_7389 > 61.0) {
                    break 'c1;
                }
                h_7392 = (m::abs(m::sin(((x_7388 * 0.42) + ((i_7387 * 2) as f64)))) * (1.0 + (1.6 * self.f_hsh_84_0((i_7387 * 13)))));;
                y_7389 = (y_7389 - h_7392);;
                x_3_10055 = i64f(m::round(x_7388));;
                y_3_10057 = i64f(m::round(y_7389));;
                self.f_R9_968_3(x_3_10055, y_3_10057, 2, 2, &a_7394);
                self.f_R9_968_3((x_3_10055 + 1), (y_3_10057 + 1), 1, 1, &b_7395);
                if (h_7392 < 0.4) {
                    self.f_dot9_969_0((x_3_10055 + 2), (y_3_10057 + 1), &b_7395, 0.6);
                }
            }
            i_7387 = i_7387 + 1;
        }
        i_2_10051 = 0;;
        'l2: while (i_2_10051 < 9) {
            h_3_10059 = i64f(m::round((v_7386 * ((3.4 - ((i_2_10051 as f64) * 0.36)) + (self.f_hsh_84_0((i_2_10051 * 9)) * 0.8)))));;
            j_7393 = 0;;
            'l3: while (j_7393 < h_3_10059) {
                self.f_dot9_969_0((74 + i_2_10051), (57 - j_7393), &(if (j_7393 == (h_3_10059 - 1)) { a_7394.clone() } else { k_7384.sc2_.get() }), f64::NAN);
                j_7393 = j_7393 + 1;
            }
            i_2_10051 = i_2_10051 + 1;
        }
    }

    fn f_R9_968_5(&self, x_6760: f64, y_6761: i64, w_6762: i64, h_6763: i64, q_6764: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6765: f64 = f64::NAN;
        let mut b_6766: f64 = f64::NAN;
        let mut c_6767: i64 = 0;
        let mut d_6768: i64 = 0;
        let mut i_6769: f64 = f64::NAN;
        let mut j_6770: i64 = 0;
        let mut n_6771: f64 = f64::NAN;
        a_6765 = m::max((self.g_X0_6503.get() as f64), x_6760);
        b_6766 = m::min((self.g_X1_6504.get() as f64), (x_6760 + (w_6762 as f64)));
        c_6767 = 0.max(y_6761);
        d_6768 = self.g_Y1_6506.get().min((y_6761 + h_6763));
        j_6770 = c_6767;;
        'l1: while (j_6770 < d_6768) {
            i_6769 = a_6765;;
            'l2: while (i_6769 < b_6766) {
                n_6771 = ((((j_6770 * 128) as f64) + i_6769) * 3.0);
                l_g_fb_5.setf(n_6771, q_6764.get(0));;
                l_g_fb_5.setf((n_6771 + 1.0), q_6764.get(1));;
                l_g_fb_5.setf((n_6771 + 2.0), q_6764.get(2));;
                i_6769 = i_6769 + 1.0;
            }
            j_6770 = j_6770 + 1;
        }
    }

    fn f_icicles_1023(&self, k_7378: &R<S9>, S_7379: &R<S6>) {
        let mut i_7380: i64 = 0;
        let mut v_7381: f64 = f64::NAN;
        let mut l_7382: i64 = 0;
        let mut j_7383: i64 = 0;
        v_7381 = S_7379.d[10].get();
        if (v_7381 < 0.05) {
            return;
        }
        i_7380 = 0;;
        'l1: while (i_7380 < 10) {
            l_7382 = i64f(m::round((v_7381 * (1.0 + (self.f_hsh_84_0((i_7380 * 5)) * 2.4)))));;
            j_7383 = 0;;
            'l2: while (j_7383 < l_7382) {
                self.f_R9_968_5((Arr::<f64>::of(vec![42.0, 45.0, 48.0, 50.0, 54.0, 59.0, 61.0, 65.0, 70.0, 73.0])).get(i_7380), (43 + j_7383), 1, 1, &(if (j_7383 != 0) { k_7378.sc2_.get() } else { k_7378.wt_.get() }));
                j_7383 = j_7383 + 1;
            }
            i_7380 = i_7380 + 1;
        }
    }

    fn f_objects_1041(&self, k_7539: &R<S9>, S_7540: &R<S6>, Q_7541: &Arr<Arr<f64>>) {
        self.f_fence_990(&k_7539, &S_7540);
        self.f_shedback_991(&k_7539, &S_7540);
        self.f_stones_1025(&k_7539, &S_7540);
        self.f_kites_1017(&k_7539, &S_7540);
        self.f_lantern_993(&k_7539, &S_7540);
        self.f_shedfront_992(&k_7539, &S_7540);
        self.f_coils_1015(&k_7539, &S_7540);
        self.f_winch_994(&k_7539, &S_7540);
        self.f_stakes_1016(&k_7539, &S_7540);
        self.f_rollers_1024(&k_7539, &S_7540);
        self.f_icicles_1023(&k_7539, &S_7540);
    }

    fn f_rimmask_1039(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_LB_6631 = self.g_LB_6631.sl();
        let l_g_LM_6630 = self.g_LM_6630.sl();
        let mut i_7530: i64 = 0;
        let mut j_7531: i64 = 0;
        let mut n_7532: i64 = 0;
        n_7532 = (63 * 128);
        i_7530 = (18 * 128);; j_7531 = (i_7530 * 3);;
        'l1: while (i_7530 < n_7532) {
            l_g_LM_6630.seti(i_7530, (if (((m::abs(((l_g_fb_5.geti(j_7531) as f64) - l_g_LB_6631.get(j_7531))) + m::abs(((l_g_fb_5.geti((j_7531 + 1)) as f64) - l_g_LB_6631.get((j_7531 + 1))))) + m::abs(((l_g_fb_5.geti((j_7531 + 2)) as f64) - l_g_LB_6631.get((j_7531 + 2))))) > 34.0) { 1 } else { 0 }));;
            i_7530 = i_7530 + 1; j_7531 = (j_7531 + 3);;
        }
    }

    fn f_rimlight_1040(&self, q_7533: &Arr<f64>, r_7534: f64) {
        let l_g_LM_6630 = self.g_LM_6630.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7535: i64 = 0;
        let mut y_7536: i64 = 0;
        let mut i_7537: i64 = 0;
        let mut j_7538: i64 = 0;
        y_7536 = 19;;
        'l1: while (y_7536 < 63) {
            x_7535 = 50;;
            'l2: while (x_7535 < (128 - 1)) {
                'c2: {
                    i_7537 = ((y_7536 * 128) + x_7535);;
                    if ((!(l_g_LM_6630.geti(i_7537) != 0) || (l_g_LM_6630.geti((i_7537 - 1)) != 0)) || !(l_g_LM_6630.geti((i_7537 + 1)) != 0)) {
                        break 'c2;
                    }
                    j_7538 = (i_7537 * 3);;
                    { let t0 = j_7538; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7533.get(0) - (l_g_fb_5.geti(j_7538) as f64)) * r_7534)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7538 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7533.get(1) - (l_g_fb_5.geti((j_7538 + 1)) as f64)) * r_7534)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7538 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7533.get(2) - (l_g_fb_5.geti((j_7538 + 2)) as f64)) * r_7534)); l_g_fb_5.set(t6, t8);  };
                }
                x_7535 = x_7535 + 1;
            }
            y_7536 = y_7536 + 1;
        }
    }

    fn f_eaves_1022(&self, k_7371: &R<S9>, S_7372: &R<S6>) {
        let mut v_7373: f64 = f64::NAN;
        let mut i_7374: i64 = 0;
        let mut p_7375: f64 = f64::NAN;
        let mut x_7376: f64 = f64::NAN;
        let mut y_7377: i64 = 0;
        v_7373 = S_7372.d[11].get();
        if (v_7373 < 0.04) {
            return;
        }
        i_7374 = 0;;
        'l1: while (i_7374 < 9) {
            'c1: {
                x_7376 = (Arr::<f64>::of(vec![41.0, 47.0, 50.0, 54.0, 58.0, 60.0, 64.0, 75.0, 41.0])).get(i_7374);;
                if (self.f_hsh_84_0(((i_7374 * 3) + 1)) > (v_7373 * 1.3)) {
                    break 'c1;
                }
                y_7377 = 0;;
                'l2: while (y_7377 < (if ((i_7374 != 0) && (i_7374 < 7)) { 9 } else { 14 })) {
                    p_7375 = self.f_pn_945_1(((((y_7377 as f64) * 0.42) - (k_7371.t_.get() * 5.0)) + ((i_7374 * 9) as f64)), i_7374, 64);;
                    if (p_7375 > (0.46 - (v_7373 * 0.12))) {
                        self.f_dot9_969_3(x_7376, (43 + y_7377), &(if (p_7375 > 0.7) { k_7371.r1_.get() } else { k_7371.r2_.get() }), 0.85);
                    }
                    y_7377 = y_7377 + 1;
                }
            }
            i_7374 = i_7374 + 1;
        }
    }

    fn f_duskfog_1029(&self, u_7439: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7440: i64 = 0;
        let mut y_7441: i64 = 0;
        let mut j_7442: i64 = 0;
        let mut a_7443: f64 = f64::NAN;
        let mut i_7444: i64 = 0;
        let mut y_3_10091: i64 = 0;
        let mut x_3_10093: i64 = 0;
        let mut a_2_10096: f64 = f64::NAN;
        let mut a_3_10097: f64 = f64::NAN;
        if !self.g_DFA_6606.get().some() {
            self.g_DFA_6606.set(Ta::<f64>::new(((128 * 56) as f64)));;
            self.g_DFB_6607.set(Ta::<f64>::new(((128 * 56) as f64)));;
            y_7441 = 0;;
            'l1: while (y_7441 < 56) {
                x_7440 = 0;;
                'l2: while (x_7440 < 128) {
                    self.g_DFA_6606.r().set(((y_7441 * 128) + x_7440), (1.0 - (m::sqrt((((((x_7440 - 22) * (x_7440 - 22)) as f64) * 0.35) + (((y_7441 - 33) * (y_7441 - 33)) as f64))) / 34.0)));;
                    { let t0 = self.g_DFB_6607.get(); let t1 = ((y_7441 * 128) + x_7440); let t2 = (self.f_smooth01_150_1(((x_7440 as f64) - ((y_7441 as f64) * 0.8)), 20, 110) * 0.42); t0.set(t1, t2); };
                    x_7440 = x_7440 + 1;
                }
                y_7441 = y_7441 + 1;
            }
        }
        y_3_10091 = 0;;
        'l3: while (y_3_10091 < 56) {
            x_3_10093 = 0;; j_7442 = ((y_3_10091 * 128) * 3);;
            'l4: while (x_3_10093 < 128) {
                i_7444 = ((y_3_10091 * 128) + x_3_10093);;
                a_7443 = self.g_DFA_6606.r().get(i_7444);;
                if (a_7443 > 0.0) {
                    a_2_10096 = ((a_7443 * 0.8) * u_7439);;
                    { let t3 = j_7442; let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((255 - l_g_fb_5.geti(j_7442)) as f64) * a_2_10096)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7442 + 1); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((238 - l_g_fb_5.geti((j_7442 + 1))) as f64) * a_2_10096)); l_g_fb_5.set(t6, t8);  };
                    { let t9 = (j_7442 + 2); let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + (((190 - l_g_fb_5.geti((j_7442 + 2))) as f64) * a_2_10096)); l_g_fb_5.set(t9, t11);  };
                }
                a_3_10097 = (self.g_DFB_6607.r().get(i_7444) * u_7439);;
                { let t12 = j_7442; let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + (((150 - l_g_fb_5.geti(j_7442)) as f64) * a_3_10097)); l_g_fb_5.set(t12, t14);  };
                { let t15 = (j_7442 + 1); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + (((112 - l_g_fb_5.geti((j_7442 + 1))) as f64) * a_3_10097)); l_g_fb_5.set(t15, t17);  };
                { let t18 = (j_7442 + 2); let t19 = l_g_fb_5.geti(t18); let t20 = ((t19 as f64) + (((150 - l_g_fb_5.geti((j_7442 + 2))) as f64) * a_3_10097)); l_g_fb_5.set(t18, t20);  };
                x_3_10093 = x_3_10093 + 1; j_7442 = (j_7442 + 3);;
            }
            y_3_10091 = y_3_10091 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_veil_1030(&self, k_7445: &R<S9>, S_7446: &R<S6>, Q_7447: &Arr<Arr<f64>>) {
        let l_g_FNB_6600 = self.g_FNB_6600.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7448: f64 = f64::NAN;
        let mut x_7449: i64 = 0;
        let mut y_7450: i64 = 0;
        let mut a_7451: f64 = f64::NAN;
        let mut b_7452: f64 = f64::NAN;
        let mut i_7453: i64 = 0;
        let mut j_7454: i64 = 0;
        let mut q_7455: Arr<f64> = <Arr<f64>>::u();
        let mut z_7456: f64 = f64::NAN;
        let mut u_7457: f64 = f64::NAN;
        let mut ra_7458: f64 = f64::NAN;
        let mut rb_7459: f64 = f64::NAN;
        let mut rv_7460: f64 = f64::NAN;
        v_7448 = S_7446.d[13].get();
        q_7455 = self.f_mix_615(&Q_7447.get(1), &Q_7447.get(2), 0.5);
        u_7457 = (v_7448 * k_7445.uW_.get());
        if (v_7448 < 0.02) {
            return;
        }
        rv_7460 = (v_7448 * (1.0 - (0.3 * k_7445.uW_.get())));
        if (u_7457 > 0.02) {
            self.f_duskfog_1029(u_7457);
        }
        y_7450 = 0;;
        'l1: while (y_7450 < 56) {
            ra_7458 = (if (y_7450 < 9) { 0.9 } else { m::max(0.0, (0.9 - (((y_7450 - 9) as f64) * (0.024 + (0.008 * k_7445.nW_.get()))))) });;
            rb_7459 = self.f_clamp_2_3((((y_7450 + 6) as f64) / 26.0), 0.3, 1);;
            x_7449 = 0;; i_7453 = (y_7450 * 128);; j_7454 = (i_7453 * 3);;
            'l2: while (x_7449 < 128) {
                'c2: {
                    b_7452 = l_g_FNB_6600.get(i_7453);;
                    a_7451 = (ra_7458 - (self.f_clamp_2_2(((b_7452 - 0.52) * 3.6), (-0.05), 0.5) * rb_7459));;
                    if (a_7451 <= 0.02) {
                        break 'c2;
                    }
                    a_7451 = (a_7451 * rv_7460);;
                    z_7456 = ((b_7452 - 0.5) * 16.0);;
                    { let t0 = j_7454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((m::min(254.0, (q_7455.get(0) + z_7456)) - (l_g_fb_5.geti(j_7454) as f64)) * a_7451)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((m::min(254.0, (q_7455.get(1) + z_7456)) - (l_g_fb_5.geti((j_7454 + 1)) as f64)) * a_7451)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((m::min(254.0, (q_7455.get(2) + z_7456)) - (l_g_fb_5.geti((j_7454 + 2)) as f64)) * a_7451)); l_g_fb_5.set(t6, t8);  };
                }
                x_7449 = x_7449 + 1; i_7453 = i_7453 + 1; j_7454 = (j_7454 + 3);;
            }
            y_7450 = y_7450 + 1;
        }
    }

    fn f_halo_621_1(&self, cx_4177: f64, cy_4178: f64, r_4179: f64, q_4180: &Arr<f64>, a_4181: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4177 = cx_4177;
        let mut cy_4178 = cy_4178;
        let mut i_4182: f64 = f64::NAN;
        let mut j_4183: f64 = f64::NAN;
        let mut rr_4184: f64 = f64::NAN;
        let mut v_4185: f64 = f64::NAN;
        let mut n_4186: f64 = f64::NAN;
        let mut f_4187: f64 = f64::NAN;
        let mut q_2_8932: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8934: f64 = f64::NAN;
        rr_4184 = (r_4179 * r_4179);
        q_2_8932 = self.f_C_1(&q_4180);;
        cx_4177 = ((i32f(cx_4177) | i32i(0)) as f64);;
        cy_4178 = ((i32f(cy_4178) | i32i(0)) as f64);;
        j_4183 = m::max((-r_4179), (-cy_4178));;
        'l1: while ((j_4183 <= r_4179) && ((cy_4178 + j_4183) < 64.0)) {
            i_4182 = m::max((-r_4179), (-cx_4177));;
            'l2: while ((i_4182 <= r_4179) && ((cx_4177 + i_4182) < 128.0)) {
                'c2: {
                    v_4185 = ((i_4182 * i_4182) + (j_4183 * j_4183));;
                    if (v_4185 >= rr_4184) {
                        break 'c2;
                    }
                    v_2_8934 = (1.0 - (m::sqrt(v_4185) / r_4179));;
                    v_2_8934 = (v_2_8934 * ((a_4181 * (0.5 + (0.5 * v_2_8934))) * 1.5));;
                    n_4186 = (((((cy_4178 + j_4183) * 128.0) + cx_4177) + i_4182) * 3.0);
                    f_4187 = (1.0 / 255.0);
                    { let t0 = n_4186; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4186)) as f64) * q_2_8932.get(0)) * f_4187) * v_2_8934)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4186 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 1.0))) as f64) * q_2_8932.get(1)) * f_4187) * v_2_8934)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4186 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4186 + 2.0))) as f64) * q_2_8932.get(2)) * f_4187) * v_2_8934)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4182 = i_4182 + 1.0;
            }
            j_4183 = j_4183 + 1.0;
        }
    }

    fn f_bits_1031(&self, k_7461: &R<S9>, S_7462: &R<S6>) {
        let mut L_7463: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7464: i64 = 0;
        let mut q_7465: Arr<f64> = <Arr<f64>>::u();
        let mut r_7466: f64 = f64::NAN;
        let mut c_7467: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        L_7463 = S_7462.lv_.get();
        r_7466 = ((4.0 * S_7462.w_.r().get(2)) + (13.0 * S_7462.w_.r().get(11)));
        c_7467 = Arr::<Arr<f64>>::of(vec![k_7461.lf1_.get(), k_7461.lf2_.get()]);
        if ((self.rng.next() < (r_7466 * k_7461.dt_.get())) && (L_7463.len() < 26)) {
            let _ = L_7463.push(Arr::<f64>::of(vec![(80.0 + (self.rng.next() * 50.0)), (46.0 + (self.rng.next() * 12.0)), (self.rng.next() * 6.0), self.rng.next()]));
        }
        i_7464 = (L_7463.len() - 1);;
        'l1: while (i_7464 >= 0) {
            'c1: {
                q_7465 = L_7463.get(i_7464);;
                {  let t0 = q_7465.get(0); let t1 = (t0 - ((k_7461.dt_.get() * (10.0 + (S_7462.d[8].get() * 38.0))) * (0.7 + (q_7465.get(3) * 0.5)))); q_7465.set(0, t1);  };
                {  let t2 = q_7465.get(1); let t3 = (t2 + (k_7461.dt_.get() * (-5.0 + (m::sin(((k_7461.t_.get() * 2.0) + q_7465.get(2))) * 7.0)))); q_7465.set(1, t3);  };
                if ((q_7465.get(0) < -2.0) || (q_7465.get(1) > 65.0)) {
                    let _ = L_7463.splice((i_7464 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_dot9_969_1(q_7465.get(0), q_7465.get(1), &c_7467.get((i32i(i_7464) & i32i(1))), f64::NAN);
                self.f_dot9_969_1((q_7465.get(0) + 1.0), (q_7465.get(1) - ((if (m::sin(((k_7461.t_.get() * 5.0) + q_7465.get(2))) > 0.0) { 1 } else { 0 }) as f64)), &c_7467.get((i32i(i_7464) & i32i(1))), f64::NAN);
            }
            i_7464 = i_7464 - 1;
        }
    }

    fn f_tufts_989(&self, k_7001: &R<S9>, S_7002: &R<S6>, Q_7003: &Arr<Arr<f64>>) {
        let mut i_7004: i64 = 0;
        let mut x_7005: f64 = f64::NAN;
        let mut h_7006: f64 = f64::NAN;
        let mut j_7007: i64 = 0;
        let mut n_7008: f64 = f64::NAN;
        let mut l_7009: f64 = f64::NAN;
        let mut f_7010: f64 = f64::NAN;
        let mut p_7011: f64 = f64::NAN;
        let mut sn_7012: f64 = f64::NAN;
        let mut a_7013: Arr<f64> = <Arr<f64>>::u();
        let mut b_7014: Arr<f64> = <Arr<f64>>::u();
        let mut p_2_9896: f64 = f64::NAN;
        sn_7012 = self.f_clamp_2_0(((S_7002.d[5].get() * 1.3) - 0.25), 0, 1);
        a_7013 = self.f_mix_615(&self.f_mix_615(&Q_7003.get(13), &Q_7003.get(12), 0.35), &k_7001.sc3_.get(), (sn_7012 * 0.5));
        b_7014 = self.f_mix_615(&self.f_mix_615(&Q_7003.get(11), &Q_7003.get(12), 0.3), &k_7001.sc_.get(), (sn_7012 * 0.7));
        i_7004 = 0;;
        'l1: while (i_7004 < 15) {
            n_7008 = self.f_hsh_84_0(((i_7004 * 7) + 3));;
            x_7005 = (if (i_7004 < 11) { ((101.0 + ((i_7004 as f64) * 2.6)) + n_7008) } else { ((84.0 + (((i_7004 - 11) as f64) * 3.4)) + n_7008) });;
            h_7006 = (((if (i_7004 < 11) { ((2.4 + (n_7008 * 5.0)) + ((i_7004 as f64) * 0.24)) } else { (2.0 + (n_7008 * 2.0)) }) * (1.0 - (0.45 * sn_7012))) * ((1.0 - (0.3 * S_7002.w_.r().get(7))) - (0.3 * S_7002.w_.r().get(6))));;
            p_7011 = self.f_gustat_987(&S_7002, x_7005);;
            p_2_9896 = (if ((p_7011 > 0.0) && (p_7011 < 2.6)) { m::sin(((p_7011 / 2.6) * 3.141592653589793)) } else { 0.0 });;
            l_7009 = (((0.5 + (S_7002.d[21].get() * (2.0 + n_7008))) + (p_2_9896 * (1.4 + (S_7002.d[8].get() * 2.0)))) + (m::sin(((S_7002.d[17].get() * 2.2) + (x_7005 * 0.14))) * (0.5 + (S_7002.d[8].get() * 1.4))));;
            j_7007 = 0;;
            'l2: while ((j_7007 as f64) < h_7006) {
                f_7010 = ((j_7007 as f64) / h_7006);;
                self.f_dot9_969_1((x_7005 - (((l_7009 * f_7010) * f_7010) * (h_7006 / 5.0))), (63.0 - ((j_7007 as f64) * (1.0 - (m::min(0.4, (l_7009 * 0.05)) * f_7010)))), &(if ((i32i(i_7004) & i32i(1)) != 0) { a_7013.clone() } else { (if (f_7010 > 0.5) { b_7014.clone() } else { a_7013.clone() }) }), f64::NAN);
                j_7007 = j_7007 + 1;
            }
            i_7004 = i_7004 + 1;
        }
    }

    fn f_land9_1019(&self, X_7341: f64) -> [f64; 2] {
        let mut r_7342: f64 = f64::NAN;
        let mut h_7343: f64 = f64::NAN;
        r_7342 = self.rng.next();
        if (((X_7341 > 42.0) && (X_7341 < 74.0)) && (r_7342 < 0.62)) {
            return [(36.0 + (self.rng.next() * 6.0)), 1.0];
        }
        h_7343 = self.f_hill_948_1(X_7341);;
        if (X_7341 > 24.0) {
            return [(h_7343 + (self.rng.next() * (64.0 - h_7343))), 1.0];
        }
        return [(44.0 + (self.rng.next() * 19.0)), 0.0];
    }

    fn f_pick9_1020(&self, S_7344: &R<S6>, q_7345: &R<S18>, warm_7346: i64) {
        let mut r_7347: f64 = f64::NAN;
        let mut z_7348: f64 = f64::NAN;
        let mut m_7349: i64 = 0;
        let mut L_7350: [f64; 2] = <[f64; 2]>::u();
        let mut X_7351: f64 = f64::NAN;
        r_7347 = self.rng.next();
        z_7348 = 0.0;
        q_7345.k_.set(-1.0);;
        m_7349 = 0;;
        'l1: while (m_7349 < 6) {
            z_7348 = (z_7348 + S_7344.I_.r().get(m_7349));;
            if (r_7347 < z_7348) {
                q_7345.k_.set((m_7349 as f64));;
                break 'l1;
            }
            m_7349 = m_7349 + 1;
        }
        q_7345.w_.set((self.rng.next() * 0.8));;
        if (q_7345.k_.get() < 0.0) {
            return;
        }
        q_7345.y_.set((if (warm_7346 != 0) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7345.s_.set(vgf(&self.g_SLN_6591, q_7345.k_.get()));;
        X_7351 = (self.rng.next() * 128.0);;
        L_7350 = self.f_land9_1019(X_7351);;
        q_7345.l_.set(L_7350[0]);;
        q_7345.g_.set(L_7350[1]);;
        q_7345.x_.set((X_7351 - (q_7345.s_.get() * (q_7345.l_.get() - q_7345.y_.get()))));;
        q_7345.b_.set(0.0);;
        q_7345.h_.set((self.rng.next() * 6.0));;
        q_7345.v_.set((vgf(&self.g_VEL_6592, q_7345.k_.get()) * (0.85 + (self.rng.next() * 0.3))));;
        if (q_7345.y_.get() > q_7345.l_.get()) {
            q_7345.y_.set((q_7345.l_.get() - 1.0));;
        }
    }

    fn f_fall_1021(&self, k_7352: &R<S9>, S_7353: &R<S6>, fresh_7354: bool) {
        let mut i_7355: i64 = 0;
        let mut j_7356: i64 = 0;
        let mut q_7357: R<S18> = <R<S18>>::u();
        let mut n_7358: i64 = 0;
        let mut A_7359: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut I_7360: Ta<f64> = <Ta<f64>>::u();
        let mut to_7361: f64 = f64::NAN;
        let mut L_7362: i64 = 0;
        let mut x_7363: f64 = f64::NAN;
        let mut y_7364: f64 = f64::NAN;
        let mut c1_7365: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7366: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7367: Arr<f64> = <Arr<f64>>::u();
        let mut f_7368: f64 = f64::NAN;
        let mut sum_7369: f64 = f64::NAN;
        let mut idle_7370: i64 = 0;
        let mut i_2_10031: i64 = 0;
        let mut i_3_10032: i64 = 0;
        let mut i_4_10033: i64 = 0;
        let mut i_5_10034: i64 = 0;
        let mut q_3_10037: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10038: i64 = 0;
        let mut y_2_10040: i64 = 0;
        let mut j_3_10043: i64 = 0;
        n_7358 = 170;
        A_7359 = S_7353.dp_.get();
        I_7360 = S_7353.I_.get();
        c1_7365 = k_7352.r1_.get();
        c2_7366 = k_7352.r2_.get();
        cs_7367 = k_7352.wt_.get();
        sum_7369 = 0.0;
        idle_7370 = 1;
        i_7355 = 0;;
        'l1: while (i_7355 < 6) {
            to_7361 = (if ((self.g_KIND_6590.getf(S_7353.d[0].get()) == (i_7355 as f64)) && (S_7353.d[2].get() > 2.8)) { self.g_RATE_6589.getf(S_7353.d[0].get()) } else { 0.0 });;
            I_7360.set(i_7355, (if (to_7361 > I_7360.get(i_7355)) { m::min(to_7361, (I_7360.get(i_7355) + (k_7352.dt_.get() * (0.012 + (I_7360.get(i_7355) * 0.45))))) } else { m::max(to_7361, (I_7360.get(i_7355) - (k_7352.dt_.get() * (0.02 + (I_7360.get(i_7355) * 0.4))))) }));;
            sum_7369 = (sum_7369 + I_7360.get(i_7355));;
            i_7355 = i_7355 + 1;
        }
        if fresh_7354 {
            i_2_10031 = 0;;
            'l2: while (i_2_10031 < 6) {
                I_7360.set(i_2_10031, (if (self.g_KIND_6590.getf(S_7353.d[0].get()) == (i_2_10031 as f64)) { self.g_RATE_6589.getf(S_7353.d[0].get()) } else { 0.0 }));;
                i_2_10031 = i_2_10031 + 1;
            }
            i_3_10032 = 0;;
            'l3: while (i_3_10032 < n_7358) {
                let _ = A_7359.push(R::new(S18 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_10032 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.1), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                self.f_pick9_1020(&S_7353, &A_7359.get(i_3_10032), 1);
                i_3_10032 = i_3_10032 + 1;
            }
        }
        if ((sum_7369 < 0.003) && !tr(S_7353.d[33].get())) {
            return;
        }
        S_7353.d[33].set((false as i64 as f64));;
        i_4_10033 = 0;;
        'l4: while (i_4_10033 < n_7358) {
            'c4: {
                q_7357 = A_7359.get(i_4_10033);;
                if (q_7357.k_.get() < 0.0) {
                    {  let t0 = q_7357.w_.get(); let t1 = (t0 - k_7352.dt_.get()); q_7357.w_.set(t1);  };
                    if ((q_7357.w_.get() < 0.0) && (sum_7369 > 0.004)) {
                        self.f_pick9_1020(&S_7353, &q_7357, 0);
                    }
                    break 'c4;
                }
                S_7353.d[33].set((true as i64 as f64));;
                if tr(q_7357.b_.get()) {
                    {  let t2 = q_7357.vy_.get(); let t3 = (t2 + (95.0 * k_7352.dt_.get())); q_7357.vy_.set(t3);  };
                    {  let t4 = q_7357.y_.get(); let t5 = (t4 + (q_7357.vy_.get() * k_7352.dt_.get())); q_7357.y_.set(t5);  };
                    {  let t6 = q_7357.x_.get(); let t7 = (t6 + (q_7357.s_.get() * k_7352.dt_.get())); q_7357.x_.set(t7);  };
                    if (q_7357.y_.get() > q_7357.l_.get()) {
                        q_7357.y_.set(q_7357.l_.get());;
                        {  let t8 = q_7357.b_.get(); let n_ = t8 + 1.0; q_7357.b_.set(n_);  };
                        q_7357.vy_.set(-14.0);;
                        if (q_7357.b_.get() > 5.0) {
                            q_7357.k_.set(-1.0);;
                            break 'c4;
                        }
                    }
                    self.f_dot9_969_1(q_7357.x_.get(), (q_7357.y_.get() - 1.0), &cs_7367, f64::NAN);
                    self.f_dot9_969_1((q_7357.x_.get() + 1.0), (q_7357.y_.get() - 1.0), &cs_7367, f64::NAN);
                    self.f_dot9_969_1(q_7357.x_.get(), q_7357.y_.get(), &cs_7367, f64::NAN);
                    self.f_dot9_969_1((q_7357.x_.get() + 1.0), q_7357.y_.get(), &c2_7366, f64::NAN);
                    break 'c4;
                }
                {  let t9 = q_7357.y_.get(); let t10 = (t9 + (q_7357.v_.get() * k_7352.dt_.get())); q_7357.y_.set(t10);  };
                {  let t11 = q_7357.x_.get(); let t12 = (t11 + ((q_7357.v_.get() * q_7357.s_.get()) * k_7352.dt_.get())); q_7357.x_.set(t12);  };
                if (q_7357.y_.get() >= q_7357.l_.get()) {
                    if ((q_7357.k_.get() == 2.0) && tr(q_7357.g_.get())) {
                        q_7357.b_.set(1.0);;
                        q_7357.vy_.set((-16.0 - (self.rng.next() * 12.0)));;
                        q_7357.s_.set(((self.rng.next() * 14.0) - 10.0));;
                        if ((q_7357.l_.get() < 43.0) && (q_7357.x_.get() < 78.0)) {
                            if ((q_7357.x_.get() < 52.0) || (self.rng.next() < 0.3)) { q_7357.l_.set((57.0 + (self.rng.next() * 5.0)));; } else { q_7357.l_.set((41.0 + self.rng.next()));; }
                            q_7357.s_.set((-9.0 - (self.rng.next() * 9.0)));;
                        }
                        break 'c4;
                    }
                    if (((q_7357.k_.get() != 4.0) && tr(q_7357.g_.get())) && (S_7353.sp_.r().len() < 40)) {
                        let _ = S_7353.sp_.r().push(Arr::<f64>::of(vec![q_7357.x_.get(), q_7357.l_.get(), 0.01]));
                    }
                    self.f_pick9_1020(&S_7353, &q_7357, 0);
                    break 'c4;
                }
                x_7363 = q_7357.x_.get();;
                y_7364 = q_7357.y_.get();;
                if (q_7357.k_.get() == 4.0) {
                    x_2_10038 = i64f(m::round((x_7363 + (m::sin(((k_7352.t_.get() * 0.9) + q_7357.h_.get())) * 1.8))));;
                    y_2_10040 = i64f(m::round(y_7364));;
                    self.f_dot9_969_0(x_2_10038, y_2_10040, &cs_7367, f64::NAN);
                    if (q_7357.f_.get() == 1.0) {
                        self.f_dot9_969_0((x_2_10038 + 1), y_2_10040, &cs_7367, f64::NAN);
                        self.f_dot9_969_0(x_2_10038, (y_2_10040 + 1), &cs_7367, f64::NAN);
                        self.f_dot9_969_0((x_2_10038 + 1), (y_2_10040 + 1), &c2_7366, f64::NAN);
                    }
                    break 'c4;
                }
                if (q_7357.k_.get() == 2.0) {
                    self.f_dot9_969_1(x_7363, y_7364, &cs_7367, f64::NAN);
                    self.f_dot9_969_1((x_7363 + 1.0), y_7364, &cs_7367, f64::NAN);
                    self.f_dot9_969_1(x_7363, (y_7364 + 1.0), &cs_7367, f64::NAN);
                    self.f_dot9_969_1((x_7363 + 1.0), (y_7364 + 1.0), &c2_7366, f64::NAN);
                    break 'c4;
                }
                if (q_7357.k_.get() == 3.0) {
                    if ((i32i(i_4_10033) & i32i(1)) != 0) {
                        self.f_dot9_969_1(x_7363, y_7364, &cs_7367, f64::NAN);
                        self.f_dot9_969_1((x_7363 + 1.0), y_7364, &cs_7367, f64::NAN);
                        self.f_dot9_969_1(x_7363, (y_7364 + 1.0), &c2_7366, f64::NAN);
                    } else {
                        j_7356 = 0;;
                        'l5: while (j_7356 < 3) {
                            self.f_dot9_969_1((x_7363 - ((j_7356 as f64) * q_7357.s_.get())), (y_7364 - (j_7356 as f64)), &c2_7366, (0.9 - ((j_7356 as f64) * 0.2)));
                            j_7356 = j_7356 + 1;
                        }
                    }
                    break 'c4;
                }
                L_7362 = ((if (q_7357.k_.get() == 1.0) { 9 } else { (if (q_7357.k_.get() == 5.0) { 6 } else { 4 }) }) - (if (q_7357.f_.get() < 1.0) { 2 } else { 0 }));;
                j_3_10043 = 0;;
                'l6: while (j_3_10043 < L_7362) {
                    self.f_dot9_969_1((x_7363 - ((j_3_10043 as f64) * q_7357.s_.get())), (y_7364 - (j_3_10043 as f64)), &(if ((j_3_10043 < 2) && (q_7357.f_.get() == 1.0)) { c1_7365.clone() } else { c2_7366.clone() }), ((if (q_7357.f_.get() < 1.0) { 0.5 } else { 0.85 }) * (1.0 - (((j_3_10043 as f64) / (L_7362 as f64)) * 0.6))));
                    j_3_10043 = j_3_10043 + 1;
                }
            }
            i_4_10033 = i_4_10033 + 1;
        }
        i_5_10034 = (S_7353.sp_.r().len() - 1);;
        'l7: while (i_5_10034 >= 0) {
            'c7: {
                q_3_10037 = S_7353.sp_.r().get(i_5_10034);;
                {  let t13 = q_3_10037.get(2); let t14 = (t13 + (k_7352.dt_.get() * 3.6)); q_3_10037.set(2, t14);  };
                f_7368 = q_3_10037.get(2);;
                if (f_7368 > 1.0) {
                    let _ = S_7353.sp_.r().splice((i_5_10034 as f64), 1.0, vec![]);
                    break 'c7;
                }
                self.f_dot9_969_1(((q_3_10037.get(0) - 1.0) - (f_7368 * 2.0)), ((q_3_10037.get(1) - 1.0) - f_7368), &c1_7365, (0.75 * (1.0 - f_7368)));
                self.f_dot9_969_1(((q_3_10037.get(0) + 1.0) + (f_7368 * 2.0)), ((q_3_10037.get(1) - 1.0) - f_7368), &c1_7365, (0.75 * (1.0 - f_7368)));
            }
            i_5_10034 = i_5_10034 - 1;
        }
    }

    fn f_anon_1042(&self, c_7546: &R<S7>, o_7547: &R<S0>) {
        let mut k_7548: R<S9> = <R<S9>>::u();
        let mut S_7549: R<S6> = <R<S6>>::u();
        let mut on_7550: f64 = f64::NAN;
        let mut fresh_7551: bool = false;
        let mut i_7552: i64 = 0;
        let mut w_7553: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7554: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7555: f64 = f64::NAN;
        let mut v_7556: f64 = f64::NAN;
        let mut i_3_10130: i64 = 0;
        let mut i_4_10131: i64 = 0;
        let mut v_2_10132: f64 = f64::NAN;
        let mut v_3_10133: f64 = f64::NAN;
        let mut v_4_10134: R<S10> = <R<S10>>::u();
        k_7548 = self.f_wk_88(&c_7546, &o_7547);
        S_7549 = c_7546.st_.r().kh9_.get();
        on_7550 = (if (o_7547.page_.get().some() && !((self.g_IX_6464.dg(o_7547.page_.get())).is_nan())) { self.g_IX_6464.dg(o_7547.page_.get()) } else { ((if k_7548.storm_.get() { 11 } else { (if k_7548.snow_.get() { 9 } else { (if k_7548.rain_.get() { 5 } else { (if k_7548.cloudy_.get() { 3 } else { (if (o_7547.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7551 = !S_7549.clone().some();
        self.f_place_952();
        self.f_skies9_956();
        if fresh_7551 {
            S_7549 = { let t0 = c_7546.st_.get(); let t1 = { let t2: f64 = on_7550; let t3: f64 = ((if (k_7548.el_.get() > 0.36) { 0 } else { (if (k_7548.el_.get() > (-0.12)) { 1 } else { 2 }) }) as f64); let t4: Ta<f64> = Ta::<f64>::new(12.0); let t5: Ta<f64> = Ta::<f64>::new(12.0); let t6: f64 = 99.0; let t7: f64 = 99.0; let t8: f64 = k_7548.el_.get(); let t9: R<S16> = R::new(S16 { d: [JC::new(<R<S17>>::u()), JC::new(<R<S17>>::u())], x: Default::default() }); let t10: Ta<f64> = Ta::<f64>::new(6.0); let t11: Arr<R<S18>> = Arr::<R<S18>>::of(vec![]); let t12: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t13: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t14: Ta<f64> = Ta::<f64>::new(12.0); let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = 1e-9; let t26: f64 = 0.5; let t27: f64 = 0.5; let t28: f64 = 0.5; let t29: f64 = 0.5; let t30: f64 = (-3.5); let t31: f64 = 0.1; let t32: f64 = 88.5; let t33: f64 = 1e-9; let t34: f64 = 2.5; let t35: f64 = 0.0; let t36: f64 = 63.5; let t37: f64 = 13.5; let t38: f64 = 1e-9; let t39: f64 = (-1.0 - 1e-9); let t40: f64 = 1e-9; let t41: f64 = 74.0; let t42: f64 = 0.0; let t43: f64 = (true as i64 as f64); let t44: f64 = 0.3; let t45: f64 = 0.5; let t46: Ta<f32> = Ta::<f32>::new(256.0); let t47: f64 = 0.0; let t48: f64 = 1e-9; let t49: f64 = 1e-9; let t50: R<S19> = R::new(S19 { p_: Cell::new((1.0 + 1e-9)), k_: Cell::new(0.0), x_: Cell::new(0.5), y_: Cell::new(0.5), a_: Cell::new(0.01) }); let t51: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![18.5, 41.0, 1.0, 3.0]), Arr::<f64>::of(vec![36.5, 43.0, 4.0, 5.0]), Arr::<f64>::of(vec![88.5, 41.0, 2.0, 4.0]), Arr::<f64>::of(vec![112.5, 40.0, 6.0, 3.0])]); let t52: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); R::new(S6 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(t47), Cell::new(t48), Cell::new(t49)], x: Default::default(), w_: JC::new(t4), v_: JC::new(t5), k_: JC::new(t9), I_: JC::new(t10), dp_: JC::new(t11), sp_: JC::new(t12), lv_: JC::new(t13), cx_: JC::new(t14), hs_: JC::new(t46), lo_: JC::new(t50), bo_: JC::new(t51), kb_: JC::new(t52), sf9_: JC::new(<R<S20>>::u()) }) }; t0.kh9_.set(t1.clone()); t1 };;
            {  let t53 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(134)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(39.0), top_: Cell::new(1.0), base_: Cell::new(27.0), ground_: Cell::new(39.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([58.0, 122.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(0.0), size_: Cell::new(Sym(135)) })); S_7549.sf9_.set(t53); };
            { let t57 = S_7549.w_.get(); let t58 = on_7550; let t59 = { let t54 = S_7549.v_.get(); let t55 = on_7550; let t56 = 1; t54.setif(t55, t56); t56 }; t57.setif(t58, t59); };
            i_7552 = 0;;
            'l1: while (i_7552 < 4) {
                S_7549.k_.r().ds(self.g_KID_6547.get(i_7552), R::new(S17 { x_: Cell::new(60.5), y_: Cell::new(20.5), u_: Cell::new(1e-9), e_: Cell::new(1e-9), a_: Cell::new(0.01), to_: Cell::new(0.0), dl_: Cell::new(1e-9), kd_: Cell::new(0.0), fl_: Cell::new(1e-9), wt_: Cell::new(1e-9), hid_: Cell::new(1e-9), pull_: Cell::new(1e-9), ox_: Cell::new(1e-9), oy_: Cell::new(1e-9), tx_: Cell::new(60.5), ty_: Cell::new(20.5) }));;
                i_7552 = i_7552 + 1;
            }
        }
        if !same(S_7549.d[0].get(), on_7550) {
            S_7549.d[0].set(on_7550);;
            S_7549.d[2].set(0.0);;
            S_7549.d[3].set(0.0);;
        }
        {  let t60 = S_7549.d[2].get(); let t61 = (t60 + k_7548.dt_.get()); S_7549.d[2].set(t61);  };
        {  let t62 = S_7549.d[3].get(); let t63 = (t62 + k_7548.dt_.get()); S_7549.d[3].set(t63);  };
        {  let t64 = S_7549.d[32].get(); let n_ = t64 + 1.0; S_7549.d[32].set(n_);  };
        self.f_clock_1035(&k_7548, &S_7549, on_7550, fresh_7551);
        w_7553 = S_7549.w_.get();;
        Q_7554 = self.f_tints_965(&k_7548, &w_7553);;
        self.f_palette9_1037(&k_7548, &S_7549, &Q_7554);
        lf_7555 = self.f_flash_1038(&k_7548, &S_7549, on_7550, fresh_7551);;
        v_7556 = S_7549.k_.r().d[0].r().y_.get();;
        i_3_10130 = 0;;
        'l2: while (i_3_10130 < 4) {
            self.f_kitestep_999(&k_7548, &S_7549, self.g_KID_6547.get(i_3_10130), i_3_10130, fresh_7551);
            i_3_10130 = i_3_10130 + 1;
        }
        self.f_history_1007(&k_7548, &S_7549, fresh_7551);
        if !fresh_7551 {
            if (S_7549.k_.r().d[0].r().u_.get() > 0.02) {
                {  let t65 = S_7549.d[34].get(); let t66 = (t65 + self.f_clamp_2_2(((v_7556 - S_7549.k_.r().d[0].r().y_.get()) * 0.35), (-0.25), 0.25)); S_7549.d[34].set(t66);  };
            }
            if ((on_7550 == 7.0) && (S_7549.k_.r().d[0].r().e_.get() > 0.02)) {
                {  let t67 = S_7549.d[34].get(); let t68 = (t67 - (k_7548.dt_.get() * 5.0)); S_7549.d[34].set(t68);  };
            }
        }
        if (fresh_7551 || ((i32f(S_7549.d[32].get()) & i32i(1)) != 0)) {
            if !fresh_7551 {
                self.g_fb_5.put(&S_7549.kb_.r(), f64::NAN);
            }
            self.f_skyfill_975(&k_7548, &S_7549, &Q_7554);
            self.f_starry_979(&k_7548, &S_7549);
            self.f_lights9_978(&k_7548, &S_7549, &Q_7554);
            self.f_clouds_976(&k_7548, &S_7549, &Q_7554, (if ((on_7550 == 11.0) || (w_7553.get(11) > 0.3)) { lf_7555 } else { 0.0 }));
            self.f_front9_977(&k_7548, &S_7549, &Q_7554);
            self.f_rainbow_1033(&k_7548, &S_7549);
            self.f_bay_980(&k_7548, &S_7549, &Q_7554);
            self.f_hamlet9_983(&k_7548, &S_7549, &Q_7554);
            if fresh_7551 {
                self.f_meadow_986(&k_7548, &S_7549, &Q_7554);
            }
            S_7549.kb_.r().put(&self.g_fb_5, f64::NAN);
        } else {
            self.g_fb_5.put(&S_7549.kb_.r(), f64::NAN);
            self.f_meadow_986(&k_7548, &S_7549, &Q_7554);
            S_7549.kb_.r().put(&self.g_fb_5, f64::NAN);
        }
        self.f_crests_981(&k_7548, &S_7549);
        self.f_sails_985(&k_7548, &S_7549, on_7550, fresh_7551);
        self.f_plumes_1032(&k_7548, &S_7549);
        if (S_7549.d[13].get() > 0.02) {
            self.f_whitesea_1028(&k_7548, &S_7549, &Q_7554);
        }
        self.f_underkites_1018(&k_7548, &S_7549, &Q_7554);
        self.f_brow_988(&k_7548, &S_7549, &Q_7554);
        self.g_LB_6631.put(&self.g_fb_5, f64::NAN);
        self.f_objects_1041(&k_7548, &S_7549, &Q_7554);
        v_2_10132 = m::max(k_7548.sun_.get(), (k_7548.moon_.get() * 0.6));;
        if ((v_2_10132 > 0.03) || (lf_7555 > 0.03)) {
            self.f_rimmask_1039();
            if (v_2_10132 > 0.03) {
                self.f_rimlight_1040(&(if (k_7548.sun_.get() > 0.02) { self.f_C_1(&Arr::of(vec![255.0, 216.0, 132.0])) } else { self.f_C_1(&Arr::of(vec![200.0, 220.0, 255.0])) }), ((if (k_7548.sun_.get() > 0.02) { 0.5 } else { 0.3 }) * m::min(1.0, (v_2_10132 * 1.4))));
            }
            if (lf_7555 > 0.03) {
                self.f_rimlight_1040(&k_7548.gq_.get(), (0.85 * lf_7555));
            }
        }
        self.f_eaves_1022(&k_7548, &S_7549);
        if (S_7549.d[13].get() > 0.02) {
            self.f_veil_1030(&k_7548, &S_7549, &Q_7554);
        }
        v_3_10133 = (S_7549.d[14].get() * (1.0 - (k_7548.dw_.get() * 0.75)));;
        if (v_3_10133 > 0.03) {
            let _ = k_7548.G_.r().push(R::new(S10 { _0_: Cell::new(66.0), _1_: Cell::new(47.0), _2_: Cell::new(15.0), _3_: JC::new(Arr::of(vec![255.0, 176.0, 80.0])), _4_: Cell::new((0.5 * v_3_10133)) }));
            let _ = k_7548.G_.r().push(R::new(S10 { _0_: Cell::new(62.0), _1_: Cell::new(55.0), _2_: Cell::new(13.0), _3_: JC::new(Arr::of(vec![255.0, 160.0, 64.0])), _4_: Cell::new((0.22 * v_3_10133)) }));
        }
        i_4_10131 = 0;;
        'l3: while (i_4_10131 < k_7548.G_.r().len()) {
            v_4_10134 = k_7548.G_.r().get(i_4_10131);;
            if (v_4_10134._4_.get() > 0.02) {
                self.f_halo_621_1(v_4_10134._0_.get(), v_4_10134._1_.get(), v_4_10134._2_.get(), &v_4_10134._3_.get(), v_4_10134._4_.get());
            }
            i_4_10131 = i_4_10131 + 1;
        }
        self.f_bits_1031(&k_7548, &S_7549);
        self.f_tufts_989(&k_7548, &S_7549, &Q_7554);
        self.f_fall_1021(&k_7548, &S_7549, fresh_7551);
    }

    fn f___frame_1045(&self, op_7558: f64, t_7559: f64, dt_7560: f64, tod_7561: Sym, wx_7562: Sym, wind_7563: f64, page_7564: Sym, haze_7565: f64, lights_7566: bool, k_7567: f64, tt_7568: f64, p_7569: f64) {
        let mut o_7570: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_1044();
        }
        if (op_7558 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), kh9_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7570 = R::new(S0 { tod_: Cell::new(tod_7561), wx_: Cell::new(wx_7562), wind_: Cell::new(wind_7563), haze_: Cell::new(haze_7565), lights_: Cell::new(lights_7566), future_: Cell::new(wx_7562), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7564) });
        self.g___c_310.t_.set(t_7559);;
        self.g___c_310.dt_.set(dt_7560);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1042(&self.g___c_310, &o_7570);
        self.f_noClip_19();
    }

    fn f_hsh_84_1(&self, n_795: f64) -> f64 {
        let mut n_2_7744: f64 = f64::NAN;
        n_2_7744 = (m::sin(((n_795 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7744 - (i64f(m::floor(n_2_7744)) as f64));
    }

    fn f_anon_944(&self) -> Ta<f32> {
        let mut a_6636: Ta<f32> = <Ta<f32>>::u();
        let mut i_6637: i64 = 0;
        a_6636 = Ta::<f32>::new(4096.0);
        i_6637 = 0;;
        'l1: while (i_6637 < 4096) {
            { let t0 = i_6637; let t1 = self.f_hsh_84_1((((i_6637 as f64) * 3.91) + 77.0)); a_6636.set(t0, t1); };
            i_6637 = i_6637 + 1;
        }
        return a_6636.clone();
    }

    fn f_anon_943(&self) {
        self.g_NV_6473.set(self.f_anon_944());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            943 => { self.f_anon_943(); },
            _ => undef_fn(f_),
        }
    }

    fn f_tf_1001_0(&self, x_7116: f64, y_7117: f64, a_7118: f64, s_7119: f64) -> FnV<dyn Fn(&W, [f64; 8]) -> Arr<f64> + 'static> {
        let mut c_7120: f64 = f64::NAN;
        let mut n_7121: f64 = f64::NAN;
        c_7120 = (m::cos(a_7118) * s_7119);
        n_7121 = (m::sin(a_7118) * s_7119);
        return { let x_7116 = x_7116.clone(); let c_7120 = c_7120.clone(); let n_7121 = n_7121.clone(); let y_7117 = y_7117.clone(); let r_: std::rc::Rc<dyn Fn(&W, [f64; 8]) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: [f64; 8]| -> Arr<f64> { { let mut L_7122: [f64; 8] = a0_;         let mut o_7123: Arr<f64> = <Arr<f64>>::u();
        let mut i_7124: i64 = 0;
        o_7123 = Arr::<f64>::of(vec![]);
        i_7124 = 0;;
        'l1: while (i_7124 < 8) {
            let _ = { let t0 = o_7123.clone(); t0.push(((x_7116 + (vg(&L_7122, i_7124) * c_7120)) - (vg(&L_7122, (i_7124 + 1)) * n_7121))); t0.push(((y_7117 + (vg(&L_7122, i_7124) * n_7121)) + (vg(&L_7122, (i_7124 + 1)) * c_7120))); t0.len() };
            i_7124 = (i_7124 + 2);;
        }
        return o_7123.clone();
 } }); FnV::of(r_) };
    }

    fn f_kq_997(&self, k_7071: &R<S9>, h_7072: &Arr<f64>) -> Arr<f64> {
        let mut q_7073: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9923: Arr<f64> = <Arr<f64>>::u();
        q_7073 = k_7071.kc_.r().get(ckey(&h_7072.clone().slice(f64::NAN, f64::NAN).arr3()));
        if q_7073.clone().some() {
            return q_7073.clone();
        }
        k_7071.wl_.set(k_7071.kw_.get());;
        q_2_9923 = self.f_nq_967(&k_7071, &h_7072);;
        k_7071.wl_.set(0.0);;
        if (k_7071.kt_.get() > 0.01) {
            q_2_9923 = self.f_mix_615(&q_2_9923, &self.f_mix_615(&self.f_C_1(&h_7072), &Arr::of(vec![255.0, 232.0, 160.0]), 0.3), k_7071.kt_.get());;
        }
        return { let t0 = k_7071.kc_.get(); let t1 = h_7072.clone(); let t2 = q_2_9923.clone(); t0.set(ckey(&t1.slice(f64::NAN, f64::NAN).arr3()), t2.clone()); t2 };
    }

    fn f_poly_973(&self, p_6793: &Arr<f64>, q_6794: &Arr<f64>) {
        let mut n_6795: f64 = f64::NAN;
        let mut i_6796: i64 = 0;
        let mut j_6797: f64 = f64::NAN;
        let mut x_6798: i64 = 0;
        let mut y_6799: i64 = 0;
        let mut a_6800: f64 = f64::NAN;
        let mut b_6801: f64 = f64::NAN;
        let mut c_6802: f64 = f64::NAN;
        let mut d_6803: f64 = f64::NAN;
        let mut s_6804: f64 = f64::NAN;
        let mut e_6805: f64 = f64::NAN;
        let mut f_6806: f64 = f64::NAN;
        let mut o_6807: f64 = f64::NAN;
        let mut h_6808: f64 = f64::NAN;
        let mut a_2_9759: i64 = 0;
        let mut b_2_9760: i64 = 0;
        let mut c_2_9761: i64 = 0;
        let mut d_2_9762: i64 = 0;
        let mut i_2_9763: i64 = 0;
        let mut i_3_9764: i64 = 0;
        let mut s_2_9765: i64 = 0;
        let mut j_3_9767: f64 = f64::NAN;
        n_6795 = ((p_6793.len() as f64) / 2.0);
        a_6800 = 99.0;
        b_6801 = -99.0;
        c_6802 = 99.0;
        d_6803 = -99.0;
        i_6796 = 0;;
        'l1: while ((i_6796 as f64) < n_6795) {
            a_6800 = m::min(a_6800, p_6793.get((i_6796 * 2)));;
            b_6801 = m::max(b_6801, p_6793.get((i_6796 * 2)));;
            c_6802 = m::min(c_6802, p_6793.get(((i_6796 * 2) + 1)));;
            d_6803 = m::max(d_6803, p_6793.get(((i_6796 * 2) + 1)));;
            i_6796 = i_6796 + 1;
        }
        a_2_9759 = i64f(m::floor(a_6800));;
        b_2_9760 = i64f(m::ceil(b_6801));;
        c_2_9761 = i64f(m::floor(c_6802));;
        d_2_9762 = i64f(m::ceil(d_6803));;
        s_6804 = 0.0;;
        i_2_9763 = 0;;
        'l2: while ((i_2_9763 as f64) < n_6795) {
            j_6797 = (((i_2_9763 + 1) as f64) % n_6795);;
            s_6804 = (s_6804 + ((p_6793.get((i_2_9763 * 2)) * p_6793.getf(((j_6797 * 2.0) + 1.0))) - (p_6793.getf((j_6797 * 2.0)) * p_6793.get(((i_2_9763 * 2) + 1)))));;
            i_2_9763 = i_2_9763 + 1;
        }
        s_2_9765 = (if (s_6804 < 0.0) { (-1) } else { 1 });;
        y_6799 = c_2_9761;;
        'l3: while (y_6799 <= d_2_9762) {
            x_6798 = a_2_9759;;
            'l4: while (x_6798 <= b_2_9760) {
                o_6807 = 1.0;;
                i_3_9764 = 0;;
                'l5: while (((i_3_9764 as f64) < n_6795) && (o_6807 > 0.0)) {
                    j_3_9767 = (((i_3_9764 + 1) as f64) % n_6795);;
                    e_6805 = (p_6793.getf((j_3_9767 * 2.0)) - p_6793.get((i_3_9764 * 2)));;
                    f_6806 = (p_6793.getf(((j_3_9767 * 2.0) + 1.0)) - p_6793.get(((i_3_9764 * 2) + 1)));;
                    h_6808 = (((((((x_6798 as f64) - p_6793.get((i_3_9764 * 2))) * (-f_6806)) + (((y_6799 as f64) - p_6793.get(((i_3_9764 * 2) + 1))) * e_6805)) * (s_2_9765 as f64)) / m::sqrt((((e_6805 * e_6805) + (f_6806 * f_6806)) + 0.000001))) + 0.5);
                    if (h_6808 < o_6807) {
                        o_6807 = h_6808;;
                    }
                    i_3_9764 = i_3_9764 + 1;
                }
                if (o_6807 > 0.12) {
                    self.f_dot9_969_0(x_6798, y_6799, &q_6794, (if (o_6807 > 0.7) { 1.0 } else { o_6807 }));
                }
                x_6798 = x_6798 + 1;
            }
            y_6799 = y_6799 + 1;
        }
    }

    fn f_lamp9_1003_0(&self, k_7125: &R<S9>, x_7126: f64, y_7127: f64, a_7128: f64, r_7129: i64) {
        let mut l_7130: f64 = f64::NAN;
        l_7130 = (k_7125.klt_.get() * a_7128);
        if (l_7130 < 0.03) {
            return;
        }
        self.f_dot9_969_1(x_7126, y_7127, &k_7125.LQ_.get(), l_7130);
        let _ = k_7125.G_.r().push(R::new(S10 { _0_: Cell::new((i64f(m::round(x_7126)) as f64)), _1_: Cell::new((i64f(m::round(y_7127)) as f64)), _2_: Cell::new(({ let t0 = r_7129; if (t0 != 0) { t0 } else { 6 } } as f64)), _3_: JC::new(Arr::of(vec![255.0, 180.0, 88.0])), _4_: Cell::new((0.5 * l_7130)) }));
    }

    fn f_box9_1009(&self, k_7225: &R<S9>, S_7226: &R<S6>, x_7227: f64, y_7228: f64, a_7229: f64, s_7230: f64, u_7231: f64) {
        let mut f_7232: FnV<dyn Fn(&W, [f64; 8]) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, [f64; 8]) -> Arr<f64> + '_>>::u();
        let mut c_7233: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7234: Arr<f64> = <Arr<f64>>::u();
        let mut w_7235: Arr<f64> = <Arr<f64>>::u();
        let mut p_7236: Arr<f64> = <Arr<f64>>::u();
        let mut st_7237: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9995: i64 = 0;
        let mut f_2_9996: Arr<f64> = <Arr<f64>>::u();
        f_7232 = self.f_tf_1001_0(x_7227, y_7228, (a_7229 + (0.3 * u_7231)), (s_7230 * (0.86 + (0.24 * u_7231))));
        c_7233 = self.f_kq_997(&k_7225, &Arr::of(vec![255.0, 210.0, 60.0]));
        c2_7234 = self.f_kq_997(&k_7225, &Arr::of(vec![232.0, 140.0, 48.0]));
        w_7235 = self.f_kq_997(&k_7225, &Arr::of(vec![255.0, 244.0, 220.0]));
        p_7236 = self.f_kq_997(&k_7225, &Arr::of(vec![216.0, 60.0, 128.0]));
        st_7237 = self.f_kq_997(&k_7225, &Arr::of(vec![168.0, 108.0, 80.0]));
        self.f_poly_973(&(f_7232.f())(self, [(-4.8), -6.0, -4.0, -6.0, -4.0, 6.0, (-4.8), 6.0]), &st_7237);
        self.f_poly_973(&(f_7232.f())(self, [0.4, -5.0, 1.2, -5.0, 1.2, 7.0, 0.4, 7.0]), &st_7237);
        self.f_poly_973(&(f_7232.f())(self, [4.0, -7.0, 4.8, -7.0, 4.8, 5.0, 4.0, 5.0]), &st_7237);
        self.f_poly_973(&(f_7232.f())(self, [-5.0, -6.0, 1.0, -5.0, 1.0, -1.0, -5.0, -2.0]), &c_7233);
        self.f_poly_973(&(f_7232.f())(self, [1.0, -5.0, 5.0, -7.0, 5.0, -3.0, 1.0, -1.0]), &c2_7234);
        self.f_poly_973(&(f_7232.f())(self, [-5.0, 2.0, 1.0, 3.0, 1.0, 7.0, -5.0, 6.0]), &w_7235);
        self.f_poly_973(&(f_7232.f())(self, [1.0, 3.0, 5.0, 1.0, 5.0, 5.0, 1.0, 7.0]), &p_7236);
        if (s_7230 > 0.9) {
            f_2_9996 = (f_7232.f())(self, [-4.0, -4.0, 4.0, -5.0, -4.0, 4.0, 4.0, 3.0]);;
            a_2_9995 = 0;;
            'l1: while (a_2_9995 < 8) {
                self.f_lamp9_1003_0(&k_7225, f_2_9996.get(a_2_9995), f_2_9996.get((a_2_9995 + 1)), u_7231, 6);
                a_2_9995 = (a_2_9995 + 2);;
            }
        }
    }

    fn f_fish9_1010(&self, k_7238: &R<S9>, S_7239: &R<S6>, x_7240: f64, y_7241: f64, a_7242: f64, s_7243: f64, u_7244: f64) {
        let mut x_7240 = x_7240;
        let mut y_7241 = y_7241;
        let mut i_7245: i64 = 0;
        let mut j_7246: f64 = f64::NAN;
        let mut n_7247: i64 = 0;
        let mut L_7248: f64 = f64::NAN;
        let mut b_7249: f64 = f64::NAN;
        let mut o_7250: Arr<f64> = <Arr<f64>>::u();
        let mut t1_7251: Arr<f64> = <Arr<f64>>::u();
        let mut c_7252: Arr<f64> = <Arr<f64>>::u();
        let mut y9_7253: Arr<f64> = <Arr<f64>>::u();
        let mut e_7254: Arr<f64> = <Arr<f64>>::u();
        let mut q_7255: Arr<f64> = <Arr<f64>>::u();
        let mut w_7256: f64 = f64::NAN;
        let mut v_7257: f64 = f64::NAN;
        let mut dx_7258: f64 = f64::NAN;
        let mut dy_7259: f64 = f64::NAN;
        let mut ex_7260: f64 = f64::NAN;
        let mut ey_7261: f64 = f64::NAN;
        let mut a_2_9997: f64 = f64::NAN;
        n_7247 = 36;
        L_7248 = (18.0 * s_7243);
        b_7249 = ((-0.1) + (a_7242 * 0.6));
        o_7250 = self.f_kq_997(&k_7238, &Arr::of(vec![255.0, 140.0, 48.0]));
        t1_7251 = self.f_kq_997(&k_7238, &Arr::of(vec![24.0, 168.0, 176.0]));
        c_7252 = self.f_kq_997(&k_7238, &Arr::of(vec![255.0, 242.0, 216.0]));
        y9_7253 = self.f_kq_997(&k_7238, &Arr::of(vec![255.0, 208.0, 72.0]));
        e_7254 = self.f_kq_997(&k_7238, &Arr::of(vec![32.0, 40.0, 76.0]));
        if (u_7244 < 1.0) {
            b_7249 = self.f_lerp_3_2(0, b_7249, u_7244);;
        }
        x_7240 = (x_7240 + (8.0 * s_7243));;
        i_7245 = 0;;
        'l1: while (i_7245 < n_7247) {
            v_7257 = ((i_7245 as f64) / ((n_7247 - 1) as f64));;
            a_2_9997 = (b_7249 + ((m::sin(((S_7239.d[18].get() * 3.2) - (v_7257 * 4.4))) * (0.1 + (v_7257 * 0.5))) * (0.2 + (0.7 * u_7244))));;
            dx_7258 = (-m::cos(a_2_9997));;
            dy_7259 = (-m::sin(a_2_9997));;
            w_7256 = ((if (v_7257 < 0.12) { (1.8 + (v_7257 * 13.0)) } else { (if (v_7257 < 0.72) { (3.4 - ((v_7257 - 0.12) * 3.8)) } else { (1.1 + ((v_7257 - 0.72) * 11.5)) }) }) * s_7243);;
            j_7246 = (-w_7256);;
            'l2: while (j_7246 <= w_7256) {
                'c2: {
                    if ((v_7257 > 0.86) && (m::abs(j_7246) < (((v_7257 - 0.86) * 14.0) * s_7243))) {
                        break 'c2;
                    }
                    q_7255 = (if ((v_7257 < 0.24) || (v_7257 > 0.74)) { t1_7251.clone() } else { (if (j_7246 > (w_7256 * 0.35)) { c_7252.clone() } else { (if ((i_7245 % 8) < 3) { y9_7253.clone() } else { o_7250.clone() }) }) });;
                    self.f_dot9_969_1((x_7240 - (dy_7259 * j_7246)), (y_7241 - (dx_7258 * j_7246)), &q_7255, f64::NAN);
                }
                j_7246 = (j_7246 + 0.5);;
            }
            if (i_7245 == 5) {
                ex_7260 = x_7240;;
                ey_7261 = (y_7241 - s_7243);;
            }
            if (((i_7245 % 9) == 6) && (s_7243 > 0.9)) {
                self.f_lamp9_1003_0(&k_7238, x_7240, y_7241, u_7244, 5);
            }
            x_7240 = (x_7240 + ((dx_7258 * L_7248) / (n_7247 as f64)));;
            y_7241 = (y_7241 + ((dy_7259 * L_7248) / (n_7247 as f64)));;
            i_7245 = i_7245 + 1;
        }
        if (s_7243 > 0.7) {
            self.f_dot9_969_1(ex_7260, ey_7261, &e_7254, f64::NAN);
        }
    }

    fn f_tf_1001_1(&self, x_7116: f64, y_7117: f64, a_7118: f64, s_7119: f64) -> FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + 'static> {
        let mut c_7120: f64 = f64::NAN;
        let mut n_7121: f64 = f64::NAN;
        c_7120 = (m::cos(a_7118) * s_7119);
        n_7121 = (m::sin(a_7118) * s_7119);
        return { let x_7116 = x_7116.clone(); let c_7120 = c_7120.clone(); let n_7121 = n_7121.clone(); let y_7117 = y_7117.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { { let mut L_7122: Arr<f64> = a0_.clone();         let mut o_7123: Arr<f64> = <Arr<f64>>::u();
        let mut i_7124: i64 = 0;
        o_7123 = Arr::<f64>::of(vec![]);
        i_7124 = 0;;
        'l1: while (i_7124 < L_7122.len()) {
            let _ = { let t0 = o_7123.clone(); t0.push(((x_7116 + (L_7122.get(i_7124) * c_7120)) - (L_7122.get((i_7124 + 1)) * n_7121))); t0.push(((y_7117 + (L_7122.get(i_7124) * n_7121)) + (L_7122.get((i_7124 + 1)) * c_7120))); t0.len() };
            i_7124 = (i_7124 + 2);;
        }
        return o_7123.clone();
 } }); FnV::of(r_) };
    }

    fn f_ray9_1011(&self, k_7262: &R<S9>, S_7263: &R<S6>, x_7264: f64, y_7265: f64, a_7266: f64, s_7267: f64, u_7268: f64) {
        let mut F_7269: FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>>::u();
        let mut v_7270: f64 = f64::NAN;
        let mut c_7271: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7272: Arr<f64> = <Arr<f64>>::u();
        let mut l_7273: Arr<f64> = <Arr<f64>>::u();
        let mut y9_7274: Arr<f64> = <Arr<f64>>::u();
        let mut i_7275: i64 = 0;
        let mut p_7276: Arr<f64> = <Arr<f64>>::u();
        let mut h_7277: f64 = f64::NAN;
        let mut p_2_10004: Arr<f64> = <Arr<f64>>::u();
        let mut p_3_10005: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10006: i64 = 0;
        let mut i_3_10007: i64 = 0;
        F_7269 = self.f_tf_1001_1(x_7264, y_7265, (a_7266 * 0.8), s_7267);
        v_7270 = ((m::sin((S_7263.d[18].get() * 1.7)) * 1.5) * u_7268);
        c_7271 = self.f_kq_997(&k_7262, &Arr::of(vec![44.0, 180.0, 136.0]));
        c2_7272 = self.f_kq_997(&k_7262, &Arr::of(vec![28.0, 124.0, 128.0]));
        l_7273 = self.f_kq_997(&k_7262, &Arr::of(vec![168.0, 240.0, 160.0]));
        y9_7274 = self.f_kq_997(&k_7262, &Arr::of(vec![255.0, 216.0, 80.0]));
        h_7277 = (0.42 + (0.58 * u_7268));
        self.f_poly_973(&(F_7269.f())(self, &(Arr::<f64>::of(vec![7.0, 0.0, 3.0, ((-3.4) * h_7277), -3.0, (((-8.6) + v_7270) * h_7277), (-3.4), (-3.0 * h_7277), -6.0, 0.0]))), &c_7271);
        self.f_poly_973(&(F_7269.f())(self, &(Arr::<f64>::of(vec![7.0, 0.0, 3.0, (3.4 * h_7277), -3.0, ((8.6 + v_7270) * h_7277), (-3.4), (3.0 * h_7277), -6.0, 0.0]))), &c2_7272);
        self.f_poly_973(&(F_7269.f())(self, &(Arr::<f64>::of(vec![6.0, 0.0, 2.0, ((-1.6) * h_7277), -5.0, 0.0, 2.0, (1.4 * h_7277)]))), &l_7273);
        p_7276 = (F_7269.f())(self, &(Arr::<f64>::of(vec![7.6, (-1.6), 7.6, 1.6, 1.0, (-4.0 * h_7277), 1.0, (4.0 * h_7277)])));;
        i_7275 = 0;;
        'l1: while (i_7275 < 8) {
            self.f_dot9_969_1(p_7276.get(i_7275), p_7276.get((i_7275 + 1)), &(if (i_7275 < 4) { c_7271.clone() } else { y9_7274.clone() }), f64::NAN);
            i_7275 = (i_7275 + 2);;
        }
        i_2_10006 = 0;;
        'l2: while ((i_2_10006 as f64) < (13.0 * s_7267)) {
            p_2_10004 = (F_7269.f())(self, &(Arr::<f64>::of(vec![(-6.0 - ((i_2_10006 as f64) / s_7267)), ((m::sin(((S_7263.d[18].get() * 3.0) - ((i_2_10006 as f64) * 0.5))) * (0.3 + ((i_2_10006 as f64) * 0.12))) * u_7268)])));;
            self.f_dot9_969_1(p_2_10004.get(0), p_2_10004.get(1), &(if ((i_2_10006 % 6) < 3) { y9_7274.clone() } else { c2_7272.clone() }), f64::NAN);
            i_2_10006 = i_2_10006 + 1;
        }
        if (s_7267 > 0.9) {
            p_3_10005 = (F_7269.f())(self, &(Arr::<f64>::of(vec![-2.0, (-6.0 * h_7277), -2.0, (6.0 * h_7277), 5.0, 0.0, -4.0, 0.0])));;
            i_3_10007 = 0;;
            'l3: while (i_3_10007 < 8) {
                self.f_lamp9_1003_0(&k_7262, p_3_10005.get(i_3_10007), p_3_10005.get((i_3_10007 + 1)), u_7268, 6);
                i_3_10007 = (i_3_10007 + 2);;
            }
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S9>, a1_: &R<S6>, a2_: f64, a3_: f64, a4_: f64, a5_: f64, a6_: f64) {
        match f_ {
            1009 => { self.f_box9_1009(a0_, a1_, a2_, a3_, a4_, a5_, a6_); },
            1010 => { self.f_fish9_1010(a0_, a1_, a2_, a3_, a4_, a5_, a6_); },
            1011 => { self.f_ray9_1011(a0_, a1_, a2_, a3_, a4_, a5_, a6_); },
            _ => undef_fn(f_),
        }
    }

    fn f_lamp9_1003_1(&self, k_7125: &R<S9>, x_7126: i64, y_7127: i64, a_7128: f64, r_7129: i64) {
        let mut l_7130: f64 = f64::NAN;
        l_7130 = (k_7125.klt_.get() * a_7128);
        if (l_7130 < 0.03) {
            return;
        }
        self.f_dot9_969_0(x_7126, y_7127, &k_7125.LQ_.get(), l_7130);
        let _ = k_7125.G_.r().push(R::new(S10 { _0_: Cell::new((x_7126 as f64)), _1_: Cell::new((y_7127 as f64)), _2_: Cell::new(({ let t0 = r_7129; if (t0 != 0) { t0 } else { 6 } } as f64)), _3_: JC::new(Arr::of(vec![255.0, 180.0, 88.0])), _4_: Cell::new((0.5 * l_7130)) }));
    }

    fn f_dragon_1006(&self, k_7168: &R<S9>, S_7169: &R<S6>, K_7170: &R<S17>) {
        let l_g_X9_6570 = self.g_X9_6570.sl();
        let mut N_7171: i64 = 0;
        let mut i_7172: i64 = 0;
        let mut j_7173: i64 = 0;
        let mut x_7174: f64 = f64::NAN;
        let mut y_7175: f64 = f64::NAN;
        let mut m9_7176: i64 = 0;
        let mut lx_7177: f64 = f64::NAN;
        let mut ly_7178: f64 = f64::NAN;
        let mut u_7179: f64 = f64::NAN;
        let mut H_7180: Ta<f32> = <Ta<f32>>::u();
        let mut f_7181: f64 = f64::NAN;
        let mut p_7182: f64 = f64::NAN;
        let mut x0_7183: f64 = f64::NAN;
        let mut y0_7184: f64 = f64::NAN;
        let mut wv_7185: f64 = f64::NAN;
        let mut w_7186: f64 = f64::NAN;
        let mut q_7187: Arr<f64> = <Arr<f64>>::u();
        let mut st_7188: f64 = f64::NAN;
        let mut ax_7189: f64 = f64::NAN;
        let mut ay_7190: f64 = f64::NAN;
        let mut hx_7191: f64 = f64::NAN;
        let mut hy_7192: f64 = f64::NAN;
        let mut fe_7193: f64 = f64::NAN;
        let mut r_7194: Arr<f64> = <Arr<f64>>::u();
        let mut d_7195: Arr<f64> = <Arr<f64>>::u();
        let mut g_7196: Arr<f64> = <Arr<f64>>::u();
        let mut o_7197: Arr<f64> = <Arr<f64>>::u();
        let mut gr_7198: Arr<f64> = <Arr<f64>>::u();
        let mut am_7199: f64 = f64::NAN;
        let mut fr_7200: f64 = f64::NAN;
        let mut sl_7201: f64 = f64::NAN;
        let mut dr_7202: f64 = f64::NAN;
        let mut i_2_9953: i64 = 0;
        let mut i_3_9954: i64 = 0;
        let mut i_4_9955: i64 = 0;
        let mut p_3_9957: f64 = f64::NAN;
        let mut j_2_9958: i64 = 0;
        let mut j_3_9959: i64 = 0;
        let mut j_4_9960: i64 = 0;
        let mut j_6_9962: i64 = 0;
        let mut j_7_9963: i64 = 0;
        let mut f_2_9964: f64 = f64::NAN;
        let mut f_3_9965: f64 = f64::NAN;
        let mut ax_2_9970: f64 = f64::NAN;
        let mut ay_2_9972: f64 = f64::NAN;
        let mut x_3_9978: i64 = 0;
        let mut y_3_9980: i64 = 0;
        let mut q_3_9983: Sym = Sym(0);
        N_7171 = 44;
        lx_7177 = 0.5;
        ly_7178 = 0.5;
        u_7179 = K_7170.u_.get();
        H_7180 = S_7169.hs_.get();
        st_7188 = S_7169.w_.r().get(11);
        r_7194 = self.f_kq_997(&k_7168, &Arr::of(vec![240.0, 60.0, 60.0]));
        d_7195 = self.f_kq_997(&k_7168, &Arr::of(vec![180.0, 40.0, 80.0]));
        g_7196 = self.f_kq_997(&k_7168, &Arr::of(vec![255.0, 208.0, 64.0]));
        o_7197 = self.f_kq_997(&k_7168, &Arr::of(vec![255.0, 132.0, 48.0]));
        gr_7198 = self.f_kq_997(&k_7168, &Arr::of(vec![40.0, 184.0, 136.0]));
        am_7199 = (1.5 + (0.9 * (1.0 - m::min(1.0, S_7169.d[8].get()))));
        fr_7200 = (S_7169.d[18].get() * 3.1);
        sl_7201 = (0.92 + (S_7169.d[8].get() * 0.1));
        dr_7202 = ((((S_7169.w_.r().get(5) * 0.34) + (S_7169.w_.r().get(9) * 0.1)) + (S_7169.w_.r().get(3) * 0.12)) * u_7179);
        i_7172 = N_7171;;
        'l1: while (i_7172 >= 0) {
            p_7182 = (((i_7172 as f64) * 0.9) + S_7169.d[37].get());;
            j_7173 = (i32f(p_7182) | i32i(0));;
            f_7181 = (p_7182 - (j_7173 as f64));;
            j_2_9958 = (i32f(((S_7169.d[36].get() - (j_7173 as f64)) + 256.0)) & i32i(127));;
            x0_7183 = H_7180.get((j_2_9958 * 2));;
            y0_7184 = H_7180.get(((j_2_9958 * 2) + 1));;
            j_3_9959 = (i32i((j_2_9958 + 127)) & i32i(127));;
            x0_7183 = (x0_7183 + ((H_7180.get((j_3_9959 * 2)) - x0_7183) * f_7181));;
            y0_7184 = (y0_7184 + ((H_7180.get(((j_3_9959 * 2) + 1)) - y0_7184) * f_7181));;
            wv_7185 = (((m::sin((fr_7200 - ((i_7172 as f64) * 0.27))) * am_7199) * m::min(1.0, ((i_7172 as f64) / 9.0))) + ((m::sin(((fr_7200 * 0.43) - ((i_7172 as f64) * 0.12))) * 1.3) * ((i_7172 as f64) / (N_7171 as f64))));;
            ax_7189 = (x0_7183 - ((i_7172 as f64) * sl_7201));;
            ay_7190 = (((y0_7184 + 1.0) + wv_7185) + (dr_7202 * (i_7172 as f64)));;
            hx_7191 = (53.0 + (7.4 * m::sin((((i_7172 as f64) * 0.42) + 1.1))));;
            hy_7192 = (52.4 - ((i_7172 as f64) * 0.075));;
            if ((i_7172 > 26) && (st_7188 > 0.01)) {
                f_2_9964 = (((i_7172 - 26) as f64) / 20.0);;
                hx_7191 = (hx_7191 + (((46.0 - (f_2_9964 * 21.0)) - hx_7191) * st_7188));;
                hy_7192 = (hy_7192 + ((((49.5 - (f_2_9964 * 3.0)) + ((m::sin(((S_7169.d[18].get() * 4.0) - ((i_7172 as f64) * 0.5))) * 1.7) * f_2_9964)) - hy_7192) * st_7188));;
            }
            fe_7193 = self.f_smooth01_150_1(((K_7170.u_.get() * 1.5) - (((i_7172 as f64) / (N_7171 as f64)) * 0.5)), 0, 1);;
            x_7174 = (hx_7191 + ((ax_7189 - hx_7191) * fe_7193));;
            y_7175 = (hy_7192 + ((ay_7190 - hy_7192) * fe_7193));;
            w_7186 = (if (i_7172 < 40) { (2.1 - ((i_7172 as f64) * 0.034)) } else { (0.9 + (((i_7172 - 40) as f64) * 0.24)) });;
            q_7187 = (if (i_7172 > 39) { (if (i_7172 > 43) { g_7196.clone() } else { gr_7198.clone() }) } else { (if ((i32i((i32f(((i_7172 as f64) / 5.0)) | i32i(0))) & i32i(1)) != 0) { o_7197.clone() } else { r_7194.clone() }) });;
            l_g_X9_6570.set((i_7172 * 2), x_7174);;
            l_g_X9_6570.set(((i_7172 * 2) + 1), y_7175);;
            m9_7176 = (if (i_7172 == N_7171) { 1 } else { { let t0 = 12.min(i64f(m::ceil(m::max(m::abs((x_7174 - lx_7177)), m::abs((y_7175 - ly_7178)))))); if (t0 != 0) { t0 } else { 1 } } });;
            j_4_9960 = 0;;
            'l2: while (j_4_9960 < m9_7176) {
                ax_2_9970 = (x_7174 + (((lx_7177 - x_7174) * (j_4_9960 as f64)) / (m9_7176 as f64)));;
                ay_2_9972 = (y_7175 + (((ly_7178 - y_7175) * (j_4_9960 as f64)) / (m9_7176 as f64)));;
                f_3_9965 = (-w_7186);;
                'l3: while (f_3_9965 <= w_7186) {
                    self.f_dot9_969_1(ax_2_9970, (ay_2_9972 + f_3_9965), &(if ((f_3_9965 > (w_7186 * 0.3)) && (i_7172 < 40)) { d_7195.clone() } else { q_7187.clone() }), f64::NAN);
                    f_3_9965 = (f_3_9965 + 0.5);;
                }
                j_4_9960 = j_4_9960 + 1;
            }
            lx_7177 = x_7174;;
            ly_7178 = y_7175;;
            if ((((i_7172 % 5) == 2) && (i_7172 < 38)) && (fe_7193 > 0.5)) {
                self.f_dot9_969_1(x_7174, ((y_7175 - w_7186) - 0.6), &g_7196, f64::NAN);
            }
            i_7172 = i_7172 - 1;
        }
        x_3_9978 = i64f(m::round(self.f_lerp_3_2(59, K_7170.x_.get(), self.f_smooth01_150_3(u_7179, 0, 0.6))));;
        y_3_9980 = (i64f(m::round(self.f_lerp_3_2(47, K_7170.y_.get(), u_7179))) - 3);;
        j_6_9962 = 0;;
        'l4: while (j_6_9962 < 8) {
            i_2_9953 = 0;;
            'l5: while (i_2_9953 < 10) {
                q_3_9983 = self.st.char_at(self.g_HD_6567.get(j_6_9962), (i_2_9953 as f64));;
                if (q_3_9983 != Sym(48)) {
                    self.f_dot9_969_0(((x_3_9978 - 1) + i_2_9953), (y_3_9980 + j_6_9962), &self.f_kq_997(&k_7168, &self.g_HDC_6568.dg(q_3_9983)), f64::NAN);
                }
                i_2_9953 = i_2_9953 + 1;
            }
            j_6_9962 = j_6_9962 + 1;
        }
        K_7170.tx_.set(((x_3_9978 + 4) as f64));;
        K_7170.ty_.set(((y_3_9980 + 8) as f64));;
        i_3_9954 = 4;;
        'l6: while (i_3_9954 < 44) {
            self.f_lamp9_1003_0(&k_7168, l_g_X9_6570.get((i_3_9954 * 2)), l_g_X9_6570.get(((i_3_9954 * 2) + 1)), u_7179, 5);
            i_3_9954 = (i_3_9954 + 8);;
        }
        self.f_lamp9_1003_1(&k_7168, (x_3_9978 + 4), (y_3_9980 + 2), u_7179, 6);
        if (((S_7169.w_.r().get(5) + S_7169.w_.r().get(8)) > 0.3) && (u_7179 > 0.5)) {
            i_4_9955 = 0;;
            'l7: while (i_4_9955 < 5) {
                p_3_9957 = (((k_7168.t_.get() * 0.9) + ((i_4_9955 as f64) * 0.37)) % 1.0);;
                j_7_9963 = (44 - (i_4_9955 * 9));;
                self.f_dot9_969_1((l_g_X9_6570.get((j_7_9963 * 2)) - (p_3_9957 * 1.5)), ((l_g_X9_6570.get(((j_7_9963 * 2) + 1)) + 2.0) + ((p_3_9957 * p_3_9957) * 12.0)), &k_7168.r1_.get(), (0.9 * (1.0 - p_3_9957)));
                i_4_9955 = i_4_9955 + 1;
            }
        }
    }

    fn f_lerpq_1004(&self, a_7131: i64, l_7132: [f64; 8], n_7133: [f64; 8], i_7134: f64) -> f64 {
        let mut o_7135: i64 = 0;
        let mut j_7136: i64 = 0;
        let mut o_2_9938: f64 = f64::NAN;
        o_7135 = 0;
        j_7136 = 0;;
        'l1: while (j_7136 < (8 - 1)) {
            if (i_7134 <= vg(&n_7133, (j_7136 + 1))) {
                o_2_9938 = (vg(&l_7132, j_7136) + (((vg(&l_7132, (j_7136 + 1)) - vg(&l_7132, j_7136)) * (i_7134 - vg(&n_7133, j_7136))) / (vg(&n_7133, (j_7136 + 1)) - vg(&n_7133, j_7136))));;
                return o_2_9938;
            }
            j_7136 = j_7136 + 1;
        }
        return vg(&l_7132, (8 - 1));
    }

    fn f_tf_1001_2(&self, x_7116: i64, y_7117: f64, a_7118: f64, s_7119: f64) -> FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + 'static> {
        let mut c_7120: f64 = f64::NAN;
        let mut n_7121: f64 = f64::NAN;
        c_7120 = (m::cos(a_7118) * s_7119);
        n_7121 = (m::sin(a_7118) * s_7119);
        return { let x_7116 = x_7116.clone(); let c_7120 = c_7120.clone(); let n_7121 = n_7121.clone(); let y_7117 = y_7117.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { { let mut L_7122: Arr<f64> = a0_.clone();         let mut o_7123: Arr<f64> = <Arr<f64>>::u();
        let mut i_7124: i64 = 0;
        o_7123 = Arr::<f64>::of(vec![]);
        i_7124 = 0;;
        'l1: while (i_7124 < L_7122.len()) {
            let _ = { let t0 = o_7123.clone(); t0.push((((x_7116 as f64) + (L_7122.get(i_7124) * c_7120)) - (L_7122.get((i_7124 + 1)) * n_7121))); t0.push(((y_7117 + (L_7122.get(i_7124) * n_7121)) + (L_7122.get((i_7124 + 1)) * c_7120))); t0.len() };
            i_7124 = (i_7124 + 2);;
        }
        return o_7123.clone();
 } }); FnV::of(r_) };
    }

    fn f_tf_1001_3(&self, x_7116: i64, y_7117: f64, a_7118: i64, s_7119: f64) -> FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + 'static> {
        let mut c_7120: f64 = f64::NAN;
        let mut n_7121: f64 = f64::NAN;
        c_7120 = (m::cos((a_7118 as f64)) * s_7119);
        n_7121 = (m::sin((a_7118 as f64)) * s_7119);
        return { let x_7116 = x_7116.clone(); let c_7120 = c_7120.clone(); let n_7121 = n_7121.clone(); let y_7117 = y_7117.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { { let mut L_7122: Arr<f64> = a0_.clone();         let mut o_7123: Arr<f64> = <Arr<f64>>::u();
        let mut i_7124: i64 = 0;
        o_7123 = Arr::<f64>::of(vec![]);
        i_7124 = 0;;
        'l1: while (i_7124 < L_7122.len()) {
            let _ = { let t0 = o_7123.clone(); t0.push((((x_7116 as f64) + (L_7122.get(i_7124) * c_7120)) - (L_7122.get((i_7124 + 1)) * n_7121))); t0.push(((y_7117 + (L_7122.get(i_7124) * n_7121)) + (L_7122.get((i_7124 + 1)) * c_7120))); t0.len() };
            i_7124 = (i_7124 + 2);;
        }
        return o_7123.clone();
 } }); FnV::of(r_) };
    }

    fn f_string9_1000_2(&self, k_7103: &R<S9>, x0_7104: i64, y0_7105: f64, x1_7106: i64, y1_7107: f64, sg_7108: i64, a_7109: f64) {
        let mut n_7110: i64 = 0;
        let mut i_7111: i64 = 0;
        let mut f_7112: f64 = f64::NAN;
        let mut x_7113: f64 = f64::NAN;
        let mut y_7114: f64 = f64::NAN;
        let mut q_7115: Arr<f64> = <Arr<f64>>::u();
        n_7110 = { let t0 = i64f(m::ceil(m::max(((x1_7106 - x0_7104).abs() as f64), m::abs((y1_7107 - y0_7105))))); if (t0 != 0) { t0 } else { 1 } };
        q_7115 = k_7103.str_.get();
        i_7111 = 0;;
        'l1: while (i_7111 <= n_7110) {
            f_7112 = ((i_7111 as f64) / (n_7110 as f64));;
            x_7113 = ((x0_7104 as f64) + (((x1_7106 - x0_7104) as f64) * f_7112));;
            y_7114 = ((y0_7105 + ((y1_7107 - y0_7105) * f_7112)) + (((4.0 * f_7112) * (1.0 - f_7112)) * (sg_7108 as f64)));;
            if ((x_7113 > 77.0) && (y_7114 > (self.f_hill_948_1(x_7113) + 6.0))) {
                y_7114 = (self.f_hill_948_1(x_7113) + 6.0);;
            }
            self.f_dot9_969_1(x_7113, y_7114, &q_7115, { let t1 = a_7109; if tr(t1) { t1 } else { 0.8 } });
            i_7111 = i_7111 + 1;
        }
    }

    fn f_whale_1005(&self, k_7137: &R<S9>, S_7138: &R<S6>, K_7139: &R<S17>) {
        let l_g_LX9_6565 = self.g_LX9_6565.sl();
        let mut N_7140: i64 = 0;
        let mut i_7141: i64 = 0;
        let mut y_7142: i64 = 0;
        let mut u_7143: f64 = f64::NAN;
        let mut x_7144: i64 = 0;
        let mut cy_7145: f64 = f64::NAN;
        let mut inf_7146: f64 = f64::NAN;
        let mut h_7147: f64 = f64::NAN;
        let mut X_7148: i64 = 0;
        let mut tp_7149: f64 = f64::NAN;
        let mut bt_7150: f64 = f64::NAN;
        let mut c0_7151: i64 = 0;
        let mut c1_7152: i64 = 0;
        let mut f_7153: f64 = f64::NAN;
        let mut q_7154: Arr<f64> = <Arr<f64>>::u();
        let mut a_7155: Arr<f64> = <Arr<f64>>::u();
        let mut b_7156: Arr<f64> = <Arr<f64>>::u();
        let mut d_7157: Arr<f64> = <Arr<f64>>::u();
        let mut w_7158: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7159: Arr<f64> = <Arr<f64>>::u();
        let mut e_7160: Arr<f64> = <Arr<f64>>::u();
        let mut y9_7161: Arr<f64> = <Arr<f64>>::u();
        let mut y8_7162: Arr<f64> = <Arr<f64>>::u();
        let mut t_7163: f64 = f64::NAN;
        let mut tx_7164: i64 = 0;
        let mut ty_7165: f64 = f64::NAN;
        let mut wv_7166: f64 = f64::NAN;
        let mut F_7167: FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>>::u();
        let mut i_2_9939: i64 = 0;
        let mut cy_3_9943: f64 = f64::NAN;
        let mut y_3_9949: i64 = 0;
        let mut F_2_9952: FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>>::u();
        N_7140 = 29;
        inf_7146 = self.f_smooth01_150_2(K_7139.u_.get(), 0.03, 0.42);
        h_7147 = (0.3 + (0.7 * inf_7146));
        X_7148 = (i64f(m::round(K_7139.x_.get())) + 14);
        a_7155 = self.f_kq_997(&k_7137, &Arr::of(vec![90.0, 76.0, 208.0]));
        b_7156 = self.f_kq_997(&k_7137, &Arr::of(vec![132.0, 120.0, 240.0]));
        d_7157 = self.f_kq_997(&k_7137, &Arr::of(vec![64.0, 56.0, 164.0]));
        w_7158 = self.f_kq_997(&k_7137, &Arr::of(vec![255.0, 244.0, 224.0]));
        w2_7159 = self.f_kq_997(&k_7137, &Arr::of(vec![216.0, 196.0, 220.0]));
        e_7160 = self.f_kq_997(&k_7137, &Arr::of(vec![32.0, 28.0, 68.0]));
        y9_7161 = self.f_kq_997(&k_7137, &Arr::of(vec![255.0, 184.0, 56.0]));
        y8_7162 = self.f_kq_997(&k_7137, &Arr::of(vec![240.0, 128.0, 56.0]));
        t_7163 = S_7138.d[18].get();
        i_7141 = N_7140;;
        'l1: while (i_7141 >= 0) {
            u_7143 = ((i_7141 as f64) / (N_7140 as f64));;
            x_7144 = (X_7148 - i_7141);;
            cy_7145 = ((K_7139.y_.get() + ((1.0 - inf_7146) * 2.0)) + (inf_7146 * ((((((-5.4) * u_7143) * u_7143) * u_7143) + (((m::sin(((t_7163 * 1.5) - (u_7143 * 3.0))) * u_7143) * u_7143) * 2.6)) + (((u_7143 - 0.35) * K_7139.a_.get()) * 6.0))));;
            tp_7149 = (self.f_lerpq_1004(0, self.g_WTP_6563, self.g_WS_6562, u_7143) * h_7147);;
            bt_7150 = (self.f_lerpq_1004(0, self.g_WBT_6564, self.g_WS_6562, u_7143) * h_7147);;
            c0_7151 = i64f(m::round((cy_7145 - tp_7149)));;
            c1_7152 = i64f(m::round((cy_7145 + bt_7150)));;
            if (i_7141 == N_7140) {
                tx_7164 = x_7144;;
                ty_7165 = cy_7145;;
            }
            y_7142 = c0_7151;;
            'l2: while (y_7142 <= c1_7152) {
                f_7153 = (((y_7142 as f64) - cy_7145) / (if ((y_7142 as f64) > cy_7145) { bt_7150 } else { tp_7149 }));;
                q_7154 = (if (f_7153 < (-0.55)) { b_7156.clone() } else { (if (f_7153 < 0.28) { a_7155.clone() } else { (if (u_7143 < 0.66) { (if ((i32i((c1_7152 - y_7142)) & i32i(1)) != 0) { w2_7159.clone() } else { w_7158.clone() }) } else { d_7157.clone() }) }) });;
                if (((i_7141 % 8) == 7) && (f_7153 < 0.28)) {
                    q_7154 = (if (f_7153 < (-0.55)) { a_7155.clone() } else { d_7157.clone() });;
                }
                self.f_dot9_969_0(x_7144, y_7142, &q_7154, f64::NAN);
                y_7142 = y_7142 + 1;
            }
            if ((i_7141 % 7) == 3) {
                l_g_LX9_6565.seti((i32f(((i_7141 as f64) / 7.0)) | i32i(0)), x_7144);;
                l_g_LX9_6565.seti((5 + (i32f(((i_7141 as f64) / 7.0)) | i32i(0))), i64f(m::round((cy_7145 - (tp_7149 * 0.45)))));;
            }
            i_7141 = i_7141 - 1;
        }
        F_7167 = self.f_tf_1001_2((tx_7164 + 1), ty_7165, (0.1 - ((m::sin(((t_7163 * 1.5) - 3.0)) * 0.18) * inf_7146)), (0.5 + (0.5 * inf_7146)));;
        self.f_poly_973(&(F_7167.f())(self, &(Arr::<f64>::of(vec![1.0, -1.0, -3.0, -2.0, -8.0, -7.0, (-6.4), -1.0, -2.0, 1.0]))), &b_7156);
        self.f_poly_973(&(F_7167.f())(self, &(Arr::<f64>::of(vec![1.0, 0.0, -3.0, 0.0, -8.0, 3.4, -4.0, 2.8, 0.0, 1.0]))), &d_7157);
        cy_3_9943 = (K_7139.y_.get() + ((1.0 - inf_7146) * 2.0));;
        if (inf_7146 > 0.4) {
            y_3_9949 = i64f(m::round((cy_3_9943 + ((((6.0 / (N_7140 as f64)) - 0.35) * K_7139.a_.get()) * 6.0))));;
            self.f_dot9_969_0((X_7148 - 6), y_3_9949, &e_7160, f64::NAN);
            self.f_dot9_969_0((X_7148 - 6), (y_3_9949 - 1), &w_7158, f64::NAN);
            self.f_dot9_969_0((X_7148 - 7), y_3_9949, &e_7160, f64::NAN);
        }
        wv_7166 = ((m::sin((t_7163 * 1.3)) * 1.8) * inf_7146);;
        F_2_9952 = self.f_tf_1001_3((X_7148 - 11), (cy_3_9943 + (2.0 * h_7147)), 0, (0.4 + (0.6 * inf_7146)));;
        self.f_poly_973(&(F_2_9952.f())(self, &(Arr::<f64>::of(vec![0.0, -1.0, -4.0, 0.0, (-9.5), (3.4 + (wv_7166 * 0.7)), (-3.6), (3.4 + (wv_7166 * 0.3))]))), &y9_7161);
        self.f_poly_973(&(F_2_9952.f())(self, &(Arr::<f64>::of(vec![(-3.6), (3.4 + (wv_7166 * 0.3)), (-9.5), (3.4 + (wv_7166 * 0.7)), -5.0, (1.8 + (wv_7166 * 0.3))]))), &y8_7162);
        if (inf_7146 > 0.6) {
            self.f_string9_1000_2(&k_7137, (X_7148 - 3), (cy_3_9943 + 4.0), (X_7148 - 1), (cy_3_9943 + 11.0), 0, 0.7);
            self.f_string9_1000_2(&k_7137, (X_7148 - 8), (cy_3_9943 + 5.0), (X_7148 - 1), (cy_3_9943 + 11.0), 0, 0.7);
        }
        i_2_9939 = 0;;
        'l3: while (i_2_9939 < 4) {
            self.f_lamp9_1003_0(&k_7137, l_g_LX9_6565.get(i_2_9939), l_g_LX9_6565.get((5 + i_2_9939)), inf_7146, 5);
            i_2_9939 = i_2_9939 + 1;
        }
        K_7139.tx_.set(((X_7148 - 1) as f64));;
        K_7139.ty_.set((cy_3_9943 + (11.0 * inf_7146)));;
    }

    fn f_tf_1001_4(&self, x_7116: f64, y_7117: f64, a_7118: f64, s_7119: i64) -> FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + 'static> {
        let mut c_7120: f64 = f64::NAN;
        let mut n_7121: f64 = f64::NAN;
        c_7120 = (m::cos(a_7118) * (s_7119 as f64));
        n_7121 = (m::sin(a_7118) * (s_7119 as f64));
        return { let x_7116 = x_7116.clone(); let c_7120 = c_7120.clone(); let n_7121 = n_7121.clone(); let y_7117 = y_7117.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { { let mut L_7122: Arr<f64> = a0_.clone();         let mut o_7123: Arr<f64> = <Arr<f64>>::u();
        let mut i_7124: i64 = 0;
        o_7123 = Arr::<f64>::of(vec![]);
        i_7124 = 0;;
        'l1: while (i_7124 < L_7122.len()) {
            let _ = { let t0 = o_7123.clone(); t0.push(((x_7116 + (L_7122.get(i_7124) * c_7120)) - (L_7122.get((i_7124 + 1)) * n_7121))); t0.push(((y_7117 + (L_7122.get(i_7124) * n_7121)) + (L_7122.get((i_7124 + 1)) * c_7120))); t0.len() };
            i_7124 = (i_7124 + 2);;
        }
        return o_7123.clone();
 } }); FnV::of(r_) };
    }

    fn f_train_1008(&self, k_7208: &R<S9>, S_7209: &R<S6>, K_7210: &R<S17>) {
        let l_g_TP_6574 = self.g_TP_6574.sl();
        let mut j_7211: i64 = 0;
        let mut f_7212: f64 = f64::NAN;
        let mut x_7213: i64 = 0;
        let mut F_7215: FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>>::u();
        let mut u_7216: f64 = f64::NAN;
        let mut T_7217: [f64; 4] = <[f64; 4]>::u();
        let mut px9_7218: f64 = f64::NAN;
        let mut py9_7219: f64 = f64::NAN;
        let mut bx_7220: f64 = f64::NAN;
        let mut by_7221: f64 = f64::NAN;
        let mut w_7222: f64 = f64::NAN;
        let mut s_7223: f64 = f64::NAN;
        let mut ice_7224: f64 = f64::NAN;
        let mut j_2_9986: i64 = 0;
        let mut bx_3_9989: f64 = f64::NAN;
        let mut by_3_9991: f64 = f64::NAN;
        let mut F_2_9992: Arr<f64> = <Arr<f64>>::u();
        u_7216 = K_7210.u_.get();
        T_7217 = self.g_TIE_6551.d[3].get();
        px9_7218 = T_7217[0];
        py9_7219 = T_7217[1];
        w_7222 = m::max(0.04, (1.0 - S_7209.d[8].get()));
        s_7223 = k_7208.t_.get();
        ice_7224 = S_7209.w_.r().get(8);
        if (u_7216 > 0.05) {
            self.f_dot9_969_1(px9_7218, py9_7219, &k_7208.str_.get(), f64::NAN);
        }
        j_7211 = 0;;
        'l1: while (j_7211 < 4) {
            f_7212 = vg(&self.g_DP_6573, j_7211);;
            bx_7220 = ((T_7217[0] + ((K_7210.x_.get() - T_7217[0]) * f_7212)) - 0.0);;
            by_7221 = (T_7217[1] + ((K_7210.y_.get() - T_7217[1]) * f_7212));;
            bx_7220 = (bx_7220 - (((4.0 * f_7212) * (1.0 - f_7212)) * (3.0 - (w_7222 * 5.0))));;
            by_7221 = (by_7221 + ((((4.0 * f_7212) * (1.0 - f_7212)) * (1.0 + (w_7222 * 2.4))) + (m::sin(((S_7209.d[18].get() * 1.5) - (f_7212 * 5.0))) * 0.8)));;
            if (u_7216 < 1.0) {
                bx_7220 = self.f_lerp_3_1((61.0 + ((j_7211 as f64) * 1.6)), bx_7220, u_7216);;
                by_7221 = (self.f_lerp_3_1((50.5 - ((j_7211 as f64) * 1.1)), by_7221, u_7216) + ((if (j_7211 == 0) { 0 } else { 0 }) as f64));;
            }
            if (u_7216 > 0.12) {
                self.f_string9_1000_0(&k_7208, px9_7218, py9_7219, bx_7220, by_7221, (w_7222 * 1.2), 0.85);
            }
            px9_7218 = bx_7220;;
            py9_7219 = by_7221;;
            l_g_TP_6574.set((j_7211 * 2), bx_7220);;
            l_g_TP_6574.set(((j_7211 * 2) + 1), by_7221);;
            j_7211 = j_7211 + 1;
        }
        j_2_9986 = 0;;
        'l2: while (j_2_9986 < 4) {
            bx_3_9989 = l_g_TP_6574.get((j_2_9986 * 2));;
            by_3_9991 = l_g_TP_6574.get(((j_2_9986 * 2) + 1));;
            F_7215 = self.f_tf_1001_4(bx_3_9989, by_3_9991, (((0.32 * u_7216) + ((m::sin(((S_7209.d[18].get() * 1.1) - (j_2_9986 as f64))) * 0.14) * u_7216)) + ((1.0 - u_7216) * 1.5)), 1);;
            self.f_poly_973(&(F_7215.f())(self, &(Arr::<f64>::of(vec![0.0, -5.0, 0.0, 5.4, (-3.8), (-0.8)]))), &self.f_kq_997(&k_7208, &self.g_DC_6572.at(j_2_9986).get(0)));
            self.f_poly_973(&(F_7215.f())(self, &(Arr::<f64>::of(vec![0.0, -5.0, 3.8, (-0.8), 0.0, 5.4]))), &self.f_kq_997(&k_7208, &self.g_DC_6572.at(j_2_9986).get(1)));
            if (u_7216 > 0.3) {
                F_2_9992 = (F_7215.f())(self, &(Arr::<f64>::of(vec![0.0, 5.4])));;
                x_7213 = 1;;
                'l3: while (x_7213 < 6) {
                    self.f_dot9_969_1((F_2_9992.get(0) - ((x_7213 as f64) * 0.9)), ((F_2_9992.get(1) + 0.5) + (m::sin((((S_7209.d[18].get() * 4.0) - (x_7213 as f64)) + (j_2_9986 as f64))) * 0.9)), &self.f_kq_997(&k_7208, &self.g_DC_6572.at((i32i((j_2_9986 + 1)) & i32i(3))).get(0)), f64::NAN);
                    x_7213 = x_7213 + 1;
                }
                if (ice_7224 > 0.3) {
                    self.f_dot9_969_1((bx_3_9989 - 3.0), (by_3_9991 + 3.0), &k_7208.wt_.get(), f64::NAN);
                    self.f_dot9_969_1((bx_3_9989 - 3.0), (by_3_9991 + 4.0), &k_7208.wt_.get(), ice_7224);
                    self.f_dot9_969_1((bx_3_9989 + 3.0), (by_3_9991 + 2.0), &k_7208.wt_.get(), ice_7224);
                }
            }
            self.f_lamp9_1003_0(&k_7208, bx_3_9989, by_3_9991, u_7216, 6);
            j_2_9986 = j_2_9986 + 1;
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S9>, a1_: &R<S6>, a2_: &R<S17>) {
        match f_ {
            1006 => { self.f_dragon_1006(a0_, a1_, a2_); },
            1005 => { self.f_whale_1005(a0_, a1_, a2_); },
            1008 => { self.f_train_1008(a0_, a1_, a2_); },
            _ => undef_fn(f_),
        }
    }
}
