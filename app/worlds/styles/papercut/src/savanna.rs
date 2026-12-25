// Converted from the JS world "savanna" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("savanna.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 2] = [
    EvDef::new("flock", 420.0, 16.0).night().ok(|q| ((!q.rain && !q.snow) && (matches!(q.sky, Sky::Clear | Sky::Partly | Sky::Cloudy)))),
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
    ox_: Cell<f64>,
    W_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    T_: Cell<f64>,
    cl_: Cell<f64>,
    sfr_: JC<R<S22>>,
    Ld_: JC<Arr<f64>>,
    dfa_: Cell<f64>,
    wv_: Cell<f64>,
    A_: JC<R<S23>>,
    lv_: Cell<f64>,
    wi_: Cell<f64>,
    wet_: Cell<bool>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    em_: Cell<f64>,
    sp2_: JC<Arr<R<S24>>>,
    rg_: JC<Arr<Arr<f64>>>,
    rn_: JC<Arr<R<S25>>>,
    fkn_: Cell<f64>,
    fk2_: JC<Arr<R<S26>>>,
    hs_: JC<Arr<R<S27>>>,
    hp_: JC<Arr<[f64; 3]>>,
    k0_: JC<R<S12>>,
    H_: Cell<f64>,
    sh_: Cell<f64>,
    Gd_: JC<Arr<f64>>,
    wd_: Cell<f64>,
    mi_: Cell<f64>,
    fe_: Cell<f64>,
    fx_: Cell<f64>,
    tw_: Cell<f64>,
    bg_: Cell<f64>,
    fz_: Cell<f64>,
    sa2_: Cell<f64>,
    lm_: Cell<f64>,
    base_: JC<Ta<u8>>,
    buf_: JC<Ta<u8>>,
    la_: Cell<f64>,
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
    k_: JC<R<S12>>,
    M_: JC<R<S28>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { ox_: Ld::ld(r), W_: Ld::ld(r), P_: Ld::ld(r), G_: Ld::ld(r), T_: Ld::ld(r), cl_: Ld::ld(r), sfr_: Ld::ld(r), Ld_: Ld::ld(r), dfa_: Ld::ld(r), wv_: Ld::ld(r), A_: Ld::ld(r), lv_: Ld::ld(r), wi_: Ld::ld(r), wet_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), em_: Ld::ld(r), sp2_: Ld::ld(r), rg_: Ld::ld(r), rn_: Ld::ld(r), fkn_: Ld::ld(r), fk2_: Ld::ld(r), hs_: Ld::ld(r), hp_: Ld::ld(r), k0_: Ld::ld(r), H_: Ld::ld(r), sh_: Ld::ld(r), Gd_: Ld::ld(r), wd_: Ld::ld(r), mi_: Ld::ld(r), fe_: Ld::ld(r), fx_: Ld::ld(r), tw_: Ld::ld(r), bg_: Ld::ld(r), fz_: Ld::ld(r), sa2_: Ld::ld(r), lm_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S63>>,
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
    el_: Cell<f64>,
    wf_: Cell<f64>,
    sa_: Cell<f64>,
    t_: Cell<f64>,
    s_: JC<R<S7>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w3_: Ld::ld(r), dt_: Ld::ld(r), el_: Ld::ld(r), wf_: Ld::ld(r), sa_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), la_: Ld::ld(r) } } }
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
    ev_: JC<Arr<R<S64>>>,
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
    /// L E K
    d: [JC<R<S29>>; 3],
    x: Extra<R<S29>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 3] = [Sym(78), Sym(71), Sym(77)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 78 => Some(0), 71 => Some(1), 77 => Some(2), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> R<S29> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S29>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r) } } }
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
    b_: Cell<f64>,
    on_: Cell<bool>,
    g_: Cell<f64>,
    vx_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), g_: Ld::ld(r), vx_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S28 {
    ord: Ord_,
    /// Hb Hp Hk Hd Hm Ht Ca Cw Cr Cg Ck Ob Ow Op Ok Od Wb Wm Wd We Wt Wk La Lm Lb Lk Lr Ld Zw Zk Zd Ze Yw Yk Yd Ye Ga Gs Gd Gk Xb Xr Kb Kd Kt Kk Ke Eb Ed Ek Ee Et gr ge gp mud pl pl2 pb pb2 tc1 tc2 tc3 tc4 tc5 sky wat mo2 moon cl1 cl3 cl2 ov3 of ov of2 ov2 of3 mi1 mi2 mi3 ice bkh bk bkt sla slt tr lf lf2 wl fg2 fg p1s p1 p1d p1c ac acl rk hol rks rkt wa2 trs um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 113],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 113] = [Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(192), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(198), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307), Sym(308), Sym(309)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 199 => Some(0), 200 => Some(1), 201 => Some(2), 202 => Some(3), 203 => Some(4), 204 => Some(5), 205 => Some(6), 206 => Some(7), 207 => Some(8), 208 => Some(9), 209 => Some(10), 210 => Some(11), 211 => Some(12), 212 => Some(13), 213 => Some(14), 214 => Some(15), 215 => Some(16), 216 => Some(17), 217 => Some(18), 218 => Some(19), 219 => Some(20), 220 => Some(21), 221 => Some(22), 222 => Some(23), 223 => Some(24), 224 => Some(25), 225 => Some(26), 226 => Some(27), 227 => Some(28), 228 => Some(29), 229 => Some(30), 230 => Some(31), 231 => Some(32), 232 => Some(33), 233 => Some(34), 234 => Some(35), 235 => Some(36), 236 => Some(37), 237 => Some(38), 238 => Some(39), 239 => Some(40), 240 => Some(41), 241 => Some(42), 242 => Some(43), 243 => Some(44), 244 => Some(45), 245 => Some(46), 246 => Some(47), 247 => Some(48), 248 => Some(49), 249 => Some(50), 250 => Some(51), 251 => Some(52), 252 => Some(53), 253 => Some(54), 192 => Some(55), 254 => Some(56), 255 => Some(57), 256 => Some(58), 257 => Some(59), 258 => Some(60), 259 => Some(61), 260 => Some(62), 261 => Some(63), 262 => Some(64), 263 => Some(65), 264 => Some(66), 265 => Some(67), 198 => Some(68), 266 => Some(69), 267 => Some(70), 268 => Some(71), 269 => Some(72), 270 => Some(73), 271 => Some(74), 272 => Some(75), 273 => Some(76), 274 => Some(77), 275 => Some(78), 276 => Some(79), 277 => Some(80), 278 => Some(81), 279 => Some(82), 280 => Some(83), 281 => Some(84), 282 => Some(85), 283 => Some(86), 284 => Some(87), 285 => Some(88), 286 => Some(89), 287 => Some(90), 288 => Some(91), 289 => Some(92), 290 => Some(93), 291 => Some(94), 292 => Some(95), 293 => Some(96), 294 => Some(97), 295 => Some(98), 296 => Some(99), 297 => Some(100), 298 => Some(101), 299 => Some(102), 300 => Some(103), 301 => Some(104), 302 => Some(105), 303 => Some(106), 304 => Some(107), 305 => Some(108), 306 => Some(109), 307 => Some(110), 308 => Some(111), 309 => Some(112), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S29 {
    ds_: Cell<f64>,
    g_: Cell<f64>,
    tip_: Cell<[f64; 2]>,
    mz_: Cell<[f64; 2]>,
    gust_: Cell<bool>,
    alt_: Cell<f64>,
    sk_: Cell<f64>,
    md_: Cell<f64>,
    x_: Cell<f64>,
    dir_: Cell<f64>,
    lev_: Cell<f64>,
    y_: Cell<f64>,
    pl_: JC<R<S30>>,
    want_: JC<R<S30>>,
    wt_: Cell<f64>,
    fs_: Cell<f64>,
    hs_: Cell<f64>,
    tn_: Cell<f64>,
    mv_: Cell<f64>,
    go_: Cell<f64>,
    t_: Cell<f64>,
    ph_: Cell<f64>,
    bk_: Cell<f64>,
    hsk_: Cell<f64>,
    out_: Cell<f64>,
    hold_: Cell<f64>,
    act_: Cell<Sym>,
    pa_: Cell<Sym>,
    pd_: JC<R<S30>>,
    rt_: Cell<f64>,
    j_: JC<R<S33>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { ds_: Ld::ld(r), g_: Ld::ld(r), tip_: Ld::ld(r), mz_: Ld::ld(r), gust_: Ld::ld(r), alt_: Ld::ld(r), sk_: Ld::ld(r), md_: Ld::ld(r), x_: Ld::ld(r), dir_: Ld::ld(r), lev_: Ld::ld(r), y_: Ld::ld(r), pl_: Ld::ld(r), want_: Ld::ld(r), wt_: Ld::ld(r), fs_: Ld::ld(r), hs_: Ld::ld(r), tn_: Ld::ld(r), mv_: Ld::ld(r), go_: Ld::ld(r), t_: Ld::ld(r), ph_: Ld::ld(r), bk_: Ld::ld(r), hsk_: Ld::ld(r), out_: Ld::ld(r), hold_: Ld::ld(r), act_: Ld::ld(r), pa_: Ld::ld(r), pd_: Ld::ld(r), rt_: Ld::ld(r), j_: Ld::ld(r) } } }
pub struct S30 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<[f64; 2]>,
    _6_: Cell<Sym>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
pub struct S31 {
    /// E K G L W Z H O C Y
    d: [JC<R<S30>>; 10],
    x: Extra<R<S30>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 10] = [Sym(71), Sym(77), Sym(73), Sym(78), Sym(89), Sym(92), Sym(74), Sym(81), Sym(69), Sym(91)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 73 => Some(2), 78 => Some(3), 89 => Some(4), 92 => Some(5), 74 => Some(6), 81 => Some(7), 69 => Some(8), 91 => Some(9), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> R<S30> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S30>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// G O Z E Y L K W C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 10] = [Sym(73), Sym(81), Sym(92), Sym(71), Sym(91), Sym(78), Sym(77), Sym(89), Sym(69), Sym(74)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 81 => Some(1), 92 => Some(2), 71 => Some(3), 91 => Some(4), 78 => Some(5), 77 => Some(6), 89 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> f64 { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// h o z s w t0 d t1 r e b
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 11] = [Sym(106), Sym(113), Sym(124), Sym(117), Sym(121), Sym(538), Sym(102), Sym(539), Sym(116), Sym(103), Sym(100)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 113 => Some(1), 124 => Some(2), 117 => Some(3), 121 => Some(4), 538 => Some(5), 102 => Some(6), 539 => Some(7), 116 => Some(8), 103 => Some(9), 100 => Some(10), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> f64 { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// h d s o w z r b e t1 t0
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 11] = [Sym(106), Sym(102), Sym(117), Sym(113), Sym(121), Sym(124), Sym(116), Sym(100), Sym(103), Sym(539), Sym(538)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 102 => Some(1), 117 => Some(2), 113 => Some(3), 121 => Some(4), 124 => Some(5), 116 => Some(6), 100 => Some(7), 103 => Some(8), 539 => Some(9), 538 => Some(10), _ => None } }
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
static K_S35: [Sym; 12] = [Sym(136), Sym(341), Sym(133), Sym(135), Sym(134), Sym(342), Sym(343), Sym(344), Sym(137), Sym(138), Sym(139), Sym(345)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 341 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 342 => Some(5), 343 => Some(6), 344 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 345 => Some(11), _ => None } }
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
    /// sky mo2 moon tc1 tc2 tc3 tc4 tc5 cl3 cl1 cl2 p1 p1s p1c p1d ov3 of ov of2 ov2 of3 mi1 pb pb2 ac acl mi2 pl pl2 mi3 rk rkt rks hol gr ge gp mud wat wa2 ice wl sla slt bk bkt bkh tr trs lf lf2 fg fg2 Ga Gs Gd Gk Xb Xr Ob Ow Op Od Ok Zw Zk Zd Ze Eb Ed Ee Et Ek Yw Yk Yd Ye La Lm Lb Lk Lr Ld Kb Kd Ke Kt Kk Wb Wm Wt Wk Wd We Ca Cw Cg Cr Ck Hb Hp Hk Hm Ht Hd um1 um2 um3 pp
    d: [JC<R<S14>>; 109],
    x: Extra<R<S14>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 109] = [Sym(263), Sym(265), Sym(198), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(267), Sym(266), Sym(268), Sym(291), Sym(290), Sym(293), Sym(292), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(256), Sym(257), Sym(294), Sym(295), Sym(276), Sym(254), Sym(255), Sym(277), Sym(296), Sym(299), Sym(298), Sym(297), Sym(251), Sym(252), Sym(253), Sym(192), Sym(264), Sym(300), Sym(278), Sym(287), Sym(282), Sym(283), Sym(280), Sym(281), Sym(279), Sym(284), Sym(301), Sym(285), Sym(286), Sym(289), Sym(288), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(210), Sym(211), Sym(212), Sym(214), Sym(213), Sym(227), Sym(228), Sym(229), Sym(230), Sym(246), Sym(247), Sym(249), Sym(250), Sym(248), Sym(231), Sym(232), Sym(233), Sym(234), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(241), Sym(242), Sym(245), Sym(243), Sym(244), Sym(215), Sym(216), Sym(219), Sym(220), Sym(217), Sym(218), Sym(205), Sym(206), Sym(208), Sym(207), Sym(209), Sym(199), Sym(200), Sym(201), Sym(203), Sym(204), Sym(202), Sym(302), Sym(303), Sym(304), Sym(305)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 263 => Some(0), 265 => Some(1), 198 => Some(2), 258 => Some(3), 259 => Some(4), 260 => Some(5), 261 => Some(6), 262 => Some(7), 267 => Some(8), 266 => Some(9), 268 => Some(10), 291 => Some(11), 290 => Some(12), 293 => Some(13), 292 => Some(14), 269 => Some(15), 270 => Some(16), 271 => Some(17), 272 => Some(18), 273 => Some(19), 274 => Some(20), 275 => Some(21), 256 => Some(22), 257 => Some(23), 294 => Some(24), 295 => Some(25), 276 => Some(26), 254 => Some(27), 255 => Some(28), 277 => Some(29), 296 => Some(30), 299 => Some(31), 298 => Some(32), 297 => Some(33), 251 => Some(34), 252 => Some(35), 253 => Some(36), 192 => Some(37), 264 => Some(38), 300 => Some(39), 278 => Some(40), 287 => Some(41), 282 => Some(42), 283 => Some(43), 280 => Some(44), 281 => Some(45), 279 => Some(46), 284 => Some(47), 301 => Some(48), 285 => Some(49), 286 => Some(50), 289 => Some(51), 288 => Some(52), 235 => Some(53), 236 => Some(54), 237 => Some(55), 238 => Some(56), 239 => Some(57), 240 => Some(58), 210 => Some(59), 211 => Some(60), 212 => Some(61), 214 => Some(62), 213 => Some(63), 227 => Some(64), 228 => Some(65), 229 => Some(66), 230 => Some(67), 246 => Some(68), 247 => Some(69), 249 => Some(70), 250 => Some(71), 248 => Some(72), 231 => Some(73), 232 => Some(74), 233 => Some(75), 234 => Some(76), 221 => Some(77), 222 => Some(78), 223 => Some(79), 224 => Some(80), 225 => Some(81), 226 => Some(82), 241 => Some(83), 242 => Some(84), 245 => Some(85), 243 => Some(86), 244 => Some(87), 215 => Some(88), 216 => Some(89), 219 => Some(90), 220 => Some(91), 217 => Some(92), 218 => Some(93), 205 => Some(94), 206 => Some(95), 208 => Some(96), 207 => Some(97), 209 => Some(98), 199 => Some(99), 200 => Some(100), 201 => Some(101), 203 => Some(102), 204 => Some(103), 202 => Some(104), 302 => Some(105), 303 => Some(106), 304 => Some(107), 305 => Some(108), _ => None } }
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
static K_S38: [Sym; 12] = [Sym(136), Sym(341), Sym(133), Sym(135), Sym(134), Sym(342), Sym(343), Sym(344), Sym(137), Sym(138), Sym(139), Sym(345)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 341 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 342 => Some(5), 343 => Some(6), 344 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 345 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> R<S39> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S39>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// sky mo2 moon cl1 cl2 cl3 ov ov2 ov3 of of2 of3 tc1 tc2 tc3 tc4 tc5 p1 p1s p1c p1d mi1 mi2 mi3 pb pb2 pl pl2 ac acl gr ge gp mud wat wa2 wl ice rk rkt rks hol sla slt bk bkt bkh tr trs lf lf2 fg fg2 Ga Gs Gd Gk Xb Xr Ob Ow Op Od Ok Zw Zk Zd Ze Eb Ed Ee Et Ek Yw Yk Yd Ye La Lm Lb Lk Lr Ld Kb Kd Ke Kt Kk Wb Wm Wt Wk Wd We Ca Cw Cg Cr Ck Hb Hp Hk Hm Ht Hd
    d: [JC<Arr<Arr<f64>>>; 105],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 105] = [Sym(263), Sym(265), Sym(198), Sym(266), Sym(268), Sym(267), Sym(271), Sym(273), Sym(269), Sym(270), Sym(272), Sym(274), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(291), Sym(290), Sym(293), Sym(292), Sym(275), Sym(276), Sym(277), Sym(256), Sym(257), Sym(254), Sym(255), Sym(294), Sym(295), Sym(251), Sym(252), Sym(253), Sym(192), Sym(264), Sym(300), Sym(287), Sym(278), Sym(296), Sym(299), Sym(298), Sym(297), Sym(282), Sym(283), Sym(280), Sym(281), Sym(279), Sym(284), Sym(301), Sym(285), Sym(286), Sym(289), Sym(288), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(210), Sym(211), Sym(212), Sym(214), Sym(213), Sym(227), Sym(228), Sym(229), Sym(230), Sym(246), Sym(247), Sym(249), Sym(250), Sym(248), Sym(231), Sym(232), Sym(233), Sym(234), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(241), Sym(242), Sym(245), Sym(243), Sym(244), Sym(215), Sym(216), Sym(219), Sym(220), Sym(217), Sym(218), Sym(205), Sym(206), Sym(208), Sym(207), Sym(209), Sym(199), Sym(200), Sym(201), Sym(203), Sym(204), Sym(202)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 263 => Some(0), 265 => Some(1), 198 => Some(2), 266 => Some(3), 268 => Some(4), 267 => Some(5), 271 => Some(6), 273 => Some(7), 269 => Some(8), 270 => Some(9), 272 => Some(10), 274 => Some(11), 258 => Some(12), 259 => Some(13), 260 => Some(14), 261 => Some(15), 262 => Some(16), 291 => Some(17), 290 => Some(18), 293 => Some(19), 292 => Some(20), 275 => Some(21), 276 => Some(22), 277 => Some(23), 256 => Some(24), 257 => Some(25), 254 => Some(26), 255 => Some(27), 294 => Some(28), 295 => Some(29), 251 => Some(30), 252 => Some(31), 253 => Some(32), 192 => Some(33), 264 => Some(34), 300 => Some(35), 287 => Some(36), 278 => Some(37), 296 => Some(38), 299 => Some(39), 298 => Some(40), 297 => Some(41), 282 => Some(42), 283 => Some(43), 280 => Some(44), 281 => Some(45), 279 => Some(46), 284 => Some(47), 301 => Some(48), 285 => Some(49), 286 => Some(50), 289 => Some(51), 288 => Some(52), 235 => Some(53), 236 => Some(54), 237 => Some(55), 238 => Some(56), 239 => Some(57), 240 => Some(58), 210 => Some(59), 211 => Some(60), 212 => Some(61), 214 => Some(62), 213 => Some(63), 227 => Some(64), 228 => Some(65), 229 => Some(66), 230 => Some(67), 246 => Some(68), 247 => Some(69), 249 => Some(70), 250 => Some(71), 248 => Some(72), 231 => Some(73), 232 => Some(74), 233 => Some(75), 234 => Some(76), 221 => Some(77), 222 => Some(78), 223 => Some(79), 224 => Some(80), 225 => Some(81), 226 => Some(82), 241 => Some(83), 242 => Some(84), 245 => Some(85), 243 => Some(86), 244 => Some(87), 215 => Some(88), 216 => Some(89), 219 => Some(90), 220 => Some(91), 217 => Some(92), 218 => Some(93), 205 => Some(94), 206 => Some(95), 208 => Some(96), 207 => Some(97), 209 => Some(98), 199 => Some(99), 200 => Some(100), 201 => Some(101), 203 => Some(102), 204 => Some(103), 202 => Some(104), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    _0_: Cell<f64>,
    _1_: JC<Arr<[f64; 2]>>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S41 {
    /// G O Z E Y L K W C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S41: [Sym; 10] = [Sym(73), Sym(81), Sym(92), Sym(71), Sym(91), Sym(78), Sym(77), Sym(89), Sym(69), Sym(74)];
#[inline] fn K_S41_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 81 => Some(1), 92 => Some(2), 71 => Some(3), 91 => Some(4), 78 => Some(5), 77 => Some(6), 89 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S41 {
    fn dg(&self, k: Sym) -> f64 { match K_S41_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S41_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S42 {
    /// G O Z E Y L K W C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 10] = [Sym(73), Sym(81), Sym(92), Sym(71), Sym(91), Sym(78), Sym(77), Sym(89), Sym(69), Sym(74)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 81 => Some(1), 92 => Some(2), 71 => Some(3), 91 => Some(4), 78 => Some(5), 77 => Some(6), 89 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> f64 { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    /// G O Z E Y L K W C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S43: [Sym; 10] = [Sym(73), Sym(81), Sym(92), Sym(71), Sym(91), Sym(78), Sym(77), Sym(89), Sym(69), Sym(74)];
#[inline] fn K_S43_(k: Sym) -> Option<usize> { match k.0 { 73 => Some(0), 81 => Some(1), 92 => Some(2), 71 => Some(3), 91 => Some(4), 78 => Some(5), 77 => Some(6), 89 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S43 {
    fn dg(&self, k: Sym) -> f64 { match K_S43_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S43_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S44 {
    /// E K stroll follow wade trot race chase prowl
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 9] = [Sym(71), Sym(77), Sym(142), Sym(143), Sym(144), Sym(145), Sym(180), Sym(186), Sym(172)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 142 => Some(2), 143 => Some(3), 144 => Some(4), 145 => Some(5), 180 => Some(6), 186 => Some(7), 172 => Some(8), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> f64 { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// E K G Z Y L W O C H
    d: [Cell<u16>; 10],
    x: Extra<u16>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 10] = [Sym(71), Sym(77), Sym(73), Sym(92), Sym(91), Sym(78), Sym(89), Sym(81), Sym(69), Sym(74)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 73 => Some(2), 92 => Some(3), 91 => Some(4), 78 => Some(5), 89 => Some(6), 81 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> u16 { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: u16) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// E K H
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S46: [Sym; 3] = [Sym(71), Sym(77), Sym(74)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 74 => Some(2), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> f64 { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    /// E K G Z Y L W O C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S50: [Sym; 10] = [Sym(71), Sym(77), Sym(73), Sym(92), Sym(91), Sym(78), Sym(89), Sym(81), Sym(69), Sym(74)];
#[inline] fn K_S50_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 73 => Some(2), 92 => Some(3), 91 => Some(4), 78 => Some(5), 89 => Some(6), 81 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S50 {
    fn dg(&self, k: Sym) -> f64 { match K_S50_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S50_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S51 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S51: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S51_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S51 {
    fn dg(&self, k: Sym) -> f64 { match K_S51_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S51_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S52 {
    /// E K O Z Y G W L C H
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S52: [Sym; 10] = [Sym(71), Sym(77), Sym(81), Sym(92), Sym(91), Sym(73), Sym(89), Sym(78), Sym(69), Sym(74)];
#[inline] fn K_S52_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 77 => Some(1), 81 => Some(2), 92 => Some(3), 91 => Some(4), 73 => Some(5), 89 => Some(6), 78 => Some(7), 69 => Some(8), 74 => Some(9), _ => None } }
impl S52 {
    fn dg(&self, k: Sym) -> f64 { match K_S52_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S52_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S53 {
    /// b p e k
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S53: [Sym; 4] = [Sym(100), Sym(114), Sym(103), Sym(109)];
#[inline] fn K_S53_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 114 => Some(1), 103 => Some(2), 109 => Some(3), _ => None } }
impl S53 {
    fn dg(&self, k: Sym) -> f64 { match K_S53_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S53_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S54 {
    /// a w r
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S54: [Sym; 3] = [Sym(99), Sym(121), Sym(116)];
#[inline] fn K_S54_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 121 => Some(1), 116 => Some(2), _ => None } }
impl S54 {
    fn dg(&self, k: Sym) -> f64 { match K_S54_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S54_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S55 {
    /// g k w r e
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S55 { fn ld(r: &mut Rd) -> Self { let _ = &r; S55 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S55: [Sym; 5] = [Sym(105), Sym(109), Sym(121), Sym(116), Sym(103)];
#[inline] fn K_S55_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 109 => Some(1), 121 => Some(2), 116 => Some(3), 103 => Some(4), _ => None } }
impl S55 {
    fn dg(&self, k: Sym) -> f64 { match K_S55_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S55_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S56 {
    /// b w p e
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S56 { fn ld(r: &mut Rd) -> Self { let _ = &r; S56 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S56: [Sym; 4] = [Sym(100), Sym(121), Sym(114), Sym(103)];
#[inline] fn K_S56_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 121 => Some(1), 114 => Some(2), 103 => Some(3), _ => None } }
impl S56 {
    fn dg(&self, k: Sym) -> f64 { match K_S56_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S56_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S57 {
    /// b m e t k
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S57 { fn ld(r: &mut Rd) -> Self { let _ = &r; S57 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S57: [Sym; 5] = [Sym(100), Sym(111), Sym(103), Sym(118), Sym(109)];
#[inline] fn K_S57_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 111 => Some(1), 103 => Some(2), 118 => Some(3), 109 => Some(4), _ => None } }
impl S57 {
    fn dg(&self, k: Sym) -> f64 { match K_S57_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S57_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S58 {
    /// a m b w k e r
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S58 { fn ld(r: &mut Rd) -> Self { let _ = &r; S58 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S58: [Sym; 7] = [Sym(99), Sym(111), Sym(100), Sym(121), Sym(109), Sym(103), Sym(116)];
#[inline] fn K_S58_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 111 => Some(1), 100 => Some(2), 121 => Some(3), 109 => Some(4), 103 => Some(5), 116 => Some(6), _ => None } }
impl S58 {
    fn dg(&self, k: Sym) -> f64 { match K_S58_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S58_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S59 {
    /// w k d m e
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S59 { fn ld(r: &mut Rd) -> Self { let _ = &r; S59 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S59: [Sym; 5] = [Sym(121), Sym(109), Sym(102), Sym(111), Sym(103)];
#[inline] fn K_S59_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 109 => Some(1), 102 => Some(2), 111 => Some(3), 103 => Some(4), _ => None } }
impl S59 {
    fn dg(&self, k: Sym) -> f64 { match K_S59_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S59_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S60 {
    /// g s k
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S60 { fn ld(r: &mut Rd) -> Self { let _ = &r; S60 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S60: [Sym; 3] = [Sym(105), Sym(117), Sym(109)];
#[inline] fn K_S60_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 117 => Some(1), 109 => Some(2), _ => None } }
impl S60 {
    fn dg(&self, k: Sym) -> f64 { match K_S60_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S60_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S61 {
    /// b d h t k e
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S61 { fn ld(r: &mut Rd) -> Self { let _ = &r; S61 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S61: [Sym; 6] = [Sym(100), Sym(102), Sym(106), Sym(118), Sym(109), Sym(103)];
#[inline] fn K_S61_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 102 => Some(1), 106 => Some(2), 118 => Some(3), 109 => Some(4), 103 => Some(5), _ => None } }
impl S61 {
    fn dg(&self, k: Sym) -> f64 { match K_S61_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S61_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S62 {
    /// b d h k e
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S62 { fn ld(r: &mut Rd) -> Self { let _ = &r; S62 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S62: [Sym; 5] = [Sym(100), Sym(102), Sym(106), Sym(109), Sym(103)];
#[inline] fn K_S62_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 102 => Some(1), 106 => Some(2), 109 => Some(3), 103 => Some(4), _ => None } }
impl S62 {
    fn dg(&self, k: Sym) -> f64 { match K_S62_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S62_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S63 {
}
impl Ld for S63 { fn ld(r: &mut Rd) -> Self { let _ = &r; S63 {  } } }
pub struct S64 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S64 { fn ld(r: &mut Rd) -> Self { let _ = &r; S64 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_LGE_5730: Arr<[f64; 2]>,
    g_LEV_5731: Arr<[f64; 3]>,
    g_WET_5732: R<S51>,
    g_PL_5734: Arr<R<S31>>,
    g_EB_5735: Arr<Sym>,
    g_EH_5736: Arr<Sym>,
    g_EE_5737: Arr<Sym>,
    g_KB_5738: Arr<Sym>,
    g_KH_5739: Arr<Sym>,
    g_KE_5740: Arr<Sym>,
    g_GB_5741: Arr<Sym>,
    g_GH_5742: Arr<Arr<Sym>>,
    g_ZB_5743: Arr<Sym>,
    g_ZN_5744: Arr<Arr<Sym>>,
    g_YB_5745: Arr<Sym>,
    g_YN_5746: Arr<Arr<Sym>>,
    g_LB_5747: Arr<Sym>,
    g_LH_5748: Arr<Arr<Sym>>,
    g_WB_5749: Arr<Sym>,
    g_WH_5750: Arr<Arr<Sym>>,
    g_OB_5751: Arr<Sym>,
    g_OH_5752: Arr<Arr<Sym>>,
    g_CB_5753: Arr<Sym>,
    g_CH__5754: Arr<Sym>,
    g_HB_5755: Arr<Sym>,
    g_HH_5756: Arr<Sym>,
    g_mats_5760: R<S37>,
    g_pal_5761: R<S38>,
    g_aX_5767: Cell<i64>,
    g_aR_5768: Cell<f64>,
    g_aY_5769: Cell<i64>,
    g_aF_5770: Cell<f64>,
    g_aC_5771: Cell<i64>,
    g_TIP_5773: Arr<f64>,
    g_DRAW_5780: R<S45>,
    g_G__5783: R<S34>,
    g_LANE_5785: R<S32>,
    g_SPD_5786: R<S41>,
    g_HALF_5787: R<S43>,
    g_PAT_5788: R<S42>,
    g_ORD_5789: Sym,
    g_JN_5791: Arr<Sym>,
    g_RSP_5792: R<S44>,
    g_LDEF_5797: R<S30>,
    g_FCL_5799: Arr<R<S40>>,
    g_CLD_5802: NMap<Arr<[f64; 6]>>,
    g_CL0_5803: [f64; 6],
    g_CLP_5804: Arr<Ta<f64>>,
    g_CRN_5807: Arr<[f64; 5]>,
    g_EDGE__5816: JC<Arr<[f64; 2]>>,
    g_CAP_5817: JC<Ta<u8>>,
    g_WTR_5818: JC<Ta<u8>>,
    g_GND_5819: JC<Ta<u8>>,
    g_SKYM_5821: JC<Ta<u8>>,
    g_RBC_5822: Arr<[f64; 3]>,
    g_SINT_5823: Ta<f32>,
    g_MW_5824: JC<Ta<f32>>,
    g_SKYMASK_5838: Ta<u8>,
    g_def_6453: R<S19>,
    g_names_6454: Arr<Sym>,
    g_M_6456: R<S28>,
    g_D_6457: Ta<f32>,
    g_DN_6458: Ta<f32>,
    g_LUT_6462: Ta<f32>,
    g_RIM_6463: Ta<f32>,
    g_SNO_6464: Ta<f32>,
    g_EM_6465: Ta<u8>,
    g_NS_6466: Ta<u8>,
    g_NC_6467: Ta<u8>,
    g_GM_6469: Ta<u8>,
    g_gkey_6470: Cell<f64>,
    g_PK9_6471: Ta<f64>,
    g_PQ9_6472: Ta<f64>,
    g_pkS_6473: JC<R<S8>>,
    g_pkH_6474: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "savanna";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_LGE_5730: Ld::ld(r), g_LEV_5731: Ld::ld(r), g_WET_5732: Ld::ld(r), g_PL_5734: Ld::ld(r), g_EB_5735: Ld::ld(r), g_EH_5736: Ld::ld(r), g_EE_5737: Ld::ld(r), g_KB_5738: Ld::ld(r), g_KH_5739: Ld::ld(r), g_KE_5740: Ld::ld(r), g_GB_5741: Ld::ld(r), g_GH_5742: Ld::ld(r), g_ZB_5743: Ld::ld(r), g_ZN_5744: Ld::ld(r), g_YB_5745: Ld::ld(r), g_YN_5746: Ld::ld(r), g_LB_5747: Ld::ld(r), g_LH_5748: Ld::ld(r), g_WB_5749: Ld::ld(r), g_WH_5750: Ld::ld(r), g_OB_5751: Ld::ld(r), g_OH_5752: Ld::ld(r), g_CB_5753: Ld::ld(r), g_CH__5754: Ld::ld(r), g_HB_5755: Ld::ld(r), g_HH_5756: Ld::ld(r), g_mats_5760: Ld::ld(r), g_pal_5761: Ld::ld(r), g_aX_5767: Ld::ld(r), g_aR_5768: Ld::ld(r), g_aY_5769: Ld::ld(r), g_aF_5770: Ld::ld(r), g_aC_5771: Ld::ld(r), g_TIP_5773: Ld::ld(r), g_DRAW_5780: Ld::ld(r), g_G__5783: Ld::ld(r), g_LANE_5785: Ld::ld(r), g_SPD_5786: Ld::ld(r), g_HALF_5787: Ld::ld(r), g_PAT_5788: Ld::ld(r), g_ORD_5789: Ld::ld(r), g_JN_5791: Ld::ld(r), g_RSP_5792: Ld::ld(r), g_LDEF_5797: Ld::ld(r), g_FCL_5799: Ld::ld(r), g_CLD_5802: Ld::ld(r), g_CL0_5803: Ld::ld(r), g_CLP_5804: Ld::ld(r), g_CRN_5807: Ld::ld(r), g_EDGE__5816: Ld::ld(r), g_CAP_5817: Ld::ld(r), g_WTR_5818: Ld::ld(r), g_GND_5819: Ld::ld(r), g_SKYM_5821: Ld::ld(r), g_RBC_5822: Ld::ld(r), g_SINT_5823: Ld::ld(r), g_MW_5824: Ld::ld(r), g_SKYMASK_5838: Ld::ld(r), g_def_6453: Ld::ld(r), g_names_6454: Ld::ld(r), g_M_6456: Ld::ld(r), g_D_6457: Ld::ld(r), g_DN_6458: Ld::ld(r), g_LUT_6462: Ld::ld(r), g_RIM_6463: Ld::ld(r), g_SNO_6464: Ld::ld(r), g_EM_6465: Ld::ld(r), g_NS_6466: Ld::ld(r), g_NC_6467: Ld::ld(r), g_GM_6469: Ld::ld(r), g_gkey_6470: Ld::ld(r), g_PK9_6471: Ld::ld(r), g_PQ9_6472: Ld::ld(r), g_pkS_6473: Ld::ld(r), g_pkH_6474: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1127(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7761: i64 = 0;
        let mut k_3_7762: i64 = 0;
        let mut k_4_7763: i64 = 0;
        let mut i_2_7764: i64 = 0;
        let mut i_3_7765: i64 = 0;
        let mut i_4_7766: i64 = 0;
        let mut p_2_7771: i64 = 0;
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
        i_2_7764 = 0;;
        'l2: while (i_2_7764 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7764 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7764 = i_2_7764 + 1;
        }
        i_3_7765 = 0;;
        'l3: while (i_3_7765 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7765 = i_3_7765 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7766 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7766 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7766 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7766; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7766, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7766, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7761 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7766; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7761) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7762 = (H_3761.geti(i_4_7766) - p_3765);;
                    k_4_7763 = (if (k_3_7762 < (-1)) { 0 } else { (if (k_3_7762 < 0) { 1 } else { (if (k_3_7762 == 0) { 2 } else { (if (k_3_7762 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7771 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7766; let t6 = self.f_sym_594((4096 + (((p_2_7771 * 5) + k_4_7763) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6615: Arr<f64> = <Arr<f64>>::u();
        c_2_6615 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6615.get(0));
        g_341 = self.f_lin_9(c_2_6615.get(1));
        b_342 = self.f_lin_9(c_2_6615.get(2));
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
        let mut l_2_6616: f64 = f64::NAN;
        let mut m_2_6617: f64 = f64::NAN;
        let mut s_2_6618: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6616 = ((l_347 * l_347) * l_347);;
        m_2_6617 = ((m_348 * m_348) * m_348);;
        s_2_6618 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6616) - (3.3077115913 * m_2_6617)) + (0.2309699292 * s_2_6618))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6616) + (2.6097574011 * m_2_6617)) - (0.3413193965 * s_2_6618))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6616) - (0.7034186147 * m_2_6617)) + (1.707614701 * s_2_6618))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { w3_: Cell::new(<[f64; 3]>::u()), dt_: Cell::new(t18), el_: Cell::new(t20), wf_: Cell::new(t29), sa_: Cell::new(t41), t_: Cell::new(t17), s_: JC::new(t19), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), la_: Cell::new(f64::NAN) }) };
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
        let mut x_2_7945: i64 = 0;
        let mut y_2_7946: i64 = 0;
        x_2_7945 = x_4141;;
        y_2_7946 = y_4142;;
        if ((((x_2_7945 < 0) || (y_2_7946 < 0)) || (x_2_7945 >= 128)) || (y_2_7946 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7946 * 136) + x_2_7945) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = x_4145;;
        y_2_7948 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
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
        let mut i_2_7953: i64 = 0;
        let mut i_3_7954: i64 = 0;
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
            i_2_7953 = 0;;
            'l3: while (i_2_7953 < n_4166) {
                a_4169 = p_4161.get(i_2_7953);;
                b_4170 = p_4161.getf((((i_2_7953 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_7953 = i_2_7953 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_7954 = 0;;
            'l4: while ((i_3_7954 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_7954) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_7954 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_7954 = (i_3_7954 + 2);;
            }
            y_4167 = y_4167 + 1;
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

    fn f_zr_617_1(&self, x_4145: f64, y_4146: i64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = i64f(m::round(x_4145));;
        y_2_7948 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = i64f(m::round(x_4145));;
        y_2_7948 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = x_4145;;
        y_2_7948 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_7959: f64 = f64::NAN;
        th_2_7959 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = ((th_2_7959 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_7959 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_3(x_4183, y_4184, th_2_7959, th_2_7959, m_4178);
            }
            i_4182 = i_4182 + 1;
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

    fn f_zr_617_4(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = x_4145;;
        y_2_7948 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_crown_1051_0(&self, x0_6184: f64, hw_6185: i64, y_6186: f64, h_6187: f64, sd_6188: i64, sw_6189: i64, m_6190: f64, m2_6191: f64) {
        let mut i_6192: i64 = 0;
        let mut u_6193: f64 = f64::NAN;
        let mut t_6194: f64 = f64::NAN;
        let mut b_6195: f64 = f64::NAN;
        let mut X_6196: i64 = 0;
        i_6192 = (-hw_6185);;
        'l1: while (i_6192 <= hw_6185) {
            u_6193 = ((i_6192.abs() as f64) / (hw_6185 as f64));;
            t_6194 = (((h_6187 * 1.35) * (1.0 - m::pow(u_6193, 3.2))) + (0.9 * self.f_torn_737((((i_6192 as f64) * 0.55) + (sd_6188 as f64)))));;
            b_6195 = ((0.7 * self.f_torn_737((((i_6192 as f64) * 0.8) + ((sd_6188 * 3) as f64)))) + ((if (u_6193 > 0.8) { (-1) } else { 0 }) as f64));;
            X_6196 = i64f(m::round(((x0_6184 + (i_6192 as f64)) + (sw_6189 as f64))));;
            if (t_6194 < 0.6) {
                t_6194 = 0.6;;
            }
            self.f_zr_617_4(X_6196, i64f(m::round((y_6186 - t_6194))), 1, 1.max((i64f(m::round((y_6186 + b_6195))) - i64f(m::round((y_6186 - t_6194))))), m_6190);
            self.f_zr_617_4(X_6196, (i64f(m::round((y_6186 + b_6195))) - 1), 1, 1, m2_6191);
            i_6192 = i_6192 + 1;
        }
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = i64f(m::round(x_4145));;
        y_2_7948 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_LAND_1053(&self, M_6203: &R<S28>) {
        let mut i_6204: i64 = 0;
        let mut x_6205: i64 = 0;
        let mut i_2_8839: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64.0, M_6203.d[65].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[-8.0, 42.0], [10.0, 38.6], [20.0, 34.0], [28.0, 27.6], [34.0, 21.4], [38.0, 17.6], [40.5, 16.4], [43.0, 18.4], [48.0, 19.0], [52.0, 17.0], [55.0, 13.6], [57.5, 15.0], [60.0, 19.0], [65.0, 25.0], [72.0, 31.0], [82.0, 36.0], [94.0, 39.4], [108.0, 42.0]]), M_6203.d[93].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[55.0, 13.6], [57.5, 15.0], [60.0, 19.0], [65.0, 25.0], [72.0, 31.0], [82.0, 36.0], [94.0, 39.4], [108.0, 42.0], [52.0, 42.0], [57.0, 34.0], [50.0, 28.0], [54.0, 21.0]]), M_6203.d[94].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[40.5, 16.4], [43.0, 18.4], [46.0, 19.0], [45.0, 25.0], [47.0, 32.0], [42.0, 27.0], [40.0, 21.0]]), M_6203.d[94].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[29.0, 26.6], [34.0, 21.4], [38.0, 17.6], [40.5, 16.4], [43.0, 18.4], [48.0, 19.0], [52.0, 17.0], [55.0, 13.6], [54.0, 21.0], [51.0, 26.0], [48.0, 23.5], [44.0, 29.5], [41.0, 24.0], [37.0, 28.0], [34.0, 24.6], [30.0, 28.0]]), M_6203.d[95].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[55.0, 13.6], [57.5, 15.0], [60.0, 19.0], [64.0, 24.0], [61.5, 24.0], [60.5, 28.5], [58.0, 24.5], [55.5, 31.0], [53.0, 25.5], [52.0, 24.0], [54.0, 20.0]]), M_6203.d[96].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[40.5, 16.4], [43.0, 18.4], [47.0, 19.0], [46.0, 23.0], [43.6, 25.4], [41.6, 21.0]]), M_6203.d[96].get());
        self.f_zh_622(1054, M_6203.d[58].get(), f64::NAN);
        i_6204 = 0;;
        'l1: while (i_6204 < 9) {
            self.f_zr_617_1((Arr::<f64>::of(vec![4.0, 33.0, 58.0, 74.0, 95.0, 18.0, 47.0, 88.0, 112.0])).get(i_6204), (41 + (i_6204 % 3)), (Arr::<f64>::of(vec![16.0, 11.0, 9.0, 14.0, 12.0, 9.0, 13.0, 8.0, 12.0])).get(i_6204), 1, M_6203.d[59].get());
            i_6204 = i_6204 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[29.0, 8.0, 11.0], [101.0, 7.0, 9.0], [75.0, 4.0, 5.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut a_6207: [f64; 3] = b0_; let mut i_6208: i64 = b1_;         self.f_zr_617_2(a_6207[0], (42.0 - a_6207[1]), 1, a_6207[1], M_6203.d[97].get());
        if (i_6208 < 2) {
            self.f_zl_621(a_6207[0], (42.0 - (a_6207[1] * 0.4)), (a_6207[0] - (a_6207[2] * 0.3)), ((42.0 - a_6207[1]) + 1.0), M_6203.d[97].get(), f64::NAN);
            self.f_zl_621(a_6207[0], (42.0 - (a_6207[1] * 0.4)), (a_6207[0] + (a_6207[2] * 0.3)), ((42.0 - a_6207[1]) + 1.0), M_6203.d[97].get(), f64::NAN);
        }
        self.f_crown_1051_0(a_6207[0], (i32f(a_6207[2]) >> (1 & 31)), (43.0 - a_6207[1]), 1.6, ((i_6208 * 40) + 9), 0, M_6203.d[98].get(), M_6203.d[98].get());
 });
        self.f_zh_622(1056, M_6203.d[56].get(), f64::NAN);
        i_2_8839 = 0;;
        'l2: while (i_2_8839 < 12) {
            self.f_zr_617_1((Arr::<f64>::of(vec![26.0, 44.0, 61.0, 80.0, 93.0, 109.0, 35.0, 54.0, 72.0, 87.0, 102.0, 119.0])).get(i_2_8839), (45 + (i_2_8839 % 4)), (Arr::<f64>::of(vec![7.0, 10.0, 6.0, 9.0, 8.0, 7.0, 11.0, 7.0, 9.0, 6.0, 10.0, 8.0])).get(i_2_8839), 1, M_6203.d[57].get());
            i_2_8839 = i_2_8839 + 1;
        }
        self.f_zh_622(1057, M_6203.d[52].get(), f64::NAN);
        x_6205 = 0;;
        'l3: while (x_6205 < 128) {
            self.f_zs_616_0(x_6205, i64f(m::round((49.6 + (0.6 * m::sin(((x_6205 as f64) * 0.11)))))), M_6203.d[53].get());
            x_6205 = x_6205 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[6.0, 60.0, 9.0], [98.0, 57.0, 7.0], [112.0, 59.0, 9.0], [18.0, 54.0, 6.0], [103.0, 62.0, 12.0], [100.0, 53.0, 6.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut d_6211: [f64; 3] = b0_;         self.f_zr_617_5((d_6211[0] - d_6211[2]), d_6211[1], (d_6211[2] * 2.0), 1, M_6203.d[54].get());
 });
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[-2.0, 38.0], [20.0, 38.0], [21.0, 42.0], [26.0, 42.0], [29.0, 46.0], [30.0, 51.0], [-2.0, 51.0]]), M_6203.d[99].get());
        self.f_zr_617_4(1, 41, 18, 9, M_6203.d[100].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[19.0, 41.0], [22.0, 42.0], [21.0, 51.0], [17.0, 51.0]]), M_6203.d[101].get());
        self.f_zr_617_4(22, 42, 5, 1, M_6203.d[102].get());
        self.f_zl_621(25.0, 46.0, 28.0, 50.0, M_6203.d[101].get(), f64::NAN);
        self.f_zr_617_4(1, 49, 17, 1, M_6203.d[54].get());
    }

    fn f_anon_1107(&self, M_6544: &R<S28>) {
        self.f_LAND_1053(&M_6544);
    }

    fn f_anon_1109(&self, S_6545: &R<S8>) {
        S_6545.rn_.set(Arr::<R<S25>>::of(vec![]));;
    }

    fn f_anon_1110(&self, S_6545: &R<S8>) {
        S_6545.hs_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_anon_1111(&self, S_6545: &R<S8>) {
        S_6545.fk2_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_1112(&self, S_6545: &R<S8>) {
        S_6545.sp2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_1113(&self, S_6545: &R<S8>) {
        S_6545.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_1114(&self, S_6545: &R<S8>) {
        S_6545.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1115(&self, S_6545: &R<S8>) {
        S_6545.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1116(&self, S_6545: &R<S8>) {
        S_6545.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1117(&self, S_6545: &R<S8>) {
        S_6545.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1118(&self, S_6545: &R<S8>) {
        S_6545.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_POSE_1039(&self, n_6100: Sym, ps_6101: Sym, a_6102: &R<S29>, T_6103: f64, S_6104: &R<S8>) {
        let mut g_6105: R<S34> = <R<S34>>::u();
        let mut u_6106: f64 = f64::NAN;
        let mut c_6107: f64 = f64::NAN;
        let mut u_3_8779: f64 = f64::NAN;
        let mut u_4_8780: f64 = f64::NAN;
        let mut u_5_8781: f64 = f64::NAN;
        let mut u_6_8782: f64 = f64::NAN;
        let mut u_7_8783: f64 = f64::NAN;
        let mut u_8_8784: f64 = f64::NAN;
        let mut u_9_8785: f64 = f64::NAN;
        let mut u_10_8786: f64 = f64::NAN;
        let mut u_11_8787: f64 = f64::NAN;
        let mut u_12_8788: f64 = f64::NAN;
        let mut u_13_8789: f64 = f64::NAN;
        let mut u_14_8790: f64 = f64::NAN;
        let mut u_15_8791: f64 = f64::NAN;
        let mut u_16_8792: f64 = f64::NAN;
        let mut u_17_8793: f64 = f64::NAN;
        g_6105 = self.g_G__5783.clone();
        c_6107 = (T_6103 + a_6102.ph_.get());
        {  let t0 = {  let t1 = {  let t2 = {  let t3 = {  let t4 = {  let t5 = {  let t6 = {  let t7 = 0.0; g_6105.d[7].set(t7); t7 }; g_6105.d[6].set(t6); t6 }; g_6105.d[5].set(t5); t5 }; g_6105.d[4].set(t4); t4 }; g_6105.d[3].set(t3); t3 }; g_6105.d[2].set(t2); t2 }; g_6105.d[1].set(t1); t1 }; g_6105.d[0].set(t0); };
        g_6105.d[8].set(0.8);;
        g_6105.d[9].set(0.0);;
        g_6105.d[10].set(0.0);;
        a_6102.act_.set(Sym(1));;
        if ((n_6100 == Sym(71)) || (n_6100 == Sym(77))) {
            g_6105.d[10].set((84.0 + (6.0 * m::sin((c_6107 * 0.8)))));;
            g_6105.d[9].set((3.0 + (3.0 * m::sin((c_6107 * 0.55)))));;
            g_6105.d[8].set((0.86 + (0.14 * m::sin((c_6107 * 1.5)))));;
        } else {
            if (n_6100 == Sym(73)) {
                g_6105.d[10].set(-66.0);;
                g_6105.d[9].set(1.0);;
            } else {
                if (n_6100 == Sym(81)) {
                    g_6105.d[10].set(-78.0);;
                    g_6105.d[9].set(-1.0);;
                } else {
                    if (n_6100 == Sym(69)) {
                        g_6105.d[10].set(-70.0);;
                    }
                }
            }
        }
        if (((((ps_6101 == Sym(141)) || (ps_6101 == Sym(142))) || (ps_6101 == Sym(143))) || (ps_6101 == Sym(144))) || (ps_6101 == Sym(145))) {
            if ((n_6100 == Sym(71)) || (n_6100 == Sym(77))) {
                g_6105.d[10].set((78.0 + (8.0 * m::sin((a_6102.ds_.get() * 0.35)))));;
            }
            if ((n_6100 == Sym(92)) || (n_6100 == Sym(91))) {
                g_6105.d[0].set(0.3);;
            }
            if (n_6100 == Sym(73)) {
                g_6105.d[10].set((-56.0 + (3.0 * m::sin((a_6102.ds_.get() * 0.3)))));;
            }
            if (n_6100 == Sym(81)) {
                g_6105.d[10].set(-66.0);;
            }
            if (n_6100 == Sym(74)) {
                g_6105.d[0].set(0.3);;
            }
            if (n_6100 == Sym(78)) {
                g_6105.d[0].set(0.4);;
                if ((a_6102.lev_.get() < 0.5) && (a_6102.x_.get() < 21.0)) {
                    g_6105.d[1].set(0.75);;
                }
            }
            if (ps_6101 == Sym(144)) {
                g_6105.d[10].set(20.0);;
                g_6105.d[9].set(-6.0);;
            }
            return;
        }
        'l1: {
            let t8 = ps_6101;
            let t9 = if t8 == Sym(146) { 0 } else if t8 == Sym(147) { 1 } else if t8 == Sym(148) { 2 } else if t8 == Sym(149) { 3 } else if t8 == Sym(150) { 4 } else if t8 == Sym(151) { 5 } else if t8 == Sym(152) { 6 } else if t8 == Sym(153) { 7 } else if t8 == Sym(154) { 8 } else if t8 == Sym(155) { 9 } else if t8 == Sym(156) { 10 } else if t8 == Sym(157) { 11 } else if t8 == Sym(158) { 12 } else if t8 == Sym(159) { 13 } else if t8 == Sym(160) { 14 } else if t8 == Sym(161) { 15 } else if t8 == Sym(162) { 16 } else if t8 == Sym(163) { 17 } else if t8 == Sym(164) { 18 } else if t8 == Sym(165) { 19 } else if t8 == Sym(166) { 20 } else if t8 == Sym(167) { 21 } else if t8 == Sym(168) { 22 } else if t8 == Sym(169) { 23 } else if t8 == Sym(170) { 24 } else if t8 == Sym(171) { 25 } else if t8 == Sym(172) { 26 } else if t8 == Sym(173) { 27 } else if t8 == Sym(174) { 28 } else if t8 == Sym(175) { 29 } else if t8 == Sym(176) { 30 } else if t8 == Sym(177) { 31 } else if t8 == Sym(178) { 32 } else if t8 == Sym(179) { 33 } else if t8 == Sym(180) { 34 } else if t8 == Sym(181) { 35 } else if t8 == Sym(182) { 36 } else if t8 == Sym(183) { 37 } else if t8 == Sym(184) { 38 } else if t8 == Sym(185) { 39 } else if t8 == Sym(186) { 40 } else { 41 };
            if t9 <= 0 {
                u_6106 = (c_6107 % 6.0);;
                if (u_6106 < 1.7) {
                    g_6105.d[10].set(62.0);;
                    g_6105.d[9].set(5.0);;
                    g_6105.d[0].set(0.6);;
                } else {
                    if (u_6106 < 5.0) {
                        g_6105.d[10].set(8.0);;
                        g_6105.d[9].set(-13.0);;
                        g_6105.d[0].set((-0.3));;
                        g_6105.d[8].set(1.05);;
                        if ((u_6106 > 2.3) && (u_6106 < 4.8)) {
                            a_6102.act_.set(Sym(146));;
                        }
                    }
                }
                break 'l1;
            }
            if t9 <= 1 {
                g_6105.d[8].set((0.8 + (0.28 * m::sin((c_6107 * 5.0)))));;
                g_6105.d[10].set((10.0 + (20.0 * m::sin((c_6107 * 1.3)))));;
                g_6105.d[9].set(-16.0);;
                g_6105.d[7].set((m::max(0.0, m::sin((c_6107 * 3.2))) * 1.6));;
                if (m::sin((c_6107 * 3.2)) > 0.9) {
                    a_6102.act_.set(Sym(187));;
                }
                break 'l1;
            }
            if t9 <= 2 {
                g_6105.d[10].set(-60.0);;
                g_6105.d[9].set(0.0);;
                g_6105.d[3].set(1.0);;
                u_3_8779 = m::sin((c_6107 * 0.8));;
                if (u_3_8779 > 0.6) {
                    g_6105.d[10].set(-54.0);;
                }
                break 'l1;
            }
            if t9 <= 3 {
                if (n_6100 == Sym(73)) {
                    u_4_8780 = (c_6107 % 14.0);;
                    if (u_4_8780 < 11.5) {
                        g_6105.d[2].set(1.0);;
                        g_6105.d[10].set(58.0);;
                        g_6105.d[9].set(1.0);;
                        if (u_4_8780 > 1.5) {
                            a_6102.act_.set(Sym(188));;
                        }
                    }
                } else {
                    g_6105.d[0].set(1.0);;
                    g_6105.d[1].set(0.35);;
                    g_6105.d[3].set(((if (m::sin((c_6107 * 5.0)) > 0.4) { 1 } else { 0 }) as f64));;
                    a_6102.act_.set(Sym(188));;
                }
                break 'l1;
            }
            if t9 <= 4 {
                g_6105.d[2].set(1.0);;
                g_6105.d[0].set(1.0);;
                if (m::sin((c_6107 * 0.7)) > 0.86) {
                    g_6105.d[0].set(0.0);;
                }
                break 'l1;
            }
            if t9 <= 5 {
                g_6105.d[0].set(2.0);;
                if (m::sin((c_6107 * 0.5)) > 0.8) {
                    g_6105.d[0].set(0.8);;
                }
                break 'l1;
            }
            if t9 <= 6 {
                g_6105.d[0].set((0.72 + (0.12 * m::sin((c_6107 * 2.0)))));;
                break 'l1;
            }
            if t9 <= 7 {
                u_5_8781 = (c_6107 % 9.0);;
                g_6105.d[0].set(0.0);;
                if (u_5_8781 > 7.6) {
                    a_6102.act_.set(Sym(189));;
                }
                break 'l1;
            }
            if t9 <= 8 {
                u_6_8782 = (c_6107 % 6.5);;
                {  let t10 = (self.f_smooth01_150(u_6_8782, 0.4, 1.6) * (1.0 - self.f_smooth01_150(u_6_8782, 4.4, 5.4))); g_6105.d[3].set(t10); };
                break 'l1;
            }
            if t9 <= 9 {
                g_6105.d[10].set((34.0 + (4.0 * m::sin((c_6107 * 0.7)))));;
                g_6105.d[9].set(9.0);;
                g_6105.d[8].set((1.05 + (0.04 * m::sin(c_6107))));;
                break 'l1;
            }
            if t9 <= 10 {
                g_6105.d[0].set(0.8);;
                g_6105.d[10].set(88.0);;
                g_6105.d[9].set(8.0);;
                g_6105.d[8].set(0.7);;
                break 'l1;
            }
            if t9 <= 11 {
                g_6105.d[0].set((0.9 + (0.2 * m::sin((c_6107 * 0.4)))));;
                break 'l1;
            }
            if t9 <= 12 {
                u_7_8783 = (c_6107 % 3.4);;
                if (u_7_8783 < 1.2) {
                    g_6105.d[10].set(82.0);;
                    g_6105.d[9].set(4.0);;
                    g_6105.d[0].set(0.9);;
                } else {
                    if (u_7_8783 < 2.5) {
                        g_6105.d[10].set(-50.0);;
                        g_6105.d[9].set(-26.0);;
                        g_6105.d[8].set(1.1);;
                        if ((u_7_8783 > 1.45) && (u_7_8783 < 1.9)) {
                            a_6102.act_.set(Sym(158));;
                        }
                    }
                }
                break 'l1;
            }
            if t9 <= 13 {
                g_6105.d[10].set((74.0 + (24.0 * m::sin((c_6107 * 2.4)))));;
                g_6105.d[9].set(4.0);;
                g_6105.d[0].set(0.8);;
                if (m::cos((c_6107 * 2.4)) < (-0.8)) {
                    a_6102.act_.set(Sym(190));;
                }
                break 'l1;
            }
            if t9 <= 14 {
                g_6105.d[10].set((-30.0 + (24.0 * m::sin((c_6107 * 1.6)))));;
                g_6105.d[9].set(-6.0);;
                g_6105.d[8].set(1.05);;
                g_6105.d[7].set((m::max(0.0, (m::sin((c_6107 * 2.4)) - 0.6)) * 3.0));;
                break 'l1;
            }
            if t9 <= 15 {
                g_6105.d[10].set((if (n_6100 == Sym(71)) { 74.0 } else { (40.0 + (14.0 * m::sin((c_6107 * 0.8)))) }));;
                g_6105.d[9].set(((if (n_6100 == Sym(71)) { 5 } else { (-10) }) as f64));;
                g_6105.d[8].set(1.06);;
                break 'l1;
            }
            if t9 <= 16 {
                u_8_8784 = m::sin((c_6107 * 0.9));;
                g_6105.d[10].set(56.0);;
                g_6105.d[9].set(((if (u_8_8784 > 0.3) { 2 } else { 6 }) as f64));;
                g_6105.d[0].set(0.5);;
                break 'l1;
            }
            if t9 <= 17 {
                g_6105.d[10].set((-24.0 + (8.0 * m::sin((c_6107 * 1.1)))));;
                g_6105.d[9].set(-9.0);;
                g_6105.d[8].set((0.95 + (0.16 * m::sin((c_6107 * 2.0)))));;
                if (m::sin((c_6107 * 0.9)) > (-0.2)) {
                    a_6102.act_.set(Sym(191));;
                }
                break 'l1;
            }
            if t9 <= 18 {
                g_6105.d[8].set((0.92 + (0.26 * m::sin((c_6107 * 3.0)))));;
                g_6105.d[10].set((60.0 + (18.0 * m::sin((c_6107 * 1.4)))));;
                g_6105.d[9].set(4.0);;
                break 'l1;
            }
            if t9 <= 19 {
                g_6105.d[10].set((66.0 + (14.0 * m::sin((c_6107 * 0.6)))));;
                g_6105.d[9].set(-4.0);;
                g_6105.d[8].set((1.0 + (0.12 * m::sin((c_6107 * 1.2)))));;
                break 'l1;
            }
            if t9 <= 20 {
                g_6105.d[0].set((if (n_6100 == Sym(71)) { 0.7 } else { 1.0 }));;
                g_6105.d[8].set((0.7 + (0.05 * m::sin((c_6107 * 4.0)))));;
                g_6105.d[10].set(96.0);;
                g_6105.d[9].set(6.0);;
                g_6105.d[2].set((if (n_6100 == Sym(71)) { 0.0 } else { 0.28 }));;
                break 'l1;
            }
            if t9 <= 21 {
                g_6105.d[5].set(1.0);;
                g_6105.d[10].set((88.0 + (2.0 * m::sin((c_6107 * 0.7)))));;
                g_6105.d[9].set(2.0);;
                g_6105.d[8].set(0.76);;
                g_6105.d[0].set(0.5);;
                if ((n_6100 == Sym(77)) || (n_6100 == Sym(78))) {
                    g_6105.d[1].set(1.0);;
                    g_6105.d[0].set((if (n_6100 == Sym(77)) { 0.6 } else { 1.0 }));;
                    g_6105.d[10].set(60.0);;
                    g_6105.d[9].set(22.0);;
                }
                break 'l1;
            }
            if t9 <= 22 {
                g_6105.d[1].set(1.0);;
                if (m::sin((c_6107 * 0.6)) > 0.94) {
                    g_6105.d[3].set(((if (n_6100 == Sym(78)) { 1 } else { 0 }) as f64));;
                }
                break 'l1;
            }
            if t9 <= 23 {
                if (n_6100 == Sym(73)) {
                    g_6105.d[1].set(1.0);;
                    g_6105.d[10].set((-72.0 + (4.0 * m::sin((c_6107 * 0.5)))));;
                } else {
                    g_6105.d[2].set(1.0);;
                }
                break 'l1;
            }
            if t9 <= 24 {
                g_6105.d[1].set(1.0);;
                g_6105.d[10].set((-78.0 + (2.0 * m::sin((c_6107 * 0.6)))));;
                g_6105.d[9].set(2.0);;
                g_6105.d[5].set(1.0);;
                break 'l1;
            }
            if t9 <= 25 {
                u_9_8785 = (c_6107 % 7.0);;
                g_6105.d[0].set((-0.3));;
                g_6105.d[3].set(((if ((u_9_8785 > 1.0) && (u_9_8785 < 3.6)) { 1 } else { 0 }) as f64));;
                break 'l1;
            }
            if t9 <= 26 {
                g_6105.d[0].set(0.7);;
                break 'l1;
            }
            if t9 <= 27 {
                u_10_8786 = (c_6107 % 4.2);;
                if (n_6100 == Sym(73)) {
                    g_6105.d[10].set((-50.0 + (if (u_10_8786 < 1.8) { (22.0 * m::sin((c_6107 * 9.0))) } else { 0.0 })));;
                    g_6105.d[9].set((if (u_10_8786 < 1.8) { (2.0 * m::sin(((c_6107 * 9.0) + 1.0))) } else { 0.0 }));;
                } else {
                    g_6105.d[0].set((0.8 + (if (u_10_8786 < 1.8) { (0.7 * m::sin((c_6107 * 8.0))) } else { 0.0 })));;
                }
                if (u_10_8786 < 1.8) {
                    a_6102.act_.set(Sym(173));;
                }
                break 'l1;
            }
            if t9 <= 28 {
                u_11_8787 = ((c_6107 * 0.9) % 1.0);;
                g_6105.d[7].set((5.0 * m::sin((u_11_8787 * 3.141592653589793))));;
                g_6105.d[10].set(-10.0);;
                g_6105.d[9].set(-14.0);;
                g_6105.d[8].set((0.8 + (0.3 * m::sin((u_11_8787 * 6.283185307179586)))));;
                if (u_11_8787 < 0.12) {
                    a_6102.act_.set(Sym(187));;
                }
                break 'l1;
            }
            if t9 <= 29 {
                g_6105.d[1].set(1.0);;
                g_6105.d[0].set((0.5 + (0.7 * m::sin((c_6107 * 1.7)))));;
                if (m::sin((c_6107 * 2.3)) > 0.8) {
                    a_6102.act_.set(Sym(192));;
                }
                break 'l1;
            }
            if t9 <= 30 {
                u_12_8788 = ((c_6107 * 1.1) % 1.0);;
                g_6105.d[7].set((3.4 * m::sin((u_12_8788 * 3.141592653589793))));;
                g_6105.d[4].set(0.9);;
                g_6105.d[10].set((-60.0 + (24.0 * m::sin((c_6107 * 3.0)))));;
                break 'l1;
            }
            if t9 <= 31 {
                g_6105.d[1].set(1.0);;
                g_6105.d[10].set((9.0 + (3.0 * m::sin((c_6107 * 0.8)))));;
                g_6105.d[9].set(1.0);;
                break 'l1;
            }
            if t9 <= 32 {
                g_6105.d[4].set(1.0);;
                if (n_6100 == Sym(81)) {
                    g_6105.d[1].set((0.3 + (0.2 * m::sin((c_6107 * 1.6)))));;
                    g_6105.d[10].set((-78.0 + (26.0 * m::sin((c_6107 * 1.6)))));;
                    g_6105.d[9].set((8.0 * m::cos((c_6107 * 1.6))));;
                } else {
                    u_13_8789 = ((c_6107 * 0.6) % 1.0);;
                    g_6105.d[7].set((if (u_13_8789 < 0.5) { (8.0 * m::sin((u_13_8789 * 6.283185307179586))) } else { 0.0 }));;
                    g_6105.d[4].set((if (u_13_8789 < 0.5) { 1.1 } else { 0.7 }));;
                    g_6105.d[10].set(((if (u_13_8789 < 0.5) { (-80) } else { (-30) }) as f64));;
                }
                break 'l1;
            }
            if t9 <= 33 {
                u_14_8790 = m::sin((c_6107 * 0.9));;
                if (u_14_8790 > (-0.3)) {
                    g_6105.d[10].set(52.0);;
                    g_6105.d[9].set(5.0);;
                    g_6105.d[1].set(0.15);;
                }
                break 'l1;
            }
            if t9 <= 34 {
                g_6105.d[4].set(0.2);;
                g_6105.d[10].set(-58.0);;
                break 'l1;
            }
            if t9 <= 35 {
                u_15_8791 = (c_6107 % 11.0);;
                g_6105.d[1].set(((if (u_15_8791 < 9.0) { 1 } else { 0 }) as f64));;
                g_6105.d[6].set(((if ((u_15_8791 > 0.9) && (u_15_8791 < 8.2)) { 1 } else { 0 }) as f64));;
                if (tr(g_6105.d[6].get()) && (m::sin((c_6107 * 6.0)) > 0.2)) {
                    a_6102.act_.set(Sym(193));;
                }
                break 'l1;
            }
            if t9 <= 36 {
                u_16_8792 = (c_6107 % 4.6);;
                if (u_16_8792 < 1.9) {
                    g_6105.d[2].set(1.0);;
                    g_6105.d[1].set(0.6);;
                    g_6105.d[0].set(0.2);;
                    if (u_16_8792 < 0.35) {
                        a_6102.act_.set(Sym(187));;
                    }
                } else {
                    g_6105.d[0].set((if (u_16_8792 < 3.4) { 1.2 } else { 0.0 }));;
                }
                break 'l1;
            }
            if t9 <= 37 {
                u_17_8793 = m::sin((c_6107 * 0.7));;
                if (u_17_8793 > 0.5) {
                    g_6105.d[10].set(30.0);;
                }
                break 'l1;
            }
            if t9 <= 38 {
                g_6105.d[2].set(1.0);;
                g_6105.d[5].set(1.0);;
                g_6105.d[10].set(-84.0);;
                break 'l1;
            }
            if t9 <= 39 {
                g_6105.d[0].set(0.0);;
                if (n_6100 == Sym(73)) {
                    g_6105.d[10].set((-70.0 + (4.0 * m::sin((c_6107 * 0.5)))));;
                }
                break 'l1;
            }
            if t9 <= 40 {
                g_6105.d[10].set((0.0 + (22.0 * m::sin((c_6107 * 2.2)))));;
                g_6105.d[9].set(-8.0);;
                g_6105.d[8].set(1.05);;
                break 'l1;
            }
        }
    }

    fn f_LY_1040(&self, x_6108: f64, lev_6109: f64) -> f64 {
        if (lev_6109 > 0.5) {
            return (if (x_6108 < 18.0) { 37.0 } else { (if (x_6108 < 22.0) { (37.0 + ((x_6108 - 18.0) * 1.25)) } else { (if (x_6108 < 26.0) { 42.0 } else { (if (x_6108 < 31.0) { (42.0 + ((x_6108 - 26.0) * 1.8)) } else { 51.0 }) }) }) });
        }
        return (if (x_6108 < 20.0) { 49.0 } else { (49.0 + (self.f_clamp_2_0(((x_6108 - 20.0) / 11.0), 0, 1) * 2.0)) });
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_1108(&self, S_6545: &R<S8>) {
        let mut k_6546: R<S12> = <R<S12>>::u();
        let mut h_6547: i64 = 0;
        let mut w_6548: f64 = f64::NAN;
        let mut i_6549: i64 = 0;
        let mut n_6550: Sym = Sym(0);
        let mut a_6551: R<S29> = <R<S29>>::u();
        let mut pl_6552: R<S30> = <R<S30>>::u();
        let mut r_6553: i64 = 0;
        let mut x_6554: f64 = f64::NAN;
        let mut ps_6555: Sym = Sym(0);
        let mut i_2_9047: i64 = 0;
        let mut i_3_9048: i64 = 0;
        let mut i_4_9049: i64 = 0;
        let mut i_5_9050: i64 = 0;
        let mut i_6_9051: i64 = 0;
        let mut r_3_9053: RngF = <RngF>::u();
        k_6546 = S_6545.k0_.get();
        h_6547 = (if (k_6546.el_.get() < (-0.08)) { 2 } else { (if (k_6546.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6548 = S_6545.wi_.get();
        S_6545.H_.set((h_6547 as f64));;
        S_6545.sh_.set((w_6548 + ((12 * h_6547) as f64)));;
        self.f_anon_1109(&S_6545); self.f_anon_1110(&S_6545); self.f_anon_1111(&S_6545); self.f_anon_1112(&S_6545); self.f_anon_1113(&S_6545); self.f_anon_1114(&S_6545); self.f_anon_1115(&S_6545); self.f_anon_1116(&S_6545); self.f_anon_1117(&S_6545); self.f_anon_1118(&S_6545);
        S_6545.lv_.set((vg(&self.g_LEV_5731.atf(w_6548), h_6547) + 1e-7));;
        {  let t0 = (self.f_clamp_2_0(((k_6546.wf_.get() - 0.32) * 2.6), 0, 1) + 1e-7); S_6545.wd_.set(t0); };
        S_6545.mi_.set((20.0 + 1e-7));;
        S_6545.wet_.set(false);;
        S_6545.rbt_.set(-1.0);;
        S_6545.rbv_.set(1e-7);;
        S_6545.fe_.set((((if ((w_6548 == 5.0) && !(h_6547 != 0)) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6545.fx_.set((50.0 + 1e-7));;
        S_6545.em_.set(1e-7);;
        S_6545.ox_.set(1.0);;
        S_6545.tw_.set(1e-7);;
        S_6545.fkn_.set(1.0);;
        S_6545.bg_.set(1000000000.0);;
        S_6545.fz_.set(1e-7);;
        S_6545.sa2_.set(1e-7);;
        S_6545.lm_.set(1e-7);;
        i_6549 = 0;;
        'l1: while (i_6549 < 12) {
            r_6553 = (if ((i_6549 as f64) == w_6548) { 1 } else { 0 });;
            let _ = S_6545.Ld_.r().push((r_6553 as f64));
            let _ = S_6545.Gd_.r().push((r_6553 as f64));
            let _ = S_6545.P_.r().push((r_6553 as f64));
            let _ = S_6545.G_.r().push((r_6553 as f64));
            i_6549 = i_6549 + 1;
        }
        S_6545.A_.set(R::new(S23 { d: [JC::new(<R<S29>>::u()), JC::new(<R<S29>>::u()), JC::new(<R<S29>>::u())], x: Default::default() }));;
        i_2_9047 = 0;;
        'l2: while (i_2_9047 < 10) {
            'c2: {
                n_6550 = self.st.char_at(self.g_ORD_5789, (i_2_9047 as f64));;
                pl_6552 = self.g_PL_5734.atf(S_6545.sh_.get()).dg(n_6550);;
                if ((n_6550 == Sym(74)) && !pl_6552.clone().some()) {
                    pl_6552 = R::new(S30 { _0_: Cell::new(66.0), _1_: Cell::new(Sym(140)), _2_: Cell::new(1.0), _3_: Cell::new(f64::NAN), _4_: Cell::new(f64::NAN), _5_: Cell::new(<[f64; 2]>::u()), _6_: Cell::new(Sym(0)) });;
                }
                if ((n_6550 == Sym(78)) && !pl_6552.clone().some()) {
                    pl_6552 = self.g_LDEF_5797.clone();;
                }
                a_6551 = { let t1 = S_6545.A_.get(); let t2 = n_6550; let t3 = R::new(S29 { ds_: Cell::new(1e-7), g_: Cell::new(1e-7), tip_: Cell::new([0.5, 0.5]), mz_: Cell::new([0.5, 0.5]), gust_: Cell::new(false), alt_: Cell::new(1e-7), sk_: Cell::new(1e-7), md_: Cell::new(0.0), x_: Cell::new(1e-7), dir_: Cell::new(1.0), lev_: Cell::new(0.0), y_: Cell::new((self.g_LANE_5785.dg(n_6550) + 1e-7)), pl_: JC::new(<R<S30>>::u()), want_: JC::new(<R<S30>>::u()), wt_: Cell::new(1e-7), fs_: Cell::new((1.0 + 1e-7)), hs_: Cell::new((1.0 + 1e-7)), tn_: Cell::new(1e-7), mv_: Cell::new(0.0), go_: Cell::new(1.0), t_: Cell::new(1e-7), ph_: Cell::new((((i_2_9047 as f64) * 1.37) + 0.3)), bk_: Cell::new(1e-7), hsk_: Cell::new((9.0 + 1e-7)), out_: Cell::new(0.0), hold_: Cell::new(0.0), act_: Cell::new(Sym(1)), pa_: Cell::new(Sym(1)), pd_: JC::new((if ((n_6550 == Sym(74)) && !(self.g_PL_5734.atf(S_6545.sh_.get()).dg(n_6550)).some()) { pl_6552.clone() } else { <R<S30>>::u() })), rt_: Cell::new(1e-7), j_: JC::new(R::new(S33 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() })) }); t1.ds(t2, t3.clone()); t3 };;
                self.f_POSE_1039(n_6550, (if pl_6552.clone().some() { pl_6552._1_.get() } else { Sym(141) }), &a_6551, 0.0, &S_6545);
                self.g_JN_5791.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_6556: Sym = b0_;         a_6551.j_.r().ds(q_6556, (self.g_G__5783.dg(q_6556) + 1e-7));;
 });
                a_6551.act_.set(Sym(1));;
                if !pl_6552.clone().some() {
                    break 'c2;
                }
                {  let t4 = {  let t5 = pl_6552.clone(); a_6551.want_.set(t5.clone()); t5 }; a_6551.pl_.set(t4); };
                a_6551.md_.set(3.0);;
                x_6554 = pl_6552._0_.get();;
                {  let t6 = {  let t7 = pl_6552._2_.get(); a_6551.go_.set(t7); t7 }; a_6551.dir_.set(t6); };
                {  let t8 = {  let t9 = (a_6551.dir_.get() + 1e-7); a_6551.hs_.set(t9); t9 }; a_6551.fs_.set(t8); };
                if (n_6550 == Sym(78)) {
                    a_6551.lev_.set(((if (pl_6552._6_.get() == Sym(194)) { 1 } else { 0 }) as f64));;
                    a_6551.x_.set(((if pl_6552._6_.get().some() { 7.0 } else { (if pl_6552._5_.get().some() { (pl_6552._5_.get()[0] + 10.0) } else { x_6554 }) }) + 1e-7));;
                    {  let t10 = self.f_LY_1040(a_6551.x_.get(), a_6551.lev_.get()); a_6551.y_.set(t10); };
                } else {
                    a_6551.x_.set(((if pl_6552._5_.get().some() { ((pl_6552._5_.get()[0] + pl_6552._5_.get()[1]) / 2.0) } else { x_6554 }) + 1e-7));;
                    a_6551.y_.set(({ let t11 = pl_6552._3_.get(); if tr(t11) { t11 } else { (if (n_6550 == Sym(74)) { 58.0 } else { self.g_LANE_5785.dg(n_6550) }) } } + 1e-7));;
                }
                if (pl_6552._1_.get() == Sym(195)) {
                    a_6551.bk_.set(11.0);;
                }
                ps_6555 = pl_6552._1_.get();;
                if (n_6550 == Sym(74)) {
                    a_6551.hsk_.set((if (ps_6555 == Sym(140)) { 22.0 } else { (if (ps_6555 == Sym(154)) { 4.4 } else { (if (ps_6555 == Sym(153)) { 8.4 } else { 1e-7 }) }) }));;
                }
            }
            i_2_9047 = i_2_9047 + 1;
        }
        i_3_9048 = 0;;
        'l3: while (i_3_9048 < 72) {
            let _ = S_6545.rn_.get().push({ let t12: f64 = self.f_rR_135_0((-20), 130); let t13: f64 = self.f_rR_135_0((-6), 64); let t14: bool = false; let t15: f64 = ((i_3_9048 % 3) as f64); let t16: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S25 { x_: Cell::new(t12), y_: Cell::new(t13), on_: Cell::new(t14), d_: Cell::new(t15), s_: Cell::new(t16) }) });
            i_3_9048 = i_3_9048 + 1;
        }
        i_4_9049 = 0;;
        'l4: while (i_4_9049 < 52) {
            let _ = S_6545.fk2_.get().push({ let t17: f64 = self.f_rR_135_0((-6), 130); let t18: f64 = self.f_rR_135_0((-4), 64); let t19: bool = ((w_6548 == 3.0) || ((w_6548 == 10.0) && ((i_4_9049 % 3) == 0))); let t20: f64 = self.f_rU_134(); let t21: f64 = self.f_rR_135_0(0, 6); R::new(S26 { x_: Cell::new(t17), y_: Cell::new(t18), on_: Cell::new(t19), d_: Cell::new(t20), ph_: Cell::new(t21) }) });
            i_4_9049 = i_4_9049 + 1;
        }
        i_5_9050 = 0;;
        'l5: while (i_5_9050 < 24) {
            let _ = S_6545.hs_.get().push(R::new(S27 { x_: Cell::new(1e-7), y_: Cell::new(1e-7), v_: Cell::new((80.0 + 1e-7)), b_: Cell::new(0.0), on_: Cell::new(false), g_: Cell::new((56.0 + 1e-7)), vx_: Cell::new(1e-7), w_: Cell::new(self.f_rR_135_0(0, 1)) }));
            i_5_9050 = i_5_9050 + 1;
        }
        r_3_9053 = RngF::of(41.0);;
        i_6_9051 = 0;;
        'l6: while (i_6_9051 < 120) {
            let _ = S_6545.hp_.get().push([(i64f(m::floor((r_3_9053.clone().next() * 126.0))) as f64), ((50 + i64f(m::floor((r_3_9053.clone().next() * 13.0)))) as f64), r_3_9053.clone().next()]);
            i_6_9051 = i_6_9051 + 1;
        }
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6611: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6612: Arr<f64> = <Arr<f64>>::u();
        a_2_6611 = self.f_C_1(&a_324);;
        b_2_6612 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6611.get(0) + ((b_2_6612.get(0) - a_2_6611.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6611.get(1) + ((b_2_6612.get(1) - a_2_6611.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6611.get(2) + ((b_2_6612.get(2) - a_2_6611.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S35>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S36> = <R<S36>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_7996: i64 = 0;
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
        j_3_7996 = 0;;
        'l3: while (j_3_7996 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_7996; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_7996 = j_3_7996 + 1;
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

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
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

    fn f_clamp_2_2(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_6613: Arr<f64> = <Arr<f64>>::u();
        c_2_6613 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_2(i64f(m::round((c_2_6613.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6613.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6613.get(2) * k_328))), 0, 255) as f64)]);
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
        let mut y_2_7986: i64 = 0;
        let mut i_3_7989: i64 = 0;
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
                y_2_7986 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_7986 >= 0) {
                    i_3_7989 = self.f_pI_615_0(x_4257, y_2_7986);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_7989))) {
                        self.g_B_4029.r().set(i_3_7989, m_4256);;
                    }
                    y_2_7986 = y_2_7986 - 1;
                }
            }
            x_4257 = x_4257 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4269 + 2.0), y_4270], [(x_4269 + 9.0), y_4270], [(x_4269 + 5.0), (y_4270 + 11.0)], [(x_4269 + 10.0), (y_4270 + 11.0)], [(x_4269 - 3.0), (y_4270 + 31.0)], [(x_4269 + 1.0), (y_4270 + 17.0)], [(x_4269 - 4.0), (y_4270 + 17.0)]]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S28>, def_4265: &R<S19>) {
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(196), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[109].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[110].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[111].get(), 1);
        }
    }

    fn f_hour_1018(&self, S_5881: &R<S8>, w3_5882: [f64; 3]) -> i64 {
        let mut h_5883: f64 = f64::NAN;
        h_5883 = S_5881.H_.get();
        return i64f({  let t0 = ((if (w3_5882[2] > (if (h_5883 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5882[0] > (if (h_5883 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5881.H_.set(t0); t0 });
    }

    fn f_ze_618(&self, cx_4152: i64, cy_4153: f64, rx_4154: f64, ry_4155: f64, m_4156: f64) {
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

    fn f_zr_617_6(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = i64f(m::round(x_4145));;
        y_2_7948 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_fcl_1046(&self, cx_6144: i64, cy_6145: f64, d_6146: &R<S40>, M_6147: &R<S28>) {
        (Arr::<Arr<[f64; 2]>>::of(vec![d_6146._1_.get(), d_6146._2_.get()])).for_each(|b0_: Arr<[f64; 2]>, b1_: i64| { let mut s_6148: Arr<[f64; 2]> = b0_; let mut k_6149: i64 = b1_;         let mut i_6150: i64 = 0;
        let mut x_6151: f64 = f64::NAN;
        i_6150 = 0;
        'l1: while (i_6150 < (s_6148.len() - 1)) {
            x_6151 = s_6148.at(i_6150)[0];
            'l2: while (x_6151 < s_6148.at((i_6150 + 1))[0]) {
                self.f_zr_617_2(((cx_6144 as f64) + x_6151), (cy_6145 - s_6148.at(i_6150)[1]), 1, s_6148.at(i_6150)[1], (if (k_6149 != 0) { M_6147.d[69].get() } else { M_6147.d[70].get() }));
                if (k_6149 != 0) {
                    if (((x_6151 + 40.0) % 11.0) > 2.0) {
                        self.f_zr_617_6(((cx_6144 as f64) + x_6151), (cy_6145 - 1.0), 1, 1, M_6147.d[71].get());
                    }
                    if ((s_6148.at(i_6150)[1] > 4.0) && (x_6151 > s_6148.at(i_6150)[0])) {
                        self.f_zr_617_6(((cx_6144 as f64) + x_6151), (cy_6145 - 2.0), 1, 1, M_6147.d[71].get());
                    }
                }
                x_6151 = x_6151 + 1.0;
            }
            i_6150 = i_6150 + 1;
        }
 });
    }

    fn f_zr_617_7(&self, x_4145: f64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7947: i64 = 0;
        let mut y_2_7948: i64 = 0;
        x_2_7947 = i64f(m::round(x_4145));;
        y_2_7948 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7947 + i_4151), (y_2_7948 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_streak_1048(&self, X_6152: i64, y_6153: f64, w_6154: f64, sd_6155: f64, T_6156: f64, M_6157: &R<S28>) {
        let mut i_6158: f64 = f64::NAN;
        let mut u_6159: f64 = f64::NAN;
        let mut v_6160: f64 = f64::NAN;
        let mut h_6161: i64 = 0;
        let mut t_6162: i64 = 0;
        i_6158 = (-w_6154);
        'l1: while (i_6158 <= w_6154) {
            'c1: {
                u_6159 = (1.0 - (m::abs(i_6158) / w_6154));
                v_6160 = (self.f_torn_737((((i_6158 * 0.33) + sd_6155) + (T_6156 * 0.35))) + (self.f_torn_737((((i_6158 * 0.8) + (sd_6155 * 2.0)) - (T_6156 * 0.2))) * 0.5));
                h_6161 = i64f(m::round((((u_6159 * 3.2) + (v_6160 * 1.3)) - 0.4)));
                t_6162 = i64f(m::round(((y_6153 + (2.1 * m::sin((((i_6158 * 0.13) + (T_6156 * 0.55)) + sd_6155)))) + (i_6158 * (-0.06)))));
                if (h_6161 < 1) {
                    break 'c1;
                }
                self.f_zr_617_7(((X_6152 as f64) + i_6158), t_6162, 1, h_6161, M_6157.d[69].get());
                if (h_6161 > 1) {
                    self.f_zr_617_7(((X_6152 as f64) + i_6158), ((t_6162 + h_6161) - 1), 1, 1, M_6157.d[71].get());
                }
            }
            i_6158 = i_6158 + 1.0;
        }
    }

    fn f_CLSH_1050(&self, a_6171: &Ta<f64>, dr_6172: f64, f_6173: f64, per_6174: i64, m_6175: f64, me_6176: f64) {
        let mut x_6177: i64 = 0;
        let mut y_6178: i64 = 0;
        let mut v_6179: f64 = f64::NAN;
        let mut b_6180: i64 = 0;
        let mut i_6181: i64 = 0;
        let mut d_6182: f64 = f64::NAN;
        let mut z_6183: f64 = f64::NAN;
        if (a_6171.get(0) < -9.0) {
            return;
        }
        d_6182 = self.g_DD_4030.r().getf(m_6175);
        x_6177 = 0;;
        'l1: while (x_6177 < 128) {
            v_6179 = ((x_6177 as f64) + dr_6172);;
            z_6183 = (self.f_torn_737(((v_6179 * 0.17) + ((per_6174 * 5) as f64))) * 0.8);;
            b_6180 = i64f(m::round(((((a_6171.get(0) + (a_6171.get(1) * ((x_6177 - 64) as f64))) + (a_6171.get(2) * (m::sin((v_6179 * f_6173)) + (0.6 * m::sin((((v_6179 * f_6173) * 2.3) + 1.0)))))) + (a_6171.get(3) * (self.f_torn_737((v_6179 * 0.5)) + (0.55 * self.f_torn_737(((v_6179 * 1.4) + (per_6174 as f64))))))) + (a_6171.get(5) * z_6183))));;
            if (b_6180 > 40) {
                b_6180 = 40;;
            }
            y_6178 = 0;; i_6181 = self.f_pI_615_0(x_6177, 0);;
            'l2: while (y_6178 < b_6180) {
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6181)) <= d_6182) {
                    self.g_B_4029.r().set(i_6181, (if (y_6178 < (b_6180 - 1)) { m_6175 } else { me_6176 }));;
                }
                y_6178 = y_6178 + 1; i_6181 = (i_6181 + 136);;
            }
            x_6177 = x_6177 + 1;
        }
    }

    fn f_CLOUDS_1049(&self, Q_6163: &Arr<f64>, T_6164: f64, M_6165: &R<S28>) {
        let mut l_6166: i64 = 0;
        let mut i_6167: i64 = 0;
        let mut j_6168: i64 = 0;
        let mut a_6169: Ta<f64> = <Ta<f64>>::u();
        let mut w_6170: [f64; 6] = <[f64; 6]>::u();
        let mut j_2_8825: i64 = 0;
        l_6166 = 0;;
        'l1: while (l_6166 < 3) {
            a_6169 = self.g_CLP_5804.get(l_6166);;
            j_6168 = 0;;
            'l2: while (j_6168 < 6) {
                a_6169.seti(j_6168, 0);;
                j_6168 = j_6168 + 1;
            }
            i_6167 = 0;;
            'l3: while (i_6167 < 12) {
                w_6170 = (if (self.g_CLD_5802.get((i_6167 as f64))).some() { (self.g_CLD_5802.get((i_6167 as f64))).get(l_6166) } else { self.g_CL0_5803 });;
                j_2_8825 = 0;;
                'l4: while (j_2_8825 < 6) {
                    { let t0 = j_2_8825; let t1 = a_6169.get(t0); let t2 = (t1 + (Q_6163.get(i_6167) * vg(&w_6170, j_2_8825))); a_6169.set(t0, t2);  };
                    j_2_8825 = j_2_8825 + 1;
                }
                i_6167 = i_6167 + 1;
            }
            l_6166 = l_6166 + 1;
        }
        self.f_CLSH_1050(&self.g_CLP_5804.get(0), ((T_6164 * 0.6) + 10.0), 0.041, 41, M_6165.d[72].get(), M_6165.d[73].get());
        self.f_CLSH_1050(&self.g_CLP_5804.get(1), ((T_6164 * 0.9) + 70.0), 0.057, 33, M_6165.d[74].get(), M_6165.d[75].get());
        self.f_CLSH_1050(&self.g_CLP_5804.get(2), ((T_6164 * 1.3) + 150.0), 0.049, 27, M_6165.d[76].get(), M_6165.d[77].get());
    }

    fn f_shore_1019_0(&self, x_5884: i64, lv_5885: f64) -> f64 {
        let mut u_5886: f64 = f64::NAN;
        let mut u_2_8750: f64 = f64::NAN;
        u_5886 = (((x_5884 - 56) as f64) / (31.0 + (13.0 * lv_5885)));
        u_2_8750 = (u_5886 * u_5886);;
        return (if (u_2_8750 >= 1.0) { 99.0 } else { ((((55.6 - (2.8 * lv_5885)) + ((7.0 * u_2_8750) * u_2_8750)) + (0.5 * m::sin(((x_5884 as f64) * 0.31)))) + (0.35 * m::sin(((x_5884 as f64) * 0.73)))) });
    }

    fn f_shore_1019_1(&self, x_5884: f64, lv_5885: f64) -> f64 {
        let mut u_5886: f64 = f64::NAN;
        let mut u_2_8750: f64 = f64::NAN;
        u_5886 = ((x_5884 - 56.0) / (31.0 + (13.0 * lv_5885)));
        u_2_8750 = (u_5886 * u_5886);;
        return (if (u_2_8750 >= 1.0) { 99.0 } else { ((((55.6 - (2.8 * lv_5885)) + ((7.0 * u_2_8750) * u_2_8750)) + (0.5 * m::sin((x_5884 * 0.31)))) + (0.35 * m::sin((x_5884 * 0.73)))) });
    }

    fn f_zs_616_1(&self, x_4141: f64, y_4142: f64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_7945: i64 = 0;
        let mut y_2_7946: i64 = 0;
        x_2_7945 = i64f(m::floor(x_4141));;
        y_2_7946 = i64f(m::floor(y_4142));;
        if ((((x_2_7945 < 0) || (y_2_7946 < 0)) || (x_2_7945 >= 128)) || (y_2_7946 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7946 * 136) + x_2_7945) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_POOL_1061(&self, S_6214: &R<S8>, M_6215: &R<S28>) {
        let mut x_6216: i64 = 0;
        let mut t_6217: f64 = f64::NAN;
        let mut y_6218: i64 = 0;
        let mut lv_6219: f64 = f64::NAN;
        let mut ic_6220: f64 = f64::NAN;
        let mut ed_6221: i64 = 0;
        let mut q_6222: f64 = f64::NAN;
        let mut w_6223: i64 = 0;
        let mut x_2_8840: i64 = 0;
        let mut x_3_8841: f64 = f64::NAN;
        let mut t_3_8843: f64 = f64::NAN;
        let mut y_3_8845: i64 = 0;
        let mut y_4_8846: f64 = f64::NAN;
        lv_6219 = S_6214.lv_.get();
        ic_6220 = S_6214.G_.r().get(10);
        x_6216 = 14;;
        'l1: while (x_6216 < 104) {
            t_6217 = self.f_shore_1019_0(x_6216, (lv_6219 + 0.28));;
            if (t_6217 < 90.0) {
                t_6217 = (t_6217 - 0.8);;
                y_6218 = i64f(m::round(t_6217));;
                'l2: while (y_6218 < 64) {
                    self.f_zs_616_0(x_6216, y_6218, M_6215.d[55].get());
                    y_6218 = y_6218 + 1;
                }
            }
            x_6216 = x_6216 + 1;
        }
        x_2_8840 = 14;;
        'l3: while (x_2_8840 < 104) {
            'c3: {
                t_3_8843 = self.f_shore_1019_0(x_2_8840, lv_6219);;
                if (t_3_8843 > 63.0) {
                    break 'c3;
                }
                y_3_8845 = i64f(m::round(t_3_8843));;
                q_6222 = (self.f_torn_737((((x_2_8840 as f64) * 0.47) + 3.0)) + (0.5 * self.f_torn_737(((x_2_8840 as f64) * 1.7))));;
                ed_6221 = (if ((ic_6220 < 0.3) || (q_6222 < (0.15 - (0.1 * ic_6220)))) { 0 } else { (if (q_6222 > 0.75) { 2 } else { 1 }) });;
                w_6223 = i64f(m::round(t_3_8843));;
                'l4: while (y_3_8845 < 64) {
                    self.f_zs_616_0(x_2_8840, y_3_8845, (if ((y_3_8845 - w_6223) < ed_6221) { M_6215.d[81].get() } else { M_6215.d[66].get() }));
                    y_3_8845 = y_3_8845 + 1;
                }
            }
            x_2_8840 = x_2_8840 + 1;
        }
        if (ic_6220 > 0.3) {
            (Arr::<[f64; 3]>::of(vec![[31.0, 2.0, 3.0], [44.0, 3.0, 4.0], [58.0, 2.0, 3.0], [73.0, 3.0, 5.0], [84.0, 2.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut d_6224: [f64; 3] = b0_;         x_3_8841 = d_6224[0];;
        'l5: while (x_3_8841 < (d_6224[0] + (d_6224[2] * ic_6220))) {
            y_4_8846 = ((i64f(m::round(self.f_shore_1019_1(d_6224[0], lv_6219))) as f64) + d_6224[1]);;
            if ((y_4_8846 < 63.0) && (self.f_shore_1019_1(x_3_8841, lv_6219) < y_4_8846)) {
                self.f_zs_616_1(x_3_8841, y_4_8846, M_6215.d[81].get());
            }
            x_3_8841 = x_3_8841 + 1.0;
        }
 });
        }
    }

    fn f_BURROW_1060(&self, M_6213: &R<S28>) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[95.0, 53.5], [98.0, 48.6], [103.0, 48.0], [106.0, 50.0], [106.0, 53.5]]), M_6213.d[82].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[99.5, 54.0], [100.5, 49.5], [103.0, 46.4], [106.0, 47.4], [109.0, 45.8], [111.0, 48.0], [114.0, 50.0], [117.0, 54.0]]), M_6213.d[83].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[100.8, 49.0], [103.0, 46.4], [106.0, 47.4], [109.0, 45.8], [111.0, 48.0], [114.0, 50.0], [109.4, 47.6], [106.0, 49.0], [103.4, 48.0]]), M_6213.d[84].get());
    }

    fn f_SLAB_1059(&self, M_6212: &R<S28>) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[-2.0, 38.0], [17.0, 38.0], [20.0, 38.5], [21.0, 40.0], [18.0, 41.0], [11.0, 41.4], [5.0, 41.0], [1.0, 42.0], [1.0, 51.0], [-2.0, 51.0]]), M_6212.d[85].get());
        self.f_zr_617_4(0, 38, 19, 1, M_6212.d[86].get());
    }

    fn f_crown_1051_1(&self, x0_6184: f64, hw_6185: f64, y_6186: f64, h_6187: f64, sd_6188: f64, sw_6189: f64, m_6190: f64, m2_6191: f64) {
        let mut i_6192: f64 = f64::NAN;
        let mut u_6193: f64 = f64::NAN;
        let mut t_6194: f64 = f64::NAN;
        let mut b_6195: f64 = f64::NAN;
        let mut X_6196: i64 = 0;
        i_6192 = (-hw_6185);;
        'l1: while (i_6192 <= hw_6185) {
            u_6193 = (m::abs(i_6192) / hw_6185);;
            t_6194 = (((h_6187 * 1.35) * (1.0 - m::pow(u_6193, 3.2))) + (0.9 * self.f_torn_737(((i_6192 * 0.55) + sd_6188))));;
            b_6195 = ((0.7 * self.f_torn_737(((i_6192 * 0.8) + (sd_6188 * 3.0)))) + ((if (u_6193 > 0.8) { (-1) } else { 0 }) as f64));;
            X_6196 = i64f(m::round(((x0_6184 + i_6192) + sw_6189)));;
            if (t_6194 < 0.6) {
                t_6194 = 0.6;;
            }
            self.f_zr_617_4(X_6196, i64f(m::round((y_6186 - t_6194))), 1, 1.max((i64f(m::round((y_6186 + b_6195))) - i64f(m::round((y_6186 - t_6194))))), m_6190);
            self.f_zr_617_4(X_6196, (i64f(m::round((y_6186 + b_6195))) - 1), 1, 1, m2_6191);
            i_6192 = i_6192 + 1.0;
        }
    }

    fn f_TREE_1052(&self, S_6197: &R<S8>, M_6198: &R<S28>, k_6199: &R<S12>) {
        let mut w_6200: f64 = f64::NAN;
        let mut i_6201: i64 = 0;
        let mut c_6202: [f64; 5] = <[f64; 5]>::u();
        w_6200 = (((k_6199.wf_.get() * 5.0) * (0.25 + S_6197.wd_.get())) + (m::sin((S_6197.wv_.get() * 0.5)) * ((0.35 + (S_6197.wd_.get() * 1.1)) + (S_6197.G_.r().get(4) * 0.6))));
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[118.0, 55.0], [122.0, 55.0], [121.0, 45.0], [(119.0 + (w_6200 * 0.2)), 37.0], [(116.5 + (w_6200 * 0.2)), 37.0], [117.5, 46.0]]), M_6198.d[87].get());
        self.f_zr_617_4(116, 54, 8, 1, M_6198.d[87].get());
        self.f_zl_621(119.0, 38.0, (104.0 + (w_6200 * 0.7)), 28.0, M_6198.d[87].get(), 2.0);
        self.f_zl_621(119.0, 39.0, (129.0 + (w_6200 * 0.7)), 26.0, M_6198.d[87].get(), 2.0);
        self.f_zl_621((118.0 + (w_6200 * 0.2)), 38.0, (116.0 + (w_6200 * 0.8)), 24.0, M_6198.d[87].get(), 1.0);
        self.f_zl_621((112.0 + (w_6200 * 0.4)), 33.0, (112.0 + (w_6200 * 0.7)), 27.0, M_6198.d[87].get(), 1.0);
        i_6201 = 0;;
        'l1: while (i_6201 < 4) {
            c_6202 = self.g_CRN_5807.get(i_6201);;
            self.f_crown_1051_1(c_6202[0], c_6202[1], c_6202[2], c_6202[3], c_6202[4], (w_6200 * (1.0 + ((28.0 - c_6202[2]) * 0.03))), M_6198.d[88].get(), (if (i_6201 != 0) { M_6198.d[88].get() } else { M_6198.d[89].get() }));
            i_6201 = i_6201 + 1;
        }
        S_6197.tw_.set(w_6200);;
    }

    fn f_LBUSY_1041(&self, S_6110: &R<S8>) -> bool {
        let mut l_6111: R<S29> = <R<S29>>::u();
        l_6111 = S_6110.A_.r().d[0].get();
        return ((tr(l_6111.md_.get()) && (((if (({ let t0 = self.g_PL_5734.atf(S_6110.sh_.get()).d[3].get(); if t0.some() { t0 } else { self.g_LDEF_5797.clone() } })._6_.get() == Sym(194)) { 1 } else { 0 }) as f64) != l_6111.lev_.get())) && (l_6111.x_.get() > -12.0));
    }

    fn f_LWAY_1042(&self, S_6112: &R<S8>) -> bool {
        let mut i_6113: i64 = 0;
        let mut d_6114: R<S29> = <R<S29>>::u();
        i_6113 = 0;
        'l1: while (i_6113 < 10) {
            d_6114 = S_6112.A_.r().dg(self.st.char_at(self.g_ORD_5789, (i_6113 as f64)));
            if ((!(d_6114.clone().same(&(S_6112.A_.r().d[0].get()))) && (d_6114.md_.get() == 2.0)) && (d_6114.x_.get() < 34.0)) {
                return true;
            }
            if (((((d_6114.md_.get() == 0.0) && d_6114.want_.get().some()) && (d_6114.wt_.get() > -9.0)) && ((if (d_6114.want_.r()._5_.get()).some() { d_6114.want_.r()._5_.get()[0] } else { d_6114.want_.r()._0_.get() }) < 58.0)) && (self.st.char_at(self.g_ORD_5789, (i_6113 as f64)) != Sym(69))) {
                return true;
            }
            i_6113 = i_6113 + 1;
        }
        return false;
    }

    fn f_ap_1016_0(&self, v_5869: f64, t_5870: f64, d_5871: f64) -> f64 {
        return (if (v_5869 < t_5870) { m::min(t_5870, (v_5869 + d_5871)) } else { m::max(t_5870, (v_5869 - d_5871)) });
    }

    fn f_ap_1016_1(&self, v_5869: f64, t_5870: i64, d_5871: f64) -> f64 {
        return (if (v_5869 < (t_5870 as f64)) { m::min((t_5870 as f64), (v_5869 + d_5871)) } else { m::max((t_5870 as f64), (v_5869 - d_5871)) });
    }

    fn f_who_1043(&self, n_6115: Sym, S_6116: &R<S8>, k_6117: &R<S12>) {
        let mut a_6118: R<S29> = <R<S29>>::u();
        let mut j_6119: R<S33> = <R<S33>>::u();
        let mut dt_6120: f64 = f64::NAN;
        let mut pl_6121: R<S30> = <R<S30>>::u();
        let mut ps_6122: Sym = Sym(0);
        let mut x0_6123: bool = false;
        let mut x1_6124: f64 = f64::NAN;
        let mut ty_6125: f64 = f64::NAN;
        let mut tx_6126: f64 = f64::NAN;
        let mut mv_6127: i64 = 0;
        let mut sp_6128: f64 = f64::NAN;
        let mut d_6129: R<S29> = <R<S29>>::u();
        let mut i_6130: i64 = 0;
        let mut h_6131: i64 = 0;
        let mut T_6132: f64 = f64::NAN;
        let mut leave_6133: bool = false;
        let mut wl_6134: bool = false;
        let mut pl_2_8795: R<S30> = <R<S30>>::u();
        let mut x0_3_8797: f64 = f64::NAN;
        let mut x0_4_8798: f64 = f64::NAN;
        let mut i_3_8800: i64 = 0;
        let mut i_4_8801: f64 = f64::NAN;
        let mut i_5_8802: i64 = 0;
        let mut i_6_8803: f64 = f64::NAN;
        let mut d_3_8805: R<S29> = <R<S29>>::u();
        let mut d_4_8806: R<S29> = <R<S29>>::u();
        let mut d_5_8807: f64 = f64::NAN;
        let mut d_6_8808: f64 = f64::NAN;
        let mut d_7_8809: Sym = Sym(0);
        let mut d_8_8810: f64 = f64::NAN;
        let mut h_2_8811: f64 = f64::NAN;
        let mut h_3_8812: f64 = f64::NAN;
        let mut h_4_8813: f64 = f64::NAN;
        a_6118 = S_6116.A_.r().dg(n_6115);
        j_6119 = a_6118.j_.get();
        dt_6120 = k_6117.dt_.get();
        pl_6121 = self.g_PL_5734.atf(S_6116.sh_.get()).dg(n_6115);
        mv_6127 = 0;
        sp_6128 = self.g_SPD_5786.dg(n_6115);
        T_6132 = S_6116.T_.get();
        leave_6133 = false;
        if !pl_6121.clone().some() {
            if (n_6115 == Sym(74)) {
                pl_6121 = { let t0 = a_6118.pd_.get(); if t0.some() { t0 } else { {  let t1 = R::new(S30 { _0_: Cell::new(66.0), _1_: Cell::new(Sym(140)), _2_: Cell::new(1.0), _3_: Cell::new(f64::NAN), _4_: Cell::new(f64::NAN), _5_: Cell::new(<[f64; 2]>::u()), _6_: Cell::new(Sym(0)) }); a_6118.pd_.set(t1.clone()); t1 } } };;
            } else {
                if (n_6115 == Sym(78)) {
                    pl_6121 = self.g_LDEF_5797.clone();;
                } else {
                    pl_6121 = <R<S30>>::u();;
                }
            }
        }
        if !(pl_6121.clone().same(&a_6118.want_.get())) {
            a_6118.want_.set(pl_6121.clone());;
            a_6118.wt_.set((if (a_6118.md_.get() == 0.0) { (self.g_PAT_5788.dg(n_6115) * 0.5) } else { self.g_PAT_5788.dg(n_6115) }));;
        }
        if !(a_6118.want_.get().same(&a_6118.pl_.get())) {
            {  let t2 = a_6118.wt_.get(); let t3 = (t2 - dt_6120); a_6118.wt_.set(t3);  };
            if ((((a_6118.wt_.get() <= 0.0) && (a_6118.md_.get() == 0.0)) && a_6118.want_.get().some()) && (a_6118.wt_.get() > -9.0)) {
                x0_6123 = ((if (a_6118.want_.r()._5_.get()).some() { a_6118.want_.r()._5_.get()[0] } else { a_6118.want_.r()._0_.get() }) < 58.0);;
                if (x0_6123 && (self.f_LBUSY_1041(&S_6116) || (((S_6116.A_.r().d[0].r().md_.get() == 2.0) && (S_6116.A_.r().d[0].r().x_.get() > (-13.4))) && (S_6116.A_.r().d[0].r().x_.get() < 6.0)))) {
                    return;
                }
                i_6130 = 0;;
                'l1: while (i_6130 < 10) {
                    d_6129 = S_6116.A_.r().dg(self.st.char_at(self.g_ORD_5789, (i_6130 as f64)));;
                    if ((!(d_6129.clone().same(&a_6118.clone())) && tr(d_6129.md_.get())) && ((!d_6129.want_.get().some() && ((if tr(d_6129.out_.get()) { (d_6129.out_.get() < 0.0) } else { (d_6129.x_.get() < 60.0) }) == x0_6123)) || (((x0_6123 && (self.st.char_at(self.g_ORD_5789, (i_6130 as f64)) == Sym(78))) && (d_6129.lev_.get() < 0.5)) && (d_6129.x_.get() > 20.0)))) {
                        return;
                    }
                    i_6130 = i_6130 + 1;
                }
            }
            if (a_6118.wt_.get() <= 0.0) {
                a_6118.pl_.set(a_6118.want_.get());;
                if (a_6118.md_.get() == 3.0) {
                    a_6118.md_.set(1.0);;
                }
                if ((a_6118.md_.get() == 0.0) && a_6118.pl_.get().some()) {
                    x0_3_8797 = (if (a_6118.pl_.r()._5_.get()).some() { a_6118.pl_.r()._5_.get()[0] } else { a_6118.pl_.r()._0_.get() });;
                    a_6118.dir_.set(((if (x0_3_8797 < 58.0) { 1 } else { (-1) }) as f64));;
                    if (n_6115 == Sym(69)) {
                        a_6118.dir_.set(-1.0);;
                    }
                    {  let t4 = {  let t5 = a_6118.dir_.get(); a_6118.hs_.set(t5); t5 }; a_6118.fs_.set(t4); };
                    a_6118.x_.set((if (a_6118.dir_.get() > 0.0) { (-self.g_HALF_5787.dg(n_6115)) } else { (128.0 + self.g_HALF_5787.dg(n_6115)) }));;
                    a_6118.y_.set(self.g_LANE_5785.dg(n_6115));;
                    a_6118.md_.set(2.0);;
                }
            }
        }
        pl_2_8795 = a_6118.pl_.get();;
        if !pl_2_8795.clone().some() {
            leave_6133 = true;;
            if (a_6118.md_.get() == 0.0) {
                return;
            }
        }
        ps_6122 = (if pl_2_8795.clone().some() { pl_2_8795._1_.get() } else { Sym(141) });;
        x0_4_8798 = (if pl_2_8795.clone().some() { pl_2_8795._0_.get() } else { 0.0 });;
        x1_6124 = x0_4_8798;;
        if (pl_2_8795.clone().some() && pl_2_8795._5_.get().some()) {
            x1_6124 = pl_2_8795._5_.get()[1];;
            x0_4_8798 = pl_2_8795._5_.get()[0];;
        }
        ty_6125 = { let t6 = { let t7 = ((if pl_2_8795.clone().some() { (n_6115 != Sym(78)) } else { false }) as i64 as f64); if tr(t7) { pl_2_8795._3_.get() } else { t7 } }; if tr(t6) { t6 } else { self.g_LANE_5785.dg(n_6115) } };;
        if (((n_6115 == Sym(74)) && pl_2_8795.clone().some()) && !tr(pl_2_8795._3_.get())) {
            ty_6125 = 58.0;;
        }
        if (a_6118.md_.get() == 1.0) {
            self.f_POSE_1039(n_6115, Sym(141), &a_6118, T_6132, &S_6116);
            if (((j_6119.d[6].get() < (if (((n_6115 == Sym(78)) && (a_6118.lev_.get() < 0.5)) && (a_6118.x_.get() < 21.0)) { 0.8 } else { 0.2 })) && (j_6119.d[8].get() < 0.2)) && (j_6119.d[3].get() < 0.25)) {
                a_6118.md_.set(2.0);;
            }
        }
        if (a_6118.md_.get() == 2.0) {
            if leave_6133 {
                if (a_6118.out_.get() == 0.0) {
                    a_6118.out_.set(((if (a_6118.x_.get() < ((if !!(({ let t9 = self.g_PL_5734.atf(S_6116.sh_.get()).d[3].get(); if t9.some() { t9 } else { self.g_LDEF_5797.clone() } })._6_.get()).some() { 60 } else { 44 }) as f64)) { (-1) } else { 1 }) as f64));;
                }
                tx_6126 = (if (a_6118.out_.get() < 0.0) { ((-self.g_HALF_5787.dg(n_6115)) - 2.0) } else { (130.0 + self.g_HALF_5787.dg(n_6115)) });;
                if (((a_6118.out_.get() < 0.0) && (a_6118.x_.get() > 20.0)) && self.f_LBUSY_1041(&S_6116)) {
                    tx_6126 = f64::NAN;;
                }
                sp_6128 = (sp_6128 * (if ((n_6115 == Sym(81)) || (n_6115 == Sym(69))) { 1.0 } else { 1.35 }));;
            } else {
                a_6118.out_.set(0.0);;
                tx_6126 = self.f_clamp_2_1(a_6118.x_.get(), x0_4_8798, x1_6124);;
            }
            if (n_6115 == Sym(78)) {
                h_6131 = (if (pl_2_8795._6_.get() == Sym(194)) { 1 } else { 0 });;
                if ((h_6131 as f64) != a_6118.lev_.get()) {
                    tx_6126 = -15.0;;
                    if (a_6118.x_.get() < (-14.6)) {
                        a_6118.lev_.set((h_6131 as f64));;
                        tx_6126 = -14.0;;
                    }
                } else {
                    if (((a_6118.x_.get() < (-13.5)) && ({  let t10 = a_6118.hold_.get(); let t11 = (t10 + dt_6120); a_6118.hold_.set(t11); t11 } < 10.0)) && self.f_LWAY_1042(&S_6116)) {
                        tx_6126 = f64::NAN;;
                    } else {
                        tx_6126 = (if ((pl_2_8795._6_.get() == Sym(194)) || (pl_2_8795._6_.get() == Sym(197))) { 7.0 } else { tx_6126 });;
                        if ((((tx_6126 > 20.0) && (a_6118.x_.get() < 9.0)) && (a_6118.x_.get() > 6.0)) && ({  let t12 = a_6118.hold_.get(); let t13 = (t12 + dt_6120); a_6118.hold_.set(t13); t13 } < 9.0)) {
                            i_3_8800 = 0;;
                            'l2: while (i_3_8800 < 10) {
                                d_3_8805 = S_6116.A_.r().dg(self.st.char_at(self.g_ORD_5789, (i_3_8800 as f64)));;
                                if (((!(d_3_8805.clone().same(&a_6118.clone())) && tr(d_3_8805.md_.get())) && (d_3_8805.sk_.get() < 6.0)) && (d_3_8805.x_.get() < (tx_6126 + 26.0))) {
                                    tx_6126 = 7.5;;
                                    break 'l2;
                                }
                                i_3_8800 = i_3_8800 + 1;
                            }
                        }
                    }
                }
            }
            if ((m::abs((a_6118.x_.get() - tx_6126)) < 0.3) && ((n_6115 == Sym(78)) || (m::abs((a_6118.y_.get() - ty_6125)) < 0.3))) {
                if leave_6133 {
                    a_6118.md_.set(0.0);;
                    a_6118.out_.set(0.0);;
                    return;
                }
                if ((n_6115 != Sym(78)) || (((h_6131 as f64) == a_6118.lev_.get()) && (tx_6126 != 7.5))) {
                    a_6118.md_.set(3.0);;
                    a_6118.hold_.set(0.0);;
                    a_6118.t_.set(0.0);;
                }
            }
        }
        if (a_6118.md_.get() == 3.0) {
            tx_6126 = a_6118.x_.get();;
            if ((pl_2_8795._5_.get().some() && (n_6115 != Sym(78))) || ((n_6115 == Sym(78)) && (ps_6122 == Sym(172)))) {
                if (a_6118.x_.get() >= (x1_6124 - 0.4)) {
                    a_6118.go_.set(-1.0);;
                }
                if (a_6118.x_.get() <= (x0_4_8798 + 0.4)) {
                    a_6118.go_.set(1.0);;
                }
                tx_6126 = (if (a_6118.go_.get() > 0.0) { x1_6124 } else { x0_4_8798 });;
                sp_6128 = { let t14 = self.g_RSP_5792.dg(ps_6122); if tr(t14) { t14 } else { sp_6128 } };;
                if (ps_6122 == Sym(143)) {
                    d_4_8806 = S_6116.A_.r().d[1].get();;
                    tx_6126 = self.f_clamp_2_1((d_4_8806.x_.get() + 23.0), x0_4_8798, x1_6124);;
                    if (m::abs((tx_6126 - a_6118.x_.get())) < 1.2) {
                        tx_6126 = a_6118.x_.get();;
                    }
                    sp_6128 = (if (m::abs((tx_6126 - a_6118.x_.get())) > 5.0) { 11.0 } else { 5.2 });;
                }
            }
            {  let t15 = a_6118.t_.get(); let t16 = (t15 + dt_6120); a_6118.t_.set(t16);  };
        }
        if ((a_6118.md_.get() == 2.0) || (a_6118.md_.get() == 3.0)) {
            if (!tx_6126.is_nan() && ((m::abs((tx_6126 - a_6118.x_.get())) > 0.05) || (((n_6115 != Sym(78)) && (a_6118.md_.get() == 2.0)) && (m::abs((a_6118.y_.get() - ty_6125)) > 0.2)))) {
                d_5_8807 = (if (m::abs((tx_6126 - a_6118.x_.get())) > 0.05) { ((if (tx_6126 > a_6118.x_.get()) { 1 } else { (-1) }) as f64) } else { a_6118.dir_.get() });;
                if (((n_6115 == Sym(89)) && (ps_6122 == Sym(195))) && (a_6118.md_.get() == 3.0)) {
                    d_5_8807 = a_6118.dir_.get();;
                }
                if (!same(d_5_8807, a_6118.dir_.get()) && (a_6118.tn_.get() <= 0.0)) {
                    a_6118.dir_.set(d_5_8807);;
                    a_6118.tn_.set(0.55);;
                }
                if ((a_6118.tn_.get() < 0.12) && same(a_6118.dir_.get(), d_5_8807)) {
                    h_2_8811 = m::min(m::abs((tx_6126 - a_6118.x_.get())), (sp_6128 * dt_6120));;
                    i_4_8801 = m::abs((tx_6126 - a_6118.x_.get()));;
                    {  let t17 = a_6118.x_.get(); let t18 = (t17 + (d_5_8807 * h_2_8811)); a_6118.x_.set(t18);  };
                    {  let t19 = a_6118.ds_.get(); let t20 = (t19 + ((if (h_2_8811 > 0.01) { h_2_8811 } else { ((sp_6128 * dt_6120) * 0.4) }) * ((if same(d_5_8807, a_6118.dir_.get()) { 1 } else { (-1) }) as f64))); a_6118.ds_.set(t20);  };
                    if (n_6115 != Sym(78)) {
                        ty_6125 = (ty_6125 - a_6118.y_.get());;
                        {  let t21 = a_6118.y_.get(); let t22 = (t21 + (if (i_4_8801 > 3.0) { (ty_6125 * m::min(1.0, (h_2_8811 / i_4_8801))) } else { self.f_clamp_2_1(ty_6125, (-7.0 * dt_6120), (7.0 * dt_6120)) })); a_6118.y_.set(t22);  };
                    }
                    mv_6127 = 1;;
                }
            } else {
                if (((((a_6118.md_.get() == 3.0) && !same(pl_2_8795._2_.get(), a_6118.dir_.get())) && (((!pl_2_8795._5_.get().some() as i64) | ((n_6115 == Sym(78)) as i64)) != 0)) && (ps_6122 != Sym(172))) && !same(pl_2_8795._2_.get(), a_6118.dir_.get())) {
                    if (a_6118.tn_.get() <= 0.0) {
                        a_6118.dir_.set(pl_2_8795._2_.get());;
                        a_6118.tn_.set(0.55);;
                    }
                }
            }
        }
        if (n_6115 == Sym(78)) {
            {  let t23 = self.f_LY_1040(a_6118.x_.get(), a_6118.lev_.get()); a_6118.y_.set(t23); };
        } else {
            if ((a_6118.md_.get() == 3.0) && !(mv_6127 != 0)) {
                {  let t24 = self.f_ap_1016_0(a_6118.y_.get(), ty_6125, (dt_6120 * 4.0)); a_6118.y_.set(t24); };
            }
        }
        a_6118.tn_.set(m::max(0.0, (a_6118.tn_.get() - dt_6120)));;
        {  let t25 = self.f_ap_1016_0(a_6118.hs_.get(), a_6118.dir_.get(), (dt_6120 * 6.0)); a_6118.hs_.set(t25); };
        {  let t26 = self.f_ap_1016_0(a_6118.fs_.get(), a_6118.dir_.get(), (dt_6120 * 4.4)); a_6118.fs_.set(t26); };
        {  let t27 = self.f_ap_1016_1(a_6118.g_.get(), mv_6127, (dt_6120 * 4.0)); a_6118.g_.set(t27); };
        a_6118.mv_.set((mv_6127 as f64));;
        a_6118.gust_.set((S_6116.wd_.get() > 0.3));;
        {  let t28 = self.f_ap_1016_1(a_6118.bk_.get(), (if (((((n_6115 == Sym(89)) && (a_6118.md_.get() == 3.0)) && (ps_6122 == Sym(195))) && (a_6118.dir_.get() < 0.0)) && (a_6118.fs_.get() < (-0.9))) { 11 } else { 0 }), (dt_6120 * 7.0)); a_6118.bk_.set(t28); };
        if ((a_6118.bk_.get() > 0.0) && (a_6118.bk_.get() < 11.0)) {
            {  let t29 = a_6118.ds_.get(); let t30 = (t29 - (dt_6120 * 7.0)); a_6118.ds_.set(t30);  };
            a_6118.g_.set(m::max(a_6118.g_.get(), 0.8));;
            if (a_6118.md_.get() == 2.0) {
                {  let t31 = a_6118.x_.get(); let t32 = (t31 - 0.0); a_6118.x_.set(t32);  };
            }
        }
        if ((a_6118.bk_.get() > 0.2) && (a_6118.md_.get() != 3.0)) {
            a_6118.x_.set(m::min(a_6118.x_.get(), 92.0));;
        }
        wl_6134 = ((a_6118.md_.get() == 3.0) && (a_6118.tn_.get() <= 0.0));;
        if (a_6118.md_.get() != 1.0) {
            self.f_POSE_1039(n_6115, (if wl_6134 { ps_6122 } else { Sym(141) }), &a_6118, T_6132, &S_6116);
        }
        if !wl_6134 {
            a_6118.act_.set(Sym(1));;
        }
        if (n_6115 == Sym(69)) {
            d_6_8808 = (if (a_6118.md_.get() == 2.0) { m::abs((tx_6126 - a_6118.x_.get())) } else { 0.0 });;
            {  let t33 = (if ((a_6118.md_.get() == 2.0) && ((d_6_8808 > 6.0) || (a_6118.alt_.get() > 0.5))) { self.f_ap_1016_0(a_6118.alt_.get(), m::min(((if leave_6133 { 34 } else { 30 }) as f64), (if leave_6133 { 34.0 } else { (d_6_8808 * 0.7) })), (dt_6120 * 22.0)) } else { self.f_ap_1016_1(a_6118.alt_.get(), 0, (dt_6120 * 22.0)) }); a_6118.alt_.set(t33); };
            if (a_6118.alt_.get() > 1.5) {
                self.g_G__5783.d[4].set(1.2);;
            }
        }
        h_3_8812 = (1.0 - m::exp(((-dt_6120) * (if ((n_6115 == Sym(71)) || (n_6115 == Sym(74))) { 5.0 } else { (if (n_6115 == Sym(73)) { 4.5 } else { 7.0 }) }))));;
        if re_test("shake|sweep|stomp|hop", &self.st.str(ps_6122)) {
            h_3_8812 = (1.0 - m::exp(((-dt_6120) * 13.0)));;
        }
        i_5_8802 = 0;;
        'l3: while (i_5_8802 < 11) {
            d_7_8809 = self.g_JN_5791.get(i_5_8802);;
            if (d_7_8809 == Sym(100)) {
                j_6119.d[10].set((if wl_6134 { (j_6119.d[10].get() + ((self.g_G__5783.d[7].get() - j_6119.d[10].get()) * (1.0 - m::exp(((-dt_6120) * 22.0))))) } else { (j_6119.d[10].get() * (1.0 - m::min(1.0, (dt_6120 * 12.0)))) }));;
            } else {
                if ((d_7_8809 == Sym(102)) || (d_7_8809 == Sym(116))) {
                    { let t34 = d_7_8809; let t35 = self.f_ap_1016_0(j_6119.dg(d_7_8809), self.g_G__5783.dg(d_7_8809), (dt_6120 * 2.2)); j_6119.ds(t34, t35); };
                } else {
                    { let t36 = d_7_8809; let t37 = j_6119.dg(t36); let t38 = (t37 + ((self.g_G__5783.dg(d_7_8809) - j_6119.dg(d_7_8809)) * h_3_8812)); j_6119.ds(t36, t38);  };
                }
            }
            i_5_8802 = i_5_8802 + 1;
        }
        h_4_8813 = self.f_shore_1019_1(a_6118.x_.get(), S_6116.lv_.get());;
        d_8_8810 = self.f_clamp_2_0(((a_6118.y_.get() - h_4_8813) * 0.7), 0, 1);;
        if (n_6115 == Sym(74)) {
            i_6_8803 = (if (a_6118.md_.get() == 3.0) { (if (ps_6122 == Sym(140)) { 22.0 } else { (if (ps_6122 == Sym(154)) { 4.4 } else { (if (ps_6122 == Sym(153)) { (if (a_6118.act_.get() == Sym(189)) { 11.0 } else { 8.4 }) } else { 0.0 }) }) }) } else { ((if (ps_6122 == Sym(140)) { 10 } else { 8 }) as f64) });;
            if ((ps_6122 == Sym(153)) && (S_6116.wi_.get() == 9.0)) {
                i_6_8803 = 11.0;;
            }
            {  let t39 = self.f_ap_1016_0(a_6118.hsk_.get(), i_6_8803, (dt_6120 * 7.0)); a_6118.hsk_.set(t39); };
            a_6118.sk_.set((a_6118.hsk_.get() * d_8_8810));;
        } else {
            {  let t40 = self.f_clamp_2_1((((a_6118.y_.get() - h_4_8813) - 0.4) * 2.0), 0.0, (if (n_6115 == Sym(71)) { 5.0 } else { 2.4 })); a_6118.sk_.set(t40); };
        }
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_6761: f64 = f64::NAN;
        n_2_6761 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6761 - (i64f(m::floor(n_2_6761)) as f64));
    }

    fn f_zs_616_2(&self, x_4141: f64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_7945: i64 = 0;
        let mut y_2_7946: i64 = 0;
        x_2_7945 = i64f(m::floor(x_4141));;
        y_2_7946 = y_4142;;
        if ((((x_2_7945 < 0) || (y_2_7946 < 0)) || (x_2_7945 >= 128)) || (y_2_7946 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7946 * 136) + x_2_7945) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_show_1045(&self, n_6138: Sym, S_6139: &R<S8>, M_6140: &R<S28>) {
        let mut a_6141: R<S29> = <R<S29>>::u();
        let mut f_6142: f64 = f64::NAN;
        let mut y_6143: f64 = f64::NAN;
        let mut f_2_8816: f64 = f64::NAN;
        let mut y_2_8817: i64 = 0;
        let mut y_3_8818: f64 = f64::NAN;
        a_6141 = S_6139.A_.r().dg(n_6138);
        if (a_6141.md_.get() == 0.0) {
            return;
        }
        if ((n_6138 == Sym(74)) && (a_6141.sk_.get() > 13.0)) {
            return;
        }
        f_6142 = a_6141.fs_.get();;
        y_6143 = m::abs(f_6142);;
        self.g_aF_5770.set(((if (y_6143 > 0.8) { 1.0 } else { (if (y_6143 > 0.42) { 0.7 } else { 0.4 }) }) * ((if (f_6142 >= 0.0) { 1 } else { (-1) }) as f64)));;
        self.g_aX_5767.set(i64f(m::round((a_6141.x_.get() + a_6141.bk_.get()))));;
        self.g_aR_5768.set(((a_6141.x_.get() + a_6141.bk_.get()) - (self.g_aX_5767.get() as f64)));;
        y_2_8817 = i64f(m::round(a_6141.y_.get()));;
        self.g_aC_5771.set((if (a_6141.sk_.get() > 0.6) { (y_2_8817 + 1) } else { 99 }));;
        self.g_aY_5769.set((((y_2_8817 + 1) + i64f(m::round(a_6141.sk_.get()))) - i64f(m::round((a_6141.j_.r().d[10].get() + { let t0 = a_6141.alt_.get(); if tr(t0) { t0 } else { 0.0 } })))));;
        self.call4(self.g_DRAW_5780.dg(n_6138), &a_6141.clone(), &a_6141.j_.get(), &S_6139.clone(), &M_6140.clone(), S_6139.T_.get());
        if ((self.g_aC_5771.get() < 99) && (a_6141.j_.r().d[10].get() < 2.0)) {
            f_2_8816 = { let t1 = ({ let t2: f64 = 13.0; let t3: f64 = 8.0; let t4: f64 = 12.0; R::new(S46 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) }).dg(n_6138); if tr(t1) { t1 } else { 8.0 } };;
            y_3_8818 = (-f_2_8816);;
            'l1: while (y_3_8818 <= (f_2_8816 + ((if (n_6138 == Sym(74)) { 2 } else { 0 }) as f64))) {
                if (self.f_hsh_84_0(((y_3_8818 * 3.1) + (i64f(m::floor((S_6139.T_.get() * 2.2))) as f64))) > 0.22) {
                    self.f_zs_616_2(((self.g_aX_5767.get() as f64) + (y_3_8818 * ((if (self.g_aF_5770.get() > 0.0) { 1 } else { (-1) }) as f64))), (self.g_aC_5771.get() + (if (m::abs(y_3_8818) > (f_2_8816 - 3.0)) { (-1) } else { 0 })), M_6140.d[90].get());
                }
                y_3_8818 = y_3_8818 + 1.0;
            }
        }
        self.g_aC_5771.set(99);;
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_GRASS_1063(&self, S_6225: &R<S8>, M_6226: &R<S28>, k_6227: &R<S12>) {
        let mut i_6228: i64 = 0;
        let mut x_6229: f64 = f64::NAN;
        let mut h_6230: f64 = f64::NAN;
        let mut l_6231: f64 = f64::NAN;
        let mut w_6232: f64 = f64::NAN;
        let mut s_6233: f64 = f64::NAN;
        let mut q_6234: i64 = 0;
        let mut X_6235: f64 = f64::NAN;
        w_6232 = S_6225.wd_.get();
        i_6228 = 0;;
        'l1: while (i_6228 < 26) {
            x_6229 = (if (i_6228 < 17) { (90.0 + ((i_6228 as f64) * 2.35)) } else { (((i_6228 - 17) * 2) as f64) });;
            s_6233 = (if (i_6228 < 17) { 1.0 } else { 0.42 });;
            h_6230 = (((4.0 + (self.f_hsh_84_0(((i_6228 as f64) * 3.3)) * 5.0)) * s_6233) * self.f_clamp_2_3((0.35 + ((i_6228 as f64) * 0.12)), 0.35, 1));;
            if (i_6228 >= 17) {
                h_6230 = (2.0 + (self.f_hsh_84_0(((i_6228 as f64) * 3.3)) * 2.0));;
            }
            l_6231 = (((((((k_6227.wf_.get() * 6.0) + 0.5) * (0.45 + (0.55 * m::sin(((S_6225.wv_.get() * 0.7) - (x_6229 * 0.09)))))) * h_6230) / 8.0) * (1.0 + w_6232)) + (S_6225.P_.r().get(4) * 1.6));;
            if (S_6225.G_.r().get(3) > 0.5) {
                h_6230 = (h_6230 * 0.7);;
            }
            q_6234 = 0;
            'l2: while ((q_6234 as f64) <= h_6230) {
                X_6235 = (x_6229 + (l_6231 * m::pow(((q_6234 as f64) / m::max(h_6230, 1.0)), 1.6)));
                self.f_zr_617_7(X_6235, (63 - q_6234), (if ((q_6234 as f64) < (h_6230 * 0.5)) { 2 } else { 1 }), 1, (if ((q_6234 as f64) > (h_6230 - 1.6)) { M_6226.d[91].get() } else { M_6226.d[92].get() }));
                q_6234 = q_6234 + 1;
            }
            i_6228 = i_6228 + 1;
        }
    }

    fn f_SCENE_1064(&self, k_6236: &R<S12>, S_6237: &R<S8>, M_6238: &R<S28>) {
        let mut Q_6239: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6240: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6241: f64 = f64::NAN;
        let mut T_6242: f64 = f64::NAN;
        let mut i_6243: i64 = 0;
        let mut x_6244: i64 = 0;
        let mut y_6245: f64 = f64::NAN;
        let mut u_6246: f64 = f64::NAN;
        let mut q_6247: i64 = 0;
        let mut off_6248: bool = false;
        let mut P_6249: Arr<f64> = <Arr<f64>>::u();
        let mut G_6250: Arr<f64> = <Arr<f64>>::u();
        let mut pg_6251: f64 = f64::NAN;
        let mut j_6253: f64 = f64::NAN;
        let mut d_6254: f64 = f64::NAN;
        let mut ho_6255: f64 = f64::NAN;
        let mut up_6256: f64 = f64::NAN;
        let mut i_2_8856: i64 = 0;
        let mut i_3_8857: i64 = 0;
        let mut q_3_8859: R<S29> = <R<S29>>::u();
        let mut x_2_8860: i64 = 0;
        let mut x_3_8861: f64 = f64::NAN;
        let mut x_4_8862: i64 = 0;
        let mut u_2_8863: f64 = f64::NAN;
        let mut u_3_8864: i64 = 0;
        let mut y_2_8865: f64 = f64::NAN;
        let mut y_3_8866: i64 = 0;
        let mut y_4_8867: f64 = f64::NAN;
        let mut y_5_8868: i64 = 0;
        Q_6239 = S_6237.W_.get();
        w3_6240 = k_6236.w3_.get();
        dt_6241 = k_6236.dt_.get();
        T_6242 = S_6237.T_.get();
        off_6248 = false;
        P_6249 = S_6237.P_.get();
        G_6250 = S_6237.G_.get();
        pg_6251 = S_6237.wi_.get();
        self.g_EDGE__5816.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5730.clone());;
        {  let t0 = (1e-7 + (0.6 * self.f_smooth01_150(G_6250.get(3), 0.0, 1.0))); k_6236.sa_.set(t0); };
        let _ = self.f_hour_1018(&S_6237, w3_6240);
        S_6237.sh_.set((pg_6251 + (12.0 * S_6237.H_.get())));;
        {  let t1 = S_6237.lv_.get(); let t2 = (t1 + self.f_clamp_2_1((vgf(&self.g_LEV_5731.atf(pg_6251), S_6237.H_.get()) - S_6237.lv_.get()), ((-dt_6241) / 22.0), (dt_6241 / 14.0))); S_6237.lv_.set(t2);  };
        i_6243 = 0;;
        'l1: while (i_6243 < 12) {
            q_6247 = (if ((i_6243 as f64) == pg_6251) { 1 } else { 0 });;
            { let t3 = S_6237.Ld_.get(); let t4 = i_6243; let t5 = t3.get(t4); let t6 = (t5 + self.f_clamp_2_1(((q_6247 as f64) - S_6237.Ld_.r().get(i_6243)), ((-dt_6241) / 12.0), (dt_6241 / 12.0))); t3.set(t4, t6);  };
            { let t7 = i_6243; let t8 = self.f_smooth01_150(S_6237.Ld_.r().get(i_6243), 0.28, 1.0); P_6249.set(t7, t8); };
            { let t9 = S_6237.Gd_.get(); let t10 = i_6243; let t11 = t9.get(t10); let t12 = (t11 + self.f_clamp_2_1(((q_6247 as f64) - S_6237.Gd_.r().get(i_6243)), ((-dt_6241) / 18.0), (dt_6241 / 18.0))); t9.set(t10, t12);  };
            { let t13 = i_6243; let t14 = self.f_smooth01_150(S_6237.Gd_.r().get(i_6243), 0.3, 1.0); G_6250.set(t13, t14); };
            i_6243 = i_6243 + 1;
        }
        {  let t15 = self.f_clamp_2_0(((k_6236.wf_.get() - 0.32) * 2.6), 0, 1); S_6237.wd_.set(t15); };
        x_6244 = 84;;
        d_6254 = (if (S_6237.dfa_.get().is_nan()) { 1.0 } else { S_6237.dfa_.get() });
        ho_6255 = (((((Q_6239.get(1) + Q_6239.get(2)) + Q_6239.get(8)) + Q_6239.get(10)) + Q_6239.get(4)) + Q_6239.get(9));
        up_6256 = (11.0 - (5.0 * self.f_smooth01_150(ho_6255, 0.2, 1.0)));
        u_6246 = (ho_6255 + (Q_6239.get(11) * w3_6240[1]));;
        y_6245 = (((((up_6256 * w3_6240[0]) + (32.0 * w3_6240[1])) + (74.0 * w3_6240[2])) + ((30.0 * w3_6240[1]) * u_6246)) + ((38.0 * w3_6240[0]) * Q_6239.get(11)));;
        j_6253 = (6.0 + (7.0 * self.f_smooth01_150((1.0 - w3_6240[0]), 0.0, 0.7)));;
        if (((d_6254 > 0.2) && (y_6245 < 60.0)) && (ho_6255 < 0.97)) {
            self.f_ze_618(x_6244, y_6245, ((j_6253 + 3.6) * d_6254), ((j_6253 + 3.6) * d_6254), M_6238.d[67].get());
            self.f_ze_618(x_6244, y_6245, (j_6253 * d_6254), (j_6253 * d_6254), M_6238.d[68].get());
        }
        y_2_8865 = ((up_6256 + (54.0 * (1.0 - self.f_smooth01_150(w3_6240[2], 0.45, 1.0)))) + ((38.0 * Q_6239.get(11)) * w3_6240[2]));;
        if (((d_6254 > 0.2) && (y_2_8865 < 58.0)) && (ho_6255 < 0.97)) {
            self.f_ze_618(80, y_2_8865, (9.4 * d_6254), (9.4 * d_6254), M_6238.d[67].get());
            self.f_ze_618(80, y_2_8865, (6.0 * d_6254), (6.0 * d_6254), M_6238.d[68].get());
        }
        if !off_6248 {
            (Arr::<[f64; 4]>::of(vec![[79.0, 29.0, 0.0, 6.0], [15.0, 29.0, 1.0, 6.0], [64.0, 10.0, 2.0, 6.0], [14.0, 29.0, 1.0, 3.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut d_6257: [f64; 4] = b0_; let mut i_6258: i64 = b1_;         let mut a_6259: f64 = f64::NAN;
        a_6259 = Q_6239.getf(d_6257[3]);
        if (a_6259 < 0.03) {
            return;
        }
        self.f_fcl_1046(i64f(m::round(((d_6257[0] + (vg(&([6.0, 7.0, 9.0, 5.0]), i_6258) * m::sin(((T_6242 * vg(&([0.11, 0.085, 0.06, 0.05]), i_6258)) + ((i_6258 * 2) as f64))))) + ((1.0 - self.f_smooth01_150(a_6259, 0.0, 1.0)) * ((if (d_6257[0] > 58.0) { 92 } else { (-92) }) as f64))))), d_6257[1], &self.g_FCL_5799.getf(d_6257[2]), &M_6238);
 });
            if (Q_6239.get(5) > 0.03) {
                (Arr::<[f64; 5]>::of(vec![[21.0, 24.0, 5.5, 45.0, 3.0], [26.0, 18.0, 7.0, 150.0, 19.0], [22.0, 17.0, 6.0, 112.0, 41.0], [30.0, 15.0, 4.5, 90.0, 57.0], [25.0, 16.0, 6.5, 5.0, 77.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut d_6260: [f64; 5] = b0_;         self.f_streak_1048(i64f(m::round(((((d_6260[3] + (T_6242 * d_6260[2])) % 190.0) - 30.0) - ((1.0 - self.f_smooth01_150(Q_6239.get(5), 0.0, 1.0)) * 200.0)))), d_6260[0], d_6260[1], d_6260[4], T_6242, &M_6238);
 });
            }
            self.f_CLOUDS_1049(&Q_6239, T_6242, &M_6238);
        }
        {  let t16 = S_6237.mi_.get(); let t17 = (t16 + (dt_6241 * (1.6 + (k_6236.wf_.get() * 6.0)))); S_6237.mi_.set(t17);  };
        u_2_8863 = Q_6239.get(7);;
        if (u_2_8863 > 0.02) {
            (Arr::<[f64; 4]>::of(vec![[M_6238.d[78].get(), 33.0, 1.0, 0.0], [M_6238.d[79].get(), 39.0, (-0.7), 60.0], [M_6238.d[80].get(), 44.0, 1.4, 120.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut m_6261: [f64; 4] = b0_;         let mut v_6262: f64 = f64::NAN;
        let mut top_6263: i64 = 0;
        x_2_8860 = 0;;
        'l2: while (x_2_8860 < 128) {
            v_6262 = (((x_2_8860 as f64) - (S_6237.mi_.get() * m_6261[2])) + m_6261[3]);
            top_6263 = i64f(m::round((((m_6261[1] + ((1.0 - u_2_8863) * 28.0)) - (1.7 * m::sin((v_6262 * 0.047)))) - (1.1 * m::sin(((v_6262 * 0.101) + 1.0))))));
            y_3_8866 = top_6263;;
            'l3: while (y_3_8866 < 51) {
                self.f_zs_616_0(x_2_8860, y_3_8866, m_6261[0]);
                y_3_8866 = y_3_8866 + 1;
            }
            x_2_8860 = x_2_8860 + 1;
        }
 });
        }
        self.f_POOL_1061(&S_6237, &M_6238);
        self.f_BURROW_1060(&M_6238);
        self.f_SLAB_1059(&M_6238);
        self.f_TREE_1052(&S_6237, &M_6238, &k_6236);
        i_2_8856 = 0;;
        'l4: while (i_2_8856 < 10) {
            self.f_who_1043(self.st.char_at(self.g_ORD_5789, (i_2_8856 as f64)), &S_6237, &k_6236);
            i_2_8856 = i_2_8856 + 1;
        }
        i_3_8857 = 0;;
        'l5: while (i_3_8857 < 10) {
            self.f_show_1045(self.st.char_at(self.g_ORD_5789, (i_3_8857 as f64)), &S_6237, &M_6238);
            i_3_8857 = i_3_8857 + 1;
        }
        {  let t18 = self.f_ap_1016_1(S_6237.fe_.get(), (if (((pg_6251 == 5.0) && !tr(S_6237.H_.get())) && (S_6237.A_.r().d[2].r().md_.get() == 3.0)) { 1 } else { 0 }), (dt_6241 / 2.5)); S_6237.fe_.set(t18); };
        if (S_6237.fe_.get() > 0.01) {
            q_3_8859 = S_6237.A_.r().d[2].get();;
            x_3_8861 = (q_3_8859.x_.get() + (17.0 * q_3_8859.dir_.get()));;
            {  let t19 = S_6237.fx_.get(); let t20 = (t19 + ((x_3_8861 - S_6237.fx_.get()) * m::min(1.0, (dt_6241 * 2.4)))); S_6237.fx_.set(t20);  };
            if ((S_6237.fe_.get() < 0.05) && (S_6237.fe_.get() > 0.0)) {
                S_6237.fx_.set(-8.0);;
            }
            y_4_8867 = ((36.0 + (3.0 * m::sin((T_6242 * 2.1)))) - (34.0 * (1.0 - S_6237.fe_.get())));;
            x_4_8862 = i64f(m::round((S_6237.fx_.get() + (if ((S_6237.fe_.get() < 1.0) && (q_3_8859.md_.get() != 3.0)) { ((1.0 - S_6237.fe_.get()) * 90.0) } else { 0.0 }))));;
            y_5_8868 = i64f(m::round(y_4_8867));;
            u_3_8864 = (if (m::sin((T_6242 * 2.6)) > 0.0) { 1 } else { 0 });;
            (Arr::<[f64; 2]>::of(vec![[-3.0, ((1 + u_3_8864) as f64)], [-2.0, (u_3_8864 as f64)], [-1.0, 0.0], [0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, (((-1) + (1 - u_3_8864)) as f64)], [4.0, (((-1) - u_3_8864) as f64)]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6264: [f64; 2] = b0_; let mut i_6265: i64 = b1_;         self.f_zr_617_6(((x_4_8862 as f64) + p_6264[0]), ((y_5_8868 as f64) + p_6264[1]), 1, (if ((i_6265 > 1) && (i_6265 < 6)) { 3 } else { 2 }), M_6238.d[7].get());
 });
            self.f_zr_617_4((x_4_8862 - 5), ((y_5_8868 + 2) + u_3_8864), 2, 1, M_6238.d[12].get());
        }
        self.f_GRASS_1063(&S_6237, &M_6238, &k_6236);
    }

    fn f_anon_1120(&self, k_6557: &R<S12>, S_6558: &R<S8>, M_6559: &R<S28>) {
        self.f_SCENE_1064(&k_6557, &S_6558, &M_6559);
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
        let mut cx_2_8095: i64 = 0;
        let mut cy_2_8096: i64 = 0;
        let mut col_2_8097: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8100: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8095 = i64f(m::round(cx_4487));;
        cy_2_8096 = i64f(m::round(cy_4488));;
        col_2_8097 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8096 - r_4489));
        y1_4493 = 63.min((cy_2_8096 + r_4489));
        x0_4494 = 0.max((cx_2_8095 - r_4489));
        x1_4495 = 127.min((cx_2_8095 + r_4489));
        R_4496 = (col_2_8097.get(0) * a_4490);
        G_4497 = (col_2_8097.get(1) * a_4490);
        Q_4498 = (col_2_8097.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8095) * (x_4499 - cx_2_8095)) + ((y_4500 - cy_2_8096) * (y_4500 - cy_2_8096)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8100 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8100))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8100))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8100))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_PCOL_1017(&self, nm_5872: Sym, S_5873: &R<S8>, w3_5874: [f64; 3]) -> Arr<f64> {
        let mut i_5875: i64 = 0;
        let mut h_5876: i64 = 0;
        let mut r_5877: [f64; 3] = <[f64; 3]>::u();
        let mut c_5878: Arr<f64> = <Arr<f64>>::u();
        let mut s_5879: f64 = f64::NAN;
        let mut w_5880: f64 = f64::NAN;
        r_5877 = [0.0, 0.0, 0.0];
        s_5879 = 0.0;
        i_5875 = 0;;
        'l1: while (i_5875 < 12) {
            if (S_5873.W_.r().get(i_5875) > 0.02) {
                h_5876 = 0;;
                'l2: while (h_5876 < 3) {
                    'c2: {
                        w_5880 = (S_5873.W_.r().get(i_5875) * vg(&w3_5874, h_5876));;
                        if (w_5880 < 0.01) {
                            break 'c2;
                        }
                        c_5878 = self.f_C_1(&((self.g_pal_5761.dg(self.g_WXN_4055.get(i_5875))).dg(nm_5872)).get(h_5876));;
                        {  let t0 = r_5877[0]; let t1 = (t0 + (c_5878.get(0) * w_5880)); r_5877[0] = t1;  };
                        {  let t2 = r_5877[1]; let t3 = (t2 + (c_5878.get(1) * w_5880)); r_5877[1] = t3;  };
                        {  let t4 = r_5877[2]; let t5 = (t4 + (c_5878.get(2) * w_5880)); r_5877[2] = t5;  };
                        s_5879 = (s_5879 + w_5880);;
                    }
                    h_5876 = h_5876 + 1;
                }
            }
            i_5875 = i_5875 + 1;
        }
        return Arr::<f64>::of(vec![(r_5877[0] / s_5879), (r_5877[1] / s_5879), (r_5877[2] / s_5879)]);
    }

    fn f_anon_1085(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[52].get(), 1);;
    }

    fn f_anon_1086(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[53].get(), 1);;
    }

    fn f_anon_1087(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[54].get(), 1);;
    }

    fn f_anon_1088(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[55].get(), 1);;
    }

    fn f_anon_1089(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[56].get(), 2);;
    }

    fn f_anon_1090(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[57].get(), 2);;
    }

    fn f_anon_1091(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[58].get(), 2);;
    }

    fn f_anon_1092(&self, M_6381: &R<S28>) {
        self.g_GND_5819.r().setif(M_6381.d[59].get(), 2);;
    }

    fn f_anon_1093(&self, M_6381: &R<S28>) {
        self.g_SKYM_5821.r().setif(M_6381.d[60].get(), 2);;
    }

    fn f_anon_1094(&self, M_6381: &R<S28>) {
        self.g_SKYM_5821.r().setif(M_6381.d[61].get(), 2);;
    }

    fn f_anon_1095(&self, M_6381: &R<S28>) {
        self.g_SKYM_5821.r().setif(M_6381.d[62].get(), 2);;
    }

    fn f_anon_1096(&self, M_6381: &R<S28>) {
        self.g_SKYM_5821.r().setif(M_6381.d[63].get(), 2);;
    }

    fn f_anon_1097(&self, M_6381: &R<S28>) {
        self.g_SKYM_5821.r().setif(M_6381.d[64].get(), 2);;
    }

    fn f_blend_1070(&self, o_6267: i64, c_6268: &Arr<f64>, a_6269: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6267; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6268.get(0) - (l_g_fb_5.geti(o_6267) as f64)) * a_6269)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6267 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6268.get(1) - (l_g_fb_5.geti((o_6267 + 1)) as f64)) * a_6269)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6267 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6268.get(2) - (l_g_fb_5.geti((o_6267 + 2)) as f64)) * a_6269)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_CAP_1071(&self, c_6270: &Arr<f64>, u_6271: f64) {
        let mut x_6272: i64 = 0;
        let mut y_6273: i64 = 0;
        let mut i_6274: i64 = 0;
        let mut q_6275: i64 = 0;
        let mut d_6276: f64 = f64::NAN;
        let mut a_6277: f64 = f64::NAN;
        y_6273 = 12;; i_6274 = self.f_pI_615_0(0, 12);;
        'l1: while (y_6273 < 58) {
            x_6272 = 0;;
            'l2: while (x_6272 < 128) {
                'c2: {
                    q_6275 = self.g_B_4029.r().geti(i_6274);;
                    if !(self.g_CAP_5817.r().geti(q_6275) != 0) {
                        break 'c2;
                    }
                    d_6276 = self.g_DD_4030.r().get(q_6275);;
                    a_6277 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6274 - 136))) < (d_6276 - 0.02)) { 0.9 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6274 - (2 * 136)))) < (d_6276 - 0.02)) { 0.45 } else { 0.0 }) });;
                    if tr(a_6277) {
                        self.f_blend_1070((((y_6273 * 128) + x_6272) * 3), &c_6270, (a_6277 * u_6271));
                    }
                }
                x_6272 = x_6272 + 1; i_6274 = i_6274 + 1;
            }
            y_6273 = y_6273 + 1; i_6274 = (i_6274 + (136 - 128));;
        }
    }

    fn f_inZone_140(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7015: i64 = 0;
        let mut y_2_7016: i64 = 0;
        x_2_7015 = x_1314;;
        y_2_7016 = y_1315;;
        return (((((x_2_7015 >= 0) && (y_2_7016 >= 0)) && (x_2_7015 < 128)) && (y_2_7016 < 64)) && (l_g_ZONE_130.geti(((y_2_7016 * 128) + x_2_7015)) == 1));
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6620: i64 = 0;
        let mut y_2_6621: i64 = 0;
        let mut c_2_6622: Arr<f64> = <Arr<f64>>::u();
        x_2_6620 = x_367;;
        y_2_6621 = y_368;;
        if (((((x_2_6620 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6620 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6621 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6621 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6622 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6621 * 128) + x_2_6620) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6622.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6622.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6622.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6622.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6622.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6622.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625_0(&self, x_4203: i64, y_4204: i64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_7969: i64 = 0;
        let mut y_2_7970: i64 = 0;
        x_2_7969 = x_4203;;
        y_2_7970 = y_4204;;
        if (((((x_2_7969 >= 0) && (y_2_7970 >= 0)) && (x_2_7969 < 128)) && (y_2_7970 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7969, y_2_7970)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_7969, y_2_7970, &col_4206, a_4207);
        }
    }

    fn f_pins_650(&self, k_4462: &R<S12>, S_4463: &R<S8>, m_4464: f64, n_4465: i64, seed_4466: i64, y1_4467: i64, col_4468: &Arr<f64>) {
        let mut a_4469: f64 = f64::NAN;
        let mut r_4470: RngF = <RngF>::u();
        let mut i_4471: i64 = 0;
        let mut x_4472: i64 = 0;
        let mut y_4473: i64 = 0;
        let mut b_4474: f64 = f64::NAN;
        a_4469 = (self.f_clamp_2_0(((0.08 - k_4462.el_.get()) * 3.0), 0, 1) * (1.0 - S_4463.cl_.get()));
        r_4470 = RngF::of((seed_4466 as f64));
        if (a_4469 < 0.03) {
            return;
        }
        i_4471 = 0;;
        'l1: while (i_4471 < n_4465) {
            'c1: {
                x_4472 = i64f(m::floor((r_4470.clone().next() * 128.0)));
                y_4473 = i64f(m::floor((r_4470.clone().next() * (y1_4467 as f64))));
                b_4474 = r_4470.clone().next();
                if (self.f_inZone_140(x_4472, y_4473) && (b_4474 < 0.6)) {
                    break 'c1;
                }
                self.f_pm_625_0(x_4472, y_4473, m_4464, &{ let t0 = col_4468.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 240.0, 208.0]) } }, ((a_4469 * (0.45 + (0.5 * b_4474))) * (0.75 + (0.25 * m::sin(((S_4463.T_.get() * 0.7) + (b_4474 * 40.0)))))));
            }
            i_4471 = i_4471 + 1;
        }
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_6761: f64 = f64::NAN;
        n_2_6761 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6761 - (i64f(m::floor(n_2_6761)) as f64));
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
        let mut xf_2_6762: f64 = f64::NAN;
        let mut yf_2_6763: f64 = f64::NAN;
        xi_795 = i64f(m::floor(x_793));
        yi_796 = i64f(m::floor(y_794));
        xf_797 = (x_793 - (xi_795 as f64));
        yf_798 = (y_794 - (yi_796 as f64));
        xf_2_6762 = ((xf_797 * xf_797) * (3.0 - (2.0 * xf_797)));;
        yf_2_6763 = ((yf_798 * yf_798) * (3.0 - (2.0 * yf_798)));;
        a_799 = self.f_hsh_84_1((xi_795 + (yi_796 * 57)));
        b_800 = self.f_hsh_84_1(((xi_795 + 1) + (yi_796 * 57)));
        c_801 = self.f_hsh_84_1((xi_795 + ((yi_796 + 1) * 57)));
        d_802 = self.f_hsh_84_1(((xi_795 + 1) + ((yi_796 + 1) * 57)));
        return (((a_799 + ((b_800 - a_799) * xf_2_6762)) + ((c_801 - a_799) * yf_2_6763)) + (((((a_799 - b_800) - c_801) + d_802) * xf_2_6762) * yf_2_6763));
    }

    fn f_wfbm_86(&self, x_803: f64, y_804: f64) -> f64 {
        return (((self.f_wnoise_85(x_803, y_804) * 0.55) + (self.f_wnoise_85(((x_803 * 2.1) + 5.2), ((y_804 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_85(((x_803 * 4.3) + 9.1), ((y_804 * 4.3) + 3.7)) * 0.15));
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
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(311)) { 1.0 } else { (if (c_3777.size_.get() == Sym(312)) { 0.66 } else { (if (c_3777.size_.get() == Sym(313)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7774: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7774 = (K_3783 - 1);;
        'l2: while (i_2_7774 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7774) * ((i_2_7774 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7774);;
            o_3795.set(i_2_7774, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7774 = i_2_7774 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(314) } };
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
        let mut j_2_7758: i64 = 0;
        let mut f_2_7759: f64 = f64::NAN;
        let mut g_2_7760: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7759 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7760 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7758 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7759)) + (l_g_NZ_3703.get((a_3745 + j_2_7758)) * f_2_7759)) * (1.0 - g_2_7760)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7759)) + (l_g_NZ_3703.get((b_3746 + j_2_7758)) * f_2_7759)) * g_2_7760));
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
        let mut y_2_7777: i64 = 0;
        let mut y_3_7778: i64 = 0;
        let mut y_4_7779: i64 = 0;
        let mut y_5_7780: i64 = 0;
        let mut y_6_7781: i64 = 0;
        let mut x_3_7783: i64 = 0;
        let mut x_4_7784: i64 = 0;
        let mut x_5_7785: i64 = 0;
        let mut d_3_7787: f64 = f64::NAN;
        let mut c_3_7789: i64 = 0;
        let mut c_4_7790: i64 = 0;
        let mut c_5_7791: i64 = 0;
        let mut b_3_7793: f64 = f64::NAN;
        let mut a_3_7795: f64 = f64::NAN;
        let mut a_4_7796: f64 = f64::NAN;
        let mut i_3_7798: i64 = 0;
        let mut i_4_7799: i64 = 0;
        let mut i_5_7800: i64 = 0;
        let mut p_3_7802: i64 = 0;
        let mut p_4_7803: f64 = f64::NAN;
        let mut j_3_7805: i64 = 0;
        let mut j_4_7806: i64 = 0;
        let mut q_3_7808: i64 = 0;
        let mut q_4_7809: f64 = f64::NAN;
        let mut g_3_7811: i64 = 0;
        let mut g_4_7812: f64 = f64::NAN;
        let mut g_5_7813: f64 = f64::NAN;
        let mut g_6_7814: f64 = f64::NAN;
        let mut g_7_7815: f64 = f64::NAN;
        let mut g_8_7816: f64 = f64::NAN;
        let mut e_3_7818: f64 = f64::NAN;
        let mut e_4_7819: R<S49> = <R<S49>>::u();
        let mut hi_3_7822: f64 = f64::NAN;
        let mut lo_3_7824: f64 = f64::NAN;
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
                g_3_7811 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_7811, (a_3813 / d_3816));;
                    H_3822.set(g_3_7811, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_7811, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_7818 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_7818 > 1.01) {
            i_3_7798 = 0;;
            'l5: while (i_3_7798 < A_3821.len()) {
                { let t0 = i_3_7798; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_7798) - 0.45) * e_3_7818)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7798; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_7798) - 0.4) * e_3_7818)), 0, 1); U_3823.set(t2, t3); };
                i_3_7798 = i_3_7798 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S48 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S49>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7783 = 0;;
        'l6: while (x_3_7783 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7783; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7783; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7777 = 0;;
            'l7: while (y_2_7777 < h_3806) {
                if (A_3821.get(((((y_2_7777 + 1) * s_3807) + x_3_7783) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7783) < 0) {
                        m_3824.ty_.r().seti(x_3_7783, y_2_7777);;
                    }
                    m_3824.by_.r().seti(x_3_7783, y_2_7777);;
                }
                y_2_7777 = y_2_7777 + 1;
            }
            x_3_7783 = x_3_7783 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S49>>::of(vec![]));;
        i_4_7799 = 0;;
        'l8: while (i_4_7799 < 2) {
            c_3_7789 = 0;; y_3_7778 = 1;;
            'l9: while (y_3_7778 <= h_3806) {
                if (A_3821.get(((y_3_7778 * s_3807) + (if (i_4_7799 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7789 = c_3_7789 + 1;
                }
                y_3_7778 = y_3_7778 + 1;
            }
            q_3_7808 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7799; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7789 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_7789 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7819 = R::new(S49 { p_: JC::new(Ta::<i32>::new(((q_3_7808 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7808 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7808 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7808 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_7819.clone());
            d_3_7787 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7799 * 40) as f64));;
            x_4_7784 = 0;;
            'l10: while (x_4_7784 < q_3_7808) {
                u_3802 = (((x_4_7784 as f64) + 0.5) / (q_3_7808 as f64));;
                j_3_7805 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7784 as f64) * 1.35)))));;
                if (i_4_7799 != 0) {
                    j_3_7805 = ((w_3805 - 1) - j_3_7805);;
                }
                g_4_7812 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7795 = self.f_cl_590_1((m::pow(g_4_7812, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7784 as f64) * 0.17) / sx_3803) + d_3_7787), 3.0) * 2.0) + self.f_nz_591(((((x_4_7784 as f64) * 0.45) / sx_3803) + d_3_7787), 9.0))))), 0.05, 1);;
                a_4_7796 = (1.0 - ((1.0 - a_3_7795) * m::min(1.0, ((x_4_7784 as f64) / 3.0))));;
                b_3_7793 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7784 as f64) * 0.09) / sx_3803) + d_3_7787), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7779 = (h_3806 - 1);;
                'l11: while (y_4_7779 >= 0) {
                    if (A_3821.get(((((y_4_7779 + 1) * s_3807) + j_3_7805) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7779 as f64);;
                        }
                        lo_3826 = (y_4_7779 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7779 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7779 = y_4_7779 - 1;
                }
                if ((x_4_7784 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7784 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_7819.m_.r().set(x_4_7784, (0.85 * m::min(1.0, (((x_4_7784 + 1) as f64) / 4.0))));;
                y_5_7780 = 0;;
                'l12: while (y_5_7780 < h_3806) {
                    'c12: {
                        g_5_7813 = (b_3_7793 + ((((y_5_7780 as f64) + 0.5) - b_3_7793) / (if ((y_5_7780 as f64) < b_3_7793) { a_4_7796 } else { (0.2 + (0.8 * a_4_7796)) })));;
                        p_3_7802 = i64f(m::floor(g_5_7813));;
                        if (((p_3_7802 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7802 > (-5))) {
                            p_3_7802 = 0;;
                        }
                        c_4_7790 = ((y_5_7780 * q_3_7808) + x_4_7784);;
                        if ((p_3_7802 < 0) || (p_3_7802 >= h_3806)) {
                            e_4_7819.k_.r().seti(c_4_7790, 0);;
                            break 'c12;
                        }
                        e_4_7819.p_.r().seti(c_4_7790, ((p_3_7802 * w_3805) + j_3_7805));;
                        g_6_7814 = ((0.5 + (self.f_nz_591((((((x_4_7784 as f64) * 0.1) / sx_3803) + ((y_5_7780 as f64) * 0.05)) + d_3_7787), ((((y_5_7780 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7784 as f64) * 0.31) / sx_3803) + d_3_7787), ((((y_5_7780 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_7819.k_.get(); let t15 = c_4_7790; let t16 = self.f_cl_590_0((((g_6_7814 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7802 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_7819.k_.get(); let t18 = c_4_7790; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7784 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7815 = self.f_cl_590_0((((p_3_7802 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_7819.v_.get(); let t22 = c_4_7790; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7815)) + (0.4 * self.f_nz_591(((((x_4_7784 as f64) * 0.13) / sx_3803) + d_3_7787), ((((y_5_7780 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7799 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7780 = y_5_7780 + 1;
                }
                x_4_7784 = x_4_7784 + 1;
            }
            i_4_7799 = i_4_7799 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7800 = 0;;
        'l13: while (i_5_7800 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7800)) {
                y_6_7781 = 0;;
                'l14: while (y_6_7781 < h_3806) {
                    'c14: {
                        x_5_7785 = 0;;
                        'l15: while ((x_5_7785 < w_3805) && (A_3821.get((((y_6_7781 + 1) * s_3807) + (if (i_5_7800 != 0) { (w_3805 - x_5_7785) } else { (x_5_7785 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7781 * w_3805) + (if (i_5_7800 != 0) { ((w_3805 - 1) - x_5_7785) } else { x_5_7785 })), 1);;
                            x_5_7785 = x_5_7785 + 1;
                        }
                        if (x_5_7785 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7806 = 0;;
                        'l16: while ((j_4_7806 < 26) && ((x_5_7785 + j_4_7806) < w_3805)) {
                            c_5_7791 = (if (i_5_7800 != 0) { (((w_3805 - 1) - x_5_7785) - j_4_7806) } else { (x_5_7785 + j_4_7806) });;
                            g_8_7816 = ((0.45 + (self.f_nz_591(((((c_5_7791 as f64) * 0.09) / sx_3803) + ((i_5_7800 * 40) as f64)), ((((y_6_7781 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7791 as f64) * 0.3) / sx_3803), ((((y_6_7781 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7781 * w_3805) + c_5_7791); let t26 = m::max(m_3824.F_.r().get(((y_6_7781 * w_3805) + c_5_7791)), (1.0 - self.f_cl_590_0((((j_4_7806 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_7816, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7781 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7791 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_7781 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7806 = j_4_7806 + 1;
                        }
                    }
                    y_6_7781 = y_6_7781 + 1;
                }
            }
            i_5_7800 = i_5_7800 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7803 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_7809 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7803) + (((v3_3801 - 0.5) * q_4_7809) * 0.4)));;
        lo_3_7824 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_7822 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_7824 = { let a_ = f_3796.rest_.get(); hi_3_7822 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_7824, hi_3_7822))) as f64); f_3796.rest_.set(t27); };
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
        let mut w_2_7825: f64 = f64::NAN;
        let mut p_2_7826: i64 = 0;
        let mut p_3_7827: f64 = f64::NAN;
        let mut p_4_7828: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7829: i64 = 0;
        let mut a_3_7830: f64 = f64::NAN;
        let mut u_2_7831: f64 = f64::NAN;
        let mut u_3_7832: f64 = f64::NAN;
        let mut u_4_7833: f64 = f64::NAN;
        let mut i_3_7835: i64 = 0;
        let mut k_3_7837: f64 = f64::NAN;
        let mut k_4_7838: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7825 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_7825 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7825) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_7825);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_7825);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_7825 < 0.004)) {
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
        if ((w_2_7825 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_7825 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_7829 = 0;;
            'l1: while (a_2_7829 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_7829 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_7826 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_7826 > 0) && ((p_2_7826 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_7826) - m_3838.ty_.r().geti(p_2_7826)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7829 = a_2_7829 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_7827 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_7827) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_7827) as f64)) + (((m_3838.by_.r().getif(p_3_7827) - m_3838.ty_.r().getif(p_3_7827)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_7830 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_7828 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_7828 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7835 = 0;;
            'l2: while (i_3_7835 < p_4_7828.len()) {
                'c2: {
                    u_2_7831 = (f_3830.ub_.get() - p_4_7828.at(i_3_7835)[0]);;
                    if (u_2_7831 < 0.0) {
                        break 'c2;
                    }
                    u_3_7832 = ((if (u_2_7831 < 0.07) { (u_2_7831 / 0.07) } else { m::exp(((-(u_2_7831 - 0.07)) * 4.2)) }) * p_4_7828.at(i_3_7835)[1]);;
                    if (u_3_7832 >= a_3_7830) {
                        a_3_7830 = u_3_7832;;
                        {  let t16 = ((if (((i_3_7835 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_7835) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_7835 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_7835 = i_3_7835 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_7833 = ((f_3830.ub_.get() - p_4_7828.at(1)[0]) - 0.03);;
                k_3_7837 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_7833 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_7833 < k_3_7837) { 1.0 } else { m::exp(((-(u_4_7833 - k_3_7837)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7838 = (self.f_cl_590_0(((w_2_7825 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_7830 < 0.02) { 1e-9 } else { (a_3_7830 * k_4_7838) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7838)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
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
        let mut u_2_7855: f64 = f64::NAN;
        let mut u_4_7857: f64 = f64::NAN;
        let mut n_2_7859: i64 = 0;
        let mut n_3_7860: i64 = 0;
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
                n_2_7859 = 0;;
                'l3: while (n_2_7859 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_7859), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_7859) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_7859) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_7859) * hw_3877[2])));;
                    n_2_7859 = n_2_7859 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_7855 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_7855)) + (self.f_lum_601(&b_3886) * u_2_7855)));;
                    n_3_7860 = 0;;
                    'l4: while (n_3_7860 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_7860) * (1.0 - u_2_7855)) + (b_3886.get(n_3_7860) * u_2_7855)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_7860); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_7860))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_7860 = n_3_7860 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_7857 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_7857)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_7857)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_7857)));;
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
        let mut q_2_7842: f64 = f64::NAN;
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
                    q_2_7842 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_7842) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_7842 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_7842 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_7842 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_7842) * a_3862) + (H_3849.getf((q_2_7842 + 1.0)) * b_3863)) + (H_3849.getf((q_2_7842 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_7842 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_7842) * a_3862) + (U_3850.getf((q_2_7842 + 1.0)) * b_3863)) + (U_3850.getf((q_2_7842 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_7842 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut lean_2_7878: f64 = f64::NAN;
        let mut run_2_7879: i64 = 0;
        let mut x_3_7881: i64 = 0;
        let mut k_3_7883: i64 = 0;
        let mut k_4_7884: f64 = f64::NAN;
        let mut k_5_7885: i64 = 0;
        let mut k_6_7886: i64 = 0;
        let mut k_7_7887: i64 = 0;
        let mut y0_3_7889: f64 = f64::NAN;
        let mut g_3_7891: f64 = f64::NAN;
        let mut n_3_7893: f64 = f64::NAN;
        let mut y_3_7896: f64 = f64::NAN;
        let mut y_4_7897: i64 = 0;
        let mut v_3_7899: f64 = f64::NAN;
        let mut v_4_7900: f64 = f64::NAN;
        let mut xx_2_7901: f64 = f64::NAN;
        let mut d_2_7902: i64 = 0;
        let mut i_3_7904: i64 = 0;
        let mut bn_3_7906: i64 = 0;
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
        x_3_7881 = best_3939;;
        k_3_7883 = (x_3_7881 - X_3915);;
        y0_3_7889 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_7883) as f64));;
        g_3_7891 = self.f_gnd_603_0(&f_3914, x_3_7881);;
        f_3914.bx_.set((x_3_7881 as f64));;
        f_3914.by_.set(y0_3_7889);;
        n_3_7893 = (g_3_7891 - y0_3_7889);;
        lean_2_7878 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_7899 = 0.0;;
        run_2_7879 = 0;;
        xx_3941 = (x_3_7881 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_7896 = (y0_3_7889 - 3.0);;
        'l3: while (y_3_7896 < g_3_7891) {
            if ({ let o_ = run_2_7879; run_2_7879 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_7881 as f64))) > (3.0 + (n_3_7893 * 0.2))) { (if (xx_3941 > (x_3_7881 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_7884 = self.f_R_607(sd_3920, &r_3931);;
                v_3_7899 = (((d_3928 as f64) * (if (k_4_7884 < 0.3) { 0.2 } else { (if (k_4_7884 < 0.65) { 0.5 } else { (if (k_4_7884 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7878);;
                run_2_7879 = (if ((v_3_7899 * v_3_7899) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_7899), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_7885 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_7896, (if (y_3_7896 < y0_3_7889) { (0.35 + (0.2 * ((y_3_7896 - y0_3_7889) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_7885 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_7885 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_7885) {
                    self.f_put_606(bn_3932, y_3_7896, (if (y_3_7896 < y0_3_7889) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_7885 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_7896, v_3_7899]);
            y_3_7896 = y_3_7896 + 1.0;
        }
        bn_3_7906 = (if (n_3_7893 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_7904 = 0;;
        'l5: while (i_3_7904 < bn_3_7906) {
            'c5: {
                k_6_7886 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7904 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_7906 as f64))) * n_3_7893))));;
                if (k_6_7886 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_7886)[0];;
                by_3934 = S_3937.at(k_6_7886)[1];;
                d_2_7902 = (if ((i_3_7904 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_7902 = (-d_2_7902);;
                }
                len_3935 = m::min(((g_3_7891 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_7893)))) as f64));;
                v_4_7900 = ((d_2_7902 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_7901 = (bx_3933 + (d_2_7902 as f64));;
                y_4_7897 = 1;;
                'l6: while ((y_4_7897 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_7901)), (by_3934 + (y_4_7897 as f64)), (0.72 - ((0.5 * (y_4_7897 as f64)) / len_3935)), &f_3914);
                    k_7_7887 = i64f(m::round(xx_2_7901));;
                    xx_2_7901 = (xx_2_7901 + (v_4_7900 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_7901)) - k_7_7887)).abs() > 1) && ((y_4_7897 as f64) < len_3935)) {
                        self.f_put_606((k_7_7887 + d_2_7902), (by_3934 + (y_4_7897 as f64)), (0.66 - ((0.5 * (y_4_7897 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_7897 = y_4_7897 + 1;
                }
            }
            i_3_7904 = i_3_7904 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S22>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6609: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6609 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6609; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6609) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6609 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6609 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6609 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6609 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_7914: f64 = f64::NAN;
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
                    q_2_7914 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_7914)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_7914)), (hb_3965 + ((246.0 - hb_3965) * q_2_7914)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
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
        let mut e_2_7916: f64 = f64::NAN;
        let mut R_2_7917: f64 = f64::NAN;
        let mut x_3_7920: f64 = f64::NAN;
        let mut x_4_7921: f64 = f64::NAN;
        let mut v_3_7923: f64 = f64::NAN;
        let mut v_4_7924: f64 = f64::NAN;
        let mut v_5_7925: f64 = f64::NAN;
        let mut v_6_7926: f64 = f64::NAN;
        let mut v_7_7927: f64 = f64::NAN;
        let mut v_8_7928: f64 = f64::NAN;
        let mut y_3_7930: f64 = f64::NAN;
        let mut y_4_7931: f64 = f64::NAN;
        let mut E_2_7933: R<S49> = <R<S49>>::u();
        let mut q_2_7934: f64 = f64::NAN;
        let mut p_3_7936: f64 = f64::NAN;
        let mut j_3_7939: f64 = f64::NAN;
        let mut i_3_7943: f64 = f64::NAN;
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
            R_2_7917 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_7923 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_7917);;
                if (v_3_7923 > 0.0) {
                    v_3_7923 = (v_3_7923 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_7923) * v_3_7923)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_7930 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_7930 < h_3985) && ((y_3_7930 + Y_3987) < f_3974.y1_.get())) && ((y_3_7930 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_7930 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7920 = xa_4000;;
            'l4: while (x_3_7920 < xb_4001) {
                'c4: {
                    e_2_7916 = 0.0;;
                    if ((x_3_7920 < 0.0) || (x_3_7920 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_7920 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_7920 < 0.0) { (((y_3_7930 * L_4006) - 1.0) - x_3_7920) } else { (((y_3_7930 * M_4007) + x_3_7920) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_7916 = E_4005.m_.r().getf((if (x_3_7920 < 0.0) { (-1.0 - x_3_7920) } else { (x_3_7920 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_7930 * w_3984) + x_3_7920);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_7920 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_7920));;
                            } else {
                                if (x_3_7920 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_7920 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_7930 + Y_3987) * bw_3976) + x_3_7920) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_7924 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_7916 != 0.0) {
                        v_4_7924 = (v_4_7924 + ((E_4005.v_.r().getf(q_3997) - v_4_7924) * e_2_7916));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_7920 + 50.0)) * m_3982.gy_.r().getf(y_3_7930));;
                        v_4_7924 = (v_4_7924 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_7924))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_7925 = ((((i64f(m::floor(((v_4_7924 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_7925 > 7.99) && (F_4002 == 0.0)) {
                            v_5_7925 = 7.99;;
                        }
                        k_3996 = (v_5_7925 - ((i32f(v_5_7925) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_7925) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_7924) | i32i(0));;
                        v_4_7924 = (v_4_7924 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_7924 } else { (if (v_4_7924 > 0.68) { ((v_4_7924 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7926 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_7926 = (v_6_7926 + ((hz_4010.get(0) - v_6_7926) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_7926 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_7927 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_7927 = (v_7_7927 + ((hz_4010.get(1) - v_7_7927) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_7927 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_7928 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_7928 = (v_8_7928 + ((hz_4010.get(2) - v_8_7928) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_7928 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_7920 = x_3_7920 + 1.0;
            }
            y_3_7930 = y_3_7930 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_7931 = f_3974.y0_.get();;
            'l5: while (y_4_7931 < Y_3987) {
                x_4_7921 = f_3974.x0_.get();;
                'l6: while (x_4_7921 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_7936 = (x_4_7921 - (X_3986 as f64));;
                        if ((p_3_7936 < (-L_4006)) || (p_3_7936 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_7936 < 0.0) || (p_3_7936 >= w_3984)) {
                            E_2_7933 = m_3982.en_.r().get((if (p_3_7936 < 0.0) { 0 } else { 1 }));;
                            q_2_7934 = (if (p_3_7936 < 0.0) { (-1.0 - p_3_7936) } else { (p_3_7936 - w_3984) });;
                            if ((E_2_7933.k_.r().getf(q_2_7934) * m_3982.a_.r().get(E_2_7933.p_.r().getif(q_2_7934))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_7936) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7939 = (((y_4_7931 * bw_3976) + x_4_7921) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_7939 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_7943 = (((Y_3987 * bw_3976) + x_4_7921) * 3.0);;
                        buf_3975.setif(j_3_7939, buf_3975.getif(i_3_7943));;
                        buf_3975.setif((j_3_7939 + 1.0), buf_3975.getif((i_3_7943 + 1.0)));;
                        buf_3975.setif((j_3_7939 + 2.0), buf_3975.getif((i_3_7943 + 2.0)));;
                    }
                    x_4_7921 = x_4_7921 + 1.0;
                }
                y_4_7931 = y_4_7931 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1082(&self, S_6367: &R<S8>, M_6368: &R<S28>, w3_6369: [f64; 3], T_6370: f64, dt_6371: f64) {
        let l_g_SKYMASK_5838 = self.g_SKYMASK_5838.sl();
        let mut f_6372: R<S22> = <R<S22>>::u();
        let mut x_6373: i64 = 0;
        let mut y_6374: i64 = 0;
        let mut i_6375: i64 = 0;
        let mut j_6376: i64 = 0;
        let mut c_6377: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6372 = { let t0 = S_6367.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S47 { id_: Cell::new(Sym(310)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(0.0), base_: Cell::new(21.0), ground_: Cell::new(33.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([42.0, 100.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(311)) })); S_6367.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6372, self.f_smooth01_150(S_6367.Ld_.r().get(11), 0.0, 0.45), T_6370);
        {  let t2 = (if (S_6367.dfa_.get().is_nan()) { ((if tr(f_6372.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6367.dfa_.get() + ((if tr(f_6372.on_.get()) { (-dt_6371) } else { dt_6371 }) / 1.5)), 0, 1) }); S_6367.dfa_.set(t2); };
        if !tr(f_6372.on_.get()) {
            return;
        }
        y_6374 = 0;; j_6376 = 0;;
        'l1: while (y_6374 < 40) {
            x_6373 = 0;; i_6375 = self.f_pI_615_0(0, y_6374);;
            'l2: while (x_6373 < 128) {
                l_g_SKYMASK_5838.seti(j_6376, (if ((self.g_B_4029.r().geti(i_6375) as f64) == M_6368.d[65].get()) { 1 } else { 0 }));;
                x_6373 = x_6373 + 1; i_6375 = i_6375 + 1; j_6376 = j_6376 + 1;
            }
            y_6374 = y_6374 + 1;
        }
        c_6377 = Arr::of([5.0, 4.0, 3.0, 2.0, 1.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6378: f64 = b0_;         return self.f_PCOL_1017(self.st.cat(Sym(315), self.st.num(n_6378)), &S_6367, w3_6369);
 });;
        self.f_draw_610(&f_6372, &self.g_fb_5, 128.0, 64.0, w3_6369, &Arr::<Arr<f64>>::of(vec![self.f_PCOL_1017(Sym(263), &S_6367, w3_6369)]), &c_6377, &self.g_SKYMASK_5838);
    }

    fn f_SUNV_1074(&self, S_6293: &R<S8>, x_6294: i64, y_6295: i64) -> f64 {
        return self.f_smooth01_150(m::sin((((((x_6294 as f64) - (((y_6295 - 40) as f64) * 0.8)) - (S_6293.T_.get() * 8.0)) * 6.283185307179586) / 112.0)), (-0.35), 0.25);
    }

    fn f_L_SUN_1073(&self, S_6286: &R<S8>, a_6287: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6288: i64 = 0;
        let mut y_6289: i64 = 0;
        let mut o_6290: i64 = 0;
        let mut d_6291: f64 = f64::NAN;
        let mut q_6292: f64 = f64::NAN;
        y_6289 = 30;;
        'l1: while (y_6289 < 64) {
            x_6288 = 0;; o_6290 = ((y_6289 * 128) * 3);;
            'l2: while (x_6288 < 128) {
                'c2: {
                    d_6291 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6288, y_6289)));;
                    if ((d_6291 < 0.95) || ((y_6289 < 40) && (d_6291 > 4.4))) {
                        break 'c2;
                    }
                    q_6292 = (1.0 - (a_6287 * (1.0 - self.f_SUNV_1074(&S_6286, x_6288, y_6289))));;
                    { let t0 = o_6290; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6292); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6290 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6292); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6290 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6292 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                }
                x_6288 = x_6288 + 1; o_6290 = (o_6290 + 3);;
            }
            y_6289 = y_6289 + 1;
        }
    }

    fn f_L_GUST_1075(&self, S_6296: &R<S8>, u_6297: f64, c_6298: &Arr<f64>) {
        let l_g_SINT_5823 = self.g_SINT_5823.sl();
        let mut x_6299: i64 = 0;
        let mut y_6300: i64 = 0;
        let mut q_6301: i64 = 0;
        let mut v_6302: f64 = f64::NAN;
        y_6300 = 40;;
        'l1: while (y_6300 < 50) {
            x_6299 = 0;;
            'l2: while (x_6299 < 128) {
                'c2: {
                    q_6301 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6299, y_6300));;
                    if (self.g_GND_5819.r().geti(q_6301) != 2) {
                        break 'c2;
                    }
                    v_6302 = l_g_SINT_5823.get((i32i(i64f(m::floor((((((x_6299 as f64) + (((y_6300 - 40) as f64) * 1.6)) - (S_6296.wv_.get() * 5.0)) * 5.2) + (12.0 * l_g_SINT_5823.get((i32i(((x_6299 * 3) + (y_6300 * 17))) & i32i(255)))))))) & i32i(255)));;
                    if (v_6302 > 0.35) {
                        self.f_blend_1070((((y_6300 * 128) + x_6299) * 3), &c_6298, (u_6297 * (v_6302 - 0.35)));
                    }
                }
                x_6299 = x_6299 + 1;
            }
            y_6300 = y_6300 + 1;
        }
    }

    fn f_L_LIT_1072(&self, gx_6278: i64, c_6279: &Arr<f64>, u_6280: f64) {
        let mut x_6281: i64 = 0;
        let mut y_6282: i64 = 0;
        let mut i_6283: i64 = 0;
        let mut d_6284: f64 = f64::NAN;
        let mut s_6285: i64 = 0;
        y_6282 = 14;; i_6283 = self.f_pI_615_0(0, 14);;
        'l1: while (y_6282 < 62) {
            x_6281 = 0;;
            'l2: while (x_6281 < 128) {
                'c2: {
                    d_6284 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6283));;
                    if ((d_6284 < 4.45) || (d_6284 > 5.1)) {
                        break 'c2;
                    }
                    s_6285 = (if (x_6281 < gx_6278) { 1 } else { (-1) });;
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6283 + s_6285))) < (d_6284 - 0.3)) {
                        self.f_blend_1070((((y_6282 * 128) + x_6281) * 3), &c_6279, u_6280);
                    } else {
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6283 - 136))) < (d_6284 - 0.3)) {
                            self.f_blend_1070((((y_6282 * 128) + x_6281) * 3), &c_6279, (u_6280 * 0.8));
                        }
                    }
                }
                x_6281 = x_6281 + 1; i_6283 = i_6283 + 1;
            }
            y_6282 = y_6282 + 1; i_6283 = (i_6283 + (136 - 128));;
        }
    }

    fn f_L_SHAD_1081(&self, S_6351: &R<S8>, len_6352: i64, gx_6353: i64, u_6354: f64, low_6355: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6356: i64 = 0;
        let mut n_6357: Sym = Sym(0);
        let mut a_6358: R<S29> = <R<S29>>::u();
        let mut x_6359: f64 = f64::NAN;
        let mut y_6360: i64 = 0;
        let mut j_6361: i64 = 0;
        let mut s_6362: i64 = 0;
        let mut X_6363: i64 = 0;
        let mut w_6364: f64 = f64::NAN;
        let mut o_6365: i64 = 0;
        let mut q_6366: f64 = f64::NAN;
        i_6356 = 0;;
        'l1: while (i_6356 < 10) {
            'c1: {
                n_6357 = self.st.char_at(self.g_ORD_5789, (i_6356 as f64));;
                a_6358 = S_6351.A_.r().dg(n_6357);;
                if ((((a_6358.md_.get() == 0.0) || (a_6358.sk_.get() > 0.6)) || (a_6358.alt_.get() > 1.5)) || (((n_6357 == Sym(78)) && (a_6358.lev_.get() < 0.5)) && (a_6358.x_.get() < 22.0))) {
                    break 'c1;
                }
                s_6362 = (if (a_6358.x_.get() < (gx_6353 as f64)) { (-1) } else { 1 });;
                w_6364 = ({ let t0: f64 = 11.0; let t1: f64 = 7.0; let t2: f64 = 7.0; let t3: f64 = 8.0; let t4: f64 = 7.0; let t5: f64 = 8.0; let t6: f64 = 6.0; let t7: f64 = 3.0; let t8: f64 = 3.0; let t9: f64 = 10.0; R::new(S50 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9)], x: Default::default() }) }).dg(n_6357);;
                y_6360 = (i64f(m::round(a_6358.y_.get())) + 1);;
                j_6361 = 0;;
                'l2: while (j_6361 < (if (len_6352 > 6) { 3 } else { 2 })) {
                    x_6359 = (-w_6364);;
                    'l3: while (x_6359 <= (w_6364 + (len_6352 as f64))) {
                        'c3: {
                            X_6363 = i64f(m::round(((a_6358.x_.get() + ((x_6359 - ((if (j_6361 != 0) { 1 } else { 0 }) as f64)) * ((if (len_6352 > 6) { s_6362 } else { 1 }) as f64))) + ((((j_6361 * s_6362) * len_6352) as f64) * 0.4))));;
                            if ((((X_6363 < 0) || (X_6363 > 127)) || ((y_6360 + j_6361) > 63)) || !(self.g_GND_5819.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(X_6363, (y_6360 + j_6361)))) != 0)) {
                                break 'c3;
                            }
                            o_6365 = ((((y_6360 + j_6361) * 128) + X_6363) * 3);
                            q_6366 = (1.0 - ((u_6354 * (if (x_6359 > w_6364) { (1.0 - ((x_6359 - w_6364) / ((len_6352 + 1) as f64))) } else { 1.0 })) * (if (j_6361 != 0) { 0.7 } else { 1.0 })));
                            { let t10 = o_6365; let t11 = l_g_fb_5.geti(t10); let t12 = ((t11 as f64) * q_6366); l_g_fb_5.set(t10, t12);  };
                            { let t13 = (o_6365 + 1); let t14 = l_g_fb_5.geti(t13); let t15 = ((t14 as f64) * q_6366); l_g_fb_5.set(t13, t15);  };
                            { let t16 = (o_6365 + 2); let t17 = l_g_fb_5.geti(t16); let t18 = ((t17 as f64) * ((q_6366 * 0.7) + 0.3)); l_g_fb_5.set(t16, t18);  };
                        }
                        x_6359 = x_6359 + 1.0;
                    }
                    j_6361 = j_6361 + 1;
                }
            }
            i_6356 = i_6356 + 1;
        }
    }

    fn f_L_MIRROR_1077(&self, S_6314: &R<S8>, M_6315: &R<S28>, u_6316: f64, rough_6317: f64, c_6318: &Arr<f64>) {
        let l_g_SINT_5823 = self.g_SINT_5823.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6319: i64 = 0;
        let mut y_6320: i64 = 0;
        let mut t_6321: i64 = 0;
        let mut r_6322: i64 = 0;
        let mut o_6323: i64 = 0;
        let mut p_6324: i64 = 0;
        let mut w_6325: i64 = 0;
        let mut T_6326: f64 = f64::NAN;
        let mut W__6327: f64 = f64::NAN;
        let mut sh_6328: f64 = f64::NAN;
        let mut p_2_8895: i64 = 0;
        let mut p_3_8896: i64 = 0;
        T_6326 = S_6314.T_.get();
        W__6327 = M_6315.d[66].get();
        x_6319 = 14;;
        'l1: while (x_6319 < 104) {
            'c1: {
                sh_6328 = self.f_shore_1019_0(x_6319, S_6314.lv_.get());;
                if (sh_6328 > 63.0) {
                    break 'c1;
                }
                t_6321 = i64f(m::round(sh_6328));;
                y_6320 = t_6321.max(50);;
                'l2: while (y_6320 < 64) {
                    'c2: {
                        if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_6319, y_6320)) as f64) != W__6327) {
                            break 'c2;
                        }
                        w_6325 = (y_6320 - t_6321);;
                        r_6322 = i64f(m::round(((((t_6321 - 1) as f64) - ((w_6325 as f64) * 2.3)) - ((rough_6317 * 1.5) * l_g_SINT_5823.get((i32i(i64f(m::floor((((y_6320 * 60) as f64) + (T_6326 * 90.0))))) & i32i(255)))))));;
                        if (r_6322 < 12) {
                            r_6322 = 12;;
                        }
                        p_6324 = (x_6319 + i64f(m::round(((0.4 + (rough_6317 * 1.6)) * l_g_SINT_5823.get((i32i(i64f(m::floor((((y_6320 * 47) as f64) + (T_6326 * 70.0))))) & i32i(255)))))));;
                        p_2_8895 = (if (p_6324 < 0) { 0 } else { (if (p_6324 > 127) { 127 } else { p_6324 }) });;
                        o_6323 = (((y_6320 * 128) + x_6319) * 3);;
                        p_3_8896 = (((r_6322 * 128) + p_2_8895) * 3);;
                        { let t0 = o_6323; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(p_3_8896) - l_g_fb_5.geti(o_6323)) as f64) * u_6316)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (o_6323 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((p_3_8896 + 1)) - l_g_fb_5.geti((o_6323 + 1))) as f64) * u_6316)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (o_6323 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((p_3_8896 + 2)) - l_g_fb_5.geti((o_6323 + 2))) as f64) * u_6316)); l_g_fb_5.set(t6, t8);  };
                        if ((w_6325 == 0) && c_6318.clone().some()) {
                            self.f_blend_1070(o_6323, &c_6318, 0.3);
                        }
                    }
                    y_6320 = y_6320 + 1;
                }
            }
            x_6319 = x_6319 + 1;
        }
    }

    fn f_L_PATH_1078(&self, M_6329: &R<S28>, gx_6330: i64, c_6331: &Arr<f64>, u_6332: f64, T_6333: f64) {
        let l_g_SINT_5823 = self.g_SINT_5823.sl();
        let mut x_6334: i64 = 0;
        let mut y_6335: i64 = 0;
        let mut w_6336: f64 = f64::NAN;
        let mut a_6337: f64 = f64::NAN;
        y_6335 = 53;;
        'l1: while (y_6335 < 64) {
            w_6336 = ((5.0 + (((y_6335 - 53) as f64) * 0.9)) + (3.0 * l_g_SINT_5823.get((i32i(i64f(m::floor((((y_6335 * 71) as f64) + (T_6333 * 50.0))))) & i32i(255)))));;
            x_6334 = i64f(m::round(((gx_6330 as f64) - w_6336)));;
            'l2: while ((x_6334 as f64) < ((gx_6330 as f64) + w_6336)) {
                if (((self.g_B_4029.r().geti(self.f_pI_615_0(x_6334, y_6335)) as f64) == M_6329.d[66].get()) && (((y_6335 + i64f(m::floor((T_6333 * 1.5)))) % 3) != 0)) {
                    a_6337 = (1.0 - (((x_6334 - gx_6330).abs() as f64) / w_6336));;
                    self.f_blend_1070((((y_6335 * 128) + x_6334) * 3), &c_6331, (u_6332 * m::min(1.0, (a_6337 * 1.8))));
                }
                x_6334 = x_6334 + 1;
            }
            y_6335 = y_6335 + 1;
        }
    }

    fn f_L_FOG_1076(&self, c_6303: &Arr<f64>, Q7_6304: f64, T_6305: f64, lo_6306: f64) {
        let l_g_SINT_5823 = self.g_SINT_5823.sl();
        let mut x_6307: i64 = 0;
        let mut y_6308: i64 = 0;
        let mut o_6309: i64 = 0;
        let mut d_6311: f64 = f64::NAN;
        let mut j_6312: f64 = f64::NAN;
        let mut a_6313: f64 = f64::NAN;
        y_6308 = 14;;
        'l1: while (y_6308 < 64) {
            x_6307 = 0;; o_6309 = ((y_6308 * 128) * 3);;
            'l2: while (x_6307 < 128) {
                'c2: {
                    d_6311 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6307, y_6308)));;
                    if (d_6311 < 0.9) {
                        break 'c2;
                    }
                    j_6312 = ((3.0 * l_g_SINT_5823.get((i32i(i64f(m::floor((((x_6307 * 2) as f64) + (T_6305 * 5.0))))) & i32i(255)))) + (2.0 * l_g_SINT_5823.get((i32i(i64f(m::floor((((x_6307 * 5) as f64) - (T_6305 * 8.0))))) & i32i(255)))));;
                    a_6313 = (if (d_6311 < 1.3) { 0.3 } else { (if (d_6311 < 2.4) { 0.3 } else { (if (d_6311 < 4.1) { 0.24 } else { (if (d_6311 < 4.45) { (0.12 + (0.3 * m::exp((-(m::sq(((((y_6308 as f64) + j_6312) - 50.0) / 5.0))))))) } else { ((if (((d_6311 > 4.64) && (d_6311 < 4.68)) || ((d_6311 > 4.79) && (d_6311 < 4.83))) { lo_6306 } else { 0.1 }) + ((0.5 * m::exp((-(m::sq(((((y_6308 as f64) + (j_6312 * 0.8)) - 47.0) / 6.5)))))) * (if ((d_6311 > 4.84) && (d_6311 < 5.0)) { 0.25 } else { 1.0 }))) }) }) }) });;
                    if (d_6311 > 5.0) {
                        a_6313 = (if ((d_6311 > 5.4) && (d_6311 < 5.7)) { 0.34 } else { 0.1 });;
                    }
                    self.f_blend_1070(o_6309, &c_6303, (m::min(0.84, a_6313) * Q7_6304));
                }
                x_6307 = x_6307 + 1; o_6309 = (o_6309 + 3);;
            }
            y_6308 = y_6308 + 1;
        }
    }

    fn f_L_FAR_1079(&self, u_6338: f64, lx_6339: f64, ly_6340: f64, c_6341: &Arr<f64>, M_6342: &R<S28>) {
        let mut x_6343: i64 = 0;
        let mut y_6344: i64 = 0;
        let mut q_6345: i64 = 0;
        let mut v_6346: f64 = f64::NAN;
        y_6344 = 0;;
        'l1: while (y_6344 < 44) {
            x_6343 = 34;;
            'l2: while (x_6343 < 128) {
                'c2: {
                    q_6345 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6343, y_6344));;
                    if (self.g_DD_4030.r().get(q_6345) > 1.1) {
                        break 'c2;
                    }
                    v_6346 = (1.0 - (m::sqrt(((((x_6343 as f64) - lx_6339) * ((x_6343 as f64) - lx_6339)) + ((((y_6344 as f64) - ly_6340) * ((y_6344 as f64) - ly_6340)) * 1.7))) / 38.0));;
                    if (v_6346 <= 0.0) {
                        break 'c2;
                    }
                    self.f_blend_1070((((y_6344 * 128) + x_6343) * 3), &c_6341, m::min(0.8, ((u_6338 * v_6346) * 0.28)));
                }
                x_6343 = x_6343 + 1;
            }
            y_6344 = y_6344 + 1;
        }
    }

    fn f_pd2_648_0(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = x_4446;;
        y_2_8081 = y_4447;;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_1080(&self, v_6347: f64) {
        let mut x_6348: i64 = 0;
        let mut y_6349: i64 = 0;
        let mut u_6350: f64 = f64::NAN;
        y_6349 = 8;;
        'l1: while (y_6349 < 42) {
            x_6348 = 0;;
            'l2: while (x_6348 < 66) {
                u_6350 = (m::sqrt(((((x_6348 - 22) * (x_6348 - 22)) + ((y_6349 - 52) * (y_6349 - 52))) as f64)) - 32.0);;
                if ((u_6350 >= 0.0) && (u_6350 < 9.0)) {
                    self.f_pd2_648_0(x_6348, y_6349, 1.65, self.g_RBC_5822.get(i64f(m::floor((u_6350 / 1.5)))), ((v_6347 * 0.5) * (if (y_6349 < 18) { 0.55 } else { 1.0 })));
                }
                x_6348 = x_6348 + 1;
            }
            y_6349 = y_6349 + 1;
        }
    }

    fn f_LIGHTS_1084(&self, k_6379: &R<S12>, S_6380: &R<S8>, M_6381: &R<S28>) {
        let mut Q_6382: Arr<f64> = <Arr<f64>>::u();
        let mut P_6383: Arr<f64> = <Arr<f64>>::u();
        let mut G_6384: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6385: [f64; 3] = <[f64; 3]>::u();
        let mut T_6386: f64 = f64::NAN;
        let mut dt_6387: f64 = f64::NAN;
        let mut x_6388: i64 = 0;
        let mut y_6389: i64 = 0;
        let mut u_6390: f64 = f64::NAN;
        let mut a_6391: f64 = f64::NAN;
        let mut c_6392: Arr<f64> = <Arr<f64>>::u();
        let mut q_6393: Sym = Sym(0);
        let mut wn_6395: f64 = f64::NAN;
        let mut w1_6396: f64 = f64::NAN;
        let mut wd_6397: f64 = f64::NAN;
        let mut off_6398: bool = false;
        let mut d_6399: f64 = f64::NAN;
        let mut g_6400: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_8920: f64 = f64::NAN;
        let mut q_4_8921: f64 = f64::NAN;
        let mut q_5_8922: f64 = f64::NAN;
        let mut q_6_8923: bool = false;
        let mut u_2_8924: f64 = f64::NAN;
        let mut u_3_8925: f64 = f64::NAN;
        let mut u_4_8926: f64 = f64::NAN;
        let mut u_5_8927: f64 = f64::NAN;
        let mut u_6_8928: f64 = f64::NAN;
        let mut y_3_8930: i64 = 0;
        let mut x_3_8932: i64 = 0;
        let mut a_2_8935: f64 = f64::NAN;
        Q_6382 = S_6380.W_.get();
        P_6383 = S_6380.P_.get();
        G_6384 = S_6380.G_.get();
        w3_6385 = k_6379.w3_.get();
        T_6386 = S_6380.T_.get();
        dt_6387 = k_6379.dt_.get();
        wn_6395 = w3_6385[2];
        w1_6396 = w3_6385[1];
        wd_6397 = w3_6385[0];
        off_6398 = false;
        g_6400 = self.f_PCOL_1017(Sym(198), &S_6380, w3_6385);
        self.g_EDGE_4114.set(self.g_EDGE__5816.get());;
        if !self.g_CAP_5817.get().some() {
            self.g_CAP_5817.set(Ta::<u8>::new(256.0));;
            self.g_WTR_5818.set(Ta::<u8>::new(256.0));;
            self.g_GND_5819.set(Ta::<u8>::new(256.0));;
            self.g_SKYM_5821.set(Ta::<u8>::new(256.0));;
            let t0 = M_6381.clone();
            'l1: for k_ in t0.ord.keys(&[Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(192), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263), Sym(264), Sym(265), Sym(198), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292), Sym(293), Sym(294), Sym(295), Sym(296), Sym(297), Sym(298), Sym(299), Sym(300), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307), Sym(308), Sym(309)]) {
                let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
                if !on_ { continue; }
                q_6393 = k_;
                'c1: {
                    if !self.g_mats_5760.dg(q_6393).some() {
                        break 'c1;
                    }
                    self.g_CAP_5817.r().setif(M_6381.dg(q_6393), (if re_test("^(rk|tr|lf|ac|acl|sla|bk)$", &self.st.str(q_6393)) { 1 } else { 0 }));;
                }
            }
            self.f_anon_1085(&M_6381); self.f_anon_1086(&M_6381); self.f_anon_1087(&M_6381); self.f_anon_1088(&M_6381);
            self.f_anon_1089(&M_6381); self.f_anon_1090(&M_6381); self.f_anon_1091(&M_6381); self.f_anon_1092(&M_6381);
            self.f_anon_1093(&M_6381); self.f_anon_1094(&M_6381); self.f_anon_1095(&M_6381); self.f_anon_1096(&M_6381); self.f_anon_1097(&M_6381);
        }
        u_6390 = self.f_smooth01_150(G_6384.get(3), 0.3, 1.0);;
        if (u_6390 > 0.01) {
            self.f_L_CAP_1071(&self.f_C_1(&self.f_PCOL_1017(Sym(278), &S_6380, w3_6385)), u_6390);
        }
        u_2_8924 = (G_6384.get(10) * 0.4);;
        if (u_2_8924 > 0.01) {
            self.f_L_CAP_1071(&self.f_C_1(&self.f_PCOL_1017(Sym(278), &S_6380, w3_6385)), u_2_8924);
        }
        self.f_pins_650(&k_6379, &S_6380, M_6381.d[65].get(), 64, 12, 36, &Arr::of(vec![240.0, 244.0, 255.0]));
        u_3_8925 = (Q_6382.get(0) * self.f_smooth01_150(wn_6395, 0.6, 1.0));;
        if (u_3_8925 > 0.02) {
            if !self.g_MW_5824.get().some() {
                self.g_MW_5824.set(Ta::<f32>::new(((128 * 40) as f64)));;
                y_6389 = 0;;
                'l2: while (y_6389 < 40) {
                    x_6388 = 0;;
                    'l3: while (x_6388 < 128) {
                        d_6399 = ((((x_6388 - 26) as f64) - ((y_6389 as f64) * 0.9)) / 9.0);;
                        { let t1 = self.g_MW_5824.get(); let t2 = ((y_6389 * 128) + x_6388); let t3 = (m::exp(((-d_6399) * d_6399)) * (0.3 + (0.8 * self.f_wfbm_86(((x_6388 as f64) * 0.13), ((y_6389 as f64) * 0.15))))); t1.set(t2, t3); };
                        x_6388 = x_6388 + 1;
                    }
                    y_6389 = y_6389 + 1;
                }
            }
            c_6392 = Arr::<f64>::of(vec![176.0, 196.0, 255.0]);;
            y_3_8930 = 0;;
            'l4: while (y_3_8930 < 40) {
                x_3_8932 = 0;;
                'l5: while (x_3_8932 < 90) {
                    if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_3_8932, y_3_8930)) as f64) == M_6381.d[65].get()) {
                        self.f_blend_1070((((y_3_8930 * 128) + x_3_8932) * 3), &c_6392, ((0.5 * u_3_8925) * self.g_MW_5824.r().get(((y_3_8930 * 128) + x_3_8932))));
                    }
                    x_3_8932 = x_3_8932 + 1;
                }
                y_3_8930 = y_3_8930 + 1;
            }
        }
        self.f_FRONT_1082(&S_6380, &M_6381, w3_6385, T_6386, dt_6387);
        if (Q_6382.get(6) > 0.02) {
            self.f_L_SUN_1073(&S_6380, (Q_6382.get(6) * (((0.34 * wd_6397) + (0.2 * w1_6396)) + (0.32 * wn_6395))));
        }
        u_4_8926 = (((Q_6382.get(5) * 0.75) + (P_6383.get(4) * 0.3)) + (0.1 * Q_6382.get(6)));;
        if (u_4_8926 > 0.02) {
            self.f_L_GUST_1075(&S_6380, u_4_8926, &(self.f_C_1(&self.f_PCOL_1017(Sym(300), &S_6380, w3_6385))).map(|b0_: f64, b1_: i64| -> f64 { let mut v_6401: f64 = b0_; let mut i_6402: i64 = b1_;         return m::min(255.0, (((v_6401 + g_6400.get(i_6402)) / 2.0) + 20.0));
 }));
        }
        u_5_8927 = ((((Q_6382.get(0) + (Q_6382.get(6) * 0.9)) + Q_6382.get(5)) + (Q_6382.get(3) * 0.8)) + (Q_6382.get(9) * 0.7));;
        q_3_8920 = ((((((Q_6382.get(1) * 0.5) + (Q_6382.get(4) * 0.8)) + (Q_6382.get(7) * 0.2)) + (Q_6382.get(2) * 0.35)) + (Q_6382.get(8) * 0.25)) + (Q_6382.get(10) * 0.25));;
        a_6391 = ((((u_5_8927 + q_3_8920) * ((w1_6396 * 0.8) + (wn_6395 * 0.5))) + (((Q_6382.get(4) * 0.6) + (Q_6382.get(11) * 0.45)) * wd_6397)) + (Q_6382.get(11) * ((w1_6396 * 0.6) + (wn_6395 * 0.5))));;
        if (a_6391 > 0.02) {
            self.f_L_LIT_1072(84, &g_6400, m::min(0.85, a_6391));
        }
        self.f_L_SHAD_1081(&S_6380, (2 + i64f(m::round((((20.0 * u_5_8927) * w1_6396) + ((5.0 * u_5_8927) * wn_6395))))), 84, ((0.16 + (0.12 * u_5_8927)) * (1.0 - (0.5 * Q_6382.get(7)))), 0);
        u_6_8928 = (((((0.6 - (0.22 * P_6383.get(2))) - (0.4 * P_6383.get(8))) - (0.24 * P_6383.get(4))) - (0.12 * Q_6382.get(5))) - (0.2 * Q_6382.get(7)));;
        q_4_8921 = (((((0.15 + (0.5 * Q_6382.get(5))) + (0.7 * P_6383.get(4))) + (0.5 * P_6383.get(8))) + (0.3 * P_6383.get(2))) + (0.25 * P_6383.get(9)));;
        self.f_L_MIRROR_1077(&S_6380, &M_6381, u_6_8928, m::min(0.6, q_4_8921), &<Arr<f64>>::u());
        a_2_8935 = (((((Q_6382.get(0) + (Q_6382.get(6) * 0.8)) + (Q_6382.get(5) * 0.7)) + (Q_6382.get(3) * 0.7)) + (Q_6382.get(7) * 0.3)) * ((w1_6396 * 0.75) + (wn_6395 * 0.7)));;
        if (a_2_8935 > 0.02) {
            self.f_L_PATH_1078(&M_6381, 82, &g_6400, a_2_8935, T_6386);
        }
        if (Q_6382.get(7) > 0.02) {
            self.f_L_FOG_1076(&self.f_C_1(&self.f_PCOL_1017(Sym(275), &S_6380, w3_6385)), Q_6382.get(7), T_6386, ((0.42 + (0.26 * m::sin((T_6386 * 0.35)))) * (1.0 - (0.35 * wn_6395))));
        }
        if (!off_6398 && tr(S_6380.sfr_.r().on_.get())) {
            q_5_8922 = (S_6380.sfr_.r().flash_.get() * Q_6382.get(11));;
            if (q_5_8922 > 0.01) {
                self.f_L_FAR_1079(q_5_8922, S_6380.sfr_.r().fx_.get(), S_6380.sfr_.r().fy_.get(), &(if (wn_6395 > 0.5) { Arr::<f64>::of(vec![255.0, 240.0, 255.0]) } else { Arr::<f64>::of(vec![255.0, 252.0, 220.0]) }), &M_6381);
                self.f_L_LIT_1072(84, &Arr::<f64>::of(vec![255.0, 250.0, 230.0]), (q_5_8922 * 0.9));
            }
        }
        if tr(self.g_WET_5732.dg(self.g_WXN_4055.getf(S_6380.wi_.get()))) {
            if (P_6383.getf(S_6380.wi_.get()) > 0.5) {
                S_6380.wet_.set(true);;
            }
        } else {
            if (S_6380.wet_.get() && ((((P_6383.get(2) + P_6383.get(8)) + P_6383.get(9)) + P_6383.get(10)) < 0.15)) {
                S_6380.wet_.set(false);;
                if (((wd_6397 > 0.8) && ((S_6380.wi_.get() == 0.0) || (S_6380.wi_.get() == 6.0))) && (S_6380.rbt_.get() < 0.0)) {
                    S_6380.rbt_.set(0.0);;
                }
            }
        }
        if (S_6380.rbt_.get() >= 0.0) {
            {  let t4 = S_6380.rbt_.get(); let t5 = (t4 + dt_6387); S_6380.rbt_.set(t5);  };
            q_6_8923 = (!((S_6380.wi_.get() == 0.0) || (S_6380.wi_.get() == 6.0)) || (wd_6397 < 0.7));;
            if q_6_8923 {
                S_6380.rbv_.set(m::max(0.0, (S_6380.rbv_.get() - (dt_6387 * 0.2))));;
            } else {
                {  let t6 = m::min((S_6380.rbv_.get() + (dt_6387 * 0.18)), (self.f_smooth01_150(S_6380.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6380.rbt_.get(), 80.0, 90.0)))); S_6380.rbv_.set(t6); };
            }
            if ((S_6380.rbt_.get() > 91.0) || (q_6_8923 && (S_6380.rbv_.get() <= 0.0))) {
                S_6380.rbt_.set(-1.0);;
                S_6380.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1080(S_6380.rbv_.get());
            }
        }
    }

    fn f_SPARK_1099_0(&self, S_6403: &R<S8>, x_6404: f64, y_6405: f64, n_6406: i64, vx_6407: f64, vy_6408: i64, sx_6409: i64, sy_6410: i64, c_6411: i64) {
        let mut i_6412: i64 = 0;
        i_6412 = 0;
        'l1: while ((i_6412 < n_6406) && (S_6403.sp2_.r().len() < 90)) {
            let _ = S_6403.sp2_.get().push({ let t0: f64 = (x_6404 + self.f_rR_135_0((-1), 1)); let t1: f64 = (y_6405 + self.f_rR_135_0((-1), 1)); let t2: f64 = (vx_6407 + self.f_rR_135_0((-sx_6409), sx_6409)); let t3: f64 = ((vy_6408 as f64) + self.f_rR_135_0((-sy_6410), sy_6410)); let t4: f64 = 1e-7; let t5: f64 = (c_6411 as f64); R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_6412 = i_6412 + 1;
        }
    }

    fn f_SPARK_1099_1(&self, S_6403: &R<S8>, x_6404: f64, y_6405: f64, n_6406: i64, vx_6407: i64, vy_6408: i64, sx_6409: i64, sy_6410: i64, c_6411: i64) {
        let mut i_6412: i64 = 0;
        i_6412 = 0;
        'l1: while ((i_6412 < n_6406) && (S_6403.sp2_.r().len() < 90)) {
            let _ = S_6403.sp2_.get().push({ let t0: f64 = (x_6404 + self.f_rR_135_0((-1), 1)); let t1: f64 = (y_6405 + self.f_rR_135_0((-1), 1)); let t2: f64 = ((vx_6407 as f64) + self.f_rR_135_0((-sx_6409), sx_6409)); let t3: f64 = ((vy_6408 as f64) + self.f_rR_135_0((-sy_6410), sy_6410)); let t4: f64 = 1e-7; let t5: f64 = (c_6411 as f64); R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_6412 = i_6412 + 1;
        }
    }

    fn f_pd2_648_1(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pm_625_1(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_7969: i64 = 0;
        let mut y_2_7970: i64 = 0;
        x_2_7969 = i64f(m::floor(x_4203));;
        y_2_7970 = i64f(m::floor(y_4204));;
        if (((((x_2_7969 >= 0) && (y_2_7970 >= 0)) && (x_2_7969 < 128)) && (y_2_7970 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7969, y_2_7970)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_7969, y_2_7970, &col_4206, a_4207);
        }
    }

    fn f_G_BR_1101(&self, S_6429: &R<S8>) -> f64 {
        return (((S_6429.P_.r().get(3) + S_6429.P_.r().get(10)) + (0.7 * S_6429.P_.r().get(9))) + (0.5 * S_6429.P_.r().get(7)));
    }

    fn f_pd2_648_2(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_DOINGS_1100(&self, k_6413: &R<S12>, S_6414: &R<S8>, M_6415: &R<S28>) {
        let mut dt_6416: f64 = f64::NAN;
        let mut i_6417: i64 = 0;
        let mut a_6418: R<S29> = <R<S29>>::u();
        let mut q_6419: i64 = 0;
        let mut n_6420: Sym = Sym(0);
        let mut x_6421: f64 = f64::NAN;
        let mut T_6422: f64 = f64::NAN;
        let mut wh_6423: Arr<f64> = <Arr<f64>>::u();
        let mut mu_6424: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6425: Arr<f64> = <Arr<f64>>::u();
        let mut gl__6426: Arr<f64> = <Arr<f64>>::u();
        let mut CO_6427: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut j_6428: i64 = 0;
        let mut q_2_8936: R<S24> = <R<S24>>::u();
        let mut q_3_8937: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_8938: R<S29> = <R<S29>>::u();
        let mut i_2_8939: i64 = 0;
        let mut i_3_8940: i64 = 0;
        let mut i_4_8941: i64 = 0;
        let mut n_3_8943: i64 = 0;
        let mut n_4_8944: Sym = Sym(0);
        let mut a_3_8946: Arr<f64> = <Arr<f64>>::u();
        let mut a_4_8947: f64 = f64::NAN;
        let mut a_5_8948: f64 = f64::NAN;
        let mut x_3_8950: f64 = f64::NAN;
        let mut x_4_8951: f64 = f64::NAN;
        dt_6416 = k_6413.dt_.get();
        T_6422 = S_6414.T_.get();
        wh_6423 = self.f_PCOL_1017(Sym(287), &S_6414, k_6413.w3_.get());
        mu_6424 = self.f_PCOL_1017(Sym(192), &S_6414, k_6413.w3_.get());
        sn_6425 = self.f_PCOL_1017(Sym(283), &S_6414, k_6413.w3_.get());
        gl__6426 = self.f_PCOL_1017(Sym(252), &S_6414, k_6413.w3_.get());
        {  let t0 = S_6414.em_.get(); let t1 = (t0 + (dt_6416 * 60.0)); S_6414.em_.set(t1);  };
        q_6419 = i64f(m::floor(S_6414.em_.get()));;
        {  let t2 = S_6414.em_.get(); let t3 = (t2 - (q_6419 as f64)); S_6414.em_.set(t3);  };
        i_6417 = 0;;
        'l1: while (i_6417 < 10) {
            'c1: {
                n_6420 = self.st.char_at(self.g_ORD_5789, (i_6417 as f64));;
                a_6418 = S_6414.A_.r().dg(n_6420);;
                if !a_6418.act_.get().some() {
                    a_6418.pa_.set(Sym(1));;
                    break 'c1;
                }
                if (a_6418.act_.get() == Sym(146)) {
                    self.f_SPARK_1099_0(&S_6414, a_6418.tip_.get()[0], a_6418.tip_.get()[1], 3.min((q_6419 * 2)), (34.0 * a_6418.dir_.get()), (-16), 7, 6, 0);
                }
                if (a_6418.act_.get() == Sym(191)) {
                    self.f_SPARK_1099_0(&S_6414, a_6418.tip_.get()[0], a_6418.tip_.get()[1], (if (q_6419 != 0) { 2 } else { 0 }), (12.0 * a_6418.dir_.get()), (-26), 8, 6, 0);
                }
                if ((a_6418.act_.get() == Sym(158)) && (self.f_rU_134() < 0.45)) {
                    self.f_SPARK_1099_0(&S_6414, a_6418.tip_.get()[0], a_6418.tip_.get()[1], q_6419, (-9.0 * a_6418.dir_.get()), (-14), 8, 7, 1);
                }
                if (a_6418.act_.get() != a_6418.pa_.get()) {
                    if (a_6418.act_.get() == Sym(187)) {
                        self.f_SPARK_1099_1(&S_6414, (a_6418.x_.get() - 5.0), a_6418.y_.get(), 7, (-14), (-26), 8, 12, (if (S_6414.wi_.get() == 10.0) { 1 } else { 0 }));
                        self.f_SPARK_1099_1(&S_6414, (a_6418.x_.get() + 5.0), a_6418.y_.get(), 7, 14, (-26), 8, 12, (if (S_6414.wi_.get() == 10.0) { 1 } else { 0 }));
                    }
                    if (a_6418.act_.get() == Sym(192)) {
                        self.f_SPARK_1099_1(&S_6414, (a_6418.x_.get() - (6.0 * a_6418.dir_.get())), (a_6418.y_.get() - 1.0), 6, (-6), (-24), 14, 10, 2);
                    }
                    if (a_6418.act_.get() == Sym(190)) {
                        self.f_SPARK_1099_0(&S_6414, a_6418.tip_.get()[0], a_6418.tip_.get()[1], 3, (26.0 * a_6418.dir_.get()), (-18), 8, 6, 1);
                    }
                    if (a_6418.act_.get() == Sym(189)) {
                        let _ = S_6414.rg_.r().push(Arr::<f64>::of(vec![(a_6418.x_.get() + (8.0 * a_6418.dir_.get())), a_6418.y_.get(), 0.0]));
                    }
                }
                if (((a_6418.act_.get() == Sym(173)) && (q_6419 != 0)) && (self.f_rU_134() < 0.5)) {
                    self.f_SPARK_1099_1(&S_6414, a_6418.mz_.get()[0], a_6418.mz_.get()[1], 1, 0, (-10), 26, 10, (if (S_6414.wi_.get() == 3.0) { 1 } else { 0 }));
                }
                if (((a_6418.act_.get() == Sym(193)) && (q_6419 != 0)) && (self.f_rU_134() < 0.6)) {
                    self.f_SPARK_1099_1(&S_6414, (a_6418.x_.get() + self.f_rR_135_0((-7), 7)), a_6418.y_.get(), 1, 0, (-14), 12, 7, 3);
                }
                if ((a_6418.act_.get() == Sym(188)) && ((T_6422 - { let t4 = a_6418.rt_.get(); if tr(t4) { t4 } else { 0.0 } }) > 1.5)) {
                    a_6418.rt_.set(T_6422);;
                    let _ = S_6414.rg_.get().push(Arr::<f64>::of(vec![(if (n_6420 == Sym(71)) { a_6418.tip_.get()[0] } else { a_6418.mz_.get()[0] }), m::max((a_6418.mz_.get()[1] + 1.0), (self.f_shore_1019_1(a_6418.mz_.get()[0], S_6414.lv_.get()) + 1.0)), 0.0]));
                }
                a_6418.pa_.set(a_6418.act_.get());;
            }
            i_6417 = i_6417 + 1;
        }
        CO_6427 = Arr::<Arr<f64>>::of(vec![wh_6423.clone(), sn_6425.clone(), mu_6424.clone(), gl__6426.clone()]);
        i_2_8939 = (S_6414.sp2_.r().len() - 1);;
        'l2: while (i_2_8939 >= 0) {
            'c2: {
                q_2_8936 = S_6414.sp2_.r().get(i_2_8939);;
                {  let t5 = q_2_8936.t_.get(); let t6 = (t5 + dt_6416); q_2_8936.t_.set(t6);  };
                {  let t7 = q_2_8936.vy_.get(); let t8 = (t7 + (((if (q_2_8936.c_.get() == 3.0) { 26 } else { 78 }) as f64) * dt_6416)); q_2_8936.vy_.set(t8);  };
                {  let t9 = q_2_8936.x_.get(); let t10 = (t9 + (q_2_8936.vx_.get() * dt_6416)); q_2_8936.x_.set(t10);  };
                {  let t11 = q_2_8936.y_.get(); let t12 = (t11 + (q_2_8936.vy_.get() * dt_6416)); q_2_8936.y_.set(t12);  };
                if (((q_2_8936.t_.get() > 1.5) || (q_2_8936.y_.get() > 60.0)) || ((q_2_8936.vy_.get() > 0.0) && (q_2_8936.y_.get() > 56.0))) {
                    let _ = S_6414.sp2_.r().splice((i_2_8939 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_3_8946 = CO_6427.getf(q_2_8936.c_.get());;
                x_6421 = (if (q_2_8936.c_.get() == 3.0) { (0.5 * (1.0 - (q_2_8936.t_.get() / 1.5))) } else { 0.95 });;
                self.f_pd2_648_1(q_2_8936.x_.get(), q_2_8936.y_.get(), 99, &a_3_8946, x_6421);
                self.f_pd2_648_1(q_2_8936.x_.get(), (q_2_8936.y_.get() - 1.0), 99, &a_3_8946, (x_6421 * 0.7));
                if ((i_2_8939 % 2) != 0) {
                    self.f_pd2_648_1((q_2_8936.x_.get() + 1.0), q_2_8936.y_.get(), 99, &a_3_8946, (x_6421 * 0.7));
                }
            }
            i_2_8939 = i_2_8939 - 1;
        }
        i_3_8940 = (S_6414.rg_.r().len() - 1);;
        'l3: while (i_3_8940 >= 0) {
            'c3: {
                q_3_8937 = S_6414.rg_.r().get(i_3_8940);;
                {  let t13 = q_3_8937.get(2); let t14 = (t13 + dt_6416); q_3_8937.set(2, t14);  };
                if (q_3_8937.get(2) > 1.6) {
                    let _ = S_6414.rg_.r().splice((i_3_8940 as f64), 1.0, vec![]);
                    break 'c3;
                }
                a_4_8947 = (0.45 * (1.0 - (q_3_8937.get(2) / 1.6)));;
                x_3_8950 = (1.0 + (q_3_8937.get(2) * 5.0));;
                n_3_8943 = 0;;
                'l4: while (n_3_8943 < 14) {
                    self.f_pm_625_1((q_3_8937.get(0) + (m::cos((((n_3_8943 as f64) * 6.283185307179586) / 14.0)) * x_3_8950)), (q_3_8937.get(1) + ((m::sin((((n_3_8943 as f64) * 6.283185307179586) / 14.0)) * x_3_8950) * 0.34)), M_6415.d[66].get(), &wh_6423, a_4_8947);
                    n_3_8943 = n_3_8943 + 1;
                }
            }
            i_3_8940 = i_3_8940 - 1;
        }
        a_5_8948 = self.f_G_BR_1101(&S_6414);;
        if (a_5_8948 > 0.05) {
            i_4_8941 = 0;;
            'l5: while (i_4_8941 < 10) {
                'c5: {
                    n_4_8944 = self.st.char_at(self.g_ORD_5789, (i_4_8941 as f64));;
                    q_4_8938 = S_6414.A_.r().dg(n_4_8944);;
                    if ((((q_4_8938.md_.get() == 0.0) || (q_4_8938.sk_.get() > 9.0)) || (n_4_8944 == Sym(69))) || (n_4_8944 == Sym(81))) {
                        break 'c5;
                    }
                    x_4_8951 = (((T_6422 * 0.42) + (q_4_8938.ph_.get() * 0.37)) % 1.0);;
                    if (x_4_8951 > 0.6) {
                        break 'c5;
                    }
                    j_6428 = 0;
                    'l6: while (j_6428 < 4) {
                        self.f_pd2_648_2(((q_4_8938.mz_.get()[0] + (q_4_8938.dir_.get() * ((1.5 + (x_4_8951 * 7.0)) + ((i32i(j_6428) & i32i(1)) as f64)))) + ((k_6413.wf_.get() * x_4_8951) * 8.0)), ((q_4_8938.mz_.get()[1] - (x_4_8951 * 4.0)) + (((i32i(j_6428) >> (1 & 31)) * (if (j_6428 == 3) { 1 } else { 1 })) as f64)), 99, [255.0, 255.0, 255.0], ((a_5_8948 * 0.62) * (1.0 - (x_4_8951 / 0.6))));
                        j_6428 = j_6428 + 1;
                    }
                }
                i_4_8941 = i_4_8941 + 1;
            }
        }
    }

    fn f_pd2_648_3(&self, x_4446: f64, y_4447: i64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = y_4447;;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_dry_1102(&self, x_6430: f64, y_6431: f64) -> bool {
        return (((x_6430 < 19.0) && (y_6431 > 39.0)) && (y_6431 < 51.0));
    }

    fn f_pd2_648_4(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_5(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_pd2_648_7(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = i64f(m::floor(y_4447));;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pI_615_2(&self, x_4139: i64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + (x_4139 as f64)) + 548.0);
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8080: i64 = 0;
        let mut y_2_8081: i64 = 0;
        x_2_8080 = i64f(m::floor(x_4446));;
        y_2_8081 = y_4447;;
        if (((((x_2_8080 < 0) || (y_2_8081 < 0)) || (x_2_8080 >= 128)) || (y_2_8081 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8081 * 136) + x_2_8080) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8081 * 128) + x_2_8080) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SPARK_1099_2(&self, S_6403: &R<S8>, x_6404: f64, y_6405: i64, n_6406: i64, vx_6407: i64, vy_6408: i64, sx_6409: i64, sy_6410: i64, c_6411: i64) {
        let mut i_6412: i64 = 0;
        i_6412 = 0;
        'l1: while ((i_6412 < n_6406) && (S_6403.sp2_.r().len() < 90)) {
            let _ = S_6403.sp2_.get().push({ let t0: f64 = (x_6404 + self.f_rR_135_0((-1), 1)); let t1: f64 = ((y_6405 as f64) + self.f_rR_135_0((-1), 1)); let t2: f64 = ((vx_6407 as f64) + self.f_rR_135_0((-sx_6409), sx_6409)); let t3: f64 = ((vy_6408 as f64) + self.f_rR_135_0((-sy_6410), sy_6410)); let t4: f64 = 1e-7; let t5: f64 = (c_6411 as f64); R::new(S24 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_6412 = i_6412 + 1;
        }
    }

    fn f_FALL_1103(&self, k_6432: &R<S12>, S_6433: &R<S8>, M_6434: &R<S28>) {
        let mut P_6435: Arr<f64> = <Arr<f64>>::u();
        let mut G_6436: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6437: f64 = f64::NAN;
        let mut i_6438: i64 = 0;
        let mut j_6439: f64 = f64::NAN;
        let mut r_6440: R<S25> = <R<S25>>::u();
        let mut x_6441: i64 = 0;
        let mut y_6442: i64 = 0;
        let mut a_6443: f64 = f64::NAN;
        let mut dk_6444: f64 = f64::NAN;
        let mut sl_6445: f64 = f64::NAN;
        let mut am_6446: f64 = f64::NAN;
        let mut hi_6447: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6448: Arr<f64> = <Arr<f64>>::u();
        let mut len_6449: i64 = 0;
        let mut q_6450: Arr<f64> = <Arr<f64>>::u();
        let mut off_6451: bool = false;
        let mut h_6452: i64 = 0;
        let mut am_2_8953: f64 = f64::NAN;
        let mut a_2_8954: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_8955: Arr<f64> = <Arr<f64>>::u();
        let mut a_4_8956: f64 = f64::NAN;
        let mut q_3_8958: f64 = f64::NAN;
        let mut q_4_8959: bool = false;
        let mut q_5_8960: R<S29> = <R<S29>>::u();
        let mut q_6_8961: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_8962: f64 = f64::NAN;
        let mut q_8_8963: f64 = f64::NAN;
        let mut x_3_8965: f64 = f64::NAN;
        let mut x_4_8966: f64 = f64::NAN;
        let mut x_5_8967: f64 = f64::NAN;
        let mut x_6_8968: f64 = f64::NAN;
        let mut x_7_8969: f64 = f64::NAN;
        let mut x_8_8970: f64 = f64::NAN;
        let mut j_3_8972: i64 = 0;
        let mut j_4_8973: i64 = 0;
        let mut j_5_8974: i64 = 0;
        let mut j_6_8975: i64 = 0;
        let mut y_3_8977: f64 = f64::NAN;
        let mut y_4_8978: f64 = f64::NAN;
        let mut y_5_8979: f64 = f64::NAN;
        let mut y_6_8980: f64 = f64::NAN;
        let mut y_7_8981: i64 = 0;
        let mut i_2_8982: i64 = 0;
        let mut i_3_8983: i64 = 0;
        let mut i_4_8984: i64 = 0;
        let mut i_5_8985: i64 = 0;
        let mut i_6_8986: i64 = 0;
        let mut r_3_8988: R<S26> = <R<S26>>::u();
        let mut r_4_8989: R<S27> = <R<S27>>::u();
        let mut r_5_8990: [f64; 3] = <[f64; 3]>::u();
        let mut r_6_8991: i64 = 0;
        P_6435 = S_6433.P_.get();
        G_6436 = S_6433.G_.get();
        dt_6437 = k_6432.dt_.get();
        dk_6444 = (1.0 - k_6432.w3_.get()[0]);
        sl_6445 = (((P_6435.get(4) * 0.95) + (P_6435.get(10) * 0.3)) + (P_6435.get(2) * 0.12));
        am_6446 = ((((P_6435.get(2) * 0.42) + (P_6435.get(8) * 1.0)) + (P_6435.get(4) * 0.8)) + (P_6435.get(10) * 0.3));
        hi_6447 = self.f_C_1(&(if (dk_6444 > 0.5) { Arr::of(vec![192.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        sh_6448 = self.f_C_1(&(if (dk_6444 > 0.5) { Arr::of(vec![20.0, 28.0, 60.0]) } else { Arr::of(vec![76.0, 96.0, 144.0]) }));
        len_6449 = i64f(m::round(((3.0 + (4.0 * P_6435.get(8))) + (2.0 * P_6435.get(4)))));
        off_6451 = false;
        if off_6451 {
            return;
        }
        a_6443 = (((P_6435.get(2) * 0.5) + (P_6435.get(8) * 0.2)) + (P_6435.get(4) * 0.6));;
        if (a_6443 > 0.03) {
            q_6450 = self.f_PCOL_1017(Sym(271), &S_6433, k_6432.w3_.get());;
            x_6441 = 0;;
            'l1: while (x_6441 < 128) {
                'c1: {
                    j_6439 = (((self.f_torn_737((((x_6441 as f64) * 0.33) + (S_6433.T_.get() * 0.5))) * 0.32) + (0.5 * m::sin((((x_6441 as f64) * 0.06) + (S_6433.T_.get() * 0.12))))) - 0.1);;
                    if (j_6439 < 0.04) {
                        break 'c1;
                    }
                    y_6442 = 20;;
                    'l2: while (y_6442 < 44) {
                        self.f_pd2_648_3(((x_6441 as f64) + ((((44 - y_6442) as f64) * (-sl_6445)) * 0.5)), y_6442, 1.7, &q_6450, (a_6443 * m::min(0.65, j_6439)));
                        y_6442 = y_6442 + 1;
                    }
                }
                x_6441 = x_6441 + 1;
            }
        }
        i_6438 = 0;;
        'l3: while (i_6438 < 72) {
            'c3: {
                r_6440 = S_6433.rn_.r().get(i_6438);;
                if ((!r_6440.on_.get() && (r_6440.y_.get() > 0.0)) && (am_6446 < 0.01)) {
                    break 'c3;
                }
                {  let t0 = r_6440.y_.get(); let t1 = (t0 + ((dt_6437 * ((60.0 + (38.0 * P_6435.get(8))) + (26.0 * P_6435.get(4)))) * r_6440.s_.get())); r_6440.y_.set(t1);  };
                {  let t2 = r_6440.x_.get(); let t3 = (t2 + ((dt_6437 * sl_6445) * 72.0)); r_6440.x_.set(t3);  };
                if (r_6440.y_.get() > 65.0) {
                    if (r_6440.on_.get() && tr(r_6440.d_.get())) {
                        x_3_8965 = r_6440.x_.get();;
                        y_3_8977 = self.f_rR_135_0(54, 62);;
                        if ((self.g_B_4029.r().geti(self.f_pI_615_0(self.f_clamp_2_2(i64f(m::round(x_3_8965)), 0, 127), i64f(m::round(y_3_8977)))) as f64) == M_6434.d[66].get()) {
                            if (S_6433.rg_.r().len() < 4) { let _ = S_6433.rg_.r().push(Arr::<f64>::of(vec![x_3_8965, y_3_8977, 0.4])); }
                        } else {
                            if ((S_6433.sp2_.r().len() < 70) && (self.f_rU_134() < 0.5)) {
                                self.f_SPARK_1099_1(&S_6433, x_3_8965, (y_3_8977 - 1.0), 2, 0, (-13), 9, 4, 0);
                            }
                        }
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6440.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-34.0 * sl_6445) - 6.0), 130); r_6440.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6446); r_6440.on_.set(t6); };
                }
                if !r_6440.on_.get() {
                    break 'c3;
                }
                q_3_8958 = (if tr(r_6440.d_.get()) { 99.0 } else { 4.4 });;
                j_3_8972 = 0;;
                'l4: while (j_3_8972 < len_6449) {
                    'c4: {
                        x_4_8966 = (r_6440.x_.get() - (sl_6445 * (j_3_8972 as f64)));;
                        y_4_8978 = (r_6440.y_.get() - (j_3_8972 as f64));;
                        if (self.f_dry_1102(x_4_8966, y_4_8978) || (((y_4_8978 < 18.0) && (x_4_8966 < 62.0)) && ((i_6438 % 2) != 0))) {
                            break 'c4;
                        }
                        self.f_pd2_648_4((x_4_8966 + 1.0), y_4_8978, q_3_8958, &sh_6448, 0.16);
                        self.f_pd2_648_4(x_4_8966, y_4_8978, q_3_8958, &hi_6447, ((if tr(r_6440.d_.get()) { 0.72 } else { 0.42 }) * (if (j_3_8972 > (len_6449 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_3_8972 = j_3_8972 + 1;
                }
            }
            i_6438 = i_6438 + 1;
        }
        am_2_8953 = (P_6435.get(3) + (P_6435.get(10) * 0.3));;
        if ((am_2_8953 > 0.01) || tr(S_6433.fkn_.get())) {
            S_6433.fkn_.set(0.0);;
            i_2_8982 = 0;;
            'l5: while (i_2_8982 < 52) {
                'c5: {
                    r_3_8988 = S_6433.fk2_.r().get(i_2_8982);;
                    {  let t7 = r_3_8988.y_.get(); let t8 = (t7 + ((dt_6437 * (4.0 + (r_3_8988.d_.get() * 5.0))) * (1.0 + (P_6435.get(10) * 1.8)))); r_3_8988.y_.set(t8);  };
                    {  let t9 = r_3_8988.x_.get(); let t10 = (t9 + (dt_6437 * ((k_6432.wf_.get() * 9.0) + (P_6435.get(10) * 4.0)))); r_3_8988.x_.set(t10);  };
                    if (r_3_8988.y_.get() > 65.0) {
                        {  let t11 = (-3.0 - (self.f_rU_134() * 6.0)); r_3_8988.y_.set(t11); };
                        {  let t12 = self.f_rR_135_0((-10), 128); r_3_8988.x_.set(t12); };
                        {  let t13 = (self.f_rU_134() < am_2_8953); r_3_8988.on_.set(t13); };
                    }
                    if !r_3_8988.on_.get() {
                        break 'c5;
                    }
                    {  let t14 = S_6433.fkn_.get(); let n_ = t14 + 1.0; S_6433.fkn_.set(n_);  };
                    x_5_8967 = (r_3_8988.x_.get() + (m::sin(((S_6433.T_.get() * 0.8) + r_3_8988.ph_.get())) * 2.2));;
                    if self.f_dry_1102(x_5_8967, r_3_8988.y_.get()) {
                        break 'c5;
                    }
                    q_4_8959 = (r_3_8988.d_.get() > 0.5);;
                    self.f_pd2_648_5(x_5_8967, r_3_8988.y_.get(), (if q_4_8959 { 99.0 } else { 4.4 }), [255.0, 255.0, 255.0], 0.95);
                    if q_4_8959 {
                        self.f_pd2_648_2((x_5_8967 + 1.0), r_3_8988.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                        self.f_pd2_648_2(x_5_8967, (r_3_8988.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                        self.f_pd2_648_2((x_5_8967 + 1.0), (r_3_8988.y_.get() + 1.0), 99, [212.0, 224.0, 248.0], 0.9);
                    }
                }
                i_2_8982 = i_2_8982 + 1;
            }
        }
        i_3_8983 = 0;;
        'l6: while (i_3_8983 < 24) {
            'c6: {
                r_4_8989 = S_6433.hs_.r().get(i_3_8983);;
                if !r_4_8989.on_.get() {
                    if (P_6435.get(9) < 0.02) {
                        break 'c6;
                    }
                    {  let t15 = r_4_8989.w_.get(); let t16 = (t15 - dt_6437); r_4_8989.w_.set(t16);  };
                    if (r_4_8989.w_.get() < 0.0) {
                        {  let t17 = self.f_rR_135_1(0.1, 0.7); r_4_8989.w_.set(t17); };
                        if (self.f_rU_134() < P_6435.get(9)) {
                            r_4_8989.on_.set(true);;
                            {  let t18 = self.f_rR_135_0((-24), (-3)); r_4_8989.y_.set(t18); };
                            {  let t19 = self.f_rR_135_0(4, 126); r_4_8989.x_.set(t19); };
                            r_4_8989.b_.set(0.0);;
                            r_4_8989.v_.set(80.0);;
                            {  let t20 = self.f_rR_135_0((-2), 6); r_4_8989.vx_.set(t20); };
                            {  let t21 = self.f_rR_135_0(52, 62); r_4_8989.g_.set(t21); };
                            if (r_4_8989.x_.get() < 20.0) {
                                r_4_8989.g_.set(37.0);;
                            }
                            j_4_8973 = 0;;
                            'l7: while (j_4_8973 < 10) {
                                q_5_8960 = S_6433.A_.r().dg(self.st.char_at(self.g_ORD_5789, (j_4_8973 as f64)));;
                                if (((q_5_8960.md_.get() == 3.0) && (q_5_8960.sk_.get() < 1.0)) && (m::abs((q_5_8960.x_.get() - r_4_8989.x_.get())) < (self.g_HALF_5787.dg(self.st.char_at(self.g_ORD_5789, (j_4_8973 as f64))) * 0.45))) {
                                    r_4_8989.g_.set((q_5_8960.y_.get() - ({ let t22: f64 = 20.0; let t23: f64 = 11.0; let t24: f64 = 9.0; let t25: f64 = 11.0; let t26: f64 = 10.0; let t27: f64 = 20.0; let t28: f64 = 7.0; let t29: f64 = 8.0; let t30: f64 = 9.0; let t31: f64 = 12.0; R::new(S52 { d: [Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31)], x: Default::default() }) }).dg(self.st.char_at(self.g_ORD_5789, (j_4_8973 as f64)))));;
                                }
                                j_4_8973 = j_4_8973 + 1;
                            }
                        }
                    }
                    break 'c6;
                }
                {  let t32 = r_4_8989.y_.get(); let t33 = (t32 + (r_4_8989.v_.get() * dt_6437)); r_4_8989.y_.set(t33);  };
                {  let t34 = r_4_8989.x_.get(); let t35 = (t34 + (r_4_8989.vx_.get() * dt_6437)); r_4_8989.x_.set(t35);  };
                if tr(r_4_8989.b_.get()) {
                    {  let t36 = r_4_8989.v_.get(); let t37 = (t36 + (150.0 * dt_6437)); r_4_8989.v_.set(t37);  };
                }
                if ((r_4_8989.y_.get() >= r_4_8989.g_.get()) && (r_4_8989.v_.get() > 0.0)) {
                    if (r_4_8989.b_.get() > 1.0) {
                        r_4_8989.on_.set(false);;
                        break 'c6;
                    }
                    {  let t38 = r_4_8989.b_.get(); let n_ = t38 + 1.0; r_4_8989.b_.set(n_);  };
                    r_4_8989.v_.set(((if (r_4_8989.b_.get() == 1.0) { (-44) } else { (-24) }) as f64));;
                    {  let t39 = self.f_rR_135_0((-15), 17); r_4_8989.vx_.set(t39); };
                    r_4_8989.y_.set(r_4_8989.g_.get());;
                    if (r_4_8989.g_.get() < 50.0) {
                        {  let t40 = (((if (self.f_rU_134() < 0.5) { (-1) } else { 1 }) as f64) * self.f_rR_135_0(12, 22)); r_4_8989.vx_.set(t40); };
                        {  let t41 = self.f_rR_135_0(54, 60); r_4_8989.g_.set(t41); };
                        r_4_8989.b_.set(1.0);;
                        r_4_8989.v_.set(-34.0);;
                    }
                }
                x_6_8968 = r_4_8989.x_.get();;
                y_5_8979 = r_4_8989.y_.get();;
                if self.f_dry_1102(x_6_8968, y_5_8979) {
                    break 'c6;
                }
                if (r_4_8989.v_.get() > 60.0) {
                    self.f_pd2_648_1(x_6_8968, (y_5_8979 - 2.0), 99, &hi_6447, 0.4);
                }
                self.f_pd2_648_6(x_6_8968, y_5_8979, 99, [255.0, 255.0, 255.0], 1);
                self.f_pd2_648_6((x_6_8968 + 1.0), y_5_8979, 99, [255.0, 255.0, 255.0], 1);
                self.f_pd2_648_6(x_6_8968, (y_5_8979 + 1.0), 99, [238.0, 246.0, 255.0], 1);
                self.f_pd2_648_6((x_6_8968 + 1.0), (y_5_8979 + 1.0), 99, [180.0, 196.0, 232.0], 1);
            }
            i_3_8983 = i_3_8983 + 1;
        }
        if (G_6436.get(9) > 0.01) {
            a_2_8954 = self.f_PCOL_1017(Sym(293), &S_6433, k_6432.w3_.get());;
            q_6_8961 = self.f_PCOL_1017(Sym(292), &S_6433, k_6432.w3_.get());;
            i_4_8984 = 0;;
            'l8: while (i_4_8984 < 120) {
                'c8: {
                    r_5_8990 = S_6433.hp_.r().get(i_4_8984);;
                    if (r_5_8990[2] > G_6436.get(9)) {
                        break 'c8;
                    }
                    j_5_8974 = self.g_B_4029.r().getif(self.f_pI_615_1(r_5_8990[0], r_5_8990[1]));;
                    if !(self.g_GND_5819.r().geti(j_5_8974) != 0) {
                        break 'c8;
                    }
                    self.f_pd2_648_7(r_5_8990[0], r_5_8990[1], 4.45, &a_2_8954, 1);
                    if ((i_4_8984 % 2) != 0) {
                        self.f_pd2_648_7((r_5_8990[0] + 1.0), r_5_8990[1], 4.45, &q_6_8961, 1);
                    }
                }
                i_4_8984 = i_4_8984 + 1;
            }
        }
        if (G_6436.get(10) > 0.05) {
            a_3_8955 = self.f_PCOL_1017(Sym(278), &S_6433, k_6432.w3_.get());;
            i_5_8985 = 0;;
            'l9: while (i_5_8985 < 7) {
                x_7_8969 = vg(&([6.0, 112.0, 98.0, 121.0, 92.0, 104.0, 2.0]), i_5_8985);;
                y_6_8980 = vg(&([54.0, 60.0, 57.0, 56.0, 51.0, 62.0, 58.0]), i_5_8985);;
                q_7_8962 = (vg(&([4.0, 5.0, 4.0, 4.0, 4.0, 5.0, 3.0]), i_5_8985) * G_6436.get(10));;
                j_6_8975 = (-(i64f(m::round(q_7_8962))));;
                'l10: while ((j_6_8975 as f64) <= q_7_8962) {
                    r_6_8991 = i64f(m::round(((1.2 * (1.0 - (((j_6_8975 * j_6_8975) as f64) / ((q_7_8962 * q_7_8962) + 1.0)))) + (0.5 * self.f_torn_737((x_7_8969 + ((j_6_8975 as f64) * 0.8)))))));;
                    h_6452 = 0;
                    'l11: while (h_6452 <= r_6_8991) {
                        if ((((x_7_8969 + (j_6_8975 as f64)) >= 0.0) && ((x_7_8969 + (j_6_8975 as f64)) < 128.0)) && (self.g_GND_5819.r().geti(self.g_B_4029.r().getif(self.f_pI_615_2(i64f(m::round((x_7_8969 + (j_6_8975 as f64)))), (y_6_8980 + (h_6452 as f64))))) != 0)) {
                            self.f_pd2_648_4((x_7_8969 + (j_6_8975 as f64)), (y_6_8980 + (h_6452 as f64)), 4.45, &a_3_8955, (if ((h_6452 == r_6_8991) && (r_6_8991 != 0)) { 0.55 } else { 0.9 }));
                        }
                        h_6452 = h_6452 + 1;
                    }
                    j_6_8975 = j_6_8975 + 1;
                }
                i_5_8985 = i_5_8985 + 1;
            }
        }
        a_4_8956 = ((((P_6435.get(8) * 0.95) + (P_6435.get(2) * 0.25)) + (P_6435.get(4) * 0.4)) + (P_6435.get(10) * 0.2));;
        if (a_4_8956 > 0.05) {
            i_6_8986 = 0;;
            'l12: while (i_6_8986 < 5) {
                x_8_8970 = vg(&([20.0, 22.0, 21.0, 23.0, 24.0]), i_6_8986);;
                if ((i_6_8986 as f64) > (a_4_8956 * 5.5)) {
                    break 'l12;
                }
                y_7_8981 = (40 + (if (i_6_8986 != 0) { i_6_8986 } else { 0 }));;
                'l13: while (y_7_8981 < 51) {
                    q_8_8963 = (((((((y_7_8981 as f64) * 1.1) - (S_6433.T_.get() * 26.0)) - ((i_6_8986 * 5) as f64)) % 9.0) + 9.0) % 9.0);;
                    if (q_8_8963 < (2.0 + (a_4_8956 * 3.0))) {
                        self.f_pd2_648_8((x_8_8970 + ((if (y_7_8981 > 47) { 1 } else { 0 }) as f64)), y_7_8981, 99, &hi_6447, 0.8);
                    }
                    y_7_8981 = y_7_8981 + 1;
                }
                if ((i_6_8986 < 3) && (self.f_rU_134() < ((dt_6437 * 5.0) * a_4_8956))) {
                    self.f_SPARK_1099_2(&S_6433, (x_8_8970 + 1.0), 51, 2, 0, (-14), 9, 4, 0);
                }
                i_6_8986 = i_6_8986 + 1;
            }
        }
    }

    fn f_anon_1121(&self, k_6560: &R<S12>, S_6561: &R<S8>, M_6562: &R<S28>) {
        self.f_LIGHTS_1084(&k_6560, &S_6561, &M_6562);
        self.f_DOINGS_1100(&k_6560, &S_6561, &M_6562);
        self.f_FALL_1103(&k_6560, &S_6561, &M_6562);
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S28>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8075: R<S20> = <R<S20>>::u();
        let mut r_2_8077: i64 = 0;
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
                q_3_8075 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8075.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8075.a_.set(t7);  };
                if (q_3_8075.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8075.a_.get() / 0.85));;
                if tr(q_3_8075.w_.get()) {
                    r_4444 = (1.0 + (q_3_8075.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625_1((q_3_8075.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8075.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[112].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8077 = i64f(m::round((q_3_8075.a_.get() * 4.0)));;
                    self.f_pd2_648_2(((q_3_8075.x_.get() - 1.0) - (r_2_8077 as f64)), ((q_3_8075.y_.get() - 2.0) + ((if (r_2_8077 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_2(((q_3_8075.x_.get() + 1.0) + (r_2_8077 as f64)), ((q_3_8075.y_.get() - 2.0) + ((if (r_2_8077 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_2(q_3_8075.x_.get(), (q_3_8075.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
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
        let mut hi_2_8061: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8061 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648_4(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648_4((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8061, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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
            self.f_pd2_648_5(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_5((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_5(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_5((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_1106(&self, c_6479: &R<S9>, o_6480: &R<S0>) {
        let l_g_PQ9_6472 = self.g_PQ9_6472.sl();
        let l_g_PK9_6471 = self.g_PK9_6471.sl();
        let l_g_LUT_6462 = self.g_LUT_6462.sl();
        let l_g_RIM_6463 = self.g_RIM_6463.sl();
        let l_g_SNO_6464 = self.g_SNO_6464.sl();
        let l_g_NC_6467 = self.g_NC_6467.sl();
        let l_g_GM_6469 = self.g_GM_6469.sl();
        let l_g_D_6457 = self.g_D_6457.sl();
        let l_g_EM_6465 = self.g_EM_6465.sl();
        let l_g_DN_6458 = self.g_DN_6458.sl();
        let l_g_NS_6466 = self.g_NS_6466.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6481: R<S12> = <R<S12>>::u();
        let mut x0_6482: Sym = Sym(0);
        let mut S_6483: R<S8> = <R<S8>>::u();
        let mut dt_6484: f64 = f64::NAN;
        let mut x_6485: i64 = 0;
        let mut y_6486: i64 = 0;
        let mut i_6487: i64 = 0;
        let mut j_6488: i64 = 0;
        let mut e1_6489: f64 = f64::NAN;
        let mut wd_6490: f64 = f64::NAN;
        let mut wn_6491: f64 = f64::NAN;
        let mut w3_6492: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6493: f64 = f64::NAN;
        let mut wi_6494: i64 = 0;
        let mut G_6495: R<S13> = <R<S13>>::u();
        let mut gc_6496: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6497: f64 = f64::NAN;
        let mut vg_6498: f64 = f64::NAN;
        let mut back_6499: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6500: f64 = f64::NAN;
        let mut wr_6501: f64 = f64::NAN;
        let mut st_6502: f64 = f64::NAN;
        let mut sno_6503: f64 = f64::NAN;
        let mut wash_6504: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6505: f64 = f64::NAN;
        let mut fl_6506: f64 = f64::NAN;
        let mut pa_6507: bool = false;
        let mut ph_6508: i64 = 0;
        let mut ck_6509: bool = false;
        let mut q_6510: R<S14> = <R<S14>>::u();
        let mut op_6511: R<S15> = <R<S15>>::u();
        let mut col_6512: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6513: f64 = f64::NAN;
        let mut resp_6514: f64 = f64::NAN;
        let mut g1_6515: f64 = f64::NAN;
        let mut u_6516: f64 = f64::NAN;
        let mut v_6517: f64 = f64::NAN;
        let mut a_6518: f64 = f64::NAN;
        let mut p_6519: i64 = 0;
        let mut rm_6520: f64 = f64::NAN;
        let mut sn_6521: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6522: f64 = f64::NAN;
        let mut gy_6523: f64 = f64::NAN;
        let mut key_6524: i64 = 0;
        let mut ss_6525: f64 = f64::NAN;
        let mut ez_6526: f64 = f64::NAN;
        let mut eg_6527: f64 = f64::NAN;
        let mut s0b_6528: f64 = f64::NAN;
        let mut rk_6529: f64 = f64::NAN;
        let mut tr_6530: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6531: f64 = f64::NAN;
        let mut s1_6532: f64 = f64::NAN;
        let mut s2_6533: f64 = f64::NAN;
        let mut sa_6534: f64 = f64::NAN;
        let mut Z_6535: Ta<u8> = <Ta<u8>>::u();
        let mut m_6536: i64 = 0;
        let mut d_6537: f64 = f64::NAN;
        let mut s_6538: f64 = f64::NAN;
        let mut r_6539: f64 = f64::NAN;
        let mut g_6540: f64 = f64::NAN;
        let mut b_6541: f64 = f64::NAN;
        let mut u1_6542: f64 = f64::NAN;
        let mut l1_6543: f64 = f64::NAN;
        let mut o_2_8993: i64 = 0;
        let mut x0_3_8995: f64 = f64::NAN;
        let mut i_2_8996: i64 = 0;
        let mut i_3_8997: i64 = 0;
        let mut i_4_8998: i64 = 0;
        let mut i_5_8999: i64 = 0;
        let mut i_6_9000: i64 = 0;
        let mut i_7_9001: f64 = f64::NAN;
        let mut i_8_9002: i64 = 0;
        let mut i_9_9003: i64 = 0;
        let mut i_10_9004: i64 = 0;
        let mut i_11_9005: i64 = 0;
        let mut wash_2_9006: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9009: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9010: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9011: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9017: f64 = f64::NAN;
        let mut j_4_9018: i64 = 0;
        let mut p_3_9023: i64 = 0;
        let mut p_4_9024: f64 = f64::NAN;
        let mut p_5_9025: f64 = f64::NAN;
        let mut x_3_9027: i64 = 0;
        let mut x_4_9028: i64 = 0;
        let mut x_5_9029: i64 = 0;
        let mut y_3_9033: i64 = 0;
        let mut y_4_9034: i64 = 0;
        let mut s_3_9043: f64 = f64::NAN;
        let mut s_4_9044: i64 = 0;
        k_6481 = self.f_wk_88(&c_6479, &o_6480);
        if (self.g_def_6453.pal_.get().some() && o_6480.page_.get().some()) {
            x0_6482 = o_6480.page_.get();;
            k_6481.storm_.set((x0_6482 == Sym(134)));;
            k_6481.snow_.set((x0_6482 == Sym(135)));;
            k_6481.rain_.set((((((x0_6482 == Sym(133)) || (x0_6482 == Sym(134))) || (x0_6482 == Sym(137))) || (x0_6482 == Sym(138))) || (x0_6482 == Sym(139))));;
        }
        S_6483 = c_6479.st_.r().pc_.get();
        dt_6484 = k_6481.dt_.get();
        self.g_DD_4030.set(self.g_D_6457.clone());;
        if !S_6483.clone().some() {
            S_6483 = { let t0 = c_6479.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6481.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6481.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6481.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6481.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6481.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6481.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_6453.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { ox_: Cell::new(f64::NAN), W_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), T_: Cell::new(t9), cl_: Cell::new(t5), sfr_: JC::new(<R<S22>>::u()), Ld_: JC::new(<Arr<f64>>::u()), dfa_: Cell::new(f64::NAN), wv_: Cell::new(t12), A_: JC::new(<R<S23>>::u()), lv_: Cell::new(f64::NAN), wi_: Cell::new(f64::NAN), wet_: Cell::new(false), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), em_: Cell::new(f64::NAN), sp2_: JC::new(<Arr<R<S24>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), rn_: JC::new(<Arr<R<S25>>>::u()), fkn_: Cell::new(f64::NAN), fk2_: JC::new(<Arr<R<S26>>>::u()), hs_: JC::new(<Arr<R<S27>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), k0_: JC::new(<R<S12>>::u()), H_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), Gd_: JC::new(<Arr<f64>>::u()), wd_: Cell::new(f64::NAN), mi_: Cell::new(f64::NAN), fe_: Cell::new(f64::NAN), fx_: Cell::new(f64::NAN), tw_: Cell::new(f64::NAN), bg_: Cell::new(t16), fz_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S28>>::u()) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6483.base_.get());;
            S_6483.k0_.set(k_6481.clone());;
            S_6483.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6483.page_.set(o_6480.page_.get());;
            S_6483.wy_.set((o_6480.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6481, &S_6483) as f64); S_6483.wi_.set(t23); };
            S_6483.W_.r().setf(S_6483.wi_.get(), 1.0);;
            {  let t24 = S_6483.W_.r().slice(f64::NAN, f64::NAN); S_6483.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6481.el_.get(); S_6483.e3_.set(t26); t26 }; S_6483.e2_.set(t25); };
            self.f_anon_1107(&self.g_M_6456);
            if self.g_def_6453.init_.get().some() {
                self.f_anon_1108(&S_6483);
            }
        }
        e1_6489 = (1.0 - m::exp(((-dt_6484) * (if self.g_def_6453.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6483.T_.get(); let t28 = (t27 + dt_6484); S_6483.T_.set(t28);  };
        {  let t29 = S_6483.dr_.get(); let t30 = (t29 + (dt_6484 * (0.8 + (k_6481.wf_.get() * 9.0)))); S_6483.dr_.set(t30);  };
        {  let t31 = S_6483.wv_.get(); let t32 = (t31 + (dt_6484 * (1.6 + (k_6481.wf_.get() * 5.0)))); S_6483.wv_.set(t32);  };
        {  let t33 = S_6483.cx_.get(); let t34 = (t33 + (dt_6484 * (2.6 + (k_6481.wf_.get() * 9.0)))); S_6483.cx_.set(t34);  };
        {  let t35 = S_6483.la_.get(); let t36 = (t35 + ((((if (k_6481.lights_.get() || k_6481.rain_.get()) { 1 } else { 0 }) as f64) - S_6483.la_.get()) * e1_6489)); S_6483.la_.set(t36);  };
        {  let t37 = S_6483.wr_.get(); let t38 = (t37 + ((((if k_6481.rain_.get() { 1 } else { 0 }) as f64) - S_6483.wr_.get()) * e1_6489)); S_6483.wr_.set(t38);  };
        {  let t39 = S_6483.sn_.get(); let t40 = (t39 + ((((if k_6481.snow_.get() { 1 } else { 0 }) as f64) - S_6483.sn_.get()) * e1_6489)); S_6483.sn_.set(t40);  };
        {  let t41 = S_6483.cl_.get(); let t42 = (t41 + ((((if k_6481.cloudy_.get() { 1 } else { 0 }) as f64) - S_6483.cl_.get()) * e1_6489)); S_6483.cl_.set(t42);  };
        {  let t43 = S_6483.st_.get(); let t44 = (t43 + ((((if k_6481.storm_.get() { 1 } else { 0 }) as f64) - S_6483.st_.get()) * e1_6489)); S_6483.st_.set(t44);  };
        {  let t45 = S_6483.hz_.get(); let t46 = (t45 + ((k_6481.haze_.get() - S_6483.hz_.get()) * e1_6489)); S_6483.hz_.set(t46);  };
        if self.g_def_6453.pal_.get().some() {
            x0_3_8995 = (1.0 - m::exp(((-dt_6484) * 0.42)));;
            {  let t47 = S_6483.e3_.get(); let t48 = (t47 + ((k_6481.el_.get() - S_6483.e3_.get()) * x0_3_8995)); S_6483.e3_.set(t48);  };
            {  let t49 = S_6483.e2_.get(); let t50 = (t49 + ((S_6483.e3_.get() - S_6483.e2_.get()) * x0_3_8995)); S_6483.e2_.set(t50);  };
            k_6481.el_.set(S_6483.e2_.get());;
        }
        wd_6490 = self.f_clamp_2_0(((k_6481.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6491 = self.f_clamp_2_0(((0.12 - k_6481.el_.get()) / 0.5), 0, 1);
        w3_6492 = [wd_6490, ((1.0 - wd_6490) - wn_6491), wn_6491];
        {  let t51 = S_6483.bt_.get(); let t52 = (t51 + dt_6484); S_6483.bt_.set(t52);  };
        if (S_6483.bt_.get() > S_6483.bg_.get()) {
            S_6483.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6483.bg_.set(t53); };
            {  let t54 = S_6483.bi_.get(); let n_ = t54 + 1.0; S_6483.bi_.set(n_);  };
            S_6483.bp_.set(({ let t56 = self.g_def_6453.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6483.bi_.get() % (({ let t55 = self.g_def_6453.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6483.st_.get() * self.f_smooth01_150(S_6483.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_6483.bt_.get(), 2.4, 4.2))); S_6483.bo_.set(t57); };
        ew_6493 = (1.0 - m::exp(((-dt_6484) * 0.55)));
        S_6483.page_.set(o_6480.page_.get());;
        if (o_6480.wind_.get() >= 20.0) {
            S_6483.wy_.set(true);;
        } else {
            if (o_6480.wind_.get() < 16.0) {
                S_6483.wy_.set(false);;
            }
        }
        wi_6494 = i64f({  let t58 = (self.f_wxi_638(&k_6481, &S_6483) as f64); S_6483.wi_.set(t58); t58 });;
        i_6487 = 0;;
        'l1: while (i_6487 < 12) {
            { let t59 = S_6483.W1_.get(); let t60 = i_6487; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6487 == wi_6494) { 1 } else { 0 }) as f64) - S_6483.W1_.r().get(i_6487)) * ew_6493)); t59.set(t60, t62);  };
            { let t63 = S_6483.W_.get(); let t64 = i_6487; let t65 = t63.get(t64); let t66 = (t65 + ((S_6483.W1_.r().get(i_6487) - S_6483.W_.r().get(i_6487)) * ew_6493)); t63.set(t64, t66);  };
            i_6487 = i_6487 + 1;
        }
        k_6481.w3_.set(w3_6492);;
        S_6483.k_.set(k_6481.clone());;
        S_6483.M_.set(self.g_M_6456.clone());;
        k_6481.la_.set(S_6483.la_.get());;
        G_6495 = (if self.g_def_6453.gl_.get().some() { self.f_glowOf_640(&self.g_def_6453.gl_.get(), &S_6483.W_.get(), w3_6492) } else { self.g_def_6453.glow_.get() });
        gc_6496 = self.f_m3_628(&G_6495.c_.get(), w3_6492);
        gsr_6497 = self.f_n3_629(&G_6495.s_.get(), w3_6492);
        vg_6498 = self.f_n3_629(&{ let t67 = G_6495.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6492);
        back_6499 = self.f_m3_628(&{ let t68 = (self.g_def_6453.mats_.r().dg(self.g_names_6454.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6492);
        cl_6500 = S_6483.cl_.get();
        wr_6501 = S_6483.wr_.get();
        st_6502 = S_6483.st_.get();
        sno_6503 = S_6483.sn_.get();
        wash_6504 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_6453.wo_.get(); if t70.some() { t70 } else { self.g_def_6453.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_6453.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6501) + (0.4 * st_6502))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6503 * 0.45));
        nt_6505 = self.f_clamp_2_1((wn_6491 + (w3_6492[1] * 0.35)), 0.0, 1.0);
        if tr(self.g_def_6453.wk_.get()) {
            wash_6504 = self.f_mix_4(&wash_6504, &self.g_def_6453.wo_.get(), (self.g_def_6453.wk_.get() * (1.0 - (sno_6503 * 0.6))));;
        }
        wash_2_9006 = self.f_mix_4(&wash_6504, &self.f_mix_4(&{ let t72 = self.g_def_6453.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6501) + (0.2 * st_6502))), nt_6505);;
        S_6483.fz_.set(({ let t73 = S_6483.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6481.fl_.get() - { let t74 = S_6483.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6484) * 2.6))))));;
        fl_6506 = (S_6483.fz_.get() * 0.42);
        pa_6507 = (!self.g_def_6453.pal_.get().some() || !(self.g_pkS_6473.get().same(&S_6483.clone())));
        ph_6508 = 0;
        ck_6509 = pa_6507;
        if !pa_6507 {
            self.g_pkH_6474.set(((self.g_pkH_6474.get() + 1) % 4));;
            ph_6508 = self.g_pkH_6474.get();;
        }
        if self.g_def_6453.pal_.get().some() {
            i_2_8996 = 0;;
            'l2: while (i_2_8996 < 12) {
                l_g_PQ9_6472.seti(i_2_8996, i64f(m::round((S_6483.W_.r().get(i_2_8996) * 500.0))));;
                i_2_8996 = i_2_8996 + 1;
            }
            i_3_8997 = 0;;
            'l3: while (i_3_8997 < 3) {
                l_g_PQ9_6472.seti((12 + i_3_8997), i64f(m::round((vg(&w3_6492, i_3_8997) * 500.0))));;
                i_3_8997 = i_3_8997 + 1;
            }
            l_g_PQ9_6472.seti(15, i64f(m::round((S_6483.hz_.get() * 500.0))));;
            l_g_PQ9_6472.seti(16, i64f(m::round((S_6483.la_.get() * 500.0))));;
            l_g_PQ9_6472.seti(17, i64f(m::round((S_6483.wr_.get() * 500.0))));;
            l_g_PQ9_6472.seti(18, i64f(m::round(({ let t75 = S_6483.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6507 {
                i_4_8998 = 0;;
                'l4: while (i_4_8998 < 19) {
                    if !same(l_g_PK9_6471.get(((ph_6508 * 19) + i_4_8998)), l_g_PQ9_6472.get(i_4_8998)) {
                        ck_6509 = true;;
                    }
                    i_4_8998 = i_4_8998 + 1;
                }
            }
            if ck_6509 {
                i_5_8999 = 0;;
                'l5: while (i_5_8999 < 76) {
                    if (pa_6507 || (i64f(m::floor(((i_5_8999 as f64) / 19.0))) == ph_6508)) {
                        l_g_PK9_6471.set(i_5_8999, l_g_PQ9_6472.get((i_5_8999 % 19)));;
                    }
                    i_5_8999 = i_5_8999 + 1;
                }
            }
        }
        if ck_6509 {
            self.g_pkS_6473.set(S_6483.clone());; i_6_9000 = ph_6508;;
            'l6: while (i_6_9000 < 109) {
                q_6510 = self.g_def_6453.mats_.r().dg(self.g_names_6454.get(i_6_9000));
                op_6511 = { let t76 = q_6510._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6512 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6510._1_.get(), q_6510._2_.get(), q_6510._3_.get()]), w3_6492);
                dd_6513 = (1.0 - (q_6510._0_.get() / 5.805));
                resp_6514 = (if (op_6511.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6513) * dd_6513)) } else { op_6511.g_.get() });
                if self.g_def_6453.pal_.get().some() {
                    col_6512 = self.f_palOf_639(&self.g_def_6453.pal_.get(), self.g_names_6454.get(i_6_9000), &q_6510, &S_6483.W_.get(), w3_6492);;
                }
                if op_6511.lm_.get().some() {
                    col_6512 = self.f_mix_4(&col_6512, &self.f_m3_628(&op_6511.lm_.get(), w3_6492), S_6483.lm_.get());;
                }
                if op_6511.off_.get().some() {
                    col_6512 = self.f_mix_4(&self.f_m3_628(&op_6511.off_.get(), w3_6492), &col_6512, S_6483.la_.get());;
                }
                if tr(op_6511.bank_.get()) {
                    col_2_9009 = self.f_mix_4(&col_6512, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6503 * (0.42 - (0.27 * wn_6491))));;
                    col_6512 = self.f_mix_4(&self.f_scl_5(&col_2_9009, ((1.0 - (0.13 * wr_6501)) - (0.17 * st_6502))), &wash_2_9006, 0.12);;
                } else {
                    if tr(op_6511.blt_.get()) {
                        col_6512 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6512, m::min(1.0, (S_6483.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6511.e_.get()) && !self.g_def_6453.pal_.get().some()) {
                            col_3_9010 = self.f_mix_4(&col_6512, &wash_2_9006, m::min(0.85, (cl_6500 * (((((0.34 + (0.13 * wr_6501)) + (0.09 * st_6502)) * ({ let t77 = self.g_def_6453.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_6453.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6513))) * (if (op_6511.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_9000 != 0) { 0.0 } else { 0.3 })))));;
                            col_6512 = self.f_scl_5(&col_3_9010, (1.0 - ((((0.05 * cl_6500) + (0.09 * wr_6501)) + (0.12 * st_6502)) * (if (op_6511.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9011 = self.f_mix_4(&col_6512, &back_6499, (if tr(op_6511.e_.get()) { 0.0 } else { ((S_6483.hz_.get() * 0.55) * (if (i_6_9000 != 0) { (0.35 + (0.65 * dd_6513)) } else { 0.0 })) }));;
                if ((fl_6506 > 0.004) && !self.g_def_6453.pal_.get().some()) {
                    col_4_9011 = self.f_mix_4(&col_4_9011, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6506 * (0.15 + (0.85 * dd_6513))));;
                }
                g1_6515 = ((gsr_6497 * resp_6514) * (if self.g_def_6453.pal_.get().some() { (if (i_6_9000 != 0) { ((1.0 - (0.75 * w3_6492[1])) - (0.45 * w3_6492[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6500)) - (0.1 * st_6502)) }));
                j_6488 = 0;;
                'l7: while (j_6488 < 32) {
                    u_6516 = ((j_6488 as f64) / ((32 - 1) as f64));
                    v_6517 = (if (tr(op_6511.e_.get()) || tr(op_6511.ns_.get())) { 1.0 } else { (vg_6498 + ((1.0 - vg_6498) * m::min(1.0, (u_6516 * 1.6)))) });
                    a_6518 = (((g1_6515 * u_6516) * u_6516) * (3.0 - (2.0 * u_6516)));
                    p_6519 = (((i_6_9000 * 32) + j_6488) * 3);
                    x_6485 = 0;;
                    'l8: while (x_6485 < 3) {
                        l_g_LUT_6462.set((p_6519 + x_6485), (((col_4_9011.get(x_6485) * v_6517) * (1.0 - a_6518)) + (gc_6496.get(x_6485) * a_6518)));;
                        x_6485 = x_6485 + 1;
                    }
                    j_6488 = j_6488 + 1;
                }
                rm_6520 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6492) * (1.0 - (0.3 * wr_6501)));
                sn_6521 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9011, (0.12 + (0.42 * wn_6491)));
                x_3_9027 = 0;;
                'l9: while (x_3_9027 < 3) {
                    l_g_RIM_6463.set(((i_6_9000 * 3) + x_3_9027), ((if (x_3_9027 == 0) { 255.0 } else { ((gc_6496.get(x_3_9027) * 0.5) + 127.0) }) * rm_6520));;
                    l_g_SNO_6464.set(((i_6_9000 * 3) + x_3_9027), sn_6521.get(x_3_9027));;
                    x_3_9027 = x_3_9027 + 1;
                }
                if tr(op_6511.nr_.get()) {
                    l_g_RIM_6463.seti((i_6_9000 * 3), (-1));;
                }
                if tr(op_6511.nc_.get()) {
                    l_g_NC_6467.seti(i_6_9000, 1);;
                }
                i_6_9000 = (i_6_9000 + (if pa_6507 { 1 } else { 4 }));;
            }
        }
        gx_6522 = G_6495.x_.get();
        gy_6523 = G_6495.y_.get();
        key_6524 = ((((i64f(m::round((gx_6522 * 4.0))) * 8192) + i64f(m::round((gy_6523 * 4.0)))) * 8192) + i64f(m::round(G_6495.r_.get())));
        if ((key_6524 as f64) != self.g_gkey_6470.get()) {
            self.g_gkey_6470.set((key_6524 as f64));;
            y_6486 = 0;;
            'l10: while (y_6486 < 64) {
                x_4_9028 = 0;;
                'l11: while (x_4_9028 < 128) {
                    i_7_9001 = (((x_4_9028 as f64) - gx_6522) / G_6495.r_.get());;
                    j_3_9017 = (((y_6486 as f64) - gy_6523) / (G_6495.r_.get() * { let t79 = G_6495.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6469.seti(((y_6486 * 128) + x_4_9028), (if (((i_7_9001 * i_7_9001) + (j_3_9017 * j_3_9017)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_9001 * i_7_9001) + (j_3_9017 * j_3_9017)))) * ((32 - 1) as f64)))) }));;
                    x_4_9028 = x_4_9028 + 1;
                }
                y_6486 = y_6486 + 1;
            }
        }
        self.g_B_4029.set(S_6483.buf_.get());;
        self.g_B_4029.r().put(&S_6483.base_.r(), f64::NAN);
        if !self.g_def_6453.noBank_.get() {
            self.f_bank_633(&k_6481, &S_6483, &self.g_M_6456, &self.g_def_6453);
        }
        if self.g_def_6453.dyn__.get().some() {
            self.f_anon_1120(&k_6481, &S_6483, &self.g_M_6456);
        }
        y_3_9033 = 0;;
        'l12: while (y_3_9033 < 64) {
            i_8_9002 = self.f_pI_615_0(0, y_3_9033);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_9002 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_9002 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_9002 - 3); let t82 = self.g_B_4029.r().geti(i_8_9002); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9003 = self.f_pI_615_0(127, y_3_9033);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9003 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9003 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9003 + 3); let t91 = self.g_B_4029.r().geti(i_9_9003); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9033 = y_3_9033 + 1;
        }
        j_4_9018 = 1;;
        'l13: while (j_4_9018 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_9018)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_9018)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_9018 = j_4_9018 + 1;
        }
        ss_6525 = self.f_n3_629(&(if self.g_def_6453.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6492);
        ez_6526 = 0.0;
        rk_6529 = 1.0;
        if (self.g_def_6453.pal_.get().some() && (w3_6492[0] < 0.999)) {
            i_10_9004 = 0;;
            'l14: while (i_10_9004 < 12) {
                ez_6526 = (ez_6526 + (S_6483.W_.r().get(i_10_9004) * ((self.g_EDGE_4114.r().at(i_10_9004)[0] * w3_6492[1]) + (self.g_EDGE_4114.r().at(i_10_9004)[1] * w3_6492[2]))));;
                i_10_9004 = i_10_9004 + 1;
            }
            rk_6529 = w3_6492[0];;
        }
        tr_6530 = { let t98 = self.g_def_6453.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6531 = (tr_6530[0] * ss_6525);
        s1_6532 = (tr_6530[1] * ss_6525);
        s2_6533 = (tr_6530[2] * ss_6525);
        sa_6534 = k_6481.sa_.get();
        Z_6535 = self.g_B_4029.get();
        y_4_9034 = 0;; o_2_8993 = 0;;
        'l15: while (y_4_9034 < 64) {
            x_5_9029 = 0;; i_11_9005 = self.f_pI_615_0(0, y_4_9034);;
            'l16: while (x_5_9029 < 128) {
                m_6536 = Z_6535.geti(i_11_9005);;
                d_6537 = l_g_D_6457.get(m_6536);;
                p_3_9023 = (((m_6536 * 32) + l_g_GM_6469.geti(((y_4_9034 * 128) + x_5_9029))) * 3);;
                r_6539 = l_g_LUT_6462.get(p_3_9023);;
                g_6540 = l_g_LUT_6462.get((p_3_9023 + 1));;
                b_6541 = l_g_LUT_6462.get((p_3_9023 + 2));;
                if !(l_g_EM_6465.geti(m_6536) != 0) {
                    u1_6542 = l_g_DN_6458.get(Z_6535.geti((i_11_9005 - 136)));;
                    l1_6543 = l_g_DN_6458.get(Z_6535.geti((i_11_9005 - 1)));;
                    if !(l_g_NS_6466.geti(m_6536) != 0) {
                        s_6538 = 0.0;;
                        if (u1_6542 > d_6537) {
                            s_6538 = 0.3;;
                        } else {
                            if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 + 136))) > d_6537) {
                                s_6538 = 0.26;;
                            } else {
                                if (l1_6543 > d_6537) {
                                    s_6538 = 0.26;;
                                } else {
                                    if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 + 1))) > d_6537) {
                                        s_6538 = 0.16;;
                                    } else {
                                        if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - (2 * 136)))) > d_6537) {
                                            s_6538 = 0.19;;
                                        } else {
                                            if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 + (2 * 136)))) > d_6537) {
                                                s_6538 = 0.16;;
                                            } else {
                                                if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - 2))) > d_6537) {
                                                    s_6538 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - (3 * 136)))) > d_6537) {
                                                        s_6538 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 + (3 * 136)))) > d_6537) {
                                                            s_6538 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - 3))) > d_6537) {
                                                                s_6538 = 0.06;;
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
                        if tr(s_6538) {
                            r_6539 = (r_6539 * (1.0 - (s_6538 * s0_6531)));;
                            g_6540 = (g_6540 * (1.0 - (s_6538 * s1_6532)));;
                            b_6541 = (b_6541 * (1.0 - (s_6538 * s2_6533)));;
                        }
                    }
                    if ((((ez_6526 > 0.02) && !(l_g_NS_6466.geti(m_6536) != 0)) && (d_6537 > 0.85)) && (l_g_RIM_6463.get((m_6536 * 3)) >= 0.0)) {
                        s_3_9043 = (d_6537 - 0.4);;
                        if ((u1_6542 < s_3_9043) || ((if ((x_5_9029 as f64) < gx_6522) { l_g_DN_6458.get(Z_6535.geti((i_11_9005 + 1))) } else { l1_6543 }) < s_3_9043)) {
                            eg_6527 = ((ez_6526 * (0.16 + (((1 * l_g_GM_6469.geti(((y_4_9034 * 128) + x_5_9029))) as f64) / ((32 - 1) as f64)))) * (if (u1_6542 < s_3_9043) { 1.0 } else { 0.8 }));;
                            if (eg_6527 > 0.9) {
                                eg_6527 = 0.9;;
                            }
                            r_6539 = (r_6539 + ((gc_6496.get(0) - r_6539) * eg_6527));;
                            g_6540 = (g_6540 + ((gc_6496.get(1) - g_6540) * eg_6527));;
                            b_6541 = (b_6541 + ((gc_6496.get(2) - b_6541) * eg_6527));;
                        }
                    }
                    s_4_9044 = (m_6536 * 3);;
                    if (l_g_RIM_6463.get(s_4_9044) >= 0.0) {
                        if (u1_6542 < d_6537) {
                            if (((sa_6534 > 0.05) && !(l_g_NS_6466.geti(m_6536) != 0)) && !(l_g_NC_6467.geti(m_6536) != 0)) {
                                r_6539 = (r_6539 + ((l_g_SNO_6464.get(s_4_9044) - r_6539) * sa_6534));;
                                g_6540 = (g_6540 + ((l_g_SNO_6464.get((s_4_9044 + 1)) - g_6540) * sa_6534));;
                                b_6541 = (b_6541 + ((l_g_SNO_6464.get((s_4_9044 + 2)) - b_6541) * sa_6534));;
                            } else {
                                r_6539 = (r_6539 + ((rk_6529 * l_g_RIM_6463.get(s_4_9044)) * (1.0 - (r_6539 / 255.0))));;
                                g_6540 = (g_6540 + ((rk_6529 * l_g_RIM_6463.get((s_4_9044 + 1))) * (1.0 - (g_6540 / 255.0))));;
                                b_6541 = (b_6541 + ((rk_6529 * l_g_RIM_6463.get((s_4_9044 + 2))) * (1.0 - (b_6541 / 255.0))));;
                            }
                        } else {
                            if (l1_6543 < d_6537) {
                                s0b_6528 = (0.5 * rk_6529);;
                                r_6539 = (r_6539 + ((l_g_RIM_6463.get(s_4_9044) * s0b_6528) * (1.0 - (r_6539 / 255.0))));;
                                g_6540 = (g_6540 + ((l_g_RIM_6463.get((s_4_9044 + 1)) * s0b_6528) * (1.0 - (g_6540 / 255.0))));;
                                b_6541 = (b_6541 + ((l_g_RIM_6463.get((s_4_9044 + 2)) * s0b_6528) * (1.0 - (b_6541 / 255.0))));;
                            } else {
                                if ((((sa_6534 > 0.4) && !(l_g_NS_6466.geti(m_6536) != 0)) && !(l_g_NC_6467.geti(m_6536) != 0)) && (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - (2 * 136)))) < d_6537)) {
                                    p_4_9024 = ((sa_6534 - 0.4) * 1.1);;
                                    r_6539 = (r_6539 + ((l_g_SNO_6464.get(s_4_9044) - r_6539) * p_4_9024));;
                                    g_6540 = (g_6540 + ((l_g_SNO_6464.get((s_4_9044 + 1)) - g_6540) * p_4_9024));;
                                    b_6541 = (b_6541 + ((l_g_SNO_6464.get((s_4_9044 + 2)) - b_6541) * p_4_9024));;
                                } else {
                                    if (((((sa_6534 > 0.7) && !(l_g_NS_6466.geti(m_6536) != 0)) && !(l_g_NC_6467.geti(m_6536) != 0)) && (d_6537 > 3.0)) && (l_g_DN_6458.get(Z_6535.geti((i_11_9005 - (3 * 136)))) < d_6537)) {
                                        p_5_9025 = 0.5;;
                                        r_6539 = (r_6539 + ((l_g_SNO_6464.get(s_4_9044) - r_6539) * p_5_9025));;
                                        g_6540 = (g_6540 + ((l_g_SNO_6464.get((s_4_9044 + 1)) - g_6540) * p_5_9025));;
                                        b_6541 = (b_6541 + ((l_g_SNO_6464.get((s_4_9044 + 2)) - b_6541) * p_5_9025));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8993, r_6539);;
                l_g_fb_5.set((o_2_8993 + 1), g_6540);;
                l_g_fb_5.set((o_2_8993 + 2), b_6541);;
                x_5_9029 = x_5_9029 + 1; i_11_9005 = i_11_9005 + 1; o_2_8993 = (o_2_8993 + 3);;
            }
            y_4_9034 = y_4_9034 + 1;
        }
        if (!self.g_def_6453.noBank_.get() && (S_6483.bo_.get() > 0.05)) {
            self.f_warm_652((S_6483.bp_.get()[0] + 3.0), (S_6483.bp_.get()[1] + 17.0), 26, (0.24 * S_6483.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_6453.post_.get().some() {
            self.f_anon_1121(&k_6481, &S_6483, &self.g_M_6456);
        }
        if !self.g_def_6453.ownWx_.get() {
            self.f_splashes_647(&k_6481, &S_6483, &self.g_M_6456, &self.g_def_6453);
            self.f_rainStrips_645(&k_6481, &S_6483, wn_6491, 5.805);
            self.f_flakes_646(&k_6481, &S_6483, 5.805);
        }
    }

    fn f___frame_1127(&self, op_6577: f64, t_6578: f64, dt_6579: f64, tod_6580: Sym, wx_6581: Sym, wind_6582: f64, page_6583: Sym, haze_6584: f64, lights_6585: bool, k_6586: f64, tt_6587: f64, p_6588: f64) {
        let mut o_6589: R<S0> = <R<S0>>::u();
        let mut a_6590: R<S1> = <R<S1>>::u();
        let mut q_6591: R<S2> = <R<S2>>::u();
        let mut q_2_9061: R<S2> = <R<S2>>::u();
        let mut q_4_9063: R<S2> = <R<S2>>::u();
        let mut a_2_9064: R<S1> = <R<S1>>::u();
        let mut a_3_9065: R<S1> = <R<S1>>::u();
        let mut a_4_9066: R<S1> = <R<S1>>::u();
        if (op_6577 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6589 = R::new(S0 { tod_: Cell::new(tod_6580), wx_: Cell::new(wx_6581), wind_: Cell::new(wind_6582), haze_: Cell::new(haze_6584), lights_: Cell::new(lights_6585), future_: Cell::new(wx_6581), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6583) });
        self.g___c_308.t_.set(t_6578);;
        self.g___c_308.dt_.set(dt_6579);;
        if (op_6577 == 1.0) {
            q_6591 = self.f_evCtx_154(&o_6589, &self.g___c_308);;
            a_6590 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6586)), t0_: Cell::new(t_6578), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6587), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6590.clone());;
            if (a_6590.d_.r().start_.get()).some() {
                self.call0((a_6590.d_.r().start_.get()), &a_6590.clone(), &q_6591.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6590.skip_.get());;
            self.g___dur_311.set(a_6590.dur_.get());;
            if a_6590.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6577 == 2.0) {
            a_2_9064 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9064.clone().some() {
                a_2_9064.tt_.set(tt_6587);;
                a_2_9064.p_.set(p_6588);;
                if (a_2_9064.d_.r().draw_.get()).some() {
                    q_2_9061 = self.f_evCtx_154(&o_6589, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9064.d_.r().draw_.get()), &a_2_9064.clone(), &q_2_9061.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6577 == 3.0) {
            a_3_9065 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9065.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9065.d_.r().end_.get()).some() {
                    q_4_9063 = self.f_evCtx_154(&o_6589, &self.g___c_308);;
                    self.call2((a_3_9065.d_.r().end_.get()), &a_3_9065.clone(), &q_4_9063.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9066 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9066.clone().some() {
            a_4_9066.tt_.set(tt_6587);;
            a_4_9066.p_.set(p_6588);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_1106(&self.g___c_308, &o_6589);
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
        let mut x_2_7017: i64 = 0;
        let mut y_2_7018: i64 = 0;
        x_2_7017 = x_1316;;
        y_2_7018 = y_1317;;
        if ((((x_2_7017 < 0) || (y_2_7018 < 0)) || (x_2_7017 >= 128)) || (y_2_7018 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7018 * 128) + x_2_7017)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7017, y_2_7018, &col_1318, a_1319);
    }

    fn f_pd_626_0(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_7971: i64 = 0;
        let mut y_2_7972: i64 = 0;
        x_2_7971 = i64f(m::floor(x_4208));;
        y_2_7972 = i64f(m::floor(y_4209));;
        if (((((x_2_7971 >= 0) && (y_2_7972 >= 0)) && (x_2_7971 < 128)) && (y_2_7972 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7971, y_2_7972))) < d_4210)) {
            self.f_ep_141(x_2_7971, y_2_7972, &col_4211, a_4212);
        }
    }

    fn f_anon_1125(&self, e_6572: &R<S1>) {
        let mut p_6573: f64 = f64::NAN;
        let mut a_6574: f64 = f64::NAN;
        let mut i_6575: i64 = 0;
        p_6573 = e_6572.p_.get();
        a_6574 = self.f_env_151(p_6573, 0.2, 0.6);
        i_6575 = 0;;
        'l1: while (i_6575 < 14) {
            self.f_pd_626_0(((98.0 - (p_6573 * 40.0)) + (i_6575 as f64)), ((20.0 + (p_6573 * 14.0)) - ((i_6575 as f64) * 0.44)), 0.1, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6574 * (1.0 - ((i_6575 as f64) / 14.0))));
            i_6575 = i_6575 + 1;
        }
    }

    fn f_pd_626_1(&self, x_4208: i64, y_4209: i64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_7971: i64 = 0;
        let mut y_2_7972: i64 = 0;
        x_2_7971 = x_4208;;
        y_2_7972 = y_4209;;
        if (((((x_2_7971 >= 0) && (y_2_7972 >= 0)) && (x_2_7971 < 128)) && (y_2_7972 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7971, y_2_7972))) < d_4210)) {
            self.f_ep_141(x_2_7971, y_2_7972, &col_4211, a_4212);
        }
    }

    fn f_bird_653(&self, x_4504: i64, y_4505: i64, up_4506: bool, col_4507: &Arr<f64>, a_4508: f64, d_4509: f64) {
        let mut s_4510: i64 = 0;
        s_4510 = (if up_4506 { (-1) } else { 1 });
        self.f_pd_626_1((x_4504 - 3), (y_4505 + s_4510), d_4509, &col_4507, a_4508);
        self.f_pd_626_1((x_4504 - 2), (y_4505 + (if up_4506 { (-1) } else { 0 })), d_4509, &col_4507, a_4508);
        self.f_pd_626_1((x_4504 - 1), y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626_1(x_4504, y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626_1((x_4504 + 1), y_4505, d_4509, &col_4507, a_4508);
        self.f_pd_626_1((x_4504 + 2), (y_4505 + (if up_4506 { (-1) } else { 0 })), d_4509, &col_4507, a_4508);
        self.f_pd_626_1((x_4504 + 3), (y_4505 + s_4510), d_4509, &col_4507, a_4508);
    }

    fn f_anon_1123(&self, e_6564: &R<S1>, q_6565: &R<S2>) {
        let mut i_6566: i64 = 0;
        let mut a_6567: f64 = f64::NAN;
        let mut col_6568: Arr<f64> = <Arr<f64>>::u();
        let mut s_6569: i64 = 0;
        let mut r_6570: i64 = 0;
        a_6567 = self.f_env_151(e_6564.p_.get(), 0.08, 0.92);
        col_6568 = (if q_6565.day_.get() { Arr::of(vec![124.0, 92.0, 156.0]) } else { (if q_6565.dusk_.get() { Arr::of(vec![92.0, 36.0, 68.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }) });
        i_6566 = 0;;
        'l1: while (i_6566 < 5) {
            s_6569 = (if ((i_6566 % 2) != 0) { 1 } else { (-1) });
            r_6570 = i64f(m::ceil(((i_6566 as f64) / 2.0)));
            self.f_bird_653(i64f(m::round(((134.0 - (e_6564.p_.get() * 150.0)) + ((r_6570 * 7) as f64)))), i64f(m::round(((24.0 + (((s_6569 * r_6570) as f64) * 2.6)) + (m::sin((e_6564.p_.get() * 7.0)) * 2.0)))), (m::sin(((e_6564.tt_.get() * 5.0) + (i_6566 as f64))) > 0.0), &col_6568, a_6567, 0.95);
            i_6566 = i_6566 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1125 => { self.f_anon_1125(a0_); },
            1123 => { self.f_anon_1123(a0_, a1_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1054(&self, x_6206: f64) -> f64 {
        return (40.0 - (0.8 * m::sin(((x_6206 * 0.05) + 2.0))));
    }

    fn f_anon_1056(&self, x_6209: f64) -> f64 {
        return (44.0 - (0.7 * m::sin(((x_6209 * 0.07) + 1.0))));
    }

    fn f_anon_1057(&self, x_6210: f64) -> f64 {
        return (49.6 + (0.6 * m::sin((x_6210 * 0.11))));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            1054 => self.f_anon_1054(a0_),
            1056 => self.f_anon_1056(a0_),
            1057 => self.f_anon_1057(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_dot_1020_0(&self, X_5887: i64, Y_5888: i64, m_5889: f64) {
        if (Y_5888 < self.g_aC_5771.get()) {
            self.f_zs_616_0(X_5887, Y_5888, m_5889);
        }
    }

    fn f_leg_1024(&self, hx_5932: f64, hy_5933: f64, ph_5934: f64, a_5935: &R<S29>, st_5936: f64, w_5937: i64, bend_5938: f64, m_5939: f64, hf_5940: f64, sp_5941: f64, dn_5942: f64) {
        let mut P_5943: f64 = f64::NAN;
        let mut u_5944: f64 = f64::NAN;
        let mut fx_5945: f64 = f64::NAN;
        let mut lift_5946: f64 = f64::NAN;
        let mut y_5947: i64 = 0;
        let mut t_5948: f64 = f64::NAN;
        let mut x_5949: f64 = f64::NAN;
        let mut kx_5950: f64 = f64::NAN;
        let mut ky_5951: f64 = f64::NAN;
        let mut fy_5952: f64 = f64::NAN;
        let mut X_5953: i64 = 0;
        let mut i_5954: i64 = 0;
        let mut hy_2_8758: f64 = f64::NAN;
        let mut fx_2_8759: f64 = f64::NAN;
        P_5943 = (st_5936 / 0.3);
        u_5944 = (((((a_5935.ds_.get() / P_5943) + ph_5934) % 1.0) + 1.0) % 1.0);
        lift_5946 = 0.0;
        if (u_5944 < 0.6) {
            fx_5945 = (st_5936 - (((2.0 * st_5936) * u_5944) / 0.6));;
        } else {
            t_5948 = ((u_5944 - 0.6) / 0.4);;
            fx_5945 = ((-st_5936) + ((2.0 * st_5936) * t_5948));;
            lift_5946 = m::sin((t_5948 * 3.141592653589793));;
        }
        fx_2_8759 = ((hx_5932 + ((fx_5945 + (self.g_aR_5768.get() * self.g_aF_5770.get())) * a_5935.g_.get())) + { let t0 = sp_5941; if tr(t0) { t0 } else { 0.0 } });;
        fy_5952 = (((-lift_5946) * a_5935.g_.get()) * (if (hy_5933 < -9.0) { 2.4 } else { 1.7 }));;
        hy_2_8758 = m::min(-1.0, (hy_5933 + { let t1 = dn_5942; if tr(t1) { t1 } else { 0.0 } }));;
        kx_5950 = (((hx_5932 + fx_2_8759) / 2.0) + (bend_5938 * (0.35 + ((lift_5946 * a_5935.g_.get()) * 1.7))));;
        ky_5951 = ((hy_2_8758 + fy_5952) / 2.0);;
        y_5947 = i64f(m::round(hy_2_8758));;
        'l1: while (y_5947 < i64f(m::round(fy_5952))) {
            x_5949 = (if ((y_5947 as f64) < ky_5951) { (hx_5932 + (((kx_5950 - hx_5932) * ((y_5947 as f64) - hy_2_8758)) / m::max(1.0, (ky_5951 - hy_2_8758)))) } else { (kx_5950 + (((fx_2_8759 - kx_5950) * ((y_5947 as f64) - ky_5951)) / m::max(1.0, (fy_5952 - ky_5951)))) });;
            X_5953 = i64f(m::round((((self.g_aX_5767.get() as f64) + (x_5949 * self.g_aF_5770.get())) - ((w_5937 as f64) / 2.0))));;
            i_5954 = 0;;
            'l2: while (i_5954 < w_5937) {
                self.f_dot_1020_0((X_5953 + i_5954), (self.g_aY_5769.get() + y_5947), (if ((y_5947 >= (i64f(m::round(fy_5952)) - 1)) && !hf_5940.is_nan()) { hf_5940 } else { m_5939 }));
                i_5954 = i_5954 + 1;
            }
            y_5947 = y_5947 + 1;
        }
    }

    fn f_bl_1021_0(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S53>, lx_5892: i64, ly_5893: i64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = (self.g_aY_5769.get() + ly_5893);
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_sq_1022_0(&self, lx_5907: i64, ly_5908: i64, w_5909: i64, h_5910: i64, m_5911: f64) {
        let mut X_5912: i64 = 0;
        let mut Y_5913: i64 = 0;
        let mut i_5914: i64 = 0;
        let mut j_5915: i64 = 0;
        X_5912 = i64f(m::round((((self.g_aX_5767.get() as f64) + ((lx_5907 as f64) * self.g_aF_5770.get())) - ((w_5909 as f64) / 2.0))));
        Y_5913 = i64f(m::round((((self.g_aY_5769.get() + ly_5908) as f64) - ((h_5910 as f64) / 2.0))));
        j_5915 = 0;;
        'l1: while (j_5915 < h_5910) {
            i_5914 = 0;;
            'l2: while (i_5914 < w_5909) {
                self.f_dot_1020_0((X_5912 + i_5914), (Y_5913 + j_5915), m_5911);
                i_5914 = i_5914 + 1;
            }
            j_5915 = j_5915 + 1;
        }
    }

    fn f_sq_1022_1(&self, lx_5907: i64, ly_5908: f64, w_5909: i64, h_5910: i64, m_5911: f64) {
        let mut X_5912: i64 = 0;
        let mut Y_5913: i64 = 0;
        let mut i_5914: i64 = 0;
        let mut j_5915: i64 = 0;
        X_5912 = i64f(m::round((((self.g_aX_5767.get() as f64) + ((lx_5907 as f64) * self.g_aF_5770.get())) - ((w_5909 as f64) / 2.0))));
        Y_5913 = i64f(m::round((((self.g_aY_5769.get() as f64) + ly_5908) - ((h_5910 as f64) / 2.0))));
        j_5915 = 0;;
        'l1: while (j_5915 < h_5910) {
            i_5914 = 0;;
            'l2: while (i_5914 < w_5909) {
                self.f_dot_1020_0((X_5912 + i_5914), (Y_5913 + j_5915), m_5911);
                i_5914 = i_5914 + 1;
            }
            j_5915 = j_5915 + 1;
        }
    }

    fn f_sq_1022_2(&self, lx_5907: f64, ly_5908: i64, w_5909: i64, h_5910: i64, m_5911: f64) {
        let mut X_5912: i64 = 0;
        let mut Y_5913: i64 = 0;
        let mut i_5914: i64 = 0;
        let mut j_5915: i64 = 0;
        X_5912 = i64f(m::round((((self.g_aX_5767.get() as f64) + (lx_5907 * self.g_aF_5770.get())) - ((w_5909 as f64) / 2.0))));
        Y_5913 = i64f(m::round((((self.g_aY_5769.get() + ly_5908) as f64) - ((h_5910 as f64) / 2.0))));
        j_5915 = 0;;
        'l1: while (j_5915 < h_5910) {
            i_5914 = 0;;
            'l2: while (i_5914 < w_5909) {
                self.f_dot_1020_0((X_5912 + i_5914), (Y_5913 + j_5915), m_5911);
                i_5914 = i_5914 + 1;
            }
            j_5915 = j_5915 + 1;
        }
    }

    fn f_anon_1036(&self, a_6052: &R<S29>, j_6053: &R<S33>, S_6054: &R<S8>, M_6055: &R<S28>, T_6056: f64) {
        let mut dy_6057: i64 = 0;
        let mut y_6058: i64 = 0;
        let mut p_6059: R<S53> = <R<S53>>::u();
        let mut hy_6060: i64 = 0;
        let mut o_6061: f64 = f64::NAN;
        let mut i_6062: i64 = 0;
        let mut u_6063: i64 = 0;
        let mut q_6064: i64 = 0;
        let mut ty_6065: i64 = 0;
        dy_6057 = 0;
        y_6058 = (-12);
        p_6059 = { let t0: f64 = M_6055.d[0].get(); let t1: f64 = M_6055.d[1].get(); let t2: f64 = M_6055.d[2].get(); let t3: f64 = M_6055.d[2].get(); R::new(S53 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) };
        hy_6060 = ((y_6058 + 1) + i64f(m::round((5.0 * j_6053.d[0].get()))));
        o_6061 = j_6053.d[1].get();
        if (a_6052.sk_.get() < 3.0) {
            self.f_leg_1024(-4.0, -4.0, 0.5, &a_6052, 1.8, 3, 0.0, M_6055.d[3].get(), M_6055.d[3].get(), 0.0, 0.0);
            self.f_leg_1024(4.0, -4.0, 0.2, &a_6052, 1.8, 3, 0.0, M_6055.d[3].get(), M_6055.d[3].get(), 0.0, 0.0);
            self.f_leg_1024(-7.0, -4.0, 0.0, &a_6052, 1.8, 3, 0.0, M_6055.d[0].get(), M_6055.d[1].get(), 0.0, 0.0);
            self.f_leg_1024(2.0, -4.0, 0.7, &a_6052, 1.8, 3, 0.0, M_6055.d[0].get(), M_6055.d[1].get(), 0.0, 0.0);
        }
        self.f_bl_1021_0(&self.g_HB_5755, &p_6059, (-9), y_6058, f64::NAN, f64::NAN);
        if (o_6061 > 0.12) {
            u_6063 = i64f(m::round((7.0 * o_6061)));
            q_6064 = i64f(m::round((3.0 * o_6061)));
            self.f_sq_1022_0(9, (hy_6060 + 5), 9, 2, M_6055.d[1].get());
            i_6062 = 0;;
            'l1: while (i_6062 < 9) {
                ty_6065 = ((hy_6060 + 3) - i64f(m::round((((u_6063 * i_6062) as f64) / 8.0))));
                self.f_sq_1022_0((5 + i_6062), ty_6065, 1, 3, M_6055.d[0].get());
                self.f_sq_1022_1((5 + i_6062), (((((ty_6065 + hy_6060) + 5) as f64) / 2.0) + 0.5), 1, 1.max((((hy_6060 + 4) - ty_6065) - 1)), M_6055.d[4].get());
                i_6062 = i_6062 + 1;
            }
            self.f_sq_1022_0(12, (((hy_6060 + 4) - u_6063) + 2), 1, 2, M_6055.d[5].get());
            self.f_sq_1022_0(12, (hy_6060 + 3), 1, 3, M_6055.d[5].get());
            self.f_sq_1022_0(9, (hy_6060 + 3), 1, 2, M_6055.d[5].get());
            self.f_sq_1022_0(5, hy_6060, 3, 2, M_6055.d[0].get());
            self.f_sq_1022_0(5, (hy_6060 - 2), 1, 1, M_6055.d[1].get());
            self.f_sq_1022_2(6.5, hy_6060, 1, 1, M_6055.d[2].get());
        } else {
            self.f_bl_1021_0(&self.g_HH_5756, &p_6059, 4, hy_6060, f64::NAN, f64::NAN);
        }
        a_6052.mz_.set([((self.g_aX_5767.get() as f64) + (13.0 * self.g_aF_5770.get())), (((self.g_aY_5769.get() + hy_6060) + 3) as f64)]);;
    }

    fn f_swing_1025(&self, T_5955: f64, p_5956: f64) -> f64 {
        return m::sin((T_5955 + p_5956));
    }

    fn f_sq_1022_3(&self, lx_5907: f64, ly_5908: f64, w_5909: i64, h_5910: i64, m_5911: f64) {
        let mut X_5912: i64 = 0;
        let mut Y_5913: i64 = 0;
        let mut i_5914: i64 = 0;
        let mut j_5915: i64 = 0;
        X_5912 = i64f(m::round((((self.g_aX_5767.get() as f64) + (lx_5907 * self.g_aF_5770.get())) - ((w_5909 as f64) / 2.0))));
        Y_5913 = i64f(m::round((((self.g_aY_5769.get() as f64) + ly_5908) - ((h_5910 as f64) / 2.0))));
        j_5915 = 0;;
        'l1: while (j_5915 < h_5910) {
            i_5914 = 0;;
            'l2: while (i_5914 < w_5909) {
                self.f_dot_1020_0((X_5912 + i_5914), (Y_5913 + j_5915), m_5911);
                i_5914 = i_5914 + 1;
            }
            j_5915 = j_5915 + 1;
        }
    }

    fn f_WING_1037_0(&self, lx_6066: i64, ly_6067: i64, w_6068: f64, m_6069: f64, mt_6070: f64) {
        let mut i_6071: i64 = 0;
        let mut L_6072: i64 = 0;
        let mut x_6073: f64 = f64::NAN;
        let mut y_6074: f64 = f64::NAN;
        let mut n_6075: i64 = 0;
        let mut s_6076: i64 = 0;
        L_6072 = 8;
        i_6071 = 0;;
        'l1: while (i_6071 < 5) {
            x_6073 = ((lx_6066 as f64) - (1.6 * (i_6071 as f64)));;
            y_6074 = ((ly_6067 as f64) - (w_6068 * ((L_6072 as f64) - ((i_6071 as f64) * 1.1))));;
            n_6075 = 1.max(i64f(m::round(m::abs((y_6074 - (ly_6067 as f64))))));
            s_6076 = 0;;
            'l2: while (s_6076 <= n_6075) {
                self.f_sq_1022_3((x_6073 - ((((if (i_6071 != 0) { 0.5 } else { 0.0 }) * (s_6076 as f64)) / (n_6075 as f64)) * 2.0)), ((ly_6067 as f64) + (((y_6074 - (ly_6067 as f64)) * (s_6076 as f64)) / (n_6075 as f64))), 2, 1, (if (s_6076 > (n_6075 - 3)) { mt_6070 } else { m_6069 }));
                s_6076 = s_6076 + 1;
            }
            i_6071 = i_6071 + 1;
        }
    }

    fn f_WING_1037_1(&self, lx_6066: f64, ly_6067: i64, w_6068: f64, m_6069: f64, mt_6070: f64) {
        let mut i_6071: i64 = 0;
        let mut L_6072: i64 = 0;
        let mut x_6073: f64 = f64::NAN;
        let mut y_6074: f64 = f64::NAN;
        let mut n_6075: i64 = 0;
        let mut s_6076: i64 = 0;
        L_6072 = 8;
        i_6071 = 0;;
        'l1: while (i_6071 < 5) {
            x_6073 = (lx_6066 - (1.6 * (i_6071 as f64)));;
            y_6074 = ((ly_6067 as f64) - (w_6068 * ((L_6072 as f64) - ((i_6071 as f64) * 1.1))));;
            n_6075 = 1.max(i64f(m::round(m::abs((y_6074 - (ly_6067 as f64))))));
            s_6076 = 0;;
            'l2: while (s_6076 <= n_6075) {
                self.f_sq_1022_3((x_6073 - ((((if (i_6071 != 0) { 0.5 } else { 0.0 }) * (s_6076 as f64)) / (n_6075 as f64)) * 2.0)), ((ly_6067 as f64) + (((y_6074 - (ly_6067 as f64)) * (s_6076 as f64)) / (n_6075 as f64))), 2, 1, (if (s_6076 > (n_6075 - 3)) { mt_6070 } else { m_6069 }));
                s_6076 = s_6076 + 1;
            }
            i_6071 = i_6071 + 1;
        }
    }

    fn f_chain_1023_0(&self, lx_5916: i64, ly_5917: i64, t0_5918: f64, t1_5919: i64, n_5920: i64, len_5921: f64, w0_5922: i64, w1_5923: i64, m_5924: f64, m2_5925: f64) {
        let mut i_5926: i64 = 0;
        let mut a_5927: f64 = f64::NAN;
        let mut x_5928: f64 = f64::NAN;
        let mut y_5929: f64 = f64::NAN;
        let mut w_5930: i64 = 0;
        let mut q_5931: f64 = f64::NAN;
        a_5927 = t0_5918;
        x_5928 = (lx_5916 as f64);
        y_5929 = (ly_5917 as f64);
        i_5926 = 0;;
        'l1: while (i_5926 <= (n_5920 * 2)) {
            w_5930 = i64f(m::round(((w0_5922 as f64) + ((((w1_5923 - w0_5922) * i_5926) as f64) / ((n_5920 * 2) as f64)))));;
            q_5931 = (if (tr(m2_5925) && ((i_5926 % 3) == 2)) { m2_5925 } else { m_5924 });;
            self.f_sq_1022_3(x_5928, y_5929, w_5930, w_5930, q_5931);
            if (i_5926 < (n_5920 * 2)) {
                a_5927 = (t0_5918 + (((t1_5919 * i_5926) as f64) / 2.0));;
                x_5928 = (x_5928 + ((m::cos((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
                y_5929 = (y_5929 + ((m::sin((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
            }
            i_5926 = i_5926 + 1;
        }
        self.g_TIP_5773.set(0, x_5928);;
        self.g_TIP_5773.set(1, y_5929);;
        self.g_TIP_5773.set(2, a_5927);;
    }

    fn f_bl_1021_1(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S55>, lx_5892: f64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + (lx_5892 * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_2(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S54>, lx_5892: i64, ly_5893: i64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = (self.g_aY_5769.get() + ly_5893);
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1035(&self, a_6040: &R<S29>, j_6041: &R<S33>, S_6042: &R<S8>, M_6043: &R<S28>, T_6044: f64) {
        let mut y_6045: i64 = 0;
        let mut p_6046: R<S54> = <R<S54>>::u();
        let mut q_6047: R<S55> = <R<S55>>::u();
        let mut fl_6048: bool = false;
        let mut ex_6050: f64 = f64::NAN;
        let mut ey_6051: f64 = f64::NAN;
        y_6045 = (-8);
        p_6046 = { let t0: f64 = M_6043.d[6].get(); let t1: f64 = M_6043.d[7].get(); let t2: f64 = M_6043.d[8].get(); R::new(S54 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2)], x: Default::default() }) };
        q_6047 = { let t3: f64 = M_6043.d[9].get(); let t4: f64 = M_6043.d[10].get(); let t5: f64 = M_6043.d[7].get(); let t6: f64 = M_6043.d[8].get(); let t7: f64 = (if (j_6041.d[2].get() > 0.5) { M_6043.d[7].get() } else { M_6043.d[10].get() }); R::new(S55 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7)], x: Default::default() }) };
        fl_6048 = (a_6040.alt_.get() > 1.5);
        if fl_6048 {
            self.f_sq_1022_0((-6), (y_6045 + 2), 7, 1, M_6043.d[10].get());
        } else {
            self.f_leg_1024(0.5, -5.0, 0.0, &a_6040, 2.6, 1, -1.0, M_6043.d[10].get(), M_6043.d[10].get(), 0.0, 0.0);
            if (j_6041.d[3].get() < 0.5) {
                self.f_leg_1024((-1.5), -5.0, 0.5, &a_6040, 2.6, 1, -1.0, M_6043.d[10].get(), M_6043.d[10].get(), 0.0, 0.0);
            } else {
                self.f_sq_1022_2((-1.5), (-4), 2, 1, M_6043.d[10].get());
            }
        }
        if (j_6041.d[4].get() > 0.2) {
            self.f_WING_1037_0((-3), y_6045, (j_6041.d[4].get() * (if fl_6048 { self.f_swing_1025((T_6044 * 9.0), 0.0) } else { (0.8 + (0.3 * self.f_swing_1025((T_6044 * 4.0), 1.6))) })), M_6043.d[7].get(), M_6043.d[10].get());
        }
        if (j_6041.d[4].get() > 0.2) {
            self.f_WING_1037_1((-1.5), y_6045, (j_6041.d[4].get() * (if fl_6048 { self.f_swing_1025((T_6044 * 9.0), 0.4) } else { (0.8 + (0.3 * self.f_swing_1025((T_6044 * 4.0), 0.0))) })), M_6043.d[7].get(), M_6043.d[10].get());
        }
        self.f_chain_1023_0(2, y_6045, (if fl_6048 { -25.0 } else { j_6041.d[5].get() }), 0, 4, 1.3, 2, 1, M_6043.d[6].get(), f64::NAN);
        ex_6050 = self.g_TIP_5773.get(0);
        ey_6051 = self.g_TIP_5773.get(1);
        self.f_bl_1021_1(&self.g_CH__5754, &q_6047, (ex_6050 - 2.0), (ey_6051 - 5.0), f64::NAN, f64::NAN);
        a_6040.mz_.set([(self.g_aX_5767.get() as f64), (self.g_aY_5769.get() as f64)]);;
        self.f_bl_1021_2(&self.g_CB_5753, &p_6046, (-4), (y_6045 - 1), f64::NAN, f64::NAN);
    }

    fn f_chain_1023_1(&self, lx_5916: i64, ly_5917: f64, t0_5918: f64, t1_5919: f64, n_5920: i64, len_5921: f64, w0_5922: i64, w1_5923: i64, m_5924: f64, m2_5925: f64) {
        let mut i_5926: i64 = 0;
        let mut a_5927: f64 = f64::NAN;
        let mut x_5928: f64 = f64::NAN;
        let mut y_5929: f64 = f64::NAN;
        let mut w_5930: i64 = 0;
        let mut q_5931: f64 = f64::NAN;
        a_5927 = t0_5918;
        x_5928 = (lx_5916 as f64);
        y_5929 = ly_5917;
        i_5926 = 0;;
        'l1: while (i_5926 <= (n_5920 * 2)) {
            w_5930 = i64f(m::round(((w0_5922 as f64) + ((((w1_5923 - w0_5922) * i_5926) as f64) / ((n_5920 * 2) as f64)))));;
            q_5931 = (if (tr(m2_5925) && ((i_5926 % 3) == 2)) { m2_5925 } else { m_5924 });;
            self.f_sq_1022_3(x_5928, y_5929, w_5930, w_5930, q_5931);
            if (i_5926 < (n_5920 * 2)) {
                a_5927 = (t0_5918 + ((t1_5919 * (i_5926 as f64)) / 2.0));;
                x_5928 = (x_5928 + ((m::cos((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
                y_5929 = (y_5929 + ((m::sin((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
            }
            i_5926 = i_5926 + 1;
        }
        self.g_TIP_5773.set(0, x_5928);;
        self.g_TIP_5773.set(1, y_5929);;
        self.g_TIP_5773.set(2, a_5927);;
    }

    fn f_bl_1021_3(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S56>, lx_5892: f64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + (lx_5892 * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_WING_1037_2(&self, lx_6066: i64, ly_6067: f64, w_6068: f64, m_6069: f64, mt_6070: f64) {
        let mut i_6071: i64 = 0;
        let mut L_6072: i64 = 0;
        let mut x_6073: f64 = f64::NAN;
        let mut y_6074: f64 = f64::NAN;
        let mut n_6075: i64 = 0;
        let mut s_6076: i64 = 0;
        L_6072 = 8;
        i_6071 = 0;;
        'l1: while (i_6071 < 5) {
            x_6073 = ((lx_6066 as f64) - (1.6 * (i_6071 as f64)));;
            y_6074 = (ly_6067 - (w_6068 * ((L_6072 as f64) - ((i_6071 as f64) * 1.1))));;
            n_6075 = 1.max(i64f(m::round(m::abs((y_6074 - ly_6067)))));
            s_6076 = 0;;
            'l2: while (s_6076 <= n_6075) {
                self.f_sq_1022_3((x_6073 - ((((if (i_6071 != 0) { 0.5 } else { 0.0 }) * (s_6076 as f64)) / (n_6075 as f64)) * 2.0)), (ly_6067 + (((y_6074 - ly_6067) * (s_6076 as f64)) / (n_6075 as f64))), 2, 1, (if (s_6076 > (n_6075 - 3)) { mt_6070 } else { m_6069 }));
                s_6076 = s_6076 + 1;
            }
            i_6071 = i_6071 + 1;
        }
    }

    fn f_bl_1021_4(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S56>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1033(&self, a_6026: &R<S29>, j_6027: &R<S33>, S_6028: &R<S8>, M_6029: &R<S28>, T_6030: f64) {
        let mut dy_6031: f64 = f64::NAN;
        let mut y_6032: f64 = f64::NAN;
        let mut p_6033: R<S56> = <R<S56>>::u();
        let mut w_6034: f64 = f64::NAN;
        let mut f_6036: i64 = 0;
        let mut ex_6037: f64 = f64::NAN;
        let mut ey_6038: f64 = f64::NAN;
        dy_6031 = (8.0 * j_6027.d[6].get());
        y_6032 = (-13.0 + dy_6031);
        p_6033 = { let t0: f64 = M_6029.d[11].get(); let t1: f64 = M_6029.d[12].get(); let t2: f64 = M_6029.d[13].get(); let t3: f64 = M_6029.d[14].get(); R::new(S56 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) };
        w_6034 = j_6027.d[4].get();
        self.f_leg_1024(0.0, -8.0, 0.5, &a_6026, 4.4, 1, (-1.6), M_6029.d[15].get(), M_6029.d[14].get(), 0.0, dy_6031);
        if (j_6027.d[6].get() > 0.7) {
            self.f_sq_1022_1(2, (-0.5), 7, 1, M_6029.d[15].get());
        }
        self.f_chain_1023_1(2, (y_6032 + 2.0), j_6027.d[5].get(), j_6027.d[7].get(), 6, 1.6, 2, 2, M_6029.d[13].get(), f64::NAN);
        ex_6037 = self.g_TIP_5773.get(0);
        ey_6038 = self.g_TIP_5773.get(1);
        self.f_bl_1021_3(&self.g_OH_5752.get((if (self.g_TIP_5773.get(2) > 20.0) { 1 } else { 0 })), &p_6033, (ex_6037 - 1.0), (ey_6038 - 2.0), f64::NAN, f64::NAN);
        a_6026.mz_.set([((self.g_aX_5767.get() as f64) + ((ex_6037 + 4.0) * self.g_aF_5770.get())), ((self.g_aY_5769.get() as f64) + ey_6038)]);;
        f_6036 = i64f(m::round(((1.5 * self.f_swing_1025((T_6030 * 2.2), 0.0)) * (0.3 + a_6026.g_.get()))));;
        if a_6026.gust_.get() {
            f_6036 = (f_6036 + 1);;
        }
        Arr::of([0.0, 1.0, 2.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut q_6039: f64 = b0_;         self.f_sq_1022_3((-6.0 - q_6039), (((y_6032 + 1.0) + q_6039) + (((f_6036 as f64) * q_6039) * 0.4)), 3, 2, M_6029.d[12].get());
 });
        if (w_6034 > 0.25) {
            self.f_WING_1037_2((-3), (y_6032 + 2.0), (w_6034 * (0.85 + (0.35 * self.f_swing_1025((T_6030 * 3.1), 2.4)))), M_6029.d[11].get(), M_6029.d[12].get());
        }
        self.f_bl_1021_4(&self.g_OB_5751, &p_6033, (-5), y_6032, f64::NAN, f64::NAN);
        self.f_leg_1024(-1.0, -8.0, 0.0, &a_6026, 4.4, 1, (-1.6), M_6029.d[13].get(), M_6029.d[14].get(), 0.0, dy_6031);
        if (w_6034 > 0.25) {
            self.f_WING_1037_2(0, (y_6032 + 1.0), (w_6034 * (0.85 + (0.35 * self.f_swing_1025((T_6030 * 3.1), 0.0)))), M_6029.d[11].get(), M_6029.d[12].get());
        }
    }

    fn f_chain_1023_2(&self, lx_5916: i64, ly_5917: f64, t0_5918: i64, t1_5919: f64, n_5920: i64, len_5921: f64, w0_5922: i64, w1_5923: i64, m_5924: f64, m2_5925: f64) {
        let mut i_5926: i64 = 0;
        let mut a_5927: f64 = f64::NAN;
        let mut x_5928: f64 = f64::NAN;
        let mut y_5929: f64 = f64::NAN;
        let mut w_5930: i64 = 0;
        let mut q_5931: f64 = f64::NAN;
        a_5927 = (t0_5918 as f64);
        x_5928 = (lx_5916 as f64);
        y_5929 = ly_5917;
        i_5926 = 0;;
        'l1: while (i_5926 <= (n_5920 * 2)) {
            w_5930 = i64f(m::round(((w0_5922 as f64) + ((((w1_5923 - w0_5922) * i_5926) as f64) / ((n_5920 * 2) as f64)))));;
            q_5931 = (if (tr(m2_5925) && ((i_5926 % 3) == 2)) { m2_5925 } else { m_5924 });;
            self.f_sq_1022_3(x_5928, y_5929, w_5930, w_5930, q_5931);
            if (i_5926 < (n_5920 * 2)) {
                a_5927 = ((t0_5918 as f64) + ((t1_5919 * (i_5926 as f64)) / 2.0));;
                x_5928 = (x_5928 + ((m::cos((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
                y_5929 = (y_5929 + ((m::sin((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
            }
            i_5926 = i_5926 + 1;
        }
        self.g_TIP_5773.set(0, x_5928);;
        self.g_TIP_5773.set(1, y_5929);;
        self.g_TIP_5773.set(2, a_5927);;
    }

    fn f_chain_1023_3(&self, lx_5916: i64, ly_5917: f64, t0_5918: f64, t1_5919: i64, n_5920: i64, len_5921: f64, w0_5922: i64, w1_5923: i64, m_5924: f64, m2_5925: f64) {
        let mut i_5926: i64 = 0;
        let mut a_5927: f64 = f64::NAN;
        let mut x_5928: f64 = f64::NAN;
        let mut y_5929: f64 = f64::NAN;
        let mut w_5930: i64 = 0;
        let mut q_5931: f64 = f64::NAN;
        a_5927 = t0_5918;
        x_5928 = (lx_5916 as f64);
        y_5929 = ly_5917;
        i_5926 = 0;;
        'l1: while (i_5926 <= (n_5920 * 2)) {
            w_5930 = i64f(m::round(((w0_5922 as f64) + ((((w1_5923 - w0_5922) * i_5926) as f64) / ((n_5920 * 2) as f64)))));;
            q_5931 = (if (tr(m2_5925) && ((i_5926 % 3) == 2)) { m2_5925 } else { m_5924 });;
            self.f_sq_1022_3(x_5928, y_5929, w_5930, w_5930, q_5931);
            if (i_5926 < (n_5920 * 2)) {
                a_5927 = (t0_5918 + (((t1_5919 * i_5926) as f64) / 2.0));;
                x_5928 = (x_5928 + ((m::cos((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
                y_5929 = (y_5929 + ((m::sin((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
            }
            i_5926 = i_5926 + 1;
        }
        self.g_TIP_5773.set(0, x_5928);;
        self.g_TIP_5773.set(1, y_5929);;
        self.g_TIP_5773.set(2, a_5927);;
    }

    fn f_bl_1021_5(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S57>, lx_5892: i64, ly_5893: f64, sx_5894: i64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * ({ let t0 = sx_5894; if (t0 != 0) { t0 } else { 1 } } as f64));
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_6(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S57>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1032(&self, a_6017: &R<S29>, j_6018: &R<S33>, S_6019: &R<S8>, M_6020: &R<S28>, T_6021: f64) {
        let mut s_6022: f64 = f64::NAN;
        let mut dy_6023: f64 = f64::NAN;
        let mut y_6024: f64 = f64::NAN;
        let mut p_6025: R<S57> = <R<S57>>::u();
        s_6022 = j_6018.d[3].get();
        dy_6023 = (3.0 * j_6018.d[6].get());
        y_6024 = (-8.0 + dy_6023);
        p_6025 = { let t0: f64 = M_6020.d[16].get(); let t1: f64 = M_6020.d[17].get(); let t2: f64 = (if (j_6018.d[2].get() > 0.5) { M_6020.d[18].get() } else { M_6020.d[19].get() }); let t3: f64 = M_6020.d[20].get(); let t4: f64 = M_6020.d[21].get(); R::new(S57 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) };
        self.f_leg_1024(-3.0, -3.0, 0.5, &a_6017, 1.8, 1, 0.0, M_6020.d[18].get(), M_6020.d[21].get(), 0.0, dy_6023);
        self.f_leg_1024(3.0, (-3.0 + (2.0 * s_6022)), 0.2, &a_6017, 1.8, 1, 0.0, M_6020.d[18].get(), M_6020.d[21].get(), 0.0, dy_6023);
        if (a_6017.g_.get() > 0.4) {
            self.f_chain_1023_2((-6), (y_6024 + 1.0), (-80), (6.0 * self.f_swing_1025((T_6021 * 5.0), 0.0)), 4, 1.5, 1, 1, M_6020.d[17].get(), f64::NAN);
            self.f_sq_1022_3(self.g_TIP_5773.get(0), self.g_TIP_5773.get(1), 1, 2, M_6020.d[17].get());
        } else {
            self.f_chain_1023_3((-6), (y_6024 + 1.0), (105.0 + (24.0 * self.f_swing_1025((T_6021 * 2.1), 0.0))), 0, 3, 1.5, 1, 1, M_6020.d[17].get(), f64::NAN);
        }
        self.f_bl_1021_5(&self.g_WB_5749, &p_6025, (-6), y_6024, 1, (2.0 * s_6022));
        self.f_leg_1024(-4.0, -3.0, 0.0, &a_6017, 1.8, 2, 0.0, M_6020.d[16].get(), M_6020.d[21].get(), 0.0, dy_6023);
        self.f_leg_1024(2.0, (-3.0 + (2.0 * s_6022)), 0.7, &a_6017, 1.8, 2, 0.0, M_6020.d[16].get(), M_6020.d[21].get(), 0.0, dy_6023);
        self.f_bl_1021_6(&self.g_WH_5750.get((if (j_6018.d[0].get() > 0.5) { 1 } else { 0 })), &p_6025, 3, (((y_6024 - 1.0) + (2.0 * s_6022)) + (i64f(m::round((1.6 * j_6018.d[0].get()))) as f64)), f64::NAN, f64::NAN);
        a_6017.mz_.set([((self.g_aX_5767.get() as f64) + (9.0 * self.g_aF_5770.get())), (((self.g_aY_5769.get() as f64) + y_6024) + 4.0)]);;
    }

    fn f_bl_1021_7(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S58>, lx_5892: i64, ly_5893: f64, sx_5894: i64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * ({ let t0 = sx_5894; if (t0 != 0) { t0 } else { 1 } } as f64));
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_8(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S58>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1031(&self, a_6005: &R<S29>, j_6006: &R<S33>, S_6007: &R<S8>, M_6008: &R<S28>, T_6009: f64) {
        let mut dy_6010: f64 = f64::NAN;
        let mut y_6011: f64 = f64::NAN;
        let mut p_6012: R<S58> = <R<S58>>::u();
        let mut hy_6013: f64 = f64::NAN;
        let mut s_6014: f64 = f64::NAN;
        let mut hx_6015: i64 = 0;
        let mut i_6016: i64 = 0;
        dy_6010 = (4.0 * j_6006.d[6].get());
        y_6011 = (-9.0 + dy_6010);
        p_6012 = { let t0: f64 = M_6008.d[22].get(); let t1: f64 = M_6008.d[23].get(); let t2: f64 = M_6008.d[24].get(); let t3: f64 = M_6008.d[24].get(); let t4: f64 = M_6008.d[25].get(); let t5: f64 = M_6008.d[25].get(); let t6: f64 = M_6008.d[26].get(); R::new(S58 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6)], x: Default::default() }) };
        hy_6013 = ((y_6011 - 3.0) + (i64f(m::round((3.0 * j_6006.d[0].get()))) as f64));
        s_6014 = j_6006.d[3].get();
        hx_6015 = 3;
        i_6016 = (if (j_6006.d[1].get() > 0.5) { 1 } else { (if (j_6006.d[2].get() > 0.5) { 2 } else { 0 }) });
        self.f_chain_1023_3((-8), ((y_6011 + 1.0) + (4.0 * s_6014)), ((150.0 + (26.0 * self.f_swing_1025((T_6009 * 0.9), 0.0))) - (50.0 * a_6005.g_.get())), (-12), 5, 1.5, 1, 1, M_6008.d[22].get(), f64::NAN);
        self.f_sq_1022_3(self.g_TIP_5773.get(0), self.g_TIP_5773.get(1), 2, 2, M_6008.d[23].get());
        self.f_leg_1024(-4.0, -5.0, 0.5, &a_6005, 2.8, 2, (-0.8), M_6008.d[27].get(), M_6008.d[27].get(), 0.0, (dy_6010 + (3.0 * s_6014)));
        self.f_leg_1024(4.0, -5.0, 0.25, &a_6005, 2.8, 2, 0.5, M_6008.d[27].get(), M_6008.d[27].get(), 0.0, dy_6010);
        if (j_6006.d[6].get() > 0.7) {
            self.f_sq_1022_1((-3), (-0.5), 6, 2, M_6008.d[27].get());
            self.f_sq_1022_1(7, (-0.5), 8, 2, M_6008.d[24].get());
        }
        self.f_bl_1021_7(&self.g_LB_5747, &p_6012, (-8), (y_6011 + (3.0 * s_6014)), 1, (-3.0 * s_6014));
        self.f_leg_1024(-6.0, -5.0, 0.0, &a_6005, 2.8, 2, (-0.8), M_6008.d[22].get(), M_6008.d[24].get(), 0.0, (dy_6010 + (3.0 * s_6014)));
        self.f_leg_1024(2.0, -5.0, 0.75, &a_6005, 2.8, 2, 0.5, M_6008.d[22].get(), M_6008.d[24].get(), 0.0, dy_6010);
        if (s_6014 > 0.6) {
            self.f_sq_1022_1((-3), (-0.5), 6, 2, M_6008.d[22].get());
        }
        self.f_bl_1021_8(&self.g_LH_5748.get(i_6016), &p_6012, hx_6015, hy_6013, f64::NAN, f64::NAN);
        a_6005.mz_.set([((self.g_aX_5767.get() as f64) + (11.0 * self.g_aF_5770.get())), (((self.g_aY_5769.get() as f64) + hy_6013) + 5.0)]);;
    }

    fn f_bl_1021_9(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S59>, lx_5892: i64, ly_5893: i64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = (self.g_aY_5769.get() + ly_5893);
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_chain_1023_4(&self, lx_5916: f64, ly_5917: i64, t0_5918: f64, t1_5919: f64, n_5920: i64, len_5921: f64, w0_5922: i64, w1_5923: i64, m_5924: f64, m2_5925: f64) {
        let mut i_5926: i64 = 0;
        let mut a_5927: f64 = f64::NAN;
        let mut x_5928: f64 = f64::NAN;
        let mut y_5929: f64 = f64::NAN;
        let mut w_5930: i64 = 0;
        let mut q_5931: f64 = f64::NAN;
        a_5927 = t0_5918;
        x_5928 = lx_5916;
        y_5929 = (ly_5917 as f64);
        i_5926 = 0;;
        'l1: while (i_5926 <= (n_5920 * 2)) {
            w_5930 = i64f(m::round(((w0_5922 as f64) + ((((w1_5923 - w0_5922) * i_5926) as f64) / ((n_5920 * 2) as f64)))));;
            q_5931 = (if (tr(m2_5925) && ((i_5926 % 3) == 2)) { m2_5925 } else { m_5924 });;
            self.f_sq_1022_3(x_5928, y_5929, w_5930, w_5930, q_5931);
            if (i_5926 < (n_5920 * 2)) {
                a_5927 = (t0_5918 + ((t1_5919 * (i_5926 as f64)) / 2.0));;
                x_5928 = (x_5928 + ((m::cos((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
                y_5929 = (y_5929 + ((m::sin((a_5927 * 0.017453292519943295)) * len_5921) / 2.0));;
            }
            i_5926 = i_5926 + 1;
        }
        self.g_TIP_5773.set(0, x_5928);;
        self.g_TIP_5773.set(1, y_5929);;
        self.g_TIP_5773.set(2, a_5927);;
    }

    fn f_bl_1021_10(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S59>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_EQ_1038(&self, a_6077: &R<S29>, j_6078: &R<S33>, S_6079: &R<S8>, M_6080: &R<S28>, T_6081: f64, p_6082: &R<S59>, BD__6083: &Arr<Sym>, ND_6084: &Arr<Arr<Sym>>, lx_6085: i64, kid_6086: i64, L_6087: i64, nx_6088: i64) {
        let mut dy_6089: f64 = f64::NAN;
        let mut s_6090: f64 = f64::NAN;
        let mut n_6091: i64 = 0;
        let mut y_6092: f64 = f64::NAN;
        let mut h_6093: f64 = f64::NAN;
        let mut i_6094: i64 = 0;
        let mut r_6095: f64 = f64::NAN;
        let mut q_6096: i64 = 0;
        let mut fr_6097: Arr<Sym> = <Arr<Sym>>::u();
        let mut kx_6098: f64 = f64::NAN;
        let mut kk_6099: f64 = f64::NAN;
        let mut q_2_8774: i64 = 0;
        dy_6089 = ((L_6087 as f64) * j_6078.d[6].get());
        s_6090 = j_6078.d[3].get();
        n_6091 = self.st.len(BD__6083.get(0));
        y_6092 = (((((-L_6087) - BD__6083.len()) + 1) as f64) + dy_6089);
        h_6093 = j_6078.d[0].get();
        i_6094 = (if (h_6093 < 0.6) { 0 } else { (if (h_6093 < 1.4) { 1 } else { 2 }) });
        r_6095 = j_6078.d[8].get();
        a_6077.mz_.set([((self.g_aX_5767.get() as f64) + (((nx_6088 + 8) as f64) * self.g_aF_5770.get())), ((((self.g_aY_5769.get() as f64) + y_6092) - 1.0) + ((i_6094 * 3) as f64))]);;
        if (r_6095 > 0.3) {
            if (r_6095 < 0.65) {
                self.f_sq_1022_0((-1), (-3), n_6091, 4, p_6082.d[0].get());
                q_6096 = 0;;
                'l1: while (q_6096 < n_6091) {
                    self.f_sq_1022_0(((lx_6085 + q_6096) + 1), (-4), 1, 3, p_6082.d[1].get());
                    q_6096 = (q_6096 + 3);;
                }
                self.f_sq_1022_0((lx_6085 + 2), (-1), 5, 1, p_6082.d[2].get());
                self.f_sq_1022_0(3, (-1), 5, 1, p_6082.d[2].get());
            } else {
                fr_6097 = (BD__6083.slice(f64::NAN, f64::NAN)).reverse();
                self.f_bl_1021_9(&fr_6097, &p_6082, lx_6085, (-6), f64::NAN, f64::NAN);
                q_2_8774 = 0;;
                'l2: while (q_2_8774 < 4) {
                    kx_6098 = ((lx_6085 as f64) + vg(&([1.5, 3.5, ((n_6091 - 4) as f64), ((n_6091 - 2) as f64)]), q_2_8774));
                    kk_6099 = (2.2 * self.f_swing_1025((T_6081 * 6.0), ((q_2_8774 as f64) * 1.7)));
                    self.f_chain_1023_4(kx_6098, (-6), (-90.0 + (kk_6099 * 9.0)), (kk_6099 * 9.0), 3, 1.6, 1, 1, (if ((q_2_8774 % 2) != 0) { p_6082.d[0].get() } else { p_6082.d[2].get() }), f64::NAN);
                    q_2_8774 = q_2_8774 + 1;
                }
            }
            self.f_sq_1022_0((nx_6088 + 1), (-3), 5, 3, p_6082.d[0].get());
            self.f_sq_1022_0(nx_6088, (-2), 1, 3, p_6082.d[1].get());
            self.f_sq_1022_0((nx_6088 + 2), (-3), 1, 3, p_6082.d[1].get());
            self.f_sq_1022_0((nx_6088 + 5), (-2), 4, 2, p_6082.d[0].get());
            self.f_sq_1022_0((nx_6088 + 7), (-2), 1, 2, p_6082.d[1].get());
            self.f_sq_1022_0((nx_6088 + 4), (-3), 1, 1, p_6082.d[4].get());
            return;
        }
        self.f_leg_1024(((lx_6085 as f64) + 3.5), ((-L_6087) as f64), 0.5, &a_6077, 2.8, 2, (-0.8), p_6082.d[2].get(), p_6082.d[1].get(), (-4.0 * s_6090), dy_6089);
        self.f_leg_1024((((lx_6085 + n_6091) as f64) - 2.5), ((-L_6087) as f64), 0.25, &a_6077, 2.8, 2, 0.5, p_6082.d[2].get(), p_6082.d[1].get(), (5.0 * s_6090), dy_6089);
        if (j_6078.d[6].get() > 0.8) {
            self.f_sq_1022_1((lx_6085 + 4), (-0.5), 6, 1, p_6082.d[2].get());
            self.f_sq_1022_1(nx_6088, (-0.5), 6, 1, p_6082.d[2].get());
        }
        self.f_chain_1023_3(lx_6085, (y_6092 + 1.0), ((105.0 + ((((if a_6077.gust_.get() { 52 } else { 0 }) as f64) * self.g_aF_5770.get()) * -1.0)) + (20.0 * self.f_swing_1025((T_6081 * 2.4), (lx_6085 as f64)))), 0, 4, 1.4, 1, 1, p_6082.d[0].get(), f64::NAN);
        self.f_sq_1022_3(self.g_TIP_5773.get(0), (self.g_TIP_5773.get(1) + 1.0), 1, 2, p_6082.d[1].get());
        self.f_bl_1021_10(&BD__6083, &p_6082, lx_6085, y_6092, f64::NAN, f64::NAN);
        self.f_leg_1024(((lx_6085 as f64) + 1.5), ((-L_6087) as f64), 0.0, &a_6077, 2.8, 2, (-0.8), p_6082.d[0].get(), p_6082.d[1].get(), (-5.0 * s_6090), dy_6089);
        self.f_leg_1024((((lx_6085 + n_6091) as f64) - 3.5), ((-L_6087) as f64), 0.75, &a_6077, 2.8, 2, 0.5, p_6082.d[0].get(), p_6082.d[1].get(), (4.0 * s_6090), dy_6089);
        if ((a_6077.g_.get() < 0.5) || (1 != 0)) {
            self.f_sq_1022_3((((lx_6085 as f64) + 1.5) - (2.5 * s_6090)), ((((-L_6087) as f64) / 2.0) + (dy_6089 / 2.0)), 2, 1, p_6082.d[1].get());
            self.f_sq_1022_3(((((lx_6085 + n_6091) as f64) - 3.5) + (2.0 * s_6090)), ((((-L_6087) as f64) / 2.0) + (dy_6089 / 2.0)), 2, 1, p_6082.d[1].get());
        }
        self.f_bl_1021_10(&ND_6084.get(i_6094), &p_6082, (nx_6088 - 4), (((y_6092 - 5.0) + ((if (h_6093 > 1.7) { 1 } else { 0 }) as f64)) + ((if ((kid_6086 != 0) && (i_6094 != 0)) { 0 } else { 0 }) as f64)), f64::NAN, f64::NAN);
    }

    fn f_anon_1030(&self, a_6000: &R<S29>, j_6001: &R<S33>, S_6002: &R<S8>, M_6003: &R<S28>, T_6004: f64) {
        self.f_EQ_1038(&a_6000, &j_6001, &S_6002, &M_6003, T_6004, &{ let t0: f64 = M_6003.d[32].get(); let t1: f64 = M_6003.d[33].get(); let t2: f64 = M_6003.d[34].get(); let t3: f64 = M_6003.d[33].get(); let t4: f64 = (if (j_6001.d[2].get() > 0.5) { M_6003.d[34].get() } else { M_6003.d[35].get() }); R::new(S59 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) }, &self.g_YB_5745, &self.g_YN_5746, (-6), 1, 4, 5);
    }

    fn f_anon_1029(&self, a_5995: &R<S29>, j_5996: &R<S33>, S_5997: &R<S8>, M_5998: &R<S28>, T_5999: f64) {
        self.f_EQ_1038(&a_5995, &j_5996, &S_5997, &M_5998, T_5999, &{ let t0: f64 = M_5998.d[28].get(); let t1: f64 = M_5998.d[29].get(); let t2: f64 = M_5998.d[30].get(); let t3: f64 = M_5998.d[29].get(); let t4: f64 = (if (j_5996.d[2].get() > 0.5) { M_5998.d[30].get() } else { M_5998.d[31].get() }); R::new(S59 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) }, &self.g_ZB_5743, &self.g_ZN_5744, (-8), 0, 5, 6);
    }

    fn f_bl_1021_11(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S60>, lx_5892: i64, ly_5893: f64, sx_5894: i64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * ({ let t0 = sx_5894; if (t0 != 0) { t0 } else { 1 } } as f64));
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_12(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S60>, lx_5892: f64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + (lx_5892 * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1028(&self, a_5978: &R<S29>, j_5979: &R<S33>, S_5980: &R<S8>, M_5981: &R<S28>, T_5982: f64) {
        let mut dy_5983: f64 = f64::NAN;
        let mut y_5984: f64 = f64::NAN;
        let mut p_5985: R<S60> = <R<S60>>::u();
        let mut s_5986: f64 = f64::NAN;
        let mut sh_5987: f64 = f64::NAN;
        let mut i_5989: i64 = 0;
        let mut ex_5990: f64 = f64::NAN;
        let mut ey_5991: f64 = f64::NAN;
        let mut an_5992: f64 = f64::NAN;
        let mut bx_5993: i64 = 0;
        let mut by_5994: i64 = 0;
        dy_5983 = (12.0 * j_5979.d[6].get());
        y_5984 = (-21.0 + dy_5983);
        p_5985 = { let t0: f64 = M_5981.d[36].get(); let t1: f64 = M_5981.d[37].get(); let t2: f64 = (if (j_5979.d[2].get() > 0.5) { M_5981.d[38].get() } else { M_5981.d[39].get() }); R::new(S60 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2)], x: Default::default() }) };
        s_5986 = j_5979.d[3].get();
        sh_5987 = (5.0 * s_5986);
        self.f_leg_1024(-3.0, -13.0, 0.6, &a_5978, 3.4, 2, (-0.8), M_5981.d[38].get(), M_5981.d[39].get(), 0.0, dy_5983);
        self.f_leg_1024(5.0, (-13.0 + sh_5987), 0.35, &a_5978, 3.4, 2, 0.5, M_5981.d[38].get(), M_5981.d[39].get(), (5.0 * s_5986), dy_5983);
        if (j_5979.d[6].get() > 0.75) {
            self.f_sq_1022_1((-3), (-0.5), 8, 2, M_5981.d[38].get());
            self.f_sq_1022_1(9, (-0.5), 7, 2, M_5981.d[38].get());
        }
        self.f_chain_1023_3((-7), (y_5984 + 4.0), (98.0 + (16.0 * self.f_swing_1025((T_5982 * 1.7), 2.0))), 0, 5, 1.6, 1, 1, M_5981.d[36].get(), f64::NAN);
        self.f_sq_1022_3(self.g_TIP_5773.get(0), (self.g_TIP_5773.get(1) + 1.0), 1, 3, M_5981.d[39].get());
        self.f_chain_1023_1(5, ((y_5984 + 2.0) + sh_5987), j_5979.d[5].get(), j_5979.d[7].get(), 8, 1.75, 5, 3, M_5981.d[36].get(), M_5981.d[37].get());
        ex_5990 = self.g_TIP_5773.get(0);
        ey_5991 = self.g_TIP_5773.get(1);
        an_5992 = self.g_TIP_5773.get(2);
        self.f_bl_1021_11(&self.g_GB_5741, &p_5985, (-7), y_5984, 1, sh_5987);
        self.f_leg_1024(-5.0, -13.0, 0.1, &a_5978, 3.4, 2, (-0.8), M_5981.d[36].get(), M_5981.d[39].get(), 0.0, dy_5983);
        self.f_leg_1024(4.0, (-13.0 + sh_5987), 0.85, &a_5978, 3.4, 2, 0.5, M_5981.d[36].get(), M_5981.d[39].get(), (-5.0 * s_5986), dy_5983);
        i_5989 = (if (j_5979.d[1].get() > 0.5) { 2 } else { (if (an_5992 > 12.0) { 1 } else { 0 }) });;
        self.f_bl_1021_12(&self.g_GH_5742.get(i_5989), &p_5985, (ex_5990 - 2.0), (ey_5991 - ((if (i_5989 == 2) { 4 } else { 3 }) as f64)), f64::NAN, f64::NAN);
        a_5978.mz_.set([((self.g_aX_5767.get() as f64) + ((ex_5990 + 5.0) * self.g_aF_5770.get())), ((self.g_aY_5769.get() as f64) + ey_5991)]);;
        if (S_5980.ox_.get() > 0.5) {
            bx_5993 = ((-2) + (if (m::sin((T_5982 * 0.23)) > 0.3) { 4 } else { 0 }));
            by_5994 = i64f(m::round((((y_5984 - 1.0) + ((if (bx_5993 > 0) { (-1) } else { 1 }) as f64)) + ((sh_5987 * ((bx_5993 + 7) as f64)) / 13.0))));
            if (j_5979.d[5].get() > -120.0) {
                self.f_sq_1022_1(bx_5993, ((by_5994 as f64) - 0.5), 3, 2, M_5981.d[40].get());
                self.f_sq_1022_2(((bx_5993 as f64) + 1.5), (by_5994 - 2), 2, 1, M_5981.d[40].get());
                self.f_sq_1022_0((bx_5993 + 3), (by_5994 - 2), 1, 1, M_5981.d[41].get());
                self.f_sq_1022_0((bx_5993 - 2), by_5994, 1, 1, M_5981.d[40].get());
            }
        }
    }

    fn f_bl_1021_13(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S61>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_14(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S61>, lx_5892: f64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + (lx_5892 * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1027(&self, a_5968: &R<S29>, j_5969: &R<S33>, S_5970: &R<S8>, M_5971: &R<S28>, T_5972: f64) {
        let mut dy_5973: f64 = f64::NAN;
        let mut y_5974: f64 = f64::NAN;
        let mut z_5975: bool = false;
        let mut p_5976: R<S61> = <R<S61>>::u();
        let mut hy_5977: f64 = f64::NAN;
        dy_5973 = (4.0 * j_5969.d[6].get());
        y_5974 = (-11.0 + dy_5973);
        z_5975 = (j_5969.d[2].get() > 0.5);
        p_5976 = { let t0: f64 = M_5971.d[42].get(); let t1: f64 = M_5971.d[43].get(); let t2: f64 = M_5971.d[42].get(); let t3: f64 = M_5971.d[44].get(); let t4: f64 = (if z_5975 { M_5971.d[43].get() } else { M_5971.d[45].get() }); let t5: f64 = M_5971.d[46].get(); R::new(S61 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5)], x: Default::default() }) };
        hy_5977 = ((y_5974 - 2.0) + (i64f(m::round((2.0 * j_5969.d[0].get()))) as f64));
        self.f_leg_1024(-3.0, -5.0, 0.5, &a_5968, 2.2, 2, (-0.5), M_5971.d[43].get(), M_5971.d[43].get(), 0.0, dy_5973);
        self.f_leg_1024(3.5, -5.0, 0.25, &a_5968, 2.2, 2, 0.5, M_5971.d[43].get(), M_5971.d[43].get(), 0.0, dy_5973);
        if (j_5969.d[6].get() > 0.8) {
            self.f_sq_1022_1((-2), (-0.5), 5, 1, M_5971.d[43].get());
            self.f_sq_1022_1(6, (-0.5), 6, 1, M_5971.d[43].get());
        }
        self.f_chain_1023_3((-7), (y_5974 + 3.0), (120.0 + (26.0 * self.f_swing_1025((T_5972 * 2.6), 0.0))), 0, 3, 1.5, 1, 1, M_5971.d[43].get(), f64::NAN);
        self.f_bl_1021_13(&self.g_KB_5738, &p_5976, (-7), y_5974, f64::NAN, f64::NAN);
        self.f_leg_1024(-5.0, -5.0, 0.0, &a_5968, 2.2, 3, (-0.5), M_5971.d[42].get(), M_5971.d[46].get(), 0.0, dy_5973);
        self.f_leg_1024(2.0, -5.0, 0.75, &a_5968, 2.2, 3, 0.5, M_5971.d[42].get(), M_5971.d[46].get(), 0.0, dy_5973);
        self.f_chain_1023_1(9, (hy_5977 + 5.0), j_5969.d[5].get(), j_5969.d[7].get(), 6, 1.25, 2, 2, M_5971.d[42].get(), M_5971.d[43].get());
        a_5968.tip_.set([((self.g_aX_5767.get() as f64) + (self.g_TIP_5773.get(0) * self.g_aF_5770.get())), ((self.g_aY_5769.get() as f64) + self.g_TIP_5773.get(1))]);;
        self.f_bl_1021_13(&self.g_KH_5739, &p_5976, 3, hy_5977, f64::NAN, f64::NAN);
        self.f_bl_1021_14(&self.g_KE_5740, &p_5976, (6.0 - (5.0 * j_5969.d[9].get())), (hy_5977 + 2.0), j_5969.d[9].get(), f64::NAN);
        a_5968.mz_.set([((self.g_aX_5767.get() as f64) + (10.0 * self.g_aF_5770.get())), (((self.g_aY_5769.get() as f64) + hy_5977) + 5.0)]);;
    }

    fn f_bl_1021_15(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S62>, lx_5892: i64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + ((lx_5892 as f64) * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_bl_1021_16(&self, rows_5890: &Arr<Sym>, pm_5891: &R<S62>, lx_5892: f64, ly_5893: f64, sx_5894: f64, sh_5895: f64) {
        let mut j_5896: i64 = 0;
        let mut i_5897: i64 = 0;
        let mut n_5899: i64 = 0;
        let mut c_5900: Sym = Sym(0);
        let mut m_5901: f64 = f64::NAN;
        let mut X_5902: i64 = 0;
        let mut Y_5903: i64 = 0;
        let mut f_5904: f64 = f64::NAN;
        let mut X0_5905: f64 = f64::NAN;
        let mut dy_5906: i64 = 0;
        n_5899 = self.st.len(rows_5890.get(0));
        Y_5903 = i64f(m::round(((self.g_aY_5769.get() as f64) + ly_5893)));
        f_5904 = (self.g_aF_5770.get() * { let t0 = sx_5894; if tr(t0) { t0 } else { 1.0 } });
        X0_5905 = ((self.g_aX_5767.get() as f64) + (lx_5892 * self.g_aF_5770.get()));
        dy_5906 = 0;
        i_5897 = 0;;
        'l1: while (i_5897 < n_5899) {
            X_5902 = i64f(m::floor((X0_5905 + (((i_5897 as f64) + 0.5) * f_5904))));;
            if tr(sh_5895) {
                dy_5906 = i64f(m::round(((sh_5895 * (i_5897 as f64)) / ((n_5899 - 1) as f64))));;
            }
            j_5896 = 0;;
            'l2: while (j_5896 < rows_5890.len()) {
                'c2: {
                    c_5900 = self.st.char_at(rows_5890.get(j_5896), (i_5897 as f64));;
                    if (c_5900 == Sym(48)) {
                        break 'c2;
                    }
                    m_5901 = pm_5891.dg(c_5900);;
                    if m_5901.is_nan() {
                        break 'c2;
                    }
                    self.f_dot_1020_0(X_5902, ((Y_5903 + j_5896) + dy_5906), m_5901);
                    if ((f_5904 > 1.0) || (f_5904 < -1.0)) {
                        self.f_dot_1020_0((X_5902 + (if (f_5904 > 0.0) { 1 } else { (-1) })), ((Y_5903 + j_5896) + dy_5906), m_5901);
                    }
                }
                j_5896 = j_5896 + 1;
            }
            i_5897 = i_5897 + 1;
        }
    }

    fn f_anon_1026(&self, a_5957: &R<S29>, j_5958: &R<S33>, S_5959: &R<S8>, M_5960: &R<S28>, T_5961: f64) {
        let mut dy_5962: f64 = f64::NAN;
        let mut y_5963: f64 = f64::NAN;
        let mut z_5964: bool = false;
        let mut p_5965: R<S62> = <R<S62>>::u();
        let mut hy_5966: f64 = f64::NAN;
        let mut f_5967: f64 = f64::NAN;
        dy_5962 = (7.0 * j_5958.d[6].get());
        y_5963 = (-20.0 + dy_5962);
        z_5964 = (j_5958.d[2].get() > 0.5);
        p_5965 = { let t0: f64 = M_5960.d[47].get(); let t1: f64 = M_5960.d[48].get(); let t2: f64 = M_5960.d[47].get(); let t3: f64 = (if z_5964 { M_5960.d[48].get() } else { M_5960.d[49].get() }); let t4: f64 = M_5960.d[50].get(); R::new(S62 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) };
        hy_5966 = ((y_5963 - 1.0) + (i64f(m::round((2.4 * j_5958.d[0].get()))) as f64));
        f_5967 = j_5958.d[9].get();
        self.f_leg_1024(-6.0, -9.0, 0.5, &a_5957, 2.6, 4, (-0.6), M_5960.d[48].get(), M_5960.d[48].get(), 0.0, dy_5962);
        self.f_leg_1024(5.0, -9.0, 0.25, &a_5957, 2.6, 4, 0.6, M_5960.d[48].get(), M_5960.d[48].get(), 0.0, dy_5962);
        self.f_chain_1023_3((-12), (y_5963 + 5.0), (100.0 + (14.0 * self.f_swing_1025((T_5961 * 1.3), 1.0))), 0, 4, 1.7, 1, 1, M_5960.d[48].get(), f64::NAN);
        self.f_sq_1022_3(self.g_TIP_5773.get(0), (self.g_TIP_5773.get(1) + 1.0), 1, 2, M_5960.d[49].get());
        self.f_bl_1021_15(&self.g_EB_5735, &p_5965, (-12), y_5963, f64::NAN, f64::NAN);
        self.f_leg_1024(-9.0, -9.0, 0.0, &a_5957, 2.6, 4, (-0.6), M_5960.d[47].get(), M_5960.d[51].get(), 0.0, dy_5962);
        self.f_leg_1024(3.0, -9.0, 0.75, &a_5957, 2.6, 4, 0.6, M_5960.d[47].get(), M_5960.d[51].get(), 0.0, dy_5962);
        self.f_chain_1023_1(14, (hy_5966 + 6.0), j_5958.d[5].get(), j_5958.d[7].get(), 8, 1.75, 4, 2, M_5960.d[47].get(), M_5960.d[48].get());
        a_5957.tip_.set([((self.g_aX_5767.get() as f64) + (self.g_TIP_5773.get(0) * self.g_aF_5770.get())), ((self.g_aY_5769.get() as f64) + self.g_TIP_5773.get(1))]);;
        self.f_bl_1021_15(&self.g_EH_5736, &p_5965, 7, hy_5966, f64::NAN, f64::NAN);
        self.f_sq_1022_3(14.5, (hy_5966 + 9.0), 2, 1, M_5960.d[51].get());
        self.f_sq_1022_3(15.5, (hy_5966 + 10.0), 2, 1, M_5960.d[51].get());
        self.f_sq_1022_1(17, (hy_5966 + 10.0), 2, 1, M_5960.d[51].get());
        self.f_sq_1022_1(18, (hy_5966 + 9.0), 1, 1, M_5960.d[51].get());
        self.f_bl_1021_16(&self.g_EE_5737, &p_5965, (11.0 - (8.4 * f_5967)), (hy_5966 + 1.0), f_5967, f64::NAN);
        a_5957.mz_.set([((self.g_aX_5767.get() as f64) + (16.0 * self.g_aF_5770.get())), (((self.g_aY_5769.get() as f64) + hy_5966) + 8.0)]);;
    }

    fn call4(&self, f_: u16, a0_: &R<S29>, a1_: &R<S33>, a2_: &R<S8>, a3_: &R<S28>, a4_: f64) {
        match f_ {
            1036 => { self.f_anon_1036(a0_, a1_, a2_, a3_, a4_); },
            1035 => { self.f_anon_1035(a0_, a1_, a2_, a3_, a4_); },
            1033 => { self.f_anon_1033(a0_, a1_, a2_, a3_, a4_); },
            1032 => { self.f_anon_1032(a0_, a1_, a2_, a3_, a4_); },
            1031 => { self.f_anon_1031(a0_, a1_, a2_, a3_, a4_); },
            1030 => { self.f_anon_1030(a0_, a1_, a2_, a3_, a4_); },
            1029 => { self.f_anon_1029(a0_, a1_, a2_, a3_, a4_); },
            1028 => { self.f_anon_1028(a0_, a1_, a2_, a3_, a4_); },
            1027 => { self.f_anon_1027(a0_, a1_, a2_, a3_, a4_); },
            1026 => { self.f_anon_1026(a0_, a1_, a2_, a3_, a4_); },
            _ => undef_fn(f_),
        }
    }
}
