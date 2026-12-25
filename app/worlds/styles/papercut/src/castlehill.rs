// Converted from the JS world "castlehill" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("castlehill.bin");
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
    W_: JC<Arr<f64>>,
    wi_: Cell<f64>,
    H_: Cell<f64>,
    Ld_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    Gd_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    sno_: Cell<f64>,
    sn__: Cell<f64>,
    wd_: Cell<f64>,
    bz_: Cell<f64>,
    bx_: Cell<f64>,
    T_: Cell<f64>,
    wv__: Cell<f64>,
    mo_: Cell<f64>,
    fl_: Cell<f64>,
    sg_: Cell<f64>,
    wx__: Cell<f64>,
    wam_: Cell<f64>,
    wa_: Cell<f64>,
    sht_: Cell<f64>,
    bl__: Cell<f64>,
    gst_: Cell<f64>,
    dsc_: JC<Arr<f64>>,
    mx__: Cell<f64>,
    bw__: Cell<f64>,
    sfr_: JC<R<S22>>,
    dfa_: Cell<f64>,
    rs_: JC<Arr<R<S23>>>,
    sp2_: JC<Arr<R<S24>>>,
    M_: JC<R<S25>>,
    fsh_: Cell<f64>,
    lf_: Cell<f64>,
    lfi_: Cell<f64>,
    lft_: Cell<f64>,
    wet_: Cell<bool>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    tl_: Cell<f64>,
    lamp_: Cell<f64>,
    wl_: JC<Arr<f64>>,
    rnf_: Cell<f64>,
    rn_: JC<Arr<R<S26>>>,
    rg_: JC<Arr<Arr<f64>>>,
    snf_: Cell<f64>,
    fk2_: JC<Arr<R<S27>>>,
    hlf_: Cell<f64>,
    hs_: JC<Arr<R<S28>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S29>>>,
    ba_: Cell<f64>,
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
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { W_: Ld::ld(r), wi_: Ld::ld(r), H_: Ld::ld(r), Ld_: Ld::ld(r), P_: Ld::ld(r), Gd_: Ld::ld(r), G_: Ld::ld(r), sno_: Ld::ld(r), sn__: Ld::ld(r), wd_: Ld::ld(r), bz_: Ld::ld(r), bx_: Ld::ld(r), T_: Ld::ld(r), wv__: Ld::ld(r), mo_: Ld::ld(r), fl_: Ld::ld(r), sg_: Ld::ld(r), wx__: Ld::ld(r), wam_: Ld::ld(r), wa_: Ld::ld(r), sht_: Ld::ld(r), bl__: Ld::ld(r), gst_: Ld::ld(r), dsc_: Ld::ld(r), mx__: Ld::ld(r), bw__: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), rs_: Ld::ld(r), sp2_: Ld::ld(r), M_: Ld::ld(r), fsh_: Ld::ld(r), lf_: Ld::ld(r), lfi_: Ld::ld(r), lft_: Ld::ld(r), wet_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), tl_: Ld::ld(r), lamp_: Ld::ld(r), wl_: Ld::ld(r), rnf_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), snf_: Ld::ld(r), fk2_: Ld::ld(r), hlf_: Ld::ld(r), hs_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), ba_: Ld::ld(r), k0_: Ld::ld(r), bg_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S51>>,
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
    mats_: JC<R<S33>>,
    pal_: JC<R<S34>>,
    gl_: JC<R<S31>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S52>>>,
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
    m_: JC<R<S48>>,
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
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 bnk bnl rod stn b3 b3l rd1 g1 g1l g2 g2l vir b2 b1 rd2 grf wn2 win lmg pas cl3 cl1 cl2 ov1 ov2 wat ice1 ice2 wf1 wf2 wf3 chn bel trk snb sns t1l t1 fw2 fw1 t1d rdh whs whr whp whh wtf bob bot boi rop shu vil rk rks rkl cav tw tws twt rf rfd rfl cp cps rv rvd arc ars kp kps kpt rvl gold bws bw r1 r1s r1l r2 r2s r2l quy brd brg pl2 por ghs gh ght grd grl lmp kwt kws kw kr krs krt chm cht fll flm pst th1 th2 th3 th4 th5 f1 f1l f1d f2 f2l f2d um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 128],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 128] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 146 => Some(5), 147 => Some(6), 148 => Some(7), 149 => Some(8), 150 => Some(9), 151 => Some(10), 152 => Some(11), 153 => Some(12), 154 => Some(13), 155 => Some(14), 156 => Some(15), 157 => Some(16), 158 => Some(17), 159 => Some(18), 160 => Some(19), 161 => Some(20), 162 => Some(21), 163 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 168 => Some(27), 169 => Some(28), 170 => Some(29), 171 => Some(30), 172 => Some(31), 173 => Some(32), 174 => Some(33), 175 => Some(34), 176 => Some(35), 177 => Some(36), 178 => Some(37), 179 => Some(38), 180 => Some(39), 181 => Some(40), 182 => Some(41), 183 => Some(42), 184 => Some(43), 185 => Some(44), 186 => Some(45), 187 => Some(46), 188 => Some(47), 189 => Some(48), 190 => Some(49), 191 => Some(50), 192 => Some(51), 193 => Some(52), 194 => Some(53), 195 => Some(54), 196 => Some(55), 197 => Some(56), 198 => Some(57), 199 => Some(58), 200 => Some(59), 201 => Some(60), 202 => Some(61), 203 => Some(62), 204 => Some(63), 205 => Some(64), 206 => Some(65), 207 => Some(66), 208 => Some(67), 209 => Some(68), 210 => Some(69), 211 => Some(70), 212 => Some(71), 213 => Some(72), 214 => Some(73), 215 => Some(74), 216 => Some(75), 217 => Some(76), 218 => Some(77), 219 => Some(78), 220 => Some(79), 221 => Some(80), 222 => Some(81), 223 => Some(82), 224 => Some(83), 225 => Some(84), 226 => Some(85), 227 => Some(86), 228 => Some(87), 229 => Some(88), 230 => Some(89), 231 => Some(90), 232 => Some(91), 233 => Some(92), 234 => Some(93), 235 => Some(94), 236 => Some(95), 237 => Some(96), 238 => Some(97), 239 => Some(98), 240 => Some(99), 241 => Some(100), 242 => Some(101), 243 => Some(102), 244 => Some(103), 245 => Some(104), 246 => Some(105), 247 => Some(106), 248 => Some(107), 249 => Some(108), 250 => Some(109), 251 => Some(110), 252 => Some(111), 253 => Some(112), 254 => Some(113), 255 => Some(114), 256 => Some(115), 257 => Some(116), 258 => Some(117), 259 => Some(118), 260 => Some(119), 261 => Some(120), 262 => Some(121), 263 => Some(122), 264 => Some(123), 265 => Some(124), 266 => Some(125), 267 => Some(126), 268 => Some(127), _ => None } }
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
    r_: JC<Arr<[f64; 3]>>,
    y_: Cell<f64>,
    cx_: Cell<f64>,
    h_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { r_: Ld::ld(r), y_: Ld::ld(r), cx_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S31 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S32>>; 12],
    x: Extra<R<S32>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 12] = [Sym(136), Sym(299), Sym(133), Sym(135), Sym(134), Sym(300), Sym(301), Sym(302), Sym(137), Sym(138), Sym(139), Sym(303)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 299 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 300 => Some(5), 301 => Some(6), 302 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 303 => Some(11), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> R<S32> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S32>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S33 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 vil vir b3 b3l rd1 rd2 rk rks rkl cav cp cps tw tws twt kp kps kpt rf rfd rfl rv rvd rvl gold win shu arc ars bw bws r1 r1s r1l g1 g1l r2 r2s r2l g2 g2l f1 f1l f1d f2 f2l f2d bnk bnl rod stn rdh fw1 fw2 quy brg brd chn pst t1 t1l t1d trk snb sns wf1 wf2 wf3 ice1 ice2 gh ghs ght grf grd grl pas pl2 por bel kw kws kwt kr krs krt chm cht wn2 lmp lmg wat wtf flm fll whr whs whp whh bot bob boi rop um1 um2 um3 pp
    d: [JC<R<S14>>; 124],
    x: Extra<R<S14>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 124] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(166), Sym(167), Sym(168), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(170), Sym(169), Sym(159), Sym(158), Sym(198), Sym(157), Sym(150), Sym(151), Sym(152), Sym(160), Sym(199), Sym(200), Sym(201), Sym(202), Sym(209), Sym(210), Sym(203), Sym(204), Sym(205), Sym(215), Sym(216), Sym(217), Sym(206), Sym(207), Sym(208), Sym(211), Sym(212), Sym(218), Sym(219), Sym(163), Sym(197), Sym(213), Sym(214), Sym(221), Sym(220), Sym(222), Sym(223), Sym(224), Sym(153), Sym(154), Sym(225), Sym(226), Sym(227), Sym(155), Sym(156), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(146), Sym(147), Sym(148), Sym(149), Sym(187), Sym(185), Sym(184), Sym(228), Sym(230), Sym(229), Sym(177), Sym(249), Sym(183), Sym(182), Sym(186), Sym(179), Sym(180), Sym(181), Sym(174), Sym(175), Sym(176), Sym(172), Sym(173), Sym(234), Sym(233), Sym(235), Sym(161), Sym(236), Sym(237), Sym(165), Sym(231), Sym(232), Sym(178), Sym(241), Sym(240), Sym(239), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(162), Sym(238), Sym(164), Sym(171), Sym(192), Sym(248), Sym(247), Sym(189), Sym(188), Sym(190), Sym(191), Sym(194), Sym(193), Sym(195), Sym(196), Sym(261), Sym(262), Sym(263), Sym(264)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 166 => Some(5), 167 => Some(6), 168 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 170 => Some(13), 169 => Some(14), 159 => Some(15), 158 => Some(16), 198 => Some(17), 157 => Some(18), 150 => Some(19), 151 => Some(20), 152 => Some(21), 160 => Some(22), 199 => Some(23), 200 => Some(24), 201 => Some(25), 202 => Some(26), 209 => Some(27), 210 => Some(28), 203 => Some(29), 204 => Some(30), 205 => Some(31), 215 => Some(32), 216 => Some(33), 217 => Some(34), 206 => Some(35), 207 => Some(36), 208 => Some(37), 211 => Some(38), 212 => Some(39), 218 => Some(40), 219 => Some(41), 163 => Some(42), 197 => Some(43), 213 => Some(44), 214 => Some(45), 221 => Some(46), 220 => Some(47), 222 => Some(48), 223 => Some(49), 224 => Some(50), 153 => Some(51), 154 => Some(52), 225 => Some(53), 226 => Some(54), 227 => Some(55), 155 => Some(56), 156 => Some(57), 255 => Some(58), 256 => Some(59), 257 => Some(60), 258 => Some(61), 259 => Some(62), 260 => Some(63), 146 => Some(64), 147 => Some(65), 148 => Some(66), 149 => Some(67), 187 => Some(68), 185 => Some(69), 184 => Some(70), 228 => Some(71), 230 => Some(72), 229 => Some(73), 177 => Some(74), 249 => Some(75), 183 => Some(76), 182 => Some(77), 186 => Some(78), 179 => Some(79), 180 => Some(80), 181 => Some(81), 174 => Some(82), 175 => Some(83), 176 => Some(84), 172 => Some(85), 173 => Some(86), 234 => Some(87), 233 => Some(88), 235 => Some(89), 161 => Some(90), 236 => Some(91), 237 => Some(92), 165 => Some(93), 231 => Some(94), 232 => Some(95), 178 => Some(96), 241 => Some(97), 240 => Some(98), 239 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 162 => Some(105), 238 => Some(106), 164 => Some(107), 171 => Some(108), 192 => Some(109), 248 => Some(110), 247 => Some(111), 189 => Some(112), 188 => Some(113), 190 => Some(114), 191 => Some(115), 194 => Some(116), 193 => Some(117), 195 => Some(118), 196 => Some(119), 261 => Some(120), 262 => Some(121), 263 => Some(122), 264 => Some(123), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S35>>; 12],
    x: Extra<R<S35>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 12] = [Sym(136), Sym(299), Sym(133), Sym(135), Sym(134), Sym(300), Sym(301), Sym(302), Sym(137), Sym(138), Sym(139), Sym(303)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 299 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 300 => Some(5), 301 => Some(6), 302 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 303 => Some(11), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> R<S35> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S35>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl3 cl2 ov1 ov2 th1 th2 th3 th4 th5 b1 b2 wat wtf wf1 wf2 wf3 vil vir b3 b3l rd1 rd2 rk rks rkl cav cp cps tw tws twt kp kps kpt rf rfd rfl rv rvd rvl gold win shu arc ars bw bws r1 r1s r1l g1 g1l r2 r2s r2l g2 g2l f1 f1l f1d f2 f2l f2d bnk bnl rod stn rdh fw1 fw2 quy brg brd chn pst t1 t1l t1d trk snb sns ice1 ice2 gh ghs ght grf grd grl pas pl2 por bel kw kws kwt kr krs krt chm cht wn2 lmp lmg flm fll whr whs whp whh bot bob boi rop
    d: [JC<Arr<Arr<f64>>>; 120],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 120] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(167), Sym(166), Sym(168), Sym(169), Sym(170), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(159), Sym(158), Sym(171), Sym(192), Sym(174), Sym(175), Sym(176), Sym(198), Sym(157), Sym(150), Sym(151), Sym(152), Sym(160), Sym(199), Sym(200), Sym(201), Sym(202), Sym(209), Sym(210), Sym(203), Sym(204), Sym(205), Sym(215), Sym(216), Sym(217), Sym(206), Sym(207), Sym(208), Sym(211), Sym(212), Sym(218), Sym(219), Sym(163), Sym(197), Sym(213), Sym(214), Sym(221), Sym(220), Sym(222), Sym(223), Sym(224), Sym(153), Sym(154), Sym(225), Sym(226), Sym(227), Sym(155), Sym(156), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(146), Sym(147), Sym(148), Sym(149), Sym(187), Sym(185), Sym(184), Sym(228), Sym(230), Sym(229), Sym(177), Sym(249), Sym(183), Sym(182), Sym(186), Sym(179), Sym(180), Sym(181), Sym(172), Sym(173), Sym(234), Sym(233), Sym(235), Sym(161), Sym(236), Sym(237), Sym(165), Sym(231), Sym(232), Sym(178), Sym(241), Sym(240), Sym(239), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(162), Sym(238), Sym(164), Sym(248), Sym(247), Sym(189), Sym(188), Sym(190), Sym(191), Sym(194), Sym(193), Sym(195), Sym(196)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 167 => Some(5), 166 => Some(6), 168 => Some(7), 169 => Some(8), 170 => Some(9), 250 => Some(10), 251 => Some(11), 252 => Some(12), 253 => Some(13), 254 => Some(14), 159 => Some(15), 158 => Some(16), 171 => Some(17), 192 => Some(18), 174 => Some(19), 175 => Some(20), 176 => Some(21), 198 => Some(22), 157 => Some(23), 150 => Some(24), 151 => Some(25), 152 => Some(26), 160 => Some(27), 199 => Some(28), 200 => Some(29), 201 => Some(30), 202 => Some(31), 209 => Some(32), 210 => Some(33), 203 => Some(34), 204 => Some(35), 205 => Some(36), 215 => Some(37), 216 => Some(38), 217 => Some(39), 206 => Some(40), 207 => Some(41), 208 => Some(42), 211 => Some(43), 212 => Some(44), 218 => Some(45), 219 => Some(46), 163 => Some(47), 197 => Some(48), 213 => Some(49), 214 => Some(50), 221 => Some(51), 220 => Some(52), 222 => Some(53), 223 => Some(54), 224 => Some(55), 153 => Some(56), 154 => Some(57), 225 => Some(58), 226 => Some(59), 227 => Some(60), 155 => Some(61), 156 => Some(62), 255 => Some(63), 256 => Some(64), 257 => Some(65), 258 => Some(66), 259 => Some(67), 260 => Some(68), 146 => Some(69), 147 => Some(70), 148 => Some(71), 149 => Some(72), 187 => Some(73), 185 => Some(74), 184 => Some(75), 228 => Some(76), 230 => Some(77), 229 => Some(78), 177 => Some(79), 249 => Some(80), 183 => Some(81), 182 => Some(82), 186 => Some(83), 179 => Some(84), 180 => Some(85), 181 => Some(86), 172 => Some(87), 173 => Some(88), 234 => Some(89), 233 => Some(90), 235 => Some(91), 161 => Some(92), 236 => Some(93), 237 => Some(94), 165 => Some(95), 231 => Some(96), 232 => Some(97), 178 => Some(98), 241 => Some(99), 240 => Some(100), 239 => Some(101), 242 => Some(102), 243 => Some(103), 244 => Some(104), 245 => Some(105), 246 => Some(106), 162 => Some(107), 238 => Some(108), 164 => Some(109), 248 => Some(110), 247 => Some(111), 189 => Some(112), 188 => Some(113), 190 => Some(114), 191 => Some(115), 194 => Some(116), 193 => Some(117), 195 => Some(118), 196 => Some(119), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<R<S37>>,
    _6_: JC<R<S38>>,
    _7_: JC<R<S39>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S37 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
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
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<Sym>,
    _5_: Cell<f64>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r) } } }
pub struct S41 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 vil vir b3 b3l rd1 rd2 rk rks rkl cav cp cps tw tws twt kp kps kpt rf rfd rfl rv rvd rvl gold win shu arc ars bw bws r1 r1s r1l g1 g1l r2 r2s r2l g2 g2l f1 f1l f1d f2 f2l f2d bnk bnl rod stn rdh fw1 fw2 quy brg brd chn pst t1 t1l t1d trk snb sns wf1 wf2 wf3 ice1 ice2 gh ghs ght grf grd grl pas pl2 por bel kw kws kwt kr krs krt chm cht wn2 lmp lmg wat wtf flm fll whr whs whp whh bot bob boi rop
    d: [JC<R<S44>>; 120],
    x: Extra<R<S44>>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S41: [Sym; 120] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(166), Sym(167), Sym(168), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(170), Sym(169), Sym(159), Sym(158), Sym(198), Sym(157), Sym(150), Sym(151), Sym(152), Sym(160), Sym(199), Sym(200), Sym(201), Sym(202), Sym(209), Sym(210), Sym(203), Sym(204), Sym(205), Sym(215), Sym(216), Sym(217), Sym(206), Sym(207), Sym(208), Sym(211), Sym(212), Sym(218), Sym(219), Sym(163), Sym(197), Sym(213), Sym(214), Sym(221), Sym(220), Sym(222), Sym(223), Sym(224), Sym(153), Sym(154), Sym(225), Sym(226), Sym(227), Sym(155), Sym(156), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(146), Sym(147), Sym(148), Sym(149), Sym(187), Sym(185), Sym(184), Sym(228), Sym(230), Sym(229), Sym(177), Sym(249), Sym(183), Sym(182), Sym(186), Sym(179), Sym(180), Sym(181), Sym(174), Sym(175), Sym(176), Sym(172), Sym(173), Sym(234), Sym(233), Sym(235), Sym(161), Sym(236), Sym(237), Sym(165), Sym(231), Sym(232), Sym(178), Sym(241), Sym(240), Sym(239), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(162), Sym(238), Sym(164), Sym(171), Sym(192), Sym(248), Sym(247), Sym(189), Sym(188), Sym(190), Sym(191), Sym(194), Sym(193), Sym(195), Sym(196)];
#[inline] fn K_S41_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 166 => Some(5), 167 => Some(6), 168 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 170 => Some(13), 169 => Some(14), 159 => Some(15), 158 => Some(16), 198 => Some(17), 157 => Some(18), 150 => Some(19), 151 => Some(20), 152 => Some(21), 160 => Some(22), 199 => Some(23), 200 => Some(24), 201 => Some(25), 202 => Some(26), 209 => Some(27), 210 => Some(28), 203 => Some(29), 204 => Some(30), 205 => Some(31), 215 => Some(32), 216 => Some(33), 217 => Some(34), 206 => Some(35), 207 => Some(36), 208 => Some(37), 211 => Some(38), 212 => Some(39), 218 => Some(40), 219 => Some(41), 163 => Some(42), 197 => Some(43), 213 => Some(44), 214 => Some(45), 221 => Some(46), 220 => Some(47), 222 => Some(48), 223 => Some(49), 224 => Some(50), 153 => Some(51), 154 => Some(52), 225 => Some(53), 226 => Some(54), 227 => Some(55), 155 => Some(56), 156 => Some(57), 255 => Some(58), 256 => Some(59), 257 => Some(60), 258 => Some(61), 259 => Some(62), 260 => Some(63), 146 => Some(64), 147 => Some(65), 148 => Some(66), 149 => Some(67), 187 => Some(68), 185 => Some(69), 184 => Some(70), 228 => Some(71), 230 => Some(72), 229 => Some(73), 177 => Some(74), 249 => Some(75), 183 => Some(76), 182 => Some(77), 186 => Some(78), 179 => Some(79), 180 => Some(80), 181 => Some(81), 174 => Some(82), 175 => Some(83), 176 => Some(84), 172 => Some(85), 173 => Some(86), 234 => Some(87), 233 => Some(88), 235 => Some(89), 161 => Some(90), 236 => Some(91), 237 => Some(92), 165 => Some(93), 231 => Some(94), 232 => Some(95), 178 => Some(96), 241 => Some(97), 240 => Some(98), 239 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 162 => Some(105), 238 => Some(106), 164 => Some(107), 171 => Some(108), 192 => Some(109), 248 => Some(110), 247 => Some(111), 189 => Some(112), 188 => Some(113), 190 => Some(114), 191 => Some(115), 194 => Some(116), 193 => Some(117), 195 => Some(118), 196 => Some(119), _ => None } }
impl S41 {
    fn dg(&self, k: Sym) -> R<S44> { match K_S41_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S44>) { match K_S41_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S42 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 b2 vil vir b3 b3l rd1 rd2 rk rks rkl cav cp cps tw tws twt kp kps kpt rf rfd rfl rv rvd rvl gold win shu arc ars bw bws r1 r1s r1l g1 g1l r2 r2s r2l g2 g2l f1 f1l f1d f2 f2l f2d bnk bnl rod stn rdh fw1 fw2 quy brg brd chn pst t1 t1l t1d trk snb sns wf1 wf2 wf3 ice1 ice2 gh ghs ght grf grd grl pas pl2 por bel kw kws kwt kr krs krt chm cht wn2 lmp lmg wat wtf flm fll whr whs whp whh bot bob boi rop
    d: [Cell<f64>; 120],
    x: Extra<f64>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 120] = [Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(166), Sym(167), Sym(168), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(170), Sym(169), Sym(159), Sym(158), Sym(198), Sym(157), Sym(150), Sym(151), Sym(152), Sym(160), Sym(199), Sym(200), Sym(201), Sym(202), Sym(209), Sym(210), Sym(203), Sym(204), Sym(205), Sym(215), Sym(216), Sym(217), Sym(206), Sym(207), Sym(208), Sym(211), Sym(212), Sym(218), Sym(219), Sym(163), Sym(197), Sym(213), Sym(214), Sym(221), Sym(220), Sym(222), Sym(223), Sym(224), Sym(153), Sym(154), Sym(225), Sym(226), Sym(227), Sym(155), Sym(156), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(146), Sym(147), Sym(148), Sym(149), Sym(187), Sym(185), Sym(184), Sym(228), Sym(230), Sym(229), Sym(177), Sym(249), Sym(183), Sym(182), Sym(186), Sym(179), Sym(180), Sym(181), Sym(174), Sym(175), Sym(176), Sym(172), Sym(173), Sym(234), Sym(233), Sym(235), Sym(161), Sym(236), Sym(237), Sym(165), Sym(231), Sym(232), Sym(178), Sym(241), Sym(240), Sym(239), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(162), Sym(238), Sym(164), Sym(171), Sym(192), Sym(248), Sym(247), Sym(189), Sym(188), Sym(190), Sym(191), Sym(194), Sym(193), Sym(195), Sym(196)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 141 => Some(0), 142 => Some(1), 143 => Some(2), 144 => Some(3), 145 => Some(4), 166 => Some(5), 167 => Some(6), 168 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 170 => Some(13), 169 => Some(14), 159 => Some(15), 158 => Some(16), 198 => Some(17), 157 => Some(18), 150 => Some(19), 151 => Some(20), 152 => Some(21), 160 => Some(22), 199 => Some(23), 200 => Some(24), 201 => Some(25), 202 => Some(26), 209 => Some(27), 210 => Some(28), 203 => Some(29), 204 => Some(30), 205 => Some(31), 215 => Some(32), 216 => Some(33), 217 => Some(34), 206 => Some(35), 207 => Some(36), 208 => Some(37), 211 => Some(38), 212 => Some(39), 218 => Some(40), 219 => Some(41), 163 => Some(42), 197 => Some(43), 213 => Some(44), 214 => Some(45), 221 => Some(46), 220 => Some(47), 222 => Some(48), 223 => Some(49), 224 => Some(50), 153 => Some(51), 154 => Some(52), 225 => Some(53), 226 => Some(54), 227 => Some(55), 155 => Some(56), 156 => Some(57), 255 => Some(58), 256 => Some(59), 257 => Some(60), 258 => Some(61), 259 => Some(62), 260 => Some(63), 146 => Some(64), 147 => Some(65), 148 => Some(66), 149 => Some(67), 187 => Some(68), 185 => Some(69), 184 => Some(70), 228 => Some(71), 230 => Some(72), 229 => Some(73), 177 => Some(74), 249 => Some(75), 183 => Some(76), 182 => Some(77), 186 => Some(78), 179 => Some(79), 180 => Some(80), 181 => Some(81), 174 => Some(82), 175 => Some(83), 176 => Some(84), 172 => Some(85), 173 => Some(86), 234 => Some(87), 233 => Some(88), 235 => Some(89), 161 => Some(90), 236 => Some(91), 237 => Some(92), 165 => Some(93), 231 => Some(94), 232 => Some(95), 178 => Some(96), 241 => Some(97), 240 => Some(98), 239 => Some(99), 242 => Some(100), 243 => Some(101), 244 => Some(102), 245 => Some(103), 246 => Some(104), 162 => Some(105), 238 => Some(106), 164 => Some(107), 171 => Some(108), 192 => Some(109), 248 => Some(110), 247 => Some(111), 189 => Some(112), 188 => Some(113), 190 => Some(114), 191 => Some(115), 194 => Some(116), 193 => Some(117), 195 => Some(118), 196 => Some(119), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> f64 { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    /// b1 b2 vil vir b3 b3l rd1 rd2 bnk bnl rod stn rdh fw1 fw2 quy brg brd chn pst t1 t1l t1d trk wat wtf flm fll whr whs whp whh bot bob boi rop lmp lmg wf1 wf2 wf3
    d: [Cell<f64>; 41],
    x: Extra<f64>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S43: [Sym; 41] = [Sym(159), Sym(158), Sym(198), Sym(157), Sym(150), Sym(151), Sym(152), Sym(160), Sym(146), Sym(147), Sym(148), Sym(149), Sym(187), Sym(185), Sym(184), Sym(228), Sym(230), Sym(229), Sym(177), Sym(249), Sym(183), Sym(182), Sym(186), Sym(179), Sym(171), Sym(192), Sym(248), Sym(247), Sym(189), Sym(188), Sym(190), Sym(191), Sym(194), Sym(193), Sym(195), Sym(196), Sym(238), Sym(164), Sym(174), Sym(175), Sym(176)];
#[inline] fn K_S43_(k: Sym) -> Option<usize> { match k.0 { 159 => Some(0), 158 => Some(1), 198 => Some(2), 157 => Some(3), 150 => Some(4), 151 => Some(5), 152 => Some(6), 160 => Some(7), 146 => Some(8), 147 => Some(9), 148 => Some(10), 149 => Some(11), 187 => Some(12), 185 => Some(13), 184 => Some(14), 228 => Some(15), 230 => Some(16), 229 => Some(17), 177 => Some(18), 249 => Some(19), 183 => Some(20), 182 => Some(21), 186 => Some(22), 179 => Some(23), 171 => Some(24), 192 => Some(25), 248 => Some(26), 247 => Some(27), 189 => Some(28), 188 => Some(29), 190 => Some(30), 191 => Some(31), 194 => Some(32), 193 => Some(33), 195 => Some(34), 196 => Some(35), 238 => Some(36), 164 => Some(37), 174 => Some(38), 175 => Some(39), 176 => Some(40), _ => None } }
impl S43 {
    fn dg(&self, k: Sym) -> f64 { match K_S43_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S43_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S44 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<Sym>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S45 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S46>>>; 12],
    x: Extra<Arr<R<S46>>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 12] = [Sym(136), Sym(301), Sym(300), Sym(299), Sym(302), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(303), Sym(134)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 301 => Some(1), 300 => Some(2), 299 => Some(3), 302 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 303 => Some(10), 134 => Some(11), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> Arr<R<S46>> { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S46>>) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// s g b k m r c1 c2 c3 c4 c5
    d: [JC<Arr<f64>>; 11],
    x: Extra<Arr<f64>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), o_: Ld::ld(r) } } }
static K_S46: [Sym; 11] = [Sym(117), Sym(105), Sym(100), Sym(109), Sym(111), Sym(116), Sym(306), Sym(307), Sym(308), Sym(309), Sym(310)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 109 => Some(3), 111 => Some(4), 116 => Some(5), 306 => Some(6), 307 => Some(7), 308 => Some(8), 309 => Some(9), 310 => Some(10), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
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
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S48 {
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
    en_: JC<Arr<R<S49>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S49 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S50 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S50: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S50_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S50 {
    fn dg(&self, k: Sym) -> f64 { match K_S50_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S50_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S51 {
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 {  } } }
pub struct S52 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_SC_5735: R<S45>,
    g_WHL_5737: Arr<f64>,
    g_MOAT_5738: Arr<f64>,
    g_FLOW_5739: Arr<f64>,
    g_WET_5740: R<S50>,
    g_PAP_5742: R<S41>,
    g_pal_5744: R<S34>,
    g_DEP_5746: R<S42>,
    g_TOPY_5755: Ta<f32>,
    g_DRY_5756: JC<Ta<u8>>,
    g_ROOFS_5759: Arr<R<S30>>,
    g_WINS_5762: Arr<[f64; 4]>,
    g_RK0_5764: Arr<[f64; 2]>,
    g_RK1_5765: Arr<[f64; 2]>,
    g_RK1B_5766: Arr<[f64; 2]>,
    g_RK2_5767: Arr<[f64; 2]>,
    g_RK2B_5768: Arr<[f64; 2]>,
    g_WVY_5775: Ta<f32>,
    g_RING_5779: Arr<f64>,
    g_TREES_5787: Arr<R<S40>>,
    g_REED_5789: Arr<[f64; 3]>,
    g_FLW_5790: Arr<[f64; 2]>,
    g_OVC_5792: NMap<Arr<[f64; 6]>>,
    g_CLOUDS_5794: Arr<R<S36>>,
    g_EDGE__5796: JC<Arr<[f64; 2]>>,
    g_LGE_5797: Arr<[f64; 2]>,
    g_SKYM_5800: JC<Ta<u8>>,
    g_CAP_5801: JC<Ta<u8>>,
    g_LITC_5802: JC<Ta<f32>>,
    g_PER_5803: JC<Ta<u8>>,
    g_GND_5804: JC<Ta<u8>>,
    g_LMX_5805: JC<Ta<f32>>,
    g_FGA_5806: Ta<f32>,
    g_FGS_5807: Ta<f32>,
    g_ICE_5808: Arr<f64>,
    g_TW1_5809: [f64; 3],
    g_WHT_5810: [f64; 3],
    g_STC_5811: [f64; 3],
    g_NSL_5812: [f64; 3],
    g_FOGA_5813: R<S43>,
    g_WALL_5814: JC<Ta<u8>>,
    g_SHT_5822: Ta<f32>,
    g_S_DAY_5838: Cell<f64>,
    g_OV0_5839: [f64; 6],
    g_OVP_5840: Arr<Ta<f64>>,
    g_RBC_5841: Arr<[f64; 3]>,
    g_RRW_5842: Ta<f32>,
    g_RSM_5843: Ta<f32>,
    g_FLA_5846: Arr<[f64; 4]>,
    g_SKYMASK_5847: Ta<u8>,
    g_TWN_5850: Arr<[f64; 2]>,
    g_W1C_5852: [f64; 3],
    g_W2C_5853: [f64; 3],
    g_W3C_5854: [f64; 3],
    g_PUD_5872: Arr<[f64; 3]>,
    g_SPT_5879: Arr<[f64; 4]>,
    g_ICX_5884: Arr<[f64; 2]>,
    g_def_5996: R<S19>,
    g_names_5997: Arr<Sym>,
    g_M_5999: R<S25>,
    g_D_6000: Ta<f32>,
    g_DN_6001: Ta<f32>,
    g_LUT_6005: Ta<f32>,
    g_RIM_6006: Ta<f32>,
    g_SNO_6007: Ta<f32>,
    g_EM_6008: Ta<u8>,
    g_NS_6009: Ta<u8>,
    g_NC_6010: Ta<u8>,
    g_GM_6012: Ta<u8>,
    g_gkey_6013: Cell<f64>,
    g_PK9_6014: Ta<f64>,
    g_PQ9_6015: Ta<f64>,
    g_pkS_6016: JC<R<S8>>,
    g_pkH_6017: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "castlehill";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_SC_5735: Ld::ld(r), g_WHL_5737: Ld::ld(r), g_MOAT_5738: Ld::ld(r), g_FLOW_5739: Ld::ld(r), g_WET_5740: Ld::ld(r), g_PAP_5742: Ld::ld(r), g_pal_5744: Ld::ld(r), g_DEP_5746: Ld::ld(r), g_TOPY_5755: Ld::ld(r), g_DRY_5756: Ld::ld(r), g_ROOFS_5759: Ld::ld(r), g_WINS_5762: Ld::ld(r), g_RK0_5764: Ld::ld(r), g_RK1_5765: Ld::ld(r), g_RK1B_5766: Ld::ld(r), g_RK2_5767: Ld::ld(r), g_RK2B_5768: Ld::ld(r), g_WVY_5775: Ld::ld(r), g_RING_5779: Ld::ld(r), g_TREES_5787: Ld::ld(r), g_REED_5789: Ld::ld(r), g_FLW_5790: Ld::ld(r), g_OVC_5792: Ld::ld(r), g_CLOUDS_5794: Ld::ld(r), g_EDGE__5796: Ld::ld(r), g_LGE_5797: Ld::ld(r), g_SKYM_5800: Ld::ld(r), g_CAP_5801: Ld::ld(r), g_LITC_5802: Ld::ld(r), g_PER_5803: Ld::ld(r), g_GND_5804: Ld::ld(r), g_LMX_5805: Ld::ld(r), g_FGA_5806: Ld::ld(r), g_FGS_5807: Ld::ld(r), g_ICE_5808: Ld::ld(r), g_TW1_5809: Ld::ld(r), g_WHT_5810: Ld::ld(r), g_STC_5811: Ld::ld(r), g_NSL_5812: Ld::ld(r), g_FOGA_5813: Ld::ld(r), g_WALL_5814: Ld::ld(r), g_SHT_5822: Ld::ld(r), g_S_DAY_5838: Ld::ld(r), g_OV0_5839: Ld::ld(r), g_OVP_5840: Ld::ld(r), g_RBC_5841: Ld::ld(r), g_RRW_5842: Ld::ld(r), g_RSM_5843: Ld::ld(r), g_FLA_5846: Ld::ld(r), g_SKYMASK_5847: Ld::ld(r), g_TWN_5850: Ld::ld(r), g_W1C_5852: Ld::ld(r), g_W2C_5853: Ld::ld(r), g_W3C_5854: Ld::ld(r), g_PUD_5872: Ld::ld(r), g_SPT_5879: Ld::ld(r), g_ICX_5884: Ld::ld(r), g_def_5996: Ld::ld(r), g_names_5997: Ld::ld(r), g_M_5999: Ld::ld(r), g_D_6000: Ld::ld(r), g_DN_6001: Ld::ld(r), g_LUT_6005: Ld::ld(r), g_RIM_6006: Ld::ld(r), g_SNO_6007: Ld::ld(r), g_EM_6008: Ld::ld(r), g_NS_6009: Ld::ld(r), g_NC_6010: Ld::ld(r), g_GM_6012: Ld::ld(r), g_gkey_6013: Ld::ld(r), g_PK9_6014: Ld::ld(r), g_PQ9_6015: Ld::ld(r), g_pkS_6016: Ld::ld(r), g_pkH_6017: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1065(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7952: i64 = 0;
        let mut k_3_7953: i64 = 0;
        let mut k_4_7954: i64 = 0;
        let mut i_2_7955: i64 = 0;
        let mut i_3_7956: i64 = 0;
        let mut i_4_7957: i64 = 0;
        let mut p_2_7962: i64 = 0;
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
        i_2_7955 = 0;;
        'l2: while (i_2_7955 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7955 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7955 = i_2_7955 + 1;
        }
        i_3_7956 = 0;;
        'l3: while (i_3_7956 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7956 = i_3_7956 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7957 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7957 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7957 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7957; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7957, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7957, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7952 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7957; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7952) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7953 = (H_3761.geti(i_4_7957) - p_3765);;
                    k_4_7954 = (if (k_3_7953 < (-1)) { 0 } else { (if (k_3_7953 < 0) { 1 } else { (if (k_3_7953 == 0) { 2 } else { (if (k_3_7953 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7962 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7957; let t6 = self.f_sym_594((4096 + (((p_2_7962 * 5) + k_4_7954) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6806: Arr<f64> = <Arr<f64>>::u();
        c_2_6806 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6806.get(0));
        g_341 = self.f_lin_9(c_2_6806.get(1));
        b_342 = self.f_lin_9(c_2_6806.get(2));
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
        let mut l_2_6807: f64 = f64::NAN;
        let mut m_2_6808: f64 = f64::NAN;
        let mut s_2_6809: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6807 = ((l_347 * l_347) * l_347);;
        m_2_6808 = ((m_348 * m_348) * m_348);;
        s_2_6809 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6807) - (3.3077115913 * m_2_6808)) + (0.2309699292 * s_2_6809))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6807) + (2.6097574011 * m_2_6808)) - (0.3413193965 * s_2_6809))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6807) - (0.7034186147 * m_2_6808)) + (1.707614701 * s_2_6809))) as f64)]);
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
        let mut x_2_8136: i64 = 0;
        let mut y_2_8137: i64 = 0;
        x_2_8136 = x_4141;;
        y_2_8137 = y_4142;;
        if ((((x_2_8136 < 0) || (y_2_8137 < 0)) || (x_2_8136 >= 128)) || (y_2_8137 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8137 * 136) + x_2_8136) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = x_4145;;
        y_2_8139 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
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
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = i64f(m::round(x_4145));;
        y_2_8139 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = i64f(m::round(x_4145));;
        y_2_8139 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_PW_929_0(&self, p_5939: &Arr<[f64; 2]>, x_5940: i64) -> f64 {
        let mut i_5941: i64 = 0;
        if (((x_5940 as f64) < p_5939.at(0)[0]) || ((x_5940 as f64) > p_5939.at((p_5939.len() - 1))[0])) {
            return 99.0;
        }
        i_5941 = 1;;
        'l1: while (i_5941 < p_5939.len()) {
            if ((x_5940 as f64) <= p_5939.at(i_5941)[0]) {
                return (p_5939.at((i_5941 - 1))[1] + (((p_5939.at(i_5941)[1] - p_5939.at((i_5941 - 1))[1]) * ((x_5940 as f64) - p_5939.at((i_5941 - 1))[0])) / m::max(0.001, (p_5939.at(i_5941)[0] - p_5939.at((i_5941 - 1))[0]))));
            }
            i_5941 = i_5941 + 1;
        }
        return 99.0;
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_6952: f64 = f64::NAN;
        n_2_6952 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6952 - (i64f(m::floor(n_2_6952)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_6952: f64 = f64::NAN;
        n_2_6952 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6952 - (i64f(m::floor(n_2_6952)) as f64));
    }

    fn f_ROCK_932(&self, p_5965: &Arr<[f64; 2]>, m_5966: f64, s_5967: f64, l_5968: f64, g_5969: f64, gl__5970: f64, th_5971: i64, sd_5972: i64) {
        let mut x_5973: i64 = 0;
        let mut y_5974: i64 = 0;
        let mut t_5975: f64 = f64::NAN;
        let mut u_5976: f64 = f64::NAN;
        let mut f_5977: f64 = f64::NAN;
        let mut t_2_8946: i64 = 0;
        x_5973 = 0;;
        'l1: while (x_5973 < 128) {
            'c1: {
                t_5975 = self.f_PW_929_0(&p_5965, x_5973);;
                if (t_5975 > 90.0) {
                    break 'c1;
                }
                t_2_8946 = i64f(m::round((t_5975 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_5973 as f64) / 2.0))) as f64) * 1.3) + (sd_5972 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                y_5974 = t_2_8946;;
                'l2: while (y_5974 < 64) {
                    f_5977 = (((((x_5973 as f64) + (((y_5974 - 40) as f64) * 0.45)) + ((sd_5972 * 3) as f64)) + (1.5 * self.f_hsh_84_1((i64f(m::floor(((y_5974 as f64) / 4.0))) + sd_5972)))) / 8.5);;
                    u_5976 = (f_5977 - (i64f(m::floor(f_5977)) as f64));;
                    self.f_zs_616_0(x_5973, y_5974, (if (!g_5969.is_nan() && (y_5974 < (t_2_8946 + th_5971))) { (if (self.f_hsh_84_0((((i64f(m::floor(((x_5973 as f64) / 3.0))) as f64) * 2.1) + (sd_5972 as f64))) > 0.62) { gl__5970 } else { g_5969 }) } else { (if (u_5976 < 0.18) { l_5968 } else { (if (u_5976 > 0.6) { s_5967 } else { m_5966 }) }) }));
                    y_5974 = y_5974 + 1;
                }
            }
            x_5973 = x_5973 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = x_4145;;
        y_2_8139 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_TOWER_930(&self, x_5942: i64, w_5943: i64, y0_5944: i64, y1_5945: i64, m_5946: [f64; 3], r_5947: [f64; 3], rh_5948: i64, ov_5949: f64, slot_5950: i64) {
        let mut j_5951: i64 = 0;
        let mut a_5952: i64 = 0;
        let mut b_5953: i64 = 0;
        let mut q_5954: f64 = f64::NAN;
        let mut cx_5955: f64 = f64::NAN;
        let mut s_5956: i64 = 0;
        let mut R_5957: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_5958: i64 = 0;
        q_5954 = (((w_5943 as f64) / 2.0) + ov_5949);
        cx_5955 = ((x_5942 as f64) + (((w_5943 - 1) as f64) / 2.0));
        s_5956 = i64f(m::ceil(((w_5943 as f64) * 0.62)));
        R_5957 = Arr::<[f64; 3]>::of(vec![]);
        self.f_zr_617_3(x_5942, y0_5944, w_5943, (y1_5945 - y0_5944), m_5946[0]);
        self.f_zr_617_3((x_5942 + s_5956), y0_5944, (w_5943 - s_5956), (y1_5945 - y0_5944), m_5946[1]);
        self.f_zr_617_3((x_5942 - 1), y0_5944, (w_5943 + 2), 2, m_5946[2]);
        j_5951 = 0;;
        'l1: while (j_5951 < rh_5948) {
            a_5952 = i64f(m::round((cx_5955 - (q_5954 * m::pow((((j_5951 as f64) + 0.7) / (rh_5948 as f64)), 1.15)))));;
            b_5953 = i64f(m::round((cx_5955 + (q_5954 * m::pow((((j_5951 as f64) + 0.7) / (rh_5948 as f64)), 1.15)))));;
            self.f_zr_617_3(a_5952, ((y0_5944 - rh_5948) + j_5951), ((b_5953 - a_5952) + 1), 1, r_5947[0]);
            if ((b_5953 - a_5952) > 1) {
                c_5958 = i64f(m::round((cx_5955 + (((b_5953 as f64) - cx_5955) * 0.3))));;
                self.f_zr_617_3(c_5958, ((y0_5944 - rh_5948) + j_5951), 1.max(((b_5953 - c_5958) + 1)), 1, r_5947[1]);
                if ((j_5951 % 4) > 1) {
                    self.f_zr_617_3((a_5952 + 1), ((y0_5944 - rh_5948) + j_5951), 1, 1, r_5947[2]);
                }
            }
            let _ = R_5957.push([(((y0_5944 - rh_5948) + j_5951) as f64), (a_5952 as f64), (b_5953 as f64)]);
            j_5951 = j_5951 + 1;
        }
        if (slot_5950 >= 0) {
            self.g_ROOFS_5759.set(slot_5950, R::new(S30 { r_: JC::new(R_5957.clone()), y_: Cell::new((y0_5944 as f64)), cx_: Cell::new(cx_5955), h_: Cell::new((rh_5948 as f64)) }));;
        }
    }

    fn f_CREN_931(&self, x_5959: i64, w_5960: i64, y_5961: i64, m_5962: f64, st_5963: i64) {
        let mut i_5964: i64 = 0;
        i_5964 = 0;
        'l1: while (i_5964 < w_5960) {
            self.f_zr_617_3((x_5959 + i_5964), y_5961, 2.min((w_5960 - i_5964)), 2, m_5962);
            i_5964 = (i_5964 + st_5963);;
        }
    }

    fn f_zr_617_4(&self, x_4145: i64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = x_4145;;
        y_2_8139 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = i64f(m::round(x_4145));;
        y_2_8139 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_pI_615_0(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_TOPS_928(&self, M_5934: &R<S25>) {
        let l_g_TOPY_5755 = self.g_TOPY_5755.sl();
        let mut x_5935: i64 = 0;
        let mut y_5936: i64 = 0;
        let mut i_5937: i64 = 0;
        let mut d_5938: f64 = f64::NAN;
        let mut y_2_8939: i64 = 0;
        self.g_DRY_5756.set(Ta::<u8>::new(((128 * 64) as f64)));;
        x_5935 = 0;;
        'l1: while (x_5935 < 128) {
            y_5936 = 0;;
            'l2: while (y_5936 < 63) {
                d_5938 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_5935, y_5936)));;
                if (d_5938 >= 2.3) {
                    break 'l2;
                }
                y_5936 = y_5936 + 1;
            }
            l_g_TOPY_5755.seti(x_5935, (if (x_5935 < 34) { 50 } else { (if (x_5935 < 50) { 50 } else { y_5936.min(58) }) }));;
            y_2_8939 = 0;;
            'l3: while (y_2_8939 < 64) {
                i_5937 = self.g_B_4029.r().geti(self.f_pI_615_0(x_5935, y_2_8939));;
                if ((((i_5937 as f64) == M_5934.d[24].get()) || ((i_5937 as f64) == M_5934.d[90].get())) || ((i_5937 as f64) == M_5934.d[61].get())) {
                    self.g_DRY_5756.r().seti(((y_2_8939 * 128) + x_5935), 1);;
                }
                y_2_8939 = y_2_8939 + 1;
            }
            x_5935 = x_5935 + 1;
        }
    }

    fn f_BUILD_933(&self, M_5978: &R<S25>) {
        let mut x_5979: i64 = 0;
        let mut y_5980: i64 = 0;
        let mut i_5981: i64 = 0;
        let mut q_5982: i64 = 0;
        let mut i_2_8951: i64 = 0;
        let mut i_3_8952: i64 = 0;
        let mut i_4_8953: i64 = 0;
        let mut i_5_8954: i64 = 0;
        let mut i_6_8955: i64 = 0;
        let mut i_7_8956: i64 = 0;
        let mut i_8_8957: i64 = 0;
        let mut i_9_8958: i64 = 0;
        let mut i_10_8959: i64 = 0;
        let mut q_3_8961: i64 = 0;
        let mut x_2_8962: i64 = 0;
        let mut x_3_8963: i64 = 0;
        let mut x_4_8964: i64 = 0;
        let mut x_5_8965: i64 = 0;
        let mut y_3_8967: i64 = 0;
        let mut y_4_8968: i64 = 0;
        let mut y_5_8969: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64.0, M_5978.d[4].get());
        self.f_zh_622(934, M_5978.d[18].get(), f64::NAN);
        self.f_zh_622(935, M_5978.d[17].get(), f64::NAN);
        (Arr::<[f64; 4]>::of(vec![[16.0, 43.0, 3.0, 3.0], [21.0, 42.0, 3.0, 4.0], [25.0, 44.0, 3.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut h_5985: [f64; 4] = b0_;         self.f_zr_617_1(h_5985[0], h_5985[1], h_5985[2], (h_5985[3] + 1.0), M_5978.d[57].get());
        self.f_zr_617_2((h_5985[0] - 1.0), (h_5985[1] - 1.0), (h_5985[2] + 2.0), 1, M_5978.d[16].get());
        self.f_zr_617_2(h_5985[0], (h_5985[1] - 2.0), h_5985[2], 1, M_5978.d[16].get());
 });
        self.f_zh_622(937, M_5978.d[9].get(), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[1.0, 48.0, 7.0], [36.0, 48.0, 6.0], [41.0, 49.0, 7.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5987: [f64; 3] = b0_;         self.f_zr_617_2(r_5987[0], r_5987[1], r_5987[2], 1, M_5978.d[10].get());
 });
        (Arr::<[f64; 3]>::of(vec![[27.0, 46.0, 3.0], [29.0, 47.0, 5.0], [24.0, 48.0, 8.0], [18.0, 49.0, 8.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_5988: [f64; 3] = b0_;         self.f_zr_617_2(r_5988[0], r_5988[1], r_5988[2], 1, M_5978.d[11].get());
 });
        self.f_ROCK_932(&self.g_RK0_5764, M_5978.d[58].get(), M_5978.d[59].get(), M_5978.d[60].get(), f64::NAN, 0.0, 0, 1);
        self.f_zr_617_3(92, 38, 6, 6, M_5978.d[61].get());
        self.f_zr_617_3(93, 37, 4, 1, M_5978.d[61].get());
        self.f_TOWER_930(65, 6, 22, 46, [M_5978.d[62].get(), M_5978.d[63].get(), M_5978.d[64].get()], [M_5978.d[65].get(), M_5978.d[66].get(), M_5978.d[67].get()], 13, 2.0, 0);
        self.f_TOWER_930(88, 6, 14, 42, [M_5978.d[62].get(), M_5978.d[63].get(), M_5978.d[64].get()], [M_5978.d[65].get(), M_5978.d[66].get(), M_5978.d[67].get()], 13, 1.6, 1);
        self.f_TOWER_930(100, 6, 25, 46, [M_5978.d[62].get(), M_5978.d[63].get(), M_5978.d[64].get()], [M_5978.d[65].get(), M_5978.d[66].get(), M_5978.d[67].get()], 13, 1.8, 2);
        self.f_zr_617_3(93, 20, 3, 6, M_5978.d[68].get());
        self.f_zr_617_3(95, 20, 1, 6, M_5978.d[69].get());
        self.f_zr_617_3(93, 26, 2, 1, M_5978.d[69].get());
        self.f_zs_616_0(93, 27, M_5978.d[69].get());
        i_5981 = 0;;
        'l1: while (i_5981 < 6) {
            q_5982 = i64f(m::round(((i_5981 as f64) * 0.42)));;
            self.f_zr_617_3((94 - q_5982), (14 + i_5981), ((q_5982 * 2) + 1), 1, M_5978.d[70].get());
            self.f_zr_617_3((94 + (if (q_5982 != 0) { 1 } else { 0 })), (14 + i_5981), 1.max(q_5982), 1, M_5978.d[71].get());
            i_5981 = i_5981 + 1;
        }
        self.f_zr_617_3(93, 30, 8, 2, M_5978.d[72].get());
        self.f_CREN_931(94, 6, 28, M_5978.d[72].get(), 4);
        self.f_zr_617_3(94, 32, 1, 2, M_5978.d[72].get());
        self.f_zr_617_3(99, 32, 1, 2, M_5978.d[73].get());
        self.f_zs_616_0(95, 32, M_5978.d[72].get());
        self.f_zs_616_0(98, 32, M_5978.d[73].get());
        self.f_zr_617_3(94, 31, 6, 1, M_5978.d[73].get());
        self.f_TOWER_930(74, 11, 20, 44, [M_5978.d[74].get(), M_5978.d[75].get(), M_5978.d[76].get()], [M_5978.d[70].get(), M_5978.d[71].get(), M_5978.d[77].get()], 15, 1.4, 3);
        i_2_8951 = 75;;
        'l2: while (i_2_8951 < 84) {
            self.f_zr_617_3(i_2_8951, 22, 1, 1, M_5978.d[76].get());
            i_2_8951 = (i_2_8951 + 3);;
        }
        self.f_zr_617_3(80, 14, 2, 2, M_5978.d[74].get());
        self.f_zr_617_3(80, 13, 2, 1, M_5978.d[77].get());
        self.f_zr_617_3(69, 33, 5, 9, M_5978.d[74].get());
        i_3_8952 = 0;;
        'l3: while (i_3_8952 < 5) {
            self.f_zr_617_3((71 - (i32i(i_3_8952) >> (1 & 31))), (28 + i_3_8952), (1 + (2 * (i32i(i_3_8952) >> (1 & 31)))), 1, (if (i_3_8952 < 1) { M_5978.d[78].get() } else { M_5978.d[70].get() }));
            i_3_8952 = i_3_8952 + 1;
        }
        self.f_zr_617_3(72, 31, 1, 2, M_5978.d[71].get());
        (self.g_ROOFS_5759.slice(0.0, 4.0)).for_each(|b0_: R<S30>, b1_: i64| { let mut r_5989: R<S30> = b0_;         self.f_zr_617_4(i64f(m::floor((r_5989.cx_.get() + 0.4))), (r_5989.r_.r().at(0)[0] - ((if (r_5989.r_.r().at(0)[0] > 2.0) { 2 } else { 1 }) as f64)), 1, 2, M_5978.d[78].get());
 });
        x_5979 = 62;;
        'l4: while (x_5979 < 92) {
            y_5980 = (if (x_5979 < 66) { 41 } else { (if (x_5979 < 73) { 39 } else { 37 }) });;
            i_4_8953 = y_5980;;
            'l5: while (i_4_8953 < 46) {
                self.f_zs_616_0(x_5979, i_4_8953, (if (i_4_8953 == (y_5980 + 2)) { M_5978.d[79].get() } else { M_5978.d[80].get() }));
                i_4_8953 = i_4_8953 + 1;
            }
            if ((x_5979 % 4) < 2) {
                self.f_zr_617_3(x_5979, (y_5980 - 2), 1, 2, M_5978.d[80].get());
            }
            x_5979 = x_5979 + 1;
        }
        i_5_8954 = 0;;
        'l6: while (i_5_8954 < 5) {
            self.f_zr_617_3(((74 + (i_5_8954 * 4)) - (i_5_8954 % 2)), (40 + ((i_5_8954 % 2) * 2)), 2, 1, M_5978.d[79].get());
            i_5_8954 = i_5_8954 + 1;
        }
        self.g_WINS_5762.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut w_5990: [f64; 4] = b0_; let mut i_5991: i64 = b1_;         self.f_zr_617_1(w_5990[0], w_5990[1], w_5990[2], w_5990[3], (if (i_5991 < 2) { M_5978.d[21].get() } else { M_5978.d[22].get() }));
 });
        self.f_ROCK_932(&self.g_RK1_5765, M_5978.d[81].get(), M_5978.d[82].get(), M_5978.d[83].get(), M_5978.d[12].get(), M_5978.d[13].get(), 2, 2);
        self.f_ROCK_932(&self.g_RK1B_5766, M_5978.d[81].get(), M_5978.d[82].get(), M_5978.d[83].get(), M_5978.d[12].get(), M_5978.d[13].get(), 2, 4);
        self.f_ROCK_932(&self.g_RK2_5767, M_5978.d[84].get(), M_5978.d[85].get(), M_5978.d[86].get(), M_5978.d[14].get(), M_5978.d[15].get(), 2, 3);
        self.f_ROCK_932(&self.g_RK2B_5768, M_5978.d[84].get(), M_5978.d[85].get(), M_5978.d[86].get(), M_5978.d[14].get(), M_5978.d[15].get(), 2, 5);
        i_6_8955 = 0;;
        'l7: while (i_6_8955 < 4) {
            self.f_zr_617_3((62 + i_6_8955), (52 - (i_6_8955 * 2)), 3, 1, M_5978.d[83].get());
            i_6_8955 = i_6_8955 + 1;
        }
        self.f_zr_617_3(68, 57, 6, 1, M_5978.d[86].get());
        self.f_zr_617_3(69, 58, 6, 6, M_5978.d[85].get());
        y_3_8967 = 50;;
        'l8: while (y_3_8967 < 64) {
            self.f_zr_617_3(0, y_3_8967, i64f(m::round((34.0 - (m::pow((((y_3_8967 - 50) as f64) / 13.0), 1.4) * 14.0)))), 1, M_5978.d[5].get());
            y_3_8967 = y_3_8967 + 1;
        }
        self.f_zr_617_3(0, 50, 34, 2, M_5978.d[7].get());
        self.f_zr_617_3(30, 52, 4, 4, M_5978.d[87].get());
        (Arr::<[f64; 3]>::of(vec![[5.0, 55.0, 8.0], [15.0, 58.0, 7.0], [2.0, 60.0, 9.0], [22.0, 54.0, 5.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut g_5992: [f64; 3] = b0_;         self.f_zr_617_2(g_5992[0], g_5992[1], g_5992[2], 1, M_5978.d[6].get());
 });
        (Arr::<[f64; 3]>::of(vec![[2.0, 50.0, 3.0], [8.0, 51.0, 3.0], [14.0, 50.0, 3.0], [20.0, 51.0, 3.0], [25.0, 50.0, 3.0], [20.0, 54.0, 3.0], [17.0, 56.0, 4.0], [20.0, 59.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_5993: [f64; 3] = b0_;         self.f_zr_617_2(q_5993[0], q_5993[1], q_5993[2], 1, M_5978.d[8].get());
 });
        x_2_8962 = 33;;
        'l9: while (x_2_8962 < 51) {
            self.f_zs_616_0(x_2_8962, 50, (if ((x_2_8962 % 4) == 2) { M_5978.d[88].get() } else { M_5978.d[89].get() }));
            self.f_zs_616_0(x_2_8962, 51, M_5978.d[88].get());
            x_2_8962 = x_2_8962 + 1;
        }
        self.f_zr_617_3(53, 27, 6, 6, M_5978.d[90].get());
        self.f_zr_617_3(53, 38, 6, 13, M_5978.d[24].get());
        self.f_zr_617_3(57, 38, 2, 13, M_5978.d[90].get());
        i_7_8956 = 0;;
        'l10: while (i_7_8956 < 3) {
            self.f_zr_617_3(((53 + (i_7_8956 * 2)) + (if (i_7_8956 > 1) { 1 } else { 0 })), 38, 1, 4, M_5978.d[91].get());
            i_7_8956 = i_7_8956 + 1;
        }
        self.f_zr_617_3(53, 39, 6, 1, M_5978.d[91].get());
        y_4_8968 = 24;;
        'l11: while (y_4_8968 < 64) {
            x_3_8963 = 50;;
            'l12: while (x_3_8963 < 62) {
                'c12: {
                    if (((x_3_8963 > 52) && (x_3_8963 < 59)) && ((((y_4_8968 > 26) && (y_4_8968 < 33)) && !((y_4_8968 == 27) && ((x_3_8963 == 53) || (x_3_8963 == 58)))) || (((y_4_8968 > 37) && (y_4_8968 < 51)) && !((y_4_8968 == 38) && ((x_3_8963 == 53) || (x_3_8963 == 58)))))) {
                        break 'c12;
                    }
                    self.f_zs_616_0(x_3_8963, y_4_8968, (if (x_3_8963 > 58) { M_5978.d[92].get() } else { M_5978.d[93].get() }));
                }
                x_3_8963 = x_3_8963 + 1;
            }
            y_4_8968 = y_4_8968 + 1;
        }
        self.f_zr_617_3(49, 24, 14, 2, M_5978.d[94].get());
        i_8_8957 = 0;;
        'l13: while (i_8_8957 < 6) {
            q_3_8961 = i64f(m::round((1.2 + ((i_8_8957 as f64) * 1.3))));;
            self.f_zr_617_3((56 - q_3_8961), (18 + i_8_8957), (q_3_8961 * 2), 1, M_5978.d[20].get());
            self.f_zr_617_3(57, (18 + i_8_8957), 1.max((q_3_8961 - 1)), 1, M_5978.d[95].get());
            if ((i_8_8957 % 3) == 1) {
                self.f_zs_616_0((57 - q_3_8961), (18 + i_8_8957), M_5978.d[96].get());
            }
            i_8_8957 = i_8_8957 + 1;
        }
        self.f_zr_617_3(49, 23, 14, 1, M_5978.d[95].get());
        self.g_ROOFS_5759.set(4, R::new(S30 { r_: JC::new(Arr::<[f64; 3]>::of(vec![[18.0, 55.0, 56.0], [19.0, 54.0, 58.0], [20.0, 52.0, 59.0], [21.0, 51.0, 60.0], [22.0, 50.0, 61.0], [23.0, 49.0, 62.0]])), y_: Cell::new(24.0), cx_: Cell::new(56.0), h_: Cell::new(6.0) }));;
        self.f_zr_617_3(51, 43, 1, 1, M_5978.d[92].get());
        self.f_zr_617_3(50, 47, 2, 1, M_5978.d[92].get());
        self.f_zr_617_3(50, 53, 3, 1, M_5978.d[92].get());
        self.f_zr_617_3(54, 54, 3, 1, M_5978.d[92].get());
        self.f_zr_617_3(54, 34, 3, 1, M_5978.d[97].get());
        self.f_zr_617_3(54, 35, 3, 2, M_5978.d[23].get());
        self.f_zr_617_3(54, 37, 3, 1, M_5978.d[97].get());
        y_5_8969 = 35;;
        'l14: while (y_5_8969 < 64) {
            x_4_8964 = 107;;
            'l15: while (x_4_8964 < 128) {
                self.f_zs_616_0(x_4_8964, y_5_8969, (if ((x_4_8964 == 107) || (y_5_8969 == 35)) { M_5978.d[98].get() } else { (if (y_5_8969 > 50) { M_5978.d[99].get() } else { M_5978.d[100].get() }) }));
                x_4_8964 = x_4_8964 + 1;
            }
            y_5_8969 = y_5_8969 + 1;
        }
        i_9_8958 = 0;;
        'l16: while (i_9_8958 < 8) {
            self.f_zr_617_3((112 - i_9_8958), (28 + i_9_8958), ((128 - 112) + i_9_8958), 1, M_5978.d[101].get());
            if ((i_9_8958 % 3) == 2) {
                x_5_8965 = (113 - i_9_8958);;
                'l17: while (x_5_8965 < 128) {
                    self.f_zr_617_3(x_5_8965, (28 + i_9_8958), 2, 1, M_5978.d[102].get());
                    x_5_8965 = (x_5_8965 + 4);;
                }
            }
            i_9_8958 = i_9_8958 + 1;
        }
        self.f_zr_617_3(112, 28, 16, 1, M_5978.d[103].get());
        self.f_zr_617_3(105, 35, 23, 1, M_5978.d[102].get());
        self.g_ROOFS_5759.set(5, R::new(S30 { r_: JC::new(Arr::<[f64; 3]>::of(vec![])), y_: Cell::new(36.0), cx_: Cell::new(118.0), h_: Cell::new(8.0) }));;
        i_10_8959 = 0;;
        'l18: while (i_10_8959 < 8) {
            let _ = self.g_ROOFS_5759.at(5).r_.r().push([((28 + i_10_8959) as f64), ((112 - i_10_8959) as f64), 127.0]);
            i_10_8959 = i_10_8959 + 1;
        }
        self.f_zr_617_3(121, 20, 4, 9, M_5978.d[104].get());
        self.f_zr_617_3(120, 20, 6, 2, M_5978.d[105].get());
        self.g_WINS_5762.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut w_5994: [f64; 4] = b0_; let mut i_5995: i64 = b1_;         if (i_5995 < 2) {
            self.f_zr_617_5(w_5994[0], w_5994[1], 3, 3, M_5978.d[21].get());
            self.f_zr_617_5((w_5994[0] - 1.0), (w_5994[1] + 3.0), 5, 1, M_5978.d[98].get());
        }
 });
        self.f_zr_617_3(97, 43, 14, 1, M_5978.d[106].get());
        self.f_zr_617_3(97, 44, 14, 1, M_5978.d[107].get());
        self.f_zr_617_3(103, 45, 1, 9, M_5978.d[107].get());
        self.f_zr_617_3(29, 42, 1, 8, M_5978.d[108].get());
        self.f_zr_617_3(28, 49, 3, 1, M_5978.d[108].get());
        self.f_zr_617_3(28, 37, 3, 1, M_5978.d[97].get());
        self.f_zr_617_3(28, 38, 3, 3, M_5978.d[23].get());
        self.f_zr_617_3(28, 41, 3, 1, M_5978.d[97].get());
        self.f_zr_617_3(72, 54, 1, 4, M_5978.d[108].get());
        if !self.g_DRY_5756.get().some() {
            self.f_TOPS_928(&M_5978);
        }
    }

    fn f_anon_949(&self, S_6087: &R<S8>) {
        S_6087.rn_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_950(&self, S_6087: &R<S8>) {
        S_6087.fk2_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_anon_951(&self, S_6087: &R<S8>) {
        S_6087.hs_.set(Arr::<R<S28>>::of(vec![]));;
    }

    fn f_anon_952(&self, S_6087: &R<S8>) {
        S_6087.sp2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_953(&self, S_6087: &R<S8>) {
        S_6087.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_954(&self, S_6087: &R<S8>) {
        S_6087.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_955(&self, S_6087: &R<S8>) {
        S_6087.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_956(&self, S_6087: &R<S8>) {
        S_6087.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_957(&self, S_6087: &R<S8>) {
        S_6087.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_958(&self, S_6087: &R<S8>) {
        S_6087.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_959(&self, S_6087: &R<S8>) {
        S_6087.lf2_.set(Arr::<R<S29>>::of(vec![]));;
    }

    fn f_anon_960(&self, S_6087: &R<S8>) {
        S_6087.wl_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_961(&self, S_6087: &R<S8>) {
        S_6087.rs_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_LAMPT_1030_0(&self, w_6467: f64, h_6468: i64) -> f64 {
        return (if (h_6468 != 0) { 1.0 } else { (Arr::<f64>::of(vec![0.0, 0.0, 0.75, 0.35, 0.85, 0.0, 0.0, 0.8, 0.8, 0.0, 0.6, 0.0])).getf(w_6467) });
    }

    fn f_WINT_1031_0(&self, i_6469: i64, w_6470: f64, h_6471: i64, T_6472: i64) -> f64 {
        let mut u_6473: i64 = 0;
        let mut n_6474: f64 = f64::NAN;
        let mut n_2_9186: i64 = 0;
        if (h_6471 == 0) {
            return (if ((i_6469 as f64) < ((self.f_LAMPT_1030_0(w_6470, 0) * 14.0) - 2.0)) { 0.9 } else { 0.0 });
        }
        if (h_6471 == 1) {
            u_6473 = ((T_6472 + 9) % 52);;
            n_6474 = (4.0 + (((14 - 3) as f64) * (if (u_6473 < 30) { ((u_6473 as f64) / 24.0) } else { (((52 - u_6473) as f64) / 18.0) })));;
            return ((if ((i_6469 as f64) < n_6474) { 1 } else { 0 }) as f64);
        }
        n_2_9186 = i64f(m::floor(((T_6472 as f64) / 7.0)));;
        return ((if ((i_6469 > 1) && (((((i_6469 * 5) + n_2_9186) % 13) == 0) || ((((i_6469 * 3) + (n_2_9186 * 2)) % 17) == 0))) { 0 } else { 1 }) as f64);
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_948(&self, S_6087: &R<S8>) {
        let mut k_6088: R<S12> = <R<S12>>::u();
        let mut h_6089: i64 = 0;
        let mut w_6090: f64 = f64::NAN;
        let mut i_6091: i64 = 0;
        let mut r_6092: f64 = f64::NAN;
        let mut i_2_9024: i64 = 0;
        let mut i_3_9025: i64 = 0;
        let mut i_4_9026: i64 = 0;
        let mut i_5_9027: i64 = 0;
        let mut i_6_9028: i64 = 0;
        let mut i_7_9029: i64 = 0;
        let mut r_3_9031: RngF = <RngF>::u();
        k_6088 = S_6087.k0_.get();
        h_6089 = (if (k_6088.el_.get() < (-0.08)) { 2 } else { (if (k_6088.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6090 = S_6087.wi_.get();
        S_6087.H_.set((h_6089 as f64));;
        S_6087.bg_.set(1000000000.0);;
        self.f_anon_949(&S_6087); self.f_anon_950(&S_6087); self.f_anon_951(&S_6087); self.f_anon_952(&S_6087); self.f_anon_953(&S_6087); self.f_anon_954(&S_6087); self.f_anon_955(&S_6087); self.f_anon_956(&S_6087); self.f_anon_957(&S_6087); self.f_anon_958(&S_6087); self.f_anon_959(&S_6087); self.f_anon_960(&S_6087); self.f_anon_961(&S_6087);
        i_6091 = 0;;
        'l1: while (i_6091 < 12) {
            r_6092 = (if ((i_6091 as f64) == w_6090) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_6087.Ld_.r().push(r_6092);
            let _ = S_6087.Gd_.r().push(r_6092);
            let _ = S_6087.P_.r().push(r_6092);
            let _ = S_6087.G_.r().push(r_6092);
            i_6091 = i_6091 + 1;
        }
        S_6087.wd_.set(1e-7);;
        S_6087.sno_.set(1e-7);;
        S_6087.lf_.set((1e-7 - 1e-7));;
        S_6087.lfi_.set(0.0);;
        S_6087.lft_.set(2.2);;
        S_6087.fsh_.set(1e-7);;
        S_6087.rbt_.set((-1.0 - 1e-7));;
        S_6087.rbv_.set(1e-7);;
        S_6087.wet_.set(false);;
        S_6087.dsc_.set(Arr::<f64>::of(vec![(34.0 + 1e-7), (23.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        {  let t0 = {  let t1 = {  let t2 = 1e-7; S_6087.hlf_.set(t2); t2 }; S_6087.snf_.set(t1); t1 }; S_6087.rnf_.set(t0); };
        S_6087.sn__.set((((if (w_6090 == 3.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6087.wa_.set(1e-7);;
        S_6087.wv__.set((self.g_WHL_5737.getf(w_6090) + 1e-7));;
        S_6087.mo_.set((self.g_MOAT_5738.getf(w_6090) + 1e-7));;
        S_6087.fl_.set((self.g_FLOW_5739.getf(w_6090) + 1e-7));;
        S_6087.bl__.set(1e-7);;
        S_6087.sht_.set((((if (w_6090 == 4.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6087.sg_.set(1e-7);;
        S_6087.wx__.set((200.0 + 1e-7));;
        S_6087.wam_.set(1e-7);;
        {  let t3 = (self.f_LAMPT_1030_0(w_6090, h_6089) + 1e-7); S_6087.lamp_.set(t3); };
        S_6087.tl_.set((((if (h_6089 != 0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6087.gst_.set(1e-7);;
        i_2_9024 = 0;;
        'l2: while (i_2_9024 < 14) {
            let _ = S_6087.wl_.get().push((self.f_WINT_1031_0(i_2_9024, w_6090, h_6089, 0) + 1e-7));
            i_2_9024 = i_2_9024 + 1;
        }
        i_3_9025 = 0;;
        'l3: while (i_3_9025 < 6) {
            let _ = S_6087.rs_.r().push(R::new(S23 { t_: Cell::new((((5.2 * vg(&([0.0, 2.0, 4.0, 1.0, 3.0, 5.0]), i_3_9025)) + 5.0) + 1e-7)), s_: Cell::new((-1.0 - 1e-7)), c_: Cell::new((1.0 - 1e-7)) }));
            i_3_9025 = i_3_9025 + 1;
        }
        i_4_9026 = 0;;
        'l4: while (i_4_9026 < 110) {
            let _ = S_6087.rn_.get().push({ let t4: f64 = self.f_rR_135_0((-20), 130); let t5: f64 = self.f_rR_135_0((-6), 64); let t6: bool = false; let t7: f64 = ((i_4_9026 % 3) as f64); let t8: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S26 { x_: Cell::new(t4), y_: Cell::new(t5), on_: Cell::new(t6), d_: Cell::new(t7), s_: Cell::new(t8) }) });
            i_4_9026 = i_4_9026 + 1;
        }
        i_5_9027 = 0;;
        'l5: while (i_5_9027 < 64) {
            let _ = S_6087.fk2_.get().push({ let t9: f64 = self.f_rR_135_0((-6), 130); let t10: f64 = self.f_rR_135_0((-4), 56); let t11: bool = ((w_6090 == 3.0) || ((w_6090 == 10.0) && ((i_5_9027 % 3) == 0))); let t12: f64 = self.f_rU_134(); let t13: f64 = self.f_rR_135_0(0, 6); R::new(S27 { x_: Cell::new(t9), y_: Cell::new(t10), on_: Cell::new(t11), d_: Cell::new(t12), ph_: Cell::new(t13) }) });
            i_5_9027 = i_5_9027 + 1;
        }
        i_6_9028 = 0;;
        'l6: while (i_6_9028 < 24) {
            let _ = S_6087.hs_.get().push({ let t14: f64 = self.f_rR_135_0(2, 126); let t15: f64 = self.f_rR_135_0((-60), 30); let t16: f64 = 74.001; let t17: f64 = 1.001; let t18: f64 = 0.0; let t19: bool = (w_6090 == 9.0); let t20: f64 = 1e-7; R::new(S28 { x_: Cell::new(t14), y_: Cell::new(t15), v_: Cell::new(t16), vx_: Cell::new(t17), b_: Cell::new(t18), on_: Cell::new(t19), w_: Cell::new(t20) }) });
            i_6_9028 = i_6_9028 + 1;
        }
        r_3_9031 = RngF::of(23.0);;
        i_7_9029 = 0;;
        'l7: while (i_7_9029 < 110) {
            let _ = S_6087.hp_.get().push([(i64f(m::floor((r_3_9031.clone().next() * 126.0))) as f64), r_3_9031.clone().next(), r_3_9031.clone().next()]);
            i_7_9029 = i_7_9029 + 1;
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
        let mut a_2_6802: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6803: Arr<f64> = <Arr<f64>>::u();
        a_2_6802 = self.f_C_1(&a_324);;
        b_2_6803 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6802.get(0) + ((b_2_6803.get(0) - a_2_6802.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6802.get(1) + ((b_2_6803.get(1) - a_2_6802.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6802.get(2) + ((b_2_6803.get(2) - a_2_6802.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S31>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S32> = <R<S32>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8187: i64 = 0;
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
        j_3_8187 = 0;;
        'l3: while (j_3_8187 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8187; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8187 = j_3_8187 + 1;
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

    fn f_palOf_639(&self, pal_4290: &R<S34>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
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
        let mut c_2_6804: Arr<f64> = <Arr<f64>>::u();
        c_2_6804 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6804.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6804.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6804.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8177: i64 = 0;
        let mut i_3_8180: i64 = 0;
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
                y_2_8177 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8177 >= 0) {
                    i_3_8180 = self.f_pI_615_0(x_4257, y_2_8177);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8180))) {
                        self.g_B_4029.r().set(i_3_8180, m_4256);;
                    }
                    y_2_8177 = y_2_8177 - 1;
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
        let mut i_2_8144: i64 = 0;
        let mut i_3_8145: i64 = 0;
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
            i_2_8144 = 0;;
            'l3: while (i_2_8144 < n_4166) {
                a_4169 = p_4161.get(i_2_8144);;
                b_4170 = p_4161.getf((((i_2_8144 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_8144 = i_2_8144 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8145 = 0;;
            'l4: while ((i_3_8145 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8145) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8145 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8145 = (i_3_8145 + 2);;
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(140), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[124].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[125].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[126].get(), 1);
        }
    }

    fn f_hour_921(&self, S_5909: &R<S8>, w3_5910: [f64; 3]) -> i64 {
        let mut h_5911: f64 = f64::NAN;
        h_5911 = S_5909.H_.get();
        return i64f({  let t0 = ((if (w3_5910[2] > (if (h_5911 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5910[0] > (if (h_5911 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5909.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ap_920_0(&self, v_5906: f64, t_5907: f64, d_5908: f64) -> f64 {
        return (if (v_5906 < t_5907) { m::min(t_5907, (v_5906 + d_5908)) } else { m::max(t_5907, (v_5906 - d_5908)) });
    }

    fn f_ap_920_1(&self, v_5906: f64, t_5907: i64, d_5908: f64) -> f64 {
        return (if (v_5906 < (t_5907 as f64)) { m::min((t_5907 as f64), (v_5906 + d_5908)) } else { m::max((t_5907 as f64), (v_5906 - d_5908)) });
    }

    fn f_WORKS_968(&self, S_6110: &R<S8>, dt_6111: f64) {
        let mut w_6112: f64 = f64::NAN;
        let mut m_6113: f64 = f64::NAN;
        let mut u_6114: f64 = f64::NAN;
        let mut a_6115: f64 = f64::NAN;
        S_6110.bz_.set(((S_6110.P_.r().get(0) + (0.7 * S_6110.P_.r().get(1))) + (0.6 * S_6110.P_.r().get(6))));;
        S_6110.bx_.set(((((S_6110.T_.get() * 14.0) + 215.0) % 252.0) - 24.0));;
        w_6112 = self.g_WHL_5737.getf(S_6110.wi_.get());
        m_6113 = self.g_MOAT_5738.getf(S_6110.wi_.get());
        u_6114 = ((S_6110.T_.get() + 12.5) % 17.0);
        {  let t0 = S_6110.wv__.get(); let t1 = (t0 + self.f_clamp_2_2((w_6112 - S_6110.wv__.get()), ((-dt_6111) * 0.12), (dt_6111 * 0.12))); S_6110.wv__.set(t1);  };
        if ((S_6110.wv__.get() < 0.004) && (w_6112 == 0.0)) {
            S_6110.wv__.set(0.0);;
        }
        {  let t2 = S_6110.mo_.get(); let t3 = (t2 + self.f_clamp_2_2((m_6113 - S_6110.mo_.get()), ((-dt_6111) * 0.22), (dt_6111 * 0.3))); S_6110.mo_.set(t3);  };
        {  let t4 = S_6110.fl_.get(); let t5 = (t4 + self.f_clamp_2_2((self.g_FLOW_5739.getf(S_6110.wi_.get()) - S_6110.fl_.get()), ((-dt_6111) * 0.07), (dt_6111 * 0.07))); S_6110.fl_.set(t5);  };
        a_6115 = ((1.0 - S_6110.G_.r().get(3)) * (1.0 - (0.5 * S_6110.P_.r().get(10))));;
        {  let t6 = ((self.f_smooth01_150(u_6114, 0.0, 1.4) * (1.0 - self.f_smooth01_150(u_6114, 2.8, 5.5))) * a_6115); S_6110.sg_.set(t6); };
        S_6110.wx__.set((88.0 - ((u_6114 - 1.6) * 10.0)));;
        {  let t7 = ((self.f_smooth01_150(u_6114, 1.4, 2.2) * (1.0 - self.f_smooth01_150(u_6114, 6.0, 7.4))) * a_6115); S_6110.wam_.set(t7); };
        S_6110.wa_.set(((S_6110.wa_.get() + ((S_6110.wv__.get() * (1.0 + (0.8 * S_6110.sg_.get()))) * dt_6111)) % 6.283185307179586));;
        {  let t8 = self.f_ap_920_1(S_6110.sht_.get(), (if (S_6110.wi_.get() == 4.0) { 1 } else { 0 }), (dt_6111 / 3.0)); S_6110.sht_.set(t8); };
        {  let t9 = S_6110.bl__.get(); let t10 = (t9 + dt_6111); S_6110.bl__.set(t10);  };
        S_6110.gst_.set((((S_6110.P_.r().get(5) + (1.25 * S_6110.P_.r().get(4))) + (0.22 * S_6110.P_.r().get(6))) + 0.1));;
    }

    fn f_torn_737(&self, x_4865: f64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: f64 = f64::NAN;
        i_4866 = i64f(m::floor(x_4865));
        f_4867 = (x_4865 - (i_4866 as f64));
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * (1.0 - f_4867)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * f_4867));
    }

    fn f_SKYB_980(&self, S_6206: &R<S8>, M_6207: &R<S25>) {
        let mut x_6208: i64 = 0;
        let mut y_6209: i64 = 0;
        let mut T_6210: f64 = f64::NAN;
        let mut i_6211: i64 = 0;
        let mut a_6212: i64 = 0;
        let mut b_6213: i64 = 0;
        let mut c_6214: i64 = 0;
        let mut s3_6215: f64 = f64::NAN;
        let mut m0_6216: f64 = f64::NAN;
        let mut m1_6217: f64 = f64::NAN;
        let mut m2_6218: f64 = f64::NAN;
        if (((((S_6206.W_.r().get(0) + S_6206.W_.r().get(5)) + S_6206.W_.r().get(6)) + S_6206.W_.r().get(7)) + S_6206.W_.r().get(11)) < 0.01) {
            return;
        }
        T_6210 = S_6206.T_.get();
        s3_6215 = M_6207.d[4].get();
        m0_6216 = M_6207.d[1].get();
        m1_6217 = M_6207.d[2].get();
        m2_6218 = M_6207.d[3].get();
        x_6208 = 0;;
        'l1: while (x_6208 < 128) {
            a_6212 = i64f(m::round((((12.0 + ((x_6208 as f64) * 0.05)) + (2.6 * m::sin((((x_6208 as f64) * 0.034) + (T_6210 * 0.05))))) + (0.8 * self.f_torn_737((((x_6208 as f64) * 0.16) + (T_6210 * 0.25)))))));;
            b_6213 = i64f(m::round((((23.0 - ((x_6208 as f64) * 0.035)) + (2.4 * m::sin(((((x_6208 as f64) * 0.041) - (T_6210 * 0.04)) + 2.0)))) + (0.8 * self.f_torn_737(((((x_6208 as f64) * 0.19) + 60.0) - (T_6210 * 0.2)))))));;
            c_6214 = i64f(m::round(((33.0 + (1.8 * m::sin(((((x_6208 as f64) * 0.05) + (T_6210 * 0.03)) + 4.0)))) + (0.7 * self.f_torn_737((((x_6208 as f64) * 0.22) + 120.0))))));;
            y_6209 = a_6212;;
            'l2: while (y_6209 < 47) {
                i_6211 = self.f_pI_615_0(x_6208, y_6209);;
                if ((self.g_B_4029.r().geti(i_6211) as f64) == s3_6215) {
                    self.g_B_4029.r().set(i_6211, (if (y_6209 < b_6213) { m2_6218 } else { (if (y_6209 < c_6214) { m1_6217 } else { m0_6216 }) }));;
                }
                y_6209 = y_6209 + 1;
            }
            x_6208 = x_6208 + 1;
        }
    }

    fn f_zr_617_6(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = i64f(m::round(x_4145));;
        y_2_8139 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_TEAR_1007_0(&self, x0_6289: f64, by_6290: f64, L_6291: &Arr<[f64; 2]>, sd_6292: i64, m_6293: f64, g_6294: i64) {
        let mut i_6295: i64 = 0;
        let mut j_6296: i64 = 0;
        let mut x_6297: i64 = 0;
        let mut h_6298: f64 = f64::NAN;
        let mut t_6299: f64 = f64::NAN;
        let mut b_6300: f64 = f64::NAN;
        let mut t_2_9117: i64 = 0;
        x_6297 = 0;
        h_6298 = 0.0;
        i_6295 = 0;;
        'l1: while (i_6295 < L_6291.len()) {
            j_6296 = 0;;
            'l2: while ((j_6296 as f64) < L_6291.at(i_6295)[0]) {
                t_6299 = L_6291.at(i_6295)[1];;
                h_6298 = (if (x_6297 != 0) { (h_6298 + self.f_clamp_2_0((t_6299 - h_6298), (-g_6294), g_6294)) } else { t_6299 });;
                b_6300 = (by_6290 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6297 as f64) / 4.0))) as f64) * 5.1) + (sd_6292 as f64))) * 1.8))) as f64));;
                t_2_9117 = i64f(m::round((h_6298 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6297 as f64) / 2.0))) as f64) * 3.7) + (sd_6292 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9117 > 0) {
                    self.f_zr_617_6((x0_6289 + (x_6297 as f64)), (by_6290 - (t_2_9117 as f64)), 1, m::max(1.0, ((b_6300 - by_6290) + (t_2_9117 as f64))), m_6293);
                }
                j_6296 = j_6296 + 1; x_6297 = x_6297 + 1;
            }
            i_6295 = i_6295 + 1;
        }
    }

    fn f_OVER_1008(&self, S_6301: &R<S8>, T_6302: f64, M_6303: &R<S25>) {
        let mut l_6304: i64 = 0;
        let mut i_6305: i64 = 0;
        let mut j_6306: i64 = 0;
        let mut w_6307: [f64; 6] = <[f64; 6]>::u();
        let mut a_6308: Ta<f64> = <Ta<f64>>::u();
        let mut x_6309: i64 = 0;
        let mut y_6310: i64 = 0;
        let mut b_6311: i64 = 0;
        let mut v_6312: f64 = f64::NAN;
        let mut m_6313: f64 = f64::NAN;
        let mut d_6314: f64 = f64::NAN;
        let mut u_6315: f64 = f64::NAN;
        let mut hi_6316: f64 = f64::NAN;
        let mut j_2_9121: i64 = 0;
        let mut j_3_9122: i64 = 0;
        let mut i_2_9124: i64 = 0;
        let mut u_2_9132: f64 = f64::NAN;
        l_6304 = 0;;
        'l1: while (l_6304 < 2) {
            'c1: {
                a_6308 = self.g_OVP_5840.get(l_6304);;
                j_6306 = 0;;
                'l2: while (j_6306 < 6) {
                    a_6308.seti(j_6306, 0);;
                    j_6306 = j_6306 + 1;
                }
                i_6305 = 0;;
                'l3: while (i_6305 < 12) {
                    w_6307 = (if (self.g_OVC_5792.get((i_6305 as f64))).some() { (self.g_OVC_5792.get((i_6305 as f64))).get(l_6304) } else { self.g_OV0_5839 });;
                    j_2_9121 = 0;;
                    'l4: while (j_2_9121 < 6) {
                        { let t0 = j_2_9121; let t1 = a_6308.get(t0); let t2 = (t1 + (S_6301.W_.r().get(i_6305) * vg(&w_6307, j_2_9121))); a_6308.set(t0, t2);  };
                        j_2_9121 = j_2_9121 + 1;
                    }
                    i_6305 = i_6305 + 1;
                }
                hi_6316 = m::max(m::max(m::max(m::max(a_6308.get(0), a_6308.get(1)), a_6308.get(2)), a_6308.get(3)), a_6308.get(4));;
                if (hi_6316 < -6.0) {
                    break 'c1;
                }
                m_6313 = (if (l_6304 != 0) { M_6303.d[28].get() } else { M_6303.d[29].get() });;
                d_6314 = self.g_DD_4030.r().getf(m_6313);;
                x_6309 = 0;;
                'l5: while (x_6309 < 128) {
                    v_6312 = (((x_6309 as f64) + (T_6302 * (if (l_6304 != 0) { 1.6 } else { 1.0 }))) + ((l_6304 * 70) as f64));;
                    j_3_9122 = (i32i(x_6309) >> (5 & 31));;
                    u_6315 = (((x_6309 - (j_3_9122 * 32)) as f64) / 32.0);;
                    u_2_9132 = ((u_6315 * u_6315) * (3.0 - (2.0 * u_6315)));;
                    b_6311 = i64f(m::round(((a_6308.get(j_3_9122) + ((a_6308.get((j_3_9122 + 1)) - a_6308.get(j_3_9122)) * u_2_9132)) + (a_6308.get(5) * (self.f_torn_737((v_6312 * 0.42)) + (0.5 * self.f_torn_737(((v_6312 * 0.17) + 40.0))))))));;
                    if (b_6311 > 45) {
                        b_6311 = 45;;
                    }
                    y_6310 = 0;;
                    'l6: while (y_6310 < b_6311) {
                        i_2_9124 = self.f_pI_615_0(x_6309, y_6310);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9124)) <= d_6314) {
                            self.g_B_4029.r().set(i_2_9124, m_6313);;
                        }
                        y_6310 = y_6310 + 1;
                    }
                    x_6309 = x_6309 + 1;
                }
            }
            l_6304 = l_6304 + 1;
        }
    }

    fn f_SKY_981(&self, S_6219: &R<S8>, M_6220: &R<S25>, Q_6221: &Arr<f64>, T_6222: f64) {
        let mut n_6223: i64 = 0;
        let mut d_6224: R<S36> = <R<S36>>::u();
        let mut u_6225: f64 = f64::NAN;
        let mut x_6226: i64 = 0;
        let mut q_6227: i64 = 0;
        q_6227 = 2;
        n_6223 = 0;;
        'l1: while (n_6223 < 5) {
            'c1: {
                d_6224 = self.g_CLOUDS_5794.get(n_6223);;
                u_6225 = S_6219.P_.r().getf(d_6224._0_.get());;
                if (u_6225 < 0.005) {
                    break 'c1;
                }
                x_6226 = i64f(m::round(((d_6224._1_.get() + (d_6224._3_.get() * m::sin(((T_6222 * 0.12) + ((n_6223 * 2) as f64))))) + (((1.0 - u_6225) * 80.0) * d_6224._4_.get()))));;
                self.f_TEAR_1007_0(((x_6226 as f64) + d_6224._5_.r()._0_.get()), (d_6224._2_.get() + d_6224._5_.r()._1_.get()), &d_6224._5_.r()._2_.get(), ((n_6223 * 7) + 1), M_6220.d[25].get(), q_6227);
                self.f_TEAR_1007_0(((x_6226 as f64) + d_6224._6_.r()._0_.get()), (d_6224._2_.get() + d_6224._6_.r()._1_.get()), &d_6224._6_.r()._2_.get(), ((n_6223 * 7) + 3), M_6220.d[26].get(), q_6227);
                self.f_TEAR_1007_0(((x_6226 as f64) + d_6224._7_.r()._0_.get()), (d_6224._2_.get() + d_6224._7_.r()._1_.get()), &d_6224._7_.r()._2_.get(), ((n_6223 * 7) + 5), M_6220.d[27].get(), q_6227);
            }
            n_6223 = n_6223 + 1;
        }
        self.f_OVER_1008(&S_6219, T_6222, &M_6220);
    }

    fn f_SAW_970(&self, u_6117: f64) -> f64 {
        let mut u_2_9032: f64 = f64::NAN;
        u_2_9032 = (u_6117 - (i64f(m::floor(u_6117)) as f64));;
        return (if (u_2_9032 < 0.72) { m::pow((u_2_9032 / 0.72), 1.7) } else { (1.0 - ((u_2_9032 - 0.72) / 0.28)) });
    }

    fn f_WATER_971(&self, S_6118: &R<S8>, M_6119: &R<S25>) {
        let l_g_WVY_5775 = self.g_WVY_5775.sl();
        let mut x_6120: i64 = 0;
        let mut y_6121: i64 = 0;
        let mut y0_6122: f64 = f64::NAN;
        let mut am_6123: f64 = f64::NAN;
        let mut b_6124: f64 = f64::NAN;
        let mut d_6125: f64 = f64::NAN;
        let mut i_6126: i64 = 0;
        let mut T_6127: f64 = f64::NAN;
        let mut u_6128: f64 = f64::NAN;
        y0_6122 = (58.0 - S_6118.mo_.get());
        am_6123 = (((2.2 * S_6118.P_.r().get(4)) + (1.1 * S_6118.P_.r().get(5))) + (0.7 * S_6118.P_.r().get(8)));
        d_6125 = self.g_DD_4030.r().getf(M_6119.d[30].get());
        T_6127 = S_6118.T_.get();
        x_6120 = 0;;
        'l1: while (x_6120 < 128) {
            b_6124 = ((y0_6122 + (0.35 * m::sin((((x_6120 as f64) * 0.33) + (T_6127 * 0.9))))) - (if (am_6123 > 0.05) { ((am_6123 * self.f_SAW_970(((((x_6120 as f64) - (T_6127 * 7.5)) / 19.0) + (0.18 * m::sin(((x_6120 as f64) * 0.05)))))) - (am_6123 * 0.35)) } else { 0.0 }));;
            if (S_6118.wam_.get() > 0.01) {
                u_6128 = (((x_6120 as f64) - S_6118.wx__.get()) / 3.6);;
                b_6124 = (b_6124 - ((1.7 * S_6118.wam_.get()) * m::exp(((-u_6128) * u_6128))));;
            }
            if (x_6120 < 50) {
                b_6124 = (b_6124 - (3.4 - (0.5 * S_6118.P_.r().get(4))));;
            }
            l_g_WVY_5775.set(x_6120, b_6124);;
            y_6121 = i64f(m::round(b_6124));;
            if (x_6120 < 34) {
                y_6121 = y_6121.max(i64f(m::ceil(((51.0 + (13.0 * m::pow(self.f_clamp_2_0((((34 - x_6120) as f64) / 14.0), 0, 1), 0.72))) - (S_6118.mo_.get() * 0.35)))));;
            }
            if ((x_6120 as f64) < (21.0 - S_6118.mo_.get())) {
                y_6121 = 64;;
            }
            'l2: while (y_6121 < 64) {
                i_6126 = self.f_pI_615_0(x_6120, y_6121);;
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6126)) <= d_6125) {
                    self.g_B_4029.r().set(i_6126, M_6119.d[30].get());;
                }
                y_6121 = y_6121 + 1;
            }
            x_6120 = x_6120 + 1;
        }
    }

    fn f_lvl_969(&self, S_6116: &R<S8>) -> i64 {
        return i64f(m::round((58.0 - S_6116.mo_.get())));
    }

    fn f_GU_966_0(&self, S_6104: &R<S8>, x_6105: i64) -> f64 {
        let mut u_6106: f64 = f64::NAN;
        u_6106 = (m::sin((((x_6105 as f64) * 0.045) - (S_6104.T_.get() * 1.05))) + (0.5 * m::sin((((x_6105 as f64) * 0.02) - (S_6104.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6106 * 0.75), 0, 1);
    }

    fn f_FCOL_973_0(&self, S_6139: &R<S8>, y_6140: i64) -> f64 {
        return ((95.0 + (if (y_6140 > 47) { (((y_6140 - 47) as f64) * 0.12) } else { 0.0 })) + (S_6139.bw__.get() * m::pow((((y_6140 - 39) as f64) / 18.0), 1.6)));
    }

    fn f_FALLS_974(&self, S_6141: &R<S8>, M_6142: &R<S25>) {
        let mut y_6143: i64 = 0;
        let mut x_6144: i64 = 0;
        let mut w_6145: f64 = f64::NAN;
        let mut c_6146: f64 = f64::NAN;
        let mut v_6147: f64 = f64::NAN;
        let mut t_6148: i64 = 0;
        let mut h_6149: f64 = f64::NAN;
        let mut T_6150: f64 = f64::NAN;
        let mut y1_6151: i64 = 0;
        let mut fl_6152: f64 = f64::NAN;
        let mut ic_6153: f64 = f64::NAN;
        let mut low_6154: bool = false;
        let mut u_6156: f64 = f64::NAN;
        let mut h_3_9060: f64 = f64::NAN;
        T_6150 = S_6141.T_.get();
        y1_6151 = (self.f_lvl_969(&S_6141) + 1);
        fl_6152 = (S_6141.fl_.get() + (0.8 * S_6141.sg_.get()));
        ic_6153 = S_6141.G_.r().get(3);
        {  let t0 = ((S_6141.gst_.get() * (0.5 + (2.6 * self.f_GU_966_0(&S_6141, 95)))) * (1.0 - ic_6153)); S_6141.bw__.set(t0); };
        y_6143 = 40;;
        'l1: while (y_6143 < y1_6151) {
            low_6154 = (y_6143 >= 47);;
            w_6145 = ((1.9 + (fl_6152 * 1.2)) + ((0.max((y_6143 - 43)) as f64) * (0.1 + (0.05 * fl_6152))));;
            c_6146 = self.f_FCOL_973_0(&S_6141, y_6143);;
            x_6144 = i64f(m::floor(((c_6146 - w_6145) - 1.0)));;
            'l2: while ((x_6144 as f64) <= ((c_6146 + w_6145) + 1.0)) {
                'c2: {
                    u_6156 = m::abs(((x_6144 as f64) - c_6146));;
                    if ((x_6144 < 91) || (x_6144 > 100)) {
                        break 'c2;
                    }
                    v_6147 = (((y_6143 as f64) - (T_6150 * ((if low_6154 { 24 } else { 19 }) as f64))) + (self.f_hsh_84_0(((x_6144 as f64) * 7.3)) * 23.0));;
                    t_6148 = i64f(m::floor((v_6147 / 4.0)));;
                    h_6149 = self.f_hsh_84_0((((t_6148 as f64) * 3.17) + ((x_6144 as f64) * 1.9)));;
                    if (((u_6156 > (w_6145 - 0.9)) && (h_6149 < 0.45)) || (u_6156 > w_6145)) {
                        break 'c2;
                    }
                    if ((ic_6153 > 0.02) && (u_6156 > (w_6145 * (1.0 - (0.72 * ic_6153))))) {
                        h_3_9060 = self.f_hsh_84_0((((x_6144 as f64) * 2.7) + (i64f(m::floor(((y_6143 as f64) / 5.0))) as f64)));;
                        if (((u_6156 > (w_6145 - 0.8)) && (y_6143 > 44)) && (h_3_9060 > 0.5)) {
                            break 'c2;
                        }
                        self.f_zs_616_0(x_6144, y_6143, (if (h_3_9060 > 0.45) { M_6142.d[31].get() } else { M_6142.d[32].get() }));
                    } else {
                        self.f_zs_616_0(x_6144, y_6143, (if (h_6149 > 0.6) { M_6142.d[33].get() } else { (if (h_6149 > 0.24) { M_6142.d[34].get() } else { M_6142.d[35].get() }) }));
                    }
                }
                x_6144 = x_6144 + 1;
            }
            y_6143 = y_6143 + 1;
        }
    }

    fn f_CHAINS_975(&self, S_6157: &R<S8>, M_6158: &R<S25>) {
        let mut i_6159: i64 = 0;
        let mut u_6160: f64 = f64::NAN;
        let mut s_6161: f64 = f64::NAN;
        let mut n_6162: i64 = 0;
        let mut a_6163: f64 = f64::NAN;
        n_6162 = 0;;
        'l1: while (n_6162 < 2) {
            a_6163 = ((1.0 + ((0.5 * m::sin(((S_6157.T_.get() * 1.1) + (n_6162 as f64)))) * (0.3 + S_6157.gst_.get()))) + ((1.3 * S_6157.gst_.get()) * self.f_GU_966_0(&S_6157, 44)));;
            i_6159 = 0;;
            'l2: while (i_6159 <= 18) {
                u_6160 = ((i_6159 as f64) / 18.0);;
                s_6161 = (((4.0 * u_6160) * (1.0 - u_6160)) * a_6163);;
                self.f_zs_616_0(i64f(m::round((49.0 - ((if (n_6162 != 0) { 7.5 } else { 13.0 }) * u_6160)))), i64f(m::round(((((if (n_6162 != 0) { 33 } else { 32 }) as f64) + (((49 - (if (n_6162 != 0) { 33 } else { 32 })) as f64) * u_6160)) + s_6161))), M_6158.d[36].get());
                i_6159 = i_6159 + 1;
            }
            n_6162 = n_6162 + 1;
        }
        self.f_zr_617_3(49, 32, 1, 2, M_6158.d[36].get());
    }

    fn f_BELL_976(&self, S_6164: &R<S8>, M_6165: &R<S25>) {
        let mut r_6166: f64 = f64::NAN;
        let mut u_6167: f64 = f64::NAN;
        let mut q_6168: i64 = 0;
        r_6166 = ((0.9 * S_6164.P_.r().get(5)) + S_6164.P_.r().get(4));
        u_6167 = (m::sin((S_6164.bl__.get() * 2.5)) * r_6166);
        q_6168 = (if (u_6167 > 0.45) { 1 } else { (if (u_6167 < (-0.45)) { (-1) } else { 0 }) });
        self.f_zr_617_3(55, 27, 2, 1, M_6165.d[36].get());
        if !(q_6168 != 0) {
            self.f_zr_617_3(55, 28, 2, 1, M_6165.d[37].get());
            self.f_zr_617_3(54, 29, 4, 2, M_6165.d[37].get());
            self.f_zr_617_3(53, 31, 6, 1, M_6165.d[37].get());
            self.f_zr_617_3(55, 32, 2, 1, M_6165.d[36].get());
        } else {
            self.f_zs_616_0((if (q_6168 > 0) { 55 } else { 56 }), 28, M_6165.d[37].get());
            self.f_zr_617_3((if (q_6168 > 0) { 55 } else { 54 }), 28, 3, 1, M_6165.d[37].get());
            self.f_zr_617_3((if (q_6168 > 0) { 55 } else { 53 }), 29, 4, 1, M_6165.d[37].get());
            self.f_zr_617_3((if (q_6168 > 0) { 56 } else { 53 }), 30, 3, 1, M_6165.d[37].get());
            self.f_zr_617_3((if (q_6168 > 0) { 54 } else { 57 }), 30, 2, 1, M_6165.d[37].get());
            self.f_zr_617_3((if (q_6168 > 0) { 54 } else { 56 }), 31, 3, 1, M_6165.d[37].get());
            self.f_zs_616_0((if (q_6168 > 0) { 54 } else { 57 }), 32, M_6165.d[36].get());
        }
    }

    fn f_GU_966_1(&self, S_6104: &R<S8>, x_6105: f64) -> f64 {
        let mut u_6106: f64 = f64::NAN;
        u_6106 = (m::sin(((x_6105 * 0.045) - (S_6104.T_.get() * 1.05))) + (0.5 * m::sin(((x_6105 * 0.02) - (S_6104.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6106 * 0.75), 0, 1);
    }

    fn f_BRZ_967_0(&self, S_6107: &R<S8>, x_6108: f64) -> f64 {
        let mut u_6109: f64 = f64::NAN;
        u_6109 = ((x_6108 - S_6107.bx_.get()) / 9.0);
        return (S_6107.bz_.get() * m::exp(((-u_6109) * u_6109)));
    }

    fn f_zs_616_1(&self, x_4141: i64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8136: i64 = 0;
        let mut y_2_8137: i64 = 0;
        x_2_8136 = x_4141;;
        y_2_8137 = i64f(m::floor(y_4142));;
        if ((((x_2_8136 < 0) || (y_2_8137 < 0)) || (x_2_8136 >= 128)) || (y_2_8137 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8137 * 136) + x_2_8136) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_TREE_978(&self, S_6175: &R<S8>, M_6176: &R<S25>, p_6177: &R<S40>, n_6178: i64) {
        let mut h_6179: f64 = f64::NAN;
        let mut j_6180: i64 = 0;
        let mut y_6181: f64 = f64::NAN;
        let mut u_6182: f64 = f64::NAN;
        let mut w_6183: f64 = f64::NAN;
        let mut x_6184: f64 = f64::NAN;
        let mut a_6185: i64 = 0;
        let mut b_6186: i64 = 0;
        let mut c_6187: i64 = 0;
        let mut m_6188: f64 = f64::NAN;
        let mut l_6189: f64 = f64::NAN;
        let mut d_6190: f64 = f64::NAN;
        let mut bd_6191: f64 = f64::NAN;
        let mut f_6192: f64 = f64::NAN;
        let mut e_6193: i64 = 0;
        let mut sn_6194: f64 = f64::NAN;
        h_6179 = p_6177._2_.get();
        m_6188 = M_6176.dg(p_6177._4_.get());
        l_6189 = M_6176.dg(self.st.cat(p_6177._4_.get(), Sym(110)));
        d_6190 = M_6176.dg(self.st.cat(p_6177._4_.get(), Sym(102)));
        bd_6191 = (((((S_6175.gst_.get() * (0.4 + (2.7 * self.f_GU_966_1(&S_6175, p_6177._0_.get())))) * h_6179) / 13.0) + (((2.6 * self.f_BRZ_967_0(&S_6175, p_6177._0_.get())) * h_6179) / 13.0)) + (((0.35 * m::sin(((S_6175.T_.get() * 1.1) + ((n_6178 as f64) * 1.7)))) * h_6179) / 13.0));
        f_6192 = p_6177._5_.get();
        sn_6194 = ((S_6175.sn__.get() * 1.2) + (0.3 * S_6175.G_.r().get(10)));
        if !tr(f_6192) {
            self.f_zr_617_4(i64f(m::round(p_6177._0_.get())), (p_6177._1_.get() - 2.0), 1, 2, M_6176.d[38].get());
        }
        j_6180 = (if tr(f_6192) { 0 } else { 1 });;
        'l1: while ((j_6180 as f64) < h_6179) {
            y_6181 = ((p_6177._1_.get() - 1.0) - (j_6180 as f64));;
            u_6182 = ((j_6180 as f64) / (h_6179 - 1.0));;
            x_6184 = (p_6177._0_.get() + ((bd_6191 * u_6182) * u_6182));;
            w_6183 = (if tr(f_6192) { (((p_6177._3_.get() * (1.0 - u_6182)) * (0.72 + (0.5 * (1.0 - (((j_6180 % 3) as f64) / 2.0))))) + 0.3) } else { ((p_6177._3_.get() * m::pow(m::sin((3.141592653589793 * m::min(1.0, (((1.0 - u_6182) * 0.86) + 0.1)))), 0.7)) * (0.86 + (0.3 * self.f_hsh_84_0((((j_6180 as f64) * 2.3) + (n_6178 as f64)))))) });;
            a_6185 = i64f(m::round((x_6184 - w_6183)));;
            b_6186 = i64f(m::round((x_6184 + w_6183)));;
            c_6187 = i64f(m::round((x_6184 + (w_6183 * 0.35))));;
            e_6193 = a_6185;;
            'l2: while (e_6193 <= b_6186) {
                self.f_zs_616_1(e_6193, y_6181, (if (((((sn_6194 > 0.15) && (if tr(f_6192) { (((j_6180 % 3) < 2) && (self.f_hsh_84_0((((j_6180 as f64) * 1.7) + (n_6178 as f64))) < sn_6194)) } else { (self.f_hsh_84_0((((i64f(m::floor((((j_6180 + 1) as f64) / 3.0))) as f64) * 3.1) + ((n_6178 as f64) * 1.7))) < (sn_6194 * 0.42)) })) && (e_6193 <= c_6187)) && (e_6193 > (a_6185 - (if tr(f_6192) { 1 } else { 0 })))) && ((e_6193 as f64) < (((a_6185 + 1) as f64) + (2.4 * sn_6194)))) { (if (tr(f_6192) || (e_6193 > (a_6185 + 1))) { M_6176.d[39].get() } else { M_6176.d[40].get() }) } else { (if ((e_6193 as f64) < (x_6184 - (w_6183 * 0.25))) { l_6189 } else { (if (e_6193 > c_6187) { d_6190 } else { m_6188 }) }) }));
                e_6193 = e_6193 + 1;
            }
            j_6180 = j_6180 + 1;
        }
    }

    fn f_BRZ_967_1(&self, S_6107: &R<S8>, x_6108: i64) -> f64 {
        let mut u_6109: f64 = f64::NAN;
        u_6109 = (((x_6108 as f64) - S_6107.bx_.get()) / 9.0);
        return (S_6107.bz_.get() * m::exp(((-u_6109) * u_6109)));
    }

    fn f_zs_616_2(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8136: i64 = 0;
        let mut y_2_8137: i64 = 0;
        x_2_8136 = i64f(m::floor(x_4141));;
        y_2_8137 = i64f(m::floor(y_4142));;
        if ((((x_2_8136 < 0) || (y_2_8137 < 0)) || (x_2_8136 >= 128)) || (y_2_8137 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8137 * 136) + x_2_8136) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_BANK_979(&self, S_6195: &R<S8>, M_6196: &R<S25>) {
        let mut x_6197: i64 = 0;
        let mut i_6198: i64 = 0;
        let mut h_6199: i64 = 0;
        let mut w_6200: f64 = f64::NAN;
        let mut p_6201: [f64; 2] = <[f64; 2]>::u();
        let mut j_6202: i64 = 0;
        let mut n_6203: f64 = f64::NAN;
        let mut u_6204: f64 = f64::NAN;
        let mut sn_6205: f64 = f64::NAN;
        let mut w_3_9075: i64 = 0;
        let mut w_4_9076: f64 = f64::NAN;
        let mut j_3_9078: i64 = 0;
        let mut i_2_9079: i64 = 0;
        let mut p_3_9081: [f64; 3] = <[f64; 3]>::u();
        sn_6205 = S_6195.sn__.get();
        x_6197 = 0;;
        'l1: while (x_6197 < 29) {
            'c1: {
                if (((self.f_hsh_84_0(((x_6197 as f64) * 1.9)) < 0.2) || (sn_6205 > (0.35 + (0.55 * self.f_hsh_84_0(((x_6197 as f64) * 2.9)))))) || ((x_6197 > 18) && (x_6197 < 23))) {
                    break 'c1;
                }
                h_6199 = (1 + i64f(m::floor(((self.f_hsh_84_0(((x_6197 as f64) * 4.7)) * 3.0) * (1.0 - (0.6 * sn_6205))))));;
                w_6200 = (((S_6195.gst_.get() * (0.3 + (1.6 * self.f_GU_966_0(&S_6195, x_6197)))) + (1.9 * self.f_BRZ_967_1(&S_6195, x_6197))) + (0.4 * m::sin(((S_6195.T_.get() * 1.3) + ((x_6197 as f64) * 0.5)))));;
                j_6202 = 0;;
                'l2: while (j_6202 < h_6199) {
                    self.f_zs_616_0(i64f(m::round(((x_6197 as f64) + ((w_6200 * (j_6202 as f64)) / 3.0)))), (54 - j_6202), (if (j_6202 == (h_6199 - 1)) { M_6196.d[41].get() } else { M_6196.d[42].get() }));
                    j_6202 = j_6202 + 1;
                }
            }
            x_6197 = x_6197 + 1;
        }
        i_6198 = 0;;
        'l3: while (i_6198 < 6) {
            'c3: {
                p_6201 = self.g_FLW_5790.get(i_6198);;
                if (sn_6205 > (0.25 + (0.1 * (i_6198 as f64)))) {
                    break 'c3;
                }
                w_3_9075 = i64f(m::round((((0.6 * S_6195.gst_.get()) * self.f_GU_966_1(&S_6195, p_6201[0])) + (1.2 * self.f_BRZ_967_0(&S_6195, p_6201[0])))));;
                self.f_zr_617_5((p_6201[0] + (w_3_9075 as f64)), p_6201[1], 2, 1, (if ((i_6198 % 2) != 0) { M_6196.d[43].get() } else { M_6196.d[44].get() }));
                self.f_zs_616_2(p_6201[0], (p_6201[1] + 1.0), M_6196.d[45].get());
            }
            i_6198 = i_6198 + 1;
        }
        i_2_9079 = 0;;
        'l4: while (i_2_9079 < 5) {
            p_3_9081 = self.g_REED_5789.get(i_2_9079);;
            n_6203 = p_3_9081[2];;
            w_4_9076 = (((S_6195.gst_.get() * (0.4 + (2.2 * self.f_GU_966_1(&S_6195, p_3_9081[0])))) + (2.6 * self.f_BRZ_967_0(&S_6195, p_3_9081[0]))) + (0.5 * m::sin(((S_6195.T_.get() * 0.9) + ((i_2_9079 as f64) * 1.3)))));;
            j_3_9078 = 0;;
            'l5: while ((j_3_9078 as f64) < n_6203) {
                u_6204 = ((j_3_9078 as f64) / n_6203);;
                self.f_zs_616_1(i64f(m::round((p_3_9081[0] + ((w_4_9076 * u_6204) * u_6204)))), (p_3_9081[1] - (j_3_9078 as f64)), (if (i_2_9079 > 3) { M_6196.d[41].get() } else { (if ((j_3_9078 as f64) > (n_6203 - 4.0)) { M_6196.d[46].get() } else { (if ((i_2_9079 % 2) != 0) { M_6196.d[42].get() } else { M_6196.d[45].get() }) }) }));
                j_3_9078 = j_3_9078 + 1;
            }
            if ((sn_6205 > 0.5) && (i_2_9079 < 4)) {
                self.f_zs_616_1(i64f(m::round((p_3_9081[0] + w_4_9076))), (p_3_9081[1] - n_6203), M_6196.d[39].get());
            }
            i_2_9079 = i_2_9079 + 1;
        }
    }

    fn f_zl_621_0(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8150: i64 = 0;
        th_2_8150 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = (((th_2_8150 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8150 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_3(x_4183, y_4184, th_2_8150, th_2_8150, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_WHEEL_972(&self, S_6129: &R<S8>, M_6130: &R<S25>) {
        let l_g_WVY_5775 = self.g_WVY_5775.sl();
        let mut i_6131: i64 = 0;
        let mut a_6132: f64 = f64::NAN;
        let mut s_6133: f64 = f64::NAN;
        let mut c_6134: f64 = f64::NAN;
        let mut x_6135: i64 = 0;
        let mut y_6136: i64 = 0;
        let mut d_6137: f64 = f64::NAN;
        let mut j_6138: i64 = 0;
        let mut y_3_9038: i64 = 0;
        let mut x_3_9040: i64 = 0;
        let mut x_4_9041: i64 = 0;
        let mut i_2_9043: i64 = 0;
        let mut i_3_9044: i64 = 0;
        let mut a_3_9046: f64 = f64::NAN;
        let mut s_3_9048: f64 = f64::NAN;
        let mut c_3_9050: f64 = f64::NAN;
        if !(self.g_RING_5779.len() != 0) {
            y_6136 = (-9);;
            'l1: while (y_6136 <= 9) {
                x_6135 = (-9);;
                'l2: while (x_6135 <= 9) {
                    d_6137 = m::sqrt((((x_6135 * x_6135) + (y_6136 * y_6136)) as f64));;
                    if ((d_6137 < (8.0 + 0.2)) && (d_6137 > (8.0 - 1.7))) {
                        let _ = { let t0 = self.g_RING_5779.clone(); t0.push((x_6135 as f64)); t0.push((y_6136 as f64)); t0.len() };
                    }
                    x_6135 = x_6135 + 1;
                }
                y_6136 = y_6136 + 1;
            }
        }
        i_6131 = 0;;
        'l3: while (i_6131 < 4) {
            a_6132 = (S_6129.wa_.get() + (((i_6131 as f64) * 3.141592653589793) / 4.0));;
            s_6133 = m::sin(a_6132);;
            c_6134 = m::cos(a_6132);;
            self.f_zl_621_0((116.0 - (s_6133 * 6.0)), (53.0 - (c_6134 * 6.0)), (116.0 + (s_6133 * 6.0)), (53.0 + (c_6134 * 6.0)), M_6130.d[47].get(), 1);
            i_6131 = i_6131 + 1;
        }
        i_2_9043 = 0;;
        'l4: while (i_2_9043 < self.g_RING_5779.len()) {
            self.f_zs_616_2((116.0 + self.g_RING_5779.get(i_2_9043)), (53.0 + self.g_RING_5779.get((i_2_9043 + 1))), M_6130.d[48].get());
            i_2_9043 = (i_2_9043 + 2);;
        }
        i_3_9044 = 0;;
        'l5: while (i_3_9044 < 12) {
            a_3_9046 = (S_6129.wa_.get() + (((i_3_9044 as f64) * 3.141592653589793) / 6.0));;
            s_3_9048 = m::sin(a_3_9046);;
            c_3_9050 = m::cos(a_3_9046);;
            x_3_9040 = i64f(m::round(((116.0 + (s_3_9048 * 8.6)) - 0.5)));;
            y_3_9038 = i64f(m::round(((53.0 + (c_3_9050 * 8.6)) - 0.5)));;
            self.f_zr_617_3(x_3_9040, y_3_9038, 2, 2, M_6130.d[49].get());
            self.f_zs_616_0(i64f(m::round((116.0 + (s_3_9048 * 7.0)))), i64f(m::round((53.0 + (c_3_9050 * 7.0)))), M_6130.d[47].get());
            i_3_9044 = i_3_9044 + 1;
        }
        self.f_zr_617_3((116 - 1), (53 - 1), 3, 3, M_6130.d[50].get());
        self.f_zs_616_0(116, 53, M_6130.d[49].get());
        x_4_9041 = (116 - 10);;
        'l6: while (x_4_9041 < (116 + 11)) {
            j_6138 = (i64f(m::round(l_g_WVY_5775.get(x_4_9041))) + 1);;
            'l7: while (j_6138 < 64) {
                self.f_zs_616_0(x_4_9041, j_6138, M_6130.d[51].get());
                j_6138 = j_6138 + 1;
            }
            x_4_9041 = x_4_9041 + 1;
        }
    }

    fn f_zr_617_7(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8138: i64 = 0;
        let mut y_2_8139: i64 = 0;
        x_2_8138 = x_4145;;
        y_2_8139 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8138 + i_4151), (y_2_8139 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621_1(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8150: f64 = f64::NAN;
        th_2_8150 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = ((th_2_8150 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8150 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_7(x_4183, y_4184, th_2_8150, th_2_8150, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_BOAT_977(&self, S_6169: &R<S8>, M_6170: &R<S25>) {
        let l_g_WVY_5775 = self.g_WVY_5775.sl();
        let mut x_6171: i64 = 0;
        let mut y_6172: i64 = 0;
        let mut r_6173: f64 = f64::NAN;
        let mut t_6174: i64 = 0;
        r_6173 = m::sin((S_6169.T_.get() * 0.8));
        x_6171 = i64f(m::round((80.0 + (0.8 * m::sin((S_6169.T_.get() * 0.37))))));;
        y_6172 = i64f(m::round((((l_g_WVY_5775.get(x_6171) + 1.2) - (0.3 * S_6169.P_.r().get(4))) + (0.3 * r_6173))));;
        t_6174 = (if ((l_g_WVY_5775.get((x_6171 - 6)) - l_g_WVY_5775.get((x_6171 + 6))) > 1.1) { 1 } else { (if ((l_g_WVY_5775.get((x_6171 - 6)) - l_g_WVY_5775.get((x_6171 + 6))) < (-1.1)) { (-1) } else { 0 }) });;
        self.f_zr_617_3((x_6171 - 7), ((y_6172 - 1) - t_6174), 7, 1, M_6170.d[52].get());
        self.f_zr_617_3(x_6171, ((y_6172 - 1) + t_6174), 8, 1, M_6170.d[52].get());
        self.f_zs_616_0((x_6171 + 7), ((y_6172 - 2) + t_6174), M_6170.d[52].get());
        self.f_zs_616_0((x_6171 - 7), ((y_6172 - 2) - t_6174), M_6170.d[52].get());
        self.f_zr_617_3((x_6171 - 6), y_6172, 13, 1, M_6170.d[53].get());
        self.f_zr_617_3((x_6171 - 5), (y_6172 + 1), 11, 1, M_6170.d[53].get());
        self.f_zr_617_3((x_6171 - 3), (y_6172 + 2), 7, 1, M_6170.d[54].get());
        self.f_zl_621_1(72, 55, (x_6171 - 7), ((y_6172 - 2) - t_6174), M_6170.d[55].get(), f64::NAN);
    }

    fn f_SHUTTERS_983(&self, S_6241: &R<S8>, M_6242: &R<S25>) {
        let mut i_6243: i64 = 0;
        let mut w_6244: [f64; 4] = <[f64; 4]>::u();
        let mut h_6245: i64 = 0;
        i_6243 = 2;
        'l1: while (i_6243 < 14) {
            if ((i_6243 % 3) != 0) {
                w_6244 = self.g_WINS_5762.get(i_6243);
                h_6245 = i64f(m::round((w_6244[3] * self.f_clamp_2_0(((S_6241.sht_.get() * 2.0) - ((i_6243 as f64) / 14.0)), 0, 1))));
                if (h_6245 != 0) {
                    self.f_zr_617_2(w_6244[0], w_6244[1], w_6244[2], h_6245, M_6242.d[56].get());
                }
            }
            i_6243 = i_6243 + 1;
        }
    }

    fn f_CASTLE_982(&self, k_6228: &R<S12>, S_6229: &R<S8>, M_6230: &R<S25>) {
        let mut Q_6231: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6232: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6233: f64 = f64::NAN;
        let mut pg_6234: f64 = f64::NAN;
        let mut i_6235: i64 = 0;
        let mut q_6236: i64 = 0;
        let mut c_6237: Arr<f64> = <Arr<f64>>::u();
        let mut u_6238: f64 = f64::NAN;
        let mut h_6239: f64 = f64::NAN;
        let mut y_6240: f64 = f64::NAN;
        let mut i_2_9092: i64 = 0;
        let mut q_3_9094: f64 = f64::NAN;
        Q_6231 = S_6229.W_.get();
        w3_6232 = k_6228.w3_.get();
        dt_6233 = k_6228.dt_.get();
        pg_6234 = S_6229.wi_.get();
        self.g_EDGE__5796.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5797.clone());;
        let _ = self.f_hour_921(&S_6229, w3_6232);
        i_6235 = 0;;
        'l1: while (i_6235 < 12) {
            q_6236 = (if ((i_6235 as f64) == pg_6234) { 1 } else { 0 });;
            { let t0 = S_6229.Ld_.get(); let t1 = i_6235; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6236 as f64) - S_6229.Ld_.r().get(i_6235)), ((-dt_6233) / 12.0), (dt_6233 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6229.P_.get(); let t5 = i_6235; let t6 = self.f_smooth01_150(S_6229.Ld_.r().get(i_6235), 0.28, 1.0); t4.set(t5, t6); };
            { let t7 = S_6229.Gd_.get(); let t8 = i_6235; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6236 as f64) - S_6229.Gd_.r().get(i_6235)), ((-dt_6233) / 18.0), (dt_6233 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6229.G_.get(); let t12 = i_6235; let t13 = self.f_smooth01_150(S_6229.Gd_.r().get(i_6235), 0.3, 1.0); t11.set(t12, t13); };
            i_6235 = i_6235 + 1;
        }
        S_6229.sno_.set((S_6229.G_.r().get(3) + (0.5 * S_6229.G_.r().get(10))));;
        {  let t14 = self.f_ap_920_0(S_6229.sn__.get(), S_6229.G_.r().get(3), dt_6233); S_6229.sn__.set(t14); };
        k_6228.sa_.set(0.001);;
        {  let t15 = self.f_clamp_2_0(((k_6228.wf_.get() - 0.32) * 2.6), 0, 1); S_6229.wd_.set(t15); };
        self.f_WORKS_968(&S_6229, dt_6233);
        c_6237 = S_6229.P_.get();;
        u_6238 = ((((((c_6237.get(1) + c_6237.get(2)) + c_6237.get(8)) + c_6237.get(9)) + c_6237.get(10)) + c_6237.get(4)) + c_6237.get(3));;
        h_6239 = self.f_smooth01_150(u_6238, 0.2, 0.9);;
        q_3_9094 = self.f_smooth01_150(((u_6238 + c_6237.get(7)) + (c_6237.get(11) * 0.6)), 0.05, 0.8);;
        S_6229.dsc_.r().set(4, (1.0 - q_3_9094));;
        S_6229.dsc_.r().set(0, ((34.0 + (((21 - 34) as f64) * w3_6232[1])) - ((7.0 * c_6237.get(11)) * (1.0 - w3_6232[1]))));;
        S_6229.mx__.set((34.0 - (7.0 * c_6237.get(11))));;
        y_6240 = (((23.0 * w3_6232[0]) + (40.0 * w3_6232[1])) + (70.0 * w3_6232[2]));;
        S_6229.dsc_.r().set(1, ((y_6240 + (((h_6239 * 24.0) + (c_6237.get(11) * 9.0)) * w3_6232[1])) - ((h_6239 * 6.0) * w3_6232[0])));;
        { let t16 = S_6229.dsc_.get(); let t17 = ((1.0 - self.f_smooth01_150(c_6237.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150(u_6238, 0.9, 1.0))); t16.set(2, t17); };
        { let t18 = S_6229.dsc_.get(); let t19 = ((23.0 + (46.0 * (1.0 - self.f_smooth01_150(w3_6232[2], 0.45, 1.0)))) - ((h_6239 * 6.0) * w3_6232[2])); t18.set(3, t19); };
        self.f_SKYB_980(&S_6229, &M_6230);
        if !false {
            self.f_SKY_981(&S_6229, &M_6230, &Q_6231, S_6229.T_.get());
        }
        self.f_WATER_971(&S_6229, &M_6230);
        self.f_FALLS_974(&S_6229, &M_6230);
        self.f_CHAINS_975(&S_6229, &M_6230);
        self.f_BELL_976(&S_6229, &M_6230);
        i_2_9092 = 0;;
        'l2: while (i_2_9092 < self.g_TREES_5787.len()) {
            self.f_TREE_978(&S_6229, &M_6230, &self.g_TREES_5787.get(i_2_9092), i_2_9092);
            i_2_9092 = i_2_9092 + 1;
        }
        self.f_BANK_979(&S_6229, &M_6230);
        self.f_WHEEL_972(&S_6229, &M_6230);
        self.f_BOAT_977(&S_6229, &M_6230);
        if (S_6229.sht_.get() > 0.02) {
            self.f_SHUTTERS_983(&S_6229, &M_6230);
        }
    }

    fn f_anon_962(&self, k_6093: &R<S12>, S_6094: &R<S8>, M_6095: &R<S25>) {
        self.f_CASTLE_982(&k_6093, &S_6094, &M_6095);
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
        let mut cx_2_8286: i64 = 0;
        let mut cy_2_8287: i64 = 0;
        let mut col_2_8288: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8291: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8286 = i64f(m::round(cx_4487));;
        cy_2_8287 = i64f(m::round(cy_4488));;
        col_2_8288 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8287 - r_4489));
        y1_4493 = 63.min((cy_2_8287 + r_4489));
        x0_4494 = 0.max((cx_2_8286 - r_4489));
        x1_4495 = 127.min((cx_2_8286 + r_4489));
        R_4496 = (col_2_8288.get(0) * a_4490);
        G_4497 = (col_2_8288.get(1) * a_4490);
        Q_4498 = (col_2_8288.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8286) * (x_4499 - cx_2_8286)) + ((y_4500 - cy_2_8287) * (y_4500 - cy_2_8287)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8291 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8291))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8291))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8291))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_985(&self, M_6246: &R<S25>) {
        self.g_SKYM_5800.r().setif(M_6246.d[0].get(), 1);;
    }

    fn f_anon_986(&self, M_6246: &R<S25>) {
        self.g_SKYM_5800.r().setif(M_6246.d[1].get(), 1);;
    }

    fn f_anon_987(&self, M_6246: &R<S25>) {
        self.g_SKYM_5800.r().setif(M_6246.d[2].get(), 1);;
    }

    fn f_anon_988(&self, M_6246: &R<S25>) {
        self.g_SKYM_5800.r().setif(M_6246.d[3].get(), 1);;
    }

    fn f_anon_989(&self, M_6246: &R<S25>) {
        self.g_SKYM_5800.r().setif(M_6246.d[4].get(), 1);;
    }

    fn f_anon_990(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[5].get(), 1);;
    }

    fn f_anon_991(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[6].get(), 1);;
    }

    fn f_anon_992(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[7].get(), 1);;
    }

    fn f_anon_993(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[8].get(), 1);;
    }

    fn f_anon_994(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[9].get(), 2);;
    }

    fn f_anon_995(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[10].get(), 2);;
    }

    fn f_anon_996(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[11].get(), 2);;
    }

    fn f_anon_997(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[12].get(), 2);;
    }

    fn f_anon_998(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[13].get(), 2);;
    }

    fn f_anon_999(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[14].get(), 2);;
    }

    fn f_anon_1000(&self, M_6246: &R<S25>) {
        self.g_GND_5804.r().setif(M_6246.d[15].get(), 2);;
    }

    fn f_TABLES_984(&self, M_6246: &R<S25>) {
        let l_g_FGA_5806 = self.g_FGA_5806.sl();
        let mut q_6247: Sym = Sym(0);
        let mut x_6248: i64 = 0;
        let mut y_6249: i64 = 0;
        let mut c_6250: Arr<f64> = <Arr<f64>>::u();
        let mut i_6251: i64 = 0;
        let mut d_6252: f64 = f64::NAN;
        let mut d_3_9099: f64 = f64::NAN;
        let mut d_4_9100: f64 = f64::NAN;
        let mut d_5_9101: f64 = f64::NAN;
        self.g_SKYM_5800.set(Ta::<u8>::new(256.0));;
        self.g_CAP_5801.set(Ta::<u8>::new(256.0));;
        self.g_GND_5804.set(Ta::<u8>::new(256.0));;
        self.g_PER_5803.set(Ta::<u8>::new(256.0));;
        self.g_WALL_5814.set(Ta::<u8>::new(256.0));;
        self.g_LITC_5802.set(Ta::<f32>::new(768.0));;
        self.f_anon_985(&M_6246); self.f_anon_986(&M_6246); self.f_anon_987(&M_6246); self.f_anon_988(&M_6246); self.f_anon_989(&M_6246);
        self.f_anon_990(&M_6246); self.f_anon_991(&M_6246); self.f_anon_992(&M_6246); self.f_anon_993(&M_6246);
        self.f_anon_994(&M_6246); self.f_anon_995(&M_6246); self.f_anon_996(&M_6246); self.f_anon_997(&M_6246); self.f_anon_998(&M_6246); self.f_anon_999(&M_6246); self.f_anon_1000(&M_6246);
        self.g_GND_5804.r().setif(M_6246.d[16].get(), 3);;
        { let t6 = self.g_GND_5804.get(); let t7 = M_6246.d[17].get(); let t8 = { let t3 = self.g_GND_5804.get(); let t4 = M_6246.d[18].get(); let t5 = { let t0 = self.g_GND_5804.get(); let t1 = M_6246.d[19].get(); let t2 = 4; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); t5 }; t6.setif(t7, t8); };
        let t9 = M_6246.clone();
        'l1: for k_ in t9.ord.keys(&[Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268)]) {
            let on_ = match k_ { _ => !t9.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6247 = k_;
                if self.g_PAP_5742.dg(q_6247).some() {
                    d_6252 = self.g_DEP_5746.dg(q_6247);;
                    l_g_FGA_5806.setf(M_6246.dg(q_6247), (if (d_6252 < 0.4) { 0.0 } else { { let t10 = self.g_FOGA_5813.dg(q_6247); if tr(t10) { t10 } else { 1.0 } } }));;
                    self.g_WALL_5814.r().setif(M_6246.dg(q_6247), (if ((d_6252 > 2.3) && !tr(self.g_FOGA_5813.dg(q_6247))) { 1 } else { 0 }));;
                    self.g_CAP_5801.r().setif(M_6246.dg(q_6247), (if re_test("^(twt|gh|ght|bw|kpt|arc|brg|cht|flm|fll|lmp|bob|whr|r[12k][sl]?|quy)$", &self.st.str(q_6247)) { 1 } else { 0 }));;
                    c_6250 = self.f_C_1(&{ let t11 = self.g_PAP_5742.dg(q_6247)._1_.get(); if t11.some() { t11 } else { Arr::of(vec![128.0, 128.0, 128.0]) } });;
                    self.g_LITC_5802.r().setf((M_6246.dg(q_6247) * 3.0), m::min(255.0, ((c_6250.get(0) * 1.02) + 8.0)));;
                    self.g_LITC_5802.r().setf(((M_6246.dg(q_6247) * 3.0) + 1.0), (c_6250.get(1) * 0.88));;
                    self.g_LITC_5802.r().setf(((M_6246.dg(q_6247) * 3.0) + 2.0), (c_6250.get(2) * 0.7));;
                    self.g_PER_5803.r().setif(M_6246.dg(q_6247), (if (re_test("^(b3l?|g[12]l?|bnk|bnl)$", &self.st.str(q_6247)) || re_test("^(r[12k][sl]?|f[12].?|t1.?|cav)$", &self.st.str(q_6247))) { 3 } else { (if ((d_6252 >= 4.2) && !re_test("^(wat|wtf|wf.|ice.)$", &self.st.str(q_6247))) { 1 } else { (if ((d_6252 >= 2.3) && !re_test("^(wat|wtf|wf.|ice.)$", &self.st.str(q_6247))) { 2 } else { 0 }) }) }));;
                }
        }
        self.g_LMX_5805.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6249 = 0;;
        'l2: while (y_6249 < 64) {
            x_6248 = 0;;
            'l3: while (x_6248 < 128) {
                i_6251 = ((y_6249 * 128) + x_6248);;
                d_3_9099 = self.f_clamp_2_0((1.1 - (m::sqrt(((((x_6248 as f64) - 55.5) * ((x_6248 as f64) - 55.5)) + (((y_6249 - 38) * (y_6249 - 38)) as f64))) / 22.0)), 0, 1);;
                d_4_9100 = m::max(d_3_9099, self.f_clamp_2_0((1.05 - (m::sqrt((((((x_6248 - 116) * (x_6248 - 116)) as f64) * 0.8) + (((y_6249 - 41) * (y_6249 - 41)) as f64))) / 26.0)), 0, 1));;
                d_5_9101 = m::max(d_4_9100, (0.7 * self.f_clamp_2_0((1.5 - (m::sqrt((((((x_6248 - 82) * (x_6248 - 82)) as f64) * 0.6) + (((y_6249 - 29) * (y_6249 - 29)) as f64))) / 24.0)), 0, 1)));;
                self.g_LMX_5805.r().set(i_6251, d_5_9101);;
                x_6248 = x_6248 + 1;
            }
            y_6249 = y_6249 + 1;
        }
    }

    fn f_MIX3_923(&self, f_5915: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_5916: &R<S8>, w3_5917: [f64; 3]) -> Arr<f64> {
        let mut i_5918: i64 = 0;
        let mut h_5919: i64 = 0;
        let mut r_5920: [f64; 3] = <[f64; 3]>::u();
        let mut c_5921: Arr<f64> = <Arr<f64>>::u();
        let mut s_5922: f64 = f64::NAN;
        let mut w_5923: f64 = f64::NAN;
        r_5920 = [0.1, 0.1, 0.1];
        s_5922 = 1e-7;
        i_5918 = 0;;
        'l1: while (i_5918 < 12) {
            if (S_5916.W_.r().get(i_5918) > 0.02) {
                h_5919 = 0;;
                'l2: while (h_5919 < 3) {
                    'c2: {
                        w_5923 = (S_5916.W_.r().get(i_5918) * vg(&w3_5917, h_5919));;
                        if (w_5923 < 0.01) {
                            break 'c2;
                        }
                        c_5921 = (f_5915.f())(self, (i_5918 as f64), (h_5919 as f64));;
                        {  let t0 = r_5920[0]; let t1 = (t0 + (c_5921.get(0) * w_5923)); r_5920[0] = t1;  };
                        {  let t2 = r_5920[1]; let t3 = (t2 + (c_5921.get(1) * w_5923)); r_5920[1] = t3;  };
                        {  let t4 = r_5920[2]; let t5 = (t4 + (c_5921.get(2) * w_5923)); r_5920[2] = t5;  };
                        s_5922 = (s_5922 + w_5923);;
                    }
                    h_5919 = h_5919 + 1;
                }
            }
            i_5918 = i_5918 + 1;
        }
        return Arr::<f64>::of(vec![(r_5920[0] / s_5922), (r_5920[1] / s_5922), (r_5920[2] / s_5922)]);
    }

    fn f_SCOL_924(&self, k_5924: Sym, S_5925: &R<S8>, w3_5926: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_923(&{ let k_5924 = k_5924.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5927: f64 = a0_; let mut h_5928: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_5927))).atf(h_5928).dg(k_5924));
 } }); FnV::of(r_) }, &S_5925, w3_5926);
    }

    fn f_inZone_140_0(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7206: i64 = 0;
        let mut y_2_7207: i64 = 0;
        x_2_7206 = x_1314;;
        y_2_7207 = y_1315;;
        return (((((x_2_7206 >= 0) && (y_2_7207 >= 0)) && (x_2_7206 < 128)) && (y_2_7207 < 64)) && (l_g_ZONE_130.geti(((y_2_7207 * 128) + x_2_7206)) == 1));
    }

    fn f_blend_922_0(&self, o_5912: i64, c_5913: [f64; 3], a_5914: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5912; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5913[0] - (l_g_fb_5.geti(o_5912) as f64)) * a_5914)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5912 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5913[1] - (l_g_fb_5.geti((o_5912 + 1)) as f64)) * a_5914)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5912 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5913[2] - (l_g_fb_5.geti((o_5912 + 2)) as f64)) * a_5914)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_1023(&self, S_6409: &R<S8>, a_6410: f64) {
        let mut i_6411: i64 = 0;
        let mut r_6412: RngF = <RngF>::u();
        let mut x_6413: i64 = 0;
        let mut y_6414: i64 = 0;
        let mut b_6415: f64 = f64::NAN;
        r_6412 = RngF::of(47.0);
        i_6411 = 0;;
        'l1: while (i_6411 < 84) {
            'c1: {
                x_6413 = i64f(m::floor((r_6412.clone().next() * 128.0)));;
                y_6414 = i64f(m::floor((r_6412.clone().next() * 38.0)));;
                b_6415 = r_6412.clone().next();;
                if (self.f_inZone_140_0(x_6413, y_6414) && (b_6415 < 0.55)) {
                    break 'c1;
                }
                if (((x_6413 - 34).abs() < 8) && ((y_6414 - 23).abs() < 8)) {
                    break 'c1;
                }
                if !(self.g_SKYM_5800.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6413, y_6414))) != 0) {
                    break 'c1;
                }
                self.f_blend_922_0((((y_6414 * 128) + x_6413) * 3), self.g_STC_5811, ((a_6410 * (0.4 + (0.5 * b_6415))) * (0.8 + (0.2 * m::sin(((S_6409.T_.get() * 0.7) + (b_6415 * 40.0)))))));
                if ((((b_6415 > 0.93) && !self.f_inZone_140_0(x_6413, y_6414)) && (x_6413 < 126)) && (self.g_SKYM_5800.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_6413 + 1), y_6414))) != 0)) {
                    self.f_blend_922_0(((((y_6414 * 128) + x_6413) + 1) * 3), self.g_STC_5811, (a_6410 * 0.5));
                }
            }
            i_6411 = i_6411 + 1;
        }
    }

    fn f_blend_922_1(&self, o_5912: i64, c_5913: &Arr<f64>, a_5914: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5912; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5913.get(0) - (l_g_fb_5.geti(o_5912) as f64)) * a_5914)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5912 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5913.get(1) - (l_g_fb_5.geti((o_5912 + 1)) as f64)) * a_5914)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5912 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5913.get(2) - (l_g_fb_5.geti((o_5912 + 2)) as f64)) * a_5914)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_1010(&self, c_6323: &Arr<f64>, a_6324: f64, x0_6325: i64, y0_6326: i64, rx_6327: i64, ry_6328: i64) {
        let mut x_6329: i64 = 0;
        let mut y_6330: i64 = 0;
        let mut u_6331: f64 = f64::NAN;
        let mut o_6332: i64 = 0;
        y_6330 = 4;;
        'l1: while (y_6330 < 47) {
            x_6329 = 0;; o_6332 = ((y_6330 * 128) * 3);;
            'l2: while (x_6329 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6329, y_6330))) > 0.3) {
                        break 'c2;
                    }
                    u_6331 = (1.0 - m::sqrt((((((x_6329 - x0_6325) * (x_6329 - x0_6325)) as f64) / ((rx_6327 * rx_6327) as f64)) + ((((y_6330 - y0_6326) * (y_6330 - y0_6326)) as f64) / ((ry_6328 * ry_6328) as f64)))));;
                    if (u_6331 > 0.0) {
                        self.f_blend_922_1(o_6332, &c_6323, (a_6324 * m::min(1.0, (u_6331 * 1.4))));
                    }
                }
                x_6329 = x_6329 + 1; o_6332 = (o_6332 + 3);;
            }
            y_6330 = y_6330 + 1;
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

    fn f_make_595(&self, c_3777: &R<S47>) -> R<S22> {
        let mut f_3778: R<S22> = <R<S22>>::u();
        f_3778 = R::new(S22 { m_: JC::new(<R<S48>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(270)) { 1.0 } else { (if (c_3777.size_.get() == Sym(271)) { 0.66 } else { (if (c_3777.size_.get() == Sym(272)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7965: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7965 = (K_3783 - 1);;
        'l2: while (i_2_7965 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7965) * ((i_2_7965 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7965);;
            o_3795.set(i_2_7965, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7965 = i_2_7965 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(273) } };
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
        let mut j_2_7949: i64 = 0;
        let mut f_2_7950: f64 = f64::NAN;
        let mut g_2_7951: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7950 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7951 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7949 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7950)) + (l_g_NZ_3703.get((a_3745 + j_2_7949)) * f_2_7950)) * (1.0 - g_2_7951)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7950)) + (l_g_NZ_3703.get((b_3746 + j_2_7949)) * f_2_7950)) * g_2_7951));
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
        let mut m_3824: R<S48> = <R<S48>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_7968: i64 = 0;
        let mut y_3_7969: i64 = 0;
        let mut y_4_7970: i64 = 0;
        let mut y_5_7971: i64 = 0;
        let mut y_6_7972: i64 = 0;
        let mut x_3_7974: i64 = 0;
        let mut x_4_7975: i64 = 0;
        let mut x_5_7976: i64 = 0;
        let mut d_3_7978: f64 = f64::NAN;
        let mut c_3_7980: i64 = 0;
        let mut c_4_7981: i64 = 0;
        let mut c_5_7982: i64 = 0;
        let mut b_3_7984: f64 = f64::NAN;
        let mut a_3_7986: f64 = f64::NAN;
        let mut a_4_7987: f64 = f64::NAN;
        let mut i_3_7989: i64 = 0;
        let mut i_4_7990: i64 = 0;
        let mut i_5_7991: i64 = 0;
        let mut p_3_7993: i64 = 0;
        let mut p_4_7994: f64 = f64::NAN;
        let mut j_3_7996: i64 = 0;
        let mut j_4_7997: i64 = 0;
        let mut q_3_7999: i64 = 0;
        let mut q_4_8000: f64 = f64::NAN;
        let mut g_3_8002: i64 = 0;
        let mut g_4_8003: f64 = f64::NAN;
        let mut g_5_8004: f64 = f64::NAN;
        let mut g_6_8005: f64 = f64::NAN;
        let mut g_7_8006: f64 = f64::NAN;
        let mut g_8_8007: f64 = f64::NAN;
        let mut e_3_8009: f64 = f64::NAN;
        let mut e_4_8010: R<S49> = <R<S49>>::u();
        let mut hi_3_8013: f64 = f64::NAN;
        let mut lo_3_8015: f64 = f64::NAN;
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
                g_3_8002 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8002, (a_3813 / d_3816));;
                    H_3822.set(g_3_8002, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8002, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8009 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8009 > 1.01) {
            i_3_7989 = 0;;
            'l5: while (i_3_7989 < A_3821.len()) {
                { let t0 = i_3_7989; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_7989) - 0.45) * e_3_8009)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7989; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_7989) - 0.4) * e_3_8009)), 0, 1); U_3823.set(t2, t3); };
                i_3_7989 = i_3_7989 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S48 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S49>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7974 = 0;;
        'l6: while (x_3_7974 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7974; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7974; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7968 = 0;;
            'l7: while (y_2_7968 < h_3806) {
                if (A_3821.get(((((y_2_7968 + 1) * s_3807) + x_3_7974) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7974) < 0) {
                        m_3824.ty_.r().seti(x_3_7974, y_2_7968);;
                    }
                    m_3824.by_.r().seti(x_3_7974, y_2_7968);;
                }
                y_2_7968 = y_2_7968 + 1;
            }
            x_3_7974 = x_3_7974 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S49>>::of(vec![]));;
        i_4_7990 = 0;;
        'l8: while (i_4_7990 < 2) {
            c_3_7980 = 0;; y_3_7969 = 1;;
            'l9: while (y_3_7969 <= h_3806) {
                if (A_3821.get(((y_3_7969 * s_3807) + (if (i_4_7990 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7980 = c_3_7980 + 1;
                }
                y_3_7969 = y_3_7969 + 1;
            }
            q_3_7999 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7990; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7980 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_7980 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8010 = R::new(S49 { p_: JC::new(Ta::<i32>::new(((q_3_7999 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7999 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7999 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7999 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8010.clone());
            d_3_7978 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7990 * 40) as f64));;
            x_4_7975 = 0;;
            'l10: while (x_4_7975 < q_3_7999) {
                u_3802 = (((x_4_7975 as f64) + 0.5) / (q_3_7999 as f64));;
                j_3_7996 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7975 as f64) * 1.35)))));;
                if (i_4_7990 != 0) {
                    j_3_7996 = ((w_3805 - 1) - j_3_7996);;
                }
                g_4_8003 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7986 = self.f_cl_590_1((m::pow(g_4_8003, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7975 as f64) * 0.17) / sx_3803) + d_3_7978), 3.0) * 2.0) + self.f_nz_591(((((x_4_7975 as f64) * 0.45) / sx_3803) + d_3_7978), 9.0))))), 0.05, 1);;
                a_4_7987 = (1.0 - ((1.0 - a_3_7986) * m::min(1.0, ((x_4_7975 as f64) / 3.0))));;
                b_3_7984 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7975 as f64) * 0.09) / sx_3803) + d_3_7978), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7970 = (h_3806 - 1);;
                'l11: while (y_4_7970 >= 0) {
                    if (A_3821.get(((((y_4_7970 + 1) * s_3807) + j_3_7996) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7970 as f64);;
                        }
                        lo_3826 = (y_4_7970 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7970 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7970 = y_4_7970 - 1;
                }
                if ((x_4_7975 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7975 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8010.m_.r().set(x_4_7975, (0.85 * m::min(1.0, (((x_4_7975 + 1) as f64) / 4.0))));;
                y_5_7971 = 0;;
                'l12: while (y_5_7971 < h_3806) {
                    'c12: {
                        g_5_8004 = (b_3_7984 + ((((y_5_7971 as f64) + 0.5) - b_3_7984) / (if ((y_5_7971 as f64) < b_3_7984) { a_4_7987 } else { (0.2 + (0.8 * a_4_7987)) })));;
                        p_3_7993 = i64f(m::floor(g_5_8004));;
                        if (((p_3_7993 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7993 > (-5))) {
                            p_3_7993 = 0;;
                        }
                        c_4_7981 = ((y_5_7971 * q_3_7999) + x_4_7975);;
                        if ((p_3_7993 < 0) || (p_3_7993 >= h_3806)) {
                            e_4_8010.k_.r().seti(c_4_7981, 0);;
                            break 'c12;
                        }
                        e_4_8010.p_.r().seti(c_4_7981, ((p_3_7993 * w_3805) + j_3_7996));;
                        g_6_8005 = ((0.5 + (self.f_nz_591((((((x_4_7975 as f64) * 0.1) / sx_3803) + ((y_5_7971 as f64) * 0.05)) + d_3_7978), ((((y_5_7971 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7975 as f64) * 0.31) / sx_3803) + d_3_7978), ((((y_5_7971 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8010.k_.get(); let t15 = c_4_7981; let t16 = self.f_cl_590_0((((g_6_8005 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7993 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8010.k_.get(); let t18 = c_4_7981; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7975 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8006 = self.f_cl_590_0((((p_3_7993 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8010.v_.get(); let t22 = c_4_7981; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8006)) + (0.4 * self.f_nz_591(((((x_4_7975 as f64) * 0.13) / sx_3803) + d_3_7978), ((((y_5_7971 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7990 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7971 = y_5_7971 + 1;
                }
                x_4_7975 = x_4_7975 + 1;
            }
            i_4_7990 = i_4_7990 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7991 = 0;;
        'l13: while (i_5_7991 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7991)) {
                y_6_7972 = 0;;
                'l14: while (y_6_7972 < h_3806) {
                    'c14: {
                        x_5_7976 = 0;;
                        'l15: while ((x_5_7976 < w_3805) && (A_3821.get((((y_6_7972 + 1) * s_3807) + (if (i_5_7991 != 0) { (w_3805 - x_5_7976) } else { (x_5_7976 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7972 * w_3805) + (if (i_5_7991 != 0) { ((w_3805 - 1) - x_5_7976) } else { x_5_7976 })), 1);;
                            x_5_7976 = x_5_7976 + 1;
                        }
                        if (x_5_7976 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7997 = 0;;
                        'l16: while ((j_4_7997 < 26) && ((x_5_7976 + j_4_7997) < w_3805)) {
                            c_5_7982 = (if (i_5_7991 != 0) { (((w_3805 - 1) - x_5_7976) - j_4_7997) } else { (x_5_7976 + j_4_7997) });;
                            g_8_8007 = ((0.45 + (self.f_nz_591(((((c_5_7982 as f64) * 0.09) / sx_3803) + ((i_5_7991 * 40) as f64)), ((((y_6_7972 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7982 as f64) * 0.3) / sx_3803), ((((y_6_7972 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7972 * w_3805) + c_5_7982); let t26 = m::max(m_3824.F_.r().get(((y_6_7972 * w_3805) + c_5_7982)), (1.0 - self.f_cl_590_0((((j_4_7997 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8007, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7972 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7982 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_7972 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7997 = j_4_7997 + 1;
                        }
                    }
                    y_6_7972 = y_6_7972 + 1;
                }
            }
            i_5_7991 = i_5_7991 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7994 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8000 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7994) + (((v3_3801 - 0.5) * q_4_8000) * 0.4)));;
        lo_3_8015 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8013 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8015 = { let a_ = f_3796.rest_.get(); hi_3_8013 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8015, hi_3_8013))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S48> = <R<S48>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8016: f64 = f64::NAN;
        let mut p_2_8017: i64 = 0;
        let mut p_3_8018: f64 = f64::NAN;
        let mut p_4_8019: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8020: i64 = 0;
        let mut a_3_8021: f64 = f64::NAN;
        let mut u_2_8022: f64 = f64::NAN;
        let mut u_3_8023: f64 = f64::NAN;
        let mut u_4_8024: f64 = f64::NAN;
        let mut i_3_8026: i64 = 0;
        let mut k_3_8028: f64 = f64::NAN;
        let mut k_4_8029: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8016 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8016 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8016) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8016);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8016);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8016 < 0.004)) {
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
        if ((w_2_8016 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8016 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8020 = 0;;
            'l1: while (a_2_8020 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8020 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8017 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8017 > 0) && ((p_2_8017 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8017) - m_3838.ty_.r().geti(p_2_8017)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8020 = a_2_8020 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8018 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8018) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8018) as f64)) + (((m_3838.by_.r().getif(p_3_8018) - m_3838.ty_.r().getif(p_3_8018)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8021 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8019 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8019 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8026 = 0;;
            'l2: while (i_3_8026 < p_4_8019.len()) {
                'c2: {
                    u_2_8022 = (f_3830.ub_.get() - p_4_8019.at(i_3_8026)[0]);;
                    if (u_2_8022 < 0.0) {
                        break 'c2;
                    }
                    u_3_8023 = ((if (u_2_8022 < 0.07) { (u_2_8022 / 0.07) } else { m::exp(((-(u_2_8022 - 0.07)) * 4.2)) }) * p_4_8019.at(i_3_8026)[1]);;
                    if (u_3_8023 >= a_3_8021) {
                        a_3_8021 = u_3_8023;;
                        {  let t16 = ((if (((i_3_8026 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8026) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8026 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8026 = i_3_8026 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8024 = ((f_3830.ub_.get() - p_4_8019.at(1)[0]) - 0.03);;
                k_3_8028 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8024 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8024 < k_3_8028) { 1.0 } else { m::exp(((-(u_4_8024 - k_3_8028)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8029 = (self.f_cl_590_0(((w_2_8016 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8021 < 0.02) { 1e-9 } else { (a_3_8021 * k_4_8029) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8029)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_926(&self, nm_5929: Sym, S_5930: &R<S8>, w3_5931: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_923(&{ let nm_5929 = nm_5929.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_5932: f64 = a0_; let mut h_5933: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5744.dg(w_.g_WXN_4055.getf(i_5932))).dg(nm_5929)).getf(h_5933));
 } }); FnV::of(r_) }, &S_5930, w3_5931);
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
        let mut u_2_8046: f64 = f64::NAN;
        let mut u_4_8048: f64 = f64::NAN;
        let mut n_2_8050: i64 = 0;
        let mut n_3_8051: i64 = 0;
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
                n_2_8050 = 0;;
                'l3: while (n_2_8050 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8050), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8050) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8050) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8050) * hw_3877[2])));;
                    n_2_8050 = n_2_8050 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8046 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8046)) + (self.f_lum_601(&b_3886) * u_2_8046)));;
                    n_3_8051 = 0;;
                    'l4: while (n_3_8051 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8051) * (1.0 - u_2_8046)) + (b_3886.get(n_3_8051) * u_2_8046)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8051); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8051))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8051 = n_3_8051 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8048 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8048)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8048)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8048)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S22>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S48> = <R<S48>>::u();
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
        let mut q_2_8033: f64 = f64::NAN;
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
                    q_2_8033 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8033) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8033 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8033 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8033 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8033) * a_3862) + (H_3849.getf((q_2_8033 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8033 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8033 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8033) * a_3862) + (U_3850.getf((q_2_8033 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8033 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8033 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S48> = <R<S48>>::u();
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
        let mut m_3919: R<S48> = <R<S48>>::u();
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
        let mut lean_2_8069: f64 = f64::NAN;
        let mut run_2_8070: i64 = 0;
        let mut x_3_8072: i64 = 0;
        let mut k_3_8074: i64 = 0;
        let mut k_4_8075: f64 = f64::NAN;
        let mut k_5_8076: i64 = 0;
        let mut k_6_8077: i64 = 0;
        let mut k_7_8078: i64 = 0;
        let mut y0_3_8080: f64 = f64::NAN;
        let mut g_3_8082: f64 = f64::NAN;
        let mut n_3_8084: f64 = f64::NAN;
        let mut y_3_8087: f64 = f64::NAN;
        let mut y_4_8088: i64 = 0;
        let mut v_3_8090: f64 = f64::NAN;
        let mut v_4_8091: f64 = f64::NAN;
        let mut xx_2_8092: f64 = f64::NAN;
        let mut d_2_8093: i64 = 0;
        let mut i_3_8095: i64 = 0;
        let mut bn_3_8097: i64 = 0;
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
        x_3_8072 = best_3939;;
        k_3_8074 = (x_3_8072 - X_3915);;
        y0_3_8080 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8074) as f64));;
        g_3_8082 = self.f_gnd_603_0(&f_3914, x_3_8072);;
        f_3914.bx_.set((x_3_8072 as f64));;
        f_3914.by_.set(y0_3_8080);;
        n_3_8084 = (g_3_8082 - y0_3_8080);;
        lean_2_8069 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8090 = 0.0;;
        run_2_8070 = 0;;
        xx_3941 = (x_3_8072 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8087 = (y0_3_8080 - 3.0);;
        'l3: while (y_3_8087 < g_3_8082) {
            if ({ let o_ = run_2_8070; run_2_8070 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8072 as f64))) > (3.0 + (n_3_8084 * 0.2))) { (if (xx_3941 > (x_3_8072 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8075 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8090 = (((d_3928 as f64) * (if (k_4_8075 < 0.3) { 0.2 } else { (if (k_4_8075 < 0.65) { 0.5 } else { (if (k_4_8075 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8069);;
                run_2_8070 = (if ((v_3_8090 * v_3_8090) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8090), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8076 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8087, (if (y_3_8087 < y0_3_8080) { (0.35 + (0.2 * ((y_3_8087 - y0_3_8080) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8076 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8076 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8076) {
                    self.f_put_606(bn_3932, y_3_8087, (if (y_3_8087 < y0_3_8080) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8076 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8087, v_3_8090]);
            y_3_8087 = y_3_8087 + 1.0;
        }
        bn_3_8097 = (if (n_3_8084 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8095 = 0;;
        'l5: while (i_3_8095 < bn_3_8097) {
            'c5: {
                k_6_8077 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8095 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8097 as f64))) * n_3_8084))));;
                if (k_6_8077 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8077)[0];;
                by_3934 = S_3937.at(k_6_8077)[1];;
                d_2_8093 = (if ((i_3_8095 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8093 = (-d_2_8093);;
                }
                len_3935 = m::min(((g_3_8082 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8084)))) as f64));;
                v_4_8091 = ((d_2_8093 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8092 = (bx_3933 + (d_2_8093 as f64));;
                y_4_8088 = 1;;
                'l6: while ((y_4_8088 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8092)), (by_3934 + (y_4_8088 as f64)), (0.72 - ((0.5 * (y_4_8088 as f64)) / len_3935)), &f_3914);
                    k_7_8078 = i64f(m::round(xx_2_8092));;
                    xx_2_8092 = (xx_2_8092 + (v_4_8091 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8092)) - k_7_8078)).abs() > 1) && ((y_4_8088 as f64) < len_3935)) {
                        self.f_put_606((k_7_8078 + d_2_8093), (by_3934 + (y_4_8088 as f64)), (0.66 - ((0.5 * (y_4_8088 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8088 = y_4_8088 + 1;
                }
            }
            i_3_8095 = i_3_8095 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6800: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6800 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6800; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6800) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6800 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6800 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6800 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6800 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8105: f64 = f64::NAN;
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
                    q_2_8105 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8105)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8105)), (hb_3965 + ((246.0 - hb_3965) * q_2_8105)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S22>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S48> = <R<S48>>::u();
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
        let mut E_4005: R<S49> = <R<S49>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8107: f64 = f64::NAN;
        let mut R_2_8108: f64 = f64::NAN;
        let mut x_3_8111: f64 = f64::NAN;
        let mut x_4_8112: f64 = f64::NAN;
        let mut v_3_8114: f64 = f64::NAN;
        let mut v_4_8115: f64 = f64::NAN;
        let mut v_5_8116: f64 = f64::NAN;
        let mut v_6_8117: f64 = f64::NAN;
        let mut v_7_8118: f64 = f64::NAN;
        let mut v_8_8119: f64 = f64::NAN;
        let mut y_3_8121: f64 = f64::NAN;
        let mut y_4_8122: f64 = f64::NAN;
        let mut E_2_8124: R<S49> = <R<S49>>::u();
        let mut q_2_8125: f64 = f64::NAN;
        let mut p_3_8127: f64 = f64::NAN;
        let mut j_3_8130: f64 = f64::NAN;
        let mut i_3_8134: f64 = f64::NAN;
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
            R_2_8108 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8114 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8108);;
                if (v_3_8114 > 0.0) {
                    v_3_8114 = (v_3_8114 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8114) * v_3_8114)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8121 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8121 < h_3985) && ((y_3_8121 + Y_3987) < f_3974.y1_.get())) && ((y_3_8121 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8121 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8111 = xa_4000;;
            'l4: while (x_3_8111 < xb_4001) {
                'c4: {
                    e_2_8107 = 0.0;;
                    if ((x_3_8111 < 0.0) || (x_3_8111 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8111 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8111 < 0.0) { (((y_3_8121 * L_4006) - 1.0) - x_3_8111) } else { (((y_3_8121 * M_4007) + x_3_8111) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8107 = E_4005.m_.r().getf((if (x_3_8111 < 0.0) { (-1.0 - x_3_8111) } else { (x_3_8111 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8121 * w_3984) + x_3_8111);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8111 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8111));;
                            } else {
                                if (x_3_8111 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8111 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8121 + Y_3987) * bw_3976) + x_3_8111) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8115 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8107 != 0.0) {
                        v_4_8115 = (v_4_8115 + ((E_4005.v_.r().getf(q_3997) - v_4_8115) * e_2_8107));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8111 + 50.0)) * m_3982.gy_.r().getf(y_3_8121));;
                        v_4_8115 = (v_4_8115 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8115))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8116 = ((((i64f(m::floor(((v_4_8115 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8116 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8116 = 7.99;;
                        }
                        k_3996 = (v_5_8116 - ((i32f(v_5_8116) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8116) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8115) | i32i(0));;
                        v_4_8115 = (v_4_8115 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8115 } else { (if (v_4_8115 > 0.68) { ((v_4_8115 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8117 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8117 = (v_6_8117 + ((hz_4010.get(0) - v_6_8117) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8117 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8118 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8118 = (v_7_8118 + ((hz_4010.get(1) - v_7_8118) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8118 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8119 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8119 = (v_8_8119 + ((hz_4010.get(2) - v_8_8119) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8119 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8111 = x_3_8111 + 1.0;
            }
            y_3_8121 = y_3_8121 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8122 = f_3974.y0_.get();;
            'l5: while (y_4_8122 < Y_3987) {
                x_4_8112 = f_3974.x0_.get();;
                'l6: while (x_4_8112 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8127 = (x_4_8112 - (X_3986 as f64));;
                        if ((p_3_8127 < (-L_4006)) || (p_3_8127 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8127 < 0.0) || (p_3_8127 >= w_3984)) {
                            E_2_8124 = m_3982.en_.r().get((if (p_3_8127 < 0.0) { 0 } else { 1 }));;
                            q_2_8125 = (if (p_3_8127 < 0.0) { (-1.0 - p_3_8127) } else { (p_3_8127 - w_3984) });;
                            if ((E_2_8124.k_.r().getf(q_2_8125) * m_3982.a_.r().get(E_2_8124.p_.r().getif(q_2_8125))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8127) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8130 = (((y_4_8122 * bw_3976) + x_4_8112) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8130 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8134 = (((Y_3987 * bw_3976) + x_4_8112) * 3.0);;
                        buf_3975.setif(j_3_8130, buf_3975.getif(i_3_8134));;
                        buf_3975.setif((j_3_8130 + 1.0), buf_3975.getif((i_3_8134 + 1.0)));;
                        buf_3975.setif((j_3_8130 + 2.0), buf_3975.getif((i_3_8134 + 2.0)));;
                    }
                    x_4_8112 = x_4_8112 + 1.0;
                }
                y_4_8122 = y_4_8122 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1025(&self, S_6430: &R<S8>, M_6431: &R<S25>, w3_6432: [f64; 3], T_6433: f64, dt_6434: f64) {
        let l_g_SKYMASK_5847 = self.g_SKYMASK_5847.sl();
        let mut f_6435: R<S22> = <R<S22>>::u();
        let mut x_6436: i64 = 0;
        let mut y_6437: i64 = 0;
        let mut i_6438: i64 = 0;
        let mut j_6439: i64 = 0;
        let mut c_6440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6435 = { let t0 = S_6430.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S47 { id_: Cell::new(Sym(269)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(1.0), base_: Cell::new(25.0), ground_: Cell::new(37.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([2.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(270)) })); S_6430.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6435, self.f_smooth01_150(S_6430.Ld_.r().get(11), 0.0, 0.45), T_6433);
        {  let t2 = (if (S_6430.dfa_.get().is_nan()) { ((if tr(f_6435.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6430.dfa_.get() + ((if tr(f_6435.on_.get()) { (-dt_6434) } else { dt_6434 }) / 1.5)), 0, 1) }); S_6430.dfa_.set(t2); };
        if !tr(f_6435.on_.get()) {
            return;
        }
        y_6437 = 0;; j_6439 = 0;;
        'l1: while (y_6437 < 40) {
            x_6436 = 0;; i_6438 = self.f_pI_615_0(0, y_6437);;
            'l2: while (x_6436 < 128) {
                l_g_SKYMASK_5847.seti(j_6439, self.g_SKYM_5800.r().geti(self.g_B_4029.r().geti(i_6438)));;
                x_6436 = x_6436 + 1; i_6438 = i_6438 + 1; j_6439 = j_6439 + 1;
            }
            y_6437 = y_6437 + 1;
        }
        c_6440 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6441: f64 = b0_;         return self.f_PCOL_926(self.st.cat(Sym(274), self.st.num(n_6441)), &S_6430, w3_6432);
 });;
        let _ = c_6440.clone().push(self.f_mix_4(&c_6440.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6435, &self.g_fb_5, 128.0, 64.0, w3_6432, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_924(Sym(117), &S_6430, w3_6432), self.f_SCOL_924(Sym(105), &S_6430, w3_6432)]), &c_6440, &self.g_SKYMASK_5847);
    }

    fn f_L_DISC_1011(&self, cx_6333: f64, cy_6334: f64, R_6335: f64, c_6336: &Arr<f64>, h_6337: &Arr<f64>, a_6338: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6339: i64 = 0;
        let mut y_6340: i64 = 0;
        let mut d_6341: f64 = f64::NAN;
        let mut o_6342: i64 = 0;
        let mut q_6343: f64 = f64::NAN;
        let mut cx_2_9142: i64 = 0;
        let mut cy_2_9143: i64 = 0;
        cx_2_9142 = i64f(m::round(cx_6333));;
        cy_2_9143 = i64f(m::round(cy_6334));;
        if (a_6338 < 0.02) {
            return;
        }
        y_6340 = 0.max((cy_2_9143 - 10));;
        'l1: while ((y_6340 <= (cy_2_9143 + 10)) && (y_6340 < 48)) {
            x_6339 = 0.max((cx_2_9142 - 10));;
            'l2: while (x_6339 <= 127.min((cx_2_9142 + 10))) {
                'c2: {
                    d_6341 = m::sqrt(((((x_6339 - cx_2_9142) * (x_6339 - cx_2_9142)) + ((y_6340 - cy_2_9143) * (y_6340 - cy_2_9143))) as f64));;
                    if ((d_6341 > (R_6335 + 3.0)) || !(self.g_SKYM_5800.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6339, y_6340))) != 0)) {
                        break 'c2;
                    }
                    o_6342 = (((y_6340 * 128) + x_6339) * 3);;
                    if (d_6341 <= (R_6335 + 0.3)) {
                        self.f_blend_922_1(o_6342, &c_6336, a_6338);
                    } else {
                        if (d_6341 <= (R_6335 + 1.8)) {
                            self.f_blend_922_1(o_6342, &h_6337, (a_6338 * 0.7));
                        } else {
                            q_6343 = (1.0 - ((0.1 * a_6338) * self.g_S_DAY_5838.get()));;
                            { let t0 = o_6342; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6343); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6342 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6343); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (o_6342 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6343 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                }
                x_6339 = x_6339 + 1;
            }
            y_6340 = y_6340 + 1;
        }
    }

    fn f_L_SNOWG_1005(&self, c_6276: &Arr<f64>, c2_6277: &Arr<f64>, u_6278: f64) {
        let mut x_6279: i64 = 0;
        let mut y_6280: i64 = 0;
        let mut i_6281: i64 = 0;
        let mut g_6282: i64 = 0;
        y_6280 = 34;; i_6281 = self.f_pI_615_0(0, 34);;
        'l1: while (y_6280 < 64) {
            x_6279 = 0;;
            'l2: while (x_6279 < 128) {
                'c2: {
                    g_6282 = self.g_GND_5804.r().geti(self.g_B_4029.r().geti(i_6281));;
                    if !(g_6282 != 0) {
                        break 'c2;
                    }
                    self.f_blend_922_1((((y_6280 * 128) + x_6279) * 3), &(if (((g_6282 == 2) && (((x_6279 + (y_6280 * 2)) % 19) < 5)) || ((g_6282 == 1) && (y_6280 > 56))) { c2_6277.clone() } else { c_6276.clone() }), ((if (g_6282 == 4) { 0.5 } else { 0.93 }) * u_6278));
                }
                x_6279 = x_6279 + 1; i_6281 = i_6281 + 1;
            }
            y_6280 = y_6280 + 1; i_6281 = (i_6281 + (136 - 128));;
        }
    }

    fn f_L_CAP_1004(&self, c_6268: &Arr<f64>, u_6269: f64) {
        let mut x_6270: i64 = 0;
        let mut y_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        let mut q_6273: i64 = 0;
        let mut d_6274: f64 = f64::NAN;
        let mut a_6275: f64 = f64::NAN;
        y_6271 = 1;; i_6272 = self.f_pI_615_0(0, 1);;
        'l1: while (y_6271 < 63) {
            x_6270 = 0;;
            'l2: while (x_6270 < 128) {
                'c2: {
                    q_6273 = self.g_B_4029.r().geti(i_6272);;
                    if (!(self.g_CAP_5801.r().geti(q_6273) != 0) || (self.g_DRY_5756.r().geti(((y_6271 * 128) + x_6270)) != 0)) {
                        break 'c2;
                    }
                    d_6274 = self.g_DD_4030.r().get(q_6273);;
                    a_6275 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6272 - 136))) < (d_6274 - 0.02)) { 0.96 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6272 - (2 * 136)))) < (d_6274 - 0.02)) { 0.7 } else { 0.0 }) });;
                    if tr(a_6275) {
                        self.f_blend_922_1((((y_6271 * 128) + x_6270) * 3), &c_6268, (a_6275 * u_6269));
                    }
                }
                x_6270 = x_6270 + 1; i_6272 = i_6272 + 1;
            }
            y_6271 = y_6271 + 1; i_6272 = (i_6272 + (136 - 128));;
        }
    }

    fn f_pd2_648_0(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_blend_922_2(&self, o_5912: f64, c_5913: &Arr<f64>, a_5914: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5912; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5913.get(0) - (l_g_fb_5.getif(o_5912) as f64)) * a_5914)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5912 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5913.get(1) - (l_g_fb_5.getif((o_5912 + 1.0)) as f64)) * a_5914)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5912 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5913.get(2) - (l_g_fb_5.getif((o_5912 + 2.0)) as f64)) * a_5914)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_ROOF_1041(&self, S_6545: &R<S8>, M_6546: &R<S25>, dt_6547: f64, c_6548: &Arr<Arr<f64>>, hi_6549: &Arr<f64>) {
        let mut n_6550: i64 = 0;
        let mut r_6551: R<S30> = <R<S30>>::u();
        let mut q_6552: R<S23> = <R<S23>>::u();
        let mut j_6553: i64 = 0;
        let mut x_6554: i64 = 0;
        let mut w_6555: f64 = f64::NAN;
        let mut sn_6556: f64 = f64::NAN;
        let mut sl_6557: bool = false;
        let mut sh_6558: f64 = f64::NAN;
        let mut t_6559: f64 = f64::NAN;
        let mut a_6560: f64 = f64::NAN;
        let mut L_6561: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut y_6562: i64 = 0;
        let mut o_6563: f64 = f64::NAN;
        let mut d_6564: f64 = f64::NAN;
        let mut x_3_9225: f64 = f64::NAN;
        let mut j_3_9227: i64 = 0;
        let mut j_4_9228: i64 = 0;
        let mut y_3_9230: f64 = f64::NAN;
        let mut t_3_9232: f64 = f64::NAN;
        w_6555 = (((S_6545.P_.r().get(2) * 0.55) + (S_6545.P_.r().get(8) * 0.8)) + (S_6545.P_.r().get(4) * 0.5));
        sn_6556 = m::max(S_6545.G_.r().get(3), (0.62 * S_6545.G_.r().get(10)));
        sl_6557 = (S_6545.G_.r().get(10) > S_6545.G_.r().get(3));
        n_6550 = 0;;
        'l1: while (n_6550 < 6) {
            'c1: {
                r_6551 = self.g_ROOFS_5759.get(n_6550);;
                q_6552 = S_6545.rs_.r().get(n_6550);;
                L_6561 = r_6551.r_.get();;
                if (w_6555 > 0.03) {
                    x_6554 = 0;;
                    'l2: while (x_6554 < (if (n_6550 == 5) { 6 } else { 4 })) {
                        j_6553 = 0;;
                        'l3: while (j_6553 < 3) {
                            'c3: {
                                y_6562 = (i64f(m::floor((((S_6545.T_.get() * (7.0 + (self.f_hsh_84_1((x_6554 + (n_6550 * 3))) * 3.0))) + (self.f_hsh_84_0((((x_6554 as f64) * 3.1) + (n_6550 as f64))) * 20.0)) % (r_6551.h_.get() + 6.0)))) - j_6553);;
                                if ((y_6562 < 1) || ((y_6562 as f64) >= r_6551.h_.get())) {
                                    break 'c3;
                                }
                                t_6559 = ((((x_6554 as f64) + 0.5) + (0.3 * self.f_hsh_84_1((x_6554 + n_6550)))) / ((if (n_6550 == 5) { 6 } else { 4 }) as f64));;
                                self.f_pd2_648_0(((L_6561.at(y_6562)[1] + 1.0) + (t_6559 * ((L_6561.at(y_6562)[2] - L_6561.at(y_6562)[1]) - 1.0))), L_6561.at(y_6562)[0], (if (n_6550 < 4) { 3.15 } else { 5.055 }), &hi_6549, (w_6555 * (0.95 - ((j_6553 as f64) * 0.22))));
                            }
                            j_6553 = j_6553 + 1;
                        }
                        x_6554 = x_6554 + 1;
                    }
                }
                if (sn_6556 < 0.02) {
                    q_6552.s_.set(-1.0);;
                    q_6552.c_.set(1.0);;
                    break 'c1;
                }
                if ((sn_6556 > 0.6) || (S_6545.G_.r().get(10) > 0.8)) {
                    {  let t0 = q_6552.t_.get(); let t1 = (t0 - (dt_6547 * (if sl_6557 { 1.5 } else { 1.0 }))); q_6552.t_.set(t1);  };
                }
                if ((q_6552.t_.get() < 0.0) && (q_6552.s_.get() < 0.0)) {
                    q_6552.s_.set(0.0);;
                    q_6552.t_.set(31.0);;
                }
                if (q_6552.s_.get() >= 0.0) {
                    {  let t2 = q_6552.s_.get(); let t3 = (t2 + (dt_6547 / 1.5)); q_6552.s_.set(t3);  };
                    if (((q_6552.s_.get() > 0.25) && (q_6552.s_.get() < 0.95)) && (self.f_rU_134() < (dt_6547 * 46.0))) {
                        j_3_9227 = 0;;
                        'l4: while (j_3_9227 < 2) {
                            let _ = S_6545.sp2_.get().push({ let t4: f64 = (if (self.f_rU_134() < 0.5) { (L_6561.atf((r_6551.h_.get() - 1.0))[1] - (self.f_rU_134() * 1.5)) } else { (L_6561.atf((r_6551.h_.get() - 1.0))[2] + (self.f_rU_134() * 1.5)) }); let t5: f64 = r_6551.y_.get(); let t6: f64 = self.f_rR_135_0((-6), 6); let t7: f64 = self.f_rR_135_0(0, 6); let t8: f64 = 1e-7; let t9: Arr<f64> = (if sl_6557 { Arr::of(vec![216.0, 220.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }); let t10: f64 = self.f_rR_135_0(39, 46); R::new(S24 { x_: Cell::new(t4), y_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), t_: Cell::new(t8), c_: JC::new(t9), g_: Cell::new(t10) }) });
                            j_3_9227 = j_3_9227 + 1;
                        }
                    }
                    if (q_6552.s_.get() >= 1.0) {
                        q_6552.s_.set(-1.0);;
                        q_6552.c_.set(0.0);;
                    }
                } else {
                    q_6552.c_.set(m::min(1.0, (q_6552.c_.get() + (dt_6547 / 11.0))));;
                }
                sh_6558 = (if (q_6552.s_.get() >= 0.0) { ((q_6552.s_.get() * q_6552.s_.get()) * (r_6551.h_.get() + 1.0)) } else { 0.0 });;
                j_4_9228 = 0;;
                'l5: while ((j_4_9228 as f64) < r_6551.h_.get()) {
                    'c5: {
                        if ((j_4_9228 as f64) < sh_6558) {
                            break 'c5;
                        }
                        y_3_9230 = L_6561.at(j_4_9228)[0];;
                        a_6560 = (((if (q_6552.s_.get() >= 0.0) { 1.0 } else { q_6552.c_.get() }) * sn_6556) * 0.95);;
                        x_3_9225 = L_6561.at(j_4_9228)[1];;
                        'l6: while (x_3_9225 <= L_6561.at(j_4_9228)[2]) {
                            'c6: {
                                t_3_9232 = ((x_3_9225 - L_6561.at(j_4_9228)[1]) / m::max(1.0, (L_6561.at(j_4_9228)[2] - L_6561.at(j_4_9228)[1])));;
                                if (((n_6550 < 5) && (t_3_9232 > (0.72 + (0.2 * self.f_hsh_84_0((((i64f(m::floor(((j_4_9228 as f64) / 2.0))) as f64) * 2.7) + (n_6550 as f64))))))) || (sl_6557 && (self.f_hsh_84_0(((((i64f(m::floor(((((j_4_9228 as f64) + ((x_3_9225 - r_6551.cx_.get()) * 0.6)) + 20.0) / 3.0))) as f64) * 1.9) + ((i64f(m::floor((((x_3_9225 - r_6551.cx_.get()) + 20.0) / 4.0))) as f64) * 2.3)) + ((n_6550 * 3) as f64))) < 0.36))) {
                                    break 'c6;
                                }
                                d_6564 = self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(x_3_9225, y_3_9230)));;
                                if (if (n_6550 < 4) { ((d_6564 < 2.8) || (d_6564 > 3.11)) } else { !same(d_6564, self.g_DD_4030.r().getf(M_6546.d[20].get())) }) {
                                    break 'c6;
                                }
                                o_6563 = (((y_3_9230 * 128.0) + x_3_9225) * 3.0);;
                                self.f_blend_922_2(o_6563, &(if (t_3_9232 > 0.5) { c_6548.get(1) } else { c_6548.get(0) }), a_6560);
                            }
                            x_3_9225 = x_3_9225 + 1.0;
                        }
                    }
                    j_4_9228 = j_4_9228 + 1;
                }
            }
            n_6550 = n_6550 + 1;
        }
    }

    fn f_L_GUST_1037(&self, S_6512: &R<S8>, c_6513: &Arr<f64>, a_6514: f64) {
        let mut x_6515: i64 = 0;
        let mut y_6516: i64 = 0;
        let mut i_6517: i64 = 0;
        let mut u_6518: i64 = 0;
        let mut u_2_9206: f64 = f64::NAN;
        y_6516 = 43;;
        'l1: while (y_6516 < 64) {
            x_6515 = 0;; i_6517 = self.f_pI_615_0(0, y_6516);;
            'l2: while (x_6515 < 128) {
                'c2: {
                    u_6518 = self.g_GND_5804.r().geti(self.g_B_4029.r().geti(i_6517));;
                    if ((u_6518 != 1) && (u_6518 != 2)) {
                        break 'c2;
                    }
                    u_2_9206 = (m::sin(((((x_6515 as f64) * 0.3) - (S_6512.T_.get() * 3.1)) + ((y_6516 as f64) * 0.8))) * self.f_GU_966_0(&S_6512, x_6515));;
                    if (u_2_9206 > 0.25) {
                        self.f_blend_922_1((((y_6516 * 128) + x_6515) * 3), &c_6513, (a_6514 * (u_2_9206 - 0.25)));
                    }
                }
                x_6515 = x_6515 + 1; i_6517 = i_6517 + 1;
            }
            y_6516 = y_6516 + 1;
        }
    }

    fn f_L_SHADE_1009(&self, S_6317: &R<S8>, a_6318: f64) {
        let l_g_SHT_5822 = self.g_SHT_5822.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6319: i64 = 0;
        let mut y_6320: i64 = 0;
        let mut o_6321: i64 = 0;
        let mut q_6322: f64 = f64::NAN;
        let mut x_2_9136: i64 = 0;
        x_6319 = 0;;
        'l1: while (x_6319 < 760) {
            { let t0 = x_6319; let t1 = (1.0 - (a_6318 * (1.0 - self.f_smooth01_150(m::sin(((((((x_6319 as f64) / 5.0) - 10.0) - (S_6317.T_.get() * 9.0)) * 6.283185307179586) / 104.0)), (-0.25), 0.3)))); l_g_SHT_5822.set(t0, t1); };
            x_6319 = x_6319 + 1;
        }
        y_6320 = 10;;
        'l2: while (y_6320 < 64) {
            x_2_9136 = 0;; o_6321 = ((y_6320 * 128) * 3);;
            'l3: while (x_2_9136 < 128) {
                'c3: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9136, y_6320))) < 0.95) {
                        break 'c3;
                    }
                    q_6322 = l_g_SHT_5822.get((((5 * x_2_9136) + 60) - (2 * (y_6320 - 40))));;
                    { let t2 = o_6321; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6322); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6321 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6322); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6321 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * ((q_6322 * 0.7) + 0.3)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9136 = x_2_9136 + 1; o_6321 = (o_6321 + 3);;
            }
            y_6320 = y_6320 + 1;
        }
    }

    fn f_L_SWEEP_1036(&self, S_6504: &R<S8>, c_6505: &Arr<f64>, a_6506: f64) {
        let mut x_6507: i64 = 0;
        let mut y_6508: i64 = 0;
        let mut o_6509: i64 = 0;
        let mut u_6510: f64 = f64::NAN;
        let mut cx_6511: f64 = f64::NAN;
        let mut u_2_9202: f64 = f64::NAN;
        cx_6511 = ((((S_6504.T_.get() * 7.0) + 62.0) % 190.0) - 32.0);
        y_6508 = 6;;
        'l1: while (y_6508 < 64) {
            x_6507 = 0.max(i64f(m::ceil((cx_6511 - 25.0))));; o_6509 = (((y_6508 * 128) + x_6507) * 3);;
            'l2: while ((x_6507 as f64) < m::min(128.0, (cx_6511 + 25.0))) {
                'c2: {
                    u_6510 = ((((x_6507 as f64) - cx_6511) + (((y_6508 - 36) as f64) * 0.35)) / 24.0);;
                    u_2_9202 = (1.0 - (u_6510 * u_6510));;
                    if ((u_2_9202 <= 0.0) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6507, y_6508))) < 0.95)) {
                        break 'c2;
                    }
                    self.f_blend_922_1(o_6509, &c_6505, (a_6506 * u_2_9202));
                }
                x_6507 = x_6507 + 1; o_6509 = (o_6509 + 3);;
            }
            y_6508 = y_6508 + 1;
        }
    }

    fn f_L_BREEZE_1038(&self, S_6519: &R<S8>, c_6520: &Arr<f64>, a_6521: f64) {
        let mut x_6522: i64 = 0;
        let mut y_6523: i64 = 0;
        let mut u_6524: f64 = f64::NAN;
        let mut g_6525: i64 = 0;
        let mut u_2_9209: f64 = f64::NAN;
        y_6523 = 43;;
        'l1: while (y_6523 < 64) {
            x_6522 = 0.max(i64f(m::floor((S_6519.bx_.get() - 22.0))));;
            'l2: while ((x_6522 as f64) < m::min(62.0, (S_6519.bx_.get() + 16.0))) {
                'c2: {
                    u_6524 = ((((x_6522 as f64) - S_6519.bx_.get()) + (((y_6523 - 50) as f64) * 0.6)) / 5.0);;
                    u_2_9209 = m::exp(((-u_6524) * u_6524));;
                    if (u_2_9209 < 0.05) {
                        break 'c2;
                    }
                    g_6525 = self.g_GND_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6522, y_6523)));;
                    if ((g_6525 == 1) || (g_6525 == 2)) {
                        self.f_blend_922_1((((y_6523 * 128) + x_6522) * 3), &c_6520, (a_6521 * u_2_9209));
                    } else {
                        if (((self.g_B_4029.r().geti(self.f_pI_615_0(x_6522, y_6523)) as f64) == S_6519.M_.r().d[30].get()) && (self.f_hsh_84_0((((i64f(m::floor(((x_6522 as f64) / 3.0))) as f64) * 1.7) + ((y_6523 as f64) * 3.1))) > 0.5)) {
                            self.f_blend_922_1((((y_6523 * 128) + x_6522) * 3), &c_6520, (a_6521 * u_2_9209));
                        }
                    }
                }
                x_6522 = x_6522 + 1;
            }
            y_6523 = y_6523 + 1;
        }
    }

    fn f_L_BEAM_1039(&self, S_6526: &R<S8>, c_6527: &Arr<f64>, a_6528: f64) {
        let mut a_6528 = a_6528;
        let mut x_6529: i64 = 0;
        let mut y_6530: i64 = 0;
        let mut u_6531: f64 = f64::NAN;
        let mut o_6532: i64 = 0;
        let mut d_6533: f64 = f64::NAN;
        let mut cx_6534: f64 = f64::NAN;
        let mut u_2_9215: f64 = f64::NAN;
        cx_6534 = ((((S_6526.T_.get() * 6.0) + 14.0) % 102.0) - 24.0);
        a_6528 = (a_6528 * (1.0 - self.f_smooth01_150(cx_6534, 46.0, 72.0)));;
        if (a_6528 < 0.02) {
            return;
        }
        y_6530 = 32;;
        'l1: while (y_6530 < 64) {
            x_6529 = 0.max(i64f(m::ceil((cx_6534 - 24.0))));; o_6532 = (((y_6530 * 128) + x_6529) * 3);;
            'l2: while ((x_6529 as f64) < m::min(50.0, (cx_6534 + 24.0))) {
                'c2: {
                    d_6533 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6529, y_6530)));;
                    if (((d_6533 < 0.95) || (d_6533 == 5.02)) || (d_6533 > 5.11)) {
                        break 'c2;
                    }
                    u_6531 = ((((x_6529 as f64) - cx_6534) + (((y_6530 - 46) as f64) * 0.5)) / 14.0);;
                    u_2_9215 = (1.0 - (u_6531 * u_6531));;
                    if (u_2_9215 > 0.0) {
                        self.f_blend_922_1(o_6532, &c_6527, (a_6528 * m::min(1.0, (u_2_9215 * 1.5))));
                    }
                }
                x_6529 = x_6529 + 1; o_6532 = (o_6532 + 3);;
            }
            y_6530 = y_6530 + 1;
        }
    }

    fn f_L_RIM_1006(&self, c_6283: &Arr<f64>, u_6284: f64) {
        let mut x_6285: i64 = 0;
        let mut y_6286: i64 = 0;
        let mut i_6287: i64 = 0;
        let mut d_6288: f64 = f64::NAN;
        y_6286 = 1;;
        'l1: while (y_6286 < 60) {
            x_6285 = 1;; i_6287 = self.f_pI_615_0(1, y_6286);;
            'l2: while (x_6285 < 127) {
                'c2: {
                    d_6288 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6287));;
                    if ((d_6288 < 2.3) || ((d_6288 > 5.09) && (d_6288 < 5.2))) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6287 - 1))) < (d_6288 - 0.25)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6287 - 136))) < (d_6288 - 0.4))) {
                        self.f_blend_922_1((((y_6286 * 128) + x_6285) * 3), &c_6283, (u_6284 * (if ((d_6288 > 4.26) && (d_6288 < 4.9)) { 0.45 } else { 0.8 })));
                    }
                }
                x_6285 = x_6285 + 1; i_6287 = i_6287 + 1;
            }
            y_6286 = y_6286 + 1;
        }
    }

    fn f_FLASH_1027(&self, S_6442: &R<S8>, M_6443: &R<S25>, dt_6444: f64, Q_6445: &Arr<f64>, w1_6446: f64) {
        let mut a_6447: f64 = f64::NAN;
        let mut q_6448: f64 = f64::NAN;
        let mut c_6449: Arr<f64> = <Arr<f64>>::u();
        a_6447 = (Q_6445.get(11) + (0.35 * Q_6445.get(4)));
        q_6448 = 0.0;
        S_6442.fsh_.set(0.0);;
        if (a_6447 > 0.05) {
            if (S_6442.lf_.get() > 0.0) {
                {  let t0 = S_6442.lf_.get(); let t1 = (t0 + dt_6444); S_6442.lf_.set(t1);  };
                q_6448 = (m::max(((self.f_smooth01_150(S_6442.lf_.get(), 0.0, 0.3) * (1.0 - self.f_smooth01_150(S_6442.lf_.get(), 0.4, 0.8))) * 0.6), (self.f_smooth01_150(S_6442.lf_.get(), 0.7, 1.1) * (1.0 - self.f_smooth01_150(S_6442.lf_.get(), 1.2, 2.4)))) * a_6447);;
                if (S_6442.lf_.get() > 2.4) {
                    S_6442.lf_.set(0.0);;
                    S_6442.lfi_.set(((S_6442.lfi_.get() + 1.0) % 7.0));;
                    S_6442.lft_.set((self.g_FLA_5846.atf(S_6442.lfi_.get())[2] + 1.0));;
                }
            } else {
                {  let t2 = S_6442.lft_.get(); let t3 = (t2 - dt_6444); S_6442.lft_.set(t3);  };
                if (S_6442.lft_.get() < 0.0) {
                    S_6442.lf_.set(0.001);;
                }
            }
            if tr(S_6442.sfr_.r().on_.get()) {
                q_6448 = (S_6442.sfr_.r().flash_.get() * 0.9);;
            }
            S_6442.fsh_.set(q_6448);;
            if (q_6448 > 0.02) {
                c_6449 = self.f_C_1(&(if (w1_6446 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
                self.f_L_LOW_1010(&c_6449, (q_6448 * 0.36), 28, 34, 46, 26);
                self.f_L_RIM_1006(&c_6449, (q_6448 * 0.75));
            }
        } else {
            S_6442.lf_.set(0.0);;
            S_6442.lfi_.set(0.0);;
            S_6442.lft_.set(2.2);;
        }
    }

    fn f_pd2_648_1(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = x_4446;;
        y_2_8272 = y_4447;;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_1013(&self, v_6351: f64) {
        let mut x_6352: i64 = 0;
        let mut y_6353: i64 = 0;
        let mut u_6354: f64 = f64::NAN;
        y_6353 = 3;;
        'l1: while (y_6353 < 47) {
            x_6352 = 44;;
            'l2: while (x_6352 < 128) {
                u_6354 = (m::sqrt(((((x_6352 - 98) * (x_6352 - 98)) + ((y_6353 - 60) * (y_6353 - 60))) as f64)) - 45.0);;
                if ((u_6354 >= 0.0) && (u_6354 < 7.5)) {
                    self.f_pd2_648_1(x_6352, y_6353, 1.35, self.g_RBC_5841.get(i64f(m::floor((u_6354 / 1.25)))), (v_6351 * 0.6));
                }
                x_6352 = x_6352 + 1;
            }
            y_6353 = y_6353 + 1;
        }
    }

    fn f_RAINBOW_1014(&self, S_6355: &R<S8>, w3_6356: [f64; 3], dt_6357: f64) {
        let mut P_6358: Arr<f64> = <Arr<f64>>::u();
        let mut q_6359: bool = false;
        let mut wi_6360: f64 = f64::NAN;
        let mut ok_6361: bool = false;
        P_6358 = S_6355.P_.get();
        wi_6360 = S_6355.wi_.get();
        ok_6361 = ((wi_6360 == 0.0) || (wi_6360 == 6.0));
        if tr(self.g_WET_5740.dg(self.g_WXN_4055.getf(wi_6360))) {
            if (P_6358.getf(wi_6360) > 0.5) {
                S_6355.wet_.set(true);;
            }
        } else {
            if (S_6355.wet_.get() && ((((P_6358.get(2) + P_6358.get(8)) + P_6358.get(9)) + P_6358.get(10)) < 0.15)) {
                S_6355.wet_.set(false);;
                if (((w3_6356[0] > 0.8) && ok_6361) && (S_6355.rbt_.get() < 0.0)) {
                    S_6355.rbt_.set(0.0);;
                }
            }
        }
        if (S_6355.rbt_.get() >= 0.0) {
            {  let t0 = S_6355.rbt_.get(); let t1 = (t0 + dt_6357); S_6355.rbt_.set(t1);  };
            q_6359 = (!ok_6361 || (w3_6356[0] < 0.7));;
            if q_6359 {
                S_6355.rbv_.set(m::max(0.0, (S_6355.rbv_.get() - (dt_6357 * 0.2))));;
            } else {
                {  let t2 = m::min((S_6355.rbv_.get() + (dt_6357 * 0.18)), (self.f_smooth01_150(S_6355.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6355.rbt_.get(), 80.0, 90.0)))); S_6355.rbv_.set(t2); };
            }
            if ((S_6355.rbt_.get() > 91.0) || (q_6359 && (S_6355.rbv_.get() <= 0.0))) {
                S_6355.rbt_.set(-1.0);;
                S_6355.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1013(S_6355.rbv_.get());
            }
        }
    }

    fn f_gsh_1034(&self, x_6493: f64, y_6494: i64, a_6495: f64) {
        let mut g_6496: i64 = 0;
        let mut x_2_9196: i64 = 0;
        let mut y_2_9197: i64 = 0;
        x_2_9196 = i64f(m::floor(x_6493));;
        y_2_9197 = y_6494;;
        if ((((x_2_9196 < 0) || (y_2_9197 < 0)) || (x_2_9196 > 127)) || (y_2_9197 > 63)) {
            return;
        }
        g_6496 = self.g_GND_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9196, y_2_9197)));
        if ((g_6496 == 1) || (g_6496 == 2)) {
            self.f_blend_922_0((((y_2_9197 * 128) + x_2_9196) * 3), self.g_NSL_5812, a_6495);
        }
    }

    fn f_SHADOWS_1035(&self, S_6497: &R<S8>, w3_6498: [f64; 3]) {
        let mut n_6499: i64 = 0;
        let mut i_6500: i64 = 0;
        let mut len_6501: i64 = 0;
        let mut L_6502: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_6503: f64 = f64::NAN;
        L_6502 = Arr::<[f64; 2]>::of(vec![[5.0, 9.0], [12.0, 7.0], [29.0, 6.0]]);
        a_6503 = ((S_6497.dsc_.r().get(2) * ((0.22 + (0.14 * w3_6498[1])) + (0.05 * w3_6498[2]))) * (0.3 + (0.7 * S_6497.dsc_.r().get(4))));
        if (a_6503 < 0.03) {
            return;
        }
        n_6499 = 0;;
        'l1: while (n_6499 < 3) {
            len_6501 = i64f(m::round((L_6502.at(n_6499)[1] * (0.6 + w3_6498[1]))));;
            i_6500 = 0;;
            'l2: while (i_6500 < len_6501) {
                self.f_gsh_1034(((L_6502.at(n_6499)[0] + 1.0) + (i_6500 as f64)), 50, (a_6503 * (1.0 - ((i_6500 as f64) / ((len_6501 + 3) as f64)))));
                if (n_6499 < 2) {
                    self.f_gsh_1034(((L_6502.at(n_6499)[0] + 2.0) + (i_6500 as f64)), 51, ((a_6503 * 0.8) * (1.0 - ((i_6500 as f64) / ((len_6501 + 3) as f64)))));
                }
                if ((n_6499 < 2) && (i_6500 < (len_6501 - 2))) {
                    self.f_gsh_1034(((L_6502.at(n_6499)[0] + 4.0) + (i_6500 as f64)), 52, ((a_6503 * 0.6) * (1.0 - ((i_6500 as f64) / (len_6501 as f64)))));
                }
                i_6500 = i_6500 + 1;
            }
            n_6499 = n_6499 + 1;
        }
    }

    fn f_blend_922_3(&self, o_5912: f64, c_5913: [f64; 3], a_5914: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5912; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_5913[0] - (l_g_fb_5.getif(o_5912) as f64)) * a_5914)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_5912 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_5913[1] - (l_g_fb_5.getif((o_5912 + 1.0)) as f64)) * a_5914)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_5912 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_5913[2] - (l_g_fb_5.getif((o_5912 + 2.0)) as f64)) * a_5914)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_RECT_1029_0(&self, M_6457: &R<S25>, m_6458: f64, x0_6459: f64, y0_6460: f64, w_6461: f64, h_6462: f64, c_6463: [f64; 3], a_6464: f64) {
        let mut y_6465: f64 = f64::NAN;
        let mut x_6466: f64 = f64::NAN;
        y_6465 = y0_6460;
        'l1: while (y_6465 < (y0_6460 + h_6462)) {
            x_6466 = x0_6459;
            'l2: while (x_6466 < (x0_6459 + w_6461)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_1(x_6466, y_6465)) as f64) == m_6458) {
                    self.f_blend_922_3((((y_6465 * 128.0) + x_6466) * 3.0), c_6463, a_6464);
                }
                x_6466 = x_6466 + 1.0;
            }
            y_6465 = y_6465 + 1.0;
        }
    }

    fn f_GLINT_1033(&self, S_6486: &R<S8>, M_6487: &R<S25>, a_6488: f64) {
        let mut i_6489: i64 = 0;
        let mut w_6490: [f64; 4] = <[f64; 4]>::u();
        let mut g_6491: f64 = f64::NAN;
        let mut x_6492: f64 = f64::NAN;
        x_6492 = (60.0 + (((S_6486.T_.get() * 9.0) + 20.0) % 150.0));
        i_6489 = 0;;
        'l1: while (i_6489 < 14) {
            w_6490 = self.g_WINS_5762.get(i_6489);;
            g_6491 = (1.0 - (m::abs(((w_6490[0] - x_6492) + ((w_6490[1] - 28.0) * 0.5))) / 7.0));;
            if (g_6491 > 0.0) {
                self.f_RECT_1029_0(&M_6487, (if (i_6489 < 2) { M_6487.d[21].get() } else { M_6487.d[22].get() }), w_6490[0], w_6490[1], w_6490[2], w_6490[3], self.g_WHT_5810, (g_6491 * a_6488));
            }
            i_6489 = i_6489 + 1;
        }
    }

    fn f_pd2_648_2(&self, x_4446: i64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = x_4446;;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_CSMOKE_1047(&self, S_6626: &R<S8>, k_6627: &R<S12>, c_6628: &Arr<f64>, a_6629: f64) {
        let mut j_6630: i64 = 0;
        let mut y_6631: f64 = f64::NAN;
        let mut x_6632: i64 = 0;
        let mut w_6633: f64 = f64::NAN;
        let mut T_6634: f64 = f64::NAN;
        let mut wn_6635: f64 = f64::NAN;
        let mut cx_6636: f64 = f64::NAN;
        let mut h_6637: i64 = 0;
        let mut n_6638: i64 = 0;
        T_6634 = S_6626.T_.get();
        wn_6635 = ((((0.1 + (S_6626.wd_.get() * 1.2)) + (S_6626.P_.r().get(4) * 1.2)) + (0.16 * m::sin((T_6634 * 0.3)))) - (0.35 * (1.0 - m::min(1.0, S_6626.gst_.get()))));
        n_6638 = 19;
        j_6630 = 0;;
        'l1: while (j_6630 < n_6638) {
            y_6631 = (19.0 - ((j_6630 as f64) * (1.0 - (0.45 * m::min(1.0, (S_6626.gst_.get() * S_6626.gst_.get()))))));;
            cx_6636 = ((122.6 + (wn_6635 * m::pow((j_6630 as f64), 1.12))) + ((0.25 + (0.08 * (j_6630 as f64))) * m::sin(((T_6634 * 1.1) - ((j_6630 as f64) * 0.42)))));;
            w_6633 = (1.0 + ((j_6630 as f64) * 0.2));;
            h_6637 = i64f(m::floor(((j_6630 as f64) - (T_6634 * 5.0))));;
            x_6632 = i64f(m::round(((cx_6636 - w_6633) - (self.f_hsh_84_0(((h_6637 as f64) * 1.7)) * 1.2))));;
            'l2: while ((x_6632 as f64) <= ((cx_6636 + w_6633) + (self.f_hsh_84_0(((h_6637 as f64) * 2.9)) * 1.2))) {
                self.f_pd2_648_2(x_6632, y_6631, 5, &c_6628, ((a_6629 * (1.0 - ((j_6630 as f64) / (n_6638 as f64)))) * (0.75 + (0.25 * self.f_hsh_84_0((((h_6637 as f64) * 3.1) + (x_6632 as f64)))))));
                x_6632 = x_6632 + 1;
            }
            j_6630 = j_6630 + 1;
        }
    }

    fn f_L_FOG_1024(&self, c_6416: &Arr<f64>, v_6417: f64, T_6418: f64, S_6419: &R<S8>, M_6420: &R<S25>) {
        let l_g_FGS_5807 = self.g_FGS_5807.sl();
        let l_g_FGA_5806 = self.g_FGA_5806.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6421: i64 = 0;
        let mut y_6422: i64 = 0;
        let mut i_6423: i64 = 0;
        let mut o_6424: i64 = 0;
        let mut a_6425: f64 = f64::NAN;
        let mut q_6426: i64 = 0;
        let mut h_6427: f64 = f64::NAN;
        let mut up_6428: f64 = f64::NAN;
        let mut lv_6429: f64 = f64::NAN;
        let mut x_2_9173: i64 = 0;
        lv_6429 = (26.0 + (7.0 * m::sin(((T_6418 * 0.21) + 0.6))));
        x_6421 = 0;;
        'l1: while (x_6421 < 128) {
            { let t0 = x_6421; let t1 = (((3.4 * m::sin((((x_6421 as f64) * 0.055) + (T_6418 * 0.24)))) + (1.8 * m::sin((((x_6421 as f64) * 0.12) - (T_6418 * 0.19))))) + self.f_torn_737((((x_6421 as f64) * 0.2) + (T_6418 * 0.6)))); l_g_FGS_5807.set(t0, t1); };
            x_6421 = x_6421 + 1;
        }
        y_6422 = 0;; o_6424 = 0;;
        'l2: while (y_6422 < 64) {
            x_2_9173 = 0;; i_6423 = self.f_pI_615_0(0, y_6422);;
            'l3: while (x_2_9173 < 128) {
                'c3: {
                    q_6426 = self.g_B_4029.r().geti(i_6423);;
                    a_6425 = l_g_FGA_5806.get(q_6426);;
                    if (a_6425 == 0.0) {
                        break 'c3;
                    }
                    if (self.g_WALL_5814.r().geti(q_6426) != 0) {
                        up_6428 = ((((y_6422 as f64) - lv_6429) + l_g_FGS_5807.get(x_2_9173)) / 13.0);;
                        h_6427 = (if (up_6428 < 0.0) { 0.0 } else { (if (up_6428 > 1.0) { 1.0 } else { ((up_6428 * up_6428) * (3.0 - (2.0 * up_6428))) }) });;
                        a_6425 = ((0.08 + (0.8 * h_6427)) - (if (y_6422 > 45) { (((y_6422 - 45) as f64) * 0.04) } else { 0.0 }));;
                    }
                    a_6425 = (a_6425 * v_6417);;
                    if (a_6425 <= 0.0) {
                        break 'c3;
                    }
                    if (a_6425 > 0.94) {
                        a_6425 = 0.94;;
                    }
                    { let t2 = o_6424; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6416.get(0) - (l_g_fb_5.geti(o_6424) as f64)) * a_6425)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6424 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6416.get(1) - (l_g_fb_5.geti((o_6424 + 1)) as f64)) * a_6425)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6424 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6416.get(2) - (l_g_fb_5.geti((o_6424 + 2)) as f64)) * a_6425)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9173 = x_2_9173 + 1; i_6423 = i_6423 + 1; o_6424 = (o_6424 + 3);;
            }
            y_6422 = y_6422 + 1;
        }
    }

    fn f_L_PATCH_1012(&self, cx_6344: i64, cy_6345: f64, c_6346: &Arr<f64>, a_6347: f64) {
        let mut x_6348: i64 = 0;
        let mut y_6349: i64 = 0;
        let mut u_6350: f64 = f64::NAN;
        y_6349 = 0;;
        'l1: while (y_6349 < 46) {
            x_6348 = (cx_6344 - 26);;
            'l2: while (x_6348 < (cx_6344 + 26)) {
                u_6350 = (1.0 - (((((x_6348 - cx_6344) * (x_6348 - cx_6344)) as f64) + ((((y_6349 as f64) - cy_6345) * ((y_6349 as f64) - cy_6345)) * 1.6)) / 640.0));;
                if ((u_6350 > 0.0) && (self.g_SKYM_5800.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6348, y_6349))) != 0)) {
                    self.f_blend_922_1((((y_6349 * 128) + x_6348) * 3), &c_6346, ((a_6347 * u_6350) * u_6350));
                }
                x_6348 = x_6348 + 1;
            }
            y_6349 = y_6349 + 1;
        }
    }

    fn f_L_MIST_1040(&self, S_6535: &R<S8>, c_6536: [f64; 3], a_6537: f64) {
        let mut x_6538: i64 = 0;
        let mut y_6539: i64 = 0;
        let mut h_6540: f64 = f64::NAN;
        let mut m_6541: f64 = f64::NAN;
        let mut d_6542: f64 = f64::NAN;
        let mut p_6543: f64 = f64::NAN;
        let mut e_6544: f64 = f64::NAN;
        p_6543 = (((S_6535.T_.get() + 6.0) % 20.0) / 20.0);
        e_6544 = (m::sin((3.141592653589793 * p_6543)) * a_6537);
        if (e_6544 < 0.02) {
            return;
        }
        x_6538 = 0;;
        'l1: while (x_6538 < 50) {
            'c1: {
                m_6541 = (((57.0 - (17.0 * p_6543)) + (1.6 * m::sin((((x_6538 as f64) * 0.13) + (S_6535.T_.get() * 0.3))))) + self.f_torn_737((((x_6538 as f64) * 0.24) - (S_6535.T_.get() * 0.7))));;
                d_6542 = ((((x_6538 - 40) as f64) + (22.0 * p_6543)) / 30.0);;
                h_6540 = ((5.5 * (1.0 - (d_6542 * d_6542))) + self.f_torn_737(((((x_6538 as f64) * 0.31) + (S_6535.T_.get() * 0.5)) + 30.0)));;
                if (h_6540 < 0.5) {
                    break 'c1;
                }
                y_6539 = i64f(m::ceil((m_6541 - h_6540)));;
                'l2: while (((y_6539 as f64) <= (m_6541 + (h_6540 * 0.7))) && (y_6539 < 64)) {
                    if (y_6539 > 0) {
                        self.f_blend_922_0((((y_6539 * 128) + x_6538) * 3), c_6536, (e_6544 * m::min(1.0, (1.6 * (1.0 - (m::abs(((y_6539 as f64) - m_6541)) / (h_6540 + 0.5)))))));
                    }
                    y_6539 = y_6539 + 1;
                }
            }
            x_6538 = x_6538 + 1;
        }
    }

    fn f_L_TOWN_1028(&self, S_6450: &R<S8>, a_6451: f64, fog_6452: f64) {
        let mut i_6453: i64 = 0;
        let mut p_6454: [f64; 2] = <[f64; 2]>::u();
        let mut u_6455: f64 = f64::NAN;
        let mut o_6456: f64 = f64::NAN;
        i_6453 = 0;
        'l1: while (i_6453 < self.g_TWN_5850.len()) {
            p_6454 = self.g_TWN_5850.get(i_6453);
            u_6455 = (self.f_smooth01_150(a_6451, ((i_6453 as f64) / 8.0), (((i_6453 as f64) / 8.0) + 0.3)) * (1.0 - (0.8 * fog_6452)));
            o_6456 = self.f_pI_615_1(p_6454[0], p_6454[1]);
            if ((u_6455 > 0.02) && ((self.g_B_4029.r().getif(o_6456) as f64) == S_6450.M_.r().d[57].get())) {
                self.f_blend_922_3((((p_6454[1] * 128.0) + p_6454[0]) * 3.0), self.g_TW1_5809, u_6455);
            }
            i_6453 = i_6453 + 1;
        }
    }

    fn f_LAMPT_1030_1(&self, w_6467: f64, h_6468: f64) -> f64 {
        return (if tr(h_6468) { 1.0 } else { (Arr::<f64>::of(vec![0.0, 0.0, 0.75, 0.35, 0.85, 0.0, 0.0, 0.8, 0.8, 0.0, 0.6, 0.0])).getf(w_6467) });
    }

    fn f_WINT_1031_1(&self, i_6469: i64, w_6470: f64, h_6471: f64, T_6472: f64) -> f64 {
        let mut u_6473: f64 = f64::NAN;
        let mut n_6474: f64 = f64::NAN;
        let mut n_2_9186: i64 = 0;
        if (h_6471 == 0.0) {
            return (if ((i_6469 as f64) < ((self.f_LAMPT_1030_0(w_6470, 0) * 14.0) - 2.0)) { 0.9 } else { 0.0 });
        }
        if (h_6471 == 1.0) {
            u_6473 = ((T_6472 + 9.0) % 52.0);;
            n_6474 = (4.0 + (((14 - 3) as f64) * (if (u_6473 < 30.0) { (u_6473 / 24.0) } else { ((52.0 - u_6473) / 18.0) })));;
            return ((if ((i_6469 as f64) < n_6474) { 1 } else { 0 }) as f64);
        }
        n_2_9186 = i64f(m::floor((T_6472 / 7.0)));;
        return ((if ((i_6469 > 1) && (((((i_6469 * 5) + n_2_9186) % 13) == 0) || ((((i_6469 * 3) + (n_2_9186 * 2)) % 17) == 0))) { 0 } else { 1 }) as f64);
    }

    fn f_L_PX_1003(&self, o_6265: i64, q_6266: i64, a_6267: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6265; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_LITC_5802.r().get(q_6266) - (l_g_fb_5.geti(o_6265) as f64)) * a_6267)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6265 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_LITC_5802.r().get((q_6266 + 1)) - (l_g_fb_5.geti((o_6265 + 1)) as f64)) * a_6267)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6265 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_LITC_5802.r().get((q_6266 + 2)) - (l_g_fb_5.geti((o_6265 + 2)) as f64)) * a_6267)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_INR_1002(&self, y_6256: i64, w_6257: f64, l0_6258: &Ta<f32>) {
        let mut x_6259: i64 = 0;
        let mut o_6260: i64 = 0;
        let mut q_6261: i64 = 0;
        let mut a_6262: f64 = f64::NAN;
        let mut i_6263: i64 = 0;
        let mut z_6264: i64 = 0;
        x_6259 = 46;; i_6263 = ((y_6256 * 128) + 46);; o_6260 = (i_6263 * 3);; q_6261 = self.f_pI_615_0(0, y_6256);;
        'l1: while (x_6259 < 128) {
            'c1: {
                z_6264 = self.g_PER_5803.r().geti(self.g_B_4029.r().geti((q_6261 + x_6259)));;
                if !(z_6264 != 0) {
                    break 'c1;
                }
                a_6262 = (l0_6258.get(i_6263) * w_6257);;
                if (a_6262 < 0.02) {
                    break 'c1;
                }
                self.f_L_PX_1003(o_6260, (self.g_B_4029.r().geti((q_6261 + x_6259)) * 3), (if (z_6264 == 1) { m::min(0.9, (a_6262 * 1.1)) } else { (if (z_6264 == 3) { (a_6262 * 0.5) } else { a_6262 }) }));
            }
            x_6259 = x_6259 + 1; i_6263 = i_6263 + 1; o_6260 = (o_6260 + 3);;
        }
    }

    fn f_L_IN_1001(&self, w_6253: f64, l0_6254: &Ta<f32>) {
        let mut y_6255: i64 = 0;
        if (w_6253 < 0.02) {
            return;
        }
        y_6255 = 2;
        'l1: while (y_6255 < 60) {
            self.f_L_INR_1002(y_6255, w_6253, &l0_6254);
            y_6255 = y_6255 + 1;
        }
    }

    fn f_RECT_1029_1(&self, M_6457: &R<S25>, m_6458: f64, x0_6459: i64, y0_6460: i64, w_6461: i64, h_6462: i64, c_6463: [f64; 3], a_6464: f64) {
        let mut y_6465: i64 = 0;
        let mut x_6466: i64 = 0;
        y_6465 = y0_6460;
        'l1: while (y_6465 < (y0_6460 + h_6462)) {
            x_6466 = x0_6459;
            'l2: while (x_6466 < (x0_6459 + w_6461)) {
                if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_6466, y_6465)) as f64) == m_6458) {
                    self.f_blend_922_0((((y_6465 * 128) + x_6466) * 3), c_6463, a_6464);
                }
                x_6466 = x_6466 + 1;
            }
            y_6465 = y_6465 + 1;
        }
    }

    fn f_RECT_1029_2(&self, M_6457: &R<S25>, m_6458: f64, x0_6459: f64, y0_6460: f64, w_6461: f64, h_6462: i64, c_6463: [f64; 3], a_6464: f64) {
        let mut y_6465: f64 = f64::NAN;
        let mut x_6466: f64 = f64::NAN;
        y_6465 = y0_6460;
        'l1: while (y_6465 < (y0_6460 + (h_6462 as f64))) {
            x_6466 = x0_6459;
            'l2: while (x_6466 < (x0_6459 + w_6461)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_1(x_6466, y_6465)) as f64) == m_6458) {
                    self.f_blend_922_3((((y_6465 * 128.0) + x_6466) * 3.0), c_6463, a_6464);
                }
                x_6466 = x_6466 + 1.0;
            }
            y_6465 = y_6465 + 1.0;
        }
    }

    fn f_LAMPS_1032(&self, k_6475: &R<S12>, S_6476: &R<S8>, M_6477: &R<S25>, dk_6478: f64) {
        let mut i_6479: i64 = 0;
        let mut w_6480: [f64; 4] = <[f64; 4]>::u();
        let mut u_6481: f64 = f64::NAN;
        let mut y_6482: i64 = 0;
        let mut g_6483: f64 = f64::NAN;
        let mut s_6484: f64 = f64::NAN;
        let mut m_6485: f64 = f64::NAN;
        let mut i_2_9187: i64 = 0;
        let mut u_3_9189: f64 = f64::NAN;
        s_6484 = 1e-7;
        {  let t0 = self.f_ap_920_0(S_6476.lamp_.get(), self.f_LAMPT_1030_1(S_6476.wi_.get(), S_6476.H_.get()), (k_6475.dt_.get() / 7.0)); S_6476.lamp_.set(t0); };
        i_6479 = 0;;
        'l1: while (i_6479 < 14) {
            u_6481 = self.f_WINT_1031_1(i_6479, S_6476.wi_.get(), S_6476.H_.get(), S_6476.T_.get());;
            if ((u_6481 > 0.4) && (S_6476.lamp_.get() < ((i_6479 as f64) / 14.0))) {
                u_6481 = 0.0;;
            }
            { let t1 = S_6476.wl_.get(); let t2 = i_6479; let t3 = self.f_ap_920_0(S_6476.wl_.r().get(i_6479), u_6481, (k_6475.dt_.get() / 1.3)); t1.set(t2, t3); };
            s_6484 = (s_6484 + S_6476.wl_.r().get(i_6479));;
            i_6479 = i_6479 + 1;
        }
        u_3_9189 = self.f_smooth01_150(S_6476.lamp_.get(), 0.0, 0.3);;
        s_6484 = (s_6484 / 14.0);;
        self.f_L_IN_1001((((0.35 * u_3_9189) + (0.65 * s_6484)) * (0.1 + (0.6 * dk_6478))), &self.g_LMX_5805.get());
        if (u_3_9189 > 0.01) {
            self.f_RECT_1029_1(&M_6477, M_6477.d[23].get(), 54, 35, 3, 2, self.g_W1C_5852, u_3_9189);
            self.f_RECT_1029_1(&M_6477, M_6477.d[23].get(), 28, 38, 3, 3, self.g_W1C_5852, u_3_9189);
            y_6482 = 38;;
            'l2: while (y_6482 < 51) {
                self.f_RECT_1029_1(&M_6477, M_6477.d[24].get(), 53, y_6482, 6, 1, self.g_W2C_5853, (u_3_9189 * (0.5 - (((y_6482 - 38) as f64) * 0.02))));
                y_6482 = y_6482 + 1;
            }
        }
        i_2_9187 = 0;;
        'l3: while (i_2_9187 < 14) {
            'c3: {
                g_6483 = S_6476.wl_.r().get(i_2_9187);;
                if (g_6483 < 0.01) {
                    break 'c3;
                }
                w_6480 = self.g_WINS_5762.get(i_2_9187);;
                m_6485 = (if (i_2_9187 < 2) { M_6477.d[21].get() } else { M_6477.d[22].get() });;
                self.f_RECT_1029_0(&M_6477, m_6485, w_6480[0], w_6480[1], w_6480[2], (w_6480[3] - 1.0), self.g_W1C_5852, g_6483);
                self.f_RECT_1029_2(&M_6477, m_6485, w_6480[0], ((w_6480[1] + w_6480[3]) - 1.0), w_6480[2], 1, self.g_W3C_5854, g_6483);
                if (dk_6478 > 0.05) {
                    self.f_warm_652((w_6480[0] + 1.0), (w_6480[1] + 1.0), 7, ((0.13 * g_6483) * dk_6478), &Arr::of(vec![255.0, 168.0, 72.0]));
                }
            }
            i_2_9187 = i_2_9187 + 1;
        }
        if ((dk_6478 > 0.05) && (u_3_9189 > 0.01)) {
            self.f_warm_652(55.0, 37.0, 14, ((0.24 * u_3_9189) * dk_6478), &Arr::of(vec![255.0, 152.0, 56.0]));
            self.f_warm_652(29.0, 39.0, 9, ((0.2 * u_3_9189) * dk_6478), &Arr::of(vec![255.0, 152.0, 56.0]));
        }
    }

    fn f_gpx_1015(&self, x_6362: f64, y_6363: i64, c_6364: &Arr<f64>, a_6365: f64) {
        let mut x_2_9153: i64 = 0;
        let mut y_2_9154: i64 = 0;
        x_2_9153 = i64f(m::floor(x_6362));;
        y_2_9154 = y_6363;;
        if ((((x_2_9153 < 0) || (y_2_9154 < 0)) || (x_2_9153 > 127)) || (y_2_9154 > 63)) {
            return;
        }
        if (self.g_GND_5804.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9153, y_2_9154))) == 1) {
            self.f_blend_922_1((((y_2_9154 * 128) + x_2_9153) * 3), &c_6364, a_6365);
        }
    }

    fn f_PUDDLES_1046(&self, S_6611: &R<S8>, sky_6612: &Arr<f64>, u_6613: f64, T_6614: f64, ice_6615: f64, lit_6616: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6617: i64 = 0;
        let mut p_6618: [f64; 3] = <[f64; 3]>::u();
        let mut x_6619: f64 = f64::NAN;
        let mut y_6620: i64 = 0;
        let mut w_6621: f64 = f64::NAN;
        let mut c_6622: Arr<f64> = <Arr<f64>>::u();
        let mut dy_6623: i64 = 0;
        let mut o_6624: i64 = 0;
        let mut yy_6625: i64 = 0;
        i_6617 = 0;;
        'l1: while (i_6617 < 2) {
            p_6618 = self.g_PUD_5872.get(i_6617);;
            dy_6623 = 0;;
            'l2: while (dy_6623 <= 1) {
                w_6621 = (((p_6618[2] * m::min(1.0, u_6613)) * (if (dy_6623 != 0) { 0.6 } else { 1.0 })) + (1.2 * self.f_hsh_84_1((((i_6617 * 3) + dy_6623) + 5))));;
                x_6619 = (-w_6621);;
                'l3: while (x_6619 <= w_6621) {
                    y_6620 = (50 + dy_6623);;
                    c_6622 = (if ((m::abs(x_6619) > (w_6621 - 1.2)) && (ice_6615 > 0.3)) { self.g_ICE_5808.clone() } else { sky_6612.clone() });;
                    self.f_gpx_1015((p_6618[0] + x_6619), y_6620, &c_6622, (0.75 * m::min(1.0, (u_6613 * 1.5))));
                    if ((lit_6616 > 0.05) && (c_6622.clone().same(&sky_6612.clone()))) {
                        yy_6625 = (42 - (dy_6623 * 6));;
                        o_6624 = (((yy_6625 * 128) + self.f_clamp_2_1(i64f(m::round(((p_6618[0] + x_6619) + m::sin(((T_6614 * 1.4) + ((dy_6623 * 2) as f64)))))), 0, 127)) * 3);;
                        self.f_gpx_1015((p_6618[0] + x_6619), y_6620, &Arr::<f64>::of(vec![(l_g_fb_5.geti(o_6624) as f64), (l_g_fb_5.geti((o_6624 + 1)) as f64), (l_g_fb_5.geti((o_6624 + 2)) as f64)]), ((lit_6616 * 0.6) * m::min(1.0, u_6613)));
                    }
                    x_6619 = x_6619 + 1.0;
                }
                dy_6623 = dy_6623 + 1;
            }
            i_6617 = i_6617 + 1;
        }
    }

    fn f_RIVA_1016(&self, yy_6366: i64, u_6367: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RRW_5842 = self.g_RRW_5842.sl();
        let mut o_6368: i64 = 0;
        let mut p_6369: i64 = 0;
        let mut q_6370: i64 = 0;
        let mut r_6371: i64 = 0;
        let mut e_6372: i64 = 0;
        let mut f_6373: i64 = 0;
        let mut g_6374: i64 = 0;
        p_6369 = ((1.max((yy_6366 - 3)) * 128) * 3);
        q_6370 = ((1.max(yy_6366) * 128) * 3);
        r_6371 = ((1.max((yy_6366 + 3)) * 128) * 3);
        o_6368 = 0;;
        'l1: while (o_6368 < (128 * 3)) {
            e_6372 = l_g_fb_5.geti((p_6369 + o_6368));;
            f_6373 = l_g_fb_5.geti((q_6370 + o_6368));;
            g_6374 = l_g_fb_5.geti((r_6371 + o_6368));;
            l_g_RRW_5842.set(o_6368, ((((((e_6372 + f_6373) + g_6374) as f64) / 3.0) * (1.0 - u_6367)) + ((e_6372.max(f_6373).max(g_6374) as f64) * u_6367)));;
            o_6368 = o_6368 + 1;
        }
    }

    fn f_RIVB_1017(&self, j_6375: i64) {
        let l_g_RRW_5842 = self.g_RRW_5842.sl();
        let l_g_RSM_5843 = self.g_RSM_5843.sl();
        let mut x_6376: i64 = 0;
        let mut c_6377: f64 = f64::NAN;
        let mut n_6378: i64 = 0;
        let mut x_2_9158: i64 = 0;
        c_6377 = 1e-7;
        x_6376 = 0;;
        'l1: while (x_6376 < 3) {
            c_6377 = (c_6377 + l_g_RRW_5842.get(((x_6376 * 3) + j_6375)));;
            x_6376 = x_6376 + 1;
        }
        x_2_9158 = 0;;
        'l2: while (x_2_9158 < 128) {
            if ((x_2_9158 + 3) < 128) {
                c_6377 = (c_6377 + l_g_RRW_5842.get((((x_2_9158 + 3) * 3) + j_6375)));;
            }
            if (x_2_9158 > 3) {
                c_6377 = (c_6377 - l_g_RRW_5842.get((((x_2_9158 - 4) * 3) + j_6375)));;
            }
            n_6378 = (((128 - 1).min((x_2_9158 + 3)) - 0.max((x_2_9158 - 3))) + 1);;
            l_g_RSM_5843.set(((x_2_9158 * 3) + j_6375), (c_6377 / (n_6378 as f64)));;
            x_2_9158 = x_2_9158 + 1;
        }
    }

    fn f_RIVC_1043(&self, y_6574: i64, w_6575: f64, a_6576: f64, wat_6577: f64, wa2_6578: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_RSM_5843 = self.g_RSM_5843.sl();
        let mut x_6579: i64 = 0;
        let mut i_6580: i64 = 0;
        let mut o_6581: i64 = 0;
        let mut sx_6582: i64 = 0;
        i_6580 = self.f_pI_615_0(20, y_6574);
        o_6581 = (((y_6574 * 128) + 20) * 3);
        x_6579 = 20;;
        'l1: while (x_6579 < 128) {
            'c1: {
                if (((self.g_B_4029.r().geti(i_6580) as f64) != wat_6577) && ((self.g_B_4029.r().geti(i_6580) as f64) != wa2_6578)) {
                    break 'c1;
                }
                sx_6582 = (self.f_clamp_2_1(i64f(m::round(((x_6579 as f64) + w_6575))), 0, 127) * 3);;
                { let t0 = o_6581; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((l_g_RSM_5843.get(sx_6582) - (l_g_fb_5.geti(o_6581) as f64)) * a_6576)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (o_6581 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((l_g_RSM_5843.get((sx_6582 + 1)) - (l_g_fb_5.geti((o_6581 + 1)) as f64)) * a_6576)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (o_6581 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((l_g_RSM_5843.get((sx_6582 + 2)) - (l_g_fb_5.geti((o_6581 + 2)) as f64)) * a_6576)); l_g_fb_5.set(t6, t8);  };
            }
            x_6579 = x_6579 + 1; i_6580 = i_6580 + 1; o_6581 = (o_6581 + 3);;
        }
    }

    fn f_rpx_1018_0(&self, S_6379: &R<S8>, x_6380: i64, y_6381: i64, c_6382: [f64; 3], a_6383: f64) {
        let mut b_6384: i64 = 0;
        let mut x_2_9160: i64 = 0;
        let mut y_2_9161: i64 = 0;
        x_2_9160 = x_6380;;
        y_2_9161 = y_6381;;
        if ((((x_2_9160 < 0) || (y_2_9161 < 0)) || (x_2_9160 > 127)) || (y_2_9161 > 63)) {
            return;
        }
        b_6384 = self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9160, y_2_9161));
        if (((b_6384 as f64) != S_6379.M_.r().d[30].get()) && ((b_6384 as f64) != S_6379.M_.r().d[51].get())) {
            y_2_9161 = (-1);;
        }
        if (y_2_9161 >= 0) {
            self.f_blend_922_0((((y_2_9161 * 128) + x_2_9160) * 3), c_6382, a_6383);
        }
    }

    fn f_RIVER_1044(&self, S_6583: &R<S8>, T_6584: f64, v_6585: f64, ice_6586: f64, sky_6587: [f64; 3], mxw_6588: f64) {
        let mut y_6589: i64 = 0;
        let mut i_6590: i64 = 0;
        let mut j_6591: i64 = 0;
        let mut n_6592: i64 = 0;
        let mut y0_6593: i64 = 0;
        y0_6593 = self.f_lvl_969(&S_6583);
        y_6589 = 52.max((y0_6593 - 3));;
        'l1: while (y_6589 < 64) {
            self.f_RIVA_1016(i64f(m::round(((((y0_6593 - 2) - (0.max((y_6589 - y0_6593)) * 7)) as f64) - m::sin(((T_6584 * 0.5) + (y_6589 as f64)))))), mxw_6588);
            self.f_RIVB_1017(0);
            self.f_RIVB_1017(1);
            self.f_RIVB_1017(2);
            self.f_RIVC_1043(y_6589, ((1.6 * m::sin((((y_6589 as f64) * 2.1) + (T_6584 * 0.9)))) + (0.8 * m::sin((((y_6589 as f64) * 4.7) - (T_6584 * 1.3))))), (v_6585 * (1.0 - ice_6586)), S_6583.M_.r().d[30].get(), S_6583.M_.r().d[51].get());
            y_6589 = y_6589 + 1;
        }
        i_6590 = 0;;
        'l2: while (i_6590 < 13) {
            n_6592 = (4 + ((i_6590 % 4) * 2));;
            j_6591 = 0;;
            'l3: while (j_6591 < n_6592) {
                self.f_rpx_1018_0(&S_6583, ((22 + (((i_6590 * 37) + i64f(m::floor((T_6584 * (1.2 + (((i_6590 % 3) as f64) * 0.5)))))) % 106)) + j_6591), ((y0_6593 + 1) + ((i_6590 * 3) % 5)), sky_6587, 0.34);
                j_6591 = j_6591 + 1;
            }
            i_6590 = i_6590 + 1;
        }
    }

    fn f_pd2_648_3(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = x_4446;;
        y_2_8272 = y_4447;;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_rpx_1018_1(&self, S_6379: &R<S8>, x_6380: f64, y_6381: i64, c_6382: &Arr<f64>, a_6383: f64) {
        let mut b_6384: i64 = 0;
        let mut x_2_9160: i64 = 0;
        let mut y_2_9161: i64 = 0;
        x_2_9160 = i64f(m::floor(x_6380));;
        y_2_9161 = y_6381;;
        if ((((x_2_9160 < 0) || (y_2_9161 < 0)) || (x_2_9160 > 127)) || (y_2_9161 > 63)) {
            return;
        }
        b_6384 = self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9160, y_2_9161));
        if (((b_6384 as f64) != S_6379.M_.r().d[30].get()) && ((b_6384 as f64) != S_6379.M_.r().d[51].get())) {
            y_2_9161 = (-1);;
        }
        if (y_2_9161 >= 0) {
            self.f_blend_922_1((((y_2_9161 * 128) + x_2_9160) * 3), &c_6382, a_6383);
        }
    }

    fn f_rpx_1018_2(&self, S_6379: &R<S8>, x_6380: i64, y_6381: i64, c_6382: &Arr<f64>, a_6383: f64) {
        let mut b_6384: i64 = 0;
        let mut x_2_9160: i64 = 0;
        let mut y_2_9161: i64 = 0;
        x_2_9160 = x_6380;;
        y_2_9161 = y_6381;;
        if ((((x_2_9160 < 0) || (y_2_9161 < 0)) || (x_2_9160 > 127)) || (y_2_9161 > 63)) {
            return;
        }
        b_6384 = self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9160, y_2_9161));
        if (((b_6384 as f64) != S_6379.M_.r().d[30].get()) && ((b_6384 as f64) != S_6379.M_.r().d[51].get())) {
            y_2_9161 = (-1);;
        }
        if (y_2_9161 >= 0) {
            self.f_blend_922_1((((y_2_9161 * 128) + x_2_9160) * 3), &c_6382, a_6383);
        }
    }

    fn f_RIVX_1045(&self, S_6594: &R<S8>, M_6595: &R<S25>, T_6596: f64, dt_6597: f64, hi_6598: [f64; 3], w1_6599: f64, w2_6600: f64, dc_6601: &Arr<f64>) {
        let l_g_WVY_5775 = self.g_WVY_5775.sl();
        let mut P_6602: Arr<f64> = <Arr<f64>>::u();
        let mut G_6603: Arr<f64> = <Arr<f64>>::u();
        let mut x_6604: i64 = 0;
        let mut y_6605: i64 = 0;
        let mut u_6607: f64 = f64::NAN;
        let mut y0_6608: i64 = 0;
        let mut a_6609: f64 = f64::NAN;
        let mut w_6610: f64 = f64::NAN;
        let mut x_2_9242: i64 = 0;
        let mut x_3_9243: i64 = 0;
        let mut x_4_9244: f64 = f64::NAN;
        let mut x_5_9245: i64 = 0;
        let mut y_3_9247: i64 = 0;
        let mut y_4_9248: i64 = 0;
        let mut y_5_9249: i64 = 0;
        let mut a_3_9251: f64 = f64::NAN;
        let mut a_4_9252: f64 = f64::NAN;
        let mut u_2_9253: f64 = f64::NAN;
        let mut w_3_9255: f64 = f64::NAN;
        P_6602 = S_6594.P_.get();
        G_6603 = S_6594.G_.get();
        y0_6608 = self.f_lvl_969(&S_6594);
        x_6604 = 20;;
        'l1: while (x_6604 < 128) {
            y_6605 = i64f(m::round(l_g_WVY_5775.get(x_6604)));;
            self.f_rpx_1018_0(&S_6594, x_6604, y_6605, hi_6598, 0.5);
            x_6604 = x_6604 + 1;
        }
        if (S_6594.wam_.get() > 0.03) {
            x_2_9242 = i64f(m::round((S_6594.wx__.get() - 5.0)));;
            'l2: while ((x_2_9242 as f64) < (S_6594.wx__.get() + 4.0)) {
                a_6609 = (1.0 - (m::abs(((x_2_9242 as f64) - S_6594.wx__.get())) / 6.0));;
                if ((x_2_9242 > 20) && (x_2_9242 < 128)) {
                    self.f_rpx_1018_0(&S_6594, x_2_9242, i64f(m::round(l_g_WVY_5775.get(x_2_9242))), self.g_WHT_5810, ((S_6594.wam_.get() * a_6609) * 0.9));
                    self.f_rpx_1018_0(&S_6594, (x_2_9242 + 3), (i64f(m::round(l_g_WVY_5775.get(x_2_9242))) + 2), hi_6598, ((S_6594.wam_.get() * a_6609) * 0.5));
                }
                x_2_9242 = x_2_9242 + 1;
            }
        }
        u_6607 = ((P_6602.get(4) + (0.55 * P_6602.get(5))) + (0.3 * P_6602.get(8)));;
        if (u_6607 > 0.05) {
            x_3_9243 = 22;;
            'l3: while (x_3_9243 < 127) {
                a_3_9251 = self.f_SAW_970(((((x_3_9243 as f64) - (T_6596 * 7.5)) / 19.0) + (0.18 * m::sin(((x_3_9243 as f64) * 0.05)))));;
                if (a_3_9251 > 0.62) {
                    y_3_9247 = i64f(m::round(l_g_WVY_5775.get(x_3_9243)));;
                    self.f_rpx_1018_0(&S_6594, x_3_9243, y_3_9247, self.g_WHT_5810, ((u_6607 * (a_3_9251 - 0.5)) * 1.8));
                    if (a_3_9251 > 0.86) {
                        self.f_rpx_1018_0(&S_6594, x_3_9243, (y_3_9247 + 1), self.g_WHT_5810, (u_6607 * 0.55));
                        if (self.f_hsh_84_0((((x_3_9243 as f64) * 1.7) + (i64f(m::floor((T_6596 * 3.0))) as f64))) > 0.6) {
                            self.f_pd2_648_3((x_3_9243 + 1), (y_3_9247 - 1), 99, self.g_WHT_5810, ((u_6607 * 0.7) * P_6602.get(4)));
                        }
                    }
                }
                if (a_3_9251 < 0.16) {
                    self.f_rpx_1018_0(&S_6594, x_3_9243, (i64f(m::round(l_g_WVY_5775.get(x_3_9243))) + 1), self.g_NSL_5812, (u_6607 * 0.35));
                }
                x_3_9243 = x_3_9243 + 1;
            }
        }
        a_4_9252 = (S_6594.dsc_.r().get(4) * (((w1_6599 * 0.75) + (w2_6600 * 0.6)) + (0.25 * ((1.0 - w1_6599) - w2_6600))));;
        if (a_4_9252 > 0.04) {
            y_4_9248 = (y0_6608 - 3);;
            'l4: while (y_4_9248 < 64) {
                w_6610 = ((2.0 + ((((y_4_9248 - y0_6608) + 3) as f64) * 0.7)) + (1.4 * m::sin((((y_4_9248 as f64) * 2.3) + (T_6596 * 1.6)))));;
                x_4_9244 = (-w_6610);;
                'l5: while (x_4_9244 <= w_6610) {
                    self.f_rpx_1018_1(&S_6594, ((37.0 + x_4_9244) + m::sin((((y_4_9248 as f64) * 1.9) - T_6596))), y_4_9248, &dc_6601, (a_4_9252 * (if (m::abs(x_4_9244) < (w_6610 * 0.5)) { 1.0 } else { 0.5 })));
                    x_4_9244 = x_4_9244 + 1.0;
                }
                y_4_9248 = y_4_9248 + 1;
            }
        }
        if ((G_6603.get(3) > 0.05) || (G_6603.get(10) > 0.05)) {
            u_2_9253 = ((G_6603.get(3) * 0.9) + (G_6603.get(10) * 0.45));;
            x_5_9245 = 18;;
            'l6: while (x_5_9245 < 128) {
                y_5_9249 = 52;;
                'l7: while (y_5_9249 < 64) {
                    w_3_9255 = ((m::abs((((x_5_9245 - 74) as f64) - (6.0 * self.f_torn_737(((y_5_9249 as f64) * 0.7))))) / 46.0) + ((0.32 * self.f_torn_737((((x_5_9245 as f64) * 0.24) + ((y_5_9249 as f64) * 0.4)))) * 0.4));;
                    if (w_3_9255 > ((1.02 - (0.6 * G_6603.get(3))) - (0.2 * G_6603.get(10)))) {
                        self.f_rpx_1018_2(&S_6594, x_5_9245, y_5_9249, &(if (((x_5_9245 + (y_5_9249 * 3)) % 23) < 6) { Arr::<f64>::of(vec![206.0, 224.0, 250.0]) } else { self.g_ICE_5808.clone() }), u_2_9253);
                    }
                    y_5_9249 = y_5_9249 + 1;
                }
                x_5_9245 = x_5_9245 + 1;
            }
        }
    }

    fn f_pd2_648_4(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = y_4447;;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_PLUME_1042(&self, x0_6565: i64, y_6566: i64, L_6567: &Arr<f64>, e_6568: f64, a_6569: f64, lean_6570: f64) {
        let mut i_6571: i64 = 0;
        let mut j_6572: i64 = 0;
        let mut h_6573: f64 = f64::NAN;
        if (e_6568 < 0.03) {
            return;
        }
        i_6571 = 0;;
        'l1: while (i_6571 < L_6567.len()) {
            h_6573 = (L_6567.get(i_6571) * e_6568);;
            j_6572 = 0;;
            'l2: while ((j_6572 as f64) < h_6573) {
                self.f_pd2_648_4(((((x0_6565 + i_6571) as f64) + ((((i_6571 as f64) - ((L_6567.len() as f64) / 2.0)) * (j_6572 as f64)) * 0.07)) + (lean_6570 * (j_6572 as f64))), (y_6566 - j_6572), 99, self.g_WHT_5810, ((a_6569 * (if ((j_6572 as f64) > (h_6573 - 2.0)) { 0.55 } else { 0.92 })) * (if (self.f_hsh_84_0(((((i_6571 as f64) * 3.1) + ((j_6572 as f64) * 1.7)) + (i64f(m::floor((e_6568 * 6.0))) as f64))) > 0.2) { 1.0 } else { 0.4 })));
                j_6572 = j_6572 + 1;
            }
            i_6571 = i_6571 + 1;
        }
    }

    fn f_F_FOAM_1058(&self, S_6709: &R<S8>, dt_6710: f64, hi_6711: &Arr<f64>) {
        let mut x_6712: i64 = 0;
        let mut u_6713: f64 = f64::NAN;
        let mut y_6714: i64 = 0;
        let mut T_6715: f64 = f64::NAN;
        let mut c_6716: f64 = f64::NAN;
        let mut w_6717: f64 = f64::NAN;
        let mut fr_6718: f64 = f64::NAN;
        let mut L_6719: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9294: f64 = f64::NAN;
        let mut c_3_9295: f64 = f64::NAN;
        let mut u_3_9297: f64 = f64::NAN;
        let mut u_4_9298: f64 = f64::NAN;
        y_6714 = self.f_lvl_969(&S_6709);
        T_6715 = S_6709.T_.get();
        c_6716 = self.f_FCOL_973_0(&S_6709, y_6714);
        w_6717 = ((3.4 + (2.0 * S_6709.fl_.get())) + (2.0 * S_6709.sg_.get()));
        fr_6718 = (1.0 - (0.8 * S_6709.G_.r().get(3)));
        L_6719 = Arr::<f64>::of(vec![1.0, 3.0, 2.0, 4.0, 5.0, 3.0, 5.0, 2.0, 4.0, 1.0, 2.0]);
        x_6712 = i64f(m::floor((c_6716 - w_6717)));;
        'l1: while ((x_6712 as f64) <= (c_6716 + w_6717)) {
            u_6713 = self.f_hsh_84_0((((x_6712 as f64) * 1.9) + (i64f(m::floor(((T_6715 * 2.6) + (self.f_hsh_84_1(x_6712) * 3.0)))) as f64)));;
            if (u_6713 > 0.3) {
                self.f_rpx_1018_0(&S_6709, x_6712, (y_6714 + 1), self.g_WHT_5810, (0.8 * fr_6718));
            }
            if (u_6713 > 0.55) {
                self.f_rpx_1018_2(&S_6709, x_6712, ((y_6714 + 2) + (i32i(x_6712) & i32i(1))), &hi_6711, (0.55 * fr_6718));
            }
            x_6712 = x_6712 + 1;
        }
        self.f_PLUME_1042((i64f(m::round(c_6716)) - 5), y_6714, &L_6719, ((fr_6718 * ((0.4 + (0.3 * S_6709.fl_.get())) + (0.75 * S_6709.sg_.get()))) * (0.85 + (0.15 * m::sin((T_6715 * 3.0))))), 0.62, (S_6709.bw__.get() * 0.05));
        if (self.f_rU_134() < (((dt_6710 * 14.0) * fr_6718) * (S_6709.fl_.get() + (2.0 * S_6709.sg_.get())))) {
            let _ = S_6709.sp2_.get().push({ let t0: f64 = (c_6716 + self.f_rR_135_0((-4), 4)); let t1: f64 = ((y_6714 - 1) as f64); let t2: f64 = (self.f_rR_135_0((-14), 14) + (S_6709.bw__.get() * 3.0)); let t3: f64 = self.f_rR_135_0((-22), (-8)); let t4: f64 = 1e-7; R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
        }
        if (S_6709.P_.r().get(4) > 0.1) {
            u_3_9297 = (S_6709.T_.get() % 5.1);;
            c_2_9294 = (self.f_smooth01_150(u_3_9297, 0.0, 0.45) * (1.0 - self.f_smooth01_150(u_3_9297, 0.7, 1.7)));;
            self.f_PLUME_1042(42, (y_6714 + 1), &Arr::<f64>::of(vec![2.0, 5.0, 4.0, 9.0, 13.0, 8.0, 15.0, 10.0, 6.0]), (c_2_9294 * S_6709.P_.r().get(4)), 0.9, 0.12);
            u_4_9298 = ((S_6709.T_.get() + 2.4) % 6.7);;
            c_3_9295 = (self.f_smooth01_150(u_4_9298, 0.0, 0.45) * (1.0 - self.f_smooth01_150(u_4_9298, 0.7, 1.6)));;
            self.f_PLUME_1042(62, (y_6714 + 1), &Arr::<f64>::of(vec![3.0, 7.0, 5.0, 10.0, 8.0, 4.0, 2.0]), (c_3_9295 * S_6709.P_.r().get(4)), 0.85, 0.1);
        }
    }

    fn f_pd2_648_5(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = x_4446;;
        y_2_8272 = y_4447;;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_FLUME_1057(&self, S_6700: &R<S8>, M_6701: &R<S25>, dt_6702: f64, hi_6703: &Arr<f64>) {
        let mut y_6704: i64 = 0;
        let mut u_6705: f64 = f64::NAN;
        let mut T_6706: f64 = f64::NAN;
        let mut a_6707: f64 = f64::NAN;
        let mut x_6708: i64 = 0;
        let mut y_2_9291: i64 = 0;
        let mut x_2_9292: i64 = 0;
        T_6706 = S_6700.T_.get();
        a_6707 = self.f_clamp_2_0((S_6700.wv__.get() / 0.5), 0, 1);
        if (S_6700.G_.r().get(3) > 0.5) {
            y_6704 = 44;;
            'l1: while (y_6704 < 48) {
                self.f_pd2_648_3(111, y_6704, 99, [240.0, 248.0, 255.0], 0.9);
                y_6704 = y_6704 + 1;
            }
            return;
        }
        if (a_6707 < 0.05) {
            return;
        }
        x_6708 = 98;;
        'l2: while (x_6708 < 111) {
            if ((((((x_6708 as f64) - (T_6706 * 14.0)) % 6.0) + 6.0) % 6.0) < 2.4) {
                self.f_pd2_648_5(x_6708, 42, 99, &hi_6703, (0.7 * a_6707));
            }
            x_6708 = x_6708 + 1;
        }
        y_2_9291 = 43;;
        'l3: while (y_2_9291 < 48) {
            u_6705 = (((((y_2_9291 as f64) - (T_6706 * 26.0)) % 5.0) + 5.0) % 5.0);;
            x_2_9292 = (111 + (if (y_2_9291 > 44) { 1 } else { 0 }));;
            if (u_6705 < 4.0) {
                self.f_pd2_648_5(x_2_9292, y_2_9291, 99, &hi_6703, 0.9);
            }
            if ((u_6705 < 2.5) && (a_6707 > 0.4)) {
                self.f_pd2_648_5((x_2_9292 + 1), y_2_9291, 99, &hi_6703, 0.55);
            }
            y_2_9291 = y_2_9291 + 1;
        }
        if (self.f_rU_134() < ((dt_6702 * 7.0) * a_6707)) {
            let _ = S_6700.sp2_.get().push({ let t0: f64 = (107.0 + self.f_rR_135_0((-2), 3)); let t1: f64 = ((self.f_lvl_969(&S_6700) - 1) as f64); let t2: f64 = self.f_rR_135_0((-16), 0); let t3: f64 = self.f_rR_135_0((-16), (-5)); let t4: f64 = 1e-7; R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
        }
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SPL_1021(&self, S_6403: &R<S8>, dt_6404: f64, hi_6405: &Arr<f64>) {
        let mut i_6406: i64 = 0;
        let mut q_6407: R<S24> = <R<S24>>::u();
        i_6406 = (S_6403.sp2_.r().len() - 1);;
        'l1: while (i_6406 >= 0) {
            'c1: {
                q_6407 = S_6403.sp2_.r().get(i_6406);;
                {  let t0 = q_6407.t_.get(); let t1 = (t0 + dt_6404); q_6407.t_.set(t1);  };
                {  let t2 = q_6407.vy_.get(); let t3 = (t2 + (70.0 * dt_6404)); q_6407.vy_.set(t3);  };
                {  let t4 = q_6407.x_.get(); let t5 = (t4 + (q_6407.vx_.get() * dt_6404)); q_6407.x_.set(t5);  };
                {  let t6 = q_6407.y_.get(); let t7 = (t6 + (q_6407.vy_.get() * dt_6404)); q_6407.y_.set(t7);  };
                if ((q_6407.t_.get() > 1.3) || (q_6407.y_.get() > { let t8 = q_6407.g_.get(); if tr(t8) { t8 } else { 57.0 } })) {
                    let _ = S_6403.sp2_.r().splice((i_6406 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_6(q_6407.x_.get(), q_6407.y_.get(), 99, &{ let t9 = q_6407.c_.get(); if t9.some() { t9 } else { hi_6405.clone() } }, (1.0 - (q_6407.t_.get() * 0.6)));
                if q_6407.c_.get().some() {
                    self.f_pd2_648_6((q_6407.x_.get() + 1.0), q_6407.y_.get(), 99, &q_6407.c_.get(), (0.9 - (q_6407.t_.get() * 0.6)));
                }
            }
            i_6406 = i_6406 - 1;
        }
    }

    fn f_floorAt_1054_0(&self, x_6671: f64, d_6672: f64) -> f64 {
        let l_g_TOPY_5755 = self.g_TOPY_5755.sl();
        let mut x_2_9278: i64 = 0;
        let mut d_2_9279: i64 = 0;
        x_2_9278 = self.f_clamp_2_1(i64f(m::floor(x_6671)), 0, 127);;
        d_2_9279 = i64f(m::floor(d_6672));;
        return (if (d_2_9279 < 1) { l_g_TOPY_5755.get(x_2_9278) } else { ((if (x_2_9278 < 50) { (50 + (if (((d_2_9279 as f64) > 1.5) && (x_2_9278 < 34)) { 1 } else { 0 })) } else { 60 }) as f64) });
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_wetp_1053(&self, x_6669: f64, y_6670: f64) -> bool {
        let mut x_2_9276: i64 = 0;
        let mut y_2_9277: i64 = 0;
        x_2_9276 = i64f(m::floor(x_6669));;
        y_2_9277 = i64f(m::floor(y_6670));;
        return (((((x_2_9276 < 0) || (y_2_9277 < 0)) || (x_2_9276 > 127)) || (y_2_9277 > 63)) || !(self.g_DRY_5756.r().geti(((y_2_9277 * 128) + x_2_9276)) != 0));
    }

    fn f_F_RAIN_1055(&self, k_6673: &R<S12>, S_6674: &R<S8>, sl_6675: f64, am_6676: f64, len_6677: i64, hi_6678: &Arr<f64>, shc_6679: &Arr<f64>) {
        let mut P_6680: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6681: f64 = f64::NAN;
        let mut i_6682: i64 = 0;
        let mut j_6683: i64 = 0;
        let mut r_6684: R<S26> = <R<S26>>::u();
        let mut x_6685: f64 = f64::NAN;
        let mut y_6686: f64 = f64::NAN;
        let mut D_6687: f64 = f64::NAN;
        let mut g_6688: f64 = f64::NAN;
        P_6680 = S_6674.P_.get();
        dt_6681 = k_6673.dt_.get();
        i_6682 = 0;;
        'l1: while (i_6682 < 110) {
            'c1: {
                r_6684 = S_6674.rn_.r().get(i_6682);;
                if ((!r_6684.on_.get() && (r_6684.y_.get() > 0.0)) && (am_6676 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6684.y_.get(); let t1 = (t0 + ((dt_6681 * ((62.0 + (34.0 * P_6680.get(8))) + (24.0 * P_6680.get(4)))) * r_6684.s_.get())); r_6684.y_.set(t1);  };
                {  let t2 = r_6684.x_.get(); let t3 = (t2 + ((dt_6681 * sl_6675) * 70.0)); r_6684.x_.set(t3);  };
                g_6688 = (if tr(r_6684.d_.get()) { self.f_floorAt_1054_0(r_6684.x_.get(), (r_6684.d_.get() - 1.0)) } else { 62.0 });;
                if (r_6684.y_.get() > g_6688) {
                    if (((r_6684.on_.get() && tr(r_6684.d_.get())) && (r_6684.y_.get() > 4.0)) && (self.f_rU_134() < 0.8)) {
                        let _ = S_6674.rg_.r().push(Arr::<f64>::of(vec![(r_6684.x_.get() + 1e-7), m::min(62.0, g_6688), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6684.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-30.0 * sl_6675) - 6.0), 130); r_6684.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6676); r_6684.on_.set(t6); };
                }
                if !r_6684.on_.get() {
                    break 'c1;
                }
                D_6687 = (if tr(r_6684.d_.get()) { 99.0 } else { 2.6 });;
                j_6683 = 0;;
                'l2: while (j_6683 < len_6677) {
                    'c2: {
                        x_6685 = (r_6684.x_.get() - (sl_6675 * (j_6683 as f64)));;
                        y_6686 = (r_6684.y_.get() - (j_6683 as f64));;
                        if (!self.f_wetp_1053(x_6685, y_6686) || (((y_6686 < 18.0) && (x_6685 < 62.0)) && ((i_6682 % 2) != 0))) {
                            break 'c2;
                        }
                        self.f_pd2_648_0((x_6685 + 1.0), y_6686, D_6687, &shc_6679, 0.16);
                        self.f_pd2_648_0(x_6685, y_6686, D_6687, &hi_6678, ((if tr(r_6684.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6683 > (len_6677 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6683 = j_6683 + 1;
                }
            }
            i_6682 = i_6682 + 1;
        }
    }

    fn f_F_RING_1019(&self, S_6385: &R<S8>, dt_6386: f64, hi_6387: &Arr<f64>) {
        let mut i_6388: i64 = 0;
        let mut a_6389: f64 = f64::NAN;
        let mut u_6390: i64 = 0;
        let mut q_6391: Arr<f64> = <Arr<f64>>::u();
        let mut y_6392: f64 = f64::NAN;
        i_6388 = (S_6385.rg_.r().len() - 1);;
        'l1: while (i_6388 >= 0) {
            'c1: {
                q_6391 = S_6385.rg_.r().get(i_6388);;
                {  let t0 = q_6391.get(2); let t1 = (t0 + dt_6386); q_6391.set(2, t1);  };
                if (q_6391.get(2) > 0.45) {
                    let _ = S_6385.rg_.r().splice((i_6388 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6389 = (1.0 - (q_6391.get(2) / 0.45));;
                u_6390 = (1 + i64f(m::round((q_6391.get(2) * 5.0))));;
                y_6392 = ((q_6391.get(1) - 1.0) - ((if ((q_6391.get(2) < 0.25) && (q_6391.get(1) < 58.0)) { 1 } else { 0 }) as f64));;
                self.f_pd2_648_6((q_6391.get(0) - (u_6390 as f64)), y_6392, 99, &hi_6387, (a_6389 * 0.7));
                self.f_pd2_648_6((q_6391.get(0) + (u_6390 as f64)), y_6392, 99, &hi_6387, (a_6389 * 0.7));
            }
            i_6388 = i_6388 - 1;
        }
    }

    fn f_pd2_648_7(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SNOW_1020(&self, k_6393: &R<S12>, S_6394: &R<S8>, am_6395: f64) {
        let mut P_6396: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6397: f64 = f64::NAN;
        let mut i_6398: i64 = 0;
        let mut r_6399: R<S27> = <R<S27>>::u();
        let mut x_6400: f64 = f64::NAN;
        let mut q_6401: bool = false;
        let mut T_6402: f64 = f64::NAN;
        P_6396 = S_6394.P_.get();
        dt_6397 = k_6393.dt_.get();
        T_6402 = S_6394.T_.get();
        i_6398 = 0;;
        'l1: while (i_6398 < 60) {
            'c1: {
                r_6399 = S_6394.fk2_.r().get(i_6398);;
                if ((!r_6399.on_.get() && (r_6399.y_.get() > 0.0)) && (am_6395 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6399.y_.get(); let t1 = (t0 + ((dt_6397 * (4.0 + (r_6399.d_.get() * 5.0))) * (1.0 + (P_6396.get(10) * 1.6)))); r_6399.y_.set(t1);  };
                {  let t2 = r_6399.x_.get(); let t3 = (t2 + (dt_6397 * ((k_6393.wf_.get() * 9.0) + (P_6396.get(10) * 4.0)))); r_6399.x_.set(t3);  };
                if (r_6399.y_.get() > self.f_floorAt_1054_0(r_6399.x_.get(), (r_6399.d_.get() * 2.0))) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6399.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6399.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6395); r_6399.on_.set(t6); };
                }
                if !r_6399.on_.get() {
                    break 'c1;
                }
                x_6400 = (r_6399.x_.get() + (m::sin(((T_6402 * 0.8) + r_6399.ph_.get())) * 2.2));;
                if (!self.f_wetp_1053(x_6400, r_6399.y_.get()) || !self.f_wetp_1053((x_6400 + 1.0), (r_6399.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6401 = (r_6399.d_.get() > 0.5);;
                self.f_pd2_648_7(x_6400, r_6399.y_.get(), (if q_6401 { 99.0 } else { 2.99 }), [255.0, 255.0, 255.0], 0.95);
                if q_6401 {
                    self.f_pd2_648_8((x_6400 + 1.0), r_6399.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_8(x_6400, (r_6399.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_8((x_6400 + 1.0), (r_6399.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6398 = i_6398 + 1;
        }
    }

    fn f_floorAt_1054_1(&self, x_6671: f64, d_6672: i64) -> f64 {
        let l_g_TOPY_5755 = self.g_TOPY_5755.sl();
        let mut x_2_9278: i64 = 0;
        let mut d_2_9279: i64 = 0;
        x_2_9278 = self.f_clamp_2_1(i64f(m::floor(x_6671)), 0, 127);;
        d_2_9279 = d_6672;;
        return (if (d_2_9279 < 1) { l_g_TOPY_5755.get(x_2_9278) } else { ((if (x_2_9278 < 50) { (50 + (if (((d_2_9279 as f64) > 1.5) && (x_2_9278 < 34)) { 1 } else { 0 })) } else { 60 }) as f64) });
    }

    fn f_pd2_648_9(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1063(&self, S_6755: &R<S8>, dt_6756: f64, dk_6757: f64, hi_6758: &Arr<f64>) {
        let mut i_6759: i64 = 0;
        let mut r_6760: R<S28> = <R<S28>>::u();
        let mut x_6761: f64 = f64::NAN;
        let mut y_6762: f64 = f64::NAN;
        let mut c1_6763: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6764: [f64; 3] = <[f64; 3]>::u();
        let mut am_6765: f64 = f64::NAN;
        let mut g_6766: f64 = f64::NAN;
        c1_6763 = [255.0, 255.0, 255.0];
        c2_6764 = (if (dk_6757 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6765 = S_6755.P_.r().get(9);
        i_6759 = 0;;
        'l1: while (i_6759 < 24) {
            'c1: {
                r_6760 = S_6755.hs_.r().get(i_6759);;
                if !r_6760.on_.get() {
                    {  let t0 = r_6760.w_.get(); let t1 = (t0 - dt_6756); r_6760.w_.set(t1);  };
                    if (r_6760.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.1, 0.9); r_6760.w_.set(t2); };
                        if (self.f_rU_134() < am_6765) {
                            r_6760.on_.set(true);;
                            r_6760.b_.set(0.0);;
                            {  let t3 = (if ((i_6759 % 3) != 0) { self.f_rR_135_0(2, 126) } else { self.f_rR_135_0(62, 108) }); r_6760.x_.set(t3); };
                            r_6760.y_.set(-4.0);;
                            r_6760.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6760.vx_.set(t4); };
                        }
                    }
                    break 'c1;
                }
                {  let t5 = r_6760.y_.get(); let t6 = (t5 + (r_6760.v_.get() * dt_6756)); r_6760.y_.set(t6);  };
                {  let t7 = r_6760.x_.get(); let t8 = (t7 + (r_6760.vx_.get() * dt_6756)); r_6760.x_.set(t8);  };
                if tr(r_6760.b_.get()) {
                    {  let t9 = r_6760.v_.get(); let t10 = (t9 + (150.0 * dt_6756)); r_6760.v_.set(t10);  };
                }
                if ((r_6760.x_.get() < 0.0) || (r_6760.x_.get() > 127.0)) {
                    r_6760.on_.set(false);;
                    break 'c1;
                }
                g_6766 = (self.f_floorAt_1054_1(r_6760.x_.get(), (if ((i_6759 % 2) != 0) { 1 } else { 0 })) - 1.0);;
                if ((r_6760.y_.get() >= g_6766) && (r_6760.v_.get() > 0.0)) {
                    if (((r_6760.b_.get() > 2.0) || (g_6766 > 55.0)) || ((r_6760.y_.get() > (g_6766 + 6.0)) && tr(r_6760.b_.get()))) {
                        r_6760.on_.set(false);;
                        break 'c1;
                    }
                    {  let t11 = r_6760.b_.get(); let n_ = t11 + 1.0; r_6760.b_.set(n_);  };
                    r_6760.v_.set(((if (r_6760.b_.get() == 1.0) { (-44) } else { (-26) }) as f64));;
                    {  let t12 = self.f_rR_135_0((-16), 16); r_6760.vx_.set(t12); };
                    r_6760.y_.set(g_6766);;
                }
                x_6761 = r_6760.x_.get();;
                y_6762 = r_6760.y_.get();;
                if (!self.f_wetp_1053(x_6761, y_6762) || !self.f_wetp_1053((x_6761 + 1.0), (y_6762 + 1.0))) {
                    break 'c1;
                }
                if (r_6760.v_.get() > 60.0) {
                    self.f_pd2_648_6(x_6761, (y_6762 - 2.0), 99, &hi_6758, 0.4);
                }
                self.f_pd2_648_9(x_6761, y_6762, 99, c1_6763, 1);
                self.f_pd2_648_9((x_6761 + 1.0), y_6762, 99, c1_6763, 1);
                self.f_pd2_648_9(x_6761, (y_6762 + 1.0), 99, c1_6763, 1);
                self.f_pd2_648_9((x_6761 + 1.0), (y_6762 + 1.0), 99, c2_6764, 1);
            }
            i_6759 = i_6759 + 1;
        }
    }

    fn f_PW_929_1(&self, p_5939: &Arr<[f64; 2]>, x_5940: f64) -> f64 {
        let mut i_5941: i64 = 0;
        if ((x_5940 < p_5939.at(0)[0]) || (x_5940 > p_5939.at((p_5939.len() - 1))[0])) {
            return 99.0;
        }
        i_5941 = 1;;
        'l1: while (i_5941 < p_5939.len()) {
            if (x_5940 <= p_5939.at(i_5941)[0]) {
                return (p_5939.at((i_5941 - 1))[1] + (((p_5939.at(i_5941)[1] - p_5939.at((i_5941 - 1))[1]) * (x_5940 - p_5939.at((i_5941 - 1))[0])) / m::max(0.001, (p_5939.at(i_5941)[0] - p_5939.at((i_5941 - 1))[0]))));
            }
            i_5941 = i_5941 + 1;
        }
        return 99.0;
    }

    fn f_pd2_648_10(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8271: i64 = 0;
        let mut y_2_8272: i64 = 0;
        x_2_8271 = i64f(m::floor(x_4446));;
        y_2_8272 = i64f(m::floor(y_4447));;
        if (((((x_2_8271 < 0) || (y_2_8272 < 0)) || (x_2_8271 >= 128)) || (y_2_8272 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8272 * 136) + x_2_8271) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8272 * 128) + x_2_8271) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1062(&self, S_6747: &R<S8>) {
        let l_g_TOPY_5755 = self.g_TOPY_5755.sl();
        let mut i_6748: i64 = 0;
        let mut r_6749: [f64; 3] = <[f64; 3]>::u();
        let mut x_6750: f64 = f64::NAN;
        let mut y_6751: f64 = f64::NAN;
        let mut u_6752: f64 = f64::NAN;
        let mut c1_6753: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6754: Arr<f64> = <Arr<f64>>::u();
        u_6752 = S_6747.G_.r().get(9);
        c1_6753 = self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0]));
        c2_6754 = self.f_C_1(&Arr::of(vec![176.0, 192.0, 234.0]));
        i_6748 = 0;;
        'l1: while (i_6748 < 110) {
            'c1: {
                r_6749 = S_6747.hp_.r().get(i_6748);;
                if (r_6749[2] > u_6752) {
                    break 'c1;
                }
                x_6750 = r_6749[0];;
                y_6751 = l_g_TOPY_5755.getf(x_6750);;
                if ((y_6751 < 28.0) || (m::abs((y_6751 - l_g_TOPY_5755.getf((x_6750 + 1.0)))) > 1.0)) {
                    y_6751 = ((if ((x_6750 > 62.0) && (x_6750 < 90.0)) { i64f(m::round(self.f_PW_929_1(&self.g_RK2_5767, x_6750))) } else { 0 }) as f64);;
                    if ((y_6751 < 40.0) || (y_6751 > 57.0)) {
                        break 'c1;
                    }
                }
                y_6751 = (y_6751 - ((1 - (if ((x_6750 < 34.0) && ((i_6748 % 3) == 2)) { 1 } else { 0 })) as f64));;
                self.f_pd2_648_10(x_6750, y_6751, 99, &c1_6753, 1);
                self.f_pd2_648_10((x_6750 + 1.0), y_6751, 99, &c2_6754, 1);
            }
            i_6748 = i_6748 + 1;
        }
    }

    fn f_F_GUT_1056(&self, S_6689: &R<S8>, dt_6690: f64, a_6691: f64, hi_6692: &Arr<f64>) {
        let mut s_6693: [f64; 4] = <[f64; 4]>::u();
        let mut n_6694: i64 = 0;
        let mut y_6695: f64 = f64::NAN;
        let mut x_6696: f64 = f64::NAN;
        let mut u_6697: f64 = f64::NAN;
        let mut T_6698: f64 = f64::NAN;
        let mut y1_6699: f64 = f64::NAN;
        T_6698 = S_6689.T_.get();
        n_6694 = 0;;
        'l1: while (n_6694 < 7) {
            s_6693 = self.g_SPT_5879.get(n_6694);;
            y1_6699 = { let t0 = s_6693[3]; if tr(t0) { t0 } else { (self.f_lvl_969(&S_6689) as f64) } };;
            if ((a_6691 > 0.4) && (n_6694 < 4)) {
                self.f_pd2_648_6(s_6693[0], s_6693[1], 99, &(if S_6689.M_.get().some() { Arr::of(vec![140.0, 108.0, 168.0]) } else { hi_6692.clone() }), 0.8);
            }
            y_6695 = (s_6693[1] + 1.0);;
            'l2: while (y_6695 < y1_6699) {
                'c2: {
                    u_6697 = (((((y_6695 - (T_6698 * 52.0)) + ((n_6694 * 7) as f64)) % 11.0) + 11.0) % 11.0);;
                    if (u_6697 > ((7.0 * a_6691) + 1.0)) {
                        break 'c2;
                    }
                    x_6696 = (s_6693[0] + (s_6693[2] * (i64f(m::round(m::sqrt(((y_6695 - s_6693[1]) / 5.0)))) as f64)));;
                    self.f_pd2_648_6(x_6696, y_6695, 99, &hi_6692, 0.9);
                    if (u_6697 < 4.0) {
                        self.f_pd2_648_6((x_6696 + 1.0), y_6695, 99, &hi_6692, 0.5);
                    }
                }
                y_6695 = y_6695 + 1.0;
            }
            if (self.f_rU_134() < ((dt_6690 * 9.0) * a_6691)) {
                let _ = S_6689.sp2_.get().push({ let t1: f64 = (s_6693[0] + (s_6693[2] * m::sqrt(((y1_6699 - s_6693[1]) / 5.0)))); let t2: f64 = (y1_6699 - 1.0); let t3: f64 = self.f_rR_135_0((-12), 12); let t4: f64 = self.f_rR_135_0((-22), (-8)); let t5: f64 = 1e-7; R::new(S24 { x_: Cell::new(t1), y_: Cell::new(t2), vx_: Cell::new(t3), vy_: Cell::new(t4), t_: Cell::new(t5), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(f64::NAN) }) });
            }
            n_6694 = n_6694 + 1;
        }
    }

    fn f_F_LEAF_1059(&self, S_6720: &R<S8>, dt_6721: f64) {
        let mut a_6722: f64 = f64::NAN;
        let mut i_6723: i64 = 0;
        let mut q_6724: R<S29> = <R<S29>>::u();
        let mut y_6725: f64 = f64::NAN;
        let mut a_2_9299: bool = false;
        a_6722 = m::max(S_6720.P_.r().get(5), S_6720.P_.r().get(4));
        if (((a_6722 > 0.1) && (self.f_rU_134() < ((dt_6721 * (1.2 + (3.4 * self.f_GU_966_0(&S_6720, 8)))) * a_6722))) && (S_6720.lf2_.r().len() < 14)) {
            let _ = S_6720.lf2_.get().push({ let t0: f64 = self.f_rR_135_0(4, 14); let t1: f64 = self.f_rR_135_0(35, 45); let t2: f64 = self.f_rR_135_0(0, 5); let t3: f64 = self.f_rR_135_1(0.85, 1.35); let t4: f64 = self.f_rU_134(); R::new(S29 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), s_: Cell::new(t3), c_: Cell::new(t4) }) });
        }
        i_6723 = (S_6720.lf2_.r().len() - 1);;
        'l1: while (i_6723 >= 0) {
            'c1: {
                q_6724 = S_6720.lf2_.r().get(i_6723);;
                {  let t5 = q_6724.t_.get(); let t6 = (t5 + dt_6721); q_6724.t_.set(t6);  };
                {  let t7 = q_6724.x_.get(); let t8 = (t7 + (((dt_6721 * 25.0) * q_6724.s_.get()) * (0.75 + (0.35 * m::sin((q_6724.t_.get() * 1.3)))))); q_6724.x_.set(t8);  };
                y_6725 = ((q_6724.y_.get() + (5.0 * m::sin(((q_6724.t_.get() * 1.5) * q_6724.s_.get())))) - (m::max(0.0, (q_6724.x_.get() - 20.0)) * 0.1));;
                if (q_6724.x_.get() > 130.0) {
                    let _ = S_6720.lf2_.r().splice((i_6723 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_2_9299 = (m::sin((q_6724.t_.get() * 4.0)) > 0.0);;
                self.f_pd2_648_9(q_6724.x_.get(), y_6725, 99, (if (q_6724.c_.get() > 0.35) { [124.0, 196.0, 108.0] } else { [255.0, 156.0, 180.0] }), 1);
                self.f_pd2_648_9((q_6724.x_.get() + 1.0), (y_6725 - ((if a_2_9299 { 1 } else { 0 }) as f64)), 99, (if (q_6724.c_.get() > 0.35) { [80.0, 160.0, 100.0] } else { [232.0, 108.0, 148.0] }), 1);
            }
            i_6723 = i_6723 - 1;
        }
    }

    fn f_F_ICE_1060(&self, S_6726: &R<S8>, a_6727: f64, hi_6728: &Arr<f64>) {
        let mut i_6729: i64 = 0;
        let mut j_6730: i64 = 0;
        let mut q_6731: i64 = 0;
        let mut u_6732: f64 = f64::NAN;
        let mut p_6733: [f64; 2] = <[f64; 2]>::u();
        i_6729 = 0;;
        'l1: while (i_6729 < self.g_ICX_5884.len()) {
            'c1: {
                p_6733 = self.g_ICX_5884.get(i_6729);;
                if ((i_6729 > 14) && (S_6726.ba_.get() > 0.01)) {
                    break 'c1;
                }
                q_6731 = i64f(m::round((a_6727 * (2.0 + (2.6 * self.f_hsh_84_0(((i_6729 as f64) * 3.3)))))));;
                j_6730 = 0;;
                'l2: while (j_6730 < q_6731) {
                    self.f_pd2_648_8(p_6733[0], (p_6733[1] + (j_6730 as f64)), 99, (if (j_6730 < (q_6731 - 1)) { [244.0, 250.0, 255.0] } else { [200.0, 224.0, 255.0] }), 0.92);
                    j_6730 = j_6730 + 1;
                }
                if (S_6726.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_6732 = (((S_6726.T_.get() * 0.7) + ((i_6729 as f64) * 0.37)) % 1.0);;
                if (u_6732 < 0.5) {
                    self.f_pd2_648_6(p_6733[0], ((p_6733[1] + (q_6731 as f64)) + ((u_6732 * u_6732) * 40.0)), 99, &hi_6728, 0.8);
                }
            }
            i_6729 = i_6729 + 1;
        }
    }

    fn f_FALL_1061(&self, k_6734: &R<S12>, S_6735: &R<S8>, M_6736: &R<S25>, dk_6737: f64, hi_6738: &Arr<f64>) {
        let mut P_6739: Arr<f64> = <Arr<f64>>::u();
        let mut G_6740: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6741: f64 = f64::NAN;
        let mut am_6742: f64 = f64::NAN;
        let mut sl_6743: f64 = f64::NAN;
        let mut shc_6744: Arr<f64> = <Arr<f64>>::u();
        let mut len_6745: i64 = 0;
        let mut u_6746: f64 = f64::NAN;
        let mut am_2_9306: f64 = f64::NAN;
        P_6739 = S_6735.P_.get();
        G_6740 = S_6735.G_.get();
        dt_6741 = k_6734.dt_.get();
        sl_6743 = (((P_6739.get(4) * 0.8) + (P_6739.get(10) * 0.25)) + 0.06);
        shc_6744 = self.f_C_1(&(if (dk_6737 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6745 = i64f(m::round(((3.0 + (4.0 * P_6739.get(8))) + P_6739.get(4))));
        self.f_F_FOAM_1058(&S_6735, dt_6741, &hi_6738);
        self.f_F_FLUME_1057(&S_6735, &M_6736, dt_6741, &hi_6738);
        self.f_F_SPL_1021(&S_6735, dt_6741, &hi_6738);
        if false {
            return;
        }
        am_6742 = ((((P_6739.get(2) * 0.5) + P_6739.get(8)) + (P_6739.get(4) * 0.85)) + (P_6739.get(10) * 0.24));;
        S_6735.rnf_.set((if (am_6742 >= 0.01) { 3.0 } else { m::max(0.0, (S_6735.rnf_.get() - dt_6741)) }));;
        if (S_6735.rnf_.get() > 0.0) {
            self.f_F_RAIN_1055(&k_6734, &S_6735, sl_6743, am_6742, len_6745, &hi_6738, &shc_6744);
        }
        self.f_F_RING_1019(&S_6735, dt_6741, &hi_6738);
        am_2_9306 = (P_6739.get(3) + (P_6739.get(10) * 0.3));;
        S_6735.snf_.set((if (am_2_9306 >= 0.01) { 18.0 } else { m::max(0.0, (S_6735.snf_.get() - dt_6741)) }));;
        if (S_6735.snf_.get() > 0.0) {
            self.f_F_SNOW_1020(&k_6734, &S_6735, am_2_9306);
        }
        S_6735.hlf_.set((if (P_6739.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6735.hlf_.get() - dt_6741)) }));;
        if (S_6735.hlf_.get() > 0.0) {
            self.f_HAIL_1063(&S_6735, dt_6741, dk_6737, &hi_6738);
        }
        if (G_6740.get(9) > 0.01) {
            self.f_H_LIE_1062(&S_6735);
        }
        if (P_6739.get(8) > 0.05) {
            self.f_F_GUT_1056(&S_6735, dt_6741, P_6739.get(8), &hi_6738);
        }
        self.f_F_LEAF_1059(&S_6735, dt_6741);
        u_6746 = m::max(G_6740.get(10), G_6740.get(3));;
        if (u_6746 > 0.1) {
            self.f_F_ICE_1060(&S_6735, u_6746, &hi_6738);
        }
    }

    fn f_POST_1048(&self, k_6639: &R<S12>, S_6640: &R<S8>, M_6641: &R<S25>) {
        let mut Q_6642: Arr<f64> = <Arr<f64>>::u();
        let mut P_6643: Arr<f64> = <Arr<f64>>::u();
        let mut G_6644: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6645: [f64; 3] = <[f64; 3]>::u();
        let mut T_6646: f64 = f64::NAN;
        let mut dt_6647: f64 = f64::NAN;
        let mut a_6648: f64 = f64::NAN;
        let mut u_6649: f64 = f64::NAN;
        let mut c_6650: Arr<f64> = <Arr<f64>>::u();
        let mut q_6651: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6652: f64 = f64::NAN;
        let mut wn_6653: f64 = f64::NAN;
        let mut w1_6654: f64 = f64::NAN;
        let mut off_6655: bool = false;
        let mut dc_6656: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6657: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6658: Arr<f64> = <Arr<f64>>::u();
        let mut x_6659: f64 = f64::NAN;
        let mut hi_6660: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9269: f64 = f64::NAN;
        let mut a_3_9270: f64 = f64::NAN;
        let mut c_2_9271: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9272: [f64; 3] = <[f64; 3]>::u();
        let mut u_2_9273: f64 = f64::NAN;
        let mut u_3_9274: f64 = f64::NAN;
        Q_6642 = S_6640.W_.get();
        P_6643 = S_6640.P_.get();
        G_6644 = S_6640.G_.get();
        w3_6645 = k_6639.w3_.get();
        T_6646 = S_6640.T_.get();
        dt_6647 = k_6639.dt_.get();
        dk_6652 = (1.0 - w3_6645[0]);
        wn_6653 = w3_6645[2];
        w1_6654 = w3_6645[1];
        off_6655 = false;
        hi_6660 = self.f_C_1(&(if (dk_6652 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        self.g_EDGE_4114.set(self.g_EDGE__5796.get());;
        if !self.g_SKYM_5800.get().some() {
            self.f_TABLES_984(&M_6641);
        }
        dc_6656 = self.f_MIX3_923(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6662: f64 = a0_; let mut h_6663: f64 = a1_;         return (if (h_6663 == 1.0) { w_.f_mix_4(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6662))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3) } else { (if (h_6663 == 2.0) { w_.f_mix_4(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6662))).at(2).d[1].get(), &Arr::of(vec![255.0, 251.0, 232.0]), (if (i_6662 == 7.0) { 0.3 } else { 0.8 })) } else { w_.f_C_1(&Arr::of(vec![255.0, 253.0, 238.0])) }) });
 } }); FnV::of(r_) }, &S_6640, w3_6645);;
        hc_6657 = self.f_SCOL_924(Sym(105), &S_6640, w3_6645);;
        sky_6658 = self.f_SCOL_924(Sym(117), &S_6640, w3_6645);;
        a_6648 = ((((Q_6642.get(0) + (Q_6642.get(6) * 0.75)) + (Q_6642.get(5) * 0.8)) + (Q_6642.get(11) * 0.4)) * self.f_smooth01_150(wn_6653, 0.5, 1.0));;
        if (a_6648 > 0.03) {
            self.f_STARS_1023(&S_6640, a_6648);
        }
        if (w1_6654 > 0.02) {
            self.f_L_LOW_1010(&hc_6657, (w1_6654 * (0.4 + (0.3 * S_6640.dsc_.r().get(4)))), 21, 43, 62, 22);
        }
        if (wn_6653 > 0.02) {
            self.f_L_LOW_1010(&hc_6657, (wn_6653 * ((0.42 * (1.0 - S_6640.dsc_.r().get(4))) + 0.16)), 40, 43, 66, 14);
        }
        self.g_S_DAY_5838.set(w3_6645[0]);;
        self.f_FRONT_1025(&S_6640, &M_6641, w3_6645, T_6646, dt_6647);
        if (S_6640.dsc_.r().get(1) < 50.0) {
            self.f_L_DISC_1011(S_6640.dsc_.r().get(0), S_6640.dsc_.r().get(1), (4.7 + (1.2 * w1_6654)), &dc_6656, &hc_6657, (S_6640.dsc_.r().get(2) * S_6640.dfa_.get()));
        }
        if (S_6640.dsc_.r().get(3) < 50.0) {
            self.f_L_DISC_1011(S_6640.mx__.get(), S_6640.dsc_.r().get(3), 4.4, &dc_6656, &hc_6657, (S_6640.dsc_.r().get(2) * S_6640.dfa_.get()));
        }
        c_6650 = self.f_MIX3_923(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6664: f64 = a0_; let mut h_6665: f64 = a1_;         return (if (h_6665 == 0.0) { Arr::<f64>::of(vec![250.0, 252.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6664))).atf(h_6665).d[0].get(), (if (h_6665 == 1.0) { 0.36 } else { 0.42 })) });
 } }); FnV::of(r_) }, &S_6640, w3_6645);;
        q_6651 = Arr::<f64>::of(vec![(c_6650.get(0) * 0.87), (c_6650.get(1) * 0.9), (c_6650.get(2) * 0.98)]);;
        u_6649 = self.f_smooth01_150(S_6640.sno_.get(), 0.1, 0.95);;
        if (u_6649 > 0.01) {
            self.f_L_SNOWG_1005(&c_6650, &q_6651, u_6649);
            self.f_L_CAP_1004(&c_6650, u_6649);
        }
        self.f_ROOF_1041(&S_6640, &M_6641, dt_6647, &Arr::<Arr<f64>>::of(vec![c_6650.clone(), q_6651.clone()]), &hi_6660);
        if ((P_6643.get(5) + P_6643.get(4)) > 0.05) {
            self.f_L_GUST_1037(&S_6640, &hc_6657, ((0.55 * P_6643.get(5)) + (0.3 * P_6643.get(4))));
        }
        if (Q_6642.get(6) > 0.02) {
            self.f_L_SHADE_1009(&S_6640, (Q_6642.get(6) * (((0.3 * w3_6645[0]) + (0.14 * w1_6654)) + (0.2 * wn_6653))));
        }
        if (P_6643.get(1) > 0.02) {
            self.f_L_SWEEP_1036(&S_6640, &hc_6657, (P_6643.get(1) * (((0.34 * w3_6645[0]) + (0.26 * w1_6654)) + (0.2 * wn_6653))));
        }
        if (S_6640.bz_.get() > 0.03) {
            self.f_L_BREEZE_1038(&S_6640, &hc_6657, (S_6640.bz_.get() * (((0.6 * w3_6645[0]) + (0.42 * w1_6654)) + (0.36 * wn_6653))));
        }
        if (P_6643.get(11) > 0.02) {
            self.f_L_BEAM_1039(&S_6640, &hc_6657, (P_6643.get(11) * (((0.52 * w3_6645[0]) + (0.42 * w1_6654)) + (0.34 * wn_6653))));
        }
        a_2_9269 = (((((Q_6642.get(0) + Q_6642.get(5)) + (Q_6642.get(6) * 0.9)) + (Q_6642.get(3) * 0.4)) + (Q_6642.get(9) * 0.4)) + (Q_6642.get(1) * 0.2));;
        u_2_9273 = ((a_2_9269 * (((w1_6654 * 0.7) + (wn_6653 * 0.36)) + (w3_6645[0] * 0.1))) + (Q_6642.get(11) * (0.26 + (0.26 * w1_6654))));;
        if (u_2_9273 > 0.02) {
            self.f_L_RIM_1006(&dc_6656, m::min(0.8, u_2_9273));
        }
        if !off_6655 {
            self.f_FLASH_1027(&S_6640, &M_6641, dt_6647, &Q_6642, w1_6654);
        }
        self.f_RAINBOW_1014(&S_6640, w3_6645, dt_6647);
        {  let t0 = self.f_ap_920_1(S_6640.tl_.get(), (if (tr(S_6640.H_.get()) || (S_6640.wi_.get() == 4.0)) { 1 } else { 0 }), (dt_6647 / 9.0)); S_6640.tl_.set(t0); };
        self.f_SHADOWS_1035(&S_6640, w3_6645);
        a_3_9270 = (((((Q_6642.get(0) + Q_6642.get(5)) + (Q_6642.get(6) * 0.7)) + (Q_6642.get(9) * 0.5)) * (1.0 - wn_6653)) * (1.0 - (0.6 * w1_6654)));;
        if (a_3_9270 > 0.05) {
            self.f_GLINT_1033(&S_6640, &M_6641, a_3_9270);
        }
        c_2_9271 = self.f_MIX3_923(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6666: f64 = a0_; let mut h_6667: f64 = a1_;         return (if tr(h_6667) { w_.f_mix_4(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).atf(h_6667).d[1].get(), &(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).atf(h_6667).d[2].get(), 0.4) } else { (if ((((((i_6666 == 0.0) || (i_6666 == 1.0)) || (i_6666 == 3.0)) || (i_6666 == 5.0)) || (i_6666 == 7.0)) || (i_6666 == 11.0)) { w_.f_mix_4(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).at(0).d[2].get(), &(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).at(0).d[3].get(), 0.14) } else { w_.f_mix_4(&(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).at(0).d[1].get(), &(w_.g_SC_5735.dg(w_.g_WXN_4055.getf(i_6666))).at(0).d[2].get(), 0.35) }) });
 } }); FnV::of(r_) }, &S_6640, w3_6645);;
        self.f_CSMOKE_1047(&S_6640, &k_6639, &c_2_9271, 0.85);
        c_3_9272 = [m::min(255.0, ((sky_6658.get(0) * 0.7) + 76.0)), m::min(255.0, ((sky_6658.get(1) * 0.7) + 76.0)), m::min(255.0, ((sky_6658.get(2) * 0.7) + 76.0))];;
        if (Q_6642.get(7) > 0.02) {
            self.f_L_FOG_1024(&self.f_PCOL_926(Sym(143), &S_6640, w3_6645), Q_6642.get(7), T_6646, &S_6640, &M_6641);
            x_6659 = (if (S_6640.dsc_.r().get(1) < 50.0) { S_6640.dsc_.r().get(1) } else { S_6640.dsc_.r().get(3) });;
            self.f_L_PATCH_1012((if (w1_6654 > 0.5) { 21 } else { 34 }), x_6659, &dc_6656, (Q_6642.get(7) * (((w3_6645[0] * 0.75) + (w1_6654 * 0.55)) + (wn_6653 * 0.3))));
        }
        if (P_6643.get(1) > 0.02) {
            self.f_L_MIST_1040(&S_6640, (self.f_PCOL_926(Sym(170), &S_6640, w3_6645)).mapv::<f64, 3>(|b0_: f64, b1_: i64| -> f64 { let mut v_6668: f64 = b0_;         return m::min(255.0, ((v_6668 * 0.75) + (64.0 * (1.0 - (0.5 * wn_6653)))));
 }), (0.72 * P_6643.get(1)));
        }
        if (S_6640.tl_.get() > 0.02) {
            self.f_L_TOWN_1028(&S_6640, S_6640.tl_.get(), Q_6642.get(7));
        }
        self.f_LAMPS_1032(&k_6639, &S_6640, &M_6641, dk_6652);
        u_3_9274 = ((((G_6644.get(2) + G_6644.get(8)) + (0.7 * G_6644.get(10))) + (0.4 * G_6644.get(9))) + (0.6 * G_6644.get(4)));;
        if (u_3_9274 > 0.05) {
            self.f_PUDDLES_1046(&S_6640, &Arr::<f64>::of(vec![(sky_6658.get(0) * 0.92), (sky_6658.get(1) * 0.94), sky_6658.get(2)]), u_3_9274, T_6646, G_6644.get(10), dk_6652);
        }
        self.f_RIVER_1044(&S_6640, T_6646, (((0.3 + (0.2 * w1_6654)) + (0.3 * wn_6653)) * (1.0 - (0.6 * Q_6642.get(7)))), (0.5 * G_6644.get(3)), c_3_9272, (0.8 * dk_6652));
        self.f_RIVX_1045(&S_6640, &M_6641, T_6646, dt_6647, c_3_9272, w1_6654, wn_6653, &dc_6656);
        self.f_FALL_1061(&k_6639, &S_6640, &M_6641, dk_6652, &hi_6660);
    }

    fn f_anon_963(&self, k_6096: &R<S12>, S_6097: &R<S8>, M_6098: &R<S25>) {
        self.f_POST_1048(&k_6096, &S_6097, &M_6098);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6811: i64 = 0;
        let mut y_2_6812: i64 = 0;
        let mut c_2_6813: Arr<f64> = <Arr<f64>>::u();
        x_2_6811 = x_367;;
        y_2_6812 = y_368;;
        if (((((x_2_6811 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6811 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6812 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6812 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6813 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6812 * 128) + x_2_6811) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6813.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6813.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6813.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6813.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6813.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6813.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8160: i64 = 0;
        let mut y_2_8161: i64 = 0;
        x_2_8160 = i64f(m::floor(x_4203));;
        y_2_8161 = i64f(m::floor(y_4204));;
        if (((((x_2_8160 >= 0) && (y_2_8161 >= 0)) && (x_2_8160 < 128)) && (y_2_8161 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8160, y_2_8161)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_8160, y_2_8161, &col_4206, a_4207);
        }
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S25>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8266: R<S20> = <R<S20>>::u();
        let mut r_2_8268: i64 = 0;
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
                q_3_8266 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8266.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8266.a_.set(t7);  };
                if (q_3_8266.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8266.a_.get() / 0.85));;
                if tr(q_3_8266.w_.get()) {
                    r_4444 = (1.0 + (q_3_8266.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8266.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8266.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[127].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8268 = i64f(m::round((q_3_8266.a_.get() * 4.0)));;
                    self.f_pd2_648_8(((q_3_8266.x_.get() - 1.0) - (r_2_8268 as f64)), ((q_3_8266.y_.get() - 2.0) + ((if (r_2_8268 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_8(((q_3_8266.x_.get() + 1.0) + (r_2_8268 as f64)), ((q_3_8266.y_.get() - 2.0) + ((if (r_2_8268 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_8(q_3_8266.x_.get(), (q_3_8266.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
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
        let mut hi_2_8252: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8252 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648_0((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8252, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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
            self.f_pd2_648_7(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_7((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_7(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_7((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_947(&self, c_6022: &R<S9>, o_6023: &R<S0>) {
        let l_g_PQ9_6015 = self.g_PQ9_6015.sl();
        let l_g_PK9_6014 = self.g_PK9_6014.sl();
        let l_g_LUT_6005 = self.g_LUT_6005.sl();
        let l_g_RIM_6006 = self.g_RIM_6006.sl();
        let l_g_SNO_6007 = self.g_SNO_6007.sl();
        let l_g_NC_6010 = self.g_NC_6010.sl();
        let l_g_GM_6012 = self.g_GM_6012.sl();
        let l_g_D_6000 = self.g_D_6000.sl();
        let l_g_EM_6008 = self.g_EM_6008.sl();
        let l_g_DN_6001 = self.g_DN_6001.sl();
        let l_g_NS_6009 = self.g_NS_6009.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6024: R<S12> = <R<S12>>::u();
        let mut x0_6025: Sym = Sym(0);
        let mut S_6026: R<S8> = <R<S8>>::u();
        let mut dt_6027: f64 = f64::NAN;
        let mut x_6028: i64 = 0;
        let mut y_6029: i64 = 0;
        let mut i_6030: i64 = 0;
        let mut j_6031: i64 = 0;
        let mut e1_6032: f64 = f64::NAN;
        let mut wd_6033: f64 = f64::NAN;
        let mut wn_6034: f64 = f64::NAN;
        let mut w3_6035: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6036: f64 = f64::NAN;
        let mut wi_6037: i64 = 0;
        let mut G_6038: R<S13> = <R<S13>>::u();
        let mut gc_6039: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6040: f64 = f64::NAN;
        let mut vg_6041: f64 = f64::NAN;
        let mut back_6042: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6043: f64 = f64::NAN;
        let mut wr_6044: f64 = f64::NAN;
        let mut st_6045: f64 = f64::NAN;
        let mut sno_6046: f64 = f64::NAN;
        let mut wash_6047: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6048: f64 = f64::NAN;
        let mut fl_6049: f64 = f64::NAN;
        let mut pa_6050: bool = false;
        let mut ph_6051: i64 = 0;
        let mut ck_6052: bool = false;
        let mut q_6053: R<S14> = <R<S14>>::u();
        let mut op_6054: R<S15> = <R<S15>>::u();
        let mut col_6055: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6056: f64 = f64::NAN;
        let mut resp_6057: f64 = f64::NAN;
        let mut g1_6058: f64 = f64::NAN;
        let mut u_6059: f64 = f64::NAN;
        let mut v_6060: f64 = f64::NAN;
        let mut a_6061: f64 = f64::NAN;
        let mut p_6062: i64 = 0;
        let mut rm_6063: f64 = f64::NAN;
        let mut sn_6064: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6065: f64 = f64::NAN;
        let mut gy_6066: f64 = f64::NAN;
        let mut key_6067: i64 = 0;
        let mut ss_6068: f64 = f64::NAN;
        let mut ez_6069: f64 = f64::NAN;
        let mut eg_6070: f64 = f64::NAN;
        let mut s0b_6071: f64 = f64::NAN;
        let mut rk_6072: f64 = f64::NAN;
        let mut tr_6073: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6074: f64 = f64::NAN;
        let mut s1_6075: f64 = f64::NAN;
        let mut s2_6076: f64 = f64::NAN;
        let mut sa_6077: f64 = f64::NAN;
        let mut Z_6078: Ta<u8> = <Ta<u8>>::u();
        let mut m_6079: i64 = 0;
        let mut d_6080: f64 = f64::NAN;
        let mut s_6081: f64 = f64::NAN;
        let mut r_6082: f64 = f64::NAN;
        let mut g_6083: f64 = f64::NAN;
        let mut b_6084: f64 = f64::NAN;
        let mut u1_6085: f64 = f64::NAN;
        let mut l1_6086: f64 = f64::NAN;
        let mut o_2_8970: i64 = 0;
        let mut x0_3_8972: f64 = f64::NAN;
        let mut i_2_8973: i64 = 0;
        let mut i_3_8974: i64 = 0;
        let mut i_4_8975: i64 = 0;
        let mut i_5_8976: i64 = 0;
        let mut i_6_8977: i64 = 0;
        let mut i_7_8978: f64 = f64::NAN;
        let mut i_8_8979: i64 = 0;
        let mut i_9_8980: i64 = 0;
        let mut i_10_8981: i64 = 0;
        let mut i_11_8982: i64 = 0;
        let mut wash_2_8983: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_8986: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_8987: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_8988: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_8994: f64 = f64::NAN;
        let mut j_4_8995: i64 = 0;
        let mut p_3_9000: i64 = 0;
        let mut p_4_9001: f64 = f64::NAN;
        let mut p_5_9002: f64 = f64::NAN;
        let mut x_3_9004: i64 = 0;
        let mut x_4_9005: i64 = 0;
        let mut x_5_9006: i64 = 0;
        let mut y_3_9010: i64 = 0;
        let mut y_4_9011: i64 = 0;
        let mut s_3_9020: f64 = f64::NAN;
        let mut s_4_9021: i64 = 0;
        k_6024 = self.f_wk_88(&c_6022, &o_6023);
        if (self.g_def_5996.pal_.get().some() && o_6023.page_.get().some()) {
            x0_6025 = o_6023.page_.get();;
            k_6024.storm_.set((x0_6025 == Sym(134)));;
            k_6024.snow_.set((x0_6025 == Sym(135)));;
            k_6024.rain_.set((((((x0_6025 == Sym(133)) || (x0_6025 == Sym(134))) || (x0_6025 == Sym(137))) || (x0_6025 == Sym(138))) || (x0_6025 == Sym(139))));;
        }
        S_6026 = c_6022.st_.r().pc_.get();
        dt_6027 = k_6024.dt_.get();
        self.g_DD_4030.set(self.g_D_6000.clone());;
        if !S_6026.clone().some() {
            S_6026 = { let t0 = c_6022.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6024.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6024.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6024.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6024.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6024.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6024.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_5996.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { W_: JC::new(<Arr<f64>>::u()), wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), Ld_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), sno_: Cell::new(f64::NAN), sn__: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), bz_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), T_: Cell::new(t9), wv__: Cell::new(f64::NAN), mo_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), sg_: Cell::new(f64::NAN), wx__: Cell::new(f64::NAN), wam_: Cell::new(f64::NAN), wa_: Cell::new(f64::NAN), sht_: Cell::new(f64::NAN), bl__: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), dsc_: JC::new(<Arr<f64>>::u()), mx__: Cell::new(f64::NAN), bw__: Cell::new(f64::NAN), sfr_: JC::new(<R<S22>>::u()), dfa_: Cell::new(f64::NAN), rs_: JC::new(<Arr<R<S23>>>::u()), sp2_: JC::new(<Arr<R<S24>>>::u()), M_: JC::new(<R<S25>>::u()), fsh_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), wet_: Cell::new(false), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), tl_: Cell::new(f64::NAN), lamp_: Cell::new(f64::NAN), wl_: JC::new(<Arr<f64>>::u()), rnf_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S26>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), snf_: Cell::new(f64::NAN), fk2_: JC::new(<Arr<R<S27>>>::u()), hlf_: Cell::new(f64::NAN), hs_: JC::new(<Arr<R<S28>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S29>>>::u()), ba_: Cell::new(f64::NAN), k0_: JC::new(<R<S12>>::u()), bg_: Cell::new(t16), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6026.base_.get());;
            S_6026.k0_.set(k_6024.clone());;
            S_6026.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6026.page_.set(o_6023.page_.get());;
            S_6026.wy_.set((o_6023.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6024, &S_6026) as f64); S_6026.wi_.set(t23); };
            S_6026.W_.r().setf(S_6026.wi_.get(), 1.0);;
            {  let t24 = S_6026.W_.r().slice(f64::NAN, f64::NAN); S_6026.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6024.el_.get(); S_6026.e3_.set(t26); t26 }; S_6026.e2_.set(t25); };
            self.f_BUILD_933(&self.g_M_5999);
            if self.g_def_5996.init_.get().some() {
                self.f_anon_948(&S_6026);
            }
        }
        e1_6032 = (1.0 - m::exp(((-dt_6027) * (if self.g_def_5996.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6026.T_.get(); let t28 = (t27 + dt_6027); S_6026.T_.set(t28);  };
        {  let t29 = S_6026.dr_.get(); let t30 = (t29 + (dt_6027 * (0.8 + (k_6024.wf_.get() * 9.0)))); S_6026.dr_.set(t30);  };
        {  let t31 = S_6026.wv_.get(); let t32 = (t31 + (dt_6027 * (1.6 + (k_6024.wf_.get() * 5.0)))); S_6026.wv_.set(t32);  };
        {  let t33 = S_6026.cx_.get(); let t34 = (t33 + (dt_6027 * (2.6 + (k_6024.wf_.get() * 9.0)))); S_6026.cx_.set(t34);  };
        {  let t35 = S_6026.la_.get(); let t36 = (t35 + ((((if (k_6024.lights_.get() || k_6024.rain_.get()) { 1 } else { 0 }) as f64) - S_6026.la_.get()) * e1_6032)); S_6026.la_.set(t36);  };
        {  let t37 = S_6026.wr_.get(); let t38 = (t37 + ((((if k_6024.rain_.get() { 1 } else { 0 }) as f64) - S_6026.wr_.get()) * e1_6032)); S_6026.wr_.set(t38);  };
        {  let t39 = S_6026.sn_.get(); let t40 = (t39 + ((((if k_6024.snow_.get() { 1 } else { 0 }) as f64) - S_6026.sn_.get()) * e1_6032)); S_6026.sn_.set(t40);  };
        {  let t41 = S_6026.cl_.get(); let t42 = (t41 + ((((if k_6024.cloudy_.get() { 1 } else { 0 }) as f64) - S_6026.cl_.get()) * e1_6032)); S_6026.cl_.set(t42);  };
        {  let t43 = S_6026.st_.get(); let t44 = (t43 + ((((if k_6024.storm_.get() { 1 } else { 0 }) as f64) - S_6026.st_.get()) * e1_6032)); S_6026.st_.set(t44);  };
        {  let t45 = S_6026.hz_.get(); let t46 = (t45 + ((k_6024.haze_.get() - S_6026.hz_.get()) * e1_6032)); S_6026.hz_.set(t46);  };
        if self.g_def_5996.pal_.get().some() {
            x0_3_8972 = (1.0 - m::exp(((-dt_6027) * 0.42)));;
            {  let t47 = S_6026.e3_.get(); let t48 = (t47 + ((k_6024.el_.get() - S_6026.e3_.get()) * x0_3_8972)); S_6026.e3_.set(t48);  };
            {  let t49 = S_6026.e2_.get(); let t50 = (t49 + ((S_6026.e3_.get() - S_6026.e2_.get()) * x0_3_8972)); S_6026.e2_.set(t50);  };
            k_6024.el_.set(S_6026.e2_.get());;
        }
        wd_6033 = self.f_clamp_2_0(((k_6024.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6034 = self.f_clamp_2_0(((0.12 - k_6024.el_.get()) / 0.5), 0, 1);
        w3_6035 = [wd_6033, ((1.0 - wd_6033) - wn_6034), wn_6034];
        {  let t51 = S_6026.bt_.get(); let t52 = (t51 + dt_6027); S_6026.bt_.set(t52);  };
        if (S_6026.bt_.get() > S_6026.bg_.get()) {
            S_6026.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6026.bg_.set(t53); };
            {  let t54 = S_6026.bi_.get(); let n_ = t54 + 1.0; S_6026.bi_.set(n_);  };
            S_6026.bp_.set(({ let t56 = self.g_def_5996.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6026.bi_.get() % (({ let t55 = self.g_def_5996.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6026.st_.get() * self.f_smooth01_150(S_6026.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_6026.bt_.get(), 2.4, 4.2))); S_6026.bo_.set(t57); };
        ew_6036 = (1.0 - m::exp(((-dt_6027) * 0.55)));
        S_6026.page_.set(o_6023.page_.get());;
        if (o_6023.wind_.get() >= 20.0) {
            S_6026.wy_.set(true);;
        } else {
            if (o_6023.wind_.get() < 16.0) {
                S_6026.wy_.set(false);;
            }
        }
        wi_6037 = i64f({  let t58 = (self.f_wxi_638(&k_6024, &S_6026) as f64); S_6026.wi_.set(t58); t58 });;
        i_6030 = 0;;
        'l1: while (i_6030 < 12) {
            { let t59 = S_6026.W1_.get(); let t60 = i_6030; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6030 == wi_6037) { 1 } else { 0 }) as f64) - S_6026.W1_.r().get(i_6030)) * ew_6036)); t59.set(t60, t62);  };
            { let t63 = S_6026.W_.get(); let t64 = i_6030; let t65 = t63.get(t64); let t66 = (t65 + ((S_6026.W1_.r().get(i_6030) - S_6026.W_.r().get(i_6030)) * ew_6036)); t63.set(t64, t66);  };
            i_6030 = i_6030 + 1;
        }
        k_6024.w3_.set(w3_6035);;
        S_6026.k_.set(k_6024.clone());;
        S_6026.M_.set(self.g_M_5999.clone());;
        k_6024.la_.set(S_6026.la_.get());;
        G_6038 = (if self.g_def_5996.gl_.get().some() { self.f_glowOf_640(&self.g_def_5996.gl_.get(), &S_6026.W_.get(), w3_6035) } else { self.g_def_5996.glow_.get() });
        gc_6039 = self.f_m3_628(&G_6038.c_.get(), w3_6035);
        gsr_6040 = self.f_n3_629(&G_6038.s_.get(), w3_6035);
        vg_6041 = self.f_n3_629(&{ let t67 = G_6038.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6035);
        back_6042 = self.f_m3_628(&{ let t68 = (self.g_def_5996.mats_.r().dg(self.g_names_5997.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6035);
        cl_6043 = S_6026.cl_.get();
        wr_6044 = S_6026.wr_.get();
        st_6045 = S_6026.st_.get();
        sno_6046 = S_6026.sn_.get();
        wash_6047 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_5996.wo_.get(); if t70.some() { t70 } else { self.g_def_5996.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_5996.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6044) + (0.4 * st_6045))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6046 * 0.45));
        nt_6048 = self.f_clamp_2_0((wn_6034 + (w3_6035[1] * 0.35)), 0, 1);
        if tr(self.g_def_5996.wk_.get()) {
            wash_6047 = self.f_mix_4(&wash_6047, &self.g_def_5996.wo_.get(), (self.g_def_5996.wk_.get() * (1.0 - (sno_6046 * 0.6))));;
        }
        wash_2_8983 = self.f_mix_4(&wash_6047, &self.f_mix_4(&{ let t72 = self.g_def_5996.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6044) + (0.2 * st_6045))), nt_6048);;
        S_6026.fz_.set(({ let t73 = S_6026.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6024.fl_.get() - { let t74 = S_6026.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6027) * 2.6))))));;
        fl_6049 = (S_6026.fz_.get() * 0.42);
        pa_6050 = (!self.g_def_5996.pal_.get().some() || !(self.g_pkS_6016.get().same(&S_6026.clone())));
        ph_6051 = 0;
        ck_6052 = pa_6050;
        if !pa_6050 {
            self.g_pkH_6017.set(((self.g_pkH_6017.get() + 1) % 4));;
            ph_6051 = self.g_pkH_6017.get();;
        }
        if self.g_def_5996.pal_.get().some() {
            i_2_8973 = 0;;
            'l2: while (i_2_8973 < 12) {
                l_g_PQ9_6015.seti(i_2_8973, i64f(m::round((S_6026.W_.r().get(i_2_8973) * 500.0))));;
                i_2_8973 = i_2_8973 + 1;
            }
            i_3_8974 = 0;;
            'l3: while (i_3_8974 < 3) {
                l_g_PQ9_6015.seti((12 + i_3_8974), i64f(m::round((vg(&w3_6035, i_3_8974) * 500.0))));;
                i_3_8974 = i_3_8974 + 1;
            }
            l_g_PQ9_6015.seti(15, i64f(m::round((S_6026.hz_.get() * 500.0))));;
            l_g_PQ9_6015.seti(16, i64f(m::round((S_6026.la_.get() * 500.0))));;
            l_g_PQ9_6015.seti(17, i64f(m::round((S_6026.wr_.get() * 500.0))));;
            l_g_PQ9_6015.seti(18, i64f(m::round(({ let t75 = S_6026.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6050 {
                i_4_8975 = 0;;
                'l4: while (i_4_8975 < 19) {
                    if !same(l_g_PK9_6014.get(((ph_6051 * 19) + i_4_8975)), l_g_PQ9_6015.get(i_4_8975)) {
                        ck_6052 = true;;
                    }
                    i_4_8975 = i_4_8975 + 1;
                }
            }
            if ck_6052 {
                i_5_8976 = 0;;
                'l5: while (i_5_8976 < 76) {
                    if (pa_6050 || (i64f(m::floor(((i_5_8976 as f64) / 19.0))) == ph_6051)) {
                        l_g_PK9_6014.set(i_5_8976, l_g_PQ9_6015.get((i_5_8976 % 19)));;
                    }
                    i_5_8976 = i_5_8976 + 1;
                }
            }
        }
        if ck_6052 {
            self.g_pkS_6016.set(S_6026.clone());; i_6_8977 = ph_6051;;
            'l6: while (i_6_8977 < 124) {
                q_6053 = self.g_def_5996.mats_.r().dg(self.g_names_5997.get(i_6_8977));
                op_6054 = { let t76 = q_6053._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6055 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6053._1_.get(), q_6053._2_.get(), q_6053._3_.get()]), w3_6035);
                dd_6056 = (1.0 - (q_6053._0_.get() / 5.61));
                resp_6057 = (if (op_6054.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6056) * dd_6056)) } else { op_6054.g_.get() });
                if self.g_def_5996.pal_.get().some() {
                    col_6055 = self.f_palOf_639(&self.g_def_5996.pal_.get(), self.g_names_5997.get(i_6_8977), &q_6053, &S_6026.W_.get(), w3_6035);;
                }
                if op_6054.lm_.get().some() {
                    col_6055 = self.f_mix_4(&col_6055, &self.f_m3_628(&op_6054.lm_.get(), w3_6035), S_6026.lm_.get());;
                }
                if op_6054.off_.get().some() {
                    col_6055 = self.f_mix_4(&self.f_m3_628(&op_6054.off_.get(), w3_6035), &col_6055, S_6026.la_.get());;
                }
                if tr(op_6054.bank_.get()) {
                    col_2_8986 = self.f_mix_4(&col_6055, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6046 * (0.42 - (0.27 * wn_6034))));;
                    col_6055 = self.f_mix_4(&self.f_scl_5(&col_2_8986, ((1.0 - (0.13 * wr_6044)) - (0.17 * st_6045))), &wash_2_8983, 0.12);;
                } else {
                    if tr(op_6054.blt_.get()) {
                        col_6055 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6055, m::min(1.0, (S_6026.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6054.e_.get()) && !self.g_def_5996.pal_.get().some()) {
                            col_3_8987 = self.f_mix_4(&col_6055, &wash_2_8983, m::min(0.85, (cl_6043 * (((((0.34 + (0.13 * wr_6044)) + (0.09 * st_6045)) * ({ let t77 = self.g_def_5996.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_5996.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6056))) * (if (op_6054.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_8977 != 0) { 0.0 } else { 0.3 })))));;
                            col_6055 = self.f_scl_5(&col_3_8987, (1.0 - ((((0.05 * cl_6043) + (0.09 * wr_6044)) + (0.12 * st_6045)) * (if (op_6054.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_8988 = self.f_mix_4(&col_6055, &back_6042, (if tr(op_6054.e_.get()) { 0.0 } else { ((S_6026.hz_.get() * 0.55) * (if (i_6_8977 != 0) { (0.35 + (0.65 * dd_6056)) } else { 0.0 })) }));;
                if ((fl_6049 > 0.004) && !self.g_def_5996.pal_.get().some()) {
                    col_4_8988 = self.f_mix_4(&col_4_8988, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6049 * (0.15 + (0.85 * dd_6056))));;
                }
                g1_6058 = ((gsr_6040 * resp_6057) * (if self.g_def_5996.pal_.get().some() { (if (i_6_8977 != 0) { ((1.0 - (0.75 * w3_6035[1])) - (0.45 * w3_6035[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6043)) - (0.1 * st_6045)) }));
                j_6031 = 0;;
                'l7: while (j_6031 < 32) {
                    u_6059 = ((j_6031 as f64) / ((32 - 1) as f64));
                    v_6060 = (if (tr(op_6054.e_.get()) || tr(op_6054.ns_.get())) { 1.0 } else { (vg_6041 + ((1.0 - vg_6041) * m::min(1.0, (u_6059 * 1.6)))) });
                    a_6061 = (((g1_6058 * u_6059) * u_6059) * (3.0 - (2.0 * u_6059)));
                    p_6062 = (((i_6_8977 * 32) + j_6031) * 3);
                    x_6028 = 0;;
                    'l8: while (x_6028 < 3) {
                        l_g_LUT_6005.set((p_6062 + x_6028), (((col_4_8988.get(x_6028) * v_6060) * (1.0 - a_6061)) + (gc_6039.get(x_6028) * a_6061)));;
                        x_6028 = x_6028 + 1;
                    }
                    j_6031 = j_6031 + 1;
                }
                rm_6063 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6035) * (1.0 - (0.3 * wr_6044)));
                sn_6064 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_8988, (0.12 + (0.42 * wn_6034)));
                x_3_9004 = 0;;
                'l9: while (x_3_9004 < 3) {
                    l_g_RIM_6006.set(((i_6_8977 * 3) + x_3_9004), ((if (x_3_9004 == 0) { 255.0 } else { ((gc_6039.get(x_3_9004) * 0.5) + 127.0) }) * rm_6063));;
                    l_g_SNO_6007.set(((i_6_8977 * 3) + x_3_9004), sn_6064.get(x_3_9004));;
                    x_3_9004 = x_3_9004 + 1;
                }
                if tr(op_6054.nr_.get()) {
                    l_g_RIM_6006.seti((i_6_8977 * 3), (-1));;
                }
                if tr(op_6054.nc_.get()) {
                    l_g_NC_6010.seti(i_6_8977, 1);;
                }
                i_6_8977 = (i_6_8977 + (if pa_6050 { 1 } else { 4 }));;
            }
        }
        gx_6065 = G_6038.x_.get();
        gy_6066 = G_6038.y_.get();
        key_6067 = ((((i64f(m::round((gx_6065 * 4.0))) * 8192) + i64f(m::round((gy_6066 * 4.0)))) * 8192) + i64f(m::round(G_6038.r_.get())));
        if ((key_6067 as f64) != self.g_gkey_6013.get()) {
            self.g_gkey_6013.set((key_6067 as f64));;
            y_6029 = 0;;
            'l10: while (y_6029 < 64) {
                x_4_9005 = 0;;
                'l11: while (x_4_9005 < 128) {
                    i_7_8978 = (((x_4_9005 as f64) - gx_6065) / G_6038.r_.get());;
                    j_3_8994 = (((y_6029 as f64) - gy_6066) / (G_6038.r_.get() * { let t79 = G_6038.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6012.seti(((y_6029 * 128) + x_4_9005), (if (((i_7_8978 * i_7_8978) + (j_3_8994 * j_3_8994)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_8978 * i_7_8978) + (j_3_8994 * j_3_8994)))) * ((32 - 1) as f64)))) }));;
                    x_4_9005 = x_4_9005 + 1;
                }
                y_6029 = y_6029 + 1;
            }
        }
        self.g_B_4029.set(S_6026.buf_.get());;
        self.g_B_4029.r().put(&S_6026.base_.r(), f64::NAN);
        if !self.g_def_5996.noBank_.get() {
            self.f_bank_633(&k_6024, &S_6026, &self.g_M_5999, &self.g_def_5996);
        }
        if self.g_def_5996.dyn__.get().some() {
            self.f_anon_962(&k_6024, &S_6026, &self.g_M_5999);
        }
        y_3_9010 = 0;;
        'l12: while (y_3_9010 < 64) {
            i_8_8979 = self.f_pI_615_0(0, y_3_9010);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_8979 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_8979 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_8979 - 3); let t82 = self.g_B_4029.r().geti(i_8_8979); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_8980 = self.f_pI_615_0(127, y_3_9010);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_8980 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_8980 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_8980 + 3); let t91 = self.g_B_4029.r().geti(i_9_8980); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9010 = y_3_9010 + 1;
        }
        j_4_8995 = 1;;
        'l13: while (j_4_8995 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_8995)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_8995)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_8995 = j_4_8995 + 1;
        }
        ss_6068 = self.f_n3_629(&(if self.g_def_5996.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6035);
        ez_6069 = 0.0;
        rk_6072 = 1.0;
        if (self.g_def_5996.pal_.get().some() && (w3_6035[0] < 0.999)) {
            i_10_8981 = 0;;
            'l14: while (i_10_8981 < 12) {
                ez_6069 = (ez_6069 + (S_6026.W_.r().get(i_10_8981) * ((self.g_EDGE_4114.r().at(i_10_8981)[0] * w3_6035[1]) + (self.g_EDGE_4114.r().at(i_10_8981)[1] * w3_6035[2]))));;
                i_10_8981 = i_10_8981 + 1;
            }
            rk_6072 = w3_6035[0];;
        }
        tr_6073 = { let t98 = self.g_def_5996.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6074 = (tr_6073[0] * ss_6068);
        s1_6075 = (tr_6073[1] * ss_6068);
        s2_6076 = (tr_6073[2] * ss_6068);
        sa_6077 = k_6024.sa_.get();
        Z_6078 = self.g_B_4029.get();
        y_4_9011 = 0;; o_2_8970 = 0;;
        'l15: while (y_4_9011 < 64) {
            x_5_9006 = 0;; i_11_8982 = self.f_pI_615_0(0, y_4_9011);;
            'l16: while (x_5_9006 < 128) {
                m_6079 = Z_6078.geti(i_11_8982);;
                d_6080 = l_g_D_6000.get(m_6079);;
                p_3_9000 = (((m_6079 * 32) + l_g_GM_6012.geti(((y_4_9011 * 128) + x_5_9006))) * 3);;
                r_6082 = l_g_LUT_6005.get(p_3_9000);;
                g_6083 = l_g_LUT_6005.get((p_3_9000 + 1));;
                b_6084 = l_g_LUT_6005.get((p_3_9000 + 2));;
                if !(l_g_EM_6008.geti(m_6079) != 0) {
                    u1_6085 = l_g_DN_6001.get(Z_6078.geti((i_11_8982 - 136)));;
                    l1_6086 = l_g_DN_6001.get(Z_6078.geti((i_11_8982 - 1)));;
                    if !(l_g_NS_6009.geti(m_6079) != 0) {
                        s_6081 = 0.0;;
                        if (u1_6085 > d_6080) {
                            s_6081 = 0.3;;
                        } else {
                            if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 + 136))) > d_6080) {
                                s_6081 = 0.26;;
                            } else {
                                if (l1_6086 > d_6080) {
                                    s_6081 = 0.26;;
                                } else {
                                    if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 + 1))) > d_6080) {
                                        s_6081 = 0.16;;
                                    } else {
                                        if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - (2 * 136)))) > d_6080) {
                                            s_6081 = 0.19;;
                                        } else {
                                            if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 + (2 * 136)))) > d_6080) {
                                                s_6081 = 0.16;;
                                            } else {
                                                if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - 2))) > d_6080) {
                                                    s_6081 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - (3 * 136)))) > d_6080) {
                                                        s_6081 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 + (3 * 136)))) > d_6080) {
                                                            s_6081 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - 3))) > d_6080) {
                                                                s_6081 = 0.06;;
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
                        if tr(s_6081) {
                            r_6082 = (r_6082 * (1.0 - (s_6081 * s0_6074)));;
                            g_6083 = (g_6083 * (1.0 - (s_6081 * s1_6075)));;
                            b_6084 = (b_6084 * (1.0 - (s_6081 * s2_6076)));;
                        }
                    }
                    if ((((ez_6069 > 0.02) && !(l_g_NS_6009.geti(m_6079) != 0)) && (d_6080 > 0.85)) && (l_g_RIM_6006.get((m_6079 * 3)) >= 0.0)) {
                        s_3_9020 = (d_6080 - 0.4);;
                        if ((u1_6085 < s_3_9020) || ((if ((x_5_9006 as f64) < gx_6065) { l_g_DN_6001.get(Z_6078.geti((i_11_8982 + 1))) } else { l1_6086 }) < s_3_9020)) {
                            eg_6070 = ((ez_6069 * (0.16 + (((1 * l_g_GM_6012.geti(((y_4_9011 * 128) + x_5_9006))) as f64) / ((32 - 1) as f64)))) * (if (u1_6085 < s_3_9020) { 1.0 } else { 0.8 }));;
                            if (eg_6070 > 0.9) {
                                eg_6070 = 0.9;;
                            }
                            r_6082 = (r_6082 + ((gc_6039.get(0) - r_6082) * eg_6070));;
                            g_6083 = (g_6083 + ((gc_6039.get(1) - g_6083) * eg_6070));;
                            b_6084 = (b_6084 + ((gc_6039.get(2) - b_6084) * eg_6070));;
                        }
                    }
                    s_4_9021 = (m_6079 * 3);;
                    if (l_g_RIM_6006.get(s_4_9021) >= 0.0) {
                        if (u1_6085 < d_6080) {
                            if (((sa_6077 > 0.05) && !(l_g_NS_6009.geti(m_6079) != 0)) && !(l_g_NC_6010.geti(m_6079) != 0)) {
                                r_6082 = (r_6082 + ((l_g_SNO_6007.get(s_4_9021) - r_6082) * sa_6077));;
                                g_6083 = (g_6083 + ((l_g_SNO_6007.get((s_4_9021 + 1)) - g_6083) * sa_6077));;
                                b_6084 = (b_6084 + ((l_g_SNO_6007.get((s_4_9021 + 2)) - b_6084) * sa_6077));;
                            } else {
                                r_6082 = (r_6082 + ((rk_6072 * l_g_RIM_6006.get(s_4_9021)) * (1.0 - (r_6082 / 255.0))));;
                                g_6083 = (g_6083 + ((rk_6072 * l_g_RIM_6006.get((s_4_9021 + 1))) * (1.0 - (g_6083 / 255.0))));;
                                b_6084 = (b_6084 + ((rk_6072 * l_g_RIM_6006.get((s_4_9021 + 2))) * (1.0 - (b_6084 / 255.0))));;
                            }
                        } else {
                            if (l1_6086 < d_6080) {
                                s0b_6071 = (0.5 * rk_6072);;
                                r_6082 = (r_6082 + ((l_g_RIM_6006.get(s_4_9021) * s0b_6071) * (1.0 - (r_6082 / 255.0))));;
                                g_6083 = (g_6083 + ((l_g_RIM_6006.get((s_4_9021 + 1)) * s0b_6071) * (1.0 - (g_6083 / 255.0))));;
                                b_6084 = (b_6084 + ((l_g_RIM_6006.get((s_4_9021 + 2)) * s0b_6071) * (1.0 - (b_6084 / 255.0))));;
                            } else {
                                if ((((sa_6077 > 0.4) && !(l_g_NS_6009.geti(m_6079) != 0)) && !(l_g_NC_6010.geti(m_6079) != 0)) && (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - (2 * 136)))) < d_6080)) {
                                    p_4_9001 = ((sa_6077 - 0.4) * 1.1);;
                                    r_6082 = (r_6082 + ((l_g_SNO_6007.get(s_4_9021) - r_6082) * p_4_9001));;
                                    g_6083 = (g_6083 + ((l_g_SNO_6007.get((s_4_9021 + 1)) - g_6083) * p_4_9001));;
                                    b_6084 = (b_6084 + ((l_g_SNO_6007.get((s_4_9021 + 2)) - b_6084) * p_4_9001));;
                                } else {
                                    if (((((sa_6077 > 0.7) && !(l_g_NS_6009.geti(m_6079) != 0)) && !(l_g_NC_6010.geti(m_6079) != 0)) && (d_6080 > 3.0)) && (l_g_DN_6001.get(Z_6078.geti((i_11_8982 - (3 * 136)))) < d_6080)) {
                                        p_5_9002 = 0.5;;
                                        r_6082 = (r_6082 + ((l_g_SNO_6007.get(s_4_9021) - r_6082) * p_5_9002));;
                                        g_6083 = (g_6083 + ((l_g_SNO_6007.get((s_4_9021 + 1)) - g_6083) * p_5_9002));;
                                        b_6084 = (b_6084 + ((l_g_SNO_6007.get((s_4_9021 + 2)) - b_6084) * p_5_9002));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8970, r_6082);;
                l_g_fb_5.set((o_2_8970 + 1), g_6083);;
                l_g_fb_5.set((o_2_8970 + 2), b_6084);;
                x_5_9006 = x_5_9006 + 1; i_11_8982 = i_11_8982 + 1; o_2_8970 = (o_2_8970 + 3);;
            }
            y_4_9011 = y_4_9011 + 1;
        }
        if (!self.g_def_5996.noBank_.get() && (S_6026.bo_.get() > 0.05)) {
            self.f_warm_652((S_6026.bp_.get()[0] + 3.0), (S_6026.bp_.get()[1] + 17.0), 26, (0.24 * S_6026.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_5996.post_.get().some() {
            self.f_anon_963(&k_6024, &S_6026, &self.g_M_5999);
        }
        if !self.g_def_5996.ownWx_.get() {
            self.f_splashes_647(&k_6024, &S_6026, &self.g_M_5999, &self.g_def_5996);
            self.f_rainStrips_645(&k_6024, &S_6026, wn_6034, 5.61);
            self.f_flakes_646(&k_6024, &S_6026, 5.61);
        }
    }

    fn f___frame_1065(&self, op_6768: f64, t_6769: f64, dt_6770: f64, tod_6771: Sym, wx_6772: Sym, wind_6773: f64, page_6774: Sym, haze_6775: f64, lights_6776: bool, k_6777: f64, tt_6778: f64, p_6779: f64) {
        let mut o_6780: R<S0> = <R<S0>>::u();
        let mut a_6781: R<S1> = <R<S1>>::u();
        let mut q_6782: R<S2> = <R<S2>>::u();
        let mut q_2_9314: R<S2> = <R<S2>>::u();
        let mut q_4_9316: R<S2> = <R<S2>>::u();
        let mut a_2_9317: R<S1> = <R<S1>>::u();
        let mut a_3_9318: R<S1> = <R<S1>>::u();
        let mut a_4_9319: R<S1> = <R<S1>>::u();
        if (op_6768 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6780 = R::new(S0 { tod_: Cell::new(tod_6771), wx_: Cell::new(wx_6772), wind_: Cell::new(wind_6773), haze_: Cell::new(haze_6775), lights_: Cell::new(lights_6776), future_: Cell::new(wx_6772), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6774) });
        self.g___c_308.t_.set(t_6769);;
        self.g___c_308.dt_.set(dt_6770);;
        if (op_6768 == 1.0) {
            q_6782 = self.f_evCtx_154(&o_6780, &self.g___c_308);;
            a_6781 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6777)), t0_: Cell::new(t_6769), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6778), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6781.clone());;
            if (a_6781.d_.r().start_.get()).some() {
                self.call0((a_6781.d_.r().start_.get()), &a_6781.clone(), &q_6782.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6781.skip_.get());;
            self.g___dur_311.set(a_6781.dur_.get());;
            if a_6781.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6768 == 2.0) {
            a_2_9317 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9317.clone().some() {
                a_2_9317.tt_.set(tt_6778);;
                a_2_9317.p_.set(p_6779);;
                if (a_2_9317.d_.r().draw_.get()).some() {
                    q_2_9314 = self.f_evCtx_154(&o_6780, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9317.d_.r().draw_.get()), &a_2_9317.clone(), &q_2_9314.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6768 == 3.0) {
            a_3_9318 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9318.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9318.d_.r().end_.get()).some() {
                    q_4_9316 = self.f_evCtx_154(&o_6780, &self.g___c_308);;
                    self.call2((a_3_9318.d_.r().end_.get()), &a_3_9318.clone(), &q_4_9316.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9319 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9319.clone().some() {
            a_4_9319.tt_.set(tt_6778);;
            a_4_9319.p_.set(p_6779);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_947(&self.g___c_308, &o_6780);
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
        let mut x_2_7208: i64 = 0;
        let mut y_2_7209: i64 = 0;
        x_2_7208 = x_1316;;
        y_2_7209 = y_1317;;
        if ((((x_2_7208 < 0) || (y_2_7209 < 0)) || (x_2_7208 >= 128)) || (y_2_7209 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7209 * 128) + x_2_7208)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7208, y_2_7209, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8162: i64 = 0;
        let mut y_2_8163: i64 = 0;
        x_2_8162 = i64f(m::floor(x_4208));;
        y_2_8163 = i64f(m::floor(y_4209));;
        if (((((x_2_8162 >= 0) && (y_2_8163 >= 0)) && (x_2_8162 < 128)) && (y_2_8163 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8162, y_2_8163))) < d_4210)) {
            self.f_ep_141(x_2_8162, y_2_8163, &col_4211, a_4212);
        }
    }

    fn f_anon_965(&self, e_6100: &R<S1>) {
        let mut p_6101: f64 = f64::NAN;
        let mut a_6102: f64 = f64::NAN;
        let mut i_6103: i64 = 0;
        p_6101 = e_6100.p_.get();
        a_6102 = self.f_env_151(p_6101, 0.2, 0.6);
        i_6103 = 0;;
        'l1: while (i_6103 < 12) {
            self.f_pd_626(((52.0 - (p_6101 * 34.0)) + (i_6103 as f64)), ((10.0 + (p_6101 * 9.0)) - ((i_6103 as f64) * 0.35)), 0.3, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6102 * (1.0 - ((i_6103 as f64) / 12.0))));
            i_6103 = i_6103 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            965 => { self.f_anon_965(a0_); },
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

    fn f_anon_934(&self, x_5983: f64) -> f64 {
        return ((((40.6 - (5.0 * self.f_gs_624(x_5983, 8, 15))) - (3.0 * self.f_gs_624(x_5983, 44, 11))) - (3.0 * self.f_gs_624(x_5983, 122, 22))) + (0.5 * m::sin((x_5983 * 0.21))));
    }

    fn f_anon_935(&self, x_5984: f64) -> f64 {
        return (((45.0 - (4.0 * self.f_gs_624(x_5984, 34, 11))) - (2.4 * self.f_gs_624(x_5984, 2, 9))) - ((if (self.f_hsh_84_0(((i64f(m::floor((x_5984 / 3.0))) as f64) * 1.7)) > 0.55) { 1 } else { 0 }) as f64));
    }

    fn f_anon_937(&self, x_5986: f64) -> f64 {
        return (if (x_5986 < 64.0) { ((47.6 - (1.6 * self.f_gs_624(x_5986, 20, 12))) + (0.6 * m::sin((x_5986 * 0.17)))) } else { 60.0 });
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            934 => self.f_anon_934(a0_),
            935 => self.f_anon_935(a0_),
            937 => self.f_anon_937(a0_),
            _ => undef_fn(f_),
        }
    }
}
