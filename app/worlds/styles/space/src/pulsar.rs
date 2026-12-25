// Converted from the JS world "pulsar" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("pulsar.bin");
static BLOBS: [&[u8]; 3] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 700.0, 5.0).night().ok(|q| q.clear),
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
    d_: JC<R<S8>>,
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
    ev_: JC<R<S4>>,
    wk_: JC<R<S5>>,
    sp_puls_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_puls_: Ld::ld(r) } } }
pub struct S4 {
    act_: JC<R<S1>>,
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
    /// sc since el clk cn live od md wo ft fn ph xf yaw flood fill p0 frz
    d: [Cell<f64>; 18],
    x: Extra<f64>,
    star_: JC<Arr<R<S12>>>,
    nz_: JC<Ta<f32>>,
    oc_: JC<Arr<Ta<f32>>>,
    gn_: JC<Ta<f32>>,
    cu_: JC<Arr<R<S20>>>,
    bm_: JC<Ta<f32>>,
    bg_: JC<Ta<u8>>,
    fc_: JC<Ta<u8>>,
    gy_: JC<Ta<f32>>,
    sh0_: JC<Ta<f32>>,
    nb_: JC<Ta<f32>>,
    sy_: JC<Ta<i16>>,
    mp_: JC<Ta<u8>>,
    so_: JC<Ta<f32>>,
    gp_: JC<Ta<f32>>,
    isl_: JC<Arr<[f64; 2]>>,
    zn_: JC<Ta<f32>>,
    sh_: JC<Arr<[f64; 5]>>,
    v_: JC<Ta<f64>>,
    vg_: JC<Ta<f64>>,
    pr_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    wg_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    sk_: JC<Ta<f32>>,
    lv_: JC<Arr<Arr<f64>>>,
    al_: JC<Ta<f32>>,
    cc_: JC<Arr<Arr<f64>>>,
    tc_: JC<Arr<Arr<f64>>>,
    mc_: JC<Arr<Arr<f64>>>,
    gc_: JC<R<S13>>,
    rc_: JC<R<S14>>,
    fc2_: JC<R<S15>>,
    wc_: JC<R<S16>>,
    rn_: JC<Arr<f64>>,
    cx_: JC<Arr<f64>>,
    pt_: JC<Arr<R<S21>>>,
    rg_: JC<Arr<R<S22>>>,
    cl_: JC<Arr<Arr<f64>>>,
    R_: JC<Ta<f64>>,
    lv2_: JC<Ta<f64>>,
    bd_: JC<Ta<f64>>,
    li_: JC<Ta<f64>>,
    cap_: JC<Ta<f64>>,
    up_: JC<Ta<u8>>,
    sl_: JC<Ta<u8>>,
    FR_: JC<Ta<f64>>,
    drp_: JC<Arr<f64>>,
    h1_: JC<Ta<f64>>,
    h2_: JC<Ta<f64>>,
    ht_: JC<Ta<f64>>,
    L_: JC<R<S11>>,
    sp_: JC<Arr<Arr<f64>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), star_: Ld::ld(r), nz_: Ld::ld(r), oc_: Ld::ld(r), gn_: Ld::ld(r), cu_: Ld::ld(r), bm_: Ld::ld(r), bg_: Ld::ld(r), fc_: Ld::ld(r), gy_: Ld::ld(r), sh0_: Ld::ld(r), nb_: Ld::ld(r), sy_: Ld::ld(r), mp_: Ld::ld(r), so_: Ld::ld(r), gp_: Ld::ld(r), isl_: Ld::ld(r), zn_: Ld::ld(r), sh_: Ld::ld(r), v_: Ld::ld(r), vg_: Ld::ld(r), pr_: Ld::ld(r), w_: Ld::ld(r), wg_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), sk_: Ld::ld(r), lv_: Ld::ld(r), al_: Ld::ld(r), cc_: Ld::ld(r), tc_: Ld::ld(r), mc_: Ld::ld(r), gc_: Ld::ld(r), rc_: Ld::ld(r), fc2_: Ld::ld(r), wc_: Ld::ld(r), rn_: Ld::ld(r), cx_: Ld::ld(r), pt_: Ld::ld(r), rg_: Ld::ld(r), cl_: Ld::ld(r), R_: Ld::ld(r), lv2_: Ld::ld(r), bd_: Ld::ld(r), li_: Ld::ld(r), cap_: Ld::ld(r), up_: Ld::ld(r), sl_: Ld::ld(r), FR_: Ld::ld(r), drp_: Ld::ld(r), h1_: Ld::ld(r), h2_: Ld::ld(r), ht_: Ld::ld(r), L_: Ld::ld(r), sp_: Ld::ld(r) } } }
static K_S6: [Sym; 18] = [Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(141), Sym(145), Sym(165), Sym(138)];
#[inline] fn K_S6_(k: Sym) -> Option<usize> { match k.0 { 151 => Some(0), 152 => Some(1), 153 => Some(2), 154 => Some(3), 155 => Some(4), 156 => Some(5), 157 => Some(6), 158 => Some(7), 159 => Some(8), 160 => Some(9), 161 => Some(10), 162 => Some(11), 163 => Some(12), 164 => Some(13), 141 => Some(14), 145 => Some(15), 165 => Some(16), 138 => Some(17), _ => None } }
impl S6 {
    fn dg(&self, k: Sym) -> f64 { match K_S6_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S6_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S25>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S8 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S9 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S10 {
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
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S11 {
    m_: Cell<f64>,
    a_: JC<Arr<f64>>,
    sc_: JC<Arr<f64>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { m_: Ld::ld(r), a_: Ld::ld(r), sc_: Ld::ld(r) } } }
pub struct S12 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S13 {
    gl_: JC<Arr<f64>>,
    gd_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    dp_: JC<Arr<f64>>,
    snow_: Cell<f64>,
    slu_: Cell<f64>,
    hail_: Cell<f64>,
    sh_: Cell<f64>,
    s0_: Cell<f64>,
    bc_: JC<Arr<f64>>,
    bs_: Cell<f64>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { gl_: Ld::ld(r), gd_: Ld::ld(r), lt_: Ld::ld(r), dp_: Ld::ld(r), snow_: Ld::ld(r), slu_: Ld::ld(r), hail_: Ld::ld(r), sh_: Ld::ld(r), s0_: Ld::ld(r), bc_: Ld::ld(r), bs_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), w1_: Ld::ld(r), w2_: Ld::ld(r) } } }
pub struct S14 {
    m_: Cell<f64>,
    a_: JC<Arr<f64>>,
    fr_: Cell<f64>,
    fc_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    sl_: Cell<f64>,
    ln_: Cell<f64>,
    hc_: JC<Arr<f64>>,
    hz_: Cell<f64>,
    hl_: Cell<f64>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
    wi_: Cell<f64>,
    wc_: JC<Arr<f64>>,
    bub_: Cell<f64>,
    shw_: Cell<f64>,
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { m_: Ld::ld(r), a_: Ld::ld(r), fr_: Ld::ld(r), fc_: Ld::ld(r), wt_: Ld::ld(r), sl_: Ld::ld(r), ln_: Ld::ld(r), hc_: Ld::ld(r), hz_: Ld::ld(r), hl_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r), wi_: Ld::ld(r), wc_: Ld::ld(r), bub_: Ld::ld(r), shw_: Ld::ld(r), w1_: Ld::ld(r), w2_: Ld::ld(r) } } }
pub struct S15 {
    rn_: JC<Arr<f64>>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { rn_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r) } } }
pub struct S16 {
    t_: Cell<f64>,
    off_: Cell<f64>,
    amp_: Cell<f64>,
    wv_: Cell<f64>,
    w_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    rf_: Cell<f64>,
    bc_: JC<Arr<f64>>,
    bs_: Cell<f64>,
    ice_: Cell<f64>,
    slu_: Cell<f64>,
    i1_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { t_: Ld::ld(r), off_: Ld::ld(r), amp_: Ld::ld(r), wv_: Ld::ld(r), w_: Ld::ld(r), lt_: Ld::ld(r), rf_: Ld::ld(r), bc_: Ld::ld(r), bs_: Ld::ld(r), ice_: Ld::ld(r), slu_: Ld::ld(r), i1_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r) } } }
