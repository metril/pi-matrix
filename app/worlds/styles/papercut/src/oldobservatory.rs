// Converted from the JS world "oldobservatory" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("oldobservatory.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("balloon", 1300.0, 40.0).ok(|q| !q.night && ((((!q.night && !q.rain) && !q.snow) && (q.wind < 22.0)) && (matches!(q.sky, Sky::Clear | Sky::Partly)))),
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
    W_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    T_: Cell<f64>,
    dsc_: JC<Arr<f64>>,
    sfr_: JC<R<S22>>,
    Ld_: JC<Arr<f64>>,
    dfa_: Cell<f64>,
    sno_: Cell<f64>,
    sl_: JC<Arr<R<S23>>>,
    sp2_: JC<Arr<R<S24>>>,
    shd_: Cell<f64>,
    bz_: Cell<f64>,
    bx_: Cell<f64>,
    fsh_: Cell<f64>,
    lf_: Cell<f64>,
    lfi_: Cell<f64>,
    lft_: Cell<f64>,
    wi_: Cell<f64>,
    wet_: Cell<bool>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    tl_: Cell<f64>,
    H_: Cell<f64>,
    gst_: Cell<f64>,
    lg_: Cell<f64>,
    op_: Cell<f64>,
    ld_: Cell<f64>,
    lo_: Cell<f64>,
    az_: Cell<f64>,
    rnf_: Cell<f64>,
    rn_: JC<Arr<R<S25>>>,
    rg_: JC<Arr<Arr<f64>>>,
    snf_: Cell<f64>,
    fk2_: JC<Arr<R<S26>>>,
    hlf_: Cell<f64>,
    hs_: JC<Arr<R<S27>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S28>>>,
    Gd_: JC<Arr<f64>>,
    sn__: Cell<f64>,
    wd_: Cell<f64>,
    el_: Cell<f64>,
    gv_: Cell<f64>,
    gp_: Cell<f64>,
    nt_: Cell<bool>,
    ane_: Cell<f64>,
    bul_: Cell<f64>,
    k0_: JC<R<S12>>,
    bg_: Cell<f64>,
    wc_: Cell<f64>,
    jog_: Cell<f64>,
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
    M_: JC<R<S29>>,
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { W_: Ld::ld(r), P_: Ld::ld(r), G_: Ld::ld(r), T_: Ld::ld(r), dsc_: Ld::ld(r), sfr_: Ld::ld(r), Ld_: Ld::ld(r), dfa_: Ld::ld(r), sno_: Ld::ld(r), sl_: Ld::ld(r), sp2_: Ld::ld(r), shd_: Ld::ld(r), bz_: Ld::ld(r), bx_: Ld::ld(r), fsh_: Ld::ld(r), lf_: Ld::ld(r), lfi_: Ld::ld(r), lft_: Ld::ld(r), wi_: Ld::ld(r), wet_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), tl_: Ld::ld(r), H_: Ld::ld(r), gst_: Ld::ld(r), lg_: Ld::ld(r), op_: Ld::ld(r), ld_: Ld::ld(r), lo_: Ld::ld(r), az_: Ld::ld(r), rnf_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), snf_: Ld::ld(r), fk2_: Ld::ld(r), hlf_: Ld::ld(r), hs_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), Gd_: Ld::ld(r), sn__: Ld::ld(r), wd_: Ld::ld(r), el_: Ld::ld(r), gv_: Ld::ld(r), gp_: Ld::ld(r), nt_: Ld::ld(r), ane_: Ld::ld(r), bul_: Ld::ld(r), k0_: Ld::ld(r), bg_: Ld::ld(r), wc_: Ld::ld(r), jog_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S53>>,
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
    mats_: JC<R<S34>>,
    pal_: JC<R<S35>>,
    gl_: JC<R<S32>>,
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
    m_: JC<R<S50>>,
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
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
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
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S27 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S28 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<[f64; 3]>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { x_: Ld::ld(r), y_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S29 {
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 gr grl gr2 pth pts fld fll mid rd1 rd2 twr twd b2 b1 tw tws twb lmg olg dia dir cl3 cl1 cl2 ov1 ov2 snb sns shu dri din2 din shd ver cop cod coh ge2 tu3 tub tu2 lens lmp piv sha ge1 ge0 hub ch wgt wgl pen bob bol glb glo glg cor coc cob pst wtr bud but wa1 wa2 wa3 dwl rod roo rot wal flo she scr scd dim pie pil olm pip th1 th2 th3 th4 th5 c4 c4l c4d c3 c3l c3d bk1 bk2 bk3 ge3 c1 c1l c1d um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 112],
    x: Extra<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 112] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(140), Sym(141), Sym(142), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 149 => Some(5), 150 => Some(6), 151 => Some(7), 152 => Some(8), 153 => Some(9), 154 => Some(10), 155 => Some(11), 156 => Some(12), 157 => Some(13), 158 => Some(14), 159 => Some(15), 160 => Some(16), 161 => Some(17), 162 => Some(18), 163 => Some(19), 164 => Some(20), 165 => Some(21), 166 => Some(22), 167 => Some(23), 168 => Some(24), 169 => Some(25), 170 => Some(26), 171 => Some(27), 172 => Some(28), 173 => Some(29), 174 => Some(30), 175 => Some(31), 176 => Some(32), 177 => Some(33), 178 => Some(34), 179 => Some(35), 180 => Some(36), 181 => Some(37), 182 => Some(38), 183 => Some(39), 184 => Some(40), 185 => Some(41), 186 => Some(42), 187 => Some(43), 188 => Some(44), 189 => Some(45), 190 => Some(46), 191 => Some(47), 192 => Some(48), 193 => Some(49), 194 => Some(50), 195 => Some(51), 196 => Some(52), 197 => Some(53), 198 => Some(54), 199 => Some(55), 200 => Some(56), 201 => Some(57), 202 => Some(58), 203 => Some(59), 204 => Some(60), 205 => Some(61), 206 => Some(62), 207 => Some(63), 208 => Some(64), 209 => Some(65), 210 => Some(66), 211 => Some(67), 212 => Some(68), 213 => Some(69), 214 => Some(70), 215 => Some(71), 216 => Some(72), 217 => Some(73), 218 => Some(74), 219 => Some(75), 220 => Some(76), 221 => Some(77), 222 => Some(78), 223 => Some(79), 224 => Some(80), 225 => Some(81), 226 => Some(82), 227 => Some(83), 228 => Some(84), 229 => Some(85), 230 => Some(86), 231 => Some(87), 232 => Some(88), 233 => Some(89), 234 => Some(90), 235 => Some(91), 236 => Some(92), 237 => Some(93), 238 => Some(94), 239 => Some(95), 240 => Some(96), 140 => Some(97), 141 => Some(98), 142 => Some(99), 241 => Some(100), 242 => Some(101), 243 => Some(102), 244 => Some(103), 245 => Some(104), 246 => Some(105), 247 => Some(106), 248 => Some(107), 249 => Some(108), 250 => Some(109), 251 => Some(110), 252 => Some(111), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> f64 { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<Sym>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S31 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S33>>; 12],
    x: Extra<R<S33>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 12] = [Sym(136), Sym(288), Sym(133), Sym(135), Sym(134), Sym(289), Sym(290), Sym(291), Sym(137), Sym(138), Sym(139), Sym(292)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 288 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 289 => Some(5), 290 => Some(6), 291 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 292 => Some(11), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> R<S33> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S33>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S34 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 twb tw tws twr twd fld fll rd1 c4 c4l c4d mid rd2 c3 c3l c3d din din2 dri shu shd dwl wa1 wa2 wa3 she bk1 bk2 bk3 scr scd dia dim dir sha ge0 ge1 ge2 ge3 hub pen bob bol ch wgt wgl glo glb glg pie pil tub tu2 tu3 piv lens lmp lmg flo wal cop coh cod ver roo rod rot pip pst coc cor cob olm olg but bud wtr gr grl pth pts c1 c1l c1d gr2 snb sns um1 um2 um3 pp
    d: [JC<R<S14>>; 108],
    x: Extra<R<S14>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 108] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(170), Sym(171), Sym(172), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(174), Sym(173), Sym(162), Sym(161), Sym(165), Sym(163), Sym(164), Sym(159), Sym(160), Sym(154), Sym(155), Sym(157), Sym(235), Sym(236), Sym(237), Sym(156), Sym(158), Sym(238), Sym(239), Sym(240), Sym(180), Sym(179), Sym(178), Sym(177), Sym(181), Sym(216), Sym(213), Sym(214), Sym(215), Sym(222), Sym(140), Sym(141), Sym(142), Sym(223), Sym(224), Sym(168), Sym(225), Sym(169), Sym(193), Sym(195), Sym(194), Sym(186), Sym(241), Sym(196), Sym(200), Sym(201), Sym(202), Sym(197), Sym(198), Sym(199), Sym(204), Sym(203), Sym(205), Sym(226), Sym(227), Sym(188), Sym(189), Sym(187), Sym(192), Sym(190), Sym(191), Sym(166), Sym(221), Sym(220), Sym(183), Sym(185), Sym(184), Sym(182), Sym(218), Sym(217), Sym(219), Sym(229), Sym(209), Sym(207), Sym(206), Sym(208), Sym(228), Sym(167), Sym(212), Sym(211), Sym(210), Sym(149), Sym(150), Sym(152), Sym(153), Sym(242), Sym(243), Sym(244), Sym(151), Sym(175), Sym(176), Sym(245), Sym(246), Sym(247), Sym(248)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 170 => Some(5), 171 => Some(6), 172 => Some(7), 230 => Some(8), 231 => Some(9), 232 => Some(10), 233 => Some(11), 234 => Some(12), 174 => Some(13), 173 => Some(14), 162 => Some(15), 161 => Some(16), 165 => Some(17), 163 => Some(18), 164 => Some(19), 159 => Some(20), 160 => Some(21), 154 => Some(22), 155 => Some(23), 157 => Some(24), 235 => Some(25), 236 => Some(26), 237 => Some(27), 156 => Some(28), 158 => Some(29), 238 => Some(30), 239 => Some(31), 240 => Some(32), 180 => Some(33), 179 => Some(34), 178 => Some(35), 177 => Some(36), 181 => Some(37), 216 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 222 => Some(42), 140 => Some(43), 141 => Some(44), 142 => Some(45), 223 => Some(46), 224 => Some(47), 168 => Some(48), 225 => Some(49), 169 => Some(50), 193 => Some(51), 195 => Some(52), 194 => Some(53), 186 => Some(54), 241 => Some(55), 196 => Some(56), 200 => Some(57), 201 => Some(58), 202 => Some(59), 197 => Some(60), 198 => Some(61), 199 => Some(62), 204 => Some(63), 203 => Some(64), 205 => Some(65), 226 => Some(66), 227 => Some(67), 188 => Some(68), 189 => Some(69), 187 => Some(70), 192 => Some(71), 190 => Some(72), 191 => Some(73), 166 => Some(74), 221 => Some(75), 220 => Some(76), 183 => Some(77), 185 => Some(78), 184 => Some(79), 182 => Some(80), 218 => Some(81), 217 => Some(82), 219 => Some(83), 229 => Some(84), 209 => Some(85), 207 => Some(86), 206 => Some(87), 208 => Some(88), 228 => Some(89), 167 => Some(90), 212 => Some(91), 211 => Some(92), 210 => Some(93), 149 => Some(94), 150 => Some(95), 152 => Some(96), 153 => Some(97), 242 => Some(98), 243 => Some(99), 244 => Some(100), 151 => Some(101), 175 => Some(102), 176 => Some(103), 245 => Some(104), 246 => Some(105), 247 => Some(106), 248 => Some(107), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S36>>; 12],
    x: Extra<R<S36>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 12] = [Sym(136), Sym(288), Sym(133), Sym(135), Sym(134), Sym(289), Sym(290), Sym(291), Sym(137), Sym(138), Sym(139), Sym(292)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 288 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 289 => Some(5), 290 => Some(6), 291 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 292 => Some(11), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> R<S36> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S36>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl3 cl2 ov1 ov2 th1 th2 th3 th4 th5 b1 b2 twb tw tws twr twd fld fll rd1 c4 c4l c4d mid rd2 c3 c3l c3d din din2 dri shu shd dwl wa1 wa2 wa3 she bk1 bk2 bk3 scr scd dia dim dir sha ge0 ge1 ge2 ge3 hub pen bob bol ch wgt wgl glo glb glg pie pil tub tu2 tu3 piv lens lmp lmg flo wal cop coh cod ver roo rod rot pip pst coc cor cob olm olg but bud wtr gr grl pth pts c1 c1l c1d gr2 snb sns
    d: [JC<Arr<Arr<f64>>>; 104],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 104] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(171), Sym(170), Sym(172), Sym(173), Sym(174), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(162), Sym(161), Sym(165), Sym(163), Sym(164), Sym(159), Sym(160), Sym(154), Sym(155), Sym(157), Sym(235), Sym(236), Sym(237), Sym(156), Sym(158), Sym(238), Sym(239), Sym(240), Sym(180), Sym(179), Sym(178), Sym(177), Sym(181), Sym(216), Sym(213), Sym(214), Sym(215), Sym(222), Sym(140), Sym(141), Sym(142), Sym(223), Sym(224), Sym(168), Sym(225), Sym(169), Sym(193), Sym(195), Sym(194), Sym(186), Sym(241), Sym(196), Sym(200), Sym(201), Sym(202), Sym(197), Sym(198), Sym(199), Sym(204), Sym(203), Sym(205), Sym(226), Sym(227), Sym(188), Sym(189), Sym(187), Sym(192), Sym(190), Sym(191), Sym(166), Sym(221), Sym(220), Sym(183), Sym(185), Sym(184), Sym(182), Sym(218), Sym(217), Sym(219), Sym(229), Sym(209), Sym(207), Sym(206), Sym(208), Sym(228), Sym(167), Sym(212), Sym(211), Sym(210), Sym(149), Sym(150), Sym(152), Sym(153), Sym(242), Sym(243), Sym(244), Sym(151), Sym(175), Sym(176)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 171 => Some(5), 170 => Some(6), 172 => Some(7), 173 => Some(8), 174 => Some(9), 230 => Some(10), 231 => Some(11), 232 => Some(12), 233 => Some(13), 234 => Some(14), 162 => Some(15), 161 => Some(16), 165 => Some(17), 163 => Some(18), 164 => Some(19), 159 => Some(20), 160 => Some(21), 154 => Some(22), 155 => Some(23), 157 => Some(24), 235 => Some(25), 236 => Some(26), 237 => Some(27), 156 => Some(28), 158 => Some(29), 238 => Some(30), 239 => Some(31), 240 => Some(32), 180 => Some(33), 179 => Some(34), 178 => Some(35), 177 => Some(36), 181 => Some(37), 216 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 222 => Some(42), 140 => Some(43), 141 => Some(44), 142 => Some(45), 223 => Some(46), 224 => Some(47), 168 => Some(48), 225 => Some(49), 169 => Some(50), 193 => Some(51), 195 => Some(52), 194 => Some(53), 186 => Some(54), 241 => Some(55), 196 => Some(56), 200 => Some(57), 201 => Some(58), 202 => Some(59), 197 => Some(60), 198 => Some(61), 199 => Some(62), 204 => Some(63), 203 => Some(64), 205 => Some(65), 226 => Some(66), 227 => Some(67), 188 => Some(68), 189 => Some(69), 187 => Some(70), 192 => Some(71), 190 => Some(72), 191 => Some(73), 166 => Some(74), 221 => Some(75), 220 => Some(76), 183 => Some(77), 185 => Some(78), 184 => Some(79), 182 => Some(80), 218 => Some(81), 217 => Some(82), 219 => Some(83), 229 => Some(84), 209 => Some(85), 207 => Some(86), 206 => Some(87), 208 => Some(88), 228 => Some(89), 167 => Some(90), 212 => Some(91), 211 => Some(92), 210 => Some(93), 149 => Some(94), 150 => Some(95), 152 => Some(96), 153 => Some(97), 242 => Some(98), 243 => Some(99), 244 => Some(100), 151 => Some(101), 175 => Some(102), 176 => Some(103), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<R<S38>>,
    _6_: JC<R<S39>>,
    _7_: JC<R<S40>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S38 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S39 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S40 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S41 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<Sym>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S42 {
    /// r g t y
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 4] = [Sym(116), Sym(105), Sym(118), Sym(123)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 116 => Some(0), 105 => Some(1), 118 => Some(2), 123 => Some(3), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> f64 { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 twb tw tws twr twd fld fll rd1 c4 c4l c4d mid rd2 c3 c3l c3d din din2 dri shu shd dwl wa1 wa2 wa3 she bk1 bk2 bk3 scr scd dia dim dir sha ge0 ge1 ge2 ge3 hub pen bob bol ch wgt wgl glo glb glg pie pil tub tu2 tu3 piv lens lmp lmg flo wal cop coh cod ver roo rod rot pip pst coc cor cob olm olg but bud wtr gr grl pth pts c1 c1l c1d gr2 snb sns
    d: [JC<R<S46>>; 104],
    x: Extra<R<S46>>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S43: [Sym; 104] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(170), Sym(171), Sym(172), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(174), Sym(173), Sym(162), Sym(161), Sym(165), Sym(163), Sym(164), Sym(159), Sym(160), Sym(154), Sym(155), Sym(157), Sym(235), Sym(236), Sym(237), Sym(156), Sym(158), Sym(238), Sym(239), Sym(240), Sym(180), Sym(179), Sym(178), Sym(177), Sym(181), Sym(216), Sym(213), Sym(214), Sym(215), Sym(222), Sym(140), Sym(141), Sym(142), Sym(223), Sym(224), Sym(168), Sym(225), Sym(169), Sym(193), Sym(195), Sym(194), Sym(186), Sym(241), Sym(196), Sym(200), Sym(201), Sym(202), Sym(197), Sym(198), Sym(199), Sym(204), Sym(203), Sym(205), Sym(226), Sym(227), Sym(188), Sym(189), Sym(187), Sym(192), Sym(190), Sym(191), Sym(166), Sym(221), Sym(220), Sym(183), Sym(185), Sym(184), Sym(182), Sym(218), Sym(217), Sym(219), Sym(229), Sym(209), Sym(207), Sym(206), Sym(208), Sym(228), Sym(167), Sym(212), Sym(211), Sym(210), Sym(149), Sym(150), Sym(152), Sym(153), Sym(242), Sym(243), Sym(244), Sym(151), Sym(175), Sym(176)];
#[inline] fn K_S43_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 170 => Some(5), 171 => Some(6), 172 => Some(7), 230 => Some(8), 231 => Some(9), 232 => Some(10), 233 => Some(11), 234 => Some(12), 174 => Some(13), 173 => Some(14), 162 => Some(15), 161 => Some(16), 165 => Some(17), 163 => Some(18), 164 => Some(19), 159 => Some(20), 160 => Some(21), 154 => Some(22), 155 => Some(23), 157 => Some(24), 235 => Some(25), 236 => Some(26), 237 => Some(27), 156 => Some(28), 158 => Some(29), 238 => Some(30), 239 => Some(31), 240 => Some(32), 180 => Some(33), 179 => Some(34), 178 => Some(35), 177 => Some(36), 181 => Some(37), 216 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 222 => Some(42), 140 => Some(43), 141 => Some(44), 142 => Some(45), 223 => Some(46), 224 => Some(47), 168 => Some(48), 225 => Some(49), 169 => Some(50), 193 => Some(51), 195 => Some(52), 194 => Some(53), 186 => Some(54), 241 => Some(55), 196 => Some(56), 200 => Some(57), 201 => Some(58), 202 => Some(59), 197 => Some(60), 198 => Some(61), 199 => Some(62), 204 => Some(63), 203 => Some(64), 205 => Some(65), 226 => Some(66), 227 => Some(67), 188 => Some(68), 189 => Some(69), 187 => Some(70), 192 => Some(71), 190 => Some(72), 191 => Some(73), 166 => Some(74), 221 => Some(75), 220 => Some(76), 183 => Some(77), 185 => Some(78), 184 => Some(79), 182 => Some(80), 218 => Some(81), 217 => Some(82), 219 => Some(83), 229 => Some(84), 209 => Some(85), 207 => Some(86), 206 => Some(87), 208 => Some(88), 228 => Some(89), 167 => Some(90), 212 => Some(91), 211 => Some(92), 210 => Some(93), 149 => Some(94), 150 => Some(95), 152 => Some(96), 153 => Some(97), 242 => Some(98), 243 => Some(99), 244 => Some(100), 151 => Some(101), 175 => Some(102), 176 => Some(103), _ => None } }
impl S43 {
    fn dg(&self, k: Sym) -> R<S46> { match K_S43_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S46>) { match K_S43_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S44 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 twb tw tws twr twd fld fll rd1 c4 c4l c4d mid rd2 c3 c3l c3d din din2 dri shu shd dwl wa1 wa2 wa3 she bk1 bk2 bk3 scr scd dia dim dir sha ge0 ge1 ge2 ge3 hub pen bob bol ch wgt wgl glo glb glg pie pil tub tu2 tu3 piv lens lmp lmg flo wal cop coh cod ver roo rod rot pip pst coc cor cob olm olg but bud wtr gr grl pth pts c1 c1l c1d gr2 snb sns
    d: [Cell<f64>; 104],
    x: Extra<f64>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 104] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(170), Sym(171), Sym(172), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(174), Sym(173), Sym(162), Sym(161), Sym(165), Sym(163), Sym(164), Sym(159), Sym(160), Sym(154), Sym(155), Sym(157), Sym(235), Sym(236), Sym(237), Sym(156), Sym(158), Sym(238), Sym(239), Sym(240), Sym(180), Sym(179), Sym(178), Sym(177), Sym(181), Sym(216), Sym(213), Sym(214), Sym(215), Sym(222), Sym(140), Sym(141), Sym(142), Sym(223), Sym(224), Sym(168), Sym(225), Sym(169), Sym(193), Sym(195), Sym(194), Sym(186), Sym(241), Sym(196), Sym(200), Sym(201), Sym(202), Sym(197), Sym(198), Sym(199), Sym(204), Sym(203), Sym(205), Sym(226), Sym(227), Sym(188), Sym(189), Sym(187), Sym(192), Sym(190), Sym(191), Sym(166), Sym(221), Sym(220), Sym(183), Sym(185), Sym(184), Sym(182), Sym(218), Sym(217), Sym(219), Sym(229), Sym(209), Sym(207), Sym(206), Sym(208), Sym(228), Sym(167), Sym(212), Sym(211), Sym(210), Sym(149), Sym(150), Sym(152), Sym(153), Sym(242), Sym(243), Sym(244), Sym(151), Sym(175), Sym(176)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 170 => Some(5), 171 => Some(6), 172 => Some(7), 230 => Some(8), 231 => Some(9), 232 => Some(10), 233 => Some(11), 234 => Some(12), 174 => Some(13), 173 => Some(14), 162 => Some(15), 161 => Some(16), 165 => Some(17), 163 => Some(18), 164 => Some(19), 159 => Some(20), 160 => Some(21), 154 => Some(22), 155 => Some(23), 157 => Some(24), 235 => Some(25), 236 => Some(26), 237 => Some(27), 156 => Some(28), 158 => Some(29), 238 => Some(30), 239 => Some(31), 240 => Some(32), 180 => Some(33), 179 => Some(34), 178 => Some(35), 177 => Some(36), 181 => Some(37), 216 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 222 => Some(42), 140 => Some(43), 141 => Some(44), 142 => Some(45), 223 => Some(46), 224 => Some(47), 168 => Some(48), 225 => Some(49), 169 => Some(50), 193 => Some(51), 195 => Some(52), 194 => Some(53), 186 => Some(54), 241 => Some(55), 196 => Some(56), 200 => Some(57), 201 => Some(58), 202 => Some(59), 197 => Some(60), 198 => Some(61), 199 => Some(62), 204 => Some(63), 203 => Some(64), 205 => Some(65), 226 => Some(66), 227 => Some(67), 188 => Some(68), 189 => Some(69), 187 => Some(70), 192 => Some(71), 190 => Some(72), 191 => Some(73), 166 => Some(74), 221 => Some(75), 220 => Some(76), 183 => Some(77), 185 => Some(78), 184 => Some(79), 182 => Some(80), 218 => Some(81), 217 => Some(82), 219 => Some(83), 229 => Some(84), 209 => Some(85), 207 => Some(86), 206 => Some(87), 208 => Some(88), 228 => Some(89), 167 => Some(90), 212 => Some(91), 211 => Some(92), 210 => Some(93), 149 => Some(94), 150 => Some(95), 152 => Some(96), 153 => Some(97), 242 => Some(98), 243 => Some(99), 244 => Some(100), 151 => Some(101), 175 => Some(102), 176 => Some(103), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> f64 { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// b1 b2 twb tw tws twr twd fld fll rd1 c4 c4l c4d mid rd2 c3 c3l c3d gr grl pth pts c1 c1l c1d gr2 but bud wtr olm olg
    d: [Cell<f64>; 31],
    x: Extra<f64>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 31] = [Sym(162), Sym(161), Sym(165), Sym(163), Sym(164), Sym(159), Sym(160), Sym(154), Sym(155), Sym(157), Sym(235), Sym(236), Sym(237), Sym(156), Sym(158), Sym(238), Sym(239), Sym(240), Sym(149), Sym(150), Sym(152), Sym(153), Sym(242), Sym(243), Sym(244), Sym(151), Sym(212), Sym(211), Sym(210), Sym(228), Sym(167)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 162 => Some(0), 161 => Some(1), 165 => Some(2), 163 => Some(3), 164 => Some(4), 159 => Some(5), 160 => Some(6), 154 => Some(7), 155 => Some(8), 157 => Some(9), 235 => Some(10), 236 => Some(11), 237 => Some(12), 156 => Some(13), 158 => Some(14), 238 => Some(15), 239 => Some(16), 240 => Some(17), 149 => Some(18), 150 => Some(19), 152 => Some(20), 153 => Some(21), 242 => Some(22), 243 => Some(23), 244 => Some(24), 151 => Some(25), 212 => Some(26), 211 => Some(27), 210 => Some(28), 228 => Some(29), 167 => Some(30), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> f64 { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<Sym>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S47 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S48>>>; 12],
    x: Extra<Arr<R<S48>>>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 12] = [Sym(136), Sym(290), Sym(289), Sym(288), Sym(291), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(292), Sym(134)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 290 => Some(1), 289 => Some(2), 288 => Some(3), 291 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 292 => Some(10), 134 => Some(11), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> Arr<R<S48>> { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S48>>) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    /// s g b k m c1 c2 c3 c4 c5
    d: [JC<Arr<f64>>; 10],
    x: Extra<Arr<f64>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), o_: Ld::ld(r) } } }
static K_S48: [Sym; 10] = [Sym(117), Sym(105), Sym(100), Sym(109), Sym(111), Sym(242), Sym(314), Sym(238), Sym(235), Sym(315)];
#[inline] fn K_S48_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 109 => Some(3), 111 => Some(4), 242 => Some(5), 314 => Some(6), 238 => Some(7), 235 => Some(8), 315 => Some(9), _ => None } }
impl S48 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S48_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S48_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S49 {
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
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S50 {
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
    en_: JC<Arr<R<S51>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S51 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S52 {
    /// r w b
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S52: [Sym; 3] = [Sym(116), Sym(121), Sym(100)];
#[inline] fn K_S52_(k: Sym) -> Option<usize> { match k.0 { 116 => Some(0), 121 => Some(1), 100 => Some(2), _ => None } }
impl S52 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S52_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S52_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S53 {
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 {  } } }
pub struct S54 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    noNight_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
    night_: Cell<bool>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), noNight_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r), night_: Ld::ld(r) } } }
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
    g_SIN8_166: Ta<i16>,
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
    g_SC_5742: R<S47>,
    g_OPEN_5744: Arr<f64>,
    g_LGR_5745: Arr<[f64; 3]>,
    g_LDO_5746: Arr<[f64; 3]>,
    g_LOUT_5747: Arr<[f64; 3]>,
    g_WET_5748: R<S31>,
    g_PAP_5750: R<S43>,
    g_pal_5752: R<S35>,
    g_DEP_5754: R<S44>,
    g_TOPY_5767: Ta<f32>,
    g_DRY_5768: JC<Ta<u8>>,
    g_CYP_5773: Arr<R<S41>>,
    g_HSE_5774: Arr<[f64; 4]>,
    g_HSF_5775: Arr<[f64; 4]>,
    g_GX_5787: [f64; 2],
    g_GST_5793: Arr<[f64; 2]>,
    g_COCK_5795: Arr<Arr<Sym>>,
    g_OVC_5798: NMap<Arr<[f64; 4]>>,
    g_OV0_5799: [f64; 4],
    g_OVP_5800: Arr<Arr<f64>>,
    g_CLOUDS_5802: Arr<R<S37>>,
    g_RR0_5803: [f64; 3],
    g_SKR_5804: JC<Ta<f32>>,
    g_SKA_5805: JC<Ta<f32>>,
    g_SKK_5806: Cell<i64>,
    g_EDGE__5809: JC<Arr<[f64; 2]>>,
    g_LGE_5810: Arr<[f64; 2]>,
    g_SKYM_5812: JC<Ta<u8>>,
    g_CAP_5813: JC<Ta<u8>>,
    g_LITC_5814: JC<Ta<f32>>,
    g_GND_5815: JC<Ta<u8>>,
    g_LMG_5816: JC<Ta<f32>>,
    g_LMD_5817: JC<Ta<f32>>,
    g_FGA_5818: Ta<f32>,
    g_FGS_5819: Ta<f32>,
    g_S_DAY_5820: Cell<f64>,
    g_ICE_5821: [f64; 3],
    g_TW1_5822: [f64; 3],
    g_TW2_5823: [f64; 3],
    g_WHT_5824: [f64; 3],
    g_STC_5825: [f64; 3],
    g_NSL_5826: [f64; 3],
    g_WLL_5827: [f64; 3],
    g_GOLD_5828: [f64; 3],
    g_RBC_5829: Arr<[f64; 3]>,
    g_FOGA_5830: R<S45>,
    g_SHT_5837: Ta<f32>,
    g_STL_5840: JC<Arr<[f64; 4]>>,
    g_MWC_5842: [f64; 3],
    g_FLA_5845: Arr<[f64; 4]>,
    g_SKYMASK_5846: Ta<u8>,
    g_TWN_5849: Arr<[f64; 2]>,
    g_PUD_5857: Arr<[f64; 3]>,
    g_SPT_5870: Arr<[f64; 4]>,
    g_ICX_5875: Arr<[f64; 2]>,
    g_def_5982: R<S19>,
    g_names_5983: Arr<Sym>,
    g_M_5985: R<S29>,
    g_D_5986: Ta<f32>,
    g_DN_5987: Ta<f32>,
    g_LUT_5991: Ta<f32>,
    g_RIM_5992: Ta<f32>,
    g_SNO_5993: Ta<f32>,
    g_EM_5994: Ta<u8>,
    g_NS_5995: Ta<u8>,
    g_NC_5996: Ta<u8>,
    g_GM_5998: Ta<u8>,
    g_gkey_5999: Cell<f64>,
    g_PK9_6000: Ta<f64>,
    g_PQ9_6001: Ta<f64>,
    g_pkS_6002: JC<R<S8>>,
    g_pkH_6003: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "oldobservatory";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_SIN8_166: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_SC_5742: Ld::ld(r), g_OPEN_5744: Ld::ld(r), g_LGR_5745: Ld::ld(r), g_LDO_5746: Ld::ld(r), g_LOUT_5747: Ld::ld(r), g_WET_5748: Ld::ld(r), g_PAP_5750: Ld::ld(r), g_pal_5752: Ld::ld(r), g_DEP_5754: Ld::ld(r), g_TOPY_5767: Ld::ld(r), g_DRY_5768: Ld::ld(r), g_CYP_5773: Ld::ld(r), g_HSE_5774: Ld::ld(r), g_HSF_5775: Ld::ld(r), g_GX_5787: Ld::ld(r), g_GST_5793: Ld::ld(r), g_COCK_5795: Ld::ld(r), g_OVC_5798: Ld::ld(r), g_OV0_5799: Ld::ld(r), g_OVP_5800: Ld::ld(r), g_CLOUDS_5802: Ld::ld(r), g_RR0_5803: Ld::ld(r), g_SKR_5804: Ld::ld(r), g_SKA_5805: Ld::ld(r), g_SKK_5806: Ld::ld(r), g_EDGE__5809: Ld::ld(r), g_LGE_5810: Ld::ld(r), g_SKYM_5812: Ld::ld(r), g_CAP_5813: Ld::ld(r), g_LITC_5814: Ld::ld(r), g_GND_5815: Ld::ld(r), g_LMG_5816: Ld::ld(r), g_LMD_5817: Ld::ld(r), g_FGA_5818: Ld::ld(r), g_FGS_5819: Ld::ld(r), g_S_DAY_5820: Ld::ld(r), g_ICE_5821: Ld::ld(r), g_TW1_5822: Ld::ld(r), g_TW2_5823: Ld::ld(r), g_WHT_5824: Ld::ld(r), g_STC_5825: Ld::ld(r), g_NSL_5826: Ld::ld(r), g_WLL_5827: Ld::ld(r), g_GOLD_5828: Ld::ld(r), g_RBC_5829: Ld::ld(r), g_FOGA_5830: Ld::ld(r), g_SHT_5837: Ld::ld(r), g_STL_5840: Ld::ld(r), g_MWC_5842: Ld::ld(r), g_FLA_5845: Ld::ld(r), g_SKYMASK_5846: Ld::ld(r), g_TWN_5849: Ld::ld(r), g_PUD_5857: Ld::ld(r), g_SPT_5870: Ld::ld(r), g_ICX_5875: Ld::ld(r), g_def_5982: Ld::ld(r), g_names_5983: Ld::ld(r), g_M_5985: Ld::ld(r), g_D_5986: Ld::ld(r), g_DN_5987: Ld::ld(r), g_LUT_5991: Ld::ld(r), g_RIM_5992: Ld::ld(r), g_SNO_5993: Ld::ld(r), g_EM_5994: Ld::ld(r), g_NS_5995: Ld::ld(r), g_NC_5996: Ld::ld(r), g_GM_5998: Ld::ld(r), g_gkey_5999: Ld::ld(r), g_PK9_6000: Ld::ld(r), g_PQ9_6001: Ld::ld(r), g_pkS_6002: Ld::ld(r), g_pkH_6003: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1073(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7901: i64 = 0;
        let mut k_3_7902: i64 = 0;
        let mut k_4_7903: i64 = 0;
        let mut i_2_7904: i64 = 0;
        let mut i_3_7905: i64 = 0;
        let mut i_4_7906: i64 = 0;
        let mut p_2_7911: i64 = 0;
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
        i_2_7904 = 0;;
        'l2: while (i_2_7904 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7904 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7904 = i_2_7904 + 1;
        }
        i_3_7905 = 0;;
        'l3: while (i_3_7905 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7905 = i_3_7905 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7906 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7906 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7906 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7906; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7906, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7906, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7901 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7906; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7901) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7902 = (H_3761.geti(i_4_7906) - p_3765);;
                    k_4_7903 = (if (k_3_7902 < (-1)) { 0 } else { (if (k_3_7902 < 0) { 1 } else { (if (k_3_7902 == 0) { 2 } else { (if (k_3_7902 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7911 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7906; let t6 = self.f_sym_594((4096 + (((p_2_7911 * 5) + k_4_7903) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6755: Arr<f64> = <Arr<f64>>::u();
        c_2_6755 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6755.get(0));
        g_341 = self.f_lin_9(c_2_6755.get(1));
        b_342 = self.f_lin_9(c_2_6755.get(2));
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
        let mut l_2_6756: f64 = f64::NAN;
        let mut m_2_6757: f64 = f64::NAN;
        let mut s_2_6758: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6756 = ((l_347 * l_347) * l_347);;
        m_2_6757 = ((m_348 * m_348) * m_348);;
        s_2_6758 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6756) - (3.3077115913 * m_2_6757)) + (0.2309699292 * s_2_6758))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6756) + (2.6097574011 * m_2_6757)) - (0.3413193965 * s_2_6758))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6756) - (0.7034186147 * m_2_6757)) + (1.707614701 * s_2_6758))) as f64)]);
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

    fn f_gy_949_0(&self, x_5933: i64) -> f64 {
        return (if (x_5933 < 48) { (58.0 + (((48 - x_5933) as f64) * 0.05)) } else { 58.0 });
    }

    fn f_roofY_948_0(&self, x_5932: i64) -> f64 {
        return (if (x_5932 < 82) { (38.0 - (((x_5932 - 46) as f64) * 0.54)) } else { (38.0 - (((118 - x_5932) as f64) * 0.54)) });
    }

    fn f_TOPS_950(&self) {
        let l_g_TOPY_5767 = self.g_TOPY_5767.sl();
        let mut x_5934: i64 = 0;
        let mut y_5935: f64 = f64::NAN;
        let mut d_5936: i64 = 0;
        let mut y_2_8886: i64 = 0;
        self.g_DRY_5768.set(Ta::<u8>::new(((128 * 64) as f64)));;
        x_5934 = 0;;
        'l1: while (x_5934 < 128) {
            d_5936 = (x_5934 - 82);;
            y_5935 = self.f_gy_949_0(x_5934);;
            if ((x_5934 > 45) && (x_5934 < 119)) {
                y_5935 = (if ((d_5936.abs() as f64) <= (23.0 + 1.4)) { (26.0 - m::sqrt((0.max((596 - (d_5936 * d_5936))) as f64))) } else { (i64f(m::round(self.f_roofY_948_0(x_5934))) as f64) });;
            }
            l_g_TOPY_5767.set(x_5934, y_5935);;
            y_2_8886 = 0;;
            'l2: while (y_2_8886 < 57) {
                if (((x_5934 > 49) && (x_5934 < 114)) && (y_2_8886 > 37)) {
                    self.g_DRY_5768.r().seti(((y_2_8886 * 128) + x_5934), 1);;
                } else {
                    if ((y_2_8886 < 38) && (if (y_2_8886 >= 26) { (d_5936.abs() < 22) } else { (((d_5936 * d_5936) + ((y_2_8886 - 26) * (y_2_8886 - 26))) < 484) })) {
                        self.g_DRY_5768.r().seti(((y_2_8886 * 128) + x_5934), 2);;
                    } else {
                        if ((((x_5934 > 48) && (x_5934 < 115)) && ((y_2_8886 as f64) > (self.f_roofY_948_0(x_5934) + 1.5))) && (y_2_8886 < 40)) {
                            self.g_DRY_5768.r().seti(((y_2_8886 * 128) + x_5934), 1);;
                        }
                    }
                }
                y_2_8886 = y_2_8886 + 1;
            }
            x_5934 = x_5934 + 1;
        }
    }

    fn f_zs_616_0(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8085: i64 = 0;
        let mut y_2_8086: i64 = 0;
        x_2_8085 = x_4141;;
        y_2_8086 = y_4142;;
        if ((((x_2_8085 < 0) || (y_2_8086 < 0)) || (x_2_8085 >= 128)) || (y_2_8086 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8086 * 136) + x_2_8085) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = x_4145;;
        y_2_8088 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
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

    fn f_zr_617_1(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = i64f(m::round(x_4145));;
        y_2_8088 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = i64f(m::round(x_4145));;
        y_2_8088 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_HOUSES_953(&self, L_5958: &Arr<[f64; 4]>, M_5959: &R<S29>, a_5960: f64, b_5961: f64) {
        L_5958.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut h_5962: [f64; 4] = b0_; let mut n_5963: i64 = b1_;         let mut i_5964: i64 = 0;
        self.f_zr_617_1(h_5962[0], h_5962[1], h_5962[2], h_5962[3], (if ((n_5963 % 2) != 0) { b_5961 } else { a_5960 }));
        i_5964 = 0;;
        'l1: while (i_5964 < 2) {
            self.f_zr_617_2(((h_5962[0] - 1.0) + (i_5964 as f64)), ((h_5962[1] - 1.0) - (i_5964 as f64)), m::max(1.0, ((h_5962[2] + 2.0) - ((2 * i_5964) as f64))), 1, (if (i_5964 != 0) { M_5959.d[15].get() } else { M_5959.d[16].get() }));
            i_5964 = i_5964 + 1;
        }
 });
    }

    fn f_zr_617_3(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = x_4145;;
        y_2_8088 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_4(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = i64f(m::round(x_4145));;
        y_2_8088 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = i64f(m::round(x_4145));;
        y_2_8088 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zs_616_1(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8085: i64 = 0;
        let mut y_2_8086: i64 = 0;
        x_2_8085 = i64f(m::floor(x_4141));;
        y_2_8086 = i64f(m::floor(y_4142));;
        if ((((x_2_8085 < 0) || (y_2_8086 < 0)) || (x_2_8085 >= 128)) || (y_2_8086 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8086 * 136) + x_2_8085) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_ze_618_0(&self, cx_4152: i64, cy_4153: f64, rx_4154: f64, ry_4155: f64, m_4156: f64) {
        let mut y_4157: i64 = 0;
        let mut x_4158: i64 = 0;
        let mut a_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        y_4157 = i64f(m::floor((cy_4153 - ry_4155)));
        'l1: while ((y_4157 as f64) <= ((cy_4153 + ry_4155) + 1.0)) {
            x_4158 = i64f(m::floor(((cx_4152 as f64) - rx_4154)));
            'l2: while ((x_4158 as f64) <= (((cx_4152 as f64) + rx_4154) + 1.0)) {
                a_4159 = (((x_4158 - cx_4152) as f64) / (rx_4154 + 0.3));
                b_4160 = (((y_4157 as f64) - cy_4153) / (ry_4155 + 0.3));
                if (((a_4159 * a_4159) + (b_4160 * b_4160)) <= 1.0) {
                    self.f_zs_616_0(x_4158, y_4157, m_4156);
                }
                x_4158 = x_4158 + 1;
            }
            y_4157 = y_4157 + 1;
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
        let mut i_2_8093: i64 = 0;
        let mut i_3_8094: i64 = 0;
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
            i_2_8093 = 0;;
            'l3: while (i_2_8093 < n_4166) {
                a_4169 = p_4161.get(i_2_8093);;
                b_4170 = p_4161.getf((((i_2_8093 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_8093 = i_2_8093 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8094 = 0;;
            'l4: while ((i_3_8094 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8094) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8094 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8094 = (i_3_8094 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_BUILD_955(&self, M_5965: &R<S29>) {
        let mut x_5966: i64 = 0;
        let mut y_5967: i64 = 0;
        let mut i_5968: i64 = 0;
        let mut x_2_8894: i64 = 0;
        let mut x_3_8895: i64 = 0;
        let mut x_4_8896: i64 = 0;
        let mut y_3_8898: i64 = 0;
        let mut y_4_8899: i64 = 0;
        let mut y_5_8900: i64 = 0;
        if !self.g_DRY_5768.get().some() {
            self.f_TOPS_950();
        }
        self.f_zr_617_0(0, 0, 128, 64.0, M_5965.d[4].get());
        self.f_zh_622(956, M_5965.d[18].get(), f64::NAN);
        self.f_zh_622(957, M_5965.d[17].get(), f64::NAN);
        self.f_HOUSES_953(&self.g_HSE_5774, &M_5965, M_5965.d[21].get(), M_5965.d[20].get());
        self.f_zr_617_3(10, 38, 3, 12, M_5965.d[19].get());
        self.f_zr_617_3(12, 38, 1, 12, M_5965.d[20].get());
        i_5968 = 0;;
        'l1: while (i_5968 < 6) {
            self.f_zr_617_3((11 - (i32i(i_5968) >> (2 & 31))), (32 + i_5968), (1 + (2 * (i32i(i_5968) >> (2 & 31)))), 1, M_5965.d[15].get());
            i_5968 = i_5968 + 1;
        }
        self.f_zr_617_3(9, 37, 5, 1, M_5965.d[16].get());
        self.f_zs_616_0(11, 40, M_5965.d[16].get());
        self.f_HOUSES_953(&self.g_HSF_5775, &M_5965, M_5965.d[19].get(), M_5965.d[20].get());
        self.f_zh_622(958, M_5965.d[10].get(), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[0.0, 53.0, 6.0], [3.0, 55.0, 9.0], [15.0, 53.0, 5.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5973: [f64; 3] = b0_;         self.f_zr_617_2(r_5973[0], r_5973[1], r_5973[2], 1, M_5965.d[11].get());
 });
        (Arr::<[f64; 3]>::of(vec![[4.0, 51.0, 10.0], [12.0, 52.0, 9.0], [19.0, 53.0, 6.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5974: [f64; 3] = b0_;         self.f_zr_617_2(r_5974[0], r_5974[1], r_5974[2], 1, M_5965.d[13].get());
 });
        self.f_zh_622(961, M_5965.d[12].get(), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[22.0, 54.0, 4.0], [23.0, 55.0, 5.0], [26.0, 56.0, 6.0], [29.0, 57.0, 7.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5976: [f64; 3] = b0_;         self.f_zr_617_2(r_5976[0], r_5976[1], r_5976[2], 1, M_5965.d[14].get());
 });
        x_5966 = 0;;
        'l2: while (x_5966 < 128) {
            y_5967 = i64f(m::round(self.f_gy_949_0(x_5966)));;
            self.f_zr_617_3(x_5966, y_5967, 1, (64 - y_5967), M_5965.d[5].get());
            x_5966 = x_5966 + 1;
        }
        x_2_8894 = 34;;
        'l3: while (x_2_8894 < 50) {
            y_3_8898 = i64f(m::round(self.f_gy_949_0(x_2_8894)));;
            self.f_zr_617_3(x_2_8894, y_3_8898, 1, 1, M_5965.d[8].get());
            if (x_2_8894 < 46) {
                self.f_zs_616_0(x_2_8894, (y_3_8898 + 1), M_5965.d[8].get());
            }
            if ((x_2_8894 % 5) == 2) {
                self.f_zs_616_0(x_2_8894, y_3_8898, M_5965.d[9].get());
            }
            x_2_8894 = x_2_8894 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[4.0, 62.0, 8.0], [17.0, 61.0, 6.0], [52.0, 60.0, 9.0], [70.0, 61.0, 7.0], [92.0, 60.0, 10.0], [108.0, 61.0, 6.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5977: [f64; 3] = b0_;         self.f_zr_617_2(r_5977[0], r_5977[1], r_5977[2], 1, M_5965.d[6].get());
 });
        self.f_zh_622(964, M_5965.d[7].get(), f64::NAN);
        self.f_zr_617_3(50, 37, 12, 20, M_5965.d[69].get());
        self.f_zr_617_3(62, 37, 44, 20, M_5965.d[70].get());
        self.f_zr_617_3(106, 37, 8, 20, M_5965.d[71].get());
        self.f_zr_617_3(60, 26, 45, 11, M_5965.d[72].get());
        x_3_8895 = 46;;
        'l4: while (x_3_8895 < 60) {
            y_4_8899 = i64f(m::round(self.f_roofY_948_0(x_3_8895)));;
            self.f_zr_617_3(x_3_8895, y_4_8899, 1, (39 - y_4_8899), (if (((x_3_8895 + 1) % 4) == 0) { M_5965.d[73].get() } else { M_5965.d[74].get() }));
            self.f_zs_616_0(x_3_8895, y_4_8899, M_5965.d[75].get());
            x_3_8895 = x_3_8895 + 1;
        }
        x_4_8896 = 105;;
        'l5: while (x_4_8896 < 119) {
            y_5_8900 = i64f(m::round(self.f_roofY_948_0(x_4_8896)));;
            self.f_zr_617_3(x_4_8896, y_5_8900, 1, (39 - y_5_8900), (if (((x_4_8896 + 1) % 4) == 0) { M_5965.d[73].get() } else { M_5965.d[74].get() }));
            self.f_zs_616_0(x_4_8896, y_5_8900, M_5965.d[75].get());
            x_4_8896 = x_4_8896 + 1;
        }
        self.f_zr_617_3(48, 39, 2, 18, M_5965.d[76].get());
        self.f_zr_617_3(114, 39, 2, 18, M_5965.d[76].get());
        self.f_zr_617_3(48, 57, 68, 1, M_5965.d[76].get());
        self.f_zr_617_3(50, (57 - 1), 64, 1, M_5965.d[77].get());
        self.f_zr_617_3(58, 27, 2, 9, M_5965.d[76].get());
        self.f_zr_617_3(104, 27, 2, 9, M_5965.d[76].get());
        self.f_zr_617_3(58, 36, 48, 1, M_5965.d[77].get());
        self.f_zr_617_3(58, (36 + 1), 48, 1, M_5965.d[76].get());
        self.f_zr_617_3(61, 31, 13, 1, M_5965.d[78].get());
        self.f_zr_617_3(61, 35, 13, 1, M_5965.d[78].get());
        self.f_zr_617_3(73, 28, 1, 8, M_5965.d[78].get());
        (Arr::<R<S30>>::of(vec![R::new(S30 { _0_: Cell::new(61.0), _1_: Cell::new(29.0), _2_: Cell::new(Sym(140)) }), R::new(S30 { _0_: Cell::new(62.0), _1_: Cell::new(28.0), _2_: Cell::new(Sym(141)) }), R::new(S30 { _0_: Cell::new(63.0), _1_: Cell::new(29.0), _2_: Cell::new(Sym(142)) }), R::new(S30 { _0_: Cell::new(70.0), _1_: Cell::new(29.0), _2_: Cell::new(Sym(141)) }), R::new(S30 { _0_: Cell::new(71.0), _1_: Cell::new(28.0), _2_: Cell::new(Sym(140)) }), R::new(S30 { _0_: Cell::new(61.0), _1_: Cell::new(33.0), _2_: Cell::new(Sym(142)) }), R::new(S30 { _0_: Cell::new(62.0), _1_: Cell::new(32.0), _2_: Cell::new(Sym(140)) })])).for_each(|b0_: R<S30>, b1_: i64| { let mut b_5979: R<S30> = b0_;         self.f_zr_617_4(b_5979._0_.get(), b_5979._1_.get(), 1, (((if (b_5979._1_.get() < 31.0) { 31 } else { 35 }) as f64) - b_5979._1_.get()), M_5965.dg(b_5979._2_.get()));
 });
        (Arr::<[f64; 2]>::of(vec![[65.0, 29.0], [67.0, 29.0], [66.0, 27.0], [64.0, 33.0], [66.0, 33.0], [68.0, 33.0], [70.0, 33.0], [67.0, 31.6]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut s_5980: [f64; 2] = b0_; let mut i_5981: i64 = b1_;         if (i_5981 == 7) {
            return;
        }
        self.f_zr_617_5(s_5980[0], s_5980[1], 2, 2, M_5965.d[79].get());
        self.f_zs_616_1((s_5980[0] + 1.0), (s_5980[1] + 1.0), M_5965.d[80].get());
 });
        self.f_ze_618_0(98, 30.5, 4.6, 4.6, M_5965.d[25].get());
        self.f_ze_618_0(98, 30.5, 3.6, 3.6, M_5965.d[24].get());
        self.f_zs_616_0(98, 27, M_5965.d[81].get());
        self.f_zs_616_0(98, 34, M_5965.d[81].get());
        self.f_zr_617_3(94, 30, 1, 1, M_5965.d[81].get());
        self.f_zr_617_3(102, 30, 1, 1, M_5965.d[81].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[79.0, 29.0], [85.0, 29.0], [87.0, 36.0], [77.0, 36.0]]), M_5965.d[82].get());
        self.f_zr_617_3(79, 31, 1, 5, M_5965.d[83].get());
        self.f_zr_617_3(76, 35, 12, 1, M_5965.d[82].get());
        self.f_zr_617_3(65, 51, 1, 5, M_5965.d[52].get());
        self.f_zr_617_3(62, 55, 7, 1, M_5965.d[52].get());
        self.f_zr_617_3(63, 54, 5, 1, M_5965.d[52].get());
        self.f_zr_617_3(107, 38, 6, 1, M_5965.d[47].get());
        self.f_zr_617_3(61, 38, 1, 2, M_5965.d[47].get());
        self.f_zr_617_3(60, 40, 3, 1, M_5965.d[47].get());
        self.f_zr_617_3(60, 41, 3, 2, M_5965.d[22].get());
        self.f_zr_617_3(102, 38, 1, 2, M_5965.d[47].get());
        self.f_zr_617_3(101, 40, 3, 1, M_5965.d[47].get());
        self.f_zr_617_3(101, 41, 3, 2, M_5965.d[22].get());
        self.f_zr_617_3(74, 28, 3, 1, M_5965.d[47].get());
        self.f_zr_617_3(74, 29, 3, 2, M_5965.d[22].get());
        self.f_zr_617_3(45, 45, 3, 1, M_5965.d[84].get());
        self.f_zr_617_3(44, 46, 3, 1, M_5965.d[84].get());
        self.f_zr_617_3(44, 47, 3, 3, M_5965.d[23].get());
        self.f_zr_617_3(44, 50, 3, 1, M_5965.d[84].get());
        self.f_zr_617_3(45, 38, 2, 1, M_5965.d[85].get());
        self.f_zr_617_3(117, 38, 2, 1, M_5965.d[85].get());
        self.f_zr_617_3(118, 38, 1, 13, M_5965.d[85].get());
        self.f_zr_617_3(116, 53, 5, 5, M_5965.d[68].get());
        self.f_zr_617_3(116, 54, 5, 1, M_5965.d[67].get());
        self.f_zr_617_3(116, 57, 5, 1, M_5965.d[67].get());
        self.f_zr_617_3(52, 29, 1, 7, M_5965.d[65].get());
        self.f_zr_617_3(111, 27, 1, 8, M_5965.d[65].get());
    }

    fn f_anon_971(&self, S_6073: &R<S8>) {
        S_6073.rn_.set(Arr::<R<S25>>::of(vec![]));;
    }

    fn f_anon_972(&self, S_6073: &R<S8>) {
        S_6073.fk2_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_973(&self, S_6073: &R<S8>) {
        S_6073.hs_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_anon_974(&self, S_6073: &R<S8>) {
        S_6073.sp2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_975(&self, S_6073: &R<S8>) {
        S_6073.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_976(&self, S_6073: &R<S8>) {
        S_6073.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_977(&self, S_6073: &R<S8>) {
        S_6073.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_978(&self, S_6073: &R<S8>) {
        S_6073.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_979(&self, S_6073: &R<S8>) {
        S_6073.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_980(&self, S_6073: &R<S8>) {
        S_6073.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_981(&self, S_6073: &R<S8>) {
        S_6073.lf2_.set(Arr::<R<S28>>::of(vec![]));;
    }

    fn f_anon_982(&self, S_6073: &R<S8>) {
        S_6073.sl_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_AZT_992_0(&self, w_6123: f64, h_6124: i64, T_6125: i64) -> f64 {
        let mut u_6126: i64 = 0;
        if (w_6123 == 1.0) {
            return (0.95 * m::sin((((T_6125 as f64) * 0.21) - 1.2)));
        }
        if (w_6123 == 7.0) {
            return ((-0.85) + (0.22 * m::sin(((T_6125 as f64) * 0.24))));
        }
        if (w_6123 == 11.0) {
            return ((-0.95) + (0.1 * m::sin(((T_6125 as f64) * 0.3))));
        }
        if ((w_6123 == 3.0) || (w_6123 == 10.0)) {
            return (0.5 * (i64f(m::floor(((((T_6125 + 4) as f64) / 11.0) % 2.0))) as f64));
        }
        if (w_6123 == 4.0) {
            return (-0.35);
        }
        if !tr(self.g_OPEN_5744.getf(w_6123)) {
            return ((-0.2) + (0.4 * m::sin(((T_6125 as f64) * 0.14))));
        }
        if (h_6124 == 2) {
            u_6126 = ((T_6125 + 3) % 40);;
            return (((-0.98) + (0.06 * m::sin(((T_6125 as f64) * 0.5)))) + ((1.96 * self.f_smooth01_150((u_6126 as f64), 18.0, 25.0)) * (1.0 - self.f_smooth01_150((u_6126 as f64), 33.0, 40.0))));
        }
        if (h_6124 == 1) {
            return (-1.0 + (0.24 * m::sin((((T_6125 as f64) * 0.23) + 1.0))));
        }
        return ((-0.85) + (0.3 * m::sin((((T_6125 as f64) * 0.22) + 0.6))));
    }

    fn f_ELT_993_0(&self, az_6127: f64, h_6128: i64) -> f64 {
        return ((if (h_6128 == 1) { 0.36 } else { 0.52 }) + (0.75 * (1.0 - self.f_smooth01_150(m::abs(az_6127), 0.1, 0.85))));
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_970(&self, S_6073: &R<S8>) {
        let mut k_6074: R<S12> = <R<S12>>::u();
        let mut h_6075: i64 = 0;
        let mut w_6076: f64 = f64::NAN;
        let mut i_6077: i64 = 0;
        let mut r_6078: f64 = f64::NAN;
        let mut i_2_8955: i64 = 0;
        let mut i_3_8956: i64 = 0;
        let mut i_4_8957: i64 = 0;
        let mut i_5_8958: i64 = 0;
        let mut i_6_8959: i64 = 0;
        let mut r_3_8961: RngF = <RngF>::u();
        k_6074 = S_6073.k0_.get();
        h_6075 = (if (k_6074.el_.get() < (-0.08)) { 2 } else { (if (k_6074.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6076 = S_6073.wi_.get();
        S_6073.H_.set((h_6075 as f64));;
        S_6073.bg_.set(1000000000.0);;
        self.f_anon_971(&S_6073); self.f_anon_972(&S_6073); self.f_anon_973(&S_6073); self.f_anon_974(&S_6073); self.f_anon_975(&S_6073); self.f_anon_976(&S_6073); self.f_anon_977(&S_6073); self.f_anon_978(&S_6073); self.f_anon_979(&S_6073); self.f_anon_980(&S_6073); self.f_anon_981(&S_6073); self.f_anon_982(&S_6073);
        i_6077 = 0;;
        'l1: while (i_6077 < 12) {
            r_6078 = (if ((i_6077 as f64) == w_6076) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_6073.Ld_.r().push(r_6078);
            let _ = S_6073.Gd_.r().push(r_6078);
            let _ = S_6073.P_.r().push(r_6078);
            let _ = S_6073.G_.r().push(r_6078);
            i_6077 = i_6077 + 1;
        }
        S_6073.op_.set((self.g_OPEN_5744.getf(w_6076) + 1e-7));;
        {  let t0 = (self.f_AZT_992_0(w_6076, h_6075, 0) + 1e-7); S_6073.az_.set(t0); };
        {  let t1 = (if tr(self.g_OPEN_5744.getf(w_6076)) { self.f_ELT_993_0(S_6073.az_.get(), h_6075) } else { ((3.141592653589793 / 2.0) - 1e-7) }); S_6073.el_.set(t1); };
        S_6073.gp_.set((0.3 + 1e-7));;
        S_6073.gv_.set((0.9 + 1e-7));;
        S_6073.lg_.set((vg(&self.g_LGR_5745.atf(w_6076), h_6075) + 1e-7));;
        S_6073.ld_.set((vg(&self.g_LDO_5746.atf(w_6076), h_6075) + 1e-7));;
        S_6073.lo_.set((vg(&self.g_LOUT_5747.atf(w_6076), h_6075) + 1e-7));;
        S_6073.lf_.set((1e-7 - 1e-7));;
        S_6073.lfi_.set(0.0);;
        S_6073.lft_.set(2.2);;
        S_6073.fsh_.set(1e-7);;
        S_6073.tl_.set((((if ((h_6075 != 0) || (w_6076 == 4.0)) { 1 } else { 0 }) as f64) + 1e-7));;
        {  let t2 = {  let t3 = {  let t4 = 1e-7; S_6073.hlf_.set(t4); t4 }; S_6073.rnf_.set(t3); t3 }; S_6073.snf_.set(t2); };
        S_6073.rbt_.set((-1.0 - 1e-7));;
        S_6073.rbv_.set(1e-7);;
        S_6073.wet_.set(false);;
        S_6073.wd_.set(1e-7);;
        S_6073.sno_.set(1e-7);;
        S_6073.dsc_.set(Arr::<f64>::of(vec![(38.0 + 1e-7), (19.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        S_6073.ane_.set(1e-7);;
        S_6073.wc_.set(1e-7);;
        S_6073.bul_.set(((if (tr(self.g_WET_5748.dg(self.g_WXN_4055.getf(w_6076))) || (w_6076 == 4.0)) { 1.0 } else { 0.4 }) + 1e-7));;
        S_6073.gst_.set(1e-7);;
        S_6073.sn__.set((((if (w_6076 == 3.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6073.bx_.set(1e-7);;
        S_6073.bz_.set(1e-7);;
        S_6073.jog_.set(1e-7);;
        i_2_8955 = 0;;
        'l2: while (i_2_8955 < 2) {
            let _ = S_6073.sl_.r().push(R::new(S23 { t_: Cell::new(((7.5 + ((i_2_8955 * 11) as f64)) + 1e-7)), s_: Cell::new((-1.0 - 1e-7)), c_: Cell::new((1.0 - 1e-7)) }));
            i_2_8955 = i_2_8955 + 1;
        }
        i_3_8956 = 0;;
        'l3: while (i_3_8956 < 110) {
            let _ = S_6073.rn_.get().push({ let t5: f64 = self.f_rR_135_0((-20), 130); let t6: f64 = self.f_rR_135_0((-6), 64); let t7: bool = false; let t8: f64 = ((i_3_8956 % 3) as f64); let t9: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S25 { x_: Cell::new(t5), y_: Cell::new(t6), on_: Cell::new(t7), d_: Cell::new(t8), s_: Cell::new(t9) }) });
            i_3_8956 = i_3_8956 + 1;
        }
        i_4_8957 = 0;;
        'l4: while (i_4_8957 < 64) {
            let _ = S_6073.fk2_.get().push({ let t10: f64 = self.f_rR_135_0((-6), 130); let t11: f64 = self.f_rR_135_0((-4), 56); let t12: bool = ((w_6076 == 3.0) || ((w_6076 == 10.0) && ((i_4_8957 % 3) == 0))); let t13: f64 = self.f_rU_134(); let t14: f64 = self.f_rR_135_0(0, 6); R::new(S26 { x_: Cell::new(t10), y_: Cell::new(t11), on_: Cell::new(t12), d_: Cell::new(t13), ph_: Cell::new(t14) }) });
            i_4_8957 = i_4_8957 + 1;
        }
        i_5_8958 = 0;;
        'l5: while (i_5_8958 < 24) {
            let _ = S_6073.hs_.get().push({ let t15: f64 = self.f_rR_135_0(2, 126); let t16: f64 = self.f_rR_135_0((-60), 30); let t17: f64 = 74.001; let t18: f64 = 1.001; let t19: f64 = 0.0; let t20: bool = (w_6076 == 9.0); let t21: f64 = 1e-7; R::new(S27 { x_: Cell::new(t15), y_: Cell::new(t16), v_: Cell::new(t17), vx_: Cell::new(t18), b_: Cell::new(t19), on_: Cell::new(t20), w_: Cell::new(t21) }) });
            i_5_8958 = i_5_8958 + 1;
        }
        r_3_8961 = RngF::of(23.0);;
        i_6_8959 = 0;;
        'l6: while (i_6_8959 < 120) {
            let _ = S_6073.hp_.get().push([(i64f(m::floor((r_3_8961.clone().next() * 126.0))) as f64), r_3_8961.clone().next(), r_3_8961.clone().next()]);
            i_6_8959 = i_6_8959 + 1;
        }
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6751: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6752: Arr<f64> = <Arr<f64>>::u();
        a_2_6751 = self.f_C_1(&a_324);;
        b_2_6752 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6751.get(0) + ((b_2_6752.get(0) - a_2_6751.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6751.get(1) + ((b_2_6752.get(1) - a_2_6751.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6751.get(2) + ((b_2_6752.get(2) - a_2_6751.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S32>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S33> = <R<S33>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8136: i64 = 0;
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
        j_3_8136 = 0;;
        'l3: while (j_3_8136 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8136; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8136 = j_3_8136 + 1;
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

    fn f_palOf_639(&self, pal_4290: &R<S35>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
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
        let mut c_2_6753: Arr<f64> = <Arr<f64>>::u();
        c_2_6753 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6753.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6753.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6753.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_pI_615_0(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8126: i64 = 0;
        let mut i_3_8129: i64 = 0;
        d_4261 = self.g_DD_4030.r().getf(m_4256);
        x_4257 = 0;;
        'l1: while (x_4257 < 128) {
            h_4259 = self.g_CE_4049.at(e_4252).get((((i64f(m::floor(((x_4257 as f64) - off_4253))) % 192) + 192) % 192));;
            if (dir_4255 > 0) {
                y_4258 = 0.max(i64f(m::round((base_4254 - h_4259))));;
                'l2: while (y_4258 < 56) {
                    i_4260 = self.f_pI_615_0(x_4257, y_4258);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4260))) {
                        self.g_B_4029.r().set(i_4260, m_4256);;
                    }
                    y_4258 = y_4258 + 1;
                }
            } else {
                y_2_8126 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8126 >= 0) {
                    i_3_8129 = self.f_pI_615_0(x_4257, y_2_8126);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8129))) {
                        self.g_B_4029.r().set(i_3_8129, m_4256);;
                    }
                    y_2_8126 = y_2_8126 - 1;
                }
            }
            x_4257 = x_4257 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4269 + 2.0), y_4270], [(x_4269 + 9.0), y_4270], [(x_4269 + 5.0), (y_4270 + 11.0)], [(x_4269 + 10.0), (y_4270 + 11.0)], [(x_4269 - 3.0), (y_4270 + 31.0)], [(x_4269 + 1.0), (y_4270 + 17.0)], [(x_4269 - 4.0), (y_4270 + 17.0)]]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S29>, def_4265: &R<S19>) {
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(143), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[108].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[109].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[110].get(), 1);
        }
    }

    fn f_hour_940(&self, S_5905: &R<S8>, w3_5906: [f64; 3]) -> i64 {
        let mut h_5907: f64 = f64::NAN;
        h_5907 = S_5905.H_.get();
        return i64f({  let t0 = ((if (w3_5906[2] > (if (h_5907 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5906[0] > (if (h_5907 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5905.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ap_939_0(&self, v_5902: f64, t_5903: f64, d_5904: f64) -> f64 {
        return (if (v_5902 < t_5903) { m::min(t_5903, (v_5902 + d_5904)) } else { m::max(t_5903, (v_5902 - d_5904)) });
    }

    fn f_AZT_992_1(&self, w_6123: f64, h_6124: f64, T_6125: f64) -> f64 {
        let mut u_6126: f64 = f64::NAN;
        if (w_6123 == 1.0) {
            return (0.95 * m::sin(((T_6125 * 0.21) - 1.2)));
        }
        if (w_6123 == 7.0) {
            return ((-0.85) + (0.22 * m::sin((T_6125 * 0.24))));
        }
        if (w_6123 == 11.0) {
            return ((-0.95) + (0.1 * m::sin((T_6125 * 0.3))));
        }
        if ((w_6123 == 3.0) || (w_6123 == 10.0)) {
            return (0.5 * (i64f(m::floor((((T_6125 + 4.0) / 11.0) % 2.0))) as f64));
        }
        if (w_6123 == 4.0) {
            return (-0.35);
        }
        if !tr(self.g_OPEN_5744.getf(w_6123)) {
            return ((-0.2) + (0.4 * m::sin((T_6125 * 0.14))));
        }
        if (h_6124 == 2.0) {
            u_6126 = ((T_6125 + 3.0) % 40.0);;
            return (((-0.98) + (0.06 * m::sin((T_6125 * 0.5)))) + ((1.96 * self.f_smooth01_150(u_6126, 18.0, 25.0)) * (1.0 - self.f_smooth01_150(u_6126, 33.0, 40.0))));
        }
        if (h_6124 == 1.0) {
            return (-1.0 + (0.24 * m::sin(((T_6125 * 0.23) + 1.0))));
        }
        return ((-0.85) + (0.3 * m::sin(((T_6125 * 0.22) + 0.6))));
    }

    fn f_ELT_993_1(&self, az_6127: f64, h_6128: f64) -> f64 {
        return ((if (h_6128 == 1.0) { 0.36 } else { 0.52 }) + (0.75 * (1.0 - self.f_smooth01_150(m::abs(az_6127), 0.1, 0.85))));
    }

    fn f_ap_939_1(&self, v_5902: f64, t_5903: i64, d_5904: f64) -> f64 {
        return (if (v_5902 < (t_5903 as f64)) { m::min((t_5903 as f64), (v_5902 + d_5904)) } else { m::max((t_5903 as f64), (v_5902 - d_5904)) });
    }

    fn f_MACHINE_994(&self, S_6129: &R<S8>, k_6130: &R<S12>) {
        let mut pg_6131: f64 = f64::NAN;
        let mut dt_6132: f64 = f64::NAN;
        let mut a_6133: f64 = f64::NAN;
        let mut op_6134: f64 = f64::NAN;
        let mut q_6135: f64 = f64::NAN;
        let mut v_6136: f64 = f64::NAN;
        let mut e_6137: f64 = f64::NAN;
        pg_6131 = S_6129.wi_.get();
        dt_6132 = k_6130.dt_.get();
        a_6133 = self.f_AZT_992_1(pg_6131, S_6129.H_.get(), S_6129.T_.get());
        op_6134 = self.g_OPEN_5744.getf(pg_6131);
        v_6136 = S_6129.az_.get();
        e_6137 = S_6129.el_.get();
        if (op_6134 > 0.1) {
            {  let t0 = self.f_ap_939_0(S_6129.op_.get(), op_6134, (dt_6132 / 4.5)); S_6129.op_.set(t0); };
            {  let t1 = S_6129.az_.get(); let t2 = (t1 + self.f_clamp_2_2((a_6133 - S_6129.az_.get()), ((-dt_6132) * 0.36), (dt_6132 * 0.36))); S_6129.az_.set(t2);  };
            if (S_6129.op_.get() > 0.3) {
                {  let t3 = S_6129.el_.get(); let t4 = (t3 + self.f_clamp_2_2((self.f_ELT_993_1(S_6129.az_.get(), S_6129.H_.get()) - S_6129.el_.get()), ((-dt_6132) * 0.3), (dt_6132 * 0.3))); S_6129.el_.set(t4);  };
            }
        } else {
            {  let t5 = S_6129.el_.get(); let t6 = (t5 + self.f_clamp_2_2(((3.141592653589793 / 2.0) - S_6129.el_.get()), ((-dt_6132) * 0.42), (dt_6132 * 0.42))); S_6129.el_.set(t6);  };
            if (S_6129.el_.get() > 1.15) {
                {  let t7 = self.f_ap_939_1(S_6129.op_.get(), 0, (dt_6132 / 4.0)); S_6129.op_.set(t7); };
            }
            if (S_6129.op_.get() < 0.05) {
                {  let t8 = S_6129.az_.get(); let t9 = (t8 + self.f_clamp_2_2((a_6133 - S_6129.az_.get()), ((-dt_6132) * 0.3), (dt_6132 * 0.3))); S_6129.az_.set(t9);  };
            }
        }
        q_6135 = (((m::abs((S_6129.az_.get() - v_6136)) / m::max(dt_6132, 0.001)) * 6.0) + ((m::abs((S_6129.el_.get() - e_6137)) / m::max(dt_6132, 0.001)) * 3.0));;
        {  let t10 = S_6129.gv_.get(); let t11 = (t10 + ((self.f_clamp_2_2((0.85 + q_6135), 0.85, 2.3) - S_6129.gv_.get()) * (1.0 - m::exp(((-dt_6132) * 2.0))))); S_6129.gv_.set(t11);  };
        {  let t12 = S_6129.gp_.get(); let t13 = (t12 + (dt_6132 * S_6129.gv_.get())); S_6129.gp_.set(t13);  };
        S_6129.gst_.set((((S_6129.P_.r().get(5) + (1.6 * S_6129.P_.r().get(4))) + (0.22 * S_6129.P_.r().get(6))) + 0.1));;
        S_6129.bz_.set((((S_6129.P_.r().get(0) + (0.7 * S_6129.P_.r().get(1))) + (0.6 * S_6129.P_.r().get(6))) + (0.3 * S_6129.P_.r().get(11))));;
        S_6129.bx_.set(((((S_6129.T_.get() * 14.0) + 215.0) % 252.0) - 24.0));;
        S_6129.nt_.set((S_6129.H_.get() == 2.0));;
        {  let t14 = S_6129.ane_.get(); let t15 = (t14 + (dt_6132 * (((1.2 + (7.0 * S_6129.wd_.get())) + (1.5 * S_6129.P_.r().get(4))) + (3.0 * k_6130.wf_.get())))); S_6129.ane_.set(t15);  };
        {  let t16 = self.f_ap_939_0(S_6129.bul_.get(), (if (tr(self.g_WET_5748.dg(self.g_WXN_4055.getf(pg_6131))) || (pg_6131 == 4.0)) { 1.0 } else { 0.4 }), (dt_6132 / 12.0)); S_6129.bul_.set(t16); };
    }

    fn f_RINGS_1004(&self, S_6248: &R<S8>, M_6249: &R<S29>, w3_6250: [f64; 3]) {
        let l_g_SIN8_166 = self.g_SIN8_166.sl();
        let mut x_6251: i64 = 0;
        let mut y_6252: i64 = 0;
        let mut i_6253: i64 = 0;
        let mut j_6254: i64 = 0;
        let mut d_6255: i64 = 0;
        let mut q_6256: i64 = 0;
        let mut e_6257: f64 = f64::NAN;
        let mut mm_6258: [f64; 3] = <[f64; 3]>::u();
        let mut N_6259: [f64; 3] = <[f64; 3]>::u();
        let mut r_6260: f64 = f64::NAN;
        let mut cx_6261: i64 = 0;
        let mut cy_6262: i64 = 0;
        let mut key_6263: i64 = 0;
        let mut y_3_9017: i64 = 0;
        let mut x_3_9019: i64 = 0;
        let mut d_3_9021: f64 = f64::NAN;
        j_6254 = 0;
        mm_6258 = [M_6249.d[1].get(), M_6249.d[2].get(), M_6249.d[3].get()];
        N_6259 = [12.0, 20.0, 30.0];
        r_6260 = (S_6248.T_.get() * 1.6);
        cx_6261 = i64f(m::round((((38.0 * w3_6250[0]) + (12.0 * w3_6250[1])) + (38.0 * w3_6250[2]))));
        cy_6262 = i64f(m::round((((19.0 * w3_6250[0]) + (41.0 * w3_6250[1])) + (17.0 * w3_6250[2]))));
        key_6263 = ((cx_6261 * 100) + cy_6262);
        if !self.g_SKR_5804.get().some() {
            self.g_SKR_5804.set(Ta::<f32>::new(((128 * 46) as f64)));;
            self.g_SKA_5805.set(Ta::<f32>::new(((128 * 46) as f64)));;
        }
        if (key_6263 != self.g_SKK_5806.get()) {
            self.g_SKK_5806.set(key_6263);;
            y_6252 = 0;;
            'l1: while (y_6252 < 46) {
                x_6251 = 0;;
                'l2: while (x_6251 < 128) {
                    d_6255 = (((x_6251 - cx_6261) * (x_6251 - cx_6261)) + ((y_6252 - cy_6262) * (y_6252 - cy_6262)));;
                    self.g_SKR_5804.r().set(j_6254, (if (d_6255 > 2025) { 99.0 } else { m::sqrt((d_6255 as f64)) }));;
                    self.g_SKA_5805.r().set(j_6254, (if (d_6255 > 2025) { 0.0 } else { (((m::atan2(((y_6252 - cy_6262) as f64), ((x_6251 - cx_6261) as f64)) / 6.283185307179586) * 256.0) + 256.0) }));;
                    x_6251 = x_6251 + 1; j_6254 = j_6254 + 1;
                }
                y_6252 = y_6252 + 1;
            }
            j_6254 = 0;;
        }
        y_3_9017 = 0;;
        'l3: while (y_3_9017 < 46) {
            x_3_9019 = 0;;
            'l4: while (x_3_9019 < 128) {
                'c4: {
                    d_3_9021 = self.g_SKR_5804.r().get(j_6254);;
                    if (d_3_9021 > 44.0) {
                        break 'c4;
                    }
                    i_6253 = self.f_pI_615_0(x_3_9019, y_3_9017);;
                    if ((self.g_B_4029.r().geti(i_6253) as f64) != M_6249.d[4].get()) {
                        break 'c4;
                    }
                    q_6256 = 0;;
                    'l5: while (q_6256 < 3) {
                        e_6257 = (d_3_9021 - vg(&self.g_RR0_5803, q_6256));;
                        if ((e_6257 < (-1.6)) || ((e_6257 < 1.6) && (e_6257 < (((l_g_SIN8_166.geti((i32f(((self.g_SKA_5805.r().get(j_6254) + ((((if ((q_6256 % 2) != 0) { (-1) } else { 1 }) as f64) * r_6260) * (1.4 - ((q_6256 as f64) * 0.35)))) * vg(&N_6259, q_6256))) & i32i(255))) as f64) / 127.0) * 1.5)))) {
                            self.g_B_4029.r().set(i_6253, vg(&mm_6258, q_6256));;
                            break 'l5;
                        }
                        q_6256 = q_6256 + 1;
                    }
                }
                x_3_9019 = x_3_9019 + 1; j_6254 = j_6254 + 1;
            }
            y_3_9017 = y_3_9017 + 1;
        }
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_6901: f64 = f64::NAN;
        n_2_6901 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6901 - (i64f(m::floor(n_2_6901)) as f64));
    }

    fn f_TEAR_1002(&self, x0_6222: f64, by_6223: f64, L_6224: &Arr<[f64; 2]>, sd_6225: i64, m_6226: f64, g_6227: i64) {
        let mut i_6228: i64 = 0;
        let mut j_6229: i64 = 0;
        let mut x_6230: i64 = 0;
        let mut h_6231: f64 = f64::NAN;
        let mut t_6232: f64 = f64::NAN;
        let mut b_6233: f64 = f64::NAN;
        let mut t_2_9001: i64 = 0;
        x_6230 = 0;
        h_6231 = 0.0;
        i_6228 = 0;;
        'l1: while (i_6228 < L_6224.len()) {
            j_6229 = 0;;
            'l2: while ((j_6229 as f64) < L_6224.at(i_6228)[0]) {
                t_6232 = L_6224.at(i_6228)[1];;
                h_6231 = (if (x_6230 != 0) { (h_6231 + self.f_clamp_2_0((t_6232 - h_6231), (-g_6227), g_6227)) } else { t_6232 });;
                b_6233 = (by_6223 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6230 as f64) / 4.0))) as f64) * 5.1) + (sd_6225 as f64))) * 1.8))) as f64));;
                t_2_9001 = i64f(m::round((h_6231 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6230 as f64) / 2.0))) as f64) * 3.7) + (sd_6225 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9001 > 0) {
                    self.f_zr_617_4((x0_6222 + (x_6230 as f64)), (by_6223 - (t_2_9001 as f64)), 1, m::max(1.0, ((b_6233 - by_6223) + (t_2_9001 as f64))), m_6226);
                }
                j_6229 = j_6229 + 1; x_6230 = x_6230 + 1;
            }
            i_6228 = i_6228 + 1;
        }
    }

    fn f_torn_737(&self, x_4865: f64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: f64 = f64::NAN;
        i_4866 = i64f(m::floor(x_4865));
        f_4867 = (x_4865 - (i_4866 as f64));
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * (1.0 - f_4867)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * f_4867));
    }

    fn f_OVER_1003(&self, S_6234: &R<S8>, T_6235: f64, M_6236: &R<S29>) {
        let mut l_6237: i64 = 0;
        let mut i_6238: i64 = 0;
        let mut j_6239: i64 = 0;
        let mut w_6240: [f64; 4] = <[f64; 4]>::u();
        let mut a_6241: Arr<f64> = <Arr<f64>>::u();
        let mut x_6242: i64 = 0;
        let mut y_6243: i64 = 0;
        let mut b_6244: i64 = 0;
        let mut v_6245: f64 = f64::NAN;
        let mut m_6246: f64 = f64::NAN;
        let mut d_6247: f64 = f64::NAN;
        let mut j_2_9005: i64 = 0;
        let mut i_2_9007: i64 = 0;
        l_6237 = 0;;
        'l1: while (l_6237 < 2) {
            'c1: {
                a_6241 = self.g_OVP_5800.get(l_6237);;
                j_6239 = 0;;
                'l2: while (j_6239 < 4) {
                    a_6241.set(j_6239, 0.0);;
                    j_6239 = j_6239 + 1;
                }
                i_6238 = 0;;
                'l3: while (i_6238 < 12) {
                    w_6240 = (if (self.g_OVC_5798.get((i_6238 as f64))).some() { (self.g_OVC_5798.get((i_6238 as f64))).get(l_6237) } else { self.g_OV0_5799 });;
                    j_2_9005 = 0;;
                    'l4: while (j_2_9005 < 4) {
                        { let t0 = j_2_9005; let t1 = a_6241.get(t0); let t2 = (t1 + (S_6234.W_.r().get(i_6238) * vg(&w_6240, j_2_9005))); a_6241.set(t0, t2);  };
                        j_2_9005 = j_2_9005 + 1;
                    }
                    i_6238 = i_6238 + 1;
                }
                if (a_6241.get(0) < -8.0) {
                    break 'c1;
                }
                m_6246 = (if (l_6237 != 0) { M_6236.d[29].get() } else { M_6236.d[30].get() });;
                d_6247 = self.g_DD_4030.r().getf(m_6246);;
                x_6242 = 0;;
                'l5: while (x_6242 < 128) {
                    v_6245 = (((x_6242 as f64) + (T_6235 * (if (l_6237 != 0) { 1.5 } else { 0.9 }))) + ((l_6237 * 90) as f64));;
                    b_6244 = i64f(m::round((((a_6241.get(0) + (a_6241.get(1) * ((x_6242 - 64) as f64))) + (a_6241.get(2) * ((m::sin(((v_6245 * 0.05) + (l_6237 as f64))) * 1.2) + (0.7 * m::sin(((v_6245 * 0.13) + 2.0)))))) + (a_6241.get(3) * (self.f_torn_737((v_6245 * 0.4)) - 1.0)))));;
                    if (b_6244 > 44) {
                        b_6244 = 44;;
                    }
                    y_6243 = 0;;
                    'l6: while (y_6243 < b_6244) {
                        i_2_9007 = self.f_pI_615_0(x_6242, y_6243);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9007)) <= d_6247) {
                            self.g_B_4029.r().set(i_2_9007, m_6246);;
                        }
                        y_6243 = y_6243 + 1;
                    }
                    x_6242 = x_6242 + 1;
                }
            }
            l_6237 = l_6237 + 1;
        }
    }

    fn f_SKY_1005(&self, S_6264: &R<S8>, M_6265: &R<S29>, T_6266: f64) {
        let mut n_6267: i64 = 0;
        let mut d_6268: R<S37> = <R<S37>>::u();
        let mut u_6269: f64 = f64::NAN;
        let mut x_6270: i64 = 0;
        n_6267 = 0;;
        'l1: while (n_6267 < 4) {
            'c1: {
                d_6268 = self.g_CLOUDS_5802.get(n_6267);;
                u_6269 = S_6264.P_.r().getf(d_6268._0_.get());;
                if (u_6269 < 0.005) {
                    break 'c1;
                }
                x_6270 = i64f(m::round(((d_6268._1_.get() + (d_6268._3_.get() * m::sin(((T_6266 * 0.12) + ((n_6267 * 2) as f64))))) + (((1.0 - u_6269) * 80.0) * d_6268._4_.get()))));;
                self.f_TEAR_1002(((x_6270 as f64) + d_6268._5_.r()._0_.get()), (d_6268._2_.get() + d_6268._5_.r()._1_.get()), &d_6268._5_.r()._2_.get(), ((n_6267 * 7) + 1), M_6265.d[26].get(), 2);
                self.f_TEAR_1002(((x_6270 as f64) + d_6268._6_.r()._0_.get()), (d_6268._2_.get() + d_6268._6_.r()._1_.get()), &d_6268._6_.r()._2_.get(), ((n_6267 * 7) + 3), M_6265.d[27].get(), 2);
                self.f_TEAR_1002(((x_6270 as f64) + d_6268._7_.r()._0_.get()), (d_6268._2_.get() + d_6268._7_.r()._1_.get()), &d_6268._7_.r()._2_.get(), ((n_6267 * 7) + 5), M_6265.d[28].get(), 2);
            }
            n_6267 = n_6267 + 1;
        }
        self.f_OVER_1003(&S_6264, T_6266, &M_6265);
    }

    fn f_GU_989_0(&self, S_6095: &R<S8>, x_6096: f64) -> f64 {
        let mut u_6097: f64 = f64::NAN;
        u_6097 = (m::sin(((x_6096 * 0.045) - (S_6095.T_.get() * 1.05))) + (0.5 * m::sin(((x_6096 * 0.02) - (S_6095.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6097 * 0.75), 0, 1);
    }

    fn f_BRZ_990(&self, S_6098: &R<S8>, x_6099: f64) -> f64 {
        let mut u_6100: f64 = f64::NAN;
        u_6100 = ((x_6099 - S_6098.bx_.get()) / 9.0);
        return (S_6098.bz_.get() * m::exp(((-u_6100) * u_6100)));
    }

    fn f_zr_617_6(&self, x_4145: i64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = x_4145;;
        y_2_8088 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_CYPR_991(&self, S_6101: &R<S8>, M_6102: &R<S29>, p_6103: &R<S41>, n_6104: i64) {
        let mut h_6105: f64 = f64::NAN;
        let mut j_6106: i64 = 0;
        let mut y_6107: i64 = 0;
        let mut u_6108: f64 = f64::NAN;
        let mut w_6109: f64 = f64::NAN;
        let mut x_6110: f64 = f64::NAN;
        let mut a_6111: i64 = 0;
        let mut b_6112: i64 = 0;
        let mut c_6113: f64 = f64::NAN;
        let mut e_6114: i64 = 0;
        let mut m_6115: f64 = f64::NAN;
        let mut l_6116: f64 = f64::NAN;
        let mut d_6117: f64 = f64::NAN;
        let mut z_6118: f64 = f64::NAN;
        let mut bd_6119: f64 = f64::NAN;
        let mut sn_6120: f64 = f64::NAN;
        let mut k_6121: i64 = 0;
        let mut nt_6122: bool = false;
        h_6105 = p_6103._2_.get();
        m_6115 = M_6102.dg(p_6103._4_.get());
        l_6116 = M_6102.dg(self.st.cat(p_6103._4_.get(), Sym(110)));
        d_6117 = M_6102.dg(self.st.cat(p_6103._4_.get(), Sym(102)));
        z_6118 = (h_6105 / 24.0);
        bd_6119 = ((((S_6101.gst_.get() * (0.5 + (2.6 * self.f_GU_989_0(&S_6101, p_6103._0_.get())))) * z_6118) + ((3.0 * self.f_BRZ_990(&S_6101, p_6103._0_.get())) * z_6118)) + ((0.4 * m::sin(((S_6101.T_.get() * 1.1) + ((n_6104 as f64) * 1.7)))) * z_6118));
        sn_6120 = m::max(S_6101.sn__.get(), (0.4 * S_6101.G_.r().get(10)));
        k_6121 = ((n_6104 * 3) + 2);
        nt_6122 = S_6101.nt_.get();
        self.f_zr_617_6(i64f(m::round(p_6103._0_.get())), (p_6103._1_.get() - 1.0), 1, 1, d_6117);
        j_6106 = 1;;
        'l1: while ((j_6106 as f64) < h_6105) {
            y_6107 = i64f(m::round(((p_6103._1_.get() - 1.0) - (j_6106 as f64))));;
            u_6108 = ((j_6106 as f64) / h_6105);;
            x_6110 = (p_6103._0_.get() + ((bd_6119 * u_6108) * u_6108));;
            w_6109 = ((p_6103._3_.get() * m::pow(m::sin((3.141592653589793 * ((0.76 * (1.0 - u_6108)) + 0.02))), 0.95)) * (0.86 + (0.28 * self.f_hsh_84_0((((i64f(m::floor(((j_6106 as f64) / 2.0))) as f64) * 2.3) + (k_6121 as f64))))));;
            a_6111 = i64f(m::round((x_6110 - w_6109)));;
            b_6112 = i64f(m::round((x_6110 + w_6109)));;
            c_6113 = (x_6110 + (w_6109 * (if nt_6122 { (-0.1) } else { 0.3 })));;
            e_6114 = a_6111;;
            'l2: while (e_6114 <= b_6112) {
                self.f_zs_616_0(e_6114, y_6107, (if ((((sn_6120 > 0.1) && (p_6103._3_.get() > 0.5)) && (self.f_hsh_84_0(((((i64f(m::floor(((j_6106 as f64) / 2.0))) as f64) * 3.1) + (k_6121 as f64)) + ((if ((e_6114 as f64) > x_6110) { 7 } else { 0 }) as f64))) < (sn_6120 * 0.62))) && (((e_6114 == a_6111) || ((e_6114 == (a_6111 + 1)) && (w_6109 > 1.2))) || ((e_6114 == b_6112) && ((j_6106 % 4) < 2)))) { (if ((e_6114 as f64) < x_6110) { M_6102.d[31].get() } else { M_6102.d[32].get() }) } else { (if nt_6122 { (if ((e_6114 as f64) > (c_6113 + (w_6109 * 0.45))) { l_6116 } else { (if ((e_6114 as f64) < (c_6113 - (w_6109 * 0.3))) { d_6117 } else { m_6115 }) }) } else { (if ((e_6114 as f64) < (x_6110 - (w_6109 * 0.3))) { l_6116 } else { (if ((e_6114 as f64) > c_6113) { d_6117 } else { m_6115 }) }) }) }));
                e_6114 = e_6114 + 1;
            }
            j_6106 = j_6106 + 1;
        }
    }

    fn f_hw_947(&self, y_5930: i64) -> f64 {
        let mut d_5931: i64 = 0;
        d_5931 = (26 - y_5930);
        return (if (d_5931 < 0) { 23.0 } else { m::sqrt((0.max((((23 * 23) + 8) - (d_5931 * d_5931))) as f64)) });
    }

    fn f_DOME_995(&self, S_6138: &R<S8>, M_6139: &R<S29>) {
        let mut y_6140: i64 = 0;
        let mut x_6141: i64 = 0;
        let mut h_6142: f64 = f64::NAN;
        let mut i_6143: i64 = 0;
        let mut a_6144: f64 = f64::NAN;
        let mut w_6145: f64 = f64::NAN;
        let mut u_6146: f64 = f64::NAN;
        let mut x0_6147: i64 = 0;
        let mut x1_6148: i64 = 0;
        let mut xa_6149: i64 = 0;
        let mut xb_6150: i64 = 0;
        let mut m_6151: f64 = f64::NAN;
        let mut d_6152: f64 = f64::NAN;
        let mut cb_6153: bool = false;
        let mut q_6154: i64 = 0;
        let mut hh_6155: f64 = f64::NAN;
        let mut y_2_8970: i64 = 0;
        let mut x_3_8978: i64 = 0;
        let mut x_4_8979: i64 = 0;
        let mut d_2_8981: f64 = f64::NAN;
        let mut d_4_8983: i64 = 0;
        a_6144 = S_6138.az_.get();
        w_6145 = 0.34;
        u_6146 = (w_6145 * S_6138.op_.get());
        cb_6153 = (m::cos(a_6144) > 0.0);
        y_6140 = ((26 - 23) + 1);;
        'l1: while (y_6140 < 26) {
            h_6142 = (self.f_hw_947(y_6140) - 1.0);;
            hh_6155 = m::sqrt((0.max((484 - ((26 - y_6140) * (26 - y_6140)))) as f64));;
            xa_6149 = i64f(m::round((82.0 + (m::sin((a_6144 - w_6145)) * h_6142))));;
            xb_6150 = i64f(m::round((82.0 + (m::sin((a_6144 + w_6145)) * h_6142))));;
            x0_6147 = i64f(m::round((82.0 + (m::sin((a_6144 - u_6146)) * h_6142))));;
            x1_6148 = i64f(m::round((82.0 + (m::sin((a_6144 + u_6146)) * h_6142))));;
            if ((S_6138.op_.get() < 0.02) || !cb_6153) {
                x1_6148 = (x0_6147 - 1);;
            }
            x_6141 = i64f(m::ceil((82.0 - h_6142)));;
            'l2: while ((x_6141 as f64) <= (82.0 + h_6142)) {
                'c2: {
                    if ((x_6141 >= x0_6147) && (x_6141 <= x1_6148)) {
                        break 'c2;
                    }
                    if ((cb_6153 && (x_6141 >= xa_6149)) && (x_6141 <= xb_6150)) {
                        m_6151 = M_6139.d[33].get();;
                    } else {
                        d_6152 = ((m::asin(self.f_clamp_2_0((((x_6141 - 82) as f64) / h_6142), (-1), 1)) - a_6144) - w_6145);;
                        d_2_8981 = ((((d_6152 / 6.283185307179586) + 2.0) % 1.0) * 14.0);;
                        m_6151 = (if (((d_2_8981 - (i64f(m::floor(d_2_8981)) as f64)) < 0.16) && (h_6142 > 9.0)) { M_6139.d[34].get() } else { (if ((i32i(i64f(m::floor(d_2_8981))) & i32i(1)) != 0) { M_6139.d[35].get() } else { M_6139.d[36].get() }) });;
                    }
                    i_6143 = self.f_pI_615_0(x_6141, y_6140);;
                    if (self.g_DD_4030.r().getf(m_6151) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6143))) {
                        self.g_B_4029.r().set(i_6143, m_6151);;
                    }
                }
                x_6141 = x_6141 + 1;
            }
            if cb_6153 {
                self.f_zs_616_0(xa_6149, y_6140, M_6139.d[37].get());
                self.f_zs_616_0(xb_6150, y_6140, M_6139.d[37].get());
                if (S_6138.op_.get() > 0.04) {
                    self.f_zs_616_0((x0_6147 - 1), y_6140, M_6139.d[37].get());
                    self.f_zs_616_0((x1_6148 + 1), y_6140, M_6139.d[37].get());
                } else {
                    self.f_zs_616_0(i64f(m::round((82.0 + (m::sin(a_6144) * h_6142)))), y_6140, M_6139.d[37].get());
                }
            }
            y_6140 = y_6140 + 1;
        }
        y_2_8970 = 0;;
        'l3: while (y_2_8970 < 26) {
            x_3_8978 = 56;;
            'l4: while (x_3_8978 < 109) {
                'c4: {
                    d_4_8983 = (((x_3_8978 - 82) * (x_3_8978 - 82)) + ((y_2_8970 - 26) * (y_2_8970 - 26)));;
                    if ((d_4_8983 < 484) || (d_4_8983 > 625)) {
                        break 'c4;
                    }
                    self.f_zs_616_0(x_3_8978, y_2_8970, (if (d_4_8983 > 578) { M_6139.d[38].get() } else { (if (d_4_8983 > 529) { M_6139.d[39].get() } else { M_6139.d[40].get() }) }));
                }
                x_3_8978 = x_3_8978 + 1;
            }
            y_2_8970 = y_2_8970 + 1;
        }
        self.f_zr_617_3(56, 25, 5, 1, M_6139.d[38].get());
        self.f_zr_617_3(104, 25, 5, 1, M_6139.d[38].get());
        self.f_zr_617_3(56, 26, 5, 1, M_6139.d[39].get());
        self.f_zr_617_3(104, 26, 5, 1, M_6139.d[39].get());
        self.f_zr_617_3((82 - 1), 0, 3, 1, M_6139.d[41].get());
        self.f_zr_617_3(82, 0, 1, 2, M_6139.d[41].get());
        self.f_zr_617_3(61, 26, 43, 1, M_6139.d[42].get());
        q_6154 = i64f(m::floor(((S_6138.az_.get() * 22.0) + 440.0)));;
        x_4_8979 = 61;;
        'l5: while (x_4_8979 < 104) {
            if (((((x_4_8979 - q_6154) % 3) + 3) % 3) != 0) {
                self.f_zs_616_0(x_4_8979, 27, M_6139.d[42].get());
            }
            x_4_8979 = x_4_8979 + 1;
        }
    }

    fn f_TUBE_996(&self, c_6156: f64, s_6157: f64, t0_6158: f64, t1_6159: f64, h0_6160: f64, h1_6161: f64, m_6162: f64) {
        let mut x_6163: i64 = 0;
        let mut y_6164: i64 = 0;
        let mut u_6165: f64 = f64::NAN;
        let mut v_6166: f64 = f64::NAN;
        let mut dx_6167: i64 = 0;
        let mut dy_6168: f64 = f64::NAN;
        let mut R_6169: i64 = 0;
        let mut X_6170: i64 = 0;
        let mut Y_6171: i64 = 0;
        R_6169 = i64f(m::ceil((m::max(m::abs(t0_6158), m::abs(t1_6159)) + 3.0)));
        X_6170 = i64f(m::ceil(((m::abs(c_6156) * (R_6169 as f64)) + 3.0)));
        Y_6171 = i64f(m::ceil(((m::abs(s_6157) * (R_6169 as f64)) + 3.0)));
        y_6164 = (26 - Y_6171);;
        'l1: while (y_6164 <= (26 + Y_6171)) {
            x_6163 = (82 - X_6170);;
            'l2: while (x_6163 <= (82 + X_6170)) {
                'c2: {
                    dx_6167 = (x_6163 - 82);;
                    dy_6168 = (((y_6164 as f64) + 0.5) - 26.0);;
                    u_6165 = ((c_6156 * (dx_6167 as f64)) + (s_6157 * dy_6168));;
                    if ((u_6165 < t0_6158) || (u_6165 > t1_6159)) {
                        break 'c2;
                    }
                    v_6166 = ((c_6156 * dy_6168) - (s_6157 * (dx_6167 as f64)));;
                    if ((v_6166 >= h0_6160) && (v_6166 <= h1_6161)) {
                        self.f_zs_616_0(x_6163, y_6164, m_6162);
                    }
                }
                x_6163 = x_6163 + 1;
            }
            y_6164 = y_6164 + 1;
        }
    }

    fn f_ze_618_1(&self, cx_4152: i64, cy_4153: i64, rx_4154: f64, ry_4155: f64, m_4156: f64) {
        let mut y_4157: i64 = 0;
        let mut x_4158: i64 = 0;
        let mut a_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        y_4157 = i64f(m::floor(((cy_4153 as f64) - ry_4155)));
        'l1: while ((y_4157 as f64) <= (((cy_4153 as f64) + ry_4155) + 1.0)) {
            x_4158 = i64f(m::floor(((cx_4152 as f64) - rx_4154)));
            'l2: while ((x_4158 as f64) <= (((cx_4152 as f64) + rx_4154) + 1.0)) {
                a_4159 = (((x_4158 - cx_4152) as f64) / (rx_4154 + 0.3));
                b_4160 = (((y_4157 - cy_4153) as f64) / (ry_4155 + 0.3));
                if (((a_4159 * a_4159) + (b_4160 * b_4160)) <= 1.0) {
                    self.f_zs_616_0(x_4158, y_4157, m_4156);
                }
                x_4158 = x_4158 + 1;
            }
            y_4157 = y_4157 + 1;
        }
    }

    fn f_SCOPE_997(&self, S_6172: &R<S8>, M_6173: &R<S29>) {
        let mut c_6174: f64 = f64::NAN;
        let mut s_6175: f64 = f64::NAN;
        let mut p_6176: f64 = f64::NAN;
        let mut q_6177: f64 = f64::NAN;
        let mut sd_6178: f64 = f64::NAN;
        c_6174 = ((m::cos(S_6172.el_.get()) * m::sin(S_6172.az_.get())) * 1.08);
        s_6175 = (-(m::sin(S_6172.el_.get())));
        p_6176 = m::sqrt(((c_6174 * c_6174) + (s_6175 * s_6175)));
        if (p_6176 > 1.0) {
            p_6176 = 1.0;;
        }
        q_6177 = m::sqrt(((c_6174 * c_6174) + (s_6175 * s_6175)));;
        c_6174 = (c_6174 / q_6177);;
        s_6175 = (s_6175 / q_6177);;
        if (S_6172.el_.get() > 1.565) {
            c_6174 = 0.0;;
            s_6175 = -1.0;;
        }
        sd_6178 = (2.0 * self.f_clamp_2_0((c_6174 * 3.0), (-1), 1));;
        self.f_TUBE_996(c_6174, s_6175, ((-10.4) * p_6176), (-6.0 * p_6176), (-1.5), 1.5, M_6173.d[43].get());
        self.f_TUBE_996(c_6174, s_6175, ((-6.6) * p_6176), (18.0 * p_6176), (-2.7), 2.7, M_6173.d[44].get());
        self.f_TUBE_996(c_6174, s_6175, ((-6.6) * p_6176), (18.0 * p_6176), (sd_6178 - 0.8), (sd_6178 + 0.8), M_6173.d[43].get());
        self.f_TUBE_996(c_6174, s_6175, (4.5 * p_6176), (6.0 * p_6176), (-3.1), 3.1, M_6173.d[45].get());
        self.f_TUBE_996(c_6174, s_6175, (16.6 * p_6176), (19.0 * p_6176), (-3.6), 3.6, M_6173.d[45].get());
        self.f_TUBE_996(c_6174, s_6175, (19.0 * p_6176), (20.0 * p_6176), (-2.6), 2.6, M_6173.d[46].get());
        self.f_TUBE_996(c_6174, s_6175, ((-11.4) * p_6176), ((-9.4) * p_6176), (-1.7), 1.7, M_6173.d[45].get());
        self.f_ze_618_1(82, (26 + 1), 2.2, 2.2, M_6173.d[47].get());
        self.f_zr_617_3((82 - 1), 26, 3, 3, M_6173.d[48].get());
        self.f_zs_616_0(82, (26 + 1), M_6173.d[45].get());
    }

    fn f_mesh_952(&self, th_5954: f64, na_5955: i64, pa_5956: f64, nb_5957: i64) -> f64 {
        return ((th_5954 + 3.141592653589793) - ((3.141592653589793 - ((na_5955 as f64) * (th_5954 - pa_5956))) / (nb_5957 as f64)));
    }

    fn f_gear_951(&self, cx_5937: f64, cy_5938: f64, n_5939: i64, ph_5940: f64, ns_5941: i64, w_5942: f64, m_5943: f64) {
        let mut r_5944: f64 = f64::NAN;
        let mut x_5945: i64 = 0;
        let mut y_5946: i64 = 0;
        let mut d_5947: f64 = f64::NAN;
        let mut a_5948: f64 = f64::NAN;
        let mut R_5949: i64 = 0;
        let mut dx_5950: f64 = f64::NAN;
        let mut dy_5951: f64 = f64::NAN;
        let mut X0_5952: i64 = 0;
        let mut Y0_5953: i64 = 0;
        let mut a_2_8892: f64 = f64::NAN;
        r_5944 = ((n_5939 as f64) * 0.5714285714285714);
        R_5949 = i64f(m::ceil((r_5944 + 1.2)));
        X0_5952 = i64f(m::floor((cx_5937 - (R_5949 as f64))));
        Y0_5953 = i64f(m::floor((cy_5938 - (R_5949 as f64))));
        y_5946 = Y0_5953;;
        'l1: while (y_5946 <= ((Y0_5953 + (2 * R_5949)) + 1)) {
            x_5945 = X0_5952;;
            'l2: while (x_5945 <= ((X0_5952 + (2 * R_5949)) + 1)) {
                'c2: {
                    dx_5950 = (((x_5945 as f64) + 0.5) - cx_5937);;
                    dy_5951 = (((y_5946 as f64) + 0.5) - cy_5938);;
                    d_5947 = m::sqrt(((dx_5950 * dx_5950) + (dy_5951 * dy_5951)));;
                    if (d_5947 > (r_5944 + 1.05)) {
                        break 'c2;
                    }
                    if (d_5947 > (r_5944 - 0.75)) {
                        if (m::cos(((n_5939 as f64) * (m::atan2(dy_5951, dx_5950) - ph_5940))) < 0.0) {
                            break 'c2;
                        }
                    } else {
                        if ((d_5947 < ((r_5944 - 0.75) - w_5942)) && (d_5947 > 1.5)) {
                            a_5948 = (((m::atan2(dy_5951, dx_5950) - ph_5940) * (ns_5941 as f64)) / 6.283185307179586);;
                            a_2_8892 = (((a_5948 - (i64f(m::round(a_5948)) as f64)) * 6.283185307179586) / (ns_5941 as f64));;
                            if (m::abs((m::sin(a_2_8892) * d_5947)) > 0.62) {
                                break 'c2;
                            }
                        }
                    }
                    self.f_zs_616_0(x_5945, y_5946, m_5943);
                }
                x_5945 = x_5945 + 1;
            }
            y_5946 = y_5946 + 1;
        }
    }

    fn f_WORKS_998(&self, S_6179: &R<S8>, M_6180: &R<S29>) {
        let mut x_6181: i64 = 0;
        let mut y_6182: i64 = 0;
        let mut q_6183: i64 = 0;
        let mut p0_6184: f64 = f64::NAN;
        let mut x1_6185: f64 = f64::NAN;
        let mut y1_6186: f64 = f64::NAN;
        let mut p1_6187: f64 = f64::NAN;
        let mut x2_6188: f64 = f64::NAN;
        let mut y2_6189: f64 = f64::NAN;
        let mut p2_6190: f64 = f64::NAN;
        let mut x3_6191: f64 = f64::NAN;
        let mut y3_6192: f64 = f64::NAN;
        let mut p3_6193: f64 = f64::NAN;
        let mut u_6194: f64 = f64::NAN;
        let mut T_6195: f64 = f64::NAN;
        let mut a_6196: i64 = 0;
        let mut y_2_8990: i64 = 0;
        p0_6184 = (((-S_6179.gp_.get()) * 6.0) / 14.0);
        x1_6185 = (self.g_GX_5787[0] + ((20.0 * 0.5714285714285714) * m::cos((-0.42))));
        y1_6186 = (self.g_GX_5787[1] + ((20.0 * 0.5714285714285714) * m::sin((-0.42))));
        p1_6187 = self.f_mesh_952((-0.42), 14, p0_6184, 6);
        x2_6188 = (x1_6185 + ((16.0 * 0.5714285714285714) * m::cos(0.76)));
        y2_6189 = (y1_6186 + ((16.0 * 0.5714285714285714) * m::sin(0.76)));
        p2_6190 = self.f_mesh_952(0.76, 6, p1_6187, 10);
        x3_6191 = (self.g_GX_5787[0] + ((20.0 * 0.5714285714285714) * m::cos(2.72)));
        y3_6192 = (self.g_GX_5787[1] + ((20.0 * 0.5714285714285714) * m::sin(2.72)));
        p3_6193 = self.f_mesh_952(2.72, 14, p0_6184, 6);
        T_6195 = S_6179.T_.get();
        x_6181 = i64f(m::floor(x1_6185));;
        self.f_zr_617_3(x_6181, 28, 1, 12, M_6180.d[49].get());
        y_6182 = 29;;
        'l1: while (y_6182 < 40) {
            if (((((y_6182 + i64f(m::floor((S_6179.gp_.get() * 1.4)))) % 4) + 4) % 4) == 0) {
                self.f_zs_616_0(x_6181, y_6182, M_6180.d[45].get());
            }
            y_6182 = y_6182 + 1;
        }
        self.f_zr_617_3((x_6181 - 1), 28, 3, 1, (if ((i32i(i64f(m::floor((S_6179.gp_.get() * 1.4)))) & i32i(1)) != 0) { M_6180.d[50].get() } else { M_6180.d[45].get() }));
        self.f_gear_951(self.g_GX_5787[0], self.g_GX_5787[1], 14, p0_6184, 5, 1.5, M_6180.d[50].get());
        self.f_gear_951(x2_6188, y2_6189, 10, p2_6190, 3, 1.2, M_6180.d[42].get());
        self.f_gear_951(x1_6185, y1_6186, 6, p1_6187, 3, 3.0, M_6180.d[51].get());
        self.f_gear_951(x3_6191, y3_6192, 6, p3_6193, 3, 3.0, M_6180.d[51].get());
        self.f_zr_617_3((i64f(m::floor(self.g_GX_5787[0])) - 1), 47, 3, 3, M_6180.d[52].get());
        self.f_zs_616_0(i64f(m::floor(self.g_GX_5787[0])), 48, M_6180.d[45].get());
        self.f_zs_616_0(i64f(m::floor(x1_6185)), i64f(m::floor(y1_6186)), M_6180.d[45].get());
        self.f_zs_616_0(i64f(m::floor(x2_6188)), i64f(m::floor(y2_6189)), M_6180.d[45].get());
        self.f_zs_616_0(i64f(m::floor(x3_6191)), i64f(m::floor(y3_6192)), M_6180.d[45].get());
        u_6194 = (0.5 - (0.5 * m::cos((((T_6195 * 6.283185307179586) / 30.0) + 0.9))));;
        q_6183 = i64f(m::round((9.0 * u_6194)));;
        a_6196 = i64f(m::floor((T_6195 * 1.2)));;
        y_2_8990 = 39;;
        'l2: while (y_2_8990 < (41 + 9)) {
            if ((y_2_8990 < (42 + q_6183)) && (((y_2_8990 + q_6183) % 2) != 0)) {
                self.f_zs_616_0(108, y_2_8990, M_6180.d[53].get());
            }
            if ((y_2_8990 < (51 - q_6183)) && (((y_2_8990 + q_6183) % 2) == 0)) {
                self.f_zs_616_0(112, y_2_8990, M_6180.d[53].get());
            }
            y_2_8990 = y_2_8990 + 1;
        }
        self.f_zr_617_3(107, (42 + q_6183), 3, 5, M_6180.d[54].get());
        self.f_zr_617_3(107, (42 + q_6183), 1, 4, M_6180.d[55].get());
        self.f_zr_617_3(111, (51 - q_6183), 2, 5, M_6180.d[54].get());
        self.f_zr_617_3(111, (51 - q_6183), 1, 4, M_6180.d[55].get());
        self.f_zr_617_3(107, 39, 6, 1, M_6180.d[56].get());
    }

    fn f_ze_618_2(&self, cx_4152: i64, cy_4153: i64, rx_4154: i64, ry_4155: i64, m_4156: f64) {
        let mut y_4157: i64 = 0;
        let mut x_4158: i64 = 0;
        let mut a_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        y_4157 = (cy_4153 - ry_4155);
        'l1: while (y_4157 <= ((cy_4153 + ry_4155) + 1)) {
            x_4158 = (cx_4152 - rx_4154);
            'l2: while (x_4158 <= ((cx_4152 + rx_4154) + 1)) {
                a_4159 = (((x_4158 - cx_4152) as f64) / ((rx_4154 as f64) + 0.3));
                b_4160 = (((y_4157 - cy_4153) as f64) / ((ry_4155 as f64) + 0.3));
                if (((a_4159 * a_4159) + (b_4160 * b_4160)) <= 1.0) {
                    self.f_zs_616_0(x_4158, y_4157, m_4156);
                }
                x_4158 = x_4158 + 1;
            }
            y_4157 = y_4157 + 1;
        }
    }

    fn f_zr_617_7(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8087: i64 = 0;
        let mut y_2_8088: i64 = 0;
        x_2_8087 = x_4145;;
        y_2_8088 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8087 + i_4151), (y_2_8088 + j_4150), m_4149);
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
        let mut th_2_8099: f64 = f64::NAN;
        th_2_8099 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = ((th_2_8099 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8099 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_7(x_4183, y_4184, th_2_8099, th_2_8099, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_PEND_999(&self, S_6197: &R<S8>, M_6198: &R<S29>) {
        let mut a_6199: f64 = f64::NAN;
        let mut s_6200: f64 = f64::NAN;
        let mut c_6201: f64 = f64::NAN;
        let mut x_6202: i64 = 0;
        let mut y_6203: i64 = 0;
        let mut q_6204: i64 = 0;
        a_6199 = (0.33 * m::sin((S_6197.T_.get() * 2.6)));
        s_6200 = m::sin(a_6199);
        c_6201 = m::cos(a_6199);
        x_6202 = i64f(m::round((55.0 + (12.0 * s_6200))));
        y_6203 = i64f(m::round((40.0 + (12.0 * c_6201))));
        self.f_ze_618_2(55, 40, 2, 2, M_6198.d[42].get());
        q_6204 = (i64f(m::floor(((S_6197.T_.get() * 2.6) / 3.141592653589793))) % 4);;
        self.f_zs_616_1((55.0 + vg(&([0.0, 1.0, 0.0, -1.0]), q_6204)), (40.0 + vg(&([-1.0, 0.0, 1.0, 0.0]), q_6204)), M_6198.d[45].get());
        self.f_zl_621_0(55, 40, x_6202, y_6203, M_6198.d[56].get(), f64::NAN);
        self.f_zr_617_3((x_6202 - 1), (y_6203 - 1), 3, 4, M_6198.d[57].get());
        self.f_zr_617_3((x_6202 - 2), y_6203, 5, 2, M_6198.d[57].get());
        self.f_zs_616_0((x_6202 - 1), y_6203, M_6198.d[58].get());
        self.f_zs_616_0((x_6202 - 1), (y_6203 - 1), M_6198.d[58].get());
    }

    fn f_zs_616_2(&self, x_4141: i64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8085: i64 = 0;
        let mut y_2_8086: i64 = 0;
        x_2_8085 = x_4141;;
        y_2_8086 = i64f(m::floor(y_4142));;
        if ((((x_2_8085 < 0) || (y_2_8086 < 0)) || (x_2_8085 >= 128)) || (y_2_8086 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8086 * 136) + x_2_8085) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_GLOBE_1000(&self, S_6205: &R<S8>, M_6206: &R<S29>) {
        let mut x_6207: i64 = 0;
        let mut y_6208: i64 = 0;
        let mut h_6209: f64 = f64::NAN;
        let mut i_6210: i64 = 0;
        let mut a_6211: f64 = f64::NAN;
        let mut r_6212: f64 = f64::NAN;
        let mut h_3_8992: f64 = f64::NAN;
        let mut i_2_8994: i64 = 0;
        let mut a_3_8996: f64 = f64::NAN;
        r_6212 = (S_6205.gp_.get() * 0.3);
        y_6208 = (-4);;
        'l1: while (y_6208 <= 4) {
            h_6209 = m::sqrt(((21 - (y_6208 * y_6208)) as f64));;
            x_6207 = (-(i64f(m::floor(h_6209))));;
            'l2: while ((x_6207 as f64) <= h_6209) {
                self.f_zs_616_0((65 + x_6207), (46 + y_6208), (if ((x_6207 + y_6208) < (-1)) { M_6206.d[59].get() } else { M_6206.d[60].get() }));
                x_6207 = x_6207 + 1;
            }
            y_6208 = y_6208 + 1;
        }
        i_6210 = 0;;
        'l3: while (i_6210 < self.g_GST_5793.len()) {
            'c3: {
                a_6211 = (self.g_GST_5793.at(i_6210)[0] + r_6212);;
                if (m::cos(a_6211) < 0.1) {
                    break 'c3;
                }
                h_3_8992 = m::sqrt((20.0 - (self.g_GST_5793.at(i_6210)[1] * self.g_GST_5793.at(i_6210)[1])));;
                self.f_zs_616_2((65 + i64f(m::round(((m::sin(a_6211) * h_3_8992) * 0.9)))), (46.0 + self.g_GST_5793.at(i_6210)[1]), M_6206.d[45].get());
            }
            i_6210 = i_6210 + 1;
        }
        i_2_8994 = (-30);;
        'l4: while (i_2_8994 < 31) {
            a_3_8996 = (((i_2_8994 as f64) * 0.062) + 0.35);;
            self.f_zs_616_0((65 + i64f(m::round((5.7 * m::sin(((a_3_8996 - (3.141592653589793 / 2.0)) + 1.2)))))), (46 + i64f(m::round((5.7 * m::cos(((a_3_8996 - (3.141592653589793 / 2.0)) + 1.2)))))), M_6206.d[61].get());
            i_2_8994 = i_2_8994 + 1;
        }
        self.f_zr_617_3(59, 46, 1, 1, M_6206.d[61].get());
        self.f_zr_617_3(71, 46, 1, 1, M_6206.d[61].get());
    }

    fn f_zsp_623(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S42>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8103: i64 = 0;
        let mut y_2_8104: i64 = 0;
        x_2_8103 = x_4192;;
        y_2_8104 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8103 + i_4198), (y_2_8104 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_VANE_1001(&self, S_6213: &R<S8>, M_6214: &R<S29>) {
        let mut T_6215: f64 = f64::NAN;
        let mut a_6216: f64 = f64::NAN;
        let mut c_6217: f64 = f64::NAN;
        let mut i_6218: i64 = 0;
        let mut s_6219: Arr<Sym> = <Arr<Sym>>::u();
        let mut w_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut a_2_8997: f64 = f64::NAN;
        let mut i_2_8998: i64 = 0;
        let mut x_2_8999: i64 = 0;
        T_6215 = S_6213.T_.get();
        a_6216 = (((0.28 * m::sin((T_6215 * 0.31))) + ((S_6213.P_.r().get(5) * 0.75) * m::sin(((T_6215 * 1.25) + m::sin((T_6215 * 0.6)))))) + (S_6213.P_.r().get(4) * ((2.4 * m::sin((T_6215 * 0.8))) + (1.1 * m::sin((T_6215 * 1.7))))));
        c_6217 = m::cos(a_6216);
        i_6218 = (if (m::abs(c_6217) > 0.78) { 0 } else { (if (m::abs(c_6217) > 0.3) { 1 } else { 2 }) });
        s_6219 = self.g_COCK_5795.get(i_6218);
        w_6220 = self.st.len(s_6219.get(0));
        x_6221 = ((52 - (i32i(w_6220) >> (1 & 31))) + (if ((i_6218 == 0) && (c_6217 < 0.0)) { 1 } else { 0 }));
        self.f_zsp_623(&s_6219, &{ let t0: f64 = M_6214.d[62].get(); let t1: f64 = M_6214.d[63].get(); let t2: f64 = M_6214.d[64].get(); let t3: f64 = M_6214.d[41].get(); R::new(S42 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }, x_6221, 21, (c_6217 < 0.0));
        self.f_zr_617_3(50, 31, 5, 1, M_6214.d[65].get());
        i_2_8998 = 0;;
        'l1: while (i_2_8998 < 3) {
            a_2_8997 = m::cos((S_6213.ane_.get() + (((i_2_8998 as f64) * 6.283185307179586) / 3.0)));;
            x_2_8999 = i64f(m::round((111.0 + (3.4 * a_2_8997))));;
            self.f_zl_621_0(111, 26, x_2_8999, 26, M_6214.d[65].get(), f64::NAN);
            self.f_zr_617_3(x_2_8999, 26, 1, 2, M_6214.d[62].get());
            i_2_8998 = i_2_8998 + 1;
        }
    }

    fn f_HOUSE__1006(&self, k_6271: &R<S12>, S_6272: &R<S8>, M_6273: &R<S29>) {
        let mut w3_6274: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6275: f64 = f64::NAN;
        let mut pg_6276: f64 = f64::NAN;
        let mut i_6277: i64 = 0;
        let mut q_6278: i64 = 0;
        let mut c_6279: Arr<f64> = <Arr<f64>>::u();
        let mut u_6280: f64 = f64::NAN;
        let mut h_6281: f64 = f64::NAN;
        let mut i_2_9028: i64 = 0;
        let mut q_3_9030: f64 = f64::NAN;
        w3_6274 = k_6271.w3_.get();
        dt_6275 = k_6271.dt_.get();
        pg_6276 = S_6272.wi_.get();
        self.g_EDGE__5809.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5810.clone());;
        let _ = self.f_hour_940(&S_6272, w3_6274);
        i_6277 = 0;;
        'l1: while (i_6277 < 12) {
            q_6278 = (if ((i_6277 as f64) == pg_6276) { 1 } else { 0 });;
            { let t0 = S_6272.Ld_.get(); let t1 = i_6277; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6278 as f64) - S_6272.Ld_.r().get(i_6277)), ((-dt_6275) / 12.0), (dt_6275 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6272.P_.get(); let t5 = i_6277; let t6 = self.f_smooth01_150(S_6272.Ld_.r().get(i_6277), 0.28, 1.0); t4.set(t5, t6); };
            { let t7 = S_6272.Gd_.get(); let t8 = i_6277; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6278 as f64) - S_6272.Gd_.r().get(i_6277)), ((-dt_6275) / 18.0), (dt_6275 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6272.G_.get(); let t12 = i_6277; let t13 = self.f_smooth01_150(S_6272.Gd_.r().get(i_6277), 0.3, 1.0); t11.set(t12, t13); };
            i_6277 = i_6277 + 1;
        }
        S_6272.sno_.set((S_6272.G_.r().get(3) + (0.5 * S_6272.G_.r().get(10))));;
        {  let t14 = self.f_ap_939_0(S_6272.sn__.get(), S_6272.G_.r().get(3), dt_6275); S_6272.sn__.set(t14); };
        k_6271.sa_.set(0.001);;
        {  let t15 = self.f_clamp_2_0(((k_6271.wf_.get() - 0.32) * 2.6), 0, 1); S_6272.wd_.set(t15); };
        self.f_MACHINE_994(&S_6272, &k_6271);
        c_6279 = S_6272.P_.get();;
        u_6280 = ((((((c_6279.get(1) + c_6279.get(2)) + c_6279.get(8)) + c_6279.get(9)) + c_6279.get(10)) + c_6279.get(4)) + c_6279.get(3));;
        h_6281 = self.f_smooth01_150(u_6280, 0.2, 0.9);;
        q_3_9030 = self.f_smooth01_150(((u_6280 + c_6279.get(7)) + (c_6279.get(11) * 0.6)), 0.05, 0.8);;
        S_6272.dsc_.r().set(4, (1.0 - q_3_9030));;
        S_6272.dsc_.r().set(0, (38.0 + (((12 - 38) as f64) * w3_6274[1])));;
        S_6272.dsc_.r().set(1, (((((19.0 * w3_6274[0]) + (41.0 * w3_6274[1])) + (70.0 * w3_6274[2])) + ((h_6281 * 24.0) * w3_6274[1])) - ((h_6281 * 6.0) * w3_6274[0])));;
        { let t16 = S_6272.dsc_.get(); let t17 = ((((1.0 - self.f_smooth01_150(c_6279.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150(u_6280, 0.7, 1.0))) * (1.0 - (self.f_smooth01_150(c_6279.get(11), 0.1, 0.7) * (1.0 - w3_6274[1])))) * (1.0 - self.f_smooth01_150(S_6272.rbv_.get(), 0.0, 0.5))); t16.set(2, t17); };
        { let t18 = S_6272.dsc_.get(); let t19 = ((19.0 + (46.0 * (1.0 - self.f_smooth01_150(w3_6274[2], 0.45, 1.0)))) - ((h_6281 * 6.0) * w3_6274[2])); t18.set(3, t19); };
        self.f_RINGS_1004(&S_6272, &M_6273, w3_6274);
        if !false {
            self.f_SKY_1005(&S_6272, &M_6273, S_6272.T_.get());
        }
        i_2_9028 = 0;;
        'l2: while (i_2_9028 < self.g_CYP_5773.len()) {
            self.f_CYPR_991(&S_6272, &M_6273, &self.g_CYP_5773.get(i_2_9028), i_2_9028);
            i_2_9028 = i_2_9028 + 1;
        }
        self.f_DOME_995(&S_6272, &M_6273);
        self.f_SCOPE_997(&S_6272, &M_6273);
        self.f_WORKS_998(&S_6272, &M_6273);
        self.f_PEND_999(&S_6272, &M_6273);
        self.f_GLOBE_1000(&S_6272, &M_6273);
        self.f_VANE_1001(&S_6272, &M_6273);
        self.f_zr_617_3(117, i64f(m::round((57.0 - (3.6 * S_6272.bul_.get())))), 3, 1, M_6273.d[66].get());
        self.f_zr_617_3(117, (i64f(m::round((57.0 - (3.6 * S_6272.bul_.get())))) + 1), 3, 5, M_6273.d[67].get());
        self.f_zr_617_3(117, 54, 3, 4, M_6273.d[68].get());
        self.f_zr_617_3(116, 55, 5, 1, M_6273.d[67].get());
        if (S_6272.bul_.get() > 0.8) {
            self.f_zr_617_3(116, 53, 5, 1, M_6273.d[66].get());
        }
    }

    fn f_anon_983(&self, k_6079: &R<S12>, S_6080: &R<S8>, M_6081: &R<S29>) {
        self.f_HOUSE__1006(&k_6079, &S_6080, &M_6081);
    }

    fn f_warm_652(&self, cx_4487: f64, cy_4488: f64, r_4489: i64, a_4490: f64, col_4491: &Arr<f64>) {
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
        let mut cx_2_8235: i64 = 0;
        let mut cy_2_8236: i64 = 0;
        let mut col_2_8237: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8240: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8235 = i64f(m::round(cx_4487));;
        cy_2_8236 = i64f(m::round(cy_4488));;
        col_2_8237 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8236 - r_4489));
        y1_4493 = 63.min((cy_2_8236 + r_4489));
        x0_4494 = 0.max((cx_2_8235 - r_4489));
        x1_4495 = 127.min((cx_2_8235 + r_4489));
        R_4496 = (col_2_8237.get(0) * a_4490);
        G_4497 = (col_2_8237.get(1) * a_4490);
        Q_4498 = (col_2_8237.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8235) * (x_4499 - cx_2_8235)) + ((y_4500 - cy_2_8236) * (y_4500 - cy_2_8236)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8240 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8240))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8240))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8240))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_1009(&self, M_6283: &R<S29>) {
        self.g_SKYM_5812.r().setif(M_6283.d[0].get(), 1);;
    }

    fn f_anon_1010(&self, M_6283: &R<S29>) {
        self.g_SKYM_5812.r().setif(M_6283.d[1].get(), 1);;
    }

    fn f_anon_1011(&self, M_6283: &R<S29>) {
        self.g_SKYM_5812.r().setif(M_6283.d[2].get(), 1);;
    }

    fn f_anon_1012(&self, M_6283: &R<S29>) {
        self.g_SKYM_5812.r().setif(M_6283.d[3].get(), 1);;
    }

    fn f_anon_1013(&self, M_6283: &R<S29>) {
        self.g_SKYM_5812.r().setif(M_6283.d[4].get(), 1);;
    }

    fn f_anon_1014(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[5].get(), 1);;
    }

    fn f_anon_1015(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[6].get(), 1);;
    }

    fn f_anon_1016(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[7].get(), 1);;
    }

    fn f_anon_1017(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[8].get(), 1);;
    }

    fn f_anon_1018(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[9].get(), 1);;
    }

    fn f_anon_1019(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[10].get(), 2);;
    }

    fn f_anon_1020(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[11].get(), 2);;
    }

    fn f_anon_1021(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[12].get(), 2);;
    }

    fn f_anon_1022(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[13].get(), 2);;
    }

    fn f_anon_1023(&self, M_6283: &R<S29>) {
        self.g_GND_5815.r().setif(M_6283.d[14].get(), 2);;
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_TABLES_1008(&self, M_6283: &R<S29>) {
        let l_g_FGA_5818 = self.g_FGA_5818.sl();
        let mut q_6284: Sym = Sym(0);
        let mut x_6285: i64 = 0;
        let mut y_6286: i64 = 0;
        let mut c_6287: Arr<f64> = <Arr<f64>>::u();
        let mut d_6288: f64 = f64::NAN;
        let mut c_3_9034: f64 = f64::NAN;
        let mut c_4_9035: f64 = f64::NAN;
        self.g_SKYM_5812.set(Ta::<u8>::new(256.0));;
        self.g_CAP_5813.set(Ta::<u8>::new(256.0));;
        self.g_GND_5815.set(Ta::<u8>::new(256.0));;
        self.g_LITC_5814.set(Ta::<f32>::new(768.0));;
        self.f_anon_1009(&M_6283); self.f_anon_1010(&M_6283); self.f_anon_1011(&M_6283); self.f_anon_1012(&M_6283); self.f_anon_1013(&M_6283);
        self.f_anon_1014(&M_6283); self.f_anon_1015(&M_6283); self.f_anon_1016(&M_6283); self.f_anon_1017(&M_6283); self.f_anon_1018(&M_6283);
        self.f_anon_1019(&M_6283); self.f_anon_1020(&M_6283); self.f_anon_1021(&M_6283); self.f_anon_1022(&M_6283); self.f_anon_1023(&M_6283);
        { let t3 = self.g_GND_5815.get(); let t4 = M_6283.d[15].get(); let t5 = { let t0 = self.g_GND_5815.get(); let t1 = M_6283.d[16].get(); let t2 = 3; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); };
        { let t9 = self.g_GND_5815.get(); let t10 = M_6283.d[17].get(); let t11 = { let t6 = self.g_GND_5815.get(); let t7 = M_6283.d[18].get(); let t8 = 4; t6.setif(t7, t8); t8 }; t9.setif(t10, t11); };
        let t12 = M_6283.clone();
        'l1: for k_ in t12.ord.keys(&[Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(140), Sym(141), Sym(142), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252)]) {
            let on_ = match k_ { _ => !t12.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6284 = k_;
                if self.g_PAP_5750.dg(q_6284).some() {
                    d_6288 = self.g_DEP_5754.dg(q_6284);;
                    l_g_FGA_5818.setf(M_6283.dg(q_6284), (if (d_6288 < 0.4) { 0.0 } else { (if (d_6288 < 0.95) { 0.5 } else { { let t13 = self.g_FOGA_5830.dg(q_6284); if tr(t13) { t13 } else { 0.08 } } }) }));;
                    self.g_CAP_5813.r().setif(M_6283.dg(q_6284), (if re_test("^(roo|rot|rod|but|olm|pst)$", &self.st.str(q_6284)) { 1 } else { 0 }));;
                    c_6287 = self.f_C_1(&{ let t14 = self.g_PAP_5750.dg(q_6284)._1_.get(); if t14.some() { t14 } else { Arr::of(vec![128.0, 128.0, 128.0]) } });;
                    self.g_LITC_5814.r().setf((M_6283.dg(q_6284) * 3.0), m::min(255.0, ((c_6287.get(0) * 1.02) + 6.0)));;
                    self.g_LITC_5814.r().setf(((M_6283.dg(q_6284) * 3.0) + 1.0), (c_6287.get(1) * 0.89));;
                    self.g_LITC_5814.r().setf(((M_6283.dg(q_6284) * 3.0) + 2.0), (c_6287.get(2) * 0.68));;
                }
        }
        self.g_LMG_5816.set(Ta::<f32>::new(((128 * 64) as f64)));;
        self.g_LMD_5817.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6286 = 0;;
        'l2: while (y_6286 < 64) {
            x_6285 = 0;;
            'l3: while (x_6285 < 128) {
                c_3_9034 = m::min(m::sqrt(((((x_6285 - 61) * (x_6285 - 61)) + ((y_6286 - 43) * (y_6286 - 43))) as f64)), (2.0 + m::sqrt(((((x_6285 - 102) * (x_6285 - 102)) + ((y_6286 - 43) * (y_6286 - 43))) as f64))));;
                { let t15 = self.g_LMG_5816.get(); let t16 = ((y_6286 * 128) + x_6285); let t17 = self.f_clamp_2_3((1.14 - (c_3_9034 / 42.0)), 0.3, 1); t15.set(t16, t17); };
                c_4_9035 = m::sqrt(((((x_6285 - 75) * (x_6285 - 75)) as f64) + ((((y_6286 - 31) * (y_6286 - 31)) as f64) * 1.3)));;
                { let t18 = self.g_LMD_5817.get(); let t19 = ((y_6286 * 128) + x_6285); let t20 = self.f_clamp_2_3((1.12 - (c_4_9035 / 46.0)), 0.15, 1); t18.set(t19, t20); };
                x_6285 = x_6285 + 1;
            }
            y_6286 = y_6286 + 1;
        }
    }

    fn f_MIX3_942(&self, f_5911: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_5912: &R<S8>, w3_5913: [f64; 3]) -> Arr<f64> {
        let mut i_5914: i64 = 0;
        let mut h_5915: i64 = 0;
        let mut r_5916: [f64; 3] = <[f64; 3]>::u();
        let mut c_5917: Arr<f64> = <Arr<f64>>::u();
        let mut s_5918: f64 = f64::NAN;
        let mut w_5919: f64 = f64::NAN;
        r_5916 = [0.1, 0.1, 0.1];
        s_5918 = 1e-7;
        i_5914 = 0;;
        'l1: while (i_5914 < 12) {
            if (S_5912.W_.r().get(i_5914) > 0.02) {
                h_5915 = 0;;
                'l2: while (h_5915 < 3) {
                    'c2: {
                        w_5919 = (S_5912.W_.r().get(i_5914) * vg(&w3_5913, h_5915));;
                        if (w_5919 < 0.01) {
                            break 'c2;
                        }
                        c_5917 = (f_5911.f())(self, (i_5914 as f64), (h_5915 as f64));;
                        {  let t0 = r_5916[0]; let t1 = (t0 + (c_5917.get(0) * w_5919)); r_5916[0] = t1;  };
                        {  let t2 = r_5916[1]; let t3 = (t2 + (c_5917.get(1) * w_5919)); r_5916[1] = t3;  };
                        {  let t4 = r_5916[2]; let t5 = (t4 + (c_5917.get(2) * w_5919)); r_5916[2] = t5;  };
                        s_5918 = (s_5918 + w_5919);;
                    }
                    h_5915 = h_5915 + 1;
                }
            }
            i_5914 = i_5914 + 1;
        }
        return Arr::<f64>::of(vec![(r_5916[0] / s_5918), (r_5916[1] / s_5918), (r_5916[2] / s_5918)]);
    }

    fn f_SCOL_943(&self, k_5920: Sym, S_5921: &R<S8>, w3_5922: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_942(&{ let k_5920 = k_5920.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5923: f64 = a0_; let mut h_5924: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_5923))).atf(h_5924).dg(k_5920));
 } }); FnV::of(r_) }, &S_5921, w3_5922);
    }

    fn f_inZone_140_0(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7155: i64 = 0;
        let mut y_2_7156: i64 = 0;
        x_2_7155 = x_1314;;
        y_2_7156 = y_1315;;
        return (((((x_2_7155 >= 0) && (y_2_7156 >= 0)) && (x_2_7155 < 128)) && (y_2_7156 < 64)) && (l_g_ZONE_130.geti(((y_2_7156 * 128) + x_2_7155)) == 1));
    }

    fn f_blend_941_0(&self, o_5908: i64, c_5909: [f64; 3], a_5910: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5908; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5909[0] - (l_g_fb_5.geti(o_5908) as f64)) * a_5910)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5908 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5909[1] - (l_g_fb_5.geti((o_5908 + 1)) as f64)) * a_5910)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5908 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5909[2] - (l_g_fb_5.geti((o_5908 + 2)) as f64)) * a_5910)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_1031(&self, S_6360: &R<S8>, a_6361: f64, a2_6362: f64) {
        let mut i_6363: i64 = 0;
        let mut r_6364: RngF = <RngF>::u();
        let mut s_6365: f64 = f64::NAN;
        let mut x_6366: i64 = 0;
        let mut y_6367: i64 = 0;
        let mut c_6368: [f64; 3] = <[f64; 3]>::u();
        let mut q_6369: f64 = f64::NAN;
        let mut z_6370: f64 = f64::NAN;
        let mut rot_6371: f64 = f64::NAN;
        let mut cs_6372: f64 = f64::NAN;
        let mut sn_6373: f64 = f64::NAN;
        let mut dx_6374: i64 = 0;
        let mut dy_6375: i64 = 0;
        let mut u_6376: f64 = f64::NAN;
        let mut v_6377: f64 = f64::NAN;
        let mut o_6378: i64 = 0;
        let mut t_6379: f64 = f64::NAN;
        let mut i_3_9072: i64 = 0;
        let mut s_3_9074: [f64; 4] = <[f64; 4]>::u();
        let mut y_3_9076: i64 = 0;
        let mut x_3_9078: i64 = 0;
        let mut z_3_9086: bool = false;
        rot_6371 = (S_6360.T_.get() * 0.026);
        cs_6372 = m::cos(rot_6371);
        sn_6373 = m::sin(rot_6371);
        if !self.g_STL_5840.get().some() {
            r_6364 = RngF::of(41.0);;
            self.g_STL_5840.set(Arr::<[f64; 4]>::of(vec![]));;
            i_6363 = 0;;
            'l1: while (i_6363 < 330) {
                s_6365 = (4.0 + (92.0 * m::pow(r_6364.clone().next(), 0.75)));;
                let _ = self.g_STL_5840.get().push([s_6365, (r_6364.clone().next() * 6.283185307179586), r_6364.clone().next(), 0.0]);
                i_6363 = i_6363 + 1;
            }
            let _ = { let t0 = self.g_STL_5840.get(); t0.push([27.0, 0.05, 0.99, 1.0]); t0.push([80.0, (-0.12), 0.99, 0.0]); t0.push([15.0, 2.4, 0.97, 0.0]); t0.push([33.0, 3.6, 0.97, 0.0]); t0.len() };
        }
        if (a2_6362 > 0.02) {
            y_6367 = 0;;
            'l2: while (y_6367 < 47) {
                x_6366 = 0;; o_6378 = ((y_6367 * 128) * 3);;
                'l3: while (x_6366 < 128) {
                    'c3: {
                        if !(self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6366, y_6367))) != 0) {
                            break 'c3;
                        }
                        dx_6374 = (x_6366 - 38);;
                        dy_6375 = (y_6367 - 17);;
                        u_6376 = (((dx_6374 as f64) * cs_6372) + ((dy_6375 as f64) * sn_6373));;
                        v_6377 = (((((dy_6375 as f64) * cs_6372) - ((dx_6374 as f64) * sn_6373)) - 9.0) + (5.0 * m::sin(((u_6376 * 0.045) + 1.0))));;
                        t_6379 = m::abs((v_6377 + (1.3 * self.f_torn_737(((u_6376 * 0.4) + 90.0)))));;
                        if (t_6379 > 10.0) {
                            break 'c3;
                        }
                        z_6370 = (if ((t_6379 < (3.0 + (self.f_torn_737(((u_6376 * 0.33) + 40.0)) * 0.8))) && (m::abs(((v_6377 - 0.8) - (0.8 * self.f_torn_737((u_6376 * 0.21))))) > 0.8)) { 0.62 } else { (if (t_6379 < 6.2) { 0.38 } else { 0.18 }) });;
                        if self.f_inZone_140_0(x_6366, y_6367) {
                            z_6370 = (z_6370 * 0.62);;
                        }
                        self.f_blend_941_0(o_6378, self.g_MWC_5842, (z_6370 * a2_6362));
                    }
                    x_6366 = x_6366 + 1; o_6378 = (o_6378 + 3);;
                }
                y_6367 = y_6367 + 1;
            }
        }
        i_3_9072 = 0;;
        'l4: while (i_3_9072 < self.g_STL_5840.r().len()) {
            'c4: {
                s_3_9074 = self.g_STL_5840.r().get(i_3_9072);;
                x_3_9078 = i64f(m::round((38.0 + (s_3_9074[0] * m::cos((s_3_9074[1] + rot_6371))))));;
                y_3_9076 = i64f(m::round((17.0 + (s_3_9074[0] * m::sin((s_3_9074[1] + rot_6371))))));;
                if (((((x_3_9078 < 0) || (y_3_9076 < 0)) || (x_3_9078 > 127)) || (y_3_9076 > 46)) || !(self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9078, y_3_9076))) != 0)) {
                    break 'c4;
                }
                if (((x_3_9078 - 117).abs() < 8) && ((y_3_9076 - 19).abs() < 8)) {
                    break 'c4;
                }
                z_3_9086 = self.f_inZone_140_0(x_3_9078, y_3_9076);;
                if (z_3_9086 && (s_3_9074[2] < 0.4)) {
                    break 'c4;
                }
                c_6368 = (if (s_3_9074[3] == 1.0) { [255.0, 214.0, 130.0] } else { (if (s_3_9074[3] == 2.0) { [255.0, 176.0, 140.0] } else { self.g_STC_5825 }) });;
                q_6369 = ((a_6361 * m::min(1.0, (0.45 + (0.6 * s_3_9074[2])))) * (if z_3_9086 { 0.6 } else { 1.0 }));;
                self.f_blend_941_0((((y_3_9076 * 128) + x_3_9078) * 3), c_6368, q_6369);
                if ((((s_3_9074[2] > 0.9) && !z_3_9086) && (x_3_9078 < 126)) && (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_3_9078 + 1), y_3_9076))) != 0)) {
                    self.f_blend_941_0(((((y_3_9076 * 128) + x_3_9078) + 1) * 3), c_6368, (q_6369 * (if tr(s_3_9074[3]) { 1.0 } else { 0.5 })));
                    if (tr(s_3_9074[3]) && (y_3_9076 < 46)) {
                        if (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9078, (y_3_9076 + 1)))) != 0) {
                            self.f_blend_941_0(((((y_3_9076 + 1) * 128) + x_3_9078) * 3), c_6368, q_6369);
                        }
                        if (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_3_9078 + 1), (y_3_9076 + 1)))) != 0) {
                            self.f_blend_941_0((((((y_3_9076 + 1) * 128) + x_3_9078) + 1) * 3), c_6368, (q_6369 * 0.8));
                        }
                    }
                }
            }
            i_3_9072 = i_3_9072 + 1;
        }
    }

    fn f_COMET_1032(&self, S_6380: &R<S8>, a_6381: f64) {
        let mut X_6382: f64 = f64::NAN;
        let mut Y_6383: f64 = f64::NAN;
        let mut i_6384: i64 = 0;
        let mut j_6385: f64 = f64::NAN;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut w_6388: f64 = f64::NAN;
        let mut i_2_9089: i64 = 0;
        let mut x_3_9093: i64 = 0;
        let mut y_3_9095: i64 = 0;
        X_6382 = ((((S_6380.T_.get() * 0.8) + 24.0) % 104.0) - 14.0);
        Y_6383 = (34.0 - (X_6382 * 0.16));
        if (a_6381 < 0.02) {
            return;
        }
        i_6384 = 15;;
        'l1: while (i_6384 >= 0) {
            w_6388 = ((i_6384 as f64) * 0.17);;
            j_6385 = (-w_6388);;
            'l2: while (j_6385 <= w_6388) {
                'c2: {
                    x_6386 = i64f(m::round(((X_6382 + ((i_6384 as f64) * 0.86)) - (j_6385 * 0.5))));;
                    y_6387 = i64f(m::round(((Y_6383 - ((i_6384 as f64) * 0.5)) - (j_6385 * 0.86))));;
                    if ((((x_6386 < 0) || (y_6387 < 0)) || (x_6386 > 60)) || !(self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6386, y_6387))) != 0)) {
                        break 'c2;
                    }
                    self.f_blend_941_0((((y_6387 * 128) + x_6386) * 3), (if (i_6384 < 2) { self.g_WHT_5824 } else { [190.0, 232.0, 255.0] }), (a_6381 * (if (i_6384 < 2) { 1.0 } else { (0.75 * (1.0 - ((i_6384 as f64) / 17.0))) })));
                }
                j_6385 = j_6385 + 1.0;
            }
            i_6384 = i_6384 - 1;
        }
        i_2_9089 = 0;;
        'l3: while (i_2_9089 < 4) {
            x_3_9093 = (i64f(m::round(X_6382)) + (i32i(i_2_9089) & i32i(1)));;
            y_3_9095 = (i64f(m::round(Y_6383)) + (i32i(i_2_9089) >> (1 & 31)));;
            if (((x_3_9093 >= 0) && (x_3_9093 < 61)) && (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9093, y_3_9095))) != 0)) {
                self.f_blend_941_0((((y_3_9095 * 128) + x_3_9093) * 3), self.g_WHT_5824, a_6381);
            }
            i_2_9089 = i_2_9089 + 1;
        }
    }

    fn f_blend_941_1(&self, o_5908: i64, c_5909: &Arr<f64>, a_5910: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5908; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5909.get(0) - (l_g_fb_5.geti(o_5908) as f64)) * a_5910)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5908 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5909.get(1) - (l_g_fb_5.geti((o_5908 + 1)) as f64)) * a_5910)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5908 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5909.get(2) - (l_g_fb_5.geti((o_5908 + 2)) as f64)) * a_5910)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_1067(&self, c_6681: &Arr<f64>, a_6682: f64, x0_6683: i64, y0_6684: i64, rx_6685: i64, ry_6686: i64) {
        let mut x_6687: i64 = 0;
        let mut y_6688: i64 = 0;
        let mut u_6689: f64 = f64::NAN;
        let mut o_6690: i64 = 0;
        y_6688 = 8;;
        'l1: while (y_6688 < 46) {
            x_6687 = 0;; o_6690 = ((y_6688 * 128) * 3);;
            'l2: while (x_6687 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6687, y_6688))) > 0.3) {
                        break 'c2;
                    }
                    u_6689 = (1.0 - m::sqrt((((((x_6687 - x0_6683) * (x_6687 - x0_6683)) as f64) / ((rx_6685 * rx_6685) as f64)) + ((((y_6688 - y0_6684) * (y_6688 - y0_6684)) as f64) / ((ry_6686 * ry_6686) as f64)))));;
                    if (u_6689 > 0.0) {
                        self.f_blend_941_1(o_6690, &c_6681, (a_6682 * m::min(1.0, (u_6689 * 1.4))));
                    }
                }
                x_6687 = x_6687 + 1; o_6690 = (o_6690 + 3);;
            }
            y_6688 = y_6688 + 1;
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

    fn f_make_595(&self, c_3777: &R<S49>) -> R<S22> {
        let mut f_3778: R<S22> = <R<S22>>::u();
        f_3778 = R::new(S22 { m_: JC::new(<R<S50>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(254)) { 1.0 } else { (if (c_3777.size_.get() == Sym(255)) { 0.66 } else { (if (c_3777.size_.get() == Sym(256)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7914: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7914 = (K_3783 - 1);;
        'l2: while (i_2_7914 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7914) * ((i_2_7914 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7914);;
            o_3795.set(i_2_7914, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7914 = i_2_7914 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(257) } };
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
        let mut j_2_7898: i64 = 0;
        let mut f_2_7899: f64 = f64::NAN;
        let mut g_2_7900: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7899 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7900 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7898 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7899)) + (l_g_NZ_3703.get((a_3745 + j_2_7898)) * f_2_7899)) * (1.0 - g_2_7900)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7899)) + (l_g_NZ_3703.get((b_3746 + j_2_7898)) * f_2_7899)) * g_2_7900));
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
        let mut m_3824: R<S50> = <R<S50>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_7917: i64 = 0;
        let mut y_3_7918: i64 = 0;
        let mut y_4_7919: i64 = 0;
        let mut y_5_7920: i64 = 0;
        let mut y_6_7921: i64 = 0;
        let mut x_3_7923: i64 = 0;
        let mut x_4_7924: i64 = 0;
        let mut x_5_7925: i64 = 0;
        let mut d_3_7927: f64 = f64::NAN;
        let mut c_3_7929: i64 = 0;
        let mut c_4_7930: i64 = 0;
        let mut c_5_7931: i64 = 0;
        let mut b_3_7933: f64 = f64::NAN;
        let mut a_3_7935: f64 = f64::NAN;
        let mut a_4_7936: f64 = f64::NAN;
        let mut i_3_7938: i64 = 0;
        let mut i_4_7939: i64 = 0;
        let mut i_5_7940: i64 = 0;
        let mut p_3_7942: i64 = 0;
        let mut p_4_7943: f64 = f64::NAN;
        let mut j_3_7945: i64 = 0;
        let mut j_4_7946: i64 = 0;
        let mut q_3_7948: i64 = 0;
        let mut q_4_7949: f64 = f64::NAN;
        let mut g_3_7951: i64 = 0;
        let mut g_4_7952: f64 = f64::NAN;
        let mut g_5_7953: f64 = f64::NAN;
        let mut g_6_7954: f64 = f64::NAN;
        let mut g_7_7955: f64 = f64::NAN;
        let mut g_8_7956: f64 = f64::NAN;
        let mut e_3_7958: f64 = f64::NAN;
        let mut e_4_7959: R<S51> = <R<S51>>::u();
        let mut hi_3_7962: f64 = f64::NAN;
        let mut lo_3_7964: f64 = f64::NAN;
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
                g_3_7951 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_7951, (a_3813 / d_3816));;
                    H_3822.set(g_3_7951, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_7951, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_7958 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_7958 > 1.01) {
            i_3_7938 = 0;;
            'l5: while (i_3_7938 < A_3821.len()) {
                { let t0 = i_3_7938; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_7938) - 0.45) * e_3_7958)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7938; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_7938) - 0.4) * e_3_7958)), 0, 1); U_3823.set(t2, t3); };
                i_3_7938 = i_3_7938 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S50 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S51>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7923 = 0;;
        'l6: while (x_3_7923 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7923; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7923; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7917 = 0;;
            'l7: while (y_2_7917 < h_3806) {
                if (A_3821.get(((((y_2_7917 + 1) * s_3807) + x_3_7923) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7923) < 0) {
                        m_3824.ty_.r().seti(x_3_7923, y_2_7917);;
                    }
                    m_3824.by_.r().seti(x_3_7923, y_2_7917);;
                }
                y_2_7917 = y_2_7917 + 1;
            }
            x_3_7923 = x_3_7923 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S51>>::of(vec![]));;
        i_4_7939 = 0;;
        'l8: while (i_4_7939 < 2) {
            c_3_7929 = 0;; y_3_7918 = 1;;
            'l9: while (y_3_7918 <= h_3806) {
                if (A_3821.get(((y_3_7918 * s_3807) + (if (i_4_7939 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7929 = c_3_7929 + 1;
                }
                y_3_7918 = y_3_7918 + 1;
            }
            q_3_7948 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7939; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7929 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_7929 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7959 = R::new(S51 { p_: JC::new(Ta::<i32>::new(((q_3_7948 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7948 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7948 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7948 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_7959.clone());
            d_3_7927 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7939 * 40) as f64));;
            x_4_7924 = 0;;
            'l10: while (x_4_7924 < q_3_7948) {
                u_3802 = (((x_4_7924 as f64) + 0.5) / (q_3_7948 as f64));;
                j_3_7945 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7924 as f64) * 1.35)))));;
                if (i_4_7939 != 0) {
                    j_3_7945 = ((w_3805 - 1) - j_3_7945);;
                }
                g_4_7952 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7935 = self.f_cl_590_1((m::pow(g_4_7952, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7924 as f64) * 0.17) / sx_3803) + d_3_7927), 3.0) * 2.0) + self.f_nz_591(((((x_4_7924 as f64) * 0.45) / sx_3803) + d_3_7927), 9.0))))), 0.05, 1);;
                a_4_7936 = (1.0 - ((1.0 - a_3_7935) * m::min(1.0, ((x_4_7924 as f64) / 3.0))));;
                b_3_7933 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7924 as f64) * 0.09) / sx_3803) + d_3_7927), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7919 = (h_3806 - 1);;
                'l11: while (y_4_7919 >= 0) {
                    if (A_3821.get(((((y_4_7919 + 1) * s_3807) + j_3_7945) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7919 as f64);;
                        }
                        lo_3826 = (y_4_7919 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7919 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7919 = y_4_7919 - 1;
                }
                if ((x_4_7924 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7924 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_7959.m_.r().set(x_4_7924, (0.85 * m::min(1.0, (((x_4_7924 + 1) as f64) / 4.0))));;
                y_5_7920 = 0;;
                'l12: while (y_5_7920 < h_3806) {
                    'c12: {
                        g_5_7953 = (b_3_7933 + ((((y_5_7920 as f64) + 0.5) - b_3_7933) / (if ((y_5_7920 as f64) < b_3_7933) { a_4_7936 } else { (0.2 + (0.8 * a_4_7936)) })));;
                        p_3_7942 = i64f(m::floor(g_5_7953));;
                        if (((p_3_7942 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7942 > (-5))) {
                            p_3_7942 = 0;;
                        }
                        c_4_7930 = ((y_5_7920 * q_3_7948) + x_4_7924);;
                        if ((p_3_7942 < 0) || (p_3_7942 >= h_3806)) {
                            e_4_7959.k_.r().seti(c_4_7930, 0);;
                            break 'c12;
                        }
                        e_4_7959.p_.r().seti(c_4_7930, ((p_3_7942 * w_3805) + j_3_7945));;
                        g_6_7954 = ((0.5 + (self.f_nz_591((((((x_4_7924 as f64) * 0.1) / sx_3803) + ((y_5_7920 as f64) * 0.05)) + d_3_7927), ((((y_5_7920 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7924 as f64) * 0.31) / sx_3803) + d_3_7927), ((((y_5_7920 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_7959.k_.get(); let t15 = c_4_7930; let t16 = self.f_cl_590_0((((g_6_7954 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7942 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_7959.k_.get(); let t18 = c_4_7930; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7924 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7955 = self.f_cl_590_0((((p_3_7942 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_7959.v_.get(); let t22 = c_4_7930; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7955)) + (0.4 * self.f_nz_591(((((x_4_7924 as f64) * 0.13) / sx_3803) + d_3_7927), ((((y_5_7920 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7939 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7920 = y_5_7920 + 1;
                }
                x_4_7924 = x_4_7924 + 1;
            }
            i_4_7939 = i_4_7939 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7940 = 0;;
        'l13: while (i_5_7940 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7940)) {
                y_6_7921 = 0;;
                'l14: while (y_6_7921 < h_3806) {
                    'c14: {
                        x_5_7925 = 0;;
                        'l15: while ((x_5_7925 < w_3805) && (A_3821.get((((y_6_7921 + 1) * s_3807) + (if (i_5_7940 != 0) { (w_3805 - x_5_7925) } else { (x_5_7925 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7921 * w_3805) + (if (i_5_7940 != 0) { ((w_3805 - 1) - x_5_7925) } else { x_5_7925 })), 1);;
                            x_5_7925 = x_5_7925 + 1;
                        }
                        if (x_5_7925 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7946 = 0;;
                        'l16: while ((j_4_7946 < 26) && ((x_5_7925 + j_4_7946) < w_3805)) {
                            c_5_7931 = (if (i_5_7940 != 0) { (((w_3805 - 1) - x_5_7925) - j_4_7946) } else { (x_5_7925 + j_4_7946) });;
                            g_8_7956 = ((0.45 + (self.f_nz_591(((((c_5_7931 as f64) * 0.09) / sx_3803) + ((i_5_7940 * 40) as f64)), ((((y_6_7921 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7931 as f64) * 0.3) / sx_3803), ((((y_6_7921 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7921 * w_3805) + c_5_7931); let t26 = m::max(m_3824.F_.r().get(((y_6_7921 * w_3805) + c_5_7931)), (1.0 - self.f_cl_590_0((((j_4_7946 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_7956, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7921 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7931 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_7921 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7946 = j_4_7946 + 1;
                        }
                    }
                    y_6_7921 = y_6_7921 + 1;
                }
            }
            i_5_7940 = i_5_7940 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7943 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_7949 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7943) + (((v3_3801 - 0.5) * q_4_7949) * 0.4)));;
        lo_3_7964 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_7962 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_7964 = { let a_ = f_3796.rest_.get(); hi_3_7962 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_7964, hi_3_7962))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S50> = <R<S50>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_7965: f64 = f64::NAN;
        let mut p_2_7966: i64 = 0;
        let mut p_3_7967: f64 = f64::NAN;
        let mut p_4_7968: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7969: i64 = 0;
        let mut a_3_7970: f64 = f64::NAN;
        let mut u_2_7971: f64 = f64::NAN;
        let mut u_3_7972: f64 = f64::NAN;
        let mut u_4_7973: f64 = f64::NAN;
        let mut i_3_7975: i64 = 0;
        let mut k_3_7977: f64 = f64::NAN;
        let mut k_4_7978: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7965 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_7965 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7965) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_7965);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_7965);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_7965 < 0.004)) {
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
        if ((w_2_7965 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_7965 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_7969 = 0;;
            'l1: while (a_2_7969 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_7969 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_7966 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_7966 > 0) && ((p_2_7966 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_7966) - m_3838.ty_.r().geti(p_2_7966)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7969 = a_2_7969 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_7967 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_7967) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_7967) as f64)) + (((m_3838.by_.r().getif(p_3_7967) - m_3838.ty_.r().getif(p_3_7967)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_7970 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_7968 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_7968 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7975 = 0;;
            'l2: while (i_3_7975 < p_4_7968.len()) {
                'c2: {
                    u_2_7971 = (f_3830.ub_.get() - p_4_7968.at(i_3_7975)[0]);;
                    if (u_2_7971 < 0.0) {
                        break 'c2;
                    }
                    u_3_7972 = ((if (u_2_7971 < 0.07) { (u_2_7971 / 0.07) } else { m::exp(((-(u_2_7971 - 0.07)) * 4.2)) }) * p_4_7968.at(i_3_7975)[1]);;
                    if (u_3_7972 >= a_3_7970) {
                        a_3_7970 = u_3_7972;;
                        {  let t16 = ((if (((i_3_7975 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_7975) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_7975 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_7975 = i_3_7975 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_7973 = ((f_3830.ub_.get() - p_4_7968.at(1)[0]) - 0.03);;
                k_3_7977 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_7973 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_7973 < k_3_7977) { 1.0 } else { m::exp(((-(u_4_7973 - k_3_7977)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7978 = (self.f_cl_590_0(((w_2_7965 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_7970 < 0.02) { 1e-9 } else { (a_3_7970 * k_4_7978) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7978)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_945(&self, nm_5925: Sym, S_5926: &R<S8>, w3_5927: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_942(&{ let nm_5925 = nm_5925.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5928: f64 = a0_; let mut h_5929: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5752.dg(w_.g_WXN_4055.getf(i_5928))).dg(nm_5925)).getf(h_5929));
 } }); FnV::of(r_) }, &S_5926, w3_5927);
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
        let mut u_2_7995: f64 = f64::NAN;
        let mut u_4_7997: f64 = f64::NAN;
        let mut n_2_7999: i64 = 0;
        let mut n_3_8000: i64 = 0;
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
                n_2_7999 = 0;;
                'l3: while (n_2_7999 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_7999), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_7999) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_7999) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_7999) * hw_3877[2])));;
                    n_2_7999 = n_2_7999 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_7995 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_7995)) + (self.f_lum_601(&b_3886) * u_2_7995)));;
                    n_3_8000 = 0;;
                    'l4: while (n_3_8000 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8000) * (1.0 - u_2_7995)) + (b_3886.get(n_3_8000) * u_2_7995)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8000); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8000))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8000 = n_3_8000 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_7997 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_7997)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_7997)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_7997)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S22>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S50> = <R<S50>>::u();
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
        let mut q_2_7982: f64 = f64::NAN;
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
                    q_2_7982 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_7982) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_7982 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_7982 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_7982 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_7982) * a_3862) + (H_3849.getf((q_2_7982 + 1.0)) * b_3863)) + (H_3849.getf((q_2_7982 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_7982 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_7982) * a_3862) + (U_3850.getf((q_2_7982 + 1.0)) * b_3863)) + (U_3850.getf((q_2_7982 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_7982 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S50> = <R<S50>>::u();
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
        let mut m_3919: R<S50> = <R<S50>>::u();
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
        let mut lean_2_8018: f64 = f64::NAN;
        let mut run_2_8019: i64 = 0;
        let mut x_3_8021: i64 = 0;
        let mut k_3_8023: i64 = 0;
        let mut k_4_8024: f64 = f64::NAN;
        let mut k_5_8025: i64 = 0;
        let mut k_6_8026: i64 = 0;
        let mut k_7_8027: i64 = 0;
        let mut y0_3_8029: f64 = f64::NAN;
        let mut g_3_8031: f64 = f64::NAN;
        let mut n_3_8033: f64 = f64::NAN;
        let mut y_3_8036: f64 = f64::NAN;
        let mut y_4_8037: i64 = 0;
        let mut v_3_8039: f64 = f64::NAN;
        let mut v_4_8040: f64 = f64::NAN;
        let mut xx_2_8041: f64 = f64::NAN;
        let mut d_2_8042: i64 = 0;
        let mut i_3_8044: i64 = 0;
        let mut bn_3_8046: i64 = 0;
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
        x_3_8021 = best_3939;;
        k_3_8023 = (x_3_8021 - X_3915);;
        y0_3_8029 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8023) as f64));;
        g_3_8031 = self.f_gnd_603_0(&f_3914, x_3_8021);;
        f_3914.bx_.set((x_3_8021 as f64));;
        f_3914.by_.set(y0_3_8029);;
        n_3_8033 = (g_3_8031 - y0_3_8029);;
        lean_2_8018 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8039 = 0.0;;
        run_2_8019 = 0;;
        xx_3941 = (x_3_8021 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8036 = (y0_3_8029 - 3.0);;
        'l3: while (y_3_8036 < g_3_8031) {
            if ({ let o_ = run_2_8019; run_2_8019 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8021 as f64))) > (3.0 + (n_3_8033 * 0.2))) { (if (xx_3941 > (x_3_8021 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8024 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8039 = (((d_3928 as f64) * (if (k_4_8024 < 0.3) { 0.2 } else { (if (k_4_8024 < 0.65) { 0.5 } else { (if (k_4_8024 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8018);;
                run_2_8019 = (if ((v_3_8039 * v_3_8039) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8039), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8025 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8036, (if (y_3_8036 < y0_3_8029) { (0.35 + (0.2 * ((y_3_8036 - y0_3_8029) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8025 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8025 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8025) {
                    self.f_put_606(bn_3932, y_3_8036, (if (y_3_8036 < y0_3_8029) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8025 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8036, v_3_8039]);
            y_3_8036 = y_3_8036 + 1.0;
        }
        bn_3_8046 = (if (n_3_8033 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8044 = 0;;
        'l5: while (i_3_8044 < bn_3_8046) {
            'c5: {
                k_6_8026 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8044 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8046 as f64))) * n_3_8033))));;
                if (k_6_8026 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8026)[0];;
                by_3934 = S_3937.at(k_6_8026)[1];;
                d_2_8042 = (if ((i_3_8044 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8042 = (-d_2_8042);;
                }
                len_3935 = m::min(((g_3_8031 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8033)))) as f64));;
                v_4_8040 = ((d_2_8042 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8041 = (bx_3933 + (d_2_8042 as f64));;
                y_4_8037 = 1;;
                'l6: while ((y_4_8037 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8041)), (by_3934 + (y_4_8037 as f64)), (0.72 - ((0.5 * (y_4_8037 as f64)) / len_3935)), &f_3914);
                    k_7_8027 = i64f(m::round(xx_2_8041));;
                    xx_2_8041 = (xx_2_8041 + (v_4_8040 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8041)) - k_7_8027)).abs() > 1) && ((y_4_8037 as f64) < len_3935)) {
                        self.f_put_606((k_7_8027 + d_2_8042), (by_3934 + (y_4_8037 as f64)), (0.66 - ((0.5 * (y_4_8037 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8037 = y_4_8037 + 1;
                }
            }
            i_3_8044 = i_3_8044 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6749: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6749 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6749; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6749) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6749 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6749 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6749 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6749 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8054: f64 = f64::NAN;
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
                    q_2_8054 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8054)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8054)), (hb_3965 + ((246.0 - hb_3965) * q_2_8054)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S22>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S50> = <R<S50>>::u();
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
        let mut E_4005: R<S51> = <R<S51>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8056: f64 = f64::NAN;
        let mut R_2_8057: f64 = f64::NAN;
        let mut x_3_8060: f64 = f64::NAN;
        let mut x_4_8061: f64 = f64::NAN;
        let mut v_3_8063: f64 = f64::NAN;
        let mut v_4_8064: f64 = f64::NAN;
        let mut v_5_8065: f64 = f64::NAN;
        let mut v_6_8066: f64 = f64::NAN;
        let mut v_7_8067: f64 = f64::NAN;
        let mut v_8_8068: f64 = f64::NAN;
        let mut y_3_8070: f64 = f64::NAN;
        let mut y_4_8071: f64 = f64::NAN;
        let mut E_2_8073: R<S51> = <R<S51>>::u();
        let mut q_2_8074: f64 = f64::NAN;
        let mut p_3_8076: f64 = f64::NAN;
        let mut j_3_8079: f64 = f64::NAN;
        let mut i_3_8083: f64 = f64::NAN;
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
            R_2_8057 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8063 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8057);;
                if (v_3_8063 > 0.0) {
                    v_3_8063 = (v_3_8063 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8063) * v_3_8063)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8070 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8070 < h_3985) && ((y_3_8070 + Y_3987) < f_3974.y1_.get())) && ((y_3_8070 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8070 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8060 = xa_4000;;
            'l4: while (x_3_8060 < xb_4001) {
                'c4: {
                    e_2_8056 = 0.0;;
                    if ((x_3_8060 < 0.0) || (x_3_8060 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8060 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8060 < 0.0) { (((y_3_8070 * L_4006) - 1.0) - x_3_8060) } else { (((y_3_8070 * M_4007) + x_3_8060) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8056 = E_4005.m_.r().getf((if (x_3_8060 < 0.0) { (-1.0 - x_3_8060) } else { (x_3_8060 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8070 * w_3984) + x_3_8060);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8060 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8060));;
                            } else {
                                if (x_3_8060 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8060 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8070 + Y_3987) * bw_3976) + x_3_8060) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8064 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8056 != 0.0) {
                        v_4_8064 = (v_4_8064 + ((E_4005.v_.r().getf(q_3997) - v_4_8064) * e_2_8056));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8060 + 50.0)) * m_3982.gy_.r().getf(y_3_8070));;
                        v_4_8064 = (v_4_8064 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8064))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8065 = ((((i64f(m::floor(((v_4_8064 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8065 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8065 = 7.99;;
                        }
                        k_3996 = (v_5_8065 - ((i32f(v_5_8065) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8065) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8064) | i32i(0));;
                        v_4_8064 = (v_4_8064 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8064 } else { (if (v_4_8064 > 0.68) { ((v_4_8064 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8066 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8066 = (v_6_8066 + ((hz_4010.get(0) - v_6_8066) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8066 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8067 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8067 = (v_7_8067 + ((hz_4010.get(1) - v_7_8067) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8067 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8068 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8068 = (v_8_8068 + ((hz_4010.get(2) - v_8_8068) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8068 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8060 = x_3_8060 + 1.0;
            }
            y_3_8070 = y_3_8070 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8071 = f_3974.y0_.get();;
            'l5: while (y_4_8071 < Y_3987) {
                x_4_8061 = f_3974.x0_.get();;
                'l6: while (x_4_8061 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8076 = (x_4_8061 - (X_3986 as f64));;
                        if ((p_3_8076 < (-L_4006)) || (p_3_8076 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8076 < 0.0) || (p_3_8076 >= w_3984)) {
                            E_2_8073 = m_3982.en_.r().get((if (p_3_8076 < 0.0) { 0 } else { 1 }));;
                            q_2_8074 = (if (p_3_8076 < 0.0) { (-1.0 - p_3_8076) } else { (p_3_8076 - w_3984) });;
                            if ((E_2_8073.k_.r().getf(q_2_8074) * m_3982.a_.r().get(E_2_8073.p_.r().getif(q_2_8074))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8076) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8079 = (((y_4_8071 * bw_3976) + x_4_8061) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8079 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8083 = (((Y_3987 * bw_3976) + x_4_8061) * 3.0);;
                        buf_3975.setif(j_3_8079, buf_3975.getif(i_3_8083));;
                        buf_3975.setif((j_3_8079 + 1.0), buf_3975.getif((i_3_8083 + 1.0)));;
                        buf_3975.setif((j_3_8079 + 2.0), buf_3975.getif((i_3_8083 + 2.0)));;
                    }
                    x_4_8061 = x_4_8061 + 1.0;
                }
                y_4_8071 = y_4_8071 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1034(&self, S_6402: &R<S8>, M_6403: &R<S29>, w3_6404: [f64; 3], T_6405: f64, dt_6406: f64) {
        let l_g_SKYMASK_5846 = self.g_SKYMASK_5846.sl();
        let mut f_6407: R<S22> = <R<S22>>::u();
        let mut x_6408: i64 = 0;
        let mut y_6409: i64 = 0;
        let mut i_6410: i64 = 0;
        let mut j_6411: i64 = 0;
        let mut c_6412: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6407 = { let t0 = S_6402.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S49 { id_: Cell::new(Sym(253)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(0.0), base_: Cell::new(25.0), ground_: Cell::new(36.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([2.0, 54.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(254)) })); S_6402.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6407, self.f_smooth01_150(S_6402.Ld_.r().get(11), 0.0, 0.45), T_6405);
        {  let t2 = (if (S_6402.dfa_.get().is_nan()) { ((if tr(f_6407.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6402.dfa_.get() + ((if tr(f_6407.on_.get()) { (-dt_6406) } else { dt_6406 }) / 1.5)), 0, 1) }); S_6402.dfa_.set(t2); };
        if !tr(f_6407.on_.get()) {
            return;
        }
        y_6409 = 0;; j_6411 = 0;;
        'l1: while (y_6409 < 40) {
            x_6408 = 0;; i_6410 = self.f_pI_615_0(0, y_6409);;
            'l2: while (x_6408 < 128) {
                l_g_SKYMASK_5846.seti(j_6411, self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(i_6410)));;
                x_6408 = x_6408 + 1; i_6410 = i_6410 + 1; j_6411 = j_6411 + 1;
            }
            y_6409 = y_6409 + 1;
        }
        c_6412 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6413: f64 = b0_;         return self.f_PCOL_945(self.st.cat(Sym(258), self.st.num(n_6413)), &S_6402, w3_6404);
 });;
        let _ = c_6412.clone().push(self.f_mix_4(&c_6412.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6407, &self.g_fb_5, 128.0, 64.0, w3_6404, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_943(Sym(117), &S_6402, w3_6404), self.f_SCOL_943(Sym(105), &S_6402, w3_6404)]), &c_6412, &self.g_SKYMASK_5846);
    }

    fn f_L_DISC_1030_0(&self, cx_6349: f64, cy_6350: f64, R_6351: f64, c_6352: &Arr<f64>, h_6353: &Arr<f64>, a_6354: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6355: i64 = 0;
        let mut y_6356: i64 = 0;
        let mut d_6357: f64 = f64::NAN;
        let mut o_6358: i64 = 0;
        let mut q_6359: f64 = f64::NAN;
        let mut cx_2_9064: i64 = 0;
        let mut cy_2_9065: i64 = 0;
        cx_2_9064 = i64f(m::round(cx_6349));;
        cy_2_9065 = i64f(m::round(cy_6350));;
        if (a_6354 < 0.02) {
            return;
        }
        y_6356 = 0.max((cy_2_9065 - 10));;
        'l1: while ((y_6356 <= (cy_2_9065 + 10)) && (y_6356 < 48)) {
            x_6355 = 0.max((cx_2_9064 - 10));;
            'l2: while (x_6355 <= 127.min((cx_2_9064 + 10))) {
                'c2: {
                    d_6357 = m::sqrt(((((x_6355 - cx_2_9064) * (x_6355 - cx_2_9064)) + ((y_6356 - cy_2_9065) * (y_6356 - cy_2_9065))) as f64));;
                    if ((d_6357 > (R_6351 + 4.0)) || !(self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6355, y_6356))) != 0)) {
                        break 'c2;
                    }
                    o_6358 = (((y_6356 * 128) + x_6355) * 3);;
                    if (d_6357 <= (R_6351 + 0.3)) {
                        self.f_blend_941_1(o_6358, &c_6352, a_6354);
                    } else {
                        if (d_6357 <= (R_6351 + 2.4)) {
                            self.f_blend_941_1(o_6358, &h_6353, (a_6354 * 0.6));
                        } else {
                            q_6359 = (1.0 - (((0.1 * a_6354) * self.g_S_DAY_5820.get()) * self.f_clamp_2_0((1.0 - (((d_6357 - R_6351) - 2.4) / 1.6)), 0, 1)));;
                            { let t0 = o_6358; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6359); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6358 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6359); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6358 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6359 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6355 = x_6355 + 1;
            }
            y_6356 = y_6356 + 1;
        }
    }

    fn f_L_DISC_1030_1(&self, cx_6349: i64, cy_6350: f64, R_6351: f64, c_6352: &Arr<f64>, h_6353: &Arr<f64>, a_6354: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6355: i64 = 0;
        let mut y_6356: i64 = 0;
        let mut d_6357: f64 = f64::NAN;
        let mut o_6358: i64 = 0;
        let mut q_6359: f64 = f64::NAN;
        let mut cx_2_9064: i64 = 0;
        let mut cy_2_9065: i64 = 0;
        cx_2_9064 = cx_6349;;
        cy_2_9065 = i64f(m::round(cy_6350));;
        if (a_6354 < 0.02) {
            return;
        }
        y_6356 = 0.max((cy_2_9065 - 10));;
        'l1: while ((y_6356 <= (cy_2_9065 + 10)) && (y_6356 < 48)) {
            x_6355 = 0.max((cx_2_9064 - 10));;
            'l2: while (x_6355 <= 127.min((cx_2_9064 + 10))) {
                'c2: {
                    d_6357 = m::sqrt(((((x_6355 - cx_2_9064) * (x_6355 - cx_2_9064)) + ((y_6356 - cy_2_9065) * (y_6356 - cy_2_9065))) as f64));;
                    if ((d_6357 > (R_6351 + 4.0)) || !(self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6355, y_6356))) != 0)) {
                        break 'c2;
                    }
                    o_6358 = (((y_6356 * 128) + x_6355) * 3);;
                    if (d_6357 <= (R_6351 + 0.3)) {
                        self.f_blend_941_1(o_6358, &c_6352, a_6354);
                    } else {
                        if (d_6357 <= (R_6351 + 2.4)) {
                            self.f_blend_941_1(o_6358, &h_6353, (a_6354 * 0.6));
                        } else {
                            q_6359 = (1.0 - (((0.1 * a_6354) * self.g_S_DAY_5820.get()) * self.f_clamp_2_0((1.0 - (((d_6357 - R_6351) - 2.4) / 1.6)), 0, 1)));;
                            { let t0 = o_6358; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6359); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6358 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6359); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6358 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6359 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6355 = x_6355 + 1;
            }
            y_6356 = y_6356 + 1;
        }
    }

    fn f_gx3_1053(&self, x_6565: i64, y_6566: f64, a_6567: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut j_6568: i64 = 0;
        let mut i_6569: i64 = 0;
        let mut o_6570: i64 = 0;
        let mut x_2_9170: i64 = 0;
        let mut y_2_9171: i64 = 0;
        x_2_9170 = x_6565;;
        y_2_9171 = i64f(m::round(y_6566));;
        j_6568 = 0;
        'l1: while (j_6568 < 2) {
            i_6569 = 0;
            'l2: while (i_6569 < 2) {
                if (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_2_9170 + i_6569), (y_2_9171 + j_6568)))) != 0) {
                    o_6570 = (((((y_2_9171 + j_6568) * 128) + x_2_9170) + i_6569) * 3);
                    { let t0 = o_6570; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * (1.0 - a_6567)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6570 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 - a_6567)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6570 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (a_6567 * 0.6))); l_g_fb_5.set(t6, t8);  };
                }
                i_6569 = i_6569 + 1;
            }
            j_6568 = j_6568 + 1;
        }
    }

    fn f_L_SNOWG_1066(&self, c_6674: &Arr<f64>, c2_6675: &Arr<f64>, u_6676: f64) {
        let mut x_6677: i64 = 0;
        let mut y_6678: i64 = 0;
        let mut i_6679: i64 = 0;
        let mut g_6680: i64 = 0;
        y_6678 = 34;; i_6679 = self.f_pI_615_0(0, 34);;
        'l1: while (y_6678 < 64) {
            x_6677 = 0;;
            'l2: while (x_6677 < 128) {
                'c2: {
                    g_6680 = self.g_GND_5815.r().geti(self.g_B_4029.r().geti(i_6679));;
                    if !(g_6680 != 0) {
                        break 'c2;
                    }
                    self.f_blend_941_1((((y_6678 * 128) + x_6677) * 3), &(if (((g_6680 == 2) && (((x_6677 + (y_6678 * 2)) % 19) < 5)) || ((g_6680 == 1) && (y_6678 > 56))) { c2_6675.clone() } else { c_6674.clone() }), ((if (g_6680 == 4) { 0.5 } else { 0.93 }) * u_6676));
                }
                x_6677 = x_6677 + 1; i_6679 = i_6679 + 1;
            }
            y_6678 = y_6678 + 1; i_6679 = (i_6679 + (136 - 128));;
        }
    }

    fn f_L_CAP_1027(&self, c_6328: &Arr<f64>, u_6329: f64) {
        let mut x_6330: i64 = 0;
        let mut y_6331: i64 = 0;
        let mut i_6332: i64 = 0;
        let mut q_6333: i64 = 0;
        let mut d_6334: f64 = f64::NAN;
        let mut a_6335: f64 = f64::NAN;
        y_6331 = 1;; i_6332 = self.f_pI_615_0(0, 1);;
        'l1: while (y_6331 < 63) {
            x_6330 = 0;;
            'l2: while (x_6330 < 128) {
                'c2: {
                    q_6333 = self.g_B_4029.r().geti(i_6332);;
                    if (!(self.g_CAP_5813.r().geti(q_6333) != 0) || (self.g_DRY_5768.r().geti(((y_6331 * 128) + x_6330)) != 0)) {
                        break 'c2;
                    }
                    d_6334 = self.g_DD_4030.r().get(q_6333);;
                    a_6335 = (if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6332 - 136))) < (d_6334 - 0.02)) && (self.g_B_4029.r().geti((i_6332 - 136)) != q_6333)) { 0.96 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6332 - (2 * 136)))) < (d_6334 - 0.1)) { 0.92 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6332 - (3 * 136)))) < (d_6334 - 0.1)) { (0.7 * u_6329) } else { 0.0 }) }) });;
                    if tr(a_6335) {
                        self.f_blend_941_1((((y_6331 * 128) + x_6330) * 3), &c_6328, (a_6335 * u_6329));
                    }
                }
                x_6330 = x_6330 + 1; i_6332 = i_6332 + 1;
            }
            y_6331 = y_6331 + 1; i_6332 = (i_6332 + (136 - 128));;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_6901: f64 = f64::NAN;
        n_2_6901 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6901 - (i64f(m::floor(n_2_6901)) as f64));
    }

    fn f_DSNOW_1046(&self, S_6493: &R<S8>, dt_6494: f64, c_6495: &Arr<f64>, c2_6496: &Arr<f64>) {
        let mut sn_6497: f64 = f64::NAN;
        let mut sl_6498: bool = false;
        let mut i_6499: i64 = 0;
        let mut q_6500: R<S23> = <R<S23>>::u();
        let mut x_6501: i64 = 0;
        let mut y_6502: i64 = 0;
        let mut d_6503: i64 = 0;
        let mut f_6504: f64 = f64::NAN;
        let mut r_6505: f64 = f64::NAN;
        let mut t_6506: f64 = f64::NAN;
        let mut sh_6507: f64 = f64::NAN;
        let mut j_6508: i64 = 0;
        let mut sd_6509: i64 = 0;
        let mut i_2_9140: i64 = 0;
        let mut q_3_9142: R<S23> = <R<S23>>::u();
        sn_6497 = m::max(S_6493.G_.r().get(3), (0.7 * S_6493.G_.r().get(10)));
        sl_6498 = (S_6493.G_.r().get(10) > S_6493.G_.r().get(3));
        if (sn_6497 < 0.02) {
            i_6499 = 0;;
            'l1: while (i_6499 < 2) {
                S_6493.sl_.r().at(i_6499).s_.set(-1.0);;
                S_6493.sl_.r().at(i_6499).c_.set(1.0);;
                i_6499 = i_6499 + 1;
            }
            return;
        }
        i_2_9140 = 0;;
        'l2: while (i_2_9140 < 2) {
            q_6500 = S_6493.sl_.r().get(i_2_9140);;
            if (sn_6497 > 0.6) {
                {  let t0 = q_6500.t_.get(); let t1 = (t0 - dt_6494); q_6500.t_.set(t1);  };
            }
            if ((q_6500.t_.get() < 0.0) && (q_6500.s_.get() < 0.0)) {
                q_6500.s_.set(0.0);;
                q_6500.t_.set(22.0);;
            }
            if (q_6500.s_.get() >= 0.0) {
                {  let t2 = q_6500.s_.get(); let t3 = (t2 + (dt_6494 / 1.7)); q_6500.s_.set(t3);  };
                sd_6509 = (if (i_2_9140 != 0) { 1 } else { (-1) });;
                if (((q_6500.s_.get() > 0.35) && (q_6500.s_.get() < 1.0)) && (self.f_rU_134() < (dt_6494 * 44.0))) {
                    j_6508 = 0;;
                    'l3: while (j_6508 < 2) {
                        let _ = S_6493.sp2_.get().push({ let t4: f64 = (82.0 + ((sd_6509 as f64) * (25.0 + self.f_rR_135_0((-1), 2)))); let t5: f64 = 25.0; let t6: f64 = ((sd_6509 as f64) * self.f_rR_135_0(0, 6)); let t7: f64 = self.f_rR_135_0(0, 7); let t8: f64 = 1e-7; let t9: Arr<f64> = (if sl_6498 { Arr::of(vec![216.0, 220.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }); let t10: f64 = self.f_rR_135_0(33, 37); R::new(S24 { x_: Cell::new(t4), y_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), t_: Cell::new(t8), c_: JC::new(t9), g_: Cell::new(t10) }) });
                        j_6508 = j_6508 + 1;
                    }
                }
                if (q_6500.s_.get() >= 1.0) {
                    q_6500.s_.set(-1.0);;
                    q_6500.c_.set(0.0);;
                }
            } else {
                q_6500.c_.set(m::min(1.0, (q_6500.c_.get() + (dt_6494 / 9.0))));;
            }
            i_2_9140 = i_2_9140 + 1;
        }
        y_6502 = 0;;
        'l4: while (y_6502 < 26) {
            x_6501 = 55;;
            'l5: while (x_6501 < 110) {
                'c5: {
                    d_6503 = (((x_6501 - 82) * (x_6501 - 82)) + ((y_6502 - 26) * (y_6502 - 26)));;
                    if ((d_6503 < 520) || (d_6503 > 820)) {
                        break 'c5;
                    }
                    r_6505 = m::sqrt((d_6503 as f64));;
                    f_6504 = (((x_6501 - 82).abs() as f64) / m::max(0.5, ((26 - y_6502) as f64)));;
                    q_3_9142 = S_6493.sl_.r().get((if (x_6501 < 82) { 0 } else { 1 }));;
                    sh_6507 = (if (q_3_9142.s_.get() >= 0.0) { ((q_3_9142.s_.get() * q_3_9142.s_.get()) * 5.0) } else { 0.0 });;
                    if ((((q_3_9142.s_.get() >= 0.0) && (f_6504 < (0.14 + sh_6507))) && (f_6504 > 0.14)) || (f_6504 > 5.0)) {
                        break 'c5;
                    }
                    t_6506 = ((((sn_6497 * (if (f_6504 < 0.14) { 1.0 } else { (if (q_3_9142.s_.get() >= 0.0) { 1.0 } else { q_3_9142.c_.get() }) })) * (if sl_6498 { 1.4 } else { 2.6 })) * (if (f_6504 < 1.2) { 1.0 } else { ((1.2 / f_6504) + 0.15) })) + ((0.5 * self.f_hsh_84_1((i64f(m::floor((f_6504 * 5.0))) + 3))) * sn_6497));;
                    if ((r_6505 < (25.4 - (if (t_6506 > 0.8) { 1.6 } else { 0.4 }))) || (r_6505 > ((25.0 + t_6506) - 0.4))) {
                        break 'c5;
                    }
                    if ((y_6502 < 1) && (t_6506 < 1.0)) {
                        break 'c5;
                    }
                    self.f_blend_941_1((((y_6502 * 128) + x_6501) * 3), &(if (r_6505 < 24.6) { c2_6496.clone() } else { c_6495.clone() }), m::min(1.0, t_6506));
                }
                x_6501 = x_6501 + 1;
            }
            y_6502 = y_6502 + 1;
        }
    }

    fn f_GU_989_1(&self, S_6095: &R<S8>, x_6096: i64) -> f64 {
        let mut u_6097: f64 = f64::NAN;
        u_6097 = (m::sin((((x_6096 as f64) * 0.045) - (S_6095.T_.get() * 1.05))) + (0.5 * m::sin((((x_6096 as f64) * 0.02) - (S_6095.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6097 * 0.75), 0, 1);
    }

    fn f_L_GUST_1039(&self, S_6435: &R<S8>, c_6436: &Arr<f64>, a_6437: f64) {
        let mut x_6438: i64 = 0;
        let mut y_6439: i64 = 0;
        let mut i_6440: i64 = 0;
        let mut u_6441: i64 = 0;
        let mut u_2_9112: f64 = f64::NAN;
        y_6439 = 50;;
        'l1: while (y_6439 < 64) {
            x_6438 = 0;; i_6440 = self.f_pI_615_0(0, y_6439);;
            'l2: while (x_6438 < 128) {
                'c2: {
                    u_6441 = self.g_GND_5815.r().geti(self.g_B_4029.r().geti(i_6440));;
                    if ((u_6441 != 1) && (u_6441 != 2)) {
                        break 'c2;
                    }
                    u_2_9112 = (m::sin(((((x_6438 as f64) * 0.3) - (S_6435.T_.get() * 3.1)) + ((y_6439 as f64) * 0.8))) * self.f_GU_989_1(&S_6435, x_6438));;
                    if (u_2_9112 > 0.25) {
                        self.f_blend_941_1((((y_6439 * 128) + x_6438) * 3), &c_6436, (a_6437 * (u_2_9112 - 0.25)));
                    }
                }
                x_6438 = x_6438 + 1; i_6440 = i_6440 + 1;
            }
            y_6439 = y_6439 + 1;
        }
    }

    fn f_L_SHADE_1029(&self, S_6343: &R<S8>, a_6344: f64) {
        let l_g_SHT_5837 = self.g_SHT_5837.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6345: i64 = 0;
        let mut y_6346: i64 = 0;
        let mut o_6347: i64 = 0;
        let mut q_6348: f64 = f64::NAN;
        let mut x_2_9061: i64 = 0;
        x_6345 = 0;;
        'l1: while (x_6345 < 760) {
            { let t0 = x_6345; let t1 = (1.0 - (a_6344 * (1.0 - self.f_smooth01_150(m::sin(((((((x_6345 as f64) / 5.0) - 10.0) - (S_6343.T_.get() * 9.0)) * 6.283185307179586) / 104.0)), (-0.25), 0.3)))); l_g_SHT_5837.set(t0, t1); };
            x_6345 = x_6345 + 1;
        }
        y_6346 = 0;;
        'l2: while (y_6346 < 64) {
            x_2_9061 = 0;; o_6347 = ((y_6346 * 128) * 3);;
            'l3: while (x_2_9061 < 128) {
                'c3: {
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9061, y_6346))) < 0.95) || (self.g_DRY_5768.r().geti(((y_6346 * 128) + x_2_9061)) != 0)) {
                        break 'c3;
                    }
                    q_6348 = l_g_SHT_5837.get((((5 * x_2_9061) + 100) - (y_6346 - 40)));;
                    { let t2 = o_6347; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6348); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6347 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6348); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6347 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * ((q_6348 * 0.7) + 0.3)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9061 = x_2_9061 + 1; o_6347 = (o_6347 + 3);;
            }
            y_6346 = y_6346 + 1;
        }
    }

    fn f_L_SWEEP_1041(&self, S_6449: &R<S8>, c_6450: &Arr<f64>, a_6451: f64) {
        let mut x_6452: i64 = 0;
        let mut y_6453: i64 = 0;
        let mut o_6454: i64 = 0;
        let mut u_6455: f64 = f64::NAN;
        let mut cx_6456: f64 = f64::NAN;
        let mut u_2_9120: f64 = f64::NAN;
        cx_6456 = ((((S_6449.T_.get() * 7.0) + 62.0) % 190.0) - 32.0);
        y_6453 = 0;;
        'l1: while (y_6453 < 64) {
            x_6452 = 0.max(i64f(m::ceil((cx_6456 - 34.0))));; o_6454 = (((y_6453 * 128) + x_6452) * 3);;
            'l2: while ((x_6452 as f64) < m::min(128.0, (cx_6456 + 34.0))) {
                'c2: {
                    u_6455 = ((((x_6452 as f64) - cx_6456) + (((y_6453 - 36) as f64) * 0.35)) / 24.0);;
                    u_2_9120 = (1.0 - (u_6455 * u_6455));;
                    if (((u_2_9120 <= 0.0) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6452, y_6453))) < 0.95)) || (self.g_DRY_5768.r().geti(((y_6453 * 128) + x_6452)) != 0)) {
                        break 'c2;
                    }
                    self.f_blend_941_1(o_6454, &c_6450, (a_6451 * u_2_9120));
                }
                x_6452 = x_6452 + 1; o_6454 = (o_6454 + 3);;
            }
            y_6453 = y_6453 + 1;
        }
    }

    fn f_L_BREEZE_1040(&self, S_6442: &R<S8>, c_6443: &Arr<f64>, a_6444: f64) {
        let mut x_6445: i64 = 0;
        let mut y_6446: i64 = 0;
        let mut u_6447: f64 = f64::NAN;
        let mut g_6448: i64 = 0;
        let mut u_2_9115: f64 = f64::NAN;
        y_6446 = 50;;
        'l1: while (y_6446 < 64) {
            x_6445 = 0.max(i64f(m::floor((S_6442.bx_.get() - 22.0))));;
            'l2: while ((x_6445 as f64) < m::min(128.0, (S_6442.bx_.get() + 16.0))) {
                'c2: {
                    u_6447 = ((((x_6445 as f64) - S_6442.bx_.get()) + (((y_6446 - 54) as f64) * 0.6)) / 5.0);;
                    u_2_9115 = m::exp(((-u_6447) * u_6447));;
                    if (u_2_9115 < 0.05) {
                        break 'c2;
                    }
                    g_6448 = self.g_GND_5815.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6445, y_6446)));;
                    if ((g_6448 == 1) || (g_6448 == 2)) {
                        self.f_blend_941_1((((y_6446 * 128) + x_6445) * 3), &c_6443, (a_6444 * u_2_9115));
                    }
                }
                x_6445 = x_6445 + 1;
            }
            y_6446 = y_6446 + 1;
        }
    }

    fn f_L_RIM_1028(&self, c_6336: &Arr<f64>, u_6337: f64, sd_6338: i64) {
        let mut x_6339: i64 = 0;
        let mut y_6340: i64 = 0;
        let mut i_6341: i64 = 0;
        let mut d_6342: f64 = f64::NAN;
        y_6340 = 1;;
        'l1: while (y_6340 < 60) {
            x_6339 = 1;; i_6341 = self.f_pI_615_0(1, y_6340);;
            'l2: while (x_6339 < 127) {
                'c2: {
                    d_6342 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6341));;
                    if ((d_6342 < 1.38) || (self.g_DRY_5768.r().geti(((y_6340 * 128) + x_6339)) != 0)) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6341 + sd_6338))) < (d_6342 - 0.12)) || ((d_6342 > 3.0) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6341 - 136))) < (d_6342 - 0.4)))) {
                        self.f_blend_941_1((((y_6340 * 128) + x_6339) * 3), &c_6336, (u_6337 * (if (d_6342 < 2.3) { 0.5 } else { 0.85 })));
                    }
                }
                x_6339 = x_6339 + 1; i_6341 = i_6341 + 1;
            }
            y_6340 = y_6340 + 1;
        }
    }

    fn f_FLASH_1036(&self, S_6414: &R<S8>, M_6415: &R<S29>, dt_6416: f64, Q_6417: &Arr<f64>, w1_6418: f64) {
        let mut a_6419: f64 = f64::NAN;
        let mut q_6420: f64 = f64::NAN;
        let mut c_6421: Arr<f64> = <Arr<f64>>::u();
        a_6419 = (Q_6417.get(11) + (0.35 * Q_6417.get(4)));
        q_6420 = 0.0;
        S_6414.fsh_.set(0.0);;
        if (a_6419 > 0.05) {
            if (S_6414.lf_.get() > 0.0) {
                {  let t0 = S_6414.lf_.get(); let t1 = (t0 + dt_6416); S_6414.lf_.set(t1);  };
                q_6420 = (m::max(((self.f_smooth01_150(S_6414.lf_.get(), 0.0, 0.3) * (1.0 - self.f_smooth01_150(S_6414.lf_.get(), 0.4, 0.8))) * 0.6), (self.f_smooth01_150(S_6414.lf_.get(), 0.7, 1.1) * (1.0 - self.f_smooth01_150(S_6414.lf_.get(), 1.2, 2.4)))) * a_6419);;
                if (S_6414.lf_.get() > 2.4) {
                    S_6414.lf_.set(0.0);;
                    S_6414.lfi_.set(((S_6414.lfi_.get() + 1.0) % 7.0));;
                    S_6414.lft_.set((self.g_FLA_5845.atf(S_6414.lfi_.get())[2] + 1.0));;
                }
            } else {
                {  let t2 = S_6414.lft_.get(); let t3 = (t2 - dt_6416); S_6414.lft_.set(t3);  };
                if (S_6414.lft_.get() < 0.0) {
                    S_6414.lf_.set(0.001);;
                }
            }
            if tr(S_6414.sfr_.r().on_.get()) {
                q_6420 = (S_6414.sfr_.r().flash_.get() * 0.9);;
            }
            S_6414.fsh_.set(q_6420);;
            if (q_6420 > 0.02) {
                c_6421 = self.f_C_1(&(if (w1_6418 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
                self.f_L_LOW_1067(&c_6421, (q_6420 * 0.36), 26, 34, 46, 26);
                self.f_L_RIM_1028(&c_6421, (q_6420 * 0.75), (-1));
            }
        } else {
            S_6414.lf_.set(0.0);;
            S_6414.lfi_.set(0.0);;
            S_6414.lft_.set(2.2);;
        }
    }

    fn f_pd2_648_0(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = x_4446;;
        y_2_8221 = y_4447;;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_1038(&self, v_6431: f64) {
        let mut x_6432: i64 = 0;
        let mut y_6433: i64 = 0;
        let mut u_6434: f64 = f64::NAN;
        y_6433 = 18;;
        'l1: while (y_6433 < 47) {
            x_6432 = 0;;
            'l2: while (x_6432 < 62) {
                u_6434 = (m::sqrt(((((x_6432 - 24) * (x_6432 - 24)) + ((y_6433 - 58) * (y_6433 - 58))) as f64)) - 31.0);;
                if ((u_6434 >= 0.0) && (u_6434 < 7.5)) {
                    self.f_pd2_648_0(x_6432, y_6433, 1.35, self.g_RBC_5829.get(i64f(m::floor((u_6434 / 1.25)))), (v_6431 * 0.62));
                }
                x_6432 = x_6432 + 1;
            }
            y_6433 = y_6433 + 1;
        }
    }

    fn f_RAINBOW_1069(&self, S_6698: &R<S8>, w3_6699: [f64; 3], dt_6700: f64) {
        let mut P_6701: Arr<f64> = <Arr<f64>>::u();
        let mut q_6702: bool = false;
        let mut wi_6703: f64 = f64::NAN;
        let mut ok_6704: bool = false;
        P_6701 = S_6698.P_.get();
        wi_6703 = S_6698.wi_.get();
        ok_6704 = ((wi_6703 == 0.0) || (wi_6703 == 6.0));
        if tr(self.g_WET_5748.dg(self.g_WXN_4055.getf(wi_6703))) {
            if (P_6701.getf(wi_6703) > 0.5) {
                S_6698.wet_.set(true);;
            }
        } else {
            if (S_6698.wet_.get() && ((((P_6701.get(2) + P_6701.get(8)) + P_6701.get(9)) + P_6701.get(10)) < 0.15)) {
                S_6698.wet_.set(false);;
                if (((w3_6699[0] > 0.8) && ok_6704) && (S_6698.rbt_.get() < 0.0)) {
                    S_6698.rbt_.set(0.0);;
                }
            }
        }
        if (S_6698.rbt_.get() >= 0.0) {
            {  let t0 = S_6698.rbt_.get(); let t1 = (t0 + dt_6700); S_6698.rbt_.set(t1);  };
            q_6702 = (!ok_6704 || (w3_6699[0] < 0.7));;
            if q_6702 {
                S_6698.rbv_.set(m::max(0.0, (S_6698.rbv_.get() - (dt_6700 * 0.2))));;
            } else {
                {  let t2 = m::min((S_6698.rbv_.get() + (dt_6700 * 0.18)), (self.f_smooth01_150(S_6698.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6698.rbt_.get(), 80.0, 90.0)))); S_6698.rbv_.set(t2); };
            }
            if ((S_6698.rbt_.get() > 91.0) || (q_6702 && (S_6698.rbv_.get() <= 0.0))) {
                S_6698.rbt_.set(-1.0);;
                S_6698.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1038(S_6698.rbv_.get());
            }
        }
    }

    fn f_gsh_1042_0(&self, x_6457: f64, y_6458: f64, a_6459: f64) {
        let mut g_6460: i64 = 0;
        let mut x_2_9122: i64 = 0;
        let mut y_2_9123: i64 = 0;
        x_2_9122 = i64f(m::floor(x_6457));;
        y_2_9123 = i64f(m::floor(y_6458));;
        if ((((x_2_9122 < 0) || (y_2_9123 < 0)) || (x_2_9122 > 127)) || (y_2_9123 > 63)) {
            return;
        }
        g_6460 = self.g_GND_5815.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9122, y_2_9123)));
        if ((g_6460 == 1) || (g_6460 == 2)) {
            self.f_blend_941_0((((y_2_9123 * 128) + x_2_9122) * 3), self.g_NSL_5826, a_6459);
        }
    }

    fn f_gsh_1042_1(&self, x_6457: i64, y_6458: i64, a_6459: f64) {
        let mut g_6460: i64 = 0;
        let mut x_2_9122: i64 = 0;
        let mut y_2_9123: i64 = 0;
        x_2_9122 = x_6457;;
        y_2_9123 = y_6458;;
        if ((((x_2_9122 < 0) || (y_2_9123 < 0)) || (x_2_9122 > 127)) || (y_2_9123 > 63)) {
            return;
        }
        g_6460 = self.g_GND_5815.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9122, y_2_9123)));
        if ((g_6460 == 1) || (g_6460 == 2)) {
            self.f_blend_941_0((((y_2_9123 * 128) + x_2_9122) * 3), self.g_NSL_5826, a_6459);
        }
    }

    fn f_SHADOWS_1043(&self, S_6461: &R<S8>, w3_6462: [f64; 3]) {
        let mut i_6463: i64 = 0;
        let mut j_6464: i64 = 0;
        let mut n_6465: i64 = 0;
        let mut p_6466: R<S41> = <R<S41>>::u();
        let mut len_6467: i64 = 0;
        let mut sd_6468: i64 = 0;
        let mut a_6469: f64 = f64::NAN;
        let mut i_3_9127: i64 = 0;
        let mut j_3_9129: i64 = 0;
        a_6469 = ((S_6461.dsc_.r().get(2) * (((0.24 * w3_6462[0]) + (0.34 * w3_6462[1])) + (0.26 * w3_6462[2]))) * (0.3 + (0.7 * S_6461.dsc_.r().get(4))));
        if (a_6469 < 0.03) {
            return;
        }
        sd_6468 = (if (w3_6462[2] > 0.5) { (-1) } else { 1 });;
        n_6465 = 4;;
        'l1: while (n_6465 < self.g_CYP_5773.len()) {
            p_6466 = self.g_CYP_5773.get(n_6465);;
            len_6467 = i64f(m::round((p_6466._2_.get() * (0.34 + (0.5 * w3_6462[1])))));;
            i_6463 = 1;;
            'l2: while (i_6463 < len_6467) {
                j_6464 = 0;;
                'l3: while (j_6464 < (if (p_6466._3_.get() > 2.5) { 2 } else { 1 })) {
                    self.f_gsh_1042_0((p_6466._0_.get() + ((sd_6468 * i_6463) as f64)), ((p_6466._1_.get() + (j_6464 as f64)) + ((i_6463 as f64) * 0.06)), (a_6469 * (1.0 - ((i_6463 as f64) / ((len_6467 + 3) as f64)))));
                    j_6464 = j_6464 + 1;
                }
                i_6463 = i_6463 + 1;
            }
            n_6465 = n_6465 + 1;
        }
        i_3_9127 = 0;;
        'l4: while (i_3_9127 < 22) {
            j_3_9129 = 58;;
            'l5: while (j_3_9129 < 62) {
                self.f_gsh_1042_1((if (sd_6468 > 0) { (116 + i_3_9127) } else { (47 - i_3_9127) }), j_3_9129, ((a_6469 * (1.0 - ((i_3_9127 as f64) / 24.0))) * (if (j_3_9129 < 60) { 1.0 } else { 0.5 })));
                j_3_9129 = j_3_9129 + 1;
            }
            i_3_9127 = i_3_9127 + 1;
        }
    }

    fn f_pd2_648_1(&self, x_4446: i64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = x_4446;;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_TSMOKE_1047(&self, S_6510: &R<S8>, c_6511: [f64; 3], a_6512: f64) {
        let mut n_6513: i64 = 0;
        let mut j_6514: i64 = 0;
        let mut y_6515: f64 = f64::NAN;
        let mut x_6516: f64 = f64::NAN;
        let mut w_6517: f64 = f64::NAN;
        let mut wn_6518: f64 = f64::NAN;
        let mut i_6519: i64 = 0;
        wn_6518 = (0.12 + (S_6510.gst_.get() * 0.5));
        n_6513 = 0;;
        'l1: while (n_6513 < 2) {
            j_6514 = 0;;
            'l2: while (j_6514 < 11) {
                y_6515 = (((if (n_6513 != 0) { 43 } else { 42 }) as f64) - ((j_6514 as f64) * (1.0 - (0.35 * m::min(1.0, S_6510.gst_.get())))));;
                x_6516 = (((if (n_6513 != 0) { 24.4 } else { 6.0 }) + (wn_6518 * m::pow((j_6514 as f64), 1.2))) + ((0.2 + (0.07 * (j_6514 as f64))) * m::sin((((S_6510.T_.get() * 1.1) - ((j_6514 as f64) * 0.42)) + ((n_6513 * 2) as f64)))));;
                w_6517 = (0.4 + ((j_6514 as f64) * 0.13));;
                i_6519 = i64f(m::round((x_6516 - w_6517)));
                'l3: while ((i_6519 as f64) <= (x_6516 + w_6517)) {
                    self.f_pd2_648_1(i_6519, y_6515, 1.45, c_6511, ((a_6512 * (1.0 - ((j_6514 as f64) / 12.0))) * (0.75 + (0.25 * self.f_hsh_84_1((i64f(m::floor(((j_6514 as f64) - (S_6510.T_.get() * 5.0)))) + i_6519))))));
                    i_6519 = i_6519 + 1;
                }
                j_6514 = j_6514 + 1;
            }
            n_6513 = n_6513 + 1;
        }
    }

    fn f_gpx_1070_0(&self, x_6705: f64, y_6706: f64, c_6707: [f64; 3], a_6708: f64) {
        let mut x_2_9226: i64 = 0;
        let mut y_2_9227: i64 = 0;
        x_2_9226 = i64f(m::floor(x_6705));;
        y_2_9227 = i64f(m::floor(y_6706));;
        if ((((x_2_9226 < 0) || (y_2_9227 < 0)) || (x_2_9226 > 127)) || (y_2_9227 > 63)) {
            return;
        }
        if (self.g_GND_5815.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9226, y_2_9227))) == 1) {
            self.f_blend_941_0((((y_2_9227 * 128) + x_2_9226) * 3), c_6707, a_6708);
        }
    }

    fn f_PUDDLES_1044(&self, S_6470: &R<S8>, sky_6471: [f64; 3], u_6472: f64, lit_6473: f64, T_6474: f64, ice_6475: f64) {
        let mut i_6476: i64 = 0;
        let mut p_6477: [f64; 3] = <[f64; 3]>::u();
        let mut x_6478: f64 = f64::NAN;
        let mut y_6479: f64 = f64::NAN;
        let mut w_6480: f64 = f64::NAN;
        let mut c_6481: [f64; 3] = <[f64; 3]>::u();
        let mut dy_6482: i64 = 0;
        i_6476 = 0;;
        'l1: while (i_6476 < 4) {
            p_6477 = self.g_PUD_5857.get(i_6476);;
            dy_6482 = (-1);;
            'l2: while (dy_6482 <= 1) {
                w_6480 = (((p_6477[2] * m::min(1.0, u_6472)) * (if (dy_6482 != 0) { 0.6 } else { 1.0 })) + (1.2 * self.f_hsh_84_1((((i_6476 * 3) + dy_6482) + 5))));;
                x_6478 = (-w_6480);;
                'l3: while (x_6478 <= w_6480) {
                    y_6479 = (p_6477[1] + (dy_6482 as f64));;
                    c_6481 = (if ((m::abs(x_6478) > (w_6480 - 1.2)) && (ice_6475 > 0.3)) { self.g_ICE_5821 } else { sky_6471 });;
                    self.f_gpx_1070_0((p_6477[0] + x_6478), y_6479, c_6481, (0.85 * m::min(1.0, (u_6472 * 1.5))));
                    if (((lit_6473 > 0.1) && (i_6476 != 0)) && (m::abs((x_6478 + (1.5 * m::sin(((T_6474 * 1.6) + ((dy_6482 * 2) as f64)))))) < 2.8)) {
                        self.f_gpx_1070_0((p_6477[0] + x_6478), y_6479, self.g_GOLD_5828, ((0.7 * lit_6473) * m::min(1.0, u_6472)));
                    }
                    x_6478 = x_6478 + 1.0;
                }
                dy_6482 = dy_6482 + 1;
            }
            i_6476 = i_6476 + 1;
        }
    }

    fn f_STREAM_1045(&self, S_6483: &R<S8>, M_6484: &R<S29>, a_6485: f64, sky_6486: [f64; 3], T_6487: f64) {
        let mut x_6488: i64 = 0;
        let mut y_6489: i64 = 0;
        let mut b_6490: i64 = 0;
        let mut i_6491: i64 = 0;
        let mut v_6492: f64 = f64::NAN;
        y_6489 = 50;;
        'l1: while (y_6489 < 61) {
            x_6488 = 0;; i_6491 = self.f_pI_615_0(0, y_6489);;
            'l2: while (x_6488 < 50) {
                'c2: {
                    b_6490 = self.g_B_4029.r().geti(i_6491);;
                    if (((((b_6490 as f64) != M_6484.d[13].get()) && ((b_6490 as f64) != M_6484.d[14].get())) && ((b_6490 as f64) != M_6484.d[8].get())) && ((b_6490 as f64) != M_6484.d[9].get())) {
                        break 'c2;
                    }
                    self.f_blend_941_0((((y_6489 * 128) + x_6488) * 3), sky_6486, (a_6485 * 0.85));
                    v_6492 = ((((((x_6488 as f64) + (T_6487 * 17.0)) + ((y_6489 * 5) as f64)) % 9.0) + 9.0) % 9.0);;
                    if (v_6492 < 3.4) {
                        self.f_blend_941_0((((y_6489 * 128) + x_6488) * 3), self.g_WHT_5824, (a_6485 * 0.75));
                    }
                }
                x_6488 = x_6488 + 1; i_6491 = i_6491 + 1;
            }
            y_6489 = y_6489 + 1;
        }
    }

    fn f_L_FOG_1033(&self, c_6389: &Arr<f64>, v_6390: f64, T_6391: f64, S_6392: &R<S8>, M_6393: &R<S29>) {
        let l_g_FGS_5819 = self.g_FGS_5819.sl();
        let l_g_FGA_5818 = self.g_FGA_5818.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394: i64 = 0;
        let mut y_6395: i64 = 0;
        let mut i_6396: i64 = 0;
        let mut o_6397: i64 = 0;
        let mut a_6398: f64 = f64::NAN;
        let mut q_6399: i64 = 0;
        let mut u_6400: f64 = f64::NAN;
        let mut lv_6401: f64 = f64::NAN;
        let mut x_2_9096: i64 = 0;
        lv_6401 = (46.0 + (5.0 * m::sin(((T_6391 * 0.23) + 0.4))));
        x_6394 = 0;;
        'l1: while (x_6394 < 128) {
            { let t0 = x_6394; let t1 = (((2.6 * m::sin((((x_6394 as f64) * 0.07) + (T_6391 * 0.26)))) + (1.5 * m::sin((((x_6394 as f64) * 0.15) - (T_6391 * 0.2))))) + self.f_torn_737((((x_6394 as f64) * 0.25) + (T_6391 * 0.7)))); l_g_FGS_5819.set(t0, t1); };
            x_6394 = x_6394 + 1;
        }
        y_6395 = 0;; o_6397 = 0;;
        'l2: while (y_6395 < 64) {
            x_2_9096 = 0;; i_6396 = self.f_pI_615_0(0, y_6395);;
            'l3: while (x_2_9096 < 128) {
                'c3: {
                    q_6399 = self.g_B_4029.r().geti(i_6396);;
                    a_6398 = l_g_FGA_5818.get(q_6399);;
                    if ((a_6398 == 0.0) || (self.g_DRY_5768.r().geti(((y_6395 * 128) + x_2_9096)) != 0)) {
                        break 'c3;
                    }
                    if (self.g_DD_4030.r().get(q_6399) > 0.95) {
                        u_6400 = self.f_clamp_2_0(((((y_6395 as f64) - lv_6401) + l_g_FGS_5819.get(x_2_9096)) / 8.0), 0, 1);;
                        a_6398 = ((a_6398 * (0.72 + (0.45 * u_6400))) + (if ((self.g_DD_4030.r().get(q_6399) > 3.3) && (self.g_DD_4030.r().get(q_6399) < 4.0)) { (0.3 * u_6400) } else { 0.0 }));;
                    }
                    a_6398 = (a_6398 * v_6390);;
                    if (a_6398 <= 0.0) {
                        break 'c3;
                    }
                    if (a_6398 > 0.94) {
                        a_6398 = 0.94;;
                    }
                    { let t2 = o_6397; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6389.get(0) - (l_g_fb_5.geti(o_6397) as f64)) * a_6398)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6397 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6389.get(1) - (l_g_fb_5.geti((o_6397 + 1)) as f64)) * a_6398)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6397 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6389.get(2) - (l_g_fb_5.geti((o_6397 + 2)) as f64)) * a_6398)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9096 = x_2_9096 + 1; i_6396 = i_6396 + 1; o_6397 = (o_6397 + 3);;
            }
            y_6395 = y_6395 + 1;
        }
    }

    fn f_L_PATCH_1068(&self, cx_6691: f64, cy_6692: f64, c_6693: &Arr<f64>, a_6694: f64) {
        let mut x_6695: i64 = 0;
        let mut y_6696: i64 = 0;
        let mut u_6697: f64 = f64::NAN;
        y_6696 = 0;;
        'l1: while (y_6696 < 46) {
            x_6695 = 0.max(i64f(m::ceil((cx_6691 - 26.0))));;
            'l2: while ((x_6695 as f64) < m::min(128.0, (cx_6691 + 26.0))) {
                u_6697 = (1.0 - (((((x_6695 as f64) - cx_6691) * ((x_6695 as f64) - cx_6691)) + ((((y_6696 as f64) - cy_6692) * ((y_6696 as f64) - cy_6692)) * 1.6)) / 640.0));;
                if ((u_6697 > 0.0) && (self.g_SKYM_5812.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6695, y_6696))) != 0)) {
                    self.f_blend_941_1((((y_6696 * 128) + x_6695) * 3), &c_6693, ((a_6694 * u_6697) * u_6697));
                }
                x_6695 = x_6695 + 1;
            }
            y_6696 = y_6696 + 1;
        }
    }

    fn f_L_BEAM_1026(&self, S_6314: &R<S8>, c_6315: [f64; 3], a_6316: f64) {
        let mut x_6317: i64 = 0;
        let mut y_6318: i64 = 0;
        let mut o_6319: i64 = 0;
        let mut u_6320: f64 = f64::NAN;
        let mut v_6321: f64 = f64::NAN;
        let mut w_6322: f64 = f64::NAN;
        let mut q_6323: f64 = f64::NAN;
        let mut s_6324: f64 = f64::NAN;
        let mut cc_6325: f64 = f64::NAN;
        let mut X_6326: i64 = 0;
        let mut Y_6327: i64 = 0;
        s_6324 = ((-0.3) - (0.16 * m::sin((S_6314.T_.get() * 0.24))));
        cc_6325 = (-(m::sqrt((1.0 - (s_6324 * s_6324)))));
        X_6326 = (82 - 20);
        Y_6327 = 16;
        if (a_6316 < 0.02) {
            return;
        }
        y_6318 = 0;;
        'l1: while (y_6318 < 52) {
            x_6317 = 0;; o_6319 = ((y_6318 * 128) * 3);;
            'l2: while (x_6317 < 66) {
                'c2: {
                    if (self.g_DRY_5768.r().geti(((y_6318 * 128) + x_6317)) != 0) {
                        break 'c2;
                    }
                    u_6320 = ((((x_6317 - X_6326) as f64) * cc_6325) + (((y_6318 - Y_6327) as f64) * s_6324));;
                    if (u_6320 < 0.0) {
                        break 'c2;
                    }
                    v_6321 = m::abs(((((x_6317 - X_6326) as f64) * (-s_6324)) + (((y_6318 - Y_6327) as f64) * cc_6325)));;
                    w_6322 = (3.5 + (u_6320 * 0.2));;
                    if (v_6321 > w_6322) {
                        break 'c2;
                    }
                    q_6323 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6317, y_6318)));;
                    if (q_6323 > 3.9) {
                        break 'c2;
                    }
                    self.f_blend_941_0(o_6319, c_6315, ((a_6316 * (1.0 - (u_6320 / 84.0))) * m::min(1.0, ((1.0 - (v_6321 / w_6322)) * 2.2))));
                }
                x_6317 = x_6317 + 1; o_6319 = (o_6319 + 3);;
            }
            y_6318 = y_6318 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_blend_941_2(&self, o_5908: f64, c_5909: [f64; 3], a_5910: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5908; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5909[0] - (l_g_fb_5.getif(o_5908) as f64)) * a_5910)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5908 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5909[1] - (l_g_fb_5.getif((o_5908 + 1.0)) as f64)) * a_5910)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5908 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5909[2] - (l_g_fb_5.getif((o_5908 + 2.0)) as f64)) * a_5910)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_TOWN_1037(&self, S_6422: &R<S8>, a_6423: f64, fog_6424: f64, M_6425: &R<S29>) {
        let mut i_6426: i64 = 0;
        let mut p_6427: [f64; 2] = <[f64; 2]>::u();
        let mut u_6428: f64 = f64::NAN;
        let mut o_6429: f64 = f64::NAN;
        let mut b_6430: i64 = 0;
        i_6426 = 0;;
        'l1: while (i_6426 < self.g_TWN_5849.len()) {
            p_6427 = self.g_TWN_5849.get(i_6426);;
            u_6428 = (self.f_smooth01_150(a_6423, ((i_6426 as f64) / 18.0), (((i_6426 as f64) / 18.0) + 0.25)) * (1.0 - (0.45 * fog_6424)));;
            if (S_6422.P_.r().get(4) > 0.5) {
                u_6428 = (u_6428 * self.f_smooth01_150(m::sin(((S_6422.T_.get() * 0.5) + ((i_6426 as f64) * 0.55))), (-0.75), (-0.45)));;
            }
            o_6429 = self.f_pI_615_1(p_6427[0], p_6427[1]);;
            b_6430 = self.g_B_4029.r().getif(o_6429);;
            if ((u_6428 > 0.02) && ((((b_6430 as f64) == M_6425.d[19].get()) || ((b_6430 as f64) == M_6425.d[20].get())) || ((b_6430 as f64) == M_6425.d[21].get()))) {
                self.f_blend_941_2((((p_6427[1] * 128.0) + p_6427[0]) * 3.0), self.g_TW1_5822, u_6428);
                if ((p_6427[1] < 50.0) && same(self.g_DD_4030.r().get(self.g_B_4029.r().getif((o_6429 + 136.0))), self.g_DD_4030.r().get(b_6430))) {
                    self.f_blend_941_2(((((p_6427[1] + 1.0) * 128.0) + p_6427[0]) * 3.0), self.g_TW2_5823, (u_6428 * 0.8));
                }
            }
            i_6426 = i_6426 + 1;
        }
    }

    fn f_L_IN_1024(&self, g_6289: f64, d_6290: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6291: i64 = 0;
        let mut y_6292: i64 = 0;
        let mut o_6293: i64 = 0;
        let mut q_6294: i64 = 0;
        let mut a_6295: f64 = f64::NAN;
        let mut z_6296: i64 = 0;
        let mut p_6297: i64 = 0;
        y_6292 = 4;;
        'l1: while (y_6292 < 57) {
            x_6291 = 50;; o_6293 = (((y_6292 * 128) + 50) * 3);; p_6297 = self.f_pI_615_0(50, y_6292);;
            'l2: while (x_6291 < 114) {
                'c2: {
                    z_6296 = self.g_DRY_5768.r().geti(((y_6292 * 128) + x_6291));;
                    if !(z_6296 != 0) {
                        break 'c2;
                    }
                    q_6294 = self.g_B_4029.r().geti(p_6297);;
                    if ((self.g_DD_4030.r().get(q_6294) < 2.9) || (self.g_DD_4030.r().get(q_6294) > 3.905)) {
                        break 'c2;
                    }
                    a_6295 = (if (z_6296 == 1) { (self.g_LMG_5816.r().get(((y_6292 * 128) + x_6291)) * g_6289) } else { (self.g_LMD_5817.r().get(((y_6292 * 128) + x_6291)) * d_6290) });;
                    if (a_6295 < 0.02) {
                        break 'c2;
                    }
                    q_6294 = (q_6294 * 3);;
                    { let t0 = o_6293; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_LITC_5814.r().get(q_6294) - (l_g_fb_5.geti(o_6293) as f64)) * a_6295)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6293 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_LITC_5814.r().get((q_6294 + 1)) - (l_g_fb_5.geti((o_6293 + 1)) as f64)) * a_6295)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6293 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_LITC_5814.r().get((q_6294 + 2)) - (l_g_fb_5.geti((o_6293 + 2)) as f64)) * a_6295)); l_g_fb_5.set(t6, t8);  };
                }
                x_6291 = x_6291 + 1; o_6293 = (o_6293 + 3);; p_6297 = p_6297 + 1;
            }
            y_6292 = y_6292 + 1;
        }
    }

    fn f_lampOn_1048(&self, M_6520: &R<S29>, m_6521: f64, x_6522: i64, y_6523: i64, w_6524: i64, h_6525: i64, a_6526: f64) {
        let mut j_6527: i64 = 0;
        let mut i_6528: i64 = 0;
        j_6527 = 0;
        'l1: while (j_6527 < h_6525) {
            i_6528 = 0;
            'l2: while (i_6528 < w_6524) {
                if ((self.g_B_4029.r().geti(self.f_pI_615_0((x_6522 + i_6528), (y_6523 + j_6527))) as f64) == m_6521) {
                    self.f_blend_941_0((((((y_6523 + j_6527) * 128) + x_6522) + i_6528) * 3), (if ((i_6528 == (i32i(w_6524) >> (1 & 31))) || (w_6524 > 3)) { self.g_WLL_5827 } else { self.g_TW1_5822 }), a_6526);
                }
                i_6528 = i_6528 + 1;
            }
            j_6527 = j_6527 + 1;
        }
    }

    fn f_gpx_1070_1(&self, x_6705: i64, y_6706: i64, c_6707: [f64; 3], a_6708: f64) {
        let mut x_2_9226: i64 = 0;
        let mut y_2_9227: i64 = 0;
        x_2_9226 = x_6705;;
        y_2_9227 = y_6706;;
        if ((((x_2_9226 < 0) || (y_2_9227 < 0)) || (x_2_9226 > 127)) || (y_2_9227 > 63)) {
            return;
        }
        if (self.g_GND_5815.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9226, y_2_9227))) == 1) {
            self.f_blend_941_0((((y_2_9227 * 128) + x_2_9226) * 3), c_6707, a_6708);
        }
    }

    fn f_LIGHTS_1049(&self, k_6529: &R<S12>, S_6530: &R<S8>, M_6531: &R<S29>, dk_6532: f64) {
        let mut dt_6533: f64 = f64::NAN;
        let mut pg_6534: f64 = f64::NAN;
        let mut h_6535: f64 = f64::NAN;
        let mut i_6536: i64 = 0;
        let mut t_6537: i64 = 0;
        let mut a_6538: f64 = f64::NAN;
        let mut a_3_9158: f64 = f64::NAN;
        let mut a_4_9159: f64 = f64::NAN;
        let mut t_3_9161: i64 = 0;
        let mut i_3_9163: i64 = 0;
        dt_6533 = k_6529.dt_.get();
        pg_6534 = S_6530.wi_.get();
        h_6535 = S_6530.H_.get();
        {  let t0 = self.f_ap_939_0(S_6530.lg_.get(), vgf(&self.g_LGR_5745.atf(pg_6534), h_6535), (dt_6533 / 5.0)); S_6530.lg_.set(t0); };
        {  let t1 = self.f_ap_939_0(S_6530.ld_.get(), vgf(&self.g_LDO_5746.atf(pg_6534), h_6535), (dt_6533 / 6.0)); S_6530.ld_.set(t1); };
        {  let t2 = self.f_ap_939_0(S_6530.lo_.get(), vgf(&self.g_LOUT_5747.atf(pg_6534), h_6535), (dt_6533 / 3.0)); S_6530.lo_.set(t2); };
        self.f_L_IN_1024((S_6530.lg_.get() * (0.5 + (0.42 * dk_6532))), (S_6530.ld_.get() * (0.5 + (0.42 * dk_6532))));
        self.f_lampOn_1048(&M_6531, M_6531.d[22].get(), 60, 41, 3, 2, S_6530.lg_.get());
        self.f_lampOn_1048(&M_6531, M_6531.d[22].get(), 101, 41, 3, 2, S_6530.lg_.get());
        self.f_lampOn_1048(&M_6531, M_6531.d[22].get(), 74, 29, 3, 2, S_6530.ld_.get());
        if (S_6530.lg_.get() > 0.03) {
            a_6538 = ((0.08 + (0.14 * dk_6532)) * S_6530.lg_.get());;
            self.f_warm_652(61.0, 42.0, 13, a_6538, &Arr::of(vec![255.0, 160.0, 64.0]));
            self.f_warm_652(102.0, 42.0, 12, (a_6538 * 0.8), &Arr::of(vec![255.0, 160.0, 64.0]));
        }
        if (S_6530.ld_.get() > 0.03) {
            self.f_warm_652(75.0, 30.0, 12, ((0.1 + (0.14 * dk_6532)) * S_6530.ld_.get()), &Arr::of(vec![255.0, 160.0, 64.0]));
        }
        a_3_9158 = S_6530.lo_.get();;
        if (a_3_9158 > 0.02) {
            self.f_lampOn_1048(&M_6531, M_6531.d[23].get(), 44, 47, 3, 3, a_3_9158);
            self.f_warm_652(45.0, 48.0, 15, (((0.1 + (0.2 * dk_6532)) * a_3_9158) * (1.0 + (0.04 * m::sin((S_6530.T_.get() * 3.0))))), &Arr::of(vec![255.0, 156.0, 72.0]));
            if (dk_6532 > 0.05) {
                t_6537 = (-15);;
                'l1: while (t_6537 < 6) {
                    i_6536 = 0;;
                    'l2: while (i_6536 < 4) {
                        self.f_gpx_1070_1((45 + t_6537), (58 + i_6536), self.g_GOLD_5828, ((((a_3_9158 * dk_6532) * 0.45) * (1.0 - ((t_6537.abs() as f64) / 16.0))) * (1.0 - ((i_6536 as f64) * 0.22))));
                        i_6536 = i_6536 + 1;
                    }
                    t_6537 = t_6537 + 1;
                }
            }
        }
        a_4_9159 = ((S_6530.lg_.get() * dk_6532) * 0.3);;
        if (a_4_9159 > 0.02) {
            t_3_9161 = 50;;
            'l3: while (t_3_9161 < 114) {
                i_3_9163 = 0;;
                'l4: while (i_3_9163 < 3) {
                    self.f_gpx_1070_1(t_3_9161, (58 + i_3_9163), self.g_GOLD_5828, ((a_4_9159 * (1.0 - ((i_3_9163 as f64) * 0.3))) * (0.6 + (0.4 * self.f_hsh_84_1(i64f(m::floor(((t_3_9161 as f64) / 5.0))))))));
                    i_3_9163 = i_3_9163 + 1;
                }
                t_3_9161 = t_3_9161 + 1;
            }
        }
    }

    fn f_L_RAY_1025(&self, S_6298: &R<S8>, M_6299: &R<S29>, c_6300: &Arr<f64>, a_6301: f64, sl_6302: f64, sd_6303: i64) {
        let mut x_6304: i64 = 0;
        let mut y_6305: i64 = 0;
        let mut o_6306: i64 = 0;
        let mut d_6307: f64 = f64::NAN;
        let mut q_6308: i64 = 0;
        let mut w_6309: f64 = f64::NAN;
        let mut xs_6310: f64 = f64::NAN;
        let mut y0_6311: i64 = 0;
        let mut e_6312: f64 = f64::NAN;
        let mut L_6313: f64 = f64::NAN;
        w_6309 = (3.6 * S_6298.op_.get());
        xs_6310 = (82.0 + (m::sin(S_6298.az_.get()) * 20.0));
        y0_6311 = 13;
        L_6313 = m::min(1.0, a_6301);
        if ((a_6301 < 0.02) || (w_6309 < 0.5)) {
            return;
        }
        y_6305 = 6;;
        'l1: while (y_6305 < 36) {
            x_6304 = 60;; o_6306 = (((y_6305 * 128) + 60) * 3);;
            'l2: while (x_6304 < 104) {
                'c2: {
                    if (self.g_DRY_5768.r().geti(((y_6305 * 128) + x_6304)) != 2) {
                        break 'c2;
                    }
                    q_6308 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6304, y_6305));;
                    if ((self.g_DD_4030.r().get(q_6308) < 2.9) || (self.g_DD_4030.r().get(q_6308) > 3.6)) {
                        break 'c2;
                    }
                    e_6312 = (((x_6304 as f64) - xs_6310) * ((-sd_6303) as f64));;
                    if (e_6312 < -1.0) {
                        break 'c2;
                    }
                    d_6307 = m::abs((((y_6305 - y0_6311) as f64) - (e_6312 * sl_6302)));;
                    if (d_6307 > w_6309) {
                        break 'c2;
                    }
                    self.f_blend_941_1(o_6306, &c_6300, (if (((q_6308 as f64) == M_6299.d[24].get()) || ((q_6308 as f64) == M_6299.d[25].get())) { m::min(0.95, (L_6313 * 1.7)) } else { ((L_6313 * (if (d_6307 > (w_6309 - 1.2)) { 0.45 } else { 0.8 })) * (if (self.g_DD_4030.r().get(q_6308) > 3.3) { 0.6 } else { 1.0 })) }));
                }
                x_6304 = x_6304 + 1; o_6306 = (o_6306 + 3);;
            }
            y_6305 = y_6305 + 1;
        }
    }

    fn f_wetp_1054(&self, x_6571: f64, y_6572: f64) -> bool {
        let mut x_2_9174: i64 = 0;
        let mut y_2_9175: i64 = 0;
        x_2_9174 = i64f(m::floor(x_6571));;
        y_2_9175 = i64f(m::floor(y_6572));;
        return (((((x_2_9174 < 0) || (y_2_9175 < 0)) || (x_2_9174 > 127)) || (y_2_9175 > 63)) || !(self.g_DRY_5768.r().geti(((y_2_9175 * 128) + x_2_9174)) != 0));
    }

    fn f_pd2_648_2(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SPL_1060(&self, S_6621: &R<S8>, dt_6622: f64, hi_6623: &Arr<f64>) {
        let mut i_6624: i64 = 0;
        let mut q_6625: R<S24> = <R<S24>>::u();
        i_6624 = (S_6621.sp2_.r().len() - 1);;
        'l1: while (i_6624 >= 0) {
            'c1: {
                q_6625 = S_6621.sp2_.r().get(i_6624);;
                {  let t0 = q_6625.t_.get(); let t1 = (t0 + dt_6622); q_6625.t_.set(t1);  };
                {  let t2 = q_6625.vy_.get(); let t3 = (t2 + (70.0 * dt_6622)); q_6625.vy_.set(t3);  };
                {  let t4 = q_6625.x_.get(); let t5 = (t4 + (q_6625.vx_.get() * dt_6622)); q_6625.x_.set(t5);  };
                {  let t6 = q_6625.y_.get(); let t7 = (t6 + (q_6625.vy_.get() * dt_6622)); q_6625.y_.set(t7);  };
                if ((q_6625.t_.get() > 1.3) || (q_6625.y_.get() > { let t8 = q_6625.g_.get(); if tr(t8) { t8 } else { 60.0 } })) {
                    let _ = S_6621.sp2_.r().splice((i_6624 as f64), 1.0, vec![]);
                    break 'c1;
                }
                if !self.f_wetp_1054(q_6625.x_.get(), q_6625.y_.get()) {
                    break 'c1;
                }
                self.f_pd2_648_2(q_6625.x_.get(), q_6625.y_.get(), 99, &{ let t9 = q_6625.c_.get(); if t9.some() { t9 } else { hi_6623.clone() } }, (1.0 - (q_6625.t_.get() * 0.6)));
                if q_6625.c_.get().some() {
                    self.f_pd2_648_2((q_6625.x_.get() + 1.0), q_6625.y_.get(), 99, &q_6625.c_.get(), (0.9 - (q_6625.t_.get() * 0.6)));
                    self.f_pd2_648_2(q_6625.x_.get(), (q_6625.y_.get() + 1.0), 99, &q_6625.c_.get(), (0.9 - (q_6625.t_.get() * 0.6)));
                }
            }
            i_6624 = i_6624 - 1;
        }
    }

    fn f_floorAt_1055_0(&self, x_6573: f64, d_6574: f64) -> f64 {
        let l_g_TOPY_5767 = self.g_TOPY_5767.sl();
        let mut x_2_9176: i64 = 0;
        x_2_9176 = self.f_clamp_2_1(i64f(m::floor(x_6573)), 0, 127);;
        return (l_g_TOPY_5767.get(x_2_9176) + (if ((x_2_9176 < 46) || (x_2_9176 > 118)) { (d_6574 * 1.6) } else { 0.0 }));
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_pd2_648_3(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_RAIN_1056(&self, k_6575: &R<S12>, S_6576: &R<S8>, sl_6577: f64, am_6578: f64, len_6579: i64, hi_6580: &Arr<f64>, shc_6581: &Arr<f64>) {
        let mut P_6582: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6583: f64 = f64::NAN;
        let mut i_6584: i64 = 0;
        let mut j_6585: i64 = 0;
        let mut r_6586: R<S25> = <R<S25>>::u();
        let mut x_6587: f64 = f64::NAN;
        let mut y_6588: f64 = f64::NAN;
        let mut D_6589: f64 = f64::NAN;
        let mut g_6590: f64 = f64::NAN;
        P_6582 = S_6576.P_.get();
        dt_6583 = k_6575.dt_.get();
        i_6584 = 0;;
        'l1: while (i_6584 < 110) {
            'c1: {
                r_6586 = S_6576.rn_.r().get(i_6584);;
                if ((!r_6586.on_.get() && (r_6586.y_.get() > 0.0)) && (am_6578 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6586.y_.get(); let t1 = (t0 + ((dt_6583 * ((62.0 + (34.0 * P_6582.get(8))) + (24.0 * P_6582.get(4)))) * r_6586.s_.get())); r_6586.y_.set(t1);  };
                {  let t2 = r_6586.x_.get(); let t3 = (t2 + ((dt_6583 * sl_6577) * 70.0)); r_6586.x_.set(t3);  };
                g_6590 = (if tr(r_6586.d_.get()) { self.f_floorAt_1055_0(r_6586.x_.get(), r_6586.d_.get()) } else { 56.0 });;
                if (r_6586.y_.get() > g_6590) {
                    if (((r_6586.on_.get() && tr(r_6586.d_.get())) && (r_6586.y_.get() > 4.0)) && (self.f_rU_134() < 0.8)) {
                        let _ = S_6576.rg_.r().push(Arr::<f64>::of(vec![(r_6586.x_.get() + 1e-7), m::min(62.0, g_6590), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6586.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-30.0 * sl_6577) - 6.0), 130); r_6586.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6578); r_6586.on_.set(t6); };
                }
                if !r_6586.on_.get() {
                    break 'c1;
                }
                D_6589 = (if tr(r_6586.d_.get()) { 99.0 } else { 1.7 });;
                j_6585 = 0;;
                'l2: while (j_6585 < len_6579) {
                    'c2: {
                        x_6587 = (r_6586.x_.get() - (sl_6577 * (j_6585 as f64)));;
                        y_6588 = (r_6586.y_.get() - (j_6585 as f64));;
                        if (!self.f_wetp_1054(x_6587, y_6588) || (((y_6588 < 18.0) && (x_6587 < 62.0)) && ((i_6584 % 2) != 0))) {
                            break 'c2;
                        }
                        self.f_pd2_648_3((x_6587 + 1.0), y_6588, D_6589, &shc_6581, 0.16);
                        self.f_pd2_648_3(x_6587, y_6588, D_6589, &hi_6580, ((if tr(r_6586.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6585 > (len_6579 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6585 = j_6585 + 1;
                }
            }
            i_6584 = i_6584 + 1;
        }
    }

    fn f_F_RING_1071(&self, S_6709: &R<S8>, dt_6710: f64, hi_6711: &Arr<f64>) {
        let mut i_6712: i64 = 0;
        let mut a_6713: f64 = f64::NAN;
        let mut u_6714: i64 = 0;
        let mut q_6715: Arr<f64> = <Arr<f64>>::u();
        i_6712 = (S_6709.rg_.r().len() - 1);;
        'l1: while (i_6712 >= 0) {
            'c1: {
                q_6715 = S_6709.rg_.r().get(i_6712);;
                {  let t0 = q_6715.get(2); let t1 = (t0 + dt_6710); q_6715.set(2, t1);  };
                if (q_6715.get(2) > 0.45) {
                    let _ = S_6709.rg_.r().splice((i_6712 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6713 = (1.0 - (q_6715.get(2) / 0.45));;
                u_6714 = (1 + i64f(m::round((q_6715.get(2) * 5.0))));;
                self.f_pd2_648_2((q_6715.get(0) - (u_6714 as f64)), ((q_6715.get(1) - 1.0) - ((if (q_6715.get(2) < 0.25) { 1 } else { 0 }) as f64)), 99, &hi_6711, (a_6713 * 0.7));
                self.f_pd2_648_2((q_6715.get(0) + (u_6714 as f64)), ((q_6715.get(1) - 1.0) - ((if (q_6715.get(2) < 0.25) { 1 } else { 0 }) as f64)), 99, &hi_6711, (a_6713 * 0.7));
            }
            i_6712 = i_6712 - 1;
        }
    }

    fn f_pd2_648_4(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = x_4446;;
        y_2_8221 = y_4447;;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_5(&self, x_4446: i64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = x_4446;;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_RUN_1057(&self, S_6591: &R<S8>, a_6592: f64, hi_6593: &Arr<f64>) {
        let mut i_6594: i64 = 0;
        let mut u_6595: f64 = f64::NAN;
        let mut f_6596: f64 = f64::NAN;
        let mut sd_6597: i64 = 0;
        let mut T_6598: f64 = f64::NAN;
        let mut n_6599: i64 = 0;
        let mut y_6600: i64 = 0;
        let mut i_2_9183: i64 = 0;
        let mut sd_3_9185: i64 = 0;
        let mut u_3_9187: f64 = f64::NAN;
        let mut u_4_9188: f64 = f64::NAN;
        let mut f_3_9190: f64 = f64::NAN;
        let mut y_3_9192: f64 = f64::NAN;
        let mut y_4_9193: i64 = 0;
        T_6598 = S_6591.T_.get();
        n_6599 = 14;
        i_6594 = 0;;
        'l1: while (i_6594 < n_6599) {
            sd_6597 = (if ((i32i(i_6594) & i32i(1)) != 0) { 1 } else { (-1) });;
            u_6595 = (((T_6598 * (0.32 + (0.1 * self.f_hsh_84_1(i_6594)))) + self.f_hsh_84_0(((i_6594 as f64) * 3.3))) % 1.0);;
            f_6596 = (0.12 + (u_6595 * 1.4));;
            y_6600 = 0;;
            'l2: while (y_6600 < 3) {
                self.f_pd2_648_2(((82.0 + 0.5) + (((sd_6597 as f64) * 24.4) * m::sin((f_6596 - ((y_6600 as f64) * 0.045))))), (26.0 - (24.4 * m::cos((f_6596 - ((y_6600 as f64) * 0.045))))), 99, &hi_6593, (a_6592 * (0.95 - ((y_6600 as f64) * 0.25))));
                y_6600 = y_6600 + 1;
            }
            i_6594 = i_6594 + 1;
        }
        i_2_9183 = 0;;
        'l3: while (i_2_9183 < 6) {
            sd_3_9185 = (i32i(i_2_9183) & i32i(1));;
            u_3_9187 = (((T_6598 * 0.6) + self.f_hsh_84_0(((i_2_9183 as f64) * 2.1))) % 1.0);;
            y_3_9192 = (if (i_2_9183 < 4) { (30.0 + (u_3_9187 * 8.0)) } else { 0.0 });;
            if tr(y_3_9192) {
                f_3_9190 = (if (sd_3_9185 != 0) { (105.0 + ((y_3_9192 - 30.4) * 1.75)) } else { (59.0 - ((y_3_9192 - 30.4) * 1.75)) });;
                self.f_pd2_648_2(f_3_9190, y_3_9192, 99, &hi_6593, (a_6592 * 0.8));
                self.f_pd2_648_2((f_3_9190 - (if (sd_3_9185 != 0) { 1.5 } else { (-1.5) })), (y_3_9192 - 1.0), 99, &hi_6593, (a_6592 * 0.4));
            }
            i_2_9183 = i_2_9183 + 1;
        }
        y_4_9193 = 51;;
        'l4: while (y_4_9193 < 53) {
            if ((((((y_4_9193 as f64) - (T_6598 * 20.0)) % 4.0) + 4.0) % 4.0) < 2.6) {
                self.f_pd2_648_4(118, y_4_9193, 99, &hi_6593, a_6592);
            }
            y_4_9193 = y_4_9193 + 1;
        }
        u_4_9188 = ((T_6598 * 0.9) % 1.0);;
        self.f_pd2_648_5(45, (39.0 + ((u_4_9188 * u_4_9188) * 19.0)), 99, &hi_6593, (a_6592 * 0.9));
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_7(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SNOW_1059(&self, k_6611: &R<S12>, S_6612: &R<S8>, am_6613: f64) {
        let mut P_6614: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6615: f64 = f64::NAN;
        let mut i_6616: i64 = 0;
        let mut r_6617: R<S26> = <R<S26>>::u();
        let mut x_6618: f64 = f64::NAN;
        let mut q_6619: bool = false;
        let mut T_6620: f64 = f64::NAN;
        P_6614 = S_6612.P_.get();
        dt_6615 = k_6611.dt_.get();
        T_6620 = S_6612.T_.get();
        i_6616 = 0;;
        'l1: while (i_6616 < 60) {
            'c1: {
                r_6617 = S_6612.fk2_.r().get(i_6616);;
                if ((!r_6617.on_.get() && (r_6617.y_.get() > 0.0)) && (am_6613 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6617.y_.get(); let t1 = (t0 + ((dt_6615 * (4.0 + (r_6617.d_.get() * 5.0))) * (1.0 + (P_6614.get(10) * 1.6)))); r_6617.y_.set(t1);  };
                {  let t2 = r_6617.x_.get(); let t3 = (t2 + (dt_6615 * ((k_6611.wf_.get() * 9.0) + (P_6614.get(10) * 4.0)))); r_6617.x_.set(t3);  };
                if (r_6617.y_.get() > self.f_floorAt_1055_0(r_6617.x_.get(), (r_6617.d_.get() * 2.0))) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6617.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6617.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6613); r_6617.on_.set(t6); };
                }
                if !r_6617.on_.get() {
                    break 'c1;
                }
                x_6618 = (r_6617.x_.get() + (m::sin(((T_6620 * 0.8) + r_6617.ph_.get())) * 2.2));;
                if (!self.f_wetp_1054(x_6618, r_6617.y_.get()) || !self.f_wetp_1054((x_6618 + 1.0), (r_6617.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6619 = (r_6617.d_.get() > 0.5);;
                self.f_pd2_648_6(x_6618, r_6617.y_.get(), (if q_6619 { 99.0 } else { 2.99 }), [255.0, 255.0, 255.0], 0.95);
                if q_6619 {
                    self.f_pd2_648_7((x_6618 + 1.0), r_6617.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_7(x_6618, (r_6617.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_7((x_6618 + 1.0), (r_6617.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6616 = i_6616 + 1;
        }
    }

    fn f_floorAt_1055_1(&self, x_6573: f64, d_6574: i64) -> f64 {
        let l_g_TOPY_5767 = self.g_TOPY_5767.sl();
        let mut x_2_9176: i64 = 0;
        x_2_9176 = self.f_clamp_2_1(i64f(m::floor(x_6573)), 0, 127);;
        return (l_g_TOPY_5767.get(x_2_9176) + (if ((x_2_9176 < 46) || (x_2_9176 > 118)) { ((d_6574 as f64) * 1.6) } else { 0.0 }));
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1065(&self, S_6661: &R<S8>, dt_6662: f64, dk_6663: f64, hi_6664: &Arr<f64>) {
        let mut i_6665: i64 = 0;
        let mut r_6666: R<S27> = <R<S27>>::u();
        let mut x_6667: f64 = f64::NAN;
        let mut y_6668: f64 = f64::NAN;
        let mut c1_6669: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6670: [f64; 3] = <[f64; 3]>::u();
        let mut am_6671: f64 = f64::NAN;
        let mut g_6672: f64 = f64::NAN;
        let mut u_6673: bool = false;
        c1_6669 = [255.0, 255.0, 255.0];
        c2_6670 = (if (dk_6663 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6671 = S_6661.P_.r().get(9);
        i_6665 = 0;;
        'l1: while (i_6665 < 24) {
            'c1: {
                r_6666 = S_6661.hs_.r().get(i_6665);;
                if !r_6666.on_.get() {
                    {  let t0 = r_6666.w_.get(); let t1 = (t0 - dt_6662); r_6666.w_.set(t1);  };
                    if (r_6666.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.1, 0.9); r_6666.w_.set(t2); };
                        if (self.f_rU_134() < am_6671) {
                            r_6666.on_.set(true);;
                            r_6666.b_.set(0.0);;
                            {  let t3 = (if ((i_6665 % 2) != 0) { self.f_rR_135_0(2, 126) } else { self.f_rR_135_0(62, 102) }); r_6666.x_.set(t3); };
                            r_6666.y_.set(-4.0);;
                            r_6666.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6666.vx_.set(t4); };
                        }
                    }
                    break 'c1;
                }
                {  let t5 = r_6666.y_.get(); let t6 = (t5 + (r_6666.v_.get() * dt_6662)); r_6666.y_.set(t6);  };
                {  let t7 = r_6666.x_.get(); let t8 = (t7 + (r_6666.vx_.get() * dt_6662)); r_6666.x_.set(t8);  };
                if tr(r_6666.b_.get()) {
                    {  let t9 = r_6666.v_.get(); let t10 = (t9 + (150.0 * dt_6662)); r_6666.v_.set(t10);  };
                }
                if ((r_6666.x_.get() < 0.0) || (r_6666.x_.get() > 127.0)) {
                    r_6666.on_.set(false);;
                    break 'c1;
                }
                g_6672 = (self.f_floorAt_1055_1(r_6666.x_.get(), (i_6665 % 3)) - 1.0);;
                if ((r_6666.y_.get() >= g_6672) && (r_6666.v_.get() > 0.0)) {
                    if ((r_6666.b_.get() > 2.0) || ((r_6666.y_.get() > (g_6672 + 7.0)) && tr(r_6666.b_.get()))) {
                        r_6666.on_.set(false);;
                        break 'c1;
                    }
                    {  let t11 = r_6666.b_.get(); let n_ = t11 + 1.0; r_6666.b_.set(n_);  };
                    u_6673 = ((r_6666.x_.get() > 57.0) && (r_6666.x_.get() < 107.0));;
                    r_6666.v_.set(((if (r_6666.b_.get() == 1.0) { (-46) } else { (-28) }) as f64));;
                    {  let t12 = (if u_6673 { (((if (r_6666.x_.get() < 82.0) { (-1) } else { 1 }) as f64) * self.f_rR_135_0(10, 26)) } else { self.f_rR_135_0((-14), 14) }); r_6666.vx_.set(t12); };
                    r_6666.y_.set(g_6672);;
                }
                x_6667 = r_6666.x_.get();;
                y_6668 = r_6666.y_.get();;
                if (!self.f_wetp_1054(x_6667, y_6668) || !self.f_wetp_1054((x_6667 + 1.0), (y_6668 + 1.0))) {
                    break 'c1;
                }
                if (r_6666.v_.get() > 60.0) {
                    self.f_pd2_648_2(x_6667, (y_6668 - 2.0), 99, &hi_6664, 0.4);
                }
                self.f_pd2_648_8(x_6667, y_6668, 99, c1_6669, 1);
                self.f_pd2_648_8((x_6667 + 1.0), y_6668, 99, c1_6669, 1);
                self.f_pd2_648_8(x_6667, (y_6668 + 1.0), 99, c1_6669, 1);
                self.f_pd2_648_8((x_6667 + 1.0), (y_6668 + 1.0), 99, c2_6670, 1);
            }
            i_6665 = i_6665 + 1;
        }
    }

    fn f_gy_949_1(&self, x_5933: f64) -> f64 {
        return (if (x_5933 < 48.0) { (58.0 + ((48.0 - x_5933) * 0.05)) } else { 58.0 });
    }

    fn f_pd2_648_9(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1064(&self, S_6653: &R<S8>) {
        let l_g_TOPY_5767 = self.g_TOPY_5767.sl();
        let mut i_6654: i64 = 0;
        let mut r_6655: [f64; 3] = <[f64; 3]>::u();
        let mut x_6656: f64 = f64::NAN;
        let mut y_6657: f64 = f64::NAN;
        let mut u_6658: f64 = f64::NAN;
        let mut c1_6659: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6660: Arr<f64> = <Arr<f64>>::u();
        u_6658 = S_6653.G_.r().get(9);
        c1_6659 = self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0]));
        c2_6660 = self.f_C_1(&Arr::of(vec![176.0, 192.0, 234.0]));
        i_6654 = 0;;
        'l1: while (i_6654 < 120) {
            'c1: {
                r_6655 = S_6653.hp_.r().get(i_6654);;
                if (r_6655[2] > u_6658) {
                    break 'c1;
                }
                x_6656 = r_6655[0];;
                if ((x_6656 > 48.0) && (x_6656 < 116.0)) {
                    if ((i_6654 % 3) != 0) {
                        y_6657 = ((58 + (i_6654 % 4)) as f64);;
                    } else {
                        if ((x_6656 < 57.0) || (x_6656 > 107.0)) {
                            y_6657 = (l_g_TOPY_5767.getf(x_6656) - 1.0);;
                        } else {
                            break 'c1;
                        }
                    }
                } else {
                    y_6657 = (((i64f(m::round(self.f_gy_949_1(x_6656))) + (i_6654 % 5)) - (if ((i_6654 % 5) > 3) { 7 } else { 0 })) as f64);;
                }
                if (((x_6656 > 44.0) && (x_6656 < 48.0)) && (y_6657 < 58.0)) {
                    break 'c1;
                }
                self.f_pd2_648_9(x_6656, y_6657, 4.3, &c1_6659, 1);
                self.f_pd2_648_9((x_6656 + 1.0), y_6657, 4.3, &c2_6660, 1);
            }
            i_6654 = i_6654 + 1;
        }
    }

    fn f_F_GUT_1058(&self, S_6601: &R<S8>, dt_6602: f64, a_6603: f64, hi_6604: &Arr<f64>) {
        let mut s_6605: [f64; 4] = <[f64; 4]>::u();
        let mut n_6606: i64 = 0;
        let mut y_6607: f64 = f64::NAN;
        let mut x_6608: f64 = f64::NAN;
        let mut u_6609: f64 = f64::NAN;
        let mut T_6610: f64 = f64::NAN;
        T_6610 = S_6601.T_.get();
        n_6606 = 0;;
        'l1: while (n_6606 < 5) {
            s_6605 = self.g_SPT_5870.get(n_6606);;
            y_6607 = (s_6605[1] + 1.0);;
            'l2: while (y_6607 < s_6605[3]) {
                'c2: {
                    u_6609 = (((((y_6607 - (T_6610 * 52.0)) + ((n_6606 * 7) as f64)) % 11.0) + 11.0) % 11.0);;
                    if (u_6609 > ((7.0 * a_6603) + 1.0)) {
                        break 'c2;
                    }
                    x_6608 = (s_6605[0] + (s_6605[2] * (i64f(m::round(m::sqrt(((y_6607 - s_6605[1]) / 6.0)))) as f64)));;
                    self.f_pd2_648_2(x_6608, y_6607, 99, &hi_6604, 0.9);
                    if (u_6609 < 4.0) {
                        self.f_pd2_648_2((x_6608 + 1.0), y_6607, 99, &hi_6604, 0.5);
                    }
                }
                y_6607 = y_6607 + 1.0;
            }
            if (self.f_rU_134() < ((dt_6602 * 9.0) * a_6603)) {
                let _ = S_6601.sp2_.get().push({ let t0: f64 = (s_6605[0] + (s_6605[2] * m::sqrt(((s_6605[3] - s_6605[1]) / 6.0)))); let t1: f64 = (s_6605[3] - 1.0); let t2: f64 = self.f_rR_135_0((-12), 12); let t3: f64 = self.f_rR_135_0((-22), (-8)); let t4: f64 = 1e-7; let t5: f64 = (s_6605[3] + 1.0); R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(t5) }) });
            }
            n_6606 = n_6606 + 1;
        }
    }

    fn f_pd2_648_10(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8220: i64 = 0;
        let mut y_2_8221: i64 = 0;
        x_2_8220 = i64f(m::floor(x_4446));;
        y_2_8221 = i64f(m::floor(y_4447));;
        if (((((x_2_8220 < 0) || (y_2_8221 < 0)) || (x_2_8220 >= 128)) || (y_2_8221 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8221 * 136) + x_2_8220) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8221 * 128) + x_2_8220) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_LEAF_1061(&self, S_6626: &R<S8>, dt_6627: f64) {
        let mut a_6628: f64 = f64::NAN;
        let mut i_6629: i64 = 0;
        let mut q_6630: R<S28> = <R<S28>>::u();
        let mut y_6631: f64 = f64::NAN;
        a_6628 = m::max(S_6626.P_.r().get(5), S_6626.P_.r().get(4));
        if (((a_6628 > 0.1) && (self.f_rU_134() < ((dt_6627 * 4.0) * a_6628))) && (S_6626.lf2_.r().len() < 15)) {
            let _ = S_6626.lf2_.get().push({ let t0: f64 = -3.0; let t1: f64 = self.f_rR_135_0(24, 52); let t2: f64 = self.f_rR_135_0(0, 5); let t3: f64 = self.f_rR_135_1(0.8, 1.25); let t4: [f64; 3] = (Arr::<[f64; 3]>::of(vec![[255.0, 212.0, 80.0], [255.0, 140.0, 92.0], [255.0, 240.0, 160.0]])).get(i64f(m::floor((self.f_rU_134() * 2.99)))); R::new(S28 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), s_: Cell::new(t3), c_: Cell::new(t4) }) });
        }
        i_6629 = (S_6626.lf2_.r().len() - 1);;
        'l1: while (i_6629 >= 0) {
            'c1: {
                q_6630 = S_6626.lf2_.r().get(i_6629);;
                {  let t5 = q_6630.t_.get(); let t6 = (t5 + dt_6627); q_6630.t_.set(t6);  };
                {  let t7 = q_6630.x_.get(); let t8 = (t7 + ((dt_6627 * 32.0) * q_6630.s_.get())); q_6630.x_.set(t8);  };
                y_6631 = ((q_6630.y_.get() - (5.0 * m::sin(((q_6630.t_.get() * 1.4) * q_6630.s_.get())))) - (m::max(0.0, (q_6630.x_.get() - 20.0)) * 0.12));;
                if (q_6630.x_.get() > 130.0) {
                    let _ = S_6626.lf2_.r().splice((i_6629 as f64), 1.0, vec![]);
                    break 'c1;
                }
                if !self.f_wetp_1054(q_6630.x_.get(), y_6631) {
                    break 'c1;
                }
                self.f_pd2_648_10(q_6630.x_.get(), y_6631, 3.9, q_6630.c_.get(), 1);
                self.f_pd2_648_10((q_6630.x_.get() + 1.0), y_6631, 3.9, q_6630.c_.get(), 1);
                if (m::sin((q_6630.t_.get() * 7.0)) > 0.0) {
                    self.f_pd2_648_10(q_6630.x_.get(), (y_6631 + 1.0), 3.9, q_6630.c_.get(), 1);
                }
            }
            i_6629 = i_6629 - 1;
        }
    }

    fn f_F_ICE_1062(&self, S_6632: &R<S8>, a_6633: f64, hi_6634: &Arr<f64>) {
        let mut i_6635: i64 = 0;
        let mut j_6636: i64 = 0;
        let mut q_6637: i64 = 0;
        let mut u_6638: f64 = f64::NAN;
        let mut p_6639: [f64; 2] = <[f64; 2]>::u();
        i_6635 = 0;;
        'l1: while (i_6635 < 10) {
            'c1: {
                p_6639 = self.g_ICX_5875.get(i_6635);;
                if (i_6635 > 7) {
                    break 'c1;
                }
                q_6637 = i64f(m::round((a_6633 * (2.0 + (2.8 * self.f_hsh_84_0(((i_6635 as f64) * 3.3)))))));;
                j_6636 = 0;;
                'l2: while (j_6636 < q_6637) {
                    self.f_pd2_648_7(p_6639[0], (p_6639[1] + (j_6636 as f64)), 99, (if (j_6636 < (q_6637 - 1)) { [244.0, 250.0, 255.0] } else { [200.0, 224.0, 255.0] }), 0.92);
                    j_6636 = j_6636 + 1;
                }
                if (S_6632.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_6638 = (((S_6632.T_.get() * 0.7) + ((i_6635 as f64) * 0.37)) % 1.0);;
                if (u_6638 < 0.5) {
                    self.f_pd2_648_2(p_6639[0], ((p_6639[1] + (q_6637 as f64)) + ((u_6638 * u_6638) * 40.0)), 99, &hi_6634, 0.8);
                }
            }
            i_6635 = i_6635 + 1;
        }
    }

    fn f_FALL_1063(&self, k_6640: &R<S12>, S_6641: &R<S8>, M_6642: &R<S29>, dk_6643: f64, hi_6644: &Arr<f64>) {
        let mut P_6645: Arr<f64> = <Arr<f64>>::u();
        let mut G_6646: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6647: f64 = f64::NAN;
        let mut am_6648: f64 = f64::NAN;
        let mut sl_6649: f64 = f64::NAN;
        let mut shc_6650: Arr<f64> = <Arr<f64>>::u();
        let mut len_6651: i64 = 0;
        let mut u_6652: f64 = f64::NAN;
        let mut am_2_9208: f64 = f64::NAN;
        let mut u_2_9209: f64 = f64::NAN;
        P_6645 = S_6641.P_.get();
        G_6646 = S_6641.G_.get();
        dt_6647 = k_6640.dt_.get();
        sl_6649 = (((P_6645.get(4) * 0.8) + (P_6645.get(10) * 0.25)) + 0.06);
        shc_6650 = self.f_C_1(&(if (dk_6643 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6651 = i64f(m::round(((3.0 + (4.0 * P_6645.get(8))) + P_6645.get(4))));
        if false {
            return;
        }
        self.f_F_SPL_1060(&S_6641, dt_6647, &hi_6644);
        am_6648 = ((((P_6645.get(2) * 0.5) + P_6645.get(8)) + (P_6645.get(4) * 0.85)) + (P_6645.get(10) * 0.24));;
        S_6641.rnf_.set((if (am_6648 >= 0.01) { 3.0 } else { m::max(0.0, (S_6641.rnf_.get() - dt_6647)) }));;
        if (S_6641.rnf_.get() > 0.0) {
            self.f_F_RAIN_1056(&k_6640, &S_6641, sl_6649, am_6648, len_6651, &hi_6644, &shc_6650);
        }
        self.f_F_RING_1071(&S_6641, dt_6647, &hi_6644);
        u_6652 = (((P_6645.get(2) + P_6645.get(8)) + (0.8 * P_6645.get(4))) + (0.4 * P_6645.get(10)));;
        if (u_6652 > 0.05) {
            self.f_F_RUN_1057(&S_6641, m::min(1.0, u_6652), &hi_6644);
        }
        am_2_9208 = (P_6645.get(3) + (P_6645.get(10) * 0.3));;
        S_6641.snf_.set((if (am_2_9208 >= 0.01) { 18.0 } else { m::max(0.0, (S_6641.snf_.get() - dt_6647)) }));;
        if (S_6641.snf_.get() > 0.0) {
            self.f_F_SNOW_1059(&k_6640, &S_6641, am_2_9208);
        }
        S_6641.hlf_.set((if (P_6645.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6641.hlf_.get() - dt_6647)) }));;
        if (S_6641.hlf_.get() > 0.0) {
            self.f_HAIL_1065(&S_6641, dt_6647, dk_6643, &hi_6644);
        }
        if (G_6646.get(9) > 0.01) {
            self.f_H_LIE_1064(&S_6641);
        }
        if (P_6645.get(8) > 0.05) {
            self.f_F_GUT_1058(&S_6641, dt_6647, P_6645.get(8), &hi_6644);
        }
        self.f_F_LEAF_1061(&S_6641, dt_6647);
        u_2_9209 = m::max(G_6646.get(10), G_6646.get(3));;
        if (u_2_9209 > 0.1) {
            self.f_F_ICE_1062(&S_6641, u_2_9209, &hi_6644);
        }
    }

    fn f_POST_1050(&self, k_6539: &R<S12>, S_6540: &R<S8>, M_6541: &R<S29>) {
        let mut Q_6542: Arr<f64> = <Arr<f64>>::u();
        let mut P_6543: Arr<f64> = <Arr<f64>>::u();
        let mut G_6544: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6545: [f64; 3] = <[f64; 3]>::u();
        let mut T_6546: f64 = f64::NAN;
        let mut dt_6547: f64 = f64::NAN;
        let mut a_6548: f64 = f64::NAN;
        let mut u_6549: f64 = f64::NAN;
        let mut c_6550: Arr<f64> = <Arr<f64>>::u();
        let mut q_6551: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6552: f64 = f64::NAN;
        let mut wn_6553: f64 = f64::NAN;
        let mut w1_6554: f64 = f64::NAN;
        let mut off_6555: bool = false;
        let mut dc_6556: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6557: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6558: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6559: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6560: i64 = 0;
        let mut u_2_9164: f64 = f64::NAN;
        let mut u_3_9165: f64 = f64::NAN;
        let mut u_4_9166: f64 = f64::NAN;
        let mut a_2_9167: f64 = f64::NAN;
        let mut a_3_9168: f64 = f64::NAN;
        let mut c_2_9169: [f64; 3] = <[f64; 3]>::u();
        Q_6542 = S_6540.W_.get();
        P_6543 = S_6540.P_.get();
        G_6544 = S_6540.G_.get();
        w3_6545 = k_6539.w3_.get();
        T_6546 = S_6540.T_.get();
        dt_6547 = k_6539.dt_.get();
        dk_6552 = (1.0 - w3_6545[0]);
        wn_6553 = w3_6545[2];
        w1_6554 = w3_6545[1];
        off_6555 = false;
        hi_6559 = self.f_C_1(&(if (dk_6552 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        sd_6560 = (if (wn_6553 > 0.5) { 1 } else { (-1) });
        self.g_EDGE_4114.set(self.g_EDGE__5809.get());;
        if !self.g_SKYM_5812.get().some() {
            self.f_TABLES_1008(&M_6541);
        }
        dc_6556 = self.f_MIX3_942(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6561: f64 = a0_; let mut h_6562: f64 = a1_;         return (if (h_6562 == 1.0) { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6561))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35) } else { (if (h_6562 == 2.0) { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6561))).at(2).d[1].get(), &Arr::of(vec![255.0, 251.0, 232.0]), (if (i_6561 == 7.0) { 0.3 } else { 0.8 })) } else { w_.f_C_1(&Arr::of(vec![255.0, 253.0, 238.0])) }) });
 } }); FnV::of(r_) }, &S_6540, w3_6545);;
        hc_6557 = self.f_SCOL_943(Sym(105), &S_6540, w3_6545);;
        sky_6558 = self.f_SCOL_943(Sym(117), &S_6540, w3_6545);;
        u_6549 = self.f_smooth01_150(wn_6553, 0.5, 1.0);;
        a_6548 = ((((Q_6542.get(0) + (Q_6542.get(6) * 0.8)) + (Q_6542.get(5) * 0.85)) + (Q_6542.get(11) * 0.4)) * u_6549);;
        if (a_6548 > 0.03) {
            self.f_STARS_1031(&S_6540, a_6548, (((Q_6542.get(0) + (0.45 * Q_6542.get(5))) + (0.35 * Q_6542.get(6))) * u_6549));
            self.f_COMET_1032(&S_6540, (self.f_smooth01_150(P_6543.get(0), 0.4, 1.0) * u_6549));
        }
        if (w1_6554 > 0.02) {
            self.f_L_LOW_1067(&hc_6557, (w1_6554 * (0.45 + (0.35 * S_6540.dsc_.r().get(4)))), (12 + 6), 42, 60, 22);
        }
        if (wn_6553 > 0.02) {
            self.f_L_LOW_1067(&hc_6557, (wn_6553 * ((0.42 * (1.0 - S_6540.dsc_.r().get(4))) + 0.2)), 34, 43, 62, 15);
        }
        self.g_S_DAY_5820.set(w3_6545[0]);;
        self.f_FRONT_1034(&S_6540, &M_6541, w3_6545, T_6546, dt_6547);
        if (S_6540.dsc_.r().get(1) < 50.0) {
            self.f_L_DISC_1030_0(S_6540.dsc_.r().get(0), S_6540.dsc_.r().get(1), (4.8 + (1.2 * w1_6554)), &dc_6556, &hc_6557, (S_6540.dsc_.r().get(2) * S_6540.dfa_.get()));
        }
        if (S_6540.dsc_.r().get(3) < 50.0) {
            self.f_L_DISC_1030_1(117, S_6540.dsc_.r().get(3), 4.4, &dc_6556, &hc_6557, (S_6540.dsc_.r().get(2) * S_6540.dfa_.get()));
            if (((S_6540.dsc_.r().get(2) * S_6540.dfa_.get()) > 0.5) && (S_6540.dsc_.r().get(3) < ((19 + 6) as f64))) {
                self.f_gx3_1053((117 - 2), (S_6540.dsc_.r().get(3) - 1.0), 0.12);
                self.f_gx3_1053((117 + 1), (S_6540.dsc_.r().get(3) + 1.0), 0.1);
            }
        }
        c_6550 = self.f_MIX3_942(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6563: f64 = a0_; let mut h_6564: f64 = a1_;         return (if (h_6564 == 0.0) { Arr::<f64>::of(vec![250.0, 253.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6563))).atf(h_6564).d[0].get(), (if (h_6564 == 1.0) { 0.36 } else { 0.44 })) });
 } }); FnV::of(r_) }, &S_6540, w3_6545);;
        q_6551 = Arr::<f64>::of(vec![(c_6550.get(0) * 0.86), (c_6550.get(1) * 0.91), (c_6550.get(2) * 0.98)]);;
        u_2_9164 = self.f_smooth01_150(S_6540.sno_.get(), 0.1, 0.95);;
        if (u_2_9164 > 0.01) {
            self.f_L_SNOWG_1066(&c_6550, &q_6551, u_2_9164);
            self.f_L_CAP_1027(&c_6550, u_2_9164);
        }
        if !off_6555 {
            self.f_DSNOW_1046(&S_6540, dt_6547, &c_6550, &q_6551);
        }
        if ((P_6543.get(5) + P_6543.get(4)) > 0.05) {
            self.f_L_GUST_1039(&S_6540, &hc_6557, ((0.36 * P_6543.get(5)) + (0.3 * P_6543.get(4))));
        }
        S_6540.shd_.set(1.0);;
        if (Q_6542.get(6) > 0.02) {
            self.f_L_SHADE_1029(&S_6540, (Q_6542.get(6) * (((0.32 * w3_6545[0]) + (0.14 * w1_6554)) + (0.22 * wn_6553))));
            {  let t0 = (1.0 - ((Q_6542.get(6) * 0.75) * (1.0 - self.f_smooth01_150(m::sin((((60.0 - (T_6546 * 9.0)) * 6.283185307179586) / 104.0)), (-0.25), 0.3)))); S_6540.shd_.set(t0); };
        }
        if (P_6543.get(1) > 0.02) {
            self.f_L_SWEEP_1041(&S_6540, &hc_6557, (P_6543.get(1) * (((0.34 * w3_6545[0]) + (0.26 * w1_6554)) + (0.2 * wn_6553))));
        }
        if (S_6540.bz_.get() > 0.03) {
            self.f_L_BREEZE_1040(&S_6540, &hc_6557, (S_6540.bz_.get() * (((0.5 * w3_6545[0]) + (0.4 * w1_6554)) + (0.34 * wn_6553))));
        }
        a_2_9167 = (((((Q_6542.get(0) + Q_6542.get(5)) + (Q_6542.get(6) * 0.9)) + (Q_6542.get(3) * 0.6)) + (Q_6542.get(9) * 0.4)) + (Q_6542.get(1) * 0.2));;
        u_3_9165 = ((a_2_9167 * (((w1_6554 * 0.7) + (wn_6553 * 0.4)) + (w3_6545[0] * 0.12))) + (Q_6542.get(11) * (0.26 + (0.26 * w1_6554))));;
        if (u_3_9165 > 0.02) {
            self.f_L_RIM_1028(&dc_6556, m::min(0.8, u_3_9165), sd_6560);
        }
        if !off_6555 {
            self.f_FLASH_1036(&S_6540, &M_6541, dt_6547, &Q_6542, w1_6554);
        }
        self.f_RAINBOW_1069(&S_6540, w3_6545, dt_6547);
        {  let t1 = self.f_ap_939_1(S_6540.tl_.get(), (if (tr(S_6540.H_.get()) || (S_6540.wi_.get() == 4.0)) { 1 } else { 0 }), (dt_6547 / 9.0)); S_6540.tl_.set(t1); };
        self.f_SHADOWS_1043(&S_6540, w3_6545);
        c_2_9169 = [m::min(255.0, ((sky_6558.get(0) * 0.8) + 50.0)), m::min(255.0, ((sky_6558.get(1) * 0.8) + 50.0)), m::min(255.0, ((sky_6558.get(2) * 0.8) + 50.0))];;
        self.f_TSMOKE_1047(&S_6540, c_2_9169, 0.8);
        u_4_9166 = ((((G_6544.get(2) + G_6544.get(8)) + (0.7 * G_6544.get(10))) + (0.4 * G_6544.get(9))) + (0.5 * G_6544.get(4)));;
        if (u_4_9166 > 0.05) {
            self.f_PUDDLES_1044(&S_6540, [(sky_6558.get(0) * 0.92), (sky_6558.get(1) * 0.94), sky_6558.get(2)], u_4_9166, (S_6540.lg_.get() * dk_6552), T_6546, G_6544.get(10));
        }
        if (G_6544.get(8) > 0.03) {
            self.f_STREAM_1045(&S_6540, &M_6541, G_6544.get(8), [(sky_6558.get(0) * 0.8), (sky_6558.get(1) * 0.88), (sky_6558.get(2) * 0.92)], T_6546);
        }
        if (Q_6542.get(7) > 0.02) {
            self.f_L_FOG_1033(&self.f_PCOL_945(Sym(146), &S_6540, w3_6545), Q_6542.get(7), T_6546, &S_6540, &M_6541);
            self.f_L_PATCH_1068((if (wn_6553 > 0.5) { 117.0 } else { S_6540.dsc_.r().get(0) }), (if (wn_6553 > 0.5) { S_6540.dsc_.r().get(3) } else { S_6540.dsc_.r().get(1) }), &dc_6556, (Q_6542.get(7) * (((w3_6545[0] * 0.75) + (w1_6554 * 0.55)) + (wn_6553 * 0.3))));
            self.f_L_BEAM_1026(&S_6540, [255.0, (226.0 - (20.0 * dk_6552)), (160.0 - (20.0 * dk_6552))], (((Q_6542.get(7) * S_6540.op_.get()) * S_6540.ld_.get()) * (0.5 + (0.12 * dk_6552))));
        }
        if (S_6540.tl_.get() > 0.02) {
            self.f_L_TOWN_1037(&S_6540, S_6540.tl_.get(), Q_6542.get(7), &M_6541);
        }
        self.f_LIGHTS_1049(&k_6539, &S_6540, &M_6541, dk_6552);
        a_3_9168 = ((S_6540.dsc_.r().get(4) * S_6540.shd_.get()) * self.f_smooth01_150((if (wn_6553 > 0.5) { S_6540.az_.get() } else { (-S_6540.az_.get()) }), 0.3, 0.7));;
        self.f_L_RAY_1025(&S_6540, &M_6541, &(if (wn_6553 > 0.5) { hc_6557.clone() } else { (if (w1_6554 > 0.4) { Arr::<f64>::of(vec![255.0, 206.0, 120.0]) } else { Arr::<f64>::of(vec![255.0, 250.0, 206.0]) }) }), (a_3_9168 * (((0.62 * w3_6545[0]) + (0.5 * w1_6554)) + (0.36 * wn_6553))), (if ((w1_6554 > 0.4) && (wn_6553 < 0.5)) { 0.34 } else { 0.5 }), sd_6560);
        self.f_FALL_1063(&k_6539, &S_6540, &M_6541, dk_6552, &hi_6559);
    }

    fn f_anon_984(&self, k_6082: &R<S12>, S_6083: &R<S8>, M_6084: &R<S29>) {
        self.f_POST_1050(&k_6082, &S_6083, &M_6084);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6760: i64 = 0;
        let mut y_2_6761: i64 = 0;
        let mut c_2_6762: Arr<f64> = <Arr<f64>>::u();
        x_2_6760 = x_367;;
        y_2_6761 = y_368;;
        if (((((x_2_6760 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6760 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6761 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6761 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6762 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6761 * 128) + x_2_6760) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6762.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6762.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6762.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6762.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6762.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6762.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8109: i64 = 0;
        let mut y_2_8110: i64 = 0;
        x_2_8109 = i64f(m::floor(x_4203));;
        y_2_8110 = i64f(m::floor(y_4204));;
        if (((((x_2_8109 >= 0) && (y_2_8110 >= 0)) && (x_2_8109 < 128)) && (y_2_8110 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8109, y_2_8110)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_8109, y_2_8110, &col_4206, a_4207);
        }
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S29>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8215: R<S20> = <R<S20>>::u();
        let mut r_2_8217: i64 = 0;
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
                q_3_8215 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8215.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8215.a_.set(t7);  };
                if (q_3_8215.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8215.a_.get() / 0.85));;
                if tr(q_3_8215.w_.get()) {
                    r_4444 = (1.0 + (q_3_8215.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8215.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8215.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[111].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8217 = i64f(m::round((q_3_8215.a_.get() * 4.0)));;
                    self.f_pd2_648_7(((q_3_8215.x_.get() - 1.0) - (r_2_8217 as f64)), ((q_3_8215.y_.get() - 2.0) + ((if (r_2_8217 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_7(((q_3_8215.x_.get() + 1.0) + (r_2_8217 as f64)), ((q_3_8215.y_.get() - 2.0) + ((if (r_2_8217 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_7(q_3_8215.x_.get(), (q_3_8215.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
                }
            }
            i_4441 = i_4441 - 1;
        }
    }

    fn f_rainStrips_645(&self, k_4405: &R<S12>, S_4406: &R<S8>, wn_4407: f64, mx_4408: i64) {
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
        let mut hi_2_8201: Arr<f64> = <Arr<f64>>::u();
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
            dl_4422 = (if near_4419 { 99.0 } else { ((mx_4408 as f64) * 0.62) });
            a_4423 = (S_4406.wr_.get() * (if near_4419 { 0.8 } else { 0.5 }));
            hi_4424 = (if (wn_4407 > 0.5) { (if near_4419 { Arr::of(vec![207.0, 224.0, 255.0]) } else { Arr::of(vec![142.0, 166.0, 220.0]) }) } else { (if near_4419 { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![234.0, 242.0, 255.0]) }) });
            sh_4425 = self.f_C_1(&(if (wn_4407 > 0.5) { Arr::of(vec![20.0, 28.0, 68.0]) } else { Arr::of(vec![60.0, 86.0, 136.0]) }));
            hi_2_8201 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648_3(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648_3((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8201, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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

    fn f_flakes_646(&self, k_4427: &R<S12>, S_4428: &R<S8>, mx_4429: i64) {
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
            dl_4434 = (if (q_4432.d_.get() > 0.45) { 99.0 } else { ((mx_4429 as f64) * 0.6) });
            a_4435 = S_4428.sn_.get();
            self.f_pd2_648_6(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_6((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_6(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_6((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_969(&self, c_6008: &R<S9>, o_6009: &R<S0>) {
        let l_g_PQ9_6001 = self.g_PQ9_6001.sl();
        let l_g_PK9_6000 = self.g_PK9_6000.sl();
        let l_g_LUT_5991 = self.g_LUT_5991.sl();
        let l_g_RIM_5992 = self.g_RIM_5992.sl();
        let l_g_SNO_5993 = self.g_SNO_5993.sl();
        let l_g_NC_5996 = self.g_NC_5996.sl();
        let l_g_GM_5998 = self.g_GM_5998.sl();
        let l_g_D_5986 = self.g_D_5986.sl();
        let l_g_EM_5994 = self.g_EM_5994.sl();
        let l_g_DN_5987 = self.g_DN_5987.sl();
        let l_g_NS_5995 = self.g_NS_5995.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6010: R<S12> = <R<S12>>::u();
        let mut x0_6011: Sym = Sym(0);
        let mut S_6012: R<S8> = <R<S8>>::u();
        let mut dt_6013: f64 = f64::NAN;
        let mut x_6014: i64 = 0;
        let mut y_6015: i64 = 0;
        let mut i_6016: i64 = 0;
        let mut j_6017: i64 = 0;
        let mut e1_6018: f64 = f64::NAN;
        let mut wd_6019: f64 = f64::NAN;
        let mut wn_6020: f64 = f64::NAN;
        let mut w3_6021: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6022: f64 = f64::NAN;
        let mut wi_6023: i64 = 0;
        let mut G_6024: R<S13> = <R<S13>>::u();
        let mut gc_6025: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6026: f64 = f64::NAN;
        let mut vg_6027: f64 = f64::NAN;
        let mut back_6028: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6029: f64 = f64::NAN;
        let mut wr_6030: f64 = f64::NAN;
        let mut st_6031: f64 = f64::NAN;
        let mut sno_6032: f64 = f64::NAN;
        let mut wash_6033: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6034: f64 = f64::NAN;
        let mut fl_6035: f64 = f64::NAN;
        let mut pa_6036: bool = false;
        let mut ph_6037: i64 = 0;
        let mut ck_6038: bool = false;
        let mut q_6039: R<S14> = <R<S14>>::u();
        let mut op_6040: R<S15> = <R<S15>>::u();
        let mut col_6041: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6042: f64 = f64::NAN;
        let mut resp_6043: f64 = f64::NAN;
        let mut g1_6044: f64 = f64::NAN;
        let mut u_6045: f64 = f64::NAN;
        let mut v_6046: f64 = f64::NAN;
        let mut a_6047: f64 = f64::NAN;
        let mut p_6048: i64 = 0;
        let mut rm_6049: f64 = f64::NAN;
        let mut sn_6050: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6051: f64 = f64::NAN;
        let mut gy_6052: f64 = f64::NAN;
        let mut key_6053: i64 = 0;
        let mut ss_6054: f64 = f64::NAN;
        let mut ez_6055: f64 = f64::NAN;
        let mut eg_6056: f64 = f64::NAN;
        let mut s0b_6057: f64 = f64::NAN;
        let mut rk_6058: f64 = f64::NAN;
        let mut tr_6059: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6060: f64 = f64::NAN;
        let mut s1_6061: f64 = f64::NAN;
        let mut s2_6062: f64 = f64::NAN;
        let mut sa_6063: f64 = f64::NAN;
        let mut Z_6064: Ta<u8> = <Ta<u8>>::u();
        let mut m_6065: i64 = 0;
        let mut d_6066: f64 = f64::NAN;
        let mut s_6067: f64 = f64::NAN;
        let mut r_6068: f64 = f64::NAN;
        let mut g_6069: f64 = f64::NAN;
        let mut b_6070: f64 = f64::NAN;
        let mut u1_6071: f64 = f64::NAN;
        let mut l1_6072: f64 = f64::NAN;
        let mut o_2_8901: i64 = 0;
        let mut x0_3_8903: f64 = f64::NAN;
        let mut i_2_8904: i64 = 0;
        let mut i_3_8905: i64 = 0;
        let mut i_4_8906: i64 = 0;
        let mut i_5_8907: i64 = 0;
        let mut i_6_8908: i64 = 0;
        let mut i_7_8909: f64 = f64::NAN;
        let mut i_8_8910: i64 = 0;
        let mut i_9_8911: i64 = 0;
        let mut i_10_8912: i64 = 0;
        let mut i_11_8913: i64 = 0;
        let mut wash_2_8914: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_8917: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_8918: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_8919: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_8925: f64 = f64::NAN;
        let mut j_4_8926: i64 = 0;
        let mut p_3_8931: i64 = 0;
        let mut p_4_8932: f64 = f64::NAN;
        let mut p_5_8933: f64 = f64::NAN;
        let mut x_3_8935: i64 = 0;
        let mut x_4_8936: i64 = 0;
        let mut x_5_8937: i64 = 0;
        let mut y_3_8941: i64 = 0;
        let mut y_4_8942: i64 = 0;
        let mut s_3_8951: f64 = f64::NAN;
        let mut s_4_8952: i64 = 0;
        k_6010 = self.f_wk_88(&c_6008, &o_6009);
        if (self.g_def_5982.pal_.get().some() && o_6009.page_.get().some()) {
            x0_6011 = o_6009.page_.get();;
            k_6010.storm_.set((x0_6011 == Sym(134)));;
            k_6010.snow_.set((x0_6011 == Sym(135)));;
            k_6010.rain_.set((((((x0_6011 == Sym(133)) || (x0_6011 == Sym(134))) || (x0_6011 == Sym(137))) || (x0_6011 == Sym(138))) || (x0_6011 == Sym(139))));;
        }
        S_6012 = c_6008.st_.r().pc_.get();
        dt_6013 = k_6010.dt_.get();
        self.g_DD_4030.set(self.g_D_5986.clone());;
        if !S_6012.clone().some() {
            S_6012 = { let t0 = c_6008.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6010.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6010.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6010.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6010.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6010.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6010.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_5982.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { W_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), T_: Cell::new(t9), dsc_: JC::new(<Arr<f64>>::u()), sfr_: JC::new(<R<S22>>::u()), Ld_: JC::new(<Arr<f64>>::u()), dfa_: Cell::new(f64::NAN), sno_: Cell::new(f64::NAN), sl_: JC::new(<Arr<R<S23>>>::u()), sp2_: JC::new(<Arr<R<S24>>>::u()), shd_: Cell::new(f64::NAN), bz_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), fsh_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), wi_: Cell::new(f64::NAN), wet_: Cell::new(false), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), tl_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), lg_: Cell::new(f64::NAN), op_: Cell::new(f64::NAN), ld_: Cell::new(f64::NAN), lo_: Cell::new(f64::NAN), az_: Cell::new(f64::NAN), rnf_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S25>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), snf_: Cell::new(f64::NAN), fk2_: JC::new(<Arr<R<S26>>>::u()), hlf_: Cell::new(f64::NAN), hs_: JC::new(<Arr<R<S27>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S28>>>::u()), Gd_: JC::new(<Arr<f64>>::u()), sn__: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), el_: Cell::new(f64::NAN), gv_: Cell::new(f64::NAN), gp_: Cell::new(f64::NAN), nt_: Cell::new(false), ane_: Cell::new(f64::NAN), bul_: Cell::new(f64::NAN), k0_: JC::new(<R<S12>>::u()), bg_: Cell::new(t16), wc_: Cell::new(f64::NAN), jog_: Cell::new(f64::NAN), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S29>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6012.base_.get());;
            S_6012.k0_.set(k_6010.clone());;
            S_6012.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6012.page_.set(o_6009.page_.get());;
            S_6012.wy_.set((o_6009.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6010, &S_6012) as f64); S_6012.wi_.set(t23); };
            S_6012.W_.r().setf(S_6012.wi_.get(), 1.0);;
            {  let t24 = S_6012.W_.r().slice(f64::NAN, f64::NAN); S_6012.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6010.el_.get(); S_6012.e3_.set(t26); t26 }; S_6012.e2_.set(t25); };
            self.f_BUILD_955(&self.g_M_5985);
            if self.g_def_5982.init_.get().some() {
                self.f_anon_970(&S_6012);
            }
        }
        e1_6018 = (1.0 - m::exp(((-dt_6013) * (if self.g_def_5982.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6012.T_.get(); let t28 = (t27 + dt_6013); S_6012.T_.set(t28);  };
        {  let t29 = S_6012.dr_.get(); let t30 = (t29 + (dt_6013 * (0.8 + (k_6010.wf_.get() * 9.0)))); S_6012.dr_.set(t30);  };
        {  let t31 = S_6012.wv_.get(); let t32 = (t31 + (dt_6013 * (1.6 + (k_6010.wf_.get() * 5.0)))); S_6012.wv_.set(t32);  };
        {  let t33 = S_6012.cx_.get(); let t34 = (t33 + (dt_6013 * (2.6 + (k_6010.wf_.get() * 9.0)))); S_6012.cx_.set(t34);  };
        {  let t35 = S_6012.la_.get(); let t36 = (t35 + ((((if (k_6010.lights_.get() || k_6010.rain_.get()) { 1 } else { 0 }) as f64) - S_6012.la_.get()) * e1_6018)); S_6012.la_.set(t36);  };
        {  let t37 = S_6012.wr_.get(); let t38 = (t37 + ((((if k_6010.rain_.get() { 1 } else { 0 }) as f64) - S_6012.wr_.get()) * e1_6018)); S_6012.wr_.set(t38);  };
        {  let t39 = S_6012.sn_.get(); let t40 = (t39 + ((((if k_6010.snow_.get() { 1 } else { 0 }) as f64) - S_6012.sn_.get()) * e1_6018)); S_6012.sn_.set(t40);  };
        {  let t41 = S_6012.cl_.get(); let t42 = (t41 + ((((if k_6010.cloudy_.get() { 1 } else { 0 }) as f64) - S_6012.cl_.get()) * e1_6018)); S_6012.cl_.set(t42);  };
        {  let t43 = S_6012.st_.get(); let t44 = (t43 + ((((if k_6010.storm_.get() { 1 } else { 0 }) as f64) - S_6012.st_.get()) * e1_6018)); S_6012.st_.set(t44);  };
        {  let t45 = S_6012.hz_.get(); let t46 = (t45 + ((k_6010.haze_.get() - S_6012.hz_.get()) * e1_6018)); S_6012.hz_.set(t46);  };
        if self.g_def_5982.pal_.get().some() {
            x0_3_8903 = (1.0 - m::exp(((-dt_6013) * 0.42)));;
            {  let t47 = S_6012.e3_.get(); let t48 = (t47 + ((k_6010.el_.get() - S_6012.e3_.get()) * x0_3_8903)); S_6012.e3_.set(t48);  };
            {  let t49 = S_6012.e2_.get(); let t50 = (t49 + ((S_6012.e3_.get() - S_6012.e2_.get()) * x0_3_8903)); S_6012.e2_.set(t50);  };
            k_6010.el_.set(S_6012.e2_.get());;
        }
        wd_6019 = self.f_clamp_2_0(((k_6010.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6020 = self.f_clamp_2_0(((0.12 - k_6010.el_.get()) / 0.5), 0, 1);
        w3_6021 = [wd_6019, ((1.0 - wd_6019) - wn_6020), wn_6020];
        {  let t51 = S_6012.bt_.get(); let t52 = (t51 + dt_6013); S_6012.bt_.set(t52);  };
        if (S_6012.bt_.get() > S_6012.bg_.get()) {
            S_6012.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6012.bg_.set(t53); };
            {  let t54 = S_6012.bi_.get(); let n_ = t54 + 1.0; S_6012.bi_.set(n_);  };
            S_6012.bp_.set(({ let t56 = self.g_def_5982.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6012.bi_.get() % (({ let t55 = self.g_def_5982.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6012.st_.get() * self.f_smooth01_150(S_6012.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_6012.bt_.get(), 2.4, 4.2))); S_6012.bo_.set(t57); };
        ew_6022 = (1.0 - m::exp(((-dt_6013) * 0.55)));
        S_6012.page_.set(o_6009.page_.get());;
        if (o_6009.wind_.get() >= 20.0) {
            S_6012.wy_.set(true);;
        } else {
            if (o_6009.wind_.get() < 16.0) {
                S_6012.wy_.set(false);;
            }
        }
        wi_6023 = i64f({  let t58 = (self.f_wxi_638(&k_6010, &S_6012) as f64); S_6012.wi_.set(t58); t58 });;
        i_6016 = 0;;
        'l1: while (i_6016 < 12) {
            { let t59 = S_6012.W1_.get(); let t60 = i_6016; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6016 == wi_6023) { 1 } else { 0 }) as f64) - S_6012.W1_.r().get(i_6016)) * ew_6022)); t59.set(t60, t62);  };
            { let t63 = S_6012.W_.get(); let t64 = i_6016; let t65 = t63.get(t64); let t66 = (t65 + ((S_6012.W1_.r().get(i_6016) - S_6012.W_.r().get(i_6016)) * ew_6022)); t63.set(t64, t66);  };
            i_6016 = i_6016 + 1;
        }
        k_6010.w3_.set(w3_6021);;
        S_6012.k_.set(k_6010.clone());;
        S_6012.M_.set(self.g_M_5985.clone());;
        k_6010.la_.set(S_6012.la_.get());;
        G_6024 = (if self.g_def_5982.gl_.get().some() { self.f_glowOf_640(&self.g_def_5982.gl_.get(), &S_6012.W_.get(), w3_6021) } else { self.g_def_5982.glow_.get() });
        gc_6025 = self.f_m3_628(&G_6024.c_.get(), w3_6021);
        gsr_6026 = self.f_n3_629(&G_6024.s_.get(), w3_6021);
        vg_6027 = self.f_n3_629(&{ let t67 = G_6024.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6021);
        back_6028 = self.f_m3_628(&{ let t68 = (self.g_def_5982.mats_.r().dg(self.g_names_5983.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6021);
        cl_6029 = S_6012.cl_.get();
        wr_6030 = S_6012.wr_.get();
        st_6031 = S_6012.st_.get();
        sno_6032 = S_6012.sn_.get();
        wash_6033 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_5982.wo_.get(); if t70.some() { t70 } else { self.g_def_5982.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_5982.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6030) + (0.4 * st_6031))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6032 * 0.45));
        nt_6034 = self.f_clamp_2_0((wn_6020 + (w3_6021[1] * 0.35)), 0, 1);
        if tr(self.g_def_5982.wk_.get()) {
            wash_6033 = self.f_mix_4(&wash_6033, &self.g_def_5982.wo_.get(), (self.g_def_5982.wk_.get() * (1.0 - (sno_6032 * 0.6))));;
        }
        wash_2_8914 = self.f_mix_4(&wash_6033, &self.f_mix_4(&{ let t72 = self.g_def_5982.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6030) + (0.2 * st_6031))), nt_6034);;
        S_6012.fz_.set(({ let t73 = S_6012.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6010.fl_.get() - { let t74 = S_6012.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6013) * 2.6))))));;
        fl_6035 = (S_6012.fz_.get() * 0.42);
        pa_6036 = (!self.g_def_5982.pal_.get().some() || !(self.g_pkS_6002.get().same(&S_6012.clone())));
        ph_6037 = 0;
        ck_6038 = pa_6036;
        if !pa_6036 {
            self.g_pkH_6003.set(((self.g_pkH_6003.get() + 1) % 4));;
            ph_6037 = self.g_pkH_6003.get();;
        }
        if self.g_def_5982.pal_.get().some() {
            i_2_8904 = 0;;
            'l2: while (i_2_8904 < 12) {
                l_g_PQ9_6001.seti(i_2_8904, i64f(m::round((S_6012.W_.r().get(i_2_8904) * 500.0))));;
                i_2_8904 = i_2_8904 + 1;
            }
            i_3_8905 = 0;;
            'l3: while (i_3_8905 < 3) {
                l_g_PQ9_6001.seti((12 + i_3_8905), i64f(m::round((vg(&w3_6021, i_3_8905) * 500.0))));;
                i_3_8905 = i_3_8905 + 1;
            }
            l_g_PQ9_6001.seti(15, i64f(m::round((S_6012.hz_.get() * 500.0))));;
            l_g_PQ9_6001.seti(16, i64f(m::round((S_6012.la_.get() * 500.0))));;
            l_g_PQ9_6001.seti(17, i64f(m::round((S_6012.wr_.get() * 500.0))));;
            l_g_PQ9_6001.seti(18, i64f(m::round(({ let t75 = S_6012.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6036 {
                i_4_8906 = 0;;
                'l4: while (i_4_8906 < 19) {
                    if !same(l_g_PK9_6000.get(((ph_6037 * 19) + i_4_8906)), l_g_PQ9_6001.get(i_4_8906)) {
                        ck_6038 = true;;
                    }
                    i_4_8906 = i_4_8906 + 1;
                }
            }
            if ck_6038 {
                i_5_8907 = 0;;
                'l5: while (i_5_8907 < 76) {
                    if (pa_6036 || (i64f(m::floor(((i_5_8907 as f64) / 19.0))) == ph_6037)) {
                        l_g_PK9_6000.set(i_5_8907, l_g_PQ9_6001.get((i_5_8907 % 19)));;
                    }
                    i_5_8907 = i_5_8907 + 1;
                }
            }
        }
        if ck_6038 {
            self.g_pkS_6002.set(S_6012.clone());; i_6_8908 = ph_6037;;
            'l6: while (i_6_8908 < 108) {
                q_6039 = self.g_def_5982.mats_.r().dg(self.g_names_5983.get(i_6_8908));
                op_6040 = { let t76 = q_6039._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6041 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6039._1_.get(), q_6039._2_.get(), q_6039._3_.get()]), w3_6021);
                dd_6042 = (1.0 - (q_6039._0_.get() / 5.0));
                resp_6043 = (if (op_6040.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6042) * dd_6042)) } else { op_6040.g_.get() });
                if self.g_def_5982.pal_.get().some() {
                    col_6041 = self.f_palOf_639(&self.g_def_5982.pal_.get(), self.g_names_5983.get(i_6_8908), &q_6039, &S_6012.W_.get(), w3_6021);;
                }
                if op_6040.lm_.get().some() {
                    col_6041 = self.f_mix_4(&col_6041, &self.f_m3_628(&op_6040.lm_.get(), w3_6021), S_6012.lm_.get());;
                }
                if op_6040.off_.get().some() {
                    col_6041 = self.f_mix_4(&self.f_m3_628(&op_6040.off_.get(), w3_6021), &col_6041, S_6012.la_.get());;
                }
                if tr(op_6040.bank_.get()) {
                    col_2_8917 = self.f_mix_4(&col_6041, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6032 * (0.42 - (0.27 * wn_6020))));;
                    col_6041 = self.f_mix_4(&self.f_scl_5(&col_2_8917, ((1.0 - (0.13 * wr_6030)) - (0.17 * st_6031))), &wash_2_8914, 0.12);;
                } else {
                    if tr(op_6040.blt_.get()) {
                        col_6041 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6041, m::min(1.0, (S_6012.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6040.e_.get()) && !self.g_def_5982.pal_.get().some()) {
                            col_3_8918 = self.f_mix_4(&col_6041, &wash_2_8914, m::min(0.85, (cl_6029 * (((((0.34 + (0.13 * wr_6030)) + (0.09 * st_6031)) * ({ let t77 = self.g_def_5982.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_5982.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6042))) * (if (op_6040.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_8908 != 0) { 0.0 } else { 0.3 })))));;
                            col_6041 = self.f_scl_5(&col_3_8918, (1.0 - ((((0.05 * cl_6029) + (0.09 * wr_6030)) + (0.12 * st_6031)) * (if (op_6040.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_8919 = self.f_mix_4(&col_6041, &back_6028, (if tr(op_6040.e_.get()) { 0.0 } else { ((S_6012.hz_.get() * 0.55) * (if (i_6_8908 != 0) { (0.35 + (0.65 * dd_6042)) } else { 0.0 })) }));;
                if ((fl_6035 > 0.004) && !self.g_def_5982.pal_.get().some()) {
                    col_4_8919 = self.f_mix_4(&col_4_8919, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6035 * (0.15 + (0.85 * dd_6042))));;
                }
                g1_6044 = ((gsr_6026 * resp_6043) * (if self.g_def_5982.pal_.get().some() { (if (i_6_8908 != 0) { ((1.0 - (0.75 * w3_6021[1])) - (0.45 * w3_6021[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6029)) - (0.1 * st_6031)) }));
                j_6017 = 0;;
                'l7: while (j_6017 < 32) {
                    u_6045 = ((j_6017 as f64) / ((32 - 1) as f64));
                    v_6046 = (if (tr(op_6040.e_.get()) || tr(op_6040.ns_.get())) { 1.0 } else { (vg_6027 + ((1.0 - vg_6027) * m::min(1.0, (u_6045 * 1.6)))) });
                    a_6047 = (((g1_6044 * u_6045) * u_6045) * (3.0 - (2.0 * u_6045)));
                    p_6048 = (((i_6_8908 * 32) + j_6017) * 3);
                    x_6014 = 0;;
                    'l8: while (x_6014 < 3) {
                        l_g_LUT_5991.set((p_6048 + x_6014), (((col_4_8919.get(x_6014) * v_6046) * (1.0 - a_6047)) + (gc_6025.get(x_6014) * a_6047)));;
                        x_6014 = x_6014 + 1;
                    }
                    j_6017 = j_6017 + 1;
                }
                rm_6049 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6021) * (1.0 - (0.3 * wr_6030)));
                sn_6050 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_8919, (0.12 + (0.42 * wn_6020)));
                x_3_8935 = 0;;
                'l9: while (x_3_8935 < 3) {
                    l_g_RIM_5992.set(((i_6_8908 * 3) + x_3_8935), ((if (x_3_8935 == 0) { 255.0 } else { ((gc_6025.get(x_3_8935) * 0.5) + 127.0) }) * rm_6049));;
                    l_g_SNO_5993.set(((i_6_8908 * 3) + x_3_8935), sn_6050.get(x_3_8935));;
                    x_3_8935 = x_3_8935 + 1;
                }
                if tr(op_6040.nr_.get()) {
                    l_g_RIM_5992.seti((i_6_8908 * 3), (-1));;
                }
                if tr(op_6040.nc_.get()) {
                    l_g_NC_5996.seti(i_6_8908, 1);;
                }
                i_6_8908 = (i_6_8908 + (if pa_6036 { 1 } else { 4 }));;
            }
        }
        gx_6051 = G_6024.x_.get();
        gy_6052 = G_6024.y_.get();
        key_6053 = ((((i64f(m::round((gx_6051 * 4.0))) * 8192) + i64f(m::round((gy_6052 * 4.0)))) * 8192) + i64f(m::round(G_6024.r_.get())));
        if ((key_6053 as f64) != self.g_gkey_5999.get()) {
            self.g_gkey_5999.set((key_6053 as f64));;
            y_6015 = 0;;
            'l10: while (y_6015 < 64) {
                x_4_8936 = 0;;
                'l11: while (x_4_8936 < 128) {
                    i_7_8909 = (((x_4_8936 as f64) - gx_6051) / G_6024.r_.get());;
                    j_3_8925 = (((y_6015 as f64) - gy_6052) / (G_6024.r_.get() * { let t79 = G_6024.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_5998.seti(((y_6015 * 128) + x_4_8936), (if (((i_7_8909 * i_7_8909) + (j_3_8925 * j_3_8925)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_8909 * i_7_8909) + (j_3_8925 * j_3_8925)))) * ((32 - 1) as f64)))) }));;
                    x_4_8936 = x_4_8936 + 1;
                }
                y_6015 = y_6015 + 1;
            }
        }
        self.g_B_4029.set(S_6012.buf_.get());;
        self.g_B_4029.r().put(&S_6012.base_.r(), f64::NAN);
        if !self.g_def_5982.noBank_.get() {
            self.f_bank_633(&k_6010, &S_6012, &self.g_M_5985, &self.g_def_5982);
        }
        if self.g_def_5982.dyn__.get().some() {
            self.f_anon_983(&k_6010, &S_6012, &self.g_M_5985);
        }
        y_3_8941 = 0;;
        'l12: while (y_3_8941 < 64) {
            i_8_8910 = self.f_pI_615_0(0, y_3_8941);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_8910 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_8910 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_8910 - 3); let t82 = self.g_B_4029.r().geti(i_8_8910); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_8911 = self.f_pI_615_0(127, y_3_8941);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_8911 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_8911 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_8911 + 3); let t91 = self.g_B_4029.r().geti(i_9_8911); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_8941 = y_3_8941 + 1;
        }
        j_4_8926 = 1;;
        'l13: while (j_4_8926 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_8926)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_8926)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_8926 = j_4_8926 + 1;
        }
        ss_6054 = self.f_n3_629(&(if self.g_def_5982.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6021);
        ez_6055 = 0.0;
        rk_6058 = 1.0;
        if (self.g_def_5982.pal_.get().some() && (w3_6021[0] < 0.999)) {
            i_10_8912 = 0;;
            'l14: while (i_10_8912 < 12) {
                ez_6055 = (ez_6055 + (S_6012.W_.r().get(i_10_8912) * ((self.g_EDGE_4114.r().at(i_10_8912)[0] * w3_6021[1]) + (self.g_EDGE_4114.r().at(i_10_8912)[1] * w3_6021[2]))));;
                i_10_8912 = i_10_8912 + 1;
            }
            rk_6058 = w3_6021[0];;
        }
        tr_6059 = { let t98 = self.g_def_5982.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6060 = (tr_6059[0] * ss_6054);
        s1_6061 = (tr_6059[1] * ss_6054);
        s2_6062 = (tr_6059[2] * ss_6054);
        sa_6063 = k_6010.sa_.get();
        Z_6064 = self.g_B_4029.get();
        y_4_8942 = 0;; o_2_8901 = 0;;
        'l15: while (y_4_8942 < 64) {
            x_5_8937 = 0;; i_11_8913 = self.f_pI_615_0(0, y_4_8942);;
            'l16: while (x_5_8937 < 128) {
                m_6065 = Z_6064.geti(i_11_8913);;
                d_6066 = l_g_D_5986.get(m_6065);;
                p_3_8931 = (((m_6065 * 32) + l_g_GM_5998.geti(((y_4_8942 * 128) + x_5_8937))) * 3);;
                r_6068 = l_g_LUT_5991.get(p_3_8931);;
                g_6069 = l_g_LUT_5991.get((p_3_8931 + 1));;
                b_6070 = l_g_LUT_5991.get((p_3_8931 + 2));;
                if !(l_g_EM_5994.geti(m_6065) != 0) {
                    u1_6071 = l_g_DN_5987.get(Z_6064.geti((i_11_8913 - 136)));;
                    l1_6072 = l_g_DN_5987.get(Z_6064.geti((i_11_8913 - 1)));;
                    if !(l_g_NS_5995.geti(m_6065) != 0) {
                        s_6067 = 0.0;;
                        if (u1_6071 > d_6066) {
                            s_6067 = 0.3;;
                        } else {
                            if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 + 136))) > d_6066) {
                                s_6067 = 0.26;;
                            } else {
                                if (l1_6072 > d_6066) {
                                    s_6067 = 0.26;;
                                } else {
                                    if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 + 1))) > d_6066) {
                                        s_6067 = 0.16;;
                                    } else {
                                        if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - (2 * 136)))) > d_6066) {
                                            s_6067 = 0.19;;
                                        } else {
                                            if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 + (2 * 136)))) > d_6066) {
                                                s_6067 = 0.16;;
                                            } else {
                                                if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - 2))) > d_6066) {
                                                    s_6067 = 0.15;;
                                                } else {
                                                    if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - (3 * 136)))) > d_6066) {
                                                        s_6067 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 + (3 * 136)))) > d_6066) {
                                                            s_6067 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - 3))) > d_6066) {
                                                                s_6067 = 0.06;;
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
                        if tr(s_6067) {
                            r_6068 = (r_6068 * (1.0 - (s_6067 * s0_6060)));;
                            g_6069 = (g_6069 * (1.0 - (s_6067 * s1_6061)));;
                            b_6070 = (b_6070 * (1.0 - (s_6067 * s2_6062)));;
                        }
                    }
                    if ((((ez_6055 > 0.02) && !(l_g_NS_5995.geti(m_6065) != 0)) && (d_6066 > 0.85)) && (l_g_RIM_5992.get((m_6065 * 3)) >= 0.0)) {
                        s_3_8951 = (d_6066 - 0.4);;
                        if ((u1_6071 < s_3_8951) || ((if ((x_5_8937 as f64) < gx_6051) { l_g_DN_5987.get(Z_6064.geti((i_11_8913 + 1))) } else { l1_6072 }) < s_3_8951)) {
                            eg_6056 = ((ez_6055 * (0.16 + (((1 * l_g_GM_5998.geti(((y_4_8942 * 128) + x_5_8937))) as f64) / ((32 - 1) as f64)))) * (if (u1_6071 < s_3_8951) { 1.0 } else { 0.8 }));;
                            if (eg_6056 > 0.9) {
                                eg_6056 = 0.9;;
                            }
                            r_6068 = (r_6068 + ((gc_6025.get(0) - r_6068) * eg_6056));;
                            g_6069 = (g_6069 + ((gc_6025.get(1) - g_6069) * eg_6056));;
                            b_6070 = (b_6070 + ((gc_6025.get(2) - b_6070) * eg_6056));;
                        }
                    }
                    s_4_8952 = (m_6065 * 3);;
                    if (l_g_RIM_5992.get(s_4_8952) >= 0.0) {
                        if (u1_6071 < d_6066) {
                            if (((sa_6063 > 0.05) && !(l_g_NS_5995.geti(m_6065) != 0)) && !(l_g_NC_5996.geti(m_6065) != 0)) {
                                r_6068 = (r_6068 + ((l_g_SNO_5993.get(s_4_8952) - r_6068) * sa_6063));;
                                g_6069 = (g_6069 + ((l_g_SNO_5993.get((s_4_8952 + 1)) - g_6069) * sa_6063));;
                                b_6070 = (b_6070 + ((l_g_SNO_5993.get((s_4_8952 + 2)) - b_6070) * sa_6063));;
                            } else {
                                r_6068 = (r_6068 + ((rk_6058 * l_g_RIM_5992.get(s_4_8952)) * (1.0 - (r_6068 / 255.0))));;
                                g_6069 = (g_6069 + ((rk_6058 * l_g_RIM_5992.get((s_4_8952 + 1))) * (1.0 - (g_6069 / 255.0))));;
                                b_6070 = (b_6070 + ((rk_6058 * l_g_RIM_5992.get((s_4_8952 + 2))) * (1.0 - (b_6070 / 255.0))));;
                            }
                        } else {
                            if (l1_6072 < d_6066) {
                                s0b_6057 = (0.5 * rk_6058);;
                                r_6068 = (r_6068 + ((l_g_RIM_5992.get(s_4_8952) * s0b_6057) * (1.0 - (r_6068 / 255.0))));;
                                g_6069 = (g_6069 + ((l_g_RIM_5992.get((s_4_8952 + 1)) * s0b_6057) * (1.0 - (g_6069 / 255.0))));;
                                b_6070 = (b_6070 + ((l_g_RIM_5992.get((s_4_8952 + 2)) * s0b_6057) * (1.0 - (b_6070 / 255.0))));;
                            } else {
                                if ((((sa_6063 > 0.4) && !(l_g_NS_5995.geti(m_6065) != 0)) && !(l_g_NC_5996.geti(m_6065) != 0)) && (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - (2 * 136)))) < d_6066)) {
                                    p_4_8932 = ((sa_6063 - 0.4) * 1.1);;
                                    r_6068 = (r_6068 + ((l_g_SNO_5993.get(s_4_8952) - r_6068) * p_4_8932));;
                                    g_6069 = (g_6069 + ((l_g_SNO_5993.get((s_4_8952 + 1)) - g_6069) * p_4_8932));;
                                    b_6070 = (b_6070 + ((l_g_SNO_5993.get((s_4_8952 + 2)) - b_6070) * p_4_8932));;
                                } else {
                                    if (((((sa_6063 > 0.7) && !(l_g_NS_5995.geti(m_6065) != 0)) && !(l_g_NC_5996.geti(m_6065) != 0)) && (d_6066 > 3.0)) && (l_g_DN_5987.get(Z_6064.geti((i_11_8913 - (3 * 136)))) < d_6066)) {
                                        p_5_8933 = 0.5;;
                                        r_6068 = (r_6068 + ((l_g_SNO_5993.get(s_4_8952) - r_6068) * p_5_8933));;
                                        g_6069 = (g_6069 + ((l_g_SNO_5993.get((s_4_8952 + 1)) - g_6069) * p_5_8933));;
                                        b_6070 = (b_6070 + ((l_g_SNO_5993.get((s_4_8952 + 2)) - b_6070) * p_5_8933));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8901, r_6068);;
                l_g_fb_5.set((o_2_8901 + 1), g_6069);;
                l_g_fb_5.set((o_2_8901 + 2), b_6070);;
                x_5_8937 = x_5_8937 + 1; i_11_8913 = i_11_8913 + 1; o_2_8901 = (o_2_8901 + 3);;
            }
            y_4_8942 = y_4_8942 + 1;
        }
        if (!self.g_def_5982.noBank_.get() && (S_6012.bo_.get() > 0.05)) {
            self.f_warm_652((S_6012.bp_.get()[0] + 3.0), (S_6012.bp_.get()[1] + 17.0), 26, (0.24 * S_6012.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_5982.post_.get().some() {
            self.f_anon_984(&k_6010, &S_6012, &self.g_M_5985);
        }
        if !self.g_def_5982.ownWx_.get() {
            self.f_splashes_647(&k_6010, &S_6012, &self.g_M_5985, &self.g_def_5982);
            self.f_rainStrips_645(&k_6010, &S_6012, wn_6020, 5);
            self.f_flakes_646(&k_6010, &S_6012, 5);
        }
    }

    fn f___frame_1073(&self, op_6717: f64, t_6718: f64, dt_6719: f64, tod_6720: Sym, wx_6721: Sym, wind_6722: f64, page_6723: Sym, haze_6724: f64, lights_6725: bool, k_6726: f64, tt_6727: f64, p_6728: f64) {
        let mut o_6729: R<S0> = <R<S0>>::u();
        let mut a_6730: R<S1> = <R<S1>>::u();
        let mut q_6731: R<S2> = <R<S2>>::u();
        let mut q_2_9231: R<S2> = <R<S2>>::u();
        let mut q_4_9233: R<S2> = <R<S2>>::u();
        let mut a_2_9234: R<S1> = <R<S1>>::u();
        let mut a_3_9235: R<S1> = <R<S1>>::u();
        let mut a_4_9236: R<S1> = <R<S1>>::u();
        if (op_6717 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6729 = R::new(S0 { tod_: Cell::new(tod_6720), wx_: Cell::new(wx_6721), wind_: Cell::new(wind_6722), haze_: Cell::new(haze_6724), lights_: Cell::new(lights_6725), future_: Cell::new(wx_6721), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6723) });
        self.g___c_308.t_.set(t_6718);;
        self.g___c_308.dt_.set(dt_6719);;
        if (op_6717 == 1.0) {
            q_6731 = self.f_evCtx_154(&o_6729, &self.g___c_308);;
            a_6730 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6726)), t0_: Cell::new(t_6718), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6727), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6730.clone());;
            if (a_6730.d_.r().start_.get()).some() {
                self.call0((a_6730.d_.r().start_.get()), &a_6730.clone(), &q_6731.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6730.skip_.get());;
            self.g___dur_311.set(a_6730.dur_.get());;
            if a_6730.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6717 == 2.0) {
            a_2_9234 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9234.clone().some() {
                a_2_9234.tt_.set(tt_6727);;
                a_2_9234.p_.set(p_6728);;
                if (a_2_9234.d_.r().draw_.get()).some() {
                    q_2_9231 = self.f_evCtx_154(&o_6729, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9234.d_.r().draw_.get()), &a_2_9234.clone(), &q_2_9231.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6717 == 3.0) {
            a_3_9235 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9235.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9235.d_.r().end_.get()).some() {
                    q_4_9233 = self.f_evCtx_154(&o_6729, &self.g___c_308);;
                    self.call2((a_3_9235.d_.r().end_.get()), &a_3_9235.clone(), &q_4_9233.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9236 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9236.clone().some() {
            a_4_9236.tt_.set(tt_6727);;
            a_4_9236.p_.set(p_6728);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_969(&self.g___c_308, &o_6729);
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
        let mut x_2_7157: i64 = 0;
        let mut y_2_7158: i64 = 0;
        x_2_7157 = x_1316;;
        y_2_7158 = y_1317;;
        if ((((x_2_7157 < 0) || (y_2_7158 < 0)) || (x_2_7157 >= 128)) || (y_2_7158 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7158 * 128) + x_2_7157)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7157, y_2_7158, &col_1318, a_1319);
    }

    fn f_pd_626_0(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8111: i64 = 0;
        let mut y_2_8112: i64 = 0;
        x_2_8111 = i64f(m::floor(x_4208));;
        y_2_8112 = i64f(m::floor(y_4209));;
        if (((((x_2_8111 >= 0) && (y_2_8112 >= 0)) && (x_2_8111 < 128)) && (y_2_8112 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8111, y_2_8112))) < d_4210)) {
            self.f_ep_141(x_2_8111, y_2_8112, &col_4211, a_4212);
        }
    }

    fn f_anon_988(&self, e_6091: &R<S1>) {
        let mut p_6092: f64 = f64::NAN;
        let mut a_6093: f64 = f64::NAN;
        let mut i_6094: i64 = 0;
        p_6092 = e_6091.p_.get();
        a_6093 = self.f_env_151(p_6092, 0.2, 0.6);
        i_6094 = 0;;
        'l1: while (i_6094 < 12) {
            self.f_pd_626_0(((46.0 - (p_6092 * 34.0)) + (i_6094 as f64)), ((20.0 + (p_6092 * 9.0)) - ((i_6094 as f64) * 0.35)), 0.3, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6093 * (1.0 - ((i_6094 as f64) / 12.0))));
            i_6094 = i_6094 + 1;
        }
    }

    fn f_pd_626_1(&self, x_4208: i64, y_4209: i64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8111: i64 = 0;
        let mut y_2_8112: i64 = 0;
        x_2_8111 = x_4208;;
        y_2_8112 = y_4209;;
        if (((((x_2_8111 >= 0) && (y_2_8112 >= 0)) && (x_2_8111 < 128)) && (y_2_8112 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8111, y_2_8112))) < d_4210)) {
            self.f_ep_141(x_2_8111, y_2_8112, &col_4211, a_4212);
        }
    }

    fn f_pdsp_627(&self, rows_4213: &Arr<Sym>, pal_4214: &R<S52>, x_4215: f64, y_4216: f64, flip_4217: bool, a_4218: f64, d_4219: f64) {
        let mut j_4220: i64 = 0;
        let mut r_4221: Sym = Sym(0);
        let mut n_4222: i64 = 0;
        let mut i_4223: i64 = 0;
        let mut ch_4224: Sym = Sym(0);
        let mut x_2_8113: i64 = 0;
        let mut y_2_8114: i64 = 0;
        x_2_8113 = i64f(m::round(x_4215));;
        y_2_8114 = i64f(m::round(y_4216));;
        j_4220 = 0;
        'l1: while (j_4220 < rows_4213.len()) {
            r_4221 = rows_4213.get(j_4220);
            n_4222 = self.st.len(r_4221);
            i_4223 = 0;
            'l2: while (i_4223 < n_4222) {
                ch_4224 = self.st.char_at(r_4221, ((if flip_4217 { ((n_4222 - 1) - i_4223) } else { i_4223 }) as f64));
                if (((ch_4224 != Sym(48)) && pal_4214.dg(ch_4224).some()) && ((x_2_8113 + i_4223) < 95)) {
                    self.f_pd_626_1((x_2_8113 + i_4223), (y_2_8114 + j_4220), d_4219, &pal_4214.dg(ch_4224), a_4218);
                }
                i_4223 = i_4223 + 1;
            }
            j_4220 = j_4220 + 1;
        }
    }

    fn f_anon_986(&self, e_6086: &R<S1>) {
        let mut a_6087: f64 = f64::NAN;
        let mut x_6088: f64 = f64::NAN;
        let mut y_6089: f64 = f64::NAN;
        a_6087 = self.f_env_151(e_6086.p_.get(), 0.08, 0.9);
        x_6088 = (-8.0 + (e_6086.p_.get() * 58.0));
        y_6089 = (30.0 - (e_6086.p_.get() * 6.0));
        self.f_pdsp_627(&Arr::<Sym>::of(vec![Sym(259), Sym(260), Sym(260), Sym(259), Sym(261), Sym(262)]), &{ let t0: Arr<f64> = Arr::of(vec![240.0, 128.0, 96.0]); let t1: Arr<f64> = Arr::of(vec![255.0, 242.0, 208.0]); let t2: Arr<f64> = Arr::of(vec![160.0, 90.0, 112.0]); R::new(S52 { d: [JC::new(t0), JC::new(t1), JC::new(t2)], x: Default::default() }) }, x_6088, y_6089, false, a_6087, 0.95);
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            988 => { self.f_anon_988(a0_); },
            986 => { self.f_anon_986(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_gs_624(&self, x_4200: f64, c_4201: i64, w_4202: i64) -> f64 {
        return m::exp((-(m::sq(((x_4200 - (c_4201 as f64)) / (w_4202 as f64))))));
    }

    fn f_anon_956(&self, x_5970: f64) -> f64 {
        return ((((40.0 - (4.5 * self.f_gs_624(x_5970, 30, 17))) - (3.0 * self.f_gs_624(x_5970, 122, 14))) - (2.0 * self.f_gs_624(x_5970, 2, 8))) + (0.6 * m::sin((x_5970 * 0.21))));
    }

    fn f_anon_957(&self, x_5971: f64) -> f64 {
        return ((((44.5 - (4.0 * self.f_gs_624(x_5971, 47, 13))) - (1.5 * self.f_gs_624(x_5971, 8, 9))) - (3.0 * self.f_gs_624(x_5971, 118, 10))) + ((if (self.f_hsh_84_0(((i64f(m::floor((x_5971 / 3.0))) as f64) * 1.7)) > 0.55) { 1 } else { 0 }) as f64));
    }

    fn f_anon_958(&self, x_5972: f64) -> f64 {
        return (if (x_5972 < 62.0) { ((51.0 - (0.6 * self.f_gs_624(x_5972, 30, 12))) + (0.4 * m::sin((x_5972 * 0.3)))) } else { 60.0 });
    }

    fn f_anon_961(&self, x_5975: f64) -> f64 {
        return (if (x_5975 < 62.0) { ((56.4 - (2.6 * self.f_smooth01_150(x_5975, 14.0, 46.0))) + (0.5 * m::sin((x_5975 * 0.22)))) } else { 60.0 });
    }

    fn f_anon_964(&self, x_5978: f64) -> f64 {
        return ((((63.4 - (1.6 * self.f_gs_624(x_5978, 76, 22))) - (1.4 * self.f_gs_624(x_5978, 122, 12))) - (0.7 * self.f_gs_624(x_5978, 12, 14))) + (self.f_torn_737(((x_5978 * 0.7) + 9.0)) * 0.3));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            956 => self.f_anon_956(a0_),
            957 => self.f_anon_957(a0_),
            958 => self.f_anon_958(a0_),
            961 => self.f_anon_961(a0_),
            964 => self.f_anon_964(a0_),
            _ => undef_fn(f_),
        }
    }
}
