// Converted from the JS world "lanternfestival" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lanternfestival.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("fireworks", 900.0, 14.0).night().ok(|q| ((((!q.day && !q.rain) && !q.snow) && (q.wind < 16.0)) && ((matches!(q.sky, Sky::Clear)) || matches!(q.sky, Sky::Partly)))),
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
    q2_: Cell<f64>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r), q2_: Ld::ld(r) } } }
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
    gst_: Cell<f64>,
    mo_: Cell<f64>,
    run_: Cell<f64>,
    bz_: Cell<f64>,
    bx_: Cell<f64>,
    T_: Cell<f64>,
    sag_: JC<Arr<f64>>,
    an_: JC<Ta<f64>>,
    av_: JC<Ta<f64>>,
    by_: JC<Ta<f64>>,
    bv_: JC<Ta<f64>>,
    cph_: Cell<f64>,
    camp_: Cell<f64>,
    dsc_: JC<Arr<f64>>,
    rbh_: Cell<f64>,
    W_: JC<Arr<f64>>,
    L_: JC<Arr<R<S22>>>,
    py_: Cell<f64>,
    px_: Cell<f64>,
    lx_: JC<Ta<f64>>,
    ly_: JC<Ta<f64>>,
    cx__: Cell<f64>,
    cy__: Cell<f64>,
    boy_: Cell<f64>,
    loy_: Cell<f64>,
    lox_: Cell<f64>,
    k0_: JC<R<S12>>,
    rn_: JC<Arr<R<S23>>>,
    fk2_: JC<Arr<R<S24>>>,
    hs_: JC<Arr<R<S25>>>,
    sp2_: JC<Arr<R<S26>>>,
    rg_: JC<Arr<Arr<f64>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S27>>>,
    wl_: JC<Arr<f64>>,
    rs_: JC<Arr<R<S28>>>,
    ls_: JC<Arr<f64>>,
    lt_: JC<Ta<f64>>,
    cap_: JC<Ta<f64>>,
    ct_: JC<Ta<f64>>,
    stt_: Cell<f64>,
    swp_: Cell<f64>,
    swo_: Cell<f64>,
    fpos_: Cell<f64>,
    fon_: Cell<f64>,
    wsum_: Cell<f64>,
    kc_: JC<Arr<f64>>,
    ka_: Cell<f64>,
    snc_: JC<Arr<f64>>,
    snc2_: JC<Arr<f64>>,
    lm_: Cell<f64>,
    fz_: Cell<f64>,
    wv_: Cell<f64>,
    dr_: Cell<f64>,
    cl_: Cell<f64>,
    wr_: Cell<f64>,
    sn_: Cell<f64>,
    st_: Cell<f64>,
    bo_: Cell<f64>,
    bt_: Cell<f64>,
    bg_: Cell<f64>,
    hz_: Cell<f64>,
    lf_: Cell<f64>,
    lfi_: Cell<f64>,
    lft_: Cell<f64>,
    fsh_: Cell<f64>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    wet_: Cell<bool>,
    rnf_: Cell<f64>,
    snf_: Cell<f64>,
    hlf_: Cell<f64>,
    sfr_: JC<R<S29>>,
    dfa_: Cell<f64>,
    base_: JC<Ta<u8>>,
    buf_: JC<Ta<u8>>,
    la_: Cell<f64>,
    cx_: Cell<f64>,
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
    M_: JC<R<S30>>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { wi_: Ld::ld(r), H_: Ld::ld(r), Ld_: Ld::ld(r), P_: Ld::ld(r), Gd_: Ld::ld(r), G_: Ld::ld(r), sno_: Ld::ld(r), gst_: Ld::ld(r), mo_: Ld::ld(r), run_: Ld::ld(r), bz_: Ld::ld(r), bx_: Ld::ld(r), T_: Ld::ld(r), sag_: Ld::ld(r), an_: Ld::ld(r), av_: Ld::ld(r), by_: Ld::ld(r), bv_: Ld::ld(r), cph_: Ld::ld(r), camp_: Ld::ld(r), dsc_: Ld::ld(r), rbh_: Ld::ld(r), W_: Ld::ld(r), L_: Ld::ld(r), py_: Ld::ld(r), px_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), cx__: Ld::ld(r), cy__: Ld::ld(r), boy_: Ld::ld(r), loy_: Ld::ld(r), lox_: Ld::ld(r), k0_: Ld::ld(r), rn_: Ld::ld(r), fk2_: Ld::ld(r), hs_: Ld::ld(r), sp2_: Ld::ld(r), rg_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), wl_: Ld::ld(r), rs_: Ld::ld(r), ls_: Ld::ld(r), lt_: Ld::ld(r), cap_: Ld::ld(r), ct_: Ld::ld(r), stt_: Ld::ld(r), swp_: Ld::ld(r), swo_: Ld::ld(r), fpos_: Ld::ld(r), fon_: Ld::ld(r), wsum_: Ld::ld(r), kc_: Ld::ld(r), ka_: Ld::ld(r), snc_: Ld::ld(r), snc2_: Ld::ld(r), lm_: Ld::ld(r), fz_: Ld::ld(r), wv_: Ld::ld(r), dr_: Ld::ld(r), cl_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), st_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bg_: Ld::ld(r), hz_: Ld::ld(r), lf_: Ld::ld(r), lfi_: Ld::ld(r), lft_: Ld::ld(r), fsh_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), wet_: Ld::ld(r), rnf_: Ld::ld(r), snf_: Ld::ld(r), hlf_: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cx_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S57>>,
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
    mats_: JC<R<S36>>,
    pal_: JC<R<S37>>,
    gl_: JC<R<S34>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S58>>>,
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
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    v_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), v_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    s_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), s_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    c_: JC<Arr<f64>>,
    g_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S27 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), y_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S28 {
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S29 {
    m_: JC<R<S52>>,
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
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S30 {
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 qyl b2 b1 vr bk vw vt lan crp wat fwt lot cl3 cl1 cl2 ov1 ov2 lz0 lz1 lz1c lz2 lz2c wdk wdt wdl str bo boi bol bom bod pw pws pc pr prd prl gold bra brl brs br ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm qyf pst th1 th2 th3 th4 th5 pwn qy um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 85],
    x: Extra<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 85] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 146 => Some(5), 147 => Some(6), 148 => Some(7), 149 => Some(8), 150 => Some(9), 151 => Some(10), 152 => Some(11), 153 => Some(12), 154 => Some(13), 155 => Some(14), 156 => Some(15), 157 => Some(16), 158 => Some(17), 159 => Some(18), 160 => Some(19), 161 => Some(20), 162 => Some(21), 163 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 168 => Some(27), 169 => Some(28), 170 => Some(29), 171 => Some(30), 172 => Some(31), 173 => Some(32), 174 => Some(33), 175 => Some(34), 176 => Some(35), 177 => Some(36), 178 => Some(37), 179 => Some(38), 180 => Some(39), 181 => Some(40), 182 => Some(41), 183 => Some(42), 184 => Some(43), 185 => Some(44), 186 => Some(45), 187 => Some(46), 188 => Some(47), 189 => Some(48), 190 => Some(49), 191 => Some(50), 192 => Some(51), 193 => Some(52), 194 => Some(53), 195 => Some(54), 196 => Some(55), 197 => Some(56), 198 => Some(57), 199 => Some(58), 200 => Some(59), 201 => Some(60), 202 => Some(61), 203 => Some(62), 204 => Some(63), 205 => Some(64), 206 => Some(65), 207 => Some(66), 208 => Some(67), 209 => Some(68), 210 => Some(69), 211 => Some(70), 212 => Some(71), 213 => Some(72), 214 => Some(73), 215 => Some(74), 216 => Some(75), 217 => Some(76), 218 => Some(77), 219 => Some(78), 220 => Some(79), 221 => Some(80), 222 => Some(81), 223 => Some(82), 224 => Some(83), 225 => Some(84), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> f64 { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S31 {
    r_: JC<Arr<[f64; 3]>>,
    h_: Cell<f64>,
    cx_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { r_: Ld::ld(r), h_: Ld::ld(r), cx_: Ld::ld(r) } } }
pub struct S32 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<Sym>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S33 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<Sym>,
    _4_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S34 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S35>>; 12],
    x: Extra<R<S35>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 12] = [Sym(136), Sym(256), Sym(133), Sym(135), Sym(134), Sym(257), Sym(258), Sym(259), Sym(137), Sym(138), Sym(139), Sym(260)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 256 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 257 => Some(5), 258 => Some(6), 259 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 260 => Some(11), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> R<S35> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S35>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S36 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 lz0 vt vr vw bk fwt lz1 lz1c lz2 lz2c pw pws pc pwn pr prd prl gold br brs brl bra ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm qy qyl qyf pst wdt wdl wdk str lan crp wat bo bol bom bod boi lot um1 um2 um3 pp
    d: [JC<R<S14>>; 81],
    x: Extra<R<S14>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 81] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(158), Sym(159), Sym(160), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(162), Sym(161), Sym(148), Sym(147), Sym(163), Sym(152), Sym(149), Sym(151), Sym(150), Sym(156), Sym(164), Sym(165), Sym(166), Sym(167), Sym(177), Sym(178), Sym(179), Sym(216), Sym(180), Sym(181), Sym(182), Sym(183), Sym(187), Sym(186), Sym(185), Sym(184), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(217), Sym(146), Sym(209), Sym(210), Sym(169), Sym(170), Sym(168), Sym(171), Sym(153), Sym(154), Sym(155), Sym(172), Sym(174), Sym(175), Sym(176), Sym(173), Sym(157), Sym(218), Sym(219), Sym(220), Sym(221)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 211 => Some(8), 212 => Some(9), 213 => Some(10), 214 => Some(11), 215 => Some(12), 162 => Some(13), 161 => Some(14), 148 => Some(15), 147 => Some(16), 163 => Some(17), 152 => Some(18), 149 => Some(19), 151 => Some(20), 150 => Some(21), 156 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 177 => Some(27), 178 => Some(28), 179 => Some(29), 216 => Some(30), 180 => Some(31), 181 => Some(32), 182 => Some(33), 183 => Some(34), 187 => Some(35), 186 => Some(36), 185 => Some(37), 184 => Some(38), 188 => Some(39), 189 => Some(40), 190 => Some(41), 191 => Some(42), 192 => Some(43), 193 => Some(44), 194 => Some(45), 195 => Some(46), 196 => Some(47), 197 => Some(48), 198 => Some(49), 199 => Some(50), 200 => Some(51), 201 => Some(52), 202 => Some(53), 203 => Some(54), 204 => Some(55), 205 => Some(56), 206 => Some(57), 207 => Some(58), 208 => Some(59), 217 => Some(60), 146 => Some(61), 209 => Some(62), 210 => Some(63), 169 => Some(64), 170 => Some(65), 168 => Some(66), 171 => Some(67), 153 => Some(68), 154 => Some(69), 155 => Some(70), 172 => Some(71), 174 => Some(72), 175 => Some(73), 176 => Some(74), 173 => Some(75), 157 => Some(76), 218 => Some(77), 219 => Some(78), 220 => Some(79), 221 => Some(80), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S38>>; 12],
    x: Extra<R<S38>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 12] = [Sym(136), Sym(256), Sym(133), Sym(135), Sym(134), Sym(257), Sym(258), Sym(259), Sym(137), Sym(138), Sym(139), Sym(260)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 256 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 257 => Some(5), 258 => Some(6), 259 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 260 => Some(11), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> R<S38> { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S38>) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl2 cl3 ov1 ov2 th1 th2 th3 th4 th5 b1 b2 wat fwt qy qyl qyf vt vr vw bk pw pws pc pwn pr prd prl gold br brs brl bra ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm pst wdt wdl wdk str lan crp bo bol bom bod boi lot lz0 lz1 lz1c lz2 lz2c
    d: [JC<Arr<Arr<f64>>>; 77],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 77] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(159), Sym(160), Sym(158), Sym(161), Sym(162), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(148), Sym(147), Sym(155), Sym(156), Sym(217), Sym(146), Sym(209), Sym(152), Sym(149), Sym(151), Sym(150), Sym(177), Sym(178), Sym(179), Sym(216), Sym(180), Sym(181), Sym(182), Sym(183), Sym(187), Sym(186), Sym(185), Sym(184), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(210), Sym(169), Sym(170), Sym(168), Sym(171), Sym(153), Sym(154), Sym(172), Sym(174), Sym(175), Sym(176), Sym(173), Sym(157), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 159 => Some(5), 160 => Some(6), 158 => Some(7), 161 => Some(8), 162 => Some(9), 211 => Some(10), 212 => Some(11), 213 => Some(12), 214 => Some(13), 215 => Some(14), 148 => Some(15), 147 => Some(16), 155 => Some(17), 156 => Some(18), 217 => Some(19), 146 => Some(20), 209 => Some(21), 152 => Some(22), 149 => Some(23), 151 => Some(24), 150 => Some(25), 177 => Some(26), 178 => Some(27), 179 => Some(28), 216 => Some(29), 180 => Some(30), 181 => Some(31), 182 => Some(32), 183 => Some(33), 187 => Some(34), 186 => Some(35), 185 => Some(36), 184 => Some(37), 188 => Some(38), 189 => Some(39), 190 => Some(40), 191 => Some(41), 192 => Some(42), 193 => Some(43), 194 => Some(44), 195 => Some(45), 196 => Some(46), 197 => Some(47), 198 => Some(48), 199 => Some(49), 200 => Some(50), 201 => Some(51), 202 => Some(52), 203 => Some(53), 204 => Some(54), 205 => Some(55), 206 => Some(56), 207 => Some(57), 208 => Some(58), 210 => Some(59), 169 => Some(60), 170 => Some(61), 168 => Some(62), 171 => Some(63), 153 => Some(64), 154 => Some(65), 172 => Some(66), 174 => Some(67), 175 => Some(68), 176 => Some(69), 173 => Some(70), 157 => Some(71), 163 => Some(72), 164 => Some(73), 165 => Some(74), 166 => Some(75), 167 => Some(76), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<R<S40>>,
    _6_: JC<R<S41>>,
    _7_: JC<R<S42>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S40 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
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
    w_: Cell<f64>,
    h_: Cell<f64>,
    p_: JC<Arr<f64>>,
    top_: JC<Arr<f64>>,
    cy_: Cell<f64>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { w_: Ld::ld(r), h_: Ld::ld(r), p_: Ld::ld(r), top_: Ld::ld(r), cy_: Ld::ld(r) } } }
pub struct S44 {
    /// round tube moon melon gourd palace bell gem
    d: [JC<R<S43>>; 8],
    x: Extra<R<S43>>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 8] = [Sym(262), Sym(263), Sym(264), Sym(265), Sym(267), Sym(266), Sym(261), Sym(268)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 262 => Some(0), 263 => Some(1), 264 => Some(2), 265 => Some(3), 267 => Some(4), 266 => Some(5), 261 => Some(6), 268 => Some(7), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> R<S43> { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S43>) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 lz0 vt vr vw bk fwt lz1 lz1c lz2 lz2c pw pws pc pwn pr prd prl gold br brs brl bra ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm qy qyl qyf pst wdt wdl wdk str lan crp wat bo bol bom bod boi lot
    d: [JC<R<S48>>; 77],
    x: Extra<R<S48>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 77] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(158), Sym(159), Sym(160), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(162), Sym(161), Sym(148), Sym(147), Sym(163), Sym(152), Sym(149), Sym(151), Sym(150), Sym(156), Sym(164), Sym(165), Sym(166), Sym(167), Sym(177), Sym(178), Sym(179), Sym(216), Sym(180), Sym(181), Sym(182), Sym(183), Sym(187), Sym(186), Sym(185), Sym(184), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(217), Sym(146), Sym(209), Sym(210), Sym(169), Sym(170), Sym(168), Sym(171), Sym(153), Sym(154), Sym(155), Sym(172), Sym(174), Sym(175), Sym(176), Sym(173), Sym(157)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 211 => Some(8), 212 => Some(9), 213 => Some(10), 214 => Some(11), 215 => Some(12), 162 => Some(13), 161 => Some(14), 148 => Some(15), 147 => Some(16), 163 => Some(17), 152 => Some(18), 149 => Some(19), 151 => Some(20), 150 => Some(21), 156 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 177 => Some(27), 178 => Some(28), 179 => Some(29), 216 => Some(30), 180 => Some(31), 181 => Some(32), 182 => Some(33), 183 => Some(34), 187 => Some(35), 186 => Some(36), 185 => Some(37), 184 => Some(38), 188 => Some(39), 189 => Some(40), 190 => Some(41), 191 => Some(42), 192 => Some(43), 193 => Some(44), 194 => Some(45), 195 => Some(46), 196 => Some(47), 197 => Some(48), 198 => Some(49), 199 => Some(50), 200 => Some(51), 201 => Some(52), 202 => Some(53), 203 => Some(54), 204 => Some(55), 205 => Some(56), 206 => Some(57), 207 => Some(58), 208 => Some(59), 217 => Some(60), 146 => Some(61), 209 => Some(62), 210 => Some(63), 169 => Some(64), 170 => Some(65), 168 => Some(66), 171 => Some(67), 153 => Some(68), 154 => Some(69), 155 => Some(70), 172 => Some(71), 174 => Some(72), 175 => Some(73), 176 => Some(74), 173 => Some(75), 157 => Some(76), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> R<S48> { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S48>) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 lz0 vt vr vw bk fwt lz1 lz1c lz2 lz2c pw pws pc pwn pr prd prl gold br brs brl bra ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm qy qyl qyf pst wdt wdl wdk str lan crp wat bo bol bom bod boi lot
    d: [Cell<f64>; 77],
    x: Extra<f64>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S46: [Sym; 77] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(158), Sym(159), Sym(160), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(162), Sym(161), Sym(148), Sym(147), Sym(163), Sym(152), Sym(149), Sym(151), Sym(150), Sym(156), Sym(164), Sym(165), Sym(166), Sym(167), Sym(177), Sym(178), Sym(179), Sym(216), Sym(180), Sym(181), Sym(182), Sym(183), Sym(187), Sym(186), Sym(185), Sym(184), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(217), Sym(146), Sym(209), Sym(210), Sym(169), Sym(170), Sym(168), Sym(171), Sym(153), Sym(154), Sym(155), Sym(172), Sym(174), Sym(175), Sym(176), Sym(173), Sym(157)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 211 => Some(8), 212 => Some(9), 213 => Some(10), 214 => Some(11), 215 => Some(12), 162 => Some(13), 161 => Some(14), 148 => Some(15), 147 => Some(16), 163 => Some(17), 152 => Some(18), 149 => Some(19), 151 => Some(20), 150 => Some(21), 156 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 177 => Some(27), 178 => Some(28), 179 => Some(29), 216 => Some(30), 180 => Some(31), 181 => Some(32), 182 => Some(33), 183 => Some(34), 187 => Some(35), 186 => Some(36), 185 => Some(37), 184 => Some(38), 188 => Some(39), 189 => Some(40), 190 => Some(41), 191 => Some(42), 192 => Some(43), 193 => Some(44), 194 => Some(45), 195 => Some(46), 196 => Some(47), 197 => Some(48), 198 => Some(49), 199 => Some(50), 200 => Some(51), 201 => Some(52), 202 => Some(53), 203 => Some(54), 204 => Some(55), 205 => Some(56), 206 => Some(57), 207 => Some(58), 208 => Some(59), 217 => Some(60), 146 => Some(61), 209 => Some(62), 210 => Some(63), 169 => Some(64), 170 => Some(65), 168 => Some(66), 171 => Some(67), 153 => Some(68), 154 => Some(69), 155 => Some(70), 172 => Some(71), 174 => Some(72), 175 => Some(73), 176 => Some(74), 173 => Some(75), 157 => Some(76), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> f64 { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
    /// lz0 lz1 lz1c lz2 lz2c vt vr vw bk b1 b2 fwt br brs brl bra ral pvc pvb pv pvd pvl hw hws hc hwn hr hrd hrl tw tws tc twn tr trd trl chm qy qyl qyf pst str lan crp wat bo bol bom bod boi lot wdt wdl wdk
    d: [Cell<f64>; 54],
    x: Extra<f64>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 54] = [Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(152), Sym(149), Sym(151), Sym(150), Sym(148), Sym(147), Sym(156), Sym(187), Sym(186), Sym(185), Sym(184), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(217), Sym(146), Sym(209), Sym(210), Sym(171), Sym(153), Sym(154), Sym(155), Sym(172), Sym(174), Sym(175), Sym(176), Sym(173), Sym(157), Sym(169), Sym(170), Sym(168)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 163 => Some(0), 164 => Some(1), 165 => Some(2), 166 => Some(3), 167 => Some(4), 152 => Some(5), 149 => Some(6), 151 => Some(7), 150 => Some(8), 148 => Some(9), 147 => Some(10), 156 => Some(11), 187 => Some(12), 186 => Some(13), 185 => Some(14), 184 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 198 => Some(26), 199 => Some(27), 200 => Some(28), 201 => Some(29), 202 => Some(30), 203 => Some(31), 204 => Some(32), 205 => Some(33), 206 => Some(34), 207 => Some(35), 208 => Some(36), 217 => Some(37), 146 => Some(38), 209 => Some(39), 210 => Some(40), 171 => Some(41), 153 => Some(42), 154 => Some(43), 155 => Some(44), 172 => Some(45), 174 => Some(46), 175 => Some(47), 176 => Some(48), 173 => Some(49), 157 => Some(50), 169 => Some(51), 170 => Some(52), 168 => Some(53), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> f64 { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<Sym>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S49 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S50>>>; 12],
    x: Extra<Arr<R<S50>>>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S49: [Sym; 12] = [Sym(136), Sym(258), Sym(257), Sym(256), Sym(259), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(260), Sym(134)];
#[inline] fn K_S49_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 258 => Some(1), 257 => Some(2), 256 => Some(3), 259 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 260 => Some(10), 134 => Some(11), _ => None } }
impl S49 {
    fn dg(&self, k: Sym) -> Arr<R<S50>> { match K_S49_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S50>>) { match K_S49_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S50 {
    /// s g b m k wa q h2 c1 c2 o1 o2 of sh c3 c4 c5
    d: [JC<Arr<f64>>; 17],
    x: Extra<Arr<f64>>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S50: [Sym; 17] = [Sym(117), Sym(105), Sym(100), Sym(111), Sym(109), Sym(294), Sym(115), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303), Sym(304)];
#[inline] fn K_S50_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 111 => Some(3), 109 => Some(4), 294 => Some(5), 115 => Some(6), 295 => Some(7), 296 => Some(8), 297 => Some(9), 298 => Some(10), 299 => Some(11), 300 => Some(12), 301 => Some(13), 302 => Some(14), 303 => Some(15), 304 => Some(16), _ => None } }
impl S50 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S50_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S50_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S51 {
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
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S52 {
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
    en_: JC<Arr<R<S53>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S53 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S54 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S54: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S54_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S54 {
    fn dg(&self, k: Sym) -> f64 { match K_S54_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S54_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S55 {
    /// o r s w f g e
    d: [JC<Arr<[f64; 3]>>; 7],
    x: Extra<Arr<[f64; 3]>>,
}
impl Ld for S55 { fn ld(r: &mut Rd) -> Self { let _ = &r; S55 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S55: [Sym; 7] = [Sym(113), Sym(116), Sym(117), Sym(121), Sym(104), Sym(105), Sym(103)];
#[inline] fn K_S55_(k: Sym) -> Option<usize> { match k.0 { 113 => Some(0), 116 => Some(1), 117 => Some(2), 121 => Some(3), 104 => Some(4), 105 => Some(5), 103 => Some(6), _ => None } }
impl S55 {
    fn dg(&self, k: Sym) -> Arr<[f64; 3]> { match K_S55_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 3]>) { match K_S55_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S56 {
    /// p q i y d g h
    d: [JC<Arr<[f64; 3]>>; 7],
    x: Extra<Arr<[f64; 3]>>,
}
impl Ld for S56 { fn ld(r: &mut Rd) -> Self { let _ = &r; S56 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S56: [Sym; 7] = [Sym(114), Sym(115), Sym(107), Sym(123), Sym(102), Sym(105), Sym(106)];
#[inline] fn K_S56_(k: Sym) -> Option<usize> { match k.0 { 114 => Some(0), 115 => Some(1), 107 => Some(2), 123 => Some(3), 102 => Some(4), 105 => Some(5), 106 => Some(6), _ => None } }
impl S56 {
    fn dg(&self, k: Sym) -> Arr<[f64; 3]> { match K_S56_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<[f64; 3]>) { match K_S56_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S57 {
}
impl Ld for S57 { fn ld(r: &mut Rd) -> Self { let _ = &r; S57 {  } } }
pub struct S58 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S58 { fn ld(r: &mut Rd) -> Self { let _ = &r; S58 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_WKC_4072: Arr<Arr<Arr<f64>>>,
    g_WKS_4073: Arr<[f64; 4]>,
    g_TORN_4104: Ta<f32>,
    g_EDGE_4117: JC<Arr<[f64; 2]>>,
    g_SC_5742: R<S49>,
    g_RISE_5744: Arr<f64>,
    g_GST_5745: Arr<f64>,
    g_RUN_5746: Arr<f64>,
    g_LON_5747: Arr<[f64; 3]>,
    g_WET_5748: R<S54>,
    g_PAP_5750: R<S45>,
    g_pal_5753: R<S37>,
    g_DEP_5755: R<S46>,
    g_ROOFS_5767: JC<Arr<R<S31>>>,
    g_TOPY_5768: Ta<f32>,
    g_DRY_5769: JC<Ta<u8>>,
    g_WINS_5772: Arr<R<S32>>,
    g_SMALL_5773: Arr<[f64; 2]>,
    g_SPR_5775: R<S44>,
    g_HUE_5776: Arr<Arr<Arr<[f64; 3]>>>,
    g_KC_5777: Arr<[f64; 3]>,
    g_LN_5778: Arr<R<S33>>,
    g_CARP_5780: Arr<Sym>,
    g_CO_5783: Ta<i8>,
    g_CHU_5784: R<S55>,
    g_LOTUS_5785: Arr<Sym>,
    g_LHU_5786: R<S56>,
    g_A0__5789: [f64; 4],
    g_A1__5790: [f64; 4],
    g_WVY_5797: Ta<f32>,
    g_OV0_5803: [f64; 6],
    g_OVP_5804: Arr<Ta<f64>>,
    g_SHT_5805: Ta<f32>,
    g_OVC_5806: NMap<Arr<[f64; 6]>>,
    g_CLOUDS_5807: Arr<R<S39>>,
    g_EDGE__5814: JC<Arr<[f64; 2]>>,
    g_LGE_5815: Arr<[f64; 2]>,
    g_SKYM_5817: JC<Ta<u8>>,
    g_CAP_5818: JC<Ta<u8>>,
    g_LITC_5819: JC<Ta<f32>>,
    g_PER_5820: JC<Ta<u8>>,
    g_GND_5821: JC<Ta<u8>>,
    g_LMX_5822: JC<Ta<f32>>,
    g_FGA_5823: Ta<f32>,
    g_FGS_5824: Ta<f32>,
    g_RFM_5825: JC<Ta<u8>>,
    g_WALL_5826: JC<Ta<u8>>,
    g_S_DAY_5827: Cell<f64>,
    g_TW1_5829: [f64; 3],
    g_WHT_5830: Arr<f64>,
    g_STC_5831: [f64; 3],
    g_NSL_5832: [f64; 3],
    g_FOGA_5833: R<S47>,
    g_RBC_5849: Arr<[f64; 3]>,
    g_FLA_5853: Arr<[f64; 4]>,
    g_SKYMASK_5854: Ta<u8>,
    g_OUTL_5858: NMap<f64>,
    g_AMB_5861: Ta<f32>,
    g_LTC_5862: Ta<f32>,
    g_KCC_5863: Ta<f32>,
    g_W1C_5870: Arr<f64>,
    g_W3C_5871: Arr<f64>,
    g_TWN_5873: Arr<[f64; 2]>,
    g_RSM_5877: Ta<f32>,
    g_STKC_5882: Arr<[f64; 3]>,
    g_LANE_5887: Arr<[f64; 3]>,
    g_FLC_5888: Arr<Arr<[f64; 3]>>,
    g_SPT_5902: Arr<[f64; 4]>,
    g_ICX_5904: Arr<[f64; 2]>,
    g_def_6820: R<S19>,
    g_names_6821: Arr<Sym>,
    g_M_6823: R<S30>,
    g_D_6824: Ta<f32>,
    g_DN_6825: Ta<f32>,
    g_LUT_6829: Ta<f32>,
    g_RIM_6830: Ta<f32>,
    g_SNO_6831: Ta<f32>,
    g_EM_6832: Ta<u8>,
    g_NS_6833: Ta<u8>,
    g_NC_6834: Ta<u8>,
    g_GM_6836: Ta<u8>,
    g_gkey_6837: Cell<f64>,
    g_PK9_6838: Ta<f64>,
    g_PQ9_6839: Ta<f64>,
    g_pkS_6840: JC<R<S8>>,
    g_pkH_6841: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "lanternfestival";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_WKC_4072: Ld::ld(r), g_WKS_4073: Ld::ld(r), g_TORN_4104: Ld::ld(r), g_EDGE_4117: Ld::ld(r), g_SC_5742: Ld::ld(r), g_RISE_5744: Ld::ld(r), g_GST_5745: Ld::ld(r), g_RUN_5746: Ld::ld(r), g_LON_5747: Ld::ld(r), g_WET_5748: Ld::ld(r), g_PAP_5750: Ld::ld(r), g_pal_5753: Ld::ld(r), g_DEP_5755: Ld::ld(r), g_ROOFS_5767: Ld::ld(r), g_TOPY_5768: Ld::ld(r), g_DRY_5769: Ld::ld(r), g_WINS_5772: Ld::ld(r), g_SMALL_5773: Ld::ld(r), g_SPR_5775: Ld::ld(r), g_HUE_5776: Ld::ld(r), g_KC_5777: Ld::ld(r), g_LN_5778: Ld::ld(r), g_CARP_5780: Ld::ld(r), g_CO_5783: Ld::ld(r), g_CHU_5784: Ld::ld(r), g_LOTUS_5785: Ld::ld(r), g_LHU_5786: Ld::ld(r), g_A0__5789: Ld::ld(r), g_A1__5790: Ld::ld(r), g_WVY_5797: Ld::ld(r), g_OV0_5803: Ld::ld(r), g_OVP_5804: Ld::ld(r), g_SHT_5805: Ld::ld(r), g_OVC_5806: Ld::ld(r), g_CLOUDS_5807: Ld::ld(r), g_EDGE__5814: Ld::ld(r), g_LGE_5815: Ld::ld(r), g_SKYM_5817: Ld::ld(r), g_CAP_5818: Ld::ld(r), g_LITC_5819: Ld::ld(r), g_PER_5820: Ld::ld(r), g_GND_5821: Ld::ld(r), g_LMX_5822: Ld::ld(r), g_FGA_5823: Ld::ld(r), g_FGS_5824: Ld::ld(r), g_RFM_5825: Ld::ld(r), g_WALL_5826: Ld::ld(r), g_S_DAY_5827: Ld::ld(r), g_TW1_5829: Ld::ld(r), g_WHT_5830: Ld::ld(r), g_STC_5831: Ld::ld(r), g_NSL_5832: Ld::ld(r), g_FOGA_5833: Ld::ld(r), g_RBC_5849: Ld::ld(r), g_FLA_5853: Ld::ld(r), g_SKYMASK_5854: Ld::ld(r), g_OUTL_5858: Ld::ld(r), g_AMB_5861: Ld::ld(r), g_LTC_5862: Ld::ld(r), g_KCC_5863: Ld::ld(r), g_W1C_5870: Ld::ld(r), g_W3C_5871: Ld::ld(r), g_TWN_5873: Ld::ld(r), g_RSM_5877: Ld::ld(r), g_STKC_5882: Ld::ld(r), g_LANE_5887: Ld::ld(r), g_FLC_5888: Ld::ld(r), g_SPT_5902: Ld::ld(r), g_ICX_5904: Ld::ld(r), g_def_6820: Ld::ld(r), g_names_6821: Ld::ld(r), g_M_6823: Ld::ld(r), g_D_6824: Ld::ld(r), g_DN_6825: Ld::ld(r), g_LUT_6829: Ld::ld(r), g_RIM_6830: Ld::ld(r), g_SNO_6831: Ld::ld(r), g_EM_6832: Ld::ld(r), g_NS_6833: Ld::ld(r), g_NC_6834: Ld::ld(r), g_GM_6836: Ld::ld(r), g_gkey_6837: Ld::ld(r), g_PK9_6838: Ld::ld(r), g_PQ9_6839: Ld::ld(r), g_pkS_6840: Ld::ld(r), g_pkH_6841: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1074(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8119: i64 = 0;
        let mut k_3_8120: i64 = 0;
        let mut k_4_8121: i64 = 0;
        let mut i_2_8122: i64 = 0;
        let mut i_3_8123: i64 = 0;
        let mut i_4_8124: i64 = 0;
        let mut p_2_8129: i64 = 0;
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
        i_2_8122 = 0;;
        'l2: while (i_2_8122 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8122 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8122 = i_2_8122 + 1;
        }
        i_3_8123 = 0;;
        'l3: while (i_3_8123 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8123 = i_3_8123 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8124 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8124 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8124 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8124; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8124, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8124, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8119 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8124; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8119) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8120 = (H_3761.geti(i_4_8124) - p_3765);;
                    k_4_8121 = (if (k_3_8120 < (-1)) { 0 } else { (if (k_3_8120 < 0) { 1 } else { (if (k_3_8120 == 0) { 2 } else { (if (k_3_8120 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8129 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8124; let t6 = self.f_sym_594((4096 + (((p_2_8129 * 5) + k_4_8121) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6973: Arr<f64> = <Arr<f64>>::u();
        c_2_6973 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6973.get(0));
        g_341 = self.f_lin_9(c_2_6973.get(1));
        b_342 = self.f_lin_9(c_2_6973.get(2));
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
        let mut l_2_6974: f64 = f64::NAN;
        let mut m_2_6975: f64 = f64::NAN;
        let mut s_2_6976: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6974 = ((l_347 * l_347) * l_347);;
        m_2_6975 = ((m_348 * m_348) * m_348);;
        s_2_6976 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6974) - (3.3077115913 * m_2_6975)) + (0.2309699292 * s_2_6976))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6974) + (2.6097574011 * m_2_6975)) - (0.3413193965 * s_2_6976))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6974) - (0.7034186147 * m_2_6975)) + (1.707614701 * s_2_6976))) as f64)]);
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

    fn f_wxi_638(&self, k_4290: &R<S12>, S_4291: &R<S8>) -> i64 {
        let mut p_4292: i64 = 0;
        p_4292 = (if S_4291.page_.get().some() { { let x_ = S_4291.page_.get(); self.g_WXN_4055.index_by(|y| *y == x_) } } else { (-1) });
        return (if (p_4292 >= 0) { p_4292 } else { (if k_4290.storm_.get() { 4 } else { (if k_4290.rain_.get() { 2 } else { (if k_4290.snow_.get() { 3 } else { (if S_4291.wy_.get() { 5 } else { (if k_4290.cloudy_.get() { 1 } else { 0 }) }) }) }) }) });
    }

    fn f_zs_616_0(&self, x_4144: i64, y_4145: i64, m_4146: f64) {
        let mut i_4147: i64 = 0;
        let mut x_2_8303: i64 = 0;
        let mut y_2_8304: i64 = 0;
        x_2_8303 = x_4144;;
        y_2_8304 = y_4145;;
        if ((((x_2_8303 < 0) || (y_2_8304 < 0)) || (x_2_8303 >= 128)) || (y_2_8304 >= 64)) {
            return;
        }
        i_4147 = (((y_2_8304 * 136) + x_2_8303) + 548);
        if (self.g_DD_4030.r().getf(m_4146) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4147))) {
            self.g_B_4029.r().set(i_4147, m_4146);;
        }
    }

    fn f_zr_617_0(&self, x_4148: i64, y_4149: i64, w_4150: i64, h_4151: i64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = x_4148;;
        y_2_8306 = y_4149;;
        j_4153 = 0;
        'l1: while (j_4153 < h_4151) {
            i_4154 = 0;
            'l2: while (i_4154 < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zh_622(&self, f_4188: u16, m_4189: f64, yb_4190: i64) {
        let mut x_4191: i64 = 0;
        let mut y_4192: i64 = 0;
        x_4191 = 0;
        'l1: while (x_4191 < 128) {
            y_4192 = 0.max(i64f(m::round(self.call3(f_4188, (x_4191 as f64)))));
            'l2: while (y_4192 < { let t0 = yb_4190; if (t0 != 0) { t0 } else { 64 } }) {
                self.f_zs_616_0(x_4191, y_4192, m_4189);
                y_4192 = y_4192 + 1;
            }
            x_4191 = x_4191 + 1;
        }
    }

    fn f_zr_617_1(&self, x_4148: f64, y_4149: f64, w_4150: f64, h_4151: f64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = i64f(m::round(y_4149));;
        j_4153 = 0;
        'l1: while ((j_4153 as f64) < h_4151) {
            i_4154 = 0;
            'l2: while ((i_4154 as f64) < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4148: f64, y_4149: f64, w_4150: f64, h_4151: i64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = i64f(m::round(y_4149));;
        j_4153 = 0;
        'l1: while (j_4153 < h_4151) {
            i_4154 = 0;
            'l2: while ((i_4154 as f64) < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4148: f64, y_4149: f64, w_4150: i64, h_4151: i64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = i64f(m::round(y_4149));;
        j_4153 = 0;
        'l1: while (j_4153 < h_4151) {
            i_4154 = 0;
            'l2: while (i_4154 < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zr_617_4(&self, x_4148: f64, y_4149: i64, w_4150: i64, h_4151: i64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = y_4149;;
        j_4153 = 0;
        'l1: while (j_4153 < h_4151) {
            i_4154 = 0;
            'l2: while (i_4154 < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zs_616_1(&self, x_4144: f64, y_4145: i64, m_4146: f64) {
        let mut i_4147: i64 = 0;
        let mut x_2_8303: i64 = 0;
        let mut y_2_8304: i64 = 0;
        x_2_8303 = i64f(m::floor(x_4144));;
        y_2_8304 = y_4145;;
        if ((((x_2_8303 < 0) || (y_2_8304 < 0)) || (x_2_8303 >= 128)) || (y_2_8304 >= 64)) {
            return;
        }
        i_4147 = (((y_2_8304 * 136) + x_2_8303) + 548);
        if (self.g_DD_4030.r().getf(m_4146) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4147))) {
            self.g_B_4029.r().set(i_4147, m_4146);;
        }
    }

    fn f_ROOF_933(&self, cx_5975: i64, wt_5976: i64, wb_5977: i64, y_5978: i64, h_5979: i64, m_5980: [f64; 3], tip_5981: i64) {
        let mut j_5982: i64 = 0;
        let mut u_5983: f64 = f64::NAN;
        let mut w_5984: f64 = f64::NAN;
        let mut a_5985: i64 = 0;
        let mut b_5986: i64 = 0;
        let mut R_5987: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_5988: i64 = 0;
        let mut a_3_9108: f64 = f64::NAN;
        let mut b_3_9110: f64 = f64::NAN;
        R_5987 = Arr::<[f64; 3]>::of(vec![]);
        j_5982 = 0;;
        'l1: while (j_5982 < h_5979) {
            u_5983 = (if (h_5979 > 1) { ((j_5982 as f64) / ((h_5979 - 1) as f64)) } else { 1.0 });;
            w_5984 = ((wt_5976 as f64) + (((wb_5977 - wt_5976) as f64) * (((0.72 * u_5983) * u_5983) + (0.28 * u_5983))));;
            a_5985 = i64f(m::round(((cx_5975 as f64) - (w_5984 / 2.0))));;
            b_5986 = (i64f(m::round(((cx_5975 as f64) + (w_5984 / 2.0)))) - 1);;
            self.f_zr_617_0(a_5985, (y_5978 + j_5982), ((b_5986 - a_5985) + 1), 1, (if (j_5982 == (h_5979 - 1)) { m_5980[1] } else { m_5980[0] }));
            if (j_5982 < (h_5979 - 1)) {
                c_5988 = i64f(m::round((((b_5986 - a_5985) as f64) * 0.62)));;
                self.f_zr_617_0((a_5985 + c_5988), (y_5978 + j_5982), (((b_5986 - a_5985) - c_5988) + 1), 1, m_5980[1]);
                self.f_zr_617_0((a_5985 + 1), (y_5978 + j_5982), 1.max(i64f(m::round((((b_5986 - a_5985) as f64) * 0.22)))), 1, (if (j_5982 != 0) { m_5980[0] } else { m_5980[2] }));
            }
            let _ = R_5987.push([((y_5978 + j_5982) as f64), (a_5985 as f64), (b_5986 as f64)]);
            j_5982 = j_5982 + 1;
        }
        a_3_9108 = R_5987.at((h_5979 - 1))[1];;
        b_3_9110 = R_5987.at((h_5979 - 1))[2];;
        self.f_zr_617_4((a_3_9108 - 1.0), ((y_5978 + h_5979) - 2), 2, 1, m_5980[0]);
        self.f_zr_617_4(b_3_9110, ((y_5978 + h_5979) - 2), 2, 1, m_5980[0]);
        if (tip_5981 != 0) {
            self.f_zs_616_1((a_3_9108 - 2.0), ((y_5978 + h_5979) - 3), m_5980[2]);
            self.f_zs_616_1((b_3_9110 + 2.0), ((y_5978 + h_5979) - 3), m_5980[2]);
        }
        let _ = self.g_ROOFS_5767.r().push(R::new(S31 { r_: JC::new(R_5987.clone()), h_: Cell::new((h_5979 as f64)), cx_: Cell::new((cx_5975 as f64)) }));
    }

    fn f_deck_934_0(&self, x_5989: i64) -> f64 {
        let mut d_5990: i64 = 0;
        d_5990 = (x_5989 - 57).abs();
        return (if (d_5990 > 27) { 46.0 } else { (46.0 - (15.0 * (0.5 + (0.5 * m::cos(((3.141592653589793 * (d_5990 as f64)) / 27.0)))))) });
    }

    fn f_pI_615_0(&self, x_4142: i64, y_4143: i64) -> i64 {
        return (((y_4143 * 136) + x_4142) + 548);
    }

    fn f_BUILD_935(&self, M_5991: &R<S30>) {
        let l_g_TOPY_5768 = self.g_TOPY_5768.sl();
        let mut x_5992: i64 = 0;
        let mut y_5993: i64 = 0;
        let mut i_5994: i64 = 0;
        let mut q_5995: i64 = 0;
        let mut d_5996: i64 = 0;
        let mut w_5997: i64 = 0;
        let mut i_2_9112: i64 = 0;
        let mut y_3_9115: i64 = 0;
        let mut y_4_9116: i64 = 0;
        let mut y_5_9117: i64 = 0;
        let mut y_6_9118: i64 = 0;
        let mut q_3_9120: f64 = f64::NAN;
        let mut d_3_9122: i64 = 0;
        let mut d_4_9123: i64 = 0;
        let mut x_2_9124: i64 = 0;
        let mut x_3_9125: i64 = 0;
        let mut x_4_9126: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64, M_5991.d[4].get());
        self.g_ROOFS_5767.set(Arr::<R<S31>>::of(vec![]));;
        self.f_zh_622(936, M_5991.d[7].get(), 48);
        self.f_zh_622(937, M_5991.d[6].get(), 48);
        (Arr::<[f64; 4]>::of(vec![[26.0, 42.0, 6.0, 5.0], [33.0, 43.0, 5.0, 4.0], [80.0, 42.0, 6.0, 5.0], [87.0, 41.0, 7.0, 6.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut h_6000: [f64; 4] = b0_; let mut i_6001: i64 = b1_;         self.f_zr_617_1(h_6000[0], h_6000[1], h_6000[2], h_6000[3], M_5991.d[11].get());
        self.f_zr_617_2((h_6000[0] - 1.0), (h_6000[1] - 1.0), (h_6000[2] + 2.0), 1, M_5991.d[8].get());
        self.f_zr_617_2(h_6000[0], (h_6000[1] - 2.0), h_6000[2], 1, M_5991.d[8].get());
        if (h_6000[2] > 4.0) {
            self.f_zr_617_3((h_6000[0] + 1.0), (h_6000[1] + 1.0), 1, 2, M_5991.d[10].get());
            self.f_zr_617_3((h_6000[0] + 4.0), (h_6000[1] + 1.0), 1, 2, M_5991.d[10].get());
        }
 });
        self.f_zr_617_0(0, 46, 128, 2, M_5991.d[9].get());
        self.f_zr_617_0(44, 45, 27, 4, M_5991.d[15].get());
        self.f_zr_617_0(51, 44, 13, 1, M_5991.d[15].get());
        i_5994 = 0;;
        'l1: while (i_5994 < 4) {
            w_5997 = (21 - (i_5994 * 3));;
            y_5993 = (38 - (i_5994 * 8));;
            q_5995 = (110 - (i32i(w_5997) >> (1 & 31)));;
            self.f_zr_617_0(q_5995, y_5993, w_5997, 8, M_5991.d[36].get());
            self.f_zr_617_0((110 + i64f(m::floor(((w_5997 as f64) * 0.18)))), y_5993, ((w_5997 - (i32i(w_5997) >> (1 & 31))) - i64f(m::floor(((w_5997 as f64) * 0.18)))), 8, M_5991.d[37].get());
            d_5996 = 0;;
            'l2: while (d_5996 < 4) {
                self.f_zr_617_0((q_5995 + i64f(m::round((((d_5996 * (w_5997 - 1)) as f64) / 3.0)))), y_5993, 1, 8, M_5991.d[38].get());
                d_5996 = d_5996 + 1;
            }
            self.f_zr_617_0(q_5995, (y_5993 + 7), w_5997, 1, M_5991.d[38].get());
            i_5994 = i_5994 + 1;
        }
        self.g_WINS_5772.clone().for_each(|b0_: R<S32>, b1_: i64| { let mut w_6002: R<S32> = b0_;         self.f_zr_617_1(w_6002._0_.get(), w_6002._1_.get(), w_6002._2_.get(), w_6002._3_.get(), M_5991.dg(w_6002._4_.get()));
 });
        self.f_ROOF_933(110, 20, 31, 34, 4, [M_5991.d[39].get(), M_5991.d[40].get(), M_5991.d[41].get()], 1);
        self.f_ROOF_933(110, 17, 27, 26, 4, [M_5991.d[39].get(), M_5991.d[40].get(), M_5991.d[41].get()], 1);
        self.f_ROOF_933(110, 14, 23, 18, 4, [M_5991.d[39].get(), M_5991.d[40].get(), M_5991.d[41].get()], 1);
        self.f_ROOF_933(110, 3, 18, 9, 5, [M_5991.d[39].get(), M_5991.d[40].get(), M_5991.d[41].get()], 1);
        self.f_zr_617_0(110, 6, 1, 3, M_5991.d[42].get());
        self.f_zr_617_0(109, 8, 3, 1, M_5991.d[42].get());
        x_5992 = 28;;
        'l3: while (x_5992 < 87) {
            y_3_9115 = i64f(m::round(self.f_deck_934_0(x_5992)));;
            d_3_9122 = (x_5992 - 57).abs();;
            'l4: while (y_3_9115 < 64) {
                'c4: {
                    q_3_9120 = m::sqrt((((d_3_9122 * d_3_9122) + ((y_3_9115 - 48) * (y_3_9115 - 48))) as f64));;
                    if (q_3_9120 < 12.4) {
                        if (((q_3_9120 > 10.8) && (x_5992 > 57)) && (y_3_9115 < 49)) {
                            self.f_zs_616_0(x_5992, y_3_9115, M_5991.d[43].get());
                        }
                        break 'c4;
                    }
                    self.f_zs_616_0(x_5992, y_3_9115, (if (q_3_9120 < 14.0) { M_5991.d[44].get() } else { (if (((y_3_9115 as f64) - self.f_deck_934_0(x_5992)) < 1.2) { M_5991.d[44].get() } else { (if ((x_5992 > (57 + 14)) || (q_3_9120 < 15.0)) { M_5991.d[45].get() } else { M_5991.d[46].get() }) }) }));
                }
                y_3_9115 = y_3_9115 + 1;
            }
            x_5992 = x_5992 + 1;
        }
        x_2_9124 = 33;;
        'l5: while (x_2_9124 < 83) {
            'c5: {
                y_4_9116 = (i64f(m::round(self.f_deck_934_0(x_2_9124))) - 3);;
                d_4_9123 = (x_2_9124 - 57).abs();;
                if (d_4_9123 < 6) {
                    break 'c5;
                }
                self.f_zs_616_0(x_2_9124, y_4_9116, M_5991.d[47].get());
                if ((d_4_9123 % 5) == 2) {
                    self.f_zr_617_0(x_2_9124, (y_4_9116 - 1), 1, 4, M_5991.d[48].get());
                }
            }
            x_2_9124 = x_2_9124 + 1;
        }
        self.f_zr_617_0(50, 24, 14, 1, M_5991.d[49].get());
        Arr::of([50.0, 54.0, 59.0, 63.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6003: f64 = b0_;         self.f_zr_617_4(x_6003, 24, 1, 8, M_5991.d[48].get());
 });
        self.f_zr_617_0(50, 29, 14, 1, M_5991.d[47].get());
        self.f_ROOF_933(57, 4, 19, 18, 6, [M_5991.d[50].get(), M_5991.d[51].get(), M_5991.d[52].get()], 1);
        self.f_zr_617_0(56, 17, 2, 1, M_5991.d[42].get());
        self.f_zr_617_0(0, 32, 13, 4, M_5991.d[53].get());
        self.f_zr_617_0(8, 32, 5, 4, M_5991.d[54].get());
        self.f_zr_617_0(0, 40, 21, 6, M_5991.d[53].get());
        self.f_zr_617_0(14, 40, 7, 6, M_5991.d[54].get());
        Arr::of([0.0, 7.0, 13.0, 20.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6004: f64 = b0_;         self.f_zr_617_4(x_6004, 40, 1, 6, M_5991.d[55].get());
 });
        self.f_zr_617_0(12, 32, 1, 4, M_5991.d[55].get());
        self.f_zr_617_0(5, 32, 1, 4, M_5991.d[55].get());
        self.g_WINS_5772.clone().for_each(|b0_: R<S32>, b1_: i64| { let mut w_6005: R<S32> = b0_; let mut i_6006: i64 = b1_;         if (i_6006 < 5) {
            self.f_zr_617_1(w_6005._0_.get(), w_6005._1_.get(), w_6005._2_.get(), w_6005._3_.get(), M_5991.d[56].get());
        }
 });
        self.f_ROOF_933(2, 20, 31, 27, 5, [M_5991.d[57].get(), M_5991.d[58].get(), M_5991.d[59].get()], 1);
        self.f_ROOF_933(4, 24, 41, 36, 4, [M_5991.d[57].get(), M_5991.d[58].get(), M_5991.d[59].get()], 1);
        self.f_zr_617_0(11, 26, 2, 1, M_5991.d[59].get());
        self.f_zr_617_0(116, 38, 12, 8, M_5991.d[60].get());
        self.f_zr_617_0(123, 38, 5, 8, M_5991.d[61].get());
        Arr::of([116.0, 121.0, 127.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_6007: f64 = b0_;         self.f_zr_617_4(x_6007, 38, 1, 8, M_5991.d[62].get());
 });
        self.f_zr_617_0(118, 40, 3, 4, M_5991.d[63].get());
        self.f_zr_617_0(123, 40, 4, 4, M_5991.d[63].get());
        self.f_ROOF_933(125, 15, 25, 33, 5, [M_5991.d[64].get(), M_5991.d[65].get(), M_5991.d[66].get()], 1);
        self.f_zr_617_0(123, 29, 3, 5, M_5991.d[67].get());
        self.f_zr_617_0(122, 29, 5, 1, M_5991.d[65].get());
        self.f_zr_617_0(0, 46, 33, 1, M_5991.d[5].get());
        self.f_zr_617_0(0, 47, 33, 17, M_5991.d[68].get());
        self.f_zr_617_0(82, 46, 46, 1, M_5991.d[5].get());
        self.f_zr_617_0(82, 47, 46, 17, M_5991.d[68].get());
        i_2_9112 = 0;;
        'l6: while (i_2_9112 < 9) {
            self.f_zr_617_0(((2 + (i_2_9112 * 4)) - (if (i_2_9112 > 7) { 60 } else { 0 })), 47, 1, 1, M_5991.d[5].get());
            self.f_zr_617_0((84 + (i_2_9112 * 5)), 47, 1, 1, M_5991.d[5].get());
            i_2_9112 = i_2_9112 + 1;
        }
        self.f_zr_617_0(29, 44, 1, 3, M_5991.d[69].get());
        self.f_zr_617_0(86, 44, 1, 3, M_5991.d[69].get());
        if !self.g_DRY_5769.get().some() {
            self.g_DRY_5769.set(Ta::<u8>::new(((128 * 64) as f64)));;
            x_3_9125 = 0;;
            'l7: while (x_3_9125 < 128) {
                y_5_9117 = 0;;
                'l8: while (y_5_9117 < 63) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9125, y_5_9117))) >= 2.6) {
                        break 'l8;
                    }
                    y_5_9117 = y_5_9117 + 1;
                }
                l_g_TOPY_5768.seti(x_3_9125, y_5_9117.min(58));;
                x_3_9125 = x_3_9125 + 1;
            }
            y_6_9118 = 24;;
            'l9: while (y_6_9118 < 31) {
                x_4_9126 = 50;;
                'l10: while (x_4_9126 < 64) {
                    self.g_DRY_5769.r().seti(((y_6_9118 * 128) + x_4_9126), 1);;
                    x_4_9126 = x_4_9126 + 1;
                }
                y_6_9118 = y_6_9118 + 1;
            }
        }
    }

    fn f_anon_1044(&self, S_6911: &R<S8>) {
        S_6911.rn_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_anon_1045(&self, S_6911: &R<S8>) {
        S_6911.fk2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_1046(&self, S_6911: &R<S8>) {
        S_6911.hs_.set(Arr::<R<S25>>::of(vec![]));;
    }

    fn f_anon_1047(&self, S_6911: &R<S8>) {
        S_6911.sp2_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_1048(&self, S_6911: &R<S8>) {
        S_6911.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1049(&self, S_6911: &R<S8>) {
        S_6911.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1050(&self, S_6911: &R<S8>) {
        S_6911.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1051(&self, S_6911: &R<S8>) {
        S_6911.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1052(&self, S_6911: &R<S8>) {
        S_6911.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_1053(&self, S_6911: &R<S8>) {
        S_6911.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_1054(&self, S_6911: &R<S8>) {
        S_6911.lf2_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_anon_1055(&self, S_6911: &R<S8>) {
        S_6911.wl_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1056(&self, S_6911: &R<S8>) {
        S_6911.rs_.set(Arr::<R<S28>>::of(vec![]));;
    }

    fn f_anon_1057(&self, S_6911: &R<S8>) {
        S_6911.L_.set(Arr::<R<S22>>::of(vec![]));;
    }

    fn f_anon_1058(&self, S_6911: &R<S8>) {
        S_6911.ls_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1059(&self, S_6911: &R<S8>) {
        S_6911.an_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1060(&self, S_6911: &R<S8>) {
        S_6911.av_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1061(&self, S_6911: &R<S8>) {
        S_6911.by_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1062(&self, S_6911: &R<S8>) {
        S_6911.bv_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1063(&self, S_6911: &R<S8>) {
        S_6911.lx_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1064(&self, S_6911: &R<S8>) {
        S_6911.ly_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1065(&self, S_6911: &R<S8>) {
        S_6911.lt_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1066(&self, S_6911: &R<S8>) {
        S_6911.cap_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_anon_1067(&self, S_6911: &R<S8>) {
        S_6911.ct_.set(Ta::<f64>::new(((8 + 2) as f64)));;
    }

    fn f_LITW_993_0(&self, S_6321: &R<S8>, x_6322: f64, i_6323: i64) -> f64 {
        let mut w_6324: f64 = f64::NAN;
        let mut h_6325: f64 = f64::NAN;
        let mut v_6326: f64 = f64::NAN;
        w_6324 = S_6321.wi_.get();
        h_6325 = S_6321.H_.get();
        v_6326 = vgf(&self.g_LON_5747.atf(w_6324), h_6325);
        if (((((w_6324 == 4.0) && !false) && !((self.g_OUTL_5858.get((i_6323 as f64))).is_nan())) && (S_6321.P_.r().get(4) > 0.6)) && (S_6321.stt_.get() > self.g_OUTL_5858.get((i_6323 as f64)))) {
            return 0.0;
        }
        if ((w_6324 == 8.0) && ((i_6323 == 2) || (i_6323 == 6))) {
            return 0.0;
        }
        return v_6326;
    }

    fn f_LITW_993_1(&self, S_6321: &R<S8>, x_6322: i64, i_6323: i64) -> f64 {
        let mut w_6324: f64 = f64::NAN;
        let mut h_6325: f64 = f64::NAN;
        let mut v_6326: f64 = f64::NAN;
        w_6324 = S_6321.wi_.get();
        h_6325 = S_6321.H_.get();
        v_6326 = vgf(&self.g_LON_5747.atf(w_6324), h_6325);
        if (((((w_6324 == 4.0) && !false) && !((self.g_OUTL_5858.get((i_6323 as f64))).is_nan())) && (S_6321.P_.r().get(4) > 0.6)) && (S_6321.stt_.get() > self.g_OUTL_5858.get((i_6323 as f64)))) {
            return 0.0;
        }
        if ((w_6324 == 8.0) && ((i_6323 == 2) || (i_6323 == 6))) {
            return 0.0;
        }
        return v_6326;
    }

    fn f_LITW_993_2(&self, S_6321: &R<S8>, x_6322: f64, i_6323: f64) -> f64 {
        let mut w_6324: f64 = f64::NAN;
        let mut h_6325: f64 = f64::NAN;
        let mut v_6326: f64 = f64::NAN;
        w_6324 = S_6321.wi_.get();
        h_6325 = S_6321.H_.get();
        v_6326 = vgf(&self.g_LON_5747.atf(w_6324), h_6325);
        if (((((w_6324 == 4.0) && !i_6323.is_nan()) && !(self.g_OUTL_5858.get(i_6323).is_nan())) && (S_6321.P_.r().get(4) > 0.6)) && (S_6321.stt_.get() > self.g_OUTL_5858.get(i_6323))) {
            return 0.0;
        }
        if ((w_6324 == 8.0) && ((i_6323 == 2.0) || (i_6323 == 6.0))) {
            return 0.0;
        }
        return v_6326;
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_lvl_954(&self, S_6072: &R<S8>) -> i64 {
        return i64f(m::round((49.0 - S_6072.mo_.get())));
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7119: f64 = f64::NAN;
        n_2_7119 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7119 - (i64f(m::floor(n_2_7119)) as f64));
    }

    fn f_land_1020(&self, S_6644: &R<S8>, x_6645: f64, i_6646: i64) -> f64 {
        let l_g_TOPY_5768 = self.g_TOPY_5768.sl();
        let mut x_2_9405: i64 = 0;
        x_2_9405 = self.f_clamp_2_1(i64f(m::floor(x_6645)), 0, 127);;
        return (if ((i_6646 % 3) == 0) { (if (l_g_TOPY_5768.get(x_2_9405) > 47.0) { 47.0 } else { l_g_TOPY_5768.get(x_2_9405) }) } else { m::min(62.0, m::max(((self.f_lvl_954(&S_6644) + 1) as f64), (50.0 + (self.f_hsh_84_0((((x_2_9405 as f64) * 1.7) + (i_6646 as f64))) * 13.0)))) });
    }

    fn f_RATE_961_0(&self, w_6137: f64, h_6138: i64) -> f64 {
        return (if (h_6138 == 2) { (if (w_6137 == 0.0) { 1.0 } else { (if (w_6137 == 6.0) { 0.5 } else { (if (w_6137 == 1.0) { 0.22 } else { 0.0 }) }) }) } else { 0.0 });
    }

    fn f_NEWL_962(&self, z_6139: i64) -> R<S22> {
        return { let t0: f64 = (if (z_6139 == 0) { (if (self.f_rU_134() < 0.4) { self.f_rR_135_0(16, 60) } else { self.f_rR_135_0(62, 100) }) } else { (if (z_6139 == 1) { self.f_rR_135_0(74, 93) } else { self.f_rR_135_0(76, 92) }) }); let t1: f64 = vg(&([44.001, 45.001, 47.001]), z_6139); let t2: f64 = (z_6139 as f64); let t3: f64 = (1.0 - 1e-7); let t4: f64 = self.f_rR_135_0(0, 6); R::new(S22 { x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), v_: Cell::new(t3), ph_: Cell::new(t4) }) };
    }

    fn f_rR_135_2(&self, a_1307: i64, b_1308: f64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * (b_1308 - (a_1307 as f64))));
    }

    fn f_q0_1072(&self, c_6927: &R<S22>, z_6928: i64, i_6929: i64) {
        {  let t0 = self.f_rR_135_2((if (z_6928 != 0) { 4 } else { 2 }), vg(&([38.0, 38.0, 36.0]), z_6928)); c_6927.y_.set(t0); };
        if (z_6928 == 2) {
            c_6927.x_.set(vg(&([70.0, 90.0, 84.0]), i_6929));;
            c_6927.y_.set(vg(&([14.0, 3.0, 22.0]), i_6929));;
        }
    }

    fn f_anon_1043(&self, S_6911: &R<S8>) {
        let mut k_6912: R<S12> = <R<S12>>::u();
        let mut h_6913: i64 = 0;
        let mut w_6914: f64 = f64::NAN;
        let mut i_6915: i64 = 0;
        let mut r_6916: f64 = f64::NAN;
        let mut z_6917: i64 = 0;
        let mut on_6918: f64 = f64::NAN;
        let mut i_2_9531: i64 = 0;
        let mut i_3_9532: i64 = 0;
        let mut i_4_9533: i64 = 0;
        let mut i_5_9534: i64 = 0;
        let mut i_6_9535: i64 = 0;
        let mut i_7_9536: i64 = 0;
        let mut i_8_9537: i64 = 0;
        let mut i_9_9538: i64 = 0;
        let mut i_10_9539: i64 = 0;
        let mut r_3_9541: f64 = f64::NAN;
        let mut r_4_9542: RngF = <RngF>::u();
        let mut r_5_9543: f64 = f64::NAN;
        k_6912 = S_6911.k0_.get();
        h_6913 = (if (k_6912.el_.get() < (-0.08)) { 2 } else { (if (k_6912.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6914 = S_6911.wi_.get();
        on_6918 = vg(&self.g_LON_5747.atf(w_6914), h_6913);
        S_6911.H_.set((h_6913 as f64));;
        self.f_anon_1044(&S_6911); self.f_anon_1045(&S_6911); self.f_anon_1046(&S_6911); self.f_anon_1047(&S_6911); self.f_anon_1048(&S_6911); self.f_anon_1049(&S_6911); self.f_anon_1050(&S_6911); self.f_anon_1051(&S_6911); self.f_anon_1052(&S_6911); self.f_anon_1053(&S_6911); self.f_anon_1054(&S_6911); self.f_anon_1055(&S_6911); self.f_anon_1056(&S_6911); self.f_anon_1057(&S_6911); self.f_anon_1058(&S_6911);
        self.f_anon_1059(&S_6911); self.f_anon_1060(&S_6911); self.f_anon_1061(&S_6911); self.f_anon_1062(&S_6911); self.f_anon_1063(&S_6911); self.f_anon_1064(&S_6911); self.f_anon_1065(&S_6911); self.f_anon_1066(&S_6911); self.f_anon_1067(&S_6911);
        i_6915 = 0;;
        'l1: while (i_6915 < 12) {
            r_6916 = (if ((i_6915 as f64) == w_6914) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_6911.Ld_.r().push(r_6916);
            let _ = S_6911.Gd_.r().push(r_6916);
            let _ = S_6911.P_.r().push(r_6916);
            let _ = S_6911.G_.r().push(r_6916);
            i_6915 = i_6915 + 1;
        }
        S_6911.gst_.set((self.g_GST_5745.getf(w_6914) + 1e-7));;
        S_6911.mo_.set((self.g_RISE_5744.getf(w_6914) + 1e-7));;
        S_6911.run_.set((self.g_RUN_5746.getf(w_6914) + 1e-7));;
        S_6911.sag_.set(Arr::<f64>::of(vec![(4.6 + 1e-7), (4.0 + 1e-7)]));;
        { let t0 = S_6911.sag_.get(); let t1 = t0.get(0); let t2 = (t1 + (((2.0 * S_6911.G_.r().get(8)) + (1.2 * S_6911.G_.r().get(3))) + (0.8 * S_6911.G_.r().get(10)))); t0.set(0, t2);  };
        { let t3 = S_6911.sag_.get(); let t4 = t3.get(1); let t5 = (t4 + ((1.6 * S_6911.G_.r().get(8)) + S_6911.G_.r().get(3))); t3.set(1, t5);  };
        S_6911.cph_.set(1e-7);;
        S_6911.camp_.set((0.5 + 1e-7));;
        S_6911.bz_.set(1e-7);;
        S_6911.bx_.set(1e-7);;
        {  let t6 = {  let t7 = 1e-7; S_6911.py_.set(t7); t7 }; S_6911.px_.set(t6); };
        S_6911.stt_.set((if (w_6914 == 4.0) { (20.0 + 1e-7) } else { 1e-7 }));;
        S_6911.swp_.set((if tr(on_6918) { (140.0 - 1e-7) } else { 1e-7 }));;
        S_6911.swo_.set((if tr(on_6918) { 1e-7 } else { (140.0 - 1e-7) }));;
        S_6911.fpos_.set((0.31 + 1e-7));;
        S_6911.fon_.set((if (w_6914 == 4.0) { 0.4 } else { (((if tr(on_6918) { 1 } else { 0 }) as f64) + 1e-7) }));;
        S_6911.wsum_.set(1e-7);;
        S_6911.rbh_.set(1e-7);;
        S_6911.kc_.set(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));;
        S_6911.ka_.set(1e-7);;
        S_6911.snc_.set(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));;
        S_6911.snc2_.set(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));;
        S_6911.lm_.set(0.0);;
        S_6911.fz_.set(1e-7);;
        {  let t8 = S_6911.wv_.get(); let t9 = (t8 + 1e-7); S_6911.wv_.set(t9);  };
        {  let t10 = S_6911.dr_.get(); let t11 = (t10 + 1e-7); S_6911.dr_.set(t11);  };
        {  let t12 = S_6911.cl_.get(); let t13 = (t12 + 1e-7); S_6911.cl_.set(t13);  };
        {  let t14 = S_6911.wr_.get(); let t15 = (t14 + 1e-7); S_6911.wr_.set(t15);  };
        {  let t16 = S_6911.sn_.get(); let t17 = (t16 + 1e-7); S_6911.sn_.set(t17);  };
        {  let t18 = S_6911.st_.get(); let t19 = (t18 + 1e-7); S_6911.st_.set(t19);  };
        S_6911.bo_.set(1e-7);;
        S_6911.bt_.set(1e-7);;
        S_6911.bg_.set((1000000000.0 + 0.5));;
        {  let t20 = S_6911.hz_.get(); let t21 = (t20 + 1e-7); S_6911.hz_.set(t21);  };
        S_6911.wsum_.set(1e-7);;
        S_6911.sno_.set(1e-7);;
        S_6911.lf_.set((-(1e-7)));;
        S_6911.lfi_.set(0.0);;
        S_6911.lft_.set(2.2);;
        S_6911.fsh_.set(1e-7);;
        S_6911.rbt_.set((-1.0 - 1e-7));;
        S_6911.rbv_.set(1e-7);;
        S_6911.wet_.set(false);;
        S_6911.dsc_.set(Arr::<f64>::of(vec![(80.0 + 1e-7), (10.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        {  let t22 = {  let t23 = {  let t24 = 1e-7; S_6911.hlf_.set(t24); t24 }; S_6911.snf_.set(t23); t23 }; S_6911.rnf_.set(t22); };
        S_6911.boy_.set(50.0);;
        S_6911.loy_.set(51.0);;
        S_6911.lox_.set(80.0);;
        S_6911.cx__.set(74.0);;
        S_6911.cy__.set(26.0);;
        i_2_9531 = 0;;
        'l2: while (i_2_9531 <= (8 + 1)) {
            { let t25 = S_6911.lt_.get(); let t26 = i_2_9531; let t27 = (if (i_2_9531 < 8) { self.f_LITW_993_0(&S_6911, (if (self.g_LN_5778.at(i_2_9531)._0_.get() < 0.0) { self.g_LN_5778.at(i_2_9531)._1_.get() } else { (if tr(self.g_LN_5778.at(i_2_9531)._0_.get()) { 72.0 } else { (13.0 + (34.0 * self.g_LN_5778.at(i_2_9531)._1_.get())) }) }), i_2_9531) } else { self.f_LITW_993_1(&S_6911, (if (i_2_9531 == 8) { 84 } else { 96 }), 20) }); t25.set(t26, t27); };
            S_6911.cap_.r().set(i_2_9531, (1.0 - 1e-7));;
            S_6911.ct_.r().set(i_2_9531, (9.0 + (Arr::<f64>::of(vec![5.0, 0.0, 21.0, 11.0, 29.0, 40.0, 16.0, 34.0, 25.0, 60.0])).get(i_2_9531)));;
            i_2_9531 = i_2_9531 + 1;
        }
        i_3_9532 = 0;;
        'l3: while (i_3_9532 < self.g_SMALL_5773.len()) {
            let _ = S_6911.ls_.get().push((self.f_LITW_993_2(&S_6911, self.g_SMALL_5773.at(i_3_9532)[0], f64::NAN) + 1e-7));
            i_3_9532 = i_3_9532 + 1;
        }
        i_4_9533 = 0;;
        'l4: while (i_4_9533 < self.g_WINS_5772.len()) {
            let _ = S_6911.wl_.r().push((((if tr(on_6918) { 1 } else { 0 }) as f64) + 1e-7));
            S_6911.wsum_.set((if tr(on_6918) { (1.0 - 1e-7) } else { 1e-7 }));;
            i_4_9533 = i_4_9533 + 1;
        }
        i_5_9534 = 0;;
        'l5: while (i_5_9534 < 8) {
            let _ = S_6911.rs_.r().push(R::new(S28 { t_: Cell::new((((5.0 * vg(&([0.0, 3.0, 6.0, 1.0, 4.0, 2.0, 5.0, 7.0]), i_5_9534)) + 4.0) + 1e-7)), s_: Cell::new((-1.0 - 1e-7)), c_: Cell::new((1.0 - 1e-7)) }));
            i_5_9534 = i_5_9534 + 1;
        }
        i_6_9535 = 0;;
        'l6: while (i_6_9535 < 110) {
            let _ = S_6911.rn_.get().push({ let t28: f64 = self.f_rR_135_0((-20), 130); let t29: f64 = self.f_rR_135_0((-6), 64); let t30: bool = false; let t31: f64 = self.f_rR_135_1(0.85, 1.15); let t32: f64 = 60.001; R::new(S23 { x_: Cell::new(t28), y_: Cell::new(t29), on_: Cell::new(t30), s_: Cell::new(t31), g_: Cell::new(t32) }) });
            i_6_9535 = i_6_9535 + 1;
        }
        i_7_9536 = 0;;
        'l7: while (i_7_9536 < 64) {
            r_3_9541 = self.f_rR_135_0((-6), 130);;
            let _ = S_6911.fk2_.get().push({ let t33: f64 = r_3_9541; let t34: f64 = self.f_rR_135_0((-4), 44); let t35: bool = ((w_6914 == 3.0) || ((w_6914 == 10.0) && ((i_7_9536 % 3) == 0))); let t36: f64 = self.f_rU_134(); let t37: f64 = self.f_rR_135_0(0, 6); let t38: f64 = (self.f_land_1020(&S_6911, r_3_9541, i_7_9536) + 1e-7); R::new(S24 { x_: Cell::new(t33), y_: Cell::new(t34), on_: Cell::new(t35), d_: Cell::new(t36), ph_: Cell::new(t37), g_: Cell::new(t38) }) });
            i_7_9536 = i_7_9536 + 1;
        }
        i_8_9537 = 0;;
        'l8: while (i_8_9537 < 26) {
            let _ = S_6911.hs_.get().push({ let t39: f64 = self.f_rR_135_0(2, 126); let t40: f64 = self.f_rR_135_0((-60), 20); let t41: f64 = 74.001; let t42: f64 = 1.001; let t43: f64 = 0.0; let t44: bool = (w_6914 == 9.0); let t45: f64 = 1e-7; let t46: f64 = 46.001; R::new(S25 { x_: Cell::new(t39), y_: Cell::new(t40), v_: Cell::new(t41), vx_: Cell::new(t42), b_: Cell::new(t43), on_: Cell::new(t44), w_: Cell::new(t45), g_: Cell::new(t46) }) });
            i_8_9537 = i_8_9537 + 1;
        }
        r_4_9542 = RngF::of(23.0);;
        i_9_9538 = 0;;
        'l9: while (i_9_9538 < 110) {
            let _ = S_6911.hp_.get().push([(i64f(m::floor((r_4_9542.clone().next() * 126.0))) as f64), r_4_9542.clone().next(), r_4_9542.clone().next()]);
            i_9_9538 = i_9_9538 + 1;
        }
        r_5_9543 = self.f_RATE_961_0(w_6914, h_6913);;
        if tr(r_5_9543) {
            z_6917 = 0;;
            'l10: while (z_6917 < 3) {
                i_10_9539 = 0;;
                'l11: while ((i_10_9539 as f64) < (vg(&([20.0, 9.0, 3.0]), z_6917) * r_5_9543)) {
                    let _ = S_6911.L_.get().push(self.f_NEWL_962(z_6917));
                    self.f_q0_1072(&S_6911.L_.r().get((S_6911.L_.r().len() - 1)), z_6917, i_10_9539);
                    i_10_9539 = i_10_9539 + 1;
                }
                z_6917 = z_6917 + 1;
            }
        }
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_n3_629(&self, a_4236: &Arr<f64>, w_4237: [f64; 3]) -> f64 {
        return (((a_4236.get(0) * w_4237[0]) + (a_4236.get(1) * w_4237[1])) + (a_4236.get(2) * w_4237[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6969: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6970: Arr<f64> = <Arr<f64>>::u();
        a_2_6969 = self.f_C_1(&a_324);;
        b_2_6970 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6969.get(0) + ((b_2_6970.get(0) - a_2_6969.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6969.get(1) + ((b_2_6970.get(1) - a_2_6969.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6969.get(2) + ((b_2_6970.get(2) - a_2_6969.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4307: &R<S34>, w_4308: &Arr<f64>, w3_4309: [f64; 3]) -> R<S13> {
        let mut o_4310: R<S13> = <R<S13>>::u();
        let mut i_4311: i64 = 0;
        let mut j_4312: i64 = 0;
        let mut g_4313: R<S35> = <R<S35>>::u();
        let mut s_4314: f64 = f64::NAN;
        let mut j_3_8354: i64 = 0;
        o_4310 = R::new(S13 { x_: Cell::new(0.0), y_: Cell::new(0.0), r_: Cell::new(0.0), c_: JC::new(<Arr<Arr<f64>>>::u()), s_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), v_: JC::new(<Arr<f64>>::u()), sq_: Cell::new(f64::NAN) });
        s_4314 = 0.0;
        i_4311 = 0;;
        'l1: while (i_4311 < 12) {
            'c1: {
                if (w_4308.get(i_4311) < 0.004) {
                    break 'c1;
                }
                g_4313 = gl_4307.dg(self.g_WXN_4055.get(i_4311));;
                s_4314 = (s_4314 + w_4308.get(i_4311));;
                {  let t0 = o_4310.x_.get(); let t1 = (t0 + (self.f_n3_629(&g_4313.x_.get(), w3_4309) * w_4308.get(i_4311))); o_4310.x_.set(t1);  };
                {  let t2 = o_4310.y_.get(); let t3 = (t2 + (self.f_n3_629(&g_4313.y_.get(), w3_4309) * w_4308.get(i_4311))); o_4310.y_.set(t3);  };
                {  let t4 = o_4310.r_.get(); let t5 = (t4 + (g_4313.r_.get() * w_4308.get(i_4311))); o_4310.r_.set(t5);  };
                j_4312 = 0;;
                'l2: while (j_4312 < 3) {
                    { let t6 = o_4310.s_.get(); let t7 = j_4312; let t8 = t6.get(t7); let t9 = (t8 + (vg(&g_4313.s_.get(), j_4312) * w_4308.get(i_4311))); t6.set(t7, t9);  };
                    j_4312 = j_4312 + 1;
                }
                {  let t10 = (if o_4310.c_.get().some() { o_4310.c_.get().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut c_4315: Arr<f64> = b0_; let mut j_4316: i64 = b1_;         return self.f_mix_4(&c_4315, &g_4313.c_.r().get(j_4316), (w_4308.get(i_4311) / s_4314));
 }) } else { g_4313.c_.get() }); o_4310.c_.set(t10); };
            }
            i_4311 = i_4311 + 1;
        }
        {  let t11 = o_4310.x_.get(); let t12 = (t11 / s_4314); o_4310.x_.set(t12);  };
        {  let t13 = o_4310.y_.get(); let t14 = (t13 / s_4314); o_4310.y_.set(t14);  };
        {  let t15 = o_4310.r_.get(); let t16 = (t15 / s_4314); o_4310.r_.set(t16);  };
        j_3_8354 = 0;;
        'l3: while (j_3_8354 < 3) {
            { let t17 = o_4310.s_.get(); let t18 = j_3_8354; let t19 = t17.get(t18); let t20 = (t19 / s_4314); t17.set(t18, t20);  };
            j_3_8354 = j_3_8354 + 1;
        }
        return o_4310.clone();
    }

    fn f_m3_628(&self, a_4228: &Arr<Arr<f64>>, w_4229: [f64; 3]) -> Arr<f64> {
        let mut x_4230: [f64; 3] = <[f64; 3]>::u();
        let mut y_4231: [f64; 3] = <[f64; 3]>::u();
        let mut z_4232: [f64; 3] = <[f64; 3]>::u();
        let mut q_4233: f64 = f64::NAN;
        let mut r_4234: f64 = f64::NAN;
        let mut s_4235: f64 = f64::NAN;
        x_4230 = self.f_labOf_13(&a_4228.get(0));
        y_4231 = self.f_labOf_13(&a_4228.get(1));
        z_4232 = self.f_labOf_13(&a_4228.get(2));
        q_4233 = w_4229[0];
        r_4234 = w_4229[1];
        s_4235 = w_4229[2];
        return self.f_fromLab_12([(((x_4230[0] * q_4233) + (y_4231[0] * r_4234)) + (z_4232[0] * s_4235)), (((x_4230[1] * q_4233) + (y_4231[1] * r_4234)) + (z_4232[1] * s_4235)), (((x_4230[2] * q_4233) + (y_4231[2] * r_4234)) + (z_4232[2] * s_4235))]);
    }

    fn f_palOf_639(&self, pal_4293: &R<S37>, nm_4294: Sym, q_4295: &R<S14>, w_4296: &Arr<f64>, w3_4297: [f64; 3]) -> Arr<f64> {
        let mut i_4298: i64 = 0;
        let mut s_4300: f64 = f64::NAN;
        let mut a_4301: f64 = f64::NAN;
        let mut b_4302: f64 = f64::NAN;
        let mut c_4303: f64 = f64::NAN;
        let mut one_4304: [f64; 3] = <[f64; 3]>::u();
        let mut e_4305: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut K_4306: f64 = f64::NAN;
        s_4300 = 0.0;
        a_4301 = 0.0;
        b_4302 = 0.0;
        c_4303 = 0.0;
        K_4306 = ((w3_4297[0] + (w3_4297[1] * 7.0)) + (w3_4297[2] * 53.0));
        if (K_4306 != self.g_PKEY_4058.get()) {
            self.g_PKEY_4058.set(K_4306);;
            self.g_PLAB_4057.set(<NMap<Arr<[f64; 3]>>>::of());;
        }
        e_4305 = { let t0 = self.g_PLAB_4057.r().get((nm_4294.0 as f64)); if t0.some() { t0 } else { { let t1 = self.g_PLAB_4057.get(); let t2 = nm_4294; let t3 = Arr::<[f64; 3]>::of(vec![]); t1.set((t2.0 as f64), t3.clone()); t3 } } };;
        i_4298 = 0;;
        'l1: while (i_4298 < 12) {
            'c1: {
                if (w_4296.get(i_4298) < 0.004) {
                    break 'c1;
                }
                if (w_4296.get(i_4298) > 0.996) {
                    return self.f_m3_628(&{ let t4 = (if (i_4298 != 0) { (pal_4293.dg(self.g_WXN_4055.get(i_4298))).dg(nm_4294) } else { <Arr<Arr<f64>>>::u() }); if t4.some() { t4 } else { Arr::<Arr<f64>>::of(vec![q_4295._1_.get(), q_4295._2_.get(), q_4295._3_.get()]) } }, w3_4297);
                }
                one_4304 = { let t6 = e_4305.get(i_4298); if t6.some() { t6 } else { { let t7 = i_4298; let t8 = self.f_labOf_13(&self.f_m3_628(&{ let t9 = (if (i_4298 != 0) { (pal_4293.dg(self.g_WXN_4055.get(i_4298))).dg(nm_4294) } else { <Arr<Arr<f64>>>::u() }); if t9.some() { t9 } else { Arr::<Arr<f64>>::of(vec![q_4295._1_.get(), q_4295._2_.get(), q_4295._3_.get()]) } }, w3_4297)); e_4305.set(t7, t8); t8 } } };;
                a_4301 = (a_4301 + (one_4304[0] * w_4296.get(i_4298)));;
                b_4302 = (b_4302 + (one_4304[1] * w_4296.get(i_4298)));;
                c_4303 = (c_4303 + (one_4304[2] * w_4296.get(i_4298)));;
                s_4300 = (s_4300 + w_4296.get(i_4298));;
            }
            i_4298 = i_4298 + 1;
        }
        return self.f_fromLab_12([(a_4301 / s_4300), (b_4302 / s_4300), (c_4303 / s_4300)]);
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_6971: Arr<f64> = <Arr<f64>>::u();
        c_2_6971 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6971.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6971.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6971.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_bankRow_632(&self, e_4255: i64, off_4256: f64, base_4257: f64, dir_4258: i64, m_4259: f64) {
        let mut x_4260: i64 = 0;
        let mut y_4261: i64 = 0;
        let mut h_4262: f64 = f64::NAN;
        let mut i_4263: i64 = 0;
        let mut d_4264: f64 = f64::NAN;
        let mut y_2_8344: i64 = 0;
        let mut i_3_8347: i64 = 0;
        d_4264 = self.g_DD_4030.r().getf(m_4259);
        x_4260 = 0;;
        'l1: while (x_4260 < 128) {
            h_4262 = self.g_CE_4049.at(e_4255).get((((i64f(m::floor(((x_4260 as f64) - off_4256))) % 192) + 192) % 192));;
            if (dir_4258 > 0) {
                y_4261 = 0.max(i64f(m::round((base_4257 - h_4262))));;
                'l2: while (y_4261 < 56) {
                    i_4263 = self.f_pI_615_0(x_4260, y_4261);;
                    if (d_4264 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4263))) {
                        self.g_B_4029.r().set(i_4263, m_4259);;
                    }
                    y_4261 = y_4261 + 1;
                }
            } else {
                y_2_8344 = 55.min(i64f(m::round((base_4257 + h_4262))));;
                'l3: while (y_2_8344 >= 0) {
                    i_3_8347 = self.f_pI_615_0(x_4260, y_2_8344);;
                    if (d_4264 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8347))) {
                        self.g_B_4029.r().set(i_3_8347, m_4259);;
                    }
                    y_2_8344 = y_2_8344 - 1;
                }
            }
            x_4260 = x_4260 + 1;
        }
    }

    fn f_zp_619(&self, p_4164: &Arr<[f64; 2]>, m_4165: f64) {
        let mut lo_4166: f64 = f64::NAN;
        let mut hi_4167: f64 = f64::NAN;
        let mut i_4168: i64 = 0;
        let mut n_4169: i64 = 0;
        let mut y_4170: i64 = 0;
        let mut xs_4171: Arr<f64> = <Arr<f64>>::u();
        let mut a_4172: [f64; 2] = <[f64; 2]>::u();
        let mut b_4173: [f64; 2] = <[f64; 2]>::u();
        let mut x_4174: i64 = 0;
        let mut i_2_8311: i64 = 0;
        let mut i_3_8312: i64 = 0;
        lo_4166 = 99.0;
        hi_4167 = -99.0;
        n_4169 = p_4164.len();
        i_4168 = 0;;
        'l1: while (i_4168 < n_4169) {
            lo_4166 = m::min(lo_4166, p_4164.at(i_4168)[1]);;
            hi_4167 = m::max(hi_4167, p_4164.at(i_4168)[1]);;
            i_4168 = i_4168 + 1;
        }
        y_4170 = 0.max(i64f(m::floor(lo_4166)));;
        'l2: while (y_4170 <= 63.min(i64f(m::ceil(hi_4167)))) {
            xs_4171 = Arr::<f64>::of(vec![]);;
            i_2_8311 = 0;;
            'l3: while (i_2_8311 < n_4169) {
                a_4172 = p_4164.get(i_2_8311);;
                b_4173 = p_4164.getf((((i_2_8311 + 1) as f64) % (n_4169 as f64)));;
                if ((a_4172[1] <= ((y_4170 as f64) + 0.5)) != (b_4173[1] <= ((y_4170 as f64) + 0.5))) {
                    let _ = xs_4171.push((a_4172[0] + (((((y_4170 as f64) + 0.5) - a_4172[1]) / (b_4173[1] - a_4172[1])) * (b_4173[0] - a_4172[0]))));
                }
                i_2_8311 = i_2_8311 + 1;
            }
            let _ = xs_4171.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4175: f64 = b0_; let mut v_4176: f64 = b1_;         return (u_4175 - v_4176);
 });
            i_3_8312 = 0;;
            'l4: while ((i_3_8312 + 1) < xs_4171.len()) {
                x_4174 = i64f(m::ceil((xs_4171.get(i_3_8312) - 0.5)));;
                'l5: while ((x_4174 as f64) < ((xs_4171.get((i_3_8312 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4174, y_4170, m_4165);
                    x_4174 = x_4174 + 1;
                }
                i_3_8312 = (i_3_8312 + 2);;
            }
            y_4170 = y_4170 + 1;
        }
    }

    fn f_bolt_634(&self, x_4272: f64, y_4273: f64, m_4274: f64, z_4275: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4272 + 2.0), y_4273], [(x_4272 + 9.0), y_4273], [(x_4272 + 5.0), (y_4273 + 11.0)], [(x_4272 + 10.0), (y_4273 + 11.0)], [(x_4272 - 3.0), (y_4273 + 31.0)], [(x_4272 + 1.0), (y_4273 + 17.0)], [(x_4272 - 4.0), (y_4273 + 17.0)]]), m_4274);
    }

    fn f_bank_633(&self, k_4265: &R<S12>, S_4266: &R<S8>, M_4267: &R<S30>, def_4268: &R<S19>) {
        let mut bk_4269: [f64; 3] = <[f64; 3]>::u();
        let mut up_4270: f64 = f64::NAN;
        let mut i_4271: i64 = 0;
        bk_4269 = { let t0 = def_4268.bk_.get(); if t0.some() { t0 } else { [13.0, 23.0, 33.0] } };
        up_4270 = ((1.0 - S_4266.cl_.get()) * 50.0);
        if (S_4266.cl_.get() < 0.01) {
            return;
        }
        i_4271 = 0;;
        'l1: while (i_4271 < 3) {
            self.f_bankRow_632(i_4271, ((S_4266.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4271)) + ((i_4271 * 70) as f64)), (((vg(&bk_4269, i_4271) + 5.0) + (i_4271 as f64)) + (up_4270 * (0.7 + ((i_4271 as f64) * 0.3)))), 1, M_4267.dg(self.st.cat(Sym(140), self.st.num(((i_4271 + 1) as f64)))));
            i_4271 = i_4271 + 1;
        }
        if (S_4266.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4266.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4268.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4266.wr_.get()))) + (4.0 * S_4266.st_.get())), (-1), M_4267.d[81].get());
            if (S_4266.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4266.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4268.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4266.st_.get()))), (-1), M_4267.d[82].get());
            }
        }
        if (S_4266.bo_.get() > 0.1) {
            self.f_bolt_634(S_4266.bp_.get()[0], ((S_4266.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150_0(S_4266.bo_.get(), 0.05, 0.7)))), M_4267.d[83].get(), 1);
        }
    }

    fn f_hour_922(&self, S_5932: &R<S8>, w3_5933: [f64; 3]) -> i64 {
        let mut h_5934: f64 = f64::NAN;
        h_5934 = S_5932.H_.get();
        return i64f({  let t0 = ((if (w3_5933[2] > (if (h_5934 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5933[0] > (if (h_5934 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5932.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_GU_945(&self, S_6018: &R<S8>, x_6019: f64) -> f64 {
        let mut u_6020: f64 = f64::NAN;
        u_6020 = (m::sin(((x_6019 * 0.045) - (S_6018.T_.get() * 1.05))) + (0.5 * m::sin(((x_6019 * 0.02) - (S_6018.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6020 * 0.75), 0, 1);
    }

    fn f_BRZ_946(&self, S_6021: &R<S8>, x_6022: f64) -> f64 {
        let mut u_6023: f64 = f64::NAN;
        u_6023 = ((x_6022 - S_6021.bx_.get()) / 9.0);
        return (S_6021.bz_.get() * m::exp(((-u_6023) * u_6023)));
    }

    fn f_WORKS_948(&self, S_6030: &R<S8>, dt_6031: f64) {
        let mut i_6032: i64 = 0;
        let mut a_6033: f64 = f64::NAN;
        let mut f_6034: f64 = f64::NAN;
        let mut x_6035: f64 = f64::NAN;
        let mut L_6036: R<S33> = <R<S33>>::u();
        let mut w_6037: f64 = f64::NAN;
        let mut a_2_9130: f64 = f64::NAN;
        w_6037 = S_6030.wi_.get();
        {  let t0 = S_6030.gst_.get(); let t1 = (t0 + self.f_clamp_2_2((self.g_GST_5745.getf(w_6037) - S_6030.gst_.get()), ((-dt_6031) * 0.12), (dt_6031 * 0.12))); S_6030.gst_.set(t1);  };
        {  let t2 = S_6030.mo_.get(); let t3 = (t2 + self.f_clamp_2_2((self.g_RISE_5744.getf(w_6037) - S_6030.mo_.get()), ((-dt_6031) * 0.22), (dt_6031 * 0.3))); S_6030.mo_.set(t3);  };
        {  let t4 = S_6030.run_.get(); let t5 = (t4 + self.f_clamp_2_2((self.g_RUN_5746.getf(w_6037) - S_6030.run_.get()), ((-dt_6031) * 0.15), (dt_6031 * 0.15))); S_6030.run_.set(t5);  };
        S_6030.bz_.set(((((S_6030.P_.r().get(0) + (0.7 * S_6030.P_.r().get(1))) + (0.8 * S_6030.P_.r().get(6))) + (0.45 * S_6030.P_.r().get(7))) + (0.35 * S_6030.P_.r().get(3))));;
        S_6030.bx_.set(((((S_6030.T_.get() * 11.0) + 150.0) % 200.0) - 24.0));;
        { let t6 = S_6030.sag_.get(); let t7 = t6.get(0); let t8 = (t7 + ((((((4.6 + (2.0 * S_6030.G_.r().get(8))) + (1.2 * S_6030.G_.r().get(3))) + (0.8 * S_6030.G_.r().get(10))) + (0.5 * S_6030.G_.r().get(2))) - S_6030.sag_.r().get(0)) * m::min(1.0, (dt_6031 * 0.5)))); t6.set(0, t8);  };
        { let t9 = S_6030.sag_.get(); let t10 = t9.get(1); let t11 = (t10 + (((((4.0 + (1.6 * S_6030.G_.r().get(8))) + S_6030.G_.r().get(3)) + (0.6 * S_6030.G_.r().get(10))) - S_6030.sag_.r().get(1)) * m::min(1.0, (dt_6031 * 0.5)))); t9.set(1, t11);  };
        i_6032 = 0;;
        'l1: while (i_6032 <= 8) {
            L_6036 = (if (i_6032 < 8) { self.g_LN_5778.get(i_6032) } else { <R<S33>>::u() });;
            x_6035 = (if L_6036.clone().some() { (if (L_6036._0_.get() < 0.0) { L_6036._1_.get() } else { (if tr(L_6036._0_.get()) { 72.0 } else { (13.0 + (34.0 * L_6036._1_.get())) }) }) } else { 84.0 });;
            f_6034 = (((7.4 * S_6030.gst_.get()) * (0.34 + (0.9 * self.f_GU_945(&S_6030, x_6035)))) + (3.1 * self.f_BRZ_946(&S_6030, x_6035)));;
            if (i_6032 == 5) {
                f_6034 = (f_6034 * 0.3);;
            }
            a_6033 = ((9.0 * (f_6034 - S_6030.an_.r().get(i_6032))) - (1.5 * S_6030.av_.r().get(i_6032)));;
            { let t12 = S_6030.av_.get(); let t13 = i_6032; let t14 = t12.get(t13); let t15 = (t14 + (a_6033 * dt_6031)); t12.set(t13, t15);  };
            { let t16 = S_6030.an_.get(); let t17 = i_6032; let t18 = self.f_clamp_2_0((S_6030.an_.r().get(i_6032) + (S_6030.av_.r().get(i_6032) * dt_6031)), (-4), 6); t16.set(t17, t18); };
            a_2_9130 = ((-60.0 * S_6030.by_.r().get(i_6032)) - (5.0 * S_6030.bv_.r().get(i_6032)));;
            { let t19 = S_6030.bv_.get(); let t20 = i_6032; let t21 = t19.get(t20); let t22 = (t21 + (a_2_9130 * dt_6031)); t19.set(t20, t22);  };
            { let t23 = S_6030.by_.get(); let t24 = i_6032; let t25 = self.f_clamp_2_0((S_6030.by_.r().get(i_6032) + (S_6030.bv_.r().get(i_6032) * dt_6031)), (-2), 2); t23.set(t24, t25); };
            i_6032 = i_6032 + 1;
        }
        {  let t26 = S_6030.cph_.get(); let t27 = (t26 + (dt_6031 * ((1.5 + ((2.6 * S_6030.gst_.get()) * (0.4 + self.f_GU_945(&S_6030, 84.0)))) + (1.6 * self.f_BRZ_946(&S_6030, 84.0))))); S_6030.cph_.set(t27);  };
        {  let t28 = ((0.55 + ((1.7 * S_6030.gst_.get()) * (0.3 + self.f_GU_945(&S_6030, 84.0)))) + (1.1 * self.f_BRZ_946(&S_6030, 84.0))); S_6030.camp_.set(t28); };
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_torn_738(&self, x_4874: f64) -> f64 {
        let l_g_TORN_4104 = self.g_TORN_4104.sl();
        let mut i_4875: i64 = 0;
        let mut f_4876: f64 = f64::NAN;
        i_4875 = i64f(m::floor(x_4874));
        f_4876 = (x_4874 - (i_4875 as f64));
        return ((l_g_TORN_4104.get((((i_4875 % 256) + 256) % 256)) * (1.0 - f_4876)) + (l_g_TORN_4104.get(((((i_4875 + 1) % 256) + 256) % 256)) * f_4876));
    }

    fn f_SKYB_957(&self, S_6088: &R<S8>, M_6089: &R<S30>) {
        let mut x_6090: i64 = 0;
        let mut y_6091: i64 = 0;
        let mut T_6092: f64 = f64::NAN;
        let mut i_6093: i64 = 0;
        let mut a_6094: i64 = 0;
        let mut b_6095: i64 = 0;
        let mut c_6096: i64 = 0;
        let mut s3_6097: f64 = f64::NAN;
        let mut m0_6098: f64 = f64::NAN;
        let mut m1_6099: f64 = f64::NAN;
        let mut m2_6100: f64 = f64::NAN;
        if (((((S_6088.W_.r().get(0) + S_6088.W_.r().get(5)) + S_6088.W_.r().get(6)) + S_6088.W_.r().get(7)) + S_6088.W_.r().get(11)) < 0.01) {
            return;
        }
        T_6092 = S_6088.T_.get();
        s3_6097 = M_6089.d[4].get();
        m0_6098 = M_6089.d[1].get();
        m1_6099 = M_6089.d[2].get();
        m2_6100 = M_6089.d[3].get();
        x_6090 = 0;;
        'l1: while (x_6090 < 128) {
            a_6094 = i64f(m::round((((12.0 + ((x_6090 as f64) * 0.05)) + (2.6 * m::sin((((x_6090 as f64) * 0.034) + (T_6092 * 0.05))))) + (0.8 * self.f_torn_738((((x_6090 as f64) * 0.16) + (T_6092 * 0.25)))))));;
            b_6095 = i64f(m::round((((23.0 - ((x_6090 as f64) * 0.035)) + (2.4 * m::sin(((((x_6090 as f64) * 0.041) - (T_6092 * 0.04)) + 2.0)))) + (0.8 * self.f_torn_738(((((x_6090 as f64) * 0.19) + 60.0) - (T_6092 * 0.2)))))));;
            c_6096 = i64f(m::round(((33.0 + (1.8 * m::sin(((((x_6090 as f64) * 0.05) + (T_6092 * 0.03)) + 4.0)))) + (0.7 * self.f_torn_738((((x_6090 as f64) * 0.22) + 120.0))))));;
            y_6091 = a_6094;;
            'l2: while (y_6091 < 47) {
                i_6093 = self.f_pI_615_0(x_6090, y_6091);;
                if ((self.g_B_4029.r().geti(i_6093) as f64) == s3_6097) {
                    self.g_B_4029.r().set(i_6093, (if (y_6091 < b_6095) { m2_6100 } else { (if (y_6091 < c_6096) { m1_6099 } else { m0_6098 }) }));;
                }
                y_6091 = y_6091 + 1;
            }
            x_6090 = x_6090 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4148: f64, y_4149: f64, w_4150: i64, h_4151: f64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = i64f(m::round(y_4149));;
        j_4153 = 0;
        'l1: while ((j_4153 as f64) < h_4151) {
            i_4154 = 0;
            'l2: while (i_4154 < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_TEAR_958_0(&self, x0_6101: f64, by_6102: f64, L_6103: &Arr<[f64; 2]>, sd_6104: i64, m_6105: f64, g_6106: i64) {
        let mut i_6107: i64 = 0;
        let mut j_6108: i64 = 0;
        let mut x_6109: i64 = 0;
        let mut h_6110: f64 = f64::NAN;
        let mut t_6111: f64 = f64::NAN;
        let mut b_6112: f64 = f64::NAN;
        let mut t_2_9157: i64 = 0;
        x_6109 = 0;
        h_6110 = 0.0;
        i_6107 = 0;;
        'l1: while (i_6107 < L_6103.len()) {
            j_6108 = 0;;
            'l2: while ((j_6108 as f64) < L_6103.at(i_6107)[0]) {
                t_6111 = L_6103.at(i_6107)[1];;
                h_6110 = (if (x_6109 != 0) { (h_6110 + self.f_clamp_2_0((t_6111 - h_6110), (-g_6106), g_6106)) } else { t_6111 });;
                b_6112 = (by_6102 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6109 as f64) / 4.0))) as f64) * 5.1) + (sd_6104 as f64))) * 1.8))) as f64));;
                t_2_9157 = i64f(m::round((h_6110 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6109 as f64) / 2.0))) as f64) * 3.7) + (sd_6104 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9157 > 0) {
                    self.f_zr_617_5((x0_6101 + (x_6109 as f64)), (by_6102 - (t_2_9157 as f64)), 1, m::max(1.0, ((b_6112 - by_6102) + (t_2_9157 as f64))), m_6105);
                }
                j_6108 = j_6108 + 1; x_6109 = x_6109 + 1;
            }
            i_6107 = i_6107 + 1;
        }
    }

    fn f_OVER_959(&self, S_6113: &R<S8>, T_6114: f64, M_6115: &R<S30>) {
        let mut l_6116: i64 = 0;
        let mut i_6117: i64 = 0;
        let mut j_6118: i64 = 0;
        let mut w_6119: [f64; 6] = <[f64; 6]>::u();
        let mut a_6120: Ta<f64> = <Ta<f64>>::u();
        let mut x_6121: i64 = 0;
        let mut y_6122: i64 = 0;
        let mut b_6123: i64 = 0;
        let mut v_6124: f64 = f64::NAN;
        let mut m_6125: f64 = f64::NAN;
        let mut d_6126: f64 = f64::NAN;
        let mut u_6127: f64 = f64::NAN;
        let mut hi_6128: f64 = f64::NAN;
        let mut j_2_9161: i64 = 0;
        let mut j_3_9162: i64 = 0;
        let mut i_2_9164: i64 = 0;
        let mut u_2_9172: f64 = f64::NAN;
        l_6116 = 0;;
        'l1: while (l_6116 < 2) {
            'c1: {
                a_6120 = self.g_OVP_5804.get(l_6116);;
                j_6118 = 0;;
                'l2: while (j_6118 < 6) {
                    a_6120.seti(j_6118, 0);;
                    j_6118 = j_6118 + 1;
                }
                i_6117 = 0;;
                'l3: while (i_6117 < 12) {
                    w_6119 = (if (self.g_OVC_5806.get((i_6117 as f64))).some() { (self.g_OVC_5806.get((i_6117 as f64))).get(l_6116) } else { self.g_OV0_5803 });;
                    j_2_9161 = 0;;
                    'l4: while (j_2_9161 < 6) {
                        { let t0 = j_2_9161; let t1 = a_6120.get(t0); let t2 = (t1 + (S_6113.W_.r().get(i_6117) * vg(&w_6119, j_2_9161))); a_6120.set(t0, t2);  };
                        j_2_9161 = j_2_9161 + 1;
                    }
                    i_6117 = i_6117 + 1;
                }
                hi_6128 = m::max(m::max(m::max(m::max(a_6120.get(0), a_6120.get(1)), a_6120.get(2)), a_6120.get(3)), a_6120.get(4));;
                if (hi_6128 < -6.0) {
                    break 'c1;
                }
                m_6125 = (if (l_6116 != 0) { M_6115.d[20].get() } else { M_6115.d[21].get() });;
                d_6126 = self.g_DD_4030.r().getf(m_6125);;
                x_6121 = 0;;
                'l5: while (x_6121 < 128) {
                    v_6124 = (((x_6121 as f64) + (T_6114 * (if (l_6116 != 0) { 1.6 } else { 1.0 }))) + ((l_6116 * 70) as f64));;
                    j_3_9162 = (i32i(x_6121) >> (5 & 31));;
                    u_6127 = (((x_6121 - (j_3_9162 * 32)) as f64) / 32.0);;
                    u_2_9172 = ((u_6127 * u_6127) * (3.0 - (2.0 * u_6127)));;
                    b_6123 = i64f(m::round(((a_6120.get(j_3_9162) + ((a_6120.get((j_3_9162 + 1)) - a_6120.get(j_3_9162)) * u_2_9172)) + (a_6120.get(5) * (self.f_torn_738((v_6124 * 0.42)) + (0.5 * self.f_torn_738(((v_6124 * 0.17) + 40.0))))))));;
                    if (b_6123 > 45) {
                        b_6123 = 45;;
                    }
                    y_6122 = 0;;
                    'l6: while (y_6122 < b_6123) {
                        i_2_9164 = self.f_pI_615_0(x_6121, y_6122);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9164)) <= d_6126) {
                            self.g_B_4029.r().set(i_2_9164, m_6125);;
                        }
                        y_6122 = y_6122 + 1;
                    }
                    x_6121 = x_6121 + 1;
                }
            }
            l_6116 = l_6116 + 1;
        }
    }

    fn f_SKY_960(&self, S_6129: &R<S8>, M_6130: &R<S30>, T_6131: f64) {
        let mut n_6132: i64 = 0;
        let mut d_6133: R<S39> = <R<S39>>::u();
        let mut u_6134: f64 = f64::NAN;
        let mut x_6135: i64 = 0;
        let mut q_6136: i64 = 0;
        q_6136 = 2;
        n_6132 = 0;;
        'l1: while (n_6132 < self.g_CLOUDS_5807.len()) {
            'c1: {
                d_6133 = self.g_CLOUDS_5807.get(n_6132);;
                u_6134 = S_6129.P_.r().getf(d_6133._0_.get());;
                if (u_6134 < 0.005) {
                    break 'c1;
                }
                x_6135 = i64f(m::round(((d_6133._1_.get() + (d_6133._3_.get() * m::sin(((T_6131 * 0.13) + ((n_6132 * 2) as f64))))) + (((1.0 - u_6134) * 84.0) * d_6133._4_.get()))));;
                self.f_TEAR_958_0(((x_6135 as f64) + d_6133._5_.r()._0_.get()), (d_6133._2_.get() + d_6133._5_.r()._1_.get()), &d_6133._5_.r()._2_.get(), ((n_6132 * 7) + 1), M_6130.d[17].get(), q_6136);
                self.f_TEAR_958_0(((x_6135 as f64) + d_6133._6_.r()._0_.get()), (d_6133._2_.get() + d_6133._6_.r()._1_.get()), &d_6133._6_.r()._2_.get(), ((n_6132 * 7) + 3), M_6130.d[18].get(), q_6136);
                self.f_TEAR_958_0(((x_6135 as f64) + d_6133._7_.r()._0_.get()), (d_6133._2_.get() + d_6133._7_.r()._1_.get()), &d_6133._7_.r()._2_.get(), ((n_6132 * 7) + 5), M_6130.d[19].get(), q_6136);
            }
            n_6132 = n_6132 + 1;
        }
        self.f_OVER_959(&S_6129, T_6131, &M_6130);
    }

    fn f_RATE_961_1(&self, w_6137: f64, h_6138: f64) -> f64 {
        return (if (h_6138 == 2.0) { (if (w_6137 == 0.0) { 1.0 } else { (if (w_6137 == 6.0) { 0.5 } else { (if (w_6137 == 1.0) { 0.22 } else { 0.0 }) }) }) } else { 0.0 });
    }

    fn f_zr_617_6(&self, x_4148: f64, y_4149: i64, w_4150: f64, h_4151: i64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = i64f(m::round(x_4148));;
        y_2_8306 = y_4149;;
        j_4153 = 0;
        'l1: while (j_4153 < h_4151) {
            i_4154 = 0;
            'l2: while ((i_4154 as f64) < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_SKYLAN_963(&self, k_6140: &R<S12>, S_6141: &R<S8>, M_6142: &R<S30>) {
        let mut i_6143: i64 = 0;
        let mut z_6144: i64 = 0;
        let mut c_6145: R<S22> = <R<S22>>::u();
        let mut x_6146: f64 = f64::NAN;
        let mut y_6147: f64 = f64::NAN;
        let mut r_6148: f64 = f64::NAN;
        let mut dt_6149: f64 = f64::NAN;
        let mut rt_6150: f64 = f64::NAN;
        let mut calm_6151: bool = false;
        let mut z_3_9180: i64 = 0;
        let mut c_3_9182: R<S22> = <R<S22>>::u();
        let mut x_2_9183: i64 = 0;
        let mut y_2_9185: i64 = 0;
        dt_6149 = k_6140.dt_.get();
        rt_6150 = self.f_RATE_961_1(S_6141.wi_.get(), S_6141.H_.get());
        calm_6151 = (((((((S_6141.P_.r().get(2) + S_6141.P_.r().get(3)) + S_6141.P_.r().get(4)) + S_6141.P_.r().get(5)) + S_6141.P_.r().get(8)) + S_6141.P_.r().get(9)) + S_6141.P_.r().get(10)) < 0.04);
        if (tr(rt_6150) && calm_6151) {
            z_6144 = 0;;
            'l1: while (z_6144 < 3) {
                if (self.f_rU_134() < ((dt_6149 * rt_6150) * vg(&([0.75, 0.42, 0.17]), z_6144))) {
                    c_6145 = self.f_NEWL_962(z_6144);;
                    c_6145.v_.set(0.2);;
                    if ((z_6144 == 1) && (self.f_rU_134() < 0.3)) {
                        {  let t0 = self.f_rR_135_0(56, 61); c_6145.x_.set(t0); };
                        c_6145.y_.set(19.001);;
                        c_6145.ph_.set(0.5);;
                    }
                    let _ = S_6141.L_.r().push(c_6145.clone());
                }
                z_6144 = z_6144 + 1;
            }
        }
        i_6143 = (S_6141.L_.r().len() - 1);;
        'l2: while (i_6143 >= 0) {
            'c2: {
                c_3_9182 = S_6141.L_.r().get(i_6143);;
                c_3_9182.v_.set(m::min(1.0, (c_3_9182.v_.get() + (dt_6149 * 0.3))));;
                {  let t1 = c_3_9182.y_.get(); let t2 = (t1 - (((vgf(&([1.5, 2.5, 3.7]), c_3_9182.z_.get()) * dt_6149) * c_3_9182.v_.get()) * (if (tr(rt_6150) && calm_6151) { 1.0 } else { 2.2 }))); c_3_9182.y_.set(t2);  };
                {  let t3 = c_3_9182.x_.get(); let t4 = (t3 + (((0.4 + (k_6140.wf_.get() * 5.0)) * vgf(&([0.4, 0.7, 1.0]), c_3_9182.z_.get())) * dt_6149)); c_3_9182.x_.set(t4);  };
                if (c_3_9182.y_.get() < -12.0) {
                    let _ = S_6141.L_.r().splice((i_6143 as f64), 1.0, vec![]);
                    break 'c2;
                }
                x_6146 = (c_3_9182.x_.get() + (m::sin(((S_6141.T_.get() * 0.5) + c_3_9182.ph_.get())) * (0.6 + (c_3_9182.z_.get() * 0.5))));;
                y_6147 = c_3_9182.y_.get();;
                if (c_3_9182.z_.get() == 0.0) {
                    self.f_zr_617_3(x_6146, y_6147, 2, 2, M_6142.d[22].get());
                } else {
                    if (c_3_9182.z_.get() == 1.0) {
                        self.f_zr_617_3((x_6146 - 1.0), y_6147, 4, 5, M_6142.d[23].get());
                        self.f_zr_617_3(x_6146, (y_6147 + 2.0), 2, 3, M_6142.d[24].get());
                    } else {
                        x_2_9183 = i64f(m::round(x_6146));;
                        y_2_9185 = i64f(m::round(y_6147));;
                        z_3_9180 = 0;;
                        'l3: while (z_3_9180 < 9) {
                            r_6148 = (Arr::<f64>::of(vec![2.0, 3.0, 3.0, 3.0, 3.0, 3.0, 2.0, 2.0, 1.0])).get(z_3_9180);;
                            self.f_zr_617_6(((x_2_9183 as f64) - r_6148), (y_2_9185 + z_3_9180), ((r_6148 * 2.0) + 1.0), 1, M_6142.d[25].get());
                            if (z_3_9180 > 2) {
                                self.f_zr_617_6((((x_2_9183 as f64) - r_6148) + 1.0), (y_2_9185 + z_3_9180), ((r_6148 * 2.0) - 1.0), 1, M_6142.d[26].get());
                            }
                            z_3_9180 = z_3_9180 + 1;
                        }
                    }
                }
            }
            i_6143 = i_6143 - 1;
        }
    }

    fn f_zs_616_2(&self, x_4144: i64, y_4145: f64, m_4146: f64) {
        let mut i_4147: i64 = 0;
        let mut x_2_8303: i64 = 0;
        let mut y_2_8304: i64 = 0;
        x_2_8303 = x_4144;;
        y_2_8304 = i64f(m::floor(y_4145));;
        if ((((x_2_8303 < 0) || (y_2_8304 < 0)) || (x_2_8303 >= 128)) || (y_2_8304 >= 64)) {
            return;
        }
        i_4147 = (((y_2_8304 * 136) + x_2_8303) + 548);
        if (self.g_DD_4030.r().getf(m_4146) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4147))) {
            self.g_B_4029.r().set(i_4147, m_4146);;
        }
    }

    fn f_WILLOW_952(&self, S_6063: &R<S8>, M_6064: &R<S30>) {
        let mut i_6065: i64 = 0;
        let mut j_6066: i64 = 0;
        let mut n_6067: i64 = 0;
        let mut b_6069: i64 = 0;
        let mut w_6070: f64 = f64::NAN;
        let mut j_2_9142: i64 = 0;
        j_6066 = 0;;
        'l1: while (j_6066 < 9) {
            self.f_zs_616_0((91 - (if (j_6066 > 5) { 1 } else { 0 })), (45 - j_6066), M_6064.d[27].get());
            j_6066 = j_6066 + 1;
        }
        i_6065 = 0;;
        'l2: while (i_6065 < 9) {
            n_6067 = (5 + i64f(m::floor((self.f_hsh_84_0(((i_6065 as f64) * 2.7)) * 5.0))));;
            b_6069 = (87 + i_6065);;
            w_6070 = ((((2.8 * S_6063.gst_.get()) * (0.3 + self.f_GU_945(&S_6063, 90.0))) + (2.4 * self.f_BRZ_946(&S_6063, 90.0))) + (0.4 * m::sin(((S_6063.T_.get() * 0.9) + (i_6065 as f64)))));;
            j_2_9142 = 0;;
            'l3: while (j_2_9142 < n_6067) {
                self.f_zs_616_2(i64f(m::round(((b_6069 as f64) + (((w_6070 * (j_2_9142 as f64)) * (j_2_9142 as f64)) / 60.0)))), ((36.0 + (((i_6065 - 4).abs() as f64) * 0.6)) + (j_2_9142 as f64)), (if (((i_6065 + j_2_9142) % 3) != 0) { M_6064.d[28].get() } else { M_6064.d[29].get() }));
                j_2_9142 = j_2_9142 + 1;
            }
            i_6065 = i_6065 + 1;
        }
    }

    fn f_STRP_947_0(&self, S_6024: &R<S8>, n_6025: i64, u_6026: f64) {
        let mut a_6027: [f64; 4] = <[f64; 4]>::u();
        let mut q_6028: f64 = f64::NAN;
        let mut x_6029: f64 = f64::NAN;
        a_6027 = (if (n_6025 != 0) { self.g_A1__5790 } else { self.g_A0__5789 });
        q_6028 = ((4.0 * u_6026) * (1.0 - u_6026));
        x_6029 = (a_6027[0] + ((a_6027[2] - a_6027[0]) * u_6026));
        {  let t0 = ((a_6027[1] + ((a_6027[3] - a_6027[1]) * u_6026)) + (q_6028 * (S_6024.sag_.r().get(n_6025) - ((0.9 * S_6024.gst_.get()) * self.f_GU_945(&S_6024, x_6029))))); S_6024.py_.set(t0); };
        {  let t1 = (x_6029 + (((q_6028 * 1.7) * S_6024.gst_.get()) * self.f_GU_945(&S_6024, x_6029))); S_6024.px_.set(t1); };
    }

    fn f_STRP_947_1(&self, S_6024: &R<S8>, n_6025: f64, u_6026: f64) {
        let mut a_6027: [f64; 4] = <[f64; 4]>::u();
        let mut q_6028: f64 = f64::NAN;
        let mut x_6029: f64 = f64::NAN;
        a_6027 = (if tr(n_6025) { self.g_A1__5790 } else { self.g_A0__5789 });
        q_6028 = ((4.0 * u_6026) * (1.0 - u_6026));
        x_6029 = (a_6027[0] + ((a_6027[2] - a_6027[0]) * u_6026));
        {  let t0 = ((a_6027[1] + ((a_6027[3] - a_6027[1]) * u_6026)) + (q_6028 * (S_6024.sag_.r().getf(n_6025) - ((0.9 * S_6024.gst_.get()) * self.f_GU_945(&S_6024, x_6029))))); S_6024.py_.set(t0); };
        {  let t1 = (x_6029 + (((q_6028 * 1.7) * S_6024.gst_.get()) * self.f_GU_945(&S_6024, x_6029))); S_6024.px_.set(t1); };
    }

    fn f_LANTPOS_949(&self, S_6038: &R<S8>, i_6039: i64) {
        let mut L_6040: R<S33> = <R<S33>>::u();
        let mut p_6041: R<S43> = <R<S43>>::u();
        let mut a_6042: f64 = f64::NAN;
        L_6040 = self.g_LN_5778.get(i_6039);
        p_6041 = self.g_SPR_5775.dg(L_6040._3_.get());
        a_6042 = S_6038.an_.r().get(i_6039);
        if (L_6040._0_.get() < 0.0) {
            S_6038.px_.set(L_6040._1_.get());;
            S_6038.py_.set(L_6040._2_.get());;
        } else {
            self.f_STRP_947_1(&S_6038, L_6040._0_.get(), L_6040._1_.get());
        }
        S_6038.lx_.r().seti(i_6039, i64f(m::round((S_6038.px_.get() + (a_6042 * (if (L_6040._0_.get() < 0.0) { 0.55 } else { 1.0 }))))));;
        S_6038.ly_.r().seti(i_6039, i64f(m::round((((S_6038.py_.get() + 1.0) - ((0.075 * a_6042) * a_6042)) + S_6038.by_.r().get(i_6039)))));;
    }

    fn f_zs_616_3(&self, x_4144: f64, y_4145: f64, m_4146: f64) {
        let mut i_4147: i64 = 0;
        let mut x_2_8303: i64 = 0;
        let mut y_2_8304: i64 = 0;
        x_2_8303 = i64f(m::floor(x_4144));;
        y_2_8304 = i64f(m::floor(y_4145));;
        if ((((x_2_8303 < 0) || (y_2_8304 < 0)) || (x_2_8303 >= 128)) || (y_2_8304 >= 64)) {
            return;
        }
        i_4147 = (((y_2_8304 * 136) + x_2_8303) + 548);
        if (self.g_DD_4030.r().getf(m_4146) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4147))) {
            self.g_B_4029.r().set(i_4147, m_4146);;
        }
    }

    fn f_zr_617_7(&self, x_4148: i64, y_4149: i64, w_4150: f64, h_4151: f64, m_4152: f64) {
        let mut j_4153: i64 = 0;
        let mut i_4154: i64 = 0;
        let mut x_2_8305: i64 = 0;
        let mut y_2_8306: i64 = 0;
        x_2_8305 = x_4148;;
        y_2_8306 = y_4149;;
        j_4153 = 0;
        'l1: while ((j_4153 as f64) < h_4151) {
            i_4154 = 0;
            'l2: while ((i_4154 as f64) < w_4150) {
                self.f_zs_616_0((x_2_8305 + i_4154), (y_2_8306 + j_4153), m_4152);
                i_4154 = i_4154 + 1;
            }
            j_4153 = j_4153 + 1;
        }
    }

    fn f_zl_621(&self, x0_4177: f64, y0_4178: f64, x1_4179: i64, y1_4180: i64, m_4181: f64, th_4182: f64) {
        let mut n_4183: i64 = 0;
        let mut o_4184: f64 = f64::NAN;
        let mut i_4185: i64 = 0;
        let mut x_4186: i64 = 0;
        let mut y_4187: i64 = 0;
        let mut th_2_8317: f64 = f64::NAN;
        th_2_8317 = { let t0 = th_4182; if tr(t0) { t0 } else { 1.0 } };;
        n_4183 = 1.max(i64f(m::ceil(m::max(m::abs(((x1_4179 as f64) - x0_4177)), m::abs(((y1_4180 as f64) - y0_4178))))));
        o_4184 = ((th_2_8317 - 1.0) / 2.0);
        i_4185 = 0;
        'l1: while (i_4185 <= n_4183) {
            x_4186 = i64f(m::round(((x0_4177 + ((((x1_4179 as f64) - x0_4177) * (i_4185 as f64)) / (n_4183 as f64))) - o_4184)));
            y_4187 = i64f(m::round(((y0_4178 + ((((y1_4180 as f64) - y0_4178) * (i_4185 as f64)) / (n_4183 as f64))) - o_4184)));
            if (th_2_8317 == 1.0) {
                self.f_zs_616_0(x_4186, y_4187, m_4181);
            } else {
                self.f_zr_617_7(x_4186, y_4187, th_2_8317, th_2_8317, m_4181);
            }
            i_4185 = i_4185 + 1;
        }
    }

    fn f_CARPIN_951(&self, S_6054: &R<S8>, M_6055: &R<S30>) {
        let l_g_CO_5783 = self.g_CO_5783.sl();
        let mut i_6056: i64 = 0;
        let mut j_6057: i64 = 0;
        let mut x_6058: i64 = 0;
        let mut y_6059: i64 = 0;
        let mut r_6060: Sym = Sym(0);
        let mut a_6061: f64 = f64::NAN;
        let mut m_6062: f64 = f64::NAN;
        let mut i_2_9140: i64 = 0;
        a_6061 = S_6054.an_.r().get(8);
        m_6062 = M_6055.d[13].get();
        self.f_STRP_947_0(&S_6054, 1, 0.58);
        S_6054.cx__.set(({ let a_ = i64f(m::round(((S_6054.px_.get() + (a_6061 * 0.8)) - 13.0))); x_6058 = a_; a_ } as f64));;
        S_6054.cy__.set(({ let a_ = i64f(m::round(((S_6054.py_.get() + 3.0) + S_6054.by_.r().get(8)))); y_6059 = a_; a_ } as f64));;
        i_6056 = 0;;
        'l1: while (i_6056 < 26) {
            l_g_CO_5783.seti(i_6056, i64f(m::round(((((S_6054.camp_.get() * m::pow(((i_6056 as f64) / 25.0), 1.3)) * 1.5) * m::sin((S_6054.cph_.get() - ((i_6056 as f64) * 0.2)))) - ((0.02 * (i_6056 as f64)) * a_6061)))));;
            i_6056 = i_6056 + 1;
        }
        self.f_STRP_947_0(&S_6054, 1, 0.4);
        self.f_zl_621(S_6054.px_.get(), S_6054.py_.get(), (x_6058 + 7), (y_6059 + 2), M_6055.d[30].get(), f64::NAN);
        self.f_STRP_947_0(&S_6054, 1, 0.72);
        self.f_zl_621(S_6054.px_.get(), S_6054.py_.get(), (x_6058 + 15), ((y_6059 + 1) + l_g_CO_5783.geti(15)), M_6055.d[30].get(), f64::NAN);
        j_6057 = 0;;
        'l2: while (j_6057 < 12) {
            r_6060 = self.g_CARP_5780.get(j_6057);;
            i_2_9140 = 0;;
            'l3: while (i_2_9140 < 26) {
                if (self.st.code_at(r_6060, (i_2_9140 as f64)) != 46.0) {
                    self.f_zs_616_0((x_6058 + i_2_9140), ((y_6059 + j_6057) + l_g_CO_5783.geti(i_2_9140)), m_6062);
                }
                i_2_9140 = i_2_9140 + 1;
            }
            j_6057 = j_6057 + 1;
        }
    }

    fn f_STRINGS_950(&self, S_6043: &R<S8>, M_6044: &R<S30>) {
        let mut n_6045: i64 = 0;
        let mut i_6046: i64 = 0;
        let mut x_6047: f64 = f64::NAN;
        let mut y_6048: f64 = f64::NAN;
        let mut L_6049: R<S33> = <R<S33>>::u();
        let mut p_6050: R<S43> = <R<S43>>::u();
        let mut q_6051: Arr<f64> = <Arr<f64>>::u();
        let mut j_6052: i64 = 0;
        let mut m_6053: f64 = f64::NAN;
        let mut i_3_9133: i64 = 0;
        m_6053 = M_6044.d[12].get();
        n_6045 = 0;;
        'l1: while (n_6045 < 2) {
            i_6046 = 0;;
            'l2: while (i_6046 <= 44) {
                self.f_STRP_947_0(&S_6043, n_6045, ((i_6046 as f64) / 44.0));
                self.f_zs_616_0(i64f(m::round(S_6043.px_.get())), i64f(m::round(S_6043.py_.get())), M_6044.d[30].get());
                i_6046 = i_6046 + 1;
            }
            n_6045 = n_6045 + 1;
        }
        i_3_9133 = 0;;
        'l3: while (i_3_9133 < 8) {
            self.f_LANTPOS_949(&S_6043, i_3_9133);
            L_6049 = self.g_LN_5778.get(i_3_9133);;
            p_6050 = self.g_SPR_5775.dg(L_6049._3_.get());;
            q_6051 = p_6050.p_.get();;
            x_6047 = S_6043.lx_.r().get(i_3_9133);;
            y_6048 = S_6043.ly_.r().get(i_3_9133);;
            j_6052 = 0;;
            'l4: while (j_6052 < q_6051.len()) {
                self.f_zs_616_3((x_6047 + q_6051.get(j_6052)), (y_6048 + q_6051.get((j_6052 + 1))), m_6053);
                j_6052 = (j_6052 + 4);;
            }
            i_3_9133 = i_3_9133 + 1;
        }
        self.f_CARPIN_951(&S_6043, &M_6044);
    }

    fn f_SAW_953(&self, u_6071: f64) -> f64 {
        let mut u_2_9146: f64 = f64::NAN;
        u_2_9146 = (u_6071 - (i64f(m::floor(u_6071)) as f64));;
        return (if (u_2_9146 < 0.72) { m::pow((u_2_9146 / 0.72), 1.7) } else { (1.0 - ((u_2_9146 - 0.72) / 0.28)) });
    }

    fn f_WATER_955(&self, S_6073: &R<S8>, M_6074: &R<S30>) {
        let l_g_WVY_5797 = self.g_WVY_5797.sl();
        let mut x_6075: i64 = 0;
        let mut y_6076: i64 = 0;
        let mut i_6077: i64 = 0;
        let mut b_6078: f64 = f64::NAN;
        let mut y0_6079: f64 = f64::NAN;
        let mut am_6080: f64 = f64::NAN;
        let mut d_6081: f64 = f64::NAN;
        let mut T_6082: f64 = f64::NAN;
        y0_6079 = (49.0 - S_6073.mo_.get());
        am_6080 = (((2.4 * S_6073.P_.r().get(4)) + (0.5 * S_6073.P_.r().get(5))) + (0.5 * S_6073.P_.r().get(8)));
        d_6081 = self.g_DD_4030.r().getf(M_6074.d[14].get());
        T_6082 = S_6073.T_.get();
        x_6075 = 0;;
        'l1: while (x_6075 < 128) {
            b_6078 = (y0_6079 - (if (am_6080 > 0.05) { ((am_6080 * self.f_SAW_953(((((x_6075 as f64) - (T_6082 * 8.0)) / 23.0) + (0.18 * m::sin(((x_6075 as f64) * 0.05)))))) - (am_6080 * 0.35)) } else { 0.0 }));;
            l_g_WVY_5797.set(x_6075, b_6078);;
            y_6076 = i64f(m::round(b_6078));;
            'l2: while (y_6076 < 64) {
                i_6077 = self.f_pI_615_0(x_6075, y_6076);;
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6077)) <= d_6081) {
                    self.g_B_4029.r().set(i_6077, M_6074.d[14].get());;
                }
                y_6076 = y_6076 + 1;
            }
            x_6075 = x_6075 + 1;
        }
    }

    fn f_BOAT_956(&self, S_6083: &R<S8>, M_6084: &R<S30>) {
        let l_g_WVY_5797 = self.g_WVY_5797.sl();
        let mut x_6085: i64 = 0;
        let mut y_6086: i64 = 0;
        let mut t_6087: i64 = 0;
        let mut t_2_9150: i64 = 0;
        x_6085 = 17;
        y_6086 = i64f(m::round(((l_g_WVY_5797.get(17) + 1.0) + (0.5 * m::sin((S_6083.T_.get() * 0.8))))));
        t_6087 = (if ((m::sin(((S_6083.T_.get() * 0.8) + 1.0)) * ((0.6 + S_6083.P_.r().get(4)) + (0.6 * S_6083.P_.r().get(5)))) > 0.9) { 1 } else { 0 });
        self.f_zr_617_0((x_6085 - 8), y_6086, 17, 2, M_6084.d[31].get());
        self.f_zr_617_0((x_6085 - 6), (y_6086 + 2), 13, 1, M_6084.d[32].get());
        self.f_zr_617_0((x_6085 - 10), ((y_6086 - 1) + t_6087), 3, 1, M_6084.d[33].get());
        self.f_zr_617_0((x_6085 + 8), ((y_6086 - 1) - t_6087), 3, 1, M_6084.d[33].get());
        self.f_zr_617_0((x_6085 - 7), ((y_6086 - 1) + (if (t_6087 != 0) { 0 } else { 0 })), 16, 1, M_6084.d[33].get());
        self.f_zr_617_0((x_6085 - 4), (y_6086 - 5), 8, 1, M_6084.d[34].get());
        self.f_zr_617_0((x_6085 - 5), (y_6086 - 4), 10, 3, M_6084.d[34].get());
        t_2_9150 = 0;;
        'l1: while (t_2_9150 < 3) {
            self.f_zr_617_0(((x_6085 - 3) + (t_2_9150 * 3)), (y_6086 - 5), 1, 4, M_6084.d[35].get());
            t_2_9150 = t_2_9150 + 1;
        }
        self.f_zr_617_0((x_6085 + 3), (y_6086 - 3), 2, 2, M_6084.d[32].get());
        S_6083.boy_.set((y_6086 as f64));;
        self.f_zl_621(29.0, 45.0, (x_6085 + 10), (y_6086 - 2), M_6084.d[30].get(), f64::NAN);
    }

    fn f_TOWN_964(&self, k_6152: &R<S12>, S_6153: &R<S8>, M_6154: &R<S30>) {
        let l_g_WVY_5797 = self.g_WVY_5797.sl();
        let mut w3_6155: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6156: f64 = f64::NAN;
        let mut pg_6157: f64 = f64::NAN;
        let mut i_6158: i64 = 0;
        let mut q_6159: i64 = 0;
        let mut c_6160: Arr<f64> = <Arr<f64>>::u();
        let mut u_6161: f64 = f64::NAN;
        let mut h_6162: Sym = Sym(0);
        let mut i_2_9188: i64 = 0;
        let mut u_2_9190: i64 = 0;
        w3_6155 = k_6152.w3_.get();
        dt_6156 = k_6152.dt_.get();
        pg_6157 = S_6153.wi_.get();
        self.g_EDGE__5814.set(self.g_EDGE_4117.get());;
        self.g_EDGE_4117.set(self.g_LGE_5815.clone());;
        let _ = self.f_hour_922(&S_6153, w3_6155);
        i_6158 = 0;;
        'l1: while (i_6158 < 12) {
            q_6159 = (if ((i_6158 as f64) == pg_6157) { 1 } else { 0 });;
            { let t0 = S_6153.Ld_.get(); let t1 = i_6158; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6159 as f64) - S_6153.Ld_.r().get(i_6158)), ((-dt_6156) / 12.0), (dt_6156 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6153.P_.get(); let t5 = i_6158; let t6 = self.f_smooth01_150_1(S_6153.Ld_.r().get(i_6158), 0.28, 1); t4.set(t5, t6); };
            { let t7 = S_6153.Gd_.get(); let t8 = i_6158; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6159 as f64) - S_6153.Gd_.r().get(i_6158)), ((-dt_6156) / 18.0), (dt_6156 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6153.G_.get(); let t12 = i_6158; let t13 = self.f_smooth01_150_1(S_6153.Gd_.r().get(i_6158), 0.3, 1); t11.set(t12, t13); };
            i_6158 = i_6158 + 1;
        }
        S_6153.sno_.set((S_6153.G_.r().get(3) + (0.5 * S_6153.G_.r().get(10))));;
        k_6152.sa_.set(0.001);;
        self.f_WORKS_948(&S_6153, dt_6156);
        c_6160 = S_6153.P_.get();;
        u_6161 = ((((((c_6160.get(1) + c_6160.get(2)) + c_6160.get(8)) + c_6160.get(9)) + c_6160.get(10)) + c_6160.get(4)) + c_6160.get(3));;
        { let t14 = S_6153.dsc_.get(); let t15 = ((1.0 - self.f_smooth01_150_0(((u_6161 + c_6160.get(7)) + (c_6160.get(11) * 0.6)), 0.05, 0.8)) * (1.0 - S_6153.rbh_.get())); t14.set(4, t15); };
        { let t16 = S_6153.dsc_.get(); let t17 = (80.0 + (((57 - 80) as f64) * self.f_smooth01_150_2(w3_6155[1], 0, 0.8))); t16.set(0, t17); };
        S_6153.dsc_.r().set(1, ((((10.0 * w3_6155[0]) + (42.0 * w3_6155[1])) + (74.0 * w3_6155[2])) - ((24.0 * S_6153.rbh_.get()) * w3_6155[0])));;
        { let t18 = S_6153.dsc_.get(); let t19 = ((1.0 - self.f_smooth01_150_0(c_6160.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150_0(u_6161, 0.3, 0.9))); t18.set(2, t19); };
        { let t20 = S_6153.dsc_.get(); let t21 = (10.0 + (50.0 * (1.0 - self.f_smooth01_150_1(w3_6155[2], 0.45, 1)))); t20.set(3, t21); };
        self.f_SKYB_957(&S_6153, &M_6154);
        if !false {
            self.f_SKY_960(&S_6153, &M_6154, S_6153.T_.get());
        }
        self.f_SKYLAN_963(&k_6152, &S_6153, &M_6154);
        self.f_WILLOW_952(&S_6153, &M_6154);
        self.f_STRINGS_950(&S_6153, &M_6154);
        self.f_WATER_955(&S_6153, &M_6154);
        self.f_BOAT_956(&S_6153, &M_6154);
        S_6153.loy_.set((i64f(m::round((((51.0 - (0.8 * S_6153.mo_.get())) + (((0.7 * m::sin((S_6153.T_.get() * 0.7))) * ((1.0 + S_6153.P_.r().get(4)) + (0.5 * S_6153.P_.r().get(5)))) * (1.0 - S_6153.G_.r().get(3)))) - (if (S_6153.P_.r().get(4) > 0.05) { (((l_g_WVY_5797.get(92) - 49.0) + S_6153.mo_.get()) * (-0.7)) } else { 0.0 })))) as f64));;
        S_6153.lox_.set((i64f(m::round((80.0 + ((1.2 * m::sin((S_6153.T_.get() * 0.31))) * (1.0 - S_6153.G_.r().get(3)))))) as f64));;
        i_2_9188 = 0;;
        'l2: while (i_2_9188 < 11) {
            h_6162 = self.g_LOTUS_5785.get(i_2_9188);; u_2_9190 = 0;;
            'l3: while (u_2_9190 < 23) {
                if (self.st.code_at(h_6162, (u_2_9190 as f64)) != 46.0) {
                    self.f_zs_616_3((S_6153.lox_.get() + (u_2_9190 as f64)), (S_6153.loy_.get() + (i_2_9188 as f64)), M_6154.d[16].get());
                }
                u_2_9190 = u_2_9190 + 1;
            }
            i_2_9188 = i_2_9188 + 1;
        }
    }

    fn f_anon_1068(&self, k_6919: &R<S12>, S_6920: &R<S8>, M_6921: &R<S30>) {
        self.f_TOWN_964(&k_6919, &S_6920, &M_6921);
    }

    fn f_warm_652_0(&self, cx_4490: f64, cy_4491: f64, r_4492: i64, a_4493: f64, col_4494: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4495: i64 = 0;
        let mut y1_4496: i64 = 0;
        let mut x0_4497: i64 = 0;
        let mut x1_4498: i64 = 0;
        let mut R_4499: f64 = f64::NAN;
        let mut G_4500: f64 = f64::NAN;
        let mut Q_4501: f64 = f64::NAN;
        let mut x_4502: i64 = 0;
        let mut y_4503: i64 = 0;
        let mut i_4504: i64 = 0;
        let mut d_4505: i64 = 0;
        let mut r2_4506: i64 = 0;
        let mut cx_2_8453: i64 = 0;
        let mut cy_2_8454: i64 = 0;
        let mut col_2_8455: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8458: f64 = f64::NAN;
        if (a_4493 < 0.02) {
            return;
        }
        cx_2_8453 = i64f(m::round(cx_4490));;
        cy_2_8454 = i64f(m::round(cy_4491));;
        col_2_8455 = self.f_C_1(&{ let t0 = col_4494.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4495 = 0.max((cy_2_8454 - r_4492));
        y1_4496 = 63.min((cy_2_8454 + r_4492));
        x0_4497 = 0.max((cx_2_8453 - r_4492));
        x1_4498 = 127.min((cx_2_8453 + r_4492));
        R_4499 = (col_2_8455.get(0) * a_4493);
        G_4500 = (col_2_8455.get(1) * a_4493);
        Q_4501 = (col_2_8455.get(2) * a_4493);
        r2_4506 = (r_4492 * r_4492);
        y_4503 = y0_4495;;
        'l1: while (y_4503 <= y1_4496) {
            x_4502 = x0_4497;; i_4504 = (((y_4503 * 128) + x_4502) * 3);;
            'l2: while (x_4502 <= x1_4498) {
                'c2: {
                    d_4505 = (((x_4502 - cx_2_8453) * (x_4502 - cx_2_8453)) + ((y_4503 - cy_2_8454) * (y_4503 - cy_2_8454)));;
                    if (d_4505 >= r2_4506) {
                        break 'c2;
                    }
                    d_2_8458 = (1.0 - (m::sqrt((d_4505 as f64)) / (r_4492 as f64)));;
                    l_g_fb_5.set(i_4504, m::min(255.0, ((l_g_fb_5.geti(i_4504) as f64) + (R_4499 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 1)) as f64) + (G_4500 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 2)) as f64) + (Q_4501 * d_2_8458))));;
                }
                x_4502 = x_4502 + 1; i_4504 = (i_4504 + 3);;
            }
            y_4503 = y_4503 + 1;
        }
    }

    fn f_anon_966(&self, M_6163: &R<S30>) {
        self.g_SKYM_5817.r().setif(M_6163.d[0].get(), 1);;
    }

    fn f_anon_967(&self, M_6163: &R<S30>) {
        self.g_SKYM_5817.r().setif(M_6163.d[1].get(), 1);;
    }

    fn f_anon_968(&self, M_6163: &R<S30>) {
        self.g_SKYM_5817.r().setif(M_6163.d[2].get(), 1);;
    }

    fn f_anon_969(&self, M_6163: &R<S30>) {
        self.g_SKYM_5817.r().setif(M_6163.d[3].get(), 1);;
    }

    fn f_anon_970(&self, M_6163: &R<S30>) {
        self.g_SKYM_5817.r().setif(M_6163.d[4].get(), 1);;
    }

    fn f_spot_971(&self, x0_6171: i64, y0_6172: i64, r_6173: i64, a_6174: f64) {
        let mut y_6964: i64 = 0;
        let mut x_6965: i64 = 0;
        let mut d_6966: f64 = f64::NAN;
        let mut i_6967: i64 = 0;
        y_6964 = 0;;
        'l1: while (y_6964 < 64) {
            x_6965 = 0;;
            'l2: while (x_6965 < 128) {
                d_6966 = (a_6174 * self.f_clamp_2_0((1.15 - (m::sqrt(((((x_6965 - x0_6171) * (x_6965 - x0_6171)) + ((y_6964 - y0_6172) * (y_6964 - y0_6172))) as f64)) / (r_6173 as f64))), 0, 1));;
                i_6967 = ((y_6964 * 128) + x_6965);;
                self.g_LMX_5822.r().set(i_6967, m::max(self.g_LMX_5822.r().get(i_6967), d_6966));;
                x_6965 = x_6965 + 1;
            }
            y_6964 = y_6964 + 1;
        }
    }

    fn f_TABLES_965(&self, M_6163: &R<S30>) {
        let l_g_FGA_5823 = self.g_FGA_5823.sl();
        let mut q_6164: Sym = Sym(0);
        let mut c_6167: Arr<f64> = <Arr<f64>>::u();
        let mut d_6169: f64 = f64::NAN;
        self.g_SKYM_5817.set(Ta::<u8>::new(256.0));;
        self.g_CAP_5818.set(Ta::<u8>::new(256.0));;
        self.g_GND_5821.set(Ta::<u8>::new(256.0));;
        self.g_PER_5820.set(Ta::<u8>::new(256.0));;
        self.g_WALL_5826.set(Ta::<u8>::new(256.0));;
        self.g_RFM_5825.set(Ta::<u8>::new(256.0));;
        self.g_LITC_5819.set(Ta::<f32>::new(768.0));;
        self.f_anon_966(&M_6163); self.f_anon_967(&M_6163); self.f_anon_968(&M_6163); self.f_anon_969(&M_6163); self.f_anon_970(&M_6163);
        self.g_GND_5821.r().setif(M_6163.d[5].get(), 1);;
        { let t3 = self.g_GND_5821.get(); let t4 = M_6163.d[6].get(); let t5 = { let t0 = self.g_GND_5821.get(); let t1 = M_6163.d[7].get(); let t2 = 4; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); };
        self.g_GND_5821.r().setif(M_6163.d[8].get(), 3);;
        self.g_GND_5821.r().setif(M_6163.d[9].get(), 2);;
        let t6 = M_6163.clone();
        'l1: for k_ in t6.ord.keys(&[Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225)]) {
            let on_ = match k_ { _ => !t6.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6164 = k_;
                if self.g_PAP_5750.dg(q_6164).some() {
                    d_6169 = self.g_DEP_5755.dg(q_6164);;
                    l_g_FGA_5823.setf(M_6163.dg(q_6164), (if (d_6169 < 0.4) { 0.0 } else { { let t7 = self.g_FOGA_5833.dg(q_6164); if tr(t7) { t7 } else { 1.0 } } }));;
                    self.g_WALL_5826.r().setif(M_6163.dg(q_6164), (if re_test("^(pw|pws|pc|pwn|pr|prd|prl|gold)$", &self.st.str(q_6164)) { 1 } else { 0 }));;
                    self.g_RFM_5825.r().setif(M_6163.dg(q_6164), (if re_test("^(pr|pv|hr|tr)[dl]?$", &self.st.str(q_6164)) { 1 } else { 0 }));;
                    self.g_CAP_5818.r().setif(M_6163.dg(q_6164), (if re_test("^(br|brl|brs|ral|bol|bom|chm|pst|wdt|wdl|pw)$", &self.st.str(q_6164)) { 1 } else { 0 }));;
                    c_6167 = self.f_C_1(&{ let t8 = self.g_PAP_5750.dg(q_6164)._1_.get(); if t8.some() { t8 } else { Arr::of(vec![128.0, 128.0, 128.0]) } });;
                    self.g_LITC_5819.r().setf((M_6163.dg(q_6164) * 3.0), m::min(255.0, ((c_6167.get(0) * 1.02) + 8.0)));;
                    self.g_LITC_5819.r().setf(((M_6163.dg(q_6164) * 3.0) + 1.0), (c_6167.get(1) * 0.86));;
                    self.g_LITC_5819.r().setf(((M_6163.dg(q_6164) * 3.0) + 2.0), (c_6167.get(2) * 0.68));;
                    self.g_PER_5820.r().setif(M_6163.dg(q_6164), (if re_test("^(qy|str|lan|crp|wat|lot|lz)", &self.st.str(q_6164)) { 0 } else { (if (d_6169 >= 2.6) { (if (self.g_RFM_5825.r().getif(M_6163.dg(q_6164)) != 0) { 2 } else { 1 }) } else { 0 }) }));;
                }
        }
        self.g_LMX_5822.set(Ta::<f32>::new(((128 * 64) as f64)));;
        self.f_spot_971(110, 42, 20, 0.95);
        self.f_spot_971(110, 26, 17, 0.9);
        self.f_spot_971(110, 14, 10, 0.75);
        self.f_spot_971(122, 41, 12, 1.0);
        self.f_spot_971(8, 43, 17, 1.0);
        self.f_spot_971(5, 34, 12, 0.9);
        self.f_spot_971(57, 27, 13, 1.0);
        self.f_spot_971(42, 40, 14, 0.75);
        self.f_spot_971(72, 40, 14, 0.75);
        self.f_spot_971(20, 47, 9, 0.8);
    }

    fn f_MIX3_924(&self, f_5938: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_5939: &R<S8>, w3_5940: [f64; 3]) -> Arr<f64> {
        let mut i_5941: i64 = 0;
        let mut h_5942: i64 = 0;
        let mut r_5943: [f64; 3] = <[f64; 3]>::u();
        let mut c_5944: Arr<f64> = <Arr<f64>>::u();
        let mut s_5945: f64 = f64::NAN;
        let mut w_5946: f64 = f64::NAN;
        r_5943 = [0.1, 0.1, 0.1];
        s_5945 = 1e-7;
        i_5941 = 0;;
        'l1: while (i_5941 < 12) {
            if (S_5939.W_.r().get(i_5941) > 0.02) {
                h_5942 = 0;;
                'l2: while (h_5942 < 3) {
                    'c2: {
                        w_5946 = (S_5939.W_.r().get(i_5941) * vg(&w3_5940, h_5942));;
                        if (w_5946 < 0.01) {
                            break 'c2;
                        }
                        c_5944 = (f_5938.f())(self, (i_5941 as f64), (h_5942 as f64));;
                        {  let t0 = r_5943[0]; let t1 = (t0 + (c_5944.get(0) * w_5946)); r_5943[0] = t1;  };
                        {  let t2 = r_5943[1]; let t3 = (t2 + (c_5944.get(1) * w_5946)); r_5943[1] = t3;  };
                        {  let t4 = r_5943[2]; let t5 = (t4 + (c_5944.get(2) * w_5946)); r_5943[2] = t5;  };
                        s_5945 = (s_5945 + w_5946);;
                    }
                    h_5942 = h_5942 + 1;
                }
            }
            i_5941 = i_5941 + 1;
        }
        return Arr::<f64>::of(vec![(r_5943[0] / s_5945), (r_5943[1] / s_5945), (r_5943[2] / s_5945)]);
    }

    fn f_SCOL_925(&self, k_5947: Sym, S_5948: &R<S8>, w3_5949: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_924(&{ let k_5947 = k_5947.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5950: f64 = a0_; let mut h_5951: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_5950))).atf(h_5951).dg(k_5947));
 } }); FnV::of(r_) }, &S_5948, w3_5949);
    }

    fn f_inZone_140(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7373: i64 = 0;
        let mut y_2_7374: i64 = 0;
        x_2_7373 = x_1314;;
        y_2_7374 = y_1315;;
        return (((((x_2_7373 >= 0) && (y_2_7374 >= 0)) && (x_2_7373 < 128)) && (y_2_7374 < 64)) && (l_g_ZONE_130.geti(((y_2_7374 * 128) + x_2_7373)) == 1));
    }

    fn f_blend_923_0(&self, o_5935: i64, c_5936: [f64; 3], a_5937: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5935; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5936[0] - (l_g_fb_5.geti(o_5935) as f64)) * a_5937)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5935 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5936[1] - (l_g_fb_5.geti((o_5935 + 1)) as f64)) * a_5937)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5935 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5936[2] - (l_g_fb_5.geti((o_5935 + 2)) as f64)) * a_5937)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_988(&self, S_6281: &R<S8>, a_6282: f64) {
        let mut i_6283: i64 = 0;
        let mut r_6284: RngF = <RngF>::u();
        let mut x_6285: i64 = 0;
        let mut y_6286: i64 = 0;
        let mut b_6287: f64 = f64::NAN;
        r_6284 = RngF::of(53.0);
        i_6283 = 0;;
        'l1: while (i_6283 < 70) {
            'c1: {
                x_6285 = i64f(m::floor((r_6284.clone().next() * 128.0)));;
                y_6286 = i64f(m::floor((r_6284.clone().next() * 38.0)));;
                b_6287 = r_6284.clone().next();;
                if (self.f_inZone_140(x_6285, y_6286) && (b_6287 < 0.55)) {
                    break 'c1;
                }
                if (((x_6285 - 80).abs() < 8) && ((y_6286 - 10).abs() < 8)) {
                    break 'c1;
                }
                if !(self.g_SKYM_5817.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6285, y_6286))) != 0) {
                    break 'c1;
                }
                self.f_blend_923_0((((y_6286 * 128) + x_6285) * 3), self.g_STC_5831, ((a_6282 * (0.4 + (0.5 * b_6287))) * (0.8 + (0.2 * m::sin(((S_6281.T_.get() * 0.7) + (b_6287 * 40.0)))))));
            }
            i_6283 = i_6283 + 1;
        }
    }

    fn f_mix3_931(&self, a_5965: &Arr<f64>, b_5966: &Arr<f64>, t_5967: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_5965.get(0) + ((b_5966.get(0) - a_5965.get(0)) * t_5967)), (a_5965.get(1) + ((b_5966.get(1) - a_5965.get(1)) * t_5967)), (a_5965.get(2) + ((b_5966.get(2) - a_5965.get(2)) * t_5967))]);
    }

    fn f_blend_923_1(&self, o_5935: i64, c_5936: &Arr<f64>, a_5937: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5935; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5936.get(0) - (l_g_fb_5.geti(o_5935) as f64)) * a_5937)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5935 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5936.get(1) - (l_g_fb_5.geti((o_5935 + 1)) as f64)) * a_5937)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5935 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5936.get(2) - (l_g_fb_5.geti((o_5935 + 2)) as f64)) * a_5937)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_976(&self, c_6200: &Arr<f64>, a_6201: f64, x0_6202: i64, y0_6203: i64, rx_6204: i64, ry_6205: i64) {
        let mut x_6206: i64 = 0;
        let mut y_6207: i64 = 0;
        let mut u_6208: f64 = f64::NAN;
        let mut o_6209: i64 = 0;
        y_6207 = 4;;
        'l1: while (y_6207 < 47) {
            x_6206 = 0;; o_6209 = ((y_6207 * 128) * 3);;
            'l2: while (x_6206 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6206, y_6207))) > 0.3) {
                        break 'c2;
                    }
                    u_6208 = (1.0 - m::sqrt((((((x_6206 - x0_6202) * (x_6206 - x0_6202)) as f64) / ((rx_6204 * rx_6204) as f64)) + ((((y_6207 - y0_6203) * (y_6207 - y0_6203)) as f64) / ((ry_6205 * ry_6205) as f64)))));;
                    if (u_6208 > 0.0) {
                        self.f_blend_923_1(o_6209, &c_6200, (a_6201 * m::min(1.0, (u_6208 * 1.4))));
                    }
                }
                x_6206 = x_6206 + 1; o_6209 = (o_6209 + 3);;
            }
            y_6207 = y_6207 + 1;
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

    fn f_make_595(&self, c_3777: &R<S51>) -> R<S29> {
        let mut f_3778: R<S29> = <R<S29>>::u();
        f_3778 = R::new(S29 { m_: JC::new(<R<S52>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(227)) { 1.0 } else { (if (c_3777.size_.get() == Sym(228)) { 0.66 } else { (if (c_3777.size_.get() == Sym(229)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8132: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8132 = (K_3783 - 1);;
        'l2: while (i_2_8132 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8132) * ((i_2_8132 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8132);;
            o_3795.set(i_2_8132, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8132 = i_2_8132 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(230) } };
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
        let mut j_2_8116: i64 = 0;
        let mut f_2_8117: f64 = f64::NAN;
        let mut g_2_8118: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8117 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8118 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8116 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8117)) + (l_g_NZ_3703.get((a_3745 + j_2_8116)) * f_2_8117)) * (1.0 - g_2_8118)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8117)) + (l_g_NZ_3703.get((b_3746 + j_2_8116)) * f_2_8117)) * g_2_8118));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S29>) {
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
        let mut m_3824: R<S52> = <R<S52>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8135: i64 = 0;
        let mut y_3_8136: i64 = 0;
        let mut y_4_8137: i64 = 0;
        let mut y_5_8138: i64 = 0;
        let mut y_6_8139: i64 = 0;
        let mut x_3_8141: i64 = 0;
        let mut x_4_8142: i64 = 0;
        let mut x_5_8143: i64 = 0;
        let mut d_3_8145: f64 = f64::NAN;
        let mut c_3_8147: i64 = 0;
        let mut c_4_8148: i64 = 0;
        let mut c_5_8149: i64 = 0;
        let mut b_3_8151: f64 = f64::NAN;
        let mut a_3_8153: f64 = f64::NAN;
        let mut a_4_8154: f64 = f64::NAN;
        let mut i_3_8156: i64 = 0;
        let mut i_4_8157: i64 = 0;
        let mut i_5_8158: i64 = 0;
        let mut p_3_8160: i64 = 0;
        let mut p_4_8161: f64 = f64::NAN;
        let mut j_3_8163: i64 = 0;
        let mut j_4_8164: i64 = 0;
        let mut q_3_8166: i64 = 0;
        let mut q_4_8167: f64 = f64::NAN;
        let mut g_3_8169: i64 = 0;
        let mut g_4_8170: f64 = f64::NAN;
        let mut g_5_8171: f64 = f64::NAN;
        let mut g_6_8172: f64 = f64::NAN;
        let mut g_7_8173: f64 = f64::NAN;
        let mut g_8_8174: f64 = f64::NAN;
        let mut e_3_8176: f64 = f64::NAN;
        let mut e_4_8177: R<S53> = <R<S53>>::u();
        let mut hi_3_8180: f64 = f64::NAN;
        let mut lo_3_8182: f64 = f64::NAN;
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
                g_3_8169 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8169, (a_3813 / d_3816));;
                    H_3822.set(g_3_8169, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8169, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8176 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8176 > 1.01) {
            i_3_8156 = 0;;
            'l5: while (i_3_8156 < A_3821.len()) {
                { let t0 = i_3_8156; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8156) - 0.45) * e_3_8176)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8156; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8156) - 0.4) * e_3_8176)), 0, 1); U_3823.set(t2, t3); };
                i_3_8156 = i_3_8156 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S52 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S53>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8141 = 0;;
        'l6: while (x_3_8141 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8141; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8141; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8135 = 0;;
            'l7: while (y_2_8135 < h_3806) {
                if (A_3821.get(((((y_2_8135 + 1) * s_3807) + x_3_8141) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8141) < 0) {
                        m_3824.ty_.r().seti(x_3_8141, y_2_8135);;
                    }
                    m_3824.by_.r().seti(x_3_8141, y_2_8135);;
                }
                y_2_8135 = y_2_8135 + 1;
            }
            x_3_8141 = x_3_8141 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S53>>::of(vec![]));;
        i_4_8157 = 0;;
        'l8: while (i_4_8157 < 2) {
            c_3_8147 = 0;; y_3_8136 = 1;;
            'l9: while (y_3_8136 <= h_3806) {
                if (A_3821.get(((y_3_8136 * s_3807) + (if (i_4_8157 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8147 = c_3_8147 + 1;
                }
                y_3_8136 = y_3_8136 + 1;
            }
            q_3_8166 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8157; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8147 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8147 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8177 = R::new(S53 { p_: JC::new(Ta::<i32>::new(((q_3_8166 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8166 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8166 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8166 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8177.clone());
            d_3_8145 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8157 * 40) as f64));;
            x_4_8142 = 0;;
            'l10: while (x_4_8142 < q_3_8166) {
                u_3802 = (((x_4_8142 as f64) + 0.5) / (q_3_8166 as f64));;
                j_3_8163 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8142 as f64) * 1.35)))));;
                if (i_4_8157 != 0) {
                    j_3_8163 = ((w_3805 - 1) - j_3_8163);;
                }
                g_4_8170 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8153 = self.f_cl_590_1((m::pow(g_4_8170, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8142 as f64) * 0.17) / sx_3803) + d_3_8145), 3.0) * 2.0) + self.f_nz_591(((((x_4_8142 as f64) * 0.45) / sx_3803) + d_3_8145), 9.0))))), 0.05, 1);;
                a_4_8154 = (1.0 - ((1.0 - a_3_8153) * m::min(1.0, ((x_4_8142 as f64) / 3.0))));;
                b_3_8151 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8142 as f64) * 0.09) / sx_3803) + d_3_8145), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8137 = (h_3806 - 1);;
                'l11: while (y_4_8137 >= 0) {
                    if (A_3821.get(((((y_4_8137 + 1) * s_3807) + j_3_8163) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8137 as f64);;
                        }
                        lo_3826 = (y_4_8137 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8137 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8137 = y_4_8137 - 1;
                }
                if ((x_4_8142 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8142 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8177.m_.r().set(x_4_8142, (0.85 * m::min(1.0, (((x_4_8142 + 1) as f64) / 4.0))));;
                y_5_8138 = 0;;
                'l12: while (y_5_8138 < h_3806) {
                    'c12: {
                        g_5_8171 = (b_3_8151 + ((((y_5_8138 as f64) + 0.5) - b_3_8151) / (if ((y_5_8138 as f64) < b_3_8151) { a_4_8154 } else { (0.2 + (0.8 * a_4_8154)) })));;
                        p_3_8160 = i64f(m::floor(g_5_8171));;
                        if (((p_3_8160 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8160 > (-5))) {
                            p_3_8160 = 0;;
                        }
                        c_4_8148 = ((y_5_8138 * q_3_8166) + x_4_8142);;
                        if ((p_3_8160 < 0) || (p_3_8160 >= h_3806)) {
                            e_4_8177.k_.r().seti(c_4_8148, 0);;
                            break 'c12;
                        }
                        e_4_8177.p_.r().seti(c_4_8148, ((p_3_8160 * w_3805) + j_3_8163));;
                        g_6_8172 = ((0.5 + (self.f_nz_591((((((x_4_8142 as f64) * 0.1) / sx_3803) + ((y_5_8138 as f64) * 0.05)) + d_3_8145), ((((y_5_8138 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8142 as f64) * 0.31) / sx_3803) + d_3_8145), ((((y_5_8138 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8177.k_.get(); let t15 = c_4_8148; let t16 = self.f_cl_590_0((((g_6_8172 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8160 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8177.k_.get(); let t18 = c_4_8148; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8142 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8173 = self.f_cl_590_0((((p_3_8160 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8177.v_.get(); let t22 = c_4_8148; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8173)) + (0.4 * self.f_nz_591(((((x_4_8142 as f64) * 0.13) / sx_3803) + d_3_8145), ((((y_5_8138 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8157 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8138 = y_5_8138 + 1;
                }
                x_4_8142 = x_4_8142 + 1;
            }
            i_4_8157 = i_4_8157 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8158 = 0;;
        'l13: while (i_5_8158 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8158)) {
                y_6_8139 = 0;;
                'l14: while (y_6_8139 < h_3806) {
                    'c14: {
                        x_5_8143 = 0;;
                        'l15: while ((x_5_8143 < w_3805) && (A_3821.get((((y_6_8139 + 1) * s_3807) + (if (i_5_8158 != 0) { (w_3805 - x_5_8143) } else { (x_5_8143 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8139 * w_3805) + (if (i_5_8158 != 0) { ((w_3805 - 1) - x_5_8143) } else { x_5_8143 })), 1);;
                            x_5_8143 = x_5_8143 + 1;
                        }
                        if (x_5_8143 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8164 = 0;;
                        'l16: while ((j_4_8164 < 26) && ((x_5_8143 + j_4_8164) < w_3805)) {
                            c_5_8149 = (if (i_5_8158 != 0) { (((w_3805 - 1) - x_5_8143) - j_4_8164) } else { (x_5_8143 + j_4_8164) });;
                            g_8_8174 = ((0.45 + (self.f_nz_591(((((c_5_8149 as f64) * 0.09) / sx_3803) + ((i_5_8158 * 40) as f64)), ((((y_6_8139 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8149 as f64) * 0.3) / sx_3803), ((((y_6_8139 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8139 * w_3805) + c_5_8149); let t26 = m::max(m_3824.F_.r().get(((y_6_8139 * w_3805) + c_5_8149)), (1.0 - self.f_cl_590_0((((j_4_8164 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8174, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8139 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8149 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8139 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8164 = j_4_8164 + 1;
                        }
                    }
                    y_6_8139 = y_6_8139 + 1;
                }
            }
            i_5_8158 = i_5_8158 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8161 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8167 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8161) + (((v3_3801 - 0.5) * q_4_8167) * 0.4)));;
        lo_3_8182 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8180 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8182 = { let a_ = f_3796.rest_.get(); hi_3_8180 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8182, hi_3_8180))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S29>, w_3831: f64, t_3832: f64) -> R<S29> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S52> = <R<S52>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8183: f64 = f64::NAN;
        let mut p_2_8184: i64 = 0;
        let mut p_3_8185: f64 = f64::NAN;
        let mut p_4_8186: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8187: i64 = 0;
        let mut a_3_8188: f64 = f64::NAN;
        let mut u_2_8189: f64 = f64::NAN;
        let mut u_3_8190: f64 = f64::NAN;
        let mut u_4_8191: f64 = f64::NAN;
        let mut i_3_8193: i64 = 0;
        let mut k_3_8195: f64 = f64::NAN;
        let mut k_4_8196: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8183 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8183 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8183) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8183);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8183);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8183 < 0.004)) {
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
        if ((w_2_8183 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8183 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8187 = 0;;
            'l1: while (a_2_8187 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8187 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8184 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8184 > 0) && ((p_2_8184 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8184) - m_3838.ty_.r().geti(p_2_8184)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8187 = a_2_8187 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8185 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8185) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8185) as f64)) + (((m_3838.by_.r().getif(p_3_8185) - m_3838.ty_.r().getif(p_3_8185)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8188 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8186 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8186 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8193 = 0;;
            'l2: while (i_3_8193 < p_4_8186.len()) {
                'c2: {
                    u_2_8189 = (f_3830.ub_.get() - p_4_8186.at(i_3_8193)[0]);;
                    if (u_2_8189 < 0.0) {
                        break 'c2;
                    }
                    u_3_8190 = ((if (u_2_8189 < 0.07) { (u_2_8189 / 0.07) } else { m::exp(((-(u_2_8189 - 0.07)) * 4.2)) }) * p_4_8186.at(i_3_8193)[1]);;
                    if (u_3_8190 >= a_3_8188) {
                        a_3_8188 = u_3_8190;;
                        {  let t16 = ((if (((i_3_8193 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8193) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8193 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8193 = i_3_8193 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8191 = ((f_3830.ub_.get() - p_4_8186.at(1)[0]) - 0.03);;
                k_3_8195 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8191 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8191 < k_3_8195) { 1.0 } else { m::exp(((-(u_4_8191 - k_3_8195)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8196 = (self.f_cl_590_0(((w_2_8183 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8188 < 0.02) { 1e-9 } else { (a_3_8188 * k_4_8196) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8196)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_927(&self, nm_5952: Sym, S_5953: &R<S8>, w3_5954: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_924(&{ let nm_5952 = nm_5952.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5955: f64 = a0_; let mut h_5956: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5753.dg(w_.g_WXN_4055.getf(i_5955))).dg(nm_5952)).getf(h_5956));
 } }); FnV::of(r_) }, &S_5953, w3_5954);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S29>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8213: f64 = f64::NAN;
        let mut u_4_8215: f64 = f64::NAN;
        let mut n_2_8217: i64 = 0;
        let mut n_3_8218: i64 = 0;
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
                n_2_8217 = 0;;
                'l3: while (n_2_8217 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8217), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8217) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8217) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8217) * hw_3877[2])));;
                    n_2_8217 = n_2_8217 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8213 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8213)) + (self.f_lum_601(&b_3886) * u_2_8213)));;
                    n_3_8218 = 0;;
                    'l4: while (n_3_8218 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8218) * (1.0 - u_2_8213)) + (b_3886.get(n_3_8218) * u_2_8213)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8218); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8218))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8218 = n_3_8218 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8215 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8215)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8215)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8215)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S29>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S52> = <R<S52>>::u();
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
        let mut q_2_8200: f64 = f64::NAN;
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
                    q_2_8200 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8200) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8200 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8200 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8200 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8200) * a_3862) + (H_3849.getf((q_2_8200 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8200 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8200 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8200) * a_3862) + (U_3850.getf((q_2_8200 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8200 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8200 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S29>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S29>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
        let mut m_3897: R<S52> = <R<S52>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S29>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S29>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
        let mut m_3919: R<S52> = <R<S52>>::u();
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
        let mut lean_2_8236: f64 = f64::NAN;
        let mut run_2_8237: i64 = 0;
        let mut x_3_8239: i64 = 0;
        let mut k_3_8241: i64 = 0;
        let mut k_4_8242: f64 = f64::NAN;
        let mut k_5_8243: i64 = 0;
        let mut k_6_8244: i64 = 0;
        let mut k_7_8245: i64 = 0;
        let mut y0_3_8247: f64 = f64::NAN;
        let mut g_3_8249: f64 = f64::NAN;
        let mut n_3_8251: f64 = f64::NAN;
        let mut y_3_8254: f64 = f64::NAN;
        let mut y_4_8255: i64 = 0;
        let mut v_3_8257: f64 = f64::NAN;
        let mut v_4_8258: f64 = f64::NAN;
        let mut xx_2_8259: f64 = f64::NAN;
        let mut d_2_8260: i64 = 0;
        let mut i_3_8262: i64 = 0;
        let mut bn_3_8264: i64 = 0;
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
        x_3_8239 = best_3939;;
        k_3_8241 = (x_3_8239 - X_3915);;
        y0_3_8247 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8241) as f64));;
        g_3_8249 = self.f_gnd_603_0(&f_3914, x_3_8239);;
        f_3914.bx_.set((x_3_8239 as f64));;
        f_3914.by_.set(y0_3_8247);;
        n_3_8251 = (g_3_8249 - y0_3_8247);;
        lean_2_8236 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8257 = 0.0;;
        run_2_8237 = 0;;
        xx_3941 = (x_3_8239 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8254 = (y0_3_8247 - 3.0);;
        'l3: while (y_3_8254 < g_3_8249) {
            if ({ let o_ = run_2_8237; run_2_8237 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8239 as f64))) > (3.0 + (n_3_8251 * 0.2))) { (if (xx_3941 > (x_3_8239 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8242 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8257 = (((d_3928 as f64) * (if (k_4_8242 < 0.3) { 0.2 } else { (if (k_4_8242 < 0.65) { 0.5 } else { (if (k_4_8242 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8236);;
                run_2_8237 = (if ((v_3_8257 * v_3_8257) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8257), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8243 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8254, (if (y_3_8254 < y0_3_8247) { (0.35 + (0.2 * ((y_3_8254 - y0_3_8247) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8243 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8243 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8243) {
                    self.f_put_606(bn_3932, y_3_8254, (if (y_3_8254 < y0_3_8247) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8243 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8254, v_3_8257]);
            y_3_8254 = y_3_8254 + 1.0;
        }
        bn_3_8264 = (if (n_3_8251 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8262 = 0;;
        'l5: while (i_3_8262 < bn_3_8264) {
            'c5: {
                k_6_8244 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8262 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8264 as f64))) * n_3_8251))));;
                if (k_6_8244 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8244)[0];;
                by_3934 = S_3937.at(k_6_8244)[1];;
                d_2_8260 = (if ((i_3_8262 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8260 = (-d_2_8260);;
                }
                len_3935 = m::min(((g_3_8249 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8251)))) as f64));;
                v_4_8258 = ((d_2_8260 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8259 = (bx_3933 + (d_2_8260 as f64));;
                y_4_8255 = 1;;
                'l6: while ((y_4_8255 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8259)), (by_3934 + (y_4_8255 as f64)), (0.72 - ((0.5 * (y_4_8255 as f64)) / len_3935)), &f_3914);
                    k_7_8245 = i64f(m::round(xx_2_8259));;
                    xx_2_8259 = (xx_2_8259 + (v_4_8258 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8259)) - k_7_8245)).abs() > 1) && ((y_4_8255 as f64) < len_3935)) {
                        self.f_put_606((k_7_8245 + d_2_8260), (by_3934 + (y_4_8255 as f64)), (0.66 - ((0.5 * (y_4_8255 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8255 = y_4_8255 + 1;
                }
            }
            i_3_8262 = i_3_8262 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S29>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6963: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6963 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6963; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6963) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6963 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6963 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6963 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6963 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S29>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8272: f64 = f64::NAN;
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
                    q_2_8272 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8272)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8272)), (hb_3965 + ((246.0 - hb_3965) * q_2_8272)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S29>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S52> = <R<S52>>::u();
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
        let mut E_4005: R<S53> = <R<S53>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8274: f64 = f64::NAN;
        let mut R_2_8275: f64 = f64::NAN;
        let mut x_3_8278: f64 = f64::NAN;
        let mut x_4_8279: f64 = f64::NAN;
        let mut v_3_8281: f64 = f64::NAN;
        let mut v_4_8282: f64 = f64::NAN;
        let mut v_5_8283: f64 = f64::NAN;
        let mut v_6_8284: f64 = f64::NAN;
        let mut v_7_8285: f64 = f64::NAN;
        let mut v_8_8286: f64 = f64::NAN;
        let mut y_3_8288: f64 = f64::NAN;
        let mut y_4_8289: f64 = f64::NAN;
        let mut E_2_8291: R<S53> = <R<S53>>::u();
        let mut q_2_8292: f64 = f64::NAN;
        let mut p_3_8294: f64 = f64::NAN;
        let mut j_3_8297: f64 = f64::NAN;
        let mut i_3_8301: f64 = f64::NAN;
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
            R_2_8275 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8281 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8275);;
                if (v_3_8281 > 0.0) {
                    v_3_8281 = (v_3_8281 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8281) * v_3_8281)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8288 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8288 < h_3985) && ((y_3_8288 + Y_3987) < f_3974.y1_.get())) && ((y_3_8288 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8288 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8278 = xa_4000;;
            'l4: while (x_3_8278 < xb_4001) {
                'c4: {
                    e_2_8274 = 0.0;;
                    if ((x_3_8278 < 0.0) || (x_3_8278 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8278 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8278 < 0.0) { (((y_3_8288 * L_4006) - 1.0) - x_3_8278) } else { (((y_3_8288 * M_4007) + x_3_8278) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8274 = E_4005.m_.r().getf((if (x_3_8278 < 0.0) { (-1.0 - x_3_8278) } else { (x_3_8278 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8288 * w_3984) + x_3_8278);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8278 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8278));;
                            } else {
                                if (x_3_8278 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8278 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8288 + Y_3987) * bw_3976) + x_3_8278) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8282 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8274 != 0.0) {
                        v_4_8282 = (v_4_8282 + ((E_4005.v_.r().getf(q_3997) - v_4_8282) * e_2_8274));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8278 + 50.0)) * m_3982.gy_.r().getf(y_3_8288));;
                        v_4_8282 = (v_4_8282 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8282))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8283 = ((((i64f(m::floor(((v_4_8282 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8283 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8283 = 7.99;;
                        }
                        k_3996 = (v_5_8283 - ((i32f(v_5_8283) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8283) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8282) | i32i(0));;
                        v_4_8282 = (v_4_8282 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8282 } else { (if (v_4_8282 > 0.68) { ((v_4_8282 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8284 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8284 = (v_6_8284 + ((hz_4010.get(0) - v_6_8284) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8284 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8285 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8285 = (v_7_8285 + ((hz_4010.get(1) - v_7_8285) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8285 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8286 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8286 = (v_8_8286 + ((hz_4010.get(2) - v_8_8286) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8286 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8278 = x_3_8278 + 1.0;
            }
            y_3_8288 = y_3_8288 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8289 = f_3974.y0_.get();;
            'l5: while (y_4_8289 < Y_3987) {
                x_4_8279 = f_3974.x0_.get();;
                'l6: while (x_4_8279 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8294 = (x_4_8279 - (X_3986 as f64));;
                        if ((p_3_8294 < (-L_4006)) || (p_3_8294 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8294 < 0.0) || (p_3_8294 >= w_3984)) {
                            E_2_8291 = m_3982.en_.r().get((if (p_3_8294 < 0.0) { 0 } else { 1 }));;
                            q_2_8292 = (if (p_3_8294 < 0.0) { (-1.0 - p_3_8294) } else { (p_3_8294 - w_3984) });;
                            if ((E_2_8291.k_.r().getf(q_2_8292) * m_3982.a_.r().get(E_2_8291.p_.r().getif(q_2_8292))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8294) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8297 = (((y_4_8289 * bw_3976) + x_4_8279) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8297 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8301 = (((Y_3987 * bw_3976) + x_4_8279) * 3.0);;
                        buf_3975.setif(j_3_8297, buf_3975.getif(i_3_8301));;
                        buf_3975.setif((j_3_8297 + 1.0), buf_3975.getif((i_3_8301 + 1.0)));;
                        buf_3975.setif((j_3_8297 + 2.0), buf_3975.getif((i_3_8301 + 2.0)));;
                    }
                    x_4_8279 = x_4_8279 + 1.0;
                }
                y_4_8289 = y_4_8289 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_990(&self, S_6301: &R<S8>, M_6302: &R<S30>, w3_6303: [f64; 3], T_6304: f64, dt_6305: f64) {
        let l_g_SKYMASK_5854 = self.g_SKYMASK_5854.sl();
        let mut f_6306: R<S29> = <R<S29>>::u();
        let mut x_6307: i64 = 0;
        let mut y_6308: i64 = 0;
        let mut i_6309: i64 = 0;
        let mut j_6310: i64 = 0;
        let mut c_6311: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6306 = { let t0 = S_6301.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S51 { id_: Cell::new(Sym(226)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(38.0), top_: Cell::new(0.0), base_: Cell::new(24.0), ground_: Cell::new(34.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([6.0, 60.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(227)) })); S_6301.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6306, self.f_smooth01_150_2(S_6301.Ld_.r().get(11), 0, 0.45), T_6304);
        {  let t2 = (if (S_6301.dfa_.get().is_nan()) { ((if tr(f_6306.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6301.dfa_.get() + ((if tr(f_6306.on_.get()) { (-dt_6305) } else { dt_6305 }) / 1.5)), 0, 1) }); S_6301.dfa_.set(t2); };
        if !tr(f_6306.on_.get()) {
            return;
        }
        y_6308 = 0;; j_6310 = 0;;
        'l1: while (y_6308 < 38) {
            x_6307 = 0;; i_6309 = self.f_pI_615_0(0, y_6308);;
            'l2: while (x_6307 < 128) {
                l_g_SKYMASK_5854.seti(j_6310, self.g_SKYM_5817.r().geti(self.g_B_4029.r().geti(i_6309)));;
                x_6307 = x_6307 + 1; i_6309 = i_6309 + 1; j_6310 = j_6310 + 1;
            }
            y_6308 = y_6308 + 1;
        }
        c_6311 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6312: f64 = b0_;         return self.f_PCOL_927(self.st.cat(Sym(231), self.st.num(n_6312)), &S_6301, w3_6303);
 });;
        let _ = c_6311.clone().push(self.f_mix_4(&c_6311.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6306, &self.g_fb_5, 128.0, 64.0, w3_6303, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_925(Sym(117), &S_6301, w3_6303), self.f_SCOL_925(Sym(105), &S_6301, w3_6303)]), &c_6311, &self.g_SKYMASK_5854);
    }

    fn f_L_DISC_977_0(&self, cx_6210: f64, cy_6211: f64, R_6212: f64, c_6213: &Arr<f64>, h_6214: &Arr<f64>, a_6215: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6216: i64 = 0;
        let mut y_6217: i64 = 0;
        let mut d_6218: f64 = f64::NAN;
        let mut o_6219: i64 = 0;
        let mut q_6220: f64 = f64::NAN;
        let mut cx_2_9211: i64 = 0;
        let mut cy_2_9212: i64 = 0;
        cx_2_9211 = i64f(m::round(cx_6210));;
        cy_2_9212 = i64f(m::round(cy_6211));;
        if (a_6215 < 0.02) {
            return;
        }
        y_6217 = 0.max((cy_2_9212 - 10));;
        'l1: while ((y_6217 <= (cy_2_9212 + 10)) && (y_6217 < 48)) {
            x_6216 = 0.max((cx_2_9211 - 10));;
            'l2: while (x_6216 <= 127.min((cx_2_9211 + 10))) {
                'c2: {
                    d_6218 = m::sqrt(((((x_6216 - cx_2_9211) * (x_6216 - cx_2_9211)) + ((y_6217 - cy_2_9212) * (y_6217 - cy_2_9212))) as f64));;
                    if ((d_6218 > (R_6212 + 3.0)) || !(self.g_SKYM_5817.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6216, y_6217))) != 0)) {
                        break 'c2;
                    }
                    o_6219 = (((y_6217 * 128) + x_6216) * 3);;
                    if (d_6218 <= (R_6212 + 0.3)) {
                        self.f_blend_923_1(o_6219, &c_6213, a_6215);
                    } else {
                        if (d_6218 <= (R_6212 + 1.8)) {
                            self.f_blend_923_1(o_6219, &h_6214, (a_6215 * 0.7));
                        } else {
                            q_6220 = (1.0 - ((0.1 * a_6215) * self.g_S_DAY_5827.get()));;
                            { let t0 = o_6219; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6220); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6219 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6220); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6219 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6220 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6216 = x_6216 + 1;
            }
            y_6217 = y_6217 + 1;
        }
    }

    fn f_L_DISC_977_1(&self, cx_6210: i64, cy_6211: f64, R_6212: i64, c_6213: &Arr<f64>, h_6214: &Arr<f64>, a_6215: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6216: i64 = 0;
        let mut y_6217: i64 = 0;
        let mut d_6218: f64 = f64::NAN;
        let mut o_6219: i64 = 0;
        let mut q_6220: f64 = f64::NAN;
        let mut cx_2_9211: i64 = 0;
        let mut cy_2_9212: i64 = 0;
        cx_2_9211 = cx_6210;;
        cy_2_9212 = i64f(m::round(cy_6211));;
        if (a_6215 < 0.02) {
            return;
        }
        y_6217 = 0.max((cy_2_9212 - 10));;
        'l1: while ((y_6217 <= (cy_2_9212 + 10)) && (y_6217 < 48)) {
            x_6216 = 0.max((cx_2_9211 - 10));;
            'l2: while (x_6216 <= 127.min((cx_2_9211 + 10))) {
                'c2: {
                    d_6218 = m::sqrt(((((x_6216 - cx_2_9211) * (x_6216 - cx_2_9211)) + ((y_6217 - cy_2_9212) * (y_6217 - cy_2_9212))) as f64));;
                    if ((d_6218 > ((R_6212 + 3) as f64)) || !(self.g_SKYM_5817.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6216, y_6217))) != 0)) {
                        break 'c2;
                    }
                    o_6219 = (((y_6217 * 128) + x_6216) * 3);;
                    if (d_6218 <= ((R_6212 as f64) + 0.3)) {
                        self.f_blend_923_1(o_6219, &c_6213, a_6215);
                    } else {
                        if (d_6218 <= ((R_6212 as f64) + 1.8)) {
                            self.f_blend_923_1(o_6219, &h_6214, (a_6215 * 0.7));
                        } else {
                            q_6220 = (1.0 - ((0.1 * a_6215) * self.g_S_DAY_5827.get()));;
                            { let t0 = o_6219; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6220); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6219 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6220); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6219 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6220 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6216 = x_6216 + 1;
            }
            y_6217 = y_6217 + 1;
        }
    }

    fn f_L_SNOWG_981(&self, c_6245: &Arr<f64>, c2_6246: &Arr<f64>, u_6247: f64) {
        let mut x_6248: i64 = 0;
        let mut y_6249: i64 = 0;
        let mut i_6250: i64 = 0;
        let mut g_6251: i64 = 0;
        y_6249 = 26;; i_6250 = self.f_pI_615_0(0, 26);;
        'l1: while (y_6249 < 50) {
            x_6248 = 0;;
            'l2: while (x_6248 < 128) {
                g_6251 = self.g_GND_5821.r().geti(self.g_B_4029.r().geti(i_6250));;
                if (g_6251 != 0) {
                    self.f_blend_923_1((((y_6249 * 128) + x_6248) * 3), &(if (g_6251 == 2) { c2_6246.clone() } else { c_6245.clone() }), ((if (g_6251 == 4) { 0.5 } else { 0.93 }) * u_6247));
                }
                x_6248 = x_6248 + 1; i_6250 = i_6250 + 1;
            }
            y_6249 = y_6249 + 1; i_6250 = (i_6250 + (136 - 128));;
        }
    }

    fn f_L_CAP_974(&self, c_6186: &Arr<f64>, u_6187: f64) {
        let mut x_6188: i64 = 0;
        let mut y_6189: i64 = 0;
        let mut i_6190: i64 = 0;
        let mut q_6191: i64 = 0;
        let mut d_6192: f64 = f64::NAN;
        let mut a_6193: f64 = f64::NAN;
        y_6189 = 1;; i_6190 = self.f_pI_615_0(0, 1);;
        'l1: while (y_6189 < 63) {
            x_6188 = 0;;
            'l2: while (x_6188 < 128) {
                'c2: {
                    q_6191 = self.g_B_4029.r().geti(i_6190);;
                    if (!(self.g_CAP_5818.r().geti(q_6191) != 0) || (self.g_DRY_5769.r().geti(((y_6189 * 128) + x_6188)) != 0)) {
                        break 'c2;
                    }
                    d_6192 = self.g_DD_4030.r().get(q_6191);;
                    a_6193 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6190 - 136))) < (d_6192 - 0.02)) { 0.96 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6190 - (2 * 136)))) < (d_6192 - 0.02)) { 0.7 } else { 0.0 }) });;
                    if tr(a_6193) {
                        self.f_blend_923_1((((y_6189 * 128) + x_6188) * 3), &c_6186, (a_6193 * u_6187));
                    }
                }
                x_6188 = x_6188 + 1; i_6190 = i_6190 + 1;
            }
            y_6189 = y_6189 + 1; i_6190 = (i_6190 + (136 - 128));;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7119: f64 = f64::NAN;
        n_2_7119 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7119 - (i64f(m::floor(n_2_7119)) as f64));
    }

    fn f_pI_615_1(&self, x_4142: i64, y_4143: f64) -> f64 {
        return (((y_4143 * 136.0) + (x_4142 as f64)) + 548.0);
    }

    fn f_blend_923_2(&self, o_5935: f64, c_5936: &Arr<f64>, a_5937: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5935; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5936.get(0) - (l_g_fb_5.getif(o_5935) as f64)) * a_5937)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5935 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5936.get(1) - (l_g_fb_5.getif((o_5935 + 1.0)) as f64)) * a_5937)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5935 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5936.get(2) - (l_g_fb_5.getif((o_5935 + 2.0)) as f64)) * a_5937)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_pI_615_2(&self, x_4142: f64, y_4143: f64) -> f64 {
        return (((y_4143 * 136.0) + x_4142) + 548.0);
    }

    fn f_ROOFW_1006(&self, S_6477: &R<S8>, M_6478: &R<S30>, dt_6479: f64, c_6480: &Arr<Arr<f64>>, hi_6481: &Arr<f64>) {
        let mut n_6482: i64 = 0;
        let mut r_6483: R<S31> = <R<S31>>::u();
        let mut q_6484: R<S28> = <R<S28>>::u();
        let mut j_6485: i64 = 0;
        let mut x_6486: i64 = 0;
        let mut w_6487: f64 = f64::NAN;
        let mut sn_6488: f64 = f64::NAN;
        let mut sl_6489: bool = false;
        let mut sh_6490: f64 = f64::NAN;
        let mut t_6491: f64 = f64::NAN;
        let mut a_6492: i64 = 0;
        let mut L_6493: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut y_6494: f64 = f64::NAN;
        let mut o_6495: f64 = f64::NAN;
        let mut b_6496: i64 = 0;
        let mut x_3_9339: f64 = f64::NAN;
        let mut y_3_9341: f64 = f64::NAN;
        let mut t_3_9343: f64 = f64::NAN;
        let mut a_3_9345: f64 = f64::NAN;
        let mut a_4_9346: f64 = f64::NAN;
        let mut j_3_9348: i64 = 0;
        w_6487 = (((S_6477.P_.r().get(2) * 0.6) + (S_6477.P_.r().get(8) * 0.85)) + (S_6477.P_.r().get(4) * 0.5));
        sn_6488 = m::max(S_6477.G_.r().get(3), (0.62 * S_6477.G_.r().get(10)));
        sl_6489 = (S_6477.G_.r().get(10) > S_6477.G_.r().get(3));
        n_6482 = 0;;
        'l1: while (n_6482 < self.g_ROOFS_5767.r().len()) {
            'c1: {
                r_6483 = self.g_ROOFS_5767.r().get(n_6482);;
                q_6484 = S_6477.rs_.r().get(n_6482);;
                L_6493 = r_6483.r_.get();;
                if (w_6487 > 0.03) {
                    x_6486 = 0;;
                    'l2: while (x_6486 < 6) {
                        'c2: {
                            y_6494 = ((i64f(m::floor(((S_6477.T_.get() * (6.0 + (self.f_hsh_84_1((x_6486 + (n_6482 * 3))) * 3.0))) + (self.f_hsh_84_0((((x_6486 as f64) * 3.1) + (n_6482 as f64))) * 20.0)))) as f64) % (r_6483.h_.get() + 5.0));;
                            if (y_6494 >= r_6483.h_.get()) {
                                break 'c2;
                            }
                            t_6491 = ((((x_6486 as f64) + 0.5) + (0.3 * self.f_hsh_84_1((x_6486 + n_6482)))) / 6.0);;
                            a_6492 = i64f(m::floor((L_6493.atf(y_6494)[1] + (t_6491 * (L_6493.atf(y_6494)[2] - L_6493.atf(y_6494)[1])))));;
                            if (((a_6492 >= 0) && (a_6492 < 128)) && (self.g_RFM_5825.r().geti(self.g_B_4029.r().getif(self.f_pI_615_1(a_6492, L_6493.atf(y_6494)[0]))) != 0)) {
                                self.f_blend_923_2((((L_6493.atf(y_6494)[0] * 128.0) + (a_6492 as f64)) * 3.0), &hi_6481, (w_6487 * 0.85));
                            }
                        }
                        x_6486 = x_6486 + 1;
                    }
                }
                if (sn_6488 < 0.02) {
                    q_6484.s_.set(-1.0);;
                    q_6484.c_.set(1.0);;
                    break 'c1;
                }
                if ((sn_6488 > 0.6) || (S_6477.G_.r().get(10) > 0.8)) {
                    {  let t0 = q_6484.t_.get(); let t1 = (t0 - (dt_6479 * (if sl_6489 { 1.5 } else { 1.0 }))); q_6484.t_.set(t1);  };
                }
                if ((q_6484.t_.get() < 0.0) && (q_6484.s_.get() < 0.0)) {
                    q_6484.s_.set(0.0);;
                    q_6484.t_.set(34.0);;
                }
                if (q_6484.s_.get() >= 0.0) {
                    {  let t2 = q_6484.s_.get(); let t3 = (t2 + (dt_6479 / 1.4)); q_6484.s_.set(t3);  };
                    if (((q_6484.s_.get() > 0.3) && (q_6484.s_.get() < 0.95)) && (self.f_rU_134() < (dt_6479 * 46.0))) {
                        j_6485 = 0;;
                        'l3: while (j_6485 < 2) {
                            a_3_9345 = (if (self.f_rU_134() < 0.5) { (L_6493.atf((r_6483.h_.get() - 1.0))[1] - (self.f_rU_134() * 1.5)) } else { (L_6493.atf((r_6483.h_.get() - 1.0))[2] + (self.f_rU_134() * 1.5)) });;
                            let _ = S_6477.sp2_.get().push({ let t4: f64 = a_3_9345; let t5: f64 = (r_6483.r_.r().atf((r_6483.h_.get() - 1.0))[0] + 0.001); let t6: f64 = self.f_rR_135_0((-6), 6); let t7: f64 = self.f_rR_135_0(0, 6); let t8: f64 = 1e-7; let t9: Arr<f64> = (if sl_6489 { Arr::of(vec![216.0, 220.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }); let t10: f64 = self.f_rR_135_0(45, 47); R::new(S26 { x_: Cell::new(t4), y_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), t_: Cell::new(t8), c_: JC::new(t9), g_: Cell::new(t10) }) });
                            j_6485 = j_6485 + 1;
                        }
                    }
                    if (q_6484.s_.get() >= 1.0) {
                        q_6484.s_.set(-1.0);;
                        q_6484.c_.set(0.0);;
                    }
                } else {
                    q_6484.c_.set(m::min(1.0, (q_6484.c_.get() + (dt_6479 / 11.0))));;
                }
                sh_6490 = (if (q_6484.s_.get() >= 0.0) { ((q_6484.s_.get() * q_6484.s_.get()) * (r_6483.h_.get() + 1.0)) } else { 0.0 });;
                j_3_9348 = 0;;
                'l4: while ((j_3_9348 as f64) < r_6483.h_.get()) {
                    'c4: {
                        if ((j_3_9348 as f64) < sh_6490) {
                            break 'c4;
                        }
                        y_3_9341 = L_6493.at(j_3_9348)[0];;
                        a_4_9346 = (((if (q_6484.s_.get() >= 0.0) { 1.0 } else { q_6484.c_.get() }) * sn_6488) * 0.95);;
                        x_3_9339 = m::max(0.0, (L_6493.at(j_3_9348)[1] - 1.0));;
                        'l5: while (x_3_9339 <= m::min(127.0, (L_6493.at(j_3_9348)[2] + 1.0))) {
                            'c5: {
                                b_6496 = self.g_B_4029.r().getif(self.f_pI_615_2(x_3_9339, y_3_9341));;
                                if !(self.g_RFM_5825.r().geti(b_6496) != 0) {
                                    break 'c5;
                                }
                                t_3_9343 = ((x_3_9339 - L_6493.at(j_3_9348)[1]) / m::max(1.0, (L_6493.at(j_3_9348)[2] - L_6493.at(j_3_9348)[1])));;
                                if (((((j_3_9348 as f64) == (r_6483.h_.get() - 1.0)) && !sl_6489) && (self.f_hsh_84_0(((x_3_9339 * 0.7) + (n_6482 as f64))) > 0.5)) || (sl_6489 && (self.f_hsh_84_0((((i64f(m::floor(((x_3_9339 + ((j_3_9348 * 2) as f64)) / 3.0))) as f64) * 1.9) + ((n_6482 * 3) as f64))) < 0.4))) {
                                    break 'c5;
                                }
                                o_6495 = (((y_3_9341 * 128.0) + x_3_9339) * 3.0);;
                                self.f_blend_923_2(o_6495, &(if (t_3_9343 > 0.6) { c_6480.get(1) } else { c_6480.get(0) }), a_4_9346);
                            }
                            x_3_9339 = x_3_9339 + 1.0;
                        }
                    }
                    j_3_9348 = j_3_9348 + 1;
                }
            }
            n_6482 = n_6482 + 1;
        }
    }

    fn f_L_SHADE_983(&self, S_6255: &R<S8>, a_6256: f64) {
        let l_g_SHT_5805 = self.g_SHT_5805.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6257: i64 = 0;
        let mut y_6258: i64 = 0;
        let mut o_6259: i64 = 0;
        let mut q_6260: f64 = f64::NAN;
        let mut x_2_9224: i64 = 0;
        x_6257 = 0;;
        'l1: while (x_6257 < 760) {
            { let t0 = x_6257; let t1 = (1.0 - (a_6256 * (1.0 - self.f_smooth01_150_0(m::sin(((((((x_6257 as f64) / 5.0) - 14.0) - (S_6255.T_.get() * 8.0)) * 6.283185307179586) / 112.0)), (-0.3), 0.3)))); l_g_SHT_5805.set(t0, t1); };
            x_6257 = x_6257 + 1;
        }
        y_6258 = 6;;
        'l2: while (y_6258 < 64) {
            x_2_9224 = 0;; o_6259 = ((y_6258 * 128) * 3);;
            'l3: while (x_2_9224 < 128) {
                'c3: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9224, y_6258))) < 0.95) {
                        break 'c3;
                    }
                    q_6260 = l_g_SHT_5805.get(i64f(m::floor(((((5 * x_2_9224) + 70) as f64) - (2.5 * ((y_6258 - 40) as f64))))));;
                    { let t2 = o_6259; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6260); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6259 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6260); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6259 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * ((q_6260 * 0.7) + 0.3)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9224 = x_2_9224 + 1; o_6259 = (o_6259 + 3);;
            }
            y_6258 = y_6258 + 1;
        }
    }

    fn f_L_SWEEP_984(&self, S_6261: &R<S8>, c_6262: &Arr<f64>, a_6263: f64) {
        let mut x_6264: i64 = 0;
        let mut y_6265: i64 = 0;
        let mut o_6266: i64 = 0;
        let mut u_6267: f64 = f64::NAN;
        let mut cx_6268: f64 = f64::NAN;
        let mut u_2_9229: f64 = f64::NAN;
        cx_6268 = ((((S_6261.T_.get() * 7.0) + 62.0) % 190.0) - 32.0);
        y_6265 = 6;;
        'l1: while (y_6265 < 64) {
            x_6264 = 0.max(i64f(m::ceil((cx_6268 - 25.0))));; o_6266 = (((y_6265 * 128) + x_6264) * 3);;
            'l2: while ((x_6264 as f64) < m::min(128.0, (cx_6268 + 25.0))) {
                'c2: {
                    u_6267 = ((((x_6264 as f64) - cx_6268) + (((y_6265 - 36) as f64) * 0.35)) / 24.0);;
                    u_2_9229 = (1.0 - (u_6267 * u_6267));;
                    if ((u_2_9229 <= 0.0) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6264, y_6265))) < 0.95)) {
                        break 'c2;
                    }
                    self.f_blend_923_1(o_6266, &c_6262, (a_6263 * u_2_9229));
                }
                x_6264 = x_6264 + 1; o_6266 = (o_6266 + 3);;
            }
            y_6265 = y_6265 + 1;
        }
    }

    fn f_L_RIM_975(&self, c_6194: &Arr<f64>, u_6195: f64) {
        let mut x_6196: i64 = 0;
        let mut y_6197: i64 = 0;
        let mut i_6198: i64 = 0;
        let mut d_6199: f64 = f64::NAN;
        y_6197 = 1;;
        'l1: while (y_6197 < 60) {
            x_6196 = 1;; i_6198 = self.f_pI_615_0(1, y_6197);;
            'l2: while (x_6196 < 127) {
                'c2: {
                    d_6199 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6198));;
                    if ((d_6199 < 2.3) || ((d_6199 > 5.09) && (d_6199 < 5.2))) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6198 - 1))) < (d_6199 - 0.25)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6198 - 136))) < (d_6199 - 0.4))) {
                        self.f_blend_923_1((((y_6197 * 128) + x_6196) * 3), &c_6194, (u_6195 * (if ((d_6199 > 4.26) && (d_6199 < 4.9)) { 0.45 } else { 0.8 })));
                    }
                }
                x_6196 = x_6196 + 1; i_6198 = i_6198 + 1;
            }
            y_6197 = y_6197 + 1;
        }
    }

    fn f_FLASH_992(&self, S_6313: &R<S8>, M_6314: &R<S30>, dt_6315: f64, Q_6316: &Arr<f64>, w1_6317: f64) {
        let mut a_6318: f64 = f64::NAN;
        let mut q_6319: f64 = f64::NAN;
        let mut c_6320: Arr<f64> = <Arr<f64>>::u();
        a_6318 = (Q_6316.get(11) + (0.35 * Q_6316.get(4)));
        q_6319 = 0.0;
        S_6313.fsh_.set(0.0);;
        if (a_6318 > 0.05) {
            if (S_6313.lf_.get() > 0.0) {
                {  let t0 = S_6313.lf_.get(); let t1 = (t0 + dt_6315); S_6313.lf_.set(t1);  };
                q_6319 = (m::max(((self.f_smooth01_150_2(S_6313.lf_.get(), 0, 0.3) * (1.0 - self.f_smooth01_150_0(S_6313.lf_.get(), 0.4, 0.8))) * 0.6), (self.f_smooth01_150_0(S_6313.lf_.get(), 0.7, 1.1) * (1.0 - self.f_smooth01_150_0(S_6313.lf_.get(), 1.2, 2.4)))) * a_6318);;
                if (S_6313.lf_.get() > 2.4) {
                    S_6313.lf_.set(0.0);;
                    S_6313.lfi_.set(((S_6313.lfi_.get() + 1.0) % 7.0));;
                    S_6313.lft_.set((self.g_FLA_5853.atf(S_6313.lfi_.get())[2] + 2.7));;
                }
            } else {
                {  let t2 = S_6313.lft_.get(); let t3 = (t2 - dt_6315); S_6313.lft_.set(t3);  };
                if (S_6313.lft_.get() < 0.0) {
                    S_6313.lf_.set(0.001);;
                }
            }
            if tr(S_6313.sfr_.r().on_.get()) {
                q_6319 = (S_6313.sfr_.r().flash_.get() * 0.9);;
            }
            S_6313.fsh_.set(q_6319);;
            if (q_6319 > 0.02) {
                c_6320 = self.f_C_1(&(if (w1_6317 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
                self.f_L_LOW_976(&c_6320, (q_6319 * 0.36), 26, 32, 46, 26);
                self.f_L_RIM_975(&c_6320, (q_6319 * 0.75));
            }
        } else {
            S_6313.lf_.set(0.0);;
            S_6313.lfi_.set(0.0);;
            S_6313.lft_.set(2.2);;
        }
    }

    fn f_ap_921_0(&self, v_5929: f64, t_5930: i64, d_5931: f64) -> f64 {
        return (if (v_5929 < (t_5930 as f64)) { m::min((t_5930 as f64), (v_5929 + d_5931)) } else { m::max((t_5930 as f64), (v_5929 - d_5931)) });
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_pd2_648_0(&self, x_4449: i64, y_4450: i64, d_4451: f64, col_4452: [f64; 3], a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452;
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = x_4449;;
        y_2_8439 = y_4450;;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= d_4451)) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452[0] - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452[1] - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452[2] - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_985(&self, v_6269: f64) {
        let mut x_6270: i64 = 0;
        let mut y_6271: i64 = 0;
        let mut u_6272: f64 = f64::NAN;
        y_6271 = 3;;
        'l1: while (y_6271 < 47) {
            x_6270 = 0;;
            'l2: while (x_6270 < 82) {
                u_6272 = (m::sqrt(((((x_6270 - 26) * (x_6270 - 26)) + ((y_6271 - 62) * (y_6271 - 62))) as f64)) - 43.0);;
                if ((u_6272 >= 0.0) && (u_6272 < 7.5)) {
                    self.f_pd2_648_0(x_6270, y_6271, 1.35, self.g_RBC_5849.get(i64f(m::floor((u_6272 / 1.25)))), (v_6269 * (if ((y_6271 < 18) && (x_6270 < 62)) { 0.42 } else { 0.6 })));
                }
                x_6270 = x_6270 + 1;
            }
            y_6271 = y_6271 + 1;
        }
    }

    fn f_RAINBOW_987(&self, S_6274: &R<S8>, w3_6275: [f64; 3], dt_6276: f64) {
        let mut P_6277: Arr<f64> = <Arr<f64>>::u();
        let mut q_6278: bool = false;
        let mut wi_6279: f64 = f64::NAN;
        let mut ok_6280: bool = false;
        P_6277 = S_6274.P_.get();
        wi_6279 = S_6274.wi_.get();
        ok_6280 = ((wi_6279 == 0.0) || (wi_6279 == 6.0));
        if tr(self.g_WET_5748.dg(self.g_WXN_4055.getf(wi_6279))) {
            if (P_6277.getf(wi_6279) > 0.5) {
                S_6274.wet_.set(true);;
            }
        } else {
            if (S_6274.wet_.get() && ((((P_6277.get(2) + P_6277.get(8)) + P_6277.get(9)) + P_6277.get(10)) < 0.15)) {
                S_6274.wet_.set(false);;
                if (((w3_6275[0] > 0.8) && ok_6280) && (S_6274.rbt_.get() < 0.0)) {
                    S_6274.rbt_.set(0.0);;
                }
            }
        }
        {  let t0 = self.f_ap_921_0(S_6274.rbh_.get(), (if (((S_6274.rbt_.get() >= 0.0) && (S_6274.rbt_.get() < 82.0)) || S_6274.wet_.get()) { 1 } else { 0 }), (dt_6276 / 7.0)); S_6274.rbh_.set(t0); };
        if (S_6274.rbt_.get() >= 0.0) {
            {  let t1 = S_6274.rbt_.get(); let t2 = (t1 + dt_6276); S_6274.rbt_.set(t2);  };
            q_6278 = (!ok_6280 || (w3_6275[0] < 0.7));;
            if q_6278 {
                S_6274.rbv_.set(m::max(0.0, (S_6274.rbv_.get() - (dt_6276 * 0.2))));;
            } else {
                {  let t3 = m::min((S_6274.rbv_.get() + (dt_6276 * 0.18)), (self.f_smooth01_150_3(S_6274.rbt_.get(), 0, 6) * (1.0 - self.f_smooth01_150_3(S_6274.rbt_.get(), 76, 86)))); S_6274.rbv_.set(t3); };
            }
            if ((S_6274.rbt_.get() > 87.0) || (q_6278 && (S_6274.rbv_.get() <= 0.0))) {
                S_6274.rbt_.set(-1.0);;
                S_6274.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_985(S_6274.rbv_.get());
            }
        }
    }

    fn f_ap_921_1(&self, v_5929: f64, t_5930: f64, d_5931: f64) -> f64 {
        return (if (v_5929 < t_5930) { m::min(t_5930, (v_5929 + d_5931)) } else { m::max(t_5930, (v_5929 - d_5931)) });
    }

    fn f_LAMPSET_994(&self, S_6327: &R<S8>, dt_6328: f64) {
        let mut i_6329: i64 = 0;
        let mut t_6330: f64 = f64::NAN;
        let mut x_6331: f64 = f64::NAN;
        let mut r_6332: bool = false;
        let mut i_2_9247: i64 = 0;
        let mut x_3_9249: f64 = f64::NAN;
        let mut t_3_9251: f64 = f64::NAN;
        let mut t_4_9252: f64 = f64::NAN;
        let mut t_5_9253: f64 = f64::NAN;
        S_6327.stt_.set((if (S_6327.wi_.get() == 4.0) { (S_6327.stt_.get() + dt_6328) } else { 0.0 }));;
        i_6329 = 0;;
        'l1: while (i_6329 < 8) {
            x_6331 = (if (self.g_LN_5778.at(i_6329)._0_.get() < 0.0) { self.g_LN_5778.at(i_6329)._1_.get() } else { (if tr(self.g_LN_5778.at(i_6329)._0_.get()) { 72.0 } else { (13.0 + (34.0 * self.g_LN_5778.at(i_6329)._1_.get())) }) });;
            t_6330 = self.f_LITW_993_0(&S_6327, x_6331, i_6329);;
            if (((t_6330 > S_6327.lt_.r().get(i_6329)) && (S_6327.swp_.get() < x_6331)) || ((t_6330 < S_6327.lt_.r().get(i_6329)) && (S_6327.swo_.get() < x_6331))) {
                t_6330 = S_6327.lt_.r().get(i_6329);;
            }
            { let t0 = S_6327.lt_.get(); let t1 = i_6329; let t2 = self.f_ap_921_1(S_6327.lt_.r().get(i_6329), t_6330, (dt_6328 / 1.3)); t0.set(t1, t2); };
            i_6329 = i_6329 + 1;
        }
        i_2_9247 = 0;;
        'l2: while (i_2_9247 < self.g_SMALL_5773.len()) {
            x_3_9249 = self.g_SMALL_5773.at(i_2_9247)[0];;
            t_3_9251 = self.f_LITW_993_2(&S_6327, x_3_9249, f64::NAN);;
            if (((S_6327.wi_.get() == 4.0) && ((i_2_9247 % 3) == 1)) && (S_6327.P_.r().get(4) > 0.6)) {
                t_3_9251 = 0.0;;
            }
            if (((t_3_9251 > S_6327.ls_.r().get(i_2_9247)) && (S_6327.swp_.get() < x_3_9249)) || ((t_3_9251 < S_6327.ls_.r().get(i_2_9247)) && (S_6327.swo_.get() < x_3_9249))) {
                t_3_9251 = S_6327.ls_.r().get(i_2_9247);;
            }
            { let t3 = S_6327.ls_.get(); let t4 = i_2_9247; let t5 = self.f_ap_921_1(S_6327.ls_.r().get(i_2_9247), t_3_9251, (dt_6328 / 1.1)); t3.set(t4, t5); };
            i_2_9247 = i_2_9247 + 1;
        }
        t_4_9252 = self.f_LITW_993_1(&S_6327, 84, 20);;
        if (((t_4_9252 > S_6327.lt_.r().get(8)) && (S_6327.swp_.get() < 84.0)) || ((t_4_9252 < S_6327.lt_.r().get(8)) && (S_6327.swo_.get() < 84.0))) {
            t_4_9252 = S_6327.lt_.r().get(8);;
        }
        { let t6 = S_6327.lt_.get(); let t7 = 8; let t8 = self.f_ap_921_1(S_6327.lt_.r().get(8), t_4_9252, (dt_6328 / 2.2)); t6.set(t7, t8); };
        t_5_9253 = self.f_LITW_993_1(&S_6327, 96, 21);;
        if (((t_5_9253 > S_6327.lt_.r().get((8 + 1))) && (S_6327.swp_.get() < 96.0)) || ((t_5_9253 < S_6327.lt_.r().get((8 + 1))) && (S_6327.swo_.get() < 96.0))) {
            t_5_9253 = S_6327.lt_.r().get((8 + 1));;
        }
        { let t9 = S_6327.lt_.get(); let t10 = (8 + 1); let t11 = self.f_ap_921_1(S_6327.lt_.r().get((8 + 1)), t_5_9253, (dt_6328 / 2.5)); t9.set(t10, t11); };
        r_6332 = (vgf(&self.g_LON_5747.atf(S_6327.wi_.get()), S_6327.H_.get()) > 0.01);;
        S_6327.swp_.set((if r_6332 { m::min(140.0, (S_6327.swp_.get() + (dt_6328 * 13.0))) } else { (if (S_6327.swo_.get() > 139.0) { 0.0 } else { S_6327.swp_.get() }) }));;
        S_6327.swo_.set((if r_6332 { 0.0 } else { m::min(140.0, (S_6327.swo_.get() + (dt_6328 * 14.0))) }));;
        if (r_6332 && (S_6327.H_.get() == 1.0)) {
            S_6327.swo_.set(140.0);;
        }
    }

    fn f_L_INR_973(&self, y_6177: i64, w_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6179: i64 = 0;
        let mut o_6180: i64 = 0;
        let mut q_6181: i64 = 0;
        let mut a_6182: f64 = f64::NAN;
        let mut i_6183: i64 = 0;
        let mut z_6184: i64 = 0;
        let mut p_6185: i64 = 0;
        x_6179 = 0;; i_6183 = (y_6177 * 128);; o_6180 = (i_6183 * 3);; q_6181 = self.f_pI_615_0(0, y_6177);;
        'l1: while (x_6179 < 128) {
            'c1: {
                z_6184 = self.g_PER_5820.r().geti(self.g_B_4029.r().geti((q_6181 + x_6179)));;
                if !(z_6184 != 0) {
                    break 'c1;
                }
                a_6182 = ((self.g_LMX_5822.r().get(i_6183) * w_6178) * (if (z_6184 == 2) { 0.72 } else { 1.0 }));;
                if (a_6182 < 0.02) {
                    break 'c1;
                }
                if (a_6182 > 0.9) {
                    a_6182 = 0.9;;
                }
                p_6185 = (self.g_B_4029.r().geti((q_6181 + x_6179)) * 3);;
                { let t0 = o_6180; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_LITC_5819.r().get(p_6185) - (l_g_fb_5.geti(o_6180) as f64)) * a_6182)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (o_6180 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_LITC_5819.r().get((p_6185 + 1)) - (l_g_fb_5.geti((o_6180 + 1)) as f64)) * a_6182)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (o_6180 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_LITC_5819.r().get((p_6185 + 2)) - (l_g_fb_5.geti((o_6180 + 2)) as f64)) * a_6182)); l_g_fb_5.set(t6, t8);  };
            }
            x_6179 = x_6179 + 1; i_6183 = i_6183 + 1; o_6180 = (o_6180 + 3);;
        }
    }

    fn f_L_IN_972(&self, w_6175: f64) {
        let mut y_6176: i64 = 0;
        if (w_6175 < 0.02) {
            return;
        }
        y_6176 = 4;
        'l1: while (y_6176 < 56) {
            self.f_L_INR_973(y_6176, w_6175);
            y_6176 = y_6176 + 1;
        }
    }

    fn f_pd2_648_1(&self, x_4449: i64, y_4450: f64, d_4451: i64, col_4452: &Arr<f64>, a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452.clone();
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = x_4449;;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452.get(0) - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452.get(1) - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452.get(2) - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_CSMOKE_1032(&self, S_6754: &R<S8>, c_6755: &Arr<f64>, a_6756: f64) {
        let mut j_6757: i64 = 0;
        let mut y_6758: f64 = f64::NAN;
        let mut x_6759: i64 = 0;
        let mut w_6760: f64 = f64::NAN;
        let mut T_6761: f64 = f64::NAN;
        let mut wn_6762: f64 = f64::NAN;
        let mut cx_6763: f64 = f64::NAN;
        let mut h_6764: i64 = 0;
        let mut n_6765: i64 = 0;
        T_6761 = S_6754.T_.get();
        wn_6762 = (((-0.3) + (S_6754.gst_.get() * 1.7)) + (0.16 * m::sin((T_6761 * 0.3))));
        n_6765 = 17;
        j_6757 = 0;;
        'l1: while (j_6757 < n_6765) {
            y_6758 = (28.0 - ((j_6757 as f64) * (1.0 - (0.45 * m::min(1.0, (S_6754.gst_.get() * S_6754.gst_.get()))))));;
            cx_6763 = ((124.4 + (wn_6762 * m::pow((j_6757 as f64), 1.12))) + ((0.25 + (0.08 * (j_6757 as f64))) * m::sin(((T_6761 * 1.1) - ((j_6757 as f64) * 0.42)))));;
            w_6760 = (0.8 + ((j_6757 as f64) * 0.17));;
            h_6764 = i64f(m::floor(((j_6757 as f64) - (T_6761 * 5.0))));;
            x_6759 = i64f(m::round(((cx_6763 - w_6760) - (self.f_hsh_84_0(((h_6764 as f64) * 1.7)) * 1.2))));;
            'l2: while ((x_6759 as f64) <= ((cx_6763 + w_6760) + (self.f_hsh_84_0(((h_6764 as f64) * 2.9)) * 1.2))) {
                self.f_pd2_648_1(x_6759, y_6758, 3, &c_6755, ((a_6756 * (1.0 - ((j_6757 as f64) / (n_6765 as f64)))) * (0.75 + (0.25 * self.f_hsh_84_0((((h_6764 as f64) * 3.1) + (x_6759 as f64)))))));
                x_6759 = x_6759 + 1;
            }
            j_6757 = j_6757 + 1;
        }
    }

    fn f_L_FOG_989(&self, c_6288: &Arr<f64>, v_6289: f64, T_6290: f64) {
        let l_g_FGS_5824 = self.g_FGS_5824.sl();
        let l_g_FGA_5823 = self.g_FGA_5823.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6291: i64 = 0;
        let mut y_6292: i64 = 0;
        let mut i_6293: i64 = 0;
        let mut o_6294: i64 = 0;
        let mut a_6295: f64 = f64::NAN;
        let mut q_6296: i64 = 0;
        let mut h_6297: f64 = f64::NAN;
        let mut up_6298: f64 = f64::NAN;
        let mut lv_6299: f64 = f64::NAN;
        let mut pr_6300: f64 = f64::NAN;
        let mut x_2_9237: i64 = 0;
        lv_6299 = (27.0 + (7.0 * m::sin(((T_6290 * 0.21) + 0.6))));
        x_6291 = 0;;
        'l1: while (x_6291 < 128) {
            { let t0 = x_6291; let t1 = (((3.4 * m::sin((((x_6291 as f64) * 0.055) + (T_6290 * 0.24)))) + (1.8 * m::sin((((x_6291 as f64) * 0.12) - (T_6290 * 0.19))))) + self.f_torn_738((((x_6291 as f64) * 0.2) + (T_6290 * 0.6)))); l_g_FGS_5824.set(t0, t1); };
            x_6291 = x_6291 + 1;
        }
        y_6292 = 0;; o_6294 = 0;;
        'l2: while (y_6292 < 64) {
            pr_6300 = (0.8 + (0.5 * m::exp(((((-(y_6292 - 46)) * (y_6292 - 46)) as f64) / 70.0))));;
            x_2_9237 = 0;; i_6293 = self.f_pI_615_0(0, y_6292);;
            'l3: while (x_2_9237 < 128) {
                'c3: {
                    q_6296 = self.g_B_4029.r().geti(i_6293);;
                    a_6295 = l_g_FGA_5823.get(q_6296);;
                    if (a_6295 == 0.0) {
                        break 'c3;
                    }
                    if (self.g_WALL_5826.r().geti(q_6296) != 0) {
                        up_6298 = ((((y_6292 as f64) - lv_6299) + l_g_FGS_5824.get(x_2_9237)) / 13.0);;
                        h_6297 = (if (up_6298 < 0.0) { 0.0 } else { (if (up_6298 > 1.0) { 1.0 } else { ((up_6298 * up_6298) * (3.0 - (2.0 * up_6298))) }) });;
                        a_6295 = (0.42 + (0.44 * h_6297));;
                    } else {
                        if (a_6295 < 0.6) {
                            a_6295 = (a_6295 * (pr_6300 + ((0.07 * l_g_FGS_5824.get((i32i((x_2_9237 + y_6292)) & i32i(127)))) * 0.6)));;
                        }
                    }
                    a_6295 = (a_6295 * v_6289);;
                    if (a_6295 <= 0.0) {
                        break 'c3;
                    }
                    if (a_6295 > 0.95) {
                        a_6295 = 0.95;;
                    }
                    { let t2 = o_6294; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6288.get(0) - (l_g_fb_5.geti(o_6294) as f64)) * a_6295)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6294 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6288.get(1) - (l_g_fb_5.geti((o_6294 + 1)) as f64)) * a_6295)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6294 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6288.get(2) - (l_g_fb_5.geti((o_6294 + 2)) as f64)) * a_6295)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9237 = x_2_9237 + 1; i_6293 = i_6293 + 1; o_6294 = (o_6294 + 3);;
            }
            y_6292 = y_6292 + 1;
        }
    }

    fn f_L_PATCH_978(&self, cx_6221: i64, cy_6222: i64, c_6223: &Arr<f64>, a_6224: f64) {
        let mut x_6225: i64 = 0;
        let mut y_6226: i64 = 0;
        let mut u_6227: f64 = f64::NAN;
        y_6226 = 0;;
        'l1: while (y_6226 < 46) {
            x_6225 = (cx_6221 - 26);;
            'l2: while (x_6225 < (cx_6221 + 26)) {
                u_6227 = (1.0 - (((((x_6225 - cx_6221) * (x_6225 - cx_6221)) as f64) + ((((y_6226 - cy_6222) * (y_6226 - cy_6222)) as f64) * 1.6)) / 640.0));;
                if ((u_6227 > 0.0) && (self.g_SKYM_5817.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6225, y_6226))) != 0)) {
                    self.f_blend_923_1((((y_6226 * 128) + x_6225) * 3), &c_6223, ((a_6224 * u_6227) * u_6227));
                }
                x_6225 = x_6225 + 1;
            }
            y_6226 = y_6226 + 1;
        }
    }

    fn f_blend_923_3(&self, o_5935: f64, c_5936: [f64; 3], a_5937: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5935; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5936[0] - (l_g_fb_5.getif(o_5935) as f64)) * a_5937)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5935 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5936[1] - (l_g_fb_5.getif((o_5935 + 1.0)) as f64)) * a_5937)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5935 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5936[2] - (l_g_fb_5.getif((o_5935 + 2.0)) as f64)) * a_5937)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_TOWN_1005(&self, S_6471: &R<S8>, M_6472: &R<S30>, a_6473: f64) {
        let mut i_6474: i64 = 0;
        let mut p_6475: [f64; 2] = <[f64; 2]>::u();
        let mut b_6476: i64 = 0;
        i_6474 = 0;
        'l1: while (i_6474 < self.g_TWN_5873.len()) {
            p_6475 = self.g_TWN_5873.get(i_6474);
            b_6476 = self.g_B_4029.r().getif(self.f_pI_615_2(p_6475[0], p_6475[1]));
            if (((b_6476 as f64) == M_6472.d[10].get()) || ((b_6476 as f64) == M_6472.d[11].get())) {
                self.f_blend_923_3((((p_6475[1] * 128.0) + p_6475[0]) * 3.0), self.g_TW1_5829, (a_6473 * self.f_smooth01_150_3(S_6471.swp_.get(), (10 * i_6474), ((10 * i_6474) + 12))));
            }
            if ((((b_6476 as f64) == M_6472.d[10].get()) || ((b_6476 as f64) == M_6472.d[11].get())) && (self.g_B_4029.r().getif(self.f_pI_615_2(p_6475[0], (p_6475[1] + 1.0))) == b_6476)) {
                self.f_blend_923_2(((((p_6475[1] + 1.0) * 128.0) + p_6475[0]) * 3.0), &self.g_W3C_5871, (0.8 * a_6473));
            }
            i_6474 = i_6474 + 1;
        }
    }

    fn f_RECT_979(&self, M_6228: &R<S30>, m_6229: f64, x0_6230: f64, y0_6231: f64, w_6232: f64, h_6233: f64, c_6234: &Arr<f64>, a_6235: f64) {
        let mut y_6236: f64 = f64::NAN;
        let mut x_6237: f64 = f64::NAN;
        y_6236 = y0_6231;
        'l1: while (y_6236 < (y0_6231 + h_6233)) {
            x_6237 = x0_6230;
            'l2: while (x_6237 < (x0_6230 + w_6232)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_2(x_6237, y_6236)) as f64) == m_6229) {
                    self.f_blend_923_2((((y_6236 * 128.0) + x_6237) * 3.0), &c_6234, a_6235);
                }
                x_6237 = x_6237 + 1.0;
            }
            y_6236 = y_6236 + 1.0;
        }
    }

    fn f_WINDOWS_1004(&self, S_6457: &R<S8>, M_6458: &R<S30>, dt_6459: f64, dk_6460: f64) {
        let mut i_6461: i64 = 0;
        let mut w_6462: R<S32> = <R<S32>>::u();
        let mut g_6463: f64 = f64::NAN;
        let mut t_6464: f64 = f64::NAN;
        let mut n_6465: i64 = 0;
        let mut m_6466: f64 = f64::NAN;
        let mut s_6467: f64 = f64::NAN;
        let mut on_6468: f64 = f64::NAN;
        s_6467 = 1e-7;
        on_6468 = vgf(&self.g_LON_5747.atf(S_6457.wi_.get()), S_6457.H_.get());
        i_6461 = 0;;
        'l1: while (i_6461 < self.g_WINS_5772.len()) {
            'c1: {
                w_6462 = self.g_WINS_5772.get(i_6461);;
                n_6465 = i64f(m::floor((S_6457.T_.get() / 9.0)));;
                t_6464 = ((if (on_6468 > 0.01) { 1 } else { 0 }) as f64);;
                if ((tr(t_6464) && (S_6457.H_.get() == 2.0)) && ((((i_6461 * 5) + n_6465) % 11) == 0)) {
                    t_6464 = 0.0;;
                }
                if ((tr(t_6464) && (S_6457.wl_.r().get(i_6461) < 0.5)) && (S_6457.swp_.get() < ((20 + (i_6461 * 7)) as f64))) {
                    t_6464 = 0.0;;
                }
                if ((on_6468 < 0.01) && (S_6457.swo_.get() < ((20 + (i_6461 * 7)) as f64))) {
                    t_6464 = S_6457.wl_.r().get(i_6461);;
                }
                g_6463 = { let t0 = S_6457.wl_.get(); let t1 = i_6461; let t2 = self.f_ap_921_1(S_6457.wl_.r().get(i_6461), t_6464, (dt_6459 / 1.4)); t0.set(t1, t2); t2 };;
                s_6467 = (s_6467 + g_6463);;
                if (g_6463 < 0.01) {
                    break 'c1;
                }
                m_6466 = M_6458.dg(w_6462._4_.get());;
                self.f_RECT_979(&M_6458, m_6466, w_6462._0_.get(), w_6462._1_.get(), w_6462._2_.get(), (w_6462._3_.get() - 1.0), &self.g_W1C_5870, g_6463);
                self.f_RECT_979(&M_6458, m_6466, w_6462._0_.get(), ((w_6462._1_.get() + w_6462._3_.get()) - 1.0), w_6462._2_.get(), 1.0, &self.g_W3C_5871, g_6463);
            }
            i_6461 = i_6461 + 1;
        }
        S_6457.wsum_.set((s_6467 / (self.g_WINS_5772.len() as f64)));;
    }

    fn f_GLINT_980(&self, S_6238: &R<S8>, M_6239: &R<S30>, a_6240: f64) {
        let mut i_6241: i64 = 0;
        let mut w_6242: R<S32> = <R<S32>>::u();
        let mut g_6243: f64 = f64::NAN;
        let mut x_6244: f64 = f64::NAN;
        x_6244 = ((((S_6238.T_.get() * 11.0) + 20.0) % 170.0) - 20.0);
        i_6241 = 0;;
        'l1: while (i_6241 < self.g_WINS_5772.len()) {
            w_6242 = self.g_WINS_5772.get(i_6241);;
            g_6243 = (1.0 - (m::abs(((w_6242._0_.get() - x_6244) + ((w_6242._1_.get() - 28.0) * 0.5))) / 7.0));;
            if (g_6243 > 0.0) {
                self.f_RECT_979(&M_6239, M_6239.dg(w_6242._4_.get()), w_6242._0_.get(), w_6242._1_.get(), w_6242._2_.get(), w_6242._3_.get(), &self.g_WHT_5830, (g_6243 * a_6240));
            }
            i_6241 = i_6241 + 1;
        }
    }

    fn f_CAPS_1034(&self, S_6780: &R<S8>, dt_6781: f64) {
        let mut i_6782: i64 = 0;
        let mut x_6783: f64 = f64::NAN;
        let mut y_6784: f64 = f64::NAN;
        let mut j_6785: i64 = 0;
        i_6782 = 0;;
        'l1: while (i_6782 <= 8) {
            'c1: {
                if (S_6780.G_.r().get(3) < 0.5) {
                    S_6780.cap_.r().set(i_6782, m::min(1.0, (S_6780.cap_.r().get(i_6782) + (dt_6781 / 8.0))));;
                    break 'c1;
                }
                S_6780.cap_.r().set(i_6782, m::min(1.0, (S_6780.cap_.r().get(i_6782) + (dt_6781 / 9.0))));;
                { let t0 = S_6780.ct_.get(); let t1 = i_6782; let t2 = t0.get(t1); let t3 = (t2 - dt_6781); t0.set(t1, t3);  };
                if (S_6780.ct_.r().get(i_6782) < 0.0) {
                    S_6780.ct_.r().seti(i_6782, 40);;
                    S_6780.cap_.r().seti(i_6782, 0);;
                    { let t4 = S_6780.bv_.get(); let t5 = i_6782; let t6 = t4.get(t5); let t7 = (t6 - 13.0); t4.set(t5, t7);  };
                    x_6783 = (if (i_6782 < 8) { S_6780.lx_.r().get(i_6782) } else { (S_6780.cx__.get() + 11.0) });;
                    y_6784 = (if (i_6782 < 8) { (S_6780.ly_.r().get(i_6782) + 2.0) } else { (S_6780.cy__.get() + 1.0) });;
                    j_6785 = 0;;
                    'l2: while (j_6785 < (if (i_6782 < 8) { 7 } else { 14 })) {
                        let _ = S_6780.sp2_.get().push({ let t8: f64 = (x_6783 + (self.f_rR_135_0((-3), 3) * (if (i_6782 < 8) { 1.0 } else { 2.4 }))); let t9: f64 = (y_6784 + 0.001); let t10: f64 = self.f_rR_135_0((-7), 7); let t11: f64 = self.f_rR_135_0((-4), 6); let t12: f64 = 1e-7; let t13: Arr<f64> = Arr::of(vec![255.0, 255.0, 255.0]); let t14: f64 = self.f_rR_135_0(50, 60); R::new(S26 { x_: Cell::new(t8), y_: Cell::new(t9), vx_: Cell::new(t10), vy_: Cell::new(t11), t_: Cell::new(t12), c_: JC::new(t13), g_: Cell::new(t14) }) });
                        j_6785 = j_6785 + 1;
                    }
                }
            }
            i_6782 = i_6782 + 1;
        }
    }

    fn f_AMBSET_996(&self, kc_6336: &Arr<f64>, ka_6337: f64) {
        let l_g_AMB_5861 = self.g_AMB_5861.sl();
        let l_g_KCC_5863 = self.g_KCC_5863.sl();
        let mut h_6338: i64 = 0;
        let mut t_6339: i64 = 0;
        let mut c_6340: [f64; 3] = <[f64; 3]>::u();
        let mut p_6341: i64 = 0;
        let mut h_2_9254: i64 = 0;
        let mut t_3_9256: i64 = 0;
        h_6338 = 0;;
        'l1: while (h_6338 < 8) {
            t_6339 = 0;;
            'l2: while (t_6339 < 3) {
                c_6340 = self.g_HUE_5776.at(h_6338).at(0).get(t_6339);;
                p_6341 = ((h_6338 * 9) + (t_6339 * 3));;
                l_g_AMB_5861.set(p_6341, (c_6340[0] + ((kc_6336.get(0) - c_6340[0]) * ka_6337)));;
                l_g_AMB_5861.set((p_6341 + 1), (c_6340[1] + ((kc_6336.get(1) - c_6340[1]) * ka_6337)));;
                l_g_AMB_5861.set((p_6341 + 2), (c_6340[2] + ((kc_6336.get(2) - c_6340[2]) * ka_6337)));;
                t_6339 = t_6339 + 1;
            }
            h_6338 = h_6338 + 1;
        }
        t_3_9256 = 0;;
        'l3: while (t_3_9256 < 2) {
            h_2_9254 = 0;;
            'l4: while (h_2_9254 < 3) {
                l_g_KCC_5863.set(((t_3_9256 * 3) + h_2_9254), (vg(&self.g_KC_5777.at(t_3_9256), h_2_9254) + (((kc_6336.get(h_2_9254) - vg(&self.g_KC_5777.at(t_3_9256), h_2_9254)) * ka_6337) * 0.8)));;
                h_2_9254 = h_2_9254 + 1;
            }
            t_3_9256 = t_3_9256 + 1;
        }
    }

    fn f_pul_1001(&self, x_6439: f64, pw_6434: f64, pf_6435: f64) -> f64 {
        return (if (pw_6434 < 0.01) { 0.0 } else { (pw_6434 * m::exp((((-(x_6439 - pf_6435)) * (x_6439 - pf_6435)) / 170.0))) });
    }

    fn f_fx3_932(&self, x_5968: f64, y_5969: f64, r_5970: f64, g_5971: f64, b_5972: f64, a_5973: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut o_5974: f64 = f64::NAN;
        if ((((x_5968 < 0.0) || (y_5969 < 0.0)) || (x_5968 > 127.0)) || (y_5969 > 63.0)) {
            return;
        }
        o_5974 = (((y_5969 * 128.0) + x_5968) * 3.0);
        { let t0 = o_5974; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_5970 - (l_g_fb_5.getif(o_5974) as f64)) * a_5973)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5974 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_5971 - (l_g_fb_5.getif((o_5974 + 1.0)) as f64)) * a_5973)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5974 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_5972 - (l_g_fb_5.getif((o_5974 + 2.0)) as f64)) * a_5973)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_SMALLL_1003(&self, M_6442: &R<S30>, x_6443: f64, y_6444: f64, l_6445: f64, i_6446: i64, kc_6447: &Arr<f64>, ka_6448: f64, cap_6449: f64, sc_6450: &Arr<f64>) {
        let mut c_6451: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut a_6452: i64 = 0;
        let mut j_6453: i64 = 0;
        let mut k_6454: i64 = 0;
        let mut q_6455: [f64; 3] = <[f64; 3]>::u();
        let mut n_6456: i64 = 0;
        let mut k_3_9324: i64 = 0;
        c_6451 = self.g_HUE_5776.at((i_6446 % 2)).get(0);
        j_6453 = 0;;
        'l1: while (j_6453 < 3) {
            k_6454 = (-1);;
            'l2: while (k_6454 < 2) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_2((x_6443 + (k_6454 as f64)), (y_6444 + (j_6453 as f64))))) > 4.3) {
                        break 'c2;
                    }
                    q_6455 = c_6451.get((if (k_6454 < 0) { 0 } else { (if (k_6454 > 0) { 2 } else { 1 }) }));;
                    a_6452 = (if ((k_6454 == 0) && (j_6453 < 2)) { 0 } else { 1 });;
                    n_6456 = (i_6446 % 2);;
                    self.f_fx3_932((x_6443 + (k_6454 as f64)), (y_6444 + (j_6453 as f64)), (((q_6455[0] + ((kc_6447.get(0) - q_6455[0]) * ka_6448)) * (1.0 - l_6445)) + (((if (a_6452 != 0) { 255 } else { 255 }) as f64) * l_6445)), (((q_6455[1] + ((kc_6447.get(1) - q_6455[1]) * ka_6448)) * (1.0 - l_6445)) + (((if (a_6452 != 0) { (if (n_6456 != 0) { 190 } else { 140 }) } else { 244 }) as f64) * l_6445)), (((q_6455[2] + ((kc_6447.get(2) - q_6455[2]) * ka_6448)) * (1.0 - l_6445)) + (((if (a_6452 != 0) { (if (n_6456 != 0) { 80 } else { 60 }) } else { 180 }) as f64) * l_6445)), 1.0);
                }
                k_6454 = k_6454 + 1;
            }
            j_6453 = j_6453 + 1;
        }
        if (cap_6449 > 0.4) {
            k_3_9324 = (-1);;
            'l3: while (k_3_9324 < 2) {
                self.f_fx3_932((x_6443 + (k_3_9324 as f64)), ((y_6444 - 1.0) + ((if (k_3_9324 != 0) { 1 } else { 0 }) as f64)), sc_6450.get(0), sc_6450.get(1), sc_6450.get(2), 1.0);
                k_3_9324 = k_3_9324 + 1;
            }
        }
    }

    fn f_SUNV_982(&self, S_6252: &R<S8>, x_6253: f64, y_6254: i64) -> f64 {
        return self.f_smooth01_150_0(m::sin(((((x_6253 - (((y_6254 - 40) as f64) * 0.5)) - (S_6252.T_.get() * 8.0)) * 6.283185307179586) / 112.0)), (-0.3), 0.3);
    }

    fn f_sunat_1002(&self, x_6440: f64, sd_6429: f64, T_6427: f64, S_6413: &R<S8>, sh_6430: f64) -> f64 {
        let mut u_6441: f64 = f64::NAN;
        u_6441 = ((sd_6429 * (0.3 + (0.12 * m::sin(((T_6427 * 0.5) + (x_6440 * 0.05)))))) + (((0.5 * sd_6429) * S_6413.bz_.get()) * m::exp((((-(x_6440 - S_6413.bx_.get())) * (x_6440 - S_6413.bx_.get())) / 200.0))));
        return (u_6441 * ((1.0 - sh_6430) + ((sh_6430 * self.f_SUNV_982(&S_6413, x_6440, 30)) * 1.25)));
    }

    fn f_PLANT_997(&self, x_6342: f64, y_6343: f64, p_6344: &R<S43>, h_6345: f64, l_6346: f64, sun_6347: f64, cap_6348: f64, m_6349: f64, sc_6350: &Arr<f64>) {
        let l_g_KCC_5863 = self.g_KCC_5863.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_AMB_5861 = self.g_AMB_5861.sl();
        let l_g_LTC_5862 = self.g_LTC_5862.sl();
        let mut q_6351: Arr<f64> = <Arr<f64>>::u();
        let mut j_6352: i64 = 0;
        let mut X_6353: f64 = f64::NAN;
        let mut Y_6354: f64 = f64::NAN;
        let mut t_6355: f64 = f64::NAN;
        let mut d_6356: f64 = f64::NAN;
        let mut r_6357: f64 = f64::NAN;
        let mut g_6358: f64 = f64::NAN;
        let mut b_6359: f64 = f64::NAN;
        let mut a_6360: f64 = f64::NAN;
        let mut o_6361: f64 = f64::NAN;
        let mut f_6362: f64 = f64::NAN;
        let mut u_6363: f64 = f64::NAN;
        let mut j_2_9259: i64 = 0;
        let mut X_3_9261: f64 = f64::NAN;
        let mut t_3_9264: f64 = f64::NAN;
        let mut a_3_9267: f64 = f64::NAN;
        let mut a_4_9268: f64 = f64::NAN;
        let mut a_5_9269: f64 = f64::NAN;
        let mut u_3_9271: f64 = f64::NAN;
        let mut u_4_9272: f64 = f64::NAN;
        let mut u_5_9273: f64 = f64::NAN;
        let mut u_6_9274: f64 = f64::NAN;
        let mut d_3_9276: f64 = f64::NAN;
        q_6351 = p_6344.p_.get();
        j_6352 = 0;;
        'l1: while (j_6352 < q_6351.len()) {
            'c1: {
                X_6353 = (x_6342 + q_6351.get(j_6352));;
                Y_6354 = (y_6343 + q_6351.get((j_6352 + 1)));;
                if (((((X_6353 < 0.0) || (X_6353 > 127.0)) || (Y_6354 < 0.0)) || (Y_6354 > 63.0)) || ((self.g_B_4029.r().getif(self.f_pI_615_2(X_6353, Y_6354)) as f64) != m_6349)) {
                    break 'c1;
                }
                t_6355 = q_6351.get((j_6352 + 2));;
                o_6361 = (((Y_6354 * 128.0) + X_6353) * 3.0);;
                if (t_6355 > 2.0) {
                    a_6360 = ((t_6355 - 3.0) * 3.0);;
                    u_6363 = (l_6346 * 0.6);;
                    l_g_fb_5.setf(o_6361, (l_g_KCC_5863.getf(a_6360) + ((236.0 - l_g_KCC_5863.getf(a_6360)) * u_6363)));;
                    l_g_fb_5.setf((o_6361 + 1.0), (l_g_KCC_5863.getf((a_6360 + 1.0)) + ((92.0 - l_g_KCC_5863.getf((a_6360 + 1.0))) * u_6363)));;
                    l_g_fb_5.setf((o_6361 + 2.0), (l_g_KCC_5863.getf((a_6360 + 2.0)) + ((60.0 - l_g_KCC_5863.getf((a_6360 + 2.0))) * u_6363)));;
                    break 'c1;
                }
                a_3_9267 = ((h_6345 * 9.0) + (t_6355 * 3.0));;
                d_6356 = q_6351.get((j_6352 + 3));;
                r_6357 = l_g_AMB_5861.getf(a_3_9267);;
                g_6358 = l_g_AMB_5861.getf((a_3_9267 + 1.0));;
                b_6359 = l_g_AMB_5861.getf((a_3_9267 + 2.0));;
                if (sun_6347 > 0.01) {
                    u_3_9271 = (m::min(1.0, (sun_6347 * 1.3)) * m::max(0.0, (1.0 - (d_6356 * 1.15))));;
                    a_4_9268 = (h_6345 * 9.0);;
                    r_6357 = (r_6357 + ((l_g_LTC_5862.getf(a_4_9268) - r_6357) * u_3_9271));;
                    g_6358 = (g_6358 + ((l_g_LTC_5862.getf((a_4_9268 + 1.0)) - g_6358) * u_3_9271));;
                    b_6359 = (b_6359 + ((l_g_LTC_5862.getf((a_4_9268 + 2.0)) - b_6359) * u_3_9271));;
                }
                if (l_6346 > 0.01) {
                    a_5_9269 = (h_6345 * 9.0);;
                    if (d_6356 < 0.5) {
                        f_6362 = (d_6356 * 2.0);;
                    } else {
                        f_6362 = ((d_6356 - 0.5) * 2.0);;
                        a_5_9269 = (a_5_9269 + 3.0);;
                    }
                    u_4_9272 = (l_g_LTC_5862.getf(a_5_9269) + ((l_g_LTC_5862.getf((a_5_9269 + 3.0)) - l_g_LTC_5862.getf(a_5_9269)) * f_6362));;
                    r_6357 = (r_6357 + ((u_4_9272 - r_6357) * l_6346));;
                    u_5_9273 = (l_g_LTC_5862.getf((a_5_9269 + 1.0)) + ((l_g_LTC_5862.getf((a_5_9269 + 4.0)) - l_g_LTC_5862.getf((a_5_9269 + 1.0))) * f_6362));;
                    g_6358 = (g_6358 + ((u_5_9273 - g_6358) * l_6346));;
                    u_6_9274 = (l_g_LTC_5862.getf((a_5_9269 + 2.0)) + ((l_g_LTC_5862.getf((a_5_9269 + 5.0)) - l_g_LTC_5862.getf((a_5_9269 + 2.0))) * f_6362));;
                    b_6359 = (b_6359 + ((u_6_9274 - b_6359) * l_6346));;
                }
                l_g_fb_5.setf(o_6361, r_6357);;
                l_g_fb_5.setf((o_6361 + 1.0), g_6358);;
                l_g_fb_5.setf((o_6361 + 2.0), b_6359);;
            }
            j_6352 = (j_6352 + 4);;
        }
        if (cap_6348 > 0.05) {
            j_2_9259 = 0;;
            'l2: while ((j_2_9259 as f64) < p_6344.w_.get()) {
                'c2: {
                    t_3_9264 = p_6344.top_.r().get(j_2_9259);;
                    if (t_3_9264 < 0.0) {
                        break 'c2;
                    }
                    X_3_9261 = ((x_6342 + (j_2_9259 as f64)) - ((i32f(p_6344.w_.get()) >> (1 & 31)) as f64));;
                    d_3_9276 = (m::abs(((j_2_9259 as f64) - ((p_6344.w_.get() - 1.0) / 2.0))) / p_6344.w_.get());;
                    if (cap_6348 > (0.2 + (d_3_9276 * 0.8))) {
                        self.f_fx3_932(X_3_9261, (y_6343 + t_3_9264), sc_6350.get(0), sc_6350.get(1), sc_6350.get(2), 1.0);
                    }
                    if (cap_6348 > (0.55 + (d_3_9276 * 0.9))) {
                        self.f_fx3_932(X_3_9261, ((y_6343 + t_3_9264) - 1.0), sc_6350.get(0), sc_6350.get(1), sc_6350.get(2), 1.0);
                    }
                }
                j_2_9259 = j_2_9259 + 1;
            }
        }
    }

    fn f_CARPLIT_998(&self, S_6364: &R<S8>, M_6365: &R<S30>, kc_6366: &Arr<f64>, ka_6367: f64, l_6368: f64, sun_6369: f64, cap_6370: f64, sc_6371: &Arr<f64>) {
        let l_g_CO_5783 = self.g_CO_5783.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6372: i64 = 0;
        let mut j_6373: i64 = 0;
        let mut r_6374: Sym = Sym(0);
        let mut h_6375: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_6376: [f64; 3] = <[f64; 3]>::u();
        let mut d_6377: [f64; 3] = <[f64; 3]>::u();
        let mut x_6378: f64 = f64::NAN;
        let mut y_6379: f64 = f64::NAN;
        let mut X_6380: f64 = f64::NAN;
        let mut Y_6381: f64 = f64::NAN;
        let mut o_6382: f64 = f64::NAN;
        let mut u_6383: f64 = f64::NAN;
        let mut m_6384: f64 = f64::NAN;
        let mut e_6385: f64 = f64::NAN;
        let mut top_6386: f64 = f64::NAN;
        let mut q_6387: f64 = f64::NAN;
        let mut v_6388: f64 = f64::NAN;
        let mut k_6389: i64 = 0;
        let mut n_6390: f64 = f64::NAN;
        let mut u_2_9291: f64 = f64::NAN;
        x_6378 = S_6364.cx__.get();
        y_6379 = S_6364.cy__.get();
        m_6384 = M_6365.d[13].get();
        i_6372 = 0;;
        'l1: while (i_6372 < 26) {
            top_6386 = -1.0;;
            j_6373 = 0;;
            'l2: while (j_6373 < 12) {
                'c2: {
                    r_6374 = self.st.char_at(self.g_CARP_5780.get(j_6373), (i_6372 as f64));;
                    if (r_6374 == Sym(48)) {
                        break 'c2;
                    }
                    X_6380 = (x_6378 + (i_6372 as f64));;
                    Y_6381 = ((y_6379 + (j_6373 as f64)) + (l_g_CO_5783.geti(i_6372) as f64));;
                    if ((((X_6380 < 0.0) || (X_6380 > 127.0)) || (Y_6381 < 0.0)) || (Y_6381 > 63.0)) {
                        break 'c2;
                    }
                    if (top_6386 < 0.0) {
                        top_6386 = Y_6381;;
                    }
                    if ((self.g_B_4029.r().getif(self.f_pI_615_2(X_6380, Y_6381)) as f64) != m_6384) {
                        break 'c2;
                    }
                    h_6375 = self.g_CHU_5784.dg(r_6374);;
                    c_6376 = h_6375.get(0);;
                    d_6377 = h_6375.get(1);;
                    o_6382 = (((Y_6381 * 128.0) + X_6380) * 3.0);;
                    e_6385 = ((((j_6373 - 6).abs() as f64) * 0.13) + (((i_6372 - 11).abs() as f64) * 0.028));;
                    u_6383 = m::max(0.0, (1.0 - e_6385));;
                    u_2_9291 = (m::min(1.0, (u_6383 * 1.2)) * (if (r_6374 == Sym(103)) { 0.1 } else { 1.0 }));;
                    q_6387 = ((sun_6369 * u_2_9291) * 0.7);
                    v_6388 = (l_6368 * (0.72 + (0.28 * u_2_9291)));
                    k_6389 = 0;;
                    'l3: while (k_6389 < 3) {
                        n_6390 = (vg(&c_6376, k_6389) + ((kc_6366.get(k_6389) - vg(&c_6376, k_6389)) * ka_6367));;
                        n_6390 = (n_6390 + ((vg(&d_6377, k_6389) - n_6390) * q_6387));;
                        n_6390 = (n_6390 + (((vg(&d_6377, k_6389) + ((((((if (k_6389 == 0) { 255 } else { (if (k_6389 == 1) { 248 } else { 190 }) }) as f64) - vg(&d_6377, k_6389)) * u_2_9291) * u_2_9291) * (if (r_6374 == Sym(116)) { 0.1 } else { (if (r_6374 == Sym(103)) { 0.0 } else { 0.26 }) }))) - n_6390) * v_6388));;
                        l_g_fb_5.setf((o_6382 + (k_6389 as f64)), n_6390);;
                        k_6389 = k_6389 + 1;
                    }
                }
                j_6373 = j_6373 + 1;
            }
            if (((((cap_6370 > 0.1) && (top_6386 >= 0.0)) && (i_6372 > 3)) && (i_6372 < 21)) && (cap_6370 > (0.2 + (0.5 * self.f_hsh_84_0(((i64f(m::floor(((i_6372 as f64) / 2.0))) as f64) * 1.7)))))) {
                self.f_fx3_932((x_6378 + (i_6372 as f64)), top_6386, sc_6371.get(0), sc_6371.get(1), sc_6371.get(2), 1.0);
                if (((cap_6370 > 0.7) && (i_6372 > 6)) && (i_6372 < 17)) {
                    self.f_fx3_932((x_6378 + (i_6372 as f64)), (top_6386 - 1.0), sc_6371.get(0), sc_6371.get(1), sc_6371.get(2), 1.0);
                }
            }
            i_6372 = i_6372 + 1;
        }
    }

    fn f_LIGHTS_1000(&self, S_6413: &R<S8>, M_6414: &R<S30>, w3_6415: [f64; 3], dk_6416: f64, sc_6417: &Arr<f64>) {
        let mut i_6418: i64 = 0;
        let mut L_6419: R<S33> = <R<S33>>::u();
        let mut p_6420: R<S43> = <R<S43>>::u();
        let mut x_6421: f64 = f64::NAN;
        let mut y_6422: f64 = f64::NAN;
        let mut l_6423: f64 = f64::NAN;
        let mut kc_6426: Arr<f64> = <Arr<f64>>::u();
        let mut T_6427: f64 = f64::NAN;
        let mut cap_6428: f64 = f64::NAN;
        let mut sd_6429: f64 = f64::NAN;
        let mut sh_6430: f64 = f64::NAN;
        let mut ka_6431: f64 = f64::NAN;
        let mut g_6432: f64 = f64::NAN;
        let mut fg_6433: f64 = f64::NAN;
        let mut pw_6434: f64 = f64::NAN;
        let mut pf_6435: f64 = f64::NAN;
        let mut pu_6436: f64 = f64::NAN;
        let mut i_2_9309: i64 = 0;
        let mut x_3_9311: f64 = f64::NAN;
        let mut x_4_9312: f64 = f64::NAN;
        let mut y_3_9314: f64 = f64::NAN;
        let mut pu_3_9316: f64 = f64::NAN;
        let mut pu_4_9317: f64 = f64::NAN;
        let mut l_3_9319: f64 = f64::NAN;
        let mut l_4_9320: f64 = f64::NAN;
        self.f_AMBSET_996(&S_6413.kc_.get(), S_6413.ka_.get());
        kc_6426 = S_6413.kc_.get();
        T_6427 = S_6413.T_.get();
        cap_6428 = m::max(S_6413.G_.r().get(3), (0.45 * S_6413.G_.r().get(10)));
        sd_6429 = (S_6413.dsc_.r().get(4) * (w3_6415[0] + (0.35 * w3_6415[1])));
        sh_6430 = S_6413.P_.r().get(6);
        ka_6431 = S_6413.ka_.get();
        g_6432 = (0.3 + (0.7 * dk_6416));
        fg_6433 = S_6413.W_.r().get(7);
        pw_6434 = (w3_6415[1] * (S_6413.W_.r().get(0) + S_6413.W_.r().get(6)));
        pf_6435 = ((((T_6427 * 16.0) + 60.01) % 168.0) - 20.0);
        i_6418 = 0;;
        'l1: while (i_6418 < self.g_SMALL_5773.len()) {
            x_6421 = self.g_SMALL_5773.at(i_6418)[0];;
            y_6422 = self.g_SMALL_5773.at(i_6418)[1];;
            pu_6436 = self.f_pul_1001(x_6421, pw_6434, pf_6435);;
            l_6423 = (S_6413.ls_.r().get(i_6418) * ((1.0 - (0.1 * pw_6434)) + (0.1 * pu_6436)));;
            self.f_SMALLL_1003(&M_6414, x_6421, y_6422, l_6423, i_6418, &kc_6426, ka_6431, cap_6428, &sc_6417);
            if (l_6423 > 0.05) {
                self.f_warm_652_0(x_6421, (y_6422 + 1.0), (if (fg_6433 > 0.3) { 8 } else { 6 }), (((0.16 + (0.08 * pu_6436)) * l_6423) * g_6432), &Arr::of(vec![255.0, 144.0, 56.0]));
            }
            i_6418 = i_6418 + 1;
        }
        i_2_9309 = 0;;
        'l2: while (i_2_9309 < 8) {
            L_6419 = self.g_LN_5778.get(i_2_9309);;
            p_6420 = self.g_SPR_5775.dg(L_6419._3_.get());;
            l_3_9319 = (S_6413.lt_.r().get(i_2_9309) * (if (S_6413.wi_.get() == 4.0) { (0.88 + (0.12 * m::sin(((T_6427 * 3.1) + ((i_2_9309 * 2) as f64))))) } else { (0.96 + (0.04 * m::sin(((T_6427 * 1.3) + (i_2_9309 as f64))))) }));;
            x_3_9311 = S_6413.lx_.r().get(i_2_9309);;
            y_3_9314 = S_6413.ly_.r().get(i_2_9309);;
            pu_3_9316 = self.f_pul_1001(x_3_9311, pw_6434, pf_6435);;
            l_3_9319 = (l_3_9319 * ((1.0 - (0.12 * pw_6434)) + (0.12 * pu_3_9316)));;
            if (l_3_9319 > 0.05) {
                self.f_warm_652_0(x_3_9311, (y_3_9314 + p_6420.cy_.get()), (if (fg_6433 > 0.3) { 17 } else { 13 }), ((((0.17 + (0.12 * fg_6433)) + (0.09 * pu_3_9316)) * l_3_9319) * g_6432), &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 116.0, 52.0]), Arr::of(vec![255.0, 176.0, 64.0]), Arr::of(vec![255.0, 200.0, 96.0]), Arr::of(vec![255.0, 144.0, 56.0]), Arr::of(vec![176.0, 216.0, 96.0]), Arr::of(vec![255.0, 160.0, 64.0]), Arr::of(vec![192.0, 128.0, 240.0]), Arr::of(vec![255.0, 128.0, 160.0])])).getf(L_6419._4_.get()));
            }
            self.f_PLANT_997(x_3_9311, y_3_9314, &p_6420, L_6419._4_.get(), l_3_9319, self.f_sunat_1002(x_3_9311, sd_6429, T_6427, &S_6413, sh_6430), (S_6413.cap_.r().get(i_2_9309) * cap_6428), M_6414.d[12].get(), &sc_6417);
            if (pu_3_9316 > 0.03) {
                self.f_warm_652_0(x_3_9311, (y_3_9314 + p_6420.cy_.get()), 6, ((0.5 * pu_3_9316) * S_6413.lt_.r().get(i_2_9309)), &Arr::of(vec![255.0, 232.0, 160.0]));
            }
            i_2_9309 = i_2_9309 + 1;
        }
        l_4_9320 = (S_6413.lt_.r().get(8) * (0.95 + (0.05 * m::sin((T_6427 * 0.9)))));;
        x_4_9312 = (S_6413.cx__.get() + 11.0);;
        pu_4_9317 = self.f_pul_1001(x_4_9312, pw_6434, pf_6435);;
        l_4_9320 = (l_4_9320 * ((1.0 - (0.1 * pw_6434)) + (0.1 * pu_4_9317)));;
        if (l_4_9320 > 0.05) {
            self.f_warm_652_0(x_4_9312, (S_6413.cy__.get() + 6.0), 22, ((0.2 * l_4_9320) * g_6432), &Arr::of(vec![255.0, 112.0, 48.0]));
        }
        self.f_CARPLIT_998(&S_6413, &M_6414, &kc_6426, ka_6431, l_4_9320, self.f_sunat_1002(x_4_9312, sd_6429, T_6427, &S_6413, sh_6430), (S_6413.cap_.r().get(8) * cap_6428), &sc_6417);
        if (pu_4_9317 > 0.03) {
            self.f_warm_652_0(x_4_9312, (S_6413.cy__.get() + 6.0), 12, ((0.26 * pu_4_9317) * S_6413.lt_.r().get(8)), &Arr::of(vec![255.0, 216.0, 144.0]));
        }
    }

    fn f_QUAYW_1035(&self, S_6786: &R<S8>, M_6787: &R<S30>, sky_6788: &Arr<f64>, u_6789: f64, dk_6790: f64) {
        let mut x_6791: i64 = 0;
        let mut i_6792: i64 = 0;
        x_6791 = 0;;
        'l1: while (x_6791 < 128) {
            i_6792 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6791, 46));;
            if (((i_6792 as f64) == M_6787.d[5].get()) && (self.f_hsh_84_0(((i64f(m::floor(((x_6791 as f64) / 4.0))) as f64) * 1.9)) > 0.35)) {
                self.f_blend_923_1((((46 * 128) + x_6791) * 3), &sky_6788, (0.6 * u_6789));
            }
            x_6791 = x_6791 + 1;
        }
    }

    fn f_ROWBL_1008(&self, sy_6502: i64, r_6503: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RSM_5877 = self.g_RSM_5877.sl();
        let mut j_6504: i64 = 0;
        let mut x_6505: i64 = 0;
        let mut c_6506: f64 = f64::NAN;
        let mut p_6507: i64 = 0;
        let mut n_6508: i64 = 0;
        let mut x_2_9355: i64 = 0;
        p_6507 = ((sy_6502 * 128) * 3);
        n_6508 = ((2 * r_6503) + 1);
        j_6504 = 0;;
        'l1: while (j_6504 < 3) {
            c_6506 = (1e-7 + ((l_g_fb_5.geti((p_6507 + j_6504)) * (r_6503 + 1)) as f64));;
            x_6505 = 1;;
            'l2: while (x_6505 <= r_6503) {
                c_6506 = (c_6506 + (l_g_fb_5.geti(((p_6507 + (x_6505 * 3)) + j_6504)) as f64));;
                x_6505 = x_6505 + 1;
            }
            x_2_9355 = 0;;
            'l3: while (x_2_9355 < 128) {
                l_g_RSM_5877.set(((x_2_9355 * 3) + j_6504), (c_6506 / (n_6508 as f64)));;
                c_6506 = (c_6506 + ((l_g_fb_5.geti(((p_6507 + ((if (((x_2_9355 + r_6503) + 1) > 127) { 127 } else { ((x_2_9355 + r_6503) + 1) }) * 3)) + j_6504)) - l_g_fb_5.geti(((p_6507 + ((if ((x_2_9355 - r_6503) < 0) { 0 } else { (x_2_9355 - r_6503) }) * 3)) + j_6504))) as f64));;
                x_2_9355 = x_2_9355 + 1;
            }
            j_6504 = j_6504 + 1;
        }
    }

    fn f_MIRROW_1009(&self, y_6509: i64, sy_6510: i64, wat_6511: f64, a_6512: f64, am_6513: f64, T_6514: f64, dk_6515: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RSM_5877 = self.g_RSM_5877.sl();
        let mut x_6516: i64 = 0;
        let mut i_6517: i64 = 0;
        let mut o_6518: i64 = 0;
        let mut sx_6519: i64 = 0;
        let mut p_6520: i64 = 0;
        let mut w1_6521: f64 = f64::NAN;
        let mut v_6522: f64 = f64::NAN;
        let mut sx_2_9357: i64 = 0;
        i_6517 = self.f_pI_615_0(0, y_6509);
        o_6518 = ((y_6509 * 128) * 3);
        w1_6521 = ((am_6513 * m::sin((((y_6509 as f64) * 1.1) + (T_6514 * 1.5)))) + 0.0001);
        v_6522 = (0.92 - (0.1 * dk_6515));
        self.f_ROWBL_1008(sy_6510, (if (am_6513 < 0.5) { 0 } else { (if (am_6513 < 1.6) { 1 } else { 2 }) }));
        x_6516 = 0;;
        'l1: while (x_6516 < 128) {
            'c1: {
                if ((self.g_B_4029.r().geti(i_6517) as f64) != wat_6511) {
                    break 'c1;
                }
                sx_6519 = ((i32f(((((x_6516 as f64) + w1_6521) + ((am_6513 * 0.5) * m::sin(((((x_6516 as f64) * 0.09) + ((y_6509 as f64) * 0.6)) - (T_6514 * 1.1))))) + 40.5)) | i32i(0)) - 40);;
                sx_2_9357 = (if (sx_6519 < 0) { 0 } else { (if (sx_6519 > 127) { 127 } else { sx_6519 }) });;
                p_6520 = (sx_2_9357 * 3);;
                { let t0 = o_6518; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_RSM_5877.get(p_6520) * v_6522) - (l_g_fb_5.geti(o_6518) as f64)) * a_6512)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (o_6518 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_RSM_5877.get((p_6520 + 1)) * v_6522) - (l_g_fb_5.geti((o_6518 + 1)) as f64)) * a_6512)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (o_6518 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_RSM_5877.get((p_6520 + 2)) * v_6522) - (l_g_fb_5.geti((o_6518 + 2)) as f64)) * a_6512)); l_g_fb_5.set(t6, t8);  };
            }
            x_6516 = x_6516 + 1; i_6517 = i_6517 + 1; o_6518 = (o_6518 + 3);;
        }
    }

    fn f_wpx_1007_0(&self, M_6497: &R<S30>, x_6498: i64, y_6499: f64, c_6500: &Arr<f64>, a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = x_6498;;
        y_2_9353 = i64f(m::floor(y_6499));;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_1((((y_2_9353 * 128) + x_2_9352) * 3), &c_6500, a_6501);
    }

    fn f_CANAL_1010(&self, S_6523: &R<S8>, M_6524: &R<S30>, T_6525: f64, dk_6526: f64, sky_6527: &Arr<f64>, hi_6528: &Arr<f64>) {
        let mut y_6529: i64 = 0;
        let mut L_6530: i64 = 0;
        let mut P_6531: Arr<f64> = <Arr<f64>>::u();
        let mut a_6532: f64 = f64::NAN;
        let mut am_6533: f64 = f64::NAN;
        let mut i_6534: i64 = 0;
        let mut j_6535: i64 = 0;
        let mut n_6536: i64 = 0;
        let mut x_6537: i64 = 0;
        let mut am_2_9360: f64 = f64::NAN;
        let mut y_2_9361: f64 = f64::NAN;
        L_6530 = self.f_lvl_954(&S_6523);
        P_6531 = S_6523.P_.get();
        a_6532 = (((((((((0.64 + (0.16 * P_6531.get(1))) + (0.1 * P_6531.get(11))) - (0.12 * P_6531.get(2))) - (0.24 * P_6531.get(8))) - (0.2 * P_6531.get(5))) - (0.4 * P_6531.get(4))) - (0.25 * P_6531.get(7))) - (0.1 * P_6531.get(9))) - (0.12 * P_6531.get(10)));
        am_6533 = (((((((0.9 + (1.5 * P_6531.get(5))) + (2.0 * P_6531.get(4))) + (0.9 * P_6531.get(8))) + (0.5 * P_6531.get(2))) - (0.75 * P_6531.get(1))) - (0.6 * P_6531.get(11))) - (0.4 * P_6531.get(7)));
        am_2_9360 = m::max(0.15, am_6533);;
        y_6529 = 40.max((L_6530 - 3));;
        'l1: while (y_6529 < 64) {
            self.f_MIRROW_1009(y_6529, (i32i(2.max((L_6530 - 1).min(i64f(m::floor(((((L_6530 as f64) - 0.5) - (((y_6529 - L_6530) as f64) * 1.08)) + ((0.4 * am_2_9360) * m::sin((((y_6529 as f64) * 1.7) - (T_6525 * 1.2)))))))))) | i32i(0)), M_6524.d[14].get(), (a_6532 * (1.0 - (0.014 * ((y_6529 - L_6530) as f64)))), am_2_9360, T_6525, dk_6526);
            y_6529 = y_6529 + 1;
        }
        i_6534 = 0;;
        'l2: while (i_6534 < 15) {
            n_6536 = (3 + ((i_6534 % 4) * 2));;
            x_6537 = ((((i_6534 * 41) + i64f(m::floor(((T_6525 * (1.6 + (((i_6534 % 3) as f64) * 0.7))) * (1.0 + (1.6 * P_6531.get(5))))))) % 140) - 8);;
            y_2_9361 = (((L_6530 + 1) as f64) + (((i_6534 * 5) as f64) % ((63 - L_6530) as f64)));;
            j_6535 = 0;;
            'l3: while (j_6535 < n_6536) {
                self.f_wpx_1007_0(&M_6524, (x_6537 + j_6535), y_2_9361, &sky_6527, ((0.3 - (0.12 * P_6531.get(1))) * (if ((y_2_9361 > 53.0) && (x_6537 < 50)) { 0.7 } else { 1.0 })));
                j_6535 = j_6535 + 1;
            }
            i_6534 = i_6534 + 1;
        }
    }

    fn f_wpx_1007_1(&self, M_6497: &R<S30>, x_6498: f64, y_6499: i64, c_6500: [f64; 3], a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = i64f(m::floor(x_6498));;
        y_2_9353 = y_6499;;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_0((((y_2_9353 * 128) + x_2_9352) * 3), c_6500, a_6501);
    }

    fn f_STREAK_1011(&self, M_6538: &R<S30>, x_6539: f64, c_6540: [f64; 3], a_6541: f64, w_6542: f64, y0_6543: i64, y1_6544: i64, T_6545: f64) {
        let mut y_6546: i64 = 0;
        let mut i_6547: f64 = f64::NAN;
        let mut xo_6548: f64 = f64::NAN;
        let mut q_6549: f64 = f64::NAN;
        if (a_6541 < 0.03) {
            return;
        }
        y_6546 = y0_6543;;
        'l1: while (y_6546 < y1_6544) {
            xo_6548 = (1.3 * m::sin(((((y_6546 as f64) * 1.3) + (T_6545 * 1.4)) + x_6539)));;
            q_6549 = (w_6542 * (0.55 + (0.45 * m::sin(((((y_6546 as f64) * 2.3) - (T_6545 * 1.1)) + (x_6539 * 0.7))))));;
            i_6547 = (-q_6549);;
            'l2: while (i_6547 <= q_6549) {
                self.f_wpx_1007_1(&M_6538, ((x_6539 + xo_6548) + i_6547), y_6546, c_6540, (a_6541 * (1.0 - (((y_6546 - y0_6543) as f64) / (((y1_6544 - y0_6543) + 3) as f64)))));
                i_6547 = i_6547 + 1.0;
            }
            y_6546 = y_6546 + 1;
        }
    }

    fn f_wpx_1007_2(&self, M_6497: &R<S30>, x_6498: f64, y_6499: i64, c_6500: &Arr<f64>, a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = i64f(m::floor(x_6498));;
        y_2_9353 = y_6499;;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_1((((y_2_9353 * 128) + x_2_9352) * 3), &c_6500, a_6501);
    }

    fn f_fpx_1013(&self, M_6567: &R<S30>, x_6568: f64, y_6569: i64, c_6570: &Arr<f64>, a_6571: f64) {
        let mut x_2_9377: i64 = 0;
        x_2_9377 = i64f(m::floor(x_6568));;
        if (((y_6569 > 0) && (y_6569 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9377, y_6569)) as f64) == M_6567.d[15].get())) {
            self.f_blend_923_1((((y_6569 * 128) + x_2_9377) * 3), &c_6570, a_6571);
        }
    }

    fn f_wpx_1007_3(&self, M_6497: &R<S30>, x_6498: i64, y_6499: i64, c_6500: &Arr<f64>, a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = x_6498;;
        y_2_9353 = y_6499;;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_1((((y_2_9353 * 128) + x_2_9352) * 3), &c_6500, a_6501);
    }

    fn f_wpx_1007_4(&self, M_6497: &R<S30>, x_6498: i64, y_6499: i64, c_6500: [f64; 3], a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = x_6498;;
        y_2_9353 = y_6499;;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_0((((y_2_9353 * 128) + x_2_9352) * 3), c_6500, a_6501);
    }

    fn f_CRESTS_1014(&self, S_6572: &R<S8>, M_6573: &R<S30>, T_6574: f64, u_6575: f64) {
        let l_g_WVY_5797 = self.g_WVY_5797.sl();
        let mut r_6576: i64 = 0;
        let mut x_6577: i64 = 0;
        let mut y_6578: i64 = 0;
        let mut a_6579: f64 = f64::NAN;
        let mut y0_6580: f64 = f64::NAN;
        let mut x_2_9378: i64 = 0;
        let mut a_3_9380: f64 = f64::NAN;
        let mut y_3_9382: i64 = 0;
        x_6577 = 0;;
        'l1: while (x_6577 < 128) {
            a_6579 = self.f_SAW_953(((((x_6577 as f64) - (T_6574 * 8.0)) / 23.0) + (0.18 * m::sin(((x_6577 as f64) * 0.05)))));;
            if (a_6579 > 0.6) {
                y_6578 = i64f(m::round(l_g_WVY_5797.get(x_6577)));;
                self.f_wpx_1007_3(&M_6573, x_6577, y_6578, &self.g_WHT_5830, ((u_6575 * (a_6579 - 0.45)) * 1.7));
                if (a_6579 > 0.85) {
                    self.f_wpx_1007_3(&M_6573, x_6577, (y_6578 + 1), &self.g_WHT_5830, (u_6575 * 0.6));
                }
            }
            if (a_6579 < 0.16) {
                self.f_wpx_1007_4(&M_6573, x_6577, (i64f(m::round(l_g_WVY_5797.get(x_6577))) + 1), self.g_NSL_5832, (u_6575 * 0.3));
            }
            x_6577 = x_6577 + 1;
        }
        r_6576 = 0;;
        'l2: while (r_6576 < 3) {
            y0_6580 = vg(&([54.0, 58.0, 62.0]), r_6576);;
            x_2_9378 = 0;;
            'l3: while (x_2_9378 < 128) {
                a_3_9380 = self.f_SAW_953((((((x_2_9378 as f64) - (T_6574 * ((9 + (r_6576 * 2)) as f64))) / ((26 + (r_6576 * 5)) as f64)) + ((r_6576 as f64) * 0.37)) + (0.2 * m::sin((((x_2_9378 as f64) * 0.06) + (r_6576 as f64))))));;
                y_3_9382 = i64f(m::round((y0_6580 - ((2.2 * u_6575) * a_3_9380))));;
                if ((x_2_9378 < 52) && (y_3_9382 > 53)) {
                    a_3_9380 = (a_3_9380 * 0.8);;
                }
                if (a_3_9380 > 0.66) {
                    self.f_wpx_1007_3(&M_6573, x_2_9378, y_3_9382, &self.g_WHT_5830, ((u_6575 * (a_3_9380 - 0.5)) * 1.5));
                    if (a_3_9380 > 0.9) {
                        self.f_wpx_1007_3(&M_6573, x_2_9378, (y_3_9382 + 1), &self.g_WHT_5830, (u_6575 * 0.4));
                    }
                } else {
                    if (a_3_9380 < 0.14) {
                        self.f_wpx_1007_4(&M_6573, x_2_9378, y_3_9382, self.g_NSL_5832, (u_6575 * 0.22));
                        self.f_wpx_1007_4(&M_6573, x_2_9378, (y_3_9382 - 1), self.g_NSL_5832, (u_6575 * 0.14));
                    }
                }
                x_2_9378 = x_2_9378 + 1;
            }
            r_6576 = r_6576 + 1;
        }
    }

    fn f_FROST_1015(&self, S_6581: &R<S8>, M_6582: &R<S30>, L_6583: i64) {
        let mut x_6584: i64 = 0;
        let mut y_6585: i64 = 0;
        let mut w_6586: f64 = f64::NAN;
        let mut u_6587: f64 = f64::NAN;
        let mut v_6588: f64 = f64::NAN;
        let mut c_6589: f64 = f64::NAN;
        let mut d_6590: f64 = f64::NAN;
        let mut sl_6591: bool = false;
        u_6587 = S_6581.G_.r().get(3);
        v_6588 = S_6581.G_.r().get(10);
        sl_6591 = (v_6588 > u_6587);
        y_6585 = L_6583;;
        'l1: while (y_6585 < 64) {
            d_6590 = (((y_6585 - 49) as f64) / 15.0);;
            x_6584 = 0;;
            'l2: while (x_6584 < 128) {
                'c2: {
                    c_6589 = (59.0 + (9.0 * d_6590));;
                    w_6586 = (((if ((x_6584 as f64) < c_6589) { ((c_6589 - (x_6584 as f64)) / (50.0 + (8.0 * d_6590))) } else { (((x_6584 as f64) - c_6589) / (58.0 - (4.0 * d_6590))) }) + (0.1 * self.f_torn_738((((y_6585 as f64) * 0.45) + ((if ((x_6584 as f64) < c_6589) { 0 } else { 60 }) as f64))))) + (0.06 * self.f_torn_738((((x_6584 as f64) * 0.16) + ((y_6585 as f64) * 0.3)))));;
                    if (w_6586 < (((1.06 - (0.82 * u_6587)) - (0.2 * v_6588)) + (0.1 * d_6590))) {
                        break 'c2;
                    }
                    if (sl_6591 && (self.f_hsh_84_0((((i64f(m::floor(((x_6584 as f64) / 5.0))) as f64) * 1.7) + ((y_6585 as f64) * 2.3))) < 0.36)) {
                        break 'c2;
                    }
                    self.f_wpx_1007_3(&M_6582, x_6584, y_6585, &(if (w_6586 < ((((1.06 - (0.82 * u_6587)) - (0.2 * v_6588)) + (0.1 * d_6590)) + 0.025)) { S_6581.snc2_.get() } else { (if (((y_6585 % 5) == 2) && (self.f_hsh_84_0((((i64f(m::floor((((x_6584 + (y_6585 * 3)) as f64) / 13.0))) as f64) * 2.3) + (y_6585 as f64))) > 0.62)) { S_6581.snc2_.get() } else { S_6581.snc_.get() }) }), m::max((u_6587 * 0.92), (v_6588 * 0.55)));
                }
                x_6584 = x_6584 + 1;
            }
            y_6585 = y_6585 + 1;
        }
    }

    fn f_GLOSS_1012(&self, S_6550: &R<S8>, M_6551: &R<S30>, T_6552: f64, w3_6553: [f64; 3], dk_6554: f64, dc_6555: &Arr<f64>, hi_6556: &Arr<f64>) {
        let l_g_WVY_5797 = self.g_WVY_5797.sl();
        let mut x_6557: f64 = f64::NAN;
        let mut y_6558: i64 = 0;
        let mut i_6559: i64 = 0;
        let mut a_6560: f64 = f64::NAN;
        let mut u_6561: f64 = f64::NAN;
        let mut w_6562: f64 = f64::NAN;
        let mut L_6563: i64 = 0;
        let mut P_6564: Arr<f64> = <Arr<f64>>::u();
        let mut G_6565: Arr<f64> = <Arr<f64>>::u();
        let mut g_6566: f64 = f64::NAN;
        let mut i_2_9368: i64 = 0;
        let mut a_2_9369: f64 = f64::NAN;
        let mut y_3_9371: i64 = 0;
        let mut w_3_9373: f64 = f64::NAN;
        let mut x_3_9375: f64 = f64::NAN;
        let mut x_4_9376: i64 = 0;
        L_6563 = self.f_lvl_954(&S_6550);
        P_6564 = S_6550.P_.get();
        G_6565 = S_6550.G_.get();
        g_6566 = (((0.25 + (0.5 * dk_6554)) * (1.0 - (0.8 * G_6565.get(3)))) * (1.0 - (0.35 * P_6564.get(7))));
        i_6559 = 0;;
        'l1: while (i_6559 < 8) {
            if (S_6550.lt_.r().get(i_6559) > 0.05) {
                self.f_STREAK_1011(&M_6551, S_6550.lx_.r().get(i_6559), self.g_STKC_5882.getf(self.g_LN_5778.at(i_6559)._4_.get()), (g_6566 * S_6550.lt_.r().get(i_6559)), (if (i_6559 == 5) { 1.6 } else { 1.2 }), ((L_6563 + 1) + (i_6559 % 3)), (61 + (i_6559 % 3)), T_6552);
            }
            i_6559 = i_6559 + 1;
        }
        self.f_STREAK_1011(&M_6551, (S_6550.cx__.get() + 10.0), [255.0, 146.0, 60.0], ((1.1 * g_6566) * S_6550.lt_.r().get(8)), 6.0, (L_6563 + 1), 63, T_6552);
        self.f_STREAK_1011(&M_6551, 110.0, [255.0, 190.0, 100.0], (g_6566 * S_6550.wsum_.get()), 5.0, (L_6563 + 1), 60, T_6552);
        self.f_STREAK_1011(&M_6551, 122.0, [255.0, 190.0, 100.0], (g_6566 * S_6550.wsum_.get()), 2.5, (L_6563 + 1), 57, T_6552);
        self.f_STREAK_1011(&M_6551, 7.0, [255.0, 190.0, 100.0], ((g_6566 * S_6550.wsum_.get()) * 0.8), 4.0, (L_6563 + 1), 56, T_6552);
        i_2_9368 = 0;;
        'l2: while (i_2_9368 < 6) {
            self.f_STREAK_1011(&M_6551, self.g_SMALL_5773.at(i_2_9368)[0], self.g_STKC_5882.get((i_2_9368 % 2)), ((0.8 * g_6566) * S_6550.ls_.r().get(i_2_9368)), 0.6, (L_6563 + 1), 58, T_6552);
            i_2_9368 = i_2_9368 + 1;
        }
        a_6560 = (S_6550.dsc_.r().get(4) * w3_6553[1]);;
        if (a_6560 > 0.04) {
            y_6558 = (L_6563 - 4);;
            'l3: while (y_6558 < 64) {
                w_6562 = ((2.5 + ((((y_6558 - L_6563) + 3) as f64) * 0.36)) + (1.2 * m::sin((((y_6558 as f64) * 2.3) + (T_6552 * 1.6)))));;
                x_6557 = (-w_6562);;
                'l4: while (x_6557 <= w_6562) {
                    self.f_wpx_1007_2(&M_6551, ((57.0 + x_6557) + m::sin((((y_6558 as f64) * 1.9) - T_6552))), y_6558, &dc_6555, ((a_6560 * 0.8) * (if (m::abs(x_6557) < (w_6562 * 0.5)) { 1.0 } else { 0.5 })));
                    if (y_6558 < L_6563) {
                        self.f_fpx_1013(&M_6551, (57.0 + x_6557), y_6558, &dc_6555, (a_6560 * 0.7));
                    }
                    x_6557 = x_6557 + 1.0;
                }
                y_6558 = y_6558 + 1;
            }
        }
        a_2_9369 = (S_6550.dsc_.r().get(4) * ((w3_6553[2] * 0.6) + (w3_6553[0] * 0.4)));;
        if (a_2_9369 > 0.04) {
            y_3_9371 = L_6563;;
            'l5: while (y_3_9371 < 64) {
                w_3_9373 = ((2.0 + (((y_3_9371 - L_6563) as f64) * 0.4)) + (1.6 * m::sin((((y_3_9371 as f64) * 2.3) + (T_6552 * 1.6)))));;
                x_3_9375 = (-w_3_9373);;
                'l6: while (x_3_9375 <= w_3_9373) {
                    self.f_wpx_1007_2(&M_6551, ((74.0 + x_3_9375) + m::sin((((y_3_9371 as f64) * 1.9) - T_6552))), y_3_9371, &dc_6555, ((a_2_9369 * (if (m::abs(x_3_9375) < (w_3_9373 * 0.5)) { 0.9 } else { 0.45 })) * (if ((y_3_9371 % 2) != 0) { 1.0 } else { 0.5 })));
                    x_3_9375 = x_3_9375 + 1.0;
                }
                y_3_9371 = y_3_9371 + 1;
            }
        }
        if (P_6564.get(1) < 0.9) {
            x_4_9376 = 0;;
            'l7: while (x_4_9376 < 128) {
                self.f_wpx_1007_3(&M_6551, x_4_9376, i64f(m::round(l_g_WVY_5797.get(x_4_9376))), &hi_6556, (0.32 * (1.0 - P_6564.get(1))));
                x_4_9376 = x_4_9376 + 1;
            }
        }
        u_6561 = ((P_6564.get(4) + (0.6 * P_6564.get(5))) + (0.3 * P_6564.get(8)));;
        if (u_6561 > 0.05) {
            self.f_CRESTS_1014(&S_6550, &M_6551, T_6552, u_6561);
        }
        if ((G_6565.get(3) > 0.04) || (G_6565.get(10) > 0.04)) {
            self.f_FROST_1015(&S_6550, &M_6551, L_6563);
        }
    }

    fn f_warm_652_1(&self, cx_4490: i64, cy_4491: i64, r_4492: i64, a_4493: f64, col_4494: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4495: i64 = 0;
        let mut y1_4496: i64 = 0;
        let mut x0_4497: i64 = 0;
        let mut x1_4498: i64 = 0;
        let mut R_4499: f64 = f64::NAN;
        let mut G_4500: f64 = f64::NAN;
        let mut Q_4501: f64 = f64::NAN;
        let mut x_4502: i64 = 0;
        let mut y_4503: i64 = 0;
        let mut i_4504: i64 = 0;
        let mut d_4505: i64 = 0;
        let mut r2_4506: i64 = 0;
        let mut cx_2_8453: i64 = 0;
        let mut cy_2_8454: i64 = 0;
        let mut col_2_8455: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8458: f64 = f64::NAN;
        if (a_4493 < 0.02) {
            return;
        }
        cx_2_8453 = cx_4490;;
        cy_2_8454 = cy_4491;;
        col_2_8455 = self.f_C_1(&{ let t0 = col_4494.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4495 = 0.max((cy_2_8454 - r_4492));
        y1_4496 = 63.min((cy_2_8454 + r_4492));
        x0_4497 = 0.max((cx_2_8453 - r_4492));
        x1_4498 = 127.min((cx_2_8453 + r_4492));
        R_4499 = (col_2_8455.get(0) * a_4493);
        G_4500 = (col_2_8455.get(1) * a_4493);
        Q_4501 = (col_2_8455.get(2) * a_4493);
        r2_4506 = (r_4492 * r_4492);
        y_4503 = y0_4495;;
        'l1: while (y_4503 <= y1_4496) {
            x_4502 = x0_4497;; i_4504 = (((y_4503 * 128) + x_4502) * 3);;
            'l2: while (x_4502 <= x1_4498) {
                'c2: {
                    d_4505 = (((x_4502 - cx_2_8453) * (x_4502 - cx_2_8453)) + ((y_4503 - cy_2_8454) * (y_4503 - cy_2_8454)));;
                    if (d_4505 >= r2_4506) {
                        break 'c2;
                    }
                    d_2_8458 = (1.0 - (m::sqrt((d_4505 as f64)) / (r_4492 as f64)));;
                    l_g_fb_5.set(i_4504, m::min(255.0, ((l_g_fb_5.geti(i_4504) as f64) + (R_4499 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 1)) as f64) + (G_4500 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 2)) as f64) + (Q_4501 * d_2_8458))));;
                }
                x_4502 = x_4502 + 1; i_4504 = (i_4504 + 3);;
            }
            y_4503 = y_4503 + 1;
        }
    }

    fn f_FP_1017(&self, M_6618: &R<S30>, x_6619: i64, y_6620: i64, w_6621: i64, c_6622: [f64; 3], d_6623: [f64; 3], l_6624: f64, k_6625: &Arr<f64>, ka_6626: f64, t_6627: f64, cr_6628: f64) {
        let mut i_6629: i64 = 0;
        let mut b_6630: i64 = 0;
        if ((y_6620 < 0) || (y_6620 > 63)) {
            return;
        }
        i_6629 = 0;;
        'l1: while (i_6629 < w_6621) {
            'c1: {
                if (((x_6619 + i_6629) < 0) || ((x_6619 + i_6629) > 127)) {
                    break 'c1;
                }
                b_6630 = self.g_B_4029.r().geti(self.f_pI_615_0((x_6619 + i_6629), y_6620));;
                if (((b_6630 as f64) != M_6618.d[14].get()) && ((b_6630 as f64) != M_6618.d[15].get())) {
                    break 'c1;
                }
                self.f_fx3_932(((x_6619 + i_6629) as f64), (y_6620 as f64), ((((c_6622[0] + ((k_6625.get(0) - c_6622[0]) * ka_6626)) * (1.0 - l_6624)) + (d_6623[0] * l_6624)) * t_6627), ((((c_6622[1] + ((k_6625.get(1) - c_6622[1]) * ka_6626)) * (1.0 - l_6624)) + ((d_6623[1] + ((246.0 - d_6623[1]) * cr_6628)) * l_6624)) * t_6627), ((((c_6622[2] + ((k_6625.get(2) - c_6622[2]) * ka_6626)) * (1.0 - l_6624)) + ((d_6623[2] + ((200.0 - d_6623[2]) * cr_6628)) * l_6624)) * t_6627), 1.0);
            }
            i_6629 = i_6629 + 1;
        }
    }

    fn f_FLOATP_1018(&self, M_6631: &R<S30>, x_6632: i64, y_6633: i64, r_6634: i64, kind_6635: f64, c_6636: &Arr<[f64; 3]>, l_6637: f64, k_6638: &Arr<f64>, ka_6639: f64) {
        let mut a_6640: [f64; 3] = <[f64; 3]>::u();
        let mut b_6641: [f64; 3] = <[f64; 3]>::u();
        a_6640 = c_6636.get(0);
        b_6641 = c_6636.get(1);
        if (r_6634 == 0) {
            self.f_FP_1017(&M_6631, x_6632, y_6633, 2, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 0.6);
            return;
        }
        if (r_6634 == 1) {
            self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 1), (if tr(kind_6635) { 3 } else { 2 }), a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 0.9);
            self.f_FP_1017(&M_6631, ((x_6632 - 2) + (if tr(kind_6635) { 1 } else { 0 })), y_6633, (if tr(kind_6635) { 3 } else { 4 }), a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.88, 0.1);
            return;
        }
        if (kind_6635 == 0.0) {
            self.f_FP_1017(&M_6631, x_6632, (y_6633 - 2), 1, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 0.8);
            self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 1), 3, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 1.0);
            self.f_FP_1017(&M_6631, (x_6632 - 3), (y_6633 - 1), 1, a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.95, 0.0);
            self.f_FP_1017(&M_6631, (x_6632 + 3), (y_6633 - 1), 1, a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.95, 0.0);
            self.f_FP_1017(&M_6631, (x_6632 - 2), y_6633, 5, a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.86, 0.0);
        } else {
            if (kind_6635 == 1.0) {
                self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 3), 3, a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.95, 0.2);
                self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 2), 3, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 1.0);
                self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 1), 3, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 0.7);
                self.f_FP_1017(&M_6631, (x_6632 - 2), y_6633, 5, self.g_FLC_5888.at(0).get(0), self.g_FLC_5888.at(0).get(1), (l_6637 * 0.6), &k_6638, ka_6639, 0.8, 0.0);
            } else {
                self.f_FP_1017(&M_6631, (x_6632 - 1), (y_6633 - 2), 2, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 0.5);
                self.f_FP_1017(&M_6631, (x_6632 - 2), (y_6633 - 1), 4, a_6640, b_6641, l_6637, &k_6638, ka_6639, 1.0, 1.0);
                self.f_FP_1017(&M_6631, (x_6632 - 3), y_6633, 6, a_6640, b_6641, l_6637, &k_6638, ka_6639, 0.85, 0.1);
            }
        }
    }

    fn f_FLOATS_1016(&self, S_6592: &R<S8>, M_6593: &R<S30>, dt_6594: f64, dk_6595: f64, w3_6596: [f64; 3], T_6597: f64, hi_6598: &Arr<f64>) {
        let mut i_6599: i64 = 0;
        let mut q_6600: [f64; 3] = <[f64; 3]>::u();
        let mut s_6601: f64 = f64::NAN;
        let mut x_6602: f64 = f64::NAN;
        let mut y_6603: f64 = f64::NAN;
        let mut l_6604: f64 = f64::NAN;
        let mut c_6605: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut d_6606: f64 = f64::NAN;
        let mut a_6607: f64 = f64::NAN;
        let mut L_6608: i64 = 0;
        let mut k_6609: Arr<f64> = <Arr<f64>>::u();
        let mut ka_6610: f64 = f64::NAN;
        let mut tw_6611: f64 = f64::NAN;
        let mut on_6612: i64 = 0;
        let mut wild_6613: f64 = f64::NAN;
        let mut shv_6614: f64 = f64::NAN;
        let mut j_6615: i64 = 0;
        let mut r_6616: i64 = 0;
        let mut g_6617: i64 = 0;
        let mut y_2_9391: i64 = 0;
        let mut x_2_9394: i64 = 0;
        L_6608 = self.f_lvl_954(&S_6592);
        k_6609 = S_6592.kc_.get();
        ka_6610 = (S_6592.ka_.get() * 0.9);
        on_6612 = (if (vgf(&self.g_LON_5747.atf(S_6592.wi_.get()), S_6592.H_.get()) > 0.01) { 1 } else { 0 });
        wild_6613 = (S_6592.P_.r().get(4) + (0.5 * S_6592.P_.r().get(5)));
        shv_6614 = ((S_6592.P_.r().get(2) + S_6592.P_.r().get(8)) + (S_6592.P_.r().get(9) * 0.6));
        {  let t0 = self.f_ap_921_1(S_6592.fon_.get(), (if (S_6592.P_.r().get(4) > 0.4) { 0.4 } else { (on_6612 as f64) }), (dt_6594 / 6.0)); S_6592.fon_.set(t0); };
        S_6592.fpos_.set(((S_6592.fpos_.get() + ((dt_6594 * 0.034) * S_6592.run_.get())) % 1.0));;
        i_6599 = 0;;
        'l1: while (i_6599 < self.g_LANE_5887.len()) {
            q_6600 = self.g_LANE_5887.get(i_6599);;
            s_6601 = ((S_6592.fpos_.get() + q_6600[2]) % 1.0);;
            l_6604 = S_6592.fon_.get();;
            if ((S_6592.P_.r().get(4) > 0.3) && ((i_6599 % 2) != 0)) {
                l_6604 = (l_6604 * (1.0 - self.f_smooth01_150_0(S_6592.P_.r().get(4), 0.3, 0.8)));;
            }
            y_6603 = (if (s_6601 < 0.1) { (45.0 + (s_6601 * 40.0)) } else { (((L_6608 as f64) + 0.2) + ((63.5 - (L_6608 as f64)) * m::pow(((s_6601 - 0.1) / 0.9), 1.25))) });;
            d_6606 = (if (s_6601 < 0.1) { 0.0 } else { ((s_6601 - 0.1) / 0.9) });;
            x_6602 = ((((57.0 + (9.0 * d_6606)) + ((q_6600[0] * (3.0 + (58.0 * m::pow(d_6606, 1.1)))) * (1.0 - (0.5 * S_6592.G_.r().get(3))))) + ((1.2 * m::sin(((T_6597 * 0.4) + ((i_6599 * 2) as f64)))) * d_6606)) + ((wild_6613 * 2.0) * m::sin(((T_6597 * 1.7) + (i_6599 as f64)))));;
            y_6603 = (y_6603 + (((wild_6613 * 0.8) * m::sin(((T_6597 * 2.2) + ((i_6599 as f64) * 1.3)))) * d_6606));;
            if ((s_6601 < 0.1) && (y_6603 > 48.0)) {
                y_6603 = 48.0;;
            }
            if ((s_6601 >= 0.1) && (y_6603 < (L_6608 as f64))) {
                y_6603 = (L_6608 as f64);;
            }
            tw_6611 = ((0.9 + (0.1 * m::sin(((T_6597 * 1.6) + (i_6599 as f64))))) - ((0.22 * shv_6614) * (0.5 + (0.5 * m::sin(((T_6597 * 7.0) + ((i_6599 * 2) as f64)))))));;
            x_2_9394 = i64f(m::round(x_6602));;
            y_2_9391 = i64f(m::round(y_6603));;
            c_6605 = self.g_FLC_5888.getf(q_6600[1]);;
            r_6616 = (if (s_6601 < 0.32) { 0 } else { (if (s_6601 < 0.58) { 1 } else { 2 }) });;
            a_6607 = ((l_6604 * tw_6611) * (0.35 + (0.65 * dk_6595)));;
            if ((a_6607 > 0.04) && (r_6616 != 0)) {
                self.f_warm_652_1(x_2_9394, (y_2_9391 - 1), (if (r_6616 == 2) { 8 } else { 5 }), (0.34 * a_6607), &Arr::of(vec![255.0, 144.0, 64.0]));
            }
            if ((s_6601 > 0.1) && (a_6607 > 0.04)) {
                j_6615 = 1;;
                'l2: while (j_6615 < (3 + (r_6616 * 2))) {
                    self.f_wpx_1007_4(&M_6593, ((x_2_9394 + (if ((j_6615 % 2) != 0) { 0 } else { 1 })) + i64f(m::round((0.6 * m::sin(((T_6597 * 2.0) + (j_6615 as f64))))))), (y_2_9391 + j_6615), [255.0, 190.0, 110.0], ((0.6 * a_6607) * (1.0 - ((j_6615 as f64) / ((5 + (r_6616 * 2)) as f64)))));
                    j_6615 = j_6615 + 1;
                }
            }
            self.f_FLOATP_1018(&M_6593, x_2_9394, y_2_9391, r_6616, q_6600[1], &c_6605, (l_6604 * tw_6611), &k_6609, ka_6610);
            if (((shv_6614 > 0.3) && (r_6616 != 0)) && ((((T_6597 * 1.1) + ((i_6599 as f64) * 0.37)) % 1.0) < 0.6)) {
                g_6617 = ((2 + r_6616) + i64f(m::floor(((((T_6597 * 1.1) + ((i_6599 as f64) * 0.37)) % 1.0) * 5.0))));;
                self.f_wpx_1007_3(&M_6593, (x_2_9394 - g_6617), y_2_9391, &hi_6598, (0.5 * shv_6614));
                self.f_wpx_1007_3(&M_6593, (x_2_9394 + g_6617), y_2_9391, &hi_6598, (0.5 * shv_6614));
            }
            i_6599 = i_6599 + 1;
        }
    }

    fn f_LOTLIT_999(&self, S_6391: &R<S8>, M_6392: &R<S30>, kc_6393: &Arr<f64>, ka_6394: f64, l_6395: f64, sun_6396: f64, cap_6397: f64, sc_6398: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6399: i64 = 0;
        let mut j_6400: i64 = 0;
        let mut r_6401: Sym = Sym(0);
        let mut h_6402: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_6403: [f64; 3] = <[f64; 3]>::u();
        let mut d_6404: [f64; 3] = <[f64; 3]>::u();
        let mut X_6405: f64 = f64::NAN;
        let mut Y_6406: f64 = f64::NAN;
        let mut o_6407: f64 = f64::NAN;
        let mut u_6408: f64 = f64::NAN;
        let mut m_6409: f64 = f64::NAN;
        let mut v_6410: f64 = f64::NAN;
        let mut k_6411: i64 = 0;
        let mut n_6412: f64 = f64::NAN;
        m_6409 = M_6392.d[16].get();
        j_6400 = 0;;
        'l1: while (j_6400 < 11) {
            i_6399 = 0;;
            'l2: while (i_6399 < 23) {
                'c2: {
                    r_6401 = self.st.char_at(self.g_LOTUS_5785.get(j_6400), (i_6399 as f64));;
                    if (r_6401 == Sym(48)) {
                        break 'c2;
                    }
                    X_6405 = (S_6391.lox_.get() + (i_6399 as f64));;
                    Y_6406 = (S_6391.loy_.get() + (j_6400 as f64));;
                    if ((Y_6406 > 63.0) || ((self.g_B_4029.r().getif(self.f_pI_615_2(X_6405, Y_6406)) as f64) != m_6409)) {
                        break 'c2;
                    }
                    h_6402 = self.g_LHU_5786.dg(r_6401);;
                    c_6403 = h_6402.get(0);;
                    d_6404 = h_6402.get(1);;
                    o_6407 = (((Y_6406 * 128.0) + X_6405) * 3.0);;
                    u_6408 = self.f_clamp_2_0((1.1 - (m::sqrt(((((i_6399 - 11) * (i_6399 - 11)) as f64) + ((((j_6400 - 6) * (j_6400 - 6)) as f64) * 1.6))) / 12.0)), 0, 1);;
                    v_6410 = (l_6395 * (if ((r_6401 == Sym(105)) || (r_6401 == Sym(106))) { 0.35 } else { (0.5 + (0.5 * u_6408)) }));;
                    k_6411 = 0;;
                    'l3: while (k_6411 < 3) {
                        n_6412 = (vg(&c_6403, k_6411) + ((kc_6393.get(k_6411) - vg(&c_6403, k_6411)) * ka_6394));;
                        n_6412 = (n_6412 + ((((vg(&d_6404, k_6411) - n_6412) * sun_6396) * u_6408) * 0.7));;
                        n_6412 = (n_6412 + ((vg(&d_6404, k_6411) - n_6412) * v_6410));;
                        l_g_fb_5.setf((o_6407 + (k_6411 as f64)), n_6412);;
                        k_6411 = k_6411 + 1;
                    }
                    if (((cap_6397 > 0.1) && ((j_6400 == 0) || (self.st.char_at(self.g_LOTUS_5785.get((j_6400 - 1)), (i_6399 as f64)) == Sym(48)))) && (cap_6397 > (0.25 + (0.4 * self.f_hsh_84_0(((i_6399 as f64) * 1.3)))))) {
                        self.f_fx3_932(X_6405, Y_6406, sc_6398.get(0), sc_6398.get(1), sc_6398.get(2), 0.95);
                    }
                }
                i_6399 = i_6399 + 1;
            }
            j_6400 = j_6400 + 1;
        }
    }

    fn f_warm_652_2(&self, cx_4490: i64, cy_4491: f64, r_4492: i64, a_4493: f64, col_4494: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y0_4495: i64 = 0;
        let mut y1_4496: i64 = 0;
        let mut x0_4497: i64 = 0;
        let mut x1_4498: i64 = 0;
        let mut R_4499: f64 = f64::NAN;
        let mut G_4500: f64 = f64::NAN;
        let mut Q_4501: f64 = f64::NAN;
        let mut x_4502: i64 = 0;
        let mut y_4503: i64 = 0;
        let mut i_4504: i64 = 0;
        let mut d_4505: i64 = 0;
        let mut r2_4506: i64 = 0;
        let mut cx_2_8453: i64 = 0;
        let mut cy_2_8454: i64 = 0;
        let mut col_2_8455: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8458: f64 = f64::NAN;
        if (a_4493 < 0.02) {
            return;
        }
        cx_2_8453 = cx_4490;;
        cy_2_8454 = i64f(m::round(cy_4491));;
        col_2_8455 = self.f_C_1(&{ let t0 = col_4494.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4495 = 0.max((cy_2_8454 - r_4492));
        y1_4496 = 63.min((cy_2_8454 + r_4492));
        x0_4497 = 0.max((cx_2_8453 - r_4492));
        x1_4498 = 127.min((cx_2_8453 + r_4492));
        R_4499 = (col_2_8455.get(0) * a_4493);
        G_4500 = (col_2_8455.get(1) * a_4493);
        Q_4501 = (col_2_8455.get(2) * a_4493);
        r2_4506 = (r_4492 * r_4492);
        y_4503 = y0_4495;;
        'l1: while (y_4503 <= y1_4496) {
            x_4502 = x0_4497;; i_4504 = (((y_4503 * 128) + x_4502) * 3);;
            'l2: while (x_4502 <= x1_4498) {
                'c2: {
                    d_4505 = (((x_4502 - cx_2_8453) * (x_4502 - cx_2_8453)) + ((y_4503 - cy_2_8454) * (y_4503 - cy_2_8454)));;
                    if (d_4505 >= r2_4506) {
                        break 'c2;
                    }
                    d_2_8458 = (1.0 - (m::sqrt((d_4505 as f64)) / (r_4492 as f64)));;
                    l_g_fb_5.set(i_4504, m::min(255.0, ((l_g_fb_5.geti(i_4504) as f64) + (R_4499 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 1)) as f64) + (G_4500 * d_2_8458))));;
                    l_g_fb_5.set((i_4504 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4504 + 2)) as f64) + (Q_4501 * d_2_8458))));;
                }
                x_4502 = x_4502 + 1; i_4504 = (i_4504 + 3);;
            }
            y_4503 = y_4503 + 1;
        }
    }

    fn f_pd2_648_2(&self, x_4449: f64, y_4450: f64, d_4451: i64, col_4452: &Arr<f64>, a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452.clone();
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452.get(0) - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452.get(1) - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452.get(2) - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SPL_1024(&self, S_6680: &R<S8>, dt_6681: f64, hi_6682: &Arr<f64>) {
        let mut i_6683: i64 = 0;
        let mut q_6684: R<S26> = <R<S26>>::u();
        i_6683 = (S_6680.sp2_.r().len() - 1);;
        'l1: while (i_6683 >= 0) {
            'c1: {
                q_6684 = S_6680.sp2_.r().get(i_6683);;
                {  let t0 = q_6684.t_.get(); let t1 = (t0 + dt_6681); q_6684.t_.set(t1);  };
                {  let t2 = q_6684.vy_.get(); let t3 = (t2 + (70.0 * dt_6681)); q_6684.vy_.set(t3);  };
                {  let t4 = q_6684.x_.get(); let t5 = (t4 + (q_6684.vx_.get() * dt_6681)); q_6684.x_.set(t5);  };
                {  let t6 = q_6684.y_.get(); let t7 = (t6 + (q_6684.vy_.get() * dt_6681)); q_6684.y_.set(t7);  };
                if ((q_6684.t_.get() > 1.3) || (q_6684.y_.get() > { let t8 = q_6684.g_.get(); if tr(t8) { t8 } else { 57.0 } })) {
                    let _ = S_6680.sp2_.r().splice((i_6683 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_2(q_6684.x_.get(), q_6684.y_.get(), 99, &{ let t9 = q_6684.c_.get(); if t9.some() { t9 } else { hi_6682.clone() } }, (1.0 - (q_6684.t_.get() * 0.6)));
                if q_6684.c_.get().some() {
                    self.f_pd2_648_2((q_6684.x_.get() + 1.0), q_6684.y_.get(), 99, &q_6684.c_.get(), (0.9 - (q_6684.t_.get() * 0.6)));
                }
            }
            i_6683 = i_6683 - 1;
        }
    }

    fn f_pd2_648_3(&self, x_4449: f64, y_4450: i64, d_4451: i64, col_4452: &Arr<f64>, a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452.clone();
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = y_4450;;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452.get(0) - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452.get(1) - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452.get(2) - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_PLUME_1025(&self, x0_6685: i64, y_6686: i64, L_6687: &Arr<f64>, e_6688: f64, a_6689: f64, lean_6690: f64) {
        let mut i_6691: i64 = 0;
        let mut j_6692: i64 = 0;
        let mut h_6693: f64 = f64::NAN;
        if (e_6688 < 0.03) {
            return;
        }
        i_6691 = 0;;
        'l1: while (i_6691 < L_6687.len()) {
            h_6693 = (L_6687.get(i_6691) * e_6688);;
            j_6692 = 0;;
            'l2: while ((j_6692 as f64) < h_6693) {
                self.f_pd2_648_3(((((x0_6685 + i_6691) as f64) + ((((i_6691 as f64) - ((L_6687.len() as f64) / 2.0)) * (j_6692 as f64)) * 0.07)) + (lean_6690 * (j_6692 as f64))), (y_6686 - j_6692), 99, &self.g_WHT_5830, ((a_6689 * (if ((j_6692 as f64) > (h_6693 - 2.0)) { 0.55 } else { 0.92 })) * (if (self.f_hsh_84_0(((((i_6691 as f64) * 3.1) + ((j_6692 as f64) * 1.7)) + (i64f(m::floor((e_6688 * 6.0))) as f64))) > 0.2) { 1.0 } else { 0.4 })));
                j_6692 = j_6692 + 1;
            }
            i_6691 = i_6691 + 1;
        }
    }

    fn f_rR_135_3(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_wetp_1019(&self, x_6642: f64, y_6643: f64) -> bool {
        let mut x_2_9403: i64 = 0;
        let mut y_2_9404: i64 = 0;
        x_2_9403 = i64f(m::floor(x_6642));;
        y_2_9404 = i64f(m::floor(y_6643));;
        return (((((x_2_9403 < 0) || (y_2_9404 < 0)) || (x_2_9403 > 127)) || (y_2_9404 > 63)) || !(self.g_DRY_5769.r().geti(((y_2_9404 * 128) + x_2_9403)) != 0));
    }

    fn f_pd2_648_4(&self, x_4449: f64, y_4450: f64, d_4451: f64, col_4452: &Arr<f64>, a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452.clone();
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= d_4451)) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452.get(0) - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452.get(1) - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452.get(2) - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_RAIN_1021(&self, k_6647: &R<S12>, S_6648: &R<S8>, sl_6649: f64, am_6650: f64, len_6651: i64, hi_6652: &Arr<f64>, shc_6653: &Arr<f64>) {
        let mut P_6654: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6655: f64 = f64::NAN;
        let mut i_6656: i64 = 0;
        let mut j_6657: i64 = 0;
        let mut r_6658: R<S23> = <R<S23>>::u();
        let mut x_6659: f64 = f64::NAN;
        let mut y_6660: f64 = f64::NAN;
        let mut D_6661: f64 = f64::NAN;
        P_6654 = S_6648.P_.get();
        dt_6655 = k_6647.dt_.get();
        i_6656 = 0;;
        'l1: while (i_6656 < 110) {
            'c1: {
                r_6658 = S_6648.rn_.r().get(i_6656);;
                if ((!r_6658.on_.get() && (r_6658.y_.get() > 0.0)) && (am_6650 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6658.y_.get(); let t1 = (t0 + ((dt_6655 * ((62.0 + (34.0 * P_6654.get(8))) + (24.0 * P_6654.get(4)))) * r_6658.s_.get())); r_6658.y_.set(t1);  };
                {  let t2 = r_6658.x_.get(); let t3 = (t2 + ((dt_6655 * sl_6649) * 70.0)); r_6658.x_.set(t3);  };
                if (r_6658.y_.get() > r_6658.g_.get()) {
                    if ((r_6658.on_.get() && (r_6658.y_.get() > 4.0)) && (self.f_rU_134() < (0.75 - (0.35 * P_6654.get(8))))) {
                        let _ = S_6648.rg_.r().push(Arr::<f64>::of(vec![(r_6658.x_.get() + 1e-7), (i64f(m::floor(r_6658.g_.get())) as f64), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6658.y_.set(t4); };
                    {  let t5 = self.f_rR_135_3(((-30.0 * sl_6649) - 6.0), 130); r_6658.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6650); r_6658.on_.set(t6); };
                    {  let t7 = self.f_land_1020(&S_6648, (r_6658.x_.get() + (sl_6649 * 55.0)), i_6656); r_6658.g_.set(t7); };
                }
                if !r_6658.on_.get() {
                    break 'c1;
                }
                D_6661 = (if ((i_6656 % 3) != 0) { 99.0 } else { 2.6 });;
                j_6657 = 0;;
                'l2: while (j_6657 < len_6651) {
                    'c2: {
                        x_6659 = (r_6658.x_.get() - (sl_6649 * (j_6657 as f64)));;
                        y_6660 = (r_6658.y_.get() - (j_6657 as f64));;
                        if (!self.f_wetp_1019(x_6659, y_6660) || (((y_6660 < 18.0) && (x_6659 < 62.0)) && ((i_6656 % 2) != 0))) {
                            break 'c2;
                        }
                        self.f_pd2_648_4((x_6659 + 1.0), y_6660, D_6661, &shc_6653, 0.16);
                        self.f_pd2_648_4(x_6659, y_6660, D_6661, &hi_6652, ((if ((i_6656 % 3) != 0) { 0.72 } else { 0.4 }) * (if (j_6657 > (len_6651 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6657 = j_6657 + 1;
                }
            }
            i_6656 = i_6656 + 1;
        }
    }

    fn f_wpx_1007_5(&self, M_6497: &R<S30>, x_6498: f64, y_6499: f64, c_6500: &Arr<f64>, a_6501: f64) {
        let mut x_2_9352: i64 = 0;
        let mut y_2_9353: i64 = 0;
        x_2_9352 = i64f(m::floor(x_6498));;
        y_2_9353 = i64f(m::floor(y_6499));;
        if (((((x_2_9352 < 0) || (y_2_9353 < 0)) || (x_2_9352 > 127)) || (y_2_9353 > 63)) || ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9352, y_2_9353)) as f64) != M_6497.d[14].get())) {
            return;
        }
        self.f_blend_923_1((((y_2_9353 * 128) + x_2_9352) * 3), &c_6500, a_6501);
    }

    fn f_F_RING_1022(&self, S_6662: &R<S8>, M_6663: &R<S30>, dt_6664: f64, hi_6665: &Arr<f64>) {
        let mut i_6666: i64 = 0;
        let mut a_6667: f64 = f64::NAN;
        let mut u_6668: i64 = 0;
        let mut q_6669: Arr<f64> = <Arr<f64>>::u();
        i_6666 = (S_6662.rg_.r().len() - 1);;
        'l1: while (i_6666 >= 0) {
            'c1: {
                q_6669 = S_6662.rg_.r().get(i_6666);;
                {  let t0 = q_6669.get(2); let t1 = (t0 + dt_6664); q_6669.set(2, t1);  };
                if (q_6669.get(2) > 0.7) {
                    let _ = S_6662.rg_.r().splice((i_6666 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6667 = (1.0 - (q_6669.get(2) / 0.7));;
                u_6668 = (1 + i64f(m::floor((q_6669.get(2) * 6.0))));;
                if (q_6669.get(1) >= 49.0) {
                    self.f_wpx_1007_5(&M_6663, (q_6669.get(0) - (u_6668 as f64)), q_6669.get(1), &hi_6665, (a_6667 * 0.75));
                    self.f_wpx_1007_5(&M_6663, (q_6669.get(0) + (u_6668 as f64)), q_6669.get(1), &hi_6665, (a_6667 * 0.75));
                    if (u_6668 > 1) {
                        self.f_wpx_1007_5(&M_6663, ((q_6669.get(0) - (u_6668 as f64)) + 1.0), (q_6669.get(1) + 1.0), &hi_6665, (a_6667 * 0.5));
                        self.f_wpx_1007_5(&M_6663, ((q_6669.get(0) + (u_6668 as f64)) - 1.0), (q_6669.get(1) + 1.0), &hi_6665, (a_6667 * 0.5));
                        self.f_wpx_1007_5(&M_6663, q_6669.get(0), (q_6669.get(1) - 1.0), &hi_6665, (a_6667 * 0.4));
                    }
                } else {
                    if (q_6669.get(2) < 0.4) {
                        self.f_pd2_648_2((q_6669.get(0) - (u_6668 as f64)), ((q_6669.get(1) - 1.0) - ((if (q_6669.get(2) < 0.2) { 1 } else { 0 }) as f64)), 99, &hi_6665, (a_6667 * 0.7));
                        self.f_pd2_648_2((q_6669.get(0) + (u_6668 as f64)), (q_6669.get(1) - 1.0), 99, &hi_6665, (a_6667 * 0.7));
                    }
                }
            }
            i_6666 = i_6666 - 1;
        }
    }

    fn f_pd2_648_5(&self, x_4449: f64, y_4450: f64, d_4451: f64, col_4452: [f64; 3], a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452;
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= d_4451)) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452[0] - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452[1] - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452[2] - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_6(&self, x_4449: f64, y_4450: f64, d_4451: i64, col_4452: [f64; 3], a_4453: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452;
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1.0) {
            a_4453 = 1.0;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452[0] - (l_g_fb_5.geti(i_4454) as f64)) * a_4453)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452[1] - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * a_4453)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452[2] - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * a_4453)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SNOW_1023(&self, k_6670: &R<S12>, S_6671: &R<S8>, am_6672: f64) {
        let mut P_6673: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6674: f64 = f64::NAN;
        let mut i_6675: i64 = 0;
        let mut r_6676: R<S24> = <R<S24>>::u();
        let mut x_6677: f64 = f64::NAN;
        let mut q_6678: bool = false;
        let mut T_6679: f64 = f64::NAN;
        P_6673 = S_6671.P_.get();
        dt_6674 = k_6670.dt_.get();
        T_6679 = S_6671.T_.get();
        i_6675 = 0;;
        'l1: while (i_6675 < 60) {
            'c1: {
                r_6676 = S_6671.fk2_.r().get(i_6675);;
                if ((!r_6676.on_.get() && (r_6676.y_.get() > 0.0)) && (am_6672 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6676.y_.get(); let t1 = (t0 + ((dt_6674 * (4.0 + (r_6676.d_.get() * 5.0))) * (1.0 + (P_6673.get(10) * 1.6)))); r_6676.y_.set(t1);  };
                {  let t2 = r_6676.x_.get(); let t3 = (t2 + (dt_6674 * ((k_6670.wf_.get() * 9.0) + (P_6673.get(10) * 4.0)))); r_6676.x_.set(t3);  };
                if (r_6676.y_.get() > r_6676.g_.get()) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6676.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6676.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6672); r_6676.on_.set(t6); };
                    {  let t7 = self.f_land_1020(&S_6671, r_6676.x_.get(), i_6675); r_6676.g_.set(t7); };
                }
                if !r_6676.on_.get() {
                    break 'c1;
                }
                x_6677 = (r_6676.x_.get() + (m::sin(((T_6679 * 0.8) + r_6676.ph_.get())) * 2.2));;
                if (!self.f_wetp_1019(x_6677, r_6676.y_.get()) || !self.f_wetp_1019((x_6677 + 1.0), (r_6676.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6678 = (r_6676.d_.get() > 0.5);;
                self.f_pd2_648_5(x_6677, r_6676.y_.get(), (if q_6678 { 99.0 } else { 2.6 }), [255.0, 255.0, 255.0], 0.95);
                if q_6678 {
                    self.f_pd2_648_6((x_6677 + 1.0), r_6676.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_6(x_6677, (r_6676.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_6((x_6677 + 1.0), (r_6676.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6675 = i_6675 + 1;
        }
    }

    fn f_pd2_648_7(&self, x_4449: f64, y_4450: f64, d_4451: i64, col_4452: [f64; 3], a_4453: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452;
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1) {
            a_4453 = 1;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452[0] - (l_g_fb_5.geti(i_4454) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452[1] - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452[2] - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1026(&self, S_6694: &R<S8>, M_6695: &R<S30>, dt_6696: f64, dk_6697: f64, hi_6698: &Arr<f64>) {
        let mut i_6699: i64 = 0;
        let mut j_6700: i64 = 0;
        let mut r_6701: R<S25> = <R<S25>>::u();
        let mut x_6702: f64 = f64::NAN;
        let mut y_6703: f64 = f64::NAN;
        let mut c1_6704: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6705: [f64; 3] = <[f64; 3]>::u();
        let mut am_6706: f64 = f64::NAN;
        let mut x_3_9423: f64 = f64::NAN;
        let mut y_3_9425: f64 = f64::NAN;
        c1_6704 = [255.0, 255.0, 255.0];
        c2_6705 = (if (dk_6697 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6706 = S_6694.P_.r().get(9);
        i_6699 = 0;;
        'l1: while (i_6699 < 26) {
            'c1: {
                r_6701 = S_6694.hs_.r().get(i_6699);;
                if !r_6701.on_.get() {
                    {  let t0 = r_6701.w_.get(); let t1 = (t0 - dt_6696); r_6701.w_.set(t1);  };
                    if (r_6701.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.05, 0.55); r_6701.w_.set(t2); };
                        if (self.f_rU_134() < am_6706) {
                            r_6701.on_.set(true);;
                            r_6701.b_.set(0.0);;
                            {  let t3 = (if ((i_6699 % 3) != 0) { self.f_rR_135_0(2, 126) } else { (if ((i_6699 % 2) != 0) { self.f_rR_135_0(14, 46) } else { self.f_rR_135_0(68, 98) }) }); r_6701.x_.set(t3); };
                            r_6701.y_.set(-4.0);;
                            r_6701.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6701.vx_.set(t4); };
                            {  let t5 = self.f_land_1020(&S_6694, r_6701.x_.get(), (if ((i_6699 % 5) != 0) { 0 } else { 1 })); r_6701.g_.set(t5); };
                        }
                    }
                    break 'c1;
                }
                {  let t6 = r_6701.y_.get(); let t7 = (t6 + (r_6701.v_.get() * dt_6696)); r_6701.y_.set(t7);  };
                {  let t8 = r_6701.x_.get(); let t9 = (t8 + (r_6701.vx_.get() * dt_6696)); r_6701.x_.set(t9);  };
                if tr(r_6701.b_.get()) {
                    {  let t10 = r_6701.v_.get(); let t11 = (t10 + (150.0 * dt_6696)); r_6701.v_.set(t11);  };
                }
                if ((r_6701.x_.get() < 0.0) || (r_6701.x_.get() > 127.0)) {
                    r_6701.on_.set(false);;
                    break 'c1;
                }
                if ((r_6701.v_.get() > 0.0) && (r_6701.b_.get() == 0.0)) {
                    j_6700 = 0;;
                    'l2: while (j_6700 <= 8) {
                        x_6702 = (if (j_6700 < 8) { S_6694.lx_.r().get(j_6700) } else { (S_6694.cx__.get() + 11.0) });;
                        y_6703 = (if (j_6700 < 8) { (S_6694.ly_.r().get(j_6700) + 2.0) } else { (S_6694.cy__.get() + 2.0) });;
                        if (((m::abs((r_6701.x_.get() - x_6702)) < ((if (j_6700 < 8) { 4 } else { 9 }) as f64)) && (r_6701.y_.get() >= (y_6703 - 1.0))) && (r_6701.y_.get() < (y_6703 + 5.0))) {
                            r_6701.b_.set(1.0);;
                            r_6701.v_.set(-42.0);;
                            {  let t12 = (((r_6701.x_.get() - x_6702) * 3.0) + self.f_rR_135_0((-5), 5)); r_6701.vx_.set(t12); };
                            { let t13 = S_6694.bv_.get(); let t14 = j_6700; let t15 = t13.get(t14); let t16 = (t15 + 9.0); t13.set(t14, t16);  };
                            { let t17 = S_6694.av_.get(); let t18 = j_6700; let t19 = t17.get(t18); let t20 = (t19 + ((x_6702 - r_6701.x_.get()) * 1.5)); t17.set(t18, t20);  };
                            r_6701.g_.set(47.0);;
                            break 'l2;
                        }
                        j_6700 = j_6700 + 1;
                    }
                }
                if ((r_6701.y_.get() >= (r_6701.g_.get() - 1.0)) && (r_6701.v_.get() > 0.0)) {
                    if (r_6701.g_.get() > 49.0) {
                        r_6701.on_.set(false);;
                        let _ = S_6694.rg_.r().push(Arr::<f64>::of(vec![(r_6701.x_.get() + 1e-7), (i64f(m::floor(r_6701.g_.get())) as f64), 0.0]));
                        let _ = S_6694.sp2_.get().push({ let t21: f64 = r_6701.x_.get(); let t22: f64 = (r_6701.g_.get() - 1.0); let t23: f64 = self.f_rR_135_0((-8), 8); let t24: f64 = self.f_rR_135_0((-26), (-14)); let t25: f64 = 1e-7; R::new(S26 { x_: Cell::new(t21), y_: Cell::new(t22), vx_: Cell::new(t23), vy_: Cell::new(t24), t_: Cell::new(t25), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
                        break 'c1;
                    }
                    if (r_6701.b_.get() > 2.0) {
                        r_6701.on_.set(false);;
                        break 'c1;
                    }
                    {  let t26 = r_6701.b_.get(); let n_ = t26 + 1.0; r_6701.b_.set(n_);  };
                    r_6701.v_.set(((if (r_6701.b_.get() == 1.0) { (-44) } else { (-26) }) as f64));;
                    {  let t27 = self.f_rR_135_0((-16), 16); r_6701.vx_.set(t27); };
                    r_6701.y_.set((r_6701.g_.get() - 1.0));;
                    if (r_6701.b_.get() > 1.0) {
                        r_6701.g_.set(47.0);;
                    }
                }
                x_3_9423 = r_6701.x_.get();;
                y_3_9425 = r_6701.y_.get();;
                if (!self.f_wetp_1019(x_3_9423, y_3_9425) || !self.f_wetp_1019((x_3_9423 + 1.0), (y_3_9425 + 1.0))) {
                    break 'c1;
                }
                if (r_6701.v_.get() > 60.0) {
                    self.f_pd2_648_2(x_3_9423, (y_3_9425 - 2.0), 99, &hi_6698, 0.4);
                }
                self.f_pd2_648_7(x_3_9423, y_3_9425, 99, c1_6704, 1);
                self.f_pd2_648_7((x_3_9423 + 1.0), y_3_9425, 99, c1_6704, 1);
                self.f_pd2_648_7(x_3_9423, (y_3_9425 + 1.0), 99, c1_6704, 1);
                self.f_pd2_648_7((x_3_9423 + 1.0), (y_3_9425 + 1.0), 99, c2_6705, 1);
            }
            i_6699 = i_6699 + 1;
        }
    }

    fn f_deck_934_1(&self, x_5989: f64) -> f64 {
        let mut d_5990: f64 = f64::NAN;
        d_5990 = m::abs((x_5989 - 57.0));
        return (if (d_5990 > 27.0) { 46.0 } else { (46.0 - (15.0 * (0.5 + (0.5 * m::cos(((3.141592653589793 * d_5990) / 27.0)))))) });
    }

    fn f_pd2_648_8(&self, x_4449: f64, y_4450: f64, d_4451: i64, col_4452: &Arr<f64>, a_4453: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4452 = col_4452.clone();
        let mut a_4453 = a_4453;
        let mut i_4454: i64 = 0;
        let mut x_2_8438: i64 = 0;
        let mut y_2_8439: i64 = 0;
        x_2_8438 = i64f(m::floor(x_4449));;
        y_2_8439 = i64f(m::floor(y_4450));;
        if (((((x_2_8438 < 0) || (y_2_8439 < 0)) || (x_2_8438 >= 128)) || (y_2_8439 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8439 * 136) + x_2_8438) + 548))) >= (d_4451 as f64))) {
            return;
        }
        if (a_4453 > 1) {
            a_4453 = 1;;
        }
        i_4454 = (((y_2_8439 * 128) + x_2_8438) * 3);
        { let t0 = i_4454; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4452.get(0) - (l_g_fb_5.geti(i_4454) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4454 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4452.get(1) - (l_g_fb_5.geti((i_4454 + 1)) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4454 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4452.get(2) - (l_g_fb_5.geti((i_4454 + 2)) as f64)) * (a_4453 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1027(&self, S_6707: &R<S8>) {
        let l_g_TOPY_5768 = self.g_TOPY_5768.sl();
        let mut i_6708: i64 = 0;
        let mut r_6709: [f64; 3] = <[f64; 3]>::u();
        let mut x_6710: f64 = f64::NAN;
        let mut y_6711: f64 = f64::NAN;
        let mut u_6712: f64 = f64::NAN;
        let mut c1_6713: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6714: Arr<f64> = <Arr<f64>>::u();
        u_6712 = S_6707.G_.r().get(9);
        c1_6713 = self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0]));
        c2_6714 = self.f_C_1(&Arr::of(vec![176.0, 192.0, 234.0]));
        i_6708 = 0;;
        'l1: while (i_6708 < 110) {
            'c1: {
                r_6709 = S_6707.hp_.r().get(i_6708);;
                if (r_6709[2] > u_6712) {
                    break 'c1;
                }
                x_6710 = r_6709[0];;
                if ((i_6708 % 2) != 0) {
                    if ((x_6710 > 33.0) && (x_6710 < 82.0)) {
                        y_6711 = ((i64f(m::round(self.f_deck_934_1(x_6710))) - 1) as f64);;
                        if (m::abs((x_6710 - 57.0)) < 9.0) {
                            break 'c1;
                        }
                    } else {
                        y_6711 = ((45 + (if ((i_6708 % 4) == 1) { 0 } else { 1 })) as f64);;
                    }
                } else {
                    y_6711 = (l_g_TOPY_5768.getf(x_6710) - 1.0);;
                    if (((y_6711 < 16.0) || (m::abs((l_g_TOPY_5768.getf((x_6710 + 1.0)) - l_g_TOPY_5768.getf(x_6710))) > 1.0)) || ((x_6710 > 48.0) && (x_6710 < 67.0))) {
                        break 'c1;
                    }
                }
                self.f_pd2_648_8(x_6710, y_6711, 5, &c1_6713, 1);
                self.f_pd2_648_8((x_6710 + 1.0), y_6711, 5, &c2_6714, 1);
            }
            i_6708 = i_6708 + 1;
        }
    }

    fn f_F_DRIP_1028(&self, S_6715: &R<S8>, M_6716: &R<S30>, dt_6717: f64, a_6718: f64, hi_6719: &Arr<f64>) {
        let mut i_6720: i64 = 0;
        let mut u_6721: f64 = f64::NAN;
        let mut x_6722: f64 = f64::NAN;
        let mut y_6723: f64 = f64::NAN;
        let mut y1_6724: i64 = 0;
        let mut p_6725: R<S43> = <R<S43>>::u();
        let mut v_6726: i64 = 0;
        let mut u_2_9431: f64 = f64::NAN;
        let mut u_3_9432: i64 = 0;
        i_6720 = 0;;
        'l1: while (i_6720 <= 8) {
            p_6725 = (if (i_6720 < 8) { self.g_SPR_5775.dg(self.g_LN_5778.at(i_6720)._3_.get()) } else { <R<S43>>::u() });;
            v_6726 = 0;;
            'l2: while (v_6726 < (if (i_6720 == 8) { 3 } else { 1 })) {
                u_6721 = ((((S_6715.T_.get() * 0.62) + ((i_6720 as f64) * 0.37)) + ((v_6726 as f64) * 0.31)) % 1.0);;
                x_6722 = (if (i_6720 < 8) { S_6715.lx_.r().get(i_6720) } else { ((S_6715.cx__.get() + 5.0) + ((v_6726 * 5) as f64)) });;
                y_6723 = (if (i_6720 < 8) { (S_6715.ly_.r().get(i_6720) + p_6725.h_.get()) } else { (S_6715.cy__.get() + 11.0) });;
                y1_6724 = (if ((i_6720 < 8) && (self.g_LN_5778.at(i_6720)._0_.get() < 0.0)) { 46 } else { (55 + (((i_6720 * 3) + (v_6726 * 2)) % 5)) });;
                if (u_6721 < 0.35) {
                    self.f_pd2_648_2(x_6722, (y_6723 - 1.0), 99, &hi_6719, ((a_6718 * u_6721) * 2.8));
                } else {
                    u_2_9431 = ((u_6721 - 0.35) / 0.65);;
                    y_6723 = (y_6723 + ((70.0 * u_2_9431) * u_2_9431));;
                    if (y_6723 < (y1_6724 as f64)) {
                        self.f_pd2_648_2(x_6722, y_6723, 99, &hi_6719, a_6718);
                        self.f_pd2_648_2(x_6722, (y_6723 - 1.0), 99, &hi_6719, (a_6718 * 0.5));
                    } else {
                        if (y1_6724 > 49) {
                            u_3_9432 = i64f(m::floor(((y_6723 - (y1_6724 as f64)) / 5.0)));;
                            if (u_3_9432 < 5) {
                                self.f_wpx_1007_2(&M_6716, ((x_6722 - 1.0) - (u_3_9432 as f64)), y1_6724, &hi_6719, (a_6718 * (1.0 - ((u_3_9432 as f64) / 6.0))));
                                self.f_wpx_1007_2(&M_6716, ((x_6722 + 1.0) + (u_3_9432 as f64)), y1_6724, &hi_6719, (a_6718 * (1.0 - ((u_3_9432 as f64) / 6.0))));
                            }
                        }
                    }
                }
                v_6726 = v_6726 + 1;
            }
            i_6720 = i_6720 + 1;
        }
    }

    fn f_F_GUT_1029(&self, S_6727: &R<S8>, dt_6728: f64, a_6729: f64, hi_6730: &Arr<f64>) {
        let mut s_6731: [f64; 4] = <[f64; 4]>::u();
        let mut n_6732: i64 = 0;
        let mut y_6733: f64 = f64::NAN;
        let mut x_6734: f64 = f64::NAN;
        let mut u_6735: f64 = f64::NAN;
        let mut T_6736: f64 = f64::NAN;
        let mut y1_6737: f64 = f64::NAN;
        T_6736 = S_6727.T_.get();
        n_6732 = 0;;
        'l1: while (n_6732 < 8) {
            s_6731 = self.g_SPT_5902.get(n_6732);;
            y1_6737 = { let t0 = s_6731[3]; if tr(t0) { t0 } else { ((self.f_lvl_954(&S_6727) + 1) as f64) } };;
            y_6733 = s_6731[1];;
            'l2: while (y_6733 < y1_6737) {
                'c2: {
                    u_6735 = (((((y_6733 - (T_6736 * 52.0)) + ((n_6732 * 7) as f64)) % 11.0) + 11.0) % 11.0);;
                    if (u_6735 > ((7.0 * a_6729) + 1.0)) {
                        break 'c2;
                    }
                    x_6734 = (s_6731[0] + (s_6731[2] * (i64f(m::round(m::sqrt(((y_6733 - s_6731[1]) / 5.0)))) as f64)));;
                    self.f_pd2_648_2(x_6734, y_6733, 99, &hi_6730, 0.9);
                    if (u_6735 < 4.0) {
                        self.f_pd2_648_2((x_6734 + 1.0), y_6733, 99, &hi_6730, 0.5);
                    }
                }
                y_6733 = y_6733 + 1.0;
            }
            if (self.f_rU_134() < ((dt_6728 * 9.0) * a_6729)) {
                let _ = S_6727.sp2_.get().push({ let t1: f64 = (s_6731[0] + (s_6731[2] * m::sqrt(((y1_6737 - s_6731[1]) / 5.0)))); let t2: f64 = (y1_6737 - 1.0); let t3: f64 = self.f_rR_135_0((-12), 12); let t4: f64 = self.f_rR_135_0((-22), (-8)); let t5: f64 = 1e-7; R::new(S26 { x_: Cell::new(t1), y_: Cell::new(t2), vx_: Cell::new(t3), vy_: Cell::new(t4), t_: Cell::new(t5), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
            }
            n_6732 = n_6732 + 1;
        }
    }

    fn f_F_SCRAP_1031(&self, S_6747: &R<S8>, dt_6748: f64) {
        let mut a_6749: f64 = f64::NAN;
        let mut i_6750: i64 = 0;
        let mut q_6751: R<S27> = <R<S27>>::u();
        let mut y_6752: f64 = f64::NAN;
        let mut c_6753: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_9450: bool = false;
        a_6749 = m::max(S_6747.P_.r().get(5), (0.8 * S_6747.P_.r().get(4)));
        if (((a_6749 > 0.1) && (self.f_rU_134() < ((dt_6748 * (0.7 + (2.6 * self.f_GU_945(&S_6747, 8.0)))) * a_6749))) && (S_6747.lf2_.r().len() < 13)) {
            let _ = S_6747.lf2_.get().push({ let t0: f64 = self.f_rR_135_0((-4), 30); let t1: f64 = self.f_rR_135_0(24, 46); let t2: f64 = self.f_rR_135_0(0, 5); let t3: f64 = self.f_rR_135_1(0.85, 1.35); let t4: f64 = (i64f(m::floor((self.f_rU_134() * 4.0))) as f64); R::new(S27 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), s_: Cell::new(t3), c_: Cell::new(t4) }) });
        }
        i_6750 = (S_6747.lf2_.r().len() - 1);;
        'l1: while (i_6750 >= 0) {
            'c1: {
                q_6751 = S_6747.lf2_.r().get(i_6750);;
                {  let t5 = q_6751.t_.get(); let t6 = (t5 + dt_6748); q_6751.t_.set(t6);  };
                {  let t7 = q_6751.x_.get(); let t8 = (t7 + (((dt_6748 * 25.0) * q_6751.s_.get()) * (0.75 + (0.35 * m::sin((q_6751.t_.get() * 1.3)))))); q_6751.x_.set(t8);  };
                y_6752 = ((q_6751.y_.get() + (5.0 * m::sin(((q_6751.t_.get() * 1.5) * q_6751.s_.get())))) - (m::max(0.0, (q_6751.x_.get() - 20.0)) * 0.06));;
                if (q_6751.x_.get() > 130.0) {
                    let _ = S_6747.lf2_.r().splice((i_6750 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_2_9450 = (m::sin((q_6751.t_.get() * 4.0)) > 0.0);;
                c_6753 = (Arr::<[f64; 3]>::of(vec![[255.0, 108.0, 132.0], [255.0, 216.0, 96.0], [255.0, 244.0, 228.0], [255.0, 156.0, 92.0]])).getf(q_6751.c_.get());;
                self.f_pd2_648_7(q_6751.x_.get(), y_6752, 99, c_6753, 1);
                self.f_pd2_648_6((q_6751.x_.get() + 1.0), (y_6752 - ((if a_2_9450 { 1 } else { 0 }) as f64)), 99, c_6753, 0.85);
            }
            i_6750 = i_6750 - 1;
        }
    }

    fn f_F_ICE_1030(&self, S_6738: &R<S8>, a_6739: f64, hi_6740: &Arr<f64>) {
        let mut i_6741: i64 = 0;
        let mut j_6742: i64 = 0;
        let mut q_6743: i64 = 0;
        let mut u_6744: f64 = f64::NAN;
        let mut p_6745: [f64; 2] = <[f64; 2]>::u();
        let mut n_6746: i64 = 0;
        let mut i_2_9442: i64 = 0;
        let mut q_3_9445: i64 = 0;
        let mut j_3_9447: i64 = 0;
        i_6741 = 0;;
        'l1: while (i_6741 < self.g_ICX_5904.len()) {
            'c1: {
                p_6745 = self.g_ICX_5904.get(i_6741);;
                q_6743 = i64f(m::round((a_6739 * (2.0 + (2.6 * self.f_hsh_84_0(((i_6741 as f64) * 3.3)))))));;
                j_6742 = 0;;
                'l2: while (j_6742 < q_6743) {
                    self.f_pd2_648_5(p_6745[0], (p_6745[1] + (j_6742 as f64)), 4.2, (if (j_6742 < (q_6743 - 1)) { [244.0, 250.0, 255.0] } else { [200.0, 224.0, 255.0] }), 0.92);
                    j_6742 = j_6742 + 1;
                }
                if (S_6738.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_6744 = (((S_6738.T_.get() * 0.7) + ((i_6741 as f64) * 0.37)) % 1.0);;
                if (u_6744 < 0.5) {
                    self.f_pd2_648_2(p_6745[0], ((p_6745[1] + (q_6743 as f64)) + ((u_6744 * u_6744) * 40.0)), 5, &hi_6740, 0.8);
                }
            }
            i_6741 = i_6741 + 1;
        }
        if (S_6738.G_.r().get(10) > 0.2) {
            n_6746 = 0;;
            'l3: while (n_6746 < 2) {
                i_2_9442 = 0;;
                'l4: while (i_2_9442 < 6) {
                    self.f_STRP_947_0(&S_6738, n_6746, (if (n_6746 != 0) { (0.05 + ((i_2_9442 as f64) * 0.17)) } else { vg(&([0.03, 0.24, 0.46, 0.68, 0.71, 0.96]), i_2_9442) }));
                    q_3_9445 = i64f(m::round((S_6738.G_.r().get(10) * (1.0 + (2.4 * self.f_hsh_84_0((((i_2_9442 as f64) * 2.1) + (n_6746 as f64))))))));;
                    j_3_9447 = 1;;
                    'l5: while (j_3_9447 <= q_3_9445) {
                        self.f_pd2_648_5(S_6738.px_.get(), (S_6738.py_.get() + (j_3_9447 as f64)), 4.5, [232.0, 244.0, 255.0], 0.95);
                        j_3_9447 = j_3_9447 + 1;
                    }
                    i_2_9442 = i_2_9442 + 1;
                }
                n_6746 = n_6746 + 1;
            }
        }
    }

    fn f_FALL_1033(&self, k_6766: &R<S12>, S_6767: &R<S8>, M_6768: &R<S30>, dk_6769: f64, hi_6770: &Arr<f64>) {
        let mut P_6771: Arr<f64> = <Arr<f64>>::u();
        let mut G_6772: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6773: f64 = f64::NAN;
        let mut am_6774: f64 = f64::NAN;
        let mut sl_6775: f64 = f64::NAN;
        let mut shc_6776: Arr<f64> = <Arr<f64>>::u();
        let mut len_6777: i64 = 0;
        let mut u_6778: f64 = f64::NAN;
        let mut c_6779: f64 = f64::NAN;
        let mut u_2_9459: f64 = f64::NAN;
        let mut u_4_9461: f64 = f64::NAN;
        let mut u_5_9462: f64 = f64::NAN;
        let mut c_2_9463: f64 = f64::NAN;
        let mut am_2_9465: f64 = f64::NAN;
        P_6771 = S_6767.P_.get();
        G_6772 = S_6767.G_.get();
        dt_6773 = k_6766.dt_.get();
        sl_6775 = (((P_6771.get(4) * 0.8) + (P_6771.get(10) * 0.25)) + 0.06);
        shc_6776 = self.f_C_1(&(if (dk_6769 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6777 = i64f(m::round(((3.0 + (4.0 * P_6771.get(8))) + P_6771.get(4))));
        self.f_F_SPL_1024(&S_6767, dt_6773, &hi_6770);
        if (P_6771.get(4) > 0.1) {
            u_6778 = (S_6767.T_.get() % 5.1);;
            c_6779 = (self.f_smooth01_150_2(u_6778, 0, 0.45) * (1.0 - self.f_smooth01_150_0(u_6778, 0.7, 1.7)));;
            self.f_PLUME_1025(28, 48, &Arr::<f64>::of(vec![2.0, 5.0, 4.0, 8.0, 11.0, 7.0, 12.0, 8.0, 5.0]), (c_6779 * P_6771.get(4)), 0.9, 0.12);
            u_2_9459 = ((S_6767.T_.get() + 2.4) % 6.7);;
            c_2_9463 = (self.f_smooth01_150_2(u_2_9459, 0, 0.45) * (1.0 - self.f_smooth01_150_0(u_2_9459, 0.7, 1.6)));;
            self.f_PLUME_1025(82, 48, &Arr::<f64>::of(vec![3.0, 7.0, 5.0, 11.0, 14.0, 9.0, 5.0, 2.0]), (c_2_9463 * P_6771.get(4)), 0.88, 0.1);
        }
        if false {
            return;
        }
        am_6774 = ((((P_6771.get(2) * 0.5) + P_6771.get(8)) + (P_6771.get(4) * 0.85)) + (P_6771.get(10) * 0.24));;
        S_6767.rnf_.set((if (am_6774 >= 0.01) { 3.0 } else { m::max(0.0, (S_6767.rnf_.get() - dt_6773)) }));;
        if (S_6767.rnf_.get() > 0.0) {
            self.f_F_RAIN_1021(&k_6766, &S_6767, sl_6775, am_6774, len_6777, &hi_6770, &shc_6776);
        }
        self.f_F_RING_1022(&S_6767, &M_6768, dt_6773, &hi_6770);
        am_2_9465 = (P_6771.get(3) + (P_6771.get(10) * 0.3));;
        S_6767.snf_.set((if (am_2_9465 >= 0.01) { 18.0 } else { m::max(0.0, (S_6767.snf_.get() - dt_6773)) }));;
        if (S_6767.snf_.get() > 0.0) {
            self.f_F_SNOW_1023(&k_6766, &S_6767, am_2_9465);
        }
        S_6767.hlf_.set((if (P_6771.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6767.hlf_.get() - dt_6773)) }));;
        if (S_6767.hlf_.get() > 0.0) {
            self.f_HAIL_1026(&S_6767, &M_6768, dt_6773, dk_6769, &hi_6770);
        }
        if (G_6772.get(9) > 0.01) {
            self.f_H_LIE_1027(&S_6767);
        }
        u_4_9461 = (((P_6771.get(2) + (0.8 * P_6771.get(8))) + (0.7 * P_6771.get(10))) + (0.7 * m::max(0.0, (((G_6772.get(2) + G_6772.get(8)) - P_6771.get(2)) - P_6771.get(8)))));;
        if (u_4_9461 > 0.05) {
            self.f_F_DRIP_1028(&S_6767, &M_6768, dt_6773, m::min(1.0, u_4_9461), &hi_6770);
        }
        if (P_6771.get(8) > 0.05) {
            self.f_F_GUT_1029(&S_6767, dt_6773, P_6771.get(8), &hi_6770);
        }
        self.f_F_SCRAP_1031(&S_6767, dt_6773);
        u_5_9462 = m::max(G_6772.get(10), (0.6 * G_6772.get(3)));;
        if (u_5_9462 > 0.1) {
            self.f_F_ICE_1030(&S_6767, u_5_9462, &hi_6770);
        }
    }

    fn f_POST_1036(&self, k_6793: &R<S12>, S_6794: &R<S8>, M_6795: &R<S30>) {
        let mut Q_6796: Arr<f64> = <Arr<f64>>::u();
        let mut P_6797: Arr<f64> = <Arr<f64>>::u();
        let mut G_6798: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6799: [f64; 3] = <[f64; 3]>::u();
        let mut T_6800: f64 = f64::NAN;
        let mut dt_6801: f64 = f64::NAN;
        let mut a_6802: f64 = f64::NAN;
        let mut u_6803: f64 = f64::NAN;
        let mut c_6804: Arr<f64> = <Arr<f64>>::u();
        let mut q_6805: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6806: f64 = f64::NAN;
        let mut wn_6807: f64 = f64::NAN;
        let mut w1_6808: f64 = f64::NAN;
        let mut off_6809: bool = false;
        let mut dc_6810: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6811: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6812: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6813: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9470: f64 = f64::NAN;
        let mut a_3_9471: f64 = f64::NAN;
        let mut a_4_9472: f64 = f64::NAN;
        let mut c_2_9473: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9474: f64 = f64::NAN;
        let mut u_3_9475: f64 = f64::NAN;
        let mut u_4_9476: f64 = f64::NAN;
        Q_6796 = S_6794.W_.get();
        P_6797 = S_6794.P_.get();
        G_6798 = S_6794.G_.get();
        w3_6799 = k_6793.w3_.get();
        T_6800 = S_6794.T_.get();
        dt_6801 = k_6793.dt_.get();
        dk_6806 = (1.0 - w3_6799[0]);
        wn_6807 = w3_6799[2];
        w1_6808 = w3_6799[1];
        off_6809 = false;
        hi_6813 = self.f_C_1(&(if (dk_6806 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        self.g_EDGE_4117.set(self.g_EDGE__5814.get());;
        if !self.g_SKYM_5817.get().some() {
            self.f_TABLES_965(&M_6795);
        }
        dc_6810 = self.f_MIX3_924(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6814: f64 = a0_; let mut h_6815: f64 = a1_;         return (if (h_6815 == 1.0) { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6814))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35) } else { (if (h_6815 == 2.0) { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6814))).at(2).d[1].get(), &Arr::of(vec![255.0, 246.0, 224.0]), (if (i_6814 == 7.0) { 0.3 } else { 0.8 })) } else { w_.f_C_1(&Arr::of(vec![255.0, 253.0, 238.0])) }) });
 } }); FnV::of(r_) }, &S_6794, w3_6799);;
        hc_6811 = self.f_SCOL_925(Sym(105), &S_6794, w3_6799);;
        sky_6812 = self.f_SCOL_925(Sym(117), &S_6794, w3_6799);;
        {  let t0 = self.f_SCOL_925(Sym(109), &S_6794, w3_6799); S_6794.kc_.set(t0); };
        S_6794.ka_.set((((0.02 + (0.3 * w1_6808)) + (0.4 * wn_6807)) + ((((((0.12 * P_6797.get(2)) + (0.2 * P_6797.get(8))) + (0.26 * P_6797.get(4))) + (0.08 * P_6797.get(1))) + (0.16 * P_6797.get(10))) * w3_6799[0])));;
        a_6802 = ((((Q_6796.get(0) + (Q_6796.get(6) * 0.7)) + (Q_6796.get(5) * 0.8)) + (Q_6796.get(11) * 0.4)) * self.f_smooth01_150_1(wn_6807, 0.5, 1));;
        if (a_6802 > 0.03) {
            self.f_STARS_988(&S_6794, a_6802);
        }
        if (w1_6808 > 0.02) {
            self.f_L_LOW_976(&self.f_mix3_931(&hc_6811, &sky_6812, 0.3), (w1_6808 * (0.34 + (0.16 * S_6794.dsc_.r().get(4)))), 57, 46, 60, 21);
        }
        if (wn_6807 > 0.02) {
            self.f_L_LOW_976(&self.f_mix3_931(&hc_6811, &sky_6812, 0.25), (wn_6807 * ((0.3 * (1.0 - S_6794.dsc_.r().get(4))) + 0.16)), 60, 46, 70, 14);
        }
        self.g_S_DAY_5827.set(w3_6799[0]);;
        self.f_FRONT_990(&S_6794, &M_6795, w3_6799, T_6800, dt_6801);
        if ((S_6794.dsc_.r().get(1) < 50.0) && (S_6794.dsc_.r().get(1) > -9.0)) {
            self.f_L_DISC_977_0(S_6794.dsc_.r().get(0), S_6794.dsc_.r().get(1), (4.6 + (0.6 * w1_6808)), &dc_6810, &hc_6811, (S_6794.dsc_.r().get(2) * S_6794.dfa_.get()));
        }
        if (S_6794.dsc_.r().get(3) < 50.0) {
            self.f_L_DISC_977_1(80, S_6794.dsc_.r().get(3), 5, &dc_6810, &hc_6811, (S_6794.dsc_.r().get(2) * S_6794.dfa_.get()));
        }
        c_6804 = self.f_MIX3_924(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6816: f64 = a0_; let mut h_6817: f64 = a1_;         return (if (h_6817 == 0.0) { Arr::<f64>::of(vec![250.0, 252.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6816))).atf(h_6817).d[0].get(), (if (h_6817 == 1.0) { 0.34 } else { 0.4 })) });
 } }); FnV::of(r_) }, &S_6794, w3_6799);;
        q_6805 = Arr::<f64>::of(vec![(c_6804.get(0) * 0.85), (c_6804.get(1) * 0.89), (c_6804.get(2) * 0.98)]);;
        S_6794.snc_.set(c_6804.clone());;
        S_6794.snc2_.set(q_6805.clone());;
        u_6803 = self.f_smooth01_150_0(S_6794.sno_.get(), 0.1, 0.95);;
        if (u_6803 > 0.01) {
            self.f_L_SNOWG_981(&c_6804, &q_6805, u_6803);
            self.f_L_CAP_974(&c_6804, u_6803);
        }
        self.f_ROOFW_1006(&S_6794, &M_6795, dt_6801, &Arr::<Arr<f64>>::of(vec![c_6804.clone(), q_6805.clone()]), &hi_6813);
        if (Q_6796.get(6) > 0.02) {
            self.f_L_SHADE_983(&S_6794, (Q_6796.get(6) * (((0.32 * w3_6799[0]) + (0.16 * w1_6808)) + (0.2 * wn_6807))));
        }
        if (P_6797.get(1) > 0.02) {
            self.f_L_SWEEP_984(&S_6794, &hc_6811, (P_6797.get(1) * (((0.3 * w3_6799[0]) + (0.24 * w1_6808)) + (0.16 * wn_6807))));
        }
        a_2_9470 = (((((Q_6796.get(0) + Q_6796.get(5)) + (Q_6796.get(6) * 0.9)) + (Q_6796.get(3) * 0.4)) + (Q_6796.get(9) * 0.5)) + (Q_6796.get(1) * 0.2));;
        u_2_9474 = ((a_2_9470 * (((w1_6808 * 0.5) + (wn_6807 * 0.3)) + (w3_6799[0] * 0.06))) + (Q_6796.get(11) * (0.2 + (0.24 * w1_6808))));;
        if (u_2_9474 > 0.02) {
            self.f_L_RIM_975(&dc_6810, m::min(0.8, u_2_9474));
        }
        if !off_6809 {
            self.f_FLASH_992(&S_6794, &M_6795, dt_6801, &Q_6796, w1_6808);
        }
        self.f_RAINBOW_987(&S_6794, w3_6799, dt_6801);
        self.f_LAMPSET_994(&S_6794, dt_6801);
        a_3_9471 = ((((Q_6796.get(0) + Q_6796.get(5)) + (Q_6796.get(6) * 0.7)) + (Q_6796.get(9) * 0.5)) * w3_6799[0]);;
        self.f_L_IN_972(((((0.2 + (0.8 * S_6794.wsum_.get())) * m::min(1.0, (S_6794.wsum_.get() * 2.0))) * (0.08 + (0.68 * dk_6806))) * (1.0 - (0.3 * Q_6796.get(7)))));
        c_2_9473 = self.f_MIX3_924(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6818: f64 = a0_; let mut h_6819: f64 = a1_;         return (if tr(h_6819) { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6818))).atf(h_6819).d[1].get(), &(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6818))).atf(h_6819).d[2].get(), 0.45) } else { w_.f_mix_4(&(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6818))).at(0).d[1].get(), &(w_.g_SC_5742.dg(w_.g_WXN_4055.getf(i_6818))).at(0).d[2].get(), (if (i_6818 == 7.0) { 0.8 } else { 0.3 })) });
 } }); FnV::of(r_) }, &S_6794, w3_6799);;
        self.f_CSMOKE_1032(&S_6794, &c_2_9473, 0.8);
        if (Q_6796.get(7) > 0.02) {
            self.f_L_FOG_989(&self.f_PCOL_927(Sym(143), &S_6794, w3_6799), Q_6796.get(7), T_6800);
            self.f_L_PATCH_978((if (w1_6808 > 0.5) { 57 } else { 80 }), (if (w1_6808 > 0.5) { 40 } else { 14 }), &dc_6810, (Q_6796.get(7) * (((w3_6799[0] * 0.75) + (w1_6808 * 0.6)) + (wn_6807 * 0.4))));
        }
        if (dk_6806 > 0.05) {
            self.f_L_TOWN_1005(&S_6794, &M_6795, (dk_6806 * (1.0 - (0.5 * Q_6796.get(7)))));
        }
        self.f_WINDOWS_1004(&S_6794, &M_6795, dt_6801, dk_6806);
        if (a_3_9471 > 0.05) {
            self.f_GLINT_980(&S_6794, &M_6795, a_3_9471);
        }
        self.f_CAPS_1034(&S_6794, dt_6801);
        self.f_LIGHTS_1000(&S_6794, &M_6795, w3_6799, dk_6806, &self.f_mix3_931(&S_6794.snc_.get(), &self.g_WHT_5830, 0.55));
        u_3_9475 = (((G_6798.get(2) + G_6798.get(8)) + (0.7 * G_6798.get(10))) + (0.5 * G_6798.get(4)));;
        if (u_3_9475 > 0.05) {
            self.f_QUAYW_1035(&S_6794, &M_6795, &sky_6812, m::min(1.0, u_3_9475), dk_6806);
        }
        self.f_CANAL_1010(&S_6794, &M_6795, T_6800, dk_6806, &c_2_9473, &hi_6813);
        self.f_GLOSS_1012(&S_6794, &M_6795, T_6800, w3_6799, dk_6806, &dc_6810, &hi_6813);
        self.f_FLOATS_1016(&S_6794, &M_6795, dt_6801, dk_6806, w3_6799, T_6800, &hi_6813);
        u_4_9476 = (S_6794.lt_.r().get((8 + 1)) * (0.95 + (0.05 * m::sin((T_6800 * 0.8)))));;
        if (u_4_9476 > 0.04) {
            self.f_warm_652_0((S_6794.lox_.get() + 11.0), (S_6794.loy_.get() + 5.0), 21, ((0.4 * u_4_9476) * (0.25 + (0.75 * dk_6806))), &Arr::of(vec![255.0, 124.0, 112.0]));
        }
        self.f_LOTLIT_999(&S_6794, &M_6795, &S_6794.kc_.get(), S_6794.ka_.get(), u_4_9476, (((S_6794.dsc_.r().get(4) * w3_6799[0]) * 0.8) * ((1.0 - P_6797.get(6)) + (P_6797.get(6) * self.f_SUNV_982(&S_6794, 91.0, 56)))), m::max(G_6798.get(3), (0.4 * G_6798.get(10))), &S_6794.snc_.get());
        if (tr(S_6794.boy_.get()) && (vgf(&self.g_LON_5747.atf(S_6794.wi_.get()), S_6794.H_.get()) > 0.0)) {
            a_4_9472 = (self.f_smooth01_150_3(S_6794.swp_.get(), 15, 30) * (0.3 + (0.7 * dk_6806)));;
            self.f_fx3_932(20.0, (S_6794.boy_.get() - 3.0), 255.0, 222.0, 130.0, a_4_9472);
            self.f_fx3_932(21.0, (S_6794.boy_.get() - 3.0), 255.0, 200.0, 110.0, a_4_9472);
            self.f_fx3_932(20.0, (S_6794.boy_.get() - 2.0), 255.0, 190.0, 100.0, a_4_9472);
            self.f_fx3_932(21.0, (S_6794.boy_.get() - 2.0), 255.0, 180.0, 90.0, a_4_9472);
            self.f_warm_652_2(21, (S_6794.boy_.get() - 2.0), 8, (0.25 * a_4_9472), &Arr::of(vec![255.0, 152.0, 56.0]));
        }
        self.f_FALL_1033(&k_6793, &S_6794, &M_6795, dk_6806, &hi_6813);
    }

    fn f_anon_1069(&self, k_6922: &R<S12>, S_6923: &R<S8>, M_6924: &R<S30>) {
        self.f_POST_1036(&k_6922, &S_6923, &M_6924);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6978: i64 = 0;
        let mut y_2_6979: i64 = 0;
        let mut c_2_6980: Arr<f64> = <Arr<f64>>::u();
        x_2_6978 = x_367;;
        y_2_6979 = y_368;;
        if (((((x_2_6978 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6978 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6979 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6979 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6980 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6979 * 128) + x_2_6978) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6980.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6980.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6980.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6980.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6980.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6980.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4206: f64, y_4207: f64, m_4208: f64, col_4209: &Arr<f64>, a_4210: f64) {
        let mut x_2_8327: i64 = 0;
        let mut y_2_8328: i64 = 0;
        x_2_8327 = i64f(m::floor(x_4206));;
        y_2_8328 = i64f(m::floor(y_4207));;
        if (((((x_2_8327 >= 0) && (y_2_8328 >= 0)) && (x_2_8327 < 128)) && (y_2_8328 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8327, y_2_8328)) as f64) == m_4208)) {
            self.f_px_20_0(x_2_8327, y_2_8328, &col_4209, a_4210);
        }
    }

    fn f_splashes_647(&self, k_4439: &R<S12>, S_4440: &R<S8>, M_4441: &R<S30>, def_4442: &R<S19>) {
        let mut L_4443: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4444: i64 = 0;
        let mut q_4445: Arr<f64> = <Arr<f64>>::u();
        let mut a_4446: f64 = f64::NAN;
        let mut r_4447: f64 = f64::NAN;
        let mut t_4448: i64 = 0;
        let mut q_3_8433: R<S20> = <R<S20>>::u();
        let mut r_2_8435: i64 = 0;
        L_4443 = def_4442.spl_.get();
        if (!L_4443.clone().some() || (S_4440.wr_.get() < 0.03)) {
            S_4440.sp_.r().set_len(0.0);
            return;
        }
        S_4440.sa2_.set(({ let t0 = S_4440.sa2_.get(); if tr(t0) { t0 } else { 0.0 } } + ((k_4439.dt_.get() * (15.0 + (9.0 * S_4440.st_.get()))) * S_4440.wr_.get())));;
        'l1: while (S_4440.sa2_.get() > 1.0) {
            {  let t1 = S_4440.sa2_.get(); let n_ = t1 - 1.0; S_4440.sa2_.set(n_);  };
            q_4445 = L_4443.clone().get(i64f(m::floor(((self.f_rU_134() * (L_4443.len() as f64)) * 0.999))));;
            let _ = S_4440.sp_.get().push({ let t2: f64 = self.f_rR_135_1(q_4445.get(0), q_4445.get(1)); let t3: f64 = self.f_rR_135_1(q_4445.get(2), q_4445.get(3)); let t4: f64 = q_4445.get(4); let t5: f64 = 0.0; R::new(S20 { x_: Cell::new(t2), y_: Cell::new(t3), w_: Cell::new(t4), a_: Cell::new(t5) }) });
        }
        i_4444 = (S_4440.sp_.r().len() - 1);;
        'l2: while (i_4444 >= 0) {
            'c2: {
                q_3_8433 = S_4440.sp_.r().get(i_4444);;
                {  let t6 = q_3_8433.a_.get(); let t7 = (t6 + k_4439.dt_.get()); q_3_8433.a_.set(t7);  };
                if (q_3_8433.a_.get() > 0.85) {
                    let _ = S_4440.sp_.r().splice((i_4444 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4446 = (1.0 - (q_3_8433.a_.get() / 0.85));;
                if tr(q_3_8433.w_.get()) {
                    r_4447 = (1.0 + (q_3_8433.a_.get() * 6.0));;
                    t_4448 = 0;
                    'l3: while (t_4448 < 14) {
                        self.f_pm_625((q_3_8433.x_.get() + (m::cos((((t_4448 as f64) * 6.283185307179586) / 14.0)) * r_4447)), (q_3_8433.y_.get() + ((m::sin((((t_4448 as f64) * 6.283185307179586) / 14.0)) * r_4447) * 0.38)), M_4441.d[84].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4446 * 0.85));
                        t_4448 = t_4448 + 1;
                    }
                } else {
                    r_2_8435 = i64f(m::round((q_3_8433.a_.get() * 4.0)));;
                    self.f_pd2_648_6(((q_3_8433.x_.get() - 1.0) - (r_2_8435 as f64)), ((q_3_8433.y_.get() - 2.0) + ((if (r_2_8435 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4446 * 0.9));
                    self.f_pd2_648_6(((q_3_8433.x_.get() + 1.0) + (r_2_8435 as f64)), ((q_3_8433.y_.get() - 2.0) + ((if (r_2_8435 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4446 * 0.9));
                    self.f_pd2_648_6(q_3_8433.x_.get(), (q_3_8433.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4446 * 0.8));
                }
            }
            i_4444 = i_4444 - 1;
        }
    }

    fn f_rainStrips_645(&self, k_4408: &R<S12>, S_4409: &R<S8>, wn_4410: f64, mx_4411: f64) {
        let mut st_4412: f64 = f64::NAN;
        let mut sl_4413: f64 = f64::NAN;
        let mut dx_4414: f64 = f64::NAN;
        let mut i_4415: i64 = 0;
        let mut j_4416: i64 = 0;
        let mut l_4417: i64 = 0;
        let mut x_4418: f64 = f64::NAN;
        let mut y_4419: f64 = f64::NAN;
        let mut u_4420: f64 = f64::NAN;
        let mut L_4421: i64 = 0;
        let mut near_4422: bool = false;
        let mut P_4423: i64 = 0;
        let mut sp_4424: f64 = f64::NAN;
        let mut dl_4425: f64 = f64::NAN;
        let mut a_4426: f64 = f64::NAN;
        let mut hi_4427: Arr<f64> = <Arr<f64>>::u();
        let mut sh_4428: Arr<f64> = <Arr<f64>>::u();
        let mut q_4429: i64 = 0;
        let mut hi_2_8419: Arr<f64> = <Arr<f64>>::u();
        if (S_4409.wr_.get() < 0.03) {
            return;
        }
        st_4412 = S_4409.st_.get();
        sl_4413 = (0.12 + (k_4408.wf_.get() * 0.62));
        dx_4414 = 7.2;
        {  let t0 = S_4409.rf_.get(); let t1 = (t0 + (k_4408.dt_.get() * (46.0 + (20.0 * st_4412)))); S_4409.rf_.set(t1);  };
        l_4417 = 0;;
        'l1: while (l_4417 < 2) {
            near_4422 = (l_4417 == 1);;
            L_4421 = (if near_4422 { 5 } else { 4 });;
            P_4423 = (if near_4422 { 23 } else { 17 });
            sp_4424 = (if near_4422 { 1.0 } else { 0.72 });
            dl_4425 = (if near_4422 { 99.0 } else { (mx_4411 * 0.62) });
            a_4426 = (S_4409.wr_.get() * (if near_4422 { 0.8 } else { 0.5 }));
            hi_4427 = (if (wn_4410 > 0.5) { (if near_4422 { Arr::of(vec![207.0, 224.0, 255.0]) } else { Arr::of(vec![142.0, 166.0, 220.0]) }) } else { (if near_4422 { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![234.0, 242.0, 255.0]) }) });
            sh_4428 = self.f_C_1(&(if (wn_4410 > 0.5) { Arr::of(vec![20.0, 28.0, 68.0]) } else { Arr::of(vec![60.0, 86.0, 136.0]) }));
            hi_2_8419 = self.f_C_1(&hi_4427);;
            i_4415 = (-8);;
            'l2: while (i_4415 < 26) {
                j_4416 = 0;;
                'l3: while (j_4416 < 5) {
                    'c3: {
                        u_4420 = (((((S_4409.rf_.get() * sp_4424) + ((j_4416 * P_4423) as f64)) + ((self.f_hsh_84_0((((i_4415 as f64) * 3.7) + ((l_4417 * 9) as f64))) * (P_4423 as f64)) * 0.4)) + ((i_4415 as f64) * 6.1)) % ((P_4423 * 5) as f64));;
                        y_4419 = (u_4420 - 8.0);;
                        if (y_4419 > 66.0) {
                            break 'c3;
                        }
                        x_4418 = ((((i_4415 as f64) * dx_4414) + ((l_4417 * 3) as f64)) + (y_4419 * sl_4413));;
                        if ((y_4419 < 9.0) && near_4422) {
                            break 'c3;
                        }
                        q_4429 = 0;
                        'l4: while (q_4429 < L_4421) {
                            self.f_pd2_648_4(((x_4418 - (sl_4413 * (q_4429 as f64))) + 1.0), (y_4419 - (q_4429 as f64)), dl_4425, &sh_4428, (a_4426 * 0.38));
                            self.f_pd2_648_4((x_4418 - (sl_4413 * (q_4429 as f64))), (y_4419 - (q_4429 as f64)), dl_4425, &hi_2_8419, (a_4426 * (if (q_4429 == (L_4421 - 1)) { 0.6 } else { 1.0 })));
                            q_4429 = q_4429 + 1;
                        }
                    }
                    j_4416 = j_4416 + 1;
                }
                i_4415 = i_4415 + 1;
            }
            l_4417 = l_4417 + 1;
        }
    }

    fn f_flakes_646(&self, k_4430: &R<S12>, S_4431: &R<S8>, mx_4432: f64) {
        let mut n_4433: i64 = 0;
        let mut i_4434: i64 = 0;
        let mut q_4435: R<S21> = <R<S21>>::u();
        let mut x_4436: f64 = f64::NAN;
        let mut dl_4437: f64 = f64::NAN;
        let mut a_4438: f64 = f64::NAN;
        if (S_4431.sn_.get() < 0.03) {
            return;
        }
        n_4433 = 74;
        'l1: while (S_4431.fk_.r().len() < n_4433) {
            let _ = S_4431.fk_.get().push({ let t0: f64 = self.f_rR_135_0((-10), 138); let t1: f64 = self.f_rR_135_0((-6), 66); let t2: f64 = self.f_rU_134(); let t3: f64 = self.f_rR_135_0(0, 6); R::new(S21 { x_: Cell::new(t0), y_: Cell::new(t1), d_: Cell::new(t2), ph_: Cell::new(t3) }) });
        }
        i_4434 = 0;;
        'l2: while (i_4434 < n_4433) {
            q_4435 = S_4431.fk_.r().get(i_4434);;
            {  let t4 = q_4435.y_.get(); let t5 = (t4 + ((5.0 + (q_4435.d_.get() * 6.0)) * k_4430.dt_.get())); q_4435.y_.set(t5);  };
            {  let t6 = q_4435.x_.get(); let t7 = (t6 + ((k_4430.wf_.get() * 14.0) * k_4430.dt_.get())); q_4435.x_.set(t7);  };
            if (q_4435.y_.get() > 66.0) {
                q_4435.y_.set(-3.0);;
                {  let t8 = self.f_rR_135_0((-14), 134); q_4435.x_.set(t8); };
            }
            if (q_4435.x_.get() > 134.0) {
                {  let t9 = q_4435.x_.get(); let t10 = (t9 - 146.0); q_4435.x_.set(t10);  };
            }
            x_4436 = (q_4435.x_.get() + (m::sin(((S_4431.T_.get() * 0.9) + q_4435.ph_.get())) * 2.4));
            dl_4437 = (if (q_4435.d_.get() > 0.45) { 99.0 } else { (mx_4432 * 0.6) });
            a_4438 = S_4431.sn_.get();
            self.f_pd2_648_5(x_4436, q_4435.y_.get(), dl_4437, [255.0, 255.0, 255.0], a_4438);
            if (q_4435.d_.get() > 0.45) {
                self.f_pd2_648_5((x_4436 + 1.0), q_4435.y_.get(), dl_4437, [255.0, 255.0, 255.0], a_4438);
                self.f_pd2_648_5(x_4436, (q_4435.y_.get() + 1.0), dl_4437, [242.0, 246.0, 255.0], a_4438);
                self.f_pd2_648_5((x_4436 + 1.0), (q_4435.y_.get() + 1.0), dl_4437, [212.0, 222.0, 240.0], a_4438);
            }
            i_4434 = i_4434 + 1;
        }
    }

    fn f_frame_1042(&self, c_6846: &R<S9>, o_6847: &R<S0>) {
        let l_g_PQ9_6839 = self.g_PQ9_6839.sl();
        let l_g_PK9_6838 = self.g_PK9_6838.sl();
        let l_g_LUT_6829 = self.g_LUT_6829.sl();
        let l_g_RIM_6830 = self.g_RIM_6830.sl();
        let l_g_SNO_6831 = self.g_SNO_6831.sl();
        let l_g_NC_6834 = self.g_NC_6834.sl();
        let l_g_GM_6836 = self.g_GM_6836.sl();
        let l_g_D_6824 = self.g_D_6824.sl();
        let l_g_EM_6832 = self.g_EM_6832.sl();
        let l_g_DN_6825 = self.g_DN_6825.sl();
        let l_g_NS_6833 = self.g_NS_6833.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6848: R<S12> = <R<S12>>::u();
        let mut x0_6849: Sym = Sym(0);
        let mut S_6850: R<S8> = <R<S8>>::u();
        let mut dt_6851: f64 = f64::NAN;
        let mut x_6852: i64 = 0;
        let mut y_6853: i64 = 0;
        let mut i_6854: i64 = 0;
        let mut j_6855: i64 = 0;
        let mut e1_6856: f64 = f64::NAN;
        let mut wd_6857: f64 = f64::NAN;
        let mut wn_6858: f64 = f64::NAN;
        let mut w3_6859: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6860: f64 = f64::NAN;
        let mut wi_6861: i64 = 0;
        let mut G_6862: R<S13> = <R<S13>>::u();
        let mut gc_6863: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6864: f64 = f64::NAN;
        let mut vg_6865: f64 = f64::NAN;
        let mut back_6866: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6867: f64 = f64::NAN;
        let mut wr_6868: f64 = f64::NAN;
        let mut st_6869: f64 = f64::NAN;
        let mut sno_6870: f64 = f64::NAN;
        let mut wash_6871: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6872: f64 = f64::NAN;
        let mut fl_6873: f64 = f64::NAN;
        let mut pa_6874: bool = false;
        let mut ph_6875: i64 = 0;
        let mut ck_6876: bool = false;
        let mut q_6877: R<S14> = <R<S14>>::u();
        let mut op_6878: R<S15> = <R<S15>>::u();
        let mut col_6879: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6880: f64 = f64::NAN;
        let mut resp_6881: f64 = f64::NAN;
        let mut g1_6882: f64 = f64::NAN;
        let mut u_6883: f64 = f64::NAN;
        let mut v_6884: f64 = f64::NAN;
        let mut a_6885: f64 = f64::NAN;
        let mut p_6886: i64 = 0;
        let mut rm_6887: f64 = f64::NAN;
        let mut sn_6888: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6889: f64 = f64::NAN;
        let mut gy_6890: f64 = f64::NAN;
        let mut key_6891: i64 = 0;
        let mut ss_6892: f64 = f64::NAN;
        let mut ez_6893: f64 = f64::NAN;
        let mut eg_6894: f64 = f64::NAN;
        let mut s0b_6895: f64 = f64::NAN;
        let mut rk_6896: f64 = f64::NAN;
        let mut tr_6897: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6898: f64 = f64::NAN;
        let mut s1_6899: f64 = f64::NAN;
        let mut s2_6900: f64 = f64::NAN;
        let mut sa_6901: f64 = f64::NAN;
        let mut Z_6902: Ta<u8> = <Ta<u8>>::u();
        let mut m_6903: i64 = 0;
        let mut d_6904: f64 = f64::NAN;
        let mut s_6905: f64 = f64::NAN;
        let mut r_6906: f64 = f64::NAN;
        let mut g_6907: f64 = f64::NAN;
        let mut b_6908: f64 = f64::NAN;
        let mut u1_6909: f64 = f64::NAN;
        let mut l1_6910: f64 = f64::NAN;
        let mut o_2_9477: i64 = 0;
        let mut x0_3_9479: f64 = f64::NAN;
        let mut i_2_9480: i64 = 0;
        let mut i_3_9481: i64 = 0;
        let mut i_4_9482: i64 = 0;
        let mut i_5_9483: i64 = 0;
        let mut i_6_9484: i64 = 0;
        let mut i_7_9485: f64 = f64::NAN;
        let mut i_8_9486: i64 = 0;
        let mut i_9_9487: i64 = 0;
        let mut i_10_9488: i64 = 0;
        let mut i_11_9489: i64 = 0;
        let mut wash_2_9490: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9493: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9494: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9495: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9501: f64 = f64::NAN;
        let mut j_4_9502: i64 = 0;
        let mut p_3_9507: i64 = 0;
        let mut p_4_9508: f64 = f64::NAN;
        let mut p_5_9509: f64 = f64::NAN;
        let mut x_3_9511: i64 = 0;
        let mut x_4_9512: i64 = 0;
        let mut x_5_9513: i64 = 0;
        let mut y_3_9517: i64 = 0;
        let mut y_4_9518: i64 = 0;
        let mut s_3_9527: f64 = f64::NAN;
        let mut s_4_9528: i64 = 0;
        k_6848 = self.f_wk_88(&c_6846, &o_6847);
        if (self.g_def_6820.pal_.get().some() && o_6847.page_.get().some()) {
            x0_6849 = o_6847.page_.get();;
            k_6848.storm_.set((x0_6849 == Sym(134)));;
            k_6848.snow_.set((x0_6849 == Sym(135)));;
            k_6848.rain_.set((((((x0_6849 == Sym(133)) || (x0_6849 == Sym(134))) || (x0_6849 == Sym(137))) || (x0_6849 == Sym(138))) || (x0_6849 == Sym(139))));;
        }
        S_6850 = c_6846.st_.r().pc_.get();
        dt_6851 = k_6848.dt_.get();
        self.g_DD_4030.set(self.g_D_6824.clone());;
        if !S_6850.clone().some() {
            S_6850 = { let t0 = c_6846.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6848.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6848.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6848.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6848.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6848.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6848.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_6820.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), Ld_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), sno_: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), mo_: Cell::new(f64::NAN), run_: Cell::new(f64::NAN), bz_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), T_: Cell::new(t9), sag_: JC::new(<Arr<f64>>::u()), an_: JC::new(<Ta<f64>>::u()), av_: JC::new(<Ta<f64>>::u()), by_: JC::new(<Ta<f64>>::u()), bv_: JC::new(<Ta<f64>>::u()), cph_: Cell::new(f64::NAN), camp_: Cell::new(f64::NAN), dsc_: JC::new(<Arr<f64>>::u()), rbh_: Cell::new(f64::NAN), W_: JC::new(<Arr<f64>>::u()), L_: JC::new(<Arr<R<S22>>>::u()), py_: Cell::new(f64::NAN), px_: Cell::new(f64::NAN), lx_: JC::new(<Ta<f64>>::u()), ly_: JC::new(<Ta<f64>>::u()), cx__: Cell::new(f64::NAN), cy__: Cell::new(f64::NAN), boy_: Cell::new(f64::NAN), loy_: Cell::new(f64::NAN), lox_: Cell::new(f64::NAN), k0_: JC::new(<R<S12>>::u()), rn_: JC::new(<Arr<R<S23>>>::u()), fk2_: JC::new(<Arr<R<S24>>>::u()), hs_: JC::new(<Arr<R<S25>>>::u()), sp2_: JC::new(<Arr<R<S26>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S27>>>::u()), wl_: JC::new(<Arr<f64>>::u()), rs_: JC::new(<Arr<R<S28>>>::u()), ls_: JC::new(<Arr<f64>>::u()), lt_: JC::new(<Ta<f64>>::u()), cap_: JC::new(<Ta<f64>>::u()), ct_: JC::new(<Ta<f64>>::u()), stt_: Cell::new(f64::NAN), swp_: Cell::new(f64::NAN), swo_: Cell::new(f64::NAN), fpos_: Cell::new(f64::NAN), fon_: Cell::new(f64::NAN), wsum_: Cell::new(f64::NAN), kc_: JC::new(<Arr<f64>>::u()), ka_: Cell::new(f64::NAN), snc_: JC::new(<Arr<f64>>::u()), snc2_: JC::new(<Arr<f64>>::u()), lm_: Cell::new(f64::NAN), fz_: Cell::new(f64::NAN), wv_: Cell::new(t12), dr_: Cell::new(t10), cl_: Cell::new(t5), wr_: Cell::new(t7), sn_: Cell::new(t8), st_: Cell::new(t6), bo_: Cell::new(t14), bt_: Cell::new(t15), bg_: Cell::new(t16), hz_: Cell::new(t13), lf_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), fsh_: Cell::new(f64::NAN), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), wet_: Cell::new(false), rnf_: Cell::new(f64::NAN), snf_: Cell::new(f64::NAN), hlf_: Cell::new(f64::NAN), sfr_: JC::new(<R<S29>>::u()), dfa_: Cell::new(f64::NAN), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cx_: Cell::new(t11), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S30>>::u()), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6850.base_.get());;
            S_6850.k0_.set(k_6848.clone());;
            S_6850.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6850.page_.set(o_6847.page_.get());;
            S_6850.wy_.set((o_6847.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6848, &S_6850) as f64); S_6850.wi_.set(t23); };
            S_6850.W_.r().setf(S_6850.wi_.get(), 1.0);;
            {  let t24 = S_6850.W_.r().slice(f64::NAN, f64::NAN); S_6850.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6848.el_.get(); S_6850.e3_.set(t26); t26 }; S_6850.e2_.set(t25); };
            self.f_BUILD_935(&self.g_M_6823);
            if self.g_def_6820.init_.get().some() {
                self.f_anon_1043(&S_6850);
            }
        }
        e1_6856 = (1.0 - m::exp(((-dt_6851) * (if self.g_def_6820.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6850.T_.get(); let t28 = (t27 + dt_6851); S_6850.T_.set(t28);  };
        {  let t29 = S_6850.dr_.get(); let t30 = (t29 + (dt_6851 * (0.8 + (k_6848.wf_.get() * 9.0)))); S_6850.dr_.set(t30);  };
        {  let t31 = S_6850.wv_.get(); let t32 = (t31 + (dt_6851 * (1.6 + (k_6848.wf_.get() * 5.0)))); S_6850.wv_.set(t32);  };
        {  let t33 = S_6850.cx_.get(); let t34 = (t33 + (dt_6851 * (2.6 + (k_6848.wf_.get() * 9.0)))); S_6850.cx_.set(t34);  };
        {  let t35 = S_6850.la_.get(); let t36 = (t35 + ((((if (k_6848.lights_.get() || k_6848.rain_.get()) { 1 } else { 0 }) as f64) - S_6850.la_.get()) * e1_6856)); S_6850.la_.set(t36);  };
        {  let t37 = S_6850.wr_.get(); let t38 = (t37 + ((((if k_6848.rain_.get() { 1 } else { 0 }) as f64) - S_6850.wr_.get()) * e1_6856)); S_6850.wr_.set(t38);  };
        {  let t39 = S_6850.sn_.get(); let t40 = (t39 + ((((if k_6848.snow_.get() { 1 } else { 0 }) as f64) - S_6850.sn_.get()) * e1_6856)); S_6850.sn_.set(t40);  };
        {  let t41 = S_6850.cl_.get(); let t42 = (t41 + ((((if k_6848.cloudy_.get() { 1 } else { 0 }) as f64) - S_6850.cl_.get()) * e1_6856)); S_6850.cl_.set(t42);  };
        {  let t43 = S_6850.st_.get(); let t44 = (t43 + ((((if k_6848.storm_.get() { 1 } else { 0 }) as f64) - S_6850.st_.get()) * e1_6856)); S_6850.st_.set(t44);  };
        {  let t45 = S_6850.hz_.get(); let t46 = (t45 + ((k_6848.haze_.get() - S_6850.hz_.get()) * e1_6856)); S_6850.hz_.set(t46);  };
        if self.g_def_6820.pal_.get().some() {
            x0_3_9479 = (1.0 - m::exp(((-dt_6851) * 0.42)));;
            {  let t47 = S_6850.e3_.get(); let t48 = (t47 + ((k_6848.el_.get() - S_6850.e3_.get()) * x0_3_9479)); S_6850.e3_.set(t48);  };
            {  let t49 = S_6850.e2_.get(); let t50 = (t49 + ((S_6850.e3_.get() - S_6850.e2_.get()) * x0_3_9479)); S_6850.e2_.set(t50);  };
            k_6848.el_.set(S_6850.e2_.get());;
        }
        wd_6857 = self.f_clamp_2_0(((k_6848.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6858 = self.f_clamp_2_0(((0.12 - k_6848.el_.get()) / 0.5), 0, 1);
        w3_6859 = [wd_6857, ((1.0 - wd_6857) - wn_6858), wn_6858];
        {  let t51 = S_6850.bt_.get(); let t52 = (t51 + dt_6851); S_6850.bt_.set(t52);  };
        if (S_6850.bt_.get() > S_6850.bg_.get()) {
            S_6850.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6850.bg_.set(t53); };
            {  let t54 = S_6850.bi_.get(); let n_ = t54 + 1.0; S_6850.bi_.set(n_);  };
            S_6850.bp_.set(({ let t56 = self.g_def_6820.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6850.bi_.get() % (({ let t55 = self.g_def_6820.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6850.st_.get() * self.f_smooth01_150_0(S_6850.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150_0(S_6850.bt_.get(), 2.4, 4.2))); S_6850.bo_.set(t57); };
        ew_6860 = (1.0 - m::exp(((-dt_6851) * 0.55)));
        S_6850.page_.set(o_6847.page_.get());;
        if (o_6847.wind_.get() >= 20.0) {
            S_6850.wy_.set(true);;
        } else {
            if (o_6847.wind_.get() < 16.0) {
                S_6850.wy_.set(false);;
            }
        }
        wi_6861 = i64f({  let t58 = (self.f_wxi_638(&k_6848, &S_6850) as f64); S_6850.wi_.set(t58); t58 });;
        i_6854 = 0;;
        'l1: while (i_6854 < 12) {
            { let t59 = S_6850.W1_.get(); let t60 = i_6854; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6854 == wi_6861) { 1 } else { 0 }) as f64) - S_6850.W1_.r().get(i_6854)) * ew_6860)); t59.set(t60, t62);  };
            { let t63 = S_6850.W_.get(); let t64 = i_6854; let t65 = t63.get(t64); let t66 = (t65 + ((S_6850.W1_.r().get(i_6854) - S_6850.W_.r().get(i_6854)) * ew_6860)); t63.set(t64, t66);  };
            i_6854 = i_6854 + 1;
        }
        k_6848.w3_.set(w3_6859);;
        S_6850.k_.set(k_6848.clone());;
        S_6850.M_.set(self.g_M_6823.clone());;
        k_6848.la_.set(S_6850.la_.get());;
        G_6862 = (if self.g_def_6820.gl_.get().some() { self.f_glowOf_640(&self.g_def_6820.gl_.get(), &S_6850.W_.get(), w3_6859) } else { self.g_def_6820.glow_.get() });
        gc_6863 = self.f_m3_628(&G_6862.c_.get(), w3_6859);
        gsr_6864 = self.f_n3_629(&G_6862.s_.get(), w3_6859);
        vg_6865 = self.f_n3_629(&{ let t67 = G_6862.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6859);
        back_6866 = self.f_m3_628(&{ let t68 = (self.g_def_6820.mats_.r().dg(self.g_names_6821.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6859);
        cl_6867 = S_6850.cl_.get();
        wr_6868 = S_6850.wr_.get();
        st_6869 = S_6850.st_.get();
        sno_6870 = S_6850.sn_.get();
        wash_6871 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_6820.wo_.get(); if t70.some() { t70 } else { self.g_def_6820.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_6820.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6868) + (0.4 * st_6869))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6870 * 0.45));
        nt_6872 = self.f_clamp_2_0((wn_6858 + (w3_6859[1] * 0.35)), 0, 1);
        if tr(self.g_def_6820.wk_.get()) {
            wash_6871 = self.f_mix_4(&wash_6871, &self.g_def_6820.wo_.get(), (self.g_def_6820.wk_.get() * (1.0 - (sno_6870 * 0.6))));;
        }
        wash_2_9490 = self.f_mix_4(&wash_6871, &self.f_mix_4(&{ let t72 = self.g_def_6820.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6868) + (0.2 * st_6869))), nt_6872);;
        S_6850.fz_.set(({ let t73 = S_6850.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6848.fl_.get() - { let t74 = S_6850.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6851) * 2.6))))));;
        fl_6873 = (S_6850.fz_.get() * 0.42);
        pa_6874 = (!self.g_def_6820.pal_.get().some() || !(self.g_pkS_6840.get().same(&S_6850.clone())));
        ph_6875 = 0;
        ck_6876 = pa_6874;
        if !pa_6874 {
            self.g_pkH_6841.set(((self.g_pkH_6841.get() + 1) % 4));;
            ph_6875 = self.g_pkH_6841.get();;
        }
        if self.g_def_6820.pal_.get().some() {
            i_2_9480 = 0;;
            'l2: while (i_2_9480 < 12) {
                l_g_PQ9_6839.seti(i_2_9480, i64f(m::round((S_6850.W_.r().get(i_2_9480) * 500.0))));;
                i_2_9480 = i_2_9480 + 1;
            }
            i_3_9481 = 0;;
            'l3: while (i_3_9481 < 3) {
                l_g_PQ9_6839.seti((12 + i_3_9481), i64f(m::round((vg(&w3_6859, i_3_9481) * 500.0))));;
                i_3_9481 = i_3_9481 + 1;
            }
            l_g_PQ9_6839.seti(15, i64f(m::round((S_6850.hz_.get() * 500.0))));;
            l_g_PQ9_6839.seti(16, i64f(m::round((S_6850.la_.get() * 500.0))));;
            l_g_PQ9_6839.seti(17, i64f(m::round((S_6850.wr_.get() * 500.0))));;
            l_g_PQ9_6839.seti(18, i64f(m::round(({ let t75 = S_6850.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6874 {
                i_4_9482 = 0;;
                'l4: while (i_4_9482 < 19) {
                    if !same(l_g_PK9_6838.get(((ph_6875 * 19) + i_4_9482)), l_g_PQ9_6839.get(i_4_9482)) {
                        ck_6876 = true;;
                    }
                    i_4_9482 = i_4_9482 + 1;
                }
            }
            if ck_6876 {
                i_5_9483 = 0;;
                'l5: while (i_5_9483 < 76) {
                    if (pa_6874 || (i64f(m::floor(((i_5_9483 as f64) / 19.0))) == ph_6875)) {
                        l_g_PK9_6838.set(i_5_9483, l_g_PQ9_6839.get((i_5_9483 % 19)));;
                    }
                    i_5_9483 = i_5_9483 + 1;
                }
            }
        }
        if ck_6876 {
            self.g_pkS_6840.set(S_6850.clone());; i_6_9484 = ph_6875;;
            'l6: while (i_6_9484 < 81) {
                q_6877 = self.g_def_6820.mats_.r().dg(self.g_names_6821.get(i_6_9484));
                op_6878 = { let t76 = q_6877._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6879 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6877._1_.get(), q_6877._2_.get(), q_6877._3_.get()]), w3_6859);
                dd_6880 = (1.0 - (q_6877._0_.get() / 5.6));
                resp_6881 = (if (op_6878.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6880) * dd_6880)) } else { op_6878.g_.get() });
                if self.g_def_6820.pal_.get().some() {
                    col_6879 = self.f_palOf_639(&self.g_def_6820.pal_.get(), self.g_names_6821.get(i_6_9484), &q_6877, &S_6850.W_.get(), w3_6859);;
                }
                if op_6878.lm_.get().some() {
                    col_6879 = self.f_mix_4(&col_6879, &self.f_m3_628(&op_6878.lm_.get(), w3_6859), S_6850.lm_.get());;
                }
                if op_6878.off_.get().some() {
                    col_6879 = self.f_mix_4(&self.f_m3_628(&op_6878.off_.get(), w3_6859), &col_6879, S_6850.la_.get());;
                }
                if tr(op_6878.bank_.get()) {
                    col_2_9493 = self.f_mix_4(&col_6879, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6870 * (0.42 - (0.27 * wn_6858))));;
                    col_6879 = self.f_mix_4(&self.f_scl_5(&col_2_9493, ((1.0 - (0.13 * wr_6868)) - (0.17 * st_6869))), &wash_2_9490, 0.12);;
                } else {
                    if tr(op_6878.blt_.get()) {
                        col_6879 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6879, m::min(1.0, (S_6850.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6878.e_.get()) && !self.g_def_6820.pal_.get().some()) {
                            col_3_9494 = self.f_mix_4(&col_6879, &wash_2_9490, m::min(0.85, (cl_6867 * (((((0.34 + (0.13 * wr_6868)) + (0.09 * st_6869)) * ({ let t77 = self.g_def_6820.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_6820.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6880))) * (if (op_6878.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_9484 != 0) { 0.0 } else { 0.3 })))));;
                            col_6879 = self.f_scl_5(&col_3_9494, (1.0 - ((((0.05 * cl_6867) + (0.09 * wr_6868)) + (0.12 * st_6869)) * (if (op_6878.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9495 = self.f_mix_4(&col_6879, &back_6866, (if tr(op_6878.e_.get()) { 0.0 } else { ((S_6850.hz_.get() * 0.55) * (if (i_6_9484 != 0) { (0.35 + (0.65 * dd_6880)) } else { 0.0 })) }));;
                if ((fl_6873 > 0.004) && !self.g_def_6820.pal_.get().some()) {
                    col_4_9495 = self.f_mix_4(&col_4_9495, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6873 * (0.15 + (0.85 * dd_6880))));;
                }
                g1_6882 = ((gsr_6864 * resp_6881) * (if self.g_def_6820.pal_.get().some() { (if (i_6_9484 != 0) { ((1.0 - (0.75 * w3_6859[1])) - (0.45 * w3_6859[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6867)) - (0.1 * st_6869)) }));
                j_6855 = 0;;
                'l7: while (j_6855 < 32) {
                    u_6883 = ((j_6855 as f64) / ((32 - 1) as f64));
                    v_6884 = (if (tr(op_6878.e_.get()) || tr(op_6878.ns_.get())) { 1.0 } else { (vg_6865 + ((1.0 - vg_6865) * m::min(1.0, (u_6883 * 1.6)))) });
                    a_6885 = (((g1_6882 * u_6883) * u_6883) * (3.0 - (2.0 * u_6883)));
                    p_6886 = (((i_6_9484 * 32) + j_6855) * 3);
                    x_6852 = 0;;
                    'l8: while (x_6852 < 3) {
                        l_g_LUT_6829.set((p_6886 + x_6852), (((col_4_9495.get(x_6852) * v_6884) * (1.0 - a_6885)) + (gc_6863.get(x_6852) * a_6885)));;
                        x_6852 = x_6852 + 1;
                    }
                    j_6855 = j_6855 + 1;
                }
                rm_6887 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6859) * (1.0 - (0.3 * wr_6868)));
                sn_6888 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9495, (0.12 + (0.42 * wn_6858)));
                x_3_9511 = 0;;
                'l9: while (x_3_9511 < 3) {
                    l_g_RIM_6830.set(((i_6_9484 * 3) + x_3_9511), ((if (x_3_9511 == 0) { 255.0 } else { ((gc_6863.get(x_3_9511) * 0.5) + 127.0) }) * rm_6887));;
                    l_g_SNO_6831.set(((i_6_9484 * 3) + x_3_9511), sn_6888.get(x_3_9511));;
                    x_3_9511 = x_3_9511 + 1;
                }
                if tr(op_6878.nr_.get()) {
                    l_g_RIM_6830.seti((i_6_9484 * 3), (-1));;
                }
                if tr(op_6878.nc_.get()) {
                    l_g_NC_6834.seti(i_6_9484, 1);;
                }
                i_6_9484 = (i_6_9484 + (if pa_6874 { 1 } else { 4 }));;
            }
        }
        gx_6889 = G_6862.x_.get();
        gy_6890 = G_6862.y_.get();
        key_6891 = ((((i64f(m::round((gx_6889 * 4.0))) * 8192) + i64f(m::round((gy_6890 * 4.0)))) * 8192) + i64f(m::round(G_6862.r_.get())));
        if ((key_6891 as f64) != self.g_gkey_6837.get()) {
            self.g_gkey_6837.set((key_6891 as f64));;
            y_6853 = 0;;
            'l10: while (y_6853 < 64) {
                x_4_9512 = 0;;
                'l11: while (x_4_9512 < 128) {
                    i_7_9485 = (((x_4_9512 as f64) - gx_6889) / G_6862.r_.get());;
                    j_3_9501 = (((y_6853 as f64) - gy_6890) / (G_6862.r_.get() * { let t79 = G_6862.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6836.seti(((y_6853 * 128) + x_4_9512), (if (((i_7_9485 * i_7_9485) + (j_3_9501 * j_3_9501)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_9485 * i_7_9485) + (j_3_9501 * j_3_9501)))) * ((32 - 1) as f64)))) }));;
                    x_4_9512 = x_4_9512 + 1;
                }
                y_6853 = y_6853 + 1;
            }
        }
        self.g_B_4029.set(S_6850.buf_.get());;
        self.g_B_4029.r().put(&S_6850.base_.r(), f64::NAN);
        if !self.g_def_6820.noBank_.get() {
            self.f_bank_633(&k_6848, &S_6850, &self.g_M_6823, &self.g_def_6820);
        }
        if self.g_def_6820.dyn__.get().some() {
            self.f_anon_1068(&k_6848, &S_6850, &self.g_M_6823);
        }
        y_3_9517 = 0;;
        'l12: while (y_3_9517 < 64) {
            i_8_9486 = self.f_pI_615_0(0, y_3_9517);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_9486 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_9486 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_9486 - 3); let t82 = self.g_B_4029.r().geti(i_8_9486); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9487 = self.f_pI_615_0(127, y_3_9517);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9487 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9487 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9487 + 3); let t91 = self.g_B_4029.r().geti(i_9_9487); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9517 = y_3_9517 + 1;
        }
        j_4_9502 = 1;;
        'l13: while (j_4_9502 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_9502)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_9502)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_9502 = j_4_9502 + 1;
        }
        ss_6892 = self.f_n3_629(&(if self.g_def_6820.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6859);
        ez_6893 = 0.0;
        rk_6896 = 1.0;
        if (self.g_def_6820.pal_.get().some() && (w3_6859[0] < 0.999)) {
            i_10_9488 = 0;;
            'l14: while (i_10_9488 < 12) {
                ez_6893 = (ez_6893 + (S_6850.W_.r().get(i_10_9488) * ((self.g_EDGE_4117.r().at(i_10_9488)[0] * w3_6859[1]) + (self.g_EDGE_4117.r().at(i_10_9488)[1] * w3_6859[2]))));;
                i_10_9488 = i_10_9488 + 1;
            }
            rk_6896 = w3_6859[0];;
        }
        tr_6897 = { let t98 = self.g_def_6820.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6898 = (tr_6897[0] * ss_6892);
        s1_6899 = (tr_6897[1] * ss_6892);
        s2_6900 = (tr_6897[2] * ss_6892);
        sa_6901 = k_6848.sa_.get();
        Z_6902 = self.g_B_4029.get();
        y_4_9518 = 0;; o_2_9477 = 0;;
        'l15: while (y_4_9518 < 64) {
            x_5_9513 = 0;; i_11_9489 = self.f_pI_615_0(0, y_4_9518);;
            'l16: while (x_5_9513 < 128) {
                m_6903 = Z_6902.geti(i_11_9489);;
                d_6904 = l_g_D_6824.get(m_6903);;
                p_3_9507 = (((m_6903 * 32) + l_g_GM_6836.geti(((y_4_9518 * 128) + x_5_9513))) * 3);;
                r_6906 = l_g_LUT_6829.get(p_3_9507);;
                g_6907 = l_g_LUT_6829.get((p_3_9507 + 1));;
                b_6908 = l_g_LUT_6829.get((p_3_9507 + 2));;
                if !(l_g_EM_6832.geti(m_6903) != 0) {
                    u1_6909 = l_g_DN_6825.get(Z_6902.geti((i_11_9489 - 136)));;
                    l1_6910 = l_g_DN_6825.get(Z_6902.geti((i_11_9489 - 1)));;
                    if !(l_g_NS_6833.geti(m_6903) != 0) {
                        s_6905 = 0.0;;
                        if (u1_6909 > d_6904) {
                            s_6905 = 0.3;;
                        } else {
                            if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 + 136))) > d_6904) {
                                s_6905 = 0.26;;
                            } else {
                                if (l1_6910 > d_6904) {
                                    s_6905 = 0.26;;
                                } else {
                                    if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 + 1))) > d_6904) {
                                        s_6905 = 0.16;;
                                    } else {
                                        if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - (2 * 136)))) > d_6904) {
                                            s_6905 = 0.19;;
                                        } else {
                                            if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 + (2 * 136)))) > d_6904) {
                                                s_6905 = 0.16;;
                                            } else {
                                                if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - 2))) > d_6904) {
                                                    s_6905 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - (3 * 136)))) > d_6904) {
                                                        s_6905 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 + (3 * 136)))) > d_6904) {
                                                            s_6905 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - 3))) > d_6904) {
                                                                s_6905 = 0.06;;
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
                        if tr(s_6905) {
                            r_6906 = (r_6906 * (1.0 - (s_6905 * s0_6898)));;
                            g_6907 = (g_6907 * (1.0 - (s_6905 * s1_6899)));;
                            b_6908 = (b_6908 * (1.0 - (s_6905 * s2_6900)));;
                        }
                    }
                    if ((((ez_6893 > 0.02) && !(l_g_NS_6833.geti(m_6903) != 0)) && (d_6904 > 0.85)) && (l_g_RIM_6830.get((m_6903 * 3)) >= 0.0)) {
                        s_3_9527 = (d_6904 - 0.4);;
                        if ((u1_6909 < s_3_9527) || ((if ((x_5_9513 as f64) < gx_6889) { l_g_DN_6825.get(Z_6902.geti((i_11_9489 + 1))) } else { l1_6910 }) < s_3_9527)) {
                            eg_6894 = ((ez_6893 * (0.16 + (((1 * l_g_GM_6836.geti(((y_4_9518 * 128) + x_5_9513))) as f64) / ((32 - 1) as f64)))) * (if (u1_6909 < s_3_9527) { 1.0 } else { 0.8 }));;
                            if (eg_6894 > 0.9) {
                                eg_6894 = 0.9;;
                            }
                            r_6906 = (r_6906 + ((gc_6863.get(0) - r_6906) * eg_6894));;
                            g_6907 = (g_6907 + ((gc_6863.get(1) - g_6907) * eg_6894));;
                            b_6908 = (b_6908 + ((gc_6863.get(2) - b_6908) * eg_6894));;
                        }
                    }
                    s_4_9528 = (m_6903 * 3);;
                    if (l_g_RIM_6830.get(s_4_9528) >= 0.0) {
                        if (u1_6909 < d_6904) {
                            if (((sa_6901 > 0.05) && !(l_g_NS_6833.geti(m_6903) != 0)) && !(l_g_NC_6834.geti(m_6903) != 0)) {
                                r_6906 = (r_6906 + ((l_g_SNO_6831.get(s_4_9528) - r_6906) * sa_6901));;
                                g_6907 = (g_6907 + ((l_g_SNO_6831.get((s_4_9528 + 1)) - g_6907) * sa_6901));;
                                b_6908 = (b_6908 + ((l_g_SNO_6831.get((s_4_9528 + 2)) - b_6908) * sa_6901));;
                            } else {
                                r_6906 = (r_6906 + ((rk_6896 * l_g_RIM_6830.get(s_4_9528)) * (1.0 - (r_6906 / 255.0))));;
                                g_6907 = (g_6907 + ((rk_6896 * l_g_RIM_6830.get((s_4_9528 + 1))) * (1.0 - (g_6907 / 255.0))));;
                                b_6908 = (b_6908 + ((rk_6896 * l_g_RIM_6830.get((s_4_9528 + 2))) * (1.0 - (b_6908 / 255.0))));;
                            }
                        } else {
                            if (l1_6910 < d_6904) {
                                s0b_6895 = (0.5 * rk_6896);;
                                r_6906 = (r_6906 + ((l_g_RIM_6830.get(s_4_9528) * s0b_6895) * (1.0 - (r_6906 / 255.0))));;
                                g_6907 = (g_6907 + ((l_g_RIM_6830.get((s_4_9528 + 1)) * s0b_6895) * (1.0 - (g_6907 / 255.0))));;
                                b_6908 = (b_6908 + ((l_g_RIM_6830.get((s_4_9528 + 2)) * s0b_6895) * (1.0 - (b_6908 / 255.0))));;
                            } else {
                                if ((((sa_6901 > 0.4) && !(l_g_NS_6833.geti(m_6903) != 0)) && !(l_g_NC_6834.geti(m_6903) != 0)) && (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - (2 * 136)))) < d_6904)) {
                                    p_4_9508 = ((sa_6901 - 0.4) * 1.1);;
                                    r_6906 = (r_6906 + ((l_g_SNO_6831.get(s_4_9528) - r_6906) * p_4_9508));;
                                    g_6907 = (g_6907 + ((l_g_SNO_6831.get((s_4_9528 + 1)) - g_6907) * p_4_9508));;
                                    b_6908 = (b_6908 + ((l_g_SNO_6831.get((s_4_9528 + 2)) - b_6908) * p_4_9508));;
                                } else {
                                    if (((((sa_6901 > 0.7) && !(l_g_NS_6833.geti(m_6903) != 0)) && !(l_g_NC_6834.geti(m_6903) != 0)) && (d_6904 > 3.0)) && (l_g_DN_6825.get(Z_6902.geti((i_11_9489 - (3 * 136)))) < d_6904)) {
                                        p_5_9509 = 0.5;;
                                        r_6906 = (r_6906 + ((l_g_SNO_6831.get(s_4_9528) - r_6906) * p_5_9509));;
                                        g_6907 = (g_6907 + ((l_g_SNO_6831.get((s_4_9528 + 1)) - g_6907) * p_5_9509));;
                                        b_6908 = (b_6908 + ((l_g_SNO_6831.get((s_4_9528 + 2)) - b_6908) * p_5_9509));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_9477, r_6906);;
                l_g_fb_5.set((o_2_9477 + 1), g_6907);;
                l_g_fb_5.set((o_2_9477 + 2), b_6908);;
                x_5_9513 = x_5_9513 + 1; i_11_9489 = i_11_9489 + 1; o_2_9477 = (o_2_9477 + 3);;
            }
            y_4_9518 = y_4_9518 + 1;
        }
        if (!self.g_def_6820.noBank_.get() && (S_6850.bo_.get() > 0.05)) {
            self.f_warm_652_0((S_6850.bp_.get()[0] + 3.0), (S_6850.bp_.get()[1] + 17.0), 26, (0.24 * S_6850.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_6820.post_.get().some() {
            self.f_anon_1069(&k_6848, &S_6850, &self.g_M_6823);
        }
        if !self.g_def_6820.ownWx_.get() {
            self.f_splashes_647(&k_6848, &S_6850, &self.g_M_6823, &self.g_def_6820);
            self.f_rainStrips_645(&k_6848, &S_6850, wn_6858, 5.6);
            self.f_flakes_646(&k_6848, &S_6850, 5.6);
        }
    }

    fn f___frame_1074(&self, op_6931: f64, t_6932: f64, dt_6933: f64, tod_6934: Sym, wx_6935: Sym, wind_6936: f64, page_6937: Sym, haze_6938: f64, lights_6939: bool, k_6940: f64, tt_6941: f64, p_6942: f64) {
        let mut o_6943: R<S0> = <R<S0>>::u();
        let mut a_6944: R<S1> = <R<S1>>::u();
        let mut q_6945: R<S2> = <R<S2>>::u();
        let mut q_2_9545: R<S2> = <R<S2>>::u();
        let mut q_4_9547: R<S2> = <R<S2>>::u();
        let mut a_2_9548: R<S1> = <R<S1>>::u();
        let mut a_3_9549: R<S1> = <R<S1>>::u();
        let mut a_4_9550: R<S1> = <R<S1>>::u();
        if (op_6931 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6943 = R::new(S0 { tod_: Cell::new(tod_6934), wx_: Cell::new(wx_6935), wind_: Cell::new(wind_6936), haze_: Cell::new(haze_6938), lights_: Cell::new(lights_6939), future_: Cell::new(wx_6935), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6937) });
        self.g___c_308.t_.set(t_6932);;
        self.g___c_308.dt_.set(dt_6933);;
        if (op_6931 == 1.0) {
            q_6945 = self.f_evCtx_154(&o_6943, &self.g___c_308);;
            a_6944 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6940)), t0_: Cell::new(t_6932), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6941), skip_: Cell::new(false), q2_: Cell::new(f64::NAN) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6944.clone());;
            if (a_6944.d_.r().start_.get()).some() {
                self.call0((a_6944.d_.r().start_.get()), &a_6944.clone(), &q_6945.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6944.skip_.get());;
            self.g___dur_311.set(a_6944.dur_.get());;
            if a_6944.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6931 == 2.0) {
            a_2_9548 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9548.clone().some() {
                a_2_9548.tt_.set(tt_6941);;
                a_2_9548.p_.set(p_6942);;
                if (a_2_9548.d_.r().draw_.get()).some() {
                    q_2_9545 = self.f_evCtx_154(&o_6943, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9548.d_.r().draw_.get()), &a_2_9548.clone(), &q_2_9545.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6931 == 3.0) {
            a_3_9549 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9549.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9549.d_.r().end_.get()).some() {
                    q_4_9547 = self.f_evCtx_154(&o_6943, &self.g___c_308);;
                    self.call2((a_3_9549.d_.r().end_.get()), &a_3_9549.clone(), &q_4_9547.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9550 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9550.clone().some() {
            a_4_9550.tt_.set(tt_6941);;
            a_4_9550.p_.set(p_6942);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_1042(&self.g___c_308, &o_6943);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7375: i64 = 0;
        let mut y_2_7376: i64 = 0;
        x_2_7375 = x_1316;;
        y_2_7376 = y_1317;;
        if ((((x_2_7375 < 0) || (y_2_7376 < 0)) || (x_2_7375 >= 128)) || (y_2_7376 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7376 * 128) + x_2_7375)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7375, y_2_7376, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4211: f64, y_4212: f64, d_4213: f64, col_4214: &Arr<f64>, a_4215: f64) {
        let mut x_2_8329: i64 = 0;
        let mut y_2_8330: i64 = 0;
        x_2_8329 = i64f(m::floor(x_4211));;
        y_2_8330 = i64f(m::floor(y_4212));;
        if (((((x_2_8329 >= 0) && (y_2_8330 >= 0)) && (x_2_8329 < 128)) && (y_2_8330 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8329, y_2_8330))) < d_4213)) {
            self.f_ep_141(x_2_8329, y_2_8330, &col_4214, a_4215);
        }
    }

    fn f_burst_654(&self, e_4514: &R<S1>, cx_4515: f64, cy_4516: f64, R_4517: f64, cols_4518: &Arr<Arr<f64>>) {
        let mut p_4519: f64 = f64::NAN;
        let mut r_4520: f64 = f64::NAN;
        let mut a_4521: f64 = f64::NAN;
        let mut i_4522: i64 = 0;
        let mut j_4523: i64 = 0;
        let mut an_4524: f64 = f64::NAN;
        let mut rr_4525: f64 = f64::NAN;
        let mut x_4526: f64 = f64::NAN;
        let mut y_4527: f64 = f64::NAN;
        p_4519 = e_4514.q2_.get();
        r_4520 = (R_4517 * (1.0 - m::pow((1.0 - p_4519), 2.4)));
        a_4521 = ((0.9 * m::min(1.0, (p_4519 * 8.0))) * (1.0 - self.f_smooth01_150_1(p_4519, 0.45, 1)));
        j_4523 = 0;;
        'l1: while (j_4523 < 3) {
            i_4522 = 0;;
            'l2: while (i_4522 < (8 + (j_4523 * 4))) {
                an_4524 = ((((i_4522 as f64) / ((8 + (j_4523 * 4)) as f64)) * 6.283185307179586) + ((j_4523 as f64) * 0.3));
                rr_4525 = (r_4520 * (0.36 + ((j_4523 as f64) * 0.32)));
                x_4526 = (cx_4515 + (m::cos(an_4524) * rr_4525));
                y_4527 = ((cy_4516 + ((m::sin(an_4524) * rr_4525) * 0.92)) + ((p_4519 * p_4519) * 5.0));
                if (x_4526 < 94.0) {
                    self.f_pd_626(x_4526, y_4527, 1.2, &cols_4518.get(j_4523), a_4521);
                    self.f_pd_626((x_4526 + 1.0), y_4527, 1.2, &cols_4518.get(j_4523), (a_4521 * 0.8));
                    if (j_4523 != 0) {
                        self.f_pd_626((x_4526 - (m::cos(an_4524) * 2.0)), (y_4527 - (m::sin(an_4524) * 2.0)), 1.2, &cols_4518.get(j_4523), (a_4521 * 0.5));
                    }
                }
                i_4522 = i_4522 + 1;
            }
            j_4523 = j_4523 + 1;
        }
    }

    fn f_works2_655(&self, cols_4528: &Arr<Arr<Arr<f64>>>, spots_4529: &Arr<[f64; 4]>, e_4530: &R<S1>) {
        let mut i_4531: i64 = 0;
        let mut s_4532: [f64; 4] = <[f64; 4]>::u();
        let mut u_4533: f64 = f64::NAN;
        i_4531 = 0;
        'l1: while (i_4531 < spots_4529.len()) {
            s_4532 = spots_4529.get(i_4531);
            u_4533 = ((e_4530.p_.get() - s_4532[0]) / 0.4);
            if ((u_4533 > 0.0) && (u_4533 < 1.0)) {
                e_4530.q2_.set(u_4533);;
                self.f_burst_654(&e_4530, s_4532[1], s_4532[2], s_4532[3], &cols_4528.getf(((i_4531 as f64) % (cols_4528.len() as f64))));
            }
            i_4531 = i_4531 + 1;
        }
    }

    fn f_anon_1071(&self, e_6926: &R<S1>) {
        self.f_works2_655(&self.g_WKC_4072, &self.g_WKS_4073, &e_6926);
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1071 => { self.f_anon_1071(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_gs_624(&self, x_4203: f64, c_4204: i64, w_4205: i64) -> f64 {
        return m::exp((-(m::sq(((x_4203 - (c_4204 as f64)) / (w_4205 as f64))))));
    }

    fn f_anon_936(&self, x_5998: f64) -> f64 {
        return ((((((45.0 - (17.0 * m::exp((-(m::pow((m::abs((x_5998 - 31.0)) / 9.0), 1.5)))))) - (9.0 * self.f_gs_624(x_5998, 19, 8))) - (17.0 * self.f_gs_624(x_5998, 87, 7))) - (7.0 * self.f_gs_624(x_5998, 97, 9))) + (1.5 * self.f_gs_624(x_5998, 57, 14))) + (0.5 * self.f_torn_738((x_5998 * 0.5))));
    }

    fn f_anon_937(&self, x_5999: f64) -> f64 {
        return ((((46.0 - (6.0 * self.f_gs_624(x_5999, 40, 5))) - (4.0 * self.f_gs_624(x_5999, 30, 9))) - (7.0 * self.f_gs_624(x_5999, 78, 5))) - (5.0 * self.f_gs_624(x_5999, 96, 10)));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            936 => self.f_anon_936(a0_),
            937 => self.f_anon_937(a0_),
            _ => undef_fn(f_),
        }
    }
}
