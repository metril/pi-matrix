// Converted from the JS world "fairground" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("fairground.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("shootingstar", 500.0, 4.0).night().ok(|q| (q.night && q.clear)),
    EvDef::new("swallows", 600.0, 14.0).ok(|q| !q.night && (((!q.night && !q.rain) && !q.snow) && (q.wind < 22.0))),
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
    wi_: Cell<f64>,
    H_: Cell<f64>,
    Ld_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    Gd_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    sno_: Cell<f64>,
    wd_: Cell<f64>,
    cv_: Cell<f64>,
    gst_: Cell<f64>,
    wv__: Cell<f64>,
    wtg_: Cell<f64>,
    wa_: Cell<f64>,
    cs_: Cell<f64>,
    ca_: Cell<f64>,
    T_: Cell<f64>,
    gsv_: JC<Arr<f64>>,
    gsw_: JC<Arr<f64>>,
    gx_: JC<Ta<f32>>,
    gy_: JC<Ta<f32>>,
    lsv_: Cell<f64>,
    lsw_: Cell<f64>,
    dsc_: JC<Arr<f64>>,
    rbh_: Cell<f64>,
    rbt_: Cell<f64>,
    wet_: Cell<bool>,
    bl_: Cell<bool>,
    blx_: Cell<[f64; 2]>,
    wv_: Cell<f64>,
    tp_: Cell<f64>,
    thl_: Cell<bool>,
    tpk_: Cell<bool>,
    tv_: Cell<f64>,
    plow_: Cell<bool>,
    car_: JC<Arr<[f64; 6]>>,
    cpal_: JC<Arr<R<S22>>>,
    gpal_: JC<Arr<R<S23>>>,
    hpal_: JC<Arr<R<S24>>>,
    wtl_: Cell<f64>,
    k_: JC<R<S12>>,
    fogv_: Cell<f64>,
    sfr_: JC<R<S25>>,
    dfa_: Cell<f64>,
    snc_: JC<Arr<f64>>,
    hic_: JC<Arr<f64>>,
    fsh_: Cell<f64>,
    lf_: Cell<f64>,
    lfi_: Cell<f64>,
    lft_: Cell<f64>,
    rbv_: Cell<f64>,
    tl_: Cell<f64>,
    fda_: Cell<f64>,
    M_: JC<R<S26>>,
    bw_: Cell<f64>,
    bc_: Cell<f64>,
    bs_: Cell<f64>,
    stm_: Cell<f64>,
    cut_: Cell<f64>,
    rwm_: Cell<f64>,
    rs_: JC<Arr<R<S27>>>,
    sp2_: JC<Arr<R<S28>>>,
    pf_: JC<Arr<R<S29>>>,
    rnf_: Cell<f64>,
    rn_: JC<Arr<R<S30>>>,
    rg_: JC<Arr<Arr<f64>>>,
    snf_: Cell<f64>,
    fk2_: JC<Arr<R<S31>>>,
    hlf_: Cell<f64>,
    hs_: JC<Arr<R<S32>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S33>>>,
    k0_: JC<R<S12>>,
    bg_: Cell<f64>,
    pw_: Cell<f64>,
    puft_: Cell<f64>,
    fxx_: Cell<f64>,
    base_: JC<Ta<u8>>,
    buf_: JC<Ta<u8>>,
    la_: Cell<f64>,
    cl_: Cell<f64>,
    st_: Cell<f64>,
    wr_: Cell<f64>,
    sn_: Cell<f64>,
    dr_: Cell<f64>,
    cx_: Cell<f64>,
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
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { W_: Ld::ld(r), wi_: Ld::ld(r), H_: Ld::ld(r), Ld_: Ld::ld(r), P_: Ld::ld(r), Gd_: Ld::ld(r), G_: Ld::ld(r), sno_: Ld::ld(r), wd_: Ld::ld(r), cv_: Ld::ld(r), gst_: Ld::ld(r), wv__: Ld::ld(r), wtg_: Ld::ld(r), wa_: Ld::ld(r), cs_: Ld::ld(r), ca_: Ld::ld(r), T_: Ld::ld(r), gsv_: Ld::ld(r), gsw_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), lsv_: Ld::ld(r), lsw_: Ld::ld(r), dsc_: Ld::ld(r), rbh_: Ld::ld(r), rbt_: Ld::ld(r), wet_: Ld::ld(r), bl_: Ld::ld(r), blx_: Ld::ld(r), wv_: Ld::ld(r), tp_: Ld::ld(r), thl_: Ld::ld(r), tpk_: Ld::ld(r), tv_: Ld::ld(r), plow_: Ld::ld(r), car_: Ld::ld(r), cpal_: Ld::ld(r), gpal_: Ld::ld(r), hpal_: Ld::ld(r), wtl_: Ld::ld(r), k_: Ld::ld(r), fogv_: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), snc_: Ld::ld(r), hic_: Ld::ld(r), fsh_: Ld::ld(r), lf_: Ld::ld(r), lfi_: Ld::ld(r), lft_: Ld::ld(r), rbv_: Ld::ld(r), tl_: Ld::ld(r), fda_: Ld::ld(r), M_: Ld::ld(r), bw_: Ld::ld(r), bc_: Ld::ld(r), bs_: Ld::ld(r), stm_: Ld::ld(r), cut_: Ld::ld(r), rwm_: Ld::ld(r), rs_: Ld::ld(r), sp2_: Ld::ld(r), pf_: Ld::ld(r), rnf_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), snf_: Ld::ld(r), fk2_: Ld::ld(r), hlf_: Ld::ld(r), hs_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), k0_: Ld::ld(r), bg_: Ld::ld(r), pw_: Ld::ld(r), puft_: Ld::ld(r), fxx_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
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
    mats_: JC<R<S37>>,
    pal_: JC<R<S38>>,
    gl_: JC<R<S35>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S55>>>,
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
    /// b
    d: [Cell<f64>; 1],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 1] = [Sym(100)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// t v g h w
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 5] = [Sym(118), Sym(120), Sym(105), Sym(106), Sym(121)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 118 => Some(0), 120 => Some(1), 105 => Some(2), 106 => Some(3), 121 => Some(4), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// 1 2 3 5 4
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 5] = [Sym(51), Sym(52), Sym(53), Sym(55), Sym(54)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 51 => Some(0), 52 => Some(1), 53 => Some(2), 55 => Some(3), 54 => Some(4), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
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
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S26 {
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 gr grl pth shl mead vir b2 b1 cgl lmg wtf cl3 cl1 cl2 ov1 ov2 bln blh bls pop2 spk rim rm2 hub hu2 hu3 cnv cnw cvf cvg dr1 dr2 dr3 pob pof rf1 rf2 rv1 rv2 fin cgk cgs fst fsb lmp gba hng eyk vil2 vil rvf riv tb tf tfd tr1 tr3 tr2 tg1 tg2 trb trl hb3 hb1 hb2 hsl hsd hrf hrd gold hdr dk1 dk2 dk3 cun plt pl2 leg lg2 cpt crt crl cwd cwh aw2 aw1 aw3 pst ps2 psf th1 th2 th3 th4 th5 pop tbd x00 x01 x02 x03 x10 x11 x12 x13 x20 x21 x22 x23 x30 x31 x32 x33 x40 x41 x42 x43 t0 v0 t1 v1 t2 v2 t3 v3 t4 v4 t5 v5 t6 v6 t7 v7 k0b k1b k2b k3b k9yb k9db k9sb k9wb k9pb k9qb k0f k1f k2f k3f k9yf k9df k9sf k9wf k9pf k9qf um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 166],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 166] = [Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 143 => Some(1), 144 => Some(2), 145 => Some(3), 146 => Some(4), 147 => Some(5), 148 => Some(6), 149 => Some(7), 150 => Some(8), 151 => Some(9), 152 => Some(10), 153 => Some(11), 154 => Some(12), 155 => Some(13), 156 => Some(14), 157 => Some(15), 158 => Some(16), 159 => Some(17), 160 => Some(18), 161 => Some(19), 162 => Some(20), 163 => Some(21), 164 => Some(22), 165 => Some(23), 166 => Some(24), 167 => Some(25), 168 => Some(26), 169 => Some(27), 170 => Some(28), 171 => Some(29), 172 => Some(30), 173 => Some(31), 174 => Some(32), 175 => Some(33), 176 => Some(34), 177 => Some(35), 178 => Some(36), 179 => Some(37), 180 => Some(38), 181 => Some(39), 182 => Some(40), 183 => Some(41), 184 => Some(42), 185 => Some(43), 186 => Some(44), 187 => Some(45), 188 => Some(46), 189 => Some(47), 190 => Some(48), 191 => Some(49), 192 => Some(50), 193 => Some(51), 194 => Some(52), 195 => Some(53), 196 => Some(54), 197 => Some(55), 198 => Some(56), 199 => Some(57), 200 => Some(58), 201 => Some(59), 202 => Some(60), 203 => Some(61), 204 => Some(62), 205 => Some(63), 206 => Some(64), 207 => Some(65), 208 => Some(66), 209 => Some(67), 210 => Some(68), 211 => Some(69), 212 => Some(70), 213 => Some(71), 214 => Some(72), 215 => Some(73), 216 => Some(74), 217 => Some(75), 218 => Some(76), 219 => Some(77), 220 => Some(78), 221 => Some(79), 222 => Some(80), 223 => Some(81), 224 => Some(82), 225 => Some(83), 226 => Some(84), 227 => Some(85), 228 => Some(86), 229 => Some(87), 230 => Some(88), 231 => Some(89), 232 => Some(90), 233 => Some(91), 234 => Some(92), 235 => Some(93), 236 => Some(94), 237 => Some(95), 238 => Some(96), 239 => Some(97), 240 => Some(98), 241 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), 260 => Some(118), 261 => Some(119), 262 => Some(120), 263 => Some(121), 264 => Some(122), 265 => Some(123), 266 => Some(124), 267 => Some(125), 268 => Some(126), 269 => Some(127), 270 => Some(128), 271 => Some(129), 272 => Some(130), 273 => Some(131), 274 => Some(132), 275 => Some(133), 276 => Some(134), 277 => Some(135), 278 => Some(136), 279 => Some(137), 280 => Some(138), 281 => Some(139), 282 => Some(140), 283 => Some(141), 284 => Some(142), 285 => Some(143), 286 => Some(144), 287 => Some(145), 288 => Some(146), 289 => Some(147), 290 => Some(148), 291 => Some(149), 292 => Some(150), 293 => Some(151), 294 => Some(152), 295 => Some(153), 296 => Some(154), 297 => Some(155), 298 => Some(156), 299 => Some(157), 300 => Some(158), 301 => Some(159), 302 => Some(160), 303 => Some(161), 304 => Some(162), 305 => Some(163), 306 => Some(164), 307 => Some(165), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S27 {
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S28 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    c_: JC<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S29 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S30 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S31 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S32 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S33 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    t_: Cell<f64>,
    c_: Cell<[f64; 3]>,
    s_: Cell<f64>,
    b_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { x_: Ld::ld(r), y_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S34 {
    ord: Ord_,
    y_: Cell<[f64; 3]>,
    d_: Cell<[f64; 3]>,
    s_: Cell<[f64; 3]>,
    w_: Cell<[f64; 3]>,
    p_: Cell<[f64; 3]>,
    q_: Cell<[f64; 3]>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { ord: Ld::ld(r), y_: Ld::ld(r), d_: Ld::ld(r), s_: Ld::ld(r), w_: Ld::ld(r), p_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S35 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S36>>; 12],
    x: Extra<R<S36>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 12] = [Sym(136), Sym(339), Sym(133), Sym(135), Sym(134), Sym(340), Sym(341), Sym(342), Sym(137), Sym(138), Sym(139), Sym(343)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 339 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 340 => Some(5), 341 => Some(6), 342 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 343 => Some(11), _ => None } }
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
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 rvf mead vil vil2 vir pop pop2 tb tbd trb trl gr grl pth riv shl tg1 tg2 hb1 hb2 hb3 hsl hsd hrf hrd hdr gold cun cnv cnw dk1 pob dr1 dr2 dr3 pof eyk dk2 dk3 cvf cvg rf1 rf2 rv1 rv2 fin spk rim rm2 plt pl2 leg lg2 hub hu2 hu3 hng gba pst ps2 psf fst fsb lmp lmg crt crl cgl cgk cgs cwh cwd aw1 aw2 aw3 cpt tf tfd tr1 tr2 tr3 wtf bln blh bls x00 x01 x02 x03 x10 x11 x12 x13 x20 x21 x22 x23 x30 x31 x32 x33 x40 x41 x42 x43 t0 v0 t1 v1 t2 v2 t3 v3 t4 v4 t5 v5 t6 v6 t7 v7 k0b k1b k2b k3b k9yb k9db k9sb k9wb k9pb k9qb k0f k1f k2f k3f k9yf k9df k9sf k9wf k9pf k9qf um1 um2 um3 pp
    d: [JC<R<S14>>; 162],
    x: Extra<R<S14>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 162] = [Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(158), Sym(159), Sym(160), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(162), Sym(161), Sym(154), Sym(153), Sym(197), Sym(151), Sym(196), Sym(195), Sym(152), Sym(242), Sym(166), Sym(199), Sym(243), Sym(207), Sym(208), Sym(147), Sym(148), Sym(149), Sym(198), Sym(150), Sym(205), Sym(206), Sym(210), Sym(211), Sym(209), Sym(212), Sym(213), Sym(214), Sym(215), Sym(217), Sym(216), Sym(221), Sym(173), Sym(174), Sym(218), Sym(180), Sym(177), Sym(178), Sym(179), Sym(181), Sym(194), Sym(219), Sym(220), Sym(175), Sym(176), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(167), Sym(168), Sym(169), Sym(222), Sym(223), Sym(224), Sym(225), Sym(170), Sym(171), Sym(172), Sym(193), Sym(192), Sym(234), Sym(235), Sym(236), Sym(189), Sym(190), Sym(191), Sym(156), Sym(227), Sym(228), Sym(155), Sym(187), Sym(188), Sym(230), Sym(229), Sym(232), Sym(231), Sym(233), Sym(226), Sym(200), Sym(201), Sym(202), Sym(204), Sym(203), Sym(157), Sym(163), Sym(164), Sym(165), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 143 => Some(1), 144 => Some(2), 145 => Some(3), 146 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 237 => Some(8), 238 => Some(9), 239 => Some(10), 240 => Some(11), 241 => Some(12), 162 => Some(13), 161 => Some(14), 154 => Some(15), 153 => Some(16), 197 => Some(17), 151 => Some(18), 196 => Some(19), 195 => Some(20), 152 => Some(21), 242 => Some(22), 166 => Some(23), 199 => Some(24), 243 => Some(25), 207 => Some(26), 208 => Some(27), 147 => Some(28), 148 => Some(29), 149 => Some(30), 198 => Some(31), 150 => Some(32), 205 => Some(33), 206 => Some(34), 210 => Some(35), 211 => Some(36), 209 => Some(37), 212 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 217 => Some(42), 216 => Some(43), 221 => Some(44), 173 => Some(45), 174 => Some(46), 218 => Some(47), 180 => Some(48), 177 => Some(49), 178 => Some(50), 179 => Some(51), 181 => Some(52), 194 => Some(53), 219 => Some(54), 220 => Some(55), 175 => Some(56), 176 => Some(57), 182 => Some(58), 183 => Some(59), 184 => Some(60), 185 => Some(61), 186 => Some(62), 167 => Some(63), 168 => Some(64), 169 => Some(65), 222 => Some(66), 223 => Some(67), 224 => Some(68), 225 => Some(69), 170 => Some(70), 171 => Some(71), 172 => Some(72), 193 => Some(73), 192 => Some(74), 234 => Some(75), 235 => Some(76), 236 => Some(77), 189 => Some(78), 190 => Some(79), 191 => Some(80), 156 => Some(81), 227 => Some(82), 228 => Some(83), 155 => Some(84), 187 => Some(85), 188 => Some(86), 230 => Some(87), 229 => Some(88), 232 => Some(89), 231 => Some(90), 233 => Some(91), 226 => Some(92), 200 => Some(93), 201 => Some(94), 202 => Some(95), 204 => Some(96), 203 => Some(97), 157 => Some(98), 163 => Some(99), 164 => Some(100), 165 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), 260 => Some(118), 261 => Some(119), 262 => Some(120), 263 => Some(121), 264 => Some(122), 265 => Some(123), 266 => Some(124), 267 => Some(125), 268 => Some(126), 269 => Some(127), 270 => Some(128), 271 => Some(129), 272 => Some(130), 273 => Some(131), 274 => Some(132), 275 => Some(133), 276 => Some(134), 277 => Some(135), 278 => Some(136), 279 => Some(137), 280 => Some(138), 281 => Some(139), 282 => Some(140), 283 => Some(141), 284 => Some(142), 285 => Some(143), 286 => Some(144), 287 => Some(145), 288 => Some(146), 289 => Some(147), 290 => Some(148), 291 => Some(149), 292 => Some(150), 293 => Some(151), 294 => Some(152), 295 => Some(153), 296 => Some(154), 297 => Some(155), 298 => Some(156), 299 => Some(157), 300 => Some(158), 301 => Some(159), 302 => Some(160), 303 => Some(161), _ => None } }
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
static K_S38: [Sym; 12] = [Sym(136), Sym(339), Sym(133), Sym(135), Sym(134), Sym(340), Sym(341), Sym(342), Sym(137), Sym(138), Sym(139), Sym(343)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 339 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 340 => Some(5), 341 => Some(6), 342 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 343 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> R<S39> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S39>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl3 cl2 ov1 ov2 th1 th2 th3 th4 th5 b1 b2 rvf riv wtf mead vil vil2 vir pop pop2 tb tbd trb trl gr grl pth shl tg1 tg2 hb1 hb2 hb3 hsl hsd hrf hrd hdr gold cun cnv cnw dk1 pob dr1 dr2 dr3 pof eyk dk2 dk3 cvf cvg rf1 rf2 rv1 rv2 fin spk rim rm2 plt pl2 leg lg2 hub hu2 hu3 hng gba pst ps2 psf fst fsb lmp lmg crt crl cgl cgk cgs cwh cwd aw1 aw2 aw3 cpt tf tfd tr1 tr2 tr3 bln blh bls x00 x01 x02 x03 x10 x11 x12 x13 x20 x21 x22 x23 x30 x31 x32 x33 x40 x41 x42 x43 t0 v0 t1 v1 t2 v2 t3 v3 t4 v4 t5 v5 t6 v6 t7 v7 k0b k1b k2b k3b k9yb k9db k9sb k9wb k9pb k9qb k0f k1f k2f k3f k9yf k9df k9sf k9wf k9pf k9qf
    d: [JC<Arr<Arr<f64>>>; 158],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 158] = [Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(159), Sym(158), Sym(160), Sym(161), Sym(162), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(154), Sym(153), Sym(197), Sym(198), Sym(157), Sym(151), Sym(196), Sym(195), Sym(152), Sym(242), Sym(166), Sym(199), Sym(243), Sym(207), Sym(208), Sym(147), Sym(148), Sym(149), Sym(150), Sym(205), Sym(206), Sym(210), Sym(211), Sym(209), Sym(212), Sym(213), Sym(214), Sym(215), Sym(217), Sym(216), Sym(221), Sym(173), Sym(174), Sym(218), Sym(180), Sym(177), Sym(178), Sym(179), Sym(181), Sym(194), Sym(219), Sym(220), Sym(175), Sym(176), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(167), Sym(168), Sym(169), Sym(222), Sym(223), Sym(224), Sym(225), Sym(170), Sym(171), Sym(172), Sym(193), Sym(192), Sym(234), Sym(235), Sym(236), Sym(189), Sym(190), Sym(191), Sym(156), Sym(227), Sym(228), Sym(155), Sym(187), Sym(188), Sym(230), Sym(229), Sym(232), Sym(231), Sym(233), Sym(226), Sym(200), Sym(201), Sym(202), Sym(204), Sym(203), Sym(163), Sym(164), Sym(165), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 143 => Some(1), 144 => Some(2), 145 => Some(3), 146 => Some(4), 159 => Some(5), 158 => Some(6), 160 => Some(7), 161 => Some(8), 162 => Some(9), 237 => Some(10), 238 => Some(11), 239 => Some(12), 240 => Some(13), 241 => Some(14), 154 => Some(15), 153 => Some(16), 197 => Some(17), 198 => Some(18), 157 => Some(19), 151 => Some(20), 196 => Some(21), 195 => Some(22), 152 => Some(23), 242 => Some(24), 166 => Some(25), 199 => Some(26), 243 => Some(27), 207 => Some(28), 208 => Some(29), 147 => Some(30), 148 => Some(31), 149 => Some(32), 150 => Some(33), 205 => Some(34), 206 => Some(35), 210 => Some(36), 211 => Some(37), 209 => Some(38), 212 => Some(39), 213 => Some(40), 214 => Some(41), 215 => Some(42), 217 => Some(43), 216 => Some(44), 221 => Some(45), 173 => Some(46), 174 => Some(47), 218 => Some(48), 180 => Some(49), 177 => Some(50), 178 => Some(51), 179 => Some(52), 181 => Some(53), 194 => Some(54), 219 => Some(55), 220 => Some(56), 175 => Some(57), 176 => Some(58), 182 => Some(59), 183 => Some(60), 184 => Some(61), 185 => Some(62), 186 => Some(63), 167 => Some(64), 168 => Some(65), 169 => Some(66), 222 => Some(67), 223 => Some(68), 224 => Some(69), 225 => Some(70), 170 => Some(71), 171 => Some(72), 172 => Some(73), 193 => Some(74), 192 => Some(75), 234 => Some(76), 235 => Some(77), 236 => Some(78), 189 => Some(79), 190 => Some(80), 191 => Some(81), 156 => Some(82), 227 => Some(83), 228 => Some(84), 155 => Some(85), 187 => Some(86), 188 => Some(87), 230 => Some(88), 229 => Some(89), 232 => Some(90), 231 => Some(91), 233 => Some(92), 226 => Some(93), 200 => Some(94), 201 => Some(95), 202 => Some(96), 204 => Some(97), 203 => Some(98), 163 => Some(99), 164 => Some(100), 165 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), 260 => Some(118), 261 => Some(119), 262 => Some(120), 263 => Some(121), 264 => Some(122), 265 => Some(123), 266 => Some(124), 267 => Some(125), 268 => Some(126), 269 => Some(127), 270 => Some(128), 271 => Some(129), 272 => Some(130), 273 => Some(131), 274 => Some(132), 275 => Some(133), 276 => Some(134), 277 => Some(135), 278 => Some(136), 279 => Some(137), 280 => Some(138), 281 => Some(139), 282 => Some(140), 283 => Some(141), 284 => Some(142), 285 => Some(143), 286 => Some(144), 287 => Some(145), 288 => Some(146), 289 => Some(147), 290 => Some(148), 291 => Some(149), 292 => Some(150), 293 => Some(151), 294 => Some(152), 295 => Some(153), 296 => Some(154), 297 => Some(155), 298 => Some(156), 299 => Some(157), _ => None } }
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
    /// k g
    d: [Cell<f64>; 2],
    x: Extra<f64>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 2] = [Sym(109), Sym(105)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 109 => Some(0), 105 => Some(1), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> f64 { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 rvf mead vil vil2 vir pop pop2 tb tbd trb trl gr grl pth riv shl tg1 tg2 hb1 hb2 hb3 hsl hsd hrf hrd hdr gold cun cnv cnw dk1 pob dr1 dr2 dr3 pof eyk dk2 dk3 cvf cvg rf1 rf2 rv1 rv2 fin spk rim rm2 plt pl2 leg lg2 hub hu2 hu3 hng gba pst ps2 psf fst fsb lmp lmg crt crl cgl cgk cgs cwh cwd aw1 aw2 aw3 cpt tf tfd tr1 tr2 tr3 wtf bln blh bls x00 x01 x02 x03 x10 x11 x12 x13 x20 x21 x22 x23 x30 x31 x32 x33 x40 x41 x42 x43 t0 v0 t1 v1 t2 v2 t3 v3 t4 v4 t5 v5 t6 v6 t7 v7 k0b k1b k2b k3b k9yb k9db k9sb k9wb k9pb k9qb k0f k1f k2f k3f k9yf k9df k9sf k9wf k9pf k9qf
    d: [JC<R<S54>>; 158],
    x: Extra<R<S54>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 158] = [Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(158), Sym(159), Sym(160), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(162), Sym(161), Sym(154), Sym(153), Sym(197), Sym(151), Sym(196), Sym(195), Sym(152), Sym(242), Sym(166), Sym(199), Sym(243), Sym(207), Sym(208), Sym(147), Sym(148), Sym(149), Sym(198), Sym(150), Sym(205), Sym(206), Sym(210), Sym(211), Sym(209), Sym(212), Sym(213), Sym(214), Sym(215), Sym(217), Sym(216), Sym(221), Sym(173), Sym(174), Sym(218), Sym(180), Sym(177), Sym(178), Sym(179), Sym(181), Sym(194), Sym(219), Sym(220), Sym(175), Sym(176), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(167), Sym(168), Sym(169), Sym(222), Sym(223), Sym(224), Sym(225), Sym(170), Sym(171), Sym(172), Sym(193), Sym(192), Sym(234), Sym(235), Sym(236), Sym(189), Sym(190), Sym(191), Sym(156), Sym(227), Sym(228), Sym(155), Sym(187), Sym(188), Sym(230), Sym(229), Sym(232), Sym(231), Sym(233), Sym(226), Sym(200), Sym(201), Sym(202), Sym(204), Sym(203), Sym(157), Sym(163), Sym(164), Sym(165), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 142 => Some(0), 143 => Some(1), 144 => Some(2), 145 => Some(3), 146 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 237 => Some(8), 238 => Some(9), 239 => Some(10), 240 => Some(11), 241 => Some(12), 162 => Some(13), 161 => Some(14), 154 => Some(15), 153 => Some(16), 197 => Some(17), 151 => Some(18), 196 => Some(19), 195 => Some(20), 152 => Some(21), 242 => Some(22), 166 => Some(23), 199 => Some(24), 243 => Some(25), 207 => Some(26), 208 => Some(27), 147 => Some(28), 148 => Some(29), 149 => Some(30), 198 => Some(31), 150 => Some(32), 205 => Some(33), 206 => Some(34), 210 => Some(35), 211 => Some(36), 209 => Some(37), 212 => Some(38), 213 => Some(39), 214 => Some(40), 215 => Some(41), 217 => Some(42), 216 => Some(43), 221 => Some(44), 173 => Some(45), 174 => Some(46), 218 => Some(47), 180 => Some(48), 177 => Some(49), 178 => Some(50), 179 => Some(51), 181 => Some(52), 194 => Some(53), 219 => Some(54), 220 => Some(55), 175 => Some(56), 176 => Some(57), 182 => Some(58), 183 => Some(59), 184 => Some(60), 185 => Some(61), 186 => Some(62), 167 => Some(63), 168 => Some(64), 169 => Some(65), 222 => Some(66), 223 => Some(67), 224 => Some(68), 225 => Some(69), 170 => Some(70), 171 => Some(71), 172 => Some(72), 193 => Some(73), 192 => Some(74), 234 => Some(75), 235 => Some(76), 236 => Some(77), 189 => Some(78), 190 => Some(79), 191 => Some(80), 156 => Some(81), 227 => Some(82), 228 => Some(83), 155 => Some(84), 187 => Some(85), 188 => Some(86), 230 => Some(87), 229 => Some(88), 232 => Some(89), 231 => Some(90), 233 => Some(91), 226 => Some(92), 200 => Some(93), 201 => Some(94), 202 => Some(95), 204 => Some(96), 203 => Some(97), 157 => Some(98), 163 => Some(99), 164 => Some(100), 165 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 247 => Some(105), 248 => Some(106), 249 => Some(107), 250 => Some(108), 251 => Some(109), 252 => Some(110), 253 => Some(111), 254 => Some(112), 255 => Some(113), 256 => Some(114), 257 => Some(115), 258 => Some(116), 259 => Some(117), 260 => Some(118), 261 => Some(119), 262 => Some(120), 263 => Some(121), 264 => Some(122), 265 => Some(123), 266 => Some(124), 267 => Some(125), 268 => Some(126), 269 => Some(127), 270 => Some(128), 271 => Some(129), 272 => Some(130), 273 => Some(131), 274 => Some(132), 275 => Some(133), 276 => Some(134), 277 => Some(135), 278 => Some(136), 279 => Some(137), 280 => Some(138), 281 => Some(139), 282 => Some(140), 283 => Some(141), 284 => Some(142), 285 => Some(143), 286 => Some(144), 287 => Some(145), 288 => Some(146), 289 => Some(147), 290 => Some(148), 291 => Some(149), 292 => Some(150), 293 => Some(151), 294 => Some(152), 295 => Some(153), 296 => Some(154), 297 => Some(155), 298 => Some(156), 299 => Some(157), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> R<S54> { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S54>) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// mead vil vil2 vir pop pop2 tb tbd trb trl gr grl pth shl tg1 tg2 hb1 hb2 hb3 hsl hsd hrf hrd hdr gold cun cnv cnw dk1 pob dr1 dr2 dr3 pof eyk dk2 dk3 cvf cvg rf1 rf2 rv1 rv2 fin spk rim rm2 plt pl2 leg lg2 hub hu2 hu3 hng gba pst ps2 psf fst fsb lmp lmg crt crl cgl cgk cgs cwh cwd aw1 aw2 aw3 cpt tf tfd tr1 tr2 tr3 bln blh bls x00 x01 x02 x03 x10 x11 x12 x13 x20 x21 x22 x23 x30 x31 x32 x33 x40 x41 x42 x43 t0 v0 t1 v1 t2 v2 t3 v3 t4 v4 t5 v5 t6 v6 t7 v7 k0b k1b k2b k3b k9yb k9db k9sb k9wb k9pb k9qb k0f k1f k2f k3f k9yf k9df k9sf k9wf k9pf k9qf
    d: [JC<Arr<f64>>; 138],
    x: Extra<Arr<f64>>,
    nul_: Cell<Sym>,
    sk0_: Cell<Sym>,
    sk1_: Cell<Sym>,
    sk2_: Cell<Sym>,
    sk3_: Cell<Sym>,
    cl3_: Cell<Sym>,
    cl1_: Cell<Sym>,
    cl2_: Cell<Sym>,
    th1_: Cell<Sym>,
    th2_: Cell<Sym>,
    th3_: Cell<Sym>,
    th4_: Cell<Sym>,
    th5_: Cell<Sym>,
    ov2_: Cell<Sym>,
    ov1_: Cell<Sym>,
    b1_: Cell<Sym>,
    b2_: Cell<Sym>,
    rvf_: Cell<Sym>,
    riv_: Cell<Sym>,
    wtf_: Cell<Sym>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), nul_: Ld::ld(r), sk0_: Ld::ld(r), sk1_: Ld::ld(r), sk2_: Ld::ld(r), sk3_: Ld::ld(r), cl3_: Ld::ld(r), cl1_: Ld::ld(r), cl2_: Ld::ld(r), th1_: Ld::ld(r), th2_: Ld::ld(r), th3_: Ld::ld(r), th4_: Ld::ld(r), th5_: Ld::ld(r), ov2_: Ld::ld(r), ov1_: Ld::ld(r), b1_: Ld::ld(r), b2_: Ld::ld(r), rvf_: Ld::ld(r), riv_: Ld::ld(r), wtf_: Ld::ld(r) } } }
static K_S46: [Sym; 138] = [Sym(151), Sym(196), Sym(195), Sym(152), Sym(242), Sym(166), Sym(199), Sym(243), Sym(207), Sym(208), Sym(147), Sym(148), Sym(149), Sym(150), Sym(205), Sym(206), Sym(210), Sym(211), Sym(209), Sym(212), Sym(213), Sym(214), Sym(215), Sym(217), Sym(216), Sym(221), Sym(173), Sym(174), Sym(218), Sym(180), Sym(177), Sym(178), Sym(179), Sym(181), Sym(194), Sym(219), Sym(220), Sym(175), Sym(176), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(167), Sym(168), Sym(169), Sym(222), Sym(223), Sym(224), Sym(225), Sym(170), Sym(171), Sym(172), Sym(193), Sym(192), Sym(234), Sym(235), Sym(236), Sym(189), Sym(190), Sym(191), Sym(156), Sym(227), Sym(228), Sym(155), Sym(187), Sym(188), Sym(230), Sym(229), Sym(232), Sym(231), Sym(233), Sym(226), Sym(200), Sym(201), Sym(202), Sym(204), Sym(203), Sym(163), Sym(164), Sym(165), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 151 => Some(0), 196 => Some(1), 195 => Some(2), 152 => Some(3), 242 => Some(4), 166 => Some(5), 199 => Some(6), 243 => Some(7), 207 => Some(8), 208 => Some(9), 147 => Some(10), 148 => Some(11), 149 => Some(12), 150 => Some(13), 205 => Some(14), 206 => Some(15), 210 => Some(16), 211 => Some(17), 209 => Some(18), 212 => Some(19), 213 => Some(20), 214 => Some(21), 215 => Some(22), 217 => Some(23), 216 => Some(24), 221 => Some(25), 173 => Some(26), 174 => Some(27), 218 => Some(28), 180 => Some(29), 177 => Some(30), 178 => Some(31), 179 => Some(32), 181 => Some(33), 194 => Some(34), 219 => Some(35), 220 => Some(36), 175 => Some(37), 176 => Some(38), 182 => Some(39), 183 => Some(40), 184 => Some(41), 185 => Some(42), 186 => Some(43), 167 => Some(44), 168 => Some(45), 169 => Some(46), 222 => Some(47), 223 => Some(48), 224 => Some(49), 225 => Some(50), 170 => Some(51), 171 => Some(52), 172 => Some(53), 193 => Some(54), 192 => Some(55), 234 => Some(56), 235 => Some(57), 236 => Some(58), 189 => Some(59), 190 => Some(60), 191 => Some(61), 156 => Some(62), 227 => Some(63), 228 => Some(64), 155 => Some(65), 187 => Some(66), 188 => Some(67), 230 => Some(68), 229 => Some(69), 232 => Some(70), 231 => Some(71), 233 => Some(72), 226 => Some(73), 200 => Some(74), 201 => Some(75), 202 => Some(76), 204 => Some(77), 203 => Some(78), 163 => Some(79), 164 => Some(80), 165 => Some(81), 244 => Some(82), 245 => Some(83), 246 => Some(84), 247 => Some(85), 248 => Some(86), 249 => Some(87), 250 => Some(88), 251 => Some(89), 252 => Some(90), 253 => Some(91), 254 => Some(92), 255 => Some(93), 256 => Some(94), 257 => Some(95), 258 => Some(96), 259 => Some(97), 260 => Some(98), 261 => Some(99), 262 => Some(100), 263 => Some(101), 264 => Some(102), 265 => Some(103), 266 => Some(104), 267 => Some(105), 268 => Some(106), 269 => Some(107), 270 => Some(108), 271 => Some(109), 272 => Some(110), 273 => Some(111), 274 => Some(112), 275 => Some(113), 276 => Some(114), 277 => Some(115), 278 => Some(116), 279 => Some(117), 280 => Some(118), 281 => Some(119), 282 => Some(120), 283 => Some(121), 284 => Some(122), 285 => Some(123), 286 => Some(124), 287 => Some(125), 288 => Some(126), 289 => Some(127), 290 => Some(128), 291 => Some(129), 292 => Some(130), 293 => Some(131), 294 => Some(132), 295 => Some(133), 296 => Some(134), 297 => Some(135), 298 => Some(136), 299 => Some(137), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S48>>>; 12],
    x: Extra<Arr<R<S48>>>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 12] = [Sym(136), Sym(341), Sym(340), Sym(339), Sym(342), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(343), Sym(134)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 341 => Some(1), 340 => Some(2), 339 => Some(3), 342 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 343 => Some(10), 134 => Some(11), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> Arr<R<S48>> { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S48>>) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    /// s g b k m r c1 c2 c3 c4 c5
    d: [JC<Arr<f64>>; 11],
    x: Extra<Arr<f64>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), o_: Ld::ld(r) } } }
static K_S48: [Sym; 11] = [Sym(117), Sym(105), Sym(100), Sym(109), Sym(111), Sym(116), Sym(416), Sym(417), Sym(418), Sym(419), Sym(420)];
#[inline] fn K_S48_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 109 => Some(3), 111 => Some(4), 116 => Some(5), 416 => Some(6), 417 => Some(7), 418 => Some(8), 419 => Some(9), 420 => Some(10), _ => None } }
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
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S52: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S52_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S52 {
    fn dg(&self, k: Sym) -> f64 { match K_S52_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S52_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S53 {
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 {  } } }
pub struct S54 {
    _0_: Cell<f64>,
    _1_: Cell<[f64; 3]>,
    _2_: Cell<Sym>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S55 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
    noNight_: Cell<bool>,
}
impl Ld for S55 { fn ld(r: &mut Rd) -> Self { let _ = &r; S55 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r), noNight_: Ld::ld(r) } } }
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
    g_SC_5740: R<S47>,
    g_RUNW_5742: Arr<f64>,
    g_RUNC_5743: Arr<f64>,
    g_RUNT_5744: Arr<f64>,
    g_BUW_5746: Arr<[f64; 3]>,
    g_BUC_5747: Arr<[f64; 3]>,
    g_BUS_5748: Arr<[f64; 3]>,
    g_WET_5749: R<S52>,
    g_BC_5751: Arr<Arr<f64>>,
    g_PAP_5752: R<S45>,
    g_CART_5754: R<S34>,
    g_BEAST_5756: Arr<Arr<Sym>>,
    g_pal_5759: R<S38>,
    g_HUE_5762: R<S46>,
    g_TRK_5775: Arr<[f64; 6]>,
    g_LOCO_5783: Arr<Sym>,
    g_WAGON_5784: Arr<Sym>,
    g_PLOWR_5785: Arr<Sym>,
    g_TOPY_5787: Ta<f32>,
    g_DRY_5788: JC<Ta<u8>>,
    g_RFW_5789: Arr<f64>,
    g_ASN_5791: JC<Ta<f32>>,
    g_OVC_5798: NMap<Arr<[f64; 6]>>,
    g_OV0_5799: [f64; 6],
    g_OVP_5800: Arr<Ta<f64>>,
    g_CLOUDS_5801: Arr<R<S40>>,
    g_RING_5807: JC<Arr<f64>>,
    g_GOND_5808: Arr<Sym>,
    g_FST_5811: Arr<[f64; 6]>,
    g_LAMPR_5813: Arr<Sym>,
    g_EDGE__5818: JC<Arr<[f64; 2]>>,
    g_LGE_5819: Arr<[f64; 2]>,
    g_SKYM_5822: JC<Ta<u8>>,
    g_CAP_5823: JC<Ta<u8>>,
    g_LITC_5824: JC<Ta<f32>>,
    g_PER_5825: JC<Ta<u8>>,
    g_GND_5826: JC<Ta<u8>>,
    g_LMX_5827: JC<Arr<Ta<f32>>>,
    g_FGA_5828: Ta<f32>,
    g_FGS_5829: Ta<f32>,
    g_WHT_5830: [f64; 3],
    g_GOLD_5831: [f64; 3],
    g_ICE_5832: Arr<f64>,
    g_TW1_5833: [f64; 3],
    g_STC_5834: [f64; 3],
    g_NSL_5835: [f64; 3],
    g_TWN_5848: Arr<[f64; 2]>,
    g_SHC_5865: Arr<f64>,
    g_SHT_5867: Ta<f32>,
    g_RBC_5868: Arr<[f64; 3]>,
    g_RRW_5869: Ta<f32>,
    g_RSM_5870: Ta<f32>,
    g_SKZ_5871: JC<Ta<f32>>,
    g_SKA_5872: JC<Ta<f32>>,
    g_SKR_5873: JC<Ta<u8>>,
    g_SKK_5874: Cell<i64>,
    g_PUD_5875: Arr<[f64; 3]>,
    g_BLB_5876: Arr<f64>,
    g_HAF_5877: Arr<f64>,
    g_FLA_5883: Arr<[f64; 4]>,
    g_SKYMASK_5884: Ta<u8>,
    g_HAW_5891: JC<Ta<f32>>,
    g_FWK_5899: Arr<[f64; 5]>,
    g_FWC_5900: Arr<Arr<Arr<f64>>>,
    g_SPT_5913: Arr<[f64; 4]>,
    g_ICX_5917: Arr<[f64; 2]>,
    g_GRN_5920: Arr<[f64; 2]>,
    g_GIC_5921: Arr<[f64; 3]>,
    g_def_6080: R<S19>,
    g_names_6081: Arr<Sym>,
    g_M_6083: R<S26>,
    g_D_6084: Ta<f32>,
    g_DN_6085: Ta<f32>,
    g_LUT_6089: Ta<f32>,
    g_RIM_6090: Ta<f32>,
    g_SNO_6091: Ta<f32>,
    g_EM_6092: Ta<u8>,
    g_NS_6093: Ta<u8>,
    g_NC_6094: Ta<u8>,
    g_GM_6096: Ta<u8>,
    g_gkey_6097: Cell<f64>,
    g_PK9_6098: Ta<f64>,
    g_PQ9_6099: Ta<f64>,
    g_pkS_6100: JC<R<S8>>,
    g_pkH_6101: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "fairground";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_SC_5740: Ld::ld(r), g_RUNW_5742: Ld::ld(r), g_RUNC_5743: Ld::ld(r), g_RUNT_5744: Ld::ld(r), g_BUW_5746: Ld::ld(r), g_BUC_5747: Ld::ld(r), g_BUS_5748: Ld::ld(r), g_WET_5749: Ld::ld(r), g_BC_5751: Ld::ld(r), g_PAP_5752: Ld::ld(r), g_CART_5754: Ld::ld(r), g_BEAST_5756: Ld::ld(r), g_pal_5759: Ld::ld(r), g_HUE_5762: Ld::ld(r), g_TRK_5775: Ld::ld(r), g_LOCO_5783: Ld::ld(r), g_WAGON_5784: Ld::ld(r), g_PLOWR_5785: Ld::ld(r), g_TOPY_5787: Ld::ld(r), g_DRY_5788: Ld::ld(r), g_RFW_5789: Ld::ld(r), g_ASN_5791: Ld::ld(r), g_OVC_5798: Ld::ld(r), g_OV0_5799: Ld::ld(r), g_OVP_5800: Ld::ld(r), g_CLOUDS_5801: Ld::ld(r), g_RING_5807: Ld::ld(r), g_GOND_5808: Ld::ld(r), g_FST_5811: Ld::ld(r), g_LAMPR_5813: Ld::ld(r), g_EDGE__5818: Ld::ld(r), g_LGE_5819: Ld::ld(r), g_SKYM_5822: Ld::ld(r), g_CAP_5823: Ld::ld(r), g_LITC_5824: Ld::ld(r), g_PER_5825: Ld::ld(r), g_GND_5826: Ld::ld(r), g_LMX_5827: Ld::ld(r), g_FGA_5828: Ld::ld(r), g_FGS_5829: Ld::ld(r), g_WHT_5830: Ld::ld(r), g_GOLD_5831: Ld::ld(r), g_ICE_5832: Ld::ld(r), g_TW1_5833: Ld::ld(r), g_STC_5834: Ld::ld(r), g_NSL_5835: Ld::ld(r), g_TWN_5848: Ld::ld(r), g_SHC_5865: Ld::ld(r), g_SHT_5867: Ld::ld(r), g_RBC_5868: Ld::ld(r), g_RRW_5869: Ld::ld(r), g_RSM_5870: Ld::ld(r), g_SKZ_5871: Ld::ld(r), g_SKA_5872: Ld::ld(r), g_SKR_5873: Ld::ld(r), g_SKK_5874: Ld::ld(r), g_PUD_5875: Ld::ld(r), g_BLB_5876: Ld::ld(r), g_HAF_5877: Ld::ld(r), g_FLA_5883: Ld::ld(r), g_SKYMASK_5884: Ld::ld(r), g_HAW_5891: Ld::ld(r), g_FWK_5899: Ld::ld(r), g_FWC_5900: Ld::ld(r), g_SPT_5913: Ld::ld(r), g_ICX_5917: Ld::ld(r), g_GRN_5920: Ld::ld(r), g_GIC_5921: Ld::ld(r), g_def_6080: Ld::ld(r), g_names_6081: Ld::ld(r), g_M_6083: Ld::ld(r), g_D_6084: Ld::ld(r), g_DN_6085: Ld::ld(r), g_LUT_6089: Ld::ld(r), g_RIM_6090: Ld::ld(r), g_SNO_6091: Ld::ld(r), g_EM_6092: Ld::ld(r), g_NS_6093: Ld::ld(r), g_NC_6094: Ld::ld(r), g_GM_6096: Ld::ld(r), g_gkey_6097: Ld::ld(r), g_PK9_6098: Ld::ld(r), g_PQ9_6099: Ld::ld(r), g_pkS_6100: Ld::ld(r), g_pkH_6101: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1079(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8171: i64 = 0;
        let mut k_3_8172: i64 = 0;
        let mut k_4_8173: i64 = 0;
        let mut i_2_8174: i64 = 0;
        let mut i_3_8175: i64 = 0;
        let mut i_4_8176: i64 = 0;
        let mut p_2_8181: i64 = 0;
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
        i_2_8174 = 0;;
        'l2: while (i_2_8174 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8174 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8174 = i_2_8174 + 1;
        }
        i_3_8175 = 0;;
        'l3: while (i_3_8175 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8175 = i_3_8175 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8176 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8176 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8176 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8176; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8176, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8176, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8171 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8176; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8171) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8172 = (H_3761.geti(i_4_8176) - p_3765);;
                    k_4_8173 = (if (k_3_8172 < (-1)) { 0 } else { (if (k_3_8172 < 0) { 1 } else { (if (k_3_8172 == 0) { 2 } else { (if (k_3_8172 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8181 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8176; let t6 = self.f_sym_594((4096 + (((p_2_8181 * 5) + k_4_8173) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7025: Arr<f64> = <Arr<f64>>::u();
        c_2_7025 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7025.get(0));
        g_341 = self.f_lin_9(c_2_7025.get(1));
        b_342 = self.f_lin_9(c_2_7025.get(2));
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
        let mut l_2_7026: f64 = f64::NAN;
        let mut m_2_7027: f64 = f64::NAN;
        let mut s_2_7028: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7026 = ((l_347 * l_347) * l_347);;
        m_2_7027 = ((m_348 * m_348) * m_348);;
        s_2_7028 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7026) - (3.3077115913 * m_2_7027)) + (0.2309699292 * s_2_7028))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7026) + (2.6097574011 * m_2_7027)) - (0.3413193965 * s_2_7028))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7026) - (0.7034186147 * m_2_7027)) + (1.707614701 * s_2_7028))) as f64)]);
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

    fn f_TOPS_940(&self) {
        let l_g_TOPY_5787 = self.g_TOPY_5787.sl();
        let mut x_6062: i64 = 0;
        let mut y_6063: i64 = 0;
        let mut i_6064: i64 = 0;
        let mut p_6065: [f64; 6] = <[f64; 6]>::u();
        let mut x_2_9192: i64 = 0;
        let mut x_3_9193: i64 = 0;
        let mut x_4_9194: i64 = 0;
        let mut y_3_9196: i64 = 0;
        let mut i_3_9198: i64 = 0;
        x_6062 = 0;;
        'l1: while (x_6062 < 128) {
            y_6063 = (55 + 1);;
            i_6064 = (self.g_RFW_5789.len() - 1);;
            'l2: while (i_6064 >= 0) {
                if (((x_6062 - 29).abs() as f64) <= self.g_RFW_5789.get(i_6064)) {
                    y_6063 = (20 + i_6064);;
                }
                i_6064 = i_6064 - 1;
            }
            if ((x_6062 - 29).abs() == 17) {
                y_6063 = 35;;
            }
            if (x_6062 < 10) {
                y_6063 = y_6063.min((21 + (x_6062 - 4).abs()));;
            }
            if ((x_6062 > 47) && (x_6062 < 60)) {
                y_6063 = 43;;
            }
            if ((x_6062 > 60) && (x_6062 < 65)) {
                y_6063 = 35;;
            }
            l_g_TOPY_5787.seti(x_6062, y_6063);;
            x_6062 = x_6062 + 1;
        }
        i_3_9198 = 0;;
        'l3: while (i_3_9198 < self.g_TRK_5775.len()) {
            p_6065 = self.g_TRK_5775.get(i_3_9198);;
            x_2_9192 = i64f(m::round(p_6065[0]));;
            if (((x_2_9192 > 101) && (x_2_9192 < 128)) && tr(p_6065[5])) {
                l_g_TOPY_5787.set(x_2_9192, m::min(l_g_TOPY_5787.get(x_2_9192), (i64f(m::round(p_6065[1])) as f64)));;
            }
            i_3_9198 = i_3_9198 + 1;
        }
        self.g_DRY_5788.set(Ta::<u8>::new(((128 * 64) as f64)));;
        y_3_9196 = 0;;
        'l4: while (y_3_9196 < 56) {
            x_3_9193 = 0;;
            'l5: while (x_3_9193 < 128) {
                if (((((y_3_9196 as f64) > (l_g_TOPY_5787.get(x_3_9193) + 1.0)) && (x_3_9193 > 13)) && (x_3_9193 < 45)) && (y_3_9196 < 55)) {
                    self.g_DRY_5788.r().seti(((y_3_9196 * 128) + x_3_9193), 1);;
                }
                if (((x_3_9193 > 48) && (x_3_9193 < 59)) && (y_3_9196 > 45)) {
                    self.g_DRY_5788.r().seti(((y_3_9196 * 128) + x_3_9193), 2);;
                }
                if ((x_3_9193 < 9) && ((y_3_9196 as f64) > (l_g_TOPY_5787.get(x_3_9193) + 1.0))) {
                    self.g_DRY_5788.r().seti(((y_3_9196 * 128) + x_3_9193), 1);;
                }
                x_3_9193 = x_3_9193 + 1;
            }
            y_3_9196 = y_3_9196 + 1;
        }
        self.g_ASN_5791.set(Ta::<f32>::new(35.0));;
        x_4_9194 = (-17);;
        'l6: while (x_4_9194 <= 17) {
            { let t0 = self.g_ASN_5791.get(); let t1 = (x_4_9194 + 17); let t2 = m::asin(self.f_clamp_2_0(((x_4_9194 as f64) / 17.0), (-1), 1)); t0.set(t1, t2); };
            x_4_9194 = x_4_9194 + 1;
        }
    }

    fn f_zs_616_0(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8355: i64 = 0;
        let mut y_2_8356: i64 = 0;
        x_2_8355 = x_4141;;
        y_2_8356 = y_4142;;
        if ((((x_2_8355 < 0) || (y_2_8356 < 0)) || (x_2_8355 >= 128)) || (y_2_8356 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8356 * 136) + x_2_8355) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = x_4145;;
        y_2_8358 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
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
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = i64f(m::round(x_4145));;
        y_2_8358 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = i64f(m::round(x_4145));;
        y_2_8358 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = x_4145;;
        y_2_8358 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_sh_923_0(&self, x_5949: i64) -> f64 {
        return (if (x_5949 < 34) { 70.0 } else { ((58.0 + (9.0 * m::pow(self.f_clamp_2_0((((64 - x_5949) as f64) / 30.0), 0, 1), 1.6))) - (0.5 * m::sin(((x_5949 as f64) * 0.09)))) });
    }

    fn f_zr_617_4(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = i64f(m::round(x_4145));;
        y_2_8358 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621_0(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8369: i64 = 0;
        th_2_8369 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = (((th_2_8369 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8369 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_3(x_4183, y_4184, th_2_8369, th_2_8369, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_TRACKS_936(&self, M_6034: &R<S26>) {
        let mut i_6035: i64 = 0;
        let mut p_6036: [f64; 6] = <[f64; 6]>::u();
        let mut q_6037: i64 = 0;
        let mut x_6038: i64 = 0;
        let mut y_6039: i64 = 0;
        let mut f_6040: i64 = 0;
        let mut last_6041: i64 = 0;
        let mut PST_6042: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9169: i64 = 0;
        let mut x_3_9170: i64 = 0;
        let mut x_4_9171: i64 = 0;
        let mut y_3_9173: i64 = 0;
        let mut y_4_9174: i64 = 0;
        let mut i_2_9175: i64 = 0;
        let mut i_3_9176: i64 = 0;
        let mut p_3_9178: [f64; 6] = <[f64; 6]>::u();
        x_6038 = 66;;
        'l1: while (x_6038 < 118) {
            y_6039 = i64f(m::round(((50.3 - (((x_6038 - 62) as f64) * 0.632)) + 1.0)));;
            self.f_zr_617_3(x_6038, y_6039, 1, (52 - y_6039), M_6034.d[57].get());
            x_6038 = (x_6038 + 6);;
        }
        x_2_9169 = 118;;
        'l2: while (x_2_9169 < 128) {
            self.f_zr_617_3(x_2_9169, 17, 1, 35, M_6034.d[57].get());
            x_2_9169 = (x_2_9169 + 5);;
        }
        PST_6042 = Arr::<f64>::of(vec![]);
        last_6041 = 999;;
        i_6035 = 0;;
        'l3: while (i_6035 < self.g_TRK_5775.len()) {
            'c3: {
                p_6036 = self.g_TRK_5775.get(i_6035);;
                if !tr(p_6036[5]) {
                    break 'c3;
                }
                x_3_9170 = i64f(m::round(p_6036[0]));;
                y_3_9173 = i64f(m::round(p_6036[1]));;
                if ((x_3_9170 > 100) && (x_3_9170 < 125)) {
                    if (((last_6041 - x_3_9170) >= 5) && (y_3_9173 > 17)) {
                        last_6041 = x_3_9170;;
                        let _ = { let t0 = PST_6042.clone(); t0.push((x_3_9170 as f64)); t0.push((y_3_9173 as f64)); t0.len() };
                        f_6040 = i64f(m::round((54.0 + (((124 - x_3_9170) as f64) * 0.36))));;
                        self.f_zr_617_3(x_3_9170, (y_3_9173 + 2), 1, ((f_6040 - y_3_9173) - 2), M_6034.d[58].get());
                        self.f_zr_617_3((x_3_9170 + 1), (y_3_9173 + 2), 1, ((f_6040 - y_3_9173) - 2), M_6034.d[59].get());
                    }
                } else {
                    if (((x_3_9170 > 60) && (x_3_9170 < 101)) && ((last_6041 - x_3_9170) >= 6)) {
                        last_6041 = x_3_9170;;
                        self.f_zr_617_3(x_3_9170, (y_3_9173 + 2), 1, ((63 - y_3_9173) - (if (x_3_9170 < 70) { 1 } else { 0 })), M_6034.d[58].get());
                    }
                }
            }
            i_6035 = i_6035 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[112.0, 41.0], [106.0, 51.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut h_6043: [f64; 2] = b0_;         self.f_zr_617_2((h_6043[0] + 1.0), h_6043[1], (124.0 - h_6043[0]), 1, M_6034.d[58].get());
 });
        i_2_9175 = 0;;
        'l4: while (i_2_9175 < PST_6042.len()) {
            (Arr::<[f64; 2]>::of(vec![[113.0, 41.0], [107.0, 51.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut h_6044: [f64; 2] = b0_;         if ((PST_6042.get(i_2_9175) >= h_6044[0]) && (PST_6042.get((i_2_9175 + 1)) < (h_6044[1] - 4.0))) {
            self.f_zr_617_4((PST_6042.get(i_2_9175) - 1.0), (h_6044[1] - 1.0), 4, 3, M_6034.d[58].get());
        }
 });
            i_2_9175 = (i_2_9175 + 2);;
        }
        self.f_zl_621_0(119, 31, 124, 41, M_6034.d[59].get(), 1);
        self.f_zl_621_0(113, 42, 124, 51, M_6034.d[59].get(), 1);
        i_3_9176 = 0;;
        'l5: while (i_3_9176 < self.g_TRK_5775.len()) {
            p_3_9178 = self.g_TRK_5775.get(i_3_9176);;
            x_4_9171 = i64f(m::round(p_3_9178[0]));;
            y_4_9174 = i64f(m::round(p_3_9178[1]));;
            q_6037 = (i64f(m::floor(((i_3_9176 as f64) / 5.0))) % 2);;
            if tr(p_3_9178[5]) {
                self.f_zs_616_0(x_4_9171, y_4_9174, M_6034.d[60].get());
                self.f_zs_616_0(x_4_9171, (y_4_9174 + 1), (if (q_6037 != 0) { M_6034.d[61].get() } else { M_6034.d[62].get() }));
                if (p_3_9178[2] > 0.8) {
                    self.f_zs_616_0((x_4_9171 + 1), y_4_9174, M_6034.d[60].get());
                }
            } else {
                if ((p_3_9178[0] < 63.0) && (p_3_9178[1] > 49.0)) {
                    self.f_zs_616_0(x_4_9171, y_4_9174, M_6034.d[63].get());
                    self.f_zs_616_0(x_4_9171, (y_4_9174 + 1), M_6034.d[64].get());
                } else {
                    self.f_zs_616_0(x_4_9171, y_4_9174, M_6034.d[65].get());
                    self.f_zs_616_0(x_4_9171, (y_4_9174 + 1), M_6034.d[66].get());
                }
            }
            i_3_9176 = i_3_9176 + 1;
        }
    }

    fn f_ze_618_0(&self, cx_4152: i64, cy_4153: f64, rx_4154: i64, ry_4155: f64, m_4156: f64) {
        let mut y_4157: i64 = 0;
        let mut x_4158: i64 = 0;
        let mut a_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        y_4157 = i64f(m::floor((cy_4153 - ry_4155)));
        'l1: while ((y_4157 as f64) <= ((cy_4153 + ry_4155) + 1.0)) {
            x_4158 = (cx_4152 - rx_4154);
            'l2: while (x_4158 <= ((cx_4152 + rx_4154) + 1)) {
                a_4159 = (((x_4158 - cx_4152) as f64) / ((rx_4154 as f64) + 0.3));
                b_4160 = (((y_4157 as f64) - cy_4153) / (ry_4155 + 0.3));
                if (((a_4159 * a_4159) + (b_4160 * b_4160)) <= 1.0) {
                    self.f_zs_616_0(x_4158, y_4157, m_4156);
                }
                x_4158 = x_4158 + 1;
            }
            y_4157 = y_4157 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = i64f(m::round(x_4145));;
        y_2_8358 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zs_616_1(&self, x_4141: f64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8355: i64 = 0;
        let mut y_2_8356: i64 = 0;
        x_2_8355 = i64f(m::floor(x_4141));;
        y_2_8356 = y_4142;;
        if ((((x_2_8355 < 0) || (y_2_8356 < 0)) || (x_2_8355 >= 128)) || (y_2_8356 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8356 * 136) + x_2_8355) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_BUILD_941(&self, M_6066: &R<S26>) {
        let mut x_6067: i64 = 0;
        let mut y_6068: i64 = 0;
        let mut i_6069: i64 = 0;
        let mut u_6070: i64 = 0;
        let mut w_6071: f64 = f64::NAN;
        let mut c_6072: f64 = f64::NAN;
        let mut i_3_9201: i64 = 0;
        let mut i_4_9202: i64 = 0;
        let mut x_2_9203: i64 = 0;
        let mut x_3_9204: i64 = 0;
        let mut x_4_9205: i64 = 0;
        let mut x_5_9206: i64 = 0;
        let mut y_3_9208: i64 = 0;
        let mut y_4_9209: i64 = 0;
        let mut y_5_9210: i64 = 0;
        let mut y_6_9211: i64 = 0;
        let mut w_3_9213: f64 = f64::NAN;
        let mut w_4_9214: i64 = 0;
        if !self.g_DRY_5788.get().some() {
            self.f_TOPS_940();
        }
        self.f_zr_617_0(0, 0, 128, 64.0, M_6066.d[4].get());
        self.f_zh_622(942, M_6066.d[12].get(), f64::NAN);
        self.f_zh_622(943, M_6066.d[11].get(), f64::NAN);
        self.f_zh_622(944, M_6066.d[9].get(), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[66.0, 5.0, 43.0], [47.0, 4.0, 43.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut h_6075: [f64; 3] = b0_; let mut n_6076: i64 = b1_;         self.f_zr_617_1(h_6075[0], h_6075[2], h_6075[1], (47.0 - h_6075[2]), (if ((n_6076 % 2) != 0) { M_6066.d[53].get() } else { M_6066.d[54].get() }));
        i_6069 = 0;;
        'l1: while (i_6069 < 3) {
            self.f_zr_617_2(((h_6075[0] - 1.0) + (i_6069 as f64)), ((h_6075[2] - 1.0) - (i_6069 as f64)), m::max(1.0, ((h_6075[1] + 2.0) - ((2 * i_6069) as f64))), 1, M_6066.d[10].get());
            i_6069 = i_6069 + 1;
        }
 });
        self.f_zr_617_3(0, 47, 128, 3, M_6066.d[55].get());
        self.f_zh_622(946, M_6066.d[5].get(), f64::NAN);
        x_6067 = 0;;
        'l2: while (x_6067 < 128) {
            y_6068 = i64f(m::round((56.0 + (0.5 * m::sin(((x_6067 as f64) * 0.11))))));;
            self.f_zr_617_3(x_6067, y_6068, 1, 1, M_6066.d[7].get());
            x_6067 = x_6067 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[8.0, 59.0, 14.0], [26.0, 61.0, 11.0], [3.0, 62.0, 9.0], [44.0, 58.0, 6.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut g_6078: [f64; 3] = b0_;         self.f_zr_617_2(g_6078[0], g_6078[1], g_6078[2], 1, M_6066.d[6].get());
 });
        x_2_9203 = 34;;
        'l3: while (x_2_9203 < 128) {
            'c3: {
                y_3_9208 = i64f(m::round(self.f_sh_923_0(x_2_9203)));;
                if (y_3_9208 > 63) {
                    break 'c3;
                }
                self.f_zr_617_3(x_2_9203, y_3_9208, 1, (64 - y_3_9208), M_6066.d[56].get());
                self.f_zs_616_0(x_2_9203, (y_3_9208 - 1), M_6066.d[8].get());
            }
            x_2_9203 = x_2_9203 + 1;
        }
        self.f_TRACKS_936(&M_6066);
        y_4_9209 = 28;;
        'l4: while (y_4_9209 < 55) {
            w_6071 = (2.6 + (((y_4_9209 - 28) as f64) * 0.085));;
            x_3_9204 = i64f(m::round((4.0 - w_6071)));;
            'l5: while (x_3_9204 <= i64f(m::round((4.0 + w_6071)))) {
                self.f_zs_616_0(x_3_9204, y_4_9209, (if (((x_3_9204 as f64) > (4.0 + (w_6071 * 0.45))) && ((((y_4_9209 as f64) + (((x_3_9204 - 4) as f64) * 0.5)) % 6.0) < 3.0)) { M_6066.d[67].get() } else { (if ((((y_4_9209 as f64) + (((x_3_9204 - 4) as f64) * 0.5)) % 6.0) < 3.0) { M_6066.d[68].get() } else { M_6066.d[69].get() }) }));
                x_3_9204 = x_3_9204 + 1;
            }
            y_4_9209 = y_4_9209 + 1;
        }
        i_3_9201 = 0;;
        'l6: while (i_3_9201 < 4) {
            c_6072 = (30.0 + ((i_3_9201 as f64) * 6.6));;
            w_3_9213 = (4.0 + ((i_3_9201 as f64) * 0.75));;
            x_4_9205 = i64f(m::round((4.0 - w_3_9213)));;
            'l7: while (x_4_9205 <= i64f(m::round((4.0 + w_3_9213)))) {
                y_5_9210 = i64f(m::round((c_6072 + ((((x_4_9205 - 4) as f64) + w_3_9213) * 0.42))));;
                self.f_zs_616_0(x_4_9205, y_5_9210, M_6066.d[70].get());
                self.f_zs_616_0(x_4_9205, (y_5_9210 + 1), M_6066.d[70].get());
                self.f_zs_616_0(x_4_9205, (y_5_9210 + 2), M_6066.d[71].get());
                x_4_9205 = x_4_9205 + 1;
            }
            i_3_9201 = i_3_9201 + 1;
        }
        self.f_zr_617_3(8, 53, 4, 1, M_6066.d[70].get());
        self.f_zr_617_3(8, 54, 4, 1, M_6066.d[71].get());
        i_4_9202 = 0;;
        'l8: while (i_4_9202 < 6) {
            w_4_9214 = i64f(m::round(((i_4_9202 as f64) * 0.95)));;
            self.f_zr_617_3((4 - w_4_9214), (20 + i_4_9202), ((2 * w_4_9214) + 1), 1, M_6066.d[72].get());
            if (w_4_9214 != 0) {
                self.f_zr_617_3(5, (20 + i_4_9202), w_4_9214, 1, M_6066.d[73].get());
            }
            i_4_9202 = i_4_9202 + 1;
        }
        self.f_zr_617_3((-1), 26, 11, 1, M_6066.d[74].get());
        self.f_zr_617_3(1, 27, 7, 2, M_6066.d[75].get());
        self.f_zr_617_3(1, 29, 7, 1, M_6066.d[69].get());
        self.f_zr_617_3(4, 18, 1, 2, M_6066.d[74].get());
        self.f_ze_618_0(29, 51.5, 16, 1.7, M_6066.d[76].get());
        self.f_zr_617_3(13, 52, 33, 2, M_6066.d[77].get());
        self.f_zr_617_3(13, 52, 33, 1, M_6066.d[78].get());
        self.f_zr_617_3(15, 54, 29, 1, M_6066.d[77].get());
        self.f_zr_617_3(14, 35, 31, 3, M_6066.d[79].get());
        self.f_zr_617_3(79, 54, 26, 1, M_6066.d[80].get());
        self.f_zr_617_3(80, 53, 24, 1, M_6066.d[81].get());
        self.f_zl_621_0((91 - 1), 21, 79, 54, M_6066.d[82].get(), 2);
        self.f_zl_621_0((91 + 1), 21, 103, 54, M_6066.d[82].get(), 2);
        self.f_zl_621_0((91 - 1), 21, 79, 54, M_6066.d[83].get(), 1);
        self.f_zr_617_3(49, 45, 1, 7, M_6066.d[84].get());
        self.f_zr_617_3(58, 45, 1, 7, M_6066.d[84].get());
        self.f_zr_617_3(50, 46, 8, 4, M_6066.d[13].get());
        self.f_zr_617_3(49, 50, 10, 1, M_6066.d[84].get());
        self.f_zr_617_3(49, 51, 10, 3, M_6066.d[85].get());
        self.f_zr_617_3(50, 52, 8, 1, M_6066.d[86].get());
        self.f_zr_617_3(59, 51, 2, 1, M_6066.d[87].get());
        Arr::of([51.0, 56.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6079: f64 = b0_;         self.f_zr_617_5(x_6079, 53, 2, 3, M_6066.d[88].get());
        self.f_zr_617_5((x_6079 - 1.0), 54, 4, 1, M_6066.d[88].get());
        self.f_zs_616_1(x_6079, 54, M_6066.d[87].get());
 });
        x_5_9206 = 47;;
        'l9: while (x_5_9206 < 61) {
            u_6070 = (i64f(m::floor((((x_5_9206 - 47) as f64) / 2.0))) % 2);;
            if ((x_5_9206 > 48) && (x_5_9206 < 59)) {
                self.f_zs_616_0(x_5_9206, 42, (if (u_6070 != 0) { M_6066.d[89].get() } else { M_6066.d[90].get() }));
            }
            self.f_zs_616_0(x_5_9206, 43, (if (u_6070 != 0) { M_6066.d[89].get() } else { M_6066.d[90].get() }));
            self.f_zs_616_0(x_5_9206, 44, (if (u_6070 != 0) { M_6066.d[89].get() } else { M_6066.d[91].get() }));
            if (u_6070 == 0) {
                self.f_zs_616_0(x_5_9206, 45, M_6066.d[91].get());
            }
            x_5_9206 = x_5_9206 + 1;
        }
        self.f_zr_617_3(53, 40, 2, 2, M_6066.d[84].get());
        y_6_9211 = 35;;
        'l10: while (y_6_9211 < 55) {
            self.f_zs_616_0(63, y_6_9211, (if ((y_6_9211 % 4) < 2) { M_6066.d[92].get() } else { M_6066.d[93].get() }));
            y_6_9211 = y_6_9211 + 1;
        }
        self.f_zr_617_3(62, 54, 3, 1, M_6066.d[94].get());
        self.f_zr_617_3(63, 34, 1, 1, M_6066.d[74].get());
        self.f_zr_617_3(63, 37, 4, 1, M_6066.d[94].get());
    }

    fn f_anon_953(&self, S_6171: &R<S8>) {
        S_6171.rn_.set(Arr::<R<S30>>::of(vec![]));;
    }

    fn f_anon_954(&self, S_6171: &R<S8>) {
        S_6171.fk2_.set(Arr::<R<S31>>::of(vec![]));;
    }

    fn f_anon_955(&self, S_6171: &R<S8>) {
        S_6171.hs_.set(Arr::<R<S32>>::of(vec![]));;
    }

    fn f_anon_956(&self, S_6171: &R<S8>) {
        S_6171.sp2_.set(Arr::<R<S28>>::of(vec![]));;
    }

    fn f_anon_957(&self, S_6171: &R<S8>) {
        S_6171.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_958(&self, S_6171: &R<S8>) {
        S_6171.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_959(&self, S_6171: &R<S8>) {
        S_6171.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_960(&self, S_6171: &R<S8>) {
        S_6171.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_961(&self, S_6171: &R<S8>) {
        S_6171.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_962(&self, S_6171: &R<S8>) {
        S_6171.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_963(&self, S_6171: &R<S8>) {
        S_6171.lf2_.set(Arr::<R<S33>>::of(vec![]));;
    }

    fn f_anon_964(&self, S_6171: &R<S8>) {
        S_6171.pf_.set(Arr::<R<S29>>::of(vec![]));;
    }

    fn f_anon_965(&self, S_6171: &R<S8>) {
        S_6171.gsw_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_966(&self, S_6171: &R<S8>) {
        S_6171.gsv_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_967(&self, S_6171: &R<S8>) {
        S_6171.cpal_.set(Arr::<R<S22>>::of(vec![]));;
    }

    fn f_anon_968(&self, S_6171: &R<S8>) {
        S_6171.hpal_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_969(&self, S_6171: &R<S8>) {
        S_6171.gpal_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_anon_970(&self, S_6171: &R<S8>) {
        S_6171.rs_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_952(&self, S_6171: &R<S8>, M_6172: &R<S26>) {
        let mut k_6173: R<S12> = <R<S12>>::u();
        let mut h_6174: i64 = 0;
        let mut w_6175: f64 = f64::NAN;
        let mut i_6176: i64 = 0;
        let mut j_6177: i64 = 0;
        let mut r_6178: f64 = f64::NAN;
        let mut o_6179: Arr<R<S24>> = <Arr<R<S24>>>::u();
        let mut nm_6180: Sym = Sym(0);
        let mut i_2_9271: i64 = 0;
        let mut i_3_9272: i64 = 0;
        let mut i_4_9273: i64 = 0;
        let mut i_5_9274: i64 = 0;
        let mut i_6_9275: i64 = 0;
        let mut i_7_9276: i64 = 0;
        let mut i_8_9277: i64 = 0;
        let mut i_9_9278: i64 = 0;
        let mut r_3_9280: RngF = <RngF>::u();
        let mut o_3_9282: R<S22> = <R<S22>>::u();
        k_6173 = S_6171.k0_.get();
        h_6174 = (if (k_6173.el_.get() < (-0.08)) { 2 } else { (if (k_6173.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6175 = S_6171.wi_.get();
        S_6171.H_.set((h_6174 as f64));;
        S_6171.bg_.set(1000000000.0);;
        self.f_anon_953(&S_6171); self.f_anon_954(&S_6171); self.f_anon_955(&S_6171); self.f_anon_956(&S_6171); self.f_anon_957(&S_6171); self.f_anon_958(&S_6171); self.f_anon_959(&S_6171); self.f_anon_960(&S_6171); self.f_anon_961(&S_6171); self.f_anon_962(&S_6171); self.f_anon_963(&S_6171); self.f_anon_964(&S_6171); self.f_anon_965(&S_6171); self.f_anon_966(&S_6171); self.f_anon_967(&S_6171); self.f_anon_968(&S_6171); self.f_anon_969(&S_6171); self.f_anon_970(&S_6171);
        i_6176 = 0;;
        'l1: while (i_6176 < 12) {
            r_6178 = (if ((i_6176 as f64) == w_6175) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_6171.Ld_.r().push(r_6178);
            let _ = S_6171.Gd_.r().push(r_6178);
            let _ = S_6171.P_.r().push(r_6178);
            let _ = S_6171.G_.r().push(r_6178);
            i_6176 = i_6176 + 1;
        }
        S_6171.wd_.set(1e-7);;
        S_6171.sno_.set(1e-7);;
        S_6171.lf_.set((1e-7 - 1e-7));;
        S_6171.lfi_.set(0.0);;
        S_6171.lft_.set(2.2);;
        S_6171.fsh_.set(1e-7);;
        S_6171.rbt_.set((-1.0 - 1e-7));;
        S_6171.rbv_.set(1e-7);;
        S_6171.rbh_.set(1e-7);;
        S_6171.wet_.set(false);;
        S_6171.dsc_.set(Arr::<f64>::of(vec![(54.0 + 1e-7), (23.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        {  let t0 = {  let t1 = {  let t2 = 1e-7; S_6171.hlf_.set(t2); t2 }; S_6171.snf_.set(t1); t1 }; S_6171.rnf_.set(t0); };
        S_6171.pw_.set(1e-7);;
        S_6171.cv_.set((((if ((w_6175 == 4.0) || (w_6175 == 8.0)) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6171.tl_.set((((if (h_6174 != 0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6171.wa_.set(((if (((w_6175 == 4.0) || (w_6175 == 5.0)) || (w_6175 == 9.0)) { 0.0 } else { (0.7853981633974483 / 2.0) }) + 1e-7));;
        S_6171.wv__.set((self.g_RUNW_5742.getf(w_6175) + 1e-7));;
        S_6171.ca_.set((0.4 + 1e-7));;
        S_6171.cs_.set((self.g_RUNC_5743.getf(w_6175) + 1e-7));;
        S_6171.bw_.set((vg(&self.g_BUW_5746.atf(w_6175), h_6174) + 1e-7));;
        S_6171.bc_.set((vg(&self.g_BUC_5747.atf(w_6175), h_6174) + 1e-7));;
        S_6171.bs_.set((vg(&self.g_BUS_5748.atf(w_6175), h_6174) + 1e-7));;
        S_6171.tp_.set(((if tr(self.g_RUNT_5744.getf(w_6175)) { 30.0 } else { (if (w_6175 == 8.0) { 54.0 } else { (162.0 - 0.1) }) }) + 1e-7));;
        S_6171.thl_.set((w_6175 == 8.0));;
        S_6171.wtg_.set((-1.0 - 1e-7));;
        S_6171.gx_.set(Ta::<f32>::new(8.0));;
        S_6171.gy_.set(Ta::<f32>::new(8.0));;
        S_6171.tv_.set(((if tr(self.g_RUNT_5744.getf(w_6175)) { 7.5 } else { 0.0 }) + 1e-7));;
        S_6171.tpk_.set(!tr(self.g_RUNT_5744.getf(w_6175)));;
        S_6171.plow_.set((w_6175 == 3.0));;
        S_6171.car_.set(<Arr<[f64; 6]>>::u());;
        S_6171.lsw_.set(1e-7);;
        S_6171.lsv_.set(1e-7);;
        S_6171.fogv_.set(1e-7);;
        S_6171.puft_.set((3.5 + 1e-7));;
        S_6171.stm_.set((5.0 + 1e-7));;
        S_6171.wtl_.set((1e-7 + (if (w_6175 == 8.0) { 3.2 } else { (if (w_6175 == 4.0) { 1.6 } else { 0.0 }) })));;
        S_6171.fxx_.set(f64::NAN);;
        i_2_9271 = 0;;
        'l2: while (i_2_9271 < 8) {
            let _ = S_6171.gsw_.r().push(((0.02 * (((i_2_9271 % 3) - 1) as f64)) + 1e-7));
            let _ = S_6171.gsv_.r().push(1e-7);
            let _ = S_6171.gpal_.r().push({ let t3: f64 = M_6172.dg(self.st.cat(Sym(118), self.st.num((i_2_9271 as f64)))); let t4: f64 = M_6172.dg(self.st.cat(Sym(120), self.st.num((i_2_9271 as f64)))); let t5: f64 = M_6172.d[50].get(); let t6: f64 = M_6172.d[51].get(); let t7: f64 = M_6172.dg(self.st.cat(Sym(120), self.st.num((((i_2_9271 + 3) % 8) as f64)))); R::new(S23 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7)], x: Default::default() }) });
            i_2_9271 = i_2_9271 + 1;
        }
        i_3_9272 = 0;;
        'l3: while (i_3_9272 < 5) {
            o_6179 = Arr::<R<S24>>::of(vec![]);;
            j_6177 = 0;;
            'l4: while (j_6177 < 2) {
                let _ = o_6179.push({ let t8: f64 = M_6172.dg(self.st.cat(self.st.cat(Sym(122), self.st.num((i_3_9272 as f64))), self.st.num(0.0))); let t9: f64 = M_6172.dg(self.st.cat(self.st.cat(Sym(122), self.st.num((i_3_9272 as f64))), self.st.num(1.0))); let t10: f64 = M_6172.dg(self.st.cat(self.st.cat(Sym(122), self.st.num((i_3_9272 as f64))), self.st.num(2.0))); let t11: f64 = M_6172.dg(self.st.cat(self.st.cat(Sym(122), self.st.num((i_3_9272 as f64))), self.st.num(3.0))); let t12: f64 = M_6172.d[52].get(); R::new(S24 { d: [Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12)], x: Default::default() }) });
                j_6177 = j_6177 + 1;
            }
            let _ = S_6171.hpal_.r().push(o_6179.get(0));
            i_3_9272 = i_3_9272 + 1;
        }
        (Arr::<Sym>::of(vec![Sym(100), Sym(104)])).for_each(|b0_: Sym, b1_: i64| { let mut s_6181: Sym = b0_;         i_4_9273 = 0;;
        'l5: while (i_4_9273 < 4) {
            o_3_9282 = { let t13: f64 = M_6172.dg(self.st.cat(self.st.cat(Sym(109), self.st.num((i_4_9273 as f64))), s_6181)); R::new(S22 { d: [Cell::new(t13)], x: Default::default() }) };;
            let t14 = self.g_CART_5754.clone();
            'l6: for k_ in t14.ord.keys(&[Sym(123), Sym(102), Sym(117), Sym(121), Sym(114), Sym(115)]) {
                let on_ = match k_ { Sym(123) => t14.y_.get().some(), Sym(102) => t14.d_.get().some(), Sym(117) => t14.s_.get().some(), Sym(121) => t14.w_.get().some(), Sym(114) => t14.p_.get().some(), Sym(115) => t14.q_.get().some(), _ => false };
                if !on_ { continue; }
                nm_6180 = k_;
                    o_3_9282.ds(nm_6180, M_6172.dg(self.st.cat(self.st.cat(Sym(140), nm_6180), s_6181)));;
            }
            let _ = S_6171.cpal_.r().push(o_3_9282.clone());
            i_4_9273 = i_4_9273 + 1;
        }
 });
        i_5_9274 = 0;;
        'l7: while (i_5_9274 < 2) {
            let _ = S_6171.rs_.r().push(R::new(S27 { t_: Cell::new((((4 + (i_5_9274 * 7)) as f64) + 1e-7)), s_: Cell::new((-1.0 - 1e-7)), c_: Cell::new((1.0 - 1e-7)) }));
            i_5_9274 = i_5_9274 + 1;
        }
        i_6_9275 = 0;;
        'l8: while (i_6_9275 < 110) {
            let _ = S_6171.rn_.get().push({ let t15: f64 = self.f_rR_135_0((-20), 130); let t16: f64 = self.f_rR_135_0((-6), 64); let t17: bool = false; let t18: f64 = ((i_6_9275 % 3) as f64); let t19: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S30 { x_: Cell::new(t15), y_: Cell::new(t16), on_: Cell::new(t17), d_: Cell::new(t18), s_: Cell::new(t19) }) });
            i_6_9275 = i_6_9275 + 1;
        }
        i_7_9276 = 0;;
        'l9: while (i_7_9276 < 60) {
            let _ = S_6171.fk2_.get().push({ let t20: f64 = self.f_rR_135_0((-6), 130); let t21: f64 = self.f_rR_135_0((-4), 60); let t22: bool = ((w_6175 == 3.0) || ((w_6175 == 10.0) && ((i_7_9276 % 3) == 0))); let t23: f64 = self.f_rU_134(); let t24: f64 = self.f_rR_135_0(0, 6); R::new(S31 { x_: Cell::new(t20), y_: Cell::new(t21), on_: Cell::new(t22), d_: Cell::new(t23), ph_: Cell::new(t24) }) });
            i_7_9276 = i_7_9276 + 1;
        }
        i_8_9277 = 0;;
        'l10: while (i_8_9277 < 40) {
            let _ = S_6171.hs_.get().push({ let t25: f64 = self.f_rR_135_0(2, 126); let t26: f64 = self.f_rR_135_0((-60), 30); let t27: f64 = 74.001; let t28: f64 = 1.001; let t29: f64 = 0.0; let t30: bool = (w_6175 == 9.0); let t31: f64 = 1e-7; R::new(S32 { x_: Cell::new(t25), y_: Cell::new(t26), v_: Cell::new(t27), vx_: Cell::new(t28), b_: Cell::new(t29), on_: Cell::new(t30), w_: Cell::new(t31) }) });
            i_8_9277 = i_8_9277 + 1;
        }
        r_3_9280 = RngF::of(23.0);;
        i_9_9278 = 0;;
        'l11: while (i_9_9278 < 100) {
            let _ = S_6171.hp_.get().push([(i64f(m::floor((r_3_9280.clone().next() * 128.0))) as f64), r_3_9280.clone().next(), r_3_9280.clone().next()]);
            i_9_9278 = i_9_9278 + 1;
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
        let mut a_2_7021: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7022: Arr<f64> = <Arr<f64>>::u();
        a_2_7021 = self.f_C_1(&a_324);;
        b_2_7022 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7021.get(0) + ((b_2_7022.get(0) - a_2_7021.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7021.get(1) + ((b_2_7022.get(1) - a_2_7021.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7021.get(2) + ((b_2_7022.get(2) - a_2_7021.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S35>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S36> = <R<S36>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8406: i64 = 0;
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
        j_3_8406 = 0;;
        'l3: while (j_3_8406 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8406; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8406 = j_3_8406 + 1;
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
        let mut c_2_7023: Arr<f64> = <Arr<f64>>::u();
        c_2_7023 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7023.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7023.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7023.get(2) * k_328))), 0, 255) as f64)]);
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
        let mut y_2_8396: i64 = 0;
        let mut i_3_8399: i64 = 0;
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
                y_2_8396 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8396 >= 0) {
                    i_3_8399 = self.f_pI_615_0(x_4257, y_2_8396);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8399))) {
                        self.g_B_4029.r().set(i_3_8399, m_4256);;
                    }
                    y_2_8396 = y_2_8396 - 1;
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
        let mut i_2_8363: i64 = 0;
        let mut i_3_8364: i64 = 0;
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
            i_2_8363 = 0;;
            'l3: while (i_2_8363 < n_4166) {
                a_4169 = p_4161.get(i_2_8363);;
                b_4170 = p_4161.getf((((i_2_8363 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_8363 = i_2_8363 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8364 = 0;;
            'l4: while ((i_3_8364 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8364) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8364 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8364 = (i_3_8364 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4269 + 2.0), y_4270], [(x_4269 + 9.0), y_4270], [(x_4269 + 5.0), (y_4270 + 11.0)], [(x_4269 + 10.0), (y_4270 + 11.0)], [(x_4269 - 3.0), (y_4270 + 31.0)], [(x_4269 + 1.0), (y_4270 + 17.0)], [(x_4269 - 4.0), (y_4270 + 17.0)]]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S26>, def_4265: &R<S19>) {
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(141), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[162].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[163].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[164].get(), 1);
        }
    }

    fn f_hour_924(&self, S_5950: &R<S8>, w3_5951: [f64; 3]) -> i64 {
        let mut h_5952: f64 = f64::NAN;
        h_5952 = S_5950.H_.get();
        return i64f({  let t0 = ((if (w3_5951[2] > (if (h_5952 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5951[0] > (if (h_5952 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5950.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ap_922_0(&self, v_5946: f64, t_5947: i64, d_5948: f64) -> f64 {
        return (if (v_5946 < (t_5947 as f64)) { m::min((t_5947 as f64), (v_5946 + d_5948)) } else { m::max((t_5947 as f64), (v_5946 - d_5948)) });
    }

    fn f_ap_922_1(&self, v_5946: f64, t_5947: f64, d_5948: f64) -> f64 {
        return (if (v_5946 < t_5947) { m::min(t_5947, (v_5946 + d_5948)) } else { m::max(t_5947, (v_5946 - d_5948)) });
    }

    fn f_mod_984(&self, a_6263: f64, n_6264: f64) -> f64 {
        let mut a_6263 = a_6263;
        a_6263 = (a_6263 % n_6264);;
        return (if (a_6263 < 0.0) { (a_6263 + n_6264) } else { a_6263 });
    }

    fn f_GU_983_0(&self, S_6260: &R<S8>, x_6261: f64) -> f64 {
        let mut u_6262: f64 = f64::NAN;
        u_6262 = (m::sin(((x_6261 * 0.045) - (S_6260.T_.get() * 1.05))) + (0.5 * m::sin(((x_6261 * 0.02) - (S_6260.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6262 * 0.75), 0, 1);
    }

    fn f_GU_983_1(&self, S_6260: &R<S8>, x_6261: i64) -> f64 {
        let mut u_6262: f64 = f64::NAN;
        u_6262 = (m::sin((((x_6261 as f64) * 0.045) - (S_6260.T_.get() * 1.05))) + (0.5 * m::sin((((x_6261 as f64) * 0.02) - (S_6260.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6262 * 0.75), 0, 1);
    }

    fn f_RIDES_985(&self, S_6265: &R<S8>, dt_6266: f64) {
        let mut t_6267: f64 = f64::NAN;
        let mut d_6268: f64 = f64::NAN;
        let mut i_6269: i64 = 0;
        let mut a_6270: f64 = f64::NAN;
        let mut g_6271: f64 = f64::NAN;
        let mut w_6272: f64 = f64::NAN;
        let mut x_6273: f64 = f64::NAN;
        let mut w_3_9320: f64 = f64::NAN;
        t_6267 = self.g_RUNW_5742.getf(S_6265.wi_.get());
        g_6271 = (S_6265.P_.r().get(5) + (1.35 * S_6265.P_.r().get(4)));
        S_6265.gst_.set(((g_6271 + (0.2 * S_6265.P_.r().get(6))) + 0.06));;
        if (t_6267 > 0.0) {
            {  let t0 = self.f_ap_922_1(S_6265.wv__.get(), t_6267, (dt_6266 * 0.05)); S_6265.wv__.set(t0); };
            S_6265.wtg_.set(-1.0);;
        } else {
            if (S_6265.wv__.get() > 0.0) {
                if (S_6265.wtg_.get() < 0.0) {
                    d_6268 = self.f_mod_984(((if ((S_6265.wi_.get() == 11.0) || (S_6265.wi_.get() == 8.0)) { (0.7853981633974483 / 2.0) } else { 0.0 }) - S_6265.wa_.get()), 0.7853981633974483);;
                    if (d_6268 < ((S_6265.wv__.get() * S_6265.wv__.get()) / 0.06)) {
                        d_6268 = (d_6268 + 0.7853981633974483);;
                    }
                    S_6265.wtg_.set(d_6268);;
                }
                S_6265.wv__.set(m::min(S_6265.wv__.get(), (m::sqrt((0.06 * S_6265.wtg_.get())) + 0.001)));;
                S_6265.wtg_.set(m::max(0.0, (S_6265.wtg_.get() - (S_6265.wv__.get() * dt_6266))));;
                if (S_6265.wtg_.get() < 0.002) {
                    S_6265.wv__.set(0.0);;
                    S_6265.wtg_.set(-1.0);;
                }
            }
        }
        S_6265.wa_.set(((S_6265.wa_.get() + (S_6265.wv__.get() * dt_6266)) % 6.283185307179586));;
        {  let t1 = self.f_ap_922_1(S_6265.cs_.get(), self.g_RUNC_5743.getf(S_6265.wi_.get()), (dt_6266 * 0.09)); S_6265.cs_.set(t1); };
        S_6265.ca_.set(((S_6265.ca_.get() + (S_6265.cs_.get() * dt_6266)) % 6.283185307179586));;
        i_6269 = 0;;
        'l1: while (i_6269 < 8) {
            a_6270 = (S_6265.wa_.get() + ((i_6269 as f64) * 0.7853981633974483));;
            x_6273 = (91.0 + (25.0 * m::sin(a_6270)));;
            w_6272 = (((g_6271 * (0.18 + (0.34 * self.f_GU_983_0(&S_6265, x_6273)))) + ((0.05 * S_6265.P_.r().get(6)) * self.f_GU_983_0(&S_6265, x_6273))) + ((S_6265.wv__.get() * 0.12) * m::sin((a_6270 + (S_6265.T_.get() * 0.9)))));;
            { let t2 = S_6265.gsv_.get(); let t3 = i_6269; let t4 = t2.get(t3); let t5 = (t4 + (dt_6266 * (((-(S_6265.gsw_.r().get(i_6269) - w_6272)) * (3.4 + (0.25 * (i_6269 as f64)))) - (0.55 * S_6265.gsv_.r().get(i_6269))))); t2.set(t3, t5);  };
            S_6265.gx_.r().seti(i_6269, i64f(m::round(x_6273)));;
            S_6265.gy_.r().seti(i_6269, i64f(m::round((21.0 + (25.0 * m::cos(a_6270))))));;
            { let t6 = S_6265.gsw_.get(); let t7 = i_6269; let t8 = self.f_clamp_2_2((S_6265.gsw_.r().get(i_6269) + (dt_6266 * S_6265.gsv_.r().get(i_6269))), (-0.55), 0.62); t6.set(t7, t8); };
            i_6269 = i_6269 + 1;
        }
        w_3_9320 = ((g_6271 * (0.2 + (0.5 * self.f_GU_983_1(&S_6265, 63)))) + (0.03 * m::sin((S_6265.T_.get() * 0.9))));;
        {  let t9 = S_6265.lsv_.get(); let t10 = (t9 + (dt_6266 * (((-(S_6265.lsw_.get() - w_3_9320)) * 7.0) - (0.5 * S_6265.lsv_.get())))); S_6265.lsv_.set(t10);  };
        {  let t11 = self.f_clamp_2_2((S_6265.lsw_.get() + (dt_6266 * S_6265.lsv_.get())), (-0.7), 0.85); S_6265.lsw_.set(t11); };
    }

    fn f_DISC_994(&self, S_6341: &R<S8>, w3_6342: [f64; 3], dt_6343: f64) {
        let mut y_6344: f64 = f64::NAN;
        let mut c_6345: Arr<f64> = <Arr<f64>>::u();
        let mut q_6346: f64 = f64::NAN;
        let mut u_6347: f64 = f64::NAN;
        let mut h_6348: f64 = f64::NAN;
        let mut r_6349: f64 = f64::NAN;
        let mut q_2_9374: f64 = f64::NAN;
        c_6345 = S_6341.P_.get();
        y_6344 = (((23.0 * w3_6342[0]) + (40.0 * w3_6342[1])) + (66.0 * w3_6342[2]));;
        q_6346 = (1.0 - self.f_smooth01_150((((((((c_6345.get(1) + c_6345.get(2)) + c_6345.get(8)) + c_6345.get(9)) + c_6345.get(10)) + c_6345.get(4)) + c_6345.get(11)) + c_6345.get(7)), 0.05, 0.8));;
        S_6341.dsc_.r().set(4, q_6346);;
        u_6347 = (((((c_6345.get(1) + c_6345.get(2)) + c_6345.get(8)) + c_6345.get(9)) + c_6345.get(10)) + c_6345.get(4));;
        h_6348 = self.f_smooth01_150(u_6347, 0.25, 0.92);;
        {  let t0 = self.f_ap_922_0(S_6341.rbh_.get(), (if ((S_6341.rbt_.get() >= 0.0) || S_6341.wet_.get()) { 1 } else { 0 }), (dt_6343 / 6.0)); S_6341.rbh_.set(t0); };
        r_6349 = (self.f_smooth01_150(S_6341.rbh_.get(), 0.0, 1.0) * w3_6342[0]);;
        q_2_9374 = self.f_smooth01_150(c_6345.get(11), 0.2, 0.9);;
        S_6341.dsc_.r().set(1, ((y_6344 + (m::max(h_6348, r_6349) * ((26.0 * w3_6342[1]) - (34.0 * w3_6342[0])))) + ((q_2_9374 * (1.0 - h_6348)) * ((26.0 * w3_6342[1]) - (34.0 * w3_6342[0])))));;
        { let t1 = S_6341.dsc_.get(); let t2 = ((1.0 - self.f_smooth01_150(c_6345.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150((u_6347 + c_6345.get(11)), 0.92, 1.0))); t1.set(2, t2); };
        { let t3 = S_6341.dsc_.get(); let t4 = ((23.0 + (44.0 * (1.0 - self.f_smooth01_150(w3_6342[2], 0.45, 1.0)))) - (((34.0 * h_6348) + ((34.0 * q_2_9374) * (1.0 - h_6348))) * w3_6342[2])); t3.set(3, t4); };
    }

    fn f_RAYR_980(&self, i_6226: i64, j_6227: i64, r_6228: f64, s3_6229: f64, m0_6230: f64, m1_6231: f64, m2_6232: f64, rad_6233: f64) {
        let mut i_6226 = i_6226;
        let mut j_6227 = j_6227;
        let mut e_6234: i64 = 0;
        let mut q_6235: i64 = 0;
        let mut u_6236: i64 = 0;
        e_6234 = (i_6226 + 128);
        'l1: while (i_6226 < e_6234) {
            'c1: {
                if ((self.g_B_4029.r().geti(i_6226) as f64) != s3_6229) {
                    break 'c1;
                }
                q_6235 = self.g_SKR_5873.r().geti(j_6227);;
                if (q_6235 == 0) {
                    self.g_B_4029.r().set(i_6226, (if (self.g_SKZ_5871.r().get(j_6227) < rad_6233) { m0_6230 } else { m1_6231 }));;
                    break 'c1;
                }
                u_6236 = (i32i((i32f(((self.g_SKA_5872.r().get(j_6227) + r_6228) * 0.0703125)) | i32i(0))) & i32i(1));;
                if (q_6235 == 1) {
                    self.g_B_4029.r().set(i_6226, (if (u_6236 != 0) { m2_6232 } else { m1_6231 }));;
                } else {
                    if (q_6235 == 2) {
                        if !(u_6236 != 0) {
                            self.g_B_4029.r().set(i_6226, m2_6232);;
                        }
                    } else {
                        if !(u_6236 != 0) {
                            self.g_B_4029.r().set(i_6226, m2_6232);;
                        }
                    }
                }
            }
            i_6226 = i_6226 + 1; j_6227 = j_6227 + 1;
        }
    }

    fn f_RAYS_981(&self, S_6237: &R<S8>, M_6238: &R<S26>, v_6239: f64) {
        let mut x_6240: i64 = 0;
        let mut y_6241: i64 = 0;
        let mut j_6243: i64 = 0;
        let mut r_6245: f64 = f64::NAN;
        let mut cx_6246: i64 = 0;
        let mut cy_6247: i64 = 0;
        let mut d_6248: f64 = f64::NAN;
        let mut rd_6249: f64 = f64::NAN;
        let mut mm_6250: [f64; 3] = <[f64; 3]>::u();
        let mut j_2_9307: i64 = 0;
        let mut y_3_9309: i64 = 0;
        j_6243 = 0;
        r_6245 = (S_6237.T_.get() * 1.1);
        cx_6246 = 54;
        cy_6247 = i64f(m::round((23.0 + (17.0 * v_6239))));
        mm_6250 = [M_6238.d[1].get(), M_6238.d[2].get(), M_6238.d[3].get()];
        if !self.g_SKA_5872.get().some() {
            self.g_SKA_5872.set(Ta::<f32>::new(((128 * 47) as f64)));;
            self.g_SKR_5873.set(Ta::<u8>::new(((128 * 47) as f64)));;
            self.g_SKZ_5871.set(Ta::<f32>::new(((128 * 47) as f64)));;
        }
        if (cy_6247 != self.g_SKK_5874.get()) {
            self.g_SKK_5874.set(cy_6247);;
            y_6241 = 0;;
            'l1: while (y_6241 < 47) {
                x_6240 = 0;;
                'l2: while (x_6240 < 128) {
                    d_6248 = m::sqrt(((((x_6240 - cx_6246) * (x_6240 - cx_6246)) + ((y_6241 - cy_6247) * (y_6241 - cy_6247))) as f64));;
                    self.g_SKZ_5871.r().set(j_6243, d_6248);;
                    self.g_SKR_5873.r().seti(j_6243, (if (d_6248 < 10.0) { 0 } else { (if (d_6248 < 20.0) { 1 } else { (if (d_6248 < 34.0) { 2 } else { 3 }) }) }));;
                    self.g_SKA_5872.r().set(j_6243, (((m::atan2(((y_6241 - cy_6247) as f64), ((x_6240 - cx_6246) as f64)) / 6.283185307179586) + 1.0) * 256.0));;
                    x_6240 = x_6240 + 1; j_6243 = j_6243 + 1;
                }
                y_6241 = y_6241 + 1;
            }
            j_2_9307 = 0;;
        }
        rd_6249 = ((10.5 * self.f_smooth01_150(S_6237.dsc_.r().get(4), 0.2, 0.7)) * (1.0 - self.f_smooth01_150(m::min(m::abs((S_6237.dsc_.r().get(1) - (cy_6247 as f64))), m::abs((S_6237.dsc_.r().get(3) - (cy_6247 as f64)))), 2.0, 10.0)));;
        y_3_9309 = 0;;
        'l3: while (y_3_9309 < 47) {
            self.f_RAYR_980(self.f_pI_615_0(0, y_3_9309), (y_3_9309 * 128), r_6245, M_6238.d[4].get(), mm_6250[0], mm_6250[1], mm_6250[2], rd_6249);
            y_3_9309 = y_3_9309 + 1;
        }
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7171: f64 = f64::NAN;
        n_2_7171 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7171 - (i64f(m::floor(n_2_7171)) as f64));
    }

    fn f_zr_617_6(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8357: i64 = 0;
        let mut y_2_8358: i64 = 0;
        x_2_8357 = i64f(m::round(x_4145));;
        y_2_8358 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8357 + i_4151), (y_2_8358 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_TEAR_978_0(&self, x0_6198: f64, by_6199: f64, L_6200: &Arr<[f64; 2]>, sd_6201: i64, m_6202: f64, g_6203: i64) {
        let mut i_6204: i64 = 0;
        let mut j_6205: i64 = 0;
        let mut x_6206: i64 = 0;
        let mut h_6207: f64 = f64::NAN;
        let mut t_6208: f64 = f64::NAN;
        let mut b_6209: f64 = f64::NAN;
        let mut t_2_9286: i64 = 0;
        x_6206 = 0;
        h_6207 = 0.0;
        i_6204 = 0;;
        'l1: while (i_6204 < L_6200.len()) {
            j_6205 = 0;;
            'l2: while ((j_6205 as f64) < L_6200.at(i_6204)[0]) {
                t_6208 = L_6200.at(i_6204)[1];;
                h_6207 = (if (x_6206 != 0) { (h_6207 + self.f_clamp_2_0((t_6208 - h_6207), (-g_6203), g_6203)) } else { t_6208 });;
                b_6209 = (by_6199 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6206 as f64) / 4.0))) as f64) * 5.1) + (sd_6201 as f64))) * 1.8))) as f64));;
                t_2_9286 = i64f(m::round((h_6207 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6206 as f64) / 2.0))) as f64) * 3.7) + (sd_6201 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9286 > 0) {
                    self.f_zr_617_6((x0_6198 + (x_6206 as f64)), (by_6199 - (t_2_9286 as f64)), 1, m::max(1.0, ((b_6209 - by_6199) + (t_2_9286 as f64))), m_6202);
                }
                j_6205 = j_6205 + 1; x_6206 = x_6206 + 1;
            }
            i_6204 = i_6204 + 1;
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

    fn f_OVER_979(&self, S_6210: &R<S8>, T_6211: f64, M_6212: &R<S26>) {
        let mut l_6213: i64 = 0;
        let mut i_6214: i64 = 0;
        let mut j_6215: i64 = 0;
        let mut w_6216: [f64; 6] = <[f64; 6]>::u();
        let mut a_6217: Ta<f64> = <Ta<f64>>::u();
        let mut x_6218: i64 = 0;
        let mut y_6219: i64 = 0;
        let mut b_6220: i64 = 0;
        let mut v_6221: f64 = f64::NAN;
        let mut m_6222: f64 = f64::NAN;
        let mut d_6223: f64 = f64::NAN;
        let mut u_6224: f64 = f64::NAN;
        let mut hi_6225: f64 = f64::NAN;
        let mut j_2_9290: i64 = 0;
        let mut j_3_9291: i64 = 0;
        let mut i_2_9293: i64 = 0;
        let mut u_2_9301: f64 = f64::NAN;
        l_6213 = 0;;
        'l1: while (l_6213 < 2) {
            'c1: {
                a_6217 = self.g_OVP_5800.get(l_6213);;
                j_6215 = 0;;
                'l2: while (j_6215 < 6) {
                    a_6217.seti(j_6215, 0);;
                    j_6215 = j_6215 + 1;
                }
                i_6214 = 0;;
                'l3: while (i_6214 < 12) {
                    w_6216 = (if (self.g_OVC_5798.get((i_6214 as f64))).some() { (self.g_OVC_5798.get((i_6214 as f64))).get(l_6213) } else { self.g_OV0_5799 });;
                    j_2_9290 = 0;;
                    'l4: while (j_2_9290 < 6) {
                        { let t0 = j_2_9290; let t1 = a_6217.get(t0); let t2 = (t1 + (S_6210.W_.r().get(i_6214) * vg(&w_6216, j_2_9290))); a_6217.set(t0, t2);  };
                        j_2_9290 = j_2_9290 + 1;
                    }
                    i_6214 = i_6214 + 1;
                }
                hi_6225 = m::max(m::max(m::max(m::max(a_6217.get(0), a_6217.get(1)), a_6217.get(2)), a_6217.get(3)), a_6217.get(4));;
                if (hi_6225 < -6.0) {
                    break 'c1;
                }
                m_6222 = (if (l_6213 != 0) { M_6212.d[19].get() } else { M_6212.d[20].get() });;
                d_6223 = self.g_DD_4030.r().getf(m_6222);;
                x_6218 = 0;;
                'l5: while (x_6218 < 128) {
                    v_6221 = (((x_6218 as f64) + (T_6211 * (if (l_6213 != 0) { 1.6 } else { 1.0 }))) + ((l_6213 * 70) as f64));;
                    j_3_9291 = (i32i(x_6218) >> (5 & 31));;
                    u_6224 = (((x_6218 - (j_3_9291 * 32)) as f64) / 32.0);;
                    u_2_9301 = ((u_6224 * u_6224) * (3.0 - (2.0 * u_6224)));;
                    b_6220 = i64f(m::round(((a_6217.get(j_3_9291) + ((a_6217.get((j_3_9291 + 1)) - a_6217.get(j_3_9291)) * u_2_9301)) + (a_6217.get(5) * (self.f_torn_737((v_6221 * 0.42)) + (0.5 * self.f_torn_737(((v_6221 * 0.17) + 40.0))))))));;
                    if (b_6220 > 45) {
                        b_6220 = 45;;
                    }
                    y_6219 = 0;;
                    'l6: while (y_6219 < b_6220) {
                        i_2_9293 = self.f_pI_615_0(x_6218, y_6219);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9293)) <= d_6223) {
                            self.g_B_4029.r().set(i_2_9293, m_6222);;
                        }
                        y_6219 = y_6219 + 1;
                    }
                    x_6218 = x_6218 + 1;
                }
            }
            l_6213 = l_6213 + 1;
        }
    }

    fn f_SKY_982(&self, S_6251: &R<S8>, M_6252: &R<S26>, Q_6253: &Arr<f64>, T_6254: f64) {
        let mut n_6255: i64 = 0;
        let mut d_6256: R<S40> = <R<S40>>::u();
        let mut u_6257: f64 = f64::NAN;
        let mut x_6258: i64 = 0;
        let mut q_6259: i64 = 0;
        n_6255 = 0;;
        'l1: while (n_6255 < 5) {
            'c1: {
                d_6256 = self.g_CLOUDS_5801.get(n_6255);;
                u_6257 = S_6251.P_.r().getf(d_6256._0_.get());;
                if (u_6257 < 0.005) {
                    break 'c1;
                }
                x_6258 = i64f(m::round(((d_6256._1_.get() + (d_6256._3_.get() * m::sin(((T_6254 * 0.12) + ((n_6255 * 2) as f64))))) + (((1.0 - u_6257) * 80.0) * d_6256._4_.get()))));;
                q_6259 = 2;;
                self.f_TEAR_978_0(((x_6258 as f64) + d_6256._5_.r()._0_.get()), (d_6256._2_.get() + d_6256._5_.r()._1_.get()), &d_6256._5_.r()._2_.get(), ((n_6255 * 7) + 1), M_6252.d[16].get(), q_6259);
                self.f_TEAR_978_0(((x_6258 as f64) + d_6256._6_.r()._0_.get()), (d_6256._2_.get() + d_6256._6_.r()._1_.get()), &d_6256._6_.r()._2_.get(), ((n_6255 * 7) + 3), M_6252.d[17].get(), q_6259);
                self.f_TEAR_978_0(((x_6258 as f64) + d_6256._7_.r()._0_.get()), (d_6256._2_.get() + d_6256._7_.r()._1_.get()), &d_6256._7_.r()._2_.get(), ((n_6255 * 7) + 5), M_6252.d[18].get(), q_6259);
            }
            n_6255 = n_6255 + 1;
        }
        self.f_OVER_979(&S_6251, T_6254, &M_6252);
    }

    fn f_zs_616_2(&self, x_4141: i64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8355: i64 = 0;
        let mut y_2_8356: i64 = 0;
        x_2_8355 = x_4141;;
        y_2_8356 = i64f(m::floor(y_4142));;
        if ((((x_2_8355 < 0) || (y_2_8356 < 0)) || (x_2_8355 >= 128)) || (y_2_8356 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8356 * 136) + x_2_8355) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_BALLOON_991(&self, S_6327: &R<S8>, M_6328: &R<S26>) {
        let mut u_6329: f64 = f64::NAN;
        let mut a_6330: f64 = f64::NAN;
        let mut x_6331: f64 = f64::NAN;
        let mut y_6332: f64 = f64::NAN;
        let mut i_6333: i64 = 0;
        u_6329 = ((S_6327.T_.get() + 20.0) % 34.0);
        a_6330 = (((((S_6327.P_.r().get(0) + S_6327.P_.r().get(6)) + S_6327.P_.r().get(1)) + S_6327.P_.r().get(11)) + S_6327.P_.r().get(7)) + S_6327.P_.r().get(5));
        if (u_6329 > 24.0) {
            S_6327.bl_.set((a_6330 > 0.6));;
        }
        if (!S_6327.bl_.get() || (u_6329 > 23.0)) {
            return;
        }
        y_6332 = (46.0 - (u_6329 * 2.5));;
        x_6331 = ((50.0 + (2.4 * m::sin((u_6329 * 0.7)))) + (((((S_6327.P_.r().get(5) * 1.6) + 0.25) * u_6329) * 0.6) * (if (y_6332 < 34.0) { 1.0 } else { 0.6 })));;
        S_6327.blx_.set([x_6331, y_6332]);;
        self.f_zr_617_4((x_6331 - 1.0), (y_6332 - 3.0), 4, 1, M_6328.d[21].get());
        self.f_zr_617_4((x_6331 - 2.0), (y_6332 - 2.0), 6, 3, M_6328.d[21].get());
        self.f_zr_617_4((x_6331 - 1.0), (y_6332 + 1.0), 4, 1, M_6328.d[21].get());
        self.f_zr_617_4(x_6331, (y_6332 + 2.0), 2, 1, M_6328.d[21].get());
        self.f_zr_617_4((x_6331 - 1.0), (y_6332 - 2.0), 1, 2, M_6328.d[22].get());
        i_6333 = 0;;
        'l1: while (i_6333 < 6) {
            self.f_zs_616_2(i64f(m::round(((x_6331 + 0.6) + (((0.9 * m::sin(((u_6329 * 1.6) - ((i_6333 as f64) * 0.7)))) * (i_6333 as f64)) / 6.0)))), ((y_6332 + 3.0) + (i_6333 as f64)), M_6328.d[23].get());
            i_6333 = i_6333 + 1;
        }
    }

    fn f_poplar_931(&self, M_5975: &R<S26>, x_5976: i64, by_5977: i64, h_5978: i64, w_5979: f64, m_5980: f64, ln_5981: f64, sd_5982: i64) {
        let mut j_5983: i64 = 0;
        let mut u_5984: f64 = f64::NAN;
        let mut a_5985: i64 = 0;
        let mut b_5986: i64 = 0;
        j_5983 = 0;;
        'l1: while (j_5983 < h_5978) {
            u_5984 = ((j_5983 as f64) / (h_5978 as f64));;
            a_5985 = i64f(m::round((((w_5979 * m::sin((m::min(1.0, ((u_5984 * 1.25) + 0.08)) * 2.2))) * 0.8) + (self.f_hsh_84_0((((j_5983 as f64) * 3.1) + (sd_5982 as f64))) * 1.1))));;
            b_5986 = i64f(m::round((((w_5979 * m::sin((m::min(1.0, ((u_5984 * 1.25) + 0.08)) * 2.2))) * 0.8) + (self.f_hsh_84_0((((j_5983 as f64) * 5.7) + (sd_5982 as f64))) * 1.1))));;
            self.f_zr_617_3((i64f(m::round(((x_5976 as f64) + ((ln_5981 * (1.0 - u_5984)) * (1.0 - u_5984))))) - a_5985), ((by_5977 - h_5978) + j_5983), ((a_5985 + b_5986) + 1), 1, m_5980);
            j_5983 = j_5983 + 1;
        }
        self.f_zr_617_3(x_5976, by_5977, 1, 3, m_5980);
    }

    fn f_tat_935_0(&self, s_6033: f64) -> [f64; 6] {
        let mut s_2_9168: f64 = f64::NAN;
        s_2_9168 = (((s_6033 % 179.0) + 179.0) % 179.0);;
        return self.g_TRK_5775.get((self.g_TRK_5775.len() - 1).min(i64f(m::floor((s_2_9168 * 2.0)))));
    }

    fn f_ROT_932_0(&self, rows_5987: &Arr<Sym>, pal_5988: &R<S22>, x_5989: f64, y_5990: f64, a_5991: f64, px_5992: f64, py_5993: i64, sc_5994: f64, len_5995: f64, flip_5996: i64) {
        let mut h_5997: i64 = 0;
        let mut w_5998: i64 = 0;
        let mut co_5999: f64 = f64::NAN;
        let mut si_6000: f64 = f64::NAN;
        let mut r_6001: i64 = 0;
        let mut x0_6002: i64 = 0;
        let mut y0_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut j_6005: i64 = 0;
        let mut u_6006: f64 = f64::NAN;
        let mut v_6007: f64 = f64::NAN;
        let mut dx_6008: f64 = f64::NAN;
        let mut dy_6009: f64 = f64::NAN;
        let mut ch_6010: Sym = Sym(0);
        let mut m_6011: f64 = f64::NAN;
        let mut u_2_9162: i64 = 0;
        let mut v_2_9164: i64 = 0;
        h_5997 = rows_5987.len();
        w_5998 = self.st.len(rows_5987.get(0));
        co_5999 = m::cos(a_5991);
        si_6000 = m::sin(a_5991);
        r_6001 = i64f(m::ceil((m::sqrt((((w_5998 * w_5998) + (h_5997 * h_5997)) as f64)) * sc_5994)));
        x0_6002 = i64f(m::floor((x_5989 - (r_6001 as f64))));
        y0_6003 = i64f(m::floor((y_5990 - (r_6001 as f64))));
        j_6005 = y0_6003;;
        'l1: while ((j_6005 as f64) <= (y_5990 + (r_6001 as f64))) {
            i_6004 = x0_6002;;
            'l2: while ((i_6004 as f64) <= (x_5989 + (r_6001 as f64))) {
                'c2: {
                    dx_6008 = ((i_6004 as f64) - x_5989);;
                    dy_6009 = ((j_6005 as f64) - y_5990);;
                    u_6006 = (((dx_6008 * co_5999) + (dy_6009 * si_6000)) / (sc_5994 * len_5995));;
                    v_6007 = (((dy_6009 * co_5999) - (dx_6008 * si_6000)) / sc_5994);;
                    if (flip_5996 != 0) {
                        u_6006 = (-u_6006);;
                    }
                    u_2_9162 = i64f(m::floor(((u_6006 + px_5992) + 0.5)));;
                    v_2_9164 = i64f(m::floor(((v_6007 + (py_5993 as f64)) + 0.5)));;
                    if ((((u_2_9162 < 0) || (v_2_9164 < 0)) || (u_2_9162 >= w_5998)) || (v_2_9164 >= h_5997)) {
                        break 'c2;
                    }
                    ch_6010 = self.st.char_at(rows_5987.get(v_2_9164), (u_2_9162 as f64));;
                    if (ch_6010 == Sym(48)) {
                        break 'c2;
                    }
                    m_6011 = pal_5988.dg(ch_6010);;
                    if !m_6011.is_nan() {
                        self.f_zs_616_0(i_6004, j_6005, m_6011);
                    }
                }
                i_6004 = i_6004 + 1;
            }
            j_6005 = j_6005 + 1;
        }
    }

    fn f_ROT_932_1(&self, rows_5987: &Arr<Sym>, pal_5988: &R<S22>, x_5989: f64, y_5990: f64, a_5991: f64, px_5992: i64, py_5993: i64, sc_5994: f64, len_5995: f64, flip_5996: i64) {
        let mut h_5997: i64 = 0;
        let mut w_5998: i64 = 0;
        let mut co_5999: f64 = f64::NAN;
        let mut si_6000: f64 = f64::NAN;
        let mut r_6001: i64 = 0;
        let mut x0_6002: i64 = 0;
        let mut y0_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut j_6005: i64 = 0;
        let mut u_6006: f64 = f64::NAN;
        let mut v_6007: f64 = f64::NAN;
        let mut dx_6008: f64 = f64::NAN;
        let mut dy_6009: f64 = f64::NAN;
        let mut ch_6010: Sym = Sym(0);
        let mut m_6011: f64 = f64::NAN;
        let mut u_2_9162: i64 = 0;
        let mut v_2_9164: i64 = 0;
        h_5997 = rows_5987.len();
        w_5998 = self.st.len(rows_5987.get(0));
        co_5999 = m::cos(a_5991);
        si_6000 = m::sin(a_5991);
        r_6001 = i64f(m::ceil((m::sqrt((((w_5998 * w_5998) + (h_5997 * h_5997)) as f64)) * sc_5994)));
        x0_6002 = i64f(m::floor((x_5989 - (r_6001 as f64))));
        y0_6003 = i64f(m::floor((y_5990 - (r_6001 as f64))));
        j_6005 = y0_6003;;
        'l1: while ((j_6005 as f64) <= (y_5990 + (r_6001 as f64))) {
            i_6004 = x0_6002;;
            'l2: while ((i_6004 as f64) <= (x_5989 + (r_6001 as f64))) {
                'c2: {
                    dx_6008 = ((i_6004 as f64) - x_5989);;
                    dy_6009 = ((j_6005 as f64) - y_5990);;
                    u_6006 = (((dx_6008 * co_5999) + (dy_6009 * si_6000)) / (sc_5994 * len_5995));;
                    v_6007 = (((dy_6009 * co_5999) - (dx_6008 * si_6000)) / sc_5994);;
                    if (flip_5996 != 0) {
                        u_6006 = (-u_6006);;
                    }
                    u_2_9162 = i64f(m::floor(((u_6006 + (px_5992 as f64)) + 0.5)));;
                    v_2_9164 = i64f(m::floor(((v_6007 + (py_5993 as f64)) + 0.5)));;
                    if ((((u_2_9162 < 0) || (v_2_9164 < 0)) || (u_2_9162 >= w_5998)) || (v_2_9164 >= h_5997)) {
                        break 'c2;
                    }
                    ch_6010 = self.st.char_at(rows_5987.get(v_2_9164), (u_2_9162 as f64));;
                    if (ch_6010 == Sym(48)) {
                        break 'c2;
                    }
                    m_6011 = pal_5988.dg(ch_6010);;
                    if !m_6011.is_nan() {
                        self.f_zs_616_0(i_6004, j_6005, m_6011);
                    }
                }
                i_6004 = i_6004 + 1;
            }
            j_6005 = j_6005 + 1;
        }
    }

    fn f_TRAIN_939(&self, k_6045: &R<S12>, S_6046: &R<S8>, M_6047: &R<S26>) {
        let mut dt_6048: f64 = f64::NAN;
        let mut i_6049: i64 = 0;
        let mut p_6050: [f64; 6] = <[f64; 6]>::u();
        let mut s_6051: f64 = f64::NAN;
        let mut v_6052: f64 = f64::NAN;
        let mut y_6053: f64 = f64::NAN;
        let mut vt_6054: f64 = f64::NAN;
        let mut run_6055: f64 = f64::NAN;
        let mut d_6056: f64 = f64::NAN;
        let mut back_6057: f64 = f64::NAN;
        let mut P_6058: R<S22> = <R<S22>>::u();
        let mut front_6059: f64 = f64::NAN;
        let mut sp_6060: Sym = Sym(0);
        let mut up_6061: bool = false;
        let mut p_2_9181: [f64; 6] = <[f64; 6]>::u();
        let mut s_2_9182: f64 = f64::NAN;
        let mut d_3_9184: [f64; 6] = <[f64; 6]>::u();
        let mut d_4_9185: f64 = f64::NAN;
        let mut v_2_9190: i64 = 0;
        dt_6048 = k_6045.dt_.get();
        run_6055 = self.g_RUNT_5744.getf(S_6046.wi_.get());
        p_6050 = self.f_tat_935_0(S_6046.tp_.get());;
        y_6053 = p_6050[1];;
        s_6051 = S_6046.tp_.get();;
        if (s_6051 < ((73 - 4) as f64)) {
            vt_6054 = (7.5 + (2.0 * S_6046.P_.r().get(5)));;
            if (s_6051 < 5.0) {
                vt_6054 = 7.0;;
            }
        } else {
            if (s_6051 < ((162 - 6) as f64)) {
                vt_6054 = (m::sqrt((46.0 + (((2 * 25) as f64) * m::max(0.0, (y_6053 - 15.4))))) * (1.0 - (0.25 * S_6046.P_.r().get(3))));;
            } else {
                vt_6054 = 13.0;;
            }
        }
        if ((tr(run_6055) && S_6046.thl_.get()) && (S_6046.G_.r().get(8) > 0.25)) {
            run_6055 = 0.0;;
        }
        up_6061 = (!tr(run_6055) && ((S_6046.wi_.get() == 8.0) || S_6046.thl_.get()));;
        if tr(run_6055) {
            S_6046.thl_.set(false);;
        }
        if up_6061 {
            S_6046.tpk_.set(false);;
            if ((s_6051 > ((54 - 16) as f64)) && (s_6051 < ((73 - 12) as f64))) {
                S_6046.thl_.set(true);;
                vt_6054 = (if (s_6051 < 54.0) { m::min(vt_6054, m::sqrt((((2 * 3) as f64) * (54.0 - s_6051)))) } else { 0.0 });;
                if (((54.0 - s_6051) < 0.15) && (54.0 > s_6051)) {
                    vt_6054 = 0.0;;
                }
            }
        } else {
            if (((s_6051 > ((162 - 60) as f64)) && (s_6051 <= 162.0)) && (!tr(run_6055) || S_6046.tpk_.get())) {
                d_6056 = (162.0 - s_6051);;
                vt_6054 = m::min(vt_6054, (m::sqrt((((2 * 26) as f64) * d_6056)) + 0.02));;
                if (d_6056 < 0.15) {
                    vt_6054 = 0.0;;
                    S_6046.tv_.set(0.0);;
                }
                S_6046.tpk_.set(!tr(run_6055));;
            }
        }
        if (((s_6051 < ((73 - 4) as f64)) && (s_6051 > 3.0)) || (s_6051 >= (162.0 - 0.2))) {
            {  let t0 = self.f_ap_922_1(S_6046.tv_.get(), vt_6054, (dt_6048 * ((if up_6061 { 6 } else { (if (S_6046.tv_.get() < vt_6054) { 9 } else { 26 }) }) as f64))); S_6046.tv_.set(t0); };
        } else {
            {  let t1 = (if (S_6046.tv_.get() < vt_6054) { self.f_ap_922_1(S_6046.tv_.get(), vt_6054, (dt_6048 * 60.0)) } else { self.f_ap_922_1(S_6046.tv_.get(), vt_6054, (dt_6048 * 90.0)) }); S_6046.tv_.set(t1); };
        }
        {  let t2 = S_6046.tp_.get(); let t3 = (t2 + (S_6046.tv_.get() * dt_6048)); S_6046.tp_.set(t3);  };
        if (S_6046.tp_.get() >= 179.0) {
            {  let t4 = S_6046.tp_.get(); let t5 = (t4 - 179.0); S_6046.tp_.set(t5);  };
        }
        if ((S_6046.tp_.get() > ((170 + 3) as f64)) || (S_6046.tp_.get() < 4.0)) {
            S_6046.plow_.set((S_6046.P_.r().get(3) > 0.25));;
        }
        s_2_9182 = S_6046.tp_.get();;
        if ((s_2_9182 < ((73 - 6) as f64)) && (s_2_9182 > 6.0)) {
            s_2_9182 = (((i64f(m::floor((s_2_9182 * 0.7))) as f64) / 0.7) + (self.f_smooth01_150(((s_2_9182 * 0.7) % 1.0), 0.35, 1.0) / 0.7));;
        }
        S_6046.car_.set({ let t6 = S_6046.car_.get(); if t6.some() { t6 } else { Arr::<[f64; 6]>::of(vec![]) } });;
        i_6049 = 0;;
        'l1: while (i_6049 < 4) {
            p_2_9181 = self.f_tat_935_0(s_2_9182);;
            front_6059 = p_2_9181[5];;
            sp_6060 = (if tr(front_6059) { Sym(104) } else { Sym(100) });;
            back_6057 = p_2_9181[4];;
            P_6058 = S_6046.cpal_.r().get(((if tr(front_6059) { 4 } else { 0 }) + i_6049));;
            d_3_9184 = self.f_tat_935_0((s_2_9182 + 1.0));;
            v_6052 = (d_3_9184[0] - p_2_9181[0]);;
            v_2_9190 = (if tr(front_6059) { 1 } else { 0 });;
            if ((!tr(front_6059) && (s_2_9182 > 170.0)) && (p_2_9181[3] < 0.62)) {
                v_2_9190 = 0;;
            }
            self.f_ROT_932_0(&(if (i_6049 != 0) { self.g_WAGON_5784.clone() } else { self.g_LOCO_5783.clone() }), &P_6058, p_2_9181[0], p_2_9181[1], (-(p_2_9181[2])), (if (i_6049 != 0) { 5.0 } else { 5.5 }), 6, back_6057, p_2_9181[3], v_2_9190);
            if (!(i_6049 != 0) && S_6046.plow_.get()) {
                d_4_9185 = (p_2_9181[3] * back_6057);;
                self.f_ROT_932_1(&self.g_PLOWR_5785, &P_6058, (p_2_9181[0] + (((((if (v_2_9190 != 0) { (-1) } else { 1 }) * 6) as f64) * d_4_9185) * m::cos(p_2_9181[2]))), (p_2_9181[1] - (((((if (v_2_9190 != 0) { (-1) } else { 1 }) * 6) as f64) * d_4_9185) * m::sin(p_2_9181[2]))), (-(p_2_9181[2])), 0, 5, back_6057, p_2_9181[3], v_2_9190);
            }
            S_6046.car_.r().set(i_6049, p_2_9181);;
            s_2_9182 = (s_2_9182 - (((if (i_6049 != 0) { 11.6 } else { 12.0 }) * back_6057) * (0.35 + (0.65 * p_2_9181[3]))));;
            i_6049 = i_6049 + 1;
        }
    }

    fn f_zl_621_1(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8369: i64 = 0;
        th_2_8369 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = (((th_2_8369 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8369 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_3(x_4183, y_4184, th_2_8369, th_2_8369, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zs_616_3(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8355: i64 = 0;
        let mut y_2_8356: i64 = 0;
        x_2_8355 = i64f(m::floor(x_4141));;
        y_2_8356 = i64f(m::floor(y_4142));;
        if ((((x_2_8355 < 0) || (y_2_8356 < 0)) || (x_2_8355 >= 128)) || (y_2_8356 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8356 * 136) + x_2_8355) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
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

    fn f_ROT_932_2(&self, rows_5987: &Arr<Sym>, pal_5988: &R<S23>, x_5989: i64, y_5990: i64, a_5991: f64, px_5992: i64, py_5993: i64, sc_5994: i64, len_5995: i64, flip_5996: bool) {
        let mut h_5997: i64 = 0;
        let mut w_5998: i64 = 0;
        let mut co_5999: f64 = f64::NAN;
        let mut si_6000: f64 = f64::NAN;
        let mut r_6001: i64 = 0;
        let mut x0_6002: i64 = 0;
        let mut y0_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut j_6005: i64 = 0;
        let mut u_6006: f64 = f64::NAN;
        let mut v_6007: f64 = f64::NAN;
        let mut dx_6008: i64 = 0;
        let mut dy_6009: i64 = 0;
        let mut ch_6010: Sym = Sym(0);
        let mut m_6011: f64 = f64::NAN;
        let mut u_2_9162: i64 = 0;
        let mut v_2_9164: i64 = 0;
        h_5997 = rows_5987.len();
        w_5998 = self.st.len(rows_5987.get(0));
        co_5999 = m::cos(a_5991);
        si_6000 = m::sin(a_5991);
        r_6001 = i64f(m::ceil((m::sqrt((((w_5998 * w_5998) + (h_5997 * h_5997)) as f64)) * (sc_5994 as f64))));
        x0_6002 = (x_5989 - r_6001);
        y0_6003 = (y_5990 - r_6001);
        j_6005 = y0_6003;;
        'l1: while (j_6005 <= (y_5990 + r_6001)) {
            i_6004 = x0_6002;;
            'l2: while (i_6004 <= (x_5989 + r_6001)) {
                'c2: {
                    dx_6008 = (i_6004 - x_5989);;
                    dy_6009 = (j_6005 - y_5990);;
                    u_6006 = ((((dx_6008 as f64) * co_5999) + ((dy_6009 as f64) * si_6000)) / ((sc_5994 * len_5995) as f64));;
                    v_6007 = ((((dy_6009 as f64) * co_5999) - ((dx_6008 as f64) * si_6000)) / (sc_5994 as f64));;
                    if flip_5996 {
                        u_6006 = (-u_6006);;
                    }
                    u_2_9162 = i64f(m::floor(((u_6006 + (px_5992 as f64)) + 0.5)));;
                    v_2_9164 = i64f(m::floor(((v_6007 + (py_5993 as f64)) + 0.5)));;
                    if ((((u_2_9162 < 0) || (v_2_9164 < 0)) || (u_2_9162 >= w_5998)) || (v_2_9164 >= h_5997)) {
                        break 'c2;
                    }
                    ch_6010 = self.st.char_at(rows_5987.get(v_2_9164), (u_2_9162 as f64));;
                    if (ch_6010 == Sym(48)) {
                        break 'c2;
                    }
                    m_6011 = pal_5988.dg(ch_6010);;
                    if !m_6011.is_nan() {
                        self.f_zs_616_0(i_6004, j_6005, m_6011);
                    }
                }
                i_6004 = i_6004 + 1;
            }
            j_6005 = j_6005 + 1;
        }
    }

    fn f_WHEEL_987(&self, S_6299: &R<S8>, M_6300: &R<S26>) {
        let mut i_6301: i64 = 0;
        let mut x_6302: i64 = 0;
        let mut y_6303: i64 = 0;
        let mut a_6304: f64 = f64::NAN;
        let mut d_6305: f64 = f64::NAN;
        let mut s_6306: f64 = f64::NAN;
        let mut c_6307: f64 = f64::NAN;
        let mut y_3_9355: f64 = f64::NAN;
        let mut x_3_9357: f64 = f64::NAN;
        let mut i_2_9359: i64 = 0;
        let mut i_3_9360: i64 = 0;
        let mut i_4_9361: i64 = 0;
        a_6304 = S_6299.wa_.get();
        if !self.g_RING_5807.get().some() {
            self.g_RING_5807.set(Arr::<f64>::of(vec![]));;
            y_6303 = (-26);;
            'l1: while (y_6303 <= 26) {
                x_6302 = (-26);;
                'l2: while (x_6302 <= 26) {
                    d_6305 = m::sqrt((((x_6302 * x_6302) + (y_6303 * y_6303)) as f64));;
                    if ((d_6305 <= (25.0 + 0.7)) && (d_6305 > ((25 - 1) as f64))) {
                        let _ = { let t0 = self.g_RING_5807.get(); t0.push((x_6302 as f64)); t0.push((y_6303 as f64)); t0.push(0.0); t0.len() };
                    } else {
                        if ((d_6305 <= ((25 - 1) as f64)) && (d_6305 > ((25 - 2) as f64))) {
                            let _ = { let t1 = self.g_RING_5807.get(); t1.push((x_6302 as f64)); t1.push((y_6303 as f64)); t1.push(1.0); t1.len() };
                        } else {
                            if ((d_6305 <= 14.5) && (d_6305 > 13.5)) {
                                let _ = { let t2 = self.g_RING_5807.get(); t2.push((x_6302 as f64)); t2.push((y_6303 as f64)); t2.push(2.0); t2.len() };
                            }
                        }
                    }
                    x_6302 = x_6302 + 1;
                }
                y_6303 = y_6303 + 1;
            }
        }
        i_6301 = 0;;
        'l3: while (i_6301 < 8) {
            s_6306 = m::sin((a_6304 + ((i_6301 as f64) * 0.7853981633974483)));;
            c_6307 = m::cos((a_6304 + ((i_6301 as f64) * 0.7853981633974483)));;
            self.f_zl_621_1((91.0 + (s_6306 * 3.0)), (21.0 + (c_6307 * 3.0)), (91.0 + (s_6306 * 25.0)), (21.0 + (c_6307 * 25.0)), M_6300.d[25].get(), 1);
            i_6301 = i_6301 + 1;
        }
        i_2_9359 = 0;;
        'l4: while (i_2_9359 < self.g_RING_5807.r().len()) {
            self.f_zs_616_3((91.0 + self.g_RING_5807.r().get(i_2_9359)), (21.0 + self.g_RING_5807.r().get((i_2_9359 + 1))), (if (self.g_RING_5807.r().get((i_2_9359 + 2)) == 0.0) { M_6300.d[26].get() } else { (if (self.g_RING_5807.r().get((i_2_9359 + 2)) == 1.0) { M_6300.d[27].get() } else { M_6300.d[25].get() }) }));
            i_2_9359 = (i_2_9359 + 3);;
        }
        i_3_9360 = 0;;
        'l5: while (i_3_9360 < 8) {
            self.f_zr_617_3((i64f(m::round((91.0 + (14.0 * m::sin((a_6304 + ((i_3_9360 as f64) * 0.7853981633974483))))))) - 1), (i64f(m::round((21.0 + (14.0 * m::cos((a_6304 + ((i_3_9360 as f64) * 0.7853981633974483))))))) - 1), 3, 3, M_6300.d[27].get()); self.f_zr_617_3((i64f(m::round((91.0 + (22.6 * m::sin((a_6304 + ((i_3_9360 as f64) * 0.7853981633974483))))))) - 1), (i64f(m::round((21.0 + (22.6 * m::cos((a_6304 + ((i_3_9360 as f64) * 0.7853981633974483))))))) - 1), 3, 3, M_6300.d[27].get());
            i_3_9360 = i_3_9360 + 1;
        }
        self.f_ze_618_1(91, 21, 3.8, 3.8, M_6300.d[28].get());
        self.f_ze_618_1(91, 21, 1.7, 1.7, M_6300.d[29].get());
        self.f_zs_616_0(i64f(m::round((91.0 + (2.8 * m::sin(a_6304))))), i64f(m::round((21.0 + (2.8 * m::cos(a_6304))))), M_6300.d[30].get());
        i_4_9361 = 0;;
        'l6: while (i_4_9361 < 8) {
            'c6: {
                x_3_9357 = (91.0 + (25.0 * m::sin((a_6304 + ((i_4_9361 as f64) * 0.7853981633974483)))));;
                y_3_9355 = (21.0 + (25.0 * m::cos((a_6304 + ((i_4_9361 as f64) * 0.7853981633974483)))));;
                if (y_3_9355 < -9.0) {
                    break 'c6;
                }
                self.f_ROT_932_2(&self.g_GOND_5808, &S_6299.gpal_.r().get(i_4_9361), i64f(m::round(x_3_9357)), i64f(m::round(y_3_9355)), (if (m::abs(S_6299.gsw_.r().get(i_4_9361)) < 0.045) { 0.0 } else { (-(S_6299.gsw_.r().get(i_4_9361))) }), 5, 0, 1, 1, false);
            }
            i_4_9361 = i_4_9361 + 1;
        }
    }

    fn f_CAROUSEL_986(&self, S_6275: &R<S8>, M_6276: &R<S26>) {
        let mut i_6277: i64 = 0;
        let mut j_6278: i64 = 0;
        let mut q_6279: f64 = f64::NAN;
        let mut c_6280: i64 = 0;
        let mut w_6281: i64 = 0;
        let mut x_6282: i64 = 0;
        let mut y_6283: i64 = 0;
        let mut n_6284: i64 = 0;
        let mut f_6285: bool = false;
        let mut s_6286: Arr<Sym> = <Arr<Sym>>::u();
        let mut a_6287: f64 = f64::NAN;
        let mut d_6288: f64 = f64::NAN;
        let mut ch_6289: Sym = Sym(0);
        let mut xx_6290: i64 = 0;
        let mut ix_6291: i64 = 0;
        let mut r0_6292: f64 = f64::NAN;
        let mut u_6293: f64 = f64::NAN;
        let mut an_6294: f64 = f64::NAN;
        let mut sn_6295: f64 = f64::NAN;
        let mut co_6296: f64 = f64::NAN;
        let mut P_6297: R<S24> = <R<S24>>::u();
        let mut last_6298: i64 = 0;
        let mut n_2_9321: i64 = 0;
        let mut n_4_9323: i64 = 0;
        let mut y_2_9324: i64 = 0;
        let mut y_4_9326: i64 = 0;
        let mut x_3_9328: i64 = 0;
        let mut x_4_9329: i64 = 0;
        let mut x_5_9330: f64 = f64::NAN;
        let mut x_6_9331: i64 = 0;
        let mut i_2_9332: i64 = 0;
        let mut u_3_9334: f64 = f64::NAN;
        let mut u_4_9335: i64 = 0;
        let mut j_2_9336: i64 = 0;
        let mut q_3_9340: f64 = f64::NAN;
        let mut w_2_9347: i64 = 0;
        let mut w_4_9349: f64 = f64::NAN;
        let mut c_2_9350: i64 = 0;
        a_6287 = S_6275.ca_.get();
        last_6298 = (-1);
        if (S_6275.cv_.get() > 0.02) {
            n_6284 = i64f(m::round((14.0 * S_6275.cv_.get())));;
            y_6283 = 0;;
            'l1: while (y_6283 < n_6284) {
                x_6282 = 14;;
                'l2: while (x_6282 < 45) {
                    self.f_zs_616_0(x_6282, (37 + y_6283), (if ((x_6282 % 6) < 3) { M_6276.d[31].get() } else { M_6276.d[32].get() }));
                    x_6282 = x_6282 + 1;
                }
                y_6283 = y_6283 + 1;
            }
            n_2_9321 = i64f(m::round((15.0 * S_6275.cv_.get())));;
            y_2_9324 = 0;;
            'l3: while (y_2_9324 < n_2_9321) {
                self.f_zr_617_3(13, (36 + y_2_9324), 3, 1, (if ((y_2_9324 % 5) != 0) { M_6276.d[33].get() } else { M_6276.d[34].get() }));
                self.f_zr_617_3(43, (36 + y_2_9324), 3, 1, (if ((y_2_9324 % 5) != 0) { M_6276.d[33].get() } else { M_6276.d[34].get() }));
                y_2_9324 = y_2_9324 + 1;
            }
        }
        self.f_zr_617_3((29 - 4), 36, 9, 15, M_6276.d[35].get());
        i_6277 = 0;;
        'l4: while (i_6277 < 6) {
            u_6293 = m::sin(((a_6287 + (((i_6277 as f64) * 6.283185307179586) / 6.0)) + 0.5));;
            if (m::cos(((a_6287 + (((i_6277 as f64) * 6.283185307179586) / 6.0)) + 0.5)) > 0.15) {
                x_3_9328 = i64f(m::round((29.0 + (3.6 * u_6293))));;
                self.f_zr_617_3((x_3_9328 - 1), 39, 2, 7, M_6276.d[36].get());
                self.f_zr_617_3((x_3_9328 - 1), 47, 2, 1, M_6276.d[37].get());
            }
            i_6277 = i_6277 + 1;
        }
        self.f_zr_617_3((29 - 4), 37, 9, 1, M_6276.d[37].get());
        self.f_zr_617_3((29 - 5), 50, 11, 1, M_6276.d[37].get());
        j_6278 = 0;;
        'l5: while (j_6278 < 5) {
            ix_6291 = (-1);;
            d_6288 = -9.0;;
            i_2_9332 = 0;;
            'l6: while (i_2_9332 < 5) {
                q_6279 = m::cos((a_6287 + ((i_2_9332 as f64) * 1.2566370614359172)));;
                if ((((j_6278 == 0) || (q_6279 > r0_6292)) || ((q_6279 == r0_6292) && (i_2_9332 > last_6298))) && ((ix_6291 < 0) || (q_6279 < d_6288))) {
                    ix_6291 = i_2_9332;;
                    d_6288 = q_6279;;
                }
                i_2_9332 = i_2_9332 + 1;
            }
            if (ix_6291 < 0) {
                break 'l5;
            }
            r0_6292 = d_6288;;
            last_6298 = ix_6291;;
            an_6294 = (a_6287 + ((ix_6291 as f64) * 1.2566370614359172));;
            sn_6295 = m::sin(an_6294);;
            co_6296 = m::cos(an_6294);;
            f_6285 = (co_6296 < 0.0);;
            s_6286 = self.g_BEAST_5756.get(ix_6291);;
            P_6297 = S_6275.hpal_.r().get(ix_6291);;
            w_6281 = i64f(m::round((13.0 * m::sqrt(m::max(0.05, (1.0 - (sn_6295 * sn_6295)))))));;
            w_2_9347 = 4.max((if f_6285 { 10 } else { 13 }).min(w_6281));;
            x_4_9329 = i64f(m::round((29.0 + (11.5 * sn_6295))));;
            y_4_9326 = (i64f(m::round(((40.4 + (0.8 * co_6296)) + (2.1 * m::sin(((a_6287 * 3.0) + ((ix_6291 as f64) * 2.5))))))) - (if f_6285 { 1 } else { 0 }));;
            q_3_9340 = (if f_6285 { 2.99 } else { 3.42 });;
            c_6280 = 0;;
            'l7: while (c_6280 < 4) {
                self.g_DD_4030.r().setf(M_6276.dg(self.st.cat(self.st.cat(Sym(122), self.st.num((ix_6291 as f64))), self.st.num((c_6280 as f64)))), q_3_9340);;
                c_6280 = c_6280 + 1;
            }
            if f_6285 {
                self.f_zr_617_3(x_4_9329, 37, 1, 14, M_6276.d[38].get());
            } else {
                self.f_zr_617_3(x_4_9329, 37, 1, 14, M_6276.d[39].get());
            }
            n_4_9323 = 0;;
            'l8: while (n_4_9323 < s_6286.len()) {
                xx_6290 = 0;;
                'l9: while (xx_6290 < w_2_9347) {
                    'c9: {
                        c_2_9350 = i64f(m::floor(((((xx_6290 as f64) + 0.5) / (w_2_9347 as f64)) * 13.0)));;
                        ch_6289 = self.st.char_at(s_6286.get(n_4_9323), ((if f_6285 { (12 - c_2_9350) } else { c_2_9350 }) as f64));;
                        if (ch_6289 == Sym(48)) {
                            break 'c9;
                        }
                        if (f_6285 && (n_4_9323 == 6)) {
                            break 'c9;
                        }
                        if (f_6285 && (ch_6289 == Sym(54))) {
                            ch_6289 = Sym(52);;
                        }
                        self.f_zs_616_0(((x_4_9329 - (i32i(w_2_9347) >> (1 & 31))) + xx_6290), ((y_4_9326 + n_4_9323) - (if (f_6285 && (n_4_9323 > 6)) { 1 } else { 0 })), P_6297.dg(ch_6289));
                    }
                    xx_6290 = xx_6290 + 1;
                }
                n_4_9323 = n_4_9323 + 1;
            }
            self.f_zr_617_3(x_4_9329, 37, 1, 1.max(((y_4_9326 + 2) - 37)), (if f_6285 { M_6276.d[38].get() } else { M_6276.d[39].get() }));
            j_6278 = j_6278 + 1;
        }
        j_2_9336 = 0;;
        'l10: while (j_2_9336 < self.g_RFW_5789.len()) {
            w_4_9349 = self.g_RFW_5789.get(j_2_9336);;
            x_5_9330 = (-w_4_9349);;
            'l11: while (x_5_9330 <= w_4_9349) {
                u_3_9334 = (self.g_ASN_5791.r().get((i64f(m::round(((x_5_9330 / (w_4_9349 + 0.4)) * 17.0))) + 17)) - a_6287);;
                self.f_zs_616_1((29.0 + x_5_9330), (20 + j_2_9336), (if ((i32i(i64f(m::floor((((u_3_9334 * 12.0) / 6.283185307179586) + 600.0)))) & i32i(1)) != 0) { M_6276.d[40].get() } else { M_6276.d[41].get() }));
                x_5_9330 = x_5_9330 + 1.0;
            }
            j_2_9336 = j_2_9336 + 1;
        }
        self.f_zr_617_3((29 - 17), 35, 35, 1, M_6276.d[42].get());
        x_6_9331 = (-17);;
        'l12: while (x_6_9331 <= 17) {
            u_4_9335 = i64f(m::floor(((((self.g_ASN_5791.r().get((x_6_9331 + 17)) - a_6287) * 24.0) / 6.283185307179586) + 600.0)));;
            self.f_zs_616_0((29 + x_6_9331), 36, (if ((i32i(u_4_9335) & i32i(1)) != 0) { M_6276.d[43].get() } else { M_6276.d[42].get() }));
            if ((i32i(u_4_9335) & i32i(1)) != 0) {
                self.f_zs_616_0((29 + x_6_9331), 37, M_6276.d[43].get());
            }
            x_6_9331 = x_6_9331 + 1;
        }
        self.f_zr_617_3(29, 17, 1, 3, M_6276.d[44].get());
        self.f_zr_617_3((29 - 1), 18, 3, 1, M_6276.d[44].get());
    }

    fn f_CARTX_988(&self, S_6308: &R<S8>, M_6309: &R<S26>, T_6310: f64) {
        let mut x_6311: i64 = 0;
        let mut y_6312: i64 = 0;
        let mut i_6313: i64 = 0;
        let mut u_6314: f64 = f64::NAN;
        x_6311 = 50;;
        'l1: while (x_6311 < 58) {
            y_6312 = ((48 + (if (self.f_hsh_84_0(((x_6311 as f64) * 2.3)) > 0.5) { 1 } else { 0 })) - (if ((x_6311 > 51) && (x_6311 < 56)) { 1 } else { 0 }));;
            'l2: while (y_6312 < 50) {
                self.f_zs_616_0(x_6311, y_6312, (if (self.f_hsh_84_0((((x_6311 as f64) * 1.9) + ((y_6312 as f64) * 3.7))) > 0.4) { M_6309.d[45].get() } else { M_6309.d[46].get() }));
                y_6312 = y_6312 + 1;
            }
            x_6311 = x_6311 + 1;
        }
        i_6313 = 0;;
        'l3: while (i_6313 < 4) {
            u_6314 = (((T_6310 * 1.1) + ((i_6313 as f64) * 0.29)) % 1.0);;
            self.f_zs_616_2((51 + (((i_6313 * 5) + (i64f(m::floor(((T_6310 * 1.1) + ((i_6313 as f64) * 0.29)))) * 3)) % 6)), (48.0 - ((7.0 * u_6314) * (1.0 - u_6314))), (if ((i32i(i_6313) & i32i(1)) != 0) { M_6309.d[46].get() } else { M_6309.d[45].get() }));
            i_6313 = i_6313 + 1;
        }
    }

    fn f_fpt_989(&self, S_6315: &R<S8>, n_6316: i64, u_6317: f64) -> [f64; 2] {
        let mut f_6318: [f64; 6] = <[f64; 6]>::u();
        let mut w_6319: f64 = f64::NAN;
        let mut s_6320: f64 = f64::NAN;
        f_6318 = self.g_FST_5811.get(n_6316);
        w_6319 = (((S_6315.gst_.get() * (0.7 + (2.4 * self.f_GU_983_0(&S_6315, (f_6318[0] + 8.0))))) * m::sin((((S_6315.T_.get() * 2.1) + (n_6316 as f64)) + u_6317))) * 0.5);
        s_6320 = ((4.0 * u_6317) * (1.0 - u_6317));
        return [((f_6318[0] + ((f_6318[2] - f_6318[0]) * u_6317)) + (s_6320 * w_6319)), ((f_6318[1] + ((f_6318[3] - f_6318[1]) * u_6317)) + (s_6320 * (f_6318[4] - (m::abs(w_6319) * 0.5))))];
    }

    fn f_ROT_932_3(&self, rows_5987: &Arr<Sym>, pal_5988: &R<S44>, x_5989: i64, y_5990: i64, a_5991: f64, px_5992: i64, py_5993: i64, sc_5994: i64, len_5995: i64, flip_5996: bool) {
        let mut h_5997: i64 = 0;
        let mut w_5998: i64 = 0;
        let mut co_5999: f64 = f64::NAN;
        let mut si_6000: f64 = f64::NAN;
        let mut r_6001: i64 = 0;
        let mut x0_6002: i64 = 0;
        let mut y0_6003: i64 = 0;
        let mut i_6004: i64 = 0;
        let mut j_6005: i64 = 0;
        let mut u_6006: f64 = f64::NAN;
        let mut v_6007: f64 = f64::NAN;
        let mut dx_6008: i64 = 0;
        let mut dy_6009: i64 = 0;
        let mut ch_6010: Sym = Sym(0);
        let mut m_6011: f64 = f64::NAN;
        let mut u_2_9162: i64 = 0;
        let mut v_2_9164: i64 = 0;
        h_5997 = rows_5987.len();
        w_5998 = self.st.len(rows_5987.get(0));
        co_5999 = m::cos(a_5991);
        si_6000 = m::sin(a_5991);
        r_6001 = i64f(m::ceil((m::sqrt((((w_5998 * w_5998) + (h_5997 * h_5997)) as f64)) * (sc_5994 as f64))));
        x0_6002 = (x_5989 - r_6001);
        y0_6003 = (y_5990 - r_6001);
        j_6005 = y0_6003;;
        'l1: while (j_6005 <= (y_5990 + r_6001)) {
            i_6004 = x0_6002;;
            'l2: while (i_6004 <= (x_5989 + r_6001)) {
                'c2: {
                    dx_6008 = (i_6004 - x_5989);;
                    dy_6009 = (j_6005 - y_5990);;
                    u_6006 = ((((dx_6008 as f64) * co_5999) + ((dy_6009 as f64) * si_6000)) / ((sc_5994 * len_5995) as f64));;
                    v_6007 = ((((dy_6009 as f64) * co_5999) - ((dx_6008 as f64) * si_6000)) / (sc_5994 as f64));;
                    if flip_5996 {
                        u_6006 = (-u_6006);;
                    }
                    u_2_9162 = i64f(m::floor(((u_6006 + (px_5992 as f64)) + 0.5)));;
                    v_2_9164 = i64f(m::floor(((v_6007 + (py_5993 as f64)) + 0.5)));;
                    if ((((u_2_9162 < 0) || (v_2_9164 < 0)) || (u_2_9162 >= w_5998)) || (v_2_9164 >= h_5997)) {
                        break 'c2;
                    }
                    ch_6010 = self.st.char_at(rows_5987.get(v_2_9164), (u_2_9162 as f64));;
                    if (ch_6010 == Sym(48)) {
                        break 'c2;
                    }
                    m_6011 = pal_5988.dg(ch_6010);;
                    if !m_6011.is_nan() {
                        self.f_zs_616_0(i_6004, j_6005, m_6011);
                    }
                }
                i_6004 = i_6004 + 1;
            }
            j_6005 = j_6005 + 1;
        }
    }

    fn f_STRINGS_990(&self, S_6321: &R<S8>, M_6322: &R<S26>) {
        let mut n_6323: i64 = 0;
        let mut i_6324: i64 = 0;
        let mut p_6325: [f64; 2] = <[f64; 2]>::u();
        let mut q_6326: [f64; 2] = <[f64; 2]>::u();
        let mut i_2_9367: i64 = 0;
        let mut p_3_9370: [f64; 2] = <[f64; 2]>::u();
        n_6323 = 1;;
        'l1: while (n_6323 < 2) {
            q_6326 = <[f64; 2]>::u();;
            i_6324 = 0;;
            'l2: while (i_6324 <= 10) {
                p_6325 = self.f_fpt_989(&S_6321, n_6323, ((i_6324 as f64) / 10.0));;
                if q_6326.some() {
                    self.f_zl_621_1(q_6326[0], q_6326[1], p_6325[0], p_6325[1], M_6322.d[47].get(), 1);
                }
                q_6326 = p_6325;;
                i_6324 = i_6324 + 1;
            }
            i_2_9367 = 0;;
            'l3: while ((i_2_9367 as f64) < self.g_FST_5811.at(n_6323)[5]) {
                p_3_9370 = self.f_fpt_989(&S_6321, n_6323, (((i_2_9367 as f64) + 0.5) / self.g_FST_5811.at(n_6323)[5]));;
                self.f_zr_617_4((p_3_9370[0] - 0.5), (p_3_9370[1] + 1.0), 2, 2, M_6322.d[48].get());
                i_2_9367 = i_2_9367 + 1;
            }
            n_6323 = n_6323 + 1;
        }
        self.f_zs_616_0(66, 38, M_6322.d[49].get());
        self.f_ROT_932_3(&self.g_LAMPR_5813, &{ let t0: f64 = M_6322.d[49].get(); let t1: f64 = M_6322.d[14].get(); R::new(S44 { d: [Cell::new(t0), Cell::new(t1)], x: Default::default() }) }, 66, 38, (if (m::abs(S_6321.lsw_.get()) < 0.06) { 0.0 } else { (-S_6321.lsw_.get()) }), 2, 0, 1, 1, false);
    }

    fn f_SAW_993(&self, u_6340: f64) -> f64 {
        let mut u_2_9373: f64 = f64::NAN;
        u_2_9373 = (u_6340 - (i64f(m::floor(u_6340)) as f64));;
        return (if (u_2_9373 < 0.72) { m::pow((u_2_9373 / 0.72), 1.7) } else { (1.0 - ((u_2_9373 - 0.72) / 0.28)) });
    }

    fn f_RISE_992(&self, S_6334: &R<S8>, M_6335: &R<S26>) {
        let mut x_6336: i64 = 0;
        let mut y_6337: i64 = 0;
        let mut b_6338: f64 = f64::NAN;
        let mut w_6339: f64 = f64::NAN;
        w_6339 = ((S_6334.P_.r().get(4) * 1.6) + (S_6334.P_.r().get(5) * 0.3));
        {  let t0 = self.f_ap_922_1(S_6334.wtl_.get(), ((3.2 * S_6334.P_.r().get(8)) + (1.6 * S_6334.P_.r().get(4))), (S_6334.k_.r().dt_.get() * 0.4)); S_6334.wtl_.set(t0); };
        if (S_6334.wtl_.get() < 0.2) {
            return;
        }
        x_6336 = 58;;
        'l1: while (x_6336 < 128) {
            b_6338 = ((((61.4 - S_6334.wtl_.get()) - ((0.max((72 - x_6336)) as f64) * (-0.22))) + (0.3 * m::sin((((x_6336 as f64) * 0.3) + S_6334.T_.get())))) - (w_6339 * (self.f_SAW_993((((x_6336 as f64) + (S_6334.T_.get() * -8.0)) / 17.0)) - 0.3)));;
            y_6337 = i64f(m::round(b_6338));;
            'l2: while (y_6337 < 64) {
                self.f_zs_616_0(x_6336, y_6337, M_6335.d[15].get());
                y_6337 = y_6337 + 1;
            }
            x_6336 = x_6336 + 1;
        }
    }

    fn f_FAIR__995(&self, k_6350: &R<S12>, S_6351: &R<S8>, M_6352: &R<S26>) {
        let mut Q_6353: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6354: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6355: f64 = f64::NAN;
        let mut pg_6356: f64 = f64::NAN;
        let mut i_6357: i64 = 0;
        let mut q_6358: i64 = 0;
        let mut off_6359: bool = false;
        let mut ln_6360: f64 = f64::NAN;
        Q_6353 = S_6351.W_.get();
        w3_6354 = k_6350.w3_.get();
        dt_6355 = k_6350.dt_.get();
        pg_6356 = S_6351.wi_.get();
        off_6359 = false;
        self.g_EDGE__5818.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5819.clone());;
        let _ = self.f_hour_924(&S_6351, w3_6354);
        i_6357 = 0;;
        'l1: while (i_6357 < 12) {
            q_6358 = (if ((i_6357 as f64) == pg_6356) { 1 } else { 0 });;
            { let t0 = S_6351.Ld_.get(); let t1 = i_6357; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6358 as f64) - S_6351.Ld_.r().get(i_6357)), ((-dt_6355) / 12.0), (dt_6355 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6351.P_.get(); let t5 = i_6357; let t6 = self.f_smooth01_150(S_6351.Ld_.r().get(i_6357), 0.28, 1.0); t4.set(t5, t6); };
            { let t7 = S_6351.Gd_.get(); let t8 = i_6357; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6358 as f64) - S_6351.Gd_.r().get(i_6357)), ((-dt_6355) / 18.0), (dt_6355 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6351.G_.get(); let t12 = i_6357; let t13 = self.f_smooth01_150(S_6351.Gd_.r().get(i_6357), 0.3, 1.0); t11.set(t12, t13); };
            i_6357 = i_6357 + 1;
        }
        S_6351.sno_.set((S_6351.G_.r().get(3) + (0.5 * S_6351.G_.r().get(10))));;
        k_6350.sa_.set(0.001);;
        {  let t14 = self.f_clamp_2_0(((k_6350.wf_.get() - 0.32) * 2.6), 0, 1); S_6351.wd_.set(t14); };
        {  let t15 = self.f_ap_922_0(S_6351.cv_.get(), (if ((pg_6356 == 4.0) || (pg_6356 == 8.0)) { 1 } else { 0 }), (dt_6355 / 4.0)); S_6351.cv_.set(t15); };
        self.f_RIDES_985(&S_6351, dt_6355);
        self.f_DISC_994(&S_6351, w3_6354, dt_6355);
        self.f_RAYS_981(&S_6351, &M_6352, w3_6354[1]);
        if !off_6359 {
            self.f_SKY_982(&S_6351, &M_6352, &Q_6353, S_6351.T_.get());
        }
        self.f_BALLOON_991(&S_6351, &M_6352);
        ln_6360 = ((m::sin((S_6351.wv_.get() * 0.5)) * (0.3 + (S_6351.wd_.get() * 1.4))) + (S_6351.wd_.get() * 2.6));;
        self.f_poplar_931(&M_6352, 12, 51, 20, 2.6, M_6352.d[24].get(), (ln_6360 * 0.9), 1);
        self.f_poplar_931(&M_6352, 114, 50, 16, 2.6, M_6352.d[24].get(), (ln_6360 * 0.7), 3);
        self.f_TRAIN_939(&k_6350, &S_6351, &M_6352);
        self.f_WHEEL_987(&S_6351, &M_6352);
        self.f_CAROUSEL_986(&S_6351, &M_6352);
        self.f_CARTX_988(&S_6351, &M_6352, S_6351.T_.get());
        self.f_STRINGS_990(&S_6351, &M_6352);
        self.f_RISE_992(&S_6351, &M_6352);
    }

    fn f_anon_972(&self, k_6182: &R<S12>, S_6183: &R<S8>, M_6184: &R<S26>) {
        self.f_FAIR__995(&k_6182, &S_6183, &M_6184);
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
        let mut cx_2_8505: i64 = 0;
        let mut cy_2_8506: i64 = 0;
        let mut col_2_8507: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8510: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8505 = i64f(m::round(cx_4487));;
        cy_2_8506 = i64f(m::round(cy_4488));;
        col_2_8507 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8506 - r_4489));
        y1_4493 = 63.min((cy_2_8506 + r_4489));
        x0_4494 = 0.max((cx_2_8505 - r_4489));
        x1_4495 = 127.min((cx_2_8505 + r_4489));
        R_4496 = (col_2_8507.get(0) * a_4490);
        G_4497 = (col_2_8507.get(1) * a_4490);
        Q_4498 = (col_2_8507.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8505) * (x_4499 - cx_2_8505)) + ((y_4500 - cy_2_8506) * (y_4500 - cy_2_8506)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8510 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8510))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8510))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8510))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_997(&self, M_6361: &R<S26>) {
        self.g_SKYM_5822.r().setif(M_6361.d[0].get(), 1);;
    }

    fn f_anon_998(&self, M_6361: &R<S26>) {
        self.g_SKYM_5822.r().setif(M_6361.d[1].get(), 1);;
    }

    fn f_anon_999(&self, M_6361: &R<S26>) {
        self.g_SKYM_5822.r().setif(M_6361.d[2].get(), 1);;
    }

    fn f_anon_1000(&self, M_6361: &R<S26>) {
        self.g_SKYM_5822.r().setif(M_6361.d[3].get(), 1);;
    }

    fn f_anon_1001(&self, M_6361: &R<S26>) {
        self.g_SKYM_5822.r().setif(M_6361.d[4].get(), 1);;
    }

    fn f_anon_1002(&self, M_6361: &R<S26>) {
        self.g_GND_5826.r().setif(M_6361.d[5].get(), 1);;
    }

    fn f_anon_1003(&self, M_6361: &R<S26>) {
        self.g_GND_5826.r().setif(M_6361.d[6].get(), 1);;
    }

    fn f_anon_1004(&self, M_6361: &R<S26>) {
        self.g_GND_5826.r().setif(M_6361.d[7].get(), 1);;
    }

    fn f_anon_1005(&self, M_6361: &R<S26>) {
        self.g_GND_5826.r().setif(M_6361.d[8].get(), 1);;
    }

    fn f_TABLES_996(&self, M_6361: &R<S26>) {
        let mut q_6362: Sym = Sym(0);
        let mut x_6363: i64 = 0;
        let mut y_6364: i64 = 0;
        let mut c_6365: Arr<f64> = <Arr<f64>>::u();
        let mut i_6366: i64 = 0;
        let mut d_6367: f64 = f64::NAN;
        let mut d_2_9380: f64 = f64::NAN;
        let mut d_3_9381: f64 = f64::NAN;
        self.g_SKYM_5822.set(Ta::<u8>::new(256.0));;
        self.g_CAP_5823.set(Ta::<u8>::new(256.0));;
        self.g_GND_5826.set(Ta::<u8>::new(256.0));;
        self.g_PER_5825.set(Ta::<u8>::new(256.0));;
        self.g_LITC_5824.set(Ta::<f32>::new(768.0));;
        self.f_anon_997(&M_6361); self.f_anon_998(&M_6361); self.f_anon_999(&M_6361); self.f_anon_1000(&M_6361); self.f_anon_1001(&M_6361);
        self.f_anon_1002(&M_6361); self.f_anon_1003(&M_6361); self.f_anon_1004(&M_6361); self.f_anon_1005(&M_6361);
        self.g_GND_5826.r().setif(M_6361.d[9].get(), 2);;
        self.g_GND_5826.r().setif(M_6361.d[10].get(), 3);;
        { let t3 = self.g_GND_5826.get(); let t4 = M_6361.d[11].get(); let t5 = { let t0 = self.g_GND_5826.get(); let t1 = M_6361.d[12].get(); let t2 = 4; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); };
        let t6 = M_6361.clone();
        'l1: for k_ in t6.ord.keys(&[Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307)]) {
            let on_ = match k_ { _ => !t6.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6362 = k_;
                if self.g_PAP_5752.dg(q_6362).some() {
                    self.g_CAP_5823.r().setif(M_6361.dg(q_6362), (if re_test("^(rf\\d|rv1|rim|rm2|spk|aw\\d|leg|lg2|t\\d|dk3|pop2?|vil|fin|pl2|hub|hrf|hsl|trl|tr1|tg1|tf|cwh|lmp|fsb|k\\d.|k9y.)$", &self.st.str(q_6362)) { 1 } else { 0 }));;
                    c_6365 = self.f_C_1(&{ let t7 = self.g_HUE_5762.dg(q_6362); if t7.some() { t7 } else { Arr::of(vec![128.0, 128.0, 128.0]) } });;
                    self.g_LITC_5824.r().setf((M_6361.dg(q_6362) * 3.0), m::min(255.0, ((c_6365.get(0) * 1.02) + 8.0)));;
                    self.g_LITC_5824.r().setf(((M_6361.dg(q_6362) * 3.0) + 1.0), (c_6365.get(1) * 0.9));;
                    self.g_LITC_5824.r().setf(((M_6361.dg(q_6362) * 3.0) + 2.0), (c_6365.get(2) * 0.76));;
                    self.g_PER_5825.r().setif(M_6361.dg(q_6362), (if re_test("^(rim|rm2|spk|leg|lg2|tf|tfd)$", &self.st.str(q_6362)) { 3 } else { (if re_test("^k", &self.st.str(q_6362)) { 1 } else { (if re_test("^(h..|hsl|hsd|gold|cun|cnv|cnw|dk\\d|pob|pof|dr\\d|cvf|cvg|rf\\d|rv1|rv2|fin|spk|rim|rm2|leg|lg2|hub|hu\\d|plt|pl2|gba|hng|pst|ps2|psf|fst|fsb|bln|cr.|cg.|cw.|cpt|aw\\d|x\\d.|t\\d|v\\d|k\\d.*|tf|tfd|tr\\d|tg\\d)$", &self.st.str(q_6362)) { 2 } else { 0 }) }) }));;
                }
        }
        self.g_LMX_5827.set(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(((128 * 64) as f64)), Ta::<f32>::new(((128 * 64) as f64)), Ta::<f32>::new(((128 * 64) as f64))]));;
        y_6364 = 0;;
        'l2: while (y_6364 < 64) {
            x_6363 = 0;;
            'l3: while (x_6363 < 128) {
                i_6366 = ((y_6364 * 128) + x_6363);;
                d_6367 = m::sqrt(((((x_6363 - 91) * (x_6363 - 91)) + ((y_6364 - 21) * (y_6364 - 21))) as f64));;
                { let t8 = (self.g_LMX_5827.r().get(0)); let t9 = i_6366; let t10 = (if (d_6367 < 28.0) { 0.95 } else { self.f_clamp_2_0((0.95 - ((d_6367 - 28.0) / 26.0)), 0, 1) }); t8.set(t9, t10); };
                d_2_9380 = m::sqrt(((((x_6363 - 29) * (x_6363 - 29)) as f64) + ((((y_6364 - 40) * (y_6364 - 40)) as f64) * 1.2)));;
                { let t11 = (self.g_LMX_5827.r().get(1)); let t12 = i_6366; let t13 = self.f_clamp_2_0((1.12 - (m::max(0.0, (d_2_9380 - 8.0)) / 34.0)), 0, 1); t11.set(t12, t13); };
                d_3_9381 = m::sqrt(((((x_6363 - 57) * (x_6363 - 57)) + ((y_6364 - 44) * (y_6364 - 44))) as f64));;
                { let t14 = (self.g_LMX_5827.r().get(2)); let t15 = i_6366; let t16 = m::max(self.f_clamp_2_0((1.12 - (m::max(0.0, (d_3_9381 - 6.0)) / 22.0)), 0, 1), self.f_clamp_2_0((1.1 - (m::sqrt(((((x_6363 - 4) * (x_6363 - 4)) as f64) + ((((y_6364 - 38) * (y_6364 - 38)) as f64) * 0.4))) / 22.0)), 0, 1)); t14.set(t15, t16); };
                x_6363 = x_6363 + 1;
            }
            y_6364 = y_6364 + 1;
        }
    }

    fn f_MIX3_926(&self, f_5956: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_5957: &R<S8>, w3_5958: [f64; 3]) -> Arr<f64> {
        let mut i_5959: i64 = 0;
        let mut h_5960: i64 = 0;
        let mut r_5961: [f64; 3] = <[f64; 3]>::u();
        let mut c_5962: Arr<f64> = <Arr<f64>>::u();
        let mut s_5963: f64 = f64::NAN;
        let mut w_5964: f64 = f64::NAN;
        r_5961 = [0.1, 0.1, 0.1];
        s_5963 = 1e-7;
        i_5959 = 0;;
        'l1: while (i_5959 < 12) {
            if (S_5957.W_.r().get(i_5959) > 0.02) {
                h_5960 = 0;;
                'l2: while (h_5960 < 3) {
                    'c2: {
                        w_5964 = (S_5957.W_.r().get(i_5959) * vg(&w3_5958, h_5960));;
                        if (w_5964 < 0.01) {
                            break 'c2;
                        }
                        c_5962 = (f_5956.f())(self, (i_5959 as f64), (h_5960 as f64));;
                        {  let t0 = r_5961[0]; let t1 = (t0 + (c_5962.get(0) * w_5964)); r_5961[0] = t1;  };
                        {  let t2 = r_5961[1]; let t3 = (t2 + (c_5962.get(1) * w_5964)); r_5961[1] = t3;  };
                        {  let t4 = r_5961[2]; let t5 = (t4 + (c_5962.get(2) * w_5964)); r_5961[2] = t5;  };
                        s_5963 = (s_5963 + w_5964);;
                    }
                    h_5960 = h_5960 + 1;
                }
            }
            i_5959 = i_5959 + 1;
        }
        return Arr::<f64>::of(vec![(r_5961[0] / s_5963), (r_5961[1] / s_5963), (r_5961[2] / s_5963)]);
    }

    fn f_SCOL_929(&self, k_5970: Sym, S_5971: &R<S8>, w3_5972: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_926(&{ let k_5970 = k_5970.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5973: f64 = a0_; let mut h_5974: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_5973))).atf(h_5974).dg(k_5970));
 } }); FnV::of(r_) }, &S_5971, w3_5972);
    }

    fn f_inZone_140(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7425: i64 = 0;
        let mut y_2_7426: i64 = 0;
        x_2_7425 = x_1314;;
        y_2_7426 = y_1315;;
        return (((((x_2_7425 >= 0) && (y_2_7426 >= 0)) && (x_2_7425 < 128)) && (y_2_7426 < 64)) && (l_g_ZONE_130.geti(((y_2_7426 * 128) + x_2_7425)) == 1));
    }

    fn f_blend_925_0(&self, o_5953: i64, c_5954: [f64; 3], a_5955: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5953; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5954[0] - (l_g_fb_5.geti(o_5953) as f64)) * a_5955)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5953 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5954[1] - (l_g_fb_5.geti((o_5953 + 1)) as f64)) * a_5955)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5953 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5954[2] - (l_g_fb_5.geti((o_5953 + 2)) as f64)) * a_5955)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_1016(&self, S_6446: &R<S8>, a_6447: f64) {
        let mut i_6448: i64 = 0;
        let mut r_6449: RngF = <RngF>::u();
        let mut x_6450: i64 = 0;
        let mut y_6451: i64 = 0;
        let mut b_6452: f64 = f64::NAN;
        r_6449 = RngF::of(47.0);
        i_6448 = 0;;
        'l1: while (i_6448 < 80) {
            'c1: {
                x_6450 = i64f(m::floor((r_6449.clone().next() * 128.0)));;
                y_6451 = i64f(m::floor((r_6449.clone().next() * 40.0)));;
                b_6452 = r_6449.clone().next();;
                if (self.f_inZone_140(x_6450, y_6451) && (b_6452 < 0.55)) {
                    break 'c1;
                }
                if (((x_6450 - 54).abs() < 9) && ((y_6451 - 23).abs() < 9)) {
                    break 'c1;
                }
                if !(self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6450, y_6451))) != 0) {
                    break 'c1;
                }
                self.f_blend_925_0((((y_6451 * 128) + x_6450) * 3), self.g_STC_5834, ((a_6447 * (0.4 + (0.5 * b_6452))) * (0.8 + (0.2 * m::sin(((S_6446.T_.get() * 0.7) + (b_6452 * 40.0)))))));
                if ((((b_6452 > 0.93) && !self.f_inZone_140(x_6450, y_6451)) && (x_6450 < 126)) && (self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_6450 + 1), y_6451))) != 0)) {
                    self.f_blend_925_0(((((y_6451 * 128) + x_6450) + 1) * 3), self.g_STC_5834, (a_6447 * 0.5));
                }
            }
            i_6448 = i_6448 + 1;
        }
    }

    fn f_blend_925_1(&self, o_5953: i64, c_5954: &Arr<f64>, a_5955: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5953; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5954.get(0) - (l_g_fb_5.geti(o_5953) as f64)) * a_5955)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5953 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5954.get(1) - (l_g_fb_5.geti((o_5953 + 1)) as f64)) * a_5955)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5953 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5954.get(2) - (l_g_fb_5.geti((o_5953 + 2)) as f64)) * a_5955)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_1013_0(&self, c_6418: &Arr<f64>, a_6419: f64, x0_6420: i64, y0_6421: i64, rx_6422: i64, ry_6423: i64) {
        let mut x_6424: i64 = 0;
        let mut y_6425: i64 = 0;
        let mut u_6426: f64 = f64::NAN;
        let mut o_6427: i64 = 0;
        y_6425 = 4;;
        'l1: while (y_6425 < 47) {
            x_6424 = 0;; o_6427 = ((y_6425 * 128) * 3);;
            'l2: while (x_6424 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6424, y_6425))) > 0.3) {
                        break 'c2;
                    }
                    u_6426 = (1.0 - m::sqrt((((((x_6424 - x0_6420) * (x_6424 - x0_6420)) as f64) / ((rx_6422 * rx_6422) as f64)) + ((((y_6425 - y0_6421) * (y_6425 - y0_6421)) as f64) / ((ry_6423 * ry_6423) as f64)))));;
                    if (u_6426 > 0.0) {
                        self.f_blend_925_1(o_6427, &c_6418, (a_6419 * m::min(1.0, (u_6426 * 1.4))));
                    }
                }
                x_6424 = x_6424 + 1; o_6427 = (o_6427 + 3);;
            }
            y_6425 = y_6425 + 1;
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

    fn f_make_595(&self, c_3777: &R<S49>) -> R<S25> {
        let mut f_3778: R<S25> = <R<S25>>::u();
        f_3778 = R::new(S25 { m_: JC::new(<R<S50>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(309)) { 1.0 } else { (if (c_3777.size_.get() == Sym(310)) { 0.66 } else { (if (c_3777.size_.get() == Sym(311)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8184: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8184 = (K_3783 - 1);;
        'l2: while (i_2_8184 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8184) * ((i_2_8184 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8184);;
            o_3795.set(i_2_8184, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8184 = i_2_8184 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(312) } };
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
        let mut j_2_8168: i64 = 0;
        let mut f_2_8169: f64 = f64::NAN;
        let mut g_2_8170: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8169 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8170 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8168 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8169)) + (l_g_NZ_3703.get((a_3745 + j_2_8168)) * f_2_8169)) * (1.0 - g_2_8170)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8169)) + (l_g_NZ_3703.get((b_3746 + j_2_8168)) * f_2_8169)) * g_2_8170));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S25>) {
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
        let mut y_2_8187: i64 = 0;
        let mut y_3_8188: i64 = 0;
        let mut y_4_8189: i64 = 0;
        let mut y_5_8190: i64 = 0;
        let mut y_6_8191: i64 = 0;
        let mut x_3_8193: i64 = 0;
        let mut x_4_8194: i64 = 0;
        let mut x_5_8195: i64 = 0;
        let mut d_3_8197: f64 = f64::NAN;
        let mut c_3_8199: i64 = 0;
        let mut c_4_8200: i64 = 0;
        let mut c_5_8201: i64 = 0;
        let mut b_3_8203: f64 = f64::NAN;
        let mut a_3_8205: f64 = f64::NAN;
        let mut a_4_8206: f64 = f64::NAN;
        let mut i_3_8208: i64 = 0;
        let mut i_4_8209: i64 = 0;
        let mut i_5_8210: i64 = 0;
        let mut p_3_8212: i64 = 0;
        let mut p_4_8213: f64 = f64::NAN;
        let mut j_3_8215: i64 = 0;
        let mut j_4_8216: i64 = 0;
        let mut q_3_8218: i64 = 0;
        let mut q_4_8219: f64 = f64::NAN;
        let mut g_3_8221: i64 = 0;
        let mut g_4_8222: f64 = f64::NAN;
        let mut g_5_8223: f64 = f64::NAN;
        let mut g_6_8224: f64 = f64::NAN;
        let mut g_7_8225: f64 = f64::NAN;
        let mut g_8_8226: f64 = f64::NAN;
        let mut e_3_8228: f64 = f64::NAN;
        let mut e_4_8229: R<S51> = <R<S51>>::u();
        let mut hi_3_8232: f64 = f64::NAN;
        let mut lo_3_8234: f64 = f64::NAN;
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
                g_3_8221 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8221, (a_3813 / d_3816));;
                    H_3822.set(g_3_8221, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8221, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8228 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8228 > 1.01) {
            i_3_8208 = 0;;
            'l5: while (i_3_8208 < A_3821.len()) {
                { let t0 = i_3_8208; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8208) - 0.45) * e_3_8228)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8208; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8208) - 0.4) * e_3_8228)), 0, 1); U_3823.set(t2, t3); };
                i_3_8208 = i_3_8208 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S50 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S51>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8193 = 0;;
        'l6: while (x_3_8193 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8193; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8193; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8187 = 0;;
            'l7: while (y_2_8187 < h_3806) {
                if (A_3821.get(((((y_2_8187 + 1) * s_3807) + x_3_8193) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8193) < 0) {
                        m_3824.ty_.r().seti(x_3_8193, y_2_8187);;
                    }
                    m_3824.by_.r().seti(x_3_8193, y_2_8187);;
                }
                y_2_8187 = y_2_8187 + 1;
            }
            x_3_8193 = x_3_8193 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S51>>::of(vec![]));;
        i_4_8209 = 0;;
        'l8: while (i_4_8209 < 2) {
            c_3_8199 = 0;; y_3_8188 = 1;;
            'l9: while (y_3_8188 <= h_3806) {
                if (A_3821.get(((y_3_8188 * s_3807) + (if (i_4_8209 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8199 = c_3_8199 + 1;
                }
                y_3_8188 = y_3_8188 + 1;
            }
            q_3_8218 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8209; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8199 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8199 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8229 = R::new(S51 { p_: JC::new(Ta::<i32>::new(((q_3_8218 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8218 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8218 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8218 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8229.clone());
            d_3_8197 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8209 * 40) as f64));;
            x_4_8194 = 0;;
            'l10: while (x_4_8194 < q_3_8218) {
                u_3802 = (((x_4_8194 as f64) + 0.5) / (q_3_8218 as f64));;
                j_3_8215 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8194 as f64) * 1.35)))));;
                if (i_4_8209 != 0) {
                    j_3_8215 = ((w_3805 - 1) - j_3_8215);;
                }
                g_4_8222 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8205 = self.f_cl_590_1((m::pow(g_4_8222, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8194 as f64) * 0.17) / sx_3803) + d_3_8197), 3.0) * 2.0) + self.f_nz_591(((((x_4_8194 as f64) * 0.45) / sx_3803) + d_3_8197), 9.0))))), 0.05, 1);;
                a_4_8206 = (1.0 - ((1.0 - a_3_8205) * m::min(1.0, ((x_4_8194 as f64) / 3.0))));;
                b_3_8203 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8194 as f64) * 0.09) / sx_3803) + d_3_8197), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8189 = (h_3806 - 1);;
                'l11: while (y_4_8189 >= 0) {
                    if (A_3821.get(((((y_4_8189 + 1) * s_3807) + j_3_8215) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8189 as f64);;
                        }
                        lo_3826 = (y_4_8189 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8189 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8189 = y_4_8189 - 1;
                }
                if ((x_4_8194 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8194 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8229.m_.r().set(x_4_8194, (0.85 * m::min(1.0, (((x_4_8194 + 1) as f64) / 4.0))));;
                y_5_8190 = 0;;
                'l12: while (y_5_8190 < h_3806) {
                    'c12: {
                        g_5_8223 = (b_3_8203 + ((((y_5_8190 as f64) + 0.5) - b_3_8203) / (if ((y_5_8190 as f64) < b_3_8203) { a_4_8206 } else { (0.2 + (0.8 * a_4_8206)) })));;
                        p_3_8212 = i64f(m::floor(g_5_8223));;
                        if (((p_3_8212 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8212 > (-5))) {
                            p_3_8212 = 0;;
                        }
                        c_4_8200 = ((y_5_8190 * q_3_8218) + x_4_8194);;
                        if ((p_3_8212 < 0) || (p_3_8212 >= h_3806)) {
                            e_4_8229.k_.r().seti(c_4_8200, 0);;
                            break 'c12;
                        }
                        e_4_8229.p_.r().seti(c_4_8200, ((p_3_8212 * w_3805) + j_3_8215));;
                        g_6_8224 = ((0.5 + (self.f_nz_591((((((x_4_8194 as f64) * 0.1) / sx_3803) + ((y_5_8190 as f64) * 0.05)) + d_3_8197), ((((y_5_8190 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8194 as f64) * 0.31) / sx_3803) + d_3_8197), ((((y_5_8190 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8229.k_.get(); let t15 = c_4_8200; let t16 = self.f_cl_590_0((((g_6_8224 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8212 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8229.k_.get(); let t18 = c_4_8200; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8194 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8225 = self.f_cl_590_0((((p_3_8212 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8229.v_.get(); let t22 = c_4_8200; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8225)) + (0.4 * self.f_nz_591(((((x_4_8194 as f64) * 0.13) / sx_3803) + d_3_8197), ((((y_5_8190 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8209 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8190 = y_5_8190 + 1;
                }
                x_4_8194 = x_4_8194 + 1;
            }
            i_4_8209 = i_4_8209 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8210 = 0;;
        'l13: while (i_5_8210 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8210)) {
                y_6_8191 = 0;;
                'l14: while (y_6_8191 < h_3806) {
                    'c14: {
                        x_5_8195 = 0;;
                        'l15: while ((x_5_8195 < w_3805) && (A_3821.get((((y_6_8191 + 1) * s_3807) + (if (i_5_8210 != 0) { (w_3805 - x_5_8195) } else { (x_5_8195 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8191 * w_3805) + (if (i_5_8210 != 0) { ((w_3805 - 1) - x_5_8195) } else { x_5_8195 })), 1);;
                            x_5_8195 = x_5_8195 + 1;
                        }
                        if (x_5_8195 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8216 = 0;;
                        'l16: while ((j_4_8216 < 26) && ((x_5_8195 + j_4_8216) < w_3805)) {
                            c_5_8201 = (if (i_5_8210 != 0) { (((w_3805 - 1) - x_5_8195) - j_4_8216) } else { (x_5_8195 + j_4_8216) });;
                            g_8_8226 = ((0.45 + (self.f_nz_591(((((c_5_8201 as f64) * 0.09) / sx_3803) + ((i_5_8210 * 40) as f64)), ((((y_6_8191 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8201 as f64) * 0.3) / sx_3803), ((((y_6_8191 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8191 * w_3805) + c_5_8201); let t26 = m::max(m_3824.F_.r().get(((y_6_8191 * w_3805) + c_5_8201)), (1.0 - self.f_cl_590_0((((j_4_8216 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8226, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8191 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8201 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8191 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8216 = j_4_8216 + 1;
                        }
                    }
                    y_6_8191 = y_6_8191 + 1;
                }
            }
            i_5_8210 = i_5_8210 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8213 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8219 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8213) + (((v3_3801 - 0.5) * q_4_8219) * 0.4)));;
        lo_3_8234 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8232 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8234 = { let a_ = f_3796.rest_.get(); hi_3_8232 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8234, hi_3_8232))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S25>, w_3831: f64, t_3832: f64) -> R<S25> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S50> = <R<S50>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8235: f64 = f64::NAN;
        let mut p_2_8236: i64 = 0;
        let mut p_3_8237: f64 = f64::NAN;
        let mut p_4_8238: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8239: i64 = 0;
        let mut a_3_8240: f64 = f64::NAN;
        let mut u_2_8241: f64 = f64::NAN;
        let mut u_3_8242: f64 = f64::NAN;
        let mut u_4_8243: f64 = f64::NAN;
        let mut i_3_8245: i64 = 0;
        let mut k_3_8247: f64 = f64::NAN;
        let mut k_4_8248: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8235 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8235 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8235) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8235);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8235);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8235 < 0.004)) {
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
        if ((w_2_8235 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8235 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8239 = 0;;
            'l1: while (a_2_8239 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8239 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8236 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8236 > 0) && ((p_2_8236 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8236) - m_3838.ty_.r().geti(p_2_8236)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8239 = a_2_8239 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8237 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8237) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8237) as f64)) + (((m_3838.by_.r().getif(p_3_8237) - m_3838.ty_.r().getif(p_3_8237)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8240 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8238 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8238 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8245 = 0;;
            'l2: while (i_3_8245 < p_4_8238.len()) {
                'c2: {
                    u_2_8241 = (f_3830.ub_.get() - p_4_8238.at(i_3_8245)[0]);;
                    if (u_2_8241 < 0.0) {
                        break 'c2;
                    }
                    u_3_8242 = ((if (u_2_8241 < 0.07) { (u_2_8241 / 0.07) } else { m::exp(((-(u_2_8241 - 0.07)) * 4.2)) }) * p_4_8238.at(i_3_8245)[1]);;
                    if (u_3_8242 >= a_3_8240) {
                        a_3_8240 = u_3_8242;;
                        {  let t16 = ((if (((i_3_8245 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8245) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8245 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8245 = i_3_8245 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8243 = ((f_3830.ub_.get() - p_4_8238.at(1)[0]) - 0.03);;
                k_3_8247 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8243 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8243 < k_3_8247) { 1.0 } else { m::exp(((-(u_4_8243 - k_3_8247)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8248 = (self.f_cl_590_0(((w_2_8235 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8240 < 0.02) { 1e-9 } else { (a_3_8240 * k_4_8248) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8248)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_927(&self, nm_5965: Sym, S_5966: &R<S8>, w3_5967: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_926(&{ let nm_5965 = nm_5965.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5968: f64 = a0_; let mut h_5969: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5759.dg(w_.g_WXN_4055.getf(i_5968))).dg(nm_5965)).getf(h_5969));
 } }); FnV::of(r_) }, &S_5966, w3_5967);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S25>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8265: f64 = f64::NAN;
        let mut u_4_8267: f64 = f64::NAN;
        let mut n_2_8269: i64 = 0;
        let mut n_3_8270: i64 = 0;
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
                n_2_8269 = 0;;
                'l3: while (n_2_8269 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8269), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8269) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8269) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8269) * hw_3877[2])));;
                    n_2_8269 = n_2_8269 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8265 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8265)) + (self.f_lum_601(&b_3886) * u_2_8265)));;
                    n_3_8270 = 0;;
                    'l4: while (n_3_8270 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8270) * (1.0 - u_2_8265)) + (b_3886.get(n_3_8270) * u_2_8265)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8270); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8270))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8270 = n_3_8270 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8267 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8267)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8267)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8267)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S25>, hw_3843: [f64; 3]) {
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
        let mut q_2_8252: f64 = f64::NAN;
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
                    q_2_8252 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8252) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8252 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8252 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8252 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8252) * a_3862) + (H_3849.getf((q_2_8252 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8252 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8252 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8252) * a_3862) + (U_3850.getf((q_2_8252 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8252 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8252 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S25>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S25>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S25>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S25>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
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
        let mut lean_2_8288: f64 = f64::NAN;
        let mut run_2_8289: i64 = 0;
        let mut x_3_8291: i64 = 0;
        let mut k_3_8293: i64 = 0;
        let mut k_4_8294: f64 = f64::NAN;
        let mut k_5_8295: i64 = 0;
        let mut k_6_8296: i64 = 0;
        let mut k_7_8297: i64 = 0;
        let mut y0_3_8299: f64 = f64::NAN;
        let mut g_3_8301: f64 = f64::NAN;
        let mut n_3_8303: f64 = f64::NAN;
        let mut y_3_8306: f64 = f64::NAN;
        let mut y_4_8307: i64 = 0;
        let mut v_3_8309: f64 = f64::NAN;
        let mut v_4_8310: f64 = f64::NAN;
        let mut xx_2_8311: f64 = f64::NAN;
        let mut d_2_8312: i64 = 0;
        let mut i_3_8314: i64 = 0;
        let mut bn_3_8316: i64 = 0;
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
        x_3_8291 = best_3939;;
        k_3_8293 = (x_3_8291 - X_3915);;
        y0_3_8299 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8293) as f64));;
        g_3_8301 = self.f_gnd_603_0(&f_3914, x_3_8291);;
        f_3914.bx_.set((x_3_8291 as f64));;
        f_3914.by_.set(y0_3_8299);;
        n_3_8303 = (g_3_8301 - y0_3_8299);;
        lean_2_8288 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8309 = 0.0;;
        run_2_8289 = 0;;
        xx_3941 = (x_3_8291 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8306 = (y0_3_8299 - 3.0);;
        'l3: while (y_3_8306 < g_3_8301) {
            if ({ let o_ = run_2_8289; run_2_8289 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8291 as f64))) > (3.0 + (n_3_8303 * 0.2))) { (if (xx_3941 > (x_3_8291 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8294 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8309 = (((d_3928 as f64) * (if (k_4_8294 < 0.3) { 0.2 } else { (if (k_4_8294 < 0.65) { 0.5 } else { (if (k_4_8294 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8288);;
                run_2_8289 = (if ((v_3_8309 * v_3_8309) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8309), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8295 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8306, (if (y_3_8306 < y0_3_8299) { (0.35 + (0.2 * ((y_3_8306 - y0_3_8299) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8295 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8295 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8295) {
                    self.f_put_606(bn_3932, y_3_8306, (if (y_3_8306 < y0_3_8299) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8295 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8306, v_3_8309]);
            y_3_8306 = y_3_8306 + 1.0;
        }
        bn_3_8316 = (if (n_3_8303 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8314 = 0;;
        'l5: while (i_3_8314 < bn_3_8316) {
            'c5: {
                k_6_8296 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8314 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8316 as f64))) * n_3_8303))));;
                if (k_6_8296 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8296)[0];;
                by_3934 = S_3937.at(k_6_8296)[1];;
                d_2_8312 = (if ((i_3_8314 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8312 = (-d_2_8312);;
                }
                len_3935 = m::min(((g_3_8301 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8303)))) as f64));;
                v_4_8310 = ((d_2_8312 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8311 = (bx_3933 + (d_2_8312 as f64));;
                y_4_8307 = 1;;
                'l6: while ((y_4_8307 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8311)), (by_3934 + (y_4_8307 as f64)), (0.72 - ((0.5 * (y_4_8307 as f64)) / len_3935)), &f_3914);
                    k_7_8297 = i64f(m::round(xx_2_8311));;
                    xx_2_8311 = (xx_2_8311 + (v_4_8310 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8311)) - k_7_8297)).abs() > 1) && ((y_4_8307 as f64) < len_3935)) {
                        self.f_put_606((k_7_8297 + d_2_8312), (by_3934 + (y_4_8307 as f64)), (0.66 - ((0.5 * (y_4_8307 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8307 = y_4_8307 + 1;
                }
            }
            i_3_8314 = i_3_8314 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S25>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7019: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_7019 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7019; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7019) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7019 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7019 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7019 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7019 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S25>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8324: f64 = f64::NAN;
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
                    q_2_8324 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8324)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8324)), (hb_3965 + ((246.0 - hb_3965) * q_2_8324)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S25>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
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
        let mut e_2_8326: f64 = f64::NAN;
        let mut R_2_8327: f64 = f64::NAN;
        let mut x_3_8330: f64 = f64::NAN;
        let mut x_4_8331: f64 = f64::NAN;
        let mut v_3_8333: f64 = f64::NAN;
        let mut v_4_8334: f64 = f64::NAN;
        let mut v_5_8335: f64 = f64::NAN;
        let mut v_6_8336: f64 = f64::NAN;
        let mut v_7_8337: f64 = f64::NAN;
        let mut v_8_8338: f64 = f64::NAN;
        let mut y_3_8340: f64 = f64::NAN;
        let mut y_4_8341: f64 = f64::NAN;
        let mut E_2_8343: R<S51> = <R<S51>>::u();
        let mut q_2_8344: f64 = f64::NAN;
        let mut p_3_8346: f64 = f64::NAN;
        let mut j_3_8349: f64 = f64::NAN;
        let mut i_3_8353: f64 = f64::NAN;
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
            R_2_8327 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8333 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8327);;
                if (v_3_8333 > 0.0) {
                    v_3_8333 = (v_3_8333 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8333) * v_3_8333)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8340 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8340 < h_3985) && ((y_3_8340 + Y_3987) < f_3974.y1_.get())) && ((y_3_8340 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8340 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8330 = xa_4000;;
            'l4: while (x_3_8330 < xb_4001) {
                'c4: {
                    e_2_8326 = 0.0;;
                    if ((x_3_8330 < 0.0) || (x_3_8330 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8330 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8330 < 0.0) { (((y_3_8340 * L_4006) - 1.0) - x_3_8330) } else { (((y_3_8340 * M_4007) + x_3_8330) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8326 = E_4005.m_.r().getf((if (x_3_8330 < 0.0) { (-1.0 - x_3_8330) } else { (x_3_8330 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8340 * w_3984) + x_3_8330);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8330 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8330));;
                            } else {
                                if (x_3_8330 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8330 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8340 + Y_3987) * bw_3976) + x_3_8330) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8334 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8326 != 0.0) {
                        v_4_8334 = (v_4_8334 + ((E_4005.v_.r().getf(q_3997) - v_4_8334) * e_2_8326));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8330 + 50.0)) * m_3982.gy_.r().getf(y_3_8340));;
                        v_4_8334 = (v_4_8334 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8334))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8335 = ((((i64f(m::floor(((v_4_8334 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8335 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8335 = 7.99;;
                        }
                        k_3996 = (v_5_8335 - ((i32f(v_5_8335) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8335) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8334) | i32i(0));;
                        v_4_8334 = (v_4_8334 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8334 } else { (if (v_4_8334 > 0.68) { ((v_4_8334 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8336 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8336 = (v_6_8336 + ((hz_4010.get(0) - v_6_8336) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8336 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8337 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8337 = (v_7_8337 + ((hz_4010.get(1) - v_7_8337) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8337 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8338 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8338 = (v_8_8338 + ((hz_4010.get(2) - v_8_8338) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8338 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8330 = x_3_8330 + 1.0;
            }
            y_3_8340 = y_3_8340 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8341 = f_3974.y0_.get();;
            'l5: while (y_4_8341 < Y_3987) {
                x_4_8331 = f_3974.x0_.get();;
                'l6: while (x_4_8331 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8346 = (x_4_8331 - (X_3986 as f64));;
                        if ((p_3_8346 < (-L_4006)) || (p_3_8346 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8346 < 0.0) || (p_3_8346 >= w_3984)) {
                            E_2_8343 = m_3982.en_.r().get((if (p_3_8346 < 0.0) { 0 } else { 1 }));;
                            q_2_8344 = (if (p_3_8346 < 0.0) { (-1.0 - p_3_8346) } else { (p_3_8346 - w_3984) });;
                            if ((E_2_8343.k_.r().getf(q_2_8344) * m_3982.a_.r().get(E_2_8343.p_.r().getif(q_2_8344))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8346) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8349 = (((y_4_8341 * bw_3976) + x_4_8331) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8349 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8353 = (((Y_3987 * bw_3976) + x_4_8331) * 3.0);;
                        buf_3975.setif(j_3_8349, buf_3975.getif(i_3_8353));;
                        buf_3975.setif((j_3_8349 + 1.0), buf_3975.getif((i_3_8353 + 1.0)));;
                        buf_3975.setif((j_3_8349 + 2.0), buf_3975.getif((i_3_8353 + 2.0)));;
                    }
                    x_4_8331 = x_4_8331 + 1.0;
                }
                y_4_8341 = y_4_8341 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1040(&self, S_6621: &R<S8>, M_6622: &R<S26>, w3_6623: [f64; 3], T_6624: f64, dt_6625: f64) {
        let l_g_SKYMASK_5884 = self.g_SKYMASK_5884.sl();
        let mut f_6626: R<S25> = <R<S25>>::u();
        let mut x_6627: i64 = 0;
        let mut y_6628: i64 = 0;
        let mut i_6629: i64 = 0;
        let mut j_6630: i64 = 0;
        let mut c_6631: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6626 = { let t0 = S_6621.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S49 { id_: Cell::new(Sym(308)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(0.0), base_: Cell::new(24.0), ground_: Cell::new(36.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([8.0, 62.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(309)) })); S_6621.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6626, self.f_smooth01_150(S_6621.Ld_.r().get(11), 0.0, 0.45), T_6624);
        {  let t2 = (if (S_6621.dfa_.get().is_nan()) { ((if tr(f_6626.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6621.dfa_.get() + ((if tr(f_6626.on_.get()) { (-dt_6625) } else { dt_6625 }) / 1.5)), 0, 1) }); S_6621.dfa_.set(t2); };
        if !tr(f_6626.on_.get()) {
            return;
        }
        y_6628 = 0;; j_6630 = 0;;
        'l1: while (y_6628 < 40) {
            x_6627 = 0;; i_6629 = self.f_pI_615_0(0, y_6628);;
            'l2: while (x_6627 < 128) {
                l_g_SKYMASK_5884.seti(j_6630, self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(i_6629)));;
                x_6627 = x_6627 + 1; i_6629 = i_6629 + 1; j_6630 = j_6630 + 1;
            }
            y_6628 = y_6628 + 1;
        }
        c_6631 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6632: f64 = b0_;         return self.f_PCOL_927(self.st.cat(Sym(313), self.st.num(n_6632)), &S_6621, w3_6623);
 });;
        let _ = c_6631.clone().push(self.f_mix_4(&c_6631.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6626, &self.g_fb_5, 128.0, 64.0, w3_6623, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_929(Sym(117), &S_6621, w3_6623), self.f_SCOL_929(Sym(105), &S_6621, w3_6623)]), &c_6631, &self.g_SKYMASK_5884);
    }

    fn f_L_DISC_1014_0(&self, cx_6428: f64, cy_6429: f64, R_6430: f64, c_6431: &Arr<f64>, h_6432: &Arr<f64>, a_6433: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6434: i64 = 0;
        let mut y_6435: i64 = 0;
        let mut d_6436: f64 = f64::NAN;
        let mut o_6437: i64 = 0;
        let mut q_6438: f64 = f64::NAN;
        let mut cx_2_9403: i64 = 0;
        let mut cy_2_9404: i64 = 0;
        cx_2_9403 = i64f(m::round(cx_6428));;
        cy_2_9404 = i64f(m::round(cy_6429));;
        if (a_6433 < 0.02) {
            return;
        }
        y_6435 = 0.max((cy_2_9404 - 10));;
        'l1: while ((y_6435 <= (cy_2_9404 + 10)) && (y_6435 < 48)) {
            x_6434 = 0.max((cx_2_9403 - 10));;
            'l2: while (x_6434 <= 127.min((cx_2_9403 + 10))) {
                'c2: {
                    d_6436 = m::sqrt(((((x_6434 - cx_2_9403) * (x_6434 - cx_2_9403)) + ((y_6435 - cy_2_9404) * (y_6435 - cy_2_9404))) as f64));;
                    if ((d_6436 > (R_6430 + 3.0)) || !(self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6434, y_6435))) != 0)) {
                        break 'c2;
                    }
                    o_6437 = (((y_6435 * 128) + x_6434) * 3);;
                    if (d_6436 <= (R_6430 + 0.3)) {
                        self.f_blend_925_1(o_6437, &c_6431, a_6433);
                    } else {
                        if (d_6436 <= (R_6430 + 1.8)) {
                            self.f_blend_925_1(o_6437, &h_6432, (a_6433 * 0.7));
                        } else {
                            q_6438 = (1.0 - (0.1 * a_6433));;
                            { let t0 = o_6437; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6438); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6437 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6438); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6437 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6438 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6434 = x_6434 + 1;
            }
            y_6435 = y_6435 + 1;
        }
    }

    fn f_L_DISC_1014_1(&self, cx_6428: i64, cy_6429: f64, R_6430: f64, c_6431: &Arr<f64>, h_6432: &Arr<f64>, a_6433: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6434: i64 = 0;
        let mut y_6435: i64 = 0;
        let mut d_6436: f64 = f64::NAN;
        let mut o_6437: i64 = 0;
        let mut q_6438: f64 = f64::NAN;
        let mut cx_2_9403: i64 = 0;
        let mut cy_2_9404: i64 = 0;
        cx_2_9403 = cx_6428;;
        cy_2_9404 = i64f(m::round(cy_6429));;
        if (a_6433 < 0.02) {
            return;
        }
        y_6435 = 0.max((cy_2_9404 - 10));;
        'l1: while ((y_6435 <= (cy_2_9404 + 10)) && (y_6435 < 48)) {
            x_6434 = 0.max((cx_2_9403 - 10));;
            'l2: while (x_6434 <= 127.min((cx_2_9403 + 10))) {
                'c2: {
                    d_6436 = m::sqrt(((((x_6434 - cx_2_9403) * (x_6434 - cx_2_9403)) + ((y_6435 - cy_2_9404) * (y_6435 - cy_2_9404))) as f64));;
                    if ((d_6436 > (R_6430 + 3.0)) || !(self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6434, y_6435))) != 0)) {
                        break 'c2;
                    }
                    o_6437 = (((y_6435 * 128) + x_6434) * 3);;
                    if (d_6436 <= (R_6430 + 0.3)) {
                        self.f_blend_925_1(o_6437, &c_6431, a_6433);
                    } else {
                        if (d_6436 <= (R_6430 + 1.8)) {
                            self.f_blend_925_1(o_6437, &h_6432, (a_6433 * 0.7));
                        } else {
                            q_6438 = (1.0 - (0.1 * a_6433));;
                            { let t0 = o_6437; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6438); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6437 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6438); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6437 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6438 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6434 = x_6434 + 1;
            }
            y_6435 = y_6435 + 1;
        }
    }

    fn f_pd2_648_0(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_PATCH_1015_0(&self, cx_6439: f64, cy_6440: f64, c_6441: &Arr<f64>, a_6442: f64) {
        let mut x_6443: i64 = 0;
        let mut y_6444: i64 = 0;
        let mut u_6445: f64 = f64::NAN;
        y_6444 = 0;;
        'l1: while (y_6444 < 46) {
            x_6443 = i64f(m::ceil((cx_6439 - 26.0)));;
            'l2: while ((x_6443 as f64) < (cx_6439 + 26.0)) {
                u_6445 = (1.0 - (((((x_6443 as f64) - cx_6439) * ((x_6443 as f64) - cx_6439)) + ((((y_6444 as f64) - cy_6440) * ((y_6444 as f64) - cy_6440)) * 1.6)) / 640.0));;
                if ((u_6445 > 0.0) && (self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6443, y_6444))) != 0)) {
                    self.f_blend_925_1((((y_6444 * 128) + x_6443) * 3), &c_6441, ((a_6442 * u_6445) * u_6445));
                }
                x_6443 = x_6443 + 1;
            }
            y_6444 = y_6444 + 1;
        }
    }

    fn f_FIREW_1054(&self, S_6749: &R<S8>, dk_6750: f64, w1_6751: f64, w2_6752: f64) {
        let mut a_6753: f64 = f64::NAN;
        let mut u_6754: f64 = f64::NAN;
        let mut i_6755: i64 = 0;
        let mut j_6756: i64 = 0;
        let mut n_6757: i64 = 0;
        let mut f_6758: [f64; 5] = <[f64; 5]>::u();
        let mut t_6759: f64 = f64::NAN;
        let mut r_6760: f64 = f64::NAN;
        let mut x_6761: i64 = 0;
        let mut y_6762: f64 = f64::NAN;
        let mut c_6763: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6764: f64 = f64::NAN;
        let mut e_6765: f64 = f64::NAN;
        let mut an_6766: f64 = f64::NAN;
        let mut T_6767: f64 = f64::NAN;
        let mut y_3_9544: f64 = f64::NAN;
        let mut j_3_9546: i64 = 0;
        a_6753 = ((S_6749.P_.r().get(0) + (S_6749.P_.r().get(6) * 0.9)) * (w1_6751 + w2_6752));
        T_6767 = S_6749.T_.get();
        if (a_6753 < 0.05) {
            return;
        }
        u_6754 = ((T_6767 + 13.0) % 24.0);;
        i_6755 = 0;;
        'l1: while (i_6755 < 5) {
            'c1: {
                f_6758 = self.g_FWK_5899.get(i_6755);;
                t_6759 = (u_6754 - f_6758[4]);;
                if ((t_6759 < 0.0) || (t_6759 > 4.2)) {
                    break 'c1;
                }
                c_6763 = self.g_FWC_5900.getf(f_6758[3]);;
                if (t_6759 < 1.0) {
                    y_6762 = (44.0 - ((44.0 - f_6758[1]) * (1.0 - ((1.0 - t_6759) * (1.0 - t_6759)))));;
                    j_6756 = 0;;
                    'l2: while (j_6756 < 5) {
                        self.f_pd2_648_0(f_6758[0], (y_6762 + (j_6756 as f64)), 0.95, &c_6763.get(0), (a_6753 * (0.9 - ((j_6756 as f64) * 0.18))));
                        j_6756 = j_6756 + 1;
                    }
                    break 'c1;
                }
                t_6759 = (t_6759 - 1.0);;
                r_6760 = (f_6758[2] * (1.0 - m::exp(((-t_6759) * 2.4))));;
                e_6765 = (1.0 - self.f_smooth01_150(t_6759, 1.2, 3.2));;
                n_6757 = 17;;
                j_3_9546 = 0;;
                'l3: while (j_3_9546 < n_6757) {
                    an_6766 = ((((j_3_9546 as f64) + (0.5 * self.f_hsh_84_0((((j_3_9546 as f64) * 5.1) + (i_6755 as f64))))) * 6.283185307179586) / (n_6757 as f64));;
                    q_6764 = (0.45 + (0.75 * self.f_hsh_84_0((((j_3_9546 as f64) * 3.3) + ((i_6755 * 7) as f64)))));;
                    x_6761 = 0;;
                    'l4: while (x_6761 < 6) {
                        y_3_9544 = ((r_6760 * q_6764) * (1.0 - ((x_6761 as f64) * 0.13)));;
                        self.f_pd2_648_0((f_6758[0] + (y_3_9544 * m::cos(an_6766))), ((f_6758[1] + ((y_3_9544 * m::sin(an_6766)) * 0.9)) + ((m::max(0.0, (t_6759 - ((x_6761 as f64) * 0.14))) * m::max(0.0, (t_6759 - ((x_6761 as f64) * 0.14)))) * 1.3)), 0.95, &c_6763.get((if (x_6761 > 2) { 1 } else { 0 })), ((((if (f_6758[0] < 60.0) { 0.8 } else { 1.0 }) * a_6753) * e_6765) * (1.0 - ((x_6761 as f64) * 0.14))));
                        x_6761 = x_6761 + 1;
                    }
                    j_3_9546 = j_3_9546 + 1;
                }
                self.f_L_PATCH_1015_0(f_6758[0], f_6758[1], &self.f_C_1(&c_6763.get(0)), (((a_6753 * e_6765) * 0.3) * m::min(1.0, (t_6759 * 2.0))));
            }
            i_6755 = i_6755 + 1;
        }
    }

    fn f_L_SNOWG_1010(&self, c_6397: &Arr<f64>, c2_6398: &Arr<f64>, u_6399: f64) {
        let mut x_6400: i64 = 0;
        let mut y_6401: i64 = 0;
        let mut i_6402: i64 = 0;
        let mut g_6403: i64 = 0;
        let mut a_6404: f64 = f64::NAN;
        y_6401 = 34;; i_6402 = self.f_pI_615_0(0, 34);;
        'l1: while (y_6401 < 64) {
            x_6400 = 0;;
            'l2: while (x_6400 < 128) {
                'c2: {
                    g_6403 = self.g_GND_5826.r().geti(self.g_B_4029.r().geti(i_6402));;
                    if !(g_6403 != 0) {
                        break 'c2;
                    }
                    a_6404 = (if (g_6403 == 4) { 0.45 } else { (if (g_6403 == 3) { 0.95 } else { 0.93 }) });;
                    self.f_blend_925_1((((y_6401 * 128) + x_6400) * 3), &(if ((g_6403 == 1) && (((y_6401 as f64) > (60.0 - (0.03 * (x_6400 as f64)))) || (y_6401 == 56))) { c2_6398.clone() } else { c_6397.clone() }), (a_6404 * u_6399));
                }
                x_6400 = x_6400 + 1; i_6402 = i_6402 + 1;
            }
            y_6401 = y_6401 + 1; i_6402 = (i_6402 + (136 - 128));;
        }
    }

    fn f_L_GUST_1036(&self, S_6582: &R<S8>, c_6583: &Arr<f64>, a_6584: f64) {
        let mut x_6585: i64 = 0;
        let mut y_6586: i64 = 0;
        let mut i_6587: i64 = 0;
        let mut u_6588: i64 = 0;
        let mut u_2_9456: f64 = f64::NAN;
        y_6586 = 43;;
        'l1: while (y_6586 < 64) {
            x_6585 = 0;; i_6587 = self.f_pI_615_0(0, y_6586);;
            'l2: while (x_6585 < 128) {
                'c2: {
                    u_6588 = self.g_GND_5826.r().geti(self.g_B_4029.r().geti(i_6587));;
                    if ((u_6588 != 1) && (u_6588 != 2)) {
                        break 'c2;
                    }
                    u_2_9456 = (m::sin(((((x_6585 as f64) * 0.3) - (S_6582.T_.get() * 3.1)) + ((y_6586 as f64) * 0.8))) * self.f_GU_983_1(&S_6582, x_6585));;
                    if (u_2_9456 > 0.25) {
                        self.f_blend_925_1((((y_6586 * 128) + x_6585) * 3), &c_6583, (a_6584 * (u_2_9456 - 0.25)));
                    }
                }
                x_6585 = x_6585 + 1; i_6587 = i_6587 + 1;
            }
            y_6586 = y_6586 + 1;
        }
    }

    fn f_L_SHADE_1012(&self, S_6412: &R<S8>, a_6413: f64) {
        let l_g_SHT_5867 = self.g_SHT_5867.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6414: i64 = 0;
        let mut y_6415: i64 = 0;
        let mut o_6416: i64 = 0;
        let mut q_6417: f64 = f64::NAN;
        let mut x_2_9397: i64 = 0;
        x_6414 = 0;;
        'l1: while (x_6414 < 760) {
            { let t0 = x_6414; let t1 = (1.0 - (a_6413 * (1.0 - self.f_smooth01_150(m::sin(((((((x_6414 as f64) / 5.0) - 10.0) - (S_6412.T_.get() * 9.0)) * 6.283185307179586) / 104.0)), (-0.25), 0.3)))); l_g_SHT_5867.set(t0, t1); };
            x_6414 = x_6414 + 1;
        }
        y_6415 = 10;;
        'l2: while (y_6415 < 64) {
            x_2_9397 = 0;; o_6416 = ((y_6415 * 128) * 3);;
            'l3: while (x_2_9397 < 128) {
                'c3: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9397, y_6415))) < 0.95) {
                        break 'c3;
                    }
                    q_6417 = l_g_SHT_5867.get((((5 * x_2_9397) + 60) - (2 * (y_6415 - 40))));;
                    { let t2 = o_6416; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6417); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6416 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6417); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6416 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * ((q_6417 * 0.7) + 0.3)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9397 = x_2_9397 + 1; o_6416 = (o_6416 + 3);;
            }
            y_6415 = y_6415 + 1;
        }
    }

    fn f_L_SWEEP_1037(&self, S_6589: &R<S8>, c_6590: &Arr<f64>, a_6591: f64) {
        let mut x_6592: i64 = 0;
        let mut y_6593: i64 = 0;
        let mut o_6594: i64 = 0;
        let mut u_6595: f64 = f64::NAN;
        let mut d_6596: f64 = f64::NAN;
        let mut cx_6597: f64 = f64::NAN;
        let mut u_2_9460: f64 = f64::NAN;
        cx_6597 = ((((S_6589.T_.get() * 7.0) + 62.0) % 190.0) - 32.0);
        y_6593 = 34;;
        'l1: while (y_6593 < 64) {
            x_6592 = 0.max(i64f(m::ceil((cx_6597 - 36.0))));; o_6594 = (((y_6593 * 128) + x_6592) * 3);;
            'l2: while ((x_6592 as f64) < m::min(128.0, (cx_6597 + 26.0))) {
                'c2: {
                    u_6595 = ((((x_6592 as f64) - cx_6597) + (((y_6593 - 36) as f64) * 0.35)) / 24.0);;
                    u_2_9460 = (1.0 - (u_6595 * u_6595));;
                    if (u_2_9460 <= 0.0) {
                        break 'c2;
                    }
                    d_6596 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6592, y_6593)));;
                    if (d_6596 < 0.95) {
                        break 'c2;
                    }
                    self.f_blend_925_1(o_6594, &c_6590, ((a_6591 * u_2_9460) * (if (d_6596 < 2.4) { 1.0 } else { 0.22 })));
                }
                x_6592 = x_6592 + 1; o_6594 = (o_6594 + 3);;
            }
            y_6593 = y_6593 + 1;
        }
    }

    fn f_L_RIM_1011(&self, c_6405: &Arr<f64>, u_6406: f64, sd_6407: f64) {
        let mut x_6408: i64 = 0;
        let mut y_6409: i64 = 0;
        let mut i_6410: i64 = 0;
        let mut d_6411: f64 = f64::NAN;
        y_6409 = 3;;
        'l1: while (y_6409 < 58) {
            x_6408 = 1;; i_6410 = self.f_pI_615_0(1, y_6409);;
            'l2: while (x_6408 < 127) {
                'c2: {
                    d_6411 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6410));;
                    if ((d_6411 < 1.95) || ((d_6411 < 2.4) && (d_6411 > 2.1))) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6410 - 136))) < (d_6411 - 0.4)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6410 + (if (x_6408 < 54) { 1 } else { (-1) })))) < (d_6411 - 0.4))) {
                        self.f_blend_925_1((((y_6409 * 128) + x_6408) * 3), &c_6405, (u_6406 * (if (d_6411 < 2.6) { 0.4 } else { (if (d_6411 > 4.29) { 0.42 } else { 0.8 }) })));
                    }
                }
                x_6408 = x_6408 + 1; i_6410 = i_6410 + 1;
            }
            y_6409 = y_6409 + 1;
        }
    }

    fn f_FLASH_1042(&self, S_6633: &R<S8>, M_6634: &R<S26>, dt_6635: f64, Q_6636: &Arr<f64>, w1_6637: f64) {
        let mut a_6638: f64 = f64::NAN;
        let mut q_6639: f64 = f64::NAN;
        let mut c_6640: Arr<f64> = <Arr<f64>>::u();
        a_6638 = (Q_6636.get(11) + (0.35 * Q_6636.get(4)));
        q_6639 = 0.0;
        S_6633.fsh_.set(0.0);;
        if (a_6638 > 0.05) {
            if (S_6633.lf_.get() > 0.0) {
                {  let t0 = S_6633.lf_.get(); let t1 = (t0 + dt_6635); S_6633.lf_.set(t1);  };
                q_6639 = (m::max(((self.f_smooth01_150(S_6633.lf_.get(), 0.0, 0.3) * (1.0 - self.f_smooth01_150(S_6633.lf_.get(), 0.4, 0.8))) * 0.6), (self.f_smooth01_150(S_6633.lf_.get(), 0.7, 1.1) * (1.0 - self.f_smooth01_150(S_6633.lf_.get(), 1.2, 2.4)))) * a_6638);;
                if (S_6633.lf_.get() > 2.4) {
                    S_6633.lf_.set(0.0);;
                    S_6633.lfi_.set(((S_6633.lfi_.get() + 1.0) % 7.0));;
                    S_6633.lft_.set((self.g_FLA_5883.atf(S_6633.lfi_.get())[2] + 1.0));;
                }
            } else {
                {  let t2 = S_6633.lft_.get(); let t3 = (t2 - dt_6635); S_6633.lft_.set(t3);  };
                if (S_6633.lft_.get() < 0.0) {
                    S_6633.lf_.set(0.001);;
                }
            }
            if tr(S_6633.sfr_.r().on_.get()) {
                q_6639 = (S_6633.sfr_.r().flash_.get() * 0.9);;
            }
            S_6633.fsh_.set(q_6639);;
            if (q_6639 > 0.02) {
                c_6640 = self.f_C_1(&(if (w1_6637 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
                self.f_L_LOW_1013_0(&c_6640, (q_6639 * 0.36), 44, 34, 46, 26);
                self.f_L_RIM_1011(&c_6640, (q_6639 * 0.75), f64::NAN);
            }
        } else {
            S_6633.lf_.set(0.0);;
            S_6633.lfi_.set(0.0);;
            S_6633.lft_.set(2.2);;
        }
    }

    fn f_pd2_648_1(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = x_4446;;
        y_2_8491 = y_4447;;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_1018(&self, v_6460: f64) {
        let mut x_6461: i64 = 0;
        let mut y_6462: i64 = 0;
        let mut u_6463: f64 = f64::NAN;
        y_6462 = 6;;
        'l1: while (y_6462 < 47) {
            x_6461 = 26;;
            'l2: while (x_6461 < 100) {
                u_6463 = (m::sqrt(((((x_6461 - 60) * (x_6461 - 60)) + ((y_6462 - 52) * (y_6462 - 52))) as f64)) - 30.0);;
                if ((u_6463 >= 0.0) && (u_6463 < 7.5)) {
                    self.f_pd2_648_1(x_6461, y_6462, 1.35, self.g_RBC_5868.get(i64f(m::floor((u_6463 / 1.25)))), (v_6460 * 0.6));
                }
                x_6461 = x_6461 + 1;
            }
            y_6462 = y_6462 + 1;
        }
    }

    fn f_RAINBOW_1019(&self, S_6464: &R<S8>, w3_6465: [f64; 3], dt_6466: f64) {
        let mut P_6467: Arr<f64> = <Arr<f64>>::u();
        let mut q_6468: bool = false;
        let mut wi_6469: f64 = f64::NAN;
        let mut ok_6470: bool = false;
        P_6467 = S_6464.P_.get();
        wi_6469 = S_6464.wi_.get();
        ok_6470 = ((wi_6469 == 0.0) || (wi_6469 == 6.0));
        if tr(self.g_WET_5749.dg(self.g_WXN_4055.getf(wi_6469))) {
            if (P_6467.getf(wi_6469) > 0.5) {
                S_6464.wet_.set(true);;
            }
        } else {
            if (S_6464.wet_.get() && ((((P_6467.get(2) + P_6467.get(8)) + P_6467.get(9)) + P_6467.get(10)) < 0.15)) {
                S_6464.wet_.set(false);;
                if (((w3_6465[0] > 0.8) && ok_6470) && (S_6464.rbt_.get() < 0.0)) {
                    S_6464.rbt_.set(0.0);;
                }
            }
        }
        if (S_6464.rbt_.get() >= 0.0) {
            {  let t0 = S_6464.rbt_.get(); let t1 = (t0 + dt_6466); S_6464.rbt_.set(t1);  };
            q_6468 = (!ok_6470 || (w3_6465[0] < 0.7));;
            if q_6468 {
                S_6464.rbv_.set(m::max(0.0, (S_6464.rbv_.get() - (dt_6466 * 0.2))));;
            } else {
                {  let t2 = m::min((S_6464.rbv_.get() + (dt_6466 * 0.18)), (self.f_smooth01_150(S_6464.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6464.rbt_.get(), 80.0, 90.0)))); S_6464.rbv_.set(t2); };
            }
            if ((S_6464.rbt_.get() > 91.0) || (q_6468 && (S_6464.rbv_.get() <= 0.0))) {
                S_6464.rbt_.set(-1.0);;
                S_6464.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1018(S_6464.rbv_.get());
            }
        }
    }

    fn f_gpx_1020_0(&self, x_6471: f64, y_6472: f64, c_6473: [f64; 3], a_6474: f64) {
        let mut x_2_9420: i64 = 0;
        let mut y_2_9421: i64 = 0;
        x_2_9420 = i64f(m::floor(x_6471));;
        y_2_9421 = i64f(m::floor(y_6472));;
        if ((((x_2_9420 < 0) || (y_2_9421 < 0)) || (x_2_9420 > 127)) || (y_2_9421 > 63)) {
            return;
        }
        if (self.g_GND_5826.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9420, y_2_9421))) == 1) {
            self.f_blend_925_0((((y_2_9421 * 128) + x_2_9420) * 3), c_6473, a_6474);
        }
    }

    fn f_SHD_1043(&self, x_6641: i64, y_6642: i64, w_6643: i64, len_6644: f64, a_6645: f64, dir_6646: f64) {
        let mut i_6647: i64 = 0;
        let mut j_6648: i64 = 0;
        let mut p_6649: f64 = f64::NAN;
        i_6647 = 0;
        'l1: while ((i_6647 as f64) < len_6644) {
            j_6648 = (-w_6643);;
            'l2: while (j_6648 <= w_6643) {
                p_6649 = (((x_6641 as f64) + ((dir_6646 * (i_6647 as f64)) * 0.7)) + (j_6648 as f64));;
                self.f_gpx_1020_0(p_6649, (((y_6642 + 1) as f64) + ((i_6647 as f64) * 0.45)), self.g_NSL_5835, ((a_6645 * (1.0 - ((i_6647 as f64) / (len_6644 + 2.0)))) / 1.6));
                j_6648 = j_6648 + 1;
            }
            i_6647 = i_6647 + 1;
        }
    }

    fn f_gpx_1020_1(&self, x_6471: f64, y_6472: i64, c_6473: [f64; 3], a_6474: f64) {
        let mut x_2_9420: i64 = 0;
        let mut y_2_9421: i64 = 0;
        x_2_9420 = i64f(m::floor(x_6471));;
        y_2_9421 = y_6472;;
        if ((((x_2_9420 < 0) || (y_2_9421 < 0)) || (x_2_9420 > 127)) || (y_2_9421 > 63)) {
            return;
        }
        if (self.g_GND_5826.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9420, y_2_9421))) == 1) {
            self.f_blend_925_0((((y_2_9421 * 128) + x_2_9420) * 3), c_6473, a_6474);
        }
    }

    fn f_gpx_1020_2(&self, x_6471: i64, y_6472: i64, c_6473: [f64; 3], a_6474: f64) {
        let mut x_2_9420: i64 = 0;
        let mut y_2_9421: i64 = 0;
        x_2_9420 = x_6471;;
        y_2_9421 = y_6472;;
        if ((((x_2_9420 < 0) || (y_2_9421 < 0)) || (x_2_9420 > 127)) || (y_2_9421 > 63)) {
            return;
        }
        if (self.g_GND_5826.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9420, y_2_9421))) == 1) {
            self.f_blend_925_0((((y_2_9421 * 128) + x_2_9420) * 3), c_6473, a_6474);
        }
    }

    fn f_SHADOWS_1044(&self, S_6650: &R<S8>, w3_6651: [f64; 3]) {
        let mut open_6652: f64 = f64::NAN;
        let mut len_6653: f64 = f64::NAN;
        let mut a_6654: f64 = f64::NAN;
        let mut x_6655: i64 = 0;
        let mut i_6656: i64 = 0;
        let mut x_2_9476: f64 = f64::NAN;
        let mut x_3_9477: i64 = 0;
        let mut i_3_9479: i64 = 0;
        let mut i_4_9480: i64 = 0;
        open_6652 = S_6650.dsc_.r().get(2);
        len_6653 = ((2.0 + (7.0 * w3_6651[1])) + (4.0 * w3_6651[2]));
        a_6654 = ((open_6652 * ((0.24 + (0.14 * w3_6651[1])) + (0.06 * w3_6651[2]))) * (1.0 - S_6650.rbh_.get()));
        if (a_6654 < 0.03) {
            return;
        }
        self.f_SHD_1043(54, 55, 5, len_6653, a_6654, 0.0);
        self.f_SHD_1043(63, (55 - 1), 0, len_6653, a_6654, 0.3);
        x_6655 = 0;;
        'l1: while (x_6655 < 10) {
            i_6656 = 0;;
            'l2: while ((i_6656 as f64) < len_6653) {
                self.f_gpx_1020_1(((x_6655 as f64) - ((i_6656 as f64) * 0.9)), (55 + i_6656), self.g_NSL_5835, ((a_6654 * 0.9) * (1.0 - ((i_6656 as f64) / (len_6653 + 3.0)))));
                i_6656 = i_6656 + 1;
            }
            x_6655 = x_6655 + 1;
        }
        x_2_9476 = (13.0 - (w3_6651[1] * 4.0));;
        'l3: while (x_2_9476 < 46.0) {
            i_3_9479 = 0;;
            'l4: while ((i_3_9479 as f64) < len_6653) {
                self.f_gpx_1020_1((x_2_9476 - ((i_3_9479 as f64) * 0.8)), (55 + i_3_9479), self.g_NSL_5835, ((a_6654 * 0.9) * (1.0 - ((i_3_9479 as f64) / (len_6653 + 3.0)))));
                i_3_9479 = i_3_9479 + 1;
            }
            x_2_9476 = x_2_9476 + 1.0;
        }
        x_3_9477 = 80;;
        'l5: while (x_3_9477 < 126) {
            i_4_9480 = 0;;
            'l6: while (i_4_9480 < 3) {
                self.f_gpx_1020_2((x_3_9477 + i_4_9480), (55 + i_4_9480), self.g_NSL_5835, ((a_6654 * 0.7) * (1.0 - ((i_4_9480 as f64) / 4.0))));
                i_4_9480 = i_4_9480 + 1;
            }
            x_3_9477 = x_3_9477 + 1;
        }
    }

    fn f_FLOOD_1028(&self, S_6527: &R<S8>, a_6528: f64, sky_6529: [f64; 3], T_6530: f64) {
        let mut x_6531: i64 = 0;
        let mut y_6532: i64 = 0;
        let mut n_6533: f64 = f64::NAN;
        y_6532 = 54;;
        'l1: while (y_6532 < 62) {
            x_6531 = 0;;
            'l2: while (x_6531 < 110) {
                'c2: {
                    n_6533 = (self.f_torn_737((((x_6531 as f64) * 0.21) + ((y_6532 as f64) * 3.1))) + (0.5 * self.f_torn_737((((x_6531 as f64) * 0.53) - ((y_6532 as f64) * 1.7)))));;
                    if (n_6533 < (0.5 - (a_6528 * 1.3))) {
                        break 'c2;
                    }
                    self.f_gpx_1020_2(x_6531, y_6532, sky_6529, (a_6528 * S_6527.fda_.get()));
                    if (((((((x_6531 as f64) - (T_6530 * 15.0)) + ((y_6532 * 13) as f64)) % 17.0) + 17.0) % 17.0) < 3.0) {
                        self.f_gpx_1020_2(x_6531, y_6532, self.g_WHT_5830, (a_6528 * 0.5));
                    }
                }
                x_6531 = x_6531 + 1;
            }
            y_6532 = y_6532 + 1;
        }
    }

    fn f_L_FOG_1039(&self, c_6607: &Arr<f64>, v_6608: f64, T_6609: f64, S_6610: &R<S8>, M_6611: &R<S26>) {
        let l_g_FGA_5828 = self.g_FGA_5828.sl();
        let l_g_FGS_5829 = self.g_FGS_5829.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6612: i64 = 0;
        let mut y_6613: i64 = 0;
        let mut i_6614: i64 = 0;
        let mut o_6615: i64 = 0;
        let mut d_6616: f64 = f64::NAN;
        let mut a_6617: f64 = f64::NAN;
        let mut q_6618: i64 = 0;
        let mut hz_6619: f64 = f64::NAN;
        let mut lv_6620: f64 = f64::NAN;
        let mut i_2_9464: i64 = 0;
        let mut d_3_9466: f64 = f64::NAN;
        let mut x_2_9467: i64 = 0;
        lv_6620 = (24.0 + (7.0 * m::sin(((T_6609 * 0.2) + 1.0))));
        i_6614 = 0;;
        'l1: while (i_6614 < 256) {
            d_6616 = self.g_DD_4030.r().get(i_6614);;
            l_g_FGA_5828.set(i_6614, (if !(d_6616 >= 0.4) { 0.0 } else { (if (d_6616 < 0.95) { 0.5 } else { (if (d_6616 < 1.25) { 0.9 } else { (if (d_6616 < 1.45) { 0.82 } else { (if (d_6616 < 1.9) { 0.74 } else { (if (d_6616 < 2.0) { 0.62 } else { (if (d_6616 < 2.39) { 0.42 } else { (if (d_6616 < 2.6) { 0.2 } else { (if (d_6616 < 2.8) { 0.2 } else { (if (d_6616 < 2.9) { 0.45 } else { 0.12 }) }) }) }) }) }) }) }) }) }));;
            i_6614 = i_6614 + 1;
        }
        x_6612 = 0;;
        'l2: while (x_6612 < 128) {
            l_g_FGS_5829.set(x_6612, ((0.1 * m::sin((((x_6612 as f64) * 0.06) + (T_6609 * 0.24)))) + (0.05 * m::sin((((x_6612 as f64) * 0.13) - (T_6609 * 0.17))))));;
            x_6612 = x_6612 + 1;
        }
        y_6613 = 0;; o_6615 = 0;;
        'l3: while (y_6613 < 64) {
            hz_6619 = (0.9 * self.f_clamp_2_0((((lv_6620 + 14.0) - (y_6613 as f64)) / 26.0), 0, 1));;
            x_2_9467 = 0;; i_2_9464 = self.f_pI_615_0(0, y_6613);;
            'l4: while (x_2_9467 < 128) {
                'c4: {
                    q_6618 = self.g_B_4029.r().geti(i_2_9464);;
                    a_6617 = l_g_FGA_5828.get(q_6618);;
                    if (a_6617 == 0.0) {
                        break 'c4;
                    }
                    d_3_9466 = self.g_DD_4030.r().get(q_6618);;
                    if (d_3_9466 < 4.05) {
                        a_6617 = (a_6617 + l_g_FGS_5829.get(x_2_9467));;
                    }
                    if ((x_2_9467 > 60) && (((d_3_9466 > 2.8) && (d_3_9466 < 3.55)) || ((d_3_9466 > 4.29) && (y_6613 < 40)))) {
                        a_6617 = m::max(a_6617, (hz_6619 + l_g_FGS_5829.get(x_2_9467)));;
                    }
                    a_6617 = (a_6617 * v_6608);;
                    if (a_6617 <= 0.0) {
                        break 'c4;
                    }
                    if (a_6617 > 0.94) {
                        a_6617 = 0.94;;
                    }
                    { let t0 = o_6615; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6607.get(0) - (l_g_fb_5.geti(o_6615) as f64)) * a_6617)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6615 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6607.get(1) - (l_g_fb_5.geti((o_6615 + 1)) as f64)) * a_6617)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6615 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6607.get(2) - (l_g_fb_5.geti((o_6615 + 2)) as f64)) * a_6617)); l_g_fb_5.set(t6, t8);  };
                }
                x_2_9467 = x_2_9467 + 1; i_2_9464 = i_2_9464 + 1; o_6615 = (o_6615 + 3);;
            }
            y_6613 = y_6613 + 1;
        }
    }

    fn f_L_PATCH_1015_1(&self, cx_6439: i64, cy_6440: f64, c_6441: &Arr<f64>, a_6442: f64) {
        let mut x_6443: i64 = 0;
        let mut y_6444: i64 = 0;
        let mut u_6445: f64 = f64::NAN;
        y_6444 = 0;;
        'l1: while (y_6444 < 46) {
            x_6443 = (cx_6439 - 26);;
            'l2: while (x_6443 < (cx_6439 + 26)) {
                u_6445 = (1.0 - (((((x_6443 - cx_6439) * (x_6443 - cx_6439)) as f64) + ((((y_6444 as f64) - cy_6440) * ((y_6444 as f64) - cy_6440)) * 1.6)) / 640.0));;
                if ((u_6445 > 0.0) && (self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6443, y_6444))) != 0)) {
                    self.f_blend_925_1((((y_6444 * 128) + x_6443) * 3), &c_6441, ((a_6442 * u_6445) * u_6445));
                }
                x_6443 = x_6443 + 1;
            }
            y_6444 = y_6444 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_blend_925_2(&self, o_5953: f64, c_5954: [f64; 3], a_5955: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5953; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5954[0] - (l_g_fb_5.getif(o_5953) as f64)) * a_5955)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5953 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5954[1] - (l_g_fb_5.getif((o_5953 + 1.0)) as f64)) * a_5955)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5953 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5954[2] - (l_g_fb_5.getif((o_5953 + 2.0)) as f64)) * a_5955)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_TOWN_1017(&self, S_6453: &R<S8>, a_6454: f64, fog_6455: f64) {
        let mut i_6456: i64 = 0;
        let mut p_6457: [f64; 2] = <[f64; 2]>::u();
        let mut u_6458: f64 = f64::NAN;
        let mut o_6459: f64 = f64::NAN;
        i_6456 = 0;
        'l1: while (i_6456 < self.g_TWN_5848.len()) {
            p_6457 = self.g_TWN_5848.get(i_6456);
            u_6458 = (self.f_smooth01_150(a_6454, ((i_6456 as f64) / 12.0), (((i_6456 as f64) / 12.0) + 0.3)) * (1.0 - (0.6 * fog_6455)));
            o_6459 = self.f_pI_615_1(p_6457[0], p_6457[1]);
            if ((u_6458 > 0.02) && (((self.g_B_4029.r().getif(o_6459) as f64) == S_6453.M_.r().d[54].get()) || ((self.g_B_4029.r().getif(o_6459) as f64) == S_6453.M_.r().d[53].get()))) {
                self.f_blend_925_2((((p_6457[1] * 128.0) + p_6457[0]) * 3.0), self.g_TW1_5833, u_6458);
            }
            i_6456 = i_6456 + 1;
        }
    }

    fn f_ROW_1048(&self, S_6686: &R<S8>, y_6687: f64) -> f64 {
        return (if (S_6686.cut_.get() < -9.0) { 1.0 } else { self.f_smooth01_150((y_6687 - S_6686.cut_.get()), 0.0, 4.0) });
    }

    fn f_L_PX_1008(&self, o_6386: i64, q_6387: i64, a_6388: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6386; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_LITC_5824.r().get(q_6387) - (l_g_fb_5.geti(o_6386) as f64)) * a_6388)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6386 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_LITC_5824.r().get((q_6387 + 1)) - (l_g_fb_5.geti((o_6386 + 1)) as f64)) * a_6388)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6386 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_LITC_5824.r().get((q_6387 + 2)) - (l_g_fb_5.geti((o_6386 + 2)) as f64)) * a_6388)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_INR_1007(&self, y_6372: i64, w_6373: f64, c_6374: f64, s_6375: f64, l0_6376: &Ta<f32>, l1_6377: &Ta<f32>, l2_6378: &Ta<f32>) {
        let mut x_6379: i64 = 0;
        let mut o_6380: i64 = 0;
        let mut q_6381: i64 = 0;
        let mut a_6382: f64 = f64::NAN;
        let mut u_6383: f64 = f64::NAN;
        let mut i_6384: i64 = 0;
        let mut z_6385: i64 = 0;
        let mut u_2_9385: f64 = f64::NAN;
        x_6379 = 0;; i_6384 = (y_6372 * 128);; o_6380 = (i_6384 * 3);; q_6381 = self.f_pI_615_0(0, y_6372);;
        'l1: while (x_6379 < 128) {
            'c1: {
                z_6385 = self.g_PER_5825.r().geti(self.g_B_4029.r().geti((q_6381 + x_6379)));;
                if !(z_6385 != 0) {
                    break 'c1;
                }
                a_6382 = (l0_6376.get(i_6384) * w_6373);;
                u_6383 = (l1_6377.get(i_6384) * c_6374);;
                if (u_6383 > a_6382) {
                    a_6382 = u_6383;;
                }
                u_2_9385 = (l2_6378.get(i_6384) * s_6375);;
                if (u_2_9385 > a_6382) {
                    a_6382 = u_2_9385;;
                }
                if (a_6382 < 0.02) {
                    break 'c1;
                }
                self.f_L_PX_1008(o_6380, (self.g_B_4029.r().geti((q_6381 + x_6379)) * 3), (if (z_6385 == 1) { m::min(0.9, (a_6382 * 1.1)) } else { (if (z_6385 == 3) { (a_6382 * 0.45) } else { a_6382 }) }));
            }
            x_6379 = x_6379 + 1; i_6384 = i_6384 + 1; o_6380 = (o_6380 + 3);;
        }
    }

    fn f_L_IN_1006(&self, w_6368: f64, c_6369: f64, s_6370: f64) {
        let mut y_6371: i64 = 0;
        if (((w_6368 < 0.02) && (c_6369 < 0.02)) && (s_6370 < 0.02)) {
            return;
        }
        y_6371 = 2;
        'l1: while (y_6371 < 60) {
            self.f_L_INR_1007(y_6371, w_6368, c_6369, s_6370, &self.g_LMX_5827.r().get(0), &self.g_LMX_5827.r().get(1), &self.g_LMX_5827.r().get(2));
            y_6371 = y_6371 + 1;
        }
    }

    fn f_POOLR_1032(&self, x_6551: i64, r_6552: i64, h_6553: i64, a_6554: f64) {
        let mut t_6555: i64 = 0;
        t_6555 = (-r_6552);
        'l1: while (t_6555 <= r_6552) {
            self.f_gpx_1020_2((x_6551 + t_6555), (53 + h_6553), self.g_GOLD_5831, (a_6554 * (1.0 - ((t_6555.abs() as f64) / (r_6552 as f64)))));
            t_6555 = t_6555 + 1;
        }
    }

    fn f_POOL1_1031(&self, x_6547: i64, r_6548: i64, a_6549: f64) {
        let mut h_6550: i64 = 0;
        if (a_6549 > 0.02) {
            h_6550 = 0;
            'l1: while (h_6550 < 6) {
                self.f_POOLR_1032(x_6547, r_6548, h_6550, (a_6549 * (1.0 - ((h_6550 as f64) * 0.15))));
                h_6550 = h_6550 + 1;
            }
        }
    }

    fn f_L_CAP_1009(&self, c_6389: [f64; 3], u_6390: f64) {
        let mut x_6391: i64 = 0;
        let mut y_6392: i64 = 0;
        let mut i_6393: i64 = 0;
        let mut q_6394: i64 = 0;
        let mut d_6395: f64 = f64::NAN;
        let mut a_6396: f64 = f64::NAN;
        y_6392 = 1;; i_6393 = self.f_pI_615_0(0, 1);;
        'l1: while (y_6392 < 63) {
            x_6391 = 0;;
            'l2: while (x_6391 < 128) {
                'c2: {
                    q_6394 = self.g_B_4029.r().geti(i_6393);;
                    if !(self.g_CAP_5823.r().geti(q_6394) != 0) {
                        break 'c2;
                    }
                    d_6395 = self.g_DD_4030.r().get(q_6394);;
                    if (self.g_DRY_5788.r().geti(((y_6392 * 128) + x_6391)) != 0) {
                        break 'c2;
                    }
                    a_6396 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6393 - 136))) < d_6395) { 0.95 } else { (if (((d_6395 > 3.7) || (d_6395 < 2.1)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6393 - (2 * 136)))) < d_6395)) { 0.8 } else { 0.0 }) });;
                    if tr(a_6396) {
                        self.f_blend_925_0((((y_6392 * 128) + x_6391) * 3), c_6389, (a_6396 * u_6390));
                    }
                }
                x_6391 = x_6391 + 1; i_6393 = i_6393 + 1;
            }
            y_6392 = y_6392 + 1; i_6393 = (i_6393 + (136 - 128));;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7171: f64 = f64::NAN;
        n_2_7171 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7171 - (i64f(m::floor(n_2_7171)) as f64));
    }

    fn f_pI_615_2(&self, x_4139: f64, y_4140: i64) -> f64 {
        return ((((y_4140 * 136) as f64) + x_4139) + 548.0);
    }

    fn f_ROOFS_1056(&self, S_6785: &R<S8>, dt_6786: f64, c_6787: &Arr<[f64; 3]>, hi_6788: &Arr<f64>) {
        let mut n_6789: i64 = 0;
        let mut j_6790: i64 = 0;
        let mut x_6791: i64 = 0;
        let mut y_6792: f64 = f64::NAN;
        let mut w_6793: f64 = f64::NAN;
        let mut sn_6794: f64 = f64::NAN;
        let mut sl_6795: bool = false;
        let mut q_6796: R<S27> = <R<S27>>::u();
        let mut h_6797: i64 = 0;
        let mut cx_6798: i64 = 0;
        let mut y0_6799: i64 = 0;
        let mut L_6800: f64 = f64::NAN;
        let mut a_6801: f64 = f64::NAN;
        let mut t_6802: f64 = f64::NAN;
        let mut s_6803: f64 = f64::NAN;
        let mut x_3_9564: f64 = f64::NAN;
        let mut j_3_9566: i64 = 0;
        let mut j_4_9567: i64 = 0;
        let mut L_3_9570: i64 = 0;
        let mut L_4_9571: f64 = f64::NAN;
        let mut t_3_9573: f64 = f64::NAN;
        w_6793 = (((S_6785.P_.r().get(2) * 0.6) + (S_6785.P_.r().get(8) * 0.85)) + (S_6785.P_.r().get(4) * 0.5));
        sn_6794 = m::max(S_6785.G_.r().get(3), (0.6 * S_6785.G_.r().get(10)));
        sl_6795 = (S_6785.G_.r().get(10) > S_6785.G_.r().get(3));
        n_6789 = 0;;
        'l1: while (n_6789 < 2) {
            'c1: {
                h_6797 = (if (n_6789 != 0) { 6 } else { 15 });;
                cx_6798 = (if (n_6789 != 0) { 4 } else { 29 });;
                y0_6799 = (if (n_6789 != 0) { 20 } else { 20 });;
                q_6796 = S_6785.rs_.r().get(n_6789);;
                if (w_6793 > 0.03) {
                    x_6791 = 0;;
                    'l2: while (x_6791 < (if (n_6789 != 0) { 3 } else { 7 })) {
                        j_6790 = 0;;
                        'l3: while (j_6790 < 3) {
                            'c3: {
                                y_6792 = (((i64f(m::floor(((S_6785.T_.get() * (7.0 + (self.f_hsh_84_1((x_6791 + n_6789)) * 3.0))) + (self.f_hsh_84_0((((x_6791 as f64) * 3.1) + (n_6789 as f64))) * 20.0)))) as f64) % ((h_6797 + 5) as f64)) - (j_6790 as f64));;
                                if ((y_6792 < 1.0) || (y_6792 >= (h_6797 as f64))) {
                                    break 'c3;
                                }
                                L_6800 = (if (n_6789 != 0) { (i64f(m::round((y_6792 * 0.95))) as f64) } else { self.g_RFW_5789.getf(y_6792) });;
                                t_6802 = (((((x_6791 as f64) + 0.5) / ((if (n_6789 != 0) { 3 } else { 7 }) as f64)) * 2.0) - 1.0);;
                                self.f_pd2_648_0(((cx_6798 as f64) + (t_6802 * L_6800)), ((y0_6799 as f64) + y_6792), 3.81, &hi_6788, (w_6793 * (0.9 - ((j_6790 as f64) * 0.22))));
                            }
                            j_6790 = j_6790 + 1;
                        }
                        x_6791 = x_6791 + 1;
                    }
                }
                if (sn_6794 < 0.02) {
                    q_6796.s_.set(-1.0);;
                    q_6796.c_.set(1.0);;
                    break 'c1;
                }
                if (sn_6794 > 0.55) {
                    {  let t0 = q_6796.t_.get(); let t1 = (t0 - (dt_6786 * (if sl_6795 { 1.4 } else { 1.0 }))); q_6796.t_.set(t1);  };
                }
                if ((q_6796.t_.get() < 0.0) && (q_6796.s_.get() < 0.0)) {
                    q_6796.s_.set(0.0);;
                    q_6796.t_.set(((17 + (n_6789 * 5)) as f64));;
                }
                if (q_6796.s_.get() >= 0.0) {
                    {  let t2 = q_6796.s_.get(); let t3 = (t2 + (dt_6786 / 1.6)); q_6796.s_.set(t3);  };
                    L_3_9570 = (if (n_6789 != 0) { 5 } else { 16 });;
                    if ((((q_6796.s_.get() > 0.3) && (q_6796.s_.get() < 0.95)) && (self.f_rU_134() < (dt_6786 * 40.0))) && !false) {
                        j_3_9566 = 0;;
                        'l4: while (j_3_9566 < 3) {
                            let _ = S_6785.sp2_.get().push({ let t4: f64 = ((cx_6798 as f64) + (((if (self.f_rU_134() < 0.5) { (-1) } else { 1 }) as f64) * ((L_3_9570 as f64) + self.f_rR_135_0(0, 2)))); let t5: f64 = (((y0_6799 + h_6797) + 1) as f64); let t6: f64 = self.f_rR_135_0((-5), 5); let t7: f64 = self.f_rR_135_0(0, 6); let t8: f64 = 1e-7; let t9: Arr<f64> = (if sl_6795 { Arr::of(vec![216.0, 220.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }); R::new(S28 { x_: Cell::new(t4), y_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), t_: Cell::new(t8), c_: JC::new(t9) }) });
                            j_3_9566 = j_3_9566 + 1;
                        }
                    }
                    if (q_6796.s_.get() >= 1.0) {
                        q_6796.s_.set(-1.0);;
                        q_6796.c_.set(0.0);;
                    }
                } else {
                    q_6796.c_.set(m::min(1.0, (q_6796.c_.get() + (dt_6786 / 9.0))));;
                }
                s_6803 = (if (q_6796.s_.get() >= 0.0) { ((q_6796.s_.get() * q_6796.s_.get()) * ((h_6797 + 1) as f64)) } else { 0.0 });;
                j_4_9567 = 0;;
                'l5: while (j_4_9567 < h_6797) {
                    'c5: {
                        if ((j_4_9567 as f64) < s_6803) {
                            break 'c5;
                        }
                        L_4_9571 = (if (n_6789 != 0) { (i64f(m::round(((j_4_9567 as f64) * 0.95))) as f64) } else { self.g_RFW_5789.get(j_4_9567) });;
                        a_6801 = (((if (q_6796.s_.get() >= 0.0) { 1.0 } else { q_6796.c_.get() }) * sn_6794) * 0.94);;
                        x_3_9564 = (-L_4_9571);;
                        'l6: while (x_3_9564 <= L_4_9571) {
                            'c6: {
                                t_3_9573 = self.f_hsh_84_0(((((i64f(m::floor(((x_3_9564 + 30.0) / 3.0))) as f64) * 1.9) + ((i64f(m::floor(((j_4_9567 as f64) / 3.0))) as f64) * 2.7)) + (n_6789 as f64)));;
                                if (if sl_6795 { (t_3_9573 < 0.4) } else { ((t_3_9573 < 0.12) && (j_4_9567 > (h_6797 - 5))) }) {
                                    break 'c6;
                                }
                                if (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_2(((cx_6798 as f64) + x_3_9564), (y0_6799 + j_4_9567)))) > 3.81) {
                                    break 'c6;
                                }
                                self.f_blend_925_2(((((((y0_6799 + j_4_9567) * 128) + cx_6798) as f64) + x_3_9564) * 3.0), (if (x_3_9564 > (L_4_9571 * 0.3)) { c_6787.get(1) } else { c_6787.get(0) }), a_6801);
                            }
                            x_3_9564 = x_3_9564 + 1.0;
                        }
                    }
                    j_4_9567 = j_4_9567 + 1;
                }
            }
            n_6789 = n_6789 + 1;
        }
    }

    fn f_SNOWS_1053(&self, k_6741: &R<S12>, S_6742: &R<S8>, dk_6743: f64) {
        let mut u_6744: f64 = f64::NAN;
        let mut c_6745: Arr<f64> = <Arr<f64>>::u();
        let mut w_6746: f64 = f64::NAN;
        let mut d_6747: [f64; 3] = <[f64; 3]>::u();
        let mut hi_6748: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9539: [f64; 3] = <[f64; 3]>::u();
        u_6744 = self.f_smooth01_150(S_6742.sno_.get(), 0.1, 0.95);
        c_6745 = S_6742.snc_.get();
        w_6746 = (0.3 * dk_6743);
        hi_6748 = S_6742.hic_.get();
        c_2_9539 = [(c_6745.get(0) + (((255.0 - c_6745.get(0)) * w_6746) * 1.5)), (c_6745.get(1) + (((236.0 - c_6745.get(1)) * w_6746) * 1.2)), (c_6745.get(2) + (((214.0 - c_6745.get(2)) * w_6746) * 0.4))];;
        d_6747 = [(c_2_9539[0] * 0.87), (c_2_9539[1] * 0.89), (c_2_9539[2] * 0.97)];;
        if (u_6744 > 0.01) {
            self.f_L_CAP_1009(c_2_9539, u_6744);
        }
        self.f_ROOFS_1056(&S_6742, k_6741.dt_.get(), &Arr::<[f64; 3]>::of(vec![c_2_9539, d_6747]), &hi_6748);
    }

    fn f_SHOW_1033(&self, S_6556: &R<S8>, i_6557: f64, rad_6558: i64, T_6559: f64, wn_6560: f64) -> Arr<f64> {
        let mut p_6561: f64 = f64::NAN;
        let mut a_6562: f64 = f64::NAN;
        let mut j_6563: i64 = 0;
        let mut q_6564: f64 = f64::NAN;
        let mut e_6565: f64 = f64::NAN;
        let mut c_6566: Arr<f64> = <Arr<f64>>::u();
        let mut r_6568: f64 = f64::NAN;
        let mut g_6569: f64 = f64::NAN;
        let mut b_6570: f64 = f64::NAN;
        let mut w_6571: f64 = f64::NAN;
        let mut a_2_9445: f64 = f64::NAN;
        let mut a_3_9446: f64 = f64::NAN;
        let mut e_2_9450: f64 = f64::NAN;
        p_6561 = ((T_6559 / 14.0) % 3.0);
        a_6562 = 0.0;
        r_6568 = 0.0;
        g_6569 = 0.0;
        b_6570 = 0.0;
        j_6563 = 0;;
        'l1: while (j_6563 < 3) {
            'c1: {
                q_6564 = m::abs((((((p_6561 - (j_6563 as f64)) % 3.0) + 4.5) % 3.0) - 1.5));;
                w_6571 = self.f_smooth01_150((0.62 - q_6564), 0.0, 0.24);;
                if (w_6571 <= 0.0) {
                    break 'c1;
                }
                if (j_6563 == 0) {
                    c_6566 = self.g_BC_5751.get(i64f(m::floor(((((((i_6557 / 24.0) * 3.0) - (T_6559 * 0.12)) % 3.0) + 3.0) % 3.0))));;
                    e_6565 = (0.8 + (0.2 * m::sin(((((i_6557 / 24.0) * 3.0) * 6.283185307179586) - (T_6559 * 1.6)))));;
                } else {
                    if (j_6563 == 1) {
                        c_6566 = self.g_BC_5751.get(i64f(m::floor((((((((rad_6558 as f64) * 0.16) + ((if ((i_6557 % 6.0) > 2.0) { 1 } else { 0 }) as f64)) - (T_6559 * 0.35)) % 5.0) + 5.0) % 5.0))));;
                        e_6565 = (0.82 + (0.18 * m::sin((((rad_6558 as f64) * 0.4) - (T_6559 * 1.7)))));;
                    } else {
                        c_6566 = self.g_BC_5751.get((if ((i_6557 % 4.0) == 0.0) { 1 } else { 0 }));;
                        e_6565 = (0.84 + (0.16 * m::sin(((T_6559 * 1.1) + (((i32f(i_6557) & i32i(1)) as f64) * 3.141592653589793)))));;
                    }
                }
                e_2_9450 = ((e_6565 * wn_6560) + ((1.0 - wn_6560) * 0.9));;
                r_6568 = (r_6568 + ((c_6566.get(0) * e_2_9450) * w_6571));;
                g_6569 = (g_6569 + ((c_6566.get(1) * e_2_9450) * w_6571));;
                b_6570 = (b_6570 + ((c_6566.get(2) * e_2_9450) * w_6571));;
                a_6562 = (a_6562 + w_6571);;
            }
            j_6563 = j_6563 + 1;
        }
        a_2_9445 = { let t0 = a_6562; if tr(t0) { t0 } else { 1.0 } };;
        a_3_9446 = (1.0 / a_2_9445);;
        self.g_SHC_5865.set(0, m::min(255.0, (((r_6568 * a_3_9446) * 1.08) + (6.0 * wn_6560))));;
        self.g_SHC_5865.set(1, m::min(255.0, (((g_6569 * a_3_9446) * 1.08) + (6.0 * wn_6560))));;
        self.g_SHC_5865.set(2, m::min(255.0, (((b_6570 * a_3_9446) * 1.08) + (6.0 * wn_6560))));;
        return self.g_SHC_5865.clone();
    }

    fn f_pd2_648_2(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = x_4446;;
        y_2_8491 = y_4447;;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SOFT_1047_0(&self, x_6678: i64, y_6679: i64, c_6680: &Arr<f64>, a_6681: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6682: i64 = 0;
        let mut j_6683: i64 = 0;
        let mut o_6684: i64 = 0;
        let mut q_6685: f64 = f64::NAN;
        let mut j_3_9493: i64 = 0;
        let mut i_3_9495: i64 = 0;
        let mut q_3_9497: f64 = f64::NAN;
        if !self.g_HAW_5891.get().some() {
            self.g_HAW_5891.set(Ta::<f32>::new(121.0));;
            j_6683 = 0;;
            'l1: while (j_6683 < 11) {
                i_6682 = 0;;
                'l2: while (i_6682 < 11) {
                    q_6685 = (1.0 - (m::sqrt(((((i_6682 - 5) * (i_6682 - 5)) + ((j_6683 - 5) * (j_6683 - 5))) as f64)) / 5.4));;
                    self.g_HAW_5891.r().set(((j_6683 * 11) + i_6682), (if (q_6685 > 0.0) { q_6685 } else { 0.0 }));;
                    i_6682 = i_6682 + 1;
                }
                j_6683 = j_6683 + 1;
            }
        }
        j_3_9493 = 0;;
        'l3: while (j_3_9493 < 11) {
            i_3_9495 = 0;;
            'l4: while (i_3_9495 < 11) {
                'c4: {
                    q_3_9497 = (self.g_HAW_5891.r().get(((j_3_9493 * 11) + i_3_9495)) * a_6681);;
                    if (((((q_3_9497 == 0.0) || ((x_6678 + i_3_9495) < 5)) || ((x_6678 + i_3_9495) > 132)) || ((y_6679 + j_3_9493) < 5)) || ((y_6679 + j_3_9493) > 68)) {
                        break 'c4;
                    }
                    o_6684 = (((((((y_6679 + j_3_9493) - 5) * 128) + x_6678) + i_3_9495) - 5) * 3);;
                    { let t0 = o_6684; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((m::min(255.0, ((c_6680.get(0) * 0.8) + 60.0)) - (l_g_fb_5.geti(o_6684) as f64)) * q_3_9497)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6684 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((m::min(255.0, ((c_6680.get(1) * 0.8) + 60.0)) - (l_g_fb_5.geti((o_6684 + 1)) as f64)) * q_3_9497)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6684 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((m::min(255.0, ((c_6680.get(2) * 0.8) + 60.0)) - (l_g_fb_5.geti((o_6684 + 2)) as f64)) * q_3_9497)); l_g_fb_5.set(t6, t8);  };
                }
                i_3_9495 = i_3_9495 + 1;
            }
            j_3_9493 = j_3_9493 + 1;
        }
    }

    fn f_bulb_1029(&self, x_6534: i64, y_6535: i64, c_6536: &Arr<f64>, a_6537: f64, dl_6538: f64) {
        self.f_pd2_648_2(x_6534, y_6535, dl_6538, &c_6536, a_6537);
        self.f_pd2_648_2((x_6534 + 1), y_6535, dl_6538, &c_6536, a_6537);
        self.f_pd2_648_2(x_6534, (y_6535 + 1), dl_6538, &c_6536, a_6537);
        self.f_pd2_648_2((x_6534 + 1), (y_6535 + 1), dl_6538, &c_6536, (a_6537 * 0.85));
    }

    fn f_HALO_1030(&self, x_6539: i64, y_6540: i64, c_6541: &Arr<f64>, a_6542: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6543: i64 = 0;
        let mut j_6544: i64 = 0;
        let mut o_6545: i64 = 0;
        let mut q_6546: f64 = f64::NAN;
        j_6544 = 0;;
        'l1: while (j_6544 < 6) {
            i_6543 = 0;;
            'l2: while (i_6543 < 6) {
                'c2: {
                    q_6546 = (self.g_HAF_5877.get(((j_6544 * 6) + i_6543)) * a_6542);;
                    if (((((q_6546 == 0.0) || ((x_6539 + i_6543) < 2)) || ((x_6539 + i_6543) > 129)) || ((y_6540 + j_6544) < 2)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(((x_6539 + i_6543) - 2), ((y_6540 + j_6544) - 2)))) >= 3.29)) {
                        break 'c2;
                    }
                    o_6545 = (((((((y_6540 + j_6544) - 2) * 128) + x_6539) + i_6543) - 2) * 3);;
                    l_g_fb_5.set(o_6545, m::min(255.0, ((l_g_fb_5.geti(o_6545) as f64) + (c_6541.get(0) * q_6546))));;
                    l_g_fb_5.set((o_6545 + 1), m::min(255.0, ((l_g_fb_5.geti((o_6545 + 1)) as f64) + (c_6541.get(1) * q_6546))));;
                    l_g_fb_5.set((o_6545 + 2), m::min(255.0, ((l_g_fb_5.geti((o_6545 + 2)) as f64) + (c_6541.get(2) * q_6546))));;
                }
                i_6543 = i_6543 + 1;
            }
            j_6544 = j_6544 + 1;
        }
    }

    fn f_ONE_1049_0(&self, S_6688: &R<S8>, x_6689: f64, y_6690: f64, c_6691: &Arr<f64>, u_6692: f64, dl_6693: f64, dk_6694: f64, z_6695: f64, h_6696: f64) {
        let mut u_6692 = u_6692;
        let mut x_2_9499: i64 = 0;
        let mut y_2_9500: i64 = 0;
        u_6692 = (u_6692 * self.f_ROW_1048(&S_6688, y_6690));;
        if (u_6692 < 0.03) {
            return;
        }
        x_2_9499 = i64f(m::round(x_6689));;
        y_2_9500 = i64f(m::round(y_6690));;
        if (z_6695 > 0.03) {
            self.f_SOFT_1047_0(x_2_9499, y_2_9500, &c_6691, ((0.4 * u_6692) * z_6695));
            u_6692 = (u_6692 * (1.0 - (0.45 * z_6695)));;
        }
        self.f_bulb_1029(x_2_9499, y_2_9500, &c_6691, u_6692, dl_6693);
        if (dk_6694 > 0.1) {
            self.f_HALO_1030(x_2_9499, y_2_9500, &c_6691, ((u_6692 * dk_6694) * h_6696));
        }
    }

    fn f_warm_652_1(&self, cx_4487: i64, cy_4488: i64, r_4489: i64, a_4490: f64, col_4491: &Arr<f64>) {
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
        let mut cx_2_8505: i64 = 0;
        let mut cy_2_8506: i64 = 0;
        let mut col_2_8507: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8510: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8505 = cx_4487;;
        cy_2_8506 = cy_4488;;
        col_2_8507 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8506 - r_4489));
        y1_4493 = 63.min((cy_2_8506 + r_4489));
        x0_4494 = 0.max((cx_2_8505 - r_4489));
        x1_4495 = 127.min((cx_2_8505 + r_4489));
        R_4496 = (col_2_8507.get(0) * a_4490);
        G_4497 = (col_2_8507.get(1) * a_4490);
        Q_4498 = (col_2_8507.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8505) * (x_4499 - cx_2_8505)) + ((y_4500 - cy_2_8506) * (y_4500 - cy_2_8506)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8510 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8510))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8510))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8510))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_ONE_1049_1(&self, S_6688: &R<S8>, x_6689: f64, y_6690: i64, c_6691: &Arr<f64>, u_6692: f64, dl_6693: f64, dk_6694: f64, z_6695: f64, h_6696: f64) {
        let mut u_6692 = u_6692;
        let mut x_2_9499: i64 = 0;
        let mut y_2_9500: i64 = 0;
        u_6692 = (u_6692 * self.f_ROW_1048(&S_6688, (y_6690 as f64)));;
        if (u_6692 < 0.03) {
            return;
        }
        x_2_9499 = i64f(m::round(x_6689));;
        y_2_9500 = y_6690;;
        if (z_6695 > 0.03) {
            self.f_SOFT_1047_0(x_2_9499, y_2_9500, &c_6691, ((0.4 * u_6692) * z_6695));
            u_6692 = (u_6692 * (1.0 - (0.45 * z_6695)));;
        }
        self.f_bulb_1029(x_2_9499, y_2_9500, &c_6691, u_6692, dl_6693);
        if (dk_6694 > 0.1) {
            self.f_HALO_1030(x_2_9499, y_2_9500, &c_6691, ((u_6692 * dk_6694) * h_6696));
        }
    }

    fn f_ONE_1049_2(&self, S_6688: &R<S8>, x_6689: i64, y_6690: i64, c_6691: &Arr<f64>, u_6692: f64, dl_6693: f64, dk_6694: f64, z_6695: f64, h_6696: f64) {
        let mut u_6692 = u_6692;
        let mut x_2_9499: i64 = 0;
        let mut y_2_9500: i64 = 0;
        u_6692 = (u_6692 * self.f_ROW_1048(&S_6688, (y_6690 as f64)));;
        if (u_6692 < 0.03) {
            return;
        }
        x_2_9499 = x_6689;;
        y_2_9500 = y_6690;;
        if (z_6695 > 0.03) {
            self.f_SOFT_1047_0(x_2_9499, y_2_9500, &c_6691, ((0.4 * u_6692) * z_6695));
            u_6692 = (u_6692 * (1.0 - (0.45 * z_6695)));;
        }
        self.f_bulb_1029(x_2_9499, y_2_9500, &c_6691, u_6692, dl_6693);
        if (dk_6694 > 0.1) {
            self.f_HALO_1030(x_2_9499, y_2_9500, &c_6691, ((u_6692 * dk_6694) * h_6696));
        }
    }

    fn f_RECT_1051(&self, m_6719: f64, x0_6720: i64, y0_6721: i64, w_6722: i64, h_6723: i64, c_6724: [f64; 3], a_6725: f64) {
        let mut y_6726: i64 = 0;
        let mut x_6727: i64 = 0;
        y_6726 = y0_6721;
        'l1: while (y_6726 < (y0_6721 + h_6723)) {
            x_6727 = x0_6720;
            'l2: while (x_6727 < (x0_6720 + w_6722)) {
                if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_6727, y_6726)) as f64) == m_6719) {
                    self.f_blend_925_0((((y_6726 * 128) + x_6727) * 3), c_6724, a_6725);
                }
                x_6727 = x_6727 + 1;
            }
            y_6726 = y_6726 + 1;
        }
    }

    fn f_tat_935_1(&self, s_6033: i64) -> [f64; 6] {
        let mut s_2_9168: f64 = f64::NAN;
        s_2_9168 = ((((s_6033 % 179) + 179) % 179) as f64);;
        return self.g_TRK_5775.get((self.g_TRK_5775.len() - 1).min(i64f(m::floor((s_2_9168 * 2.0)))));
    }

    fn f_BULBS_1050(&self, S_6697: &R<S8>, M_6698: &R<S26>, T_6699: f64, dk_6700: f64, wn_6701: f64) {
        let mut i_6702: i64 = 0;
        let mut j_6703: f64 = f64::NAN;
        let mut a_6704: f64 = f64::NAN;
        let mut r_6705: i64 = 0;
        let mut u_6706: f64 = f64::NAN;
        let mut an_6707: f64 = f64::NAN;
        let mut c_6708: Arr<f64> = <Arr<f64>>::u();
        let mut g0_6709: f64 = f64::NAN;
        let mut g1_6710: f64 = f64::NAN;
        let mut g2_6711: f64 = f64::NAN;
        let mut z_6712: f64 = f64::NAN;
        let mut p_6713: [f64; 2] = <[f64; 2]>::u();
        let mut n_6714: i64 = 0;
        let mut sh__6715: f64 = f64::NAN;
        let mut si_6716: f64 = f64::NAN;
        let mut co_6717: f64 = f64::NAN;
        let mut h_6718: f64 = f64::NAN;
        let mut an_2_9501: f64 = f64::NAN;
        let mut i_3_9503: i64 = 0;
        let mut i_4_9504: i64 = 0;
        let mut i_5_9505: i64 = 0;
        let mut i_6_9506: i64 = 0;
        let mut i_7_9507: i64 = 0;
        let mut i_8_9508: i64 = 0;
        let mut i_9_9509: i64 = 0;
        let mut i_10_9510: f64 = f64::NAN;
        let mut a_3_9512: f64 = f64::NAN;
        let mut a_4_9513: f64 = f64::NAN;
        let mut a_5_9514: f64 = f64::NAN;
        let mut a_6_9515: f64 = f64::NAN;
        let mut r_3_9519: i64 = 0;
        let mut h_3_9521: f64 = f64::NAN;
        let mut h_4_9522: f64 = f64::NAN;
        let mut h_5_9523: f64 = f64::NAN;
        let mut c_3_9525: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9527: f64 = f64::NAN;
        let mut j_4_9528: f64 = f64::NAN;
        let mut u_3_9530: f64 = f64::NAN;
        let mut u_4_9531: f64 = f64::NAN;
        let mut u_5_9532: f64 = f64::NAN;
        let mut n_3_9534: i64 = 0;
        let mut p_3_9536: [f64; 6] = <[f64; 6]>::u();
        an_6707 = S_6697.wa_.get();
        g0_6709 = 1e-7;
        g1_6710 = 1e-7;
        g2_6711 = 1e-7;
        z_6712 = S_6697.fogv_.get();
        sh__6715 = (wn_6701 + (0.6 * (dk_6700 - wn_6701)));
        if (S_6697.bw_.get() > 0.01) {
            if (dk_6700 > 0.1) {
                i_6702 = 0;;
                'l1: while (i_6702 < 16) {
                    a_6704 = (an_6707 + (((i_6702 as f64) * 0.7853981633974483) / 2.0));;
                    si_6716 = m::sin(a_6704);;
                    co_6717 = m::cos(a_6704);;
                    r_6705 = 5;;
                    'l2: while (r_6705 < (25 - 2)) {
                        'c2: {
                            if ((i32i(i_6702) & i32i(1)) != 0) {
                                break 'c2;
                            }
                            h_6718 = (0.55 + (0.45 * m::sin(((((r_6705 as f64) * 0.3) - (T_6699 * 1.5)) + ((i32i(i_6702) & i32i(2)) as f64)))));;
                            c_6708 = self.f_SHOW_1033(&S_6697, ((i_6702 as f64) * 1.5), r_6705, T_6699, 1.0);;
                            j_6703 = (21.0 + ((r_6705 as f64) * co_6717));;
                            if (j_6703 < 0.0) {
                                break 'c2;
                            }
                            self.f_pd2_648_2(i64f(m::round((91.0 + ((r_6705 as f64) * si_6716)))), i64f(m::round(j_6703)), 3.09, &c_6708, (((((S_6697.bw_.get() * dk_6700) * h_6718) * 0.85) * self.f_ROW_1048(&S_6697, j_6703)) * (1.0 - (0.7 * z_6712))));
                        }
                        r_6705 = (r_6705 + 1);;
                    }
                    i_6702 = i_6702 + 1;
                }
            }
            i_3_9503 = 0;;
            'l3: while (i_3_9503 < 32) {
                'c3: {
                    if ((i_3_9503 % 4) == 0) {
                        break 'c3;
                    }
                    a_3_9512 = (an_6707 + (((i_3_9503 as f64) * 6.283185307179586) / 32.0));;
                    j_3_9527 = ((21.0 + (25.0 * m::cos(a_3_9512))) - 0.5);;
                    if (j_3_9527 < -1.0) {
                        break 'c3;
                    }
                    u_6706 = self.f_clamp_2_0(((S_6697.bw_.get() * 34.0) - (i_3_9503 as f64)), 0, 1);;
                    if (u_6706 < 0.02) {
                        break 'c3;
                    }
                    c_3_9525 = self.f_SHOW_1033(&S_6697, ((i_3_9503 as f64) * 0.75), 25, T_6699, sh__6715);;
                    self.g_BLB_5876.set(0, (c_3_9525.get(0) + (((255.0 - c_3_9525.get(0)) * 0.12) * dk_6700)));;
                    self.g_BLB_5876.set(1, (c_3_9525.get(1) + (((255.0 - c_3_9525.get(1)) * 0.12) * dk_6700)));;
                    self.g_BLB_5876.set(2, (c_3_9525.get(2) + (((255.0 - c_3_9525.get(2)) * 0.12) * dk_6700)));;
                    self.f_ONE_1049_0(&S_6697, ((91.0 + (25.0 * m::sin(a_3_9512))) - 0.5), j_3_9527, &self.g_BLB_5876, u_6706, 3.29, dk_6700, z_6712, 0.12);
                    g0_6709 = (g0_6709 + c_3_9525.get(0));;
                    g1_6710 = (g1_6710 + c_3_9525.get(1));;
                    g2_6711 = (g2_6711 + c_3_9525.get(2));;
                }
                i_3_9503 = i_3_9503 + 1;
            }
            i_4_9504 = 0;;
            'l4: while (i_4_9504 < 8) {
                a_4_9513 = (an_6707 + ((i_4_9504 as f64) * 0.7853981633974483));;
                self.f_ONE_1049_0(&S_6697, ((91.0 + (14.0 * m::sin(a_4_9513))) - 0.5), ((21.0 + (14.0 * m::cos(a_4_9513))) - 0.5), &self.f_SHOW_1033(&S_6697, ((i_4_9504 * 3) as f64), 14, T_6699, sh__6715), (self.f_clamp_2_0(((S_6697.bw_.get() * 34.0) - ((i_4_9504 * 4) as f64)), 0, 1) * dk_6700), 3.19, dk_6700, z_6712, 0.08);
                i_4_9504 = i_4_9504 + 1;
            }
            u_3_9530 = ((((S_6697.bw_.get() * dk_6700) * 0.22) * (1.0 - (0.4 * z_6712))) * S_6697.rwm_.get());;
            if (u_3_9530 > 0.02) {
                self.f_warm_652_1(91, 21, 34, u_3_9530, &Arr::<f64>::of(vec![(g0_6709 / 22.0), (g1_6710 / 24.0), (g2_6711 / 24.0)]));
            }
        }
        if (S_6697.bc_.get() > 0.01) {
            an_2_9501 = S_6697.ca_.get();;
            i_5_9505 = 0;;
            'l5: while (i_5_9505 < 12) {
                'c5: {
                    a_5_9514 = (an_2_9501 + ((((i_5_9505 as f64) + 0.5) * 6.283185307179586) / 12.0));;
                    if (m::cos(a_5_9514) < 0.12) {
                        break 'c5;
                    }
                    self.f_ONE_1049_1(&S_6697, ((29.0 + (17.0 * m::sin(a_5_9514))) - 0.5), 35, &self.g_BC_5751.get((if (((i_5_9505 + i64f(m::floor((if (dk_6700 > 0.5) { (T_6699 * 1.2) } else { 0.0 })))) % 2) != 0) { 0 } else { 3 })), self.f_clamp_2_0(((S_6697.bc_.get() * 13.0) - (i_5_9505 as f64)), 0, 1), 3.9, dk_6700, z_6712, 0.06);
                }
                i_5_9505 = i_5_9505 + 1;
            }
            u_4_9531 = (S_6697.bc_.get() * self.f_ROW_1048(&S_6697, 36.0));;
            self.f_warm_652_1(29, 44, 20, ((0.07 + (0.08 * dk_6700)) * u_4_9531), &Arr::of(vec![255.0, 156.0, 80.0]));
            if (dk_6700 > 0.1) {
                self.f_warm_652_1(29, 27, 15, ((0.12 * dk_6700) * u_4_9531), &Arr::of(vec![255.0, 128.0, 96.0]));
            }
        }
        if (S_6697.bs_.get() > 0.01) {
            n_6714 = 1;;
            'l6: while (n_6714 < 2) {
                i_6_9506 = 0;;
                'l7: while ((i_6_9506 as f64) < self.g_FST_5811.at(n_6714)[5]) {
                    p_6713 = self.f_fpt_989(&S_6697, n_6714, (((i_6_9506 as f64) + 0.5) / self.g_FST_5811.at(n_6714)[5]));;
                    h_3_9521 = (0.55 + (0.45 * self.f_smooth01_150(m::sin(((T_6699 * 2.4) - (((i_6_9506 + (n_6714 * 4)) as f64) * 1.05))), (-0.3), 0.6)));;
                    self.f_ONE_1049_0(&S_6697, (p_6713[0] - 0.5), (p_6713[1] + 1.0), &self.g_BC_5751.get(((i_6_9506 + (n_6714 * 2)) % 5)), (self.f_clamp_2_0((((S_6697.bs_.get() * 9.0) - (i_6_9506 as f64)) - (((n_6714 - 1) * 4) as f64)), 0, 1) * h_3_9521), 4.2, dk_6700, z_6712, 0.12);
                    i_6_9506 = i_6_9506 + 1;
                }
                n_6714 = n_6714 + 1;
            }
            i_7_9507 = 0;;
            'l8: while (i_7_9507 < 8) {
                h_4_9522 = (0.4 + (0.6 * self.f_smooth01_150(m::sin(((T_6699 * 1.9) - ((i_7_9507 as f64) * 0.8))), (-0.3), 0.6)));;
                self.f_ONE_1049_1(&S_6697, (if ((i32i(i_7_9507) & i32i(1)) != 0) { 8.0 } else { (-0.5) }), (30 + (i_7_9507 * 3)), &self.g_BC_5751.get((if ((i32i(i_7_9507) & i32i(1)) != 0) { 0 } else { 1 })), (self.f_clamp_2_0(((S_6697.bs_.get() * 9.0) - (i_7_9507 as f64)), 0, 1) * h_4_9522), 2.9, dk_6700, z_6712, 0.07);
                i_7_9507 = i_7_9507 + 1;
            }
            i_8_9508 = 0;;
            'l9: while (i_8_9508 < 5) {
                self.f_ONE_1049_2(&S_6697, ((48 + (i_8_9508 * 3)) - (if (i_8_9508 > 3) { 1 } else { 0 })), 45, &self.g_BC_5751.get((if ((i_8_9508 % 2) != 0) { 0 } else { 3 })), ((self.f_clamp_2_0(((S_6697.bs_.get() * 6.0) - (i_8_9508 as f64)), 0, 1) * (if ((i_8_9508 % 2) != 0) { 0.9 } else { 0.75 })) * 0.9), 4.22, dk_6700, z_6712, 0.05);
                i_8_9508 = i_8_9508 + 1;
            }
            u_5_9532 = (S_6697.bs_.get() * m::max(0.45, self.f_ROW_1048(&S_6697, 46.0)));;
            self.f_RECT_1051(M_6698.d[13].get(), 50, 46, 8, 4, [255.0, 196.0, 108.0], (0.75 * u_5_9532));
            self.f_warm_652_1(54, 48, 13, ((0.08 + (0.17 * dk_6700)) * u_5_9532), &Arr::of(vec![255.0, 160.0, 80.0]));
            if (dk_6700 > 0.05) {
                self.f_warm_652_1(4, 40, 12, (((0.13 * dk_6700) * S_6697.bs_.get()) * self.f_ROW_1048(&S_6697, 40.0)), &Arr::of(vec![255.0, 144.0, 80.0]));
            }
        }
        if (dk_6700 > 0.1) {
            i_9_9509 = 8;;
            'l10: while (i_9_9509 < 179) {
                'c10: {
                    p_3_9536 = self.f_tat_935_1(i_9_9509);;
                    if ((i_9_9509 > (162 - 4)) || (i_9_9509 < 10)) {
                        break 'c10;
                    }
                    h_5_9523 = (0.35 + (0.65 * self.f_smooth01_150(m::sin((((i_9_9509 as f64) * 0.12) - (T_6699 * 2.0))), 0.0, 0.8)));;
                    self.f_pd2_648_2(i64f(m::round(p_3_9536[0])), (i64f(m::round(p_3_9536[1])) + 1), (if tr(p_3_9536[5]) { 4.51 } else { 2.0 }), &self.g_BC_5751.get((if (((i32f(((i_9_9509 as f64) / 7.0)) | i32i(0)) % 2) != 0) { 0 } else { 1 })), (((h_5_9523 * dk_6700) * m::max(S_6697.bw_.get(), S_6697.bs_.get())) * self.f_ROW_1048(&S_6697, p_3_9536[1])));
                    if tr(p_3_9536[5]) {
                        self.f_pd2_648_2((i64f(m::round(p_3_9536[0])) + 1), (i64f(m::round(p_3_9536[1])) + 1), 4.51, &self.g_BC_5751.get((if (((i32f(((i_9_9509 as f64) / 7.0)) | i32i(0)) % 2) != 0) { 0 } else { 1 })), ((((h_5_9523 * dk_6700) * m::max(S_6697.bw_.get(), S_6697.bs_.get())) * self.f_ROW_1048(&S_6697, p_3_9536[1])) * 0.8));
                    }
                }
                i_9_9509 = (i_9_9509 + 7);;
            }
        }
        a_6_9515 = m::max(S_6697.bs_.get(), S_6697.P_.r().get(4));;
        if (a_6_9515 > 0.02) {
            i_10_9510 = (66.0 + (3.4 * m::sin(S_6697.lsw_.get())));;
            j_4_9528 = (38.0 + (3.4 * m::cos(S_6697.lsw_.get())));;
            n_3_9534 = (-3);;
            'l11: while (n_3_9534 < 4) {
                r_3_9519 = (-3);;
                'l12: while (r_3_9519 < 4) {
                    if ((self.g_B_4029.r().geti(self.f_pI_615_0((i64f(m::round(i_10_9510)) + r_3_9519), (i64f(m::round(j_4_9528)) + n_3_9534))) as f64) == M_6698.d[14].get()) {
                        self.f_blend_925_0((((((i64f(m::round(j_4_9528)) + n_3_9534) * 128) + i64f(m::round(i_10_9510))) + r_3_9519) * 3), [255.0, 236.0, 160.0], a_6_9515);
                    }
                    r_3_9519 = r_3_9519 + 1;
                }
                n_3_9534 = n_3_9534 + 1;
            }
            if (z_6712 > 0.03) {
                self.f_SOFT_1047_0(i64f(m::round(i_10_9510)), i64f(m::round(j_4_9528)), &self.g_BC_5751.get(0), ((0.6 * z_6712) * a_6_9515));
            }
            self.f_warm_652_0(i_10_9510, j_4_9528, i64f(m::round((10.0 + (8.0 * S_6697.P_.r().get(4))))), (a_6_9515 * ((0.08 + (0.22 * dk_6700)) + (0.12 * S_6697.P_.r().get(4)))), &Arr::of(vec![255.0, 176.0, 80.0]));
        }
    }

    fn f_LIGHTS_1052(&self, k_6728: &R<S12>, S_6729: &R<S8>, M_6730: &R<S26>, dk_6731: f64) {
        let l_g_SHT_5867 = self.g_SHT_5867.sl();
        let mut dt_6732: f64 = f64::NAN;
        let mut pg_6733: f64 = f64::NAN;
        let mut h_6734: f64 = f64::NAN;
        let mut a_6735: f64 = f64::NAN;
        let mut T_6736: f64 = f64::NAN;
        let mut wn_6737: f64 = f64::NAN;
        let mut u_6738: f64 = f64::NAN;
        let mut sh__6739: f64 = f64::NAN;
        let mut q_6740: f64 = f64::NAN;
        dt_6732 = k_6728.dt_.get();
        pg_6733 = S_6729.wi_.get();
        h_6734 = S_6729.H_.get();
        T_6736 = S_6729.T_.get();
        wn_6737 = k_6728.w3_.get()[2];
        sh__6739 = 0.0;
        if ((S_6729.P_.r().get(6) > 0.05) && (h_6734 == 0.0)) {
            sh__6739 = (self.f_smooth01_150((1.0 - l_g_SHT_5867.get(((5 * 88) + 60))), 0.05, 0.2) * S_6729.P_.r().get(6));;
        }
        {  let t0 = self.f_ap_922_1(S_6729.bw_.get(), m::max(vgf(&self.g_BUW_5746.atf(pg_6733), h_6734), sh__6739), (dt_6732 / (if ((sh__6739 > 0.0) || (pg_6733 == 6.0)) { 1.6 } else { 6.0 }))); S_6729.bw_.set(t0); };
        q_6740 = (if ((S_6729.P_.r().get(6) > 0.05) && (h_6734 == 0.0)) { (self.f_smooth01_150((1.0 - l_g_SHT_5867.get(((5 * 29) + 60))), 0.05, 0.2) * S_6729.P_.r().get(6)) } else { 0.0 });;
        {  let t1 = self.f_ap_922_1(S_6729.bc_.get(), m::max(vgf(&self.g_BUC_5747.atf(pg_6733), h_6734), q_6740), (dt_6732 / (if (pg_6733 == 6.0) { 1.6 } else { 5.0 }))); S_6729.bc_.set(t1); };
        {  let t2 = self.f_ap_922_1(S_6729.bs_.get(), vgf(&self.g_BUS_5748.atf(pg_6733), h_6734), (dt_6732 / 5.0)); S_6729.bs_.set(t2); };
        if (S_6729.P_.r().get(4) > 0.4) {
            S_6729.stm_.set(((S_6729.stm_.get() + dt_6732) % 26.0));;
            u_6738 = S_6729.stm_.get();;
            S_6729.cut_.set((if (u_6738 < 7.0) { -10.0 } else { (if (u_6738 < 13.0) { (-10.0 + ((70.0 * (u_6738 - 7.0)) / 6.0)) } else { (if (u_6738 < 22.0) { 60.0 } else { (60.0 - ((70.0 * (u_6738 - 22.0)) / 4.0)) }) }) }));;
        } else {
            S_6729.stm_.set(5.0);;
            {  let t3 = (if (S_6729.cut_.get().is_nan()) { -10.0 } else { self.f_ap_922_0(S_6729.cut_.get(), (-10), (dt_6732 * 14.0)) }); S_6729.cut_.set(t3); };
        }
        {  let t4 = ((0.5 * self.f_ROW_1048(&S_6729, 10.0)) + (0.5 * self.f_ROW_1048(&S_6729, 34.0))); S_6729.rwm_.set(t4); };
        a_6735 = (0.3 + (0.6 * dk_6731));;
        self.f_L_IN_1006(((S_6729.bw_.get() * a_6735) * S_6729.rwm_.get()), ((S_6729.bc_.get() * (0.55 + (0.4 * dk_6731))) * m::max(0.15, self.f_ROW_1048(&S_6729, 36.0))), ((S_6729.bs_.get() * (0.55 + (0.4 * dk_6731))) * m::max(0.4, self.f_ROW_1048(&S_6729, 42.0))));
        if (dk_6731 > 0.05) {
            self.f_POOL1_1031(29, 24, (((S_6729.bc_.get() * dk_6731) * 0.5) * self.f_ROW_1048(&S_6729, 44.0)));
            self.f_POOL1_1031(91, 30, (((S_6729.bw_.get() * dk_6731) * 0.42) * S_6729.rwm_.get()));
            self.f_POOL1_1031(58, 14, ((S_6729.bs_.get() * dk_6731) * 0.45));
            self.f_POOL1_1031(4, 12, (((S_6729.bs_.get() * dk_6731) * 0.4) * self.f_ROW_1048(&S_6729, 44.0)));
        }
        self.f_SNOWS_1053(&k_6728, &S_6729, dk_6731);
        self.f_BULBS_1050(&S_6729, &M_6730, T_6736, dk_6731, wn_6737);
    }

    fn f_pd2_648_3(&self, x_4446: i64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = x_4446;;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_4(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_5(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_PUFF_1055(&self, S_6768: &R<S8>, k_6769: &R<S12>, c_6770: [f64; 3], a_6771: f64) {
        let mut j_6772: i64 = 0;
        let mut y_6773: f64 = f64::NAN;
        let mut x_6774: i64 = 0;
        let mut w_6775: f64 = f64::NAN;
        let mut T_6776: f64 = f64::NAN;
        let mut wn_6777: f64 = f64::NAN;
        let mut u_6778: f64 = f64::NAN;
        let mut b_6779: f64 = f64::NAN;
        let mut cx_6780: f64 = f64::NAN;
        let mut h_6781: i64 = 0;
        let mut n_6782: i64 = 0;
        let mut i_6783: i64 = 0;
        let mut q_6784: R<S29> = <R<S29>>::u();
        T_6776 = S_6768.T_.get();
        wn_6777 = (0.12 + ((1.5 * S_6768.gst_.get()) * (0.4 + (0.8 * self.f_GU_983_1(&S_6768, 54)))));
        u_6778 = (T_6776 % 9.0);
        b_6779 = (self.f_smooth01_150(u_6778, 0.0, 1.0) * (1.0 - self.f_smooth01_150(u_6778, 2.4, 5.5)));
        n_6782 = (9 + i64f(m::round((8.0 * b_6779))));
        j_6772 = 0;;
        'l1: while (j_6772 < n_6782) {
            y_6773 = (39.0 - ((j_6772 as f64) * (1.0 - (0.4 * m::min(1.0, S_6768.gst_.get())))));;
            cx_6780 = ((54.0 + ((wn_6777 * m::pow((j_6772 as f64), 1.15)) * 0.6)) + ((0.2 + (0.07 * (j_6772 as f64))) * m::sin(((T_6776 * 1.2) - ((j_6772 as f64) * 0.45)))));;
            w_6775 = (0.5 + ((j_6772 as f64) * (0.12 + (0.16 * b_6779))));;
            h_6781 = i64f(m::floor(((j_6772 as f64) - (T_6776 * 5.0))));;
            x_6774 = i64f(m::round(((cx_6780 - w_6775) - self.f_hsh_84_0(((h_6781 as f64) * 1.7)))));;
            'l2: while ((x_6774 as f64) <= ((cx_6780 + w_6775) + self.f_hsh_84_0(((h_6781 as f64) * 2.9)))) {
                self.f_pd2_648_3(x_6774, y_6773, 4, c_6770, (((a_6771 * (0.5 + (0.5 * b_6779))) * (1.0 - ((j_6772 as f64) / (n_6782 as f64)))) * (0.7 + (0.3 * self.f_hsh_84_0((((h_6781 as f64) * 3.1) + (x_6774 as f64)))))));
                x_6774 = x_6774 + 1;
            }
            j_6772 = j_6772 + 1;
        }
        if (((((u_6778 < 0.7) && !false) && (S_6768.gst_.get() < 1.2)) && ((((S_6768.P_.r().get(2) + S_6768.P_.r().get(8)) + S_6768.P_.r().get(9)) + S_6768.P_.r().get(10)) < 0.3)) && (self.f_rU_134() < (k_6769.dt_.get() * 13.0))) {
            let _ = S_6768.pf_.get().push({ let t0: f64 = (54.0 + self.f_rR_135_0((-1), 1)); let t1: f64 = 39.0; let t2: f64 = (self.f_rR_135_0((-9), 9) + (10.0 * S_6768.gst_.get())); let t3: f64 = self.f_rR_135_0((-32), (-18)); let t4: f64 = 1e-7; R::new(S29 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4) }) });
        }
        i_6783 = (S_6768.pf_.r().len() - 1);;
        'l3: while (i_6783 >= 0) {
            'c3: {
                q_6784 = S_6768.pf_.r().get(i_6783);;
                {  let t5 = q_6784.t_.get(); let t6 = (t5 + k_6769.dt_.get()); q_6784.t_.set(t6);  };
                {  let t7 = q_6784.vy_.get(); let t8 = (t7 + (60.0 * k_6769.dt_.get())); q_6784.vy_.set(t8);  };
                {  let t9 = q_6784.x_.get(); let t10 = (t9 + (q_6784.vx_.get() * k_6769.dt_.get())); q_6784.x_.set(t10);  };
                {  let t11 = q_6784.y_.get(); let t12 = (t11 + (q_6784.vy_.get() * k_6769.dt_.get())); q_6784.y_.set(t12);  };
                if (q_6784.y_.get() > 56.0) {
                    let _ = S_6768.pf_.r().splice((i_6783 as f64), 1.0, vec![]);
                    break 'c3;
                }
                self.f_pd2_648_4(q_6784.x_.get(), q_6784.y_.get(), 99, [255.0, 251.0, 232.0], 1);
                self.f_pd2_648_4((q_6784.x_.get() + 1.0), q_6784.y_.get(), 99, [255.0, 233.0, 168.0], 1);
                self.f_pd2_648_5(q_6784.x_.get(), (q_6784.y_.get() + 1.0), 99, [255.0, 233.0, 168.0], 0.9);
            }
            i_6783 = i_6783 - 1;
        }
    }

    fn f_gpx_1020_3(&self, x_6471: f64, y_6472: f64, c_6473: &Arr<f64>, a_6474: f64) {
        let mut x_2_9420: i64 = 0;
        let mut y_2_9421: i64 = 0;
        x_2_9420 = i64f(m::floor(x_6471));;
        y_2_9421 = i64f(m::floor(y_6472));;
        if ((((x_2_9420 < 0) || (y_2_9421 < 0)) || (x_2_9420 > 127)) || (y_2_9421 > 63)) {
            return;
        }
        if (self.g_GND_5826.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9420, y_2_9421))) == 1) {
            self.f_blend_925_1((((y_2_9421 * 128) + x_2_9420) * 3), &c_6473, a_6474);
        }
    }

    fn f_PUDDLES_1027(&self, S_6512: &R<S8>, sky_6513: &Arr<f64>, u_6514: f64, T_6515: f64, ice_6516: f64, lit_6517: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6518: i64 = 0;
        let mut p_6519: [f64; 3] = <[f64; 3]>::u();
        let mut x_6520: f64 = f64::NAN;
        let mut y_6521: f64 = f64::NAN;
        let mut w_6522: f64 = f64::NAN;
        let mut c_6523: Arr<f64> = <Arr<f64>>::u();
        let mut dy_6524: i64 = 0;
        let mut o_6525: i64 = 0;
        let mut yy_6526: i64 = 0;
        i_6518 = 0;;
        'l1: while (i_6518 < 5) {
            p_6519 = self.g_PUD_5875.get(i_6518);;
            dy_6524 = (-1);;
            'l2: while (dy_6524 <= 1) {
                w_6522 = (((p_6519[2] * m::min(1.0, u_6514)) * (if (dy_6524 != 0) { 0.6 } else { 1.0 })) + (1.2 * self.f_hsh_84_1((((i_6518 * 3) + dy_6524) + 5))));;
                x_6520 = (-w_6522);;
                'l3: while (x_6520 <= w_6522) {
                    y_6521 = (p_6519[1] + (dy_6524 as f64));;
                    c_6523 = (if ((m::abs(x_6520) > (w_6522 - 1.2)) && (ice_6516 > 0.3)) { self.g_ICE_5832.clone() } else { sky_6513.clone() });;
                    self.f_gpx_1020_3((p_6519[0] + x_6520), y_6521, &c_6523, (0.8 * m::min(1.0, (u_6514 * 1.5))));
                    if ((lit_6517 > 0.05) && (c_6523.clone().same(&sky_6513.clone()))) {
                        yy_6526 = (50 - (dy_6524 * 7));;
                        o_6525 = (((yy_6526 * 128) + self.f_clamp_2_1(i64f(m::round(((p_6519[0] + x_6520) + m::sin(((T_6515 * 1.4) + ((dy_6524 * 2) as f64)))))), 0, 127)) * 3);;
                        self.f_gpx_1020_0((p_6519[0] + x_6520), y_6521, [(l_g_fb_5.geti(o_6525) as f64), (l_g_fb_5.geti((o_6525 + 1)) as f64), (l_g_fb_5.geti((o_6525 + 2)) as f64)], ((lit_6517 * 0.9) * m::min(1.0, u_6514)));
                    }
                    x_6520 = x_6520 + 1.0;
                }
                dy_6524 = dy_6524 + 1;
            }
            i_6518 = i_6518 + 1;
        }
    }

    fn f_RIVA_1022(&self, yy_6485: i64, u_6486: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RRW_5869 = self.g_RRW_5869.sl();
        let mut o_6487: i64 = 0;
        let mut p_6488: i64 = 0;
        let mut q_6489: i64 = 0;
        let mut r_6490: i64 = 0;
        let mut e_6491: i64 = 0;
        let mut f_6492: i64 = 0;
        let mut g_6493: i64 = 0;
        p_6488 = ((1.max((yy_6485 - 3)) * 128) * 3);
        q_6489 = ((1.max(yy_6485) * 128) * 3);
        r_6490 = ((1.max((yy_6485 + 3)) * 128) * 3);
        o_6487 = 0;;
        'l1: while (o_6487 < (128 * 3)) {
            e_6491 = l_g_fb_5.geti((p_6488 + o_6487));;
            f_6492 = l_g_fb_5.geti((q_6489 + o_6487));;
            g_6493 = l_g_fb_5.geti((r_6490 + o_6487));;
            l_g_RRW_5869.set(o_6487, ((((((e_6491 + f_6492) + g_6493) as f64) / 3.0) * (1.0 - u_6486)) + ((e_6491.max(f_6492).max(g_6493) as f64) * u_6486)));;
            o_6487 = o_6487 + 1;
        }
    }

    fn f_RIVB_1023(&self, j_6494: i64) {
        let l_g_RRW_5869 = self.g_RRW_5869.sl();
        let l_g_RSM_5870 = self.g_RSM_5870.sl();
        let mut x_6495: i64 = 0;
        let mut c_6496: f64 = f64::NAN;
        let mut n_6497: i64 = 0;
        let mut x_2_9427: i64 = 0;
        c_6496 = 1e-7;
        x_6495 = 0;;
        'l1: while (x_6495 < 3) {
            c_6496 = (c_6496 + l_g_RRW_5869.get(((x_6495 * 3) + j_6494)));;
            x_6495 = x_6495 + 1;
        }
        x_2_9427 = 0;;
        'l2: while (x_2_9427 < 128) {
            if ((x_2_9427 + 3) < 128) {
                c_6496 = (c_6496 + l_g_RRW_5869.get((((x_2_9427 + 3) * 3) + j_6494)));;
            }
            if (x_2_9427 > 3) {
                c_6496 = (c_6496 - l_g_RRW_5869.get((((x_2_9427 - 4) * 3) + j_6494)));;
            }
            n_6497 = (((128 - 1).min((x_2_9427 + 3)) - 0.max((x_2_9427 - 3))) + 1);;
            l_g_RSM_5870.set(((x_2_9427 * 3) + j_6494), (c_6496 / (n_6497 as f64)));;
            x_2_9427 = x_2_9427 + 1;
        }
    }

    fn f_RIVC_1038(&self, y_6598: i64, w_6599: f64, a_6600: f64, riv_6601: f64, r2_6602: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RSM_5870 = self.g_RSM_5870.sl();
        let mut x_6603: i64 = 0;
        let mut i_6604: i64 = 0;
        let mut o_6605: i64 = 0;
        let mut sx_6606: i64 = 0;
        i_6604 = self.f_pI_615_0(36, y_6598);
        o_6605 = (((y_6598 * 128) + 36) * 3);
        x_6603 = 36;;
        'l1: while (x_6603 < 128) {
            'c1: {
                if (((self.g_B_4029.r().geti(i_6604) as f64) != riv_6601) && ((self.g_B_4029.r().geti(i_6604) as f64) != r2_6602)) {
                    break 'c1;
                }
                sx_6606 = (self.f_clamp_2_1(i64f(m::round(((x_6603 as f64) + w_6599))), 0, 127) * 3);;
                { let t0 = o_6605; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((l_g_RSM_5870.get(sx_6606) - (l_g_fb_5.geti(o_6605) as f64)) * a_6600)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (o_6605 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((l_g_RSM_5870.get((sx_6606 + 1)) - (l_g_fb_5.geti((o_6605 + 1)) as f64)) * a_6600)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (o_6605 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((l_g_RSM_5870.get((sx_6606 + 2)) - (l_g_fb_5.geti((o_6605 + 2)) as f64)) * a_6600)); l_g_fb_5.set(t6, t8);  };
            }
            x_6603 = x_6603 + 1; i_6604 = i_6604 + 1; o_6605 = (o_6605 + 3);;
        }
    }

    fn f_rpx_1025_0(&self, S_6502: &R<S8>, x_6503: i64, y_6504: i64, c_6505: [f64; 3], a_6506: f64) {
        let mut x_2_9429: i64 = 0;
        let mut y_2_9430: i64 = 0;
        x_2_9429 = x_6503;;
        y_2_9430 = y_6504;;
        if ((((x_2_9429 < 0) || (y_2_9430 < 0)) || (x_2_9429 > 127)) || (y_2_9430 > 63)) {
            return;
        }
        if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9429, y_2_9430)) as f64) == S_6502.M_.r().d[56].get()) {
            self.f_blend_925_0((((y_2_9430 * 128) + x_2_9429) * 3), c_6505, a_6506);
        }
    }

    fn f_RIVG_1024(&self, S_6498: &R<S8>, x_6499: i64, y_6500: i64, sky_6501: [f64; 3]) {
        self.f_rpx_1025_0(&S_6498, x_6499, y_6500, sky_6501, (0.42 * m::sin(((((x_6499 - 38) as f64) / 92.0) * 3.141592653589793))));
    }

    fn f_RIVER_1021(&self, S_6475: &R<S8>, T_6476: f64, v_6477: f64, ice_6478: f64, sky_6479: [f64; 3], mxw_6480: f64) {
        let mut y_6481: i64 = 0;
        let mut i_6482: i64 = 0;
        let mut j_6483: i64 = 0;
        let mut n_6484: i64 = 0;
        y_6481 = 58;;
        'l1: while (y_6481 < 64) {
            self.f_RIVA_1022(i64f(m::round(((50.0 - (((y_6481 - 58) as f64) * 8.4)) - m::sin(((T_6476 * 0.5) + (y_6481 as f64)))))), mxw_6480);
            self.f_RIVB_1023(0);
            self.f_RIVB_1023(1);
            self.f_RIVB_1023(2);
            self.f_RIVC_1038(y_6481, ((1.6 * m::sin((((y_6481 as f64) * 2.1) + (T_6476 * 0.9)))) + (0.8 * m::sin((((y_6481 as f64) * 4.7) - (T_6476 * 1.3))))), (v_6477 * (1.0 - ice_6478)), S_6475.M_.r().d[56].get(), S_6475.M_.r().d[15].get());
            y_6481 = y_6481 + 1;
        }
        i_6482 = 0;;
        'l2: while (i_6482 < 11) {
            n_6484 = (4 + ((i_6482 % 4) * 2));;
            j_6483 = 0;;
            'l3: while (j_6483 < n_6484) {
                self.f_RIVG_1024(&S_6475, ((40 + (((i_6482 * 37) + i64f(m::floor((T_6476 * (1.2 + (((i_6482 % 3) as f64) * 0.5)))))) % 92)) + j_6483), (59 + ((i_6482 * 3) % 5)), sky_6479);
                j_6483 = j_6483 + 1;
            }
            i_6482 = i_6482 + 1;
        }
    }

    fn f_rpx_1025_1(&self, S_6502: &R<S8>, x_6503: f64, y_6504: i64, c_6505: [f64; 3], a_6506: f64) {
        let mut x_2_9429: i64 = 0;
        let mut y_2_9430: i64 = 0;
        x_2_9429 = i64f(m::floor(x_6503));;
        y_2_9430 = y_6504;;
        if ((((x_2_9429 < 0) || (y_2_9430 < 0)) || (x_2_9429 > 127)) || (y_2_9430 > 63)) {
            return;
        }
        if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9429, y_2_9430)) as f64) == S_6502.M_.r().d[56].get()) {
            self.f_blend_925_0((((y_2_9430 * 128) + x_2_9429) * 3), c_6505, a_6506);
        }
    }

    fn f_WAVE_1026(&self, S_6507: &R<S8>, x_6508: f64, y_6509: i64, a_6510: f64, hi_6511: [f64; 3]) {
        self.f_rpx_1025_1(&S_6507, x_6508, y_6509, hi_6511, a_6510);
        self.f_rpx_1025_1(&S_6507, (x_6508 + 1.0), y_6509, hi_6511, a_6510);
        self.f_rpx_1025_1(&S_6507, (x_6508 - 1.0), y_6509, hi_6511, (a_6510 * 0.8));
        self.f_rpx_1025_1(&S_6507, (x_6508 - 2.0), (y_6509 + 1), hi_6511, (a_6510 * 0.5));
        self.f_rpx_1025_1(&S_6507, (x_6508 - 3.0), (y_6509 + 1), hi_6511, (a_6510 * 0.35));
        self.f_rpx_1025_1(&S_6507, (x_6508 + 1.0), (y_6509 + 1), self.g_NSL_5835, (a_6510 * 0.3));
        self.f_rpx_1025_1(&S_6507, x_6508, (y_6509 + 1), self.g_NSL_5835, (a_6510 * 0.3));
    }

    fn f_wpx_1046(&self, M_6673: &R<S26>, x_6674: i64, y_6675: i64, c_6676: [f64; 3], a_6677: f64) {
        let mut x_2_9490: i64 = 0;
        let mut y_2_9491: i64 = 0;
        x_2_9490 = x_6674;;
        y_2_9491 = y_6675;;
        if (((((x_2_9490 < 0) || (y_2_9491 < 0)) || (x_2_9490 > 127)) || (y_2_9491 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9490, y_2_9491)) as f64) != M_6673.d[15].get())) {
            return;
        }
        self.f_blend_925_0((((y_2_9491 * 128) + x_2_9490) * 3), c_6676, a_6677);
    }

    fn f_rpx_1025_2(&self, S_6502: &R<S8>, x_6503: i64, y_6504: i64, c_6505: &Arr<f64>, a_6506: f64) {
        let mut x_2_9429: i64 = 0;
        let mut y_2_9430: i64 = 0;
        x_2_9429 = x_6503;;
        y_2_9430 = y_6504;;
        if ((((x_2_9429 < 0) || (y_2_9430 < 0)) || (x_2_9429 > 127)) || (y_2_9430 > 63)) {
            return;
        }
        if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9429, y_2_9430)) as f64) == S_6502.M_.r().d[56].get()) {
            self.f_blend_925_1((((y_2_9430 * 128) + x_2_9429) * 3), &c_6505, a_6506);
        }
    }

    fn f_RIVX_1045(&self, S_6657: &R<S8>, M_6658: &R<S26>, T_6659: f64, dt_6660: f64, sky_6661: &Arr<f64>, hi_6662: [f64; 3], w1_6663: f64, w2_6664: f64, dc_6665: &Arr<f64>) {
        let mut P_6666: Arr<f64> = <Arr<f64>>::u();
        let mut G_6667: Arr<f64> = <Arr<f64>>::u();
        let mut x_6668: f64 = f64::NAN;
        let mut y_6669: i64 = 0;
        let mut i_6670: i64 = 0;
        let mut u_6671: f64 = f64::NAN;
        let mut w_6672: f64 = f64::NAN;
        let mut u_2_9481: f64 = f64::NAN;
        let mut x_3_9484: i64 = 0;
        let mut x_4_9485: i64 = 0;
        let mut y_3_9487: i64 = 0;
        let mut y_4_9488: i64 = 0;
        P_6666 = S_6657.P_.get();
        G_6667 = S_6657.G_.get();
        u_6671 = ((S_6657.wd_.get() * (1.0 - P_6666.get(11))) * (1.0 - (0.7 * P_6666.get(4))));;
        if (u_6671 > 0.05) {
            i_6670 = 0;;
            'l1: while (i_6670 < 9) {
                x_6668 = (((((i_6670 * 31) as f64) + (T_6659 * ((9 + ((i_6670 % 3) * 2)) as f64))) % 104.0) + 34.0);;
                y_6669 = (59 + ((i_6670 * 7) % 5));;
                self.f_WAVE_1026(&S_6657, x_6668, y_6669, (u_6671 * m::sin((((x_6668 - 34.0) / 104.0) * 3.141592653589793))), hi_6662);
                i_6670 = i_6670 + 1;
            }
        }
        if (S_6657.wtl_.get() > 0.2) {
            x_3_9484 = 58;;
            'l2: while (x_3_9484 < 127) {
                'c2: {
                    y_3_9487 = 53;;
                    'l3: while ((y_3_9487 < 63) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9484, y_3_9487)) as f64) != M_6658.d[15].get())) {
                        y_3_9487 = y_3_9487 + 1;
                    }
                    if (y_3_9487 > 62) {
                        break 'c2;
                    }
                    w_6672 = self.f_SAW_993((((x_3_9484 as f64) + (T_6659 * -8.0)) / 17.0));;
                    self.f_wpx_1046(&M_6658, x_3_9484, y_3_9487, hi_6662, (0.4 + ((0.5 * P_6666.get(4)) * (if (w_6672 > 0.6) { 1.0 } else { 0.3 }))));
                    if ((((((x_3_9484 as f64) + (T_6659 * 9.0)) % 13.0) + 13.0) % 13.0) < 5.0) {
                        self.f_wpx_1046(&M_6658, x_3_9484, (y_3_9487 + 2), hi_6662, 0.4);
                    }
                    if ((P_6666.get(4) > 0.1) && (w_6672 > 0.82)) {
                        self.f_wpx_1046(&M_6658, x_3_9484, (y_3_9487 + 1), self.g_WHT_5830, (P_6666.get(4) * 0.7));
                        if (self.f_hsh_84_0((((x_3_9484 as f64) * 1.7) + (i64f(m::floor((T_6659 * 3.0))) as f64))) > 0.5) {
                            self.f_pd2_648_1((x_3_9484 - 1), (y_3_9487 - 1), 4.58, self.g_WHT_5830, (0.7 * P_6666.get(4)));
                        }
                    }
                }
                x_3_9484 = x_3_9484 + 1;
            }
        }
        if ((G_6667.get(3) > 0.05) || (G_6667.get(10) > 0.05)) {
            u_2_9481 = ((G_6667.get(3) * 0.85) + (G_6667.get(10) * 0.4));;
            x_4_9485 = 36;;
            'l4: while (x_4_9485 < 128) {
                y_4_9488 = 57;;
                'l5: while (y_4_9488 < 64) {
                    if ((y_4_9488 as f64) < (((self.f_sh_923_0(x_4_9485) + 1.0) + (2.4 * self.f_torn_737((((x_4_9485 as f64) * 0.31) + 5.0)))) + (2.6 * G_6667.get(3)))) {
                        self.f_rpx_1025_2(&S_6657, x_4_9485, y_4_9488, &self.g_ICE_5832, u_2_9481);
                    }
                    y_4_9488 = y_4_9488 + 1;
                }
                x_4_9485 = x_4_9485 + 1;
            }
        }
    }

    fn f_gpx_1020_4(&self, x_6471: i64, y_6472: i64, c_6473: &Arr<f64>, a_6474: f64) {
        let mut x_2_9420: i64 = 0;
        let mut y_2_9421: i64 = 0;
        x_2_9420 = x_6471;;
        y_2_9421 = y_6472;;
        if ((((x_2_9420 < 0) || (y_2_9421 < 0)) || (x_2_9420 > 127)) || (y_2_9421 > 63)) {
            return;
        }
        if (self.g_GND_5826.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9420, y_2_9421))) == 1) {
            self.f_blend_925_1((((y_2_9421 * 128) + x_2_9420) * 3), &c_6473, a_6474);
        }
    }

    fn f_MIRR_1075(&self, S_6953: &R<S8>, T_6954: f64, a_6955: f64, dk_6956: f64) {
        let mut i_6957: i64 = 0;
        let mut y_6958: i64 = 0;
        let mut x_6959: f64 = f64::NAN;
        let mut q_6960: f64 = f64::NAN;
        let mut c_6961: Arr<f64> = <Arr<f64>>::u();
        let mut p_6962: i64 = 0;
        let mut an_6963: f64 = f64::NAN;
        let mut w_6964: f64 = f64::NAN;
        let mut i_2_9631: i64 = 0;
        let mut an_2_9632: f64 = f64::NAN;
        let mut x_3_9635: i64 = 0;
        let mut y_3_9639: i64 = 0;
        let mut p_3_9642: i64 = 0;
        i_6957 = 0;;
        'l1: while (i_6957 < 14) {
            'c1: {
                an_6963 = (S_6953.wa_.get() + (((i_6957 as f64) * 6.283185307179586) / 14.0));;
                if (m::cos(an_6963) < (-0.8)) {
                    break 'c1;
                }
                x_6959 = (91.0 + (25.0 * m::sin(an_6963)));;
                c_6961 = self.f_SHOW_1033(&S_6953, ((i_6957 as f64) * 1.7), 25, T_6954, (if tr(S_6953.H_.get()) { 1.0 } else { 0.4 }));;
                q_6960 = ((self.f_clamp_2_0(((S_6953.bw_.get() * 34.0) - (i_6957 as f64)), 0, 1) * a_6955) * (0.65 + (0.35 * m::cos(an_6963))));;
                y_6958 = 55;;
                'l2: while (y_6958 < 64) {
                    w_6964 = m::sin(((((y_6958 as f64) * 2.3) + (T_6954 * 2.1)) + ((i_6957 as f64) * 1.7)));;
                    p_6962 = i64f(m::round((x_6959 + (0.9 * w_6964))));;
                    an_2_9632 = (q_6960 * (1.0 - (0.06 * ((y_6958 - 55) as f64))));;
                    if (y_6958 > 56) {
                        self.f_rpx_1025_2(&S_6953, p_6962, y_6958, &c_6961, an_2_9632);
                        if (w_6964 > 0.0) {
                            self.f_rpx_1025_2(&S_6953, (p_6962 + 1), y_6958, &c_6961, (an_2_9632 * 0.7));
                        }
                    }
                    if ((y_6958 < 58) && (((p_6962 - 68).abs() < 6) || ((p_6962 - 98).abs() < 7))) {
                        self.f_gpx_1020_4(p_6962, y_6958, &c_6961, an_2_9632);
                        self.f_gpx_1020_4((p_6962 + 1), y_6958, &c_6961, (an_2_9632 * 0.7));
                    }
                    y_6958 = y_6958 + 1;
                }
            }
            i_6957 = i_6957 + 1;
        }
        y_3_9639 = 57;;
        'l3: while (y_3_9639 < 60) {
            p_3_9642 = (13 - (4 * (y_3_9639 - 58).abs()));;
            x_3_9635 = (-p_3_9642);;
            'l4: while (x_3_9635 <= p_3_9642) {
                i_2_9631 = i64f(m::floor(((((x_3_9635 + 40) as f64) + (1.2 * m::sin((((y_3_9639 * 2) as f64) + (T_6954 * 1.6))))) / 3.0)));;
                if ((i_2_9631 % 2) != 0) {
                    self.f_gpx_1020_4((27 + x_3_9635), y_3_9639, &self.g_BC_5751.get((if (y_3_9639 == 58) { 0 } else { 3 })), (((a_6955 * S_6953.bc_.get()) * (1.0 - (0.7 * dk_6956))) * 0.75));
                }
                x_3_9635 = x_3_9635 + 1;
            }
            y_3_9639 = y_3_9639 + 1;
        }
    }

    fn f_floorAt_1067(&self, x_6881: f64, d_6882: f64) -> f64 {
        let l_g_TOPY_5787 = self.g_TOPY_5787.sl();
        let mut x_2_9604: i64 = 0;
        x_2_9604 = self.f_clamp_2_1(i64f(m::floor(x_6881)), 0, 127);;
        return (if ((l_g_TOPY_5787.get(x_2_9604) > 50.0) || ((x_2_9604 > 65) && (d_6882 > 0.6))) { (if (x_2_9604 > 58) { (56.0 + (d_6882 * 3.0)) } else { (56.0 + (d_6882 * 2.0)) }) } else { l_g_TOPY_5787.get(x_2_9604) });
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_wetp_1060(&self, x_6831: f64, y_6832: f64) -> bool {
        let mut x_2_9584: i64 = 0;
        let mut y_2_9585: i64 = 0;
        x_2_9584 = i64f(m::floor(x_6831));;
        y_2_9585 = i64f(m::floor(y_6832));;
        return (((((x_2_9584 < 0) || (y_2_9585 < 0)) || (x_2_9584 > 127)) || (y_2_9585 > 63)) || !(self.g_DRY_5788.r().geti(((y_2_9585 * 128) + x_2_9584)) != 0));
    }

    fn f_ongon_1061(&self, x_6833: f64, y_6834: f64) -> bool {
        let mut q_6835: f64 = f64::NAN;
        let mut x_2_9586: i64 = 0;
        let mut y_2_9587: i64 = 0;
        x_2_9586 = i64f(m::floor(x_6833));;
        y_2_9587 = i64f(m::floor(y_6834));;
        if ((((x_2_9586 < 60) || (y_2_9587 < 0)) || (x_2_9586 > 127)) || (y_2_9587 > 63)) {
            return false;
        }
        q_6835 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9586, y_2_9587)));;
        return ((q_6835 > 3.44) && (q_6835 < 3.55));
    }

    fn f_F_RAIN_1062(&self, k_6836: &R<S12>, S_6837: &R<S8>, sl_6838: f64, am_6839: f64, len_6840: i64, hi_6841: &Arr<f64>, shc_6842: &Arr<f64>) {
        let mut P_6843: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6844: f64 = f64::NAN;
        let mut i_6845: i64 = 0;
        let mut j_6846: i64 = 0;
        let mut r_6847: R<S30> = <R<S30>>::u();
        let mut x_6848: f64 = f64::NAN;
        let mut y_6849: f64 = f64::NAN;
        let mut D_6850: f64 = f64::NAN;
        let mut g_6851: f64 = f64::NAN;
        P_6843 = S_6837.P_.get();
        dt_6844 = k_6836.dt_.get();
        i_6845 = 0;;
        'l1: while (i_6845 < 110) {
            'c1: {
                r_6847 = S_6837.rn_.r().get(i_6845);;
                if ((!r_6847.on_.get() && (r_6847.y_.get() > 0.0)) && (am_6839 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6847.y_.get(); let t1 = (t0 + ((dt_6844 * ((62.0 + (34.0 * P_6843.get(8))) + (24.0 * P_6843.get(4)))) * r_6847.s_.get())); r_6847.y_.set(t1);  };
                {  let t2 = r_6847.x_.get(); let t3 = (t2 + ((dt_6844 * sl_6838) * 70.0)); r_6847.x_.set(t3);  };
                g_6851 = (if tr(r_6847.d_.get()) { self.f_floorAt_1067(r_6847.x_.get(), (r_6847.d_.get() - 1.0)) } else { 62.0 });;
                if (r_6847.y_.get() > g_6851) {
                    if (((r_6847.on_.get() && tr(r_6847.d_.get())) && (r_6847.y_.get() > 4.0)) && (self.f_rU_134() < 0.8)) {
                        let _ = S_6837.rg_.r().push(Arr::<f64>::of(vec![(r_6847.x_.get() + 1e-7), m::min(62.0, g_6851), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6847.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-30.0 * sl_6838) - 6.0), 130); r_6847.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6839); r_6847.on_.set(t6); };
                }
                if !r_6847.on_.get() {
                    break 'c1;
                }
                D_6850 = (if tr(r_6847.d_.get()) { 99.0 } else { 1.9 });;
                j_6846 = 0;;
                'l2: while (j_6846 < len_6840) {
                    'c2: {
                        x_6848 = (r_6847.x_.get() - (sl_6838 * (j_6846 as f64)));;
                        y_6849 = (r_6847.y_.get() - (j_6846 as f64));;
                        if ((!self.f_wetp_1060(x_6848, y_6849) || (((y_6849 < 18.0) && (x_6848 < 62.0)) && ((i_6845 % 2) != 0))) || self.f_ongon_1061(x_6848, y_6849)) {
                            break 'c2;
                        }
                        self.f_pd2_648_0((x_6848 + 1.0), y_6849, D_6850, &shc_6842, 0.16);
                        self.f_pd2_648_0(x_6848, y_6849, D_6850, &hi_6841, ((if tr(r_6847.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6846 > (len_6840 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6846 = j_6846 + 1;
                }
            }
            i_6845 = i_6845 + 1;
        }
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_RING_1063(&self, S_6852: &R<S8>, dt_6853: f64, hi_6854: &Arr<f64>) {
        let mut i_6855: i64 = 0;
        let mut a_6856: f64 = f64::NAN;
        let mut u_6857: i64 = 0;
        let mut q_6858: Arr<f64> = <Arr<f64>>::u();
        let mut y_6859: f64 = f64::NAN;
        i_6855 = (S_6852.rg_.r().len() - 1);;
        'l1: while (i_6855 >= 0) {
            'c1: {
                q_6858 = S_6852.rg_.r().get(i_6855);;
                {  let t0 = q_6858.get(2); let t1 = (t0 + dt_6853); q_6858.set(2, t1);  };
                if (q_6858.get(2) > 0.45) {
                    let _ = S_6852.rg_.r().splice((i_6855 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6856 = (1.0 - (q_6858.get(2) / 0.45));;
                u_6857 = (1 + i64f(m::round((q_6858.get(2) * 5.0))));;
                y_6859 = ((q_6858.get(1) - 1.0) - ((if ((q_6858.get(2) < 0.25) && (q_6858.get(1) < 58.0)) { 1 } else { 0 }) as f64));;
                self.f_pd2_648_6((q_6858.get(0) - (u_6857 as f64)), y_6859, 99, &hi_6854, (a_6856 * 0.7));
                self.f_pd2_648_6((q_6858.get(0) + (u_6857 as f64)), y_6859, 99, &hi_6854, (a_6856 * 0.7));
            }
            i_6855 = i_6855 - 1;
        }
    }

    fn f_pd2_648_7(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SNOW_1064(&self, k_6860: &R<S12>, S_6861: &R<S8>, am_6862: f64) {
        let mut P_6863: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6864: f64 = f64::NAN;
        let mut i_6865: i64 = 0;
        let mut r_6866: R<S31> = <R<S31>>::u();
        let mut x_6867: f64 = f64::NAN;
        let mut q_6868: bool = false;
        let mut T_6869: f64 = f64::NAN;
        P_6863 = S_6861.P_.get();
        dt_6864 = k_6860.dt_.get();
        T_6869 = S_6861.T_.get();
        i_6865 = 0;;
        'l1: while (i_6865 < 60) {
            'c1: {
                r_6866 = S_6861.fk2_.r().get(i_6865);;
                if ((!r_6866.on_.get() && (r_6866.y_.get() > 0.0)) && (am_6862 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6866.y_.get(); let t1 = (t0 + ((dt_6864 * (4.0 + (r_6866.d_.get() * 5.0))) * (1.0 + (P_6863.get(10) * 1.6)))); r_6866.y_.set(t1);  };
                {  let t2 = r_6866.x_.get(); let t3 = (t2 + (dt_6864 * ((k_6860.wf_.get() * 9.0) + (P_6863.get(10) * 4.0)))); r_6866.x_.set(t3);  };
                if (r_6866.y_.get() > self.f_floorAt_1067(r_6866.x_.get(), (r_6866.d_.get() * 2.0))) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6866.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6866.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6862); r_6866.on_.set(t6); };
                }
                if !r_6866.on_.get() {
                    break 'c1;
                }
                x_6867 = (r_6866.x_.get() + (m::sin(((T_6869 * 0.8) + r_6866.ph_.get())) * 2.2));;
                if (!self.f_wetp_1060(x_6867, r_6866.y_.get()) || !self.f_wetp_1060((x_6867 + 1.0), (r_6866.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6868 = (r_6866.d_.get() > 0.5);;
                self.f_pd2_648_7(x_6867, r_6866.y_.get(), (if q_6868 { 99.0 } else { 2.99 }), [255.0, 255.0, 255.0], 0.95);
                if q_6868 {
                    self.f_pd2_648_5((x_6867 + 1.0), r_6866.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_5(x_6867, (r_6866.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_5((x_6867 + 1.0), (r_6866.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6865 = i_6865 + 1;
        }
    }

    fn f_HAIL_1077(&self, S_6973: &R<S8>, dt_6974: f64, dk_6975: f64, hi_6976: &Arr<f64>) {
        let mut i_6977: i64 = 0;
        let mut n_6978: i64 = 0;
        let mut r_6979: R<S32> = <R<S32>>::u();
        let mut x_6980: f64 = f64::NAN;
        let mut y_6981: f64 = f64::NAN;
        let mut c1_6982: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6983: [f64; 3] = <[f64; 3]>::u();
        let mut am_6984: f64 = f64::NAN;
        let mut g_6985: f64 = f64::NAN;
        let mut g_3_9649: f64 = f64::NAN;
        c1_6982 = [255.0, 255.0, 255.0];
        c2_6983 = (if (dk_6975 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6984 = S_6973.P_.r().get(9);
        i_6977 = 0;;
        'l1: while (i_6977 < 40) {
            'c1: {
                r_6979 = S_6973.hs_.r().get(i_6977);;
                if !r_6979.on_.get() {
                    {  let t0 = r_6979.w_.get(); let t1 = (t0 - dt_6974); r_6979.w_.set(t1);  };
                    if (r_6979.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.1, 0.9); r_6979.w_.set(t2); };
                        if (self.f_rU_134() < am_6984) {
                            r_6979.on_.set(true);;
                            r_6979.b_.set(0.0);;
                            {  let t3 = (if ((i_6977 % 3) != 0) { self.f_rR_135_0(2, 126) } else { self.f_rR_135_0(6, 60) }); r_6979.x_.set(t3); };
                            r_6979.y_.set(-4.0);;
                            r_6979.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6979.vx_.set(t4); };
                        }
                    }
                    break 'c1;
                }
                {  let t5 = r_6979.y_.get(); let t6 = (t5 + (r_6979.v_.get() * dt_6974)); r_6979.y_.set(t6);  };
                {  let t7 = r_6979.x_.get(); let t8 = (t7 + (r_6979.vx_.get() * dt_6974)); r_6979.x_.set(t8);  };
                if tr(r_6979.b_.get()) {
                    {  let t9 = r_6979.v_.get(); let t10 = (t9 + (150.0 * dt_6974)); r_6979.v_.set(t10);  };
                }
                if ((r_6979.x_.get() < 0.0) || (r_6979.x_.get() > 127.0)) {
                    r_6979.on_.set(false);;
                    break 'c1;
                }
                if (!tr(r_6979.b_.get()) && (r_6979.x_.get() > 60.0)) {
                    n_6978 = 0;;
                    'l2: while (n_6978 < 8) {
                        'c2: {
                            g_6985 = (r_6979.x_.get() - S_6973.gx_.r().get(n_6978));;
                            if ((((g_6985 < -6.0) || (g_6985 > 5.0)) || (r_6979.y_.get() < (S_6973.gy_.r().get(n_6978) - 1.0))) || ((r_6979.y_.get() - (r_6979.v_.get() * dt_6974)) > (S_6973.gy_.r().get(n_6978) + 2.0))) {
                                break 'c2;
                            }
                            { let t11 = S_6973.gsv_.get(); let t12 = n_6978; let t13 = t11.get(t12); let t14 = (t13 + (((if (g_6985 < 0.0) { 1 } else { (-1) }) as f64) * self.f_rR_135_1(0.4, 0.6))); t11.set(t12, t14);  };
                            r_6979.b_.set(1.0);;
                            r_6979.y_.set((S_6973.gy_.r().get(n_6978) - 1.0));;
                            r_6979.v_.set(-42.0);;
                            {  let t15 = (((if (g_6985 < 0.0) { (-1) } else { 1 }) as f64) * self.f_rR_135_0(8, 24)); r_6979.vx_.set(t15); };
                            break 'l2;
                        }
                        n_6978 = n_6978 + 1;
                    }
                }
                g_3_9649 = (self.f_floorAt_1067(r_6979.x_.get(), 0.0) - 1.0);;
                if ((r_6979.y_.get() >= g_3_9649) && (r_6979.v_.get() > 0.0)) {
                    if (((r_6979.b_.get() > 2.0) || (((g_3_9649 > 50.0) && (r_6979.x_.get() > 62.0)) && (self.f_rU_134() < 0.4))) || ((r_6979.y_.get() > (g_3_9649 + 7.0)) && tr(r_6979.b_.get()))) {
                        r_6979.on_.set(false);;
                        break 'c1;
                    }
                    {  let t16 = r_6979.b_.get(); let n_ = t16 + 1.0; r_6979.b_.set(n_);  };
                    r_6979.v_.set(((if (r_6979.b_.get() == 1.0) { (-46) } else { (-28) }) as f64));;
                    {  let t17 = (if ((r_6979.x_.get() < 47.0) && (r_6979.x_.get() > 11.0)) { (((if (r_6979.x_.get() < 29.0) { (-1) } else { 1 }) as f64) * self.f_rR_135_0(10, 24)) } else { self.f_rR_135_0((-14), 14) }); r_6979.vx_.set(t17); };
                    r_6979.y_.set(g_3_9649);;
                }
                x_6980 = r_6979.x_.get();;
                y_6981 = r_6979.y_.get();;
                if (!self.f_wetp_1060(x_6980, y_6981) || !self.f_wetp_1060((x_6980 + 1.0), (y_6981 + 1.0))) {
                    break 'c1;
                }
                if (r_6979.v_.get() > 60.0) {
                    self.f_pd2_648_6(x_6980, (y_6981 - 2.0), 99, &hi_6976, 0.4);
                }
                self.f_pd2_648_4(x_6980, y_6981, 99, c1_6982, 1);
                self.f_pd2_648_4((x_6980 + 1.0), y_6981, 99, c1_6982, 1);
                self.f_pd2_648_4(x_6980, (y_6981 + 1.0), 99, c1_6982, 1);
                self.f_pd2_648_4((x_6980 + 1.0), (y_6981 + 1.0), 99, c2_6983, 1);
            }
            i_6977 = i_6977 + 1;
        }
    }

    fn f_sh_923_1(&self, x_5949: f64) -> f64 {
        return (if (x_5949 < 34.0) { 70.0 } else { ((58.0 + (9.0 * m::pow(self.f_clamp_2_0(((64.0 - x_5949) / 30.0), 0, 1), 1.6))) - (0.5 * m::sin((x_5949 * 0.09)))) });
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1076(&self, S_6965: &R<S8>) {
        let l_g_TOPY_5787 = self.g_TOPY_5787.sl();
        let mut i_6966: i64 = 0;
        let mut r_6967: [f64; 3] = <[f64; 3]>::u();
        let mut x_6968: f64 = f64::NAN;
        let mut y_6969: f64 = f64::NAN;
        let mut u_6970: f64 = f64::NAN;
        let mut c1_6971: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6972: Arr<f64> = <Arr<f64>>::u();
        u_6970 = S_6965.G_.r().get(9);
        c1_6971 = self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0]));
        c2_6972 = self.f_C_1(&Arr::of(vec![176.0, 192.0, 234.0]));
        i_6966 = 0;;
        'l1: while (i_6966 < 100) {
            'c1: {
                r_6967 = S_6965.hp_.r().get(i_6966);;
                if (r_6967[2] > u_6970) {
                    break 'c1;
                }
                x_6968 = r_6967[0];;
                if ((l_g_TOPY_5787.getf(x_6968) < 50.0) && (x_6968 < 66.0)) {
                    if ((m::abs((x_6968 - 29.0)) < 14.0) || (x_6968 < 9.0)) {
                        break 'c1;
                    }
                    y_6969 = (l_g_TOPY_5787.getf(x_6968) - 1.0);;
                } else {
                    y_6969 = ((55 + ((i_6966 % 4) * (if (x_6968 < 40.0) { 2 } else { 1 }))) as f64);;
                    if (y_6969 >= (self.f_sh_923_1(x_6968) - 1.0)) {
                        y_6969 = 55.0;;
                    }
                }
                self.f_pd2_648_8(x_6968, y_6969, 4.3, &c1_6971, 1);
                self.f_pd2_648_8((x_6968 + 1.0), y_6969, 4.3, &c2_6972, 1);
            }
            i_6966 = i_6966 + 1;
        }
    }

    fn f_F_GUT_1068(&self, S_6883: &R<S8>, dt_6884: f64, a_6885: f64, hi_6886: &Arr<f64>, m_6887: f64) {
        let mut s_6888: [f64; 4] = <[f64; 4]>::u();
        let mut n_6889: i64 = 0;
        let mut y_6890: f64 = f64::NAN;
        let mut x_6891: f64 = f64::NAN;
        let mut u_6892: f64 = f64::NAN;
        let mut T_6893: f64 = f64::NAN;
        T_6893 = S_6883.T_.get();
        n_6889 = 0;;
        'l1: while (n_6889 < (if (S_6883.P_.r().get(8) > 0.3) { 12 } else { 6 })) {
            s_6888 = self.g_SPT_5913.get(n_6889);;
            y_6890 = s_6888[1];;
            'l2: while (y_6890 < s_6888[3]) {
                'c2: {
                    u_6892 = (((((y_6890 - (T_6893 * 52.0)) + ((n_6889 * 7) as f64)) % 11.0) + 11.0) % 11.0);;
                    if (u_6892 > ((m_6887 * a_6885) + 1.0)) {
                        break 'c2;
                    }
                    x_6891 = (s_6888[0] + (s_6888[2] * (i64f(m::round(m::sqrt(((y_6890 - s_6888[1]) / 10.0)))) as f64)));;
                    self.f_pd2_648_6(x_6891, y_6890, 99, &hi_6886, 0.85);
                    if (u_6892 < 3.0) {
                        self.f_pd2_648_6((x_6891 + 1.0), y_6890, 99, &hi_6886, 0.45);
                    }
                }
                y_6890 = y_6890 + 1.0;
            }
            if (self.f_rU_134() < ((((dt_6884 * 8.0) * a_6885) * m_6887) / 6.0)) {
                let _ = S_6883.sp2_.get().push({ let t0: f64 = s_6888[0]; let t1: f64 = (s_6888[3] - 1.0); let t2: f64 = self.f_rR_135_0((-12), 12); let t3: f64 = self.f_rR_135_0((-22), (-8)); let t4: f64 = 1e-7; R::new(S28 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()) }) });
            }
            n_6889 = n_6889 + 1;
        }
    }

    fn f_at_1074(&self, u_6949: f64, v_6950: f64, col_6951: [f64; 3], a_6952: f64, x_6937: f64, co_6941: f64, sn_6940: f64, y_6938: f64) {
        self.f_pd2_648_1(i64f(m::round(((x_6937 + (u_6949 * co_6941)) + (v_6950 * sn_6940)))), i64f(m::round(((y_6938 - (u_6949 * sn_6940)) + (v_6950 * co_6941)))), 3.55, col_6951, a_6952);
    }

    fn f_GONX_1073(&self, S_6932: &R<S8>, hi_6933: &Arr<f64>) {
        let mut n_6934: i64 = 0;
        let mut i_6935: i64 = 0;
        let mut j_6936: i64 = 0;
        let mut x_6937: f64 = f64::NAN;
        let mut y_6938: f64 = f64::NAN;
        let mut q_6939: f64 = f64::NAN;
        let mut sn_6940: f64 = f64::NAN;
        let mut co_6941: f64 = f64::NAN;
        let mut T_6942: f64 = f64::NAN;
        let mut h_6943: f64 = f64::NAN;
        let mut c_6944: f64 = f64::NAN;
        let mut w_6945: f64 = f64::NAN;
        let mut g_6946: [f64; 2] = <[f64; 2]>::u();
        let mut l_6947: i64 = 0;
        let mut i_3_9623: i64 = 0;
        let mut i_4_9624: i64 = 0;
        let mut g_3_9626: [f64; 3] = <[f64; 3]>::u();
        let mut g_4_9627: f64 = f64::NAN;
        let mut j_3_9630: i64 = 0;
        T_6942 = S_6932.T_.get();
        h_6943 = S_6932.G_.r().get(9);
        c_6944 = S_6932.G_.r().get(10);
        w_6945 = (S_6932.P_.r().get(8) + (0.35 * S_6932.P_.r().get(2)));
        if (((h_6943 + c_6944) + w_6945) < 0.04) {
            return;
        }
        n_6934 = 0;;
        'l1: while (n_6934 < 8) {
            'c1: {
                x_6937 = S_6932.gx_.r().get(n_6934);;
                y_6938 = S_6932.gy_.r().get(n_6934);;
                if (y_6938 < -12.0) {
                    break 'c1;
                }
                q_6939 = S_6932.gsw_.r().get(n_6934);;
                if (m::abs(q_6939) < 0.045) {
                    q_6939 = 0.0;;
                }
                sn_6940 = (-(m::sin((-q_6939))));;
                co_6941 = m::cos(q_6939);;
                if (h_6943 > 0.05) {
                    i_6935 = 0;;
                    'l2: while (i_6935 < 9) {
                        if (((i_6935 as f64) / 9.0) > h_6943) {
                            break 'l2;
                        }
                        g_6946 = self.g_GRN_5920.get(((i_6935 + (n_6934 * 3)) % 11));;
                        self.f_at_1074(g_6946[0], g_6946[1], [255.0, 255.0, 255.0], 1.0, x_6937, co_6941, sn_6940, y_6938);
                        if ((i_6935 % 3) == 0) {
                            self.f_at_1074(g_6946[0], (g_6946[1] + 1.0), [196.0, 208.0, 240.0], 1.0, x_6937, co_6941, sn_6940, y_6938);
                        }
                        i_6935 = i_6935 + 1;
                    }
                }
                if (c_6944 > 0.08) {
                    i_3_9623 = 0;;
                    'l3: while (i_3_9623 < 5) {
                        g_3_9626 = self.g_GIC_5921.get(i_3_9623);;
                        l_6947 = i64f(m::round((c_6944 * (g_3_9626[2] - ((if (self.f_hsh_84_0((((n_6934 as f64) * 3.1) + (i_3_9623 as f64))) > 0.6) { 1 } else { 0 }) as f64)))));;
                        j_6936 = 0;;
                        'l4: while (j_6936 < l_6947) {
                            if (((y_6938 + g_3_9626[1]) + (j_6936 as f64)) < 52.0) {
                                self.f_at_1074(g_3_9626[0], (g_3_9626[1] + (j_6936 as f64)), (if (j_6936 < (l_6947 - 1)) { [244.0, 250.0, 255.0] } else { [180.0, 220.0, 252.0] }), 0.95, x_6937, co_6941, sn_6940, y_6938);
                            }
                            j_6936 = j_6936 + 1;
                        }
                        i_3_9623 = i_3_9623 + 1;
                    }
                }
                if (w_6945 > 0.05) {
                    i_4_9624 = (-1);;
                    'l5: while (i_4_9624 < 2) {
                        j_3_9630 = 0;;
                        'l6: while (j_3_9630 < 13) {
                            'c6: {
                                g_4_9627 = (((((((j_3_9630 as f64) - (T_6942 * 34.0)) + ((n_6934 * 5) as f64)) + ((i_4_9624 * 3) as f64)) % 9.0) + 9.0) % 9.0);;
                                if (g_4_9627 > (1.0 + (4.0 * w_6945))) {
                                    break 'c6;
                                }
                                self.f_pd2_648_0((x_6937 + ((i_4_9624 * (6 + (if (j_3_9630 > 6) { 1 } else { 0 }))) as f64)), ((y_6938 + 3.0) + (j_3_9630 as f64)), 3.42, &hi_6933, (0.85 * (1.0 - ((j_3_9630 as f64) / 18.0))));
                            }
                            j_3_9630 = j_3_9630 + 1;
                        }
                        i_4_9624 = (i_4_9624 + 2);;
                    }
                }
            }
            n_6934 = n_6934 + 1;
        }
    }

    fn f_pd2_648_9(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = y_4447;;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_BOWW_1069(&self, x_6894: i64, y_6895: i64, n_6896: i64, e_6897: f64) {
        let mut i_6898: i64 = 0;
        let mut j_6899: i64 = 0;
        let mut h_6900: f64 = f64::NAN;
        let mut w_6901: i64 = 0;
        w_6901 = (n_6896 + 3);
        j_6899 = 0;;
        'l1: while ((j_6899 as f64) < ((n_6896 as f64) * e_6897)) {
            h_6900 = ((j_6899 as f64) / ((n_6896 as f64) * e_6897));;
            i_6898 = 0;;
            'l2: while ((i_6898 as f64) < ((w_6901 as f64) * (1.0 - (0.85 * h_6900)))) {
                if ((h_6900 < 0.45) || (self.f_hsh_84_0((((i_6898 as f64) * 2.3) + ((i64f(m::floor(((j_6899 as f64) / 2.0))) as f64) * 1.9))) > (0.15 + (0.45 * h_6900)))) {
                    self.f_pd2_648_9((((((x_6894 - 3) as f64) - (((h_6900 * h_6900) * (n_6896 as f64)) * 0.8)) + (i_6898 as f64)) + (h_6900 * 3.0)), (y_6895 - j_6899), 99, (if ((i_6898 < (2 + (j_6899 % 2))) || (h_6900 > 0.7)) { [255.0, 255.0, 255.0] } else { (if ((i_6898 % 5) == ((i32i(j_6899) >> (1 & 31)) % 5)) { [228.0, 248.0, 252.0] } else { [148.0, 208.0, 220.0] }) }), 0.9);
                }
                i_6898 = i_6898 + 1;
            }
            j_6899 = j_6899 + 1;
        }
    }

    fn f_F_TRAIN_1070(&self, S_6902: &R<S8>, dt_6903: f64, hi_6904: &Arr<f64>) {
        let mut p_6905: [f64; 6] = <[f64; 6]>::u();
        let mut i_6906: i64 = 0;
        let mut u_6907: f64 = f64::NAN;
        let mut v_6908: f64 = f64::NAN;
        let mut n_6909: f64 = f64::NAN;
        let mut d_6910: [f64; 6] = <[f64; 6]>::u();
        let mut i_3_9612: i64 = 0;
        if (!S_6902.car_.get().some() || !tr(S_6902.car_.r().at(0)[5])) {
            return;
        }
        p_6905 = S_6902.car_.r().get(0);;
        v_6908 = self.f_clamp_2_0(((S_6902.tv_.get() - 6.0) / 26.0), 0, 1);;
        if (v_6908 < 0.03) {
            return;
        }
        u_6907 = S_6902.P_.r().get(8);;
        if ((u_6907 > 0.05) && (p_6905[1] > 54.0)) {
            i_6906 = 0;;
            'l1: while (i_6906 < 3) {
                'c1: {
                    d_6910 = S_6902.car_.r().get(i_6906);;
                    if (!tr(d_6910[5]) || (d_6910[1] < 54.5)) {
                        break 'c1;
                    }
                    self.f_BOWW_1069((i64f(m::round(d_6910[0])) - (if (i_6906 != 0) { 2 } else { 6 })), 60, (if (i_6906 != 0) { 5 } else { 10 }), (u_6907 * (0.35 + v_6908)));
                }
                i_6906 = (i_6906 + 2);;
            }
        }
        if (((u_6907 > 0.2) && (p_6905[1] > 55.0)) && (self.f_rU_134() < (dt_6903 * 40.0))) {
            let _ = S_6902.sp2_.get().push({ let t0: f64 = (p_6905[0] - 5.0); let t1: f64 = 57.0; let t2: f64 = self.f_rR_135_0((-34), 4); let t3: f64 = self.f_rR_135_0((-34), (-14)); let t4: f64 = 1e-7; R::new(S28 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()) }) });
        }
        if (S_6902.plow_.get() && (p_6905[1] > 20.0)) {
            n_6909 = (S_6902.G_.r().get(3) + (0.4 * S_6902.G_.r().get(10)));;
            i_3_9612 = 0;;
            'l2: while (i_3_9612 < 2) {
                if (self.f_rU_134() < ((dt_6903 * 60.0) * n_6909)) {
                    let _ = S_6902.sp2_.get().push({ let t5: f64 = ((p_6905[0] - (6.0 * m::cos(p_6905[2]))) - 1.0); let t6: f64 = ((p_6905[1] + (6.0 * m::sin(p_6905[2]))) - 2.0); let t7: f64 = self.f_rR_135_0((-26), (-2)); let t8: f64 = self.f_rR_135_0((-24), (-4)); let t9: f64 = 1e-7; let t10: Arr<f64> = Arr::of(vec![255.0, 255.0, 255.0]); R::new(S28 { x_: Cell::new(t5), y_: Cell::new(t6), vx_: Cell::new(t7), vy_: Cell::new(t8), t_: Cell::new(t9), c_: JC::new(t10) }) });
                }
                i_3_9612 = i_3_9612 + 1;
            }
        }
        if (((S_6902.P_.r().get(2) + S_6902.P_.r().get(10)) > 0.2) && (self.f_rU_134() < (dt_6903 * 16.0))) {
            let _ = S_6902.sp2_.get().push({ let t11: f64 = (p_6905[0] - 3.0); let t12: f64 = (p_6905[1] - 1.0); let t13: f64 = self.f_rR_135_0((-20), 6); let t14: f64 = self.f_rR_135_0((-16), (-6)); let t15: f64 = 1e-7; R::new(S28 { x_: Cell::new(t11), y_: Cell::new(t12), vx_: Cell::new(t13), vy_: Cell::new(t14), t_: Cell::new(t15), c_: JC::new(<Arr<f64>>::u()) }) });
        }
    }

    fn f_F_SPL_1065(&self, S_6870: &R<S8>, dt_6871: f64, hi_6872: &Arr<f64>) {
        let mut i_6873: i64 = 0;
        let mut q_6874: R<S28> = <R<S28>>::u();
        i_6873 = (S_6870.sp2_.r().len() - 1);;
        'l1: while (i_6873 >= 0) {
            'c1: {
                q_6874 = S_6870.sp2_.r().get(i_6873);;
                {  let t0 = q_6874.t_.get(); let t1 = (t0 + dt_6871); q_6874.t_.set(t1);  };
                {  let t2 = q_6874.vy_.get(); let t3 = (t2 + (70.0 * dt_6871)); q_6874.vy_.set(t3);  };
                {  let t4 = q_6874.x_.get(); let t5 = (t4 + (q_6874.vx_.get() * dt_6871)); q_6874.x_.set(t5);  };
                {  let t6 = q_6874.y_.get(); let t7 = (t6 + (q_6874.vy_.get() * dt_6871)); q_6874.y_.set(t7);  };
                if ((q_6874.t_.get() > 0.9) || (q_6874.y_.get() > 57.0)) {
                    let _ = S_6870.sp2_.r().splice((i_6873 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_6(q_6874.x_.get(), q_6874.y_.get(), 99, &{ let t8 = q_6874.c_.get(); if t8.some() { t8 } else { hi_6872.clone() } }, (1.0 - (q_6874.t_.get() * 0.8)));
            }
            i_6873 = i_6873 - 1;
        }
    }

    fn f_pd2_648_10(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8490: i64 = 0;
        let mut y_2_8491: i64 = 0;
        x_2_8490 = i64f(m::floor(x_4446));;
        y_2_8491 = i64f(m::floor(y_4447));;
        if (((((x_2_8490 < 0) || (y_2_8491 < 0)) || (x_2_8490 >= 128)) || (y_2_8491 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8491 * 136) + x_2_8490) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8491 * 128) + x_2_8490) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_BITS_1066(&self, S_6875: &R<S8>, dt_6876: f64) {
        let mut a_6877: f64 = f64::NAN;
        let mut i_6878: i64 = 0;
        let mut q_6879: R<S33> = <R<S33>>::u();
        let mut y_6880: f64 = f64::NAN;
        a_6877 = (S_6875.P_.r().get(5) + (0.7 * S_6875.P_.r().get(4)));
        if (((a_6877 > 0.1) && (self.f_rU_134() < ((dt_6876 * 3.4) * a_6877))) && (S_6875.lf2_.r().len() < 12)) {
            let _ = S_6875.lf2_.get().push({ let t0: f64 = -3.0; let t1: f64 = self.f_rR_135_0(30, 54); let t2: f64 = self.f_rR_135_0(0, 5); let t3: [f64; 3] = (Arr::<[f64; 3]>::of(vec![[255.0, 124.0, 148.0], [255.0, 248.0, 232.0], [255.0, 212.0, 80.0], [140.0, 212.0, 108.0]])).get(i64f(m::floor((self.f_rU_134() * 3.99)))); let t4: f64 = self.f_rR_135_1(0.8, 1.25); let t5: f64 = ((if (self.f_rU_134() > 0.6) { 1 } else { 0 }) as f64); R::new(S33 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), c_: Cell::new(t3), s_: Cell::new(t4), b_: Cell::new(t5) }) });
        }
        i_6878 = (S_6875.lf2_.r().len() - 1);;
        'l1: while (i_6878 >= 0) {
            'c1: {
                q_6879 = S_6875.lf2_.r().get(i_6878);;
                {  let t6 = q_6879.t_.get(); let t7 = (t6 + dt_6876); q_6879.t_.set(t7);  };
                {  let t8 = q_6879.x_.get(); let t9 = (t8 + ((dt_6876 * 34.0) * q_6879.s_.get())); q_6879.x_.set(t9);  };
                y_6880 = (q_6879.y_.get() - (5.0 * m::sin(((q_6879.t_.get() * 1.4) * q_6879.s_.get()))));;
                if (q_6879.x_.get() > 130.0) {
                    let _ = S_6875.lf2_.r().splice((i_6878 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_10(q_6879.x_.get(), y_6880, 3.9, q_6879.c_.get(), 1);
                self.f_pd2_648_10((q_6879.x_.get() + 1.0), y_6880, 3.9, q_6879.c_.get(), 1);
                if (tr(q_6879.b_.get()) || (m::sin((q_6879.t_.get() * 7.0)) > 0.0)) {
                    self.f_pd2_648_10(q_6879.x_.get(), (y_6880 + 1.0), 3.9, q_6879.c_.get(), 1);
                }
                if tr(q_6879.b_.get()) {
                    self.f_pd2_648_7((q_6879.x_.get() + 1.0), (y_6880 + 1.0), 3.9, q_6879.c_.get(), 0.8);
                }
            }
            i_6878 = i_6878 - 1;
        }
    }

    fn f_F_ICE_1071(&self, S_6911: &R<S8>, a_6912: f64, hi_6913: &Arr<f64>) {
        let mut i_6914: i64 = 0;
        let mut j_6915: i64 = 0;
        let mut q_6916: i64 = 0;
        let mut u_6917: f64 = f64::NAN;
        let mut p_6918: [f64; 2] = <[f64; 2]>::u();
        i_6914 = 0;;
        'l1: while (i_6914 < self.g_ICX_5917.len()) {
            'c1: {
                p_6918 = self.g_ICX_5917.get(i_6914);;
                q_6916 = i64f(m::round((a_6912 * (2.0 + (2.4 * self.f_hsh_84_0(((i_6914 as f64) * 3.3)))))));;
                j_6915 = 0;;
                'l2: while (j_6915 < q_6916) {
                    self.f_pd2_648_5(p_6918[0], (p_6918[1] + (j_6915 as f64)), 99, (if (j_6915 < (q_6916 - 1)) { [244.0, 250.0, 255.0] } else { [200.0, 224.0, 255.0] }), 0.92);
                    j_6915 = j_6915 + 1;
                }
                if (S_6911.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_6917 = (((S_6911.T_.get() * 0.7) + ((i_6914 as f64) * 0.37)) % 1.0);;
                if (u_6917 < 0.5) {
                    self.f_pd2_648_6(p_6918[0], ((p_6918[1] + (q_6916 as f64)) + ((u_6917 * u_6917) * 40.0)), 99, &hi_6913, 0.8);
                }
            }
            i_6914 = i_6914 + 1;
        }
    }

    fn f_FALL_1072(&self, k_6919: &R<S12>, S_6920: &R<S8>, M_6921: &R<S26>, dk_6922: f64, hi_6923: &Arr<f64>) {
        let mut P_6924: Arr<f64> = <Arr<f64>>::u();
        let mut G_6925: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6926: f64 = f64::NAN;
        let mut am_6927: f64 = f64::NAN;
        let mut u_6928: f64 = f64::NAN;
        let mut sl_6929: f64 = f64::NAN;
        let mut shc_6930: Arr<f64> = <Arr<f64>>::u();
        let mut len_6931: i64 = 0;
        let mut am_2_9619: f64 = f64::NAN;
        let mut u_2_9620: f64 = f64::NAN;
        P_6924 = S_6920.P_.get();
        G_6925 = S_6920.G_.get();
        dt_6926 = k_6919.dt_.get();
        sl_6929 = (((P_6924.get(4) * 0.8) + (P_6924.get(10) * 0.25)) + 0.06);
        shc_6930 = self.f_C_1(&(if (dk_6922 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6931 = i64f(m::round(((3.0 + (4.0 * P_6924.get(8))) + P_6924.get(4))));
        if false {
            return;
        }
        am_6927 = ((((P_6924.get(2) * 0.5) + P_6924.get(8)) + (P_6924.get(4) * 0.85)) + (P_6924.get(10) * 0.24));;
        S_6920.rnf_.set((if (am_6927 >= 0.01) { 3.0 } else { m::max(0.0, (S_6920.rnf_.get() - dt_6926)) }));;
        if (S_6920.rnf_.get() > 0.0) {
            self.f_F_RAIN_1062(&k_6919, &S_6920, sl_6929, am_6927, len_6931, &hi_6923, &shc_6930);
        }
        self.f_F_RING_1063(&S_6920, dt_6926, &hi_6923);
        am_2_9619 = (P_6924.get(3) + (P_6924.get(10) * 0.3));;
        S_6920.snf_.set((if (am_2_9619 >= 0.01) { 18.0 } else { m::max(0.0, (S_6920.snf_.get() - dt_6926)) }));;
        if (S_6920.snf_.get() > 0.0) {
            self.f_F_SNOW_1064(&k_6919, &S_6920, am_2_9619);
        }
        S_6920.hlf_.set((if (P_6924.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6920.hlf_.get() - dt_6926)) }));;
        if (S_6920.hlf_.get() > 0.0) {
            self.f_HAIL_1077(&S_6920, dt_6926, dk_6922, &hi_6923);
        }
        if (G_6925.get(9) > 0.01) {
            self.f_H_LIE_1076(&S_6920);
        }
        u_6928 = (P_6924.get(8) + (0.5 * P_6924.get(2)));;
        if (u_6928 > 0.05) {
            self.f_F_GUT_1068(&S_6920, dt_6926, m::min(1.0, u_6928), &hi_6923, (if (P_6924.get(8) > 0.3) { 6.0 } else { 2.4 }));
        }
        self.f_GONX_1073(&S_6920, &hi_6923);
        self.f_F_TRAIN_1070(&S_6920, dt_6926, &hi_6923);
        self.f_F_SPL_1065(&S_6920, dt_6926, &hi_6923);
        self.f_F_BITS_1066(&S_6920, dt_6926);
        u_2_9620 = m::max(G_6925.get(10), (0.8 * G_6925.get(3)));;
        if (u_2_9620 > 0.1) {
            self.f_F_ICE_1071(&S_6920, u_2_9620, &hi_6923);
        }
    }

    fn f_POST_1057(&self, k_6804: &R<S12>, S_6805: &R<S8>, M_6806: &R<S26>) {
        let mut Q_6807: Arr<f64> = <Arr<f64>>::u();
        let mut P_6808: Arr<f64> = <Arr<f64>>::u();
        let mut G_6809: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6810: [f64; 3] = <[f64; 3]>::u();
        let mut T_6811: f64 = f64::NAN;
        let mut dt_6812: f64 = f64::NAN;
        let mut a_6813: f64 = f64::NAN;
        let mut u_6814: f64 = f64::NAN;
        let mut c_6815: Arr<f64> = <Arr<f64>>::u();
        let mut q_6816: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6817: f64 = f64::NAN;
        let mut wn_6818: f64 = f64::NAN;
        let mut w1_6819: f64 = f64::NAN;
        let mut off_6820: bool = false;
        let mut pg_6821: f64 = f64::NAN;
        let mut dc_6822: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6823: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6824: Arr<f64> = <Arr<f64>>::u();
        let mut x_6825: f64 = f64::NAN;
        let mut hi_6826: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9576: f64 = f64::NAN;
        let mut c_2_9577: [f64; 3] = <[f64; 3]>::u();
        let mut c_3_9578: [f64; 3] = <[f64; 3]>::u();
        let mut u_2_9579: f64 = f64::NAN;
        let mut u_3_9580: f64 = f64::NAN;
        let mut u_4_9581: f64 = f64::NAN;
        let mut u_5_9582: f64 = f64::NAN;
        Q_6807 = S_6805.W_.get();
        P_6808 = S_6805.P_.get();
        G_6809 = S_6805.G_.get();
        w3_6810 = k_6804.w3_.get();
        T_6811 = S_6805.T_.get();
        dt_6812 = k_6804.dt_.get();
        dk_6817 = (1.0 - w3_6810[0]);
        wn_6818 = w3_6810[2];
        w1_6819 = w3_6810[1];
        off_6820 = false;
        pg_6821 = S_6805.wi_.get();
        hi_6826 = self.f_C_1(&(if (dk_6817 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        self.g_EDGE_4114.set(self.g_EDGE__5818.get());;
        if !self.g_SKYM_5822.get().some() {
            self.f_TABLES_996(&M_6806);
        }
        S_6805.fogv_.set(Q_6807.get(7));;
        dc_6822 = self.f_MIX3_926(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6827: f64 = a0_; let mut h_6828: f64 = a1_;         return (if (h_6828 == 1.0) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6827))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3) } else { (if (h_6828 == 2.0) { w_.f_mix_4(&(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6827))).at(2).d[1].get(), &Arr::of(vec![255.0, 251.0, 232.0]), (if (i_6827 == 7.0) { 0.3 } else { 0.8 })) } else { w_.f_C_1(&Arr::of(vec![255.0, 253.0, 238.0])) }) });
 } }); FnV::of(r_) }, &S_6805, w3_6810);;
        hc_6823 = self.f_SCOL_929(Sym(105), &S_6805, w3_6810);;
        sky_6824 = self.f_SCOL_929(Sym(117), &S_6805, w3_6810);;
        a_6813 = (((((Q_6807.get(0) + (Q_6807.get(6) * 0.75)) + (Q_6807.get(5) * 0.8)) + (Q_6807.get(3) * 0.3)) + (Q_6807.get(11) * 0.4)) * self.f_smooth01_150(wn_6818, 0.5, 1.0));;
        if (a_6813 > 0.03) {
            self.f_STARS_1016(&S_6805, a_6813);
        }
        if (w1_6819 > 0.02) {
            self.f_L_LOW_1013_0(&hc_6823, (w1_6819 * (0.4 + (0.3 * S_6805.dsc_.r().get(4)))), 54, 43, 54, 20);
        }
        if (wn_6818 > 0.02) {
            self.f_L_LOW_1013_0(&hc_6823, ((wn_6818 * 0.42) * (1.0 - S_6805.dsc_.r().get(4))), 54, 43, 60, 13);
        }
        self.f_FRONT_1040(&S_6805, &M_6806, w3_6810, T_6811, dt_6812);
        if (S_6805.dsc_.r().get(1) < 50.0) {
            self.f_L_DISC_1014_0(S_6805.dsc_.r().get(0), S_6805.dsc_.r().get(1), (4.7 + (1.2 * w1_6819)), &dc_6822, &hc_6823, (S_6805.dsc_.r().get(2) * S_6805.dfa_.get()));
        }
        if (S_6805.dsc_.r().get(3) < 50.0) {
            self.f_L_DISC_1014_1(54, S_6805.dsc_.r().get(3), 4.4, &dc_6822, &hc_6823, (S_6805.dsc_.r().get(2) * S_6805.dfa_.get()));
        }
        if !off_6820 {
            self.f_FIREW_1054(&S_6805, dk_6817, w1_6819, wn_6818);
        }
        c_6815 = self.f_MIX3_926(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6829: f64 = a0_; let mut h_6830: f64 = a1_;         return (if (h_6830 == 0.0) { Arr::<f64>::of(vec![250.0, 252.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5740.dg(w_.g_WXN_4055.getf(i_6829))).atf(h_6830).d[0].get(), (if (h_6830 == 1.0) { 0.36 } else { 0.42 })) });
 } }); FnV::of(r_) }, &S_6805, w3_6810);;
        S_6805.snc_.set(c_6815.clone());;
        S_6805.hic_.set(hi_6826.clone());;
        q_6816 = Arr::<f64>::of(vec![(c_6815.get(0) * 0.87), (c_6815.get(1) * 0.9), (c_6815.get(2) * 0.98)]);;
        u_6814 = self.f_smooth01_150(S_6805.sno_.get(), 0.1, 0.95);;
        if (u_6814 > 0.01) {
            self.f_L_SNOWG_1010(&c_6815, &q_6816, u_6814);
        }
        if ((P_6808.get(5) + P_6808.get(4)) > 0.05) {
            self.f_L_GUST_1036(&S_6805, &hc_6823, ((0.5 * P_6808.get(5)) + (0.3 * P_6808.get(4))));
        }
        if (Q_6807.get(6) > 0.02) {
            self.f_L_SHADE_1012(&S_6805, (Q_6807.get(6) * (((0.32 * w3_6810[0]) + (0.14 * w1_6819)) + (0.2 * wn_6818))));
        }
        u_2_9579 = ((P_6808.get(1) + (1.1 * P_6808.get(11))) * (((0.42 * w3_6810[0]) + (0.3 * w1_6819)) + (0.2 * wn_6818)));;
        if (u_2_9579 > 0.02) {
            self.f_L_SWEEP_1037(&S_6805, &hc_6823, u_2_9579);
        }
        a_2_9576 = (((((Q_6807.get(0) + Q_6807.get(5)) + (Q_6807.get(6) * 0.9)) + (Q_6807.get(3) * 0.8)) + (Q_6807.get(9) * 0.4)) + (Q_6807.get(1) * 0.2));;
        u_3_9580 = ((a_2_9576 * ((w1_6819 * 0.66) + (wn_6818 * 0.3))) + (Q_6807.get(11) * (0.26 + (0.24 * w1_6819))));;
        if (u_3_9580 > 0.02) {
            self.f_L_RIM_1011(&dc_6822, m::min(0.8, u_3_9580), f64::NAN);
        }
        if !off_6820 {
            self.f_FLASH_1042(&S_6805, &M_6806, dt_6812, &Q_6807, w1_6819);
        }
        self.f_RAINBOW_1019(&S_6805, w3_6810, dt_6812);
        {  let t0 = self.f_ap_922_0(S_6805.tl_.get(), (if (tr(S_6805.H_.get()) || (pg_6821 == 4.0)) { 1 } else { 0 }), (dt_6812 / 9.0)); S_6805.tl_.set(t0); };
        self.f_SHADOWS_1044(&S_6805, w3_6810);
        S_6805.fda_.set((0.7 - (0.25 * wn_6818)));;
        if ((G_6809.get(8) + (0.5 * G_6809.get(4))) > 0.05) {
            self.f_FLOOD_1028(&S_6805, (G_6809.get(8) + (0.5 * G_6809.get(4))), [(sky_6824.get(0) * 0.8), (sky_6824.get(1) * 0.88), (sky_6824.get(2) * 0.94)], T_6811);
        }
        if (Q_6807.get(7) > 0.02) {
            self.f_L_FOG_1039(&self.f_PCOL_927(Sym(144), &S_6805, w3_6810), Q_6807.get(7), T_6811, &S_6805, &M_6806);
            x_6825 = (if (S_6805.dsc_.r().get(1) < 50.0) { S_6805.dsc_.r().get(1) } else { S_6805.dsc_.r().get(3) });;
            self.f_L_PATCH_1015_1(54, x_6825, &dc_6822, (Q_6807.get(7) * (((w3_6810[0] * 0.75) + (w1_6819 * 0.55)) + (wn_6818 * 0.3))));
        }
        if (S_6805.tl_.get() > 0.02) {
            self.f_L_TOWN_1017(&S_6805, S_6805.tl_.get(), Q_6807.get(7));
        }
        self.f_LIGHTS_1052(&k_6804, &S_6805, &M_6806, dk_6817);
        c_2_9577 = [m::min(255.0, ((sky_6824.get(0) * 0.35) + 158.0)), m::min(255.0, ((sky_6824.get(1) * 0.35) + 154.0)), m::min(255.0, ((sky_6824.get(2) * 0.35) + 150.0))];;
        self.f_PUFF_1055(&S_6805, &k_6804, (if (dk_6817 > 0.3) { [(c_2_9577[0] * 0.95), (c_2_9577[1] * 0.85), (c_2_9577[2] * 0.85)] } else { c_2_9577 }), (0.8 * ((1.0 - (0.7 * P_6808.get(4))) - (0.5 * P_6808.get(8)))));
        u_4_9581 = ((((G_6809.get(2) + G_6809.get(8)) + (0.7 * G_6809.get(10))) + (0.4 * G_6809.get(9))) + (0.5 * G_6809.get(4)));;
        if (u_4_9581 > 0.05) {
            self.f_PUDDLES_1027(&S_6805, &Arr::<f64>::of(vec![(sky_6824.get(0) * 0.92), (sky_6824.get(1) * 0.94), sky_6824.get(2)]), u_4_9581, T_6811, G_6809.get(10), dk_6817);
        }
        c_3_9578 = [m::min(255.0, ((sky_6824.get(0) * 0.7) + 76.0)), m::min(255.0, ((sky_6824.get(1) * 0.7) + 76.0)), m::min(255.0, ((sky_6824.get(2) * 0.7) + 76.0))];;
        self.f_RIVER_1021(&S_6805, T_6811, ((0.36 + (0.2 * w1_6819)) + (0.4 * wn_6818)), (0.5 * G_6809.get(3)), c_3_9578, (0.8 * dk_6817));
        self.f_RIVX_1045(&S_6805, &M_6806, T_6811, dt_6812, &sky_6824, c_3_9578, w1_6819, wn_6818, &dc_6822);
        u_5_9582 = (P_6808.get(2) * m::min(1.0, (G_6809.get(2) * 1.4)));;
        if ((u_5_9582 > 0.05) && !off_6820) {
            self.f_MIRR_1075(&S_6805, T_6811, (u_5_9582 * (0.9 - (0.15 * wn_6818))), dk_6817);
        }
        self.f_FALL_1072(&k_6804, &S_6805, &M_6806, dk_6817, &hi_6826);
    }

    fn f_anon_973(&self, k_6185: &R<S12>, S_6186: &R<S8>, M_6187: &R<S26>) {
        self.f_POST_1057(&k_6185, &S_6186, &M_6187);
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7030: i64 = 0;
        let mut y_2_7031: i64 = 0;
        let mut c_2_7032: Arr<f64> = <Arr<f64>>::u();
        x_2_7030 = x_367;;
        y_2_7031 = y_368;;
        if (((((x_2_7030 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7030 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7031 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7031 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7032 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7031 * 128) + x_2_7030) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7032.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7032.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7032.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7032.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7032.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7032.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8379: i64 = 0;
        let mut y_2_8380: i64 = 0;
        x_2_8379 = i64f(m::floor(x_4203));;
        y_2_8380 = i64f(m::floor(y_4204));;
        if (((((x_2_8379 >= 0) && (y_2_8380 >= 0)) && (x_2_8379 < 128)) && (y_2_8380 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8379, y_2_8380)) as f64) == m_4205)) {
            self.f_px_20(x_2_8379, y_2_8380, &col_4206, a_4207);
        }
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S26>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8485: R<S20> = <R<S20>>::u();
        let mut r_2_8487: i64 = 0;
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
                q_3_8485 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8485.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8485.a_.set(t7);  };
                if (q_3_8485.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8485.a_.get() / 0.85));;
                if tr(q_3_8485.w_.get()) {
                    r_4444 = (1.0 + (q_3_8485.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8485.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8485.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[165].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8487 = i64f(m::round((q_3_8485.a_.get() * 4.0)));;
                    self.f_pd2_648_5(((q_3_8485.x_.get() - 1.0) - (r_2_8487 as f64)), ((q_3_8485.y_.get() - 2.0) + ((if (r_2_8487 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_5(((q_3_8485.x_.get() + 1.0) + (r_2_8487 as f64)), ((q_3_8485.y_.get() - 2.0) + ((if (r_2_8487 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_5(q_3_8485.x_.get(), (q_3_8485.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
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
        let mut hi_2_8471: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8471 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648_0((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8471, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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
            self.f_pd2_648_7(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_7((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_7(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_7((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_951(&self, c_6106: &R<S9>, o_6107: &R<S0>) {
        let l_g_PQ9_6099 = self.g_PQ9_6099.sl();
        let l_g_PK9_6098 = self.g_PK9_6098.sl();
        let l_g_LUT_6089 = self.g_LUT_6089.sl();
        let l_g_RIM_6090 = self.g_RIM_6090.sl();
        let l_g_SNO_6091 = self.g_SNO_6091.sl();
        let l_g_NC_6094 = self.g_NC_6094.sl();
        let l_g_GM_6096 = self.g_GM_6096.sl();
        let l_g_D_6084 = self.g_D_6084.sl();
        let l_g_EM_6092 = self.g_EM_6092.sl();
        let l_g_DN_6085 = self.g_DN_6085.sl();
        let l_g_NS_6093 = self.g_NS_6093.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6108: R<S12> = <R<S12>>::u();
        let mut x0_6109: Sym = Sym(0);
        let mut S_6110: R<S8> = <R<S8>>::u();
        let mut dt_6111: f64 = f64::NAN;
        let mut x_6112: i64 = 0;
        let mut y_6113: i64 = 0;
        let mut i_6114: i64 = 0;
        let mut j_6115: i64 = 0;
        let mut e1_6116: f64 = f64::NAN;
        let mut wd_6117: f64 = f64::NAN;
        let mut wn_6118: f64 = f64::NAN;
        let mut w3_6119: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6120: f64 = f64::NAN;
        let mut wi_6121: i64 = 0;
        let mut G_6122: R<S13> = <R<S13>>::u();
        let mut gc_6123: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6124: f64 = f64::NAN;
        let mut vg_6125: f64 = f64::NAN;
        let mut back_6126: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6127: f64 = f64::NAN;
        let mut wr_6128: f64 = f64::NAN;
        let mut st_6129: f64 = f64::NAN;
        let mut sno_6130: f64 = f64::NAN;
        let mut wash_6131: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6132: f64 = f64::NAN;
        let mut fl_6133: f64 = f64::NAN;
        let mut pa_6134: bool = false;
        let mut ph_6135: i64 = 0;
        let mut ck_6136: bool = false;
        let mut q_6137: R<S14> = <R<S14>>::u();
        let mut op_6138: R<S15> = <R<S15>>::u();
        let mut col_6139: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6140: f64 = f64::NAN;
        let mut resp_6141: f64 = f64::NAN;
        let mut g1_6142: f64 = f64::NAN;
        let mut u_6143: f64 = f64::NAN;
        let mut v_6144: f64 = f64::NAN;
        let mut a_6145: f64 = f64::NAN;
        let mut p_6146: i64 = 0;
        let mut rm_6147: f64 = f64::NAN;
        let mut sn_6148: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6149: f64 = f64::NAN;
        let mut gy_6150: f64 = f64::NAN;
        let mut key_6151: i64 = 0;
        let mut ss_6152: f64 = f64::NAN;
        let mut ez_6153: f64 = f64::NAN;
        let mut eg_6154: f64 = f64::NAN;
        let mut s0b_6155: f64 = f64::NAN;
        let mut rk_6156: f64 = f64::NAN;
        let mut tr_6157: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6158: f64 = f64::NAN;
        let mut s1_6159: f64 = f64::NAN;
        let mut s2_6160: f64 = f64::NAN;
        let mut sa_6161: f64 = f64::NAN;
        let mut Z_6162: Ta<u8> = <Ta<u8>>::u();
        let mut m_6163: i64 = 0;
        let mut d_6164: f64 = f64::NAN;
        let mut s_6165: f64 = f64::NAN;
        let mut r_6166: f64 = f64::NAN;
        let mut g_6167: f64 = f64::NAN;
        let mut b_6168: f64 = f64::NAN;
        let mut u1_6169: f64 = f64::NAN;
        let mut l1_6170: f64 = f64::NAN;
        let mut o_2_9217: i64 = 0;
        let mut x0_3_9219: f64 = f64::NAN;
        let mut i_2_9220: i64 = 0;
        let mut i_3_9221: i64 = 0;
        let mut i_4_9222: i64 = 0;
        let mut i_5_9223: i64 = 0;
        let mut i_6_9224: i64 = 0;
        let mut i_7_9225: f64 = f64::NAN;
        let mut i_8_9226: i64 = 0;
        let mut i_9_9227: i64 = 0;
        let mut i_10_9228: i64 = 0;
        let mut i_11_9229: i64 = 0;
        let mut wash_2_9230: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9233: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9234: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9235: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9241: f64 = f64::NAN;
        let mut j_4_9242: i64 = 0;
        let mut p_3_9247: i64 = 0;
        let mut p_4_9248: f64 = f64::NAN;
        let mut p_5_9249: f64 = f64::NAN;
        let mut x_3_9251: i64 = 0;
        let mut x_4_9252: i64 = 0;
        let mut x_5_9253: i64 = 0;
        let mut y_3_9257: i64 = 0;
        let mut y_4_9258: i64 = 0;
        let mut s_3_9267: f64 = f64::NAN;
        let mut s_4_9268: i64 = 0;
        k_6108 = self.f_wk_88(&c_6106, &o_6107);
        if (self.g_def_6080.pal_.get().some() && o_6107.page_.get().some()) {
            x0_6109 = o_6107.page_.get();;
            k_6108.storm_.set((x0_6109 == Sym(134)));;
            k_6108.snow_.set((x0_6109 == Sym(135)));;
            k_6108.rain_.set((((((x0_6109 == Sym(133)) || (x0_6109 == Sym(134))) || (x0_6109 == Sym(137))) || (x0_6109 == Sym(138))) || (x0_6109 == Sym(139))));;
        }
        S_6110 = c_6106.st_.r().pc_.get();
        dt_6111 = k_6108.dt_.get();
        self.g_DD_4030.set(self.g_D_6084.clone());;
        if !S_6110.clone().some() {
            S_6110 = { let t0 = c_6106.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6108.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6108.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6108.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6108.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6108.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6108.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_6080.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { W_: JC::new(<Arr<f64>>::u()), wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), Ld_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), sno_: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), cv_: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), wv__: Cell::new(f64::NAN), wtg_: Cell::new(f64::NAN), wa_: Cell::new(f64::NAN), cs_: Cell::new(f64::NAN), ca_: Cell::new(f64::NAN), T_: Cell::new(t9), gsv_: JC::new(<Arr<f64>>::u()), gsw_: JC::new(<Arr<f64>>::u()), gx_: JC::new(<Ta<f32>>::u()), gy_: JC::new(<Ta<f32>>::u()), lsv_: Cell::new(f64::NAN), lsw_: Cell::new(f64::NAN), dsc_: JC::new(<Arr<f64>>::u()), rbh_: Cell::new(f64::NAN), rbt_: Cell::new(f64::NAN), wet_: Cell::new(false), bl_: Cell::new(false), blx_: Cell::new(<[f64; 2]>::u()), wv_: Cell::new(t12), tp_: Cell::new(f64::NAN), thl_: Cell::new(false), tpk_: Cell::new(false), tv_: Cell::new(f64::NAN), plow_: Cell::new(false), car_: JC::new(<Arr<[f64; 6]>>::u()), cpal_: JC::new(<Arr<R<S22>>>::u()), gpal_: JC::new(<Arr<R<S23>>>::u()), hpal_: JC::new(<Arr<R<S24>>>::u()), wtl_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), fogv_: Cell::new(f64::NAN), sfr_: JC::new(<R<S25>>::u()), dfa_: Cell::new(f64::NAN), snc_: JC::new(<Arr<f64>>::u()), hic_: JC::new(<Arr<f64>>::u()), fsh_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), tl_: Cell::new(f64::NAN), fda_: Cell::new(f64::NAN), M_: JC::new(<R<S26>>::u()), bw_: Cell::new(f64::NAN), bc_: Cell::new(f64::NAN), bs_: Cell::new(f64::NAN), stm_: Cell::new(f64::NAN), cut_: Cell::new(f64::NAN), rwm_: Cell::new(f64::NAN), rs_: JC::new(<Arr<R<S27>>>::u()), sp2_: JC::new(<Arr<R<S28>>>::u()), pf_: JC::new(<Arr<R<S29>>>::u()), rnf_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S30>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), snf_: Cell::new(f64::NAN), fk2_: JC::new(<Arr<R<S31>>>::u()), hlf_: Cell::new(f64::NAN), hs_: JC::new(<Arr<R<S32>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S33>>>::u()), k0_: JC::new(<R<S12>>::u()), bg_: Cell::new(t16), pw_: Cell::new(f64::NAN), puft_: Cell::new(f64::NAN), fxx_: Cell::new(f64::NAN), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6110.base_.get());;
            S_6110.k0_.set(k_6108.clone());;
            S_6110.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6110.page_.set(o_6107.page_.get());;
            S_6110.wy_.set((o_6107.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6108, &S_6110) as f64); S_6110.wi_.set(t23); };
            S_6110.W_.r().setf(S_6110.wi_.get(), 1.0);;
            {  let t24 = S_6110.W_.r().slice(f64::NAN, f64::NAN); S_6110.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6108.el_.get(); S_6110.e3_.set(t26); t26 }; S_6110.e2_.set(t25); };
            self.f_BUILD_941(&self.g_M_6083);
            if self.g_def_6080.init_.get().some() {
                self.f_anon_952(&S_6110, &self.g_M_6083);
            }
        }
        e1_6116 = (1.0 - m::exp(((-dt_6111) * (if self.g_def_6080.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6110.T_.get(); let t28 = (t27 + dt_6111); S_6110.T_.set(t28);  };
        {  let t29 = S_6110.dr_.get(); let t30 = (t29 + (dt_6111 * (0.8 + (k_6108.wf_.get() * 9.0)))); S_6110.dr_.set(t30);  };
        {  let t31 = S_6110.wv_.get(); let t32 = (t31 + (dt_6111 * (1.6 + (k_6108.wf_.get() * 5.0)))); S_6110.wv_.set(t32);  };
        {  let t33 = S_6110.cx_.get(); let t34 = (t33 + (dt_6111 * (2.6 + (k_6108.wf_.get() * 9.0)))); S_6110.cx_.set(t34);  };
        {  let t35 = S_6110.la_.get(); let t36 = (t35 + ((((if (k_6108.lights_.get() || k_6108.rain_.get()) { 1 } else { 0 }) as f64) - S_6110.la_.get()) * e1_6116)); S_6110.la_.set(t36);  };
        {  let t37 = S_6110.wr_.get(); let t38 = (t37 + ((((if k_6108.rain_.get() { 1 } else { 0 }) as f64) - S_6110.wr_.get()) * e1_6116)); S_6110.wr_.set(t38);  };
        {  let t39 = S_6110.sn_.get(); let t40 = (t39 + ((((if k_6108.snow_.get() { 1 } else { 0 }) as f64) - S_6110.sn_.get()) * e1_6116)); S_6110.sn_.set(t40);  };
        {  let t41 = S_6110.cl_.get(); let t42 = (t41 + ((((if k_6108.cloudy_.get() { 1 } else { 0 }) as f64) - S_6110.cl_.get()) * e1_6116)); S_6110.cl_.set(t42);  };
        {  let t43 = S_6110.st_.get(); let t44 = (t43 + ((((if k_6108.storm_.get() { 1 } else { 0 }) as f64) - S_6110.st_.get()) * e1_6116)); S_6110.st_.set(t44);  };
        {  let t45 = S_6110.hz_.get(); let t46 = (t45 + ((k_6108.haze_.get() - S_6110.hz_.get()) * e1_6116)); S_6110.hz_.set(t46);  };
        if self.g_def_6080.pal_.get().some() {
            x0_3_9219 = (1.0 - m::exp(((-dt_6111) * 0.42)));;
            {  let t47 = S_6110.e3_.get(); let t48 = (t47 + ((k_6108.el_.get() - S_6110.e3_.get()) * x0_3_9219)); S_6110.e3_.set(t48);  };
            {  let t49 = S_6110.e2_.get(); let t50 = (t49 + ((S_6110.e3_.get() - S_6110.e2_.get()) * x0_3_9219)); S_6110.e2_.set(t50);  };
            k_6108.el_.set(S_6110.e2_.get());;
        }
        wd_6117 = self.f_clamp_2_0(((k_6108.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6118 = self.f_clamp_2_0(((0.12 - k_6108.el_.get()) / 0.5), 0, 1);
        w3_6119 = [wd_6117, ((1.0 - wd_6117) - wn_6118), wn_6118];
        {  let t51 = S_6110.bt_.get(); let t52 = (t51 + dt_6111); S_6110.bt_.set(t52);  };
        if (S_6110.bt_.get() > S_6110.bg_.get()) {
            S_6110.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6110.bg_.set(t53); };
            {  let t54 = S_6110.bi_.get(); let n_ = t54 + 1.0; S_6110.bi_.set(n_);  };
            S_6110.bp_.set(({ let t56 = self.g_def_6080.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6110.bi_.get() % (({ let t55 = self.g_def_6080.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6110.st_.get() * self.f_smooth01_150(S_6110.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_6110.bt_.get(), 2.4, 4.2))); S_6110.bo_.set(t57); };
        ew_6120 = (1.0 - m::exp(((-dt_6111) * 0.55)));
        S_6110.page_.set(o_6107.page_.get());;
        if (o_6107.wind_.get() >= 20.0) {
            S_6110.wy_.set(true);;
        } else {
            if (o_6107.wind_.get() < 16.0) {
                S_6110.wy_.set(false);;
            }
        }
        wi_6121 = i64f({  let t58 = (self.f_wxi_638(&k_6108, &S_6110) as f64); S_6110.wi_.set(t58); t58 });;
        i_6114 = 0;;
        'l1: while (i_6114 < 12) {
            { let t59 = S_6110.W1_.get(); let t60 = i_6114; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6114 == wi_6121) { 1 } else { 0 }) as f64) - S_6110.W1_.r().get(i_6114)) * ew_6120)); t59.set(t60, t62);  };
            { let t63 = S_6110.W_.get(); let t64 = i_6114; let t65 = t63.get(t64); let t66 = (t65 + ((S_6110.W1_.r().get(i_6114) - S_6110.W_.r().get(i_6114)) * ew_6120)); t63.set(t64, t66);  };
            i_6114 = i_6114 + 1;
        }
        k_6108.w3_.set(w3_6119);;
        S_6110.k_.set(k_6108.clone());;
        S_6110.M_.set(self.g_M_6083.clone());;
        k_6108.la_.set(S_6110.la_.get());;
        G_6122 = (if self.g_def_6080.gl_.get().some() { self.f_glowOf_640(&self.g_def_6080.gl_.get(), &S_6110.W_.get(), w3_6119) } else { self.g_def_6080.glow_.get() });
        gc_6123 = self.f_m3_628(&G_6122.c_.get(), w3_6119);
        gsr_6124 = self.f_n3_629(&G_6122.s_.get(), w3_6119);
        vg_6125 = self.f_n3_629(&{ let t67 = G_6122.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6119);
        back_6126 = self.f_m3_628(&{ let t68 = (self.g_def_6080.mats_.r().dg(self.g_names_6081.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6119);
        cl_6127 = S_6110.cl_.get();
        wr_6128 = S_6110.wr_.get();
        st_6129 = S_6110.st_.get();
        sno_6130 = S_6110.sn_.get();
        wash_6131 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_6080.wo_.get(); if t70.some() { t70 } else { self.g_def_6080.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_6080.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6128) + (0.4 * st_6129))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6130 * 0.45));
        nt_6132 = self.f_clamp_2_0((wn_6118 + (w3_6119[1] * 0.35)), 0, 1);
        if tr(self.g_def_6080.wk_.get()) {
            wash_6131 = self.f_mix_4(&wash_6131, &self.g_def_6080.wo_.get(), (self.g_def_6080.wk_.get() * (1.0 - (sno_6130 * 0.6))));;
        }
        wash_2_9230 = self.f_mix_4(&wash_6131, &self.f_mix_4(&{ let t72 = self.g_def_6080.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6128) + (0.2 * st_6129))), nt_6132);;
        S_6110.fz_.set(({ let t73 = S_6110.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6108.fl_.get() - { let t74 = S_6110.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6111) * 2.6))))));;
        fl_6133 = (S_6110.fz_.get() * 0.42);
        pa_6134 = (!self.g_def_6080.pal_.get().some() || !(self.g_pkS_6100.get().same(&S_6110.clone())));
        ph_6135 = 0;
        ck_6136 = pa_6134;
        if !pa_6134 {
            self.g_pkH_6101.set(((self.g_pkH_6101.get() + 1) % 4));;
            ph_6135 = self.g_pkH_6101.get();;
        }
        if self.g_def_6080.pal_.get().some() {
            i_2_9220 = 0;;
            'l2: while (i_2_9220 < 12) {
                l_g_PQ9_6099.seti(i_2_9220, i64f(m::round((S_6110.W_.r().get(i_2_9220) * 500.0))));;
                i_2_9220 = i_2_9220 + 1;
            }
            i_3_9221 = 0;;
            'l3: while (i_3_9221 < 3) {
                l_g_PQ9_6099.seti((12 + i_3_9221), i64f(m::round((vg(&w3_6119, i_3_9221) * 500.0))));;
                i_3_9221 = i_3_9221 + 1;
            }
            l_g_PQ9_6099.seti(15, i64f(m::round((S_6110.hz_.get() * 500.0))));;
            l_g_PQ9_6099.seti(16, i64f(m::round((S_6110.la_.get() * 500.0))));;
            l_g_PQ9_6099.seti(17, i64f(m::round((S_6110.wr_.get() * 500.0))));;
            l_g_PQ9_6099.seti(18, i64f(m::round(({ let t75 = S_6110.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6134 {
                i_4_9222 = 0;;
                'l4: while (i_4_9222 < 19) {
                    if !same(l_g_PK9_6098.get(((ph_6135 * 19) + i_4_9222)), l_g_PQ9_6099.get(i_4_9222)) {
                        ck_6136 = true;;
                    }
                    i_4_9222 = i_4_9222 + 1;
                }
            }
            if ck_6136 {
                i_5_9223 = 0;;
                'l5: while (i_5_9223 < 76) {
                    if (pa_6134 || (i64f(m::floor(((i_5_9223 as f64) / 19.0))) == ph_6135)) {
                        l_g_PK9_6098.set(i_5_9223, l_g_PQ9_6099.get((i_5_9223 % 19)));;
                    }
                    i_5_9223 = i_5_9223 + 1;
                }
            }
        }
        if ck_6136 {
            self.g_pkS_6100.set(S_6110.clone());; i_6_9224 = ph_6135;;
            'l6: while (i_6_9224 < 162) {
                q_6137 = self.g_def_6080.mats_.r().dg(self.g_names_6081.get(i_6_9224));
                op_6138 = { let t76 = q_6137._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6139 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6137._1_.get(), q_6137._2_.get(), q_6137._3_.get()]), w3_6119);
                dd_6140 = (1.0 - (q_6137._0_.get() / 5.0));
                resp_6141 = (if (op_6138.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6140) * dd_6140)) } else { op_6138.g_.get() });
                if self.g_def_6080.pal_.get().some() {
                    col_6139 = self.f_palOf_639(&self.g_def_6080.pal_.get(), self.g_names_6081.get(i_6_9224), &q_6137, &S_6110.W_.get(), w3_6119);;
                }
                if op_6138.lm_.get().some() {
                    col_6139 = self.f_mix_4(&col_6139, &self.f_m3_628(&op_6138.lm_.get(), w3_6119), S_6110.lm_.get());;
                }
                if op_6138.off_.get().some() {
                    col_6139 = self.f_mix_4(&self.f_m3_628(&op_6138.off_.get(), w3_6119), &col_6139, S_6110.la_.get());;
                }
                if tr(op_6138.bank_.get()) {
                    col_2_9233 = self.f_mix_4(&col_6139, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6130 * (0.42 - (0.27 * wn_6118))));;
                    col_6139 = self.f_mix_4(&self.f_scl_5(&col_2_9233, ((1.0 - (0.13 * wr_6128)) - (0.17 * st_6129))), &wash_2_9230, 0.12);;
                } else {
                    if tr(op_6138.blt_.get()) {
                        col_6139 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6139, m::min(1.0, (S_6110.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6138.e_.get()) && !self.g_def_6080.pal_.get().some()) {
                            col_3_9234 = self.f_mix_4(&col_6139, &wash_2_9230, m::min(0.85, (cl_6127 * (((((0.34 + (0.13 * wr_6128)) + (0.09 * st_6129)) * ({ let t77 = self.g_def_6080.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_6080.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6140))) * (if (op_6138.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_9224 != 0) { 0.0 } else { 0.3 })))));;
                            col_6139 = self.f_scl_5(&col_3_9234, (1.0 - ((((0.05 * cl_6127) + (0.09 * wr_6128)) + (0.12 * st_6129)) * (if (op_6138.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9235 = self.f_mix_4(&col_6139, &back_6126, (if tr(op_6138.e_.get()) { 0.0 } else { ((S_6110.hz_.get() * 0.55) * (if (i_6_9224 != 0) { (0.35 + (0.65 * dd_6140)) } else { 0.0 })) }));;
                if ((fl_6133 > 0.004) && !self.g_def_6080.pal_.get().some()) {
                    col_4_9235 = self.f_mix_4(&col_4_9235, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6133 * (0.15 + (0.85 * dd_6140))));;
                }
                g1_6142 = ((gsr_6124 * resp_6141) * (if self.g_def_6080.pal_.get().some() { (if (i_6_9224 != 0) { ((1.0 - (0.75 * w3_6119[1])) - (0.45 * w3_6119[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6127)) - (0.1 * st_6129)) }));
                j_6115 = 0;;
                'l7: while (j_6115 < 32) {
                    u_6143 = ((j_6115 as f64) / ((32 - 1) as f64));
                    v_6144 = (if (tr(op_6138.e_.get()) || tr(op_6138.ns_.get())) { 1.0 } else { (vg_6125 + ((1.0 - vg_6125) * m::min(1.0, (u_6143 * 1.6)))) });
                    a_6145 = (((g1_6142 * u_6143) * u_6143) * (3.0 - (2.0 * u_6143)));
                    p_6146 = (((i_6_9224 * 32) + j_6115) * 3);
                    x_6112 = 0;;
                    'l8: while (x_6112 < 3) {
                        l_g_LUT_6089.set((p_6146 + x_6112), (((col_4_9235.get(x_6112) * v_6144) * (1.0 - a_6145)) + (gc_6123.get(x_6112) * a_6145)));;
                        x_6112 = x_6112 + 1;
                    }
                    j_6115 = j_6115 + 1;
                }
                rm_6147 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6119) * (1.0 - (0.3 * wr_6128)));
                sn_6148 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9235, (0.12 + (0.42 * wn_6118)));
                x_3_9251 = 0;;
                'l9: while (x_3_9251 < 3) {
                    l_g_RIM_6090.set(((i_6_9224 * 3) + x_3_9251), ((if (x_3_9251 == 0) { 255.0 } else { ((gc_6123.get(x_3_9251) * 0.5) + 127.0) }) * rm_6147));;
                    l_g_SNO_6091.set(((i_6_9224 * 3) + x_3_9251), sn_6148.get(x_3_9251));;
                    x_3_9251 = x_3_9251 + 1;
                }
                if tr(op_6138.nr_.get()) {
                    l_g_RIM_6090.seti((i_6_9224 * 3), (-1));;
                }
                if tr(op_6138.nc_.get()) {
                    l_g_NC_6094.seti(i_6_9224, 1);;
                }
                i_6_9224 = (i_6_9224 + (if pa_6134 { 1 } else { 4 }));;
            }
        }
        gx_6149 = G_6122.x_.get();
        gy_6150 = G_6122.y_.get();
        key_6151 = ((((i64f(m::round((gx_6149 * 4.0))) * 8192) + i64f(m::round((gy_6150 * 4.0)))) * 8192) + i64f(m::round(G_6122.r_.get())));
        if ((key_6151 as f64) != self.g_gkey_6097.get()) {
            self.g_gkey_6097.set((key_6151 as f64));;
            y_6113 = 0;;
            'l10: while (y_6113 < 64) {
                x_4_9252 = 0;;
                'l11: while (x_4_9252 < 128) {
                    i_7_9225 = (((x_4_9252 as f64) - gx_6149) / G_6122.r_.get());;
                    j_3_9241 = (((y_6113 as f64) - gy_6150) / (G_6122.r_.get() * { let t79 = G_6122.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6096.seti(((y_6113 * 128) + x_4_9252), (if (((i_7_9225 * i_7_9225) + (j_3_9241 * j_3_9241)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_9225 * i_7_9225) + (j_3_9241 * j_3_9241)))) * ((32 - 1) as f64)))) }));;
                    x_4_9252 = x_4_9252 + 1;
                }
                y_6113 = y_6113 + 1;
            }
        }
        self.g_B_4029.set(S_6110.buf_.get());;
        self.g_B_4029.r().put(&S_6110.base_.r(), f64::NAN);
        if !self.g_def_6080.noBank_.get() {
            self.f_bank_633(&k_6108, &S_6110, &self.g_M_6083, &self.g_def_6080);
        }
        if self.g_def_6080.dyn__.get().some() {
            self.f_anon_972(&k_6108, &S_6110, &self.g_M_6083);
        }
        y_3_9257 = 0;;
        'l12: while (y_3_9257 < 64) {
            i_8_9226 = self.f_pI_615_0(0, y_3_9257);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_9226 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_9226 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_9226 - 3); let t82 = self.g_B_4029.r().geti(i_8_9226); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9227 = self.f_pI_615_0(127, y_3_9257);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9227 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9227 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9227 + 3); let t91 = self.g_B_4029.r().geti(i_9_9227); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9257 = y_3_9257 + 1;
        }
        j_4_9242 = 1;;
        'l13: while (j_4_9242 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_9242)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_9242)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_9242 = j_4_9242 + 1;
        }
        ss_6152 = self.f_n3_629(&(if self.g_def_6080.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6119);
        ez_6153 = 0.0;
        rk_6156 = 1.0;
        if (self.g_def_6080.pal_.get().some() && (w3_6119[0] < 0.999)) {
            i_10_9228 = 0;;
            'l14: while (i_10_9228 < 12) {
                ez_6153 = (ez_6153 + (S_6110.W_.r().get(i_10_9228) * ((self.g_EDGE_4114.r().at(i_10_9228)[0] * w3_6119[1]) + (self.g_EDGE_4114.r().at(i_10_9228)[1] * w3_6119[2]))));;
                i_10_9228 = i_10_9228 + 1;
            }
            rk_6156 = w3_6119[0];;
        }
        tr_6157 = { let t98 = self.g_def_6080.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6158 = (tr_6157[0] * ss_6152);
        s1_6159 = (tr_6157[1] * ss_6152);
        s2_6160 = (tr_6157[2] * ss_6152);
        sa_6161 = k_6108.sa_.get();
        Z_6162 = self.g_B_4029.get();
        y_4_9258 = 0;; o_2_9217 = 0;;
        'l15: while (y_4_9258 < 64) {
            x_5_9253 = 0;; i_11_9229 = self.f_pI_615_0(0, y_4_9258);;
            'l16: while (x_5_9253 < 128) {
                m_6163 = Z_6162.geti(i_11_9229);;
                d_6164 = l_g_D_6084.get(m_6163);;
                p_3_9247 = (((m_6163 * 32) + l_g_GM_6096.geti(((y_4_9258 * 128) + x_5_9253))) * 3);;
                r_6166 = l_g_LUT_6089.get(p_3_9247);;
                g_6167 = l_g_LUT_6089.get((p_3_9247 + 1));;
                b_6168 = l_g_LUT_6089.get((p_3_9247 + 2));;
                if !(l_g_EM_6092.geti(m_6163) != 0) {
                    u1_6169 = l_g_DN_6085.get(Z_6162.geti((i_11_9229 - 136)));;
                    l1_6170 = l_g_DN_6085.get(Z_6162.geti((i_11_9229 - 1)));;
                    if !(l_g_NS_6093.geti(m_6163) != 0) {
                        s_6165 = 0.0;;
                        if (u1_6169 > d_6164) {
                            s_6165 = 0.3;;
                        } else {
                            if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 + 136))) > d_6164) {
                                s_6165 = 0.26;;
                            } else {
                                if (l1_6170 > d_6164) {
                                    s_6165 = 0.26;;
                                } else {
                                    if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 + 1))) > d_6164) {
                                        s_6165 = 0.16;;
                                    } else {
                                        if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - (2 * 136)))) > d_6164) {
                                            s_6165 = 0.19;;
                                        } else {
                                            if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 + (2 * 136)))) > d_6164) {
                                                s_6165 = 0.16;;
                                            } else {
                                                if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - 2))) > d_6164) {
                                                    s_6165 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - (3 * 136)))) > d_6164) {
                                                        s_6165 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 + (3 * 136)))) > d_6164) {
                                                            s_6165 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - 3))) > d_6164) {
                                                                s_6165 = 0.06;;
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
                        if tr(s_6165) {
                            r_6166 = (r_6166 * (1.0 - (s_6165 * s0_6158)));;
                            g_6167 = (g_6167 * (1.0 - (s_6165 * s1_6159)));;
                            b_6168 = (b_6168 * (1.0 - (s_6165 * s2_6160)));;
                        }
                    }
                    if ((((ez_6153 > 0.02) && !(l_g_NS_6093.geti(m_6163) != 0)) && (d_6164 > 0.85)) && (l_g_RIM_6090.get((m_6163 * 3)) >= 0.0)) {
                        s_3_9267 = (d_6164 - 0.4);;
                        if ((u1_6169 < s_3_9267) || ((if ((x_5_9253 as f64) < gx_6149) { l_g_DN_6085.get(Z_6162.geti((i_11_9229 + 1))) } else { l1_6170 }) < s_3_9267)) {
                            eg_6154 = ((ez_6153 * (0.16 + (((1 * l_g_GM_6096.geti(((y_4_9258 * 128) + x_5_9253))) as f64) / ((32 - 1) as f64)))) * (if (u1_6169 < s_3_9267) { 1.0 } else { 0.8 }));;
                            if (eg_6154 > 0.9) {
                                eg_6154 = 0.9;;
                            }
                            r_6166 = (r_6166 + ((gc_6123.get(0) - r_6166) * eg_6154));;
                            g_6167 = (g_6167 + ((gc_6123.get(1) - g_6167) * eg_6154));;
                            b_6168 = (b_6168 + ((gc_6123.get(2) - b_6168) * eg_6154));;
                        }
                    }
                    s_4_9268 = (m_6163 * 3);;
                    if (l_g_RIM_6090.get(s_4_9268) >= 0.0) {
                        if (u1_6169 < d_6164) {
                            if (((sa_6161 > 0.05) && !(l_g_NS_6093.geti(m_6163) != 0)) && !(l_g_NC_6094.geti(m_6163) != 0)) {
                                r_6166 = (r_6166 + ((l_g_SNO_6091.get(s_4_9268) - r_6166) * sa_6161));;
                                g_6167 = (g_6167 + ((l_g_SNO_6091.get((s_4_9268 + 1)) - g_6167) * sa_6161));;
                                b_6168 = (b_6168 + ((l_g_SNO_6091.get((s_4_9268 + 2)) - b_6168) * sa_6161));;
                            } else {
                                r_6166 = (r_6166 + ((rk_6156 * l_g_RIM_6090.get(s_4_9268)) * (1.0 - (r_6166 / 255.0))));;
                                g_6167 = (g_6167 + ((rk_6156 * l_g_RIM_6090.get((s_4_9268 + 1))) * (1.0 - (g_6167 / 255.0))));;
                                b_6168 = (b_6168 + ((rk_6156 * l_g_RIM_6090.get((s_4_9268 + 2))) * (1.0 - (b_6168 / 255.0))));;
                            }
                        } else {
                            if (l1_6170 < d_6164) {
                                s0b_6155 = (0.5 * rk_6156);;
                                r_6166 = (r_6166 + ((l_g_RIM_6090.get(s_4_9268) * s0b_6155) * (1.0 - (r_6166 / 255.0))));;
                                g_6167 = (g_6167 + ((l_g_RIM_6090.get((s_4_9268 + 1)) * s0b_6155) * (1.0 - (g_6167 / 255.0))));;
                                b_6168 = (b_6168 + ((l_g_RIM_6090.get((s_4_9268 + 2)) * s0b_6155) * (1.0 - (b_6168 / 255.0))));;
                            } else {
                                if ((((sa_6161 > 0.4) && !(l_g_NS_6093.geti(m_6163) != 0)) && !(l_g_NC_6094.geti(m_6163) != 0)) && (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - (2 * 136)))) < d_6164)) {
                                    p_4_9248 = ((sa_6161 - 0.4) * 1.1);;
                                    r_6166 = (r_6166 + ((l_g_SNO_6091.get(s_4_9268) - r_6166) * p_4_9248));;
                                    g_6167 = (g_6167 + ((l_g_SNO_6091.get((s_4_9268 + 1)) - g_6167) * p_4_9248));;
                                    b_6168 = (b_6168 + ((l_g_SNO_6091.get((s_4_9268 + 2)) - b_6168) * p_4_9248));;
                                } else {
                                    if (((((sa_6161 > 0.7) && !(l_g_NS_6093.geti(m_6163) != 0)) && !(l_g_NC_6094.geti(m_6163) != 0)) && (d_6164 > 3.0)) && (l_g_DN_6085.get(Z_6162.geti((i_11_9229 - (3 * 136)))) < d_6164)) {
                                        p_5_9249 = 0.5;;
                                        r_6166 = (r_6166 + ((l_g_SNO_6091.get(s_4_9268) - r_6166) * p_5_9249));;
                                        g_6167 = (g_6167 + ((l_g_SNO_6091.get((s_4_9268 + 1)) - g_6167) * p_5_9249));;
                                        b_6168 = (b_6168 + ((l_g_SNO_6091.get((s_4_9268 + 2)) - b_6168) * p_5_9249));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_9217, r_6166);;
                l_g_fb_5.set((o_2_9217 + 1), g_6167);;
                l_g_fb_5.set((o_2_9217 + 2), b_6168);;
                x_5_9253 = x_5_9253 + 1; i_11_9229 = i_11_9229 + 1; o_2_9217 = (o_2_9217 + 3);;
            }
            y_4_9258 = y_4_9258 + 1;
        }
        if (!self.g_def_6080.noBank_.get() && (S_6110.bo_.get() > 0.05)) {
            self.f_warm_652_0((S_6110.bp_.get()[0] + 3.0), (S_6110.bp_.get()[1] + 17.0), 26, (0.24 * S_6110.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_6080.post_.get().some() {
            self.f_anon_973(&k_6108, &S_6110, &self.g_M_6083);
        }
        if !self.g_def_6080.ownWx_.get() {
            self.f_splashes_647(&k_6108, &S_6110, &self.g_M_6083, &self.g_def_6080);
            self.f_rainStrips_645(&k_6108, &S_6110, wn_6118, 5);
            self.f_flakes_646(&k_6108, &S_6110, 5);
        }
    }

    fn f___frame_1079(&self, op_6987: f64, t_6988: f64, dt_6989: f64, tod_6990: Sym, wx_6991: Sym, wind_6992: f64, page_6993: Sym, haze_6994: f64, lights_6995: bool, k_6996: f64, tt_6997: f64, p_6998: f64) {
        let mut o_6999: R<S0> = <R<S0>>::u();
        let mut a_7000: R<S1> = <R<S1>>::u();
        let mut q_7001: R<S2> = <R<S2>>::u();
        let mut q_2_9652: R<S2> = <R<S2>>::u();
        let mut q_4_9654: R<S2> = <R<S2>>::u();
        let mut a_2_9655: R<S1> = <R<S1>>::u();
        let mut a_3_9656: R<S1> = <R<S1>>::u();
        let mut a_4_9657: R<S1> = <R<S1>>::u();
        if (op_6987 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6999 = R::new(S0 { tod_: Cell::new(tod_6990), wx_: Cell::new(wx_6991), wind_: Cell::new(wind_6992), haze_: Cell::new(haze_6994), lights_: Cell::new(lights_6995), future_: Cell::new(wx_6991), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6993) });
        self.g___c_308.t_.set(t_6988);;
        self.g___c_308.dt_.set(dt_6989);;
        if (op_6987 == 1.0) {
            q_7001 = self.f_evCtx_154(&o_6999, &self.g___c_308);;
            a_7000 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6996)), t0_: Cell::new(t_6988), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6997), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7000.clone());;
            if (a_7000.d_.r().start_.get()).some() {
                self.call0((a_7000.d_.r().start_.get()), &a_7000.clone(), &q_7001.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7000.skip_.get());;
            self.g___dur_311.set(a_7000.dur_.get());;
            if a_7000.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6987 == 2.0) {
            a_2_9655 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9655.clone().some() {
                a_2_9655.tt_.set(tt_6997);;
                a_2_9655.p_.set(p_6998);;
                if (a_2_9655.d_.r().draw_.get()).some() {
                    q_2_9652 = self.f_evCtx_154(&o_6999, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9655.d_.r().draw_.get()), &a_2_9655.clone(), &q_2_9652.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6987 == 3.0) {
            a_3_9656 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9656.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9656.d_.r().end_.get()).some() {
                    q_4_9654 = self.f_evCtx_154(&o_6999, &self.g___c_308);;
                    self.call2((a_3_9656.d_.r().end_.get()), &a_3_9656.clone(), &q_4_9654.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9657 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9657.clone().some() {
            a_4_9657.tt_.set(tt_6997);;
            a_4_9657.p_.set(p_6998);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_951(&self.g___c_308, &o_6999);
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
        let mut x_2_7427: i64 = 0;
        let mut y_2_7428: i64 = 0;
        x_2_7427 = x_1316;;
        y_2_7428 = y_1317;;
        if ((((x_2_7427 < 0) || (y_2_7428 < 0)) || (x_2_7427 >= 128)) || (y_2_7428 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7428 * 128) + x_2_7427)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7427, y_2_7428, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8381: i64 = 0;
        let mut y_2_8382: i64 = 0;
        x_2_8381 = i64f(m::floor(x_4208));;
        y_2_8382 = i64f(m::floor(y_4209));;
        if (((((x_2_8381 >= 0) && (y_2_8382 >= 0)) && (x_2_8381 < 128)) && (y_2_8382 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8381, y_2_8382))) < d_4210)) {
            self.f_ep_141(x_2_8381, y_2_8382, &col_4211, a_4212);
        }
    }

    fn f_bird_653(&self, x_4504: f64, y_4505: f64, up_4506: bool, col_4507: &Arr<f64>, a_4508: f64, d_4509: f64) {
        let mut s_4510: i64 = 0;
        s_4510 = (if up_4506 { (-1) } else { 1 });
        self.f_pd_626((x_4504 - 3.0), (y_4505 + (s_4510 as f64)), d_4509, &col_4507, a_4508);
        self.f_pd_626((x_4504 - 2.0), (y_4505 + ((if up_4506 { (-1) } else { 0 }) as f64)), d_4509, &col_4507, a_4508);
        self.f_pd_626((x_4504 - 1.0), y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626(x_4504, y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626((x_4504 + 1.0), y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626((x_4504 + 2.0), (y_4505 + ((if up_4506 { (-1) } else { 0 }) as f64)), d_4509, &col_4507, a_4508);
        self.f_pd_626((x_4504 + 3.0), (y_4505 + (s_4510 as f64)), d_4509, &col_4507, a_4508);
    }

    fn f_anon_977(&self, e_6194: &R<S1>, q_6195: &R<S2>) {
        let mut i_6196: i64 = 0;
        let mut a_6197: f64 = f64::NAN;
        a_6197 = self.f_env_151(e_6194.p_.get(), 0.06, 0.94);
        i_6196 = 0;;
        'l1: while (i_6196 < 3) {
            self.f_bird_653((((-6.0 + (e_6194.p_.get() * 140.0)) - ((i_6196 * 9) as f64)) - (((i_6196 * i_6196) * 2) as f64)), ((14.0 + (7.0 * m::sin(((e_6194.p_.get() * 9.0) + ((i_6196 as f64) * 0.8))))) + ((i_6196 * 3) as f64)), (m::sin(((e_6194.tt_.get() * 9.0) + ((i_6196 * 2) as f64))) > 0.0), &(if q_6195.day_.get() { Arr::of(vec![108.0, 84.0, 144.0]) } else { Arr::of(vec![60.0, 36.0, 80.0]) }), a_6197, 2.5);
            i_6196 = i_6196 + 1;
        }
    }

    fn f_anon_975(&self, e_6189: &R<S1>) {
        let mut p_6190: f64 = f64::NAN;
        let mut a_6191: f64 = f64::NAN;
        let mut i_6192: i64 = 0;
        p_6190 = e_6189.p_.get();
        a_6191 = self.f_env_151(p_6190, 0.2, 0.6);
        i_6192 = 0;;
        'l1: while (i_6192 < 12) {
            self.f_pd_626(((60.0 - (p_6190 * 34.0)) + (i_6192 as f64)), ((12.0 + (p_6190 * 9.0)) - ((i_6192 as f64) * 0.35)), 0.3, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6191 * (1.0 - ((i_6192 as f64) / 12.0))));
            i_6192 = i_6192 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            977 => { self.f_anon_977(a0_, a1_); },
            975 => { self.f_anon_975(a0_); },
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

    fn f_anon_942(&self, x_6073: f64) -> f64 {
        return ((((41.0 - (5.0 * self.f_gs_624(x_6073, 104, 26))) - (4.0 * self.f_gs_624(x_6073, 12, 20))) + (2.4 * self.f_gs_624(x_6073, 56, 12))) + (0.5 * m::sin((x_6073 * 0.23))));
    }

    fn f_anon_943(&self, x_6074: f64) -> f64 {
        return (((44.5 - (2.4 * self.f_gs_624(x_6074, 112, 16))) - (1.8 * self.f_gs_624(x_6074, 40, 9))) + (((if (self.f_hsh_84_1(i64f(m::floor((x_6074 / 3.0)))) > 0.5) { 1 } else { 0 }) * (if (m::abs((x_6074 - 57.0)) > 9.0) { 1 } else { 0 })) as f64));
    }

    fn f_anon_944(&self) -> f64 {
        return 46.0;
    }

    fn f_anon_946(&self, x_6077: f64) -> f64 {
        return (50.0 + (0.4 * m::sin((x_6077 * 0.12))));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            942 => self.f_anon_942(a0_),
            943 => self.f_anon_943(a0_),
            944 => self.f_anon_944(),
            946 => self.f_anon_946(a0_),
            _ => undef_fn(f_),
        }
    }
}
