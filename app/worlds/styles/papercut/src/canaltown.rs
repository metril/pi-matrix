// Converted from the JS world "canaltown" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("canaltown.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("shootingstar", 500.0, 4.0).night().ok(|q| (q.night && q.clear)),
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
    pc_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), pc_: Ld::ld(r) } } }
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
    wi_: Cell<f64>,
    H_: Cell<f64>,
    Ld_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    Gd_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    sno_: Cell<f64>,
    wd_: Cell<f64>,
    wt_: Cell<f64>,
    gst_: Cell<f64>,
    mv_: Cell<f64>,
    vt_: Cell<f64>,
    T_: Cell<f64>,
    ma_: Cell<f64>,
    mc_: Cell<f64>,
    lv_: Cell<f64>,
    chp_: Cell<f64>,
    rip_: Cell<f64>,
    rfl_: Cell<f64>,
    bp__: Cell<f64>,
    ice_: Cell<f64>,
    slu_: Cell<f64>,
    shu__: Cell<f64>,
    fr_: Cell<f64>,
    bh_: Cell<f64>,
    bw_: Cell<f64>,
    bl_: Cell<f64>,
    bo__: Cell<f64>,
    bv_: Cell<f64>,
    brk_: Cell<f64>,
    BX_: Cell<f64>,
    BY_: Cell<f64>,
    BZ_: Cell<f64>,
    dsc_: JC<Arr<f64>>,
    sun__: Cell<f64>,
    wet_: Cell<bool>,
    rbt_: Cell<f64>,
    sup_: Cell<f64>,
    mx__: Cell<f64>,
    W_: JC<Arr<f64>>,
    hy_: Cell<f64>,
    dy_: Cell<f64>,
    dx_: Cell<f64>,
    ring_: Cell<f64>,
    sfr_: JC<R<S22>>,
    icc_: Cell<[f64; 3]>,
    rs_: JC<Arr<R<S23>>>,
    sp2_: JC<Arr<R<S24>>>,
    fsh_: Cell<f64>,
    lf_: Cell<f64>,
    lfi_: Cell<f64>,
    lft_: Cell<f64>,
    rbv_: Cell<f64>,
    lamp_: Cell<f64>,
    wl_: JC<Arr<f64>>,
    hv_: JC<Ta<f32>>,
    hm_: JC<Ta<f32>>,
    M_: JC<R<S25>>,
    rnf_: Cell<f64>,
    rn_: JC<Arr<R<S26>>>,
    rg_: JC<Arr<Arr<f64>>>,
    snf_: Cell<f64>,
    fk2_: JC<Arr<R<S27>>>,
    hlf_: Cell<f64>,
    hs_: JC<Arr<R<S28>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S29>>>,
    k0_: JC<R<S12>>,
    bg_: Cell<f64>,
    base_: JC<Ta<u8>>,
    buf_: JC<Ta<u8>>,
    la_: Cell<f64>,
    cl_: Cell<f64>,
    st_: Cell<f64>,
    wr_: Cell<f64>,
    sn_: Cell<f64>,
    dr_: Cell<f64>,
    cx_: Cell<f64>,
    wv_: Cell<f64>,
    hz_: Cell<f64>,
    bo_: Cell<f64>,
    bt_: Cell<f64>,
    bi_: Cell<f64>,
    bp_: Cell<[f64; 2]>,
    sp_: JC<Arr<R<S20>>>,
    rf_: Cell<f64>,
    fk_: JC<Arr<R<S21>>>,
    page_: Cell<Sym>,
    wy_: Cell<bool>,
    W1_: JC<Arr<f64>>,
    e2_: Cell<f64>,
    e3_: Cell<f64>,
    k_: JC<R<S12>>,
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { wi_: Ld::ld(r), H_: Ld::ld(r), Ld_: Ld::ld(r), P_: Ld::ld(r), Gd_: Ld::ld(r), G_: Ld::ld(r), sno_: Ld::ld(r), wd_: Ld::ld(r), wt_: Ld::ld(r), gst_: Ld::ld(r), mv_: Ld::ld(r), vt_: Ld::ld(r), T_: Ld::ld(r), ma_: Ld::ld(r), mc_: Ld::ld(r), lv_: Ld::ld(r), chp_: Ld::ld(r), rip_: Ld::ld(r), rfl_: Ld::ld(r), bp__: Ld::ld(r), ice_: Ld::ld(r), slu_: Ld::ld(r), shu__: Ld::ld(r), fr_: Ld::ld(r), bh_: Ld::ld(r), bw_: Ld::ld(r), bl_: Ld::ld(r), bo__: Ld::ld(r), bv_: Ld::ld(r), brk_: Ld::ld(r), BX_: Ld::ld(r), BY_: Ld::ld(r), BZ_: Ld::ld(r), dsc_: Ld::ld(r), sun__: Ld::ld(r), wet_: Ld::ld(r), rbt_: Ld::ld(r), sup_: Ld::ld(r), mx__: Ld::ld(r), W_: Ld::ld(r), hy_: Ld::ld(r), dy_: Ld::ld(r), dx_: Ld::ld(r), ring_: Ld::ld(r), sfr_: Ld::ld(r), icc_: Ld::ld(r), rs_: Ld::ld(r), sp2_: Ld::ld(r), fsh_: Ld::ld(r), lf_: Ld::ld(r), lfi_: Ld::ld(r), lft_: Ld::ld(r), rbv_: Ld::ld(r), lamp_: Ld::ld(r), wl_: Ld::ld(r), hv_: Ld::ld(r), hm_: Ld::ld(r), M_: Ld::ld(r), rnf_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), snf_: Ld::ld(r), fk2_: Ld::ld(r), hlf_: Ld::ld(r), hs_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), k0_: Ld::ld(r), bg_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S52>>,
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
    w3_: Cell<[f64; 3]>,
    dt_: Cell<f64>,
    wf_: Cell<f64>,
    sa_: Cell<f64>,
    t_: Cell<f64>,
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
    la_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w3_: Ld::ld(r), dt_: Ld::ld(r), wf_: Ld::ld(r), sa_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), la_: Ld::ld(r) } } }
pub struct S13 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: JC<Arr<f64>>,
    v_: JC<Arr<f64>>,
    sq_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r), v_: Ld::ld(r), sq_: Ld::ld(r) } } }
pub struct S14 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: JC<Arr<f64>>,
    _3_: JC<Arr<f64>>,
    _4_: JC<R<S15>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S15 {
    g_: Cell<f64>,
    nr_: Cell<f64>,
    nc_: Cell<f64>,
    ns_: Cell<f64>,
    lm_: JC<Arr<Arr<f64>>>,
    off_: JC<Arr<Arr<f64>>>,
    bank_: Cell<f64>,
    blt_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { g_: Ld::ld(r), nr_: Ld::ld(r), nc_: Ld::ld(r), ns_: Ld::ld(r), lm_: Ld::ld(r), off_: Ld::ld(r), bank_: Ld::ld(r), blt_: Ld::ld(r), e_: Ld::ld(r) } } }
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
    id_: Cell<Sym>,
    noBank_: Cell<bool>,
    ownWx_: Cell<bool>,
    ud_: Cell<f64>,
    name_: Cell<Sym>,
    how_: Cell<Sym>,
    mats_: JC<R<S37>>,
    pal_: JC<R<S38>>,
    gl_: JC<R<S35>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S54>>>,
    bolts_: JC<Arr<[f64; 2]>>,
    glow_: JC<R<S13>>,
    wo_: JC<Arr<f64>>,
    wc_: JC<Arr<f64>>,
    wm_: Cell<f64>,
    wk_: Cell<f64>,
    wn_: JC<Arr<f64>>,
    wf_: Cell<f64>,
    bk_: Cell<[f64; 3]>,
    hg_: Cell<f64>,
    spl_: JC<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { id_: Ld::ld(r), noBank_: Ld::ld(r), ownWx_: Ld::ld(r), ud_: Ld::ld(r), name_: Ld::ld(r), how_: Ld::ld(r), mats_: Ld::ld(r), pal_: Ld::ld(r), gl_: Ld::ld(r), sh_: Ld::ld(r), rc_: Ld::ld(r), build_: Ld::ld(r), init_: Ld::ld(r), dyn__: Ld::ld(r), post_: Ld::ld(r), ev_: Ld::ld(r), bolts_: Ld::ld(r), glow_: Ld::ld(r), wo_: Ld::ld(r), wc_: Ld::ld(r), wm_: Ld::ld(r), wk_: Ld::ld(r), wn_: Ld::ld(r), wf_: Ld::ld(r), bk_: Ld::ld(r), hg_: Ld::ld(r), spl_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    w_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S21 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { x_: Ld::ld(r), y_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S22 {
    m_: JC<R<S49>>,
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S23 {
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    c_: JC<Arr<f64>>,
    g_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S25 {
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 pav pal qe win wat wih lmg clk hwn cl3 cl1 cl2 ov1 ov2 brs brd brw chn bem bes bh2 bh1 sa2 sa1 sd2 sd1 bst bcb bcr bwn bms lee rop hh hhs hc hcs hr hwf dr2 hp tub lef tu1 tu2 tu3 din dit dii clh gold crn shu f1 fr fw mld ml mlc mlg mlw ch chd cht cho chr chl chi cht2 tr trs dr1 dr3 qws qw brk lmp bik bif pst psw th1 th2 th3 th4 th5 f2 f3 f4 f5 slc slk pip h1 h1d h2 h2d h3 h3d h4 h4d h5 h5d h6 h6d h7 h7d h2b h2bd um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 122],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 122] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(143), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(141), Sym(140), Sym(142), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 151 => Some(5), 152 => Some(6), 153 => Some(7), 143 => Some(8), 154 => Some(9), 155 => Some(10), 156 => Some(11), 157 => Some(12), 158 => Some(13), 159 => Some(14), 160 => Some(15), 161 => Some(16), 162 => Some(17), 163 => Some(18), 164 => Some(19), 165 => Some(20), 166 => Some(21), 167 => Some(22), 168 => Some(23), 169 => Some(24), 170 => Some(25), 171 => Some(26), 172 => Some(27), 173 => Some(28), 174 => Some(29), 175 => Some(30), 176 => Some(31), 177 => Some(32), 178 => Some(33), 179 => Some(34), 180 => Some(35), 181 => Some(36), 182 => Some(37), 183 => Some(38), 184 => Some(39), 185 => Some(40), 186 => Some(41), 187 => Some(42), 188 => Some(43), 189 => Some(44), 190 => Some(45), 191 => Some(46), 192 => Some(47), 193 => Some(48), 194 => Some(49), 195 => Some(50), 196 => Some(51), 197 => Some(52), 198 => Some(53), 199 => Some(54), 200 => Some(55), 201 => Some(56), 202 => Some(57), 203 => Some(58), 204 => Some(59), 205 => Some(60), 206 => Some(61), 207 => Some(62), 208 => Some(63), 209 => Some(64), 210 => Some(65), 211 => Some(66), 212 => Some(67), 213 => Some(68), 214 => Some(69), 215 => Some(70), 216 => Some(71), 217 => Some(72), 218 => Some(73), 219 => Some(74), 220 => Some(75), 221 => Some(76), 222 => Some(77), 223 => Some(78), 224 => Some(79), 225 => Some(80), 226 => Some(81), 227 => Some(82), 228 => Some(83), 229 => Some(84), 230 => Some(85), 231 => Some(86), 232 => Some(87), 233 => Some(88), 234 => Some(89), 235 => Some(90), 236 => Some(91), 141 => Some(92), 140 => Some(93), 142 => Some(94), 237 => Some(95), 238 => Some(96), 239 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), 260 => Some(118), 261 => Some(119), 262 => Some(120), 263 => Some(121), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S27 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S28 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S29 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { x_: Ld::ld(r), y_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<Sym>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S31 {
    x_: Cell<f64>,
    w_: Cell<f64>,
    P_: JC<Arr<f64>>,
    c_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { x_: Ld::ld(r), w_: Ld::ld(r), P_: Ld::ld(r), c_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S32 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<Sym>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S33 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<Sym>,
    _5_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S34 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> f64 { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S36>>; 12],
    x: Extra<R<S36>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 12] = [Sym(136), Sym(294), Sym(133), Sym(135), Sym(134), Sym(295), Sym(296), Sym(297), Sym(137), Sym(138), Sym(139), Sym(298)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 294 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 295 => Some(5), 296 => Some(6), 297 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 298 => Some(11), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> R<S36> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S36>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S37 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 f1 f2 f3 f4 f5 fr fw ml mld mlc mlg mlw slc slk ch chd cht chr chl cho clk clh gold tr trs win wih dr1 dr2 dr3 shu pip crn chi cht2 pav pal qe qw qws wat brk brs brd brw bem bes chn lmp lmg bik bif tub lef tu1 tu2 tu3 pst psw din dit dii bh1 bh2 bst bcb bcr bwn bms sa1 sd1 sa2 sd2 lee rop hh hhs hc hcs hr hwn hwf hp h1 h1d h2 h2d h3 h3d h4 h4d h5 h5d h6 h6d h7 h7d h2b h2bd um1 um2 um3 pp
    d: [JC<R<S14>>; 118],
    x: Extra<R<S14>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 118] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(159), Sym(160), Sym(161), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(163), Sym(162), Sym(203), Sym(236), Sym(141), Sym(140), Sym(142), Sym(204), Sym(205), Sym(207), Sym(206), Sym(208), Sym(209), Sym(210), Sym(237), Sym(238), Sym(211), Sym(212), Sym(213), Sym(215), Sym(216), Sym(214), Sym(157), Sym(199), Sym(200), Sym(219), Sym(220), Sym(143), Sym(155), Sym(221), Sym(189), Sym(222), Sym(202), Sym(239), Sym(201), Sym(217), Sym(218), Sym(151), Sym(152), Sym(153), Sym(224), Sym(223), Sym(154), Sym(225), Sym(164), Sym(165), Sym(166), Sym(168), Sym(169), Sym(167), Sym(226), Sym(156), Sym(227), Sym(228), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(229), Sym(230), Sym(196), Sym(197), Sym(198), Sym(171), Sym(170), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(173), Sym(175), Sym(172), Sym(174), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(158), Sym(188), Sym(190), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 159 => Some(5), 160 => Some(6), 161 => Some(7), 231 => Some(8), 232 => Some(9), 233 => Some(10), 234 => Some(11), 235 => Some(12), 163 => Some(13), 162 => Some(14), 203 => Some(15), 236 => Some(16), 141 => Some(17), 140 => Some(18), 142 => Some(19), 204 => Some(20), 205 => Some(21), 207 => Some(22), 206 => Some(23), 208 => Some(24), 209 => Some(25), 210 => Some(26), 237 => Some(27), 238 => Some(28), 211 => Some(29), 212 => Some(30), 213 => Some(31), 215 => Some(32), 216 => Some(33), 214 => Some(34), 157 => Some(35), 199 => Some(36), 200 => Some(37), 219 => Some(38), 220 => Some(39), 143 => Some(40), 155 => Some(41), 221 => Some(42), 189 => Some(43), 222 => Some(44), 202 => Some(45), 239 => Some(46), 201 => Some(47), 217 => Some(48), 218 => Some(49), 151 => Some(50), 152 => Some(51), 153 => Some(52), 224 => Some(53), 223 => Some(54), 154 => Some(55), 225 => Some(56), 164 => Some(57), 165 => Some(58), 166 => Some(59), 168 => Some(60), 169 => Some(61), 167 => Some(62), 226 => Some(63), 156 => Some(64), 227 => Some(65), 228 => Some(66), 191 => Some(67), 192 => Some(68), 193 => Some(69), 194 => Some(70), 195 => Some(71), 229 => Some(72), 230 => Some(73), 196 => Some(74), 197 => Some(75), 198 => Some(76), 171 => Some(77), 170 => Some(78), 176 => Some(79), 177 => Some(80), 178 => Some(81), 179 => Some(82), 180 => Some(83), 173 => Some(84), 175 => Some(85), 172 => Some(86), 174 => Some(87), 181 => Some(88), 182 => Some(89), 183 => Some(90), 184 => Some(91), 185 => Some(92), 186 => Some(93), 187 => Some(94), 158 => Some(95), 188 => Some(96), 190 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S39>>; 12],
    x: Extra<R<S39>>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 12] = [Sym(136), Sym(294), Sym(133), Sym(135), Sym(134), Sym(295), Sym(296), Sym(297), Sym(137), Sym(138), Sym(139), Sym(298)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 294 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 295 => Some(5), 296 => Some(6), 297 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 298 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> R<S39> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S39>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl3 cl2 ov1 ov2 th1 th2 th3 th4 th5 f1 f2 wat f3 f4 f5 fr fw ml mld mlc mlg mlw slc slk ch chd cht chr chl cho clk clh gold tr trs win wih dr1 dr2 dr3 shu pip crn chi cht2 pav pal qe qw qws brk brs brd brw bem bes chn lmp lmg bik bif tub lef tu1 tu2 tu3 pst psw din dit dii bh1 bh2 bst bcb bcr bwn bms sa1 sd1 sa2 sd2 lee rop hh hhs hc hcs hr hwn hwf hp h1 h1d h2 h2d h3 h3d h4 h4d h5 h5d h6 h6d h7 h7d h2b h2bd
    d: [JC<Arr<Arr<f64>>>; 114],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 114] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(160), Sym(159), Sym(161), Sym(162), Sym(163), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(203), Sym(236), Sym(154), Sym(141), Sym(140), Sym(142), Sym(204), Sym(205), Sym(207), Sym(206), Sym(208), Sym(209), Sym(210), Sym(237), Sym(238), Sym(211), Sym(212), Sym(213), Sym(215), Sym(216), Sym(214), Sym(157), Sym(199), Sym(200), Sym(219), Sym(220), Sym(143), Sym(155), Sym(221), Sym(189), Sym(222), Sym(202), Sym(239), Sym(201), Sym(217), Sym(218), Sym(151), Sym(152), Sym(153), Sym(224), Sym(223), Sym(225), Sym(164), Sym(165), Sym(166), Sym(168), Sym(169), Sym(167), Sym(226), Sym(156), Sym(227), Sym(228), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(229), Sym(230), Sym(196), Sym(197), Sym(198), Sym(171), Sym(170), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(173), Sym(175), Sym(172), Sym(174), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(158), Sym(188), Sym(190), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 160 => Some(5), 159 => Some(6), 161 => Some(7), 162 => Some(8), 163 => Some(9), 231 => Some(10), 232 => Some(11), 233 => Some(12), 234 => Some(13), 235 => Some(14), 203 => Some(15), 236 => Some(16), 154 => Some(17), 141 => Some(18), 140 => Some(19), 142 => Some(20), 204 => Some(21), 205 => Some(22), 207 => Some(23), 206 => Some(24), 208 => Some(25), 209 => Some(26), 210 => Some(27), 237 => Some(28), 238 => Some(29), 211 => Some(30), 212 => Some(31), 213 => Some(32), 215 => Some(33), 216 => Some(34), 214 => Some(35), 157 => Some(36), 199 => Some(37), 200 => Some(38), 219 => Some(39), 220 => Some(40), 143 => Some(41), 155 => Some(42), 221 => Some(43), 189 => Some(44), 222 => Some(45), 202 => Some(46), 239 => Some(47), 201 => Some(48), 217 => Some(49), 218 => Some(50), 151 => Some(51), 152 => Some(52), 153 => Some(53), 224 => Some(54), 223 => Some(55), 225 => Some(56), 164 => Some(57), 165 => Some(58), 166 => Some(59), 168 => Some(60), 169 => Some(61), 167 => Some(62), 226 => Some(63), 156 => Some(64), 227 => Some(65), 228 => Some(66), 191 => Some(67), 192 => Some(68), 193 => Some(69), 194 => Some(70), 195 => Some(71), 229 => Some(72), 230 => Some(73), 196 => Some(74), 197 => Some(75), 198 => Some(76), 171 => Some(77), 170 => Some(78), 176 => Some(79), 177 => Some(80), 178 => Some(81), 179 => Some(82), 180 => Some(83), 173 => Some(84), 175 => Some(85), 172 => Some(86), 174 => Some(87), 181 => Some(88), 182 => Some(89), 183 => Some(90), 184 => Some(91), 185 => Some(92), 186 => Some(93), 187 => Some(94), 158 => Some(95), 188 => Some(96), 190 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<R<S41>>,
    _6_: JC<R<S42>>,
    _7_: JC<R<S43>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S41 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S42 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S43 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S44 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 f1 f2 f3 f4 f5 fr fw ml mld mlc mlg mlw slc slk ch chd cht chr chl cho clk clh gold tr trs win wih dr1 dr2 dr3 shu pip crn chi cht2 pav pal qe qw qws wat brk brs brd brw bem bes chn lmp lmg bik bif tub lef tu1 tu2 tu3 pst psw din dit dii bh1 bh2 bst bcb bcr bwn bms sa1 sd1 sa2 sd2 lee rop hh hhs hc hcs hr hwn hwf hp h1 h1d h2 h2d h3 h3d h4 h4d h5 h5d h6 h6d h7 h7d h2b h2bd
    d: [JC<R<S53>>; 114],
    x: Extra<R<S53>>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 114] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(159), Sym(160), Sym(161), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(163), Sym(162), Sym(203), Sym(236), Sym(141), Sym(140), Sym(142), Sym(204), Sym(205), Sym(207), Sym(206), Sym(208), Sym(209), Sym(210), Sym(237), Sym(238), Sym(211), Sym(212), Sym(213), Sym(215), Sym(216), Sym(214), Sym(157), Sym(199), Sym(200), Sym(219), Sym(220), Sym(143), Sym(155), Sym(221), Sym(189), Sym(222), Sym(202), Sym(239), Sym(201), Sym(217), Sym(218), Sym(151), Sym(152), Sym(153), Sym(224), Sym(223), Sym(154), Sym(225), Sym(164), Sym(165), Sym(166), Sym(168), Sym(169), Sym(167), Sym(226), Sym(156), Sym(227), Sym(228), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(229), Sym(230), Sym(196), Sym(197), Sym(198), Sym(171), Sym(170), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(173), Sym(175), Sym(172), Sym(174), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(158), Sym(188), Sym(190), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 159 => Some(5), 160 => Some(6), 161 => Some(7), 231 => Some(8), 232 => Some(9), 233 => Some(10), 234 => Some(11), 235 => Some(12), 163 => Some(13), 162 => Some(14), 203 => Some(15), 236 => Some(16), 141 => Some(17), 140 => Some(18), 142 => Some(19), 204 => Some(20), 205 => Some(21), 207 => Some(22), 206 => Some(23), 208 => Some(24), 209 => Some(25), 210 => Some(26), 237 => Some(27), 238 => Some(28), 211 => Some(29), 212 => Some(30), 213 => Some(31), 215 => Some(32), 216 => Some(33), 214 => Some(34), 157 => Some(35), 199 => Some(36), 200 => Some(37), 219 => Some(38), 220 => Some(39), 143 => Some(40), 155 => Some(41), 221 => Some(42), 189 => Some(43), 222 => Some(44), 202 => Some(45), 239 => Some(46), 201 => Some(47), 217 => Some(48), 218 => Some(49), 151 => Some(50), 152 => Some(51), 153 => Some(52), 224 => Some(53), 223 => Some(54), 154 => Some(55), 225 => Some(56), 164 => Some(57), 165 => Some(58), 166 => Some(59), 168 => Some(60), 169 => Some(61), 167 => Some(62), 226 => Some(63), 156 => Some(64), 227 => Some(65), 228 => Some(66), 191 => Some(67), 192 => Some(68), 193 => Some(69), 194 => Some(70), 195 => Some(71), 229 => Some(72), 230 => Some(73), 196 => Some(74), 197 => Some(75), 198 => Some(76), 171 => Some(77), 170 => Some(78), 176 => Some(79), 177 => Some(80), 178 => Some(81), 179 => Some(82), 180 => Some(83), 173 => Some(84), 175 => Some(85), 172 => Some(86), 174 => Some(87), 181 => Some(88), 182 => Some(89), 183 => Some(90), 184 => Some(91), 185 => Some(92), 186 => Some(93), 187 => Some(94), 158 => Some(95), 188 => Some(96), 190 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> R<S53> { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S53>) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 f1 f2 f3 f4 f5 fr fw ml mld mlc mlg mlw slc slk ch chd cht chr chl cho clk clh gold tr trs win wih dr1 dr2 dr3 shu pip crn chi cht2 pav pal qe qw qws wat brk brs brd brw bem bes chn lmp lmg bik bif tub lef tu1 tu2 tu3 pst psw din dit dii bh1 bh2 bst bcb bcr bwn bms sa1 sd1 sa2 sd2 lee rop hh hhs hc hcs hr hwn hwf hp h1 h1d h2 h2d h3 h3d h4 h4d h5 h5d h6 h6d h7 h7d h2b h2bd
    d: [Cell<f64>; 114],
    x: Extra<f64>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 114] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(159), Sym(160), Sym(161), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(163), Sym(162), Sym(203), Sym(236), Sym(141), Sym(140), Sym(142), Sym(204), Sym(205), Sym(207), Sym(206), Sym(208), Sym(209), Sym(210), Sym(237), Sym(238), Sym(211), Sym(212), Sym(213), Sym(215), Sym(216), Sym(214), Sym(157), Sym(199), Sym(200), Sym(219), Sym(220), Sym(143), Sym(155), Sym(221), Sym(189), Sym(222), Sym(202), Sym(239), Sym(201), Sym(217), Sym(218), Sym(151), Sym(152), Sym(153), Sym(224), Sym(223), Sym(154), Sym(225), Sym(164), Sym(165), Sym(166), Sym(168), Sym(169), Sym(167), Sym(226), Sym(156), Sym(227), Sym(228), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(229), Sym(230), Sym(196), Sym(197), Sym(198), Sym(171), Sym(170), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(173), Sym(175), Sym(172), Sym(174), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(158), Sym(188), Sym(190), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 159 => Some(5), 160 => Some(6), 161 => Some(7), 231 => Some(8), 232 => Some(9), 233 => Some(10), 234 => Some(11), 235 => Some(12), 163 => Some(13), 162 => Some(14), 203 => Some(15), 236 => Some(16), 141 => Some(17), 140 => Some(18), 142 => Some(19), 204 => Some(20), 205 => Some(21), 207 => Some(22), 206 => Some(23), 208 => Some(24), 209 => Some(25), 210 => Some(26), 237 => Some(27), 238 => Some(28), 211 => Some(29), 212 => Some(30), 213 => Some(31), 215 => Some(32), 216 => Some(33), 214 => Some(34), 157 => Some(35), 199 => Some(36), 200 => Some(37), 219 => Some(38), 220 => Some(39), 143 => Some(40), 155 => Some(41), 221 => Some(42), 189 => Some(43), 222 => Some(44), 202 => Some(45), 239 => Some(46), 201 => Some(47), 217 => Some(48), 218 => Some(49), 151 => Some(50), 152 => Some(51), 153 => Some(52), 224 => Some(53), 223 => Some(54), 154 => Some(55), 225 => Some(56), 164 => Some(57), 165 => Some(58), 166 => Some(59), 168 => Some(60), 169 => Some(61), 167 => Some(62), 226 => Some(63), 156 => Some(64), 227 => Some(65), 228 => Some(66), 191 => Some(67), 192 => Some(68), 193 => Some(69), 194 => Some(70), 195 => Some(71), 229 => Some(72), 230 => Some(73), 196 => Some(74), 197 => Some(75), 198 => Some(76), 171 => Some(77), 170 => Some(78), 176 => Some(79), 177 => Some(80), 178 => Some(81), 179 => Some(82), 180 => Some(83), 173 => Some(84), 175 => Some(85), 172 => Some(86), 174 => Some(87), 181 => Some(88), 182 => Some(89), 183 => Some(90), 184 => Some(91), 185 => Some(92), 186 => Some(93), 187 => Some(94), 158 => Some(95), 188 => Some(96), 190 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> f64 { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S47>>>; 12],
    x: Extra<Arr<R<S47>>>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S46: [Sym; 12] = [Sym(136), Sym(296), Sym(295), Sym(294), Sym(297), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(298), Sym(134)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 296 => Some(1), 295 => Some(2), 294 => Some(3), 297 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 298 => Some(10), 134 => Some(11), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> Arr<R<S47>> { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S47>>) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
    /// s g b k w c1 c2 c3 c4 c5
    d: [JC<Arr<f64>>; 10],
    x: Extra<Arr<f64>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), o_: Ld::ld(r) } } }
static K_S47: [Sym; 10] = [Sym(117), Sym(105), Sym(100), Sym(109), Sym(121), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 109 => Some(3), 121 => Some(4), 301 => Some(5), 302 => Some(6), 303 => Some(7), 304 => Some(8), 305 => Some(9), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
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
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S49 {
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
    en_: JC<Arr<R<S50>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S50 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S51 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<Arr<f64>>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S52 {
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 {  } } }
pub struct S53 {
    _0_: Cell<f64>,
    _1_: Cell<[f64; 3]>,
    _2_: Cell<Sym>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S54 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_B_4029: JC<Ta<u8>>,
    g_DD_4030: JC<Ta<f32>>,
    g_CE_4049: Arr<Ta<f32>>,
    g_WXN_4055: Arr<Sym>,
    g_PLAB_4057: JC<NMap<Arr<[f64; 3]>>>,
    g_PKEY_4058: Cell<f64>,
    g_TORN_4101: Ta<f32>,
    g_EDGE_4114: JC<Arr<[f64; 2]>>,
    g_SC_5740: R<S46>,
    g_MILL_5742: Arr<f64>,
    g_CLOTH_5743: Arr<f64>,
    g_LEVEL_5744: Arr<f64>,
    g_CHOP_5745: Arr<f64>,
    g_RIP_5746: Arr<f64>,
    g_REFL_5747: Arr<f64>,
    g_RUN_5748: Arr<f64>,
    g_HOIST_5749: Arr<f64>,
    g_WET_5750: R<S34>,
    g_PAP_5752: R<S44>,
    g_pal_5756: R<S38>,
    g_DEP_5758: R<S45>,
    g_HOUSES_5759: Arr<R<S33>>,
    g_WINS_5760: JC<Arr<R<S30>>>,
    g_SPOUT_5761: JC<Arr<[f64; 2]>>,
    g_DRY_5762: JC<Ta<u8>>,
    g_TOPY_5763: Ta<f32>,
    g_SNH_5764: JC<Arr<R<S31>>>,
    g_PTH_5774: Arr<[f64; 2]>,
    g_WT_5778: Ta<f32>,
    g_ML_5779: Ta<f32>,
    g_CR_5780: Arr<Ta<f32>>,
    g_CY_5781: [f64; 5],
    g_CA_5782: [f64; 5],
    g_CL_5783: [f64; 5],
    g_CV_5784: [f64; 5],
    g_BMT_5789: Arr<Sym>,
    g_BDZ_5790: Arr<f64>,
    g_OVC_5798: NMap<Arr<[f64; 6]>>,
    g_CLOUDS_5799: Arr<R<S40>>,
    g_EDGE__5801: JC<Arr<[f64; 2]>>,
    g_LGE_5802: Arr<[f64; 2]>,
    g_SKYM_5804: JC<Ta<u8>>,
    g_CAP_5805: JC<Ta<u8>>,
    g_GND_5807: JC<Ta<u8>>,
    g_FGA_5809: Ta<f32>,
    g_FGS_5810: Ta<f32>,
    g_OBJ_5811: JC<Ta<u8>>,
    g_ICE_5812: [f64; 3],
    g_WHT_5814: [f64; 3],
    g_STC_5815: [f64; 3],
    g_SHT_5822: Ta<f32>,
    g_FLA_5824: Arr<[f64; 4]>,
    g_SKYMASK_5825: Ta<u8>,
    g_W1C_5828: [f64; 3],
    g_W3C_5829: [f64; 3],
    g_FLO_5841: JC<Ta<f32>>,
    g_FRZ_5842: JC<Ta<f32>>,
    g_SPT_5853: Arr<[f64; 3]>,
    g_QSP_5854: Arr<[f64; 2]>,
    g_ICX_5856: Arr<[f64; 2]>,
    g_S_DAY_5862: Cell<f64>,
    g_OV0_5863: [f64; 6],
    g_OVP_5864: Arr<Ta<f64>>,
    g_RBC_5865: Arr<[f64; 3]>,
    g_def_5966: R<S19>,
    g_names_5967: Arr<Sym>,
    g_M_5969: R<S25>,
    g_D_5970: Ta<f32>,
    g_DN_5971: Ta<f32>,
    g_LUT_5975: Ta<f32>,
    g_RIM_5976: Ta<f32>,
    g_SNO_5977: Ta<f32>,
    g_EM_5978: Ta<u8>,
    g_NS_5979: Ta<u8>,
    g_NC_5980: Ta<u8>,
    g_GM_5982: Ta<u8>,
    g_gkey_5983: Cell<f64>,
    g_PK9_5984: Ta<f64>,
    g_PQ9_5985: Ta<f64>,
    g_pkS_5986: JC<R<S8>>,
    g_pkH_5987: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "canaltown";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_SC_5740: Ld::ld(r), g_MILL_5742: Ld::ld(r), g_CLOTH_5743: Ld::ld(r), g_LEVEL_5744: Ld::ld(r), g_CHOP_5745: Ld::ld(r), g_RIP_5746: Ld::ld(r), g_REFL_5747: Ld::ld(r), g_RUN_5748: Ld::ld(r), g_HOIST_5749: Ld::ld(r), g_WET_5750: Ld::ld(r), g_PAP_5752: Ld::ld(r), g_pal_5756: Ld::ld(r), g_DEP_5758: Ld::ld(r), g_HOUSES_5759: Ld::ld(r), g_WINS_5760: Ld::ld(r), g_SPOUT_5761: Ld::ld(r), g_DRY_5762: Ld::ld(r), g_TOPY_5763: Ld::ld(r), g_SNH_5764: Ld::ld(r), g_PTH_5774: Ld::ld(r), g_WT_5778: Ld::ld(r), g_ML_5779: Ld::ld(r), g_CR_5780: Ld::ld(r), g_CY_5781: Ld::ld(r), g_CA_5782: Ld::ld(r), g_CL_5783: Ld::ld(r), g_CV_5784: Ld::ld(r), g_BMT_5789: Ld::ld(r), g_BDZ_5790: Ld::ld(r), g_OVC_5798: Ld::ld(r), g_CLOUDS_5799: Ld::ld(r), g_EDGE__5801: Ld::ld(r), g_LGE_5802: Ld::ld(r), g_SKYM_5804: Ld::ld(r), g_CAP_5805: Ld::ld(r), g_GND_5807: Ld::ld(r), g_FGA_5809: Ld::ld(r), g_FGS_5810: Ld::ld(r), g_OBJ_5811: Ld::ld(r), g_ICE_5812: Ld::ld(r), g_WHT_5814: Ld::ld(r), g_STC_5815: Ld::ld(r), g_SHT_5822: Ld::ld(r), g_FLA_5824: Ld::ld(r), g_SKYMASK_5825: Ld::ld(r), g_W1C_5828: Ld::ld(r), g_W3C_5829: Ld::ld(r), g_FLO_5841: Ld::ld(r), g_FRZ_5842: Ld::ld(r), g_SPT_5853: Ld::ld(r), g_QSP_5854: Ld::ld(r), g_ICX_5856: Ld::ld(r), g_S_DAY_5862: Ld::ld(r), g_OV0_5863: Ld::ld(r), g_OVP_5864: Ld::ld(r), g_RBC_5865: Ld::ld(r), g_def_5966: Ld::ld(r), g_names_5967: Ld::ld(r), g_M_5969: Ld::ld(r), g_D_5970: Ld::ld(r), g_DN_5971: Ld::ld(r), g_LUT_5975: Ld::ld(r), g_RIM_5976: Ld::ld(r), g_SNO_5977: Ld::ld(r), g_EM_5978: Ld::ld(r), g_NS_5979: Ld::ld(r), g_NC_5980: Ld::ld(r), g_GM_5982: Ld::ld(r), g_gkey_5983: Ld::ld(r), g_PK9_5984: Ld::ld(r), g_PQ9_5985: Ld::ld(r), g_pkS_5986: Ld::ld(r), g_pkH_5987: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1046(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7933: i64 = 0;
        let mut k_3_7934: i64 = 0;
        let mut k_4_7935: i64 = 0;
        let mut i_2_7936: i64 = 0;
        let mut i_3_7937: i64 = 0;
        let mut i_4_7938: i64 = 0;
        let mut p_2_7943: i64 = 0;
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
        i_2_7936 = 0;;
        'l2: while (i_2_7936 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7936 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7936 = i_2_7936 + 1;
        }
        i_3_7937 = 0;;
        'l3: while (i_3_7937 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7937 = i_3_7937 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7938 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7938 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7938 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7938; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7938, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7938, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7933 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7938; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7933) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7934 = (H_3761.geti(i_4_7938) - p_3765);;
                    k_4_7935 = (if (k_3_7934 < (-1)) { 0 } else { (if (k_3_7934 < 0) { 1 } else { (if (k_3_7934 == 0) { 2 } else { (if (k_3_7934 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7943 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7938; let t6 = self.f_sym_594((4096 + (((p_2_7943 * 5) + k_4_7935) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_setClip_18(&self, x_363: i64, y_364: i64, w_365: i64, h_366: f64) {
        self.g_clip_6.x0_.set((0.max(x_363) as f64));;
        self.g_clip_6.y0_.set((0.max(y_364) as f64));;
        self.g_clip_6.x1_.set((128.min((x_363 + w_365)) as f64));;
        self.g_clip_6.y1_.set(m::min(64.0, ((y_364 as f64) + h_366)));;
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
        let mut c_2_6787: Arr<f64> = <Arr<f64>>::u();
        c_2_6787 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6787.get(0));
        g_341 = self.f_lin_9(c_2_6787.get(1));
        b_342 = self.f_lin_9(c_2_6787.get(2));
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
        let mut l_2_6788: f64 = f64::NAN;
        let mut m_2_6789: f64 = f64::NAN;
        let mut s_2_6790: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6788 = ((l_347 * l_347) * l_347);;
        m_2_6789 = ((m_348 * m_348) * m_348);;
        s_2_6790 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6788) - (3.3077115913 * m_2_6789)) + (0.2309699292 * s_2_6790))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6788) + (2.6097574011 * m_2_6789)) - (0.3413193965 * s_2_6790))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6788) - (0.7034186147 * m_2_6789)) + (1.707614701 * s_2_6790))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { w3_: Cell::new(<[f64; 3]>::u()), dt_: Cell::new(t18), wf_: Cell::new(t29), sa_: Cell::new(t41), t_: Cell::new(t17), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), la_: Cell::new(f64::NAN) }) };
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135_0(&self, a_1307: i64, b_1308: i64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * ((b_1308 - a_1307) as f64)));
    }

    fn f_wxi_638(&self, k_4287: &R<S12>, S_4288: &R<S8>) -> i64 {
        let mut p_4289: i64 = 0;
        p_4289 = (if S_4288.page_.get().some() { { let x_ = S_4288.page_.get(); self.g_WXN_4055.index_by(|y| *y == x_) } } else { (-1) });
        return (if (p_4289 >= 0) { p_4289 } else { (if k_4287.storm_.get() { 4 } else { (if k_4287.rain_.get() { 2 } else { (if k_4287.snow_.get() { 3 } else { (if S_4288.wy_.get() { 5 } else { (if k_4287.cloudy_.get() { 1 } else { 0 }) }) }) }) }) });
    }

    fn f_zs_616_0(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8117: i64 = 0;
        let mut y_2_8118: i64 = 0;
        x_2_8117 = x_4141;;
        y_2_8118 = y_4142;;
        if ((((x_2_8117 < 0) || (y_2_8118 < 0)) || (x_2_8117 >= 128)) || (y_2_8118 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8118 * 136) + x_2_8117) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = x_4145;;
        y_2_8120 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zh_622(&self, f_4185: u16, m_4186: f64, yb_4187: f64) {
        let mut x_4188: i64 = 0;
        let mut y_4189: i64 = 0;
        x_4188 = 0;
        'l1: while (x_4188 < 128) {
            y_4189 = 0.max(i64f(m::round(self.call3(f_4185, (x_4188 as f64)))));
            'l2: while ((y_4189 as f64) < { let t0 = yb_4187; if tr(t0) { t0 } else { 64.0 } }) {
                self.f_zs_616_0(x_4188, y_4189, m_4186);
                y_4189 = y_4189 + 1;
            }
            x_4188 = x_4188 + 1;
        }
    }

    fn f_zr_617_1(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = i64f(m::round(x_4145));;
        y_2_8120 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_pI_615_0(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_zr_617_2(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = x_4145;;
        y_2_8120 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_zr_617_3(&self, x_4145: f64, y_4146: i64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = i64f(m::round(x_4145));;
        y_2_8120 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zs_616_1(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8117: i64 = 0;
        let mut y_2_8118: i64 = 0;
        x_2_8117 = i64f(m::floor(x_4141));;
        y_2_8118 = i64f(m::floor(y_4142));;
        if ((((x_2_8117 < 0) || (y_2_8118 < 0)) || (x_2_8117 >= 128)) || (y_2_8118 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8118 * 136) + x_2_8117) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_baseY_920_0(&self, x_5906: f64) -> f64 {
        return (38.0 + (if (x_5906 < 44.0) { ((44.0 - x_5906) * 0.27) } else { ((x_5906 - 44.0) * 0.145) }));
    }

    fn f_HOUSE_924(&self, M_5918: &R<S25>, h_5919: &R<S33>, n_5920: i64) {
        let mut x0_5921: f64 = f64::NAN;
        let mut w_5922: f64 = f64::NAN;
        let mut y0_5923: f64 = f64::NAN;
        let mut k_5924: f64 = f64::NAN;
        let mut m_5925: f64 = f64::NAN;
        let mut md_5926: f64 = f64::NAN;
        let mut gh_5927: f64 = f64::NAN;
        let mut c_5928: f64 = f64::NAN;
        let mut j_5929: i64 = 0;
        let mut x_5930: i64 = 0;
        let mut u_5931: f64 = f64::NAN;
        let mut hw_5932: f64 = f64::NAN;
        let mut pj_5933: i64 = 0;
        let mut P_5934: Arr<f64> = <Arr<f64>>::u();
        let mut y_5935: i64 = 0;
        let mut big_5936: bool = false;
        let mut a_5937: f64 = f64::NAN;
        let mut b_5938: f64 = f64::NAN;
        let mut x_2_8918: f64 = f64::NAN;
        let mut x_3_8919: f64 = f64::NAN;
        let mut x_4_8920: f64 = f64::NAN;
        let mut j_2_8921: f64 = f64::NAN;
        let mut j_3_8922: f64 = f64::NAN;
        let mut j_4_8923: f64 = f64::NAN;
        let mut y_3_8929: f64 = f64::NAN;
        x0_5921 = h_5919._0_.get();
        w_5922 = h_5919._1_.get();
        y0_5923 = h_5919._2_.get();
        k_5924 = h_5919._3_.get();
        m_5925 = M_5918.dg(h_5919._4_.get());
        md_5926 = M_5918.dg(self.st.cat(h_5919._4_.get(), Sym(102)));
        gh_5927 = h_5919._5_.get();
        c_5928 = (x0_5921 + ((w_5922 - 1.0) / 2.0));
        pj_5933 = (-1);
        P_5934 = Arr::<f64>::of(vec![]);
        big_5936 = (w_5922 > 15.0);
        { let t3 = self.g_DD_4030.get(); let t4 = m_5925; let t5 = { let t0 = self.g_DD_4030.get(); let t1 = md_5926; let t2 = (2.0 + (0.05 * ((n_5920 % 5) as f64))); t0.setf(t1, t2); t2 }; t3.setf(t4, t5); };
        x_5930 = 0;;
        'l1: while ((x_5930 as f64) < w_5922) {
            let _ = P_5934.push(99.0);
            x_5930 = x_5930 + 1;
        }
        j_5929 = 0;;
        'l2: while ((j_5929 as f64) < gh_5927) {
            u_5931 = (((j_5929 + 1) as f64) / gh_5927);;
            hw_5932 = (if (k_5924 == 0.0) { m::max(((if big_5936 { 2 } else { 1 }) as f64), ((((((i64f(m::ceil((((j_5929 + 1) as f64) / ((if big_5936 { 3 } else { 2 }) as f64)))) * (if big_5936 { 3 } else { 2 })) as f64) / gh_5927) * w_5922) / 2.0) * 0.94)) } else { (if (k_5924 == 1.0) { ((w_5922 / 2.0) * (0.3 + ((0.7 * u_5931) * u_5931))) } else { (if (k_5924 == 2.0) { (if (u_5931 < 0.7) { (w_5922 * 0.26) } else { (w_5922 * 0.5) }) } else { (if (k_5924 == 3.0) { ((w_5922 / 2.0) * u_5931) } else { (w_5922 / 2.0) }) }) }) });;
            a_5937 = m::max(x0_5921, (i64f(m::ceil((c_5928 - hw_5932))) as f64));;
            b_5938 = m::min(((x0_5921 + w_5922) - 1.0), (i64f(m::floor((c_5928 + hw_5932))) as f64));;
            x_2_8918 = a_5937;;
            'l3: while (x_2_8918 <= b_5938) {
                self.f_zs_616_1(x_2_8918, (y0_5923 + (j_5929 as f64)), m_5925);
                P_5934.setf((x_2_8918 - x0_5921), m::min(P_5934.getf((x_2_8918 - x0_5921)), (y0_5923 + (j_5929 as f64))));;
                x_2_8918 = x_2_8918 + 1.0;
            }
            j_5929 = j_5929 + 1;
        }
        x_3_8919 = x0_5921;;
        'l4: while (x_3_8919 < (x0_5921 + w_5922)) {
            y_5935 = i64f(m::round(self.f_baseY_920_0(x_3_8919)));;
            P_5934.setf((x_3_8919 - x0_5921), m::min(P_5934.getf((x_3_8919 - x0_5921)), (y0_5923 + gh_5927)));;
            j_2_8921 = (y0_5923 + gh_5927);;
            'l5: while (j_2_8921 < (y_5935 as f64)) {
                self.f_zs_616_1(x_3_8919, j_2_8921, (if (x_3_8919 < 44.0) { (if (x_3_8919 > ((x0_5921 + w_5922) - ((if big_5936 { 3 } else { 2 }) as f64))) { md_5926 } else { m_5925 }) } else { (if (x_3_8919 < (x0_5921 + ((if big_5936 { 3 } else { 1 }) as f64))) { md_5926 } else { m_5925 }) }));
                j_2_8921 = j_2_8921 + 1.0;
            }
            x_3_8919 = x_3_8919 + 1.0;
        }
        x_4_8920 = x0_5921;;
        'l6: while (x_4_8920 < (x0_5921 + w_5922)) {
            if ((x_4_8920 >= 0.0) && (x_4_8920 < 128.0)) {
                y_3_8929 = P_5934.getf((x_4_8920 - x0_5921));;
                { let t6 = self.g_B_4029.get(); let t7 = self.f_pI_615_0(x_4_8920, y_3_8929); let t8 = M_5918.d[74].get(); t6.setf(t7, t8); };
                if ((x_4_8920 > x0_5921) && (P_5934.getf(((x_4_8920 - x0_5921) - 1.0)) > (y_3_8929 + 1.0))) {
                    j_3_8922 = y_3_8929;;
                    'l7: while (j_3_8922 < P_5934.getf(((x_4_8920 - x0_5921) - 1.0))) {
                        { let t9 = self.g_B_4029.get(); let t10 = self.f_pI_615_0(x_4_8920, j_3_8922); let t11 = M_5918.d[74].get(); t9.setf(t10, t11); };
                        j_3_8922 = j_3_8922 + 1.0;
                    }
                }
                if ((x_4_8920 < ((x0_5921 + w_5922) - 1.0)) && (P_5934.getf(((x_4_8920 - x0_5921) + 1.0)) > (y_3_8929 + 1.0))) {
                    j_4_8923 = y_3_8929;;
                    'l8: while (j_4_8923 < P_5934.getf(((x_4_8920 - x0_5921) + 1.0))) {
                        { let t12 = self.g_B_4029.get(); let t13 = self.f_pI_615_0(x_4_8920, j_4_8923); let t14 = M_5918.d[75].get(); t12.setf(t13, t14); };
                        j_4_8923 = j_4_8923 + 1.0;
                    }
                }
            }
            x_4_8920 = x_4_8920 + 1.0;
        }
        if (w_5922 > 6.0) {
            x_4_8920 = x0_5921;;
            'l9: while (x_4_8920 < (x0_5921 + w_5922)) {
                self.f_zs_616_1(x_4_8920, (y0_5923 + gh_5927), (if (k_5924 == 4.0) { M_5918.d[56].get() } else { M_5918.d[75].get() }));
                x_4_8920 = x_4_8920 + 1.0;
            }
        }
        let _ = self.g_SNH_5764.r().push(R::new(S31 { x_: Cell::new(x0_5921), w_: Cell::new(w_5922), P_: JC::new(P_5934.clone()), c_: Cell::new(c_5928), e_: Cell::new((y0_5923 + gh_5927)) }));
        let _ = self.g_SPOUT_5761.r().push([(if (x_4_8920 < 44.0) { ((x0_5921 + w_5922) - 1.0) } else { x0_5921 }), (y0_5923 + gh_5927)]);
    }

    fn f_WN_923(&self, M_5910: &R<S25>, x_5911: f64, y_5912: f64, w_5913: f64, h_5914: f64, m_5915: Sym) {
        let mut i_5916: i64 = 0;
        let mut j_5917: i64 = 0;
        if (((x_5911 + w_5913) <= 0.0) || (x_5911 > 127.0)) {
            return;
        }
        j_5917 = 0;;
        'l1: while ((j_5917 as f64) < h_5914) {
            i_5916 = 0;;
            'l2: while ((i_5916 as f64) < w_5913) {
                if (((x_5911 + (i_5916 as f64)) >= 0.0) && ((x_5911 + (i_5916 as f64)) < 128.0)) {
                    { let t1 = self.g_B_4029.get(); let t2 = self.f_pI_615_0((x_5911 + (i_5916 as f64)), (y_5912 + (j_5917 as f64))); let t3 = M_5910.dg({ let t0 = m_5915; if t0.some() { t0 } else { Sym(143) } }); t1.setf(t2, t3); };
                }
                i_5916 = i_5916 + 1;
            }
            j_5917 = j_5917 + 1;
        }
        let _ = self.g_WINS_5760.r().push(R::new(S30 { _0_: Cell::new(x_5911), _1_: Cell::new(y_5912), _2_: Cell::new(w_5913), _3_: Cell::new(h_5914), _4_: Cell::new(0.0), _5_: Cell::new({ let t4 = m_5915; if t4.some() { t4 } else { Sym(143) } }) }));
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_6933: f64 = f64::NAN;
        n_2_6933 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6933 - (i64f(m::floor(n_2_6933)) as f64));
    }

    fn f_baseY_920_1(&self, x_5906: i64) -> f64 {
        return (38.0 + (if (x_5906 < 44) { (((44 - x_5906) as f64) * 0.27) } else { (((x_5906 - 44) as f64) * 0.145) }));
    }

    fn f_edgeY_921_0(&self, x_5907: i64) -> f64 {
        return (38.0 + (if (x_5907 < 44) { (((44 - x_5907) as f64) * 0.8) } else { (((x_5907 - 44) as f64) * 0.175) }));
    }

    fn f_zr_617_4(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = i64f(m::round(x_4145));;
        y_2_8120 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = i64f(m::round(x_4145));;
        y_2_8120 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_6(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        x_2_8119 = x_4145;;
        y_2_8120 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8119 + i_4151), (y_2_8120 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621_0(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: f64 = f64::NAN;
        th_2_8131 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = ((th_2_8131 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_6(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_BIKE_933(&self, M_5959: &R<S25>, x_5960: i64, y_5961: i64) {
        (Arr::<[f64; 2]>::of(vec![[(x_5960 as f64), ((y_5961 - 2) as f64)], [((x_5960 + 8) as f64), ((y_5961 - 2) as f64)]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut c_5962: [f64; 2] = b0_;         self.f_zr_617_5((c_5962[0] - 1.0), (c_5962[1] - 2.0), 3, 1, M_5959.d[82].get());
        self.f_zr_617_5((c_5962[0] - 1.0), (c_5962[1] + 2.0), 3, 1, M_5959.d[82].get());
        self.f_zr_617_5((c_5962[0] - 2.0), (c_5962[1] - 1.0), 1, 3, M_5959.d[82].get());
        self.f_zr_617_5((c_5962[0] + 2.0), (c_5962[1] - 1.0), 1, 3, M_5959.d[82].get());
 });
        self.f_zl_621_0(x_5960, (y_5961 - 2), (x_5960 + 2), (y_5961 - 5), M_5959.d[83].get(), f64::NAN);
        self.f_zl_621_0((x_5960 + 2), (y_5961 - 5), (x_5960 + 6), (y_5961 - 5), M_5959.d[83].get(), f64::NAN);
        self.f_zl_621_0((x_5960 + 2), (y_5961 - 5), (x_5960 + 4), (y_5961 - 2), M_5959.d[83].get(), f64::NAN);
        self.f_zl_621_0((x_5960 + 4), (y_5961 - 2), (x_5960 + 6), (y_5961 - 5), M_5959.d[83].get(), f64::NAN);
        self.f_zl_621_0((x_5960 + 8), (y_5961 - 2), (x_5960 + 6), (y_5961 - 7), M_5959.d[83].get(), f64::NAN);
        self.f_zr_617_2(x_5960, (y_5961 - 2), 4, 1, M_5959.d[83].get());
        self.f_zr_617_2((x_5960 + 1), (y_5961 - 7), 3, 1, M_5959.d[82].get());
        self.f_zr_617_2((x_5960 + 5), (y_5961 - 8), 3, 1, M_5959.d[82].get());
    }

    fn f_TOPS_935(&self, M_5963: &R<S25>) {
        let l_g_TOPY_5763 = self.g_TOPY_5763.sl();
        let mut x_5964: i64 = 0;
        let mut y_5965: i64 = 0;
        self.g_DRY_5762.set(Ta::<u8>::new(((128 * 64) as f64)));;
        x_5964 = 0;;
        'l1: while (x_5964 < 128) {
            y_5965 = 0;;
            'l2: while (y_5965 < 63) {
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_5964, y_5965))) >= 1.9) {
                    break 'l2;
                }
                y_5965 = y_5965 + 1;
            }
            l_g_TOPY_5763.seti(x_5964, y_5965);;
            x_5964 = x_5964 + 1;
        }
    }

    fn f_BUILD_925(&self, M_5939: &R<S25>) {
        let mut x_5940: f64 = f64::NAN;
        let mut y_5941: i64 = 0;
        let mut i_5942: i64 = 0;
        let mut j_5943: i64 = 0;
        let mut q_5944: f64 = f64::NAN;
        let mut b_5945: i64 = 0;
        let mut e_5946: i64 = 0;
        let mut x_3_8932: i64 = 0;
        let mut x_4_8933: i64 = 0;
        let mut x_5_8934: i64 = 0;
        let mut x_6_8935: i64 = 0;
        let mut x_7_8936: i64 = 0;
        let mut x_8_8937: i64 = 0;
        let mut x_9_8938: i64 = 0;
        let mut y_2_8939: i64 = 0;
        let mut y_3_8940: i64 = 0;
        let mut y_4_8941: i64 = 0;
        let mut q_3_8943: f64 = f64::NAN;
        let mut i_2_8944: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64.0, M_5939.d[4].get());
        self.g_WINS_5760.set(Arr::<R<S30>>::of(vec![]));;
        self.g_SNH_5764.set(Arr::<R<S31>>::of(vec![]));;
        self.g_SPOUT_5761.set(Arr::<[f64; 2]>::of(vec![]));;
        self.f_zh_622(926, M_5939.d[58].get(), f64::NAN);
        (Arr::<R<S32>>::of(vec![R::new(S32 { _0_: Cell::new(38.0), _1_: Cell::new(34.0), _2_: Cell::new(4.0), _3_: Cell::new(Sym(140)) }), R::new(S32 { _0_: Cell::new(41.0), _1_: Cell::new(35.0), _2_: Cell::new(3.0), _3_: Cell::new(Sym(141)) }), R::new(S32 { _0_: Cell::new(47.0), _1_: Cell::new(36.0), _2_: Cell::new(3.0), _3_: Cell::new(Sym(142)) }), R::new(S32 { _0_: Cell::new(50.0), _1_: Cell::new(35.0), _2_: Cell::new(4.0), _3_: Cell::new(Sym(140)) }), R::new(S32 { _0_: Cell::new(54.0), _1_: Cell::new(34.0), _2_: Cell::new(5.0), _3_: Cell::new(Sym(141)) }), R::new(S32 { _0_: Cell::new(59.0), _1_: Cell::new(34.0), _2_: Cell::new(5.0), _3_: Cell::new(Sym(142)) }), R::new(S32 { _0_: Cell::new(64.0), _1_: Cell::new(33.0), _2_: Cell::new(6.0), _3_: Cell::new(Sym(140)) }), R::new(S32 { _0_: Cell::new(70.0), _1_: Cell::new(31.0), _2_: Cell::new(7.0), _3_: Cell::new(Sym(141)) })])).for_each(|b0_: R<S32>, b1_: i64| { let mut h_5948: R<S32> = b0_; let mut i_5949: i64 = b1_;         let mut w_5950: f64 = f64::NAN;
        let mut y_5951: f64 = f64::NAN;
        w_5950 = h_5948._2_.get();
        y_5951 = h_5948._1_.get();
        self.f_zr_617_1(h_5948._0_.get(), y_5951, w_5950, 10, M_5939.dg(h_5948._3_.get()));
        j_5943 = 0;;
        'l1: while (j_5943 < (if (w_5950 > 4.0) { 3 } else { 2 })) {
            self.f_zr_617_1(((((h_5948._0_.get() + ((i32f(w_5950) >> (1 & 31)) as f64)) - (j_5943 as f64)) + ((if tr((w_5950 % 2.0)) { 0 } else { (-1) }) as f64)) + ((if tr((w_5950 % 2.0)) { 0 } else { 1 }) as f64)), ((y_5951 - 2.0) + (j_5943 as f64)), (((j_5943 * 2) as f64) + (w_5950 % 2.0)), 1, M_5939.d[59].get());
            j_5943 = j_5943 + 1;
        }
        x_5940 = (h_5948._0_.get() + 1.0);;
        'l2: while (x_5940 < ((h_5948._0_.get() + w_5950) - 1.0)) {
            { let t0 = self.g_B_4029.get(); let t1 = self.f_pI_615_0(x_5940, (y_5951 + 1.0)); let t2 = M_5939.d[60].get(); t0.setf(t1, t2); };
            x_5940 = (x_5940 + 2.0);;
        }
 });
        y_5941 = 13;;
        'l3: while (y_5941 < 40) {
            q_5944 = (2.6 + (((y_5941 - 13) as f64) * 0.17));;
            x_3_8932 = i64f(m::round((80.0 - q_5944)));;
            'l4: while (x_3_8932 <= i64f(m::round((80.0 + q_5944)))) {
                self.f_zs_616_0(x_3_8932, y_5941, (if ((x_3_8932 as f64) > (80.0 + (q_5944 * 0.3))) { M_5939.d[61].get() } else { M_5939.d[62].get() }));
                x_3_8932 = x_3_8932 + 1;
            }
            y_5941 = y_5941 + 1;
        }
        self.f_zr_617_2((80 - 3), 10, 7, 3, M_5939.d[63].get());
        self.f_zr_617_2((80 - 2), 9, 5, 1, M_5939.d[63].get());
        self.f_zr_617_2((80 - 1), 8, 3, 1, M_5939.d[63].get());
        self.f_zr_617_2((80 - 7), 25, 15, 1, M_5939.d[64].get());
        x_4_8933 = (80 - 7);;
        'l5: while (x_4_8933 < (80 + 8)) {
            self.f_zs_616_0(x_4_8933, 24, M_5939.d[64].get());
            x_4_8933 = (x_4_8933 + 2);;
        }
        { let t12 = self.g_B_4029.get(); let t13 = self.f_pI_615_1((80 - 1), 19); let t14 = { let t9 = self.g_B_4029.get(); let t10 = self.f_pI_615_1(80, 19); let t11 = { let t6 = self.g_B_4029.get(); let t7 = self.f_pI_615_1((80 - 1), 20); let t8 = { let t3 = self.g_B_4029.get(); let t4 = self.f_pI_615_1(80, 20); let t5 = M_5939.d[65].get(); t3.set(t4, t5); t5 }; t6.set(t7, t8); t8 }; t9.set(t10, t11); t11 }; t12.set(t13, t14); };
        self.f_zr_617_2(96, 14, 8, 22, M_5939.d[66].get());
        self.f_zr_617_2(102, 14, 2, 22, M_5939.d[67].get());
        self.f_zr_617_2(95, 13, 10, 1, M_5939.d[68].get());
        self.f_zr_617_2(97, 8, 6, 5, M_5939.d[69].get());
        self.f_zr_617_2(97, 8, 1, 5, M_5939.d[68].get());
        self.f_zr_617_2(102, 8, 1, 5, M_5939.d[68].get());
        self.f_zr_617_2(99, 8, 2, 1, M_5939.d[68].get());
        i_5942 = 0;;
        'l6: while (i_5942 < 5) {
            q_3_8943 = vg(&([0.0, 1.0, 2.0, 3.0, 4.0]), i_5942);;
            self.f_zr_617_3((100.0 - q_3_8943), (3 + i_5942), (q_3_8943 * 2.0), 1, M_5939.d[70].get());
            self.f_zr_617_3((100.0 - q_3_8943), (3 + i_5942), q_3_8943, 1, M_5939.d[71].get());
            i_5942 = i_5942 + 1;
        }
        self.f_zr_617_2(99, 1, 1, 3, M_5939.d[55].get());
        self.f_zr_617_2(97, 15, 5, 5, M_5939.d[12].get());
        self.f_zr_617_2(96, 20, 8, 1, M_5939.d[68].get());
        self.f_zr_617_2(17, 21, 3, 6, M_5939.d[72].get());
        self.f_zr_617_2(17, 21, 3, 1, M_5939.d[73].get());
        self.f_zr_617_2(89, 21, 2, 6, M_5939.d[72].get());
        self.f_zr_617_2(89, 21, 2, 1, M_5939.d[73].get());
        self.g_HOUSES_5759.clone().for_each(|b0_: R<S33>, b1_: i64| { let mut h_5952: R<S33> = b0_; let mut n_5953: i64 = b1_;         self.f_HOUSE_924(&M_5939, &h_5952, n_5953);
 });
        (Arr::<[f64; 4]>::of(vec![[35.0, 36.0, 1.0, 2.0], [30.0, 34.0, 1.0, 2.0], [32.0, 34.0, 1.0, 2.0], [30.0, 38.0, 1.0, 2.0], [32.0, 38.0, 1.0, 2.0], [25.0, 31.0, 1.0, 2.0], [23.0, 36.0, 2.0, 3.0], [26.0, 36.0, 2.0, 3.0], [23.0, 40.0, 2.0, 3.0], [17.0, 27.0, 2.0, 2.0], [15.0, 32.0, 2.0, 3.0], [18.0, 32.0, 2.0, 3.0], [15.0, 37.0, 2.0, 3.0], [18.0, 37.0, 2.0, 3.0], [3.0, 25.0, 2.0, 3.0], [1.0, 31.0, 3.0, 4.0], [7.0, 31.0, 3.0, 4.0], [1.0, 39.0, 3.0, 6.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_5954: [f64; 4] = b0_;         self.f_WN_923(&M_5939, q_5954[0], q_5954[1], q_5954[2], q_5954[3], Sym(0));
 });
        (Arr::<[f64; 4]>::of(vec![[77.0, 34.0, 1.0, 2.0], [79.0, 34.0, 1.0, 2.0], [77.0, 38.0, 1.0, 2.0], [82.0, 32.0, 1.0, 2.0], [84.0, 32.0, 2.0, 2.0], [82.0, 36.0, 1.0, 3.0], [84.0, 36.0, 2.0, 3.0], [90.0, 28.0, 2.0, 2.0], [88.0, 32.0, 2.0, 3.0], [92.0, 32.0, 2.0, 3.0], [88.0, 37.0, 2.0, 3.0], [92.0, 37.0, 2.0, 3.0], [97.0, 30.0, 2.0, 3.0], [100.0, 30.0, 2.0, 3.0], [103.0, 30.0, 2.0, 3.0], [97.0, 35.0, 2.0, 4.0], [100.0, 35.0, 2.0, 4.0], [103.0, 35.0, 2.0, 4.0], [116.0, 17.0, 3.0, 3.0], [110.0, 25.0, 3.0, 4.0], [116.0, 25.0, 3.0, 4.0], [122.0, 25.0, 3.0, 4.0], [110.0, 33.0, 3.0, 5.0], [116.0, 33.0, 3.0, 5.0], [122.0, 33.0, 3.0, 5.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_5955: [f64; 4] = b0_;         self.f_WN_923(&M_5939, q_5955[0], q_5955[1], q_5955[2], q_5955[3], Sym(0));
 });
        self.g_WINS_5760.get().for_each(|b0_: R<S30>, b1_: i64| { let mut w_5956: R<S30> = b0_; let mut i_5957: i64 = b1_;         {  let t15 = self.f_hsh_84_0((((i_5957 as f64) * 3.7) + 2.0)); w_5956._4_.set(t15); };
        if (w_5956._2_.get() > 2.0) {
            x_5_8934 = 0;;
            'l7: while (x_5_8934 < 5) {
                if ((((w_5956._0_.get() + (x_5_8934 as f64)) - 1.0) >= 0.0) && (((w_5956._0_.get() + (x_5_8934 as f64)) - 1.0) < 128.0)) {
                    { let t16 = self.g_B_4029.get(); let t17 = self.f_pI_615_0(((w_5956._0_.get() + (x_5_8934 as f64)) - 1.0), (w_5956._1_.get() + w_5956._3_.get())); let t18 = M_5939.d[75].get(); t16.setf(t17, t18); };
                }
                x_5_8934 = x_5_8934 + 1;
            }
            if (w_5956._2_.get() > 2.0) {
                self.f_zs_616_1(w_5956._0_.get(), w_5956._1_.get(), M_5939.d[10].get());
            }
        }
 });
        self.f_zr_617_2(6, 40, 5, 1, M_5939.d[74].get());
        self.f_zr_617_2(7, 41, 3, 6, M_5939.d[76].get());
        self.f_zr_617_2(6, 47, 5, 1, M_5939.d[74].get());
        self.f_zr_617_2(20, 41, 1, 3, M_5939.d[44].get());
        self.f_zr_617_2(89, 41, 3, 3, M_5939.d[77].get());
        self.f_zr_617_2(101, 41, 3, 5, M_5939.d[76].get());
        self.f_zr_617_2(117, 14, 1, 2, M_5939.d[56].get());
        self.f_zr_617_2(3, 22, 1, 2, M_5939.d[56].get());
        x_6_8935 = 0;;
        'l8: while (x_6_8935 < 128) {
            'c8: {
                if ((x_6_8935 > 37) && (x_6_8935 < 74)) {
                    y_2_8939 = 40;;
                    'l9: while (y_2_8939 < 64) {
                        self.f_zs_616_0(x_6_8935, y_2_8939, M_5939.d[9].get());
                        y_2_8939 = y_2_8939 + 1;
                    }
                    break 'c8;
                }
                b_5945 = i64f(m::round(self.f_baseY_920_1(x_6_8935)));
                e_5946 = i64f(m::round(self.f_edgeY_921_0(x_6_8935)));
                y_3_8940 = b_5945;;
                'l10: while ((y_3_8940 < e_5946) && (y_3_8940 < 64)) {
                    self.f_zs_616_0(x_6_8935, y_3_8940, (if (((((y_3_8940 - b_5945) % 3) == 1) && (((x_6_8935 + (y_3_8940 * 2)) % 7) < 4)) && (x_6_8935 < 40)) { M_5939.d[6].get() } else { M_5939.d[5].get() }));
                    y_3_8940 = y_3_8940 + 1;
                }
                y_4_8941 = e_5946;;
                'l11: while (y_4_8941 < 64) {
                    self.f_zs_616_0(x_6_8935, y_4_8941, (if ((y_4_8941 == e_5946) || ((x_6_8935 < 40) && (y_4_8941 == (e_5946 + 1)))) { M_5939.d[7].get() } else { (if (((x_6_8935 + ((i32i(y_4_8941) & i32i(1)) * 2)) % 5) == 0) { M_5939.d[78].get() } else { M_5939.d[79].get() }) }));
                    y_4_8941 = y_4_8941 + 1;
                }
            }
            x_6_8935 = x_6_8935 + 1;
        }
        self.f_zr_617_2(34, 39, 4, 7, M_5939.d[80].get());
        self.f_zr_617_2(72, 39, 4, 6, M_5939.d[80].get());
        self.f_zr_617_2(46, 40, 2, 5, M_5939.d[80].get());
        self.f_zr_617_2(66, 40, 3, 5, M_5939.d[80].get());
        self.f_zr_617_2(34, 38, 14, 2, M_5939.d[20].get());
        self.f_zr_617_2(66, 38, 10, 2, M_5939.d[20].get());
        self.f_zr_617_2(34, 40, 14, 1, M_5939.d[19].get());
        self.f_zr_617_2(66, 40, 10, 1, M_5939.d[19].get());
        self.f_zr_617_2(34, 34, 13, 1, M_5939.d[21].get());
        self.f_zr_617_2(69, 34, 7, 1, M_5939.d[21].get());
        x_7_8936 = 34;;
        'l12: while (x_7_8936 < 48) {
            self.f_zr_617_2(x_7_8936, 34, 1, 4, M_5939.d[21].get());
            x_7_8936 = (x_7_8936 + 4);;
        }
        x_8_8937 = 69;;
        'l13: while (x_8_8937 < 77) {
            self.f_zr_617_2(x_8_8937, 34, 1, 4, M_5939.d[21].get());
            x_8_8937 = (x_8_8937 + 3);;
        }
        i_2_8944 = 0;;
        'l14: while (i_2_8944 < 17) {
            x_9_8938 = i64f(m::round((((i_2_8944 as f64) / 16.0) * 1.4)));;
            self.f_zr_617_2((65 - x_9_8938), (21 + i_2_8944), 1, 1, M_5939.d[23].get());
            self.f_zr_617_2((67 + x_9_8938), (21 + i_2_8944), 1, 1, M_5939.d[23].get());
            i_2_8944 = i_2_8944 + 1;
        }
        self.f_zr_617_2(65, 28, 4, 1, M_5939.d[23].get());
        (Arr::<[f64; 3]>::of(vec![[27.0, 30.0, 47.0], [86.0, 32.0, 45.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_5958: [f64; 3] = b0_;         self.f_zr_617_4(q_5958[0], (q_5958[1] + 4.0), 1, ((q_5958[2] - q_5958[1]) - 4.0), M_5939.d[81].get());
        self.f_zr_617_5((q_5958[0] - 1.0), (q_5958[2] - 1.0), 3, 1, M_5939.d[81].get());
        self.f_zr_617_5((q_5958[0] - 1.0), q_5958[1], 3, 1, M_5939.d[81].get());
        self.f_zr_617_5((q_5958[0] - 1.0), (q_5958[1] + 1.0), 3, 3, M_5939.d[11].get());
        self.f_zs_616_1(q_5958[0], (q_5958[1] - 1.0), M_5939.d[81].get());
 });
        self.f_BIKE_933(&M_5939, 11, 53);
        self.f_zr_617_2(86, 47, 1, 8, M_5939.d[84].get());
        self.f_zr_617_2(89, 48, 1, 9, M_5939.d[84].get());
        self.f_zr_617_2(86, 47, 1, 2, M_5939.d[85].get());
        self.f_zr_617_2(89, 48, 1, 2, M_5939.d[85].get());
        if !self.g_DRY_5762.get().some() {
            self.f_TOPS_935(&M_5939);
        }
    }

    fn f_anon_940(&self, S_6057: &R<S8>) {
        S_6057.rn_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_941(&self, S_6057: &R<S8>) {
        S_6057.fk2_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_anon_942(&self, S_6057: &R<S8>) {
        S_6057.hs_.set(Arr::<R<S28>>::of(vec![]));;
    }

    fn f_anon_943(&self, S_6057: &R<S8>) {
        S_6057.sp2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_944(&self, S_6057: &R<S8>) {
        S_6057.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_945(&self, S_6057: &R<S8>) {
        S_6057.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_946(&self, S_6057: &R<S8>) {
        S_6057.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_947(&self, S_6057: &R<S8>) {
        S_6057.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_948(&self, S_6057: &R<S8>) {
        S_6057.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_949(&self, S_6057: &R<S8>) {
        S_6057.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_950(&self, S_6057: &R<S8>) {
        S_6057.lf2_.set(Arr::<R<S29>>::of(vec![]));;
    }

    fn f_anon_951(&self, S_6057: &R<S8>) {
        S_6057.wl_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_952(&self, S_6057: &R<S8>) {
        S_6057.rs_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_LAMPT_992_0(&self, w_6288: f64, h_6289: i64) -> f64 {
        return (if (h_6289 != 0) { 1.0 } else { (Arr::<f64>::of(vec![0.0, 0.0, 0.4, 0.3, 0.7, 0.0, 0.0, 0.7, 0.62, 0.0, 0.5, 0.0])).getf(w_6288) });
    }

    fn f_WINT_993_0(&self, i_6290: i64, w_6291: f64, h_6292: i64, T_6293: i64) -> f64 {
        let mut u_6294: i64 = 0;
        let mut n_6295: f64 = f64::NAN;
        let mut z_6296: f64 = f64::NAN;
        let mut n_2_9074: i64 = 0;
        z_6296 = self.f_hsh_84_0((((i_6290 as f64) * 3.7) + 2.0));
        if (h_6292 == 0) {
            return (if (z_6296 < (self.f_LAMPT_992_0(w_6291, 0) * 0.8)) { 0.9 } else { 0.0 });
        }
        if (h_6292 == 1) {
            u_6294 = ((T_6293 + 7) % 50);;
            n_6295 = (0.2 + (0.75 * (if (u_6294 < 32) { ((u_6294 as f64) / 28.0) } else { (((50 - u_6294) as f64) / 18.0) })));;
            return ((if (z_6296 < n_6295) { 1 } else { 0 }) as f64);
        }
        n_2_9074 = i64f(m::floor(((T_6293 as f64) / 6.0)));;
        return ((if (((((i_6290 * 5) + n_2_9074) % 11) == 0) || ((((i_6290 * 3) + (n_2_9074 * 2)) % 7) == 0)) { 0 } else { 1 }) as f64);
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_939(&self, S_6057: &R<S8>) {
        let mut k_6058: R<S12> = <R<S12>>::u();
        let mut h_6059: i64 = 0;
        let mut w_6060: f64 = f64::NAN;
        let mut i_6061: i64 = 0;
        let mut r_6062: f64 = f64::NAN;
        let mut i_2_9002: i64 = 0;
        let mut i_3_9003: i64 = 0;
        let mut i_4_9004: i64 = 0;
        let mut i_5_9005: i64 = 0;
        let mut i_6_9006: i64 = 0;
        let mut i_7_9007: i64 = 0;
        let mut r_3_9009: RngF = <RngF>::u();
        k_6058 = S_6057.k0_.get();
        h_6059 = (if (k_6058.el_.get() < (-0.08)) { 2 } else { (if (k_6058.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6060 = S_6057.wi_.get();
        S_6057.H_.set((h_6059 as f64));;
        S_6057.bg_.set(1000000000.0);;
        self.f_anon_940(&S_6057); self.f_anon_941(&S_6057); self.f_anon_942(&S_6057); self.f_anon_943(&S_6057); self.f_anon_944(&S_6057); self.f_anon_945(&S_6057); self.f_anon_946(&S_6057); self.f_anon_947(&S_6057); self.f_anon_948(&S_6057); self.f_anon_949(&S_6057); self.f_anon_950(&S_6057); self.f_anon_951(&S_6057); self.f_anon_952(&S_6057);
        i_6061 = 0;;
        'l1: while (i_6061 < 12) {
            r_6062 = (if ((i_6061 as f64) == w_6060) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_6057.Ld_.r().push(r_6062);
            let _ = S_6057.Gd_.r().push(r_6062);
            let _ = S_6057.P_.r().push(r_6062);
            let _ = S_6057.G_.r().push(r_6062);
            i_6061 = i_6061 + 1;
        }
        S_6057.wd_.set(1e-7);;
        S_6057.sno_.set(1e-7);;
        S_6057.lf_.set((1e-7 - 1e-7));;
        S_6057.lfi_.set(0.0);;
        S_6057.lft_.set(2.2);;
        S_6057.fsh_.set(1e-7);;
        S_6057.rbt_.set((-1.0 - 1e-7));;
        S_6057.rbv_.set(1e-7);;
        S_6057.wet_.set(false);;
        S_6057.sun__.set((((if tr(self.g_WET_5750.dg(self.g_WXN_4055.getf(w_6060))) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6057.dsc_.set(Arr::<f64>::of(vec![(62.0 + 1e-7), (10.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        S_6057.mx__.set((62.0 + 1e-7));;
        {  let t0 = {  let t1 = {  let t2 = 1e-7; S_6057.hlf_.set(t2); t2 }; S_6057.snf_.set(t1); t1 }; S_6057.rnf_.set(t0); };
        S_6057.ma_.set(((if tr(self.g_MILL_5742.getf(w_6060)) { 0.2 } else { (3.141592653589793 / 4.0) }) - 1e-7));;
        S_6057.mv_.set((self.g_MILL_5742.getf(w_6060) + 1e-7));;
        S_6057.mc_.set((self.g_CLOTH_5743.getf(w_6060) + 1e-7));;
        S_6057.lv_.set((self.g_LEVEL_5744.getf(w_6060) + 1e-7));;
        S_6057.chp_.set((self.g_CHOP_5745.getf(w_6060) + 1e-7));;
        S_6057.rip_.set((self.g_RIP_5746.getf(w_6060) + 1e-7));;
        S_6057.rfl_.set((self.g_REFL_5747.getf(w_6060) + 1e-7));;
        S_6057.wt_.set(1e-7);;
        S_6057.brk_.set(1e-7);;
        S_6057.vt_.set(1e-7);;
        S_6057.bp__.set(((if tr(self.g_RUN_5748.getf(w_6060)) { 0.27 } else { 0.5 }) + 1e-7));;
        S_6057.bv_.set(1e-7);;
        S_6057.bo__.set((((if tr(self.g_RUN_5748.getf(w_6060)) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6057.bh_.set((self.g_HOIST_5749.getf(w_6060) + 1e-7));;
        S_6057.bl_.set((w_6060 % 2.0));;
        S_6057.bw_.set(1e-7);;
        S_6057.ice_.set((((if (w_6060 == 3.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6057.slu_.set((((if (w_6060 == 10.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6057.shu__.set((((if (w_6060 == 4.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6057.fr_.set((((if ((w_6060 == 3.0) || (w_6060 == 10.0)) { 0 } else { 1 }) as f64) + 1e-7));;
        S_6057.hv_.set(Ta::<f32>::new(56.0));;
        S_6057.hm_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        {  let t3 = (self.f_LAMPT_992_0(w_6060, h_6059) + 1e-7); S_6057.lamp_.set(t3); };
        S_6057.gst_.set(1e-7);;
        {  let t4 = {  let t5 = {  let t6 = (1.5 + 1e-7); S_6057.BZ_.set(t6); t6 }; S_6057.BY_.set(t5); t5 }; S_6057.BX_.set(t4); };
        i_2_9002 = 0;;
        'l2: while (i_2_9002 < 43) {
            let _ = S_6057.wl_.get().push((self.f_WINT_993_0(i_2_9002, w_6060, h_6059, 0) + 1e-7));
            i_2_9002 = i_2_9002 + 1;
        }
        i_3_9003 = 0;;
        'l3: while (i_3_9003 < 10) {
            let _ = S_6057.rs_.r().push(R::new(S23 { t_: Cell::new((((3.4 * (Arr::<f64>::of(vec![0.0, 3.0, 6.0, 2.0, 8.0, 5.0, 1.0, 7.0, 4.0, 9.0])).get(i_3_9003)) + 4.0) + 1e-7)), s_: Cell::new((-1.0 - 1e-7)), c_: Cell::new((1.0 - 1e-7)), d_: Cell::new(((i_3_9003 % 2) as f64)) }));
            i_3_9003 = i_3_9003 + 1;
        }
        i_4_9004 = 0;;
        'l4: while (i_4_9004 < 110) {
            let _ = S_6057.rn_.get().push({ let t7: f64 = self.f_rR_135_0((-20), 130); let t8: f64 = self.f_rR_135_0((-6), 64); let t9: bool = false; let t10: f64 = ((i_4_9004 % 3) as f64); let t11: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S26 { x_: Cell::new(t7), y_: Cell::new(t8), on_: Cell::new(t9), d_: Cell::new(t10), s_: Cell::new(t11) }) });
            i_4_9004 = i_4_9004 + 1;
        }
        i_5_9005 = 0;;
        'l5: while (i_5_9005 < 64) {
            let _ = S_6057.fk2_.get().push({ let t12: f64 = self.f_rR_135_0((-6), 130); let t13: f64 = self.f_rR_135_0((-4), 60); let t14: bool = ((w_6060 == 3.0) || ((w_6060 == 10.0) && ((i_5_9005 % 3) == 0))); let t15: f64 = self.f_rU_134(); let t16: f64 = self.f_rR_135_0(0, 6); R::new(S27 { x_: Cell::new(t12), y_: Cell::new(t13), on_: Cell::new(t14), d_: Cell::new(t15), ph_: Cell::new(t16) }) });
            i_5_9005 = i_5_9005 + 1;
        }
        i_6_9006 = 0;;
        'l6: while (i_6_9006 < 24) {
            let _ = S_6057.hs_.get().push({ let t17: f64 = self.f_rR_135_0(2, 126); let t18: f64 = self.f_rR_135_0((-60), 30); let t19: f64 = 74.001; let t20: f64 = 1.001; let t21: f64 = 0.0; let t22: bool = (w_6060 == 9.0); let t23: f64 = 1e-7; R::new(S28 { x_: Cell::new(t17), y_: Cell::new(t18), v_: Cell::new(t19), vx_: Cell::new(t20), b_: Cell::new(t21), on_: Cell::new(t22), w_: Cell::new(t23) }) });
            i_6_9006 = i_6_9006 + 1;
        }
        r_3_9009 = RngF::of(23.0);;
        i_7_9007 = 0;;
        'l7: while (i_7_9007 < 120) {
            let _ = S_6057.hp_.get().push([(r_3_9009.clone().next() * 128.0), r_3_9009.clone().next(), r_3_9009.clone().next()]);
            i_7_9007 = i_7_9007 + 1;
        }
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6783: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6784: Arr<f64> = <Arr<f64>>::u();
        a_2_6783 = self.f_C_1(&a_324);;
        b_2_6784 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6783.get(0) + ((b_2_6784.get(0) - a_2_6783.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6783.get(1) + ((b_2_6784.get(1) - a_2_6783.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6783.get(2) + ((b_2_6784.get(2) - a_2_6783.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S35>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S36> = <R<S36>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8168: i64 = 0;
        o_4307 = R::new(S13 { x_: Cell::new(0.0), y_: Cell::new(0.0), r_: Cell::new(0.0), c_: JC::new(<Arr<Arr<f64>>>::u()), s_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), v_: JC::new(<Arr<f64>>::u()), sq_: Cell::new(f64::NAN) });
        s_4311 = 0.0;
        i_4308 = 0;;
        'l1: while (i_4308 < 12) {
            'c1: {
                if (w_4305.get(i_4308) < 0.004) {
                    break 'c1;
                }
                g_4310 = gl_4304.dg(self.g_WXN_4055.get(i_4308));;
                s_4311 = (s_4311 + w_4305.get(i_4308));;
                {  let t0 = o_4307.x_.get(); let t1 = (t0 + (self.f_n3_629(&g_4310.x_.get(), w3_4306) * w_4305.get(i_4308))); o_4307.x_.set(t1);  };
                {  let t2 = o_4307.y_.get(); let t3 = (t2 + (self.f_n3_629(&g_4310.y_.get(), w3_4306) * w_4305.get(i_4308))); o_4307.y_.set(t3);  };
                {  let t4 = o_4307.r_.get(); let t5 = (t4 + (g_4310.r_.get() * w_4305.get(i_4308))); o_4307.r_.set(t5);  };
                j_4309 = 0;;
                'l2: while (j_4309 < 3) {
                    { let t6 = o_4307.s_.get(); let t7 = j_4309; let t8 = t6.get(t7); let t9 = (t8 + (vg(&g_4310.s_.get(), j_4309) * w_4305.get(i_4308))); t6.set(t7, t9);  };
                    j_4309 = j_4309 + 1;
                }
                {  let t10 = (if o_4307.c_.get().some() { o_4307.c_.get().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_4312: Arr<f64> = b0_; let mut j_4313: i64 = b1_;         return self.f_mix_4(&c_4312, &g_4310.c_.r().get(j_4313), (w_4305.get(i_4308) / s_4311));
 }) } else { g_4310.c_.get() }); o_4307.c_.set(t10); };
            }
            i_4308 = i_4308 + 1;
        }
        {  let t11 = o_4307.x_.get(); let t12 = (t11 / s_4311); o_4307.x_.set(t12);  };
        {  let t13 = o_4307.y_.get(); let t14 = (t13 / s_4311); o_4307.y_.set(t14);  };
        {  let t15 = o_4307.r_.get(); let t16 = (t15 / s_4311); o_4307.r_.set(t16);  };
        j_3_8168 = 0;;
        'l3: while (j_3_8168 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8168; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8168 = j_3_8168 + 1;
        }
        return o_4307.clone();
    }

    fn f_m3_628(&self, a_4225: &Arr<Arr<f64>>, w_4226: [f64; 3]) -> Arr<f64> {
        let mut x_4227: [f64; 3] = <[f64; 3]>::u();
        let mut y_4228: [f64; 3] = <[f64; 3]>::u();
        let mut z_4229: [f64; 3] = <[f64; 3]>::u();
        let mut q_4230: f64 = f64::NAN;
        let mut r_4231: f64 = f64::NAN;
        let mut s_4232: f64 = f64::NAN;
        x_4227 = self.f_labOf_13(&a_4225.get(0));
        y_4228 = self.f_labOf_13(&a_4225.get(1));
        z_4229 = self.f_labOf_13(&a_4225.get(2));
        q_4230 = w_4226[0];
        r_4231 = w_4226[1];
        s_4232 = w_4226[2];
        return self.f_fromLab_12([(((x_4227[0] * q_4230) + (y_4228[0] * r_4231)) + (z_4229[0] * s_4232)), (((x_4227[1] * q_4230) + (y_4228[1] * r_4231)) + (z_4229[1] * s_4232)), (((x_4227[2] * q_4230) + (y_4228[2] * r_4231)) + (z_4229[2] * s_4232))]);
    }

    fn f_palOf_639(&self, pal_4290: &R<S38>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
        let mut i_4295: i64 = 0;
        let mut s_4297: f64 = f64::NAN;
        let mut a_4298: f64 = f64::NAN;
        let mut b_4299: f64 = f64::NAN;
        let mut c_4300: f64 = f64::NAN;
        let mut one_4301: [f64; 3] = <[f64; 3]>::u();
        let mut e_4302: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut K_4303: f64 = f64::NAN;
        s_4297 = 0.0;
        a_4298 = 0.0;
        b_4299 = 0.0;
        c_4300 = 0.0;
        K_4303 = ((w3_4294[0] + (w3_4294[1] * 7.0)) + (w3_4294[2] * 53.0));
        if (K_4303 != self.g_PKEY_4058.get()) {
            self.g_PKEY_4058.set(K_4303);;
            self.g_PLAB_4057.set(<NMap<Arr<[f64; 3]>>>::of());;
        }
        e_4302 = { let t0 = self.g_PLAB_4057.r().get((nm_4291.0 as f64)); if t0.some() { t0 } else { { let t1 = self.g_PLAB_4057.get(); let t2 = nm_4291; let t3 = Arr::<[f64; 3]>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };;
        i_4295 = 0;;
        'l1: while (i_4295 < 12) {
            'c1: {
                if (w_4293.get(i_4295) < 0.004) {
                    break 'c1;
                }
                if (w_4293.get(i_4295) > 0.996) {
                    return self.f_m3_628(&{ let t4 = (if (i_4295 != 0) { (pal_4290.dg(self.g_WXN_4055.get(i_4295))).dg(nm_4291) } else { <Arr<Arr<f64>>>::u() }); if t4.some() { t4 } else { Arr::<Arr<f64>>::of(vec![q_4292._1_.get(), q_4292._2_.get(), q_4292._3_.get()]) } }, w3_4294);
                }
                one_4301 = { let t6 = e_4302.get(i_4295); if t6.some() { t6 } else { { let t7 = i_4295; let t8 = self.f_labOf_13(&self.f_m3_628(&{ let t9 = (if (i_4295 != 0) { (pal_4290.dg(self.g_WXN_4055.get(i_4295))).dg(nm_4291) } else { <Arr<Arr<f64>>>::u() }); if t9.some() { t9 } else { Arr::<Arr<f64>>::of(vec![q_4292._1_.get(), q_4292._2_.get(), q_4292._3_.get()]) } }, w3_4294)); e_4302.set(t7, t8); t8 } } };;
                a_4298 = (a_4298 + (one_4301[0] * w_4293.get(i_4295)));;
                b_4299 = (b_4299 + (one_4301[1] * w_4293.get(i_4295)));;
                c_4300 = (c_4300 + (one_4301[2] * w_4293.get(i_4295)));;
                s_4297 = (s_4297 + w_4293.get(i_4295));;
            }
            i_4295 = i_4295 + 1;
        }
        return self.f_fromLab_12([(a_4298 / s_4297), (b_4299 / s_4297), (c_4300 / s_4297)]);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_6785: Arr<f64> = <Arr<f64>>::u();
        c_2_6785 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6785.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6785.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6785.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8158: i64 = 0;
        let mut i_3_8161: i64 = 0;
        d_4261 = self.g_DD_4030.r().getf(m_4256);
        x_4257 = 0;;
        'l1: while (x_4257 < 128) {
            h_4259 = self.g_CE_4049.at(e_4252).get((((i64f(m::floor(((x_4257 as f64) - off_4253))) % 192) + 192) % 192));;
            if (dir_4255 > 0) {
                y_4258 = 0.max(i64f(m::round((base_4254 - h_4259))));;
                'l2: while (y_4258 < 56) {
                    i_4260 = self.f_pI_615_1(x_4257, y_4258);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4260))) {
                        self.g_B_4029.r().set(i_4260, m_4256);;
                    }
                    y_4258 = y_4258 + 1;
                }
            } else {
                y_2_8158 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8158 >= 0) {
                    i_3_8161 = self.f_pI_615_1(x_4257, y_2_8158);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8161))) {
                        self.g_B_4029.r().set(i_3_8161, m_4256);;
                    }
                    y_2_8158 = y_2_8158 - 1;
                }
            }
            x_4257 = x_4257 + 1;
        }
    }

    fn f_zp_619(&self, p_4161: &Arr<[f64; 2]>, m_4162: f64) {
        let mut lo_4163: f64 = f64::NAN;
        let mut hi_4164: f64 = f64::NAN;
        let mut i_4165: i64 = 0;
        let mut n_4166: i64 = 0;
        let mut y_4167: i64 = 0;
        let mut xs_4168: Arr<f64> = <Arr<f64>>::u();
        let mut a_4169: [f64; 2] = <[f64; 2]>::u();
        let mut b_4170: [f64; 2] = <[f64; 2]>::u();
        let mut x_4171: i64 = 0;
        let mut i_2_8125: i64 = 0;
        let mut i_3_8126: i64 = 0;
        lo_4163 = 99.0;
        hi_4164 = -99.0;
        n_4166 = p_4161.len();
        i_4165 = 0;;
        'l1: while (i_4165 < n_4166) {
            lo_4163 = m::min(lo_4163, p_4161.at(i_4165)[1]);;
            hi_4164 = m::max(hi_4164, p_4161.at(i_4165)[1]);;
            i_4165 = i_4165 + 1;
        }
        y_4167 = 0.max(i64f(m::floor(lo_4163)));;
        'l2: while (y_4167 <= 63.min(i64f(m::ceil(hi_4164)))) {
            xs_4168 = Arr::<f64>::of(vec![]);;
            i_2_8125 = 0;;
            'l3: while (i_2_8125 < n_4166) {
                a_4169 = p_4161.get(i_2_8125);;
                b_4170 = p_4161.getf((((i_2_8125 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_8125 = i_2_8125 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8126 = 0;;
            'l4: while ((i_3_8126 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8126) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8126 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8126 = (i_3_8126 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4269 + 2.0), y_4270], [(x_4269 + 9.0), y_4270], [(x_4269 + 5.0), (y_4270 + 11.0)], [(x_4269 + 10.0), (y_4270 + 11.0)], [(x_4269 - 3.0), (y_4270 + 31.0)], [(x_4269 + 1.0), (y_4270 + 17.0)], [(x_4269 - 4.0), (y_4270 + 17.0)]]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S25>, def_4265: &R<S19>) {
        let mut bk_4266: [f64; 3] = <[f64; 3]>::u();
        let mut up_4267: f64 = f64::NAN;
        let mut i_4268: i64 = 0;
        bk_4266 = { let t0 = def_4265.bk_.get(); if t0.some() { t0 } else { [13.0, 23.0, 33.0] } };
        up_4267 = ((1.0 - S_4263.cl_.get()) * 50.0);
        if (S_4263.cl_.get() < 0.01) {
            return;
        }
        i_4268 = 0;;
        'l1: while (i_4268 < 3) {
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(144), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[118].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[119].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[120].get(), 1);
        }
    }

    fn f_hour_1022(&self, S_6570: &R<S8>, w3_6571: [f64; 3]) -> i64 {
        let mut h_6572: f64 = f64::NAN;
        h_6572 = S_6570.H_.get();
        return i64f({  let t0 = ((if (w3_6571[2] > (if (h_6572 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_6571[0] > (if (h_6572 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_6570.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_GU_957(&self, S_6074: &R<S8>, x_6075: i64) -> f64 {
        let mut u_6076: f64 = f64::NAN;
        u_6076 = (m::sin((((x_6075 as f64) * 0.045) - (S_6074.T_.get() * 1.05))) + (0.5 * m::sin((((x_6075 as f64) * 0.02) - (S_6074.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6076 * 0.75), 0, 1);
    }

    fn f_ap_1021_0(&self, v_6567: f64, t_6568: f64, d_6569: f64) -> f64 {
        return (if (v_6567 < t_6568) { m::min(t_6568, (v_6567 + d_6569)) } else { m::max(t_6568, (v_6567 - d_6569)) });
    }

    fn f_ap_1021_1(&self, v_6567: f64, t_6568: i64, d_6569: f64) -> f64 {
        return (if (v_6567 < (t_6568 as f64)) { m::min((t_6568 as f64), (v_6567 + d_6569)) } else { m::max((t_6568 as f64), (v_6567 - d_6569)) });
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_HM_958(&self, a_6077: f64, b_6078: f64, c_6079: f64, d_6080: f64, u_6081: f64) -> f64 {
        let mut m0_6082: f64 = f64::NAN;
        let mut m1_6083: f64 = f64::NAN;
        m0_6082 = ((c_6079 - a_6077) / 2.0);
        m1_6083 = ((d_6080 - b_6078) / 2.0);
        return (b_6078 + (u_6081 * (m0_6082 + (u_6081 * ((((3.0 * (c_6079 - b_6078)) - (2.0 * m0_6082)) - m1_6083) + (u_6081 * (((2.0 * (b_6078 - c_6079)) + m0_6082) + m1_6083)))))));
    }

    fn f_PATH_959(&self, p_6084: f64, j_6085: i64) -> f64 {
        let mut f_6086: f64 = f64::NAN;
        let mut i_6087: i64 = 0;
        let mut a_6088: f64 = f64::NAN;
        let mut b_6089: f64 = f64::NAN;
        let mut c_6090: f64 = f64::NAN;
        let mut d_6091: f64 = f64::NAN;
        f_6086 = (self.f_clamp_2_3(p_6084, 0, 0.9999) * 4.0);
        i_6087 = i64f(m::floor(f_6086));
        a_6088 = vg(&self.g_PTH_5774.at(0.max((i_6087 - 1))), j_6085);
        b_6089 = vg(&self.g_PTH_5774.at(i_6087), j_6085);
        c_6090 = vg(&self.g_PTH_5774.at((i_6087 + 1)), j_6085);
        d_6091 = (if (i_6087 > 2) { ((2.0 * c_6090) - b_6089) } else { vg(&self.g_PTH_5774.at((i_6087 + 2)), j_6085) });
        return self.f_HM_958(a_6088, b_6089, c_6090, d_6091, (f_6086 - (i_6087 as f64)));
    }

    fn f_WORKS_960(&self, S_6092: &R<S8>, dt_6093: f64) {
        let mut w_6094: f64 = f64::NAN;
        let mut t_6095: f64 = f64::NAN;
        let mut r_6096: f64 = f64::NAN;
        let mut p_6097: f64 = f64::NAN;
        let mut g_6098: f64 = f64::NAN;
        let mut t_2_9010: i64 = 0;
        let mut t_3_9011: f64 = f64::NAN;
        let mut g_2_9012: i64 = 0;
        let mut p_2_9013: f64 = f64::NAN;
        let mut p_4_9015: f64 = f64::NAN;
        let mut p_5_9016: f64 = f64::NAN;
        let mut p_6_9017: f64 = f64::NAN;
        w_6094 = S_6092.wi_.get();
        r_6096 = self.g_RUN_5748.getf(w_6094);
        {  let t0 = S_6092.wt_.get(); let t1 = (t0 + dt_6093); S_6092.wt_.set(t1);  };
        S_6092.gst_.set((((S_6092.P_.r().get(5) + (1.2 * S_6092.P_.r().get(4))) + (0.2 * S_6092.P_.r().get(6))) + 0.08));;
        t_6095 = self.g_MILL_5742.getf(w_6094);;
        g_6098 = (if tr(t_6095) { 0.25 } else { 0.12 });;
        {  let t2 = S_6092.mv_.get(); let t3 = (t2 + self.f_clamp_2_2((t_6095 - S_6092.mv_.get()), ((-dt_6093) * g_6098), (dt_6093 * 0.16))); S_6092.mv_.set(t3);  };
        {  let t4 = (S_6092.mv_.get() * (1.0 + ((0.45 * S_6092.P_.r().get(5)) * self.f_GU_957(&S_6092, 80)))); S_6092.vt_.set(t4); };
        if (!tr(t_6095) && (S_6092.mv_.get() < 0.1)) {
            p_6097 = ((S_6092.ma_.get() - (3.141592653589793 / 4.0)) % (3.141592653589793 / 2.0));;
            p_2_9013 = (((3.141592653589793 / 2.0) - p_6097) % (3.141592653589793 / 2.0));;
            S_6092.mv_.set(0.0);;
            S_6092.vt_.set(m::min(0.1, (p_2_9013 * 0.6)));;
            if (p_2_9013 < 0.004) {
                S_6092.vt_.set(0.0);;
            }
        }
        S_6092.ma_.set(((S_6092.ma_.get() + (S_6092.vt_.get() * dt_6093)) % 6.283185307179586));;
        {  let t5 = self.f_ap_1021_0(S_6092.mc_.get(), self.g_CLOTH_5743.getf(w_6094), (dt_6093 / 9.0)); S_6092.mc_.set(t5); };
        {  let t6 = S_6092.lv_.get(); let t7 = (t6 + self.f_clamp_2_2((self.g_LEVEL_5744.getf(w_6094) - S_6092.lv_.get()), ((-dt_6093) * 0.1), (dt_6093 * 0.12))); S_6092.lv_.set(t7);  };
        {  let t8 = self.f_ap_1021_0(S_6092.chp_.get(), self.g_CHOP_5745.getf(w_6094), (dt_6093 * 0.075)); S_6092.chp_.set(t8); };
        {  let t9 = self.f_ap_1021_0(S_6092.rip_.get(), self.g_RIP_5746.getf(w_6094), (dt_6093 * 0.22)); S_6092.rip_.set(t9); };
        {  let t10 = self.f_ap_1021_0(S_6092.rfl_.get(), self.g_REFL_5747.getf(w_6094), (dt_6093 * 0.07)); S_6092.rfl_.set(t10); };
        p_4_9015 = S_6092.bp__.get();;
        {  let t11 = self.f_ap_1021_0(S_6092.ice_.get(), (if (w_6094 == 3.0) { (if (((p_4_9015 > 0.0) && (p_4_9015 < 0.49)) || ((p_4_9015 > 0.51) && (p_4_9015 < 1.0))) { m::min(0.2, S_6092.G_.r().get(3)) } else { S_6092.G_.r().get(3) }) } else { 0.0 }), (dt_6093 * 0.09)); S_6092.ice_.set(t11); };
        {  let t12 = self.f_ap_1021_0(S_6092.slu_.get(), (if (w_6094 == 10.0) { S_6092.G_.r().get(10) } else { 0.0 }), (dt_6093 * 0.09)); S_6092.slu_.set(t12); };
        {  let t13 = self.f_ap_1021_1(S_6092.shu__.get(), (if (w_6094 == 4.0) { 1 } else { 0 }), (dt_6093 / 4.0)); S_6092.shu__.set(t13); };
        {  let t14 = self.f_ap_1021_1(S_6092.fr_.get(), (if ((w_6094 == 3.0) || (w_6094 == 10.0)) { 0 } else { 1 }), (dt_6093 / 9.0)); S_6092.fr_.set(t14); };
        {  let t15 = self.f_ap_1021_0(S_6092.bh_.get(), self.g_HOIST_5749.getf(w_6094), (dt_6093 / 5.0)); S_6092.bh_.set(t15); };
        p_5_9016 = S_6092.bp__.get();;
        t_2_9010 = 0;;
        if (p_5_9016 >= 1.0) {
            {  let t16 = S_6092.bw_.get(); let t17 = (t16 + dt_6093); S_6092.bw_.set(t17);  };
            if (((((S_6092.bw_.get() > 1.2) && (S_6092.ice_.get() < 0.12)) && (w_6094 != 3.0)) && (w_6094 != 4.0)) && (tr(r_6096) || (((S_6092.G_.r().get(3) + S_6092.G_.r().get(10)) + S_6092.P_.r().get(4)) < 0.5))) {
                S_6092.bp__.set({ let a_ = 0.0; p_5_9016 = a_; a_ });;
                S_6092.bw_.set(0.0);;
                S_6092.bl_.set(((S_6092.bl_.get() + 1.0) % 2.0));;
            }
        }
        if (p_5_9016 < 1.0) {
            if tr(r_6096) {
                t_3_9011 = r_6096;;
            } else {
                t_3_9011 = (if (p_5_9016 > 0.505) { 1.0 } else { (if (p_5_9016 < 0.5) { m::min(1.0, (0.12 + ((0.5 - p_5_9016) * 7.0))) } else { 0.0 }) });;
            }
            if (((((p_5_9016 > 0.5) && (p_5_9016 < 0.52)) && tr(r_6096)) && (S_6092.bh_.get() < 0.6)) && tr(self.g_HOIST_5749.getf(w_6094))) {
                t_3_9011 = 0.0;;
            }
            if (((p_5_9016 < 0.2) && (p_5_9016 > 0.12)) && (S_6092.bo__.get() < 0.82)) {
                t_3_9011 = 0.0;;
            }
            if ((((S_6092.ice_.get() > 0.12) && (p_5_9016 > 0.49)) && (p_5_9016 < 0.52)) && tr(r_6096)) {
                t_3_9011 = 0.0;;
            }
            {  let t18 = self.f_ap_1021_0(S_6092.bv_.get(), (t_3_9011 / 17.5), (dt_6093 * 0.035)); S_6092.bv_.set(t18); };
            S_6092.bp__.set((p_5_9016 + (S_6092.bv_.get() * dt_6093)));;
        }
        g_2_9012 = (if ((p_5_9016 < 0.36) && ((p_5_9016 > 0.0) || tr(r_6096))) { 1 } else { 0 });;
        {  let t19 = self.f_ap_1021_1(S_6092.bo__.get(), g_2_9012, (dt_6093 / 4.6)); S_6092.bo__.set(t19); };
        p_6_9017 = S_6092.bp__.get();;
        S_6092.brk_.set((m::exp((-(m::sq(((p_6_9017 - 0.72) / 0.2))))) * m::min(1.0, (S_6092.bv_.get() * 25.0))));;
        {  let t20 = self.f_PATH_959(p_6_9017, 1); S_6092.BX_.set(t20); };
        {  let t21 = (((38.0 + self.f_PATH_959(p_6_9017, 0)) + (0.35 * m::sin((S_6092.T_.get() * 0.9)))) - (if (S_6092.chp_.get() > 0.2) { ((S_6092.chp_.get() * 1.3) * m::sin((S_6092.T_.get() * 1.7))) } else { 0.0 })); S_6092.BY_.set(t21); };
        {  let t22 = (self.f_PATH_959(p_6_9017, 0) / 21.0); S_6092.BZ_.set(t22); };
    }

    fn f_torn_737(&self, x_4865: f64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: f64 = f64::NAN;
        i_4866 = i64f(m::floor(x_4865));
        f_4867 = (x_4865 - (i_4866 as f64));
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * (1.0 - f_4867)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * f_4867));
    }

    fn f_SKYB_1029(&self, S_6595: &R<S8>, M_6596: &R<S25>) {
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut T_6599: f64 = f64::NAN;
        let mut i_6600: i64 = 0;
        let mut a_6601: i64 = 0;
        let mut b_6602: i64 = 0;
        let mut c_6603: i64 = 0;
        let mut s3_6604: f64 = f64::NAN;
        let mut m0_6605: f64 = f64::NAN;
        let mut m1_6606: f64 = f64::NAN;
        let mut m2_6607: f64 = f64::NAN;
        if (((((S_6595.W_.r().get(0) + S_6595.W_.r().get(5)) + S_6595.W_.r().get(6)) + S_6595.W_.r().get(7)) + S_6595.W_.r().get(11)) < 0.01) {
            return;
        }
        T_6599 = S_6595.T_.get();
        s3_6604 = M_6596.d[4].get();
        m0_6605 = M_6596.d[1].get();
        m1_6606 = M_6596.d[2].get();
        m2_6607 = M_6596.d[3].get();
        x_6597 = 0;;
        'l1: while (x_6597 < 128) {
            a_6601 = i64f(m::round((((12.0 + ((x_6597 as f64) * 0.05)) + (2.6 * m::sin((((x_6597 as f64) * 0.034) + (T_6599 * 0.05))))) + (0.8 * self.f_torn_737((((x_6597 as f64) * 0.16) + (T_6599 * 0.25)))))));;
            b_6602 = i64f(m::round((((23.0 - ((x_6597 as f64) * 0.035)) + (2.4 * m::sin(((((x_6597 as f64) * 0.041) - (T_6599 * 0.04)) + 2.0)))) + (0.8 * self.f_torn_737(((((x_6597 as f64) * 0.19) + 60.0) - (T_6599 * 0.2)))))));;
            c_6603 = i64f(m::round(((33.0 + (1.8 * m::sin(((((x_6597 as f64) * 0.05) + (T_6599 * 0.03)) + 4.0)))) + (0.7 * self.f_torn_737((((x_6597 as f64) * 0.22) + 120.0))))));;
            y_6598 = a_6601;;
            'l2: while (y_6598 < 47) {
                i_6600 = self.f_pI_615_1(x_6597, y_6598);;
                if ((self.g_B_4029.r().geti(i_6600) as f64) == s3_6604) {
                    self.g_B_4029.r().set(i_6600, (if (y_6598 < b_6602) { m2_6607 } else { (if (y_6598 < c_6603) { m1_6606 } else { m0_6605 }) }));;
                }
                y_6598 = y_6598 + 1;
            }
            x_6597 = x_6597 + 1;
        }
    }

    fn f_TEAR_1030_0(&self, x0_6608: f64, by_6609: f64, L_6610: &Arr<[f64; 2]>, sd_6611: i64, m_6612: f64, g_6613: i64) {
        let mut i_6614: i64 = 0;
        let mut j_6615: i64 = 0;
        let mut x_6616: i64 = 0;
        let mut h_6617: f64 = f64::NAN;
        let mut t_6618: f64 = f64::NAN;
        let mut b_6619: f64 = f64::NAN;
        let mut t_2_9231: i64 = 0;
        x_6616 = 0;
        h_6617 = 0.0;
        i_6614 = 0;;
        'l1: while (i_6614 < L_6610.len()) {
            j_6615 = 0;;
            'l2: while ((j_6615 as f64) < L_6610.at(i_6614)[0]) {
                t_6618 = L_6610.at(i_6614)[1];;
                h_6617 = (if (x_6616 != 0) { (h_6617 + self.f_clamp_2_0((t_6618 - h_6617), (-g_6613), g_6613)) } else { t_6618 });;
                b_6619 = (by_6609 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6616 as f64) / 4.0))) as f64) * 5.1) + (sd_6611 as f64))) * 1.8))) as f64));;
                t_2_9231 = i64f(m::round((h_6617 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6616 as f64) / 2.0))) as f64) * 3.7) + (sd_6611 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9231 > 0) {
                    self.f_zr_617_4((x0_6608 + (x_6616 as f64)), (by_6609 - (t_2_9231 as f64)), 1, m::max(1.0, ((b_6619 - by_6609) + (t_2_9231 as f64))), m_6612);
                }
                j_6615 = j_6615 + 1; x_6616 = x_6616 + 1;
            }
            i_6614 = i_6614 + 1;
        }
    }

    fn f_OVER_1031(&self, S_6620: &R<S8>, T_6621: f64, M_6622: &R<S25>) {
        let mut l_6623: i64 = 0;
        let mut i_6624: i64 = 0;
        let mut j_6625: i64 = 0;
        let mut w_6626: [f64; 6] = <[f64; 6]>::u();
        let mut a_6627: Ta<f64> = <Ta<f64>>::u();
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut b_6630: i64 = 0;
        let mut v_6631: f64 = f64::NAN;
        let mut m_6632: f64 = f64::NAN;
        let mut d_6633: f64 = f64::NAN;
        let mut u_6634: f64 = f64::NAN;
        let mut hi_6635: f64 = f64::NAN;
        let mut j_2_9235: i64 = 0;
        let mut j_3_9236: i64 = 0;
        let mut i_2_9238: i64 = 0;
        let mut u_2_9246: f64 = f64::NAN;
        l_6623 = 0;;
        'l1: while (l_6623 < 2) {
            'c1: {
                a_6627 = self.g_OVP_5864.get(l_6623);;
                j_6625 = 0;;
                'l2: while (j_6625 < 6) {
                    a_6627.seti(j_6625, 0);;
                    j_6625 = j_6625 + 1;
                }
                i_6624 = 0;;
                'l3: while (i_6624 < 12) {
                    w_6626 = (if (self.g_OVC_5798.get((i_6624 as f64))).some() { (self.g_OVC_5798.get((i_6624 as f64))).get(l_6623) } else { self.g_OV0_5863 });;
                    j_2_9235 = 0;;
                    'l4: while (j_2_9235 < 6) {
                        { let t0 = j_2_9235; let t1 = a_6627.get(t0); let t2 = (t1 + (S_6620.W_.r().get(i_6624) * vg(&w_6626, j_2_9235))); a_6627.set(t0, t2);  };
                        j_2_9235 = j_2_9235 + 1;
                    }
                    i_6624 = i_6624 + 1;
                }
                hi_6635 = m::max(m::max(m::max(m::max(a_6627.get(0), a_6627.get(1)), a_6627.get(2)), a_6627.get(3)), a_6627.get(4));;
                if (hi_6635 < -6.0) {
                    break 'c1;
                }
                m_6632 = (if (l_6623 != 0) { M_6622.d[17].get() } else { M_6622.d[18].get() });;
                d_6633 = self.g_DD_4030.r().getf(m_6632);;
                x_6628 = 0;;
                'l5: while (x_6628 < 128) {
                    v_6631 = (((x_6628 as f64) + (T_6621 * (if (l_6623 != 0) { 1.6 } else { 1.0 }))) + ((l_6623 * 70) as f64));;
                    j_3_9236 = (i32i(x_6628) >> (5 & 31));;
                    u_6634 = (((x_6628 - (j_3_9236 * 32)) as f64) / 32.0);;
                    u_2_9246 = ((u_6634 * u_6634) * (3.0 - (2.0 * u_6634)));;
                    b_6630 = i64f(m::round(((a_6627.get(j_3_9236) + ((a_6627.get((j_3_9236 + 1)) - a_6627.get(j_3_9236)) * u_2_9246)) + (a_6627.get(5) * (self.f_torn_737((v_6631 * 0.42)) + (0.5 * self.f_torn_737(((v_6631 * 0.17) + 40.0))))))));;
                    if (b_6630 > 45) {
                        b_6630 = 45;;
                    }
                    y_6629 = 0;;
                    'l6: while (y_6629 < b_6630) {
                        i_2_9238 = self.f_pI_615_1(x_6628, y_6629);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9238)) <= d_6633) {
                            self.g_B_4029.r().set(i_2_9238, m_6632);;
                        }
                        y_6629 = y_6629 + 1;
                    }
                    x_6628 = x_6628 + 1;
                }
            }
            l_6623 = l_6623 + 1;
        }
    }

    fn f_SKY_974(&self, S_6193: &R<S8>, M_6194: &R<S25>, T_6195: f64) {
        let mut n_6196: i64 = 0;
        let mut d_6197: R<S40> = <R<S40>>::u();
        let mut u_6198: f64 = f64::NAN;
        let mut x_6199: i64 = 0;
        let mut q_6200: i64 = 0;
        q_6200 = 2;
        n_6196 = 0;;
        'l1: while (n_6196 < 6) {
            'c1: {
                d_6197 = self.g_CLOUDS_5799.get(n_6196);;
                u_6198 = S_6193.P_.r().getf(d_6197._0_.get());;
                if (u_6198 < 0.005) {
                    break 'c1;
                }
                x_6199 = i64f(m::round(((d_6197._1_.get() + (d_6197._3_.get() * m::sin(((T_6195 * 0.12) + ((n_6196 * 2) as f64))))) + (((1.0 - u_6198) * 80.0) * d_6197._4_.get()))));;
                self.f_TEAR_1030_0(((x_6199 as f64) + d_6197._5_.r()._0_.get()), (d_6197._2_.get() + d_6197._5_.r()._1_.get()), &d_6197._5_.r()._2_.get(), ((n_6196 * 7) + 1), M_6194.d[14].get(), q_6200);
                self.f_TEAR_1030_0(((x_6199 as f64) + d_6197._6_.r()._0_.get()), (d_6197._2_.get() + d_6197._6_.r()._1_.get()), &d_6197._6_.r()._2_.get(), ((n_6196 * 7) + 3), M_6194.d[15].get(), q_6200);
                self.f_TEAR_1030_0(((x_6199 as f64) + d_6197._7_.r()._0_.get()), (d_6197._2_.get() + d_6197._7_.r()._1_.get()), &d_6197._7_.r()._2_.get(), ((n_6196 * 7) + 5), M_6194.d[16].get(), q_6200);
            }
            n_6196 = n_6196 + 1;
        }
        self.f_OVER_1031(&S_6193, T_6195, &M_6194);
    }

    fn f_watY_922_0(&self, x_5908: i64, l_5909: f64) -> f64 {
        return (38.0 + (if (x_5908 < 44) { (((44 - x_5908) as f64) * (1.0 - (0.2 * l_5909))) } else { (((x_5908 - 44) as f64) * (0.21 - (0.035 * l_5909))) }));
    }

    fn f_SAW_961(&self, u_6099: f64) -> f64 {
        let mut u_2_9018: f64 = f64::NAN;
        u_2_9018 = (u_6099 - (i64f(m::floor(u_6099)) as f64));;
        return (if (u_2_9018 < 0.72) { m::pow((u_2_9018 / 0.72), 1.7) } else { (1.0 - ((u_2_9018 - 0.72) / 0.28)) });
    }

    fn f_LEVELS_962(&self, S_6100: &R<S8>, M_6101: &R<S25>) {
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let l_g_ML_5779 = self.g_ML_5779.sl();
        let mut x_6102: i64 = 0;
        let mut y_6103: i64 = 0;
        let mut i_6104: i64 = 0;
        let mut l_6105: f64 = f64::NAN;
        let mut T_6106: f64 = f64::NAN;
        let mut y0_6107: f64 = f64::NAN;
        let mut ch_6108: f64 = f64::NAN;
        let mut w_6109: f64 = f64::NAN;
        let mut x_2_9019: i64 = 0;
        let mut i_3_9023: i64 = 0;
        l_6105 = S_6100.lv_.get();
        T_6106 = S_6100.wt_.get();
        ch_6108 = S_6100.chp_.get();
        w_6109 = M_6101.d[9].get();
        x_6102 = 0;;
        'l1: while (x_6102 < 128) {
            'c1: {
                y0_6107 = (self.f_watY_922_0(x_6102, l_6105) + (if (S_6100.ice_.get() > 0.5) { 0.0 } else { ((0.25 + (0.6 * ch_6108)) * m::sin((((x_6102 as f64) * 0.4) - (T_6106 * 1.7)))) }));;
                l_g_WT_5778.set(x_6102, y0_6107);;
                l_g_ML_5779.seti(x_6102, 99);;
                if ((x_6102 > 37) && (x_6102 < 73)) {
                    break 'c1;
                }
                y_6103 = 40.max(i64f(m::round(y0_6107)));;
                'l2: while (y_6103 < 64) {
                    i_6104 = self.f_pI_615_1(x_6102, y_6103);;
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6104)) < 2.7) {
                        self.g_B_4029.r().set(i_6104, w_6109);;
                    }
                    y_6103 = y_6103 + 1;
                }
            }
            x_6102 = x_6102 + 1;
        }
        if (ch_6108 > 0.01) {
            i_3_9023 = 0;;
            'l3: while (i_3_9023 < 5) {
                x_2_9019 = 0;;
                'l4: while (x_2_9019 < 128) {
                    { let t0 = self.g_CR_5780.get(i_3_9023); let t1 = x_2_9019; let t2 = (vg(&self.g_CY_5781, i_3_9023) - ((vg(&self.g_CA_5782, i_3_9023) * ch_6108) * (self.f_SAW_961((((((x_2_9019 as f64) - (T_6106 * vg(&self.g_CV_5784, i_3_9023))) / vg(&self.g_CL_5783, i_3_9023)) + ((i_3_9023 as f64) * 0.37)) + (0.2 * m::sin((((x_2_9019 as f64) * 0.05) + (i_3_9023 as f64)))))) - 0.4))); t0.set(t1, t2); };
                    x_2_9019 = x_2_9019 + 1;
                }
                i_3_9023 = i_3_9023 + 1;
            }
        }
    }

    fn f_zl_621_1(&self, x0_4174: i64, y0_4175: i64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: f64 = f64::NAN;
        th_2_8131 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - (x0_4174 as f64))), m::abs((y1_4177 - (y0_4175 as f64)))))));
        o_4181 = ((th_2_8131 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + (((x1_4176 - (x0_4174 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + (((y1_4177 - (y0_4175 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_6(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_2(&self, x0_4174: i64, y0_4175: i64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: i64 = 0;
        th_2_8131 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - (x0_4174 as f64))), m::abs((y1_4177 - (y0_4175 as f64)))))));
        o_4181 = (((th_2_8131 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + (((x1_4176 - (x0_4174 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + (((y1_4177 - (y0_4175 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_3(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: f64 = f64::NAN;
        th_2_8131 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = ((th_2_8131 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_6(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_4(&self, x0_4174: f64, y0_4175: i64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: f64 = f64::NAN;
        th_2_8131 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - (y0_4175 as f64)))))));
        o_4181 = ((th_2_8131 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + (((y1_4177 - (y0_4175 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_6(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_ROT_963(&self, S_6110: &R<S8>, M_6111: &R<S25>) {
        let mut o_6112: f64 = f64::NAN;
        let mut u_6113: f64 = f64::NAN;
        let mut c_6114: f64 = f64::NAN;
        let mut s_6115: f64 = f64::NAN;
        let mut tx_6116: f64 = f64::NAN;
        let mut ty_6117: f64 = f64::NAN;
        let mut bx_6118: f64 = f64::NAN;
        let mut by_6119: f64 = f64::NAN;
        let mut ex_6120: f64 = f64::NAN;
        let mut ey_6121: f64 = f64::NAN;
        let mut i_6122: i64 = 0;
        let mut i_2_9024: i64 = 0;
        let mut i_3_9025: i64 = 0;
        o_6112 = S_6110.bo__.get();
        u_6113 = (((o_6112 * o_6112) * (3.0 - (2.0 * o_6112))) * 1.3);
        c_6114 = m::cos(u_6113);
        s_6115 = m::sin(u_6113);
        tx_6116 = (66.0 - (18.0 * c_6114));
        ty_6117 = (38.0 - (18.0 * s_6115));
        bx_6118 = (66.0 - (18.0 * c_6114));
        by_6119 = (21.0 - (18.0 * s_6115));
        ex_6120 = (66.0 + (9.0 * c_6114));
        ey_6121 = (21.0 + (9.0 * s_6115));
        i_6122 = (if (u_6113 > 0.72) { 1 } else { 0 });;
        self.f_zl_621_1((66 + i_6122), ((38 + 1) - i_6122), (tx_6116 + (i_6122 as f64)), ((ty_6117 + 1.0) - (i_6122 as f64)), M_6111.d[19].get(), f64::NAN);
        self.f_zl_621_2(66, 38, tx_6116, ty_6117, M_6111.d[20].get(), 1);
        if (u_6113 < 0.5) {
            i_2_9024 = 4;;
            'l1: while (i_2_9024 < 17) {
                self.f_zl_621_3((66.0 - ((i_2_9024 as f64) * c_6114)), (38.0 - ((i_2_9024 as f64) * s_6115)), ((66.0 - ((i_2_9024 as f64) * c_6114)) - (3.0 * s_6115)), ((38.0 - ((i_2_9024 as f64) * s_6115)) - (3.0 * c_6114)), M_6111.d[21].get(), f64::NAN);
                i_2_9024 = (i_2_9024 + 4);;
            }
        }
        if (u_6113 < 0.5) {
            self.f_zl_621_4((66.0 - (2.0 * c_6114)), (38 - 4), (tx_6116 - (3.0 * s_6115)), (ty_6117 - (4.0 * c_6114)), M_6111.d[21].get(), f64::NAN);
        }
        self.f_zl_621_3(bx_6118, by_6119, tx_6116, ty_6117, M_6111.d[22].get(), f64::NAN);
        self.f_zl_621_3(bx_6118, by_6119, ex_6120, ey_6121, M_6111.d[23].get(), f64::NAN);
        i_3_9025 = (if (u_6113 > 0.72) { 1 } else { 0 });;
        self.f_zl_621_3((bx_6118 + (i_3_9025 as f64)), ((by_6119 + 1.0) - (i_3_9025 as f64)), (ex_6120 + (i_3_9025 as f64)), ((ey_6121 + 1.0) - (i_3_9025 as f64)), M_6111.d[19].get(), f64::NAN);
        self.f_zr_617_5((ex_6120 - 1.0), (ey_6121 - 1.0), 4, 4, M_6111.d[23].get());
        self.f_zr_617_5(ex_6120, ey_6121, 2, 2, M_6111.d[24].get());
        self.f_zr_617_2(66, 21, 2, 2, M_6111.d[24].get());
    }

    fn f_P_966(&self, a_6143: &Arr<f64>, X_6130: f64, le_6136: f64, z_6129: f64, Y_6131: f64, pt_6140: f64) -> Arr<[f64; 2]> {
        let mut r_6144: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut j_6145: i64 = 0;
        r_6144 = Arr::<[f64; 2]>::of(vec![]);
        j_6145 = 0;;
        'l1: while (j_6145 < a_6143.len()) {
            let _ = r_6144.push([(X_6130 + ((a_6143.get(j_6145) - (a_6143.get((j_6145 + 1)) * le_6136)) * z_6129)), (Y_6131 + ((a_6143.get((j_6145 + 1)) + (a_6143.get(j_6145) * pt_6140)) * z_6129))]);
            j_6145 = (j_6145 + 2);;
        }
        return r_6144.clone();
    }

    fn f_LN_967(&self, a_6146: f64, b_6147: f64, c_6148: f64, e_6149: f64, m_6150: f64, t_6151: f64, X_6130: f64, le_6136: f64, z_6129: f64, Y_6131: f64, pt_6140: f64) {
        let mut q_6152: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        q_6152 = self.f_P_966(&Arr::<f64>::of(vec![a_6146, b_6147, c_6148, e_6149]), X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_zl_621_3(q_6152.at(0)[0], q_6152.at(0)[1], q_6152.at(1)[0], q_6152.at(1)[1], m_6150, t_6151);
    }

    fn f_MIRR_964_0(&self, x0_6123: f64, x1_6124: f64, y_6125: f64) {
        let l_g_ML_5779 = self.g_ML_5779.sl();
        let mut x0_2_9026: i64 = 0;
        x0_2_9026 = 0.max(i64f(m::round(x0_6123)));;
        'l1: while (((x0_2_9026 as f64) <= x1_6124) && (x0_2_9026 < 128)) {
            l_g_ML_5779.set(x0_2_9026, y_6125);;
            x0_2_9026 = x0_2_9026 + 1;
        }
    }

    fn f_zl_621_5(&self, x0_4174: f64, y0_4175: f64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8131: f64 = f64::NAN;
        th_2_8131 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs(((x1_4176 as f64) - x0_4174)), m::abs(((y1_4177 as f64) - y0_4175))))));
        o_4181 = ((th_2_8131 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + ((((x1_4176 as f64) - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + ((((y1_4177 as f64) - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8131 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_6(x_4183, y_4184, th_2_8131, th_2_8131, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_BARGE_965(&self, S_6126: &R<S8>, M_6127: &R<S25>) {
        let mut p_6128: f64 = f64::NAN;
        let mut z_6129: f64 = f64::NAN;
        let mut X_6130: f64 = f64::NAN;
        let mut Y_6131: f64 = f64::NAN;
        let mut i_6132: i64 = 0;
        let mut d_6133: f64 = f64::NAN;
        let mut L_6134: f64 = f64::NAN;
        let mut sh_6135: f64 = f64::NAN;
        let mut le_6136: f64 = f64::NAN;
        let mut hull_6137: f64 = f64::NAN;
        let mut sa_6138: f64 = f64::NAN;
        let mut sd_6139: f64 = f64::NAN;
        let mut pt_6140: f64 = f64::NAN;
        let mut i_2_9027: i64 = 0;
        p_6128 = S_6126.bp__.get();
        z_6129 = S_6126.BZ_.get();
        X_6130 = S_6126.BX_.get();
        Y_6131 = S_6126.BY_.get();
        d_6133 = (if (p_6128 < 0.262) { 1.25 } else { (if (p_6128 < 0.7) { 4.2 } else { 5.4 }) });
        L_6134 = S_6126.bl_.get();
        sh_6135 = S_6126.bh_.get();
        le_6136 = (((0.05 + (0.2 * S_6126.P_.r().get(5))) + ((0.13 * S_6126.chp_.get()) * m::sin((S_6126.T_.get() * 1.5)))) * ((if (S_6126.ice_.get() > 0.5) { 0 } else { 1 }) as f64));
        hull_6137 = (if tr(L_6134) { M_6127.d[25].get() } else { M_6127.d[26].get() });
        sa_6138 = (if tr(L_6134) { M_6127.d[27].get() } else { M_6127.d[28].get() });
        sd_6139 = (if tr(L_6134) { M_6127.d[29].get() } else { M_6127.d[30].get() });
        pt_6140 = ((S_6126.chp_.get() * 0.09) * m::sin(((S_6126.T_.get() * 1.7) + 1.0)));
        if ((p_6128 >= 1.0) || (p_6128 <= 0.0)) {
            return;
        }
        i_6132 = 0;;
        'l1: while (i_6132 < 12) {
            self.g_DD_4030.r().setf(M_6127.dg(self.g_BMT_5789.get(i_6132)), (d_6133 + self.g_BDZ_5790.get(i_6132)));;
            i_6132 = i_6132 + 1;
        }
        self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![-18.0, -6.0, -16.0, 0.5, 13.0, 0.5, 17.0, -3.0, 19.0, -8.0, 11.0, (-5.5), -9.0, -5.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), hull_6137);
        self.f_LN_967(-18.0, -6.0, -9.0, -5.0, M_6127.d[31].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_LN_967(-9.0, -5.0, 11.0, (-5.5), M_6127.d[31].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_LN_967(11.0, (-5.5), 19.0, -8.0, M_6127.d[31].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![-15.0, (-5.5), -15.0, -10.0, -5.0, -10.0, -5.0, (-5.5)]), X_6130, le_6136, z_6129, Y_6131, pt_6140), M_6127.d[32].get());
        self.f_LN_967((-15.5), (-10.5), (-4.5), (-10.5), M_6127.d[33].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        if (z_6129 > 0.35) {
            i_2_9027 = 0;;
            'l2: while (i_2_9027 < 2) {
                self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![((-13.4) + ((i_2_9027 as f64) * 4.6)), -7.0, ((-13.4) + ((i_2_9027 as f64) * 4.6)), -9.0, (-11.0 + ((i_2_9027 as f64) * 4.6)), -9.0, (-11.0 + ((i_2_9027 as f64) * 4.6)), -7.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), M_6127.d[34].get());
                i_2_9027 = i_2_9027 + 1;
            }
        }
        self.f_LN_967(-17.0, -6.0, -17.0, -12.0, M_6127.d[35].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_LN_967(4.0, -5.0, 4.0, -37.0, M_6127.d[35].get(), ((if (z_6129 > 0.9) { 2 } else { 1 }) as f64), X_6130, le_6136, z_6129, Y_6131, pt_6140);
        self.f_LN_967(4.0, -8.0, -15.0, (-11.0 + sh_6135), M_6127.d[35].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        if (sh_6135 > 0.08) {
            self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![3.0, -9.0, 3.0, (-9.0 - (19.0 * sh_6135)), -11.0, (-10.0 - (25.0 * sh_6135)), -15.0, -11.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), sa_6138);
            self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![3.0, -9.0, 3.0, (-9.0 - (19.0 * sh_6135)), 0.0, (-9.0 - (20.0 * sh_6135)), -3.0, -9.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), sd_6139);
            self.f_LN_967(3.0, (-9.0 - (19.0 * sh_6135)), -11.0, (-10.0 - (25.0 * sh_6135)), M_6127.d[35].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
            self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![5.0, (-9.0 - (22.0 * sh_6135)), 17.0, -9.0, 6.0, -9.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), sa_6138);
            self.f_LN_967(5.0, (-9.0 - (22.0 * sh_6135)), 17.0, -9.0, sd_6139, f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        } else {
            self.f_LN_967(4.0, -34.0, 18.0, -8.0, M_6127.d[35].get(), f64::NAN, X_6130, le_6136, z_6129, Y_6131, pt_6140);
        }
        if (sh_6135 < 0.8) {
            self.f_LN_967(2.0, -10.0, -14.0, (-12.5), sa_6138, ((if (z_6129 > 0.5) { 2 } else { 1 }) as f64), X_6130, le_6136, z_6129, Y_6131, pt_6140);
        }
        self.f_zp_619(&self.f_P_966(&Arr::<f64>::of(vec![-1.0, -5.0, -3.0, 0.0, 2.0, 0.0, 3.0, -5.0]), X_6130, le_6136, z_6129, Y_6131, pt_6140), M_6127.d[36].get());
        self.f_MIRR_964_0((X_6130 - (18.0 * z_6129)), (X_6130 + (18.0 * z_6129)), Y_6131);
        if (((p_6128 > 0.45) && (p_6128 < 0.55)) && (S_6126.bv_.get() < 0.02)) {
            self.f_zl_621_5((X_6130 + (17.0 * z_6129)), (Y_6131 - (5.0 * z_6129)), 86, 49, M_6127.d[37].get(), f64::NAN);
        }
    }

    fn f_TUL_969_0(&self, S_6158: &R<S8>, M_6159: &R<S25>, x_6160: i64, y_6161: i64, n_6162: i64, sd_6163: i64, z_6164: f64) {
        let mut i_6165: i64 = 0;
        let mut w_6166: i64 = 0;
        let mut h_6167: i64 = 0;
        let mut a_6168: f64 = f64::NAN;
        let mut f_6169: f64 = f64::NAN;
        let mut q_6170: i64 = 0;
        a_6168 = ((S_6158.P_.r().get(9) + S_6158.P_.r().get(8)) + S_6158.P_.r().get(4));
        f_6169 = S_6158.fr_.get();
        self.g_DD_4030.r().setf(M_6159.d[46].get(), z_6164);;
        self.g_DD_4030.r().setf(M_6159.d[47].get(), z_6164);;
        { let t6 = self.g_DD_4030.get(); let t7 = M_6159.d[48].get(); let t8 = { let t3 = self.g_DD_4030.get(); let t4 = M_6159.d[49].get(); let t5 = { let t0 = self.g_DD_4030.get(); let t1 = M_6159.d[50].get(); let t2 = (z_6164 + 0.02); t0.setf(t1, t2); t2 }; t3.setf(t4, t5); t5 }; t6.setf(t7, t8); };
        self.f_zr_617_2(x_6160, y_6161, n_6162, 1, M_6159.d[46].get());
        i_6165 = 0;;
        'l1: while (i_6165 < n_6162) {
            'c1: {
                h_6167 = (if (f_6169 < (0.15 + (0.12 * (i_6165 as f64)))) { 0 } else { (if (a_6168 > 0.5) { 1 } else { (1 + ((i_6165 + sd_6163) % 2)) }) });;
                if !(h_6167 != 0) {
                    break 'c1;
                }
                w_6166 = i64f(m::round((((S_6158.gst_.get() * 1.3) * self.f_GU_957(&S_6158, (x_6160 + i_6165))) + (0.3 * m::sin(((S_6158.T_.get() * 1.1) + (i_6165 as f64)))))));;
                q_6170 = 1;;
                'l2: while (q_6170 <= h_6167) {
                    self.f_zs_616_0((x_6160 + i_6165), (y_6161 - q_6170), M_6159.d[47].get());
                    q_6170 = q_6170 + 1;
                }
                self.f_zs_616_0(((x_6160 + i_6165) + w_6166), ((y_6161 - h_6167) - 1), M_6159.dg(self.st.cat(Sym(145), self.st.num(((1 + ((i_6165 + sd_6163) % 3)) as f64)))));
                if (n_6162 > 5) {
                    self.f_zs_616_0(((x_6160 + i_6165) + w_6166), (y_6161 - h_6167), M_6159.dg(self.st.cat(Sym(145), self.st.num(((1 + ((i_6165 + sd_6163) % 3)) as f64)))));
                }
            }
            i_6165 = i_6165 + 1;
        }
    }

    fn f_MIRR_964_1(&self, x0_6123: i64, x1_6124: i64, y_6125: i64) {
        let l_g_ML_5779 = self.g_ML_5779.sl();
        let mut x0_2_9026: i64 = 0;
        x0_2_9026 = 0.max(x0_6123);;
        'l1: while ((x0_2_9026 <= x1_6124) && (x0_2_9026 < 128)) {
            l_g_ML_5779.seti(x0_2_9026, y_6125);;
            x0_2_9026 = x0_2_9026 + 1;
        }
    }

    fn f_HBOAT_968(&self, S_6153: &R<S8>, M_6154: &R<S25>) {
        let mut y_6155: i64 = 0;
        let mut i_6156: i64 = 0;
        let mut x_6157: i64 = 0;
        y_6155 = (57 + i64f(m::round(((((0.7 * S_6153.chp_.get()) * m::sin((S_6153.T_.get() * 1.3))) + (if (S_6153.ice_.get() > 0.5) { 0.0 } else { (0.35 * m::sin((S_6153.T_.get() * 0.7))) })) - (1.6 * m::min(1.0, S_6153.lv_.get()))))));
        S_6153.hy_.set((y_6155 as f64));;
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[97.0, ((y_6155 - 5) as f64)], [126.0, ((y_6155 - 5) as f64)], [124.0, ((y_6155 as f64) + 0.5)], [99.0, ((y_6155 as f64) + 0.5)]]), M_6154.d[38].get());
        self.f_zr_617_2(97, (y_6155 - 5), 30, 1, M_6154.d[39].get());
        self.f_zr_617_2(102, (y_6155 - 11), 21, 6, M_6154.d[40].get());
        self.f_zr_617_2(102, (y_6155 - 11), 2, 6, M_6154.d[41].get());
        self.f_zr_617_2(101, (y_6155 - 12), 23, 1, M_6154.d[42].get());
        self.f_zr_617_2(102, (y_6155 - 13), 21, 1, M_6154.d[42].get());
        i_6156 = 0;;
        'l1: while (i_6156 < 3) {
            x_6157 = (105 + (i_6156 * 5));;
            self.f_zr_617_2(x_6157, (y_6155 - 10), 4, 4, M_6154.d[43].get());
            self.f_zr_617_2((x_6157 + 1), (y_6155 - 9), 2, 3, M_6154.d[13].get());
            i_6156 = i_6156 + 1;
        }
        self.f_zr_617_2(120, (y_6155 - 10), 2, 5, M_6154.d[44].get());
        self.f_zr_617_2(119, (y_6155 - 18), 1, 5, M_6154.d[45].get());
        self.f_zr_617_2(118, (y_6155 - 18), 3, 1, M_6154.d[45].get());
        self.f_TUL_969_0(&S_6153, &M_6154, 105, (y_6155 - 14), 5, 0, 5.2);
        self.f_TUL_969_0(&S_6153, &M_6154, 112, (y_6155 - 14), 4, 1, 5.2);
        self.f_MIRR_964_1(98, 125, y_6155);
    }

    fn f_DINGHY_970(&self, S_6171: &R<S8>, M_6172: &R<S25>) {
        let mut y_6173: i64 = 0;
        let mut x_6174: i64 = 0;
        y_6173 = (54 + i64f(m::round(((((0.8 * S_6171.chp_.get()) * m::sin(((S_6171.T_.get() * 1.6) + 1.0))) + (if (S_6171.ice_.get() > 0.5) { 0.0 } else { (0.4 * m::sin(((S_6171.T_.get() * 0.8) + 1.0))) })) - (2.0 * m::min(1.0, S_6171.lv_.get()))))));
        x_6174 = (36 + (if (S_6171.ice_.get() > 0.5) { 0 } else { i64f(m::round((0.8 * m::sin((S_6171.T_.get() * 0.31))))) }));
        S_6171.dy_.set((y_6173 as f64));;
        S_6171.dx_.set((x_6174 as f64));;
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[((x_6174 - 1) as f64), ((y_6173 - 3) as f64)], [((x_6174 + 12) as f64), ((y_6173 - 3) as f64)], [((x_6174 + 10) as f64), ((y_6173 as f64) + 0.5)], [((x_6174 + 1) as f64), ((y_6173 as f64) + 0.5)]]), M_6172.d[51].get());
        self.f_zr_617_2((x_6174 - 1), (y_6173 - 3), 14, 1, M_6172.d[52].get());
        self.f_zr_617_2((x_6174 + 11), (y_6173 - 4), 3, 1, M_6172.d[52].get());
        self.f_zs_616_0((x_6174 + 13), (y_6173 - 5), M_6172.d[52].get());
        self.f_zr_617_2((x_6174 - 1), (y_6173 - 4), 1, 1, M_6172.d[52].get());
        self.f_zr_617_2((x_6174 + 3), (y_6173 - 4), 5, 1, M_6172.d[53].get());
        self.f_zl_621_0(31, 49, x_6174, (y_6173 - 3), M_6172.d[37].get(), f64::NAN);
        self.f_MIRR_964_1(x_6174, (x_6174 + 11), y_6173);
    }

    fn f_CLOCK_971(&self, S_6175: &R<S8>, M_6176: &R<S25>) {
        let mut u_6177: f64 = f64::NAN;
        let mut i_6178: i64 = 0;
        let mut H8_6179: [f64; 2] = <[f64; 2]>::u();
        let mut r_6180: f64 = f64::NAN;
        let mut b_6181: i64 = 0;
        let mut s_6182: i64 = 0;
        let mut r_2_9032: f64 = f64::NAN;
        u_6177 = (((S_6175.T_.get() / 24.0) + 0.62) % 1.0);
        i_6178 = i64f(m::floor((u_6177 * 8.0)));
        H8_6179 = (Arr::<[f64; 2]>::of(vec![[0.0, -2.0], [1.0, -1.0], [2.0, 0.0], [1.0, 1.0], [0.0, 2.0], [-1.0, 1.0], [-2.0, 0.0], [-1.0, -1.0]])).get(i_6178);
        r_6180 = (if (u_6177 < 0.21) { m::sin((3.141592653589793 * m::min(1.0, (u_6177 / 0.21)))) } else { 0.0 });
        r_2_9032 = m::max(r_6180, (0.7 * S_6175.P_.r().get(4)));;
        S_6175.ring_.set(r_2_9032);;
        self.f_zs_616_0(99, 17, M_6176.d[54].get());
        self.f_zs_616_1((99.0 + H8_6179[0]), (17.0 + H8_6179[1]), M_6176.d[54].get());
        self.f_zs_616_0((99 + i64f(m::round((H8_6179[0] / 2.0)))), (17 + i64f(m::round((H8_6179[1] / 2.0)))), M_6176.d[54].get());
        self.f_zs_616_0(98, 17, M_6176.d[54].get());
        s_6182 = (if (r_2_9032 > 0.08) { i64f(m::round(((1.2 * m::sin((S_6175.T_.get() * 4.4))) * r_2_9032))) } else { 0 });;
        b_6181 = 99;;
        self.f_zr_617_2(b_6181, 9, 2, 1, M_6176.d[55].get());
        self.f_zr_617_2((b_6181 + (if (s_6182 < 0) { (-1) } else { 0 })), 10, (if (s_6182 != 0) { 3 } else { 2 }), 1, M_6176.d[55].get());
        self.f_zr_617_2(((b_6181 - 1) + s_6182), 11, 4, 1, M_6176.d[55].get());
        self.f_zr_617_2((b_6181 + (2 * s_6182)), 12, 2, 1, M_6176.d[12].get());
    }

    fn f_HOOK_972(&self, S_6183: &R<S8>, M_6184: &R<S25>) {
        let mut w_6186: f64 = f64::NAN;
        let mut i_6187: i64 = 0;
        w_6186 = (((S_6183.gst_.get() * 1.3) * m::sin((S_6183.T_.get() * 1.9))) + (0.3 * m::sin((S_6183.T_.get() * 0.9))));
        i_6187 = 0;;
        'l1: while (i_6187 < 6) {
            self.f_zs_616_0(i64f(m::round((120.0 + ((w_6186 * (i_6187 as f64)) / 6.0)))), (16 + i_6187), M_6184.d[37].get());
            i_6187 = i_6187 + 1;
        }
        self.f_zr_617_2(i64f(m::round((120.0 + w_6186))), 22, 2, 1, M_6184.d[56].get());
        self.f_zr_617_2(117, 15, 4, 1, M_6184.d[56].get());
    }

    fn f_SHUTT_973(&self, S_6188: &R<S8>, M_6189: &R<S25>) {
        let mut i_6190: i64 = 0;
        let mut w_6191: R<S30> = <R<S30>>::u();
        let mut h_6192: i64 = 0;
        i_6190 = 0;;
        'l1: while (i_6190 < 43) {
            'c1: {
                w_6191 = self.g_WINS_5760.r().get(i_6190);;
                if ((w_6191._3_.get() < 3.0) || ((i_6190 % 4) == 1)) {
                    break 'c1;
                }
                h_6192 = i64f(m::round((w_6191._3_.get() * self.f_clamp_2_0(((S_6188.shu__.get() * 1.8) - (w_6191._4_.get() * 0.8)), 0, 1))));;
                if (h_6192 != 0) {
                    self.f_zr_617_1(w_6191._0_.get(), w_6191._1_.get(), w_6191._2_.get(), h_6192, M_6189.d[57].get());
                }
            }
            i_6190 = i_6190 + 1;
        }
    }

    fn f_TOWN_975(&self, k_6201: &R<S12>, S_6202: &R<S8>, M_6203: &R<S25>) {
        let mut w3_6204: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6205: f64 = f64::NAN;
        let mut pg_6206: f64 = f64::NAN;
        let mut i_6207: i64 = 0;
        let mut q_6208: i64 = 0;
        let mut c_6209: Arr<f64> = <Arr<f64>>::u();
        let mut u_6210: f64 = f64::NAN;
        let mut h_6211: f64 = f64::NAN;
        let mut q_3_9039: f64 = f64::NAN;
        w3_6204 = k_6201.w3_.get();
        dt_6205 = k_6201.dt_.get();
        pg_6206 = S_6202.wi_.get();
        self.g_EDGE__5801.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5802.clone());;
        let _ = self.f_hour_1022(&S_6202, w3_6204);
        i_6207 = 0;;
        'l1: while (i_6207 < 12) {
            q_6208 = (if ((i_6207 as f64) == pg_6206) { 1 } else { 0 });;
            { let t0 = S_6202.Ld_.get(); let t1 = i_6207; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6208 as f64) - S_6202.Ld_.r().get(i_6207)), ((-dt_6205) / 12.0), (dt_6205 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6202.P_.get(); let t5 = i_6207; let t6 = self.f_smooth01_150(S_6202.Ld_.r().get(i_6207), 0.28, 1.0); t4.set(t5, t6); };
            { let t7 = S_6202.Gd_.get(); let t8 = i_6207; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6208 as f64) - S_6202.Gd_.r().get(i_6207)), ((-dt_6205) / 18.0), (dt_6205 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6202.G_.get(); let t12 = i_6207; let t13 = self.f_smooth01_150(S_6202.Gd_.r().get(i_6207), 0.3, 1.0); t11.set(t12, t13); };
            i_6207 = i_6207 + 1;
        }
        S_6202.sno_.set((S_6202.G_.r().get(3) + (0.5 * S_6202.G_.r().get(10))));;
        k_6201.sa_.set(0.001);;
        {  let t14 = self.f_clamp_2_0(((k_6201.wf_.get() - 0.32) * 2.6), 0, 1); S_6202.wd_.set(t14); };
        self.f_WORKS_960(&S_6202, dt_6205);
        c_6209 = S_6202.P_.get();;
        u_6210 = ((((((c_6209.get(1) + c_6209.get(2)) + c_6209.get(8)) + c_6209.get(9)) + c_6209.get(10)) + c_6209.get(4)) + c_6209.get(3));;
        h_6211 = self.f_smooth01_150(u_6210, 0.2, 0.9);;
        q_3_9039 = self.f_smooth01_150(((u_6210 + c_6209.get(7)) + (c_6209.get(11) * 0.5)), 0.05, 0.8);;
        S_6202.dsc_.r().set(4, (1.0 - q_3_9039));;
        {  let t15 = self.f_ap_1021_1(S_6202.sun__.get(), (if (S_6202.wet_.get() || (S_6202.rbt_.get() >= 0.0)) { 1 } else { 0 }), (dt_6205 / 7.0)); S_6202.sun__.set(t15); };
        {  let t16 = (24.0 * m::max(c_6209.get(11), self.f_smooth01_150(S_6202.sun__.get(), 0.0, 1.0))); S_6202.sup_.set(t16); };
        S_6202.dsc_.r().set(0, (62.0 + (((57 - 62) as f64) * w3_6204[1])));;
        S_6202.mx__.set(62.0);;
        S_6202.dsc_.r().set(1, (((((10.0 * w3_6204[0]) + (30.0 * w3_6204[1])) + (70.0 * w3_6204[2])) + ((h_6211 * 20.0) * w3_6204[1])) - (S_6202.sup_.get() * w3_6204[0])));;
        { let t17 = S_6202.dsc_.get(); let t18 = ((1.0 - self.f_smooth01_150(c_6209.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150(u_6210, 0.9, 1.0))); t17.set(2, t18); };
        { let t19 = S_6202.dsc_.get(); let t20 = ((10.0 - (S_6202.sup_.get() * self.f_smooth01_150(w3_6204[2], 0.5, 1.0))) + (46.0 * (1.0 - self.f_smooth01_150(w3_6204[2], 0.45, 1.0)))); t19.set(3, t20); };
        self.f_SKYB_1029(&S_6202, &M_6203);
        if !false {
            self.f_SKY_974(&S_6202, &M_6203, S_6202.T_.get());
        }
        self.f_LEVELS_962(&S_6202, &M_6203);
        self.f_ROT_963(&S_6202, &M_6203);
        self.f_BARGE_965(&S_6202, &M_6203);
        self.f_HBOAT_968(&S_6202, &M_6203);
        self.f_DINGHY_970(&S_6202, &M_6203);
        self.f_TUL_969_0(&S_6202, &M_6203, 24, 50, 4, 1, 3.6);
        self.f_TUL_969_0(&S_6202, &M_6203, 0, 47, 5, 2, 3.6);
        self.f_CLOCK_971(&S_6202, &M_6203);
        self.f_HOOK_972(&S_6202, &M_6203);
        if (S_6202.shu__.get() > 0.02) {
            self.f_SHUTT_973(&S_6202, &M_6203);
        }
    }

    fn f_anon_953(&self, k_6063: &R<S12>, S_6064: &R<S8>, M_6065: &R<S25>) {
        self.f_TOWN_975(&k_6063, &S_6064, &M_6065);
    }

    fn f_warm_652_0(&self, cx_4487: f64, cy_4488: f64, r_4489: i64, a_4490: f64, col_4491: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4492: i64 = 0;
        let mut y1_4493: i64 = 0;
        let mut x0_4494: i64 = 0;
        let mut x1_4495: i64 = 0;
        let mut R_4496: f64 = f64::NAN;
        let mut G_4497: f64 = f64::NAN;
        let mut Q_4498: f64 = f64::NAN;
        let mut x_4499: i64 = 0;
        let mut y_4500: i64 = 0;
        let mut i_4501: i64 = 0;
        let mut d_4502: i64 = 0;
        let mut r2_4503: i64 = 0;
        let mut cx_2_8267: i64 = 0;
        let mut cy_2_8268: i64 = 0;
        let mut col_2_8269: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8272: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8267 = i64f(m::round(cx_4487));;
        cy_2_8268 = i64f(m::round(cy_4488));;
        col_2_8269 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8268 - r_4489));
        y1_4493 = 63.min((cy_2_8268 + r_4489));
        x0_4494 = 0.max((cx_2_8267 - r_4489));
        x1_4495 = 127.min((cx_2_8267 + r_4489));
        R_4496 = (col_2_8269.get(0) * a_4490);
        G_4497 = (col_2_8269.get(1) * a_4490);
        Q_4498 = (col_2_8269.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8267) * (x_4499 - cx_2_8267)) + ((y_4500 - cy_2_8268) * (y_4500 - cy_2_8268)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8272 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8272))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_977(&self, M_6212: &R<S25>) {
        self.g_SKYM_5804.r().setif(M_6212.d[0].get(), 1);;
    }

    fn f_anon_978(&self, M_6212: &R<S25>) {
        self.g_SKYM_5804.r().setif(M_6212.d[1].get(), 1);;
    }

    fn f_anon_979(&self, M_6212: &R<S25>) {
        self.g_SKYM_5804.r().setif(M_6212.d[2].get(), 1);;
    }

    fn f_anon_980(&self, M_6212: &R<S25>) {
        self.g_SKYM_5804.r().setif(M_6212.d[3].get(), 1);;
    }

    fn f_anon_981(&self, M_6212: &R<S25>) {
        self.g_SKYM_5804.r().setif(M_6212.d[4].get(), 1);;
    }

    fn f_anon_982(&self, M_6212: &R<S25>) {
        self.g_GND_5807.r().setif(M_6212.d[5].get(), 1);;
    }

    fn f_anon_983(&self, M_6212: &R<S25>) {
        self.g_GND_5807.r().setif(M_6212.d[6].get(), 1);;
    }

    fn f_TABLES_976(&self, M_6212: &R<S25>) {
        let l_g_FGA_5809 = self.g_FGA_5809.sl();
        let mut q_6213: Sym = Sym(0);
        let mut d_6214: f64 = f64::NAN;
        self.g_SKYM_5804.set(Ta::<u8>::new(256.0));;
        self.g_CAP_5805.set(Ta::<u8>::new(256.0));;
        self.g_GND_5807.set(Ta::<u8>::new(256.0));;
        self.g_OBJ_5811.set(Ta::<u8>::new(256.0));;
        self.f_anon_977(&M_6212); self.f_anon_978(&M_6212); self.f_anon_979(&M_6212); self.f_anon_980(&M_6212); self.f_anon_981(&M_6212);
        self.f_anon_982(&M_6212); self.f_anon_983(&M_6212);
        self.g_GND_5807.r().setif(M_6212.d[7].get(), 2);;
        let t0 = M_6212.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(143), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(141), Sym(140), Sym(142), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6213 = k_;
                if self.g_PAP_5752.dg(q_6213).some() {
                    d_6214 = self.g_DEP_5758.dg(q_6213);;
                    l_g_FGA_5809.setf(M_6212.dg(q_6213), (if (d_6214 < 0.4) { 0.0 } else { (if (d_6214 < 1.4) { 0.95 } else { (if (d_6214 < 1.65) { 0.8 } else { (if (d_6214 < 1.9) { 0.72 } else { (if (re_test("^h[1-7]b?d?$", &self.st.str(q_6213)) || (d_6214 < 2.62)) { 0.5 } else { (if (d_6214 < 2.7) { 0.42 } else { (if (d_6214 < 3.5) { 0.42 } else { (if (d_6214 < 3.7) { 0.2 } else { 0.1 }) }) }) }) }) }) }) }));;
                    self.g_CAP_5805.r().setif(M_6212.dg(q_6213), (if re_test("^(brd|bem|hhs|hr|dit|bcr|bst|mlc|mlg|chr|chl|f1|fr|cht2|crn|lmp|brw|tub|tr|brk|dii|din|psw)$", &self.st.str(q_6213)) { 1 } else { 0 }));;
                    self.g_OBJ_5811.r().setif(M_6212.dg(q_6213), (if (d_6214 >= 4.0) { 1 } else { 0 }));;
                }
        }
    }

    fn f_MIX3_1024(&self, f_6576: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_6577: &R<S8>, w3_6578: [f64; 3]) -> Arr<f64> {
        let mut i_6579: i64 = 0;
        let mut h_6580: i64 = 0;
        let mut r_6581: [f64; 3] = <[f64; 3]>::u();
        let mut c_6582: Arr<f64> = <Arr<f64>>::u();
        let mut s_6583: f64 = f64::NAN;
        let mut w_6584: f64 = f64::NAN;
        r_6581 = [0.1, 0.1, 0.1];
        s_6583 = 1e-7;
        i_6579 = 0;;
        'l1: while (i_6579 < 12) {
            if (S_6577.W_.r().get(i_6579) > 0.02) {
                h_6580 = 0;;
                'l2: while (h_6580 < 3) {
                    'c2: {
                        w_6584 = (S_6577.W_.r().get(i_6579) * vg(&w3_6578, h_6580));;
                        if (w_6584 < 0.01) {
                            break 'c2;
                        }
                        c_6582 = (f_6576.f())(self, (i_6579 as f64), (h_6580 as f64));;
                        {  let t0 = r_6581[0]; let t1 = (t0 + (c_6582.get(0) * w_6584)); r_6581[0] = t1;  };
                        {  let t2 = r_6581[1]; let t3 = (t2 + (c_6582.get(1) * w_6584)); r_6581[1] = t3;  };
                        {  let t4 = r_6581[2]; let t5 = (t4 + (c_6582.get(2) * w_6584)); r_6581[2] = t5;  };
                        s_6583 = (s_6583 + w_6584);;
                    }
                    h_6580 = h_6580 + 1;
                }
            }
            i_6579 = i_6579 + 1;
        }
        return Arr::<f64>::of(vec![(r_6581[0] / s_6583), (r_6581[1] / s_6583), (r_6581[2] / s_6583)]);
    }

    fn f_SCOL_1025(&self, k_6585: Sym, S_6586: &R<S8>, w3_6587: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_1024(&{ let k_6585 = k_6585.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6588: f64 = a0_; let mut h_6589: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6588))).atf(h_6589).dg(k_6585));
 } }); FnV::of(r_) }, &S_6586, w3_6587);
    }

    fn f_inZone_140_0(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7187: i64 = 0;
        let mut y_2_7188: i64 = 0;
        x_2_7187 = x_1314;;
        y_2_7188 = y_1315;;
        return (((((x_2_7187 >= 0) && (y_2_7188 >= 0)) && (x_2_7187 < 128)) && (y_2_7188 < 64)) && (l_g_ZONE_130.geti(((y_2_7188 * 128) + x_2_7187)) == 1));
    }

    fn f_blend_1023_0(&self, o_6573: i64, c_6574: [f64; 3], a_6575: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6573; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6574[0] - (l_g_fb_5.geti(o_6573) as f64)) * a_6575)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6573 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6574[1] - (l_g_fb_5.geti((o_6573 + 1)) as f64)) * a_6575)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6573 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6574[2] - (l_g_fb_5.geti((o_6573 + 2)) as f64)) * a_6575)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_1041(&self, S_6704: &R<S8>, a_6705: f64) {
        let mut i_6706: i64 = 0;
        let mut r_6707: RngF = <RngF>::u();
        let mut x_6708: i64 = 0;
        let mut y_6709: i64 = 0;
        let mut b_6710: f64 = f64::NAN;
        r_6707 = RngF::of(47.0);
        i_6706 = 0;;
        'l1: while (i_6706 < 84) {
            'c1: {
                x_6708 = i64f(m::floor((r_6707.clone().next() * 128.0)));;
                y_6709 = i64f(m::floor((r_6707.clone().next() * 38.0)));;
                b_6710 = r_6707.clone().next();;
                if (self.f_inZone_140_0(x_6708, y_6709) && (b_6710 < 0.55)) {
                    break 'c1;
                }
                if (((x_6708 - 62).abs() < 8) && ((y_6709 - 10).abs() < 8)) {
                    break 'c1;
                }
                if !(self.g_SKYM_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(x_6708, y_6709))) != 0) {
                    break 'c1;
                }
                self.f_blend_1023_0((((y_6709 * 128) + x_6708) * 3), self.g_STC_5815, ((a_6705 * (0.4 + (0.5 * b_6710))) * (0.8 + (0.2 * m::sin(((S_6704.T_.get() * 0.7) + (b_6710 * 40.0)))))));
                if ((((b_6710 > 0.93) && !self.f_inZone_140_0(x_6708, y_6709)) && (x_6708 < 126)) && (self.g_SKYM_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1((x_6708 + 1), y_6709))) != 0)) {
                    self.f_blend_1023_0(((((y_6709 * 128) + x_6708) + 1) * 3), self.g_STC_5815, (a_6705 * 0.5));
                }
            }
            i_6706 = i_6706 + 1;
        }
    }

    fn f_blend_1023_1(&self, o_6573: i64, c_6574: &Arr<f64>, a_6575: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6573; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6574.get(0) - (l_g_fb_5.geti(o_6573) as f64)) * a_6575)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6573 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6574.get(1) - (l_g_fb_5.geti((o_6573 + 1)) as f64)) * a_6575)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6573 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6574.get(2) - (l_g_fb_5.geti((o_6573 + 2)) as f64)) * a_6575)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_1033_0(&self, c_6642: &Arr<f64>, a_6643: f64, x0_6644: i64, y0_6645: i64, rx_6646: i64, ry_6647: i64) {
        let mut x_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut u_6650: f64 = f64::NAN;
        let mut o_6651: i64 = 0;
        y_6649 = 4;;
        'l1: while (y_6649 < 47) {
            x_6648 = 0;; o_6651 = ((y_6649 * 128) * 3);;
            'l2: while (x_6648 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_6648, y_6649))) > 0.3) {
                        break 'c2;
                    }
                    u_6650 = (1.0 - m::sqrt((((((x_6648 - x0_6644) * (x_6648 - x0_6644)) as f64) / ((rx_6646 * rx_6646) as f64)) + ((((y_6649 - y0_6645) * (y_6649 - y0_6645)) as f64) / ((ry_6647 * ry_6647) as f64)))));;
                    if (u_6650 > 0.0) {
                        self.f_blend_1023_1(o_6651, &c_6642, (a_6643 * m::min(1.0, (u_6650 * 1.4))));
                    }
                }
                x_6648 = x_6648 + 1; o_6651 = (o_6651 + 3);;
            }
            y_6649 = y_6649 + 1;
        }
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

    fn f_make_595(&self, c_3777: &R<S48>) -> R<S22> {
        let mut f_3778: R<S22> = <R<S22>>::u();
        f_3778 = R::new(S22 { m_: JC::new(<R<S49>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(265)) { 1.0 } else { (if (c_3777.size_.get() == Sym(266)) { 0.66 } else { (if (c_3777.size_.get() == Sym(267)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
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
        let mut i_2_7946: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7946 = (K_3783 - 1);;
        'l2: while (i_2_7946 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7946) * ((i_2_7946 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7946);;
            o_3795.set(i_2_7946, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7946 = i_2_7946 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(268) } };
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
        let mut j_2_7930: i64 = 0;
        let mut f_2_7931: f64 = f64::NAN;
        let mut g_2_7932: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7931 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7932 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7930 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7931)) + (l_g_NZ_3703.get((a_3745 + j_2_7930)) * f_2_7931)) * (1.0 - g_2_7932)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7931)) + (l_g_NZ_3703.get((b_3746 + j_2_7930)) * f_2_7931)) * g_2_7932));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S22>) {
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
        let mut m_3824: R<S49> = <R<S49>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_7949: i64 = 0;
        let mut y_3_7950: i64 = 0;
        let mut y_4_7951: i64 = 0;
        let mut y_5_7952: i64 = 0;
        let mut y_6_7953: i64 = 0;
        let mut x_3_7955: i64 = 0;
        let mut x_4_7956: i64 = 0;
        let mut x_5_7957: i64 = 0;
        let mut d_3_7959: f64 = f64::NAN;
        let mut c_3_7961: i64 = 0;
        let mut c_4_7962: i64 = 0;
        let mut c_5_7963: i64 = 0;
        let mut b_3_7965: f64 = f64::NAN;
        let mut a_3_7967: f64 = f64::NAN;
        let mut a_4_7968: f64 = f64::NAN;
        let mut i_3_7970: i64 = 0;
        let mut i_4_7971: i64 = 0;
        let mut i_5_7972: i64 = 0;
        let mut p_3_7974: i64 = 0;
        let mut p_4_7975: f64 = f64::NAN;
        let mut j_3_7977: i64 = 0;
        let mut j_4_7978: i64 = 0;
        let mut q_3_7980: i64 = 0;
        let mut q_4_7981: f64 = f64::NAN;
        let mut g_3_7983: i64 = 0;
        let mut g_4_7984: f64 = f64::NAN;
        let mut g_5_7985: f64 = f64::NAN;
        let mut g_6_7986: f64 = f64::NAN;
        let mut g_7_7987: f64 = f64::NAN;
        let mut g_8_7988: f64 = f64::NAN;
        let mut e_3_7990: f64 = f64::NAN;
        let mut e_4_7991: R<S50> = <R<S50>>::u();
        let mut hi_3_7994: f64 = f64::NAN;
        let mut lo_3_7996: f64 = f64::NAN;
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
                g_3_7983 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_7983, (a_3813 / d_3816));;
                    H_3822.set(g_3_7983, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_7983, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_7990 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_7990 > 1.01) {
            i_3_7970 = 0;;
            'l5: while (i_3_7970 < A_3821.len()) {
                { let t0 = i_3_7970; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_7970) - 0.45) * e_3_7990)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7970; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_7970) - 0.4) * e_3_7990)), 0, 1); U_3823.set(t2, t3); };
                i_3_7970 = i_3_7970 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S49 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S50>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7955 = 0;;
        'l6: while (x_3_7955 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7955; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7955; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7949 = 0;;
            'l7: while (y_2_7949 < h_3806) {
                if (A_3821.get(((((y_2_7949 + 1) * s_3807) + x_3_7955) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7955) < 0) {
                        m_3824.ty_.r().seti(x_3_7955, y_2_7949);;
                    }
                    m_3824.by_.r().seti(x_3_7955, y_2_7949);;
                }
                y_2_7949 = y_2_7949 + 1;
            }
            x_3_7955 = x_3_7955 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S50>>::of(vec![]));;
        i_4_7971 = 0;;
        'l8: while (i_4_7971 < 2) {
            c_3_7961 = 0;; y_3_7950 = 1;;
            'l9: while (y_3_7950 <= h_3806) {
                if (A_3821.get(((y_3_7950 * s_3807) + (if (i_4_7971 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7961 = c_3_7961 + 1;
                }
                y_3_7950 = y_3_7950 + 1;
            }
            q_3_7980 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7971; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7961 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_7961 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7991 = R::new(S50 { p_: JC::new(Ta::<i32>::new(((q_3_7980 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7980 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7980 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7980 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_7991.clone());
            d_3_7959 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7971 * 40) as f64));;
            x_4_7956 = 0;;
            'l10: while (x_4_7956 < q_3_7980) {
                u_3802 = (((x_4_7956 as f64) + 0.5) / (q_3_7980 as f64));;
                j_3_7977 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7956 as f64) * 1.35)))));;
                if (i_4_7971 != 0) {
                    j_3_7977 = ((w_3805 - 1) - j_3_7977);;
                }
                g_4_7984 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7967 = self.f_cl_590_1((m::pow(g_4_7984, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7956 as f64) * 0.17) / sx_3803) + d_3_7959), 3.0) * 2.0) + self.f_nz_591(((((x_4_7956 as f64) * 0.45) / sx_3803) + d_3_7959), 9.0))))), 0.05, 1);;
                a_4_7968 = (1.0 - ((1.0 - a_3_7967) * m::min(1.0, ((x_4_7956 as f64) / 3.0))));;
                b_3_7965 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7956 as f64) * 0.09) / sx_3803) + d_3_7959), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7951 = (h_3806 - 1);;
                'l11: while (y_4_7951 >= 0) {
                    if (A_3821.get(((((y_4_7951 + 1) * s_3807) + j_3_7977) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7951 as f64);;
                        }
                        lo_3826 = (y_4_7951 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7951 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7951 = y_4_7951 - 1;
                }
                if ((x_4_7956 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7956 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_7991.m_.r().set(x_4_7956, (0.85 * m::min(1.0, (((x_4_7956 + 1) as f64) / 4.0))));;
                y_5_7952 = 0;;
                'l12: while (y_5_7952 < h_3806) {
                    'c12: {
                        g_5_7985 = (b_3_7965 + ((((y_5_7952 as f64) + 0.5) - b_3_7965) / (if ((y_5_7952 as f64) < b_3_7965) { a_4_7968 } else { (0.2 + (0.8 * a_4_7968)) })));;
                        p_3_7974 = i64f(m::floor(g_5_7985));;
                        if (((p_3_7974 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7974 > (-5))) {
                            p_3_7974 = 0;;
                        }
                        c_4_7962 = ((y_5_7952 * q_3_7980) + x_4_7956);;
                        if ((p_3_7974 < 0) || (p_3_7974 >= h_3806)) {
                            e_4_7991.k_.r().seti(c_4_7962, 0);;
                            break 'c12;
                        }
                        e_4_7991.p_.r().seti(c_4_7962, ((p_3_7974 * w_3805) + j_3_7977));;
                        g_6_7986 = ((0.5 + (self.f_nz_591((((((x_4_7956 as f64) * 0.1) / sx_3803) + ((y_5_7952 as f64) * 0.05)) + d_3_7959), ((((y_5_7952 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7956 as f64) * 0.31) / sx_3803) + d_3_7959), ((((y_5_7952 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_7991.k_.get(); let t15 = c_4_7962; let t16 = self.f_cl_590_0((((g_6_7986 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7974 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_7991.k_.get(); let t18 = c_4_7962; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7956 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7987 = self.f_cl_590_0((((p_3_7974 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_7991.v_.get(); let t22 = c_4_7962; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7987)) + (0.4 * self.f_nz_591(((((x_4_7956 as f64) * 0.13) / sx_3803) + d_3_7959), ((((y_5_7952 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7971 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7952 = y_5_7952 + 1;
                }
                x_4_7956 = x_4_7956 + 1;
            }
            i_4_7971 = i_4_7971 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7972 = 0;;
        'l13: while (i_5_7972 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7972)) {
                y_6_7953 = 0;;
                'l14: while (y_6_7953 < h_3806) {
                    'c14: {
                        x_5_7957 = 0;;
                        'l15: while ((x_5_7957 < w_3805) && (A_3821.get((((y_6_7953 + 1) * s_3807) + (if (i_5_7972 != 0) { (w_3805 - x_5_7957) } else { (x_5_7957 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7953 * w_3805) + (if (i_5_7972 != 0) { ((w_3805 - 1) - x_5_7957) } else { x_5_7957 })), 1);;
                            x_5_7957 = x_5_7957 + 1;
                        }
                        if (x_5_7957 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7978 = 0;;
                        'l16: while ((j_4_7978 < 26) && ((x_5_7957 + j_4_7978) < w_3805)) {
                            c_5_7963 = (if (i_5_7972 != 0) { (((w_3805 - 1) - x_5_7957) - j_4_7978) } else { (x_5_7957 + j_4_7978) });;
                            g_8_7988 = ((0.45 + (self.f_nz_591(((((c_5_7963 as f64) * 0.09) / sx_3803) + ((i_5_7972 * 40) as f64)), ((((y_6_7953 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7963 as f64) * 0.3) / sx_3803), ((((y_6_7953 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7953 * w_3805) + c_5_7963); let t26 = m::max(m_3824.F_.r().get(((y_6_7953 * w_3805) + c_5_7963)), (1.0 - self.f_cl_590_0((((j_4_7978 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_7988, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7953 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7963 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_7953 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7978 = j_4_7978 + 1;
                        }
                    }
                    y_6_7953 = y_6_7953 + 1;
                }
            }
            i_5_7972 = i_5_7972 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7975 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_7981 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7975) + (((v3_3801 - 0.5) * q_4_7981) * 0.4)));;
        lo_3_7996 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_7994 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_7996 = { let a_ = f_3796.rest_.get(); hi_3_7994 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_7996, hi_3_7994))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S22>, w_3831: f64, t_3832: f64) -> R<S22> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S49> = <R<S49>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_7997: f64 = f64::NAN;
        let mut p_2_7998: i64 = 0;
        let mut p_3_7999: f64 = f64::NAN;
        let mut p_4_8000: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8001: i64 = 0;
        let mut a_3_8002: f64 = f64::NAN;
        let mut u_2_8003: f64 = f64::NAN;
        let mut u_3_8004: f64 = f64::NAN;
        let mut u_4_8005: f64 = f64::NAN;
        let mut i_3_8007: i64 = 0;
        let mut k_3_8009: f64 = f64::NAN;
        let mut k_4_8010: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7997 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_7997 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7997) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_7997);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_7997);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_7997 < 0.004)) {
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
        if ((w_2_7997 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_7997 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8001 = 0;;
            'l1: while (a_2_8001 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8001 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_7998 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_7998 > 0) && ((p_2_7998 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_7998) - m_3838.ty_.r().geti(p_2_7998)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8001 = a_2_8001 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_7999 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_7999) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_7999) as f64)) + (((m_3838.by_.r().getif(p_3_7999) - m_3838.ty_.r().getif(p_3_7999)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8002 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8000 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8000 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8007 = 0;;
            'l2: while (i_3_8007 < p_4_8000.len()) {
                'c2: {
                    u_2_8003 = (f_3830.ub_.get() - p_4_8000.at(i_3_8007)[0]);;
                    if (u_2_8003 < 0.0) {
                        break 'c2;
                    }
                    u_3_8004 = ((if (u_2_8003 < 0.07) { (u_2_8003 / 0.07) } else { m::exp(((-(u_2_8003 - 0.07)) * 4.2)) }) * p_4_8000.at(i_3_8007)[1]);;
                    if (u_3_8004 >= a_3_8002) {
                        a_3_8002 = u_3_8004;;
                        {  let t16 = ((if (((i_3_8007 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8007) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8007 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8007 = i_3_8007 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8005 = ((f_3830.ub_.get() - p_4_8000.at(1)[0]) - 0.03);;
                k_3_8009 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8005 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8005 < k_3_8009) { 1.0 } else { m::exp(((-(u_4_8005 - k_3_8009)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8010 = (self.f_cl_590_0(((w_2_7997 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8002 < 0.02) { 1e-9 } else { (a_3_8002 * k_4_8010) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8010)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_1027(&self, nm_6590: Sym, S_6591: &R<S8>, w3_6592: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_1024(&{ let nm_6590 = nm_6590.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6593: f64 = a0_; let mut h_6594: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5756.dg(w_.g_WXN_4055.getf(i_6593))).dg(nm_6590)).getf(h_6594));
 } }); FnV::of(r_) }, &S_6591, w3_6592);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S22>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8027: f64 = f64::NAN;
        let mut u_4_8029: f64 = f64::NAN;
        let mut n_2_8031: i64 = 0;
        let mut n_3_8032: i64 = 0;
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
                n_2_8031 = 0;;
                'l3: while (n_2_8031 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8031), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8031) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8031) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8031) * hw_3877[2])));;
                    n_2_8031 = n_2_8031 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8027 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8027)) + (self.f_lum_601(&b_3886) * u_2_8027)));;
                    n_3_8032 = 0;;
                    'l4: while (n_3_8032 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8032) * (1.0 - u_2_8027)) + (b_3886.get(n_3_8032) * u_2_8027)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8032); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8032))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8032 = n_3_8032 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8029 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8029)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8029)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8029)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S22>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S49> = <R<S49>>::u();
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
        let mut q_2_8014: f64 = f64::NAN;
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
                    q_2_8014 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8014) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8014 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8014 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8014 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8014) * a_3862) + (H_3849.getf((q_2_8014 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8014 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8014 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8014) * a_3862) + (U_3850.getf((q_2_8014 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8014 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8014 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S22>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S22>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
        let mut m_3897: R<S49> = <R<S49>>::u();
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
                            if (((((((xs_3907 as f64) < f_3891.x0_.get()) || ((xs_3907 as f64) >= f_3891.x1_.get())) || ((y_3901 + (d_3906 as f64)) < f_3891.y0_.get())) || ((y_3901 + (d_3906 as f64)) >= f_3891.y1_.get())) || ((y_3901 + (d_3906 as f64)) >= bh_3894)) || (mask_3896.clone().some() && !(mask_3896.getif((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64))) != 0))) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S22>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S22>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
        let mut m_3919: R<S49> = <R<S49>>::u();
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
        let mut lean_2_8050: f64 = f64::NAN;
        let mut run_2_8051: i64 = 0;
        let mut x_3_8053: i64 = 0;
        let mut k_3_8055: i64 = 0;
        let mut k_4_8056: f64 = f64::NAN;
        let mut k_5_8057: i64 = 0;
        let mut k_6_8058: i64 = 0;
        let mut k_7_8059: i64 = 0;
        let mut y0_3_8061: f64 = f64::NAN;
        let mut g_3_8063: f64 = f64::NAN;
        let mut n_3_8065: f64 = f64::NAN;
        let mut y_3_8068: f64 = f64::NAN;
        let mut y_4_8069: i64 = 0;
        let mut v_3_8071: f64 = f64::NAN;
        let mut v_4_8072: f64 = f64::NAN;
        let mut xx_2_8073: f64 = f64::NAN;
        let mut d_2_8074: i64 = 0;
        let mut i_3_8076: i64 = 0;
        let mut bn_3_8078: i64 = 0;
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
                    if (!mask_3918.clone().some() || (((mask_3918.getif(((y_3924 * bw_3916) + (x_3923 as f64))) != 0) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) + 2.0)) != 0)) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) - 2.0)) != 0))) {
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
        x_3_8053 = best_3939;;
        k_3_8055 = (x_3_8053 - X_3915);;
        y0_3_8061 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8055) as f64));;
        g_3_8063 = self.f_gnd_603_0(&f_3914, x_3_8053);;
        f_3914.bx_.set((x_3_8053 as f64));;
        f_3914.by_.set(y0_3_8061);;
        n_3_8065 = (g_3_8063 - y0_3_8061);;
        lean_2_8050 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8071 = 0.0;;
        run_2_8051 = 0;;
        xx_3941 = (x_3_8053 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8068 = (y0_3_8061 - 3.0);;
        'l3: while (y_3_8068 < g_3_8063) {
            if ({ let o_ = run_2_8051; run_2_8051 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8053 as f64))) > (3.0 + (n_3_8065 * 0.2))) { (if (xx_3941 > (x_3_8053 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8056 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8071 = (((d_3928 as f64) * (if (k_4_8056 < 0.3) { 0.2 } else { (if (k_4_8056 < 0.65) { 0.5 } else { (if (k_4_8056 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8050);;
                run_2_8051 = (if ((v_3_8071 * v_3_8071) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8071), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8057 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8068, (if (y_3_8068 < y0_3_8061) { (0.35 + (0.2 * ((y_3_8068 - y0_3_8061) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8057 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8057 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8057) {
                    self.f_put_606(bn_3932, y_3_8068, (if (y_3_8068 < y0_3_8061) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8057 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8068, v_3_8071]);
            y_3_8068 = y_3_8068 + 1.0;
        }
        bn_3_8078 = (if (n_3_8065 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8076 = 0;;
        'l5: while (i_3_8076 < bn_3_8078) {
            'c5: {
                k_6_8058 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8076 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8078 as f64))) * n_3_8065))));;
                if (k_6_8058 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8058)[0];;
                by_3934 = S_3937.at(k_6_8058)[1];;
                d_2_8074 = (if ((i_3_8076 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8074 = (-d_2_8074);;
                }
                len_3935 = m::min(((g_3_8063 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8065)))) as f64));;
                v_4_8072 = ((d_2_8074 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8073 = (bx_3933 + (d_2_8074 as f64));;
                y_4_8069 = 1;;
                'l6: while ((y_4_8069 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8073)), (by_3934 + (y_4_8069 as f64)), (0.72 - ((0.5 * (y_4_8069 as f64)) / len_3935)), &f_3914);
                    k_7_8059 = i64f(m::round(xx_2_8073));;
                    xx_2_8073 = (xx_2_8073 + (v_4_8072 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8073)) - k_7_8059)).abs() > 1) && ((y_4_8069 as f64) < len_3935)) {
                        self.f_put_606((k_7_8059 + d_2_8074), (by_3934 + (y_4_8069 as f64)), (0.66 - ((0.5 * (y_4_8069 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8069 = y_4_8069 + 1;
                }
            }
            i_3_8076 = i_3_8076 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6781: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6781 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6781; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6781) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6781 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6781 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6781 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6781 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S22>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8086: f64 = f64::NAN;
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
                    q_2_8086 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8086)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8086)), (hb_3965 + ((246.0 - hb_3965) * q_2_8086)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S22>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S49> = <R<S49>>::u();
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
        let mut E_4005: R<S50> = <R<S50>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8088: f64 = f64::NAN;
        let mut R_2_8089: f64 = f64::NAN;
        let mut x_3_8092: f64 = f64::NAN;
        let mut x_4_8093: f64 = f64::NAN;
        let mut v_3_8095: f64 = f64::NAN;
        let mut v_4_8096: f64 = f64::NAN;
        let mut v_5_8097: f64 = f64::NAN;
        let mut v_6_8098: f64 = f64::NAN;
        let mut v_7_8099: f64 = f64::NAN;
        let mut v_8_8100: f64 = f64::NAN;
        let mut y_3_8102: f64 = f64::NAN;
        let mut y_4_8103: f64 = f64::NAN;
        let mut E_2_8105: R<S50> = <R<S50>>::u();
        let mut q_2_8106: f64 = f64::NAN;
        let mut p_3_8108: f64 = f64::NAN;
        let mut j_3_8111: f64 = f64::NAN;
        let mut i_3_8115: f64 = f64::NAN;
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
            R_2_8089 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8095 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8089);;
                if (v_3_8095 > 0.0) {
                    v_3_8095 = (v_3_8095 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8095) * v_3_8095)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8102 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8102 < h_3985) && ((y_3_8102 + Y_3987) < f_3974.y1_.get())) && ((y_3_8102 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8102 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8092 = xa_4000;;
            'l4: while (x_3_8092 < xb_4001) {
                'c4: {
                    e_2_8088 = 0.0;;
                    if ((x_3_8092 < 0.0) || (x_3_8092 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8092 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8092 < 0.0) { (((y_3_8102 * L_4006) - 1.0) - x_3_8092) } else { (((y_3_8102 * M_4007) + x_3_8092) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8088 = E_4005.m_.r().getf((if (x_3_8092 < 0.0) { (-1.0 - x_3_8092) } else { (x_3_8092 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8102 * w_3984) + x_3_8092);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8092 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8092));;
                            } else {
                                if (x_3_8092 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8092 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8102 + Y_3987) * bw_3976) + x_3_8092) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8096 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8088 != 0.0) {
                        v_4_8096 = (v_4_8096 + ((E_4005.v_.r().getf(q_3997) - v_4_8096) * e_2_8088));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8092 + 50.0)) * m_3982.gy_.r().getf(y_3_8102));;
                        v_4_8096 = (v_4_8096 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8096))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8097 = ((((i64f(m::floor(((v_4_8096 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8097 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8097 = 7.99;;
                        }
                        k_3996 = (v_5_8097 - ((i32f(v_5_8097) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8097) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8096) | i32i(0));;
                        v_4_8096 = (v_4_8096 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8096 } else { (if (v_4_8096 > 0.68) { ((v_4_8096 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8098 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8098 = (v_6_8098 + ((hz_4010.get(0) - v_6_8098) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8098 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8099 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8099 = (v_7_8099 + ((hz_4010.get(1) - v_7_8099) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8099 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8100 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8100 = (v_8_8100 + ((hz_4010.get(2) - v_8_8100) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8100 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8092 = x_3_8092 + 1.0;
            }
            y_3_8102 = y_3_8102 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8103 = f_3974.y0_.get();;
            'l5: while (y_4_8103 < Y_3987) {
                x_4_8093 = f_3974.x0_.get();;
                'l6: while (x_4_8093 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8108 = (x_4_8093 - (X_3986 as f64));;
                        if ((p_3_8108 < (-L_4006)) || (p_3_8108 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8108 < 0.0) || (p_3_8108 >= w_3984)) {
                            E_2_8105 = m_3982.en_.r().get((if (p_3_8108 < 0.0) { 0 } else { 1 }));;
                            q_2_8106 = (if (p_3_8108 < 0.0) { (-1.0 - p_3_8108) } else { (p_3_8108 - w_3984) });;
                            if ((E_2_8105.k_.r().getf(q_2_8106) * m_3982.a_.r().get(E_2_8105.p_.r().getif(q_2_8106))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8108) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8111 = (((y_4_8103 * bw_3976) + x_4_8093) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8111 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8115 = (((Y_3987 * bw_3976) + x_4_8093) * 3.0);;
                        buf_3975.setif(j_3_8111, buf_3975.getif(i_3_8115));;
                        buf_3975.setif((j_3_8111 + 1.0), buf_3975.getif((i_3_8115 + 1.0)));;
                        buf_3975.setif((j_3_8111 + 2.0), buf_3975.getif((i_3_8115 + 2.0)));;
                    }
                    x_4_8093 = x_4_8093 + 1.0;
                }
                y_4_8103 = y_4_8103 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_989(&self, S_6270: &R<S8>, w3_6271: [f64; 3], T_6272: f64) {
        let l_g_SKYMASK_5825 = self.g_SKYMASK_5825.sl();
        let mut f_6273: R<S22> = <R<S22>>::u();
        let mut x_6274: i64 = 0;
        let mut y_6275: i64 = 0;
        let mut i_6276: i64 = 0;
        let mut j_6277: i64 = 0;
        let mut c_6278: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6273 = { let t0 = S_6270.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S48 { id_: Cell::new(Sym(264)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(38.0), top_: Cell::new(0.0), base_: Cell::new(25.0), ground_: Cell::new(37.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([14.0, 68.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(265)) })); S_6270.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6273, self.f_smooth01_150(S_6270.Ld_.r().get(11), 0.0, 0.45), T_6272);
        if !tr(f_6273.on_.get()) {
            return;
        }
        y_6275 = 0;; j_6277 = 0;;
        'l1: while (y_6275 < 40) {
            x_6274 = 0;; i_6276 = self.f_pI_615_1(0, y_6275);;
            'l2: while (x_6274 < 128) {
                l_g_SKYMASK_5825.seti(j_6277, self.g_SKYM_5804.r().geti(self.g_B_4029.r().geti(i_6276)));;
                x_6274 = x_6274 + 1; i_6276 = i_6276 + 1; j_6277 = j_6277 + 1;
            }
            y_6275 = y_6275 + 1;
        }
        c_6278 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6279: f64 = b0_;         return self.f_PCOL_1027(self.st.cat(Sym(269), self.st.num(n_6279)), &S_6270, w3_6271);
 });;
        let _ = c_6278.clone().push(self.f_mix_4(&c_6278.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6273, &self.g_fb_5, 128.0, 64.0, w3_6271, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_1025(Sym(117), &S_6270, w3_6271), self.f_SCOL_1025(Sym(105), &S_6270, w3_6271)]), &c_6278, &self.g_SKYMASK_5825);
    }

    fn f_L_DISC_1034(&self, cx_6652: f64, cy_6653: f64, R_6654: f64, c_6655: &Arr<f64>, h_6656: &Arr<f64>, a_6657: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6658: i64 = 0;
        let mut y_6659: i64 = 0;
        let mut d_6660: f64 = f64::NAN;
        let mut o_6661: i64 = 0;
        let mut q_6662: f64 = f64::NAN;
        let mut cx_2_9256: i64 = 0;
        let mut cy_2_9257: i64 = 0;
        cx_2_9256 = i64f(m::round(cx_6652));;
        cy_2_9257 = i64f(m::round(cy_6653));;
        if (a_6657 < 0.02) {
            return;
        }
        y_6659 = 0.max((cy_2_9257 - 10));;
        'l1: while ((y_6659 <= (cy_2_9257 + 10)) && (y_6659 < 48)) {
            x_6658 = 0.max((cx_2_9256 - 10));;
            'l2: while (x_6658 <= 127.min((cx_2_9256 + 10))) {
                'c2: {
                    d_6660 = m::sqrt(((((x_6658 - cx_2_9256) * (x_6658 - cx_2_9256)) + ((y_6659 - cy_2_9257) * (y_6659 - cy_2_9257))) as f64));;
                    if ((d_6660 > (R_6654 + 3.0)) || !(self.g_SKYM_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(x_6658, y_6659))) != 0)) {
                        break 'c2;
                    }
                    o_6661 = (((y_6659 * 128) + x_6658) * 3);;
                    if (d_6660 <= (R_6654 + 0.3)) {
                        self.f_blend_1023_1(o_6661, &c_6655, a_6657);
                    } else {
                        if (d_6660 <= (R_6654 + 1.8)) {
                            self.f_blend_1023_1(o_6661, &h_6656, (a_6657 * 0.7));
                        } else {
                            q_6662 = (1.0 - ((0.1 * a_6657) * self.g_S_DAY_5862.get()));;
                            { let t0 = o_6661; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6662); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6661 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6662); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6661 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6662 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6658 = x_6658 + 1;
            }
            y_6659 = y_6659 + 1;
        }
    }

    fn f_L_SNOWG_985(&self, c_6223: &Arr<f64>, c2_6224: &Arr<f64>, u_6225: f64) {
        let mut x_6226: i64 = 0;
        let mut y_6227: i64 = 0;
        let mut i_6228: i64 = 0;
        let mut g_6229: i64 = 0;
        y_6227 = 40;; i_6228 = self.f_pI_615_1(0, 40);;
        'l1: while (y_6227 < 64) {
            x_6226 = 0;;
            'l2: while (x_6226 < 128) {
                g_6229 = self.g_GND_5807.r().geti(self.g_B_4029.r().geti(i_6228));;
                if (g_6229 != 0) {
                    self.f_blend_1023_1((((y_6227 * 128) + x_6226) * 3), &(if (((x_6226 + (y_6227 * 3)) % 17) < 5) { c2_6224.clone() } else { c_6223.clone() }), ((if (g_6229 == 2) { 0.8 } else { 0.93 }) * u_6225));
                }
                x_6226 = x_6226 + 1; i_6228 = i_6228 + 1;
            }
            y_6227 = y_6227 + 1; i_6228 = (i_6228 + (136 - 128));;
        }
    }

    fn f_L_CAP_984(&self, c_6215: &Arr<f64>, u_6216: f64) {
        let mut x_6217: i64 = 0;
        let mut y_6218: i64 = 0;
        let mut i_6219: i64 = 0;
        let mut q_6220: i64 = 0;
        let mut d_6221: f64 = f64::NAN;
        let mut a_6222: f64 = f64::NAN;
        y_6218 = 1;; i_6219 = self.f_pI_615_1(0, 1);;
        'l1: while (y_6218 < 62) {
            x_6217 = 0;;
            'l2: while (x_6217 < 128) {
                'c2: {
                    q_6220 = self.g_B_4029.r().geti(i_6219);;
                    if !(self.g_CAP_5805.r().geti(q_6220) != 0) {
                        break 'c2;
                    }
                    d_6221 = self.g_DD_4030.r().get(q_6220);;
                    a_6222 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6219 - 136))) < (d_6221 - 0.02)) { 0.96 } else { 0.0 });;
                    if tr(a_6222) {
                        self.f_blend_1023_1((((y_6218 * 128) + x_6217) * 3), &c_6215, (a_6222 * u_6216));
                    }
                }
                x_6217 = x_6217 + 1; i_6219 = i_6219 + 1;
            }
            y_6218 = y_6218 + 1; i_6219 = (i_6219 + (136 - 128));;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_6933: f64 = f64::NAN;
        n_2_6933 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6933 - (i64f(m::floor(n_2_6933)) as f64));
    }

    fn f_pd2_648_0(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_GABLES_998(&self, S_6334: &R<S8>, dt_6335: f64, c_6336: &Arr<f64>, q_6337: &Arr<f64>, hi_6338: &Arr<f64>) {
        let mut n_6339: i64 = 0;
        let mut h_6340: R<S31> = <R<S31>>::u();
        let mut s_6341: R<S23> = <R<S23>>::u();
        let mut x_6342: i64 = 0;
        let mut i_6343: f64 = f64::NAN;
        let mut y_6344: f64 = f64::NAN;
        let mut t_6345: f64 = f64::NAN;
        let mut th_6346: f64 = f64::NAN;
        let mut sn_6347: f64 = f64::NAN;
        let mut w_6348: f64 = f64::NAN;
        let mut sl_6349: bool = false;
        let mut sd_6350: i64 = 0;
        let mut o_6351: f64 = f64::NAN;
        let mut big_6352: bool = false;
        let mut a_6353: f64 = f64::NAN;
        let mut cx_6354: f64 = f64::NAN;
        let mut x_3_9098: i64 = 0;
        let mut t_3_9100: f64 = f64::NAN;
        let mut t_4_9101: i64 = 0;
        let mut y_3_9103: f64 = f64::NAN;
        sn_6347 = m::max(S_6334.G_.r().get(3), (0.55 * S_6334.G_.r().get(10)));
        w_6348 = (((S_6334.P_.r().get(2) * 0.4) + (S_6334.P_.r().get(8) * 0.85)) + (S_6334.P_.r().get(4) * 0.5));
        sl_6349 = (S_6334.G_.r().get(10) > S_6334.G_.r().get(3));
        n_6339 = 0;;
        'l1: while (n_6339 < 10) {
            'c1: {
                h_6340 = self.g_SNH_5764.r().get(n_6339);;
                s_6341 = S_6334.rs_.r().get(n_6339);;
                big_6352 = (h_6340.w_.get() > 15.0);;
                if (w_6348 > 0.03) {
                    x_6342 = 1;;
                    'l2: while ((x_6342 as f64) < (h_6340.w_.get() - 1.0)) {
                        t_6345 = (((S_6334.T_.get() * 1.6) + (self.f_hsh_84_1((x_6342 + (n_6339 * 7))) * 5.0)) % 1.6);;
                        y_6344 = ((h_6340.P_.r().get(x_6342) + 1.0) + (t_6345 * 9.0));;
                        if (y_6344 < h_6340.e_.get()) {
                            self.f_pd2_648_0((h_6340.x_.get() + (x_6342 as f64)), y_6344, 2.63, &hi_6338, (w_6348 * 0.7));
                        }
                        x_6342 = (x_6342 + 2);;
                    }
                }
                if (sn_6347 < 0.02) {
                    s_6341.s_.set(-1.0);;
                    s_6341.c_.set(1.0);;
                    break 'c1;
                }
                if (sn_6347 > 0.5) {
                    {  let t0 = s_6341.t_.get(); let t1 = (t0 - dt_6335); s_6341.t_.set(t1);  };
                }
                if ((s_6341.t_.get() < 0.0) && (s_6341.s_.get() < 0.0)) {
                    s_6341.s_.set(0.0);;
                    s_6341.t_.set(34.0);;
                    s_6341.d_.set((1.0 - s_6341.d_.get()));;
                }
                if (s_6341.s_.get() >= 0.0) {
                    {  let t2 = s_6341.s_.get(); let t3 = (t2 + (dt_6335 / 1.7)); s_6341.s_.set(t3);  };
                    if ((s_6341.s_.get() > 0.2) && (self.f_rU_134() < (dt_6335 * ((if big_6352 { 60 } else { 24 }) as f64)))) {
                        cx_6354 = (if tr(s_6341.d_.get()) { ((h_6340.x_.get() + h_6340.w_.get()) - 1.0) } else { h_6340.x_.get() });;
                        let _ = S_6334.sp2_.get().push({ let t4: f64 = (cx_6354 + self.f_rR_135_1((-1.5), 1.5)); let t5: f64 = h_6340.e_.get(); let t6: f64 = self.f_rR_135_0((-4), 4); let t7: f64 = self.f_rR_135_0(0, 8); let t8: f64 = 1e-7; let t9: Arr<f64> = (if sl_6349 { Arr::of(vec![212.0, 216.0, 228.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }); let t10: f64 = m::min(62.0, (self.f_baseY_920_0(cx_6354) + 1.0)); R::new(S24 { x_: Cell::new(t4), y_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), t_: Cell::new(t8), c_: JC::new(t9), g_: Cell::new(t10) }) });
                    }
                    if (s_6341.s_.get() >= 1.0) {
                        s_6341.s_.set(-1.0);;
                        s_6341.c_.set(0.0);;
                    }
                } else {
                    s_6341.c_.set(m::min(1.0, (s_6341.c_.get() + (dt_6335 / 12.0))));;
                }
                x_3_9098 = 0;;
                'l3: while ((x_3_9098 as f64) < h_6340.w_.get()) {
                    'c3: {
                        i_6343 = (h_6340.x_.get() + (x_3_9098 as f64));;
                        if ((i_6343 < 0.0) || (i_6343 > 127.0)) {
                            break 'c3;
                        }
                        sd_6350 = (if ((i_6343 > h_6340.c_.get()) == !!tr(s_6341.d_.get())) { 1 } else { 0 });;
                        a_6353 = 1.0;;
                        if (sd_6350 != 0) {
                            if (s_6341.s_.get() >= 0.0) {
                                t_3_9100 = (m::abs((i_6343 - h_6340.c_.get())) / (h_6340.w_.get() / 2.0));;
                                if (t_3_9100 < ((s_6341.s_.get() * s_6341.s_.get()) * 1.15)) {
                                    break 'c3;
                                }
                            } else {
                                a_6353 = s_6341.c_.get();;
                            }
                        }
                        th_6346 = (((if big_6352 { 3.0 } else { (if (h_6340.w_.get() > 7.0) { 2.0 } else { 1.4 }) }) * sn_6347) * a_6353);;
                        y_3_9103 = h_6340.P_.r().get(x_3_9098);;
                        if sl_6349 {
                            th_6346 = (th_6346 * (0.4 + (0.9 * self.f_hsh_84_0((((i64f(m::floor((i_6343 / 2.0))) as f64) * 1.7) + (n_6339 as f64))))));;
                        }
                        t_4_9101 = 0;;
                        'l4: while ((t_4_9101 as f64) < th_6346) {
                            o_6351 = (th_6346 - (t_4_9101 as f64));;
                            self.f_pd2_648_0(i_6343, ((y_3_9103 + ((if big_6352 { 1 } else { 0 }) as f64)) - (t_4_9101 as f64)), 2.64, &(if ((t_4_9101 as f64) < 0.5) { q_6337.clone() } else { c_6336.clone() }), (m::min(1.0, o_6351) * 0.96));
                            t_4_9101 = t_4_9101 + 1;
                        }
                    }
                    x_3_9098 = x_3_9098 + 1;
                }
            }
            n_6339 = n_6339 + 1;
        }
    }

    fn f_blend_1023_2(&self, o_6573: i64, c_6574: &Arr<f64>, a_6575: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6573; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6574.get(0) - (l_g_fb_5.geti(o_6573) as f64)) * (a_6575 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6573 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6574.get(1) - (l_g_fb_5.geti((o_6573 + 1)) as f64)) * (a_6575 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6573 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6574.get(2) - (l_g_fb_5.geti((o_6573 + 2)) as f64)) * (a_6575 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SAILS_987(&self, S_6237: &R<S8>, cc_6238: &Arr<f64>, ck_6239: &Arr<f64>, q_6240: &Arr<f64>) {
        let mut x_6241: i64 = 0;
        let mut y_6242: i64 = 0;
        let mut dx_6243: i64 = 0;
        let mut dy_6244: i64 = 0;
        let mut c_6245: f64 = f64::NAN;
        let mut s_6246: f64 = f64::NAN;
        let mut a_6247: f64 = f64::NAN;
        let mut b_6248: f64 = f64::NAN;
        let mut e_6249: f64 = f64::NAN;
        let mut r_6250: f64 = f64::NAN;
        let mut i_6251: i64 = 0;
        let mut hw_6252: f64 = f64::NAN;
        let mut o_6253: i64 = 0;
        let mut v_6254: f64 = f64::NAN;
        let mut R_6255: f64 = f64::NAN;
        let mut z_6256: f64 = f64::NAN;
        let mut z_2_9054: f64 = f64::NAN;
        let mut z_3_9055: f64 = f64::NAN;
        let mut z_4_9056: f64 = f64::NAN;
        c_6245 = m::cos(S_6237.ma_.get());
        s_6246 = m::sin(S_6237.ma_.get());
        hw_6252 = (0.55 + (1.55 * S_6237.mc_.get()));
        R_6255 = 13.4;
        y_6242 = 0;;
        'l1: while (y_6242 < 29) {
            x_6241 = (80 - 14);;
            'l2: while (x_6241 < (80 + 15)) {
                'c2: {
                    i_6251 = self.f_pI_615_1(x_6241, y_6242);;
                    z_6256 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6251));;
                    if ((z_6256 > 1.65) && (z_6256 < 4.0)) {
                        break 'c2;
                    }
                    if (z_6256 >= 4.0) {
                        break 'c2;
                    }
                    dx_6243 = (x_6241 - 80);;
                    dy_6244 = (y_6242 - 14);;
                    a_6247 = (((dx_6243 as f64) * c_6245) + ((dy_6244 as f64) * s_6246));;
                    b_6248 = (((dy_6244 as f64) * c_6245) - ((dx_6243 as f64) * s_6246));;
                    r_6250 = m::max(m::abs(a_6247), m::abs(b_6248));;
                    e_6249 = m::min(m::abs(a_6247), m::abs(b_6248));;
                    if (r_6250 > (R_6255 + 0.5)) {
                        break 'c2;
                    }
                    o_6253 = (((y_6242 * 128) + x_6241) * 3);;
                    v_6254 = self.f_clamp_2_0(((R_6255 + 0.5) - r_6250), 0, 1);;
                    if (r_6250 > 3.2) {
                        z_2_9054 = ((self.f_clamp_2_0(((hw_6252 + 1.0) - e_6249), 0, 1) * v_6254) * self.f_clamp_2_0((r_6250 - 3.2), 0, 1));;
                        if (z_2_9054 > 0.0) {
                            self.f_blend_1023_1(o_6253, &ck_6239, (0.8 * z_2_9054));
                            z_3_9055 = ((self.f_clamp_2_0(((hw_6252 + 0.35) - e_6249), 0, 1) * v_6254) * self.f_clamp_2_0((r_6250 - 3.6), 0, 1));;
                            if (z_3_9055 > 0.0) {
                                self.f_blend_1023_1(o_6253, &cc_6238, ((z_3_9055 * (if (S_6237.mc_.get() > 0.3) { 0.96 } else { 0.5 })) * (0.86 + (0.14 * ((if ((i64f(m::floor(r_6250)) % 3) > 0) { 1 } else { 0 }) as f64)))));
                            }
                        }
                    }
                    z_4_9056 = (self.f_clamp_2_0((1.0 - (e_6249 * 0.95)), 0, 1) * v_6254);;
                    if (z_4_9056 > 0.0) {
                        self.f_blend_1023_1(o_6253, &ck_6239, (z_4_9056 * 0.92));
                    }
                    if (r_6250 < 1.7) {
                        self.f_blend_1023_2(o_6253, &ck_6239, 1);
                    }
                    if (r_6250 < 0.6) {
                        self.f_blend_1023_2(o_6253, &q_6240, 1);
                    }
                }
                x_6241 = x_6241 + 1;
            }
            y_6242 = y_6242 + 1;
        }
    }

    fn f_L_SHADE_1032(&self, S_6636: &R<S8>, a_6637: f64) {
        let l_g_SHT_5822 = self.g_SHT_5822.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6638: i64 = 0;
        let mut y_6639: i64 = 0;
        let mut o_6640: i64 = 0;
        let mut q_6641: f64 = f64::NAN;
        let mut x_2_9250: i64 = 0;
        x_6638 = 0;;
        'l1: while (x_6638 < 760) {
            { let t0 = x_6638; let t1 = (1.0 - (a_6637 * (1.0 - self.f_smooth01_150(m::sin(((((((x_6638 as f64) / 5.0) - 10.0) - (S_6636.T_.get() * 9.0)) * 6.283185307179586) / 104.0)), (-0.25), 0.3)))); l_g_SHT_5822.set(t0, t1); };
            x_6638 = x_6638 + 1;
        }
        y_6639 = 10;;
        'l2: while (y_6639 < 64) {
            x_2_9250 = 0;; o_6640 = ((y_6639 * 128) * 3);;
            'l3: while (x_2_9250 < 128) {
                'c3: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_2_9250, y_6639))) < 0.95) {
                        break 'c3;
                    }
                    q_6641 = l_g_SHT_5822.get((((5 * x_2_9250) + 60) - (2 * (y_6639 - 40))));;
                    { let t2 = o_6640; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6641); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6640 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6641); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6640 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * ((q_6641 * 0.7) + 0.3)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9250 = x_2_9250 + 1; o_6640 = (o_6640 + 3);;
            }
            y_6639 = y_6639 + 1;
        }
    }

    fn f_L_SWEEP_1042(&self, S_6711: &R<S8>, c_6712: &Arr<f64>, a_6713: f64) {
        let mut x_6714: i64 = 0;
        let mut y_6715: i64 = 0;
        let mut o_6716: i64 = 0;
        let mut u_6717: f64 = f64::NAN;
        let mut cx_6718: f64 = f64::NAN;
        let mut u_2_9280: f64 = f64::NAN;
        cx_6718 = ((((S_6711.T_.get() * 7.0) + 62.0) % 190.0) - 32.0);
        y_6715 = 6;;
        'l1: while (y_6715 < 64) {
            x_6714 = 0.max(i64f(m::ceil((cx_6718 - 25.0))));; o_6716 = (((y_6715 * 128) + x_6714) * 3);;
            'l2: while ((x_6714 as f64) < m::min(128.0, (cx_6718 + 25.0))) {
                'c2: {
                    u_6717 = ((((x_6714 as f64) - cx_6718) + (((y_6715 - 36) as f64) * 0.35)) / 24.0);;
                    u_2_9280 = (1.0 - (u_6717 * u_6717));;
                    if ((u_2_9280 <= 0.0) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_6714, y_6715))) < 0.95)) {
                        break 'c2;
                    }
                    self.f_blend_1023_1(o_6716, &c_6712, (a_6713 * u_2_9280));
                }
                x_6714 = x_6714 + 1; o_6716 = (o_6716 + 3);;
            }
            y_6715 = y_6715 + 1;
        }
    }

    fn f_L_RIM_986(&self, c_6230: &Arr<f64>, u_6231: f64) {
        let mut x_6232: i64 = 0;
        let mut y_6233: i64 = 0;
        let mut i_6234: i64 = 0;
        let mut d_6235: f64 = f64::NAN;
        let mut l_6236: i64 = 0;
        y_6233 = 1;;
        'l1: while (y_6233 < 60) {
            x_6232 = 1;; i_6234 = self.f_pI_615_1(1, y_6233);;
            'l2: while (x_6232 < 127) {
                'c2: {
                    d_6235 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6234));;
                    if (((d_6235 < 1.45) || ((d_6235 > 2.62) && (d_6235 < 2.8))) || ((d_6235 > 3.45) && (d_6235 < 3.7))) {
                        break 'c2;
                    }
                    l_6236 = (if (x_6232 < 62) { (i_6234 + 1) } else { (i_6234 - 1) });;
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti(l_6236)) < (d_6235 - 0.25)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6234 - 136))) < (d_6235 - 0.4))) {
                        self.f_blend_1023_1((((y_6233 * 128) + x_6232) * 3), &c_6230, (u_6231 * 0.8));
                    }
                }
                x_6232 = x_6232 + 1; i_6234 = i_6234 + 1;
            }
            y_6233 = y_6233 + 1;
        }
    }

    fn f_FLASH_991(&self, S_6280: &R<S8>, M_6281: &R<S25>, dt_6282: f64, Q_6283: &Arr<f64>, w1_6284: f64) {
        let mut a_6285: f64 = f64::NAN;
        let mut q_6286: f64 = f64::NAN;
        let mut c_6287: Arr<f64> = <Arr<f64>>::u();
        a_6285 = (Q_6283.get(11) + (0.35 * Q_6283.get(4)));
        q_6286 = 0.0;
        S_6280.fsh_.set(0.0);;
        if (a_6285 > 0.05) {
            if (S_6280.lf_.get() > 0.0) {
                {  let t0 = S_6280.lf_.get(); let t1 = (t0 + dt_6282); S_6280.lf_.set(t1);  };
                q_6286 = (m::max(((self.f_smooth01_150(S_6280.lf_.get(), 0.0, 0.3) * (1.0 - self.f_smooth01_150(S_6280.lf_.get(), 0.4, 0.8))) * 0.6), (self.f_smooth01_150(S_6280.lf_.get(), 0.7, 1.1) * (1.0 - self.f_smooth01_150(S_6280.lf_.get(), 1.2, 2.4)))) * a_6285);;
                if (S_6280.lf_.get() > 2.4) {
                    S_6280.lf_.set(0.0);;
                    S_6280.lfi_.set(((S_6280.lfi_.get() + 1.0) % 7.0));;
                    S_6280.lft_.set((self.g_FLA_5824.atf(S_6280.lfi_.get())[2] + 2.4));;
                }
            } else {
                {  let t2 = S_6280.lft_.get(); let t3 = (t2 - dt_6282); S_6280.lft_.set(t3);  };
                if (S_6280.lft_.get() < 0.0) {
                    S_6280.lf_.set(0.001);;
                }
            }
            if tr(S_6280.sfr_.r().on_.get()) {
                q_6286 = (S_6280.sfr_.r().flash_.get() * 0.9);;
            }
            S_6280.fsh_.set(q_6286);;
            if (q_6286 > 0.02) {
                c_6287 = self.f_C_1(&(if (w1_6284 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
                self.f_L_LOW_1033_0(&c_6287, (q_6286 * 0.36), 34, 30, 46, 24);
                self.f_L_RIM_986(&c_6287, (q_6286 * 0.7));
            }
        } else {
            S_6280.lf_.set(0.0);;
            S_6280.lfi_.set(0.0);;
            S_6280.lft_.set(2.2);;
        }
    }

    fn f_pd2_648_1(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = x_4446;;
        y_2_8253 = y_4447;;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_1036(&self, v_6670: f64) {
        let mut x_6671: i64 = 0;
        let mut y_6672: i64 = 0;
        let mut u_6673: f64 = f64::NAN;
        y_6672 = 3;;
        'l1: while (y_6672 < 47) {
            x_6671 = 44;;
            'l2: while (x_6671 < 128) {
                u_6673 = (m::sqrt(((((x_6671 - 98) * (x_6671 - 98)) + ((y_6672 - 60) * (y_6672 - 60))) as f64)) - 45.0);;
                if ((u_6673 >= 0.0) && (u_6673 < 7.5)) {
                    self.f_pd2_648_1(x_6671, y_6672, 1.35, self.g_RBC_5865.get(i64f(m::floor((u_6673 / 1.25)))), (v_6670 * 0.6));
                }
                x_6671 = x_6671 + 1;
            }
            y_6672 = y_6672 + 1;
        }
    }

    fn f_RAINBOW_1037(&self, S_6674: &R<S8>, w3_6675: [f64; 3], dt_6676: f64) {
        let mut P_6677: Arr<f64> = <Arr<f64>>::u();
        let mut q_6678: bool = false;
        let mut wi_6679: f64 = f64::NAN;
        let mut ok_6680: bool = false;
        P_6677 = S_6674.P_.get();
        wi_6679 = S_6674.wi_.get();
        ok_6680 = ((wi_6679 == 0.0) || (wi_6679 == 6.0));
        if tr(self.g_WET_5750.dg(self.g_WXN_4055.getf(wi_6679))) {
            if (P_6677.getf(wi_6679) > 0.5) {
                S_6674.wet_.set(true);;
            }
        } else {
            if (S_6674.wet_.get() && ((((P_6677.get(2) + P_6677.get(8)) + P_6677.get(9)) + P_6677.get(10)) < 0.15)) {
                S_6674.wet_.set(false);;
                if (((w3_6675[0] > 0.8) && ok_6680) && (S_6674.rbt_.get() < 0.0)) {
                    S_6674.rbt_.set(0.0);;
                }
            }
        }
        if (S_6674.rbt_.get() >= 0.0) {
            {  let t0 = S_6674.rbt_.get(); let t1 = (t0 + dt_6676); S_6674.rbt_.set(t1);  };
            q_6678 = (!ok_6680 || (w3_6675[0] < 0.7));;
            if q_6678 {
                S_6674.rbv_.set(m::max(0.0, (S_6674.rbv_.get() - (dt_6676 * 0.2))));;
            } else {
                {  let t2 = m::min((S_6674.rbv_.get() + (dt_6676 * 0.18)), (self.f_smooth01_150(S_6674.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6674.rbt_.get(), 80.0, 90.0)))); S_6674.rbv_.set(t2); };
            }
            if ((S_6674.rbt_.get() > 91.0) || (q_6678 && (S_6674.rbv_.get() <= 0.0))) {
                S_6674.rbt_.set(-1.0);;
                S_6674.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1036(S_6674.rbv_.get());
            }
        }
    }

    fn f_blend_1023_3(&self, o_6573: f64, c_6574: [f64; 3], a_6575: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6573; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6574[0] - (l_g_fb_5.getif(o_6573) as f64)) * a_6575)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_6573 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6574[1] - (l_g_fb_5.getif((o_6573 + 1.0)) as f64)) * a_6575)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_6573 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6574[2] - (l_g_fb_5.getif((o_6573 + 2.0)) as f64)) * a_6575)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_RECT_999_0(&self, M_6355: &R<S25>, m_6356: f64, x0_6357: f64, y0_6358: f64, w_6359: f64, h_6360: f64, c_6361: [f64; 3], a_6362: f64) {
        let mut y_6363: f64 = f64::NAN;
        let mut x_6364: f64 = f64::NAN;
        y_6363 = y0_6358;
        'l1: while (y_6363 < (y0_6358 + h_6360)) {
            x_6364 = m::max(0.0, x0_6357);
            'l2: while ((x_6364 < (x0_6357 + w_6359)) && (x_6364 < 128.0)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_0(x_6364, y_6363)) as f64) == m_6356) {
                    self.f_blend_1023_3((((y_6363 * 128.0) + x_6364) * 3.0), c_6361, a_6362);
                }
                x_6364 = x_6364 + 1.0;
            }
            y_6363 = y_6363 + 1.0;
        }
    }

    fn f_GLINT_997(&self, S_6327: &R<S8>, M_6328: &R<S25>, a_6329: f64) {
        let mut i_6330: i64 = 0;
        let mut w_6331: R<S30> = <R<S30>>::u();
        let mut g_6332: f64 = f64::NAN;
        let mut x_6333: f64 = f64::NAN;
        x_6333 = (135.0 - (((S_6327.T_.get() * 11.0) + 20.0) % 170.0));
        i_6330 = 0;;
        'l1: while (i_6330 < 43) {
            w_6331 = self.g_WINS_5760.r().get(i_6330);;
            g_6332 = (1.0 - (m::abs(((w_6331._0_.get() - x_6333) + ((w_6331._1_.get() - 28.0) * 0.5))) / 7.0));;
            if (g_6332 > 0.0) {
                self.f_RECT_999_0(&M_6328, M_6328.d[8].get(), w_6331._0_.get(), w_6331._1_.get(), w_6331._2_.get(), w_6331._3_.get(), self.g_WHT_5814, (g_6332 * a_6329));
            }
            i_6330 = i_6330 + 1;
        }
    }

    fn f_pd2_648_2(&self, x_4446: i64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = x_4446;;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SMOKE_1001(&self, S_6374: &R<S8>, x0_6375: f64, y0_6376: f64, n_6377: i64, c_6378: &Arr<f64>, a_6379: f64, sd_6380: i64, z_6381: f64) {
        let mut j_6382: i64 = 0;
        let mut y_6383: f64 = f64::NAN;
        let mut x_6384: i64 = 0;
        let mut w_6385: f64 = f64::NAN;
        let mut T_6386: f64 = f64::NAN;
        let mut gs__6387: f64 = f64::NAN;
        let mut wn_6388: f64 = f64::NAN;
        let mut cx_6389: f64 = f64::NAN;
        let mut h_6390: i64 = 0;
        T_6386 = S_6374.T_.get();
        gs__6387 = m::min(0.75, S_6374.gst_.get());
        wn_6388 = ((0.05 + (1.4 * gs__6387)) + (0.14 * m::sin(((T_6386 * 0.3) + (sd_6380 as f64)))));
        j_6382 = 0;;
        'l1: while (j_6382 < n_6377) {
            y_6383 = (y0_6376 - ((j_6382 as f64) * (1.0 - ((0.5 * gs__6387) * 0.8))));;
            cx_6389 = ((x0_6375 + (wn_6388 * m::pow((j_6382 as f64), 1.1))) + ((0.2 + (0.07 * (j_6382 as f64))) * m::sin((((T_6386 * 1.1) - ((j_6382 as f64) * 0.42)) + (sd_6380 as f64)))));;
            w_6385 = (0.5 + ((j_6382 as f64) * 0.17));;
            h_6390 = i64f(m::floor(((j_6382 as f64) - (T_6386 * 5.0))));;
            x_6384 = i64f(m::round(((cx_6389 - w_6385) - (self.f_hsh_84_0((((h_6390 as f64) * 1.7) + (sd_6380 as f64))) * 1.1))));;
            'l2: while ((x_6384 as f64) <= ((cx_6389 + w_6385) + (self.f_hsh_84_0(((h_6390 as f64) * 2.9)) * 0.8))) {
                self.f_pd2_648_2(x_6384, y_6383, z_6381, &c_6378, ((a_6379 * (1.0 - ((j_6382 as f64) / (n_6377 as f64)))) * (0.75 + (0.25 * self.f_hsh_84_0((((h_6390 as f64) * 3.1) + (x_6384 as f64)))))));
                x_6384 = x_6384 + 1;
            }
            j_6382 = j_6382 + 1;
        }
    }

    fn f_L_FOG_988(&self, c_6257: &Arr<f64>, v_6258: f64, T_6259: f64, S_6260: &R<S8>, M_6261: &R<S25>) {
        let l_g_FGS_5810 = self.g_FGS_5810.sl();
        let l_g_FGA_5809 = self.g_FGA_5809.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6262: i64 = 0;
        let mut y_6263: i64 = 0;
        let mut i_6264: i64 = 0;
        let mut o_6265: i64 = 0;
        let mut a_6266: f64 = f64::NAN;
        let mut q_6267: i64 = 0;
        let mut br_6268: f64 = f64::NAN;
        let mut u_6269: f64 = f64::NAN;
        let mut x_2_9066: i64 = 0;
        br_6268 = (0.84 + (0.16 * m::sin(((T_6259 * 0.26) + 1.0))));
        x_6262 = 0;;
        'l1: while (x_6262 < 128) {
            { let t0 = x_6262; let t1 = (((3.4 * m::sin((((x_6262 as f64) * 0.055) + (T_6259 * 0.24)))) + (1.8 * m::sin((((x_6262 as f64) * 0.12) - (T_6259 * 0.19))))) + self.f_torn_737((((x_6262 as f64) * 0.2) + (T_6259 * 0.6)))); l_g_FGS_5810.set(t0, t1); };
            x_6262 = x_6262 + 1;
        }
        y_6263 = 0;; o_6265 = 0;;
        'l2: while (y_6263 < 64) {
            x_2_9066 = 0;; i_6264 = self.f_pI_615_1(0, y_6263);;
            'l3: while (x_2_9066 < 128) {
                'c3: {
                    q_6267 = self.g_B_4029.r().geti(i_6264);;
                    a_6266 = l_g_FGA_5809.get(q_6267);;
                    if ((a_6266 == 0.0) || ((q_6267 as f64) == M_6261.d[9].get())) {
                        break 'c3;
                    }
                    if (a_6266 > 0.6) {
                        a_6266 = (if (a_6266 < 0.9) { ((a_6266 * br_6268) + 0.13) } else { a_6266 });;
                    } else {
                        if (a_6266 > 0.45) {
                            u_6269 = (((x_2_9066 - 48).abs() as f64) / 74.0);;
                            a_6266 = (0.9 - (0.78 * u_6269));;
                        }
                    }
                    a_6266 = (a_6266 + (0.12 * (1.0 - m::min(1.0, (m::abs((((y_6263 - 37) as f64) + l_g_FGS_5810.get(x_2_9066))) / 9.0)))));;
                    a_6266 = (a_6266 * v_6258);;
                    if (a_6266 <= 0.0) {
                        break 'c3;
                    }
                    if (a_6266 > 0.95) {
                        a_6266 = 0.95;;
                    }
                    { let t2 = o_6265; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6257.get(0) - (l_g_fb_5.geti(o_6265) as f64)) * a_6266)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6265 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6257.get(1) - (l_g_fb_5.geti((o_6265 + 1)) as f64)) * a_6266)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6265 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6257.get(2) - (l_g_fb_5.geti((o_6265 + 2)) as f64)) * a_6266)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9066 = x_2_9066 + 1; i_6264 = i_6264 + 1; o_6265 = (o_6265 + 3);;
            }
            y_6263 = y_6263 + 1;
        }
    }

    fn f_L_PATCH_1035(&self, cx_6663: i64, cy_6664: f64, c_6665: &Arr<f64>, a_6666: f64) {
        let mut x_6667: i64 = 0;
        let mut y_6668: i64 = 0;
        let mut u_6669: f64 = f64::NAN;
        y_6668 = 0;;
        'l1: while (y_6668 < 46) {
            x_6667 = (cx_6663 - 26);;
            'l2: while (x_6667 < (cx_6663 + 26)) {
                u_6669 = (1.0 - (((((x_6667 - cx_6663) * (x_6667 - cx_6663)) as f64) + ((((y_6668 as f64) - cy_6664) * ((y_6668 as f64) - cy_6664)) * 1.6)) / 640.0));;
                if ((u_6669 > 0.0) && (self.g_SKYM_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(x_6667, y_6668))) != 0)) {
                    self.f_blend_1023_1((((y_6668 * 128) + x_6667) * 3), &c_6665, ((a_6666 * u_6669) * u_6669));
                }
                x_6667 = x_6667 + 1;
            }
            y_6668 = y_6668 + 1;
        }
    }

    fn f_LAMPT_992_1(&self, w_6288: f64, h_6289: f64) -> f64 {
        return (if tr(h_6289) { 1.0 } else { (Arr::<f64>::of(vec![0.0, 0.0, 0.4, 0.3, 0.7, 0.0, 0.0, 0.7, 0.62, 0.0, 0.5, 0.0])).getf(w_6288) });
    }

    fn f_WINT_993_1(&self, i_6290: i64, w_6291: f64, h_6292: f64, T_6293: f64) -> f64 {
        let mut u_6294: f64 = f64::NAN;
        let mut n_6295: f64 = f64::NAN;
        let mut z_6296: f64 = f64::NAN;
        let mut n_2_9074: i64 = 0;
        z_6296 = self.f_hsh_84_0((((i_6290 as f64) * 3.7) + 2.0));
        if (h_6292 == 0.0) {
            return (if (z_6296 < (self.f_LAMPT_992_0(w_6291, 0) * 0.8)) { 0.9 } else { 0.0 });
        }
        if (h_6292 == 1.0) {
            u_6294 = ((T_6293 + 7.0) % 50.0);;
            n_6295 = (0.2 + (0.75 * (if (u_6294 < 32.0) { (u_6294 / 28.0) } else { ((50.0 - u_6294) / 18.0) })));;
            return ((if (z_6296 < n_6295) { 1 } else { 0 }) as f64);
        }
        n_2_9074 = i64f(m::floor((T_6293 / 6.0)));;
        return ((if (((((i_6290 * 5) + n_2_9074) % 11) == 0) || ((((i_6290 * 3) + (n_2_9074 * 2)) % 7) == 0)) { 0 } else { 1 }) as f64);
    }

    fn f_HALO_994(&self, S_6297: &R<S8>, n_6298: i64, cx_6299: f64, cy_6300: f64, r_6301: i64, v_6302: f64) {
        let mut h_6303: Ta<f32> = <Ta<f32>>::u();
        let mut m_6304: Ta<f32> = <Ta<f32>>::u();
        let mut e_6305: f64 = f64::NAN;
        let mut x_6306: f64 = f64::NAN;
        let mut y_6307: f64 = f64::NAN;
        let mut d_6308: f64 = f64::NAN;
        h_6303 = S_6297.hv_.get();
        m_6304 = S_6297.hm_.get();
        e_6305 = (v_6302 - h_6303.get(n_6298));
        if (((e_6305 < 0.004) && (e_6305 > (-0.004))) && ((v_6302 > 0.0) || (h_6303.get(n_6298) == 0.0))) {
            return;
        }
        h_6303.set(n_6298, v_6302);;
        y_6307 = m::max(0.0, (cy_6300 - (r_6301 as f64)));;
        'l1: while ((y_6307 <= (cy_6300 + (r_6301 as f64))) && (y_6307 < 64.0)) {
            x_6306 = m::max(0.0, (cx_6299 - (r_6301 as f64)));;
            'l2: while ((x_6306 <= (cx_6299 + (r_6301 as f64))) && (x_6306 < 128.0)) {
                d_6308 = (((x_6306 - cx_6299) * (x_6306 - cx_6299)) + ((y_6307 - cy_6300) * (y_6307 - cy_6300)));;
                if (d_6308 < ((r_6301 * r_6301) as f64)) {
                    { let t0 = ((y_6307 * 128.0) + x_6306); let t1 = m_6304.getf(t0); let t2 = (t1 + (e_6305 * (1.0 - (m::sqrt(d_6308) / (r_6301 as f64))))); m_6304.setf(t0, t2);  };
                }
                x_6306 = x_6306 + 1.0;
            }
            y_6307 = y_6307 + 1.0;
        }
    }

    fn f_RECT_999_1(&self, M_6355: &R<S25>, m_6356: f64, x0_6357: f64, y0_6358: f64, w_6359: i64, h_6360: i64, c_6361: [f64; 3], a_6362: f64) {
        let mut y_6363: f64 = f64::NAN;
        let mut x_6364: f64 = f64::NAN;
        y_6363 = y0_6358;
        'l1: while (y_6363 < (y0_6358 + (h_6360 as f64))) {
            x_6364 = m::max(0.0, x0_6357);
            'l2: while ((x_6364 < (x0_6357 + (w_6359 as f64))) && (x_6364 < 128.0)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_0(x_6364, y_6363)) as f64) == m_6356) {
                    self.f_blend_1023_3((((y_6363 * 128.0) + x_6364) * 3.0), c_6361, a_6362);
                }
                x_6364 = x_6364 + 1.0;
            }
            y_6363 = y_6363 + 1.0;
        }
    }

    fn f_RECT_999_2(&self, M_6355: &R<S25>, m_6356: f64, x0_6357: f64, y0_6358: f64, w_6359: f64, h_6360: i64, c_6361: [f64; 3], a_6362: f64) {
        let mut y_6363: f64 = f64::NAN;
        let mut x_6364: f64 = f64::NAN;
        y_6363 = y0_6358;
        'l1: while (y_6363 < (y0_6358 + (h_6360 as f64))) {
            x_6364 = m::max(0.0, x0_6357);
            'l2: while ((x_6364 < (x0_6357 + w_6359)) && (x_6364 < 128.0)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_0(x_6364, y_6363)) as f64) == m_6356) {
                    self.f_blend_1023_3((((y_6363 * 128.0) + x_6364) * 3.0), c_6361, a_6362);
                }
                x_6364 = x_6364 + 1.0;
            }
            y_6363 = y_6363 + 1.0;
        }
    }

    fn f_HALOS_995(&self, m_6309: &Ta<f32>, dk_6310: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6311: i64 = 0;
        let mut o_6312: i64 = 0;
        let mut v_6313: f64 = f64::NAN;
        i_6311 = (5 * 128);; o_6312 = (i_6311 * 3);;
        'l1: while (i_6311 < (56 * 128)) {
            'c1: {
                v_6313 = (m_6309.get(i_6311) * dk_6310);;
                if ((v_6313 < 0.004) || (self.g_OBJ_5811.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1((i32i(i_6311) & i32i(127)), (i32i(i_6311) >> (7 & 31))))) != 0)) {
                    break 'c1;
                }
                l_g_fb_5.set(o_6312, m::min(255.0, ((l_g_fb_5.geti(o_6312) as f64) + (255.0 * v_6313))));;
                l_g_fb_5.set((o_6312 + 1), m::min(255.0, ((l_g_fb_5.geti((o_6312 + 1)) as f64) + (160.0 * v_6313))));;
                l_g_fb_5.set((o_6312 + 2), m::min(255.0, ((l_g_fb_5.geti((o_6312 + 2)) as f64) + (64.0 * v_6313))));;
            }
            i_6311 = i_6311 + 1; o_6312 = (o_6312 + 3);;
        }
    }

    fn f_RECT_999_3(&self, M_6355: &R<S25>, m_6356: f64, x0_6357: i64, y0_6358: i64, w_6359: i64, h_6360: i64, c_6361: [f64; 3], a_6362: f64) {
        let mut y_6363: i64 = 0;
        let mut x_6364: i64 = 0;
        y_6363 = y0_6358;
        'l1: while (y_6363 < (y0_6358 + h_6360)) {
            x_6364 = 0.max(x0_6357);
            'l2: while ((x_6364 < (x0_6357 + w_6359)) && (x_6364 < 128)) {
                if ((self.g_B_4029.r().geti(self.f_pI_615_1(x_6364, y_6363)) as f64) == m_6356) {
                    self.f_blend_1023_0((((y_6363 * 128) + x_6364) * 3), c_6361, a_6362);
                }
                x_6364 = x_6364 + 1;
            }
            y_6363 = y_6363 + 1;
        }
    }

    fn f_pI_615_2(&self, x_4139: i64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + (x_4139 as f64)) + 548.0);
    }

    fn f_RECT_999_4(&self, M_6355: &R<S25>, m_6356: f64, x0_6357: i64, y0_6358: f64, w_6359: i64, h_6360: i64, c_6361: [f64; 3], a_6362: f64) {
        let mut y_6363: f64 = f64::NAN;
        let mut x_6364: i64 = 0;
        y_6363 = y0_6358;
        'l1: while (y_6363 < (y0_6358 + (h_6360 as f64))) {
            x_6364 = 0.max(x0_6357);
            'l2: while ((x_6364 < (x0_6357 + w_6359)) && (x_6364 < 128)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_2(x_6364, y_6363)) as f64) == m_6356) {
                    self.f_blend_1023_3((((y_6363 * 128.0) + (x_6364 as f64)) * 3.0), c_6361, a_6362);
                }
                x_6364 = x_6364 + 1;
            }
            y_6363 = y_6363 + 1.0;
        }
    }

    fn f_warm_652_1(&self, cx_4487: i64, cy_4488: f64, r_4489: i64, a_4490: f64, col_4491: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4492: i64 = 0;
        let mut y1_4493: i64 = 0;
        let mut x0_4494: i64 = 0;
        let mut x1_4495: i64 = 0;
        let mut R_4496: f64 = f64::NAN;
        let mut G_4497: f64 = f64::NAN;
        let mut Q_4498: f64 = f64::NAN;
        let mut x_4499: i64 = 0;
        let mut y_4500: i64 = 0;
        let mut i_4501: i64 = 0;
        let mut d_4502: i64 = 0;
        let mut r2_4503: i64 = 0;
        let mut cx_2_8267: i64 = 0;
        let mut cy_2_8268: i64 = 0;
        let mut col_2_8269: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8272: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8267 = cx_4487;;
        cy_2_8268 = i64f(m::round(cy_4488));;
        col_2_8269 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8268 - r_4489));
        y1_4493 = 63.min((cy_2_8268 + r_4489));
        x0_4494 = 0.max((cx_2_8267 - r_4489));
        x1_4495 = 127.min((cx_2_8267 + r_4489));
        R_4496 = (col_2_8269.get(0) * a_4490);
        G_4497 = (col_2_8269.get(1) * a_4490);
        Q_4498 = (col_2_8269.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8267) * (x_4499 - cx_2_8267)) + ((y_4500 - cy_2_8268) * (y_4500 - cy_2_8268)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8272 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8272))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_warm_652_2(&self, cx_4487: i64, cy_4488: i64, r_4489: i64, a_4490: f64, col_4491: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4492: i64 = 0;
        let mut y1_4493: i64 = 0;
        let mut x0_4494: i64 = 0;
        let mut x1_4495: i64 = 0;
        let mut R_4496: f64 = f64::NAN;
        let mut G_4497: f64 = f64::NAN;
        let mut Q_4498: f64 = f64::NAN;
        let mut x_4499: i64 = 0;
        let mut y_4500: i64 = 0;
        let mut i_4501: i64 = 0;
        let mut d_4502: i64 = 0;
        let mut r2_4503: i64 = 0;
        let mut cx_2_8267: i64 = 0;
        let mut cy_2_8268: i64 = 0;
        let mut col_2_8269: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8272: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8267 = cx_4487;;
        cy_2_8268 = cy_4488;;
        col_2_8269 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8268 - r_4489));
        y1_4493 = 63.min((cy_2_8268 + r_4489));
        x0_4494 = 0.max((cx_2_8267 - r_4489));
        x1_4495 = 127.min((cx_2_8267 + r_4489));
        R_4496 = (col_2_8269.get(0) * a_4490);
        G_4497 = (col_2_8269.get(1) * a_4490);
        Q_4498 = (col_2_8269.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8267) * (x_4499 - cx_2_8267)) + ((y_4500 - cy_2_8268) * (y_4500 - cy_2_8268)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8272 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8272))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8272))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_LAMPS_996(&self, k_6314: &R<S12>, S_6315: &R<S8>, M_6316: &R<S25>, dk_6317: f64) {
        let mut i_6318: i64 = 0;
        let mut w_6319: R<S30> = <R<S30>>::u();
        let mut u_6320: f64 = f64::NAN;
        let mut g_6321: f64 = f64::NAN;
        let mut L_6322: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6323: i64 = 0;
        let mut y_6324: i64 = 0;
        let mut o_6325: f64 = f64::NAN;
        let mut c_6326: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_9078: i64 = 0;
        let mut i_3_9079: i64 = 0;
        let mut i_4_9080: i64 = 0;
        let mut u_3_9082: f64 = f64::NAN;
        let mut u_4_9083: f64 = f64::NAN;
        let mut g_3_9085: f64 = f64::NAN;
        let mut y_3_9088: i64 = 0;
        let mut x_3_9090: i64 = 0;
        L_6322 = Arr::<[f64; 2]>::of(vec![[27.0, 32.0], [86.0, 34.0]]);
        c_6326 = [255.0, 176.0, 88.0];
        {  let t0 = self.f_ap_1021_0(S_6315.lamp_.get(), self.f_LAMPT_992_1(S_6315.wi_.get(), S_6315.H_.get()), (k_6314.dt_.get() / 7.0)); S_6315.lamp_.set(t0); };
        i_6318 = 0;;
        'l1: while (i_6318 < 43) {
            'c1: {
                u_6320 = self.f_WINT_993_1(i_6318, S_6315.wi_.get(), S_6315.H_.get(), S_6315.T_.get());;
                if (S_6315.lamp_.get() < 0.02) {
                    u_6320 = 0.0;;
                }
                { let t1 = S_6315.wl_.get(); let t2 = i_6318; let t3 = self.f_ap_1021_0(S_6315.wl_.r().get(i_6318), u_6320, (k_6314.dt_.get() / 1.3)); t1.set(t2, t3); };
                g_6321 = S_6315.wl_.r().get(i_6318);;
                w_6319 = self.g_WINS_5760.r().get(i_6318);;
                if (w_6319._2_.get() > 1.0) {
                    self.f_HALO_994(&S_6315, i_6318, (w_6319._0_.get() + 1.0), (w_6319._1_.get() + 1.0), (if (w_6319._2_.get() > 2.0) { 8 } else { 5 }), (0.15 * g_6321));
                }
                if (g_6321 < 0.01) {
                    break 'c1;
                }
                self.f_RECT_999_0(&M_6316, M_6316.d[8].get(), w_6319._0_.get(), w_6319._1_.get(), w_6319._2_.get(), (w_6319._3_.get() - ((if (w_6319._3_.get() > 2.0) { 1 } else { 0 }) as f64)), self.g_W1C_5828, g_6321);
                self.f_RECT_999_1(&M_6316, M_6316.d[10].get(), w_6319._0_.get(), w_6319._1_.get(), 1, 1, self.g_WHT_5814, (g_6321 * 0.8));
                if (w_6319._3_.get() > 2.0) {
                    self.f_RECT_999_2(&M_6316, M_6316.d[8].get(), w_6319._0_.get(), ((w_6319._1_.get() + w_6319._3_.get()) - 1.0), w_6319._2_.get(), 1, self.g_W3C_5829, g_6321);
                }
            }
            i_6318 = i_6318 + 1;
        }
        u_3_9082 = self.f_smooth01_150(S_6315.lamp_.get(), 0.0, 0.3);;
        i_2_9078 = 0;;
        'l2: while (i_2_9078 < 2) {
            self.f_HALO_994(&S_6315, (50 + i_2_9078), L_6322.at(i_2_9078)[0], L_6322.at(i_2_9078)[1], 11, (0.3 * u_3_9082));
            i_2_9078 = i_2_9078 + 1;
        }
        self.f_HALO_994(&S_6315, 52, 99.0, 17.0, 8, (0.2 * u_3_9082));
        if (dk_6317 > 0.05) {
            self.f_HALOS_995(&S_6315.hm_.get(), dk_6317);
        }
        if (u_3_9082 > 0.01) {
            i_3_9079 = 0;;
            'l3: while (i_3_9079 < 2) {
                self.f_RECT_999_1(&M_6316, M_6316.d[11].get(), (L_6322.at(i_3_9079)[0] - 1.0), (L_6322.at(i_3_9079)[1] - 1.0), 3, 3, self.g_W1C_5828, u_3_9082);
                i_3_9079 = i_3_9079 + 1;
            }
            self.f_RECT_999_3(&M_6316, M_6316.d[12].get(), 97, 15, 5, 5, self.g_W1C_5828, (u_3_9082 * (0.4 + (0.45 * dk_6317))));
            i_4_9080 = 0;;
            'l4: while (i_4_9080 < 3) {
                self.f_RECT_999_4(&M_6316, M_6316.d[13].get(), (106 + (i_4_9080 * 5)), (S_6315.hy_.get() - 9.0), 2, 3, (if ((i_4_9080 == 1) && (((i32f((S_6315.T_.get() / 9.0)) | i32i(0)) % 3) == 0)) { self.g_W3C_5829 } else { self.g_W1C_5828 }), u_3_9082);
                i_4_9080 = i_4_9080 + 1;
            }
            if (dk_6317 > 0.05) {
                self.f_warm_652_1(112, (S_6315.hy_.get() - 7.0), 14, ((0.2 * u_3_9082) * dk_6317), &Arr::of(vec![255.0, 160.0, 64.0]));
            }
            if (dk_6317 > 0.05) {
                y_6324 = 42;;
                'l5: while (y_6324 < 60) {
                    x_6323 = 4;;
                    'l6: while (x_6323 < 38) {
                        'c6: {
                            if !(self.g_GND_5807.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(x_6323, y_6324))) != 0) {
                                break 'c6;
                            }
                            g_3_9085 = (1.0 - (m::sqrt((((((x_6323 - 26) * (x_6323 - 26)) as f64) * 0.6) + ((((y_6324 - 47) * (y_6324 - 47)) * 2) as f64))) / 17.0));;
                            if (g_3_9085 > 0.0) {
                                self.f_blend_1023_0((((y_6324 * 128) + x_6323) * 3), c_6326, (((g_3_9085 * 0.55) * u_3_9082) * dk_6317));
                            }
                        }
                        x_6323 = x_6323 + 1;
                    }
                    y_6324 = y_6324 + 1;
                }
            }
        }
        if ((((dk_6317 > 0.05) || (S_6315.P_.r().get(7) > 0.1)) && (S_6315.bp__.get() > 0.0)) && (S_6315.bp__.get() < 1.0)) {
            u_4_9083 = m::max(dk_6317, S_6315.P_.r().get(7));;
            x_3_9090 = i64f(m::round((S_6315.BX_.get() - (17.5 * S_6315.BZ_.get()))));;
            y_3_9088 = i64f(m::round((S_6315.BY_.get() - (13.0 * S_6315.BZ_.get()))));;
            o_6325 = (if (S_6315.bp__.get() < 0.262) { 2.9 } else { 99.0 });;
            self.f_pd2_648_1(x_3_9090, y_3_9088, o_6325, [255.0, 240.0, 160.0], u_4_9083);
            if (S_6315.BZ_.get() > 0.4) {
                self.f_pd2_648_1((x_3_9090 + 1), y_3_9088, o_6325, [255.0, 240.0, 160.0], u_4_9083);
                self.f_pd2_648_1(x_3_9090, (y_3_9088 + 1), o_6325, [255.0, 200.0, 96.0], u_4_9083);
                self.f_pd2_648_1((x_3_9090 + 1), (y_3_9088 + 1), o_6325, [255.0, 200.0, 96.0], u_4_9083);
            }
            if (S_6315.bp__.get() > 0.2) {
                self.f_warm_652_2(x_3_9090, y_3_9088, i64f(m::round((4.0 + (6.0 * S_6315.BZ_.get())))), (((0.2 + (0.12 * S_6315.P_.r().get(7))) * (0.35 + (0.65 * dk_6317))) * u_4_9083), &Arr::of(vec![255.0, 160.0, 64.0]));
            }
        }
    }

    fn f_PUDDLES_1007(&self, S_6467: &R<S8>, sky_6468: &Arr<f64>, u_6469: f64, T_6470: f64, ice_6471: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6472: i64 = 0;
        let mut y_6473: i64 = 0;
        let mut o_6474: i64 = 0;
        let mut sy_6475: i64 = 0;
        let mut c_6476: i64 = 0;
        let mut q_6477: f64 = f64::NAN;
        y_6473 = 45;;
        'l1: while (y_6473 < 64) {
            x_6472 = 0;;
            'l2: while (x_6472 < 34) {
                'c2: {
                    q_6477 = ((0.5 + (0.27 * m::sin((((x_6472 as f64) * 0.31) + ((y_6473 as f64) * 0.8))))) + (0.25 * m::sin(((((x_6472 as f64) * 0.13) - ((y_6473 as f64) * 1.5)) + 2.0))));;
                    if ((self.g_GND_5807.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(x_6472, y_6473))) != 1) || (q_6477 > (0.15 + (0.55 * u_6469)))) {
                        break 'c2;
                    }
                    o_6474 = (((y_6473 * 128) + x_6472) * 3);;
                    sy_6475 = i64f(m::round(((2.0 * self.f_baseY_920_1(x_6472)) - (y_6473 as f64))));;
                    c_6476 = (((0.max(sy_6475) * 128) + self.f_clamp_2_1(i64f(m::round(((x_6472 as f64) + m::sin((((y_6473 * 2) as f64) + T_6470))))), 0, 127)) * 3);;
                    self.f_blend_1023_0(o_6474, (if ((ice_6471 > 0.3) && (q_6477 > 0.3)) { self.g_ICE_5812 } else { [(((l_g_fb_5.geti(c_6476) as f64) * 0.6) + (sky_6468.get(0) * 0.4)), (((l_g_fb_5.geti((c_6476 + 1)) as f64) * 0.6) + (sky_6468.get(1) * 0.4)), (((l_g_fb_5.geti((c_6476 + 2)) as f64) * 0.6) + (sky_6468.get(2) * 0.4))] }), m::min(0.7, u_6469));
                }
                x_6472 = x_6472 + 1;
            }
            y_6473 = y_6473 + 1;
        }
    }

    fn f_wnoise_85(&self, x_793: f64, y_794: f64) -> f64 {
        let mut xi_795: i64 = 0;
        let mut yi_796: i64 = 0;
        let mut xf_797: f64 = f64::NAN;
        let mut yf_798: f64 = f64::NAN;
        let mut a_799: f64 = f64::NAN;
        let mut b_800: f64 = f64::NAN;
        let mut c_801: f64 = f64::NAN;
        let mut d_802: f64 = f64::NAN;
        let mut xf_2_6934: f64 = f64::NAN;
        let mut yf_2_6935: f64 = f64::NAN;
        xi_795 = i64f(m::floor(x_793));
        yi_796 = i64f(m::floor(y_794));
        xf_797 = (x_793 - (xi_795 as f64));
        yf_798 = (y_794 - (yi_796 as f64));
        xf_2_6934 = ((xf_797 * xf_797) * (3.0 - (2.0 * xf_797)));;
        yf_2_6935 = ((yf_798 * yf_798) * (3.0 - (2.0 * yf_798)));;
        a_799 = self.f_hsh_84_1((xi_795 + (yi_796 * 57)));
        b_800 = self.f_hsh_84_1(((xi_795 + 1) + (yi_796 * 57)));
        c_801 = self.f_hsh_84_1((xi_795 + ((yi_796 + 1) * 57)));
        d_802 = self.f_hsh_84_1(((xi_795 + 1) + ((yi_796 + 1) * 57)));
        return (((a_799 + ((b_800 - a_799) * xf_2_6934)) + ((c_801 - a_799) * yf_2_6935)) + (((((a_799 - b_800) - c_801) + d_802) * xf_2_6934) * yf_2_6935));
    }

    fn f_wfbm_86(&self, x_803: f64, y_804: f64) -> f64 {
        return (((self.f_wnoise_85(x_803, y_804) * 0.55) + (self.f_wnoise_85(((x_803 * 2.1) + 5.2), ((y_804 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_85(((x_803 * 4.3) + 9.1), ((y_804 * 4.3) + 3.7)) * 0.15));
    }

    fn f_watY_922_1(&self, x_5908: i64, l_5909: i64) -> f64 {
        return (38.0 + (if (x_5908 < 44) { (((44 - x_5908) as f64) * (1.0 - (0.2 * (l_5909 as f64)))) } else { (((x_5908 - 44) as f64) * (0.21 - (0.035 * (l_5909 as f64)))) }));
    }

    fn f_FIELDS_1002(&self) {
        let mut x_6391: i64 = 0;
        let mut y_6392: i64 = 0;
        let mut i_6393: i64 = 0;
        let mut r_6394: RngF = <RngF>::u();
        let mut n_6395: i64 = 0;
        let mut P_6396: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_6397: f64 = f64::NAN;
        let mut b_6398: f64 = f64::NAN;
        let mut d_6399: f64 = f64::NAN;
        let mut dx_6400: f64 = f64::NAN;
        let mut dy_6401: f64 = f64::NAN;
        let mut i_2_9118: i64 = 0;
        let mut y_2_9119: i64 = 0;
        let mut x_3_9121: i64 = 0;
        let mut d_3_9127: f64 = f64::NAN;
        r_6394 = RngF::of(5.0);
        n_6395 = 90;
        P_6396 = Arr::<[f64; 2]>::of(vec![]);
        i_6393 = 0;;
        'l1: while (i_6393 < n_6395) {
            let _ = P_6396.clone().push([(r_6394.clone().next() * 160.0), (r_6394.clone().next() * 30.0)]);
            i_6393 = i_6393 + 1;
        }
        self.g_FLO_5841.set(Ta::<f32>::new(((160 * 26) as f64)));;
        self.g_FRZ_5842.set(Ta::<f32>::new(((128 * 26) as f64)));;
        y_6392 = 0;;
        'l2: while (y_6392 < 26) {
            x_6391 = 0;;
            'l3: while (x_6391 < 160) {
                a_6397 = { let a_ = 99.0; b_6398 = a_; a_ };;
                i_2_9118 = 0;;
                'l4: while (i_2_9118 < n_6395) {
                    dx_6400 = m::abs((P_6396.at(i_2_9118)[0] - (x_6391 as f64)));;
                    if (dx_6400 > 80.0) {
                        dx_6400 = (160.0 - dx_6400);;
                    }
                    dy_6401 = ((P_6396.at(i_2_9118)[1] - (y_6392 as f64)) * 2.3);;
                    d_6399 = m::sqrt(((dx_6400 * dx_6400) + (dy_6401 * dy_6401)));;
                    if (d_6399 < a_6397) {
                        b_6398 = a_6397;;
                        a_6397 = d_6399;;
                    } else {
                        if (d_6399 < b_6398) {
                            b_6398 = d_6399;;
                        }
                    }
                    i_2_9118 = i_2_9118 + 1;
                }
                { let t0 = self.g_FLO_5841.get(); let t1 = ((y_6392 * 160) + x_6391); let t2 = (((b_6398 - a_6397) * 0.22) + (0.24 * self.f_wfbm_86(((x_6391 as f64) * 0.2), ((y_6392 as f64) * 0.4)))); t0.set(t1, t2); };
                x_6391 = x_6391 + 1;
            }
            y_6392 = y_6392 + 1;
        }
        y_2_9119 = 0;;
        'l5: while (y_2_9119 < 26) {
            x_3_9121 = 0;;
            'l6: while (x_3_9121 < 128) {
                d_3_9127 = m::min(1.0, (m::max(0.0, (((y_2_9119 + 38) as f64) - self.f_watY_922_1(x_3_9121, 0))) / 14.0));;
                { let t3 = self.g_FRZ_5842.get(); let t4 = ((y_2_9119 * 128) + x_3_9121); let t5 = self.f_clamp_2_0(((0.55 * d_3_9127) + (0.4 * self.f_wfbm_86(((x_3_9121 as f64) * 0.09), (((y_2_9119 as f64) * 0.2) + 7.0)))), 0, 1); t3.set(t4, t5); };
                x_3_9121 = x_3_9121 + 1;
            }
            y_2_9119 = y_2_9119 + 1;
        }
    }

    fn f_CANAL_1003(&self, S_6402: &R<S8>, M_6403: &R<S25>, wc_6404: &Arr<f64>, gc_6405: &Arr<f64>, dkc_6406: &Arr<f64>, T_6407: f64, fogc_6408: &Arr<f64>) {
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let l_g_ML_5779 = self.g_ML_5779.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6409: i64 = 0;
        let mut y_6410: i64 = 0;
        let mut i_6411: i64 = 0;
        let mut o_6412: i64 = 0;
        let mut wt_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut sy_6415: i64 = 0;
        let mut sx_6416: i64 = 0;
        let mut so_6417: i64 = 0;
        let mut rf_6418: f64 = f64::NAN;
        let mut r_6419: f64 = f64::NAN;
        let mut near_6420: f64 = f64::NAN;
        let mut wv_6421: f64 = f64::NAN;
        let mut ic_6422: f64 = f64::NAN;
        let mut sl_6423: f64 = f64::NAN;
        let mut amp_6424: f64 = f64::NAN;
        let mut w_6425: f64 = f64::NAN;
        let mut fg_6426: f64 = f64::NAN;
        let mut l_6428: f64 = f64::NAN;
        let mut f_6429: f64 = f64::NAN;
        let mut a_6430: f64 = f64::NAN;
        let mut s1_6431: f64 = f64::NAN;
        let mut s2_6432: f64 = f64::NAN;
        let mut ch_6433: f64 = f64::NAN;
        let mut c0_6434: f64 = f64::NAN;
        let mut c1_6435: f64 = f64::NAN;
        let mut c2_6436: f64 = f64::NAN;
        let mut j_6437: i64 = 0;
        let mut g_6438: i64 = 0;
        let mut l0_6439: f64 = f64::NAN;
        let mut l1_6440: f64 = f64::NAN;
        let mut l2_6441: f64 = f64::NAN;
        let mut so_2_9140: f64 = f64::NAN;
        let mut so_3_9141: f64 = f64::NAN;
        let mut r_2_9143: f64 = f64::NAN;
        let mut r_3_9144: f64 = f64::NAN;
        let mut r_4_9145: f64 = f64::NAN;
        let mut r_5_9146: f64 = f64::NAN;
        let mut a_3_9152: f64 = f64::NAN;
        let mut a_4_9153: f64 = f64::NAN;
        let mut a_5_9154: f64 = f64::NAN;
        let mut a_6_9155: f64 = f64::NAN;
        let mut f_3_9158: f64 = f64::NAN;
        let mut f_4_9159: f64 = f64::NAN;
        ic_6422 = S_6402.ice_.get();
        sl_6423 = S_6402.slu_.get();
        amp_6424 = (S_6402.rip_.get() + (1.7 * S_6402.brk_.get()));
        w_6425 = M_6403.d[9].get();
        fg_6426 = S_6402.W_.r().get(7);
        ch_6433 = S_6402.chp_.get();
        l0_6439 = ((wc_6404.get(0) * 0.6) + 90.0);
        l1_6440 = ((wc_6404.get(1) * 0.6) + 96.0);
        l2_6441 = ((wc_6404.get(2) * 0.6) + 100.0);
        if !self.g_FLO_5841.get().some() {
            self.f_FIELDS_1002();
        }
        rf_6418 = (S_6402.rfl_.get() * (1.0 - (0.9 * ic_6422)));;
        y_6410 = 40;;
        'l1: while (y_6410 < 64) {
            near_6420 = (((y_6410 - 38) as f64) / 26.0);;
            s1_6431 = (((y_6410 as f64) * 2.1) + (T_6407 * 1.1));;
            s2_6432 = (((y_6410 as f64) * 4.7) - (T_6407 * 1.6));;
            wv_6421 = ((amp_6424 * near_6420) * ((0.75 * m::sin(s1_6431)) + (0.45 * m::sin(s2_6432))));;
            g_6438 = (if (m::sin((((y_6410 as f64) * 2.9) + (T_6407 * 0.35))) > (0.72 - (0.3 * m::min(1.0, (amp_6424 * 0.5))))) { 1 } else { 0 });;
            x_6409 = 8;; i_6411 = self.f_pI_615_1(8, y_6410);; o_6412 = (((y_6410 * 128) + 8) * 3);;
            'l2: while (x_6409 < 128) {
                'c2: {
                    if ((self.g_B_4029.r().geti(i_6411) as f64) != w_6425) {
                        break 'c2;
                    }
                    wt_6413 = l_g_WT_5778.get(x_6409);;
                    d_6414 = ((y_6410 as f64) - l_g_ML_5779.get(x_6409));;
                    sx_6416 = self.f_clamp_2_1(i64f(m::round((((x_6409 as f64) + wv_6421) + (if (amp_6424 > 1.4) { (((0.35 * amp_6424) * near_6420) * m::sin(((((x_6409 as f64) * 0.28) + ((y_6410 as f64) * 1.3)) - (T_6407 * 2.0)))) } else { 0.0 })))), 0, 127);;
                    sy_6415 = (-1);;
                    if (d_6414 > 0.0) {
                        sy_6415 = i64f(m::round(((2.0 * l_g_ML_5779.get(x_6409)) - (y_6410 as f64))));;
                        if ((sy_6415 < 0) || !(self.g_OBJ_5811.r().geti(self.g_B_4029.r().geti(self.f_pI_615_1(sx_6416, sy_6415))) != 0)) {
                            sy_6415 = (-1);;
                        }
                    }
                    if (sy_6415 < 0) {
                        sy_6415 = i64f(m::round((((2.0 * (if ((x_6409 > 36) && (x_6409 < 74)) { 44.0 } else { wt_6413 })) - (y_6410 as f64)) - 1.0)));;
                        if (sy_6415 < 0) {
                            sy_6415 = 0;;
                        }
                    }
                    so_6417 = (((sy_6415 * 128) + sx_6416) * 3);;
                    r_6419 = (rf_6418 * (0.98 - (0.2 * near_6420)));;
                    c0_6434 = (wc_6404.get(0) + ((((l_g_fb_5.geti(so_6417) as f64) * 0.94) - wc_6404.get(0)) * r_6419));;
                    c1_6435 = (wc_6404.get(1) + ((((l_g_fb_5.geti((so_6417 + 1)) as f64) * 0.94) - wc_6404.get(1)) * r_6419));;
                    c2_6436 = (wc_6404.get(2) + ((((l_g_fb_5.geti((so_6417 + 2)) as f64) * 0.96) - wc_6404.get(2)) * r_6419));;
                    if (y_6410 < 43) {
                        c0_6434 = (c0_6434 * 0.86);;
                        c1_6435 = (c1_6435 * 0.86);;
                        c2_6436 = (c2_6436 * 0.9);;
                    }
                    if ((g_6438 != 0) && ((((((((x_6409 as f64) * 0.6) + (T_6407 * 1.5)) + ((y_6410 * 7) as f64)) % 23.0) + 23.0) % 23.0) < (7.0 + (6.0 * near_6420)))) {
                        a_6430 = (0.2 * (1.0 - ic_6422));;
                        c0_6434 = (c0_6434 + ((gc_6405.get(0) - c0_6434) * a_6430));;
                        c1_6435 = (c1_6435 + ((gc_6405.get(1) - c1_6435) * a_6430));;
                        c2_6436 = (c2_6436 + ((gc_6405.get(2) - c2_6436) * a_6430));;
                    }
                    if (ch_6433 > 0.03) {
                        j_6437 = 4;;
                        'l3: while (j_6437 >= 0) {
                            if (self.g_CR_5780.at(j_6437).get(x_6409) <= (y_6410 as f64)) {
                                break 'l3;
                            }
                            j_6437 = j_6437 - 1;
                        }
                        if (j_6437 >= 0) {
                            f_6429 = ((y_6410 as f64) - self.g_CR_5780.at(j_6437).get(x_6409));;
                            a_3_9152 = (vg(&self.g_CA_5782, j_6437) * ch_6433);;
                            l_6428 = (self.g_CR_5780.at(j_6437).get((if (x_6409 > 0) { (x_6409 - 1) } else { 0 })) - self.g_CR_5780.at(j_6437).get(x_6409));;
                            if (f_6429 < 1.0) {
                                r_2_9143 = m::min(0.9, (ch_6433 * 1.2));;
                                if (self.g_CR_5780.at(j_6437).get(x_6409) < (vg(&self.g_CY_5781, j_6437) - (a_3_9152 * 0.3))) {
                                    c0_6434 = (c0_6434 + ((246.0 - c0_6434) * r_2_9143));;
                                    c1_6435 = (c1_6435 + ((252.0 - c1_6435) * r_2_9143));;
                                    c2_6436 = (c2_6436 + ((255.0 - c2_6436) * r_2_9143));;
                                } else {
                                    r_2_9143 = (r_2_9143 * 0.42);;
                                    c0_6434 = (c0_6434 + ((l0_6439 - c0_6434) * r_2_9143));;
                                    c1_6435 = (c1_6435 + ((l1_6440 - c1_6435) * r_2_9143));;
                                    c2_6436 = (c2_6436 + ((l2_6441 - c2_6436) * r_2_9143));;
                                }
                            } else {
                                if (f_6429 < (1.5 + a_3_9152)) {
                                    r_3_9144 = ((m::min(0.86, ch_6433) * (1.0 - ((0.8 * (f_6429 - 1.0)) / (a_3_9152 + 1.0)))) * (if (self.g_CR_5780.at(j_6437).get(x_6409) < vg(&self.g_CY_5781, j_6437)) { 1.0 } else { 0.5 }));;
                                    c0_6434 = (c0_6434 + ((dkc_6406.get(0) - c0_6434) * r_3_9144));;
                                    c1_6435 = (c1_6435 + ((dkc_6406.get(1) - c1_6435) * r_3_9144));;
                                    c2_6436 = (c2_6436 + ((dkc_6406.get(2) - c2_6436) * r_3_9144));;
                                }
                            }
                        }
                    }
                    if (sl_6423 > 0.02) {
                        f_3_9158 = self.g_FLO_5841.r().get((((y_6410 - 38) * 160) + ((x_6409 + i64f(m::floor((T_6407 * 0.8)))) % 160)));;
                        a_4_9153 = (1.02 - (0.66 * sl_6423));;
                        if (f_3_9158 > a_4_9153) {
                            r_4_9145 = (if (f_3_9158 < (a_4_9153 + 0.1)) { 0.6 } else { 0.88 });;
                            so_2_9140 = (if (f_3_9158 < (a_4_9153 + 0.12)) { 0.8 } else { 1.0 });;
                            c0_6434 = (c0_6434 + (((S_6402.icc_.get()[0] * so_2_9140) - c0_6434) * r_4_9145));;
                            c1_6435 = (c1_6435 + (((S_6402.icc_.get()[1] * so_2_9140) - c1_6435) * r_4_9145));;
                            c2_6436 = (c2_6436 + (((S_6402.icc_.get()[2] * so_2_9140) - c2_6436) * r_4_9145));;
                        }
                    }
                    if (ic_6422 > 0.02) {
                        f_4_9159 = ((ic_6422 * 1.12) - self.g_FRZ_5842.r().get((((y_6410 - 38) * 128) + x_6409)));;
                        if (f_4_9159 > 0.0) {
                            r_5_9146 = 0.9;;
                            so_3_9141 = (if ((f_4_9159 < 0.04) && (ic_6422 < 0.97)) { 1.08 } else { (if ((((((x_6409 as f64) * 0.5) + ((y_6410 as f64) * 2.3)) + (3.0 * self.f_torn_737((((x_6409 as f64) * 0.3) + (y_6410 as f64))))) % 19.0) < 5.0) { 0.9 } else { 1.0 }) });;
                            a_5_9154 = self.g_FLO_5841.r().get((((y_6410 - 38) * 160) + x_6409));;
                            if (a_5_9154 < 0.13) {
                                so_3_9141 = (so_3_9141 * 0.86);;
                            }
                            c0_6434 = (c0_6434 + ((m::min(255.0, (S_6402.icc_.get()[0] * so_3_9141)) - c0_6434) * r_5_9146));;
                            c1_6435 = (c1_6435 + ((m::min(255.0, (S_6402.icc_.get()[1] * so_3_9141)) - c1_6435) * r_5_9146));;
                            c2_6436 = (c2_6436 + ((m::min(255.0, (S_6402.icc_.get()[2] * m::min(1.05, (so_3_9141 * 1.04)))) - c2_6436) * r_5_9146));;
                        }
                    }
                    if (fg_6426 > 0.02) {
                        a_6_9155 = (fg_6426 * m::max(0.12, (0.92 - (near_6420 * 0.95))));;
                        c0_6434 = (c0_6434 + ((fogc_6408.get(0) - c0_6434) * a_6_9155));;
                        c1_6435 = (c1_6435 + ((fogc_6408.get(1) - c1_6435) * a_6_9155));;
                        c2_6436 = (c2_6436 + ((fogc_6408.get(2) - c2_6436) * a_6_9155));;
                    }
                    l_g_fb_5.set(o_6412, c0_6434);;
                    l_g_fb_5.set((o_6412 + 1), c1_6435);;
                    l_g_fb_5.set((o_6412 + 2), c2_6436);;
                }
                x_6409 = x_6409 + 1; i_6411 = i_6411 + 1; o_6412 = (o_6412 + 3);;
            }
            y_6410 = y_6410 + 1;
        }
    }

    fn f_wpx_1004_0(&self, S_6442: &R<S8>, x_6443: f64, y_6444: i64, c_6445: &Arr<f64>, a_6446: f64) {
        let mut x_2_9161: i64 = 0;
        let mut y_2_9162: i64 = 0;
        x_2_9161 = i64f(m::floor(x_6443));;
        y_2_9162 = y_6444;;
        if (((((x_2_9161 < 0) || (y_2_9162 < 40)) || (x_2_9161 > 127)) || (y_2_9162 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_9161, y_2_9162)) as f64) != S_6442.M_.r().d[9].get())) {
            return;
        }
        self.f_blend_1023_1((((y_2_9162 * 128) + x_2_9161) * 3), &c_6445, (if (a_6446 > 1.0) { 1.0 } else { a_6446 }));
    }

    fn f_wpx_1004_1(&self, S_6442: &R<S8>, x_6443: f64, y_6444: f64, c_6445: [f64; 3], a_6446: f64) {
        let mut x_2_9161: i64 = 0;
        let mut y_2_9162: i64 = 0;
        x_2_9161 = i64f(m::floor(x_6443));;
        y_2_9162 = i64f(m::floor(y_6444));;
        if (((((x_2_9161 < 0) || (y_2_9162 < 40)) || (x_2_9161 > 127)) || (y_2_9162 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_9161, y_2_9162)) as f64) != S_6442.M_.r().d[9].get())) {
            return;
        }
        self.f_blend_1023_0((((y_2_9162 * 128) + x_2_9161) * 3), c_6445, (if (a_6446 > 1.0) { 1.0 } else { a_6446 }));
    }

    fn f_wpx_1004_2(&self, S_6442: &R<S8>, x_6443: f64, y_6444: f64, c_6445: &Arr<f64>, a_6446: f64) {
        let mut x_2_9161: i64 = 0;
        let mut y_2_9162: i64 = 0;
        x_2_9161 = i64f(m::floor(x_6443));;
        y_2_9162 = i64f(m::floor(y_6444));;
        if (((((x_2_9161 < 0) || (y_2_9162 < 40)) || (x_2_9161 > 127)) || (y_2_9162 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_9161, y_2_9162)) as f64) != S_6442.M_.r().d[9].get())) {
            return;
        }
        self.f_blend_1023_1((((y_2_9162 * 128) + x_2_9161) * 3), &c_6445, (if (a_6446 > 1.0) { 1.0 } else { a_6446 }));
    }

    fn f_wpx_1004_3(&self, S_6442: &R<S8>, x_6443: i64, y_6444: i64, c_6445: &Arr<f64>, a_6446: f64) {
        let mut x_2_9161: i64 = 0;
        let mut y_2_9162: i64 = 0;
        x_2_9161 = x_6443;;
        y_2_9162 = y_6444;;
        if (((((x_2_9161 < 0) || (y_2_9162 < 40)) || (x_2_9161 > 127)) || (y_2_9162 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_9161, y_2_9162)) as f64) != S_6442.M_.r().d[9].get())) {
            return;
        }
        self.f_blend_1023_1((((y_2_9162 * 128) + x_2_9161) * 3), &c_6445, (if (a_6446 > 1.0) { 1.0 } else { a_6446 }));
    }

    fn f_WATX_1005(&self, S_6447: &R<S8>, T_6448: f64, dc_6449: &Arr<f64>, hi_6450: &Arr<f64>, w1_6451: f64, w2_6452: f64) {
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let mut y_6453: i64 = 0;
        let mut x_6454: f64 = f64::NAN;
        let mut w_6455: f64 = f64::NAN;
        let mut a_6456: f64 = f64::NAN;
        let mut n_6457: f64 = f64::NAN;
        let mut u_6458: f64 = f64::NAN;
        let mut cx_6459: f64 = f64::NAN;
        let mut p_6460: f64 = f64::NAN;
        let mut z_6461: f64 = f64::NAN;
        let mut i_6462: i64 = 0;
        let mut a_2_9163: f64 = f64::NAN;
        let mut u_3_9168: f64 = f64::NAN;
        let mut x_3_9170: i64 = 0;
        let mut x_4_9171: i64 = 0;
        let mut i_2_9172: i64 = 0;
        let mut i_4_9174: i64 = 0;
        a_6456 = ((S_6447.dsc_.r().get(4) * (((w1_6451 * 0.85) + (w2_6452 * 0.62)) + (0.3 * ((1.0 - w1_6451) - w2_6452)))) * (1.0 - (0.6 * S_6447.ice_.get())));
        cx_6459 = (57.0 + ((1.0 - w1_6451) * 3.0));
        p_6460 = S_6447.bp__.get();
        z_6461 = S_6447.BZ_.get();
        if (a_6456 > 0.03) {
            y_6453 = 41;;
            'l1: while (y_6453 < 64) {
                'c1: {
                    n_6457 = (((y_6453 - 40) as f64) / 24.0);;
                    w_6455 = ((1.5 + (n_6457 * 7.0)) + ((0.6 + (n_6457 * 2.0)) * m::sin((((y_6453 as f64) * 2.3) + (T_6448 * 1.6)))));;
                    u_6458 = ((cx_6459 + (n_6457 * 3.0)) + ((1.3 * n_6457) * m::sin((((y_6453 as f64) * 1.9) - T_6448))));;
                    if (m::sin((((y_6453 as f64) * 1.7) + (T_6448 * 0.6))) < (-0.62)) {
                        break 'c1;
                    }
                    x_6454 = (-w_6455);;
                    'l2: while (x_6454 <= w_6455) {
                        self.f_wpx_1004_0(&S_6447, (u_6458 + x_6454), y_6453, &dc_6449, (a_6456 * (if (m::abs(x_6454) < (w_6455 * 0.5)) { 1.0 } else { 0.5 })));
                        x_6454 = x_6454 + 1.0;
                    }
                }
                y_6453 = y_6453 + 1;
            }
        }
        if (((p_6460 > 0.05) && (p_6460 < 1.0)) && (S_6447.bv_.get() > 0.01)) {
            a_2_9163 = (m::min(1.0, (S_6447.bv_.get() * 20.0)) * (1.0 - (0.6 * S_6447.W_.r().get(7))));;
            i_6462 = 0;;
            'l3: while ((i_6462 as f64) < (26.0 * z_6461)) {
                self.f_wpx_1004_1(&S_6447, ((S_6447.BX_.get() - (18.0 * z_6461)) - (i_6462 as f64)), ((S_6447.BY_.get() + ((((i_6462 as f64) * 0.02) - 0.2) * z_6461)) - ((i_6462 as f64) * 0.1)), self.g_WHT_5814, (((a_2_9163 * 0.7) * (1.0 - ((i_6462 as f64) / (26.0 * z_6461)))) * (if (self.f_hsh_84_1(i64f(m::floor(((i_6462 as f64) + (T_6448 * 9.0))))) > 0.35) { 1.0 } else { 0.3 })));
                self.f_wpx_1004_2(&S_6447, ((S_6447.BX_.get() - (12.0 * z_6461)) - ((i_6462 as f64) * 1.2)), ((S_6447.BY_.get() + 1.0) + ((i_6462 as f64) * 0.12)), &hi_6450, ((a_2_9163 * 0.6) * (1.0 - ((i_6462 as f64) / (26.0 * z_6461)))));
                i_6462 = i_6462 + 1;
            }
            i_2_9172 = (-16);;
            'l4: while (i_2_9172 < 17) {
                self.f_wpx_1004_1(&S_6447, (S_6447.BX_.get() + ((i_2_9172 as f64) * z_6461)), (S_6447.BY_.get() + 1.0), self.g_WHT_5814, (a_2_9163 * (if (i_2_9172 > 6) { 0.85 } else { 0.3 })));
                i_2_9172 = i_2_9172 + 1;
            }
        }
        if (S_6447.brk_.get() > 0.05) {
            i_4_9174 = 0;;
            'l5: while (i_4_9174 < 4) {
                u_3_9168 = (((T_6448 * 0.33) + ((i_4_9174 as f64) * 0.25)) % 1.0);;
                x_3_9170 = 0;;
                'l6: while (x_3_9170 < 9) {
                    self.f_wpx_1004_2(&S_6447, ((((S_6447.BX_.get() - (24.0 * z_6461)) - (26.0 * u_3_9168)) + (x_3_9170 as f64)) + (i_4_9174 as f64)), (((47 + (i_4_9174 * 4)) as f64) + (u_3_9168 * 5.0)), &hi_6450, ((S_6447.brk_.get() * 0.5) * m::sin((3.141592653589793 * u_3_9168))));
                    x_3_9170 = x_3_9170 + 1;
                }
                i_4_9174 = i_4_9174 + 1;
            }
        }
        x_4_9171 = 0;;
        'l7: while (x_4_9171 < 128) {
            self.f_wpx_1004_3(&S_6447, x_4_9171, i64f(m::round(l_g_WT_5778.get(x_4_9171))), &hi_6450, (if ((x_4_9171 > 37) && (x_4_9171 < 73)) { 0.0 } else { (0.3 + (0.3 * S_6447.chp_.get())) }));
            x_4_9171 = x_4_9171 + 1;
        }
    }

    fn f_pd2_648_3(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SPL_1040(&self, S_6699: &R<S8>, dt_6700: f64, hi_6701: &Arr<f64>) {
        let mut i_6702: i64 = 0;
        let mut q_6703: R<S24> = <R<S24>>::u();
        i_6702 = (S_6699.sp2_.r().len() - 1);;
        'l1: while (i_6702 >= 0) {
            'c1: {
                q_6703 = S_6699.sp2_.r().get(i_6702);;
                {  let t0 = q_6703.t_.get(); let t1 = (t0 + dt_6700); q_6703.t_.set(t1);  };
                {  let t2 = q_6703.vy_.get(); let t3 = (t2 + (70.0 * dt_6700)); q_6703.vy_.set(t3);  };
                {  let t4 = q_6703.x_.get(); let t5 = (t4 + (q_6703.vx_.get() * dt_6700)); q_6703.x_.set(t5);  };
                {  let t6 = q_6703.y_.get(); let t7 = (t6 + (q_6703.vy_.get() * dt_6700)); q_6703.y_.set(t7);  };
                if ((q_6703.t_.get() > 1.3) || (q_6703.y_.get() > { let t8 = q_6703.g_.get(); if tr(t8) { t8 } else { 57.0 } })) {
                    let _ = S_6699.sp2_.r().splice((i_6702 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_3(q_6703.x_.get(), q_6703.y_.get(), 99, &{ let t9 = q_6703.c_.get(); if t9.some() { t9 } else { hi_6701.clone() } }, (1.0 - (q_6703.t_.get() * 0.6)));
                if q_6703.c_.get().some() {
                    self.f_pd2_648_3((q_6703.x_.get() + 1.0), q_6703.y_.get(), 99, &q_6703.c_.get(), (0.9 - (q_6703.t_.get() * 0.6)));
                }
            }
            i_6702 = i_6702 - 1;
        }
    }

    fn f_floorAt_1013_0(&self, x_6509: f64, d_6510: f64) -> f64 {
        let l_g_TOPY_5763 = self.g_TOPY_5763.sl();
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let mut x_2_9193: i64 = 0;
        let mut d_2_9194: i64 = 0;
        x_2_9193 = self.f_clamp_2_1(i64f(m::floor(x_6509)), 0, 127);;
        d_2_9194 = i64f(m::floor(d_6510));;
        return (if (d_2_9194 < 1) { (if ((x_2_9193 > 100) && (x_2_9193 < 124)) { 44.0 } else { (if ((x_2_9193 < 38) || (x_2_9193 > 75)) { l_g_TOPY_5763.get(x_2_9193) } else { 38.0 }) }) } else { (if (x_2_9193 < 20) { ((50 + (i32i(x_2_9193) & i32i(7))) as f64) } else { (if (d_2_9194 < 2) { m::max(44.0, (l_g_WT_5778.get(x_2_9193) + 2.0)) } else { ((58 + (i32i(x_2_9193) & i32i(3))) as f64) }) }) });
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_wetp_1012(&self, x_6507: f64, y_6508: f64) -> bool {
        let mut x_2_9191: i64 = 0;
        let mut y_2_9192: i64 = 0;
        x_2_9191 = i64f(m::floor(x_6507));;
        y_2_9192 = i64f(m::floor(y_6508));;
        return (((((x_2_9191 < 0) || (y_2_9192 < 0)) || (x_2_9191 > 127)) || (y_2_9192 > 63)) || !(self.g_DRY_5762.r().geti(((y_2_9192 * 128) + x_2_9191)) != 0));
    }

    fn f_F_RAIN_1043(&self, k_6719: &R<S12>, S_6720: &R<S8>, sl_6721: f64, am_6722: f64, len_6723: f64, hi_6724: &Arr<f64>, shc_6725: &Arr<f64>) {
        let mut ln_6726: i64 = 0;
        let mut P_6727: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6728: f64 = f64::NAN;
        let mut i_6729: i64 = 0;
        let mut j_6730: i64 = 0;
        let mut r_6731: R<S26> = <R<S26>>::u();
        let mut x_6732: f64 = f64::NAN;
        let mut y_6733: f64 = f64::NAN;
        let mut D_6734: f64 = f64::NAN;
        let mut g_6735: f64 = f64::NAN;
        P_6727 = S_6720.P_.get();
        dt_6728 = k_6719.dt_.get();
        i_6729 = 0;;
        'l1: while (i_6729 < 110) {
            'c1: {
                r_6731 = S_6720.rn_.r().get(i_6729);;
                if ((!r_6731.on_.get() && (r_6731.y_.get() > 0.0)) && (am_6722 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6731.y_.get(); let t1 = (t0 + ((dt_6728 * ((62.0 + (34.0 * P_6727.get(8))) + (24.0 * P_6727.get(4)))) * r_6731.s_.get())); r_6731.y_.set(t1);  };
                {  let t2 = r_6731.x_.get(); let t3 = (t2 + ((dt_6728 * sl_6721) * 70.0)); r_6731.x_.set(t3);  };
                g_6735 = (if tr(r_6731.d_.get()) { self.f_floorAt_1013_0(r_6731.x_.get(), (r_6731.d_.get() - 1.0)) } else { 62.0 });;
                if (r_6731.y_.get() > g_6735) {
                    if (((r_6731.on_.get() && tr(r_6731.d_.get())) && (r_6731.y_.get() > 4.0)) && (self.f_rU_134() < 0.8)) {
                        let _ = S_6720.rg_.r().push(Arr::<f64>::of(vec![(r_6731.x_.get() + 1e-7), m::min(62.0, g_6735), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6731.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-30.0 * sl_6721) - 6.0), 130); r_6731.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6722); r_6731.on_.set(t6); };
                }
                if !r_6731.on_.get() {
                    break 'c1;
                }
                D_6734 = (if tr(r_6731.d_.get()) { 99.0 } else { 2.6 });;
                ln_6726 = i64f(m::floor((len_6723 + ((((i_6729 * 7) % 10) as f64) / 10.0))));;
                j_6730 = 0;;
                'l2: while (j_6730 < ln_6726) {
                    'c2: {
                        x_6732 = (r_6731.x_.get() - (sl_6721 * (j_6730 as f64)));;
                        y_6733 = (r_6731.y_.get() - (j_6730 as f64));;
                        if (!self.f_wetp_1012(x_6732, y_6733) || (((y_6733 < 18.0) && (x_6732 < 62.0)) && ((i_6729 % 2) != 0))) {
                            break 'c2;
                        }
                        self.f_pd2_648_0((x_6732 + 1.0), y_6733, D_6734, &shc_6725, 0.16);
                        self.f_pd2_648_0(x_6732, y_6733, D_6734, &hi_6724, ((if tr(r_6731.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6730 > (ln_6726 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6730 = j_6730 + 1;
                }
            }
            i_6729 = i_6729 + 1;
        }
    }

    fn f_F_RING_1038(&self, S_6681: &R<S8>, dt_6682: f64, hi_6683: &Arr<f64>) {
        let mut i_6684: i64 = 0;
        let mut a_6685: f64 = f64::NAN;
        let mut u_6686: i64 = 0;
        let mut q_6687: Arr<f64> = <Arr<f64>>::u();
        let mut y_6688: f64 = f64::NAN;
        i_6684 = (S_6681.rg_.r().len() - 1);;
        'l1: while (i_6684 >= 0) {
            'c1: {
                q_6687 = S_6681.rg_.r().get(i_6684);;
                {  let t0 = q_6687.get(2); let t1 = (t0 + dt_6682); q_6687.set(2, t1);  };
                if (q_6687.get(2) > 0.45) {
                    let _ = S_6681.rg_.r().splice((i_6684 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6685 = (1.0 - (q_6687.get(2) / 0.45));;
                u_6686 = (1 + i64f(m::round((q_6687.get(2) * 5.0))));;
                y_6688 = ((q_6687.get(1) - 1.0) - ((if ((q_6687.get(2) < 0.25) && (q_6687.get(1) < 58.0)) { 1 } else { 0 }) as f64));;
                self.f_pd2_648_3((q_6687.get(0) - (u_6686 as f64)), y_6688, 99, &hi_6683, (a_6685 * 0.7));
                self.f_pd2_648_3((q_6687.get(0) + (u_6686 as f64)), y_6688, 99, &hi_6683, (a_6685 * 0.7));
            }
            i_6684 = i_6684 - 1;
        }
    }

    fn f_pd2_648_4(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_5(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SNOW_1039(&self, k_6689: &R<S12>, S_6690: &R<S8>, am_6691: f64) {
        let mut P_6692: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6693: f64 = f64::NAN;
        let mut i_6694: i64 = 0;
        let mut r_6695: R<S27> = <R<S27>>::u();
        let mut x_6696: f64 = f64::NAN;
        let mut q_6697: bool = false;
        let mut T_6698: f64 = f64::NAN;
        P_6692 = S_6690.P_.get();
        dt_6693 = k_6689.dt_.get();
        T_6698 = S_6690.T_.get();
        i_6694 = 0;;
        'l1: while (i_6694 < 60) {
            'c1: {
                r_6695 = S_6690.fk2_.r().get(i_6694);;
                if ((!r_6695.on_.get() && (r_6695.y_.get() > 0.0)) && (am_6691 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6695.y_.get(); let t1 = (t0 + ((dt_6693 * (4.0 + (r_6695.d_.get() * 5.0))) * (1.0 + (P_6692.get(10) * 1.6)))); r_6695.y_.set(t1);  };
                {  let t2 = r_6695.x_.get(); let t3 = (t2 + (dt_6693 * ((k_6689.wf_.get() * 9.0) + (P_6692.get(10) * 4.0)))); r_6695.x_.set(t3);  };
                if (r_6695.y_.get() > self.f_floorAt_1013_0(r_6695.x_.get(), (r_6695.d_.get() * 2.0))) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6695.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6695.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6691); r_6695.on_.set(t6); };
                }
                if !r_6695.on_.get() {
                    break 'c1;
                }
                x_6696 = (r_6695.x_.get() + (m::sin(((T_6698 * 0.8) + r_6695.ph_.get())) * 2.2));;
                if (!self.f_wetp_1012(x_6696, r_6695.y_.get()) || !self.f_wetp_1012((x_6696 + 1.0), (r_6695.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6697 = (r_6695.d_.get() > 0.5);;
                self.f_pd2_648_4(x_6696, r_6695.y_.get(), (if q_6697 { 99.0 } else { 2.99 }), [255.0, 255.0, 255.0], 0.95);
                if q_6697 {
                    self.f_pd2_648_5((x_6696 + 1.0), r_6695.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_5(x_6696, (r_6695.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_5((x_6696 + 1.0), (r_6695.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6694 = i_6694 + 1;
        }
    }

    fn f_floorAt_1013_1(&self, x_6509: f64, d_6510: i64) -> f64 {
        let l_g_TOPY_5763 = self.g_TOPY_5763.sl();
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let mut x_2_9193: i64 = 0;
        let mut d_2_9194: i64 = 0;
        x_2_9193 = self.f_clamp_2_1(i64f(m::floor(x_6509)), 0, 127);;
        d_2_9194 = d_6510;;
        return (if (d_2_9194 < 1) { (if ((x_2_9193 > 100) && (x_2_9193 < 124)) { 44.0 } else { (if ((x_2_9193 < 38) || (x_2_9193 > 75)) { l_g_TOPY_5763.get(x_2_9193) } else { 38.0 }) }) } else { (if (x_2_9193 < 20) { ((50 + (i32i(x_2_9193) & i32i(7))) as f64) } else { (if (d_2_9194 < 2) { m::max(44.0, (l_g_WT_5778.get(x_2_9193) + 2.0)) } else { ((58 + (i32i(x_2_9193) & i32i(3))) as f64) }) }) });
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1044(&self, S_6736: &R<S8>, dt_6737: f64, dk_6738: f64, hi_6739: &Arr<f64>) {
        let mut i_6740: i64 = 0;
        let mut r_6741: R<S28> = <R<S28>>::u();
        let mut x_6742: f64 = f64::NAN;
        let mut y_6743: f64 = f64::NAN;
        let mut c1_6744: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6745: [f64; 3] = <[f64; 3]>::u();
        let mut am_6746: f64 = f64::NAN;
        let mut g_6747: f64 = f64::NAN;
        c1_6744 = [255.0, 255.0, 255.0];
        c2_6745 = (if (dk_6738 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6746 = S_6736.P_.r().get(9);
        i_6740 = 0;;
        'l1: while (i_6740 < 24) {
            'c1: {
                r_6741 = S_6736.hs_.r().get(i_6740);;
                if !r_6741.on_.get() {
                    {  let t0 = r_6741.w_.get(); let t1 = (t0 - dt_6737); r_6741.w_.set(t1);  };
                    if (r_6741.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.1, 0.9); r_6741.w_.set(t2); };
                        if (self.f_rU_134() < am_6746) {
                            r_6741.on_.set(true);;
                            r_6741.b_.set(0.0);;
                            {  let t3 = (if ((i_6740 % 3) != 0) { self.f_rR_135_0(2, 126) } else { self.f_rR_135_0(62, 108) }); r_6741.x_.set(t3); };
                            r_6741.y_.set(-4.0);;
                            r_6741.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6741.vx_.set(t4); };
                        }
                    }
                    break 'c1;
                }
                {  let t5 = r_6741.y_.get(); let t6 = (t5 + (r_6741.v_.get() * dt_6737)); r_6741.y_.set(t6);  };
                {  let t7 = r_6741.x_.get(); let t8 = (t7 + (r_6741.vx_.get() * dt_6737)); r_6741.x_.set(t8);  };
                if tr(r_6741.b_.get()) {
                    {  let t9 = r_6741.v_.get(); let t10 = (t9 + (150.0 * dt_6737)); r_6741.v_.set(t10);  };
                }
                if ((r_6741.x_.get() < 0.0) || (r_6741.x_.get() > 127.0)) {
                    r_6741.on_.set(false);;
                    break 'c1;
                }
                g_6747 = (self.f_floorAt_1013_1(r_6741.x_.get(), (if ((i_6740 % 2) != 0) { 1 } else { 0 })) - 1.0);;
                if ((r_6741.y_.get() >= g_6747) && (r_6741.v_.get() > 0.0)) {
                    if (((r_6741.b_.get() > 2.0) || (g_6747 > 55.0)) || ((r_6741.y_.get() > (g_6747 + 6.0)) && tr(r_6741.b_.get()))) {
                        r_6741.on_.set(false);;
                        break 'c1;
                    }
                    {  let t11 = r_6741.b_.get(); let n_ = t11 + 1.0; r_6741.b_.set(n_);  };
                    r_6741.v_.set(((if (r_6741.b_.get() == 1.0) { (-44) } else { (-26) }) as f64));;
                    {  let t12 = self.f_rR_135_0((-16), 16); r_6741.vx_.set(t12); };
                    r_6741.y_.set(g_6747);;
                }
                x_6742 = r_6741.x_.get();;
                y_6743 = r_6741.y_.get();;
                if (!self.f_wetp_1012(x_6742, y_6743) || !self.f_wetp_1012((x_6742 + 1.0), (y_6743 + 1.0))) {
                    break 'c1;
                }
                if (r_6741.v_.get() > 60.0) {
                    self.f_pd2_648_3(x_6742, (y_6743 - 2.0), 99, &hi_6739, 0.4);
                }
                self.f_pd2_648_6(x_6742, y_6743, 99, c1_6744, 1);
                self.f_pd2_648_6((x_6742 + 1.0), y_6743, 99, c1_6744, 1);
                self.f_pd2_648_6(x_6742, (y_6743 + 1.0), 99, c1_6744, 1);
                self.f_pd2_648_6((x_6742 + 1.0), (y_6743 + 1.0), 99, c2_6745, 1);
            }
            i_6740 = i_6740 + 1;
        }
    }

    fn f_pd2_648_7(&self, x_4446: i64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = x_4446;;
        y_2_8253 = i64f(m::floor(y_4447));;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1019(&self, S_6558: &R<S8>) {
        let l_g_TOPY_5763 = self.g_TOPY_5763.sl();
        let mut i_6559: i64 = 0;
        let mut r_6560: [f64; 3] = <[f64; 3]>::u();
        let mut x_6561: i64 = 0;
        let mut y_6562: f64 = f64::NAN;
        let mut u_6563: f64 = f64::NAN;
        let mut c1_6564: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6565: Arr<f64> = <Arr<f64>>::u();
        u_6563 = S_6558.G_.r().get(9);
        c1_6564 = self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0]));
        c2_6565 = self.f_C_1(&Arr::of(vec![176.0, 192.0, 234.0]));
        i_6559 = 0;;
        'l1: while (i_6559 < 120) {
            'c1: {
                r_6560 = S_6558.hp_.r().get(i_6559);;
                if (r_6560[2] > u_6563) {
                    break 'c1;
                }
                x_6561 = i64f(m::floor(r_6560[0]));;
                if ((i_6559 % 3) == 0) {
                    x_6561 = (x_6561 % 34);;
                    y_6562 = (i64f(m::round(((self.f_baseY_920_1(x_6561) + 1.0) + (r_6560[1] * ((m::min(62.0, self.f_edgeY_921_0(x_6561)) - self.f_baseY_920_1(x_6561)) - 2.0))))) as f64);;
                    if (self.g_GND_5807.r().geti(self.g_B_4029.r().getif(self.f_pI_615_2(x_6561, y_6562))) != 1) {
                        break 'c1;
                    }
                } else {
                    if ((i_6559 % 3) == 1) {
                        x_6561 = (34 + (x_6561 % 42));;
                        if (((S_6558.bo__.get() > 0.02) && (x_6561 > 47)) && (x_6561 < 67)) {
                            break 'c1;
                        }
                        y_6562 = 37.0;;
                    } else {
                        if ((x_6561 > 100) && (x_6561 < 124)) {
                            y_6562 = (S_6558.hy_.get() - 14.0);;
                        } else {
                            y_6562 = (l_g_TOPY_5763.get(x_6561) - 1.0);;
                            if ((x_6561 > 37) && (x_6561 < 76)) {
                                break 'c1;
                            }
                        }
                    }
                }
                self.f_pd2_648_7(x_6561, y_6562, 99, &c1_6564, 1);
                self.f_pd2_648_7((x_6561 + 1), y_6562, 99, &c2_6565, 1);
            }
            i_6559 = i_6559 + 1;
        }
    }

    fn f_edgeY_921_1(&self, x_5907: f64) -> f64 {
        return (38.0 + (if (x_5907 < 44.0) { ((44.0 - x_5907) * 0.8) } else { ((x_5907 - 44.0) * 0.175) }));
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8252: i64 = 0;
        let mut y_2_8253: i64 = 0;
        x_2_8252 = i64f(m::floor(x_4446));;
        y_2_8253 = y_4447;;
        if (((((x_2_8252 < 0) || (y_2_8253 < 0)) || (x_2_8252 >= 128)) || (y_2_8253 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8253 * 136) + x_2_8252) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8253 * 128) + x_2_8252) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_GUT_1014(&self, S_6511: &R<S8>, dt_6512: f64, a_6513: f64, hi_6514: &Arr<f64>) {
        let l_g_WT_5778 = self.g_WT_5778.sl();
        let mut s_6515: [f64; 3] = <[f64; 3]>::u();
        let mut n_6516: i64 = 0;
        let mut y_6517: f64 = f64::NAN;
        let mut x_6518: f64 = f64::NAN;
        let mut u_6519: f64 = f64::NAN;
        let mut T_6520: f64 = f64::NAN;
        let mut y1_6521: i64 = 0;
        let mut y0_6522: i64 = 0;
        let mut n_2_9195: i64 = 0;
        let mut s_3_9197: [f64; 2] = <[f64; 2]>::u();
        let mut y_3_9199: i64 = 0;
        let mut u_3_9201: f64 = f64::NAN;
        let mut x_3_9203: i64 = 0;
        T_6520 = S_6511.T_.get();
        n_6516 = 0;;
        'l1: while (n_6516 < 5) {
            s_6515 = self.g_SPT_5853.get(n_6516);;
            y_6517 = s_6515[1];;
            'l2: while (y_6517 < s_6515[2]) {
                'c2: {
                    u_6519 = (((((y_6517 - (T_6520 * 44.0)) + ((n_6516 * 7) as f64)) % 12.0) + 12.0) % 12.0);;
                    if (u_6519 > ((8.0 * a_6513) + 1.0)) {
                        break 'c2;
                    }
                    x_6518 = ((s_6515[0] + ((if (n_6516 == 2) { (-1) } else { 0 }) as f64)) - ((if (n_6516 == 2) { i64f(m::round(m::min(3.0, m::sqrt(((y_6517 - s_6515[1]) / 3.0))))) } else { 0 }) as f64));;
                    self.f_pd2_648_0(x_6518, y_6517, 3.3, &hi_6514, 0.88);
                    if ((u_6519 < 4.0) && (n_6516 == 2)) {
                        self.f_pd2_648_0((x_6518 - 1.0), y_6517, 3.3, &hi_6514, 0.6);
                    }
                }
                y_6517 = y_6517 + 1.0;
            }
            if (self.f_rU_134() < ((dt_6512 * 8.0) * a_6513)) {
                let _ = S_6511.sp2_.get().push({ let t0: f64 = (s_6515[0] - ((if (n_6516 == 2) { 4 } else { 0 }) as f64)); let t1: f64 = (s_6515[2] - 1.0); let t2: f64 = self.f_rR_135_0((-12), 12); let t3: f64 = self.f_rR_135_0((-22), (-8)); let t4: f64 = 1e-7; R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
            }
            n_6516 = n_6516 + 1;
        }
        n_2_9195 = 0;;
        'l3: while (n_2_9195 < 6) {
            s_3_9197 = self.g_QSP_5854.get(n_2_9195);;
            y0_6522 = i64f(m::round(self.f_edgeY_921_1(s_3_9197[0])));;
            y1_6521 = (i64f(m::round(l_g_WT_5778.getf(self.f_clamp_2_0((s_3_9197[0] + (2.0 * s_3_9197[1])), 0, 127)))) + 2);;
            y_3_9199 = y0_6522;;
            'l4: while (y_3_9199 < y1_6521) {
                x_3_9203 = 0;;
                'l5: while (x_3_9203 < 3) {
                    u_3_9201 = (((((((y_3_9199 as f64) - (T_6520 * 30.0)) + ((x_3_9203 * 3) as f64)) + ((n_2_9195 * 5) as f64)) % 9.0) + 9.0) % 9.0);;
                    if (u_3_9201 < (7.0 * a_6513)) {
                        self.f_pd2_648_8(((s_3_9197[0] + (x_3_9203 as f64)) + ((if (s_3_9197[1] > 0.0) { i64f(m::round((((y_3_9199 - y0_6522) as f64) * 0.6))) } else { 0 }) as f64)), y_3_9199, 3.3, self.g_WHT_5814, (0.8 - (0.12 * (x_3_9203 as f64))));
                    }
                    x_3_9203 = x_3_9203 + 1;
                }
                y_3_9199 = y_3_9199 + 1;
            }
            if (self.f_rU_134() < ((dt_6512 * 9.0) * a_6513)) {
                let _ = S_6511.sp2_.get().push({ let t5: f64 = ((s_3_9197[0] + 1.0) + (2.0 * s_3_9197[1])); let t6: f64 = (y1_6521 as f64); let t7: f64 = self.f_rR_135_0((-10), 10); let t8: f64 = self.f_rR_135_0((-16), (-5)); let t9: f64 = 1e-7; R::new(S24 { x_: Cell::new(t5), y_: Cell::new(t6), vx_: Cell::new(t7), vy_: Cell::new(t8), t_: Cell::new(t9), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
            }
            n_2_9195 = n_2_9195 + 1;
        }
    }

    fn f_PLUME_1000(&self, x0_6365: f64, y_6366: f64, L_6367: &Arr<f64>, e_6368: f64, a_6369: f64, lean_6370: f64) {
        let mut i_6371: i64 = 0;
        let mut j_6372: i64 = 0;
        let mut h_6373: f64 = f64::NAN;
        if (e_6368 < 0.03) {
            return;
        }
        i_6371 = 0;;
        'l1: while (i_6371 < L_6367.len()) {
            h_6373 = (L_6367.get(i_6371) * e_6368);;
            j_6372 = 0;;
            'l2: while ((j_6372 as f64) < h_6373) {
                self.f_pd2_648_5((((x0_6365 + (i_6371 as f64)) + ((((i_6371 as f64) - ((L_6367.len() as f64) / 2.0)) * (j_6372 as f64)) * 0.07)) + (lean_6370 * (j_6372 as f64))), (y_6366 - (j_6372 as f64)), 99, self.g_WHT_5814, ((a_6369 * (if ((j_6372 as f64) > (h_6373 - 2.0)) { 0.55 } else { 0.92 })) * (if (self.f_hsh_84_0(((((i_6371 as f64) * 3.1) + ((j_6372 as f64) * 1.7)) + (i64f(m::floor((e_6368 * 6.0))) as f64))) > 0.2) { 1.0 } else { 0.4 })));
                j_6372 = j_6372 + 1;
            }
            i_6371 = i_6371 + 1;
        }
    }

    fn f_F_STORM_1016(&self, S_6531: &R<S8>, a_6532: f64) {
        let mut L_6533: Arr<R<S51>> = <Arr<R<S51>>>::u();
        let mut i_6534: i64 = 0;
        let mut p_6535: R<S51> = <R<S51>>::u();
        let mut u_6536: f64 = f64::NAN;
        let mut e_6537: f64 = f64::NAN;
        L_6533 = Arr::<R<S51>>::of(vec![R::new(S51 { _0_: Cell::new(24.0), _1_: Cell::new(56.0), _2_: Cell::new(0.0), _3_: Cell::new(5.1), _4_: Cell::new(0.25), _5_: JC::new(Arr::<f64>::of(vec![2.0, 5.0, 4.0, 9.0, 13.0, 8.0, 15.0, 10.0, 6.0])) }), R::new(S51 { _0_: Cell::new(67.0), _1_: Cell::new(46.0), _2_: Cell::new(2.4), _3_: Cell::new(6.7), _4_: Cell::new(0.05), _5_: JC::new(Arr::<f64>::of(vec![3.0, 7.0, 5.0, 10.0, 8.0, 4.0, 2.0])) }), R::new(S51 { _0_: Cell::new(94.0), _1_: Cell::new(57.0), _2_: Cell::new(3.7), _3_: Cell::new(5.9), _4_: Cell::new((-0.2)), _5_: JC::new(Arr::<f64>::of(vec![2.0, 6.0, 11.0, 8.0, 13.0, 7.0, 4.0])) })]);
        i_6534 = 0;;
        'l1: while (i_6534 < 3) {
            p_6535 = L_6533.get(i_6534);;
            u_6536 = ((S_6531.T_.get() + p_6535._2_.get()) % p_6535._3_.get());;
            e_6537 = (self.f_smooth01_150(u_6536, 0.0, 0.45) * (1.0 - self.f_smooth01_150(u_6536, 0.7, 1.7)));;
            self.f_PLUME_1000(p_6535._0_.get(), p_6535._1_.get(), &p_6535._5_.get(), (e_6537 * a_6532), 0.9, p_6535._4_.get());
            i_6534 = i_6534 + 1;
        }
    }

    fn f_F_PETAL_1017(&self, S_6538: &R<S8>, dt_6539: f64) {
        let mut a_6540: f64 = f64::NAN;
        let mut i_6541: i64 = 0;
        let mut q_6542: R<S29> = <R<S29>>::u();
        let mut y_6543: f64 = f64::NAN;
        let mut r_6544: bool = false;
        let mut a_2_9214: bool = false;
        a_6540 = m::max(S_6538.P_.r().get(5), (0.7 * S_6538.P_.r().get(4)));
        if ((((a_6540 > 0.1) && (S_6538.fr_.get() > 0.8)) && (self.f_rU_134() < ((dt_6539 * (1.4 + (3.4 * self.f_GU_957(&S_6538, 20)))) * a_6540))) && (S_6538.lf2_.r().len() < 14)) {
            r_6544 = (self.f_rU_134() < 0.6);;
            let _ = S_6538.lf2_.get().push({ let t0: f64 = (if r_6544 { self.f_rR_135_0(23, 28) } else { self.f_rR_135_0(0, 4) }); let t1: f64 = ((if r_6544 { 47 } else { 44 }) as f64); let t2: f64 = 1e-7; let t3: f64 = self.f_rR_135_1(0.85, 1.35); let t4: f64 = (i64f(m::floor((self.f_rU_134() * 3.0))) as f64); R::new(S29 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), s_: Cell::new(t3), c_: Cell::new(t4) }) });
        }
        i_6541 = (S_6538.lf2_.r().len() - 1);;
        'l1: while (i_6541 >= 0) {
            'c1: {
                q_6542 = S_6538.lf2_.r().get(i_6541);;
                {  let t5 = q_6542.t_.get(); let t6 = (t5 + dt_6539); q_6542.t_.set(t6);  };
                {  let t7 = q_6542.x_.get(); let t8 = (t7 + (((dt_6539 * 26.0) * q_6542.s_.get()) * (0.75 + (0.35 * m::sin((q_6542.t_.get() * 1.3)))))); q_6542.x_.set(t8);  };
                y_6543 = ((q_6542.y_.get() - (12.0 * self.f_smooth01_150(q_6542.t_.get(), 0.0, 1.6))) + (5.0 * m::sin(((q_6542.t_.get() * 1.5) * q_6542.s_.get()))));;
                if (q_6542.x_.get() > 130.0) {
                    let _ = S_6538.lf2_.r().splice((i_6541 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_2_9214 = (m::sin((q_6542.t_.get() * 4.0)) > 0.0);;
                self.f_pd2_648_6(q_6542.x_.get(), y_6543, 99, (Arr::<[f64; 3]>::of(vec![[248.0, 72.0, 92.0], [255.0, 208.0, 64.0], [255.0, 140.0, 180.0]])).getf(q_6542.c_.get()), 1);
                self.f_pd2_648_6((q_6542.x_.get() + 1.0), (y_6543 - ((if a_2_9214 { 1 } else { 0 }) as f64)), 99, (Arr::<[f64; 3]>::of(vec![[196.0, 52.0, 80.0], [240.0, 168.0, 48.0], [224.0, 104.0, 152.0]])).getf(q_6542.c_.get()), 1);
            }
            i_6541 = i_6541 - 1;
        }
    }

    fn f_F_ICE_1015(&self, S_6523: &R<S8>, a_6524: f64, hi_6525: &Arr<f64>) {
        let mut i_6526: i64 = 0;
        let mut j_6527: i64 = 0;
        let mut q_6528: i64 = 0;
        let mut u_6529: f64 = f64::NAN;
        let mut p_6530: [f64; 2] = <[f64; 2]>::u();
        let mut u_3_9209: f64 = f64::NAN;
        i_6526 = 0;;
        'l1: while (i_6526 < self.g_ICX_5856.len()) {
            'c1: {
                p_6530 = self.g_ICX_5856.get(i_6526);;
                if (((S_6523.bo__.get() > 0.01) && (p_6530[0] > 50.0)) && (p_6530[0] < 72.0)) {
                    break 'c1;
                }
                q_6528 = i64f(m::round((a_6524 * (1.4 + (2.4 * self.f_hsh_84_0(((i_6526 as f64) * 3.3)))))));;
                u_6529 = (if ((i_6526 > 4) && (i_6526 < 10)) { (S_6523.hy_.get() - 57.0) } else { 0.0 });;
                j_6527 = 0;;
                'l2: while (j_6527 < q_6528) {
                    self.f_pd2_648_5(p_6530[0], ((p_6530[1] + (j_6527 as f64)) + u_6529), 99, (if (j_6527 < (q_6528 - 1)) { [244.0, 250.0, 255.0] } else { [200.0, 224.0, 255.0] }), 0.9);
                    j_6527 = j_6527 + 1;
                }
                if (S_6523.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_3_9209 = (((S_6523.T_.get() * 0.7) + ((i_6526 as f64) * 0.37)) % 1.0);;
                if (u_3_9209 < 0.5) {
                    self.f_pd2_648_3(p_6530[0], ((p_6530[1] + (q_6528 as f64)) + ((u_3_9209 * u_3_9209) * 40.0)), 99, &hi_6525, 0.8);
                }
            }
            i_6526 = i_6526 + 1;
        }
    }

    fn f_FALL_1018(&self, k_6545: &R<S12>, S_6546: &R<S8>, M_6547: &R<S25>, dk_6548: f64, hi_6549: &Arr<f64>) {
        let mut P_6550: Arr<f64> = <Arr<f64>>::u();
        let mut G_6551: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6552: f64 = f64::NAN;
        let mut am_6553: f64 = f64::NAN;
        let mut sl_6554: f64 = f64::NAN;
        let mut shc_6555: Arr<f64> = <Arr<f64>>::u();
        let mut len_6556: f64 = f64::NAN;
        let mut u_6557: f64 = f64::NAN;
        let mut am_2_9218: f64 = f64::NAN;
        P_6550 = S_6546.P_.get();
        G_6551 = S_6546.G_.get();
        dt_6552 = k_6545.dt_.get();
        sl_6554 = (((P_6550.get(4) * 0.8) + (P_6550.get(10) * 0.25)) + 0.06);
        shc_6555 = self.f_C_1(&(if (dk_6548 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6556 = ((3.05 + (3.9 * P_6550.get(8))) + P_6550.get(4));
        self.f_F_SPL_1040(&S_6546, dt_6552, &hi_6549);
        if false {
            return;
        }
        am_6553 = ((((P_6550.get(2) * 0.5) + P_6550.get(8)) + (P_6550.get(4) * 0.85)) + (P_6550.get(10) * 0.24));;
        S_6546.rnf_.set((if (am_6553 >= 0.01) { 3.0 } else { m::max(0.0, (S_6546.rnf_.get() - dt_6552)) }));;
        if (S_6546.rnf_.get() > 0.0) {
            self.f_F_RAIN_1043(&k_6545, &S_6546, sl_6554, am_6553, len_6556, &hi_6549, &shc_6555);
        }
        self.f_F_RING_1038(&S_6546, dt_6552, &hi_6549);
        am_2_9218 = (P_6550.get(3) + (P_6550.get(10) * 0.3));;
        S_6546.snf_.set((if (am_2_9218 >= 0.01) { 18.0 } else { m::max(0.0, (S_6546.snf_.get() - dt_6552)) }));;
        if (S_6546.snf_.get() > 0.0) {
            self.f_F_SNOW_1039(&k_6545, &S_6546, am_2_9218);
        }
        S_6546.hlf_.set((if (P_6550.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6546.hlf_.get() - dt_6552)) }));;
        if (S_6546.hlf_.get() > 0.0) {
            self.f_HAIL_1044(&S_6546, dt_6552, dk_6548, &hi_6549);
        }
        if (G_6551.get(9) > 0.01) {
            self.f_H_LIE_1019(&S_6546);
        }
        if ((P_6550.get(8) + P_6550.get(2)) > 0.05) {
            self.f_F_GUT_1014(&S_6546, dt_6552, m::min(1.0, (P_6550.get(8) + (0.3 * P_6550.get(2)))), &hi_6549);
        }
        if (P_6550.get(4) > 0.1) {
            self.f_F_STORM_1016(&S_6546, P_6550.get(4));
        }
        self.f_F_PETAL_1017(&S_6546, dt_6552);
        u_6557 = m::max(G_6551.get(10), (0.8 * G_6551.get(3)));;
        if (u_6557 > 0.1) {
            self.f_F_ICE_1015(&S_6546, u_6557, &hi_6549);
        }
    }

    fn f_POST_1008(&self, k_6478: &R<S12>, S_6479: &R<S8>, M_6480: &R<S25>) {
        let mut Q_6481: Arr<f64> = <Arr<f64>>::u();
        let mut P_6482: Arr<f64> = <Arr<f64>>::u();
        let mut G_6483: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6484: [f64; 3] = <[f64; 3]>::u();
        let mut T_6485: f64 = f64::NAN;
        let mut dt_6486: f64 = f64::NAN;
        let mut a_6487: f64 = f64::NAN;
        let mut u_6488: f64 = f64::NAN;
        let mut c_6489: Arr<f64> = <Arr<f64>>::u();
        let mut q_6490: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6491: f64 = f64::NAN;
        let mut wn_6492: f64 = f64::NAN;
        let mut w1_6493: f64 = f64::NAN;
        let mut off_6494: bool = false;
        let mut dc_6495: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6496: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6497: Arr<f64> = <Arr<f64>>::u();
        let mut x_6498: f64 = f64::NAN;
        let mut hi_6499: Arr<f64> = <Arr<f64>>::u();
        let mut fc_6500: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9182: f64 = f64::NAN;
        let mut a_3_9183: f64 = f64::NAN;
        let mut a_4_9184: f64 = f64::NAN;
        let mut c_2_9185: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9186: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9187: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9188: f64 = f64::NAN;
        let mut u_3_9189: f64 = f64::NAN;
        Q_6481 = S_6479.W_.get();
        P_6482 = S_6479.P_.get();
        G_6483 = S_6479.G_.get();
        w3_6484 = k_6478.w3_.get();
        T_6485 = S_6479.T_.get();
        dt_6486 = k_6478.dt_.get();
        dk_6491 = (1.0 - w3_6484[0]);
        wn_6492 = w3_6484[2];
        w1_6493 = w3_6484[1];
        off_6494 = false;
        hi_6499 = self.f_C_1(&(if (dk_6491 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        fc_6500 = <Arr<f64>>::u();
        self.g_EDGE_4114.set(self.g_EDGE__5801.get());;
        if !self.g_SKYM_5804.get().some() {
            self.f_TABLES_976(&M_6480);
        }
        dc_6495 = self.f_MIX3_1024(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6501: f64 = a0_; let mut h_6502: f64 = a1_;         return (if (h_6502 == 1.0) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6501))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3) } else { (if (h_6502 == 2.0) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6501))).at(2).d[1].get(), &Arr::of(vec![255.0, 251.0, 232.0]), (if (i_6501 == 7.0) { 0.3 } else { 0.8 })) } else { w_.f_C_1(&Arr::of(vec![255.0, 253.0, 238.0])) }) });
 } }); FnV::of(r_) }, &S_6479, w3_6484);;
        hc_6496 = self.f_SCOL_1025(Sym(105), &S_6479, w3_6484);;
        sky_6497 = self.f_SCOL_1025(Sym(117), &S_6479, w3_6484);;
        a_6487 = ((((Q_6481.get(0) + (Q_6481.get(6) * 0.75)) + (Q_6481.get(5) * 0.8)) + (Q_6481.get(11) * 0.4)) * self.f_smooth01_150(wn_6492, 0.5, 1.0));;
        if (a_6487 > 0.03) {
            self.f_STARS_1041(&S_6479, a_6487);
        }
        if (w1_6493 > 0.02) {
            self.f_L_LOW_1033_0(&hc_6496, (w1_6493 * (0.4 + (0.3 * S_6479.dsc_.r().get(4)))), 57, 36, 58, 24);
        }
        if (wn_6492 > 0.02) {
            self.f_L_LOW_1033_0(&hc_6496, (wn_6492 * ((0.42 * (1.0 - S_6479.dsc_.r().get(4))) + 0.2)), 56, 38, 60, 18);
        }
        self.g_S_DAY_5862.set(w3_6484[0]);;
        self.f_FRONT_989(&S_6479, w3_6484, T_6485);
        if (((S_6479.dsc_.r().get(1) < 50.0) && (S_6479.dsc_.r().get(1) > -8.0)) && !tr(S_6479.sfr_.r().on_.get())) {
            self.f_L_DISC_1034(S_6479.dsc_.r().get(0), S_6479.dsc_.r().get(1), (4.3 + (1.2 * w1_6493)), &dc_6495, &hc_6496, S_6479.dsc_.r().get(2));
        }
        if ((S_6479.dsc_.r().get(3) < 50.0) && (S_6479.dsc_.r().get(3) > -8.0)) {
            self.f_L_DISC_1034(S_6479.mx__.get(), S_6479.dsc_.r().get(3), 4.2, &dc_6495, &hc_6496, S_6479.dsc_.r().get(2));
        }
        c_6489 = self.f_MIX3_1024(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6503: f64 = a0_; let mut h_6504: f64 = a1_;         return (if (h_6504 == 0.0) { Arr::<f64>::of(vec![250.0, 252.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6503))).atf(h_6504).d[0].get(), (if (h_6504 == 1.0) { 0.36 } else { 0.42 })) });
 } }); FnV::of(r_) }, &S_6479, w3_6484);;
        q_6490 = Arr::<f64>::of(vec![(c_6489.get(0) * 0.86), (c_6489.get(1) * 0.9), (c_6489.get(2) * 0.98)]);;
        S_6479.icc_.set([(c_6489.get(0) * (if (G_6483.get(10) > G_6483.get(3)) { 0.92 } else { 0.9 })), (c_6489.get(1) * 0.94), (c_6489.get(2) * 0.98)]);;
        u_6488 = self.f_smooth01_150(S_6479.sno_.get(), 0.1, 0.95);;
        if (u_6488 > 0.01) {
            self.f_L_SNOWG_985(&c_6489, &q_6490, u_6488);
            self.f_L_CAP_984(&c_6489, u_6488);
        }
        self.f_GABLES_998(&S_6479, dt_6486, &c_6489, &q_6490, &hi_6499);
        a_2_9182 = ((Q_6481.get(7) * 0.76) * (0.84 + (0.16 * m::sin(((T_6485 * 0.26) + 1.0)))));;
        c_2_9185 = self.f_PCOL_1027(Sym(148), &S_6479, w3_6484);;
        self.f_SAILS_987(&S_6479, &self.f_mix_4(&self.f_PCOL_1027(Sym(237), &S_6479, w3_6484), &c_2_9185, a_2_9182), &self.f_mix_4(&self.f_PCOL_1027(Sym(238), &S_6479, w3_6484), &c_2_9185, a_2_9182), &self.f_mix_4(&self.f_PCOL_1027(Sym(200), &S_6479, w3_6484), &c_2_9185, a_2_9182));
        if (Q_6481.get(6) > 0.02) {
            self.f_L_SHADE_1032(&S_6479, (Q_6481.get(6) * (((0.34 * w3_6484[0]) + (0.16 * w1_6493)) + (0.22 * wn_6492))));
        }
        if (P_6482.get(1) > 0.02) {
            self.f_L_SWEEP_1042(&S_6479, &hc_6496, (P_6482.get(1) * (((0.34 * w3_6484[0]) + (0.26 * w1_6493)) + (0.2 * wn_6492))));
        }
        a_3_9183 = (((((Q_6481.get(0) + Q_6481.get(5)) + (Q_6481.get(6) * 0.9)) + (Q_6481.get(3) * 0.4)) + (Q_6481.get(9) * 0.4)) + (Q_6481.get(1) * 0.2));;
        u_2_9188 = ((a_3_9183 * (((w1_6493 * 0.55) + (wn_6492 * 0.32)) + (w3_6484[0] * 0.1))) + (Q_6481.get(11) * (0.2 + (0.26 * w1_6493))));;
        if (u_2_9188 > 0.02) {
            self.f_L_RIM_986(&dc_6495, m::min(0.8, u_2_9188));
        }
        if !off_6494 {
            self.f_FLASH_991(&S_6479, &M_6480, dt_6486, &Q_6481, w1_6493);
        }
        self.f_RAINBOW_1037(&S_6479, w3_6484, dt_6486);
        a_4_9184 = (((((Q_6481.get(0) + Q_6481.get(5)) + (Q_6481.get(6) * 0.7)) + (Q_6481.get(9) * 0.5)) * (1.0 - wn_6492)) * (1.0 - (0.6 * w1_6493)));;
        if (a_4_9184 > 0.05) {
            self.f_GLINT_997(&S_6479, &M_6480, a_4_9184);
        }
        c_3_9186 = self.f_MIX3_1024(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6505: f64 = a0_; let mut h_6506: f64 = a1_;         return (if tr(h_6506) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).atf(h_6506).d[1].get(), &(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).atf(h_6506).d[2].get(), 0.4) } else { (if ((((((i_6505 == 0.0) || (i_6505 == 1.0)) || (i_6505 == 3.0)) || (i_6505 == 5.0)) || (i_6505 == 7.0)) || (i_6505 == 11.0)) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).at(0).d[2].get(), &(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).at(0).d[3].get(), 0.1) } else { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).at(0).d[1].get(), &(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6505))).at(0).d[2].get(), 0.35) }) });
 } }); FnV::of(r_) }, &S_6479, w3_6484);;
        self.f_SMOKE_1001(&S_6479, 18.5, 20.0, 13, &c_3_9186, (0.75 * (((1.0 - (0.7 * P_6482.get(11))) - (0.35 * P_6482.get(5))) - (0.75 * P_6482.get(4)))), 0, 1.94);
        self.f_SMOKE_1001(&S_6479, 119.5, (S_6479.hy_.get() - 19.0), 15, &self.f_mix_4(&c_3_9186, &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * w3_6484[0])), (0.42 * (1.0 - P_6482.get(4))), 2, 3.4);
        if (Q_6481.get(7) > 0.02) {
            fc_6500 = self.f_PCOL_1027(Sym(148), &S_6479, w3_6484);;
            self.f_L_FOG_988(&fc_6500, Q_6481.get(7), T_6485, &S_6479, &M_6480);
            x_6498 = (if (S_6479.dsc_.r().get(1) < 50.0) { S_6479.dsc_.r().get(1) } else { S_6479.dsc_.r().get(3) });;
            self.f_L_PATCH_1035((if (w1_6493 > 0.5) { 57 } else { 62 }), x_6498, &dc_6495, (Q_6481.get(7) * (((w3_6484[0] * 0.75) + (w1_6493 * 0.55)) + (wn_6492 * 0.3))));
        }
        self.f_LAMPS_996(&k_6478, &S_6479, &M_6480, dk_6491);
        u_3_9189 = (((((G_6483.get(2) * 0.7) + G_6483.get(8)) + (0.5 * G_6483.get(10))) + (0.3 * G_6483.get(9))) + (0.7 * G_6483.get(4)));;
        if (u_3_9189 > 0.05) {
            self.f_PUDDLES_1007(&S_6479, &sky_6497, u_3_9189, T_6485, G_6483.get(10));
        }
        c_4_9187 = Arr::<f64>::of(vec![m::min(255.0, ((sky_6497.get(0) * 0.7) + 76.0)), m::min(255.0, ((sky_6497.get(1) * 0.7) + 76.0)), m::min(255.0, ((sky_6497.get(2) * 0.7) + 76.0))]);;
        self.f_CANAL_1003(&S_6479, &M_6480, &self.f_PCOL_1027(Sym(154), &S_6479, w3_6484), &c_4_9187, &self.f_SCOL_1025(Sym(109), &S_6479, w3_6484), T_6485, &{ let t0 = fc_6500.clone(); if t0.some() { t0 } else { c_4_9187.clone() } });
        self.f_WATX_1005(&S_6479, T_6485, &dc_6495, &c_4_9187, w1_6493, wn_6492);
        self.f_FALL_1018(&k_6478, &S_6479, &M_6480, dk_6491, &hi_6499);
    }

    fn f_anon_954(&self, k_6066: &R<S12>, S_6067: &R<S8>, M_6068: &R<S25>) {
        self.f_POST_1008(&k_6066, &S_6067, &M_6068);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6792: i64 = 0;
        let mut y_2_6793: i64 = 0;
        let mut c_2_6794: Arr<f64> = <Arr<f64>>::u();
        x_2_6792 = x_367;;
        y_2_6793 = y_368;;
        if (((((x_2_6792 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6792 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6793 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6793 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6794 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6793 * 128) + x_2_6792) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6794.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6794.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6794.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6794.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6794.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6794.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        x_2_8141 = i64f(m::floor(x_4203));;
        y_2_8142 = i64f(m::floor(y_4204));;
        if (((((x_2_8141 >= 0) && (y_2_8142 >= 0)) && (x_2_8141 < 128)) && (y_2_8142 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_8141, y_2_8142)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_8141, y_2_8142, &col_4206, a_4207);
        }
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S25>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8247: R<S20> = <R<S20>>::u();
        let mut r_2_8249: i64 = 0;
        L_4440 = def_4439.spl_.get();
        if (!L_4440.clone().some() || (S_4437.wr_.get() < 0.03)) {
            S_4437.sp_.r().set_len(0.0);
            return;
        }
        S_4437.sa2_.set(({ let t0 = S_4437.sa2_.get(); if tr(t0) { t0 } else { 0.0 } } + ((k_4436.dt_.get() * (15.0 + (9.0 * S_4437.st_.get()))) * S_4437.wr_.get())));;
        'l1: while (S_4437.sa2_.get() > 1.0) {
            {  let t1 = S_4437.sa2_.get(); let n_ = t1 - 1.0; S_4437.sa2_.set(n_);  };
            q_4442 = L_4440.clone().get(i64f(m::floor(((self.f_rU_134() * (L_4440.len() as f64)) * 0.999))));;
            let _ = S_4437.sp_.get().push({ let t2: f64 = self.f_rR_135_1(q_4442.get(0), q_4442.get(1)); let t3: f64 = self.f_rR_135_1(q_4442.get(2), q_4442.get(3)); let t4: f64 = q_4442.get(4); let t5: f64 = 0.0; R::new(S20 { x_: Cell::new(t2), y_: Cell::new(t3), w_: Cell::new(t4), a_: Cell::new(t5) }) });
        }
        i_4441 = (S_4437.sp_.r().len() - 1);;
        'l2: while (i_4441 >= 0) {
            'c2: {
                q_3_8247 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8247.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8247.a_.set(t7);  };
                if (q_3_8247.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8247.a_.get() / 0.85));;
                if tr(q_3_8247.w_.get()) {
                    r_4444 = (1.0 + (q_3_8247.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8247.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8247.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[121].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8249 = i64f(m::round((q_3_8247.a_.get() * 4.0)));;
                    self.f_pd2_648_5(((q_3_8247.x_.get() - 1.0) - (r_2_8249 as f64)), ((q_3_8247.y_.get() - 2.0) + ((if (r_2_8249 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_5(((q_3_8247.x_.get() + 1.0) + (r_2_8249 as f64)), ((q_3_8247.y_.get() - 2.0) + ((if (r_2_8249 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_5(q_3_8247.x_.get(), (q_3_8247.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
                }
            }
            i_4441 = i_4441 - 1;
        }
    }

    fn f_rainStrips_645(&self, k_4405: &R<S12>, S_4406: &R<S8>, wn_4407: f64, mx_4408: f64) {
        let mut st_4409: f64 = f64::NAN;
        let mut sl_4410: f64 = f64::NAN;
        let mut dx_4411: f64 = f64::NAN;
        let mut i_4412: i64 = 0;
        let mut j_4413: i64 = 0;
        let mut l_4414: i64 = 0;
        let mut x_4415: f64 = f64::NAN;
        let mut y_4416: f64 = f64::NAN;
        let mut u_4417: f64 = f64::NAN;
        let mut L_4418: i64 = 0;
        let mut near_4419: bool = false;
        let mut P_4420: i64 = 0;
        let mut sp_4421: f64 = f64::NAN;
        let mut dl_4422: f64 = f64::NAN;
        let mut a_4423: f64 = f64::NAN;
        let mut hi_4424: Arr<f64> = <Arr<f64>>::u();
        let mut sh_4425: Arr<f64> = <Arr<f64>>::u();
        let mut q_4426: i64 = 0;
        let mut hi_2_8233: Arr<f64> = <Arr<f64>>::u();
        if (S_4406.wr_.get() < 0.03) {
            return;
        }
        st_4409 = S_4406.st_.get();
        sl_4410 = (0.12 + (k_4405.wf_.get() * 0.62));
        dx_4411 = 7.2;
        {  let t0 = S_4406.rf_.get(); let t1 = (t0 + (k_4405.dt_.get() * (46.0 + (20.0 * st_4409)))); S_4406.rf_.set(t1);  };
        l_4414 = 0;;
        'l1: while (l_4414 < 2) {
            near_4419 = (l_4414 == 1);;
            L_4418 = (if near_4419 { 5 } else { 4 });;
            P_4420 = (if near_4419 { 23 } else { 17 });
            sp_4421 = (if near_4419 { 1.0 } else { 0.72 });
            dl_4422 = (if near_4419 { 99.0 } else { (mx_4408 * 0.62) });
            a_4423 = (S_4406.wr_.get() * (if near_4419 { 0.8 } else { 0.5 }));
            hi_4424 = (if (wn_4407 > 0.5) { (if near_4419 { Arr::of(vec![207.0, 224.0, 255.0]) } else { Arr::of(vec![142.0, 166.0, 220.0]) }) } else { (if near_4419 { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![234.0, 242.0, 255.0]) }) });
            sh_4425 = self.f_C_1(&(if (wn_4407 > 0.5) { Arr::of(vec![20.0, 28.0, 68.0]) } else { Arr::of(vec![60.0, 86.0, 136.0]) }));
            hi_2_8233 = self.f_C_1(&hi_4424);;
            i_4412 = (-8);;
            'l2: while (i_4412 < 26) {
                j_4413 = 0;;
                'l3: while (j_4413 < 5) {
                    'c3: {
                        u_4417 = (((((S_4406.rf_.get() * sp_4421) + ((j_4413 * P_4420) as f64)) + ((self.f_hsh_84_0((((i_4412 as f64) * 3.7) + ((l_4414 * 9) as f64))) * (P_4420 as f64)) * 0.4)) + ((i_4412 as f64) * 6.1)) % ((P_4420 * 5) as f64));;
                        y_4416 = (u_4417 - 8.0);;
                        if (y_4416 > 66.0) {
                            break 'c3;
                        }
                        x_4415 = ((((i_4412 as f64) * dx_4411) + ((l_4414 * 3) as f64)) + (y_4416 * sl_4410));;
                        if ((y_4416 < 9.0) && near_4419) {
                            break 'c3;
                        }
                        q_4426 = 0;
                        'l4: while (q_4426 < L_4418) {
                            self.f_pd2_648_0(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648_0((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8233, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
                            q_4426 = q_4426 + 1;
                        }
                    }
                    j_4413 = j_4413 + 1;
                }
                i_4412 = i_4412 + 1;
            }
            l_4414 = l_4414 + 1;
        }
    }

    fn f_flakes_646(&self, k_4427: &R<S12>, S_4428: &R<S8>, mx_4429: f64) {
        let mut n_4430: i64 = 0;
        let mut i_4431: i64 = 0;
        let mut q_4432: R<S21> = <R<S21>>::u();
        let mut x_4433: f64 = f64::NAN;
        let mut dl_4434: f64 = f64::NAN;
        let mut a_4435: f64 = f64::NAN;
        if (S_4428.sn_.get() < 0.03) {
            return;
        }
        n_4430 = 74;
        'l1: while (S_4428.fk_.r().len() < n_4430) {
            let _ = S_4428.fk_.get().push({ let t0: f64 = self.f_rR_135_0((-10), 138); let t1: f64 = self.f_rR_135_0((-6), 66); let t2: f64 = self.f_rU_134(); let t3: f64 = self.f_rR_135_0(0, 6); R::new(S21 { x_: Cell::new(t0), y_: Cell::new(t1), d_: Cell::new(t2), ph_: Cell::new(t3) }) });
        }
        i_4431 = 0;;
        'l2: while (i_4431 < n_4430) {
            q_4432 = S_4428.fk_.r().get(i_4431);;
            {  let t4 = q_4432.y_.get(); let t5 = (t4 + ((5.0 + (q_4432.d_.get() * 6.0)) * k_4427.dt_.get())); q_4432.y_.set(t5);  };
            {  let t6 = q_4432.x_.get(); let t7 = (t6 + ((k_4427.wf_.get() * 14.0) * k_4427.dt_.get())); q_4432.x_.set(t7);  };
            if (q_4432.y_.get() > 66.0) {
                q_4432.y_.set(-3.0);;
                {  let t8 = self.f_rR_135_0((-14), 134); q_4432.x_.set(t8); };
            }
            if (q_4432.x_.get() > 134.0) {
                {  let t9 = q_4432.x_.get(); let t10 = (t9 - 146.0); q_4432.x_.set(t10);  };
            }
            x_4433 = (q_4432.x_.get() + (m::sin(((S_4428.T_.get() * 0.9) + q_4432.ph_.get())) * 2.4));
            dl_4434 = (if (q_4432.d_.get() > 0.45) { 99.0 } else { (mx_4429 * 0.6) });
            a_4435 = S_4428.sn_.get();
            self.f_pd2_648_4(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_4((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_4(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_4((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_938(&self, c_5992: &R<S9>, o_5993: &R<S0>) {
        let l_g_PQ9_5985 = self.g_PQ9_5985.sl();
        let l_g_PK9_5984 = self.g_PK9_5984.sl();
        let l_g_LUT_5975 = self.g_LUT_5975.sl();
        let l_g_RIM_5976 = self.g_RIM_5976.sl();
        let l_g_SNO_5977 = self.g_SNO_5977.sl();
        let l_g_NC_5980 = self.g_NC_5980.sl();
        let l_g_GM_5982 = self.g_GM_5982.sl();
        let l_g_D_5970 = self.g_D_5970.sl();
        let l_g_EM_5978 = self.g_EM_5978.sl();
        let l_g_DN_5971 = self.g_DN_5971.sl();
        let l_g_NS_5979 = self.g_NS_5979.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_5994: R<S12> = <R<S12>>::u();
        let mut x0_5995: Sym = Sym(0);
        let mut S_5996: R<S8> = <R<S8>>::u();
        let mut dt_5997: f64 = f64::NAN;
        let mut x_5998: i64 = 0;
        let mut y_5999: i64 = 0;
        let mut i_6000: i64 = 0;
        let mut j_6001: i64 = 0;
        let mut e1_6002: f64 = f64::NAN;
        let mut wd_6003: f64 = f64::NAN;
        let mut wn_6004: f64 = f64::NAN;
        let mut w3_6005: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6006: f64 = f64::NAN;
        let mut wi_6007: i64 = 0;
        let mut G_6008: R<S13> = <R<S13>>::u();
        let mut gc_6009: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6010: f64 = f64::NAN;
        let mut vg_6011: f64 = f64::NAN;
        let mut back_6012: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6013: f64 = f64::NAN;
        let mut wr_6014: f64 = f64::NAN;
        let mut st_6015: f64 = f64::NAN;
        let mut sno_6016: f64 = f64::NAN;
        let mut wash_6017: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6018: f64 = f64::NAN;
        let mut fl_6019: f64 = f64::NAN;
        let mut pa_6020: bool = false;
        let mut ph_6021: i64 = 0;
        let mut ck_6022: bool = false;
        let mut q_6023: R<S14> = <R<S14>>::u();
        let mut op_6024: R<S15> = <R<S15>>::u();
        let mut col_6025: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6026: f64 = f64::NAN;
        let mut resp_6027: f64 = f64::NAN;
        let mut g1_6028: f64 = f64::NAN;
        let mut u_6029: f64 = f64::NAN;
        let mut v_6030: f64 = f64::NAN;
        let mut a_6031: f64 = f64::NAN;
        let mut p_6032: i64 = 0;
        let mut rm_6033: f64 = f64::NAN;
        let mut sn_6034: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6035: f64 = f64::NAN;
        let mut gy_6036: f64 = f64::NAN;
        let mut key_6037: i64 = 0;
        let mut ss_6038: f64 = f64::NAN;
        let mut ez_6039: f64 = f64::NAN;
        let mut eg_6040: f64 = f64::NAN;
        let mut s0b_6041: f64 = f64::NAN;
        let mut rk_6042: f64 = f64::NAN;
        let mut tr_6043: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6044: f64 = f64::NAN;
        let mut s1_6045: f64 = f64::NAN;
        let mut s2_6046: f64 = f64::NAN;
        let mut sa_6047: f64 = f64::NAN;
        let mut Z_6048: Ta<u8> = <Ta<u8>>::u();
        let mut m_6049: i64 = 0;
        let mut d_6050: f64 = f64::NAN;
        let mut s_6051: f64 = f64::NAN;
        let mut r_6052: f64 = f64::NAN;
        let mut g_6053: f64 = f64::NAN;
        let mut b_6054: f64 = f64::NAN;
        let mut u1_6055: f64 = f64::NAN;
        let mut l1_6056: f64 = f64::NAN;
        let mut o_2_8948: i64 = 0;
        let mut x0_3_8950: f64 = f64::NAN;
        let mut i_2_8951: i64 = 0;
        let mut i_3_8952: i64 = 0;
        let mut i_4_8953: i64 = 0;
        let mut i_5_8954: i64 = 0;
        let mut i_6_8955: i64 = 0;
        let mut i_7_8956: f64 = f64::NAN;
        let mut i_8_8957: i64 = 0;
        let mut i_9_8958: i64 = 0;
        let mut i_10_8959: i64 = 0;
        let mut i_11_8960: i64 = 0;
        let mut wash_2_8961: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_8964: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_8965: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_8966: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_8972: f64 = f64::NAN;
        let mut j_4_8973: i64 = 0;
        let mut p_3_8978: i64 = 0;
        let mut p_4_8979: f64 = f64::NAN;
        let mut p_5_8980: f64 = f64::NAN;
        let mut x_3_8982: i64 = 0;
        let mut x_4_8983: i64 = 0;
        let mut x_5_8984: i64 = 0;
        let mut y_3_8988: i64 = 0;
        let mut y_4_8989: i64 = 0;
        let mut s_3_8998: f64 = f64::NAN;
        let mut s_4_8999: i64 = 0;
        k_5994 = self.f_wk_88(&c_5992, &o_5993);
        if (self.g_def_5966.pal_.get().some() && o_5993.page_.get().some()) {
            x0_5995 = o_5993.page_.get();;
            k_5994.storm_.set((x0_5995 == Sym(134)));;
            k_5994.snow_.set((x0_5995 == Sym(135)));;
            k_5994.rain_.set((((((x0_5995 == Sym(133)) || (x0_5995 == Sym(134))) || (x0_5995 == Sym(137))) || (x0_5995 == Sym(138))) || (x0_5995 == Sym(139))));;
        }
        S_5996 = c_5992.st_.r().pc_.get();
        dt_5997 = k_5994.dt_.get();
        self.g_DD_4030.set(self.g_D_5970.clone());;
        if !S_5996.clone().some() {
            S_5996 = { let t0 = c_5992.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_5994.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_5994.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_5994.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_5994.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_5994.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_5994.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_5966.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), Ld_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), sno_: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), wt_: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), mv_: Cell::new(f64::NAN), vt_: Cell::new(f64::NAN), T_: Cell::new(t9), ma_: Cell::new(f64::NAN), mc_: Cell::new(f64::NAN), lv_: Cell::new(f64::NAN), chp_: Cell::new(f64::NAN), rip_: Cell::new(f64::NAN), rfl_: Cell::new(f64::NAN), bp__: Cell::new(f64::NAN), ice_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), shu__: Cell::new(f64::NAN), fr_: Cell::new(f64::NAN), bh_: Cell::new(f64::NAN), bw_: Cell::new(f64::NAN), bl_: Cell::new(f64::NAN), bo__: Cell::new(f64::NAN), bv_: Cell::new(f64::NAN), brk_: Cell::new(f64::NAN), BX_: Cell::new(f64::NAN), BY_: Cell::new(f64::NAN), BZ_: Cell::new(f64::NAN), dsc_: JC::new(<Arr<f64>>::u()), sun__: Cell::new(f64::NAN), wet_: Cell::new(false), rbt_: Cell::new(f64::NAN), sup_: Cell::new(f64::NAN), mx__: Cell::new(f64::NAN), W_: JC::new(<Arr<f64>>::u()), hy_: Cell::new(f64::NAN), dy_: Cell::new(f64::NAN), dx_: Cell::new(f64::NAN), ring_: Cell::new(f64::NAN), sfr_: JC::new(<R<S22>>::u()), icc_: Cell::new(<[f64; 3]>::u()), rs_: JC::new(<Arr<R<S23>>>::u()), sp2_: JC::new(<Arr<R<S24>>>::u()), fsh_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), lamp_: Cell::new(f64::NAN), wl_: JC::new(<Arr<f64>>::u()), hv_: JC::new(<Ta<f32>>::u()), hm_: JC::new(<Ta<f32>>::u()), M_: JC::new(<R<S25>>::u()), rnf_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S26>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), snf_: Cell::new(f64::NAN), fk2_: JC::new(<Arr<R<S27>>>::u()), hlf_: Cell::new(f64::NAN), hs_: JC::new(<Arr<R<S28>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S29>>>::u()), k0_: JC::new(<R<S12>>::u()), bg_: Cell::new(t16), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_5996.base_.get());;
            S_5996.k0_.set(k_5994.clone());;
            S_5996.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_5996.page_.set(o_5993.page_.get());;
            S_5996.wy_.set((o_5993.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_5994, &S_5996) as f64); S_5996.wi_.set(t23); };
            S_5996.W_.r().setf(S_5996.wi_.get(), 1.0);;
            {  let t24 = S_5996.W_.r().slice(f64::NAN, f64::NAN); S_5996.W1_.set(t24); };
            {  let t25 = {  let t26 = k_5994.el_.get(); S_5996.e3_.set(t26); t26 }; S_5996.e2_.set(t25); };
            self.f_BUILD_925(&self.g_M_5969);
            if self.g_def_5966.init_.get().some() {
                self.f_anon_939(&S_5996);
            }
        }
        e1_6002 = (1.0 - m::exp(((-dt_5997) * (if self.g_def_5966.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_5996.T_.get(); let t28 = (t27 + dt_5997); S_5996.T_.set(t28);  };
        {  let t29 = S_5996.dr_.get(); let t30 = (t29 + (dt_5997 * (0.8 + (k_5994.wf_.get() * 9.0)))); S_5996.dr_.set(t30);  };
        {  let t31 = S_5996.wv_.get(); let t32 = (t31 + (dt_5997 * (1.6 + (k_5994.wf_.get() * 5.0)))); S_5996.wv_.set(t32);  };
        {  let t33 = S_5996.cx_.get(); let t34 = (t33 + (dt_5997 * (2.6 + (k_5994.wf_.get() * 9.0)))); S_5996.cx_.set(t34);  };
        {  let t35 = S_5996.la_.get(); let t36 = (t35 + ((((if (k_5994.lights_.get() || k_5994.rain_.get()) { 1 } else { 0 }) as f64) - S_5996.la_.get()) * e1_6002)); S_5996.la_.set(t36);  };
        {  let t37 = S_5996.wr_.get(); let t38 = (t37 + ((((if k_5994.rain_.get() { 1 } else { 0 }) as f64) - S_5996.wr_.get()) * e1_6002)); S_5996.wr_.set(t38);  };
        {  let t39 = S_5996.sn_.get(); let t40 = (t39 + ((((if k_5994.snow_.get() { 1 } else { 0 }) as f64) - S_5996.sn_.get()) * e1_6002)); S_5996.sn_.set(t40);  };
        {  let t41 = S_5996.cl_.get(); let t42 = (t41 + ((((if k_5994.cloudy_.get() { 1 } else { 0 }) as f64) - S_5996.cl_.get()) * e1_6002)); S_5996.cl_.set(t42);  };
        {  let t43 = S_5996.st_.get(); let t44 = (t43 + ((((if k_5994.storm_.get() { 1 } else { 0 }) as f64) - S_5996.st_.get()) * e1_6002)); S_5996.st_.set(t44);  };
        {  let t45 = S_5996.hz_.get(); let t46 = (t45 + ((k_5994.haze_.get() - S_5996.hz_.get()) * e1_6002)); S_5996.hz_.set(t46);  };
        if self.g_def_5966.pal_.get().some() {
            x0_3_8950 = (1.0 - m::exp(((-dt_5997) * 0.42)));;
            {  let t47 = S_5996.e3_.get(); let t48 = (t47 + ((k_5994.el_.get() - S_5996.e3_.get()) * x0_3_8950)); S_5996.e3_.set(t48);  };
            {  let t49 = S_5996.e2_.get(); let t50 = (t49 + ((S_5996.e3_.get() - S_5996.e2_.get()) * x0_3_8950)); S_5996.e2_.set(t50);  };
            k_5994.el_.set(S_5996.e2_.get());;
        }
        wd_6003 = self.f_clamp_2_0(((k_5994.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6004 = self.f_clamp_2_0(((0.12 - k_5994.el_.get()) / 0.5), 0, 1);
        w3_6005 = [wd_6003, ((1.0 - wd_6003) - wn_6004), wn_6004];
        {  let t51 = S_5996.bt_.get(); let t52 = (t51 + dt_5997); S_5996.bt_.set(t52);  };
        if (S_5996.bt_.get() > S_5996.bg_.get()) {
            S_5996.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_5996.bg_.set(t53); };
            {  let t54 = S_5996.bi_.get(); let n_ = t54 + 1.0; S_5996.bi_.set(n_);  };
            S_5996.bp_.set(({ let t56 = self.g_def_5966.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_5996.bi_.get() % (({ let t55 = self.g_def_5966.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_5996.st_.get() * self.f_smooth01_150(S_5996.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_5996.bt_.get(), 2.4, 4.2))); S_5996.bo_.set(t57); };
        ew_6006 = (1.0 - m::exp(((-dt_5997) * 0.55)));
        S_5996.page_.set(o_5993.page_.get());;
        if (o_5993.wind_.get() >= 20.0) {
            S_5996.wy_.set(true);;
        } else {
            if (o_5993.wind_.get() < 16.0) {
                S_5996.wy_.set(false);;
            }
        }
        wi_6007 = i64f({  let t58 = (self.f_wxi_638(&k_5994, &S_5996) as f64); S_5996.wi_.set(t58); t58 });;
        i_6000 = 0;;
        'l1: while (i_6000 < 12) {
            { let t59 = S_5996.W1_.get(); let t60 = i_6000; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6000 == wi_6007) { 1 } else { 0 }) as f64) - S_5996.W1_.r().get(i_6000)) * ew_6006)); t59.set(t60, t62);  };
            { let t63 = S_5996.W_.get(); let t64 = i_6000; let t65 = t63.get(t64); let t66 = (t65 + ((S_5996.W1_.r().get(i_6000) - S_5996.W_.r().get(i_6000)) * ew_6006)); t63.set(t64, t66);  };
            i_6000 = i_6000 + 1;
        }
        k_5994.w3_.set(w3_6005);;
        S_5996.k_.set(k_5994.clone());;
        S_5996.M_.set(self.g_M_5969.clone());;
        k_5994.la_.set(S_5996.la_.get());;
        G_6008 = (if self.g_def_5966.gl_.get().some() { self.f_glowOf_640(&self.g_def_5966.gl_.get(), &S_5996.W_.get(), w3_6005) } else { self.g_def_5966.glow_.get() });
        gc_6009 = self.f_m3_628(&G_6008.c_.get(), w3_6005);
        gsr_6010 = self.f_n3_629(&G_6008.s_.get(), w3_6005);
        vg_6011 = self.f_n3_629(&{ let t67 = G_6008.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6005);
        back_6012 = self.f_m3_628(&{ let t68 = (self.g_def_5966.mats_.r().dg(self.g_names_5967.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6005);
        cl_6013 = S_5996.cl_.get();
        wr_6014 = S_5996.wr_.get();
        st_6015 = S_5996.st_.get();
        sno_6016 = S_5996.sn_.get();
        wash_6017 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_5966.wo_.get(); if t70.some() { t70 } else { self.g_def_5966.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_5966.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6014) + (0.4 * st_6015))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6016 * 0.45));
        nt_6018 = self.f_clamp_2_0((wn_6004 + (w3_6005[1] * 0.35)), 0, 1);
        if tr(self.g_def_5966.wk_.get()) {
            wash_6017 = self.f_mix_4(&wash_6017, &self.g_def_5966.wo_.get(), (self.g_def_5966.wk_.get() * (1.0 - (sno_6016 * 0.6))));;
        }
        wash_2_8961 = self.f_mix_4(&wash_6017, &self.f_mix_4(&{ let t72 = self.g_def_5966.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6014) + (0.2 * st_6015))), nt_6018);;
        S_5996.fz_.set(({ let t73 = S_5996.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_5994.fl_.get() - { let t74 = S_5996.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_5997) * 2.6))))));;
        fl_6019 = (S_5996.fz_.get() * 0.42);
        pa_6020 = (!self.g_def_5966.pal_.get().some() || !(self.g_pkS_5986.get().same(&S_5996.clone())));
        ph_6021 = 0;
        ck_6022 = pa_6020;
        if !pa_6020 {
            self.g_pkH_5987.set(((self.g_pkH_5987.get() + 1) % 4));;
            ph_6021 = self.g_pkH_5987.get();;
        }
        if self.g_def_5966.pal_.get().some() {
            i_2_8951 = 0;;
            'l2: while (i_2_8951 < 12) {
                l_g_PQ9_5985.seti(i_2_8951, i64f(m::round((S_5996.W_.r().get(i_2_8951) * 500.0))));;
                i_2_8951 = i_2_8951 + 1;
            }
            i_3_8952 = 0;;
            'l3: while (i_3_8952 < 3) {
                l_g_PQ9_5985.seti((12 + i_3_8952), i64f(m::round((vg(&w3_6005, i_3_8952) * 500.0))));;
                i_3_8952 = i_3_8952 + 1;
            }
            l_g_PQ9_5985.seti(15, i64f(m::round((S_5996.hz_.get() * 500.0))));;
            l_g_PQ9_5985.seti(16, i64f(m::round((S_5996.la_.get() * 500.0))));;
            l_g_PQ9_5985.seti(17, i64f(m::round((S_5996.wr_.get() * 500.0))));;
            l_g_PQ9_5985.seti(18, i64f(m::round(({ let t75 = S_5996.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6020 {
                i_4_8953 = 0;;
                'l4: while (i_4_8953 < 19) {
                    if !same(l_g_PK9_5984.get(((ph_6021 * 19) + i_4_8953)), l_g_PQ9_5985.get(i_4_8953)) {
                        ck_6022 = true;;
                    }
                    i_4_8953 = i_4_8953 + 1;
                }
            }
            if ck_6022 {
                i_5_8954 = 0;;
                'l5: while (i_5_8954 < 76) {
                    if (pa_6020 || (i64f(m::floor(((i_5_8954 as f64) / 19.0))) == ph_6021)) {
                        l_g_PK9_5984.set(i_5_8954, l_g_PQ9_5985.get((i_5_8954 % 19)));;
                    }
                    i_5_8954 = i_5_8954 + 1;
                }
            }
        }
        if ck_6022 {
            self.g_pkS_5986.set(S_5996.clone());; i_6_8955 = ph_6021;;
            'l6: while (i_6_8955 < 118) {
                q_6023 = self.g_def_5966.mats_.r().dg(self.g_names_5967.get(i_6_8955));
                op_6024 = { let t76 = q_6023._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6025 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6023._1_.get(), q_6023._2_.get(), q_6023._3_.get()]), w3_6005);
                dd_6026 = (1.0 - (q_6023._0_.get() / 5.7));
                resp_6027 = (if (op_6024.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6026) * dd_6026)) } else { op_6024.g_.get() });
                if self.g_def_5966.pal_.get().some() {
                    col_6025 = self.f_palOf_639(&self.g_def_5966.pal_.get(), self.g_names_5967.get(i_6_8955), &q_6023, &S_5996.W_.get(), w3_6005);;
                }
                if op_6024.lm_.get().some() {
                    col_6025 = self.f_mix_4(&col_6025, &self.f_m3_628(&op_6024.lm_.get(), w3_6005), S_5996.lm_.get());;
                }
                if op_6024.off_.get().some() {
                    col_6025 = self.f_mix_4(&self.f_m3_628(&op_6024.off_.get(), w3_6005), &col_6025, S_5996.la_.get());;
                }
                if tr(op_6024.bank_.get()) {
                    col_2_8964 = self.f_mix_4(&col_6025, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6016 * (0.42 - (0.27 * wn_6004))));;
                    col_6025 = self.f_mix_4(&self.f_scl_5(&col_2_8964, ((1.0 - (0.13 * wr_6014)) - (0.17 * st_6015))), &wash_2_8961, 0.12);;
                } else {
                    if tr(op_6024.blt_.get()) {
                        col_6025 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6025, m::min(1.0, (S_5996.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6024.e_.get()) && !self.g_def_5966.pal_.get().some()) {
                            col_3_8965 = self.f_mix_4(&col_6025, &wash_2_8961, m::min(0.85, (cl_6013 * (((((0.34 + (0.13 * wr_6014)) + (0.09 * st_6015)) * ({ let t77 = self.g_def_5966.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_5966.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6026))) * (if (op_6024.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_8955 != 0) { 0.0 } else { 0.3 })))));;
                            col_6025 = self.f_scl_5(&col_3_8965, (1.0 - ((((0.05 * cl_6013) + (0.09 * wr_6014)) + (0.12 * st_6015)) * (if (op_6024.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_8966 = self.f_mix_4(&col_6025, &back_6012, (if tr(op_6024.e_.get()) { 0.0 } else { ((S_5996.hz_.get() * 0.55) * (if (i_6_8955 != 0) { (0.35 + (0.65 * dd_6026)) } else { 0.0 })) }));;
                if ((fl_6019 > 0.004) && !self.g_def_5966.pal_.get().some()) {
                    col_4_8966 = self.f_mix_4(&col_4_8966, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6019 * (0.15 + (0.85 * dd_6026))));;
                }
                g1_6028 = ((gsr_6010 * resp_6027) * (if self.g_def_5966.pal_.get().some() { (if (i_6_8955 != 0) { ((1.0 - (0.75 * w3_6005[1])) - (0.45 * w3_6005[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6013)) - (0.1 * st_6015)) }));
                j_6001 = 0;;
                'l7: while (j_6001 < 32) {
                    u_6029 = ((j_6001 as f64) / ((32 - 1) as f64));
                    v_6030 = (if (tr(op_6024.e_.get()) || tr(op_6024.ns_.get())) { 1.0 } else { (vg_6011 + ((1.0 - vg_6011) * m::min(1.0, (u_6029 * 1.6)))) });
                    a_6031 = (((g1_6028 * u_6029) * u_6029) * (3.0 - (2.0 * u_6029)));
                    p_6032 = (((i_6_8955 * 32) + j_6001) * 3);
                    x_5998 = 0;;
                    'l8: while (x_5998 < 3) {
                        l_g_LUT_5975.set((p_6032 + x_5998), (((col_4_8966.get(x_5998) * v_6030) * (1.0 - a_6031)) + (gc_6009.get(x_5998) * a_6031)));;
                        x_5998 = x_5998 + 1;
                    }
                    j_6001 = j_6001 + 1;
                }
                rm_6033 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6005) * (1.0 - (0.3 * wr_6014)));
                sn_6034 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_8966, (0.12 + (0.42 * wn_6004)));
                x_3_8982 = 0;;
                'l9: while (x_3_8982 < 3) {
                    l_g_RIM_5976.set(((i_6_8955 * 3) + x_3_8982), ((if (x_3_8982 == 0) { 255.0 } else { ((gc_6009.get(x_3_8982) * 0.5) + 127.0) }) * rm_6033));;
                    l_g_SNO_5977.set(((i_6_8955 * 3) + x_3_8982), sn_6034.get(x_3_8982));;
                    x_3_8982 = x_3_8982 + 1;
                }
                if tr(op_6024.nr_.get()) {
                    l_g_RIM_5976.seti((i_6_8955 * 3), (-1));;
                }
                if tr(op_6024.nc_.get()) {
                    l_g_NC_5980.seti(i_6_8955, 1);;
                }
                i_6_8955 = (i_6_8955 + (if pa_6020 { 1 } else { 4 }));;
            }
        }
        gx_6035 = G_6008.x_.get();
        gy_6036 = G_6008.y_.get();
        key_6037 = ((((i64f(m::round((gx_6035 * 4.0))) * 8192) + i64f(m::round((gy_6036 * 4.0)))) * 8192) + i64f(m::round(G_6008.r_.get())));
        if ((key_6037 as f64) != self.g_gkey_5983.get()) {
            self.g_gkey_5983.set((key_6037 as f64));;
            y_5999 = 0;;
            'l10: while (y_5999 < 64) {
                x_4_8983 = 0;;
                'l11: while (x_4_8983 < 128) {
                    i_7_8956 = (((x_4_8983 as f64) - gx_6035) / G_6008.r_.get());;
                    j_3_8972 = (((y_5999 as f64) - gy_6036) / (G_6008.r_.get() * { let t79 = G_6008.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_5982.seti(((y_5999 * 128) + x_4_8983), (if (((i_7_8956 * i_7_8956) + (j_3_8972 * j_3_8972)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_8956 * i_7_8956) + (j_3_8972 * j_3_8972)))) * ((32 - 1) as f64)))) }));;
                    x_4_8983 = x_4_8983 + 1;
                }
                y_5999 = y_5999 + 1;
            }
        }
        self.g_B_4029.set(S_5996.buf_.get());;
        self.g_B_4029.r().put(&S_5996.base_.r(), f64::NAN);
        if !self.g_def_5966.noBank_.get() {
            self.f_bank_633(&k_5994, &S_5996, &self.g_M_5969, &self.g_def_5966);
        }
        if self.g_def_5966.dyn__.get().some() {
            self.f_anon_953(&k_5994, &S_5996, &self.g_M_5969);
        }
        y_3_8988 = 0;;
        'l12: while (y_3_8988 < 64) {
            i_8_8957 = self.f_pI_615_1(0, y_3_8988);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_8957 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_8957 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_8957 - 3); let t82 = self.g_B_4029.r().geti(i_8_8957); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_8958 = self.f_pI_615_1(127, y_3_8988);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_8958 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_8958 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_8958 + 3); let t91 = self.g_B_4029.r().geti(i_9_8958); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_8988 = y_3_8988 + 1;
        }
        j_4_8973 = 1;;
        'l13: while (j_4_8973 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_1((-3), (-j_4_8973)) as f64), (self.f_pI_615_1((-3), 0) as f64), (self.f_pI_615_1(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_1((-3), (63 + j_4_8973)) as f64), (self.f_pI_615_1((-3), 63) as f64), (self.f_pI_615_1(131, 63) as f64));
            j_4_8973 = j_4_8973 + 1;
        }
        ss_6038 = self.f_n3_629(&(if self.g_def_5966.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6005);
        ez_6039 = 0.0;
        rk_6042 = 1.0;
        if (self.g_def_5966.pal_.get().some() && (w3_6005[0] < 0.999)) {
            i_10_8959 = 0;;
            'l14: while (i_10_8959 < 12) {
                ez_6039 = (ez_6039 + (S_5996.W_.r().get(i_10_8959) * ((self.g_EDGE_4114.r().at(i_10_8959)[0] * w3_6005[1]) + (self.g_EDGE_4114.r().at(i_10_8959)[1] * w3_6005[2]))));;
                i_10_8959 = i_10_8959 + 1;
            }
            rk_6042 = w3_6005[0];;
        }
        tr_6043 = { let t98 = self.g_def_5966.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6044 = (tr_6043[0] * ss_6038);
        s1_6045 = (tr_6043[1] * ss_6038);
        s2_6046 = (tr_6043[2] * ss_6038);
        sa_6047 = k_5994.sa_.get();
        Z_6048 = self.g_B_4029.get();
        y_4_8989 = 0;; o_2_8948 = 0;;
        'l15: while (y_4_8989 < 64) {
            x_5_8984 = 0;; i_11_8960 = self.f_pI_615_1(0, y_4_8989);;
            'l16: while (x_5_8984 < 128) {
                m_6049 = Z_6048.geti(i_11_8960);;
                d_6050 = l_g_D_5970.get(m_6049);;
                p_3_8978 = (((m_6049 * 32) + l_g_GM_5982.geti(((y_4_8989 * 128) + x_5_8984))) * 3);;
                r_6052 = l_g_LUT_5975.get(p_3_8978);;
                g_6053 = l_g_LUT_5975.get((p_3_8978 + 1));;
                b_6054 = l_g_LUT_5975.get((p_3_8978 + 2));;
                if !(l_g_EM_5978.geti(m_6049) != 0) {
                    u1_6055 = l_g_DN_5971.get(Z_6048.geti((i_11_8960 - 136)));;
                    l1_6056 = l_g_DN_5971.get(Z_6048.geti((i_11_8960 - 1)));;
                    if !(l_g_NS_5979.geti(m_6049) != 0) {
                        s_6051 = 0.0;;
                        if (u1_6055 > d_6050) {
                            s_6051 = 0.3;;
                        } else {
                            if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 + 136))) > d_6050) {
                                s_6051 = 0.26;;
                            } else {
                                if (l1_6056 > d_6050) {
                                    s_6051 = 0.26;;
                                } else {
                                    if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 + 1))) > d_6050) {
                                        s_6051 = 0.16;;
                                    } else {
                                        if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - (2 * 136)))) > d_6050) {
                                            s_6051 = 0.19;;
                                        } else {
                                            if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 + (2 * 136)))) > d_6050) {
                                                s_6051 = 0.16;;
                                            } else {
                                                if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - 2))) > d_6050) {
                                                    s_6051 = 0.15;;
                                                } else {
                                                    if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - (3 * 136)))) > d_6050) {
                                                        s_6051 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 + (3 * 136)))) > d_6050) {
                                                            s_6051 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - 3))) > d_6050) {
                                                                s_6051 = 0.06;;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if tr(s_6051) {
                            r_6052 = (r_6052 * (1.0 - (s_6051 * s0_6044)));;
                            g_6053 = (g_6053 * (1.0 - (s_6051 * s1_6045)));;
                            b_6054 = (b_6054 * (1.0 - (s_6051 * s2_6046)));;
                        }
                    }
                    if ((((ez_6039 > 0.02) && !(l_g_NS_5979.geti(m_6049) != 0)) && (d_6050 > 0.85)) && (l_g_RIM_5976.get((m_6049 * 3)) >= 0.0)) {
                        s_3_8998 = (d_6050 - 0.4);;
                        if ((u1_6055 < s_3_8998) || ((if ((x_5_8984 as f64) < gx_6035) { l_g_DN_5971.get(Z_6048.geti((i_11_8960 + 1))) } else { l1_6056 }) < s_3_8998)) {
                            eg_6040 = ((ez_6039 * (0.16 + (((1 * l_g_GM_5982.geti(((y_4_8989 * 128) + x_5_8984))) as f64) / ((32 - 1) as f64)))) * (if (u1_6055 < s_3_8998) { 1.0 } else { 0.8 }));;
                            if (eg_6040 > 0.9) {
                                eg_6040 = 0.9;;
                            }
                            r_6052 = (r_6052 + ((gc_6009.get(0) - r_6052) * eg_6040));;
                            g_6053 = (g_6053 + ((gc_6009.get(1) - g_6053) * eg_6040));;
                            b_6054 = (b_6054 + ((gc_6009.get(2) - b_6054) * eg_6040));;
                        }
                    }
                    s_4_8999 = (m_6049 * 3);;
                    if (l_g_RIM_5976.get(s_4_8999) >= 0.0) {
                        if (u1_6055 < d_6050) {
                            if (((sa_6047 > 0.05) && !(l_g_NS_5979.geti(m_6049) != 0)) && !(l_g_NC_5980.geti(m_6049) != 0)) {
                                r_6052 = (r_6052 + ((l_g_SNO_5977.get(s_4_8999) - r_6052) * sa_6047));;
                                g_6053 = (g_6053 + ((l_g_SNO_5977.get((s_4_8999 + 1)) - g_6053) * sa_6047));;
                                b_6054 = (b_6054 + ((l_g_SNO_5977.get((s_4_8999 + 2)) - b_6054) * sa_6047));;
                            } else {
                                r_6052 = (r_6052 + ((rk_6042 * l_g_RIM_5976.get(s_4_8999)) * (1.0 - (r_6052 / 255.0))));;
                                g_6053 = (g_6053 + ((rk_6042 * l_g_RIM_5976.get((s_4_8999 + 1))) * (1.0 - (g_6053 / 255.0))));;
                                b_6054 = (b_6054 + ((rk_6042 * l_g_RIM_5976.get((s_4_8999 + 2))) * (1.0 - (b_6054 / 255.0))));;
                            }
                        } else {
                            if (l1_6056 < d_6050) {
                                s0b_6041 = (0.5 * rk_6042);;
                                r_6052 = (r_6052 + ((l_g_RIM_5976.get(s_4_8999) * s0b_6041) * (1.0 - (r_6052 / 255.0))));;
                                g_6053 = (g_6053 + ((l_g_RIM_5976.get((s_4_8999 + 1)) * s0b_6041) * (1.0 - (g_6053 / 255.0))));;
                                b_6054 = (b_6054 + ((l_g_RIM_5976.get((s_4_8999 + 2)) * s0b_6041) * (1.0 - (b_6054 / 255.0))));;
                            } else {
                                if ((((sa_6047 > 0.4) && !(l_g_NS_5979.geti(m_6049) != 0)) && !(l_g_NC_5980.geti(m_6049) != 0)) && (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - (2 * 136)))) < d_6050)) {
                                    p_4_8979 = ((sa_6047 - 0.4) * 1.1);;
                                    r_6052 = (r_6052 + ((l_g_SNO_5977.get(s_4_8999) - r_6052) * p_4_8979));;
                                    g_6053 = (g_6053 + ((l_g_SNO_5977.get((s_4_8999 + 1)) - g_6053) * p_4_8979));;
                                    b_6054 = (b_6054 + ((l_g_SNO_5977.get((s_4_8999 + 2)) - b_6054) * p_4_8979));;
                                } else {
                                    if (((((sa_6047 > 0.7) && !(l_g_NS_5979.geti(m_6049) != 0)) && !(l_g_NC_5980.geti(m_6049) != 0)) && (d_6050 > 3.0)) && (l_g_DN_5971.get(Z_6048.geti((i_11_8960 - (3 * 136)))) < d_6050)) {
                                        p_5_8980 = 0.5;;
                                        r_6052 = (r_6052 + ((l_g_SNO_5977.get(s_4_8999) - r_6052) * p_5_8980));;
                                        g_6053 = (g_6053 + ((l_g_SNO_5977.get((s_4_8999 + 1)) - g_6053) * p_5_8980));;
                                        b_6054 = (b_6054 + ((l_g_SNO_5977.get((s_4_8999 + 2)) - b_6054) * p_5_8980));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8948, r_6052);;
                l_g_fb_5.set((o_2_8948 + 1), g_6053);;
                l_g_fb_5.set((o_2_8948 + 2), b_6054);;
                x_5_8984 = x_5_8984 + 1; i_11_8960 = i_11_8960 + 1; o_2_8948 = (o_2_8948 + 3);;
            }
            y_4_8989 = y_4_8989 + 1;
        }
        if (!self.g_def_5966.noBank_.get() && (S_5996.bo_.get() > 0.05)) {
            self.f_warm_652_0((S_5996.bp_.get()[0] + 3.0), (S_5996.bp_.get()[1] + 17.0), 26, (0.24 * S_5996.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_5966.post_.get().some() {
            self.f_anon_954(&k_5994, &S_5996, &self.g_M_5969);
        }
        if !self.g_def_5966.ownWx_.get() {
            self.f_splashes_647(&k_5994, &S_5996, &self.g_M_5969, &self.g_def_5966);
            self.f_rainStrips_645(&k_5994, &S_5996, wn_6004, 5.7);
            self.f_flakes_646(&k_5994, &S_5996, 5.7);
        }
    }

    fn f___frame_1046(&self, op_6749: f64, t_6750: f64, dt_6751: f64, tod_6752: Sym, wx_6753: Sym, wind_6754: f64, page_6755: Sym, haze_6756: f64, lights_6757: bool, k_6758: f64, tt_6759: f64, p_6760: f64) {
        let mut o_6761: R<S0> = <R<S0>>::u();
        let mut a_6762: R<S1> = <R<S1>>::u();
        let mut q_6763: R<S2> = <R<S2>>::u();
        let mut q_2_9293: R<S2> = <R<S2>>::u();
        let mut q_4_9295: R<S2> = <R<S2>>::u();
        let mut a_2_9296: R<S1> = <R<S1>>::u();
        let mut a_3_9297: R<S1> = <R<S1>>::u();
        let mut a_4_9298: R<S1> = <R<S1>>::u();
        if (op_6749 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6761 = R::new(S0 { tod_: Cell::new(tod_6752), wx_: Cell::new(wx_6753), wind_: Cell::new(wind_6754), haze_: Cell::new(haze_6756), lights_: Cell::new(lights_6757), future_: Cell::new(wx_6753), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6755) });
        self.g___c_308.t_.set(t_6750);;
        self.g___c_308.dt_.set(dt_6751);;
        if (op_6749 == 1.0) {
            q_6763 = self.f_evCtx_154(&o_6761, &self.g___c_308);;
            a_6762 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6758)), t0_: Cell::new(t_6750), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6759), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6762.clone());;
            if (a_6762.d_.r().start_.get()).some() {
                self.call0((a_6762.d_.r().start_.get()), &a_6762.clone(), &q_6763.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6762.skip_.get());;
            self.g___dur_311.set(a_6762.dur_.get());;
            if a_6762.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6749 == 2.0) {
            a_2_9296 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9296.clone().some() {
                a_2_9296.tt_.set(tt_6759);;
                a_2_9296.p_.set(p_6760);;
                if (a_2_9296.d_.r().draw_.get()).some() {
                    q_2_9293 = self.f_evCtx_154(&o_6761, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9296.d_.r().draw_.get()), &a_2_9296.clone(), &q_2_9293.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6749 == 3.0) {
            a_3_9297 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9297.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9297.d_.r().end_.get()).some() {
                    q_4_9295 = self.f_evCtx_154(&o_6761, &self.g___c_308);;
                    self.call2((a_3_9297.d_.r().end_.get()), &a_3_9297.clone(), &q_4_9295.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9298 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9298.clone().some() {
            a_4_9298.tt_.set(tt_6759);;
            a_4_9298.p_.set(p_6760);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_938(&self.g___c_308, &o_6761);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7189: i64 = 0;
        let mut y_2_7190: i64 = 0;
        x_2_7189 = x_1316;;
        y_2_7190 = y_1317;;
        if ((((x_2_7189 < 0) || (y_2_7190 < 0)) || (x_2_7189 >= 128)) || (y_2_7190 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7190 * 128) + x_2_7189)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7189, y_2_7190, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8143: i64 = 0;
        let mut y_2_8144: i64 = 0;
        x_2_8143 = i64f(m::floor(x_4208));;
        y_2_8144 = i64f(m::floor(y_4209));;
        if (((((x_2_8143 >= 0) && (y_2_8144 >= 0)) && (x_2_8143 < 128)) && (y_2_8144 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_2_8143, y_2_8144))) < d_4210)) {
            self.f_ep_141(x_2_8143, y_2_8144, &col_4211, a_4212);
        }
    }

    fn f_anon_956(&self, e_6070: &R<S1>) {
        let mut p_6071: f64 = f64::NAN;
        let mut a_6072: f64 = f64::NAN;
        let mut i_6073: i64 = 0;
        p_6071 = e_6070.p_.get();
        a_6072 = self.f_env_151(p_6071, 0.2, 0.6);
        i_6073 = 0;;
        'l1: while (i_6073 < 12) {
            self.f_pd_626(((54.0 - (p_6071 * 34.0)) + (i_6073 as f64)), ((6.0 + (p_6071 * 9.0)) - ((i_6073 as f64) * 0.35)), 0.3, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6072 * (1.0 - ((i_6073 as f64) / 12.0))));
            i_6073 = i_6073 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            956 => { self.f_anon_956(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_926(&self, x_5947: f64) -> f64 {
        return (((35 - (if (self.f_hsh_84_0(((i64f(m::floor((x_5947 / 5.0))) as f64) * 1.3)) > 0.5) { 2 } else { 0 })) - (if ((x_5947 % 5.0) == 2.0) { 1 } else { 0 })) as f64);
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            926 => self.f_anon_926(a0_),
            _ => undef_fn(f_),
        }
    }
}
