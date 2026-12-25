// Converted from the JS world "twinsuns" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("twinsuns.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    sp_twin3_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_twin3_: Ld::ld(r) } } }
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
    /// sc since el clk cn live od md wo wf ph tt lsp scar tk tq flood frz big
    d: [Cell<f64>; 19],
    x: Extra<f64>,
    star_: JC<Arr<R<S14>>>,
    nz_: JC<Ta<f32>>,
    oc_: JC<Arr<Ta<f32>>>,
    gn_: JC<Ta<f32>>,
    cu_: JC<Arr<R<S19>>>,
    ht_: JC<Ta<f64>>,
    T_: JC<Ta<u8>>,
    V_: JC<Ta<u8>>,
    E_: JC<Ta<f32>>,
    F_: JC<Ta<f32>>,
    P_: JC<Ta<f32>>,
    O_: JC<Ta<u8>>,
    ry_: JC<Arr<Ta<f32>>>,
    sl_: JC<Arr<Arr<Arr<f64>>>>,
    A_: JC<Ta<f32>>,
    B_: JC<Ta<f32>>,
    M_: JC<Ta<f32>>,
    MC_: JC<Ta<u8>>,
    isl_: JC<Arr<[f64; 4]>>,
    v_: JC<Ta<f64>>,
    vg_: JC<Ta<f64>>,
    pr_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    wg_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    sk_: JC<Ta<f32>>,
    s2_: JC<Ta<f32>>,
    lv_: JC<Arr<Arr<f64>>>,
    al_: JC<Ta<f32>>,
    cc_: JC<Arr<Arr<f64>>>,
    mc_: JC<Arr<Arr<f64>>>,
    cx_: JC<Arr<f64>>,
    pt_: JC<Arr<R<S20>>>,
    rg_: JC<Arr<Arr<f64>>>,
    se_: JC<Arr<Arr<f64>>>,
    sb_: JC<Arr<f64>>,
    sd_: JC<Arr<f64>>,
    wb_: JC<Ta<f64>>,
    th_: JC<Ta<f64>>,
    op_: JC<Ta<f64>>,
    dr_: JC<Ta<f64>>,
    da_: JC<Ta<f64>>,
    db_: JC<Ta<f64>>,
    tip_: JC<Ta<f64>>,
    ta_: JC<Ta<f64>>,
    lx_: JC<Ta<f64>>,
    ly_: JC<Ta<f64>>,
    sf_: JC<R<S21>>,
    g_: JC<R<S13>>,
    hw_: JC<Arr<f64>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), star_: Ld::ld(r), nz_: Ld::ld(r), oc_: Ld::ld(r), gn_: Ld::ld(r), cu_: Ld::ld(r), ht_: Ld::ld(r), T_: Ld::ld(r), V_: Ld::ld(r), E_: Ld::ld(r), F_: Ld::ld(r), P_: Ld::ld(r), O_: Ld::ld(r), ry_: Ld::ld(r), sl_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), M_: Ld::ld(r), MC_: Ld::ld(r), isl_: Ld::ld(r), v_: Ld::ld(r), vg_: Ld::ld(r), pr_: Ld::ld(r), w_: Ld::ld(r), wg_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), sk_: Ld::ld(r), s2_: Ld::ld(r), lv_: Ld::ld(r), al_: Ld::ld(r), cc_: Ld::ld(r), mc_: Ld::ld(r), cx_: Ld::ld(r), pt_: Ld::ld(r), rg_: Ld::ld(r), se_: Ld::ld(r), sb_: Ld::ld(r), sd_: Ld::ld(r), wb_: Ld::ld(r), th_: Ld::ld(r), op_: Ld::ld(r), dr_: Ld::ld(r), da_: Ld::ld(r), db_: Ld::ld(r), tip_: Ld::ld(r), ta_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sf_: Ld::ld(r), g_: Ld::ld(r), hw_: Ld::ld(r) } } }
static K_S8: [Sym; 19] = [Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(144), Sym(146), Sym(205)];
#[inline] fn K_S8_(k: Sym) -> Option<usize> { match k.0 { 189 => Some(0), 190 => Some(1), 191 => Some(2), 192 => Some(3), 193 => Some(4), 194 => Some(5), 195 => Some(6), 196 => Some(7), 197 => Some(8), 198 => Some(9), 199 => Some(10), 200 => Some(11), 201 => Some(12), 202 => Some(13), 203 => Some(14), 204 => Some(15), 144 => Some(16), 146 => Some(17), 205 => Some(18), _ => None } }
impl S8 {
    fn dg(&self, k: Sym) -> f64 { match K_S8_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S8_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S29>>,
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
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    /// fog snow N wa cb U tipg ice ecl ax bx f10 fx wet hail slu frz tws wave flood sh gl ga gb mr
    d: [Cell<f64>; 25],
    x: Extra<f64>,
    am_: JC<Arr<f64>>,
    WA_: JC<Arr<f64>>,
    CB_: JC<Arr<f64>>,
    sn_: JC<Arr<f64>>,
    hz_: JC<Arr<f64>>,
    i1_: JC<Arr<f64>>,
    icc_: JC<Arr<f64>>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    fw_: JC<Arr<f64>>,
    wl_: JC<Arr<f64>>,
    wd_: JC<Arr<f64>>,
    fo_: JC<Arr<f64>>,
    rc_: JC<Arr<f64>>,
    gc_: JC<Arr<f64>>,
    bc_: JC<Arr<f64>>,
    rn_: JC<Arr<f64>>,
    nm_: JC<Arr<f64>>,
    rw_: JC<Arr<f64>>,
    fl_: JC<Ta<f64>>,
    tw_: JC<Ta<f64>>,
    pul_: JC<Ta<f64>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), am_: Ld::ld(r), WA_: Ld::ld(r), CB_: Ld::ld(r), sn_: Ld::ld(r), hz_: Ld::ld(r), i1_: Ld::ld(r), icc_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), fw_: Ld::ld(r), wl_: Ld::ld(r), wd_: Ld::ld(r), fo_: Ld::ld(r), rc_: Ld::ld(r), gc_: Ld::ld(r), bc_: Ld::ld(r), rn_: Ld::ld(r), nm_: Ld::ld(r), rw_: Ld::ld(r), fl_: Ld::ld(r), tw_: Ld::ld(r), pul_: Ld::ld(r) } } }
