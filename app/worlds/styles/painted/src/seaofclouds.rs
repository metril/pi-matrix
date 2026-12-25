// Converted from the JS world "seaofclouds" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("seaofclouds.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("geese", 520.0, 18.0).night().ok(|q| !q.storm),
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
    b_: JC<Arr<[f64; 3]>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r), b_: Ld::ld(r) } } }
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
    soc9_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), soc9_: Ld::ld(r) } } }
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
    /// on ct el car cv cd cw cy slt slab slq stn fg lamp loft ro9 ft px lt lnx li lx ly lfl lsea lsky wet bt bw fr live ro wn gap glo cov isl ca9 lv dr dd tide spr hl fal ic wet9 drp smk
    d: [Cell<f64>; 49],
    x: Extra<f64>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    I_: JC<Ta<f64>>,
    dp_: JC<Arr<R<S20>>>,
    sp_: JC<Arr<Arr<f64>>>,
    cx_: JC<Ta<f64>>,
    sx_: JC<Ta<f64>>,
    ix_: JC<Ta<f64>>,
    RI_: JC<Ta<f32>>,
    kb_: JC<Ta<f32>>,
    kc_: JC<Ta<f32>>,
    kf_: JC<Ta<f32>>,
    sfr_: JC<R<S21>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), v_: Ld::ld(r), I_: Ld::ld(r), dp_: Ld::ld(r), sp_: Ld::ld(r), cx_: Ld::ld(r), sx_: Ld::ld(r), ix_: Ld::ld(r), RI_: Ld::ld(r), kb_: Ld::ld(r), kc_: Ld::ld(r), kf_: Ld::ld(r), sfr_: Ld::ld(r) } } }
static K_S8: [Sym; 49] = [Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(174), Sym(168), Sym(175), Sym(183), Sym(166), Sym(176), Sym(173), Sym(172), Sym(177), Sym(178), Sym(182), Sym(180), Sym(179), Sym(181), Sym(169), Sym(167), Sym(171), Sym(170)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 184 => Some(0), 185 => Some(1), 186 => Some(2), 187 => Some(3), 188 => Some(4), 189 => Some(5), 190 => Some(6), 191 => Some(7), 192 => Some(8), 193 => Some(9), 194 => Some(10), 195 => Some(11), 196 => Some(12), 197 => Some(13), 198 => Some(14), 199 => Some(15), 200 => Some(16), 201 => Some(17), 202 => Some(18), 203 => Some(19), 204 => Some(20), 205 => Some(21), 206 => Some(22), 207 => Some(23), 208 => Some(24), 209 => Some(25), 210 => Some(26), 211 => Some(27), 212 => Some(28), 213 => Some(29), 214 => Some(30), 174 => Some(31), 168 => Some(32), 175 => Some(33), 183 => Some(34), 166 => Some(35), 176 => Some(36), 173 => Some(37), 172 => Some(38), 177 => Some(39), 178 => Some(40), 182 => Some(41), 180 => Some(42), 179 => Some(43), 181 => Some(44), 169 => Some(45), 167 => Some(46), 171 => Some(47), 170 => Some(48), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S27>>,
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
    gapv_: Cell<f64>,
    glo_: Cell<f64>,
    sl_: Cell<f64>,
    clr_: Cell<f64>,
    shade_: Cell<f64>,
    sun_: Cell<f64>,
    moon_: Cell<f64>,
    path9_: Cell<f64>,
    pathN_: Cell<f64>,
    back_: Cell<f64>,
    tc_: JC<NMap<Arr<f64>>>,
    wl_: Cell<f64>,
    G_: JC<Arr<R<S13>>>,
    M_: JC<Arr<f64>>,
    A_: JC<Arr<f64>>,
    RT_: Cell<f64>,
    hz9_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
    sc2_: JC<Arr<f64>>,
    shq_: JC<Arr<f64>>,
    st1_: JC<Arr<f64>>,
    st2_: JC<Arr<f64>>,
    st3_: JC<Arr<f64>>,
    str_: JC<Arr<f64>>,
    gq_: JC<Arr<f64>>,
    r1_: JC<Arr<f64>>,
    r2_: JC<Arr<f64>>,
    RG_: JC<Ta<f32>>,
    sg1_: JC<Arr<f64>>,
    sg2_: JC<Arr<f64>>,
    sg3_: JC<Arr<f64>>,
    sg4_: JC<Arr<f64>>,
    RK_: JC<Ta<f32>>,
    rk1_: JC<Arr<f64>>,
    rk2_: JC<Arr<f64>>,
    RI_: JC<Ta<f32>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dw_: Ld::ld(r), nW_: Ld::ld(r), uW_: Ld::ld(r), gapv_: Ld::ld(r), glo_: Ld::ld(r), sl_: Ld::ld(r), clr_: Ld::ld(r), shade_: Ld::ld(r), sun_: Ld::ld(r), moon_: Ld::ld(r), path9_: Ld::ld(r), pathN_: Ld::ld(r), back_: Ld::ld(r), tc_: Ld::ld(r), wl_: Ld::ld(r), G_: Ld::ld(r), M_: Ld::ld(r), A_: Ld::ld(r), RT_: Ld::ld(r), hz9_: Ld::ld(r), wt_: Ld::ld(r), sc_: Ld::ld(r), sc2_: Ld::ld(r), shq_: Ld::ld(r), st1_: Ld::ld(r), st2_: Ld::ld(r), st3_: Ld::ld(r), str_: Ld::ld(r), gq_: Ld::ld(r), r1_: Ld::ld(r), r2_: Ld::ld(r), RG_: Ld::ld(r), sg1_: Ld::ld(r), sg2_: Ld::ld(r), sg3_: Ld::ld(r), sg4_: Ld::ld(r), RK_: Ld::ld(r), rk1_: Ld::ld(r), rk2_: Ld::ld(r), RI_: Ld::ld(r) } } }
pub struct S13 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: JC<Arr<f64>>,
    _4_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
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
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(136), Sym(215), Sym(216), Sym(217), Sym(218), Sym(133), Sym(219), Sym(220), Sym(221), Sym(135), Sym(222), Sym(134)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 215 => Some(1), 216 => Some(2), 217 => Some(3), 218 => Some(4), 133 => Some(5), 219 => Some(6), 220 => Some(7), 221 => Some(8), 135 => Some(9), 222 => Some(10), 134 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    d_: JC<Ta<f32>>,
    v_: JC<Arr<Ta<f32>>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S19 {
    h_: JC<Arr<Ta<f32>>>,
    t_: JC<Arr<Ta<f32>>>,
    pk_: JC<Arr<f64>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { h_: Ld::ld(r), t_: Ld::ld(r), pk_: Ld::ld(r) } } }
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { k_: Ld::ld(r), w_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), v_: Ld::ld(r), vy_: Ld::ld(r) } } }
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
    /// cov wet9 wn ic smk drp lv ca9 ro gap isl dr dd hl spr fal tide glo
    d: [Cell<[f64; 2]>; 18],
    x: Extra<[f64; 2]>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 18] = [Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 166 => Some(0), 167 => Some(1), 168 => Some(2), 169 => Some(3), 170 => Some(4), 171 => Some(5), 172 => Some(6), 173 => Some(7), 174 => Some(8), 175 => Some(9), 176 => Some(10), 177 => Some(11), 178 => Some(12), 179 => Some(13), 180 => Some(14), 181 => Some(15), 182 => Some(16), 183 => Some(17), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// cov wet9 wn ic smk drp lmp lv ca9 ro gap isl dr dd hl spr fal tide clr shd glo
    d: [JC<Arr<f64>>; 21],
    x: Extra<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 21] = [Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(223), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(224), Sym(225), Sym(183)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 166 => Some(0), 167 => Some(1), 168 => Some(2), 169 => Some(3), 170 => Some(4), 171 => Some(5), 223 => Some(6), 172 => Some(7), 173 => Some(8), 174 => Some(9), 175 => Some(10), 176 => Some(11), 177 => Some(12), 178 => Some(13), 179 => Some(14), 180 => Some(15), 181 => Some(16), 182 => Some(17), 224 => Some(18), 225 => Some(19), 183 => Some(20), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_FRESH9_84: u16,
    g_TOD_85: R<S15>,
    g_SKY_KEYS_86: Arr<R<S16>>,
    g_ZONE_131: Ta<u8>,
    g_WFLOOR_301: Cell<i64>,
    g___lateOn_305: Cell<i64>,
    g___L0_306: u16,
    g___c_311: R<S9>,
    g___skip_313: Cell<bool>,
    g___dur_314: Cell<f64>,
    g___evd_315: Arr<R<S10>>,
    g_DATA_3701: Arr<R<S4>>,
    g_MAPS_3706: Arr<R<S3>>,
    g_NZ_3707: Ta<f32>,
    g_C64_3708: Sym,
    g_RAMP_3710: Arr<Arr<[f64; 3]>>,
    g_GAP_3711: Arr<f64>,
    g_BLT_3712: Arr<f64>,
    g_PUL_3713: Arr<Arr<[f64; 2]>>,
    g_IX_6465: R<S17>,
    g_PD_6467: Arr<Arr<[f64; 3]>>,
    g_PU_6468: Arr<Arr<[f64; 3]>>,
    g_PN_6469: Arr<Arr<[f64; 3]>>,
    g_NV_6475: JC<Ta<f32>>,
    g_VT_6480: JC<Ta<f32>>,
    g_VR_6481: JC<Ta<f32>>,
    g_VH_6482: JC<Ta<f32>>,
    g_GB_6483: JC<Ta<f32>>,
    g_TC9_6484: JC<Ta<f32>>,
    g_QP_6485: JC<Arr<[f64; 4]>>,
    g_HP_6486: JC<Arr<[f64; 4]>>,
    g_RP_6487: JC<Arr<[f64; 4]>>,
    g_PTU_6488: JC<Ta<f32>>,
    g_PTN_6489: JC<Ta<f32>>,
    g_DIGR_6490: JC<Ta<f32>>,
    g_DIGD_6491: JC<Ta<f32>>,
    g_YM_6492: JC<Ta<f32>>,
    g_CGT_6493: JC<Ta<u8>>,
    g_CGA_6494: JC<Ta<f32>>,
    g_CGB_6495: JC<Ta<f32>>,
    g_CGC_6496: JC<Ta<f32>>,
    g_CGL_6497: JC<Arr<f64>>,
    g_BY_6500: [f64; 8],
    g_SS_6501: [f64; 8],
    g_AC_6502: [f64; 8],
    g_AR_6503: [f64; 8],
    g_SEA_6504: JC<Arr<R<S19>>>,
    g_CR_6508: Arr<Ta<f32>>,
    g_RSEA_6511: Arr<Ta<f32>>,
    g_CM_6517: Arr<R<S18>>,
    g_LD_6518: Arr<[f64; 3]>,
    g_IB_6519: JC<Arr<R<S18>>>,
    g_IY_6524: [f64; 3],
    g_ISP_6525: [f64; 3],
    g_WARM_6530: [f64; 3],
    g_CDF_6538: Arr<f64>,
    g_SO_6539: Arr<f64>,
    g_UD_6545: Ta<f64>,
    g_UV9_6546: Ta<f64>,
    g_UA_6547: Ta<f64>,
    g_VIL_6554: Arr<[f64; 4]>,
    g_GLW_6557: Arr<[f64; 4]>,
    g_LX_6562: Arr<[f64; 2]>,
    g_TPY_6563: Arr<[f64; 2]>,
    g_ST_6566: Arr<[f64; 2]>,
    g_RUN_6574: Arr<f64>,
    g_PAD_6577: Arr<Arr<[f64; 3]>>,
    g_TRK_6578: Arr<[f64; 3]>,
    g_SPO_6584: Arr<[f64; 3]>,
    g_ICX_6587: Arr<f64>,
    g_ICL_6588: Arr<f64>,
    g_RATE_6591: Arr<f64>,
    g_KIND_6592: Arr<f64>,
    g_SLN_6593: [f64; 6],
    g_VEL_6594: [f64; 6],
    g_RQ_6599: JC<Arr<Arr<f64>>>,
    g_K9_6601: R<S23>,
    g_RT9_6602: R<S22>,
    g_RTK_6603: Arr<Sym>,
    g_MU9_6605: [f64; 3],
    g_MN9_6606: [f64; 3],
    g_AU9_6607: [f64; 3],
    g_AN9_6608: [f64; 3],
    g_DUL_6609: Arr<f64>,
    g_RKD_6610: Arr<[f64; 3]>,
    g_RKU_6611: Arr<[f64; 3]>,
    g_RKN_6612: Arr<[f64; 3]>,
    g_FP_6614: Arr<Arr<f64>>,
    g_FS_6615: Arr<Arr<f64>>,
    g_LM_6617: Ta<u8>,
    g_LB_6618: Ta<f32>,
    g_GLC_6622: JC<Arr<Arr<f64>>>,
}
impl Core for W {
    const ID: &'static str = "seaofclouds";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_FRESH9_84: Ld::ld(r), g_TOD_85: Ld::ld(r), g_SKY_KEYS_86: Ld::ld(r), g_ZONE_131: Ld::ld(r), g_WFLOOR_301: Ld::ld(r), g___lateOn_305: Ld::ld(r), g___L0_306: Ld::ld(r), g___c_311: Ld::ld(r), g___skip_313: Ld::ld(r), g___dur_314: Ld::ld(r), g___evd_315: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_IX_6465: Ld::ld(r), g_PD_6467: Ld::ld(r), g_PU_6468: Ld::ld(r), g_PN_6469: Ld::ld(r), g_NV_6475: Ld::ld(r), g_VT_6480: Ld::ld(r), g_VR_6481: Ld::ld(r), g_VH_6482: Ld::ld(r), g_GB_6483: Ld::ld(r), g_TC9_6484: Ld::ld(r), g_QP_6485: Ld::ld(r), g_HP_6486: Ld::ld(r), g_RP_6487: Ld::ld(r), g_PTU_6488: Ld::ld(r), g_PTN_6489: Ld::ld(r), g_DIGR_6490: Ld::ld(r), g_DIGD_6491: Ld::ld(r), g_YM_6492: Ld::ld(r), g_CGT_6493: Ld::ld(r), g_CGA_6494: Ld::ld(r), g_CGB_6495: Ld::ld(r), g_CGC_6496: Ld::ld(r), g_CGL_6497: Ld::ld(r), g_BY_6500: Ld::ld(r), g_SS_6501: Ld::ld(r), g_AC_6502: Ld::ld(r), g_AR_6503: Ld::ld(r), g_SEA_6504: Ld::ld(r), g_CR_6508: Ld::ld(r), g_RSEA_6511: Ld::ld(r), g_CM_6517: Ld::ld(r), g_LD_6518: Ld::ld(r), g_IB_6519: Ld::ld(r), g_IY_6524: Ld::ld(r), g_ISP_6525: Ld::ld(r), g_WARM_6530: Ld::ld(r), g_CDF_6538: Ld::ld(r), g_SO_6539: Ld::ld(r), g_UD_6545: Ld::ld(r), g_UV9_6546: Ld::ld(r), g_UA_6547: Ld::ld(r), g_VIL_6554: Ld::ld(r), g_GLW_6557: Ld::ld(r), g_LX_6562: Ld::ld(r), g_TPY_6563: Ld::ld(r), g_ST_6566: Ld::ld(r), g_RUN_6574: Ld::ld(r), g_PAD_6577: Ld::ld(r), g_TRK_6578: Ld::ld(r), g_SPO_6584: Ld::ld(r), g_ICX_6587: Ld::ld(r), g_ICL_6588: Ld::ld(r), g_RATE_6591: Ld::ld(r), g_KIND_6592: Ld::ld(r), g_SLN_6593: Ld::ld(r), g_VEL_6594: Ld::ld(r), g_RQ_6599: Ld::ld(r), g_K9_6601: Ld::ld(r), g_RT9_6602: Ld::ld(r), g_RTK_6603: Ld::ld(r), g_MU9_6605: Ld::ld(r), g_MN9_6606: Ld::ld(r), g_AU9_6607: Ld::ld(r), g_AN9_6608: Ld::ld(r), g_DUL_6609: Ld::ld(r), g_RKD_6610: Ld::ld(r), g_RKU_6611: Ld::ld(r), g_RKN_6612: Ld::ld(r), g_FP_6614: Ld::ld(r), g_FS_6615: Ld::ld(r), g_LM_6617: Ld::ld(r), g_LB_6618: Ld::ld(r), g_GLC_6622: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_301.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_313.get(), self.g___dur_314.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1045(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_1044(&self) {
        self.g___lateOn_305.set(1);;
        self.call0(self.g___L0_306);
    }

    fn f_bit_593(&self, c_3773: i64, P_3763: &Ta<u16>, rng_3760: &Cell<i64>, code_3761: &Cell<f64>, B_3757: &Arr<f64>, at_3762: &Cell<i64>) -> i64 {
        let mut q_3774: i64 = 0;
        let mut b_3775: i64 = 0;
        let mut r_3776: i64 = 0;
        q_3774 = P_3763.geti(c_3773);
        b_3775 = (i64f(m::floor(((rng_3760.get() as f64) / 2048.0))) * q_3774);
        if (code_3761.get() < (b_3775 as f64)) {
            rng_3760.set(b_3775);;
            P_3763.seti(c_3773, (q_3774 + (i32i((2048 - q_3774)) >> (4 & 31))));;
            r_3776 = 0;;
        } else {
            code_3761.set((code_3761.get() - (b_3775 as f64)));;
            rng_3760.set((rng_3760.get() - b_3775));;
            P_3763.seti(c_3773, (q_3774 - (i32i(q_3774) >> (4 & 31))));;
            r_3776 = 1;;
        }
        'l1: while (rng_3760.get() < 16777216) {
            rng_3760.set((rng_3760.get() * 256));;
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3776;
    }

    fn f_sym_594(&self, c_3777: i64, n_3778: i64, P_3763: &Ta<u16>, rng_3760: &Cell<i64>, code_3761: &Cell<f64>, B_3757: &Arr<f64>, at_3762: &Cell<i64>) -> i64 {
        let mut m_3779: i64 = 0;
        let mut i_3780: i64 = 0;
        m_3779 = 1;
        i_3780 = 0;;
        'l1: while (i_3780 < n_3778) {
            m_3779 = (i32i(i32i(i32i(m_3779) << (1 & 31))) | i32i(self.f_bit_593((c_3777 + m_3779), &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762)));;
            i_3780 = i_3780 + 1;
        }
        return (m_3779 - i32i(i32i(1) << (n_3778 & 31)));
    }

    fn f_open_592(&self, n_3751: f64) -> R<S3> {
        let mut s_3752: Sym = Sym(0);
        let mut L_3753: NMap<f64> = <NMap<f64>>::u();
        let mut i_3754: i64 = 0;
        let mut x_3755: i64 = 0;
        let mut y_3756: i64 = 0;
        let mut B_3757: Arr<f64> = <Arr<f64>>::u();
        let mut v_3758: i64 = 0;
        let mut k_3759: i64 = 0;
        let rng_3760 = Cell::new(0);
        let code_3761 = Cell::new(f64::NAN);
        let at_3762 = Cell::new(0);
        let mut P_3763: Ta<u16> = <Ta<u16>>::u();
        let mut A_3764: Ta<u8> = <Ta<u8>>::u();
        let mut H_3765: Ta<u8> = <Ta<u8>>::u();
        let mut U_3766: Ta<u8> = <Ta<u8>>::u();
        let mut l_3767: i64 = 0;
        let mut u_3768: i64 = 0;
        let mut p_3769: i64 = 0;
        let mut a_3770: i64 = 0;
        let mut k_2_8741: i64 = 0;
        let mut k_3_8742: i64 = 0;
        let mut k_4_8743: i64 = 0;
        let mut i_2_8744: i64 = 0;
        let mut i_3_8745: i64 = 0;
        let mut i_4_8746: i64 = 0;
        let mut p_2_8751: i64 = 0;
        if self.g_MAPS_3706.getf(n_3751).some() {
            return self.g_MAPS_3706.getf(n_3751);
        }
        s_3752 = self.g_DATA_3701.atf(n_3751).b_.get();
        L_3753 = <NMap<f64>>::of();
        B_3757 = Arr::<f64>::of(vec![]);
        v_3758 = 0;
        k_3759 = 0;
        rng_3760.set(4294967295);
        code_3761.set(0.0);
        at_3762.set(1);
        P_3763 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3764 = Ta::<u8>::new(((148 * 40) as f64));
        H_3765 = Ta::<u8>::new(((148 * 40) as f64));
        U_3766 = Ta::<u8>::new(((148 * 40) as f64));
        i_3754 = 0;;
        'l1: while (i_3754 < 64) {
            L_3753.set((self.st.char_at(self.g_C64_3708, (i_3754 as f64)).0 as f64), (i_3754 as f64));;
            i_3754 = i_3754 + 1;
        }
        i_2_8744 = 0;;
        'l2: while (i_2_8744 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_8744 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_8744 = i_2_8744 + 1;
        }
        i_3_8745 = 0;;
        'l3: while (i_3_8745 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8745 = i_3_8745 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_8746 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_8746 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_8746 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_8746; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_8746, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_8746, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_8741 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_8746; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_8741) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_8742 = (H_3765.geti(i_4_8746) - p_3769);;
                    k_4_8743 = (if (k_3_8742 < (-1)) { 0 } else { (if (k_3_8742 < 0) { 1 } else { (if (k_3_8742 == 0) { 2 } else { (if (k_3_8742 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8751 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8746; let t6 = self.f_sym_594((4096 + (((p_2_8751 * 5) + k_4_8743) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
                }
                x_3755 = x_3755 + 1;
            }
            y_3756 = y_3756 + 1;
        }
        return { let t7 = n_3751; let t8 = R::new(S3 { A_: JC::new(A_3764.clone()), H_: JC::new(H_3765.clone()), U_: JC::new(U_3766.clone()) }); self.g_MAPS_3706.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4015: i64 = 0;
        i_4015 = 0;
        'l1: while (i_4015 < 11) {
            let _ = self.f_open_592((i_4015 as f64));
            i_4015 = i_4015 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1425: &R<S0>, c_1426: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1425.clone()), tod_: Cell::new(o_1425.tod_.get()), day_: Cell::new((o_1425.tod_.get() == Sym(130))), dusk_: Cell::new((o_1425.tod_.get() == Sym(131))), night_: Cell::new((o_1425.tod_.get() == Sym(132))), wx_: Cell::new(o_1425.wx_.get()), wind_: Cell::new(o_1425.wind_.get()), haze_: Cell::new(o_1425.haze_.get()), lights_: Cell::new(o_1425.lights_.get()), rain_: Cell::new(((o_1425.wx_.get() == Sym(133)) || (o_1425.wx_.get() == Sym(134)))), snow_: Cell::new((o_1425.wx_.get() == Sym(135))), storm_: Cell::new((o_1425.wx_.get() == Sym(134))), clear_: Cell::new((o_1425.wx_.get() == Sym(136))), t_: Cell::new(c_1426.t_.get()), dt_: Cell::new({ let t0 = c_1426.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1425.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_367: i64, y_368: i64, w_369: i64, h_370: i64) {
        self.g_clip_6.x0_.set((0.max(x_367) as f64));;
        self.g_clip_6.y0_.set((0.max(y_368) as f64));;
        self.g_clip_6.x1_.set((128.min((x_367 + w_369)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_368 + h_370)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_322: f64, a_323: i64, b_324: i64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > (b_324 as f64)) { (b_324 as f64) } else { v_322 }) });
    }

    fn f_C_1(&self, h_319: &Arr<f64>) -> Arr<f64> {
        let mut c_320: f64 = f64::NAN;
        let mut v_321: f64 = f64::NAN;
        return h_319.clone();
    }

    fn f_lin9_6(&self, v_333: f64) -> f64 {
        let mut v_333 = v_333;
        v_333 = (v_333 / 255.0);;
        return (if (v_333 <= 0.04045) { (v_333 / 12.92) } else { m::pow(((v_333 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_339: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_339 >= 0.0) && (v_339 <= 255.0)) && (v_339 == (i64f(m::floor(v_339)) as f64))) { l_g_LIN9_17.getf(v_339) } else { self.f_lin9_6(v_339) });
    }

    fn f_toLab_11(&self, c_343: &Arr<f64>) -> [f64; 3] {
        let mut r_344: f64 = f64::NAN;
        let mut g_345: f64 = f64::NAN;
        let mut b_346: f64 = f64::NAN;
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut c_2_7595: Arr<f64> = <Arr<f64>>::u();
        c_2_7595 = self.f_C_1(&c_343);;
        r_344 = self.f_lin_9(c_2_7595.get(0));
        g_345 = self.f_lin_9(c_2_7595.get(1));
        b_346 = self.f_lin_9(c_2_7595.get(2));
        l_347 = m::cbrt((((0.4122214708 * r_344) + (0.5363325363 * g_345)) + (0.0514459929 * b_346)));
        m_348 = m::cbrt((((0.2119034982 * r_344) + (0.6806995451 * g_345)) + (0.1073969566 * b_346)));
        s_349 = m::cbrt((((0.0883024619 * r_344) + (0.2817188376 * g_345)) + (0.6299787005 * b_346)));
        return [(((0.2104542553 * l_347) + (0.793617785 * m_348)) - (0.0040720468 * s_349)), (((1.9779984951 * l_347) - (2.428592205 * m_348)) + (0.4505937099 * s_349)), (((0.0259040371 * l_347) + (0.7827717662 * m_348)) - (0.808675766 * s_349))];
    }

    fn f_labOf_13(&self, h_354: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_354);
    }

    fn f_dlin_10(&self, v_340: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_341: i64 = 0;
        let mut i_342: i64 = 0;
        a_341 = 0;
        i_342 = 128;;
        'l1: while (i_342 >= 1) {
            if (v_340 >= l_g_DLI9_18.get(((a_341 + i_342) - 1))) {
                a_341 = (a_341 + i_342);;
            }
            i_342 = (i32i(i_342) >> (1 & 31));;
        }
        return a_341;
    }

    fn f_fromLab_12(&self, L_350: [f64; 3]) -> Arr<f64> {
        let mut l_351: f64 = f64::NAN;
        let mut m_352: f64 = f64::NAN;
        let mut s_353: f64 = f64::NAN;
        let mut l_2_7596: f64 = f64::NAN;
        let mut m_2_7597: f64 = f64::NAN;
        let mut s_2_7598: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_7596 = ((l_351 * l_351) * l_351);;
        m_2_7597 = ((m_352 * m_352) * m_352);;
        s_2_7598 = ((s_353 * s_353) * s_353);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7596) - (3.3077115913 * m_2_7597)) + (0.2309699292 * s_2_7598))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7596) + (2.6097574011 * m_2_7597)) - (0.3413193965 * s_2_7598))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7596) - (0.7034186147 * m_2_7597)) + (1.707614701 * s_2_7598))) as f64)]);
    }

    fn f_mixLab_14(&self, a_355: &Arr<f64>, b_356: &Arr<f64>, t_357: f64) -> Arr<f64> {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(&a_355);
        B_359 = self.f_labOf_13(&b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<Arr<f64>> {
        let mut k_720: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_721: i64 = 0;
        let mut t_722: f64 = f64::NAN;
        k_720 = self.g_SKY_KEYS_86.clone();
        if (el_719 <= k_720.at(0).e_.get()) {
            return k_720.at(0).c_.get();
        }
        if (el_719 >= k_720.at((k_720.len() - 1)).e_.get()) {
            return k_720.at((k_720.len() - 1)).c_.get();
        }
        i_721 = 1;;
        'l1: while (i_721 < k_720.len()) {
            if (el_719 <= k_720.at(i_721).e_.get()) {
                t_722 = ((el_719 - k_720.at((i_721 - 1)).e_.get()) / (k_720.at(i_721).e_.get() - k_720.at((i_721 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_723: f64 = b0_;         return self.f_mixLab_14(&k_720.at((i_721 - 1)).c_.r().getf(n_723), &k_720.at(i_721).c_.r().getf(n_723), t_722);
 });
            }
            i_721 = i_721 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_817: &R<S9>, o_818: &R<S0>) -> R<S12> {
        let mut s_819: R<S7> = <R<S7>>::u();
        let mut T_820: R<S14> = <R<S14>>::u();
        let mut dt_821: f64 = f64::NAN;
        let mut t_822: f64 = f64::NAN;
        let mut storm_823: bool = false;
        let mut kk_824: f64 = f64::NAN;
        let mut wf_825: f64 = f64::NAN;
        let mut el_826: f64 = f64::NAN;
        s_819 = c_817.st_.r().wk_.get();
        if !s_819.clone().some() {
            s_819 = { let t0 = c_817.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_818.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_818.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_818.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_820 = { let t2 = self.g_TOD_85.dg(o_818.tod_.get()); if t2.some() { t2 } else { self.g_TOD_85.d[0].get() } };
        dt_821 = m::min(0.1, { let t3 = c_817.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_822 = c_817.t_.get();
        storm_823 = (o_818.wx_.get() == Sym(134));
        if (s_819.el_.get().is_nan()) {
            s_819.el_.set(T_820.el_.get());;
            s_819.bx_.set(T_820.bx_.get());;
            s_819.by_.set(T_820.by_.get());;
        }
        kk_824 = (1.0 - m::exp(((-dt_821) * 1.3)));
        {  let t4 = s_819.el_.get(); let t5 = (t4 + ((T_820.el_.get() - s_819.el_.get()) * kk_824)); s_819.el_.set(t5);  };
        {  let t6 = s_819.bx_.get(); let t7 = (t6 + ((T_820.bx_.get() - s_819.bx_.get()) * kk_824)); s_819.bx_.set(t7);  };
        {  let t8 = s_819.by_.get(); let t9 = (t8 + ((T_820.by_.get() - s_819.by_.get()) * kk_824)); s_819.by_.set(t9);  };
        {  let t10 = s_819.wind_.get(); let t11 = (t10 + ((o_818.wind_.get() - s_819.wind_.get()) * (1.0 - m::exp(((-dt_821) * 0.8))))); s_819.wind_.set(t11);  };
        wf_825 = (s_819.wind_.get() / 40.0);
        {  let t12 = s_819.dr_.get(); let t13 = (t12 + (dt_821 * (0.9 + (s_819.wind_.get() * 0.35)))); s_819.dr_.set(t13);  };
        {  let t14 = s_819.sw_.get(); let t15 = (t14 + (dt_821 * (0.7 + (wf_825 * 3.0)))); s_819.sw_.set(t15);  };
        if (storm_823 && (self.rng.next() < (dt_821 * 0.45))) {
            s_819.fl_.set(1.0);;
            s_819.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_819.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_819.fl_.set(m::max(0.0, (s_819.fl_.get() - (dt_821 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_819.sa_.get() + (dt_821 * (if (o_818.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_818.wx_.get() == Sym(133)) || storm_823) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_819.sa_.set(t16); };
        el_826 = s_819.el_.get();
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S7> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2_0(((el_826 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_826 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_826) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(133)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(135)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(136)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dw_: Cell::new(f64::NAN), nW_: Cell::new(f64::NAN), uW_: Cell::new(f64::NAN), gapv_: Cell::new(f64::NAN), glo_: Cell::new(f64::NAN), sl_: Cell::new(f64::NAN), clr_: Cell::new(f64::NAN), shade_: Cell::new(f64::NAN), sun_: Cell::new(f64::NAN), moon_: Cell::new(f64::NAN), path9_: Cell::new(f64::NAN), pathN_: Cell::new(f64::NAN), back_: Cell::new(f64::NAN), tc_: JC::new(<NMap<Arr<f64>>>::u()), wl_: Cell::new(f64::NAN), G_: JC::new(<Arr<R<S13>>>::u()), M_: JC::new(<Arr<f64>>::u()), A_: JC::new(<Arr<f64>>::u()), RT_: Cell::new(f64::NAN), hz9_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), sc_: JC::new(<Arr<f64>>::u()), sc2_: JC::new(<Arr<f64>>::u()), shq_: JC::new(<Arr<f64>>::u()), st1_: JC::new(<Arr<f64>>::u()), st2_: JC::new(<Arr<f64>>::u()), st3_: JC::new(<Arr<f64>>::u()), str_: JC::new(<Arr<f64>>::u()), gq_: JC::new(<Arr<f64>>::u()), r1_: JC::new(<Arr<f64>>::u()), r2_: JC::new(<Arr<f64>>::u()), RG_: JC::new(<Ta<f32>>::u()), sg1_: JC::new(<Arr<f64>>::u()), sg2_: JC::new(<Arr<f64>>::u()), sg3_: JC::new(<Arr<f64>>::u()), sg4_: JC::new(<Arr<f64>>::u()), RK_: JC::new(<Ta<f32>>::u()), rk1_: JC::new(<Arr<f64>>::u()), rk2_: JC::new(<Arr<f64>>::u()), RI_: JC::new(<Ta<f32>>::u()) }) };
    }

    fn f_pn_945_0(&self, x_6634: f64, y_6635: f64, p_6636: i64) -> f64 {
        let mut i_6637: i64 = 0;
        let mut j_6638: i64 = 0;
        let mut f_6639: f64 = f64::NAN;
        let mut g_6640: f64 = f64::NAN;
        let mut a_6641: f64 = f64::NAN;
        let mut b_6642: i64 = 0;
        let mut u_6643: f64 = f64::NAN;
        let mut v_6644: f64 = f64::NAN;
        let mut i_2_9701: f64 = f64::NAN;
        let mut j_2_9702: i64 = 0;
        let mut f_2_9703: f64 = f64::NAN;
        let mut g_2_9704: f64 = f64::NAN;
        i_6637 = i64f(m::floor(x_6634));
        j_6638 = i64f(m::floor(y_6635));
        f_6639 = (x_6634 - (i_6637 as f64));
        g_6640 = (y_6635 - (j_6638 as f64));
        f_2_9703 = ((f_6639 * f_6639) * (3.0 - (2.0 * f_6639)));;
        g_2_9704 = ((g_6640 * g_6640) * (3.0 - (2.0 * g_6640)));;
        i_2_9701 = ((((i_6637 as f64) % (p_6636 as f64)) + (p_6636 as f64)) % (p_6636 as f64));;
        a_6641 = ((i_2_9701 + 1.0) % (p_6636 as f64));;
        b_6642 = i32i(i32i((i32i((j_6638 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9702 = i32i(i32i((i32i(j_6638) & i32i(63))) << (6 & 31));;
        u_6643 = self.g_NV_6475.r().getf(((j_2_9702 as f64) + i_2_9701));
        v_6644 = self.g_NV_6475.r().getf(((b_6642 as f64) + i_2_9701));
        u_6643 = (u_6643 + ((self.g_NV_6475.r().getf(((j_2_9702 as f64) + a_6641)) - u_6643) * f_2_9703));;
        v_6644 = (v_6644 + ((self.g_NV_6475.r().getf(((b_6642 as f64) + a_6641)) - v_6644) * f_2_9703));;
        return (u_6643 + ((v_6644 - u_6643) * g_2_9704));
    }

    fn f_n2_946_0(&self, x_6645: f64, y_6646: f64) -> f64 {
        return self.f_pn_945_0(x_6645, y_6646, 64);
    }

    fn f_clamp_2_1(&self, v_322: f64, a_323: f64, b_324: f64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_pn_945_1(&self, x_6634: f64, y_6635: i64, p_6636: i64) -> f64 {
        let mut i_6637: i64 = 0;
        let mut j_6638: i64 = 0;
        let mut f_6639: f64 = f64::NAN;
        let mut g_6640: i64 = 0;
        let mut a_6641: f64 = f64::NAN;
        let mut b_6642: i64 = 0;
        let mut u_6643: f64 = f64::NAN;
        let mut v_6644: f64 = f64::NAN;
        let mut i_2_9701: f64 = f64::NAN;
        let mut j_2_9702: i64 = 0;
        let mut f_2_9703: f64 = f64::NAN;
        let mut g_2_9704: i64 = 0;
        i_6637 = i64f(m::floor(x_6634));
        j_6638 = y_6635;
        f_6639 = (x_6634 - (i_6637 as f64));
        g_6640 = (y_6635 - j_6638);
        f_2_9703 = ((f_6639 * f_6639) * (3.0 - (2.0 * f_6639)));;
        g_2_9704 = ((g_6640 * g_6640) * (3 - (2 * g_6640)));;
        i_2_9701 = ((((i_6637 as f64) % (p_6636 as f64)) + (p_6636 as f64)) % (p_6636 as f64));;
        a_6641 = ((i_2_9701 + 1.0) % (p_6636 as f64));;
        b_6642 = i32i(i32i((i32i((j_6638 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9702 = i32i(i32i((i32i(j_6638) & i32i(63))) << (6 & 31));;
        u_6643 = self.g_NV_6475.r().getf(((j_2_9702 as f64) + i_2_9701));
        v_6644 = self.g_NV_6475.r().getf(((b_6642 as f64) + i_2_9701));
        u_6643 = (u_6643 + ((self.g_NV_6475.r().getf(((j_2_9702 as f64) + a_6641)) - u_6643) * f_2_9703));;
        v_6644 = (v_6644 + ((self.g_NV_6475.r().getf(((b_6642 as f64) + a_6641)) - v_6644) * f_2_9703));;
        return (u_6643 + ((v_6644 - u_6643) * (g_2_9704 as f64)));
    }

    fn f_n2_946_1(&self, x_6645: f64, y_6646: i64) -> f64 {
        return self.f_pn_945_1(x_6645, y_6646, 64);
    }

    fn f_horn_951(&self, cx_6667: i64, top_6668: i64, base_6669: i64, wl_6670: f64, wr_6671: f64, pw_6672: f64, sd_6673: i64) {
        let mut y_7584: i64 = 0;
        let mut d_7585: f64 = f64::NAN;
        let mut a_7586: f64 = f64::NAN;
        let mut b_7587: f64 = f64::NAN;
        let mut x_7588: i64 = 0;
        let mut u_7589: f64 = f64::NAN;
        y_7584 = top_6668;;
        'l1: while (y_7584 < base_6669) {
            d_7585 = ((((y_7584 - top_6668) as f64) + 0.6) / ((base_6669 - top_6668) as f64));;
            a_7586 = (((cx_6667 as f64) - (wl_6670 * m::pow(d_7585, pw_6672))) + (((self.f_n2_946_1(((y_7584 as f64) * 0.6), sd_6673) - 0.5) * wl_6670) * 0.2));;
            b_7587 = (((cx_6667 as f64) + (wr_6671 * m::pow(d_7585, (pw_6672 * 0.86)))) + (((self.f_n2_946_1(((y_7584 as f64) * 0.6), (sd_6673 + 5)) - 0.5) * wr_6671) * 0.2));;
            x_7588 = i64f(m::round(a_7586));;
            'l2: while (x_7588 <= i64f(m::round(b_7587))) {
                u_7589 = (((x_7588 as f64) - a_7586) / m::max(1.0, (b_7587 - a_7586)));;
                let _ = self.g_HP_6486.get().push([(((y_7584 * 128) + x_7588) as f64), self.f_clamp_2_0(((((0.5 + ((self.f_n2_946_0((((x_7588 as f64) * 0.5) + (sd_6673 as f64)), ((y_7584 as f64) * 0.35)) - 0.5) * 0.6)) - u_7589) * 3.0) + 0.5), 0, 1), self.f_clamp_2_0((((y_7584 - top_6668) as f64) / ((base_6669 - top_6668) as f64)), 0, 1), (base_6669 as f64)]);
                x_7588 = x_7588 + 1;
            }
            y_7584 = y_7584 + 1;
        }
    }

    fn f_ridge_949(&self, x_6653: i64) -> f64 {
        let mut a_6654: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_6655: i64 = 0;
        let mut f_6656: f64 = f64::NAN;
        a_6654 = Arr::<[f64; 2]>::of(vec![[-2.0, 28.0], [3.0, 27.4], [7.0, 30.0], [11.0, 35.4], [15.0, 37.0], [19.0, 36.6], [23.0, 33.6], [26.0, 29.6], [29.0, 28.4], [32.0, 31.6], [35.0, 38.0], [38.0, 44.0], [42.0, 55.0], [45.0, 64.0]]);
        i_6655 = 0;;
        'l1: while ((i_6655 < (a_6654.len() - 2)) && ((x_6653 as f64) > a_6654.at((i_6655 + 1))[0])) {
            i_6655 = i_6655 + 1;
        }
        f_6656 = self.f_clamp_2_0((((x_6653 as f64) - a_6654.at(i_6655)[0]) / (a_6654.at((i_6655 + 1))[0] - a_6654.at(i_6655)[0])), 0, 1);
        return ((a_6654.at(i_6655)[1] + ((a_6654.at((i_6655 + 1))[1] - a_6654.at(i_6655)[1]) * f_6656)) + ((self.f_n2_946_1(((x_6653 as f64) * 0.5), 7) - 0.5) * 1.6));
    }

    fn f_pl_995_0(&self, a_7152: &Arr<[f64; 2]>, v_7153: i64) -> f64 {
        let mut i_7154: i64 = 0;
        i_7154 = 0;;
        'l1: while ((i_7154 < (a_7152.len() - 2)) && ((v_7153 as f64) > a_7152.at((i_7154 + 1))[0])) {
            i_7154 = i_7154 + 1;
        }
        return (a_7152.at(i_7154)[1] + ((a_7152.at((i_7154 + 1))[1] - a_7152.at(i_7154)[1]) * self.f_clamp_2_0((((v_7153 as f64) - a_7152.at(i_7154)[0]) / (a_7152.at((i_7154 + 1))[0] - a_7152.at(i_7154)[0])), 0, 1)));
    }

    fn f_clamp_2_2(&self, v_322: f64, a_323: i64, b_324: f64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_crag9_998(&self) {
        let mut x_7158: i64 = 0;
        let mut y_7159: i64 = 0;
        let mut i_7160: i64 = 0;
        let mut j_7161: i64 = 0;
        let mut u_7162: f64 = f64::NAN;
        let mut v_7163: f64 = f64::NAN;
        let mut a_7164: f64 = f64::NAN;
        let mut b_7165: i64 = 0;
        let mut d_7166: i64 = 0;
        let mut l_7167: f64 = f64::NAN;
        let mut t_7168: f64 = f64::NAN;
        let mut cs_7169: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut r_7170: RngF = <RngF>::u();
        let mut best_7171: f64 = f64::NAN;
        let mut sec_7172: f64 = f64::NAN;
        let mut c_7173: [f64; 4] = <[f64; 4]>::u();
        let mut e_7174: f64 = f64::NAN;
        let mut q_7175: f64 = f64::NAN;
        let mut j_2_9973: i64 = 0;
        let mut j_3_9974: i64 = 0;
        let mut i_3_9976: i64 = 0;
        let mut i_4_9977: f64 = f64::NAN;
        let mut x_2_9978: i64 = 0;
        let mut x_3_9979: f64 = f64::NAN;
        let mut u_3_9988: f64 = f64::NAN;
        let mut u_4_9989: f64 = f64::NAN;
        let mut v_3_9991: f64 = f64::NAN;
        let mut a_3_9993: f64 = f64::NAN;
        let mut a_4_9994: i64 = 0;
        let mut q_2_9996: f64 = f64::NAN;
        cs_7169 = Arr::<[f64; 4]>::of(vec![]);
        r_7170 = RngF::of(913.0);
        self.g_YM_6492.set((Ta::<f32>::new(128.0)).fill(63.0, f64::NAN, f64::NAN));;
        self.g_CGT_6493.set(Ta::<u8>::new(8192.0));;
        self.g_CGA_6494.set(Ta::<f32>::new(8192.0));;
        self.g_CGB_6495.set(Ta::<f32>::new(8192.0));;
        self.g_CGC_6496.set(Ta::<f32>::new(8192.0));;
        self.g_CGL_6497.set(Arr::<f64>::of(vec![]));;
        j_7161 = (-1);;
        'l1: while (j_7161 < 7) {
            i_7160 = (-1);;
            'l2: while (i_7160 < 9) {
                let _ = cs_7169.clone().push([(((54.0 + ((i_7160 as f64) * 9.4)) + (((i32i(j_7161) & i32i(1)) * 4) as f64)) + ((r_7170.clone().next() - 0.5) * 7.0)), ((22.0 + ((j_7161 as f64) * 7.6)) + ((r_7170.clone().next() - 0.5) * 6.0)), r_7170.clone().next(), (0.7 + (r_7170.clone().next() * 0.7))]);
                i_7160 = i_7160 + 1;
            }
            j_7161 = j_7161 + 1;
        }
        x_7158 = 74;;
        'l3: while (x_7158 < 128) {
            { let t0 = self.g_YM_6492.get(); let t1 = x_7158; let t2 = (i64f(m::floor(self.f_pl_995_0(&self.g_TPY_6563, x_7158))) + 1); t0.seti(t1, t2); };
            x_7158 = x_7158 + 1;
        }
        y_7159 = 20;;
        'l4: while (y_7159 < 64) {
            l_7167 = (if (y_7159 < 41) { 118.0 } else { (self.f_pl_995_0(&self.g_LX_6562, y_7159) + ((self.f_n2_946_1(((y_7159 as f64) * 0.7), 91) - 0.5) * 1.6)) });;
            x_2_9978 = 0.max(i64f(m::round(l_7167)));;
            'l5: while (x_2_9978 < 128) {
                'c5: {
                    t_7168 = (self.f_pl_995_0(&self.g_TPY_6563, x_2_9978) + (if (x_2_9978 > 118) { ((self.f_n2_946_1(((x_2_9978 as f64) * 0.8), 17) - 0.5) * 2.0) } else { 0.0 }));;
                    if (y_7159 < i64f(m::round(t_7168))) {
                        break 'c5;
                    }
                    i_3_9976 = ((y_7159 * 128) + x_2_9978);;
                    d_7166 = (y_7159 - i64f(m::round(t_7168)));;
                    e_7174 = ((x_2_9978 as f64) - l_7167);;
                    best_7171 = { let a_ = 1000000000.0; sec_7172 = a_; a_ };;
                    c_7173 = <[f64; 4]>::u();;
                    j_2_9973 = 0;;
                    'l6: while (j_2_9973 < cs_7169.len()) {
                        u_7162 = (((x_2_9978 as f64) - cs_7169.at(j_2_9973)[0]) + (((y_7159 as f64) - cs_7169.at(j_2_9973)[1]) * 0.45));;
                        v_7163 = (((y_7159 as f64) - cs_7169.at(j_2_9973)[1]) * 0.72);;
                        a_7164 = (m::sqrt(((u_7162 * u_7162) + (v_7163 * v_7163))) / cs_7169.at(j_2_9973)[3]);;
                        if (a_7164 < best_7171) {
                            sec_7172 = best_7171;;
                            best_7171 = a_7164;;
                            c_7173 = cs_7169.get(j_2_9973);;
                        } else {
                            if (a_7164 < sec_7172) {
                                sec_7172 = a_7164;;
                            }
                        }
                        j_2_9973 = j_2_9973 + 1;
                    }
                    u_3_9988 = ((((x_2_9978 as f64) - c_7173[0]) + (((y_7159 as f64) - c_7173[1]) * 0.45)) / 7.0);;
                    v_3_9991 = (((y_7159 as f64) - c_7173[1]) / 7.0);;
                    b_7165 = (if (((sec_7172 - best_7171) < 0.75) && ((u_3_9988 + v_3_9991) > (-0.2))) { 1 } else { 0 });;
                    q_7175 = ((((0.44 + ((c_7173[2] - 0.5) * 0.34)) - (u_3_9988 * 0.16)) - (v_3_9991 * 0.14)) - ((b_7165 as f64) * 0.2));;
                    self.g_CGT_6493.r().seti(i_3_9976, 1);;
                    { let t3 = self.g_CGA_6494.get(); let t4 = i_3_9976; let t5 = self.f_clamp_2_1(((q_7175 + (0.12 * self.f_clamp_2_0((1.0 - (e_7174 / 9.0)), 0, 1))) - self.f_clamp_2_2((((y_7159 - 48) as f64) / 60.0), 0, 0.2)), 0.04, 0.98); t3.set(t4, t5); };
                    { let t6 = self.g_CGB_6495.get(); let t7 = i_3_9976; let t8 = self.f_clamp_2_1(((((0.2 + ((c_7173[2] - 0.5) * 0.2)) - (u_3_9988 * 0.2)) - ((b_7165 as f64) * 0.1)) + (0.62 * self.f_clamp_2_0((1.0 - (e_7174 / (6.0 + (c_7173[2] * 12.0)))), 0, 1))), 0.03, 0.98); t6.set(t7, t8); };
                    { let t9 = self.g_CGC_6496.get(); let t10 = i_3_9976; let t11 = self.f_clamp_2_1((((q_7175 - 0.06) + (0.3 * self.f_clamp_2_0((1.0 - (e_7174 / 8.0)), 0, 1))) + (0.16 * self.f_clamp_2_0((1.0 - ((d_7166 as f64) / 6.0)), 0, 1))), 0.04, 0.95); t9.set(t10, t11); };
                    a_3_9993 = (1.6 + (self.f_n2_946_1(((x_2_9978 as f64) * 0.45), 5) * 2.6));;
                    if ((x_2_9978 < 119) && ((d_7166 as f64) < a_3_9993)) {
                        self.g_CGT_6493.r().seti(i_3_9976, 2);;
                        q_2_9996 = (if (d_7166 < 1) { 0.96 } else { ((0.72 - ((d_7166 as f64) * 0.16)) + ((self.f_n2_946_1(((x_2_9978 as f64) * 0.5), y_7159) - 0.5) * 0.3)) });;
                        self.g_CGA_6494.r().set(i_3_9976, q_2_9996);;
                        { let t12 = self.g_CGB_6495.get(); let t13 = i_3_9976; let t14 = self.f_clamp_2_0(((q_2_9996 - 0.15) + (self.f_clamp_2_0((1.0 - (((x_2_9978 - 74) as f64) / 40.0)), 0, 1) * 0.3)), 0, 1); t12.set(t13, t14); };
                        self.g_CGC_6496.r().set(i_3_9976, (q_2_9996 * 0.9));;
                    }
                    let _ = self.g_CGL_6497.r().push((i_3_9976 as f64));
                }
                x_2_9978 = x_2_9978 + 1;
            }
            y_7159 = y_7159 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[106.0, 51.0, 13.0], [84.0, 58.0, 11.0], [119.0, 46.0, 9.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut z_7176: [f64; 3] = b0_;         x_3_9979 = z_7176[0];;
        'l7: while ((x_3_9979 < (z_7176[0] + z_7176[2])) && (x_3_9979 < 128.0)) {
            a_4_9994 = ((i32f((self.f_n2_946_0((x_3_9979 * 0.5), z_7176[1]) * 3.0)) | i32i(0)) + 1);;
            u_4_9989 = ((x_3_9979 - z_7176[0]) / z_7176[2]);;
            if ((u_4_9989 < 0.12) || (u_4_9989 > 0.88)) {
                a_4_9994 = 1;;
            }
            j_3_9974 = 0;;
            'l8: while (j_3_9974 < a_4_9994) {
                i_4_9977 = (((z_7176[1] + (j_3_9974 as f64)) * 128.0) + x_3_9979);;
                self.g_CGT_6493.r().setif(i_4_9977, 2);;
                { let t18 = self.g_CGA_6494.get(); let t19 = i_4_9977; let t20 = { let t15 = self.g_CGC_6496.get(); let t16 = i_4_9977; let t17 = (if (j_3_9974 != 0) { 0.5 } else { 0.92 }); t15.setf(t16, t17); t17 }; t18.setf(t19, t20); };
                self.g_CGB_6495.r().setf(i_4_9977, (if (j_3_9974 != 0) { 0.35 } else { 0.7 }));;
                j_3_9974 = j_3_9974 + 1;
            }
            x_3_9979 = x_3_9979 + 1.0;
        }
 });
    }

    fn f_place_950(&self) {
        let mut x_6657: i64 = 0;
        let mut y_6658: i64 = 0;
        let mut i_6659: i64 = 0;
        let mut d_6660: f64 = f64::NAN;
        let mut u_6661: f64 = f64::NAN;
        let mut v_6662: f64 = f64::NAN;
        let mut a_6663: f64 = f64::NAN;
        let mut b_6664: f64 = f64::NAN;
        let mut f_6665: f64 = f64::NAN;
        let mut x_2_9705: i64 = 0;
        let mut x_3_9706: i64 = 0;
        let mut x_4_9707: i64 = 0;
        let mut x_5_9708: i64 = 0;
        let mut y_2_9709: i64 = 0;
        let mut y_3_9710: i64 = 0;
        let mut y_4_9711: i64 = 0;
        let mut v_3_9714: f64 = f64::NAN;
        let mut v_4_9715: f64 = f64::NAN;
        let mut u_3_9717: i64 = 0;
        let mut u_4_9718: f64 = f64::NAN;
        let mut a_2_9719: f64 = f64::NAN;
        let mut a_3_9720: f64 = f64::NAN;
        let mut a_4_9721: f64 = f64::NAN;
        let mut a_6_9723: f64 = f64::NAN;
        let mut b_2_9724: f64 = f64::NAN;
        let mut d_3_9728: f64 = f64::NAN;
        if self.g_VT_6480.get().some() {
            return;
        }
        self.g_VT_6480.set(Ta::<f32>::new(8192.0));;
        self.g_VR_6481.set(Ta::<f32>::new(8192.0));;
        self.g_VH_6482.set(Ta::<f32>::new(8192.0));;
        self.g_GB_6483.set(Ta::<f32>::new(8192.0));;
        self.g_TC9_6484.set(Ta::<f32>::new(8192.0));;
        self.g_PTU_6488.set(Ta::<f32>::new(8192.0));;
        self.g_PTN_6489.set(Ta::<f32>::new(8192.0));;
        self.g_DIGR_6490.set(Ta::<f32>::new(128.0));;
        self.g_DIGD_6491.set(Ta::<f32>::new(128.0));;
        self.g_QP_6485.set(Arr::<[f64; 4]>::of(vec![]));;
        self.g_HP_6486.set(Arr::<[f64; 4]>::of(vec![]));;
        self.g_RP_6487.set(Arr::<[f64; 4]>::of(vec![]));;
        x_6657 = 0;;
        'l1: while (x_6657 < 128) {
            self.g_DIGR_6490.r().set(x_6657, (m::exp((-(m::sq((((x_6657 - 25) as f64) / 8.0))))) + m::exp((-(m::sq((((x_6657 - 74) as f64) / 8.5)))))));;
            self.g_DIGD_6491.r().set(x_6657, (m::exp((-(m::pow((((x_6657 - 77) as f64) / 15.0), 4.0)))) + (0.8 * m::exp((-(m::pow((((x_6657 - 16) as f64) / 13.0), 4.0)))))));;
            x_6657 = x_6657 + 1;
        }
        y_6658 = 22;;
        'l2: while (y_6658 < 64) {
            x_2_9705 = 0;;
            'l3: while (x_2_9705 < 128) {
                i_6659 = ((y_6658 * 128) + x_2_9705);;
                v_6662 = (((y_6658 - 22) as f64) / ((64 - 22) as f64));;
                u_6661 = ((((x_2_9705 - 62) as f64) / (0.2 + v_6662)) * 0.03);;
                a_6663 = (m::log((1.0 + (v_6662 * 10.0))) * 2.6);;
                b_6664 = ((self.f_n2_946_0(((u_6661 * 1.1) + 20.0), (a_6663 * 1.3)) * 0.8) + (self.f_n2_946_0(((u_6661 * 3.0) + 3.0), ((a_6663 * 2.6) + 9.0)) * 0.2));;
                { let t0 = self.g_VT_6480.get(); let t1 = i_6659; let t2 = self.f_clamp_2_0((0.5 + ((b_6664 - 0.5) * 2.1)), 0, 1); t0.set(t1, t2); };
                { let t3 = self.g_VH_6482.get(); let t4 = i_6659; let t5 = self.f_clamp_2_1((0.92 - (v_6662 * 1.7)), 0.08, 0.92); t3.set(t4, t5); };
                f_6665 = ((26.0 + (16.0 * m::sin(((v_6662 * 5.2) + 0.4)))) + (v_6662 * 6.0));;
                self.g_VR_6481.r().set(i_6659, (m::abs(((x_2_9705 as f64) - f_6665)) / (0.6 + (v_6662 * 3.4))));;
                a_2_9719 = (((x_2_9705 - 49) as f64) / 15.0);;
                b_2_9724 = (((y_6658 as f64) - 45.5) / 6.4);;
                { let t6 = self.g_GB_6483.get(); let t7 = i_6659; let t8 = self.f_clamp_2_0((((1.18 - m::sqrt(((a_2_9719 * a_2_9719) + (b_2_9724 * b_2_9724)))) + ((self.f_n2_946_0(((x_2_9705 as f64) * 0.22), (((y_6658 as f64) * 0.3) + 14.0)) - 0.5) * 0.5)) * 1.6), 0, 1); t6.set(t7, t8); };
                a_3_9720 = (((x_2_9705 - 57) as f64) / (3.2 + (((y_6658 - 22) as f64) * 0.42)));;
                self.g_PTU_6488.r().set(i_6659, ((m::exp(((-a_3_9720) * a_3_9720)) * 0.85) + (0.3 * m::exp((((-a_3_9720) * a_3_9720) / 7.0)))));;
                a_4_9721 = (((x_2_9705 - 65) as f64) / (2.6 + (((y_6658 - 22) as f64) * 0.24)));;
                self.g_PTN_6489.r().set(i_6659, (m::exp(((-a_4_9721) * a_4_9721)) + (0.25 * m::exp((((-a_4_9721) * a_4_9721) / 6.0)))));;
                x_2_9705 = x_2_9705 + 1;
            }
            y_6658 = y_6658 + 1;
        }
        x_3_9706 = 0;;
        'l4: while (x_3_9706 < 44) {
            u_3_9717 = (x_3_9706 - 18);;
            d_6660 = (if (u_3_9717 < 0) { (((-u_3_9717) as f64) * 0.82) } else { (if (u_3_9717 < 7) { ((u_3_9717 as f64) * 0.95) } else { (6.6 + (((u_3_9717 - 7) as f64) * 0.52)) }) });;
            v_3_9714 = ((13.4 + d_6660) + ((self.f_n2_946_1(((x_3_9706 as f64) * 0.45), 30) - 0.5) * 2.2));;
            y_2_9709 = i64f(m::round(v_3_9714));;
            'l5: while (y_2_9709 < 34) {
                a_6_9723 = (((u_3_9717 as f64) + (((y_2_9709 - 15) as f64) * 0.16)) + ((self.f_n2_946_0(((x_3_9706 as f64) * 0.3), (((y_2_9709 as f64) * 0.5) + 40.0)) - 0.5) * 5.0));;
                let _ = self.g_QP_6485.get().push([(((y_2_9709 * 128) + x_3_9706) as f64), ((if (a_6_9723 < 0.0) { 0 } else { 1 }) as f64), self.f_clamp_2_0(((((y_2_9709 - 25) as f64) - ((self.f_n2_946_0(((x_3_9706 as f64) * 0.4), (((y_2_9709 as f64) * 0.3) + 3.0)) - 0.5) * 9.0)) / 3.0), 0, 1), self.f_clamp_2_0((((y_2_9709 - 24) as f64) / 10.0), 0, 1)]);
                y_2_9709 = y_2_9709 + 1;
            }
            x_3_9706 = x_3_9706 + 1;
        }
        self.f_horn_951(47, 20, 30, 3.6, 5.2, 0.7, 60);
        self.f_horn_951(55, 24, 30, 2.4, 3.0, 0.7, 72);
        x_4_9707 = 0;;
        'l6: while (x_4_9707 < 48) {
            v_4_9715 = self.f_ridge_949(x_4_9707);;
            y_3_9710 = i64f(m::round(v_4_9715));;
            'l7: while (y_3_9710 < 64) {
                d_3_9728 = ((y_3_9710 as f64) - v_4_9715);;
                u_4_9718 = (self.f_ridge_949((x_4_9707 + 2)) - self.f_ridge_949((x_4_9707 - 2)));;
                let _ = self.g_RP_6487.get().push([(((y_3_9710 * 128) + x_4_9707) as f64), self.f_clamp_2_0((((0.72 + (u_4_9718 * 0.12)) - (d_3_9728 * 0.045)) + ((self.f_n2_946_0((((x_4_9707 as f64) * 0.28) + (d_3_9728 * 0.3)), (((y_3_9710 as f64) * 0.24) + 11.0)) - 0.5) * 0.9)), 0, 1), self.f_clamp_2_0((d_3_9728 / 20.0), 0, 1), d_3_9728]);
                y_3_9710 = y_3_9710 + 1;
            }
            x_4_9707 = x_4_9707 + 1;
        }
        y_4_9711 = 0;;
        'l8: while (y_4_9711 < 64) {
            x_5_9708 = 0;;
            'l9: while (x_5_9708 < 128) {
                { let t9 = self.g_TC9_6484.get(); let t10 = ((y_4_9711 * 128) + x_5_9708); let t11 = self.f_clamp_2_0((0.5 + ((((self.f_n2_946_0(((x_5_9708 as f64) * 0.15), (((y_4_9711 as f64) * 0.4) + 3.0)) * 0.7) + (self.f_n2_946_0((((x_5_9708 as f64) * 0.4) + 5.0), ((y_4_9711 as f64) * 0.8)) * 0.3)) - 0.5) * 1.4)), 0, 1); t9.set(t10, t11); };
                x_5_9708 = x_5_9708 + 1;
            }
            y_4_9711 = y_4_9711 + 1;
        }
        self.f_crag9_998();
    }

    fn f_fbm_947(&self, x_6647: f64, y_6648: f64, p_6649: i64) -> f64 {
        return (((self.f_pn_945_0(x_6647, y_6648, p_6649) * 0.56) + (self.f_pn_945_0(((x_6647 * 2.0) + 7.0), ((y_6648 * 2.0) + 3.0), (p_6649 * 2)) * 0.29)) + (self.f_pn_945_0(((x_6647 * 4.0) + 3.0), ((y_6648 * 4.0) + 9.0), (if ((p_6649 * 4) > 64) { 64 } else { (p_6649 * 4) })) * 0.15));
    }

    fn f_cmap_962(&self, w_6841: i64, h_6842: i64) -> R<S18> {
        return R::new(S18 { w_: Cell::new((w_6841 as f64)), h_: Cell::new((h_6842 as f64)), d_: JC::new((Ta::<f32>::new(((w_6841 * h_6842) as f64))).fill(-1.0, f64::NAN, f64::NAN)), v_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(((w_6841 * h_6842) as f64)), Ta::<f32>::new(((w_6841 * h_6842) as f64)), Ta::<f32>::new(((w_6841 * h_6842) as f64))])) });
    }

    fn f_sheet_964(&self, f_6868: &FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + '_>) -> R<S18> {
        let mut m_6869: R<S18> = <R<S18>>::u();
        let mut x_6870: i64 = 0;
        let mut y_6871: i64 = 0;
        let mut i_6872: i64 = 0;
        let mut q_6873: [f64; 2] = <[f64; 2]>::u();
        let mut j_6874: i64 = 0;
        m_6869 = self.f_cmap_962(192, 27);
        y_6871 = 0;;
        'l1: while (y_6871 < 27) {
            x_6870 = 0;;
            'l2: while (x_6870 < 192) {
                i_6872 = ((y_6871 * 192) + x_6870);;
                q_6873 = (f_6868.f())(self, (x_6870 as f64), (y_6871 as f64));;
                { let t0 = m_6869.d_.get(); let t1 = i_6872; let t2 = self.f_clamp_2_0(q_6873[0], (-1), 1); t0.set(t1, t2); };
                j_6874 = 0;;
                'l3: while (j_6874 < 3) {
                    { let t3 = (m_6869.v_.r().get(j_6874)); let t4 = i_6872; let t5 = self.f_clamp_2_1((q_6873[1] + (if (j_6874 == 1) { ((((y_6871 as f64) / 27.0) - 0.4) * 0.5) } else { 0.0 })), 0.02, 0.99); t3.set(t4, t5); };
                    j_6874 = j_6874 + 1;
                }
                x_6870 = x_6870 + 1;
            }
            y_6871 = y_6871 + 1;
        }
        return m_6869.clone();
    }

    fn f_smooth01_150_0(&self, p_1389: i64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 as f64) - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_mass_963(&self, m_6843: &R<S18>, E_6844: &Arr<[f64; 4]>, base_6845: f64, sd_6846: i64, wr_6847: f64, sf_6848: f64, wv_6849: f64) -> R<S18> {
        let mut w_6850: f64 = f64::NAN;
        let mut h_6851: f64 = f64::NAN;
        let mut n_6852: f64 = f64::NAN;
        let mut z_6853: Ta<f32> = <Ta<f32>>::u();
        let mut e_6854: Ta<f32> = <Ta<f32>>::u();
        let mut x_6855: i64 = 0;
        let mut y_6856: i64 = 0;
        let mut i_6857: f64 = f64::NAN;
        let mut j_6858: i64 = 0;
        let mut l_6859: i64 = 0;
        let mut p_6860: [f64; 4] = <[f64; 4]>::u();
        let mut u_6861: f64 = f64::NAN;
        let mut v_6862: f64 = f64::NAN;
        let mut r_6863: f64 = f64::NAN;
        let mut a_6864: f64 = f64::NAN;
        let mut b_6865: f64 = f64::NAN;
        let mut q_6866: f64 = f64::NAN;
        let mut z2_6867: Ta<f32> = <Ta<f32>>::u();
        let mut y_2_9838: i64 = 0;
        let mut y_3_9839: i64 = 0;
        let mut x_3_9841: i64 = 0;
        let mut x_4_9842: i64 = 0;
        let mut a_3_9844: f64 = f64::NAN;
        let mut b_3_9846: f64 = f64::NAN;
        let mut i_3_9848: f64 = f64::NAN;
        let mut i_4_9849: f64 = f64::NAN;
        let mut j_3_9851: i64 = 0;
        let mut u_3_9854: f64 = f64::NAN;
        let mut v_3_9856: f64 = f64::NAN;
        let mut r_2_9857: f64 = f64::NAN;
        let mut r_4_9859: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9861: f64 = f64::NAN;
        let mut q_4_9862: f64 = f64::NAN;
        w_6850 = m_6843.w_.get();
        h_6851 = m_6843.h_.get();
        n_6852 = (w_6850 * h_6851);
        z_6853 = Ta::<f32>::new(n_6852);
        e_6854 = Ta::<f32>::new(n_6852);
        y_6856 = 0;;
        'l1: while ((y_6856 as f64) < h_6851) {
            x_6855 = 0;;
            'l2: while ((x_6855 as f64) < w_6850) {
                a_6864 = (((x_6855 as f64) + ((self.f_fbm_947((((x_6855 as f64) * 0.17) + (sd_6846 as f64)), (((y_6856 as f64) * 0.19) + (sd_6846 as f64)), 64) - 0.5) * wr_6847)) + (((self.f_n2_946_0((((x_6855 as f64) * 0.42) + (sd_6846 as f64)), ((y_6856 as f64) * 0.46)) - 0.5) * wr_6847) * 0.42));;
                b_6865 = ((y_6856 as f64) + (((self.f_fbm_947(((((x_6855 as f64) * 0.15) + 9.0) + (sd_6846 as f64)), (((y_6856 as f64) * 0.2) + 5.0), 64) - 0.5) * wr_6847) * 0.7));;
                i_6857 = (((y_6856 as f64) * w_6850) + (x_6855 as f64));;
                e_6854.setif(i_6857, (-1));;
                j_6858 = 0;;
                'l3: while (j_6858 < E_6844.len()) {
                    p_6860 = E_6844.get(j_6858);;
                    u_6861 = (a_6864 - p_6860[0]);;
                    if (u_6861 > (w_6850 / 2.0)) {
                        u_6861 = (u_6861 - w_6850);;
                    }
                    if (u_6861 < ((-w_6850) / 2.0)) {
                        u_6861 = (u_6861 + w_6850);;
                    }
                    u_6861 = (u_6861 / p_6860[2]);;
                    v_6862 = ((b_6865 - p_6860[1]) / p_6860[3]);;
                    r_6863 = ((u_6861 * u_6861) + (v_6862 * v_6862));;
                    if (r_6863 < 1.0) {
                        q_6866 = (m::sqrt((1.0 - r_6863)) * m::min(p_6860[2], p_6860[3]));;
                        if (q_6866 > z_6853.getf(i_6857)) {
                            z_6853.setf(i_6857, q_6866);;
                        }
                    }
                    r_2_9857 = (((1.0 - m::sqrt(r_6863)) * m::min(p_6860[2], p_6860[3])) * sf_6848);;
                    if (r_2_9857 > e_6854.getf(i_6857)) {
                        e_6854.setf(i_6857, r_2_9857);;
                    }
                    j_6858 = j_6858 + 1;
                }
                q_3_9861 = (((base_6845 - (y_6856 as f64)) + ((self.f_n2_946_1((((x_6855 as f64) * 0.12) + (sd_6846 as f64)), 3) - 0.5) * 1.4)) * 0.9);;
                if (q_3_9861 < e_6854.getf(i_6857)) {
                    e_6854.setf(i_6857, q_3_9861);;
                }
                x_6855 = x_6855 + 1;
            }
            y_6856 = y_6856 + 1;
        }
        l_6859 = 0;;
        'l4: while (l_6859 < 2) {
            z2_6867 = Ta::<f32>::new(n_6852);
            y_2_9838 = 0;;
            'l5: while ((y_2_9838 as f64) < h_6851) {
                x_3_9841 = 0;;
                'l6: while ((x_3_9841 as f64) < w_6850) {
                    i_3_9848 = (((y_2_9838 as f64) * w_6850) + (x_3_9841 as f64));;
                    z2_6867.setf(i_3_9848, ((((((z_6853.getf(i_3_9848) * 2.0) + z_6853.getf((((y_2_9838 as f64) * w_6850) + (((x_3_9841 + 1) as f64) % w_6850)))) + z_6853.getf((((y_2_9838 as f64) * w_6850) + ((((x_3_9841 as f64) + w_6850) - 1.0) % w_6850)))) + z_6853.getf(((m::min((h_6851 - 1.0), ((y_2_9838 + 1) as f64)) * w_6850) + (x_3_9841 as f64)))) + z_6853.getf((((0.max((y_2_9838 - 1)) as f64) * w_6850) + (x_3_9841 as f64)))) / 6.0));;
                    x_3_9841 = x_3_9841 + 1;
                }
                y_2_9838 = y_2_9838 + 1;
            }
            z_6853 = z2_6867.clone();;
            l_6859 = l_6859 + 1;
        }
        y_3_9839 = 0;;
        'l7: while ((y_3_9839 as f64) < h_6851) {
            x_4_9842 = 0;;
            'l8: while ((x_4_9842 as f64) < w_6850) {
                'c8: {
                    i_4_9849 = (((y_3_9839 as f64) * w_6850) + (x_4_9842 as f64));;
                    if (e_6854.getf(i_4_9849) <= m_6843.d_.r().getf(i_4_9849)) {
                        break 'c8;
                    }
                    m_6843.d_.r().setf(i_4_9849, m::min(1.0, e_6854.getf(i_4_9849)));;
                    u_3_9854 = (z_6853.getf((((y_3_9839 as f64) * w_6850) + ((((x_4_9842 as f64) + w_6850) - 1.0) % w_6850))) - z_6853.getf((((y_3_9839 as f64) * w_6850) + (((x_4_9842 + 1) as f64) % w_6850))));;
                    v_3_9856 = (z_6853.getf((((0.max((y_3_9839 - 1)) as f64) * w_6850) + (x_4_9842 as f64))) - z_6853.getf(((m::min((h_6851 - 1.0), ((y_3_9839 + 1) as f64)) * w_6850) + (x_4_9842 as f64))));;
                    q_4_9862 = m::sqrt((((u_3_9854 * u_3_9854) + (v_3_9856 * v_3_9856)) + 1.7));;
                    u_3_9854 = (u_3_9854 / q_4_9862);;
                    v_3_9856 = (v_3_9856 / q_4_9862);;
                    a_3_9844 = (1.3 / q_4_9862);;
                    j_3_9851 = 0;;
                    'l9: while (j_3_9851 < 3) {
                        r_4_9859 = self.g_LD_6518.get(j_3_9851);;
                        b_3_9846 = ((0.38 + (0.62 * (((u_3_9854 * r_4_9859[0]) + (v_3_9856 * r_4_9859[1])) + ((a_3_9844 * r_4_9859[2]) * 0.7)))) + ((self.f_fbm_947((((x_4_9842 as f64) * 0.09) + (sd_6846 as f64)), ((y_3_9839 as f64) * 0.12), 64) - 0.5) * 0.16));;
                        b_3_9846 = (b_3_9846 - ((if (j_3_9851 == 1) { 0.12 } else { 0.44 }) * self.f_smooth01_150_0(y_3_9839, (base_6845 - { let t0 = wv_6849; if tr(t0) { t0 } else { 7.0 } }), base_6845)));;
                        { let t1 = (m_6843.v_.r().get(j_3_9851)); let t2 = i_4_9849; let t3 = self.f_clamp_2_1(b_3_9846, 0.02, 0.99); t1.setf(t2, t3); };
                        j_3_9851 = j_3_9851 + 1;
                    }
                }
                x_4_9842 = x_4_9842 + 1;
            }
            y_3_9839 = y_3_9839 + 1;
        }
        return m_6843.clone();
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_deck_968(&self, sx_6885: i64, sy_6886: f64, sl_6887: f64, lo_6888: f64, g_6889: f64, sd_6890: i64, hem_6891: f64, hr_6892: f64) -> FnV<dyn Fn(&W, f64, f64) -> [f64; 2] + 'static> {
        return { let sl_6887 = sl_6887.clone(); let sx_6885 = sx_6885.clone(); let sd_6890 = sd_6890.clone(); let sy_6886 = sy_6886.clone(); let hem_6891 = hem_6891.clone(); let hr_6892 = hr_6892.clone(); let lo_6888 = lo_6888.clone(); let g_6889 = g_6889.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6893: f64 = a0_; let mut y_6894: f64 = a1_;         let mut a_6895: f64 = f64::NAN;
        let mut h_6896: f64 = f64::NAN;
        a_6895 = ((w_.f_pn_945_0(((((x_6893 - (y_6894 * sl_6887)) * (sx_6885 as f64)) / 192.0) + (sd_6890 as f64)), ((y_6894 * sy_6886) + (sd_6890 as f64)), sx_6885) * 0.62) + (w_.f_pn_945_0((((((x_6893 - (y_6894 * sl_6887)) * (sx_6885 as f64)) * 3.0) / 192.0) + 5.0), (((y_6894 * sy_6886) * 2.1) + (sd_6890 as f64)), (sx_6885 * 3)) * 0.38));
        h_6896 = ((hem_6891 + (((w_.f_pn_945_1(((x_6893 * 6.0) / 192.0), sd_6890, 6) - 0.5) * hr_6892) * 2.0)) + (((w_.f_pn_945_1(((x_6893 * 24.0) / 192.0), (sd_6890 + 4), 24) - 0.5) * hr_6892) * 0.8));
        return [((h_6896 - y_6894) * 0.55), ((lo_6888 + ((a_6895 - 0.5) * g_6889)) - (0.14 * w_.f_smooth01_150_1(y_6894, (h_6896 - 6.0), h_6896)))];
 } }); FnV::of(r_) };
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_skies9_965(&self) {
        if (self.g_CM_6517.len() != 0) {
            return;
        }
        {  let t0 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6876: f64 = a0_; let mut y_6877: f64 = a1_;         let mut a_6878: f64 = f64::NAN;
        let mut e_6879: f64 = f64::NAN;
        a_6878 = w_.f_fbm_947((((x_6876 - (y_6877 * 2.2)) * 8.0) / 192.0), ((y_6877 * 0.3) + 5.0), 8);
        e_6879 = m::min(m::min(1.0, (y_6877 / 5.0)), ((19.0 - y_6877) / 6.0));
        return [((((a_6878 - 0.6) * 3.0) * e_6879) - (1.0 - e_6879)), 0.8];
 } }); FnV::of(r_) }); self.g_CM_6517.set(0, t0); };
        {  let t1 = self.f_mass_963(&self.f_mass_963(&self.f_cmap_962(192, 27), &Arr::<[f64; 4]>::of(vec![[82.0, 13.0, 17.0, 6.0], [76.0, 8.0, 10.0, 6.4], [90.0, 10.0, 9.0, 5.0], [66.0, 14.0, 9.0, 3.4], [100.0, 14.0, 8.0, 2.8]]), 16.4, 11, 5.0, 0.8, f64::NAN), &Arr::<[f64; 4]>::of(vec![[4.0, 9.0, 16.0, 3.6], [12.0, 6.4, 9.0, 4.0], [176.0, 10.6, 12.0, 2.4]]), 11.4, 23, 4.6, 0.8, f64::NAN); self.g_CM_6517.set(1, t1); };
        {  let t2 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6880: f64 = a0_; let mut y_6881: f64 = a1_;         let mut q_6882: f64 = f64::NAN;
        let mut a_6883: f64 = f64::NAN;
        let mut e_6884: f64 = f64::NAN;
        q_6882 = (x_6880 - (y_6881 * 3.0));
        a_6883 = ((w_.f_pn_945_0(((q_6882 * 5.0) / 192.0), ((y_6881 * 0.3) + 7.0), 5) * 0.62) + (w_.f_pn_945_0((((q_6882 * 15.0) / 192.0) + 3.0), (y_6881 * 0.7), 15) * 0.38));
        e_6884 = m::min(1.0, ((20.0 - y_6881) / 7.0));
        return [((((a_6883 - 0.55) * 4.4) * e_6884) - (1.0 - e_6884)), (0.55 + ((a_6883 - 0.5) * 1.3))];
 } }); FnV::of(r_) }); self.g_CM_6517.set(2, t2); };
        {  let t3 = self.f_sheet_964(&self.f_deck_968(4, 0.26, 1.6, 0.56, 0.9, 5, 16.6, 1.3)); self.g_CM_6517.set(3, t3); };
        {  let t4 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6897: f64 = a0_; let mut y_6898: f64 = a1_;         return [0.5, 0.7];
 } }); FnV::of(r_) }); self.g_CM_6517.set(4, t4); };
        {  let t5 = self.f_sheet_964(&self.f_deck_968(5, 0.2, (-1.2), 0.46, 0.95, 21, 15.0, 2.6)); self.g_CM_6517.set(5, t5); };
        {  let t6 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6899: f64 = a0_; let mut y_6900: f64 = a1_;         let mut a_6901: f64 = f64::NAN;
        let mut b_6902: f64 = f64::NAN;
        a_6901 = w_.f_pn_945_0(((x_6899 * 6.0) / 192.0), ((y_6900 * 0.09) + 3.0), 6);
        b_6902 = w_.f_pn_945_0((((x_6899 * 17.0) / 192.0) + 2.0), ((y_6900 * 0.07) + 8.0), 17);
        return [1.0, (((0.4 + ((a_6901 - 0.5) * 0.8)) + ((b_6902 - 0.5) * 0.26)) + (0.24 * w_.f_smooth01_150_2(y_6900, 14, 25)))];
 } }); FnV::of(r_) }); self.g_CM_6517.set(6, t6); };
        {  let t7 = self.f_mass_963(&self.f_cmap_962(192, 27), &Arr::<[f64; 4]>::of(vec![[80.0, 8.0, 26.0, 7.0], [70.0, 4.0, 12.0, 7.0], [92.0, 3.0, 14.0, 7.0], [104.0, 8.0, 13.0, 5.0], [57.0, 10.0, 11.0, 3.4]]), 13.6, 31, 6.0, 0.7, 7.0); self.g_CM_6517.set(7, t7); };
        {  let t8 = self.f_sheet_964(&self.f_deck_968(3, 0.3, 2.4, 0.44, 0.9, 33, 20.0, 1.8)); self.g_CM_6517.set(8, t8); };
        {  let t9 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6903: f64 = a0_; let mut y_6904: f64 = a1_;         let mut a_6905: f64 = f64::NAN;
        a_6905 = ((w_.f_pn_945_0(((((x_6903 - (y_6904 * 2.6)) * 3.0) / 192.0) + 2.0), ((y_6904 * 0.13) + 47.0), 3) * 0.66) + (w_.f_pn_945_0(((((x_6903 - (y_6904 * 2.6)) * 9.0) / 192.0) + 2.0), ((y_6904 * 0.3) + 40.0), 9) * 0.34));
        return [1.0, (0.6 + ((a_6905 - 0.5) * 0.8))];
 } }); FnV::of(r_) }); self.g_CM_6517.set(9, t9); };
        {  let t10 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6906: f64 = a0_; let mut y_6907: f64 = a1_;         let mut a_6908: f64 = f64::NAN;
        let mut e_6909: f64 = f64::NAN;
        a_6908 = ((w_.f_pn_945_0((((x_6906 * 4.0) / 192.0) + 1.0), ((y_6907 * 0.5) + 3.0), 4) * 0.7) + (w_.f_pn_945_0(((x_6906 * 12.0) / 192.0), (y_6907 * 0.9), 12) * 0.3));
        e_6909 = (1.0 - (m::abs((y_6907 - 18.5)) / 3.4));
        return [((((a_6908 - 0.55) * 4.0) * e_6909) - m::max(0.0, (1.0 - (e_6909 * 2.0)))), 0.5];
 } }); FnV::of(r_) }); self.g_CM_6517.set(10, t10); };
        {  let t11 = self.f_sheet_964(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> [f64; 2]> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> [f64; 2] { { let mut x_6910: f64 = a0_; let mut y_6911: f64 = a1_;         let mut hem_6912: f64 = f64::NAN;
        let mut u_6913: f64 = f64::NAN;
        let mut a_6914: f64 = f64::NAN;
        hem_6912 = (((17.0 + (6.0 * w_.f_smooth01_150_2(m::abs((((x_6910 + 160.0) % 192.0) - 96.0)), 20, 90))) + ((w_.f_pn_945_1(((x_6910 * 32.0) / 192.0), 2, 32) - 0.5) * 2.6)) + ((w_.f_pn_945_1(((x_6910 * 12.0) / 192.0), 5, 12) - 0.5) * 3.0));
        u_6913 = ((y_6911 - (11.0 * m::sin((((x_6910 * 6.283185307179586) / 192.0) + 1.0)))) + ((w_.f_pn_945_0(((x_6910 * 4.0) / 192.0), (y_6911 * 0.12), 4) - 0.5) * 12.0));
        a_6914 = ((w_.f_pn_945_0((((x_6910 * 4.0) / 192.0) + 3.0), (u_6913 * 0.15), 4) * 0.68) + (w_.f_pn_945_0((((x_6910 * 12.0) / 192.0) + 3.0), ((u_6913 * 0.32) + 5.0), 12) * 0.32));
        return [((hem_6912 - y_6911) * 0.6), ((0.46 + ((a_6914 - 0.5) * 1.25)) - (0.2 * w_.f_smooth01_150_1(y_6911, (hem_6912 - 6.0), hem_6912)))];
 } }); FnV::of(r_) }); self.g_CM_6517.set(11, t11); };
        self.g_IB_6519.set(Arr::<R<S18>>::of(vec![self.f_mass_963(&self.f_cmap_962(256, 9), &Arr::<[f64; 4]>::of(vec![[20.0, 5.0, 22.0, 2.2], [30.0, 4.0, 10.0, 2.6], [72.0, 5.0, 18.0, 1.9], [116.0, 5.0, 24.0, 2.4], [122.0, 3.6, 10.0, 2.6], [168.0, 5.0, 17.0, 2.0], [212.0, 5.0, 23.0, 2.3], [202.0, 4.0, 9.0, 2.6]]), 6.4, 3, 2.4, 0.9, 3.0), self.f_mass_963(&self.f_cmap_962(256, 13), &Arr::<[f64; 4]>::of(vec![[24.0, 8.0, 27.0, 3.8], [14.0, 6.0, 12.0, 4.4], [86.0, 8.0, 23.0, 3.0], [96.0, 6.6, 10.0, 3.6], [150.0, 8.0, 30.0, 4.0], [160.0, 5.4, 14.0, 4.4], [218.0, 8.0, 25.0, 3.2], [207.0, 6.6, 10.0, 3.8]]), 10.0, 9, 3.4, 0.9, 5.0), self.f_mass_963(&self.f_cmap_962(256, 18), &Arr::<[f64; 4]>::of(vec![[30.0, 11.0, 30.0, 4.6], [44.0, 8.0, 13.0, 5.4], [16.0, 9.6, 10.0, 4.0], [124.0, 11.0, 25.0, 4.0], [112.0, 8.6, 11.0, 4.8], [206.0, 11.0, 31.0, 5.0], [222.0, 8.0, 14.0, 5.4], [190.0, 9.6, 11.0, 4.0]]), 14.0, 17, 4.6, 0.9, 7.0)]));;
    }

    fn f_smooth01_150_3(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_swells_952(&self, n_6674: i64, rough_6675: i64, r_6676: &RngF) -> Ta<f32> {
        let mut h_6677: Ta<f32> = <Ta<f32>>::u();
        let mut x_6678: i64 = 0;
        let mut i_6679: i64 = 0;
        let mut q_6680: f64 = f64::NAN;
        let mut L_6681: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut a_6682: f64 = f64::NAN;
        let mut s_6683: f64 = f64::NAN;
        let mut t_6684: f64 = f64::NAN;
        let mut q_3_9735: f64 = f64::NAN;
        let mut q_4_9736: i64 = 0;
        h_6677 = Ta::<f32>::new(256.0);
        L_6681 = Arr::<[f64; 3]>::of(vec![]);
        a_6682 = 0.0;
        s_6683 = vg(&self.g_SS_6501, n_6674);
        'l1: while (a_6682 < (256.0 - (12.0 * s_6683))) {
            q_6680 = ((((if (rough_6675 != 0) { 20 } else { 26 }) as f64) * s_6683) * (0.8 + (r_6676.clone().next() * 1.3)));;
            let _ = L_6681.clone().push([a_6682, (q_6680 * 1.35), (0.35 + (r_6676.clone().next() * 0.65))]);
            a_6682 = (a_6682 + (q_6680 * (0.8 + (r_6676.clone().next() * 0.25))));;
        }
        x_6678 = 0;;
        'l2: while (x_6678 < 256) {
            i_6679 = 0;;
            'l3: while (i_6679 < L_6681.len()) {
                'c3: {
                    t_6684 = ((((((x_6678 as f64) - L_6681.at(i_6679)[0]) % 256.0) + 256.0) % 256.0) / L_6681.at(i_6679)[1]);;
                    if (t_6684 >= 1.0) {
                        break 'c3;
                    }
                    q_3_9735 = (if (rough_6675 != 0) { (if (t_6684 < 0.76) { m::pow((t_6684 / 0.76), 1.9) } else { m::pow((1.0 - ((t_6684 - 0.76) / 0.24)), 0.8) }) } else { (if (t_6684 < 0.66) { self.f_smooth01_150_3(t_6684, 0, 0.7) } else { (1.0 - m::pow(((t_6684 - 0.66) / 0.34), 1.7)) }) });;
                    q_3_9735 = (q_3_9735 * L_6681.at(i_6679)[2]);;
                    if (q_3_9735 > h_6677.get(x_6678)) {
                        h_6677.set(x_6678, q_3_9735);;
                    }
                }
                i_6679 = i_6679 + 1;
            }
            q_4_9736 = 64.min(i64f(m::round((256.0 / (7.0 * s_6683)))));;
            { let t0 = x_6678; let t1 = ((((h_6677.get(x_6678) * 0.8) + (self.f_pn_945_1((((x_6678 * 8) as f64) / 256.0), ((n_6674 * 3) + 1), 8) * 0.16)) + ((self.f_pn_945_1((((x_6678 * q_4_9736) as f64) / 256.0), (n_6674 + 20), q_4_9736) - 0.4) * (if (rough_6675 != 0) { 0.2 } else { 0.3 }))) + (((self.f_pn_945_1((((x_6678 * 64) as f64) / 256.0), (n_6674 + 30), 64) - 0.5) * 0.14) * m::min(1.0, (1.6 / s_6683)))); h_6677.set(t0, t1); };
            x_6678 = x_6678 + 1;
        }
        return h_6677.clone();
    }

    fn f_sea9_953(&self) {
        let mut n_6685: i64 = 0;
        let mut m_6686: i64 = 0;
        let mut x_6687: i64 = 0;
        let mut d_6688: i64 = 0;
        let mut r_6689: RngF = <RngF>::u();
        let mut o_6690: R<S19> = <R<S19>>::u();
        let mut s_6691: f64 = f64::NAN;
        let mut h_6692: Ta<f32> = <Ta<f32>>::u();
        let mut T_6693: Ta<f32> = <Ta<f32>>::u();
        let mut f1_6694: i64 = 0;
        let mut f2_6695: i64 = 0;
        let mut sl_6696: f64 = f64::NAN;
        let mut e_6697: f64 = f64::NAN;
        let mut q_6698: f64 = f64::NAN;
        let mut z_6699: f64 = f64::NAN;
        let mut u_6700: f64 = f64::NAN;
        let mut m_2_9741: Ta<f32> = <Ta<f32>>::u();
        let mut x_3_9748: i64 = 0;
        let mut e_2_9753: f64 = f64::NAN;
        let mut q_3_9756: i64 = 0;
        if self.g_SEA_6504.get().some() {
            return;
        }
        self.g_SEA_6504.set(Arr::<R<S19>>::of(vec![]));;
        r_6689 = RngF::of(77.0);
        n_6685 = 0;;
        'l1: while (n_6685 < 8) {
            o_6690 = R::new(S19 { h_: JC::new(Arr::<Ta<f32>>::of(vec![self.f_swells_952(n_6685, 0, &r_6689), self.f_swells_952(n_6685, 1, &r_6689)])), t_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(((256 * 22) as f64)), Ta::<f32>::new(((256 * 22) as f64))])), pk_: JC::new(Arr::<f64>::of(vec![])) });
            s_6691 = vg(&self.g_SS_6501, n_6685);
            m_6686 = 0;;
            'l2: while (m_6686 < 2) {
                h_6692 = o_6690.h_.r().get(m_6686);
                T_6693 = o_6690.t_.r().get(m_6686);
                f1_6694 = 4.max(i64f(m::round((256.0 / (26.0 * s_6691)))));
                f2_6695 = 64.min(i64f(m::round((256.0 / (9.0 * s_6691)))));
                if (f1_6694 > 64) {
                    f1_6694 = 64;;
                }
                x_6687 = 0;;
                'l3: while (x_6687 < 256) {
                    sl_6696 = (((h_6692.get(((x_6687 + 3) % 256)) - h_6692.get((((x_6687 + 256) - 3) % 256))) * (if (m_6686 != 0) { vg(&self.g_AR_6503, n_6685) } else { vg(&self.g_AC_6502, n_6685) })) / (2.0 * s_6691));;
                    d_6688 = 0;;
                    'l4: while (d_6688 < 22) {
                        z_6699 = ((d_6688 as f64) / s_6691);;
                        u_6700 = ((x_6687 as f64) + ((d_6688 as f64) * 2.6));;
                        e_6697 = ((self.f_pn_945_0(((u_6700 * (f1_6694 as f64)) / 256.0), ((z_6699 * 0.3) + ((n_6685 * 5) as f64)), f1_6694) * 0.6) + (self.f_pn_945_0((((u_6700 * (f2_6695 as f64)) / 256.0) + 3.0), ((z_6699 * 0.55) + ((n_6685 * 7) as f64)), f2_6695) * 0.4));;
                        e_2_9753 = self.f_clamp_2_0((0.5 + ((e_6697 - 0.5) * 1.9)), 0, 1);;
                        q_6698 = (z_6699 / (0.5 + ((e_2_9753 * (if (m_6686 != 0) { 3.2 } else { 4.4 })) * (0.35 + (0.65 * self.f_clamp_2_0(h_6692.get(x_6687), 0, 1))))));;
                        { let t0 = ((d_6688 * 256) + x_6687); let t1 = self.f_clamp_2_2(((((if (m_6686 != 0) { 0.98 } else { 0.97 }) - ((if (m_6686 != 0) { 0.72 } else { 0.6 }) * self.f_smooth01_150_1(q_6698, 0.1, 1.45))) + (((e_2_9753 - 0.5) * 0.24) * self.f_smooth01_150_1(q_6698, 0.7, 1.6))) + (if (m_6686 != 0) { ((self.f_clamp_2_2(sl_6696, (-2), 0.6) * 0.2) * m::exp((((-(0.max((d_6688 - 1)))) as f64) / (4.0 * s_6691)))) } else { ((self.f_clamp_2_2(sl_6696, (-1), 0.5) * 0.12) * m::exp((((-d_6688) as f64) / (3.0 * s_6691)))) })), 0, 0.99); T_6693.set(t0, t1); };
                        d_6688 = d_6688 + 1;
                    }
                    x_6687 = x_6687 + 1;
                }
                m_6686 = m_6686 + 1;
            }
            x_3_9748 = 0;;
            'l5: while (x_3_9748 < 256) {
                m_2_9741 = o_6690.h_.r().get(0);;
                q_3_9756 = i64f(m::round((10.0 * s_6691)));;
                if (((((m_2_9741.get(x_3_9748) > 0.55) && (m_2_9741.get(x_3_9748) >= m_2_9741.get(((x_3_9748 + q_3_9756) % 256)))) && (m_2_9741.get(x_3_9748) >= m_2_9741.get((((x_3_9748 + 256) - q_3_9756) % 256)))) && (m_2_9741.get(x_3_9748) >= m_2_9741.get(((x_3_9748 + 1) % 256)))) && (m_2_9741.get(x_3_9748) > m_2_9741.get((((x_3_9748 + 256) - 1) % 256)))) {
                    if (!(o_6690.pk_.r().len() != 0) || (((x_3_9748 as f64) - o_6690.pk_.r().get((o_6690.pk_.r().len() - 1))) > (16.0 * s_6691))) {
                        let _ = o_6690.pk_.r().push((x_3_9748 as f64));
                    }
                }
                x_3_9748 = x_3_9748 + 1;
            }
            let _ = self.g_SEA_6504.r().push(o_6690.clone());
            n_6685 = n_6685 + 1;
        }
    }

    fn f_fields_1037(&self, on_7521: f64) -> R<S8> {
        let mut S_7522: R<S8> = <R<S8>>::u();
        let mut i_7523: i64 = 0;
        let mut i_2_10151: i64 = 0;
        let mut i_3_10152: i64 = 0;
        S_7522 = { let t0: f64 = on_7521; let t1: Ta<f64> = Ta::<f64>::new(12.0); let t2: Ta<f64> = Ta::<f64>::new(12.0); let t3: f64 = 99.0; let t4: f64 = 0.5; let t5: Ta<f64> = Ta::<f64>::new(6.0); let t6: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t7: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t8: Ta<f64> = Ta::<f64>::new(12.0); let t9: Ta<f64> = Ta::<f64>::new(8.0); let t10: Ta<f64> = Ta::<f64>::new(3.0); let t11: f64 = 44.5; let t12: f64 = 1e-9; let t13: f64 = 1.0; let t14: f64 = 1e-9; let t15: f64 = 0.5; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = 0.5; let t25: f64 = 70.5; let t26: f64 = 1e-9; let t27: f64 = 2.5; let t28: f64 = 0.0; let t29: f64 = 80.5; let t30: f64 = 12.5; let t31: f64 = 1e-9; let t32: f64 = 1e-9; let t33: f64 = 1e-9; let t34: f64 = 1e-9; let t35: f64 = (-1.0 - 1e-9); let t36: f64 = 1e-9; let t37: f64 = 0.0; let t38: f64 = (true as i64 as f64); let t39: Ta<f32> = <Ta<f32>>::u(); let t40: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); let t41: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); let t42: Ta<f32> = Ta::<f32>::new(((8192 * 3) as f64)); R::new(S8 { d: [Cell::new(t0), Cell::new(t3), Cell::new(t4), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), w_: JC::new(t1), v_: JC::new(t2), I_: JC::new(t5), dp_: JC::new(t6), sp_: JC::new(t7), cx_: JC::new(t8), sx_: JC::new(t9), ix_: JC::new(t10), RI_: JC::new(t39), kb_: JC::new(t40), kc_: JC::new(t41), kf_: JC::new(t42), sfr_: JC::new(<R<S21>>::u()) }) };
        i_7523 = 0;;
        'l1: while (i_7523 < self.g_RTK_6603.len()) {
            S_7522.ds(self.g_RTK_6603.get(i_7523), 1e-9);;
            i_7523 = i_7523 + 1;
        }
        i_2_10151 = 0;;
        'l2: while (i_2_10151 < 8) {
            S_7522.sx_.r().set(i_2_10151, ((i_2_10151 as f64) * 37.3));;
            i_2_10151 = i_2_10151 + 1;
        }
        i_3_10152 = 0;;
        'l3: while (i_3_10152 < 3) {
            S_7522.ix_.r().set(i_3_10152, vg(&([10.5, 4.5, (-8.5)]), i_3_10152));;
            i_3_10152 = i_3_10152 + 1;
        }
        return S_7522.clone();
    }

    fn f_near_948_0(&self, a_6650: f64, b_6651: f64, r_6652: f64) -> f64 {
        return (a_6650 + self.f_clamp_2_1((b_6651 - a_6650), (-r_6652), r_6652));
    }

    fn f_near_948_1(&self, a_6650: f64, b_6651: i64, r_6652: f64) -> f64 {
        return (a_6650 + self.f_clamp_2_1(((b_6651 as f64) - a_6650), (-r_6652), r_6652));
    }

    fn f_clock_1023(&self, k_7428: &R<S12>, S_7429: &R<S8>, on_7430: f64, fresh_7431: bool) {
        let mut i_7432: i64 = 0;
        let mut e_7433: f64 = f64::NAN;
        let mut w_7434: Ta<f64> = <Ta<f64>>::u();
        let mut dt_7435: f64 = f64::NAN;
        let mut v_7436: f64 = f64::NAN;
        let mut z_7437: f64 = f64::NAN;
        let mut r_7438: [f64; 2] = <[f64; 2]>::u();
        let mut n_7439: Sym = Sym(0);
        let mut td_7440: i64 = 0;
        let mut z_2_10115: f64 = f64::NAN;
        let mut i_2_10116: i64 = 0;
        let mut i_3_10117: i64 = 0;
        let mut i_4_10118: i64 = 0;
        let mut i_5_10119: i64 = 0;
        let mut i_6_10120: i64 = 0;
        let mut i_7_10121: i64 = 0;
        let mut v_3_10125: i64 = 0;
        let mut v_4_10126: i64 = 0;
        let mut v_5_10127: f64 = f64::NAN;
        let mut v_6_10128: f64 = f64::NAN;
        let mut v_7_10129: f64 = f64::NAN;
        let mut v_8_10130: f64 = f64::NAN;
        e_7433 = (1.0 - m::exp(((-k_7428.dt_.get()) * 0.5)));
        w_7434 = S_7429.w_.get();
        dt_7435 = k_7428.dt_.get();
        z_7437 = 0.0;
        i_7432 = 0;;
        'l1: while (i_7432 < 12) {
            { let t0 = S_7429.v_.get(); let t1 = i_7432; let t2 = t0.get(t1); let t3 = (t2 + ((((if ((i_7432 as f64) == on_7430) { 1 } else { 0 }) as f64) - S_7429.v_.r().get(i_7432)) * e_7433)); t0.set(t1, t3);  };
            { let t4 = i_7432; let t5 = w_7434.get(t4); let t6 = (t5 + ((S_7429.v_.r().get(i_7432) - w_7434.get(i_7432)) * e_7433)); w_7434.set(t4, t6);  };
            if ((w_7434.get(i_7432) < 0.0015) && ((i_7432 as f64) != on_7430)) {
                w_7434.seti(i_7432, 0);;
            }
            z_7437 = (z_7437 + w_7434.get(i_7432));;
            i_7432 = i_7432 + 1;
        }
        i_2_10116 = 0;;
        'l2: while (i_2_10116 < 12) {
            { let t7 = i_2_10116; let t8 = w_7434.get(t7); let t9 = (t8 / z_7437); w_7434.set(t7, t9);  };
            i_2_10116 = i_2_10116 + 1;
        }
        td_7440 = (if (k_7428.el_.get() > 0.36) { 0 } else { (if (k_7428.el_.get() > (-0.12)) { 1 } else { 2 }) });;
        {  let t10 = S_7429.d[2].get(); let t11 = (t10 + ((k_7428.el_.get() - S_7429.d[2].get()) * (1.0 - m::exp(((-dt_7435) * 0.35))))); S_7429.d[2].set(t11);  };
        k_7428.el_.set(S_7429.d[2].get());;
        {  let t12 = self.f_clamp_2_0(((k_7428.el_.get() - 0.12) / 0.5), 0, 1); k_7428.dw_.set(t12); };
        if (k_7428.dw_.get() > 0.996) {
            k_7428.dw_.set(1.0);;
        }
        if (k_7428.dw_.get() < 0.004) {
            k_7428.dw_.set(0.0);;
        }
        {  let t13 = (if (k_7428.dw_.get() > 0.0) { 0.0 } else { (1.0 - self.f_clamp_2_0(((k_7428.el_.get() + 0.4) / 0.5), 0, 1)) }); k_7428.nW_.set(t13); };
        if (k_7428.nW_.get() > 0.996) {
            k_7428.nW_.set(1.0);;
        }
        k_7428.uW_.set(((1.0 - k_7428.dw_.get()) - k_7428.nW_.get()));;
        i_3_10117 = 0;;
        'l3: while (i_3_10117 < self.g_RTK_6603.len()) {
            n_7439 = self.g_RTK_6603.get(i_3_10117);;
            r_7438 = self.g_RT9_6602.dg(n_7439);;
            v_7436 = self.g_K9_6601.dg(n_7439).getf(on_7430);;
            if fresh_7431 {
                S_7429.ds(n_7439, v_7436);;
            } else {
                if (S_7429.d[1].get() > r_7438[1]) {
                    { let t14 = n_7439; let t15 = self.f_near_948_0(S_7429.dg(n_7439), v_7436, (r_7438[0] * dt_7435)); S_7429.ds(t14, t15); };
                }
            }
            i_3_10117 = i_3_10117 + 1;
        }
        S_7429.d[15].set(m::min(1.0, (S_7429.d[31].get() * 1.3)));;
        v_3_10125 = (if (on_7430 == 7.0) { 1 } else { 0 });;
        if fresh_7431 {
            S_7429.d[11].set((v_3_10125 as f64));;
        } else {
            if (S_7429.d[1].get() > (if (v_3_10125 != 0) { 5.0 } else { 1.5 })) {
                {  let t16 = self.f_near_948_1(S_7429.d[11].get(), v_3_10125, (0.11 * dt_7435)); S_7429.d[11].set(t16); };
            }
        }
        v_4_10126 = (if (on_7430 == 4.0) { 1 } else { 0 });;
        if fresh_7431 {
            S_7429.d[12].set((v_4_10126 as f64));;
        } else {
            {  let t17 = self.f_near_948_1(S_7429.d[12].get(), v_4_10126, (0.12 * dt_7435)); S_7429.d[12].set(t17); };
        }
        v_5_10127 = (if (td_7440 > 0) { 1.0 } else { self.g_K9_6601.d[6].r().getf(on_7430) });;
        if fresh_7431 {
            S_7429.d[13].set(v_5_10127);;
        } else {
            if ((S_7429.d[1].get() > 2.0) || (td_7440 > 0)) {
                {  let t18 = self.f_near_948_0(S_7429.d[13].get(), v_5_10127, (0.3 * dt_7435)); S_7429.d[13].set(t18); };
            }
        }
        v_6_10128 = (if ((td_7440 == 2) || ((td_7440 == 1) && (on_7430 > 3.0))) { 0.9 } else { 0.0 });;
        if fresh_7431 {
            S_7429.d[14].set(v_6_10128);;
        } else {
            {  let t19 = self.f_near_948_0(S_7429.d[14].get(), v_6_10128, (0.3 * dt_7435)); S_7429.d[14].set(t19); };
        }
        z_2_10115 = (0.75 + (S_7429.d[32].get() * 3.2));;
        i_4_10118 = 0;;
        'l4: while (i_4_10118 < 8) {
            { let t20 = S_7429.sx_.get(); let t21 = i_4_10118; let t22 = t20.get(t21); let t23 = (t22 + ((dt_7435 * z_2_10115) * vg(&([0.35, 0.5, 0.8, 1.2, 1.7, 2.3, 2.9, 3.6]), i_4_10118))); t20.set(t21, t23);  };
            i_4_10118 = i_4_10118 + 1;
        }
        i_5_10119 = 0;;
        'l5: while (i_5_10119 < 3) {
            { let t24 = S_7429.ix_.get(); let t25 = i_5_10119; let t26 = t24.get(t25); let t27 = (t26 + ((dt_7435 * vg(&self.g_ISP_6525, i_5_10119)) * (0.8 + S_7429.d[32].get()))); t24.set(t25, t27);  };
            i_5_10119 = i_5_10119 + 1;
        }
        {  let t28 = S_7429.d[16].get(); let t29 = (t28 + (dt_7435 * (1.0 + (S_7429.d[32].get() * 0.7)))); S_7429.d[16].set(t29);  };
        {  let t30 = S_7429.d[17].get(); let t31 = (t30 + (dt_7435 * 5.0)); S_7429.d[17].set(t31);  };
        if (S_7429.d[17].get() > 200.0) {
            {  let t32 = S_7429.d[17].get(); let t33 = (t32 - 84.0); S_7429.d[17].set(t33);  };
        }
        i_6_10120 = 0;;
        'l6: while (i_6_10120 < 12) {
            { let t34 = S_7429.cx_.get(); let t35 = i_6_10120; let t36 = t34.get(t35); let t37 = (t36 + (dt_7435 * self.g_CDF_6538.get(i_6_10120))); t34.set(t35, t37);  };
            i_6_10120 = i_6_10120 + 1;
        }
        {  let t38 = S_7429.d[7].get(); let t39 = (t38 + dt_7435); S_7429.d[7].set(t39);  };
        v_7_10129 = self.f_smooth01_150_1(m::sin(((S_7429.d[7].get() * 0.21) + 0.6)), (-0.75), 0.1);;
        k_7428.gapv_.set((S_7429.d[33].get() * v_7_10129));;
        {  let t40 = ((S_7429.d[34].get() * k_7428.dw_.get()) * self.f_smooth01_150_1(m::sin(((S_7429.d[7].get() * 0.26) + 0.4)), (-0.5), 0.4)); k_7428.glo_.set(t40); };
        if ((S_7429.d[8].get() > 0.0) || (((on_7430 == 9.0) || (on_7430 == 8.0)) && (S_7429.d[35].get() > 0.4))) {
            {  let t41 = S_7429.d[8].get(); let t42 = (t41 + dt_7435); S_7429.d[8].set(t42);  };
            if (S_7429.d[8].get() > 24.0) {
                S_7429.d[8].set(1e-9);;
            }
        } else {
            S_7429.d[8].set(1e-9);;
        }
        v_8_10130 = (S_7429.d[8].get() - 6.0);;
        S_7429.d[9].set((if (v_8_10130 < 0.0) { 1e-9 } else { (if (v_8_10130 < 1.1) { ((v_8_10130 / 1.1) * 0.999) } else { (if (v_8_10130 < 3.0) { 1.0 } else { m::min(2.0, (1.0 + ((v_8_10130 - 3.0) / 11.0))) }) }) }));;
        if (S_7429.d[9].get() >= 2.0) {
            S_7429.d[9].set(1e-9);;
        }
        S_7429.d[10].set(v_8_10130);;
        {  let t43 = self.f_smooth01_150_1(w_7434.get(8), 0.02, 0.6); k_7428.sl_.set(t43); };
        k_7428.clr_.set(0.0);;
        k_7428.shade_.set(0.0);;
        i_7_10121 = 0;;
        'l7: while (i_7_10121 < 12) {
            {  let t44 = k_7428.clr_.get(); let t45 = (t44 + (w_7434.get(i_7_10121) * self.g_K9_6601.d[18].r().get(i_7_10121))); k_7428.clr_.set(t45);  };
            {  let t46 = k_7428.shade_.get(); let t47 = (t46 + (w_7434.get(i_7_10121) * self.g_K9_6601.d[19].r().get(i_7_10121))); k_7428.shade_.set(t47);  };
            i_7_10121 = i_7_10121 + 1;
        }
        {  let t48 = k_7428.shade_.get(); let t49 = (t48 * (1.0 - (0.4 * k_7428.nW_.get()))); k_7428.shade_.set(t49);  };
        k_7428.sun_.set((k_7428.uW_.get() * k_7428.clr_.get()));;
        k_7428.moon_.set((k_7428.nW_.get() * m::max(0.0, (k_7428.clr_.get() - (w_7434.get(10) * 0.8)))));;
        {  let t50 = (k_7428.uW_.get() * self.f_clamp_2_0((k_7428.clr_.get() * 1.1), 0, 1)); k_7428.path9_.set(t50); };
        {  let t51 = (k_7428.nW_.get() * self.f_clamp_2_0((((k_7428.clr_.get() + (w_7434.get(3) * 0.25)) + (w_7434.get(9) * 0.45)) + (w_7434.get(4) * 0.2)), 0, 1)); k_7428.pathN_.set(t51); };
        k_7428.back_.set((k_7428.uW_.get() * (0.4 + (0.6 * k_7428.clr_.get()))));;
    }

    fn f_tints_977(&self, k_6942: &R<S12>, w_6943: &Ta<f64>) -> Arr<Arr<f64>> {
        let mut i_6944: i64 = 0;
        let mut j_6945: i64 = 0;
        let mut n_6946: i64 = 0;
        let mut q_6947: Arr<f64> = <Arr<f64>>::u();
        let mut Q_6948: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6949: [f64; 3] = <[f64; 3]>::u();
        let mut b_6950: [f64; 3] = <[f64; 3]>::u();
        let mut c_6951: [f64; 3] = <[f64; 3]>::u();
        Q_6948 = Arr::<Arr<f64>>::of(vec![]);
        j_6945 = 0;;
        'l1: while (j_6945 < 19) {
            q_6947 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            {  let t0 = {  let t1 = {  let t2 = 1e-7; q_6947.set(2, t2); t2 }; q_6947.set(1, t1); t1 }; q_6947.set(0, t0); };
            i_6944 = 0;;
            'l2: while (i_6944 < 12) {
                if (w_6943.get(i_6944) > 0.002) {
                    a_6949 = self.g_PD_6467.at(i_6944).get(j_6945);;
                    b_6950 = self.g_PU_6468.at(i_6944).get(j_6945);;
                    c_6951 = self.g_PN_6469.at(i_6944).get(j_6945);;
                    n_6946 = 0;;
                    'l3: while (n_6946 < 3) {
                        { let t3 = n_6946; let t4 = q_6947.get(t3); let t5 = (t4 + (w_6943.get(i_6944) * (((vg(&a_6949, n_6946) * k_6942.dw_.get()) + (vg(&b_6950, n_6946) * k_6942.uW_.get())) + (vg(&c_6951, n_6946) * k_6942.nW_.get())))); q_6947.set(t3, t5);  };
                        n_6946 = n_6946 + 1;
                    }
                }
                i_6944 = i_6944 + 1;
            }
            Q_6948.set(j_6945, q_6947.clone());;
            j_6945 = j_6945 + 1;
        }
        return Q_6948.clone();
    }

    fn f_mix_615(&self, a_4140: &Arr<f64>, b_4141: &Arr<f64>, t_4142: f64) -> Arr<f64> {
        let mut a_4140 = a_4140.clone();
        let mut b_4141 = b_4141.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4140.get(0) + ((b_4141.get(0) - a_4140.get(0)) * t_4142)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4140.get(1) + ((b_4141.get(1) - a_4140.get(1)) * t_4142)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4140.get(2) + ((b_4141.get(2) - a_4140.get(2)) * t_4142)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_T3_624(&self, k_4200: &R<S12>, d_4201: &Arr<f64>, u_4202: &Arr<f64>, n_4203: &Arr<f64>) -> Arr<f64> {
        return (if (k_4200.el_.get() >= 0.12) { self.f_mix_615(&u_4202, &d_4201, self.f_clamp_2_0(((k_4200.el_.get() - 0.12) / 0.5), 0, 1)) } else { self.f_mix_615(&n_4203, &u_4202, self.f_clamp_2_0(((k_4200.el_.get() + 0.4) / 0.5), 0, 1)) });
    }

    fn f_nq_979(&self, k_6959: &R<S12>, h_6960: &Arr<f64>) -> Arr<f64> {
        let mut q_6961: Arr<f64> = <Arr<f64>>::u();
        let mut c_6962: Arr<f64> = <Arr<f64>>::u();
        let mut v_6963: i64 = 0;
        let mut l_6964: f64 = f64::NAN;
        let mut q_2_9892: Arr<f64> = <Arr<f64>>::u();
        q_6961 = k_6959.tc_.r().get(ckey(&h_6960.clone().slice(f64::NAN, f64::NAN).arr3()));
        l_6964 = k_6959.wl_.get();
        if (q_6961.clone().some() && (l_6964 == 0.0)) {
            return q_6961.clone();
        }
        c_6962 = self.f_C_1(&h_6960);;
        q_2_9892 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        v_6963 = 0;;
        'l1: while (v_6963 < 3) {
            q_2_9892.set(v_6963, ((c_6962.get(v_6963) * k_6959.M_.r().get(v_6963)) + k_6959.A_.r().get(v_6963)));;
            if (l_6964 > 0.0) {
                { let t0 = v_6963; let t1 = q_2_9892.get(t0); let t2 = (t1 + ((((c_6962.get(v_6963) * vg(&self.g_WARM_6530, v_6963)) + 8.0) - q_2_9892.get(v_6963)) * l_6964)); q_2_9892.set(t0, t2);  };
            }
            q_2_9892.set(v_6963, ((if (q_2_9892.get(v_6963) > 255.0) { 255 } else { (i32f(q_2_9892.get(v_6963)) | i32i(0)) }) as f64));;
            v_6963 = v_6963 + 1;
        }
        if (l_6964 == 0.0) {
            k_6959.tc_.r().set(ckey(&h_6960.clone().slice(f64::NAN, f64::NAN).arr3()), q_2_9892.clone());;
        }
        return q_2_9892.clone();
    }

    fn f_rampF_978(&self, st_6952: &Arr<Arr<f64>>, n_6953: i64) -> Ta<f32> {
        let mut o_6954: Ta<f32> = <Ta<f32>>::u();
        let mut i_6955: i64 = 0;
        let mut j_6956: i64 = 0;
        let mut t_6957: f64 = f64::NAN;
        let mut c_6958: i64 = 0;
        o_6954 = Ta::<f32>::new(((n_6953 * 3) as f64));
        i_6955 = 0;;
        'l1: while (i_6955 < n_6953) {
            t_6957 = (((i_6955 as f64) / ((n_6953 - 1) as f64)) * ((st_6952.len() - 1) as f64));;
            j_6956 = (st_6952.len() - 2).min(i64f(m::floor(t_6957)));;
            t_6957 = (t_6957 - (j_6956 as f64));;
            c_6958 = 0;;
            'l2: while (c_6958 < 3) {
                o_6954.set(((i_6955 * 3) + c_6958), (st_6952.at(j_6956).get(c_6958) + ((st_6952.at((j_6956 + 1)).get(c_6958) - st_6952.at(j_6956).get(c_6958)) * t_6957)));;
                c_6958 = c_6958 + 1;
            }
            i_6955 = i_6955 + 1;
        }
        return o_6954.clone();
    }

    fn f_palette9_1024(&self, k_7441: &R<S12>, S_7442: &R<S8>, Q_7443: &Arr<Arr<f64>>) {
        let mut i_7444: i64 = 0;
        let mut j_7445: i64 = 0;
        let mut w_7446: Ta<f64> = <Ta<f64>>::u();
        let mut dull_7447: f64 = f64::NAN;
        let mut d_7448: f64 = f64::NAN;
        let mut u_7449: f64 = f64::NAN;
        let mut n_7450: f64 = f64::NAN;
        let mut a_7451: Arr<f64> = <Arr<f64>>::u();
        let mut b_7452: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7453: f64 = f64::NAN;
        let mut g_2_10131: f64 = f64::NAN;
        let mut g_3_10132: f64 = f64::NAN;
        let mut i_2_10133: i64 = 0;
        let mut i_3_10134: i64 = 0;
        w_7446 = S_7442.w_.get();
        dull_7447 = 0.0;
        d_7448 = k_7441.dw_.get();
        u_7449 = k_7441.uW_.get();
        n_7450 = k_7441.nW_.get();
        g_7453 = ((((w_7446.get(6) * 0.5) + (w_7446.get(11) * 0.6)) + (w_7446.get(5) * 0.25)) + (w_7446.get(8) * 0.2));
        i_7444 = 0;;
        'l1: while (i_7444 < 12) {
            dull_7447 = (dull_7447 + (w_7446.get(i_7444) * self.g_DUL_6609.get(i_7444)));;
            i_7444 = i_7444 + 1;
        }
        k_7441.tc_.set(<NMap<Arr<f64>>>::of());;
        k_7441.wl_.set(0.0);;
        k_7441.G_.set(Arr::<R<S13>>::of(vec![]));;
        k_7441.M_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        k_7441.A_.set(Arr::<f64>::of(vec![0.5, 0.5, 0.5]));;
        k_7441.RT_.set(f64::NAN);;
        k_7441.hz9_.set(Q_7443.get(2));;
        i_2_10133 = 0;;
        'l2: while (i_2_10133 < 3) {
            k_7441.M_.r().set(i_2_10133, ((((d_7448 + (vg(&self.g_MU9_6605, i_2_10133) * u_7449)) + (vg(&self.g_MN9_6606, i_2_10133) * n_7450)) * (1.0 - dull_7447)) * (1.0 - (0.12 * g_7453))));;
            k_7441.A_.r().set(i_2_10133, (((vg(&self.g_AU9_6607, i_2_10133) * u_7449) + (vg(&self.g_AN9_6608, i_2_10133) * n_7450)) + (((Q_7443.at(4).get(i_2_10133) * 0.5) + (Q_7443.at(2).get(i_2_10133) * 0.42)) * dull_7447)));;
            i_2_10133 = i_2_10133 + 1;
        }
        {  let t0 = self.f_T3_624(&k_7441, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 228.0]), &Arr::of(vec![212.0, 226.0, 255.0])); k_7441.wt_.set(t0); };
        {  let t1 = self.f_mix_615(&self.f_T3_624(&k_7441, &Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 230.0, 220.0]), &Arr::of(vec![204.0, 220.0, 250.0])), &Q_7443.get(2), (w_7446.get(8) * 0.45)); k_7441.sc_.set(t1); };
        {  let t2 = self.f_mix_615(&self.f_T3_624(&k_7441, &Arr::of(vec![220.0, 230.0, 250.0]), &Arr::of(vec![212.0, 180.0, 204.0]), &Arr::of(vec![148.0, 168.0, 220.0])), &Q_7443.get(4), (w_7446.get(8) * 0.35)); k_7441.sc2_.set(t2); };
        {  let t3 = self.f_mix_615(&self.f_T3_624(&k_7441, &Arr::of(vec![76.0, 96.0, 168.0]), &Arr::of(vec![76.0, 72.0, 136.0]), &Arr::of(vec![24.0, 36.0, 88.0])), &Q_7443.get(13), 0.35); k_7441.shq_.set(t3); };
        {  let t4 = self.f_nq_979(&k_7441, &Arr::of(vec![236.0, 220.0, 216.0])); k_7441.st1_.set(t4); };
        {  let t5 = self.f_nq_979(&k_7441, &Arr::of(vec![164.0, 148.0, 184.0])); k_7441.st2_.set(t5); };
        {  let t6 = self.f_nq_979(&k_7441, &Arr::of(vec![255.0, 244.0, 228.0])); k_7441.st3_.set(t6); };
        {  let t7 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![80.0, 84.0, 140.0])), &self.f_T3_624(&k_7441, &Arr::of(vec![80.0, 84.0, 140.0]), &Arr::of(vec![80.0, 60.0, 108.0]), &Arr::of(vec![168.0, 184.0, 228.0])), 0.7); k_7441.str_.set(t7); };
        {  let t8 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 240.0, 196.0]), &Arr::of(vec![255.0, 232.0, 216.0]), u_7449), &Arr::of(vec![232.0, 228.0, 255.0]), n_7450); k_7441.gq_.set(t8); };
        {  let t9 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![244.0, 250.0, 255.0])), &k_7441.wt_.get(), 0.4); k_7441.r1_.set(t9); };
        {  let t10 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![196.0, 212.0, 240.0])), &Q_7443.get(5), 0.35); k_7441.r2_.set(t10); };
        {  let t11 = self.f_rampF_978(&Arr::<Arr<f64>>::of(vec![self.f_mix_615(&Q_7443.get(18), &Q_7443.get(13), 0.2), Q_7443.get(18), Q_7443.get(17), Q_7443.get(17), Q_7443.get(16), self.f_mix_615(&Q_7443.get(16), &k_7441.wt_.get(), 0.2)]), 24); k_7441.RG_.set(t11); };
        g_2_10131 = (n_7450 * 0.7);;
        {  let t12 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![255.0, 204.0, 96.0])), &Arr::of(vec![156.0, 164.0, 216.0]), g_2_10131); k_7441.sg1_.set(t12); };
        {  let t13 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![244.0, 168.0, 72.0])), &Arr::of(vec![124.0, 132.0, 192.0]), g_2_10131); k_7441.sg2_.set(t13); };
        {  let t14 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![200.0, 120.0, 80.0])), &Arr::of(vec![84.0, 88.0, 143.0]), g_2_10131); k_7441.sg3_.set(t14); };
        {  let t15 = self.f_mix_615(&self.f_nq_979(&k_7441, &Arr::of(vec![255.0, 236.0, 160.0])), &Arr::of(vec![204.0, 212.0, 248.0]), g_2_10131); k_7441.sg4_.set(t15); };
        b_7452 = Arr::<Arr<f64>>::of(vec![]);;
        g_3_10132 = self.f_clamp_2_2(((dull_7447 * 1.1) + 0.08), 0, 0.36);;
        j_7445 = 0;;
        'l3: while (j_7445 < 6) {
            a_7451 = Arr::<f64>::of(vec![0.5, 0.5, 0.5]);;
            i_3_10134 = 0;;
            'l4: while (i_3_10134 < 3) {
                a_7451.set(i_3_10134, (((vg(&self.g_RKD_6610.at(j_7445), i_3_10134) * d_7448) + (vg(&self.g_RKU_6611.at(j_7445), i_3_10134) * u_7449)) + (vg(&self.g_RKN_6612.at(j_7445), i_3_10134) * n_7450)));;
                { let t16 = i_3_10134; let t17 = a_7451.get(t16); let t18 = (t17 + ((Q_7443.at((8 + 3.min((i32i(j_7445) >> (1 & 31))))).get(i_3_10134) - a_7451.get(i_3_10134)) * g_3_10132)); a_7451.set(t16, t18);  };
                i_3_10134 = i_3_10134 + 1;
            }
            b_7452.set(j_7445, a_7451.clone());;
            j_7445 = j_7445 + 1;
        }
        {  let t19 = self.f_rampF_978(&b_7452, 8); k_7441.RK_.set(t19); };
        {  let t20 = self.f_mix_615(&b_7452.get(3), &Q_7443.get(12), 0.12); k_7441.rk1_.set(t20); };
        {  let t21 = self.f_mix_615(&b_7452.get(0), &Q_7443.get(13), 0.2); k_7441.rk2_.set(t21); };
    }

    fn f_idn_589(&self, s_3737: Sym) -> f64 {
        let mut i_3738: i64 = 0;
        let mut h_3739: f64 = f64::NAN;
        h_3739 = 7.0;
        i_3738 = 0;;
        'l1: while (i_3738 < self.st.len(s_3737)) {
            h_3739 = (((h_3739 * 31.0) + self.st.code_at(s_3737, (i_3738 as f64))) % 9973.0);;
            i_3738 = i_3738 + 1;
        }
        return h_3739;
    }

    fn f_make_595(&self, c_3781: &R<S24>) -> R<S21> {
        let mut f_3782: R<S21> = <R<S21>>::u();
        f_3782 = R::new(S21 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(138)) { 1.0 } else { (if (c_3781.size_.get() == Sym(139)) { 0.66 } else { (if (c_3781.size_.get() == Sym(140)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3782.sx_.set(m::max(f_3782.sx_.get(), (((f_3782.x1_.get() - f_3782.x0_.get()) + 12.0) / 148.0)));;
        return f_3782.clone();
    }

    fn f_cl_590_0(&self, v_3740: f64, a_3741: i64, b_3742: i64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > (b_3742 as f64)) { (b_3742 as f64) } else { v_3740 }) });
    }

    fn f_hs_588_0(&self, a_3734: f64, b_3735: i64) -> f64 {
        let mut n_3736: f64 = f64::NAN;
        n_3736 = (m::sin((((a_3734 * 127.1) + ((b_3735 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3736 - (i64f(m::floor(n_3736)) as f64));
    }

    fn f_deal_597(&self, b_3795: i64, K_3787: i64, id_3783: f64) -> Arr<f64> {
        let mut i_3796: i64 = 0;
        let mut j_3797: i64 = 0;
        let mut v_3798: f64 = f64::NAN;
        let mut o_3799: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8754: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_8754 = (K_3787 - 1);;
        'l2: while (i_2_8754 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_8754) * ((i_2_8754 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_8754);;
            o_3799.set(i_2_8754, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_8754 = i_2_8754 - 1;
        }
        return o_3799.clone();
    }

    fn f_hs_588_1(&self, a_3734: f64, b_3735: f64) -> f64 {
        let mut n_3736: f64 = f64::NAN;
        n_3736 = (m::sin((((a_3734 * 127.1) + (b_3735 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3736 - (i64f(m::floor(n_3736)) as f64));
    }

    fn f_pick_596(&self, id_3783: f64, n_3784: f64, only_3785: Sym) -> f64 {
        let mut L_3786: Sym = Sym(0);
        let mut K_3787: i64 = 0;
        let mut b_3788: i64 = 0;
        let mut i_3789: i64 = 0;
        let mut o_3790: Arr<f64> = <Arr<f64>>::u();
        let mut p_3791: f64 = f64::NAN;
        let mut v_3792: Sym = Sym(0);
        let mut V_3793: Arr<f64> = <Arr<f64>>::u();
        L_3786 = { let t0 = only_3785; if t0.some() { t0 } else { Sym(141) } };
        K_3787 = self.st.len(L_3786);
        b_3788 = i64f(m::floor((n_3784 / (K_3787 as f64))));
        V_3793 = Arr::<f64>::of(vec![]);
        o_3790 = (if (K_3787 == 2) { Arr::<f64>::of(vec![(id_3783 % 2.0), (1.0 - (id_3783 % 2.0))]) } else { self.f_deal_597(b_3788, K_3787, id_3783) });;
        if ((K_3787 > 2) && (b_3788 > 0)) {
            p_3791 = (self.f_deal_597((b_3788 - 1), K_3787, id_3783)).get((K_3787 - 1));;
            if same(o_3790.get(0), p_3791) {
                o_3790.set(0, o_3790.get(1));;
                o_3790.set(1, p_3791);;
            }
        }
        v_3792 = self.st.char_at(L_3786, o_3790.getf((n_3784 - ((b_3788 * K_3787) as f64))));;
        i_3789 = 0;;
        'l1: while (i_3789 < 11) {
            if (self.st.char_at(self.g_DATA_3701.at(i_3789).n_.get(), 0.0) == v_3792) {
                let _ = V_3793.push((i_3789 as f64));
            }
            i_3789 = i_3789 + 1;
        }
        return V_3793.clone().getf((((b_3788 + i64f(m::floor((self.f_hs_588_1(id_3783, self.st.code_at(v_3792, 0.0)) * (V_3793.len() as f64))))) as f64) % (V_3793.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3740: f64, a_3741: f64, b_3742: i64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > (b_3742 as f64)) { (b_3742 as f64) } else { v_3740 }) });
    }

    fn f_nz_591(&self, x_3743: f64, y_3744: f64) -> f64 {
        let l_g_NZ_3707 = self.g_NZ_3707.sl();
        let mut i_3745: i64 = 0;
        let mut j_3746: i64 = 0;
        let mut f_3747: f64 = f64::NAN;
        let mut g_3748: f64 = f64::NAN;
        let mut a_3749: i64 = 0;
        let mut b_3750: i64 = 0;
        let mut j_2_8738: i64 = 0;
        let mut f_2_8739: f64 = f64::NAN;
        let mut g_2_8740: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_8739 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_8740 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8738 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_8739)) + (l_g_NZ_3707.get((a_3749 + j_2_8738)) * f_2_8739)) * (1.0 - g_2_8740)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_8739)) + (l_g_NZ_3707.get((b_3750 + j_2_8738)) * f_2_8739)) * g_2_8740));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S21>) {
        let mut k_3801: R<S4> = <R<S4>>::u();
        let mut M_3802: R<S3> = <R<S3>>::u();
        let mut v1_3803: f64 = f64::NAN;
        let mut v2_3804: f64 = f64::NAN;
        let mut v3_3805: f64 = f64::NAN;
        let mut u_3806: f64 = f64::NAN;
        let mut sx_3807: f64 = f64::NAN;
        let mut sy_3808: f64 = f64::NAN;
        let mut w_3809: i64 = 0;
        let mut h_3810: i64 = 0;
        let mut s_3811: i64 = 0;
        let mut fl_3812: bool = false;
        let mut x_3813: i64 = 0;
        let mut y_3814: i64 = 0;
        let mut i_3815: i64 = 0;
        let mut j_3816: i64 = 0;
        let mut a_3817: f64 = f64::NAN;
        let mut b_3818: f64 = f64::NAN;
        let mut c_3819: f64 = f64::NAN;
        let mut d_3820: f64 = f64::NAN;
        let mut e_3821: f64 = f64::NAN;
        let mut g_3822: i64 = 0;
        let mut p_3823: f64 = f64::NAN;
        let mut q_3824: f64 = f64::NAN;
        let mut A_3825: Ta<f32> = <Ta<f32>>::u();
        let mut H_3826: Ta<f32> = <Ta<f32>>::u();
        let mut U_3827: Ta<f32> = <Ta<f32>>::u();
        let mut m_3828: R<S25> = <R<S25>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_8757: i64 = 0;
        let mut y_3_8758: i64 = 0;
        let mut y_4_8759: i64 = 0;
        let mut y_5_8760: i64 = 0;
        let mut y_6_8761: i64 = 0;
        let mut x_3_8763: i64 = 0;
        let mut x_4_8764: i64 = 0;
        let mut x_5_8765: i64 = 0;
        let mut d_3_8767: f64 = f64::NAN;
        let mut c_3_8769: i64 = 0;
        let mut c_4_8770: i64 = 0;
        let mut c_5_8771: i64 = 0;
        let mut b_3_8773: f64 = f64::NAN;
        let mut a_3_8775: f64 = f64::NAN;
        let mut a_4_8776: f64 = f64::NAN;
        let mut i_3_8778: i64 = 0;
        let mut i_4_8779: i64 = 0;
        let mut i_5_8780: i64 = 0;
        let mut p_3_8782: i64 = 0;
        let mut p_4_8783: f64 = f64::NAN;
        let mut j_3_8785: i64 = 0;
        let mut j_4_8786: i64 = 0;
        let mut q_3_8788: i64 = 0;
        let mut q_4_8789: f64 = f64::NAN;
        let mut g_3_8791: i64 = 0;
        let mut g_4_8792: f64 = f64::NAN;
        let mut g_5_8793: f64 = f64::NAN;
        let mut g_6_8794: f64 = f64::NAN;
        let mut g_7_8795: f64 = f64::NAN;
        let mut g_8_8796: f64 = f64::NAN;
        let mut e_3_8798: f64 = f64::NAN;
        let mut e_4_8799: R<S26> = <R<S26>>::u();
        let mut hi_3_8802: f64 = f64::NAN;
        let mut lo_3_8804: f64 = f64::NAN;
        k_3801 = self.g_DATA_3701.getf(f_3800.kind_.get());
        M_3802 = self.f_open_592(f_3800.kind_.get());
        v1_3803 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 1);
        v2_3804 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 2);
        v3_3805 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 4);
        sx_3807 = ((if tr(k_3801.c_.get()) { f_3800.sx_.get() } else { f_3800.sa_.get() }) * (1.0 + (0.07 * v1_3803)));
        sy_3808 = (f_3800.sy_.get() * (0.95 + (0.07 * v2_3804)));
        w_3809 = i64f(m::ceil((148.0 * sx_3807)));
        h_3810 = i64f(m::ceil((40.0 * sy_3808)));
        s_3811 = (w_3809 + 2);
        fl_3812 = (f_3800.light_.get() > 0.0);
        A_3825 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        H_3826 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        U_3827 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        cw_3829 = (f_3800.x1_.get() - f_3800.x0_.get());
        y_3814 = 0;;
        'l1: while (y_3814 < h_3810) {
            x_3813 = 0;;
            'l2: while (x_3813 < w_3809) {
                a_3817 = { let a_ = { let a_ = { let a_ = 0.0; d_3820 = a_; a_ }; c_3819 = a_; a_ }; b_3818 = a_; a_ };;
                i_3815 = i64f(m::floor(((y_3814 as f64) / sy_3808)));;
                'l3: loop {
                    p_3823 = (m::min(((i_3815 + 1) as f64), (((y_3814 + 1) as f64) / sy_3808)) - m::max((i_3815 as f64), ((y_3814 as f64) / sy_3808)));;
                    if ((i_3815 < 40) && (p_3823 > 0.0)) {
                        j_3816 = i64f(m::floor(((x_3813 as f64) / sx_3807)));;
                        'l4: loop {
                            q_3824 = (m::min(((j_3816 + 1) as f64), (((x_3813 + 1) as f64) / sx_3807)) - m::max((j_3816 as f64), ((x_3813 as f64) / sx_3807)));;
                            if ((j_3816 < 148) && (q_3824 > 0.0)) {
                                g_3822 = ((i_3815 * 148) + (if fl_3812 { ((148 - 1) - j_3816) } else { j_3816 }));;
                                e_3821 = (((p_3823 * q_3824) * (M_3802.A_.r().geti(g_3822) as f64)) / 3.0);;
                                a_3817 = (a_3817 + e_3821);;
                                b_3818 = (b_3818 + (e_3821 * (M_3802.H_.r().geti(g_3822) as f64)));;
                                c_3819 = (c_3819 + (e_3821 * (M_3802.U_.r().geti(g_3822) as f64)));;
                                d_3820 = (d_3820 + (p_3823 * q_3824));;
                            }
                            j_3816 = j_3816 + 1;
                            if !(((j_3816 as f64) < (((x_3813 + 1) as f64) / sx_3807))) { break; }
                        }
                    }
                    i_3815 = i_3815 + 1;
                    if !(((i_3815 as f64) < (((y_3814 + 1) as f64) / sy_3808))) { break; }
                }
                g_3_8791 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_8791, (a_3817 / d_3820));;
                    H_3826.set(g_3_8791, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_8791, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_8798 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_8798 > 1.01) {
            i_3_8778 = 0;;
            'l5: while (i_3_8778 < A_3825.len()) {
                { let t0 = i_3_8778; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_8778) - 0.45) * e_3_8798)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_8778; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_8778) - 0.4) * e_3_8798)), 0, 1); U_3827.set(t2, t3); };
                i_3_8778 = i_3_8778 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S25 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_8763 = 0;;
        'l6: while (x_3_8763 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_8763; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_8763; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8757 = 0;;
            'l7: while (y_2_8757 < h_3810) {
                if (A_3825.get(((((y_2_8757 + 1) * s_3811) + x_3_8763) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_8763) < 0) {
                        m_3828.ty_.r().seti(x_3_8763, y_2_8757);;
                    }
                    m_3828.by_.r().seti(x_3_8763, y_2_8757);;
                }
                y_2_8757 = y_2_8757 + 1;
            }
            x_3_8763 = x_3_8763 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8779 = 0;;
        'l8: while (i_4_8779 < 2) {
            c_3_8769 = 0;; y_3_8758 = 1;;
            'l9: while (y_3_8758 <= h_3810) {
                if (A_3825.get(((y_3_8758 * s_3811) + (if (i_4_8779 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_8769 = c_3_8769 + 1;
                }
                y_3_8758 = y_3_8758 + 1;
            }
            q_3_8788 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_8779; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_8769 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_8769 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8799 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8788 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8788 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8788 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8788 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_8799.clone());
            d_3_8767 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_8779 * 40) as f64));;
            x_4_8764 = 0;;
            'l10: while (x_4_8764 < q_3_8788) {
                u_3806 = (((x_4_8764 as f64) + 0.5) / (q_3_8788 as f64));;
                j_3_8785 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_8764 as f64) * 1.35)))));;
                if (i_4_8779 != 0) {
                    j_3_8785 = ((w_3809 - 1) - j_3_8785);;
                }
                g_4_8792 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_8775 = self.f_cl_590_1((m::pow(g_4_8792, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_8764 as f64) * 0.17) / sx_3807) + d_3_8767), 3.0) * 2.0) + self.f_nz_591(((((x_4_8764 as f64) * 0.45) / sx_3807) + d_3_8767), 9.0))))), 0.05, 1);;
                a_4_8776 = (1.0 - ((1.0 - a_3_8775) * m::min(1.0, ((x_4_8764 as f64) / 3.0))));;
                b_3_8773 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_8764 as f64) * 0.09) / sx_3807) + d_3_8767), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_8759 = (h_3810 - 1);;
                'l11: while (y_4_8759 >= 0) {
                    if (A_3825.get(((((y_4_8759 + 1) * s_3811) + j_3_8785) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_8759 as f64);;
                        }
                        lo_3830 = (y_4_8759 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_8759 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_8759 = y_4_8759 - 1;
                }
                if ((x_4_8764 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_8764 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_8799.m_.r().set(x_4_8764, (0.85 * m::min(1.0, (((x_4_8764 + 1) as f64) / 4.0))));;
                y_5_8760 = 0;;
                'l12: while (y_5_8760 < h_3810) {
                    'c12: {
                        g_5_8793 = (b_3_8773 + ((((y_5_8760 as f64) + 0.5) - b_3_8773) / (if ((y_5_8760 as f64) < b_3_8773) { a_4_8776 } else { (0.2 + (0.8 * a_4_8776)) })));;
                        p_3_8782 = i64f(m::floor(g_5_8793));;
                        if (((p_3_8782 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_8782 > (-5))) {
                            p_3_8782 = 0;;
                        }
                        c_4_8770 = ((y_5_8760 * q_3_8788) + x_4_8764);;
                        if ((p_3_8782 < 0) || (p_3_8782 >= h_3810)) {
                            e_4_8799.k_.r().seti(c_4_8770, 0);;
                            break 'c12;
                        }
                        e_4_8799.p_.r().seti(c_4_8770, ((p_3_8782 * w_3809) + j_3_8785));;
                        g_6_8794 = ((0.5 + (self.f_nz_591((((((x_4_8764 as f64) * 0.1) / sx_3807) + ((y_5_8760 as f64) * 0.05)) + d_3_8767), ((((y_5_8760 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8764 as f64) * 0.31) / sx_3807) + d_3_8767), ((((y_5_8760 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_8799.k_.get(); let t15 = c_4_8770; let t16 = self.f_cl_590_0((((g_6_8794 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8782 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_8799.k_.get(); let t18 = c_4_8770; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8764 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8795 = self.f_cl_590_0((((p_3_8782 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_8799.v_.get(); let t22 = c_4_8770; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8795)) + (0.4 * self.f_nz_591(((((x_4_8764 as f64) * 0.13) / sx_3807) + d_3_8767), ((((y_5_8760 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_8779 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8760 = y_5_8760 + 1;
                }
                x_4_8764 = x_4_8764 + 1;
            }
            i_4_8779 = i_4_8779 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_8780 = 0;;
        'l13: while (i_5_8780 < 2) {
            if !tr(m_3828.L_.r().get(i_5_8780)) {
                y_6_8761 = 0;;
                'l14: while (y_6_8761 < h_3810) {
                    'c14: {
                        x_5_8765 = 0;;
                        'l15: while ((x_5_8765 < w_3809) && (A_3825.get((((y_6_8761 + 1) * s_3811) + (if (i_5_8780 != 0) { (w_3809 - x_5_8765) } else { (x_5_8765 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_8761 * w_3809) + (if (i_5_8780 != 0) { ((w_3809 - 1) - x_5_8765) } else { x_5_8765 })), 1);;
                            x_5_8765 = x_5_8765 + 1;
                        }
                        if (x_5_8765 >= w_3809) {
                            break 'c14;
                        }
                        j_4_8786 = 0;;
                        'l16: while ((j_4_8786 < 26) && ((x_5_8765 + j_4_8786) < w_3809)) {
                            c_5_8771 = (if (i_5_8780 != 0) { (((w_3809 - 1) - x_5_8765) - j_4_8786) } else { (x_5_8765 + j_4_8786) });;
                            g_8_8796 = ((0.45 + (self.f_nz_591(((((c_5_8771 as f64) * 0.09) / sx_3807) + ((i_5_8780 * 40) as f64)), ((((y_6_8761 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8771 as f64) * 0.3) / sx_3807), ((((y_6_8761 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_8761 * w_3809) + c_5_8771); let t26 = m::max(m_3828.F_.r().get(((y_6_8761 * w_3809) + c_5_8771)), (1.0 - self.f_cl_590_0((((j_4_8786 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_8796, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8761 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_8771 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_8761 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8786 = j_4_8786 + 1;
                        }
                    }
                    y_6_8761 = y_6_8761 + 1;
                }
            }
            i_5_8780 = i_5_8780 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_8783 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_8789 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_8783) + (((v3_3805 - 0.5) * q_4_8789) * 0.4)));;
        lo_3_8804 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_8802 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_8804 = { let a_ = f_3800.rest_.get(); hi_3_8802 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_8804, hi_3_8802))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S21>, w_3835: f64, t_3836: f64) -> R<S21> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S25> = <R<S25>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_8805: f64 = f64::NAN;
        let mut p_2_8806: i64 = 0;
        let mut p_3_8807: f64 = f64::NAN;
        let mut p_4_8808: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8809: i64 = 0;
        let mut a_3_8810: f64 = f64::NAN;
        let mut u_2_8811: f64 = f64::NAN;
        let mut u_3_8812: f64 = f64::NAN;
        let mut u_4_8813: f64 = f64::NAN;
        let mut i_3_8815: i64 = 0;
        let mut k_3_8817: f64 = f64::NAN;
        let mut k_4_8818: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8805 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_8805 < 0.004) {
                f_3834.born_.set(1.0);;
                return f_3834.clone();
            }
            f_3834.on_.set(1.0);;
            {  let t3 = f_3834.storm_.get(); let n_ = t3 + 1.0; f_3834.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3834.id_.get(), f_3834.storm_.get(), f_3834.only_.get()); f_3834.kind_.set(t4); };
            f_3834.side_.set(1.0);;
            f_3834.clk_.set(1e-9);;
            f_3834.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3834.id_.get(), f_3834.storm_.get()) * 1.6)); f_3834.tb_.set(t5); };
            f_3834.ub_.set(9.01);;
            f_3834.bid_.set(-1.0);;
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8805) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_8805);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_8805);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_8805 < 0.004)) {
            f_3834.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3834.bolt_.set(t7); t7 }; f_3834.flash_.set(t6); };
            return f_3834.clone();
        }
        f_3834.sl_.set(u_3838);;
        if (u_3838 == 0.0) {
            f_3834.side_.set(-1.0);;
        }
        n_3845 = (f_3834.from_.get() * f_3834.side_.get());;
        f_3834.X_.set(((f_3834.rest_.get() + (if (n_3845 < 0.0) { ((-u_3838) * ((((f_3834.rest_.get() + m_3842.w_.get()) + m_3842.L_.r().get(1)) - f_3834.x0_.get()) + 1.0)) } else { (u_3838 * (((f_3834.x1_.get() - f_3834.rest_.get()) + m_3842.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3838) * 1.8) * m::sin(((t_3836 * 0.045) + f_3834.id_.get())))));;
        if ((w_2_8805 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_8805 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_8809 = 0;;
            'l1: while (a_2_8809 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_8809 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_8806 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_8806 > 0) && ((p_2_8806 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_8806) - m_3842.ty_.r().geti(p_2_8806)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8809 = a_2_8809 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_8807 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_8807) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_8807) as f64)) + (((m_3842.by_.r().getif(p_3_8807) - m_3842.ty_.r().getif(p_3_8807)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_8810 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_8808 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_8808 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8815 = 0;;
            'l2: while (i_3_8815 < p_4_8808.len()) {
                'c2: {
                    u_2_8811 = (f_3834.ub_.get() - p_4_8808.at(i_3_8815)[0]);;
                    if (u_2_8811 < 0.0) {
                        break 'c2;
                    }
                    u_3_8812 = ((if (u_2_8811 < 0.07) { (u_2_8811 / 0.07) } else { m::exp(((-(u_2_8811 - 0.07)) * 4.2)) }) * p_4_8808.at(i_3_8815)[1]);;
                    if (u_3_8812 >= a_3_8810) {
                        a_3_8810 = u_3_8812;;
                        {  let t16 = ((if (((i_3_8815 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_8815) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_8815 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_8815 = i_3_8815 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_8813 = ((f_3834.ub_.get() - p_4_8808.at(1)[0]) - 0.03);;
                k_3_8817 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_8813 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_8813 < k_3_8817) { 1.0 } else { m::exp(((-(u_4_8813 - k_3_8817)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8818 = (self.f_cl_590_0(((w_2_8805 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_8810 < 0.02) { 1e-9 } else { (a_3_8810 * k_4_8818) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8818)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_flash_1025(&self, k_7454: &R<S12>, S_7455: &R<S8>, on_7456: f64) -> f64 {
        let mut w_7457: Ta<f64> = <Ta<f64>>::u();
        let mut p_7458: Arr<f64> = <Arr<f64>>::u();
        let mut lf_7459: f64 = f64::NAN;
        let mut sf_7460: R<S21> = <R<S21>>::u();
        w_7457 = S_7455.w_.get();
        {  let t0 = S_7455.d[19].get(); let t1 = (t0 - k_7454.dt_.get()); S_7455.d[19].set(t1);  };
        if ((S_7455.d[19].get() < 0.0) && ((on_7456 == 11.0) && (w_7457.get(11) > 0.8))) {
            {  let t2 = S_7455.d[20].get(); let n_ = t2 + 1.0; S_7455.d[20].set(n_);  };
            p_7458 = self.g_FP_6614.getf((S_7455.d[20].get() % 7.0));;
            S_7455.d[18].set(1.0);;
            S_7455.d[19].set(p_7458.get(2));;
            if (on_7456 == 11.0) {
                p_7458 = self.g_FS_6615.getf((S_7455.d[20].get() % 5.0));;
                S_7455.d[19].set(6.5);;
            }
            S_7455.d[21].set(p_7458.get(0));;
            S_7455.d[22].set(p_7458.get(1));;
        }
        S_7455.d[18].set(m::max(0.0, (S_7455.d[18].get() - (k_7454.dt_.get() * 0.6))));;
        lf_7459 = (m::sq(m::sin((S_7455.d[18].get() * 3.141592653589793))) * (w_7457.get(11) * 0.7));;
        if (lf_7459 < 0.004) {
            lf_7459 = 0.0;;
        }
        S_7455.d[23].set(lf_7459);;
        S_7455.d[24].set((if (S_7455.d[22].get() > 27.0) { lf_7459 } else { 0.0 }));;
        S_7455.d[25].set((if (S_7455.d[22].get() > 27.0) { 0.0 } else { lf_7459 }));;
        sf_7460 = { let t3 = S_7455.sfr_.get(); if t3.some() { t3 } else { {  let t4 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(137)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(34.0), top_: Cell::new(1.0), base_: Cell::new(16.0), ground_: Cell::new(23.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.3), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([34.0, 76.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); S_7455.sfr_.set(t4.clone()); t4 } } };
        let _ = self.f_step_599(&sf_7460, w_7457.get(10), k_7454.t_.get());
        if (sf_7460.flash_.get() > lf_7459) {
            lf_7459 = {  let t5 = {  let t6 = sf_7460.flash_.get(); S_7455.d[24].set(t6); t6 }; S_7455.d[23].set(t5); t5 };;
            S_7455.d[25].set(0.0);;
            S_7455.d[21].set(sf_7460.fx_.get());;
            S_7455.d[22].set(40.0);;
        }
        if ((on_7456 > 4.0) && (on_7456 < 9.0)) {
            S_7455.d[26].set(m::min(10.0, (S_7455.d[26].get() + k_7454.dt_.get())));;
            S_7455.d[27].set(-1.0);;
        } else {
            if ((on_7456 > 1.0) || (k_7454.dw_.get() < 0.6)) {
                S_7455.d[26].set(0.0);;
                S_7455.d[27].set(-1.0);;
            } else {
                if (S_7455.d[26].get() >= 6.0) {
                    S_7455.d[27].set(0.0);;
                }
                S_7455.d[26].set(0.0);;
            }
        }
        if (S_7455.d[27].get() >= 0.0) {
            {  let t7 = S_7455.d[27].get(); let t8 = (t7 + k_7454.dt_.get()); S_7455.d[27].set(t8);  };
            if (S_7455.d[27].get() > 78.0) {
                S_7455.d[27].set(-1.0);;
            }
        }
        {  let t9 = self.f_clamp_2_0((S_7455.d[28].get() + (k_7454.dt_.get() * (if (S_7455.d[27].get() > 5.0) { 0.17 } else { (if ((on_7456 < 2.0) && (k_7454.dw_.get() > 0.6)) { (-0.1) } else { (-0.3) }) }))), 0, 1); S_7455.d[28].set(t9); };
        return lf_7459;
    }

    fn f_ride_1006(&self, k_7260: &R<S12>, S_7261: &R<S8>, on_7262: f64, fresh_7263: bool) {
        let mut d_7264: f64 = f64::NAN;
        let mut v_7265: f64 = f64::NAN;
        if fresh_7263 {
            S_7261.d[3].set((if tr(self.g_RUN_6574.getf(on_7262)) { (44.0 + 1e-9) } else { (66.0 - 1e-9) }));;
            S_7261.d[5].set(1.0);;
            S_7261.d[6].set(1e-9);;
        }
        if !tr(self.g_RUN_6574.getf(on_7262)) {
            S_7261.d[5].set(1.0);;
        }
        if (S_7261.d[6].get() > 0.0) {
            if (((S_7261.d[5].get() > 0.0) && (S_7261.d[3].get() > 60.0)) && !tr(self.g_RUN_6574.getf(on_7262))) {
                S_7261.d[6].set(5.0);;
            }
            {  let t0 = S_7261.d[6].get(); let t1 = (t0 - k_7260.dt_.get()); S_7261.d[6].set(t1);  };
            S_7261.d[4].set(0.0);;
            if (S_7261.d[6].get() <= 0.0) {
                S_7261.d[5].set((-(S_7261.d[5].get())));;
            }
            return;
        }
        d_7264 = (if (S_7261.d[5].get() > 0.0) { (66.0 - S_7261.d[3].get()) } else { (S_7261.d[3].get() - 14.0) });;
        v_7265 = (m::min(5.2, (0.35 + (m::max(0.0, d_7264) * 0.9))) * S_7261.d[5].get());;
        {  let t2 = self.f_near_948_0(S_7261.d[4].get(), v_7265, (k_7260.dt_.get() * 3.0)); S_7261.d[4].set(t2); };
        {  let t3 = S_7261.d[3].get(); let t4 = (t3 + (S_7261.d[4].get() * k_7260.dt_.get())); S_7261.d[3].set(t4);  };
        if ((d_7264 < 0.08) && ((S_7261.d[4].get() * S_7261.d[5].get()) > 0.0)) {
            S_7261.d[3].set((if (S_7261.d[5].get() > 0.0) { (66.0 - 1e-9) } else { (14.0 + 1e-9) }));;
            S_7261.d[6].set((if (S_7261.d[5].get() > 0.0) { 6.0 } else { 0.6 }));;
        }
    }

    fn f_skyfill_982(&self, k_6982: &R<S12>, S_6983: &R<S8>, Q_6984: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6985: i64 = 0;
        let mut x_6986: i64 = 0;
        let mut j_6987: i64 = 0;
        let mut t_6988: f64 = f64::NAN;
        let mut a_6989: Arr<f64> = <Arr<f64>>::u();
        let mut b_6990: Arr<f64> = <Arr<f64>>::u();
        let mut c_6991: i64 = 0;
        let mut t_2_9897: f64 = f64::NAN;
        y_6985 = 0;;
        'l1: while (y_6985 < 34) {
            t_6988 = self.f_clamp_2_0(((y_6985 as f64) / 23.0), 0, 1);;
            t_2_9897 = m::pow(t_6988, 1.05);;
            if (t_2_9897 < 0.55) {
                a_6989 = Q_6984.get(0);;
                b_6990 = Q_6984.get(1);;
                t_2_9897 = (t_2_9897 / 0.55);;
            } else {
                a_6989 = Q_6984.get(1);;
                b_6990 = Q_6984.get(2);;
                t_2_9897 = ((t_2_9897 - 0.55) / 0.45);;
            }
            c_6991 = 0;;
            'l2: while (c_6991 < 3) {
                self.g_SO_6539.set(c_6991, (a_6989.get(c_6991) + ((b_6990.get(c_6991) - a_6989.get(c_6991)) * t_2_9897)));;
                c_6991 = c_6991 + 1;
            }
            x_6986 = 0;; j_6987 = ((y_6985 * 128) * 3);;
            'l3: while (x_6986 < 128) {
                l_g_fb_5.set(j_6987, self.g_SO_6539.get(0));;
                l_g_fb_5.set((j_6987 + 1), self.g_SO_6539.get(1));;
                l_g_fb_5.set((j_6987 + 2), self.g_SO_6539.get(2));;
                x_6986 = x_6986 + 1; j_6987 = (j_6987 + 3);;
            }
            y_6985 = y_6985 + 1;
        }
    }

    fn f_hsh_84_0(&self, n_796: i64) -> f64 {
        let mut n_2_7741: f64 = f64::NAN;
        n_2_7741 = (m::sin((((n_796 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7741 - (i64f(m::floor(n_2_7741)) as f64));
    }

    fn f_dot9_981_0(&self, x_6977: i64, y_6978: i64, q_6979: &Arr<f64>, a_6980: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6980 = a_6980;
        let mut n_6981: i64 = 0;
        let mut x_2_9895: i64 = 0;
        let mut y_2_9896: i64 = 0;
        x_2_9895 = x_6977;;
        y_2_9896 = y_6978;;
        if ((((x_2_9895 < 0) || (x_2_9895 >= 128)) || (y_2_9896 < 0)) || (y_2_9896 >= 64)) {
            return;
        }
        n_6981 = (((y_2_9896 * 128) + x_2_9895) * 3);
        if a_6980.is_nan() {
            a_6980 = 1.0;;
        }
        { let t0 = n_6981; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6979.get(0) - (l_g_fb_5.geti(n_6981) as f64)) * a_6980)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6981 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6979.get(1) - (l_g_fb_5.geti((n_6981 + 1)) as f64)) * a_6980)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6981 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6979.get(2) - (l_g_fb_5.geti((n_6981 + 2)) as f64)) * a_6980)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_starry_986(&self, k_7034: &R<S12>, S_7035: &R<S8>) {
        let mut i_7036: i64 = 0;
        let mut v_7037: f64 = f64::NAN;
        let mut x_7038: i64 = 0;
        let mut y_7039: i64 = 0;
        v_7037 = (k_7034.nW_.get() * k_7034.clr_.get());
        if (v_7037 < 0.05) {
            return;
        }
        i_7036 = 0;;
        'l1: while (i_7036 < 46) {
            'c1: {
                x_7038 = (i32f((self.f_hsh_84_0(((i_7036 * 7) + 5)) * 128.0)) | i32i(0));;
                y_7039 = (i32f((self.f_hsh_84_0(((i_7036 * 5) + 9)) * 20.0)) | i32i(0));;
                if (((x_7038 - 66).abs() < 8) && ((y_7039 - 8).abs() < 8)) {
                    break 'c1;
                }
                self.f_dot9_981_0(x_7038, y_7039, &self.f_C_1(&(if ((i_7036 % 5) != 0) { Arr::of(vec![196.0, 212.0, 252.0]) } else { Arr::of(vec![255.0, 244.0, 216.0]) })), ((v_7037 * (0.4 + (0.4 * self.f_hsh_84_0(i_7036)))) * (0.85 + (0.15 * m::sin(((k_7034.t_.get() * 0.7) + (i_7036 as f64)))))));
            }
            i_7036 = i_7036 + 1;
        }
    }

    fn f_dot9_981_1(&self, x_6977: f64, y_6978: f64, q_6979: &Arr<f64>, a_6980: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6980 = a_6980;
        let mut n_6981: i64 = 0;
        let mut x_2_9895: i64 = 0;
        let mut y_2_9896: i64 = 0;
        x_2_9895 = i64f(m::round(x_6977));;
        y_2_9896 = i64f(m::round(y_6978));;
        if ((((x_2_9895 < 0) || (x_2_9895 >= 128)) || (y_2_9896 < 0)) || (y_2_9896 >= 64)) {
            return;
        }
        n_6981 = (((y_2_9896 * 128) + x_2_9895) * 3);
        if a_6980.is_nan() {
            a_6980 = 1.0;;
        }
        { let t0 = n_6981; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6979.get(0) - (l_g_fb_5.geti(n_6981) as f64)) * a_6980)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6981 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6979.get(1) - (l_g_fb_5.geti((n_6981 + 1)) as f64)) * a_6980)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6981 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6979.get(2) - (l_g_fb_5.geti((n_6981 + 2)) as f64)) * a_6980)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_meteor_1031(&self, k_7486: &R<S12>, S_7487: &R<S8>) {
        let mut v_7488: f64 = f64::NAN;
        let mut p_7489: f64 = f64::NAN;
        let mut i_7490: i64 = 0;
        let mut x_7491: f64 = f64::NAN;
        let mut y_7492: f64 = f64::NAN;
        let mut n_7493: i64 = 0;
        v_7488 = (k_7486.nW_.get() * (S_7487.w_.r().get(0) + S_7487.w_.r().get(2)));
        p_7489 = ((S_7487.d[7].get() % 18.0) / 1.6);
        if ((v_7488 < 0.3) || (p_7489 > 1.0)) {
            return;
        }
        n_7493 = (i64f(m::floor((S_7487.d[7].get() / 18.0))) % 3);;
        x_7491 = (vg(&([34.0, 74.0, 52.0]), n_7493) + (p_7489 * 24.0));;
        y_7492 = (vg(&([3.0, 2.0, 5.0]), n_7493) + (p_7489 * 9.0));;
        i_7490 = 0;;
        'l1: while (i_7490 < 9) {
            self.f_dot9_981_1((x_7491 - ((i_7490 * 1) as f64)), (y_7492 - ((i_7490 as f64) * 0.375)), &self.f_C_1(&Arr::of(vec![240.0, 244.0, 255.0])), ((v_7488 * m::sin((p_7489 * 3.141592653589793))) * (1.0 - ((i_7490 as f64) / 9.0))));
            i_7490 = i_7490 + 1;
        }
    }

    fn f_halo_621_0(&self, cx_4178: i64, cy_4179: i64, r_4180: i64, q_4181: &Arr<f64>, a_4182: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4178 = cx_4178;
        let mut cy_4179 = cy_4179;
        let mut i_4183: i64 = 0;
        let mut j_4184: i64 = 0;
        let mut rr_4185: i64 = 0;
        let mut v_4186: i64 = 0;
        let mut n_4187: i64 = 0;
        let mut f_4188: f64 = f64::NAN;
        let mut q_2_8929: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8931: f64 = f64::NAN;
        rr_4185 = (r_4180 * r_4180);
        q_2_8929 = self.f_C_1(&q_4181);;
        cx_4178 = (i32i(cx_4178) | i32i(0));;
        cy_4179 = (i32i(cy_4179) | i32i(0));;
        j_4184 = (-r_4180).max((-cy_4179));;
        'l1: while ((j_4184 <= r_4180) && ((cy_4179 + j_4184) < 64)) {
            i_4183 = (-r_4180).max((-cx_4178));;
            'l2: while ((i_4183 <= r_4180) && ((cx_4178 + i_4183) < 128)) {
                'c2: {
                    v_4186 = ((i_4183 * i_4183) + (j_4184 * j_4184));;
                    if (v_4186 >= rr_4185) {
                        break 'c2;
                    }
                    v_2_8931 = (1.0 - (m::sqrt((v_4186 as f64)) / (r_4180 as f64)));;
                    v_2_8931 = (v_2_8931 * ((a_4182 * (0.5 + (0.5 * v_2_8931))) * 1.5));;
                    n_4187 = (((((cy_4179 + j_4184) * 128) + cx_4178) + i_4183) * 3);
                    f_4188 = (1.0 / 255.0);
                    { let t0 = n_4187; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.geti(n_4187)) as f64) * q_2_8929.get(0)) * f_4188) * v_2_8931)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_4187 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.geti((n_4187 + 1))) as f64) * q_2_8929.get(1)) * f_4188) * v_2_8931)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_4187 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.geti((n_4187 + 2))) as f64) * q_2_8929.get(2)) * f_4188) * v_2_8931)); l_g_fb_5.set(t6, t8);  };
                }
                i_4183 = i_4183 + 1;
            }
            j_4184 = j_4184 + 1;
        }
    }

    fn f_lights9_987(&self, k_7040: &R<S12>, S_7041: &R<S8>) {
        let mut v_7042: f64 = f64::NAN;
        let mut x_7043: i64 = 0;
        let mut y_7044: i64 = 0;
        let mut d_7045: f64 = f64::NAN;
        let mut v_2_9920: f64 = f64::NAN;
        let mut y_3_9922: i64 = 0;
        let mut x_3_9924: i64 = 0;
        let mut d_3_9926: f64 = f64::NAN;
        let mut d_4_9927: Arr<f64> = <Arr<f64>>::u();
        v_7042 = (k_7040.sun_.get() * (1.0 - self.f_smooth01_150_3(S_7041.w_.r().get(10), 0, 0.5)));
        if (v_7042 > 0.03) {
            self.f_halo_621_0(57, 21, 24, &(if (S_7041.w_.r().get(1) > 0.4) { Arr::of(vec![255.0, 180.0, 156.0]) } else { (if (S_7041.w_.r().get(2) > 0.4) { Arr::of(vec![255.0, 240.0, 140.0]) } else { Arr::of(vec![255.0, 204.0, 116.0]) }) }), (0.5 * v_7042));
            y_7044 = (-5);;
            'l1: while (y_7044 <= 5) {
                x_7043 = (-5);;
                'l2: while (x_7043 <= 5) {
                    d_7045 = (5.2 - m::sqrt((((x_7043 * x_7043) + (y_7044 * y_7044)) as f64)));;
                    if (d_7045 > 0.0) {
                        self.f_dot9_981_0((57 + x_7043), (21 + y_7044), &self.f_C_1(&Arr::of(vec![255.0, 251.0, 208.0])), (m::min(1.0, d_7045) * v_7042));
                    }
                    x_7043 = x_7043 + 1;
                }
                y_7044 = y_7044 + 1;
            }
        }
        v_2_9920 = (k_7040.moon_.get() * (1.0 - self.f_smooth01_150_3(S_7041.w_.r().get(10), 0, 0.5)));;
        if (v_2_9920 > 0.03) {
            self.f_halo_621_0(66, 8, 17, &Arr::of(vec![108.0, 140.0, 216.0]), (0.36 * v_2_9920));
            y_3_9922 = (-5);;
            'l3: while (y_3_9922 <= 5) {
                x_3_9924 = (-5);;
                'l4: while (x_3_9924 <= 5) {
                    d_3_9926 = (4.6 - m::sqrt((((x_3_9924 * x_3_9924) + (y_3_9922 * y_3_9922)) as f64)));;
                    if (d_3_9926 > 0.0) {
                        self.f_dot9_981_0((66 + x_3_9924), (8 + y_3_9922), &self.f_C_1(&Arr::of(vec![255.0, 248.0, 228.0])), (m::min(1.0, d_3_9926) * v_2_9920));
                    }
                    x_3_9924 = x_3_9924 + 1;
                }
                y_3_9922 = y_3_9922 + 1;
            }
            d_4_9927 = self.f_C_1(&Arr::of(vec![212.0, 216.0, 224.0]));;
            self.f_dot9_981_0((66 - 2), (8 - 3), &d_4_9927, (v_2_9920 * 0.8));
            self.f_dot9_981_0((66 - 3), (8 - 2), &d_4_9927, v_2_9920);
            self.f_dot9_981_0((66 - 2), (8 - 2), &d_4_9927, v_2_9920);
            self.f_dot9_981_0((66 - 1), (8 - 2), &d_4_9927, v_2_9920);
            self.f_dot9_981_0((66 - 3), (8 - 1), &d_4_9927, v_2_9920);
            self.f_dot9_981_0((66 - 2), (8 - 1), &d_4_9927, (v_2_9920 * 0.7));
            self.f_dot9_981_0((66 + 2), 8, &d_4_9927, (v_2_9920 * 0.7));
            self.f_dot9_981_0((66 + 3), 8, &d_4_9927, (v_2_9920 * 0.7));
            self.f_dot9_981_0((66 + 2), (8 + 1), &d_4_9927, (v_2_9920 * 0.6));
        }
    }

    fn f_upadd_983(&self, md_6992: &Ta<f32>, m0_6993: &Ta<f32>, m1_6994: &Ta<f32>, m2_6995: &Ta<f32>, wi_6996: f64, cx_6997: f64, dv_6998: f64, uv_6999: f64, nv_7000: f64) {
        let l_g_UD_6545 = self.g_UD_6545.sl();
        let l_g_UV9_6546 = self.g_UV9_6546.sl();
        let l_g_UA_6547 = self.g_UA_6547.sl();
        let mut fl_7001: i64 = 0;
        let mut f_7002: f64 = f64::NAN;
        let mut x_7003: i64 = 0;
        let mut y_7004: i64 = 0;
        let mut p_7005: f64 = f64::NAN;
        let mut p2_7006: f64 = f64::NAN;
        let mut q_7007: i64 = 0;
        let mut r_7008: f64 = f64::NAN;
        let mut o_7009: i64 = 0;
        let mut e_7010: f64 = f64::NAN;
        let mut u_7011: f64 = f64::NAN;
        let mut s0_7012: f64 = f64::NAN;
        let mut h_7013: bool = false;
        fl_7001 = i64f(m::floor((-cx_6997)));
        f_7002 = ((-cx_6997) - (fl_7001 as f64));
        o_7009 = 0;
        s0_7012 = ((((fl_7001 % 192) + 192) % 192) as f64);
        h_7013 = (f_7002 < 0.5);
        y_7004 = 0;;
        'l1: while (y_7004 < 27) {
            q_7007 = (y_7004 * 192);;
            p_7005 = s0_7012;;
            x_7003 = 0;;
            'l2: while (x_7003 < 128) {
                p2_7006 = (if ((p_7005 + 1.0) == 192.0) { 0.0 } else { (p_7005 + 1.0) });;
                e_7010 = md_6992.getf(((q_7007 as f64) + p_7005));;
                e_7010 = (e_7010 + ((md_6992.getf(((q_7007 as f64) + p2_7006)) - e_7010) * f_7002));;
                { let t0 = o_7009; let t1 = l_g_UD_6545.get(t0); let t2 = (t1 + (wi_6996 * e_7010)); l_g_UD_6545.set(t0, t2);  };
                if (e_7010 > (-0.95)) {
                    r_7008 = ((q_7007 as f64) + (if h_7013 { p_7005 } else { p2_7006 }));;
                    u_7011 = (wi_6996 * (e_7010 + 1.0));;
                    { let t3 = o_7009; let t4 = l_g_UV9_6546.get(t3); let t5 = (t4 + (u_7011 * (((m0_6993.getf(r_7008) * dv_6998) + (m1_6994.getf(r_7008) * uv_6999)) + (m2_6995.getf(r_7008) * nv_7000)))); l_g_UV9_6546.set(t3, t5);  };
                    { let t6 = o_7009; let t7 = l_g_UA_6547.get(t6); let t8 = (t7 + u_7011); l_g_UA_6547.set(t6, t8);  };
                }
                p_7005 = p2_7006;;
                x_7003 = x_7003 + 1; o_7009 = o_7009 + 1;
            }
            y_7004 = y_7004 + 1;
        }
    }

    fn f_uprow_984(&self, R_7014: &Ta<f32>, L_7015: f64, M_7016: f64, lf_7017: f64, y_7018: i64) {
        let l_g_UD_6545 = self.g_UD_6545.sl();
        let l_g_UV9_6546 = self.g_UV9_6546.sl();
        let l_g_UA_6547 = self.g_UA_6547.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7019: i64 = 0;
        let mut o_7020: i64 = 0;
        let mut j_7021: i64 = 0;
        let mut d_7022: f64 = f64::NAN;
        let mut v_7023: f64 = f64::NAN;
        let mut f_7024: f64 = f64::NAN;
        let mut n_7025: i64 = 0;
        let mut n_2_9914: i64 = 0;
        o_7020 = (y_7018 * 128);
        j_7021 = (o_7020 * 3);
        x_7019 = 0;;
        'l1: while (x_7019 < 128) {
            'c1: {
                d_7022 = (l_g_UD_6545.get(o_7020) * 1.5);;
                if (d_7022 <= 0.02) {
                    break 'c1;
                }
                if (d_7022 > 1.0) {
                    d_7022 = 1.0;;
                }
                v_7023 = (l_g_UV9_6546.get(o_7020) / l_g_UA_6547.get(o_7020));;
                if (lf_7017 > 0.0) {
                    f_7024 = (1.0 - (m::sqrt(((((x_7019 as f64) - L_7015) * ((x_7019 as f64) - L_7015)) + ((((y_7018 as f64) - M_7016) * ((y_7018 as f64) - M_7016)) * 2.4))) / 34.0));;
                    if (f_7024 > 0.0) {
                        v_7023 = (v_7023 + ((f_7024 * lf_7017) * 0.8));;
                    }
                }
                n_7025 = (i32f((v_7023 * 24.0)) | i32i(0));;
                n_2_9914 = (if (n_7025 < 0) { 0 } else { (if (n_7025 > 23) { 23 } else { n_7025 }) });;
                n_2_9914 = (n_2_9914 * 3);;
                { let t0 = j_7021; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((R_7014.get(n_2_9914) - (l_g_fb_5.geti(j_7021) as f64)) * d_7022)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_7021 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((R_7014.get((n_2_9914 + 1)) - (l_g_fb_5.geti((j_7021 + 1)) as f64)) * d_7022)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_7021 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((R_7014.get((n_2_9914 + 2)) - (l_g_fb_5.geti((j_7021 + 2)) as f64)) * d_7022)); l_g_fb_5.set(t6, t8);  };
            }
            x_7019 = x_7019 + 1; j_7021 = (j_7021 + 3);; o_7020 = o_7020 + 1;
        }
    }

    fn f_upper_985(&self, k_7026: &R<S12>, S_7027: &R<S8>, Q_7028: &Arr<Arr<f64>>, lf_7029: f64) {
        let mut w_7030: Ta<f64> = <Ta<f64>>::u();
        let mut i_7031: i64 = 0;
        let mut m_7032: R<S18> = <R<S18>>::u();
        let mut R_7033: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9916: i64 = 0;
        w_7030 = S_7027.w_.get();
        R_7033 = self.f_rampF_978(&Arr::<Arr<f64>>::of(vec![Q_7028.get(3), Q_7028.get(4), Q_7028.get(4), Q_7028.get(5), Q_7028.get(5), Q_7028.get(6)]), 24);
        k_7026.RI_.set(R_7033.clone());;
        let _ = self.g_UD_6545.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_UV9_6546.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_UA_6547.fill(0.0, f64::NAN, f64::NAN);
        i_7031 = 0;;
        'l1: while (i_7031 < 12) {
            if (w_7030.get(i_7031) > 0.01) {
                m_7032 = self.g_CM_6517.get(i_7031);;
                self.f_upadd_983(&m_7032.d_.get(), &m_7032.v_.r().get(0), &m_7032.v_.r().get(1), &m_7032.v_.r().get(2), w_7030.get(i_7031), S_7027.cx_.r().get(i_7031), k_7026.dw_.get(), k_7026.uW_.get(), k_7026.nW_.get());
            }
            i_7031 = i_7031 + 1;
        }
        i_2_9916 = 0;;
        'l2: while (i_2_9916 < 27) {
            self.f_uprow_984(&R_7033, S_7027.d[21].get(), S_7027.d[22].get(), lf_7029, i_2_9916);
            i_2_9916 = i_2_9916 + 1;
        }
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S21>, hw_3881: [f64; 3], sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_8835: f64 = f64::NAN;
        let mut u_4_8837: f64 = f64::NAN;
        let mut n_2_8839: i64 = 0;
        let mut n_3_8840: i64 = 0;
        c_3884 = f_3880.c_.get();
        i_3885 = 0;;
        'l1: while (i_3885 < 8) {
            if tones_3883.clone().some() {
                u_3887 = (((i_3885 as f64) / 7.0) * ((tones_3883.len() - 1) as f64));;
                k_3888 = (tones_3883.len() - 2).min(i64f(m::floor(u_3887)));;
                u_3887 = (u_3887 - (k_3888 as f64));;
                n_3886 = 0;;
                'l2: while (n_3886 < 3) {
                    c_3884.set(((i_3885 * 3) + n_3886), (tones_3883.at(k_3888).get(n_3886) + ((tones_3883.at((k_3888 + 1)).get(n_3886) - tones_3883.at(k_3888).get(n_3886)) * u_3887)));;
                    n_3886 = n_3886 + 1;
                }
            } else {
                n_2_8839 = 0;;
                'l3: while (n_2_8839 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_8839), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_8839) * hw_3881[0]) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_8839) * hw_3881[1])) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_8839) * hw_3881[2])));;
                    n_2_8839 = n_2_8839 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_8835 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_8835)) + (self.f_lum_601(&b_3890) * u_2_8835)));;
                    n_3_8840 = 0;;
                    'l4: while (n_3_8840 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_8840) * (1.0 - u_2_8835)) + (b_3890.get(n_3_8840) * u_2_8835)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_8840); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_8840))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_8840 = n_3_8840 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_8837 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_8837)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_8837)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881[2])) - c_3884.get(23)) * u_4_8837)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S21>, hw_3847: [f64; 3]) {
        let mut m_3848: R<S25> = <R<S25>>::u();
        let mut w_3849: f64 = f64::NAN;
        let mut h_3850: f64 = f64::NAN;
        let mut s_3851: f64 = f64::NAN;
        let mut A_3852: Ta<f32> = <Ta<f32>>::u();
        let mut H_3853: Ta<f32> = <Ta<f32>>::u();
        let mut U_3854: Ta<f32> = <Ta<f32>>::u();
        let mut r_3855: f64 = f64::NAN;
        let mut x_3856: i64 = 0;
        let mut y_3857: f64 = f64::NAN;
        let mut p_3858: f64 = f64::NAN;
        let mut q_3859: f64 = f64::NAN;
        let mut X_3860: f64 = f64::NAN;
        let mut Y_3861: f64 = f64::NAN;
        let mut i_3862: i64 = 0;
        let mut j_3863: i64 = 0;
        let mut u_3864: f64 = f64::NAN;
        let mut v_3865: f64 = f64::NAN;
        let mut a_3866: f64 = f64::NAN;
        let mut b_3867: f64 = f64::NAN;
        let mut c_3868: f64 = f64::NAN;
        let mut d_3869: f64 = f64::NAN;
        let mut e_3870: f64 = f64::NAN;
        let mut t_3871: f64 = f64::NAN;
        let mut fx_3872: f64 = f64::NAN;
        let mut fy_3873: f64 = f64::NAN;
        let mut ax_3874: f64 = f64::NAN;
        let mut ay_3875: f64 = f64::NAN;
        let mut hu_3876: f64 = f64::NAN;
        let mut hd_3877: f64 = f64::NAN;
        let mut g_3878: f64 = f64::NAN;
        let mut q_2_8822: f64 = f64::NAN;
        m_3848 = f_3846.m_.get();
        w_3849 = m_3848.w_.get();
        h_3850 = m_3848.h_.get();
        s_3851 = (w_3849 + 2.0);
        A_3852 = m_3848.A_.get();
        H_3853 = m_3848.H_.get();
        U_3854 = m_3848.U_.get();
        r_3855 = f_3846.row_.get();
        t_3871 = (f_3846.t_.get() + f_3846.id_.get());
        fx_3872 = (0.17 / m_3848.sx_.get());
        fy_3873 = (0.17 / m_3848.sy_.get());
        ax_3874 = (2.5 * m_3848.sx_.get());
        ay_3875 = (2.1 * m_3848.sy_.get());
        hu_3876 = hw_3847[1];
        hd_3877 = (hw_3847[0] + hw_3847[2]);
        y_3857 = (if tr(f_3846.fresh_.get()) { 0.0 } else { r_3855 });;
        'l1: while (y_3857 < h_3850) {
            g_3878 = (1.0 - ((0.6 * y_3857) / h_3850));;
            x_3856 = 0;;
            'l2: while ((x_3856 as f64) < w_3849) {
                'c2: {
                    p_3858 = ((y_3857 * w_3849) + (x_3856 as f64));;
                    q_3859 = ((((y_3857 + 1.0) * s_3851) + (x_3856 as f64)) + 1.0);;
                    if (((((A_3852.getf(q_3859) + A_3852.getf((q_3859 - 1.0))) + A_3852.getf((q_3859 + 1.0))) + A_3852.getf((q_3859 - s_3851))) + A_3852.getf((q_3859 + s_3851))) == 0.0) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    X_3860 = (((x_3856 + 1) as f64) + ((self.f_nz_591(((x_3856 as f64) * fx_3872), ((y_3857 * fy_3873) + (t_3871 * 0.1))) * ax_3874) * g_3878));;
                    Y_3861 = ((y_3857 + 1.0) + ((self.f_nz_591((((x_3856 as f64) * fx_3872) + 31.0), (((y_3857 * fy_3873) + (t_3871 * 0.13)) + 9.0)) * ay_3875) * g_3878));;
                    if (X_3860 < 1.0) {
                        X_3860 = 1.0;;
                    } else {
                        if (X_3860 > w_3849) {
                            X_3860 = w_3849;;
                        }
                    }
                    if (Y_3861 < 1.0) {
                        Y_3861 = 1.0;;
                    } else {
                        if (Y_3861 > h_3850) {
                            Y_3861 = h_3850;;
                        }
                    }
                    i_3862 = (i32f(X_3860) | i32i(0));;
                    j_3863 = (i32f(Y_3861) | i32i(0));;
                    u_3864 = (X_3860 - (i_3862 as f64));;
                    v_3865 = (Y_3861 - (j_3863 as f64));;
                    q_2_8822 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_8822) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_8822 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_8822 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_8822 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_8822) * a_3866) + (H_3853.getf((q_2_8822 + 1.0)) * b_3867)) + (H_3853.getf((q_2_8822 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_8822 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_8822) * a_3866) + (U_3854.getf((q_2_8822 + 1.0)) * b_3867)) + (U_3854.getf((q_2_8822 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_8822 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3893: &R<S21>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S21>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S25> = <R<S25>>::u();
        let mut R_3902: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3903: i64 = 0;
        let mut x_3904: i64 = 0;
        let mut y_3905: f64 = f64::NAN;
        let mut r_3906: [f64; 4] = <[f64; 4]>::u();
        let mut a_3907: f64 = f64::NAN;
        let mut e_3908: f64 = f64::NAN;
        let mut j_3909: f64 = f64::NAN;
        let mut d_3910: i64 = 0;
        let mut xs_3911: i64 = 0;
        let mut x0_3912: f64 = f64::NAN;
        let mut x1_3913: f64 = f64::NAN;
        let mut sl_3914: f64 = f64::NAN;
        let mut n_3915: f64 = f64::NAN;
        let mut c_3916: Ta<f64> = <Ta<f64>>::u();
        let mut K_3917: f64 = f64::NAN;
        m_3901 = f_3895.m_.get();
        R_3902 = m_3901.rn_.get();
        c_3916 = f_3895.c_.get();
        K_3917 = (148.0 * m_3901.sx_.get());
        i_3903 = 0;;
        'l1: while (i_3903 < R_3902.len()) {
            r_3906 = R_3902.get(i_3903);;
            x0_3912 = ((if m_3901.fl_.get() { (((148 - 10) as f64) - r_3906[1]) } else { (r_3906[0] + 10.0) }) * m_3901.sx_.get());;
            x1_3913 = ((if m_3901.fl_.get() { (((148 - 10) as f64) - r_3906[0]) } else { (r_3906[1] + 10.0) }) * m_3901.sx_.get());;
            sl_3914 = (((if m_3901.fl_.get() { (-1) } else { 1 }) as f64) * r_3906[3]);;
            x_3904 = i64f(m::ceil(x0_3912));;
            'l2: while (((x_3904 as f64) < x1_3913) && ((x_3904 as f64) < K_3917)) {
                'c2: {
                    if (m_3901.by_.r().geti(x_3904) < 0) {
                        break 'c2;
                    }
                    e_3908 = ((m::min(m::min(1.0, ((((x_3904 as f64) - x0_3912) + 1.0) / (7.0 * m_3901.sx_.get()))), ((x1_3913 - (x_3904 as f64)) / (7.0 * m_3901.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3904 as f64) * 0.23) / m_3901.sx_.get()) + 7.0), ((f_3895.t_.get() * 0.14) + ((i_3903 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3904 as f64) * 0.7), ((f_3895.t_.get() * 0.3) + 20.0))))) * f_3895.rain_.get());;
                    if (e_3908 <= 0.02) {
                        break 'c2;
                    }
                    y_3905 = (m_3901.Y_.get() + (m_3901.by_.r().geti(x_3904) as f64));;
                    n_3915 = m::min((r_3906[2] * m_3901.sy_.get()), ((self.f_gnd_603_0(&f_3895, (x_3904 + X_3899)) - y_3905) + 1.0));;
                    d_3910 = 0;;
                    'l3: while ((d_3910 as f64) < n_3915) {
                        'c3: {
                            xs_3911 = ((X_3899 + x_3904) - i64f(m::round(((((y_3905 + (d_3910 as f64)) - m_3901.Y_.get()) - (26.0 * m_3901.sy_.get())) * sl_3914))));;
                            if (((((((xs_3911 as f64) < f_3895.x0_.get()) || ((xs_3911 as f64) >= f_3895.x1_.get())) || ((y_3905 + (d_3910 as f64)) < f_3895.y0_.get())) || ((y_3905 + (d_3910 as f64)) >= f_3895.y1_.get())) || ((y_3905 + (d_3910 as f64)) >= bh_3898)) || (mask_3900.clone().some() && !tr(mask_3900.getf((((y_3905 + (d_3910 as f64)) * bw_3897) + (xs_3911 as f64)))))) {
                                break 'c3;
                            }
                            a_3907 = (e_3908 * (1.0 - ((d_3910 as f64) / n_3915)));;
                            j_3909 = ((((y_3905 + (d_3910 as f64)) * bw_3897) + (xs_3911 as f64)) * 3.0);;
                            { let t0 = j_3909; let t1 = buf_3896.getif(t0); let t2 = ((t1 as f64) + ((c_3916.get(6) - (buf_3896.getif(j_3909) as f64)) * a_3907)); buf_3896.setf(t0, t2);  };
                            { let t3 = (j_3909 + 1.0); let t4 = buf_3896.getif(t3); let t5 = ((t4 as f64) + ((c_3916.get(7) - (buf_3896.getif((j_3909 + 1.0)) as f64)) * a_3907)); buf_3896.setf(t3, t5);  };
                            { let t6 = (j_3909 + 2.0); let t7 = buf_3896.getif(t6); let t8 = ((t7 as f64) + ((c_3916.get(8) - (buf_3896.getif((j_3909 + 2.0)) as f64)) * a_3907)); buf_3896.setf(t6, t8);  };
                        }
                        d_3910 = d_3910 + 1;
                    }
                }
                x_3904 = x_3904 + 1;
            }
            i_3903 = i_3903 + 1;
        }
    }

    fn f_R_607(&self, sd_3924: f64, r_3935: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3924, (50 + { let o_ = r_3935.get(); r_3935.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S21>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S21>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S25> = <R<S25>>::u();
        let mut sd_3924: f64 = f64::NAN;
        let mut i_3925: i64 = 0;
        let mut k_3926: i64 = 0;
        let mut x_3927: i64 = 0;
        let mut y_3928: f64 = f64::NAN;
        let mut y0_3929: f64 = f64::NAN;
        let mut g_3930: f64 = f64::NAN;
        let mut n_3931: i64 = 0;
        let mut d_3932: i64 = 0;
        let mut v_3933: f64 = f64::NAN;
        let mut run_3934: f64 = f64::NAN;
        let r_3935 = Cell::new(0);
        let mut bn_3936: i64 = 0;
        let mut bx_3937: f64 = f64::NAN;
        let mut by_3938: f64 = f64::NAN;
        let mut len_3939: f64 = f64::NAN;
        let mut ok_3940: i64 = 0;
        let mut S_3941: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3942: i64 = 0;
        let mut best_3943: i64 = 0;
        let mut bo_3944: f64 = f64::NAN;
        let mut xx_3945: f64 = f64::NAN;
        let mut lean_3946: f64 = f64::NAN;
        let mut lean_2_8858: f64 = f64::NAN;
        let mut run_2_8859: i64 = 0;
        let mut x_3_8861: i64 = 0;
        let mut k_3_8863: i64 = 0;
        let mut k_4_8864: f64 = f64::NAN;
        let mut k_5_8865: i64 = 0;
        let mut k_6_8866: i64 = 0;
        let mut k_7_8867: i64 = 0;
        let mut y0_3_8869: f64 = f64::NAN;
        let mut g_3_8871: f64 = f64::NAN;
        let mut n_3_8873: f64 = f64::NAN;
        let mut y_3_8876: f64 = f64::NAN;
        let mut y_4_8877: i64 = 0;
        let mut v_3_8879: f64 = f64::NAN;
        let mut v_4_8880: f64 = f64::NAN;
        let mut xx_2_8881: f64 = f64::NAN;
        let mut d_2_8882: i64 = 0;
        let mut i_3_8884: i64 = 0;
        let mut bn_3_8886: i64 = 0;
        m_3923 = f_3918.m_.get();
        sd_3924 = ((f_3918.id_.get() + (f_3918.storm_.get() * 31.0)) + (f_3918.nb_.get() * 7.0));
        r_3935.set(0);
        S_3941 = Arr::<[f64; 3]>::of(vec![]);
        best_3943 = (-1);
        bo_3944 = -1.0;
        f_3918.pn_.set(0.0);;
        f_3918.bid_.set(f_3918.nb_.get());;
        lean_3946 = ((f_3918.free_.get()[0] + f_3918.free_.get()[1]) / 2.0);;
        run_3934 = (((f_3918.free_.get()[1] - f_3918.free_.get()[0]) * 0.5) + 6.0);;
        tr_3942 = 0;;
        'l1: while (tr_3942 < 18) {
            'c1: {
                x_3927 = i64f(m::round((lean_3946 + (((self.f_R_607(sd_3924, &r_3935) * 2.0) - 1.0) * run_3934))));;
                if (((x_3927 as f64) < (f_3918.x0_.get() + 4.0)) || ((x_3927 as f64) > (f_3918.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3926 = (x_3927 - X_3919);;
                if (((k_3926 < 0) || ((k_3926 as f64) >= m_3923.w_.get())) || (m_3923.by_.r().geti(k_3926) < 0)) {
                    break 'c1;
                }
                y0_3929 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3926) as f64));;
                g_3930 = self.f_gnd_603_0(&f_3918, x_3927);;
                ok_3940 = { let a_ = 0; n_3931 = a_; a_ };;
                y_3928 = y0_3929;;
                'l2: while (y_3928 < g_3930) {
                    n_3931 = n_3931 + 1;
                    if (!mask_3922.clone().some() || ((tr(mask_3922.getf(((y_3928 * bw_3920) + (x_3927 as f64)))) && tr(mask_3922.getf((((y_3928 * bw_3920) + (x_3927 as f64)) + 2.0)))) && tr(mask_3922.getf((((y_3928 * bw_3920) + (x_3927 as f64)) - 2.0))))) {
                        ok_3940 = ok_3940 + 1;
                    }
                    y_3928 = y_3928 + 1.0;
                }
                if (n_3931 < 4) {
                    break 'c1;
                }
                v_3933 = (((((ok_3940 as f64) / (n_3931 as f64)) + (0.35 * m::min(1.0, (((m_3923.by_.r().geti(k_3926) - m_3923.ty_.r().geti(k_3926)) as f64) / (17.0 * m_3923.sy_.get()))))) - ((0.25 * m::abs(((x_3927 as f64) - f_3918.px_.get()))) / (f_3918.x1_.get() - f_3918.x0_.get()))) + (0.1 * self.f_R_607(sd_3924, &r_3935)));;
                if ((((ok_3940 as f64) / (n_3931 as f64)) > 0.6) && (v_3933 > bo_3944)) {
                    bo_3944 = v_3933;;
                    best_3943 = x_3927;;
                }
            }
            tr_3942 = tr_3942 + 1;
        }
        if (best_3943 < 0) {
            return;
        }
        x_3_8861 = best_3943;;
        k_3_8863 = (x_3_8861 - X_3919);;
        y0_3_8869 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_8863) as f64));;
        g_3_8871 = self.f_gnd_603_0(&f_3918, x_3_8861);;
        f_3918.bx_.set((x_3_8861 as f64));;
        f_3918.by_.set(y0_3_8869);;
        n_3_8873 = (g_3_8871 - y0_3_8869);;
        lean_2_8858 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_8879 = 0.0;;
        run_2_8859 = 0;;
        xx_3945 = (x_3_8861 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_8876 = (y0_3_8869 - 3.0);;
        'l3: while (y_3_8876 < g_3_8871) {
            if ({ let o_ = run_2_8859; run_2_8859 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_8861 as f64))) > (3.0 + (n_3_8873 * 0.2))) { (if (xx_3945 > (x_3_8861 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_8864 = self.f_R_607(sd_3924, &r_3935);;
                v_3_8879 = (((d_3932 as f64) * (if (k_4_8864 < 0.3) { 0.2 } else { (if (k_4_8864 < 0.65) { 0.5 } else { (if (k_4_8864 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8858);;
                run_2_8859 = (if ((v_3_8879 * v_3_8879) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_8879), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_8865 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_8876, (if (y_3_8876 < y0_3_8869) { (0.35 + (0.2 * ((y_3_8876 - y0_3_8869) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_8865 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_8865 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_8865) {
                    self.f_put_606(bn_3936, y_3_8876, (if (y_3_8876 < y0_3_8869) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_8865 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_8876, v_3_8879]);
            y_3_8876 = y_3_8876 + 1.0;
        }
        bn_3_8886 = (if (n_3_8873 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_8884 = 0;;
        'l5: while (i_3_8884 < bn_3_8886) {
            'c5: {
                k_6_8866 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8884 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_8886 as f64))) * n_3_8873))));;
                if (k_6_8866 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_8866)[0];;
                by_3938 = S_3941.at(k_6_8866)[1];;
                d_2_8882 = (if ((i_3_8884 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_8882 = (-d_2_8882);;
                }
                len_3939 = m::min(((g_3_8871 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_8873)))) as f64));;
                v_4_8880 = ((d_2_8882 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_8881 = (bx_3937 + (d_2_8882 as f64));;
                y_4_8877 = 1;;
                'l6: while ((y_4_8877 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_8881)), (by_3938 + (y_4_8877 as f64)), (0.72 - ((0.5 * (y_4_8877 as f64)) / len_3939)), &f_3918);
                    k_7_8867 = i64f(m::round(xx_2_8881));;
                    xx_2_8881 = (xx_2_8881 + (v_4_8880 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_8881)) - k_7_8867)).abs() > 1) && ((y_4_8877 as f64) < len_3939)) {
                        self.f_put_606((k_7_8867 + d_2_8882), (by_3938 + (y_4_8877 as f64)), (0.66 - ((0.5 * (y_4_8877 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_8877 = y_4_8877 + 1;
                }
            }
            i_3_8884 = i_3_8884 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S21>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_7579: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_7579 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_7579; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_7579) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_7579 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_7579 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_7579 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_7579 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S21>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: [f64; 3], mask_3958: &Arr<f64>) {
        let mut i_3959: i64 = 0;
        let mut x_3960: i64 = 0;
        let mut y_3961: i64 = 0;
        let mut a_3962: f64 = f64::NAN;
        let mut k_3964: i64 = 0;
        let mut b_3965: f64 = f64::NAN;
        let mut core_3966: f64 = f64::NAN;
        let mut hr_3967: f64 = f64::NAN;
        let mut hg_3968: i64 = 0;
        let mut hb_3969: f64 = f64::NAN;
        let mut q_3970: f64 = f64::NAN;
        let mut q_2_8894: f64 = f64::NAN;
        b_3965 = f_3952.bolt_.get();
        core_3966 = m::min(1.0, (b_3965 * 1.25));
        hr_3967 = (210.0 + (45.0 * hw_3957[1]));
        hg_3968 = 200;
        hb_3969 = (255.0 - (40.0 * hw_3957[1]));
        if !same(f_3952.bid_.get(), f_3952.nb_.get()) {
            self.f_forge_605(&f_3952, X_3956, bw_3954, bh_3955, &mask_3958);
        }
        k_3964 = 0;;
        'l1: while (k_3964 < 2) {
            i_3959 = 0;;
            'l2: while ((i_3959 as f64) < f_3952.pn_.get()) {
                x_3960 = f_3952.pp_.r().geti((i_3959 * 2));;
                y_3961 = f_3952.pp_.r().geti(((i_3959 * 2) + 1));;
                a_3962 = f_3952.pa_.r().get(i_3959);;
                if !(k_3964 != 0) {
                    q_3970 = (((0.3 * b_3965) * a_3962) * a_3962);;
                    if (q_3970 > 0.02) {
                        self.f_dot_609((x_3960 - 1), y_3961, hr_3967, (hg_3968 as f64), hb_3969, q_3970, &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                        self.f_dot_609((x_3960 + 1), y_3961, hr_3967, (hg_3968 as f64), hb_3969, q_3970, &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                    }
                } else {
                    q_2_8894 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_8894)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_8894)), (hb_3969 + ((246.0 - hb_3969) * q_2_8894)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S21>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: [f64; 3], sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S25> = <R<S25>>::u();
        let mut c_3987: Ta<f64> = <Ta<f64>>::u();
        let mut w_3988: f64 = f64::NAN;
        let mut h_3989: f64 = f64::NAN;
        let mut X_3990: i64 = 0;
        let mut Y_3991: f64 = f64::NAN;
        let mut x_3992: f64 = f64::NAN;
        let mut y_3993: i64 = 0;
        let mut p_3994: f64 = f64::NAN;
        let mut a_3995: f64 = f64::NAN;
        let mut v_3996: f64 = f64::NAN;
        let mut g_3997: f64 = f64::NAN;
        let mut i_3998: i64 = 0;
        let mut j_3999: f64 = f64::NAN;
        let mut k_4000: f64 = f64::NAN;
        let mut q_4001: f64 = f64::NAN;
        let mut n_4002: f64 = f64::NAN;
        let mut H_4003: f64 = f64::NAN;
        let mut xa_4004: f64 = f64::NAN;
        let mut xb_4005: f64 = f64::NAN;
        let mut F_4006: f64 = f64::NAN;
        let mut e_4007: i64 = 0;
        let mut Z_4008: f64 = f64::NAN;
        let mut E_4009: R<S26> = <R<S26>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8896: f64 = f64::NAN;
        let mut R_2_8897: f64 = f64::NAN;
        let mut x_3_8900: f64 = f64::NAN;
        let mut x_4_8901: f64 = f64::NAN;
        let mut v_3_8903: f64 = f64::NAN;
        let mut v_4_8904: f64 = f64::NAN;
        let mut v_5_8905: f64 = f64::NAN;
        let mut v_6_8906: f64 = f64::NAN;
        let mut v_7_8907: f64 = f64::NAN;
        let mut v_8_8908: f64 = f64::NAN;
        let mut y_3_8910: f64 = f64::NAN;
        let mut y_4_8911: f64 = f64::NAN;
        let mut E_2_8913: R<S26> = <R<S26>>::u();
        let mut q_2_8914: f64 = f64::NAN;
        let mut p_3_8916: f64 = f64::NAN;
        let mut j_3_8919: f64 = f64::NAN;
        let mut i_3_8923: f64 = f64::NAN;
        m_3986 = f_3978.m_.get();
        c_3987 = f_3978.c_.get();
        e_4007 = 0;
        Z_4008 = m::min(1.0, (f_3978.sl_.get() * 7.0));
        lv_4013 = f_3978.levels_.get();
        if (!tr(f_3978.on_.get()) || !m_3986.clone().some()) {
            return;
        }
        w_3988 = m_3986.w_.get();;
        h_3989 = m_3986.h_.get();;
        L_4010 = m_3986.L_.r().get(0);;
        M_4011 = m_3986.L_.r().get(1);;
        X_3990 = i64f(m::round(f_3978.X_.get()));;
        Y_3991 = m_3986.Y_.get();;
        self.f_ramp_602(&f_3978, hw_3982, &sky_3983, &tones_3984);
        self.f_boil_600(&f_3978, hw_3982);
        hz_4014 = (if sky_3983.clone().some() { sky_3983.get((sky_3983.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3978.rain_.get() > 0.0) {
            self.f_rain_604(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, &mask_3985);
        }
        F_4006 = f_3978.flash_.get();;
        if (F_4006 > 0.01) {
            R_4012 = ((15.0 * m_3986.sx_.get()) + 2.0);;
            x_3992 = (-L_4010);;
            'l1: while (x_3992 < (w_3988 + M_4011)) {
                v_3996 = (((x_3992 + (X_3990 as f64)) - f_3978.fx_.get()) / R_4012);;
                m_3986.gx_.r().setf((x_3992 + 50.0), m::exp(((-v_3996) * v_3996)));;
                x_3992 = x_3992 + 1.0;
            }
            R_2_8897 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_8903 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_8897);;
                if (v_3_8903 > 0.0) {
                    v_3_8903 = (v_3_8903 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_8903) * v_3_8903)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_8910 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_8910 < h_3989) && ((y_3_8910 + Y_3991) < f_3978.y1_.get())) && ((y_3_8910 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_8910 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8900 = xa_4004;;
            'l4: while (x_3_8900 < xb_4005) {
                'c4: {
                    e_2_8896 = 0.0;;
                    if ((x_3_8900 < 0.0) || (x_3_8900 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_8900 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_8900 < 0.0) { (((y_3_8910 * L_4010) - 1.0) - x_3_8900) } else { (((y_3_8910 * M_4011) + x_3_8900) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_8896 = E_4009.m_.r().getf((if (x_3_8900 < 0.0) { (-1.0 - x_3_8900) } else { (x_3_8900 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_8910 * w_3988) + x_3_8900);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_8900 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_8900));;
                            } else {
                                if (x_3_8900 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_8900 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_8910 + Y_3991) * bw_3980) + x_3_8900) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_8904 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_8896 != 0.0) {
                        v_4_8904 = (v_4_8904 + ((E_4009.v_.r().getf(q_4001) - v_4_8904) * e_2_8896));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_8900 + 50.0)) * m_3986.gy_.r().getf(y_3_8910));;
                        v_4_8904 = (v_4_8904 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_8904))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_8905 = ((((i64f(m::floor(((v_4_8904 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_8905 > 7.99) && (F_4006 == 0.0)) {
                            v_5_8905 = 7.99;;
                        }
                        k_4000 = (v_5_8905 - ((i32f(v_5_8905) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_8905) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_8904) | i32i(0));;
                        v_4_8904 = (v_4_8904 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_8904 } else { (if (v_4_8904 > 0.68) { ((v_4_8904 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3998 > 7) && (F_4006 == 0.0)) {
                        i_3998 = 7;;
                        k_4000 = 0.0;;
                    } else {
                        if (i_3998 > 8) {
                            i_3998 = 9;;
                            k_4000 = 0.0;;
                        }
                    }
                    q_4001 = ((i_3998 * 3) as f64);;
                    j_3999 = (j_3999 * 3.0);;
                    n_4002 = (H_4003 * (1.0 - g_3997));;
                    v_6_8906 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_8906 = (v_6_8906 + ((hz_4014.get(0) - v_6_8906) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_8906 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_8907 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_8907 = (v_7_8907 + ((hz_4014.get(1) - v_7_8907) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_8907 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_8908 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_8908 = (v_8_8908 + ((hz_4014.get(2) - v_8_8908) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_8908 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_8900 = x_3_8900 + 1.0;
            }
            y_3_8910 = y_3_8910 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_8911 = f_3978.y0_.get();;
            'l5: while (y_4_8911 < Y_3991) {
                x_4_8901 = f_3978.x0_.get();;
                'l6: while (x_4_8901 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_8916 = (x_4_8901 - (X_3990 as f64));;
                        if ((p_3_8916 < (-L_4010)) || (p_3_8916 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_8916 < 0.0) || (p_3_8916 >= w_3988)) {
                            E_2_8913 = m_3986.en_.r().get((if (p_3_8916 < 0.0) { 0 } else { 1 }));;
                            q_2_8914 = (if (p_3_8916 < 0.0) { (-1.0 - p_3_8916) } else { (p_3_8916 - w_3988) });;
                            if ((E_2_8913.k_.r().getf(q_2_8914) * m_3986.a_.r().get(E_2_8913.p_.r().getif(q_2_8914))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_8916) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8919 = (((y_4_8911 * bw_3980) + x_4_8901) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_8919 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8923 = (((Y_3991 * bw_3980) + x_4_8901) * 3.0);;
                        buf_3979.setif(j_3_8919, buf_3979.getif(i_3_8923));;
                        buf_3979.setif((j_3_8919 + 1.0), buf_3979.getif((i_3_8923 + 1.0)));;
                        buf_3979.setif((j_3_8919 + 2.0), buf_3979.getif((i_3_8923 + 2.0)));;
                    }
                    x_4_8901 = x_4_8901 + 1.0;
                }
                y_4_8911 = y_4_8911 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, hw_3982, &mask_3985);
        }
    }

    fn f_rainbow_1021(&self, k_7419: &R<S12>, S_7420: &R<S8>) {
        let mut a_7421: f64 = f64::NAN;
        let mut x_7422: i64 = 0;
        let mut y_7423: i64 = 0;
        let mut d_7424: f64 = f64::NAN;
        a_7421 = S_7420.d[28].get();
        if (a_7421 < 0.02) {
            return;
        }
        if !self.g_RQ_6599.get().some() {
            self.g_RQ_6599.set((Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 100.0, 100.0]), Arr::of(vec![255.0, 172.0, 72.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 232.0, 160.0]), Arr::of(vec![88.0, 180.0, 255.0]), Arr::of(vec![176.0, 136.0, 244.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) }));;
        }
        y_7423 = 3;;
        'l1: while (y_7423 < 40) {
            x_7422 = 20;;
            'l2: while (x_7422 < 128) {
                d_7424 = m::sqrt(((((x_7422 - 66) * (x_7422 - 66)) + ((y_7423 - 46) * (y_7423 - 46))) as f64));;
                if ((d_7424 < 42.0) && (d_7424 >= 35.0)) {
                    self.f_dot9_981_0(x_7422, y_7423, &self.g_RQ_6599.r().get(5.min((i32f((((42.0 - d_7424) / 7.0) * 6.0)) | i32i(0)))), ((0.56 * a_7421) * m::min(m::min(1.0, ((42.0 - d_7424) * 1.2)), ((d_7424 - 34.4) * 1.2))));
                }
                x_7422 = x_7422 + 1;
            }
            y_7423 = y_7423 + 1;
        }
    }

    fn f_skyscape_1035(&self, k_7511: &R<S12>, S_7512: &R<S8>, Q_7513: &Arr<Arr<f64>>, on_7514: f64, lf_7515: f64) {
        self.f_skyfill_982(&k_7511, &S_7512, &Q_7513);
        self.f_starry_986(&k_7511, &S_7512);
        self.f_meteor_1031(&k_7511, &S_7512);
        self.f_lights9_987(&k_7511, &S_7512);
        self.f_upper_985(&k_7511, &S_7512, &Q_7513, (if (S_7512.w_.r().get(11) > 0.3) { S_7512.d[25].get() } else { 0.0 }));
        if tr(S_7512.sfr_.r().on_.get()) {
            self.f_draw_610(&S_7512.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [k_7511.dw_.get(), k_7511.uW_.get(), k_7511.nW_.get()], &Arr::<Arr<f64>>::of(vec![Q_7513.get(0), Q_7513.get(1), Q_7513.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        self.f_rainbow_1021(&k_7511, &S_7512);
    }

    fn f_islshade_976(&self, S_6934: &R<S8>, x_6935: i64, y_6936: i64) -> f64 {
        let mut b_6937: i64 = 0;
        let mut m_6938: R<S18> = <R<S18>>::u();
        let mut r_6939: f64 = f64::NAN;
        let mut i_6940: f64 = f64::NAN;
        let mut d_6941: f64 = f64::NAN;
        r_6939 = 0.0;
        b_6937 = 0;;
        'l1: while (b_6937 < 3) {
            'c1: {
                m_6938 = self.g_IB_6519.r().get(b_6937);;
                i_6940 = ((((y_6936 as f64) - vg(&self.g_IY_6524, b_6937)) - 3.0) - (b_6937 as f64));;
                if ((i_6940 < 0.0) || (i_6940 >= m_6938.h_.get())) {
                    break 'c1;
                }
                d_6941 = m_6938.d_.r().getf(((i_6940 * 256.0) + ((((i64f(m::floor(((((x_6935 - 3) - (b_6937 * 2)) as f64) - S_6934.ix_.r().get(b_6937)))) % 256) + 256) % 256) as f64)));;
                if (d_6941 > r_6939) {
                    r_6939 = d_6941;;
                }
            }
            b_6937 = b_6937 + 1;
        }
        return (if (r_6939 > 1.0) { 1.0 } else { r_6939 });
    }

    fn f_R9_980_0(&self, x_6965: f64, y_6966: f64, w_6967: f64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: f64 = f64::NAN;
        let mut b_6971: f64 = f64::NAN;
        let mut c_6972: f64 = f64::NAN;
        let mut d_6973: f64 = f64::NAN;
        let mut i_6974: f64 = f64::NAN;
        let mut j_6975: f64 = f64::NAN;
        let mut n_6976: f64 = f64::NAN;
        a_6970 = m::max(0.0, x_6965);
        b_6971 = m::min(128.0, (x_6965 + w_6967));
        c_6972 = m::max(0.0, y_6966);
        d_6973 = m::min(64.0, (y_6966 + (h_6968 as f64)));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while (i_6974 < b_6971) {
                n_6976 = (((j_6975 * 128.0) + i_6974) * 3.0);
                l_g_fb_5.setf(n_6976, q_6969.get(0));;
                l_g_fb_5.setf((n_6976 + 1.0), q_6969.get(1));;
                l_g_fb_5.setf((n_6976 + 2.0), q_6969.get(2));;
                i_6974 = i_6974 + 1.0;
            }
            j_6975 = j_6975 + 1.0;
        }
    }

    fn f_R9_980_1(&self, x_6965: i64, y_6966: i64, w_6967: i64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: i64 = 0;
        let mut b_6971: i64 = 0;
        let mut c_6972: i64 = 0;
        let mut d_6973: i64 = 0;
        let mut i_6974: i64 = 0;
        let mut j_6975: i64 = 0;
        let mut n_6976: i64 = 0;
        a_6970 = 0.max(x_6965);
        b_6971 = 128.min((x_6965 + w_6967));
        c_6972 = 0.max(y_6966);
        d_6973 = 64.min((y_6966 + h_6968));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while (i_6974 < b_6971) {
                n_6976 = (((j_6975 * 128) + i_6974) * 3);
                l_g_fb_5.set(n_6976, q_6969.get(0));;
                l_g_fb_5.set((n_6976 + 1), q_6969.get(1));;
                l_g_fb_5.set((n_6976 + 2), q_6969.get(2));;
                i_6974 = i_6974 + 1;
            }
            j_6975 = j_6975 + 1;
        }
    }

    fn f_village_990(&self, k_7084: &R<S12>) {
        let mut i_7085: i64 = 0;
        let mut d_7086: [f64; 4] = <[f64; 4]>::u();
        let mut lit_7087: f64 = f64::NAN;
        let mut wl_7088: Arr<f64> = <Arr<f64>>::u();
        let mut r_7089: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        lit_7087 = (1.0 - k_7084.dw_.get());;
        wl_7088 = self.f_nq_979(&k_7084, &Arr::of(vec![255.0, 244.0, 228.0]));;
        r_7089 = Arr::<Arr<f64>>::of(vec![self.f_nq_979(&k_7084, &Arr::of(vec![240.0, 116.0, 92.0])), self.f_nq_979(&k_7084, &Arr::of(vec![232.0, 148.0, 92.0])), self.f_nq_979(&k_7084, &Arr::of(vec![204.0, 96.0, 128.0]))]);;
        i_7085 = 0;;
        'l1: while (i_7085 < 7) {
            d_7086 = self.g_VIL_6554.get(i_7085);;
            self.f_R9_980_0(d_7086[0], d_7086[1], d_7086[2], 2, &wl_7088);
            self.f_R9_980_0(d_7086[0], (d_7086[1] - 1.0), d_7086[2], 1, &r_7089.getf(d_7086[3]));
            if (d_7086[2] > 3.0) {
                self.f_R9_980_0((d_7086[0] + 1.0), (d_7086[1] - 2.0), (d_7086[2] - 2.0), 1, &r_7089.getf(d_7086[3]));
            }
            if (lit_7087 > 0.1) {
                self.f_dot9_981_1(((d_7086[0] + 1.0) + ((i32i(i_7085) & i32i(1)) as f64)), d_7086[1], &self.f_C_1(&Arr::of(vec![255.0, 216.0, 112.0])), lit_7087);
            }
            i_7085 = i_7085 + 1;
        }
        self.f_R9_980_1(49, 40, 2, 5, &wl_7088);
        self.f_R9_980_1(49, 39, 2, 1, &r_7089.get(2));
        self.f_R9_980_1(49, 38, 1, 1, &r_7089.get(2));
        if (lit_7087 > 0.3) {
            self.f_dot9_981_0(49, 42, &self.f_C_1(&Arr::of(vec![255.0, 216.0, 112.0])), lit_7087);
        }
    }

    fn f_valley_989(&self, k_7060: &R<S12>, S_7061: &R<S8>, Q_7062: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7063: i64 = 0;
        let mut y_7064: i64 = 0;
        let mut i_7065: i64 = 0;
        let mut j_7066: i64 = 0;
        let mut a_7067: f64 = f64::NAN;
        let mut q0_7068: f64 = f64::NAN;
        let mut q1_7069: f64 = f64::NAN;
        let mut q2_7070: f64 = f64::NAN;
        let mut A_7071: Arr<f64> = <Arr<f64>>::u();
        let mut B_7072: Arr<f64> = <Arr<f64>>::u();
        let mut Z_7073: Arr<f64> = <Arr<f64>>::u();
        let mut WA_7074: Arr<f64> = <Arr<f64>>::u();
        let mut isl_7075: f64 = f64::NAN;
        let mut sh_7076: Arr<f64> = <Arr<f64>>::u();
        let mut wide_7077: bool = false;
        let mut d_7078: f64 = f64::NAN;
        let mut sn_7082: f64 = f64::NAN;
        let mut sc_7083: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9936: f64 = f64::NAN;
        let mut a_3_9937: f64 = f64::NAN;
        let mut d_2_9942: f64 = f64::NAN;
        A_7071 = Q_7062.get(14);
        B_7072 = Q_7062.get(15);
        Z_7073 = Q_7062.get(2);
        WA_7074 = Q_7062.get(10);
        isl_7075 = S_7061.d[36].get();
        sh_7076 = k_7060.shq_.get();
        wide_7077 = (isl_7075 > 0.02);
        sn_7082 = (S_7061.d[35].get() * 0.75);
        sc_7083 = k_7060.sc_.get();
        if ((k_7060.gapv_.get() < 0.02) && !wide_7077) {
            return;
        }
        y_7064 = 22;;
        'l1: while (y_7064 < 64) {
            x_7063 = 0;;
            'l2: while (x_7063 < 128) {
                'c2: {
                    if ((y_7064 as f64) > self.g_YM_6492.r().get(x_7063)) {
                        break 'c2;
                    }
                    i_7065 = ((y_7064 * 128) + x_7063);;
                    if (!wide_7077 && (self.g_GB_6483.r().get(i_7065) <= 0.0)) {
                        break 'c2;
                    }
                    j_7066 = (i_7065 * 3);;
                    a_7067 = self.g_VT_6480.r().get(i_7065);;
                    a_2_9936 = (if (a_7067 < 0.34) { 0.0 } else { (if (a_7067 < 0.6) { 0.55 } else { 1.0 }) });;
                    q0_7068 = (B_7072.get(0) + ((A_7071.get(0) - B_7072.get(0)) * a_2_9936));;
                    q1_7069 = (B_7072.get(1) + ((A_7071.get(1) - B_7072.get(1)) * a_2_9936));;
                    q2_7070 = (B_7072.get(2) + ((A_7071.get(2) - B_7072.get(2)) * a_2_9936));;
                    d_7078 = self.g_VR_6481.r().get(i_7065);;
                    if ((d_7078 < 1.0) && (y_7064 > 26)) {
                        q0_7068 = WA_7074.get(0);;
                        q1_7069 = WA_7074.get(1);;
                        q2_7070 = WA_7074.get(2);;
                    }
                    if wide_7077 {
                        d_2_9942 = ((self.f_islshade_976(&S_7061, x_7063, y_7064) * isl_7075) * 0.42);;
                        if (d_2_9942 > 0.0) {
                            q0_7068 = (q0_7068 + ((sh_7076.get(0) - q0_7068) * d_2_9942));;
                            q1_7069 = (q1_7069 + ((sh_7076.get(1) - q1_7069) * d_2_9942));;
                            q2_7070 = (q2_7070 + ((sh_7076.get(2) - q2_7070) * d_2_9942));;
                        }
                    }
                    a_3_9937 = self.g_VH_6482.r().get(i_7065);;
                    q0_7068 = (q0_7068 + ((Z_7073.get(0) - q0_7068) * a_3_9937));;
                    q1_7069 = (q1_7069 + ((Z_7073.get(1) - q1_7069) * a_3_9937));;
                    q2_7070 = (q2_7070 + ((Z_7073.get(2) - q2_7070) * a_3_9937));;
                    l_g_fb_5.set(j_7066, q0_7068);;
                    l_g_fb_5.set((j_7066 + 1), q1_7069);;
                    l_g_fb_5.set((j_7066 + 2), q2_7070);;
                }
                x_7063 = x_7063 + 1;
            }
            y_7064 = y_7064 + 1;
        }
        self.f_village_990(&k_7060);
    }

    fn f_lerp_3(&self, a_325: f64, b_326: f64, t_327: f64) -> f64 {
        return (a_325 + ((b_326 - a_325) * t_327));
    }

    fn f_searamps_957(&self, k_6722: &R<S12>, S_6723: &R<S8>, Q_6724: &Arr<Arr<f64>>, n0_6725: i64) {
        let mut n_6726: i64 = 0;
        let mut i_6727: i64 = 0;
        let mut j_6728: i64 = 0;
        let mut t_6729: f64 = f64::NAN;
        let mut c_6730: i64 = 0;
        let mut a_6731: [f64; 8] = <[f64; 8]>::u();
        let mut z_6732: Arr<f64> = <Arr<f64>>::u();
        let mut st_6733: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut R_6734: Ta<f32> = <Ta<f32>>::u();
        a_6731 = [0.62, 0.42, 0.24, 0.1, 0.0, 0.0, 0.0, 0.0];
        z_6732 = Q_6724.get(2);
        st_6733 = Arr::<Arr<f64>>::of(vec![Q_6724.get(7), Q_6724.get(8), Q_6724.get(9), Q_6724.get(10), Q_6724.get(11)]);
        n_6726 = n0_6725;;
        'l1: while (n_6726 < 8) {
            R_6734 = self.g_RSEA_6511.get(n_6726);;
            i_6727 = 0;;
            'l2: while (i_6727 < 32) {
                t_6729 = (((i_6727 as f64) / 31.0) * 4.0);;
                j_6728 = 3.min(i64f(m::floor(t_6729)));;
                t_6729 = (t_6729 - (j_6728 as f64));;
                c_6730 = 0;;
                'l3: while (c_6730 < 3) {
                    { let t0 = ((i_6727 * 3) + c_6730); let t1 = self.f_lerp_3((st_6733.at(j_6728).get(c_6730) + ((st_6733.at((j_6728 + 1)).get(c_6730) - st_6733.at(j_6728).get(c_6730)) * t_6729)), z_6732.get(c_6730), vg(&a_6731, n_6726)); R_6734.set(t0, t1); };
                    c_6730 = c_6730 + 1;
                }
                i_6727 = i_6727 + 1;
            }
            n_6726 = n_6726 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_crests_955(&self, k_6702: &R<S12>, S_6703: &R<S8>, n0_6704: i64) {
        let mut n_6705: i64 = 0;
        let mut x_6706: i64 = 0;
        let mut o_6707: R<S19> = <R<S19>>::u();
        let mut sx_6708: f64 = f64::NAN;
        let mut i_6709: i64 = 0;
        let mut i2_6710: i64 = 0;
        let mut f_6711: f64 = f64::NAN;
        let mut a_6712: f64 = f64::NAN;
        let mut ca_6714: f64 = f64::NAN;
        let mut ro_6715: f64 = f64::NAN;
        let mut lv_6716: f64 = f64::NAN;
        let mut he_6717: f64 = f64::NAN;
        let mut c_6718: Ta<f32> = <Ta<f32>>::u();
        let mut h0_6719: Ta<f32> = <Ta<f32>>::u();
        let mut h1_6720: Ta<f32> = <Ta<f32>>::u();
        let mut c_3_9761: Ta<f32> = <Ta<f32>>::u();
        let mut x_3_9766: i64 = 0;
        let mut i_2_9768: f64 = f64::NAN;
        ca_6714 = S_6703.d[37].get();
        ro_6715 = S_6703.d[31].get();
        n_6705 = n0_6704;;
        'l1: while (n_6705 < 8) {
            o_6707 = self.g_SEA_6504.r().get(n_6705);;
            h0_6719 = o_6707.h_.r().get(0);;
            h1_6720 = o_6707.h_.r().get(1);;
            c_6718 = self.g_CR_6508.get(n_6705);;
            sx_6708 = S_6703.sx_.r().get(n_6705);;
            lv_6716 = (S_6703.d[38].get() * vg(&([0.0, 0.12, 0.3, 0.6, 1.0, 1.35, 1.6, 0.0]), n_6705));;
            he_6717 = ((m::sin(((k_6702.t_.get() * (0.5 - ((n_6705 as f64) * 0.03))) + ((n_6705 as f64) * 1.9))) * (0.1 + ((n_6705 as f64) * 0.13))) * (0.7 + (ro_6715 * 1.6)));;
            x_6706 = 0;;
            'l2: while (x_6706 < 128) {
                a_6712 = ((x_6706 as f64) - sx_6708);;
                i_6709 = i64f(m::floor(a_6712));;
                f_6711 = (a_6712 - (i_6709 as f64));;
                i_2_9768 = ((((i_6709 % 256) + 256) % 256) as f64);;
                i2_6710 = (i32f((i_2_9768 + 1.0)) & i32i(255));;
                c_6718.set(x_6706, ((((vg(&self.g_BY_6500, n_6705) + lv_6716) + he_6717) - ((((h0_6719.getf(i_2_9768) + ((h0_6719.get(i2_6710) - h0_6719.getf(i_2_9768)) * f_6711)) * vg(&self.g_AC_6502, n_6705)) * ca_6714) + (((h1_6720.getf(i_2_9768) + ((h1_6720.get(i2_6710) - h1_6720.getf(i_2_9768)) * f_6711)) * vg(&self.g_AR_6503, n_6705)) * ro_6715))) + (if ((n_6705 > 0) && (n_6705 < 6)) { (((self.g_DIGR_6490.r().get(x_6706) * S_6703.d[39].get()) + (self.g_DIGD_6491.r().get(x_6706) * S_6703.d[40].get())) * (0.5 + ((n_6705 as f64) * 0.3))) } else { 0.0 })));;
                x_6706 = x_6706 + 1;
            }
            n_6705 = n_6705 + 1;
        }
        let _ = self.g_CR_6508.at(8).fill(64.0, f64::NAN, f64::NAN);
        c_3_9761 = self.g_CR_6508.get(7);;
        x_3_9766 = 0;;
        'l3: while (x_3_9766 < 128) {
            { let t0 = x_3_9766; let t1 = c_3_9761.get(t0); let t2 = (t1 + ((S_6703.d[41].get() * (0.3 + (0.7 * self.f_smooth01_150_4(x_3_9766, 0, 96)))) + (m::sin(((k_6702.t_.get() * 0.42) + ((x_3_9766 as f64) * 0.02))) * 1.3))); c_3_9761.set(t0, t2);  };
            x_3_9766 = x_3_9766 + 1;
        }
    }

    fn f_sealayer_958(&self, k_6735: &R<S12>, S_6736: &R<S8>, Q_6737: &Arr<Arr<f64>>, n_6738: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_6739: R<S19> = <R<S19>>::u();
        let mut c_6740: Ta<f32> = <Ta<f32>>::u();
        let mut nx_6741: Ta<f32> = <Ta<f32>>::u();
        let mut t0_6742: Ta<f32> = <Ta<f32>>::u();
        let mut t1_6743: Ta<f32> = <Ta<f32>>::u();
        let mut R_6744: Ta<f32> = <Ta<f32>>::u();
        let mut x_6745: i64 = 0;
        let mut y_6746: i64 = 0;
        let mut y0_6747: i64 = 0;
        let mut y1_6748: f64 = f64::NAN;
        let mut i_6749: i64 = 0;
        let mut i2_6750: i64 = 0;
        let mut f_6751: f64 = f64::NAN;
        let mut a_6752: f64 = f64::NAN;
        let mut j_6753: i64 = 0;
        let mut d_6754: f64 = f64::NAN;
        let mut v_6755: f64 = f64::NAN;
        let mut p_6756: i64 = 0;
        let mut g_6757: f64 = f64::NAN;
        let mut sx_6758: f64 = f64::NAN;
        let mut ro_6759: f64 = f64::NAN;
        let mut uw_6760: f64 = f64::NAN;
        let mut nw_6761: f64 = f64::NAN;
        let mut gap_6762: f64 = f64::NAN;
        let mut isl_6763: f64 = f64::NAN;
        let mut thin_6764: bool = false;
        let mut t_6765: f64 = f64::NAN;
        let mut lf_6766: f64 = f64::NAN;
        let mut lx_6767: f64 = f64::NAN;
        let mut ly_6768: f64 = f64::NAN;
        let mut gq_6769: Arr<f64> = <Arr<f64>>::u();
        let mut dg_6770: f64 = f64::NAN;
        let mut bk_6771: f64 = f64::NAN;
        let mut oc_6772: f64 = f64::NAN;
        let mut os_6773: f64 = f64::NAN;
        let mut dd_6774: i64 = 0;
        let mut r0_6775: i64 = 0;
        let mut q0_6776: f64 = f64::NAN;
        let mut q1_6777: f64 = f64::NAN;
        let mut q2_6778: f64 = f64::NAN;
        let mut a_2_9779: f64 = f64::NAN;
        let mut i_2_9781: f64 = f64::NAN;
        let mut d_2_9786: f64 = f64::NAN;
        let mut dd_3_9789: i64 = 0;
        let mut dd_4_9790: i64 = 0;
        let mut g_3_9794: f64 = f64::NAN;
        let mut g_4_9795: f64 = f64::NAN;
        let mut g_5_9796: f64 = f64::NAN;
        let mut g_6_9797: f64 = f64::NAN;
        o_6739 = self.g_SEA_6504.r().get(n_6738);
        c_6740 = self.g_CR_6508.get(n_6738);
        nx_6741 = self.g_CR_6508.get((n_6738 + 1));
        t0_6742 = o_6739.t_.r().get(0);
        t1_6743 = o_6739.t_.r().get(1);
        R_6744 = self.g_RSEA_6511.get(n_6738);
        sx_6758 = S_6736.sx_.r().get(n_6738);
        ro_6759 = S_6736.d[15].get();
        uw_6760 = k_6735.path9_.get();
        nw_6761 = k_6735.pathN_.get();
        gap_6762 = (if (n_6738 < 7) { k_6735.gapv_.get() } else { 0.0 });
        isl_6763 = (if (n_6738 < 7) { S_6736.d[36].get() } else { 0.0 });
        thin_6764 = ((gap_6762 > 0.01) || (isl_6763 > 0.01));
        t_6765 = k_6735.t_.get();
        lf_6766 = S_6736.d[24].get();
        lx_6767 = S_6736.d[21].get();
        ly_6768 = S_6736.d[22].get();
        gq_6769 = k_6735.gq_.get();
        dg_6770 = (S_6736.d[39].get() + S_6736.d[40].get());
        bk_6771 = k_6735.back_.get();
        oc_6772 = vg(&self.g_SS_6501, n_6738);
        os_6773 = (if (n_6738 < 3) { 0.17 } else { 0.28 });
        x_6745 = 0;;
        'l1: while (x_6745 < 128) {
            'c1: {
                y0_6747 = i64f(m::floor(c_6740.get(x_6745)));;
                y1_6748 = ((64 - 1).min((i64f(m::ceil(nx_6741.get(x_6745))) + 1)) as f64);;
                if ((n_6738 < 7) && (y1_6748 > self.g_YM_6492.r().get(x_6745))) {
                    y1_6748 = self.g_YM_6492.r().get(x_6745);;
                }
                if (y0_6747 < 0) {
                    y0_6747 = 0;;
                }
                if (y1_6748 < (y0_6747 as f64)) {
                    break 'c1;
                }
                a_6752 = ((x_6745 as f64) - sx_6758);;
                i_6749 = i64f(m::floor(a_6752));;
                f_6751 = (a_6752 - (i_6749 as f64));;
                i_2_9781 = ((((i_6749 % 256) + 256) % 256) as f64);;
                i2_6750 = (i32f((i_2_9781 + 1.0)) & i32i(255));;
                y_6746 = y0_6747;;
                'l2: while ((y_6746 as f64) <= y1_6748) {
                    'c2: {
                        d_6754 = ((y_6746 as f64) - c_6740.get(x_6745));;
                        a_2_9779 = (if (d_6754 < 0.0) { (1.0 + d_6754) } else { 1.0 });;
                        if (a_2_9779 <= 0.02) {
                            break 'c2;
                        }
                        d_2_9786 = (if (d_6754 < 0.0) { 0.0 } else { (if (d_6754 > (22.0 - 1.01)) { (22.0 - 1.01) } else { d_6754 }) });;
                        dd_6774 = (i32f(d_2_9786) | i32i(0));
                        r0_6775 = (dd_6774 * 256);
                        v_6755 = (t0_6742.getf(((r0_6775 as f64) + i_2_9781)) + ((t0_6742.get((r0_6775 + i2_6750)) - t0_6742.getf(((r0_6775 as f64) + i_2_9781))) * f_6751));;
                        if (ro_6759 > 0.0) {
                            g_6757 = (t1_6743.getf(((r0_6775 as f64) + i_2_9781)) + ((t1_6743.get((r0_6775 + i2_6750)) - t1_6743.getf(((r0_6775 as f64) + i_2_9781))) * f_6751));;
                            v_6755 = (v_6755 + ((g_6757 - v_6755) * ro_6759));;
                        }
                        p_6756 = ((y_6746 * 128) + x_6745);;
                        if thin_6764 {
                            g_3_9794 = (((1.35 - ((gap_6762 * self.g_GB_6483.r().get(p_6756)) * 2.7)) - (isl_6763 * 2.5)) + ((self.f_n2_946_0((((x_6745 as f64) - (sx_6758 * 0.5)) * 0.09), (((y_6746 as f64) * 0.2) + (t_6765 * 0.03))) - 0.5) * 1.1));;
                            g_3_9794 = (g_3_9794 * 2.2);;
                            if (g_3_9794 <= 0.02) {
                                break 'c2;
                            }
                            if (g_3_9794 < 1.0) {
                                a_2_9779 = (a_2_9779 * g_3_9794);;
                                v_6755 = (v_6755 + ((1.0 - g_3_9794) * 0.12));;
                            }
                        }
                        g_4_9795 = (nx_6741.get(x_6745) - (y_6746 as f64));;
                        if (g_4_9795 < (oc_6772 * 5.0)) {
                            v_6755 = (v_6755 - ((if (g_4_9795 < 0.0) { os_6773 } else { (os_6773 * (1.0 - (g_4_9795 / (oc_6772 * 5.0)))) }) * (0.35 + (v_6755 * 0.65))));;
                        }
                        if (bk_6771 > 0.0) {
                            v_6755 = (v_6755 - (bk_6771 * (0.16 - (0.22 * ((if (d_2_9786 < 1.6) { 1 } else { 0 }) as f64)))));;
                        }
                        if (uw_6760 > 0.0) {
                            v_6755 = (v_6755 + ((self.g_PTU_6488.r().get(p_6756) * uw_6760) * (0.18 + (v_6755 * 0.62))));;
                        }
                        if (nw_6761 > 0.0) {
                            v_6755 = (v_6755 + ((self.g_PTN_6489.r().get(p_6756) * nw_6761) * (0.12 + (v_6755 * 0.7))));;
                        }
                        if ((dg_6770 > 0.02) && (n_6738 < 6)) {
                            v_6755 = (v_6755 - (((self.g_DIGR_6490.r().get(x_6745) * S_6736.d[39].get()) + (self.g_DIGD_6491.r().get(x_6745) * S_6736.d[40].get())) * 0.2));;
                        }
                        g_5_9796 = 0.0;;
                        if (lf_6766 > 0.0) {
                            g_6_9797 = (1.0 - (m::sqrt(((((x_6745 as f64) - lx_6767) * ((x_6745 as f64) - lx_6767)) + ((((y_6746 as f64) - ly_6768) * ((y_6746 as f64) - ly_6768)) * 3.4))) / 30.0));;
                            g_5_9796 = (if (g_6_9797 > 0.0) { (g_6_9797 * lf_6766) } else { 0.0 });;
                            v_6755 = (v_6755 + (g_5_9796 * 0.5));;
                        }
                        dd_3_9789 = (i32f((v_6755 * 31.0)) | i32i(0));;
                        dd_4_9790 = (if (dd_3_9789 < 0) { 0 } else { (if (dd_3_9789 > 31) { 31 } else { dd_3_9789 }) });;
                        dd_4_9790 = (dd_4_9790 * 3);;
                        j_6753 = (p_6756 * 3);;
                        q0_6776 = R_6744.get(dd_4_9790);
                        q1_6777 = R_6744.get((dd_4_9790 + 1));
                        q2_6778 = R_6744.get((dd_4_9790 + 2));
                        if (g_5_9796 > 0.0) {
                            g_5_9796 = (g_5_9796 * 0.6);;
                            q0_6776 = (q0_6776 + ((gq_6769.get(0) - q0_6776) * g_5_9796));;
                            q1_6777 = (q1_6777 + ((gq_6769.get(1) - q1_6777) * g_5_9796));;
                            q2_6778 = (q2_6778 + ((gq_6769.get(2) - q2_6778) * g_5_9796));;
                        }
                        { let t0 = j_6753; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q0_6776 - (l_g_fb_5.geti(j_6753) as f64)) * a_2_9779)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_6753 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q1_6777 - (l_g_fb_5.geti((j_6753 + 1)) as f64)) * a_2_9779)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_6753 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q2_6778 - (l_g_fb_5.geti((j_6753 + 2)) as f64)) * a_2_9779)); l_g_fb_5.set(t6, t8);  };
                    }
                    y_6746 = y_6746 + 1;
                }
            }
            x_6745 = x_6745 + 1;
        }
    }

    fn f_peak9_992(&self, k_7095: &R<S12>, S_7096: &R<S8>, Q_7097: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7098: i64 = 0;
        let mut p_7099: [f64; 4] = <[f64; 4]>::u();
        let mut j_7100: f64 = f64::NAN;
        let mut sn_7101: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rk_7102: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7103: f64 = f64::NAN;
        let mut q0_7104: f64 = f64::NAN;
        let mut q1_7105: f64 = f64::NAN;
        let mut q2_7106: f64 = f64::NAN;
        let mut s_7107: Arr<f64> = <Arr<f64>>::u();
        let mut r_7108: Arr<f64> = <Arr<f64>>::u();
        let mut Z_7109: Arr<f64> = <Arr<f64>>::u();
        let mut f_7110: f64 = f64::NAN;
        let mut cv_7111: f64 = f64::NAN;
        let mut m_7112: Arr<f64> = <Arr<f64>>::u();
        let mut m2_7113: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9950: f64 = f64::NAN;
        sn_7101 = Arr::<Arr<f64>>::of(vec![self.f_nq_979(&k_7095, &Arr::of(vec![255.0, 255.0, 255.0])), self.f_nq_979(&k_7095, &Arr::of(vec![164.0, 188.0, 240.0]))]);
        rk_7102 = Arr::<Arr<f64>>::of(vec![Q_7097.get(12), Q_7097.get(13)]);
        Z_7109 = Q_7097.get(2);
        f_7110 = ((0.2 + (S_7096.w_.r().get(4) * 0.5)) + (((S_7096.w_.r().get(5) + S_7096.w_.r().get(6)) + S_7096.w_.r().get(8)) * 0.22));
        cv_7111 = S_7096.d[35].get();
        m_7112 = self.f_mix_615(&self.f_nq_979(&k_7095, &Arr::of(vec![180.0, 168.0, 200.0])), &Z_7109, 0.1);
        m2_7113 = self.f_mix_615(&self.f_nq_979(&k_7095, &Arr::of(vec![124.0, 128.0, 180.0])), &Z_7109, 0.1);
        if (k_7095.nW_.get() > 0.01) {
            {  let t0 = self.f_mix_615(&sn_7101.get(0), &Q_7097.get(11), (0.75 * k_7095.nW_.get())); sn_7101.set(0, t0); };
            {  let t1 = self.f_mix_615(&sn_7101.get(1), &Q_7097.get(9), (0.7 * k_7095.nW_.get())); sn_7101.set(1, t1); };
        }
        if (k_7095.uW_.get() > 0.01) {
            {  let t2 = self.f_mix_615(&sn_7101.get(0), &Q_7097.get(10), ((0.5 * k_7095.uW_.get()) * (1.0 - S_7096.w_.r().get(4)))); sn_7101.set(0, t2); };
            {  let t3 = self.f_mix_615(&sn_7101.get(1), &Q_7097.get(8), (0.6 * k_7095.uW_.get())); sn_7101.set(1, t3); };
        }
        i_7098 = 0;;
        'l1: while (i_7098 < self.g_QP_6485.r().len()) {
            p_7099 = self.g_QP_6485.r().get(i_7098);;
            j_7100 = (p_7099[0] * 3.0);;
            s_7107 = sn_7101.getf(p_7099[1]);;
            r_7108 = (if tr(p_7099[1]) { m2_7113.clone() } else { m_7112.clone() });;
            a_7103 = (p_7099[2] * (1.0 - (cv_7111 * 0.8)));;
            q0_7104 = (s_7107.get(0) + ((r_7108.get(0) - s_7107.get(0)) * a_7103));;
            q1_7105 = (s_7107.get(1) + ((r_7108.get(1) - s_7107.get(1)) * a_7103));;
            q2_7106 = (s_7107.get(2) + ((r_7108.get(2) - s_7107.get(2)) * a_7103));;
            a_2_9950 = self.f_clamp_2_2((f_7110 + (p_7099[3] * 0.4)), 0, 0.92);;
            l_g_fb_5.setf(j_7100, (q0_7104 + ((Z_7109.get(0) - q0_7104) * a_2_9950)));;
            l_g_fb_5.setf((j_7100 + 1.0), (q1_7105 + ((Z_7109.get(1) - q1_7105) * a_2_9950)));;
            l_g_fb_5.setf((j_7100 + 2.0), (q2_7106 + ((Z_7109.get(2) - q2_7106) * a_2_9950)));;
            i_7098 = i_7098 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_322: i64, a_323: i64, b_324: i64) -> i64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_islands_975(&self, k_6915: &R<S12>, S_6916: &R<S8>, Q_6917: &Arr<Arr<f64>>, b_6918: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_6919: f64 = f64::NAN;
        let mut m_6920: R<S18> = <R<S18>>::u();
        let mut x_6921: i64 = 0;
        let mut y_6922: i64 = 0;
        let mut a_6923: f64 = f64::NAN;
        let mut i_6924: f64 = f64::NAN;
        let mut j_6925: f64 = f64::NAN;
        let mut n_6926: f64 = f64::NAN;
        let mut f_6927: f64 = f64::NAN;
        let mut ox_6928: f64 = f64::NAN;
        let mut p_6929: i64 = 0;
        let mut p2_6930: i64 = 0;
        let mut d_6931: f64 = f64::NAN;
        let mut t_6932: f64 = f64::NAN;
        let mut R_6933: Ta<f32> = <Ta<f32>>::u();
        let mut p_2_9870: f64 = f64::NAN;
        let mut n_2_9877: i64 = 0;
        v_6919 = S_6916.d[36].get();
        m_6920 = self.g_IB_6519.r().get(b_6918);
        R_6933 = k_6915.RI_.get();
        if (v_6919 < 0.03) {
            return;
        }
        ox_6928 = S_6916.ix_.r().get(b_6918);;
        y_6922 = 0;;
        'l1: while ((y_6922 as f64) < m_6920.h_.get()) {
            x_6921 = 0;;
            'l2: while (x_6921 < 128) {
                'c2: {
                    if (((y_6922 as f64) + vg(&self.g_IY_6524, b_6918)) > self.g_YM_6492.r().get(x_6921)) {
                        break 'c2;
                    }
                    a_6923 = ((x_6921 as f64) - ox_6928);;
                    p_6929 = i64f(m::floor(a_6923));;
                    f_6927 = (a_6923 - (p_6929 as f64));;
                    p_2_9870 = ((((p_6929 % 256) + 256) % 256) as f64);;
                    p2_6930 = (i32f((p_2_9870 + 1.0)) & i32i(255));;
                    i_6924 = ((y_6922 * 256) as f64);;
                    d_6931 = ((m_6920.d_.r().getf((i_6924 + p_2_9870)) + ((m_6920.d_.r().getf((i_6924 + (p2_6930 as f64))) - m_6920.d_.r().getf((i_6924 + p_2_9870))) * f_6927)) + ((v_6919 - 1.0) * 1.5));;
                    if (d_6931 <= 0.02) {
                        break 'c2;
                    }
                    if (d_6931 > 1.0) {
                        d_6931 = 1.0;;
                    }
                    i_6924 = (i_6924 + (if (f_6927 < 0.5) { p_2_9870 } else { (p2_6930 as f64) }));;
                    t_6932 = (((m_6920.v_.r().at(0).getf(i_6924) * k_6915.dw_.get()) + (m_6920.v_.r().at(1).getf(i_6924) * k_6915.uW_.get())) + (m_6920.v_.r().at(2).getf(i_6924) * k_6915.nW_.get()));;
                    n_6926 = ((((y_6922 as f64) + vg(&self.g_IY_6524, b_6918)) * 128.0) + (x_6921 as f64));;
                    if (k_6915.path9_.get() > 0.0) {
                        t_6932 = (t_6932 + ((self.g_PTU_6488.r().getf(n_6926) * k_6915.path9_.get()) * 0.4));;
                    }
                    if (k_6915.pathN_.get() > 0.0) {
                        t_6932 = (t_6932 + ((self.g_PTN_6489.r().getf(n_6926) * k_6915.pathN_.get()) * 0.35));;
                    }
                    n_2_9877 = (self.f_clamp_2_3((i32f((t_6932 * 24.0)) | i32i(0)), 0, 23) * 3);;
                    j_6925 = (((((y_6922 as f64) + vg(&self.g_IY_6524, b_6918)) * 128.0) + (x_6921 as f64)) * 3.0);;
                    { let t0 = j_6925; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((R_6933.get(n_2_9877) - (l_g_fb_5.getif(j_6925) as f64)) * d_6931)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (j_6925 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((R_6933.get((n_2_9877 + 1)) - (l_g_fb_5.getif((j_6925 + 1.0)) as f64)) * d_6931)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (j_6925 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((R_6933.get((n_2_9877 + 2)) - (l_g_fb_5.getif((j_6925 + 2.0)) as f64)) * d_6931)); l_g_fb_5.setf(t6, t8);  };
                }
                x_6921 = x_6921 + 1;
            }
            y_6922 = y_6922 + 1;
        }
    }

    fn f_horns_993(&self, k_7114: &R<S12>, S_7115: &R<S8>, Q_7116: &Arr<Arr<f64>>, bs_7117: bool) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7118: i64 = 0;
        let mut p_7119: [f64; 4] = <[f64; 4]>::u();
        let mut j_7120: f64 = f64::NAN;
        let mut A_7121: Arr<f64> = <Arr<f64>>::u();
        let mut B_7122: Arr<f64> = <Arr<f64>>::u();
        let mut Z_7123: Arr<f64> = <Arr<f64>>::u();
        let mut a_7124: f64 = f64::NAN;
        let mut h_7125: f64 = f64::NAN;
        let mut q0_7126: f64 = f64::NAN;
        let mut q1_7127: f64 = f64::NAN;
        let mut q2_7128: f64 = f64::NAN;
        let mut cv_7129: f64 = f64::NAN;
        let mut sc_7130: Arr<f64> = <Arr<f64>>::u();
        let mut f_7131: f64 = f64::NAN;
        let mut e_7132: f64 = f64::NAN;
        A_7121 = k_7114.rk1_.get();
        B_7122 = k_7114.rk2_.get();
        Z_7123 = Q_7116.get(2);
        cv_7129 = S_7115.d[35].get();
        sc_7130 = k_7114.sc_.get();
        f_7131 = ((S_7115.w_.r().get(4) * 0.45) + ((((S_7115.w_.r().get(5) + S_7115.w_.r().get(6)) + S_7115.w_.r().get(8)) + S_7115.w_.r().get(11)) * 0.16));
        i_7118 = 0;;
        'l1: while (i_7118 < self.g_HP_6486.r().len()) {
            'c1: {
                p_7119 = self.g_HP_6486.r().get(i_7118);;
                if ((p_7119[3] < 34.0) != bs_7117) {
                    break 'c1;
                }
                j_7120 = (p_7119[0] * 3.0);;
                a_7124 = p_7119[1];;
                q0_7126 = (B_7122.get(0) + ((A_7121.get(0) - B_7122.get(0)) * a_7124));;
                q1_7127 = (B_7122.get(1) + ((A_7121.get(1) - B_7122.get(1)) * a_7124));;
                q2_7128 = (B_7122.get(2) + ((A_7121.get(2) - B_7122.get(2)) * a_7124));;
                if (cv_7129 > 0.05) {
                    e_7132 = self.f_clamp_2_2((((((cv_7129 * 1.5) - (p_7119[2] * 0.9)) - 0.2) + ((a_7124 - 0.5) * 0.5)) * 3.0), 0, 0.92);;
                    q0_7126 = (q0_7126 + ((sc_7130.get(0) - q0_7126) * e_7132));;
                    q1_7127 = (q1_7127 + ((sc_7130.get(1) - q1_7127) * e_7132));;
                    q2_7128 = (q2_7128 + ((sc_7130.get(2) - q2_7128) * e_7132));;
                }
                h_7125 = self.f_clamp_2_2((((if bs_7117 { 0.42 } else { 0.1 }) + f_7131) + ((p_7119[2] * p_7119[2]) * 0.4)), 0, 0.94);;
                l_g_fb_5.setf(j_7120, (q0_7126 + ((Z_7123.get(0) - q0_7126) * h_7125)));;
                l_g_fb_5.setf((j_7120 + 1.0), (q1_7127 + ((Z_7123.get(1) - q1_7127) * h_7125)));;
                l_g_fb_5.setf((j_7120 + 2.0), (q2_7128 + ((Z_7123.get(2) - q2_7128) * h_7125)));;
            }
            i_7118 = i_7118 + 1;
        }
    }

    fn f_peakshade_1029(&self, k_7470: &R<S12>, S_7471: &R<S8>) {
        let mut v_7472: f64 = f64::NAN;
        let mut q_7473: Arr<f64> = <Arr<f64>>::u();
        let mut x_7474: i64 = 0;
        let mut y_7475: i64 = 0;
        let mut u_7476: f64 = f64::NAN;
        let mut a_7477: f64 = f64::NAN;
        v_7472 = (k_7470.dw_.get() * ((S_7471.w_.r().get(0) + (S_7471.w_.r().get(2) * 0.7)) + (S_7471.w_.r().get(7) * 0.6)));
        if (v_7472 < 0.03) {
            return;
        }
        q_7473 = self.f_C_1(&Arr::of(vec![76.0, 116.0, 196.0]));;
        y_7475 = 24;;
        'l1: while (y_7475 < 38) {
            x_7474 = 22;;
            'l2: while (x_7474 < 74) {
                u_7476 = (((x_7474 - 22) as f64) / 50.0);;
                a_7477 = (((1.0 - u_7476) * 5.4) - m::abs(((((y_7475 - 29) as f64) - (u_7476 * 3.4)) + (m::sin((((x_7474 as f64) * 0.4) + (k_7470.t_.get() * 0.3))) * 0.5))));;
                if (a_7477 > 0.0) {
                    self.f_dot9_981_0(x_7474, y_7475, &q_7473, ((((m::min(1.0, (a_7477 * 0.8)) * 0.3) * v_7472) * (1.0 - (u_7476 * 0.4))) * self.f_clamp_2_0((((x_7474 - 22) as f64) / 10.0), 0, 1)));
                }
                x_7474 = x_7474 + 1;
            }
            y_7475 = y_7475 + 1;
        }
    }

    fn f_dot9_981_2(&self, x_6977: i64, y_6978: f64, q_6979: &Arr<f64>, a_6980: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6980 = a_6980;
        let mut n_6981: i64 = 0;
        let mut x_2_9895: i64 = 0;
        let mut y_2_9896: i64 = 0;
        x_2_9895 = x_6977;;
        y_2_9896 = i64f(m::round(y_6978));;
        if ((((x_2_9895 < 0) || (x_2_9895 >= 128)) || (y_2_9896 < 0)) || (y_2_9896 >= 64)) {
            return;
        }
        n_6981 = (((y_2_9896 * 128) + x_2_9895) * 3);
        if a_6980.is_nan() {
            a_6980 = 1.0;;
        }
        { let t0 = n_6981; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6979.get(0) - (l_g_fb_5.geti(n_6981) as f64)) * a_6980)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6981 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6979.get(1) - (l_g_fb_5.geti((n_6981 + 1)) as f64)) * a_6980)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6981 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6979.get(2) - (l_g_fb_5.geti((n_6981 + 2)) as f64)) * a_6980)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_spray_959(&self, k_6779: &R<S12>, S_6780: &R<S8>, Q_6781: &Arr<Arr<f64>>, n_6782: i64) {
        let mut v_6783: f64 = f64::NAN;
        let mut o_6784: R<S19> = <R<S19>>::u();
        let mut c_6785: Ta<f32> = <Ta<f32>>::u();
        let mut i_6786: i64 = 0;
        let mut j_6787: f64 = f64::NAN;
        let mut x0_6788: f64 = f64::NAN;
        let mut x_6789: i64 = 0;
        let mut y_6790: f64 = f64::NAN;
        let mut L_6791: f64 = f64::NAN;
        let mut p_6792: f64 = f64::NAN;
        let mut a_6793: f64 = f64::NAN;
        let mut h_6794: f64 = f64::NAN;
        let mut q_6795: Arr<f64> = <Arr<f64>>::u();
        let mut s_6796: f64 = f64::NAN;
        let mut w_6797: f64 = f64::NAN;
        let mut e_6798: i64 = 0;
        v_6783 = S_6780.d[42].get();
        o_6784 = self.g_SEA_6504.r().get(n_6782);
        c_6785 = self.g_CR_6508.get(n_6782);
        q_6795 = Q_6781.get(11);
        s_6796 = vg(&self.g_SS_6501, n_6782);
        if (v_6783 < 0.03) {
            return;
        }
        i_6786 = 0;;
        'l1: while (i_6786 < o_6784.pk_.r().len()) {
            'c1: {
                x0_6788 = ((((o_6784.pk_.r().get(i_6786) + S_6780.sx_.r().get(n_6782)) % 256.0) + 256.0) % 256.0);;
                if (x0_6788 > 190.0) {
                    x0_6788 = (x0_6788 - 256.0);;
                }
                if ((x0_6788 < -40.0) || (x0_6788 > ((128 + 4) as f64))) {
                    break 'c1;
                }
                p_6792 = (0.5 + (0.5 * m::sin((((k_6779.t_.get() * 0.9) + ((i_6786 as f64) * 2.3)) + ((n_6782 as f64) * 1.7)))));;
                L_6791 = ((14.0 + (7.0 * p_6792)) * s_6796);;
                if (L_6791 > 34.0) {
                    L_6791 = 34.0;;
                }
                j_6787 = (-3.0 * s_6796);;
                'l2: while (j_6787 < L_6791) {
                    'c2: {
                        x_6789 = i64f(m::round((x0_6788 + j_6787)));;
                        if ((x_6789 < 0) || (x_6789 >= 128)) {
                            break 'c2;
                        }
                        w_6797 = self.f_clamp_2_0((j_6787 / L_6791), 0, 1);;
                        y_6790 = ((c_6785.get(self.f_clamp_2_3(i64f(m::round((x0_6788 + m::min(j_6787, 3.0)))), 0, (128 - 1))) - (((m::pow(w_6797, 0.8) * 5.4) * s_6796) * (0.5 + (p_6792 * 0.5)))) + ((((self.f_n2_946_1((((j_6787 * 0.12) + ((i_6786 * 7) as f64)) - (k_6779.t_.get() * 1.1)), n_6782) - 0.5) * 3.0) * s_6796) * w_6797));;
                        h_6794 = ((((2.4 * (1.0 - w_6797)) + 0.7) * s_6796) * (0.55 + (0.45 * self.f_n2_946_1((((j_6787 * 0.3) + ((i_6786 * 3) as f64)) - (k_6779.t_.get() * 2.2)), (n_6782 + 9)))));;
                        a_6793 = (((v_6783 * (1.0 - (w_6797 * w_6797))) * 0.9) * self.f_clamp_2_0(((j_6787 + (3.0 * s_6796)) / (4.0 * s_6796)), 0, 1));;
                        e_6798 = 0;
                        'l3: while ((e_6798 as f64) < h_6794) {
                            self.f_dot9_981_2(x_6789, (y_6790 + (e_6798 as f64)), &q_6795, (a_6793 * (if ((e_6798 as f64) > (h_6794 - 1.4)) { 0.5 } else { 1.0 })));
                            e_6798 = e_6798 + 1;
                        }
                    }
                    j_6787 = j_6787 + 1.0;
                }
            }
            i_6786 = i_6786 + 1;
        }
    }

    fn f_shafts_988(&self, k_7046: &R<S12>, S_7047: &R<S8>, Q_7048: &Arr<Arr<f64>>) {
        let mut x_7049: i64 = 0;
        let mut y_7050: i64 = 0;
        let mut a_7051: f64 = f64::NAN;
        let mut m_7052: f64 = f64::NAN;
        let mut d_7053: f64 = f64::NAN;
        let mut e_7054: f64 = f64::NAN;
        let mut h_7055: f64 = f64::NAN;
        let mut q_7056: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7057: Arr<f64> = <Arr<f64>>::u();
        let mut t_7058: f64 = f64::NAN;
        let mut w_7059: i64 = 0;
        let mut a_2_9931: f64 = f64::NAN;
        d_7053 = S_7047.d[39].get();
        e_7054 = S_7047.d[40].get();
        h_7055 = S_7047.d[43].get();
        q_7056 = self.f_mix_615(&Q_7048.get(3), &Q_7048.get(4), 0.4);
        q2_7057 = Q_7048.get(6);
        t_7058 = k_7046.t_.get();
        if (((d_7053 + e_7054) + h_7055) < 0.04) {
            return;
        }
        y_7050 = 9;;
        'l1: while (y_7050 < 40) {
            x_7049 = 0;;
            'l2: while (x_7049 < 128) {
                w_7059 = self.f_clamp_2_3(i64f(m::round(((x_7049 as f64) - (((y_7050 - 24) as f64) * 0.16)))), 0, 127);;
                m_7052 = (0.55 + (0.9 * (self.f_n2_946_0(((w_7059 as f64) * 0.32), (((y_7050 as f64) * 0.06) - (t_7058 * 0.5))) - 0.3)));;
                a_7051 = ((((((self.g_DIGR_6490.r().get(w_7059) * d_7053) * 0.72) + ((self.g_DIGD_6491.r().get(w_7059) * e_7054) * 0.62)) * m_7052) * self.f_clamp_2_0((((y_7050 - 9) as f64) / 5.0), 0, 1)) * self.f_clamp_2_0((((41 - y_7050) as f64) / 9.0), 0, 1));;
                if (a_7051 > 0.03) {
                    self.f_dot9_981_0(x_7049, y_7050, &q_7056, (if (a_7051 > 0.85) { 0.85 } else { a_7051 }));
                }
                if ((((h_7055 > 0.03) && (x_7049 > 58)) && (x_7049 < 100)) && (y_7050 > 12)) {
                    a_2_9931 = (((((h_7055 * self.f_clamp_2_0((((w_7059 - 60) as f64) / 8.0), 0, 1)) * self.f_clamp_2_0((((97 - w_7059) as f64) / 8.0), 0, 1)) * self.f_clamp_2_0((((38 - y_7050) as f64) / 16.0), 0, 1)) * (self.f_n2_946_0(((w_7059 as f64) * 0.42), (((y_7050 as f64) * 0.05) - (t_7058 * 0.6))) - 0.24)) * 1.1);;
                    if (a_2_9931 > 0.03) {
                        self.f_dot9_981_0(x_7049, y_7050, &q2_7057, a_2_9931);
                    }
                }
                x_7049 = x_7049 + 1;
            }
            y_7050 = y_7050 + 1;
        }
    }

    fn f_seascape_1032(&self, k_7494: &R<S12>, S_7495: &R<S8>, Q_7496: &Arr<Arr<f64>>) {
        self.g_fb_5.put(&S_7495.kb_.r(), f64::NAN);
        self.f_valley_989(&k_7494, &S_7495, &Q_7496);
        self.f_searamps_957(&k_7494, &S_7495, &Q_7496, 0);
        self.f_crests_955(&k_7494, &S_7495, 0);
        self.f_sealayer_958(&k_7494, &S_7495, &Q_7496, 0);
        self.f_sealayer_958(&k_7494, &S_7495, &Q_7496, 1);
        self.f_peak9_992(&k_7494, &S_7495, &Q_7496);
        self.f_islands_975(&k_7494, &S_7495, &Q_7496, 0);
        self.f_horns_993(&k_7494, &S_7495, &Q_7496, true);
        self.f_sealayer_958(&k_7494, &S_7495, &Q_7496, 2);
        self.f_sealayer_958(&k_7494, &S_7495, &Q_7496, 3);
        self.f_horns_993(&k_7494, &S_7495, &Q_7496, false);
        self.f_peakshade_1029(&k_7494, &S_7495);
        self.f_islands_975(&k_7494, &S_7495, &Q_7496, 1);
        self.f_spray_959(&k_7494, &S_7495, &Q_7496, 3);
        self.f_sealayer_958(&k_7494, &S_7495, &Q_7496, 4);
        self.f_spray_959(&k_7494, &S_7495, &Q_7496, 4);
        self.f_shafts_988(&k_7494, &S_7495, &Q_7496);
        S_7495.kf_.r().put(&self.g_fb_5, f64::NAN);
    }

    fn f_ridge9_994(&self, k_7133: &R<S12>, S_7134: &R<S8>, Q_7135: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7136: i64 = 0;
        let mut p_7137: [f64; 4] = <[f64; 4]>::u();
        let mut j_7138: f64 = f64::NAN;
        let mut A_7139: Arr<f64> = <Arr<f64>>::u();
        let mut B_7140: Arr<f64> = <Arr<f64>>::u();
        let mut Z_7141: Arr<f64> = <Arr<f64>>::u();
        let mut a_7142: f64 = f64::NAN;
        let mut h_7143: Arr<f64> = <Arr<f64>>::u();
        let mut q0_7144: f64 = f64::NAN;
        let mut q1_7145: f64 = f64::NAN;
        let mut q2_7146: f64 = f64::NAN;
        let mut cv_7147: f64 = f64::NAN;
        let mut sc_7148: Arr<f64> = <Arr<f64>>::u();
        let mut sc2_7149: Arr<f64> = <Arr<f64>>::u();
        let mut e_7150: f64 = f64::NAN;
        let mut f_7151: f64 = f64::NAN;
        let mut a_2_9965: f64 = f64::NAN;
        let mut h_3_9972: f64 = f64::NAN;
        A_7139 = k_7133.rk1_.get();
        B_7140 = k_7133.rk2_.get();
        Z_7141 = Q_7135.get(9);
        cv_7147 = S_7134.d[35].get();
        sc_7148 = k_7133.sc_.get();
        sc2_7149 = k_7133.sc2_.get();
        f_7151 = ((S_7134.w_.r().get(4) * 0.6) + (((S_7134.w_.r().get(5) + S_7134.w_.r().get(6)) + S_7134.w_.r().get(8)) * 0.1));
        i_7136 = 0;;
        'l1: while (i_7136 < self.g_RP_6487.r().len()) {
            p_7137 = self.g_RP_6487.r().get(i_7136);;
            j_7138 = (p_7137[0] * 3.0);;
            a_7142 = p_7137[1];;
            a_2_9965 = (if (a_7142 < 0.3) { 0.0 } else { (if (a_7142 < 0.52) { 0.4 } else { (if (a_7142 < 0.76) { 0.75 } else { 1.0 }) }) });;
            if (p_7137[3] < 1.2) {
                a_2_9965 = m::max(a_2_9965, 0.9);;
            }
            q0_7144 = (B_7140.get(0) + ((A_7139.get(0) - B_7140.get(0)) * a_2_9965));;
            q1_7145 = (B_7140.get(1) + ((A_7139.get(1) - B_7140.get(1)) * a_2_9965));;
            q2_7146 = (B_7140.get(2) + ((A_7139.get(2) - B_7140.get(2)) * a_2_9965));;
            if (cv_7147 > 0.05) {
                e_7150 = self.f_clamp_2_2((((((cv_7147 * 1.6) - 0.75) + (p_7137[1] * 0.7)) - (p_7137[2] * 0.35)) * 3.0), 0, 0.94);;
                h_7143 = (if (a_2_9965 > 0.5) { sc_7148.clone() } else { sc2_7149.clone() });;
                q0_7144 = (q0_7144 + ((h_7143.get(0) - q0_7144) * e_7150));;
                q1_7145 = (q1_7145 + ((h_7143.get(1) - q1_7145) * e_7150));;
                q2_7146 = (q2_7146 + ((h_7143.get(2) - q2_7146) * e_7150));;
            }
            h_3_9972 = self.f_clamp_2_2(((0.04 + f_7151) + ((p_7137[2] * 0.4) * (1.0 - (S_7134.d[36].get() * 0.75)))), 0, 0.94);;
            l_g_fb_5.setf(j_7138, (q0_7144 + ((Z_7141.get(0) - q0_7144) * h_3_9972)));;
            l_g_fb_5.setf((j_7138 + 1.0), (q1_7145 + ((Z_7141.get(1) - q1_7145) * h_3_9972)));;
            l_g_fb_5.setf((j_7138 + 2.0), (q2_7146 + ((Z_7141.get(2) - q2_7146) * h_3_9972)));;
            i_7136 = i_7136 + 1;
        }
    }

    fn f_pour_961(&self, k_6822: &R<S12>, S_6823: &R<S8>, Q_6824: &Arr<Arr<f64>>) {
        let mut v_6825: f64 = f64::NAN;
        let mut x_6826: i64 = 0;
        let mut y_6827: i64 = 0;
        let mut d_6828: i64 = 0;
        let mut c_6829: f64 = f64::NAN;
        let mut w_6830: f64 = f64::NAN;
        let mut e_6831: f64 = f64::NAN;
        let mut a_6832: f64 = f64::NAN;
        let mut n_6833: f64 = f64::NAN;
        let mut h_6834: f64 = f64::NAN;
        let mut g_6835: f64 = f64::NAN;
        let mut s_6836: i64 = 0;
        let mut t_6837: f64 = f64::NAN;
        let mut q0_6838: Arr<f64> = <Arr<f64>>::u();
        let mut q1_6839: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6840: Arr<f64> = <Arr<f64>>::u();
        v_6825 = S_6823.d[44].get();
        t_6837 = S_6823.d[16].get();
        q0_6838 = Q_6824.get(11);
        q1_6839 = self.f_mix_615(&Q_6824.get(10), &Q_6824.get(11), 0.68);
        q2_6840 = self.f_mix_615(&Q_6824.get(10), &Q_6824.get(11), 0.36);
        if (v_6825 < 0.03) {
            return;
        }
        x_6826 = 0;;
        'l1: while (x_6826 < 42) {
            s_6836 = i64f(m::floor(((x_6826 as f64) * 0.72)));;
            h_6834 = self.f_hsh_84_0(((s_6836 * 5) + 3));;
            g_6835 = self.f_hsh_84_0(((s_6836 * 11) + 7));;
            y_6827 = 30;;
            'l2: while (y_6827 < 53) {
                'c2: {
                    d_6828 = (y_6827 - 36);;
                    c_6829 = (16.0 + (if (d_6828 > 0) { ((d_6828 as f64) * 0.28) } else { 0.0 }));;
                    w_6830 = (if (d_6828 < 0) { ((6.5 - ((d_6828 as f64) * 1.1)) * v_6825) } else { ((5.4 + (m::pow((d_6828 as f64), 1.2) * 0.36)) * (0.55 + (v_6825 * 0.6))) });;
                    e_6831 = ((w_6830 - m::abs(((x_6826 as f64) - c_6829))) + ((self.f_pn_945_1((((y_6827 as f64) * 0.3) - (t_6837 * 0.9)), s_6836, 64) - 0.5) * 1.6));;
                    a_6832 = self.f_clamp_2_0((e_6831 + 0.6), 0, 1);;
                    if (d_6828 < 0) {
                        a_6832 = (a_6832 * self.f_clamp_2_0(((((d_6828 as f64) + (4.6 * v_6825)) + ((self.f_n2_946_1((((x_6826 as f64) * 0.2) + (t_6837 * 0.2)), 3) - 0.5) * 2.0)) / 1.6), 0, 1));;
                    } else {
                        a_6832 = (a_6832 * self.f_clamp_2_0(((((v_6825 * 2.0) - (((d_6828 as f64) * 0.13) * (1.25 - m::min(1.2, v_6825)))) * 1.7) + ((h_6834 - 0.5) * 0.5)), 0, 1));;
                    }
                    if (a_6832 < 0.04) {
                        break 'c2;
                    }
                    n_6833 = ((self.f_pn_945_1(((((y_6827 as f64) * 0.15) - (t_6837 * (0.8 + (g_6835 * 0.25)))) + (h_6834 * 40.0)), (s_6836 + 5), 64) * 0.7) + (h_6834 * 0.45));;
                    self.f_dot9_981_0(x_6826, y_6827, &(if ((((d_6828 as f64) < ((h_6834 * 6.0) - 1.0)) && (d_6828 > (-3))) || (n_6833 > 0.66)) { q0_6838.clone() } else { (if (n_6833 > 0.42) { q1_6839.clone() } else { q2_6840.clone() }) }), a_6832);
                }
                y_6827 = y_6827 + 1;
            }
            x_6826 = x_6826 + 1;
        }
    }

    fn f_glory_1030(&self, k_7478: &R<S12>, S_7479: &R<S8>) {
        let mut v_7480: f64 = f64::NAN;
        let mut x_7481: i64 = 0;
        let mut y_7482: i64 = 0;
        let mut d_7483: f64 = f64::NAN;
        let mut n_7484: i64 = 0;
        let mut a_7485: f64 = f64::NAN;
        v_7480 = k_7478.glo_.get();
        if (v_7480 < 0.03) {
            return;
        }
        if !self.g_GLC_6622.get().some() {
            self.g_GLC_6622.set((Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 252.0, 232.0]), Arr::of(vec![160.0, 200.0, 255.0]), Arr::of(vec![168.0, 244.0, 216.0]), Arr::of(vec![255.0, 240.0, 160.0]), Arr::of(vec![255.0, 156.0, 144.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) }));;
        }
        y_7482 = 29;;
        'l1: while (y_7482 < 56) {
            x_7481 = 34;;
            'l2: while (x_7481 < 66) {
                'c2: {
                    d_7483 = m::sqrt(((((x_7481 - 50) * (x_7481 - 50)) as f64) + ((((y_7482 - 42) * (y_7482 - 42)) as f64) * 1.3)));;
                    if (d_7483 > 11.5) {
                        break 'c2;
                    }
                    n_7484 = (if (d_7483 < 3.0) { 0 } else { (if (d_7483 < 5.2) { 1 } else { (if (d_7483 < 7.0) { 2 } else { (if (d_7483 < 8.6) { 3 } else { 4 }) }) }) });;
                    a_7485 = (((if (n_7484 != 0) { 0.4 } else { 0.5 }) * self.f_clamp_2_1((0.35 + (self.f_n2_946_0((((x_7481 as f64) - S_7479.sx_.r().get(5)) * 0.12), ((y_7482 as f64) * 0.34)) * 1.2)), 0.2, 1.1)) * self.f_clamp_2_0(((11.5 - d_7483) * 0.45), 0, 1));;
                    self.f_dot9_981_0(x_7481, y_7482, &self.g_GLC_6622.r().get(n_7484), (v_7480 * a_7485));
                }
                x_7481 = x_7481 + 1;
            }
            y_7482 = y_7482 + 1;
        }
    }

    fn f_halo_621_1(&self, cx_4178: f64, cy_4179: f64, r_4180: f64, q_4181: &Arr<f64>, a_4182: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_4178 = cx_4178;
        let mut cy_4179 = cy_4179;
        let mut i_4183: f64 = f64::NAN;
        let mut j_4184: f64 = f64::NAN;
        let mut rr_4185: f64 = f64::NAN;
        let mut v_4186: f64 = f64::NAN;
        let mut n_4187: f64 = f64::NAN;
        let mut f_4188: f64 = f64::NAN;
        let mut q_2_8929: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_8931: f64 = f64::NAN;
        rr_4185 = (r_4180 * r_4180);
        q_2_8929 = self.f_C_1(&q_4181);;
        cx_4178 = ((i32f(cx_4178) | i32i(0)) as f64);;
        cy_4179 = ((i32f(cy_4179) | i32i(0)) as f64);;
        j_4184 = m::max((-r_4180), (-cy_4179));;
        'l1: while ((j_4184 <= r_4180) && ((cy_4179 + j_4184) < 64.0)) {
            i_4183 = m::max((-r_4180), (-cx_4178));;
            'l2: while ((i_4183 <= r_4180) && ((cx_4178 + i_4183) < 128.0)) {
                'c2: {
                    v_4186 = ((i_4183 * i_4183) + (j_4184 * j_4184));;
                    if (v_4186 >= rr_4185) {
                        break 'c2;
                    }
                    v_2_8931 = (1.0 - (m::sqrt(v_4186) / r_4180));;
                    v_2_8931 = (v_2_8931 * ((a_4182 * (0.5 + (0.5 * v_2_8931))) * 1.5));;
                    n_4187 = (((((cy_4179 + j_4184) * 128.0) + cx_4178) + i_4183) * 3.0);
                    f_4188 = (1.0 / 255.0);
                    { let t0 = n_4187; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((((255 - l_g_fb_5.getif(n_4187)) as f64) * q_2_8929.get(0)) * f_4188) * v_2_8931)); l_g_fb_5.setf(t0, t2);  };
                    { let t3 = (n_4187 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((((255 - l_g_fb_5.getif((n_4187 + 1.0))) as f64) * q_2_8929.get(1)) * f_4188) * v_2_8931)); l_g_fb_5.setf(t3, t5);  };
                    { let t6 = (n_4187 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((((255 - l_g_fb_5.getif((n_4187 + 2.0))) as f64) * q_2_8929.get(2)) * f_4188) * v_2_8931)); l_g_fb_5.setf(t6, t8);  };
                }
                i_4183 = i_4183 + 1.0;
            }
            j_4184 = j_4184 + 1.0;
        }
    }

    fn f_below_991(&self, k_7090: &R<S12>, S_7091: &R<S8>) {
        let mut i_7092: i64 = 0;
        let mut g_7093: [f64; 4] = <[f64; 4]>::u();
        let mut v_7094: f64 = f64::NAN;
        v_7094 = ((((k_7090.nW_.get() + (k_7090.uW_.get() * 0.3)) * (1.0 - (S_7091.d[36].get() * 0.6))) * (1.0 - (S_7091.w_.r().get(4) * 0.5))) * (1.0 - (S_7091.d[31].get() * 0.4)));
        if (v_7094 < 0.05) {
            return;
        }
        i_7092 = 0;;
        'l1: while (i_7092 < 5) {
            g_7093 = self.g_GLW_6557.get(i_7092);;
            self.f_halo_621_1(g_7093[0], g_7093[1], g_7093[2], &Arr::of(vec![255.0, 168.0, 80.0]), (((0.4 * g_7093[3]) * v_7094) * (0.86 + (0.14 * m::sin(((k_7090.t_.get() * 0.5) + ((i_7092 * 2) as f64)))))));
            i_7092 = i_7092 + 1;
        }
    }

    fn f_nearsea_1033(&self, k_7497: &R<S12>, S_7498: &R<S8>, Q_7499: &Arr<Arr<f64>>) {
        self.g_fb_5.put(&S_7498.kf_.r(), f64::NAN);
        self.f_searamps_957(&k_7497, &S_7498, &Q_7499, 5);
        self.f_crests_955(&k_7497, &S_7498, 5);
        self.f_ridge9_994(&k_7497, &S_7498, &Q_7499);
        self.f_pour_961(&k_7497, &S_7498, &Q_7499);
        self.f_islands_975(&k_7497, &S_7498, &Q_7499, 2);
        self.f_sealayer_958(&k_7497, &S_7498, &Q_7499, 5);
        self.f_spray_959(&k_7497, &S_7498, &Q_7499, 5);
        self.f_sealayer_958(&k_7497, &S_7498, &Q_7499, 6);
        self.f_glory_1030(&k_7497, &S_7498);
        self.f_below_991(&k_7497, &S_7498);
        S_7498.kc_.r().put(&self.g_fb_5, f64::NAN);
    }

    fn f_ropeY_996_0(&self, x_7155: i64) -> f64 {
        let mut d_7156: i64 = 0;
        d_7156 = (66 - x_7155);
        return (if (d_7156 < 0) { 30.0 } else { ((30.0 + ((d_7156 as f64) * 0.15)) + (((d_7156 * d_7156) as f64) * 0.0018)) });
    }

    fn f_ropeline_1003(&self, k_7224: &R<S12>, S_7225: &R<S8>, Q_7226: &Arr<Arr<f64>>) {
        let mut x_7227: i64 = 0;
        let mut y_7228: f64 = f64::NAN;
        let mut i_7229: i64 = 0;
        let mut f_7230: f64 = f64::NAN;
        let mut c_7231: Ta<f32> = <Ta<f32>>::u();
        let mut q_7232: Arr<f64> = <Arr<f64>>::u();
        let mut a_7233: f64 = f64::NAN;
        let mut sw_7234: f64 = f64::NAN;
        let mut ic_7235: f64 = f64::NAN;
        let mut sn_7236: bool = false;
        c_7231 = self.g_CR_6508.get(5);
        q_7232 = k_7224.str_.get();
        sw_7234 = ((m::sin((k_7224.t_.get() * 2.1)) * S_7225.d[32].get()) * 0.5);
        ic_7235 = S_7225.d[45].get();
        sn_7236 = (S_7225.d[35].get() > 0.6);
        x_7227 = 0;;
        'l1: while (x_7227 < 76) {
            'c1: {
                y_7228 = (self.f_ropeY_996_0(x_7227) + (if (x_7227 < 66) { (sw_7234 * m::sin((((x_7227 as f64) / 66.0) * 3.141592653589793))) } else { 0.0 }));;
                a_7233 = (self.f_clamp_2_0(((c_7231.get(x_7227) - y_7228) * 0.6), 0, 1) * 0.95);;
                if (a_7233 <= 0.0) {
                    break 'c1;
                }
                i_7229 = i64f(m::floor(y_7228));;
                f_7230 = (y_7228 - (i_7229 as f64));;
                self.f_dot9_981_0(x_7227, i_7229, &q_7232, (a_7233 * (1.0 - f_7230)));
                self.f_dot9_981_0(x_7227, (i_7229 + 1), &q_7232, (a_7233 * f_7230));
                if (sn_7236 && (x_7227 < 74)) {
                    self.f_dot9_981_0(x_7227, (i_7229 - 1), &k_7224.sc_.get(), a_7233);
                }
                if ((sn_7236 && (x_7227 < 74)) && (f_7230 > 0.4)) {
                    self.f_dot9_981_0(x_7227, i_7229, &k_7224.sc_.get(), (a_7233 * f_7230));
                } else {
                    if (((ic_7235 > 0.3) && ((x_7227 % 5) == 2)) && (x_7227 < 60)) {
                        self.f_dot9_981_0(x_7227, (i_7229 + 1), &k_7224.sc_.get(), a_7233);
                        if ((x_7227 % 2) != 0) {
                            self.f_dot9_981_0(x_7227, (i_7229 + 2), &k_7224.sc_.get(), (a_7233 * ic_7235));
                        }
                    }
                }
            }
            x_7227 = x_7227 + 1;
        }
    }

    fn f_ropeY_996_1(&self, x_7155: f64) -> f64 {
        let mut d_7156: f64 = f64::NAN;
        d_7156 = (66.0 - x_7155);
        return (if (d_7156 < 0.0) { 30.0 } else { ((30.0 + (d_7156 * 0.15)) + ((d_7156 * d_7156) * 0.0018)) });
    }

    fn f_CP_1004_0(&self, x_7237: i64, y_7238: i64, w_7239: i64, h_7240: i64, q_7241: &Arr<f64>) {
        let mut c_7242: Ta<f32> = <Ta<f32>>::u();
        let mut i_7243: i64 = 0;
        let mut j_7244: i64 = 0;
        let mut m_7245: f64 = f64::NAN;
        c_7242 = self.g_CR_6508.get(5);
        i_7243 = x_7237;;
        'l1: while (i_7243 < (x_7237 + w_7239)) {
            'c1: {
                if ((i_7243 < 0) || (i_7243 >= 128)) {
                    break 'c1;
                }
                m_7245 = (if (i_7243 > 60) { 99.0 } else { ((c_7242.get(i_7243) + 0.4) + ((self.f_n2_946_1(((i_7243 as f64) * 0.6), 3) - 0.5) * 2.0)) });;
                j_7244 = y_7238;;
                'l2: while (j_7244 < (y_7238 + h_7240)) {
                    if ((j_7244 as f64) < m_7245) {
                        self.f_dot9_981_0(i_7243, j_7244, &q_7241, self.f_clamp_2_0(((m_7245 - (j_7244 as f64)) * 0.8), 0, 1));
                    }
                    j_7244 = j_7244 + 1;
                }
            }
            i_7243 = i_7243 + 1;
        }
    }

    fn f_clamp_2_4(&self, v_322: f64, a_323: f64, b_324: i64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > (b_324 as f64)) { (b_324 as f64) } else { v_322 }) });
    }

    fn f_cablecar_1005(&self, k_7246: &R<S12>, S_7247: &R<S8>) {
        let mut X_7248: i64 = 0;
        let mut Y_7249: i64 = 0;
        let mut w_7250: i64 = 0;
        let mut r_7251: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7252: Arr<f64> = <Arr<f64>>::u();
        let mut hi_7253: Arr<f64> = <Arr<f64>>::u();
        let mut cr_7254: Arr<f64> = <Arr<f64>>::u();
        let mut m_7255: Arr<f64> = <Arr<f64>>::u();
        let mut l_7256: f64 = f64::NAN;
        let mut g_7257: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7258: Arr<f64> = <Arr<f64>>::u();
        let mut c_7259: f64 = f64::NAN;
        X_7248 = i64f(m::round(S_7247.d[3].get()));
        Y_7249 = i64f(m::round((self.f_ropeY_996_1(S_7247.d[3].get()) + (((m::sin((k_7246.t_.get() * 2.1)) * S_7247.d[32].get()) * 0.4) * m::sin((self.f_clamp_2_0(((X_7248 as f64) / 66.0), 0, 1) * 3.141592653589793))))));
        w_7250 = i64f(m::round((m::sin((k_7246.t_.get() * 1.7)) * m::min(1.4, (S_7247.d[32].get() * 1.3)))));
        r_7251 = self.f_nq_979(&k_7246, &Arr::of(vec![244.0, 72.0, 60.0]));
        r2_7252 = self.f_nq_979(&k_7246, &Arr::of(vec![188.0, 48.0, 72.0]));
        hi_7253 = self.f_nq_979(&k_7246, &Arr::of(vec![255.0, 132.0, 100.0]));
        cr_7254 = self.f_nq_979(&k_7246, &Arr::of(vec![255.0, 240.0, 216.0]));
        m_7255 = self.f_nq_979(&k_7246, &Arr::of(vec![92.0, 92.0, 132.0]));
        l_7256 = (1.0 - k_7246.dw_.get());
        g_7257 = self.f_mix_615(&self.f_nq_979(&k_7246, &Arr::of(vec![76.0, 128.0, 176.0])), &Arr::of(vec![255.0, 208.0, 112.0]), (l_7256 * 0.95));
        g2_7258 = self.f_mix_615(&self.f_nq_979(&k_7246, &Arr::of(vec![168.0, 220.0, 240.0])), &Arr::of(vec![255.0, 240.0, 176.0]), (l_7256 * 0.95));
        c_7259 = self.g_CR_6508.at(5).get(self.f_clamp_2_3(X_7248, 0, 127));
        self.f_CP_1004_0((X_7248 - 2), Y_7249, 4, 1, &m_7255);
        self.f_CP_1004_0((X_7248 - 1), (Y_7249 + 1), 1, 2, &m_7255);
        X_7248 = (X_7248 + w_7250);;
        self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 3), 8, 1, &cr_7254);
        self.f_CP_1004_0((X_7248 - 5), (Y_7249 + 4), 10, 5, &r_7251);
        self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 9), 8, 1, &r2_7252);
        self.f_CP_1004_0((X_7248 - 5), (Y_7249 + 4), 10, 1, &hi_7253);
        self.f_CP_1004_0((X_7248 + 4), (Y_7249 + 5), 1, 4, &r2_7252);
        self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 5), 2, 2, &g_7257);
        self.f_CP_1004_0((X_7248 - 1), (Y_7249 + 5), 2, 2, &g_7257);
        self.f_CP_1004_0((X_7248 + 2), (Y_7249 + 5), 2, 2, &g_7257);
        self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 5), 1, 1, &g2_7258);
        self.f_CP_1004_0((X_7248 - 1), (Y_7249 + 5), 1, 1, &g2_7258);
        self.f_CP_1004_0((X_7248 + 2), (Y_7249 + 5), 1, 1, &g2_7258);
        self.f_CP_1004_0((X_7248 - 5), (Y_7249 + 8), 9, 1, &cr_7254);
        if (S_7247.d[35].get() > 0.3) {
            self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 2), 8, 1, &k_7246.sc_.get());
            if (S_7247.d[35].get() > 0.75) {
                self.f_CP_1004_0((X_7248 - 3), (Y_7249 + 1), 2, 1, &k_7246.sc_.get());
            }
        }
        if (S_7247.d[45].get() > 0.4) {
            self.f_CP_1004_0((X_7248 - 4), (Y_7249 + 10), 1, 2, &k_7246.sc_.get());
            self.f_CP_1004_0((X_7248 + 1), (Y_7249 + 10), 1, 1, &k_7246.sc_.get());
        }
        l_7256 = (l_7256 * self.f_clamp_2_4((((c_7259 - (Y_7249 as f64)) - 4.0) / 4.0), 0.25, 1));;
        if (l_7256 > 0.05) {
            let _ = k_7246.G_.r().push(R::new(S13 { _0_: Cell::new((X_7248 as f64)), _1_: Cell::new(((Y_7249 + 6) as f64)), _2_: Cell::new(9.0), _3_: JC::new(Arr::of(vec![255.0, 176.0, 80.0])), _4_: Cell::new((0.42 * l_7256)) }));
        }
    }

    fn f_cloudshade_1001(&self, S_7204: &R<S8>, x_7205: i64, y_7206: i64) -> f64 {
        let mut a_7207: f64 = f64::NAN;
        a_7207 = ((((((x_7205 as f64) - (((y_7206 - 40) as f64) * 0.9)) - S_7204.d[17].get()) % 84.0) + 84.0) % 84.0);
        return (self.f_smooth01_150_2(a_7207, 0, 9) * (1.0 - self.f_smooth01_150_2(a_7207, 34, 46)));
    }

    fn f_crag_1000(&self, k_7177: &R<S12>, S_7178: &R<S8>, Q_7179: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7180: f64 = f64::NAN;
        let mut n_7181: i64 = 0;
        let mut j_7182: f64 = f64::NAN;
        let mut a_7183: f64 = f64::NAN;
        let mut t_7184: i64 = 0;
        let mut R_7185: Ta<f32> = <Ta<f32>>::u();
        let mut G_7186: Ta<f32> = <Ta<f32>>::u();
        let mut q0_7187: f64 = f64::NAN;
        let mut q1_7188: f64 = f64::NAN;
        let mut q2_7189: f64 = f64::NAN;
        let mut x_7190: i64 = 0;
        let mut y_7191: i64 = 0;
        let mut cov_7192: f64 = f64::NAN;
        let mut sc_7193: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7194: Arr<f64> = <Arr<f64>>::u();
        let mut d_7195: f64 = f64::NAN;
        let mut wet_7196: f64 = f64::NAN;
        let mut wt_7197: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7198: f64 = f64::NAN;
        let mut D_7199: Arr<f64> = <Arr<f64>>::u();
        let mut sl_7200: f64 = f64::NAN;
        let mut sn_7201: f64 = f64::NAN;
        let mut tt_7202: f64 = f64::NAN;
        let mut g_7203: i64 = 0;
        let mut g_2_10004: i64 = 0;
        let mut g_3_10005: i64 = 0;
        let mut g_4_10006: i64 = 0;
        let mut g_5_10007: Arr<f64> = <Arr<f64>>::u();
        let mut d_3_10013: f64 = f64::NAN;
        let mut d_4_10014: f64 = f64::NAN;
        let mut d_5_10015: f64 = f64::NAN;
        R_7185 = k_7177.RK_.get();
        G_7186 = k_7177.RG_.get();
        cov_7192 = S_7178.d[35].get();
        sc_7193 = k_7177.sc_.get();
        s2_7194 = k_7177.sc2_.get();
        wet_7196 = S_7178.d[46].get();
        wt_7197 = Q_7179.get(10);
        sh_7198 = k_7177.shade_.get();
        D_7199 = k_7177.shq_.get();
        sl_7200 = k_7177.sl_.get();
        sn_7201 = S_7178.d[11].get();
        tt_7202 = k_7177.t_.get();
        n_7181 = 0;;
        'l1: while (n_7181 < self.g_CGL_6497.r().len()) {
            i_7180 = self.g_CGL_6497.r().get(n_7181);;
            j_7182 = (i_7180 * 3.0);;
            t_7184 = self.g_CGT_6493.r().getif(i_7180);;
            x_7190 = (i32f(i_7180) & i32i(127));;
            y_7191 = (i32f(i_7180) >> (7 & 31));;
            a_7183 = (((self.g_CGA_6494.r().getf(i_7180) * k_7177.dw_.get()) + (self.g_CGB_6495.r().getf(i_7180) * k_7177.uW_.get())) + (self.g_CGC_6496.r().getf(i_7180) * k_7177.nW_.get()));;
            if (t_7184 == 2) {
                a_7183 = (a_7183 + (m::sin((((x_7190 as f64) * 0.42) - (tt_7202 * (1.2 + (S_7178.d[32].get() * 3.4))))) * (0.06 + (S_7178.d[32].get() * 0.12))));;
                g_7203 = (i32f((a_7183 * 23.0)) | i32i(0));;
                g_2_10004 = ((if (g_7203 < 0) { 0 } else { (if (g_7203 > 23) { 23 } else { g_7203 }) }) * 3);;
                q0_7187 = G_7186.get(g_2_10004);;
                q1_7188 = G_7186.get((g_2_10004 + 1));;
                q2_7189 = G_7186.get((g_2_10004 + 2));;
            } else {
                g_3_10005 = (i32f((a_7183 * 7.99)) | i32i(0));;
                g_4_10006 = ((if (g_3_10005 < 0) { 0 } else { (if (g_3_10005 > 7) { 7 } else { g_3_10005 }) }) * 3);;
                q0_7187 = R_7185.get(g_4_10006);;
                q1_7188 = R_7185.get((g_4_10006 + 1));;
                q2_7189 = R_7185.get((g_4_10006 + 2));;
            }
            if (cov_7192 > 0.02) {
                d_7195 = self.f_clamp_2_0(((((cov_7192 * 1.5) - (if (t_7184 == 2) { 0.1 } else { (1.5 - (self.g_CGA_6494.r().getf(i_7180) * 1.05)) })) - (self.g_TC9_6484.r().getf(i_7180) * 0.4)) * 4.0), 0, 1);;
                if (d_7195 > 0.0) {
                    g_5_10007 = (if (a_7183 > 0.5) { sc_7193.clone() } else { s2_7194.clone() });;
                    q0_7187 = (q0_7187 + ((g_5_10007.get(0) - q0_7187) * d_7195));;
                    q1_7188 = (q1_7188 + ((g_5_10007.get(1) - q1_7188) * d_7195));;
                    q2_7189 = (q2_7189 + ((g_5_10007.get(2) - q2_7189) * d_7195));;
                }
            }
            if ((wet_7196 > 0.04) && (t_7184 == 1)) {
                d_3_10013 = self.f_n2_946_0((((x_7190 as f64) * 0.5) + ((y_7191 as f64) * 0.08)), (((y_7191 as f64) * 0.13) - (tt_7202 * 0.9)));;
                d_4_10014 = (if (d_3_10013 > 0.62) { (wet_7196 * 0.5) } else { 0.0 });;
                q0_7187 = (q0_7187 + (((wt_7197.get(0) - q0_7187) * d_4_10014) - (10.0 * wet_7196)));;
                q1_7188 = (q1_7188 + (((wt_7197.get(1) - q1_7188) * d_4_10014) - (9.0 * wet_7196)));;
                q2_7189 = (q2_7189 + (((wt_7197.get(2) - q2_7189) * d_4_10014) - (6.0 * wet_7196)));;
            }
            if (sh_7198 > 0.02) {
                d_5_10015 = ((self.f_cloudshade_1001(&S_7178, x_7190, y_7191) * sh_7198) * 0.42);;
                q0_7187 = (q0_7187 + ((D_7199.get(0) - q0_7187) * d_5_10015));;
                q1_7188 = (q1_7188 + ((D_7199.get(1) - q1_7188) * d_5_10015));;
                q2_7189 = (q2_7189 + ((D_7199.get(2) - q2_7189) * d_5_10015));;
            }
            l_g_fb_5.setf(j_7182, (if (q0_7187 < 0.0) { 0.0 } else { q0_7187 }));;
            l_g_fb_5.setf((j_7182 + 1.0), (if (q1_7188 < 0.0) { 0.0 } else { q1_7188 }));;
            l_g_fb_5.setf((j_7182 + 2.0), (if (q2_7189 < 0.0) { 0.0 } else { q2_7189 }));;
            n_7181 = n_7181 + 1;
        }
    }

    fn f_spring_1012(&self, k_7339: &R<S12>, S_7340: &R<S8>, Q_7341: &Arr<Arr<f64>>) {
        let mut y_7342: i64 = 0;
        let mut p_7343: f64 = f64::NAN;
        let mut v_7344: f64 = f64::NAN;
        let mut fz_7345: f64 = f64::NAN;
        let mut q_7346: Arr<f64> = <Arr<f64>>::u();
        let mut q2_7347: Arr<f64> = <Arr<f64>>::u();
        let mut x_7348: i64 = 0;
        let mut i_7349: i64 = 0;
        let mut w_7350: i64 = 0;
        let mut t_7351: f64 = f64::NAN;
        let mut y_2_10075: i64 = 0;
        let mut x_3_10077: i64 = 0;
        v_7344 = S_7340.d[47].get();
        fz_7345 = self.f_clamp_2_0(((S_7340.d[45].get() * 1.3) - 0.35), 0, 1);
        q_7346 = Q_7341.get(11);
        q2_7347 = Q_7341.get(9);
        w_7350 = (2 + i64f(m::round((v_7344 * 2.0))));
        t_7351 = (k_7339.t_.get() * (4.2 + (v_7344 * 2.0)));
        if (fz_7345 > 0.6) {
            y_7342 = 44;;
            'l1: while (y_7342 < 60) {
                x_7348 = (100 + (if (y_7342 > 50) { 1 } else { 0 }));;
                self.f_R9_980_1(x_7348, y_7342, (if (y_7342 < 47) { 1 } else { (3 - (if ((y_7342 % 5) == 0) { 1 } else { 0 })) }), 1, &(if ((y_7342 % 4) != 0) { k_7339.sc2_.get() } else { k_7339.sc_.get() }));
                self.f_R9_980_1(x_7348, y_7342, 1, 1, &k_7339.wt_.get());
                y_7342 = y_7342 + 1;
            }
            return;
        }
        y_2_10075 = 44;;
        'l2: while (y_2_10075 < 61) {
            x_3_10077 = (100 + (if (y_2_10075 > 50) { 1 } else { 0 }));;
            i_7349 = 0;;
            'l3: while (i_7349 < w_7350) {
                p_7343 = self.f_pn_945_1(((((y_2_10075 as f64) * 0.34) - (t_7351 * 0.4)) + ((i_7349 * 7) as f64)), (i_7349 * 3), 64);;
                if (p_7343 > (0.34 - (v_7344 * 0.2))) {
                    self.f_dot9_981_0((x_3_10077 + i_7349), y_2_10075, &(if (p_7343 > 0.56) { q_7346.clone() } else { q2_7347.clone() }), 0.92);
                }
                i_7349 = i_7349 + 1;
            }
            y_2_10075 = y_2_10075 + 1;
        }
        self.f_R9_980_1(99, 43, 4, 1, &self.f_nq_979(&k_7339, &Arr::of(vec![84.0, 88.0, 124.0])));
    }

    fn f_spouts_1013(&self, k_7352: &R<S12>, S_7353: &R<S8>, Q_7354: &Arr<Arr<f64>>) {
        let mut v_7355: f64 = f64::NAN;
        let mut i_7356: i64 = 0;
        let mut y_7357: f64 = f64::NAN;
        let mut p_7358: f64 = f64::NAN;
        let mut s_7359: [f64; 3] = <[f64; 3]>::u();
        let mut v_2_10080: f64 = f64::NAN;
        v_7355 = S_7353.d[47].get();
        if (v_7355 < 0.5) {
            return;
        }
        v_2_10080 = ((v_7355 - 0.5) * 2.0);;
        i_7356 = 0;;
        'l1: while (i_7356 < self.g_SPO_6584.len()) {
            s_7359 = self.g_SPO_6584.get(i_7356);;
            y_7357 = s_7359[1];;
            'l2: while (y_7357 < s_7359[2]) {
                p_7358 = self.f_pn_945_1((((y_7357 * 0.4) - (k_7352.t_.get() * 4.4)) + ((i_7356 * 9) as f64)), i_7356, 64);;
                if (p_7358 > (0.52 - (v_2_10080 * 0.3))) {
                    self.f_dot9_981_1(s_7359[0], y_7357, &(if (p_7358 > 0.6) { k_7352.r1_.get() } else { k_7352.r2_.get() }), (0.9 * v_2_10080));
                    if (p_7358 > 0.5) {
                        self.f_dot9_981_1((s_7359[0] + 1.0), y_7357, &k_7352.r2_.get(), (0.7 * v_2_10080));
                    }
                }
                y_7357 = y_7357 + 1.0;
            }
            i_7356 = i_7356 + 1;
        }
    }

    fn f_R9_980_2(&self, x_6965: f64, y_6966: f64, w_6967: i64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: f64 = f64::NAN;
        let mut b_6971: f64 = f64::NAN;
        let mut c_6972: f64 = f64::NAN;
        let mut d_6973: f64 = f64::NAN;
        let mut i_6974: f64 = f64::NAN;
        let mut j_6975: f64 = f64::NAN;
        let mut n_6976: f64 = f64::NAN;
        a_6970 = m::max(0.0, x_6965);
        b_6971 = m::min(128.0, (x_6965 + (w_6967 as f64)));
        c_6972 = m::max(0.0, y_6966);
        d_6973 = m::min(64.0, (y_6966 + (h_6968 as f64)));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while (i_6974 < b_6971) {
                n_6976 = (((j_6975 * 128.0) + i_6974) * 3.0);
                l_g_fb_5.setf(n_6976, q_6969.get(0));;
                l_g_fb_5.setf((n_6976 + 1.0), q_6969.get(1));;
                l_g_fb_5.setf((n_6976 + 2.0), q_6969.get(2));;
                i_6974 = i_6974 + 1.0;
            }
            j_6975 = j_6975 + 1.0;
        }
    }

    fn f_stair_1002(&self, k_7208: &R<S12>, S_7209: &R<S8>, Q_7210: &Arr<Arr<f64>>) {
        let mut i_7211: i64 = 0;
        let mut s_7212: [f64; 2] = <[f64; 2]>::u();
        let mut a_7213: Arr<f64> = <Arr<f64>>::u();
        let mut b_7214: Arr<f64> = <Arr<f64>>::u();
        let mut d_7215: Arr<f64> = <Arr<f64>>::u();
        let mut w_7216: Arr<f64> = <Arr<f64>>::u();
        let mut rp_7217: Arr<f64> = <Arr<f64>>::u();
        let mut cv_7218: f64 = f64::NAN;
        let mut p_7219: f64 = f64::NAN;
        let mut j_7220: i64 = 0;
        let mut y_7221: f64 = f64::NAN;
        let mut x_7222: f64 = f64::NAN;
        let mut m_7223: f64 = f64::NAN;
        let mut i_2_10016: i64 = 0;
        let mut i_3_10017: i64 = 0;
        let mut s_3_10019: [f64; 2] = <[f64; 2]>::u();
        let mut s_4_10020: [f64; 2] = <[f64; 2]>::u();
        let mut p_3_10022: f64 = f64::NAN;
        a_7213 = k_7208.st3_.get();
        b_7214 = k_7208.st1_.get();
        d_7215 = k_7208.st2_.get();
        w_7216 = self.f_nq_979(&k_7208, &Arr::of(vec![140.0, 92.0, 92.0]));
        rp_7217 = (if (k_7208.dw_.get() > 0.5) { self.f_nq_979(&k_7208, &Arr::of(vec![255.0, 220.0, 140.0])) } else { self.f_mix_615(&self.f_nq_979(&k_7208, &Arr::of(vec![255.0, 220.0, 140.0])), &k_7208.wt_.get(), 0.2) });
        cv_7218 = S_7209.d[35].get();
        m_7223 = S_7209.d[32].get();
        i_7211 = 0;;
        'l1: while (i_7211 < 12) {
            s_7212 = self.g_ST_6566.get(i_7211);;
            self.f_R9_980_2(s_7212[0], s_7212[1], 6, 1, &(if (cv_7218 > 0.5) { k_7208.sc_.get() } else { a_7213.clone() }));
            self.f_R9_980_2(s_7212[0], (s_7212[1] + 1.0), 6, 1, &(if ((i32i(i_7211) & i32i(1)) != 0) { b_7214.clone() } else { d_7215.clone() }));
            if ((cv_7218 > 0.2) && (cv_7218 <= 0.5)) {
                self.f_R9_980_2((s_7212[0] + (((i_7211 * 5) % 3) as f64)), s_7212[1], 3, 1, &k_7208.sc_.get());
            }
            i_7211 = i_7211 + 1;
        }
        if (S_7209.d[46].get() > 0.3) {
            i_2_10016 = 0;;
            'l2: while (i_2_10016 < 12) {
                s_3_10019 = self.g_ST_6566.get(i_2_10016);;
                p_7219 = self.f_pn_945_1((((i_2_10016 as f64) * 0.8) - (k_7208.t_.get() * 2.4)), 4, 64);;
                if (p_7219 > 0.46) {
                    self.f_dot9_981_1(((s_3_10019[0] + 1.0) + ((i32i(i_2_10016) & i32i(1)) as f64)), s_3_10019[1], &k_7208.r1_.get(), S_7209.d[46].get());
                }
                if (p_7219 > 0.4) {
                    self.f_dot9_981_1(((s_3_10019[0] + 1.0) + ((i32i(i_2_10016) & i32i(1)) as f64)), (s_3_10019[1] + 1.0), &k_7208.r2_.get(), S_7209.d[46].get());
                }
                i_2_10016 = i_2_10016 + 1;
            }
        }
        i_3_10017 = 0;;
        'l3: while (i_3_10017 < 6) {
            s_4_10020 = self.g_ST_6566.get((i_3_10017 * 2));;
            x_7222 = (s_4_10020[0] + 5.0);;
            y_7221 = s_4_10020[1];;
            self.f_R9_980_2(x_7222, (y_7221 - 5.0), 1, 6, &w_7216);
            if (cv_7218 > 0.4) {
                self.f_R9_980_2(x_7222, (y_7221 - 6.0), 1, 1, &k_7208.sc_.get());
            }
            if (i_3_10017 < 5) {
                j_7220 = 1;;
                'l4: while (j_7220 < 6) {
                    p_3_10022 = ((j_7220 as f64) / 6.0);;
                    self.f_dot9_981_1((x_7222 - (j_7220 as f64)), (((y_7221 - 5.0) + (p_3_10022 * 4.0)) + (m::sin((p_3_10022 * 3.141592653589793)) * (1.6 + ((0.5 * m::sin(((k_7208.t_.get() * 1.6) + (i_3_10017 as f64)))) * m::min(1.0, (m_7223 * 2.0)))))), &(if (cv_7218 > 0.7) { k_7208.sc_.get() } else { rp_7217.clone() }), f64::NAN);
                    j_7220 = j_7220 + 1;
                }
            }
            i_3_10017 = i_3_10017 + 1;
        }
    }

    fn f_px_616(&self, x_4143: i64, y_4144: i64, q_4145: &Arr<f64>, a_4146: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_4145 = q_4145.clone();
        let mut i_4147: i64 = 0;
        if !((((x_4143 >= 0) && (y_4144 >= 0)) && (x_4143 < 128)) && (y_4144 < 64)) {
            return;
        }
        i_4147 = ((((i32i(y_4144) | i32i(0)) * 128) + (i32i(x_4143) | i32i(0))) * 3);
        if (a_4146.is_nan() || (a_4146 >= 1.0)) {
            l_g_fb_5.set(i_4147, q_4145.get(0));;
            l_g_fb_5.set((i_4147 + 1), q_4145.get(1));;
            l_g_fb_5.set((i_4147 + 2), q_4145.get(2));;
        } else {
            if (a_4146 > 0.0) {
                { let t0 = i_4147; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_4145.get(0) - (l_g_fb_5.geti(i_4147) as f64)) * a_4146)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (i_4147 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_4145.get(1) - (l_g_fb_5.geti((i_4147 + 1)) as f64)) * a_4146)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (i_4147 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_4145.get(2) - (l_g_fb_5.geti((i_4147 + 2)) as f64)) * a_4146)); l_g_fb_5.set(t6, t8);  };
            }
        }
    }

    fn f_disc_620(&self, cx_4170: i64, cy_4171: i64, r_4172: i64, q_4173: &Arr<f64>, a_4174: f64) {
        let mut rr_4175: f64 = f64::NAN;
        let mut i_4176: i64 = 0;
        let mut j_4177: i64 = 0;
        let mut q_2_8927: Arr<f64> = <Arr<f64>>::u();
        rr_4175 = (((r_4172 * r_4172) as f64) + ((r_4172 as f64) * 0.6));
        q_2_8927 = self.f_C_1(&q_4173);;
        j_4177 = (-r_4172);;
        'l1: while (j_4177 <= r_4172) {
            i_4176 = (-r_4172);;
            'l2: while (i_4176 <= r_4172) {
                if ((((i_4176 * i_4176) + (j_4177 * j_4177)) as f64) <= rr_4175) {
                    self.f_px_616((cx_4170 + i_4176), (cy_4171 + j_4177), &q_2_8927, a_4174);
                }
                i_4176 = i_4176 + 1;
            }
            j_4177 = j_4177 + 1;
        }
    }

    fn f_station_1007(&self, k_7266: &R<S12>, S_7267: &R<S8>, Q_7268: &Arr<Arr<f64>>) {
        let mut w_7269: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7270: Arr<f64> = <Arr<f64>>::u();
        let mut w3_7271: Arr<f64> = <Arr<f64>>::u();
        let mut i_7272: i64 = 0;
        let mut s1_7273: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7274: Arr<f64> = <Arr<f64>>::u();
        let mut s3_7275: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7276: f64 = f64::NAN;
        let mut a_7277: Arr<f64> = <Arr<f64>>::u();
        let mut l_7278: f64 = f64::NAN;
        let mut i_2_10032: i64 = 0;
        let mut i_3_10033: i64 = 0;
        let mut i_4_10034: f64 = f64::NAN;
        let mut i_5_10035: i64 = 0;
        w_7269 = self.f_nq_979(&k_7266, &Arr::of(vec![176.0, 120.0, 100.0]));
        w2_7270 = self.f_nq_979(&k_7266, &Arr::of(vec![128.0, 84.0, 104.0]));
        w3_7271 = self.f_nq_979(&k_7266, &Arr::of(vec![232.0, 180.0, 136.0]));
        s1_7273 = k_7266.sg1_.get();
        s2_7274 = k_7266.sg2_.get();
        s3_7275 = k_7266.sg3_.get();
        sn_7276 = S_7267.d[35].get();
        l_7278 = m::max(S_7267.d[13].get(), (1.0 - k_7266.dw_.get()));
        i_7272 = 0;;
        'l1: while (i_7272 < 11) {
            self.f_R9_980_1((63 + i_7272), (42 + i_7272), 2, 1, &w2_7270);
            if (i_7272 < 6) {
                self.f_R9_980_1((69 + i_7272), (42 + i_7272), 1, 1, &w2_7270);
            }
            i_7272 = i_7272 + 1;
        }
        self.f_R9_980_1(61, 40, 16, 1, &(if (sn_7276 > 0.5) { k_7266.sc_.get() } else { w3_7271.clone() }));
        self.f_R9_980_1(61, 41, 15, 1, &w_7269);
        i_2_10032 = 62;;
        'l2: while (i_2_10032 < 76) {
            self.f_R9_980_1(i_2_10032, 41, 1, 1, &w2_7270);
            i_2_10032 = (i_2_10032 + 3);;
        }
        self.f_R9_980_1(76, 29, 2, 12, &w_7269);
        self.f_R9_980_1(77, 29, 1, 12, &w2_7270);
        i_3_10033 = 0;;
        'l3: while (i_3_10033 < 4) {
            self.f_R9_980_1((75 - i_3_10033), (32 - i_3_10033), 1, 1, &w2_7270);
            i_3_10033 = i_3_10033 + 1;
        }
        a_7277 = self.f_nq_979(&k_7266, &Arr::of(vec![92.0, 92.0, 132.0]));;
        self.f_disc_620(74, 30, 2, &a_7277, f64::NAN);
        i_4_10034 = (S_7267.d[3].get() * 0.6);;
        self.f_R9_980_1((74 + i64f(m::round((m::cos(i_4_10034) * 1.2)))), (30 + i64f(m::round((m::sin(i_4_10034) * 1.2)))), 1, 1, &self.f_nq_979(&k_7266, &Arr::of(vec![200.0, 200.0, 224.0])));
        self.f_R9_980_1(61, 26, 18, 1, &s1_7273);
        self.f_R9_980_1(60, 27, 20, 1, &s2_7274);
        self.f_R9_980_1(60, 28, 20, 1, &s3_7275);
        i_5_10035 = 61;;
        'l4: while (i_5_10035 < 79) {
            self.f_R9_980_1(i_5_10035, 27, 1, 1, &s3_7275);
            i_5_10035 = (i_5_10035 + 3);;
        }
        if (sn_7276 > 0.2) {
            self.f_R9_980_1(61, 25, 18, 1, &k_7266.sc_.get());
        }
        if (sn_7276 > 0.55) {
            self.f_R9_980_1(60, 26, 20, 1, &k_7266.sc_.get());
            self.f_R9_980_1(63, 24, 13, 1, &k_7266.sc_.get());
        }
        self.f_R9_980_1(79, 29, 1, 1, &w2_7270);
        self.f_R9_980_1(79, 30, 2, 3, &self.f_mix_615(&self.f_nq_979(&k_7266, &Arr::of(vec![232.0, 220.0, 192.0])), &Arr::of(vec![255.0, 240.0, 160.0]), l_7278));
        if (l_7278 > 0.05) {
            let _ = k_7266.G_.r().push(R::new(S13 { _0_: Cell::new(79.0), _1_: Cell::new(31.0), _2_: Cell::new(13.0), _3_: JC::new(Arr::of(vec![255.0, 176.0, 80.0])), _4_: Cell::new(((0.42 * l_7278) * (1.0 - (0.7 * k_7266.dw_.get())))) }));
        }
    }

    fn f_smoke_1011(&self, k_7327: &R<S12>, S_7328: &R<S8>, Q_7329: &Arr<Arr<f64>>) {
        let mut i_7330: i64 = 0;
        let mut v_7331: f64 = f64::NAN;
        let mut p_7332: f64 = f64::NAN;
        let mut x_7333: f64 = f64::NAN;
        let mut y_7334: f64 = f64::NAN;
        let mut q_7335: Arr<f64> = <Arr<f64>>::u();
        let mut a_7336: f64 = f64::NAN;
        let mut m_7337: f64 = f64::NAN;
        let mut h_7338: i64 = 0;
        v_7331 = S_7328.d[48].get();
        q_7335 = self.f_mix_615(&k_7327.wt_.get(), &Q_7329.get(2), 0.35);
        m_7337 = S_7328.d[32].get();
        if (v_7331 < 0.05) {
            return;
        }
        i_7330 = 0;;
        'l1: while (i_7330 < 26) {
            p_7332 = (((k_7327.t_.get() * (0.045 + (m_7337 * 0.05))) + ((i_7330 as f64) / 26.0)) % 1.0);;
            x_7333 = ((115.0 + (p_7332 * (3.0 + (m_7337 * 26.0)))) + ((m::sin(((p_7332 * 9.0) - (k_7327.t_.get() * 0.7))) * p_7332) * 2.0));;
            y_7334 = ((11.0 - (p_7332 * (13.0 - (m::min(1.0, m_7337) * 6.0)))) + ((m::sin(((p_7332 * 13.0) - k_7327.t_.get())) * p_7332) * m_7337));;
            a_7336 = (((v_7331 * 0.7) * m::min(1.0, (p_7332 * 9.0))) * (1.0 - p_7332));;
            h_7338 = (if (p_7332 < 0.25) { 1 } else { 2 });;
            self.f_dot9_981_1(x_7333, y_7334, &q_7335, a_7336);
            self.f_dot9_981_1((x_7333 + 1.0), y_7334, &q_7335, (a_7336 * 0.8));
            if (h_7338 > 1) {
                self.f_dot9_981_1((x_7333 + ((if ((i32i(i_7330) & i32i(1)) != 0) { 2 } else { (-1) }) as f64)), (y_7334 - 1.0), &q_7335, (a_7336 * 0.6));
                self.f_dot9_981_1(x_7333, (y_7334 + 1.0), &q_7335, (a_7336 * 0.5));
            }
            i_7330 = i_7330 + 1;
        }
    }

    fn f_rfL_1009_0(&self, y_7298: i64) -> i64 {
        return i64f(m::round((105.0 - (((y_7298 - 19) as f64) * 0.7))));
    }

    fn f_hsh_84_1(&self, n_796: f64) -> f64 {
        let mut n_2_7741: f64 = f64::NAN;
        n_2_7741 = (m::sin(((n_796 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7741 - (i64f(m::floor(n_2_7741)) as f64));
    }

    fn f_hut_1010(&self, k_7299: &R<S12>, S_7300: &R<S8>, Q_7301: &Arr<Arr<f64>>) {
        let mut a_7302: Arr<f64> = <Arr<f64>>::u();
        let mut b_7303: Arr<f64> = <Arr<f64>>::u();
        let mut d_7304: Arr<f64> = <Arr<f64>>::u();
        let mut x_7305: i64 = 0;
        let mut y_7306: i64 = 0;
        let mut i_7307: i64 = 0;
        let mut l_7308: i64 = 0;
        let mut r_7309: i64 = 0;
        let mut e_7310: f64 = f64::NAN;
        let mut s1_7311: Arr<f64> = <Arr<f64>>::u();
        let mut s2_7312: Arr<f64> = <Arr<f64>>::u();
        let mut s3_7313: Arr<f64> = <Arr<f64>>::u();
        let mut s4_7314: Arr<f64> = <Arr<f64>>::u();
        let mut tq_7315: Arr<f64> = <Arr<f64>>::u();
        let mut td_7316: Arr<f64> = <Arr<f64>>::u();
        let mut sc_7317: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7318: f64 = f64::NAN;
        let mut w_7319: f64 = f64::NAN;
        let mut g_7320: Arr<f64> = <Arr<f64>>::u();
        let mut g2_7321: Arr<f64> = <Arr<f64>>::u();
        let mut p_7323: f64 = f64::NAN;
        let mut u_7324: f64 = f64::NAN;
        let mut sl_7326: f64 = f64::NAN;
        let mut y_2_10051: i64 = 0;
        let mut y_3_10052: i64 = 0;
        let mut y_4_10053: f64 = f64::NAN;
        let mut x_3_10055: i64 = 0;
        let mut x_4_10056: i64 = 0;
        let mut e_3_10058: i64 = 0;
        let mut l_3_10060: i64 = 0;
        let mut r_3_10062: i64 = 0;
        let mut p_3_10064: f64 = f64::NAN;
        let mut u_3_10066: f64 = f64::NAN;
        let mut i_3_10068: i64 = 0;
        let mut i_4_10069: i64 = 0;
        a_7302 = self.f_nq_979(&k_7299, &Arr::of(vec![248.0, 236.0, 224.0]));
        b_7303 = self.f_nq_979(&k_7299, &Arr::of(vec![220.0, 204.0, 212.0]));
        d_7304 = self.f_nq_979(&k_7299, &Arr::of(vec![168.0, 152.0, 184.0]));
        s1_7311 = k_7299.sg1_.get();
        s2_7312 = k_7299.sg2_.get();
        s3_7313 = k_7299.sg3_.get();
        s4_7314 = k_7299.sg4_.get();
        tq_7315 = self.f_nq_979(&k_7299, &Arr::of(vec![36.0, 168.0, 176.0]));
        td_7316 = self.f_nq_979(&k_7299, &Arr::of(vec![24.0, 124.0, 148.0]));
        sc_7317 = k_7299.sc_.get();
        sn_7318 = S_7300.d[35].get();
        w_7319 = S_7300.d[13].get();
        sl_7326 = S_7300.d[9].get();
        self.f_R9_980_1(113, 13, 5, 8, &b_7303);
        self.f_R9_980_1(113, 13, 2, 8, &a_7302);
        self.f_R9_980_1(117, 14, 1, 7, &d_7304);
        self.f_R9_980_1(112, 12, 7, 1, &d_7304);
        self.f_R9_980_1(114, 16, 2, 1, &d_7304);
        self.f_R9_980_1(115, 18, 2, 1, &d_7304);
        if (sn_7318 > 0.4) {
            self.f_R9_980_1(112, 11, 7, 1, &sc_7317);
        }
        self.f_R9_980_1(101, 29, 21, 11, &a_7302);
        y_7306 = 30;;
        'l1: while (y_7306 < 40) {
            x_7305 = (101 + (((i32i(y_7306) >> (1 & 31)) % 2) * 2));;
            'l2: while (x_7305 < 122) {
                e_7310 = self.f_hsh_84_0(((x_7305 * 3) + y_7306));;
                self.f_R9_980_1(x_7305, y_7306, ((2 + (i32f((e_7310 * 3.0)) | i32i(0)))).min((122 - x_7305)), (if (e_7310 > 0.6) { 2 } else { 1 }), &(if (e_7310 > 0.35) { b_7303.clone() } else { d_7304.clone() }));
                x_7305 = (x_7305 + 5);;
            }
            y_7306 = (y_7306 + 2);;
        }
        self.f_R9_980_1(120, 29, 2, 11, &b_7303);
        self.f_R9_980_1(121, 31, 1, 9, &d_7304);
        self.f_R9_980_1(101, 39, 21, 1, &d_7304);
        y_2_10051 = 19;;
        'l3: while (y_2_10051 < 30) {
            l_7308 = self.f_rfL_1009_0(y_2_10051);;
            r_7309 = (119 + i64f(m::round((((y_2_10051 - 19) as f64) * 0.55))));;
            x_3_10055 = l_7308;;
            'l4: while (x_3_10055 <= r_7309) {
                e_3_10058 = ((x_3_10055 + (((i32i(y_2_10051) >> (1 & 31)) % 2) * 2)) % 4);;
                self.f_R9_980_1(x_3_10055, y_2_10051, 1, 1, &(if (y_2_10051 == 19) { s4_7314.clone() } else { (if (y_2_10051 == 29) { s3_7313.clone() } else { (if ((i32i(y_2_10051) & i32i(1)) != 0) { (if (e_3_10058 == 0) { s3_7313.clone() } else { s2_7312.clone() }) } else { (if (e_3_10058 == 1) { s4_7314.clone() } else { s1_7311.clone() }) }) }) }));
                x_3_10055 = x_3_10055 + 1;
            }
            y_2_10051 = y_2_10051 + 1;
        }
        self.f_R9_980_1(98, 30, 26, 1, &self.f_nq_979(&k_7299, &Arr::of(vec![108.0, 88.0, 120.0])));
        self.f_R9_980_1(108, 22, 5, 1, &s3_7313);
        self.f_R9_980_1(107, 23, 7, 1, &s4_7314);
        self.f_R9_980_1(108, 24, 5, 4, &a_7302);
        self.f_R9_980_1(109, 24, 3, 3, &self.f_mix_615(&self.f_nq_979(&k_7299, &Arr::of(vec![108.0, 164.0, 204.0])), &Arr::of(vec![255.0, 208.0, 112.0]), S_7300.d[14].get()));
        if (sn_7318 > 0.03) {
            y_3_10052 = 18;;
            'l5: while (y_3_10052 < 30) {
                l_3_10060 = self.f_rfL_1009_0(19.max(y_3_10052));;
                r_3_10062 = (119 + i64f(m::round((((19.max(y_3_10052) - 19) as f64) * 0.55))));;
                x_4_10056 = l_3_10060;;
                'l6: while (x_4_10056 <= r_3_10062) {
                    'c6: {
                        if ((((x_4_10056 > 106) && (x_4_10056 < 114)) && (y_3_10052 > 22)) && (y_3_10052 < 28)) {
                            break 'c6;
                        }
                        if (((x_4_10056 > 112) && (x_4_10056 < 118)) && (y_3_10052 < 20)) {
                            break 'c6;
                        }
                        p_7323 = ((((sn_7318 * 1.55) - (self.f_hsh_84_1((((x_4_10056 as f64) * 0.31) + 4.0)) * 0.12)) - (((y_3_10052 - 18) as f64) * 0.045)) - (if (sn_7318 < 0.7) { (self.f_n2_946_0(((x_4_10056 as f64) * 0.5), ((y_3_10052 as f64) * 0.5)) * 0.45) } else { 0.0 }));;
                        u_7324 = (if (x_4_10056 < (107 + (y_3_10052 % 3))) { sl_7326 } else { 0.0 });;
                        if (((u_7324 > 0.0) && (u_7324 < 1.0)) && (((y_3_10052 - 18) as f64) < (u_7324 * 13.0))) {
                            break 'c6;
                        }
                        if ((u_7324 >= 1.0) && (((y_3_10052 - 18) as f64) > (((u_7324 - 1.0) * 13.0) - (self.f_n2_946_1(((x_4_10056 as f64) * 0.7), 2) * 2.0)))) {
                            break 'c6;
                        }
                        if (p_7323 > 0.1) {
                            self.f_R9_980_1(x_4_10056, y_3_10052, 1, 1, &(if (((y_3_10052 > 27) || (x_4_10056 == r_3_10062)) || (p_7323 < 0.2)) { k_7299.sc2_.get() } else { sc_7317.clone() }));
                        }
                    }
                    x_4_10056 = x_4_10056 + 1;
                }
                y_3_10052 = y_3_10052 + 1;
            }
        }
        if (((S_7300.d[10].get() > 0.0) && (S_7300.d[10].get() < 4.0)) && (sn_7318 > 0.03)) {
            p_3_10064 = S_7300.d[10].get();;
            if ((p_3_10064 > 0.5) && (p_3_10064 < 1.5)) {
                y_4_10053 = (29.0 + (((p_3_10064 - 0.5) * (p_3_10064 - 0.5)) * 16.0));;
                i_7307 = 0;;
                'l7: while (i_7307 < 9) {
                    self.f_R9_980_1((98 + i_7307), i64f(m::round((y_4_10053 + (self.f_n2_946_1(((i_7307 as f64) * 0.6), 7) * 3.0)))), 1, (2 + (i_7307 % 3)), &sc_7317);
                    i_7307 = i_7307 + 1;
                }
            }
            if ((p_3_10064 > 1.1) && (p_3_10064 < 3.0)) {
                u_3_10066 = ((p_3_10064 - 1.1) / 1.9);;
                i_3_10068 = 0;;
                'l8: while (i_3_10068 < 26) {
                    self.f_dot9_981_1((102.0 + ((self.f_hsh_84_0(i_3_10068) - 0.5) * (9.0 + (u_3_10066 * 14.0)))), (40.0 - ((self.f_hsh_84_0((i_3_10068 * 3)) * 6.0) * m::sin((u_3_10066 * 3.141592653589793)))), &sc_7317, ((1.0 - u_3_10066) * 0.9));
                    i_3_10068 = i_3_10068 + 1;
                }
            }
        }
        self.f_R9_980_1(103, 32, 6, 8, &td_7316);
        self.f_R9_980_1(104, 33, 4, 7, &tq_7315);
        self.f_R9_980_1(105, 33, 1, 7, &td_7316);
        self.f_R9_980_1(107, 36, 1, 1, &self.f_nq_979(&k_7299, &Arr::of(vec![255.0, 232.0, 156.0])));
        self.f_R9_980_1(103, 31, 6, 1, &d_7304);
        self.f_R9_980_1(102, 40, 8, 1, &k_7299.st3_.get());
        self.f_R9_980_1(111, 31, 9, 7, &tq_7315);
        self.f_R9_980_1(112, 32, 7, 5, &td_7316);
        g_7320 = self.f_mix_615(&self.f_nq_979(&k_7299, &Arr::of(vec![108.0, 164.0, 204.0])), &Arr::of(vec![255.0, 200.0, 92.0]), m::min(1.0, w_7319));;
        g2_7321 = self.f_mix_615(&self.f_nq_979(&k_7299, &Arr::of(vec![184.0, 224.0, 240.0])), &Arr::of(vec![255.0, 240.0, 176.0]), m::min(1.0, w_7319));;
        self.f_R9_980_1(113, 32, 5, 5, &g_7320);
        self.f_R9_980_1(113, 32, 2, 2, &g2_7321);
        self.f_R9_980_1(115, 32, 1, 5, &td_7316);
        self.f_R9_980_1(113, 34, 5, 1, &td_7316);
        self.f_R9_980_1(112, 38, 7, 1, &(if (sn_7318 > 0.5) { sc_7317.clone() } else { self.f_nq_979(&k_7299, &Arr::of(vec![168.0, 92.0, 96.0])) }));
        if (sn_7318 < 0.5) {
            i_4_10069 = 0;;
            'l9: while (i_4_10069 < 7) {
                self.f_R9_980_1((112 + i_4_10069), 37, 1, 1, &self.f_nq_979(&k_7299, &(if ((i_4_10069 % 3) == 1) { Arr::of(vec![252.0, 92.0, 112.0]) } else { (if ((i_4_10069 % 3) != 0) { Arr::of(vec![60.0, 156.0, 96.0]) } else { Arr::of(vec![255.0, 152.0, 160.0]) }) })));
                i_4_10069 = i_4_10069 + 1;
            }
        }
    }

    fn f_R9_980_3(&self, x_6965: i64, y_6966: f64, w_6967: f64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: i64 = 0;
        let mut b_6971: f64 = f64::NAN;
        let mut c_6972: f64 = f64::NAN;
        let mut d_6973: f64 = f64::NAN;
        let mut i_6974: i64 = 0;
        let mut j_6975: f64 = f64::NAN;
        let mut n_6976: f64 = f64::NAN;
        a_6970 = 0.max(x_6965);
        b_6971 = m::min(128.0, ((x_6965 as f64) + w_6967));
        c_6972 = m::max(0.0, y_6966);
        d_6973 = m::min(64.0, (y_6966 + (h_6968 as f64)));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while ((i_6974 as f64) < b_6971) {
                n_6976 = (((j_6975 * 128.0) + (i_6974 as f64)) * 3.0);
                l_g_fb_5.setf(n_6976, q_6969.get(0));;
                l_g_fb_5.setf((n_6976 + 1.0), q_6969.get(1));;
                l_g_fb_5.setf((n_6976 + 2.0), q_6969.get(2));;
                i_6974 = i_6974 + 1;
            }
            j_6975 = j_6975 + 1.0;
        }
    }

    fn f_R9_980_4(&self, x_6965: i64, y_6966: f64, w_6967: i64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: i64 = 0;
        let mut b_6971: i64 = 0;
        let mut c_6972: f64 = f64::NAN;
        let mut d_6973: f64 = f64::NAN;
        let mut i_6974: i64 = 0;
        let mut j_6975: f64 = f64::NAN;
        let mut n_6976: f64 = f64::NAN;
        a_6970 = 0.max(x_6965);
        b_6971 = 128.min((x_6965 + w_6967));
        c_6972 = m::max(0.0, y_6966);
        d_6973 = m::min(64.0, (y_6966 + (h_6968 as f64)));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while (i_6974 < b_6971) {
                n_6976 = (((j_6975 * 128.0) + (i_6974 as f64)) * 3.0);
                l_g_fb_5.setf(n_6976, q_6969.get(0));;
                l_g_fb_5.setf((n_6976 + 1.0), q_6969.get(1));;
                l_g_fb_5.setf((n_6976 + 2.0), q_6969.get(2));;
                i_6974 = i_6974 + 1;
            }
            j_6975 = j_6975 + 1.0;
        }
    }

    fn f_pine_1008(&self, k_7279: &R<S12>, S_7280: &R<S8>) {
        let mut i_7281: i64 = 0;
        let mut j_7282: i64 = 0;
        let mut p_7283: [f64; 3] = <[f64; 3]>::u();
        let mut q_7284: [f64; 3] = <[f64; 3]>::u();
        let mut n_7285: i64 = 0;
        let mut x_7286: i64 = 0;
        let mut y_7287: f64 = f64::NAN;
        let mut a_7288: i64 = 0;
        let mut b_7289: i64 = 0;
        let mut t_7290: Arr<f64> = <Arr<f64>>::u();
        let mut t2_7291: Arr<f64> = <Arr<f64>>::u();
        let mut g_7292: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut m_7293: f64 = f64::NAN;
        let mut sn_7294: f64 = f64::NAN;
        let mut h_7295: f64 = f64::NAN;
        let mut o_7296: f64 = f64::NAN;
        let mut bo_7297: i64 = 0;
        let mut i_2_10036: i64 = 0;
        let mut p_3_10038: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut q_3_10040: [f64; 3] = <[f64; 3]>::u();
        let mut y_3_10042: f64 = f64::NAN;
        let mut x_3_10044: i64 = 0;
        t_7290 = self.f_nq_979(&k_7279, &Arr::of(vec![168.0, 108.0, 100.0]));
        t2_7291 = self.f_nq_979(&k_7279, &Arr::of(vec![116.0, 72.0, 92.0]));
        g_7292 = Arr::<Arr<f64>>::of(vec![self.f_nq_979(&k_7279, &Arr::of(vec![124.0, 208.0, 112.0])), self.f_nq_979(&k_7279, &Arr::of(vec![60.0, 160.0, 104.0])), self.f_nq_979(&k_7279, &Arr::of(vec![28.0, 108.0, 104.0]))]);
        m_7293 = S_7280.d[32].get();
        sn_7294 = S_7280.d[35].get();
        bo_7297 = (if (sn_7294 > 0.7) { 1 } else { 0 });
        i_7281 = 0;;
        'l1: while (i_7281 < (self.g_TRK_6578.len() - 1)) {
            p_7283 = self.g_TRK_6578.get(i_7281);;
            q_7284 = self.g_TRK_6578.get((i_7281 + 1));;
            y_7287 = p_7283[1];;
            'l2: while (y_7287 > q_7284[1]) {
                x_7286 = i64f(m::round((p_7283[0] + (((q_7284[0] - p_7283[0]) * (p_7283[1] - y_7287)) / (p_7283[1] - q_7284[1])))));;
                self.f_R9_980_3(x_7286, y_7287, p_7283[2], 1, &t_7290);
                if (p_7283[2] > 1.0) {
                    self.f_R9_980_2((((x_7286 as f64) + p_7283[2]) - 1.0), y_7287, 1, 1, &t2_7291);
                }
                y_7287 = y_7287 - 1.0;
            }
            i_7281 = i_7281 + 1;
        }
        self.f_R9_980_1(83, 40, 7, 1, &t2_7291);
        self.f_R9_980_1(84, 27, 3, 1, &t2_7291);
        self.f_R9_980_1(83, 26, 1, 1, &t2_7291);
        i_2_10036 = 2;;
        'l3: while (i_2_10036 >= 0) {
            p_3_10038 = self.g_PAD_6577.get(i_2_10036);;
            o_7296 = ((m::sin(((k_7279.t_.get() * (1.0 + (m_7293 * 1.4))) - ((i_2_10036 as f64) * 0.9))) * (0.35 + m_7293)) + (m_7293 * 0.7));;
            j_7282 = 0;;
            'l4: while (j_7282 < p_3_10038.len()) {
                q_3_10040 = p_3_10038.get(j_7282);;
                h_7295 = (((self.f_hsh_84_0(((i_2_10036 * 7) + (j_7282 * 3))) * 1.5) + 0.4) * o_7296);;
                a_7288 = i64f(m::round((q_3_10040[1] + (o_7296 * 0.5))));;
                b_7289 = i64f(m::round(((q_3_10040[2] + h_7295) + (o_7296 * 0.5))));;
                y_3_10042 = ((q_3_10040[0] + ((if (j_7282 > 1) { 0 } else { 0 }) as f64)) + ((bo_7297 * (if (i_2_10036 == 0) { 0 } else { 1 })) as f64));;
                x_3_10044 = a_7288;;
                'l5: while (x_3_10044 <= b_7289) {
                    n_7285 = (if (j_7282 == 0) { 0 } else { (if (j_7282 == (p_3_10038.len() - 1)) { 2 } else { (if ((((self.f_hsh_84_0((((x_3_10044 * 3) + (j_7282 * 17)) + (i_2_10036 * 5))) + (if ((b_7289 - x_3_10044) < 3) { 0.3 } else { 0.0 })) + (if (((x_3_10044 - a_7288) < 3) && (j_7282 < 3)) { (-0.3) } else { 0.0 })) + ((j_7282 as f64) * 0.22)) > 0.98) { 2 } else { (if ((self.f_hsh_84_0((((x_3_10044 * 5) + (j_7282 * 11)) + i_2_10036)) > (0.62 - ((j_7282 as f64) * 0.04))) && (j_7282 < 3)) { 0 } else { 1 }) }) }) });;
                    self.f_R9_980_4(x_3_10044, y_3_10042, 1, 1, &g_7292.get(n_7285));
                    if ((sn_7294 > 0.12) && (self.f_hsh_84_0((((x_3_10044 * 7) + (i_2_10036 * 3)) + j_7282)) < (sn_7294 * vg(&([1.5, 0.6, 0.3, 0.05, 0.0]), j_7282)))) {
                        self.f_R9_980_4(x_3_10044, (y_3_10042 - ((if ((j_7282 == 0) && (sn_7294 > 0.8)) { 1 } else { 0 }) as f64)), 1, (if ((j_7282 == 0) && (sn_7294 > 0.8)) { 2 } else { 1 }), &(if (j_7282 > 1) { k_7279.sc2_.get() } else { k_7279.sc_.get() }));
                    }
                    x_3_10044 = x_3_10044 + 1;
                }
                j_7282 = j_7282 + 1;
            }
            i_2_10036 = i_2_10036 - 1;
        }
    }

    fn f_dot9_981_3(&self, x_6977: f64, y_6978: i64, q_6979: &Arr<f64>, a_6980: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6980 = a_6980;
        let mut n_6981: i64 = 0;
        let mut x_2_9895: i64 = 0;
        let mut y_2_9896: i64 = 0;
        x_2_9895 = i64f(m::round(x_6977));;
        y_2_9896 = y_6978;;
        if ((((x_2_9895 < 0) || (x_2_9895 >= 128)) || (y_2_9896 < 0)) || (y_2_9896 >= 64)) {
            return;
        }
        n_6981 = (((y_2_9896 * 128) + x_2_9895) * 3);
        if a_6980.is_nan() {
            a_6980 = 1.0;;
        }
        { let t0 = n_6981; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_6979.get(0) - (l_g_fb_5.geti(n_6981) as f64)) * a_6980)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (n_6981 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_6979.get(1) - (l_g_fb_5.geti((n_6981 + 1)) as f64)) * a_6980)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (n_6981 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_6979.get(2) - (l_g_fb_5.geti((n_6981 + 2)) as f64)) * a_6980)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_eaves_1014(&self, k_7360: &R<S12>, S_7361: &R<S8>) {
        let mut v_7362: f64 = f64::NAN;
        let mut i_7363: i64 = 0;
        let mut p_7364: f64 = f64::NAN;
        let mut y_7365: i64 = 0;
        let mut x_7366: f64 = f64::NAN;
        let mut i_2_10084: i64 = 0;
        let mut p_3_10088: f64 = f64::NAN;
        v_7362 = S_7361.d[47].get();
        if (v_7362 < 0.04) {
            return;
        }
        i_7363 = 0;;
        'l1: while (i_7363 < 5) {
            'c1: {
                x_7366 = vg(&([98.0, 123.0, 60.0, 79.0, 109.0]), i_7363);;
                if ((i_7363 > 1) && (v_7362 < 0.5)) {
                    break 'c1;
                }
                y_7365 = (if ((i_7363 == 2) || (i_7363 == 3)) { 29 } else { 31 });;
                'l2: while (y_7365 < (if (i_7363 == 2) { 56 } else { 40 })) {
                    p_7364 = self.f_pn_945_1(((((y_7365 as f64) * 0.42) - (k_7360.t_.get() * 5.0)) + ((i_7363 * 9) as f64)), i_7363, 64);;
                    if (p_7364 > (0.5 - (v_7362 * 0.24))) {
                        self.f_dot9_981_3(x_7366, y_7365, &(if (p_7364 > 0.66) { k_7360.r1_.get() } else { k_7360.r2_.get() }), 0.9);
                        if ((v_7362 > 0.6) && (i_7363 < 2)) {
                            self.f_dot9_981_3((x_7366 + 1.0), y_7365, &k_7360.r2_.get(), 0.7);
                        }
                    }
                    y_7365 = y_7365 + 1;
                }
            }
            i_7363 = i_7363 + 1;
        }
        if (v_7362 > 0.3) {
            i_2_10084 = 0;;
            'l3: while (i_2_10084 < 2) {
                p_3_10088 = (((k_7360.t_.get() * 2.2) + ((i_2_10084 as f64) * 0.5)) % 1.0);;
                self.f_dot9_981_1(((((if (i_2_10084 != 0) { 123 } else { 98 }) - 1) as f64) - (p_3_10088 * 2.0)), (39.0 - (m::sin((p_3_10088 * 3.141592653589793)) * 2.0)), &k_7360.r1_.get(), (0.8 * v_7362));
                self.f_dot9_981_1(((((if (i_2_10084 != 0) { 123 } else { 98 }) + 1) as f64) + (p_3_10088 * 2.0)), (39.0 - (m::sin((p_3_10088 * 3.141592653589793)) * 2.0)), &k_7360.r1_.get(), (0.8 * v_7362));
                i_2_10084 = i_2_10084 + 1;
            }
        }
    }

    fn f_R9_980_5(&self, x_6965: f64, y_6966: i64, w_6967: i64, h_6968: i64, q_6969: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6970: f64 = f64::NAN;
        let mut b_6971: f64 = f64::NAN;
        let mut c_6972: i64 = 0;
        let mut d_6973: i64 = 0;
        let mut i_6974: f64 = f64::NAN;
        let mut j_6975: i64 = 0;
        let mut n_6976: f64 = f64::NAN;
        a_6970 = m::max(0.0, x_6965);
        b_6971 = m::min(128.0, (x_6965 + (w_6967 as f64)));
        c_6972 = 0.max(y_6966);
        d_6973 = 64.min((y_6966 + h_6968));
        j_6975 = c_6972;;
        'l1: while (j_6975 < d_6973) {
            i_6974 = a_6970;;
            'l2: while (i_6974 < b_6971) {
                n_6976 = ((((j_6975 * 128) as f64) + i_6974) * 3.0);
                l_g_fb_5.setf(n_6976, q_6969.get(0));;
                l_g_fb_5.setf((n_6976 + 1.0), q_6969.get(1));;
                l_g_fb_5.setf((n_6976 + 2.0), q_6969.get(2));;
                i_6974 = i_6974 + 1.0;
            }
            j_6975 = j_6975 + 1;
        }
    }

    fn f_icicles_1015(&self, k_7367: &R<S12>, S_7368: &R<S8>) {
        let mut i_7369: i64 = 0;
        let mut v_7370: f64 = f64::NAN;
        let mut l_7371: i64 = 0;
        let mut j_7372: i64 = 0;
        v_7370 = S_7368.d[45].get();
        if (v_7370 < 0.05) {
            return;
        }
        i_7369 = 0;;
        'l1: while (i_7369 < 14) {
            l_7371 = i64f(m::round((v_7370 * self.g_ICL_6588.get(i_7369))));;
            j_7372 = 0;;
            'l2: while (j_7372 < l_7371) {
                self.f_R9_980_5(self.g_ICX_6587.get(i_7369), ((if (i_7369 < 7) { 31 } else { (if (i_7369 < 11) { 29 } else { 42 }) }) + j_7372), 1, 1, &(if (j_7372 != 0) { k_7367.sc2_.get() } else { k_7367.wt_.get() }));
                j_7372 = j_7372 + 1;
            }
            i_7369 = i_7369 + 1;
        }
    }

    fn f_stones_1016(&self, k_7373: &R<S12>, S_7374: &R<S8>) {
        let mut i_7375: i64 = 0;
        let mut v_7376: f64 = f64::NAN;
        let mut x_7377: f64 = f64::NAN;
        let mut y_7378: f64 = f64::NAN;
        let mut s_7379: [f64; 2] = <[f64; 2]>::u();
        v_7376 = S_7374.d[11].get();
        if (v_7376 < 0.03) {
            return;
        }
        i_7375 = 0;;
        'l1: while (i_7375 < 74) {
            'c1: {
                if (self.f_hsh_84_0(((i_7375 * 3) + 9)) > v_7376) {
                    break 'c1;
                }
                if (i_7375 < 34) {
                    s_7379 = self.g_ST_6566.get((i_7375 % 12));;
                    x_7377 = (s_7379[0] + (self.f_hsh_84_0(((i_7375 * 7) + 2)) * 4.0));;
                    y_7378 = (s_7379[1] - 1.0);;
                } else {
                    if (i_7375 < 60) {
                        x_7377 = (75.0 + (self.f_hsh_84_0((i_7375 * 7)) * 48.0));;
                        y_7378 = (39.0 + (self.f_hsh_84_0((i_7375 * 11)) * 2.0));;
                    } else {
                        x_7377 = (61.0 + (self.f_hsh_84_0((i_7375 * 7)) * 13.0));;
                        y_7378 = 39.0;;
                    }
                }
                self.f_R9_980_1((i32f(x_7377) | i32i(0)), (i32f(y_7378) | i32i(0)), 2, 1, &k_7373.wt_.get());
                if ((i_7375 % 3) == 0) {
                    self.f_R9_980_1((i32f(x_7377) | i32i(0)), ((i32f(y_7378) | i32i(0)) + 1), 3, 1, &k_7373.sc2_.get());
                }
            }
            i_7375 = i_7375 + 1;
        }
    }

    fn f_rimmask_1027(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_LB_6618 = self.g_LB_6618.sl();
        let l_g_LM_6617 = self.g_LM_6617.sl();
        let mut i_7461: i64 = 0;
        let mut j_7462: i64 = 0;
        let mut n_7463: i64 = 0;
        n_7463 = (63 * 128);
        i_7461 = (12 * 128);; j_7462 = (i_7461 * 3);;
        'l1: while (i_7461 < n_7463) {
            l_g_LM_6617.seti(i_7461, (if (((m::abs(((l_g_fb_5.geti(j_7462) as f64) - l_g_LB_6618.get(j_7462))) + m::abs(((l_g_fb_5.geti((j_7462 + 1)) as f64) - l_g_LB_6618.get((j_7462 + 1))))) + m::abs(((l_g_fb_5.geti((j_7462 + 2)) as f64) - l_g_LB_6618.get((j_7462 + 2))))) > 34.0) { 1 } else { 0 }));;
            i_7461 = i_7461 + 1; j_7462 = (j_7462 + 3);;
        }
    }

    fn f_rimlight_1028(&self, q_7464: &Arr<f64>, r_7465: f64) {
        let l_g_LM_6617 = self.g_LM_6617.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7466: i64 = 0;
        let mut y_7467: i64 = 0;
        let mut i_7468: i64 = 0;
        let mut j_7469: i64 = 0;
        y_7467 = 13;;
        'l1: while (y_7467 < 62) {
            x_7466 = 50;;
            'l2: while (x_7466 < (128 - 1)) {
                'c2: {
                    i_7468 = ((y_7467 * 128) + x_7466);;
                    if ((!(l_g_LM_6617.geti(i_7468) != 0) || (l_g_LM_6617.geti((i_7468 - 1)) != 0)) || !(l_g_LM_6617.geti((i_7468 + 1)) != 0)) {
                        break 'c2;
                    }
                    j_7469 = (i_7468 * 3);;
                    { let t0 = j_7469; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7464.get(0) - (l_g_fb_5.geti(j_7469) as f64)) * r_7465)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7469 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7464.get(1) - (l_g_fb_5.geti((j_7469 + 1)) as f64)) * r_7465)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7469 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7464.get(2) - (l_g_fb_5.geti((j_7469 + 2)) as f64)) * r_7465)); l_g_fb_5.set(t6, t8);  };
                }
                x_7466 = x_7466 + 1;
            }
            y_7467 = y_7467 + 1;
        }
    }

    fn f_ashore_1036(&self, k_7516: &R<S12>, S_7517: &R<S8>, Q_7518: &Arr<Arr<f64>>, lf_7519: f64) {
        let mut v_7520: f64 = f64::NAN;
        self.f_ropeline_1003(&k_7516, &S_7517, &Q_7518);
        self.f_cablecar_1005(&k_7516, &S_7517);
        self.g_LB_6618.put(&S_7517.kc_.r(), f64::NAN);
        self.f_crag_1000(&k_7516, &S_7517, &Q_7518);
        self.f_spring_1012(&k_7516, &S_7517, &Q_7518);
        self.f_spouts_1013(&k_7516, &S_7517, &Q_7518);
        self.f_stair_1002(&k_7516, &S_7517, &Q_7518);
        self.f_station_1007(&k_7516, &S_7517, &Q_7518);
        self.f_smoke_1011(&k_7516, &S_7517, &Q_7518);
        self.f_hut_1010(&k_7516, &S_7517, &Q_7518);
        self.f_pine_1008(&k_7516, &S_7517);
        self.f_eaves_1014(&k_7516, &S_7517);
        self.f_icicles_1015(&k_7516, &S_7517);
        self.f_stones_1016(&k_7516, &S_7517);
        v_7520 = m::max(k_7516.sun_.get(), (k_7516.moon_.get() * 0.6));;
        if ((v_7520 > 0.03) || (lf_7519 > 0.03)) {
            self.f_rimmask_1027();
            if (v_7520 > 0.03) {
                self.f_rimlight_1028(&(if (k_7516.sun_.get() > 0.02) { self.f_C_1(&Arr::of(vec![255.0, 224.0, 140.0])) } else { self.f_C_1(&Arr::of(vec![200.0, 220.0, 255.0])) }), ((if (k_7516.sun_.get() > 0.02) { 0.72 } else { 0.42 }) * m::min(1.0, (v_7520 * 1.4))));
            }
            if (lf_7519 > 0.03) {
                self.f_rimlight_1028(&k_7516.gq_.get(), (0.85 * lf_7519));
            }
        }
    }

    fn f_surf_960(&self, k_6799: &R<S12>, S_6800: &R<S8>, Q_6801: &Arr<Arr<f64>>) {
        let mut i_6802: i64 = 0;
        let mut m_6803: f64 = f64::NAN;
        let mut p_6804: f64 = f64::NAN;
        let mut h_6805: f64 = f64::NAN;
        let mut w_6806: f64 = f64::NAN;
        let mut x_6807: i64 = 0;
        let mut y_6808: i64 = 0;
        let mut u_6809: f64 = f64::NAN;
        let mut v_6810: f64 = f64::NAN;
        let mut d_6811: f64 = f64::NAN;
        let mut a_6812: f64 = f64::NAN;
        let mut cx_6813: f64 = f64::NAN;
        let mut yb_6814: i64 = 0;
        let mut ro_6815: f64 = f64::NAN;
        let mut q_6816: Arr<f64> = <Arr<f64>>::u();
        let mut q2_6817: Arr<f64> = <Arr<f64>>::u();
        let mut n_6818: f64 = f64::NAN;
        let mut T_6819: f64 = f64::NAN;
        let mut big_6820: f64 = f64::NAN;
        let mut r3_6821: Arr<f64> = <Arr<f64>>::u();
        let mut m_2_9815: f64 = f64::NAN;
        ro_6815 = S_6800.d[31].get();
        q_6816 = Q_6801.get(11);
        q2_6817 = Q_6801.get(10);
        T_6819 = 7.4;
        r3_6821 = self.f_mix_615(&Q_6801.get(9), &Q_6801.get(10), 0.5);
        i_6802 = 0;;
        'l1: while (i_6802 < 2) {
            'c1: {
                p_6804 = (((k_6799.t_.get() + ((i_6802 as f64) * 3.9)) % T_6819) / T_6819);;
                big_6820 = (if (i_6802 != 0) { 0.72 } else { 1.0 });;
                m_6803 = m::sin((m::min(1.0, (p_6804 * 1.5)) * 3.141592653589793));;
                if ((p_6804 > 0.667) || (m_6803 < 0.03)) {
                    break 'c1;
                }
                m_2_9815 = m::pow(m_6803, 0.8);;
                h_6805 = ((((5.0 + (S_6800.d[32].get() * 6.0)) + (ro_6815 * 25.0)) * big_6820) * m_2_9815);;
                w_6806 = ((7.0 + (ro_6815 * 13.0)) * (0.6 + (p_6804 * 0.8)));;
                cx_6813 = (((if (i_6802 != 0) { 58 } else { 65 }) as f64) + (p_6804 * (3.0 + (ro_6815 * 14.0))));;
                yb_6814 = (if (i_6802 != 0) { 63 } else { 60 });;
                if (S_6800.d[12].get() > 0.5) {
                    break 'c1;
                }
                y_6808 = 12.max(i64f(m::floor((((yb_6814 as f64) - h_6805) - 2.0))));;
                'l2: while (y_6808 <= yb_6814) {
                    x_6807 = i64f(m::floor((cx_6813 - w_6806)));;
                    'l3: while ((x_6807 as f64) <= ((cx_6813 + w_6806) + h_6805)) {
                        'c3: {
                            if ((x_6807 < 0) || (x_6807 >= 128)) {
                                break 'c3;
                            }
                            v_6810 = (((yb_6814 - y_6808) as f64) / m::max(1.0, h_6805));;
                            u_6809 = ((((x_6807 as f64) - cx_6813) - ((v_6810 * h_6805) * 0.55)) / w_6806);;
                            n_6818 = ((self.f_n2_946_0(((((x_6807 as f64) * 0.26) + ((i_6802 * 11) as f64)) - (k_6799.t_.get() * 0.8)), (((y_6808 as f64) * 0.2) + (k_6799.t_.get() * 1.1))) * 0.72) + (self.f_n2_946_0((((x_6807 as f64) * 0.6) - k_6799.t_.get()), ((((y_6808 as f64) * 0.45) + (k_6799.t_.get() * 1.6)) + ((i_6802 * 5) as f64))) * 0.28));;
                            d_6811 = (((1.0 - (m::abs(u_6809) * (0.8 + (v_6810 * 0.7)))) - (v_6810 * 0.62)) + (((n_6818 - 0.5) * 1.5) * (0.35 + v_6810)));;
                            a_6812 = (self.f_clamp_2_0((d_6811 * 2.6), 0, 1) * (0.94 - (p_6804 * 0.35)));;
                            if (a_6812 > 0.05) {
                                self.f_dot9_981_0(x_6807, y_6808, &(if (n_6818 > 0.5) { q_6816.clone() } else { (if ((n_6818 > 0.3) || (v_6810 > 0.6)) { q2_6817.clone() } else { r3_6821.clone() }) }), a_6812);
                            }
                        }
                        x_6807 = x_6807 + 1;
                    }
                    y_6808 = y_6808 + 1;
                }
            }
            i_6802 = i_6802 + 1;
        }
    }

    fn f_lap_1034(&self, k_7500: &R<S12>, S_7501: &R<S8>, Q_7502: &Arr<Arr<f64>>) {
        let mut c_7503: Ta<f32> = <Ta<f32>>::u();
        let mut x_7504: i64 = 0;
        let mut i_7505: i64 = 0;
        let mut h_7506: Ta<f32> = <Ta<f32>>::u();
        let mut a_7507: f64 = f64::NAN;
        let mut b_7508: f64 = f64::NAN;
        let mut sx_7509: f64 = f64::NAN;
        let mut v_7510: f64 = f64::NAN;
        let mut x_2_10147: i64 = 0;
        c_7503 = self.g_CR_6508.get(7);
        h_7506 = self.g_SEA_6504.r().at(7).h_.r().get(0);
        sx_7509 = S_7501.sx_.r().get(7);
        v_7510 = self.f_clamp_2_0((((-(S_7501.d[41].get())) - 3.0) / 24.0), 0, 1);
        x_7504 = 0;;
        'l1: while (x_7504 < 128) {
            { let t0 = x_7504; let t1 = c_7503.get(t0); let t2 = (t1 + (((self.f_pn_945_0((((x_7504 as f64) - sx_7509) * 0.2), (k_7500.t_.get() * 0.25), 64) - 0.5) * 1.8) + (if (v_7510 > 0.0) { ((v_7510 * (self.f_n2_946_0((((x_7504 as f64) - sx_7509) * 0.12), (5.0 + (k_7500.t_.get() * 0.05))) - 0.5)) * 7.0) } else { 0.0 }))); c_7503.set(t0, t2);  };
            x_7504 = x_7504 + 1;
        }
        self.f_sealayer_958(&k_7500, &S_7501, &Q_7502, 7);
        if (v_7510 > 0.0) {
            i_7505 = 1;;
            'l2: while (i_7505 < 4) {
                S_7501.sx_.r().set(7, ((sx_7509 * (1.0 + ((i_7505 as f64) * 0.16))) + ((i_7505 * 71) as f64)));;
                x_2_10147 = 0;;
                'l3: while (x_2_10147 < 128) {
                    a_7507 = ((((i64f(m::floor(((x_2_10147 as f64) - S_7501.sx_.r().get(7)))) % 256) + 256) % 256) as f64);;
                    b_7508 = (((self.f_n2_946_1((((x_2_10147 as f64) - S_7501.sx_.r().get(7)) * 0.06), (i_7505 * 7)) - 0.5) * 5.0) + ((self.f_pn_945_0((((x_2_10147 as f64) - S_7501.sx_.r().get(7)) * 0.24), (((i_7505 * 3) as f64) + (k_7500.t_.get() * 0.2)), 64) - 0.5) * 1.4));;
                    { let t3 = x_2_10147; let t4 = m::max((c_7503.get(x_2_10147) + 2.5), (((((64.0 - ((v_7510 * (26.0 - ((i_7505 as f64) * 6.6))) * (0.5 + (0.5 * self.f_smooth01_150_4(x_2_10147, ((i_7505 * 9) - 20), (118 + (i_7505 * 6))))))) + 3.0) + ((1.0 - v_7510) * 9.0)) - (h_7506.getf(a_7507) * 7.0)) + b_7508)); c_7503.set(t3, t4); };
                    x_2_10147 = x_2_10147 + 1;
                }
                self.f_sealayer_958(&k_7500, &S_7501, &Q_7502, 7);
                i_7505 = i_7505 + 1;
            }
        }
        S_7501.sx_.r().set(7, sx_7509);;
    }

    fn f_drive_1020(&self, k_7408: &R<S12>, S_7409: &R<S8>, Q_7410: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut v_7411: f64 = f64::NAN;
        let mut x_7412: i64 = 0;
        let mut y_7413: i64 = 0;
        let mut j_7414: i64 = 0;
        let mut a_7415: f64 = f64::NAN;
        let mut b_7416: f64 = f64::NAN;
        let mut t_7417: f64 = f64::NAN;
        let mut q_7418: Arr<f64> = <Arr<f64>>::u();
        v_7411 = S_7409.w_.r().get(11);
        t_7417 = k_7408.t_.get();
        q_7418 = Q_7410.get(10);
        if (v_7411 < 0.05) {
            return;
        }
        y_7413 = 22;;
        'l1: while (y_7413 < 64) {
            x_7412 = 40;; j_7414 = (((y_7413 * 128) + 40) * 3);;
            'l2: while (x_7412 < 128) {
                'c2: {
                    b_7416 = ((self.f_n2_946_0(((((x_7412 as f64) - ((y_7413 as f64) * 0.7)) * 0.07) - (t_7417 * 1.5)), (((y_7413 as f64) * 0.2) + (t_7417 * 0.2))) * 0.65) + (self.f_n2_946_0(((((x_7412 - y_7413) as f64) * 0.2) - (t_7417 * 2.6)), (((y_7413 as f64) * 0.4) + 7.0)) * 0.35));;
                    a_7415 = ((((self.f_clamp_2_2(((b_7416 - 0.56) * 4.0), 0, 0.62) * v_7411) * self.f_clamp_2_0((((x_7412 - 40) as f64) / 16.0), 0, 1)) * self.f_clamp_2_0((((116 - x_7412) as f64) / 40.0), 0, 1)) * self.f_clamp_2_0((((y_7413 - 20) as f64) / 24.0), 0, 1));;
                    if (a_7415 < 0.03) {
                        break 'c2;
                    }
                    { let t0 = j_7414; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((q_7418.get(0) - (l_g_fb_5.geti(j_7414) as f64)) * a_7415)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7414 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((q_7418.get(1) - (l_g_fb_5.geti((j_7414 + 1)) as f64)) * a_7415)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7414 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((q_7418.get(2) - (l_g_fb_5.geti((j_7414 + 2)) as f64)) * a_7415)); l_g_fb_5.set(t6, t8);  };
                }
                x_7412 = x_7412 + 1; j_7414 = (j_7414 + 3);;
            }
            y_7413 = y_7413 + 1;
        }
    }

    fn f_pl_995_1(&self, a_7152: &Arr<[f64; 2]>, v_7153: f64) -> f64 {
        let mut i_7154: i64 = 0;
        i_7154 = 0;;
        'l1: while ((i_7154 < (a_7152.len() - 2)) && (v_7153 > a_7152.at((i_7154 + 1))[0])) {
            i_7154 = i_7154 + 1;
        }
        return (a_7152.at(i_7154)[1] + ((a_7152.at((i_7154 + 1))[1] - a_7152.at(i_7154)[1]) * self.f_clamp_2_0(((v_7153 - a_7152.at(i_7154)[0]) / (a_7152.at((i_7154 + 1))[0] - a_7152.at(i_7154)[0])), 0, 1)));
    }

    fn f_land9_1017(&self, X_7380: f64) -> [f64; 2] {
        let mut r_7381: f64 = f64::NAN;
        r_7381 = self.rng.next();
        if (((X_7380 > 98.0) && (X_7380 < 124.0)) && (r_7381 < 0.6)) {
            return [(if (X_7380 < 105.0) { (19.0 + ((105.0 - X_7380) / 0.7)) } else { (19.0 + (r_7381 * 12.0)) }), 1.0];
        }
        if (X_7380 > 74.0) {
            return (if (r_7381 < 0.7) { [(self.f_pl_995_1(&self.g_TPY_6563, X_7380) - 0.5), 1.0] } else { [(44.0 + (self.rng.next() * 16.0)), 1.0] });
        }
        if ((X_7380 > 60.0) && (r_7381 < 0.6)) {
            return [25.0, 1.0];
        }
        return [(36.0 + (self.rng.next() * 26.0)), 0.0];
    }

    fn f_pick9_1018(&self, S_7382: &R<S8>, q_7383: &R<S20>, warm_7384: i64) {
        let mut r_7385: f64 = f64::NAN;
        let mut z_7386: f64 = f64::NAN;
        let mut m_7387: i64 = 0;
        let mut L_7388: [f64; 2] = <[f64; 2]>::u();
        let mut X_7389: f64 = f64::NAN;
        r_7385 = self.rng.next();
        z_7386 = 0.0;
        q_7383.k_.set(-1.0);;
        m_7387 = 0;;
        'l1: while (m_7387 < 6) {
            z_7386 = (z_7386 + S_7382.I_.r().get(m_7387));;
            if (r_7385 < z_7386) {
                q_7383.k_.set((m_7387 as f64));;
                break 'l1;
            }
            m_7387 = m_7387 + 1;
        }
        q_7383.w_.set((self.rng.next() * 0.8));;
        if (q_7383.k_.get() < 0.0) {
            return;
        }
        q_7383.y_.set((if (warm_7384 != 0) { (self.rng.next() * 60.0) } else { (-2.0 - (self.rng.next() * 26.0)) }));;
        q_7383.s_.set(vgf(&self.g_SLN_6593, q_7383.k_.get()));;
        X_7389 = (self.rng.next() * 128.0);;
        L_7388 = self.f_land9_1017(X_7389);;
        q_7383.l_.set(L_7388[0]);;
        q_7383.g_.set(L_7388[1]);;
        q_7383.x_.set((X_7389 - (q_7383.s_.get() * (q_7383.l_.get() - q_7383.y_.get()))));;
        q_7383.b_.set(0.0);;
        q_7383.h_.set((self.rng.next() * 6.0));;
        q_7383.v_.set((vgf(&self.g_VEL_6594, q_7383.k_.get()) * (0.85 + (self.rng.next() * 0.3))));;
        if (q_7383.y_.get() > q_7383.l_.get()) {
            q_7383.y_.set((q_7383.l_.get() - 1.0));;
        }
    }

    fn f_fall_1019(&self, k_7390: &R<S12>, S_7391: &R<S8>, fresh_7392: bool) {
        let mut i_7393: i64 = 0;
        let mut j_7394: i64 = 0;
        let mut q_7395: R<S20> = <R<S20>>::u();
        let mut n_7396: i64 = 0;
        let mut A_7397: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut I_7398: Ta<f64> = <Ta<f64>>::u();
        let mut to_7399: f64 = f64::NAN;
        let mut L_7400: i64 = 0;
        let mut x_7401: f64 = f64::NAN;
        let mut y_7402: f64 = f64::NAN;
        let mut c1_7403: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7404: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7405: Arr<f64> = <Arr<f64>>::u();
        let mut f_7406: f64 = f64::NAN;
        let mut sum_7407: f64 = f64::NAN;
        let mut i_2_10094: i64 = 0;
        let mut i_3_10095: i64 = 0;
        let mut i_4_10096: i64 = 0;
        let mut i_5_10097: i64 = 0;
        let mut q_3_10100: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10101: i64 = 0;
        let mut y_2_10103: i64 = 0;
        let mut j_3_10106: i64 = 0;
        n_7396 = 160;
        A_7397 = S_7391.dp_.get();
        I_7398 = S_7391.I_.get();
        c1_7403 = k_7390.r1_.get();
        c2_7404 = k_7390.r2_.get();
        cs_7405 = k_7390.wt_.get();
        sum_7407 = 0.0;
        i_7393 = 0;;
        'l1: while (i_7393 < 6) {
            to_7399 = (if ((self.g_KIND_6592.getf(S_7391.d[0].get()) == (i_7393 as f64)) && (S_7391.d[1].get() > 2.8)) { self.g_RATE_6591.getf(S_7391.d[0].get()) } else { 0.0 });;
            I_7398.set(i_7393, (if (to_7399 > I_7398.get(i_7393)) { m::min(to_7399, (I_7398.get(i_7393) + (k_7390.dt_.get() * (0.012 + (I_7398.get(i_7393) * 0.45))))) } else { m::max(to_7399, (I_7398.get(i_7393) - (k_7390.dt_.get() * (0.02 + (I_7398.get(i_7393) * 0.4))))) }));;
            sum_7407 = (sum_7407 + I_7398.get(i_7393));;
            i_7393 = i_7393 + 1;
        }
        if fresh_7392 {
            i_2_10094 = 0;;
            'l2: while (i_2_10094 < 6) {
                I_7398.set(i_2_10094, (if (self.g_KIND_6592.getf(S_7391.d[0].get()) == (i_2_10094 as f64)) { self.g_RATE_6591.getf(S_7391.d[0].get()) } else { 0.0 }));;
                i_2_10094 = i_2_10094 + 1;
            }
            i_3_10095 = 0;;
            'l3: while (i_3_10095 < n_7396) {
                let _ = A_7397.push(R::new(S20 { k_: Cell::new(-1.0), w_: Cell::new(0.01), f_: Cell::new((if ((i_3_10095 % 3) != 0) { 1.0 } else { 0.7 })), x_: Cell::new(0.5), y_: Cell::new(0.5), s_: Cell::new(0.1), l_: Cell::new(0.5), g_: Cell::new(0.0), b_: Cell::new(0.0), h_: Cell::new(0.5), v_: Cell::new(0.5), vy_: Cell::new(0.5) }));
                self.f_pick9_1018(&S_7391, &A_7397.get(i_3_10095), 1);
                i_3_10095 = i_3_10095 + 1;
            }
        }
        if ((sum_7407 < 0.003) && !tr(S_7391.d[30].get())) {
            return;
        }
        S_7391.d[30].set((false as i64 as f64));;
        i_4_10096 = 0;;
        'l4: while (i_4_10096 < n_7396) {
            'c4: {
                q_7395 = A_7397.get(i_4_10096);;
                if (q_7395.k_.get() < 0.0) {
                    {  let t0 = q_7395.w_.get(); let t1 = (t0 - k_7390.dt_.get()); q_7395.w_.set(t1);  };
                    if ((q_7395.w_.get() < 0.0) && (sum_7407 > 0.004)) {
                        self.f_pick9_1018(&S_7391, &q_7395, 0);
                    }
                    break 'c4;
                }
                S_7391.d[30].set((true as i64 as f64));;
                if tr(q_7395.b_.get()) {
                    {  let t2 = q_7395.vy_.get(); let t3 = (t2 + (95.0 * k_7390.dt_.get())); q_7395.vy_.set(t3);  };
                    {  let t4 = q_7395.y_.get(); let t5 = (t4 + (q_7395.vy_.get() * k_7390.dt_.get())); q_7395.y_.set(t5);  };
                    {  let t6 = q_7395.x_.get(); let t7 = (t6 + (q_7395.s_.get() * k_7390.dt_.get())); q_7395.x_.set(t7);  };
                    if (q_7395.y_.get() > q_7395.l_.get()) {
                        q_7395.y_.set(q_7395.l_.get());;
                        {  let t8 = q_7395.b_.get(); let n_ = t8 + 1.0; q_7395.b_.set(n_);  };
                        q_7395.vy_.set(-14.0);;
                        if (q_7395.b_.get() > 5.0) {
                            q_7395.k_.set(-1.0);;
                            break 'c4;
                        }
                    }
                    self.f_dot9_981_1(q_7395.x_.get(), (q_7395.y_.get() - 1.0), &cs_7405, f64::NAN);
                    self.f_dot9_981_1((q_7395.x_.get() + 1.0), (q_7395.y_.get() - 1.0), &cs_7405, f64::NAN);
                    self.f_dot9_981_1(q_7395.x_.get(), q_7395.y_.get(), &cs_7405, f64::NAN);
                    self.f_dot9_981_1((q_7395.x_.get() + 1.0), q_7395.y_.get(), &c2_7404, f64::NAN);
                    break 'c4;
                }
                {  let t9 = q_7395.y_.get(); let t10 = (t9 + (q_7395.v_.get() * k_7390.dt_.get())); q_7395.y_.set(t10);  };
                {  let t11 = q_7395.x_.get(); let t12 = (t11 + ((q_7395.v_.get() * q_7395.s_.get()) * k_7390.dt_.get())); q_7395.x_.set(t12);  };
                if (q_7395.y_.get() >= q_7395.l_.get()) {
                    if ((q_7395.k_.get() == 2.0) && tr(q_7395.g_.get())) {
                        q_7395.b_.set(1.0);;
                        q_7395.vy_.set((-16.0 - (self.rng.next() * 12.0)));;
                        q_7395.s_.set(((self.rng.next() * 14.0) - 6.0));;
                        if (q_7395.l_.get() < 32.0) {
                            q_7395.l_.set(39.5);;
                            q_7395.s_.set((if (q_7395.x_.get() < 113.0) { (-6.0 - (self.rng.next() * 7.0)) } else { 5.0 }));;
                        } else {
                            if (((q_7395.x_.get() > 66.0) && (q_7395.x_.get() < 100.0)) && (q_7395.l_.get() < 43.0)) {
                                {  let t13 = q_7395.l_.get(); let t14 = (t13 + (6.0 + (self.rng.next() * 12.0))); q_7395.l_.set(t14);  };
                                q_7395.s_.set((-4.0 - (self.rng.next() * 5.0)));;
                            }
                        }
                        break 'c4;
                    }
                    if (((q_7395.k_.get() != 4.0) && tr(q_7395.g_.get())) && (S_7391.sp_.r().len() < 40)) {
                        let _ = S_7391.sp_.r().push(Arr::<f64>::of(vec![q_7395.x_.get(), q_7395.l_.get(), 0.01]));
                    }
                    self.f_pick9_1018(&S_7391, &q_7395, 0);
                    break 'c4;
                }
                x_7401 = q_7395.x_.get();;
                y_7402 = q_7395.y_.get();;
                if (q_7395.k_.get() == 4.0) {
                    x_2_10101 = i64f(m::round((x_7401 + (m::sin(((k_7390.t_.get() * 0.9) + q_7395.h_.get())) * 1.8))));;
                    y_2_10103 = i64f(m::round(y_7402));;
                    self.f_dot9_981_0(x_2_10101, y_2_10103, &cs_7405, f64::NAN);
                    if (q_7395.f_.get() == 1.0) {
                        self.f_dot9_981_0((x_2_10101 + 1), y_2_10103, &cs_7405, f64::NAN);
                        self.f_dot9_981_0(x_2_10101, (y_2_10103 + 1), &cs_7405, f64::NAN);
                        self.f_dot9_981_0((x_2_10101 + 1), (y_2_10103 + 1), &c2_7404, f64::NAN);
                    }
                    break 'c4;
                }
                if (q_7395.k_.get() == 2.0) {
                    self.f_dot9_981_1(x_7401, y_7402, &cs_7405, f64::NAN);
                    self.f_dot9_981_1((x_7401 + 1.0), y_7402, &cs_7405, f64::NAN);
                    self.f_dot9_981_1(x_7401, (y_7402 + 1.0), &cs_7405, f64::NAN);
                    self.f_dot9_981_1((x_7401 + 1.0), (y_7402 + 1.0), &c2_7404, f64::NAN);
                    break 'c4;
                }
                if (q_7395.k_.get() == 3.0) {
                    if ((i32i(i_4_10096) & i32i(1)) != 0) {
                        self.f_dot9_981_1(x_7401, y_7402, &cs_7405, f64::NAN);
                        self.f_dot9_981_1((x_7401 + 1.0), y_7402, &cs_7405, f64::NAN);
                        self.f_dot9_981_1(x_7401, (y_7402 + 1.0), &c2_7404, f64::NAN);
                    } else {
                        j_7394 = 0;;
                        'l5: while (j_7394 < 3) {
                            self.f_dot9_981_1((x_7401 - ((j_7394 as f64) * q_7395.s_.get())), (y_7402 - (j_7394 as f64)), &c2_7404, (0.9 - ((j_7394 as f64) * 0.2)));
                            j_7394 = j_7394 + 1;
                        }
                    }
                    break 'c4;
                }
                L_7400 = ((if (q_7395.k_.get() == 1.0) { 9 } else { (if (q_7395.k_.get() == 5.0) { 6 } else { 4 }) }) - (if (q_7395.f_.get() < 1.0) { 2 } else { 0 }));;
                j_3_10106 = 0;;
                'l6: while (j_3_10106 < L_7400) {
                    self.f_dot9_981_1((x_7401 - ((j_3_10106 as f64) * q_7395.s_.get())), (y_7402 - (j_3_10106 as f64)), &(if ((j_3_10106 < 2) && (q_7395.f_.get() == 1.0)) { c1_7403.clone() } else { c2_7404.clone() }), ((if (q_7395.f_.get() < 1.0) { 0.5 } else { 0.85 }) * (1.0 - (((j_3_10106 as f64) / (L_7400 as f64)) * 0.6))));
                    j_3_10106 = j_3_10106 + 1;
                }
            }
            i_4_10096 = i_4_10096 + 1;
        }
        i_5_10097 = (S_7391.sp_.r().len() - 1);;
        'l7: while (i_5_10097 >= 0) {
            'c7: {
                q_3_10100 = S_7391.sp_.r().get(i_5_10097);;
                {  let t15 = q_3_10100.get(2); let t16 = (t15 + (k_7390.dt_.get() * 3.6)); q_3_10100.set(2, t16);  };
                f_7406 = q_3_10100.get(2);;
                if (f_7406 > 1.0) {
                    let _ = S_7391.sp_.r().splice((i_5_10097 as f64), 1.0, vec![]);
                    break 'c7;
                }
                self.f_dot9_981_1(((q_3_10100.get(0) - 1.0) - (f_7406 * 2.0)), ((q_3_10100.get(1) - 1.0) - f_7406), &c1_7403, (0.75 * (1.0 - f_7406)));
                self.f_dot9_981_1(((q_3_10100.get(0) + 1.0) + (f_7406 * 2.0)), ((q_3_10100.get(1) - 1.0) - f_7406), &c1_7403, (0.75 * (1.0 - f_7406)));
            }
            i_5_10097 = i_5_10097 - 1;
        }
    }

    fn f_anon_1042(&self, c_7535: &R<S9>, o_7536: &R<S0>) {
        let mut k_7537: R<S12> = <R<S12>>::u();
        let mut S_7538: R<S8> = <R<S8>>::u();
        let mut on_7539: f64 = f64::NAN;
        let mut fresh_7540: bool = false;
        let mut i_7541: i64 = 0;
        let mut w_7542: Ta<f64> = <Ta<f64>>::u();
        let mut Q_7543: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lf_7544: f64 = f64::NAN;
        let mut v_7545: f64 = f64::NAN;
        let mut v_2_10153: R<S13> = <R<S13>>::u();
        k_7537 = self.f_wk_88(&c_7535, &o_7536);
        S_7538 = c_7535.st_.r().soc9_.get();
        on_7539 = (if (o_7536.page_.get().some() && !((self.g_IX_6465.dg(o_7536.page_.get())).is_nan())) { self.g_IX_6465.dg(o_7536.page_.get()) } else { ((if k_7537.storm_.get() { 11 } else { (if k_7537.snow_.get() { 9 } else { (if k_7537.rain_.get() { 5 } else { (if k_7537.cloudy_.get() { 3 } else { (if (o_7536.wind_.get() >= 20.0) { 2 } else { 0 }) }) }) }) }) as f64) });
        fresh_7540 = !S_7538.clone().some();
        self.f_place_950();
        self.f_skies9_965();
        self.f_sea9_953();
        if fresh_7540 {
            S_7538 = { let t0 = c_7535.st_.get(); let t1 = self.f_fields_1037(on_7539); t0.soc9_.set(t1.clone()); t1 };;
            S_7538.d[2].set(k_7537.el_.get());;
            { let t5 = S_7538.w_.get(); let t6 = on_7539; let t7 = { let t2 = S_7538.v_.get(); let t3 = on_7539; let t4 = 1; t2.setif(t3, t4); t4 }; t5.setif(t6, t7); };
        }
        if !same(S_7538.d[0].get(), on_7539) {
            S_7538.d[0].set(on_7539);;
            S_7538.d[1].set(0.0);;
        }
        {  let t8 = S_7538.d[1].get(); let t9 = (t8 + k_7537.dt_.get()); S_7538.d[1].set(t9);  };
        {  let t10 = S_7538.d[29].get(); let n_ = t10 + 1.0; S_7538.d[29].set(n_);  };
        self.f_clock_1023(&k_7537, &S_7538, on_7539, fresh_7540);
        w_7542 = S_7538.w_.get();;
        Q_7543 = self.f_tints_977(&k_7537, &w_7542);;
        self.f_palette9_1024(&k_7537, &S_7538, &Q_7543);
        lf_7544 = self.f_flash_1025(&k_7537, &S_7538, on_7539);;
        self.f_ride_1006(&k_7537, &S_7538, on_7539, fresh_7540);
        k_7537.RI_.set(S_7538.RI_.get());;
        if (fresh_7540 || ((i32f(S_7538.d[29].get()) & i32i(1)) != 0)) {
            self.f_skyscape_1035(&k_7537, &S_7538, &Q_7543, on_7539, lf_7544);
            S_7538.RI_.set(k_7537.RI_.get());;
            S_7538.kb_.r().put(&self.g_fb_5, f64::NAN);
        }
        if (fresh_7540 || !((i32f(S_7538.d[29].get()) & i32i(1)) != 0)) {
            self.f_seascape_1032(&k_7537, &S_7538, &Q_7543);
        }
        if (fresh_7540 || ((i32f(S_7538.d[29].get()) & i32i(1)) != 0)) {
            self.f_nearsea_1033(&k_7537, &S_7538, &Q_7543);
        } else {
            self.g_fb_5.put(&S_7538.kc_.r(), f64::NAN);
            self.f_searamps_957(&k_7537, &S_7538, &Q_7543, 7);
            self.f_crests_955(&k_7537, &S_7538, 5);
        }
        self.f_ashore_1036(&k_7537, &S_7538, &Q_7543, lf_7544);
        v_7545 = (S_7538.d[13].get() * (1.0 - (k_7537.dw_.get() * 0.75)));;
        if (v_7545 > 0.03) {
            let _ = k_7537.G_.r().push(R::new(S13 { _0_: Cell::new(115.0), _1_: Cell::new(34.0), _2_: Cell::new(13.0), _3_: JC::new(Arr::of(vec![255.0, 176.0, 80.0])), _4_: Cell::new((0.42 * v_7545)) }));
        }
        self.f_surf_960(&k_7537, &S_7538, &Q_7543);
        self.f_lap_1034(&k_7537, &S_7538, &Q_7543);
        self.f_drive_1020(&k_7537, &S_7538, &Q_7543);
        if (S_7538.d[12].get() > 0.02) {
            let _ = k_7537.G_.r().push(R::new(S13 { _0_: Cell::new(115.0), _1_: Cell::new(34.0), _2_: Cell::new(12.0), _3_: JC::new(Arr::of(vec![255.0, 192.0, 96.0])), _4_: Cell::new(((0.5 * S_7538.d[12].get()) * (1.0 - (0.4 * k_7537.dw_.get())))) }));
        }
        i_7541 = 0;;
        'l1: while (i_7541 < k_7537.G_.r().len()) {
            v_2_10153 = k_7537.G_.r().get(i_7541);;
            if (v_2_10153._4_.get() > 0.02) {
                self.f_halo_621_1(v_2_10153._0_.get(), v_2_10153._1_.get(), v_2_10153._2_.get(), &v_2_10153._3_.get(), v_2_10153._4_.get());
            }
            i_7541 = i_7541 + 1;
        }
        self.f_fall_1019(&k_7537, &S_7538, fresh_7540);
    }

    fn f___frame_1045(&self, op_7547: f64, t_7548: f64, dt_7549: f64, tod_7550: Sym, wx_7551: Sym, wind_7552: f64, page_7553: Sym, haze_7554: f64, lights_7555: bool, k_7556: f64, tt_7557: f64, p_7558: f64) {
        let mut o_7559: R<S0> = <R<S0>>::u();
        let mut a_7560: R<S1> = <R<S1>>::u();
        let mut q_7561: R<S2> = <R<S2>>::u();
        let mut q_2_10154: R<S2> = <R<S2>>::u();
        let mut q_4_10156: R<S2> = <R<S2>>::u();
        let mut a_2_10157: R<S1> = <R<S1>>::u();
        let mut a_3_10158: R<S1> = <R<S1>>::u();
        let mut a_4_10159: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_305.get() != 0) {
            self.f___late_1044();
        }
        if (op_7547 == 9.0) {
            self.f_anon_611();
            self.call1(self.g_FRESH9_84);
            self.g___c_311.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), soc9_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7559 = R::new(S0 { tod_: Cell::new(tod_7550), wx_: Cell::new(wx_7551), wind_: Cell::new(wind_7552), haze_: Cell::new(haze_7554), lights_: Cell::new(lights_7555), future_: Cell::new(wx_7551), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7553) });
        self.g___c_311.t_.set(t_7548);;
        self.g___c_311.dt_.set(dt_7549);;
        if (op_7547 == 1.0) {
            q_7561 = self.f_evCtx_154(&o_7559, &self.g___c_311);;
            a_7560 = R::new(S1 { d_: JC::new(self.g___evd_315.getf(k_7556)), t0_: Cell::new(t_7548), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7557), skip_: Cell::new(false), b_: JC::new(<Arr<[f64; 3]>>::u()) });;
            self.g___c_311.st_.r().ev_.r().act_.set(a_7560.clone());;
            if (a_7560.d_.r().start_.get()).some() {
                self.call2((a_7560.d_.r().start_.get()), &a_7560.clone(), &q_7561.clone(), &self.g___c_311.clone());
            }
            self.g___skip_313.set(a_7560.skip_.get());;
            self.g___dur_314.set(a_7560.dur_.get());;
            if a_7560.skip_.get() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7547 == 2.0) {
            a_2_10157 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_2_10157.clone().some() {
                a_2_10157.tt_.set(tt_7557);;
                a_2_10157.p_.set(p_7558);;
                if (a_2_10157.d_.r().draw_.get()).some() {
                    q_2_10154 = self.f_evCtx_154(&o_7559, &self.g___c_311);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call3((a_2_10157.d_.r().draw_.get()), &a_2_10157.clone(), &q_2_10154.clone(), &self.g___c_311.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7547 == 3.0) {
            a_3_10158 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_3_10158.clone().some() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_10158.d_.r().end_.get()).some() {
                    q_4_10156 = self.f_evCtx_154(&o_7559, &self.g___c_311);;
                    self.call4((a_3_10158.d_.r().end_.get()), &a_3_10158.clone(), &q_4_10156.clone(), &self.g___c_311.clone());
                }
            }
            return;
        }
        a_4_10159 = self.g___c_311.st_.r().ev_.r().act_.get();;
        if a_4_10159.clone().some() {
            a_4_10159.tt_.set(tt_7557);;
            a_4_10159.p_.set(p_7558);;
        }
        self.g_WFLOOR_301.set(1);;
        self.f_noClip_19();
        self.f_anon_1042(&self.g___c_311, &o_7559);
        self.f_noClip_19();
    }

    fn f_anon_944(&self) -> Ta<f32> {
        let mut a_6632: Ta<f32> = <Ta<f32>>::u();
        let mut i_6633: i64 = 0;
        a_6632 = Ta::<f32>::new(4096.0);
        i_6633 = 0;;
        'l1: while (i_6633 < 4096) {
            { let t0 = i_6633; let t1 = self.f_hsh_84_1((((i_6633 as f64) * 2.73) + 41.0)); a_6632.set(t0, t1); };
            i_6633 = i_6633 + 1;
        }
        return a_6632.clone();
    }

    fn f_anon_943(&self) {
        self.g_NV_6475.set(self.f_anon_944());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            943 => { self.f_anon_943(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_1026(&self) {
        let _ = self.g_LM_6617.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_LB_6618.fill(0.0, f64::NAN, f64::NAN);
    }

    fn call1(&self, f_: u16) {
        match f_ {
            1026 => { self.f_anon_1026(); },
            _ => undef_fn(f_),
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135_0(&self, a_1311: i64, b_1312: i64) -> f64 {
        return ((a_1311 as f64) + (self.f_rU_134() * ((b_1312 - a_1311) as f64)));
    }

    fn f_rR_135_1(&self, a_1311: f64, b_1312: f64) -> f64 {
        return (a_1311 + (self.f_rU_134() * (b_1312 - a_1311)));
    }

    fn f_anon_1039(&self, e_7525: &R<S1>) {
        let mut i_7526: i64 = 0;
        e_7525.b_.set(Arr::<[f64; 3]>::of(vec![]));;
        i_7526 = 0;
        'l1: while (i_7526 < 6) {
            let _ = e_7525.b_.get().push([((((i_7526 - 2).abs() * 5) as f64) + self.f_rR_135_0((-1), 1)), ((((i_7526 - 2) as f64) * 1.6) + self.f_rR_135_1((-0.5), 0.5)), self.f_rR_135_0(0, 6)]);
            i_7526 = i_7526 + 1;
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1039 => { self.f_anon_1039(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_371: i64, y_372: i64, c_373: &Arr<f64>, a_374: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_375: i64 = 0;
        let mut x_2_7600: i64 = 0;
        let mut y_2_7601: i64 = 0;
        let mut c_2_7602: Arr<f64> = <Arr<f64>>::u();
        x_2_7600 = x_371;;
        y_2_7601 = y_372;;
        if (((((x_2_7600 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7600 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7601 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7601 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7602 = self.f_C_1(&c_373);;
        i_375 = (((y_2_7601 * 128) + x_2_7600) * 3);
        if (a_374.is_nan() || (a_374 >= 1.0)) {
            l_g_fb_5.set(i_375, c_2_7602.get(0));;
            l_g_fb_5.set((i_375 + 1), c_2_7602.get(1));;
            l_g_fb_5.set((i_375 + 2), c_2_7602.get(2));;
        } else {
            if (a_374 > 0.0) {
                l_g_fb_5.seti(i_375, (i32f((((l_g_fb_5.geti(i_375) as f64) + ((c_2_7602.get(0) - (l_g_fb_5.geti(i_375) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 1), (i32f((((l_g_fb_5.geti((i_375 + 1)) as f64) + ((c_2_7602.get(1) - (l_g_fb_5.geti((i_375 + 1)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 2), (i32f((((l_g_fb_5.geti((i_375 + 2)) as f64) + ((c_2_7602.get(2) - (l_g_fb_5.geti((i_375 + 2)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1320: i64, y_1321: i64, col_1322: &Arr<f64>, a_1323: f64) {
        let l_g_ZONE_131 = self.g_ZONE_131.sl();
        let mut a_1323 = a_1323;
        let mut x_2_7997: i64 = 0;
        let mut y_2_7998: i64 = 0;
        x_2_7997 = x_1320;;
        y_2_7998 = y_1321;;
        if ((((x_2_7997 < 0) || (y_2_7998 < 0)) || (x_2_7997 >= 128)) || (y_2_7998 >= 64)) {
            return;
        }
        if (l_g_ZONE_131.geti(((y_2_7998 * 128) + x_2_7997)) != 0) {
            a_1323 = ((if a_1323.is_nan() { 1.0 } else { a_1323 }) * 0.5);;
        }
        self.f_px_20(x_2_7997, y_2_7998, &col_1322, a_1323);
    }

    fn f_er_142(&self, x_1324: i64, y_1325: i64, w_1326: i64, h_1327: i64, col_1328: &Arr<f64>, a_1329: f64) {
        let mut j_1330: i64 = 0;
        let mut i_1331: i64 = 0;
        j_1330 = 0;
        'l1: while (j_1330 < h_1327) {
            i_1331 = 0;
            'l2: while (i_1331 < w_1326) {
                self.f_ep_141((x_1324 + i_1331), (y_1325 + j_1330), &col_1328, a_1329);
                i_1331 = i_1331 + 1;
            }
            j_1330 = j_1330 + 1;
        }
    }

    fn f_anon_1040(&self, e_7527: &R<S1>, q_7528: &R<S2>) {
        e_7527.b_.get().for_each(|b0_: [f64; 3], b1_: i64| { let mut b_7529: [f64; 3] = b0_;         let mut x_7530: i64 = 0;
        let mut y_7531: i64 = 0;
        let mut s_7532: f64 = f64::NAN;
        let mut c_7533: Arr<f64> = <Arr<f64>>::u();
        let mut d_7534: i64 = 0;
        x_7530 = i64f(m::round(((-10.0 + (e_7527.p_.get() * 170.0)) - b_7529[0])));
        y_7531 = i64f(m::round(((25.0 + b_7529[1]) - (e_7527.p_.get() * 5.0))));
        s_7532 = m::sin(((e_7527.tt_.get() * 5.0) + b_7529[2]));
        c_7533 = (if q_7528.night_.get() { Arr::of(vec![196.0, 208.0, 248.0]) } else { (if q_7528.dusk_.get() { Arr::of(vec![92.0, 68.0, 112.0]) } else { Arr::of(vec![76.0, 92.0, 144.0]) }) });
        d_7534 = (if (s_7532 > 0.3) { (-1) } else { (if (s_7532 < (-0.3)) { 1 } else { 0 }) });
        self.f_er_142((x_7530 - 1), y_7531, 3, 1, &c_7533, f64::NAN);
        self.f_er_142((x_7530 - 2), (y_7531 + d_7534), 2, 1, &c_7533, f64::NAN);
        self.f_ep_141((x_7530 + 2), y_7531, &c_7533, 0.8);
 });
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1040 => { self.f_anon_1040(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