pub struct S17 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S18 {
    /// day dusk night
    d: [JC<R<S17>>; 3],
    x: Extra<R<S17>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S17> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S17>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S21 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<f64>,
    vy_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r), vy_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S22 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S23 {
    w_: Cell<f64>,
    s_: JC<Arr<[f64; 4]>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { w_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S24 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(136), Sym(166), Sym(167), Sym(137), Sym(168), Sym(133), Sym(169), Sym(140), Sym(170), Sym(135), Sym(171), Sym(134)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 166 => Some(1), 167 => Some(2), 137 => Some(3), 168 => Some(4), 133 => Some(5), 169 => Some(6), 140 => Some(7), 170 => Some(8), 135 => Some(9), 171 => Some(10), 134 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S9>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S18>,
    g_SKY_KEYS_85: Arr<R<S19>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S8>>,
    g_IX_6138: R<S24>,
    g_PAL_6139: Arr<Arr<Arr<[f64; 3]>>>,
    g_OV_6140: Arr<f64>,
    g_SV_6141: Arr<f64>,
    g_STV_6142: Arr<f64>,
    g_NP_6143: Arr<f64>,
    g_PV_6144: Arr<f64>,
    g_AIR_6145: Arr<Arr<f64>>,
    g_FXP_6149: Arr<[f64; 2]>,
    g_TCOL_6150: Arr<Arr<[f64; 3]>>,
    g_CU_6151: Arr<R<S23>>,
    g_RD_6153: Arr<[f64; 8]>,
    g_RCOL_6158: Arr<Arr<Arr<f64>>>,
    g_PA_6159: [f64; 8],
    g_PW_6160: [f64; 8],
    g_PE_6161: [f64; 8],
    g_PG_6162: [f64; 8],
    g_FARR_6163: Arr<[f64; 4]>,
    g_SPIRE_6164: Arr<[f64; 3]>,
    g_TB_6177: Ta<f64>,
    g_EZ_6178: [f64; 8],
    g_CLUMP_6184: Arr<Sym>,
    g_ZERO_6191: Arr<f64>,
    g_CY_6195: [f64; 3],
    g_CS_6196: [f64; 3],
    g_DRP_6212: [f64; 7],
}
impl Core for W {
    const ID: &'static str = "pulsar";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_IX_6138: Ld::ld(r), g_PAL_6139: Ld::ld(r), g_OV_6140: Ld::ld(r), g_SV_6141: Ld::ld(r), g_STV_6142: Ld::ld(r), g_NP_6143: Ld::ld(r), g_PV_6144: Ld::ld(r), g_AIR_6145: Ld::ld(r), g_FXP_6149: Ld::ld(r), g_TCOL_6150: Ld::ld(r), g_CU_6151: Ld::ld(r), g_RD_6153: Ld::ld(r), g_RCOL_6158: Ld::ld(r), g_PA_6159: Ld::ld(r), g_PW_6160: Ld::ld(r), g_PE_6161: Ld::ld(r), g_PG_6162: Ld::ld(r), g_FARR_6163: Ld::ld(r), g_SPIRE_6164: Ld::ld(r), g_TB_6177: Ld::ld(r), g_EZ_6178: Ld::ld(r), g_CLUMP_6184: Ld::ld(r), g_ZERO_6191: Ld::ld(r), g_CY_6195: Ld::ld(r), g_CS_6196: Ld::ld(r), g_DRP_6212: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_968(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S7>) -> R<S2> {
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

    fn f_clamp_2_0(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_lin9_6(&self, v_329: f64) -> f64 {
        let mut v_329 = v_329;
        v_329 = (v_329 / 255.0);;
        return (if (v_329 <= 0.04045) { (v_329 / 12.92) } else { m::pow(((v_329 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_335: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_335 >= 0.0) && (v_335 <= 255.0)) && (v_335 == (i64f(m::floor(v_335)) as f64))) { l_g_LIN9_17.getf(v_335) } else { self.f_lin9_6(v_335) });
    }

    fn f_toLab_11(&self, c_339: &Arr<f64>) -> [f64; 3] {
        let mut r_340: f64 = f64::NAN;
        let mut g_341: f64 = f64::NAN;
        let mut b_342: f64 = f64::NAN;
        let mut l_343: f64 = f64::NAN;
        let mut m_344: f64 = f64::NAN;
        let mut s_345: f64 = f64::NAN;
        let mut c_2_7008: Arr<f64> = <Arr<f64>>::u();
        c_2_7008 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7008.get(0));
        g_341 = self.f_lin_9(c_2_7008.get(1));
        b_342 = self.f_lin_9(c_2_7008.get(2));
        l_343 = m::cbrt((((0.4122214708 * r_340) + (0.5363325363 * g_341)) + (0.0514459929 * b_342)));
        m_344 = m::cbrt((((0.2119034982 * r_340) + (0.6806995451 * g_341)) + (0.1073969566 * b_342)));
        s_345 = m::cbrt((((0.0883024619 * r_340) + (0.2817188376 * g_341)) + (0.6299787005 * b_342)));
        return [(((0.2104542553 * l_343) + (0.793617785 * m_344)) - (0.0040720468 * s_345)), (((1.9779984951 * l_343) - (2.428592205 * m_344)) + (0.4505937099 * s_345)), (((0.0259040371 * l_343) + (0.7827717662 * m_344)) - (0.808675766 * s_345))];
    }

    fn f_labOf_13(&self, h_350: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_350);
    }

    fn f_dlin_10(&self, v_336: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_337: i64 = 0;
        let mut i_338: i64 = 0;
        a_337 = 0;
        i_338 = 128;;
        'l1: while (i_338 >= 1) {
            if (v_336 >= l_g_DLI9_18.get(((a_337 + i_338) - 1))) {
                a_337 = (a_337 + i_338);;
            }
            i_338 = (i32i(i_338) >> (1 & 31));;
        }
        return a_337;
    }

    fn f_fromLab_12(&self, L_346: [f64; 3]) -> Arr<f64> {
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut l_2_7009: f64 = f64::NAN;
        let mut m_2_7010: f64 = f64::NAN;
        let mut s_2_7011: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7009 = ((l_347 * l_347) * l_347);;
        m_2_7010 = ((m_348 * m_348) * m_348);;
        s_2_7011 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7009) - (3.3077115913 * m_2_7010)) + (0.2309699292 * s_2_7011))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7009) + (2.6097574011 * m_2_7010)) - (0.3413193965 * s_2_7011))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7009) - (0.7034186147 * m_2_7010)) + (1.707614701 * s_2_7011))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_717: i64 = 0;
        let mut t_718: f64 = f64::NAN;
        k_716 = self.g_SKY_KEYS_85.clone();
        if (el_715 <= k_716.at(0).e_.get()) {
            return k_716.at(0).c_.get();
        }
        if (el_715 >= k_716.at((k_716.len() - 1)).e_.get()) {
            return k_716.at((k_716.len() - 1)).c_.get();
        }
        i_717 = 1;;
        'l1: while (i_717 < k_716.len()) {
            if (el_715 <= k_716.at(i_717).e_.get()) {
                t_718 = ((el_715 - k_716.at((i_717 - 1)).e_.get()) / (k_716.at(i_717).e_.get() - k_716.at((i_717 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_719: f64 = b0_;         return self.f_mixLab_14(&k_716.at((i_717 - 1)).c_.r().getf(n_719), &k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S10> {
        let mut s_815: R<S5> = <R<S5>>::u();
        let mut T_816: R<S17> = <R<S17>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t2 = self.g_TOD_84.dg(o_814.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t3 = c_813.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(134));
        if (s_815.el_.get().is_nan()) {
            s_815.el_.set(T_816.el_.get());;
            s_815.bx_.set(T_816.bx_.get());;
            s_815.by_.set(T_816.by_.get());;
        }
        kk_820 = (1.0 - m::exp(((-dt_817) * 1.3)));
        {  let t4 = s_815.el_.get(); let t5 = (t4 + ((T_816.el_.get() - s_815.el_.get()) * kk_820)); s_815.el_.set(t5);  };
        {  let t6 = s_815.bx_.get(); let t7 = (t6 + ((T_816.bx_.get() - s_815.bx_.get()) * kk_820)); s_815.bx_.set(t7);  };
        {  let t8 = s_815.by_.get(); let t9 = (t8 + ((T_816.by_.get() - s_815.by_.get()) * kk_820)); s_815.by_.set(t9);  };
        {  let t10 = s_815.wind_.get(); let t11 = (t10 + ((o_814.wind_.get() - s_815.wind_.get()) * (1.0 - m::exp(((-dt_817) * 0.8))))); s_815.wind_.set(t11);  };
        wf_821 = (s_815.wind_.get() / 40.0);
        {  let t12 = s_815.dr_.get(); let t13 = (t12 + (dt_817 * (0.9 + (s_815.wind_.get() * 0.35)))); s_815.dr_.set(t13);  };
        {  let t14 = s_815.sw_.get(); let t15 = (t14 + (dt_817 * (0.7 + (wf_821 * 3.0)))); s_815.sw_.set(t15);  };
        if (storm_819 && (self.rng.next() < (dt_817 * 0.45))) {
            s_815.fl_.set(1.0);;
            s_815.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_815.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_815.fl_.set(m::max(0.0, (s_815.fl_.get() - (dt_817 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(133)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S10 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S12>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S12>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S12 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7154: f64 = f64::NAN;
        n_2_7154 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7154 - (i64f(m::floor(n_2_7154)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7154: f64 = f64::NAN;
        n_2_7154 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7154 - (i64f(m::floor(n_2_7154)) as f64));
    }

    fn f_tile_617(&self, seed_4098: i64, sx_4099: i64, sy_4100: i64) -> Ta<f32> {
        let mut m_4101: Ta<f32> = <Ta<f32>>::u();
        let mut x_4102: i64 = 0;
        let mut y_4103: i64 = 0;
        let mut o_4104: i64 = 0;
        let mut lo_4105: f64 = f64::NAN;
        let mut hi_4106: f64 = f64::NAN;
        let mut i_4107: i64 = 0;
        let mut v_4108: f64 = f64::NAN;
        let mut am_4109: f64 = f64::NAN;
        let mut fx_4110: i64 = 0;
        let mut fy_4111: i64 = 0;
        let mut u_4112: f64 = f64::NAN;
        let mut w_4113: f64 = f64::NAN;
        let mut xi_4114: i64 = 0;
        let mut yi_4115: i64 = 0;
        let mut xf_4116: f64 = f64::NAN;
        let mut yf_4117: f64 = f64::NAN;
        let mut x2_4118: f64 = f64::NAN;
        let mut y2_4119: f64 = f64::NAN;
        let mut a_4120: f64 = f64::NAN;
        let mut b_4121: f64 = f64::NAN;
        let mut c_4122: f64 = f64::NAN;
        let mut d_4123: f64 = f64::NAN;
        let mut xf_2_8348: f64 = f64::NAN;
        let mut yf_2_8350: f64 = f64::NAN;
        m_4101 = Ta::<f32>::new(((256 * 64) as f64));
        lo_4105 = 9.0;
        hi_4106 = -9.0;
        y_4103 = 0;;
        'l1: while (y_4103 < 64) {
            x_4102 = 0;;
            'l2: while (x_4102 < 256) {
                v_4108 = 0.0;
                am_4109 = 0.58;
                fx_4110 = sx_4099;
                fy_4111 = sy_4100;
                o_4104 = 0;;
                'l3: while (o_4104 < 3) {
                    u_4112 = (((x_4102 as f64) / 256.0) * (fx_4110 as f64));
                    w_4113 = (((y_4103 as f64) / 64.0) * (fy_4111 as f64));
                    xi_4114 = i64f(m::floor(u_4112));
                    yi_4115 = i64f(m::floor(w_4113));
                    xf_4116 = (u_4112 - (xi_4114 as f64));
                    yf_4117 = (w_4113 - (yi_4115 as f64));
                    x2_4118 = (((xi_4114 + 1) as f64) % (fx_4110 as f64));
                    y2_4119 = (((yi_4115 + 1) as f64) % (fy_4111 as f64));
                    xf_2_8348 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8350 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8348)) + ((c_4122 - a_4120) * yf_2_8350)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8348) * yf_2_8350))));;
                    am_4109 = (am_4109 * 0.5);;
                    fx_4110 = (fx_4110 * 2);;
                    fy_4111 = (fy_4111 * 2);;
                    o_4104 = o_4104 + 1;
                }
                m_4101.set(((y_4103 * 256) + x_4102), v_4108);;
                if (v_4108 < lo_4105) {
                    lo_4105 = v_4108;;
                }
                if (v_4108 > hi_4106) {
                    hi_4106 = v_4108;;
                }
                x_4102 = x_4102 + 1;
            }
            y_4103 = y_4103 + 1;
        }
        i_4107 = 0;;
        'l4: while (i_4107 < m_4101.len()) {
            m_4101.set(i_4107, ((m_4101.get(i_4107) - lo_4105) / (hi_4106 - lo_4105)));;
            i_4107 = i_4107 + 1;
        }
        return m_4101.clone();
    }

    fn f_mkCu_906(&self, q_6226: &R<S23>, n_6227: &Ta<f32>, seed_6228: i64) -> R<S20> {
        let mut h_6229: i64 = 0;
        let mut m_6230: Ta<u8> = <Ta<u8>>::u();
        let mut x_6231: f64 = f64::NAN;
        let mut y_6232: f64 = f64::NAN;
        let mut i_6233: i64 = 0;
        let mut s_6234: [f64; 4] = <[f64; 4]>::u();
        let mut u_6235: f64 = f64::NAN;
        let mut v_6236: f64 = f64::NAN;
        let mut e_6237: f64 = f64::NAN;
        h_6229 = 13;
        m_6230 = Ta::<u8>::new((q_6226.w_.get() * (h_6229 as f64)));
        i_6233 = 0;;
        'l1: while (i_6233 < q_6226.s_.r().len()) {
            s_6234 = q_6226.s_.r().get(i_6233);;
            x_6231 = s_6234[0];;
            'l2: while (x_6231 <= s_6234[1]) {
                y_6232 = ((s_6234[2] + ((if (same(x_6231, s_6234[0]) || same(x_6231, s_6234[1])) { 1 } else { 0 }) as f64)) + ((if (self.f_hsh_84_1(((x_6231 * 0.41) + (seed_6228 as f64))) > 0.7) { 1 } else { 0 }) as f64));;
                'l3: while (y_6232 <= s_6234[3]) {
                    if (x_6231 < q_6226.w_.get()) {
                        u_6235 = (y_6232 - s_6234[2]);;
                        v_6236 = (n_6227.get((((i32f(((y_6232 * 5.0) + (seed_6228 as f64))) & i32i(63)) * 256) + (i32f(((x_6231 * 4.0) + ((seed_6228 * 9) as f64))) & i32i(255)))) * 3.0);;
                        e_6237 = (s_6234[1] - x_6231);;
                        m_6230.setif(((y_6232 * q_6226.w_.get()) + x_6231), (if (y_6232 >= ((s_6234[3] - 1.0) + ((if (v_6236 > 1.6) { 1 } else { 0 }) as f64))) { 3 } else { (if ((u_6235 + (e_6237 * 0.25)) < (2.6 + v_6236)) { 1 } else { (if ((u_6235 + (e_6237 * 0.5)) > (6.5 + v_6236)) { 3 } else { 2 }) }) }));;
                    }
                    y_6232 = y_6232 + 1.0;
                }
                x_6231 = x_6231 + 1.0;
            }
            i_6233 = i_6233 + 1;
        }
        return R::new(S20 { w_: Cell::new(q_6226.w_.get()), h_: Cell::new((h_6229 as f64)), m_: JC::new(m_6230.clone()) });
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_build_910(&self, S_6243: &R<S6>) {
        let mut x_6244: f64 = f64::NAN;
        let mut y_6245: f64 = f64::NAN;
        let mut i_6246: i64 = 0;
        let mut q_6247: f64 = f64::NAN;
        let mut r_6248: f64 = f64::NAN;
        let mut v_6249: f64 = f64::NAN;
        let mut u_6250: f64 = f64::NAN;
        let mut d_6251: f64 = f64::NAN;
        let mut a_6252: f64 = f64::NAN;
        let mut x_3_9305: i64 = 0;
        let mut x_4_9306: i64 = 0;
        let mut x_5_9307: i64 = 0;
        let mut x_6_9308: i64 = 0;
        let mut x_7_9309: i64 = 0;
        let mut y_3_9311: i64 = 0;
        let mut y_4_9312: i64 = 0;
        let mut y_5_9313: i64 = 0;
        let mut y_6_9314: i64 = 0;
        let mut u_3_9316: f64 = f64::NAN;
        let mut u_4_9317: f64 = f64::NAN;
        let mut u_5_9318: f64 = f64::NAN;
        let mut i_3_9320: f64 = f64::NAN;
        let mut v_3_9322: i64 = 0;
        let mut v_4_9323: f64 = f64::NAN;
        let mut r_2_9325: f64 = f64::NAN;
        let mut q_2_9327: f64 = f64::NAN;
        {  let t0 = self.f_mkStars_623(64, 34, 31); S_6243.star_.set(t0); };
        {  let t1 = self.f_tile_617(47, 9, 8); S_6243.nz_.set(t1); };
        {  let t2 = Arr::<Ta<f32>>::of(vec![self.f_tile_617(29, 2, 7), self.f_tile_617(71, 3, 5), self.f_tile_617(93, 2, 10)]); S_6243.oc_.set(t2); };
        {  let t3 = self.f_tile_617(58, 6, 10); S_6243.gn_.set(t3); };
        {  let t4 = self.g_CU_6151.clone().map(|b0_: R<S23>, b1_: i64| -> R<S20> { let mut q_6253: R<S23> = b0_; let mut n_6254: i64 = b1_;         return self.f_mkCu_906(&q_6253, &S_6243.nz_.get(), ((n_6254 * 11) + 5));
 }); S_6243.cu_.set(t4); };
        S_6243.bm_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6243.bg_.set(Ta::<u8>::new((((128 * 64) * 3) as f64)));;
        S_6243.fc_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        (Arr::<[f64; 4]>::of(vec![[0.0, 31.0, 40.0, 1.0], [36.0, 31.0, 57.0, 1.0], [42.0, 29.0, 52.0, 1.0], [64.0, 32.0, 90.0, 1.0], [72.0, 30.0, 84.0, 1.0], [96.0, 31.0, 127.0, 1.0], [0.0, 34.0, 34.0, 2.0], [38.0, 34.0, 63.0, 2.0], [56.0, 33.0, 61.0, 2.0], [68.0, 34.0, 127.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_6255: [f64; 4] = b0_;         x_6244 = q_6255[0];;
        'l1: while (x_6244 <= q_6255[2]) {
            y_6245 = (q_6255[1] + ((if ((x_6244 < (q_6255[0] + 2.0)) || (x_6244 > (q_6255[2] - 2.0))) { 1 } else { 0 }) as f64));;
            'l2: while (y_6245 < 39.0) {
                S_6243.fc_.r().setf(((y_6245 * 128.0) + x_6244), (if same(y_6245, q_6255[1]) { 3.0 } else { q_6255[3] }));;
                y_6245 = y_6245 + 1.0;
            }
            x_6244 = x_6244 + 1.0;
        }
 });
        S_6243.gy_.set(Ta::<f32>::new(128.0));;
        S_6243.sh0_.set(Ta::<f32>::new(128.0));;
        S_6243.nb_.set(Ta::<f32>::new(128.0));;
        S_6243.sy_.set(Ta::<i16>::new(128.0));;
        x_3_9305 = 0;;
        'l3: while (x_3_9305 < 128) {
            u_6250 = self.f_clamp_2_0((1.0 - (((x_3_9305 - 94).abs() as f64) / 15.0)), 0, 1);;
            { let t5 = S_6243.gy_.get(); let t6 = x_3_9305; let t7 = (((36.0 + 0.8) + (0.8 * m::sin((((x_3_9305 as f64) * 0.07) + 0.6)))) - (4.0 * self.f_smooth01_150_0(u_6250, 0, 0.75))); t5.set(t6, t7); };
            { let t8 = S_6243.sh0_.get(); let t9 = x_3_9305; let t10 = ((((44.6 + (7.6 * self.f_smooth01_150_1((46 - x_3_9305), 0, 22))) + (1.6 * self.f_smooth01_150_1(x_3_9305, 96, 124))) + (0.7 * m::sin(((x_3_9305 as f64) * 0.21)))) + (0.5 * m::sin((((x_3_9305 as f64) * 0.53) + 1.0)))); t8.set(t9, t10); };
            { let t11 = S_6243.nb_.get(); let t12 = x_3_9305; let t13 = (((64.5 - (6.0 * self.f_smooth01_150_1(x_3_9305, 94, 114))) + (0.8 * m::sin(((x_3_9305 as f64) * 0.3)))) + ((if (x_3_9305 < 92) { 9 } else { 0 }) as f64)); t11.set(t12, t13); };
            x_3_9305 = x_3_9305 + 1;
        }
        S_6243.mp_.set(Ta::<u8>::new(((128 * 28) as f64)));;
        S_6243.so_.set(Ta::<f32>::new(((128 * 28) as f64)));;
        S_6243.gp_.set(Ta::<f32>::new(((128 * 28) as f64)));;
        y_3_9311 = 0;;
        'l4: while (y_3_9311 < 28) {
            x_4_9306 = 0;;
            'l5: while (x_4_9306 < 128) {
                i_6246 = ((y_3_9311 * 128) + x_4_9306);;
                v_6249 = S_6243.gn_.r().get((i32i(i32i((i32i((y_3_9311 * 4)) & i32i(63))) << (8 & 31)) + (i32i((x_4_9306 * (if (y_3_9311 < 9) { 3 } else { 2 }))) & i32i(255))));;
                S_6243.gp_.r().set(i_6246, v_6249);;
                S_6243.mp_.r().seti(i_6246, (if (v_6249 > 0.66) { 1 } else { (if (v_6249 < 0.33) { 2 } else { 0 }) }));;
                S_6243.so_.r().set(i_6246, ((S_6243.gn_.r().get((i32i(i32i((i32i((y_3_9311 * 5)) & i32i(63))) << (8 & 31)) + (i32i((x_4_9306 * 2)) & i32i(255)))) * 0.75) + (S_6243.nz_.r().get((((i32i((y_3_9311 * 3)) & i32i(63)) * 256) + x_4_9306)) * 0.25)));;
                x_4_9306 = x_4_9306 + 1;
            }
            y_3_9311 = y_3_9311 + 1;
        }
        S_6243.isl_.set(Arr::<[f64; 2]>::of(vec![]));;
        y_4_9312 = 50;;
        'l6: while (y_4_9312 < 56) {
            x_5_9307 = 62;;
            'l7: while (x_5_9307 < 91) {
                u_3_9316 = (((x_5_9307 - 76) as f64) / vg(&([5.0, 8.5, 11.5, 13.0, 13.5, 11.0]), (y_4_9312 - 50)));;
                if ((m::abs(u_3_9316) + (0.3 * self.f_hsh_84_1((((x_5_9307 as f64) * 1.7) + ((y_4_9312 * 9) as f64))))) < 1.0) {
                    let _ = S_6243.isl_.r().push([(x_5_9307 as f64), (y_4_9312 as f64)]);
                }
                x_5_9307 = x_5_9307 + 1;
            }
            y_4_9312 = y_4_9312 + 1;
        }
        S_6243.zn_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_5_9313 = 0;;
        'l8: while (y_5_9313 < 64) {
            x_6_9308 = 0;;
            'l9: while (x_6_9308 < 128) {
                { let t14 = S_6243.zn_.get(); let t15 = ((y_5_9313 * 128) + x_6_9308); let t16 = (1.0 - ((0.5 * self.f_clamp_2_0((((78 - x_6_9308) as f64) / 20.0), 0, 1)) * self.f_clamp_2_0((((26 - y_5_9313) as f64) / 9.0), 0, 1))); t14.set(t15, t16); };
                x_6_9308 = x_6_9308 + 1;
            }
            y_5_9313 = y_5_9313 + 1;
        }
        S_6243.sh_.set(Arr::<[f64; 5]>::of(vec![]));;
        y_6_9314 = 0;;
        'l10: while (y_6_9314 < (36 + 1)) {
            x_7_9309 = 36;;
            'l11: while (x_7_9309 < 128) {
                'c11: {
                    u_4_9317 = (((x_7_9309 - 90) as f64) / 1.35);;
                    v_3_9322 = (y_6_9314 - 10);;
                    d_6251 = m::sqrt(((u_4_9317 * u_4_9317) + ((v_3_9322 * v_3_9322) as f64)));;
                    r_6248 = m::atan2((v_3_9322 as f64), u_4_9317);;
                    q_6247 = S_6243.oc_.r().at(1).get((i32i(i32i((i32i(i64f(m::floor((d_6251 * 1.6)))) & i32i(63))) << (8 & 31)) + (i32i((i64f(m::floor((r_6248 * 40.7))) + 512)) & i32i(255))));;
                    i_3_9320 = S_6243.nz_.r().get((((i32i((y_6_9314 * 3)) & i32i(63)) * 256) + (i32i((x_7_9309 * 2)) & i32i(255))));;
                    a_6252 = (m::max(0.0, (1.0 - (m::abs(((d_6251 - 18.0) - (q_6247 * 5.0))) / 4.5))) * (0.35 + (0.9 * q_6247)));;
                    v_4_9323 = (m::max(0.0, (1.0 - (m::abs(((d_6251 - 26.0) - (q_6247 * 5.0))) / 5.0))) * (0.3 + (0.9 * (1.0 - q_6247))));;
                    u_5_9318 = (m::max(0.0, (1.0 - (d_6251 / 26.0))) * 0.3);;
                    if (((a_6252 + v_4_9323) + u_5_9318) < 0.06) {
                        break 'c11;
                    }
                    r_2_9325 = m::min(0.72, ((((a_6252 * 0.62) + (v_4_9323 * 0.62)) + u_5_9318) * (0.7 + (0.5 * i_3_9320))));;
                    q_2_9327 = (a_6252 / ((a_6252 + v_4_9323) + 0.001));;
                    let _ = S_6243.sh_.r().push([((((y_6_9314 * 128) + x_7_9309) * 3) as f64), r_2_9325, (200.0 + (((70 - 200) as f64) * q_2_9327)), (88.0 + (((210 - 88) as f64) * q_2_9327)), (196.0 + (((214 - 196) as f64) * q_2_9327))]);
                }
                x_7_9309 = x_7_9309 + 1;
            }
            y_6_9314 = y_6_9314 + 1;
        }
    }

    fn f_rgb3_934(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
    }

    fn f_init_955(&self, S_6802: &R<S6>, sc_6803: f64, k_6804: &R<S10>) {
        let mut i_6805: i64 = 0;
        let mut i_2_9575: i64 = 0;
        let mut i_3_9576: i64 = 0;
        let mut i_4_9577: i64 = 0;
        S_6802.v_.set(Ta::<f64>::new(12.0));;
        S_6802.vg_.set(Ta::<f64>::new(12.0));;
        S_6802.pr_.set(Ta::<f64>::new(12.0));;
        S_6802.w_.set(Ta::<f64>::new(12.0));;
        S_6802.wg_.set(Ta::<f64>::new(12.0));;
        S_6802.dw_.set(Ta::<f64>::new(3.0));;
        { let t6 = S_6802.v_.get(); let t7 = sc_6803; let t8 = { let t3 = S_6802.vg_.get(); let t4 = sc_6803; let t5 = { let t0 = S_6802.pr_.get(); let t1 = sc_6803; let t2 = 1; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); t5 }; t6.setif(t7, t8); };
        S_6802.d[0].set(sc_6803);;
        S_6802.d[1].set((99.0 + 1e-9));;
        S_6802.d[2].set(k_6804.el_.get());;
        S_6802.d[3].set((0.5 + 1e-9));;
        S_6802.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6805 = 0;;
        'l1: while (i_6805 < 8) {
            let _ = S_6802.pc_.get().push(self.f_rgb3_934());
            i_6805 = i_6805 + 1;
        }
        S_6802.sk_.set(Ta::<f32>::new(((64 * 3) as f64)));;
        S_6802.lv_.set(Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]));;
        S_6802.al_.set(Ta::<f32>::new(64.0));;
        S_6802.cc_.set(Arr::<Arr<f64>>::of(vec![self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone()]));;
        S_6802.tc_.set(Arr::<Arr<f64>>::of(vec![self.g_ZERO_6191.clone()]));;
        i_2_9575 = 1;;
        'l2: while (i_2_9575 < 7) {
            let _ = S_6802.tc_.get().push(self.f_rgb3_934());
            i_2_9575 = i_2_9575 + 1;
        }
        S_6802.mc_.set(Arr::<Arr<f64>>::of(vec![self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone(), self.g_ZERO_6191.clone()]));;
        S_6802.gc_.set(R::new(S13 { gl_: JC::new(<Arr<f64>>::u()), gd_: JC::new(<Arr<f64>>::u()), lt_: JC::new(<Arr<f64>>::u()), dp_: JC::new(<Arr<f64>>::u()), snow_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), hail_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), s0_: Cell::new(f64::NAN), bc_: JC::new(<Arr<f64>>::u()), bs_: Cell::new(f64::NAN), wh_: JC::new(<Arr<f64>>::u()), hs_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), w1_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()) }));;
        S_6802.rc_.set(R::new(S14 { m_: Cell::new(f64::NAN), a_: JC::new(<Arr<f64>>::u()), fr_: Cell::new(f64::NAN), fc_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), sl_: Cell::new(f64::NAN), ln_: Cell::new(f64::NAN), hc_: JC::new(<Arr<f64>>::u()), hz_: Cell::new(f64::NAN), hl_: Cell::new(f64::NAN), wh_: JC::new(<Arr<f64>>::u()), hs_: JC::new(<Arr<f64>>::u()), wi_: Cell::new(f64::NAN), wc_: JC::new(<Arr<f64>>::u()), bub_: Cell::new(f64::NAN), shw_: Cell::new(f64::NAN), w1_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()) }));;
        S_6802.fc2_.set(R::new(S15 { rn_: JC::new(<Arr<f64>>::u()), wh_: JC::new(<Arr<f64>>::u()), hs_: JC::new(<Arr<f64>>::u()) }));;
        S_6802.wc_.set(R::new(S16 { t_: Cell::new(f64::NAN), off_: Cell::new(f64::NAN), amp_: Cell::new(f64::NAN), wv_: Cell::new(f64::NAN), w_: JC::new(<Arr<f64>>::u()), lt_: JC::new(<Arr<f64>>::u()), rf_: Cell::new(f64::NAN), bc_: JC::new(<Arr<f64>>::u()), bs_: Cell::new(f64::NAN), ice_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), i1_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()) }));;
        S_6802.rn_.set(self.g_ZERO_6191.clone());;
        S_6802.cx_.set(Arr::<f64>::of(vec![54.5, 100.5, 150.5]));;
        S_6802.d[4].set(0.0);;
        S_6802.pt_.set(Arr::<R<S21>>::of(vec![]));;
        S_6802.rg_.set(Arr::<R<S22>>::of(vec![]));;
        S_6802.cl_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6802.d[5].set(0.0);;
        S_6802.d[6].set(1e-9);;
        S_6802.d[7].set(1e-9);;
        S_6802.d[8].set(1e-9);;
        S_6802.d[9].set((5.5 + 1e-9));;
        S_6802.d[10].set(0.0);;
        S_6802.d[11].set((0.3 + 1e-9));;
        S_6802.d[12].set(1e-9);;
        S_6802.d[13].set(1e-9);;
        S_6802.R_.set(Ta::<f64>::new(34.0));;
        S_6802.lv2_.set(Ta::<f64>::new(34.0));;
        S_6802.bd_.set(Ta::<f64>::new(34.0));;
        S_6802.li_.set(Ta::<f64>::new(34.0));;
        S_6802.cap_.set(Ta::<f64>::new(34.0));;
        S_6802.up_.set(Ta::<u8>::new(34.0));;
        S_6802.sl_.set(Ta::<u8>::new(34.0));;
        S_6802.FR_.set(Ta::<f64>::new(((self.g_FARR_6163.len() + self.g_SPIRE_6164.len()) as f64)));;
        S_6802.drp_.set(Arr::<f64>::of(vec![1e-9, 0.0, 0.0]));;
        if (sc_6803 == 9.0) {
            let _ = S_6802.cap_.r().fill(1.0, f64::NAN, f64::NAN);
        }
        S_6802.h1_.set(Ta::<f64>::new(34.0));;
        S_6802.h2_.set(Ta::<f64>::new(34.0));;
        S_6802.ht_.set(Ta::<f64>::new(1024.0));;
        i_3_9576 = 0;;
        'l3: while (i_3_9576 < 34) {
            { let t9 = S_6802.h1_.get(); let t10 = i_3_9576; let t11 = self.f_hsh_84_1(((i_3_9576 as f64) * 3.3)); t9.set(t10, t11); };
            { let t12 = S_6802.h2_.get(); let t13 = i_3_9576; let t14 = self.f_hsh_84_1(((i_3_9576 as f64) * 1.9)); t12.set(t13, t14); };
            i_3_9576 = i_3_9576 + 1;
        }
        i_4_9577 = 0;;
        'l4: while (i_4_9577 < 1024) {
            { let t15 = S_6802.ht_.get(); let t16 = i_4_9577; let t17 = self.f_hsh_84_1(((i_4_9577 as f64) * 1.37)); t15.set(t16, t17); };
            i_4_9577 = i_4_9577 + 1;
        }
        {  let t18 = R::new(S11 { m_: Cell::new(1e-7), a_: JC::new(self.f_rgb3_934()), sc_: JC::new(self.g_ZERO_6191.clone()) }); S_6802.L_.set(t18); };
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_935(&self, S_6601: &R<S6>, sc_6602: f64, dt_6603: f64) {
        let mut i_6604: i64 = 0;
        let mut q_6605: i64 = 0;
        let mut a_6606: f64 = f64::NAN;
        let mut b_6607: f64 = f64::NAN;
        let mut v_6608: Ta<f64> = <Ta<f64>>::u();
        let mut g_6609: Ta<f64> = <Ta<f64>>::u();
        let mut p_6610: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9487: i64 = 0;
        a_6606 = 0.0;
        b_6607 = 0.0;
        v_6608 = S_6601.v_.get();
        g_6609 = S_6601.vg_.get();
        p_6610 = S_6601.pr_.get();
        i_6604 = 0;;
        'l1: while (i_6604 < 12) {
            q_6605 = (if ((i_6604 as f64) == sc_6602) { 1 } else { (-1) });;
            { let t0 = i_6604; let t1 = self.f_clamp_2_0((v_6608.get(i_6604) + (((q_6605 as f64) * dt_6603) / 10.0)), 0, 1); v_6608.set(t0, t1); };
            if (S_6601.d[1].get() > 4.0) {
                { let t2 = i_6604; let t3 = self.f_clamp_2_0((g_6609.get(i_6604) + (((q_6605 as f64) * dt_6603) / 12.0)), 0, 1); g_6609.set(t2, t3); };
            }
            if ((q_6605 < 0) || (S_6601.d[1].get() > 3.0)) {
                { let t4 = i_6604; let t5 = self.f_clamp_2_0((p_6610.get(i_6604) + (((q_6605 as f64) * dt_6603) / ((if (q_6605 > 0) { 9 } else { 6 }) as f64))), 0, 1); p_6610.set(t4, t5); };
            }
            S_6601.w_.r().set(i_6604, ((v_6608.get(i_6604) * v_6608.get(i_6604)) * (3.0 - (2.0 * v_6608.get(i_6604)))));;
            S_6601.wg_.r().set(i_6604, ((g_6609.get(i_6604) * g_6609.get(i_6604)) * (3.0 - (2.0 * g_6609.get(i_6604)))));;
            a_6606 = (a_6606 + S_6601.w_.r().get(i_6604));;
            b_6607 = (b_6607 + S_6601.wg_.r().get(i_6604));;
            i_6604 = i_6604 + 1;
        }
        i_2_9487 = 0;;
        'l2: while (i_2_9487 < 12) {
            { let t6 = S_6601.w_.get(); let t7 = i_2_9487; let t8 = t6.get(t7); let t9 = (t8 / { let t10 = a_6606; if tr(t10) { t10 } else { 1.0 } }); t6.set(t7, t9);  };
            { let t11 = S_6601.wg_.get(); let t12 = i_2_9487; let t13 = t11.get(t12); let t14 = (t13 / { let t15 = b_6607; if tr(t15) { t15 } else { 1.0 } }); t11.set(t12, t14);  };
            i_2_9487 = i_2_9487 + 1;
        }
    }

    fn f_lerp_3_0(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S10>, d_4094: f64, u_4095: i64, n_4096: i64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3_0(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3_1(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_tone_936(&self, S_6611: &R<S6>, n_6612: i64, w_6613: &Ta<f64>, o_6614: &Arr<f64>) {
        let mut r_6615: f64 = f64::NAN;
        let mut g_6616: f64 = f64::NAN;
        let mut b_6617: f64 = f64::NAN;
        let mut i_6618: i64 = 0;
        let mut j_6619: i64 = 0;
        let mut c_6620: [f64; 3] = <[f64; 3]>::u();
        let mut m_6621: f64 = f64::NAN;
        r_6615 = 1e-7;
        g_6616 = 1e-7;
        b_6617 = 1e-7;
        i_6618 = 0;;
        'l1: while (i_6618 < 12) {
            if (w_6613.get(i_6618) > 0.001) {
                j_6619 = 0;;
                'l2: while (j_6619 < 3) {
                    if (S_6611.dw_.r().get(j_6619) > 0.001) {
                        c_6620 = self.g_PAL_6139.at(i_6618).at(j_6619).get(n_6612);;
                        m_6621 = (w_6613.get(i_6618) * S_6611.dw_.r().get(j_6619));;
                        r_6615 = (r_6615 + (c_6620[0] * m_6621));;
                        g_6616 = (g_6616 + (c_6620[1] * m_6621));;
                        b_6617 = (b_6617 + (c_6620[2] * m_6621));;
                    }
                    j_6619 = j_6619 + 1;
                }
            }
            i_6618 = i_6618 + 1;
        }
        o_6614.set(0, r_6615);;
        o_6614.set(1, g_6616);;
        o_6614.set(2, b_6617);;
    }

    fn f_val_937(&self, L_6622: &Arr<f64>, w_6623: &Ta<f64>) -> f64 {
        let mut s_6624: f64 = f64::NAN;
        let mut i_6625: i64 = 0;
        s_6624 = 1e-9;
        i_6625 = 0;;
        'l1: while (i_6625 < 12) {
            s_6624 = (s_6624 + (L_6622.get(i_6625) * w_6623.get(i_6625)));;
            i_6625 = i_6625 + 1;
        }
        return s_6624;
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_eas_960(&self, key_6889: Sym, to_6890: f64, up_6891: i64, dn_6892: i64, S_6828: &R<S6>, first_6829: bool, dt_6830: f64) -> f64 {
        { let t0 = key_6889; let t1 = (if first_6829 { to_6890 } else { (S_6828.dg(key_6889) + self.f_clamp_2_1((to_6890 - S_6828.dg(key_6889)), ((-dt_6830) / (dn_6892 as f64)), (dt_6830 / (up_6891 as f64)))) }); S_6828.ds(t0, t1); };
        return S_6828.dg(key_6889);
    }

    fn f_beamPx_914(&self, bm_6264: &Ta<f32>, bx_6265: f64, by_6266: f64) {
        let mut x_6267: i64 = 0;
        let mut y_6268: i64 = 0;
        let mut p_6269: i64 = 0;
        let mut dx_6270: i64 = 0;
        let mut dy_6271: i64 = 0;
        let mut u_6272: f64 = f64::NAN;
        let mut d_6273: f64 = f64::NAN;
        let mut w_6274: f64 = f64::NAN;
        let mut d_2_9338: f64 = f64::NAN;
        let mut d_3_9339: f64 = f64::NAN;
        p_6269 = 0;
        y_6268 = 0;;
        'l1: while (y_6268 < 64) {
            dy_6271 = (y_6268 - 10);;
            x_6267 = 0;;
            'l2: while (x_6267 < 128) {
                dx_6270 = (x_6267 - 90);;
                u_6272 = (((dx_6270 as f64) * bx_6265) + ((dy_6271 as f64) * by_6266));;
                if (u_6272 < 0.0) {
                    u_6272 = (-u_6272);;
                }
                d_6273 = (((dx_6270 as f64) * by_6266) - ((dy_6271 as f64) * bx_6265));;
                w_6274 = (2.4 + (u_6272 * 0.21));;
                d_2_9338 = (d_6273 / w_6274);;
                d_3_9339 = (1.0 - (d_2_9338 * d_2_9338));;
                bm_6264.set(p_6269, (if (d_3_9339 > 0.0) { ((d_3_9339 * d_3_9339) * (if (u_6272 < 7.0) { (u_6272 / 7.0) } else { 1.0 })) } else { 0.0 }));;
                x_6267 = x_6267 + 1; p_6269 = p_6269 + 1;
            }
            y_6268 = y_6268 + 1;
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7004: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7005: Arr<f64> = <Arr<f64>>::u();
        a_2_7004 = self.f_C_1(&a_324);;
        b_2_7005 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7004.get(0) + ((b_2_7005.get(0) - a_2_7004.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7004.get(1) + ((b_2_7005.get(1) - a_2_7004.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7004.get(2) + ((b_2_7005.get(2) - a_2_7004.get(2)) * t_326)))) as f64)]);
    }

    fn f_clouds_938(&self, S_6626: &R<S6>, sc_6627: f64, dt_6628: f64, first_6629: bool) {
        let mut i_6630: i64 = 0;
        let mut on_6631: bool = false;
        let mut sp_6632: f64 = f64::NAN;
        on_6631 = (sc_6627 == 1.0);
        S_6626.d[4].set(0.0);;
        if (first_6629 && !on_6631) {
            S_6626.cx_.set(Arr::<f64>::of(vec![150.5, 190.5, 230.5]));;
        }
        i_6630 = 0;;
        'l1: while (i_6630 < 3) {
            if (!on_6631 && (S_6626.cx_.r().get(i_6630) >= 128.0)) {
                S_6626.cx_.r().set(i_6630, ((130 + (i_6630 * 44)) as f64));;
            } else {
                sp_6632 = ((-(vg(&self.g_CS_6196, i_6630))) + ((if on_6631 { (if ((S_6626.cx_.r().get(i_6630) > vg(&([54.0, 100.0, 128.0]), i_6630)) && (S_6626.v_.r().get(1) < 0.98)) { 11 } else { 0 }) } else { 13 }) as f64));;
                { let t0 = S_6626.cx_.get(); let t1 = i_6630; let t2 = t0.get(t1); let t3 = (t2 - (sp_6632 * dt_6628)); t0.set(t1, t3);  };
                if (S_6626.cx_.r().get(i_6630) < -48.0) {
                    S_6626.cx_.r().set(i_6630, (if on_6631 { 129.5 } else { ((130 + (i_6630 * 44)) as f64) }));;
                }
            }
            if (S_6626.cx_.r().get(i_6630) < 128.0) {
                {  let t4 = S_6626.d[4].get(); let n_ = t4 + 1.0; S_6626.d[4].set(n_);  };
            }
            i_6630 = i_6630 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_skyPx_913(&self, sk_6256: &Ta<f32>) {
        let mut y_6257: i64 = 0;
        let mut x_6258: i64 = 0;
        let mut p_6259: i64 = 0;
        let mut r_6260: f64 = f64::NAN;
        let mut g_6261: f64 = f64::NAN;
        let mut b_6262: f64 = f64::NAN;
        let mut F_6263: Ta<u8> = <Ta<u8>>::u();
        p_6259 = 0;
        F_6263 = self.g_fb_5.clone();
        y_6257 = 0;;
        'l1: while (y_6257 < (36 + 3)) {
            r_6260 = sk_6256.get((y_6257 * 3));;
            g_6261 = sk_6256.get(((y_6257 * 3) + 1));;
            b_6262 = sk_6256.get(((y_6257 * 3) + 2));;
            x_6258 = 0;;
            'l2: while (x_6258 < 128) {
                F_6263.set(p_6259, r_6260);;
                F_6263.set((p_6259 + 1), g_6261);;
                F_6263.set((p_6259 + 2), b_6262);;
                x_6258 = x_6258 + 1; p_6259 = (p_6259 + 3);;
            }
            y_6257 = y_6257 + 1;
        }
    }

    fn f_shell_941(&self, S_6666: &R<S6>, a_6667: f64) {
        let mut i_6668: i64 = 0;
        let mut q_6669: [f64; 5] = <[f64; 5]>::u();
        let mut L_6670: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut F_6671: Ta<u8> = <Ta<u8>>::u();
        let mut k_6672: f64 = f64::NAN;
        L_6670 = S_6666.sh_.get();
        F_6671 = self.g_fb_5.clone();
        i_6668 = 0;;
        'l1: while (i_6668 < L_6670.len()) {
            q_6669 = L_6670.get(i_6668);;
            k_6672 = (q_6669[1] * a_6667);;
            { let t0 = q_6669[0]; let t1 = F_6671.getif(t0); let t2 = ((t1 as f64) + ((q_6669[2] - (F_6671.getif(q_6669[0]) as f64)) * k_6672)); F_6671.setf(t0, t2);  };
            { let t3 = (q_6669[0] + 1.0); let t4 = F_6671.getif(t3); let t5 = ((t4 as f64) + ((q_6669[3] - (F_6671.getif((q_6669[0] + 1.0)) as f64)) * k_6672)); F_6671.setf(t3, t5);  };
            { let t6 = (q_6669[0] + 2.0); let t7 = F_6671.getif(t6); let t8 = ((t7 as f64) + ((q_6669[4] - (F_6671.getif((q_6669[0] + 2.0)) as f64)) * k_6672)); F_6671.setf(t6, t8);  };
            i_6668 = i_6668 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7013: i64 = 0;
        let mut y_2_7014: i64 = 0;
        let mut c_2_7015: Arr<f64> = <Arr<f64>>::u();
        x_2_7013 = i64f(m::floor(x_367));;
        y_2_7014 = i64f(m::floor(y_368));;
        if (((((x_2_7013 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7013 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7014 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7014 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7015 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7014 * 128) + x_2_7013) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7015.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7015.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7015.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7015.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7015.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7015.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7013: i64 = 0;
        let mut y_2_7014: i64 = 0;
        let mut c_2_7015: Arr<f64> = <Arr<f64>>::u();
        x_2_7013 = x_367;;
        y_2_7014 = y_368;;
        if (((((x_2_7013 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7013 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7014 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7014 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7015 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7014 * 128) + x_2_7013) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7015.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7015.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7015.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7015.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7015.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7015.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_glow_620_0(&self, cx_4144: i64, cy_4145: i64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8362: i64 = 0;
        let mut cy_2_8363: i64 = 0;
        let mut col_2_8364: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8364 = self.f_C_1(&col_4147);;
        cx_2_8362 = cx_4144;;
        cy_2_8363 = cy_4145;;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8362 + i_4150), (cy_2_8363 + j_4149), &col_2_8364, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_glow_620_1(&self, cx_4144: f64, cy_4145: f64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8362: i64 = 0;
        let mut cy_2_8363: i64 = 0;
        let mut col_2_8364: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8364 = self.f_C_1(&col_4147);;
        cx_2_8362 = i64f(m::round(cx_4144));;
        cy_2_8363 = i64f(m::round(cy_4145));;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8362 + i_4150), (cy_2_8363 + j_4149), &col_2_8364, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: f64, cy_4162: f64, r_4163: f64, c_4164: &Arr<f64>, a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8370: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8371: f64 = f64::NAN;
        c_2_8370 = self.f_C_1(&c_4164);;
        a_2_8371 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = i64f(m::floor(cx_4161));
        Y_4168 = i64f(m::floor(cy_4162));
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) as f64) - cx_4161) * (((X_4167 + i_4170) as f64) - cx_4161)) + ((((Y_4168 + j_4169) as f64) - cy_4162) * (((Y_4168 + j_4169) as f64) - cy_4162)))));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8370, (a_2_8371 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_rect_23(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + i_387), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_overPx_916(&self, T_6291: &Arr<Ta<f32>>, w0_6292: f64, w1_6293: f64, w2_6294: f64, lv_6295: &Arr<Arr<f64>>, off_6296: i64, ov_6297: f64) {
        let mut x_6298: i64 = 0;
        let mut y_6299: i64 = 0;
        let mut p_6300: i64 = 0;
        let mut j_6301: i64 = 0;
        let mut q_6302: f64 = f64::NAN;
        let mut a_6303: f64 = f64::NAN;
        let mut F_6304: Ta<u8> = <Ta<u8>>::u();
        let mut A_6305: Ta<f32> = <Ta<f32>>::u();
        let mut B_6306: Ta<f32> = <Ta<f32>>::u();
        let mut E_6307: Ta<f32> = <Ta<f32>>::u();
        let mut q_2_9349: Arr<f64> = <Arr<f64>>::u();
        p_6300 = 0;
        F_6304 = self.g_fb_5.clone();
        A_6305 = T_6291.get(0);
        B_6306 = T_6291.get(1);
        E_6307 = T_6291.get(2);
        y_6299 = 0;;
        'l1: while (y_6299 < 36) {
            x_6298 = 0;;
            'l2: while (x_6298 < 128) {
                j_6301 = (i32i(i32i(y_6299) << (8 & 31)) + (i32i((x_6298 + off_6296)) & i32i(255)));;
                q_6302 = (((A_6305.get(j_6301) * w0_6292) + (B_6306.get(j_6301) * w1_6293)) + (E_6307.get(j_6301) * w2_6294));;
                q_2_9349 = lv_6295.get((if (q_6302 < 0.32) { 0 } else { (if (q_6302 < 0.44) { 1 } else { (if (q_6302 < 0.56) { 2 } else { (if (q_6302 < 0.7) { 3 } else { 4 }) }) }) }));;
                a_6303 = (ov_6297 * (if (y_6299 > 24) { (1.0 - (((y_6299 - 24) as f64) / 18.0)) } else { 1.0 }));;
                { let t0 = p_6300; let t1 = F_6304.geti(t0); let t2 = ((t1 as f64) + ((q_2_9349.get(0) - (F_6304.geti(p_6300) as f64)) * a_6303)); F_6304.set(t0, t2);  };
                { let t3 = (p_6300 + 1); let t4 = F_6304.geti(t3); let t5 = ((t4 as f64) + ((q_2_9349.get(1) - (F_6304.geti((p_6300 + 1)) as f64)) * a_6303)); F_6304.set(t3, t5);  };
                { let t6 = (p_6300 + 2); let t7 = F_6304.geti(t6); let t8 = ((t7 as f64) + ((q_2_9349.get(2) - (F_6304.geti((p_6300 + 2)) as f64)) * a_6303)); F_6304.set(t6, t8);  };
                x_6298 = x_6298 + 1; p_6300 = (p_6300 + 3);;
            }
            y_6299 = y_6299 + 1;
        }
    }

    fn f_ellGlow_966(&self, cx_6930: f64, cy_6931: i64, rx_6932: i64, ry_6933: i64, c_6934: &Arr<f64>, a_6935: f64, zn_6936: &Ta<f32>) {
        let mut x_6937: i64 = 0;
        let mut y_6938: i64 = 0;
        let mut u_6939: f64 = f64::NAN;
        let mut d_6940: f64 = f64::NAN;
        let mut i_6941: i64 = 0;
        let mut F_6942: Ta<u8> = <Ta<u8>>::u();
        let mut y1_6943: i64 = 0;
        F_6942 = self.g_fb_5.clone();
        y1_6943 = 64.min((i32i((cy_6931 + ry_6933)) | i32i(0)));
        y_6938 = 0;;
        'l1: while (y_6938 < y1_6943) {
            u_6939 = (((y_6938 - cy_6931) as f64) / (ry_6933 as f64));;
            u_6939 = (u_6939 * u_6939);;
            x_6937 = 0.max((i32f((cx_6930 - (rx_6932 as f64))) | i32i(0)));;
            'l2: while ((x_6937 < 128) && ((x_6937 as f64) < (cx_6930 + (rx_6932 as f64)))) {
                'c2: {
                    d_6940 = ((1.0 - u_6939) - (((((x_6937 as f64) - cx_6930) * ((x_6937 as f64) - cx_6930)) / (rx_6932 as f64)) / (rx_6932 as f64)));;
                    if (d_6940 <= 0.0) {
                        break 'c2;
                    }
                    d_6940 = (d_6940 * (d_6940 * a_6935));;
                    if ((y_6938 < 26) && (x_6937 < 78)) {
                        d_6940 = (d_6940 * zn_6936.get(((y_6938 * 128) + x_6937)));;
                    }
                    i_6941 = (((y_6938 * 128) + x_6937) * 3);;
                    { let t0 = i_6941; let t1 = F_6942.geti(t0); let t2 = ((t1 as f64) + ((c_6934.get(0) - (F_6942.geti(i_6941) as f64)) * d_6940)); F_6942.set(t0, t2);  };
                    { let t3 = (i_6941 + 1); let t4 = F_6942.geti(t3); let t5 = ((t4 as f64) + ((c_6934.get(1) - (F_6942.geti((i_6941 + 1)) as f64)) * d_6940)); F_6942.set(t3, t5);  };
                    { let t6 = (i_6941 + 2); let t7 = F_6942.geti(t6); let t8 = ((t7 as f64) + ((c_6934.get(2) - (F_6942.geti((i_6941 + 2)) as f64)) * d_6940)); F_6942.set(t6, t8);  };
                }
                x_6937 = x_6937 + 1;
            }
            y_6938 = y_6938 + 1;
        }
    }

    fn f_cloudPx_939(&self, q_6633: &R<S20>, x0_6634: f64, y0_6635: f64, c_6636: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6637: i64 = 0;
        let mut y_6638: i64 = 0;
        let mut m_6639: i64 = 0;
        let mut i_6640: f64 = f64::NAN;
        let mut X_6641: i64 = 0;
        let mut x0_2_9493: i64 = 0;
        let mut m_2_9495: Arr<f64> = <Arr<f64>>::u();
        x0_2_9493 = i64f(m::round(x0_6634));;
        y_6638 = 0;;
        'l1: while ((y_6638 as f64) < q_6633.h_.get()) {
            x_6637 = 0;;
            'l2: while ((x_6637 as f64) < q_6633.w_.get()) {
                'c2: {
                    m_6639 = q_6633.m_.r().getif((((y_6638 as f64) * q_6633.w_.get()) + (x_6637 as f64)));;
                    X_6641 = (x0_2_9493 + x_6637);;
                    if ((!(m_6639 != 0) || (X_6641 < 0)) || (X_6641 >= 128)) {
                        break 'c2;
                    }
                    i_6640 = ((((y0_6635 + (y_6638 as f64)) * 128.0) + (X_6641 as f64)) * 3.0);;
                    m_2_9495 = c_6636.get(m_6639);;
                    l_g_fb_5.setf(i_6640, m_2_9495.get(0));;
                    l_g_fb_5.setf((i_6640 + 1.0), m_2_9495.get(1));;
                    l_g_fb_5.setf((i_6640 + 2.0), m_2_9495.get(2));;
                }
                x_6637 = x_6637 + 1;
            }
            y_6638 = y_6638 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_thunder_940(&self, S_6642: &R<S6>, c_6643: &Arr<Arr<f64>>, off_6644: i64, fl_6645: f64, n_6646: f64, al_6647: f64) {
        let mut x_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut u_6650: f64 = f64::NAN;
        let mut v_6651: f64 = f64::NAN;
        let mut nn_6652: f64 = f64::NAN;
        let mut m_6653: f64 = f64::NAN;
        let mut e_6654: f64 = f64::NAN;
        let mut k_6655: i64 = 0;
        let mut t_6656: f64 = f64::NAN;
        let mut i_6657: i64 = 0;
        let mut X_6658: i64 = 0;
        let mut z_6659: i64 = 0;
        let mut a_6660: f64 = f64::NAN;
        let mut col_6661: f64 = f64::NAN;
        let mut q_6662: [f64; 2] = <[f64; 2]>::u();
        let mut lt_6663: Arr<f64> = <Arr<f64>>::u();
        let mut N_6664: Ta<f32> = <Ta<f32>>::u();
        let mut F_6665: Ta<u8> = <Ta<u8>>::u();
        q_6662 = self.g_FXP_6149.getf((n_6646 % 5.0));
        lt_6663 = c_6643.get(6);
        N_6664 = S_6642.nz_.get();
        F_6665 = self.g_fb_5.clone();
        y_6649 = 0;;
        'l1: while (y_6649 < 27) {
            x_6648 = 0;;
            'l2: while (x_6648 < 58) {
                'c2: {
                    X_6658 = ((34 + x_6648) + off_6644);;
                    if (X_6658 >= 128) {
                        break 'l2;
                    }
                    u_6650 = ((((x_6648 as f64) / 58.0) * 2.0) - 1.0);;
                    v_6651 = ((((((y_6649 as f64) / 27.0) * 2.0) - 1.0) + (0.45 * u_6650)) + ((N_6664.get((i32i(i32i(5) << (8 & 31)) + (i32i(((x_6648 * 2) + 9)) & i32i(255)))) - 0.5) * 0.7));;
                    if (((u_6650 * u_6650) >= 1.0) || ((v_6651 * v_6651) >= 1.0)) {
                        break 'c2;
                    }
                    e_6654 = ((1.0 - (u_6650 * u_6650)) * (1.0 - (v_6651 * v_6651)));;
                    nn_6652 = N_6664.get((i32i(i32i((i32i(((y_6649 * 3) + (i32i(x_6648) >> (2 & 31)))) & i32i(63))) << (8 & 31)) + (i32i(((x_6648 + y_6649) + 35)) & i32i(255))));;
                    m_6653 = (al_6647 * m::min(0.72, (e_6654 * (0.25 + (1.15 * nn_6652)))));;
                    if (m_6653 < 0.03) {
                        break 'c2;
                    }
                    t_6656 = self.f_clamp_2_2((((2.9 - (v_6651 * 1.3)) + (u_6650 * 0.6)) + ((nn_6652 - 0.5) * 2.4)), 1, 4.99);;
                    k_6655 = (i32f(t_6656) | i32i(0));;
                    t_6656 = (t_6656 - (k_6655 as f64));;
                    i_6657 = ((((y_6649 + 1) * 128) + X_6658) * 3);;
                    a_6660 = (if (fl_6645 > 0.01) { (self.f_clamp_2_0((1.0 - (m::sqrt((((((x_6648 as f64) - q_6662[0]) * ((x_6648 as f64) - q_6662[0])) * 0.5) + ((((y_6649 as f64) - q_6662[1]) * ((y_6649 as f64) - q_6662[1])) * 1.6))) / 15.0)), 0, 1) * fl_6645) } else { 0.0 });;
                    z_6659 = 0;;
                    'l3: while (z_6659 < 3) {
                        col_6661 = (c_6643.at(k_6655).get(z_6659) + ((c_6643.at((k_6655 + 1)).get(z_6659) - c_6643.at(k_6655).get(z_6659)) * t_6656));;
                        col_6661 = (col_6661 + ((lt_6663.get(z_6659) - col_6661) * a_6660));;
                        { let t0 = (i_6657 + z_6659); let t1 = F_6665.geti(t0); let t2 = ((t1 as f64) + ((col_6661 - (F_6665.geti((i_6657 + z_6659)) as f64)) * m::min(0.9, (m_6653 + ((a_6660 * e_6654) * 0.3))))); F_6665.set(t0, t2);  };
                        z_6659 = z_6659 + 1;
                    }
                }
                x_6648 = x_6648 + 1;
            }
            y_6649 = y_6649 + 1;
        }
    }

    fn f_massPx_917(&self, T_6308: &Ta<f32>, N_6309: &Ta<f32>, c_6310: &Arr<Arr<f64>>, up_6311: f64, off_6312: i64, fl_6313: f64) {
        let mut x_6314: i64 = 0;
        let mut y_6315: i64 = 0;
        let mut e_6316: f64 = f64::NAN;
        let mut j_6317: i64 = 0;
        let mut q_6318: i64 = 0;
        let mut F_6319: Ta<u8> = <Ta<u8>>::u();
        let mut i_6320: i64 = 0;
        let mut t_6321: i64 = 0;
        let mut a_6322: f64 = f64::NAN;
        let mut q_2_9352: f64 = f64::NAN;
        let mut q_3_9353: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9355: f64 = f64::NAN;
        F_6319 = self.g_fb_5.clone();
        x_6314 = 0;;
        'l1: while (x_6314 < 128) {
            q_6318 = (x_6314 + off_6312);;
            e_6316 = (((((32.0 - (3.5 * self.f_smooth01_150_1(x_6314, 30, 116))) + ((T_6308.get((i32i(i32i(23) << (8 & 31)) + (i32i(q_6318) & i32i(255)))) - 0.5) * 7.0)) + (2.6 * self.f_hsh_84_0(((i32i(q_6318) >> (3 & 31)) % 97)))) + (1.7 * self.f_hsh_84_0((((i32i(q_6318) >> (1 & 31)) % 89) + 7)))) - (46.0 * (1.0 - self.f_smooth01_150_2(((up_6311 * 1.7) - (((127 - x_6314) as f64) * 0.0055)), 0, 1))));;
            e_2_9355 = m::min(36.0, e_6316);;
            y_6315 = 0;;
            'l2: while ((y_6315 as f64) < e_2_9355) {
                a_6322 = (if ((e_2_9355 - (y_6315 as f64)) < 1.0) { (e_2_9355 - (y_6315 as f64)) } else { 1.0 });
                j_6317 = (i32i(i32i((i32i((y_6315 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6314 + off_6312) + (i32i(y_6315) >> (1 & 31)))) & i32i(255)));;
                q_2_9352 = ((T_6308.get(j_6317) * 0.7) + (N_6309.get((((i32i(((y_6315 * 2) + 9)) & i32i(63)) * 256) + (i32i((x_6314 + off_6312)) & i32i(255)))) * 0.3));;
                t_6321 = (if ((e_2_9355 - (y_6315 as f64)) < 1.6) { 4 } else { (if ((e_2_9355 - (y_6315 as f64)) < 4.0) { 0 } else { (if (q_2_9352 < 0.36) { 0 } else { (if (q_2_9352 < 0.48) { 1 } else { (if (q_2_9352 < 0.62) { 2 } else { 3 }) }) }) }) });;
                q_3_9353 = c_6310.get(t_6321);;
                i_6320 = (((y_6315 * 128) + x_6314) * 3);;
                { let t0 = i_6320; let t1 = F_6319.geti(t0); let t2 = ((t1 as f64) + (((q_3_9353.get(0) + fl_6313) - (F_6319.geti(i_6320) as f64)) * a_6322)); F_6319.set(t0, t2);  };
                { let t3 = (i_6320 + 1); let t4 = F_6319.geti(t3); let t5 = ((t4 as f64) + (((q_3_9353.get(1) + fl_6313) - (F_6319.geti((i_6320 + 1)) as f64)) * a_6322)); F_6319.set(t3, t5);  };
                { let t6 = (i_6320 + 2); let t7 = F_6319.geti(t6); let t8 = ((t7 as f64) + (((q_3_9353.get(2) + fl_6313) - (F_6319.geti((i_6320 + 2)) as f64)) * a_6322)); F_6319.set(t6, t8);  };
                y_6315 = y_6315 + 1;
            }
            x_6314 = x_6314 + 1;
        }
    }

    fn f_farPx_918(&self, S_6323: &R<S6>, c1_6324: &Arr<f64>, c2_6325: &Arr<f64>, c3_6326: &Arr<f64>) {
        let mut x_6327: i64 = 0;
        let mut y_6328: i64 = 0;
        let mut i_6329: i64 = 0;
        let mut m_6330: i64 = 0;
        let mut q_6331: Arr<f64> = <Arr<f64>>::u();
        let mut F_6332: Ta<u8> = <Ta<u8>>::u();
        F_6332 = self.g_fb_5.clone();
        y_6328 = 28;;
        'l1: while (y_6328 < 39) {
            x_6327 = 0;;
            'l2: while (x_6327 < 128) {
                'c2: {
                    m_6330 = S_6323.fc_.r().geti(((y_6328 * 128) + x_6327));;
                    if !(m_6330 != 0) {
                        break 'c2;
                    }
                    q_6331 = (if (m_6330 == 1) { c1_6324.clone() } else { (if (m_6330 == 2) { c2_6325.clone() } else { c3_6326.clone() }) });;
                    i_6329 = (((y_6328 * 128) + x_6327) * 3);;
                    F_6332.set(i_6329, q_6331.get(0));;
                    F_6332.set((i_6329 + 1), q_6331.get(1));;
                    F_6332.set((i_6329 + 2), q_6331.get(2));;
                }
                x_6327 = x_6327 + 1;
            }
            y_6328 = y_6328 + 1;
        }
    }

    fn f_ring_932_0(&self, S_6586: &R<S6>, x_6587: f64, y_6588: f64, life_6589: f64, r_6590: i64, c_6591: &Arr<f64>) {
        if (S_6586.rg_.r().len() < 34) {
            let _ = S_6586.rg_.r().push(R::new(S22 { _0_: Cell::new(x_6587), _1_: Cell::new(y_6588), _2_: Cell::new(1e-9), _3_: Cell::new(life_6589), _4_: Cell::new((r_6590 as f64)), _5_: JC::new(c_6591.clone()) }));
        }
    }

    fn f_ringing_956(&self, S_6806: &R<S6>, dt_6807: f64, sc_6808: f64, w_6809: &Ta<f64>, v_6810: &Ta<f64>) {
        let mut i_6811: i64 = 0;
        let mut q_6812: [f64; 4] = <[f64; 4]>::u();
        let mut a_6813: f64 = f64::NAN;
        let mut R_6814: f64 = f64::NAN;
        let mut k_6815: f64 = f64::NAN;
        let mut n_6816: i64 = 0;
        let mut wet_6817: bool = false;
        let mut cp_6818: f64 = f64::NAN;
        let mut up_6819: f64 = f64::NAN;
        let mut dn_6820: f64 = f64::NAN;
        let mut up2_6821: f64 = f64::NAN;
        let mut dn2_6822: f64 = f64::NAN;
        let mut i_2_9578: i64 = 0;
        let mut q_2_9579: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_9581: [f64; 8] = <[f64; 8]>::u();
        let mut a_3_9583: f64 = f64::NAN;
        let mut a_4_9584: f64 = f64::NAN;
        let mut a_5_9585: f64 = f64::NAN;
        let mut k_2_9586: f64 = f64::NAN;
        let mut k_3_9587: f64 = f64::NAN;
        n_6816 = i64f(m::floor((S_6806.d[3].get() * 2.4)));
        wet_6817 = ((((v_6810.get(5) > 0.3) || (v_6810.get(6) > 0.3)) || (v_6810.get(8) > 0.4)) || (v_6810.get(7) > 0.4));
        cp_6818 = ((if (S_6806.d[11].get() > 0.5) { (S_6806.d[11].get() - 0.8) } else { (S_6806.d[11].get() + 0.2) }) * 18.0);
        up_6819 = (1.0 - m::exp(((-dt_6807) * 2.4)));
        dn_6820 = (1.0 - m::exp(((-dt_6807) * 0.3)));
        up2_6821 = (1.0 - m::exp(((-dt_6807) * 2.2)));
        dn2_6822 = (1.0 - m::exp(((-dt_6807) * 0.6)));
        i_6811 = 0;;
        'l1: while (i_6811 < S_6806.FR_.r().len()) {
            if (i_6811 < self.g_FARR_6163.len()) {
                q_6812 = self.g_FARR_6163.get(i_6811);;
                a_6813 = S_6806.bm_.r().getf((((q_6812[1] - 2.0) * 128.0) + q_6812[0]));;
            } else {
                q_2_9579 = self.g_SPIRE_6164.get((i_6811 - self.g_FARR_6163.len()));;
                a_6813 = S_6806.bm_.r().getf((((30 * 128) as f64) + q_2_9579[0]));;
            }
            { let t0 = S_6806.FR_.get(); let t1 = i_6811; let t2 = t0.get(t1); let t3 = (t2 + ((a_6813 - S_6806.FR_.r().get(i_6811)) * (if (a_6813 > S_6806.FR_.r().get(i_6811)) { up2_6821 } else { dn2_6822 }))); t0.set(t1, t3);  };
            i_6811 = i_6811 + 1;
        }
        i_2_9578 = 0;;
        'l2: while (i_2_9578 < 34) {
            q_4_9581 = self.g_RD_6153.get(i_2_9578);;
            a_3_9583 = S_6806.bm_.r().getf((((62.min((i32f(((q_4_9581[1] * 0.55) + (q_4_9581[2] * 0.45))) | i32i(0))) * 128) as f64) + self.f_clamp_2_0(q_4_9581[0], 0, 127)));;
            a_4_9584 = m::min(1.0, (a_3_9583 * 1.15));;
            k_6815 = ((cp_6818 - (q_4_9581[4] * 1.25)) - (q_4_9581[0] * 0.006));;
            if ((k_6815 > 0.0) && (k_6815 < 2.4)) {
                k_2_9586 = (m::sin(((k_6815 / 2.4) * 3.141592653589793)) * 0.62);;
                if (k_2_9586 > a_4_9584) {
                    a_4_9584 = k_2_9586;;
                }
            }
            if ((wet_6817 && ((((n_6816 * 7) + ((i32i(n_6816) >> (2 & 31)) * 3)) % 34) == i_2_9578)) && (a_4_9584 < 0.6)) {
                a_4_9584 = 0.6;;
            }
            R_6814 = S_6806.R_.r().get(i_2_9578);;
            R_6814 = (R_6814 + ((a_4_9584 - R_6814) * (if (a_4_9584 > R_6814) { up_6819 } else { dn_6820 })));;
            S_6806.R_.r().set(i_2_9578, R_6814);;
            if (((i_2_9578 >= 21) && (R_6814 > 0.5)) && !(S_6806.up_.r().geti(i_2_9578) != 0)) {
                S_6806.up_.r().seti(i_2_9578, 1);;
                if (S_6806.d[17].get() < 0.4) {
                    k_3_9587 = q_4_9581[0];;
                    a_5_9585 = m::min(60.0, (if (i_2_9578 < 27) { m::max((q_4_9581[1] + 1.0), ((S_6806.sy_.r().getif(k_3_9587) + 1) as f64)) } else { ((if (i_2_9578 < 30) { 55 } else { 58 }) as f64) }));;
                    self.f_ring_932_0(&S_6806, (if (i_2_9578 < 30) { k_3_9587 } else { (k_3_9587 - 6.0) }), a_5_9585, 3.6, 13, &self.g_RCOL_6158.atf(q_4_9581[4]).get(1));
                }
                if (S_6806.cap_.r().get(i_2_9578) > 0.7) {
                    let _ = S_6806.cl_.r().push(Arr::<f64>::of(vec![((q_4_9581[0] + q_4_9581[5]) + (((if (q_4_9581[0] < 62.0) { 1 } else { (-1) }) as f64) * (q_4_9581[3] + 1.0))), q_4_9581[2], 1e-9, m::min(62.0, (q_4_9581[1] + 1.0)), 1e-9, -1.0]));
                    S_6806.sl_.r().seti(i_2_9578, 1);;
                }
            } else {
                if (R_6814 < 0.3) {
                    S_6806.up_.r().seti(i_2_9578, 0);;
                }
            }
            i_2_9578 = i_2_9578 + 1;
        }
    }

    fn f_patch_961(&self, x_6893: f64, y_6894: f64, S_6828: &R<S6>) -> f64 {
        let mut e_6895: f64 = f64::NAN;
        let mut u_6896: f64 = f64::NAN;
        let mut d_6897: f64 = f64::NAN;
        e_6895 = ((S_6828.gn_.r().get((i32i(i32i((i32f((y_6894 * 3.0)) & i32i(63))) << (8 & 31)) + (i32f((x_6893 + 256.0)) & i32i(255)))) - 0.5) * 12.0);
        u_6896 = ((((x_6893 + (S_6828.d[3].get() * 6.0)) + ((y_6894 - 44.0) * 1.2)) + e_6895) % 96.0);
        d_6897 = (if (u_6896 < 48.0) { (u_6896 - 6.0) } else { (90.0 - u_6896) });
        return (if (d_6897 < 0.0) { 0.0 } else { (if (d_6897 > 7.0) { 1.0 } else { (d_6897 / 7.0) }) });
    }

    fn f_farThings_945(&self, S_6720: &R<S6>, L_6721: &R<S11>, hz_6722: f64, hc_6723: &Arr<f64>, fa_6724: &Arr<f64>) {
        let mut i_6725: i64 = 0;
        let mut q_6726: [f64; 3] = <[f64; 3]>::u();
        let mut c_6727: Arr<f64> = <Arr<f64>>::u();
        let mut y_6728: f64 = f64::NAN;
        let mut R_6729: f64 = f64::NAN;
        let mut w_6730: f64 = f64::NAN;
        let mut x_6731: i64 = 0;
        let mut i_2_9534: i64 = 0;
        let mut q_3_9536: [f64; 4] = <[f64; 4]>::u();
        let mut R_3_9538: f64 = f64::NAN;
        let mut c_3_9540: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_4_9541: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9543: i64 = 0;
        i_6725 = 0;;
        'l1: while (i_6725 < self.g_SPIRE_6164.len()) {
            q_6726 = self.g_SPIRE_6164.get(i_6725);;
            R_6729 = S_6720.FR_.r().get((self.g_FARR_6163.len() + i_6725));;
            c_6727 = self.g_RCOL_6158.atf(vg(&([2.0, 3.0, 1.0, 0.0, 4.0]), i_6725)).get(1);;
            y_6728 = q_6726[1];;
            'l2: while (y_6728 < 37.0) {
                w_6730 = (if (y_6728 < (q_6726[1] + 2.0)) { q_6726[2] } else { (q_6726[2] + 1.0) });;
                x_6731 = 0;;
                'l3: while ((x_6731 as f64) < w_6730) {
                    self.f_px_20_0((q_6726[0] + (x_6731 as f64)), y_6728, &self.f_mix_4(&self.f_mix_4(&(if ((x_6731 as f64) == q_6726[2]) { self.f_mix_4(&fa_6724, &Arr::of(vec![60.0, 60.0, 128.0]), 0.24) } else { fa_6724.clone() }), &hc_6723, (hz_6722 * 0.85)), &c_6727, (((0.36 * (1.0 - hz_6722)) + 0.06) + (R_6729 * 0.6))), ((0.9 * (1.0 - (hz_6722 * 0.35))) + ((hz_6722 * 0.3) * R_6729)));
                    x_6731 = x_6731 + 1;
                }
                y_6728 = y_6728 + 1.0;
            }
            i_6725 = i_6725 + 1;
        }
        i_2_9534 = 0;;
        'l4: while (i_2_9534 < self.g_FARR_6163.len()) {
            'c4: {
                q_3_9536 = self.g_FARR_6163.get(i_2_9534);;
                if ((q_3_9536[1] - q_3_9536[2]) < (S_6720.gy_.r().getf(q_3_9536[0]) - 5.0)) {
                    break 'c4;
                }
                R_3_9538 = S_6720.FR_.r().get(i_2_9534);;
                c_3_9540 = self.g_RCOL_6158.getf(q_3_9536[3]);;
                c_4_9541 = self.f_mix_4(&self.f_mix_4(&Arr::<f64>::of(vec![((c_3_9540.at(0).get(0) * L_6721.m_.get()) + L_6721.a_.r().get(0)), ((c_3_9540.at(0).get(1) * L_6721.m_.get()) + L_6721.a_.r().get(1)), ((c_3_9540.at(0).get(2) * L_6721.m_.get()) + L_6721.a_.r().get(2))]), &hc_6723, (0.25 + (0.5 * hz_6722))), &c_3_9540.get(1), (R_3_9538 * 0.9));;
                y_3_9543 = 0;;
                'l5: while ((y_3_9543 as f64) <= q_3_9536[2]) {
                    self.f_px_20_0(q_3_9536[0], (q_3_9536[1] - (y_3_9543 as f64)), &c_4_9541, (if ((y_3_9543 as f64) == q_3_9536[2]) { 0.6 } else { 0.92 }));
                    y_3_9543 = y_3_9543 + 1;
                }
            }
            i_2_9534 = i_2_9534 + 1;
        }
    }

    fn f_groundRow_921(&self, S_6354: &R<S6>, c_6355: &R<S13>, patch_6356: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>, y_6357: i64) {
        let mut x_6358: i64 = 0;
        let mut i_6359: i64 = 0;
        let mut p_6360: i64 = 0;
        let mut q_6361: Arr<f64> = <Arr<f64>>::u();
        let mut F_6362: Ta<u8> = <Ta<u8>>::u();
        let mut SO_6363: Ta<f32> = <Ta<f32>>::u();
        let mut M_6364: Ta<u8> = <Ta<u8>>::u();
        let mut BM_6365: Ta<f32> = <Ta<f32>>::u();
        let mut gy_6366: Ta<f32> = <Ta<f32>>::u();
        let mut sy_6367: Ta<i16> = <Ta<i16>>::u();
        let mut nb_6368: Ta<f32> = <Ta<f32>>::u();
        let mut sn_6369: f64 = f64::NAN;
        let mut sl_6370: f64 = f64::NAN;
        let mut hc_6371: f64 = f64::NAN;
        let mut sh_6372: f64 = f64::NAN;
        let mut a_6373: f64 = f64::NAN;
        let mut bc_6374: Arr<f64> = <Arr<f64>>::u();
        let mut bs_6375: f64 = f64::NAN;
        let mut r_6376: f64 = f64::NAN;
        let mut g_6377: f64 = f64::NAN;
        let mut l_6378: f64 = f64::NAN;
        let mut b_6379: f64 = f64::NAN;
        let mut k_6380: f64 = f64::NAN;
        let mut s0_6381: f64 = f64::NAN;
        let mut wh_6382: Arr<f64> = <Arr<f64>>::u();
        let mut hs_6383: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9375: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9376: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9377: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9382: f64 = f64::NAN;
        let mut a_3_9383: f64 = f64::NAN;
        F_6362 = self.g_fb_5.clone();
        SO_6363 = S_6354.so_.get();
        M_6364 = S_6354.mp_.get();
        BM_6365 = S_6354.bm_.get();
        gy_6366 = S_6354.gy_.get();
        sy_6367 = S_6354.sy_.get();
        nb_6368 = S_6354.nb_.get();
        sn_6369 = c_6355.snow_.get();
        sl_6370 = c_6355.slu_.get();
        hc_6371 = c_6355.hail_.get();
        sh_6372 = c_6355.sh_.get();
        bc_6374 = c_6355.bc_.get();
        bs_6375 = c_6355.bs_.get();
        s0_6381 = c_6355.s0_.get();
        wh_6382 = c_6355.wh_.get();
        hs_6383 = c_6355.hs_.get();
        x_6358 = 0;;
        'l1: while (x_6358 < 128) {
            'c1: {
                if (((y_6357 as f64) < gy_6366.get(x_6358)) || ((y_6357 >= sy_6367.geti(x_6358)) && ((y_6357 as f64) < nb_6368.get(x_6358)))) {
                    break 'c1;
                }
                p_6360 = (((if ((y_6357 - 31) < 28) { (y_6357 - 31) } else { (y_6357 - 36) }) * 128) + x_6358);;
                if (p_6360 >= 3584) {
                    p_6360 = (p_6360 - 640);;
                }
                i_6359 = (((y_6357 * 128) + x_6358) * 3);;
                k_6380 = (if ((y_6357 as f64) >= nb_6368.get(x_6358)) { 0.42 } else { (((y_6357 as f64) - gy_6366.get(x_6358)) * 0.045) });;
                b_6379 = (if (sh_6372 > 0.02) { ((patch_6356.f())(self, (x_6358 as f64), (y_6357 as f64)) * sh_6372) } else { 0.0 });;
                q_6361 = (if (M_6364.geti(p_6360) == 1) { c_6355.lt_.get() } else { (if (M_6364.geti(p_6360) == 2) { c_6355.dp_.get() } else { c_6355.gl_.get() }) });;
                r_6376 = (q_6361.get(0) + ((c_6355.gd_.r().get(0) - q_6361.get(0)) * k_6380));;
                g_6377 = (q_6361.get(1) + ((c_6355.gd_.r().get(1) - q_6361.get(1)) * k_6380));;
                l_6378 = (q_6361.get(2) + ((c_6355.gd_.r().get(2) - q_6361.get(2)) * k_6380));;
                a_6373 = SO_6363.get(p_6360);;
                if ((sl_6370 > 0.02) && (a_6373 < (sl_6370 * 0.6))) {
                    q_2_9375 = (if (a_6373 < (sl_6370 * 0.42)) { c_6355.s1_.get() } else { c_6355.s2_.get() });;
                    r_6376 = q_2_9375.get(0);;
                    g_6377 = q_2_9375.get(1);;
                    l_6378 = q_2_9375.get(2);;
                }
                if ((hc_6371 > 0.02) && (a_6373 < (hc_6371 * 0.62))) {
                    if tr(hc_6371) {
                        q_3_9376 = (if (S_6354.ht_.r().get((i32i(((x_6358 * 13) + (y_6357 * 77))) & i32i(1023))) > 0.42) { wh_6382.clone() } else { hs_6383.clone() });;
                        r_6376 = q_3_9376.get(0);;
                        g_6377 = q_3_9376.get(1);;
                        l_6378 = q_3_9376.get(2);;
                    }
                }
                if ((sn_6369 > 0.01) && (a_6373 < ((sn_6369 * 1.2) - 0.06))) {
                    q_4_9377 = (if (M_6364.geti(p_6360) == 2) { c_6355.w2_.get() } else { c_6355.w1_.get() });;
                    r_6376 = q_4_9377.get(0);;
                    g_6377 = q_4_9377.get(1);;
                    l_6378 = q_4_9377.get(2);;
                }
                if (((y_6357 - sy_6367.geti(x_6358)) == (-1)) && (sn_6369 < 0.5)) {
                    r_6376 = (r_6376 * 0.86);;
                    g_6377 = (g_6377 * 0.86);;
                    l_6378 = (l_6378 * 0.94);;
                }
                if (b_6379 > 0.01) {
                    a_2_9382 = (1.0 - ((0.34 * b_6379) * s0_6381));;
                    r_6376 = (r_6376 * a_2_9382);;
                    g_6377 = (g_6377 * (1.0 - ((0.3 * b_6379) * s0_6381)));;
                    l_6378 = (l_6378 * (1.0 - ((0.14 * b_6379) * s0_6381)));;
                }
                a_3_9383 = BM_6365.get(((y_6357 * 128) + x_6358));;
                if (a_3_9383 > 0.004) {
                    a_3_9383 = (a_3_9383 * bs_6375);;
                    r_6376 = (r_6376 + ((bc_6374.get(0) - r_6376) * a_3_9383));;
                    g_6377 = (g_6377 + ((bc_6374.get(1) - g_6377) * a_3_9383));;
                    l_6378 = (l_6378 + ((bc_6374.get(2) - l_6378) * a_3_9383));;
                }
                F_6362.set(i_6359, r_6376);;
                F_6362.set((i_6359 + 1), g_6377);;
                F_6362.set((i_6359 + 2), l_6378);;
            }
            x_6358 = x_6358 + 1;
        }
    }

    fn f_groundPx_920(&self, S_6350: &R<S6>, c_6351: &R<S13>, patch_6352: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>) {
        let mut y_6353: i64 = 0;
        y_6353 = 31;
        'l1: while (y_6353 < 64) {
            self.f_groundRow_921(&S_6350, &c_6351, &patch_6352, y_6353);
            y_6353 = y_6353 + 1;
        }
    }

    fn f_lt_943(&self, h_6691: &Arr<f64>, m_6679: f64, a_6680: &Arr<f64>) -> Arr<f64> {
        let mut c_6692: Arr<f64> = <Arr<f64>>::u();
        c_6692 = self.f_C_1(&h_6691);
        return Arr::<f64>::of(vec![m::min(255.0, ((c_6692.get(0) * m_6679) + a_6680.get(0))), m::min(255.0, ((c_6692.get(1) * m_6679) + a_6680.get(1))), m::min(255.0, ((c_6692.get(2) * m_6679) + a_6680.get(2)))]);
    }

    fn f_px_20_2(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7013: i64 = 0;
        let mut y_2_7014: i64 = 0;
        let mut c_2_7015: Arr<f64> = <Arr<f64>>::u();
        x_2_7013 = x_367;;
        y_2_7014 = y_368;;
        if (((((x_2_7013 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7013 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7014 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7014 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7015 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7014 * 128) + x_2_7013) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7015.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7015.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7015.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7015.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7015.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7015.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7013: i64 = 0;
        let mut y_2_7014: i64 = 0;
        let mut c_2_7015: Arr<f64> = <Arr<f64>>::u();
        x_2_7013 = i64f(m::floor(x_367));;
        y_2_7014 = i64f(m::floor(y_368));;
        if (((((x_2_7013 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7013 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7014 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7014 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7015 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7014 * 128) + x_2_7013) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7015.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7015.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7015.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7015.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7015.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7015.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_dish_944(&self, S_6693: &R<S6>, L_6694: &R<S11>, lt_6695: &FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>, snow_6696: f64) {
        let mut yaw_6697: f64 = f64::NAN;
        let mut pit_6698: f64 = f64::NAN;
        let mut nx_6699: f64 = f64::NAN;
        let mut ny_6700: f64 = f64::NAN;
        let mut nz_6701: f64 = f64::NAN;
        let mut R_6702: f64 = f64::NAN;
        let mut cx_6703: i64 = 0;
        let mut cy_6704: f64 = f64::NAN;
        let mut x_6705: i64 = 0;
        let mut y_6706: i64 = 0;
        let mut k_6707: i64 = 0;
        let mut X_6708: f64 = f64::NAN;
        let mut Y_6709: f64 = f64::NAN;
        let mut z_6710: f64 = f64::NAN;
        let mut q_6711: f64 = f64::NAN;
        let mut n_6712: i64 = 0;
        let mut r_6713: f64 = f64::NAN;
        let mut g_6714: f64 = f64::NAN;
        let mut b_6715: f64 = f64::NAN;
        let mut c_6716: Arr<f64> = <Arr<f64>>::u();
        let mut pl_6717: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_6718: f64 = f64::NAN;
        let mut rr_6719: f64 = f64::NAN;
        let mut k_3_9524: i64 = 0;
        let mut z_2_9527: f64 = f64::NAN;
        let mut c_3_9532: Arr<f64> = <Arr<f64>>::u();
        yaw_6697 = ((S_6693.d[13].get() * (1.0 - S_6693.v_.r().get(11))) - (0.95 * S_6693.v_.r().get(11)));
        pit_6698 = ((-0.5) + (0.2 * S_6693.v_.r().get(11)));
        nx_6699 = (m::sin(yaw_6697) * m::cos(pit_6698));
        ny_6700 = m::sin(pit_6698);
        nz_6701 = (m::cos(yaw_6697) * m::cos(pit_6698));
        R_6702 = 5.6;
        cx_6703 = 99;
        cy_6704 = 20.5;
        pl_6717 = Arr::<Arr<f64>>::of(vec![(lt_6695.f())(self, &(Arr::of(vec![92.0, 104.0, 176.0]))), (lt_6695.f())(self, &(Arr::of(vec![255.0, 132.0, 100.0]))), (lt_6695.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0]))), (lt_6695.f())(self, &(Arr::of(vec![220.0, 220.0, 244.0]))), (lt_6695.f())(self, &(Arr::of(vec![168.0, 176.0, 224.0])))]);
        y_6706 = 13;;
        'l1: while (y_6706 < 29) {
            x_6705 = 91;;
            'l2: while (x_6705 < 108) {
                n_6712 = 0;;
                r_6713 = { let a_ = { let a_ = 0.0; b_6715 = a_; a_ }; g_6714 = a_; a_ };;
                k_6707 = 0;;
                'l3: while (k_6707 < 4) {
                    'c3: {
                        X_6708 = ((((x_6705 as f64) + 0.25) + (((i32i(k_6707) & i32i(1)) as f64) * 0.5)) - (cx_6703 as f64));;
                        Y_6709 = ((((y_6706 as f64) + 0.25) + (((i32i(k_6707) >> (1 & 31)) as f64) * 0.5)) - cy_6704);;
                        z_6710 = ((-((nx_6699 * X_6708) + (ny_6700 * Y_6709))) / nz_6701);;
                        rr_6719 = (((X_6708 * X_6708) + (Y_6709 * Y_6709)) + (z_6710 * z_6710));;
                        if (rr_6719 <= (R_6702 * R_6702)) {
                            u_6718 = ((((((-nx_6699) * X_6708) * 0.9) + (Y_6709 * 0.75)) + 0.4) / R_6702);;
                            c_6716 = (if (rr_6719 > 24.0) { pl_6717.get(1) } else { (if ((snow_6696 > 0.3) && (Y_6709 > 2.2)) { L_6694.sc_.get() } else { (if (u_6718 > 0.3) { pl_6717.get(2) } else { (if (u_6718 > (-0.2)) { pl_6717.get(3) } else { pl_6717.get(4) }) }) }) });;
                        } else {
                            q_6711 = 1.9;;
                            X_6708 = (X_6708 + (nx_6699 * q_6711));;
                            Y_6709 = (Y_6709 + (ny_6700 * q_6711));;
                            z_2_9527 = ((-((nx_6699 * X_6708) + (ny_6700 * Y_6709))) / nz_6701);;
                            if ((((X_6708 * X_6708) + (Y_6709 * Y_6709)) + (z_2_9527 * z_2_9527)) > 17.0) {
                                break 'c3;
                            }
                            c_6716 = pl_6717.get(0);;
                        }
                        n_6712 = n_6712 + 1;
                        r_6713 = (r_6713 + c_6716.get(0));;
                        g_6714 = (g_6714 + c_6716.get(1));;
                        b_6715 = (b_6715 + c_6716.get(2));;
                    }
                    k_6707 = k_6707 + 1;
                }
                if (n_6712 != 0) {
                    self.f_px_20_1(x_6705, y_6706, &Arr::<f64>::of(vec![(r_6713 / (n_6712 as f64)), (g_6714 / (n_6712 as f64)), (b_6715 / (n_6712 as f64))]), ((n_6712 as f64) / 4.0));
                }
                x_6705 = x_6705 + 1;
            }
            y_6706 = y_6706 + 1;
        }
        c_3_9532 = (lt_6695.f())(self, &(Arr::of(vec![152.0, 160.0, 216.0])));;
        k_3_9524 = 1;;
        'l4: while (k_3_9524 <= 5) {
            self.f_px_20_0(((cx_6703 as f64) + (nx_6699 * (k_3_9524 as f64))), (cy_6704 + (ny_6700 * (k_3_9524 as f64))), &c_3_9532, 0.9);
            k_3_9524 = k_3_9524 + 1;
        }
        self.f_px_20_3(((cx_6703 as f64) + (nx_6699 * 5.6)), (cy_6704 + (ny_6700 * 5.6)), &Arr::of(vec![255.0, 208.0, 88.0]), 1);
    }

    fn f_soft_930(&self, cx_6556: f64, cy_6557: f64, rx_6558: f64, ry_6559: f64, c_6560: &Arr<f64>, a_6561: f64) {
        let mut x_6562: i64 = 0;
        let mut y_6563: i64 = 0;
        let mut u_6564: f64 = f64::NAN;
        let mut d_6565: f64 = f64::NAN;
        let mut i_6566: i64 = 0;
        let mut F_6567: Ta<u8> = <Ta<u8>>::u();
        let mut y1_6568: i64 = 0;
        let mut d_2_9464: f64 = f64::NAN;
        F_6567 = self.g_fb_5.clone();
        y1_6568 = (64 - 1).min((i32f((cy_6557 + ry_6559)) | i32i(0)));
        if (a_6561 < 0.02) {
            return;
        }
        y_6563 = 0.max(i64f(m::ceil((cy_6557 - ry_6559))));;
        'l1: while (y_6563 <= y1_6568) {
            u_6564 = (((y_6563 as f64) - cy_6557) / ry_6559);;
            u_6564 = (u_6564 * u_6564);;
            x_6562 = 0.max(i64f(m::ceil((cx_6556 - rx_6558))));;
            'l2: while ((x_6562 < 128) && ((x_6562 as f64) <= (cx_6556 + rx_6558))) {
                'c2: {
                    d_6565 = (((x_6562 as f64) - cx_6556) / rx_6558);;
                    d_2_9464 = ((1.0 - u_6564) - (d_6565 * d_6565));;
                    if (d_2_9464 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9464 = (d_2_9464 * a_6561);;
                    i_6566 = (((y_6563 * 128) + x_6562) * 3);;
                    { let t0 = i_6566; let t1 = F_6567.geti(t0); let t2 = ((t1 as f64) + ((c_6560.get(0) - (F_6567.geti(i_6566) as f64)) * d_2_9464)); F_6567.set(t0, t2);  };
                    { let t3 = (i_6566 + 1); let t4 = F_6567.geti(t3); let t5 = ((t4 as f64) + ((c_6560.get(1) - (F_6567.geti((i_6566 + 1)) as f64)) * d_2_9464)); F_6567.set(t3, t5);  };
                    { let t6 = (i_6566 + 2); let t7 = F_6567.geti(t6); let t8 = ((t7 as f64) + ((c_6560.get(2) - (F_6567.geti((i_6566 + 2)) as f64)) * d_2_9464)); F_6567.set(t6, t8);  };
                }
                x_6562 = x_6562 + 1;
            }
            y_6563 = y_6563 + 1;
        }
    }

    fn f_obs_942(&self, S_6673: &R<S6>, L_6674: &R<S11>, dark_6675: f64, lamp_6676: f64, snow_6677: f64, ice_6678: f64) {
        let mut m_6679: f64 = f64::NAN;
        let mut a_6680: Arr<f64> = <Arr<f64>>::u();
        let mut x_6682: i64 = 0;
        let mut y_6683: i64 = 0;
        let mut wl_6685: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6686: Arr<f64> = <Arr<f64>>::u();
        let mut rf_6687: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6688: Arr<f64> = <Arr<f64>>::u();
        let mut st_6689: Arr<f64> = <Arr<f64>>::u();
        let mut wn_6690: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9514: i64 = 0;
        let mut x_4_9516: i64 = 0;
        m_6679 = L_6674.m_.get();
        a_6680 = L_6674.a_.get();
        wl_6685 = self.f_lt_943(&Arr::of(vec![92.0, 136.0, 220.0]), m_6679, &a_6680);
        wd_6686 = self.f_lt_943(&Arr::of(vec![68.0, 100.0, 180.0]), m_6679, &a_6680);
        rf_6687 = self.f_lt_943(&Arr::of(vec![255.0, 240.0, 220.0]), m_6679, &a_6680);
        rd_6688 = self.f_lt_943(&Arr::of(vec![240.0, 124.0, 92.0]), m_6679, &a_6680);
        st_6689 = self.f_lt_943(&Arr::of(vec![124.0, 136.0, 196.0]), m_6679, &a_6680);
        wn_6690 = self.f_mix_4(&self.f_lt_943(&Arr::of(vec![56.0, 80.0, 140.0]), m_6679, &a_6680), &Arr::of(vec![255.0, 208.0, 112.0]), (lamp_6676 * (0.35 + (0.65 * dark_6675))));
        self.f_rect_23(85, 28, 9, 6, &wl_6685, 1.0);
        self.f_rect_23(92, 28, 2, 6, &wd_6686, 1.0);
        self.f_rect_23(84, 27, 11, 1, &rf_6687, 1.0);
        self.f_rect_23(86, 24, 4, 3, &self.f_lt_943(&Arr::of(vec![236.0, 224.0, 208.0]), m_6679, &a_6680), 1.0);
        self.f_rect_23(89, 24, 1, 3, &self.f_lt_943(&Arr::of(vec![200.0, 184.0, 192.0]), m_6679, &a_6680), 1.0);
        self.f_rect_23(85, 23, 6, 1, &rd_6688, 1.0);
        self.f_rect_23(86, 30, 3, 2, &wn_6690, 1.0);
        self.f_rect_23(90, 30, 2, 4, &rd_6688, 1.0);
        self.f_rect_23(98, 25, 2, 9, &st_6689, 1.0);
        self.f_rect_23(97, 32, 4, 2, &wd_6686, 1.0);
        if (snow_6677 > 0.05) {
            x_6682 = 84;;
            'l1: while (x_6682 < 95) {
                if (self.f_hsh_84_1(((x_6682 as f64) * 1.3)) < (snow_6677 * 1.2)) {
                    self.f_px_20_2(x_6682, 26, &L_6674.sc_.get(), 1);
                }
                x_6682 = x_6682 + 1;
            }
            x_2_9514 = 85;;
            'l2: while (x_2_9514 < 91) {
                if (self.f_hsh_84_1(((x_2_9514 as f64) * 1.9)) < (snow_6677 * 1.2)) {
                    self.f_px_20_2(x_2_9514, 22, &L_6674.sc_.get(), 1);
                }
                x_2_9514 = x_2_9514 + 1;
            }
        }
        if (ice_6678 > 0.2) {
            x_4_9516 = 85;;
            'l3: while (x_4_9516 < 94) {
                y_6683 = 0;;
                'l4: while ((y_6683 as f64) < (ice_6678 * (1.0 + (2.0 * self.f_hsh_84_0(x_4_9516))))) {
                    self.f_px_20_1(x_4_9516, (28 + y_6683), &Arr::of(vec![240.0, 252.0, 255.0]), 0.8);
                    y_6683 = y_6683 + 1;
                }
                x_4_9516 = (x_4_9516 + 2);;
            }
        }
        self.f_dish_944(&S_6673, &L_6674, &{ let m_6679 = m_6679.clone(); let a_6680 = a_6680.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { w_.f_lt_943(a0_, m_6679, &a_6680) }); FnV::of(r_) }, snow_6677);
        if ((lamp_6676 > 0.05) && (dark_6675 > 0.05)) {
            self.f_glow_620_0(87, 30, 7, &Arr::of(vec![255.0, 192.0, 96.0]), ((0.42 * lamp_6676) * dark_6675));
            self.f_soft_930(87.0, 35.5, 7.0, 1.8, &self.f_C_1(&Arr::of(vec![255.0, 192.0, 96.0])), ((0.4 * lamp_6676) * dark_6675));
        }
    }

    fn f_mistPx_919(&self, T_6333: &Ta<f32>, col_6334: &Arr<f64>, al_6335: &Ta<f32>, y0_6336: i64, y1_6337: i64, off_6338: i64, bm_6339: &Ta<f32>, bk_6340: f64) {
        let mut x_6341: i64 = 0;
        let mut y_6342: i64 = 0;
        let mut i_6343: i64 = 0;
        let mut a_6344: f64 = f64::NAN;
        let mut n_6345: f64 = f64::NAN;
        let mut F_6346: Ta<u8> = <Ta<u8>>::u();
        let mut c0_6347: f64 = f64::NAN;
        let mut c1_6348: f64 = f64::NAN;
        let mut c2_6349: f64 = f64::NAN;
        let mut n_2_9367: f64 = f64::NAN;
        F_6346 = self.g_fb_5.clone();
        c0_6347 = col_6334.get(0);
        c1_6348 = col_6334.get(1);
        c2_6349 = col_6334.get(2);
        y_6342 = y0_6336;;
        'l1: while (y_6342 < y1_6337) {
            'c1: {
                if (al_6335.get(y_6342) < 0.01) {
                    break 'c1;
                }
                x_6341 = 0;;
                'l2: while (x_6341 < 128) {
                    n_6345 = T_6333.get((i32i(i32i((i32i((y_6342 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6341 + off_6338) + y_6342)) & i32i(255))));;
                    a_6344 = (al_6335.get(y_6342) * (if (n_6345 > 0.6) { 1.1 } else { (if (n_6345 > 0.4) { 0.92 } else { 0.7 }) }));;
                    if (a_6344 > 1.0) {
                        a_6344 = 1.0;;
                    }
                    i_6343 = (((y_6342 * 128) + x_6341) * 3);;
                    n_2_9367 = (bm_6339.get(((y_6342 * 128) + x_6341)) * bk_6340);;
                    { let t0 = i_6343; let t1 = F_6346.geti(t0); let t2 = ((t1 as f64) + ((m::min(255.0, (c0_6347 + n_2_9367)) - (F_6346.geti(i_6343) as f64)) * a_6344)); F_6346.set(t0, t2);  };
                    { let t3 = (i_6343 + 1); let t4 = F_6346.geti(t3); let t5 = ((t4 as f64) + ((m::min(255.0, (c1_6348 + n_2_9367)) - (F_6346.geti((i_6343 + 1)) as f64)) * a_6344)); F_6346.set(t3, t5);  };
                    { let t6 = (i_6343 + 2); let t7 = F_6346.geti(t6); let t8 = ((t7 as f64) + ((m::min(255.0, (c2_6349 + n_2_9367)) - (F_6346.geti((i_6343 + 2)) as f64)) * a_6344)); F_6346.set(t6, t8);  };
                    x_6341 = x_6341 + 1;
                }
            }
            y_6342 = y_6342 + 1;
        }
    }

    fn f_bands_924(&self, q_6425: [f64; 8], c_6426: &R<S14>, li_6427: f64, hz_6428: f64) {
        let l_g_TB_6177 = self.g_TB_6177.sl();
        let mut K_6429: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6430: Arr<f64> = <Arr<f64>>::u();
        let mut A_6431: Arr<f64> = <Arr<f64>>::u();
        let mut E_6432: Arr<f64> = <Arr<f64>>::u();
        let mut z_6433: i64 = 0;
        let mut i_6434: i64 = 0;
        let mut k_6435: bool = false;
        let mut v_6436: f64 = f64::NAN;
        let mut m_6437: f64 = f64::NAN;
        let mut left_6438: bool = false;
        let mut wi_6439: f64 = f64::NAN;
        let mut v_2_9410: f64 = f64::NAN;
        K_6429 = self.g_RCOL_6158.getf(q_6425[4]);
        B_6430 = K_6429.get(0);
        A_6431 = K_6429.get(1);
        E_6432 = K_6429.get(2);
        m_6437 = ((c_6426.m_.get() * (0.94 + (0.12 * li_6427))) + c_6426.sl_.get());
        left_6438 = (q_6425[0] < 62.0);
        wi_6439 = (c_6426.wi_.get() * (0.35 + (0.65 * li_6427)));
        z_6433 = 0;;
        'l1: while (z_6433 < 8) {
            i_6434 = 0;;
            'l2: while (i_6434 < 3) {
                v_6436 = (B_6430.get(i_6434) + ((A_6431.get(i_6434) - B_6430.get(i_6434)) * vg(&self.g_PA_6159, z_6433)));;
                v_6436 = (v_6436 + ((E_6432.get(i_6434) - v_6436) * vg(&self.g_PE_6161, z_6433)));;
                v_2_9410 = ((v_6436 * m_6437) + c_6426.a_.r().get(i_6434));;
                v_2_9410 = (v_2_9410 + (((255.0 - v_2_9410) * vg(&self.g_PW_6160, z_6433)) * (0.5 + (0.5 * li_6427))));;
                k_6435 = (if left_6438 { (z_6433 > 5) } else { (z_6433 < 2) });;
                if k_6435 {
                    v_2_9410 = (v_2_9410 + ((c_6426.wc_.r().get(i_6434) - v_2_9410) * wi_6439));;
                }
                v_2_9410 = (v_2_9410 + ((c_6426.hc_.r().get(i_6434) - v_2_9410) * hz_6428));;
                l_g_TB_6177.set(((z_6433 * 3) + i_6434), v_2_9410);;
                i_6434 = i_6434 + 1;
            }
            z_6433 = z_6433 + 1;
        }
    }

    fn f_stalkRow_926(&self, S_6469: &R<S6>, q_6470: [f64; 8], n_6471: i64, c_6472: &R<S14>, cx_6473: f64, w_6474: f64, y_6475: i64, ys_6476: f64, op_6477: f64, g_6478: i64, kb_6479: f64, kr_6480: f64, mir_6481: i64) {
        let mut F_6482: Ta<u8> = <Ta<u8>>::u();
        let mut G_6483: Ta<u8> = <Ta<u8>>::u();
        let mut T_6484: Ta<f64> = <Ta<f64>>::u();
        let mut K_6485: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut B_6486: Arr<f64> = <Arr<f64>>::u();
        let mut A_6487: Arr<f64> = <Arr<f64>>::u();
        let mut b_6488: f64 = f64::NAN;
        let mut t_6489: f64 = f64::NAN;
        let mut hw_6490: f64 = f64::NAN;
        let mut h_6491: f64 = f64::NAN;
        let mut big_6492: bool = false;
        let mut mh_6493: f64 = f64::NAN;
        let mut sl_6494: f64 = f64::NAN;
        let mut x0_6495: i64 = 0;
        let mut x1_6496: i64 = 0;
        let mut x_6497: i64 = 0;
        let mut s_6498: f64 = f64::NAN;
        let mut cv_6499: f64 = f64::NAN;
        let mut e_6500: f64 = f64::NAN;
        let mut yc_6501: f64 = f64::NAN;
        let mut i_6502: i64 = 0;
        let mut j_6503: i64 = 0;
        let mut z_6504: i64 = 0;
        let mut k_6505: f64 = f64::NAN;
        let mut r_6506: f64 = f64::NAN;
        let mut v_6507: f64 = f64::NAN;
        let mut l_6508: f64 = f64::NAN;
        let mut ub_6509: f64 = f64::NAN;
        let mut lv_6510: f64 = f64::NAN;
        let mut wat_6511: bool = false;
        let mut hl_6512: f64 = f64::NAN;
        let mut fr_6513: f64 = f64::NAN;
        let mut wt_6514: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6515: Arr<f64> = <Arr<f64>>::u();
        let mut hs_6516: Arr<f64> = <Arr<f64>>::u();
        let mut iw_6517: f64 = f64::NAN;
        let mut pg_6518: f64 = f64::NAN;
        let mut k_3_9427: f64 = f64::NAN;
        let mut k_4_9428: f64 = f64::NAN;
        let mut k_5_9429: f64 = f64::NAN;
        let mut k_6_9430: f64 = f64::NAN;
        let mut k_7_9431: f64 = f64::NAN;
        let mut k_8_9432: f64 = f64::NAN;
        let mut i_2_9433: f64 = f64::NAN;
        let mut r_2_9435: f64 = f64::NAN;
        let mut v_2_9437: f64 = f64::NAN;
        let mut l_2_9439: f64 = f64::NAN;
        let mut j_2_9441: i64 = 0;
        let mut j_3_9442: i64 = 0;
        let mut j_5_9444: i64 = 0;
        let mut j_6_9445: f64 = f64::NAN;
        F_6482 = self.g_fb_5.clone();
        G_6483 = S_6469.bg_.get();
        T_6484 = self.g_TB_6177.clone();
        K_6485 = self.g_RCOL_6158.getf(q_6470[4]);
        B_6486 = K_6485.get(0);
        A_6487 = K_6485.get(1);
        b_6488 = q_6470[1];
        t_6489 = q_6470[2];
        hw_6490 = q_6470[3];
        h_6491 = (b_6488 - t_6489);
        big_6492 = (hw_6490 > 1.85);
        mh_6493 = (if big_6492 { (hw_6490 * 0.44) } else { 0.3 });
        sl_6494 = (q_6470[7] * hw_6490);
        x0_6495 = 0.max(i64f(m::ceil(((cx_6473 - w_6474) - 0.5))));
        x1_6496 = 127.min(i64f(m::floor(((cx_6473 + w_6474) + 0.5))));
        ub_6509 = (b_6488 - (y_6475 as f64));
        lv_6510 = ((h_6491 * S_6469.lv2_.r().get(n_6471)) * 0.92);
        wat_6511 = ((lv_6510 > 0.3) && (ub_6509 < lv_6510));
        hl_6512 = ((h_6491 * c_6472.hl_.get()) * (0.35 + (0.5 * S_6469.h1_.r().get(n_6471))));
        fr_6513 = c_6472.fr_.get();
        wt_6514 = c_6472.wt_.get();
        wh_6515 = c_6472.wh_.get();
        hs_6516 = c_6472.hs_.get();
        iw_6517 = (1.0 / w_6474);
        pg_6518 = (if big_6492 { 0.5 } else { 0.55 });
        x_6497 = x0_6495;;
        'l1: while (x_6497 <= x1_6496) {
            'c1: {
                cv_6499 = (if ((x_6497 as f64) > cx_6473) { (((w_6474 + 0.5) - (x_6497 as f64)) + cx_6473) } else { (((w_6474 + 0.5) + (x_6497 as f64)) - cx_6473) });;
                if (cv_6499 <= 0.0) {
                    break 'c1;
                }
                if (cv_6499 > 1.0) {
                    cv_6499 = 1.0;;
                }
                s_6498 = (((x_6497 as f64) - cx_6473) * iw_6517);;
                if (s_6498 > 1.0) {
                    s_6498 = 1.0;;
                } else {
                    if (s_6498 < -1.0) {
                        s_6498 = -1.0;;
                    }
                }
                z_6504 = (i32f(((s_6498 + 1.0) * 3.999)) | i32i(0));;
                e_6500 = vg(&self.g_EZ_6178, z_6504);;
                if (g_6478 > 1) {
                    e_6500 = m::sqrt((1.0 - (s_6498 * s_6498)));;
                    yc_6501 = (t_6489 + (sl_6494 * s_6498));;
                    k_6505 = (((y_6475 as f64) - (yc_6501 - (mh_6493 * e_6500))) + 0.5);;
                    if (k_6505 <= 0.0) {
                        break 'c1;
                    }
                    if (k_6505 < 1.0) {
                        cv_6499 = (cv_6499 * k_6505);;
                    }
                }
                i_6502 = (z_6504 * 3);;
                r_6506 = T_6484.get(i_6502);;
                v_6507 = T_6484.get((i_6502 + 1));;
                l_6508 = T_6484.get((i_6502 + 2));;
                if !(mir_6481 != 0) {
                    k_3_9427 = (vg(&self.g_PG_6162, z_6504) * pg_6518);;
                    j_6503 = (i32f(((cx_6473 - ((s_6498 * w_6474) * 2.7)) + 0.5)) | i32i(0));;
                    j_2_9441 = (if (j_6503 < 0) { 0 } else { (if (j_6503 > 125) { 125 } else { j_6503 }) });;
                    j_3_9442 = (((y_6475 * 128) + j_2_9441) * 3);;
                    if big_6492 {
                        r_6506 = (r_6506 + (((((G_6483.geti(j_3_9442) + G_6483.geti((j_3_9442 + 6))) as f64) - r_6506) - r_6506) * k_3_9427));;
                        v_6507 = (v_6507 + (((((G_6483.geti((j_3_9442 + 1)) + G_6483.geti((j_3_9442 + 7))) as f64) - v_6507) - v_6507) * k_3_9427));;
                        l_6508 = (l_6508 + (((((G_6483.geti((j_3_9442 + 2)) + G_6483.geti((j_3_9442 + 8))) as f64) - l_6508) - l_6508) * k_3_9427));;
                    } else {
                        r_6506 = (r_6506 + (((G_6483.geti(j_3_9442) as f64) - r_6506) * k_3_9427));;
                        v_6507 = (v_6507 + (((G_6483.geti((j_3_9442 + 1)) as f64) - v_6507) * k_3_9427));;
                        l_6508 = (l_6508 + (((G_6483.geti((j_3_9442 + 2)) as f64) - l_6508) * k_3_9427));;
                    }
                }
                if (g_6478 > 0) {
                    if ((g_6478 > 1) && ((y_6475 as f64) < ((yc_6501 + (mh_6493 * e_6500)) - 0.2))) {
                        if (big_6492 && ((y_6475 as f64) >= (yc_6501 - ((mh_6493 * e_6500) * 0.35)))) {
                            r_6506 = (r_6506 * 0.62);;
                            v_6507 = (v_6507 * 0.62);;
                            l_6508 = (l_6508 * 0.72);;
                        } else {
                            r_6506 = (r_6506 + ((255.0 - r_6506) * 0.42));;
                            v_6507 = (v_6507 + ((255.0 - v_6507) * 0.42));;
                            l_6508 = (l_6508 + ((255.0 - l_6508) * 0.42));;
                        }
                    } else {
                        if (((i32i(g_6478) & i32i(1)) != 0) && ((m::abs(((((y_6475 as f64) - b_6488) + (h_6491 * 0.3)) - (mh_6493 * e_6500))) < 0.5) || (m::abs(((((y_6475 as f64) - b_6488) + (h_6491 * 0.68)) - (mh_6493 * e_6500))) < 0.5))) {
                            r_6506 = (r_6506 + ((255.0 - r_6506) * 0.36));;
                            v_6507 = (v_6507 + ((255.0 - v_6507) * 0.36));;
                            l_6508 = (l_6508 + ((255.0 - l_6508) * 0.36));;
                        }
                    }
                }
                if wat_6511 {
                    if (ub_6509 > (lv_6510 - 1.1)) {
                        r_6506 = wt_6514.get(0);;
                        v_6507 = wt_6514.get(1);;
                        l_6508 = wt_6514.get(2);;
                    } else {
                        k_4_9428 = (if (z_6504 > 5) { 0.3 } else { (if (q_6470[4] == 0.0) { 0.26 } else { 0.44 }) });;
                        r_6506 = (r_6506 + (((wt_6514.get(0) * 0.8) - r_6506) * k_4_9428));;
                        v_6507 = (v_6507 + (((wt_6514.get(1) * 0.84) - v_6507) * k_4_9428));;
                        l_6508 = (l_6508 + ((wt_6514.get(2) - l_6508) * k_4_9428));;
                    }
                }
                if ((((hl_6512 > 0.3) && (ub_6509 < (hl_6512 + (e_6500 * 1.5)))) && (z_6504 > 0)) && (z_6504 < 7)) {
                    j_5_9444 = (i32f(ub_6509) >> (1 & 31));;
                    k_5_9429 = S_6469.ht_.r().get((i32i(((((i32f(((((x_6497 as f64) - q_6470[0]) + 40.0) + ((i32i(j_5_9444) & i32i(1)) as f64))) >> (1 & 31)) * 37) + (j_5_9444 * 113)) + (n_6471 * 7))) & i32i(1023)));;
                    if (k_5_9429 > 0.62) {
                        r_6506 = (r_6506 + ((wh_6515.get(0) - r_6506) * 0.95));;
                        v_6507 = (v_6507 + ((wh_6515.get(1) - v_6507) * 0.95));;
                        l_6508 = (l_6508 + ((wh_6515.get(2) - l_6508) * 0.95));;
                    } else {
                        k_6_9430 = (if (k_5_9429 > 0.3) { 0.78 } else { 0.5 });;
                        r_6506 = (r_6506 + ((hs_6516.get(0) - r_6506) * k_6_9430));;
                        v_6507 = (v_6507 + ((hs_6516.get(1) - v_6507) * k_6_9430));;
                        l_6508 = (l_6508 + ((hs_6516.get(2) - l_6508) * k_6_9430));;
                    }
                }
                if (kb_6479 > 0.01) {
                    k_7_9431 = (kb_6479 * e_6500);;
                    r_6506 = (r_6506 + ((A_6487.get(0) - r_6506) * k_7_9431));;
                    v_6507 = (v_6507 + ((A_6487.get(1) - v_6507) * k_7_9431));;
                    l_6508 = (l_6508 + ((A_6487.get(2) - l_6508) * k_7_9431));;
                }
                if (kr_6480 > 0.01) {
                    k_8_9432 = (kr_6480 * (0.62 + (0.34 * e_6500)));;
                    j_6_9445 = ((e_6500 * e_6500) * 0.95);;
                    r_6506 = (r_6506 + ((((B_6486.get(0) + 20.0) + (((A_6487.get(0) - B_6486.get(0)) - 10.0) * j_6_9445)) - r_6506) * k_8_9432));;
                    v_6507 = (v_6507 + ((((B_6486.get(1) + 20.0) + (((A_6487.get(1) - B_6486.get(1)) - 10.0) * j_6_9445)) - v_6507) * k_8_9432));;
                    l_6508 = (l_6508 + (((B_6486.get(2) + ((A_6487.get(2) - B_6486.get(2)) * j_6_9445)) - l_6508) * k_8_9432));;
                }
                if ((fr_6513 > 0.02) && ((((y_6475 as f64) - t_6489) < ((((fr_6513 * (3.0 + (4.0 * S_6469.h2_.r().get(n_6471)))) + (((S_6469.ht_.r().get((i32i(((x_6497 * 31) + n_6471)) & i32i(1023))) - 0.5) * 3.0) * (if (fr_6513 < 0.25) { (fr_6513 * 4.0) } else { 1.0 }))) - (0.8 * (1.0 - fr_6513))) - (S_6469.h1_.r().get(n_6471) * (1.0 - fr_6513)))) || (s_6498 > (1.25 - (fr_6513 * (0.35 + (0.85 * S_6469.nz_.r().get((i32i(i32i((i32i((n_6471 * 7)) & i32i(63))) << (8 & 31)) + (i32i((y_6475 * 5)) & i32i(255))))))))))) {
                    r_6506 = (r_6506 + ((c_6472.fc_.r().get(0) - r_6506) * 0.86));;
                    v_6507 = (v_6507 + ((c_6472.fc_.r().get(1) - v_6507) * 0.86));;
                    l_6508 = (l_6508 + ((c_6472.fc_.r().get(2) - l_6508) * 0.86));;
                }
                cv_6499 = (cv_6499 * op_6477);;
                i_2_9433 = (((ys_6476 * 128.0) + (x_6497 as f64)) * 3.0);;
                r_2_9435 = ((F_6482.getif(i_2_9433) as f64) + ((r_6506 - (F_6482.getif(i_2_9433) as f64)) * cv_6499));;
                v_2_9437 = ((F_6482.getif((i_2_9433 + 1.0)) as f64) + ((v_6507 - (F_6482.getif((i_2_9433 + 1.0)) as f64)) * cv_6499));;
                l_2_9439 = ((F_6482.getif((i_2_9433 + 2.0)) as f64) + ((l_6508 - (F_6482.getif((i_2_9433 + 2.0)) as f64)) * cv_6499));;
                F_6482.setf(i_2_9433, (if (r_2_9435 > 255.0) { 255.0 } else { r_2_9435 }));;
                F_6482.setf((i_2_9433 + 1.0), (if (v_2_9437 > 255.0) { 255.0 } else { v_2_9437 }));;
                F_6482.setf((i_2_9433 + 2.0), (if (l_2_9439 > 255.0) { 255.0 } else { l_2_9439 }));;
            }
            x_6497 = x_6497 + 1;
        }
    }

    fn f_haloRow_927(&self, F_6519: &Ta<u8>, y_6520: i64, cx_6521: f64, w_6522: f64, B_6523: &Arr<f64>, k_6524: f64, n_6525: i64) {
        let mut j_6526: i64 = 0;
        let mut a_6527: f64 = f64::NAN;
        let mut i_6528: i64 = 0;
        let mut x_6529: i64 = 0;
        let mut x0_6530: i64 = 0;
        let mut x1_6531: i64 = 0;
        let mut x_2_9447: i64 = 0;
        let mut i_3_9450: i64 = 0;
        x0_6530 = i64f(m::ceil(((cx_6521 - w_6522) - 0.5)));
        x1_6531 = i64f(m::floor(((cx_6521 + w_6522) + 0.5)));
        j_6526 = 1;;
        'l1: while (j_6526 <= n_6525) {
            a_6527 = (1.0 - ((j_6526 as f64) / ((n_6525 + 1) as f64)));;
            a_6527 = (a_6527 * ((a_6527 * k_6524) * 0.6));;
            if (a_6527 < 0.01) {
                return;
            }
            x_6529 = (x0_6530 - j_6526);;
            if ((x_6529 >= 0) && (x_6529 < 128)) {
                i_6528 = (((y_6520 * 128) + x_6529) * 3);;
                { let t0 = i_6528; let t1 = F_6519.geti(t0); let t2 = ((t1 as f64) + ((B_6523.get(0) - (F_6519.geti(i_6528) as f64)) * a_6527)); F_6519.set(t0, t2);  };
                { let t3 = (i_6528 + 1); let t4 = F_6519.geti(t3); let t5 = ((t4 as f64) + ((B_6523.get(1) - (F_6519.geti((i_6528 + 1)) as f64)) * a_6527)); F_6519.set(t3, t5);  };
                { let t6 = (i_6528 + 2); let t7 = F_6519.geti(t6); let t8 = ((t7 as f64) + ((B_6523.get(2) - (F_6519.geti((i_6528 + 2)) as f64)) * a_6527)); F_6519.set(t6, t8);  };
            }
            x_2_9447 = (x1_6531 + j_6526);;
            if ((x_2_9447 >= 0) && (x_2_9447 < 128)) {
                i_3_9450 = (((y_6520 * 128) + x_2_9447) * 3);;
                { let t9 = i_3_9450; let t10 = F_6519.geti(t9); let t11 = ((t10 as f64) + ((B_6523.get(0) - (F_6519.geti(i_3_9450) as f64)) * a_6527)); F_6519.set(t9, t11);  };
                { let t12 = (i_3_9450 + 1); let t13 = F_6519.geti(t12); let t14 = ((t13 as f64) + ((B_6523.get(1) - (F_6519.geti((i_3_9450 + 1)) as f64)) * a_6527)); F_6519.set(t12, t14);  };
                { let t15 = (i_3_9450 + 2); let t16 = F_6519.geti(t15); let t17 = ((t16 as f64) + ((B_6523.get(2) - (F_6519.geti((i_3_9450 + 2)) as f64)) * a_6527)); F_6519.set(t15, t17);  };
            }
            j_6526 = j_6526 + 1;
        }
    }

    fn f_stalk_925(&self, S_6440: &R<S6>, n_6441: i64, c_6442: &R<S14>, mir_6443: i64) {
        let mut q_6444: [f64; 8] = <[f64; 8]>::u();
        let mut b_6445: f64 = f64::NAN;
        let mut t_6446: f64 = f64::NAN;
        let mut h_6447: f64 = f64::NAN;
        let mut big_6448: bool = false;
        let mut mh_6449: f64 = f64::NAN;
        let mut sl_6450: f64 = f64::NAN;
        let mut R_6451: f64 = f64::NAN;
        let mut hz_6452: f64 = f64::NAN;
        let mut y_6453: i64 = 0;
        let mut u_6454: f64 = f64::NAN;
        let mut cx_6455: f64 = f64::NAN;
        let mut w_6456: f64 = f64::NAN;
        let mut a_6457: f64 = f64::NAN;
        let mut ys_6458: f64 = f64::NAN;
        let mut op_6459: f64 = f64::NAN;
        let mut y0_6460: i64 = 0;
        let mut d_6461: f64 = f64::NAN;
        let mut j1_6462: f64 = f64::NAN;
        let mut j2_6463: f64 = f64::NAN;
        let mut y1_6464: f64 = f64::NAN;
        let mut B_6465: Arr<f64> = <Arr<f64>>::u();
        let mut bu_6466: f64 = f64::NAN;
        let mut k_6467: f64 = f64::NAN;
        let mut g_6468: i64 = 0;
        let mut a_2_9416: f64 = f64::NAN;
        let mut a_3_9417: f64 = f64::NAN;
        q_6444 = self.g_RD_6153.get(n_6441);
        b_6445 = q_6444[1];
        t_6446 = q_6444[2];
        h_6447 = (b_6445 - t_6446);
        big_6448 = (q_6444[3] > 1.85);
        mh_6449 = (if big_6448 { (q_6444[3] * 0.44) } else { 0.3 });
        sl_6450 = (q_6444[7] * q_6444[3]);
        R_6451 = S_6440.R_.r().get(n_6441);
        hz_6452 = (if (n_6441 < 21) { c_6442.hz_.get() } else { (c_6442.hz_.get() * 0.3) });
        op_6459 = (if big_6448 { 1.0 } else { 0.94 });
        y0_6460 = i64f(m::floor(((t_6446 - mh_6449) - m::abs(sl_6450))));
        d_6461 = S_6440.bd_.r().get(n_6441);
        j1_6462 = (b_6445 - (h_6447 * 0.3));
        j2_6463 = (b_6445 - (h_6447 * 0.68));
        y1_6464 = (((t_6446 + mh_6449) + m::abs(sl_6450)) + 1.0);
        B_6465 = self.g_RCOL_6158.atf(q_6444[4]).get(0);
        bu_6466 = (((((S_6440.d[3].get() * 0.06) + S_6440.h2_.r().get(n_6441)) % 1.0) * ((h_6447 * 1.1) + 8.0)) - 4.0);
        self.f_bands_924(q_6444, &c_6442, S_6440.li_.r().get(n_6441), hz_6452);
        y_6453 = (if (y0_6460 < 0) { 0 } else { y0_6460 });;
        'l1: while ((y_6453 as f64) <= b_6445) {
            'c1: {
                if ((mir_6443 != 0) && ((i32f((b_6445 - (y_6453 as f64))) & i32i(1)) != 0)) {
                    break 'c1;
                }
                u_6454 = ((b_6445 - (y_6453 as f64)) / h_6447);;
                cx_6455 = ((q_6444[0] + (q_6444[5] * (((u_6454 * u_6454) * 0.8) + (u_6454 * 0.2)))) + (((d_6461 * u_6454) * u_6454) * (1.1 - (0.1 * u_6454))));;
                w_6456 = (q_6444[3] * (0.84 + ((0.49 * u_6454) * (1.05 - u_6454))));;
                a_6457 = (1.0 - (((y_6453 as f64) - t_6446) / (h_6447 * 0.24)));;
                if (a_6457 > 0.0) {
                    w_6456 = (w_6456 + ((q_6444[3] * 0.3) * (if (a_6457 > 1.0) { 1.0 } else { (a_6457 * a_6457) })));;
                }
                g_6468 = 0;;
                if big_6448 {
                    a_2_9416 = m::min(m::abs(((y_6453 as f64) - j1_6462)), m::abs(((y_6453 as f64) - j2_6463)));;
                    if (a_2_9416 < 1.6) {
                        w_6456 = (w_6456 + ((1.6 - a_2_9416) * 0.34));;
                    }
                    if (a_2_9416 < 2.5) {
                        g_6468 = 1;;
                    }
                }
                ys_6458 = (y_6453 as f64);;
                if (mir_6443 != 0) {
                    ys_6458 = ((b_6445 + ((i32f((b_6445 - (y_6453 as f64))) >> (1 & 31)) as f64)) + 1.0);;
                    if (ys_6458 > 63.0) {
                        break 'l1;
                    }
                    cx_6455 = (cx_6455 + (m::sin(((ys_6458 * 1.9) - (S_6440.d[3].get() * 1.7))) * c_6442.shw_.get()));;
                    op_6459 = (0.62 - ((ys_6458 - b_6445) * 0.03));;
                }
                if ((y_6453 as f64) < y1_6464) {
                    g_6468 = (g_6468 + 2);;
                }
                k_6467 = (1.0 - (m::abs(((b_6445 - (y_6453 as f64)) - bu_6466)) / 3.2));;
                a_3_9417 = (if (R_6451 > 0.01) { ((R_6451 * (0.8 + (0.2 * m::sin(((((b_6445 - (y_6453 as f64)) * 0.5) - (S_6440.d[3].get() * 3.1)) + (n_6441 as f64)))))) * (1.0 - hz_6452)) } else { 1e-9 });;
                self.f_stalkRow_926(&S_6440, q_6444, n_6441, &c_6442, cx_6455, w_6456, y_6453, ys_6458, (op_6459 + 1e-9), g_6468, (if (k_6467 > 0.0) { (k_6467 * c_6442.bub_.get()) } else { 1e-9 }), (a_3_9417 + 1e-9), mir_6443);
                if (((R_6451 > 0.08) && !(mir_6443 != 0)) && ((y_6453 as f64) > t_6446)) {
                    self.f_haloRow_927(&self.g_fb_5, y_6453, cx_6455, w_6456, &B_6465, (((R_6451 * c_6442.ln_.get()) * (1.0 - (0.35 * u_6454))) * (1.0 - hz_6452)), (if big_6448 { 6 } else { 3 }));
                }
            }
            y_6453 = y_6453 + 1;
        }
    }

    fn f_capPx_928(&self, S_6532: &R<S6>, n_6533: i64, c_6534: &R<S14>) {
        let mut q_6535: [f64; 8] = <[f64; 8]>::u();
        let mut v_6536: f64 = f64::NAN;
        let mut a_6537: f64 = f64::NAN;
        let mut k_6538: f64 = f64::NAN;
        let mut w_6539: f64 = f64::NAN;
        let mut cx_6540: f64 = f64::NAN;
        let mut x_6541: i64 = 0;
        let mut s_6542: f64 = f64::NAN;
        let mut h_6543: f64 = f64::NAN;
        let mut yc_6544: f64 = f64::NAN;
        let mut y_6545: i64 = 0;
        let mut d_6546: f64 = f64::NAN;
        q_6535 = self.g_RD_6153.get(n_6533);
        v_6536 = self.f_clamp_2_0(((S_6532.cap_.r().get(n_6533) * 1.35) - (S_6532.h2_.r().get(n_6533) * 0.35)), 0, 1);
        a_6537 = (if (v_6536 < 0.3) { (v_6536 / 0.3) } else { 1.0 });
        w_6539 = ((q_6535[3] * 1.12) + 1.0);
        cx_6540 = ((q_6535[0] + q_6535[5]) + S_6532.bd_.r().get(n_6533));
        d_6546 = (S_6532.h1_.r().get(n_6533) - 0.5);
        if (v_6536 < 0.01) {
            return;
        }
        x_6541 = i64f(m::ceil((cx_6540 - w_6539)));;
        'l1: while (x_6541 <= i64f(m::floor((cx_6540 + w_6539)))) {
            s_6542 = (((x_6541 as f64) - cx_6540) / w_6539);;
            h_6543 = (((v_6536 * (1.6 + (q_6535[3] * 0.72))) * (1.0 - (m::pow(m::abs((s_6542 - (d_6546 * 0.5))), 2.4) * 0.8))) + (((S_6532.ht_.r().get((i32i(((x_6541 * 23) + (n_6533 * 5))) & i32i(1023))) - 0.5) * 1.1) * v_6536));;
            yc_6544 = (q_6535[2] + ((q_6535[7] * q_6535[3]) * s_6542));;
            y_6545 = i64f(m::floor((yc_6544 - h_6543)));;
            'l2: while (y_6545 <= i64f(m::round((yc_6544 + 0.4)))) {
                k_6538 = ((((y_6545 + 1) as f64) - yc_6544) + h_6543);;
                self.f_px_20_1(x_6541, y_6545, &(if ((y_6545 >= i64f(m::round(yc_6544))) || (s_6542 > 0.6)) { c_6534.w2_.get() } else { c_6534.w1_.get() }), (if (k_6538 < 1.0) { (k_6538 * a_6537) } else { a_6537 }));
                y_6545 = y_6545 + 1;
            }
            x_6541 = x_6541 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_airPx_915(&self, bm_6275: &Ta<f32>, c_6276: &Arr<f64>, a_6277: f64, top_6278: f64, y1_6279: i64, zn_6280: &Ta<f32>) {
        let mut x_6281: i64 = 0;
        let mut y_6282: i64 = 0;
        let mut p_6283: i64 = 0;
        let mut i_6284: i64 = 0;
        let mut q_6285: f64 = f64::NAN;
        let mut k_6286: f64 = f64::NAN;
        let mut F_6287: Ta<u8> = <Ta<u8>>::u();
        let mut r_6288: f64 = f64::NAN;
        let mut g_6289: f64 = f64::NAN;
        let mut b_6290: f64 = f64::NAN;
        F_6287 = self.g_fb_5.clone();
        r_6288 = c_6276.get(0);
        g_6289 = c_6276.get(1);
        b_6290 = c_6276.get(2);
        y_6282 = 0;;
        'l1: while (y_6282 < y1_6279) {
            k_6286 = ((a_6277 * (if (top_6278 > 0.0) { self.f_clamp_2_3((((y_6282 - 13) as f64) / 15.0), (1.0 - top_6278), 1) } else { 1.0 })) * (if (y_6282 > 36) { (1.0 - (((y_6282 - 36) as f64) * 0.03)) } else { 1.0 }));;
            p_6283 = (y_6282 * 128);;
            x_6281 = 0;;
            'l2: while (x_6281 < 128) {
                'c2: {
                    q_6285 = bm_6275.get(p_6283);;
                    if (q_6285 < 0.004) {
                        break 'c2;
                    }
                    q_6285 = (q_6285 * k_6286);;
                    if ((y_6282 < 26) && (x_6281 < 78)) {
                        q_6285 = (q_6285 * zn_6280.get(p_6283));;
                    }
                    i_6284 = (p_6283 * 3);;
                    { let t0 = i_6284; let t1 = F_6287.geti(t0); let t2 = ((t1 as f64) + ((r_6288 - (F_6287.geti(i_6284) as f64)) * q_6285)); F_6287.set(t0, t2);  };
                    { let t3 = (i_6284 + 1); let t4 = F_6287.geti(t3); let t5 = ((t4 as f64) + ((g_6289 - (F_6287.geti((i_6284 + 1)) as f64)) * q_6285)); F_6287.set(t3, t5);  };
                    { let t6 = (i_6284 + 2); let t7 = F_6287.geti(t6); let t8 = ((t7 as f64) + ((b_6290 - (F_6287.geti((i_6284 + 2)) as f64)) * q_6285)); F_6287.set(t6, t8);  };
                }
                x_6281 = x_6281 + 1; p_6283 = p_6283 + 1;
            }
            y_6282 = y_6282 + 1;
        }
    }

    fn f_glassFoot_962(&self, S_6898: &R<S6>, n_6899: i64, gx_6900: f64, day_6901: f64, dusk_6902: f64, N_6903: f64, water_6904: i64) {
        let mut q_6905: [f64; 8] = <[f64; 8]>::u();
        let mut a_6906: f64 = f64::NAN;
        let mut R_6907: f64 = f64::NAN;
        let mut x_6908: f64 = f64::NAN;
        let mut y_6909: f64 = f64::NAN;
        q_6905 = self.g_RD_6153.get(n_6899);
        a_6906 = (((day_6901 * S_6898.li_.r().get(n_6899)) * 0.34) + (dusk_6902 * 0.34));
        R_6907 = (S_6898.R_.r().get(n_6899) * (0.4 + (0.2 * N_6903)));
        x_6908 = (q_6905[0] + self.f_clamp_2_0(((q_6905[0] - gx_6900) * 0.13), (-7), 7));
        y_6909 = (q_6905[1] + ((if (water_6904 != 0) { 3 } else { 0 }) as f64));
        if ((n_6899 < 27) && (water_6904 != 0)) {
            y_6909 = m::max(y_6909, ((S_6898.sy_.r().getif(self.f_clamp_2_0(q_6905[0], 0, 127)) + 2) as f64));;
        }
        if (n_6899 >= 30) {
            y_6909 = 60.0;;
            x_6908 = (q_6905[0] - 7.0);;
        }
        self.f_soft_930(x_6908, y_6909, ((q_6905[3] * 1.5) + 3.0), 2.2, &self.g_RCOL_6158.atf(q_6905[4]).get(1), m::min(0.6, (a_6906 + R_6907)));
    }

    fn f_poolRow_923(&self, S_6387: &R<S6>, c_6388: &R<S16>, y_6389: i64) {
        let mut x_6390: i64 = 0;
        let mut i_6391: i64 = 0;
        let mut j_6392: i64 = 0;
        let mut d_6393: i64 = 0;
        let mut F_6394: Ta<u8> = <Ta<u8>>::u();
        let mut sy_6395: Ta<i16> = <Ta<i16>>::u();
        let mut nb_6396: Ta<f32> = <Ta<f32>>::u();
        let mut N_6397: Ta<f32> = <Ta<f32>>::u();
        let mut G_6398: Ta<f32> = <Ta<f32>>::u();
        let mut BM_6399: Ta<f32> = <Ta<f32>>::u();
        let mut SO_6400: Ta<f32> = <Ta<f32>>::u();
        let mut am_6401: f64 = f64::NAN;
        let mut wv_6402: f64 = f64::NAN;
        let mut o_6403: i64 = 0;
        let mut w0_6404: f64 = f64::NAN;
        let mut w1_6405: f64 = f64::NAN;
        let mut w2_6406: f64 = f64::NAN;
        let mut l0_6407: f64 = f64::NAN;
        let mut l1_6408: f64 = f64::NAN;
        let mut l2_6409: f64 = f64::NAN;
        let mut bc_6410: Arr<f64> = <Arr<f64>>::u();
        let mut bs_6411: f64 = f64::NAN;
        let mut ice_6412: f64 = f64::NAN;
        let mut sl_6413: f64 = f64::NAN;
        let mut r_6414: f64 = f64::NAN;
        let mut g_6415: f64 = f64::NAN;
        let mut b_6416: f64 = f64::NAN;
        let mut k_6417: f64 = f64::NAN;
        let mut q_6418: f64 = f64::NAN;
        let mut X_6419: i64 = 0;
        let mut a_6420: f64 = f64::NAN;
        let mut m_6421: i64 = 0;
        let mut dx_6422: f64 = f64::NAN;
        let mut n_6423: i64 = 0;
        let mut y0_6424: i64 = 0;
        let mut X_2_9387: i64 = 0;
        let mut X_3_9388: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9394: f64 = f64::NAN;
        let mut q_3_9400: f64 = f64::NAN;
        let mut q_4_9401: f64 = f64::NAN;
        let mut q_5_9402: f64 = f64::NAN;
        let mut q_6_9403: f64 = f64::NAN;
        let mut a_2_9404: f64 = f64::NAN;
        let mut a_4_9406: f64 = f64::NAN;
        let mut a_5_9407: f64 = f64::NAN;
        let mut a_6_9408: f64 = f64::NAN;
        F_6394 = self.g_fb_5.clone();
        sy_6395 = S_6387.sy_.get();
        nb_6396 = S_6387.nb_.get();
        N_6397 = S_6387.nz_.get();
        G_6398 = S_6387.gn_.get();
        BM_6399 = S_6387.bm_.get();
        SO_6400 = S_6387.so_.get();
        am_6401 = c_6388.amp_.get();
        wv_6402 = c_6388.wv_.get();
        o_6403 = (i32f((c_6388.off_.get() + S_6387.ht_.r().get((y_6389 * 9)))) | i32i(0));
        w0_6404 = c_6388.w_.r().get(0);
        w1_6405 = c_6388.w_.r().get(1);
        w2_6406 = c_6388.w_.r().get(2);
        l0_6407 = c_6388.lt_.r().get(0);
        l1_6408 = c_6388.lt_.r().get(1);
        l2_6409 = c_6388.lt_.r().get(2);
        bc_6410 = c_6388.bc_.get();
        bs_6411 = c_6388.bs_.get();
        ice_6412 = c_6388.ice_.get();
        sl_6413 = c_6388.slu_.get();
        dx_6422 = (am_6401 * (m::sin((((y_6389 as f64) * 1.9) - (c_6388.t_.get() * 1.7))) + (0.7 * m::sin((((y_6389 as f64) * 0.83) + (c_6388.t_.get() * 1.1))))));;
        x_6390 = 0;;
        'l1: while (x_6390 < 128) {
            'c1: {
                y0_6424 = sy_6395.geti(x_6390);;
                if ((y_6389 < y0_6424) || ((y_6389 as f64) >= nb_6396.get(x_6390))) {
                    break 'c1;
                }
                d_6393 = (y_6389 - y0_6424);;
                X_6419 = (x_6390 + i64f(m::round((dx_6422 * (0.4 + ((d_6393 as f64) * 0.09))))));;
                X_2_9387 = (if (X_6419 < 0) { (-X_6419) } else { (if (X_6419 > 127) { (254 - X_6419) } else { X_6419 }) });;
                m_6421 = ((y0_6424 - 1) - (d_6393 * 2));;
                if (m_6421 < 1) {
                    m_6421 = 1;;
                }
                j_6392 = (((m_6421 * 128) + X_2_9387) * 3);;
                i_6391 = (((y_6389 * 128) + x_6390) * 3);;
                k_6417 = ((c_6388.rf_.get() - ((d_6393 as f64) * 0.011)) * (if ((y_6389 > 51) && (x_6390 < 60)) { (1.0 - ((0.3 * m::min(1.0, (((y_6389 - 51) as f64) / 5.0))) * m::min(1.0, (((60 - x_6390) as f64) / 12.0)))) } else { 1.0 }));;
                n_6423 = (if (X_2_9387 > 0) { 3 } else { 0 });;
                r_6414 = (((((F_6394.geti((j_6392 - n_6423)) + F_6394.geti((j_6392 - 381))) as f64) * 0.5) * k_6417) + (w0_6404 * (1.0 - k_6417)));;
                g_6415 = (((((F_6394.geti(((j_6392 + 1) - n_6423)) + F_6394.geti((j_6392 - 380))) as f64) * 0.5) * k_6417) + (w1_6405 * (1.0 - k_6417)));;
                b_6416 = (((((F_6394.geti(((j_6392 + 2) - n_6423)) + F_6394.geti((j_6392 - 379))) as f64) * 0.5) * k_6417) + (w2_6406 * (1.0 - k_6417)));;
                if (wv_6402 > 0.02) {
                    q_6418 = N_6397.get((i32i(i32i((i32i((y_6389 * 5)) & i32i(63))) << (8 & 31)) + (i32i(((x_6390 + o_6403) + (y_6389 * 3))) & i32i(255))));;
                    if (q_6418 > 0.5) {
                        a_6420 = (((q_6418 - 0.5) * 3.2) * wv_6402);;
                        if (a_6420 > 0.6) {
                            a_6420 = 0.6;;
                        }
                        r_6414 = (r_6414 + ((l0_6407 - r_6414) * a_6420));;
                        g_6415 = (g_6415 + ((l1_6408 - g_6415) * a_6420));;
                        b_6416 = (b_6416 + ((l2_6409 - b_6416) * a_6420));;
                    } else {
                        if (q_6418 < 0.34) {
                            a_2_9404 = (1.0 - (0.3 * wv_6402));;
                            r_6414 = (r_6414 * a_2_9404);;
                            g_6415 = (g_6415 * a_2_9404);;
                            b_6416 = (b_6416 * (1.0 - (0.16 * wv_6402)));;
                        }
                    }
                }
                if (d_6393 == 0) {
                    r_6414 = (r_6414 + ((l0_6407 - r_6414) * 0.3));;
                    g_6415 = (g_6415 + ((l1_6408 - g_6415) * 0.3));;
                    b_6416 = (b_6416 + ((l2_6409 - b_6416) * 0.3));;
                }
                if ((ice_6412 > 0.01) || (sl_6413 > 0.01)) {
                    a_4_9406 = SO_6400.get((((if ((y_6389 - 36) < 28) { (y_6389 - 36) } else { 27 }) * 128) + x_6390));;
                    n_2_9394 = (if ((y_6389 > 53) && (x_6390 < 56)) { 0.06 } else { 0.0 });;
                    if (ice_6412 > 0.01) {
                        q_3_9400 = (((ice_6412 * 0.62) + n_2_9394) - a_4_9406);;
                        if (q_3_9400 > 0.0) {
                            q_4_9401 = (if (q_3_9400 > 0.07) { 0.92 } else { 0.5 });;
                            r_6414 = (r_6414 + ((c_6388.i1_.r().get(0) - r_6414) * q_4_9401));;
                            g_6415 = (g_6415 + ((c_6388.i1_.r().get(1) - g_6415) * q_4_9401));;
                            b_6416 = (b_6416 + ((c_6388.i1_.r().get(2) - b_6416) * q_4_9401));;
                        } else {
                            q_5_9402 = (ice_6412 * 0.16);;
                            r_6414 = (r_6414 + ((l0_6407 - r_6414) * q_5_9402));;
                            g_6415 = (g_6415 + ((l1_6408 - g_6415) * q_5_9402));;
                            b_6416 = (b_6416 + ((l2_6409 - b_6416) * q_5_9402));;
                        }
                    }
                    if (sl_6413 > 0.01) {
                        a_5_9407 = G_6398.get((i32i(i32i((i32i((y_6389 * 6)) & i32i(63))) << (8 & 31)) + (i32i(((x_6390 * 2) + (i32i(o_6403) >> (1 & 31)))) & i32i(255))));;
                        q_6_9403 = ((sl_6413 * 0.46) - a_5_9407);;
                        if (q_6_9403 > 0.0) {
                            X_3_9388 = (if (q_6_9403 > 0.06) { c_6388.s1_.get() } else { c_6388.s2_.get() });;
                            r_6414 = X_3_9388.get(0);;
                            g_6415 = X_3_9388.get(1);;
                            b_6416 = X_3_9388.get(2);;
                        }
                    }
                }
                a_6_9408 = BM_6399.get(((y_6389 * 128) + x_6390));;
                if (a_6_9408 > 0.004) {
                    a_6_9408 = (a_6_9408 * bs_6411);;
                    r_6414 = (r_6414 + ((bc_6410.get(0) - r_6414) * a_6_9408));;
                    g_6415 = (g_6415 + ((bc_6410.get(1) - g_6415) * a_6_9408));;
                    b_6416 = (b_6416 + ((bc_6410.get(2) - b_6416) * a_6_9408));;
                }
                F_6394.set(i_6391, (if (r_6414 > 255.0) { 255.0 } else { r_6414 }));;
                F_6394.set((i_6391 + 1), (if (g_6415 > 255.0) { 255.0 } else { g_6415 }));;
                F_6394.set((i_6391 + 2), (if (b_6416 > 255.0) { 255.0 } else { b_6416 }));;
            }
            x_6390 = x_6390 + 1;
        }
    }

    fn f_poolPx_922(&self, S_6384: &R<S6>, c_6385: &R<S16>) {
        let mut y_6386: i64 = 0;
        y_6386 = 41;
        'l1: while (y_6386 < 64) {
            self.f_poolRow_923(&S_6384, &c_6385, y_6386);
            y_6386 = y_6386 + 1;
        }
    }

    fn f_floaters_950(&self, S_6757: &R<S6>, v_6758: f64, c_6759: &R<S13>) {
        let mut i_6760: i64 = 0;
        let mut x_6761: i64 = 0;
        let mut y_6762: i64 = 0;
        i_6760 = 0;;
        'l1: while (i_6760 < 46) {
            'c1: {
                if (((i_6760 as f64) / 46.0) > v_6758) {
                    return;
                }
                x_6761 = i64f(m::round(((self.f_hsh_84_1(((i_6760 as f64) * 4.7)) * 126.0) + (0.8 * m::sin(((S_6757.d[3].get() * 0.8) + (i_6760 as f64)))))));;
                y_6762 = i64f(m::round((48.0 + (self.f_hsh_84_1(((i_6760 as f64) * 8.3)) * 15.0))));;
                if (((((x_6761 < 1) || (x_6761 > 126)) || (y_6762 <= S_6757.sy_.r().geti(x_6761))) || ((y_6762 as f64) >= S_6757.nb_.r().get(x_6761))) || (((x_6761 < 52) && (y_6762 > 53)) && ((i_6760 % 3) != 0))) {
                    break 'c1;
                }
                self.f_px_20_2(x_6761, y_6762, &c_6759.wh_.get(), 1);
                self.f_px_20_2((x_6761 + 1), y_6762, &c_6759.hs_.get(), 1);
                self.f_px_20_1(x_6761, (y_6762 + 1), &c_6759.hs_.get(), 0.7);
            }
            i_6760 = i_6760 + 1;
        }
    }

    fn f_rings_931(&self, S_6569: &R<S6>, dt_6570: f64, k_6571: f64) {
        let mut i_6572: i64 = 0;
        let mut n_6573: i64 = 0;
        let mut q_6574: R<S22> = <R<S22>>::u();
        let mut p_6575: f64 = f64::NAN;
        let mut x_6576: i64 = 0;
        let mut y_6577: i64 = 0;
        let mut rx_6578: f64 = f64::NAN;
        let mut ry_6579: f64 = f64::NAN;
        let mut a_6580: f64 = f64::NAN;
        let mut d_6581: f64 = f64::NAN;
        let mut dy_6582: f64 = f64::NAN;
        let mut j_6583: i64 = 0;
        let mut F_6584: Ta<u8> = <Ta<u8>>::u();
        let mut c_6585: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9476: f64 = f64::NAN;
        let mut d_3_9477: f64 = f64::NAN;
        n_6573 = 0;
        F_6584 = self.g_fb_5.clone();
        i_6572 = 0;;
        'l1: while (i_6572 < S_6569.rg_.r().len()) {
            'c1: {
                q_6574 = S_6569.rg_.r().get(i_6572);;
                {  let t0 = q_6574._2_.get(); let t1 = (t0 + dt_6570); q_6574._2_.set(t1);  };
                if (q_6574._2_.get() >= q_6574._3_.get()) {
                    break 'c1;
                }
                S_6569.rg_.r().set({ let o_ = n_6573; n_6573 = o_ + 1; o_ }, q_6574.clone());;
                p_6575 = (q_6574._2_.get() / q_6574._3_.get());;
                rx_6578 = (1.0 + (q_6574._4_.get() * m::sqrt(p_6575)));;
                ry_6579 = m::max(0.7, (rx_6578 * 0.27));;
                a_6580 = ((((1.0 - p_6575) * k_6571) * (if (q_6574._4_.get() > 6.0) { 0.62 } else { 0.6 })) * m::min(1.0, (p_6575 * 8.0)));;
                c_6585 = q_6574._5_.get();;
                if (a_6580 < 0.02) {
                    break 'c1;
                }
                y_6577 = 43.max(i64f(m::floor(((q_6574._1_.get() - ry_6579) - 1.0))));;
                'l2: while (((y_6577 as f64) <= ((q_6574._1_.get() + ry_6579) + 1.0)) && (y_6577 < 64)) {
                    dy_6582 = (((y_6577 as f64) - q_6574._1_.get()) / ry_6579);;
                    x_6576 = 0.max(i64f(m::floor(((q_6574._0_.get() - rx_6578) - 1.0))));;
                    'l3: while (((x_6576 as f64) <= ((q_6574._0_.get() + rx_6578) + 1.0)) && (x_6576 < 128)) {
                        'c3: {
                            if ((y_6577 < S_6569.sy_.r().geti(x_6576)) || ((y_6577 as f64) >= S_6569.nb_.r().get(x_6576))) {
                                break 'c3;
                            }
                            d_6581 = (((x_6576 as f64) - q_6574._0_.get()) / rx_6578);;
                            d_2_9476 = (m::sqrt(((d_6581 * d_6581) + (dy_6582 * dy_6582))) - 1.0);;
                            d_3_9477 = (1.0 - ((m::abs(d_2_9476) * ry_6579) * 1.25));;
                            if (d_3_9477 <= 0.0) {
                                break 'c3;
                            }
                            d_3_9477 = (d_3_9477 * a_6580);;
                            j_6583 = (((y_6577 * 128) + x_6576) * 3);;
                            { let t2 = j_6583; let t3 = F_6584.geti(t2); let t4 = ((t3 as f64) + ((c_6585.get(0) - (F_6584.geti(j_6583) as f64)) * d_3_9477)); F_6584.set(t2, t4);  };
                            { let t5 = (j_6583 + 1); let t6 = F_6584.geti(t5); let t7 = ((t6 as f64) + ((c_6585.get(1) - (F_6584.geti((j_6583 + 1)) as f64)) * d_3_9477)); F_6584.set(t5, t7);  };
                            { let t8 = (j_6583 + 2); let t9 = F_6584.geti(t8); let t10 = ((t9 as f64) + ((c_6585.get(2) - (F_6584.geti((j_6583 + 2)) as f64)) * d_3_9477)); F_6584.set(t8, t10);  };
                        }
                        x_6576 = x_6576 + 1;
                    }
                    y_6577 = y_6577 + 1;
                }
            }
            i_6572 = i_6572 + 1;
        }
        S_6569.rg_.r().set_len((n_6573 as f64));
    }

    fn f_drop_954(&self, S_6791: &R<S6>, dt_6792: f64, on_6793: bool) {
        let mut q_6794: [f64; 8] = <[f64; 8]>::u();
        let mut d_6795: Arr<f64> = <Arr<f64>>::u();
        let mut side_6796: i64 = 0;
        let mut x_6797: f64 = f64::NAN;
        let mut y_6798: f64 = f64::NAN;
        let mut y1_6799: f64 = f64::NAN;
        let mut c_6800: Arr<f64> = <Arr<f64>>::u();
        let mut u_6801: f64 = f64::NAN;
        d_6795 = S_6791.drp_.get();
        {  let t0 = d_6795.get(0); let t1 = (t0 + dt_6792); d_6795.set(0, t1);  };
        if (d_6795.get(0) > 3.6) {
            d_6795.set(0, 0.0);;
            d_6795.set(1, ((d_6795.get(1) + 1.0) % 7.0));;
            d_6795.set(2, ((if on_6793 { 1 } else { 0 }) as f64));;
        }
        if !tr(d_6795.get(2)) {
            return;
        }
        q_6794 = self.g_RD_6153.getf(vgf(&self.g_DRP_6212, d_6795.get(1)));;
        side_6796 = (if (q_6794[0] < 100.0) { 1 } else { (-1) });
        x_6797 = (((q_6794[0] + q_6794[5]) + S_6791.bd_.r().getf(vgf(&self.g_DRP_6212, d_6795.get(1)))) + ((side_6796 as f64) * (q_6794[3] + 1.0)));
        y_6798 = (q_6794[2] + 1.0);
        y1_6799 = m::min(61.0, (q_6794[1] + 4.0));
        c_6800 = self.g_RCOL_6158.atf(q_6794[4]).get(1);
        u_6801 = (d_6795.get(0) - 1.0);
        if (u_6801 < 0.0) {
            self.f_px_20_3(x_6797, y_6798, &c_6800, 1);
            if (u_6801 > (-0.5)) {
                self.f_px_20_0(x_6797, (y_6798 + 1.0), &c_6800, ((u_6801 + 0.5) * 2.0));
            }
            return;
        }
        y_6798 = (y_6798 + ((34.0 * u_6801) * u_6801));;
        if (y_6798 < y1_6799) {
            self.f_px_20_3(x_6797, y_6798, &c_6800, 1);
            self.f_px_20_0(x_6797, (y_6798 - 1.0), &c_6800, 0.7);
            self.f_px_20_0(x_6797, (y_6798 - 2.0), &c_6800, 0.35);
        } else {
            d_6795.set(2, 0.0);;
            self.f_ring_932_0(&S_6791, x_6797, y1_6799, 2.2, 10, &c_6800);
            self.f_ring_932_0(&S_6791, x_6797, y1_6799, 1.2, 5, &c_6800);
        }
    }

    fn f_islet_963(&self, S_6910: &R<S6>, c_6911: &R<S13>, snow_6912: f64, slu_6913: f64, hail_6914: f64, bs_6915: f64) {
        let mut i_6916: i64 = 0;
        let mut q_6917: [f64; 2] = <[f64; 2]>::u();
        let mut x_6918: f64 = f64::NAN;
        let mut y_6919: f64 = f64::NAN;
        let mut p_6920: f64 = f64::NAN;
        let mut r_6921: Arr<f64> = <Arr<f64>>::u();
        let mut a_6922: f64 = f64::NAN;
        i_6916 = 0;;
        'l1: while (i_6916 < S_6910.isl_.r().len()) {
            q_6917 = S_6910.isl_.r().get(i_6916);;
            x_6918 = q_6917[0];;
            y_6919 = q_6917[1];;
            p_6920 = S_6910.so_.r().getf((((y_6919 - 36.0) * 128.0) + x_6918));;
            r_6921 = (if (y_6919 < 52.0) { c_6911.lt_.get() } else { (if (y_6919 < 54.0) { c_6911.gl_.get() } else { (if (y_6919 < 55.0) { c_6911.dp_.get() } else { self.f_mix_4(&c_6911.dp_.get(), &c_6911.gd_.get(), 0.6) }) }) });;
            if ((snow_6912 > 0.05) && (p_6920 < (snow_6912 * 1.2))) {
                r_6921 = (if (y_6919 < 54.0) { c_6911.w1_.get() } else { c_6911.w2_.get() });;
            } else {
                if ((slu_6913 > 0.1) && (p_6920 < (slu_6913 * 0.6))) {
                    r_6921 = c_6911.s1_.get();;
                } else {
                    if (((hail_6914 > 0.1) && (p_6920 < (hail_6914 * 0.8))) && tr(((x_6918 + y_6919) % 3.0))) {
                        r_6921 = (if ((i32f(x_6918) & i32i(1)) != 0) { c_6911.wh_.get() } else { c_6911.hs_.get() });;
                    }
                }
            }
            a_6922 = (S_6910.bm_.r().getf(((y_6919 * 128.0) + x_6918)) * bs_6915);;
            self.f_px_20_3(x_6918, y_6919, &(if (a_6922 > 0.02) { self.f_mix_4(&r_6921, &c_6911.bc_.get(), a_6922) } else { r_6921.clone() }), 1);
            i_6916 = i_6916 + 1;
        }
    }

    fn f_clumps_929(&self, S_6547: &R<S6>, dt_6548: f64, c_6549: &R<S14>) {
        let mut i_6550: i64 = 0;
        let mut n_6551: i64 = 0;
        let mut q_6552: Arr<f64> = <Arr<f64>>::u();
        let mut j_6553: i64 = 0;
        let mut k_6554: i64 = 0;
        let mut s_6555: f64 = f64::NAN;
        let mut s_2_9457: Sym = Sym(0);
        let mut j_2_9459: i64 = 0;
        n_6551 = 0;
        i_6550 = 0;;
        'l1: while (i_6550 < S_6547.cl_.r().len()) {
            'c1: {
                q_6552 = S_6547.cl_.r().get(i_6550);;
                {  let t0 = q_6552.get(4); let t1 = (t0 + dt_6548); q_6552.set(4, t1);  };
                {  let t2 = q_6552.get(2); let t3 = (t2 + (46.0 * dt_6548)); q_6552.set(2, t3);  };
                {  let t4 = q_6552.get(1); let t5 = (t4 + (q_6552.get(2) * dt_6548)); q_6552.set(1, t5);  };
                if (q_6552.get(1) > q_6552.get(3)) {
                    if (q_6552.get(5) < 0.0) {
                        q_6552.set(5, q_6552.get(4));;
                    }
                    s_6555 = ((q_6552.get(4) - q_6552.get(5)) / 0.7);;
                    if (s_6555 > 1.0) {
                        break 'c1;
                    }
                    j_6553 = (-2);;
                    'l2: while (j_6553 < 3) {
                        self.f_px_20_0((q_6552.get(0) + ((j_6553 as f64) * (1.0 + (s_6555 * 1.6)))), (q_6552.get(3) - (((1.0 - (((s_6555 * 2.0) - 1.0) * ((s_6555 * 2.0) - 1.0))) * ((3 - j_6553.abs()) as f64)) * 1.1)), &c_6549.w1_.get(), (1.0 - (s_6555 * 0.7)));
                        j_6553 = j_6553 + 1;
                    }
                } else {
                    j_2_9459 = 0;;
                    'l3: while (j_2_9459 < 4) {
                        k_6554 = 0;;
                        'l4: while (k_6554 < 5) {
                            s_2_9457 = self.st.char_at(self.g_CLUMP_6184.get(j_2_9459), (k_6554 as f64));;
                            if (s_2_9457 != Sym(48)) {
                                self.f_px_20_3(((q_6552.get(0) + (k_6554 as f64)) - 2.0), ((q_6552.get(1) + (j_2_9459 as f64)) - 2.0), &(if (s_2_9457 == Sym(121)) { c_6549.w1_.get() } else { c_6549.w2_.get() }), 1);
                            }
                            k_6554 = k_6554 + 1;
                        }
                        j_2_9459 = j_2_9459 + 1;
                    }
                }
                S_6547.cl_.r().set({ let o_ = n_6551; n_6551 = o_ + 1; o_ }, q_6552.clone());;
            }
            i_6550 = i_6550 + 1;
        }
        S_6547.cl_.r().set_len((n_6551 as f64));
    }

    fn f_px_20_4(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7013: i64 = 0;
        let mut y_2_7014: i64 = 0;
        let mut c_2_7015: Arr<f64> = <Arr<f64>>::u();
        x_2_7013 = x_367;;
        y_2_7014 = i64f(m::floor(y_368));;
        if (((((x_2_7013 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7013 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7014 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7014 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7015 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7014 * 128) + x_2_7013) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7015.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7015.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7015.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7015.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7015.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7015.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_icicles_953(&self, S_6782: &R<S6>, ice_6783: f64, t_6784: f64) {
        let mut i_6785: i64 = 0;
        let mut q_6786: [f64; 8] = <[f64; 8]>::u();
        let mut x_6787: i64 = 0;
        let mut y_6788: i64 = 0;
        let mut n_6789: i64 = 0;
        let mut L_6790: f64 = f64::NAN;
        let mut y_3_9574: f64 = f64::NAN;
        i_6785 = 21;;
        'l1: while (i_6785 < 34) {
            q_6786 = self.g_RD_6153.get(i_6785);;
            n_6789 = 0;;
            'l2: while (n_6789 < 2) {
                x_6787 = i64f(m::round((((q_6786[0] + q_6786[5]) + S_6782.bd_.r().get(i_6785)) + (if (n_6789 != 0) { (q_6786[3] + 0.6) } else { ((-(q_6786[3])) - 0.6) }))));;
                L_6790 = (ice_6783 * (2.0 + (4.0 * S_6782.ht_.r().get(((i_6785 * 9) + (n_6789 * 50))))));;
                y_6788 = 0;;
                'l3: while ((y_6788 as f64) < L_6790) {
                    self.f_px_20_4(x_6787, ((q_6786[2] + 1.0) + (y_6788 as f64)), &Arr::of(vec![240.0, 252.0, 255.0]), 0.92);
                    y_6788 = y_6788 + 1;
                }
                n_6789 = n_6789 + 1;
            }
            y_3_9574 = (((t_6784 * 0.45) + S_6782.h1_.r().get(i_6785)) % 1.0);;
            if ((ice_6783 > 0.6) && (y_3_9574 < 0.5)) {
                y_3_9574 = (y_3_9574 * 2.0);;
                self.f_px_20_4(x_6787, ((q_6786[2] + 6.0) + ((y_3_9574 * y_3_9574) * ((q_6786[1] - q_6786[2]) - 6.0))), &Arr::of(vec![232.0, 252.0, 255.0]), 0.9);
            }
            i_6785 = i_6785 + 1;
        }
    }

    fn f_tips_964(&self, S_6923: &R<S6>, v_6924: f64, t_6925: f64) {
        let mut i_6926: i64 = 0;
        let mut q_6927: [f64; 8] = <[f64; 8]>::u();
        i_6926 = 21;;
        'l1: while (i_6926 < 34) {
            'c1: {
                q_6927 = self.g_RD_6153.get(i_6926);;
                if (q_6927[3] < 2.2) {
                    break 'c1;
                }
                self.f_glow_620_1(((q_6927[0] + q_6927[5]) + S_6923.bd_.r().get(i_6926)), (q_6927[2] - 1.0), 5, &Arr::of(vec![224.0, 240.0, 255.0]), (v_6924 * (0.5 + (0.12 * m::sin(((t_6925 * 1.3) + (i_6926 as f64)))))));
            }
            i_6926 = i_6926 + 1;
        }
    }

    fn f_notes_933(&self, S_6592: &R<S6>) {
        let mut n_6593: i64 = 0;
        let mut q_6594: [f64; 8] = <[f64; 8]>::u();
        let mut R_6595: f64 = f64::NAN;
        let mut p_6596: f64 = f64::NAN;
        let mut t_6597: f64 = f64::NAN;
        let mut c_6598: Arr<f64> = <Arr<f64>>::u();
        let mut x_6599: f64 = f64::NAN;
        let mut y_6600: f64 = f64::NAN;
        let mut R_2_9480: f64 = f64::NAN;
        t_6597 = S_6592.d[3].get();
        n_6593 = 4;;
        'l1: while (n_6593 < 34) {
            'c1: {
                R_6595 = S_6592.R_.r().get(n_6593);;
                if ((R_6595 < 0.12) || ((n_6593 < 21) && ((n_6593 % 3) != 0))) {
                    break 'c1;
                }
                q_6594 = self.g_RD_6153.get(n_6593);;
                c_6598 = self.g_RCOL_6158.atf(q_6594[4]).get(1);;
                p_6596 = (((t_6597 * 0.28) + self.f_hsh_84_0(n_6593)) % 1.0);;
                x_6599 = (((q_6594[0] + q_6594[5]) + S_6592.bd_.r().get(n_6593)) + (m::sin(((p_6596 * 5.0) + (n_6593 as f64))) * 1.8));;
                y_6600 = ((q_6594[2] - 2.0) - (p_6596 * 9.0));;
                R_2_9480 = (((m::min(1.0, (R_6595 * 1.4)) * (1.0 - p_6596)) * m::min(1.0, (p_6596 * 6.0))) * (if ((x_6599 < 62.0) && (y_6600 < 18.0)) { 0.45 } else { 1.0 }));;
                self.f_px_20_0(x_6599, y_6600, &c_6598, R_2_9480);
                if (q_6594[3] > 2.5) {
                    self.f_px_20_0((x_6599 + 1.0), y_6600, &c_6598, R_2_9480);
                    self.f_px_20_0(x_6599, (y_6600 + 1.0), &c_6598, R_2_9480);
                    self.f_px_20_0((x_6599 + 1.0), (y_6600 + 1.0), &c_6598, R_2_9480);
                }
            }
            n_6593 = n_6593 + 1;
        }
    }

    fn f_seedPx_951(&self, S_6763: &R<S6>, t_6764: f64, v_6765: f64) {
        let mut i_6766: i64 = 0;
        let mut p_6767: f64 = f64::NAN;
        let mut x_6768: f64 = f64::NAN;
        let mut y_6769: f64 = f64::NAN;
        let mut c_6770: Arr<f64> = <Arr<f64>>::u();
        i_6766 = 0;;
        'l1: while (i_6766 < 20) {
            'c1: {
                p_6767 = (((t_6764 * (0.12 + (0.05 * self.f_hsh_84_0(i_6766)))) + self.f_hsh_84_1(((i_6766 as f64) * 3.7))) % 1.0);;
                if (((i_6766 as f64) / 20.0) > v_6765) {
                    break 'c1;
                }
                x_6768 = (126.0 - (p_6767 * 134.0));;
                y_6769 = ((20.0 + (self.f_hsh_84_0((i_6766 * 9)) * 34.0)) + (5.0 * m::sin(((p_6767 * 8.0) + (i_6766 as f64)))));;
                c_6770 = S_6763.sp_.r().get((i_6766 % 5));;
                self.f_px_20_3(x_6768, y_6769, &c_6770, 1);
                self.f_px_20_0((x_6768 + 1.0), y_6769, &c_6770, 0.8);
                if (m::sin(((t_6764 * 5.0) + (i_6766 as f64))) > 0.0) {
                    self.f_px_20_0((x_6768 + 2.0), y_6769, &c_6770, 0.6);
                }
            }
            i_6766 = i_6766 + 1;
        }
    }

    fn f_ring_932_1(&self, S_6586: &R<S6>, x_6587: i64, y_6588: i64, life_6589: f64, r_6590: f64, c_6591: &Arr<f64>) {
        if (S_6586.rg_.r().len() < 34) {
            let _ = S_6586.rg_.r().push(R::new(S22 { _0_: Cell::new((x_6587 as f64)), _1_: Cell::new((y_6588 as f64)), _2_: Cell::new(1e-9), _3_: Cell::new(life_6589), _4_: Cell::new(r_6590), _5_: JC::new(c_6591.clone()) }));
        }
    }

    fn f_wring_948(&self, S_6744: &R<S6>, x_6745: f64, y_6746: f64) {
        let mut x_2_9550: i64 = 0;
        let mut y_2_9551: i64 = 0;
        x_2_9550 = i64f(m::round(x_6745));;
        y_2_9551 = i64f(m::round(y_6746));;
        if ((((x_2_9550 > 1) && (x_2_9550 < 126)) && (y_2_9551 > S_6744.sy_.r().geti(x_2_9550))) && ((y_2_9551 as f64) < S_6744.nb_.r().get(x_2_9550))) {
            self.f_ring_932_1(&S_6744, x_2_9550, y_2_9551, 0.8, 3.4, &S_6744.rn_.get());
        }
    }

    fn f_spoutPx_952(&self, S_6771: &R<S6>, t_6772: f64, v_6773: f64, c_6774: &R<S15>) {
        let mut i_6775: i64 = 0;
        let mut q_6776: [f64; 8] = <[f64; 8]>::u();
        let mut y_6777: f64 = f64::NAN;
        let mut x_6778: i64 = 0;
        let mut n_6779: i64 = 0;
        let mut f_6780: f64 = f64::NAN;
        let mut y1_6781: f64 = f64::NAN;
        i_6775 = 21;;
        'l1: while (i_6775 < 34) {
            'c1: {
                q_6776 = self.g_RD_6153.get(i_6775);;
                f_6780 = (self.f_clamp_2_0(((S_6771.lv2_.r().get(i_6775) - 0.86) * 9.0), 0, 1) * v_6773);;
                if (f_6780 < 0.05) {
                    break 'c1;
                }
                n_6779 = 0;;
                'l2: while (n_6779 < 2) {
                    x_6778 = i64f(m::round((((q_6776[0] + q_6776[5]) + S_6771.bd_.r().get(i_6775)) + (if (n_6779 != 0) { (q_6776[3] + 0.8) } else { ((-(q_6776[3])) - 0.8) }))));;
                    y1_6781 = m::min(63.0, q_6776[1]);;
                    y_6777 = (q_6776[2] + ((if (n_6779 != 0) { 2 } else { 1 }) as f64));;
                    'l3: while (y_6777 < y1_6781) {
                        'c3: {
                            if (((y_6777 - q_6776[2]) / (y1_6781 - q_6776[2])) > (f_6780 * 1.2)) {
                                break 'l3;
                            }
                            if (self.f_hsh_84_0((((i32f((y_6777 - ((i32f((t_6772 * ((24 + (i_6775 % 5)) as f64))) | i32i(0)) as f64))) >> (1 & 31)) + (i_6775 * 31)) + (n_6779 * 7))) < 0.34) {
                                break 'c3;
                            }
                            self.f_px_20_4(x_6778, y_6777, &(if ((y_6777 - q_6776[2]) < 4.0) { c_6774.wh_.get() } else { c_6774.rn_.get() }), 0.85);
                            if ((q_6776[3] > 3.0) && (self.f_hsh_84_1((y_6777 + (i_6775 as f64))) > 0.4)) {
                                self.f_px_20_4((x_6778 + (if (n_6779 != 0) { 1 } else { (-1) })), y_6777, &c_6774.rn_.get(), 0.5);
                            }
                        }
                        y_6777 = y_6777 + 1.0;
                    }
                    n_6779 = n_6779 + 1;
                }
                if ((f_6780 > 0.8) && ((((t_6772 * 2.0) + (i_6775 as f64)) % 3.0) < 0.06)) {
                    self.f_wring_948(&S_6771, (q_6776[0] + ((if ((i32i(i_6775) & i32i(1)) != 0) { 4 } else { (-4) }) as f64)), (q_6776[1] + 2.0));
                }
            }
            i_6775 = i_6775 + 1;
        }
    }

    fn f_ground0_946(&self, S_6732: &R<S6>, x_6733: f64) -> f64 {
        return (if (x_6733 >= 96.0) { (58.0 + (self.f_hsh_84_1(x_6733) * 5.0)) } else { (46.0 + (self.f_hsh_84_1((x_6733 * 1.7)) * 17.0)) });
    }

    fn f_fallTick_947(&self, S_6734: &R<S6>, n_6735: i64, dt_6736: f64, w_6737: &Ta<f64>, first_6738: bool, WI_6739: f64) {
        let mut i_6740: i64 = 0;
        let mut p_6741: R<S21> = <R<S21>>::u();
        let mut kind_6742: i64 = 0;
        let mut vy_6743: f64 = f64::NAN;
        let mut i_3_9547: i64 = 0;
        kind_6742 = (if (w_6737.get(9) > 0.5) { 3 } else { (if (w_6737.get(8) > 0.5) { 2 } else { (if (w_6737.get(7) > 0.5) { 1 } else { 0 }) }) });
        'l1: while (S_6734.pt_.r().len() < 210) {
            i_6740 = S_6734.pt_.r().len();;
            let _ = S_6734.pt_.get().push({ let t0: f64 = (((self.f_hsh_84_1(((i_6740 as f64) * 3.1)) * 140.0) - 4.0) + 1e-9); let t1: f64 = (((self.f_hsh_84_1(((i_6740 as f64) * 7.7)) * 70.0) - 6.0) + 1e-9); let t2: f64 = self.f_hsh_84_1(((i_6740 as f64) * 5.3)); let t3: f64 = (kind_6742 as f64); let t4: f64 = 0.0; let t5: f64 = 1e-9; let t6: f64 = 1e-9; let t7: f64 = 0.0; let t8: f64 = 40.5; R::new(S21 { x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), k_: Cell::new(t3), on_: Cell::new(t4), vy_: Cell::new(t5), vx_: Cell::new(t6), b_: Cell::new(t7), g_: Cell::new(t8) }) });
        }
        i_3_9547 = 0;;
        'l2: while (i_3_9547 < 210) {
            'c2: {
                p_6741 = S_6734.pt_.r().get(i_3_9547);;
                if !tr(p_6741.on_.get()) {
                    if ((i_3_9547 < n_6735) && (first_6738 || (self.f_hsh_84_1((((i_3_9547 as f64) * 1.7) + (i64f(m::floor((S_6734.d[3].get() * 4.0))) as f64))) < 0.12))) {
                        p_6741.on_.set(1.0);;
                        p_6741.k_.set((kind_6742 as f64));;
                        p_6741.b_.set(0.0);;
                        if !first_6738 {
                            p_6741.y_.set((-2.0 - (p_6741.z_.get() * 14.0)));;
                        }
                        {  let t9 = ((self.f_hsh_84_1((((i_3_9547 as f64) * 3.3) + S_6734.d[3].get())) * 150.0) - 6.0); p_6741.x_.set(t9); };
                        {  let t10 = self.f_ground0_946(&S_6734, p_6741.x_.get()); p_6741.g_.set(t10); };
                        p_6741.vy_.set(0.0);;
                        p_6741.vx_.set(0.0);;
                    } else {
                        break 'c2;
                    }
                }
                if (p_6741.k_.get() == 0.0) {
                    vy_6743 = ((60.0 + (p_6741.z_.get() * 24.0)) + (30.0 * w_6737.get(6)));;
                    {  let t11 = p_6741.y_.get(); let t12 = (t11 + (vy_6743 * dt_6736)); p_6741.y_.set(t12);  };
                    {  let t13 = p_6741.x_.get(); let t14 = (t13 - (((WI_6739 * vy_6743) * 0.55) * dt_6736)); p_6741.x_.set(t14);  };
                } else {
                    if (p_6741.k_.get() == 1.0) {
                        if (p_6741.b_.get() == 0.0) {
                            {  let t15 = p_6741.y_.get(); let t16 = (t15 + (58.0 * dt_6736)); p_6741.y_.set(t16);  };
                            if (p_6741.y_.get() >= p_6741.g_.get()) {
                                p_6741.y_.set(p_6741.g_.get());;
                                p_6741.b_.set(1.0);;
                                p_6741.vy_.set((-14.0 - (14.0 * p_6741.z_.get())));;
                                p_6741.vx_.set(((p_6741.z_.get() - 0.5) * 16.0));;
                                if ((i_3_9547 % 3) == 0) {
                                    self.f_wring_948(&S_6734, p_6741.x_.get(), p_6741.g_.get());
                                }
                            }
                        } else {
                            {  let t17 = p_6741.vy_.get(); let t18 = (t17 + (70.0 * dt_6736)); p_6741.vy_.set(t18);  };
                            {  let t19 = p_6741.y_.get(); let t20 = (t19 + (p_6741.vy_.get() * dt_6736)); p_6741.y_.set(t20);  };
                            {  let t21 = p_6741.x_.get(); let t22 = (t21 + (p_6741.vx_.get() * dt_6736)); p_6741.x_.set(t22);  };
                            if (p_6741.y_.get() > p_6741.g_.get()) {
                                p_6741.y_.set(99.0);;
                            }
                        }
                    } else {
                        if (p_6741.k_.get() == 2.0) {
                            {  let t23 = p_6741.y_.get(); let t24 = (t23 + ((34.0 + (p_6741.z_.get() * 12.0)) * dt_6736)); p_6741.y_.set(t24);  };
                            {  let t25 = p_6741.x_.get(); let t26 = (t25 - ((5.0 + (WI_6739 * 10.0)) * dt_6736)); p_6741.x_.set(t26);  };
                        } else {
                            {  let t27 = p_6741.y_.get(); let t28 = (t27 + ((7.0 + (p_6741.z_.get() * 5.0)) * dt_6736)); p_6741.y_.set(t28);  };
                            {  let t29 = p_6741.x_.get(); let t30 = (t29 + (((m::sin(((S_6734.d[3].get() * 0.9) + (i_3_9547 as f64))) * 2.4) - 1.5) * dt_6736)); p_6741.x_.set(t30);  };
                        }
                    }
                }
                if ((((p_6741.y_.get() >= p_6741.g_.get()) && (p_6741.k_.get() != 1.0)) || (p_6741.y_.get() > 64.0)) || (p_6741.x_.get() < -8.0)) {
                    if ((p_6741.k_.get() == 0.0) && ((i_3_9547 % 3) == 0)) {
                        self.f_wring_948(&S_6734, p_6741.x_.get(), p_6741.g_.get());
                    }
                    p_6741.on_.set(((if (i_3_9547 < n_6735) { 1 } else { 0 }) as f64));;
                    p_6741.k_.set((kind_6742 as f64));;
                    p_6741.b_.set(0.0);;
                    {  let t31 = (-2.0 - (self.f_hsh_84_1(((i_3_9547 as f64) + S_6734.d[3].get())) * 8.0)); p_6741.y_.set(t31); };
                    {  let t32 = ((self.f_hsh_84_1((((i_3_9547 as f64) * 3.3) + S_6734.d[3].get())) * 158.0) - 6.0); p_6741.x_.set(t32); };
                    {  let t33 = self.f_ground0_946(&S_6734, p_6741.x_.get()); p_6741.g_.set(t33); };
                }
            }
            i_3_9547 = i_3_9547 + 1;
        }
    }

    fn f_fallPx_949(&self, S_6747: &R<S6>, c_6748: &R<S15>, w_6749: &Ta<f64>, WI_6750: f64) {
        let mut i_6751: i64 = 0;
        let mut p_6752: R<S21> = <R<S21>>::u();
        let mut x_6753: f64 = f64::NAN;
        let mut y_6754: f64 = f64::NAN;
        let mut j_6755: f64 = f64::NAN;
        let mut L_6756: f64 = f64::NAN;
        let mut j_2_9555: i64 = 0;
        i_6751 = 0;;
        'l1: while (i_6751 < 210) {
            'c1: {
                p_6752 = S_6747.pt_.r().get(i_6751);;
                if !tr(p_6752.on_.get()) {
                    break 'c1;
                }
                x_6753 = p_6752.x_.get();;
                y_6754 = p_6752.y_.get();;
                if (y_6754 < -5.0) {
                    break 'c1;
                }
                j_6755 = (if ((x_6753 < 62.0) && (y_6754 < 18.0)) { 0.5 } else { 1.0 });;
                if (p_6752.k_.get() == 0.0) {
                    L_6756 = (if (p_6752.z_.get() > 0.45) { (4.0 + (w_6749.get(6) * 2.0)) } else { 3.0 });;
                    j_2_9555 = 0;;
                    'l2: while ((j_2_9555 as f64) < L_6756) {
                        self.f_px_20_0((x_6753 + (((j_2_9555 as f64) * WI_6750) * 0.55)), (y_6754 - (j_2_9555 as f64)), &c_6748.rn_.get(), ((if ((x_6753 < 62.0) && (y_6754 < 18.0)) { 0.36 } else { 0.7 }) * (if (p_6752.z_.get() > 0.45) { 1.0 } else { 0.6 })));
                        j_2_9555 = j_2_9555 + 1;
                    }
                } else {
                    if (p_6752.k_.get() == 1.0) {
                        self.f_px_20_0(x_6753, y_6754, &Arr::of(vec![255.0, 255.0, 255.0]), j_6755);
                        if (p_6752.z_.get() > 0.3) {
                            self.f_px_20_0((x_6753 + 1.0), y_6754, &c_6748.hs_.get(), j_6755);
                            self.f_px_20_0(x_6753, (if ((y_6754 + 1.0) > 63.0) { 63.0 } else { (y_6754 + 1.0) }), &c_6748.hs_.get(), j_6755);
                        }
                    } else {
                        if (p_6752.k_.get() == 2.0) {
                            if ((i_6751 % 3) != 0) {
                                self.f_px_20_0(x_6753, y_6754, &c_6748.rn_.get(), (0.8 * j_6755));
                                self.f_px_20_0(x_6753, (y_6754 - 1.0), &c_6748.rn_.get(), (0.6 * j_6755));
                            } else {
                                self.f_px_20_0(x_6753, y_6754, &c_6748.wh_.get(), j_6755);
                                self.f_px_20_0((x_6753 + 1.0), y_6754, &c_6748.wh_.get(), (0.8 * j_6755));
                            }
                        } else {
                            self.f_px_20_0(x_6753, y_6754, &c_6748.wh_.get(), j_6755);
                            if (p_6752.z_.get() > 0.55) {
                                self.f_px_20_0((x_6753 + 1.0), y_6754, &c_6748.wh_.get(), j_6755);
                                self.f_px_20_0(x_6753, (y_6754 + 1.0), &c_6748.wh_.get(), j_6755);
                                self.f_px_20_0((x_6753 + 1.0), (y_6754 + 1.0), &c_6748.wh_.get(), (j_6755 * 0.8));
                            }
                        }
                    }
                }
            }
            i_6751 = i_6751 + 1;
        }
    }

    fn f_calm_965(&self, S_6928: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6929: i64 = 0;
        i_6929 = 0;
        'l1: while (i_6929 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6929, (i32i((i32i(l_g_fb_5.geti(i_6929)) & i32i(252))) | i32i(2)));;
            i_6929 = i_6929 + 1;
        }
    }

    fn f_anon_959(&self, c_6825: &R<S7>, o_6826: &R<S0>) {
        let mut k_6827: R<S10> = <R<S10>>::u();
        let mut S_6828: R<S6> = <R<S6>>::u();
        let mut first_6829: bool = false;
        let mut dt_6830: f64 = f64::NAN;
        let mut t_6831: f64 = f64::NAN;
        let mut i_6832: i64 = 0;
        let mut j_6833: f64 = f64::NAN;
        let mut q_6834: f64 = f64::NAN;
        let mut a_6835: f64 = f64::NAN;
        let mut x_6836: i64 = 0;
        let mut y_6837: i64 = 0;
        let mut n_6838: i64 = 0;
        let mut r_6839: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6840: f64 = f64::NAN;
        let mut w_6841: Ta<f64> = <Ta<f64>>::u();
        let mut wg_6842: Ta<f64> = <Ta<f64>>::u();
        let mut D_6843: f64 = f64::NAN;
        let mut U_6844: f64 = f64::NAN;
        let mut N_6845: f64 = f64::NAN;
        let mut v_6846: Ta<f64> = <Ta<f64>>::u();
        let mut late_6847: bool = false;
        let mut dark_6848: f64 = f64::NAN;
        let mut ct_6849: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6850: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6851: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6852: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6853: Arr<f64> = <Arr<f64>>::u();
        let mut ca_6854: Arr<f64> = <Arr<f64>>::u();
        let mut cb_6855: Arr<f64> = <Arr<f64>>::u();
        let mut fa_6856: Arr<f64> = <Arr<f64>>::u();
        let mut ov_6857: f64 = f64::NAN;
        let mut sunv_6858: f64 = f64::NAN;
        let mut pv_6859: f64 = f64::NAN;
        let mut sto_6860: f64 = f64::NAN;
        let mut fog_6861: f64 = f64::NAN;
        let mut snow_6863: f64 = f64::NAN;
        let mut frz_6864: f64 = f64::NAN;
        let mut slu_6865: f64 = f64::NAN;
        let mut hail_6866: f64 = f64::NAN;
        let mut flood_6867: f64 = f64::NAN;
        let mut fro_6868: f64 = f64::NAN;
        let mut ice_6869: f64 = f64::NAN;
        let mut lamp_6870: f64 = f64::NAN;
        let mut fill_6871: f64 = f64::NAN;
        let mut bx_6872: f64 = f64::NAN;
        let mut by_6873: f64 = f64::NAN;
        let mut bc_6874: Arr<f64> = <Arr<f64>>::u();
        let mut bs_6875: f64 = f64::NAN;
        let mut gx_6876: f64 = f64::NAN;
        let mut gy_6877: f64 = f64::NAN;
        let mut cg_6878: f64 = f64::NAN;
        let mut shp_6879: f64 = f64::NAN;
        let mut p0_6880: f64 = f64::NAN;
        let mut fla_6882: f64 = f64::NAN;
        let mut f10_6883: f64 = f64::NAN;
        let mut f11_6884: f64 = f64::NAN;
        let mut L_6885: R<S11> = <R<S11>>::u();
        let mut dull_6886: f64 = f64::NAN;
        let mut sunl_6887: f64 = f64::NAN;
        let mut sk_6888: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9590: i64 = 0;
        let mut i_3_9591: i64 = 0;
        let mut i_4_9592: i64 = 0;
        let mut i_5_9593: i64 = 0;
        let mut i_6_9594: i64 = 0;
        let mut i_7_9595: i64 = 0;
        let mut i_8_9596: i64 = 0;
        let mut i_9_9597: i64 = 0;
        let mut i_10_9598: i64 = 0;
        let mut i_11_9599: i64 = 0;
        let mut i_12_9600: i64 = 0;
        let mut i_13_9601: i64 = 0;
        let mut i_14_9602: i64 = 0;
        let mut i_15_9603: i64 = 0;
        let mut i_16_9604: i64 = 0;
        let mut i_17_9605: i64 = 0;
        let mut i_18_9606: i64 = 0;
        let mut i_19_9607: i64 = 0;
        let mut i_20_9608: i64 = 0;
        let mut x_2_9609: f64 = f64::NAN;
        let mut a_2_9610: f64 = f64::NAN;
        let mut a_3_9611: f64 = f64::NAN;
        let mut a_4_9612: f64 = f64::NAN;
        let mut a_5_9613: f64 = f64::NAN;
        let mut a_6_9614: f64 = f64::NAN;
        let mut a_7_9615: f64 = f64::NAN;
        let mut a_8_9616: f64 = f64::NAN;
        let mut a_9_9617: f64 = f64::NAN;
        let mut a_10_9618: f64 = f64::NAN;
        let mut a_11_9619: f64 = f64::NAN;
        let mut a_12_9620: f64 = f64::NAN;
        let mut a_13_9621: f64 = f64::NAN;
        let mut y_2_9622: i64 = 0;
        let mut y_3_9623: i64 = 0;
        let mut y_4_9624: i64 = 0;
        let mut y_5_9625: i64 = 0;
        let mut q_2_9626: f64 = f64::NAN;
        let mut q_3_9627: f64 = f64::NAN;
        let mut q_4_9628: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9629: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9630: R<S12> = <R<S12>>::u();
        let mut q_7_9631: f64 = f64::NAN;
        let mut q_8_9632: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_9_9633: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_10_9634: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_11_9635: R<S13> = <R<S13>>::u();
        let mut q_12_9636: [f64; 8] = <[f64; 8]>::u();
        let mut q_13_9637: R<S14> = <R<S14>>::u();
        let mut q_14_9638: R<S15> = <R<S15>>::u();
        let mut r_3_9640: f64 = f64::NAN;
        let mut r_4_9641: f64 = f64::NAN;
        let mut r_5_9642: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut r_6_9643: R<S16> = <R<S16>>::u();
        let mut j_3_9645: f64 = f64::NAN;
        let mut j_4_9646: i64 = 0;
        let mut n_2_9647: f64 = f64::NAN;
        k_6827 = self.f_wk_88(&c_6825, &o_6826);
        S_6828 = c_6825.st_.r().sp_puls_.get();
        first_6829 = !S_6828.clone().some();
        dt_6830 = k_6827.dt_.get();
        t_6831 = k_6827.t_.get();
        if !S_6828.clone().some() {
            S_6828 = { let t0 = c_6825.st_.get(); let t1 = R::new(S6 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), star_: JC::new(<Arr<R<S12>>>::u()), nz_: JC::new(<Ta<f32>>::u()), oc_: JC::new(<Arr<Ta<f32>>>::u()), gn_: JC::new(<Ta<f32>>::u()), cu_: JC::new(<Arr<R<S20>>>::u()), bm_: JC::new(<Ta<f32>>::u()), bg_: JC::new(<Ta<u8>>::u()), fc_: JC::new(<Ta<u8>>::u()), gy_: JC::new(<Ta<f32>>::u()), sh0_: JC::new(<Ta<f32>>::u()), nb_: JC::new(<Ta<f32>>::u()), sy_: JC::new(<Ta<i16>>::u()), mp_: JC::new(<Ta<u8>>::u()), so_: JC::new(<Ta<f32>>::u()), gp_: JC::new(<Ta<f32>>::u()), isl_: JC::new(<Arr<[f64; 2]>>::u()), zn_: JC::new(<Ta<f32>>::u()), sh_: JC::new(<Arr<[f64; 5]>>::u()), v_: JC::new(<Ta<f64>>::u()), vg_: JC::new(<Ta<f64>>::u()), pr_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), wg_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), sk_: JC::new(<Ta<f32>>::u()), lv_: JC::new(<Arr<Arr<f64>>>::u()), al_: JC::new(<Ta<f32>>::u()), cc_: JC::new(<Arr<Arr<f64>>>::u()), tc_: JC::new(<Arr<Arr<f64>>>::u()), mc_: JC::new(<Arr<Arr<f64>>>::u()), gc_: JC::new(<R<S13>>::u()), rc_: JC::new(<R<S14>>::u()), fc2_: JC::new(<R<S15>>::u()), wc_: JC::new(<R<S16>>::u()), rn_: JC::new(<Arr<f64>>::u()), cx_: JC::new(<Arr<f64>>::u()), pt_: JC::new(<Arr<R<S21>>>::u()), rg_: JC::new(<Arr<R<S22>>>::u()), cl_: JC::new(<Arr<Arr<f64>>>::u()), R_: JC::new(<Ta<f64>>::u()), lv2_: JC::new(<Ta<f64>>::u()), bd_: JC::new(<Ta<f64>>::u()), li_: JC::new(<Ta<f64>>::u()), cap_: JC::new(<Ta<f64>>::u()), up_: JC::new(<Ta<u8>>::u()), sl_: JC::new(<Ta<u8>>::u()), FR_: JC::new(<Ta<f64>>::u()), drp_: JC::new(<Arr<f64>>::u()), h1_: JC::new(<Ta<f64>>::u()), h2_: JC::new(<Ta<f64>>::u()), ht_: JC::new(<Ta<f64>>::u()), L_: JC::new(<R<S11>>::u()), sp_: JC::new(<Arr<Arr<f64>>>::u()) }); t0.sp_puls_.set(t1.clone()); t1 };;
            self.f_build_910(&S_6828);
        }
        sc_6840 = (if (o_6826.page_.get().some() && !((self.g_IX_6138.dg(o_6826.page_.get())).is_nan())) { self.g_IX_6138.dg(o_6826.page_.get()) } else { ((if (k_6827.wx_.get() == Sym(136)) { (if (k_6827.wind_.get() > ((if (S_6828.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6827.wx_.get() == Sym(137)) { 3 } else { (if (k_6827.wx_.get() == Sym(133)) { 5 } else { (if (k_6827.wx_.get() == Sym(135)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6829 {
            self.f_init_955(&S_6828, sc_6840, &k_6827);
        }
        if !same(S_6828.d[0].get(), sc_6840) {
            S_6828.d[0].set(sc_6840);;
            S_6828.d[1].set(0.0);;
        }
        {  let t2 = S_6828.d[1].get(); let t3 = (t2 + dt_6830); S_6828.d[1].set(t3);  };
        {  let t4 = S_6828.d[3].get(); let t5 = (t4 + dt_6830); S_6828.d[3].set(t5);  };
        {  let t6 = S_6828.d[2].get(); let t7 = (t6 + self.f_clamp_2_1((k_6827.el_.get() - S_6828.d[2].get()), ((-0.06) * dt_6830), (0.06 * dt_6830))); S_6828.d[2].set(t7);  };
        k_6827.el_.set(S_6828.d[2].get());;
        self.f_weigh_935(&S_6828, sc_6840, dt_6830);
        w_6841 = S_6828.w_.get();
        wg_6842 = S_6828.wg_.get();
        D_6843 = self.f_num3_616(&k_6827, 1.0, 0, 0);
        U_6844 = self.f_num3_616(&k_6827, 0.0, 1, 0);
        N_6845 = self.f_num3_616(&k_6827, 0.0, 0, 1);
        v_6846 = S_6828.v_.get();
        late_6847 = ((S_6828.d[1].get() > 5.0) || first_6829);
        dark_6848 = m::min(1.0, (U_6844 + N_6845));
        S_6828.dw_.r().set(0, D_6843);;
        S_6828.dw_.r().set(1, U_6844);;
        S_6828.dw_.r().set(2, N_6845);;
        i_6832 = 0;;
        'l1: while (i_6832 < 8) {
            self.f_tone_936(&S_6828, i_6832, &(if ((i_6832 == 3) || (i_6832 == 4)) { wg_6842.clone() } else { w_6841.clone() }), &S_6828.pc_.r().get(i_6832));
            i_6832 = i_6832 + 1;
        }
        ct_6849 = S_6828.pc_.r().get(0);
        cm_6850 = S_6828.pc_.r().get(1);
        cl_6851 = S_6828.pc_.r().get(2);
        gl_6852 = S_6828.pc_.r().get(3);
        gd_6853 = S_6828.pc_.r().get(4);
        ca_6854 = S_6828.pc_.r().get(5);
        cb_6855 = S_6828.pc_.r().get(6);
        fa_6856 = S_6828.pc_.r().get(7);
        ov_6857 = self.f_val_937(&self.g_OV_6140, &w_6841);
        sunv_6858 = self.f_val_937(&self.g_SV_6141, &w_6841);
        pv_6859 = self.f_val_937(&self.g_PV_6144, &w_6841);
        sto_6860 = v_6846.get(11);
        fog_6861 = self.f_smooth01_150_2(v_6846.get(4), 0, 1);
        snow_6863 = self.f_eas_960(Sym(135), ((if ((sc_6840 == 9.0) && (S_6828.d[1].get() > 4.0)) { 1 } else { 0 }) as f64), 13, 12, &S_6828, first_6829, dt_6830);
        frz_6864 = self.f_eas_960(Sym(138), ((if ((sc_6840 == 9.0) && late_6847) { 1 } else { 0 }) as f64), 13, 11, &S_6828, first_6829, dt_6830);
        slu_6865 = self.f_eas_960(Sym(139), ((if ((sc_6840 == 8.0) && late_6847) { 1 } else { 0 }) as f64), 10, 9, &S_6828, first_6829, dt_6830);
        hail_6866 = self.f_eas_960(Sym(140), ((if ((sc_6840 == 7.0) && late_6847) { 1 } else { 0 }) as f64), 12, 10, &S_6828, first_6829, dt_6830);
        flood_6867 = self.f_eas_960(Sym(141), (if late_6847 { (if (sc_6840 == 6.0) { 1.0 } else { (if ((sc_6840 == 5.0) || (sc_6840 == 11.0)) { 0.4 } else { 0.0 }) }) } else { { let t8 = S_6828.d[14].get(); if tr(t8) { t8 } else { 0.0 } } }), 14, 16, &S_6828, first_6829, dt_6830);
        fro_6868 = self.f_eas_960(Sym(142), (if ((sc_6840 == 8.0) && late_6847) { 1.0 } else { (if ((sc_6840 == 9.0) && late_6847) { 0.25 } else { 0.0 }) }), 11, 8, &S_6828, first_6829, dt_6830);
        ice_6869 = self.f_eas_960(Sym(143), ((if ((sc_6840 == 8.0) && late_6847) { 1 } else { 0 }) as f64), 12, 7, &S_6828, first_6829, dt_6830);
        lamp_6870 = self.f_eas_960(Sym(144), ((if ((((dark_6848 > 0.4) || ((sc_6840 > 3.0) && (sc_6840 < 7.0))) || (sc_6840 == 8.0)) || (sc_6840 == 11.0)) { 1 } else { 0 }) as f64), 3, 3, &S_6828, first_6829, dt_6830);
        fill_6871 = self.f_eas_960(Sym(145), (if late_6847 { (if (sc_6840 == 6.0) { 1.0 } else { (if (sc_6840 == 5.0) { 0.6 } else { (if (sc_6840 == 11.0) { 0.35 } else { 0.0 }) }) }) } else { { let t9 = S_6828.d[15].get(); if tr(t9) { t9 } else { 0.0 } } }), 12, 14, &S_6828, first_6829, dt_6830);
        x_6836 = 0;;
        'l2: while (x_6836 < 128) {
            S_6828.sy_.r().seti(x_6836, i64f(m::round((S_6828.sh0_.r().get(x_6836) - (2.6 * flood_6867)))));;
            x_6836 = x_6836 + 1;
        }
        {  let t10 = S_6828.d[11].get(); let t11 = (t10 + (dt_6830 / 18.0)); S_6828.d[11].set(t11);  };
        if (S_6828.d[11].get() >= 1.0) {
            {  let t12 = S_6828.d[11].get(); let t13 = (t12 - 1.0); S_6828.d[11].set(t13);  };
        }
        a_6835 = (S_6828.d[11].get() - 0.5);;
        {  let t14 = ((58.0 + (60.0 * a_6835)) + (30.0 * m::tan((3.141592653589793 * self.f_clamp_2_1(a_6835, (-0.4995), 0.4995))))); S_6828.d[12].set(t14); };
        x_2_9609 = (S_6828.d[12].get() - 90.0);;
        y_6837 = 44;;
        q_6834 = m::sqrt(((x_2_9609 * x_2_9609) + ((y_6837 * y_6837) as f64)));;
        bx_6872 = (x_2_9609 / q_6834);
        by_6873 = ((y_6837 as f64) / q_6834);
        self.f_beamPx_914(&S_6828.bm_.get(), bx_6872, by_6873);
        bc_6874 = self.f_mix_4(&(if (N_6845 > 0.5) { Arr::of(vec![168.0, 240.0, 255.0]) } else { Arr::of(vec![224.0, 255.0, 255.0]) }), &Arr::of(vec![255.0, 244.0, 224.0]), (U_6844 * 0.4));
        bs_6875 = ((((0.3 * D_6843) + (0.36 * U_6844)) + (0.38 * N_6845)) * (1.0 + (0.25 * v_6846.get(4))));
        q_2_9626 = ((-0.82) + (0.34 * self.f_clamp_2_0(((S_6828.d[12].get() - 64.0) / 60.0), (-1), 1)));;
        a_2_9610 = (0.12 * dt_6830);;
        {  let t15 = (if first_6829 { q_2_9626 } else { (S_6828.d[13].get() + self.f_clamp_2_1((q_2_9626 - S_6828.d[13].get()), (-a_2_9610), a_2_9610)) }); S_6828.d[13].set(t15); };
        gx_6876 = self.f_num3_616(&k_6827, 70.5, 62, 62);
        gy_6877 = self.f_num3_616(&k_6827, 8.0, 34, 48);
        cg_6878 = 0.0;
        self.f_clouds_938(&S_6828, sc_6840, dt_6830, first_6829);
        i_2_9590 = 0;;
        'l3: while (i_2_9590 < 2) {
            cg_6878 = m::max(cg_6878, self.f_clamp_2_0(((((S_6828.cu_.r().at(i_2_9590).w_.get() * 0.5) + 3.0) - m::abs(((S_6828.cx_.r().get(i_2_9590) + (S_6828.cu_.r().at(i_2_9590).w_.get() / 2.0)) - gx_6876))) / 6.0), 0, 1));;
            i_2_9590 = i_2_9590 + 1;
        }
        shp_6879 = self.f_smooth01_150_3(v_6846.get(1), 0.1, 0.9);
        p0_6880 = (((S_6828.d[3].get() * 5.0) % 190.0) - 30.0);
        if first_6829 {
            S_6828.d[16].set(p0_6880);;
        }
        {  let t16 = S_6828.d[9].get(); let t17 = (t16 + dt_6830); S_6828.d[9].set(t17);  };
        if (S_6828.d[9].get() > 6.4) {
            S_6828.d[9].set(0.0);;
            S_6828.d[10].set(((S_6828.d[10].get() + 1.0) % 5.0));;
        }
        q_3_9627 = S_6828.d[9].get();;
        fla_6882 = ((self.f_smooth01_150_4(q_3_9627, 0.1, 1) * (1.0 - self.f_smooth01_150_3(q_3_9627, 1.2, 2.6))) + ((0.45 * self.f_smooth01_150_0(q_3_9627, 2, 2.7)) * (1.0 - self.f_smooth01_150_4(q_3_9627, 2.8, 4))));
        f10_6883 = (fla_6882 * v_6846.get(10));
        f11_6884 = (fla_6882 * self.f_smooth01_150_4(sto_6860, 0.4, 1));
        L_6885 = S_6828.L_.get();
        dull_6886 = m::min(1.0, ov_6857);
        sunl_6887 = m::max(sunv_6858, (0.7 * w_6841.get(10)));
        L_6885.m_.set((((D_6843 * ((1.0 - (0.12 * dull_6886)) - (0.14 * sto_6860))) + (0.66 * U_6844)) + (0.6 * N_6845)));;
        q_4_9628 = self.f_mix_4(&self.f_mix_4(&gd_6853, &cm_6850, 0.5), &(if (N_6845 > U_6844) { Arr::of(vec![60.0, 72.0, 160.0]) } else { Arr::of(vec![108.0, 68.0, 104.0]) }), 0.35);;
        a_3_9611 = ((((0.06 * D_6843) * dull_6886) + (0.26 * U_6844)) + (0.32 * N_6845));;
        i_3_9591 = 0;;
        'l4: while (i_3_9591 < 3) {
            L_6885.a_.r().set(i_3_9591, (q_4_9628.get(i_3_9591) * a_3_9611));;
            i_3_9591 = i_3_9591 + 1;
        }
        {  let t18 = self.f_mix_4(&gl_6852, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55); L_6885.sc_.set(t18); };
        sk_6888 = S_6828.sk_.get();
        y_2_9622 = 0;;
        'l5: while (y_2_9622 < (36 + 3)) {
            a_4_9612 = (((i64f(m::floor(((y_2_9622 as f64) / 3.0))) * 3) as f64) / 35.0);;
            if (a_4_9612 < 0.5) {
                q_5_9629 = ct_6849.clone();;
                r_6839 = cm_6850.clone();;
                a_4_9612 = (a_4_9612 * 2.0);;
            } else {
                q_5_9629 = cm_6850.clone();;
                r_6839 = cl_6851.clone();;
                a_4_9612 = m::min(1.0, ((a_4_9612 * 2.0) - 1.0));;
            }
            j_6833 = ((f10_6883 * 22.0) + (f11_6884 * 20.0));;
            sk_6888.set((y_2_9622 * 3), m::min(255.0, ((q_5_9629.get(0) + ((r_6839.get(0) - q_5_9629.get(0)) * a_4_9612)) + j_6833)));;
            sk_6888.set(((y_2_9622 * 3) + 1), m::min(255.0, ((q_5_9629.get(1) + ((r_6839.get(1) - q_5_9629.get(1)) * a_4_9612)) + j_6833)));;
            sk_6888.set(((y_2_9622 * 3) + 2), m::min(255.0, ((q_5_9629.get(2) + ((r_6839.get(2) - q_5_9629.get(2)) * a_4_9612)) + (j_6833 * 1.1))));;
            y_2_9622 = y_2_9622 + 1;
        }
        self.f_skyPx_913(&sk_6888);
        a_5_9613 = (self.f_val_937(&self.g_STV_6142, &w_6841) * (N_6845 + (0.25 * U_6844)));;
        if (a_5_9613 > 0.03) {
            self.f_shell_941(&S_6828, (a_5_9613 * m::min(1.0, ((N_6845 * 1.1) + 0.1))));
            i_4_9592 = 0;;
            'l6: while (i_4_9592 < S_6828.star_.r().len()) {
                q_6_9630 = S_6828.star_.r().get(i_4_9592);;
                self.f_px_20_0(q_6_9630.x_.get(), q_6_9630.y_.get(), &(if (q_6_9630.c_.get() > 0.7) { Arr::of(vec![255.0, 224.0, 176.0]) } else { Arr::of(vec![232.0, 244.0, 255.0]) }), (((a_5_9613 * (if ((q_6_9630.x_.get() < 62.0) && (q_6_9630.y_.get() < 18.0)) { 0.5 } else { 1.0 })) * q_6_9630.b_.get()) * (0.8 + (0.2 * m::sin(((t_6831 * 0.7) + q_6_9630.p_.get()))))));
                if (q_6_9630.big_.get() && (q_6_9630.x_.get() > 62.0)) {
                    self.f_px_20_0((q_6_9630.x_.get() + 1.0), q_6_9630.y_.get(), &Arr::of(vec![232.0, 244.0, 255.0]), (a_5_9613 * 0.5));
                }
                i_4_9592 = i_4_9592 + 1;
            }
        }
        if ((U_6844 > 0.02) && ((sunv_6858 > 0.02) || (v_6846.get(10) > 0.1))) {
            self.f_glow_620_0(62, 34, 34, &self.f_mix_4(&cl_6851, &Arr::of(vec![255.0, 240.0, 176.0]), 0.5), ((U_6844 * m::max(sunv_6858, (v_6846.get(10) * 0.7))) * 0.7));
        }
        if ((sunv_6858 > 0.02) && (gy_6877 < 39.0)) {
            if (D_6843 > 0.1) {
                self.f_glow_620_1(gx_6876, gy_6877, 15, &Arr::of(vec![255.0, 244.0, 192.0]), ((0.7 * sunv_6858) * D_6843));
            }
            self.f_aaDisc_622(gx_6876, gy_6877, 4.4, &self.f_mix_4(&Arr::of(vec![255.0, 220.0, 96.0]), &Arr::of(vec![255.0, 176.0, 64.0]), U_6844), sunv_6858);
            self.f_aaDisc_622((gx_6876 - 0.4), (gy_6877 - 0.4), 2.8, &self.f_mix_4(&Arr::of(vec![255.0, 240.0, 160.0]), &Arr::of(vec![255.0, 216.0, 120.0]), U_6844), sunv_6858);
        }
        if (pv_6859 > 0.02) {
            a_6_9614 = m::min(1.0, pv_6859);;
            self.f_glow_620_0(90, 10, 13, &(if (N_6845 > 0.3) { Arr::of(vec![140.0, 232.0, 255.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), (a_6_9614 * (0.62 + (0.1 * m::sin((t_6831 * 0.7))))));
            if (pv_6859 > 0.5) {
                a_7_9615 = ((pv_6859 - 0.5) * 2.0);;
                i_5_9593 = 1;;
                'l7: while (i_5_9593 < 5) {
                    r_3_9640 = (a_7_9615 * (1.0 - ((i_5_9593 as f64) / 5.5)));;
                    self.f_px_20_1((90 - i_5_9593), 10, &Arr::of(vec![255.0, 255.0, 255.0]), r_3_9640);
                    self.f_px_20_1((90 + i_5_9593), 10, &Arr::of(vec![255.0, 255.0, 255.0]), r_3_9640);
                    self.f_px_20_1(90, (10 - i_5_9593), &Arr::of(vec![255.0, 255.0, 255.0]), r_3_9640);
                    self.f_px_20_1(90, (10 + i_5_9593), &Arr::of(vec![255.0, 255.0, 255.0]), r_3_9640);
                    i_5_9593 = i_5_9593 + 1;
                }
                self.f_rect_23((90 - 1), (10 - 1), 3, 3, &Arr::of(vec![255.0, 255.0, 255.0]), a_7_9615);
            }
        }
        if (ov_6857 > 0.01) {
            {  let t19 = S_6828.d[6].get(); let t20 = (t19 + (dt_6830 * (1.2 + (k_6827.wf_.get() * 7.0)))); S_6828.d[6].set(t20);  };
            i_6_9594 = 0;;
            'l8: while (i_6_9594 < 5) {
                { let t21 = S_6828.lv_.get(); let t22 = i_6_9594; let t23 = self.f_mix_4(&cb_6855, &ca_6854, ((i_6_9594 as f64) / 4.0)); t21.set(t22, t23); };
                i_6_9594 = i_6_9594 + 1;
            }
            q_7_9631 = ((w_6841.get(3) + w_6841.get(5)) + 0.000001);;
            a_8_9616 = (w_6841.get(4) + w_6841.get(8));;
            r_4_9641 = ((w_6841.get(6) + w_6841.get(9)) + w_6841.get(11));;
            j_3_9645 = (((q_7_9631 + a_8_9616) + r_4_9641) + 0.000001);;
            self.f_overPx_916(&S_6828.oc_.get(), (q_7_9631 / j_3_9645), (a_8_9616 / j_3_9645), (r_4_9641 / j_3_9645), &S_6828.lv_.get(), (i32f(S_6828.d[6].get()) | i32i(0)), (m::min(1.0, (ov_6857 * 1.05)) * (1.0 - (0.5 * fog_6861))));
            a_9_9617 = (m::min(1.0, ov_6857) * (((0.2 * D_6843) + (0.26 * U_6844)) + (0.3 * N_6845)));;
            self.f_ellGlow_966((90.0 + (bx_6872 * 26.0)), 9, 34, 13, &bc_6874, (a_9_9617 * self.f_smooth01_150_3(by_6873, 0.03, 0.4)), &S_6828.zn_.get());
        }
        if (S_6828.d[4].get() > 0.0) {
            q_8_9632 = S_6828.cc_.get();;
            {  let t24 = self.f_mix_4(&ca_6854, &Arr::of(vec![255.0, 255.0, 255.0]), (D_6843 * 0.6)); q_8_9632.set(1, t24); };
            {  let t25 = self.f_mix_4(&ca_6854, &cb_6855, 0.4); q_8_9632.set(2, t25); };
            {  let t26 = (if (U_6844 > 0.3) { self.f_mix_4(&cb_6855, &cl_6851, (0.55 * U_6844)) } else { cb_6855.clone() }); q_8_9632.set(3, t26); };
            if (U_6844 > 0.05) {
                {  let t27 = self.f_mix_4(&q_8_9632.get(1), &Arr::of(vec![244.0, 164.0, 144.0]), U_6844); q_8_9632.set(1, t27); };
                {  let t28 = self.f_mix_4(&q_8_9632.get(2), &Arr::of(vec![220.0, 124.0, 152.0]), U_6844); q_8_9632.set(2, t28); };
                {  let t29 = self.f_mix_4(&q_8_9632.get(3), &Arr::of(vec![255.0, 204.0, 148.0]), U_6844); q_8_9632.set(3, t29); };
            }
            i_7_9595 = 2;;
            'l9: while (i_7_9595 >= 0) {
                if (S_6828.cx_.r().get(i_7_9595) < 128.0) {
                    self.f_cloudPx_939(&S_6828.cu_.r().get(i_7_9595), S_6828.cx_.r().get(i_7_9595), vg(&self.g_CY_6195, i_7_9595), &q_8_9632);
                }
                i_7_9595 = i_7_9595 - 1;
            }
        }
        if (v_6846.get(10) > 0.01) {
            q_9_9633 = S_6828.tc_.get();;
            i_8_9596 = 1;;
            'l10: while (i_8_9596 < 7) {
                r_5_9642 = self.g_TCOL_6150.get(i_8_9596);;
                j_4_9646 = 0;;
                'l11: while (j_4_9646 < 3) {
                    q_9_9633.at(i_8_9596).set(j_4_9646, (((vg(&r_5_9642.at(0), j_4_9646) * D_6843) + (vg(&r_5_9642.at(1), j_4_9646) * U_6844)) + (vg(&r_5_9642.at(2), j_4_9646) * N_6845)));;
                    j_4_9646 = j_4_9646 + 1;
                }
                i_8_9596 = i_8_9596 + 1;
            }
            self.f_thunder_940(&S_6828, &q_9_9633, i64f(m::round(((1.0 - self.f_smooth01_150_2(v_6846.get(10), 0, 1)) * 90.0))), f10_6883, S_6828.d[10].get(), v_6846.get(10));
        }
        if (sto_6860 > 0.01) {
            {  let t30 = S_6828.d[7].get(); let t31 = (t30 + (dt_6830 * 5.0)); S_6828.d[7].set(t31);  };
            q_10_9634 = S_6828.mc_.get();;
            q_10_9634.set(0, cb_6855.clone());;
            {  let t32 = self.f_mix_4(&cb_6855, &ca_6854, 0.35); q_10_9634.set(1, t32); };
            {  let t33 = self.f_mix_4(&cb_6855, &ca_6854, 0.62); q_10_9634.set(2, t33); };
            q_10_9634.set(3, ca_6854.clone());;
            {  let t34 = self.f_mix_4(&cb_6855, &ca_6854, 0.2); q_10_9634.set(4, t34); };
            self.f_massPx_917(&S_6828.oc_.r().get(0), &S_6828.nz_.get(), &q_10_9634, sto_6860, (i32f(S_6828.d[7].get()) | i32i(0)), (f11_6884 * 44.0));
        }
        self.f_farPx_918(&S_6828, &self.f_mix_4(&fa_6856, &cl_6851, 0.42), &self.f_mix_4(&fa_6856, &cl_6851, 0.12), &(if (snow_6863 > 0.4) { L_6885.sc_.get() } else { self.f_mix_4(&fa_6856, &cl_6851, 0.62) }));
        {  let t35 = S_6828.d[8].get(); let t36 = (t35 + (dt_6830 * ((3.0 + (11.0 * S_6828.w_.r().get(2))) + (26.0 * S_6828.w_.r().get(11))))); S_6828.d[8].set(t36);  };
        q_11_9635 = S_6828.gc_.get();;
        q_11_9635.gl_.set(gl_6852.clone());;
        q_11_9635.gd_.set(gd_6853.clone());;
        {  let t37 = self.f_mix_4(&gl_6852, &Arr::of(vec![255.0, 255.0, 255.0]), 0.13); q_11_9635.lt_.set(t37); };
        {  let t38 = self.f_mix_4(&gl_6852, &gd_6853, 0.34); q_11_9635.dp_.set(t38); };
        q_11_9635.snow_.set(snow_6863);;
        q_11_9635.slu_.set(slu_6865);;
        q_11_9635.hail_.set(hail_6866);;
        q_11_9635.sh_.set(shp_6879);;
        q_11_9635.s0_.set((0.4 + (0.6 * D_6843)));;
        q_11_9635.bc_.set(bc_6874.clone());;
        q_11_9635.bs_.set((bs_6875 * 1.1));;
        {  let t39 = self.f_mix_4(&gl_6852, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.85 * D_6843) + (0.6 * dark_6848))); q_11_9635.wh_.set(t39); };
        {  let t40 = self.f_mix_4(&gl_6852, &Arr::of(vec![136.0, 168.0, 216.0]), 0.55); q_11_9635.hs_.set(t40); };
        {  let t41 = self.f_mix_4(&gl_6852, &Arr::of(vec![228.0, 240.0, 248.0]), 0.6); q_11_9635.s1_.set(t41); };
        {  let t42 = self.f_mix_4(&gd_6853, &Arr::of(vec![124.0, 140.0, 172.0]), 0.4); q_11_9635.s2_.set(t42); };
        {  let t43 = self.f_mix_4(&gl_6852, &Arr::of(vec![255.0, 255.0, 255.0]), (((0.4 * D_6843) + (0.3 * U_6844)) + (0.25 * N_6845))); q_11_9635.w1_.set(t43); };
        {  let t44 = self.f_mix_4(&q_11_9635.w1_.get(), &gd_6853, 0.24); q_11_9635.w2_.set(t44); };
        self.f_ringing_956(&S_6828, dt_6830, sc_6840, &w_6841, &v_6846);
        i_9_9597 = 0;;
        'l12: while (i_9_9597 < 34) {
            q_12_9636 = self.g_RD_6153.get(i_9_9597);;
            a_10_9618 = (fill_6871 * (if ((i_9_9597 % 3) == 0) { 1.0 } else { (if ((i_9_9597 % 3) == 1) { 0.74 } else { 0.52 }) }));;
            if (fill_6871 > 0.6) {
                a_10_9618 = (a_10_9618 + (((1.0 - a_10_9618) * (fill_6871 - 0.6)) * 2.5));;
            }
            S_6828.lv2_.r().set(i_9_9597, a_10_9618);;
            a_11_9619 = (((v_6846.get(2) * (2.4 + (1.9 * m::sin(((t_6831 * 1.25) + (q_12_9636[0] * 0.055)))))) + (self.f_smooth01_150_2(sto_6860, 0, 1) * (6.6 + (1.9 * m::sin(((t_6831 * 1.7) + (q_12_9636[0] * 0.06))))))) + (0.3 * m::sin(((t_6831 * 0.5) + (i_9_9597 as f64)))));;
            S_6828.bd_.r().set(i_9_9597, (((-a_11_9619) * q_12_9636[6]) * (if (i_9_9597 < 21) { 0.75 } else { 1.0 })));;
            { let t45 = S_6828.li_.get(); let t46 = i_9_9597; let t47 = (sunl_6887 * (1.0 - ((shp_6879 * self.f_patch_961(q_12_9636[0], 44.0, &S_6828)) * 0.9))); t45.set(t46, t47); };
            if (S_6828.sl_.r().geti(i_9_9597) != 0) {
                { let t48 = S_6828.cap_.get(); let t49 = i_9_9597; let t50 = t48.get(t49); let t51 = (t50 - (2.4 * dt_6830)); t48.set(t49, t51);  };
                if (S_6828.cap_.r().get(i_9_9597) < 0.12) {
                    S_6828.sl_.r().seti(i_9_9597, 0);;
                }
            }
            { let t52 = S_6828.cap_.get(); let t53 = i_9_9597; let t54 = self.f_clamp_2_0((S_6828.cap_.r().get(i_9_9597) + (if ((sc_6840 == 9.0) && (S_6828.d[1].get() > 6.0)) { (dt_6830 / 13.0) } else { ((-dt_6830) / 9.0) })), 0, 1); t52.set(t53, t54); };
            i_9_9597 = i_9_9597 + 1;
        }
        self.f_farThings_945(&S_6828, &L_6885, fog_6861, &self.f_mix_4(&fa_6856, &cl_6851, 0.4), &self.f_mix_4(&fa_6856, &cl_6851, 0.25));
        self.f_groundPx_920(&S_6828, &S_6828.gc_.get(), &{ let S_6828 = S_6828.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { w_.f_patch_961(a0_, a1_, &S_6828) }); FnV::of(r_) });
        self.f_obs_942(&S_6828, &L_6885, dark_6848, lamp_6870, snow_6863, ice_6869);
        if (fog_6861 > 0.02) {
            y_3_9623 = 0;;
            'l13: while (y_3_9623 < 64) {
                S_6828.al_.r().set(y_3_9623, (fog_6861 * (if (y_3_9623 < 18) { 0.1 } else { (if (y_3_9623 < 32) { (0.1 + (((y_3_9623 - 18) as f64) * 0.04)) } else { (if (y_3_9623 < 47) { (0.66 - (((y_3_9623 - 32) as f64) * 0.02)) } else { 0.2 }) }) })));;
                y_3_9623 = y_3_9623 + 1;
            }
            self.f_mistPx_919(&S_6828.oc_.r().get(1), &self.f_mix_4(&cl_6851, &gl_6852, 0.25), &S_6828.al_.get(), 16, 50, (i32f((S_6828.d[3].get() * 3.0)) | i32i(0)), &S_6828.bm_.get(), ((26.0 * D_6843) + (50.0 * dark_6848)));
        }
        q_13_9637 = S_6828.rc_.get();;
        q_13_9637.m_.set((L_6885.m_.get() * (1.0 + (0.04 * dull_6886))));;
        q_13_9637.a_.set(L_6885.a_.get());;
        q_13_9637.fr_.set(fro_6868);;
        {  let t55 = self.f_mix_4(&gl_6852, &Arr::of(vec![240.0, 252.0, 255.0]), 0.75); q_13_9637.fc_.set(t55); };
        {  let t56 = self.f_mix_4(&cl_6851, &Arr::of(vec![160.0, 240.0, 255.0]), 0.55); q_13_9637.wt_.set(t56); };
        q_13_9637.sl_.set(((0.34 * N_6845) + (0.16 * U_6844)));;
        q_13_9637.ln_.set((((0.55 * D_6843) + (0.9 * U_6844)) + N_6845));;
        {  let t57 = self.f_mix_4(&cl_6851, &fa_6856, 0.3); q_13_9637.hc_.set(t57); };
        q_13_9637.hz_.set((fog_6861 * 0.5));;
        q_13_9637.hl_.set((hail_6866 * 0.9));;
        q_13_9637.wh_.set(S_6828.gc_.r().wh_.get());;
        q_13_9637.hs_.set(S_6828.gc_.r().hs_.get());;
        q_13_9637.wi_.set((((((0.26 * D_6843) * sunl_6887) + (U_6844 * (0.12 + (0.62 * m::max(sunv_6858, w_6841.get(10)))))) + (f10_6883 * 0.5)) + (f11_6884 * 0.3)));;
        {  let t58 = self.f_mix_4(&cl_6851, &(if (U_6844 > 0.3) { Arr::of(vec![255.0, 200.0, 104.0]) } else { Arr::of(vec![255.0, 244.0, 208.0]) }), 0.55); q_13_9637.wc_.set(t58); };
        q_13_9637.bub_.set((((0.3 + (0.2 * dark_6848)) + (0.4 * w_6841.get(3))) + (0.2 * w_6841.get(4))));;
        q_13_9637.shw_.set((0.4 + (0.8 * (v_6846.get(2) + sto_6860))));;
        q_13_9637.w1_.set(S_6828.gc_.r().w1_.get());;
        q_13_9637.w2_.set(S_6828.gc_.r().w2_.get());;
        S_6828.bg_.r().put(&self.g_fb_5, f64::NAN);
        i_10_9598 = 0;;
        'l14: while (i_10_9598 < 21) {
            self.f_stalk_925(&S_6828, i_10_9598, &q_13_9637, 0);
            self.f_capPx_928(&S_6828, i_10_9598, &q_13_9637);
            i_10_9598 = i_10_9598 + 1;
        }
        if (fog_6861 > 0.02) {
            y_4_9624 = 0;;
            'l15: while (y_4_9624 < 64) {
                S_6828.al_.r().set(y_4_9624, (fog_6861 * (if (y_4_9624 < 24) { 0.0 } else { (if (y_4_9624 < 46) { (((y_4_9624 - 24) as f64) * 0.016) } else { 0.3 }) })));;
                y_4_9624 = y_4_9624 + 1;
            }
            self.f_mistPx_919(&S_6828.oc_.r().get(2), &self.f_mix_4(&cl_6851, &gl_6852, 0.3), &S_6828.al_.get(), 24, 50, (i32f((S_6828.d[3].get() * 5.0)) | i32i(0)), &S_6828.bm_.get(), 30.0);
        }
        a_12_9620 = 0.0;;
        i_11_9599 = 0;;
        'l16: while (i_11_9599 < 3) {
            a_12_9620 = (a_12_9620 + (self.f_val_937(&self.g_AIR_6145.get(i_11_9599), &w_6841) * S_6828.dw_.r().get(i_11_9599)));;
            i_11_9599 = i_11_9599 + 1;
        }
        self.f_airPx_915(&S_6828.bm_.get(), &bc_6874, a_12_9620, m::min(1.0, (ov_6857 + sto_6860)), 47, &S_6828.zn_.get());
        i_12_9600 = 21;;
        'l17: while (i_12_9600 < 34) {
            if (i_12_9600 < 27) {
                self.f_glassFoot_962(&S_6828, i_12_9600, gx_6876, (D_6843 * sunl_6887), (U_6844 * sunv_6858), N_6845, 0);
            }
            i_12_9600 = i_12_9600 + 1;
        }
        S_6828.bg_.r().put(&self.g_fb_5, f64::NAN);
        i_13_9601 = 21;;
        'l18: while (i_13_9601 < 27) {
            self.f_stalk_925(&S_6828, i_13_9601, &q_13_9637, 0);
            self.f_capPx_928(&S_6828, i_13_9601, &q_13_9637);
            i_13_9601 = i_13_9601 + 1;
        }
        r_6_9643 = S_6828.wc_.get();;
        r_6_9643.t_.set(S_6828.d[3].get());;
        r_6_9643.off_.set(S_6828.d[8].get());;
        r_6_9643.amp_.set(((((((0.5 + (0.5 * (w_6841.get(5) + w_6841.get(8)))) + (1.1 * w_6841.get(6))) + (2.2 * w_6841.get(2))) + (3.0 * w_6841.get(11))) - (0.5 * w_6841.get(3))) - (0.4 * w_6841.get(10))));;
        {  let t59 = r_6_9643.amp_.get(); let t60 = (t59 * (1.0 - frz_6864)); r_6_9643.amp_.set(t60);  };
        r_6_9643.wv_.set((((((((0.8 * w_6841.get(2)) + w_6841.get(11)) + (0.45 * w_6841.get(6))) + (0.22 * w_6841.get(5))) + (0.12 * w_6841.get(0))) + (0.2 * w_6841.get(1))) * (1.0 - frz_6864)));;
        {  let t61 = self.f_mix_4(&self.f_mix_4(&gd_6853, &ct_6849, 0.4), &(if (D_6843 > 0.5) { Arr::of(vec![40.0, 88.0, 152.0]) } else { Arr::of(vec![20.0, 28.0, 88.0]) }), 0.45); r_6_9643.w_.set(t61); };
        {  let t62 = self.f_mix_4(&self.f_mix_4(&cl_6851, &cm_6850, 0.35), &Arr::of(vec![200.0, 124.0, 172.0]), ((0.6 * U_6844) * sto_6860)); r_6_9643.lt_.set(t62); };
        r_6_9643.rf_.set(((0.8 - (0.16 * w_6841.get(11))) - (0.12 * w_6841.get(6))));;
        r_6_9643.bc_.set(bc_6874.clone());;
        r_6_9643.bs_.set((bs_6875 * 0.7));;
        r_6_9643.ice_.set(frz_6864);;
        r_6_9643.slu_.set(slu_6865);;
        {  let t63 = self.f_mix_4(&q_13_9637.w1_.get(), &gd_6853, 0.06); r_6_9643.i1_.set(t63); };
        r_6_9643.s1_.set(S_6828.gc_.r().s1_.get());;
        {  let t64 = self.f_mix_4(&S_6828.gc_.r().s1_.get(), &gd_6853, 0.35); r_6_9643.s2_.set(t64); };
        self.f_poolPx_922(&S_6828, &r_6_9643);
        {  let t65 = self.f_mix_4(&cl_6851, &Arr::of(vec![232.0, 248.0, 255.0]), (0.6 - (0.15 * N_6845))); S_6828.rn_.set(t65); };
        i_14_9602 = 27;;
        'l19: while (i_14_9602 < 30) {
            self.f_stalk_925(&S_6828, i_14_9602, &q_13_9637, 1);
            i_14_9602 = i_14_9602 + 1;
        }
        if (hail_6866 > 0.1) {
            self.f_floaters_950(&S_6828, hail_6866, &S_6828.gc_.get());
        }
        i_15_9603 = 21;;
        'l20: while (i_15_9603 < 34) {
            self.f_glassFoot_962(&S_6828, i_15_9603, gx_6876, (D_6843 * sunl_6887), (U_6844 * sunv_6858), N_6845, 1);
            i_15_9603 = i_15_9603 + 1;
        }
        if (S_6828.rg_.r().len() != 0) {
            self.f_rings_931(&S_6828, dt_6830, (((0.75 * D_6843) + dark_6848) * (1.0 - (0.9 * frz_6864))));
        }
        self.f_drop_954(&S_6828, dt_6830, ((((((frz_6864 < 0.1) && (slu_6865 < 0.3)) && (n_6838 != 1)) && !((sc_6840 > 4.0) && (sc_6840 < 8.0))) && (sc_6840 != 11.0)) && (sc_6840 != 2.0)));
        self.f_islet_963(&S_6828, &S_6828.gc_.get(), snow_6863, slu_6865, hail_6866, bs_6875);
        S_6828.bg_.r().put(&self.g_fb_5, f64::NAN);
        i_16_9604 = 27;;
        'l21: while (i_16_9604 < 34) {
            self.f_stalk_925(&S_6828, i_16_9604, &q_13_9637, 0);
            self.f_capPx_928(&S_6828, i_16_9604, &q_13_9637);
            i_16_9604 = i_16_9604 + 1;
        }
        if (S_6828.cl_.r().len() != 0) {
            self.f_clumps_929(&S_6828, dt_6830, &q_13_9637);
        }
        if (ice_6869 > 0.05) {
            self.f_icicles_953(&S_6828, ice_6869, t_6831);
        }
        if (v_6846.get(10) > 0.05) {
            self.f_tips_964(&S_6828, (v_6846.get(10) * (0.35 + (0.65 * fla_6882))), t_6831);
        }
        self.f_notes_933(&S_6828);
        if ((v_6846.get(2) > 0.02) || (sto_6860 > 0.4)) {
            S_6828.sp_.set(Arr::<Arr<f64>>::of(vec![]));; i_17_9605 = 0;;
            'l22: while (i_17_9605 < 5) {
                let _ = S_6828.sp_.get().push(self.f_mix_4(&self.g_RCOL_6158.at(i_17_9605).get(1), &q_13_9637.wc_.get(), 0.45));
                i_17_9605 = i_17_9605 + 1;
            }
        }
        if (v_6846.get(2) > 0.02) {
            self.f_seedPx_951(&S_6828, t_6831, v_6846.get(2));
        }
        if (sto_6860 > 0.4) {
            self.f_seedPx_951(&S_6828, (t_6831 * 1.4), ((sto_6860 - 0.4) * 0.7));
        }
        q_14_9638 = S_6828.fc2_.get();;
        q_14_9638.rn_.set(S_6828.rn_.get());;
        {  let t66 = self.f_mix_4(&gl_6852, &Arr::of(vec![255.0, 255.0, 255.0]), (if (D_6843 > 0.5) { 1.0 } else { 0.7 })); q_14_9638.wh_.set(t66); };
        {  let t67 = self.f_mix_4(&gl_6852, &Arr::of(vec![168.0, 196.0, 232.0]), 0.6); q_14_9638.hs_.set(t67); };
        if (fill_6871 > 0.8) {
            self.f_spoutPx_952(&S_6828, t_6831, self.f_clamp_2_0(((fill_6871 - 0.8) * 5.0), 0, 1), &q_14_9638);
        }
        n_2_9647 = 0.0;;
        i_18_9606 = 5;;
        'l23: while (i_18_9606 < 12) {
            n_2_9647 = (n_2_9647 + (self.g_NP_6143.get(i_18_9606) * (if ((i_18_9606 as f64) == sc_6840) { self.f_smooth01_150_2(S_6828.pr_.r().get(i_18_9606), 0, 1) } else { (S_6828.pr_.r().get(i_18_9606) * S_6828.pr_.r().get(i_18_9606)) })));;
            i_18_9606 = i_18_9606 + 1;
        }
        if ((n_2_9647 > 0.0) || tr(S_6828.d[5].get())) {
            a_13_9621 = (0.12 + (0.7 * w_6841.get(11)));;
            self.f_fallTick_947(&S_6828, (i32f(n_2_9647) | i32i(0)), dt_6830, &w_6841, first_6829, a_13_9621);
            if first_6829 {
                i_19_9607 = 0;;
                'l24: while (i_19_9607 < 40) {
                    self.f_fallTick_947(&S_6828, (i32f(n_2_9647) | i32i(0)), 0.05, &w_6841, false, a_13_9621);
                    i_19_9607 = i_19_9607 + 1;
                }
            }
            self.f_fallPx_949(&S_6828, &q_14_9638, &w_6841, a_13_9621);
            S_6828.d[5].set(0.0);;
            i_20_9608 = 0;;
            'l25: while (i_20_9608 < 210) {
                if tr(S_6828.pt_.r().at(i_20_9608).on_.get()) {
                    S_6828.d[5].set(1.0);;
                    break 'l25;
                }
                i_20_9608 = i_20_9608 + 1;
            }
        }
        if (fog_6861 > 0.02) {
            y_5_9625 = 0;;
            'l26: while (y_5_9625 < 64) {
                S_6828.al_.r().set(y_5_9625, (fog_6861 * (if (y_5_9625 < 46) { 0.0 } else { (0.34 * m::sin(((((y_5_9625 - 46) as f64) / 18.0) * 3.141592653589793))) })));;
                y_5_9625 = y_5_9625 + 1;
            }
            self.f_mistPx_919(&S_6828.oc_.r().get(2), &self.f_mix_4(&cl_6851, &gl_6852, 0.4), &S_6828.al_.get(), 46, 64, (i32f((S_6828.d[3].get() * 6.0)) | i32i(0)), &S_6828.bm_.get(), 30.0);
        }
        self.f_calm_965(&S_6828);
    }

    fn f___frame_968(&self, op_6945: f64, t_6946: f64, dt_6947: f64, tod_6948: Sym, wx_6949: Sym, wind_6950: f64, page_6951: Sym, haze_6952: f64, lights_6953: bool, k_6954: f64, tt_6955: f64, p_6956: f64) {
        let mut o_6957: R<S0> = <R<S0>>::u();
        let mut a_6958: R<S1> = <R<S1>>::u();
        let mut q_6959: R<S2> = <R<S2>>::u();
        let mut q_2_9659: R<S2> = <R<S2>>::u();
        let mut q_4_9661: R<S2> = <R<S2>>::u();
        let mut a_2_9662: R<S1> = <R<S1>>::u();
        let mut a_3_9663: R<S1> = <R<S1>>::u();
        let mut a_4_9664: R<S1> = <R<S1>>::u();
        if (op_6945 == 9.0) {
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S5>>::u()), sp_puls_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6957 = R::new(S0 { tod_: Cell::new(tod_6948), wx_: Cell::new(wx_6949), wind_: Cell::new(wind_6950), haze_: Cell::new(haze_6952), lights_: Cell::new(lights_6953), future_: Cell::new(wx_6949), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6951) });
        self.g___c_308.t_.set(t_6946);;
        self.g___c_308.dt_.set(dt_6947);;
        if (op_6945 == 1.0) {
            q_6959 = self.f_evCtx_154(&o_6957, &self.g___c_308);;
            a_6958 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6954)), t0_: Cell::new(t_6946), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6955), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6958.clone());;
            if (a_6958.d_.r().start_.get()).some() {
                self.call0((a_6958.d_.r().start_.get()), &a_6958.clone(), &q_6959.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6958.skip_.get());;
            self.g___dur_311.set(a_6958.dur_.get());;
            if a_6958.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6945 == 2.0) {
            a_2_9662 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9662.clone().some() {
                a_2_9662.tt_.set(tt_6955);;
                a_2_9662.p_.set(p_6956);;
                if (a_2_9662.d_.r().draw_.get()).some() {
                    q_2_9659 = self.f_evCtx_154(&o_6957, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9662.d_.r().draw_.get()), &a_2_9662.clone(), &q_2_9659.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6945 == 3.0) {
            a_3_9663 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9663.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9663.d_.r().end_.get()).some() {
                    q_4_9661 = self.f_evCtx_154(&o_6957, &self.g___c_308);;
                    self.call2((a_3_9663.d_.r().end_.get()), &a_3_9663.clone(), &q_4_9661.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9664 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9664.clone().some() {
            a_4_9664.tt_.set(tt_6955);;
            a_4_9664.p_.set(p_6956);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_959(&self.g___c_308, &o_6957);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_0(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_4(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7410: i64 = 0;
        let mut y_2_7411: i64 = 0;
        x_2_7410 = i64f(m::floor(x_1316));;
        y_2_7411 = i64f(m::floor(y_1317));;
        if ((((x_2_7410 < 0) || (y_2_7411 < 0)) || (x_2_7410 >= 128)) || (y_2_7411 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7411 * 128) + x_2_7410)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_1(x_2_7410, y_2_7411, &col_1318, a_1319);
    }

    fn f_meteor_648(&self, e_4389: &R<S1>, x0_4390: i64, y0_4391: i64, dx_4392: i64, dy_4393: i64, col_4394: &Arr<f64>) {
        let mut p_4395: f64 = f64::NAN;
        let mut a_4396: f64 = f64::NAN;
        let mut i_4397: i64 = 0;
        let mut u_4398: f64 = f64::NAN;
        p_4395 = e_4389.p_.get();
        a_4396 = self.f_env_151(p_4395, 0.2, 0.7);
        i_4397 = 0;;
        'l1: while (i_4397 < 16) {
            u_4398 = (p_4395 - ((i_4397 as f64) * 0.012));
            self.f_ep_141(((x0_4390 as f64) + ((dx_4392 as f64) * u_4398)), ((y0_4391 as f64) + ((dy_4393 as f64) * u_4398)), &(if (i_4397 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { col_4394.clone() }), (a_4396 * (1.0 - ((i_4397 as f64) / 16.0))));
            i_4397 = i_4397 + 1;
        }
    }

    fn f_anon_958(&self, e_6824: &R<S1>) {
        self.f_meteor_648(&e_6824, 64, 5, (-8), 16, &Arr::of(vec![216.0, 248.0, 255.0]));
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {
            958 => { self.f_anon_958(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