static K_S13: [Sym; 25] = [Sym(180), Sym(135), Sym(80), Sym(176), Sym(177), Sym(87), Sym(181), Sym(147), Sym(173), Sym(174), Sym(175), Sym(178), Sym(179), Sym(145), Sym(143), Sym(142), Sym(146), Sym(182), Sym(183), Sym(144), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 180 => Some(0), 135 => Some(1), 80 => Some(2), 176 => Some(3), 177 => Some(4), 87 => Some(5), 181 => Some(6), 147 => Some(7), 173 => Some(8), 174 => Some(9), 175 => Some(10), 178 => Some(11), 179 => Some(12), 145 => Some(13), 143 => Some(14), 142 => Some(15), 146 => Some(16), 182 => Some(17), 183 => Some(18), 144 => Some(19), 184 => Some(20), 185 => Some(21), 186 => Some(22), 187 => Some(23), 188 => Some(24), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> f64 { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    l_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
    k_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), l_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r), k_: Ld::ld(r), c_: Ld::ld(r) } } }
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
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S19 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r), vy_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S21 {
    m_: JC<R<S27>>,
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
    w_: Cell<f64>,
    s_: JC<Arr<[f64; 4]>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { w_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S23 {
    y_: Cell<f64>,
    b_: Cell<f64>,
    f_: Cell<f64>,
    c_: JC<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { y_: Ld::ld(r), b_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    p_: JC<Arr<[f64; 3]>>,
    z_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), p_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S25 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 12] = [Sym(136), Sym(206), Sym(207), Sym(137), Sym(180), Sym(133), Sym(208), Sym(143), Sym(209), Sym(135), Sym(210), Sym(134)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 206 => Some(1), 207 => Some(2), 137 => Some(3), 180 => Some(4), 133 => Some(5), 208 => Some(6), 143 => Some(7), 209 => Some(8), 135 => Some(9), 210 => Some(10), 134 => Some(11), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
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
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S27 {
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
    en_: JC<Arr<R<S28>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S28 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S29 {
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 {  } } }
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
    g___c_308: R<S9>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S10>>,
    g_DATA_3697: Arr<R<S4>>,
    g_MAPS_3702: Arr<R<S3>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_IX_6137: R<S25>,
    g_PAL_6138: Arr<Arr<Arr<[f64; 3]>>>,
    g_OV_6139: Arr<f64>,
    g_SV_6140: Arr<f64>,
    g_SL_6141: Arr<f64>,
    g_STV_6142: Arr<f64>,
    g_NP_6143: Arr<f64>,
    g_OPN_6144: Arr<f64>,
    g_DRP_6145: Arr<f64>,
    g_BND_6146: Arr<f64>,
    g_FLO_6147: Arr<f64>,
    g_WAV_6148: Arr<f64>,
    g_SAIL_6149: Arr<R<S24>>,
    g_PLANT_6150: Arr<R<S15>>,
    g_LCOL_6151: Arr<Arr<[f64; 3]>>,
    g_STO_6152: Arr<[f64; 3]>,
    g_RIMC_6153: [f64; 3],
    g_RISC_6154: [f64; 3],
    g_RIM_6155: Arr<R<S23>>,
    g_CU_6156: Arr<R<S22>>,
    g_AC_6161: Ta<f32>,
    g_PX_6162: Ta<f64>,
    g_SX_6163: Ta<f64>,
    g_QX_6164: Ta<f64>,
    g_CAP_6166: Arr<f64>,
    g_WD_6167: Arr<[f64; 5]>,
    g_TX_6171: Ta<f64>,
    g_SP2_6173: Ta<f64>,
    g_SEED_6180: [f64; 3],
    g_SEEDL_6181: [f64; 3],
    g_HUE_6187: Arr<Ta<f64>>,
    g_GLOW_6188: Arr<Ta<f64>>,
    g_CY_6194: [f64; 3],
    g_CS_6195: [f64; 3],
    g_PLM_6201: Arr<[f64; 3]>,
    g_SPT_6209: Arr<[f64; 4]>,
    g_ZERO_6216: Arr<f64>,
    g_NUMS_6217: Arr<Sym>,
    g_WAd_6223: [f64; 3],
    g_WAu_6224: [f64; 3],
    g_WAn_6225: [f64; 3],
    g_CBd_6226: [f64; 3],
    g_CBu_6227: [f64; 3],
    g_CBn_6228: [f64; 3],
    g_SPG_6229: Arr<[f64; 3]>,
    g_PG2_6230: JC<Ta<f32>>,
    g_PP_6231: Cell<f64>,
    g_ECL_6233: [f64; 3],
    g_SRF_6240: Arr<[f64; 4]>,
}
impl Core for W {
    const ID: &'static str = "twinsuns";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_IX_6137: Ld::ld(r), g_PAL_6138: Ld::ld(r), g_OV_6139: Ld::ld(r), g_SV_6140: Ld::ld(r), g_SL_6141: Ld::ld(r), g_STV_6142: Ld::ld(r), g_NP_6143: Ld::ld(r), g_OPN_6144: Ld::ld(r), g_DRP_6145: Ld::ld(r), g_BND_6146: Ld::ld(r), g_FLO_6147: Ld::ld(r), g_WAV_6148: Ld::ld(r), g_SAIL_6149: Ld::ld(r), g_PLANT_6150: Ld::ld(r), g_LCOL_6151: Ld::ld(r), g_STO_6152: Ld::ld(r), g_RIMC_6153: Ld::ld(r), g_RISC_6154: Ld::ld(r), g_RIM_6155: Ld::ld(r), g_CU_6156: Ld::ld(r), g_AC_6161: Ld::ld(r), g_PX_6162: Ld::ld(r), g_SX_6163: Ld::ld(r), g_QX_6164: Ld::ld(r), g_CAP_6166: Ld::ld(r), g_WD_6167: Ld::ld(r), g_TX_6171: Ld::ld(r), g_SP2_6173: Ld::ld(r), g_SEED_6180: Ld::ld(r), g_SEEDL_6181: Ld::ld(r), g_HUE_6187: Ld::ld(r), g_GLOW_6188: Ld::ld(r), g_CY_6194: Ld::ld(r), g_CS_6195: Ld::ld(r), g_PLM_6201: Ld::ld(r), g_SPT_6209: Ld::ld(r), g_ZERO_6216: Ld::ld(r), g_NUMS_6217: Ld::ld(r), g_WAd_6223: Ld::ld(r), g_WAu_6224: Ld::ld(r), g_WAn_6225: Ld::ld(r), g_CBd_6226: Ld::ld(r), g_CBu_6227: Ld::ld(r), g_CBn_6228: Ld::ld(r), g_SPG_6229: Ld::ld(r), g_PG2_6230: Ld::ld(r), g_PP_6231: Ld::ld(r), g_ECL_6233: Ld::ld(r), g_SRF_6240: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_979(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8166: i64 = 0;
        let mut k_3_8167: i64 = 0;
        let mut k_4_8168: i64 = 0;
        let mut i_2_8169: i64 = 0;
        let mut i_3_8170: i64 = 0;
        let mut i_4_8171: i64 = 0;
        let mut p_2_8176: i64 = 0;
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
        i_2_8169 = 0;;
        'l2: while (i_2_8169 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8169 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8169 = i_2_8169 + 1;
        }
        i_3_8170 = 0;;
        'l3: while (i_3_8170 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8170 = i_3_8170 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8171 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8171 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8171 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8171; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8171, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8171, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8166 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8171; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8166) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8167 = (H_3761.geti(i_4_8171) - p_3765);;
                    k_4_8168 = (if (k_3_8167 < (-1)) { 0 } else { (if (k_3_8167 < 0) { 1 } else { (if (k_3_8167 == 0) { 2 } else { (if (k_3_8167 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8176 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8171; let t6 = self.f_sym_594((4096 + (((p_2_8176 * 5) + k_4_8168) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S9>) -> R<S2> {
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
        let mut c_2_7020: Arr<f64> = <Arr<f64>>::u();
        c_2_7020 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7020.get(0));
        g_341 = self.f_lin_9(c_2_7020.get(1));
        b_342 = self.f_lin_9(c_2_7020.get(2));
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
        let mut l_2_7021: f64 = f64::NAN;
        let mut m_2_7022: f64 = f64::NAN;
        let mut s_2_7023: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7021 = ((l_347 * l_347) * l_347);;
        m_2_7022 = ((m_348 * m_348) * m_348);;
        s_2_7023 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7021) - (3.3077115913 * m_2_7022)) + (0.2309699292 * s_2_7023))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7021) + (2.6097574011 * m_2_7022)) - (0.3413193965 * s_2_7023))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7021) - (0.7034186147 * m_2_7022)) + (1.707614701 * s_2_7023))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S18>> = <Arr<R<S18>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S9>, o_814: &R<S0>) -> R<S12> {
        let mut s_815: R<S7> = <R<S7>>::u();
        let mut T_816: R<S16> = <R<S16>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S14>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S14>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S14 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7166: f64 = f64::NAN;
        n_2_7166 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7166 - (i64f(m::floor(n_2_7166)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7166: f64 = f64::NAN;
        n_2_7166 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7166 - (i64f(m::floor(n_2_7166)) as f64));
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
        let mut xf_2_8360: f64 = f64::NAN;
        let mut yf_2_8362: f64 = f64::NAN;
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
                    xf_2_8360 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8362 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8360)) + ((c_4122 - a_4120) * yf_2_8362)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8360) * yf_2_8362))));;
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

    fn f_mkCu_907(&self, q_6248: &R<S22>, n_6249: &Ta<f32>, seed_6250: i64) -> R<S19> {
        let mut h_6251: i64 = 0;
        let mut m_6252: Ta<u8> = <Ta<u8>>::u();
        let mut x_6253: f64 = f64::NAN;
        let mut y_6254: f64 = f64::NAN;
        let mut i_6255: i64 = 0;
        let mut s_6256: [f64; 4] = <[f64; 4]>::u();
        let mut u_6257: f64 = f64::NAN;
        let mut v_6258: f64 = f64::NAN;
        let mut e_6259: f64 = f64::NAN;
        h_6251 = 13;
        m_6252 = Ta::<u8>::new((q_6248.w_.get() * (h_6251 as f64)));
        i_6255 = 0;;
        'l1: while (i_6255 < q_6248.s_.r().len()) {
            s_6256 = q_6248.s_.r().get(i_6255);;
            x_6253 = s_6256[0];;
            'l2: while (x_6253 <= s_6256[1]) {
                y_6254 = (s_6256[2] + ((if (same(x_6253, s_6256[0]) || same(x_6253, s_6256[1])) { 1 } else { 0 }) as f64));;
                'l3: while (y_6254 <= s_6256[3]) {
                    if (x_6253 < q_6248.w_.get()) {
                        u_6257 = (y_6254 - s_6256[2]);;
                        v_6258 = (n_6249.get((((i32f(((y_6254 * 4.0) + (seed_6250 as f64))) & i32i(63)) * 256) + (i32f(((x_6253 * 3.0) + ((seed_6250 * 9) as f64))) & i32i(255)))) * 3.0);;
                        e_6259 = (s_6256[1] - x_6253);;
                        m_6252.setif(((y_6254 * q_6248.w_.get()) + x_6253), (if (y_6254 >= (s_6256[3] - 1.0)) { 3 } else { (if ((u_6257 + (e_6259 * 0.2)) < (2.4 + v_6258)) { 1 } else { 2 }) }));;
                    }
                    y_6254 = y_6254 + 1.0;
                }
                x_6253 = x_6253 + 1.0;
            }
            i_6255 = i_6255 + 1;
        }
        return R::new(S19 { w_: Cell::new(q_6248.w_.get()), h_: Cell::new((h_6251 as f64)), m_: JC::new(m_6252.clone()) });
    }

    fn f_ridge_909(&self, q_6264: &Arr<f64>, l_6265: i64, x_6266: i64, y_6267: i64, bot_6268: f64, top_6269: f64) -> f64 {
        let mut e_6270: f64 = f64::NAN;
        let mut j_6271: i64 = 0;
        let mut a_6272: f64 = f64::NAN;
        let mut u_6273: f64 = f64::NAN;
        e_6270 = 9.0;
        a_6272 = ((bot_6268 - (y_6267 as f64)) / ((bot_6268 - top_6269) + 0.01));
        if (!(l_6265 != 0) || ((y_6267 as f64) < top_6269)) {
            return e_6270;
        }
        j_6271 = 0;;
        'l1: while (j_6271 < q_6264.len()) {
            u_6273 = m::abs((((((x_6266 as f64) + 0.5) - q_6264.get(j_6271)) - (((74.0 - q_6264.get(j_6271)) * (bot_6268 - (y_6267 as f64))) / ((self.g_RIM_6155.at(l_6265).y_.get() - 27.0) + 16.0))) - ((1.6 * m::sin(((a_6272 * 3.0) + ((j_6271 * 2) as f64)))) * (if (l_6265 > 1) { 1.0 } else { 0.4 }))));;
            if ((u_6273 < e_6270) && (a_6272 < (0.45 + (0.9 * self.f_hsh_84_0(((j_6271 * 3) + (l_6265 * 5))))))) {
                e_6270 = u_6273;;
            }
            j_6271 = j_6271 + 1;
        }
        return e_6270;
    }

    fn f_prof_908(&self, p_6260: &Arr<[f64; 3]>, u_6261: f64, i_6262: i64) -> f64 {
        let mut j_6263: i64 = 0;
        let mut u_2_9316: f64 = f64::NAN;
        let mut u_3_9317: f64 = f64::NAN;
        j_6263 = 1;
        'l1: while (j_6263 < p_6260.len()) {
            if (u_6261 <= p_6260.at(j_6263)[0]) {
                u_2_9316 = ((u_6261 - p_6260.at((j_6263 - 1))[0]) / (p_6260.at(j_6263)[0] - p_6260.at((j_6263 - 1))[0]));;
                u_3_9317 = ((((u_2_9316 * u_2_9316) * (3.0 - (2.0 * u_2_9316))) * 0.5) + (u_2_9316 * 0.5));;
                return (vg(&p_6260.at((j_6263 - 1)), i_6262) + ((vg(&p_6260.at(j_6263), i_6262) - vg(&p_6260.at((j_6263 - 1)), i_6262)) * u_3_9317));
            }
            j_6263 = j_6263 + 1;
        }
        return vg(&p_6260.at((p_6260.len() - 1)), i_6262);
    }

    fn f_build_910(&self, S_6274: &R<S8>) {
        let mut x_6275: i64 = 0;
        let mut y_6276: i64 = 0;
        let mut i_6277: i64 = 0;
        let mut j_6278: i64 = 0;
        let mut q_6279: Arr<f64> = <Arr<f64>>::u();
        let mut r_6280: f64 = f64::NAN;
        let mut u_6281: f64 = f64::NAN;
        let mut v_6282: f64 = f64::NAN;
        let mut l_6283: i64 = 0;
        let mut top_6285: f64 = f64::NAN;
        let mut bot_6286: f64 = f64::NAN;
        let mut e_6287: i64 = 0;
        let mut i_2_9319: i64 = 0;
        let mut i_3_9320: f64 = f64::NAN;
        let mut i_4_9321: i64 = 0;
        let mut x_3_9323: i64 = 0;
        let mut x_4_9324: i64 = 0;
        let mut x_5_9325: f64 = f64::NAN;
        let mut j_3_9327: i64 = 0;
        let mut u_3_9329: f64 = f64::NAN;
        let mut u_4_9330: f64 = f64::NAN;
        let mut u_5_9331: f64 = f64::NAN;
        let mut v_3_9333: f64 = f64::NAN;
        let mut v_4_9334: f64 = f64::NAN;
        let mut y_3_9336: f64 = f64::NAN;
        let mut y_4_9337: f64 = f64::NAN;
        let mut e_2_9342: f64 = f64::NAN;
        let mut e_4_9344: f64 = f64::NAN;
        let mut r_3_9346: f64 = f64::NAN;
        {  let t0 = self.f_mkStars_623(70, 27, 57); S_6274.star_.set(t0); };
        {  let t1 = self.f_tile_617(23, 9, 8); S_6274.nz_.set(t1); };
        {  let t2 = Arr::<Ta<f32>>::of(vec![self.f_tile_617(41, 2, 7), self.f_tile_617(17, 3, 5), self.f_tile_617(67, 2, 10)]); S_6274.oc_.set(t2); };
        {  let t3 = self.f_tile_617(83, 6, 10); S_6274.gn_.set(t3); };
        {  let t4 = self.g_CU_6156.clone().map(|b0_: R<S22>, b1_: i64| -> R<S19> { let mut q_6288: R<S22> = b0_; let mut n_6289: i64 = b1_;         return self.f_mkCu_907(&q_6288, &S_6274.nz_.get(), ((n_6289 * 13) + 3));
 }); S_6274.cu_.set(t4); };
        S_6274.ht_.set(Ta::<f64>::new(1024.0));;
        i_6277 = 0;;
        'l1: while (i_6277 < 1024) {
            { let t5 = S_6274.ht_.get(); let t6 = i_6277; let t7 = self.f_hsh_84_1(((i_6277 as f64) * 1.37)); t5.set(t6, t7); };
            i_6277 = i_6277 + 1;
        }
        S_6274.T_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6274.V_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6274.E_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.F_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.P_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.O_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        {  let t8 = self.g_RIM_6155.clone().map(|b0_: R<S23>, b1_: i64| -> Ta<f32> { let mut R_6290: R<S23> = b0_; let mut n_6291: i64 = b1_;         let mut a_6292: Ta<f32> = <Ta<f32>>::u();
        a_6292 = Ta::<f32>::new(128.0);
        x_6275 = 0;;
        'l2: while (x_6275 < 128) {
            j_6278 = 0;;
            'l3: while ((j_6278 < (R_6290.c_.r().len() - 2)) && ((x_6275 as f64) >= R_6290.c_.r().get((j_6278 + 1)))) {
                j_6278 = j_6278 + 1;
            }
            u_6281 = (((x_6275 as f64) - R_6290.c_.r().get(j_6278)) / (R_6290.c_.r().get((j_6278 + 1)) - R_6290.c_.r().get(j_6278)));;
            v_6282 = ((2.0 * u_6281) - 1.0);;
            a_6292.set(x_6275, (((R_6290.y_.get() - (R_6290.b_.get() * 0.5)) + (R_6290.b_.get() * m::sqrt((1.0 - (((v_6282 * v_6282) * v_6282) * v_6282))))) + (0.6 * m::sin((((x_6275 as f64) * 0.05) + ((n_6291 * 2) as f64))))));;
            x_6275 = x_6275 + 1;
        }
        return a_6292.clone();
 }); S_6274.ry_.set(t8); };
        x_3_9323 = 0;;
        'l4: while (x_3_9323 < 128) {
            y_6276 = (27 + 1);;
            'l5: while (y_6276 < 64) {
                i_2_9319 = ((y_6276 * 128) + x_3_9323);;
                l_6283 = 0;;
                'l6: while (l_6283 < 5) {
                    if ((y_6276 as f64) < (S_6274.ry_.r().at(l_6283).get(x_3_9323) + self.g_RIM_6155.at(l_6283).f_.get())) {
                        break 'l6;
                    }
                    l_6283 = l_6283 + 1;
                }
                if (l_6283 > 4) {
                    l_6283 = 4;;
                }
                S_6274.V_.r().seti(i_2_9319, l_6283);;
                bot_6286 = S_6274.ry_.r().at(l_6283).get(x_3_9323);;
                top_6285 = (if (l_6283 != 0) { (S_6274.ry_.r().at((l_6283 - 1)).get(x_3_9323) + self.g_RIM_6155.at((l_6283 - 1)).f_.get()) } else { ((27 + 1) as f64) });;
                q_6279 = self.g_RIM_6155.at(l_6283).c_.get();;
                e_6287 = 9;;
                e_2_9342 = self.f_ridge_909(&q_6279, l_6283, x_3_9323, y_6276, bot_6286, top_6285);;
                { let t9 = S_6274.P_.get(); let t10 = i_2_9319; let t11 = self.f_clamp_2_0(((bot_6286 - (y_6276 as f64)) / ((bot_6286 - top_6285) + 0.01)), 0, 1); t9.set(t10, t11); };
                r_6280 = (if (l_6283 < 2) { 0.5 } else { (if (l_6283 < 3) { 0.8 } else { (if (l_6283 < 4) { 1.1 } else { 1.4 }) }) });;
                S_6274.T_.r().seti(i_2_9319, (if ((y_6276 as f64) >= bot_6286) { 2 } else { (if (((y_6276 as f64) >= (bot_6286 - (if (l_6283 < 3) { 1.0 } else { 1.5 }))) || (e_2_9342 < r_6280)) { 1 } else { 0 }) }));;
                S_6274.E_.r().set(i_2_9319, m::min(m::min(((bot_6286 - (if (l_6283 < 3) { 1.0 } else { 1.5 })) - (y_6276 as f64)), (((y_6276 as f64) - top_6285) + 0.5)), (if (l_6283 != 0) { (e_2_9342 - r_6280) } else { 9.0 })));;
                j_3_9327 = 0;;
                'l7: while ((j_3_9327 < (q_6279.len() - 2)) && ((x_3_9323 as f64) >= q_6279.get((j_3_9327 + 1)))) {
                    j_3_9327 = j_3_9327 + 1;
                }
                u_3_9329 = (((q_6279.get(j_3_9327) + q_6279.get((j_3_9327 + 1))) / 2.0) + (((q_6279.get((j_3_9327 + 1)) - q_6279.get(j_3_9327)) * 0.22) * (self.f_hsh_84_0(((l_6283 * 7) + j_3_9327)) - 0.5)));;
                S_6274.F_.r().set(i_2_9319, (((m::abs(((x_3_9323 as f64) - u_3_9329)) / (q_6279.get((j_3_9327 + 1)) - q_6279.get(j_3_9327))) * 2.0) + (0.16 * (S_6274.ht_.r().get((i32i(((x_3_9323 * 7) + (l_6283 * 91))) & i32i(1023))) - 0.5))));;
                S_6274.O_.r().seti(i_2_9319, (1 + (((l_6283 * 5) + (j_3_9327 * 3)) % 4)));;
                y_6276 = y_6276 + 1;
            }
            x_3_9323 = x_3_9323 + 1;
        }
        {  let t12 = self.g_SAIL_6149.clone().map(|b0_: R<S24>, b1_: i64| -> Arr<Arr<f64>> { let mut Q_6293: R<S24> = b0_; let mut n_6294: i64 = b1_;         let mut a_6295: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L_6296: f64 = f64::NAN;
        let mut R_6297: f64 = f64::NAN;
        let mut m_6298: f64 = f64::NAN;
        let mut k_6299: f64 = f64::NAN;
        let mut y0_6300: f64 = f64::NAN;
        let mut b_6301: i64 = 0;
        let mut tp_6302: NMap<f64> = <NMap<f64>>::u();
        let mut b_2_9347: f64 = f64::NAN;
        let mut b_3_9348: i64 = 0;
        a_6295 = Arr::<Arr<f64>>::of(vec![]);
        y0_6300 = (Q_6293.y_.get() - Q_6293.h_.get());
        y_3_9336 = y0_6300;;
        'l8: while (y_3_9336 <= Q_6293.y_.get()) {
            u_4_9330 = ((Q_6293.y_.get() - y_3_9336) / Q_6293.h_.get());;
            b_6301 = i64f(m::floor(((Q_6293.y_.get() - y_3_9336) / (if (Q_6293.h_.get() > 15.0) { 2.7 } else { 2.0 }))));;
            L_6296 = ((Q_6293.x_.get() + self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 1)) + ((self.f_hsh_84_1((((b_6301 as f64) * 1.7) + (n_6294 as f64))) - 0.5) * (if (Q_6293.h_.get() > 15.0) { 1.9 } else { 0.8 })));;
            R_6297 = ((Q_6293.x_.get() + self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 2)) + ((self.f_hsh_84_1((((b_6301 as f64) * 2.9) + (n_6294 as f64))) - 0.5) * (if (Q_6293.h_.get() > 15.0) { 1.9 } else { 0.8 })));;
            x_4_9324 = i64f(m::floor(L_6296));;
            'l9: while (x_4_9324 <= i64f(m::ceil(R_6297))) {
                'c9: {
                    k_6299 = m::min(m::min(1.0, (((x_4_9324 + 1) as f64) - L_6296)), ((R_6297 + 1.0) - (x_4_9324 as f64)));;
                    if (((k_6299 <= 0.05) || (x_4_9324 < 0)) || (x_4_9324 > 127)) {
                        break 'c9;
                    }
                    m_6298 = self.f_clamp_2_0((((((x_4_9324 as f64) + 0.5) - ((L_6296 + R_6297) / 2.0)) / ((R_6297 - L_6296) + 1.0)) * 2.0), (-1), 1);;
                    b_2_9347 = (((y_3_9336 + (((x_4_9324 as f64) - Q_6293.x_.get()) * 0.24)) + (1.6 * m::sin((((x_4_9324 as f64) * 0.16) + (n_6294 as f64))))) + ((n_6294 * 3) as f64));;
                    e_4_9344 = (if (Q_6293.h_.get() > 15.0) { 3.6 } else { 2.6 });;
                    v_3_9333 = ((b_2_9347 / e_4_9344) - (i64f(m::floor((b_2_9347 / e_4_9344))) as f64));;
                    b_3_9348 = i64f(m::floor((b_2_9347 / e_4_9344)));;
                    r_3_9346 = (if (v_3_9333 > (1.0 - (1.0 / e_4_9344))) { 0.86 } else { (if (v_3_9333 < (1.0 / e_4_9344)) { 1.06 } else { 1.0 }) });;
                    i_3_9320 = m::min(1.0, (((Q_6293.y_.get() - y_3_9336) + 5.0) / Q_6293.h_.get()));;
                    if ((u_4_9330 < 0.9) && (((x_4_9324 as f64) < ((Q_6293.x_.get() + self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 1)) + ((self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 1) - self.f_prof_908(&Q_6293.p_.get(), i_3_9320, 1)) * 0.55))) || ((x_4_9324 as f64) > ((Q_6293.x_.get() + self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 2)) - ((self.f_prof_908(&Q_6293.p_.get(), i_3_9320, 2) - self.f_prof_908(&Q_6293.p_.get(), u_4_9330, 2)) * 0.4))))) {
                        r_3_9346 = (r_3_9346 * 0.84);;
                    }
                    let _ = a_6295.push(Arr::<f64>::of(vec![(x_4_9324 as f64), y_3_9336, (if (k_6299 > 0.75) { 1.0 } else { k_6299 }), ((i64f(m::round((m_6298 * 2.6))) as f64) / 2.6), ((i32i((((b_3_9348 * 7) + n_6294) % 5)) | i32i(0)) as f64), u_4_9330, 0.0, r_3_9346]));
                }
                x_4_9324 = x_4_9324 + 1;
            }
            y_3_9336 = y_3_9336 + 1.0;
        }
        a_6295.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_6303: Arr<f64> = b0_;         q_6303.set(6, 0.0);;
 });
        tp_6302 = <NMap<f64>>::of();
        a_6295.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_6304: Arr<f64> = b0_;         if (((tp_6302.get(q_6304.get(0))).is_nan()) || (tp_6302.get(q_6304.get(0)) > q_6304.get(1))) {
            tp_6302.set(q_6304.get(0), q_6304.get(1));;
        }
 });
        a_6295.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_6305: Arr<f64> = b0_;         q_6305.set(6, (q_6305.get(1) - tp_6302.get(q_6305.get(0))));;
 });
        return a_6295.clone();
 }); S_6274.sl_.set(t12); };
        S_6274.A_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.B_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.M_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6274.MC_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6274.isl_.set(Arr::<[f64; 4]>::of(vec![]));;
        (Arr::<[f64; 5]>::of(vec![[70.0, 28.6, 11.0, 1.1, 5.0], [106.0, 28.2, 14.0, 1.0, 9.0], [31.0, 28.8, 13.0, 1.2, 14.0], [50.0, 27.8, 6.0, 0.6, 3.0], [90.0, 27.7, 5.0, 0.5, 7.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut r_6306: [f64; 5] = b0_;         i_4_9321 = 0;;
        'l10: while (i_4_9321 < 60) {
            'c10: {
                u_5_9331 = (((i_4_9321 as f64) / 60.0) * 6.283185307179586);;
                x_5_9325 = (r_6306[0] + (r_6306[2] * m::cos(u_5_9331)));;
                y_4_9337 = (r_6306[1] + (r_6306[3] * m::sin(u_5_9331)));;
                v_4_9334 = S_6274.ht_.r().getf((((i32i(i_4_9321) >> (2 & 31)) as f64) + (r_6306[4] * 40.0)));;
                if (v_4_9334 < 0.16) {
                    break 'c10;
                }
                let _ = S_6274.isl_.r().push([((i32f(x_5_9325) | i32i(0)) as f64), (i64f(m::round(y_4_9337)) as f64), (i64f(m::round(((((v_4_9334 * 2.6) + 0.7) + (0.8 * m::sin(((i_4_9321 as f64) * 0.8)))) * (if (r_6306[2] > 9.0) { 1.0 } else { 0.6 })))) as f64), ((if (m::sin(u_5_9331) > 0.0) { 1 } else { 0 }) as f64)]);
            }
            i_4_9321 = i_4_9321 + 1;
        }
 });
        let _ = S_6274.isl_.get().sort(|b0_: [f64; 4], b1_: [f64; 4]| -> f64 { let mut a_6307: [f64; 4] = b0_; let mut b_6308: [f64; 4] = b1_;         return (a_6307[1] - b_6308[1]);
 });
    }

    fn f_rgb3_959(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![0.0; 3 as usize]);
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

    fn f_make_595(&self, c_3777: &R<S26>) -> R<S21> {
        let mut f_3778: R<S21> = <R<S21>>::u();
        f_3778 = R::new(S21 { m_: JC::new(<R<S27>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(139)) { 1.0 } else { (if (c_3777.size_.get() == Sym(140)) { 0.66 } else { (if (c_3777.size_.get() == Sym(141)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_init_964(&self, S_6819: &R<S8>, sc_6820: f64, k_6821: &R<S12>) {
        let mut i_6822: i64 = 0;
        let mut i_2_9608: i64 = 0;
        let mut i_3_9609: i64 = 0;
        S_6819.v_.set(Ta::<f64>::new(12.0));;
        S_6819.vg_.set(Ta::<f64>::new(12.0));;
        S_6819.pr_.set(Ta::<f64>::new(12.0));;
        S_6819.w_.set(Ta::<f64>::new(12.0));;
        S_6819.wg_.set(Ta::<f64>::new(12.0));;
        S_6819.dw_.set(Ta::<f64>::new(3.0));;
        { let t6 = S_6819.v_.get(); let t7 = sc_6820; let t8 = { let t3 = S_6819.vg_.get(); let t4 = sc_6820; let t5 = { let t0 = S_6819.pr_.get(); let t1 = sc_6820; let t2 = 1; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); t5 }; t6.setif(t7, t8); };
        S_6819.d[0].set(sc_6820);;
        S_6819.d[1].set((99.0 + 1e-9));;
        S_6819.d[2].set(k_6821.el_.get());;
        S_6819.d[3].set((0.5 + 1e-9));;
        S_6819.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6822 = 0;;
        'l1: while (i_6822 < 9) {
            let _ = S_6819.pc_.get().push(self.f_rgb3_959());
            i_6822 = i_6822 + 1;
        }
        S_6819.sk_.set(Ta::<f32>::new(((64 * 3) as f64)));;
        S_6819.s2_.set(Ta::<f32>::new(((64 * 3) as f64)));;
        S_6819.lv_.set(Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]));;
        S_6819.al_.set(Ta::<f32>::new(64.0));;
        S_6819.cc_.set(Arr::<Arr<f64>>::of(vec![self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone()]));;
        S_6819.mc_.set(Arr::<Arr<f64>>::of(vec![self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone(), self.g_ZERO_6216.clone()]));;
        S_6819.cx_.set(Arr::<f64>::of(vec![62.5, 108.5, 150.5]));;
        S_6819.d[4].set(0.0);;
        S_6819.pt_.set(Arr::<R<S20>>::of(vec![]));;
        S_6819.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6819.se_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6819.d[5].set(0.0);;
        S_6819.d[6].set(1e-9);;
        S_6819.d[7].set(1e-9);;
        S_6819.d[8].set(1e-9);;
        S_6819.d[9].set(1e-9);;
        S_6819.d[10].set((0.64 + 1e-9));;
        S_6819.d[11].set((3.0 + 1e-9));;
        S_6819.d[12].set(1e-9);;
        S_6819.d[13].set(1e-9);;
        S_6819.sb_.set(Arr::<f64>::of(vec![-1.0, 1e-9, 24.0]));;
        S_6819.sd_.set(Arr::<f64>::of(vec![0.55, 0.8]));;
        S_6819.d[14].set(1e-9);;
        S_6819.d[15].set(0.0);;
        S_6819.wb_.set(Ta::<f64>::new(5.0));;
        S_6819.th_.set(Ta::<f64>::new(5.0));;
        S_6819.op_.set(Ta::<f64>::new(5.0));;
        S_6819.dr_.set(Ta::<f64>::new(5.0));;
        S_6819.da_.set(Ta::<f64>::new(5.0));;
        S_6819.db_.set(Ta::<f64>::new(5.0));;
        S_6819.tip_.set(Ta::<f64>::new(14.0));;
        S_6819.ta_.set(Ta::<f64>::new(14.0));;
        S_6819.lx_.set(Ta::<f64>::new(14.0));;
        S_6819.ly_.set(Ta::<f64>::new(14.0));;
        i_2_9608 = 0;;
        'l2: while (i_2_9608 < 9) {
            let _ = S_6819.se_.get().push(Arr::<f64>::of(vec![(14.0 + (self.f_hsh_84_1(((i_2_9608 as f64) * 3.7)) * 108.0)), (14.0 + (self.f_hsh_84_1(((i_2_9608 as f64) * 9.1)) * 22.0)), -2.0, 1e-9, 1e-9, self.f_hsh_84_1(((i_2_9608 as f64) * 5.3))]));
            i_2_9608 = i_2_9608 + 1;
        }
        {  let t9 = self.f_make_595(&R::new(S26 { id_: Cell::new(Sym(138)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(27.0), top_: Cell::new(1.0), base_: Cell::new(19.0), ground_: Cell::new(27.0), light_: Cell::new(1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([54.0, 100.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); S_6819.sf_.set(t9); };
        {  let t10 = { let t11: Arr<f64> = self.f_rgb3_959(); let t12: Arr<f64> = self.f_rgb3_959(); let t13: Arr<f64> = self.f_rgb3_959(); let t14: Arr<f64> = self.f_rgb3_959(); let t15: Arr<f64> = self.f_rgb3_959(); let t16: Arr<f64> = self.f_rgb3_959(); let t17: Arr<f64> = self.f_rgb3_959(); let t18: Arr<f64> = self.f_rgb3_959(); let t19: Arr<f64> = self.f_rgb3_959(); let t20: Arr<f64> = self.f_rgb3_959(); let t21: Arr<f64> = self.f_rgb3_959(); let t22: Arr<f64> = self.f_rgb3_959(); let t23: Arr<f64> = self.f_rgb3_959(); let t24: Arr<f64> = self.f_rgb3_959(); let t25: Arr<f64> = self.f_rgb3_959(); let t26: Arr<f64> = self.f_rgb3_959(); let t27: Arr<f64> = self.f_rgb3_959(); let t28: Arr<f64> = self.f_rgb3_959(); let t29: Arr<f64> = self.f_rgb3_959(); let t30: Arr<f64> = self.f_rgb3_959(); let t31: Arr<f64> = self.f_rgb3_959(); let t32: Ta<f64> = Ta::<f64>::new(5.0); let t33: Ta<f64> = Ta::<f64>::new(5.0); let t34: Ta<f64> = Ta::<f64>::new(5.0); R::new(S13 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), am_: JC::new(t27), WA_: JC::new(t28), CB_: JC::new(t29), sn_: JC::new(t11), hz_: JC::new(t19), i1_: JC::new(t13), icc_: JC::new(t12), wh_: JC::new(t14), hs_: JC::new(t15), s1_: JC::new(t16), s2_: JC::new(t17), fw_: JC::new(t18), wl_: JC::new(t20), wd_: JC::new(t21), fo_: JC::new(t22), rc_: JC::new(t23), gc_: JC::new(t24), bc_: JC::new(t25), rn_: JC::new(t26), nm_: JC::new(t30), rw_: JC::new(t31), fl_: JC::new(t32), tw_: JC::new(t33), pul_: JC::new(t34) }) }; S_6819.g_.set(t10); };
        i_3_9609 = 0;;
        'l3: while (i_3_9609 < self.g_NUMS_6217.len()) {
            S_6819.g_.r().ds(self.g_NUMS_6217.get(i_3_9609), 1e-9);;
            i_3_9609 = i_3_9609 + 1;
        }
        S_6819.hw_.set(Arr::<f64>::of(vec![1.0, 1e-9, 1e-9]));;
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_961(&self, S_6794: &R<S8>, sc_6795: f64, dt_6796: f64) {
        let mut i_6797: i64 = 0;
        let mut q_6798: i64 = 0;
        let mut a_6799: f64 = f64::NAN;
        let mut b_6800: f64 = f64::NAN;
        let mut v_6801: Ta<f64> = <Ta<f64>>::u();
        let mut g_6802: Ta<f64> = <Ta<f64>>::u();
        let mut p_6803: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9603: i64 = 0;
        a_6799 = 0.0;
        b_6800 = 0.0;
        v_6801 = S_6794.v_.get();
        g_6802 = S_6794.vg_.get();
        p_6803 = S_6794.pr_.get();
        i_6797 = 0;;
        'l1: while (i_6797 < 12) {
            q_6798 = (if ((i_6797 as f64) == sc_6795) { 1 } else { (-1) });;
            { let t0 = i_6797; let t1 = self.f_clamp_2_0((v_6801.get(i_6797) + (((q_6798 as f64) * dt_6796) / 10.0)), 0, 1); v_6801.set(t0, t1); };
            if (S_6794.d[1].get() > 4.0) {
                { let t2 = i_6797; let t3 = self.f_clamp_2_0((g_6802.get(i_6797) + (((q_6798 as f64) * dt_6796) / 12.0)), 0, 1); g_6802.set(t2, t3); };
            }
            if ((q_6798 < 0) || (S_6794.d[1].get() > 3.0)) {
                { let t4 = i_6797; let t5 = self.f_clamp_2_0((p_6803.get(i_6797) + (((q_6798 as f64) * dt_6796) / ((if (q_6798 > 0) { 9 } else { 6 }) as f64))), 0, 1); p_6803.set(t4, t5); };
            }
            S_6794.w_.r().set(i_6797, ((v_6801.get(i_6797) * v_6801.get(i_6797)) * (3.0 - (2.0 * v_6801.get(i_6797)))));;
            S_6794.wg_.r().set(i_6797, ((g_6802.get(i_6797) * g_6802.get(i_6797)) * (3.0 - (2.0 * g_6802.get(i_6797)))));;
            a_6799 = (a_6799 + S_6794.w_.r().get(i_6797));;
            b_6800 = (b_6800 + S_6794.wg_.r().get(i_6797));;
            i_6797 = i_6797 + 1;
        }
        i_2_9603 = 0;;
        'l2: while (i_2_9603 < 12) {
            { let t6 = S_6794.w_.get(); let t7 = i_2_9603; let t8 = t6.get(t7); let t9 = (t8 / { let t10 = a_6799; if tr(t10) { t10 } else { 1.0 } }); t6.set(t7, t9);  };
            { let t11 = S_6794.wg_.get(); let t12 = i_2_9603; let t13 = t11.get(t12); let t14 = (t13 / { let t15 = b_6800; if tr(t15) { t15 } else { 1.0 } }); t11.set(t12, t14);  };
            i_2_9603 = i_2_9603 + 1;
        }
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S12>, d_4094: f64, u_4095: f64, n_4096: f64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_tone_962(&self, S_6804: &R<S8>, n_6805: i64, w_6806: &Ta<f64>, o_6807: &Arr<f64>) {
        let mut r_6808: f64 = f64::NAN;
        let mut g_6809: f64 = f64::NAN;
        let mut b_6810: f64 = f64::NAN;
        let mut i_6811: i64 = 0;
        let mut j_6812: i64 = 0;
        let mut c_6813: [f64; 3] = <[f64; 3]>::u();
        let mut m_6814: f64 = f64::NAN;
        r_6808 = 1e-7;
        g_6809 = 1e-7;
        b_6810 = 1e-7;
        i_6811 = 0;;
        'l1: while (i_6811 < 12) {
            if (w_6806.get(i_6811) > 0.001) {
                j_6812 = 0;;
                'l2: while (j_6812 < 3) {
                    if (S_6804.dw_.r().get(j_6812) > 0.001) {
                        c_6813 = self.g_PAL_6138.at(i_6811).at(j_6812).get(n_6805);;
                        m_6814 = (w_6806.get(i_6811) * S_6804.dw_.r().get(j_6812));;
                        r_6808 = (r_6808 + (c_6813[0] * m_6814));;
                        g_6809 = (g_6809 + (c_6813[1] * m_6814));;
                        b_6810 = (b_6810 + (c_6813[2] * m_6814));;
                    }
                    j_6812 = j_6812 + 1;
                }
            }
            i_6811 = i_6811 + 1;
        }
        o_6807.set(0, r_6808);;
        o_6807.set(1, g_6809);;
        o_6807.set(2, b_6810);;
    }

    fn f_val_963(&self, L_6815: &Arr<f64>, w_6816: &Ta<f64>) -> f64 {
        let mut s_6817: f64 = f64::NAN;
        let mut i_6818: i64 = 0;
        s_6817 = 1e-9;
        i_6818 = 0;;
        'l1: while (i_6818 < 12) {
            s_6817 = (s_6817 + (L_6815.get(i_6818) * w_6816.get(i_6818)));;
            i_6818 = i_6818 + 1;
        }
        return s_6817;
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_eas_969(&self, key_6902: Sym, to_6903: f64, up_6904: i64, dn_6905: i64, S_6835: &R<S8>, first_6836: bool, dt_6837: f64) -> f64 {
        { let t0 = key_6902; let t1 = (if first_6836 { to_6903 } else { (S_6835.dg(key_6902) + self.f_clamp_2_1((to_6903 - S_6835.dg(key_6902)), ((-dt_6837) / (dn_6905 as f64)), (dt_6837 / (up_6904 as f64)))) }); S_6835.ds(t0, t1); };
        return S_6835.dg(key_6902);
    }

    fn f_cl_590_0(&self, v_3736: f64, a_3737: i64, b_3738: i64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > (b_3738 as f64)) { (b_3738 as f64) } else { v_3736 }) });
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
        let mut i_2_8179: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8179 = (K_3783 - 1);;
        'l2: while (i_2_8179 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8179) * ((i_2_8179 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8179);;
            o_3795.set(i_2_8179, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8179 = i_2_8179 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(148) } };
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

    fn f_cl_590_1(&self, v_3736: f64, a_3737: f64, b_3738: i64) -> f64 {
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
        let mut j_2_8163: i64 = 0;
        let mut f_2_8164: f64 = f64::NAN;
        let mut g_2_8165: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8164 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8165 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8163 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8164)) + (l_g_NZ_3703.get((a_3745 + j_2_8163)) * f_2_8164)) * (1.0 - g_2_8165)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8164)) + (l_g_NZ_3703.get((b_3746 + j_2_8163)) * f_2_8164)) * g_2_8165));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S21>) {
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
        let mut m_3824: R<S27> = <R<S27>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8182: i64 = 0;
        let mut y_3_8183: i64 = 0;
        let mut y_4_8184: i64 = 0;
        let mut y_5_8185: i64 = 0;
        let mut y_6_8186: i64 = 0;
        let mut x_3_8188: i64 = 0;
        let mut x_4_8189: i64 = 0;
        let mut x_5_8190: i64 = 0;
        let mut d_3_8192: f64 = f64::NAN;
        let mut c_3_8194: i64 = 0;
        let mut c_4_8195: i64 = 0;
        let mut c_5_8196: i64 = 0;
        let mut b_3_8198: f64 = f64::NAN;
        let mut a_3_8200: f64 = f64::NAN;
        let mut a_4_8201: f64 = f64::NAN;
        let mut i_3_8203: i64 = 0;
        let mut i_4_8204: i64 = 0;
        let mut i_5_8205: i64 = 0;
        let mut p_3_8207: i64 = 0;
        let mut p_4_8208: f64 = f64::NAN;
        let mut j_3_8210: i64 = 0;
        let mut j_4_8211: i64 = 0;
        let mut q_3_8213: i64 = 0;
        let mut q_4_8214: f64 = f64::NAN;
        let mut g_3_8216: i64 = 0;
        let mut g_4_8217: f64 = f64::NAN;
        let mut g_5_8218: f64 = f64::NAN;
        let mut g_6_8219: f64 = f64::NAN;
        let mut g_7_8220: f64 = f64::NAN;
        let mut g_8_8221: f64 = f64::NAN;
        let mut e_3_8223: f64 = f64::NAN;
        let mut e_4_8224: R<S28> = <R<S28>>::u();
        let mut hi_3_8227: f64 = f64::NAN;
        let mut lo_3_8229: f64 = f64::NAN;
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
                g_3_8216 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8216, (a_3813 / d_3816));;
                    H_3822.set(g_3_8216, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8216, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8223 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8223 > 1.01) {
            i_3_8203 = 0;;
            'l5: while (i_3_8203 < A_3821.len()) {
                { let t0 = i_3_8203; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8203) - 0.45) * e_3_8223)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8203; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8203) - 0.4) * e_3_8223)), 0, 1); U_3823.set(t2, t3); };
                i_3_8203 = i_3_8203 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S27 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S28>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8188 = 0;;
        'l6: while (x_3_8188 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8188; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8188; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8182 = 0;;
            'l7: while (y_2_8182 < h_3806) {
                if (A_3821.get(((((y_2_8182 + 1) * s_3807) + x_3_8188) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8188) < 0) {
                        m_3824.ty_.r().seti(x_3_8188, y_2_8182);;
                    }
                    m_3824.by_.r().seti(x_3_8188, y_2_8182);;
                }
                y_2_8182 = y_2_8182 + 1;
            }
            x_3_8188 = x_3_8188 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S28>>::of(vec![]));;
        i_4_8204 = 0;;
        'l8: while (i_4_8204 < 2) {
            c_3_8194 = 0;; y_3_8183 = 1;;
            'l9: while (y_3_8183 <= h_3806) {
                if (A_3821.get(((y_3_8183 * s_3807) + (if (i_4_8204 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8194 = c_3_8194 + 1;
                }
                y_3_8183 = y_3_8183 + 1;
            }
            q_3_8213 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8204; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8194 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8194 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8224 = R::new(S28 { p_: JC::new(Ta::<i32>::new(((q_3_8213 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8213 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8213 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8213 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8224.clone());
            d_3_8192 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8204 * 40) as f64));;
            x_4_8189 = 0;;
            'l10: while (x_4_8189 < q_3_8213) {
                u_3802 = (((x_4_8189 as f64) + 0.5) / (q_3_8213 as f64));;
                j_3_8210 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8189 as f64) * 1.35)))));;
                if (i_4_8204 != 0) {
                    j_3_8210 = ((w_3805 - 1) - j_3_8210);;
                }
                g_4_8217 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8200 = self.f_cl_590_1((m::pow(g_4_8217, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8189 as f64) * 0.17) / sx_3803) + d_3_8192), 3.0) * 2.0) + self.f_nz_591(((((x_4_8189 as f64) * 0.45) / sx_3803) + d_3_8192), 9.0))))), 0.05, 1);;
                a_4_8201 = (1.0 - ((1.0 - a_3_8200) * m::min(1.0, ((x_4_8189 as f64) / 3.0))));;
                b_3_8198 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8189 as f64) * 0.09) / sx_3803) + d_3_8192), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8184 = (h_3806 - 1);;
                'l11: while (y_4_8184 >= 0) {
                    if (A_3821.get(((((y_4_8184 + 1) * s_3807) + j_3_8210) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8184 as f64);;
                        }
                        lo_3826 = (y_4_8184 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8184 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8184 = y_4_8184 - 1;
                }
                if ((x_4_8189 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8189 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8224.m_.r().set(x_4_8189, (0.85 * m::min(1.0, (((x_4_8189 + 1) as f64) / 4.0))));;
                y_5_8185 = 0;;
                'l12: while (y_5_8185 < h_3806) {
                    'c12: {
                        g_5_8218 = (b_3_8198 + ((((y_5_8185 as f64) + 0.5) - b_3_8198) / (if ((y_5_8185 as f64) < b_3_8198) { a_4_8201 } else { (0.2 + (0.8 * a_4_8201)) })));;
                        p_3_8207 = i64f(m::floor(g_5_8218));;
                        if (((p_3_8207 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8207 > (-5))) {
                            p_3_8207 = 0;;
                        }
                        c_4_8195 = ((y_5_8185 * q_3_8213) + x_4_8189);;
                        if ((p_3_8207 < 0) || (p_3_8207 >= h_3806)) {
                            e_4_8224.k_.r().seti(c_4_8195, 0);;
                            break 'c12;
                        }
                        e_4_8224.p_.r().seti(c_4_8195, ((p_3_8207 * w_3805) + j_3_8210));;
                        g_6_8219 = ((0.5 + (self.f_nz_591((((((x_4_8189 as f64) * 0.1) / sx_3803) + ((y_5_8185 as f64) * 0.05)) + d_3_8192), ((((y_5_8185 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8189 as f64) * 0.31) / sx_3803) + d_3_8192), ((((y_5_8185 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8224.k_.get(); let t15 = c_4_8195; let t16 = self.f_cl_590_0((((g_6_8219 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8207 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8224.k_.get(); let t18 = c_4_8195; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8189 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8220 = self.f_cl_590_0((((p_3_8207 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8224.v_.get(); let t22 = c_4_8195; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8220)) + (0.4 * self.f_nz_591(((((x_4_8189 as f64) * 0.13) / sx_3803) + d_3_8192), ((((y_5_8185 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8204 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8185 = y_5_8185 + 1;
                }
                x_4_8189 = x_4_8189 + 1;
            }
            i_4_8204 = i_4_8204 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8205 = 0;;
        'l13: while (i_5_8205 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8205)) {
                y_6_8186 = 0;;
                'l14: while (y_6_8186 < h_3806) {
                    'c14: {
                        x_5_8190 = 0;;
                        'l15: while ((x_5_8190 < w_3805) && (A_3821.get((((y_6_8186 + 1) * s_3807) + (if (i_5_8205 != 0) { (w_3805 - x_5_8190) } else { (x_5_8190 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8186 * w_3805) + (if (i_5_8205 != 0) { ((w_3805 - 1) - x_5_8190) } else { x_5_8190 })), 1);;
                            x_5_8190 = x_5_8190 + 1;
                        }
                        if (x_5_8190 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8211 = 0;;
                        'l16: while ((j_4_8211 < 26) && ((x_5_8190 + j_4_8211) < w_3805)) {
                            c_5_8196 = (if (i_5_8205 != 0) { (((w_3805 - 1) - x_5_8190) - j_4_8211) } else { (x_5_8190 + j_4_8211) });;
                            g_8_8221 = ((0.45 + (self.f_nz_591(((((c_5_8196 as f64) * 0.09) / sx_3803) + ((i_5_8205 * 40) as f64)), ((((y_6_8186 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8196 as f64) * 0.3) / sx_3803), ((((y_6_8186 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8186 * w_3805) + c_5_8196); let t26 = m::max(m_3824.F_.r().get(((y_6_8186 * w_3805) + c_5_8196)), (1.0 - self.f_cl_590_0((((j_4_8211 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8221, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8186 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8196 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8186 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8211 = j_4_8211 + 1;
                        }
                    }
                    y_6_8186 = y_6_8186 + 1;
                }
            }
            i_5_8205 = i_5_8205 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8208 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8214 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8208) + (((v3_3801 - 0.5) * q_4_8214) * 0.4)));;
        lo_3_8229 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8227 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8229 = { let a_ = f_3796.rest_.get(); hi_3_8227 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8229, hi_3_8227))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S21>, w_3831: f64, t_3832: f64) -> R<S21> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S27> = <R<S27>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8230: f64 = f64::NAN;
        let mut p_2_8231: i64 = 0;
        let mut p_3_8232: f64 = f64::NAN;
        let mut p_4_8233: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8234: i64 = 0;
        let mut a_3_8235: f64 = f64::NAN;
        let mut u_2_8236: f64 = f64::NAN;
        let mut u_3_8237: f64 = f64::NAN;
        let mut u_4_8238: f64 = f64::NAN;
        let mut i_3_8240: i64 = 0;
        let mut k_3_8242: f64 = f64::NAN;
        let mut k_4_8243: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8230 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8230 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8230) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8230);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8230);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8230 < 0.004)) {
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
        if ((w_2_8230 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8230 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8234 = 0;;
            'l1: while (a_2_8234 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8234 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8231 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8231 > 0) && ((p_2_8231 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8231) - m_3838.ty_.r().geti(p_2_8231)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8234 = a_2_8234 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8232 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8232) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8232) as f64)) + (((m_3838.by_.r().getif(p_3_8232) - m_3838.ty_.r().getif(p_3_8232)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8235 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8233 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8233 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8240 = 0;;
            'l2: while (i_3_8240 < p_4_8233.len()) {
                'c2: {
                    u_2_8236 = (f_3830.ub_.get() - p_4_8233.at(i_3_8240)[0]);;
                    if (u_2_8236 < 0.0) {
                        break 'c2;
                    }
                    u_3_8237 = ((if (u_2_8236 < 0.07) { (u_2_8236 / 0.07) } else { m::exp(((-(u_2_8236 - 0.07)) * 4.2)) }) * p_4_8233.at(i_3_8240)[1]);;
                    if (u_3_8237 >= a_3_8235) {
                        a_3_8235 = u_3_8237;;
                        {  let t16 = ((if (((i_3_8240 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8240) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8240 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8240 = i_3_8240 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8238 = ((f_3830.ub_.get() - p_4_8233.at(1)[0]) - 0.03);;
                k_3_8242 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8238 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8238 < k_3_8242) { 1.0 } else { m::exp(((-(u_4_8238 - k_3_8242)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8243 = (self.f_cl_590_0(((w_2_8230 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8235 < 0.02) { 1e-9 } else { (a_3_8235 * k_4_8243) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8243)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clouds_942(&self, S_6644: &R<S8>, sc_6645: f64, dt_6646: f64, first_6647: bool) {
        let mut i_6648: i64 = 0;
        let mut on_6649: bool = false;
        let mut sp_6650: f64 = f64::NAN;
        on_6649 = (sc_6645 == 1.0);
        S_6644.d[4].set(0.0);;
        if (first_6647 && !on_6649) {
            S_6644.cx_.set(Arr::<f64>::of(vec![150.5, 190.5, 230.5]));;
        }
        i_6648 = 0;;
        'l1: while (i_6648 < 3) {
            if (!on_6649 && (S_6644.cx_.r().get(i_6648) >= 128.0)) {
                S_6644.cx_.r().set(i_6648, ((130 + (i_6648 * 44)) as f64));;
            } else {
                sp_6650 = ((-(vg(&self.g_CS_6195, i_6648))) + ((if on_6649 { (if ((S_6644.cx_.r().get(i_6648) > vg(&([62.0, 108.0, 128.0]), i_6648)) && (S_6644.v_.r().get(1) < 0.98)) { 11 } else { 0 }) } else { 13 }) as f64));;
                { let t0 = S_6644.cx_.get(); let t1 = i_6648; let t2 = t0.get(t1); let t3 = (t2 - (sp_6650 * dt_6646)); t0.set(t1, t3);  };
                if (S_6644.cx_.r().get(i_6648) < -46.0) {
                    S_6644.cx_.r().set(i_6648, (if on_6649 { 129.5 } else { ((130 + (i_6648 * 44)) as f64) }));;
                }
            }
            if (S_6644.cx_.r().get(i_6648) < 128.0) {
                {  let t4 = S_6644.d[4].get(); let n_ = t4 + 1.0; S_6644.d[4].set(n_);  };
            }
            i_6648 = i_6648 + 1;
        }
    }

    fn f_mx3_965(&self, o_6823: &Arr<f64>, d_6824: [f64; 3], u_6825: [f64; 3], n_6826: [f64; 3], D_6827: f64, U_6828: f64, N_6829: f64) {
        o_6823.set(0, (((d_6824[0] * D_6827) + (u_6825[0] * U_6828)) + (n_6826[0] * N_6829)));;
        o_6823.set(1, (((d_6824[1] * D_6827) + (u_6825[1] * U_6828)) + (n_6826[1] * N_6829)));;
        o_6823.set(2, (((d_6824[2] * D_6827) + (u_6825[2] * U_6828)) + (n_6826[2] * N_6829)));;
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7016: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7017: Arr<f64> = <Arr<f64>>::u();
        a_2_7016 = self.f_C_1(&a_324);;
        b_2_7017 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7016.get(0) + ((b_2_7017.get(0) - a_2_7016.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7016.get(1) + ((b_2_7017.get(1) - a_2_7016.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7016.get(2) + ((b_2_7017.get(2) - a_2_7016.get(2)) * t_326)))) as f64)]);
    }

    fn f_setc_960(&self, o_6792: &Arr<f64>, c_6793: &Arr<f64>) {
        o_6792.set(0, c_6793.get(0));;
        o_6792.set(1, c_6793.get(1));;
        o_6792.set(2, c_6793.get(2));;
    }

    fn f_skyPx_938(&self, sk_6585: &Ta<f32>, s2_6586: &Ta<f32>, U_6587: f64) {
        let mut y_6588: i64 = 0;
        let mut x_6589: i64 = 0;
        let mut p_6590: i64 = 0;
        let mut r_6591: f64 = f64::NAN;
        let mut g_6592: f64 = f64::NAN;
        let mut b_6593: f64 = f64::NAN;
        let mut F_6594: Ta<u8> = <Ta<u8>>::u();
        let mut j_6595: i64 = 0;
        let mut k_6596: f64 = f64::NAN;
        let mut x_2_9528: i64 = 0;
        let mut k_2_9530: f64 = f64::NAN;
        p_6590 = 0;
        F_6594 = self.g_fb_5.clone();
        y_6588 = 0;;
        'l1: while (y_6588 < (27 + 2)) {
            j_6595 = (y_6588 * 3);;
            r_6591 = sk_6585.get(j_6595);;
            g_6592 = sk_6585.get((j_6595 + 1));;
            b_6593 = sk_6585.get((j_6595 + 2));;
            if (U_6587 < 0.01) {
                x_6589 = 0;;
                'l2: while (x_6589 < 128) {
                    F_6594.set(p_6590, r_6591);;
                    F_6594.set((p_6590 + 1), g_6592);;
                    F_6594.set((p_6590 + 2), b_6593);;
                    x_6589 = x_6589 + 1; p_6590 = (p_6590 + 3);;
                }
            } else {
                x_2_9528 = 0;;
                'l3: while (x_2_9528 < 128) {
                    k_6596 = (((i32f(((((x_2_9528 as f64) - ((y_6588 as f64) * 0.5)) - 52.0) / 9.0)) | i32i(0)) as f64) * 0.17);;
                    k_2_9530 = ((if (k_6596 < 0.0) { 0.0 } else { (if (k_6596 > 1.0) { 1.0 } else { k_6596 }) }) * U_6587);;
                    F_6594.set(p_6590, (r_6591 + ((s2_6586.get(j_6595) - r_6591) * k_2_9530)));;
                    F_6594.set((p_6590 + 1), (g_6592 + ((s2_6586.get((j_6595 + 1)) - g_6592) * k_2_9530)));;
                    F_6594.set((p_6590 + 2), (b_6593 + ((s2_6586.get((j_6595 + 2)) - b_6593) * k_2_9530)));;
                    x_2_9528 = x_2_9528 + 1; p_6590 = (p_6590 + 3);;
                }
            }
            y_6588 = y_6588 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = i64f(m::floor(x_367));;
        y_2_7026 = i64f(m::floor(y_368));;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_glow_620(&self, cx_4144: f64, cy_4145: f64, r_4146: f64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: f64 = f64::NAN;
        let mut i_4150: f64 = f64::NAN;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8374: i64 = 0;
        let mut cy_2_8375: i64 = 0;
        let mut col_2_8376: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8376 = self.f_C_1(&col_4147);;
        cx_2_8374 = i64f(m::round(cx_4144));;
        cy_2_8375 = i64f(m::round(cy_4145));;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt(((i_4150 * i_4150) + (j_4149 * j_4149))) / r_4146));
                if (d_4151 > 0.0) {
                    self.f_px_20_0(((cx_2_8374 as f64) + i_4150), ((cy_2_8375 as f64) + j_4149), &col_2_8376, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1.0;
            }
            j_4149 = j_4149 + 1.0;
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = x_367;;
        y_2_7026 = y_368;;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_moon_974(&self, x_6927: f64, y_6928: f64, r_6929: f64, c_6930: &Arr<f64>, a_6931: f64) {
        let mut i_6932: i64 = 0;
        let mut j_6933: i64 = 0;
        let mut d_6934: f64 = f64::NAN;
        let mut s_6935: f64 = f64::NAN;
        let mut C1_6936: Arr<f64> = <Arr<f64>>::u();
        let mut R_6937: i64 = 0;
        let mut X_6938: i64 = 0;
        let mut Y_6939: i64 = 0;
        C1_6936 = self.f_C_1(&c_6930);
        R_6937 = i64f(m::ceil((r_6929 + 1.0)));
        X_6938 = i64f(m::round(x_6927));
        Y_6939 = i64f(m::round(y_6928));
        j_6933 = (-R_6937);;
        'l1: while (j_6933 <= R_6937) {
            i_6932 = (-R_6937);;
            'l2: while (i_6932 <= R_6937) {
                'c2: {
                    d_6934 = ((r_6929 + 0.4) - m::sqrt((((i_6932 * i_6932) + (j_6933 * j_6933)) as f64)));;
                    if (d_6934 <= 0.0) {
                        break 'c2;
                    }
                    s_6935 = (if (((i_6932 as f64) + (0.2 * (j_6933 as f64))) < (r_6929 * 0.32)) { 1.0 } else { 0.24 });;
                    self.f_px_20_1((X_6938 + i_6932), (Y_6939 + j_6933), &C1_6936, ((a_6931 * m::min(1.0, d_6934)) * s_6935));
                }
                i_6932 = i_6932 + 1;
            }
            j_6933 = j_6933 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: f64, cy_4162: f64, r_4163: f64, c_4164: &Arr<f64>, a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8382: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8383: f64 = f64::NAN;
        c_2_8382 = self.f_C_1(&c_4164);;
        a_2_8383 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = i64f(m::floor(cx_4161));
        Y_4168 = i64f(m::floor(cy_4162));
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) as f64) - cx_4161) * (((X_4167 + i_4170) as f64) - cx_4161)) + ((((Y_4168 + j_4169) as f64) - cy_4162) * (((Y_4168 + j_4169) as f64) - cy_4162)))));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8382, (a_2_8383 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_small_973(&self, x_6921: f64, y_6922: f64, a_6923: f64, D_6924: f64, U_6925: f64, N_6926: f64) {
        if (y_6922 > 35.0) {
            return;
        }
        if (N_6926 > 0.5) {
            self.f_glow_620(x_6921, y_6922, 13.0, &Arr::of(vec![168.0, 200.0, 255.0]), (0.4 * a_6923));
            self.f_moon_974(x_6921, y_6922, 4.2, &Arr::of(vec![228.0, 240.0, 255.0]), a_6923);
            return;
        }
        self.f_glow_620(x_6921, y_6922, (11.0 + (5.0 * U_6925)), &Arr::of(vec![208.0, 240.0, 255.0]), (0.8 * a_6923));
        self.f_aaDisc_622(x_6921, y_6922, 2.5, &Arr::of(vec![216.0, 244.0, 255.0]), a_6923);
        self.f_aaDisc_622(x_6921, y_6922, 1.6, &Arr::of(vec![255.0, 255.0, 255.0]), a_6923);
    }

    fn f_large_972(&self, x_6914: f64, y_6915: f64, a_6916: f64, D_6917: f64, U_6918: f64, N_6919: f64) {
        let mut n_6920: bool = false;
        if (y_6915 > 35.0) {
            return;
        }
        n_6920 = (N_6919 > 0.5);
        if n_6920 {
            self.f_moon_974(x_6914, y_6915, 2.4, &Arr::of(vec![255.0, 216.0, 192.0]), a_6916);
            return;
        }
        self.f_glow_620(x_6914, y_6915, 17.0, &Arr::of(vec![255.0, 176.0, 96.0]), ((0.75 * a_6916) * m::max(D_6917, 0.3)));
        self.f_aaDisc_622(x_6914, y_6915, 6.2, &Arr::of(vec![255.0, 140.0, 52.0]), a_6916);
        self.f_aaDisc_622(x_6914, (y_6915 - 0.3), 5.0, &Arr::of(vec![255.0, 168.0, 68.0]), a_6916);
        self.f_aaDisc_622((x_6914 - 0.4), (y_6915 - 0.8), 3.4, &Arr::of(vec![255.0, 196.0, 96.0]), a_6916);
    }

    fn f_fill_919(&self, P_6309: &Ta<f64>, n_6310: i64, buf_6311: &Ta<f32>, c0_6312: f64, c1_6313: f64, c2_6314: f64, op_6315: f64, clipY_6316: i64) {
        let l_g_AC_6161 = self.g_AC_6161.sl();
        let mut y0_6317: f64 = f64::NAN;
        let mut y1_6318: f64 = f64::NAN;
        let mut i_6319: i64 = 0;
        let mut j_6320: i64 = 0;
        let mut y_6321: f64 = f64::NAN;
        let mut s_6322: i64 = 0;
        let mut yy_6323: f64 = f64::NAN;
        let mut a_6324: f64 = f64::NAN;
        let mut b_6325: i64 = 0;
        let mut ya_6326: f64 = f64::NAN;
        let mut yb_6327: f64 = f64::NAN;
        let mut l_6328: f64 = f64::NAN;
        let mut r_6329: f64 = f64::NAN;
        let mut X0_6330: i64 = 0;
        let mut X1_6331: i64 = 0;
        let mut x_6332: i64 = 0;
        let mut k_6333: f64 = f64::NAN;
        let mut F_6334: Ta<u8> = <Ta<u8>>::u();
        let mut p_6335: i64 = 0;
        let mut y0_2_9354: i64 = 0;
        let mut y1_2_9355: i64 = 0;
        let mut i_2_9356: i64 = 0;
        let mut y_3_9358: i64 = 0;
        let mut a_3_9369: i64 = 0;
        let mut x_3_9372: i64 = 0;
        let mut k_3_9374: f64 = f64::NAN;
        let mut k_4_9375: f64 = f64::NAN;
        y0_6317 = 99.0;
        y1_6318 = -9.0;
        F_6334 = self.g_fb_5.clone();
        i_6319 = 0;;
        'l1: while (i_6319 < n_6310) {
            y_6321 = P_6309.get(((i_6319 * 2) + 1));;
            if (y_6321 < y0_6317) {
                y0_6317 = y_6321;;
            }
            if (y_6321 > y1_6318) {
                y1_6318 = y_6321;;
            }
            i_6319 = i_6319 + 1;
        }
        y0_2_9354 = clipY_6316.max(i64f(m::floor(y0_6317)));;
        y1_2_9355 = (64 - 1).min(i64f(m::floor(y1_6318)));;
        y_3_9358 = y0_2_9354;;
        'l2: while (y_3_9358 <= y1_2_9355) {
            X0_6330 = 999;;
            X1_6331 = (-1);;
            s_6322 = 0;;
            'l3: while (s_6322 < 2) {
                'c3: {
                    yy_6323 = (((y_3_9358 as f64) + 0.25) + ((s_6322 as f64) * 0.5));;
                    l_6328 = 999.5;;
                    r_6329 = (-99.5);;
                    i_2_9356 = 0;; j_6320 = (n_6310 - 1);;
                    'l4: while (i_2_9356 < n_6310) {
                        ya_6326 = P_6309.get(((i_2_9356 * 2) + 1));;
                        yb_6327 = P_6309.get(((j_6320 * 2) + 1));;
                        if ((ya_6326 > yy_6323) != (yb_6327 > yy_6323)) {
                            a_6324 = (P_6309.get((i_2_9356 * 2)) + (((yy_6323 - ya_6326) / (yb_6327 - ya_6326)) * (P_6309.get((j_6320 * 2)) - P_6309.get((i_2_9356 * 2)))));;
                            if (a_6324 < l_6328) {
                                l_6328 = a_6324;;
                            }
                            if (a_6324 > r_6329) {
                                r_6329 = a_6324;;
                            }
                        }
                        j_6320 = { let o_ = i_2_9356; i_2_9356 = o_ + 1; o_ };;
                    }
                    if (l_6328 < 0.0) {
                        l_6328 = 0.0;;
                    }
                    if (r_6329 > 128.0) {
                        r_6329 = 128.0;;
                    }
                    if (r_6329 <= l_6328) {
                        break 'c3;
                    }
                    a_3_9369 = i64f(m::floor(l_6328));;
                    b_6325 = (128 - 1).min(i64f(m::floor(r_6329)));;
                    if (a_3_9369 < X0_6330) {
                        X0_6330 = a_3_9369;;
                    }
                    if (b_6325 > X1_6331) {
                        X1_6331 = b_6325;;
                    }
                    x_6332 = a_3_9369;;
                    'l5: while (x_6332 <= b_6325) {
                        k_6333 = (m::min(r_6329, ((x_6332 + 1) as f64)) - m::max(l_6328, (x_6332 as f64)));;
                        if (k_6333 > 0.0) {
                            { let t0 = x_6332; let t1 = l_g_AC_6161.get(t0); let t2 = (t1 + (k_6333 * 0.5)); l_g_AC_6161.set(t0, t2);  };
                        }
                        x_6332 = x_6332 + 1;
                    }
                }
                s_6322 = s_6322 + 1;
            }
            x_3_9372 = X0_6330;;
            'l6: while (x_3_9372 <= X1_6331) {
                'c6: {
                    k_3_9374 = l_g_AC_6161.get(x_3_9372);;
                    l_g_AC_6161.seti(x_3_9372, 0);;
                    if (k_3_9374 < 0.02) {
                        break 'c6;
                    }
                    p_6335 = ((y_3_9358 * 128) + x_3_9372);;
                    if buf_6311.clone().some() {
                        k_3_9374 = (k_3_9374 * op_6315);;
                        if (k_3_9374 > buf_6311.get(p_6335)) {
                            buf_6311.set(p_6335, k_3_9374);;
                        }
                    } else {
                        k_4_9375 = (m::min(1.0, (k_3_9374 * 1.15)) * op_6315);;
                        p_6335 = (p_6335 * 3);;
                        { let t3 = p_6335; let t4 = F_6334.geti(t3); let t5 = ((t4 as f64) + ((c0_6312 - (F_6334.geti(p_6335) as f64)) * k_4_9375)); F_6334.set(t3, t5);  };
                        { let t6 = (p_6335 + 1); let t7 = F_6334.geti(t6); let t8 = ((t7 as f64) + ((c1_6313 - (F_6334.geti((p_6335 + 1)) as f64)) * k_4_9375)); F_6334.set(t6, t8);  };
                        { let t9 = (p_6335 + 2); let t10 = F_6334.geti(t9); let t11 = ((t10 as f64) + ((c2_6314 - (F_6334.geti((p_6335 + 2)) as f64)) * k_4_9375)); F_6334.set(t9, t11);  };
                    }
                }
                x_3_9372 = x_3_9372 + 1;
            }
            y_3_9358 = y_3_9358 + 1;
        }
    }

    fn f_glider_944(&self, S_6660: &R<S8>, t_6661: f64, col_6662: &Arr<f64>, lit_6663: &Arr<f64>, a_6664: f64) {
        let mut p_6665: f64 = f64::NAN;
        let mut x_6666: f64 = f64::NAN;
        let mut y_6667: f64 = f64::NAN;
        let mut f_6668: f64 = f64::NAN;
        let mut g_6669: f64 = f64::NAN;
        let mut P_6670: Ta<f64> = <Ta<f64>>::u();
        let mut d_6671: Arr<f64> = <Arr<f64>>::u();
        let mut e_6672: Arr<f64> = <Arr<f64>>::u();
        p_6665 = (t_6661 / 46.0);
        P_6670 = self.g_TX_6171.clone();
        d_6671 = self.f_C_1(&col_6662);
        e_6672 = self.f_C_1(&lit_6663);
        if (((p_6665 < 0.0) || (p_6665 > 1.0)) || (a_6664 < 0.02)) {
            return;
        }
        x_6666 = (146.0 - (178.0 * p_6665));;
        y_6667 = (20.5 + (1.4 * m::sin((p_6665 * 9.0))));;
        f_6668 = m::sin((t_6661 * 1.2));;
        g_6669 = m::sin(((t_6661 * 1.2) - 0.7));;
        P_6670.set(0, (x_6666 - 4.0));;
        P_6670.set(1, (y_6667 - 0.6));;
        P_6670.set(2, (x_6666 + 7.0));;
        P_6670.set(3, (y_6667 - 0.4));;
        P_6670.set(4, (x_6666 + 7.5));;
        P_6670.set(5, ((y_6667 - 1.6) - (1.6 * f_6668)));;
        P_6670.set(6, (x_6666 + 9.0));;
        P_6670.set(7, ((y_6667 - 2.6) - (3.6 * g_6669)));;
        P_6670.set(8, (x_6666 + 5.0));;
        P_6670.set(9, ((y_6667 - 2.4) - (2.6 * f_6668)));;
        P_6670.set(10, x_6666);;
        P_6670.set(11, ((y_6667 - 1.8) - (0.9 * f_6668)));;
        self.f_fill_919(&P_6670, 6, &<Ta<f32>>::u(), e_6672.get(0), e_6672.get(1), e_6672.get(2), (0.85 * a_6664), 0);
        P_6670.set(0, (x_6666 - 8.0));;
        P_6670.set(1, (y_6667 + 0.3));;
        P_6670.set(2, (x_6666 - 6.0));;
        P_6670.set(3, (y_6667 - 1.2));;
        P_6670.set(4, (x_6666 - 1.0));;
        P_6670.set(5, (y_6667 - 1.9));;
        P_6670.set(6, (x_6666 + 6.0));;
        P_6670.set(7, (y_6667 - 1.0));;
        P_6670.set(8, (x_6666 + 13.0));;
        P_6670.set(9, ((y_6667 + (0.5 * f_6668)) - 0.4));;
        P_6670.set(10, (x_6666 + 22.0));;
        P_6670.set(11, (y_6667 + (1.6 * g_6669)));;
        P_6670.set(12, (x_6666 + 13.0));;
        P_6670.set(13, ((y_6667 + 0.5) + (0.5 * f_6668)));;
        P_6670.set(14, (x_6666 + 5.0));;
        P_6670.set(15, (y_6667 + 1.4));;
        P_6670.set(16, (x_6666 - 3.0));;
        P_6670.set(17, (y_6667 + 1.9));;
        P_6670.set(18, (x_6666 - 7.0));;
        P_6670.set(19, (y_6667 + 1.3));;
        self.f_fill_919(&P_6670, 10, &<Ta<f32>>::u(), d_6671.get(0), d_6671.get(1), d_6671.get(2), a_6664, 0);
        P_6670.set(0, (x_6666 - 4.0));;
        P_6670.set(1, y_6667);;
        P_6670.set(2, (x_6666 + 7.0));;
        P_6670.set(3, (y_6667 + 0.2));;
        P_6670.set(4, (x_6666 + 8.5));;
        P_6670.set(5, ((y_6667 + 1.8) - (2.4 * f_6668)));;
        P_6670.set(6, (x_6666 + 10.0));;
        P_6670.set(7, ((y_6667 + 3.4) - (5.0 * g_6669)));;
        P_6670.set(8, (x_6666 + 5.0));;
        P_6670.set(9, ((y_6667 + 3.4) - (3.6 * f_6668)));;
        P_6670.set(10, (x_6666 - 1.0));;
        P_6670.set(11, ((y_6667 + 2.2) - (1.2 * f_6668)));;
        self.f_fill_919(&P_6670, 6, &<Ta<f32>>::u(), ((d_6671.get(0) + e_6672.get(0)) / 2.0), ((d_6671.get(1) + e_6672.get(1)) / 2.0), ((d_6671.get(2) + e_6672.get(2)) / 2.0), a_6664, 0);
    }

    fn f_overPx_939(&self, T_6597: &Arr<Ta<f32>>, w0_6598: f64, w1_6599: f64, w2_6600: f64, lv_6601: &Arr<Arr<f64>>, off_6602: i64, ov_6603: f64) {
        let mut x_6604: i64 = 0;
        let mut y_6605: i64 = 0;
        let mut p_6606: i64 = 0;
        let mut j_6607: i64 = 0;
        let mut q_6608: f64 = f64::NAN;
        let mut a_6609: f64 = f64::NAN;
        let mut F_6610: Ta<u8> = <Ta<u8>>::u();
        let mut A_6611: Ta<f32> = <Ta<f32>>::u();
        let mut B_6612: Ta<f32> = <Ta<f32>>::u();
        let mut E_6613: Ta<f32> = <Ta<f32>>::u();
        let mut q_2_9534: Arr<f64> = <Arr<f64>>::u();
        p_6606 = 0;
        F_6610 = self.g_fb_5.clone();
        A_6611 = T_6597.get(0);
        B_6612 = T_6597.get(1);
        E_6613 = T_6597.get(2);
        y_6605 = 0;;
        'l1: while (y_6605 < (27 + 1)) {
            x_6604 = 0;;
            'l2: while (x_6604 < 128) {
                j_6607 = (i32i(i32i((i32f(((y_6605 as f64) * 1.3)) | i32i(0))) << (8 & 31)) + (i32i((x_6604 + off_6602)) & i32i(255)));;
                q_6608 = (((A_6611.get(j_6607) * w0_6598) + (B_6612.get(j_6607) * w1_6599)) + (E_6613.get(j_6607) * w2_6600));;
                q_2_9534 = lv_6601.get((if (q_6608 < 0.34) { 0 } else { (if (q_6608 < 0.45) { 1 } else { (if (q_6608 < 0.56) { 2 } else { (if (q_6608 < 0.68) { 3 } else { 4 }) }) }) }));;
                a_6609 = (ov_6603 * (if (y_6605 > 17) { (1.0 - (((y_6605 - 17) as f64) / 13.0)) } else { 1.0 }));;
                { let t0 = p_6606; let t1 = F_6610.geti(t0); let t2 = ((t1 as f64) + ((q_2_9534.get(0) - (F_6610.geti(p_6606) as f64)) * a_6609)); F_6610.set(t0, t2);  };
                { let t3 = (p_6606 + 1); let t4 = F_6610.geti(t3); let t5 = ((t4 as f64) + ((q_2_9534.get(1) - (F_6610.geti((p_6606 + 1)) as f64)) * a_6609)); F_6610.set(t3, t5);  };
                { let t6 = (p_6606 + 2); let t7 = F_6610.geti(t6); let t8 = ((t7 as f64) + ((q_2_9534.get(2) - (F_6610.geti((p_6606 + 2)) as f64)) * a_6609)); F_6610.set(t6, t8);  };
                x_6604 = x_6604 + 1; p_6606 = (p_6606 + 3);;
            }
            y_6605 = y_6605 + 1;
        }
    }

    fn f_cloudPx_943(&self, q_6651: &R<S19>, x0_6652: f64, y0_6653: f64, c_6654: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6655: i64 = 0;
        let mut y_6656: i64 = 0;
        let mut m_6657: i64 = 0;
        let mut i_6658: f64 = f64::NAN;
        let mut X_6659: i64 = 0;
        let mut x0_2_9552: i64 = 0;
        let mut m_2_9554: Arr<f64> = <Arr<f64>>::u();
        x0_2_9552 = i64f(m::round(x0_6652));;
        y_6656 = 0;;
        'l1: while ((y_6656 as f64) < q_6651.h_.get()) {
            x_6655 = 0;;
            'l2: while ((x_6655 as f64) < q_6651.w_.get()) {
                'c2: {
                    m_6657 = q_6651.m_.r().getif((((y_6656 as f64) * q_6651.w_.get()) + (x_6655 as f64)));;
                    X_6659 = (x0_2_9552 + x_6655);;
                    if ((!(m_6657 != 0) || (X_6659 < 0)) || (X_6659 >= 128)) {
                        break 'c2;
                    }
                    i_6658 = ((((y0_6653 + (y_6656 as f64)) * 128.0) + (X_6659 as f64)) * 3.0);;
                    m_2_9554 = c_6654.get(m_6657);;
                    l_g_fb_5.setf(i_6658, m_2_9554.get(0));;
                    l_g_fb_5.setf((i_6658 + 1.0), m_2_9554.get(1));;
                    l_g_fb_5.setf((i_6658 + 2.0), m_2_9554.get(2));;
                }
                x_6655 = x_6655 + 1;
            }
            y_6656 = y_6656 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S21>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8260: f64 = f64::NAN;
        let mut u_4_8262: f64 = f64::NAN;
        let mut n_2_8264: i64 = 0;
        let mut n_3_8265: i64 = 0;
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
                n_2_8264 = 0;;
                'l3: while (n_2_8264 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8264), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8264) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8264) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8264) * hw_3877.get(2))));;
                    n_2_8264 = n_2_8264 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8260 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8260)) + (self.f_lum_601(&b_3886) * u_2_8260)));;
                    n_3_8265 = 0;;
                    'l4: while (n_3_8265 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8265) * (1.0 - u_2_8260)) + (b_3886.get(n_3_8265) * u_2_8260)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8265); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8265))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8265 = n_3_8265 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8262 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8262)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8262)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_8262)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S21>, hw_3843: &Arr<f64>) {
        let mut m_3844: R<S27> = <R<S27>>::u();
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
        let mut q_2_8247: f64 = f64::NAN;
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
        hu_3872 = hw_3843.get(1);
        hd_3873 = (hw_3843.get(0) + hw_3843.get(2));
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
                    q_2_8247 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8247) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8247 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8247 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8247 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8247) * a_3862) + (H_3849.getf((q_2_8247 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8247 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8247 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8247) * a_3862) + (U_3850.getf((q_2_8247 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8247 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8247 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S21>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S21>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S27> = <R<S27>>::u();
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
                    n_3911 = m::min((r_3902[2] * m_3897.sy_.get()), ((self.f_gnd_603(&f_3891, (x_3900 + X_3895)) - y_3901) + 1.0));;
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S21>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S21>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S27> = <R<S27>>::u();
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
        let mut lean_2_8283: f64 = f64::NAN;
        let mut run_2_8284: i64 = 0;
        let mut x_3_8286: i64 = 0;
        let mut k_3_8288: i64 = 0;
        let mut k_4_8289: f64 = f64::NAN;
        let mut k_5_8290: i64 = 0;
        let mut k_6_8291: i64 = 0;
        let mut k_7_8292: i64 = 0;
        let mut y0_3_8294: f64 = f64::NAN;
        let mut g_3_8296: f64 = f64::NAN;
        let mut n_3_8298: f64 = f64::NAN;
        let mut y_3_8301: f64 = f64::NAN;
        let mut y_4_8302: i64 = 0;
        let mut v_3_8304: f64 = f64::NAN;
        let mut v_4_8305: f64 = f64::NAN;
        let mut xx_2_8306: f64 = f64::NAN;
        let mut d_2_8307: i64 = 0;
        let mut i_3_8309: i64 = 0;
        let mut bn_3_8311: i64 = 0;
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
                g_3926 = self.f_gnd_603(&f_3914, x_3923);;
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
        x_3_8286 = best_3939;;
        k_3_8288 = (x_3_8286 - X_3915);;
        y0_3_8294 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8288) as f64));;
        g_3_8296 = self.f_gnd_603(&f_3914, x_3_8286);;
        f_3914.bx_.set((x_3_8286 as f64));;
        f_3914.by_.set(y0_3_8294);;
        n_3_8298 = (g_3_8296 - y0_3_8294);;
        lean_2_8283 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8304 = 0.0;;
        run_2_8284 = 0;;
        xx_3941 = (x_3_8286 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8301 = (y0_3_8294 - 3.0);;
        'l3: while (y_3_8301 < g_3_8296) {
            if ({ let o_ = run_2_8284; run_2_8284 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8286 as f64))) > (3.0 + (n_3_8298 * 0.2))) { (if (xx_3941 > (x_3_8286 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8289 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8304 = (((d_3928 as f64) * (if (k_4_8289 < 0.3) { 0.2 } else { (if (k_4_8289 < 0.65) { 0.5 } else { (if (k_4_8289 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8283);;
                run_2_8284 = (if ((v_3_8304 * v_3_8304) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8304), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8290 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8301, (if (y_3_8301 < y0_3_8294) { (0.35 + (0.2 * ((y_3_8301 - y0_3_8294) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8290 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8290 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8290) {
                    self.f_put_606(bn_3932, y_3_8301, (if (y_3_8301 < y0_3_8294) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8290 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8301, v_3_8304]);
            y_3_8301 = y_3_8301 + 1.0;
        }
        bn_3_8311 = (if (n_3_8298 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8309 = 0;;
        'l5: while (i_3_8309 < bn_3_8311) {
            'c5: {
                k_6_8291 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8309 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8311 as f64))) * n_3_8298))));;
                if (k_6_8291 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8291)[0];;
                by_3934 = S_3937.at(k_6_8291)[1];;
                d_2_8307 = (if ((i_3_8309 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8307 = (-d_2_8307);;
                }
                len_3935 = m::min(((g_3_8296 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8298)))) as f64));;
                v_4_8305 = ((d_2_8307 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8306 = (bx_3933 + (d_2_8307 as f64));;
                y_4_8302 = 1;;
                'l6: while ((y_4_8302 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8306)), (by_3934 + (y_4_8302 as f64)), (0.72 - ((0.5 * (y_4_8302 as f64)) / len_3935)), &f_3914);
                    k_7_8292 = i64f(m::round(xx_2_8306));;
                    xx_2_8306 = (xx_2_8306 + (v_4_8305 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8306)) - k_7_8292)).abs() > 1) && ((y_4_8302 as f64) < len_3935)) {
                        self.f_put_606((k_7_8292 + d_2_8307), (by_3934 + (y_4_8302 as f64)), (0.66 - ((0.5 * (y_4_8302 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8302 = y_4_8302 + 1;
                }
            }
            i_3_8309 = i_3_8309 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S21>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6989: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_6989 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6989; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6989) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6989 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6989 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6989 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6989 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S21>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_8319: f64 = f64::NAN;
        b_3961 = f_3948.bolt_.get();
        core_3962 = m::min(1.0, (b_3961 * 1.25));
        hr_3963 = (210.0 + (45.0 * hw_3953.get(1)));
        hg_3964 = 200;
        hb_3965 = (255.0 - (40.0 * hw_3953.get(1)));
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
                    q_2_8319 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8319)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8319)), (hb_3965 + ((246.0 - hb_3965) * q_2_8319)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S21>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S27> = <R<S27>>::u();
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
        let mut E_4005: R<S28> = <R<S28>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8321: f64 = f64::NAN;
        let mut R_2_8322: f64 = f64::NAN;
        let mut x_3_8325: f64 = f64::NAN;
        let mut x_4_8326: f64 = f64::NAN;
        let mut v_3_8328: f64 = f64::NAN;
        let mut v_4_8329: f64 = f64::NAN;
        let mut v_5_8330: f64 = f64::NAN;
        let mut v_6_8331: f64 = f64::NAN;
        let mut v_7_8332: f64 = f64::NAN;
        let mut v_8_8333: f64 = f64::NAN;
        let mut y_3_8335: f64 = f64::NAN;
        let mut y_4_8336: f64 = f64::NAN;
        let mut E_2_8338: R<S28> = <R<S28>>::u();
        let mut q_2_8339: f64 = f64::NAN;
        let mut p_3_8341: f64 = f64::NAN;
        let mut j_3_8344: f64 = f64::NAN;
        let mut i_3_8348: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3974, &hw_3978, &sky_3979, &tones_3980);
        self.f_boil_600(&f_3974, &hw_3978);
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
            R_2_8322 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8328 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8322);;
                if (v_3_8328 > 0.0) {
                    v_3_8328 = (v_3_8328 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8328) * v_3_8328)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8335 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8335 < h_3985) && ((y_3_8335 + Y_3987) < f_3974.y1_.get())) && ((y_3_8335 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8335 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8325 = xa_4000;;
            'l4: while (x_3_8325 < xb_4001) {
                'c4: {
                    e_2_8321 = 0.0;;
                    if ((x_3_8325 < 0.0) || (x_3_8325 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8325 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8325 < 0.0) { (((y_3_8335 * L_4006) - 1.0) - x_3_8325) } else { (((y_3_8335 * M_4007) + x_3_8325) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8321 = E_4005.m_.r().getf((if (x_3_8325 < 0.0) { (-1.0 - x_3_8325) } else { (x_3_8325 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8335 * w_3984) + x_3_8325);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8325 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8325));;
                            } else {
                                if (x_3_8325 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8325 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8335 + Y_3987) * bw_3976) + x_3_8325) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8329 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8321 != 0.0) {
                        v_4_8329 = (v_4_8329 + ((E_4005.v_.r().getf(q_3997) - v_4_8329) * e_2_8321));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8325 + 50.0)) * m_3982.gy_.r().getf(y_3_8335));;
                        v_4_8329 = (v_4_8329 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8329))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8330 = ((((i64f(m::floor(((v_4_8329 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8330 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8330 = 7.99;;
                        }
                        k_3996 = (v_5_8330 - ((i32f(v_5_8330) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8330) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8329) | i32i(0));;
                        v_4_8329 = (v_4_8329 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8329 } else { (if (v_4_8329 > 0.68) { ((v_4_8329 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8331 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8331 = (v_6_8331 + ((hz_4010.get(0) - v_6_8331) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8331 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8332 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8332 = (v_7_8332 + ((hz_4010.get(1) - v_7_8332) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8332 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8333 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8333 = (v_8_8333 + ((hz_4010.get(2) - v_8_8333) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8333 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8325 = x_3_8325 + 1.0;
            }
            y_3_8335 = y_3_8335 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8336 = f_3974.y0_.get();;
            'l5: while (y_4_8336 < Y_3987) {
                x_4_8326 = f_3974.x0_.get();;
                'l6: while (x_4_8326 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8341 = (x_4_8326 - (X_3986 as f64));;
                        if ((p_3_8341 < (-L_4006)) || (p_3_8341 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8341 < 0.0) || (p_3_8341 >= w_3984)) {
                            E_2_8338 = m_3982.en_.r().get((if (p_3_8341 < 0.0) { 0 } else { 1 }));;
                            q_2_8339 = (if (p_3_8341 < 0.0) { (-1.0 - p_3_8341) } else { (p_3_8341 - w_3984) });;
                            if ((E_2_8338.k_.r().getf(q_2_8339) * m_3982.a_.r().get(E_2_8338.p_.r().getif(q_2_8339))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8341) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8344 = (((y_4_8336 * bw_3976) + x_4_8326) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8344 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8348 = (((Y_3987 * bw_3976) + x_4_8326) * 3.0);;
                        buf_3975.setif(j_3_8344, buf_3975.getif(i_3_8348));;
                        buf_3975.setif((j_3_8344 + 1.0), buf_3975.getif((i_3_8348 + 1.0)));;
                        buf_3975.setif((j_3_8344 + 2.0), buf_3975.getif((i_3_8348 + 2.0)));;
                    }
                    x_4_8326 = x_4_8326 + 1.0;
                }
                y_4_8336 = y_4_8336 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_smooth01_150_2(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_massPx_940(&self, T_6614: &Ta<f32>, N_6615: &Ta<f32>, c_6616: &Arr<Arr<f64>>, up_6617: f64, off_6618: i64, fl_6619: i64) {
        let mut x_6620: i64 = 0;
        let mut y_6621: i64 = 0;
        let mut e_6622: f64 = f64::NAN;
        let mut j_6623: i64 = 0;
        let mut q_6624: i64 = 0;
        let mut F_6625: Ta<u8> = <Ta<u8>>::u();
        let mut i_6626: i64 = 0;
        let mut t_6627: i64 = 0;
        let mut a_6628: f64 = f64::NAN;
        let mut q_2_9537: f64 = f64::NAN;
        let mut q_3_9538: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9540: f64 = f64::NAN;
        F_6625 = self.g_fb_5.clone();
        x_6620 = 0;;
        'l1: while (x_6620 < 128) {
            q_6624 = (x_6620 + off_6618);;
            e_6622 = (((((17.0 + (5.5 * self.f_smooth01_150_2(x_6620, 14, 110))) + ((T_6614.get((i32i(i32i(29) << (8 & 31)) + (i32i(q_6624) & i32i(255)))) - 0.5) * 6.0)) + (1.8 * self.f_hsh_84_0(((i32i(q_6624) >> (3 & 31)) % 97)))) + (1.2 * self.f_hsh_84_0((((i32i(q_6624) >> (1 & 31)) % 89) + 7)))) - (38.0 * (1.0 - self.f_smooth01_150_0(((up_6617 * 1.7) - ((x_6620 as f64) * 0.0055)), 0, 1))));;
            e_2_9540 = m::min(22.0, (e_6622 - 1.5));;
            y_6621 = 0;;
            'l2: while ((y_6621 as f64) < e_2_9540) {
                a_6628 = (if ((e_2_9540 - (y_6621 as f64)) < 1.0) { (e_2_9540 - (y_6621 as f64)) } else { 1.0 });;
                j_6623 = (i32i(i32i((i32i((y_6621 * 2)) & i32i(63))) << (8 & 31)) + (i32i((q_6624 + (i32i(y_6621) >> (1 & 31)))) & i32i(255)));;
                q_2_9537 = ((T_6614.get(j_6623) * 0.7) + (N_6615.get((((i32i(((y_6621 * 2) + 9)) & i32i(63)) * 256) + (i32i((x_6620 + off_6618)) & i32i(255)))) * 0.3));;
                t_6627 = (if ((e_2_9540 - (y_6621 as f64)) < 1.6) { 4 } else { (if ((e_2_9540 - (y_6621 as f64)) < 4.0) { 0 } else { (if (q_2_9537 < 0.36) { 0 } else { (if (q_2_9537 < 0.48) { 1 } else { (if (q_2_9537 < 0.62) { 2 } else { 3 }) }) }) }) });;
                q_3_9538 = c_6616.get(t_6627);;
                i_6626 = (((y_6621 * 128) + x_6620) * 3);;
                { let t0 = i_6626; let t1 = F_6625.geti(t0); let t2 = ((t1 as f64) + (((q_3_9538.get(0) + (fl_6619 as f64)) - (F_6625.geti(i_6626) as f64)) * a_6628)); F_6625.set(t0, t2);  };
                { let t3 = (i_6626 + 1); let t4 = F_6625.geti(t3); let t5 = ((t4 as f64) + (((q_3_9538.get(1) + (fl_6619 as f64)) - (F_6625.geti((i_6626 + 1)) as f64)) * a_6628)); F_6625.set(t3, t5);  };
                { let t6 = (i_6626 + 2); let t7 = F_6625.geti(t6); let t8 = ((t7 as f64) + (((q_3_9538.get(2) + (fl_6619 as f64)) - (F_6625.geti((i_6626 + 2)) as f64)) * a_6628)); F_6625.set(t6, t8);  };
                q_6624 = (x_6620 + off_6618);;
                y_6621 = y_6621 + 1;
            }
            x_6620 = x_6620 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_sailShadow_930(&self, n_6446: i64, kx_6447: f64, ky_6448: f64, buf_6449: &Ta<f32>, op_6450: f64) {
        let mut Q_6451: R<S24> = <R<S24>>::u();
        let mut y_6452: f64 = f64::NAN;
        let mut h_6453: f64 = f64::NAN;
        let mut u_6454: f64 = f64::NAN;
        let mut l_6455: f64 = f64::NAN;
        let mut r_6456: f64 = f64::NAN;
        let mut x_6457: i64 = 0;
        let mut a_6458: i64 = 0;
        let mut b_6459: i64 = 0;
        let mut k_6460: f64 = f64::NAN;
        let mut q_6461: f64 = f64::NAN;
        let mut o_6462: f64 = f64::NAN;
        let mut y1_6463: f64 = f64::NAN;
        Q_6451 = self.g_SAIL_6149.get(n_6446);
        y1_6463 = m::min(((64 - 1) as f64), (Q_6451.y_.get() + (Q_6451.h_.get() * ky_6448)));
        y_6452 = (Q_6451.y_.get() - 1.0);;
        'l1: while (y_6452 <= y1_6463) {
            'c1: {
                h_6453 = m::max(0.0, (((y_6452 + 0.5) - Q_6451.y_.get()) / ky_6448));;
                u_6454 = (h_6453 / Q_6451.h_.get());;
                if (u_6454 > 1.0) {
                    break 'l1;
                }
                l_6455 = ((Q_6451.x_.get() + self.f_prof_908(&Q_6451.p_.get(), u_6454, 1)) + (h_6453 * kx_6447));;
                r_6456 = ((Q_6451.x_.get() + self.f_prof_908(&Q_6451.p_.get(), u_6454, 2)) + (h_6453 * kx_6447));;
                if (l_6455 < 0.0) {
                    l_6455 = 0.0;;
                }
                if (r_6456 > 128.0) {
                    r_6456 = 128.0;;
                }
                if (r_6456 <= l_6455) {
                    break 'c1;
                }
                o_6462 = (op_6450 * (1.0 - (0.18 * u_6454)));;
                a_6458 = i64f(m::floor(l_6455));;
                b_6459 = (128 - 1).min(i64f(m::floor(r_6456)));;
                x_6457 = a_6458;;
                'l2: while (x_6457 <= b_6459) {
                    k_6460 = ((m::min(r_6456, ((x_6457 + 1) as f64)) - m::max(l_6455, (x_6457 as f64))) * o_6462);;
                    q_6461 = ((y_6452 * 128.0) + (x_6457 as f64));;
                    if (k_6460 > buf_6449.getf(q_6461)) {
                        buf_6449.setf(q_6461, k_6460);;
                    }
                    x_6457 = x_6457 + 1;
                }
            }
            y_6452 = y_6452 + 1.0;
        }
    }

    fn f_stem_924(&self, S_6360: &R<S8>, n_6361: i64, u_6362: f64) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut q_6363: R<S15> = <R<S15>>::u();
        q_6363 = self.g_PLANT_6150.get(n_6361);
        l_g_SP2_6173.set(0, ((q_6363.x_.get() + ((((S_6360.wb_.r().get(n_6361) * (-0.32)) * q_6363.h_.get()) * u_6362) * u_6362)) + (if (n_6361 == 3) { (3.5 * m::sin((u_6362 * 2.6))) } else { (if (n_6361 == 4) { ((-2.4) * m::sin((u_6362 * 2.2))) } else { 0.0 }) })));;
        l_g_SP2_6173.set(1, ((q_6363.y_.get() - (q_6363.h_.get() * u_6362)) + (((m::abs(S_6360.wb_.r().get(n_6361)) * 0.08) * q_6363.h_.get()) * u_6362)));;
    }

    fn f_stemShadow_931(&self, S_6464: &R<S8>, n_6465: i64, kx_6466: f64, ky_6467: f64, buf_6468: &Ta<f32>, op_6469: f64) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut q_6470: R<S15> = <R<S15>>::u();
        let mut y_6471: i64 = 0;
        let mut h_6472: f64 = f64::NAN;
        let mut u_6473: f64 = f64::NAN;
        let mut x_6474: f64 = f64::NAN;
        let mut w_6475: f64 = f64::NAN;
        let mut i_6476: i64 = 0;
        let mut a_6477: i64 = 0;
        let mut k_6478: f64 = f64::NAN;
        let mut p_6479: i64 = 0;
        let mut y1_6480: f64 = f64::NAN;
        q_6470 = self.g_PLANT_6150.get(n_6465);
        w_6475 = (if (n_6465 == 4) { 2.2 } else { 1.5 });
        y1_6480 = m::min(((64 - 1) as f64), (q_6470.y_.get() + (q_6470.h_.get() * ky_6467)));
        y_6471 = i64f(m::floor(q_6470.y_.get()));;
        'l1: while ((y_6471 as f64) <= y1_6480) {
            h_6472 = m::max(0.0, ((((y_6471 as f64) + 0.5) - q_6470.y_.get()) / ky_6467));;
            u_6473 = m::min(1.0, (h_6472 / q_6470.h_.get()));;
            self.f_stem_924(&S_6464, n_6465, u_6473);
            x_6474 = ((l_g_SP2_6173.get(0) + (h_6472 * kx_6466)) - (w_6475 / 2.0));;
            a_6477 = i64f(m::floor(x_6474));;
            i_6476 = a_6477;;
            'l2: while (i_6476 <= (a_6477 + 3)) {
                'c2: {
                    k_6478 = ((m::min((x_6474 + w_6475), ((i_6476 + 1) as f64)) - m::max(x_6474, (i_6476 as f64))) * op_6469);;
                    if (((k_6478 <= 0.0) || (i_6476 < 0)) || (i_6476 >= 128)) {
                        break 'c2;
                    }
                    p_6479 = ((y_6471 * 128) + i_6476);;
                    if (k_6478 > buf_6468.get(p_6479)) {
                        buf_6468.set(p_6479, k_6478);;
                    }
                }
                i_6476 = i_6476 + 1;
            }
            y_6471 = y_6471 + 1;
        }
    }

    fn f_leafGeo_920(&self, x_6336: f64, y_6337: f64, a_6338: f64, l_6339: f64, w_6340: f64, bd_6341: f64, kd_6342: f64) {
        let l_g_PX_6162 = self.g_PX_6162.sl();
        let l_g_SX_6163 = self.g_SX_6163.sl();
        let mut x_6336 = x_6336;
        let mut y_6337 = y_6337;
        let mut i_6343: i64 = 0;
        let mut Z_6344: [f64; 5] = <[f64; 5]>::u();
        let mut u_6345: f64 = f64::NAN;
        let mut st_6346: f64 = f64::NAN;
        Z_6344 = self.g_WD_6167.getf(kd_6342);
        u_6345 = a_6338;
        st_6346 = (l_6339 / 4.0);
        i_6343 = 0;;
        'l1: while (i_6343 < 5) {
            l_g_PX_6162.set((i_6343 * 2), x_6336);;
            l_g_PX_6162.set(((i_6343 * 2) + 1), y_6337);;
            l_g_SX_6163.set((i_6343 * 2), ((m::cos(u_6345) * w_6340) * vg(&Z_6344, i_6343)));;
            l_g_SX_6163.set(((i_6343 * 2) + 1), ((m::sin(u_6345) * w_6340) * vg(&Z_6344, i_6343)));;
            x_6336 = (x_6336 + (m::sin(u_6345) * st_6346));;
            y_6337 = (y_6337 - (m::cos(u_6345) * st_6346));;
            u_6345 = (u_6345 + (bd_6341 * (0.16 + ((i_6343 as f64) * 0.12))));;
            i_6343 = i_6343 + 1;
        }
    }

    fn f_whole_922(&self) {
        let l_g_PX_6162 = self.g_PX_6162.sl();
        let l_g_SX_6163 = self.g_SX_6163.sl();
        let l_g_QX_6164 = self.g_QX_6164.sl();
        let mut i_6349: i64 = 0;
        i_6349 = 0;
        'l1: while (i_6349 < 5) {
            l_g_QX_6164.set((i_6349 * 2), (l_g_PX_6162.get((i_6349 * 2)) - l_g_SX_6163.get((i_6349 * 2))));;
            l_g_QX_6164.set(((i_6349 * 2) + 1), (l_g_PX_6162.get(((i_6349 * 2) + 1)) - l_g_SX_6163.get(((i_6349 * 2) + 1))));;
            l_g_QX_6164.set((18 - (i_6349 * 2)), (l_g_PX_6162.get((i_6349 * 2)) + l_g_SX_6163.get((i_6349 * 2))));;
            l_g_QX_6164.set((19 - (i_6349 * 2)), (l_g_PX_6162.get(((i_6349 * 2) + 1)) + l_g_SX_6163.get(((i_6349 * 2) + 1))));;
            i_6349 = i_6349 + 1;
        }
    }

    fn f_throwIt_923(&self, P_6350: &Ta<f64>, n_6351: i64, fx_6352: f64, fy_6353: f64, kx_6354: f64, ky_6355: f64, buf_6356: &Ta<f32>, op_6357: f64) {
        let l_g_TX_6171 = self.g_TX_6171.sl();
        let mut i_6358: i64 = 0;
        let mut h_6359: f64 = f64::NAN;
        i_6358 = 0;
        'l1: while (i_6358 < n_6351) {
            h_6359 = (fy_6353 - P_6350.get(((i_6358 * 2) + 1)));
            l_g_TX_6171.set((i_6358 * 2), (P_6350.get((i_6358 * 2)) + (h_6359 * kx_6354)));;
            l_g_TX_6171.set(((i_6358 * 2) + 1), (fy_6353 + (h_6359 * ky_6355)));;
            i_6358 = i_6358 + 1;
        }
        self.f_fill_919(&self.g_TX_6171, n_6351, &buf_6356, 0.0, 0.0, 0.0, op_6357, (i64f(m::floor(fy_6353)) - 1));
    }

    fn f_half_921(&self, sg_6347: i64) {
        let l_g_PX_6162 = self.g_PX_6162.sl();
        let l_g_QX_6164 = self.g_QX_6164.sl();
        let l_g_SX_6163 = self.g_SX_6163.sl();
        let mut i_6348: i64 = 0;
        i_6348 = 0;
        'l1: while (i_6348 < 5) {
            l_g_QX_6164.set((i_6348 * 2), l_g_PX_6162.get((i_6348 * 2)));;
            l_g_QX_6164.set(((i_6348 * 2) + 1), l_g_PX_6162.get(((i_6348 * 2) + 1)));;
            l_g_QX_6164.set((18 - (i_6348 * 2)), (l_g_PX_6162.get((i_6348 * 2)) + (l_g_SX_6163.get((i_6348 * 2)) * (sg_6347 as f64))));;
            l_g_QX_6164.set((19 - (i_6348 * 2)), (l_g_PX_6162.get(((i_6348 * 2) + 1)) + (l_g_SX_6163.get(((i_6348 * 2) + 1)) * (sg_6347 as f64))));;
            i_6348 = i_6348 + 1;
        }
    }

    fn f_pxs_927_0(&self, x_6412: f64, y_6413: f64, c_6414: [f64; 3], a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = i64f(m::floor(x_6412));;
        y_2_9411 = i64f(m::floor(y_6413));;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414[0] * m_6416);
        g_6420 = (c_6414[1] * m_6416);
        b_6421 = (c_6414[2] * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_pxs_927_1(&self, x_6412: f64, y_6413: f64, c_6414: &Arr<f64>, a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = i64f(m::floor(x_6412));;
        y_2_9411 = i64f(m::floor(y_6413));;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414.get(0) * m_6416);
        g_6420 = (c_6414.get(1) * m_6416);
        b_6421 = (c_6414.get(2) * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_leafDraw_926(&self, S_6387: &R<S8>, n_6388: i64, i_6389: f64, a_6390: f64, c_6391: &R<S13>, q_6392: &R<S15>) {
        let l_g_PX_6162 = self.g_PX_6162.sl();
        let l_g_SX_6163 = self.g_SX_6163.sl();
        let mut K_6393: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut s_6394: i64 = 0;
        let mut r_6395: f64 = f64::NAN;
        let mut g_6396: f64 = f64::NAN;
        let mut b_6397: f64 = f64::NAN;
        let mut A_6398: [f64; 3] = <[f64; 3]>::u();
        let mut fa_6399: f64 = f64::NAN;
        let mut fb2_6400: f64 = f64::NAN;
        let mut j_6401: i64 = 0;
        let mut hz_6402: f64 = f64::NAN;
        let mut sn_6403: f64 = f64::NAN;
        let mut sd_6404: f64 = f64::NAN;
        let mut k_6405: f64 = f64::NAN;
        let mut gl_6406: f64 = f64::NAN;
        let mut x_6407: f64 = f64::NAN;
        let mut y_6408: f64 = f64::NAN;
        let mut x1_6409: f64 = f64::NAN;
        let mut y1_6410: i64 = 0;
        let mut m_6411: f64 = f64::NAN;
        let mut s_2_9386: i64 = 0;
        let mut s_3_9387: i64 = 0;
        let mut r_3_9393: [f64; 3] = <[f64; 3]>::u();
        let mut k_3_9397: f64 = f64::NAN;
        let mut k_4_9398: f64 = f64::NAN;
        let mut k_5_9399: f64 = f64::NAN;
        let mut j_2_9400: i64 = 0;
        let mut m_3_9402: f64 = f64::NAN;
        let mut x_3_9404: f64 = f64::NAN;
        let mut y_3_9406: f64 = f64::NAN;
        let mut y1_2_9408: i64 = 0;
        K_6393 = self.g_LCOL_6151.getf(q_6392.c_.get());
        hz_6402 = (if (n_6388 < 3) { (0.3 + (0.4 * c_6391.d[0].get())) } else { (c_6391.d[0].get() * 0.16) });
        sn_6403 = c_6391.d[1].get();
        gl_6406 = (c_6391.d[2].get() * 0.3);
        s_6394 = (-1);;
        'l1: while (s_6394 < 2) {
            self.f_half_921(s_6394);
            A_6398 = K_6393.get((if ((s_6394 > 0) == (a_6390 > S_6387.th_.r().get(n_6388))) { 1 } else { 0 }));;
            sd_6404 = ((s_6394 as f64) * m::cos(a_6390));;
            fa_6399 = (c_6391.d[3].get() * ((0.62 + (((0.5 * (s_6394 as f64)) * m::cos(a_6390)) * S_6387.da_.r().get(n_6388))) - ((0.1 * a_6390) * (s_6394 as f64))));;
            fb2_6400 = (c_6391.d[4].get() * (0.62 + (((0.5 * (s_6394 as f64)) * m::cos(a_6390)) * S_6387.db_.r().get(n_6388))));;
            r_6395 = (A_6398[0] * (((c_6391.am_.r().get(0) + (c_6391.WA_.r().get(0) * fa_6399)) + (c_6391.CB_.r().get(0) * fb2_6400)) + gl_6406));;
            g_6396 = (A_6398[1] * (((c_6391.am_.r().get(1) + (c_6391.WA_.r().get(1) * fa_6399)) + (c_6391.CB_.r().get(1) * fb2_6400)) + gl_6406));;
            b_6397 = (A_6398[2] * (((c_6391.am_.r().get(2) + (c_6391.WA_.r().get(2) * fa_6399)) + (c_6391.CB_.r().get(2) * fb2_6400)) + gl_6406));;
            k_6405 = (sn_6403 * (if ((((((-s_6394) as f64) * m::sin(a_6390)) * 0.5) + 0.25) > 0.0) { 0.24 } else { 0.0 }));;
            r_6395 = (r_6395 + ((c_6391.sn_.r().get(0) - r_6395) * k_6405));;
            g_6396 = (g_6396 + ((c_6391.sn_.r().get(1) - g_6396) * k_6405));;
            b_6397 = (b_6397 + ((c_6391.sn_.r().get(2) - b_6397) * k_6405));;
            r_6395 = (r_6395 + ((c_6391.hz_.r().get(0) - r_6395) * hz_6402));;
            g_6396 = (g_6396 + ((c_6391.hz_.r().get(1) - g_6396) * hz_6402));;
            b_6397 = (b_6397 + ((c_6391.hz_.r().get(2) - b_6397) * hz_6402));;
            self.f_fill_919(&self.g_QX_6164, 10, &<Ta<f32>>::u(), m::min(255.0, r_6395), m::min(255.0, g_6396), m::min(255.0, b_6397), 1.0, 0);
            s_6394 = (s_6394 + 2);;
        }
        if (n_6388 < 3) {
            return;
        }
        S_6387.lx_.r().setf(((((n_6388 - 3) * 7) as f64) + i_6389), l_g_PX_6162.get(8));;
        S_6387.ly_.r().setf(((((n_6388 - 3) * 7) as f64) + i_6389), l_g_PX_6162.get(9));;
        j_6401 = 0;;
        'l2: while (j_6401 < 12) {
            m_6411 = (((j_6401 as f64) / 12.0) * 3.4);;
            s_2_9386 = i64f(m::floor(m_6411));;
            m_6411 = (m_6411 - (s_2_9386 as f64));;
            x_6407 = (l_g_PX_6162.get((s_2_9386 * 2)) + ((l_g_PX_6162.get(((s_2_9386 * 2) + 2)) - l_g_PX_6162.get((s_2_9386 * 2))) * m_6411));;
            y_6408 = (l_g_PX_6162.get(((s_2_9386 * 2) + 1)) + ((l_g_PX_6162.get(((s_2_9386 * 2) + 3)) - l_g_PX_6162.get(((s_2_9386 * 2) + 1))) * m_6411));;
            k_3_9397 = (0.5 + (0.5 * m::sin((((S_6387.d[3].get() * 1.5) - ((j_6401 as f64) * 0.5)) + (i_6389 * 0.9)))));;
            k_4_9398 = (((0.3 + ((0.5 * c_6391.d[2].get()) * k_3_9397)) + (0.15 * c_6391.d[5].get())) + ((0.4 * c_6391.d[6].get()) * ((j_6401 as f64) / 12.0)));;
            r_3_9393 = K_6393.get(2);;
            self.f_pxs_927_0(x_6407, y_6408, r_3_9393, (k_4_9398 * (1.0 - hz_6402)), (((c_6391.d[2].get() * 0.35) + (c_6391.d[5].get() * 0.12)) + (0.6 * (c_6391.am_.r().get(1) + (0.3 * c_6391.d[3].get())))));
            j_6401 = j_6401 + 1;
        }
        if ((sn_6403 > 0.05) || (c_6391.d[7].get() > 0.1)) {
            x_3_9404 = l_g_PX_6162.get(8);;
            y_3_9406 = l_g_PX_6162.get(9);;
            if (sn_6403 > 0.05) {
                j_2_9400 = 1;;
                'l3: while (j_2_9400 < 9) {
                    'c3: {
                        m_3_9402 = (1.4 + ((j_2_9400 as f64) * 0.3));;
                        s_3_9387 = 3.min(i64f(m::floor(m_3_9402)));;
                        m_3_9402 = (m_3_9402 - (s_3_9387 as f64));;
                        if (S_6387.ht_.r().get((i32f(((((j_2_9400 * 3) as f64) + (i_6389 * 17.0)) + (n_6388 as f64))) & i32i(1023))) < 0.2) {
                            break 'c3;
                        }
                        k_5_9399 = m::abs(l_g_SX_6163.get(((s_3_9387 * 2) + 1)));;
                        if ((k_5_9399 < 0.8) && (j_2_9400 < 8)) {
                            break 'c3;
                        }
                        self.f_pxs_927_1((l_g_PX_6162.get((s_3_9387 * 2)) + ((l_g_PX_6162.get(((s_3_9387 * 2) + 2)) - l_g_PX_6162.get((s_3_9387 * 2))) * m_3_9402)), ((l_g_PX_6162.get(((s_3_9387 * 2) + 1)) + ((l_g_PX_6162.get(((s_3_9387 * 2) + 3)) - l_g_PX_6162.get(((s_3_9387 * 2) + 1))) * m_3_9402)) - (k_5_9399 * 0.7)), &c_6391.sn_.get(), sn_6403, 1.0);
                        if (((n_6388 == 4) && (i_6389 == 3.0)) && (S_6387.op_.r().get(4) < 0.4)) {
                            j_2_9400 = 0;;
                            'l4: while (j_2_9400 < 14) {
                                self.f_pxs_927_1(((x_3_9404 - 2.0) + self.g_CAP_6166.get((j_2_9400 * 2))), ((y_3_9406 - 1.0) + self.g_CAP_6166.get(((j_2_9400 * 2) + 1))), &(if (self.g_CAP_6166.get((j_2_9400 * 2)) > 3.0) { c_6391.i1_.get() } else { c_6391.sn_.get() }), self.f_clamp_2_0(((sn_6403 * 3.0) - ((j_2_9400 as f64) * 0.12)), 0, 1), 1.0);
                                j_2_9400 = j_2_9400 + 1;
                            }
                        }
                    }
                    j_2_9400 = j_2_9400 + 1;
                }
            }
            if (c_6391.d[7].get() > 0.1) {
                x1_6409 = (1.0 + (2.6 * S_6387.ht_.r().getf(((i_6389 * 7.0) + (n_6388 as f64)))));;
                y1_6410 = 0;;
                'l5: while ((y1_6410 as f64) < (x1_6409 * c_6391.d[7].get())) {
                    self.f_pxs_927_1(x_3_9404, ((y_3_9406 + 1.0) + (y1_6410 as f64)), &c_6391.icc_.get(), 0.9, 1.0);
                    y1_6410 = y1_6410 + 1;
                }
                if tr((i_6389 % 2.0)) {
                    y1_2_9408 = 0;;
                    'l6: while ((y1_2_9408 as f64) < (x1_6409 * c_6391.d[7].get())) {
                        self.f_pxs_927_1(l_g_PX_6162.get(4), ((l_g_PX_6162.get(5) + 2.0) + (y1_2_9408 as f64)), &c_6391.icc_.get(), 0.8, 1.0);
                        y1_2_9408 = y1_2_9408 + 1;
                    }
                }
            }
        }
    }

    fn f_plantLeaves_925(&self, S_6364: &R<S8>, n_6365: i64, md_6366: i64, c_6367: &R<S13>, kx_6368: f64, ky_6369: f64, buf_6370: &Ta<f32>, op_6371: f64) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut q_6372: R<S15> = <R<S15>>::u();
        let mut i_6373: f64 = f64::NAN;
        let mut a_6374: f64 = f64::NAN;
        let mut m_6375: f64 = f64::NAN;
        let mut u_6376: f64 = f64::NAN;
        let mut l_6377: f64 = f64::NAN;
        let mut w_6378: f64 = f64::NAN;
        let mut bd_6380: f64 = f64::NAN;
        let mut wb_6381: f64 = f64::NAN;
        let mut th_6382: f64 = f64::NAN;
        let mut O_6383: f64 = f64::NAN;
        let mut D_6384: f64 = f64::NAN;
        let mut nn_6385: f64 = f64::NAN;
        let mut o_6386: i64 = 0;
        let mut m_2_9379: i64 = 0;
        q_6372 = self.g_PLANT_6150.get(n_6365);
        wb_6381 = S_6364.wb_.r().get(n_6365);
        th_6382 = S_6364.th_.r().get(n_6365);
        O_6383 = S_6364.op_.r().get(n_6365);
        D_6384 = S_6364.dr_.r().get(n_6365);
        nn_6385 = q_6372.n_.get();
        o_6386 = 0;;
        'l1: while ((o_6386 as f64) < nn_6385) {
            'c1: {
                if (q_6372.k_.get() == 0.0) {
                    i_6373 = (if ((o_6386 as f64) < (nn_6385 - 1.0)) { (if ((i32i(o_6386) & i32i(1)) != 0) { ((nn_6385 - 1.0) - ((i32i(o_6386) >> (1 & 31)) as f64)) } else { ((i32i(o_6386) >> (1 & 31)) as f64) }) } else { ((i32f(nn_6385) >> (1 & 31)) as f64) });;
                    m_6375 = ((i_6373 / (nn_6385 - 1.0)) - 0.5);;
                    self.f_stem_924(&S_6364, n_6365, 1.0);
                    a_6374 = ((th_6382 * 0.8) + (m_6375 * (0.22 + (2.3 * O_6383))));;
                    l_6377 = (q_6372.l_.get() * ((1.0 - (0.34 * m::abs(m_6375))) - (0.05 * ((i32f(i_6373) & i32i(1)) as f64))));;
                    w_6378 = (q_6372.w_.get() * (0.5 + (0.5 * m::min(1.0, O_6383))));;
                    bd_6380 = (D_6384 * self.f_clamp_2_0((a_6374 * 1.4), (-1), 1));;
                } else {
                    i_6373 = (o_6386 as f64);;
                    u_6376 = (0.36 + ((0.64 * i_6373) / (nn_6385 - 1.0)));;
                    self.f_stem_924(&S_6364, n_6365, u_6376);
                    m_2_9379 = (if ((i32f(i_6373) & i32i(1)) != 0) { 1 } else { (-1) });;
                    a_6374 = (if (i_6373 == (nn_6385 - 1.0)) { (th_6382 * 0.8) } else { ((((m_2_9379 as f64) * (0.2 + (1.05 * O_6383))) * (1.2 - (0.45 * u_6376))) + (th_6382 * 0.55)) });;
                    l_6377 = (q_6372.l_.get() * (1.06 - (0.42 * m::abs((u_6376 - 0.62)))));;
                    w_6378 = (q_6372.w_.get() * (0.6 + (0.4 * m::min(1.0, O_6383))));;
                    bd_6380 = (D_6384 * self.f_clamp_2_0((a_6374 * 1.4), (-1), 1));;
                }
                a_6374 = (a_6374 + ((((-wb_6381) * (0.75 + (0.25 * m::sin((i_6373 * 1.3))))) * (0.9 + (0.35 * a_6374))) + (0.03 * m::sin((((S_6364.d[3].get() * 0.9) + (i_6373 * 1.1)) + (n_6365 as f64))))));;
                bd_6380 = (bd_6380 + ((-wb_6381) * 0.7));;
                if (n_6365 > 2) {
                    a_6374 = (a_6374 + S_6364.tip_.r().getf(((((n_6365 - 3) * 7) as f64) + i_6373)));;
                }
                self.f_leafGeo_920(l_g_SP2_6173.get(0), l_g_SP2_6173.get(1), a_6374, l_6377, w_6378, bd_6380, q_6372.k_.get());
                if (md_6366 != 0) {
                    self.f_whole_922();
                    if (md_6366 == 3) {
                        self.f_throwIt_923(&self.g_QX_6164, 10, q_6372.x_.get(), q_6372.y_.get(), 0.0, 0.62, &buf_6370, op_6371);
                    } else {
                        self.f_throwIt_923(&self.g_QX_6164, 10, q_6372.x_.get(), q_6372.y_.get(), kx_6368, ky_6369, &buf_6370, op_6371);
                    }
                    break 'c1;
                }
                self.f_leafDraw_926(&S_6364, n_6365, i_6373, a_6374, &c_6367, &q_6372);
            }
            o_6386 = o_6386 + 1;
        }
    }

    fn f_shadows_932(&self, S_6481: &R<S8>, sx_6482: f64, gain_6483: f64, ky_6484: f64, buf_6485: &Ta<f32>, op_6486: f64, mr_6487: i64) {
        let mut n_6488: i64 = 0;
        let mut q_6489: R<S24> = <R<S24>>::u();
        let mut k_6490: f64 = f64::NAN;
        let mut n_2_9435: i64 = 0;
        let mut q_3_9437: R<S15> = <R<S15>>::u();
        let mut k_3_9439: f64 = f64::NAN;
        n_6488 = 0;;
        'l1: while (n_6488 < self.g_SAIL_6149.len()) {
            q_6489 = self.g_SAIL_6149.get(n_6488);;
            k_6490 = (if (mr_6487 != 0) { 0.0 } else { self.f_clamp_2_1(((q_6489.x_.get() - sx_6482) * gain_6483), (-1.1), 1.1) });;
            self.f_sailShadow_930(n_6488, k_6490, ky_6484, &buf_6485, (op_6486 * (if (n_6488 < 2) { 0.8 } else { 1.0 })));
            n_6488 = n_6488 + 1;
        }
        n_2_9435 = 3;;
        'l2: while (n_2_9435 < self.g_PLANT_6150.len()) {
            q_3_9437 = self.g_PLANT_6150.get(n_2_9435);;
            k_3_9439 = (if (mr_6487 != 0) { 0.0 } else { self.f_clamp_2_1(((q_3_9437.x_.get() - sx_6482) * gain_6483), (-1.1), 1.1) });;
            self.f_stemShadow_931(&S_6481, n_2_9435, k_3_9439, ky_6484, &buf_6485, op_6486);
            self.f_plantLeaves_925(&S_6481, n_2_9435, (if (mr_6487 != 0) { 3 } else { 1 }), &<R<S13>>::u(), k_3_9439, ky_6484, &buf_6485, (op_6486 * 0.92));
            n_2_9435 = n_2_9435 + 1;
        }
    }

    fn f_patch_970(&self, x_6906: i64, y_6907: i64) -> i64 {
        let mut e_6908: f64 = f64::NAN;
        let mut u_6909: f64 = f64::NAN;
        let mut z_6910: f64 = f64::NAN;
        e_6908 = ((self.g_PG2_6230.r().get((i32i(i32i((i32i((y_6907 * 3)) & i32i(63))) << (8 & 31)) + (i32i((x_6906 + 256)) & i32i(255)))) - 0.5) * 13.0);
        u_6909 = (((((x_6906 as f64) + self.g_PP_6231.get()) + (((y_6907 - 44) as f64) * 1.1)) + e_6908) % 92.0);
        z_6910 = ((((((x_6906 as f64) + self.g_PP_6231.get()) + 26.0) - (((y_6907 - 44) as f64) * 0.6)) + e_6908) % 92.0);
        return (i32i((if ((u_6909 > 4.0) && (u_6909 < 44.0)) { 1 } else { 0 })) | i32i((if ((z_6910 > 4.0) && (z_6910 < 40.0)) { 2 } else { 0 })));
    }

    fn f_groundRow_934(&self, S_6494: &R<S8>, c_6495: &R<S13>, y_6496: i64) {
        let mut x_6497: i64 = 0;
        let mut i_6498: i64 = 0;
        let mut p_6499: i64 = 0;
        let mut F_6500: Ta<u8> = <Ta<u8>>::u();
        let mut T_6501: Ta<u8> = <Ta<u8>>::u();
        let mut V_6502: Ta<u8> = <Ta<u8>>::u();
        let mut E_6503: Ta<f32> = <Ta<f32>>::u();
        let mut FF_6504: Ta<f32> = <Ta<f32>>::u();
        let mut P_6505: Ta<f32> = <Ta<f32>>::u();
        let mut O_6506: Ta<u8> = <Ta<u8>>::u();
        let mut A_6507: Ta<f32> = <Ta<f32>>::u();
        let mut B_6508: Ta<f32> = <Ta<f32>>::u();
        let mut M_6509: Ta<f32> = <Ta<f32>>::u();
        let mut N_6510: Ta<f32> = <Ta<f32>>::u();
        let mut GN_6511: Ta<f32> = <Ta<f32>>::u();
        let mut HT_6512: Ta<f64> = <Ta<f64>>::u();
        let mut am0_6513: f64 = f64::NAN;
        let mut am1_6514: f64 = f64::NAN;
        let mut am2_6515: f64 = f64::NAN;
        let mut wr_6516: f64 = f64::NAN;
        let mut wg_6517: f64 = f64::NAN;
        let mut wb_6518: f64 = f64::NAN;
        let mut cr_6519: f64 = f64::NAN;
        let mut cg_6520: f64 = f64::NAN;
        let mut cb_6521: f64 = f64::NAN;
        let mut n0_6522: f64 = f64::NAN;
        let mut n1_6523: f64 = f64::NAN;
        let mut n2_6524: f64 = f64::NAN;
        let mut r_6525: f64 = f64::NAN;
        let mut g_6526: f64 = f64::NAN;
        let mut b_6527: f64 = f64::NAN;
        let mut a_6528: f64 = f64::NAN;
        let mut sa_6529: f64 = f64::NAN;
        let mut sb_6530: f64 = f64::NAN;
        let mut l0_6531: f64 = f64::NAN;
        let mut l1_6532: f64 = f64::NAN;
        let mut l2_6533: f64 = f64::NAN;
        let mut q_6534: f64 = f64::NAN;
        let mut t_6535: i64 = 0;
        let mut lv_6536: i64 = 0;
        let mut e_6537: f64 = f64::NAN;
        let mut u_6538: f64 = f64::NAN;
        let mut k_6539: i64 = 0;
        let mut wl_6540: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6541: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6542: f64 = f64::NAN;
        let mut ro_6543: i64 = 0;
        let mut r2_6544: i64 = 0;
        let mut gw_6545: f64 = f64::NAN;
        let mut sn_6546: f64 = f64::NAN;
        let mut sl_6547: f64 = f64::NAN;
        let mut hl_6548: f64 = f64::NAN;
        let mut fz_6549: f64 = f64::NAN;
        let mut wv_6550: f64 = f64::NAN;
        let mut flood_6551: f64 = f64::NAN;
        let mut fl_6552: f64 = f64::NAN;
        let mut cy_6553: f64 = f64::NAN;
        let mut gx_6554: f64 = f64::NAN;
        let mut em_6555: Ta<f64> = <Ta<f64>>::u();
        let mut ph_6556: f64 = f64::NAN;
        let mut ks_6557: f64 = f64::NAN;
        let mut ks_2_9440: f64 = f64::NAN;
        let mut sa_2_9445: f64 = f64::NAN;
        let mut sb_2_9447: f64 = f64::NAN;
        let mut q_2_9449: Ta<f64> = <Ta<f64>>::u();
        let mut q_3_9450: f64 = f64::NAN;
        let mut q_4_9451: f64 = f64::NAN;
        let mut q_5_9452: f64 = f64::NAN;
        let mut q_6_9453: f64 = f64::NAN;
        let mut q_7_9454: f64 = f64::NAN;
        let mut q_8_9455: Arr<f64> = <Arr<f64>>::u();
        let mut q_9_9456: Arr<f64> = <Arr<f64>>::u();
        let mut q_10_9457: [f64; 3] = <[f64; 3]>::u();
        let mut q_11_9458: Arr<f64> = <Arr<f64>>::u();
        let mut q_12_9459: Arr<f64> = <Arr<f64>>::u();
        let mut q_13_9460: Arr<f64> = <Arr<f64>>::u();
        let mut q_14_9461: Arr<f64> = <Arr<f64>>::u();
        let mut k_3_9464: f64 = f64::NAN;
        let mut k_4_9465: f64 = f64::NAN;
        let mut k_5_9466: f64 = f64::NAN;
        let mut k_6_9467: f64 = f64::NAN;
        let mut k_7_9468: f64 = f64::NAN;
        let mut k_8_9469: f64 = f64::NAN;
        let mut k_9_9470: f64 = f64::NAN;
        let mut k_10_9471: f64 = f64::NAN;
        let mut k_11_9472: f64 = f64::NAN;
        let mut k_12_9473: f64 = f64::NAN;
        let mut k_13_9474: f64 = f64::NAN;
        let mut k_14_9475: f64 = f64::NAN;
        let mut k_15_9476: f64 = f64::NAN;
        let mut k_16_9477: f64 = f64::NAN;
        let mut k_17_9478: f64 = f64::NAN;
        let mut k_18_9479: f64 = f64::NAN;
        let mut k_19_9480: f64 = f64::NAN;
        let mut k_20_9481: f64 = f64::NAN;
        let mut k_21_9482: f64 = f64::NAN;
        let mut k_22_9483: f64 = f64::NAN;
        let mut k_23_9484: f64 = f64::NAN;
        let mut k_24_9485: f64 = f64::NAN;
        let mut a_2_9486: f64 = f64::NAN;
        let mut a_4_9488: f64 = f64::NAN;
        let mut u_2_9494: f64 = f64::NAN;
        let mut gx_2_9499: f64 = f64::NAN;
        let mut gx_3_9500: f64 = f64::NAN;
        let mut gx_4_9501: f64 = f64::NAN;
        let mut em_3_9505: Ta<f64> = <Ta<f64>>::u();
        F_6500 = self.g_fb_5.clone();
        T_6501 = S_6494.T_.get();
        V_6502 = S_6494.V_.get();
        E_6503 = S_6494.E_.get();
        FF_6504 = S_6494.F_.get();
        P_6505 = S_6494.P_.get();
        O_6506 = S_6494.O_.get();
        A_6507 = S_6494.A_.get();
        B_6508 = S_6494.B_.get();
        M_6509 = S_6494.M_.get();
        N_6510 = S_6494.nz_.get();
        GN_6511 = S_6494.gn_.get();
        HT_6512 = S_6494.ht_.get();
        am0_6513 = c_6495.am_.r().get(0);
        am1_6514 = c_6495.am_.r().get(1);
        am2_6515 = c_6495.am_.r().get(2);
        wr_6516 = (c_6495.WA_.r().get(0) * c_6495.d[3].get());
        wg_6517 = (c_6495.WA_.r().get(1) * c_6495.d[3].get());
        wb_6518 = (c_6495.WA_.r().get(2) * c_6495.d[3].get());
        cr_6519 = (c_6495.CB_.r().get(0) * c_6495.d[4].get());
        cg_6520 = (c_6495.CB_.r().get(1) * c_6495.d[4].get());
        cb_6521 = (c_6495.CB_.r().get(2) * c_6495.d[4].get());
        n0_6522 = (1.0 / c_6495.nm_.r().get(0));
        n1_6523 = (1.0 / c_6495.nm_.r().get(1));
        n2_6524 = (1.0 / c_6495.nm_.r().get(2));
        wl_6540 = c_6495.wl_.get();
        wd_6541 = c_6495.wd_.get();
        sh_6542 = c_6495.d[20].get();
        ro_6543 = (i32f(((S_6494.d[8].get() * (0.6 + ((y_6496 as f64) * 0.012))) + (S_6494.ht_.r().get((y_6496 * 9)) * 200.0))) | i32i(0));
        r2_6544 = (i32f((((S_6494.d[8].get() * 0.5) + 90.0) - ((y_6496 * 2) as f64))) | i32i(0));
        gw_6545 = (4.5 + (((y_6496 - 27) as f64) * 0.24));
        sn_6546 = c_6495.d[1].get();
        sl_6547 = c_6495.d[15].get();
        hl_6548 = c_6495.d[14].get();
        fz_6549 = c_6495.d[16].get();
        wv_6550 = c_6495.d[18].get();
        flood_6551 = c_6495.d[19].get();
        cy_6553 = self.f_clamp_2_0((((y_6496 - 52) as f64) / 4.0), 0, 1);
        ks_6557 = 1e-9;
        x_6497 = 0;;
        'l1: while (x_6497 < 128) {
            p_6499 = ((y_6496 * 128) + x_6497);;
            i_6498 = (p_6499 * 3);;
            t_6535 = T_6501.geti(p_6499);;
            lv_6536 = V_6502.geti(p_6499);;
            sa_6529 = A_6507.get(p_6499);;
            sb_6530 = B_6508.get(p_6499);;
            q_6534 = (if (x_6497 < 54) { ((cy_6553 * m::min(1.0, (((54 - x_6497) as f64) / 8.0))) * 0.45) } else { 0.0 });;
            if (q_6534 > 0.0) {
                sa_6529 = (sa_6529 * (1.0 - q_6534));;
                sb_6530 = (sb_6530 * (1.0 - q_6534));;
            }
            if (sh_6542 > 0.01) {
                k_6539 = self.f_patch_970(x_6497, y_6496);;
                a_6528 = ((((i32i(k_6539) & i32i(1)) as f64) * sh_6542) * 0.95);;
                if (a_6528 > sa_6529) {
                    sa_6529 = a_6528;;
                }
                a_2_9486 = ((((i32i(k_6539) >> (1 & 31)) as f64) * sh_6542) * 0.95);;
                if (a_2_9486 > sb_6530) {
                    sb_6530 = a_2_9486;;
                }
            }
            sa_2_9445 = (1.0 - sa_6529);;
            sb_2_9447 = (1.0 - sb_6530);;
            l0_6531 = ((am0_6513 + (wr_6516 * sa_2_9445)) + (cr_6519 * sb_2_9447));;
            l1_6532 = ((am1_6514 + (wg_6517 * sa_2_9445)) + (cg_6520 * sb_2_9447));;
            l2_6533 = ((am2_6515 + (wb_6518 * sa_2_9445)) + (cb_6521 * sb_2_9447));;
            e_6537 = E_6503.get(p_6499);;
            fl_6552 = c_6495.fl_.r().get(lv_6536);;
            if ((t_6535 == 0) || ((((t_6535 == 1) && (flood_6551 > 0.02)) && (lv_6536 > 0)) && (e_6537 > (((-2.2) * flood_6551) + (0.9 * HT_6512.get((i32i(((x_6497 * 3) + (lv_6536 * 50))) & i32i(1023)))))))) {
                u_6538 = P_6505.get(p_6499);;
                a_4_9488 = (if (e_6537 < 0.9) { 0.86 } else { (if (e_6537 < 2.0) { 0.56 } else { (0.16 + (0.34 * u_6538)) }) });;
                if (lv_6536 == 0) {
                    a_4_9488 = (0.3 + ((0.2 * ((y_6496 - 27) as f64)) / 6.0));;
                }
                r_6525 = (wd_6541.get(0) + ((wl_6540.get(0) - wd_6541.get(0)) * a_4_9488));;
                g_6526 = (wd_6541.get(1) + ((wl_6540.get(1) - wd_6541.get(1)) * a_4_9488));;
                b_6527 = (wd_6541.get(2) + ((wl_6540.get(2) - wd_6541.get(2)) * a_4_9488));;
                if (lv_6536 != 0) {
                    q_2_9449 = self.g_HUE_6187.get(O_6506.geti(p_6499));;
                    r_6525 = (r_6525 * q_2_9449.get(0));;
                    g_6526 = (g_6526 * q_2_9449.get(1));;
                    b_6527 = (b_6527 * q_2_9449.get(2));;
                }
                q_3_9450 = N_6510.get((i32i(i32i((i32i((y_6496 * 7)) & i32i(63))) << (8 & 31)) + (i32i((x_6497 + ro_6543)) & i32i(255))));;
                if (wv_6550 > 0.02) {
                    k_3_9464 = N_6510.get((i32i(i32i((i32i(((y_6496 * 5) + 13)) & i32i(63))) << (8 & 31)) + (i32i(((x_6497 * 2) + r2_6544)) & i32i(255))));;
                    if (k_3_9464 > 0.56) {
                        k_4_9465 = m::min(0.55, (((k_3_9464 - 0.56) * 3.4) * wv_6550));;
                        r_6525 = (r_6525 + ((c_6495.fo_.r().get(0) - r_6525) * k_4_9465));;
                        g_6526 = (g_6526 + ((c_6495.fo_.r().get(1) - g_6526) * k_4_9465));;
                        b_6527 = (b_6527 + ((c_6495.fo_.r().get(2) - b_6527) * k_4_9465));;
                    } else {
                        if (k_3_9464 < 0.34) {
                            k_5_9466 = (1.0 - (0.2 * m::min(1.0, wv_6550)));;
                            r_6525 = (r_6525 * k_5_9466);;
                            g_6526 = (g_6526 * k_5_9466);;
                            b_6527 = (b_6527 * k_5_9466);;
                        }
                    }
                }
                r_6525 = (r_6525 * (l0_6531 * n0_6522));;
                g_6526 = (g_6526 * (l1_6532 * n1_6523));;
                b_6527 = (b_6527 * (l2_6533 * n2_6524));;
                k_6_9467 = (M_6509.get(p_6499) * c_6495.d[24].get());;
                if (k_6_9467 > 0.01) {
                    k_6_9467 = (k_6_9467 * (0.9 - (0.25 * q_3_9450)));;
                    r_6525 = (r_6525 + ((c_6495.rc_.r().get(0) - r_6525) * k_6_9467));;
                    g_6526 = (g_6526 + ((c_6495.rc_.r().get(1) - g_6526) * k_6_9467));;
                    b_6527 = (b_6527 + ((c_6495.rc_.r().get(2) - b_6527) * k_6_9467));;
                }
                if (c_6495.d[8].get() > 0.01) {
                    k_7_9468 = (c_6495.d[8].get() * (0.74 - (0.2 * (1.0 - sa_2_9445))));;
                    r_6525 = (r_6525 + (((252.0 * (0.4 + (0.6 * sa_2_9445))) - r_6525) * k_7_9468));;
                    g_6526 = (g_6526 + ((((160.0 + (36.0 * a_4_9488)) * (0.4 + (0.6 * sa_2_9445))) - g_6526) * k_7_9468));;
                    b_6527 = (b_6527 + ((118.0 - b_6527) * k_7_9468));;
                }
                gx_6554 = ((x_6497 as f64) - c_6495.d[9].get());;
                gx_2_9499 = (if (gx_6554 < 0.0) { (-gx_6554) } else { gx_6554 });;
                if ((gx_2_9499 < (gw_6545 * 1.7)) && (c_6495.d[22].get() > 0.02)) {
                    k_8_9469 = (1.0 - (gx_2_9499 / (gw_6545 * 1.7)));;
                    if (q_3_9450 > (0.8 - (0.32 * k_8_9469))) {
                        k_9_9470 = (m::min(0.9, (c_6495.d[22].get() * (0.3 + (0.7 * k_8_9469)))) * (0.25 + (0.75 * sa_2_9445)));;
                        r_6525 = (r_6525 + ((c_6495.gc_.r().get(0) - r_6525) * k_9_9470));;
                        g_6526 = (g_6526 + ((c_6495.gc_.r().get(1) - g_6526) * k_9_9470));;
                        b_6527 = (b_6527 + ((c_6495.gc_.r().get(2) - b_6527) * k_9_9470));;
                    }
                }
                gx_3_9500 = ((x_6497 as f64) - c_6495.d[10].get());;
                gx_4_9501 = (if (gx_3_9500 < 0.0) { (-gx_3_9500) } else { gx_3_9500 });;
                if ((gx_4_9501 < (gw_6545 * 1.2)) && (c_6495.d[23].get() > 0.02)) {
                    k_10_9471 = (1.0 - (gx_4_9501 / (gw_6545 * 1.2)));;
                    u_2_9494 = N_6510.get((i32i(i32i((i32i(((y_6496 * 7) + 31)) & i32i(63))) << (8 & 31)) + (i32i(((x_6497 + 77) + ro_6543)) & i32i(255))));;
                    if (u_2_9494 > (0.8 - (0.32 * k_10_9471))) {
                        k_11_9472 = (m::min(0.9, (c_6495.d[23].get() * (0.3 + (0.7 * k_10_9471)))) * (0.25 + (0.75 * sb_2_9447)));;
                        r_6525 = (r_6525 + ((c_6495.bc_.r().get(0) - r_6525) * k_11_9472));;
                        g_6526 = (g_6526 + ((c_6495.bc_.r().get(1) - g_6526) * k_11_9472));;
                        b_6527 = (b_6527 + ((c_6495.bc_.r().get(2) - b_6527) * k_11_9472));;
                    }
                }
                ph_6556 = c_6495.tw_.r().get(lv_6536);;
                if ((ph_6556 > 0.0) && (ph_6556 < 1.25)) {
                    k_12_9473 = (((1.0 - P_6505.get(p_6499)) - ph_6556) + (0.07 * m::sin((((x_6497 as f64) * 0.17) + (lv_6536 as f64)))));;
                    if ((k_12_9473 > 0.0) && (k_12_9473 < 0.16)) {
                        k_12_9473 = (0.3 * c_6495.d[17].get());;
                        r_6525 = (r_6525 * (1.0 - k_12_9473));;
                        g_6526 = (g_6526 * (1.0 - k_12_9473));;
                        b_6527 = (b_6527 * (1.0 - (k_12_9473 * 0.6)));;
                    }
                    k_13_9474 = (-k_12_9473);;
                    if ((k_13_9474 >= 0.0) && (k_13_9474 < 0.55)) {
                        k_14_9475 = ((if (k_13_9474 < 0.2) { 0.95 } else { (if (k_13_9474 < 0.36) { 0.5 } else { 0.22 }) }) * c_6495.d[17].get());;
                        r_6525 = (r_6525 + ((((c_6495.fo_.r().get(0) * l0_6531) * n0_6522) - r_6525) * k_14_9475));;
                        g_6526 = (g_6526 + ((((c_6495.fo_.r().get(1) * l1_6532) * n1_6523) - g_6526) * k_14_9475));;
                        b_6527 = (b_6527 + ((((c_6495.fo_.r().get(2) * l2_6533) * n2_6524) - b_6527) * k_14_9475));;
                    }
                }
                if ((c_6495.d[21].get() > 0.01) && (lv_6536 != 0)) {
                    em_6555 = self.g_GLOW_6188.get(O_6506.geti(p_6499));;
                    k_15_9476 = ((c_6495.d[21].get() * ((0.3 + (0.36 * (if (e_6537 < 2.2) { 1.0 } else { (0.35 + (0.65 * GN_6511.get((i32i(i32i((i32i((y_6496 * 6)) & i32i(63))) << (8 & 31)) + (i32i(((x_6497 * 2) + r2_6544)) & i32i(255)))))) }))) + (0.4 * c_6495.pul_.r().get(lv_6536)))) * (0.55 + (0.45 * sb_2_9447)));;
                    r_6525 = (r_6525 + (em_6555.get(0) * k_15_9476));;
                    g_6526 = (g_6526 + (em_6555.get(1) * k_15_9476));;
                    b_6527 = (b_6527 + (em_6555.get(2) * k_15_9476));;
                }
                if ((fz_6549 > 0.02) && (lv_6536 != 0)) {
                    q_4_9451 = (((fz_6549 * 1.7) - (if (e_6537 < 0.5) { 0.0 } else { (e_6537 * 0.55) })) - (0.5 * GN_6511.get((i32i(i32i((i32i((y_6496 * 6)) & i32i(63))) << (8 & 31)) + (i32i((x_6497 * 3)) & i32i(255))))));;
                    if (q_4_9451 > 0.0) {
                        q_5_9452 = (if (q_4_9451 > 0.16) { 0.9 } else { 0.55 });;
                        r_6525 = (r_6525 + ((c_6495.i1_.r().get(0) - r_6525) * q_5_9452));;
                        g_6526 = (g_6526 + ((c_6495.i1_.r().get(1) - g_6526) * q_5_9452));;
                        b_6527 = (b_6527 + ((c_6495.i1_.r().get(2) - b_6527) * q_5_9452));;
                    }
                }
                if ((sl_6547 > 0.02) && (lv_6536 != 0)) {
                    q_6_9453 = GN_6511.get((i32i(i32i((i32i(((y_6496 * 7) + 9)) & i32i(63))) << (8 & 31)) + (i32i(((x_6497 * 2) + (i32i(r2_6544) >> (2 & 31)))) & i32i(255))));;
                    q_7_9454 = ((sl_6547 * 0.5) - q_6_9453);;
                    if (q_7_9454 > 0.0) {
                        q_8_9455 = (if (q_7_9454 > 0.07) { c_6495.s1_.get() } else { c_6495.s2_.get() });;
                        r_6525 = q_8_9455.get(0);;
                        g_6526 = q_8_9455.get(1);;
                        b_6527 = q_8_9455.get(2);;
                    }
                }
                if ((((hl_6548 > 0.02) && (lv_6536 != 0)) && (e_6537 < 2.5)) && (GN_6511.get((i32i(i32i((i32i((y_6496 * 9)) & i32i(63))) << (8 & 31)) + (i32i((x_6497 * 4)) & i32i(255)))) < (hl_6548 * 0.42))) {
                    q_9_9456 = (if (HT_6512.get((i32i(((x_6497 * 13) + (y_6496 * 77))) & i32i(1023))) > 0.3) { c_6495.wh_.get() } else { c_6495.hs_.get() });;
                    r_6525 = q_9_9456.get(0);;
                    g_6526 = q_9_9456.get(1);;
                    b_6527 = q_9_9456.get(2);;
                }
            } else {
                q_10_9457 = (if (t_6535 == 1) { self.g_RIMC_6153 } else { self.g_RISC_6154 });;
                r_6525 = q_10_9457[0];;
                g_6526 = q_10_9457[1];;
                b_6527 = q_10_9457[2];;
                if (t_6535 == 2) {
                    k_16_9477 = ((y_6496 as f64) - S_6494.ry_.r().at(lv_6536).get(x_6497));;
                    k_17_9478 = (if (k_16_9477 < 1.0) { 0.8 } else { (if (k_16_9477 < 2.0) { 0.92 } else { 1.0 }) });;
                    if ((lv_6536 > 1) && (HT_6512.get((i32i(((x_6497 * 5) + (lv_6536 * 33))) & i32i(1023))) > 0.86)) {
                        k_17_9478 = (k_17_9478 * 0.93);;
                    }
                    r_6525 = (r_6525 * k_17_9478);;
                    g_6526 = (g_6526 * k_17_9478);;
                    b_6527 = (b_6527 * (k_17_9478 + 0.03));;
                }
                if (c_6495.d[13].get() > 0.02) {
                    k_18_9479 = (1.0 - (0.13 * c_6495.d[13].get()));;
                    r_6525 = (r_6525 * k_18_9479);;
                    g_6526 = (g_6526 * k_18_9479);;
                    b_6527 = (b_6527 * (k_18_9479 + (0.06 * c_6495.d[13].get())));;
                }
                ks_2_9440 = 0.0;;
                if (sn_6546 > 0.01) {
                    k_19_9480 = (if (t_6535 == 1) { (sn_6546 * 1.3) } else { ((sn_6546 * 1.25) - (((0.9 * HT_6512.get((i32i(((x_6497 * 5) + (lv_6536 * 33))) & i32i(1023)))) * ((y_6496 as f64) - S_6494.ry_.r().at(lv_6536).get(x_6497))) * 0.3)) });;
                    if (k_19_9480 > 0.3) {
                        k_20_9481 = m::min(1.0, ((k_19_9480 - 0.3) * 4.0));;
                        ks_2_9440 = (k_20_9481 * 0.55);;
                        r_6525 = (r_6525 + ((250.0 - r_6525) * k_20_9481));;
                        g_6526 = (g_6526 + ((250.0 - g_6526) * k_20_9481));;
                        b_6527 = (b_6527 + ((255.0 - b_6527) * k_20_9481));;
                    }
                }
                r_6525 = (r_6525 * l0_6531);;
                g_6526 = (g_6526 * l1_6532);;
                b_6527 = (b_6527 * l2_6533);;
                if (ks_2_9440 > 0.0) {
                    r_6525 = (r_6525 + ((c_6495.sn_.r().get(0) - r_6525) * ks_2_9440));;
                    g_6526 = (g_6526 + ((c_6495.sn_.r().get(1) - g_6526) * ks_2_9440));;
                    b_6527 = (b_6527 + ((c_6495.sn_.r().get(2) - b_6527) * ks_2_9440));;
                }
                if false {
                    k_21_9482 = (m::min(1.0, (((54 - x_6497) as f64) / 8.0)) * 0.4);;
                    r_6525 = (r_6525 + (((wl_6540.get(0) * 0.85) - r_6525) * k_21_9482));;
                    g_6526 = (g_6526 + (((wl_6540.get(1) * 0.85) - g_6526) * k_21_9482));;
                    b_6527 = (b_6527 + (((wl_6540.get(2) * 0.85) - b_6527) * k_21_9482));;
                }
                if ((hl_6548 > 0.02) && (GN_6511.get((i32i(i32i((i32i((y_6496 * 9)) & i32i(63))) << (8 & 31)) + (i32i((x_6497 * 4)) & i32i(255)))) < (hl_6548 * (if (t_6535 == 1) { 0.52 } else { 0.3 })))) {
                    q_11_9458 = (if (HT_6512.get((i32i(((x_6497 * 13) + (y_6496 * 77))) & i32i(1023))) > 0.3) { c_6495.wh_.get() } else { c_6495.hs_.get() });;
                    r_6525 = q_11_9458.get(0);;
                    g_6526 = q_11_9458.get(1);;
                    b_6527 = q_11_9458.get(2);;
                }
                if ((sl_6547 > 0.02) && (GN_6511.get((i32i(i32i((i32i((y_6496 * 7)) & i32i(63))) << (8 & 31)) + (i32i((x_6497 * 3)) & i32i(255)))) < (sl_6547 * (if (t_6535 == 1) { 0.56 } else { 0.3 })))) {
                    q_12_9459 = c_6495.s1_.get();;
                    r_6525 = q_12_9459.get(0);;
                    g_6526 = q_12_9459.get(1);;
                    b_6527 = q_12_9459.get(2);;
                }
                if (((c_6495.d[7].get() > 0.05) && (t_6535 == 2)) && (((y_6496 as f64) - S_6494.ry_.r().at(lv_6536).get(x_6497)) < (c_6495.d[7].get() * ((9.0 * N_6510.get((i32i(i32i((lv_6536 * 11)) << (8 & 31)) + (i32i((x_6497 * 7)) & i32i(255))))) - 2.6)))) {
                    q_13_9460 = c_6495.i1_.get();;
                    r_6525 = q_13_9460.get(0);;
                    g_6526 = q_13_9460.get(1);;
                    b_6527 = q_13_9460.get(2);;
                }
                if ((fl_6552 > 0.02) && (FF_6504.get(p_6499) < fl_6552)) {
                    k_22_9483 = N_6510.get((i32i(i32i((i32f((((y_6496 * 2) as f64) - S_6494.d[9].get())) & i32i(63))) << (8 & 31)) + (i32i(((x_6497 * 13) + (lv_6536 * 40))) & i32i(255))));;
                    k_23_9484 = (if (k_22_9483 > 0.6) { 0.92 } else { (if (k_22_9483 > 0.42) { 0.6 } else { 0.24 }) });;
                    if (t_6535 == 1) {
                        k_23_9484 = (k_23_9484 * 0.7);;
                    }
                    if (FF_6504.get(p_6499) > (fl_6552 - 0.16)) {
                        k_23_9484 = (k_23_9484 * 0.55);;
                    }
                    q_14_9461 = c_6495.fw_.get();;
                    r_6525 = (r_6525 + ((m::min(255.0, ((q_14_9461.get(0) * l0_6531) * n0_6522)) - r_6525) * k_23_9484));;
                    g_6526 = (g_6526 + ((m::min(255.0, ((q_14_9461.get(1) * l1_6532) * n1_6523)) - g_6526) * k_23_9484));;
                    b_6527 = (b_6527 + ((m::min(255.0, ((q_14_9461.get(2) * l2_6533) * n2_6524)) - b_6527) * k_23_9484));;
                }
                if (c_6495.d[21].get() > 0.01) {
                    em_3_9505 = self.g_GLOW_6188.get(O_6506.geti(p_6499));;
                    k_24_9485 = (c_6495.d[21].get() * (if (t_6535 == 1) { 0.34 } else { 0.12 }));;
                    r_6525 = (r_6525 + (em_3_9505.get(0) * k_24_9485));;
                    g_6526 = (g_6526 + (em_3_9505.get(1) * k_24_9485));;
                    b_6527 = (b_6527 + (em_3_9505.get(2) * k_24_9485));;
                }
            }
            F_6500.set(i_6498, (if (r_6525 > 255.0) { 255.0 } else { r_6525 }));;
            F_6500.set((i_6498 + 1), (if (g_6526 > 255.0) { 255.0 } else { g_6526 }));;
            F_6500.set((i_6498 + 2), (if (b_6527 > 255.0) { 255.0 } else { b_6527 }));;
            x_6497 = x_6497 + 1;
        }
    }

    fn f_groundPx_933(&self, S_6491: &R<S8>, c_6492: &R<S13>) {
        let mut y_6493: i64 = 0;
        y_6493 = (27 + 1);
        'l1: while (y_6493 < 64) {
            self.f_groundRow_934(&S_6491, &c_6492, y_6493);
            y_6493 = y_6493 + 1;
        }
    }

    fn f_px_20_2(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = i64f(m::floor(x_367));;
        y_2_7026 = i64f(m::floor(y_368));;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_farIsles_975(&self, S_6940: &R<S8>, c1_6941: &Arr<f64>, c2_6942: &Arr<f64>, c3_6943: &Arr<f64>) {
        let mut i_6944: i64 = 0;
        let mut j_6945: i64 = 0;
        let mut q_6946: [f64; 4] = <[f64; 4]>::u();
        let mut L_6947: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        L_6947 = S_6940.isl_.get();
        i_6944 = 0;;
        'l1: while (i_6944 < L_6947.len()) {
            q_6946 = L_6947.get(i_6944);;
            j_6945 = 0;;
            'l2: while ((j_6945 as f64) < q_6946[2]) {
                self.f_px_20_2(q_6946[0], (q_6946[1] - (j_6945 as f64)), &(if (((j_6945 as f64) == (q_6946[2] - 1.0)) && (q_6946[2] > 1.0)) { c3_6943.clone() } else { (if tr(q_6946[3]) { c2_6942.clone() } else { c1_6941.clone() }) }), 1);
                j_6945 = j_6945 + 1;
            }
            i_6944 = i_6944 + 1;
        }
    }

    fn f_rings_946(&self, S_6678: &R<S8>, dt_6679: f64, c_6680: &Arr<f64>, k_6681: f64) {
        let mut i_6682: i64 = 0;
        let mut n_6683: i64 = 0;
        let mut q_6684: Arr<f64> = <Arr<f64>>::u();
        let mut p_6685: f64 = f64::NAN;
        let mut x_6686: i64 = 0;
        let mut y_6687: i64 = 0;
        let mut rx_6688: f64 = f64::NAN;
        let mut ry_6689: f64 = f64::NAN;
        let mut a_6690: f64 = f64::NAN;
        let mut d_6691: f64 = f64::NAN;
        let mut dy_6692: f64 = f64::NAN;
        let mut j_6693: i64 = 0;
        let mut F_6694: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9567: f64 = f64::NAN;
        let mut d_3_9568: f64 = f64::NAN;
        n_6683 = 0;
        F_6694 = self.g_fb_5.clone();
        i_6682 = 0;;
        'l1: while (i_6682 < S_6678.rg_.r().len()) {
            'c1: {
                q_6684 = S_6678.rg_.r().get(i_6682);;
                {  let t0 = q_6684.get(2); let t1 = (t0 + dt_6679); q_6684.set(2, t1);  };
                if (q_6684.get(2) >= q_6684.get(3)) {
                    break 'c1;
                }
                S_6678.rg_.r().set({ let o_ = n_6683; n_6683 = o_ + 1; o_ }, q_6684.clone());;
                p_6685 = (q_6684.get(2) / q_6684.get(3));;
                rx_6688 = (1.0 + (q_6684.get(4) * m::sqrt(p_6685)));;
                ry_6689 = m::max(0.7, (rx_6688 * 0.3));;
                a_6690 = ((((1.0 - p_6685) * k_6681) * 0.75) * m::min(1.0, (p_6685 * 8.0)));;
                if (a_6690 < 0.03) {
                    break 'c1;
                }
                y_6687 = 29.max(i64f(m::floor(((q_6684.get(1) - ry_6689) - 1.0))));;
                'l2: while (((y_6687 as f64) <= ((q_6684.get(1) + ry_6689) + 1.0)) && (y_6687 < 64)) {
                    dy_6692 = (((y_6687 as f64) - q_6684.get(1)) / ry_6689);;
                    x_6686 = 0.max(i64f(m::floor(((q_6684.get(0) - rx_6688) - 1.0))));;
                    'l3: while (((x_6686 as f64) <= ((q_6684.get(0) + rx_6688) + 1.0)) && (x_6686 < 128)) {
                        'c3: {
                            j_6693 = ((y_6687 * 128) + x_6686);;
                            if (S_6678.T_.r().geti(j_6693) != 0) {
                                break 'c3;
                            }
                            d_6691 = (((x_6686 as f64) - q_6684.get(0)) / rx_6688);;
                            d_2_9567 = (m::sqrt(((d_6691 * d_6691) + (dy_6692 * dy_6692))) - 1.0);;
                            d_3_9568 = (1.0 - ((m::abs(d_2_9567) * ry_6689) * 1.25));;
                            if (d_3_9568 <= 0.0) {
                                break 'c3;
                            }
                            d_3_9568 = (d_3_9568 * a_6690);;
                            j_6693 = (j_6693 * 3);;
                            { let t2 = j_6693; let t3 = F_6694.geti(t2); let t4 = ((t3 as f64) + ((c_6680.get(0) - (F_6694.geti(j_6693) as f64)) * d_3_9568)); F_6694.set(t2, t4);  };
                            { let t5 = (j_6693 + 1); let t6 = F_6694.geti(t5); let t7 = ((t6 as f64) + ((c_6680.get(1) - (F_6694.geti((j_6693 + 1)) as f64)) * d_3_9568)); F_6694.set(t5, t7);  };
                            { let t8 = (j_6693 + 2); let t9 = F_6694.geti(t8); let t10 = ((t9 as f64) + ((c_6680.get(2) - (F_6694.geti((j_6693 + 2)) as f64)) * d_3_9568)); F_6694.set(t8, t10);  };
                        }
                        x_6686 = x_6686 + 1;
                    }
                    y_6687 = y_6687 + 1;
                }
            }
            i_6682 = i_6682 + 1;
        }
        S_6678.rg_.r().set_len((n_6683 as f64));
    }

    fn f_px_20_3(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = x_367;;
        y_2_7026 = y_368;;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_floaters_958(&self, S_6786: &R<S8>, v_6787: f64, c_6788: &R<S13>) {
        let mut i_6789: i64 = 0;
        let mut x_6790: i64 = 0;
        let mut y_6791: i64 = 0;
        i_6789 = 0;;
        'l1: while (i_6789 < 40) {
            'c1: {
                if (((i_6789 as f64) / 40.0) > v_6787) {
                    return;
                }
                x_6790 = i64f(m::round(((self.f_hsh_84_1(((i_6789 as f64) * 4.7)) * 126.0) + (0.8 * m::sin(((S_6786.d[3].get() * 0.8) + (i_6789 as f64)))))));;
                y_6791 = i64f(m::round((38.0 + (self.f_hsh_84_1(((i_6789 as f64) * 8.3)) * 24.0))));;
                if ((((x_6790 < 1) || (x_6790 > 126)) || (S_6786.T_.r().geti(((y_6791 * 128) + x_6790)) != 0)) || (((x_6790 < 52) && (y_6791 > 53)) && ((i_6789 % 3) != 0))) {
                    break 'c1;
                }
                self.f_px_20_3(x_6790, y_6791, &c_6788.wh_.get(), 1);
                self.f_px_20_3((x_6790 + 1), y_6791, &c_6788.hs_.get(), 1);
                if (y_6791 > 46) {
                    self.f_px_20_1(x_6790, (y_6791 + 1), &c_6788.hs_.get(), 0.8);
                }
            }
            i_6789 = i_6789 + 1;
        }
    }

    fn f_mistPx_941(&self, T_6629: &Ta<f32>, col_6630: &Arr<f64>, al_6631: &Ta<f32>, y0_6632: i64, y1_6633: i64, off_6634: i64) {
        let mut x_6635: i64 = 0;
        let mut y_6636: i64 = 0;
        let mut i_6637: i64 = 0;
        let mut a_6638: f64 = f64::NAN;
        let mut n_6639: f64 = f64::NAN;
        let mut F_6640: Ta<u8> = <Ta<u8>>::u();
        let mut c0_6641: f64 = f64::NAN;
        let mut c1_6642: f64 = f64::NAN;
        let mut c2_6643: f64 = f64::NAN;
        F_6640 = self.g_fb_5.clone();
        c0_6641 = col_6630.get(0);
        c1_6642 = col_6630.get(1);
        c2_6643 = col_6630.get(2);
        y_6636 = y0_6632;;
        'l1: while (y_6636 < y1_6633) {
            'c1: {
                if (al_6631.get(y_6636) < 0.01) {
                    break 'c1;
                }
                x_6635 = 0;;
                'l2: while (x_6635 < 128) {
                    n_6639 = T_6629.get((i32i(i32i((i32i((y_6636 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6635 + off_6634) + y_6636)) & i32i(255))));;
                    a_6638 = (al_6631.get(y_6636) * (if (n_6639 > 0.6) { 1.15 } else { (if (n_6639 > 0.4) { 0.9 } else { 0.62 }) }));;
                    if (a_6638 > 1.0) {
                        a_6638 = 1.0;;
                    }
                    i_6637 = (((y_6636 * 128) + x_6635) * 3);;
                    { let t0 = i_6637; let t1 = F_6640.geti(t0); let t2 = ((t1 as f64) + ((c0_6641 - (F_6640.geti(i_6637) as f64)) * a_6638)); F_6640.set(t0, t2);  };
                    { let t3 = (i_6637 + 1); let t4 = F_6640.geti(t3); let t5 = ((t4 as f64) + ((c1_6642 - (F_6640.geti((i_6637 + 1)) as f64)) * a_6638)); F_6640.set(t3, t5);  };
                    { let t6 = (i_6637 + 2); let t7 = F_6640.geti(t6); let t8 = ((t7 as f64) + ((c2_6643 - (F_6640.geti((i_6637 + 2)) as f64)) * a_6638)); F_6640.set(t6, t8);  };
                    x_6635 = x_6635 + 1;
                }
            }
            y_6636 = y_6636 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_pxs_927_2(&self, x_6412: i64, y_6413: f64, c_6414: &Arr<f64>, a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = x_6412;;
        y_2_9411 = i64f(m::floor(y_6413));;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414.get(0) * m_6416);
        g_6420 = (c_6414.get(1) * m_6416);
        b_6421 = (c_6414.get(2) * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_sailPx_937(&self, S_6560: &R<S8>, n_6561: i64, c_6562: &R<S13>) {
        let mut L_6563: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut Q_6564: R<S24> = <R<S24>>::u();
        let mut i_6565: i64 = 0;
        let mut q_6566: Arr<f64> = <Arr<f64>>::u();
        let mut m_6567: f64 = f64::NAN;
        let mut u_6568: f64 = f64::NAN;
        let mut A_6569: [f64; 3] = <[f64; 3]>::u();
        let mut fa_6570: f64 = f64::NAN;
        let mut fb2_6571: f64 = f64::NAN;
        let mut r_6572: f64 = f64::NAN;
        let mut g_6573: f64 = f64::NAN;
        let mut b_6574: f64 = f64::NAN;
        let mut k_6575: f64 = f64::NAN;
        let mut F_6576: Ta<u8> = <Ta<u8>>::u();
        let mut p_6577: f64 = f64::NAN;
        let mut da_6578: f64 = f64::NAN;
        let mut db_6579: f64 = f64::NAN;
        let mut hz_6580: f64 = f64::NAN;
        let mut sn_6581: f64 = f64::NAN;
        let mut wt_6582: f64 = f64::NAN;
        let mut sc_6583: f64 = f64::NAN;
        let mut t_6584: f64 = f64::NAN;
        let mut i_2_9506: i64 = 0;
        let mut fa_2_9511: f64 = f64::NAN;
        let mut fb2_2_9513: f64 = f64::NAN;
        let mut k_3_9520: f64 = f64::NAN;
        let mut k_4_9521: f64 = f64::NAN;
        let mut k_5_9522: i64 = 0;
        L_6563 = S_6560.sl_.r().get(n_6561);
        Q_6564 = self.g_SAIL_6149.get(n_6561);
        F_6576 = self.g_fb_5.clone();
        da_6578 = self.f_clamp_2_0(((c_6562.d[9].get() - Q_6564.x_.get()) / 14.0), (-1), 1);
        db_6579 = self.f_clamp_2_0(((c_6562.d[10].get() - Q_6564.x_.get()) / 14.0), (-1), 1);
        hz_6580 = self.f_clamp_2_2(((Q_6564.z_.get() * (0.7 + (0.5 * c_6562.d[0].get()))) + (c_6562.d[0].get() * (if (n_6561 == 3) { 0.32 } else { (if (n_6561 == 4) { 0.16 } else { 0.42 }) }))), 0, 0.93);
        sn_6581 = c_6562.d[1].get();
        wt_6582 = c_6562.d[13].get();
        sc_6583 = (if (n_6561 == 3) { S_6560.d[13].get() } else { 0.0 });
        i_6565 = 0;;
        'l1: while (i_6565 < L_6563.len()) {
            q_6566 = L_6563.get(i_6565);;
            m_6567 = q_6566.get(3);;
            u_6568 = q_6566.get(5);;
            A_6569 = self.g_STO_6152.getf(q_6566.get(4));;
            fa_6570 = (0.44 + ((0.85 * m_6567) * da_6578));;
            if (m::abs(m_6567) > 0.72) {
                fa_6570 = (fa_6570 + (0.3 * (1.0 - m::abs(da_6578))));;
            }
            fa_2_9511 = (if (fa_6570 < 0.04) { 0.04 } else { (if (fa_6570 > 1.1) { 1.1 } else { fa_6570 }) });;
            fb2_6571 = (0.4 + ((1.0 * m_6567) * db_6579));;
            fb2_2_9513 = (if (fb2_6571 < 0.0) { 0.0 } else { (if (fb2_6571 > 1.3) { 1.3 } else { fb2_6571 }) });;
            fa_2_9511 = (fa_2_9511 * (c_6562.d[3].get() * 0.95));;
            fb2_2_9513 = (fb2_2_9513 * (c_6562.d[4].get() * 0.95));;
            t_6584 = (0.98 * q_6566.get(7));;
            fa_2_9511 = (fa_2_9511 * (if (q_6566.get(7) > 0.9) { 1.0 } else { 0.7 }));;
            r_6572 = A_6569[0];;
            g_6573 = A_6569[1];;
            b_6574 = A_6569[2];;
            if ((((sc_6583 > 0.02) && (u_6568 > 0.5)) && (u_6568 < 0.72)) && (m_6567 > 0.35)) {
                r_6572 = (r_6572 + (((255.0 - r_6572) * 0.7) * sc_6583));;
                g_6573 = (g_6573 + (((244.0 - g_6573) * 0.7) * sc_6583));;
                b_6574 = (b_6574 + (((220.0 - b_6574) * 0.7) * sc_6583));;
            }
            if (wt_6582 > 0.02) {
                k_6575 = (1.0 - (0.2 * wt_6582));;
                r_6572 = (r_6572 * k_6575);;
                g_6573 = (g_6573 * k_6575);;
                b_6574 = (b_6574 * (k_6575 + (0.1 * wt_6582)));;
                if ((S_6560.ht_.r().get((i32f(((q_6566.get(0) * 7.0) + ((n_6561 * 40) as f64))) & i32i(1023))) > (1.0 - (0.34 * wt_6582))) && ((i32f(((q_6566.get(1) - (S_6560.d[9].get() * 0.4)) + (S_6560.ht_.r().getf(q_6566.get(0)) * 40.0))) & i32i(7)) < 3)) {
                    r_6572 = (r_6572 + ((c_6562.fw_.r().get(0) - r_6572) * 0.5));;
                    g_6573 = (g_6573 + ((c_6562.fw_.r().get(1) - g_6573) * 0.5));;
                    b_6574 = (b_6574 + ((c_6562.fw_.r().get(2) - b_6574) * 0.5));;
                }
            }
            r_6572 = (r_6572 * ((((t_6584 * c_6562.am_.r().get(0)) + (c_6562.WA_.r().get(0) * fa_2_9511)) + (c_6562.CB_.r().get(0) * fb2_2_9513)) + ((c_6562.rw_.r().get(0) * m::max(0.0, (m_6567 * da_6578))) * 1.2)));;
            g_6573 = (g_6573 * ((((t_6584 * c_6562.am_.r().get(1)) + (c_6562.WA_.r().get(1) * fa_2_9511)) + (c_6562.CB_.r().get(1) * fb2_2_9513)) + ((c_6562.rw_.r().get(1) * m::max(0.0, (m_6567 * da_6578))) * 1.2)));;
            b_6574 = (b_6574 * ((((t_6584 * c_6562.am_.r().get(2)) + (c_6562.WA_.r().get(2) * fa_2_9511)) + (c_6562.CB_.r().get(2) * fb2_2_9513)) + ((c_6562.rw_.r().get(2) * m::max(0.0, (m_6567 * da_6578))) * 1.2)));;
            if (((sn_6581 > 0.02) && (q_6566.get(6) < (sn_6581 * (3.2 - (1.2 * S_6560.ht_.r().get((i32f(((q_6566.get(0) * 3.0) + (n_6561 as f64))) & i32i(1023)))))))) || (((c_6562.d[14].get() > 0.3) && (q_6566.get(6) < 1.0)) && (S_6560.ht_.r().get((i32f((q_6566.get(0) * 9.0)) & i32i(1023))) < (c_6562.d[14].get() * 0.6)))) {
                r_6572 = c_6562.sn_.r().get(0);;
                g_6573 = c_6562.sn_.r().get(1);;
                b_6574 = c_6562.sn_.r().get(2);;
            }
            if (c_6562.d[11].get() > 0.02) {
                k_3_9520 = ((c_6562.d[11].get() * m::max(0.0, (((-((if (c_6562.d[12].get() < Q_6564.x_.get()) { m_6567 } else { (-m_6567) }))) * 0.7) + 0.1))) * 0.7);;
                r_6572 = (r_6572 + ((255.0 - r_6572) * k_3_9520));;
                g_6573 = (g_6573 + ((250.0 - g_6573) * k_3_9520));;
                b_6574 = (b_6574 + ((255.0 - b_6574) * k_3_9520));;
            }
            r_6572 = (r_6572 + ((c_6562.hz_.r().get(0) - r_6572) * hz_6580));;
            g_6573 = (g_6573 + ((c_6562.hz_.r().get(1) - g_6573) * hz_6580));;
            b_6574 = (b_6574 + ((c_6562.hz_.r().get(2) - b_6574) * hz_6580));;
            k_4_9521 = q_6566.get(2);;
            p_6577 = (((q_6566.get(1) * 128.0) + q_6566.get(0)) * 3.0);;
            { let t0 = p_6577; let t1 = F_6576.getif(t0); let t2 = ((t1 as f64) + (((if (r_6572 > 255.0) { 255.0 } else { r_6572 }) - (F_6576.getif(p_6577) as f64)) * k_4_9521)); F_6576.setf(t0, t2);  };
            { let t3 = (p_6577 + 1.0); let t4 = F_6576.getif(t3); let t5 = ((t4 as f64) + (((if (g_6573 > 255.0) { 255.0 } else { g_6573 }) - (F_6576.getif((p_6577 + 1.0)) as f64)) * k_4_9521)); F_6576.setf(t3, t5);  };
            { let t6 = (p_6577 + 2.0); let t7 = F_6576.getif(t6); let t8 = ((t7 as f64) + (((if (b_6574 > 255.0) { 255.0 } else { b_6574 }) - (F_6576.getif((p_6577 + 2.0)) as f64)) * k_4_9521)); F_6576.setf(t6, t8);  };
            i_6565 = i_6565 + 1;
        }
        k_5_9522 = (if (Q_6564.h_.get() > 15.0) { 1 } else { 0 });;
        i_2_9506 = (i64f(m::floor((Q_6564.x_.get() + Q_6564.p_.r().at(0)[1]))) - k_5_9522);;
        'l2: while ((i_2_9506 as f64) <= ((Q_6564.x_.get() + Q_6564.p_.r().at(0)[2]) + (k_5_9522 as f64))) {
            self.f_pxs_927_2(i_2_9506, ((Q_6564.y_.get() + 1.0) + ((if ((m::abs(((i_2_9506 as f64) - Q_6564.x_.get())) < 5.0) && (k_5_9522 != 0)) { 1 } else { 0 }) as f64)), &c_6562.fw_.get(), ((0.45 * (1.0 - hz_6580)) + (0.1 * m::sin(((S_6560.d[3].get() * 1.3) + (i_2_9506 as f64))))), 1.0);
            i_2_9506 = i_2_9506 + 1;
        }
    }

    fn f_px_20_4(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = i64f(m::floor(x_367));;
        y_2_7026 = y_368;;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_stalkDraw_928(&self, S_6422: &R<S8>, n_6423: i64, c_6424: &R<S13>) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut q_6425: R<S15> = <R<S15>>::u();
        let mut y_6426: i64 = 0;
        let mut u_6427: f64 = f64::NAN;
        let mut w_6429: f64 = f64::NAN;
        let mut A_6430: [f64; 3] = <[f64; 3]>::u();
        let mut hz_6431: f64 = f64::NAN;
        let mut i_6432: i64 = 0;
        let mut r_6433: f64 = f64::NAN;
        let mut k_6434: f64 = f64::NAN;
        let mut r_2_9415: Arr<f64> = <Arr<f64>>::u();
        q_6425 = self.g_PLANT_6150.get(n_6423);
        w_6429 = (if (n_6423 == 4) { 1.5 } else { (if (n_6423 == 3) { 1.1 } else { 0.6 }) });
        A_6430 = self.g_LCOL_6151.atf(q_6425.c_.get()).get(1);
        hz_6431 = (if (n_6423 < 3) { 0.35 } else { (0.1 * c_6424.d[0].get()) });
        y_6426 = i64f(m::floor(q_6425.y_.get()));;
        'l1: while ((y_6426 as f64) > ((q_6425.y_.get() - q_6425.h_.get()) - 1.0)) {
            u_6427 = self.f_clamp_2_0(((q_6425.y_.get() - (y_6426 as f64)) / q_6425.h_.get()), 0, 1);;
            self.f_stem_924(&S_6422, n_6423, u_6427);
            i_6432 = (-1);;
            'l2: while (i_6432 < 2) {
                'c2: {
                    k_6434 = m::min(1.0, (((w_6429 * (1.25 - (0.5 * u_6427))) + 0.5) - (i_6432.abs() as f64)));;
                    if (k_6434 <= 0.0) {
                        break 'c2;
                    }
                    r_6433 = (if (((i_6432 as f64) * S_6422.da_.r().get(n_6423)) > 0.0) { 1.15 } else { (if (i_6432 != 0) { 0.72 } else { 0.92 }) });;
                    r_2_9415 = Arr::<f64>::of(vec![((A_6430[0] * (c_6424.am_.r().get(0) + ((c_6424.WA_.r().get(0) * c_6424.d[3].get()) * 0.7))) * r_6433), ((A_6430[1] * (c_6424.am_.r().get(1) + ((c_6424.WA_.r().get(1) * c_6424.d[3].get()) * 0.7))) * r_6433), ((A_6430[2] * (c_6424.am_.r().get(2) + (c_6424.CB_.r().get(2) * c_6424.d[4].get()))) * r_6433)]);;
                    if (hz_6431 > 0.02) {
                        r_2_9415 = self.f_mix_4(&r_2_9415, &c_6424.hz_.get(), hz_6431);;
                    }
                    self.f_px_20_4((l_g_SP2_6173.get(0) + (i_6432 as f64)), y_6426, &r_2_9415, k_6434);
                }
                i_6432 = i_6432 + 1;
            }
            y_6426 = y_6426 - 1;
        }
    }

    fn f_pxs_927_3(&self, x_6412: i64, y_6413: i64, c_6414: [f64; 3], a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = x_6412;;
        y_2_9411 = y_6413;;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414[0] * m_6416);
        g_6420 = (c_6414[1] * m_6416);
        b_6421 = (c_6414[2] * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_seedHead_929(&self, S_6435: &R<S8>, n_6436: i64, c_6437: &R<S13>) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut x_6438: i64 = 0;
        let mut y_6439: i64 = 0;
        let mut i_6440: i64 = 0;
        let mut j_6441: i64 = 0;
        let mut v_6442: f64 = f64::NAN;
        let mut g_6443: f64 = f64::NAN;
        let mut r_6444: i64 = 0;
        self.f_stem_924(&S_6435, n_6436, 1.0);
        x_6438 = i64f(m::round(l_g_SP2_6173.get(0)));;
        y_6439 = i64f(m::round(l_g_SP2_6173.get(1)));;
        v_6442 = S_6435.sd_.r().get((n_6436 - 3));;
        r_6444 = i64f(m::round((1.0 + (2.2 * v_6442))));;
        g_6443 = (((0.55 + (0.5 * c_6437.d[2].get())) + (0.4 * c_6437.d[3].get())) + (0.2 * c_6437.am_.r().get(1)));;
        j_6441 = 0;;
        'l1: while (j_6441 < (r_6444 + 2)) {
            i_6440 = (-1);;
            'l2: while (i_6440 < 2) {
                if ((i_6440.abs() < 1) || ((j_6441 > 0) && (j_6441 < (r_6444 + 1)))) {
                    self.f_pxs_927_3((x_6438 + i_6440), ((y_6439 - j_6441) + 1), (if (((i_6440 as f64) + (S_6435.da_.r().get(n_6436) * 0.5)) > 0.4) { self.g_SEEDL_6181 } else { self.g_SEED_6180 }), (if (v_6442 > 0.05) { 1.0 } else { 0.7 }), g_6443);
                }
                i_6440 = i_6440 + 1;
            }
            j_6441 = j_6441 + 1;
        }
    }

    fn f_plant_971(&self, S_6911: &R<S8>, n_6912: i64, G_6913: &R<S13>) {
        self.f_stalkDraw_928(&S_6911, n_6912, &G_6913);
        if ((n_6912 > 2) && (S_6911.op_.r().get(n_6912) > 0.3)) {
            self.f_seedHead_929(&S_6911, n_6912, &G_6913);
        }
        self.f_plantLeaves_925(&S_6911, n_6912, 0, &G_6913, 0.0, 0.0, &<Ta<f32>>::u(), 1.0);
    }

    fn f_pxs_927_4(&self, x_6412: f64, y_6413: f64, c_6414: &Arr<f64>, a_6415: i64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = i64f(m::floor(x_6412));;
        y_2_9411 = i64f(m::floor(y_6413));;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0)) {
            return;
        }
        if (a_6415 > 1) {
            a_6415 = 1;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414.get(0) * m_6416);
        g_6420 = (c_6414.get(1) * m_6416);
        b_6421 = (c_6414.get(2) * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * (a_6415 as f64))); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * (a_6415 as f64))); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * (a_6415 as f64))); F_6418.set(t6, t8);  };
    }

    fn f_ring_945_0(&self, S_6673: &R<S8>, x_6674: i64, y_6675: i64, life_6676: i64, r_6677: i64) {
        if (S_6673.rg_.r().len() < 30) {
            let _ = S_6673.rg_.r().push(Arr::<f64>::of(vec![(x_6674 as f64), (y_6675 as f64), 1e-9, (life_6676 as f64), (r_6677 as f64)]));
        }
    }

    fn f_plume_947(&self, S_6695: &R<S8>, x_6696: f64, y_6697: f64, r_6698: f64, p_6699: f64, c_6700: &Arr<f64>) {
        let mut i_6701: i64 = 0;
        let mut q_6702: [f64; 3] = <[f64; 3]>::u();
        let mut h_6703: f64 = f64::NAN;
        let mut a_6704: f64 = f64::NAN;
        let mut P_6705: Ta<f64> = <Ta<f64>>::u();
        let mut d_6706: f64 = f64::NAN;
        P_6705 = self.g_TX_6171.clone();
        if ((p_6699 <= 0.0) || (p_6699 >= 1.0)) {
            return;
        }
        i_6701 = 0;;
        'l1: while (i_6701 < 6) {
            q_6702 = self.g_PLM_6201.get(i_6701);;
            h_6703 = (((r_6698 * q_6702[1]) * m::min(1.0, (3.2 * p_6699))) * (1.0 - ((p_6699 * p_6699) * p_6699)));;
            d_6706 = (((p_6699 * p_6699) * r_6698) * 0.5);;
            a_6704 = (if (p_6699 > 0.5) { (1.7 * (1.0 - p_6699)) } else { 0.85 });;
            P_6705.set(0, ((x_6696 + ((q_6702[0] * r_6698) * 0.3)) - (r_6698 * 0.17)));;
            P_6705.set(1, (y_6697 + 0.5));;
            P_6705.set(2, ((x_6696 + ((q_6702[0] * r_6698) * 0.3)) + (r_6698 * 0.17)));;
            P_6705.set(3, (y_6697 + 0.5));;
            P_6705.set(4, ((x_6696 + ((q_6702[0] * r_6698) * (0.42 + (0.5 * p_6699)))) + (r_6698 * 0.05)));;
            P_6705.set(5, ((y_6697 - (h_6703 * 0.62)) + d_6706));;
            P_6705.set(6, ((x_6696 + ((q_6702[0] * r_6698) * (0.55 + (0.75 * p_6699)))) + (q_6702[2] * 3.0)));;
            P_6705.set(7, ((y_6697 - h_6703) + d_6706));;
            P_6705.set(8, ((x_6696 + ((q_6702[0] * r_6698) * (0.36 + (0.5 * p_6699)))) - (r_6698 * 0.07)));;
            P_6705.set(9, ((y_6697 - (h_6703 * 0.5)) + d_6706));;
            self.f_fill_919(&P_6705, 5, &<Ta<f32>>::u(), c_6700.get(0), c_6700.get(1), c_6700.get(2), a_6704, 0);
            i_6701 = i_6701 + 1;
        }
    }

    fn f_slab_956(&self, S_6774: &R<S8>, dt_6775: f64, c_6776: &R<S13>, sn_6777: f64) {
        let mut q_6778: Arr<f64> = <Arr<f64>>::u();
        let mut x_6779: f64 = f64::NAN;
        let mut y_6780: f64 = f64::NAN;
        let mut i_6781: i64 = 0;
        let mut j_6782: i64 = 0;
        let mut k_6783: f64 = f64::NAN;
        let mut A_6784: Arr<f64> = <Arr<f64>>::u();
        q_6778 = S_6774.sb_.get();
        if (q_6778.get(0) < 0.0) {
            return;
        }
        {  let t0 = q_6778.get(0); let t1 = (t0 + dt_6775); q_6778.set(0, t1);  };
        k_6783 = q_6778.get(0);;
        if (k_6783 < 0.7) {
            x_6779 = (86.0 + ((0.4 * m::sin((k_6783 * 22.0))) * k_6783));;
            y_6780 = 28.0;;
        } else {
            k_6783 = (k_6783 - 0.7);;
            x_6779 = (86.0 + (5.0 * k_6783));;
            y_6780 = (28.0 + ((30.0 * k_6783) * k_6783));;
        }
        if (y_6780 < 45.0) {
            A_6784 = (if (sn_6777 > 0.4) { c_6776.sn_.get() } else { Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut i_6785: f64 = b0_;         return (vgf(&self.g_STO_6152.at(2), i_6785) * ((c_6776.am_.r().getf(i_6785) + ((0.62 * c_6776.WA_.r().getf(i_6785)) * c_6776.d[3].get())) + ((0.5 * c_6776.CB_.r().getf(i_6785)) * c_6776.d[4].get())));
 }) });;
            if (q_6778.get(0) > 0.72) {
                S_6774.d[13].set(1.0);;
            }
            j_6782 = 0;;
            'l1: while (j_6782 < 3) {
                i_6781 = 0;;
                'l2: while (i_6781 < (4 - (if (j_6782 == 0) { 1 } else { 0 }))) {
                    self.f_pxs_927_4((x_6779 + (i_6781 as f64)), (y_6780 + (j_6782 as f64)), &A_6784, 1, (if (i_6781 < 2) { 1.0 } else { 0.82 }));
                    i_6781 = i_6781 + 1;
                }
                j_6782 = j_6782 + 1;
            }
            q_6778.set(1, 0.0);;
            return;
        }
        if !tr(q_6778.get(1)) {
            q_6778.set(1, 1e-9);;
            self.f_ring_945_0(&S_6774, 91, 46, 3, 15);
            self.f_ring_945_0(&S_6774, 91, 46, 2, 9);
            self.f_ring_945_0(&S_6774, 91, 46, 4, 20);
        }
        {  let t2 = q_6778.get(1); let t3 = (t2 + dt_6775); q_6778.set(1, t3);  };
        self.f_plume_947(&S_6774, 91.0, 46.0, 8.0, (q_6778.get(1) / 1.1), &c_6776.fw_.get());
        if (q_6778.get(1) > 1.1) {
            q_6778.set(0, -1.0);;
        }
    }

    fn f_pxs_927_5(&self, x_6412: i64, y_6413: i64, c_6414: &Arr<f64>, a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = x_6412;;
        y_2_9411 = y_6413;;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414.get(0) * m_6416);
        g_6420 = (c_6414.get(1) * m_6416);
        b_6421 = (c_6414.get(2) * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_icicles_955(&self, S_6763: &R<S8>, ice_6764: f64, c_6765: &R<S13>) {
        let mut i_6766: i64 = 0;
        let mut q_6767: i64 = 0;
        let mut y_6768: i64 = 0;
        let mut L_6769: f64 = f64::NAN;
        let mut n_6770: i64 = 0;
        let mut Q_6771: R<S24> = <R<S24>>::u();
        let mut u_6772: f64 = f64::NAN;
        let mut x_6773: i64 = 0;
        n_6770 = 2;;
        'l1: while (n_6770 < 5) {
            Q_6771 = self.g_SAIL_6149.get(n_6770);;
            i_6766 = 0;;
            'l2: while (i_6766 < 7) {
                'c2: {
                    u_6772 = (0.62 + ((i_6766 as f64) * 0.055));;
                    x_6773 = i64f(m::round(((Q_6771.x_.get() + self.f_prof_908(&Q_6771.p_.get(), u_6772, 1)) + 0.4)));;
                    if (x_6773 < 0) {
                        break 'c2;
                    }
                    y_6768 = i64f(m::round((Q_6771.y_.get() - (u_6772 * Q_6771.h_.get()))));;
                    L_6769 = (ice_6764 * (1.5 + (5.0 * S_6763.ht_.r().get(((i_6766 * 9) + (n_6770 * 50))))));;
                    q_6767 = 0;;
                    'l3: while ((q_6767 as f64) < L_6769) {
                        self.f_pxs_927_5(x_6773, (y_6768 + q_6767), &(if ((q_6767 as f64) < (L_6769 - 1.0)) { c_6765.icc_.get() } else { c_6765.i1_.get() }), 0.95, 1.0);
                        q_6767 = q_6767 + 1;
                    }
                }
                i_6766 = i_6766 + 1;
            }
            n_6770 = n_6770 + 1;
        }
    }

    fn f_pxs_927_6(&self, x_6412: f64, y_6413: i64, c_6414: &Arr<f64>, a_6415: f64, m_6416: f64) {
        let mut a_6415 = a_6415;
        let mut m_6416 = m_6416;
        let mut i_6417: i64 = 0;
        let mut F_6418: Ta<u8> = <Ta<u8>>::u();
        let mut r_6419: f64 = f64::NAN;
        let mut g_6420: f64 = f64::NAN;
        let mut b_6421: f64 = f64::NAN;
        let mut x_2_9410: i64 = 0;
        let mut y_2_9411: i64 = 0;
        x_2_9410 = i64f(m::floor(x_6412));;
        y_2_9411 = y_6413;;
        if (((((x_2_9410 < 0) || (x_2_9410 >= 128)) || (y_2_9411 < 0)) || (y_2_9411 >= 64)) || (a_6415 <= 0.0)) {
            return;
        }
        if (a_6415 > 1.0) {
            a_6415 = 1.0;;
        }
        if (m_6416 > 1.2) {
            m_6416 = 1.2;;
        }
        i_6417 = (((y_2_9411 * 128) + x_2_9410) * 3);
        F_6418 = self.g_fb_5.clone();
        r_6419 = (c_6414.get(0) * m_6416);
        g_6420 = (c_6414.get(1) * m_6416);
        b_6421 = (c_6414.get(2) * m_6416);
        { let t0 = i_6417; let t1 = F_6418.geti(t0); let t2 = ((t1 as f64) + (((if (r_6419 > 255.0) { 255.0 } else { r_6419 }) - (F_6418.geti(i_6417) as f64)) * a_6415)); F_6418.set(t0, t2);  };
        { let t3 = (i_6417 + 1); let t4 = F_6418.geti(t3); let t5 = ((t4 as f64) + (((if (g_6420 > 255.0) { 255.0 } else { g_6420 }) - (F_6418.geti((i_6417 + 1)) as f64)) * a_6415)); F_6418.set(t3, t5);  };
        { let t6 = (i_6417 + 2); let t7 = F_6418.geti(t6); let t8 = ((t7 as f64) + (((if (b_6421 > 255.0) { 255.0 } else { b_6421 }) - (F_6418.geti((i_6417 + 2)) as f64)) * a_6415)); F_6418.set(t6, t8);  };
    }

    fn f_stream_952_0(&self, S_6740: &R<S8>, x_6741: f64, y0_6742: f64, y1_6743: f64, a_6744: f64, c_6745: &Arr<f64>, wide_6746: f64) {
        let mut y_6747: i64 = 0;
        let mut k_6748: f64 = f64::NAN;
        let mut n_6749: i64 = 0;
        n_6749 = 0;
        y_6747 = i64f(m::round(y0_6742));;
        'l1: while ((y_6747 as f64) < y1_6743) {
            'c1: {
                k_6748 = S_6740.ht_.r().get((i32i((((i32i((i32f(((y_6747 as f64) - (S_6740.d[9].get() * 0.9))) | i32i(0))) >> (1 & 31)) * 13) + ((i32f(x_6741) | i32i(0)) * 7))) & i32i(1023)));;
                if (k_6748 < 0.24) {
                    break 'c1;
                }
                self.f_pxs_927_6(x_6741, y_6747, &c_6745, (a_6744 * (0.6 + (0.4 * k_6748))), 1.0);
                if (tr(wide_6746) && (k_6748 > 0.45)) {
                    self.f_pxs_927_6((x_6741 + 1.0), y_6747, &c_6745, (a_6744 * 0.6), 1.0);
                }
            }
            y_6747 = y_6747 + 1; n_6749 = n_6749 + 1;
        }
    }

    fn f_ring_945_1(&self, S_6673: &R<S8>, x_6674: i64, y_6675: i64, life_6676: f64, r_6677: f64) {
        if (S_6673.rg_.r().len() < 30) {
            let _ = S_6673.rg_.r().push(Arr::<f64>::of(vec![(x_6674 as f64), (y_6675 as f64), 1e-9, life_6676, r_6677]));
        }
    }

    fn f_wring_949(&self, S_6717: &R<S8>, x_6718: f64, y_6719: f64) {
        let mut x_2_9577: i64 = 0;
        let mut y_2_9578: i64 = 0;
        x_2_9577 = i64f(m::round(x_6718));;
        y_2_9578 = i64f(m::round(y_6719));;
        if (((((x_2_9577 > 1) && (x_2_9577 < 126)) && (y_2_9578 > 30)) && (y_2_9578 < 64)) && !(S_6717.T_.r().geti(((y_2_9578 * 128) + x_2_9577)) != 0)) {
            self.f_ring_945_1(&S_6717, x_2_9577, y_2_9578, 0.8, (if (y_2_9578 > 44) { 3.8 } else { 2.4 }));
        }
    }

    fn f_spouts_953(&self, S_6750: &R<S8>, v_6751: f64, c_6752: &Arr<f64>) {
        let mut i_6753: i64 = 0;
        let mut q_6754: [f64; 4] = <[f64; 4]>::u();
        i_6753 = 0;;
        'l1: while (i_6753 < self.g_SPT_6209.len()) {
            q_6754 = self.g_SPT_6209.get(i_6753);;
            self.f_stream_952_0(&S_6750, q_6754[0], q_6754[1], (q_6754[1] + ((q_6754[2] - q_6754[1]) * m::min(1.0, (v_6751 * 1.4)))), (0.9 * m::min(1.0, (v_6751 * 2.0))), &c_6752, q_6754[3]);
            if ((v_6751 > 0.8) && (self.f_hsh_84_0((i64f(m::floor((S_6750.d[3].get() * 5.0))) + (i_6753 * 9))) < 0.06)) {
                self.f_wring_949(&S_6750, (q_6754[0] + 1.0), (q_6754[2] + 1.0));
            }
            i_6753 = i_6753 + 1;
        }
    }

    fn f_stream_952_1(&self, S_6740: &R<S8>, x_6741: f64, y0_6742: f64, y1_6743: i64, a_6744: f64, c_6745: &Arr<f64>, wide_6746: i64) {
        let mut y_6747: i64 = 0;
        let mut k_6748: f64 = f64::NAN;
        let mut n_6749: i64 = 0;
        n_6749 = 0;
        y_6747 = i64f(m::round(y0_6742));;
        'l1: while (y_6747 < y1_6743) {
            'c1: {
                k_6748 = S_6740.ht_.r().get((i32i((((i32i((i32f(((y_6747 as f64) - (S_6740.d[9].get() * 0.9))) | i32i(0))) >> (1 & 31)) * 13) + ((i32f(x_6741) | i32i(0)) * 7))) & i32i(1023)));;
                if (k_6748 < 0.24) {
                    break 'c1;
                }
                self.f_pxs_927_6(x_6741, y_6747, &c_6745, (a_6744 * (0.6 + (0.4 * k_6748))), 1.0);
                if ((wide_6746 != 0) && (k_6748 > 0.45)) {
                    self.f_pxs_927_6((x_6741 + 1.0), y_6747, &c_6745, (a_6744 * 0.6), 1.0);
                }
            }
            y_6747 = y_6747 + 1; n_6749 = n_6749 + 1;
        }
    }

    fn f_ring_945_2(&self, S_6673: &R<S8>, x_6674: f64, y_6675: i64, life_6676: f64, r_6677: i64) {
        if (S_6673.rg_.r().len() < 30) {
            let _ = S_6673.rg_.r().push(Arr::<f64>::of(vec![x_6674, (y_6675 as f64), 1e-9, life_6676, (r_6677 as f64)]));
        }
    }

    fn f_tipping_954(&self, S_6755: &R<S8>, dt_6756: f64, on_6757: bool, c_6758: &Arr<f64>) {
        let mut i_6759: i64 = 0;
        let mut u_6761: f64 = f64::NAN;
        let mut a_6762: f64 = f64::NAN;
        {  let t0 = S_6755.d[14].get(); let t1 = (t0 + dt_6756); S_6755.d[14].set(t1);  };
        if (S_6755.d[14].get() > 1.15) {
            S_6755.d[14].set(0.0);;
            if on_6757 {
                S_6755.d[15].set(((S_6755.d[15].get() + 5.0) % 14.0));;
                if ((S_6755.d[15].get() != 13.0) && (S_6755.ta_.r().getf(S_6755.d[15].get()) <= 0.0)) {
                    S_6755.ta_.r().setf(S_6755.d[15].get(), 2.6);;
                }
            }
        }
        i_6759 = 0;;
        'l1: while (i_6759 < 14) {
            if (S_6755.ta_.r().get(i_6759) > 0.0) {
                { let t2 = S_6755.ta_.get(); let t3 = i_6759; let t4 = t2.get(t3); let t5 = (t4 - dt_6756); t2.set(t3, t5);  };
                u_6761 = (1.0 - (S_6755.ta_.r().get(i_6759) / 2.6));;
                a_6762 = (self.f_smooth01_150_1(u_6761, 0, 0.35) * (1.0 - self.f_smooth01_150_3(u_6761, 0.6, 1)));;
                S_6755.tip_.r().set(i_6759, ((a_6762 * 0.6) * ((if (S_6755.lx_.r().get(i_6759) < self.g_PLANT_6150.at((3 + (i32f(((i_6759 as f64) / 7.0)) | i32i(0)))).x_.get()) { (-1) } else { 1 }) as f64)));;
                if ((u_6761 > 0.22) && (u_6761 < 0.75)) {
                    self.f_stream_952_1(&S_6755, S_6755.lx_.r().get(i_6759), (S_6755.ly_.r().get(i_6759) + 1.0), (if (i_6759 < 7) { 51 } else { 54 }), 0.95, &c_6758, 1);
                }
                if ((u_6761 > 0.5) && ((u_6761 - (dt_6756 / 2.6)) <= 0.5)) {
                    self.f_ring_945_2(&S_6755, S_6755.lx_.r().get(i_6759), (if (i_6759 < 7) { 52 } else { 55 }), 1.6, 7);
                }
            } else {
                { let t6 = S_6755.tip_.get(); let t7 = i_6759; let t8 = t6.get(t7); let t9 = (t8 * 0.9); t6.set(t7, t9);  };
            }
            i_6759 = i_6759 + 1;
        }
    }

    fn f_surf_976(&self, S_6948: &R<S8>, a_6949: f64, c_6950: &Arr<f64>) {
        let mut i_6951: i64 = 0;
        let mut q_6952: [f64; 4] = <[f64; 4]>::u();
        let mut p_6953: f64 = f64::NAN;
        i_6951 = 0;;
        'l1: while (i_6951 < self.g_SRF_6240.len()) {
            q_6952 = self.g_SRF_6240.get(i_6951);;
            p_6953 = (((S_6948.d[3].get() + q_6952[3]) % 5.4) / 1.9);;
            self.f_plume_947(&S_6948, q_6952[0], q_6952[1], (q_6952[2] * a_6949), p_6953, &c_6950);
            i_6951 = i_6951 + 1;
        }
    }

    fn f_ring_945_3(&self, S_6673: &R<S8>, x_6674: f64, y_6675: f64, life_6676: i64, r_6677: i64) {
        if (S_6673.rg_.r().len() < 30) {
            let _ = S_6673.rg_.r().push(Arr::<f64>::of(vec![x_6674, y_6675, 1e-9, (life_6676 as f64), (r_6677 as f64)]));
        }
    }

    fn f_seedsTick_948(&self, S_6707: &R<S8>, dt_6708: f64, wind_6709: f64, c_6710: &Arr<f64>, still_6711: i64) {
        let mut i_6712: i64 = 0;
        let mut n_6713: i64 = 0;
        let mut q_6714: Arr<f64> = <Arr<f64>>::u();
        let mut a_6715: f64 = f64::NAN;
        let mut g_6716: f64 = f64::NAN;
        n_6713 = 0;
        i_6712 = 0;;
        'l1: while (i_6712 < S_6707.se_.r().len()) {
            'c1: {
                q_6714 = S_6707.se_.r().get(i_6712);;
                {  let t0 = q_6714.get(4); let t1 = (t0 + dt_6708); q_6714.set(4, t1);  };
                {  let t2 = q_6714.get(2); let t3 = (t2 + (((((-(1.6 + (26.0 * wind_6709))) * (0.8 + (0.4 * q_6714.get(5)))) - q_6714.get(2)) * dt_6708) * 0.8)); q_6714.set(2, t3);  };
                {  let t4 = q_6714.get(3); let t5 = (t4 + (((((1.1 + (q_6714.get(5) * 0.8)) - ((4.0 * wind_6709) * m::sin(((q_6714.get(4) * 1.3) + (q_6714.get(5) * 9.0))))) - q_6714.get(3)) * dt_6708) * 0.9)); q_6714.set(3, t5);  };
                {  let t6 = q_6714.get(0); let t7 = (t6 + ((q_6714.get(2) + (1.6 * m::sin(((q_6714.get(4) * 1.1) + (q_6714.get(5) * 20.0))))) * dt_6708)); q_6714.set(0, t7);  };
                {  let t8 = q_6714.get(1); let t9 = (t8 + (q_6714.get(3) * dt_6708)); q_6714.set(1, t9);  };
                g_6716 = (34.0 + (q_6714.get(5) * 26.0));;
                if (q_6714.get(1) > g_6716) {
                    self.f_ring_945_3(&S_6707, q_6714.get(0), g_6716, 2, 5);
                    break 'c1;
                }
                if ((q_6714.get(0) < -3.0) || (q_6714.get(4) > 60.0)) {
                    break 'c1;
                }
                S_6707.se_.r().set({ let o_ = n_6713; n_6713 = o_ + 1; o_ }, q_6714.clone());;
                if ((((q_6714.get(0) > 65.0) && (q_6714.get(0) < 91.0)) && (q_6714.get(1) > 16.0)) && (q_6714.get(1) < 44.0)) {
                    break 'c1;
                }
                a_6715 = m::min(1.0, (q_6714.get(4) * 3.0));;
                if ((q_6714.get(0) < 60.0) && (q_6714.get(1) < 18.0)) {
                    a_6715 = (a_6715 * 0.6);;
                }
                self.f_pxs_927_1(q_6714.get(0), q_6714.get(1), &c_6710, a_6715, 1.0);
                self.f_pxs_927_1((q_6714.get(0) + ((if (q_6714.get(5) > 0.5) { 1 } else { 0 }) as f64)), (q_6714.get(1) - 1.0), &c_6710, (a_6715 * 0.7), 1.0);
                self.f_pxs_927_1((q_6714.get(0) + ((if (q_6714.get(5) > 0.5) { 0 } else { 1 }) as f64)), (q_6714.get(1) - 1.0), &c_6710, (a_6715 * 0.35), 1.0);
            }
            i_6712 = i_6712 + 1;
        }
        S_6707.se_.r().set_len((n_6713 as f64));
    }

    fn f_ring_945_4(&self, S_6673: &R<S8>, x_6674: f64, y_6675: f64, life_6676: f64, r_6677: f64) {
        if (S_6673.rg_.r().len() < 30) {
            let _ = S_6673.rg_.r().push(Arr::<f64>::of(vec![x_6674, y_6675, 1e-9, life_6676, r_6677]));
        }
    }

    fn f_fallTick_950(&self, S_6720: &R<S8>, n_6721: i64, dt_6722: f64, w_6723: &Ta<f64>, first_6724: bool, WI_6725: f64) {
        let mut i_6726: i64 = 0;
        let mut p_6727: R<S20> = <R<S20>>::u();
        let mut kind_6728: i64 = 0;
        let mut vy_6729: f64 = f64::NAN;
        let mut i_3_9580: i64 = 0;
        kind_6728 = (if (w_6723.get(9) > 0.5) { 3 } else { (if (w_6723.get(8) > 0.5) { 2 } else { (if (w_6723.get(7) > 0.5) { 1 } else { 0 }) }) });
        'l1: while (S_6720.pt_.r().len() < 200) {
            i_6726 = S_6720.pt_.r().len();;
            let _ = S_6720.pt_.get().push({ let t0: f64 = (((self.f_hsh_84_1(((i_6726 as f64) * 3.1)) * 140.0) - 4.0) + 1e-9); let t1: f64 = (((self.f_hsh_84_1(((i_6726 as f64) * 7.7)) * 70.0) - 6.0) + 1e-9); let t2: f64 = self.f_hsh_84_1(((i_6726 as f64) * 5.3)); let t3: f64 = (kind_6728 as f64); let t4: f64 = 0.0; let t5: f64 = 1e-9; let t6: f64 = 1e-9; let t7: f64 = 0.0; let t8: f64 = 40.5; R::new(S20 { x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), k_: Cell::new(t3), on_: Cell::new(t4), vy_: Cell::new(t5), vx_: Cell::new(t6), b_: Cell::new(t7), g_: Cell::new(t8) }) });
        }
        i_3_9580 = 0;;
        'l2: while (i_3_9580 < 200) {
            'c2: {
                p_6727 = S_6720.pt_.r().get(i_3_9580);;
                if !tr(p_6727.on_.get()) {
                    if ((i_3_9580 < n_6721) && (first_6724 || (self.f_hsh_84_1((((i_3_9580 as f64) * 1.7) + (i64f(m::floor((S_6720.d[3].get() * 4.0))) as f64))) < 0.12))) {
                        p_6727.on_.set(1.0);;
                        p_6727.k_.set((kind_6728 as f64));;
                        p_6727.b_.set(0.0);;
                        if !first_6724 {
                            p_6727.y_.set((-2.0 - (p_6727.z_.get() * 14.0)));;
                        }
                        {  let t9 = ((self.f_hsh_84_1((((i_3_9580 as f64) * 3.3) + S_6720.d[3].get())) * (150.0 + (76.0 * WI_6725))) - 6.0); p_6727.x_.set(t9); };
                        {  let t10 = (33.0 + (self.f_hsh_84_1(((p_6727.x_.get() * 1.7) + (i_3_9580 as f64))) * 30.0)); p_6727.g_.set(t10); };
                        p_6727.vy_.set(0.0);;
                        p_6727.vx_.set(0.0);;
                    } else {
                        break 'c2;
                    }
                }
                if (p_6727.k_.get() == 0.0) {
                    vy_6729 = ((60.0 + (p_6727.z_.get() * 24.0)) + (30.0 * w_6723.get(6)));;
                    {  let t11 = p_6727.y_.get(); let t12 = (t11 + (vy_6729 * dt_6722)); p_6727.y_.set(t12);  };
                    {  let t13 = p_6727.x_.get(); let t14 = (t13 - (((WI_6725 * vy_6729) * 1.25) * dt_6722)); p_6727.x_.set(t14);  };
                } else {
                    if (p_6727.k_.get() == 1.0) {
                        if (p_6727.b_.get() == 0.0) {
                            {  let t15 = p_6727.y_.get(); let t16 = (t15 + (58.0 * dt_6722)); p_6727.y_.set(t16);  };
                            if (p_6727.y_.get() >= p_6727.g_.get()) {
                                p_6727.y_.set(p_6727.g_.get());;
                                p_6727.b_.set(1.0);;
                                p_6727.vy_.set((-14.0 - (14.0 * p_6727.z_.get())));;
                                p_6727.vx_.set(((p_6727.z_.get() - 0.5) * 16.0));;
                                if ((i_3_9580 % 3) == 0) {
                                    self.f_wring_949(&S_6720, p_6727.x_.get(), p_6727.g_.get());
                                }
                            }
                        } else {
                            {  let t17 = p_6727.vy_.get(); let t18 = (t17 + (70.0 * dt_6722)); p_6727.vy_.set(t18);  };
                            {  let t19 = p_6727.y_.get(); let t20 = (t19 + (p_6727.vy_.get() * dt_6722)); p_6727.y_.set(t20);  };
                            {  let t21 = p_6727.x_.get(); let t22 = (t21 + (p_6727.vx_.get() * dt_6722)); p_6727.x_.set(t22);  };
                            if (p_6727.y_.get() > p_6727.g_.get()) {
                                p_6727.y_.set(99.0);;
                            }
                        }
                    } else {
                        if (p_6727.k_.get() == 2.0) {
                            {  let t23 = p_6727.y_.get(); let t24 = (t23 + ((34.0 + (p_6727.z_.get() * 12.0)) * dt_6722)); p_6727.y_.set(t24);  };
                            {  let t25 = p_6727.x_.get(); let t26 = (t25 - ((5.0 + (WI_6725 * 10.0)) * dt_6722)); p_6727.x_.set(t26);  };
                        } else {
                            {  let t27 = p_6727.y_.get(); let t28 = (t27 + ((7.0 + (p_6727.z_.get() * 5.0)) * dt_6722)); p_6727.y_.set(t28);  };
                            {  let t29 = p_6727.x_.get(); let t30 = (t29 + (((m::sin(((S_6720.d[3].get() * 0.9) + (i_3_9580 as f64))) * 2.4) - 1.5) * dt_6722)); p_6727.x_.set(t30);  };
                        }
                    }
                }
                if ((((p_6727.y_.get() >= p_6727.g_.get()) && (p_6727.k_.get() != 1.0)) || (p_6727.y_.get() > 64.0)) || (p_6727.x_.get() < -8.0)) {
                    if ((p_6727.k_.get() == 0.0) && ((i_3_9580 % 3) == 0)) {
                        self.f_wring_949(&S_6720, p_6727.x_.get(), p_6727.g_.get());
                    }
                    p_6727.on_.set(((if (i_3_9580 < n_6721) { 1 } else { 0 }) as f64));;
                    p_6727.k_.set((kind_6728 as f64));;
                    p_6727.b_.set(0.0);;
                    {  let t31 = (-2.0 - (self.f_hsh_84_1(((i_3_9580 as f64) + S_6720.d[3].get())) * 8.0)); p_6727.y_.set(t31); };
                    {  let t32 = ((self.f_hsh_84_1((((i_3_9580 as f64) * 3.3) + S_6720.d[3].get())) * (150.0 + (76.0 * WI_6725))) - 6.0); p_6727.x_.set(t32); };
                    {  let t33 = (33.0 + (self.f_hsh_84_1(((p_6727.x_.get() * 1.7) + (i_3_9580 as f64))) * 30.0)); p_6727.g_.set(t33); };
                }
            }
            i_3_9580 = i_3_9580 + 1;
        }
    }

    fn f_px_20_5(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7025: i64 = 0;
        let mut y_2_7026: i64 = 0;
        let mut c_2_7027: Arr<f64> = <Arr<f64>>::u();
        x_2_7025 = x_367;;
        y_2_7026 = i64f(m::floor(y_368));;
        if (((((x_2_7025 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7025 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7026 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7026 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7027 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7026 * 128) + x_2_7025) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7027.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7027.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7027.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7027.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7027.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7027.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_fallPx_951(&self, S_6730: &R<S8>, c_6731: &R<S13>, w_6732: &Ta<f64>, WI_6733: f64) {
        let mut i_6734: i64 = 0;
        let mut p_6735: R<S20> = <R<S20>>::u();
        let mut x_6736: f64 = f64::NAN;
        let mut y_6737: f64 = f64::NAN;
        let mut j_6738: f64 = f64::NAN;
        let mut L_6739: f64 = f64::NAN;
        let mut j_2_9586: i64 = 0;
        i_6734 = 0;;
        'l1: while (i_6734 < 200) {
            'c1: {
                p_6735 = S_6730.pt_.r().get(i_6734);;
                if !tr(p_6735.on_.get()) {
                    break 'c1;
                }
                x_6736 = p_6735.x_.get();;
                y_6737 = p_6735.y_.get();;
                if (y_6737 < -5.0) {
                    break 'c1;
                }
                j_6738 = (if ((x_6736 < 62.0) && (y_6737 < 18.0)) { 0.5 } else { 1.0 });;
                if (p_6735.k_.get() == 0.0) {
                    L_6739 = (if (p_6735.z_.get() > 0.45) { (4.0 + (w_6732.get(6) * 2.0)) } else { 3.0 });;
                    j_2_9586 = 0;;
                    'l2: while ((j_2_9586 as f64) < L_6739) {
                        self.f_px_20_5((i64f(m::floor(x_6736)) + (i32f((((j_2_9586 as f64) * WI_6733) * 1.25)) | i32i(0))), (y_6737 - (j_2_9586 as f64)), &c_6731.rn_.get(), ((if ((x_6736 < 62.0) && (y_6737 < 18.0)) { 0.36 } else { 0.7 }) * (if (p_6735.z_.get() > 0.45) { 1.0 } else { 0.6 })));
                        j_2_9586 = j_2_9586 + 1;
                    }
                } else {
                    if (p_6735.k_.get() == 1.0) {
                        self.f_px_20_0(x_6736, y_6737, &c_6731.wh_.get(), j_6738);
                        if (p_6735.z_.get() > 0.3) {
                            self.f_px_20_0((x_6736 + 1.0), y_6737, &c_6731.hs_.get(), j_6738);
                            self.f_px_20_0(x_6736, (if ((y_6737 + 1.0) > 63.0) { 63.0 } else { (y_6737 + 1.0) }), &c_6731.hs_.get(), j_6738);
                        }
                    } else {
                        if (p_6735.k_.get() == 2.0) {
                            if ((i_6734 % 3) != 0) {
                                self.f_px_20_0(x_6736, y_6737, &c_6731.rn_.get(), (0.8 * j_6738));
                                self.f_px_20_0(x_6736, (y_6737 - 1.0), &c_6731.rn_.get(), (0.6 * j_6738));
                            } else {
                                self.f_px_20_0(x_6736, y_6737, &c_6731.wh_.get(), j_6738);
                                self.f_px_20_0((x_6736 + 1.0), y_6737, &c_6731.wh_.get(), (0.8 * j_6738));
                            }
                        } else {
                            self.f_px_20_0(x_6736, y_6737, &c_6731.wh_.get(), j_6738);
                            if (p_6735.z_.get() > 0.55) {
                                self.f_px_20_0((x_6736 + 1.0), y_6737, &c_6731.wh_.get(), j_6738);
                                self.f_px_20_0(x_6736, (y_6737 + 1.0), &c_6731.wh_.get(), j_6738);
                                self.f_px_20_0((x_6736 + 1.0), (y_6737 + 1.0), &c_6731.wh_.get(), (j_6738 * 0.8));
                            }
                        }
                    }
                }
            }
            i_6734 = i_6734 + 1;
        }
    }

    fn f_calm_977(&self, S_6954: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6955: i64 = 0;
        i_6955 = 0;
        'l1: while (i_6955 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6955, (i32i((i32i(l_g_fb_5.geti(i_6955)) & i32i(252))) | i32i(2)));;
            i_6955 = i_6955 + 1;
        }
    }

    fn f_anon_968(&self, c_6832: &R<S9>, o_6833: &R<S0>) {
        let l_g_SP2_6173 = self.g_SP2_6173.sl();
        let mut k_6834: R<S12> = <R<S12>>::u();
        let mut S_6835: R<S8> = <R<S8>>::u();
        let mut first_6836: bool = false;
        let mut dt_6837: f64 = f64::NAN;
        let mut t_6838: f64 = f64::NAN;
        let mut i_6839: i64 = 0;
        let mut j_6840: f64 = f64::NAN;
        let mut q_6841: f64 = f64::NAN;
        let mut a_6842: f64 = f64::NAN;
        let mut b_6843: f64 = f64::NAN;
        let mut x_6844: f64 = f64::NAN;
        let mut y_6845: i64 = 0;
        let mut n_6846: f64 = f64::NAN;
        let mut r_6847: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6848: f64 = f64::NAN;
        let mut w_6849: Ta<f64> = <Ta<f64>>::u();
        let mut wg_6850: Ta<f64> = <Ta<f64>>::u();
        let mut D_6851: f64 = f64::NAN;
        let mut U_6852: f64 = f64::NAN;
        let mut N_6853: f64 = f64::NAN;
        let mut v_6854: Ta<f64> = <Ta<f64>>::u();
        let mut late_6855: bool = false;
        let mut dark_6856: f64 = f64::NAN;
        let mut G_6857: R<S13> = <R<S13>>::u();
        let mut ct_6858: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6859: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6860: Arr<f64> = <Arr<f64>>::u();
        let mut ca_6861: Arr<f64> = <Arr<f64>>::u();
        let mut cb_6862: Arr<f64> = <Arr<f64>>::u();
        let mut fa_6863: Arr<f64> = <Arr<f64>>::u();
        let mut ov_6864: f64 = f64::NAN;
        let mut sunv_6865: f64 = f64::NAN;
        let mut sl_6866: f64 = f64::NAN;
        let mut sto_6867: f64 = f64::NAN;
        let mut fog_6868: f64 = f64::NAN;
        let mut snow_6870: f64 = f64::NAN;
        let mut slu_6871: f64 = f64::NAN;
        let mut hail_6872: f64 = f64::NAN;
        let mut flood_6873: f64 = f64::NAN;
        let mut wet_6874: f64 = f64::NAN;
        let mut frz_6875: f64 = f64::NAN;
        let mut ice_6876: f64 = f64::NAN;
        let mut f10_6877: f64 = f64::NAN;
        let mut stf_6878: f64 = f64::NAN;
        let mut sp_6879: f64 = f64::NAN;
        let mut cp_6880: f64 = f64::NAN;
        let mut drift_6881: f64 = f64::NAN;
        let mut ax_6882: f64 = f64::NAN;
        let mut ay_6883: f64 = f64::NAN;
        let mut bx_6884: f64 = f64::NAN;
        let mut by_6885: f64 = f64::NAN;
        let mut ecl_6886: f64 = f64::NAN;
        let mut night_6887: f64 = f64::NAN;
        let mut sgone_6888: f64 = f64::NAN;
        let mut cgA_6889: f64 = f64::NAN;
        let mut cgB_6890: f64 = f64::NAN;
        let mut IA_6891: f64 = f64::NAN;
        let mut IB_6892: f64 = f64::NAN;
        let mut sk_6893: Ta<f32> = <Ta<f32>>::u();
        let mut s2_6894: Ta<f32> = <Ta<f32>>::u();
        let mut stm_6895: f64 = f64::NAN;
        let mut pp_6896: f64 = f64::NAN;
        let mut opn_6897: f64 = f64::NAN;
        let mut drp_6898: f64 = f64::NAN;
        let mut bnd_6899: f64 = f64::NAN;
        let mut wB_6900: f64 = f64::NAN;
        let mut one_6901: f64 = f64::NAN;
        let mut i_2_9610: i64 = 0;
        let mut i_3_9611: i64 = 0;
        let mut i_4_9612: i64 = 0;
        let mut i_5_9613: i64 = 0;
        let mut i_6_9614: i64 = 0;
        let mut i_7_9615: i64 = 0;
        let mut i_8_9616: i64 = 0;
        let mut i_9_9617: i64 = 0;
        let mut i_10_9618: i64 = 0;
        let mut i_11_9619: i64 = 0;
        let mut i_12_9620: i64 = 0;
        let mut i_13_9621: i64 = 0;
        let mut i_14_9622: i64 = 0;
        let mut i_15_9623: i64 = 0;
        let mut a_2_9624: f64 = f64::NAN;
        let mut a_3_9625: f64 = f64::NAN;
        let mut a_4_9626: f64 = f64::NAN;
        let mut a_5_9627: f64 = f64::NAN;
        let mut a_6_9628: f64 = f64::NAN;
        let mut a_7_9629: f64 = f64::NAN;
        let mut a_8_9630: f64 = f64::NAN;
        let mut a_9_9631: f64 = f64::NAN;
        let mut a_10_9632: f64 = f64::NAN;
        let mut a_11_9633: f64 = f64::NAN;
        let mut a_12_9634: f64 = f64::NAN;
        let mut a_13_9635: f64 = f64::NAN;
        let mut a_14_9636: f64 = f64::NAN;
        let mut a_15_9637: f64 = f64::NAN;
        let mut a_16_9638: f64 = f64::NAN;
        let mut a_17_9639: f64 = f64::NAN;
        let mut a_18_9640: f64 = f64::NAN;
        let mut q_3_9642: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9643: R<S14> = <R<S14>>::u();
        let mut q_5_9644: f64 = f64::NAN;
        let mut q_6_9645: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_7_9646: Arr<f64> = <Arr<f64>>::u();
        let mut q_8_9647: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_9_9648: f64 = f64::NAN;
        let mut q_10_9649: f64 = f64::NAN;
        let mut q_11_9650: R<S15> = <R<S15>>::u();
        let mut q_12_9651: f64 = f64::NAN;
        let mut q_13_9652: [f64; 3] = <[f64; 3]>::u();
        let mut j_3_9654: f64 = f64::NAN;
        let mut j_4_9655: f64 = f64::NAN;
        let mut j_5_9656: f64 = f64::NAN;
        let mut j_6_9657: i64 = 0;
        let mut y_2_9658: i64 = 0;
        let mut y_3_9659: i64 = 0;
        let mut y_4_9660: i64 = 0;
        let mut r_3_9662: f64 = f64::NAN;
        let mut r_4_9663: f64 = f64::NAN;
        let mut x_3_9665: f64 = f64::NAN;
        k_6834 = self.f_wk_88(&c_6832, &o_6833);
        S_6835 = c_6832.st_.r().sp_twin3_.get();
        first_6836 = !S_6835.clone().some();
        dt_6837 = k_6834.dt_.get();
        t_6838 = k_6834.t_.get();
        if !S_6835.clone().some() {
            S_6835 = { let t0 = c_6832.st_.get(); let t1 = R::new(S8 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), star_: JC::new(<Arr<R<S14>>>::u()), nz_: JC::new(<Ta<f32>>::u()), oc_: JC::new(<Arr<Ta<f32>>>::u()), gn_: JC::new(<Ta<f32>>::u()), cu_: JC::new(<Arr<R<S19>>>::u()), ht_: JC::new(<Ta<f64>>::u()), T_: JC::new(<Ta<u8>>::u()), V_: JC::new(<Ta<u8>>::u()), E_: JC::new(<Ta<f32>>::u()), F_: JC::new(<Ta<f32>>::u()), P_: JC::new(<Ta<f32>>::u()), O_: JC::new(<Ta<u8>>::u()), ry_: JC::new(<Arr<Ta<f32>>>::u()), sl_: JC::new(<Arr<Arr<Arr<f64>>>>::u()), A_: JC::new(<Ta<f32>>::u()), B_: JC::new(<Ta<f32>>::u()), M_: JC::new(<Ta<f32>>::u()), MC_: JC::new(<Ta<u8>>::u()), isl_: JC::new(<Arr<[f64; 4]>>::u()), v_: JC::new(<Ta<f64>>::u()), vg_: JC::new(<Ta<f64>>::u()), pr_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), wg_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), sk_: JC::new(<Ta<f32>>::u()), s2_: JC::new(<Ta<f32>>::u()), lv_: JC::new(<Arr<Arr<f64>>>::u()), al_: JC::new(<Ta<f32>>::u()), cc_: JC::new(<Arr<Arr<f64>>>::u()), mc_: JC::new(<Arr<Arr<f64>>>::u()), cx_: JC::new(<Arr<f64>>::u()), pt_: JC::new(<Arr<R<S20>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), se_: JC::new(<Arr<Arr<f64>>>::u()), sb_: JC::new(<Arr<f64>>::u()), sd_: JC::new(<Arr<f64>>::u()), wb_: JC::new(<Ta<f64>>::u()), th_: JC::new(<Ta<f64>>::u()), op_: JC::new(<Ta<f64>>::u()), dr_: JC::new(<Ta<f64>>::u()), da_: JC::new(<Ta<f64>>::u()), db_: JC::new(<Ta<f64>>::u()), tip_: JC::new(<Ta<f64>>::u()), ta_: JC::new(<Ta<f64>>::u()), lx_: JC::new(<Ta<f64>>::u()), ly_: JC::new(<Ta<f64>>::u()), sf_: JC::new(<R<S21>>::u()), g_: JC::new(<R<S13>>::u()), hw_: JC::new(<Arr<f64>>::u()) }); t0.sp_twin3_.set(t1.clone()); t1 };;
            self.f_build_910(&S_6835);
        }
        sc_6848 = (if (o_6833.page_.get().some() && !((self.g_IX_6137.dg(o_6833.page_.get())).is_nan())) { self.g_IX_6137.dg(o_6833.page_.get()) } else { ((if (k_6834.wx_.get() == Sym(136)) { (if (k_6834.wind_.get() > ((if (S_6835.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6834.wx_.get() == Sym(137)) { 3 } else { (if (k_6834.wx_.get() == Sym(133)) { 5 } else { (if (k_6834.wx_.get() == Sym(135)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6836 {
            self.f_init_964(&S_6835, sc_6848, &k_6834);
        }
        if !same(S_6835.d[0].get(), sc_6848) {
            S_6835.d[0].set(sc_6848);;
            S_6835.d[1].set(0.0);;
        }
        {  let t2 = S_6835.d[1].get(); let t3 = (t2 + dt_6837); S_6835.d[1].set(t3);  };
        {  let t4 = S_6835.d[3].get(); let t5 = (t4 + dt_6837); S_6835.d[3].set(t5);  };
        {  let t6 = S_6835.d[2].get(); let t7 = (t6 + self.f_clamp_2_1((k_6834.el_.get() - S_6835.d[2].get()), ((-0.06) * dt_6837), (0.06 * dt_6837))); S_6835.d[2].set(t7);  };
        k_6834.el_.set(S_6835.d[2].get());;
        self.f_weigh_961(&S_6835, sc_6848, dt_6837);
        w_6849 = S_6835.w_.get();
        wg_6850 = S_6835.wg_.get();
        D_6851 = self.f_num3_616(&k_6834, 1.0, 0.0, 0.0);
        U_6852 = self.f_num3_616(&k_6834, 0.0, 1.0, 0.0);
        N_6853 = self.f_num3_616(&k_6834, 0.0, 0.0, 1.0);
        v_6854 = S_6835.v_.get();
        late_6855 = ((S_6835.d[1].get() > 5.0) || first_6836);
        dark_6856 = m::min(1.0, (U_6852 + N_6853));
        G_6857 = S_6835.g_.get();
        S_6835.dw_.r().set(0, D_6851);;
        S_6835.dw_.r().set(1, U_6852);;
        S_6835.dw_.r().set(2, N_6853);;
        i_6839 = 0;;
        'l1: while (i_6839 < 9) {
            self.f_tone_962(&S_6835, i_6839, &w_6849, &S_6835.pc_.r().get(i_6839));
            i_6839 = i_6839 + 1;
        }
        ct_6858 = S_6835.pc_.r().get(0);
        cm_6859 = S_6835.pc_.r().get(1);
        cl_6860 = S_6835.pc_.r().get(2);
        ca_6861 = S_6835.pc_.r().get(5);
        cb_6862 = S_6835.pc_.r().get(6);
        fa_6863 = S_6835.pc_.r().get(7);
        ov_6864 = self.f_val_963(&self.g_OV_6139, &w_6849);
        sunv_6865 = self.f_val_963(&self.g_SV_6140, &w_6849);
        sl_6866 = self.f_val_963(&self.g_SL_6141, &w_6849);
        sto_6867 = v_6854.get(11);
        fog_6868 = self.f_smooth01_150_0(v_6854.get(4), 0, 1);
        snow_6870 = self.f_eas_969(Sym(135), ((if ((sc_6848 == 9.0) && (S_6835.d[1].get() > 4.0)) { 1 } else { 0 }) as f64), 13, 12, &S_6835, first_6836, dt_6837);
        slu_6871 = self.f_eas_969(Sym(142), ((if ((sc_6848 == 8.0) && late_6855) { 1 } else { 0 }) as f64), 10, 9, &S_6835, first_6836, dt_6837);
        hail_6872 = self.f_eas_969(Sym(143), ((if ((sc_6848 == 7.0) && late_6855) { 1 } else { 0 }) as f64), 12, 10, &S_6835, first_6836, dt_6837);
        flood_6873 = self.f_eas_969(Sym(144), (if late_6855 { (if (sc_6848 == 6.0) { 1.0 } else { (if (sc_6848 == 11.0) { 0.45 } else { (if (sc_6848 == 5.0) { 0.2 } else { 0.0 }) }) }) } else { { let t8 = S_6835.d[16].get(); if tr(t8) { t8 } else { 0.0 } } }), 13, 14, &S_6835, first_6836, dt_6837);
        wet_6874 = self.f_eas_969(Sym(145), ((if (late_6855 && ((((sc_6848 == 5.0) || (sc_6848 == 6.0)) || (sc_6848 == 8.0)) || (sc_6848 == 11.0))) { 1 } else { 0 }) as f64), 9, 14, &S_6835, first_6836, dt_6837);
        frz_6875 = self.f_eas_969(Sym(146), (if late_6855 { (if (sc_6848 == 8.0) { 0.62 } else { (if (sc_6848 == 9.0) { 0.3 } else { (if (sc_6848 == 7.0) { 0.12 } else { 0.0 }) }) }) } else { { let t9 = S_6835.d[17].get(); if tr(t9) { t9 } else { 0.0 } } }), 13, 10, &S_6835, first_6836, dt_6837);
        ice_6876 = self.f_eas_969(Sym(147), ((if ((sc_6848 == 8.0) && late_6855) { 1 } else { 0 }) as f64), 12, 8, &S_6835, first_6836, dt_6837);
        if (tr(S_6835.sf_.r().on_.get()) || (v_6854.get(10) > 0.0)) {  } else {  }
        let _ = self.f_step_599(&S_6835.sf_.get(), w_6849.get(10), S_6835.d[3].get());
        f10_6877 = { let t10 = S_6835.sf_.r().flash_.get(); if tr(t10) { t10 } else { 0.0 } };
        stf_6878 = (if tr(S_6835.sf_.r().on_.get()) { (1.0 - (self.f_smooth01_150_1({ let t11 = S_6835.sf_.r().u_.get(); if tr(t11) { t11 } else { 0.0 } }, 0, 0.4) * 0.0)) } else { 1.0 });
        {  let t12 = S_6835.d[10].get(); let t13 = (t12 + (dt_6837 / 60.0)); S_6835.d[10].set(t13);  };
        if (S_6835.d[10].get() >= 1.0) {
            {  let t14 = S_6835.d[10].get(); let t15 = (t14 - 1.0); S_6835.d[10].set(t15);  };
        }
        a_6842 = (S_6835.d[10].get() * 6.283185307179586);;
        sp_6879 = m::sin(a_6842);
        cp_6880 = m::cos(a_6842);
        drift_6881 = m::sin((S_6835.d[3].get() * 0.09));
        ax_6882 = self.f_num3_616(&k_6834, (80.0 - (5.0 * sp_6879)), 70.0, (67.0 + drift_6881));
        ay_6883 = self.f_num3_616(&k_6834, (9.5 + (0.6 * sp_6879)), 37.0, 7.0);
        bx_6884 = self.f_num3_616(&k_6834, (80.0 + (22.0 * sp_6879)), (92.0 + (3.0 * drift_6881)), (86.0 + (2.0 * drift_6881)));
        by_6885 = self.f_num3_616(&k_6834, (9.0 - (2.6 * sp_6879)), 10.0, 9.0);
        ecl_6886 = 0.0;
        if (N_6853 > 0.001) {
            if (N_6853 <= 0.5) {
                ax_6882 = 70.0;;
                ay_6883 = 37.0;;
                bx_6884 = (92.0 + (3.0 * drift_6881));;
                by_6885 = (10.0 + (56.0 * N_6853));;
            } else {
                ax_6882 = (67.0 + drift_6881);;
                ay_6883 = (7.0 + (62.0 * (1.0 - N_6853)));;
                bx_6884 = (86.0 + (2.0 * drift_6881));;
                by_6885 = (9.0 + (56.0 * (1.0 - N_6853)));;
            }
        }
        if (cp_6880 < 0.0) {
            ecl_6886 = (D_6851 * (1.0 - self.f_smooth01_150_0(m::abs((bx_6884 - ax_6882)), 3, 10)));;
        }
        if ((D_6851 < 0.5) && (N_6853 < 0.02)) {
            ecl_6886 = (ecl_6886 * D_6851);;
        }
        night_6887 = (if (N_6853 > 0.5) { ((2.0 * N_6853) - 1.0) } else { 0.0 });
        sgone_6888 = (if (N_6853 < 0.5) { (1.0 - (2.0 * N_6853)) } else { 0.0 });
        cgA_6889 = 1.0;
        cgB_6890 = 1.0;
        self.f_clouds_942(&S_6835, sc_6848, dt_6837, first_6836);
        if tr(S_6835.d[4].get()) {
            i_2_9610 = 0;;
            'l2: while (i_2_9610 < 3) {
                q_6841 = (S_6835.cx_.r().get(i_2_9610) + (S_6835.cu_.r().at(i_2_9610).w_.get() / 2.0));;
                j_6840 = ((S_6835.cu_.r().at(i_2_9610).w_.get() / 2.0) + 2.0);;
                if (m::abs(((vg(&self.g_CY_6194, i_2_9610) + 6.0) - ay_6883)) < 9.0) {
                    cgA_6889 = m::min(cgA_6889, (1.0 - (0.9 * self.f_clamp_2_0(((j_6840 - m::abs((q_6841 - ax_6882))) / 6.0), 0, 1))));;
                }
                if (m::abs(((vg(&self.g_CY_6194, i_2_9610) + 6.0) - by_6885)) < 7.0) {
                    cgB_6890 = m::min(cgB_6890, (1.0 - (0.9 * self.f_clamp_2_0(((j_6840 - m::abs((q_6841 - bx_6884))) / 5.0), 0, 1))));;
                }
                i_2_9610 = i_2_9610 + 1;
            }
        }
        IA_6891 = (sl_6866 * (D_6851 + (0.7 * night_6887)));
        IB_6892 = (sl_6866 * ((((D_6851 * (0.95 + (0.25 * cp_6880))) * (1.0 - ecl_6886)) + U_6852) + (if (N_6853 > 0.0) { night_6887 } else { 0.0 })));
        if ((N_6853 > 0.02) && (N_6853 <= 0.5)) {
            IB_6892 = ((sl_6866 * U_6852) * sgone_6888);;
        }
        i_3_9611 = 0;;
        'l3: while (i_3_9611 < 3) {
            G_6857.am_.r().set(i_3_9611, (S_6835.pc_.r().at(8).get(i_3_9611) / 255.0));;
            i_3_9611 = i_3_9611 + 1;
        }
        self.f_mx3_965(&G_6857.WA_.get(), self.g_WAd_6223, self.g_WAu_6224, self.g_WAn_6225, D_6851, U_6852, N_6853);
        self.f_mx3_965(&G_6857.CB_.get(), self.g_CBd_6226, self.g_CBu_6227, self.g_CBn_6228, D_6851, U_6852, N_6853);
        i_4_9612 = 0;;
        'l4: while (i_4_9612 < 3) {
            G_6857.nm_.r().set(i_4_9612, ((G_6857.am_.r().get(i_4_9612) + ((G_6857.WA_.r().get(i_4_9612) * sl_6866) * (D_6851 + (N_6853 * 0.7)))) + (G_6857.CB_.r().get(i_4_9612) * sl_6866)));;
            i_4_9612 = i_4_9612 + 1;
        }
        if (ecl_6886 > 0.0) {
            { let t16 = G_6857.am_.get(); let t17 = t16.get(0); let t18 = (t17 * (1.0 + (0.12 * ecl_6886))); t16.set(0, t18);  };
            { let t19 = G_6857.am_.get(); let t20 = t19.get(1); let t21 = (t20 * (1.0 - (0.12 * ecl_6886))); t19.set(1, t21);  };
            { let t22 = G_6857.am_.get(); let t23 = t22.get(2); let t24 = (t23 * (1.0 - (0.34 * ecl_6886))); t22.set(2, t24);  };
        }
        i_5_9613 = 0;;
        'l5: while (i_5_9613 < 3) {
            { let t25 = G_6857.am_.get(); let t26 = i_5_9613; let t27 = t25.get(t26); let t28 = (t27 + (f10_6877 * vg(&([0.12, 0.11, 0.16]), i_5_9613))); t25.set(t26, t28);  };
            i_5_9613 = i_5_9613 + 1;
        }
        G_6857.d[8].set(ecl_6886);;
        G_6857.d[9].set(ax_6882);;
        G_6857.d[10].set(bx_6884);;
        G_6857.d[3].set(IA_6891);;
        G_6857.d[4].set(IB_6892);;
        G_6857.d[11].set(f10_6877);;
        G_6857.d[12].set({ let t29 = S_6835.sf_.r().fx_.get(); if tr(t29) { t29 } else { 76.0 } });;
        G_6857.d[0].set(fog_6868);;
        G_6857.d[2].set(N_6853);;
        G_6857.d[5].set(U_6852);;
        G_6857.d[1].set(snow_6870);;
        G_6857.d[13].set(wet_6874);;
        G_6857.d[7].set(ice_6876);;
        G_6857.d[14].set(hail_6872);;
        G_6857.d[15].set(slu_6871);;
        G_6857.d[16].set(frz_6875);;
        G_6857.d[6].set(v_6854.get(10));;
        a_2_9624 = (U_6852 * m::max(sunv_6865, ((((0.55 * w_6849.get(10)) + (0.3 * w_6849.get(4))) + (0.25 * w_6849.get(3))) + (0.3 * sto_6867))));;
        G_6857.rw_.r().set(0, (0.75 * a_2_9624));;
        G_6857.rw_.r().set(1, (0.34 * a_2_9624));;
        G_6857.rw_.r().set(2, (0.08 * a_2_9624));;
        self.f_setc_960(&G_6857.sn_.get(), &self.f_mix_4(&cl_6860, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.75 * D_6851) + (0.35 * dark_6856))));
        if (N_6853 > 0.02) {
            self.f_setc_960(&G_6857.sn_.get(), &self.f_mix_4(&G_6857.sn_.get(), &Arr::of(vec![140.0, 168.0, 220.0]), (0.45 * N_6853)));
        }
        self.f_setc_960(&G_6857.icc_.get(), &self.f_mix_4(&G_6857.sn_.get(), &Arr::of(vec![200.0, 240.0, 255.0]), 0.6));
        self.f_setc_960(&G_6857.i1_.get(), &self.f_mix_4(&G_6857.sn_.get(), &S_6835.pc_.r().get(3), 0.34));
        self.f_setc_960(&G_6857.wh_.get(), &self.f_mix_4(&G_6857.sn_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5));
        self.f_setc_960(&G_6857.hs_.get(), &self.f_mix_4(&G_6857.sn_.get(), &Arr::of(vec![136.0, 164.0, 212.0]), 0.5));
        self.f_setc_960(&G_6857.s1_.get(), &self.f_mix_4(&G_6857.sn_.get(), &cb_6862, 0.28));
        self.f_setc_960(&G_6857.s2_.get(), &self.f_mix_4(&G_6857.sn_.get(), &S_6835.pc_.r().get(4), 0.55));
        self.f_setc_960(&G_6857.fw_.get(), &self.f_mix_4(&S_6835.pc_.r().get(3), &Arr::of(vec![255.0, 255.0, 255.0]), (0.62 - (0.22 * dark_6856))));
        self.f_setc_960(&G_6857.hz_.get(), &self.f_mix_4(&fa_6863, &cl_6860, 0.45));
        sk_6893 = S_6835.sk_.get();
        s2_6894 = S_6835.s2_.get();
        y_6845 = 0;;
        'l6: while (y_6845 < (27 + 2)) {
            a_3_9625 = (((i64f(m::floor(((y_6845 as f64) / 3.0))) * 3) as f64) / 26.0);;
            if (a_3_9625 < 0.5) {
                q_3_9642 = ct_6858.clone();;
                r_6847 = cm_6859.clone();;
                a_3_9625 = (a_3_9625 * 2.0);;
            } else {
                q_3_9642 = cm_6859.clone();;
                r_6847 = cl_6860.clone();;
                a_3_9625 = m::min(1.0, ((a_3_9625 * 2.0) - 1.0));;
            }
            j_3_9654 = (f10_6877 * 12.0);;
            i_6_9614 = 0;;
            'l7: while (i_6_9614 < 3) {
                x_6844 = (q_3_9642.get(i_6_9614) + ((r_6847.get(i_6_9614) - q_3_9642.get(i_6_9614)) * a_3_9625));;
                if (ecl_6886 > 0.0) {
                    x_6844 = (x_6844 + ((((vg(&self.g_ECL_6233, i_6_9614) * (0.8 + ((0.2 * (y_6845 as f64)) / 26.0))) - x_6844) * 0.42) * ecl_6886));;
                }
                sk_6893.set(((y_6845 * 3) + i_6_9614), m::min(255.0, (x_6844 + j_3_9654)));;
                i_6_9614 = i_6_9614 + 1;
            }
            if (U_6852 > 0.01) {
                a_4_9626 = ((y_6845 as f64) / 26.0);;
                s2_6894.set((y_6845 * 3), (34.0 + (100.0 * a_4_9626)));;
                s2_6894.set(((y_6845 * 3) + 1), (74.0 + (122.0 * a_4_9626)));;
                s2_6894.set(((y_6845 * 3) + 2), (132.0 + (84.0 * a_4_9626)));;
            }
            y_6845 = y_6845 + 1;
        }
        self.f_skyPx_938(&sk_6893, &s2_6894, ((U_6852 * m::min(1.0, (sunv_6865 + (0.25 * w_6849.get(10))))) * 0.85));
        a_5_9627 = ((self.f_val_963(&self.g_STV_6142, &w_6849) * (N_6853 + (0.3 * U_6852))) * (if tr(S_6835.sf_.r().on_.get()) { (1.0 - w_6849.get(10)) } else { 1.0 }));;
        if (a_5_9627 > 0.03) {
            i_7_9615 = 0;;
            'l8: while (i_7_9615 < S_6835.star_.r().len()) {
                q_4_9643 = S_6835.star_.r().get(i_7_9615);;
                self.f_px_20_0(q_4_9643.x_.get(), q_4_9643.y_.get(), &(if (q_4_9643.c_.get() > 0.7) { Arr::of(vec![255.0, 224.0, 176.0]) } else { Arr::of(vec![232.0, 244.0, 255.0]) }), (((a_5_9627 * (if ((q_4_9643.x_.get() < 62.0) && (q_4_9643.y_.get() < 18.0)) { 0.5 } else { 1.0 })) * q_4_9643.b_.get()) * (0.8 + (0.2 * m::sin(((t_6838 * 0.7) + q_4_9643.p_.get()))))));
                if (q_4_9643.big_.get() && (q_4_9643.x_.get() > 62.0)) {
                    self.f_px_20_0((q_4_9643.x_.get() + 1.0), q_4_9643.y_.get(), &Arr::of(vec![232.0, 244.0, 255.0]), (a_5_9627 * 0.5));
                }
                i_7_9615 = i_7_9615 + 1;
            }
        }
        if ((U_6852 > 0.02) && ((sunv_6865 + w_6849.get(10)) > 0.02)) {
            self.f_glow_620(70.0, 28.0, 36.0, &self.f_mix_4(&cl_6860, &Arr::of(vec![255.0, 176.0, 80.0]), 0.6), ((U_6852 * m::max(sunv_6865, (w_6849.get(10) * 0.6))) * 0.75));
        }
        a_6_9628 = ((fog_6868 * D_6851) * 0.6);;
        if (a_6_9628 > 0.02) {
            self.f_glow_620(ax_6882, ay_6883, 15.0, &Arr::of(vec![255.0, 208.0, 160.0]), a_6_9628);
            self.f_glow_620(bx_6884, by_6885, 8.0, &Arr::of(vec![232.0, 248.0, 255.0]), a_6_9628);
        }
        if (sunv_6865 > 0.02) {
            if (cp_6880 < 0.0) {
                self.f_small_973(bx_6884, by_6885, sunv_6865, D_6851, U_6852, N_6853);
                self.f_large_972(ax_6882, ay_6883, sunv_6865, D_6851, U_6852, N_6853);
            } else {
                self.f_large_972(ax_6882, ay_6883, sunv_6865, D_6851, U_6852, N_6853);
                self.f_small_973(bx_6884, by_6885, sunv_6865, D_6851, U_6852, N_6853);
            }
        }
        if ((sc_6848 < 4.0) || (sc_6848 == 4.0)) {
            a_7_9629 = (((S_6835.d[3].get() + 38.0) % 96.0) - 48.0);;
            self.f_glider_944(&S_6835, a_7_9629, &self.f_mix_4(&self.f_mix_4(&fa_6863, &cb_6862, 0.3), &cl_6860, 0.12), &self.f_mix_4(&fa_6863, &cl_6860, 0.4), ((if (sc_6848 == 4.0) { 0.55 } else { 0.9 }) * m::min(1.0, (S_6835.d[1].get() / 8.0))));
        }
        if (ov_6864 > 0.01) {
            {  let t30 = S_6835.d[6].get(); let t31 = (t30 + (dt_6837 * (1.2 + (k_6834.wf_.get() * 7.0)))); S_6835.d[6].set(t31);  };
            i_8_9616 = 0;;
            'l9: while (i_8_9616 < 5) {
                { let t32 = S_6835.lv_.get(); let t33 = i_8_9616; let t34 = self.f_mix_4(&cb_6862, &ca_6861, ((i_8_9616 as f64) / 4.0)); t32.set(t33, t34); };
                i_8_9616 = i_8_9616 + 1;
            }
            q_5_9644 = ((w_6849.get(3) + w_6849.get(5)) + 0.000001);;
            a_8_9630 = (w_6849.get(4) + w_6849.get(8));;
            r_3_9662 = ((w_6849.get(6) + w_6849.get(9)) + w_6849.get(11));;
            j_4_9655 = (((q_5_9644 + a_8_9630) + r_3_9662) + 0.000001);;
            self.f_overPx_939(&S_6835.oc_.get(), (q_5_9644 / j_4_9655), (a_8_9630 / j_4_9655), (r_3_9662 / j_4_9655), &S_6835.lv_.get(), (i32f(S_6835.d[6].get()) | i32i(0)), (m::min(1.0, (ov_6864 * 1.05)) * (1.0 - (0.6 * fog_6868))));
        }
        if (S_6835.d[4].get() > 0.0) {
            q_6_9645 = S_6835.cc_.get();;
            {  let t35 = self.f_mix_4(&ca_6861, &Arr::of(vec![255.0, 255.0, 255.0]), (D_6851 * 0.6)); q_6_9645.set(1, t35); };
            {  let t36 = self.f_mix_4(&ca_6861, &cb_6862, 0.42); q_6_9645.set(2, t36); };
            {  let t37 = self.f_mix_4(&cb_6862, &(if (D_6851 > 0.5) { Arr::of(vec![240.0, 184.0, 192.0]) } else { cl_6860.clone() }), 0.3); q_6_9645.set(3, t37); };
            if (U_6852 > 0.05) {
                {  let t38 = self.f_mix_4(&q_6_9645.get(2), &Arr::of(vec![192.0, 104.0, 140.0]), (U_6852 * 0.7)); q_6_9645.set(2, t38); };
                {  let t39 = self.f_mix_4(&q_6_9645.get(3), &Arr::of(vec![255.0, 156.0, 96.0]), (U_6852 * 0.75)); q_6_9645.set(3, t39); };
            }
            i_9_9617 = 2;;
            'l10: while (i_9_9617 >= 0) {
                if (S_6835.cx_.r().get(i_9_9617) < 128.0) {
                    self.f_cloudPx_943(&S_6835.cu_.r().get(i_9_9617), S_6835.cx_.r().get(i_9_9617), vg(&self.g_CY_6194, i_9_9617), &q_6_9645);
                }
                i_9_9617 = i_9_9617 - 1;
            }
        }
        if tr(S_6835.sf_.r().on_.get()) {
            q_7_9646 = S_6835.hw_.get();;
            q_7_9646.set(0, D_6851);;
            q_7_9646.set(1, U_6852);;
            q_7_9646.set(2, N_6853);;
            self.f_draw_610(&S_6835.sf_.get(), &self.g_fb_5, 128.0, 64.0, &q_7_9646, &Arr::<Arr<f64>>::of(vec![ct_6858.clone(), cm_6859.clone(), cl_6860.clone()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (sto_6867 > 0.01) {
            {  let t40 = S_6835.d[7].get(); let t41 = (t40 + (dt_6837 * 5.0)); S_6835.d[7].set(t41);  };
            q_8_9647 = S_6835.mc_.get();;
            q_8_9647.set(0, cb_6862.clone());;
            {  let t42 = self.f_mix_4(&cb_6862, &ca_6861, 0.35); q_8_9647.set(1, t42); };
            {  let t43 = self.f_mix_4(&cb_6862, &ca_6861, 0.62); q_8_9647.set(2, t43); };
            q_8_9647.set(3, ca_6861.clone());;
            {  let t44 = self.f_mix_4(&cb_6862, &cl_6860, 0.3); q_8_9647.set(4, t44); };
            self.f_massPx_940(&S_6835.oc_.r().get(0), &S_6835.nz_.get(), &q_8_9647, sto_6867, (i32f(S_6835.d[7].get()) | i32i(0)), 0);
        }
        {  let t45 = S_6835.d[8].get(); let t46 = (t45 + (dt_6837 * (((2.2 + (9.0 * w_6849.get(2))) + (18.0 * w_6849.get(11))) + (2.0 * w_6849.get(6))))); S_6835.d[8].set(t46);  };
        {  let t47 = S_6835.d[9].get(); let t48 = (t47 + (dt_6837 * ((13.0 + (9.0 * w_6849.get(6))) + (6.0 * w_6849.get(11))))); S_6835.d[9].set(t48);  };
        if (S_6835.d[9].get() > 7168.0) {
            {  let t49 = S_6835.d[9].get(); let t50 = (t49 - 7168.0); S_6835.d[9].set(t50);  };
        }
        stm_6895 = self.f_smooth01_150_3(sto_6867, 0.3, 1);
        j_5_9656 = (if (stm_6895 > 0.5) { 5.4 } else { 10.0 });;
        {  let t51 = S_6835.d[11].get(); let t52 = (t51 + dt_6837); S_6835.d[11].set(t52);  };
        if (((stm_6895 < 0.5) && !first_6836) && ((sp_6879 * S_6835.d[12].get()) < 0.0)) {
            S_6835.d[11].set(99.0);;
        }
        S_6835.d[12].set(sp_6879);;
        if (S_6835.d[11].get() > (j_5_9656 + ((2 * (if (stm_6895 > 0.5) { 0 } else { 1 })) as f64))) {
            S_6835.d[11].set(0.0);;
        }
        a_9_9631 = m::abs(sp_6879);;
        q_9_9648 = (1.0 - self.f_smooth01_150_4(a_9_9631, 0.1, 0.55));;
        S_6835.d[18].set((if first_6836 { q_9_9648 } else { (if (S_6835.d[11].get() < 0.2) { q_9_9648 } else { S_6835.d[18].get() }) }));;
        G_6857.d[17].set((m::max((0.35 + (0.65 * S_6835.d[18].get())), stm_6895) * (1.0 - (0.8 * m::max(m::max(slu_6871, w_6849.get(3)), (w_6849.get(10) * 0.7))))));;
        i_10_9618 = 0;;
        'l11: while (i_10_9618 < 5) {
            q_10_9649 = ((S_6835.d[11].get() - ((i_10_9618 as f64) * 1.35)) / (if (i_10_9618 < 2) { 1.3 } else { 1.7 }));;
            G_6857.tw_.r().set(i_10_9618, q_10_9649);;
            a_10_9632 = (self.f_smooth01_150_4(q_10_9649, 0.7, 1.1) * (1.0 - self.f_smooth01_150_4(q_10_9649, 1.5, 2.6)));;
            { let t53 = G_6857.fl_.get(); let t54 = i_10_9618; let t55 = ((self.f_val_963(&self.g_FLO_6147, &wg_6850) + ((a_10_9632 * G_6857.d[17].get()) * 0.75)) * (1.0 - slu_6871)); t53.set(t54, t55); };
            a_11_9633 = m::cos(((S_6835.d[3].get() * 1.05) - ((i_10_9618 as f64) * 0.85)));;
            G_6857.pul_.r().set(i_10_9618, (if (a_11_9633 > 0.0) { ((a_11_9633 * a_11_9633) * a_11_9633) } else { 0.0 }));;
            i_10_9618 = i_10_9618 + 1;
        }
        {  let t56 = self.f_val_963(&self.g_WAV_6148, &wg_6850); G_6857.d[18].set(t56); };
        self.f_setc_960(&G_6857.wl_.get(), &S_6835.pc_.r().get(3));
        self.f_setc_960(&G_6857.wd_.get(), &S_6835.pc_.r().get(4));
        self.f_setc_960(&G_6857.fo_.get(), &self.f_mix_4(&S_6835.pc_.r().get(3), &Arr::of(vec![255.0, 255.0, 255.0]), (0.55 - (0.2 * dark_6856))));
        G_6857.d[19].set(flood_6873);;
        {  let t57 = self.f_smooth01_150_4(v_6854.get(1), 0.1, 0.9); G_6857.d[20].set(t57); };
        G_6857.d[21].set(((N_6853 * (((0.62 - (0.25 * snow_6870)) - (0.2 * slu_6871)) + (0.12 * w_6849.get(10)))) + (U_6852 * 0.1)));;
        self.f_setc_960(&G_6857.rc_.get(), &self.f_mix_4(&self.f_mix_4(&fa_6863, &Arr::of(vec![160.0, 80.0, 112.0]), 0.35), &S_6835.pc_.r().get(4), 0.3));
        self.f_setc_960(&G_6857.rc_.get(), &Arr::<f64>::of(vec![(G_6857.rc_.r().get(0) * 0.82), (G_6857.rc_.r().get(1) * 0.8), (G_6857.rc_.r().get(2) * 0.84)]));
        G_6857.d[22].set(m::min(1.0, (((sunv_6865 * (((D_6851 * 0.85) * cgA_6889) + U_6852)) + ((night_6887 * 0.45) * sunv_6865)) + ((w_6849.get(10) * U_6852) * 0.6))));;
        G_6857.d[23].set(m::min(1.0, (sunv_6865 * (((((D_6851 * 0.95) * cgB_6890) * (1.0 - ecl_6886)) + (U_6852 * sgone_6888)) + (night_6887 * 0.7)))));;
        self.f_setc_960(&G_6857.gc_.get(), &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 212.0, 140.0]), &Arr::of(vec![255.0, 156.0, 76.0]), U_6852), &Arr::of(vec![255.0, 184.0, 160.0]), N_6853));
        self.f_setc_960(&G_6857.bc_.get(), &self.f_mix_4(&Arr::of(vec![244.0, 253.0, 255.0]), &Arr::of(vec![200.0, 228.0, 255.0]), N_6853));
        G_6857.d[24].set(((0.6 * (((((1.1 * w_6849.get(3)) + (0.7 * w_6849.get(10))) + (0.4 * w_6849.get(4))) + ((0.45 * N_6853) * (1.0 - w_6849.get(11)))) + (0.35 * w_6849.get(5)))) * (1.0 - G_6857.d[20].get())));;
        if (G_6857.d[24].get() > 0.65) {
            G_6857.d[24].set(0.65);;
        }
        pp_6896 = (S_6835.d[3].get() * 4.6);
        self.g_PG2_6230.set(S_6835.gn_.get());;
        self.g_PP_6231.set(pp_6896);;
        opn_6897 = (self.f_val_963(&self.g_OPN_6144, &w_6849) * ((1.0 - (0.1 * U_6852)) - (0.06 * N_6853)));
        drp_6898 = self.f_val_963(&self.g_DRP_6145, &w_6849);
        bnd_6899 = self.f_val_963(&self.g_BND_6146, &w_6849);
        wB_6900 = (self.f_smooth01_150_4(cp_6880, (-0.35), 0.35) * (1.0 - ecl_6886));
        one_6901 = m::min(1.0, (sl_6866 * 2.2));
        if (cgA_6889 < 0.5) {
            wB_6900 = m::max(wB_6900, (1.0 - cgA_6889));;
        }
        if (cgB_6890 < 0.5) {
            wB_6900 = (wB_6900 * (cgB_6890 * 2.0));;
        }
        if (dark_6856 > 0.5) {
            wB_6900 = 1.0;;
        }
        i_11_9619 = 0;;
        'l12: while (i_11_9619 < 5) {
            q_11_9650 = self.g_PLANT_6150.get(i_11_9619);;
            x_3_9665 = (ax_6882 + ((bx_6884 - ax_6882) * wB_6900));;
            a_12_9634 = (self.f_clamp_2_1(((x_3_9665 - q_11_9650.x_.get()) / 42.0), (-0.85), 0.85) * one_6901);;
            if first_6836 {
                S_6835.th_.r().set(i_11_9619, a_12_9634);;
                S_6835.op_.r().set(i_11_9619, opn_6897);;
                S_6835.dr_.r().set(i_11_9619, drp_6898);;
            }
            { let t58 = S_6835.th_.get(); let t59 = i_11_9619; let t60 = t58.get(t59); let t61 = (t60 + self.f_clamp_2_1((a_12_9634 - S_6835.th_.r().get(i_11_9619)), ((-0.2) * dt_6837), (0.2 * dt_6837))); t58.set(t59, t61);  };
            { let t62 = S_6835.op_.get(); let t63 = i_11_9619; let t64 = t62.get(t63); let t65 = (t64 + self.f_clamp_2_1((opn_6897 - S_6835.op_.r().get(i_11_9619)), ((-0.16) * dt_6837), (0.16 * dt_6837))); t62.set(t63, t65);  };
            { let t66 = S_6835.dr_.get(); let t67 = i_11_9619; let t68 = t66.get(t67); let t69 = (t68 + self.f_clamp_2_1((drp_6898 - S_6835.dr_.r().get(i_11_9619)), ((-0.2) * dt_6837), (0.2 * dt_6837))); t66.set(t67, t69);  };
            a_13_9635 = (bnd_6899 * ((0.62 + (0.24 * m::sin(((S_6835.d[3].get() * 1.5) - (q_11_9650.x_.get() * 0.05))))) + (0.14 * m::sin(((S_6835.d[3].get() * 2.7) - (q_11_9650.x_.get() * 0.09))))));;
            S_6835.wb_.r().set(i_11_9619, ((a_13_9635 * 0.8) + (0.025 * m::sin(((S_6835.d[3].get() * 0.7) + ((i_11_9619 * 2) as f64))))));;
            { let t70 = S_6835.da_.get(); let t71 = i_11_9619; let t72 = self.f_clamp_2_0(((ax_6882 - q_11_9650.x_.get()) / 12.0), (-1), 1); t70.set(t71, t72); };
            { let t73 = S_6835.db_.get(); let t74 = i_11_9619; let t75 = self.f_clamp_2_0(((bx_6884 - q_11_9650.x_.get()) / 12.0), (-1), 1); t73.set(t74, t75); };
            i_11_9619 = i_11_9619 + 1;
        }
        let _ = S_6835.A_.r().fill(0.0, f64::NAN, f64::NAN);
        let _ = S_6835.B_.r().fill(0.0, f64::NAN, f64::NAN);
        a_14_9636 = self.f_num3_616(&k_6834, 0.6, 0.72, 0.55);;
        if (IA_6891 > 0.03) {
            self.f_shadows_932(&S_6835, ax_6882, 0.036, a_14_9636, &S_6835.A_.get(), 0.94, 0);
        }
        if (IB_6892 > 0.03) {
            self.f_shadows_932(&S_6835, bx_6884, 0.036, a_14_9636, &S_6835.B_.get(), 0.94, 0);
        }
        if (G_6857.d[24].get() > 0.03) {
            let _ = S_6835.M_.r().fill(0.0, f64::NAN, f64::NAN);
            self.f_shadows_932(&S_6835, 0.0, 0.0, 0.62, &S_6835.M_.get(), 1.0, 1);
        }
        self.f_groundPx_933(&S_6835, &G_6857);
        self.f_farIsles_975(&S_6835, &self.f_mix_4(&fa_6863, &cl_6860, 0.34), &self.f_mix_4(&fa_6863, &cl_6860, 0.12), &self.f_mix_4(&fa_6863, &(if (D_6851 > 0.5) { Arr::of(vec![255.0, 240.0, 216.0]) } else { cl_6860.clone() }), 0.6));
        if (S_6835.rg_.r().len() != 0) {
            self.f_rings_946(&S_6835, dt_6837, &G_6857.fo_.get(), (1.0 - (0.7 * slu_6871)));
        }
        if (hail_6872 > 0.1) {
            self.f_floaters_958(&S_6835, hail_6872, &G_6857);
        }
        if (fog_6868 > 0.02) {
            y_2_9658 = 0;;
            'l13: while (y_2_9658 < 64) {
                S_6835.al_.r().set(y_2_9658, (fog_6868 * (if (y_2_9658 < 14) { 0.1 } else { (if (y_2_9658 < 28) { (0.1 + (((y_2_9658 - 14) as f64) * 0.05)) } else { (if (y_2_9658 < 44) { (0.8 - (((y_2_9658 - 28) as f64) * 0.036)) } else { 0.16 }) }) })));;
                y_2_9658 = y_2_9658 + 1;
            }
            self.f_mistPx_941(&S_6835.oc_.r().get(1), &G_6857.hz_.get(), &S_6835.al_.get(), 12, 52, (i32f((S_6835.d[3].get() * 3.0)) | i32i(0)));
        }
        if ((cgA_6889 < 1.0) || (cgB_6890 < 1.0)) {
            {  let t76 = G_6857.d[3].get(); let t77 = (t76 * cgA_6889); G_6857.d[3].set(t77);  };
            {  let t78 = G_6857.d[4].get(); let t79 = (t78 * cgB_6890); G_6857.d[4].set(t79);  };
        }
        r_4_9663 = G_6857.d[3].get();;
        if (U_6852 > 0.0) {
            {  let t80 = G_6857.d[3].get(); let t81 = (t80 + ((0.5 * U_6852) * m::max(sunv_6865, (w_6849.get(10) * 0.5)))); G_6857.d[3].set(t81);  };
        }
        q_12_9651 = G_6857.d[3].get();;
        G_6857.d[3].set(r_4_9663);;
        self.f_sailPx_937(&S_6835, 1, &G_6857);
        G_6857.d[3].set(q_12_9651);;
        self.f_plant_971(&S_6835, 0, &G_6857);
        self.f_plant_971(&S_6835, 1, &G_6857);
        G_6857.d[3].set(r_4_9663);;
        self.f_sailPx_937(&S_6835, 0, &G_6857);
        G_6857.d[3].set(q_12_9651);;
        self.f_plant_971(&S_6835, 2, &G_6857);
        if (fog_6868 > 0.02) {
            y_3_9659 = 0;;
            'l14: while (y_3_9659 < 64) {
                S_6835.al_.r().set(y_3_9659, (fog_6868 * (if (y_3_9659 < 26) { 0.0 } else { (if (y_3_9659 < 46) { (0.42 - (((y_3_9659 - 37).abs() as f64) * 0.03)) } else { 0.0 }) })));;
                y_3_9659 = y_3_9659 + 1;
            }
            self.f_mistPx_941(&S_6835.oc_.r().get(2), &self.f_mix_4(&G_6857.hz_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 * D_6851)), &S_6835.al_.get(), 26, 48, (i32f((S_6835.d[3].get() * 5.0)) | i32i(0)));
        }
        G_6857.d[3].set(r_4_9663);;
        self.f_sailPx_937(&S_6835, 2, &G_6857);
        self.f_sailPx_937(&S_6835, 3, &G_6857);
        self.f_sailPx_937(&S_6835, 4, &G_6857);
        self.f_slab_956(&S_6835, dt_6837, &G_6857, snow_6870);
        S_6835.d[13].set(m::max(0.0, (S_6835.d[13].get() - (dt_6837 / 40.0))));;
        { let t82 = S_6835.sb_.get(); let t83 = t82.get(2); let t84 = (t83 - dt_6837); t82.set(2, t84);  };
        if (S_6835.sb_.r().get(2) < 0.0) {
            S_6835.sb_.r().set(2, 44.0);;
            if ((fog_6868 < 0.3) && (slu_6871 < 0.3)) {
                S_6835.sb_.r().set(0, 0.0);;
            }
        }
        if (ice_6876 > 0.05) {
            self.f_icicles_955(&S_6835, ice_6876, &G_6857);
        }
        if ((wet_6874 > 0.3) && ((w_6849.get(6) > 0.02) || (w_6849.get(11) > 0.02))) {
            self.f_spouts_953(&S_6835, (m::min(1.0, (w_6849.get(6) + (0.6 * w_6849.get(11)))) * wet_6874), &G_6857.fw_.get());
        }
        G_6857.d[3].set(q_12_9651);;
        self.f_plant_971(&S_6835, 3, &G_6857);
        self.f_plant_971(&S_6835, 4, &G_6857);
        self.f_tipping_954(&S_6835, dt_6837, ((sc_6848 == 5.0) && (S_6835.d[1].get() > 6.0)), &G_6857.fw_.get());
        if (N_6853 > 0.05) {
            a_15_9637 = (N_6853 * (0.36 + (0.1 * m::sin((S_6835.d[3].get() * 1.05)))));;
            self.f_stem_924(&S_6835, 4, 1.0);
            self.f_glow_620(l_g_SP2_6173.get(0), (l_g_SP2_6173.get(1) - 6.0), 17.0, &Arr::of(vec![255.0, 112.0, 168.0]), a_15_9637);
            self.f_stem_924(&S_6835, 3, 0.7);
            self.f_glow_620(l_g_SP2_6173.get(0), l_g_SP2_6173.get(1), 12.0, &Arr::of(vec![88.0, 232.0, 168.0]), (a_15_9637 * 0.8));
        }
        if (stm_6895 > 0.02) {
            self.f_surf_976(&S_6835, stm_6895, &self.f_mix_4(&G_6857.fw_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.35 * D_6851) + 0.1)));
        }
        i_12_9620 = 0;;
        'l15: while (i_12_9620 < 2) {
            { let t85 = S_6835.sd_.get(); let t86 = i_12_9620; let t87 = t85.get(t86); let t88 = (t87 + (dt_6837 / 26.0)); t85.set(t86, t88);  };
            if (S_6835.sd_.r().get(i_12_9620) >= 1.0) {
                S_6835.sd_.r().set(i_12_9620, 0.0);;
                if ((((((snow_6870 < 0.3) && (slu_6871 < 0.3)) && (sc_6848 != 5.0)) && (sc_6848 != 6.0)) && (sc_6848 != 8.0)) && (sc_6848 != 9.0)) {
                    self.f_stem_924(&S_6835, (3 + i_12_9620), 1.0);
                    j_6_9657 = 0;;
                    'l16: while (j_6_9657 < 7) {
                        a_16_9638 = ((-0.2) - ((2.7 * (j_6_9657 as f64)) / 6.0));;
                        b_6843 = (7.0 + (9.0 * self.f_hsh_84_1(((j_6_9657 as f64) * 3.1))));;
                        let _ = S_6835.se_.get().push(Arr::<f64>::of(vec![l_g_SP2_6173.get(0), (l_g_SP2_6173.get(1) - 2.0), (m::cos(a_16_9638) * b_6843), (m::sin(a_16_9638) * b_6843), 1e-9, self.f_hsh_84_1((((j_6_9657 as f64) * 7.7) + (i_12_9620 as f64)))]));
                        j_6_9657 = j_6_9657 + 1;
                    }
                }
            }
            i_12_9620 = i_12_9620 + 1;
        }
        self.f_seedsTick_948(&S_6835, dt_6837, ((0.9 * w_6849.get(2)) + (1.3 * w_6849.get(11))), &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 248.0, 220.0]), &cl_6860, 0.2), &Arr::of(vec![184.0, 255.0, 224.0]), (N_6853 * 0.6)), 0);
        if (((v_6854.get(2) > 0.05) && (i64f(m::floor((S_6835.d[3].get() * 3.2))) != i64f(m::floor(((S_6835.d[3].get() - dt_6837) * 3.2))))) && (S_6835.se_.r().len() < 26)) {
            let _ = S_6835.se_.get().push(Arr::<f64>::of(vec![129.0, (10.0 + (34.0 * self.f_hsh_84_1(S_6835.d[3].get()))), -22.0, 1e-9, 1e-9, self.f_hsh_84_1((S_6835.d[3].get() * 3.0))]));
        } else {
            if (((S_6835.se_.r().len() < 5) && (sc_6848 < 5.0)) && (i64f(m::floor((S_6835.d[3].get() * 0.5))) != i64f(m::floor(((S_6835.d[3].get() - dt_6837) * 0.5))))) {
                let _ = S_6835.se_.get().push(Arr::<f64>::of(vec![129.0, (12.0 + (14.0 * self.f_hsh_84_1(S_6835.d[3].get()))), -4.0, 1e-9, 1e-9, self.f_hsh_84_1((S_6835.d[3].get() * 3.0))]));
            }
        }
        if ((w_6849.get(3) > 0.3) && (i64f(m::floor((S_6835.d[3].get() / 1.1))) != i64f(m::floor(((S_6835.d[3].get() - dt_6837) / 1.1))))) {
            q_13_9652 = self.g_SPG_6229.get((i64f(m::floor((S_6835.d[3].get() / 1.1))) % 6));;
            self.f_ring_945_4(&S_6835, q_13_9652[0], q_13_9652[1], 4.2, q_13_9652[2]);
        }
        self.f_setc_960(&G_6857.rn_.get(), &self.f_mix_4(&cl_6860, &Arr::of(vec![232.0, 248.0, 255.0]), (0.6 - (0.15 * N_6853))));
        n_6846 = 0.0;;
        i_13_9621 = 5;;
        'l17: while (i_13_9621 < 12) {
            n_6846 = (n_6846 + (self.g_NP_6143.get(i_13_9621) * (if ((i_13_9621 as f64) == sc_6848) { self.f_smooth01_150_0(S_6835.pr_.r().get(i_13_9621), 0, 1) } else { (S_6835.pr_.r().get(i_13_9621) * S_6835.pr_.r().get(i_13_9621)) })));;
            i_13_9621 = i_13_9621 + 1;
        }
        if ((n_6846 > 0.0) || tr(S_6835.d[5].get())) {
            a_17_9639 = (0.12 + (0.7 * w_6849.get(11)));;
            self.f_fallTick_950(&S_6835, (i32f(n_6846) | i32i(0)), dt_6837, &w_6849, first_6836, a_17_9639);
            if first_6836 {
                i_14_9622 = 0;;
                'l18: while (i_14_9622 < 40) {
                    self.f_fallTick_950(&S_6835, (i32f(n_6846) | i32i(0)), 0.05, &w_6849, false, a_17_9639);
                    i_14_9622 = i_14_9622 + 1;
                }
            }
            self.f_fallPx_951(&S_6835, &G_6857, &w_6849, a_17_9639);
            S_6835.d[5].set(0.0);;
            i_15_9623 = 0;;
            'l19: while (i_15_9623 < 200) {
                if tr(S_6835.pt_.r().at(i_15_9623).on_.get()) {
                    S_6835.d[5].set(1.0);;
                    break 'l19;
                }
                i_15_9623 = i_15_9623 + 1;
            }
        }
        a_18_9640 = m::max(m::max((0.7 * fog_6868), (0.55 * snow_6870)), ((0.3 * w_6849.get(5)) * 0.0));;
        if (a_18_9640 > 0.02) {
            y_4_9660 = 0;;
            'l20: while (y_4_9660 < 64) {
                S_6835.al_.r().set(y_4_9660, (a_18_9640 * (if (y_4_9660 < 40) { 0.0 } else { (0.3 * m::sin(((((y_4_9660 - 40) as f64) / 24.0) * 3.141592653589793))) })));;
                y_4_9660 = y_4_9660 + 1;
            }
            self.f_mistPx_941(&S_6835.oc_.r().get(2), &self.f_mix_4(&G_6857.hz_.get(), &G_6857.sn_.get(), 0.4), &S_6835.al_.get(), 40, 64, (i32f((S_6835.d[3].get() * 6.0)) | i32i(0)));
        }
        self.f_calm_977(&S_6835);
    }

    fn f___frame_979(&self, op_6957: f64, t_6958: f64, dt_6959: f64, tod_6960: Sym, wx_6961: Sym, wind_6962: f64, page_6963: Sym, haze_6964: f64, lights_6965: bool, k_6966: f64, tt_6967: f64, p_6968: f64) {
        let mut o_6969: R<S0> = <R<S0>>::u();
        let mut a_6970: R<S1> = <R<S1>>::u();
        let mut q_6971: R<S2> = <R<S2>>::u();
        let mut q_2_9674: R<S2> = <R<S2>>::u();
        let mut q_4_9676: R<S2> = <R<S2>>::u();
        let mut a_2_9677: R<S1> = <R<S1>>::u();
        let mut a_3_9678: R<S1> = <R<S1>>::u();
        let mut a_4_9679: R<S1> = <R<S1>>::u();
        if (op_6957 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), sp_twin3_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6969 = R::new(S0 { tod_: Cell::new(tod_6960), wx_: Cell::new(wx_6961), wind_: Cell::new(wind_6962), haze_: Cell::new(haze_6964), lights_: Cell::new(lights_6965), future_: Cell::new(wx_6961), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6963) });
        self.g___c_308.t_.set(t_6958);;
        self.g___c_308.dt_.set(dt_6959);;
        if (op_6957 == 1.0) {
            q_6971 = self.f_evCtx_154(&o_6969, &self.g___c_308);;
            a_6970 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6966)), t0_: Cell::new(t_6958), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6967), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6970.clone());;
            if (a_6970.d_.r().start_.get()).some() {
                self.call0((a_6970.d_.r().start_.get()), &a_6970.clone(), &q_6971.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6970.skip_.get());;
            self.g___dur_311.set(a_6970.dur_.get());;
            if a_6970.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6957 == 2.0) {
            a_2_9677 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9677.clone().some() {
                a_2_9677.tt_.set(tt_6967);;
                a_2_9677.p_.set(p_6968);;
                if (a_2_9677.d_.r().draw_.get()).some() {
                    q_2_9674 = self.f_evCtx_154(&o_6969, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9677.d_.r().draw_.get()), &a_2_9677.clone(), &q_2_9674.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6957 == 3.0) {
            a_3_9678 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9678.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9678.d_.r().end_.get()).some() {
                    q_4_9676 = self.f_evCtx_154(&o_6969, &self.g___c_308);;
                    self.call2((a_3_9678.d_.r().end_.get()), &a_3_9678.clone(), &q_4_9676.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9679 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9679.clone().some() {
            a_4_9679.tt_.set(tt_6967);;
            a_4_9679.p_.set(p_6968);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_968(&self.g___c_308, &o_6969);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_1(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_3(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7422: i64 = 0;
        let mut y_2_7423: i64 = 0;
        x_2_7422 = i64f(m::floor(x_1316));;
        y_2_7423 = i64f(m::floor(y_1317));;
        if ((((x_2_7422 < 0) || (y_2_7423 < 0)) || (x_2_7422 >= 128)) || (y_2_7423 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7423 * 128) + x_2_7422)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_1(x_2_7422, y_2_7423, &col_1318, a_1319);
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

    fn f_anon_967(&self, e_6831: &R<S1>) {
        self.f_meteor_648(&e_6831, 66, 4, 26, 12, &Arr::of(vec![216.0, 248.0, 255.0]));
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            967 => { self.f_anon_967(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
