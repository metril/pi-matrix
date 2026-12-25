// Converted from the JS world "deerwoods" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("deerwoods.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("shootingstar", 500.0, 3.5).night().ok(|q| (q.night && q.clear)),
    EvDef::new("jay", 600.0, 9.0).ok(|q| !q.night && (((!q.night && !q.rain) && !q.snow) && (q.wind < 22.0))),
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
    T_: Cell<f64>,
    wi_: Cell<f64>,
    nh_: Cell<f64>,
    nt_: Cell<f64>,
    H_: Cell<f64>,
    sh_: Cell<f64>,
    cap_: Cell<f64>,
    hurry_: Cell<f64>,
    ltng_: Cell<f64>,
    flo_: Cell<f64>,
    cov_: Cell<f64>,
    wet_: Cell<f64>,
    fog_: Cell<f64>,
    W_: JC<Arr<f64>>,
    ice_: Cell<f64>,
    wd_: Cell<f64>,
    rnf_: Cell<f64>,
    snf_: Cell<f64>,
    hlf_: Cell<f64>,
    lfn_: Cell<f64>,
    gu_: Cell<f64>,
    wp_: Cell<f64>,
    op_: Cell<f64>,
    dp_: Cell<f64>,
    lean_: Cell<f64>,
    lt_: Cell<f64>,
    fi_: Cell<f64>,
    fl_: Cell<f64>,
    sfr_: JC<R<S22>>,
    lit_: Cell<f64>,
    A_: JC<NMap<R<S23>>>,
    rd_: Cell<f64>,
    C_: JC<NMap<R<S23>>>,
    ow_: JC<R<S24>>,
    eg_: Cell<f64>,
    tr_: JC<Arr<Arr<f64>>>,
    dfa_: Cell<f64>,
    lf_: JC<Arr<R<S25>>>,
    rn_: JC<Arr<R<S26>>>,
    sf_: JC<Arr<R<S27>>>,
    hl_: JC<Arr<R<S28>>>,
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
    M_: JC<R<S29>>,
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { T_: Ld::ld(r), wi_: Ld::ld(r), nh_: Ld::ld(r), nt_: Ld::ld(r), H_: Ld::ld(r), sh_: Ld::ld(r), cap_: Ld::ld(r), hurry_: Ld::ld(r), ltng_: Ld::ld(r), flo_: Ld::ld(r), cov_: Ld::ld(r), wet_: Ld::ld(r), fog_: Ld::ld(r), W_: Ld::ld(r), ice_: Ld::ld(r), wd_: Ld::ld(r), rnf_: Ld::ld(r), snf_: Ld::ld(r), hlf_: Ld::ld(r), lfn_: Ld::ld(r), gu_: Ld::ld(r), wp_: Ld::ld(r), op_: Ld::ld(r), dp_: Ld::ld(r), lean_: Ld::ld(r), lt_: Ld::ld(r), fi_: Ld::ld(r), fl_: Ld::ld(r), sfr_: Ld::ld(r), lit_: Ld::ld(r), A_: Ld::ld(r), rd_: Ld::ld(r), C_: Ld::ld(r), ow_: Ld::ld(r), eg_: Ld::ld(r), tr_: Ld::ld(r), dfa_: Ld::ld(r), lf_: Ld::ld(r), rn_: Ld::ld(r), sf_: Ld::ld(r), hl_: Ld::ld(r), k0_: Ld::ld(r), bg_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    st_: JC<R<S5>>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S58>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { st_: Ld::ld(r), t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r) } } }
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
    t_: Cell<f64>,
    sa_: Cell<f64>,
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
    la_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w3_: Ld::ld(r), dt_: Ld::ld(r), t_: Ld::ld(r), sa_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), la_: Ld::ld(r) } } }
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
    nc_: Cell<f64>,
    nr_: Cell<f64>,
    ns_: Cell<f64>,
    lm_: JC<Arr<Arr<f64>>>,
    off_: JC<Arr<Arr<f64>>>,
    bank_: Cell<f64>,
    blt_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { g_: Ld::ld(r), nc_: Ld::ld(r), nr_: Ld::ld(r), ns_: Ld::ld(r), lm_: Ld::ld(r), off_: Ld::ld(r), bank_: Ld::ld(r), blt_: Ld::ld(r), e_: Ld::ld(r) } } }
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
    ev_: JC<Arr<R<S59>>>,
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
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { id_: Ld::ld(r), noBank_: Ld::ld(r), ownWx_: Ld::ld(r), name_: Ld::ld(r), how_: Ld::ld(r), mats_: Ld::ld(r), pal_: Ld::ld(r), gl_: Ld::ld(r), sh_: Ld::ld(r), rc_: Ld::ld(r), build_: Ld::ld(r), init_: Ld::ld(r), dyn__: Ld::ld(r), post_: Ld::ld(r), ev_: Ld::ld(r), bolts_: Ld::ld(r), glow_: Ld::ld(r), wo_: Ld::ld(r), wc_: Ld::ld(r), wm_: Ld::ld(r), wk_: Ld::ld(r), wn_: Ld::ld(r), wf_: Ld::ld(r), bk_: Ld::ld(r), hg_: Ld::ld(r), spl_: Ld::ld(r) } } }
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
    m_: JC<R<S56>>,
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
    x_: Cell<f64>,
    pl_: JC<R<S32>>,
    md_: Cell<f64>,
    D_: Cell<f64>,
    fs_: Cell<f64>,
    go_: Cell<f64>,
    t_: Cell<f64>,
    ds_: Cell<f64>,
    mv_: Cell<f64>,
    wt_: Cell<f64>,
    jp_: Cell<f64>,
    j0_: Cell<f64>,
    j1_: Cell<f64>,
    air_: Cell<f64>,
    w_: Cell<f64>,
    id_: Cell<Sym>,
    yo_: Cell<f64>,
    ph_: Cell<f64>,
    gw_: Cell<f64>,
    vv_: Cell<f64>,
    jh_: Cell<f64>,
    lift_: Cell<f64>,
    sink_: Cell<f64>,
    sl_: Cell<f64>,
    gyv_: Cell<f64>,
    run_: Cell<bool>,
    wq_: Cell<f64>,
    hd_: Cell<f64>,
    hf_: Cell<f64>,
    slp_: Cell<f64>,
    slt_: Cell<f64>,
    pz_: Cell<f64>,
    bl_: Cell<f64>,
    far_: Cell<f64>,
    zf_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    hb_: Cell<f64>,
    P_: JC<Ta<f64>>,
    rz_: Cell<f64>,
    tk_: Cell<f64>,
    tn__: Cell<bool>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), pl_: Ld::ld(r), md_: Ld::ld(r), D_: Ld::ld(r), fs_: Ld::ld(r), go_: Ld::ld(r), t_: Ld::ld(r), ds_: Ld::ld(r), mv_: Ld::ld(r), wt_: Ld::ld(r), jp_: Ld::ld(r), j0_: Ld::ld(r), j1_: Ld::ld(r), air_: Ld::ld(r), w_: Ld::ld(r), id_: Ld::ld(r), yo_: Ld::ld(r), ph_: Ld::ld(r), gw_: Ld::ld(r), vv_: Ld::ld(r), jh_: Ld::ld(r), lift_: Ld::ld(r), sink_: Ld::ld(r), sl_: Ld::ld(r), gyv_: Ld::ld(r), run_: Ld::ld(r), wq_: Ld::ld(r), hd_: Ld::ld(r), hf_: Ld::ld(r), slp_: Ld::ld(r), slt_: Ld::ld(r), pz_: Ld::ld(r), bl_: Ld::ld(r), far_: Ld::ld(r), zf_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), hb_: Ld::ld(r), P_: Ld::ld(r), rz_: Ld::ld(r), tk_: Ld::ld(r), tn__: Ld::ld(r) } } }
pub struct S24 {
    t_: Cell<f64>,
    f_: Cell<f64>,
    x_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { t_: Ld::ld(r), f_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    ph_: Cell<f64>,
    on_: Cell<bool>,
    c_: Cell<f64>,
    v_: Cell<f64>,
    r_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), ph_: Ld::ld(r), on_: Ld::ld(r), c_: Ld::ld(r), v_: Ld::ld(r), r_: Ld::ld(r) } } }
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
    g_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S29 {
    /// Ta ey no Tc Td Tl sk1 sun ov2 ov1 wt Wc Wd Wl Wy Fc Fl Fd Gc Gd Gl Hc Hd Hl gf gm gn gl ghk ghl sky sk2 b0 b1 b2 ac ac2 b3 hz hz2 fr fr2 fc1 fc2 th4 th3 th1 th2 th5 bow wl rs fr3 Dc Dd Dl Bc Bd Bl Yc Yd Yl Oc Od Ol um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 73],
    x: Extra<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 73] = [Sym(148), Sym(161), Sym(162), Sym(145), Sym(146), Sym(147), Sym(441), Sym(443), Sym(446), Sym(447), Sym(464), Sym(172), Sym(173), Sym(174), Sym(175), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(460), Sym(461), Sym(462), Sym(463), Sym(469), Sym(470), Sym(440), Sym(442), Sym(453), Sym(454), Sym(455), Sym(456), Sym(457), Sym(458), Sym(466), Sym(467), Sym(471), Sym(472), Sym(445), Sym(444), Sym(448), Sym(449), Sym(450), Sym(451), Sym(452), Sym(459), Sym(465), Sym(468), Sym(473), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(474), Sym(475), Sym(476), Sym(477), Sym(478), Sym(479), Sym(480), Sym(481)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 148 => Some(0), 161 => Some(1), 162 => Some(2), 145 => Some(3), 146 => Some(4), 147 => Some(5), 441 => Some(6), 443 => Some(7), 446 => Some(8), 447 => Some(9), 464 => Some(10), 172 => Some(11), 173 => Some(12), 174 => Some(13), 175 => Some(14), 163 => Some(15), 164 => Some(16), 165 => Some(17), 166 => Some(18), 167 => Some(19), 168 => Some(20), 169 => Some(21), 170 => Some(22), 171 => Some(23), 460 => Some(24), 461 => Some(25), 462 => Some(26), 463 => Some(27), 469 => Some(28), 470 => Some(29), 440 => Some(30), 442 => Some(31), 453 => Some(32), 454 => Some(33), 455 => Some(34), 456 => Some(35), 457 => Some(36), 458 => Some(37), 466 => Some(38), 467 => Some(39), 471 => Some(40), 472 => Some(41), 445 => Some(42), 444 => Some(43), 448 => Some(44), 449 => Some(45), 450 => Some(46), 451 => Some(47), 452 => Some(48), 459 => Some(49), 465 => Some(50), 468 => Some(51), 473 => Some(52), 149 => Some(53), 150 => Some(54), 151 => Some(55), 152 => Some(56), 153 => Some(57), 154 => Some(58), 155 => Some(59), 156 => Some(60), 157 => Some(61), 158 => Some(62), 159 => Some(63), 160 => Some(64), 474 => Some(65), 475 => Some(66), 476 => Some(67), 477 => Some(68), 478 => Some(69), 479 => Some(70), 480 => Some(71), 481 => Some(72), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> f64 { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    b2_: JC<Ta<i16>>,
    ac_: JC<Ta<i16>>,
    b3_: JC<Ta<i16>>,
    hz_: JC<Ta<i16>>,
    fr_: JC<Ta<i16>>,
    lo_: JC<Ta<i16>>,
    fc_: JC<Arr<Ta<i16>>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { b2_: Ld::ld(r), ac_: Ld::ld(r), b3_: Ld::ld(r), hz_: Ld::ld(r), fr_: Ld::ld(r), lo_: Ld::ld(r), fc_: Ld::ld(r) } } }
pub struct S31 {
    /// T D B Y O fx hr bg
    d: [JC<R<S32>>; 8],
    x: Extra<R<S32>>,
    w_: Cell<Sym>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r) } } }
static K_S31: [Sym; 8] = [Sym(86), Sym(70), Sym(68), Sym(91), Sym(81), Sym(143), Sym(217), Sym(216)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 86 => Some(0), 70 => Some(1), 68 => Some(2), 91 => Some(3), 81 => Some(4), 143 => Some(5), 217 => Some(6), 216 => Some(7), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> R<S32> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S32>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _5_: Cell<[f64; 2]>,
    _4_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _5_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S33 {
    /// T D O B Y
    d: [JC<R<S34>>; 5],
    x: Extra<R<S34>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 5] = [Sym(86), Sym(70), Sym(81), Sym(68), Sym(91)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 86 => Some(0), 70 => Some(1), 81 => Some(2), 68 => Some(3), 91 => Some(4), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> R<S34> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S34>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    wt_: Cell<f64>,
    z_: Cell<f64>,
    h_: Cell<Sym>,
    leg_: Cell<f64>,
    nl_: Cell<f64>,
    nb_: Cell<f64>,
    nt_: Cell<f64>,
    ear_: Cell<f64>,
    sp_: Cell<f64>,
    spots_: Cell<f64>,
    body_: JC<Arr<[f64; 2]>>,
    torn_: Cell<f64>,
    ant_: Cell<f64>,
    mane_: Cell<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { wt_: Ld::ld(r), z_: Ld::ld(r), h_: Ld::ld(r), leg_: Ld::ld(r), nl_: Ld::ld(r), nb_: Ld::ld(r), nt_: Ld::ld(r), ear_: Ld::ld(r), sp_: Ld::ld(r), spots_: Ld::ld(r), body_: Ld::ld(r), torn_: Ld::ld(r), ant_: Ld::ld(r), mane_: Ld::ld(r) } } }
pub struct S35 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S36>>; 12],
    x: Extra<R<S36>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 12] = [Sym(136), Sym(249), Sym(133), Sym(135), Sym(134), Sym(250), Sym(251), Sym(252), Sym(137), Sym(138), Sym(139), Sym(253)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 249 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 250 => Some(5), 251 => Some(6), 252 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 253 => Some(11), _ => None } }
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
    /// sky sk1 sk2 sun fc2 fc1 ov2 ov1 th4 th3 th1 th2 th5 b0 b1 b2 ac ac2 b3 bow gf gm gn gl wt wl hz hz2 rs ghk ghl fr fr2 fr3 Tc Td Tl Ta Dc Dd Dl Bc Bd Bl Yc Yd Yl Oc Od Ol ey no Fc Fl Fd Gc Gd Gl Hc Hd Hl Wc Wd Wl Wy um1 um2 um3 pp
    d: [JC<R<S14>>; 69],
    x: Extra<R<S14>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 69] = [Sym(440), Sym(441), Sym(442), Sym(443), Sym(444), Sym(445), Sym(446), Sym(447), Sym(448), Sym(449), Sym(450), Sym(451), Sym(452), Sym(453), Sym(454), Sym(455), Sym(456), Sym(457), Sym(458), Sym(459), Sym(460), Sym(461), Sym(462), Sym(463), Sym(464), Sym(465), Sym(466), Sym(467), Sym(468), Sym(469), Sym(470), Sym(471), Sym(472), Sym(473), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(474), Sym(475), Sym(476), Sym(477)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 440 => Some(0), 441 => Some(1), 442 => Some(2), 443 => Some(3), 444 => Some(4), 445 => Some(5), 446 => Some(6), 447 => Some(7), 448 => Some(8), 449 => Some(9), 450 => Some(10), 451 => Some(11), 452 => Some(12), 453 => Some(13), 454 => Some(14), 455 => Some(15), 456 => Some(16), 457 => Some(17), 458 => Some(18), 459 => Some(19), 460 => Some(20), 461 => Some(21), 462 => Some(22), 463 => Some(23), 464 => Some(24), 465 => Some(25), 466 => Some(26), 467 => Some(27), 468 => Some(28), 469 => Some(29), 470 => Some(30), 471 => Some(31), 472 => Some(32), 473 => Some(33), 145 => Some(34), 146 => Some(35), 147 => Some(36), 148 => Some(37), 149 => Some(38), 150 => Some(39), 151 => Some(40), 152 => Some(41), 153 => Some(42), 154 => Some(43), 155 => Some(44), 156 => Some(45), 157 => Some(46), 158 => Some(47), 159 => Some(48), 160 => Some(49), 161 => Some(50), 162 => Some(51), 163 => Some(52), 164 => Some(53), 165 => Some(54), 166 => Some(55), 167 => Some(56), 168 => Some(57), 169 => Some(58), 170 => Some(59), 171 => Some(60), 172 => Some(61), 173 => Some(62), 174 => Some(63), 175 => Some(64), 474 => Some(65), 475 => Some(66), 476 => Some(67), 477 => Some(68), _ => None } }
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
static K_S38: [Sym; 12] = [Sym(136), Sym(249), Sym(133), Sym(135), Sym(134), Sym(250), Sym(251), Sym(252), Sym(137), Sym(138), Sym(139), Sym(253)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 249 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 250 => Some(5), 251 => Some(6), 252 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 253 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> R<S39> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S39>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// sky sk1 sk2 sun ov1 ov2 fc1 fc2 th1 th2 th3 th4 th5 b0 b1 b2 b3 bow ac ac2 gf gm gn gl wt wl hz hz2 rs ghk ghl fr fr2 fr3 Tc Td Tl Ta Dc Dd Dl Bc Bd Bl Yc Yd Yl Oc Od Ol ey no Fc Fl Fd Gc Gd Gl Hc Hd Hl Wc Wd Wl Wy
    d: [JC<Arr<Arr<f64>>>; 65],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 65] = [Sym(440), Sym(441), Sym(442), Sym(443), Sym(447), Sym(446), Sym(445), Sym(444), Sym(450), Sym(451), Sym(449), Sym(448), Sym(452), Sym(453), Sym(454), Sym(455), Sym(458), Sym(459), Sym(456), Sym(457), Sym(460), Sym(461), Sym(462), Sym(463), Sym(464), Sym(465), Sym(466), Sym(467), Sym(468), Sym(469), Sym(470), Sym(471), Sym(472), Sym(473), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 440 => Some(0), 441 => Some(1), 442 => Some(2), 443 => Some(3), 447 => Some(4), 446 => Some(5), 445 => Some(6), 444 => Some(7), 450 => Some(8), 451 => Some(9), 449 => Some(10), 448 => Some(11), 452 => Some(12), 453 => Some(13), 454 => Some(14), 455 => Some(15), 458 => Some(16), 459 => Some(17), 456 => Some(18), 457 => Some(19), 460 => Some(20), 461 => Some(21), 462 => Some(22), 463 => Some(23), 464 => Some(24), 465 => Some(25), 466 => Some(26), 467 => Some(27), 468 => Some(28), 469 => Some(29), 470 => Some(30), 471 => Some(31), 472 => Some(32), 473 => Some(33), 145 => Some(34), 146 => Some(35), 147 => Some(36), 148 => Some(37), 149 => Some(38), 150 => Some(39), 151 => Some(40), 152 => Some(41), 153 => Some(42), 154 => Some(43), 155 => Some(44), 156 => Some(45), 157 => Some(46), 158 => Some(47), 159 => Some(48), 160 => Some(49), 161 => Some(50), 162 => Some(51), 163 => Some(52), 164 => Some(53), 165 => Some(54), 166 => Some(55), 167 => Some(56), 168 => Some(57), 169 => Some(58), 170 => Some(59), 171 => Some(60), 172 => Some(61), 173 => Some(62), 174 => Some(63), 175 => Some(64), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    ord: Ord_,
    Tc_: Cell<f64>,
    Td_: Cell<f64>,
    Tl_: Cell<f64>,
    Ta_: Cell<f64>,
    Dc_: Cell<f64>,
    Dd_: Cell<f64>,
    Dl_: Cell<f64>,
    Bc_: Cell<f64>,
    Bd_: Cell<f64>,
    Bl_: Cell<f64>,
    Yc_: Cell<f64>,
    Yd_: Cell<f64>,
    Yl_: Cell<f64>,
    Oc_: Cell<f64>,
    Od_: Cell<f64>,
    Ol_: Cell<f64>,
    ey_: Cell<f64>,
    no_: Cell<f64>,
    Fc_: Cell<f64>,
    Fl_: Cell<f64>,
    Fd_: Cell<f64>,
    Gc_: Cell<f64>,
    Gd_: Cell<f64>,
    Gl_: Cell<f64>,
    Hc_: Cell<f64>,
    Hd_: Cell<f64>,
    Hl_: Cell<f64>,
    Wc_: Cell<f64>,
    Wd_: Cell<f64>,
    Wl_: Cell<f64>,
    Wy_: Cell<f64>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { ord: Ld::ld(r), Tc_: Ld::ld(r), Td_: Ld::ld(r), Tl_: Ld::ld(r), Ta_: Ld::ld(r), Dc_: Ld::ld(r), Dd_: Ld::ld(r), Dl_: Ld::ld(r), Bc_: Ld::ld(r), Bd_: Ld::ld(r), Bl_: Ld::ld(r), Yc_: Ld::ld(r), Yd_: Ld::ld(r), Yl_: Ld::ld(r), Oc_: Ld::ld(r), Od_: Ld::ld(r), Ol_: Ld::ld(r), ey_: Ld::ld(r), no_: Ld::ld(r), Fc_: Ld::ld(r), Fl_: Ld::ld(r), Fd_: Ld::ld(r), Gc_: Ld::ld(r), Gd_: Ld::ld(r), Gl_: Ld::ld(r), Hc_: Ld::ld(r), Hd_: Ld::ld(r), Hl_: Ld::ld(r), Wc_: Ld::ld(r), Wd_: Ld::ld(r), Wl_: Ld::ld(r), Wy_: Ld::ld(r) } } }
pub struct S41 {
    /// F
    d: [JC<R<S42>>; 1],
    x: Extra<R<S42>>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S41: [Sym; 1] = [Sym(72)];
#[inline] fn K_S41_(k: Sym) -> Option<usize> { match k.0 { 72 => Some(0), _ => None } }
impl S41 {
    fn dg(&self, k: Sym) -> R<S42> { match K_S41_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S42>) { match K_S41_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S42 {
    /// c d l a k K n
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 7] = [Sym(101), Sym(102), Sym(110), Sym(99), Sym(109), Sym(77), Sym(112)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 101 => Some(0), 102 => Some(1), 110 => Some(2), 99 => Some(3), 109 => Some(4), 77 => Some(5), 112 => Some(6), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> f64 { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    /// b d w y k n
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S43: [Sym; 6] = [Sym(100), Sym(102), Sym(121), Sym(123), Sym(109), Sym(112)];
#[inline] fn K_S43_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 102 => Some(1), 121 => Some(2), 123 => Some(3), 109 => Some(4), 112 => Some(5), _ => None } }
impl S43 {
    fn dg(&self, k: Sym) -> f64 { match K_S43_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S43_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S44 {
    op_: JC<Arr<Sym>>,
    cl_: JC<Arr<Sym>>,
    sd_: JC<Arr<Sym>>,
    f_: JC<Arr<Arr<Sym>>>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { op_: Ld::ld(r), cl_: Ld::ld(r), sd_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S45 {
    u_: JC<R<S46>>,
    l_: JC<R<S46>>,
    d_: JC<R<S46>>,
    v_: JC<R<S46>>,
    f_: JC<R<S46>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { u_: Ld::ld(r), l_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S46 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S47 {
    /// a f
    d: [JC<R<S45>>; 2],
    x: Extra<R<S45>>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 2] = [Sym(99), Sym(104)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 104 => Some(1), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> R<S45> { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S45>) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    /// h d w k n g o
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S48: [Sym; 7] = [Sym(106), Sym(102), Sym(121), Sym(109), Sym(112), Sym(105), Sym(113)];
#[inline] fn K_S48_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 102 => Some(1), 121 => Some(2), 109 => Some(3), 112 => Some(4), 105 => Some(5), 113 => Some(6), _ => None } }
impl S48 {
    fn dg(&self, k: Sym) -> f64 { match K_S48_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S48_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S49 {
    /// fx bg hr
    d: [Cell<[f64; 3]>; 3],
    x: Extra<[f64; 3]>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S49: [Sym; 3] = [Sym(143), Sym(216), Sym(217)];
#[inline] fn K_S49_(k: Sym) -> Option<usize> { match k.0 { 143 => Some(0), 216 => Some(1), 217 => Some(2), _ => None } }
impl S49 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S49_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S49_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S50 {
    t0_: JC<Arr<Sym>>,
    t1_: JC<Arr<Sym>>,
    st_: JC<Arr<Sym>>,
    cu_: JC<Arr<Sym>>,
    cr_: JC<Arr<Sym>>,
    up_: JC<Arr<Sym>>,
    dn_: JC<Arr<Sym>>,
    in__: JC<Arr<Sym>>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { t0_: Ld::ld(r), t1_: Ld::ld(r), st_: Ld::ld(r), cu_: Ld::ld(r), cr_: Ld::ld(r), up_: Ld::ld(r), dn_: Ld::ld(r), in__: Ld::ld(r) } } }
pub struct S51 {
    t0_: JC<Arr<Sym>>,
    t1_: JC<Arr<Sym>>,
    dg_: JC<Arr<Sym>>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { t0_: Ld::ld(r), t1_: Ld::ld(r), dg_: Ld::ld(r) } } }
pub struct S52 {
    st_: JC<Arr<Sym>>,
    cr_: JC<Arr<Sym>>,
    h1_: JC<Arr<Sym>>,
    up_: JC<Arr<Sym>>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { st_: Ld::ld(r), cr_: Ld::ld(r), h1_: Ld::ld(r), up_: Ld::ld(r) } } }
pub struct S53 {
    /// s g f n m w
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
    c_: JC<Arr<Arr<f64>>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), c_: Ld::ld(r), o_: Ld::ld(r) } } }
static K_S53: [Sym; 6] = [Sym(117), Sym(105), Sym(104), Sym(112), Sym(111), Sym(121)];
#[inline] fn K_S53_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 104 => Some(2), 112 => Some(3), 111 => Some(4), 121 => Some(5), _ => None } }
impl S53 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S53_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S53_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S54 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S53>>>; 12],
    x: Extra<Arr<R<S53>>>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S54: [Sym; 12] = [Sym(136), Sym(251), Sym(250), Sym(249), Sym(252), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(253), Sym(134)];
#[inline] fn K_S54_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 251 => Some(1), 250 => Some(2), 249 => Some(3), 252 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 253 => Some(10), 134 => Some(11), _ => None } }
impl S54 {
    fn dg(&self, k: Sym) -> Arr<R<S53>> { match K_S54_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S53>>) { match K_S54_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S55 {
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
impl Ld for S55 { fn ld(r: &mut Rd) -> Self { let _ = &r; S55 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S56 {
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
    en_: JC<Arr<R<S57>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S56 { fn ld(r: &mut Rd) -> Self { let _ = &r; S56 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S57 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S57 { fn ld(r: &mut Rd) -> Self { let _ = &r; S57 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S58 {
}
impl Ld for S58 { fn ld(r: &mut Rd) -> Self { let _ = &r; S58 {  } } }
pub struct S59 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
    noNight_: Cell<bool>,
}
impl Ld for S59 { fn ld(r: &mut Rd) -> Self { let _ = &r; S59 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r), noNight_: Ld::ld(r) } } }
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
    g_EDGE_4114: Arr<[f64; 2]>,
    g_IDS_5728: Arr<Sym>,
    g_SMALL_5729: Arr<Sym>,
    g_SUN_5730: Arr<[f64; 2]>,
    g_SC_5731: R<S54>,
    g_PL_5733: Arr<R<S31>>,
    g_WETW_5734: Arr<f64>,
    g_FLOODW_5735: Arr<f64>,
    g_COVW_5736: Arr<f64>,
    g_CAPW_5737: Arr<f64>,
    g_LEAFN_5738: Arr<f64>,
    g_ANIM_5744: R<S40>,
    g_WC_5746: Ta<f32>,
    g_WH_5747: Ta<f32>,
    g_WFL_5748: Ta<f32>,
    g_WFR_5749: Ta<f32>,
    g_GYT_5750: Ta<f32>,
    g_NOI_5751: Ta<f32>,
    g_ANGD_5752: Ta<u8>,
    g_ANGK_5753: Ta<u8>,
    g_DSTD_5754: Ta<f32>,
    g_DSTK_5755: Ta<f32>,
    g_LEN__5756: Ta<f32>,
    g_OVN_5757: Ta<f32>,
    g_ready_5758: Cell<bool>,
    g_SH_5766: JC<R<S30>>,
    g_HEAD_5768: R<S47>,
    g_ANT_5769: Arr<Arr<[f64; 2]>>,
    g_TIN_5770: Arr<[f64; 4]>,
    g_SPEC_5771: R<S33>,
    g_REST_5773: Arr<f64>,
    g_PTS_5774: Arr<Arr<f64>>,
    g_DMAT_5776: JC<R<S41>>,
    g_TX_5777: Cell<f64>,
    g_TY_5778: Cell<f64>,
    g_TF_5779: Cell<f64>,
    g_TP_5780: Cell<f64>,
    g_GAIT_5786: [f64; 4],
    g_GALL_5787: [f64; 4],
    g_FT_5789: Arr<f64>,
    g_HUX_5790: [f64; 4],
    g_FTX_5791: [f64; 4],
    g_JF_5792: Arr<[f64; 2]>,
    g_JT_5793: Arr<[f64; 2]>,
    g_TG_5796: Ta<f64>,
    g_OFF_L_5802: R<S32>,
    g_OFF_R_5803: R<S32>,
    g_FX_5804: R<S50>,
    g_BG_5805: R<S51>,
    g_HR_5806: R<S52>,
    g_SW__5807: R<S49>,
    g_BL__5809: R<S23>,
    g_OWL_5811: R<S44>,
    g_FAIR_5815: Arr<Arr<Arr<f64>>>,
    g_OVT_5819: JC<Arr<Arr<Ta<f32>>>>,
    g_OVY_5820: Arr<Ta<f32>>,
    g_AID_5825: JC<Arr<f64>>,
    g_BT_5834: Ta<f32>,
    g_ALF_5835: Ta<f32>,
    g_SHT_5836: Ta<f32>,
    g_TRK_5839: Arr<[f64; 2]>,
    g_PUD_5848: Arr<[f64; 3]>,
    g_DRP_5851: Arr<[f64; 2]>,
    g_ICE_5855: Arr<[f64; 3]>,
    g_LCOL_5857: Arr<Arr<Arr<f64>>>,
    g_FTM_5860: [f64; 5],
    g_SKYM__5864: JC<Ta<u8>>,
    g_SKYMASK_5865: Ta<u8>,
    g_def_6211: R<S19>,
    g_names_6212: Arr<Sym>,
    g_M_6214: R<S29>,
    g_D_6215: Ta<f32>,
    g_DN_6216: Ta<f32>,
    g_LUT_6220: Ta<f32>,
    g_RIM_6221: Ta<f32>,
    g_SNO_6222: Ta<f32>,
    g_EM_6223: Ta<u8>,
    g_NS_6224: Ta<u8>,
    g_NC_6225: Ta<u8>,
    g_GM_6227: Ta<u8>,
    g_gkey_6228: Cell<f64>,
    g_PK9_6229: Ta<f64>,
    g_PQ9_6230: Ta<f64>,
    g_pkS_6231: JC<R<S8>>,
    g_pkH_6232: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "deerwoods";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_IDS_5728: Ld::ld(r), g_SMALL_5729: Ld::ld(r), g_SUN_5730: Ld::ld(r), g_SC_5731: Ld::ld(r), g_PL_5733: Ld::ld(r), g_WETW_5734: Ld::ld(r), g_FLOODW_5735: Ld::ld(r), g_COVW_5736: Ld::ld(r), g_CAPW_5737: Ld::ld(r), g_LEAFN_5738: Ld::ld(r), g_ANIM_5744: Ld::ld(r), g_WC_5746: Ld::ld(r), g_WH_5747: Ld::ld(r), g_WFL_5748: Ld::ld(r), g_WFR_5749: Ld::ld(r), g_GYT_5750: Ld::ld(r), g_NOI_5751: Ld::ld(r), g_ANGD_5752: Ld::ld(r), g_ANGK_5753: Ld::ld(r), g_DSTD_5754: Ld::ld(r), g_DSTK_5755: Ld::ld(r), g_LEN__5756: Ld::ld(r), g_OVN_5757: Ld::ld(r), g_ready_5758: Ld::ld(r), g_SH_5766: Ld::ld(r), g_HEAD_5768: Ld::ld(r), g_ANT_5769: Ld::ld(r), g_TIN_5770: Ld::ld(r), g_SPEC_5771: Ld::ld(r), g_REST_5773: Ld::ld(r), g_PTS_5774: Ld::ld(r), g_DMAT_5776: Ld::ld(r), g_TX_5777: Ld::ld(r), g_TY_5778: Ld::ld(r), g_TF_5779: Ld::ld(r), g_TP_5780: Ld::ld(r), g_GAIT_5786: Ld::ld(r), g_GALL_5787: Ld::ld(r), g_FT_5789: Ld::ld(r), g_HUX_5790: Ld::ld(r), g_FTX_5791: Ld::ld(r), g_JF_5792: Ld::ld(r), g_JT_5793: Ld::ld(r), g_TG_5796: Ld::ld(r), g_OFF_L_5802: Ld::ld(r), g_OFF_R_5803: Ld::ld(r), g_FX_5804: Ld::ld(r), g_BG_5805: Ld::ld(r), g_HR_5806: Ld::ld(r), g_SW__5807: Ld::ld(r), g_BL__5809: Ld::ld(r), g_OWL_5811: Ld::ld(r), g_FAIR_5815: Ld::ld(r), g_OVT_5819: Ld::ld(r), g_OVY_5820: Ld::ld(r), g_AID_5825: Ld::ld(r), g_BT_5834: Ld::ld(r), g_ALF_5835: Ld::ld(r), g_SHT_5836: Ld::ld(r), g_TRK_5839: Ld::ld(r), g_PUD_5848: Ld::ld(r), g_DRP_5851: Ld::ld(r), g_ICE_5855: Ld::ld(r), g_LCOL_5857: Ld::ld(r), g_FTM_5860: Ld::ld(r), g_SKYM__5864: Ld::ld(r), g_SKYMASK_5865: Ld::ld(r), g_def_6211: Ld::ld(r), g_names_6212: Ld::ld(r), g_M_6214: Ld::ld(r), g_D_6215: Ld::ld(r), g_DN_6216: Ld::ld(r), g_LUT_6220: Ld::ld(r), g_RIM_6221: Ld::ld(r), g_SNO_6222: Ld::ld(r), g_EM_6223: Ld::ld(r), g_NS_6224: Ld::ld(r), g_NC_6225: Ld::ld(r), g_GM_6227: Ld::ld(r), g_gkey_6228: Ld::ld(r), g_PK9_6229: Ld::ld(r), g_PQ9_6230: Ld::ld(r), g_pkS_6231: Ld::ld(r), g_pkH_6232: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1059(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7896: i64 = 0;
        let mut k_3_7897: i64 = 0;
        let mut k_4_7898: i64 = 0;
        let mut i_2_7899: i64 = 0;
        let mut i_3_7900: i64 = 0;
        let mut i_4_7901: i64 = 0;
        let mut p_2_7906: i64 = 0;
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
        i_2_7899 = 0;;
        'l2: while (i_2_7899 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7899 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7899 = i_2_7899 + 1;
        }
        i_3_7900 = 0;;
        'l3: while (i_3_7900 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7900 = i_3_7900 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7901 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7901 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7901 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7901; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7901, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7901, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7896 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7901; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7896) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7897 = (H_3761.geti(i_4_7901) - p_3765);;
                    k_4_7898 = (if (k_3_7897 < (-1)) { 0 } else { (if (k_3_7897 < 0) { 1 } else { (if (k_3_7897 == 0) { 2 } else { (if (k_3_7897 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7906 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7901; let t6 = self.f_sym_594((4096 + (((p_2_7906 * 5) + k_4_7898) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6750: Arr<f64> = <Arr<f64>>::u();
        c_2_6750 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6750.get(0));
        g_341 = self.f_lin_9(c_2_6750.get(1));
        b_342 = self.f_lin_9(c_2_6750.get(2));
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
        let mut l_2_6751: f64 = f64::NAN;
        let mut m_2_6752: f64 = f64::NAN;
        let mut s_2_6753: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6751 = ((l_347 * l_347) * l_347);;
        m_2_6752 = ((m_348 * m_348) * m_348);;
        s_2_6753 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6751) - (3.3077115913 * m_2_6752)) + (0.2309699292 * s_2_6753))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6751) + (2.6097574011 * m_2_6752)) - (0.3413193965 * s_2_6753))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6751) - (0.7034186147 * m_2_6752)) + (1.707614701 * s_2_6753))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { w3_: Cell::new(<[f64; 3]>::u()), dt_: Cell::new(t18), t_: Cell::new(t17), sa_: Cell::new(t41), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), la_: Cell::new(f64::NAN) }) };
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

    fn f_smooth01_150_0(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_gy_949_0(&self, x_5882: i64) -> f64 {
        return (if (x_5882 < 71) { (51.0 + (6.0 * self.f_smooth01_150_0(x_5882, 26, 60))) } else { (57.0 - (4.0 * self.f_smooth01_150_0(x_5882, 84, 116))) });
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_6896: f64 = f64::NAN;
        n_2_6896 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6896 - (i64f(m::floor(n_2_6896)) as f64));
    }

    fn f_h_951(&self, a_5890: i64, b_5891: i64) -> f64 {
        return self.f_hsh_84_0(((((a_5890 as f64) * 1.37) + ((b_5891 as f64) * 7.91)) + 3.0));
    }

    fn f_vn_950(&self, x_5883: f64, y_5884: f64) -> f64 {
        let mut i_5885: i64 = 0;
        let mut j_5886: i64 = 0;
        let mut u_5887: f64 = f64::NAN;
        let mut v_5888: f64 = f64::NAN;
        let mut u_2_8878: f64 = f64::NAN;
        let mut v_2_8879: f64 = f64::NAN;
        i_5885 = i64f(m::floor(x_5883));
        j_5886 = i64f(m::floor(y_5884));
        u_5887 = (x_5883 - (i_5885 as f64));
        v_5888 = (y_5884 - (j_5886 as f64));
        u_2_8878 = ((u_5887 * u_5887) * (3.0 - (2.0 * u_5887)));;
        v_2_8879 = ((v_5888 * v_5888) * (3.0 - (2.0 * v_5888)));;
        return ((((self.f_h_951(i_5885, j_5886) * (1.0 - u_2_8878)) + (self.f_h_951((i_5885 + 1), j_5886) * u_2_8878)) * (1.0 - v_2_8879)) + (((self.f_h_951(i_5885, (j_5886 + 1)) * (1.0 - u_2_8878)) + (self.f_h_951((i_5885 + 1), (j_5886 + 1)) * u_2_8878)) * v_2_8879));
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_clamp_2_2(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_6896: f64 = f64::NAN;
        n_2_6896 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6896 - (i64f(m::floor(n_2_6896)) as f64));
    }

    fn f_TABLES_952(&self) {
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let l_g_WFR_5749 = self.g_WFR_5749.sl();
        let l_g_LEN__5756 = self.g_LEN__5756.sl();
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_ANGD_5752 = self.g_ANGD_5752.sl();
        let l_g_DSTD_5754 = self.g_DSTD_5754.sl();
        let l_g_ANGK_5753 = self.g_ANGK_5753.sl();
        let l_g_DSTK_5755 = self.g_DSTK_5755.sl();
        let l_g_OVN_5757 = self.g_OVN_5757.sl();
        let mut x_5892: i64 = 0;
        let mut y_5893: i64 = 0;
        let mut i_5894: i64 = 0;
        let mut a_5895: f64 = f64::NAN;
        let mut b_5896: f64 = f64::NAN;
        let mut y_2_8880: i64 = 0;
        let mut i_3_8882: i64 = 0;
        let mut i_4_8883: i64 = 0;
        let mut x_2_8884: i64 = 0;
        let mut a_2_8885: f64 = f64::NAN;
        let mut b_2_8887: f64 = f64::NAN;
        self.g_ready_5758.set(true);;
        y_5893 = 0;;
        'l1: while (y_5893 < 64) {
            i_5894 = (y_5893 - 43);;
            l_g_WC_5746.set(y_5893, ((73.5 - (2.2 * m::sin(((i_5894 as f64) * 0.42)))) + (if (y_5893 > 55) { (((y_5893 - 55) as f64) * 0.35) } else { 0.0 })));;
            l_g_WH_5747.set(y_5893, (if (i_5894 < 0) { 0.0 } else { ((1.4 + ((i_5894 as f64) * 0.36)) + ((0.max((i_5894 - 9)) as f64) * 0.52)) }));;
            l_g_WFL_5748.set(y_5893, (if (y_5893 < 51) { 0.0 } else { (((y_5893 - 50) as f64) * 4.2) }));;
            l_g_WFR_5749.set(y_5893, (if (y_5893 < 51) { 0.0 } else { (((y_5893 - 50) as f64) * 2.4) }));;
            { let t0 = y_5893; let t1 = m::pow(self.f_clamp_2_0((1.0 - ((y_5893 as f64) / 50.0)), 0, 1), 1.4); l_g_LEN__5756.set(t0, t1); };
            y_5893 = y_5893 + 1;
        }
        x_5892 = (-36);;
        'l2: while (x_5892 < 164) {
            { let t2 = (x_5892 + 36); let t3 = self.f_gy_949_0(x_5892); l_g_GYT_5750.set(t2, t3); };
            x_5892 = x_5892 + 1;
        }
        y_2_8880 = 0;;
        'l3: while (y_2_8880 < 64) {
            x_2_8884 = 0;;
            'l4: while (x_2_8884 < 128) {
                i_3_8882 = ((y_2_8880 * 128) + x_2_8884);;
                { let t4 = i_3_8882; let t5 = self.f_clamp_2_1(((0.62 * self.f_vn_950(((x_2_8884 as f64) / 7.0), ((y_2_8880 as f64) / 2.6))) + (0.38 * self.f_vn_950((((x_2_8884 as f64) / 2.6) + 9.0), ((y_2_8880 as f64) / 1.6)))), 0.001, 0.999); l_g_NOI_5751.set(t4, t5); };
                a_5895 = ((x_2_8884 as f64) - self.g_SUN_5730.at(0)[0]);;
                b_5896 = ((y_2_8880 as f64) - self.g_SUN_5730.at(0)[1]);;
                { let t6 = i_3_8882; let t7 = self.f_clamp_2_2(i64f(m::round(((((m::atan2(b_5896, a_5895) / 6.283185307179586) + 1.0) % 1.0) * 510.0))), 0, 255); l_g_ANGD_5752.seti(t6, t7); };
                l_g_DSTD_5754.set(i_3_8882, m::sqrt(((a_5895 * a_5895) + (b_5896 * b_5896))));;
                a_2_8885 = ((x_2_8884 as f64) - self.g_SUN_5730.at(1)[0]);;
                b_2_8887 = ((y_2_8880 as f64) - self.g_SUN_5730.at(1)[1]);;
                { let t8 = i_3_8882; let t9 = self.f_clamp_2_2(i64f(m::round(((((m::atan2(b_2_8887, a_2_8885) / 6.283185307179586) + 1.0) % 1.0) * 510.0))), 0, 255); l_g_ANGK_5753.seti(t8, t9); };
                l_g_DSTK_5755.set(i_3_8882, m::sqrt(((a_2_8885 * a_2_8885) + (b_2_8887 * b_2_8887))));;
                x_2_8884 = x_2_8884 + 1;
            }
            y_2_8880 = y_2_8880 + 1;
        }
        i_4_8883 = 0;;
        'l5: while (i_4_8883 < 1024) {
            { let t10 = i_4_8883; let t11 = ((((2.2 * m::sin(((((i_4_8883 as f64) * 6.283185307179586) / 128.0) * 1.0))) + (1.6 * m::sin((((((i_4_8883 as f64) * 6.283185307179586) / 1024.0) * 23.0) + 1.0)))) + ((self.f_hsh_84_1((i64f(m::floor(((i_4_8883 as f64) / 5.0))) % 205)) - 0.5) * 1.6)) + ((self.f_hsh_84_1(((i64f(m::floor(((i_4_8883 as f64) / 11.0))) % 94) + 300)) - 0.5) * 2.0)); l_g_OVN_5757.set(t10, t11); };
            i_4_8883 = i_4_8883 + 1;
        }
    }

    fn f_zs_616_0(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = x_4141;;
        y_2_8081 = y_4142;;
        if ((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8081 * 136) + x_2_8080) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8082: i64 = 0;
        let mut y_2_8083: i64 = 0;
        x_2_8082 = x_4145;;
        y_2_8083 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8082 + i_4151), (y_2_8083 + j_4150), m_4149);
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

    fn f_zr_617_1(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8082: i64 = 0;
        let mut y_2_8083: i64 = 0;
        x_2_8082 = x_4145;;
        y_2_8083 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8082 + i_4151), (y_2_8083 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_trunk_955(&self, x_5922: i64, w_5923: i64, y0_5924: i64, y1_5925: i64, m_5926: f64, fl_5927: f64) {
        let mut y_5928: i64 = 0;
        let mut f_5929: f64 = f64::NAN;
        y_5928 = y0_5924;
        'l1: while (y_5928 < y1_5925) {
            f_5929 = (if (y_5928 > (y1_5925 - 7)) { (m::sq(((((y_5928 - y1_5925) + 7) as f64) / 7.0)) * { let t0 = fl_5927; if tr(t0) { t0 } else { 2.0 } }) } else { 0.0 });
            self.f_zr_617_1(i64f(m::round(((x_5922 as f64) - f_5929))), y_5928, i64f(m::round(((w_5923 as f64) + (2.0 * f_5929)))), 1, m_5926);
            y_5928 = y_5928 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8082: i64 = 0;
        let mut y_2_8083: i64 = 0;
        x_2_8082 = x_4145;;
        y_2_8083 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8082 + i_4151), (y_2_8083 + j_4150), m_4149);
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
        let mut th_2_8094: f64 = f64::NAN;
        th_2_8094 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = ((th_2_8094 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zp_619(&self, p_4161: &Arr<Arr<f64>>, m_4162: f64) {
        let mut lo_4163: f64 = f64::NAN;
        let mut hi_4164: f64 = f64::NAN;
        let mut i_4165: i64 = 0;
        let mut n_4166: i64 = 0;
        let mut y_4167: i64 = 0;
        let mut xs_4168: Arr<f64> = <Arr<f64>>::u();
        let mut a_4169: Arr<f64> = <Arr<f64>>::u();
        let mut b_4170: Arr<f64> = <Arr<f64>>::u();
        let mut x_4171: i64 = 0;
        let mut i_2_8088: i64 = 0;
        let mut i_3_8089: i64 = 0;
        lo_4163 = 99.0;
        hi_4164 = -99.0;
        n_4166 = p_4161.len();
        i_4165 = 0;;
        'l1: while (i_4165 < n_4166) {
            lo_4163 = m::min(lo_4163, p_4161.at(i_4165).get(1));;
            hi_4164 = m::max(hi_4164, p_4161.at(i_4165).get(1));;
            i_4165 = i_4165 + 1;
        }
        y_4167 = 0.max(i64f(m::floor(lo_4163)));;
        'l2: while (y_4167 <= 63.min(i64f(m::ceil(hi_4164)))) {
            xs_4168 = Arr::<f64>::of(vec![]);;
            i_2_8088 = 0;;
            'l3: while (i_2_8088 < n_4166) {
                a_4169 = p_4161.get(i_2_8088);;
                b_4170 = p_4161.getf((((i_2_8088 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169.get(1) <= ((y_4167 as f64) + 0.5)) != (b_4170.get(1) <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169.get(0) + (((((y_4167 as f64) + 0.5) - a_4169.get(1)) / (b_4170.get(1) - a_4169.get(1))) * (b_4170.get(0) - a_4169.get(0)))));
                }
                i_2_8088 = i_2_8088 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8089 = 0;;
            'l4: while ((i_3_8089 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8089) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8089 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8089 = (i_3_8089 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_leaf_953_0(&self, x_5897: f64, y_5898: f64, a_5899: f64, l_5900: f64, w_5901: f64, m_5902: f64) {
        let mut c_5903: f64 = f64::NAN;
        let mut s_5904: f64 = f64::NAN;
        c_5903 = m::cos(a_5899);
        s_5904 = m::sin(a_5899);
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![x_5897, y_5898]), Arr::<f64>::of(vec![((x_5897 + ((c_5903 * l_5900) * 0.45)) - (s_5904 * w_5901)), ((y_5898 + ((s_5904 * l_5900) * 0.45)) + (c_5903 * w_5901))]), Arr::<f64>::of(vec![(x_5897 + (c_5903 * l_5900)), (y_5898 + (s_5904 * l_5900))]), Arr::<f64>::of(vec![((x_5897 + ((c_5903 * l_5900) * 0.45)) + (s_5904 * w_5901)), ((y_5898 + ((s_5904 * l_5900) * 0.45)) - (c_5903 * w_5901))])]), m_5902);
    }

    fn f_zl_621_1(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: f64 = f64::NAN;
        th_2_8094 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = ((th_2_8094 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_fringe_954(&self, pts_5905: &Arr<[f64; 2]>, a0_5906: f64, l_5907: f64, w_5908: f64, m_5909: f64, sd_5910: i64, st_5911: f64) {
        let mut i_5912: i64 = 0;
        let mut j_5913: i64 = 0;
        let mut n_5914: i64 = 0;
        let mut d_5915: f64 = f64::NAN;
        let mut u_5916: f64 = f64::NAN;
        let mut x_5917: f64 = f64::NAN;
        let mut y_5918: f64 = f64::NAN;
        let mut k_5919: i64 = 0;
        let mut a_5920: f64 = f64::NAN;
        let mut q_5921: f64 = f64::NAN;
        k_5919 = 0;
        i_5912 = 0;;
        'l1: while ((i_5912 + 1) < pts_5905.len()) {
            d_5915 = m::sqrt((m::sq((pts_5905.at((i_5912 + 1))[0] - pts_5905.at(i_5912)[0])) + m::sq((pts_5905.at((i_5912 + 1))[1] - pts_5905.at(i_5912)[1]))));;
            n_5914 = 1.max(i64f(m::round((d_5915 / { let t0 = st_5911; if tr(t0) { t0 } else { 3.0 } }))));;
            j_5913 = 0;;
            'l2: while (j_5913 < n_5914) {
                u_5916 = ((j_5913 as f64) / (n_5914 as f64));;
                x_5917 = (pts_5905.at(i_5912)[0] + ((pts_5905.at((i_5912 + 1))[0] - pts_5905.at(i_5912)[0]) * u_5916));;
                y_5918 = (pts_5905.at(i_5912)[1] + ((pts_5905.at((i_5912 + 1))[1] - pts_5905.at(i_5912)[1]) * u_5916));;
                a_5920 = (a0_5906 + ((self.f_hsh_84_0((((k_5919 as f64) * 3.3) + (sd_5910 as f64))) - 0.5) * 1.5));
                q_5921 = (l_5907 * (0.7 + (0.6 * self.f_hsh_84_0((((k_5919 as f64) * 5.1) + (sd_5910 as f64))))));
                self.f_leaf_953_0(x_5917, y_5918, a_5920, q_5921, w_5908, m_5909);
                self.f_zl_621_1((x_5917 - (m::cos(a_5920) * 3.0)), (y_5918 - (m::sin(a_5920) * 3.0)), (x_5917 + ((m::cos(a_5920) * q_5921) * 0.45)), (y_5918 + ((m::sin(a_5920) * q_5921) * 0.45)), m_5909, f64::NAN);
                j_5913 = j_5913 + 1; k_5919 = k_5919 + 1;
            }
            i_5912 = i_5912 + 1;
        }
    }

    fn f_pI_615_0(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_sheet__956(&self, fn_5930: &FnV<dyn Fn(&W) -> f64 + '_>) -> Ta<i16> {
        let mut K_5931: Ta<u8> = <Ta<u8>>::u();
        let mut D0_5932: Ta<f32> = <Ta<f32>>::u();
        let mut buf_5933: Ta<u8> = <Ta<u8>>::u();
        let mut rows_5934: Arr<f64> = <Arr<f64>>::u();
        let mut x_5935: i64 = 0;
        let mut y_5936: i64 = 0;
        let mut m_5937: i64 = 0;
        let mut s_5938: i64 = 0;
        K_5931 = self.g_B_4029.get();
        D0_5932 = self.g_DD_4030.get();
        buf_5933 = Ta::<u8>::new(((136 * 72) as f64));
        rows_5934 = Arr::<f64>::of(vec![]);
        self.g_B_4029.set(buf_5933.clone());;
        let _ = (fn_5930.f())(self);
        self.g_B_4029.set(K_5931.clone());;
        y_5936 = 0;;
        'l1: while (y_5936 < 64) {
            x_5935 = 0;;
            'l2: while (x_5935 < 128) {
                m_5937 = buf_5933.getif(self.f_pI_615_0((x_5935 as f64), (y_5936 as f64)));;
                s_5938 = x_5935;;
                'l3: while ((x_5935 < 128) && (buf_5933.getif(self.f_pI_615_0((x_5935 as f64), (y_5936 as f64))) == m_5937)) {
                    x_5935 = x_5935 + 1;
                }
                if (m_5937 != 0) {
                    let _ = { let t0 = rows_5934.clone(); t0.push((y_5936 as f64)); t0.push((s_5938 as f64)); t0.push((x_5935 as f64)); t0.push((m_5937 as f64)); t0.len() };
                }
            }
            y_5936 = y_5936 + 1;
        }
        return Ta::<i16>::from(&rows_5934);
    }

    fn f_zl_621_2(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: i64 = 0;
        th_2_8094 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = (((th_2_8094 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_1(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_leaf_953_1(&self, x_5897: f64, y_5898: f64, a_5899: f64, l_5900: i64, w_5901: f64, m_5902: f64) {
        let mut c_5903: f64 = f64::NAN;
        let mut s_5904: f64 = f64::NAN;
        c_5903 = m::cos(a_5899);
        s_5904 = m::sin(a_5899);
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![x_5897, y_5898]), Arr::<f64>::of(vec![((x_5897 + ((c_5903 * (l_5900 as f64)) * 0.45)) - (s_5904 * w_5901)), ((y_5898 + ((s_5904 * (l_5900 as f64)) * 0.45)) + (c_5903 * w_5901))]), Arr::<f64>::of(vec![(x_5897 + (c_5903 * (l_5900 as f64))), (y_5898 + (s_5904 * (l_5900 as f64)))]), Arr::<f64>::of(vec![((x_5897 + ((c_5903 * (l_5900 as f64)) * 0.45)) + (s_5904 * w_5901)), ((y_5898 + ((s_5904 * (l_5900 as f64)) * 0.45)) - (c_5903 * w_5901))])]), m_5902);
    }

    fn f_zl_621_3(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: i64 = 0;
        th_2_8094 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = (((th_2_8094 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_1(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_4(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: f64 = f64::NAN;
        th_2_8094 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(((x1_4176 - x0_4174).abs() as f64), m::abs((y1_4177 - (y0_4175 as f64)))))));
        o_4181 = ((th_2_8094 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + (((y1_4177 - (y0_4175 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_5(&self, x0_4174: i64, y0_4175: f64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: f64 = f64::NAN;
        th_2_8094 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(((x1_4176 - x0_4174).abs() as f64), m::abs(((y1_4177 as f64) - y0_4175))))));
        o_4181 = ((th_2_8094 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + ((((y1_4177 as f64) - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_SHEETS_958(&self, M_5949: &R<S29>) {
        self.g_SH_5766.set(R::new(S30 { b2_: JC::new(<Ta<i16>>::u()), ac_: JC::new(<Ta<i16>>::u()), b3_: JC::new(<Ta<i16>>::u()), hz_: JC::new(<Ta<i16>>::u()), fr_: JC::new(<Ta<i16>>::u()), lo_: JC::new(<Ta<i16>>::u()), fc_: JC::new(<Arr<Ta<i16>>>::u()) }));;
        { let t0 = self.g_SH_5766.get(); let t1 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut m_5950: f64 = f64::NAN;
        m_5950 = M_5949.d[34].get();
        w_.f_trunk_955(30, 2, 0, 46, m_5950, f64::NAN);
        w_.f_trunk_955(36, 2, 0, 45, m_5950, 1.0);
        w_.f_trunk_955(45, 2, 6, 46, m_5950, f64::NAN);
        w_.f_zl_621_0(46, 24, 51, 17, m_5950, f64::NAN);
        w_.f_zl_621_0(37, 21, 33, 14, m_5950, f64::NAN);
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![14.0, 0.0]), Arr::<f64>::of(vec![51.0, 0.0]), Arr::<f64>::of(vec![52.0, 6.0]), Arr::<f64>::of(vec![47.0, 11.0]), Arr::<f64>::of(vec![40.0, 14.0]), Arr::<f64>::of(vec![30.0, 19.0]), Arr::<f64>::of(vec![14.0, 24.0])]), m_5950);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[51.0, 1.0], [51.0, 8.0], [45.0, 13.0], [37.0, 17.0], [27.0, 21.0]]), 1.0, 7.0, 2.0, m_5950, 1, 4.5);
        w_.f_trunk_955(108, 2, 6, 46, m_5950, 1.0);
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![103.0, 0.0]), Arr::<f64>::of(vec![128.0, 0.0]), Arr::<f64>::of(vec![128.0, 22.0]), Arr::<f64>::of(vec![112.0, 14.0]), Arr::<f64>::of(vec![106.0, 9.0]), Arr::<f64>::of(vec![102.0, 4.0])]), m_5950);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[102.0, 0.0], [102.0, 6.0], [106.0, 11.0], [112.0, 15.0]]), 2.2, 7.0, 2.0, m_5950, 5, 4.5);
        f64::NAN
 } }); FnV::of(r_) }); t0.b2_.set(t1); };
        { let t2 = self.g_SH_5766.get(); let t3 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut a_5951: f64 = f64::NAN;
        let mut b_5952: f64 = f64::NAN;
        a_5951 = M_5949.d[35].get();
        b_5952 = M_5949.d[36].get();
        w_.f_trunk_955(117, 3, 14, 50, a_5951, 2.0);
        w_.f_zl_621_2(118, 34, 109, 27, a_5951, 2);
        w_.f_zl_621_2(118, 28, 111, 21, a_5951, 1);
        w_.f_zr_617_1(97, 21, 22, 1, a_5951);
        w_.f_zr_617_1(108, 22, 11, 1, a_5951);
        w_.f_leaf_953_1(98.5, 21.5, 2.9, 5, 1.5, a_5951);
        (Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![121.0, 8.0]), Arr::<f64>::of(vec![117.0, 10.0]), Arr::<f64>::of(vec![113.0, 14.0]), Arr::<f64>::of(vec![115.0, 15.6]), Arr::<f64>::of(vec![119.0, 17.0]), Arr::<f64>::of(vec![128.0, 18.0]), Arr::<f64>::of(vec![128.0, 8.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![121.0, 20.0]), Arr::<f64>::of(vec![114.0, 22.4]), Arr::<f64>::of(vec![107.0, 26.0]), Arr::<f64>::of(vec![103.6, 30.4]), Arr::<f64>::of(vec![109.0, 30.0]), Arr::<f64>::of(vec![116.0, 31.6]), Arr::<f64>::of(vec![123.0, 33.0]), Arr::<f64>::of(vec![128.0, 32.0]), Arr::<f64>::of(vec![128.0, 19.0])])])).for_each(|b0_: Arr<Arr<f64>>, b1_: i64| { let mut p_5953: Arr<Arr<f64>> = b0_;         w_.f_zp_619(&p_5953, a_5951);
 });
        (Arr::<[f64; 3]>::of(vec![[117.0, 11.0, 2.7], [114.0, 14.0, 2.2], [116.0, 16.0, 1.7], [120.0, 17.0, 2.1], [108.0, 25.0, 2.9], [105.0, 28.0, 2.3], [109.0, 30.0, 1.8], [114.0, 31.0, 2.2], [119.0, 32.0, 1.5], [116.0, 23.0, (-2.6)]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_5954: [f64; 3] = b0_; let mut i_5955: i64 = b1_;         w_.f_leaf_953_1(q_5954[0], q_5954[1], q_5954[2], (6 + (i_5955 % 3)), 1.9, a_5951);
 });
        w_.f_leaf_953_1(119.0, 12.0, 2.6, 7, 1.5, b_5952);
        w_.f_leaf_953_1(115.0, 26.0, 2.5, 7, 1.5, b_5952);
        w_.f_leaf_953_1(121.0, 26.0, 2.2, 6, 1.4, b_5952);
        f64::NAN
 } }); FnV::of(r_) }); t2.ac_.set(t3); };
        { let t4 = self.g_SH_5766.get(); let t5 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut m_5956: f64 = f64::NAN;
        m_5956 = M_5949.d[37].get();
        w_.f_trunk_955(20, 4, 0, 51, m_5956, 3.0);
        w_.f_trunk_955(39, 3, 0, 50, m_5956, 2.0);
        w_.f_zl_621_2(41, 28, 48, 21, m_5956, 2);
        w_.f_zl_621_2(22, 30, 30, 22, m_5956, 2);
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 0.0]), Arr::<f64>::of(vec![43.0, 0.0]), Arr::<f64>::of(vec![43.0, 6.0]), Arr::<f64>::of(vec![36.0, 10.0]), Arr::<f64>::of(vec![24.0, 15.0]), Arr::<f64>::of(vec![12.0, 22.0]), Arr::<f64>::of(vec![0.0, 27.0])]), m_5956);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[43.0, 0.0], [43.0, 6.0], [35.0, 11.0], [24.0, 16.0], [12.0, 22.0], [3.0, 26.0]]), 1.1, 8.0, 2.2, m_5956, 21, 5.0);
        w_.f_leaf_953_1(47.0, 22.0, 0.2, 6, 1.6, m_5956);
        w_.f_leaf_953_1(47.0, 22.0, (-1.2), 5, 1.5, m_5956);
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![106.0, 0.0]), Arr::<f64>::of(vec![128.0, 0.0]), Arr::<f64>::of(vec![128.0, 13.0]), Arr::<f64>::of(vec![116.0, 9.0]), Arr::<f64>::of(vec![108.0, 4.0])]), m_5956);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[105.0, 0.0], [109.0, 5.0], [118.0, 10.0]]), 2.1, 8.0, 2.1, m_5956, 27, 5.0);
        f64::NAN
 } }); FnV::of(r_) }); t4.b3_.set(t5); };
        { let t6 = self.g_SH_5766.get(); let t7 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut m_5957: f64 = f64::NAN;
        let mut l_5958: f64 = f64::NAN;
        m_5957 = M_5949.d[38].get();
        l_5958 = M_5949.d[39].get();
        (Arr::<[f64; 4]>::of(vec![[12.0, 51.0, 8.0, 36.0], [15.0, 51.0, 27.0, 35.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut s_5959: [f64; 4] = b0_;         w_.f_zl_621_3(s_5959[0], s_5959[1], (((s_5959[0] + s_5959[2]) / 2.0) - 1.0), (((s_5959[1] + s_5959[3]) / 2.0) - 3.0), m_5957, 2);
        w_.f_zl_621_3((((s_5959[0] + s_5959[2]) / 2.0) - 1.0), (((s_5959[1] + s_5959[3]) / 2.0) - 3.0), s_5959[2], s_5959[3], m_5957, 2);
 });
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![4.0, 38.0]), Arr::<f64>::of(vec![8.0, 32.0]), Arr::<f64>::of(vec![17.0, 28.0]), Arr::<f64>::of(vec![28.0, 29.0]), Arr::<f64>::of(vec![38.0, 32.0]), Arr::<f64>::of(vec![46.0, 37.0]), Arr::<f64>::of(vec![36.0, 36.0]), Arr::<f64>::of(vec![22.0, 34.0]), Arr::<f64>::of(vec![12.0, 36.0]), Arr::<f64>::of(vec![6.0, 42.0])]), m_5957);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[45.0, 37.0], [36.0, 36.0], [25.0, 35.0], [14.0, 36.0], [6.0, 41.0]]), 1.2, 7.0, 2.0, m_5957, 31, 5.0);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[6.0, 34.0], [15.0, 29.0], [26.0, 29.0], [37.0, 32.0]]), (-0.9), 7.0, 2.0, m_5957, 37, 5.5);
        w_.f_leaf_953_1(10.0, 34.0, 0.1, 7, 1.5, l_5958);
        w_.f_leaf_953_1(19.0, 31.0, 0.3, 7, 1.5, l_5958);
        w_.f_leaf_953_1(29.0, 32.0, 0.4, 7, 1.5, l_5958);
        f64::NAN
 } }); FnV::of(r_) }); t6.hz_.set(t7); };
        { let t8 = self.g_SH_5766.get(); let t9 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut m_5960: f64 = f64::NAN;
        let mut l_5961: f64 = f64::NAN;
        let mut y_5962: i64 = 0;
        let mut f_5963: f64 = f64::NAN;
        let mut a_5964: f64 = f64::NAN;
        let mut b_5965: f64 = f64::NAN;
        m_5960 = M_5949.d[40].get();
        l_5961 = M_5949.d[41].get();
        y_5962 = 0;;
        'l1: while (y_5962 < 64) {
            f_5963 = (m::sq(m::max(0.0, (((y_5962 - 44) as f64) / 20.0))) * 6.0);
            a_5964 = ((7.0 + m::sin(((y_5962 as f64) * 0.09))) + f_5963);
            b_5965 = ((6.0 + (0.9 * m::sin((((y_5962 as f64) * 0.08) + 2.0)))) + f_5963);
            w_.f_zr_617_1(0, y_5962, i64f(m::round(a_5964)), 1, m_5960);
            w_.f_zr_617_1(i64f(m::round((128.0 - b_5965))), y_5962, 14, 1, m_5960);
            if (y_5962 > 14) {
                w_.f_zr_617_1(2, y_5962, 1, 1, l_5961);
                w_.f_zr_617_1(125, y_5962, 1, 1, l_5961);
            }
            if (y_5962 > 34) {
                w_.f_zr_617_1(5, y_5962, 1, 1, l_5961);
            }
            y_5962 = y_5962 + 1;
        }
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 0.0]), Arr::<f64>::of(vec![34.0, 0.0]), Arr::<f64>::of(vec![33.0, 3.0]), Arr::<f64>::of(vec![24.0, 6.0]), Arr::<f64>::of(vec![12.0, 10.0]), Arr::<f64>::of(vec![0.0, 14.0])]), m_5960);
        (Arr::<[f64; 4]>::of(vec![[5.0, 18.0, 12.0, 12.4], [12.0, 12.4, 22.0, 8.4], [22.0, 8.4, 31.0, 5.6]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_5966: [f64; 4] = b0_;         w_.f_zl_621_3(q_5966[0], q_5966[1], q_5966[2], q_5966[3], m_5960, 2);
 });
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 0.0]), Arr::<f64>::of(vec![28.0, 0.0]), Arr::<f64>::of(vec![24.0, 6.0]), Arr::<f64>::of(vec![16.0, 10.6]), Arr::<f64>::of(vec![8.0, 15.0]), Arr::<f64>::of(vec![0.0, 19.0])]), m_5960);
        w_.f_zl_621_4(31, 6, 38, 2.6, m_5960, f64::NAN);
        w_.f_zl_621_5(36, 3.4, 39, 5, m_5960, f64::NAN);
        w_.f_zl_621_4(17, 11, 21, 14.6, m_5960, f64::NAN);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[37.0, 3.0], [31.0, 6.0], [22.0, 9.0], [12.0, 13.0]]), 1.0, 7.0, 2.2, m_5960, 41, 5.0);
        w_.f_zl_621_2(6, 26, 12, 21, m_5960, 2);
        w_.f_leaf_953_1(12.0, 21.0, (-0.3), 7, 1.8, m_5960);
        w_.f_leaf_953_1(11.0, 22.0, 0.8, 6, 1.7, m_5960);
        w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![112.0, 0.0]), Arr::<f64>::of(vec![128.0, 0.0]), Arr::<f64>::of(vec![128.0, 10.0]), Arr::<f64>::of(vec![119.0, 6.0])]), m_5960);
        w_.f_fringe_954(&Arr::<[f64; 2]>::of(vec![[112.0, 0.0], [120.0, 6.0]]), 2.1, 7.5, 2.1, m_5960, 47, 5.0);
        f64::NAN
 } }); FnV::of(r_) }); t8.fr_.set(t9); };
        { let t10 = self.g_SH_5766.get(); let t11 = self.f_sheet__956(&{ let M_5949 = M_5949.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut m_5967: f64 = f64::NAN;
        let mut l_5968: f64 = f64::NAN;
        let mut i_5969: i64 = 0;
        m_5967 = M_5949.d[28].get();
        l_5968 = M_5949.d[29].get();
        w_.f_zh_622(969, m_5967, f64::NAN);
        i_5969 = 0;;
        'l2: while (i_5969 < 6) {
            w_.f_leaf_953_1((121.0 - ((i_5969 as f64) * 1.6)), 65.0, ((-1.1) - ((i_5969 as f64) * 0.32)), (11 - ((i_5969 % 2) * 2)), 1.8, (if ((i_5969 % 2) != 0) { m_5967 } else { l_5968 }));
            i_5969 = i_5969 + 1;
        }
        f64::NAN
 } }); FnV::of(r_) }); t10.lo_.set(t11); };
    }

    fn f_anon_992(&self, p_6182: &Arr<Arr<f64>>, i_6183: i64, M_6180: &R<S29>) -> FnV<dyn Fn(&W) -> f64 + 'static> {
        return { let p_6182 = p_6182.clone(); let M_6180 = M_6180.clone(); let i_6183 = i_6183.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          w_.f_zp_619(&p_6182, M_6180.d[42].get());
        if (i_6183 == 0) {
            w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 15.0]), Arr::<f64>::of(vec![4.0, 13.6]), Arr::<f64>::of(vec![10.0, 13.0]), Arr::<f64>::of(vec![13.0, 11.0]), Arr::<f64>::of(vec![20.0, 10.4]), Arr::<f64>::of(vec![24.0, 12.4]), Arr::<f64>::of(vec![33.0, 12.6]), Arr::<f64>::of(vec![36.0, 10.8]), Arr::<f64>::of(vec![40.0, 11.8]), Arr::<f64>::of(vec![47.0, 15.0])]), M_6180.d[43].get());
        } else {
            if (i_6183 == 1) {
                w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 9.0]), Arr::<f64>::of(vec![8.0, 7.2]), Arr::<f64>::of(vec![15.0, 7.0]), Arr::<f64>::of(vec![25.0, 9.0])]), M_6180.d[43].get());
            } else {
                if (i_6183 == 2) {
                    w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![13.0, 11.0]), Arr::<f64>::of(vec![24.0, 8.6]), Arr::<f64>::of(vec![38.0, 8.4]), Arr::<f64>::of(vec![54.0, 8.0]), Arr::<f64>::of(vec![44.0, 10.0]), Arr::<f64>::of(vec![37.0, 10.0]), Arr::<f64>::of(vec![30.0, 12.0])]), M_6180.d[43].get());
                } else {
                    w_.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![12.0, 7.0]), Arr::<f64>::of(vec![22.0, 4.6]), Arr::<f64>::of(vec![36.0, 5.0]), Arr::<f64>::of(vec![26.0, 7.0])]), M_6180.d[43].get());
                }
            }
        }
        f64::NAN
 } }); FnV::of(r_) };
    }

    fn f_SKYSHEETS_991(&self, M_6180: &R<S29>) {
        let mut i_6181: i64 = 0;
        self.g_SH_5766.r().fc_.set(Arr::<Ta<i16>>::of(vec![]));;
        i_6181 = 0;;
        'l1: while (i_6181 < 4) {
            let _ = (self.g_SH_5766.r().fc_.get()).push(self.f_sheet__956(&self.f_anon_992(&self.g_FAIR_5815.get(i_6181), i_6181, &M_6180)));
            i_6181 = i_6181 + 1;
        }
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_OVE_995(&self, i_6195: i64, x_6196: i64, q_6197: i64) -> f64 {
        let mut u_6198: f64 = f64::NAN;
        u_6198 = (((x_6196 - 46) as f64) / 60.0);
        'l1: {
            let t0 = i_6195;
            let t1 = if (t0 as f64) == 1.0 { 0 } else if (t0 as f64) == 2.0 { 1 } else if (t0 as f64) == 3.0 { 2 } else if (t0 as f64) == 4.0 { 3 } else if (t0 as f64) == 8.0 { 4 } else if (t0 as f64) == 9.0 { 5 } else if (t0 as f64) == 10.0 { 6 } else { 7 };
            if t1 <= 0 {
                return (if (q_6197 != 0) { ((21.0 - (5.0 * u_6198)) + (3.0 * m::sin((u_6198 * 5.0)))) } else { (9.0 + (4.0 * u_6198)) });
            }
            if t1 <= 1 {
                return (if (q_6197 != 0) { (28.0 - (3.0 * m::sin(((u_6198 * 4.0) + 1.0)))) } else { (15.0 + (6.0 * u_6198)) });
            }
            if t1 <= 2 {
                return (if (q_6197 != 0) { (15.0 + (4.0 * m::sin((u_6198 * 4.0)))) } else { (5.0 + (3.0 * u_6198)) });
            }
            if t1 <= 3 {
                return (((((((if (q_6197 != 0) { 4 } else { 0 }) + 34) as f64) - (6.0 * self.f_smooth01_150_1(u_6198, 0.2, 0.5))) - (2.5 * self.f_smooth01_150_2(u_6198, 0.6, 1))) + (1.6 * m::sin((u_6198 * 17.0)))) + (1.1 * m::sin(((u_6198 * 31.0) + 1.0))));
            }
            if t1 <= 4 {
                return (if (q_6197 != 0) { (34.0 - (2.0 * u_6198)) } else { (22.0 + (7.0 * m::sin((u_6198 * 2.6)))) });
            }
            if t1 <= 5 {
                return ((((if (q_6197 != 0) { 7 } else { 0 }) + 32) as f64) - (27.0 * self.f_smooth01_150_2(u_6198, (-0.1), 1)));
            }
            if t1 <= 6 {
                return (if (q_6197 != 0) { (29.0 - (9.0 * u_6198)) } else { (12.0 + (8.0 * m::sin(((u_6198 * 3.0) + 0.4)))) });
            }
        }
        return -14.0;
    }

    fn f_anon_1000(&self, M_6302: &R<S29>) {
        let mut x_6303: f64 = f64::NAN;
        let mut y_6304: i64 = 0;
        let mut i_6305: i64 = 0;
        let mut h_6306: f64 = f64::NAN;
        let mut w_6307: f64 = f64::NAN;
        let mut i_2_9075: i64 = 0;
        let mut x_3_9077: i64 = 0;
        let mut x_4_9078: i64 = 0;
        let mut h_3_9080: bool = false;
        if !self.g_ready_5758.get() {
            self.f_TABLES_952();
        }
        self.f_zr_617_0(0, 0, 128, 64.0, M_6302.d[30].get());
        self.f_zh_622(1001, M_6302.d[32].get(), 46.0);
        i_6305 = 0;;
        'l1: while (i_6305 < 15) {
            'c1: {
                x_6303 = (((26 + (i_6305 * 6)) as f64) + (3.0 * self.f_hsh_84_0(((i_6305 as f64) * 3.7))));;
                if (m::abs((x_6303 - 74.5)) < 10.0) {
                    break 'c1;
                }
                h_6306 = ((7.0 + (5.0 * self.f_hsh_84_0((((i_6305 as f64) * 9.1) + 1.0)))) + ((m::abs((x_6303 - 74.5)) - 10.0) * 0.12));;
                y_6304 = 0;;
                'l2: while ((y_6304 as f64) < h_6306) {
                    w_6307 = ((0.6 + ((y_6304 as f64) * 0.32)) + (((y_6304 % 3) as f64) * 0.55));
                    self.f_zr_617_1(i64f(m::round((x_6303 - w_6307))), i64f(m::round(((43.0 - h_6306) + (y_6304 as f64)))), i64f(m::round(((2.0 * w_6307) + 1.0))), 1, M_6302.d[33].get());
                    y_6304 = y_6304 + 1;
                }
            }
            i_6305 = i_6305 + 1;
        }
        self.f_zh_622(1002, M_6302.d[33].get(), 46.0);
        self.f_zh_622(1003, M_6302.d[24].get(), f64::NAN);
        self.f_zh_622(1004, M_6302.d[25].get(), f64::NAN);
        self.f_zh_622(1005, M_6302.d[26].get(), f64::NAN);
        x_3_9077 = 0;;
        'l3: while (x_3_9077 < 128) {
            self.f_zs_616_0(x_3_9077, i64f(m::round((self.f_gy_949_0(x_3_9077) - 0.6))), M_6302.d[27].get());
            x_3_9077 = x_3_9077 + 1;
        }
        if !self.g_SH_5766.get().some() {
            self.f_SHEETS_958(&M_6302);
            self.f_SKYSHEETS_991(&M_6302);
            self.g_OVT_5819.set(Arr::<Arr<Ta<f32>>>::of(vec![]));;
            i_2_9075 = 0;;
            'l4: while (i_2_9075 < 12) {
                h_3_9080 = (self.f_OVE_995(i_2_9075, 60, 0) == -14.0);;
                let _ = self.g_OVT_5819.r().push((if h_3_9080 { <Arr<Ta<f32>>>::u() } else { Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(128.0), Ta::<f32>::new(128.0)]) }));
                if !h_3_9080 {
                    x_4_9078 = 0;;
                    'l5: while (x_4_9078 < 128) {
                        { let t0 = (self.g_OVT_5819.r().at(i_2_9075).get(0)); let t1 = x_4_9078; let t2 = self.f_OVE_995(i_2_9075, x_4_9078, 0); t0.set(t1, t2); };
                        { let t3 = (self.g_OVT_5819.r().at(i_2_9075).get(1)); let t4 = x_4_9078; let t5 = self.f_OVE_995(i_2_9075, x_4_9078, 1); t3.set(t4, t5); };
                        x_4_9078 = x_4_9078 + 1;
                    }
                }
                i_2_9075 = i_2_9075 + 1;
            }
        }
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_gyat_981_0(&self, x_6087: i64) -> f64 {
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let mut i_6088: i64 = 0;
        let mut j_6089: i64 = 0;
        i_6088 = (x_6087 + 36);
        if (i_6088 < 0) {
            i_6088 = 0;;
        }
        if (i_6088 > 198) {
            i_6088 = 198;;
        }
        j_6089 = i_6088;;
        return (l_g_GYT_5750.get(j_6089) + ((l_g_GYT_5750.get((j_6089 + 1)) - l_g_GYT_5750.get(j_6089)) * ((i_6088 - j_6089) as f64)));
    }

    fn f_anon_1006(&self, S_6313: &R<S8>) {
        let mut k_6314: R<S12> = <R<S12>>::u();
        let mut h_6315: i64 = 0;
        let mut w_6316: f64 = f64::NAN;
        let mut i_6317: i64 = 0;
        let mut p_6318: R<S31> = <R<S31>>::u();
        let mut r_6319: f64 = f64::NAN;
        let mut q_6320: R<S32> = <R<S32>>::u();
        let mut q_3_9084: R<S32> = <R<S32>>::u();
        let mut r_3_9086: f64 = f64::NAN;
        let mut i_2_9087: i64 = 0;
        let mut i_3_9088: i64 = 0;
        let mut i_4_9089: i64 = 0;
        k_6314 = S_6313.k0_.get();
        h_6315 = (if (k_6314.el_.get() < (-0.08)) { 2 } else { (if (k_6314.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6316 = S_6313.wi_.get();
        {  let t0 = {  let t1 = (h_6315 as f64); S_6313.nh_.set(t1); t1 }; S_6313.H_.set(t0); };
        S_6313.nt_.set((1.0 + 1e-7));;
        S_6313.sh_.set((w_6316 + ((12 * h_6315) as f64)));;
        p_6318 = self.g_PL_5733.getf(S_6313.sh_.get());;
        S_6313.bg_.set(1000000000.0);;
        S_6313.A_.set(<NMap<R<S23>>>::of());;
        S_6313.C_.set(<NMap<R<S23>>>::of());;
        self.g_IDS_5728.clone().for_each(|b0_: Sym, b1_: i64| { let mut id_6321: Sym = b0_; let mut i_6322: i64 = b1_;         let mut f_6323: f64 = f64::NAN;
        let mut z_6324: Sym = Sym(0);
        let mut i_2_9090: i64 = 0;
        q_6320 = p_6318.dg(id_6321);;
        r_6319 = (if q_6320.clone().some() { q_6320._0_.get() } else { ((if ((id_6321 == Sym(81)) || (id_6321 == Sym(86))) { 160 } else { (-32) }) as f64) });;
        if (q_6320.clone().some() && q_6320._5_.get().some()) {
            r_6319 = (q_6320._5_.get()[0] + ((q_6320._5_.get()[1] - q_6320._5_.get()[0]) * (if (id_6321 == Sym(91)) { 0.06 } else { 0.34 })));;
        }
        f_6323 = (if q_6320.clone().some() { q_6320._2_.get() } else { 1.0 });
        z_6324 = (if q_6320.clone().some() { q_6320._1_.get() } else { Sym(0) });
        S_6313.A_.r().set((id_6321.0 as f64), R::new(S23 { x_: Cell::new((r_6319 + 1e-7)), pl_: JC::new({ let t3 = q_6320.clone(); if t3.some() { t3 } else { (if (r_6319 > 70.0) { self.g_OFF_R_5803.clone() } else { self.g_OFF_L_5802.clone() }) } }), md_: Cell::new(3.0), D_: Cell::new(f_6323), fs_: Cell::new((f_6323 * (1.0 - 1e-7))), go_: Cell::new(f_6323), t_: Cell::new(((1.5 + ((i_6322 as f64) * 0.3)) + 1e-7)), ds_: Cell::new(1e-7), mv_: Cell::new(0.0), wt_: Cell::new((self.g_SPEC_5771.dg(id_6321).wt_.get() + 1e-7)), jp_: Cell::new((-1.0 - 1e-7)), j0_: Cell::new(1e-7), j1_: Cell::new(1e-7), air_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), id_: Cell::new(id_6321), yo_: Cell::new(1e-7), ph_: Cell::new((0.7 + ((i_6322 as f64) * 1.9))), gw_: Cell::new(1e-7), vv_: Cell::new(1e-7), jh_: Cell::new((8.0 + 1e-7)), lift_: Cell::new(1e-7), sink_: Cell::new(1e-7), sl_: Cell::new(1e-7), gyv_: Cell::new((50.0 + 1e-7)), run_: Cell::new(false), wq_: Cell::new(1e-7), hd_: Cell::new(1e-7), hf_: Cell::new(1e-7), slp_: Cell::new(1e-7), slt_: Cell::new((1e-7 + (i_6322 as f64))), pz_: Cell::new(0.0), bl_: Cell::new(0.0), far_: Cell::new((if q_6320.clone().some() { q_6320._3_.get() } else { f64::NAN })), zf_: Cell::new((if (q_6320.clone().some() && tr(q_6320._3_.get())) { 0.72 } else { (1.0 - 1e-7) })), hx_: Cell::new(1e-7), hy_: Cell::new(0.0), hb_: Cell::new(0.0), P_: JC::new(Ta::<f64>::new(11.0)), rz_: Cell::new(f64::NAN), tk_: Cell::new(f64::NAN), tn__: Cell::new(false) }));;
        i_2_9090 = 0;;
        'l1: while (i_2_9090 < 11) {
            (S_6313.A_.r().get((id_6321.0 as f64))).P_.r().set(i_2_9090, self.g_REST_5773.get(i_2_9090));;
            i_2_9090 = i_2_9090 + 1;
        }
        if (((z_6324 == Sym(140)) || (z_6324 == Sym(141))) || ((z_6324 == Sym(142)) && re_test("[BY]", &self.st.str(id_6321)))) {
            (S_6313.A_.r().get((id_6321.0 as f64))).P_.r().seti(0, 1);;
        }
 });
        self.g_SMALL_5729.clone().for_each(|b0_: Sym, b1_: i64| { let mut n_6325: Sym = b0_;         q_3_9084 = p_6318.dg(n_6325);;
        r_3_9086 = (if q_3_9084.clone().some() { q_3_9084._0_.get() } else { ((if (n_6325 == Sym(143)) { 146 } else { 147 }) as f64) });;
        if (q_3_9084.clone().some() && q_3_9084._5_.get().some()) {
            r_3_9086 = (if (q_3_9084._5_.get()[1] > 140.0) { 88.0 } else { (q_3_9084._5_.get()[0] + (0.4 * (q_3_9084._5_.get()[1] - q_3_9084._5_.get()[0]))) });;
        }
        S_6313.C_.r().set((n_6325.0 as f64), R::new(S23 { x_: Cell::new((r_3_9086 + 1e-7)), pl_: JC::new({ let t4 = q_3_9084.clone(); if t4.some() { t4 } else { self.g_OFF_R_5803.clone() } }), md_: Cell::new(3.0), D_: Cell::new((if q_3_9084.clone().some() { q_3_9084._2_.get() } else { 1.0 })), fs_: Cell::new(((if q_3_9084.clone().some() { q_3_9084._2_.get() } else { 1.0 }) * (1.0 - 1e-7))), go_: Cell::new(1.0), t_: Cell::new((1.0 + 1e-7)), ds_: Cell::new(1e-7), mv_: Cell::new(0.0), wt_: Cell::new((0.3 + 1e-7)), jp_: Cell::new((-1.0 - 1e-7)), j0_: Cell::new(1e-7), j1_: Cell::new(1e-7), air_: Cell::new(0.0), w_: Cell::new(10.0), id_: Cell::new(Sym(0)), yo_: Cell::new(f64::NAN), ph_: Cell::new(f64::NAN), gw_: Cell::new(f64::NAN), vv_: Cell::new(f64::NAN), jh_: Cell::new(f64::NAN), lift_: Cell::new(f64::NAN), sink_: Cell::new(f64::NAN), sl_: Cell::new(f64::NAN), gyv_: Cell::new(f64::NAN), run_: Cell::new(false), wq_: Cell::new(f64::NAN), hd_: Cell::new(f64::NAN), hf_: Cell::new(f64::NAN), slp_: Cell::new(f64::NAN), slt_: Cell::new(f64::NAN), pz_: Cell::new(f64::NAN), bl_: Cell::new(f64::NAN), far_: Cell::new(f64::NAN), zf_: Cell::new(f64::NAN), hx_: Cell::new(f64::NAN), hy_: Cell::new(f64::NAN), hb_: Cell::new(f64::NAN), P_: JC::new(<Ta<f64>>::u()), rz_: Cell::new(f64::NAN), tk_: Cell::new(f64::NAN), tn__: Cell::new(false) }));;
 });
        S_6313.rd_.set(1.0);;
        {  let t5 = {  let t6 = {  let t7 = 1e-7; S_6313.dp_.set(t7); t7 }; S_6313.op_.set(t6); t6 }; S_6313.wp_.set(t5); };
        S_6313.ow_.set(R::new(S24 { t_: Cell::new(1e-7), f_: Cell::new((-1.0 - 1e-7)), x_: Cell::new(1e-7) }));;
        S_6313.flo_.set((self.g_FLOODW_5735.getf(w_6316) + 1e-7));;
        S_6313.cov_.set((self.g_COVW_5736.getf(w_6316) + 1e-7));;
        S_6313.wet_.set((self.g_WETW_5734.getf(w_6316) + 1e-7));;
        S_6313.cap_.set((self.g_CAPW_5737.getf(w_6316) + 1e-7));;
        S_6313.wd_.set((((if ((w_6316 == 4.0) || (w_6316 == 5.0)) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6313.lean_.set(1e-7);;
        S_6313.fl_.set(1e-7);;
        S_6313.lit_.set(1e-7);;
        S_6313.ltng_.set(0.0);;
        S_6313.fog_.set((((if (w_6316 == 7.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6313.ice_.set(((if (w_6316 == 10.0) { 1.0 } else { (if (w_6316 == 3.0) { 0.35 } else { 0.0 }) }) + 1e-7));;
        S_6313.rnf_.set(((if (w_6316 == 2.0) { 0.55 } else { (if ((w_6316 == 8.0) || (w_6316 == 4.0)) { 1.0 } else { (if (w_6316 == 10.0) { 0.22 } else { 0.0 }) }) }) + 1e-7));;
        S_6313.snf_.set(((if (w_6316 == 3.0) { 1.0 } else { (if (w_6316 == 10.0) { 0.3 } else { 0.0 }) }) + 1e-7));;
        S_6313.hlf_.set((((if (w_6316 == 9.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6313.lfn_.set((self.g_LEAFN_5738.getf(w_6316) + 1e-7));;
        S_6313.hurry_.set(0.0);;
        S_6313.rn_.set(Arr::<R<S26>>::of(vec![]));;
        S_6313.sf_.set(Arr::<R<S27>>::of(vec![]));;
        S_6313.hl_.set(Arr::<R<S28>>::of(vec![]));;
        S_6313.lf_.set(Arr::<R<S25>>::of(vec![]));;
        S_6313.tr_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6313.gu_.set(1e-7);;
        i_6317 = 0;;
        'l2: while (i_6317 < 120) {
            let _ = S_6313.rn_.get().push({ let t8: f64 = self.f_rR_135_0((-20), 140); let t9: f64 = self.f_rR_135_0((-6), 64); let t10: bool = false; let t11: f64 = ((i_6317 % 3) as f64); let t12: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S26 { x_: Cell::new(t8), y_: Cell::new(t9), on_: Cell::new(t10), d_: Cell::new(t11), s_: Cell::new(t12) }) });
            i_6317 = i_6317 + 1;
        }
        i_2_9087 = 0;;
        'l3: while (i_2_9087 < 70) {
            let _ = S_6313.sf_.get().push({ let t13: f64 = self.f_rR_135_0((-6), 134); let t14: f64 = self.f_rR_135_0((-4), 62); let t15: bool = ((i_2_9087 as f64) < (70.0 * S_6313.snf_.get())); let t16: f64 = self.f_rU_134(); let t17: f64 = self.f_rR_135_0(0, 6); R::new(S27 { x_: Cell::new(t13), y_: Cell::new(t14), on_: Cell::new(t15), d_: Cell::new(t16), ph_: Cell::new(t17) }) });
            i_2_9087 = i_2_9087 + 1;
        }
        i_3_9088 = 0;;
        'l4: while (i_3_9088 < 26) {
            let _ = S_6313.hl_.get().push({ let t18: f64 = self.f_rR_135_0(8, 122); let t19: f64 = self.f_rR_135_0((-60), 40); let t20: f64 = 70.1; let t21: f64 = 1.1; let t22: f64 = 0.0; let t23: bool = (w_6316 == 9.0); let t24: f64 = 50.1; R::new(S28 { x_: Cell::new(t18), y_: Cell::new(t19), v_: Cell::new(t20), vx_: Cell::new(t21), b_: Cell::new(t22), on_: Cell::new(t23), g_: Cell::new(t24) }) });
            i_3_9088 = i_3_9088 + 1;
        }
        i_4_9089 = 0;;
        'l5: while (i_4_9089 < 34) {
            let _ = S_6313.lf_.get().push({ let t25: f64 = self.f_rR_135_0(0, 128); let t26: f64 = self.f_rR_135_0(8, 56); let t27: f64 = self.f_rR_135_0(0, 6); let t28: bool = ((i_4_9089 as f64) < S_6313.lfn_.get()); let t29: f64 = ((i_4_9089 % 4) as f64); let t30: f64 = self.f_rR_135_1(0.7, 1.3); let t31: f64 = 1e-7; R::new(S25 { x_: Cell::new(t25), y_: Cell::new(t26), ph_: Cell::new(t27), on_: Cell::new(t28), c_: Cell::new(t29), v_: Cell::new(t30), r_: Cell::new(t31) }) });
            i_4_9089 = i_4_9089 + 1;
        }
        if (w_6316 == 3.0) {
            (self.g_IDS_5728.concat(&self.g_SMALL_5729)).for_each(|b0_: Sym, b1_: i64| { let mut n_6326: Sym = b0_;         let mut a_6327: R<S23> = <R<S23>>::u();
        let mut x_6328: i64 = 0;
        a_6327 = { let t32 = S_6313.A_.r().get((n_6326.0 as f64)); if t32.some() { t32 } else { S_6313.C_.r().get((n_6326.0 as f64)) } };
        if ((a_6327.x_.get() < 0.0) || (a_6327.x_.get() > 128.0)) {
            return;
        }
        x_6328 = (if (a_6327.x_.get() < 71.0) { 8 } else { 122 });;
        'l6: while (m::abs(((x_6328 as f64) - a_6327.x_.get())) > 6.0) {
            let _ = S_6313.tr_.get().push(Arr::<f64>::of(vec![(x_6328 as f64), (((i64f(m::round(self.f_gyat_981_0(x_6328))) + 2) + (i64f(m::round(((x_6328 as f64) / 5.0))) % 2)) as f64), ((if (S_6313.A_.r().get((n_6326.0 as f64))).some() { 2 } else { 1 }) as f64), (1.0 + 1e-7)]));
            x_6328 = (x_6328 + (if (a_6327.x_.get() < 71.0) { 5 } else { (-5) }));;
        }
 });
        }
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6746: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6747: Arr<f64> = <Arr<f64>>::u();
        a_2_6746 = self.f_C_1(&a_324);;
        b_2_6747 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6746.get(0) + ((b_2_6747.get(0) - a_2_6746.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6746.get(1) + ((b_2_6747.get(1) - a_2_6746.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6746.get(2) + ((b_2_6747.get(2) - a_2_6746.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S35>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S36> = <R<S36>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8131: i64 = 0;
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
        j_3_8131 = 0;;
        'l3: while (j_3_8131 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8131; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8131 = j_3_8131 + 1;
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

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_6748: Arr<f64> = <Arr<f64>>::u();
        c_2_6748 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_2(i64f(m::round((c_2_6748.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6748.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6748.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_pI_615_1(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8121: i64 = 0;
        let mut i_3_8124: i64 = 0;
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
                y_2_8121 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8121 >= 0) {
                    i_3_8124 = self.f_pI_615_1(x_4257, y_2_8121);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8124))) {
                        self.g_B_4029.r().set(i_3_8124, m_4256);;
                    }
                    y_2_8121 = y_2_8121 - 1;
                }
            }
            x_4257 = x_4257 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(x_4269 + 2.0), y_4270]), Arr::<f64>::of(vec![(x_4269 + 9.0), y_4270]), Arr::<f64>::of(vec![(x_4269 + 5.0), (y_4270 + 11.0)]), Arr::<f64>::of(vec![(x_4269 + 10.0), (y_4270 + 11.0)]), Arr::<f64>::of(vec![(x_4269 - 3.0), (y_4270 + 31.0)]), Arr::<f64>::of(vec![(x_4269 + 1.0), (y_4270 + 17.0)]), Arr::<f64>::of(vec![(x_4269 - 4.0), (y_4270 + 17.0)])]), m_4271);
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(144), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[69].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[70].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150_1(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[71].get(), 1);
        }
    }

    fn f_anon_1021(&self, o5__6377: &R<S40>) -> Arr<Sym> {
        let mut l5__6378: Arr<Sym> = <Arr<Sym>>::u();
        let mut q5__6379: Sym = Sym(0);
        l5__6378 = Arr::<Sym>::of(vec![]);
        let t0 = o5__6377.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175)]) {
            let on_ = match k_ { Sym(145) => !t0.Tc_.get().is_nan(), Sym(146) => !t0.Td_.get().is_nan(), Sym(147) => !t0.Tl_.get().is_nan(), Sym(148) => !t0.Ta_.get().is_nan(), Sym(149) => !t0.Dc_.get().is_nan(), Sym(150) => !t0.Dd_.get().is_nan(), Sym(151) => !t0.Dl_.get().is_nan(), Sym(152) => !t0.Bc_.get().is_nan(), Sym(153) => !t0.Bd_.get().is_nan(), Sym(154) => !t0.Bl_.get().is_nan(), Sym(155) => !t0.Yc_.get().is_nan(), Sym(156) => !t0.Yd_.get().is_nan(), Sym(157) => !t0.Yl_.get().is_nan(), Sym(158) => !t0.Oc_.get().is_nan(), Sym(159) => !t0.Od_.get().is_nan(), Sym(160) => !t0.Ol_.get().is_nan(), Sym(161) => !t0.ey_.get().is_nan(), Sym(162) => !t0.no_.get().is_nan(), Sym(163) => !t0.Fc_.get().is_nan(), Sym(164) => !t0.Fl_.get().is_nan(), Sym(165) => !t0.Fd_.get().is_nan(), Sym(166) => !t0.Gc_.get().is_nan(), Sym(167) => !t0.Gd_.get().is_nan(), Sym(168) => !t0.Gl_.get().is_nan(), Sym(169) => !t0.Hc_.get().is_nan(), Sym(170) => !t0.Hd_.get().is_nan(), Sym(171) => !t0.Hl_.get().is_nan(), Sym(172) => !t0.Wc_.get().is_nan(), Sym(173) => !t0.Wd_.get().is_nan(), Sym(174) => !t0.Wl_.get().is_nan(), Sym(175) => !t0.Wy_.get().is_nan(), _ => false };
            if !on_ { continue; }
            q5__6379 = k_;
                let _ = l5__6378.push(q5__6379);
        }
        return l5__6378.clone();
    }

    fn f_HOUR_1016(&self, S_6343: &R<S8>, el_6344: f64, dt_6345: f64) {
        let mut h_6346: i64 = 0;
        h_6346 = (if (el_6344 < (-0.08)) { 2 } else { (if (el_6344 < 0.42) { 1 } else { 0 }) });
        if ((h_6346 as f64) != S_6343.nh_.get()) {
            S_6343.nh_.set((h_6346 as f64));;
            S_6343.nt_.set(0.0);;
        }
        {  let t0 = S_6343.nt_.get(); let t1 = (t0 + dt_6345); S_6343.nt_.set(t1);  };
        if (S_6343.nt_.get() > 0.8) {
            S_6343.H_.set((h_6346 as f64));;
        }
    }

    fn f_MD__971(&self, id_5972: Sym, M_5973: &R<S29>) -> R<S42> {
        return { let t0: f64 = M_5973.dg(self.st.cat(id_5972, Sym(101))); let t1: f64 = M_5973.dg(self.st.cat(id_5972, Sym(102))); let t2: f64 = M_5973.dg(self.st.cat(id_5972, Sym(110))); let t3: f64 = M_5973.d[0].get(); let t4: f64 = M_5973.d[1].get(); let t5: f64 = M_5973.d[1].get(); let t6: f64 = M_5973.d[2].get(); R::new(S42 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6)], x: Default::default() }) };
    }

    fn f_TB_1017(&self, t_6347: &Arr<f64>, S_6348: &R<S8>) -> f64 {
        let mut i_6349: i64 = 0;
        let mut s_6350: f64 = f64::NAN;
        s_6350 = 1e-7;
        i_6349 = 0;;
        'l1: while (i_6349 < 12) {
            s_6350 = (s_6350 + (t_6347.get(i_6349) * S_6348.W_.r().get(i_6349)));;
            i_6349 = i_6349 + 1;
        }
        return s_6350;
    }

    fn f_ap_983_0(&self, v_6101: f64, t_6102: f64, d_6103: f64) -> f64 {
        return (if (v_6101 < t_6102) { m::min(t_6102, (v_6101 + d_6103)) } else { m::max(t_6102, (v_6101 - d_6103)) });
    }

    fn f_ap_983_1(&self, v_6101: f64, t_6102: i64, d_6103: f64) -> f64 {
        return (if (v_6101 < (t_6102 as f64)) { m::min((t_6102 as f64), (v_6101 + d_6103)) } else { m::max((t_6102 as f64), (v_6101 - d_6103)) });
    }

    fn f_samePl_987(&self, a_6130: &R<S32>, b_6131: &R<S32>) -> bool {
        return ((((a_6130._1_.get() == b_6131._1_.get()) && same(a_6130._2_.get(), b_6131._2_.get())) && ({ let t0 = a_6130._3_.get(); if tr(t0) { t0 } else { 0.0 } } == { let t1 = b_6131._3_.get(); if tr(t1) { t1 } else { 0.0 } })) && (if a_6130._5_.get().some() { ((!!b_6131._5_.get().some() && same(a_6130._5_.get()[0], b_6131._5_.get()[0])) && same(a_6130._5_.get()[1], b_6131._5_.get()[1])) } else { (!b_6131._5_.get().some() && same(a_6130._0_.get(), b_6131._0_.get())) }));
    }

    fn f_EDGES_984(&self, S_6104: &R<S8>, a_6105: &R<S23>) -> [f64; 2] {
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let l_g_WFR_5749 = self.g_WFR_5749.sl();
        let mut y_6106: i64 = 0;
        y_6106 = i64f(m::round(self.f_clamp_2_0((57.0 + a_6105.yo_.get()), 44, 63)));
        return [((l_g_WC_5746.get(y_6106) - (l_g_WH_5747.get(y_6106) * (1.0 + (0.35 * S_6104.flo_.get())))) - (l_g_WFL_5748.get(y_6106) * S_6104.flo_.get())), ((l_g_WC_5746.get(y_6106) + (l_g_WH_5747.get(y_6106) * (1.0 + (0.35 * S_6104.flo_.get())))) + (l_g_WFR_5749.get(y_6106) * S_6104.flo_.get()))];
    }

    fn f_gyat_981_1(&self, x_6087: f64) -> f64 {
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let mut i_6088: f64 = f64::NAN;
        let mut j_6089: i64 = 0;
        i_6088 = (x_6087 + 36.0);
        if (i_6088 < 0.0) {
            i_6088 = 0.0;;
        }
        if (i_6088 > 198.0) {
            i_6088 = 198.0;;
        }
        j_6089 = i64f(m::floor(i_6088));;
        return (l_g_GYT_5750.get(j_6089) + ((l_g_GYT_5750.get((j_6089 + 1)) - l_g_GYT_5750.get(j_6089)) * (i_6088 - (j_6089 as f64))));
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_POSE_982(&self, a_6090: &R<S23>, S_6091: &R<S8>, k_6092: &R<S12>) {
        let mut t_6093: f64 = f64::NAN;
        let mut s_6094: f64 = f64::NAN;
        let mut w_6095: f64 = f64::NAN;
        let mut i_6096: i64 = 0;
        let mut q_6097: f64 = f64::NAN;
        let mut act_6098: Sym = Sym(0);
        let mut fr_6099: f64 = f64::NAN;
        let mut V_6100: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_8940: i64 = 0;
        let mut q_3_8942: f64 = f64::NAN;
        let mut q_4_8943: f64 = f64::NAN;
        let mut q_5_8944: f64 = f64::NAN;
        let mut q_6_8945: f64 = f64::NAN;
        let mut w_3_8947: i64 = 0;
        let mut w_4_8948: i64 = 0;
        let mut w_5_8949: f64 = f64::NAN;
        let mut w_6_8950: bool = false;
        let mut w_7_8951: f64 = f64::NAN;
        let mut w_8_8952: i64 = 0;
        t_6093 = a_6090.t_.get();
        s_6094 = m::sin(((t_6093 * 0.9) + a_6090.ph_.get()));
        act_6098 = (if (a_6090.md_.get() == 3.0) { a_6090.pl_.r()._1_.get() } else { (if (a_6090.md_.get() == 1.0) { Sym(184) } else { Sym(185) }) });
        fr_6099 = m::sin(((S_6091.T_.get() * 0.37) + (a_6090.ph_.get() * 2.1)));
        V_6100 = self.g_TG_5796.clone();
        i_6096 = 0;;
        'l1: while (i_6096 < 11) {
            V_6100.set(i_6096, self.g_REST_5773.get(i_6096));;
            i_6096 = i_6096 + 1;
        }
        V_6100.seti(10, (if (m::sin(((S_6091.T_.get() * 1.7) + a_6090.ph_.get())) > 0.6) { 1 } else { 0 }));;
        'l2: {
            let t0 = act_6098;
            let t1 = if t0 == Sym(185) { 0 } else if t0 == Sym(184) { 1 } else if t0 == Sym(186) { 2 } else if t0 == Sym(187) { 3 } else if t0 == Sym(188) { 4 } else if t0 == Sym(189) { 5 } else if t0 == Sym(190) { 6 } else if t0 == Sym(191) { 7 } else if t0 == Sym(192) { 8 } else if t0 == Sym(193) { 9 } else if t0 == Sym(194) { 10 } else if t0 == Sym(195) { 11 } else if t0 == Sym(196) { 12 } else if t0 == Sym(197) { 13 } else if t0 == Sym(198) { 14 } else if t0 == Sym(140) { 15 } else if t0 == Sym(141) { 16 } else if t0 == Sym(199) { 17 } else if t0 == Sym(142) { 18 } else if t0 == Sym(200) { 19 } else if t0 == Sym(201) { 20 } else if t0 == Sym(182) { 21 } else if t0 == Sym(181) { 22 } else if t0 == Sym(180) { 23 } else if t0 == Sym(183) { 24 } else if t0 == Sym(177) { 25 } else if t0 == Sym(202) { 26 } else if t0 == Sym(178) { 27 } else if t0 == Sym(179) { 28 } else { 29 };
            if t1 <= 0 {
                V_6100.set(2, (if a_6090.run_.get() { 0.62 } else { 0.86 }));;
                V_6100.set(4, 0.1);;
                V_6100.set(6, (if a_6090.run_.get() { 0.2 } else { 0.8 }));;
                break 'l2;
            }
            if t1 <= 1 {
                V_6100.seti(2, 1);;
                break 'l2;
            }
            if t1 <= 2 {
            }
            if t1 <= 3 {
                V_6100.set(2, 1.3);;
                V_6100.seti(4, 0);;
                V_6100.seti(5, (if (fr_6099 > 0.45) { 1 } else { 0 }));;
                break 'l2;
            }
            if t1 <= 4 {
                V_6100.set(2, 1.1);;
                V_6100.seti(5, (if (fr_6099 > 0.6) { 1 } else { 0 }));;
                break 'l2;
            }
            if t1 <= 5 {
                V_6100.set(2, 1.32);;
                V_6100.set(4, (-0.05));;
                V_6100.seti(5, (if (fr_6099 > 0.7) { 1 } else { 0 }));;
                V_6100.set(10, (if (m::sin(((S_6091.T_.get() * 1.3) + a_6090.ph_.get())) > 0.0) { 1.0 } else { (-0.6) }));;
                break 'l2;
            }
            if t1 <= 6 {
                V_6100.set(2, 1.3);;
                V_6100.set(4, (-0.3));;
                V_6100.seti(6, 1);;
                break 'l2;
            }
            if t1 <= 7 {
                V_6100.set(2, 0.95);;
                V_6100.seti(4, 0);;
                V_6100.set(6, (-0.1));;
                V_6100.set(1, (-0.03));;
                V_6100.set(7, 0.2);;
                break 'l2;
            }
            if t1 <= 8 {
                q_6097 = ((t_6093 + 2.5) % 9.0);;
                w_6095 = (self.f_smooth01_150_1(q_6097, 1.5, 2.6) * (1.0 - self.f_smooth01_150_1(q_6097, 5.6, 6.6)));;
                V_6100.set(2, (1.25 - (0.4 * w_6095)));;
                V_6100.set(4, ((-0.1) - (0.4 * w_6095)));;
                V_6100.set(6, (1.0 - (0.8 * w_6095)));;
                V_6100.set(3, (1.0 + (0.12 * w_6095)));;
                break 'l2;
            }
            if t1 <= 9 {
                q_3_8942 = (((t_6093 * 1.0) + a_6090.ph_.get()) % 11.0);;
                w_3_8947 = (if (q_3_8942 < 8.0) { 1 } else { 0 });;
                V_6100.set(2, (if (w_3_8947 != 0) { ((-1.02) + (0.05 * m::sin((t_6093 * 3.0)))) } else { 1.15 }));;
                V_6100.set(4, (if (w_3_8947 != 0) { 1.3 } else { 0.1 }));;
                V_6100.set(3, (if (w_3_8947 != 0) { 1.1 } else { 1.0 }));;
                V_6100.set(1, (if (w_3_8947 != 0) { (-0.06) } else { 0.0 }));;
                V_6100.set(7, (if (w_3_8947 != 0) { 0.4 } else { 0.0 }));;
                break 'l2;
            }
            if t1 <= 10 {
            }
            if t1 <= 11 {
                q_4_8943 = ((t_6093 + ((if (act_6098 == Sym(194)) { 0 } else { 1 }) as f64)) % 13.0);;
                w_4_8948 = (if (q_4_8943 < 9.5) { 1 } else { 0 });;
                V_6100.set(2, (if (w_4_8948 != 0) { ((-0.86) + (0.03 * m::sin((t_6093 * 4.0)))) } else { 1.12 }));;
                V_6100.set(4, (if (w_4_8948 != 0) { 1.2 } else { 0.05 }));;
                V_6100.set(3, (if (w_4_8948 != 0) { 1.28 } else { 1.0 }));;
                V_6100.set(1, (if (w_4_8948 != 0) { (-0.12) } else { 0.0 }));;
                V_6100.set(7, (if (w_4_8948 != 0) { 0.9 } else { 0.0 }));;
                break 'l2;
            }
            if t1 <= 12 {
                w_5_8949 = m::max(0.0, m::sin((t_6093 * 0.9)));;
                V_6100.set(2, (((-0.86) + (0.2 * w_5_8949)) + (0.03 * m::sin((t_6093 * 4.0)))));;
                V_6100.set(4, 1.2);;
                V_6100.set(3, (1.28 - (0.1 * w_5_8949)));;
                V_6100.set(1, (-0.12));;
                V_6100.set(7, 0.9);;
                break 'l2;
            }
            if t1 <= 13 {
                w_6_8950 = (m::sin((t_6093 * 0.5)) > (-0.6));;
                V_6100.set(2, (if w_6_8950 { (0.12 + (0.12 * m::sin((t_6093 * 2.6)))) } else { 1.0 }));;
                V_6100.set(4, (if w_6_8950 { 0.7 } else { 0.1 }));;
                V_6100.set(6, 0.5);;
                break 'l2;
            }
            if t1 <= 14 {
                V_6100.set(2, (0.86 + (0.06 * m::sin((t_6093 * 2.6)))));;
                V_6100.seti(4, 0);;
                V_6100.set(6, 0.4);;
                break 'l2;
            }
            if t1 <= 15 {
                V_6100.seti(0, 1);;
                V_6100.set(2, (1.15 + (0.04 * s_6094)));;
                V_6100.set(4, 0.1);;
                V_6100.seti(5, (if (fr_6099 > 0.5) { 1 } else { 0 }));;
                break 'l2;
            }
            if t1 <= 16 {
                V_6100.seti(0, 1);;
                V_6100.set(2, (0.62 + (0.03 * s_6094)));;
                V_6100.set(4, 0.78);;
                V_6100.set(3, 0.95);;
                V_6100.set(6, 0.35);;
                V_6100.seti(10, 0);;
                break 'l2;
            }
            if t1 <= 17 {
                V_6100.set(2, (0.55 + (0.03 * s_6094)));;
                V_6100.set(4, 0.5);;
                V_6100.set(6, (-0.2));;
                V_6100.set(7, 0.5);;
                break 'l2;
            }
            if t1 <= 18 {
                V_6100.seti(0, (if ((a_6090.id_.get() == Sym(68)) || (a_6090.id_.get() == Sym(91))) { 1 } else { 0 }));;
                V_6100.set(2, 0.6);;
                V_6100.set(4, 0.15);;
                V_6100.set(6, (-0.2));;
                V_6100.set(7, 0.8);;
                break 'l2;
            }
            if t1 <= 19 {
                q_5_8944 = ((t_6093 + 3.0) % 6.0);;
                w_7_8951 = (self.f_smooth01_150_3(q_5_8944, 2, 2.4) * (1.0 - self.f_smooth01_150_1(q_5_8944, 3.8, 4.3)));;
                V_6100.set(2, (1.05 - (0.25 * w_7_8951)));;
                V_6100.set(4, (0.1 + (0.3 * w_7_8951)));;
                V_6100.set(6, (if tr(w_7_8951) { (m::sin((t_6093 * 13.0)) * 0.6) } else { 0.4 }));;
                V_6100.seti(9, 0);;
                V_6100.seti(5, (if ((w_7_8951 > 0.3) && (m::sin((t_6093 * 9.0)) > 0.0)) { 1 } else { 0 }));;
                if (w_7_8951 > 0.3) {
                    V_6100.seti(5, 0);;
                }
                {  let t2 = V_6100.get(2); let t3 = (t2 + ((0.16 * w_7_8951) * m::sin((t_6093 * 12.0)))); V_6100.set(2, t3);  };
                break 'l2;
            }
            if t1 <= 20 {
                q_6_8945 = (t_6093 % 9.0);;
                w_8_8952 = (if (q_6_8945 < 3.4) { 1 } else { 0 });;
                i_2_8940 = (if ((q_6_8945 >= 3.4) && (q_6_8945 < 7.6)) { 1 } else { 0 });;
                V_6100.seti(8, w_8_8952);;
                V_6100.set(2, (if (i_2_8940 != 0) { (-1.0 + (0.05 * m::sin((t_6093 * 3.0)))) } else { (if (w_8_8952 != 0) { 0.35 } else { 1.15 }) }));;
                V_6100.set(4, (if (i_2_8940 != 0) { 1.3 } else { (if (w_8_8952 != 0) { 0.7 } else { 0.05 }) }));;
                V_6100.set(3, (if (i_2_8940 != 0) { 1.08 } else { 1.0 }));;
                V_6100.set(7, (if (i_2_8940 != 0) { 0.4 } else { 0.0 }));;
                V_6100.set(1, (if (i_2_8940 != 0) { (-0.05) } else { 0.0 }));;
                break 'l2;
            }
            if t1 <= 21 {
            }
            if t1 <= 22 {
            }
            if t1 <= 23 {
            }
            if t1 <= 24 {
            }
            if t1 <= 25 {
            }
            if t1 <= 26 {
            }
            if t1 <= 27 {
            }
            if t1 <= 28 {
                V_6100.set(2, 0.95);;
                V_6100.seti(4, 0);;
                V_6100.set(6, 0.8);;
                if (act_6098 == Sym(177)) {
                    V_6100.set(2, 0.36);;
                    V_6100.set(6, 0.2);;
                }
                if ((act_6098 == Sym(183)) && (a_6090.slp_.get() > 0.0)) {
                    V_6100.set(1, ((-0.3) * a_6090.slp_.get()));;
                    V_6100.set(7, (1.6 * a_6090.slp_.get()));;
                    V_6100.set(2, 1.3);;
                    V_6100.seti(6, 0);;
                }
                if ((act_6098 == Sym(179)) && (a_6090.pz_.get() > 0.0)) {
                    V_6100.set(2, 1.35);;
                    V_6100.set(4, (-0.3));;
                }
                if ((act_6098 == Sym(180)) && (a_6090.pz_.get() > 0.0)) {
                    V_6100.set(4, (-0.3));;
                }
                break 'l2;
            }
        }
        if (((S_6091.fl_.get() > 0.2) && (S_6091.lit_.get() > 0.5)) && (act_6098 != Sym(141))) {
            V_6100.seti(6, 1);;
        }
    }

    fn f_STEP__985(&self, a_6107: &R<S23>, S_6108: &R<S8>, k_6109: &R<S12>) {
        let l_g_TG_5796 = self.g_TG_5796.sl();
        let mut dt_6110: f64 = f64::NAN;
        let mut want_6111: R<S32> = <R<S32>>::u();
        let mut r_6112: f64 = f64::NAN;
        let mut tx_6113: f64 = f64::NAN;
        let mut d_6114: f64 = f64::NAN;
        let mut v_6115: f64 = f64::NAN;
        let mut i_6116: i64 = 0;
        let mut b_6117: R<S23> = <R<S23>>::u();
        let mut e_6118: i64 = 0;
        let mut s_6119: R<S34> = <R<S34>>::u();
        let mut L_6120: [f64; 2] = <[f64; 2]>::u();
        let mut J_6121: [f64; 2] = <[f64; 2]>::u();
        let mut act_6122: Sym = Sym(0);
        let mut hold_6123: i64 = 0;
        let mut q_6124: f64 = f64::NAN;
        let mut sm_6125: bool = false;
        let mut wl_6126: f64 = f64::NAN;
        let mut q_2_8953: i64 = 0;
        let mut q_4_8955: f64 = f64::NAN;
        let mut q_5_8956: f64 = f64::NAN;
        let mut q_6_8957: f64 = f64::NAN;
        let mut q_7_8958: f64 = f64::NAN;
        let mut q_8_8959: f64 = f64::NAN;
        let mut q_9_8960: f64 = f64::NAN;
        let mut q_10_8961: i64 = 0;
        let mut q_11_8962: f64 = f64::NAN;
        let mut b_3_8964: R<S23> = <R<S23>>::u();
        let mut b_4_8965: f64 = f64::NAN;
        let mut b_5_8966: [f64; 2] = <[f64; 2]>::u();
        let mut e_3_8968: bool = false;
        let mut e_4_8969: bool = false;
        let mut e_5_8970: f64 = f64::NAN;
        let mut e_6_8971: f64 = f64::NAN;
        let mut d_3_8973: f64 = f64::NAN;
        let mut i_3_8975: i64 = 0;
        dt_6110 = k_6109.dt_.get();
        want_6111 = { let t0 = self.g_PL_5733.atf(S_6108.sh_.get()).dg(a_6107.id_.get()); if t0.some() { t0 } else { (if (a_6107.x_.get() < 71.0) { self.g_OFF_L_5802.clone() } else { self.g_OFF_R_5803.clone() }) } };
        s_6119 = self.g_SPEC_5771.dg(a_6107.id_.get());
        hold_6123 = 0;
        sm_6125 = (s_6119.z_.get() < 0.8);
        if (((a_6107.id_.get() == Sym(86)) && !same(want_6111._3_.get(), a_6107.far_.get())) && !((a_6107.x_.get() < -24.0) || (a_6107.x_.get() > 152.0))) {
            want_6111 = R::new(S32 { _0_: Cell::new(((if (a_6107.x_.get() < 70.0) { (-34) } else { 162 }) as f64)), _1_: Cell::new(Sym(176)), _2_: Cell::new(((if (a_6107.x_.get() < 70.0) { (-1) } else { 1 }) as f64)), _3_: Cell::new(a_6107.far_.get()), _5_: Cell::new(<[f64; 2]>::u()), _4_: Cell::new(f64::NAN) });;
        } else {
            if ((a_6107.id_.get() == Sym(86)) && !same(want_6111._3_.get(), a_6107.far_.get())) {
                a_6107.far_.set(want_6111._3_.get());;
                a_6107.zf_.set((if tr(a_6107.far_.get()) { 0.72 } else { 1.0 }));;
                a_6107.x_.set(((if (want_6111._0_.get() > 64.0) { 158 } else { (-30) }) as f64));;
            }
        }
        if (((a_6107.x_.get() < -24.0) || (a_6107.x_.get() > 152.0)) && (want_6111._1_.get() != Sym(176))) {
            q_6124 = (if want_6111._5_.get().some() { want_6111._5_.get()[0] } else { want_6111._0_.get() });;
            q_2_8953 = (if (q_6124 > 71.0) { 158 } else { (-30) });;
            if (m::abs((a_6107.x_.get() - (q_2_8953 as f64))) > 60.0) {
                a_6107.x_.set((q_2_8953 as f64));;
            }
        }
        if (!(want_6111.clone().same(&a_6107.pl_.get())) && !self.f_samePl_987(&want_6111, &a_6107.pl_.get())) {
            {  let t1 = a_6107.wt_.get(); let t2 = (t1 - dt_6110); a_6107.wt_.set(t2);  };
            if (a_6107.wt_.get() <= 0.0) {
                a_6107.pl_.set(want_6111.clone());;
                a_6107.md_.set(((if (a_6107.md_.get() == 2.0) { 2 } else { 1 }) as f64));;
                a_6107.wt_.set({ let t3 = s_6119.wt_.get(); if tr(t3) { t3 } else { 0.3 } });;
                a_6107.pz_.set(0.0);;
                a_6107.slp_.set(0.0);;
            }
        } else {
            a_6107.pl_.set(want_6111.clone());;
        }
        r_6112 = a_6107.pl_.r()._0_.get();;
        act_6122 = a_6107.pl_.r()._1_.get();;
        {  let t4 = a_6107.t_.get(); let t5 = (t4 + dt_6110); a_6107.t_.set(t5);  };
        a_6107.bl_.set(((if ((m::sin(((S_6108.T_.get() * 0.8) + (a_6107.ph_.get() * 3.0))) > 0.965) || ((a_6107.md_.get() == 3.0) && (act_6122 == Sym(141)))) { 1 } else { 0 }) as f64));;
        a_6107.mv_.set(0.0);;
        L_6120 = (if (a_6107.pl_.r()._5_.get()).some() { [a_6107.pl_.r()._5_.get()[0], a_6107.pl_.r()._5_.get()[1]] } else { [r_6112, r_6112] });;
        if (((a_6107.md_.get() == 1.0) && (a_6107.P_.r().get(0) < 0.12)) && (a_6107.jp_.get() < 0.0)) {
            a_6107.md_.set(2.0);;
        }
        if (a_6107.md_.get() == 2.0) {
            tx_6113 = self.f_clamp_2_1(a_6107.x_.get(), L_6120[0], L_6120[1]);;
            if ((m::abs((tx_6113 - a_6107.x_.get())) < 0.3) && (a_6107.jp_.get() < 0.0)) {
                a_6107.md_.set(3.0);;
                a_6107.t_.set(0.0);;
                tx_6113 = f64::NAN;;
                a_6107.go_.set(a_6107.pl_.r()._2_.get());;
            }
            v_6115 = s_6119.sp_.get();;
            if tr(S_6108.hurry_.get()) {
                v_6115 = (v_6115 * 1.35);;
            }
        }
        if ((a_6107.md_.get() == 1.0) && (a_6107.jp_.get() >= 0.0)) {
            tx_6113 = a_6107.j1_.get();;
        }
        if (a_6107.md_.get() == 3.0) {
            if (a_6107.pl_.r()._5_.get()).some() {
                v_6115 = ((if (act_6122 == Sym(177)) { 27 } else { (if (act_6122 == Sym(178)) { 26 } else { (if (act_6122 == Sym(179)) { 20 } else { (if (act_6122 == Sym(180)) { 7 } else { (if (act_6122 == Sym(181)) { 9 } else { (if (act_6122 == Sym(182)) { 6 } else { 9 }) }) }) }) }) }) as f64);;
                if (act_6122 == Sym(183)) {
                    {  let t6 = a_6107.slt_.get(); let t7 = (t6 + dt_6110); a_6107.slt_.set(t7);  };
                    q_4_8955 = (a_6107.slt_.get() % 4.4);;
                    {  let t8 = (self.f_smooth01_150_1(q_4_8955, 1.6, 1.9) * (1.0 - self.f_smooth01_150_1(q_4_8955, 2.9, 3.5))); a_6107.slp_.set(t8); };
                    if ((q_4_8955 > 2.0) && (q_4_8955 < 3.6)) {
                        v_6115 = 0.0;;
                    } else {
                        if ((q_4_8955 > 1.5) && (q_4_8955 <= 2.0)) {
                            v_6115 = 12.0;;
                        }
                    }
                }
                if ((act_6122 == Sym(179)) || (act_6122 == Sym(180))) {
                    {  let t9 = a_6107.slt_.get(); let t10 = (t9 + dt_6110); a_6107.slt_.set(t10);  };
                    q_5_8956 = (a_6107.slt_.get() % 3.6);;
                    a_6107.pz_.set(((if (q_5_8956 > 2.2) { 1 } else { 0 }) as f64));;
                    if tr(a_6107.pz_.get()) {
                        v_6115 = 0.0;;
                    }
                }
                if (act_6122 == Sym(177)) {
                    b_6117 = S_6108.A_.r().get(((if (a_6107.id_.get() == Sym(91)) { Sym(68) } else { Sym(91) }).0 as f64));;
                    if ((b_6117.md_.get() == 3.0) && (b_6117.pl_.r()._1_.get() == Sym(177))) {
                        a_6107.go_.set(S_6108.rd_.get());;
                        q_6_8957 = ((b_6117.x_.get() - a_6107.x_.get()) * a_6107.go_.get());;
                        if ((((a_6107.x_.get() * a_6107.go_.get()) >= ((if (a_6107.go_.get() > 0.0) { L_6120[1] } else { (-(L_6120[0])) }) - 0.2)) && (a_6107.jp_.get() < 0.0)) && (b_6117.jp_.get() < 0.0)) {
                            S_6108.rd_.set((-a_6107.go_.get()));;
                            a_6107.go_.set(S_6108.rd_.get());;
                            a_6107.wq_.set(0.4);;
                        } else {
                            e_6118 = (if (a_6107.go_.get() > 0.0) { 37 } else { 46 });;
                            if ((q_6_8957 > 0.0) && (q_6_8957 < ((e_6118 - 2) as f64))) {
                                v_6115 = 18.0;;
                            } else {
                                if ((q_6_8957 > ((e_6118 + 2) as f64)) || ((q_6_8957 <= 0.0) && (q_6_8957 > (((-e_6118) + 2) as f64)))) {
                                    v_6115 = 33.0;;
                                }
                            }
                        }
                    } else {
                        v_6115 = 14.0;;
                        if (a_6107.x_.get() >= (L_6120[1] - 0.2)) {
                            a_6107.go_.set(-1.0);;
                        }
                        if (a_6107.x_.get() <= (L_6120[0] + 0.2)) {
                            a_6107.go_.set(1.0);;
                        }
                        S_6108.rd_.set(a_6107.go_.get());;
                    }
                } else {
                    if (a_6107.x_.get() >= (L_6120[1] - 0.2)) {
                        if (a_6107.go_.get() > 0.0) {
                            a_6107.wq_.set(0.9);;
                        }
                        a_6107.go_.set(-1.0);;
                    }
                    if (a_6107.x_.get() <= (L_6120[0] + 0.2)) {
                        if (a_6107.go_.get() < 0.0) {
                            a_6107.wq_.set(0.9);;
                        }
                        a_6107.go_.set(1.0);;
                    }
                }
                a_6107.wq_.set(m::max(0.0, (a_6107.wq_.get() - dt_6110)));;
                tx_6113 = (if (a_6107.go_.get() > 0.0) { L_6120[1] } else { L_6120[0] });;
                if (a_6107.wq_.get() > 0.0) {
                    v_6115 = 0.0;;
                }
                if ((v_6115 == 0.0) && (a_6107.jp_.get() < 0.0)) {
                    tx_6113 = f64::NAN;;
                }
            } else {
                d_6114 = a_6107.pl_.r()._2_.get();;
                if !same(d_6114, a_6107.D_.get()) {
                    a_6107.D_.set(d_6114);;
                }
            }
        }
        if !tx_6113.is_nan() {
            d_3_8973 = ((if (tx_6113 > a_6107.x_.get()) { 1 } else { (-1) }) as f64);;
            if (a_6107.jp_.get() >= 0.0) {
                d_3_8973 = a_6107.D_.get();;
            }
            if ((a_6107.md_.get() == 2.0) && (a_6107.jp_.get() < 0.0)) {
                i_6116 = 0;;
                'l1: while (i_6116 < 5) {
                    'c1: {
                        b_3_8964 = S_6108.A_.r().get((self.g_IDS_5728.get(i_6116).0 as f64));;
                        if ((((b_3_8964.clone().same(&a_6107.clone())) || (b_3_8964.md_.get() != 2.0)) || tr(b_3_8964.far_.get())) || tr(a_6107.far_.get())) {
                            break 'c1;
                        }
                        q_7_8958 = ((b_3_8964.x_.get() - a_6107.x_.get()) * d_3_8973);;
                        if (if same(b_3_8964.D_.get(), d_3_8973) { ((q_7_8958 > 0.0) && (q_7_8958 < 21.0)) } else { (((q_7_8958 > 0.0) && (q_7_8958 < 26.0)) && (*self.st.str(self.g_IDS_5728.get(i_6116)) < *self.st.str(a_6107.id_.get()))) }) {
                            hold_6123 = 1;;
                        }
                    }
                    i_6116 = i_6116 + 1;
                }
                if (a_6107.hf_.get() > 0.0) {
                    {  let t11 = a_6107.hf_.get(); let t12 = (t11 - dt_6110); a_6107.hf_.set(t12);  };
                    hold_6123 = 0;;
                }
                if (hold_6123 != 0) {
                    {  let t13 = a_6107.hd_.get(); let t14 = (t13 + dt_6110); a_6107.hd_.set(t14);  };
                    if (a_6107.hd_.get() > 1.2) {
                        a_6107.hd_.set(0.0);;
                        a_6107.hf_.set(1.5);;
                    } else {
                        v_6115 = 0.0;;
                    }
                } else {
                    a_6107.hd_.set(0.0);;
                }
            }
            if (!same(d_3_8973, a_6107.D_.get()) && (a_6107.jp_.get() < 0.0)) {
                a_6107.D_.set(d_3_8973);;
            }
            e_3_8968 = (m::abs((a_6107.fs_.get() - a_6107.D_.get())) > 0.5);;
            if (!e_3_8968 || (a_6107.jp_.get() >= 0.0)) {
                J_6121 = self.f_EDGES_984(&S_6108, &a_6107);;
                wl_6126 = (if sm_6125 { 5.0 } else { 7.5 });;
                b_4_8965 = (if (d_3_8973 > 0.0) { (J_6121[0] - wl_6126) } else { (J_6121[1] + wl_6126) });;
                q_8_8959 = (if (d_3_8973 > 0.0) { (J_6121[1] + wl_6126) } else { (J_6121[0] - wl_6126) });;
                if (((((((a_6107.jp_.get() < 0.0) && !tr(a_6107.far_.get())) && (v_6115 > 0.0)) && ((J_6121[1] - J_6121[0]) < 26.0)) && (((b_4_8965 - a_6107.x_.get()) * d_3_8973) >= 0.0)) && (((b_4_8965 - a_6107.x_.get()) * d_3_8973) < ((v_6115 * dt_6110) + 0.01))) && (((tx_6113 - ((J_6121[0] + J_6121[1]) / 2.0)) * d_3_8973) > 0.0)) {
                    a_6107.jp_.set(0.0);;
                    a_6107.j0_.set(a_6107.x_.get());;
                    a_6107.j1_.set(q_8_8959);;
                    a_6107.jh_.set(((if (a_6107.rz_.get() > 0.5) { 5 } else { (if sm_6125 { 8 } else { 9 }) }) as f64));;
                }
                if (a_6107.jp_.get() >= 0.0) {
                    {  let t15 = a_6107.jp_.get(); let t16 = (t15 + (dt_6110 / (if sm_6125 { 0.85 } else { 1.0 }))); a_6107.jp_.set(t16);  };
                    if (a_6107.jp_.get() >= 1.0) {
                        a_6107.x_.set(a_6107.j1_.get());;
                        a_6107.jp_.set(-1.0);;
                        {  let t17 = a_6107.ds_.get(); let t18 = (t17 + 6.0); a_6107.ds_.set(t18);  };
                    } else {
                        a_6107.x_.set((a_6107.j0_.get() + ((a_6107.j1_.get() - a_6107.j0_.get()) * a_6107.jp_.get())));;
                        a_6107.mv_.set(1.0);;
                    }
                } else {
                    if (v_6115 > 0.0) {
                        q_9_8960 = m::min(m::abs((tx_6113 - a_6107.x_.get())), (v_6115 * dt_6110));;
                        {  let t19 = a_6107.x_.get(); let t20 = (t19 + (d_3_8973 * q_9_8960)); a_6107.x_.set(t20);  };
                        {  let t21 = a_6107.ds_.get(); let t22 = (t21 + q_9_8960); a_6107.ds_.set(t22);  };
                        a_6107.mv_.set(1.0);;
                    }
                }
            }
        }
        {  let t23 = a_6107.vv_.get(); let t24 = (t23 + (((if tr(a_6107.mv_.get()) { { let t25 = v_6115; if tr(t25) { t25 } else { 0.0 } } } else { 0.0 }) - a_6107.vv_.get()) * m::min(1.0, (dt_6110 * 8.0)))); a_6107.vv_.set(t24);  };
        a_6107.run_.set((if sm_6125 { (a_6107.vv_.get() > 15.5) } else { (a_6107.vv_.get() > 21.0) }));;
        {  let t26 = self.f_ap_983_1(a_6107.gw_.get(), (if tr(a_6107.mv_.get()) { 1 } else { 0 }), (dt_6110 * 5.0)); a_6107.gw_.set(t26); };
        {  let t27 = self.f_ap_983_0(a_6107.fs_.get(), a_6107.D_.get(), (dt_6110 * 4.4)); a_6107.fs_.set(t27); };
        e_4_8969 = ((a_6107.md_.get() == 3.0) && (act_6122 == Sym(177)));;
        {  let t28 = self.f_ap_983_1({ let t29 = a_6107.rz_.get(); if tr(t29) { t29 } else { 0.0 } }, (if e_4_8969 { 1 } else { 0 }), (dt_6110 * 0.9)); a_6107.rz_.set(t28); };
        if !tr(a_6107.far_.get()) {
            a_6107.zf_.set((1.0 - (0.28 * a_6107.rz_.get())));;
        }
        {  let t30 = self.f_ap_983_0(a_6107.yo_.get(), (if tr(a_6107.far_.get()) { 0.0 } else { (if e_4_8969 { (48.0 - self.f_gyat_981_1(a_6107.x_.get())) } else { ((if ((a_6107.md_.get() == 2.0) && (m::abs(((if tx_6113.is_nan() { a_6107.x_.get() } else { tx_6113 }) - a_6107.x_.get())) > 9.0)) { (-5) } else { 0 }) as f64) }) }), (dt_6110 * 9.0)); a_6107.yo_.set(t30); };
        a_6107.lift_.set((if (a_6107.jp_.get() >= 0.0) { (((a_6107.jh_.get() * 4.0) * a_6107.jp_.get()) * (1.0 - a_6107.jp_.get())) } else { (if (((act_6122 == Sym(181)) && (a_6107.md_.get() == 3.0)) || ((act_6122 == Sym(182)) && (a_6107.md_.get() == 3.0))) { ((4.0 * m::abs(m::sin((a_6107.ds_.get() * 0.36)))) * ((if tr(a_6107.mv_.get()) { 1 } else { 0 }) as f64)) } else { (a_6107.lift_.get() * 0.8) }) }));;
        b_5_8966 = self.f_EDGES_984(&S_6108, &a_6107);;
        q_10_8961 = i64f(m::round((57.0 + a_6107.yo_.get())));;
        e_5_8970 = (if (tr(a_6107.far_.get()) || (a_6107.jp_.get() >= 0.0)) { 0.0 } else { (self.f_clamp_2_0((m::min((a_6107.x_.get() - b_5_8966[0]), (b_5_8966[1] - a_6107.x_.get())) / 7.0), 0, 1) * self.f_clamp_2_0(((S_6108.flo_.get() * 3.0) - 0.4), 0, 1)) });;
        {  let t31 = self.f_ap_983_0(a_6107.sink_.get(), e_5_8970, (dt_6110 * 3.0)); a_6107.sink_.set(t31); };
        {  let t32 = (if tr(a_6107.far_.get()) { 44.0 } else { (((0.5 * (self.f_gyat_981_1((a_6107.x_.get() - (7.0 * s_6119.z_.get()))) + self.f_gyat_981_1((a_6107.x_.get() + (7.0 * s_6119.z_.get()))))) + a_6107.yo_.get()) + (a_6107.sink_.get() * (if sm_6125 { 2.4 } else { 5.0 }))) }); a_6107.gyv_.set(t32); };
        e_6_8971 = (if tr(a_6107.far_.get()) { 0.0 } else { ((self.f_clamp_2_1(((self.f_gyat_981_1((a_6107.x_.get() - (7.0 * s_6119.z_.get()))) - self.f_gyat_981_1((a_6107.x_.get() + (7.0 * s_6119.z_.get())))) / (14.0 * s_6119.z_.get())), (-0.3), 0.3) * ((if (a_6107.fs_.get() < 0.0) { (-1) } else { 1 }) as f64)) * (1.0 - a_6107.P_.r().get(0))) });;
        if (a_6107.jp_.get() >= 0.0) {
            e_6_8971 = (e_6_8971 + (0.42 * m::cos((a_6107.jp_.get() * 3.141592653589793))));;
        }
        {  let t33 = a_6107.sl_.get(); let t34 = (t33 + ((e_6_8971 - a_6107.sl_.get()) * m::min(1.0, (dt_6110 * 11.0)))); a_6107.sl_.set(t34);  };
        self.f_POSE_982(&a_6107, &S_6108, &k_6109);
        q_11_8962 = (1.0 - m::exp(((-dt_6110) * 5.0)));;
        if (a_6107.P_.r().get(0) > l_g_TG_5796.get(0)) {
            l_g_TG_5796.set(2, m::max(l_g_TG_5796.get(2), 0.9));;
        }
        i_3_8975 = 0;;
        'l2: while (i_3_8975 < 11) {
            if (i_3_8975 != 5) {
                { let t35 = a_6107.P_.get(); let t36 = i_3_8975; let t37 = t35.get(t36); let t38 = (t37 + ((l_g_TG_5796.get(i_3_8975) - a_6107.P_.r().get(i_3_8975)) * (if (i_3_8975 == 0) { (1.0 - m::exp(((-dt_6110) * 3.4))) } else { (if ((i_3_8975 == 8) || (i_3_8975 == 6)) { (1.0 - m::exp(((-dt_6110) * 12.0))) } else { q_11_8962 }) }))); t35.set(t36, t38);  };
            }
            i_3_8975 = i_3_8975 + 1;
        }
        { let t39 = a_6107.P_.get(); let t40 = self.f_ap_983_0(a_6107.P_.r().get(5), l_g_TG_5796.get(5), (dt_6110 * 3.5)); t39.set(5, t40); };
        if (act_6122 == Sym(200)) {
            { let t41 = a_6107.P_.get(); let t42 = t41.get(2); let t43 = (t42 + ((l_g_TG_5796.get(2) - a_6107.P_.r().get(2)) * 0.4)); t41.set(2, t43);  };
        }
    }

    fn f_DEPTHS_1018(&self, S_6351: &R<S8>, M_6352: &R<S29>) {
        let mut i_6353: i64 = 0;
        let mut j_6354: i64 = 0;
        let mut id_6355: Sym = Sym(0);
        let mut a_6356: R<S23> = <R<S23>>::u();
        let mut z_6357: f64 = f64::NAN;
        let mut n_6358: Sym = Sym(0);
        let mut L_6359: Sym = Sym(0);
        let mut i_2_9091: i64 = 0;
        let mut i_3_9092: i64 = 0;
        let mut a_3_9095: R<S23> = <R<S23>>::u();
        let mut z_3_9097: f64 = f64::NAN;
        let mut j_3_9099: i64 = 0;
        L_6359 = Sym(203);
        i_6353 = 0;;
        'l1: while (i_6353 < 5) {
            id_6355 = self.g_IDS_5728.get(i_6353);;
            a_6356 = S_6351.A_.r().get((id_6355.0 as f64));;
            z_6357 = (if tr(a_6356.far_.get()) { 1.3 } else { ((if ((a_6356.yo_.get() < -1.0) || (a_6356.md_.get() == 2.0)) { 4.0 } else { 4.2 }) + ((i_6353 as f64) * 0.02)) });;
            j_6354 = 0;;
            'l2: while (j_6354 < 3) {
                self.g_DD_4030.r().setf(M_6352.dg(self.st.cat(id_6355, self.st.char_at(L_6359, (j_6354 as f64)))), z_6357);;
                j_6354 = j_6354 + 1;
            }
            if (id_6355 == Sym(86)) {
                self.g_DD_4030.r().setf(M_6352.d[0].get(), z_6357);;
            }
            i_6353 = i_6353 + 1;
        }
        i_2_9091 = 0;;
        'l3: while (i_2_9091 < 3) {
            n_6358 = self.st.char_at(Sym(204), (i_2_9091 as f64));;
            a_3_9095 = S_6351.C_.r().get((self.g_SMALL_5729.get(i_2_9091).0 as f64));;
            z_3_9097 = (if (a_3_9095.md_.get() == 2.0) { (3.9 + ((i_2_9091 as f64) * 0.01)) } else { (4.32 + ((i_2_9091 as f64) * 0.01)) });;
            j_3_9099 = 0;;
            'l4: while (j_3_9099 < 3) {
                self.g_DD_4030.r().setf(M_6352.dg(self.st.cat(n_6358, (if (j_3_9099 != 0) { (if (j_3_9099 > 1) { Sym(110) } else { Sym(102) }) } else { Sym(101) }))), z_3_9097);;
                j_3_9099 = j_3_9099 + 1;
            }
            i_2_9091 = i_2_9091 + 1;
        }
        i_3_9092 = 0;;
        'l5: while (i_3_9092 < 4) {
            self.g_DD_4030.r().setf(M_6352.dg(self.st.cat(Sym(89), self.st.char_at(Sym(205), (i_3_9092 as f64)))), 2.07);;
            i_3_9092 = i_3_9092 + 1;
        }
    }

    fn f_ze_618(&self, cx_4152: f64, cy_4153: f64, rx_4154: f64, ry_4155: f64, m_4156: f64) {
        let mut y_4157: i64 = 0;
        let mut x_4158: i64 = 0;
        let mut a_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        y_4157 = i64f(m::floor((cy_4153 - ry_4155)));
        'l1: while ((y_4157 as f64) <= ((cy_4153 + ry_4155) + 1.0)) {
            x_4158 = i64f(m::floor((cx_4152 - rx_4154)));
            'l2: while ((x_4158 as f64) <= ((cx_4152 + rx_4154) + 1.0)) {
                a_4159 = (((x_4158 as f64) - cx_4152) / (rx_4154 + 0.3));
                b_4160 = (((y_4157 as f64) - cy_4153) / (ry_4155 + 0.3));
                if (((a_4159 * a_4159) + (b_4160 * b_4160)) <= 1.0) {
                    self.f_zs_616_0(x_4158, y_4157, m_4156);
                }
                x_4158 = x_4158 + 1;
            }
            y_4157 = y_4157 + 1;
        }
    }

    fn f_slide_994(&self, R_6184: &Ta<i16>, dx_6185: f64, dy_6186: f64) {
        let mut i_6187: i64 = 0;
        let mut n_6188: i64 = 0;
        let mut y_6189: i64 = 0;
        let mut a_6190: i64 = 0;
        let mut b_6191: i64 = 0;
        let mut m_6192: i64 = 0;
        let mut d_6193: f64 = f64::NAN;
        let mut p_6194: i64 = 0;
        let mut dx_2_9000: i64 = 0;
        let mut dy_2_9001: i64 = 0;
        n_6188 = R_6184.len();
        dx_2_9000 = i64f(m::round(dx_6185));;
        dy_2_9001 = i64f(m::round(dy_6186));;
        i_6187 = 0;;
        'l1: while (i_6187 < n_6188) {
            'c1: {
                y_6189 = (R_6184.geti(i_6187) + dy_2_9001);;
                if ((y_6189 < 0) || (y_6189 > 44)) {
                    break 'c1;
                }
                a_6190 = (R_6184.geti((i_6187 + 1)) + dx_2_9000);;
                b_6191 = (R_6184.geti((i_6187 + 2)) + dx_2_9000);;
                if (a_6190 < 0) {
                    a_6190 = 0;;
                }
                if (b_6191 > 128) {
                    b_6191 = 128;;
                }
                m_6192 = R_6184.geti((i_6187 + 3));;
                d_6193 = self.g_DD_4030.r().get(m_6192);;
                p_6194 = ((y_6189 * 136) + 548);;
                a_6190 = (a_6190 + p_6194);; b_6191 = (b_6191 + p_6194);;
                'l2: while (a_6190 < b_6191) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(a_6190)) <= d_6193) {
                        self.g_B_4029.r().seti(a_6190, m_6192);;
                    }
                    a_6190 = a_6190 + 1;
                }
            }
            i_6187 = (i_6187 + 4);;
        }
    }

    fn f_OVERC_996(&self, S_6199: &R<S8>, M_6200: &R<S29>) {
        let l_g_OVN_5757 = self.g_OVN_5757.sl();
        let mut i_6201: i64 = 0;
        let mut q_6202: i64 = 0;
        let mut x_6203: i64 = 0;
        let mut y_6204: i64 = 0;
        let mut y1_6205: i64 = 0;
        let mut w_6206: f64 = f64::NAN;
        let mut p_6207: Ta<f32> = <Ta<f32>>::u();
        let mut any_6208: i64 = 0;
        let mut dr_6209: f64 = f64::NAN;
        let mut t_6210: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9008: i64 = 0;
        let mut i_3_9009: f64 = f64::NAN;
        let mut w_3_9012: f64 = f64::NAN;
        let mut x_3_9014: i64 = 0;
        let mut x_4_9015: i64 = 0;
        let mut p_3_9017: i64 = 0;
        any_6208 = 0;
        i_6201 = 0;;
        'l1: while (i_6201 < 12) {
            if ((S_6199.W_.r().get(i_6201) > 0.004) && (self.g_OVT_5819.r().get(i_6201)).some()) {
                any_6208 = 1;;
            }
            i_6201 = i_6201 + 1;
        }
        if !(any_6208 != 0) {
            return;
        }
        q_6202 = 0;;
        'l2: while (q_6202 < 2) {
            t_6210 = self.g_OVY_5820.get(q_6202);;
            let _ = t_6210.fill(0.0, f64::NAN, f64::NAN);
            i_2_9008 = 0;;
            'l3: while (i_2_9008 < 12) {
                'c3: {
                    w_6206 = S_6199.W_.r().get(i_2_9008);;
                    if (w_6206 < 0.002) {
                        break 'c3;
                    }
                    if !(self.g_OVT_5819.r().get(i_2_9008)).some() {
                        x_6203 = 26;;
                        'l4: while (x_6203 < 122) {
                            { let t0 = x_6203; let t1 = t_6210.get(t0); let t2 = (t1 + (w_6206 * -14.0)); t_6210.set(t0, t2);  };
                            x_6203 = x_6203 + 1;
                        }
                        break 'c3;
                    }
                    p_6207 = self.g_OVT_5819.r().at(i_2_9008).get(q_6202);;
                    x_3_9014 = 26;;
                    'l5: while (x_3_9014 < 122) {
                        { let t3 = x_3_9014; let t4 = t_6210.get(t3); let t5 = (t4 + (w_6206 * p_6207.get(x_3_9014))); t_6210.set(t3, t5);  };
                        x_3_9014 = x_3_9014 + 1;
                    }
                }
                i_2_9008 = i_2_9008 + 1;
            }
            dr_6209 = ((S_6199.op_.get() * (if (q_6202 != 0) { 0.8 } else { 1.3 })) + ((if (q_6202 != 0) { 400 } else { 0 }) as f64));;
            w_3_9012 = (if (q_6202 != 0) { M_6200.d[8].get() } else { M_6200.d[9].get() });;
            i_3_9009 = self.g_DD_4030.r().getf(w_3_9012);;
            x_4_9015 = 26;;
            'l6: while (x_4_9015 < 122) {
                y1_6205 = i64f(m::round((t_6210.get(x_4_9015) + (l_g_OVN_5757.get((i32i(i64f(m::floor(((x_4_9015 as f64) + dr_6209)))) & i32i(1023))) * 0.8))));;
                if (y1_6205 > 43) {
                    y1_6205 = 43;;
                }
                y_6204 = 0;; p_3_9017 = (x_4_9015 + 548);;
                'l7: while (y_6204 < y1_6205) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_3_9017)) <= i_3_9009) {
                        self.g_B_4029.r().set(p_3_9017, w_3_9012);;
                    }
                    y_6204 = y_6204 + 1; p_3_9017 = (p_3_9017 + 136);;
                }
                x_4_9015 = x_4_9015 + 1;
            }
            q_6202 = q_6202 + 1;
        }
    }

    fn f_lay_957(&self, R_5939: &Ta<i16>, sh_5940: f64) {
        let l_g_LEN__5756 = self.g_LEN__5756.sl();
        let mut i_5941: i64 = 0;
        let mut n_5942: i64 = 0;
        let mut y_5943: i64 = 0;
        let mut a_5944: i64 = 0;
        let mut b_5945: i64 = 0;
        let mut p_5946: i64 = 0;
        let mut m_5947: i64 = 0;
        let mut s_5948: i64 = 0;
        let mut a_2_8903: i64 = 0;
        let mut b_2_8905: i64 = 0;
        n_5942 = R_5939.len();
        i_5941 = 0;;
        'l1: while (i_5941 < n_5942) {
            y_5943 = R_5939.geti(i_5941);;
            s_5948 = i64f(m::round((sh_5940 * l_g_LEN__5756.get(y_5943))));;
            a_5944 = R_5939.geti((i_5941 + 1));;
            b_5945 = R_5939.geti((i_5941 + 2));;
            a_2_8903 = (if (a_5944 <= 0) { 0 } else { (a_5944 + s_5948) });;
            b_2_8905 = (if (b_5945 >= 128) { 128 } else { (b_5945 + s_5948) });;
            if (a_2_8903 < 0) {
                a_2_8903 = 0;;
            }
            if (b_2_8905 > 128) {
                b_2_8905 = 128;;
            }
            m_5947 = R_5939.geti((i_5941 + 3));;
            p_5946 = ((y_5943 * 136) + 548);;
            a_2_8903 = (a_2_8903 + p_5946);; b_2_8905 = (b_2_8905 + p_5946);;
            'l2: while (a_2_8903 < b_2_8905) {
                self.g_B_4029.r().seti(a_2_8903, m_5947);;
                a_2_8903 = a_2_8903 + 1;
            }
            i_5941 = (i_5941 + 4);;
        }
    }

    fn f_WATER_1024(&self, S_6382: &R<S8>, M_6383: &R<S29>) {
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let l_g_WFR_5749 = self.g_WFR_5749.sl();
        let mut y_6384: i64 = 0;
        let mut a_6385: i64 = 0;
        let mut b_6386: i64 = 0;
        let mut p_6387: i64 = 0;
        let mut w_6388: f64 = f64::NAN;
        let mut c_6389: f64 = f64::NAN;
        let mut h_6390: f64 = f64::NAN;
        w_6388 = M_6383.d[10].get();
        y_6384 = 43;;
        'l1: while (y_6384 < 64) {
            h_6390 = (l_g_WH_5747.get(y_6384) * (1.0 + (0.35 * S_6382.flo_.get())));;
            c_6389 = l_g_WC_5746.get(y_6384);;
            a_6385 = i64f(m::round((((c_6389 - h_6390) - (l_g_WFL_5748.get(y_6384) * S_6382.flo_.get())) + (0.6 * m::sin(((y_6384 as f64) * 1.9))))));;
            b_6386 = i64f(m::round((((c_6389 + h_6390) + (l_g_WFR_5749.get(y_6384) * S_6382.flo_.get())) + (0.6 * m::sin((((y_6384 as f64) * 2.3) + 1.0))))));;
            if (a_6385 < 0) {
                a_6385 = 0;;
            }
            if (b_6386 > 128) {
                b_6386 = 128;;
            }
            p_6387 = ((y_6384 * 136) + 548);;
            a_6385 = (a_6385 + p_6387);; b_6386 = (b_6386 + p_6387);;
            'l2: while (a_6385 < b_6386) {
                self.g_B_4029.r().set(a_6385, w_6388);;
                a_6385 = a_6385 + 1;
            }
            y_6384 = y_6384 + 1;
        }
    }

    fn f_zsp_623_0(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S43>, x_4192: f64, y_4193: f64, flip_4194: f64) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8098: i64 = 0;
        let mut y_2_8099: i64 = 0;
        x_2_8098 = i64f(m::round(x_4192));;
        y_2_8099 = i64f(m::round(y_4193));;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if tr(flip_4194) { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8098 + i_4198), (y_2_8099 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_zsp_623_1(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S43>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8098: i64 = 0;
        let mut y_2_8099: i64 = 0;
        x_2_8098 = x_4192;;
        y_2_8099 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8098 + i_4198), (y_2_8099 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_OWL__990(&self, S_6168: &R<S8>, k_6169: &R<S12>, M_6170: &R<S29>) {
        let l_g_LEN__5756 = self.g_LEN__5756.sl();
        let mut o_6171: R<S24> = <R<S24>>::u();
        let mut dt_6172: f64 = f64::NAN;
        let mut act_6173: Sym = Sym(0);
        let mut P_6174: R<S43> = <R<S43>>::u();
        let mut u_6175: f64 = f64::NAN;
        let mut x_6176: f64 = f64::NAN;
        let mut y_6177: f64 = f64::NAN;
        let mut sw_6178: i64 = 0;
        let mut sp_6179: Arr<Sym> = <Arr<Sym>>::u();
        let mut u_2_8996: f64 = f64::NAN;
        let mut u_3_8997: f64 = f64::NAN;
        let mut u_4_8998: f64 = f64::NAN;
        let mut sp_2_8999: Arr<Sym> = <Arr<Sym>>::u();
        o_6171 = S_6168.ow_.get();
        dt_6172 = k_6169.dt_.get();
        act_6173 = self.g_PL_5733.atf(S_6168.sh_.get()).w_.get();
        P_6174 = { let t0: f64 = M_6170.d[11].get(); let t1: f64 = M_6170.d[12].get(); let t2: f64 = M_6170.d[13].get(); let t3: f64 = M_6170.d[14].get(); let t4: f64 = M_6170.d[1].get(); let t5: f64 = M_6170.d[2].get(); R::new(S43 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5)], x: Default::default() }) };
        sw_6178 = i64f(m::round((((S_6168.lean_.get() * 0.8) + ((0.4 * m::sin((S_6168.T_.get() * 0.9))) * S_6168.wd_.get())) * l_g_LEN__5756.get((20 + 1)))));
        {  let t6 = o_6171.t_.get(); let t7 = (t6 + dt_6172); o_6171.t_.set(t7);  };
        P_6174.d[0].set(M_6170.d[11].get());;
        if (((o_6171.f_.get() < 0.0) && (act_6173 == Sym(206))) && (o_6171.t_.get() > 5.0)) {
            o_6171.f_.set(0.0);;
        }
        if (o_6171.f_.get() >= 0.0) {
            {  let t8 = o_6171.f_.get(); let t9 = (t8 + (dt_6172 / 9.0)); o_6171.f_.set(t9);  };
            if (o_6171.f_.get() >= 1.0) {
                o_6171.f_.set(-1.0);;
                o_6171.t_.set(-6.0);;
            }
        }
        if (o_6171.f_.get() >= 0.0) {
            u_6175 = o_6171.f_.get();;
            u_2_8996 = (if (u_6175 < 0.12) { ((u_6175 * u_6175) / 0.24) } else { (u_6175 - 0.06) });;
            u_3_8997 = (u_2_8996 / 0.94);;
            x_6176 = (((100 + 3) as f64) - ((22.0 * (1.0 - m::cos((u_3_8997 * 6.283185307179586)))) * 0.62));;
            y_6177 = ((((20 - 4) as f64) + (((if (u_3_8997 < 0.5) { 9 } else { 5 }) as f64) * m::sin((u_3_8997 * 6.283185307179586)))) - (4.0 * m::sin((u_3_8997 * 3.141592653589793))));;
            sp_6179 = self.g_OWL_5811.f_.r().getf(vgf(&([0.0, 1.0, 2.0, 1.0]), (((i64f(m::floor(((o_6171.f_.get() * 9.0) * 3.2))) as f64) % ((if (m::sin((u_3_8997 * 14.0)) > 0.2) { 4 } else { 1 }) as f64)) + ((if (m::sin((u_3_8997 * 14.0)) > 0.2) { 0 } else { 1 }) as f64))));;
            P_6174.d[0].set(M_6170.d[11].get());;
            self.f_zsp_623_0(&sp_6179, &P_6174, (x_6176 - 7.0), (y_6177 - 4.0), f64::NAN);
            o_6171.x_.set(x_6176);;
            return;
        }
        u_4_8998 = m::sin((S_6168.T_.get() * 0.33));;
        sp_2_8999 = (if ((act_6173 == Sym(207)) || (act_6173 == Sym(208))) { (if (m::sin(((S_6168.T_.get() * 0.21) + 1.0)) > 0.9) { self.g_OWL_5811.op_.get() } else { self.g_OWL_5811.cl_.get() }) } else { (if tr(S_6168.ltng_.get()) { self.g_OWL_5811.op_.get() } else { (if (u_4_8998 > 0.4) { self.g_OWL_5811.sd_.get() } else { (if (u_4_8998 < (-0.96)) { self.g_OWL_5811.cl_.get() } else { self.g_OWL_5811.op_.get() }) }) }) });;
        if ((act_6173 == Sym(207)) && (S_6168.lit_.get() > 0.4)) {
            sp_2_8999 = self.g_OWL_5811.op_.get();;
        }
        self.f_zsp_623_1(&sp_2_8999, &P_6174, (100 + sw_6178), (20 - 8), (((act_6173 != Sym(207)) && (u_4_8998 > 0.4)) && (m::sin((S_6168.T_.get() * 0.165)) > 0.0)));
    }

    fn f_FOOT_978(&self, a_6029: &R<S23>, i_6030: i64, z_6031: f64, run_6032: bool, out_6033: &Arr<f64>) {
        let mut st_6034: f64 = f64::NAN;
        let mut p_6035: f64 = f64::NAN;
        let mut du_6036: f64 = f64::NAN;
        let mut A_6037: f64 = f64::NAN;
        let mut u_6038: f64 = f64::NAN;
        st_6034 = (((if run_6032 { 30 } else { 17 }) as f64) * z_6031);
        p_6035 = (((a_6029.ds_.get() / st_6034) + vg(&(if run_6032 { self.g_GALL_5787 } else { self.g_GAIT_5786 }), i_6030)) % 1.0);
        du_6036 = (if run_6032 { 0.4 } else { 0.62 });
        A_6037 = ((st_6034 * du_6036) / 2.0);
        if (p_6035 < du_6036) {
            out_6033.set(0, (A_6037 - (((2.0 * A_6037) * p_6035) / du_6036)));;
            out_6033.set(1, 0.0);;
        } else {
            u_6038 = ((p_6035 - du_6036) / (1.0 - du_6036));;
            out_6033.set(0, ((-A_6037) + ((((2.0 * A_6037) * u_6038) * u_6038) * (3.0 - (2.0 * u_6038)))));;
            out_6033.set(1, (((if run_6032 { 4.0 } else { 2.6 }) * z_6031) * m::sin((u_6038 * 3.141592653589793))));;
        }
        {  let t0 = out_6033.get(0); let t1 = (t0 * a_6029.gw_.get()); out_6033.set(0, t1);  };
        {  let t2 = out_6033.get(1); let t3 = (t2 * a_6029.gw_.get()); out_6033.set(1, t3);  };
    }

    fn f_dx__972(&self, u_5974: f64) -> f64 {
        return (self.g_TX_5777.get() + (u_5974 * self.g_TF_5779.get()));
    }

    fn f_LIMB_973_0(&self, ux_5975: f64, vy_5976: f64, fx_5977: f64, fy_5978: f64, a_5979: f64, b_5980: f64, bend_5981: i64, t1_5982: i64, t2_5983: i64, m1_5984: f64, m2_5985: f64) {
        let mut x_5986: f64 = f64::NAN;
        let mut y_5987: f64 = f64::NAN;
        let mut d_5988: f64 = f64::NAN;
        let mut q_5989: f64 = f64::NAN;
        let mut h_5990: f64 = f64::NAN;
        let mut kx_5991: f64 = f64::NAN;
        let mut ky_5992: f64 = f64::NAN;
        let mut X0_5993: f64 = f64::NAN;
        let mut X1_5994: f64 = f64::NAN;
        let mut X2_5995: f64 = f64::NAN;
        let mut up_5996: f64 = f64::NAN;
        x_5986 = (fx_5977 - ux_5975);
        y_5987 = (fy_5978 - vy_5976);
        d_5988 = m::sqrt(((x_5986 * x_5986) + (y_5987 * y_5987)));
        if (d_5988 > ((a_5979 + b_5980) - 0.05)) {
            d_5988 = ((a_5979 + b_5980) - 0.05);;
        }
        q_5989 = ((((a_5979 * a_5979) - (b_5980 * b_5980)) + (d_5988 * d_5988)) / (2.0 * d_5988));;
        h_5990 = m::sqrt(m::max(0.0, ((a_5979 * a_5979) - (q_5989 * q_5989))));;
        up_5996 = m::max(0.01, m::sqrt(((x_5986 * x_5986) + (y_5987 * y_5987))));;
        kx_5991 = ((ux_5975 + ((x_5986 / up_5996) * q_5989)) + ((((bend_5981 as f64) * h_5990) * y_5987) / up_5996));;
        ky_5992 = ((vy_5976 + ((y_5987 / up_5996) * q_5989)) - ((((bend_5981 as f64) * h_5990) * x_5986) / up_5996));;
        X0_5993 = self.f_dx__972(ux_5975);;
        X1_5994 = self.f_dx__972(kx_5991);;
        X2_5995 = self.f_dx__972(fx_5977);;
        self.f_zl_621_3(X0_5993, vy_5976, X1_5994, ky_5992, m1_5984, t1_5982);
        self.f_zl_621_3(X1_5994, ky_5992, X2_5995, fy_5978, m1_5984, t2_5983);
        self.f_zr_617_1(i64f(m::round((X2_5995 - (if (t2_5983 > 1) { 0.5 } else { 0.0 })))), i64f(m::round(fy_5978)), t2_5983, 1, m2_5985);
    }

    fn f_legp_980(&self, i_6075: i64, z_6044: f64, cy_6053: f64, m_6049: &R<S42>, a_6039: &R<S23>, G_6048: f64, s_6042: &R<S34>, P_6043: &Ta<f64>, S_6040: &R<S8>, jb_6070: f64, lp_6069: f64, ly_6047: f64, lg_6051: f64, thin_6072: bool, hf_6050: f64) {
        let mut hu_6076: f64 = f64::NAN;
        let mut hv_6077: f64 = f64::NAN;
        let mut gyy_6079: f64 = f64::NAN;
        let mut fu_6080: f64 = f64::NAN;
        let mut near_6082: bool = false;
        let mut mm_6083: f64 = f64::NAN;
        let mut ex_6084: f64 = f64::NAN;
        let mut ey_6085: f64 = f64::NAN;
        let mut q_6086: f64 = f64::NAN;
        let mut q_3_8937: f64 = f64::NAN;
        hu_6076 = (vg(&self.g_HUX_5790, i_6075) * z_6044);
        hv_6077 = ((cy_6053 + ((if (i_6075 < 2) { 0.6 } else { 1.4 }) * z_6044)) - (hu_6076 * self.g_TP_5780.get()));
        fu_6080 = (vg(&self.g_FTX_5791, i_6075) * z_6044);
        near_6082 = ((i_6075 == 0) || (i_6075 == 2));
        mm_6083 = (if near_6082 { m_6049.d[0].get() } else { m_6049.d[1].get() });
        self.f_FOOT_978(&a_6039, i_6075, z_6044, a_6039.run_.get(), &self.g_FT_5789);
        fu_6080 = (fu_6080 + self.g_FT_5789.get(0));;
        gyy_6079 = ((if tr(a_6039.far_.get()) { G_6048 } else { (self.f_gyat_981_1((a_6039.x_.get() + (fu_6080 * self.g_TF_5779.get()))) + a_6039.yo_.get()) }) - self.g_FT_5789.get(1));;
        if (a_6039.sink_.get() > 0.0) {
            gyy_6079 = (gyy_6079 + (a_6039.sink_.get() * (if (s_6042.z_.get() < 0.8) { 2.4 } else { 5.0 })));;
        }
        if ((i_6075 == 2) && (P_6043.get(8) > 0.02)) {
            q_6086 = m::sin((S_6040.T_.get() * 5.0));;
            fu_6080 = (fu_6080 + (((2.6 + (2.4 * q_6086)) * P_6043.get(8)) * z_6044));;
            gyy_6079 = (gyy_6079 - (((1.6 + (1.4 * q_6086)) * P_6043.get(8)) * z_6044));;
        }
        if (jb_6070 > 0.0) {
            q_3_8937 = (if (lp_6069 < 0.5) { self.f_smooth01_150_3(lp_6069, 0, 0.45) } else { 1.0 });;
            ex_6084 = (self.g_JT_5793.at(i_6075)[0] + ((self.g_JF_5792.at(i_6075)[0] - self.g_JT_5793.at(i_6075)[0]) * (if (i_6075 < 2) { (1.0 - self.f_smooth01_150_2(lp_6069, 0.55, 1)) } else { self.f_smooth01_150_1(lp_6069, 0.25, 0.7) })));;
            ey_6085 = (self.g_JT_5793.at(i_6075)[1] + ((self.g_JF_5792.at(i_6075)[1] - self.g_JT_5793.at(i_6075)[1]) * (if (i_6075 < 2) { (1.0 - self.f_smooth01_150_2(lp_6069, 0.55, 1)) } else { self.f_smooth01_150_1(lp_6069, 0.25, 0.7) })));;
            fu_6080 = (fu_6080 + (((ex_6084 * z_6044) - fu_6080) * m::min(1.0, (jb_6070 * 1.8))));;
            gyy_6079 = (gyy_6079 + (((cy_6053 + (ey_6085 * z_6044)) - gyy_6079) * m::min(1.0, (jb_6070 * 1.8))));;
        }
        if (ly_6047 > 0.62) {
            return;
        }
        if (i_6075 < 2) {
            self.f_LIMB_973_0(hu_6076, hv_6077, fu_6080, gyy_6079, (lg_6051 * 0.62), (lg_6051 * 0.74), 1, (if thin_6072 { 2 } else { (if near_6082 { 4 } else { 3 }) }), (if thin_6072 { 1 } else { 2 }), mm_6083, (if near_6082 { m_6049.d[1].get() } else { hf_6050 }));
        } else {
            self.f_LIMB_973_0(hu_6076, hv_6077, fu_6080, gyy_6079, (lg_6051 * 0.6), (lg_6051 * 0.6), (-1), (if thin_6072 { 2 } else { (if near_6082 { 3 } else { 2 }) }), (if thin_6072 { 1 } else { 2 }), mm_6083, (if near_6082 { m_6049.d[1].get() } else { hf_6050 }));
        }
    }

    fn f_POLY_974(&self, src_5997: &Arr<[f64; 2]>, z_5998: f64, cy_5999: f64, m_6000: f64) {
        let mut i_6001: i64 = 0;
        let mut n_6002: i64 = 0;
        let mut p_6003: Arr<f64> = <Arr<f64>>::u();
        let mut q_6004: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        n_6002 = src_5997.len();
        i_6001 = 0;;
        'l1: while (i_6001 < n_6002) {
            p_6003 = self.g_PTS_5774.get(i_6001);;
            {  let t0 = self.f_dx__972((src_5997.at(i_6001)[0] * z_5998)); p_6003.set(0, t0); };
            p_6003.set(1, ((cy_5999 + (src_5997.at(i_6001)[1] * z_5998)) - ((src_5997.at(i_6001)[0] * z_5998) * self.g_TP_5780.get())));;
            i_6001 = i_6001 + 1;
        }
        q_6004 = self.g_PTS_5774.slice(0.0, (n_6002 as f64));
        self.f_zp_619(&q_6004, m_6000);
    }

    fn f_P_977_0(&self, u_6027: f64, v_6028: f64, x_6014: f64, c_6024: f64, s_6025: f64, f_6016: i64, y_6015: f64) -> [f64; 2] {
        return [(x_6014 + (((u_6027 * c_6024) + (v_6028 * s_6025)) * (f_6016 as f64))), (y_6015 - ((v_6028 * c_6024) - (u_6027 * s_6025)))];
    }

    fn f_ANTLERS_976_0(&self, x_6014: f64, y_6015: f64, f_6016: i64, hp_6017: f64, front_6018: i64, m_6019: f64) {
        let mut x_6014 = x_6014;
        let mut f_6016 = f_6016;
        let mut b_6020: i64 = 0;
        let mut i_6021: i64 = 0;
        let mut p_6022: [f64; 2] = <[f64; 2]>::u();
        let mut q_6023: [f64; 2] = <[f64; 2]>::u();
        let mut c_6024: f64 = f64::NAN;
        let mut s_6025: f64 = f64::NAN;
        let mut i_3_8914: i64 = 0;
        let mut p_3_8916: [f64; 2] = <[f64; 2]>::u();
        let mut q_3_8918: [f64; 2] = <[f64; 2]>::u();
        c_6024 = m::cos(hp_6017);
        s_6025 = m::sin(hp_6017);
        if (front_6018 != 0) {
            f_6016 = 1;;
            x_6014 = (x_6014 - 1.0);;
        }
        b_6020 = 0;;
        'l1: while (b_6020 < 2) {
            i_6021 = 0;;
            'l2: while (i_6021 < 4) {
                p_6022 = self.f_P_977_0(self.g_ANT_5769.at(b_6020).at(i_6021)[0], self.g_ANT_5769.at(b_6020).at(i_6021)[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
                q_6023 = self.f_P_977_0(self.g_ANT_5769.at(b_6020).at((i_6021 + 1))[0], self.g_ANT_5769.at(b_6020).at((i_6021 + 1))[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
                self.f_zl_621_3(p_6022[0], p_6022[1], q_6023[0], q_6023[1], m_6019, (if (i_6021 < 3) { 2 } else { 1 }));
                i_6021 = i_6021 + 1;
            }
            b_6020 = b_6020 + 1;
        }
        i_3_8914 = 0;;
        'l3: while (i_3_8914 < 6) {
            p_3_8916 = self.f_P_977_0(self.g_TIN_5770.at(i_3_8914)[0], self.g_TIN_5770.at(i_3_8914)[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
            q_3_8918 = self.f_P_977_0(self.g_TIN_5770.at(i_3_8914)[2], self.g_TIN_5770.at(i_3_8914)[3], x_6014, c_6024, s_6025, f_6016, y_6015);;
            self.f_zl_621_3(p_3_8916[0], p_3_8916[1], q_3_8918[0], q_3_8918[1], m_6019, 1);
            i_3_8914 = i_3_8914 + 1;
        }
    }

    fn f_P_977_1(&self, u_6027: f64, v_6028: f64, x_6014: f64, c_6024: f64, s_6025: f64, f_6016: i64, y_6015: i64) -> [f64; 2] {
        return [(x_6014 + (((u_6027 * c_6024) + (v_6028 * s_6025)) * (f_6016 as f64))), ((y_6015 as f64) - ((v_6028 * c_6024) - (u_6027 * s_6025)))];
    }

    fn f_ANTLERS_976_1(&self, x_6014: f64, y_6015: i64, f_6016: i64, hp_6017: i64, front_6018: i64, m_6019: f64) {
        let mut x_6014 = x_6014;
        let mut f_6016 = f_6016;
        let mut b_6020: i64 = 0;
        let mut i_6021: i64 = 0;
        let mut p_6022: [f64; 2] = <[f64; 2]>::u();
        let mut q_6023: [f64; 2] = <[f64; 2]>::u();
        let mut c_6024: f64 = f64::NAN;
        let mut s_6025: f64 = f64::NAN;
        let mut i_3_8914: i64 = 0;
        let mut p_3_8916: [f64; 2] = <[f64; 2]>::u();
        let mut q_3_8918: [f64; 2] = <[f64; 2]>::u();
        c_6024 = m::cos((hp_6017 as f64));
        s_6025 = m::sin((hp_6017 as f64));
        if (front_6018 != 0) {
            f_6016 = 1;;
            x_6014 = (x_6014 - 1.0);;
        }
        b_6020 = 0;;
        'l1: while (b_6020 < 2) {
            i_6021 = 0;;
            'l2: while (i_6021 < 4) {
                p_6022 = self.f_P_977_1(self.g_ANT_5769.at(b_6020).at(i_6021)[0], self.g_ANT_5769.at(b_6020).at(i_6021)[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
                q_6023 = self.f_P_977_1(self.g_ANT_5769.at(b_6020).at((i_6021 + 1))[0], self.g_ANT_5769.at(b_6020).at((i_6021 + 1))[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
                self.f_zl_621_3(p_6022[0], p_6022[1], q_6023[0], q_6023[1], m_6019, (if (i_6021 < 3) { 2 } else { 1 }));
                i_6021 = i_6021 + 1;
            }
            b_6020 = b_6020 + 1;
        }
        i_3_8914 = 0;;
        'l3: while (i_3_8914 < 6) {
            p_3_8916 = self.f_P_977_1(self.g_TIN_5770.at(i_3_8914)[0], self.g_TIN_5770.at(i_3_8914)[1], x_6014, c_6024, s_6025, f_6016, y_6015);;
            q_3_8918 = self.f_P_977_1(self.g_TIN_5770.at(i_3_8914)[2], self.g_TIN_5770.at(i_3_8914)[3], x_6014, c_6024, s_6025, f_6016, y_6015);;
            self.f_zl_621_3(p_3_8916[0], p_3_8916[1], q_3_8918[0], q_3_8918[1], m_6019, 1);
            i_3_8914 = i_3_8914 + 1;
        }
    }

    fn f_zl_621_6(&self, x0_4174: i64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8094: f64 = f64::NAN;
        th_2_8094 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - (x0_4174 as f64))), m::abs((y1_4177 - y0_4175))))));
        o_4181 = ((th_2_8094 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + (((x1_4176 - (x0_4174 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8094 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8094, th_2_8094, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_EAR_975_0(&self, x_6005: i64, y_6006: f64, a_6007: f64, l_6008: f64, w_6009: f64, m_6010: f64, li_6011: f64) {
        let mut c_6012: f64 = f64::NAN;
        let mut s_6013: f64 = f64::NAN;
        c_6012 = m::cos(a_6007);
        s_6013 = (-m::sin(a_6007));
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![((x_6005 as f64) - ((s_6013 * w_6009) * 0.5)), (y_6006 + ((c_6012 * w_6009) * 0.5))]), Arr::<f64>::of(vec![(((x_6005 as f64) + ((c_6012 * l_6008) * 0.5)) - (s_6013 * w_6009)), ((y_6006 + ((s_6013 * l_6008) * 0.5)) + (c_6012 * w_6009))]), Arr::<f64>::of(vec![((x_6005 as f64) + (c_6012 * l_6008)), (y_6006 + (s_6013 * l_6008))]), Arr::<f64>::of(vec![(((x_6005 as f64) + ((c_6012 * l_6008) * 0.5)) + (s_6013 * w_6009)), ((y_6006 + ((s_6013 * l_6008) * 0.5)) - (c_6012 * w_6009))])]), m_6010);
        self.f_zl_621_6(x_6005, y_6006, ((x_6005 as f64) + ((c_6012 * l_6008) * 0.9)), (y_6006 + ((s_6013 * l_6008) * 0.9)), m_6010, f64::NAN);
        if !li_6011.is_nan() {
            self.f_zs_616_0(i64f(m::round(((x_6005 as f64) + ((c_6012 * l_6008) * 0.55)))), i64f(m::round((y_6006 + ((s_6013 * l_6008) * 0.55)))), li_6011);
        }
    }

    fn f_EAR_975_1(&self, x_6005: f64, y_6006: f64, a_6007: f64, l_6008: f64, w_6009: i64, m_6010: f64, li_6011: f64) {
        let mut c_6012: f64 = f64::NAN;
        let mut s_6013: f64 = f64::NAN;
        c_6012 = m::cos(a_6007);
        s_6013 = (-m::sin(a_6007));
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(x_6005 - ((s_6013 * (w_6009 as f64)) * 0.5)), (y_6006 + ((c_6012 * (w_6009 as f64)) * 0.5))]), Arr::<f64>::of(vec![((x_6005 + ((c_6012 * l_6008) * 0.5)) - (s_6013 * (w_6009 as f64))), ((y_6006 + ((s_6013 * l_6008) * 0.5)) + (c_6012 * (w_6009 as f64)))]), Arr::<f64>::of(vec![(x_6005 + (c_6012 * l_6008)), (y_6006 + (s_6013 * l_6008))]), Arr::<f64>::of(vec![((x_6005 + ((c_6012 * l_6008) * 0.5)) + (s_6013 * (w_6009 as f64))), ((y_6006 + ((s_6013 * l_6008) * 0.5)) - (c_6012 * (w_6009 as f64)))])]), m_6010);
        self.f_zl_621_1(x_6005, y_6006, (x_6005 + ((c_6012 * l_6008) * 0.9)), (y_6006 + ((s_6013 * l_6008) * 0.9)), m_6010, f64::NAN);
        if !li_6011.is_nan() {
            self.f_zs_616_0(i64f(m::round((x_6005 + ((c_6012 * l_6008) * 0.55)))), i64f(m::round((y_6006 + ((s_6013 * l_6008) * 0.55)))), li_6011);
        }
    }

    fn f_zs_616_1(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4141));;
        y_2_8081 = i64f(m::floor(y_4142));;
        if ((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8081 * 136) + x_2_8080) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_EAR_975_2(&self, x_6005: f64, y_6006: f64, a_6007: f64, l_6008: f64, w_6009: f64, m_6010: f64, li_6011: f64) {
        let mut c_6012: f64 = f64::NAN;
        let mut s_6013: f64 = f64::NAN;
        c_6012 = m::cos(a_6007);
        s_6013 = (-m::sin(a_6007));
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(x_6005 - ((s_6013 * w_6009) * 0.5)), (y_6006 + ((c_6012 * w_6009) * 0.5))]), Arr::<f64>::of(vec![((x_6005 + ((c_6012 * l_6008) * 0.5)) - (s_6013 * w_6009)), ((y_6006 + ((s_6013 * l_6008) * 0.5)) + (c_6012 * w_6009))]), Arr::<f64>::of(vec![(x_6005 + (c_6012 * l_6008)), (y_6006 + (s_6013 * l_6008))]), Arr::<f64>::of(vec![((x_6005 + ((c_6012 * l_6008) * 0.5)) + (s_6013 * w_6009)), ((y_6006 + ((s_6013 * l_6008) * 0.5)) - (c_6012 * w_6009))])]), m_6010);
        self.f_zl_621_1(x_6005, y_6006, (x_6005 + ((c_6012 * l_6008) * 0.9)), (y_6006 + ((s_6013 * l_6008) * 0.9)), m_6010, f64::NAN);
        if !li_6011.is_nan() {
            self.f_zs_616_0(i64f(m::round((x_6005 + ((c_6012 * l_6008) * 0.55)))), i64f(m::round((y_6006 + ((s_6013 * l_6008) * 0.55)))), li_6011);
        }
    }

    fn f_zsp_623_2(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S42>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8098: i64 = 0;
        let mut y_2_8099: i64 = 0;
        x_2_8098 = x_4192;;
        y_2_8099 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8098 + i_4198), (y_2_8099 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_DEER_979(&self, a_6039: &R<S23>, S_6040: &R<S8>, M_6041: &R<S29>) {
        let mut s_6042: R<S34> = <R<S34>>::u();
        let mut P_6043: Ta<f64> = <Ta<f64>>::u();
        let mut z_6044: f64 = f64::NAN;
        let mut ad_6045: bool = false;
        let mut f_6046: f64 = f64::NAN;
        let mut ly_6047: f64 = f64::NAN;
        let mut G_6048: f64 = f64::NAN;
        let mut m_6049: R<S42> = <R<S42>>::u();
        let mut hf_6050: f64 = f64::NAN;
        let mut lg_6051: f64 = f64::NAN;
        let mut T__6052: f64 = f64::NAN;
        let mut cy_6053: f64 = f64::NAN;
        let mut i_6054: i64 = 0;
        let mut u_6055: i64 = 0;
        let mut v_6056: f64 = f64::NAN;
        let mut hx1_6057: f64 = f64::NAN;
        let mut hy1_6058: f64 = f64::NAN;
        let mut k_6059: f64 = f64::NAN;
        let mut hd_6060: R<S45> = <R<S45>>::u();
        let mut w_6061: i64 = 0;
        let mut ha_6062: f64 = f64::NAN;
        let mut fc_6063: bool = false;
        let mut jx_6064: f64 = f64::NAN;
        let mut jy_6065: f64 = f64::NAN;
        let mut na_6066: f64 = f64::NAN;
        let mut e_6067: f64 = f64::NAN;
        let mut sp_6068: Arr<Sym> = <Arr<Sym>>::u();
        let mut lp_6069: f64 = f64::NAN;
        let mut jb_6070: f64 = f64::NAN;
        let mut nl_6071: f64 = f64::NAN;
        let mut thin_6072: bool = false;
        let mut far_6073: f64 = f64::NAN;
        let mut na_2_8920: f64 = f64::NAN;
        let mut u_3_8922: f64 = f64::NAN;
        let mut u_4_8923: f64 = f64::NAN;
        let mut u_5_8924: i64 = 0;
        let mut u_6_8925: f64 = f64::NAN;
        let mut w_3_8927: f64 = f64::NAN;
        let mut w_4_8928: [f64; 2] = <[f64; 2]>::u();
        let mut i_3_8930: f64 = f64::NAN;
        let mut v_3_8932: f64 = f64::NAN;
        let mut v_4_8933: i64 = 0;
        let mut e_2_8934: bool = false;
        let mut hd_2_8935: R<S46> = <R<S46>>::u();
        s_6042 = self.g_SPEC_5771.dg(a_6039.id_.get());
        P_6043 = a_6039.P_.get();
        z_6044 = (s_6042.z_.get() * a_6039.zf_.get());
        ad_6045 = (s_6042.h_.get() == Sym(99));
        f_6046 = a_6039.fs_.get();
        ly_6047 = P_6043.get(0);
        G_6048 = a_6039.gyv_.get();
        m_6049 = self.g_DMAT_5776.r().dg((if tr(a_6039.far_.get()) { Sym(72) } else { a_6039.id_.get() }));
        hf_6050 = (if tr(a_6039.far_.get()) { m_6049.d[1].get() } else { M_6041.d[1].get() });
        lg_6051 = (s_6042.leg_.get() * a_6039.zf_.get());
        T__6052 = (4.0 * z_6044);
        cy_6053 = ((((G_6048 - ((lg_6051 + T__6052) * (1.0 - ly_6047))) - ((T__6052 - 0.6) * ly_6047)) + ((P_6043.get(7) * z_6044) * 2.0)) - a_6039.lift_.get());
        na_6066 = P_6043.get(2);
        lp_6069 = a_6039.jp_.get();
        nl_6071 = ((s_6042.nl_.get() * a_6039.zf_.get()) * P_6043.get(3));
        far_6073 = a_6039.far_.get();
        self.g_TX_5777.set((a_6039.x_.get() + P_6043.get(9)));;
        self.g_TF_5779.set((if (m::abs(f_6046) < 0.32) { (if (f_6046 < 0.0) { (-0.32) } else { 0.32 }) } else { f_6046 }));;
        self.g_TP_5780.set((P_6043.get(1) + a_6039.sl_.get()));;
        self.g_TY_5778.set(cy_6053);;
        thin_6072 = (z_6044 < 0.8);;
        jb_6070 = (if (lp_6069 >= 0.0) { m::sin((self.f_clamp_2_0(lp_6069, 0, 1) * 3.141592653589793)) } else { 0.0 });;
        if ((P_6043.get(5) < 0.5) || true) {
            self.f_legp_980(1, z_6044, cy_6053, &m_6049, &a_6039, G_6048, &s_6042, &P_6043, &S_6040, jb_6070, lp_6069, ly_6047, lg_6051, thin_6072, hf_6050);
            self.f_legp_980(3, z_6044, cy_6053, &m_6049, &a_6039, G_6048, &s_6042, &P_6043, &S_6040, jb_6070, lp_6069, ly_6047, lg_6051, thin_6072, hf_6050);
        }
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![self.f_dx__972((-9.0 * z_6044)), (cy_6053 - (2.0 * z_6044))]), Arr::<f64>::of(vec![self.f_dx__972(((-11.6) * z_6044)), (cy_6053 - ((if a_6039.run_.get() { 4.0 } else { 0.5 }) * z_6044))]), Arr::<f64>::of(vec![self.f_dx__972((-11.0 * z_6044)), (cy_6053 + ((if a_6039.run_.get() { -2.0 } else { 2.4 }) * z_6044))]), Arr::<f64>::of(vec![self.f_dx__972((-9.0 * z_6044)), (cy_6053 + (1.4 * z_6044))])]), m_6049.d[2].get());
        self.f_POLY_974(&s_6042.body_.get(), z_6044, cy_6053, m_6049.d[0].get());
        self.f_zr_617_1((i64f(m::round(self.f_dx__972((-9.0 * z_6044)))) - (if (self.g_TF_5779.get() > 0.0) { 0 } else { 1 })), i64f(m::round(((cy_6053 - (1.4 * z_6044)) + ((9.0 * z_6044) * self.g_TP_5780.get())))), (if thin_6072 { 1 } else { 2 }), (if thin_6072 { 2 } else { 3 }), m_6049.d[2].get());
        if !thin_6072 {
            self.f_zl_621_1(self.f_dx__972((-1.0 * z_6044)), (cy_6053 + (3.0 * z_6044)), self.f_dx__972((6.0 * z_6044)), ((cy_6053 + ((if tr(s_6042.torn_.get()) { 3.6 } else { 3.4 }) * z_6044)) - ((6.0 * z_6044) * self.g_TP_5780.get())), m_6049.d[2].get(), f64::NAN);
        }
        self.f_legp_980(0, z_6044, cy_6053, &m_6049, &a_6039, G_6048, &s_6042, &P_6043, &S_6040, jb_6070, lp_6069, ly_6047, lg_6051, thin_6072, hf_6050);
        self.f_legp_980(2, z_6044, cy_6053, &m_6049, &a_6039, G_6048, &s_6042, &P_6043, &S_6040, jb_6070, lp_6069, ly_6047, lg_6051, thin_6072, hf_6050);
        if (ly_6047 > 0.62) {
            u_6055 = i64f(m::round((G_6048 - ((if thin_6072 { 1 } else { 2 }) as f64))));;
            w_6061 = (if thin_6072 { 1 } else { 2 });;
            self.f_zl_621_3(self.f_dx__972(((-7.6) * z_6044)), (cy_6053 + (0.4 * z_6044)), self.f_dx__972(((-2.4) * z_6044)), (cy_6053 + (2.4 * z_6044)), m_6049.d[0].get(), (if thin_6072 { 3 } else { 4 }));
            self.f_zr_617_1(i64f(m::round(m::min(self.f_dx__972((-6.0 * z_6044)), self.f_dx__972((1.4 * z_6044))))), (u_6055 + (if thin_6072 { 1 } else { 1 })), i64f(m::round(((7.4 * z_6044) * m::abs(self.g_TF_5779.get())))), (if thin_6072 { 1 } else { 1 }), m_6049.d[1].get());
            self.f_zr_617_1(i64f(m::round(m::min(self.f_dx__972((5.0 * z_6044)), self.f_dx__972((12.4 * z_6044))))), u_6055, i64f(m::round(((7.4 * z_6044) * m::abs(self.g_TF_5779.get())))), w_6061, m_6049.d[0].get());
            self.f_zr_617_1((i64f(m::round(self.f_dx__972((12.4 * z_6044)))) - 1), ((u_6055 + w_6061) - 1), 2, 1, m_6049.d[1].get());
        }
        if tr(s_6042.spots_.get()) {
            i_6054 = 0;;
            'l1: while (i_6054 < (if (s_6042.spots_.get() > 1.0) { 5 } else { 7 })) {
                u_3_8922 = (vg(&([-7.0, (-4.4), (-1.6), 1.4, 4.4, (-5.6), 0.0]), i_6054) * z_6044);;
                v_6056 = (vg(&([(-1.6), (-2.8), (-1.4), (-2.4), (-1.2), 0.4, 0.6]), i_6054) * z_6044);;
                self.f_zs_616_0(i64f(m::round(self.f_dx__972(u_3_8922))), i64f(m::round(((cy_6053 + v_6056) - (u_3_8922 * self.g_TP_5780.get())))), m_6049.d[2].get());
                i_6054 = i_6054 + 1;
            }
        }
        jx_6064 = (7.0 * z_6044);;
        jy_6065 = ((cy_6053 - (1.6 * z_6044)) - ((7.0 * z_6044) * self.g_TP_5780.get()));;
        hx1_6057 = (jx_6064 + (m::cos(na_6066) * nl_6071));;
        hy1_6058 = (jy_6065 - (m::sin(na_6066) * nl_6071));;
        u_4_8923 = m::sin(na_6066);;
        v_3_8932 = m::cos(na_6066);;
        w_3_8927 = (s_6042.nb_.get() * a_6039.zf_.get());;
        e_6067 = (s_6042.nt_.get() * a_6039.zf_.get());;
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![self.f_dx__972(((jx_6064 - (u_4_8923 * w_3_8927)) - v_3_8932)), ((jy_6065 - (v_3_8932 * w_3_8927)) + u_4_8923)]), Arr::<f64>::of(vec![self.f_dx__972((hx1_6057 - (u_4_8923 * e_6067))), (hy1_6058 - (v_3_8932 * e_6067))]), Arr::<f64>::of(vec![self.f_dx__972((hx1_6057 + (u_4_8923 * e_6067))), (hy1_6058 + (v_3_8932 * e_6067))]), Arr::<f64>::of(vec![self.f_dx__972((jx_6064 + ((u_4_8923 * w_3_8927) * 0.9))), ((jy_6065 + ((v_3_8932 * w_3_8927) * 0.9)) + (1.4 * z_6044))])]), (if tr(s_6042.mane_.get()) { m_6049.d[1].get() } else { m_6049.d[0].get() }));
        if tr(s_6042.mane_.get()) {
            self.f_zl_621_3(self.f_dx__972(((jx_6064 + ((u_4_8923 * w_3_8927) * 0.7)) + 0.4)), ((jy_6065 + ((v_3_8932 * w_3_8927) * 0.7)) + 2.0), self.f_dx__972(((jx_6064 + (u_4_8923 * (w_3_8927 * 0.8))) + (v_3_8932 * 3.0))), ((jy_6065 - (u_4_8923 * 3.0)) + ((v_3_8932 * w_3_8927) * 0.8)), m_6049.d[1].get(), 2);
        } else {
            if !thin_6072 {
                self.f_zl_621_1(self.f_dx__972((jx_6064 + ((u_4_8923 * w_3_8927) * 0.7))), (jy_6065 + ((v_3_8932 * w_3_8927) * 0.7)), self.f_dx__972((hx1_6057 + ((u_4_8923 * e_6067) * 0.6))), (hy1_6058 + ((v_3_8932 * e_6067) * 0.6)), m_6049.d[2].get(), f64::NAN);
            }
        }
        fc_6063 = ((P_6043.get(5) > 0.5) || (m::abs(f_6046) < 0.7));;
        hd_6060 = self.g_HEAD_5768.dg(s_6042.h_.get());;
        k_6059 = P_6043.get(4);;
        hd_2_8935 = (if fc_6063 { hd_6060.f_.get() } else { (if (k_6059 < (-0.22)) { hd_6060.u_.get() } else { (if (k_6059 < 0.42) { hd_6060.l_.get() } else { (if (k_6059 < 1.05) { hd_6060.d_.get() } else { hd_6060.v_.get() }) }) }) });;
        ha_6062 = self.f_dx__972(hx1_6057);;
        e_2_8934 = (self.g_TF_5779.get() > 0.0);;
        sp_6068 = hd_2_8935._0_.get();;
        u_5_8924 = i64f(m::round((if (e_2_8934 || fc_6063) { (ha_6062 - hd_2_8935._1_.get()) } else { (((ha_6062 + hd_2_8935._1_.get()) - (self.st.len(sp_6068.get(0)) as f64)) + 1.0) })));;
        v_4_8933 = i64f(m::round((hy1_6058 - hd_2_8935._2_.get())));;
        a_6039.hx_.set(ha_6062);;
        a_6039.hy_.set((v_4_8933 as f64));;
        a_6039.hb_.set(((v_4_8933 + sp_6068.len()) as f64));;
        w_4_8928 = [((if (e_2_8934 || fc_6063) { (u_5_8924 + (if fc_6063 { 1 } else { 1 })) } else { ((u_5_8924 + self.st.len(sp_6068.get(0))) - 2) }) as f64), ((v_4_8933 + (if fc_6063 { 1 } else { (if (k_6059 > 1.05) { 1 } else { 1 }) })) as f64)];;
        i_3_8930 = P_6043.get(6);;
        na_2_8920 = (s_6042.ear_.get() * a_6039.zf_.get());;
        if ((tr(s_6042.ant_.get()) && !tr(far_6073)) || tr(s_6042.ant_.get())) {
            if !fc_6063 {
                self.f_ANTLERS_976_0((w_4_8928[0] + ((if e_2_8934 { 1 } else { (-1) }) as f64)), (w_4_8928[1] - 1.0), (if e_2_8934 { 1 } else { (-1) }), (if fc_6063 { 0.0 } else { self.f_clamp_2_1((k_6059 * 0.5), (-0.5), 0.7) }), 0, m_6049.d[3].get());
            } else {
                self.f_ANTLERS_976_1(ha_6062, v_4_8933, 1, 0, 1, m_6049.d[3].get());
            }
        }
        if fc_6063 {
            self.f_EAR_975_0(u_5_8924, ((v_4_8933 as f64) + 1.5), (((3.141592653589793 - 0.35) - (0.5 * i_3_8930)) + (P_6043.get(10) * 0.3)), na_2_8920, 1.1, m_6049.d[0].get(), m_6049.d[2].get());
            if tr(s_6042.torn_.get()) {
                self.f_zl_621_2(((u_5_8924 + self.st.len(sp_6068.get(0))) - 1), (v_4_8933 + 1), ((u_5_8924 + self.st.len(sp_6068.get(0))) + 1), v_4_8933, m_6049.d[0].get(), 2);
            } else {
                self.f_EAR_975_0(((u_5_8924 + self.st.len(sp_6068.get(0))) - 1), ((v_4_8933 as f64) + 1.5), ((0.35 + (0.5 * i_3_8930)) + (P_6043.get(10) * 0.3)), na_2_8920, 1.1, m_6049.d[0].get(), m_6049.d[2].get());
            }
        } else {
            jb_6070 = (-(self.f_clamp_2_1(k_6059, (-0.4), 1.3)));;
            v_4_8933 = (v_4_8933 + 0);;
            u_6_8925 = ((1.75 + (0.9 * (1.0 - i_3_8930))) + (P_6043.get(10) * 0.35));;
            u_6_8925 = (u_6_8925 + jb_6070);;
            self.f_EAR_975_1((w_4_8928[0] + (if e_2_8934 { (-0.6) } else { 0.6 })), w_4_8928[1], (if e_2_8934 { (u_6_8925 + 0.35) } else { ((3.141592653589793 - u_6_8925) - 0.35) }), (na_2_8920 * 0.9), 1, m_6049.d[1].get(), f64::NAN);
            if tr(s_6042.torn_.get()) {
                self.f_zl_621_3(w_4_8928[0], w_4_8928[1], (w_4_8928[0] + ((((if e_2_8934 { 1 } else { (-1) }) as f64) * m::cos(u_6_8925)) * 2.4)), (w_4_8928[1] - (m::sin(u_6_8925) * 2.4)), m_6049.d[0].get(), 2);
                self.f_zs_616_1((w_4_8928[0] + (((if e_2_8934 { 1 } else { (-1) }) * i64f(m::round((m::cos((u_6_8925 - 0.5)) * 3.6)))) as f64)), (w_4_8928[1] - (i64f(m::round((m::sin((u_6_8925 - 0.5)) * 3.6))) as f64)), m_6049.d[0].get());
            } else {
                self.f_EAR_975_2(w_4_8928[0], w_4_8928[1], (if e_2_8934 { u_6_8925 } else { (3.141592653589793 - u_6_8925) }), na_2_8920, 1.1, m_6049.d[0].get(), m_6049.d[2].get());
            }
        }
        self.f_zsp_623_2(&sp_6068, &(if (a_6039.bl_.get() > 0.0) { { let t0: f64 = m_6049.d[0].get(); let t1: f64 = m_6049.d[2].get(); let t2: f64 = m_6049.d[1].get(); let t3: f64 = m_6049.d[1].get(); let t4: f64 = m_6049.d[6].get(); R::new(S42 { d: [Cell::new(t0), Cell::new(f64::NAN), Cell::new(t1), Cell::new(f64::NAN), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) } } else { m_6049.clone() }), i64f(m::round((if (e_2_8934 || fc_6063) { (ha_6062 - hd_2_8935._1_.get()) } else { (((ha_6062 + hd_2_8935._1_.get()) - (self.st.len(sp_6068.get(0)) as f64)) + 1.0) }))), i64f(m::round((hy1_6058 - hd_2_8935._2_.get()))), (!e_2_8934 && !fc_6063));
    }

    fn f_FRONT__989(&self, sp_6158: &Arr<Sym>, P_6159: &R<S48>, x_6160: f64, Y_6161: i64, w_6162: i64, flip_6163: bool) {
        let mut i_6164: i64 = 0;
        let mut j_6165: i64 = 0;
        let mut n_6166: i64 = 0;
        let mut ch_6167: Sym = Sym(0);
        n_6166 = self.st.len(sp_6158.get(0));
        j_6165 = 0;;
        'l1: while (j_6165 < sp_6158.len()) {
            i_6164 = 0;;
            'l2: while (i_6164 < w_6162) {
                ch_6167 = self.st.char_at(sp_6158.get(j_6165), ((if flip_6163 { ((n_6166 - 1) - i64f(m::floor((((i_6164 * n_6166) as f64) / (w_6162 as f64))))) } else { i64f(m::floor((((i_6164 * n_6166) as f64) / (w_6162 as f64)))) }) as f64));;
                if !(P_6159.dg(ch_6167).is_nan()) {
                    self.f_zs_616_0((i64f(m::round((x_6160 - ((w_6162 as f64) / 2.0)))) + i_6164), (((Y_6161 - sp_6158.len()) + 1) + j_6165), P_6159.dg(ch_6167));
                }
                i_6164 = i_6164 + 1;
            }
            j_6165 = j_6165 + 1;
        }
    }

    fn f_zsp_623_3(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S48>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8098: i64 = 0;
        let mut y_2_8099: i64 = 0;
        x_2_8098 = x_4192;;
        y_2_8099 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8098 + i_4198), (y_2_8099 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_CRIT_988(&self, n_6132: Sym, S_6133: &R<S8>, k_6134: &R<S12>, M_6135: &R<S29>) {
        let mut a_6136: R<S23> = <R<S23>>::u();
        let mut dt_6137: f64 = f64::NAN;
        let mut r_6138: f64 = f64::NAN;
        let mut L_6139: [f64; 2] = <[f64; 2]>::u();
        let mut tx_6140: f64 = f64::NAN;
        let mut d_6141: f64 = f64::NAN;
        let mut v_6142: f64 = f64::NAN;
        let mut act_6143: Sym = Sym(0);
        let mut q_6144: f64 = f64::NAN;
        let mut sp_6145: f64 = f64::NAN;
        let mut X_6146: i64 = 0;
        let mut Y_6147: i64 = 0;
        let mut up_6148: f64 = f64::NAN;
        let mut e_6149: f64 = f64::NAN;
        let mut J_6150: [f64; 2] = <[f64; 2]>::u();
        let mut b_6151: f64 = f64::NAN;
        let mut P_6152: R<S48> = <R<S48>>::u();
        let mut w_6153: i64 = 0;
        let mut flip_6154: bool = false;
        let mut kk_6155: [f64; 3] = <[f64; 3]>::u();
        let mut off_6156: bool = false;
        let mut want_6157: R<S32> = <R<S32>>::u();
        let mut sp_2_8980: Arr<Sym> = <Arr<Sym>>::u();
        let mut q_2_8981: i64 = 0;
        let mut q_4_8983: f64 = f64::NAN;
        let mut q_5_8984: f64 = f64::NAN;
        let mut q_6_8985: f64 = f64::NAN;
        let mut q_7_8986: f64 = f64::NAN;
        let mut e_3_8988: f64 = f64::NAN;
        let mut b_3_8990: f64 = f64::NAN;
        let mut w_2_8993: i64 = 0;
        a_6136 = S_6133.C_.r().get((n_6132.0 as f64));
        dt_6137 = k_6134.dt_.get();
        sp_6145 = f64::NAN;
        up_6148 = 0.0;
        kk_6155 = self.g_SW__5807.dg(n_6132);
        off_6156 = !(self.g_PL_5733.atf(S_6133.sh_.get()).dg(n_6132)).some();
        want_6157 = { let t0 = self.g_PL_5733.atf(S_6133.sh_.get()).dg(n_6132); if t0.some() { t0 } else { (if (a_6136.x_.get() < 71.0) { self.g_OFF_L_5802.clone() } else { self.g_OFF_R_5803.clone() }) } };
        if (((a_6136.x_.get() < -14.0) || (a_6136.x_.get() > 142.0)) && (want_6157._1_.get() != Sym(176))) {
            q_6144 = (if want_6157._5_.get().some() { (if (want_6157._5_.get()[1] > 140.0) { a_6136.x_.get() } else { want_6157._5_.get()[0] }) } else { want_6157._0_.get() });;
            q_2_8981 = (if (q_6144 > 71.0) { 146 } else { (-18) });;
            if (m::abs((a_6136.x_.get() - (q_2_8981 as f64))) > 60.0) {
                a_6136.x_.set((q_2_8981 as f64));;
            }
        }
        if (!(want_6157.clone().same(&a_6136.pl_.get())) && !self.f_samePl_987(&want_6157, &a_6136.pl_.get())) {
            {  let t1 = a_6136.wt_.get(); let t2 = (t1 - dt_6137); a_6136.wt_.set(t2);  };
            if ((a_6136.wt_.get() <= 0.0) && (a_6136.air_.get() <= 0.0)) {
                a_6136.pl_.set(want_6157.clone());;
                a_6136.md_.set(2.0);;
                a_6136.wt_.set(0.4);;
                a_6136.t_.set(0.0);;
            }
        } else {
            a_6136.pl_.set(want_6157.clone());;
        }
        r_6138 = a_6136.pl_.r()._0_.get();;
        act_6143 = (if (a_6136.md_.get() == 3.0) { a_6136.pl_.r()._1_.get() } else { Sym(185) });;
        L_6139 = (if (a_6136.pl_.r()._5_.get()).some() { a_6136.pl_.r()._5_.get() } else { [r_6138, r_6138] });;
        {  let t3 = a_6136.t_.get(); let t4 = (t3 + dt_6137); a_6136.t_.set(t4);  };
        a_6136.mv_.set(0.0);;
        v_6142 = (if (off_6156 || tr(S_6133.hurry_.get())) { kk_6155[2] } else { kk_6155[1] });;
        if (a_6136.md_.get() == 2.0) {
            tx_6140 = self.f_clamp_2_1(a_6136.x_.get(), L_6139[0], L_6139[1]);;
            if (m::abs((tx_6140 - a_6136.x_.get())) < 0.3) {
                a_6136.md_.set(3.0);;
                a_6136.t_.set(0.0);;
                tx_6140 = f64::NAN;;
                a_6136.go_.set(a_6136.pl_.r()._2_.get());;
            }
        }
        if (a_6136.md_.get() == 3.0) {
            if (a_6136.pl_.r()._5_.get()).some() {
                if (act_6143 == Sym(209)) {
                    v_6142 = 12.0;;
                } else {
                    if (act_6143 == Sym(178)) {
                        v_6142 = 17.0;;
                    } else {
                        if (act_6143 == Sym(210)) {
                            v_6142 = ((if ((a_6136.t_.get() % 4.2) < 2.2) { 13 } else { 0 }) as f64);;
                        } else {
                            if (act_6143 == Sym(211)) {
                                v_6142 = ((if ((a_6136.t_.get() % 6.0) < 2.0) { 7 } else { 0 }) as f64);;
                            } else {
                                if (act_6143 == Sym(212)) {
                                    v_6142 = ((if ((a_6136.t_.get() % 7.0) < 4.0) { 9 } else { 0 }) as f64);;
                                } else {
                                    if (act_6143 == Sym(213)) {
                                        v_6142 = ((if ((a_6136.t_.get() % 7.5) < 2.0) { 10 } else { 0 }) as f64);;
                                    }
                                }
                            }
                        }
                    }
                }
                if (a_6136.x_.get() >= (L_6139[1] - 0.2)) {
                    a_6136.go_.set(-1.0);;
                }
                if (a_6136.x_.get() <= (L_6139[0] + 0.2)) {
                    a_6136.go_.set(1.0);;
                }
                tx_6140 = (if tr(v_6142) { (if (a_6136.go_.get() > 0.0) { L_6139[1] } else { L_6139[0] }) } else { f64::NAN });;
            } else {
                if !same(a_6136.pl_.r()._2_.get(), a_6136.D_.get()) {
                    a_6136.D_.set(a_6136.pl_.r()._2_.get());;
                }
            }
        }
        if (act_6143 == Sym(213)) {
            q_4_8983 = (a_6136.t_.get() % 7.5);;
            a_6136.air_.set(((if ((q_4_8983 > 3.4) && (q_4_8983 < 4.5)) { 1 } else { 0 }) as f64));;
            if ((q_4_8983 > 3.4) && (q_4_8983 < 4.5)) {
                e_6149 = ((q_4_8983 - 3.4) / 1.1);;
                b_6151 = (a_6136.x_.get() + (((a_6136.D_.get() * 11.0) * dt_6137) / 1.1));;
                if ((b_6151 > (L_6139[0] - 1.0)) && (b_6151 < (L_6139[1] + 1.0))) {
                    a_6136.x_.set(b_6151);;
                }
            }
        } else {
            a_6136.air_.set(((if (a_6136.jp_.get() >= 0.0) { 1 } else { 0 }) as f64));;
        }
        if !tx_6140.is_nan() {
            d_6141 = ((if (tx_6140 > a_6136.x_.get()) { 1 } else { (-1) }) as f64);;
            if (a_6136.jp_.get() >= 0.0) {
                d_6141 = a_6136.D_.get();;
            }
            if !same(d_6141, a_6136.D_.get()) {
                a_6136.D_.set(d_6141);;
            }
            if (m::abs((a_6136.fs_.get() - a_6136.D_.get())) < 0.5) {
                J_6150 = self.f_EDGES_984(&S_6133, &self.g_BL__5809);;
                b_3_8990 = (if (d_6141 > 0.0) { (J_6150[0] - 6.0) } else { (J_6150[1] + 6.0) });;
                q_5_8984 = (if (d_6141 > 0.0) { (J_6150[1] + 6.0) } else { (J_6150[0] - 6.0) });;
                if (((((a_6136.jp_.get() < 0.0) && ((J_6150[1] - J_6150[0]) < 26.0)) && (((b_3_8990 - a_6136.x_.get()) * d_6141) >= 0.0)) && (((b_3_8990 - a_6136.x_.get()) * d_6141) < ((v_6142 * dt_6137) + 0.01))) && (((tx_6140 - ((J_6150[0] + J_6150[1]) / 2.0)) * d_6141) > 0.0)) {
                    a_6136.jp_.set(0.0);;
                    a_6136.j0_.set(a_6136.x_.get());;
                    a_6136.j1_.set(q_5_8984);;
                }
                if (a_6136.jp_.get() >= 0.0) {
                    {  let t5 = a_6136.jp_.get(); let t6 = (t5 + (dt_6137 / 0.95)); a_6136.jp_.set(t6);  };
                    if (a_6136.jp_.get() >= 1.0) {
                        a_6136.x_.set(a_6136.j1_.get());;
                        a_6136.jp_.set(-1.0);;
                    } else {
                        a_6136.x_.set((a_6136.j0_.get() + ((a_6136.j1_.get() - a_6136.j0_.get()) * a_6136.jp_.get())));;
                    }
                } else {
                    q_6_8985 = m::min(m::abs((tx_6140 - a_6136.x_.get())), (v_6142 * dt_6137));;
                    {  let t7 = a_6136.x_.get(); let t8 = (t7 + (d_6141 * q_6_8985)); a_6136.x_.set(t8);  };
                    {  let t9 = a_6136.ds_.get(); let t10 = (t9 + q_6_8985); a_6136.ds_.set(t10);  };
                    a_6136.mv_.set(1.0);;
                }
            }
        }
        {  let t11 = self.f_ap_983_0(a_6136.fs_.get(), a_6136.D_.get(), (dt_6137 * 5.0)); a_6136.fs_.set(t11); };
        if ((a_6136.x_.get() < -16.0) || (a_6136.x_.get() > 144.0)) {
            return;
        }
        q_7_8986 = (a_6136.t_.get() % 7.5);;
        w_6153 = (i64f(m::floor((a_6136.ds_.get() / 3.0))) % 2);;
        if (a_6136.jp_.get() >= 0.0) {
            up_6148 = ((((((8 * 4) as f64) * a_6136.jp_.get()) * (1.0 - a_6136.jp_.get())) / 4.0) * 1.0);;
        }
        if (n_6132 == Sym(143)) {
            P_6152 = { let t12: f64 = M_6135.d[15].get(); let t13: f64 = M_6135.d[16].get(); let t14: f64 = M_6135.d[17].get(); let t15: f64 = M_6135.d[1].get(); let t16: f64 = M_6135.d[2].get(); R::new(S48 { d: [Cell::new(f64::NAN), Cell::new(t14), Cell::new(t13), Cell::new(t15), Cell::new(t16), Cell::new(f64::NAN), Cell::new(t12)], x: Default::default() }) };;
            sp_2_8980 = (if (a_6136.jp_.get() >= 0.0) { (if (a_6136.jp_.get() < 0.45) { self.g_FX_5804.up_.get() } else { self.g_FX_5804.t1_.get() }) } else { (if tr(a_6136.mv_.get()) { (if (w_6153 != 0) { self.g_FX_5804.t1_.get() } else { self.g_FX_5804.t0_.get() }) } else { (if (act_6143 == Sym(214)) { self.g_FX_5804.st_.get() } else { (if (act_6143 == Sym(215)) { (if (a_6136.t_.get() < 0.7) { self.g_FX_5804.cr_.get() } else { self.g_FX_5804.cu_.get() }) } else { (if (act_6143 == Sym(213)) { (if (q_7_8986 < 3.4) { self.g_FX_5804.cr_.get() } else { (if (q_7_8986 < 3.95) { self.g_FX_5804.up_.get() } else { (if (q_7_8986 < 4.5) { self.g_FX_5804.dn_.get() } else { (if (q_7_8986 < 6.2) { (if (S_6133.cov_.get() > 0.4) { self.g_FX_5804.in__.get() } else { self.g_FX_5804.cr_.get() }) } else { self.g_FX_5804.st_.get() }) }) }) }) } else { (if (act_6143 == Sym(212)) { self.g_FX_5804.cr_.get() } else { self.g_FX_5804.st_.get() }) }) }) }) }) });;
            if (((act_6143 == Sym(213)) && (q_7_8986 > 3.4)) && (q_7_8986 < 4.5)) {
                up_6148 = (9.0 * m::sin((((q_7_8986 - 3.4) / 1.1) * 3.141592653589793)));;
            }
        } else {
            if (n_6132 == Sym(216)) {
                P_6152 = { let t17: f64 = M_6135.d[18].get(); let t18: f64 = M_6135.d[19].get(); let t19: f64 = M_6135.d[20].get(); let t20: f64 = M_6135.d[2].get(); R::new(S48 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(t19), Cell::new(t18), Cell::new(t20), Cell::new(t17), Cell::new(f64::NAN)], x: Default::default() }) };;
                sp_2_8980 = (if tr(a_6136.mv_.get()) { (if (w_6153 != 0) { self.g_BG_5805.t1_.get() } else { self.g_BG_5805.t0_.get() }) } else { (if (act_6143 == Sym(211)) { (if (m::sin((a_6136.t_.get() * 9.0)) > 0.0) { self.g_BG_5805.dg_.get() } else { self.g_BG_5805.t0_.get() }) } else { self.g_BG_5805.t0_.get() }) });;
                if (((act_6143 == Sym(211)) && !tr(a_6136.mv_.get())) && (a_6136.t_.get() > 0.0)) {
                    sp_2_8980 = (if (m::sin((a_6136.t_.get() * 7.0)) > (-0.3)) { self.g_BG_5805.dg_.get() } else { self.g_BG_5805.t1_.get() });;
                }
            } else {
                P_6152 = { let t21: f64 = M_6135.d[21].get(); let t22: f64 = M_6135.d[22].get(); let t23: f64 = M_6135.d[23].get(); let t24: f64 = M_6135.d[1].get(); let t25: f64 = M_6135.d[2].get(); R::new(S48 { d: [Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }) };;
                e_3_8988 = ((a_6136.ds_.get() / 7.0) % 1.0);;
                sp_2_8980 = (if tr(a_6136.mv_.get()) { (if (e_3_8988 < 0.6) { self.g_HR_5806.h1_.get() } else { self.g_HR_5806.cr_.get() }) } else { (if (act_6143 == Sym(142)) { self.g_HR_5806.cr_.get() } else { (if (m::sin((S_6133.T_.get() * 0.5)) > 0.3) { self.g_HR_5806.up_.get() } else { self.g_HR_5806.st_.get() }) }) });;
                if tr(a_6136.mv_.get()) {
                    up_6148 = ((4.0 * m::max(0.0, m::sin(((e_3_8988 / 0.6) * 3.141592653589793)))) * ((if (e_3_8988 < 0.6) { 1 } else { 0 }) as f64));;
                }
            }
        }
        if (tr(S_6133.ltng_.get()) && !tr(a_6136.mv_.get())) {
            if (n_6132 == Sym(217)) {
                sp_2_8980 = self.g_HR_5806.up_.get();;
            }
        }
        {  let t26 = self.f_ap_983_1({ let t27 = a_6136.yo_.get(); if tr(t27) { t27 } else { 0.0 } }, (if ((act_6143 == Sym(209)) && (a_6136.md_.get() == 3.0)) { 6 } else { 0 }), (dt_6137 * 14.0)); a_6136.yo_.set(t26); };
        Y_6147 = i64f(m::round((m::min(((self.f_gyat_981_1(a_6136.x_.get()) + 1.0) + a_6136.yo_.get()), 62.0) - up_6148)));;
        flip_6154 = (a_6136.fs_.get() < 0.0);;
        X_6146 = i64f(m::round((a_6136.x_.get() - ((self.st.len(sp_2_8980.get(0)) as f64) / 2.0))));;
        if (sp_2_8980.clone().same(&self.g_FX_5804.in__.get())) {
            Y_6147 = (Y_6147 + 1);;
        }
        if (m::abs(a_6136.fs_.get()) < 0.6) {
            w_2_8993 = i64f(m::round(((self.st.len(sp_2_8980.get(0)) as f64) * 0.42)));;
            self.f_FRONT__989(&sp_2_8980, &P_6152, a_6136.x_.get(), Y_6147, w_2_8993, flip_6154);
        } else {
            self.f_zsp_623_3(&sp_2_8980, &P_6152, X_6146, ((Y_6147 - sp_2_8980.len()) + 1), flip_6154);
        }
        a_6136.w_.set((self.st.len(sp_2_8980.get(0)) as f64));;
    }

    fn f_WADE_1025(&self, S_6391: &R<S8>, M_6392: &R<S29>) {
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let l_g_WFR_5749 = self.g_WFR_5749.sl();
        let mut i_6393: i64 = 0;
        let mut a_6394: R<S23> = <R<S23>>::u();
        let mut x_6395: i64 = 0;
        let mut y_6396: i64 = 0;
        let mut y0_6397: i64 = 0;
        let mut l_6398: f64 = f64::NAN;
        let mut r_6399: f64 = f64::NAN;
        let mut h_6400: f64 = f64::NAN;
        let mut m_6401: R<S42> = <R<S42>>::u();
        let mut h_2_9130: i64 = 0;
        i_6393 = 0;;
        'l1: while (i_6393 < 5) {
            'c1: {
                a_6394 = S_6391.A_.r().get((self.g_IDS_5728.get(i_6393).0 as f64));;
                if ((a_6394.sink_.get() < 0.1) || tr(a_6394.far_.get())) {
                    break 'c1;
                }
                m_6401 = self.g_DMAT_5776.r().dg(a_6394.id_.get());;
                y0_6397 = i64f(m::round(((self.f_gyat_981_1(a_6394.x_.get()) + a_6394.yo_.get()) + 1.0)));;
                y_6396 = 43.max(y0_6397);;
                'l2: while (y_6396 < 63) {
                    h_6400 = (l_g_WH_5747.get(y_6396) * (1.0 + (0.35 * S_6391.flo_.get())));;
                    l_6398 = ((l_g_WC_5746.get(y_6396) - h_6400) - (l_g_WFL_5748.get(y_6396) * S_6391.flo_.get()));;
                    r_6399 = ((l_g_WC_5746.get(y_6396) + h_6400) + (l_g_WFR_5749.get(y_6396) * S_6391.flo_.get()));;
                    x_6395 = 1.max(i64f(m::ceil(m::max(l_6398, (a_6394.x_.get() - 13.0)))));;
                    'l3: while ((((x_6395 as f64) < (a_6394.x_.get() + 14.0)) && ((x_6395 as f64) < r_6399)) && (x_6395 < 128)) {
                        h_2_9130 = self.g_B_4029.r().geti(self.f_pI_615_1(x_6395, y_6396));;
                        if (((((h_2_9130 as f64) == m_6401.d[0].get()) || ((h_2_9130 as f64) == m_6401.d[1].get())) || ((h_2_9130 as f64) == m_6401.d[2].get())) || ((h_2_9130 as f64) == M_6392.d[1].get())) {
                            { let t0 = self.g_B_4029.get(); let t1 = self.f_pI_615_1(x_6395, y_6396); let t2 = M_6392.d[10].get(); t0.set(t1, t2); };
                        }
                        x_6395 = x_6395 + 1;
                    }
                    y_6396 = y_6396 + 1;
                }
            }
            i_6393 = i_6393 + 1;
        }
    }

    fn f_DYN_1020(&self, k_6363: &R<S12>, S_6364: &R<S8>, M_6365: &R<S29>, el_6366: f64) {
        let mut dt_6367: f64 = f64::NAN;
        let mut T_6368: f64 = f64::NAN;
        let mut w3_6369: [f64; 3] = <[f64; 3]>::u();
        let mut i_6370: i64 = 0;
        let mut a_6371: R<S23> = <R<S23>>::u();
        let mut q_6372: f64 = f64::NAN;
        let mut wx_6373: f64 = f64::NAN;
        let mut x_6374: f64 = f64::NAN;
        let mut y_6375: f64 = f64::NAN;
        let mut e_6376: f64 = f64::NAN;
        let mut q_2_9102: f64 = f64::NAN;
        let mut q_3_9103: f64 = f64::NAN;
        let mut q_4_9104: f64 = f64::NAN;
        let mut q_5_9105: f64 = f64::NAN;
        let mut q_6_9106: f64 = f64::NAN;
        let mut q_7_9107: f64 = f64::NAN;
        let mut q_8_9108: f64 = f64::NAN;
        let mut q_9_9109: f64 = f64::NAN;
        let mut q_10_9110: f64 = f64::NAN;
        let mut e_2_9111: f64 = f64::NAN;
        let mut e_3_9112: f64 = f64::NAN;
        let mut e_4_9113: Arr<f64> = <Arr<f64>>::u();
        let mut e_5_9114: f64 = f64::NAN;
        let mut i_2_9115: f64 = f64::NAN;
        let mut i_3_9116: i64 = 0;
        let mut i_4_9117: i64 = 0;
        let mut i_5_9118: i64 = 0;
        if !self.g_AID_5825.get().some() {
            self.g_AID_5825.set((self.f_anon_1021(&self.g_ANIM_5744)).map(|b0_: Sym, b1_: i64| -> f64 { let mut n_6380: Sym = b0_;         return M_6365.dg(n_6380);
 }));;
        }
        dt_6367 = k_6363.dt_.get();
        T_6368 = S_6364.T_.get();
        w3_6369 = k_6363.w3_.get();
        wx_6373 = S_6364.wi_.get();
        self.f_HOUR_1016(&S_6364, el_6366, dt_6367);
        S_6364.sh_.set((wx_6373 + (12.0 * S_6364.H_.get())));;
        q_6372 = self.g_CAPW_5737.getf(wx_6373);;
        {  let t0 = S_6364.cap_.get(); let t1 = (t0 + ((q_6372 - S_6364.cap_.get()) * (1.0 - m::exp(((-dt_6367) * (if (q_6372 > S_6364.cap_.get()) { 0.18 } else { 0.24 })))))); S_6364.cap_.set(t1);  };
        q_2_9102 = self.f_clamp_2_0(((S_6364.cap_.get() * 1.06) - 0.05), 0, 1);;
        e_6376 = (0.05 + (0.37 * w3_6369[0]));;
        k_6363.sa_.set((if (q_2_9102 <= 0.0) { 0.001 } else { (e_6376 + ((0.69 - e_6376) * q_2_9102)) }));;
        if !self.g_DMAT_5776.get().some() {
            self.g_DMAT_5776.set(R::new(S41 { d: [JC::new(<R<S42>>::u())], x: Default::default() }));;
            self.g_IDS_5728.clone().for_each(|b0_: Sym, b1_: i64| { let mut id_6381: Sym = b0_;         { let t2 = self.g_DMAT_5776.get(); let t3 = id_6381; let t4 = self.f_MD__971(id_6381, &M_6365); t2.ds(t3, t4); };
 });
            self.g_DMAT_5776.r().d[0].set({ let t5: f64 = M_6365.d[3].get(); let t6: f64 = M_6365.d[4].get(); let t7: f64 = M_6365.d[5].get(); let t8: f64 = M_6365.d[0].get(); let t9: f64 = M_6365.d[4].get(); let t10: f64 = M_6365.d[4].get(); let t11: f64 = M_6365.d[4].get(); R::new(S42 { d: [Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11)], x: Default::default() }) });;
        }
        S_6364.hurry_.set(((if (((wx_6373 == 8.0) || (wx_6373 == 9.0)) || (wx_6373 == 4.0)) { 1 } else { 0 }) as f64));;
        S_6364.ltng_.set(((if (wx_6373 == 11.0) { 1 } else { 0 }) as f64));;
        e_2_9111 = (1.0 - m::exp(((-dt_6367) * 0.22)));;
        {  let t12 = S_6364.flo_.get(); let t13 = (t12 + ((self.g_FLOODW_5735.getf(wx_6373) - S_6364.flo_.get()) * e_2_9111)); S_6364.flo_.set(t13);  };
        {  let t14 = S_6364.cov_.get(); let t15 = (t14 + ((self.g_COVW_5736.getf(wx_6373) - S_6364.cov_.get()) * (1.0 - m::exp(((-dt_6367) * (if (self.g_COVW_5736.getf(wx_6373) > S_6364.cov_.get()) { 0.2 } else { 0.26 })))))); S_6364.cov_.set(t15);  };
        {  let t16 = S_6364.wet_.get(); let t17 = (t16 + ((self.g_WETW_5734.getf(wx_6373) - S_6364.wet_.get()) * e_2_9111)); S_6364.wet_.set(t17);  };
        {  let t18 = self.f_TB_1017(&Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]), &S_6364); S_6364.fog_.set(t18); };
        {  let t19 = S_6364.ice_.get(); let t20 = (t19 + (((if (wx_6373 == 10.0) { 1.0 } else { (if (wx_6373 == 3.0) { 0.35 } else { 0.0 }) }) - S_6364.ice_.get()) * e_2_9111)); S_6364.ice_.set(t20);  };
        S_6364.wd_.set((S_6364.W_.r().get(5) + S_6364.W_.r().get(4)));;
        q_3_9103 = (Arr::<f64>::of(vec![0.0, 0.0, 0.55, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.22, 0.0])).getf(wx_6373);;
        {  let t21 = self.f_ap_983_0(S_6364.rnf_.get(), q_3_9103, (dt_6367 * (if (q_3_9103 > S_6364.rnf_.get()) { 0.09 } else { 0.16 }))); S_6364.rnf_.set(t21); };
        q_4_9104 = (if (wx_6373 == 3.0) { 1.0 } else { (if (wx_6373 == 10.0) { 0.3 } else { 0.0 }) });;
        {  let t22 = self.f_ap_983_0(S_6364.snf_.get(), q_4_9104, (dt_6367 * 0.11)); S_6364.snf_.set(t22); };
        {  let t23 = self.f_ap_983_1(S_6364.hlf_.get(), (if (wx_6373 == 9.0) { 1 } else { 0 }), (dt_6367 * 0.13)); S_6364.hlf_.set(t23); };
        {  let t24 = self.f_ap_983_0(S_6364.lfn_.get(), self.g_LEAFN_5738.getf(wx_6373), (dt_6367 * 2.6)); S_6364.lfn_.set(t24); };
        {  let t25 = S_6364.gu_.get(); let t26 = (t25 + (dt_6367 * (0.7 + (0.5 * S_6364.wd_.get())))); S_6364.gu_.set(t26);  };
        {  let t27 = S_6364.wp_.get(); let t28 = (t27 + (dt_6367 * (((1.0 + S_6364.wd_.get()) + (0.7 * S_6364.flo_.get())) + (0.5 * S_6364.W_.r().get(2))))); S_6364.wp_.set(t28);  };
        {  let t29 = S_6364.op_.get(); let t30 = (t29 + (dt_6367 * (1.0 + (2.0 * S_6364.wd_.get())))); S_6364.op_.set(t30);  };
        {  let t31 = S_6364.dp_.get(); let t32 = (t31 + (dt_6367 * (30.0 + (24.0 * (S_6364.W_.r().get(8) + S_6364.W_.r().get(4)))))); S_6364.dp_.set(t32);  };
        q_5_9105 = ((0.5 + (0.5 * m::sin(S_6364.gu_.get()))) + (0.3 * m::sin(((S_6364.gu_.get() * 1.7) + 1.0))));;
        S_6364.lean_.set((((0.35 * m::sin((T_6368 * 0.5))) * (1.0 - S_6364.wd_.get())) + (S_6364.wd_.get() * (1.4 + (4.6 * q_5_9105)))));;
        S_6364.lt_.set(((if (S_6364.lt_.get().is_nan()) { 2.0 } else { S_6364.lt_.get() }) + dt_6367));;
        S_6364.fi_.set({ let t33 = S_6364.fi_.get(); if tr(t33) { t33 } else { 0.0 } });;
        if (S_6364.lt_.get() > vgf(&self.g_FTM_5860, S_6364.fi_.get())) {
            {  let t34 = S_6364.lt_.get(); let t35 = (t34 - vgf(&self.g_FTM_5860, S_6364.fi_.get())); S_6364.lt_.set(t35);  };
            S_6364.fi_.set(((S_6364.fi_.get() + 1.0) % 5.0));;
        }
        q_6_9106 = S_6364.lt_.get();;
        {  let t36 = (((S_6364.W_.r().get(11) + (0.6 * S_6364.W_.r().get(4))) * self.f_smooth01_150_1(q_6_9106, 0.2, 0.55)) * (1.0 - self.f_smooth01_150_1(q_6_9106, 0.8, 2.4))); S_6364.fl_.set(t36); };
        if (S_6364.sfr_.get().some() && tr(S_6364.sfr_.r().on_.get())) {
            S_6364.fl_.set(S_6364.sfr_.r().flash_.get());;
        }
        S_6364.lit_.set(S_6364.W_.r().get(11));;
        i_6370 = 0;;
        'l1: while (i_6370 < 5) {
            self.f_STEP__985(&S_6364.A_.r().get((self.g_IDS_5728.get(i_6370).0 as f64)), &S_6364, &k_6363);
            i_6370 = i_6370 + 1;
        }
        self.f_DEPTHS_1018(&S_6364, &M_6365);
        if (w3_6369[0] > 0.05) {
            e_3_9112 = (w3_6369[0] * self.f_smooth01_150_1(((S_6364.W_.r().get(0) + S_6364.W_.r().get(5)) + S_6364.W_.r().get(6)), 0.04, 0.5));;
            if (e_3_9112 > 0.05) {
                self.f_ze_618(self.g_SUN_5730.at(0)[0], self.g_SUN_5730.at(0)[1], (12.0 * e_3_9112), (11.0 * e_3_9112), M_6365.d[6].get());
            }
        }
        e_4_9113 = S_6364.W_.get();;
        e_5_9114 = self.f_smooth01_150_1((((e_4_9113.get(0) + e_4_9113.get(5)) + e_4_9113.get(6)) + (w3_6369[1] * ((e_4_9113.get(9) + e_4_9113.get(11)) + (0.7 * e_4_9113.get(3))))), 0.04, 0.5);;
        q_7_9107 = w3_6369[0];;
        x_6374 = (self.g_SUN_5730.at(1)[0] + ((self.g_SUN_5730.at(0)[0] - self.g_SUN_5730.at(1)[0]) * q_7_9107));;
        y_6375 = ((self.g_SUN_5730.at(1)[1] + ((self.g_SUN_5730.at(0)[1] - self.g_SUN_5730.at(1)[1]) * q_7_9107)) + (12.0 * w3_6369[2]));;
        if ((w3_6369[2] < 0.98) && (e_5_9114 > 0.05)) {
            self.f_ze_618(x_6374, y_6375, ((5.4 + (1.6 * w3_6369[1])) * e_5_9114), ((5.4 + (1.6 * w3_6369[1])) * e_5_9114), M_6365.d[7].get());
        }
        if ((w3_6369[2] > 0.02) && (e_5_9114 > 0.05)) {
            q_8_9108 = (1.0 - w3_6369[2]);;
            self.f_ze_618((self.g_SUN_5730.at(2)[0] + (34.0 * q_8_9108)), (self.g_SUN_5730.at(2)[1] + (20.0 * q_8_9108)), (5.0 * e_5_9114), (5.0 * e_5_9114), M_6365.d[7].get());
        }
        q_9_9109 = S_6364.W_.r().get(6);;
        if (q_9_9109 > 0.01) {
            self.f_slide_994(&self.g_SH_5766.r().fc_.r().get(0), ((((T_6368 * 1.7) + 66.0) % 176.0) - 44.0), (2.0 - ((1.0 - q_9_9109) * 26.0)));
            self.f_slide_994(&self.g_SH_5766.r().fc_.r().get(1), ((((T_6368 * 1.2) + 128.0) % 176.0) - 40.0), (15.0 - ((1.0 - q_9_9109) * 40.0)));
        }
        q_10_9110 = S_6364.W_.r().get(5);;
        if (q_10_9110 > 0.01) {
            self.f_slide_994(&self.g_SH_5766.r().fc_.r().get(2), ((((T_6368 * 5.5) + 90.0) % 190.0) - 58.0), (3.0 - ((1.0 - q_10_9110) * 26.0)));
            self.f_slide_994(&self.g_SH_5766.r().fc_.r().get(3), ((((T_6368 * 4.2) + 30.0) % 180.0) - 44.0), (21.0 - ((1.0 - q_10_9110) * 44.0)));
        }
        self.f_OVERC_996(&S_6364, &M_6365);
        i_2_9115 = S_6364.lean_.get();;
        self.f_lay_957(&self.g_SH_5766.r().b2_.get(), (i_2_9115 * 0.55));
        self.f_lay_957(&self.g_SH_5766.r().ac_.get(), ((i_2_9115 * 0.8) + ((0.4 * m::sin((T_6368 * 0.9))) * S_6364.wd_.get())));
        self.f_lay_957(&self.g_SH_5766.r().b3_.get(), (i_2_9115 * 0.95));
        self.f_WATER_1024(&S_6364, &M_6365);
        self.f_lay_957(&self.g_SH_5766.r().hz_.get(), (i_2_9115 * 1.6));
        self.f_OWL__990(&S_6364, &k_6363, &M_6365);
        i_3_9116 = 0;;
        'l2: while (i_3_9116 < 5) {
            a_6371 = S_6364.A_.r().get((self.g_IDS_5728.get(i_3_9116).0 as f64));;
            if ((a_6371.x_.get() > -26.0) && (a_6371.x_.get() < 154.0)) {
                self.f_DEER_979(&a_6371, &S_6364, &M_6365);
            }
            i_3_9116 = i_3_9116 + 1;
        }
        i_4_9117 = 0;;
        'l3: while (i_4_9117 < 3) {
            self.f_CRIT_988(self.g_SMALL_5729.get(i_4_9117), &S_6364, &k_6363, &M_6365);
            i_4_9117 = i_4_9117 + 1;
        }
        if (S_6364.flo_.get() > 0.4) {
            self.f_WADE_1025(&S_6364, &M_6365);
        }
        self.f_lay_957(&self.g_SH_5766.r().fr_.get(), (S_6364.lean_.get() * 0.5));
        self.f_lay_957(&self.g_SH_5766.r().lo_.get(), 0.0);
        i_5_9118 = 0;;
        'l4: while (i_5_9118 < self.g_AID_5825.r().len()) {
            self.g_DD_4030.r().setf(self.g_AID_5825.r().get(i_5_9118), 4.2);;
            i_5_9118 = i_5_9118 + 1;
        }
    }

    fn f_anon_1010(&self, k_6329: &R<S12>, S_6330: &R<S8>, M_6331: &R<S29>, c_6332: &R<S9>) {
        self.f_DYN_1020(&k_6329, &S_6330, &M_6331, c_6332.st_.r().wk_.r().el_.get());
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
        let mut cx_2_8230: i64 = 0;
        let mut cy_2_8231: i64 = 0;
        let mut col_2_8232: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8235: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8230 = i64f(m::round(cx_4487));;
        cy_2_8231 = i64f(m::round(cy_4488));;
        col_2_8232 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8231 - r_4489));
        y1_4493 = 63.min((cy_2_8231 + r_4489));
        x0_4494 = 0.max((cx_2_8230 - r_4489));
        x1_4495 = 127.min((cx_2_8230 + r_4489));
        R_4496 = (col_2_8232.get(0) * a_4490);
        G_4497 = (col_2_8232.get(1) * a_4490);
        Q_4498 = (col_2_8232.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8230) * (x_4499 - cx_2_8230)) + ((y_4500 - cy_2_8231) * (y_4500 - cy_2_8231)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8235 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8235))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8235))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8235))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_SCOL_1027(&self, key_6405: Sym, S_6406: &R<S8>, w3_6407: [f64; 3]) -> Arr<f64> {
        let mut i_6408: i64 = 0;
        let mut h_6409: i64 = 0;
        let mut r_6410: f64 = f64::NAN;
        let mut g_6411: f64 = f64::NAN;
        let mut b_6412: f64 = f64::NAN;
        let mut c_6413: Arr<f64> = <Arr<f64>>::u();
        let mut s_6414: f64 = f64::NAN;
        let mut w_6415: f64 = f64::NAN;
        r_6410 = 0.1;
        g_6411 = 0.1;
        b_6412 = 0.1;
        s_6414 = 1e-7;
        i_6408 = 0;;
        'l1: while (i_6408 < 12) {
            if (S_6406.W_.r().get(i_6408) > 0.02) {
                h_6409 = 0;;
                'l2: while (h_6409 < 3) {
                    'c2: {
                        w_6415 = (S_6406.W_.r().get(i_6408) * vg(&w3_6407, h_6409));;
                        if (w_6415 < 0.01) {
                            break 'c2;
                        }
                        c_6413 = self.f_C_1(&(self.g_SC_5731.dg(self.g_WXN_4055.get(i_6408))).at(h_6409).dg(key_6405));;
                        r_6410 = (r_6410 + (c_6413.get(0) * w_6415));;
                        g_6411 = (g_6411 + (c_6413.get(1) * w_6415));;
                        b_6412 = (b_6412 + (c_6413.get(2) * w_6415));;
                        s_6414 = (s_6414 + w_6415);;
                    }
                    h_6409 = h_6409 + 1;
                }
            }
            i_6408 = i_6408 + 1;
        }
        return Arr::<f64>::of(vec![(r_6410 / s_6414), (g_6411 / s_6414), (b_6412 / s_6414)]);
    }

    fn f_CMIX_1028(&self, a_6416: &Arr<Arr<f64>>, w3_6417: [f64; 3]) -> Arr<f64> {
        let mut i_6418: i64 = 0;
        let mut r_6419: Arr<f64> = <Arr<f64>>::u();
        let mut c_6420: Arr<f64> = <Arr<f64>>::u();
        let mut h_6421: i64 = 0;
        r_6419 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        h_6421 = 0;;
        'l1: while (h_6421 < 3) {
            c_6420 = self.f_C_1(&a_6416.get(h_6421));;
            i_6418 = 0;;
            'l2: while (i_6418 < 3) {
                { let t0 = i_6418; let t1 = r_6419.get(t0); let t2 = (t1 + (c_6420.get(i_6418) * vg(&w3_6417, h_6421))); r_6419.set(t0, t2);  };
                i_6418 = i_6418 + 1;
            }
            h_6421 = h_6421 + 1;
        }
        return r_6419.clone();
    }

    fn f_isG_1030_0(&self, M_6427: &R<S29>, m_6428: f64) -> bool {
        return (((same(m_6428, M_6427.d[24].get()) || same(m_6428, M_6427.d[25].get())) || same(m_6428, M_6427.d[26].get())) || same(m_6428, M_6427.d[27].get()));
    }

    fn f_L_SNOW_1036(&self, S_6499: &R<S8>, M_6500: &R<S29>, w3_6501: [f64; 3]) {
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6502: i64 = 0;
        let mut y_6503: i64 = 0;
        let mut p_6504: i64 = 0;
        let mut o_6505: i64 = 0;
        let mut i_6506: i64 = 0;
        let mut q_6507: f64 = f64::NAN;
        let mut v_6508: f64 = f64::NAN;
        let mut c_6509: Arr<f64> = <Arr<f64>>::u();
        let mut d_6510: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6511: f64 = f64::NAN;
        let mut m_6512: i64 = 0;
        let mut t_6513: f64 = f64::NAN;
        v_6508 = ((S_6499.cov_.get() * 1.16) - 0.08);
        c_6509 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![252.0, 254.0, 255.0]), Arr::of(vec![232.0, 216.0, 240.0]), Arr::of(vec![180.0, 200.0, 248.0])]), w3_6501);
        d_6510 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![200.0, 220.0, 244.0]), Arr::of(vec![184.0, 164.0, 212.0]), Arr::of(vec![132.0, 156.0, 220.0])]), w3_6501);
        sl_6511 = self.f_clamp_2_0((S_6499.W_.r().get(10) * 1.2), 0, 1);
        if (sl_6511 > 0.02) {
            c_6509 = self.f_mix_4(&c_6509, &d_6510, (0.35 * sl_6511));;
        }
        y_6503 = 41;;
        'l1: while (y_6503 < 64) {
            x_6502 = 0;; p_6504 = ((y_6503 * 136) + 548);; i_6506 = (y_6503 * 128);; o_6505 = (i_6506 * 3);;
            'l2: while (x_6502 < 128) {
                'c2: {
                    m_6512 = self.g_B_4029.r().geti(p_6504);;
                    if !((self.f_isG_1030_0(&M_6500, (m_6512 as f64)) || ((m_6512 as f64) == M_6500.d[28].get())) || ((m_6512 as f64) == M_6500.d[29].get())) {
                        break 'c2;
                    }
                    q_6507 = self.f_smooth01_150_1((v_6508 - l_g_NOI_5751.get(i_6506)), (-0.02), 0.07);;
                    if (q_6507 < 0.01) {
                        break 'c2;
                    }
                    t_6513 = (if (((m_6512 as f64) == M_6500.d[26].get()) || ((m_6512 as f64) == M_6500.d[28].get())) { (0.24 * self.f_smooth01_150_1(l_g_NOI_5751.get(i_6506), 0.45, 0.7)) } else { (if ((m_6512 as f64) == M_6500.d[25].get()) { 0.2 } else { 0.04 }) });;
                    { let t0 = o_6505; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_6509.get(0) + ((d_6510.get(0) - c_6509.get(0)) * t_6513)) - (l_g_fb_5.geti(o_6505) as f64)) * q_6507)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6505 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_6509.get(1) + ((d_6510.get(1) - c_6509.get(1)) * t_6513)) - (l_g_fb_5.geti((o_6505 + 1)) as f64)) * q_6507)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6505 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_6509.get(2) + ((d_6510.get(2) - c_6509.get(2)) * t_6513)) - (l_g_fb_5.geti((o_6505 + 2)) as f64)) * q_6507)); l_g_fb_5.set(t6, t8);  };
                }
                x_6502 = x_6502 + 1; p_6504 = p_6504 + 1; i_6506 = i_6506 + 1; o_6505 = (o_6505 + 3);;
            }
            y_6503 = y_6503 + 1;
        }
    }

    fn f_pI_615_2(&self, x_4139: i64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + (x_4139 as f64)) + 548.0);
    }

    fn f_blend_1026_0(&self, o_6402: f64, c_6403: &Arr<f64>, a_6404: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6402; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6403.get(0) - (l_g_fb_5.getif(o_6402) as f64)) * a_6404)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_6402 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6403.get(1) - (l_g_fb_5.getif((o_6402 + 1.0)) as f64)) * a_6404)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_6402 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6403.get(2) - (l_g_fb_5.getif((o_6402 + 2.0)) as f64)) * a_6404)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_WET_1040(&self, S_6553: &R<S8>, M_6554: &R<S29>, w3_6555: [f64; 3], sk_6556: &Arr<f64>, g_6557: &Arr<f64>, kc_6558: &Arr<f64>) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut i_6559: i64 = 0;
        let mut j_6560: i64 = 0;
        let mut p_6561: [f64; 3] = <[f64; 3]>::u();
        let mut x_6562: i64 = 0;
        let mut w_6564: f64 = f64::NAN;
        let mut a_6565: f64 = f64::NAN;
        let mut o_6566: f64 = f64::NAN;
        let mut u_6567: f64 = f64::NAN;
        let mut T_6568: f64 = f64::NAN;
        let mut u_2_9221: f64 = f64::NAN;
        let mut j_2_9223: i64 = 0;
        let mut w_3_9226: f64 = f64::NAN;
        let mut x_3_9228: i64 = 0;
        a_6565 = self.f_clamp_2_0(S_6553.wet_.get(), 0, 1);
        T_6568 = S_6553.T_.get();
        i_6559 = 0;;
        'l1: while (i_6559 < 6) {
            'c1: {
                p_6561 = self.g_PUD_5848.get(i_6559);;
                u_6567 = self.f_clamp_2_0(((a_6565 * 7.0) - (i_6559 as f64)), 0, 1);;
                if (u_6567 < 0.05) {
                    break 'c1;
                }
                j_6560 = (-1);;
                'l2: while (j_6560 < 2) {
                    w_6564 = (((p_6561[2] * u_6567) * (if (j_6560 == 0) { 1.0 } else { 0.62 })) + (0.7 * m::sin((((i_6559 * 3) + j_6560) as f64))));;
                    x_6562 = i64f(m::ceil(((p_6561[0] + ((j_6560 as f64) * 1.5)) - w_6564)));;
                    'l3: while ((x_6562 as f64) <= ((p_6561[0] + ((j_6560 as f64) * 1.5)) + w_6564)) {
                        if ((((x_6562 >= 0) && (x_6562 < 128)) && ((p_6561[1] + (j_6560 as f64)) < 64.0)) && (self.f_isG_1030_0(&M_6554, (self.g_B_4029.r().getif(self.f_pI_615_2(x_6562, (p_6561[1] + (j_6560 as f64)))) as f64)) || ((self.g_B_4029.r().getif(self.f_pI_615_2(x_6562, (p_6561[1] + (j_6560 as f64)))) as f64) == M_6554.d[28].get()))) {
                            o_6566 = ((((p_6561[1] + (j_6560 as f64)) * 128.0) + (x_6562 as f64)) * 3.0);;
                            self.f_blend_1026_0(o_6566, &sk_6556, (if (l_g_ZONE_130.getif((((p_6561[1] + (j_6560 as f64)) * 128.0) + (x_6562 as f64))) != 0) { 0.32 } else { 0.62 }));
                        }
                        x_6562 = x_6562 + 1;
                    }
                    j_6560 = j_6560 + 1;
                }
                if (S_6553.rnf_.get() > 0.1) {
                    u_2_9221 = (((T_6568 * 0.9) + ((i_6559 as f64) * 0.37)) % 1.0);;
                    w_3_9226 = ((u_2_9221 * p_6561[2]) * 0.7);;
                    j_2_9223 = (-1);;
                    'l4: while (j_2_9223 < 2) {
                        x_3_9228 = i64f(m::round((p_6561[0] + ((j_2_9223 as f64) * w_3_9226))));;
                        if (((x_3_9228 >= 0) && (x_3_9228 < 128)) && self.f_isG_1030_0(&M_6554, (self.g_B_4029.r().getif(self.f_pI_615_2(x_3_9228, p_6561[1])) as f64))) {
                            self.f_blend_1026_0((((p_6561[1] * 128.0) + (x_3_9228 as f64)) * 3.0), &g_6557, (0.6 * (1.0 - u_2_9221)));
                        }
                        j_2_9223 = (j_2_9223 + 2);;
                    }
                }
            }
            i_6559 = i_6559 + 1;
        }
    }

    fn f_blend_1026_1(&self, o_6402: i64, c_6403: &Arr<f64>, a_6404: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6402; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6403.get(0) - (l_g_fb_5.geti(o_6402) as f64)) * a_6404)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6402 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6403.get(1) - (l_g_fb_5.geti((o_6402 + 1)) as f64)) * a_6404)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6402 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6403.get(2) - (l_g_fb_5.geti((o_6402 + 2)) as f64)) * a_6404)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_POOL_1050(&self, S_6661: &R<S8>, M_6662: &R<S29>, g_6663: &Arr<f64>, a_6664: f64) {
        let mut x_6665: i64 = 0;
        let mut y_6666: i64 = 0;
        let mut o_6667: i64 = 0;
        let mut q_6668: f64 = f64::NAN;
        let mut u_6669: f64 = f64::NAN;
        y_6666 = 43;;
        'l1: while (y_6666 < 62) {
            x_6665 = 24;; o_6667 = (((y_6666 * 128) + 24) * 3);;
            'l2: while (x_6665 < 120) {
                'c2: {
                    if !self.f_isG_1030_0(&M_6662, (self.g_B_4029.r().geti(self.f_pI_615_1(x_6665, y_6666)) as f64)) {
                        break 'c2;
                    }
                    u_6669 = m::abs(((((x_6665 - 71) as f64) + (((y_6666 - 50) as f64) * 1.2)) / 44.0));;
                    q_6668 = (a_6664 * (1.0 - self.f_smooth01_150_2(u_6669, 0.55, 1)));;
                    if (q_6668 > 0.01) {
                        self.f_blend_1026_1(o_6667, &g_6663, q_6668);
                    }
                }
                x_6665 = x_6665 + 1; o_6667 = (o_6667 + 3);;
            }
            y_6666 = y_6666 + 1;
        }
    }

    fn f_L_LOW_1032(&self, S_6444: &R<S8>, M_6445: &R<S29>, g_6446: &Arr<f64>, a_6447: f64) {
        let l_g_BT_5834 = self.g_BT_5834.sl();
        let l_g_ANGK_5753 = self.g_ANGK_5753.sl();
        let l_g_DSTK_5755 = self.g_DSTK_5755.sl();
        let mut i_6448: i64 = 0;
        let mut j_6449: i64 = 0;
        let mut q_6450: f64 = f64::NAN;
        let mut x_6451: i64 = 0;
        let mut y_6452: i64 = 0;
        let mut p_6453: i64 = 0;
        let mut o_6454: i64 = 0;
        let mut d_6455: f64 = f64::NAN;
        let mut i_2_9153: i64 = 0;
        i_6448 = 0;;
        'l1: while (i_6448 < 256) {
            q_6450 = 1.0;;
            j_6449 = 0;;
            'l2: while (j_6449 < self.g_TRK_5839.len()) {
                q_6450 = (q_6450 * self.f_smooth01_150_1(m::abs(((i_6448 as f64) - self.g_TRK_5839.at(j_6449)[0])), (self.g_TRK_5839.at(j_6449)[1] * 0.4), self.g_TRK_5839.at(j_6449)[1]));;
                j_6449 = j_6449 + 1;
            }
            l_g_BT_5834.set(i_6448, (a_6447 * q_6450));;
            i_6448 = i_6448 + 1;
        }
        y_6452 = 42;;
        'l3: while (y_6452 < 64) {
            x_6451 = 0;; p_6453 = ((y_6452 * 136) + 548);; i_2_9153 = (y_6452 * 128);; o_6454 = (i_2_9153 * 3);;
            'l4: while (x_6451 < 128) {
                'c4: {
                    if !self.f_isG_1030_0(&M_6445, (self.g_B_4029.r().geti(p_6453) as f64)) {
                        break 'c4;
                    }
                    d_6455 = (l_g_BT_5834.get(l_g_ANGK_5753.geti(i_2_9153)) * (1.05 - (l_g_DSTK_5755.get(i_2_9153) / 88.0)));;
                    if (d_6455 > 0.01) {
                        self.f_blend_1026_1(o_6454, &g_6446, d_6455);
                    }
                }
                x_6451 = x_6451 + 1; p_6453 = p_6453 + 1; i_2_9153 = i_2_9153 + 1; o_6454 = (o_6454 + 3);;
            }
            y_6452 = y_6452 + 1;
        }
    }

    fn f_L_CAST_1033(&self, S_6456: &R<S8>, M_6457: &R<S29>, w3_6458: [f64; 3], kc_6459: &Arr<f64>) {
        let mut i_6460: i64 = 0;
        let mut a_6461: R<S23> = <R<S23>>::u();
        let mut x_6462: i64 = 0;
        let mut y_6463: i64 = 0;
        let mut j_6464: i64 = 0;
        let mut c_6466: f64 = f64::NAN;
        let mut w_6467: f64 = f64::NAN;
        let mut z_6469: f64 = f64::NAN;
        let mut al_6470: f64 = f64::NAN;
        let mut o_6471: i64 = 0;
        let mut m_6472: i64 = 0;
        let mut ns_6473: i64 = 0;
        let mut sx_6474: f64 = f64::NAN;
        let mut len_6475: i64 = 0;
        let mut D__6476: f64 = f64::NAN;
        ns_6473 = (self.g_IDS_5728.len() + 3);
        i_6460 = 0;;
        'l1: while (i_6460 < ns_6473) {
            'c1: {
                a_6461 = (if (i_6460 < 5) { S_6456.A_.r().get((self.g_IDS_5728.get(i_6460).0 as f64)) } else { S_6456.C_.r().get((self.g_SMALL_5729.get((i_6460 - 5)).0 as f64)) });;
                if ((tr(a_6461.far_.get()) || (a_6461.x_.get() < -10.0)) || (a_6461.x_.get() > 138.0)) {
                    break 'c1;
                }
                z_6469 = (if (i_6460 < 5) { (self.g_SPEC_5771.dg(a_6461.id_.get())).z_.get() } else { 0.55 });;
                y_6463 = i64f(m::round((self.f_gyat_981_1(a_6461.x_.get()) + { let t0 = a_6461.yo_.get(); if tr(t0) { t0 } else { 0.0 } })));;
                D__6476 = { let t1 = a_6461.fs_.get(); if tr(t1) { t1 } else { 1.0 } };;
                sx_6474 = (((w3_6458[1] * self.f_clamp_2_1(((a_6461.x_.get() - 74.5) / 22.0), (-2.2), 2.2)) - (0.7 * w3_6458[0])) - (0.9 * w3_6458[2]));;
                len_6475 = i64f(m::round(((2.0 + ((7.0 * w3_6458[1]) * S_6456.eg_.get())) + (2.0 * w3_6458[2]))));;
                al_6470 = (((0.3 + (0.14 * w3_6458[1])) * (0.45 + (0.55 * S_6456.eg_.get()))) * (if ((i_6460 < 5) && (a_6461.lift_.get() > 1.0)) { 0.6 } else { 1.0 }));;
                j_6464 = 0;;
                'l2: while (j_6464 < len_6475) {
                    if (((y_6463 + j_6464) + 1) > 63) {
                        break 'l2;
                    }
                    c_6466 = (a_6461.x_.get() + (sx_6474 * (j_6464 as f64)));;
                    w_6467 = ((10.0 * z_6469) * m::sqrt((1.0 - m::sq((((((j_6464 as f64) + 0.3) / ((len_6475 as f64) + 0.6)) * 1.5) - 0.5)))));;
                    x_6462 = i64f(m::ceil((c_6466 - w_6467)));;
                    'l3: while ((x_6462 as f64) <= (c_6466 + w_6467)) {
                        'c3: {
                            if ((x_6462 < 0) || (x_6462 >= 128)) {
                                break 'c3;
                            }
                            m_6472 = self.g_B_4029.r().geti(self.f_pI_615_1(x_6462, (y_6463 + j_6464)));;
                            if !self.f_isG_1030_0(&M_6457, (m_6472 as f64)) {
                                break 'c3;
                            }
                            o_6471 = ((((y_6463 + j_6464) * 128) + x_6462) * 3);;
                            self.f_blend_1026_1(o_6471, &kc_6459, ((al_6470 * (1.0 - ((0.6 * (j_6464 as f64)) / (len_6475 as f64)))) * (if (m::abs(((x_6462 as f64) - c_6466)) > (w_6467 - 1.2)) { 0.5 } else { 1.0 })));
                        }
                        x_6462 = x_6462 + 1;
                    }
                    j_6464 = j_6464 + 1;
                }
            }
            i_6460 = i_6460 + 1;
        }
    }

    fn f_L_TRACK_1037(&self, S_6514: &R<S8>, M_6515: &R<S29>, w3_6516: [f64; 3], dt_6517: f64) {
        let mut i_6518: i64 = 0;
        let mut q_6519: Arr<f64> = <Arr<f64>>::u();
        let mut c_6520: Arr<f64> = <Arr<f64>>::u();
        let mut al_6521: f64 = f64::NAN;
        let mut a_6522: R<S23> = <R<S23>>::u();
        let mut n_6523: bool = false;
        let mut x_6524: i64 = 0;
        let mut i_2_9191: i64 = 0;
        let mut n_2_9193: i64 = 0;
        let mut n_4_9195: i64 = 0;
        c_6520 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![124.0, 156.0, 204.0]), Arr::of(vec![124.0, 104.0, 168.0]), Arr::of(vec![68.0, 96.0, 176.0])]), w3_6516);
        al_6521 = self.f_clamp_2_0(((S_6514.cov_.get() - 0.45) * 3.0), 0, 1);
        i_6518 = 0;;
        'l1: while (i_6518 < 8) {
            a_6522 = (if (i_6518 < 5) { S_6514.A_.r().get((self.g_IDS_5728.get(i_6518).0 as f64)) } else { S_6514.C_.r().get((self.g_SMALL_5729.get((i_6518 - 5)).0 as f64)) });;
            if (a_6522.tk_.get().is_nan()) {
                a_6522.tk_.set(a_6522.x_.get());;
            }
            if ((((S_6514.cov_.get() > 0.55) && (m::abs((a_6522.x_.get() - a_6522.tk_.get())) > (if (i_6518 < 5) { 4.6 } else { 3.4 }))) && !(a_6522.jp_.get() >= 0.0)) && !tr(a_6522.far_.get())) {
                a_6522.tk_.set(a_6522.x_.get());;
                n_2_9193 = (if { let a_ = {  let t0 = !a_6522.tn__.get(); a_6522.tn__.set(t0); t0 }; n_6523 = a_; a_ } { 1 } else { 0 });;
                x_6524 = i64f(m::round(a_6522.x_.get()));;
                if ((x_6524 > 6) && (x_6524 < 122)) {
                    let _ = S_6514.tr_.get().push(Arr::<f64>::of(vec![(x_6524 as f64), (((i64f(m::round((self.f_gyat_981_1((x_6524 as f64)) + { let t1 = a_6522.yo_.get(); if tr(t1) { t1 } else { 0.0 } }))) + 2) + n_2_9193) as f64), ((if (((i_6518 < 5) && (i_6518 != 2)) && (i_6518 != 3)) { 2 } else { 1 }) as f64), 1e-7]));
                }
                if (S_6514.tr_.r().len() > 90) {
                    let _ = S_6514.tr_.r().shift();
                }
            } else {
                if (a_6522.jp_.get() >= 0.0) {
                    a_6522.tk_.set(a_6522.x_.get());;
                }
            }
            i_6518 = i_6518 + 1;
        }
        if (al_6521 < 0.01) {
            if (S_6514.cov_.get() < 0.3) {
                S_6514.tr_.r().set_len(0.0);
            }
            return;
        }
        i_2_9191 = 0;;
        'l2: while (i_2_9191 < S_6514.tr_.r().len()) {
            q_6519 = S_6514.tr_.r().get(i_2_9191);;
            q_6519.set(3, m::min(1.0, (q_6519.get(3) + (dt_6517 * 2.0))));;
            n_4_9195 = 0;;
            'l3: while ((n_4_9195 as f64) < q_6519.get(2)) {
                if self.f_isG_1030_0(&M_6515, (self.g_B_4029.r().getif(self.f_pI_615_0((q_6519.get(0) + (n_4_9195 as f64)), q_6519.get(1))) as f64)) {
                    self.f_blend_1026_0(((((q_6519.get(1) * 128.0) + q_6519.get(0)) + (n_4_9195 as f64)) * 3.0), &c_6520, ((0.75 * al_6521) * q_6519.get(3)));
                }
                n_4_9195 = n_4_9195 + 1;
            }
            i_2_9191 = i_2_9191 + 1;
        }
    }

    fn f_L_WATER_1038(&self, S_6525: &R<S8>, M_6526: &R<S29>, w3_6527: [f64; 3], g_6528: &Arr<f64>, sk_6529: &Arr<f64>) {
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let mut y_6530: i64 = 0;
        let mut x_6531: f64 = f64::NAN;
        let mut a_6532: f64 = f64::NAN;
        let mut b_6533: f64 = f64::NAN;
        let mut h_6534: f64 = f64::NAN;
        let mut T_6535: f64 = f64::NAN;
        let mut i_6536: i64 = 0;
        let mut q_6537: f64 = f64::NAN;
        let mut o_6538: i64 = 0;
        let mut c_6539: f64 = f64::NAN;
        let mut q_3_9201: f64 = f64::NAN;
        let mut a_3_9204: f64 = f64::NAN;
        let mut b_2_9205: f64 = f64::NAN;
        let mut o_3_9208: i64 = 0;
        T_6535 = S_6525.T_.get();
        c_6539 = self.g_SUN_5730.at((if (w3_6527[1] > 0.5) { 1 } else { 0 }))[0];
        y_6530 = 43;;
        'l1: while (y_6530 < 64) {
            h_6534 = ((l_g_WH_5747.get(y_6530) * (1.0 + (0.35 * S_6525.flo_.get()))) + (l_g_WFL_5748.get(y_6530) * S_6525.flo_.get()));;
            i_6536 = 0;;
            'l2: while (i_6536 < 3) {
                'c2: {
                    q_6537 = self.f_hsh_84_0((((y_6530 as f64) * 3.7) + ((i_6536 as f64) * 11.3)));;
                    x_6531 = ((l_g_WC_5746.get(y_6530) + ((((q_6537 * 2.0) - 1.0) * h_6534) * 0.86)) + (1.5 * m::sin(((T_6535 * 0.8) + (y_6530 as f64)))));;
                    a_6532 = (1.4 + ((q_6537 * h_6534) * 0.32));;
                    b_6533 = m::sin((((S_6525.wp_.get() * (1.1 + q_6537)) - ((y_6530 as f64) * 1.1)) + ((i_6536 as f64) * 2.1)));;
                    if (b_6533 < 0.1) {
                        break 'c2;
                    }
                    b_2_9205 = ((b_6533 - 0.1) * 0.62);;
                    o_6538 = i64f(m::ceil((x_6531 - a_6532)));;
                    'l3: while ((o_6538 as f64) <= (x_6531 + a_6532)) {
                        if (((o_6538 >= 0) && (o_6538 < 128)) && ((self.g_B_4029.r().geti(self.f_pI_615_1(o_6538, y_6530)) as f64) == M_6526.d[10].get())) {
                            self.f_blend_1026_1((((y_6530 * 128) + o_6538) * 3), &g_6528, b_2_9205);
                        }
                        o_6538 = o_6538 + 1;
                    }
                }
                i_6536 = i_6536 + 1;
            }
            if ((S_6525.eg_.get() * w3_6527[1]) > 0.05) {
                a_3_9204 = ((1.6 + (((y_6530 - 43) as f64) * 0.22)) + (0.7 * m::sin(((T_6535 * 2.0) + ((y_6530 as f64) * 1.7)))));;
                q_3_9201 = (l_g_WC_5746.get(y_6530) + (0.4 * (74.5 - l_g_WC_5746.get(y_6530))));;
                o_3_9208 = i64f(m::ceil((q_3_9201 - a_3_9204)));;
                'l4: while ((o_3_9208 as f64) <= (q_3_9201 + a_3_9204)) {
                    if ((self.g_B_4029.r().geti(self.f_pI_615_1(o_3_9208, y_6530)) as f64) == M_6526.d[10].get()) {
                        self.f_blend_1026_1((((y_6530 * 128) + o_3_9208) * 3), &g_6528, ((0.75 * S_6525.eg_.get()) * w3_6527[1]));
                    }
                    o_3_9208 = o_3_9208 + 1;
                }
            }
            y_6530 = y_6530 + 1;
        }
    }

    fn f_L_FLOOD_1039(&self, S_6541: &R<S8>, M_6542: &R<S29>, g_6543: &Arr<f64>) {
        let l_g_WH_5747 = self.g_WH_5747.sl();
        let l_g_WC_5746 = self.g_WC_5746.sl();
        let l_g_WFR_5749 = self.g_WFR_5749.sl();
        let l_g_WFL_5748 = self.g_WFL_5748.sl();
        let mut i_6544: i64 = 0;
        let mut x_6545: f64 = f64::NAN;
        let mut y_6546: i64 = 0;
        let mut u_6547: f64 = f64::NAN;
        let mut o_6548: i64 = 0;
        let mut T_6549: f64 = f64::NAN;
        let mut h_6550: f64 = f64::NAN;
        let mut w_6551: f64 = f64::NAN;
        let mut j_6552: i64 = 0;
        let mut i_2_9209: i64 = 0;
        let mut y_3_9212: i64 = 0;
        let mut j_3_9217: i64 = 0;
        let mut o_3_9219: i64 = 0;
        T_6549 = S_6541.T_.get();
        if (S_6541.flo_.get() < 0.3) {
            return;
        }
        i_6544 = 0;;
        'l1: while (i_6544 < 16) {
            u_6547 = (((T_6549 * (0.32 + (0.1 * self.f_hsh_84_1(i_6544)))) + self.f_hsh_84_0(((i_6544 as f64) * 5.3))) % 1.0);;
            y_6546 = i64f(m::round((51.0 + ((13.0 * u_6547) * u_6547))));;
            h_6550 = (l_g_WH_5747.get(y_6546) * 1.35);;
            x_6545 = (l_g_WC_5746.get(y_6546) + (((((if (self.f_hsh_84_0(((i_6544 as f64) * 2.9)) < 0.5) { (-1) } else { 1 }) as f64) * self.f_hsh_84_0(((i_6544 as f64) * 7.7))) * (h_6550 + (l_g_WFR_5749.get(y_6546) * S_6541.flo_.get()))) * (0.4 + (0.6 * u_6547))));;
            w_6551 = (2.0 + (6.0 * u_6547));;
            j_6552 = 0;;
            'l2: while ((j_6552 as f64) < w_6551) {
                o_6548 = i64f(m::round((x_6545 + (j_6552 as f64))));;
                if ((((o_6548 >= 0) && (o_6548 < 128)) && (y_6546 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_1(o_6548, y_6546)) as f64) == M_6542.d[10].get())) {
                    self.f_blend_1026_1((((y_6546 * 128) + o_6548) * 3), &g_6543, ((0.6 * S_6541.flo_.get()) * m::sin((((j_6552 as f64) / w_6551) * 3.141592653589793))));
                }
                j_6552 = j_6552 + 1;
            }
            i_6544 = i_6544 + 1;
        }
        y_3_9212 = 52;;
        'l3: while (y_3_9212 < 64) {
            j_3_9217 = 0;;
            'l4: while (j_3_9217 < 2) {
                o_3_9219 = i64f(m::round((if (j_3_9217 != 0) { ((l_g_WC_5746.get(y_3_9212) + (l_g_WH_5747.get(y_3_9212) * (1.0 + (0.35 * S_6541.flo_.get())))) + (l_g_WFR_5749.get(y_3_9212) * S_6541.flo_.get())) } else { ((l_g_WC_5746.get(y_3_9212) - (l_g_WH_5747.get(y_3_9212) * (1.0 + (0.35 * S_6541.flo_.get())))) - (l_g_WFL_5748.get(y_3_9212) * S_6541.flo_.get())) })));;
                i_2_9209 = (-2);;
                'l5: while (i_2_9209 < 3) {
                    if (((((o_3_9219 + i_2_9209) > 0) && ((o_3_9219 + i_2_9209) < 128)) && ((self.g_B_4029.r().geti(self.f_pI_615_1((o_3_9219 + i_2_9209), y_3_9212)) as f64) == M_6542.d[10].get())) && (m::sin(((((T_6549 * 1.6) + ((y_3_9212 as f64) * 1.3)) + (i_2_9209 as f64)) + (j_3_9217 as f64))) > (-0.3))) {
                        self.f_blend_1026_1(((((y_3_9212 * 128) + o_3_9219) + i_2_9209) * 3), &g_6543, (0.5 * S_6541.flo_.get()));
                    }
                    i_2_9209 = i_2_9209 + 1;
                }
                j_3_9217 = j_3_9217 + 1;
            }
            y_3_9212 = y_3_9212 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_L_BEAM_1031(&self, S_6429: &R<S8>, M_6430: &R<S29>, w3_6431: [f64; 3], g_6432: &Arr<f64>, a_6433: f64) {
        let l_g_BT_5834 = self.g_BT_5834.sl();
        let l_g_ANGD_5752 = self.g_ANGD_5752.sl();
        let l_g_DSTD_5754 = self.g_DSTD_5754.sl();
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6434: i64 = 0;
        let mut j_6435: i64 = 0;
        let mut u_6436: f64 = f64::NAN;
        let mut T_6437: f64 = f64::NAN;
        let mut x_6438: i64 = 0;
        let mut y_6439: i64 = 0;
        let mut o_6440: i64 = 0;
        let mut p_6441: i64 = 0;
        let mut q_6442: f64 = f64::NAN;
        let mut d_6443: f64 = f64::NAN;
        let mut i_2_9142: i64 = 0;
        let mut i_3_9143: i64 = 0;
        let mut u_3_9145: f64 = f64::NAN;
        let mut d_3_9147: f64 = f64::NAN;
        let mut q_3_9149: f64 = f64::NAN;
        T_6437 = S_6429.T_.get();
        i_6434 = 0;;
        'l1: while (i_6434 < 256) {
            l_g_BT_5834.seti(i_6434, 0);;
            i_6434 = i_6434 + 1;
        }
        j_6435 = 0;;
        'l2: while (j_6435 < 5) {
            u_6436 = (((62 + (j_6435 * 27)) as f64) + (9.0 * m::sin(((T_6437 * 0.16) + ((j_6435 as f64) * 1.8)))));;
            d_6443 = (4.2 + (((j_6435 % 3) as f64) * 1.5));;
            q_6442 = (a_6433 * (0.62 + (0.38 * m::sin(((T_6437 * 0.27) + ((j_6435 as f64) * 2.3))))));;
            i_2_9142 = i64f(m::floor((u_6436 - 13.0)));;
            'l3: while ((i_2_9142 as f64) < (u_6436 + 13.0)) {
                if ((i_2_9142 > 0) && (i_2_9142 < 256)) {
                    { let t0 = i_2_9142; let t1 = l_g_BT_5834.get(t0); let t2 = (t1 + (q_6442 * (1.0 - self.f_smooth01_150_1(m::abs(((i_2_9142 as f64) - u_6436)), (d_6443 - 2.0), (d_6443 + 2.0))))); l_g_BT_5834.set(t0, t2);  };
                }
                i_2_9142 = i_2_9142 + 1;
            }
            j_6435 = j_6435 + 1;
        }
        y_6439 = 4;;
        'l4: while (y_6439 < 60) {
            x_6438 = 0;; p_6441 = ((y_6439 * 136) + 548);; i_3_9143 = (y_6439 * 128);; o_6440 = (i_3_9143 * 3);;
            'l5: while (x_6438 < 128) {
                'c5: {
                    q_3_9149 = l_g_BT_5834.get(l_g_ANGD_5752.geti(i_3_9143));;
                    if (q_3_9149 < 0.01) {
                        break 'c5;
                    }
                    d_3_9147 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6441));;
                    if ((d_3_9147 >= 3.7) || (d_3_9147 < 0.05)) {
                        break 'c5;
                    }
                    u_3_9145 = l_g_DSTD_5754.get(i_3_9143);;
                    q_3_9149 = (q_3_9149 * ((self.f_smooth01_150_4(u_3_9145, 5, 16) * (1.0 - (u_3_9145 / 118.0))) * (if (d_3_9147 < 0.8) { 0.35 } else { (if self.f_isG_1030_0(&M_6430, (self.g_B_4029.r().geti(p_6441) as f64)) { 1.15 } else { 0.85 }) })));;
                    if (l_g_ZONE_130.geti(i_3_9143) != 0) {
                        q_3_9149 = (q_3_9149 * 0.5);;
                    }
                    { let t3 = o_6440; let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6432.get(0) - (l_g_fb_5.geti(o_6440) as f64)) * q_3_9149)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6440 + 1); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((g_6432.get(1) - (l_g_fb_5.geti((o_6440 + 1)) as f64)) * q_3_9149)); l_g_fb_5.set(t6, t8);  };
                    { let t9 = (o_6440 + 2); let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((g_6432.get(2) - (l_g_fb_5.geti((o_6440 + 2)) as f64)) * q_3_9149)); l_g_fb_5.set(t9, t11);  };
                }
                x_6438 = x_6438 + 1; p_6441 = p_6441 + 1; i_3_9143 = i_3_9143 + 1; o_6440 = (o_6440 + 3);;
            }
            y_6439 = y_6439 + 1;
        }
    }

    fn f_L_SHADE_1034(&self, S_6477: &R<S8>, a_6478: f64) {
        let l_g_SHT_5836 = self.g_SHT_5836.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6479: i64 = 0;
        let mut y_6480: i64 = 0;
        let mut o_6481: i64 = 0;
        let mut q_6482: f64 = f64::NAN;
        let mut x_2_9173: i64 = 0;
        x_6479 = 0;;
        'l1: while (x_6479 < 760) {
            { let t0 = x_6479; let t1 = (1.0 - (a_6478 * (1.0 - self.f_smooth01_150_1(m::sin(((((((x_6479 as f64) / 5.0) - 10.0) - (S_6477.T_.get() * 7.0)) * 6.283185307179586) / 92.0)), (-0.2), 0.35)))); l_g_SHT_5836.set(t0, t1); };
            x_6479 = x_6479 + 1;
        }
        y_6480 = 0;;
        'l2: while (y_6480 < 64) {
            x_2_9173 = 0;; o_6481 = ((y_6480 * 128) * 3);;
            'l3: while (x_2_9173 < 128) {
                'c3: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_6480 * 136) + x_2_9173) + 548))) < 0.95) {
                        break 'c3;
                    }
                    q_6482 = l_g_SHT_5836.get((((5 * x_2_9173) + 100) - (2 * (y_6480 - 14))));;
                    { let t2 = o_6481; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_6482); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6481 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_6482); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6481 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (0.25 + (0.75 * q_6482))); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9173 = x_2_9173 + 1; o_6481 = (o_6481 + 3);;
            }
            y_6480 = y_6480 + 1;
        }
    }

    fn f_blend_1026_2(&self, o_6402: i64, c_6403: [f64; 3], a_6404: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6402; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6403[0] - (l_g_fb_5.geti(o_6402) as f64)) * a_6404)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6402 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6403[1] - (l_g_fb_5.geti((o_6402 + 1)) as f64)) * a_6404)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6402 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6403[2] - (l_g_fb_5.geti((o_6402 + 2)) as f64)) * a_6404)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_STAR_1048(&self, S_6645: &R<S8>, M_6646: &R<S29>, a_6647: f64) {
        let mut i_6648: i64 = 0;
        let mut x_6649: i64 = 0;
        let mut y_6650: i64 = 0;
        i_6648 = 0;;
        'l1: while (i_6648 < 22) {
            x_6649 = (44 + i64f(m::floor((self.f_hsh_84_0(((i_6648 as f64) * 3.1)) * 62.0))));;
            y_6650 = (2 + i64f(m::floor((self.f_hsh_84_0((((i_6648 as f64) * 7.7) + 2.0)) * 28.0))));;
            if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_6649, y_6650))) < 0.1) {
                self.f_blend_1026_2((((y_6650 * 128) + x_6649) * 3), [240.0, 246.0, 255.0], (a_6647 * (0.5 + (0.35 * m::sin(((S_6645.T_.get() * 0.7) + ((i_6648 * 2) as f64)))))));
            }
            i_6648 = i_6648 + 1;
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

    fn f_make_595(&self, c_3777: &R<S55>) -> R<S22> {
        let mut f_3778: R<S22> = <R<S22>>::u();
        f_3778 = R::new(S22 { m_: JC::new(<R<S56>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(221)) { 1.0 } else { (if (c_3777.size_.get() == Sym(219)) { 0.66 } else { (if (c_3777.size_.get() == Sym(222)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_cl_590_0(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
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
        let mut i_2_7909: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7909 = (K_3783 - 1);;
        'l2: while (i_2_7909 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7909) * ((i_2_7909 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7909);;
            o_3795.set(i_2_7909, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7909 = i_2_7909 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(223) } };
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

    fn f_cl_590_1(&self, v_3736: f64, a_3737: i64, b_3738: i64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > (b_3738 as f64)) { (b_3738 as f64) } else { v_3736 }) });
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: f64, b_3738: i64) -> f64 {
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
        let mut j_2_7893: i64 = 0;
        let mut f_2_7894: f64 = f64::NAN;
        let mut g_2_7895: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7894 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7895 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7893 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7894)) + (l_g_NZ_3703.get((a_3745 + j_2_7893)) * f_2_7894)) * (1.0 - g_2_7895)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7894)) + (l_g_NZ_3703.get((b_3746 + j_2_7893)) * f_2_7894)) * g_2_7895));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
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
        let mut m_3824: R<S56> = <R<S56>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_7912: i64 = 0;
        let mut y_3_7913: i64 = 0;
        let mut y_4_7914: i64 = 0;
        let mut y_5_7915: i64 = 0;
        let mut y_6_7916: i64 = 0;
        let mut x_3_7918: i64 = 0;
        let mut x_4_7919: i64 = 0;
        let mut x_5_7920: i64 = 0;
        let mut d_3_7922: f64 = f64::NAN;
        let mut c_3_7924: i64 = 0;
        let mut c_4_7925: i64 = 0;
        let mut c_5_7926: i64 = 0;
        let mut b_3_7928: f64 = f64::NAN;
        let mut a_3_7930: f64 = f64::NAN;
        let mut a_4_7931: f64 = f64::NAN;
        let mut i_3_7933: i64 = 0;
        let mut i_4_7934: i64 = 0;
        let mut i_5_7935: i64 = 0;
        let mut p_3_7937: i64 = 0;
        let mut p_4_7938: f64 = f64::NAN;
        let mut j_3_7940: i64 = 0;
        let mut j_4_7941: i64 = 0;
        let mut q_3_7943: i64 = 0;
        let mut q_4_7944: f64 = f64::NAN;
        let mut g_3_7946: i64 = 0;
        let mut g_4_7947: f64 = f64::NAN;
        let mut g_5_7948: f64 = f64::NAN;
        let mut g_6_7949: f64 = f64::NAN;
        let mut g_7_7950: f64 = f64::NAN;
        let mut g_8_7951: f64 = f64::NAN;
        let mut e_3_7953: f64 = f64::NAN;
        let mut e_4_7954: R<S57> = <R<S57>>::u();
        let mut hi_3_7957: f64 = f64::NAN;
        let mut lo_3_7959: f64 = f64::NAN;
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
                g_3_7946 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_7946, (a_3813 / d_3816));;
                    H_3822.set(g_3_7946, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_7946, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_7953 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_7953 > 1.01) {
            i_3_7933 = 0;;
            'l5: while (i_3_7933 < A_3821.len()) {
                { let t0 = i_3_7933; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_7933) - 0.45) * e_3_7953)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7933; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_7933) - 0.4) * e_3_7953)), 0, 1); U_3823.set(t2, t3); };
                i_3_7933 = i_3_7933 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S56 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S57>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7918 = 0;;
        'l6: while (x_3_7918 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7918; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7918; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7912 = 0;;
            'l7: while (y_2_7912 < h_3806) {
                if (A_3821.get(((((y_2_7912 + 1) * s_3807) + x_3_7918) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7918) < 0) {
                        m_3824.ty_.r().seti(x_3_7918, y_2_7912);;
                    }
                    m_3824.by_.r().seti(x_3_7918, y_2_7912);;
                }
                y_2_7912 = y_2_7912 + 1;
            }
            x_3_7918 = x_3_7918 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S57>>::of(vec![]));;
        i_4_7934 = 0;;
        'l8: while (i_4_7934 < 2) {
            c_3_7924 = 0;; y_3_7913 = 1;;
            'l9: while (y_3_7913 <= h_3806) {
                if (A_3821.get(((y_3_7913 * s_3807) + (if (i_4_7934 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7924 = c_3_7924 + 1;
                }
                y_3_7913 = y_3_7913 + 1;
            }
            q_3_7943 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7934; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7924 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_7924 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7954 = R::new(S57 { p_: JC::new(Ta::<i32>::new(((q_3_7943 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7943 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7943 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7943 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_7954.clone());
            d_3_7922 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7934 * 40) as f64));;
            x_4_7919 = 0;;
            'l10: while (x_4_7919 < q_3_7943) {
                u_3802 = (((x_4_7919 as f64) + 0.5) / (q_3_7943 as f64));;
                j_3_7940 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7919 as f64) * 1.35)))));;
                if (i_4_7934 != 0) {
                    j_3_7940 = ((w_3805 - 1) - j_3_7940);;
                }
                g_4_7947 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7930 = self.f_cl_590_2((m::pow(g_4_7947, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7919 as f64) * 0.17) / sx_3803) + d_3_7922), 3.0) * 2.0) + self.f_nz_591(((((x_4_7919 as f64) * 0.45) / sx_3803) + d_3_7922), 9.0))))), 0.05, 1);;
                a_4_7931 = (1.0 - ((1.0 - a_3_7930) * m::min(1.0, ((x_4_7919 as f64) / 3.0))));;
                b_3_7928 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7919 as f64) * 0.09) / sx_3803) + d_3_7922), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7914 = (h_3806 - 1);;
                'l11: while (y_4_7914 >= 0) {
                    if (A_3821.get(((((y_4_7914 + 1) * s_3807) + j_3_7940) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7914 as f64);;
                        }
                        lo_3826 = (y_4_7914 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7914 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7914 = y_4_7914 - 1;
                }
                if ((x_4_7919 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7919 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_7954.m_.r().set(x_4_7919, (0.85 * m::min(1.0, (((x_4_7919 + 1) as f64) / 4.0))));;
                y_5_7915 = 0;;
                'l12: while (y_5_7915 < h_3806) {
                    'c12: {
                        g_5_7948 = (b_3_7928 + ((((y_5_7915 as f64) + 0.5) - b_3_7928) / (if ((y_5_7915 as f64) < b_3_7928) { a_4_7931 } else { (0.2 + (0.8 * a_4_7931)) })));;
                        p_3_7937 = i64f(m::floor(g_5_7948));;
                        if (((p_3_7937 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7937 > (-5))) {
                            p_3_7937 = 0;;
                        }
                        c_4_7925 = ((y_5_7915 * q_3_7943) + x_4_7919);;
                        if ((p_3_7937 < 0) || (p_3_7937 >= h_3806)) {
                            e_4_7954.k_.r().seti(c_4_7925, 0);;
                            break 'c12;
                        }
                        e_4_7954.p_.r().seti(c_4_7925, ((p_3_7937 * w_3805) + j_3_7940));;
                        g_6_7949 = ((0.5 + (self.f_nz_591((((((x_4_7919 as f64) * 0.1) / sx_3803) + ((y_5_7915 as f64) * 0.05)) + d_3_7922), ((((y_5_7915 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7919 as f64) * 0.31) / sx_3803) + d_3_7922), ((((y_5_7915 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_7954.k_.get(); let t15 = c_4_7925; let t16 = self.f_cl_590_1((((g_6_7949 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7937 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_7954.k_.get(); let t18 = c_4_7925; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_7919 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7950 = self.f_cl_590_1((((p_3_7937 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_7954.v_.get(); let t22 = c_4_7925; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_7950)) + (0.4 * self.f_nz_591(((((x_4_7919 as f64) * 0.13) / sx_3803) + d_3_7922), ((((y_5_7915 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7934 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7915 = y_5_7915 + 1;
                }
                x_4_7919 = x_4_7919 + 1;
            }
            i_4_7934 = i_4_7934 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7935 = 0;;
        'l13: while (i_5_7935 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7935)) {
                y_6_7916 = 0;;
                'l14: while (y_6_7916 < h_3806) {
                    'c14: {
                        x_5_7920 = 0;;
                        'l15: while ((x_5_7920 < w_3805) && (A_3821.get((((y_6_7916 + 1) * s_3807) + (if (i_5_7935 != 0) { (w_3805 - x_5_7920) } else { (x_5_7920 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7916 * w_3805) + (if (i_5_7935 != 0) { ((w_3805 - 1) - x_5_7920) } else { x_5_7920 })), 1);;
                            x_5_7920 = x_5_7920 + 1;
                        }
                        if (x_5_7920 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7941 = 0;;
                        'l16: while ((j_4_7941 < 26) && ((x_5_7920 + j_4_7941) < w_3805)) {
                            c_5_7926 = (if (i_5_7935 != 0) { (((w_3805 - 1) - x_5_7920) - j_4_7941) } else { (x_5_7920 + j_4_7941) });;
                            g_8_7951 = ((0.45 + (self.f_nz_591(((((c_5_7926 as f64) * 0.09) / sx_3803) + ((i_5_7935 * 40) as f64)), ((((y_6_7916 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7926 as f64) * 0.3) / sx_3803), ((((y_6_7916 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7916 * w_3805) + c_5_7926); let t26 = m::max(m_3824.F_.r().get(((y_6_7916 * w_3805) + c_5_7926)), (1.0 - self.f_cl_590_1((((j_4_7941 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_7951, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7916 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7926 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_7916 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7941 = j_4_7941 + 1;
                        }
                    }
                    y_6_7916 = y_6_7916 + 1;
                }
            }
            i_5_7935 = i_5_7935 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7938 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_7944 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7938) + (((v3_3801 - 0.5) * q_4_7944) * 0.4)));;
        lo_3_7959 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_7957 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_7959 = { let a_ = f_3796.rest_.get(); hi_3_7957 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_7959, hi_3_7957))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S56> = <R<S56>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_7960: f64 = f64::NAN;
        let mut p_2_7961: i64 = 0;
        let mut p_3_7962: f64 = f64::NAN;
        let mut p_4_7963: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7964: i64 = 0;
        let mut a_3_7965: f64 = f64::NAN;
        let mut u_2_7966: f64 = f64::NAN;
        let mut u_3_7967: f64 = f64::NAN;
        let mut u_4_7968: f64 = f64::NAN;
        let mut i_3_7970: i64 = 0;
        let mut k_3_7972: f64 = f64::NAN;
        let mut k_4_7973: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7960 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_7960 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7960) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_7960);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_7960);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_7960 < 0.004)) {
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
        if ((w_2_7960 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_7960 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_7964 = 0;;
            'l1: while (a_2_7964 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_7964 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_7961 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_7961 > 0) && ((p_2_7961 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_7961) - m_3838.ty_.r().geti(p_2_7961)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7964 = a_2_7964 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_7962 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_7962) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_7962) as f64)) + (((m_3838.by_.r().getif(p_3_7962) - m_3838.ty_.r().getif(p_3_7962)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_7965 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_7963 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_7963 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7970 = 0;;
            'l2: while (i_3_7970 < p_4_7963.len()) {
                'c2: {
                    u_2_7966 = (f_3830.ub_.get() - p_4_7963.at(i_3_7970)[0]);;
                    if (u_2_7966 < 0.0) {
                        break 'c2;
                    }
                    u_3_7967 = ((if (u_2_7966 < 0.07) { (u_2_7966 / 0.07) } else { m::exp(((-(u_2_7966 - 0.07)) * 4.2)) }) * p_4_7963.at(i_3_7970)[1]);;
                    if (u_3_7967 >= a_3_7965) {
                        a_3_7965 = u_3_7967;;
                        {  let t16 = ((if (((i_3_7970 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_7970) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_7970 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_7970 = i_3_7970 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_7968 = ((f_3830.ub_.get() - p_4_7963.at(1)[0]) - 0.03);;
                k_3_7972 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_7968 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_7968 < k_3_7972) { 1.0 } else { m::exp(((-(u_4_7968 - k_3_7972)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7973 = (self.f_cl_590_1(((w_2_7960 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_7965 < 0.02) { 1e-9 } else { (a_3_7965 * k_4_7973) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7973)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_anon_1053(&self, M_6683: &R<S29>) {
        self.g_SKYM__5864.r().setif(M_6683.d[30].get(), 1);;
    }

    fn f_anon_1054(&self, M_6683: &R<S29>) {
        self.g_SKYM__5864.r().setif(M_6683.d[6].get(), 1);;
    }

    fn f_anon_1055(&self, M_6683: &R<S29>) {
        self.g_SKYM__5864.r().setif(M_6683.d[31].get(), 1);;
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
        let mut u_2_7990: f64 = f64::NAN;
        let mut u_4_7992: f64 = f64::NAN;
        let mut n_2_7994: i64 = 0;
        let mut n_3_7995: i64 = 0;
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
                n_2_7994 = 0;;
                'l3: while (n_2_7994 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_7994), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_7994) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_7994) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_7994) * hw_3877[2])));;
                    n_2_7994 = n_2_7994 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_7990 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_7990)) + (self.f_lum_601(&b_3886) * u_2_7990)));;
                    n_3_7995 = 0;;
                    'l4: while (n_3_7995 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_7995) * (1.0 - u_2_7990)) + (b_3886.get(n_3_7995) * u_2_7990)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_7995); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_7995))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_7995 = n_3_7995 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_7992 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_7992)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_7992)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_7992)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S22>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S56> = <R<S56>>::u();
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
        let mut q_2_7977: f64 = f64::NAN;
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
                    q_2_7977 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_7977) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_7977 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_7977 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_7977 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_7977) * a_3862) + (H_3849.getf((q_2_7977 + 1.0)) * b_3863)) + (H_3849.getf((q_2_7977 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_7977 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_7977) * a_3862) + (U_3850.getf((q_2_7977 + 1.0)) * b_3863)) + (U_3850.getf((q_2_7977 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_7977 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut m_3897: R<S56> = <R<S56>>::u();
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
        let mut m_3919: R<S56> = <R<S56>>::u();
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
        let mut lean_2_8013: f64 = f64::NAN;
        let mut run_2_8014: i64 = 0;
        let mut x_3_8016: i64 = 0;
        let mut k_3_8018: i64 = 0;
        let mut k_4_8019: f64 = f64::NAN;
        let mut k_5_8020: i64 = 0;
        let mut k_6_8021: i64 = 0;
        let mut k_7_8022: i64 = 0;
        let mut y0_3_8024: f64 = f64::NAN;
        let mut g_3_8026: f64 = f64::NAN;
        let mut n_3_8028: f64 = f64::NAN;
        let mut y_3_8031: f64 = f64::NAN;
        let mut y_4_8032: i64 = 0;
        let mut v_3_8034: f64 = f64::NAN;
        let mut v_4_8035: f64 = f64::NAN;
        let mut xx_2_8036: f64 = f64::NAN;
        let mut d_2_8037: i64 = 0;
        let mut i_3_8039: i64 = 0;
        let mut bn_3_8041: i64 = 0;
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
        x_3_8016 = best_3939;;
        k_3_8018 = (x_3_8016 - X_3915);;
        y0_3_8024 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8018) as f64));;
        g_3_8026 = self.f_gnd_603_0(&f_3914, x_3_8016);;
        f_3914.bx_.set((x_3_8016 as f64));;
        f_3914.by_.set(y0_3_8024);;
        n_3_8028 = (g_3_8026 - y0_3_8024);;
        lean_2_8013 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8034 = 0.0;;
        run_2_8014 = 0;;
        xx_3941 = (x_3_8016 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8031 = (y0_3_8024 - 3.0);;
        'l3: while (y_3_8031 < g_3_8026) {
            if ({ let o_ = run_2_8014; run_2_8014 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8016 as f64))) > (3.0 + (n_3_8028 * 0.2))) { (if (xx_3941 > (x_3_8016 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8019 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8034 = (((d_3928 as f64) * (if (k_4_8019 < 0.3) { 0.2 } else { (if (k_4_8019 < 0.65) { 0.5 } else { (if (k_4_8019 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8013);;
                run_2_8014 = (if ((v_3_8034 * v_3_8034) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8034), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8020 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8031, (if (y_3_8031 < y0_3_8024) { (0.35 + (0.2 * ((y_3_8031 - y0_3_8024) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8020 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8020 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8020) {
                    self.f_put_606(bn_3932, y_3_8031, (if (y_3_8031 < y0_3_8024) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8020 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8031, v_3_8034]);
            y_3_8031 = y_3_8031 + 1.0;
        }
        bn_3_8041 = (if (n_3_8028 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8039 = 0;;
        'l5: while (i_3_8039 < bn_3_8041) {
            'c5: {
                k_6_8021 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8039 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8041 as f64))) * n_3_8028))));;
                if (k_6_8021 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8021)[0];;
                by_3934 = S_3937.at(k_6_8021)[1];;
                d_2_8037 = (if ((i_3_8039 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8037 = (-d_2_8037);;
                }
                len_3935 = m::min(((g_3_8026 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8028)))) as f64));;
                v_4_8035 = ((d_2_8037 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8036 = (bx_3933 + (d_2_8037 as f64));;
                y_4_8032 = 1;;
                'l6: while ((y_4_8032 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8036)), (by_3934 + (y_4_8032 as f64)), (0.72 - ((0.5 * (y_4_8032 as f64)) / len_3935)), &f_3914);
                    k_7_8022 = i64f(m::round(xx_2_8036));;
                    xx_2_8036 = (xx_2_8036 + (v_4_8035 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8036)) - k_7_8022)).abs() > 1) && ((y_4_8032 as f64) < len_3935)) {
                        self.f_put_606((k_7_8022 + d_2_8037), (by_3934 + (y_4_8032 as f64)), (0.66 - ((0.5 * (y_4_8032 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8032 = y_4_8032 + 1;
                }
            }
            i_3_8039 = i_3_8039 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6743: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6743 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6743; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6743) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6743 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6743 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6743 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6743 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8049: f64 = f64::NAN;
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
                    q_2_8049 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8049)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8049)), (hb_3965 + ((246.0 - hb_3965) * q_2_8049)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S22>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S56> = <R<S56>>::u();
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
        let mut E_4005: R<S57> = <R<S57>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8051: f64 = f64::NAN;
        let mut R_2_8052: f64 = f64::NAN;
        let mut x_3_8055: f64 = f64::NAN;
        let mut x_4_8056: f64 = f64::NAN;
        let mut v_3_8058: f64 = f64::NAN;
        let mut v_4_8059: f64 = f64::NAN;
        let mut v_5_8060: f64 = f64::NAN;
        let mut v_6_8061: f64 = f64::NAN;
        let mut v_7_8062: f64 = f64::NAN;
        let mut v_8_8063: f64 = f64::NAN;
        let mut y_3_8065: f64 = f64::NAN;
        let mut y_4_8066: f64 = f64::NAN;
        let mut E_2_8068: R<S57> = <R<S57>>::u();
        let mut q_2_8069: f64 = f64::NAN;
        let mut p_3_8071: f64 = f64::NAN;
        let mut j_3_8074: f64 = f64::NAN;
        let mut i_3_8078: f64 = f64::NAN;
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
            R_2_8052 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8058 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8052);;
                if (v_3_8058 > 0.0) {
                    v_3_8058 = (v_3_8058 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8058) * v_3_8058)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8065 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8065 < h_3985) && ((y_3_8065 + Y_3987) < f_3974.y1_.get())) && ((y_3_8065 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8065 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8055 = xa_4000;;
            'l4: while (x_3_8055 < xb_4001) {
                'c4: {
                    e_2_8051 = 0.0;;
                    if ((x_3_8055 < 0.0) || (x_3_8055 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8055 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8055 < 0.0) { (((y_3_8065 * L_4006) - 1.0) - x_3_8055) } else { (((y_3_8065 * M_4007) + x_3_8055) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8051 = E_4005.m_.r().getf((if (x_3_8055 < 0.0) { (-1.0 - x_3_8055) } else { (x_3_8055 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8065 * w_3984) + x_3_8055);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8055 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8055));;
                            } else {
                                if (x_3_8055 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8055 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8065 + Y_3987) * bw_3976) + x_3_8055) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8059 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8051 != 0.0) {
                        v_4_8059 = (v_4_8059 + ((E_4005.v_.r().getf(q_3997) - v_4_8059) * e_2_8051));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8055 + 50.0)) * m_3982.gy_.r().getf(y_3_8065));;
                        v_4_8059 = (v_4_8059 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8059))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8060 = ((((i64f(m::floor(((v_4_8059 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8060 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8060 = 7.99;;
                        }
                        k_3996 = (v_5_8060 - ((i32f(v_5_8060) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8060) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8059) | i32i(0));;
                        v_4_8059 = (v_4_8059 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8059 } else { (if (v_4_8059 > 0.68) { ((v_4_8059 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8061 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8061 = (v_6_8061 + ((hz_4010.get(0) - v_6_8061) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8061 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8062 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8062 = (v_7_8062 + ((hz_4010.get(1) - v_7_8062) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8062 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8063 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8063 = (v_8_8063 + ((hz_4010.get(2) - v_8_8063) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8063 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8055 = x_3_8055 + 1.0;
            }
            y_3_8065 = y_3_8065 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8066 = f_3974.y0_.get();;
            'l5: while (y_4_8066 < Y_3987) {
                x_4_8056 = f_3974.x0_.get();;
                'l6: while (x_4_8056 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8071 = (x_4_8056 - (X_3986 as f64));;
                        if ((p_3_8071 < (-L_4006)) || (p_3_8071 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8071 < 0.0) || (p_3_8071 >= w_3984)) {
                            E_2_8068 = m_3982.en_.r().get((if (p_3_8071 < 0.0) { 0 } else { 1 }));;
                            q_2_8069 = (if (p_3_8071 < 0.0) { (-1.0 - p_3_8071) } else { (p_3_8071 - w_3984) });;
                            if ((E_2_8068.k_.r().getf(q_2_8069) * m_3982.a_.r().get(E_2_8068.p_.r().getif(q_2_8069))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8071) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8074 = (((y_4_8066 * bw_3976) + x_4_8056) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8074 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8078 = (((Y_3987 * bw_3976) + x_4_8056) * 3.0);;
                        buf_3975.setif(j_3_8074, buf_3975.getif(i_3_8078));;
                        buf_3975.setif((j_3_8074 + 1.0), buf_3975.getif((i_3_8078 + 1.0)));;
                        buf_3975.setif((j_3_8074 + 2.0), buf_3975.getif((i_3_8078 + 2.0)));;
                    }
                    x_4_8056 = x_4_8056 + 1.0;
                }
                y_4_8066 = y_4_8066 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1052(&self, S_6682: &R<S8>, M_6683: &R<S29>, w3_6684: [f64; 3], T_6685: f64, dt_6686: f64) {
        let l_g_SKYMASK_5865 = self.g_SKYMASK_5865.sl();
        let mut f_6687: R<S22> = <R<S22>>::u();
        let mut x_6688: i64 = 0;
        let mut y_6689: i64 = 0;
        let mut i_6690: i64 = 0;
        let mut j_6691: i64 = 0;
        let mut c_6692: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6687 = { let t0 = S_6682.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S55 { id_: Cell::new(Sym(218)), x0_: Cell::new(18.0), x1_: Cell::new(112.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(0.0), base_: Cell::new(21.0), ground_: Cell::new(34.0), light_: Cell::new(1.0), from_: Cell::new(1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(220)), free_: Cell::new([40.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(219)) })); S_6682.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6687, self.f_smooth01_150_3(S_6682.W_.r().get(11), 0, 0.45), T_6685);
        {  let t2 = (if (S_6682.dfa_.get().is_nan()) { ((if tr(f_6687.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6682.dfa_.get() + ((if tr(f_6687.on_.get()) { (-dt_6686) } else { dt_6686 }) / 1.5)), 0, 1) }); S_6682.dfa_.set(t2); };
        if !tr(f_6687.on_.get()) {
            return;
        }
        if !self.g_SKYM__5864.get().some() {
            self.g_SKYM__5864.set(Ta::<u8>::new(256.0));;
            self.f_anon_1053(&M_6683); self.f_anon_1054(&M_6683); self.f_anon_1055(&M_6683);
        }
        y_6689 = 0;; j_6691 = 0;;
        'l1: while (y_6689 < 40) {
            x_6688 = 0;; i_6690 = self.f_pI_615_1(0, y_6689);;
            'l2: while (x_6688 < 128) {
                l_g_SKYMASK_5865.seti(j_6691, { let t3 = self.g_SKYM__5864.r().geti(self.g_B_4029.r().geti(i_6690)); if (t3 != 0) { t3 } else { 0 } });;
                x_6688 = x_6688 + 1; i_6690 = i_6690 + 1; j_6691 = j_6691 + 1;
            }
            y_6689 = y_6689 + 1;
        }
        c_6692 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6693: f64 = b0_;         return self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![self.g_SC_5731.d[10].r().at(0).c_.r().getf((n_6693 - 1.0)), self.g_SC_5731.d[10].r().at(1).c_.r().getf((n_6693 - 1.0)), self.g_SC_5731.d[10].r().at(2).c_.r().getf((n_6693 - 1.0))]), w3_6684);
 });;
        let _ = c_6692.clone().push(self.f_mix_4(&c_6692.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6687, &self.g_fb_5, 128.0, 64.0, w3_6684, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_1027(Sym(117), &S_6682, w3_6684), self.f_SCOL_1027(Sym(105), &S_6682, w3_6684)]), &c_6692, &self.g_SKYMASK_5865);
    }

    fn f_L_BACK_1051(&self, S_6670: &R<S8>, M_6671: &R<S29>, w3_6672: [f64; 3]) {
        let mut i_6673: i64 = 0;
        let mut a_6674: R<S23> = <R<S23>>::u();
        let mut x_6675: i64 = 0;
        let mut y_6676: i64 = 0;
        let mut q_6678: f64 = f64::NAN;
        let mut c_6679: Arr<f64> = <Arr<f64>>::u();
        let mut d_6680: f64 = f64::NAN;
        let mut z_6681: f64 = f64::NAN;
        q_6678 = (self.f_clamp_2_0(((S_6670.W_.r().get(3) * 1.3) - 0.2), 0, 1) + (0.8 * self.f_clamp_2_0(((S_6670.W_.r().get(9) * 1.2) - 0.3), 0, 1)));
        c_6679 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![240.0, 228.0, 248.0]), Arr::of(vec![200.0, 216.0, 255.0])]), w3_6672);
        if (q_6678 < 0.05) {
            return;
        }
        i_6673 = 0;;
        'l1: while (i_6673 < 5) {
            'c1: {
                a_6674 = S_6670.A_.r().get((self.g_IDS_5728.get(i_6673).0 as f64));;
                if (tr(a_6674.far_.get()) || tr(a_6674.mv_.get())) {
                    break 'c1;
                }
                z_6681 = (self.g_SPEC_5771.dg(a_6674.id_.get())).z_.get();;
                x_6675 = i64f(m::ceil((a_6674.x_.get() - (8.0 * z_6681))));;
                'l2: while ((x_6675 as f64) < (a_6674.x_.get() + (6.0 * z_6681))) {
                    'c2: {
                        if (((x_6675 < 0) || (x_6675 > 127)) || ((S_6670.W_.r().get(9) > 0.4) && ((x_6675 % 3) != 0))) {
                            break 'c2;
                        }
                        y_6676 = 1.max(i64f(m::round((a_6674.gyv_.get() - (26.0 * z_6681)))));;
                        'l3: while ((y_6676 as f64) < a_6674.gyv_.get()) {
                            d_6680 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_6675, y_6676)));;
                            if ((d_6680 >= 4.0) && (d_6680 < 4.3)) {
                                self.f_blend_1026_1((((y_6676 * 128) + x_6675) * 3), &c_6679, (q_6678 * 0.9));
                                if ((((z_6681 > 0.8) && (S_6670.W_.r().get(3) > 0.5)) && (self.f_hsh_84_1(x_6675) > 0.4)) && (self.g_B_4029.r().geti(self.f_pI_615_1(x_6675, (y_6676 + 1))) > 0)) {
                                    self.f_blend_1026_1(((((y_6676 + 1) * 128) + x_6675) * 3), &c_6679, (q_6678 * 0.6));
                                }
                                break 'l3;
                            }
                            y_6676 = y_6676 + 1;
                        }
                    }
                    x_6675 = x_6675 + 1;
                }
            }
            i_6673 = i_6673 + 1;
        }
    }

    fn f_L_FOG_1035(&self, S_6483: &R<S8>, M_6484: &R<S29>, c_6485: &Arr<f64>, a_6486: f64) {
        let l_g_ALF_5835 = self.g_ALF_5835.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6487: i64 = 0;
        let mut d_6489: f64 = f64::NAN;
        let mut fr_6490: f64 = f64::NAN;
        let mut T_6491: f64 = f64::NAN;
        let mut x_6492: i64 = 0;
        let mut y_6493: i64 = 0;
        let mut p_6494: i64 = 0;
        let mut o_6495: i64 = 0;
        let mut q_6496: f64 = f64::NAN;
        let mut u_6497: f64 = f64::NAN;
        let mut n_6498: i64 = 0;
        let mut d_3_9177: f64 = f64::NAN;
        let mut q_2_9182: f64 = f64::NAN;
        T_6491 = S_6483.T_.get();
        n_6498 = 256;
        fr_6490 = (0.5 + (0.5 * m::sin(((T_6491 * 0.42) - 0.6))));;
        i_6487 = 0;;
        'l1: while (i_6487 < 65) {
            d_6489 = self.g_DD_4030.r().get(i_6487);;
            { let t0 = i_6487; let t1 = (if (d_6489 < 0.1) { 0.25 } else { (if (d_6489 < 1.2) { (0.8 + (0.2 * self.f_smooth01_150_1(fr_6490, 0.05, 0.3))) } else { (if (d_6489 < 1.4) { (0.62 + (0.26 * m::sin(((T_6491 * 0.31) + 1.0)))) } else { (if (d_6489 < 1.8) { (0.42 + (0.52 * self.f_smooth01_150_1(fr_6490, 0.25, 0.6))) } else { (if (d_6489 < 2.09) { (0.22 + (0.62 * self.f_smooth01_150_1(fr_6490, 0.5, 0.95))) } else { (if (d_6489 < 2.15) { 0.5 } else { (if (d_6489 < 2.25) { 0.36 } else { (if (d_6489 < 2.4) { 0.2 } else { (if (d_6489 < 2.7) { (0.14 + (0.3 * self.f_smooth01_150_2(fr_6490, 0.7, 1))) } else { (if (d_6489 < 3.9) { 0.12 } else { (if (d_6489 < 5.0) { 0.06 } else { 0.0 }) }) }) }) }) }) }) }) }) }) }); l_g_ALF_5835.set(t0, t1); };
            i_6487 = i_6487 + 1;
        }
        d_3_9177 = (0.28 + (0.24 * self.f_smooth01_150_1(fr_6490, 0.5, 0.95)));;
        { let t8 = M_6484.d[11].get(); let t9 = { let t6 = M_6484.d[12].get(); let t7 = { let t4 = M_6484.d[13].get(); let t5 = { let t2 = M_6484.d[14].get(); let t3 = d_3_9177; l_g_ALF_5835.setf(t2, t3); t3 }; l_g_ALF_5835.setf(t4, t5); t5 }; l_g_ALF_5835.setf(t6, t7); t7 }; l_g_ALF_5835.setf(t8, t9); };
        y_6493 = 0;;
        'l2: while (y_6493 < 64) {
            u_6497 = ((0.16 * m::sin((((y_6493 as f64) * 0.21) - (T_6491 * 0.3)))) + (if ((y_6493 > 38) && (y_6493 < 56)) { 0.1 } else { 0.0 }));;
            x_6492 = 0;; p_6494 = ((y_6493 * 136) + 548);; o_6495 = ((y_6493 * 128) * 3);;
            'l3: while (x_6492 < 128) {
                'c3: {
                    q_6496 = l_g_ALF_5835.get(self.g_B_4029.r().geti(p_6494));;
                    if (q_6496 < 0.01) {
                        break 'c3;
                    }
                    q_2_9182 = (((q_6496 + ((u_6497 * q_6496) * (1.4 - q_6496))) + ((0.12 * q_6496) * m::sin(((((x_6492 as f64) * 0.09) + ((y_6493 as f64) * 0.16)) - (T_6491 * 0.5))))) * a_6486);;
                    if (q_2_9182 > 0.97) {
                        q_2_9182 = 0.97;;
                    }
                    { let t10 = o_6495; let t11 = l_g_fb_5.geti(t10); let t12 = ((t11 as f64) + ((c_6485.get(0) - (l_g_fb_5.geti(o_6495) as f64)) * q_2_9182)); l_g_fb_5.set(t10, t12);  };
                    { let t13 = (o_6495 + 1); let t14 = l_g_fb_5.geti(t13); let t15 = ((t14 as f64) + ((c_6485.get(1) - (l_g_fb_5.geti((o_6495 + 1)) as f64)) * q_2_9182)); l_g_fb_5.set(t13, t15);  };
                    { let t16 = (o_6495 + 2); let t17 = l_g_fb_5.geti(t16); let t18 = ((t17 as f64) + ((c_6485.get(2) - (l_g_fb_5.geti((o_6495 + 2)) as f64)) * q_2_9182)); l_g_fb_5.set(t16, t18);  };
                }
                x_6492 = x_6492 + 1; p_6494 = p_6494 + 1; o_6495 = (o_6495 + 3);;
            }
            y_6493 = y_6493 + 1;
        }
    }

    fn f_dot_1029(&self, x_6422: f64, y_6423: f64, d_6424: f64, c_6425: &Arr<f64>, a_6426: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_9140: i64 = 0;
        let mut y_2_9141: i64 = 0;
        x_2_9140 = i64f(m::floor(x_6422));;
        y_2_9141 = i64f(m::floor(y_6423));;
        if (((((x_2_9140 < 0) || (y_2_9141 < 0)) || (x_2_9140 >= 128)) || (y_2_9141 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_9141 * 136) + x_2_9140) + 548))) >= d_6424)) {
            return;
        }
        self.f_blend_1026_1((((y_2_9141 * 128) + x_2_9140) * 3), &c_6425, (if (l_g_ZONE_130.geti(((y_2_9141 * 128) + x_2_9140)) != 0) { (a_6426 * 0.55) } else { a_6426 }));
    }

    fn f_L_ICE_1045(&self, S_6620: &R<S8>, M_6621: &R<S29>, w3_6622: [f64; 3]) {
        let mut i_6623: i64 = 0;
        let mut j_6624: i64 = 0;
        let mut p_6625: [f64; 3] = <[f64; 3]>::u();
        let mut c_6626: Arr<f64> = <Arr<f64>>::u();
        let mut e_6627: Arr<f64> = <Arr<f64>>::u();
        let mut l_6628: f64 = f64::NAN;
        let mut x_6629: f64 = f64::NAN;
        c_6626 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![248.0, 255.0, 255.0]), Arr::of(vec![255.0, 232.0, 220.0]), Arr::of(vec![212.0, 236.0, 255.0])]), w3_6622);
        e_6627 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![184.0, 220.0, 236.0]), Arr::of(vec![192.0, 168.0, 184.0]), Arr::of(vec![132.0, 176.0, 216.0])]), w3_6622);
        i_6623 = 0;;
        'l1: while (i_6623 < self.g_ICE_5855.len()) {
            p_6625 = self.g_ICE_5855.get(i_6623);;
            l_6628 = (p_6625[2] * S_6620.ice_.get());;
            x_6629 = (p_6625[0] + (i64f(m::round((S_6620.lean_.get() * (if (p_6625[1] < 30.0) { 0.3 } else { 0.0 })))) as f64));;
            j_6624 = 0;;
            'l2: while ((j_6624 as f64) < l_6628) {
                self.f_dot_1029(x_6629, (p_6625[1] + (j_6624 as f64)), 9.0, &(if (j_6624 != 0) { c_6626.clone() } else { e_6627.clone() }), 0.9);
                if ((j_6624 as f64) < (l_6628 - 2.0)) {
                    self.f_dot_1029((x_6629 + 1.0), (p_6625[1] + (j_6624 as f64)), 9.0, &e_6627, 0.8);
                }
                j_6624 = j_6624 + 1;
            }
            i_6623 = i_6623 + 1;
        }
    }

    fn f_L_LEAF_1046(&self, S_6630: &R<S8>, M_6631: &R<S29>, dt_6632: f64, w3_6633: [f64; 3]) {
        let mut i_6634: i64 = 0;
        let mut q_6635: R<S25> = <R<S25>>::u();
        let mut n_6636: i64 = 0;
        let mut LC_6637: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_6638: Arr<f64> = <Arr<f64>>::u();
        let mut x_6639: f64 = f64::NAN;
        let mut y_6640: f64 = f64::NAN;
        let mut a_6641: f64 = f64::NAN;
        let mut wd_6642: f64 = f64::NAN;
        let mut d_6643: f64 = f64::NAN;
        n_6636 = S_6630.lf_.r().len();
        LC_6637 = Arr::of([0.0, 1.0, 2.0, 3.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut i_6644: f64 = b0_;         return self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![self.g_LCOL_5857.at(0).getf(i_6644), self.g_LCOL_5857.at(1).getf(i_6644), self.g_LCOL_5857.at(2).getf(i_6644)]), w3_6633);
 });
        wd_6642 = S_6630.wd_.get();
        if false {
            return;
        }
        i_6634 = 0;;
        'l1: while (i_6634 < n_6636) {
            'c1: {
                q_6635 = S_6630.lf_.r().get(i_6634);;
                if !q_6635.on_.get() {
                    if ((i_6634 as f64) < S_6630.lfn_.get()) {
                        q_6635.on_.set(true);;
                        {  let t0 = (if (wd_6642 > 0.3) { self.f_rR_135_0((-60), (-4)) } else { vg(&([self.f_rR_135_0(8, 46), self.f_rR_135_0(98, 122)]), (i_6634 % 2)) }); q_6635.x_.set(t0); };
                        {  let t1 = (if (wd_6642 > 0.3) { self.f_rR_135_0(4, 48) } else { self.f_rR_135_0(8, 24) }); q_6635.y_.set(t1); };
                        q_6635.r_.set(1e-7);;
                    } else {
                        break 'c1;
                    }
                }
                a_6641 = S_6630.W_.r().get(9);;
                {  let t2 = q_6635.r_.get(); let t3 = (t2 + dt_6632); q_6635.r_.set(t3);  };
                {  let t4 = q_6635.y_.get(); let t5 = (t4 + (dt_6632 * ((((4.0 + (4.0 * q_6635.v_.get())) * (1.0 - (0.6 * wd_6642))) + (22.0 * a_6641)) + ((6.0 * m::sin((((S_6630.T_.get() * 1.5) * q_6635.v_.get()) + q_6635.ph_.get()))) * wd_6642)))); q_6635.y_.set(t5);  };
                {  let t6 = q_6635.x_.get(); let t7 = (t6 + (dt_6632 * ((wd_6642 * ((34.0 + (22.0 * q_6635.v_.get())) + (12.0 * m::sin(S_6630.gu_.get())))) + ((m::sin(((S_6630.T_.get() * 1.1) + q_6635.ph_.get())) * 6.0) * (1.0 - (0.7 * a_6641)))))); q_6635.x_.set(t7);  };
                if ((q_6635.y_.get() > ((self.f_gyat_981_1(q_6635.x_.get()) + 3.0) + ((i_6634 % 5) as f64))) || (q_6635.x_.get() > 134.0)) {
                    if ((i_6634 as f64) >= S_6630.lfn_.get()) {
                        q_6635.on_.set(false);;
                        break 'c1;
                    }
                    q_6635.on_.set(false);;
                    break 'c1;
                }
                c_6638 = LC_6637.getf(q_6635.c_.get());;
                x_6639 = q_6635.x_.get();;
                y_6640 = q_6635.y_.get();;
                d_6643 = (if ((i_6634 % 3) != 0) { 3.7 } else { 6.2 });;
                if (m::sin((((S_6630.T_.get() * 3.0) * q_6635.v_.get()) + q_6635.ph_.get())) > 0.0) {
                    self.f_dot_1029(x_6639, y_6640, d_6643, &c_6638, 0.95);
                    self.f_dot_1029((x_6639 + 1.0), y_6640, d_6643, &c_6638, 0.95);
                    if ((i_6634 % 2) != 0) {
                        self.f_dot_1029((x_6639 + 1.0), (y_6640 - 1.0), d_6643, &c_6638, 0.95);
                    }
                } else {
                    self.f_dot_1029(x_6639, y_6640, d_6643, &c_6638, 0.95);
                    self.f_dot_1029(x_6639, (y_6640 + 1.0), d_6643, &c_6638, 0.95);
                    if ((i_6634 % 2) != 0) {
                        self.f_dot_1029((x_6639 + 1.0), (y_6640 + 1.0), d_6643, &c_6638, 0.95);
                    }
                }
            }
            i_6634 = i_6634 + 1;
        }
    }

    fn f_L_FLASH_1049(&self, S_6651: &R<S8>, M_6652: &R<S29>, w3_6653: [f64; 3]) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_6654: i64 = 0;
        let mut y_6655: i64 = 0;
        let mut o_6656: i64 = 0;
        let mut p_6657: i64 = 0;
        let mut d_6658: f64 = f64::NAN;
        let mut q_6659: f64 = f64::NAN;
        let mut c_6660: Arr<f64> = <Arr<f64>>::u();
        q_6659 = S_6651.fl_.get();
        c_6660 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 240.0, 220.0]), Arr::of(vec![236.0, 240.0, 255.0])]), w3_6653);
        y_6655 = 6;;
        'l1: while (y_6655 < 62) {
            x_6654 = 1;; p_6657 = (((y_6655 * 136) + 1) + 548);; o_6656 = (((y_6655 * 128) + 1) * 3);;
            'l2: while (x_6654 < 127) {
                'c2: {
                    d_6658 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6657));;
                    if (((d_6658 < 0.95) || (d_6658 > 6.2)) || (l_g_ZONE_130.geti(((y_6655 * 128) + x_6654)) != 0)) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6657 - 136))) < (d_6658 - 0.4)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6657 + (if (x_6654 < 88) { 1 } else { (-1) })))) < (d_6658 - 0.4))) {
                        self.f_blend_1026_1(o_6656, &c_6660, (q_6659 * (if ((d_6658 > 3.7) && (d_6658 < 5.0)) { 0.85 } else { 0.36 })));
                    }
                }
                x_6654 = x_6654 + 1; p_6657 = p_6657 + 1; o_6656 = (o_6656 + 3);;
            }
            y_6655 = y_6655 + 1;
        }
    }

    fn f_L_DRIP_1042(&self, S_6585: &R<S8>, M_6586: &R<S29>, dt_6587: f64, c_6588: &Arr<f64>) {
        let mut i_6589: i64 = 0;
        let mut p_6590: [f64; 2] = <[f64; 2]>::u();
        let mut a_6591: f64 = f64::NAN;
        let mut h_6592: f64 = f64::NAN;
        let mut y_6593: f64 = f64::NAN;
        let mut u_6594: f64 = f64::NAN;
        let mut n_6595: i64 = 0;
        let mut j_6596: i64 = 0;
        let mut per_6597: i64 = 0;
        a_6591 = self.f_clamp_2_0(((S_6585.wet_.get() * 1.4) - 0.2), 0, 1);
        h_6592 = (S_6585.W_.r().get(8) + (S_6585.W_.r().get(4) * 0.6));
        if ((a_6591 < 0.03) || false) {
            return;
        }
        i_6589 = 0;;
        'l1: while (i_6589 < self.g_DRP_5851.len()) {
            p_6590 = self.g_DRP_5851.get(i_6589);;
            per_6597 = 30;;
            n_6595 = (if (h_6592 > 0.4) { 3 } else { 1 });;
            j_6596 = 0;;
            'l2: while (j_6596 < n_6595) {
                u_6594 = (((S_6585.dp_.get() + ((i_6589 * 17) as f64)) + ((j_6596 * per_6597) as f64)) % 90.0);;
                y_6593 = (p_6590[1] + u_6594);;
                if (y_6593 < (self.f_gyat_981_1(p_6590[0]) + 2.0)) {
                    self.f_dot_1029(p_6590[0], y_6593, 4.1, &c_6588, (0.8 * a_6591));
                    self.f_dot_1029(p_6590[0], (y_6593 - 1.0), 4.1, &c_6588, (0.55 * a_6591));
                    if (h_6592 > 0.4) {
                        self.f_dot_1029((p_6590[0] + 1.0), (y_6593 - 2.0), 4.1, &c_6588, (0.5 * h_6592));
                        self.f_dot_1029(p_6590[0], (y_6593 - 3.0), 4.1, &c_6588, (0.4 * h_6592));
                    }
                }
                j_6596 = j_6596 + 1;
            }
            i_6589 = i_6589 + 1;
        }
    }

    fn f_L_RAIN_1041(&self, S_6569: &R<S8>, M_6570: &R<S29>, dt_6571: f64, c_6572: &Arr<f64>, w3_6573: [f64; 3]) {
        let mut i_6574: i64 = 0;
        let mut q_6575: R<S26> = <R<S26>>::u();
        let mut n_6576: i64 = 0;
        let mut want_6577: f64 = f64::NAN;
        let mut heavy_6578: f64 = f64::NAN;
        let mut v_6579: f64 = f64::NAN;
        let mut sl_6580: f64 = f64::NAN;
        let mut l_6581: i64 = 0;
        let mut j_6582: i64 = 0;
        let mut a_6583: f64 = f64::NAN;
        let mut y0_6584: f64 = f64::NAN;
        let mut j_3_9233: i64 = 0;
        n_6576 = S_6569.rn_.r().len();
        want_6577 = (S_6569.rnf_.get() * (n_6576 as f64));
        heavy_6578 = (S_6569.W_.r().get(8) + S_6569.W_.r().get(4));
        if false {
            return;
        }
        sl_6580 = (0.06 + (0.62 * S_6569.W_.r().get(4)));;
        v_6579 = ((62.0 + (40.0 * heavy_6578)) - (18.0 * S_6569.W_.r().get(10)));;
        l_6581 = i64f(m::round((2.0 + (2.4 * heavy_6578))));;
        i_6574 = 0;;
        'l1: while (i_6574 < n_6576) {
            'c1: {
                q_6575 = S_6569.rn_.r().get(i_6574);;
                if !q_6575.on_.get() {
                    if ((i_6574 as f64) < want_6577) {
                        q_6575.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-40), (-4)); q_6575.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0((-40), 132); q_6575.x_.set(t1); };
                    } else {
                        break 'c1;
                    }
                }
                y0_6584 = (50.0 + (q_6575.d_.get() * 6.0));;
                {  let t2 = q_6575.y_.get(); let t3 = (t2 + ((v_6579 * q_6575.s_.get()) * dt_6571)); q_6575.y_.set(t3);  };
                {  let t4 = q_6575.x_.get(); let t5 = (t4 + (((v_6579 * q_6575.s_.get()) * sl_6580) * dt_6571)); q_6575.x_.set(t5);  };
                if (q_6575.y_.get() > y0_6584) {
                    if ((q_6575.y_.get() < (y0_6584 + 8.0)) && ((i_6574 % 2) == 0)) {
                        j_6582 = self.g_B_4029.r().geti(self.f_pI_615_1(self.f_clamp_2_2(i64f(m::round(q_6575.x_.get())), 0, 127), 63.min(i64f(m::round(y0_6584)))));;
                        if (((j_6582 as f64) == M_6570.d[10].get()) || self.f_isG_1030_0(&M_6570, (j_6582 as f64))) {
                            self.f_dot_1029((q_6575.x_.get() - 1.0), (y0_6584 - 1.0), 9.0, &c_6572, 0.6);
                            self.f_dot_1029((q_6575.x_.get() + 1.0), (y0_6584 - 1.0), 9.0, &c_6572, 0.6);
                        }
                    }
                    if ((i_6574 as f64) >= want_6577) {
                        q_6575.on_.set(false);;
                        break 'c1;
                    }
                    {  let t6 = self.f_rR_135_0((-14), (-2)); q_6575.y_.set(t6); };
                    {  let t7 = self.f_rR_135_0((-36), 132); q_6575.x_.set(t7); };
                }
                a_6583 = (0.42 + (0.14 * q_6575.d_.get()));;
                j_3_9233 = 0;;
                'l2: while (j_3_9233 < l_6581) {
                    self.f_dot_1029((q_6575.x_.get() - ((j_3_9233 as f64) * sl_6580)), (q_6575.y_.get() - (j_3_9233 as f64)), (if (q_6575.d_.get() == 0.0) { 3.7 } else { ((if (q_6575.d_.get() == 1.0) { 5 } else { 9 }) as f64) }), &c_6572, a_6583);
                    j_3_9233 = j_3_9233 + 1;
                }
            }
            i_6574 = i_6574 + 1;
        }
    }

    fn f_L_FLAKE_1043(&self, S_6598: &R<S8>, M_6599: &R<S29>, dt_6600: f64, w3_6601: [f64; 3]) {
        let mut i_6602: i64 = 0;
        let mut q_6603: R<S27> = <R<S27>>::u();
        let mut n_6604: i64 = 0;
        let mut want_6605: f64 = f64::NAN;
        let mut c_6606: Arr<f64> = <Arr<f64>>::u();
        let mut z_6607: bool = false;
        n_6604 = S_6598.sf_.r().len();
        want_6605 = (S_6598.snf_.get() * (n_6604 as f64));
        c_6606 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 240.0, 244.0]), Arr::of(vec![228.0, 236.0, 255.0])]), w3_6601);
        if false {
            return;
        }
        i_6602 = 0;;
        'l1: while (i_6602 < n_6604) {
            'c1: {
                q_6603 = S_6598.sf_.r().get(i_6602);;
                if !q_6603.on_.get() {
                    if ((i_6602 as f64) < want_6605) {
                        q_6603.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-30), (-2)); q_6603.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0((-4), 132); q_6603.x_.set(t1); };
                    } else {
                        break 'c1;
                    }
                }
                {  let t2 = q_6603.y_.get(); let t3 = (t2 + (((5.5 + (5.0 * q_6603.d_.get())) + (8.0 * S_6598.W_.r().get(10))) * dt_6600)); q_6603.y_.set(t3);  };
                {  let t4 = q_6603.x_.get(); let t5 = (t4 + ((((m::sin(((S_6598.T_.get() * 0.8) + q_6603.ph_.get())) * 2.4) + (S_6598.wd_.get() * 26.0)) + 1.0) * dt_6600)); q_6603.x_.set(t5);  };
                if (q_6603.y_.get() > 60.0) {
                    if ((i_6602 as f64) >= want_6605) {
                        q_6603.on_.set(false);;
                        break 'c1;
                    }
                    q_6603.y_.set(-2.0);;
                    {  let t6 = self.f_rR_135_0((-6), 130); q_6603.x_.set(t6); };
                }
                z_6607 = (q_6603.d_.get() > 0.6);;
                self.f_dot_1029(q_6603.x_.get(), q_6603.y_.get(), (if z_6607 { 9.0 } else { 3.7 }), &c_6606, 0.92);
                if z_6607 {
                    self.f_dot_1029((q_6603.x_.get() + 1.0), q_6603.y_.get(), 9.0, &c_6606, 0.92);
                    self.f_dot_1029(q_6603.x_.get(), (q_6603.y_.get() + 1.0), 9.0, &c_6606, 0.92);
                    self.f_dot_1029((q_6603.x_.get() + 1.0), (q_6603.y_.get() + 1.0), 9.0, &c_6606, 0.92);
                }
            }
            i_6602 = i_6602 + 1;
        }
    }

    fn f_L_HAIL_1044(&self, S_6608: &R<S8>, M_6609: &R<S29>, dt_6610: f64, w3_6611: [f64; 3]) {
        let mut i_6612: i64 = 0;
        let mut q_6613: R<S28> = <R<S28>>::u();
        let mut n_6614: i64 = 0;
        let mut want_6615: f64 = f64::NAN;
        let mut c_6616: Arr<f64> = <Arr<f64>>::u();
        let mut a_6617: f64 = f64::NAN;
        let mut j_6618: i64 = 0;
        let mut d_6619: R<S23> = <R<S23>>::u();
        n_6614 = S_6608.hl_.r().len();
        want_6615 = (S_6608.hlf_.get() * (n_6614 as f64));
        c_6616 = self.f_CMIX_1028(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 244.0, 232.0]), Arr::of(vec![232.0, 242.0, 255.0])]), w3_6611);
        if false {
            return;
        }
        i_6612 = 0;;
        'l1: while (i_6612 < n_6614) {
            'c1: {
                q_6613 = S_6608.hl_.r().get(i_6612);;
                if !q_6613.on_.get() {
                    if ((i_6612 as f64) < want_6615) {
                        q_6613.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-50), (-4)); q_6613.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0(4, 124); q_6613.x_.set(t1); };
                        q_6613.v_.set(74.0);;
                        q_6613.b_.set(0.0);;
                        q_6613.vx_.set(1.0);;
                        {  let t2 = self.f_rR_135_0(50, 62); q_6613.g_.set(t2); };
                    } else {
                        break 'c1;
                    }
                }
                {  let t3 = q_6613.v_.get(); let t4 = (t3 + ((150.0 * dt_6610) * ((if tr(q_6613.b_.get()) { 1 } else { 0 }) as f64))); q_6613.v_.set(t4);  };
                {  let t5 = q_6613.y_.get(); let t6 = (t5 + (q_6613.v_.get() * dt_6610)); q_6613.y_.set(t6);  };
                {  let t7 = q_6613.x_.get(); let t8 = (t7 + (q_6613.vx_.get() * dt_6610)); q_6613.x_.set(t8);  };
                a_6617 = (if tr(q_6613.b_.get()) { q_6613.g_.get() } else { m::min(q_6613.g_.get(), 62.0) });;
                if !tr(q_6613.b_.get()) {
                    j_6618 = 0;;
                    'l2: while (j_6618 < 5) {
                        d_6619 = S_6608.A_.r().get((self.g_IDS_5728.get(j_6618).0 as f64));
                        if (((!tr(d_6619.far_.get()) && (m::abs((q_6613.x_.get() - d_6619.x_.get())) < (9.0 * (self.g_SPEC_5771.dg(d_6619.id_.get())).z_.get()))) && (q_6613.y_.get() > (d_6619.gyv_.get() - (18.0 * (self.g_SPEC_5771.dg(d_6619.id_.get())).z_.get())))) && (q_6613.y_.get() < (d_6619.gyv_.get() - (10.0 * (self.g_SPEC_5771.dg(d_6619.id_.get())).z_.get())))) {
                            a_6617 = q_6613.y_.get();;
                        }
                        j_6618 = j_6618 + 1;
                    }
                }
                if ((q_6613.v_.get() > 0.0) && (q_6613.y_.get() >= a_6617)) {
                    if (q_6613.b_.get() > 1.0) {
                        q_6613.on_.set(false);;
                        break 'c1;
                    }
                    {  let t9 = q_6613.b_.get(); let n_ = t9 + 1.0; q_6613.b_.set(n_);  };
                    {  let t10 = ((-(self.f_rR_135_0(24, 42))) / q_6613.b_.get()); q_6613.v_.set(t10); };
                    {  let t11 = self.f_rR_135_0((-14), 14); q_6613.vx_.set(t11); };
                    q_6613.y_.set(a_6617);;
                }
                self.f_dot_1029(q_6613.x_.get(), q_6613.y_.get(), 9.0, &c_6616, 0.95);
                self.f_dot_1029((q_6613.x_.get() + 1.0), q_6613.y_.get(), 9.0, &c_6616, 0.95);
                self.f_dot_1029(q_6613.x_.get(), (q_6613.y_.get() + 1.0), 9.0, &c_6616, 0.95);
                self.f_dot_1029((q_6613.x_.get() + 1.0), (q_6613.y_.get() + 1.0), 9.0, &c_6616, 0.95);
            }
            i_6612 = i_6612 + 1;
        }
    }

    fn f_POST_1057(&self, k_6694: &R<S12>, S_6695: &R<S8>, M_6696: &R<S29>) {
        let mut w3_6697: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6698: f64 = f64::NAN;
        let mut g_6699: Arr<f64> = <Arr<f64>>::u();
        let mut n_6700: Arr<f64> = <Arr<f64>>::u();
        let mut sk_6701: Arr<f64> = <Arr<f64>>::u();
        let mut a_6702: f64 = f64::NAN;
        let mut W__6703: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6704: f64 = f64::NAN;
        let mut pa_6705: f64 = f64::NAN;
        let mut wi_6706: f64 = f64::NAN;
        let mut sn_6707: f64 = f64::NAN;
        let mut ha_6708: f64 = f64::NAN;
        let mut li_6709: f64 = f64::NAN;
        let mut a_2_9274: f64 = f64::NAN;
        let mut a_3_9275: f64 = f64::NAN;
        let mut a_4_9276: f64 = f64::NAN;
        let mut a_5_9277: f64 = f64::NAN;
        self.f_DEPTHS_1018(&S_6695, &M_6696);
        w3_6697 = k_6694.w3_.get();
        dt_6698 = k_6694.dt_.get();
        g_6699 = self.f_SCOL_1027(Sym(105), &S_6695, w3_6697);
        n_6700 = self.f_SCOL_1027(Sym(112), &S_6695, w3_6697);
        sk_6701 = self.f_SCOL_1027(Sym(117), &S_6695, w3_6697);
        W__6703 = S_6695.W_.get();
        cl_6704 = W__6703.get(0);
        pa_6705 = W__6703.get(6);
        wi_6706 = W__6703.get(5);
        sn_6707 = W__6703.get(3);
        ha_6708 = W__6703.get(9);
        li_6709 = W__6703.get(11);
        {  let t0 = self.f_clamp_2_0(((((((((cl_6704 + pa_6705) + wi_6706) + (0.75 * ha_6708)) + (0.6 * sn_6707)) + (0.7 * li_6709)) + (0.35 * W__6703.get(7))) + (0.25 * W__6703.get(1))) + (0.3 * W__6703.get(4))), 0, 1); S_6695.eg_.set(t0); };
        if (S_6695.cov_.get() > 0.03) {
            self.f_L_SNOW_1036(&S_6695, &M_6696, w3_6697);
        }
        if (S_6695.wet_.get() > 0.03) {
            self.f_L_WET_1040(&S_6695, &M_6696, w3_6697, &sk_6701, &g_6699, &n_6700);
        }
        a_6702 = (((((0.55 * ((cl_6704 + pa_6705) + wi_6706)) + (0.45 * sn_6707)) + (0.4 * ha_6708)) + (0.3 * li_6709)) * w3_6697[2]);;
        if (a_6702 > 0.02) {
            self.f_L_POOL_1050(&S_6695, &M_6696, &g_6699, (a_6702 * 0.8));
        }
        a_2_9274 = (w3_6697[1] * ((((((((0.62 * (cl_6704 + wi_6706)) + (0.5 * pa_6705)) + (0.42 * ha_6708)) + (0.34 * sn_6707)) + (0.36 * li_6709)) + (0.16 * W__6703.get(1))) + (0.16 * W__6703.get(4))) + (0.2 * W__6703.get(7))));;
        if (a_2_9274 > 0.02) {
            self.f_L_LOW_1032(&S_6695, &M_6696, &g_6699, a_2_9274);
        }
        self.f_L_CAST_1033(&S_6695, &M_6696, w3_6697, &n_6700);
        if (S_6695.cov_.get() > 0.25) {
            self.f_L_TRACK_1037(&S_6695, &M_6696, w3_6697, dt_6698);
        }
        self.f_L_WATER_1038(&S_6695, &M_6696, w3_6697, &g_6699, &sk_6701);
        self.f_L_FLOOD_1039(&S_6695, &M_6696, &g_6699);
        a_3_9275 = ((((((cl_6704 * 0.6) + (wi_6706 * 0.3)) + (pa_6705 * 0.26)) + (sn_6707 * 0.16)) + (ha_6708 * 0.18)) * (w3_6697[0] + (0.62 * w3_6697[2])));;
        if (a_3_9275 > 0.02) {
            self.f_L_BEAM_1031(&S_6695, &M_6696, w3_6697, &g_6699, a_3_9275);
        }
        a_4_9276 = (pa_6705 * (((0.24 * w3_6697[0]) + (0.2 * w3_6697[1])) + (0.3 * w3_6697[2])));;
        if (a_4_9276 > 0.02) {
            self.f_L_SHADE_1034(&S_6695, a_4_9276);
        }
        a_5_9277 = (w3_6697[2] * ((((cl_6704 + (0.7 * pa_6705)) + (0.7 * wi_6706)) + (0.4 * ha_6708)) + (0.5 * li_6709)));;
        if (a_5_9277 > 0.05) {
            self.f_L_STAR_1048(&S_6695, &M_6696, a_5_9277);
        }
        self.f_FRONT_1052(&S_6695, &M_6696, w3_6697, k_6694.t_.get(), dt_6698);
        self.f_L_BACK_1051(&S_6695, &M_6696, w3_6697);
        if (S_6695.fog_.get() > 0.02) {
            self.f_L_FOG_1035(&S_6695, &M_6696, &self.f_mix_4(&sk_6701, &g_6699, 0.12), S_6695.fog_.get());
        }
        if (S_6695.ice_.get() > 0.05) {
            self.f_L_ICE_1045(&S_6695, &M_6696, w3_6697);
        }
        if ((S_6695.lfn_.get() > 0.1) || S_6695.lf_.r().at(0).on_.get()) {
            self.f_L_LEAF_1046(&S_6695, &M_6696, dt_6698, w3_6697);
        }
        if (S_6695.fl_.get() > 0.03) {
            self.f_L_FLASH_1049(&S_6695, &M_6696, w3_6697);
        }
        if (S_6695.wet_.get() > 0.05) {
            self.f_L_DRIP_1042(&S_6695, &M_6696, dt_6698, &self.f_mix_4(&g_6699, &sk_6701, 0.3));
        }
        self.f_L_RAIN_1041(&S_6695, &M_6696, dt_6698, &self.f_mix_4(&g_6699, &sk_6701, 0.25), w3_6697);
        self.f_L_FLAKE_1043(&S_6695, &M_6696, dt_6698, w3_6697);
        if ((S_6695.hlf_.get() > 0.01) || S_6695.hl_.r().at(0).on_.get()) {
            self.f_L_HAIL_1044(&S_6695, &M_6696, dt_6698, w3_6697);
        }
    }

    fn f_anon_1011(&self, k_6333: &R<S12>, S_6334: &R<S8>, M_6335: &R<S29>) {
        self.f_POST_1057(&k_6333, &S_6334, &M_6335);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6755: i64 = 0;
        let mut y_2_6756: i64 = 0;
        let mut c_2_6757: Arr<f64> = <Arr<f64>>::u();
        x_2_6755 = x_367;;
        y_2_6756 = y_368;;
        if (((((x_2_6755 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6755 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6756 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6756 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6757 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6756 * 128) + x_2_6755) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6757.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6757.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6757.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6757.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6757.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6757.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8104: i64 = 0;
        let mut y_2_8105: i64 = 0;
        x_2_8104 = i64f(m::floor(x_4203));;
        y_2_8105 = i64f(m::floor(y_4204));;
        if (((((x_2_8104 >= 0) && (y_2_8105 >= 0)) && (x_2_8104 < 128)) && (y_2_8105 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_1(x_2_8104, y_2_8105)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_8104, y_2_8105, &col_4206, a_4207);
        }
    }

    fn f_pd2_648(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8215: i64 = 0;
        let mut y_2_8216: i64 = 0;
        x_2_8215 = i64f(m::floor(x_4446));;
        y_2_8216 = i64f(m::floor(y_4447));;
        if (((((x_2_8215 < 0) || (y_2_8216 < 0)) || (x_2_8215 >= 128)) || (y_2_8216 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8216 * 136) + x_2_8215) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8216 * 128) + x_2_8215) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S29>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8210: R<S20> = <R<S20>>::u();
        let mut r_2_8212: i64 = 0;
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
                q_3_8210 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8210.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8210.a_.set(t7);  };
                if (q_3_8210.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8210.a_.get() / 0.85));;
                if tr(q_3_8210.w_.get()) {
                    r_4444 = (1.0 + (q_3_8210.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8210.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8210.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[72].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8212 = i64f(m::round((q_3_8210.a_.get() * 4.0)));;
                    self.f_pd2_648(((q_3_8210.x_.get() - 1.0) - (r_2_8212 as f64)), ((q_3_8210.y_.get() - 2.0) + ((if (r_2_8212 > 1) { 1 } else { 0 }) as f64)), 99.0, &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.9));
                    self.f_pd2_648(((q_3_8210.x_.get() + 1.0) + (r_2_8212 as f64)), ((q_3_8210.y_.get() - 2.0) + ((if (r_2_8212 > 1) { 1 } else { 0 }) as f64)), 99.0, &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.9));
                    self.f_pd2_648(q_3_8210.x_.get(), (q_3_8210.y_.get() - 1.0), 99.0, &Arr::of(vec![230.0, 240.0, 255.0]), (a_4443 * 0.8));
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
        let mut hi_2_8196: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8196 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8196, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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
            self.f_pd2_648(x_4433, q_4432.y_.get(), dl_4434, &Arr::of(vec![255.0, 255.0, 255.0]), a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648((x_4433 + 1.0), q_4432.y_.get(), dl_4434, &Arr::of(vec![255.0, 255.0, 255.0]), a_4435);
                self.f_pd2_648(x_4433, (q_4432.y_.get() + 1.0), dl_4434, &Arr::of(vec![242.0, 246.0, 255.0]), a_4435);
                self.f_pd2_648((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, &Arr::of(vec![212.0, 222.0, 240.0]), a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_999(&self, c_6237: &R<S9>, o_6238: &R<S0>) {
        let l_g_PQ9_6230 = self.g_PQ9_6230.sl();
        let l_g_PK9_6229 = self.g_PK9_6229.sl();
        let l_g_LUT_6220 = self.g_LUT_6220.sl();
        let l_g_RIM_6221 = self.g_RIM_6221.sl();
        let l_g_SNO_6222 = self.g_SNO_6222.sl();
        let l_g_NC_6225 = self.g_NC_6225.sl();
        let l_g_GM_6227 = self.g_GM_6227.sl();
        let l_g_D_6215 = self.g_D_6215.sl();
        let l_g_EM_6223 = self.g_EM_6223.sl();
        let l_g_DN_6216 = self.g_DN_6216.sl();
        let l_g_NS_6224 = self.g_NS_6224.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6239: R<S12> = <R<S12>>::u();
        let mut x0_6240: Sym = Sym(0);
        let mut S_6241: R<S8> = <R<S8>>::u();
        let mut dt_6242: f64 = f64::NAN;
        let mut x_6243: i64 = 0;
        let mut y_6244: i64 = 0;
        let mut i_6245: i64 = 0;
        let mut j_6246: i64 = 0;
        let mut e1_6247: f64 = f64::NAN;
        let mut wd_6248: f64 = f64::NAN;
        let mut wn_6249: f64 = f64::NAN;
        let mut w3_6250: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6251: f64 = f64::NAN;
        let mut wi_6252: i64 = 0;
        let mut G_6253: R<S13> = <R<S13>>::u();
        let mut gc_6254: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6255: f64 = f64::NAN;
        let mut vg_6256: f64 = f64::NAN;
        let mut back_6257: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6258: f64 = f64::NAN;
        let mut wr_6259: f64 = f64::NAN;
        let mut st_6260: f64 = f64::NAN;
        let mut sno_6261: f64 = f64::NAN;
        let mut wash_6262: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6263: f64 = f64::NAN;
        let mut fl_6264: f64 = f64::NAN;
        let mut pa_6265: bool = false;
        let mut ph_6266: i64 = 0;
        let mut ck_6267: bool = false;
        let mut q_6268: R<S14> = <R<S14>>::u();
        let mut op_6269: R<S15> = <R<S15>>::u();
        let mut col_6270: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6271: f64 = f64::NAN;
        let mut resp_6272: f64 = f64::NAN;
        let mut g1_6273: f64 = f64::NAN;
        let mut u_6274: f64 = f64::NAN;
        let mut v_6275: f64 = f64::NAN;
        let mut a_6276: f64 = f64::NAN;
        let mut p_6277: i64 = 0;
        let mut rm_6278: f64 = f64::NAN;
        let mut sn_6279: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6280: f64 = f64::NAN;
        let mut gy_6281: f64 = f64::NAN;
        let mut key_6282: i64 = 0;
        let mut ss_6283: f64 = f64::NAN;
        let mut ez_6284: f64 = f64::NAN;
        let mut eg_6285: f64 = f64::NAN;
        let mut s0b_6286: f64 = f64::NAN;
        let mut rk_6287: f64 = f64::NAN;
        let mut tr_6288: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6289: f64 = f64::NAN;
        let mut s1_6290: f64 = f64::NAN;
        let mut s2_6291: f64 = f64::NAN;
        let mut sa_6292: f64 = f64::NAN;
        let mut Z_6293: Ta<u8> = <Ta<u8>>::u();
        let mut m_6294: i64 = 0;
        let mut d_6295: f64 = f64::NAN;
        let mut s_6296: f64 = f64::NAN;
        let mut r_6297: f64 = f64::NAN;
        let mut g_6298: f64 = f64::NAN;
        let mut b_6299: f64 = f64::NAN;
        let mut u1_6300: f64 = f64::NAN;
        let mut l1_6301: f64 = f64::NAN;
        let mut o_2_9021: i64 = 0;
        let mut x0_3_9023: f64 = f64::NAN;
        let mut i_2_9024: i64 = 0;
        let mut i_3_9025: i64 = 0;
        let mut i_4_9026: i64 = 0;
        let mut i_5_9027: i64 = 0;
        let mut i_6_9028: i64 = 0;
        let mut i_7_9029: f64 = f64::NAN;
        let mut i_8_9030: i64 = 0;
        let mut i_9_9031: i64 = 0;
        let mut i_10_9032: i64 = 0;
        let mut i_11_9033: i64 = 0;
        let mut wash_2_9034: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9037: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9038: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9039: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9045: f64 = f64::NAN;
        let mut j_4_9046: i64 = 0;
        let mut p_3_9051: i64 = 0;
        let mut p_4_9052: f64 = f64::NAN;
        let mut p_5_9053: f64 = f64::NAN;
        let mut x_3_9055: i64 = 0;
        let mut x_4_9056: i64 = 0;
        let mut x_5_9057: i64 = 0;
        let mut y_3_9061: i64 = 0;
        let mut y_4_9062: i64 = 0;
        let mut s_3_9071: f64 = f64::NAN;
        let mut s_4_9072: i64 = 0;
        k_6239 = self.f_wk_88(&c_6237, &o_6238);
        if (self.g_def_6211.pal_.get().some() && o_6238.page_.get().some()) {
            x0_6240 = o_6238.page_.get();;
            k_6239.storm_.set((x0_6240 == Sym(134)));;
            k_6239.snow_.set((x0_6240 == Sym(135)));;
            k_6239.rain_.set((((((x0_6240 == Sym(133)) || (x0_6240 == Sym(134))) || (x0_6240 == Sym(137))) || (x0_6240 == Sym(138))) || (x0_6240 == Sym(139))));;
        }
        S_6241 = c_6237.st_.r().pc_.get();
        dt_6242 = k_6239.dt_.get();
        self.g_DD_4030.set(self.g_D_6215.clone());;
        if !S_6241.clone().some() {
            S_6241 = { let t0 = c_6237.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6239.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6239.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6239.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6239.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6239.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6239.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_6211.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { T_: Cell::new(t9), wi_: Cell::new(f64::NAN), nh_: Cell::new(f64::NAN), nt_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), cap_: Cell::new(f64::NAN), hurry_: Cell::new(f64::NAN), ltng_: Cell::new(f64::NAN), flo_: Cell::new(f64::NAN), cov_: Cell::new(f64::NAN), wet_: Cell::new(f64::NAN), fog_: Cell::new(f64::NAN), W_: JC::new(<Arr<f64>>::u()), ice_: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), rnf_: Cell::new(f64::NAN), snf_: Cell::new(f64::NAN), hlf_: Cell::new(f64::NAN), lfn_: Cell::new(f64::NAN), gu_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), op_: Cell::new(f64::NAN), dp_: Cell::new(f64::NAN), lean_: Cell::new(f64::NAN), lt_: Cell::new(f64::NAN), fi_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), sfr_: JC::new(<R<S22>>::u()), lit_: Cell::new(f64::NAN), A_: JC::new(<NMap<R<S23>>>::u()), rd_: Cell::new(f64::NAN), C_: JC::new(<NMap<R<S23>>>::u()), ow_: JC::new(<R<S24>>::u()), eg_: Cell::new(f64::NAN), tr_: JC::new(<Arr<Arr<f64>>>::u()), dfa_: Cell::new(f64::NAN), lf_: JC::new(<Arr<R<S25>>>::u()), rn_: JC::new(<Arr<R<S26>>>::u()), sf_: JC::new(<Arr<R<S27>>>::u()), hl_: JC::new(<Arr<R<S28>>>::u()), k0_: JC::new(<R<S12>>::u()), bg_: Cell::new(t16), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S29>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6241.base_.get());;
            S_6241.k0_.set(k_6239.clone());;
            S_6241.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6241.page_.set(o_6238.page_.get());;
            S_6241.wy_.set((o_6238.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6239, &S_6241) as f64); S_6241.wi_.set(t23); };
            S_6241.W_.r().setf(S_6241.wi_.get(), 1.0);;
            {  let t24 = S_6241.W_.r().slice(f64::NAN, f64::NAN); S_6241.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6239.el_.get(); S_6241.e3_.set(t26); t26 }; S_6241.e2_.set(t25); };
            self.f_anon_1000(&self.g_M_6214);
            if self.g_def_6211.init_.get().some() {
                self.f_anon_1006(&S_6241);
            }
        }
        e1_6247 = (1.0 - m::exp(((-dt_6242) * (if self.g_def_6211.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6241.T_.get(); let t28 = (t27 + dt_6242); S_6241.T_.set(t28);  };
        {  let t29 = S_6241.dr_.get(); let t30 = (t29 + (dt_6242 * (0.8 + (k_6239.wf_.get() * 9.0)))); S_6241.dr_.set(t30);  };
        {  let t31 = S_6241.wv_.get(); let t32 = (t31 + (dt_6242 * (1.6 + (k_6239.wf_.get() * 5.0)))); S_6241.wv_.set(t32);  };
        {  let t33 = S_6241.cx_.get(); let t34 = (t33 + (dt_6242 * (2.6 + (k_6239.wf_.get() * 9.0)))); S_6241.cx_.set(t34);  };
        {  let t35 = S_6241.la_.get(); let t36 = (t35 + ((((if (k_6239.lights_.get() || k_6239.rain_.get()) { 1 } else { 0 }) as f64) - S_6241.la_.get()) * e1_6247)); S_6241.la_.set(t36);  };
        {  let t37 = S_6241.wr_.get(); let t38 = (t37 + ((((if k_6239.rain_.get() { 1 } else { 0 }) as f64) - S_6241.wr_.get()) * e1_6247)); S_6241.wr_.set(t38);  };
        {  let t39 = S_6241.sn_.get(); let t40 = (t39 + ((((if k_6239.snow_.get() { 1 } else { 0 }) as f64) - S_6241.sn_.get()) * e1_6247)); S_6241.sn_.set(t40);  };
        {  let t41 = S_6241.cl_.get(); let t42 = (t41 + ((((if k_6239.cloudy_.get() { 1 } else { 0 }) as f64) - S_6241.cl_.get()) * e1_6247)); S_6241.cl_.set(t42);  };
        {  let t43 = S_6241.st_.get(); let t44 = (t43 + ((((if k_6239.storm_.get() { 1 } else { 0 }) as f64) - S_6241.st_.get()) * e1_6247)); S_6241.st_.set(t44);  };
        {  let t45 = S_6241.hz_.get(); let t46 = (t45 + ((k_6239.haze_.get() - S_6241.hz_.get()) * e1_6247)); S_6241.hz_.set(t46);  };
        if self.g_def_6211.pal_.get().some() {
            x0_3_9023 = (1.0 - m::exp(((-dt_6242) * 0.42)));;
            {  let t47 = S_6241.e3_.get(); let t48 = (t47 + ((k_6239.el_.get() - S_6241.e3_.get()) * x0_3_9023)); S_6241.e3_.set(t48);  };
            {  let t49 = S_6241.e2_.get(); let t50 = (t49 + ((S_6241.e3_.get() - S_6241.e2_.get()) * x0_3_9023)); S_6241.e2_.set(t50);  };
            k_6239.el_.set(S_6241.e2_.get());;
        }
        wd_6248 = self.f_clamp_2_0(((k_6239.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6249 = self.f_clamp_2_0(((0.12 - k_6239.el_.get()) / 0.5), 0, 1);
        w3_6250 = [wd_6248, ((1.0 - wd_6248) - wn_6249), wn_6249];
        {  let t51 = S_6241.bt_.get(); let t52 = (t51 + dt_6242); S_6241.bt_.set(t52);  };
        if (S_6241.bt_.get() > S_6241.bg_.get()) {
            S_6241.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6241.bg_.set(t53); };
            {  let t54 = S_6241.bi_.get(); let n_ = t54 + 1.0; S_6241.bi_.set(n_);  };
            S_6241.bp_.set(({ let t56 = self.g_def_6211.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6241.bi_.get() % (({ let t55 = self.g_def_6211.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6241.st_.get() * self.f_smooth01_150_1(S_6241.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150_1(S_6241.bt_.get(), 2.4, 4.2))); S_6241.bo_.set(t57); };
        ew_6251 = (1.0 - m::exp(((-dt_6242) * 0.55)));
        S_6241.page_.set(o_6238.page_.get());;
        if (o_6238.wind_.get() >= 20.0) {
            S_6241.wy_.set(true);;
        } else {
            if (o_6238.wind_.get() < 16.0) {
                S_6241.wy_.set(false);;
            }
        }
        wi_6252 = i64f({  let t58 = (self.f_wxi_638(&k_6239, &S_6241) as f64); S_6241.wi_.set(t58); t58 });;
        i_6245 = 0;;
        'l1: while (i_6245 < 12) {
            { let t59 = S_6241.W1_.get(); let t60 = i_6245; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6245 == wi_6252) { 1 } else { 0 }) as f64) - S_6241.W1_.r().get(i_6245)) * ew_6251)); t59.set(t60, t62);  };
            { let t63 = S_6241.W_.get(); let t64 = i_6245; let t65 = t63.get(t64); let t66 = (t65 + ((S_6241.W1_.r().get(i_6245) - S_6241.W_.r().get(i_6245)) * ew_6251)); t63.set(t64, t66);  };
            i_6245 = i_6245 + 1;
        }
        k_6239.w3_.set(w3_6250);;
        S_6241.k_.set(k_6239.clone());;
        S_6241.M_.set(self.g_M_6214.clone());;
        k_6239.la_.set(S_6241.la_.get());;
        G_6253 = (if self.g_def_6211.gl_.get().some() { self.f_glowOf_640(&self.g_def_6211.gl_.get(), &S_6241.W_.get(), w3_6250) } else { self.g_def_6211.glow_.get() });
        gc_6254 = self.f_m3_628(&G_6253.c_.get(), w3_6250);
        gsr_6255 = self.f_n3_629(&G_6253.s_.get(), w3_6250);
        vg_6256 = self.f_n3_629(&{ let t67 = G_6253.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6250);
        back_6257 = self.f_m3_628(&{ let t68 = (self.g_def_6211.mats_.r().dg(self.g_names_6212.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6250);
        cl_6258 = S_6241.cl_.get();
        wr_6259 = S_6241.wr_.get();
        st_6260 = S_6241.st_.get();
        sno_6261 = S_6241.sn_.get();
        wash_6262 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_6211.wo_.get(); if t70.some() { t70 } else { self.g_def_6211.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_6211.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6259) + (0.4 * st_6260))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6261 * 0.45));
        nt_6263 = self.f_clamp_2_0((wn_6249 + (w3_6250[1] * 0.35)), 0, 1);
        if tr(self.g_def_6211.wk_.get()) {
            wash_6262 = self.f_mix_4(&wash_6262, &self.g_def_6211.wo_.get(), (self.g_def_6211.wk_.get() * (1.0 - (sno_6261 * 0.6))));;
        }
        wash_2_9034 = self.f_mix_4(&wash_6262, &self.f_mix_4(&{ let t72 = self.g_def_6211.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6259) + (0.2 * st_6260))), nt_6263);;
        S_6241.fz_.set(({ let t73 = S_6241.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6239.fl_.get() - { let t74 = S_6241.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6242) * 2.6))))));;
        fl_6264 = (S_6241.fz_.get() * 0.42);
        pa_6265 = (!self.g_def_6211.pal_.get().some() || !(self.g_pkS_6231.get().same(&S_6241.clone())));
        ph_6266 = 0;
        ck_6267 = pa_6265;
        if !pa_6265 {
            self.g_pkH_6232.set(((self.g_pkH_6232.get() + 1) % 4));;
            ph_6266 = self.g_pkH_6232.get();;
        }
        if self.g_def_6211.pal_.get().some() {
            i_2_9024 = 0;;
            'l2: while (i_2_9024 < 12) {
                l_g_PQ9_6230.seti(i_2_9024, i64f(m::round((S_6241.W_.r().get(i_2_9024) * 500.0))));;
                i_2_9024 = i_2_9024 + 1;
            }
            i_3_9025 = 0;;
            'l3: while (i_3_9025 < 3) {
                l_g_PQ9_6230.seti((12 + i_3_9025), i64f(m::round((vg(&w3_6250, i_3_9025) * 500.0))));;
                i_3_9025 = i_3_9025 + 1;
            }
            l_g_PQ9_6230.seti(15, i64f(m::round((S_6241.hz_.get() * 500.0))));;
            l_g_PQ9_6230.seti(16, i64f(m::round((S_6241.la_.get() * 500.0))));;
            l_g_PQ9_6230.seti(17, i64f(m::round((S_6241.wr_.get() * 500.0))));;
            l_g_PQ9_6230.seti(18, i64f(m::round(({ let t75 = S_6241.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6265 {
                i_4_9026 = 0;;
                'l4: while (i_4_9026 < 19) {
                    if !same(l_g_PK9_6229.get(((ph_6266 * 19) + i_4_9026)), l_g_PQ9_6230.get(i_4_9026)) {
                        ck_6267 = true;;
                    }
                    i_4_9026 = i_4_9026 + 1;
                }
            }
            if ck_6267 {
                i_5_9027 = 0;;
                'l5: while (i_5_9027 < 76) {
                    if (pa_6265 || (i64f(m::floor(((i_5_9027 as f64) / 19.0))) == ph_6266)) {
                        l_g_PK9_6229.set(i_5_9027, l_g_PQ9_6230.get((i_5_9027 % 19)));;
                    }
                    i_5_9027 = i_5_9027 + 1;
                }
            }
        }
        if ck_6267 {
            self.g_pkS_6231.set(S_6241.clone());; i_6_9028 = ph_6266;;
            'l6: while (i_6_9028 < 69) {
                q_6268 = self.g_def_6211.mats_.r().dg(self.g_names_6212.get(i_6_9028));
                op_6269 = { let t76 = q_6268._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6270 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6268._1_.get(), q_6268._2_.get(), q_6268._3_.get()]), w3_6250);
                dd_6271 = (1.0 - (q_6268._0_.get() / 6.4));
                resp_6272 = (if (op_6269.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6271) * dd_6271)) } else { op_6269.g_.get() });
                if self.g_def_6211.pal_.get().some() {
                    col_6270 = self.f_palOf_639(&self.g_def_6211.pal_.get(), self.g_names_6212.get(i_6_9028), &q_6268, &S_6241.W_.get(), w3_6250);;
                }
                if op_6269.lm_.get().some() {
                    col_6270 = self.f_mix_4(&col_6270, &self.f_m3_628(&op_6269.lm_.get(), w3_6250), S_6241.lm_.get());;
                }
                if op_6269.off_.get().some() {
                    col_6270 = self.f_mix_4(&self.f_m3_628(&op_6269.off_.get(), w3_6250), &col_6270, S_6241.la_.get());;
                }
                if tr(op_6269.bank_.get()) {
                    col_2_9037 = self.f_mix_4(&col_6270, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6261 * (0.42 - (0.27 * wn_6249))));;
                    col_6270 = self.f_mix_4(&self.f_scl_5(&col_2_9037, ((1.0 - (0.13 * wr_6259)) - (0.17 * st_6260))), &wash_2_9034, 0.12);;
                } else {
                    if tr(op_6269.blt_.get()) {
                        col_6270 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6270, m::min(1.0, (S_6241.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6269.e_.get()) && !self.g_def_6211.pal_.get().some()) {
                            col_3_9038 = self.f_mix_4(&col_6270, &wash_2_9034, m::min(0.85, (cl_6258 * (((((0.34 + (0.13 * wr_6259)) + (0.09 * st_6260)) * ({ let t77 = self.g_def_6211.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_6211.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6271))) * (if (op_6269.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_9028 != 0) { 0.0 } else { 0.3 })))));;
                            col_6270 = self.f_scl_5(&col_3_9038, (1.0 - ((((0.05 * cl_6258) + (0.09 * wr_6259)) + (0.12 * st_6260)) * (if (op_6269.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9039 = self.f_mix_4(&col_6270, &back_6257, (if tr(op_6269.e_.get()) { 0.0 } else { ((S_6241.hz_.get() * 0.55) * (if (i_6_9028 != 0) { (0.35 + (0.65 * dd_6271)) } else { 0.0 })) }));;
                if ((fl_6264 > 0.004) && !self.g_def_6211.pal_.get().some()) {
                    col_4_9039 = self.f_mix_4(&col_4_9039, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6264 * (0.15 + (0.85 * dd_6271))));;
                }
                g1_6273 = ((gsr_6255 * resp_6272) * (if self.g_def_6211.pal_.get().some() { (if (i_6_9028 != 0) { ((1.0 - (0.75 * w3_6250[1])) - (0.45 * w3_6250[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6258)) - (0.1 * st_6260)) }));
                j_6246 = 0;;
                'l7: while (j_6246 < 32) {
                    u_6274 = ((j_6246 as f64) / ((32 - 1) as f64));
                    v_6275 = (if (tr(op_6269.e_.get()) || tr(op_6269.ns_.get())) { 1.0 } else { (vg_6256 + ((1.0 - vg_6256) * m::min(1.0, (u_6274 * 1.6)))) });
                    a_6276 = (((g1_6273 * u_6274) * u_6274) * (3.0 - (2.0 * u_6274)));
                    p_6277 = (((i_6_9028 * 32) + j_6246) * 3);
                    x_6243 = 0;;
                    'l8: while (x_6243 < 3) {
                        l_g_LUT_6220.set((p_6277 + x_6243), (((col_4_9039.get(x_6243) * v_6275) * (1.0 - a_6276)) + (gc_6254.get(x_6243) * a_6276)));;
                        x_6243 = x_6243 + 1;
                    }
                    j_6246 = j_6246 + 1;
                }
                rm_6278 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6250) * (1.0 - (0.3 * wr_6259)));
                sn_6279 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9039, (0.12 + (0.42 * wn_6249)));
                x_3_9055 = 0;;
                'l9: while (x_3_9055 < 3) {
                    l_g_RIM_6221.set(((i_6_9028 * 3) + x_3_9055), ((if (x_3_9055 == 0) { 255.0 } else { ((gc_6254.get(x_3_9055) * 0.5) + 127.0) }) * rm_6278));;
                    l_g_SNO_6222.set(((i_6_9028 * 3) + x_3_9055), sn_6279.get(x_3_9055));;
                    x_3_9055 = x_3_9055 + 1;
                }
                if tr(op_6269.nr_.get()) {
                    l_g_RIM_6221.seti((i_6_9028 * 3), (-1));;
                }
                if tr(op_6269.nc_.get()) {
                    l_g_NC_6225.seti(i_6_9028, 1);;
                }
                i_6_9028 = (i_6_9028 + (if pa_6265 { 1 } else { 4 }));;
            }
        }
        gx_6280 = G_6253.x_.get();
        gy_6281 = G_6253.y_.get();
        key_6282 = ((((i64f(m::round((gx_6280 * 4.0))) * 8192) + i64f(m::round((gy_6281 * 4.0)))) * 8192) + i64f(m::round(G_6253.r_.get())));
        if ((key_6282 as f64) != self.g_gkey_6228.get()) {
            self.g_gkey_6228.set((key_6282 as f64));;
            y_6244 = 0;;
            'l10: while (y_6244 < 64) {
                x_4_9056 = 0;;
                'l11: while (x_4_9056 < 128) {
                    i_7_9029 = (((x_4_9056 as f64) - gx_6280) / G_6253.r_.get());;
                    j_3_9045 = (((y_6244 as f64) - gy_6281) / (G_6253.r_.get() * { let t79 = G_6253.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6227.seti(((y_6244 * 128) + x_4_9056), (if (((i_7_9029 * i_7_9029) + (j_3_9045 * j_3_9045)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_9029 * i_7_9029) + (j_3_9045 * j_3_9045)))) * ((32 - 1) as f64)))) }));;
                    x_4_9056 = x_4_9056 + 1;
                }
                y_6244 = y_6244 + 1;
            }
        }
        self.g_B_4029.set(S_6241.buf_.get());;
        self.g_B_4029.r().put(&S_6241.base_.r(), f64::NAN);
        if !self.g_def_6211.noBank_.get() {
            self.f_bank_633(&k_6239, &S_6241, &self.g_M_6214, &self.g_def_6211);
        }
        if self.g_def_6211.dyn__.get().some() {
            self.f_anon_1010(&k_6239, &S_6241, &self.g_M_6214, &c_6237);
        }
        y_3_9061 = 0;;
        'l12: while (y_3_9061 < 64) {
            i_8_9030 = self.f_pI_615_1(0, y_3_9061);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_9030 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_9030 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_9030 - 3); let t82 = self.g_B_4029.r().geti(i_8_9030); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9031 = self.f_pI_615_1(127, y_3_9061);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9031 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9031 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9031 + 3); let t91 = self.g_B_4029.r().geti(i_9_9031); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9061 = y_3_9061 + 1;
        }
        j_4_9046 = 1;;
        'l13: while (j_4_9046 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_1((-3), (-j_4_9046)) as f64), (self.f_pI_615_1((-3), 0) as f64), (self.f_pI_615_1(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_1((-3), (63 + j_4_9046)) as f64), (self.f_pI_615_1((-3), 63) as f64), (self.f_pI_615_1(131, 63) as f64));
            j_4_9046 = j_4_9046 + 1;
        }
        ss_6283 = self.f_n3_629(&(if self.g_def_6211.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6250);
        ez_6284 = 0.0;
        rk_6287 = 1.0;
        if (self.g_def_6211.pal_.get().some() && (w3_6250[0] < 0.999)) {
            i_10_9032 = 0;;
            'l14: while (i_10_9032 < 12) {
                ez_6284 = (ez_6284 + (S_6241.W_.r().get(i_10_9032) * ((self.g_EDGE_4114.at(i_10_9032)[0] * w3_6250[1]) + (self.g_EDGE_4114.at(i_10_9032)[1] * w3_6250[2]))));;
                i_10_9032 = i_10_9032 + 1;
            }
            rk_6287 = w3_6250[0];;
        }
        tr_6288 = { let t98 = self.g_def_6211.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6289 = (tr_6288[0] * ss_6283);
        s1_6290 = (tr_6288[1] * ss_6283);
        s2_6291 = (tr_6288[2] * ss_6283);
        sa_6292 = k_6239.sa_.get();
        Z_6293 = self.g_B_4029.get();
        y_4_9062 = 0;; o_2_9021 = 0;;
        'l15: while (y_4_9062 < 64) {
            x_5_9057 = 0;; i_11_9033 = self.f_pI_615_1(0, y_4_9062);;
            'l16: while (x_5_9057 < 128) {
                m_6294 = Z_6293.geti(i_11_9033);;
                d_6295 = l_g_D_6215.get(m_6294);;
                p_3_9051 = (((m_6294 * 32) + l_g_GM_6227.geti(((y_4_9062 * 128) + x_5_9057))) * 3);;
                r_6297 = l_g_LUT_6220.get(p_3_9051);;
                g_6298 = l_g_LUT_6220.get((p_3_9051 + 1));;
                b_6299 = l_g_LUT_6220.get((p_3_9051 + 2));;
                if !(l_g_EM_6223.geti(m_6294) != 0) {
                    u1_6300 = l_g_DN_6216.get(Z_6293.geti((i_11_9033 - 136)));;
                    l1_6301 = l_g_DN_6216.get(Z_6293.geti((i_11_9033 - 1)));;
                    if !(l_g_NS_6224.geti(m_6294) != 0) {
                        s_6296 = 0.0;;
                        if (u1_6300 > d_6295) {
                            s_6296 = 0.3;;
                        } else {
                            if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 + 136))) > d_6295) {
                                s_6296 = 0.26;;
                            } else {
                                if (l1_6301 > d_6295) {
                                    s_6296 = 0.26;;
                                } else {
                                    if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 + 1))) > d_6295) {
                                        s_6296 = 0.16;;
                                    } else {
                                        if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - (2 * 136)))) > d_6295) {
                                            s_6296 = 0.19;;
                                        } else {
                                            if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 + (2 * 136)))) > d_6295) {
                                                s_6296 = 0.16;;
                                            } else {
                                                if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - 2))) > d_6295) {
                                                    s_6296 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - (3 * 136)))) > d_6295) {
                                                        s_6296 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 + (3 * 136)))) > d_6295) {
                                                            s_6296 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - 3))) > d_6295) {
                                                                s_6296 = 0.06;;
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
                        if tr(s_6296) {
                            r_6297 = (r_6297 * (1.0 - (s_6296 * s0_6289)));;
                            g_6298 = (g_6298 * (1.0 - (s_6296 * s1_6290)));;
                            b_6299 = (b_6299 * (1.0 - (s_6296 * s2_6291)));;
                        }
                    }
                    if ((((ez_6284 > 0.02) && !(l_g_NS_6224.geti(m_6294) != 0)) && (d_6295 > 0.85)) && (l_g_RIM_6221.get((m_6294 * 3)) >= 0.0)) {
                        s_3_9071 = (d_6295 - 0.4);;
                        if ((u1_6300 < s_3_9071) || ((if ((x_5_9057 as f64) < gx_6280) { l_g_DN_6216.get(Z_6293.geti((i_11_9033 + 1))) } else { l1_6301 }) < s_3_9071)) {
                            eg_6285 = ((ez_6284 * (0.16 + (((1 * l_g_GM_6227.geti(((y_4_9062 * 128) + x_5_9057))) as f64) / ((32 - 1) as f64)))) * (if (u1_6300 < s_3_9071) { 1.0 } else { 0.8 }));;
                            if (eg_6285 > 0.9) {
                                eg_6285 = 0.9;;
                            }
                            r_6297 = (r_6297 + ((gc_6254.get(0) - r_6297) * eg_6285));;
                            g_6298 = (g_6298 + ((gc_6254.get(1) - g_6298) * eg_6285));;
                            b_6299 = (b_6299 + ((gc_6254.get(2) - b_6299) * eg_6285));;
                        }
                    }
                    s_4_9072 = (m_6294 * 3);;
                    if (l_g_RIM_6221.get(s_4_9072) >= 0.0) {
                        if (u1_6300 < d_6295) {
                            if (((sa_6292 > 0.05) && !(l_g_NS_6224.geti(m_6294) != 0)) && !(l_g_NC_6225.geti(m_6294) != 0)) {
                                r_6297 = (r_6297 + ((l_g_SNO_6222.get(s_4_9072) - r_6297) * sa_6292));;
                                g_6298 = (g_6298 + ((l_g_SNO_6222.get((s_4_9072 + 1)) - g_6298) * sa_6292));;
                                b_6299 = (b_6299 + ((l_g_SNO_6222.get((s_4_9072 + 2)) - b_6299) * sa_6292));;
                            } else {
                                r_6297 = (r_6297 + ((rk_6287 * l_g_RIM_6221.get(s_4_9072)) * (1.0 - (r_6297 / 255.0))));;
                                g_6298 = (g_6298 + ((rk_6287 * l_g_RIM_6221.get((s_4_9072 + 1))) * (1.0 - (g_6298 / 255.0))));;
                                b_6299 = (b_6299 + ((rk_6287 * l_g_RIM_6221.get((s_4_9072 + 2))) * (1.0 - (b_6299 / 255.0))));;
                            }
                        } else {
                            if (l1_6301 < d_6295) {
                                s0b_6286 = (0.5 * rk_6287);;
                                r_6297 = (r_6297 + ((l_g_RIM_6221.get(s_4_9072) * s0b_6286) * (1.0 - (r_6297 / 255.0))));;
                                g_6298 = (g_6298 + ((l_g_RIM_6221.get((s_4_9072 + 1)) * s0b_6286) * (1.0 - (g_6298 / 255.0))));;
                                b_6299 = (b_6299 + ((l_g_RIM_6221.get((s_4_9072 + 2)) * s0b_6286) * (1.0 - (b_6299 / 255.0))));;
                            } else {
                                if ((((sa_6292 > 0.4) && !(l_g_NS_6224.geti(m_6294) != 0)) && !(l_g_NC_6225.geti(m_6294) != 0)) && (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - (2 * 136)))) < d_6295)) {
                                    p_4_9052 = ((sa_6292 - 0.4) * 1.1);;
                                    r_6297 = (r_6297 + ((l_g_SNO_6222.get(s_4_9072) - r_6297) * p_4_9052));;
                                    g_6298 = (g_6298 + ((l_g_SNO_6222.get((s_4_9072 + 1)) - g_6298) * p_4_9052));;
                                    b_6299 = (b_6299 + ((l_g_SNO_6222.get((s_4_9072 + 2)) - b_6299) * p_4_9052));;
                                } else {
                                    if (((((sa_6292 > 0.7) && !(l_g_NS_6224.geti(m_6294) != 0)) && !(l_g_NC_6225.geti(m_6294) != 0)) && (d_6295 > 3.0)) && (l_g_DN_6216.get(Z_6293.geti((i_11_9033 - (3 * 136)))) < d_6295)) {
                                        p_5_9053 = 0.5;;
                                        r_6297 = (r_6297 + ((l_g_SNO_6222.get(s_4_9072) - r_6297) * p_5_9053));;
                                        g_6298 = (g_6298 + ((l_g_SNO_6222.get((s_4_9072 + 1)) - g_6298) * p_5_9053));;
                                        b_6299 = (b_6299 + ((l_g_SNO_6222.get((s_4_9072 + 2)) - b_6299) * p_5_9053));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_9021, r_6297);;
                l_g_fb_5.set((o_2_9021 + 1), g_6298);;
                l_g_fb_5.set((o_2_9021 + 2), b_6299);;
                x_5_9057 = x_5_9057 + 1; i_11_9033 = i_11_9033 + 1; o_2_9021 = (o_2_9021 + 3);;
            }
            y_4_9062 = y_4_9062 + 1;
        }
        if (!self.g_def_6211.noBank_.get() && (S_6241.bo_.get() > 0.05)) {
            self.f_warm_652((S_6241.bp_.get()[0] + 3.0), (S_6241.bp_.get()[1] + 17.0), 26, (0.24 * S_6241.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_6211.post_.get().some() {
            self.f_anon_1011(&k_6239, &S_6241, &self.g_M_6214);
        }
        if !self.g_def_6211.ownWx_.get() {
            self.f_splashes_647(&k_6239, &S_6241, &self.g_M_6214, &self.g_def_6211);
            self.f_rainStrips_645(&k_6239, &S_6241, wn_6249, 6.4);
            self.f_flakes_646(&k_6239, &S_6241, 6.4);
        }
    }

    fn f___frame_1059(&self, op_6711: f64, t_6712: f64, dt_6713: f64, tod_6714: Sym, wx_6715: Sym, wind_6716: f64, page_6717: Sym, haze_6718: f64, lights_6719: bool, k_6720: f64, tt_6721: f64, p_6722: f64) {
        let mut o_6723: R<S0> = <R<S0>>::u();
        let mut a_6724: R<S1> = <R<S1>>::u();
        let mut q_6725: R<S2> = <R<S2>>::u();
        let mut q_2_9278: R<S2> = <R<S2>>::u();
        let mut q_4_9280: R<S2> = <R<S2>>::u();
        let mut a_2_9281: R<S1> = <R<S1>>::u();
        let mut a_3_9282: R<S1> = <R<S1>>::u();
        let mut a_4_9283: R<S1> = <R<S1>>::u();
        if (op_6711 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6723 = R::new(S0 { tod_: Cell::new(tod_6714), wx_: Cell::new(wx_6715), wind_: Cell::new(wind_6716), haze_: Cell::new(haze_6718), lights_: Cell::new(lights_6719), future_: Cell::new(wx_6715), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6717) });
        self.g___c_308.t_.set(t_6712);;
        self.g___c_308.dt_.set(dt_6713);;
        if (op_6711 == 1.0) {
            q_6725 = self.f_evCtx_154(&o_6723, &self.g___c_308);;
            a_6724 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6720)), t0_: Cell::new(t_6712), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6721), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6724.clone());;
            if (a_6724.d_.r().start_.get()).some() {
                self.call0((a_6724.d_.r().start_.get()), &a_6724.clone(), &q_6725.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6724.skip_.get());;
            self.g___dur_311.set(a_6724.dur_.get());;
            if a_6724.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6711 == 2.0) {
            a_2_9281 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9281.clone().some() {
                a_2_9281.tt_.set(tt_6721);;
                a_2_9281.p_.set(p_6722);;
                if (a_2_9281.d_.r().draw_.get()).some() {
                    q_2_9278 = self.f_evCtx_154(&o_6723, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9281.d_.r().draw_.get()), &a_2_9281.clone(), &q_2_9278.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6711 == 3.0) {
            a_3_9282 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9282.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9282.d_.r().end_.get()).some() {
                    q_4_9280 = self.f_evCtx_154(&o_6723, &self.g___c_308);;
                    self.call2((a_3_9282.d_.r().end_.get()), &a_3_9282.clone(), &q_4_9280.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9283 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9283.clone().some() {
            a_4_9283.tt_.set(tt_6721);;
            a_4_9283.p_.set(p_6722);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_999(&self.g___c_308, &o_6723);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_3(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_2(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7152: i64 = 0;
        let mut y_2_7153: i64 = 0;
        x_2_7152 = x_1316;;
        y_2_7153 = y_1317;;
        if ((((x_2_7152 < 0) || (y_2_7153 < 0)) || (x_2_7152 >= 128)) || (y_2_7153 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7153 * 128) + x_2_7152)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7152, y_2_7153, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8106: i64 = 0;
        let mut y_2_8107: i64 = 0;
        x_2_8106 = i64f(m::floor(x_4208));;
        y_2_8107 = i64f(m::floor(y_4209));;
        if (((((x_2_8106 >= 0) && (y_2_8107 >= 0)) && (x_2_8106 < 128)) && (y_2_8107 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_1(x_2_8106, y_2_8107))) < d_4210)) {
            self.f_ep_141(x_2_8106, y_2_8107, &col_4211, a_4212);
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

    fn f_anon_1015(&self, e_6341: &R<S1>, q_6342: &R<S2>) {
        self.f_bird_653((-6.0 + (e_6341.p_.get() * 140.0)), ((26.0 - (9.0 * m::sin((e_6341.p_.get() * 3.141592653589793)))) + (1.5 * m::sin((e_6341.p_.get() * 30.0)))), (m::sin((e_6341.tt_.get() * 9.0)) > 0.0), &(if q_6342.day_.get() { Arr::of(vec![76.0, 108.0, 180.0]) } else { Arr::of(vec![44.0, 52.0, 88.0]) }), self.f_env_151(e_6341.p_.get(), 0.02, 0.98), 2.45);
    }

    fn f_anon_1013(&self, e_6337: &R<S1>) {
        let mut a_6338: f64 = f64::NAN;
        let mut i_6339: i64 = 0;
        a_6338 = self.f_env_151(e_6337.p_.get(), 0.2, 0.6);
        i_6339 = 0;;
        'l1: while (i_6339 < 11) {
            self.f_pd_626(((92.0 - (e_6337.p_.get() * 26.0)) + (i_6339 as f64)), ((6.0 + (e_6337.p_.get() * 9.0)) - ((i_6339 as f64) * 0.4)), 0.25, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6338 * (1.0 - ((i_6339 as f64) / 11.0))));
            i_6339 = i_6339 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1015 => { self.f_anon_1015(a0_, a1_); },
            1013 => { self.f_anon_1013(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1001(&self, x_6308: f64) -> f64 {
        let mut i_6744: f64 = f64::NAN;
        i_6744 = m::abs((x_6308 - 74.5));;
        return ((33.4 + (6.6 * (1.0 - self.f_smooth01_150_4(i_6744, (if (x_6308 < 74.0) { 2 } else { 4 }), (if (x_6308 < 74.0) { 12 } else { 19 }))))) - (((4.0 * self.f_hsh_84_1(i64f(m::floor((x_6308 / 4.0))))) + (2.0 * self.f_hsh_84_1((i64f(m::floor((x_6308 / 9.0))) + 40)))) * self.f_smooth01_150_4(i_6744, 3, 10)));
    }

    fn f_anon_1002(&self, x_6309: f64) -> f64 {
        return (41.6 + (0.6 * m::sin((x_6309 * 0.3))));
    }

    fn f_anon_1003(&self, x_6310: f64) -> f64 {
        return (42.6 + (0.5 * m::sin((x_6310 * 0.17))));
    }

    fn f_gy_949_1(&self, x_5882: f64) -> f64 {
        return (if (x_5882 < 71.0) { (51.0 + (6.0 * self.f_smooth01_150_4(x_5882, 26, 60))) } else { (57.0 - (4.0 * self.f_smooth01_150_4(x_5882, 84, 116))) });
    }

    fn f_anon_1004(&self, x_6311: f64) -> f64 {
        return m::min((self.f_gy_949_1(x_6311) - 1.0), (47.0 + (0.8 * m::sin(((x_6311 * 0.13) + 1.0)))));
    }

    fn f_anon_1005(&self, x_6312: f64) -> f64 {
        return (self.f_gy_949_1(x_6312) - 0.6);
    }

    fn f_anon_969(&self, x_5970: f64) -> f64 {
        return (if (x_5970 < 60.0) { (60.6 + (m::sq(self.f_clamp_2_0(((x_5970 - 20.0) / 30.0), 0, 1)) * 6.0)) } else { (70.0 - (8.0 * self.f_smooth01_150_4(x_5970, 100, 122))) });
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            1001 => self.f_anon_1001(a0_),
            1002 => self.f_anon_1002(a0_),
            1003 => self.f_anon_1003(a0_),
            1004 => self.f_anon_1004(a0_),
            1005 => self.f_anon_1005(a0_),
            969 => self.f_anon_969(a0_),
            _ => undef_fn(f_),
        }
    }
}
