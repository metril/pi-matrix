// Converted from the JS world "kangaroovalley" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("kangaroovalley.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("shootingstar", 500.0, 3.5).night().ok(|q| (q.night && q.clear)),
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
    w3_: Cell<[f64; 3]>,
    eg_: Cell<f64>,
    grn_: Cell<f64>,
    wd_: Cell<f64>,
    wp_: Cell<f64>,
    cov_: Cell<f64>,
    wet_: Cell<f64>,
    T_: Cell<f64>,
    rnf_: Cell<f64>,
    A_: JC<R<S22>>,
    tr_: JC<Arr<Arr<f64>>>,
    wi_: Cell<f64>,
    dr__: JC<Arr<R<S23>>>,
    fal_: Cell<f64>,
    flo_: Cell<f64>,
    stf_: JC<R<S24>>,
    rb_: Cell<f64>,
    fog_: Cell<f64>,
    ice_: Cell<f64>,
    stm_: Cell<f64>,
    lfn_: Cell<f64>,
    lfo_: Cell<f64>,
    lf_: JC<Arr<R<S25>>>,
    gu_: Cell<f64>,
    fl_: Cell<f64>,
    dp_: Cell<f64>,
    rnn_: Cell<f64>,
    rn_: JC<Arr<R<S26>>>,
    snf_: Cell<f64>,
    sf_: JC<Arr<R<S27>>>,
    hl_: JC<Arr<R<S28>>>,
    hlf_: Cell<f64>,
    k0_: JC<R<S12>>,
    H_: Cell<f64>,
    nh_: Cell<f64>,
    nt_: Cell<f64>,
    sh_: Cell<f64>,
    bg_: Cell<f64>,
    J_: JC<R<S29>>,
    lit_: Cell<f64>,
    mb_: Cell<f64>,
    mw_: Cell<f64>,
    md_: Cell<f64>,
    mn_: Cell<f64>,
    gb_: Cell<f64>,
    gw_: Cell<f64>,
    op_: Cell<f64>,
    rbw_: Cell<f64>,
    rbt_: Cell<f64>,
    snh_: Cell<f64>,
    gm__: Cell<f64>,
    cap_: Cell<f64>,
    lean_: Cell<f64>,
    hurry_: Cell<f64>,
    MP_: JC<R<S30>>,
    GP_: JC<R<S31>>,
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
    M_: JC<R<S32>>,
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { W_: Ld::ld(r), w3_: Ld::ld(r), eg_: Ld::ld(r), grn_: Ld::ld(r), wd_: Ld::ld(r), wp_: Ld::ld(r), cov_: Ld::ld(r), wet_: Ld::ld(r), T_: Ld::ld(r), rnf_: Ld::ld(r), A_: Ld::ld(r), tr_: Ld::ld(r), wi_: Ld::ld(r), dr__: Ld::ld(r), fal_: Ld::ld(r), flo_: Ld::ld(r), stf_: Ld::ld(r), rb_: Ld::ld(r), fog_: Ld::ld(r), ice_: Ld::ld(r), stm_: Ld::ld(r), lfn_: Ld::ld(r), lfo_: Ld::ld(r), lf_: Ld::ld(r), gu_: Ld::ld(r), fl_: Ld::ld(r), dp_: Ld::ld(r), rnn_: Ld::ld(r), rn_: Ld::ld(r), snf_: Ld::ld(r), sf_: Ld::ld(r), hl_: Ld::ld(r), hlf_: Ld::ld(r), k0_: Ld::ld(r), H_: Ld::ld(r), nh_: Ld::ld(r), nt_: Ld::ld(r), sh_: Ld::ld(r), bg_: Ld::ld(r), J_: Ld::ld(r), lit_: Ld::ld(r), mb_: Ld::ld(r), mw_: Ld::ld(r), md_: Ld::ld(r), mn_: Ld::ld(r), gb_: Ld::ld(r), gw_: Ld::ld(r), op_: Ld::ld(r), rbw_: Ld::ld(r), rbt_: Ld::ld(r), snh_: Ld::ld(r), gm__: Ld::ld(r), cap_: Ld::ld(r), lean_: Ld::ld(r), hurry_: Ld::ld(r), MP_: Ld::ld(r), GP_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    st_: JC<R<S5>>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S57>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w3_: Ld::ld(r), dt_: Ld::ld(r), sa_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), la_: Ld::ld(r) } } }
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
    mats_: JC<R<S44>>,
    pal_: JC<R<S45>>,
    gl_: JC<R<S42>>,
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
    /// W
    d: [JC<R<S37>>; 1],
    x: Extra<R<S37>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 1] = [Sym(89)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> R<S37> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S37>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    l_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S24 {
    t_: Cell<f64>,
    on_: Cell<f64>,
    flash_: Cell<f64>,
    bolt_: Cell<f64>,
    w_: Cell<f64>,
    born_: Cell<f64>,
    storm_: Cell<f64>,
    kind_: Cell<f64>,
    id_: Cell<f64>,
    only_: Cell<Sym>,
    side_: Cell<f64>,
    clk_: Cell<f64>,
    nb_: Cell<f64>,
    tb_: Cell<f64>,
    ub_: Cell<f64>,
    bid_: Cell<f64>,
    u_: Cell<f64>,
    sx_: Cell<f64>,
    sa_: Cell<f64>,
    sy_: Cell<f64>,
    light_: Cell<f64>,
    x1_: Cell<f64>,
    x0_: Cell<f64>,
    m_: JC<R<S39>>,
    free_: Cell<[f64; 2]>,
    rest_: Cell<f64>,
    base_: Cell<f64>,
    row_: Cell<f64>,
    fresh_: Cell<f64>,
    sl_: Cell<f64>,
    from_: Cell<f64>,
    X_: Cell<f64>,
    bs_: Cell<f64>,
    last_: Cell<f64>,
    px_: Cell<f64>,
    py_: Cell<f64>,
    fx_: Cell<f64>,
    pn_: Cell<f64>,
    bx_: Cell<f64>,
    fy_: Cell<f64>,
    gain_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    top_: Cell<f64>,
    ground_: Cell<f64>,
    levels_: Cell<f64>,
    haze_: Cell<f64>,
    tint_: Cell<f64>,
    rain_: Cell<f64>,
    by_: Cell<f64>,
    pt_: Cell<f64>,
    pp_: JC<Ta<i16>>,
    pa_: JC<Ta<f32>>,
    c_: JC<Ta<f64>>,
    q_: JC<Arr<f64>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { t_: Ld::ld(r), on_: Ld::ld(r), flash_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), storm_: Ld::ld(r), kind_: Ld::ld(r), id_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), nb_: Ld::ld(r), tb_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), x1_: Ld::ld(r), x0_: Ld::ld(r), m_: Ld::ld(r), free_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), row_: Ld::ld(r), fresh_: Ld::ld(r), sl_: Ld::ld(r), from_: Ld::ld(r), X_: Ld::ld(r), bs_: Ld::ld(r), last_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), fx_: Ld::ld(r), pn_: Ld::ld(r), bx_: Ld::ld(r), fy_: Ld::ld(r), gain_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), ground_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), rain_: Ld::ld(r), by_: Ld::ld(r), pt_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), c_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    ph_: Cell<f64>,
    on_: Cell<bool>,
    v_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), ph_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r) } } }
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
    st_: Cell<f64>,
    t_: Cell<f64>,
    u_: Cell<f64>,
    x_: Cell<f64>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    h_: Cell<f64>,
    g_: Cell<f64>,
    n_: Cell<f64>,
    D_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { st_: Ld::ld(r), t_: Ld::ld(r), u_: Ld::ld(r), x_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), h_: Ld::ld(r), g_: Ld::ld(r), n_: Ld::ld(r), D_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S30 {
    /// b
    d: [Cell<f64>; 1],
    x: Extra<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 1] = [Sym(100)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> f64 { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// g p w
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 3] = [Sym(105), Sym(114), Sym(121)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 114 => Some(1), 121 => Some(2), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// k3 k6 k2 k5 tr e3 h3 gf gm gn gl k1 k4 h1 h2 fg b1 b2 lo l3 l2 lf wt fl fm ey no Gg Gp Gw sk1 sun ov2 ov1 Jc Jl bt sky t9 fc2 fc3 fc1 Rc Rd Rl Wc Wd Wl Ac Ad Al Bc Bd Bl um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 62],
    x: Extra<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 62] = [Sym(386), Sym(389), Sym(385), Sym(388), Sym(403), Sym(390), Sym(391), Sym(394), Sym(396), Sym(398), Sym(399), Sym(384), Sym(387), Sym(382), Sym(383), Sym(392), Sym(400), Sym(401), Sym(407), Sym(408), Sym(406), Sym(405), Sym(397), Sym(393), Sym(395), Sym(423), Sym(424), Sym(425), Sym(426), Sym(427), Sym(375), Sym(376), Sym(380), Sym(381), Sym(421), Sym(422), Sym(402), Sym(374), Sym(404), Sym(378), Sym(377), Sym(379), Sym(409), Sym(410), Sym(411), Sym(412), Sym(413), Sym(414), Sym(415), Sym(416), Sym(417), Sym(418), Sym(419), Sym(420), Sym(428), Sym(429), Sym(430), Sym(431), Sym(432), Sym(433), Sym(434), Sym(435)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 386 => Some(0), 389 => Some(1), 385 => Some(2), 388 => Some(3), 403 => Some(4), 390 => Some(5), 391 => Some(6), 394 => Some(7), 396 => Some(8), 398 => Some(9), 399 => Some(10), 384 => Some(11), 387 => Some(12), 382 => Some(13), 383 => Some(14), 392 => Some(15), 400 => Some(16), 401 => Some(17), 407 => Some(18), 408 => Some(19), 406 => Some(20), 405 => Some(21), 397 => Some(22), 393 => Some(23), 395 => Some(24), 423 => Some(25), 424 => Some(26), 425 => Some(27), 426 => Some(28), 427 => Some(29), 375 => Some(30), 376 => Some(31), 380 => Some(32), 381 => Some(33), 421 => Some(34), 422 => Some(35), 402 => Some(36), 374 => Some(37), 404 => Some(38), 378 => Some(39), 377 => Some(40), 379 => Some(41), 409 => Some(42), 410 => Some(43), 411 => Some(44), 412 => Some(45), 413 => Some(46), 414 => Some(47), 415 => Some(48), 416 => Some(49), 417 => Some(50), 418 => Some(51), 419 => Some(52), 420 => Some(53), 428 => Some(54), 429 => Some(55), 430 => Some(56), 431 => Some(57), 432 => Some(58), 433 => Some(59), 434 => Some(60), 435 => Some(61), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> f64 { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    tr_: JC<Ta<i16>>,
    lf_: JC<Ta<i16>>,
    cu_: JC<Arr<Ta<i16>>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { tr_: Ld::ld(r), lf_: Ld::ld(r), cu_: Ld::ld(r) } } }
pub struct S34 {
    p_: JC<Arr<Arr<f64>>>,
    h_: JC<Arr<[f64; 4]>>,
    t_: JC<Arr<[f64; 4]>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { p_: Ld::ld(r), h_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S35 {
    /// R A B W
    d: [JC<R<S36>>; 4],
    x: Extra<R<S36>>,
    m_: Cell<f64>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), m_: Ld::ld(r) } } }
static K_S35: [Sym; 4] = [Sym(84), Sym(67), Sym(68), Sym(89)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 84 => Some(0), 67 => Some(1), 68 => Some(2), 89 => Some(3), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> R<S36> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S36>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    _0_: Cell<f64>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _5_: Cell<[f64; 2]>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _5_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S37 {
    md_: Cell<f64>,
    pl_: JC<R<S36>>,
    hp_: Cell<f64>,
    px_: Cell<f64>,
    x_: Cell<f64>,
    D_: Cell<f64>,
    id_: Cell<Sym>,
    fs_: Cell<f64>,
    go_: Cell<f64>,
    t_: Cell<f64>,
    ph_: Cell<f64>,
    hv_: Cell<f64>,
    hh_: Cell<f64>,
    hw_: Cell<f64>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    nh_: Cell<f64>,
    land_: Cell<f64>,
    wt_: Cell<f64>,
    wq_: Cell<f64>,
    hd_: Cell<f64>,
    slp_: Cell<f64>,
    bl_: Cell<f64>,
    gyv_: Cell<f64>,
    cx_: Cell<f64>,
    cy_: Cell<f64>,
    by_: Cell<f64>,
    py_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    cl_: Cell<f64>,
    ct_: Cell<f64>,
    ch_: Cell<f64>,
    cf_: Cell<f64>,
    cq_: Cell<f64>,
    cw_: Cell<f64>,
    cx0_: Cell<f64>,
    gD_: Cell<f64>,
    dn_: Cell<f64>,
    dz_: Cell<f64>,
    P_: JC<Ta<f64>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { md_: Ld::ld(r), pl_: Ld::ld(r), hp_: Ld::ld(r), px_: Ld::ld(r), x_: Ld::ld(r), D_: Ld::ld(r), id_: Ld::ld(r), fs_: Ld::ld(r), go_: Ld::ld(r), t_: Ld::ld(r), ph_: Ld::ld(r), hv_: Ld::ld(r), hh_: Ld::ld(r), hw_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), nh_: Ld::ld(r), land_: Ld::ld(r), wt_: Ld::ld(r), wq_: Ld::ld(r), hd_: Ld::ld(r), slp_: Ld::ld(r), bl_: Ld::ld(r), gyv_: Ld::ld(r), cx_: Ld::ld(r), cy_: Ld::ld(r), by_: Ld::ld(r), py_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), cl_: Ld::ld(r), ct_: Ld::ld(r), ch_: Ld::ld(r), cf_: Ld::ld(r), cq_: Ld::ld(r), cw_: Ld::ld(r), cx0_: Ld::ld(r), gD_: Ld::ld(r), dn_: Ld::ld(r), dz_: Ld::ld(r), P_: Ld::ld(r) } } }
pub struct S38 {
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
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S39 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    L_: JC<Arr<f64>>,
    Y_: Cell<f64>,
    A_: JC<Ta<f32>>,
    H_: JC<Ta<f32>>,
    U_: JC<Ta<f32>>,
    sx_: Cell<f64>,
    sy_: Cell<f64>,
    a_: JC<Ta<f32>>,
    t_: JC<Ta<f32>>,
    rn_: JC<Arr<[f64; 4]>>,
    fl_: Cell<bool>,
    by_: JC<Ta<i16>>,
    gx_: JC<Ta<f32>>,
    gy_: JC<Ta<f32>>,
    en_: JC<Arr<R<S48>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    ty_: JC<Ta<i16>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { w_: Ld::ld(r), h_: Ld::ld(r), L_: Ld::ld(r), Y_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), by_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), ty_: Ld::ld(r) } } }
pub struct S40 {
    /// R W A B
    d: [JC<R<S41>>; 4],
    x: Extra<R<S41>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S40: [Sym; 4] = [Sym(84), Sym(89), Sym(67), Sym(68)];
#[inline] fn K_S40_(k: Sym) -> Option<usize> { match k.0 { 84 => Some(0), 89 => Some(1), 67 => Some(2), 68 => Some(3), _ => None } }
impl S40 {
    fn dg(&self, k: Sym) -> R<S41> { match K_S40_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S41>) { match K_S40_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S41 {
    z_: Cell<f64>,
    r_: Cell<[f64; 4]>,
    bl_: Cell<f64>,
    nl_: Cell<f64>,
    nw_: Cell<f64>,
    ear_: Cell<f64>,
    tl_: Cell<f64>,
    tw_: Cell<f64>,
    hop_: Cell<f64>,
    ht_: Cell<f64>,
    hh_: Cell<f64>,
    wt_: Cell<f64>,
    rch_: Cell<[f64; 2]>,
    torn_: Cell<f64>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { z_: Ld::ld(r), r_: Ld::ld(r), bl_: Ld::ld(r), nl_: Ld::ld(r), nw_: Ld::ld(r), ear_: Ld::ld(r), tl_: Ld::ld(r), tw_: Ld::ld(r), hop_: Ld::ld(r), ht_: Ld::ld(r), hh_: Ld::ld(r), wt_: Ld::ld(r), rch_: Ld::ld(r), torn_: Ld::ld(r) } } }
pub struct S42 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S43>>; 12],
    x: Extra<R<S43>>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 12] = [Sym(136), Sym(185), Sym(133), Sym(135), Sym(134), Sym(186), Sym(187), Sym(188), Sym(137), Sym(138), Sym(139), Sym(189)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 185 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 186 => Some(5), 187 => Some(6), 188 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 189 => Some(11), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> R<S43> { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S43>) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S44 {
    /// sky sk1 sun fc3 fc2 fc1 ov2 ov1 h1 h2 k1 k2 k3 k4 k5 k6 e3 h3 fg fl gf fm gm wt gn gl b1 b2 bt tr t9 lf l2 lo l3 Rc Rd Rl Wc Wd Wl Ac Ad Al Bc Bd Bl Jc Jl ey no Gg Gp Gw um1 um2 um3 pp
    d: [JC<R<S14>>; 58],
    x: Extra<R<S14>>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 58] = [Sym(374), Sym(375), Sym(376), Sym(377), Sym(378), Sym(379), Sym(380), Sym(381), Sym(382), Sym(383), Sym(384), Sym(385), Sym(386), Sym(387), Sym(388), Sym(389), Sym(390), Sym(391), Sym(392), Sym(393), Sym(394), Sym(395), Sym(396), Sym(397), Sym(398), Sym(399), Sym(400), Sym(401), Sym(402), Sym(403), Sym(404), Sym(405), Sym(406), Sym(407), Sym(408), Sym(409), Sym(410), Sym(411), Sym(412), Sym(413), Sym(414), Sym(415), Sym(416), Sym(417), Sym(418), Sym(419), Sym(420), Sym(421), Sym(422), Sym(423), Sym(424), Sym(425), Sym(426), Sym(427), Sym(428), Sym(429), Sym(430), Sym(431)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 374 => Some(0), 375 => Some(1), 376 => Some(2), 377 => Some(3), 378 => Some(4), 379 => Some(5), 380 => Some(6), 381 => Some(7), 382 => Some(8), 383 => Some(9), 384 => Some(10), 385 => Some(11), 386 => Some(12), 387 => Some(13), 388 => Some(14), 389 => Some(15), 390 => Some(16), 391 => Some(17), 392 => Some(18), 393 => Some(19), 394 => Some(20), 395 => Some(21), 396 => Some(22), 397 => Some(23), 398 => Some(24), 399 => Some(25), 400 => Some(26), 401 => Some(27), 402 => Some(28), 403 => Some(29), 404 => Some(30), 405 => Some(31), 406 => Some(32), 407 => Some(33), 408 => Some(34), 409 => Some(35), 410 => Some(36), 411 => Some(37), 412 => Some(38), 413 => Some(39), 414 => Some(40), 415 => Some(41), 416 => Some(42), 417 => Some(43), 418 => Some(44), 419 => Some(45), 420 => Some(46), 421 => Some(47), 422 => Some(48), 423 => Some(49), 424 => Some(50), 425 => Some(51), 426 => Some(52), 427 => Some(53), 428 => Some(54), 429 => Some(55), 430 => Some(56), 431 => Some(57), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S46>>; 12],
    x: Extra<R<S46>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 12] = [Sym(136), Sym(185), Sym(133), Sym(135), Sym(134), Sym(186), Sym(187), Sym(188), Sym(137), Sym(138), Sym(139), Sym(189)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 185 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 186 => Some(5), 187 => Some(6), 188 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 189 => Some(11), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> R<S46> { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S46>) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
    /// sky sk1 sun ov1 ov2 fc1 fc2 fc3 h1 h2 fm h3 k1 k2 k3 k4 k5 k6 e3 fg fl gf gm gn gl wt b1 b2 bt tr t9 lf l2 lo l3 Rc Rd Rl Wc Wd Wl Ac Ad Al Bc Bd Bl Jc Jl ey no Gg Gp Gw
    d: [JC<Arr<Arr<f64>>>; 54],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S46: [Sym; 54] = [Sym(374), Sym(375), Sym(376), Sym(381), Sym(380), Sym(379), Sym(378), Sym(377), Sym(382), Sym(383), Sym(395), Sym(391), Sym(384), Sym(385), Sym(386), Sym(387), Sym(388), Sym(389), Sym(390), Sym(392), Sym(393), Sym(394), Sym(396), Sym(398), Sym(399), Sym(397), Sym(400), Sym(401), Sym(402), Sym(403), Sym(404), Sym(405), Sym(406), Sym(407), Sym(408), Sym(409), Sym(410), Sym(411), Sym(412), Sym(413), Sym(414), Sym(415), Sym(416), Sym(417), Sym(418), Sym(419), Sym(420), Sym(421), Sym(422), Sym(423), Sym(424), Sym(425), Sym(426), Sym(427)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 374 => Some(0), 375 => Some(1), 376 => Some(2), 381 => Some(3), 380 => Some(4), 379 => Some(5), 378 => Some(6), 377 => Some(7), 382 => Some(8), 383 => Some(9), 395 => Some(10), 391 => Some(11), 384 => Some(12), 385 => Some(13), 386 => Some(14), 387 => Some(15), 388 => Some(16), 389 => Some(17), 390 => Some(18), 392 => Some(19), 393 => Some(20), 394 => Some(21), 396 => Some(22), 398 => Some(23), 399 => Some(24), 397 => Some(25), 400 => Some(26), 401 => Some(27), 402 => Some(28), 403 => Some(29), 404 => Some(30), 405 => Some(31), 406 => Some(32), 407 => Some(33), 408 => Some(34), 409 => Some(35), 410 => Some(36), 411 => Some(37), 412 => Some(38), 413 => Some(39), 414 => Some(40), 415 => Some(41), 416 => Some(42), 417 => Some(43), 418 => Some(44), 419 => Some(45), 420 => Some(46), 421 => Some(47), 422 => Some(48), 423 => Some(49), 424 => Some(50), 425 => Some(51), 426 => Some(52), 427 => Some(53), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
    /// c d l k K n
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 6] = [Sym(101), Sym(102), Sym(110), Sym(109), Sym(77), Sym(112)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 101 => Some(0), 102 => Some(1), 110 => Some(2), 109 => Some(3), 77 => Some(4), 112 => Some(5), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> f64 { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S49 {
    u_: JC<R<S50>>,
    l_: JC<R<S50>>,
    d_: JC<R<S50>>,
    f_: JC<R<S58>>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { u_: Ld::ld(r), l_: Ld::ld(r), d_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S50 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S51 {
    /// c e k n l
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S51: [Sym; 5] = [Sym(101), Sym(103), Sym(109), Sym(112), Sym(110)];
#[inline] fn K_S51_(k: Sym) -> Option<usize> { match k.0 { 101 => Some(0), 103 => Some(1), 109 => Some(2), 112 => Some(3), 110 => Some(4), _ => None } }
impl S51 {
    fn dg(&self, k: Sym) -> f64 { match K_S51_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S51_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S52 {
    s1_: JC<Arr<Sym>>,
    s2_: JC<Arr<Sym>>,
    g0_: JC<Arr<Sym>>,
    g1_: JC<Arr<Sym>>,
    g2_: JC<Arr<Sym>>,
    d_: JC<Arr<Sym>>,
    d2_: JC<Arr<Sym>>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { s1_: Ld::ld(r), s2_: Ld::ld(r), g0_: Ld::ld(r), g1_: Ld::ld(r), g2_: Ld::ld(r), d_: Ld::ld(r), d2_: Ld::ld(r) } } }
pub struct S53 {
    /// R W A B
    d: [JC<R<S49>>; 4],
    x: Extra<R<S49>>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S53: [Sym; 4] = [Sym(84), Sym(89), Sym(67), Sym(68)];
#[inline] fn K_S53_(k: Sym) -> Option<usize> { match k.0 { 84 => Some(0), 89 => Some(1), 67 => Some(2), 68 => Some(3), _ => None } }
impl S53 {
    fn dg(&self, k: Sym) -> R<S49> { match K_S53_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S49>) { match K_S53_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S54 {
    /// c e k n l
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S54: [Sym; 5] = [Sym(101), Sym(103), Sym(109), Sym(112), Sym(110)];
#[inline] fn K_S54_(k: Sym) -> Option<usize> { match k.0 { 101 => Some(0), 103 => Some(1), 109 => Some(2), 112 => Some(3), 110 => Some(4), _ => None } }
impl S54 {
    fn dg(&self, k: Sym) -> f64 { match K_S54_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S54_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S55 {
    /// s g a v y c m w n
    d: [JC<Arr<f64>>; 9],
    x: Extra<Arr<f64>>,
    k_: JC<Arr<[f64; 3]>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S55 { fn ld(r: &mut Rd) -> Self { let _ = &r; S55 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), k_: Ld::ld(r), o_: Ld::ld(r) } } }
static K_S55: [Sym; 9] = [Sym(117), Sym(105), Sym(99), Sym(120), Sym(123), Sym(101), Sym(111), Sym(121), Sym(112)];
#[inline] fn K_S55_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 99 => Some(2), 120 => Some(3), 123 => Some(4), 101 => Some(5), 111 => Some(6), 121 => Some(7), 112 => Some(8), _ => None } }
impl S55 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S55_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S55_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S56 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S55>>>; 12],
    x: Extra<Arr<R<S55>>>,
}
impl Ld for S56 { fn ld(r: &mut Rd) -> Self { let _ = &r; S56 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S56: [Sym; 12] = [Sym(136), Sym(187), Sym(186), Sym(185), Sym(188), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(189), Sym(134)];
#[inline] fn K_S56_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 187 => Some(1), 186 => Some(2), 185 => Some(3), 188 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 189 => Some(10), 134 => Some(11), _ => None } }
impl S56 {
    fn dg(&self, k: Sym) -> Arr<R<S55>> { match K_S56_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S55>>) { match K_S56_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S57 {
}
impl Ld for S57 { fn ld(r: &mut Rd) -> Self { let _ = &r; S57 {  } } }
pub struct S58 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S58 { fn ld(r: &mut Rd) -> Self { let _ = &r; S58 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S59 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S59 { fn ld(r: &mut Rd) -> Self { let _ = &r; S59 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_SUN_5729: Arr<[f64; 2]>,
    g_SC_5730: R<S56>,
    g_PL_5739: Arr<R<S35>>,
    g_WETW_5740: Arr<f64>,
    g_FLOODW_5741: Arr<f64>,
    g_COVW_5742: Arr<f64>,
    g_CAPW_5743: Arr<f64>,
    g_FALLW_5744: Arr<f64>,
    g_LEAFN_5745: Arr<f64>,
    g_RNW_5746: Arr<f64>,
    g_GALW_5748: Arr<f64>,
    g_GYT_5750: Ta<f32>,
    g_NOI_5751: Ta<f32>,
    g_DBC_5752: Ta<u8>,
    g_LEN__5753: Ta<f32>,
    g_OVN_5754: Ta<f32>,
    g_WA_5755: Arr<Ta<f32>>,
    g_WB_5756: Arr<Ta<f32>>,
    g_WL_5757: Ta<f32>,
    g_WR_5758: Ta<f32>,
    g_ready_5759: Cell<bool>,
    g_ROCK_5767: Arr<Arr<f64>>,
    g_BUTL_5768: Arr<Arr<f64>>,
    g_BUTR_5769: Arr<Arr<f64>>,
    g_FLU_5770: Arr<[f64; 4]>,
    g_FLB_5771: Arr<[f64; 4]>,
    g_SH_5778: JC<R<S33>>,
    g_CRN_5779: Arr<R<S34>>,
    g_TUS_5781: Arr<[f64; 3]>,
    g_HEAD_5784: R<S53>,
    g_SPEC_5785: R<S40>,
    g_REST_5787: Arr<f64>,
    g_TG_5788: Ta<f64>,
    g_RMAT_5789: JC<NMap<R<S47>>>,
    g_TX_5790: Cell<f64>,
    g_TF_5791: Cell<f64>,
    g_HOP_5793: Arr<[f64; 8]>,
    g_HK_5794: Ta<f64>,
    g_QP_5796: Arr<Arr<f64>>,
    g_CX_5797: Ta<f64>,
    g_CY_5798: Ta<f64>,
    g_CR_5799: Ta<f64>,
    g_JOEY_5806: R<S52>,
    g_OFF_L_5813: R<S36>,
    g_OFF_R_5814: R<S36>,
    g_MOBS_5817: Arr<Arr<Arr<Sym>>>,
    g_MB_5818: Arr<[f64; 4]>,
    g_GFR_5820: Arr<Arr<Sym>>,
    g_GSW_5821: Arr<Arr<Sym>>,
    g_GTN_5822: Arr<Arr<Sym>>,
    g_GF_5823: Arr<[f64; 2]>,
    g_CUM_5826: Arr<Arr<Sym>>,
    g_OVT_5829: JC<Arr<Arr<Ta<f32>>>>,
    g_OVY_5830: Arr<Ta<f32>>,
    g_GT_5836: Ta<u8>,
    g_KT_5837: Ta<u8>,
    g_MOG_5838: Ta<f32>,
    g_SNT__5839: Ta<f32>,
    g_MOW_5845: Ta<f32>,
    g_SHT_5849: Ta<f32>,
    g_GRX_5853: Ta<f32>,
    g_GRW_5854: Ta<f32>,
    g_ALF_5855: Ta<f32>,
    g_ALB_5856: Ta<f32>,
    g_SNA_5859: Ta<f32>,
    g_SNT_5860: Ta<f32>,
    g_FALLS_5870: Arr<[f64; 5]>,
    g_PUD_5874: Arr<[f64; 3]>,
    g_EAVE_5877: Arr<[f64; 3]>,
    g_ICE_5881: Arr<[f64; 3]>,
    g_LCOL_5883: Arr<Arr<Arr<f64>>>,
    g_STR_5885: Arr<Arr<f64>>,
    g_MWY_5886: Ta<f32>,
    g_SKM_5889: Ta<u8>,
    g_TON_5892: Arr<Arr<Arr<f64>>>,
    g_RBC_5898: Arr<Arr<f64>>,
    g_def_6708: R<S19>,
    g_names_6709: Arr<Sym>,
    g_M_6711: R<S32>,
    g_D_6712: Ta<f32>,
    g_DN_6713: Ta<f32>,
    g_LUT_6717: Ta<f32>,
    g_RIM_6718: Ta<f32>,
    g_SNO_6719: Ta<f32>,
    g_EM_6720: Ta<u8>,
    g_NS_6721: Ta<u8>,
    g_NC_6722: Ta<u8>,
    g_GM_6724: Ta<u8>,
    g_gkey_6725: Cell<f64>,
    g_PK9_6726: Ta<f64>,
    g_PQ9_6727: Ta<f64>,
    g_pkS_6728: JC<R<S8>>,
    g_pkH_6729: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "kangaroovalley";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_IDS_5728: Ld::ld(r), g_SUN_5729: Ld::ld(r), g_SC_5730: Ld::ld(r), g_PL_5739: Ld::ld(r), g_WETW_5740: Ld::ld(r), g_FLOODW_5741: Ld::ld(r), g_COVW_5742: Ld::ld(r), g_CAPW_5743: Ld::ld(r), g_FALLW_5744: Ld::ld(r), g_LEAFN_5745: Ld::ld(r), g_RNW_5746: Ld::ld(r), g_GALW_5748: Ld::ld(r), g_GYT_5750: Ld::ld(r), g_NOI_5751: Ld::ld(r), g_DBC_5752: Ld::ld(r), g_LEN__5753: Ld::ld(r), g_OVN_5754: Ld::ld(r), g_WA_5755: Ld::ld(r), g_WB_5756: Ld::ld(r), g_WL_5757: Ld::ld(r), g_WR_5758: Ld::ld(r), g_ready_5759: Ld::ld(r), g_ROCK_5767: Ld::ld(r), g_BUTL_5768: Ld::ld(r), g_BUTR_5769: Ld::ld(r), g_FLU_5770: Ld::ld(r), g_FLB_5771: Ld::ld(r), g_SH_5778: Ld::ld(r), g_CRN_5779: Ld::ld(r), g_TUS_5781: Ld::ld(r), g_HEAD_5784: Ld::ld(r), g_SPEC_5785: Ld::ld(r), g_REST_5787: Ld::ld(r), g_TG_5788: Ld::ld(r), g_RMAT_5789: Ld::ld(r), g_TX_5790: Ld::ld(r), g_TF_5791: Ld::ld(r), g_HOP_5793: Ld::ld(r), g_HK_5794: Ld::ld(r), g_QP_5796: Ld::ld(r), g_CX_5797: Ld::ld(r), g_CY_5798: Ld::ld(r), g_CR_5799: Ld::ld(r), g_JOEY_5806: Ld::ld(r), g_OFF_L_5813: Ld::ld(r), g_OFF_R_5814: Ld::ld(r), g_MOBS_5817: Ld::ld(r), g_MB_5818: Ld::ld(r), g_GFR_5820: Ld::ld(r), g_GSW_5821: Ld::ld(r), g_GTN_5822: Ld::ld(r), g_GF_5823: Ld::ld(r), g_CUM_5826: Ld::ld(r), g_OVT_5829: Ld::ld(r), g_OVY_5830: Ld::ld(r), g_GT_5836: Ld::ld(r), g_KT_5837: Ld::ld(r), g_MOG_5838: Ld::ld(r), g_SNT__5839: Ld::ld(r), g_MOW_5845: Ld::ld(r), g_SHT_5849: Ld::ld(r), g_GRX_5853: Ld::ld(r), g_GRW_5854: Ld::ld(r), g_ALF_5855: Ld::ld(r), g_ALB_5856: Ld::ld(r), g_SNA_5859: Ld::ld(r), g_SNT_5860: Ld::ld(r), g_FALLS_5870: Ld::ld(r), g_PUD_5874: Ld::ld(r), g_EAVE_5877: Ld::ld(r), g_ICE_5881: Ld::ld(r), g_LCOL_5883: Ld::ld(r), g_STR_5885: Ld::ld(r), g_MWY_5886: Ld::ld(r), g_SKM_5889: Ld::ld(r), g_TON_5892: Ld::ld(r), g_RBC_5898: Ld::ld(r), g_def_6708: Ld::ld(r), g_names_6709: Ld::ld(r), g_M_6711: Ld::ld(r), g_D_6712: Ld::ld(r), g_DN_6713: Ld::ld(r), g_LUT_6717: Ld::ld(r), g_RIM_6718: Ld::ld(r), g_SNO_6719: Ld::ld(r), g_EM_6720: Ld::ld(r), g_NS_6721: Ld::ld(r), g_NC_6722: Ld::ld(r), g_GM_6724: Ld::ld(r), g_gkey_6725: Ld::ld(r), g_PK9_6726: Ld::ld(r), g_PQ9_6727: Ld::ld(r), g_pkS_6728: Ld::ld(r), g_pkH_6729: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1070(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8043: i64 = 0;
        let mut k_3_8044: i64 = 0;
        let mut k_4_8045: i64 = 0;
        let mut i_2_8046: i64 = 0;
        let mut i_3_8047: i64 = 0;
        let mut i_4_8048: i64 = 0;
        let mut p_2_8053: i64 = 0;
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
        i_2_8046 = 0;;
        'l2: while (i_2_8046 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8046 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8046 = i_2_8046 + 1;
        }
        i_3_8047 = 0;;
        'l3: while (i_3_8047 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8047 = i_3_8047 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8048 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8048 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8048 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8048; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8048, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8048, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8043 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8048; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8043) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8044 = (H_3761.geti(i_4_8048) - p_3765);;
                    k_4_8045 = (if (k_3_8044 < (-1)) { 0 } else { (if (k_3_8044 < 0) { 1 } else { (if (k_3_8044 == 0) { 2 } else { (if (k_3_8044 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8053 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8048; let t6 = self.f_sym_594((4096 + (((p_2_8053 * 5) + k_4_8045) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6897: Arr<f64> = <Arr<f64>>::u();
        c_2_6897 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6897.get(0));
        g_341 = self.f_lin_9(c_2_6897.get(1));
        b_342 = self.f_lin_9(c_2_6897.get(2));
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
        let mut l_2_6898: f64 = f64::NAN;
        let mut m_2_6899: f64 = f64::NAN;
        let mut s_2_6900: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6898 = ((l_347 * l_347) * l_347);;
        m_2_6899 = ((m_348 * m_348) * m_348);;
        s_2_6900 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6898) - (3.3077115913 * m_2_6899)) + (0.2309699292 * s_2_6900))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6898) + (2.6097574011 * m_2_6899)) - (0.3413193965 * s_2_6900))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6898) - (0.7034186147 * m_2_6899)) + (1.707614701 * s_2_6900))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { w3_: Cell::new(<[f64; 3]>::u()), dt_: Cell::new(t18), sa_: Cell::new(t41), t_: Cell::new(t17), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), la_: Cell::new(f64::NAN) }) };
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

    fn f_gy_948(&self, x_5919: i64) -> f64 {
        return ((53.4 + (5.6 * self.f_smooth01_150_0(x_5919, 40, 58))) - (0.8 * self.f_smooth01_150_0(x_5919, 86, 110)));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7043: f64 = f64::NAN;
        n_2_7043 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7043 - (i64f(m::floor(n_2_7043)) as f64));
    }

    fn f_h_950(&self, a_5927: i64, b_5928: i64) -> f64 {
        return self.f_hsh_84_0(((((a_5927 as f64) * 1.37) + ((b_5928 as f64) * 7.91)) + 3.0));
    }

    fn f_vn_949(&self, x_5920: f64, y_5921: f64) -> f64 {
        let mut i_5922: i64 = 0;
        let mut j_5923: i64 = 0;
        let mut u_5924: f64 = f64::NAN;
        let mut v_5925: f64 = f64::NAN;
        let mut u_2_9024: f64 = f64::NAN;
        let mut v_2_9025: f64 = f64::NAN;
        i_5922 = i64f(m::floor(x_5920));
        j_5923 = i64f(m::floor(y_5921));
        u_5924 = (x_5920 - (i_5922 as f64));
        v_5925 = (y_5921 - (j_5923 as f64));
        u_2_9024 = ((u_5924 * u_5924) * (3.0 - (2.0 * u_5924)));;
        v_2_9025 = ((v_5925 * v_5925) * (3.0 - (2.0 * v_5925)));;
        return ((((self.f_h_950(i_5922, j_5923) * (1.0 - u_2_9024)) + (self.f_h_950((i_5922 + 1), j_5923) * u_2_9024)) * (1.0 - v_2_9025)) + (((self.f_h_950(i_5922, (j_5923 + 1)) * (1.0 - u_2_9024)) + (self.f_h_950((i_5922 + 1), (j_5923 + 1)) * u_2_9024)) * v_2_9025));
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7043: f64 = f64::NAN;
        n_2_7043 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7043 - (i64f(m::floor(n_2_7043)) as f64));
    }

    fn f_TABLES_952(&self) {
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let l_g_LEN__5753 = self.g_LEN__5753.sl();
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_OVN_5754 = self.g_OVN_5754.sl();
        let mut x_5932: i64 = 0;
        let mut y_5933: i64 = 0;
        let mut i_5934: [f64; 2] = <[f64; 2]>::u();
        let mut P0_5935: NMap<[f64; 2]> = <NMap<[f64; 2]>>::u();
        let mut x_2_9026: i64 = 0;
        let mut y_2_9027: i64 = 0;
        let mut i_2_9028: f64 = f64::NAN;
        let mut i_4_9030: i64 = 0;
        self.g_ready_5759.set(true);;
        P0_5935 = { let t0 = <NMap<[f64; 2]>>::of(); t0.set(36.0, [97.0, 104.0]); t0.set(37.0, [80.0, 99.0]); t0.set(38.0, [58.0, 95.0]); t0.set(39.0, [38.0, 93.0]); t0.set(40.0, [29.0, 92.0]); t0.set(41.0, [23.0, 91.0]); t0.set(42.0, [19.0, 90.0]); t0.set(43.0, [16.0, 89.0]); t0.set(44.0, [14.0, 87.0]); t0.set(45.0, [13.0, 84.0]); t0.set(46.0, [12.0, 79.0]); t0.set(47.0, [9.0, 70.0]); t0.set(48.0, [3.0, 56.0]); t0.set(49.0, [-2.0, 26.0]); t0 };
        x_5932 = (-40);;
        'l1: while (x_5932 < 180) {
            { let t1 = (x_5932 + 40); let t2 = self.f_gy_948(x_5932); l_g_GYT_5750.set(t1, t2); };
            x_5932 = x_5932 + 1;
        }
        y_5933 = 0;;
        'l2: while (y_5933 < 64) {
            { let t3 = y_5933; let t4 = m::pow(self.f_clamp_2_0((1.0 - ((y_5933 as f64) / 53.0)), 0, 1), 1.3); l_g_LEN__5753.set(t3, t4); };
            i_5934 = P0_5935.get((y_5933 as f64));;
            self.g_WA_5755.at(0).set(y_5933, (if i_5934.some() { i_5934[0] } else { ((if (y_5933 < 40) { 100 } else { 40 }) as f64) }));;
            self.g_WB_5756.at(0).set(y_5933, (if i_5934.some() { i_5934[1] } else { self.g_WA_5755.at(0).get(y_5933) }));;
            if ((y_5933 >= 36) && (y_5933 < 52)) {
                i_2_9028 = (((y_5933 - 36) as f64) / 15.0);;
                { let t5 = self.g_WA_5755.get(1); let t6 = y_5933; let t7 = (84.0 - (92.0 * self.f_smooth01_150_1(i_2_9028, 0, 0.4))); t5.set(t6, t7); };
                { let t8 = self.g_WB_5756.get(1); let t9 = y_5933; let t10 = (((108.0 + (4.0 * self.f_smooth01_150_1(i_2_9028, 0, 0.3))) - (60.0 * self.f_smooth01_150_2(i_2_9028, 0.62, 1.15))) + (2.0 * m::sin(((y_5933 as f64) * 1.9)))); t8.set(t9, t10); };
            } else {
                self.g_WA_5755.at(1).set(y_5933, self.g_WA_5755.at(0).get(y_5933));;
                self.g_WB_5756.at(1).set(y_5933, self.g_WA_5755.at(0).get(y_5933));;
            }
            y_5933 = y_5933 + 1;
        }
        y_2_9027 = 0;;
        'l3: while (y_2_9027 < 64) {
            x_2_9026 = 0;;
            'l4: while (x_2_9026 < 128) {
                { let t11 = ((y_2_9027 * 128) + x_2_9026); let t12 = self.f_clamp_2_1(((0.62 * self.f_vn_949(((x_2_9026 as f64) / 7.0), ((y_2_9027 as f64) / 2.6))) + (0.38 * self.f_vn_949((((x_2_9026 as f64) / 2.6) + 9.0), ((y_2_9027 as f64) / 1.6)))), 0.001, 0.999); l_g_NOI_5751.set(t11, t12); };
                x_2_9026 = x_2_9026 + 1;
            }
            y_2_9027 = y_2_9027 + 1;
        }
        i_4_9030 = 0;;
        'l5: while (i_4_9030 < 1024) {
            { let t13 = i_4_9030; let t14 = ((((2.0 * m::sin((((i_4_9030 as f64) * 6.283185307179586) / 128.0))) + (1.5 * m::sin((((((i_4_9030 as f64) * 6.283185307179586) / 1024.0) * 23.0) + 1.0)))) + ((self.f_hsh_84_1((i64f(m::floor(((i_4_9030 as f64) / 5.0))) % 205)) - 0.5) * 1.6)) + ((self.f_hsh_84_1(((i64f(m::floor(((i_4_9030 as f64) / 11.0))) % 94) + 300)) - 0.5) * 2.2)); l_g_OVN_5754.set(t13, t14); };
            i_4_9030 = i_4_9030 + 1;
        }
    }

    fn f_MWAY_1042(&self) {
        let l_g_MWY_5886 = self.g_MWY_5886.sl();
        let mut x_6602: i64 = 0;
        let mut y_6603: i64 = 0;
        let mut d_6604: f64 = f64::NAN;
        let mut q_6605: f64 = f64::NAN;
        y_6603 = 0;;
        'l1: while (y_6603 < 34) {
            x_6602 = 0;;
            'l2: while (x_6602 < 128) {
                d_6604 = ((((x_6602 - 74) as f64) + (((y_6603 - 14) as f64) * 1.9)) / 2.2);;
                q_6605 = m::exp((-(m::sq((d_6604 / 6.4)))));;
                q_6605 = (q_6605 * (0.4 + (0.9 * self.f_vn_949((((x_6602 as f64) / 5.0) + 3.0), ((y_6603 as f64) / 4.0)))));;
                q_6605 = (q_6605 - ((0.5 * m::exp((-(m::sq(((d_6604 - 1.0) / 1.7)))))) * self.f_vn_949((((x_6602 as f64) / 6.0) + 30.0), ((y_6603 as f64) / 5.0))));;
                l_g_MWY_5886.set(((y_6603 * 128) + x_6602), (if (q_6605 > 0.6) { 0.42 } else { (if (q_6605 > 0.42) { 0.28 } else { (if (q_6605 > 0.24) { 0.14 } else { 0.0 }) }) }));;
                x_6602 = x_6602 + 1;
            }
            y_6603 = y_6603 + 1;
        }
    }

    fn f_KINDS_1007(&self, M_6276: &R<S32>) {
        let l_g_GT_5836 = self.g_GT_5836.sl();
        let l_g_GRW_5854 = self.g_GRW_5854.sl();
        let l_g_KT_5837 = self.g_KT_5837.sl();
        let l_g_MOG_5838 = self.g_MOG_5838.sl();
        let l_g_SNT__5839 = self.g_SNT__5839.sl();
        let mut i_6277: f64 = f64::NAN;
        let mut x_6278: i64 = 0;
        let mut y_6279: i64 = 0;
        let mut i_2_9166: i64 = 0;
        Arr::of([M_6276.d[7].get(), M_6276.d[8].get(), M_6276.d[9].get(), M_6276.d[10].get()].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut m_6280: f64 = b0_;         l_g_GT_5836.setif(m_6280, 1);;
        l_g_GRW_5854.setif(m_6280, 1);;
 });
        l_g_GRW_5854.setif(M_6276.d[36].get(), 1);;
        l_g_GRW_5854.setf(M_6276.d[6].get(), 0.6);;
        l_g_GRW_5854.setf(M_6276.d[5].get(), 0.3);;
        i_6277 = M_6276.d[11].get();;
        'l1: while (i_6277 <= M_6276.d[1].get()) {
            l_g_KT_5837.setif(i_6277, 1);;
            i_6277 = i_6277 + 1.0;
        }
        y_6279 = 14;;
        'l2: while (y_6279 < 64) {
            x_6278 = 0;;
            'l3: while (x_6278 < 128) {
                l_g_MOG_5838.set(((y_6279 * 128) + x_6278), ((0.42 * m::exp((-(m::sq(((((x_6278 - 66) as f64) - (((y_6279 - 44) as f64) * 0.5)) / 36.0)))))) + 0.05));;
                x_6278 = x_6278 + 1;
            }
            y_6279 = y_6279 + 1;
        }
        i_2_9166 = 0;;
        'l4: while (i_2_9166 < 1024) {
            l_g_SNT__5839.set(i_2_9166, m::sin((((i_2_9166 as f64) * 6.283185307179586) / 1024.0)));;
            i_2_9166 = i_2_9166 + 1;
        }
    }

    fn f_zs_616_0(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8227: i64 = 0;
        let mut y_2_8228: i64 = 0;
        x_2_8227 = x_4141;;
        y_2_8228 = y_4142;;
        if ((((x_2_8227 < 0) || (y_2_8228 < 0)) || (x_2_8227 >= 128)) || (y_2_8228 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8228 * 136) + x_2_8227) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8229: i64 = 0;
        let mut y_2_8230: i64 = 0;
        x_2_8229 = x_4145;;
        y_2_8230 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8229 + i_4151), (y_2_8230 + j_4150), m_4149);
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
        let mut i_2_8235: i64 = 0;
        let mut i_3_8236: i64 = 0;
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
            i_2_8235 = 0;;
            'l3: while (i_2_8235 < n_4166) {
                a_4169 = p_4161.get(i_2_8235);;
                b_4170 = p_4161.getf((((i_2_8235 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169.get(1) <= ((y_4167 as f64) + 0.5)) != (b_4170.get(1) <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169.get(0) + (((((y_4167 as f64) + 0.5) - a_4169.get(1)) / (b_4170.get(1) - a_4169.get(1))) * (b_4170.get(0) - a_4169.get(0)))));
                }
                i_2_8235 = i_2_8235 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8236 = 0;;
            'l4: while ((i_3_8236 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8236) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8236 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8236 = (i_3_8236 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_zr_617_1(&self, x_4145: f64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8229: i64 = 0;
        let mut y_2_8230: i64 = 0;
        x_2_8229 = i64f(m::round(x_4145));;
        y_2_8230 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8229 + i_4151), (y_2_8230 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8229: i64 = 0;
        let mut y_2_8230: i64 = 0;
        x_2_8229 = x_4145;;
        y_2_8230 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8229 + i_4151), (y_2_8230 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_flute_955(&self, f_5938: [f64; 4], sh_5939: f64, li_5940: f64) {
        let mut y_5941: i64 = 0;
        let mut u_5942: f64 = f64::NAN;
        let mut w_5943: f64 = f64::NAN;
        let mut c_5944: f64 = f64::NAN;
        y_5941 = i64f(m::round(f_5938[1]));;
        'l1: while ((y_5941 as f64) < f_5938[3]) {
            u_5942 = (((y_5941 as f64) - f_5938[1]) / (34.0 - f_5938[1]));;
            w_5943 = (0.7 + (f_5938[2] * u_5942));;
            c_5944 = (f_5938[0] + (0.7 * m::sin((((y_5941 as f64) * 0.5) + f_5938[0]))));;
            self.f_zr_617_1((c_5944 - (w_5943 / 2.0)), y_5941, 1.max(i64f(m::round(w_5943))), 1, sh_5939);
            if (u_5942 > 0.12) {
                self.f_zr_617_2((i64f(m::round((c_5944 - (w_5943 / 2.0)))) + 1.max(i64f(m::round(w_5943)))), y_5941, (if (u_5942 > 0.55) { 2 } else { 1 }), 1, li_5940);
            }
            y_5941 = y_5941 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4145: i64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8229: i64 = 0;
        let mut y_2_8230: i64 = 0;
        x_2_8229 = x_4145;;
        y_2_8230 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_8229 + i_4151), (y_2_8230 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_gum_956(&self, x_5945: i64, y_5946: f64, h_5947: i64, w_5948: i64, M_5949: &R<S32>) {
        self.f_zr_617_3(x_5945, ((y_5946 - (h_5947 as f64)) + 2.0), 1, (h_5947 - 1), M_5949.d[23].get());
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![((x_5945 as f64) - ((w_5948 as f64) * 0.6)), ((y_5946 - (h_5947 as f64)) + 2.4)]), Arr::<f64>::of(vec![((x_5945 as f64) - ((w_5948 as f64) * 0.4)), ((y_5946 - (h_5947 as f64)) - 0.4)]), Arr::<f64>::of(vec![((x_5945 as f64) + 0.6), ((y_5946 - (h_5947 as f64)) - 1.4)]), Arr::<f64>::of(vec![((x_5945 as f64) + ((w_5948 as f64) * 0.6)), (y_5946 - (h_5947 as f64))]), Arr::<f64>::of(vec![((x_5945 as f64) + ((w_5948 as f64) * 0.7)), ((y_5946 - (h_5947 as f64)) + 1.8)]), Arr::<f64>::of(vec![((x_5945 + 1) as f64), ((y_5946 - (h_5947 as f64)) + 2.8)])]), M_5949.d[15].get());
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_near_963(&self, x_5962: f64) -> f64 {
        return (((50.6 + (0.5 * m::sin((x_5962 * 0.14)))) + (1.8 * self.f_smooth01_150_3(x_5962, 34, 56))) - (1.6 * self.f_smooth01_150_3(x_5962, 80, 110)));
    }

    fn f_pI_615_0(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_zl_621_0(&self, x0_4174: i64, y0_4175: i64, x1_4176: f64, y1_4177: i64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: i64 = 0;
        th_2_8241 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - (x0_4174 as f64))), ((y1_4177 - y0_4175).abs() as f64)))));
        o_4181 = (((th_2_8241 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + (((x1_4176 - (x0_4174 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_1(&self, x0_4174: f64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: i64 = 0;
        th_2_8241 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs(((x1_4176 as f64) - x0_4174)), ((y1_4177 - y0_4175).abs() as f64)))));
        o_4181 = (((th_2_8241 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + ((((x1_4176 as f64) - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_2(&self, x0_4174: i64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: i64 = 0;
        th_2_8241 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = (((th_2_8241 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_sheet__965(&self, fn_5971: &FnV<dyn Fn(&W) -> f64 + '_>) -> Ta<i16> {
        let mut K_5972: Ta<u8> = <Ta<u8>>::u();
        let mut buf_5973: Ta<u8> = <Ta<u8>>::u();
        let mut rows_5974: Arr<f64> = <Arr<f64>>::u();
        let mut x_5975: i64 = 0;
        let mut y_5976: i64 = 0;
        let mut m_5977: i64 = 0;
        let mut s_5978: i64 = 0;
        K_5972 = self.g_B_4029.get();
        buf_5973 = Ta::<u8>::new(((136 * 72) as f64));
        rows_5974 = Arr::<f64>::of(vec![]);
        self.g_B_4029.set(buf_5973.clone());;
        let _ = (fn_5971.f())(self);
        self.g_B_4029.set(K_5972.clone());;
        y_5976 = 0;;
        'l1: while (y_5976 < 64) {
            x_5975 = 0;;
            'l2: while (x_5975 < 128) {
                m_5977 = buf_5973.getif(self.f_pI_615_1((x_5975 as f64), (y_5976 as f64)));;
                s_5978 = x_5975;;
                'l3: while ((x_5975 < 128) && (buf_5973.getif(self.f_pI_615_1((x_5975 as f64), (y_5976 as f64))) == m_5977)) {
                    x_5975 = x_5975 + 1;
                }
                if (m_5977 != 0) {
                    let _ = { let t0 = rows_5974.clone(); t0.push((y_5976 as f64)); t0.push((s_5978 as f64)); t0.push((x_5975 as f64)); t0.push((m_5977 as f64)); t0.len() };
                }
            }
            y_5976 = y_5976 + 1;
        }
        return Ta::<i16>::from(&rows_5974);
    }

    fn f_leaf_964(&self, x_5963: f64, y_5964: f64, a_5965: f64, l_5966: f64, w_5967: f64, m_5968: f64) {
        let mut c_5969: f64 = f64::NAN;
        let mut s_5970: f64 = f64::NAN;
        c_5969 = m::cos(a_5965);
        s_5970 = m::sin(a_5965);
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![x_5963, y_5964]), Arr::<f64>::of(vec![((x_5963 + ((c_5969 * l_5966) * 0.4)) - (s_5970 * w_5967)), ((y_5964 + ((s_5970 * l_5966) * 0.4)) + (c_5969 * w_5967))]), Arr::<f64>::of(vec![(x_5963 + (c_5969 * l_5966)), (y_5964 + (s_5970 * l_5966))]), Arr::<f64>::of(vec![((x_5963 + ((c_5969 * l_5966) * 0.4)) + (s_5970 * w_5967)), ((y_5964 + ((s_5970 * l_5966) * 0.4)) - (c_5969 * w_5967))])]), m_5968);
    }

    fn f_zl_621_3(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: i64 = 0;
        th_2_8241 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = (((th_2_8241 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_SHEETS_967(&self, M_5989: &R<S32>) {
        self.g_SH_5778.set(R::new(S33 { tr_: JC::new(<Ta<i16>>::u()), lf_: JC::new(<Ta<i16>>::u()), cu_: JC::new(<Arr<Ta<i16>>>::u()) }));;
        { let t0 = self.g_SH_5778.get(); let t1 = self.f_sheet__965(&{ let M_5989 = M_5989.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          let mut y_5990: i64 = 0;
        let mut x_5991: f64 = f64::NAN;
        let mut f_5992: f64 = f64::NAN;
        let mut y_2_9051: i64 = 0;
        let mut x_3_9053: f64 = f64::NAN;
        let mut f_3_9055: f64 = f64::NAN;
        y_5990 = 26;;
        'l1: while (y_5990 < 58) {
            x_5991 = (110.6 + (1.3 * m::sin((((y_5990 - 22) as f64) * 0.09))));;
            f_5992 = (if (y_5990 > 51) { (((y_5990 - 51) as f64) * 0.36) } else { 0.0 });;
            w_.f_zr_617_2(i64f(m::round(((x_5991 - 1.8) - f_5992))), y_5990, i64f(m::round((4.0 + (2.0 * f_5992)))), 1, M_5989.d[4].get());
            w_.f_zr_617_2(i64f(m::round(((x_5991 + 1.6) + (f_5992 * 0.6)))), y_5990, 1, 1, M_5989.d[38].get());
            if (((y_5990 % 11) > 6) && (y_5990 < 50)) {
                w_.f_zr_617_2(i64f(m::round((x_5991 - 0.4))), y_5990, 1, 1, M_5989.d[38].get());
            }
            y_5990 = y_5990 + 1;
        }
        w_.f_zl_621_0(110, 27, 104.5, 19, M_5989.d[4].get(), 3);
        w_.f_zl_621_1(104.5, 19, 98, 11, M_5989.d[4].get(), 2);
        w_.f_zl_621_2(103, 17, 105, 11, M_5989.d[4].get(), 1);
        w_.f_zl_621_2(111, 27, 115, 18, M_5989.d[4].get(), 3);
        w_.f_zl_621_2(115, 18, 117, 8, M_5989.d[4].get(), 2);
        w_.f_zl_621_2(116, 17, 122, 15, M_5989.d[4].get(), 1);
        w_.f_zl_621_2(114, 13, 110, 8, M_5989.d[4].get(), 1);
        y_2_9051 = 17;;
        'l2: while (y_2_9051 < 56) {
            x_3_9053 = (124.0 - (0.7 * m::sin(((y_2_9051 as f64) * 0.1))));;
            f_3_9055 = (if (y_2_9051 > 50) { (((y_2_9051 - 50) as f64) * 0.24) } else { 0.0 });;
            w_.f_zr_617_2(i64f(m::round((x_3_9053 - f_3_9055))), y_2_9051, i64f(m::round((2.0 + (f_3_9055 * 1.4)))), 1, M_5989.d[4].get());
            if (y_2_9051 > 20) {
                w_.f_zr_617_2(i64f(m::round(((x_3_9053 + 1.0) + (f_3_9055 * 0.4)))), y_2_9051, 1, 1, M_5989.d[38].get());
            }
            y_2_9051 = y_2_9051 + 1;
        }
        f64::NAN
 } }); FnV::of(r_) }); t0.tr_.set(t1); };
        { let t2 = self.g_SH_5778.get(); let t3 = self.f_sheet__965(&{ let M_5989 = M_5989.clone(); let r_: std::rc::Rc<dyn Fn(&W) -> f64> = std::rc::Rc::new(move |w_: &W| -> f64 { {          w_.g_CRN_5779.clone().for_each(|b0_: R<S34>, b1_: i64| { let mut c_5993: R<S34> = b0_;         w_.f_zp_619(&c_5993.p_.get(), M_5989.d[21].get());
        c_5993.h_.get().for_each(|b0_: [f64; 4], b1_: i64| { let mut q_5994: [f64; 4] = b0_;         w_.f_leaf_964(q_5994[0], (q_5994[1] - 1.0), q_5994[2], (q_5994[3] + 1.0), 1.2, M_5989.d[21].get());
 });
        c_5993.t_.get().for_each(|b0_: [f64; 4], b1_: i64| { let mut q_5995: [f64; 4] = b0_;         w_.f_zl_621_3(q_5995[0], q_5995[1], q_5995[2], q_5995[3], M_5989.d[20].get(), 2);
 });
 });
        f64::NAN
 } }); FnV::of(r_) }); t2.lf_.set(t3); };
    }

    fn f_BUILD_957(&self, M_5950: &R<S32>) {
        let l_g_DBC_5752 = self.g_DBC_5752.sl();
        let mut x_5951: i64 = 0;
        let mut y_5952: i64 = 0;
        let mut i_5953: i64 = 0;
        let mut q_5954: f64 = f64::NAN;
        let mut m_5955: i64 = 0;
        let mut x_2_9034: i64 = 0;
        let mut x_3_9035: i64 = 0;
        let mut y_2_9036: i64 = 0;
        let mut m_2_9039: f64 = f64::NAN;
        self.f_zr_617_0(0, 0, 128, 64.0, M_5950.d[37].get());
        self.f_zh_622(953, M_5950.d[13].get(), 46.0);
        self.f_zh_622(954, M_5950.d[14].get(), 46.0);
        self.f_zp_619(&self.g_ROCK_5767, M_5950.d[11].get());
        self.g_FLU_5770.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut f_5957: [f64; 4] = b0_;         self.f_flute_955(f_5957, M_5950.d[2].get(), M_5950.d[0].get());
 });
        self.f_zp_619(&self.g_BUTL_5768, M_5950.d[12].get());
        self.f_zp_619(&self.g_BUTR_5769, M_5950.d[12].get());
        self.g_FLB_5771.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut f_5958: [f64; 4] = b0_;         self.f_flute_955(f_5958, M_5950.d[3].get(), M_5950.d[1].get());
 });
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![8.0, 37.0]), Arr::<f64>::of(vec![18.0, 34.6]), Arr::<f64>::of(vec![26.0, 33.4]), Arr::<f64>::of(vec![36.0, 34.0]), Arr::<f64>::of(vec![46.0, 33.0]), Arr::<f64>::of(vec![58.0, 34.0]), Arr::<f64>::of(vec![70.0, 33.2]), Arr::<f64>::of(vec![82.0, 33.8]), Arr::<f64>::of(vec![94.0, 33.0]), Arr::<f64>::of(vec![106.0, 34.2]), Arr::<f64>::of(vec![118.0, 37.0])]), M_5950.d[5].get());
        self.f_zh_622(960, M_5950.d[6].get(), 46.0);
        self.f_gum_956(9, 37.0, 6, 6, &M_5950);
        self.f_gum_956(16, 36.6, 4, 4, &M_5950);
        self.f_gum_956(52, 36.4, 4, 4, &M_5950);
        self.f_gum_956(58, 36.6, 5, 5, &M_5950);
        self.f_gum_956(73, 36.4, 4, 4, &M_5950);
        self.f_gum_956(102, 36.6, 5, 5, &M_5950);
        self.f_zh_622(961, M_5950.d[7].get(), f64::NAN);
        self.f_zh_622(962, M_5950.d[8].get(), f64::NAN);
        self.f_zh_622(963, M_5950.d[9].get(), f64::NAN);
        x_5951 = 0;;
        'l1: while (x_5951 < 128) {
            self.f_zs_616_0(x_5951, i64f(m::round(self.f_near_963((x_5951 as f64)))), M_5950.d[10].get());
            x_5951 = x_5951 + 1;
        }
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![0.0, 43.0]), Arr::<f64>::of(vec![3.0, 42.0]), Arr::<f64>::of(vec![6.4, 43.0]), Arr::<f64>::of(vec![8.6, 46.0]), Arr::<f64>::of(vec![10.4, 49.6]), Arr::<f64>::of(vec![11.0, 53.4]), Arr::<f64>::of(vec![0.0, 54.4])]), M_5950.d[16].get());
        y_5952 = 42;;
        'l2: while (y_5952 < 55) {
            x_2_9034 = 0;;
            'l3: while (x_2_9034 < 12) {
                if (((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_9034, y_5952)) as f64) == M_5950.d[16].get()) && (((((x_2_9034 as f64) + (((y_5952 - 43) as f64) * 0.35)) > 9.6) && (y_5952 > 44)) || ((y_5952 == 47) && (x_2_9034 < 6)))) {
                    self.f_zs_616_0(x_2_9034, y_5952, M_5950.d[17].get());
                }
                x_2_9034 = x_2_9034 + 1;
            }
            y_5952 = y_5952 + 1;
        }
        if !self.g_SH_5778.get().some() {
            self.f_SHEETS_967(&M_5950);
        }
        x_3_9035 = 0;;
        'l4: while (x_3_9035 < 128) {
            q_5954 = -1.0;;
            i_5953 = 0;;
            y_2_9036 = 0;;
            'l5: while (y_2_9036 < 64) {
                m_5955 = self.g_B_4029.r().geti(self.f_pI_615_0(x_3_9035, y_2_9036));;
                m_2_9039 = (if ((((((m_5955 as f64) == M_5950.d[2].get()) || ((m_5955 as f64) == M_5950.d[0].get())) || ((m_5955 as f64) == M_5950.d[12].get())) || ((m_5955 as f64) == M_5950.d[3].get())) || ((m_5955 as f64) == M_5950.d[1].get())) { M_5950.d[11].get() } else { (if (((m_5955 as f64) == M_5950.d[15].get()) || ((m_5955 as f64) == M_5950.d[23].get())) { M_5950.d[5].get() } else { (m_5955 as f64) }) });;
                if (m_2_9039 != q_5954) {
                    q_5954 = m_2_9039;;
                    i_5953 = 0;;
                }
                l_g_DBC_5752.seti(((y_2_9036 * 128) + x_3_9035), 60.min({ let o_ = i_5953; i_5953 = o_ + 1; o_ }));;
                y_2_9036 = y_2_9036 + 1;
            }
            x_3_9035 = x_3_9035 + 1;
        }
    }

    fn f_anon_997(&self, l6__6218: &Arr<[f64; 4]>) -> Arr<f64> {
        let mut o6__6219: Arr<f64> = <Arr<f64>>::u();
        let mut i6__6220: i64 = 0;
        let mut j6__6221: i64 = 0;
        o6__6219 = Arr::<f64>::of(vec![]);
        i6__6220 = 0;;
        'l1: while (i6__6220 < l6__6218.len()) {
            j6__6221 = 0;;
            'l2: while (j6__6221 < 4) {
                let _ = o6__6219.push(vg(&l6__6218.at(i6__6220), j6__6221));
                j6__6221 = j6__6221 + 1;
            }
            i6__6220 = i6__6220 + 1;
        }
        return o6__6219.clone();
    }

    fn f_anon_995(&self, l3__6212: &Arr<Arr<f64>>) -> Arr<f64> {
        let mut o3__6213: Arr<f64> = <Arr<f64>>::u();
        let mut i3__6214: i64 = 0;
        let mut j3__6215: i64 = 0;
        o3__6213 = Arr::<f64>::of(vec![]);
        i3__6214 = 0;;
        'l1: while (i3__6214 < l3__6212.len()) {
            j3__6215 = 0;;
            'l2: while (j3__6215 < l3__6212.at(i3__6214).len()) {
                let _ = o3__6213.push(l3__6212.at(i3__6214).get(j3__6215));
                j3__6215 = j3__6215 + 1;
            }
            i3__6214 = i3__6214 + 1;
        }
        return o3__6213.clone();
    }

    fn f_runs_994(&self, R_6208: &Arr<Sym>, X_6209: i64, Y_6210: i64, T_6211: [f64; 3]) -> Ta<i16> {
        return Ta::<i16>::from(&(self.f_anon_995(&R_6208.clone().map(|b0_: Sym, b1_: i64| -> Arr<f64> { let mut r_6216: Sym = b0_; let mut y_6217: i64 = b1_;         return self.f_anon_997(&(self.st.split(r_6216, Sym(34))).map(|b0_: Sym, b1_: i64| -> [f64; 4] { let mut q_6222: Sym = b0_;         let mut q_2_9137: Arr<f64> = <Arr<f64>>::u();
        q_2_9137 = (self.st.split_re(q_6222, "[:*]")).map(|b0_: Sym, b1_: i64| -> f64 { let mut v__6223: Sym = b0_;         return self.st.to_num(v__6223);
 });;
        return [((y_6217 + Y_6210) as f64), (q_2_9137.get(0) + (X_6209 as f64)), ((q_2_9137.get(0) + q_2_9137.get(2)) + (X_6209 as f64)), vgf(&T_6211, q_2_9137.get(1))];
 }));
 }))));
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_OVE_1001(&self, i_6235: i64, x_6236: i64, q_6237: i64) -> f64 {
        let mut u_6238: f64 = f64::NAN;
        u_6238 = (((x_6236 - 64) as f64) / 64.0);
        'l1: {
            let t0 = i_6235;
            let t1 = if (t0 as f64) == 1.0 { 0 } else if (t0 as f64) == 2.0 { 1 } else if (t0 as f64) == 3.0 { 2 } else if (t0 as f64) == 4.0 { 3 } else if (t0 as f64) == 8.0 { 4 } else if (t0 as f64) == 9.0 { 5 } else if (t0 as f64) == 10.0 { 6 } else { 7 };
            if t1 <= 0 {
                return (if (q_6237 != 0) { (18.5 + (2.4 * m::sin(((u_6238 * 2.6) + 0.6)))) } else { ((8.5 - (3.0 * u_6238)) + (1.4 * m::sin((u_6238 * 5.0)))) });
            }
            if t1 <= 1 {
                return (if (q_6237 != 0) { (23.0 - (3.4 * u_6238)) } else { (12.5 + (5.0 * m::sin(((u_6238 * 2.0) + 2.6)))) });
            }
            if t1 <= 2 {
                return (if (q_6237 != 0) { (14.0 + (4.0 * m::sin(((u_6238 * 2.4) + 1.0)))) } else { (4.0 + (3.0 * m::sin((u_6238 * 3.1)))) });
            }
            if t1 <= 3 {
                return (if (q_6237 != 0) { ((((27.5 - (4.4 * self.f_smooth01_150_4(u_6238, (-0.2), 0))) + (7.0 * self.f_smooth01_150_2(u_6238, 0.3, 0.75))) + (0.9 * m::sin((u_6238 * 31.0)))) + (0.6 * m::sin((u_6238 * 53.0)))) } else { (((21.0 - (13.0 * self.f_smooth01_150_2(u_6238, (-0.5), 0.2))) + (16.0 * self.f_smooth01_150_4(u_6238, 0.4, 1))) + (1.2 * m::sin(((u_6238 * 17.0) + 1.0)))) });
            }
            if t1 <= 4 {
                return (if (q_6237 != 0) { ((28.0 - (1.6 * u_6238)) + (0.8 * m::sin((u_6238 * 9.0)))) } else { (18.0 + (5.0 * m::sin(((u_6238 * 3.2) + 0.7)))) });
            }
            if t1 <= 5 {
                return (((((if (q_6237 != 0) { 7 } else { 0 }) + 23) as f64) - (26.0 * self.f_smooth01_150_2(u_6238, (-0.62), 0.42))) + (if (q_6237 != 0) { (3.0 * self.f_smooth01_150_4(u_6238, 0.2, 1)) } else { 0.0 }));
            }
            if t1 <= 6 {
                return (if (q_6237 != 0) { (24.5 + (2.4 * m::sin(((u_6238 * 2.7) + 2.0)))) } else { (12.0 - (7.0 * m::sin(((u_6238 * 2.1) + 0.3)))) });
            }
        }
        return -14.0;
    }

    fn f_anon_1057(&self, M_6799: &R<S32>) {
        let mut i_6800: i64 = 0;
        let mut x_6801: i64 = 0;
        let mut h_6802: bool = false;
        if !self.g_ready_5759.get() {
            self.f_TABLES_952();
            self.f_MWAY_1042();
            self.f_KINDS_1007(&M_6799);
        }
        self.f_BUILD_957(&M_6799);
        if !self.g_OVT_5829.get().some() {
            { let t0 = self.g_SH_5778.get(); let t1 = self.g_CUM_5826.clone().map(|b0_: Arr<Sym>, b1_: i64| -> Ta<i16> { let mut c_6803: Arr<Sym> = b0_;         return self.f_runs_994(&c_6803, 0, 0, [M_6799.d[39].get(), M_6799.d[40].get(), M_6799.d[41].get()]);
 }); t0.cu_.set(t1); };
            self.g_OVT_5829.set(Arr::<Arr<Ta<f32>>>::of(vec![]));;
            i_6800 = 0;;
            'l1: while (i_6800 < 12) {
                h_6802 = (self.f_OVE_1001(i_6800, 60, 0) == -14.0);;
                let _ = self.g_OVT_5829.r().push((if h_6802 { <Arr<Ta<f32>>>::u() } else { Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(128.0), Ta::<f32>::new(128.0)]) }));
                if !h_6802 {
                    x_6801 = 0;;
                    'l2: while (x_6801 < 128) {
                        { let t2 = (self.g_OVT_5829.r().at(i_6800).get(0)); let t3 = x_6801; let t4 = self.f_OVE_1001(i_6800, x_6801, 0); t2.set(t3, t4); };
                        { let t5 = (self.g_OVT_5829.r().at(i_6800).get(1)); let t6 = x_6801; let t7 = self.f_OVE_1001(i_6800, x_6801, 1); t5.set(t6, t7); };
                        x_6801 = x_6801 + 1;
                    }
                }
                i_6800 = i_6800 + 1;
            }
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

    fn f_make_595(&self, c_3777: &R<S38>) -> R<S24> {
        let mut f_3778: R<S24> = <R<S24>>::u();
        f_3778 = R::new(S24 { t_: Cell::new((-(1e-9))), on_: Cell::new(0.0), flash_: Cell::new(1e-9), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), kind_: Cell::new(-1.0), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), nb_: Cell::new(0.0), tb_: Cell::new(2.6), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), m_: JC::new(<R<S39>>::u()), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), row_: Cell::new(0.0), fresh_: Cell::new(1.0), sl_: Cell::new(1e-9), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), X_: Cell::new(1e-9), bs_: Cell::new(0.0), last_: Cell::new(0.5), px_: Cell::new(64.01), py_: Cell::new(12.01), fx_: Cell::new(64.01), pn_: Cell::new(0.0), bx_: Cell::new(64.0), fy_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), by_: Cell::new(30.0), pt_: Cell::new(0.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), c_: JC::new(Ta::<f64>::new(33.0)), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(141)) { 1.0 } else { (if (c_3777.size_.get() == Sym(143)) { 0.66 } else { (if (c_3777.size_.get() == Sym(144)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_POSE_985(&self, a_6145: &R<S37>, S_6146: &R<S8>) {
        let mut t_6147: f64 = f64::NAN;
        let mut s_6148: f64 = f64::NAN;
        let mut w_6149: f64 = f64::NAN;
        let mut q_6150: f64 = f64::NAN;
        let mut i_6151: i64 = 0;
        let mut V_6152: Ta<f64> = <Ta<f64>>::u();
        let mut act_6153: Sym = Sym(0);
        let mut q_3_9104: f64 = f64::NAN;
        let mut q_4_9105: f64 = f64::NAN;
        t_6147 = a_6145.t_.get();
        s_6148 = m::sin(((t_6147 * 0.9) + a_6145.ph_.get()));
        V_6152 = self.g_TG_5788.clone();
        act_6153 = (if (a_6145.md_.get() == 3.0) { a_6145.pl_.r()._1_.get() } else { (if (a_6145.md_.get() == 1.0) { Sym(146) } else { Sym(147) }) });
        i_6151 = 0;;
        'l1: while (i_6151 < 14) {
            V_6152.set(i_6151, self.g_REST_5787.get(i_6151));;
            i_6151 = i_6151 + 1;
        }
        {  let t0 = V_6152.get(1); let t1 = (t0 + (0.02 * s_6148)); V_6152.set(1, t1);  };
        V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 1.3) + a_6145.ph_.get())) > 0.8) { 0.7 } else { 1.0 }));;
        a_6145.dn_.set(0.0);;
        'l2: {
            let t2 = act_6153;
            let t3 = if t2 == Sym(147) { 0 } else if t2 == Sym(148) { 1 } else if t2 == Sym(146) { 2 } else if t2 == Sym(149) { 3 } else if t2 == Sym(150) { 4 } else if t2 == Sym(151) { 5 } else if t2 == Sym(152) { 6 } else if t2 == Sym(153) { 7 } else if t2 == Sym(145) { 8 } else if t2 == Sym(154) { 9 } else if t2 == Sym(155) { 10 } else if t2 == Sym(156) { 11 } else if t2 == Sym(157) { 12 } else if t2 == Sym(158) { 13 } else { 14 };
            if t3 <= 0 {
            }
            if t3 <= 1 {
                V_6152.set(1, 0.5);;
                V_6152.set(2, 6.8);;
                V_6152.set(3, 0.95);;
                V_6152.set(6, 0.6);;
                break 'l2;
            }
            if t3 <= 2 {
                V_6152.set(1, 0.55);;
                break 'l2;
            }
            if t3 <= 3 {
                if (S_6146.J_.r().st_.get() > 1.0) {
                    V_6152.set(3, 0.3);;
                    V_6152.seti(4, 1);;
                    V_6152.set(1, 0.36);;
                }
                break 'l2;
            }
            if t3 <= 4 {
                V_6152.set(3, 1.15);;
                q_6150 = ((t_6147 + (a_6145.ph_.get() * 2.0)) % 9.0);;
                V_6152.set(1, 0.42);;
                if (q_6150 > 6.0) {
                    V_6152.set(3, 0.6);;
                    V_6152.set(1, 0.28);;
                }
                V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 1.9) + a_6145.ph_.get())) > 0.2) { 1.0 } else { 0.62 }));;
                break 'l2;
            }
            if t3 <= 5 {
                V_6152.set(1, 0.44);;
                V_6152.set(3, 1.2);;
                V_6152.seti(4, (-1));;
                break 'l2;
            }
            if t3 <= 6 {
                q_3_9104 = ((t_6147 + (a_6145.ph_.get() * 1.3)) % 13.0);;
                if ((q_3_9104 < 10.6) || (a_6145.cq_.get() >= 0.0)) {
                    a_6145.dn_.set(1.0);;
                    V_6152.set(1, (if (a_6145.id_.get() == Sym(84)) { (-0.06) } else { (-0.2) }));;
                    V_6152.set(2, (if (a_6145.id_.get() == Sym(84)) { 8.0 } else { 7.6 }));;
                    V_6152.set(3, ((if (a_6145.id_.get() == Sym(84)) { (-0.6) } else { (-0.5) }) + (0.09 * m::sin((t_6147 * 4.0)))));;
                    V_6152.seti(4, 1);;
                    V_6152.set(7, (1.8 - a_6145.ch_.get()));;
                    V_6152.seti(8, 6);;
                    V_6152.set(9, (3.0 - a_6145.ch_.get()));;
                    V_6152.seti(10, 6);;
                    V_6152.seti(13, 1);;
                    V_6152.set(11, 0.02);;
                    V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 1.7) + a_6145.ph_.get())) > 0.7) { 0.6 } else { 0.95 }));;
                    V_6152.set(12, a_6145.cf_.get());;
                } else {
                    V_6152.set(1, 0.34);;
                    V_6152.set(3, 0.9);;
                }
                break 'l2;
            }
            if t3 <= 7 {
                V_6152.seti(0, 1);;
                V_6152.set(3, (1.1 + (0.04 * s_6148)));;
                V_6152.seti(7, 3);;
                V_6152.seti(8, 3);;
                V_6152.set(9, 4.4);;
                V_6152.seti(10, 3);;
                V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 1.5) + a_6145.ph_.get())) > 0.5) { 0.6 } else { 1.0 }));;
                break 'l2;
            }
            if t3 <= 8 {
                V_6152.seti(0, 1);;
                V_6152.set(1, 0.05);;
                V_6152.set(3, (0.3 + (0.07 * s_6148)));;
                V_6152.seti(4, 0);;
                V_6152.seti(7, 3);;
                V_6152.set(8, 2.4);;
                V_6152.set(9, 4.6);;
                V_6152.set(10, 2.4);;
                V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 0.7) + a_6145.ph_.get())) > 0.85) { 0.95 } else { 0.5 }));;
                break 'l2;
            }
            if t3 <= 9 {
                V_6152.set(1, 0.42);;
                V_6152.seti(2, 6);;
                V_6152.set(3, (0.6 + (0.05 * s_6148)));;
                V_6152.set(6, (if (m::sin(((S_6146.T_.get() * 1.1) + a_6145.ph_.get())) > 0.7) { 0.6 } else { 0.2 }));;
                V_6152.seti(7, 2);;
                V_6152.set(8, 3.6);;
                V_6152.set(9, 2.8);;
                V_6152.set(10, 3.4);;
                break 'l2;
            }
            if t3 <= 10 {
                V_6152.set(1, 0.4);;
                V_6152.set(2, 6.4);;
                V_6152.set(3, (0.5 + (0.05 * m::sin((t_6147 * 2.3)))));;
                V_6152.set(6, 0.05);;
                break 'l2;
            }
            if t3 <= 11 {
                q_4_9105 = ((t_6147 + 2.0) % 5.4);;
                w_6149 = (self.f_smooth01_150_4(q_4_9105, 1.6, 2) * (1.0 - self.f_smooth01_150_2(q_4_9105, 3.2, 3.7)));;
                V_6152.set(1, (0.5 + ((0.08 * w_6149) * m::sin((t_6147 * 13.0)))));;
                V_6152.set(3, (0.9 + ((0.35 * w_6149) * m::sin(((t_6147 * 13.0) + 1.0)))));;
                V_6152.set(6, (0.45 + ((0.45 * w_6149) * m::sin(((t_6147 * 13.0) + 2.0)))));;
                V_6152.set(2, 6.6);;
                break 'l2;
            }
            if t3 <= 12 {
                V_6152.set(1, 0.5);;
                V_6152.set(2, 6.8);;
                V_6152.set(3, 0.95);;
                if (a_6145.slp_.get() > 0.01) {
                    V_6152.set(1, (0.5 + (0.3 * a_6145.slp_.get())));;
                    V_6152.set(2, (6.8 - (4.0 * a_6145.slp_.get())));;
                    V_6152.set(12, (6.0 * a_6145.slp_.get()));;
                    V_6152.seti(7, 4);;
                    V_6152.seti(8, (-1));;
                    V_6152.seti(9, 5);;
                    V_6152.seti(10, 0);;
                    V_6152.seti(6, 0);;
                }
                break 'l2;
            }
            if t3 <= 13 {
                V_6152.set(1, 0.55);;
                V_6152.seti(2, 7);;
                V_6152.seti(3, 1);;
                V_6152.set(6, 0.9);;
                break 'l2;
            }
        }
        if (((S_6146.fl_.get() > 0.2) && (S_6146.lit_.get() > 0.5)) && (act_6153 != Sym(145))) {
            V_6152.seti(6, 1);;
        }
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_anon_1059(&self, S_6804: &R<S8>) {
        let l_g_TG_5788 = self.g_TG_5788.sl();
        let mut k_6805: R<S12> = <R<S12>>::u();
        let mut h_6806: i64 = 0;
        let mut w_6807: f64 = f64::NAN;
        let mut i_6808: i64 = 0;
        let mut p_6809: R<S35> = <R<S35>>::u();
        let mut r_6810: f64 = f64::NAN;
        let mut q_6811: R<S36> = <R<S36>>::u();
        let mut r_2_9450: i64 = 0;
        let mut i_2_9452: i64 = 0;
        let mut i_3_9453: i64 = 0;
        let mut i_4_9454: i64 = 0;
        k_6805 = S_6804.k0_.get();
        h_6806 = (if (k_6805.el_.get() < (-0.08)) { 2 } else { (if (k_6805.el_.get() < 0.42) { 1 } else { 0 }) });
        w_6807 = S_6804.wi_.get();
        {  let t0 = {  let t1 = (h_6806 as f64); S_6804.nh_.set(t1); t1 }; S_6804.H_.set(t0); };
        S_6804.nt_.set((1.0 + 1e-7));;
        S_6804.sh_.set((w_6807 + ((12 * h_6806) as f64)));;
        p_6809 = self.g_PL_5739.getf(S_6804.sh_.get());;
        S_6804.bg_.set(1000000000.0);;
        S_6804.A_.set(R::new(S22 { d: [JC::new(<R<S37>>::u())], x: Default::default() }));;
        S_6804.J_.set(R::new(S29 { st_: Cell::new(1.0), t_: Cell::new((2.0 + 1e-7)), u_: Cell::new(1e-7), x_: Cell::new(1e-7), x0_: Cell::new(1e-7), x1_: Cell::new(1e-7), h_: Cell::new((-1.0 - 1e-7)), g_: Cell::new(1e-7), n_: Cell::new(0.0), D_: Cell::new(1.0), w_: Cell::new(1e-7) }));;
        {  let t2 = {  let t3 = 1e-7; S_6804.lit_.set(t3); t3 }; S_6804.fl_.set(t2); };
        {  let t4 = self.f_make_595(&R::new(S38 { id_: Cell::new(Sym(140)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(36.0), top_: Cell::new(1.0), base_: Cell::new(23.0), ground_: Cell::new(31.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(6.0), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(142)), free_: Cell::new([2.0, 98.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(141)) })); S_6804.stf_.set(t4); };
        self.g_IDS_5728.clone().for_each(|b0_: Sym, b1_: i64| { let mut id_6812: Sym = b0_; let mut i_6813: i64 = b1_;         let mut f_6814: f64 = f64::NAN;
        let mut a_6815: R<S37> = <R<S37>>::u();
        q_6811 = p_6809.dg(id_6812);;
        r_6810 = (if q_6811.clone().some() { q_6811._0_.get() } else { ((if ((i32i(i_6813) & i32i(1)) != 0) { (-30) } else { 160 }) as f64) });;
        if (q_6811.clone().some() && q_6811._5_.get().some()) {
            r_6810 = (q_6811._5_.get()[0] + (0.4 * (q_6811._5_.get()[1] - q_6811._5_.get()[0])));;
        }
        f_6814 = (if q_6811.clone().some() { q_6811._2_.get() } else { 1.0 });
        a_6815 = { let t5 = S_6804.A_.get(); let t6 = id_6812; let t7 = R::new(S37 { md_: Cell::new(3.0), pl_: JC::new({ let t8 = q_6811.clone(); if t8.some() { t8 } else { (if (r_6810 > 64.0) { self.g_OFF_R_5814.clone() } else { self.g_OFF_L_5813.clone() }) } }), hp_: Cell::new((-1.0 - 1e-7)), px_: Cell::new(f64::NAN), x_: Cell::new((r_6810 + 1e-7)), D_: Cell::new(f_6814), id_: Cell::new(id_6812), fs_: Cell::new((f_6814 * (1.0 - 1e-7))), go_: Cell::new(f_6814), t_: Cell::new(((1.5 + ((i_6813 as f64) * 0.3)) + 1e-7)), ph_: Cell::new((0.7 + ((i_6813 as f64) * 1.9))), hv_: Cell::new((1.0 + 1e-7)), hh_: Cell::new(1e-7), hw_: Cell::new(1e-7), x0_: Cell::new(1e-7), x1_: Cell::new(1e-7), nh_: Cell::new((i_6813 as f64)), land_: Cell::new(0.0), wt_: Cell::new((self.g_SPEC_5785.dg(id_6812).wt_.get() + 1e-7)), wq_: Cell::new(1e-7), hd_: Cell::new(1e-7), slp_: Cell::new(1e-7), bl_: Cell::new(0.0), gyv_: Cell::new((54.0 + 1e-7)), cx_: Cell::new(1e-7), cy_: Cell::new(1e-7), by_: Cell::new(1e-7), py_: Cell::new(1e-7), hx_: Cell::new(1e-7), hy_: Cell::new(1e-7), cl_: Cell::new(1e-7), ct_: Cell::new(1e-7), ch_: Cell::new(1e-7), cf_: Cell::new(1e-7), cq_: Cell::new((-1.0 - 1e-7)), cw_: Cell::new((((2 + i_6813) as f64) + 1e-7)), cx0_: Cell::new(1e-7), gD_: Cell::new(0.0), dn_: Cell::new(0.0), dz_: Cell::new((if (q_6811.clone().some() && (q_6811._1_.get() == Sym(145))) { (1.0 - 1e-7) } else { 1e-7 })), P_: JC::new(Ta::<f64>::new(14.0)) }); t5.ds(t6, t7.clone()); t7 };
        self.f_POSE_985(&a_6815, &S_6804);
        r_2_9450 = 0;;
        'l1: while (r_2_9450 < 14) {
            a_6815.P_.r().set(r_2_9450, l_g_TG_5788.get(r_2_9450));;
            r_2_9450 = r_2_9450 + 1;
        }
 });
        S_6804.mb_.set((if tr(p_6809.m_.get()) { (4.5 + 1e-7) } else { (-1.0 - 1e-7) }));;
        S_6804.mw_.set(({ let t9 = p_6809.m_.get(); if tr(t9) { t9 } else { 1.0 } } + 1e-7));;
        S_6804.md_.set(1.0);;
        S_6804.mn_.set(1.0);;
        S_6804.gb_.set((if (tr(self.g_GALW_5748.getf(w_6807)) && (h_6806 < 2)) { (2.4 + 1e-7) } else { (-1.0 - 1e-7) }));;
        S_6804.gw_.set((8.0 + 1e-7));;
        {  let t10 = {  let t11 = {  let t12 = {  let t13 = 1e-7; S_6804.gu_.set(t13); t13 }; S_6804.dp_.set(t12); t12 }; S_6804.op_.set(t11); t11 }; S_6804.wp_.set(t10); };
        S_6804.rb_.set(1e-7);;
        S_6804.rbw_.set(1e-7);;
        S_6804.rbt_.set((99.0 + 1e-7));;
        S_6804.snh_.set((1.0 + 1e-7));;
        S_6804.stm_.set(1e-7);;
        S_6804.flo_.set((self.g_FLOODW_5741.getf(w_6807) + 1e-7));;
        S_6804.fal_.set((self.g_FALLW_5744.getf(w_6807) + 1e-7));;
        S_6804.cov_.set((self.g_COVW_5742.getf(w_6807) + 1e-7));;
        S_6804.wet_.set((self.g_WETW_5740.getf(w_6807) + 1e-7));;
        {  let t14 = {  let t15 = 1e-7; S_6804.gm__.set(t15); t15 }; S_6804.grn_.set(t14); };
        S_6804.cap_.set((self.g_CAPW_5743.getf(w_6807) + 1e-7));;
        S_6804.wd_.set((((if ((w_6807 == 4.0) || (w_6807 == 5.0)) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6804.lean_.set(1e-7);;
        S_6804.fog_.set((((if (w_6807 == 7.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6804.ice_.set(((if (w_6807 == 10.0) { 1.0 } else { (if (w_6807 == 3.0) { 0.5 } else { 0.0 }) }) + 1e-7));;
        S_6804.rnf_.set((self.g_RNW_5746.getf(w_6807) + 1e-7));;
        S_6804.snf_.set(((if (w_6807 == 3.0) { 1.0 } else { (if (w_6807 == 10.0) { 0.3 } else { 0.0 }) }) + 1e-7));;
        S_6804.hlf_.set((((if (w_6807 == 9.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_6804.lfn_.set((self.g_LEAFN_5745.getf(w_6807) + 1e-7));;
        S_6804.hurry_.set(0.0);;
        S_6804.lfo_.set(1.0);;
        S_6804.rnn_.set(1.0);;
        S_6804.eg_.set(1e-7);;
        S_6804.w3_.set([1.0, 0.0, 0.0]);;
        S_6804.rn_.set(Arr::<R<S26>>::of(vec![]));;
        S_6804.sf_.set(Arr::<R<S27>>::of(vec![]));;
        S_6804.hl_.set(Arr::<R<S28>>::of(vec![]));;
        S_6804.lf_.set(Arr::<R<S25>>::of(vec![]));;
        S_6804.tr_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6804.dr__.set(Arr::<R<S23>>::of(vec![]));;
        i_6808 = 0;;
        'l2: while (i_6808 < 124) {
            let _ = S_6804.rn_.get().push({ let t16: f64 = self.f_rR_135_0((-20), 140); let t17: f64 = self.f_rR_135_0((-6), 46); let t18: bool = ((i_6808 as f64) < (124.0 * S_6804.rnf_.get())); let t19: f64 = ((i_6808 % 3) as f64); let t20: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S26 { x_: Cell::new(t16), y_: Cell::new(t17), on_: Cell::new(t18), d_: Cell::new(t19), s_: Cell::new(t20) }) });
            i_6808 = i_6808 + 1;
        }
        i_2_9452 = 0;;
        'l3: while (i_2_9452 < 64) {
            let _ = S_6804.sf_.get().push({ let t21: f64 = self.f_rR_135_0((-6), 134); let t22: f64 = self.f_rR_135_0((-4), 62); let t23: bool = ((i_2_9452 as f64) < (64.0 * S_6804.snf_.get())); let t24: f64 = self.f_rU_134(); let t25: f64 = self.f_rR_135_0(0, 6); R::new(S27 { x_: Cell::new(t21), y_: Cell::new(t22), on_: Cell::new(t23), d_: Cell::new(t24), ph_: Cell::new(t25) }) });
            i_2_9452 = i_2_9452 + 1;
        }
        i_3_9453 = 0;;
        'l4: while (i_3_9453 < 36) {
            let _ = S_6804.hl_.get().push({ let t26: f64 = self.f_rR_135_0(4, 122); let t27: f64 = self.f_rR_135_0((-60), 20); let t28: f64 = 70.1; let t29: f64 = 1.1; let t30: f64 = 0.0; let t31: bool = (w_6807 == 9.0); let t32: f64 = 55.1; R::new(S28 { x_: Cell::new(t26), y_: Cell::new(t27), v_: Cell::new(t28), vx_: Cell::new(t29), b_: Cell::new(t30), on_: Cell::new(t31), g_: Cell::new(t32) }) });
            i_3_9453 = i_3_9453 + 1;
        }
        i_4_9454 = 0;;
        'l5: while (i_4_9454 < 34) {
            let _ = S_6804.lf_.get().push({ let t33: f64 = self.f_rR_135_0(0, 128); let t34: f64 = self.f_rR_135_0(8, 50); let t35: f64 = self.f_rR_135_0(0, 6); let t36: bool = ((i_4_9454 as f64) < S_6804.lfn_.get()); let t37: f64 = self.f_rR_135_1(0.7, 1.3); R::new(S25 { x_: Cell::new(t33), y_: Cell::new(t34), ph_: Cell::new(t35), on_: Cell::new(t36), v_: Cell::new(t37) }) });
            i_4_9454 = i_4_9454 + 1;
        }
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6893: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6894: Arr<f64> = <Arr<f64>>::u();
        a_2_6893 = self.f_C_1(&a_324);;
        b_2_6894 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6893.get(0) + ((b_2_6894.get(0) - a_2_6893.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6893.get(1) + ((b_2_6894.get(1) - a_2_6893.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6893.get(2) + ((b_2_6894.get(2) - a_2_6893.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S42>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S43> = <R<S43>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8278: i64 = 0;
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
        j_3_8278 = 0;;
        'l3: while (j_3_8278 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8278; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8278 = j_3_8278 + 1;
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

    fn f_palOf_639(&self, pal_4290: &R<S45>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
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
        let mut c_2_6895: Arr<f64> = <Arr<f64>>::u();
        c_2_6895 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_2(i64f(m::round((c_2_6895.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6895.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6895.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8268: i64 = 0;
        let mut i_3_8271: i64 = 0;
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
                y_2_8268 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8268 >= 0) {
                    i_3_8271 = self.f_pI_615_0(x_4257, y_2_8268);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8271))) {
                        self.g_B_4029.r().set(i_3_8271, m_4256);;
                    }
                    y_2_8268 = y_2_8268 - 1;
                }
            }
            x_4257 = x_4257 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(x_4269 + 2.0), y_4270]), Arr::<f64>::of(vec![(x_4269 + 9.0), y_4270]), Arr::<f64>::of(vec![(x_4269 + 5.0), (y_4270 + 11.0)]), Arr::<f64>::of(vec![(x_4269 + 10.0), (y_4270 + 11.0)]), Arr::<f64>::of(vec![(x_4269 - 3.0), (y_4270 + 31.0)]), Arr::<f64>::of(vec![(x_4269 + 1.0), (y_4270 + 17.0)]), Arr::<f64>::of(vec![(x_4269 - 4.0), (y_4270 + 17.0)])]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S32>, def_4265: &R<S19>) {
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(159), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[58].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[59].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150_2(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[60].get(), 1);
        }
    }

    fn f_MD__974(&self, id_6006: Sym, M_6007: &R<S32>) -> R<S47> {
        return { let t0: f64 = M_6007.dg(self.st.cat(id_6006, Sym(101))); let t1: f64 = M_6007.dg(self.st.cat(id_6006, Sym(102))); let t2: f64 = M_6007.dg(self.st.cat(id_6006, Sym(110))); let t3: f64 = M_6007.d[25].get(); let t4: f64 = M_6007.d[25].get(); let t5: f64 = M_6007.d[26].get(); R::new(S47 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5)], x: Default::default() }) };
    }

    fn f_HOUR_1065(&self, S_6827: &R<S8>, el_6828: f64, dt_6829: f64) {
        let mut h_6830: i64 = 0;
        h_6830 = (if (el_6828 < (-0.08)) { 2 } else { (if (el_6828 < 0.42) { 1 } else { 0 }) });
        if ((h_6830 as f64) != S_6827.nh_.get()) {
            S_6827.nh_.set((h_6830 as f64));;
            S_6827.nt_.set(0.0);;
        }
        {  let t0 = S_6827.nt_.get(); let t1 = (t0 + dt_6829); S_6827.nt_.set(t1);  };
        if (S_6827.nt_.get() > 0.8) {
            S_6827.H_.set((h_6830 as f64));;
        }
    }

    fn f_ap_987_0(&self, v_6158: f64, t_6159: i64, d_6160: f64) -> f64 {
        return (if (v_6158 < (t_6159 as f64)) { m::min((t_6159 as f64), (v_6158 + d_6160)) } else { m::max((t_6159 as f64), (v_6158 - d_6160)) });
    }

    fn f_ap_987_1(&self, v_6158: f64, t_6159: f64, d_6160: f64) -> f64 {
        return (if (v_6158 < t_6159) { m::min(t_6159, (v_6158 + d_6160)) } else { m::max(t_6159, (v_6158 - d_6160)) });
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
        let mut i_2_8056: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8056 = (K_3783 - 1);;
        'l2: while (i_2_8056 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8056) * ((i_2_8056 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8056);;
            o_3795.set(i_2_8056, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8056 = i_2_8056 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(142) } };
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
        let mut j_2_8040: i64 = 0;
        let mut f_2_8041: f64 = f64::NAN;
        let mut g_2_8042: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8041 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8042 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8040 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8041)) + (l_g_NZ_3703.get((a_3745 + j_2_8040)) * f_2_8041)) * (1.0 - g_2_8042)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8041)) + (l_g_NZ_3703.get((b_3746 + j_2_8040)) * f_2_8041)) * g_2_8042));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S24>) {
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
        let mut m_3824: R<S39> = <R<S39>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8059: i64 = 0;
        let mut y_3_8060: i64 = 0;
        let mut y_4_8061: i64 = 0;
        let mut y_5_8062: i64 = 0;
        let mut y_6_8063: i64 = 0;
        let mut x_3_8065: i64 = 0;
        let mut x_4_8066: i64 = 0;
        let mut x_5_8067: i64 = 0;
        let mut d_3_8069: f64 = f64::NAN;
        let mut c_3_8071: i64 = 0;
        let mut c_4_8072: i64 = 0;
        let mut c_5_8073: i64 = 0;
        let mut b_3_8075: f64 = f64::NAN;
        let mut a_3_8077: f64 = f64::NAN;
        let mut a_4_8078: f64 = f64::NAN;
        let mut i_3_8080: i64 = 0;
        let mut i_4_8081: i64 = 0;
        let mut i_5_8082: i64 = 0;
        let mut p_3_8084: i64 = 0;
        let mut p_4_8085: f64 = f64::NAN;
        let mut j_3_8087: i64 = 0;
        let mut j_4_8088: i64 = 0;
        let mut q_3_8090: i64 = 0;
        let mut q_4_8091: f64 = f64::NAN;
        let mut g_3_8093: i64 = 0;
        let mut g_4_8094: f64 = f64::NAN;
        let mut g_5_8095: f64 = f64::NAN;
        let mut g_6_8096: f64 = f64::NAN;
        let mut g_7_8097: f64 = f64::NAN;
        let mut g_8_8098: f64 = f64::NAN;
        let mut e_3_8100: f64 = f64::NAN;
        let mut e_4_8101: R<S48> = <R<S48>>::u();
        let mut hi_3_8104: f64 = f64::NAN;
        let mut lo_3_8106: f64 = f64::NAN;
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
                g_3_8093 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8093, (a_3813 / d_3816));;
                    H_3822.set(g_3_8093, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8093, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8100 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8100 > 1.01) {
            i_3_8080 = 0;;
            'l5: while (i_3_8080 < A_3821.len()) {
                { let t0 = i_3_8080; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8080) - 0.45) * e_3_8100)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8080; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8080) - 0.4) * e_3_8100)), 0, 1); U_3823.set(t2, t3); };
                i_3_8080 = i_3_8080 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S39 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), L_: JC::new(<Arr<f64>>::u()), Y_: Cell::new(f64::NAN), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), en_: JC::new(<Arr<R<S48>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8065 = 0;;
        'l6: while (x_3_8065 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8065; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8065; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8059 = 0;;
            'l7: while (y_2_8059 < h_3806) {
                if (A_3821.get(((((y_2_8059 + 1) * s_3807) + x_3_8065) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8065) < 0) {
                        m_3824.ty_.r().seti(x_3_8065, y_2_8059);;
                    }
                    m_3824.by_.r().seti(x_3_8065, y_2_8059);;
                }
                y_2_8059 = y_2_8059 + 1;
            }
            x_3_8065 = x_3_8065 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S48>>::of(vec![]));;
        i_4_8081 = 0;;
        'l8: while (i_4_8081 < 2) {
            c_3_8071 = 0;; y_3_8060 = 1;;
            'l9: while (y_3_8060 <= h_3806) {
                if (A_3821.get(((y_3_8060 * s_3807) + (if (i_4_8081 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8071 = c_3_8071 + 1;
                }
                y_3_8060 = y_3_8060 + 1;
            }
            q_3_8090 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8081; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8071 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8071 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8101 = R::new(S48 { p_: JC::new(Ta::<i32>::new(((q_3_8090 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8090 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8090 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8090 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8101.clone());
            d_3_8069 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8081 * 40) as f64));;
            x_4_8066 = 0;;
            'l10: while (x_4_8066 < q_3_8090) {
                u_3802 = (((x_4_8066 as f64) + 0.5) / (q_3_8090 as f64));;
                j_3_8087 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8066 as f64) * 1.35)))));;
                if (i_4_8081 != 0) {
                    j_3_8087 = ((w_3805 - 1) - j_3_8087);;
                }
                g_4_8094 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8077 = self.f_cl_590_2((m::pow(g_4_8094, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8066 as f64) * 0.17) / sx_3803) + d_3_8069), 3.0) * 2.0) + self.f_nz_591(((((x_4_8066 as f64) * 0.45) / sx_3803) + d_3_8069), 9.0))))), 0.05, 1);;
                a_4_8078 = (1.0 - ((1.0 - a_3_8077) * m::min(1.0, ((x_4_8066 as f64) / 3.0))));;
                b_3_8075 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8066 as f64) * 0.09) / sx_3803) + d_3_8069), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8061 = (h_3806 - 1);;
                'l11: while (y_4_8061 >= 0) {
                    if (A_3821.get(((((y_4_8061 + 1) * s_3807) + j_3_8087) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8061 as f64);;
                        }
                        lo_3826 = (y_4_8061 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8061 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8061 = y_4_8061 - 1;
                }
                if ((x_4_8066 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8066 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8101.m_.r().set(x_4_8066, (0.85 * m::min(1.0, (((x_4_8066 + 1) as f64) / 4.0))));;
                y_5_8062 = 0;;
                'l12: while (y_5_8062 < h_3806) {
                    'c12: {
                        g_5_8095 = (b_3_8075 + ((((y_5_8062 as f64) + 0.5) - b_3_8075) / (if ((y_5_8062 as f64) < b_3_8075) { a_4_8078 } else { (0.2 + (0.8 * a_4_8078)) })));;
                        p_3_8084 = i64f(m::floor(g_5_8095));;
                        if (((p_3_8084 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8084 > (-5))) {
                            p_3_8084 = 0;;
                        }
                        c_4_8072 = ((y_5_8062 * q_3_8090) + x_4_8066);;
                        if ((p_3_8084 < 0) || (p_3_8084 >= h_3806)) {
                            e_4_8101.k_.r().seti(c_4_8072, 0);;
                            break 'c12;
                        }
                        e_4_8101.p_.r().seti(c_4_8072, ((p_3_8084 * w_3805) + j_3_8087));;
                        g_6_8096 = ((0.5 + (self.f_nz_591((((((x_4_8066 as f64) * 0.1) / sx_3803) + ((y_5_8062 as f64) * 0.05)) + d_3_8069), ((((y_5_8062 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8066 as f64) * 0.31) / sx_3803) + d_3_8069), ((((y_5_8062 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8101.k_.get(); let t15 = c_4_8072; let t16 = self.f_cl_590_1((((g_6_8096 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8084 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8101.k_.get(); let t18 = c_4_8072; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8066 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8097 = self.f_cl_590_1((((p_3_8084 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8101.v_.get(); let t22 = c_4_8072; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8097)) + (0.4 * self.f_nz_591(((((x_4_8066 as f64) * 0.13) / sx_3803) + d_3_8069), ((((y_5_8062 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8081 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8062 = y_5_8062 + 1;
                }
                x_4_8066 = x_4_8066 + 1;
            }
            i_4_8081 = i_4_8081 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8082 = 0;;
        'l13: while (i_5_8082 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8082)) {
                y_6_8063 = 0;;
                'l14: while (y_6_8063 < h_3806) {
                    'c14: {
                        x_5_8067 = 0;;
                        'l15: while ((x_5_8067 < w_3805) && (A_3821.get((((y_6_8063 + 1) * s_3807) + (if (i_5_8082 != 0) { (w_3805 - x_5_8067) } else { (x_5_8067 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8063 * w_3805) + (if (i_5_8082 != 0) { ((w_3805 - 1) - x_5_8067) } else { x_5_8067 })), 1);;
                            x_5_8067 = x_5_8067 + 1;
                        }
                        if (x_5_8067 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8088 = 0;;
                        'l16: while ((j_4_8088 < 26) && ((x_5_8067 + j_4_8088) < w_3805)) {
                            c_5_8073 = (if (i_5_8082 != 0) { (((w_3805 - 1) - x_5_8067) - j_4_8088) } else { (x_5_8067 + j_4_8088) });;
                            g_8_8098 = ((0.45 + (self.f_nz_591(((((c_5_8073 as f64) * 0.09) / sx_3803) + ((i_5_8082 * 40) as f64)), ((((y_6_8063 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8073 as f64) * 0.3) / sx_3803), ((((y_6_8063 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8063 * w_3805) + c_5_8073); let t26 = m::max(m_3824.F_.r().get(((y_6_8063 * w_3805) + c_5_8073)), (1.0 - self.f_cl_590_1((((j_4_8088 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8098, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8063 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8073 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8063 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8088 = j_4_8088 + 1;
                        }
                    }
                    y_6_8063 = y_6_8063 + 1;
                }
            }
            i_5_8082 = i_5_8082 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8085 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8091 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8085) + (((v3_3801 - 0.5) * q_4_8091) * 0.4)));;
        lo_3_8106 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8104 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8106 = { let a_ = f_3796.rest_.get(); hi_3_8104 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8106, hi_3_8104))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S24>, w_3831: f64, t_3832: f64) -> R<S24> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S39> = <R<S39>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8107: f64 = f64::NAN;
        let mut p_2_8108: i64 = 0;
        let mut p_3_8109: f64 = f64::NAN;
        let mut p_4_8110: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8111: i64 = 0;
        let mut a_3_8112: f64 = f64::NAN;
        let mut u_2_8113: f64 = f64::NAN;
        let mut u_3_8114: f64 = f64::NAN;
        let mut u_4_8115: f64 = f64::NAN;
        let mut i_3_8117: i64 = 0;
        let mut k_3_8119: f64 = f64::NAN;
        let mut k_4_8120: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8107 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8107 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8107) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8107);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8107);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8107 < 0.004)) {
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
        if ((w_2_8107 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8107 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8111 = 0;;
            'l1: while (a_2_8111 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8111 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8108 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8108 > 0) && ((p_2_8108 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8108) - m_3838.ty_.r().geti(p_2_8108)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8111 = a_2_8111 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8109 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8109) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8109) as f64)) + (((m_3838.by_.r().getif(p_3_8109) - m_3838.ty_.r().getif(p_3_8109)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8112 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8110 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8110 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8117 = 0;;
            'l2: while (i_3_8117 < p_4_8110.len()) {
                'c2: {
                    u_2_8113 = (f_3830.ub_.get() - p_4_8110.at(i_3_8117)[0]);;
                    if (u_2_8113 < 0.0) {
                        break 'c2;
                    }
                    u_3_8114 = ((if (u_2_8113 < 0.07) { (u_2_8113 / 0.07) } else { m::exp(((-(u_2_8113 - 0.07)) * 4.2)) }) * p_4_8110.at(i_3_8117)[1]);;
                    if (u_3_8114 >= a_3_8112) {
                        a_3_8112 = u_3_8114;;
                        {  let t16 = ((if (((i_3_8117 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8117) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8117 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8117 = i_3_8117 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8115 = ((f_3830.ub_.get() - p_4_8110.at(1)[0]) - 0.03);;
                k_3_8119 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8115 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8115 < k_3_8119) { 1.0 } else { m::exp(((-(u_4_8115 - k_3_8119)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8120 = (self.f_cl_590_1(((w_2_8107 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8112 < 0.02) { 1e-9 } else { (a_3_8112 * k_4_8120) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8120)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_CRAWL_986(&self, a_6154: &R<S37>, dt_6155: f64) {
        let mut q_6156: f64 = f64::NAN;
        let mut x1_6157: f64 = f64::NAN;
        {  let t0 = {  let t1 = {  let t2 = {  let t3 = 1e-7; a_6154.cf_.set(t3); t3 }; a_6154.ch_.set(t2); t2 }; a_6154.ct_.set(t1); t1 }; a_6154.cl_.set(t0); };
        if ((a_6154.md_.get() != 3.0) || (a_6154.pl_.r()._1_.get() != Sym(152))) {
            a_6154.cq_.set((-1.0 - 1e-7));;
            a_6154.gD_.set(0.0);;
            return;
        }
        if !tr(a_6154.gD_.get()) {
            a_6154.gD_.set(a_6154.pl_.r()._2_.get());;
        }
        {  let t4 = a_6154.cw_.get(); let t5 = (t4 - dt_6155); a_6154.cw_.set(t5);  };
        if (a_6154.cq_.get() < 0.0) {
            if (((tr(a_6154.dn_.get()) && (a_6154.P_.r().get(13) > 0.95)) && (a_6154.cw_.get() < 0.0)) && (m::abs((a_6154.fs_.get() - a_6154.D_.get())) < 0.05)) {
                if (((a_6154.x_.get() - a_6154.pl_.r()._0_.get()) * a_6154.gD_.get()) > 3.0) {
                    a_6154.gD_.set((-a_6154.gD_.get()));;
                    a_6154.cw_.set(2.4);;
                } else {
                    a_6154.cq_.set(0.0);;
                    a_6154.cx0_.set(a_6154.x_.get());;
                }
            }
            return;
        }
        {  let t6 = a_6154.cq_.get(); let t7 = (t6 + (dt_6155 / 1.7)); a_6154.cq_.set(t7);  };
        q_6156 = a_6154.cq_.get();;
        if (q_6156 >= 1.0) {
            a_6154.cq_.set((-1.0 - 1e-7));;
            a_6154.x_.set((a_6154.cx0_.get() + (3.0 * a_6154.gD_.get())));;
            {  let t8 = (2.0 + (1.3 * self.f_hsh_84_0(({  let t9 = a_6154.nh_.get(); let n_ = t9 + 1.0; a_6154.nh_.set(n_); t9 } + a_6154.ph_.get())))); a_6154.cw_.set(t8); };
            return;
        }
        x1_6157 = (3.0 * self.f_smooth01_150_2(q_6156, 0.1, 0.6));;
        a_6154.x_.set((a_6154.cx0_.get() + (x1_6157 * a_6154.gD_.get())));;
        {  let t10 = (1.2 * m::sin((3.141592653589793 * self.f_clamp_2_0(((q_6156 - 0.1) / 0.5), 0, 1)))); a_6154.cl_.set(t10); };
        {  let t11 = (x1_6157 * (1.0 - self.f_smooth01_150_2(q_6156, 0.65, 0.95))); a_6154.ct_.set(t11); };
        {  let t12 = ((x1_6157 / (self.g_SPEC_5785.dg(a_6154.id_.get())).z_.get()) * (1.0 - self.f_smooth01_150_2(q_6156, 0.65, 0.95))); a_6154.ch_.set(t12); };
        {  let t13 = (if (q_6156 < 0.6) { (1.4 * m::sin((3.141592653589793 * self.f_clamp_2_0(((q_6156 - 0.1) / 0.5), 0, 1)))) } else { 0.0 }); a_6154.cf_.set(t13); };
    }

    fn f_samePl_989(&self, a_6164: &R<S36>, b_6165: &R<S36>) -> bool {
        return ((((a_6164._1_.get() == b_6165._1_.get()) && same(a_6164._2_.get(), b_6165._2_.get())) && ({ let t0 = a_6164._3_.get(); if tr(t0) { t0 } else { 0.0 } } == { let t1 = b_6165._3_.get(); if tr(t1) { t1 } else { 0.0 } })) && (if a_6164._5_.get().some() { ((!!b_6165._5_.get().some() && same(a_6164._5_.get()[0], b_6165._5_.get()[0])) && same(a_6164._5_.get()[1], b_6165._5_.get()[1])) } else { (!b_6165._5_.get().some() && same(a_6164._0_.get(), b_6165._0_.get())) }));
    }

    fn f_same_990(&self, a_6166: &R<S36>, b_6167: &R<S36>) -> bool {
        return ((a_6166.clone().same(&b_6167.clone())) || self.f_samePl_989(&a_6166, &b_6167));
    }

    fn f_HOPAT_975(&self, u_6008: f64) {
        let l_g_HK_5794 = self.g_HK_5794.sl();
        let mut i_6009: i64 = 0;
        let mut j_6010: i64 = 0;
        let mut a_6011: [f64; 8] = <[f64; 8]>::u();
        let mut b_6012: [f64; 8] = <[f64; 8]>::u();
        let mut q_6013: f64 = f64::NAN;
        let mut q_2_9063: f64 = f64::NAN;
        i_6009 = 0;
        'l1: while ((i_6009 < 6) && (u_6008 > self.g_HOP_5793.at((i_6009 + 1))[0])) {
            i_6009 = i_6009 + 1;
        }
        a_6011 = self.g_HOP_5793.get(i_6009);;
        b_6012 = self.g_HOP_5793.get((i_6009 + 1));;
        q_6013 = self.f_clamp_2_0(((u_6008 - a_6011[0]) / (b_6012[0] - a_6011[0])), 0, 1);;
        j_6010 = 1;;
        'l2: while (j_6010 < 8) {
            l_g_HK_5794.set(j_6010, (vg(&a_6011, j_6010) + ((vg(&b_6012, j_6010) - vg(&a_6011, j_6010)) * (if (j_6010 == 6) { q_6013 } else { ((((q_6013 * q_6013) * (3.0 - (2.0 * q_6013))) * 0.6) + (q_6013 * 0.4)) }))));;
            j_6010 = j_6010 + 1;
        }
        if ((u_6008 > 0.24) && (u_6008 < 0.86)) {
            q_2_9063 = ((u_6008 - 0.24) / 0.62);;
            l_g_HK_5794.set(6, ((4.0 * q_2_9063) * (1.0 - q_2_9063)));;
        } else {
            l_g_HK_5794.seti(6, 0);;
        }
    }

    fn f_gyat_951_0(&self, x_5929: f64) -> f64 {
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let mut i_5930: f64 = f64::NAN;
        let mut j_5931: i64 = 0;
        i_5930 = (x_5929 + 40.0);
        if (i_5930 < 0.0) {
            i_5930 = 0.0;;
        }
        if (i_5930 > 218.0) {
            i_5930 = 218.0;;
        }
        j_5931 = i64f(m::floor(i_5930));;
        return (l_g_GYT_5750.get(j_5931) + ((l_g_GYT_5750.get((j_5931 + 1)) - l_g_GYT_5750.get(j_5931)) * (i_5930 - (j_5931 as f64))));
    }

    fn f_STEP__991(&self, a_6168: &R<S37>, S_6169: &R<S8>, k_6170: &R<S12>) {
        let l_g_HK_5794 = self.g_HK_5794.sl();
        let l_g_TG_5788 = self.g_TG_5788.sl();
        let mut dt_6171: f64 = f64::NAN;
        let mut want_6172: R<S36> = <R<S36>>::u();
        let mut r_6173: f64 = f64::NAN;
        let mut L_6174: [f64; 2] = <[f64; 2]>::u();
        let mut tx_6175: f64 = f64::NAN;
        let mut d_6176: i64 = 0;
        let mut i_6177: i64 = 0;
        let mut b_6178: R<S37> = <R<S37>>::u();
        let mut q_6179: f64 = f64::NAN;
        let mut hold_6180: i64 = 0;
        let mut act_6181: Sym = Sym(0);
        let mut s_6182: R<S41> = <R<S41>>::u();
        let mut len_6183: f64 = f64::NAN;
        let mut off_6184: i64 = 0;
        let mut off_2_9109: bool = false;
        let mut q_2_9110: i64 = 0;
        let mut q_4_9112: f64 = f64::NAN;
        let mut q_5_9113: f64 = f64::NAN;
        let mut q_6_9114: f64 = f64::NAN;
        let mut tx_2_9115: f64 = f64::NAN;
        let mut d_3_9117: f64 = f64::NAN;
        let mut i_3_9119: i64 = 0;
        let mut len_3_9122: f64 = f64::NAN;
        dt_6171 = k_6170.dt_.get();
        want_6172 = self.g_PL_5739.atf(S_6169.sh_.get()).dg(a_6168.id_.get());
        hold_6180 = 0;
        s_6182 = self.g_SPEC_5785.dg(a_6168.id_.get());
        off_6184 = 0;
        if !want_6172.clone().some() {
            want_6172 = (if (a_6168.x_.get() < 64.0) { self.g_OFF_L_5813.clone() } else { self.g_OFF_R_5814.clone() });;
            if ((a_6168.pl_.get().same(&self.g_OFF_L_5813.clone())) || (a_6168.pl_.get().same(&self.g_OFF_R_5814.clone()))) {
                want_6172 = a_6168.pl_.get();;
            }
        } else {
            if ((a_6168.x_.get() < -20.0) || (a_6168.x_.get() > 148.0)) {
                q_6179 = (if want_6172._5_.get().some() { want_6172._5_.get()[0] } else { want_6172._0_.get() });;
                q_2_9110 = (if tr(want_6172._3_.get()) { (if (want_6172._3_.get() > 0.0) { 156 } else { (-26) }) } else { (if (q_6179 > 64.0) { 156 } else { (-26) }) });;
                if ((m::abs((a_6168.x_.get() - (q_2_9110 as f64))) > 40.0) && (a_6168.hp_.get() < 0.0)) {
                    a_6168.x_.set((q_2_9110 as f64));;
                }
            }
        }
        if !self.f_same_990(&want_6172, &a_6168.pl_.get()) {
            {  let t0 = a_6168.wt_.get(); let t1 = (t0 - dt_6171); a_6168.wt_.set(t1);  };
            if (a_6168.wt_.get() <= 0.0) {
                a_6168.pl_.set(want_6172.clone());;
                if (a_6168.md_.get() != 2.0) {
                    a_6168.md_.set(1.0);;
                }
                a_6168.wt_.set({ let t2 = s_6182.wt_.get(); if tr(t2) { t2 } else { 0.1 } });;
                a_6168.slp_.set(0.0);;
                a_6168.wq_.set(0.0);;
            }
        } else {
            a_6168.pl_.set(want_6172.clone());;
        }
        r_6173 = a_6168.pl_.r()._0_.get();;
        act_6181 = a_6168.pl_.r()._1_.get();;
        {  let t3 = a_6168.t_.get(); let t4 = (t3 + dt_6171); a_6168.t_.set(t4);  };
        a_6168.bl_.set(((if ((m::sin(((S_6169.T_.get() * 0.83) + (a_6168.ph_.get() * 3.0))) > 0.97) || ((a_6168.md_.get() == 3.0) && (act_6181 == Sym(145)))) { 1 } else { 0 }) as f64));;
        L_6174 = { let t5 = a_6168.pl_.r()._5_.get(); if t5.some() { t5 } else { <[f64; 2]>::u() } };;
        off_2_9109 = ((a_6168.pl_.get().same(&self.g_OFF_L_5813.clone())) || (a_6168.pl_.get().same(&self.g_OFF_R_5814.clone())));;
        if ((((a_6168.md_.get() == 1.0) && (a_6168.P_.r().get(0) < 0.1)) && (a_6168.hp_.get() < 0.0)) && ((a_6168.id_.get() != Sym(89)) || (S_6169.J_.r().st_.get() < 2.0))) {
            a_6168.md_.set(2.0);;
        }
        if ((a_6168.md_.get() == 2.0) && (a_6168.hp_.get() < 0.0)) {
            tx_6175 = (if L_6174.some() { self.f_clamp_2_1(a_6168.x_.get(), L_6174[0], L_6174[1]) } else { r_6173 });;
            if (m::abs((tx_6175 - a_6168.x_.get())) < 0.3) {
                a_6168.md_.set(3.0);;
                a_6168.t_.set(0.0);;
                tx_6175 = f64::NAN;;
                a_6168.go_.set(a_6168.pl_.r()._2_.get());;
            }
        }
        if ((a_6168.md_.get() == 3.0) && (a_6168.hp_.get() < 0.0)) {
            if L_6174.some() {
                a_6168.wq_.set(m::max(0.0, (a_6168.wq_.get() - dt_6171)));;
                if ((act_6181 == Sym(157)) && (a_6168.wq_.get() > 0.0)) {
                    q_4_9112 = (2.2 - a_6168.wq_.get());;
                    {  let t6 = (self.f_smooth01_150_1(q_4_9112, 0, 0.25) * (1.0 - self.f_smooth01_150_2(q_4_9112, 1.1, 1.8))); a_6168.slp_.set(t6); };
                } else {
                    a_6168.slp_.set(0.0);;
                }
                if ((a_6168.go_.get() > 0.0) && (a_6168.x_.get() >= (L_6174[1] - 1.5))) {
                    a_6168.go_.set(-1.0);;
                    if (act_6181 != Sym(160)) {
                        a_6168.wq_.set(m::max(a_6168.wq_.get(), 1.0));;
                    }
                } else {
                    if ((a_6168.go_.get() < 0.0) && (a_6168.x_.get() <= (L_6174[0] + 1.5))) {
                        a_6168.go_.set(1.0);;
                        if (act_6181 != Sym(160)) {
                            a_6168.wq_.set(m::max(a_6168.wq_.get(), 1.0));;
                        }
                    }
                }
                tx_6175 = (if (a_6168.wq_.get() > 0.0) { f64::NAN } else { (if (a_6168.go_.get() > 0.0) { L_6174[1] } else { L_6174[0] }) });;
                if (((a_6168.wq_.get() > 0.0) && (a_6168.wq_.get() < 0.5)) && (act_6181 != Sym(157))) {
                    a_6168.D_.set(a_6168.go_.get());;
                }
            } else {
                a_6168.D_.set({ let t7 = a_6168.gD_.get(); if tr(t7) { t7 } else { a_6168.pl_.r()._2_.get() } });;
            }
        }
        if ((a_6168.hp_.get() < 0.0) && !tx_6175.is_nan()) {
            d_6176 = (if (tx_6175 > a_6168.x_.get()) { 1 } else { (-1) });;
            if ((d_6176 as f64) != a_6168.D_.get()) {
                a_6168.D_.set((d_6176 as f64));;
            }
            if (m::abs((a_6168.fs_.get() - a_6168.D_.get())) < 0.1) {
                if (a_6168.md_.get() == 2.0) {
                    i_6177 = 0;;
                    'l1: while (i_6177 < 4) {
                        'c1: {
                            b_6178 = S_6169.A_.r().dg(self.g_IDS_5728.get(i_6177));;
                            if (((b_6178.clone().same(&a_6168.clone())) || (b_6178.x_.get() < -16.0)) || (b_6178.x_.get() > 142.0)) {
                                break 'c1;
                            }
                            q_5_9113 = ((b_6178.x_.get() - a_6168.x_.get()) * (d_6176 as f64));;
                            if ((b_6178.md_.get() == 2.0) && (if (b_6178.D_.get() == (d_6176 as f64)) { ((q_5_9113 > 0.0) && (q_5_9113 < 26.0)) } else { (((q_5_9113 > 0.0) && (q_5_9113 < 30.0)) && (*self.st.str(self.g_IDS_5728.get(i_6177)) < *self.st.str(a_6168.id_.get()))) })) {
                                hold_6180 = 1;;
                            }
                        }
                        i_6177 = i_6177 + 1;
                    }
                }
                if ((hold_6180 != 0) && (a_6168.hd_.get() < 1.4)) {
                    {  let t8 = a_6168.hd_.get(); let t9 = (t8 + dt_6171); a_6168.hd_.set(t9);  };
                } else {
                    a_6168.hd_.set((if (hold_6180 != 0) { 0.6 } else { 0.0 }));;
                    len_6183 = m::min((s_6182.hop_.get() * (if ((act_6181 == Sym(148)) && (a_6168.md_.get() == 3.0)) { 1.05 } else { 1.0 })), m::abs((tx_6175 - a_6168.x_.get())));;
                    if ((m::abs((tx_6175 - a_6168.x_.get())) > len_6183) && (m::abs((tx_6175 - a_6168.x_.get())) < (len_6183 * 1.5))) {
                        len_6183 = (m::abs((tx_6175 - a_6168.x_.get())) / 2.0);;
                    }
                    a_6168.hp_.set(0.0);;
                    a_6168.x0_.set(a_6168.x_.get());;
                    a_6168.x1_.set((a_6168.x_.get() + ((d_6176 as f64) * len_6183)));;
                    a_6168.hh_.set(((s_6182.hh_.get() * s_6182.z_.get()) * m::min(1.0, (0.25 + ((0.75 * len_6183) / s_6182.hop_.get())))));;
                    a_6168.hv_.set((1.0 / ((s_6182.ht_.get() * (0.62 + ((0.38 * len_6183) / s_6182.hop_.get()))) * (if (((tr(S_6169.hurry_.get()) || off_2_9109) || (a_6168.x0_.get() < 0.0)) || (a_6168.x0_.get() > 128.0)) { 0.82 } else { 1.0 }))));;
                }
            }
        }
        if (a_6168.hp_.get() >= 0.0) {
            {  let t10 = a_6168.hp_.get(); let t11 = (t10 + (dt_6171 * a_6168.hv_.get())); a_6168.hp_.set(t11);  };
            if (a_6168.hp_.get() >= 1.0) {
                a_6168.x_.set(a_6168.x1_.get());;
                a_6168.hp_.set(-1.0);;
                {  let t12 = a_6168.nh_.get(); let n_ = t12 + 1.0; a_6168.nh_.set(n_);  };
                a_6168.land_.set(1.0);;
                if ((a_6168.md_.get() == 3.0) && L_6174.some()) {
                    if ((act_6181 == Sym(157)) && ((a_6168.nh_.get() % 3.0) == 0.0)) {
                        a_6168.wq_.set(2.2);;
                    } else {
                        if ((act_6181 == Sym(148)) && ((a_6168.nh_.get() % 6.0) == 0.0)) {
                            a_6168.wq_.set(1.3);;
                        } else {
                            if (act_6181 == Sym(158)) {
                                a_6168.wq_.set((0.5 + (0.7 * ((i32f(a_6168.nh_.get()) & i32i(1)) as f64))));;
                            }
                        }
                    }
                } else {
                    if (((a_6168.md_.get() == 2.0) && (m::abs(((if L_6174.some() { self.f_clamp_2_1(a_6168.x_.get(), L_6174[0], L_6174[1]) } else { r_6173 }) - a_6168.x_.get())) > 0.5)) && !((self.g_PL_5739.atf(S_6169.sh_.get()).dg(a_6168.id_.get())).some() && !self.f_same_990(&self.g_PL_5739.atf(S_6169.sh_.get()).dg(a_6168.id_.get()), &a_6168.pl_.get()))) {
                        a_6168.hp_.set(1e-9);;
                        d_3_9117 = a_6168.D_.get();;
                        tx_2_9115 = (if L_6174.some() { self.f_clamp_2_1(a_6168.x_.get(), L_6174[0], L_6174[1]) } else { r_6173 });;
                        if (((tx_2_9115 - a_6168.x_.get()) * d_3_9117) > 0.0) {
                            len_3_9122 = m::min(s_6182.hop_.get(), m::abs((tx_2_9115 - a_6168.x_.get())));;
                            if ((m::abs((tx_2_9115 - a_6168.x_.get())) > len_3_9122) && (m::abs((tx_2_9115 - a_6168.x_.get())) < (len_3_9122 * 1.5))) {
                                len_3_9122 = (m::abs((tx_2_9115 - a_6168.x_.get())) / 2.0);;
                            }
                            a_6168.x0_.set(a_6168.x_.get());;
                            a_6168.x1_.set((a_6168.x_.get() + (d_3_9117 * len_3_9122)));;
                            a_6168.hh_.set(((s_6182.hh_.get() * s_6182.z_.get()) * m::min(1.0, (0.25 + ((0.75 * len_3_9122) / s_6182.hop_.get())))));;
                            a_6168.hv_.set((1.0 / ((s_6182.ht_.get() * (0.62 + ((0.38 * len_3_9122) / s_6182.hop_.get()))) * (if (((tr(S_6169.hurry_.get()) || off_2_9109) || (a_6168.x0_.get() < 0.0)) || (a_6168.x0_.get() > 128.0)) { 0.82 } else { 1.0 }))));;
                        } else {
                            a_6168.hp_.set(-1.0);;
                        }
                    }
                }
            } else {
                self.f_HOPAT_975(a_6168.hp_.get());
                a_6168.x_.set((a_6168.x0_.get() + ((a_6168.x1_.get() - a_6168.x0_.get()) * l_g_HK_5794.get(7))));;
            }
        }
        {  let t13 = self.f_ap_987_1(a_6168.hw_.get(), (if (a_6168.hp_.get() >= 0.0) { m::min(1.0, ((a_6168.hh_.get() / (s_6182.hh_.get() * s_6182.z_.get())) + 0.25)) } else { 0.0 }), (dt_6171 * ((if (a_6168.hp_.get() >= 0.0) { 9 } else { 5 }) as f64))); a_6168.hw_.set(t13); };
        {  let t14 = self.f_ap_987_1(a_6168.fs_.get(), a_6168.D_.get(), (dt_6171 * 4.2)); a_6168.fs_.set(t14); };
        {  let t15 = self.f_gyat_951_0(a_6168.x_.get()); a_6168.gyv_.set(t15); };
        self.f_POSE_985(&a_6168, &S_6169);
        q_6_9114 = (1.0 - m::exp(((-dt_6171) * 6.0)));;
        i_3_9119 = 0;;
        'l2: while (i_3_9119 < 14) {
            if (i_3_9119 != 5) {
                { let t16 = a_6168.P_.get(); let t17 = i_3_9119; let t18 = t16.get(t17); let t19 = (t18 + ((l_g_TG_5788.get(i_3_9119) - a_6168.P_.r().get(i_3_9119)) * (if (i_3_9119 == 0) { (1.0 - m::exp(((-dt_6171) * 3.2))) } else { (if ((((i_3_9119 > 6) && (i_3_9119 < 11)) || (i_3_9119 == 13)) || (i_3_9119 == 6)) { (1.0 - m::exp(((-dt_6171) * 14.0))) } else { q_6_9114 }) }))); t16.set(t17, t19);  };
            }
            i_3_9119 = i_3_9119 + 1;
        }
        { let t20 = a_6168.P_.get(); let t21 = self.f_ap_987_1(a_6168.P_.r().get(5), l_g_TG_5788.get(5), (dt_6171 * 3.5)); t20.set(5, t21); };
        if ((a_6168.md_.get() == 3.0) && (act_6181 == Sym(156))) {
            { let t22 = a_6168.P_.get(); let t23 = t22.get(1); let t24 = (t23 + ((l_g_TG_5788.get(1) - a_6168.P_.r().get(1)) * 0.4)); t22.set(1, t24);  };
            { let t25 = a_6168.P_.get(); let t26 = t25.get(3); let t27 = (t26 + ((l_g_TG_5788.get(3) - a_6168.P_.r().get(3)) * 0.4)); t25.set(3, t27);  };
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

    fn f_slide_1000(&self, R_6224: &Ta<i16>, dx_6225: f64, dy_6226: f64) {
        let mut i_6227: i64 = 0;
        let mut n_6228: i64 = 0;
        let mut y_6229: i64 = 0;
        let mut a_6230: i64 = 0;
        let mut b_6231: i64 = 0;
        let mut m_6232: i64 = 0;
        let mut d_6233: f64 = f64::NAN;
        let mut p_6234: i64 = 0;
        let mut dx_2_9138: i64 = 0;
        let mut dy_2_9139: i64 = 0;
        n_6228 = R_6224.len();
        dx_2_9138 = i64f(m::round(dx_6225));;
        dy_2_9139 = i64f(m::round(dy_6226));;
        i_6227 = 0;;
        'l1: while (i_6227 < n_6228) {
            'c1: {
                y_6229 = (R_6224.geti(i_6227) + dy_2_9139);;
                if ((y_6229 < 0) || (y_6229 > 44)) {
                    break 'c1;
                }
                a_6230 = (R_6224.geti((i_6227 + 1)) + dx_2_9138);;
                b_6231 = (R_6224.geti((i_6227 + 2)) + dx_2_9138);;
                if (a_6230 < 0) {
                    a_6230 = 0;;
                }
                if (b_6231 > 128) {
                    b_6231 = 128;;
                }
                m_6232 = R_6224.geti((i_6227 + 3));;
                d_6233 = self.g_DD_4030.r().get(m_6232);;
                p_6234 = ((y_6229 * 136) + 548);;
                a_6230 = (a_6230 + p_6234);; b_6231 = (b_6231 + p_6234);;
                'l2: while (a_6230 < b_6231) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(a_6230)) <= d_6233) {
                        self.g_B_4029.r().seti(a_6230, m_6232);;
                    }
                    a_6230 = a_6230 + 1;
                }
            }
            i_6227 = (i_6227 + 4);;
        }
    }

    fn f_OVERC_1002(&self, S_6239: &R<S8>, M_6240: &R<S32>) {
        let l_g_OVN_5754 = self.g_OVN_5754.sl();
        let mut i_6241: i64 = 0;
        let mut q_6242: i64 = 0;
        let mut x_6243: i64 = 0;
        let mut y_6244: i64 = 0;
        let mut y1_6245: i64 = 0;
        let mut w_6246: f64 = f64::NAN;
        let mut p_6247: Ta<f32> = <Ta<f32>>::u();
        let mut any_6248: i64 = 0;
        let mut dr_6249: f64 = f64::NAN;
        let mut t_6250: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9146: i64 = 0;
        let mut i_3_9147: f64 = f64::NAN;
        let mut w_3_9150: f64 = f64::NAN;
        let mut x_3_9152: i64 = 0;
        let mut x_4_9153: i64 = 0;
        let mut p_3_9155: i64 = 0;
        any_6248 = 0;
        i_6241 = 0;;
        'l1: while (i_6241 < 12) {
            if ((S_6239.W_.r().get(i_6241) > 0.004) && (self.g_OVT_5829.r().get(i_6241)).some()) {
                any_6248 = 1;;
            }
            i_6241 = i_6241 + 1;
        }
        if !(any_6248 != 0) {
            return;
        }
        q_6242 = 0;;
        'l2: while (q_6242 < 2) {
            t_6250 = self.g_OVY_5830.get(q_6242);;
            let _ = t_6250.fill(0.0, f64::NAN, f64::NAN);
            i_2_9146 = 0;;
            'l3: while (i_2_9146 < 12) {
                'c3: {
                    w_6246 = S_6239.W_.r().get(i_2_9146);;
                    if (w_6246 < 0.002) {
                        break 'c3;
                    }
                    if !(self.g_OVT_5829.r().get(i_2_9146)).some() {
                        x_6243 = 0;;
                        'l4: while (x_6243 < 128) {
                            { let t0 = x_6243; let t1 = t_6250.get(t0); let t2 = (t1 + (w_6246 * -14.0)); t_6250.set(t0, t2);  };
                            x_6243 = x_6243 + 1;
                        }
                        break 'c3;
                    }
                    p_6247 = self.g_OVT_5829.r().at(i_2_9146).get(q_6242);;
                    x_3_9152 = 0;;
                    'l5: while (x_3_9152 < 128) {
                        { let t3 = x_3_9152; let t4 = t_6250.get(t3); let t5 = (t4 + (w_6246 * p_6247.get(x_3_9152))); t_6250.set(t3, t5);  };
                        x_3_9152 = x_3_9152 + 1;
                    }
                }
                i_2_9146 = i_2_9146 + 1;
            }
            dr_6249 = ((S_6239.op_.get() * (if (q_6242 != 0) { 0.8 } else { 1.3 })) + ((if (q_6242 != 0) { 400 } else { 0 }) as f64));;
            w_3_9150 = (if (q_6242 != 0) { M_6240.d[32].get() } else { M_6240.d[33].get() });;
            i_3_9147 = self.g_DD_4030.r().getf(w_3_9150);;
            x_4_9153 = 0;;
            'l6: while (x_4_9153 < 128) {
                y1_6245 = i64f(m::round((t_6250.get(x_4_9153) + (l_g_OVN_5754.get((i32i(i64f(m::floor(((x_4_9153 as f64) + dr_6249)))) & i32i(1023))) * 0.8))));;
                if (y1_6245 > 38) {
                    y1_6245 = 38;;
                }
                y_6244 = 0;; p_3_9155 = (x_4_9153 + 548);;
                'l7: while (y_6244 < y1_6245) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_3_9155)) <= i_3_9147) {
                        self.g_B_4029.r().set(p_3_9155, w_3_9150);;
                    }
                    y_6244 = y_6244 + 1; p_3_9155 = (p_3_9155 + 136);;
                }
                x_4_9153 = x_4_9153 + 1;
            }
            q_6242 = q_6242 + 1;
        }
    }

    fn f_FLOW_1068(&self, S_6847: &R<S8>, M_6848: &R<S32>) {
        let l_g_WL_5757 = self.g_WL_5757.sl();
        let l_g_WR_5758 = self.g_WR_5758.sl();
        let mut y_6849: i64 = 0;
        let mut a_6850: f64 = f64::NAN;
        let mut b_6851: f64 = f64::NAN;
        let mut p_6852: i64 = 0;
        let mut i_6853: i64 = 0;
        let mut q_6854: f64 = f64::NAN;
        let mut w_6855: f64 = f64::NAN;
        let mut f_6856: f64 = f64::NAN;
        let mut lo_6857: f64 = f64::NAN;
        let mut a_2_9472: i64 = 0;
        let mut b_2_9474: i64 = 0;
        let mut p_3_9477: i64 = 0;
        w_6855 = M_6848.d[22].get();
        f_6856 = S_6847.flo_.get();
        lo_6857 = m::max(0.0, (-f_6856));
        if (f_6856 < 0.0) {
            f_6856 = 0.0;;
        }
        y_6849 = 36;;
        'l1: while (y_6849 < 53) {
            'c1: {
                a_6850 = (self.g_WA_5755.at(0).get(y_6849) + ((self.g_WA_5755.at(1).get(y_6849) - self.g_WA_5755.at(0).get(y_6849)) * f_6856));;
                b_6851 = (self.g_WB_5756.at(0).get(y_6849) + ((self.g_WB_5756.at(1).get(y_6849) - self.g_WB_5756.at(0).get(y_6849)) * f_6856));;
                if ((lo_6857 > 0.02) && ((b_6851 - a_6850) > 1.0)) {
                    p_6852 = ((y_6849 * 136) + 548);;
                    i_6853 = 0.max(i64f(m::round(a_6850)));;
                    'l2: while (i_6853 < 128.min(i64f(m::round(b_6851)))) {
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6852 + i_6853))) < 2.31) {
                            self.g_B_4029.r().set((p_6852 + i_6853), M_6848.d[10].get());;
                        }
                        i_6853 = i_6853 + 1;
                    }
                    q_6854 = (lo_6857 * (if (y_6849 > 45) { ((9 + (4 * (y_6849 - 45))) as f64) } else { (if (y_6849 < 39) { 5.0 } else { (5.0 + (1.4 * m::sin(((y_6849 as f64) * 1.7)))) }) }));;
                    a_6850 = (a_6850 + q_6854);;
                    b_6851 = (b_6851 - (q_6854 * 0.8));;
                }
                l_g_WL_5757.set(y_6849, a_6850);;
                l_g_WR_5758.set(y_6849, b_6851);;
                if ((b_6851 - a_6850) < 0.6) {
                    break 'c1;
                }
                a_2_9472 = i64f(m::round(a_6850));;
                b_2_9474 = i64f(m::round(b_6851));;
                if (a_2_9472 < 0) {
                    a_2_9472 = 0;;
                }
                if (b_2_9474 > 128) {
                    b_2_9474 = 128;;
                }
                p_3_9477 = ((y_6849 * 136) + 548);;
                a_2_9472 = (a_2_9472 + p_3_9477);; b_2_9474 = (b_2_9474 + p_3_9477);;
                'l3: while (a_2_9472 < b_2_9474) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(a_2_9472)) < 2.31) {
                        self.g_B_4029.r().set(a_2_9472, w_6855);;
                    }
                    a_2_9472 = a_2_9472 + 1;
                }
            }
            y_6849 = y_6849 + 1;
        }
    }

    fn f_zsp_623_0(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S30>, x_4192: f64, y_4193: f64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8245: i64 = 0;
        let mut y_2_8246: i64 = 0;
        x_2_8245 = i64f(m::round(x_4192));;
        y_2_8246 = i64f(m::round(y_4193));;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8245 + i_4198), (y_2_8246 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_FARMOB_992(&self, S_6185: &R<S8>, k_6186: &R<S12>, M_6187: &R<S32>) {
        let mut i_6188: i64 = 0;
        let mut q_6189: i64 = 0;
        let mut u_6190: f64 = f64::NAN;
        let mut x_6191: f64 = f64::NAN;
        let mut y_6192: f64 = f64::NAN;
        let mut h_6193: f64 = f64::NAN;
        let mut f_6194: i64 = 0;
        let mut sp_6195: Arr<Sym> = <Arr<Sym>>::u();
        let mut m_6196: f64 = f64::NAN;
        m_6196 = self.g_PL_5739.atf(S_6185.sh_.get()).m_.get();
        {  let t0 = S_6185.mw_.get(); let t1 = (t0 - k_6186.dt_.get()); S_6185.mw_.set(t1);  };
        if (S_6185.mb_.get() < 0.0) {
            if (tr(m_6196) && (S_6185.mw_.get() < 0.0)) {
                S_6185.mb_.set(1e-7);;
                {  let t2 = ((if ((i32f({  let t3 = S_6185.mn_.get(); let n_ = t3 + 1.0; S_6185.mn_.set(n_); t3 }) & i32i(1)) != 0) { (-1) } else { 1 }) as f64); S_6185.md_.set(t2); };
                if (S_6185.wi_.get() == 4.0) {
                    S_6185.md_.set(1.0);;
                }
                S_6185.mw_.set((m_6196 + 9.0));;
            } else {
                return;
            }
        }
        {  let t4 = S_6185.mb_.get(); let t5 = (t4 + k_6186.dt_.get()); S_6185.mb_.set(t5);  };
        q_6189 = 0;;
        i_6188 = 0;;
        'l1: while (i_6188 < 5) {
            'c1: {
                x_6191 = ((134.0 + self.g_MB_5818.at(i_6188)[0]) - ((S_6185.mb_.get() * 14.0) * (if (S_6185.wi_.get() == 4.0) { 1.25 } else { 1.0 })));;
                if (x_6191 < -14.0) {
                    break 'c1;
                }
                q_6189 = 1;;
                if (x_6191 > 130.0) {
                    break 'c1;
                }
                u_6190 = ((((S_6185.mb_.get() * 1.55) * self.g_MB_5818.at(i_6188)[2]) + self.g_MB_5818.at(i_6188)[3]) % 1.0);;
                f_6194 = (if (u_6190 < 0.2) { 0 } else { (if (u_6190 < 0.36) { 1 } else { (if (u_6190 < 0.8) { 2 } else { 3 }) }) });;
                h_6193 = (if ((u_6190 > 0.24) && (u_6190 < 0.86)) { (((4.0 * (u_6190 - 0.24)) * (0.86 - u_6190)) / 0.3844) } else { 0.0 });;
                sp_6195 = self.g_MOBS_5817.atf(self.g_MB_5818.at(i_6188)[1]).get(f_6194);;
                y_6192 = (((if tr(self.g_MB_5818.at(i_6188)[1]) { ((40.0 + (1.4 * self.f_smooth01_150_3(x_6191, 60, 20))) - (1.2 * self.f_smooth01_150_3(x_6191, 60, 80))) } else { 37.6 }) - (h_6193 * (if tr(self.g_MB_5818.at(i_6188)[1]) { 3.4 } else { 2.0 }))) - (if tr(self.g_MB_5818.at(i_6188)[1]) { 0.6 } else { 0.0 }));;
                if (S_6185.md_.get() > 0.0) {
                    self.f_zsp_623_0(&sp_6195, &S_6185.MP_.get(), x_6191, (y_6192 - (sp_6195.len() as f64)), false);
                } else {
                    self.f_zsp_623_0(&sp_6195, &S_6185.MP_.get(), (118.0 - x_6191), (y_6192 - (sp_6195.len() as f64)), true);
                }
            }
            i_6188 = i_6188 + 1;
        }
        if !(q_6189 != 0) {
            S_6185.mb_.set(-1.0);;
        }
    }

    fn f_zsp_623_1(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S31>, x_4192: f64, y_4193: f64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8245: i64 = 0;
        let mut y_2_8246: i64 = 0;
        x_2_8245 = i64f(m::round(x_4192));;
        y_2_8246 = i64f(m::round(y_4193));;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8245 + i_4198), (y_2_8246 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_GALAHS_993(&self, S_6197: &R<S8>, k_6198: &R<S12>, M_6199: &R<S32>) {
        let mut i_6200: i64 = 0;
        let mut u_6201: f64 = f64::NAN;
        let mut v_6202: f64 = f64::NAN;
        let mut x_6203: f64 = f64::NAN;
        let mut y_6204: f64 = f64::NAN;
        let mut f_6205: i64 = 0;
        let mut dir_6206: i64 = 0;
        let mut q_6207: i64 = 0;
        if (S_6197.gb_.get() < 0.0) {
            {  let t0 = S_6197.gw_.get(); let t1 = (t0 - k_6198.dt_.get()); S_6197.gw_.set(t1);  };
            if (((S_6197.gw_.get() < 0.0) && tr(self.g_GALW_5748.getf(S_6197.wi_.get()))) && (S_6197.H_.get() < 2.0)) {
                S_6197.gb_.set(1e-7);;
                S_6197.gw_.set(24.0);;
            } else {
                return;
            }
        }
        {  let t2 = S_6197.gb_.get(); let t3 = (t2 + k_6198.dt_.get()); S_6197.gb_.set(t3);  };
        q_6207 = 0;;
        i_6200 = 0;;
        'l1: while (i_6200 < self.g_GF_5823.len()) {
            'c1: {
                u_6201 = (S_6197.gb_.get() - (self.g_GF_5823.at(i_6200)[0] * 0.055));;
                if (u_6201 > 13.0) {
                    break 'c1;
                }
                q_6207 = 1;;
                if (u_6201 < 0.0) {
                    break 'c1;
                }
                v_6202 = (if (u_6201 < 5.4) { (u_6201 * 17.0) } else { (if (u_6201 < 7.4) { (91.8 + ((17.0 * (2.0 / 3.141592653589793)) * m::sin((((u_6201 - 5.4) / 2.0) * 3.141592653589793)))) } else { (91.8 - ((u_6201 - 7.4) * 19.0)) }) });;
                x_6203 = (134.0 - v_6202);;
                y_6204 = (((25.0 + (self.g_GF_5823.at(i_6200)[1] * 0.9)) + (1.6 * m::sin(((u_6201 * 1.1) + ((i_6200 as f64) * 0.2))))) - (6.0 * self.f_smooth01_150_2(u_6201, 5.2, 7.6)));;
                f_6205 = (i32i(i64f(m::floor((((u_6201 + ((i_6200 as f64) * 0.13)) * 8.0) * (0.92 + (0.03 * (i_6200 as f64))))))) & i32i(3));;
                dir_6206 = (if (u_6201 < 6.1) { (-1) } else { (if (u_6201 > 6.7) { 1 } else { 0 }) });;
                if (dir_6206 != 0) {
                    self.f_zsp_623_1(&(if (dir_6206 > 0) { self.g_GSW_5821.clone() } else { self.g_GFR_5820.clone() }).get(f_6205), &S_6197.GP_.get(), (x_6203 - 3.0), (y_6204 - 2.0), (dir_6206 < 0));
                } else {
                    self.f_zsp_623_1(&self.g_GTN_5822.get(f_6205), &S_6197.GP_.get(), (x_6203 - 1.0), (y_6204 - 2.0), false);
                }
            }
            i_6200 = i_6200 + 1;
        }
        if !(q_6207 != 0) {
            S_6197.gb_.set(-1.0);;
        }
    }

    fn f_lay_966(&self, R_5979: &Ta<i16>, sh_5980: f64) {
        let l_g_LEN__5753 = self.g_LEN__5753.sl();
        let mut i_5981: i64 = 0;
        let mut n_5982: i64 = 0;
        let mut y_5983: i64 = 0;
        let mut a_5984: i64 = 0;
        let mut b_5985: i64 = 0;
        let mut p_5986: i64 = 0;
        let mut m_5987: i64 = 0;
        let mut s_5988: i64 = 0;
        let mut b_2_9047: i64 = 0;
        n_5982 = R_5979.len();
        i_5981 = 0;;
        'l1: while (i_5981 < n_5982) {
            y_5983 = R_5979.geti(i_5981);;
            s_5988 = i64f(m::round((sh_5980 * l_g_LEN__5753.get(y_5983))));;
            a_5984 = (R_5979.geti((i_5981 + 1)) + s_5988);;
            b_5985 = R_5979.geti((i_5981 + 2));;
            b_2_9047 = (if (b_5985 >= 128) { 128 } else { (b_5985 + s_5988) });;
            if (a_5984 < 0) {
                a_5984 = 0;;
            }
            if (b_2_9047 > 128) {
                b_2_9047 = 128;;
            }
            m_5987 = R_5979.geti((i_5981 + 3));;
            p_5986 = ((y_5983 * 136) + 548);;
            a_5984 = (a_5984 + p_5986);; b_2_9047 = (b_2_9047 + p_5986);;
            'l2: while (a_5984 < b_2_9047) {
                self.g_B_4029.r().seti(a_5984, m_5987);;
                a_5984 = a_5984 + 1;
            }
            i_5981 = (i_5981 + 4);;
        }
    }

    fn f_P3_978(&self, i_6025: i64, x_6026: f64, y_6027: f64, r_6028: f64) {
        let l_g_CX_5797 = self.g_CX_5797.sl();
        let l_g_CY_5798 = self.g_CY_5798.sl();
        let l_g_CR_5799 = self.g_CR_5799.sl();
        l_g_CX_5797.set(i_6025, (self.g_TX_5790.get() + (x_6026 * self.g_TF_5791.get())));;
        l_g_CY_5798.set(i_6025, y_6027);;
        l_g_CR_5799.set(i_6025, r_6028);;
    }

    fn f_CHAIN_977(&self, n_6015: i64, m_6016: f64) {
        let l_g_CX_5797 = self.g_CX_5797.sl();
        let l_g_CY_5798 = self.g_CY_5798.sl();
        let l_g_CR_5799 = self.g_CR_5799.sl();
        let mut i_6017: i64 = 0;
        let mut a_6018: i64 = 0;
        let mut b_6019: i64 = 0;
        let mut dx_6020: f64 = f64::NAN;
        let mut dy_6021: f64 = f64::NAN;
        let mut d_6022: f64 = f64::NAN;
        let mut c_6023: i64 = 0;
        let mut q_6024: f64 = f64::NAN;
        let mut i_2_9064: i64 = 0;
        c_6023 = 0;
        i_6017 = 0;;
        'l1: while (i_6017 < n_6015) {
            a_6018 = (if (i_6017 != 0) { (i_6017 - 1) } else { 0 });;
            b_6019 = (if (i_6017 < (n_6015 - 1)) { (i_6017 + 1) } else { i_6017 });;
            dx_6020 = (l_g_CX_5797.get(b_6019) - l_g_CX_5797.get(a_6018));;
            dy_6021 = (l_g_CY_5798.get(b_6019) - l_g_CY_5798.get(a_6018));;
            d_6022 = { let t0 = m::sqrt(((dx_6020 * dx_6020) + (dy_6021 * dy_6021))); if tr(t0) { t0 } else { 1.0 } };;
            q_6024 = l_g_CR_5799.get(i_6017);;
            self.g_QP_5796.at(i_6017).set(0, (l_g_CX_5797.get(i_6017) - ((dy_6021 / d_6022) * q_6024)));;
            self.g_QP_5796.at(i_6017).set(1, (l_g_CY_5798.get(i_6017) + ((dx_6020 / d_6022) * q_6024)));;
            self.g_QP_5796.at((((2 * n_6015) - 1) - i_6017)).set(0, (l_g_CX_5797.get(i_6017) + ((dy_6021 / d_6022) * q_6024)));;
            self.g_QP_5796.at((((2 * n_6015) - 1) - i_6017)).set(1, (l_g_CY_5798.get(i_6017) - ((dx_6020 / d_6022) * q_6024)));;
            i_6017 = i_6017 + 1;
        }
        self.f_zp_619(&self.g_QP_5796.slice(0.0, ((2 * n_6015) as f64)), m_6016);
        i_2_9064 = 0;;
        'l2: while (i_2_9064 < n_6015) {
            if (l_g_CR_5799.get(i_2_9064) >= 1.2) {
                self.f_ze_618(l_g_CX_5797.get(i_2_9064), l_g_CY_5798.get(i_2_9064), (l_g_CR_5799.get(i_2_9064) - 0.3), (l_g_CR_5799.get(i_2_9064) - 0.3), m_6016);
            } else {
                self.f_zs_616_0(i64f(m::round(l_g_CX_5797.get(i_2_9064))), i64f(m::round(l_g_CY_5798.get(i_2_9064))), m_6016);
            }
            i_2_9064 = i_2_9064 + 1;
        }
    }

    fn f_LEG_981(&self, hx_6052: f64, hy_6053: f64, fx_6054: f64, fy_6055: f64, fa_6056: f64, z_6057: f64, m_6058: f64, md_6059: f64, near_6060: i64) {
        let l_g_CX_5797 = self.g_CX_5797.sl();
        let l_g_CY_5798 = self.g_CY_5798.sl();
        let mut a_6061: f64 = f64::NAN;
        let mut b_6062: f64 = f64::NAN;
        let mut x_6063: f64 = f64::NAN;
        let mut y_6064: f64 = f64::NAN;
        let mut d_6065: f64 = f64::NAN;
        let mut q_6066: f64 = f64::NAN;
        let mut h_6067: f64 = f64::NAN;
        let mut kx_6068: f64 = f64::NAN;
        let mut ky_6069: f64 = f64::NAN;
        let mut tx_6070: f64 = f64::NAN;
        let mut ty_6071: f64 = f64::NAN;
        let mut d_2_9072: f64 = f64::NAN;
        a_6061 = (5.4 * z_6057);
        b_6062 = (6.4 * z_6057);
        x_6063 = (fx_6054 - hx_6052);
        y_6064 = (fy_6055 - hy_6053);
        d_6065 = m::sqrt(((x_6063 * x_6063) + (y_6064 * y_6064)));
        if (d_6065 > ((a_6061 + b_6062) - 0.05)) {
            d_6065 = ((a_6061 + b_6062) - 0.05);;
        }
        if (d_6065 < 1.6) {
            d_6065 = 1.6;;
        }
        q_6066 = ((((a_6061 * a_6061) - (b_6062 * b_6062)) + (d_6065 * d_6065)) / (2.0 * d_6065));;
        h_6067 = m::sqrt(m::max(0.0, ((a_6061 * a_6061) - (q_6066 * q_6066))));;
        d_2_9072 = m::max(0.1, m::sqrt(((x_6063 * x_6063) + (y_6064 * y_6064))));;
        kx_6068 = ((hx_6052 + ((x_6063 / d_2_9072) * q_6066)) + ((h_6067 * y_6064) / d_2_9072));;
        ky_6069 = ((hy_6053 + ((y_6064 / d_2_9072) * q_6066)) - ((h_6067 * x_6063) / d_2_9072));;
        tx_6070 = (fx_6054 + ((m::cos(fa_6056) * 6.6) * z_6057));;
        ty_6071 = (fy_6055 + ((m::sin(fa_6056) * 6.6) * z_6057));;
        self.f_P3_978(0, kx_6068, ky_6069, (1.7 * z_6057));
        self.f_P3_978(1, fx_6054, fy_6055, (0.9 * z_6057));
        self.f_CHAIN_977(2, m_6058);
        self.f_zl_621_3((self.g_TX_5790.get() + (fx_6054 * self.g_TF_5791.get())), fy_6055, (self.g_TX_5790.get() + (tx_6070 * self.g_TF_5791.get())), ty_6071, md_6059, (if (z_6057 > 0.8) { 2 } else { 1 }));
        if (z_6057 > 0.8) {
            self.f_zs_616_0(i64f(m::round((self.g_TX_5790.get() + (fx_6054 * self.g_TF_5791.get())))), i64f(m::round((fy_6055 - 1.0))), m_6058);
        }
        self.f_P3_978(0, hx_6052, hy_6053, (3.5 * z_6057));
        self.f_P3_978(1, ((hx_6052 + kx_6068) / 2.0), (((hy_6053 + ky_6069) / 2.0) + 0.3), (3.2 * z_6057));
        self.f_P3_978(2, kx_6068, ky_6069, (1.9 * z_6057));
        self.f_CHAIN_977(3, m_6058);
        if (near_6060 != 0) {
            self.f_P3_978(0, (hx_6052 + (1.6 * z_6057)), (hy_6053 - (3.6 * z_6057)), 0.5);
            self.f_P3_978(1, (kx_6068 + (0.6 * z_6057)), (ky_6069 - (1.6 * z_6057)), 0.5);
            self.f_P3_978(2, (kx_6068 + (1.3 * z_6057)), (ky_6069 + (0.8 * z_6057)), 0.5);
            self.f_zl_621_3(l_g_CX_5797.get(0), l_g_CY_5798.get(0), l_g_CX_5797.get(1), l_g_CY_5798.get(1), md_6059, 1);
            self.f_zl_621_3(l_g_CX_5797.get(1), l_g_CY_5798.get(1), l_g_CX_5797.get(2), l_g_CY_5798.get(2), md_6059, 1);
        }
    }

    fn f_ARM_980(&self, sx_6038: f64, sy_6039: f64, hx_6040: f64, hy_6041: f64, z_6042: f64, m_6043: f64, tip_6044: f64) {
        let mut x_6045: f64 = f64::NAN;
        let mut y_6046: f64 = f64::NAN;
        let mut d_6047: f64 = f64::NAN;
        let mut a_6048: f64 = f64::NAN;
        let mut h_6049: f64 = f64::NAN;
        let mut ex_6050: f64 = f64::NAN;
        let mut ey_6051: f64 = f64::NAN;
        let mut d_2_9071: f64 = f64::NAN;
        x_6045 = (hx_6040 - sx_6038);
        y_6046 = (hy_6041 - sy_6039);
        d_6047 = m::sqrt(((x_6045 * x_6045) + (y_6046 * y_6046)));
        a_6048 = (2.9 * z_6042);
        if (d_6047 > ((2.0 * a_6048) - 0.05)) {
            d_6047 = ((2.0 * a_6048) - 0.05);;
        }
        h_6049 = m::sqrt(m::max(0.0, ((a_6048 * a_6048) - ((d_6047 * d_6047) / 4.0))));;
        d_2_9071 = m::max(0.1, m::sqrt(((x_6045 * x_6045) + (y_6046 * y_6046))));;
        ex_6050 = ((sx_6038 + (x_6045 / 2.0)) - (((y_6046 / d_2_9071) * h_6049) * 0.8));;
        ey_6051 = ((sy_6039 + (y_6046 / 2.0)) + ((((x_6045 / d_2_9071) * h_6049) * 0.8) * (if (x_6045 > 0.0) { 1.0 } else { 0.4 })));;
        self.f_zl_621_3((self.g_TX_5790.get() + (sx_6038 * self.g_TF_5791.get())), sy_6039, (self.g_TX_5790.get() + (ex_6050 * self.g_TF_5791.get())), ey_6051, m_6043, (if (z_6042 > 0.8) { 2 } else { 1 }));
        self.f_zl_621_3((self.g_TX_5790.get() + (ex_6050 * self.g_TF_5791.get())), ey_6051, (self.g_TX_5790.get() + (hx_6040 * self.g_TF_5791.get())), hy_6041, m_6043, (if (z_6042 > 0.8) { 2 } else { 1 }));
        self.f_zs_616_0(i64f(m::round((self.g_TX_5790.get() + (hx_6040 * self.g_TF_5791.get())))), i64f(m::round(hy_6041)), tip_6044);
    }

    fn f_zsp_623_2(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S51>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8245: i64 = 0;
        let mut y_2_8246: i64 = 0;
        x_2_8245 = x_4192;;
        y_2_8246 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8245 + i_4198), (y_2_8246 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_POUCH_983(&self, a_6112: &R<S37>, S_6113: &R<S8>, M_6114: &R<S32>, m_6115: &R<S47>, c_6116: f64, sn_6117: f64, by_6118: f64, bl_6119: f64, z_6120: f64) {
        let l_g_CX_5797 = self.g_CX_5797.sl();
        let l_g_CY_5798 = self.g_CY_5798.sl();
        let mut J_6121: R<S29> = <R<S29>>::u();
        let mut v_6122: f64 = f64::NAN;
        let mut w_6123: f64 = f64::NAN;
        let mut x_6124: f64 = f64::NAN;
        let mut y_6125: f64 = f64::NAN;
        let mut P_6126: R<S51> = <R<S51>>::u();
        let mut f_6127: bool = false;
        let mut bob_6128: i64 = 0;
        let mut X_6129: f64 = f64::NAN;
        let mut sp_6130: Arr<Sym> = <Arr<Sym>>::u();
        let mut sp_2_9095: Arr<Sym> = <Arr<Sym>>::u();
        let mut sp_3_9096: Arr<Sym> = <Arr<Sym>>::u();
        J_6121 = S_6113.J_.get();
        v_6122 = 0.42;
        w_6123 = (3.6 * z_6120);
        x_6124 = (((c_6116 * bl_6119) * v_6122) + (sn_6117 * w_6123));
        y_6125 = ((by_6118 - ((sn_6117 * bl_6119) * v_6122)) + (c_6116 * w_6123));
        P_6126 = { let t0: f64 = M_6114.d[34].get(); let t1: f64 = M_6114.d[34].get(); let t2: f64 = M_6114.d[25].get(); let t3: f64 = M_6114.d[26].get(); let t4: f64 = M_6114.d[35].get(); R::new(S51 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) };
        f_6127 = (self.g_TF_5791.get() < 0.0);
        bob_6128 = (if (J_6121.st_.get() == 1.0) { i64f(m::round(((0.6 * m::sin((S_6113.T_.get() * 1.1))) - 0.2))) } else { 0 });
        X_6129 = (self.g_TX_5790.get() + (x_6124 * self.g_TF_5791.get()));
        a_6112.px_.set(X_6129);;
        a_6112.py_.set(y_6125);;
        if (((J_6121.st_.get() == 1.0) && (a_6112.P_.r().get(0) < 0.4)) && (a_6112.hp_.get() < 0.0)) {
            sp_6130 = self.g_JOEY_5806.s1_.get();;
            self.f_zsp_623_2(&sp_6130, &P_6126, i64f(m::round((if f_6127 { (X_6129 - 4.0) } else { X_6129 }))), i64f(m::round(((y_6125 - 4.0) - (bob_6128 as f64)))), f_6127);
        } else {
            if (J_6121.st_.get() == 1.0) {
                self.f_zsp_623_2(&self.g_JOEY_5806.s1_.r().slice(0.0, 4.0), &P_6126, i64f(m::round((if f_6127 { (X_6129 - 3.0) } else { (X_6129 - 1.0) }))), i64f(m::round((y_6125 - 3.0))), f_6127);
            } else {
                if (J_6121.st_.get() == 2.0) {
                    sp_2_9095 = self.g_JOEY_5806.s2_.get();;
                    self.f_zsp_623_2(&sp_2_9095, &P_6126, i64f(m::round((if f_6127 { (X_6129 - 5.0) } else { (X_6129 + 1.0) }))), i64f(m::round(((y_6125 - 4.0) + (J_6121.u_.get() * 3.0)))), f_6127);
                } else {
                    if (J_6121.st_.get() == 4.0) {
                        sp_3_9096 = (if (J_6121.u_.get() < 0.5) { self.g_JOEY_5806.d_.get() } else { self.g_JOEY_5806.d2_.get() });;
                        self.f_zsp_623_2(&sp_3_9096, &P_6126, i64f(m::round((if f_6127 { (X_6129 - 4.0) } else { X_6129 }))), i64f(m::round(((y_6125 - 3.0) - ((if (J_6121.u_.get() < 0.5) { 1 } else { 0 }) as f64)))), f_6127);
                    }
                }
            }
        }
        self.f_P3_978(0, ((x_6124 - ((2.4 * z_6120) * c_6116)) - (0.6 * z_6120)), ((y_6125 + ((2.4 * z_6120) * sn_6117)) - 0.4), (1.7 * z_6120));
        self.f_P3_978(1, (x_6124 - (0.4 * z_6120)), (y_6125 + (0.6 * z_6120)), (1.7 * z_6120));
        self.f_CHAIN_977(2, m_6115.d[2].get());
        self.f_zl_621_3(l_g_CX_5797.get(0), (l_g_CY_5798.get(0) - (1.6 * z_6120)), (l_g_CX_5797.get(1) + ((if f_6127 { (-1.4) } else { 1.4 }) * z_6120)), (l_g_CY_5798.get(1) - (1.2 * z_6120)), m_6115.d[1].get(), 1);
    }

    fn f_zr_617_4(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8229: i64 = 0;
        let mut y_2_8230: i64 = 0;
        x_2_8229 = x_4145;;
        y_2_8230 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_8229 + i_4151), (y_2_8230 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621_4(&self, x0_4174: f64, y0_4175: f64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: f64 = f64::NAN;
        th_2_8241 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - y0_4175))))));
        o_4181 = ((th_2_8241 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round(((y0_4175 + (((y1_4177 - y0_4175) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_4(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_EAR_979(&self, x_6029: f64, y_6030: f64, a_6031: f64, l_6032: f64, w_6033: f64, m_6034: f64, li_6035: f64) {
        let mut c_6036: f64 = f64::NAN;
        let mut s_6037: f64 = f64::NAN;
        c_6036 = m::cos(a_6031);
        s_6037 = (-m::sin(a_6031));
        self.f_zp_619(&Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(x_6029 - ((s_6037 * w_6033) * 0.6)), (y_6030 + ((c_6036 * w_6033) * 0.6))]), Arr::<f64>::of(vec![((x_6029 + ((c_6036 * l_6032) * 0.55)) - (s_6037 * w_6033)), ((y_6030 + ((s_6037 * l_6032) * 0.55)) + (c_6036 * w_6033))]), Arr::<f64>::of(vec![(x_6029 + (c_6036 * l_6032)), (y_6030 + (s_6037 * l_6032))]), Arr::<f64>::of(vec![((x_6029 + ((c_6036 * l_6032) * 0.55)) + (s_6037 * w_6033)), ((y_6030 + ((s_6037 * l_6032) * 0.55)) - (c_6036 * w_6033))]), Arr::<f64>::of(vec![(x_6029 + ((s_6037 * w_6033) * 0.6)), (y_6030 - ((c_6036 * w_6033) * 0.6))])]), m_6034);
        self.f_zl_621_4(x_6029, y_6030, (x_6029 + ((c_6036 * l_6032) * 0.92)), (y_6030 + ((s_6037 * l_6032) * 0.92)), m_6034, f64::NAN);
        if !li_6035.is_nan() {
            self.f_zs_616_0(i64f(m::round((x_6029 + ((c_6036 * l_6032) * 0.4)))), i64f(m::round((y_6030 + ((s_6037 * l_6032) * 0.4)))), li_6035);
            if (l_6032 > 4.0) {
                self.f_zs_616_0(i64f(m::round((x_6029 + ((c_6036 * l_6032) * 0.65)))), i64f(m::round((y_6030 + ((s_6037 * l_6032) * 0.65)))), li_6035);
            }
        }
    }

    fn f_zsp_623_3(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S47>, x_4192: i64, y_4193: f64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8245: i64 = 0;
        let mut y_2_8246: i64 = 0;
        x_2_8245 = x_4192;;
        y_2_8246 = i64f(m::round(y_4193));;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8245 + i_4198), (y_2_8246 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_ROO_982(&self, a_6072: &R<S37>, S_6073: &R<S8>, M_6074: &R<S32>) {
        let l_g_HK_5794 = self.g_HK_5794.sl();
        let l_g_CY_5798 = self.g_CY_5798.sl();
        let l_g_CX_5797 = self.g_CX_5797.sl();
        let mut s_6075: R<S41> = <R<S41>>::u();
        let mut P_6076: Ta<f64> = <Ta<f64>>::u();
        let mut z_6077: f64 = f64::NAN;
        let mut m_6078: R<S47> = <R<S47>>::u();
        let mut G_6079: f64 = f64::NAN;
        let mut ly_6080: f64 = f64::NAN;
        let mut hp_6081: bool = false;
        let mut u_6082: f64 = f64::NAN;
        let mut pit_6083: f64 = f64::NAN;
        let mut hh_6084: f64 = f64::NAN;
        let mut ta_6085: f64 = f64::NAN;
        let mut by_6087: f64 = f64::NAN;
        let mut lift_6088: i64 = 0;
        let mut fx_6089: f64 = f64::NAN;
        let mut fy_6090: f64 = f64::NAN;
        let mut fa_6091: f64 = f64::NAN;
        let mut i_6092: i64 = 0;
        let mut c_6093: f64 = f64::NAN;
        let mut sn_6094: f64 = f64::NAN;
        let mut x_6095: f64 = f64::NAN;
        let mut y_6096: f64 = f64::NAN;
        let mut cx_6097: f64 = f64::NAN;
        let mut cy_6098: f64 = f64::NAN;
        let mut na_6099: f64 = f64::NAN;
        let mut hx1_6100: f64 = f64::NAN;
        let mut hy1_6101: f64 = f64::NAN;
        let mut k_6102: f64 = f64::NAN;
        let mut hd_6103: R<S49> = <R<S49>>::u();
        let mut sp_6104: Arr<Sym> = <Arr<Sym>>::u();
        let mut e_6105: bool = false;
        let mut w_6106: f64 = f64::NAN;
        let mut v_6107: f64 = f64::NAN;
        let mut r_6108: [f64; 4] = <[f64; 4]>::u();
        let mut bl_6109: f64 = f64::NAN;
        let mut q_6110: f64 = f64::NAN;
        let mut big_6111: bool = false;
        let mut u_2_9073: i64 = 0;
        let mut lift_2_9074: f64 = f64::NAN;
        let mut q_3_9076: f64 = f64::NAN;
        let mut q_4_9077: f64 = f64::NAN;
        let mut q_5_9078: f64 = f64::NAN;
        let mut q_6_9079: f64 = f64::NAN;
        let mut q_7_9080: f64 = f64::NAN;
        let mut q_8_9081: f64 = f64::NAN;
        let mut q_9_9082: f64 = f64::NAN;
        let mut q_10_9083: f64 = f64::NAN;
        let mut v_2_9084: f64 = f64::NAN;
        let mut v_3_9085: i64 = 0;
        let mut x_2_9086: f64 = f64::NAN;
        let mut x_3_9087: f64 = f64::NAN;
        let mut y_2_9088: f64 = f64::NAN;
        let mut y_3_9089: f64 = f64::NAN;
        let mut i_2_9090: f64 = f64::NAN;
        let mut w_3_9092: f64 = f64::NAN;
        let mut w_4_9093: f64 = f64::NAN;
        let mut hd_2_9094: R<S50> = <R<S50>>::u();
        s_6075 = self.g_SPEC_5785.dg(a_6072.id_.get());
        P_6076 = a_6072.P_.get();
        z_6077 = s_6075.z_.get();
        m_6078 = self.g_RMAT_5789.r().get((a_6072.id_.get().0 as f64));
        G_6079 = a_6072.gyv_.get();
        ly_6080 = P_6076.get(0);
        hp_6081 = (a_6072.hp_.get() >= 0.0);
        u_6082 = a_6072.hp_.get();
        pit_6083 = P_6076.get(1);
        hh_6084 = (P_6076.get(2) * z_6077);
        ta_6085 = P_6076.get(11);
        lift_6088 = 0;
        fa_6091 = 0.0;
        na_6099 = P_6076.get(3);
        k_6102 = P_6076.get(4);
        r_6108 = s_6075.r_.get();
        bl_6109 = ((s_6075.bl_.get() * z_6077) * (1.0 + (0.16 * a_6072.dz_.get())));
        big_6111 = (z_6077 > 0.8);
        self.g_TX_5790.set(a_6072.x_.get());;
        self.g_TF_5791.set((if (m::abs(a_6072.fs_.get()) < 0.4) { (if (a_6072.fs_.get() < 0.0) { (-0.4) } else { 0.4 }) } else { a_6072.fs_.get() }));;
        by_6087 = (G_6079 - hh_6084);;
        fx_6089 = (((-1.6) * z_6077) + (P_6076.get(12) * z_6077));;
        fy_6090 = ((G_6079 - 0.4) - a_6072.cl_.get());;
        if hp_6081 {
            q_6110 = a_6072.hw_.get();;
            self.f_HOPAT_975(u_6082);
            lift_2_9074 = (l_g_HK_5794.get(6) * a_6072.hh_.get());;
            pit_6083 = (pit_6083 + ((l_g_HK_5794.get(4) - pit_6083) * q_6110));;
            ta_6085 = (ta_6085 + ((l_g_HK_5794.get(5) - ta_6085) * q_6110));;
            by_6087 = ((G_6079 - lift_2_9074) - (hh_6084 + ((((l_g_HK_5794.get(2) * z_6077) + 1.0) - hh_6084) * q_6110)));;
            fx_6089 = (fx_6089 + (((l_g_HK_5794.get(1) * z_6077) - fx_6089) * q_6110));;
            fa_6091 = (l_g_HK_5794.get(3) * q_6110);;
            if (u_6082 < 0.24) {
                fy_6090 = ((G_6079 - 0.4) - ((fa_6091 * 3.0) * z_6077));;
            } else {
                if (u_6082 < 0.86) {
                    fy_6090 = m::min(G_6079, (by_6087 + (l_g_HK_5794.get(2) * z_6077)));;
                } else {
                    fy_6090 = (G_6079 - 0.4);;
                }
            }
        }
        if (ly_6080 > 0.02) {
            by_6087 = (by_6087 + (((G_6079 - ((3.4 - (0.5 * a_6072.dz_.get())) * z_6077)) - by_6087) * ly_6080));;
            pit_6083 = (pit_6083 + (((0.24 - pit_6083) * ly_6080) * 0.85));;
            fx_6089 = (fx_6089 + (((5.4 * z_6077) - fx_6089) * ly_6080));;
            fy_6090 = G_6079;;
        }
        c_6093 = m::cos(pit_6083);;
        sn_6094 = m::sin(pit_6083);;
        cx_6097 = (c_6093 * bl_6109);;
        cy_6098 = (by_6087 - (sn_6094 * bl_6109));;
        a_6072.cx_.set((cx_6097 * self.g_TF_5791.get()));;
        a_6072.cy_.set(cy_6098);;
        a_6072.by_.set(by_6087);;
        q_3_9076 = self.f_clamp_2_1(ta_6085, 0.0, 1.2);;
        v_6107 = (s_6075.tl_.get() * z_6077);;
        x_6095 = (if hp_6081 { ((l_g_HK_5794.get(6) * 1.4) - 0.4) } else { 0.0 });;
        self.f_P3_978(0, ((-2.6) * z_6077), (by_6087 + (1.4 * z_6077)), (s_6075.tw_.get() * z_6077));
        self.f_P3_978(1, (((-6.4) - q_3_9076) * z_6077), ((((by_6087 + (3.4 * z_6077)) * (1.0 - q_3_9076)) + ((by_6087 - (0.2 * z_6077)) * q_3_9076)) + ((((G_6079 - by_6087) - (6.0 * z_6077)) * 0.3) * (1.0 - q_3_9076))), ((s_6075.tw_.get() * 0.78) * z_6077));
        self.f_P3_978(2, (((-v_6107) * 0.74) - (a_6072.ct_.get() * 0.7)), (((G_6079 - 1.4) * (1.0 - q_3_9076)) + ((by_6087 - ((1.2 + x_6095) * z_6077)) * q_3_9076)), ((s_6075.tw_.get() * 0.5) * z_6077));
        self.f_P3_978(3, ((-v_6107) - a_6072.ct_.get()), (((G_6079 - 0.5) * (1.0 - q_3_9076)) + ((by_6087 - ((0.4 + (2.0 * x_6095)) * z_6077)) * q_3_9076)), 0.4);
        if (l_g_CY_5798.get(1) > (G_6079 - 1.0)) {
            l_g_CY_5798.set(1, (G_6079 - 1.0));;
        }
        self.f_CHAIN_977(4, m_6078.d[0].get());
        if big_6111 {
            self.f_zl_621_3(l_g_CX_5797.get(1), (l_g_CY_5798.get(1) + 1.0), l_g_CX_5797.get(2), (l_g_CY_5798.get(2) + 0.4), m_6078.d[1].get(), 1);
        }
        if (a_6072.id_.get() == Sym(68)) {
            self.f_zs_616_0(i64f(m::round(l_g_CX_5797.get(3))), i64f(m::round(l_g_CY_5798.get(3))), m_6078.d[2].get());
            self.f_zl_621_3(l_g_CX_5797.get(2), l_g_CY_5798.get(2), l_g_CX_5797.get(3), l_g_CY_5798.get(3), m_6078.d[2].get(), 1);
        }
        if (ly_6080 < 0.5) {
            self.f_LEG_981((0.8 * z_6077), (by_6087 + (0.6 * z_6077)), (fx_6089 + (1.4 * z_6077)), fy_6090, fa_6091, z_6077, m_6078.d[1].get(), m_6078.d[1].get(), 0);
        }
        q_4_9077 = P_6076.get(13);;
        y_6096 = (cy_6098 + (P_6076.get(10) * z_6077));;
        self.f_ARM_980((cx_6097 - (0.4 * z_6077)), (cy_6098 + (1.4 * z_6077)), (cx_6097 + (P_6076.get(9) * z_6077)), (y_6096 + (((G_6079 - 0.6) - y_6096) * q_4_9077)), z_6077, m_6078.d[1].get(), m_6078.d[1].get());
        q_5_9078 = (1.0 - (0.24 * a_6072.dz_.get()));;
        self.f_P3_978(0, 0.0, by_6087, ((r_6108[0] * z_6077) * q_5_9078));
        self.f_P3_978(1, (((c_6093 * bl_6109) * 0.4) + ((sn_6094 * 0.5) * z_6077)), ((by_6087 - ((sn_6094 * bl_6109) * 0.4)) + ((c_6093 * 0.6) * z_6077)), ((r_6108[1] * z_6077) * q_5_9078));
        self.f_P3_978(2, ((c_6093 * bl_6109) * 0.76), (by_6087 - ((sn_6094 * bl_6109) * 0.76)), ((r_6108[2] * z_6077) * q_5_9078));
        self.f_P3_978(3, cx_6097, cy_6098, (r_6108[3] * z_6077));
        self.f_CHAIN_977(4, m_6078.d[0].get());
        q_6_9079 = (if big_6111 { (1.1 * z_6077) } else { 0.6 });;
        i_6092 = 0;;
        'l1: while (i_6092 < 3) {
            v_2_9084 = vg(&([0.34, 0.66, 0.98]), i_6092);;
            w_6106 = (((if (i_6092 == 0) { r_6108[1] } else { (if (i_6092 == 1) { r_6108[2] } else { r_6108[3] }) }) * z_6077) - q_6_9079);;
            self.f_P3_978(i_6092, (((c_6093 * bl_6109) * v_2_9084) + (sn_6094 * w_6106)), ((by_6087 - ((sn_6094 * bl_6109) * v_2_9084)) + (c_6093 * w_6106)), q_6_9079);
            i_6092 = i_6092 + 1;
        }
        self.f_CHAIN_977(3, m_6078.d[2].get());
        if (a_6072.id_.get() == Sym(89)) {
            self.f_POUCH_983(&a_6072, &S_6073, &M_6074, &m_6078, c_6093, sn_6094, by_6087, bl_6109, z_6077);
        }
        if (ly_6080 < 0.5) {
            self.f_LEG_981(0.0, (by_6087 + (0.4 * z_6077)), fx_6089, fy_6090, fa_6091, z_6077, m_6078.d[0].get(), m_6078.d[1].get(), 1);
        } else {
            q_7_9080 = (1.0 - (0.2 * a_6072.dz_.get()));;
            self.f_P3_978(0, 0.0, (by_6087 + 0.4), ((3.6 * z_6077) * q_7_9080));
            self.f_P3_978(1, (3.6 * z_6077), (by_6087 - (0.2 * z_6077)), ((3.0 * z_6077) * q_7_9080));
            self.f_CHAIN_977(2, m_6078.d[0].get());
            self.f_zl_621_3((self.g_TX_5790.get() + ((3.0 * z_6077) * self.g_TF_5791.get())), (by_6087 + (3.0 * z_6077)), (self.g_TX_5790.get() + ((6.4 * z_6077) * self.g_TF_5791.get())), (by_6087 + (0.6 * z_6077)), m_6078.d[1].get(), 1);
            self.f_zl_621_3((self.g_TX_5790.get() + ((1.6 * z_6077) * self.g_TF_5791.get())), G_6079, (self.g_TX_5790.get() + (((9.6 + (3.0 * a_6072.dz_.get())) * z_6077) * self.g_TF_5791.get())), G_6079, m_6078.d[1].get(), (if big_6111 { 2 } else { 1 }));
            if (a_6072.dz_.get() > 0.4) {
                self.f_zl_621_3((self.g_TX_5790.get() + ((3.0 * z_6077) * self.g_TF_5791.get())), (G_6079 - 1.6), (self.g_TX_5790.get() + ((11.0 * z_6077) * self.g_TF_5791.get())), (G_6079 - 2.4), m_6078.d[0].get(), 1);
                self.f_zl_621_3((self.g_TX_5790.get() + ((8.0 * z_6077) * self.g_TF_5791.get())), (G_6079 - 2.2), (self.g_TX_5790.get() + ((12.0 * z_6077) * self.g_TF_5791.get())), (G_6079 - 2.6), m_6078.d[1].get(), 1);
            }
        }
        q_8_9081 = ((s_6075.nl_.get() * z_6077) * (1.0 + ((if (a_6072.id_.get() == Sym(84)) { 0.6 } else { 0.2 }) * P_6076.get(13))));;
        hx1_6100 = (cx_6097 + (m::cos(na_6099) * q_8_9081));;
        hy1_6101 = (cy_6098 - (m::sin(na_6099) * q_8_9081));;
        self.f_P3_978(0, (cx_6097 - 0.2), cy_6098, ((r_6108[3] - 0.2) * z_6077));
        self.f_P3_978(1, hx1_6100, hy1_6101, (s_6075.nw_.get() * z_6077));
        self.f_CHAIN_977(2, m_6078.d[0].get());
        self.f_zl_621_3((self.g_TX_5790.get() + ((cx_6097 + (((sn_6094 * r_6108[3]) * z_6077) * 0.8)) * self.g_TF_5791.get())), (cy_6098 + (((c_6093 * r_6108[3]) * z_6077) * 0.6)), (self.g_TX_5790.get() + ((hx1_6100 + (((m::sin(na_6099) * s_6075.nw_.get()) * z_6077) * 0.7)) * self.g_TF_5791.get())), (hy1_6101 + (((m::cos(na_6099) * s_6075.nw_.get()) * z_6077) * 0.7)), m_6078.d[2].get(), 1);
        q_9_9082 = P_6076.get(13);;
        y_2_9088 = (cy_6098 + (P_6076.get(8) * z_6077));;
        self.f_ARM_980(cx_6097, (cy_6098 + (1.8 * z_6077)), (cx_6097 + (P_6076.get(7) * z_6077)), (y_2_9088 + (((G_6079 - 0.4) - y_2_9088) * q_9_9082)), z_6077, m_6078.d[0].get(), m_6078.d[1].get());
        hd_6103 = self.g_HEAD_5784.dg(a_6072.id_.get());;
        hd_2_9094 = (if (k_6102 < (-0.4)) { hd_6103.u_.get() } else { (if (k_6102 < 0.5) { hd_6103.l_.get() } else { hd_6103.d_.get() }) });;
        sp_6104 = hd_2_9094._0_.get();;
        e_6105 = (self.g_TF_5791.get() > 0.0);;
        x_2_9086 = (self.g_TX_5790.get() + (hx1_6100 * self.g_TF_5791.get()));;
        u_2_9073 = i64f(m::round((if e_6105 { (x_2_9086 - hd_2_9094._1_.get()) } else { (((x_2_9086 + hd_2_9094._1_.get()) - (self.st.len(sp_6104.get(0)) as f64)) + 1.0) })));;
        v_3_9085 = i64f(m::round((hy1_6101 - hd_2_9094._2_.get())));;
        if (((v_3_9085 + sp_6104.len()) as f64) > (G_6079 + 1.0)) {
            v_3_9085 = i64f(m::round(((G_6079 + 1.0) - (sp_6104.len() as f64))));;
        }
        w_3_9092 = (s_6075.ear_.get() * (if big_6111 { 1.0 } else { (z_6077 + 0.12) }));;
        a_6072.hx_.set(((u_2_9073 as f64) + ((self.st.len(sp_6104.get(0)) as f64) / 2.0)));;
        a_6072.hy_.set((v_3_9085 as f64));;
        i_2_9090 = P_6076.get(6);;
        q_10_9083 = (((1.5707963267948966 + 0.18) + (1.05 * (1.0 - i_2_9090))) - (if (k_6102 > 0.5) { 0.7 } else { (if (k_6102 < (-0.4)) { (-0.6) } else { 0.0 }) }));;
        x_3_9087 = (if e_6105 { ((u_2_9073 as f64) + hd_2_9094._3_.get()) } else { ((((u_2_9073 + self.st.len(sp_6104.get(0))) - 1) as f64) - hd_2_9094._3_.get()) });;
        y_3_9089 = (((v_3_9085 as f64) + hd_2_9094._4_.get()) + 0.6);;
        self.f_EAR_979((x_3_9087 + (if e_6105 { 1.6 } else { (-1.6) })), y_3_9089, (if e_6105 { (q_10_9083 - 0.36) } else { ((3.141592653589793 - q_10_9083) + 0.36) }), (if tr(s_6075.torn_.get()) { (w_3_9092 * 0.6) } else { (w_3_9092 * 0.95) }), 1.0, m_6078.d[1].get(), f64::NAN);
        self.f_EAR_979(x_3_9087, y_3_9089, (if e_6105 { q_10_9083 } else { (3.141592653589793 - q_10_9083) }), w_3_9092, 1.1, m_6078.d[0].get(), m_6078.d[2].get());
        if (a_6072.bl_.get() > 0.0) {
            w_4_9093 = m_6078.d[3].get();;
            m_6078.d[3].set(m_6078.d[1].get());;
            m_6078.d[4].set(m_6078.d[1].get());;
            self.f_zsp_623_3(&sp_6104, &m_6078, u_2_9073, (v_3_9085 as f64), !e_6105);
            m_6078.d[3].set(w_4_9093);;
            m_6078.d[4].set(w_4_9093);;
        } else {
            self.f_zsp_623_3(&sp_6104, &m_6078, u_2_9073, (v_3_9085 as f64), !e_6105);
        }
    }

    fn f_zsp_623_4(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S54>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_8245: i64 = 0;
        let mut y_2_8246: i64 = 0;
        x_2_8245 = x_4192;;
        y_2_8246 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_8245 + i_4198), (y_2_8246 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_JOEYRUN_984(&self, S_6131: &R<S8>, k_6132: &R<S12>, M_6133: &R<S32>) {
        let mut J_6134: R<S29> = <R<S29>>::u();
        let mut a_6135: R<S37> = <R<S37>>::u();
        let mut dt_6136: f64 = f64::NAN;
        let mut want_6137: bool = false;
        let mut P_6138: R<S54> = <R<S54>>::u();
        let mut h_6139: f64 = f64::NAN;
        let mut home_6140: f64 = f64::NAN;
        let mut x_6141: f64 = f64::NAN;
        let mut sp_6142: Arr<Sym> = <Arr<Sym>>::u();
        let mut q_6143: f64 = f64::NAN;
        let mut y_6144: f64 = f64::NAN;
        J_6134 = S_6131.J_.get();
        a_6135 = S_6131.A_.r().d[0].get();
        dt_6136 = k_6132.dt_.get();
        want_6137 = (((a_6135.md_.get() == 3.0) && (a_6135.pl_.r()._1_.get() == Sym(149))) && (a_6135.hp_.get() < 0.0));
        P_6138 = { let t0: f64 = M_6133.d[34].get(); let t1: f64 = M_6133.d[34].get(); let t2: f64 = M_6133.d[25].get(); let t3: f64 = M_6133.d[26].get(); let t4: f64 = M_6133.d[35].get(); R::new(S54 { d: [Cell::new(t0), Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4)], x: Default::default() }) };
        home_6140 = (if (a_6135.px_.get().is_nan()) { (a_6135.x_.get() + 4.0) } else { (a_6135.px_.get() + (a_6135.D_.get() * 2.0)) });
        {  let t5 = J_6134.t_.get(); let t6 = (t5 + dt_6136); J_6134.t_.set(t6);  };
        if (J_6134.st_.get() == 0.0) {
            if (J_6134.t_.get() > 0.7) {
                J_6134.st_.set(1.0);;
                J_6134.t_.set(0.0);;
            }
        } else {
            if (J_6134.st_.get() == 1.0) {
                if (want_6137 && (J_6134.t_.get() > 3.5)) {
                    J_6134.st_.set(2.0);;
                    J_6134.t_.set(0.0);;
                    J_6134.u_.set(0.0);;
                }
            } else {
                if (J_6134.st_.get() == 2.0) {
                    {  let t7 = self.f_clamp_2_1((J_6134.t_.get() / 0.6), 0.0, 1.0); J_6134.u_.set(t7); };
                    if (J_6134.t_.get() > 0.6) {
                        J_6134.st_.set(3.0);;
                        J_6134.t_.set(0.0);;
                        J_6134.x_.set((home_6140 + (a_6135.D_.get() * 2.0)));;
                        J_6134.D_.set(a_6135.D_.get());;
                        J_6134.h_.set(-1.0);;
                        J_6134.g_.set((J_6134.x_.get() + (a_6135.D_.get() * 6.0)));;
                        J_6134.n_.set(0.0);;
                    }
                } else {
                    if (J_6134.st_.get() == 3.0) {
                        if (J_6134.h_.get() >= 0.0) {
                            {  let t8 = J_6134.h_.get(); let t9 = (t8 + (dt_6136 / 0.42)); J_6134.h_.set(t9);  };
                            if (J_6134.h_.get() >= 1.0) {
                                J_6134.x_.set(J_6134.x1_.get());;
                                J_6134.h_.set(-1.0);;
                                J_6134.w_.set(0.12);;
                            }
                        } else {
                            J_6134.w_.set(m::max(0.0, ({ let t10 = J_6134.w_.get(); if tr(t10) { t10 } else { 0.0 } } - dt_6136)));;
                            if (!want_6137 || (J_6134.t_.get() > 9.0)) {
                                J_6134.g_.set((home_6140 + (a_6135.D_.get() * 1.5)));;
                            }
                            if (J_6134.w_.get() <= 0.0) {
                                q_6143 = (J_6134.g_.get() - J_6134.x_.get());;
                                if (m::abs(q_6143) > 0.8) {
                                    J_6134.D_.set(((if (q_6143 > 0.0) { 1 } else { (-1) }) as f64));;
                                    J_6134.x0_.set(J_6134.x_.get());;
                                    J_6134.x1_.set((J_6134.x_.get() + (J_6134.D_.get() * m::min(4.0, m::abs(q_6143)))));;
                                    J_6134.h_.set(0.0);;
                                } else {
                                    if (!want_6137 || (J_6134.t_.get() > 9.0)) {
                                        J_6134.st_.set(4.0);;
                                        J_6134.t_.set(0.0);;
                                        J_6134.u_.set(0.0);;
                                        J_6134.D_.set((-a_6135.D_.get()));;
                                    } else {
                                        if ((J_6134.t_.get() > 5.0) && (J_6134.n_.get() == 0.0)) {
                                            J_6134.n_.set(1.0);;
                                            J_6134.g_.set((home_6140 + (a_6135.D_.get() * 3.0)));;
                                        } else {
                                            J_6134.D_.set((if tr(J_6134.n_.get()) { (-a_6135.D_.get()) } else { a_6135.D_.get() }));;
                                        }
                                    }
                                }
                            }
                        }
                        x_6141 = (if (J_6134.h_.get() >= 0.0) { (J_6134.x0_.get() + ((J_6134.x1_.get() - J_6134.x0_.get()) * J_6134.h_.get())) } else { J_6134.x_.get() });;
                        h_6139 = (if (J_6134.h_.get() >= 0.0) { ((12.0 * J_6134.h_.get()) * (1.0 - J_6134.h_.get())) } else { 0.0 });;
                        sp_6142 = (if (J_6134.h_.get() >= 0.0) { self.g_JOEY_5806.g1_.get() } else { (if (((J_6134.n_.get() == 0.0) && (J_6134.t_.get() > 1.6)) && ((J_6134.t_.get() % 3.0) < 2.2)) { self.g_JOEY_5806.g2_.get() } else { self.g_JOEY_5806.g0_.get() }) });;
                        y_6144 = (self.f_gyat_951_0(x_6141) + 1.0);;
                        self.f_zsp_623_4(&sp_6142, &P_6138, i64f(m::round((x_6141 - 4.0))), i64f(m::round((((y_6144 - (sp_6142.len() as f64)) - h_6139) + 0.5))), (J_6134.D_.get() < 0.0));
                    } else {
                        if (J_6134.st_.get() == 4.0) {
                            {  let t11 = self.f_clamp_2_1((J_6134.t_.get() / 0.7), 0.0, 1.0); J_6134.u_.set(t11); };
                            if (J_6134.t_.get() > 0.7) {
                                J_6134.st_.set(0.0);;
                                J_6134.t_.set(0.0);;
                            }
                        }
                    }
                }
            }
        }
    }

    fn f_zl_621_5(&self, x0_4174: f64, y0_4175: i64, x1_4176: f64, y1_4177: f64, m_4178: f64, th_4179: i64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_8241: i64 = 0;
        th_2_8241 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), m::abs((y1_4177 - (y0_4175 as f64)))))));
        o_4181 = (((th_2_8241 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + (((y1_4177 - (y0_4175 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            if (th_2_8241 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_2(x_4183, y_4184, th_2_8241, th_2_8241, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_TUSS_973(&self, S_5996: &R<S8>, M_5997: &R<S32>) {
        let mut i_5998: i64 = 0;
        let mut j_5999: i64 = 0;
        let mut n_6000: f64 = f64::NAN;
        let mut q_6001: [f64; 3] = <[f64; 3]>::u();
        let mut x_6002: f64 = f64::NAN;
        let mut h_6003: f64 = f64::NAN;
        let mut t_6004: f64 = f64::NAN;
        let mut u_6005: f64 = f64::NAN;
        i_5998 = 0;;
        'l1: while (i_5998 < self.g_TUS_5781.len()) {
            q_6001 = self.g_TUS_5781.get(i_5998);;
            n_6000 = q_6001[2];;
            t_6004 = (((m::sin(((S_5996.T_.get() * 1.1) + ((i_5998 as f64) * 1.7))) * 0.5) + (S_5996.lean_.get() * 0.55)) + ((0.7 * S_5996.wd_.get()) * m::sin(((S_5996.T_.get() * 3.0) + ((i_5998 as f64) * 0.9)))));;
            j_5999 = 0;;
            'l2: while ((j_5999 as f64) < n_6000) {
                u_6005 = (((((j_5999 as f64) + 0.5) / n_6000) * 2.0) - 1.0);;
                x_6002 = (q_6001[0] + ((u_6005 * n_6000) * 0.42));;
                h_6003 = ((q_6001[1] * (1.0 - ((0.45 * u_6005) * u_6005))) * (0.8 + (0.4 * self.f_hsh_84_0((((i_5998 as f64) * 5.1) + ((j_5999 as f64) * 2.3))))));;
                self.f_zl_621_5(x_6002, 64, ((x_6002 + ((u_6005 * q_6001[1]) * 0.75)) + ((t_6004 * h_6003) * 0.16)), (63.6 - h_6003), (if ((j_5999 % 3) == 1) { M_5997.d[19].get() } else { M_5997.d[18].get() }), 1);
                if ((h_6003 > 4.0) && ((j_5999 % 3) == 1)) {
                    self.f_zs_616_0(i64f(m::round(((x_6002 + ((u_6005 * q_6001[1]) * 0.75)) + ((t_6004 * h_6003) * 0.16)))), i64f(m::round((62.8 - h_6003))), M_5997.d[19].get());
                }
                j_5999 = j_5999 + 1;
            }
            i_5998 = i_5998 + 1;
        }
    }

    fn f_DYN_1066(&self, k_6831: &R<S12>, S_6832: &R<S8>, M_6833: &R<S32>, el_6834: f64) {
        let mut dt_6835: f64 = f64::NAN;
        let mut T_6836: f64 = f64::NAN;
        let mut w3_6837: [f64; 3] = <[f64; 3]>::u();
        let mut i_6838: i64 = 0;
        let mut a_6839: R<S37> = <R<S37>>::u();
        let mut q_6840: f64 = f64::NAN;
        let mut wx_6841: f64 = f64::NAN;
        let mut x_6842: f64 = f64::NAN;
        let mut y_6843: f64 = f64::NAN;
        let mut e_6844: f64 = f64::NAN;
        let mut W__6845: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9455: f64 = f64::NAN;
        let mut q_3_9456: f64 = f64::NAN;
        let mut q_4_9457: f64 = f64::NAN;
        let mut q_5_9458: f64 = f64::NAN;
        let mut q_6_9459: f64 = f64::NAN;
        let mut q_7_9460: i64 = 0;
        let mut q_8_9461: f64 = f64::NAN;
        let mut q_9_9462: f64 = f64::NAN;
        let mut q_10_9463: f64 = f64::NAN;
        let mut q_11_9464: f64 = f64::NAN;
        let mut q_12_9465: f64 = f64::NAN;
        let mut e_2_9466: f64 = f64::NAN;
        let mut e_3_9467: f64 = f64::NAN;
        let mut e_4_9468: f64 = f64::NAN;
        let mut i_2_9469: i64 = 0;
        let mut a_3_9471: R<S37> = <R<S37>>::u();
        if !self.g_RMAT_5789.get().some() {
            self.g_RMAT_5789.set(<NMap<R<S47>>>::of());;
            self.g_IDS_5728.clone().for_each(|b0_: Sym, b1_: i64| { let mut id_6846: Sym = b0_;         { let t0 = self.g_RMAT_5789.get(); let t1 = id_6846; let t2 = self.f_MD__974(id_6846, &M_6833); t0.set((t1.0 as f64), t2); };
 });
        }
        S_6832.MP_.set({ let t3: f64 = M_6833.d[24].get(); R::new(S30 { d: [Cell::new(t3)], x: Default::default() }) });;
        S_6832.GP_.set({ let t4: f64 = M_6833.d[27].get(); let t5: f64 = M_6833.d[28].get(); let t6: f64 = M_6833.d[29].get(); R::new(S31 { d: [Cell::new(t4), Cell::new(t5), Cell::new(t6)], x: Default::default() }) });;
        dt_6835 = k_6831.dt_.get();
        T_6836 = S_6832.T_.get();
        w3_6837 = k_6831.w3_.get();
        wx_6841 = S_6832.wi_.get();
        W__6845 = S_6832.W_.get();
        self.f_HOUR_1065(&S_6832, el_6834, dt_6835);
        S_6832.sh_.set((wx_6841 + (12.0 * S_6832.H_.get())));;
        q_6840 = self.g_CAPW_5743.getf(wx_6841);;
        {  let t7 = S_6832.cap_.get(); let t8 = (t7 + ((q_6840 - S_6832.cap_.get()) * (1.0 - m::exp(((-dt_6835) * (if (q_6840 > S_6832.cap_.get()) { 0.18 } else { 0.24 })))))); S_6832.cap_.set(t8);  };
        q_2_9455 = self.f_clamp_2_0(((S_6832.cap_.get() * 1.06) - 0.05), 0, 1);;
        e_6844 = (0.05 + (0.37 * w3_6837[0]));;
        k_6831.sa_.set((if (q_2_9455 <= 0.0) { 0.001 } else { (e_6844 + ((0.69 - e_6844) * q_2_9455)) }));;
        S_6832.hurry_.set(((if (((wx_6841 == 8.0) || (wx_6841 == 9.0)) || (wx_6841 == 4.0)) { 1 } else { 0 }) as f64));;
        e_2_9466 = (1.0 - m::exp(((-dt_6835) * 0.2)));;
        {  let t9 = S_6832.flo_.get(); let t10 = (t9 + ((self.g_FLOODW_5741.getf(wx_6841) - S_6832.flo_.get()) * e_2_9466)); S_6832.flo_.set(t10);  };
        {  let t11 = S_6832.fal_.get(); let t12 = (t11 + ((self.g_FALLW_5744.getf(wx_6841) - S_6832.fal_.get()) * (1.0 - m::exp(((-dt_6835) * (if (self.g_FALLW_5744.getf(wx_6841) > S_6832.fal_.get()) { 0.2 } else { 0.06 })))))); S_6832.fal_.set(t12);  };
        {  let t13 = S_6832.cov_.get(); let t14 = (t13 + ((self.g_COVW_5742.getf(wx_6841) - S_6832.cov_.get()) * (1.0 - m::exp(((-dt_6835) * (if (self.g_COVW_5742.getf(wx_6841) > S_6832.cov_.get()) { 0.17 } else { 0.26 })))))); S_6832.cov_.set(t14);  };
        {  let t15 = S_6832.wet_.get(); let t16 = (t15 + ((self.g_WETW_5740.getf(wx_6841) - S_6832.wet_.get()) * (1.0 - m::exp(((-dt_6835) * (if (self.g_WETW_5740.getf(wx_6841) > S_6832.wet_.get()) { 0.2 } else { 0.07 })))))); S_6832.wet_.set(t16);  };
        S_6832.fog_.set(W__6845.get(7));;
        {  let t17 = S_6832.ice_.get(); let t18 = (t17 + (((if (wx_6841 == 10.0) { 1.0 } else { (if (wx_6841 == 3.0) { 0.5 } else { 0.0 }) }) - S_6832.ice_.get()) * e_2_9466)); S_6832.ice_.set(t18);  };
        S_6832.wd_.set((W__6845.get(5) + W__6845.get(4)));;
        q_3_9456 = (((W__6845.get(2) + W__6845.get(8)) + W__6845.get(4)) + (0.6 * W__6845.get(9)));;
        S_6832.gm__.set(m::max((S_6832.gm__.get() - (dt_6835 * 0.011)), (q_3_9456 * m::min(1.0, (S_6832.wet_.get() * 1.2)))));;
        S_6832.grn_.set((m::max(0.0, (S_6832.gm__.get() - q_3_9456)) * (1.0 - S_6832.cov_.get())));;
        {  let t19 = self.f_ap_987_0(S_6832.stm_.get(), (if ((((S_6832.wet_.get() > 0.25) && (self.g_RNW_5746.getf(wx_6841) < 0.1)) && (S_6832.H_.get() < 2.0)) && (((wx_6841 == 0.0) || (wx_6841 == 6.0)) || (wx_6841 == 1.0))) { 1 } else { 0 }), (dt_6835 * 0.1)); S_6832.stm_.set(t19); };
        q_4_9457 = self.g_RNW_5746.getf(wx_6841);;
        {  let t20 = self.f_ap_987_1(S_6832.rnf_.get(), q_4_9457, (dt_6835 * (if (q_4_9457 > S_6832.rnf_.get()) { 0.09 } else { 0.16 }))); S_6832.rnf_.set(t20); };
        q_5_9458 = (if (wx_6841 == 3.0) { 1.0 } else { (if (wx_6841 == 10.0) { 0.3 } else { 0.0 }) });;
        {  let t21 = self.f_ap_987_1(S_6832.snf_.get(), q_5_9458, (dt_6835 * 0.11)); S_6832.snf_.set(t21); };
        {  let t22 = self.f_ap_987_0(S_6832.hlf_.get(), (if (wx_6841 == 9.0) { 1 } else { 0 }), (dt_6835 * 0.13)); S_6832.hlf_.set(t22); };
        {  let t23 = self.f_ap_987_1(S_6832.lfn_.get(), self.g_LEAFN_5745.getf(wx_6841), (dt_6835 * 2.6)); S_6832.lfn_.set(t23); };
        {  let t24 = S_6832.gu_.get(); let t25 = (t24 + (dt_6835 * (0.7 + (0.5 * S_6832.wd_.get())))); S_6832.gu_.set(t25);  };
        {  let t26 = S_6832.wp_.get(); let t27 = (t26 + (dt_6835 * (((1.0 + S_6832.wd_.get()) + (0.7 * S_6832.flo_.get())) + (0.5 * W__6845.get(2))))); S_6832.wp_.set(t27);  };
        {  let t28 = S_6832.op_.get(); let t29 = (t28 + (dt_6835 * (1.0 + (2.0 * S_6832.wd_.get())))); S_6832.op_.set(t29);  };
        {  let t30 = S_6832.dp_.get(); let t31 = (t30 + (dt_6835 * (30.0 + (24.0 * (W__6845.get(8) + W__6845.get(4)))))); S_6832.dp_.set(t31);  };
        q_6_9459 = ((0.5 + (0.5 * m::sin(S_6832.gu_.get()))) + (0.3 * m::sin(((S_6832.gu_.get() * 1.7) + 1.0))));;
        S_6832.lean_.set((((0.35 * m::sin((T_6836 * 0.5))) * (1.0 - S_6832.wd_.get())) + (S_6832.wd_.get() * (1.6 + (4.4 * q_6_9459)))));;
        if (self.g_WETW_5740.getf(wx_6841) > 0.3) {
            S_6832.rbw_.set(m::min(20.0, (S_6832.rbw_.get() + dt_6835)));;
            S_6832.rbt_.set(0.0);;
        } else {
            if (((wx_6841 == 0.0) || (wx_6841 == 6.0)) && (S_6832.rbw_.get() > 5.0)) {
                {  let t32 = S_6832.rbt_.get(); let t33 = (t32 + dt_6835); S_6832.rbt_.set(t33);  };
            } else {
                S_6832.rbt_.set((99.0 + 1e-7));;
            }
            if (S_6832.rbt_.get() > 85.0) {
                S_6832.rbw_.set(0.0);;
            }
        }
        q_7_9460 = (if (((((S_6832.rbw_.get() > 5.0) && (S_6832.rbt_.get() > 2.0)) && (S_6832.rbt_.get() < 75.0)) && ((wx_6841 == 0.0) || (wx_6841 == 6.0))) && (S_6832.H_.get() == 0.0)) { 1 } else { 0 });;
        {  let t34 = self.f_ap_987_0(S_6832.rb_.get(), q_7_9460, (dt_6835 * (if (q_7_9460 != 0) { 0.16 } else { 0.1 }))); S_6832.rb_.set(t34); };
        {  let t35 = self.f_ap_987_0(S_6832.snh_.get(), (if (((S_6832.H_.get() == 0.0) && (S_6832.rbw_.get() > 5.0)) && (S_6832.rbt_.get() < 82.0)) { 0 } else { 1 }), (dt_6835 * 0.14)); S_6832.snh_.set(t35); };
        let _ = self.f_step_599(&S_6832.stf_.get(), W__6845.get(11), T_6836);
        S_6832.fl_.set((if tr(S_6832.stf_.r().on_.get()) { m::min(1.0, S_6832.stf_.r().flash_.get()) } else { 0.0 }));;
        S_6832.lit_.set(W__6845.get(11));;
        q_8_9461 = (m::sin((T_6836 * 0.37)) * m::sin(((T_6836 * 0.23) + 1.0)));;
        {  let t36 = m::max(S_6832.fl_.get(), ((W__6845.get(4) * 0.5) * self.f_smooth01_150_2(q_8_9461, 0.72, 0.95))); S_6832.fl_.set(t36); };
        i_6838 = 0;;
        'l1: while (i_6838 < 4) {
            a_6839 = S_6832.A_.r().dg(self.g_IDS_5728.get(i_6838));;
            self.f_CRAWL_986(&a_6839, dt_6835);
            self.f_STEP__991(&a_6839, &S_6832, &k_6831);
            {  let t37 = self.f_ap_987_0(a_6839.dz_.get(), (if ((a_6839.md_.get() == 3.0) && (a_6839.pl_.r()._1_.get() == Sym(145))) { 1 } else { 0 }), (dt_6835 * 1.6)); a_6839.dz_.set(t37); };
            i_6838 = i_6838 + 1;
        }
        e_3_9467 = (self.f_smooth01_150_2(((W__6845.get(0) + W__6845.get(5)) + W__6845.get(6)), 0.04, 0.5) * self.f_smooth01_150_3(S_6832.snh_.get(), 0, 1));;
        q_9_9462 = w3_6837[0];;
        if ((q_9_9462 > 0.05) && (e_3_9467 > 0.05)) {
            self.f_ze_618((self.g_SUN_5729.at(1)[0] + ((self.g_SUN_5729.at(0)[0] - self.g_SUN_5729.at(1)[0]) * q_9_9462)), ((self.g_SUN_5729.at(1)[1] + ((self.g_SUN_5729.at(0)[1] - self.g_SUN_5729.at(1)[1]) * q_9_9462)) + (14.0 * w3_6837[2])), ((10.5 * e_3_9467) * q_9_9462), ((9.5 * e_3_9467) * q_9_9462), M_6833.d[30].get());
        }
        e_4_9468 = (self.f_smooth01_150_2((((W__6845.get(0) + W__6845.get(5)) + W__6845.get(6)) + (w3_6837[1] * W__6845.get(9))), 0.04, 0.5) * self.f_smooth01_150_3(S_6832.snh_.get(), 0, 1));;
        x_6842 = (self.g_SUN_5729.at(1)[0] + ((self.g_SUN_5729.at(0)[0] - self.g_SUN_5729.at(1)[0]) * q_9_9462));;
        y_6843 = ((self.g_SUN_5729.at(1)[1] + ((self.g_SUN_5729.at(0)[1] - self.g_SUN_5729.at(1)[1]) * q_9_9462)) + (14.0 * w3_6837[2]));;
        if ((w3_6837[2] < 0.98) && (e_4_9468 > 0.05)) {
            self.f_ze_618(x_6842, y_6843, ((4.8 + (2.0 * w3_6837[1])) * e_4_9468), ((4.8 + (2.0 * w3_6837[1])) * e_4_9468), M_6833.d[31].get());
        }
        if ((w3_6837[2] > 0.02) && (e_4_9468 > 0.05)) {
            q_10_9463 = (1.0 - w3_6837[2]);;
            self.f_ze_618((self.g_SUN_5729.at(2)[0] + (26.0 * q_10_9463)), (self.g_SUN_5729.at(2)[1] + (30.0 * q_10_9463)), (4.4 * e_4_9468), (4.4 * e_4_9468), M_6833.d[31].get());
        }
        q_11_9464 = W__6845.get(6);;
        if (q_11_9464 > 0.01) {
            self.f_slide_1000(&self.g_SH_5778.r().cu_.r().get(0), ((((T_6836 * 1.5) + 72.0) % 178.0) - 44.0), (2.0 - ((1.0 - q_11_9464) * 26.0)));
            self.f_slide_1000(&self.g_SH_5778.r().cu_.r().get(1), ((((T_6836 * 1.1) + 134.0) % 170.0) - 26.0), (15.0 - ((1.0 - q_11_9464) * 40.0)));
        }
        q_12_9465 = W__6845.get(5);;
        if (q_12_9465 > 0.01) {
            self.f_slide_1000(&self.g_SH_5778.r().cu_.r().get(2), ((((T_6836 * 5.0) + 78.0) % 186.0) - 54.0), (4.0 - ((1.0 - q_12_9465) * 26.0)));
            self.f_slide_1000(&self.g_SH_5778.r().cu_.r().get(3), ((((T_6836 * 4.0) + 20.0) % 170.0) - 34.0), (12.0 - ((1.0 - q_12_9465) * 44.0)));
        }
        self.f_OVERC_1002(&S_6832, &M_6833);
        self.f_FLOW_1068(&S_6832, &M_6833);
        self.f_FARMOB_992(&S_6832, &k_6831, &M_6833);
        self.f_GALAHS_993(&S_6832, &k_6831, &M_6833);
        self.f_lay_966(&self.g_SH_5778.r().tr_.get(), (S_6832.lean_.get() * 0.6));
        self.f_lay_966(&self.g_SH_5778.r().lf_.get(), (S_6832.lean_.get() + ((0.4 * m::sin((T_6836 * 0.9))) * S_6832.wd_.get())));
        i_2_9469 = 0;;
        'l2: while (i_2_9469 < 4) {
            a_3_9471 = S_6832.A_.r().dg(self.g_IDS_5728.get(i_2_9469));;
            if ((a_3_9471.x_.get() > -24.0) && (a_3_9471.x_.get() < 150.0)) {
                self.f_ROO_982(&a_3_9471, &S_6832, &M_6833);
            }
            if (i_2_9469 == 1) {
                self.f_JOEYRUN_984(&S_6832, &k_6831, &M_6833);
            }
            i_2_9469 = i_2_9469 + 1;
        }
        self.f_TUSS_973(&S_6832, &M_6833);
    }

    fn f_anon_1061(&self, k_6816: &R<S12>, S_6817: &R<S8>, M_6818: &R<S32>, c_6819: &R<S9>) {
        self.f_DYN_1066(&k_6816, &S_6817, &M_6818, c_6819.st_.r().wk_.r().el_.get());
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
        let mut cx_2_8377: i64 = 0;
        let mut cy_2_8378: i64 = 0;
        let mut col_2_8379: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8382: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8377 = i64f(m::round(cx_4487));;
        cy_2_8378 = i64f(m::round(cy_4488));;
        col_2_8379 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8378 - r_4489));
        y1_4493 = 63.min((cy_2_8378 + r_4489));
        x0_4494 = 0.max((cx_2_8377 - r_4489));
        x1_4495 = 127.min((cx_2_8377 + r_4489));
        R_4496 = (col_2_8379.get(0) * a_4490);
        G_4497 = (col_2_8379.get(1) * a_4490);
        Q_4498 = (col_2_8379.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8377) * (x_4499 - cx_2_8377)) + ((y_4500 - cy_2_8378) * (y_4500 - cy_2_8378)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8382 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8382))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8382))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8382))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_SCOL_1004(&self, key_6254: Sym, S_6255: &R<S8>, w3_6256: [f64; 3]) -> Arr<f64> {
        let mut i_6257: i64 = 0;
        let mut h_6258: i64 = 0;
        let mut r_6259: f64 = f64::NAN;
        let mut g_6260: f64 = f64::NAN;
        let mut b_6261: f64 = f64::NAN;
        let mut c_6262: Arr<f64> = <Arr<f64>>::u();
        let mut s_6263: f64 = f64::NAN;
        let mut w_6264: f64 = f64::NAN;
        r_6259 = 0.1;
        g_6260 = 0.1;
        b_6261 = 0.1;
        s_6263 = 1e-7;
        i_6257 = 0;;
        'l1: while (i_6257 < 12) {
            if (S_6255.W_.r().get(i_6257) > 0.02) {
                h_6258 = 0;;
                'l2: while (h_6258 < 3) {
                    'c2: {
                        w_6264 = (S_6255.W_.r().get(i_6257) * vg(&w3_6256, h_6258));;
                        if (w_6264 < 0.01) {
                            break 'c2;
                        }
                        c_6262 = self.f_C_1(&(self.g_SC_5730.dg(self.g_WXN_4055.get(i_6257))).at(h_6258).dg(key_6254));;
                        r_6259 = (r_6259 + (c_6262.get(0) * w_6264));;
                        g_6260 = (g_6260 + (c_6262.get(1) * w_6264));;
                        b_6261 = (b_6261 + (c_6262.get(2) * w_6264));;
                        s_6263 = (s_6263 + w_6264);;
                    }
                    h_6258 = h_6258 + 1;
                }
            }
            i_6257 = i_6257 + 1;
        }
        return Arr::<f64>::of(vec![(r_6259 / s_6263), (g_6260 / s_6263), (b_6261 / s_6263)]);
    }

    fn f_CMIX_1005(&self, a_6265: &Arr<Arr<f64>>, w3_6266: [f64; 3]) -> Arr<f64> {
        let mut i_6267: i64 = 0;
        let mut r_6268: Arr<f64> = <Arr<f64>>::u();
        let mut c_6269: Arr<f64> = <Arr<f64>>::u();
        let mut h_6270: i64 = 0;
        r_6268 = Arr::<f64>::of(vec![0.1, 0.1, 0.1]);
        h_6270 = 0;;
        'l1: while (h_6270 < 3) {
            c_6269 = self.f_C_1(&a_6265.get(h_6270));;
            i_6267 = 0;;
            'l2: while (i_6267 < 3) {
                { let t0 = i_6267; let t1 = r_6268.get(t0); let t2 = (t1 + (c_6269.get(i_6267) * vg(&w3_6266, h_6270))); r_6268.set(t0, t2);  };
                i_6267 = i_6267 + 1;
            }
            h_6270 = h_6270 + 1;
        }
        return r_6268.clone();
    }

    fn f_L_GREEN_1018(&self, S_6363: &R<S8>, M_6364: &R<S32>, a_6365: f64, w3_6366: [f64; 3]) {
        let l_g_GRX_5853 = self.g_GRX_5853.sl();
        let l_g_GRW_5854 = self.g_GRW_5854.sl();
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6367: i64 = 0;
        let mut y_6368: i64 = 0;
        let mut p_6369: i64 = 0;
        let mut o_6370: i64 = 0;
        let mut i_6371: i64 = 0;
        let mut q_6372: f64 = f64::NAN;
        let mut c_6373: Arr<f64> = <Arr<f64>>::u();
        let mut r_6374: f64 = f64::NAN;
        let mut g_6375: f64 = f64::NAN;
        let mut b_6376: f64 = f64::NAN;
        let mut x_2_9210: i64 = 0;
        if (a_6365 < 0.02) {
            return;
        }
        c_6373 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![116.0, 196.0, 112.0]), Arr::of(vec![76.0, 132.0, 104.0]), Arr::of(vec![44.0, 116.0, 120.0])]), w3_6366);
        r_6374 = c_6373.get(0);
        g_6375 = c_6373.get(1);
        b_6376 = c_6373.get(2);
        x_6367 = 0;;
        'l1: while (x_6367 < 128) {
            { let t0 = x_6367; let t1 = (0.72 * self.f_smooth01_150_1(((a_6365 * 1.5) - ((x_6367 as f64) / 256.0)), 0, 0.5)); l_g_GRX_5853.set(t0, t1); };
            x_6367 = x_6367 + 1;
        }
        y_6368 = 34;;
        'l2: while (y_6368 < 64) {
            x_2_9210 = 0;; p_6369 = ((y_6368 * 136) + 548);; i_6371 = (y_6368 * 128);; o_6370 = (i_6371 * 3);;
            'l3: while (x_2_9210 < 128) {
                'c3: {
                    q_6372 = l_g_GRW_5854.get(self.g_B_4029.r().geti(p_6369));;
                    if (q_6372 == 0.0) {
                        break 'c3;
                    }
                    q_6372 = (q_6372 * (l_g_GRX_5853.get(x_2_9210) * (0.8 + (0.4 * l_g_NOI_5751.get(i_6371)))));;
                    { let t2 = o_6370; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((r_6374 - (l_g_fb_5.geti(o_6370) as f64)) * q_6372)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6370 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((g_6375 - (l_g_fb_5.geti((o_6370 + 1)) as f64)) * q_6372)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6370 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((b_6376 - (l_g_fb_5.geti((o_6370 + 2)) as f64)) * q_6372)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9210 = x_2_9210 + 1; p_6369 = p_6369 + 1; i_6371 = i_6371 + 1; o_6370 = (o_6370 + 3);;
            }
            y_6368 = y_6368 + 1;
        }
    }

    fn f_L_WAVE_1017(&self, S_6348: &R<S8>, M_6349: &R<S32>, g_6350: &Arr<f64>, a_6351: f64) {
        let l_g_GT_5836 = self.g_GT_5836.sl();
        let l_g_SNT__5839 = self.g_SNT__5839.sl();
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6352: i64 = 0;
        let mut y_6353: i64 = 0;
        let mut o_6354: i64 = 0;
        let mut p_6355: i64 = 0;
        let mut i_6356: i64 = 0;
        let mut v_6357: f64 = f64::NAN;
        let mut u_6358: f64 = f64::NAN;
        let mut q_6359: f64 = f64::NAN;
        let mut T_6360: f64 = f64::NAN;
        let mut k_6361: f64 = f64::NAN;
        let mut dx_6362: f64 = f64::NAN;
        let mut v_2_9208: f64 = f64::NAN;
        T_6360 = S_6348.wp_.get();
        k_6361 = (1024.0 / 6.283185307179586);
        dx_6362 = (0.115 * k_6361);
        y_6353 = 38;;
        'l1: while (y_6353 < 64) {
            u_6358 = (((((-T_6360) * 1.7) + (((y_6353 - 38) as f64) * 0.21)) + (1.3 * m::sin((((y_6353 as f64) * 0.31) + (T_6360 * 0.23))))) * k_6361);;
            u_6358 = (u_6358 - ((i64f(m::floor((u_6358 / 1024.0))) * 1024) as f64));;
            q_6359 = (if (y_6353 >= 54) { 0.45 } else { 1.0 });;
            x_6352 = 0;; p_6355 = ((y_6353 * 136) + 548);; i_6356 = (y_6353 * 128);; o_6354 = (i_6356 * 3);;
            'l2: while (x_6352 < 128) {
                'c2: {
                    if (l_g_GT_5836.geti(self.g_B_4029.r().geti(p_6355)) == 0) {
                        break 'c2;
                    }
                    v_6357 = ((l_g_SNT__5839.get((i32f((u_6358 + ((x_6352 as f64) * dx_6362))) & i32i(1023))) + (0.7 * l_g_NOI_5751.get(i_6356))) - 0.35);;
                    if (v_6357 > 0.45) {
                        v_2_9208 = (a_6351 * (if (v_6357 > 0.85) { 1.0 } else { 0.55 }));;
                        if ((q_6359 < 1.0) && (x_6352 < 52)) {
                            v_2_9208 = (v_2_9208 * q_6359);;
                        }
                        { let t0 = o_6354; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((g_6350.get(0) - (l_g_fb_5.geti(o_6354) as f64)) * v_2_9208)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (o_6354 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6350.get(1) - (l_g_fb_5.geti((o_6354 + 1)) as f64)) * v_2_9208)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (o_6354 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((g_6350.get(2) - (l_g_fb_5.geti((o_6354 + 2)) as f64)) * v_2_9208)); l_g_fb_5.set(t6, t8);  };
                    }
                }
                x_6352 = x_6352 + 1; p_6355 = p_6355 + 1; i_6356 = i_6356 + 1; o_6354 = (o_6354 + 3);;
            }
            y_6353 = y_6353 + 1;
        }
    }

    fn f_isG_1009_0(&self, M_6281: &R<S32>, m_6282: f64) -> bool {
        let l_g_GT_5836 = self.g_GT_5836.sl();
        return (l_g_GT_5836.getif(m_6282) == 1);
    }

    fn f_blend_1003_0(&self, o_6251: i64, c_6252: &Arr<f64>, a_6253: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6251; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6252.get(0) - (l_g_fb_5.geti(o_6251) as f64)) * a_6253)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6251 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6252.get(1) - (l_g_fb_5.geti((o_6251 + 1)) as f64)) * a_6253)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6251 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6252.get(2) - (l_g_fb_5.geti((o_6251 + 2)) as f64)) * a_6253)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_TREESH_1015(&self, S_6335: &R<S8>, M_6336: &R<S32>, kc_6337: &Arr<f64>, a_6338: f64) {
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let mut x_6339: i64 = 0;
        let mut y_6340: i64 = 0;
        let mut o_6341: f64 = f64::NAN;
        y_6340 = 50;;
        'l1: while (y_6340 < 64) {
            x_6339 = 82;;
            'l2: while (x_6339 < 128) {
                'c2: {
                    if !self.f_isG_1009_0(&M_6336, (self.g_B_4029.r().geti(self.f_pI_615_0(x_6339, y_6340)) as f64)) {
                        break 'c2;
                    }
                    o_6341 = ((m::sq(((((x_6339 - 108) as f64) - (((y_6340 - 57) as f64) * 1.2)) / 23.0)) + m::sq((((y_6340 as f64) - 57.4) / 4.6))) + ((l_g_NOI_5751.get((((i32i((y_6340 * 3)) & i32i(63)) * 128) + x_6339)) - 0.5) * 1.1));;
                    if (o_6341 < 1.0) {
                        self.f_blend_1003_0((((y_6340 * 128) + x_6339) * 3), &kc_6337, (a_6338 * (if (o_6341 < 0.75) { 1.0 } else { 0.55 })));
                    }
                }
                x_6339 = x_6339 + 1;
            }
            y_6340 = y_6340 + 1;
        }
    }

    fn f_isK_1010_0(&self, M_6283: &R<S32>, m_6284: f64) -> bool {
        let l_g_KT_5837 = self.g_KT_5837.sl();
        return (l_g_KT_5837.getif(m_6284) == 1);
    }

    fn f_blend_1003_1(&self, o_6251: i64, c_6252: [f64; 3], a_6253: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6251; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6252[0] - (l_g_fb_5.geti(o_6251) as f64)) * a_6253)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6251 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6252[1] - (l_g_fb_5.geti((o_6251 + 1)) as f64)) * a_6253)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6251 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6252[2] - (l_g_fb_5.geti((o_6251 + 2)) as f64)) * a_6253)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_1012(&self, S_6293: &R<S8>, M_6294: &R<S32>, g_6295: &Arr<f64>, a_6296: f64) {
        let mut x_6297: i64 = 0;
        let mut y_6298: i64 = 0;
        let mut p_6299: i64 = 0;
        let mut o_6300: i64 = 0;
        let mut m_6301: i64 = 0;
        let mut q_6302: f64 = f64::NAN;
        let mut c_6303: [f64; 3] = <[f64; 3]>::u();
        let mut h_6304: [f64; 3] = <[f64; 3]>::u();
        let mut y_2_9170: i64 = 0;
        let mut x_3_9172: i64 = 0;
        let mut p_3_9174: i64 = 0;
        let mut o_3_9176: i64 = 0;
        let mut m_3_9178: i64 = 0;
        c_6303 = [255.0, 84.0, 40.0];
        h_6304 = [255.0, 190.0, 96.0];
        y_6298 = 36;;
        'l1: while (y_6298 < 64) {
            x_6297 = 0;; p_6299 = ((y_6298 * 136) + 548);; o_6300 = ((y_6298 * 128) * 3);;
            'l2: while (x_6297 < 128) {
                'c2: {
                    m_6301 = self.g_B_4029.r().geti(p_6299);;
                    if !self.f_isG_1009_0(&M_6294, (m_6301 as f64)) {
                        break 'c2;
                    }
                    q_6302 = ((0.6 * m::exp((-(m::sq(((((x_6297 - 6) as f64) - (((y_6298 - 34) as f64) * 1.4)) / 42.0)))))) + ((0.4 * self.f_smooth01_150_2(m::sin((((((y_6298 - 28) as f64) - (((x_6297 - 11) as f64) * 0.1)) * 0.9) + (0.5 * m::sin(((x_6297 as f64) * 0.07))))), 0.1, 0.8)) * (1.0 - ((x_6297 as f64) / 190.0))));;
                    q_6302 = (q_6302 * (0.65 + (0.35 * self.f_smooth01_150_0(x_6297, 24, 64))));;
                    if (q_6302 > 0.02) {
                        self.f_blend_1003_0(o_6300, &g_6295, m::min(0.7, (a_6296 * q_6302)));
                    }
                }
                x_6297 = x_6297 + 1; p_6299 = p_6299 + 1; o_6300 = (o_6300 + 3);;
            }
            y_6298 = y_6298 + 1;
        }
        y_2_9170 = 14;;
        'l3: while (y_2_9170 < 38) {
            x_3_9172 = 18;; p_3_9174 = (((y_2_9170 * 136) + 18) + 548);; o_3_9176 = (((y_2_9170 * 128) + 18) * 3);;
            'l4: while (x_3_9172 < 109) {
                'c4: {
                    m_3_9178 = self.g_B_4029.r().geti(p_3_9174);;
                    if !self.f_isK_1010_0(&M_6294, (m_3_9178 as f64)) {
                        break 'c4;
                    }
                    if (((m_3_9178 as f64) == M_6294.d[0].get()) || ((m_3_9178 as f64) == M_6294.d[1].get())) {
                        self.f_blend_1003_1(o_3_9176, h_6304, (a_6296 * (0.62 - (0.004 * ((x_3_9172 - 18) as f64)))));
                    } else {
                        if (((m_3_9178 as f64) != M_6294.d[2].get()) && ((m_3_9178 as f64) != M_6294.d[3].get())) {
                            self.f_blend_1003_1(o_3_9176, c_6303, (a_6296 * (0.44 - (0.0036 * ((x_3_9172 - 18) as f64)))));
                        }
                    }
                }
                x_3_9172 = x_3_9172 + 1; p_3_9174 = p_3_9174 + 1; o_3_9176 = (o_3_9176 + 3);;
            }
            y_2_9170 = y_2_9170 + 1;
        }
    }

    fn f_L_MOON_1013(&self, S_6305: &R<S8>, M_6306: &R<S32>, g_6307: &Arr<f64>, a_6308: f64) {
        let l_g_MOW_5845 = self.g_MOW_5845.sl();
        let l_g_MOG_5838 = self.g_MOG_5838.sl();
        let l_g_DBC_5752 = self.g_DBC_5752.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6309: i64 = 0;
        let mut y_6310: i64 = 0;
        let mut p_6311: i64 = 0;
        let mut o_6312: i64 = 0;
        let mut i_6313: i64 = 0;
        let mut q_6315: f64 = f64::NAN;
        let mut r_6316: f64 = f64::NAN;
        let mut h_6317: f64 = f64::NAN;
        let mut b_6318: f64 = f64::NAN;
        r_6316 = g_6307.get(0);
        h_6317 = g_6307.get(1);
        b_6318 = g_6307.get(2);
        let _ = self.g_MOW_5845.fill(0.0, f64::NAN, f64::NAN);
        { let t2 = M_6306.d[0].get(); let t3 = { let t0 = M_6306.d[1].get(); let t1 = (0.42 * a_6308); l_g_MOW_5845.setf(t0, t1); t1 }; l_g_MOW_5845.setf(t2, t3); };
        l_g_MOW_5845.setf(M_6306.d[4].get(), (0.42 * a_6308));;
        { let t6 = M_6306.d[5].get(); let t7 = { let t4 = M_6306.d[6].get(); let t5 = (0.14 * a_6308); l_g_MOW_5845.setf(t4, t5); t5 }; l_g_MOW_5845.setf(t6, t7); };
        { let t14 = M_6306.d[7].get(); let t15 = { let t12 = M_6306.d[8].get(); let t13 = { let t10 = M_6306.d[9].get(); let t11 = { let t8 = M_6306.d[10].get(); let t9 = (-1); l_g_MOW_5845.setif(t8, t9); t9 }; l_g_MOW_5845.setif(t10, t11); t11 }; l_g_MOW_5845.setif(t12, t13); t13 }; l_g_MOW_5845.setif(t14, t15); };
        { let t18 = M_6306.d[11].get(); let t19 = { let t16 = M_6306.d[12].get(); let t17 = (-2); l_g_MOW_5845.setif(t16, t17); t17 }; l_g_MOW_5845.setif(t18, t19); };
        y_6310 = 14;;
        'l1: while (y_6310 < 64) {
            x_6309 = 0;; p_6311 = ((y_6310 * 136) + 548);; i_6313 = (y_6310 * 128);; o_6312 = (i_6313 * 3);;
            'l2: while (x_6309 < 128) {
                'c2: {
                    q_6315 = l_g_MOW_5845.get(self.g_B_4029.r().geti(p_6311));;
                    if (q_6315 == 0.0) {
                        break 'c2;
                    }
                    if (q_6315 == -1.0) {
                        q_6315 = (a_6308 * l_g_MOG_5838.get(i_6313));;
                    } else {
                        if (q_6315 == -2.0) {
                            q_6315 = (a_6308 * (0.14 + (0.2 / (1.0 + ((l_g_DBC_5752.geti(i_6313) as f64) * 0.3)))));;
                        }
                    }
                    if ((y_6310 < 18) && (x_6309 < 62)) {
                        q_6315 = (q_6315 * 0.6);;
                    }
                    { let t20 = o_6312; let t21 = l_g_fb_5.geti(t20); let t22 = ((t21 as f64) + ((r_6316 - (l_g_fb_5.geti(o_6312) as f64)) * q_6315)); l_g_fb_5.set(t20, t22);  };
                    { let t23 = (o_6312 + 1); let t24 = l_g_fb_5.geti(t23); let t25 = ((t24 as f64) + ((h_6317 - (l_g_fb_5.geti((o_6312 + 1)) as f64)) * q_6315)); l_g_fb_5.set(t23, t25);  };
                    { let t26 = (o_6312 + 2); let t27 = l_g_fb_5.geti(t26); let t28 = ((t27 as f64) + ((b_6318 - (l_g_fb_5.geti((o_6312 + 2)) as f64)) * q_6315)); l_g_fb_5.set(t26, t28);  };
                }
                x_6309 = x_6309 + 1; p_6311 = p_6311 + 1; i_6313 = i_6313 + 1; o_6312 = (o_6312 + 3);;
            }
            y_6310 = y_6310 + 1;
        }
    }

    fn f_snset_1021(&self, m_6395: f64, a_6396: f64, t_6397: f64) {
        let l_g_SNA_5859 = self.g_SNA_5859.sl();
        let l_g_SNT_5860 = self.g_SNT_5860.sl();
        l_g_SNA_5859.setf(m_6395, a_6396);;
        l_g_SNT_5860.setf(m_6395, t_6397);;
    }

    fn f_L_SNOW_1022(&self, S_6398: &R<S8>, M_6399: &R<S32>, w3_6400: [f64; 3]) {
        let l_g_SNA_5859 = self.g_SNA_5859.sl();
        let l_g_SNT_5860 = self.g_SNT_5860.sl();
        let l_g_DBC_5752 = self.g_DBC_5752.sl();
        let l_g_NOI_5751 = self.g_NOI_5751.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6401: i64 = 0;
        let mut y_6402: i64 = 0;
        let mut p_6403: i64 = 0;
        let mut o_6404: i64 = 0;
        let mut i_6405: f64 = f64::NAN;
        let mut q_6406: i64 = 0;
        let mut v_6407: f64 = f64::NAN;
        let mut c_6408: Arr<f64> = <Arr<f64>>::u();
        let mut d_6409: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6410: f64 = f64::NAN;
        let mut m_6411: i64 = 0;
        let mut t_6412: f64 = f64::NAN;
        let mut i_2_9226: i64 = 0;
        let mut t_2_9231: f64 = f64::NAN;
        let mut q_2_9233: f64 = f64::NAN;
        let mut q_3_9234: i64 = 0;
        let mut q_5_9236: i64 = 0;
        v_6407 = (S_6398.cov_.get() * 1.2);
        c_6408 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![252.0, 254.0, 255.0]), Arr::of(vec![236.0, 220.0, 244.0]), Arr::of(vec![188.0, 206.0, 250.0])]), w3_6400);
        d_6409 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![196.0, 216.0, 244.0]), Arr::of(vec![180.0, 160.0, 216.0]), Arr::of(vec![124.0, 148.0, 220.0])]), w3_6400);
        sl_6410 = self.f_clamp_2_0((S_6398.W_.r().get(10) * 1.2), 0, 1);
        if (sl_6410 > 0.02) {
            c_6408 = self.f_mix_4(&c_6408, &d_6409, (0.3 * sl_6410));;
        }
        let _ = self.g_SNA_5859.fill(0.0, f64::NAN, f64::NAN);
        self.f_snset_1021(M_6399.d[13].get(), 0.55, 0.0);
        self.f_snset_1021(M_6399.d[14].get(), 0.6, 0.1);
        i_6405 = M_6399.d[11].get();;
        'l1: while (i_6405 <= M_6399.d[1].get()) {
            self.f_snset_1021(i_6405, 0.92, 0.2);
            i_6405 = i_6405 + 1.0;
        }
        self.f_snset_1021(M_6399.d[5].get(), 0.66, 0.2);
        self.f_snset_1021(M_6399.d[6].get(), 0.8, 0.24);
        self.f_snset_1021(M_6399.d[15].get(), 0.7, 0.26);
        self.f_snset_1021(M_6399.d[7].get(), 0.88, 0.36);
        self.f_snset_1021(M_6399.d[8].get(), 0.92, 0.46);
        self.f_snset_1021(M_6399.d[9].get(), 0.92, 0.58);
        self.f_snset_1021(M_6399.d[10].get(), 1.0, 0.58);
        self.f_snset_1021(M_6399.d[16].get(), 0.9, 0.5);
        self.f_snset_1021(M_6399.d[17].get(), 0.9, 0.5);
        self.f_snset_1021(M_6399.d[18].get(), 0.3, 0.7);
        self.f_snset_1021(M_6399.d[19].get(), 0.6, 0.7);
        self.f_snset_1021(M_6399.d[20].get(), 0.86, 0.5);
        self.f_snset_1021(M_6399.d[21].get(), 0.3, 0.6);
        y_6402 = 1;;
        'l2: while (y_6402 < 64) {
            x_6401 = 0;; p_6403 = ((y_6402 * 136) + 548);; i_2_9226 = (y_6402 * 128);; o_6404 = (i_2_9226 * 3);;
            'l3: while (x_6401 < 128) {
                'c3: {
                    m_6411 = self.g_B_4029.r().geti(p_6403);;
                    t_6412 = l_g_SNA_5859.get(m_6411);;
                    if (t_6412 < 0.01) {
                        break 'c3;
                    }
                    if self.f_isK_1010_0(&M_6399, (m_6411 as f64)) {
                        q_6406 = self.g_B_4029.r().geti((p_6403 - 136));;
                        if (!self.f_isK_1010_0(&M_6399, (q_6406 as f64)) || (((q_6406 as f64) < M_6399.d[12].get()) && ((m_6411 as f64) >= M_6399.d[12].get()))) {
                            q_2_9233 = 1.0;;
                        } else {
                            q_3_9234 = self.g_B_4029.r().geti((p_6403 - (2 * 136)));;
                            if ((y_6402 < 2) || (self.f_isK_1010_0(&M_6399, (q_3_9234 as f64)) && !(((q_3_9234 as f64) < M_6399.d[12].get()) && ((m_6411 as f64) >= M_6399.d[12].get())))) {
                                break 'c3;
                            }
                            q_2_9233 = 0.6;;
                        }
                        q_2_9233 = (q_2_9233 * self.f_smooth01_150_1((v_6407 - l_g_SNT_5860.get(m_6411)), 0, 0.2));;
                    } else {
                        if (((m_6411 as f64) == M_6399.d[16].get()) || ((m_6411 as f64) == M_6399.d[17].get())) {
                            q_5_9236 = self.g_B_4029.r().geti((p_6403 - 136));;
                            if (((q_5_9236 as f64) == M_6399.d[16].get()) || ((q_5_9236 as f64) == M_6399.d[17].get())) {
                                break 'c3;
                            }
                            q_2_9233 = self.f_smooth01_150_1((v_6407 - l_g_SNT_5860.get(m_6411)), 0, 0.2);;
                        } else {
                            if (((m_6411 as f64) == M_6399.d[13].get()) || ((m_6411 as f64) == M_6399.d[14].get())) {
                                q_2_9233 = self.f_smooth01_150_1((((v_6407 - l_g_SNT_5860.get(m_6411)) - ((9.min(l_g_DBC_5752.geti(i_2_9226)) as f64) * 0.035)) - (0.16 * l_g_NOI_5751.get(i_2_9226))), 0, 0.12);;
                            } else {
                                if (((((m_6411 as f64) == M_6399.d[21].get()) || ((m_6411 as f64) == M_6399.d[20].get())) || ((m_6411 as f64) == M_6399.d[18].get())) || ((m_6411 as f64) == M_6399.d[19].get())) {
                                    q_2_9233 = self.f_smooth01_150_1((v_6407 - l_g_SNT_5860.get(m_6411)), 0, 0.3);;
                                } else {
                                    q_2_9233 = self.f_smooth01_150_2(((v_6407 - (l_g_SNT_5860.get(m_6411) * (1.0 - (0.7 * sl_6410)))) - (l_g_NOI_5751.get(i_2_9226) * (0.62 + (0.3 * sl_6410)))), (-0.02), 0.07);;
                                }
                            }
                        }
                    }
                    q_2_9233 = (q_2_9233 * t_6412);;
                    if (q_2_9233 < 0.01) {
                        break 'c3;
                    }
                    t_2_9231 = (if ((m_6411 as f64) == M_6399.d[9].get()) { (0.26 * self.f_smooth01_150_2(l_g_NOI_5751.get(i_2_9226), 0.45, 0.7)) } else { (if ((m_6411 as f64) == M_6399.d[8].get()) { 0.24 } else { (if (((m_6411 as f64) == M_6399.d[14].get()) || ((m_6411 as f64) == M_6399.d[13].get())) { 0.4 } else { 0.06 }) }) });;
                    { let t0 = o_6404; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_6408.get(0) + ((d_6409.get(0) - c_6408.get(0)) * t_2_9231)) - (l_g_fb_5.geti(o_6404) as f64)) * q_2_9233)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6404 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_6408.get(1) + ((d_6409.get(1) - c_6408.get(1)) * t_2_9231)) - (l_g_fb_5.geti((o_6404 + 1)) as f64)) * q_2_9233)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6404 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_6408.get(2) + ((d_6409.get(2) - c_6408.get(2)) * t_2_9231)) - (l_g_fb_5.geti((o_6404 + 2)) as f64)) * q_2_9233)); l_g_fb_5.set(t6, t8);  };
                }
                x_6401 = x_6401 + 1; p_6403 = p_6403 + 1; i_2_9226 = i_2_9226 + 1; o_6404 = (o_6404 + 3);;
            }
            y_6402 = y_6402 + 1;
        }
    }

    fn f_pI_615_2(&self, x_4139: i64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + (x_4139 as f64)) + 548.0);
    }

    fn f_blend_1003_2(&self, o_6251: f64, c_6252: &Arr<f64>, a_6253: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6251; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6252.get(0) - (l_g_fb_5.getif(o_6251) as f64)) * a_6253)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_6251 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6252.get(1) - (l_g_fb_5.getif((o_6251 + 1.0)) as f64)) * a_6253)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_6251 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6252.get(2) - (l_g_fb_5.getif((o_6251 + 2.0)) as f64)) * a_6253)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_WET_1032(&self, S_6514: &R<S8>, M_6515: &R<S32>, w3_6516: [f64; 3], sk_6517: &Arr<f64>, g_6518: &Arr<f64>) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut i_6519: i64 = 0;
        let mut j_6520: i64 = 0;
        let mut p_6521: [f64; 3] = <[f64; 3]>::u();
        let mut x_6522: i64 = 0;
        let mut w_6523: f64 = f64::NAN;
        let mut a_6524: f64 = f64::NAN;
        let mut u_6525: f64 = f64::NAN;
        let mut T_6526: f64 = f64::NAN;
        let mut u_2_9308: f64 = f64::NAN;
        let mut j_2_9310: i64 = 0;
        let mut w_3_9313: f64 = f64::NAN;
        let mut x_3_9315: i64 = 0;
        a_6524 = self.f_clamp_2_0(S_6514.wet_.get(), 0, 1);
        T_6526 = S_6514.T_.get();
        i_6519 = 0;;
        'l1: while (i_6519 < 7) {
            'c1: {
                p_6521 = self.g_PUD_5874.get(i_6519);;
                u_6525 = self.f_clamp_2_0(((a_6524 * 8.0) - (i_6519 as f64)), 0, 1);;
                if (u_6525 < 0.05) {
                    break 'c1;
                }
                j_6520 = (-1);;
                'l2: while (j_6520 < 2) {
                    w_6523 = (((p_6521[2] * u_6525) * (if (j_6520 == 0) { 1.0 } else { 0.62 })) + (0.7 * m::sin((((i_6519 * 3) + j_6520) as f64))));;
                    x_6522 = i64f(m::ceil(((p_6521[0] + ((j_6520 as f64) * 1.5)) - w_6523)));;
                    'l3: while ((x_6522 as f64) <= ((p_6521[0] + ((j_6520 as f64) * 1.5)) + w_6523)) {
                        if ((((x_6522 >= 0) && (x_6522 < 128)) && ((p_6521[1] + (j_6520 as f64)) < 64.0)) && self.f_isG_1009_0(&M_6515, (self.g_B_4029.r().getif(self.f_pI_615_2(x_6522, (p_6521[1] + (j_6520 as f64)))) as f64))) {
                            self.f_blend_1003_2(((((p_6521[1] + (j_6520 as f64)) * 128.0) + (x_6522 as f64)) * 3.0), &sk_6517, (if (l_g_ZONE_130.getif((((p_6521[1] + (j_6520 as f64)) * 128.0) + (x_6522 as f64))) != 0) { 0.34 } else { 0.62 }));
                        }
                        x_6522 = x_6522 + 1;
                    }
                    j_6520 = j_6520 + 1;
                }
                if (S_6514.rnf_.get() > 0.1) {
                    u_2_9308 = (((T_6526 * 0.9) + ((i_6519 as f64) * 0.37)) % 1.0);;
                    w_3_9313 = ((u_2_9308 * p_6521[2]) * 0.7);;
                    j_2_9310 = (-1);;
                    'l4: while (j_2_9310 < 2) {
                        x_3_9315 = i64f(m::round((p_6521[0] + ((j_2_9310 as f64) * w_3_9313))));;
                        if (((x_3_9315 >= 0) && (x_3_9315 < 128)) && self.f_isG_1009_0(&M_6515, (self.g_B_4029.r().getif(self.f_pI_615_2(x_3_9315, p_6521[1])) as f64))) {
                            self.f_blend_1003_2((((p_6521[1] * 128.0) + (x_3_9315 as f64)) * 3.0), &g_6518, (0.6 * (1.0 - u_2_9308)));
                        }
                        j_2_9310 = (j_2_9310 + 2);;
                    }
                }
            }
            i_6519 = i_6519 + 1;
        }
    }

    fn f_L_SHINE_1030(&self, S_6494: &R<S8>, M_6495: &R<S32>, g_6496: &Arr<f64>, a_6497: f64) {
        let mut x_6498: i64 = 0;
        let mut y_6499: i64 = 0;
        let mut o_6500: i64 = 0;
        let mut p_6501: i64 = 0;
        let mut m_6502: i64 = 0;
        let mut v_6503: f64 = f64::NAN;
        y_6499 = 15;;
        'l1: while (y_6499 < 35) {
            x_6498 = 20;; p_6501 = (((y_6499 * 136) + 20) + 548);; o_6500 = (((y_6499 * 128) + 20) * 3);;
            'l2: while (x_6498 < 108) {
                'c2: {
                    m_6502 = self.g_B_4029.r().geti(p_6501);;
                    if ((!self.f_isK_1010_0(&M_6495, (m_6502 as f64)) || ((m_6502 as f64) == M_6495.d[2].get())) || ((m_6502 as f64) == M_6495.d[3].get())) {
                        break 'c2;
                    }
                    v_6503 = (m::sin((((x_6498 as f64) * 0.74) + (0.6 * m::sin(((y_6499 as f64) * 0.4))))) + (0.5 * m::sin(((((y_6499 as f64) * 0.33) - (S_6494.T_.get() * 0.9)) + ((x_6498 as f64) * 0.19)))));;
                    if (v_6503 > 0.75) {
                        self.f_blend_1003_0(o_6500, &g_6496, (a_6497 * (if (((m_6502 as f64) == M_6495.d[0].get()) || ((m_6502 as f64) == M_6495.d[1].get())) { 0.5 } else { 0.3 })));
                    }
                }
                x_6498 = x_6498 + 1; p_6501 = p_6501 + 1; o_6500 = (o_6500 + 3);;
            }
            y_6499 = y_6499 + 1;
        }
    }

    fn f_L_SHADE_1016(&self, S_6342: &R<S8>, a_6343: f64) {
        let l_g_SHT_5849 = self.g_SHT_5849.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6344: i64 = 0;
        let mut y_6345: i64 = 0;
        let mut o_6346: i64 = 0;
        let mut q_6347: i64 = 0;
        let mut x_2_9198: i64 = 0;
        let mut q_2_9200: f64 = f64::NAN;
        x_6344 = 0;;
        'l1: while (x_6344 < 900) {
            { let t0 = x_6344; let t1 = (1.0 - (a_6343 * (1.0 - self.f_smooth01_150_2((m::sin(((((((x_6344 as f64) / 5.0) - 10.0) - (S_6342.T_.get() * 6.4)) * 6.283185307179586) / 104.0)) + (0.18 * m::sin(((x_6344 as f64) * 0.11)))), (-0.2), 0.3)))); l_g_SHT_5849.set(t0, t1); };
            x_6344 = x_6344 + 1;
        }
        y_6345 = 14;;
        'l2: while (y_6345 < 64) {
            x_2_9198 = 0;; o_6346 = ((y_6345 * 128) * 3);;
            'l3: while (x_2_9198 < 128) {
                'c3: {
                    q_6347 = self.g_B_4029.r().geti((((y_6345 * 136) + x_2_9198) + 548));;
                    if (self.g_DD_4030.r().get(q_6347) < 0.85) {
                        break 'c3;
                    }
                    q_2_9200 = l_g_SHT_5849.get((((5 * x_2_9198) + 170) - (3 * (y_6345 - 14))));;
                    { let t2 = o_6346; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) * q_2_9200); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6346 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) * q_2_9200); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6346 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) * (0.25 + (0.75 * q_2_9200))); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9198 = x_2_9198 + 1; o_6346 = (o_6346 + 3);;
            }
            y_6345 = y_6345 + 1;
        }
    }

    fn f_L_CAST_1014(&self, S_6319: &R<S8>, M_6320: &R<S32>, w3_6321: [f64; 3], kc_6322: &Arr<f64>) {
        let mut i_6323: i64 = 0;
        let mut a_6324: R<S37> = <R<S37>>::u();
        let mut x_6325: i64 = 0;
        let mut y_6326: i64 = 0;
        let mut j_6327: i64 = 0;
        let mut c_6328: f64 = f64::NAN;
        let mut w_6329: f64 = f64::NAN;
        let mut z_6330: f64 = f64::NAN;
        let mut al_6331: f64 = f64::NAN;
        let mut m_6332: i64 = 0;
        let mut sx_6333: f64 = f64::NAN;
        let mut len_6334: i64 = 0;
        i_6323 = 0;;
        'l1: while (i_6323 < 4) {
            'c1: {
                a_6324 = S_6319.A_.r().dg(self.g_IDS_5728.get(i_6323));;
                if ((a_6324.x_.get() < -12.0) || (a_6324.x_.get() > 140.0)) {
                    break 'c1;
                }
                z_6330 = (self.g_SPEC_5785.dg(a_6324.id_.get())).z_.get();;
                y_6326 = i64f(m::round(a_6324.gyv_.get()));;
                sx_6333 = (((2.6 * w3_6321[1]) - (0.7 * w3_6321[0])) - (0.5 * w3_6321[2]));;
                len_6334 = i64f(m::round(((2.0 + ((4.0 * w3_6321[1]) * S_6319.eg_.get())) + (2.0 * w3_6321[2]))));;
                al_6331 = ((0.3 + (0.14 * w3_6321[1])) * (0.45 + (0.55 * S_6319.eg_.get())));;
                j_6327 = 0;;
                'l2: while (j_6327 < len_6334) {
                    if ((y_6326 + j_6327) > 63) {
                        break 'l2;
                    }
                    c_6328 = ((a_6324.x_.get() + (sx_6333 * (j_6327 as f64))) - ((1.0 * z_6330) * { let t0 = a_6324.fs_.get(); if tr(t0) { t0 } else { 1.0 } }));;
                    w_6329 = ((10.0 * z_6330) * m::sqrt(m::max(0.0, (1.0 - m::sq((((((j_6327 as f64) + 0.3) / ((len_6334 as f64) + 0.6)) * 1.5) - 0.5))))));;
                    x_6325 = i64f(m::ceil((c_6328 - w_6329)));;
                    'l3: while ((x_6325 as f64) <= (c_6328 + w_6329)) {
                        'c3: {
                            if ((x_6325 < 0) || (x_6325 >= 128)) {
                                break 'c3;
                            }
                            m_6332 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6325, (y_6326 + j_6327)));;
                            if !self.f_isG_1009_0(&M_6320, (m_6332 as f64)) {
                                break 'c3;
                            }
                            self.f_blend_1003_0(((((y_6326 + j_6327) * 128) + x_6325) * 3), &kc_6322, ((al_6331 * (1.0 - ((0.6 * (j_6327 as f64)) / (len_6334 as f64)))) * (if (m::abs(((x_6325 as f64) - c_6328)) > (w_6329 - 1.2)) { 0.5 } else { 1.0 })));
                        }
                        x_6325 = x_6325 + 1;
                    }
                    j_6327 = j_6327 + 1;
                }
            }
            i_6323 = i_6323 + 1;
        }
    }

    fn f_SPLASH_1024(&self, S_6424: &R<S8>, x_6425: f64, y_6426: f64, z_6427: f64) {
        let mut i_6428: i64 = 0;
        i_6428 = 0;;
        'l1: while (i_6428 < 9) {
            let _ = S_6424.dr__.get().push({ let t0: f64 = (x_6425 + (((i_6428 - 4) as f64) * 0.8)); let t1: f64 = (y_6426 - 1.0); let t2: f64 = (((((i_6428 - 4) * 5) as f64) * z_6427) + self.f_rR_135_0((-3), 3)); let t3: f64 = ((-((26.0 + (14.0 * self.f_hsh_84_0(((i_6428 as f64) * 3.3)))))) * z_6427); let t4: f64 = 1e-7; R::new(S23 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), l_: Cell::new(t4) }) });
            i_6428 = i_6428 + 1;
        }
        if (S_6424.dr__.r().len() > 60) {
            let _ = S_6424.dr__.r().splice(0.0, ((S_6424.dr__.r().len() - 60) as f64), vec![]);
        }
    }

    fn f_L_TRACK_1023(&self, S_6413: &R<S8>, M_6414: &R<S32>, w3_6415: [f64; 3], dt_6416: f64) {
        let mut i_6417: i64 = 0;
        let mut q_6418: Arr<f64> = <Arr<f64>>::u();
        let mut c_6419: Arr<f64> = <Arr<f64>>::u();
        let mut al_6420: f64 = f64::NAN;
        let mut a_6421: R<S37> = <R<S37>>::u();
        let mut n_6422: i64 = 0;
        let mut x_6423: i64 = 0;
        let mut i_2_9237: i64 = 0;
        c_6419 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![124.0, 156.0, 204.0]), Arr::of(vec![124.0, 104.0, 168.0]), Arr::of(vec![68.0, 96.0, 176.0])]), w3_6415);
        al_6420 = self.f_clamp_2_0(((S_6413.cov_.get() - 0.5) * 3.0), 0, 1);
        i_6417 = 0;;
        'l1: while (i_6417 < 4) {
            a_6421 = S_6413.A_.r().dg(self.g_IDS_5728.get(i_6417));;
            if tr(a_6421.land_.get()) {
                a_6421.land_.set(0.0);;
                x_6423 = i64f(m::round(a_6421.x_.get()));;
                if (((S_6413.cov_.get() > 0.55) && (x_6423 > 1)) && (x_6423 < 122)) {
                    let _ = S_6413.tr_.get().push(Arr::<f64>::of(vec![(x_6423 as f64), ((i64f(m::round(self.f_gyat_951_0((x_6423 as f64)))) + 1) as f64), a_6421.D_.get(), 1e-7]));
                    if (S_6413.tr_.r().len() > 60) {
                        let _ = S_6413.tr_.r().shift();
                    }
                }
                if (((S_6413.wet_.get() > 0.4) && (S_6413.cov_.get() < 0.5)) && ((a_6421.pl_.r()._1_.get() == Sym(158)) || (S_6413.wi_.get() == 8.0))) {
                    self.f_SPLASH_1024(&S_6413, (a_6421.x_.get() + (2.0 * a_6421.D_.get())), self.f_gyat_951_0(a_6421.x_.get()), (self.g_SPEC_5785.dg(a_6421.id_.get())).z_.get());
                }
            }
            i_6417 = i_6417 + 1;
        }
        if (al_6420 < 0.01) {
            if (S_6413.cov_.get() < 0.3) {
                S_6413.tr_.r().set_len(0.0);
            }
            return;
        }
        i_2_9237 = 0;;
        'l2: while (i_2_9237 < S_6413.tr_.r().len()) {
            q_6418 = S_6413.tr_.r().get(i_2_9237);;
            q_6418.set(3, m::min(1.0, (q_6418.get(3) + (dt_6416 * 3.0))));;
            n_6422 = 0;;
            'l3: while (n_6422 < 3) {
                if self.f_isG_1009_0(&M_6414, (self.g_B_4029.r().getif(self.f_pI_615_1(self.f_clamp_2_0((q_6418.get(0) + ((n_6422 as f64) * q_6418.get(2))), 0, 127), m::min(63.0, q_6418.get(1)))) as f64)) {
                    self.f_blend_1003_2((((m::min(63.0, q_6418.get(1)) * 128.0) + self.f_clamp_2_0((q_6418.get(0) + ((n_6422 as f64) * q_6418.get(2))), 0, 127)) * 3.0), &c_6419, ((0.7 * al_6420) * q_6418.get(3)));
                }
                n_6422 = n_6422 + 1;
            }
            i_2_9237 = i_2_9237 + 1;
        }
    }

    fn f_dot_1006(&self, x_6271: f64, y_6272: f64, d_6273: f64, c_6274: &Arr<f64>, a_6275: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_9164: i64 = 0;
        let mut y_2_9165: i64 = 0;
        x_2_9164 = i64f(m::floor(x_6271));;
        y_2_9165 = i64f(m::floor(y_6272));;
        if (((((x_2_9164 < 0) || (y_2_9165 < 0)) || (x_2_9164 >= 128)) || (y_2_9165 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_9165 * 136) + x_2_9164) + 548))) >= d_6273)) {
            return;
        }
        self.f_blend_1003_0((((y_2_9165 * 128) + x_2_9164) * 3), &c_6274, (if (l_g_ZONE_130.geti(((y_2_9165 * 128) + x_2_9164)) != 0) { (a_6275 * 0.6) } else { a_6275 }));
    }

    fn f_L_FALL_1029(&self, S_6481: &R<S8>, M_6482: &R<S32>, g_6483: &Arr<f64>, sk_6484: &Arr<f64>) {
        let mut i_6485: i64 = 0;
        let mut j_6486: i64 = 0;
        let mut y_6487: f64 = f64::NAN;
        let mut f_6488: [f64; 5] = <[f64; 5]>::u();
        let mut a_6489: f64 = f64::NAN;
        let mut w_6490: f64 = f64::NAN;
        let mut v_6491: f64 = f64::NAN;
        let mut x_6492: f64 = f64::NAN;
        let mut n_6493: f64 = f64::NAN;
        let mut y_2_9289: f64 = f64::NAN;
        let mut j_3_9292: i64 = 0;
        let mut v_3_9294: f64 = f64::NAN;
        let mut x_3_9296: f64 = f64::NAN;
        if (S_6481.fal_.get() < 0.03) {
            return;
        }
        i_6485 = 0;;
        'l1: while (i_6485 < 5) {
            'c1: {
                f_6488 = self.g_FALLS_5870.get(i_6485);;
                a_6489 = self.f_smooth01_150_2(S_6481.fal_.get(), (f_6488[4] * 0.8), ((f_6488[4] * 0.8) + 0.25));;
                if (a_6489 < 0.02) {
                    break 'c1;
                }
                w_6490 = (f_6488[3] + ((if (S_6481.flo_.get() > 0.7) { 1 } else { 0 }) as f64));;
                n_6493 = (f_6488[1] + ((f_6488[2] - f_6488[1]) * a_6489));;
                y_6487 = f_6488[1];;
                'l2: while (y_6487 < n_6493) {
                    j_6486 = 0;;
                    'l3: while ((j_6486 as f64) <= w_6490) {
                        'c3: {
                            v_6491 = (m::sin(((((y_6487 * 0.8) - (S_6481.T_.get() * 8.0)) + ((j_6486 as f64) * 2.1)) + (i_6485 as f64))) + (0.5 * m::sin((((y_6487 * 0.31) - (S_6481.T_.get() * 6.0)) + ((j_6486 * 4) as f64)))));;
                            if (v_6491 < (-0.85)) {
                                break 'c3;
                            }
                            x_6492 = ((f_6488[0] + (j_6486 as f64)) + (0.7 * m::sin(((y_6487 * 0.5) + f_6488[0]))));;
                            self.f_dot_1006(x_6492, y_6487, 1.75, &(if (v_6491 > 0.4) { g_6483.clone() } else { sk_6484.clone() }), (((if (v_6491 > 0.4) { 0.95 } else { 0.7 }) * m::min(1.0, (a_6489 * 2.0))) * (if (j_6486 != 0) { 0.7 } else { 1.0 })));
                        }
                        j_6486 = j_6486 + 1;
                    }
                    y_6487 = y_6487 + 1.0;
                }
                if (a_6489 > 0.6) {
                    j_3_9292 = 0;;
                    'l4: while (j_3_9292 < 6) {
                        v_3_9294 = (((S_6481.T_.get() * (1.2 + (0.3 * ((j_3_9292 % 3) as f64)))) + self.f_hsh_84_1((j_3_9292 + (i_6485 * 7)))) % 1.0);;
                        x_3_9296 = ((f_6488[0] + 0.5) + (((self.f_hsh_84_0((((j_3_9292 as f64) * 3.7) + (i_6485 as f64))) - 0.5) * 9.0) * v_3_9294));;
                        y_2_9289 = ((f_6488[2] - ((((1.0 + (2.4 * self.f_hsh_84_0(((j_3_9292 as f64) * 1.9)))) * 4.0) * v_3_9294) * (1.0 - v_3_9294))) + 0.5);;
                        self.f_dot_1006(x_3_9296, y_2_9289, 1.82, &g_6483, (0.7 * (1.0 - v_3_9294)));
                        j_3_9292 = j_3_9292 + 1;
                    }
                }
            }
            i_6485 = i_6485 + 1;
        }
    }

    fn f_CMIX3_1045(&self, w3_6625: [f64; 3]) -> Arr<Arr<f64>> {
        let mut i_6626: i64 = 0;
        let mut o_6627: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        o_6627 = Arr::<Arr<f64>>::of(vec![]);
        i_6626 = 0;;
        'l1: while (i_6626 < 6) {
            let _ = o_6627.clone().push(self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![self.g_TON_5892.at(0).get(i_6626), self.g_TON_5892.at(1).get(i_6626), self.g_TON_5892.at(2).get(i_6626)]), w3_6625));
            i_6626 = i_6626 + 1;
        }
        return o_6627.clone();
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S24>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8137: f64 = f64::NAN;
        let mut u_4_8139: f64 = f64::NAN;
        let mut n_2_8141: i64 = 0;
        let mut n_3_8142: i64 = 0;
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
                n_2_8141 = 0;;
                'l3: while (n_2_8141 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8141), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8141) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8141) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8141) * hw_3877[2])));;
                    n_2_8141 = n_2_8141 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8137 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8137)) + (self.f_lum_601(&b_3886) * u_2_8137)));;
                    n_3_8142 = 0;;
                    'l4: while (n_3_8142 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8142) * (1.0 - u_2_8137)) + (b_3886.get(n_3_8142) * u_2_8137)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8142); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8142))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8142 = n_3_8142 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8139 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8139)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8139)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8139)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S24>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S39> = <R<S39>>::u();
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
        let mut q_2_8124: f64 = f64::NAN;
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
                    q_2_8124 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8124) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8124 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8124 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8124 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8124) * a_3862) + (H_3849.getf((q_2_8124 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8124 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8124 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8124) * a_3862) + (U_3850.getf((q_2_8124 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8124 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8124 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S24>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S24>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
        let mut m_3897: R<S39> = <R<S39>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S24>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S24>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
        let mut m_3919: R<S39> = <R<S39>>::u();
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
        let mut lean_2_8160: f64 = f64::NAN;
        let mut run_2_8161: i64 = 0;
        let mut x_3_8163: i64 = 0;
        let mut k_3_8165: i64 = 0;
        let mut k_4_8166: f64 = f64::NAN;
        let mut k_5_8167: i64 = 0;
        let mut k_6_8168: i64 = 0;
        let mut k_7_8169: i64 = 0;
        let mut y0_3_8171: f64 = f64::NAN;
        let mut g_3_8173: f64 = f64::NAN;
        let mut n_3_8175: f64 = f64::NAN;
        let mut y_3_8178: f64 = f64::NAN;
        let mut y_4_8179: i64 = 0;
        let mut v_3_8181: f64 = f64::NAN;
        let mut v_4_8182: f64 = f64::NAN;
        let mut xx_2_8183: f64 = f64::NAN;
        let mut d_2_8184: i64 = 0;
        let mut i_3_8186: i64 = 0;
        let mut bn_3_8188: i64 = 0;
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
        x_3_8163 = best_3939;;
        k_3_8165 = (x_3_8163 - X_3915);;
        y0_3_8171 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8165) as f64));;
        g_3_8173 = self.f_gnd_603_0(&f_3914, x_3_8163);;
        f_3914.bx_.set((x_3_8163 as f64));;
        f_3914.by_.set(y0_3_8171);;
        n_3_8175 = (g_3_8173 - y0_3_8171);;
        lean_2_8160 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8181 = 0.0;;
        run_2_8161 = 0;;
        xx_3941 = (x_3_8163 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8178 = (y0_3_8171 - 3.0);;
        'l3: while (y_3_8178 < g_3_8173) {
            if ({ let o_ = run_2_8161; run_2_8161 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8163 as f64))) > (3.0 + (n_3_8175 * 0.2))) { (if (xx_3941 > (x_3_8163 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8166 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8181 = (((d_3928 as f64) * (if (k_4_8166 < 0.3) { 0.2 } else { (if (k_4_8166 < 0.65) { 0.5 } else { (if (k_4_8166 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8160);;
                run_2_8161 = (if ((v_3_8181 * v_3_8181) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8181), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8167 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8178, (if (y_3_8178 < y0_3_8171) { (0.35 + (0.2 * ((y_3_8178 - y0_3_8171) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8167 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8167 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8167) {
                    self.f_put_606(bn_3932, y_3_8178, (if (y_3_8178 < y0_3_8171) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8167 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8178, v_3_8181]);
            y_3_8178 = y_3_8178 + 1.0;
        }
        bn_3_8188 = (if (n_3_8175 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8186 = 0;;
        'l5: while (i_3_8186 < bn_3_8188) {
            'c5: {
                k_6_8168 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8186 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8188 as f64))) * n_3_8175))));;
                if (k_6_8168 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8168)[0];;
                by_3934 = S_3937.at(k_6_8168)[1];;
                d_2_8184 = (if ((i_3_8186 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8184 = (-d_2_8184);;
                }
                len_3935 = m::min(((g_3_8173 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8175)))) as f64));;
                v_4_8182 = ((d_2_8184 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8183 = (bx_3933 + (d_2_8184 as f64));;
                y_4_8179 = 1;;
                'l6: while ((y_4_8179 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8183)), (by_3934 + (y_4_8179 as f64)), (0.72 - ((0.5 * (y_4_8179 as f64)) / len_3935)), &f_3914);
                    k_7_8169 = i64f(m::round(xx_2_8183));;
                    xx_2_8183 = (xx_2_8183 + (v_4_8182 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8183)) - k_7_8169)).abs() > 1) && ((y_4_8179 as f64) < len_3935)) {
                        self.f_put_606((k_7_8169 + d_2_8184), (by_3934 + (y_4_8179 as f64)), (0.66 - ((0.5 * (y_4_8179 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8179 = y_4_8179 + 1;
                }
            }
            i_3_8186 = i_3_8186 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S24>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6891: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6891 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6891; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6891) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6891 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6891 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6891 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6891 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S24>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8196: f64 = f64::NAN;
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
                    q_2_8196 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8196)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8196)), (hb_3965 + ((246.0 - hb_3965) * q_2_8196)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S24>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S39> = <R<S39>>::u();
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
        let mut E_4005: R<S48> = <R<S48>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8198: f64 = f64::NAN;
        let mut R_2_8199: f64 = f64::NAN;
        let mut x_3_8202: f64 = f64::NAN;
        let mut x_4_8203: f64 = f64::NAN;
        let mut v_3_8205: f64 = f64::NAN;
        let mut v_4_8206: f64 = f64::NAN;
        let mut v_5_8207: f64 = f64::NAN;
        let mut v_6_8208: f64 = f64::NAN;
        let mut v_7_8209: f64 = f64::NAN;
        let mut v_8_8210: f64 = f64::NAN;
        let mut y_3_8212: f64 = f64::NAN;
        let mut y_4_8213: f64 = f64::NAN;
        let mut E_2_8215: R<S48> = <R<S48>>::u();
        let mut q_2_8216: f64 = f64::NAN;
        let mut p_3_8218: f64 = f64::NAN;
        let mut j_3_8221: f64 = f64::NAN;
        let mut i_3_8225: f64 = f64::NAN;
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
            R_2_8199 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8205 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8199);;
                if (v_3_8205 > 0.0) {
                    v_3_8205 = (v_3_8205 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8205) * v_3_8205)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8212 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8212 < h_3985) && ((y_3_8212 + Y_3987) < f_3974.y1_.get())) && ((y_3_8212 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8212 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8202 = xa_4000;;
            'l4: while (x_3_8202 < xb_4001) {
                'c4: {
                    e_2_8198 = 0.0;;
                    if ((x_3_8202 < 0.0) || (x_3_8202 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8202 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8202 < 0.0) { (((y_3_8212 * L_4006) - 1.0) - x_3_8202) } else { (((y_3_8212 * M_4007) + x_3_8202) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8198 = E_4005.m_.r().getf((if (x_3_8202 < 0.0) { (-1.0 - x_3_8202) } else { (x_3_8202 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8212 * w_3984) + x_3_8202);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8202 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8202));;
                            } else {
                                if (x_3_8202 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8202 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8212 + Y_3987) * bw_3976) + x_3_8202) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8206 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8198 != 0.0) {
                        v_4_8206 = (v_4_8206 + ((E_4005.v_.r().getf(q_3997) - v_4_8206) * e_2_8198));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8202 + 50.0)) * m_3982.gy_.r().getf(y_3_8212));;
                        v_4_8206 = (v_4_8206 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8206))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8207 = ((((i64f(m::floor(((v_4_8206 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8207 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8207 = 7.99;;
                        }
                        k_3996 = (v_5_8207 - ((i32f(v_5_8207) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8207) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8206) | i32i(0));;
                        v_4_8206 = (v_4_8206 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8206 } else { (if (v_4_8206 > 0.68) { ((v_4_8206 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8208 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8208 = (v_6_8208 + ((hz_4010.get(0) - v_6_8208) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8208 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8209 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8209 = (v_7_8209 + ((hz_4010.get(1) - v_7_8209) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8209 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8210 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8210 = (v_8_8210 + ((hz_4010.get(2) - v_8_8210) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8210 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8202 = x_3_8202 + 1.0;
            }
            y_3_8212 = y_3_8212 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8213 = f_3974.y0_.get();;
            'l5: while (y_4_8213 < Y_3987) {
                x_4_8203 = f_3974.x0_.get();;
                'l6: while (x_4_8203 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8218 = (x_4_8203 - (X_3986 as f64));;
                        if ((p_3_8218 < (-L_4006)) || (p_3_8218 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8218 < 0.0) || (p_3_8218 >= w_3984)) {
                            E_2_8215 = m_3982.en_.r().get((if (p_3_8218 < 0.0) { 0 } else { 1 }));;
                            q_2_8216 = (if (p_3_8218 < 0.0) { (-1.0 - p_3_8218) } else { (p_3_8218 - w_3984) });;
                            if ((E_2_8215.k_.r().getf(q_2_8216) * m_3982.a_.r().get(E_2_8215.p_.r().getif(q_2_8216))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8218) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8221 = (((y_4_8213 * bw_3976) + x_4_8203) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8221 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8225 = (((Y_3987 * bw_3976) + x_4_8203) * 3.0);;
                        buf_3975.setif(j_3_8221, buf_3975.getif(i_3_8225));;
                        buf_3975.setif((j_3_8221 + 1.0), buf_3975.getif((i_3_8225 + 1.0)));;
                        buf_3975.setif((j_3_8221 + 2.0), buf_3975.getif((i_3_8225 + 2.0)));;
                    }
                    x_4_8203 = x_4_8203 + 1.0;
                }
                y_4_8213 = y_4_8213 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_L_STORM_1044(&self, S_6617: &R<S8>, M_6618: &R<S32>, w3_6619: [f64; 3]) {
        let l_g_SKM_5889 = self.g_SKM_5889.sl();
        let mut x_6620: i64 = 0;
        let mut y_6621: i64 = 0;
        let mut p_6622: i64 = 0;
        let mut i_6623: i64 = 0;
        let mut t_6624: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        y_6621 = 0;; i_6623 = 0;;
        'l1: while (y_6621 < 64) {
            x_6620 = 0;; p_6622 = ((y_6621 * 136) + 548);;
            'l2: while (x_6620 < 128) {
                l_g_SKM_5889.seti(i_6623, (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6622)) < 0.85) { 1 } else { 0 }));;
                x_6620 = x_6620 + 1; p_6622 = p_6622 + 1; i_6623 = i_6623 + 1;
            }
            y_6621 = y_6621 + 1;
        }
        t_6624 = self.f_CMIX3_1045(w3_6619);;
        self.f_draw_610(&S_6617.stf_.get(), &self.g_fb_5, 128.0, 64.0, w3_6619, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_1004(Sym(117), &S_6617, w3_6619), self.f_SCOL_1004(Sym(117), &S_6617, w3_6619), self.f_mix_4(&self.f_SCOL_1004(Sym(117), &S_6617, w3_6619), &self.f_SCOL_1004(Sym(105), &S_6617, w3_6619), 0.24)]), &t_6624, &self.g_SKM_5889);
    }

    fn f_L_BOW_1051(&self, S_6683: &R<S8>, M_6684: &R<S32>, a_6685: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_6686: i64 = 0;
        let mut y_6687: i64 = 0;
        let mut d_6688: f64 = f64::NAN;
        let mut i_6689: i64 = 0;
        let mut c_6690: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        c_6690 = self.g_RBC_5898.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q_6691: Arr<f64> = b0_;         return self.f_C_1(&q_6691);
 });
        y_6687 = 8;;
        'l1: while (y_6687 < 42) {
            x_6686 = 0;;
            'l2: while (x_6686 < 66) {
                'c2: {
                    d_6688 = (m::sqrt(((((x_6686 - 12) * (x_6686 - 12)) as f64) + ((((y_6687 - 52) * (y_6687 - 52)) as f64) * 1.1))) - 40.0);;
                    if ((d_6688 < 0.0) || (d_6688 >= 6.0)) {
                        break 'c2;
                    }
                    i_6689 = i64f(m::floor(d_6688));;
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6686, y_6687))) > 1.3) {
                        break 'c2;
                    }
                    self.f_blend_1003_0((((y_6687 * 128) + x_6686) * 3), &c_6690.get(i_6689), ((a_6685 * (if (l_g_ZONE_130.geti(((y_6687 * 128) + x_6686)) != 0) { 0.34 } else { 0.55 })) * (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6686, y_6687))) > 0.8) { 0.6 } else { 1.0 })));
                }
                x_6686 = x_6686 + 1;
            }
            y_6687 = y_6687 + 1;
        }
    }

    fn f_L_MIRROR_1026(&self, S_6434: &R<S8>, M_6435: &R<S32>, w3_6436: [f64; 3]) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6437: i64 = 0;
        let mut y_6438: i64 = 0;
        let mut p_6439: i64 = 0;
        let mut o_6440: i64 = 0;
        let mut q_6441: i64 = 0;
        let mut s_6442: i64 = 0;
        let mut sx_6443: i64 = 0;
        let mut W__6444: Arr<f64> = <Arr<f64>>::u();
        let mut am_6445: f64 = f64::NAN;
        let mut al_6446: f64 = f64::NAN;
        let mut T_6447: f64 = f64::NAN;
        let mut oo_6448: i64 = 0;
        let mut u_6449: f64 = f64::NAN;
        let mut q_2_9247: i64 = 0;
        let mut s_2_9249: i64 = 0;
        let mut s_3_9250: f64 = f64::NAN;
        W__6444 = S_6434.W_.get();
        am_6445 = (((((0.5 + (1.25 * W__6444.get(5))) + (1.5 * W__6444.get(4))) + (1.2 * W__6444.get(2))) + (2.0 * W__6444.get(8))) + (0.8 * W__6444.get(9)));
        al_6446 = ((((0.84 - (0.2 * W__6444.get(1))) - (0.3 * ((W__6444.get(5) + W__6444.get(2)) + W__6444.get(9)))) - (0.36 * (W__6444.get(8) + W__6444.get(4)))) - (0.3 * S_6434.ice_.get()));
        T_6447 = S_6434.T_.get();
        if (al_6446 < 0.05) {
            return;
        }
        y_6438 = 36;;
        'l1: while (y_6438 < 53) {
            sx_6443 = 8.max(i64f(m::round((35.0 - (((y_6438 - 38) as f64) * 1.9)))));;
            u_6449 = m::sin((((y_6438 as f64) * 1.9) + (T_6447 * 1.3)));;
            x_6437 = 0;;
            'l2: while (x_6437 < 128) {
                'c2: {
                    p_6439 = (((y_6438 * 136) + x_6437) + 548);;
                    if ((self.g_B_4029.r().geti(p_6439) as f64) != M_6435.d[22].get()) {
                        break 'c2;
                    }
                    q_6441 = i64f(m::round((am_6445 * (u_6449 + (0.5 * m::sin(((((x_6437 as f64) * 0.21) + ((y_6438 as f64) * 2.3)) - (T_6447 * 1.7))))))));;
                    q_2_9247 = (x_6437 + q_6441);;
                    if (q_2_9247 < 0) {
                        q_2_9247 = 0;;
                    }
                    if (q_2_9247 > 127) {
                        q_2_9247 = 127;;
                    }
                    s_6442 = self.g_B_4029.r().geti((((sx_6443 * 136) + q_2_9247) + 548));;
                    o_6440 = (((y_6438 * 128) + x_6437) * 3);;
                    if (self.g_DD_4030.r().get(s_6442) > 2.0) {
                        s_2_9249 = 0;;
                        oo_6448 = (((4 * 128) + 40) * 3);;
                    } else {
                        oo_6448 = (((sx_6443 * 128) + q_2_9247) * 3);;
                    }
                    s_3_9250 = (al_6446 * (if (y_6438 < 38) { 0.5 } else { 1.0 }));;
                    { let t0 = o_6440; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((((l_g_fb_5.geti(oo_6448) as f64) * 0.95) - (l_g_fb_5.geti(o_6440) as f64)) * s_3_9250)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6440 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((((l_g_fb_5.geti((oo_6448 + 1)) as f64) * 0.95) - (l_g_fb_5.geti((o_6440 + 1)) as f64)) * s_3_9250)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6440 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((oo_6448 + 2)) - l_g_fb_5.geti((o_6440 + 2))) as f64) * s_3_9250)); l_g_fb_5.set(t6, t8);  };
                }
                x_6437 = x_6437 + 1;
            }
            y_6438 = y_6438 + 1;
        }
    }

    fn f_L_WATER_1027(&self, S_6450: &R<S8>, M_6451: &R<S32>, w3_6452: [f64; 3], g_6453: &Arr<f64>, sk_6454: &Arr<f64>) {
        let l_g_WL_5757 = self.g_WL_5757.sl();
        let l_g_WR_5758 = self.g_WR_5758.sl();
        let mut y_6455: i64 = 0;
        let mut x_6456: f64 = f64::NAN;
        let mut a_6457: f64 = f64::NAN;
        let mut b_6458: f64 = f64::NAN;
        let mut l_6459: f64 = f64::NAN;
        let mut r_6460: f64 = f64::NAN;
        let mut T_6461: f64 = f64::NAN;
        let mut i_6462: i64 = 0;
        let mut q_6463: f64 = f64::NAN;
        let mut o_6464: i64 = 0;
        let mut h_6465: f64 = f64::NAN;
        let mut pth_6466: f64 = f64::NAN;
        let mut n_6467: i64 = 0;
        let mut y_2_9254: i64 = 0;
        let mut i_3_9259: i64 = 0;
        let mut q_3_9261: f64 = f64::NAN;
        let mut q_4_9262: f64 = f64::NAN;
        let mut x_3_9264: f64 = f64::NAN;
        let mut a_3_9266: f64 = f64::NAN;
        let mut a_4_9267: f64 = f64::NAN;
        let mut b_2_9268: f64 = f64::NAN;
        let mut b_4_9270: i64 = 0;
        let mut b_5_9271: i64 = 0;
        let mut o_3_9273: i64 = 0;
        let mut o_4_9274: i64 = 0;
        let mut o_5_9275: i64 = 0;
        T_6461 = S_6450.T_.get();
        pth_6466 = ((S_6450.eg_.get() * w3_6452[2]) * 0.6);
        y_6455 = (36 + 1);;
        'l1: while (y_6455 < 53) {
            'c1: {
                l_6459 = m::max(0.0, l_g_WL_5757.get(y_6455));;
                r_6460 = m::min(127.0, l_g_WR_5758.get(y_6455));;
                h_6465 = ((r_6460 - l_6459) / 2.0);;
                if (h_6465 < 1.0) {
                    break 'c1;
                }
                i_6462 = 0;;
                'l2: while (i_6462 < 3) {
                    'c2: {
                        q_6463 = self.f_hsh_84_0((((y_6455 as f64) * 3.7) + ((i_6462 as f64) * 11.3)));;
                        x_6456 = ((((l_6459 + r_6460) / 2.0) + ((((q_6463 * 2.0) - 1.0) * h_6465) * 0.86)) + (1.5 * m::sin(((T_6461 * 0.5) + (y_6455 as f64)))));;
                        a_6457 = (1.4 + (q_6463 * 3.4));;
                        b_6458 = m::sin((((S_6450.wp_.get() * (0.8 + q_6463)) - ((y_6455 as f64) * 1.1)) + ((i_6462 as f64) * 2.1)));;
                        if (b_6458 < 0.15) {
                            break 'c2;
                        }
                        b_2_9268 = (((b_6458 - 0.15) * 0.62) * (1.0 - (0.7 * S_6450.ice_.get())));;
                        o_6464 = i64f(m::ceil((x_6456 - a_6457)));;
                        'l3: while ((o_6464 as f64) <= (x_6456 + a_6457)) {
                            if (((o_6464 >= 0) && (o_6464 < 128)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(o_6464, y_6455)) as f64) == M_6451.d[22].get())) {
                                self.f_blend_1003_0((((y_6455 * 128) + o_6464) * 3), &g_6453, b_2_9268);
                            }
                            o_6464 = o_6464 + 1;
                        }
                    }
                    i_6462 = i_6462 + 1;
                }
                if (pth_6466 > 0.05) {
                    a_3_9266 = ((1.6 + (((y_6455 - 38) as f64) * 0.22)) + (0.9 * m::sin(((T_6461 * 1.7) + ((y_6455 as f64) * 1.7)))));;
                    q_3_9261 = (self.g_SUN_5729.at(2)[0] + (0.6 * m::sin((((y_6455 as f64) * 2.3) + T_6461))));;
                    o_3_9273 = i64f(m::ceil((q_3_9261 - a_3_9266)));;
                    'l4: while ((o_3_9273 as f64) <= (q_3_9261 + a_3_9266)) {
                        if ((self.g_B_4029.r().geti(self.f_pI_615_0(o_3_9273, y_6455)) as f64) == M_6451.d[22].get()) {
                            self.f_blend_1003_0((((y_6455 * 128) + o_3_9273) * 3), &g_6453, pth_6466);
                        }
                        o_3_9273 = o_3_9273 + 1;
                    }
                }
                if (S_6450.ice_.get() > 0.1) {
                    o_4_9274 = i64f(m::ceil(l_6459));;
                    'l5: while ((o_4_9274 as f64) < r_6460) {
                        if (((self.g_B_4029.r().geti(self.f_pI_615_0(o_4_9274, y_6455)) as f64) == M_6451.d[22].get()) && ((((o_4_9274 as f64) - l_6459) < ((7.0 * S_6450.ice_.get()) + (3.0 * m::sin(((y_6455 as f64) * 2.1))))) || ((r_6460 - (o_4_9274 as f64)) < ((7.0 * S_6450.ice_.get()) + (3.0 * m::sin(((y_6455 as f64) * 1.7))))))) {
                            self.f_blend_1003_0((((y_6455 * 128) + o_4_9274) * 3), &g_6453, (0.5 * S_6450.ice_.get()));
                        }
                        o_4_9274 = o_4_9274 + 1;
                    }
                }
            }
            y_6455 = y_6455 + 1;
        }
        if (S_6450.rnf_.get() > 0.08) {
            i_3_9259 = 0;;
            'l6: while (i_3_9259 < 9) {
                q_4_9262 = (((T_6461 * 1.1) + ((i_3_9259 as f64) * 0.31)) % 1.0);;
                n_6467 = i64f(m::floor(((T_6461 * 1.1) + ((i_3_9259 as f64) * 0.31))));;
                x_3_9264 = (22.0 + (62.0 * self.f_hsh_84_0((((n_6467 as f64) * 3.1) + ((i_3_9259 as f64) * 7.7)))));;
                y_2_9254 = (40 + i64f(m::floor((8.0 * self.f_hsh_84_0((((n_6467 as f64) * 5.3) + (i_3_9259 as f64)))))));;
                a_4_9267 = (0.7 + (q_4_9262 * 2.6));;
                o_5_9275 = (-1);;
                'l7: while (o_5_9275 < 2) {
                    b_4_9270 = i64f(m::round((x_3_9264 + ((o_5_9275 as f64) * a_4_9267))));;
                    if ((self.g_B_4029.r().geti(self.f_pI_615_0(self.f_clamp_2_2(b_4_9270, 0, 127), y_2_9254)) as f64) == M_6451.d[22].get()) {
                        self.f_blend_1003_0((((y_2_9254 * 128) + b_4_9270) * 3), &g_6453, ((0.75 * (1.0 - q_4_9262)) * m::min(1.0, (S_6450.rnf_.get() * 2.0))));
                    }
                    o_5_9275 = (o_5_9275 + 2);;
                }
                if (q_4_9262 > 0.3) {
                    b_5_9271 = i64f(m::round(x_3_9264));;
                    if ((self.g_B_4029.r().geti(self.f_pI_615_0(b_5_9271, (y_2_9254 - 1))) as f64) == M_6451.d[22].get()) {
                        self.f_blend_1003_0(((((y_2_9254 - 1) * 128) + b_5_9271) * 3), &g_6453, (0.4 * (1.0 - q_4_9262)));
                    }
                }
                i_3_9259 = i_3_9259 + 1;
            }
        }
    }

    fn f_L_FLOOD_1028(&self, S_6468: &R<S8>, M_6469: &R<S32>, g_6470: &Arr<f64>) {
        let l_g_WL_5757 = self.g_WL_5757.sl();
        let l_g_WR_5758 = self.g_WR_5758.sl();
        let mut i_6471: i64 = 0;
        let mut x_6472: f64 = f64::NAN;
        let mut y_6473: i64 = 0;
        let mut u_6474: f64 = f64::NAN;
        let mut o_6475: i64 = 0;
        let mut T_6476: f64 = f64::NAN;
        let mut l_6477: f64 = f64::NAN;
        let mut r_6478: f64 = f64::NAN;
        let mut w_6479: f64 = f64::NAN;
        let mut j_6480: i64 = 0;
        T_6476 = S_6468.T_.get();
        if (S_6468.flo_.get() < 0.3) {
            return;
        }
        i_6471 = 0;;
        'l1: while (i_6471 < 16) {
            u_6474 = (((T_6476 * (0.16 + (0.06 * self.f_hsh_84_1(i_6471)))) + self.f_hsh_84_0(((i_6471 as f64) * 5.3))) % 1.0);;
            y_6473 = (38 + (i_6471 % 14));;
            l_6477 = l_g_WL_5757.get(y_6473);;
            r_6478 = l_g_WR_5758.get(y_6473);;
            x_6472 = (r_6478 - ((r_6478 - l_6477) * u_6474));;
            w_6479 = (4.0 + (5.0 * self.f_hsh_84_0(((i_6471 as f64) * 2.7))));;
            j_6480 = 0;;
            'l2: while ((j_6480 as f64) < w_6479) {
                o_6475 = i64f(m::round((x_6472 + (j_6480 as f64))));;
                if (((o_6475 >= 0) && (o_6475 < 128)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(o_6475, y_6473)) as f64) == M_6469.d[22].get())) {
                    self.f_blend_1003_0((((y_6473 * 128) + o_6475) * 3), &g_6470, ((0.6 * S_6468.flo_.get()) * m::sin(((((j_6480 as f64) + 0.5) / w_6479) * 3.141592653589793))));
                }
                j_6480 = j_6480 + 1;
            }
            i_6471 = i_6471 + 1;
        }
    }

    fn f_blend_1003_3(&self, o_6251: f64, c_6252: [f64; 3], a_6253: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6251; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6252[0] - (l_g_fb_5.getif(o_6251) as f64)) * a_6253)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_6251 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6252[1] - (l_g_fb_5.getif((o_6251 + 1.0)) as f64)) * a_6253)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_6251 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6252[2] - (l_g_fb_5.getif((o_6251 + 2.0)) as f64)) * a_6253)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_L_STAR_1043(&self, S_6606: &R<S8>, M_6607: &R<S32>, a_6608: f64, mw_6609: f64) {
        let l_g_MWY_5886 = self.g_MWY_5886.sl();
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut i_6610: i64 = 0;
        let mut q_6611: Arr<f64> = <Arr<f64>>::u();
        let mut x_6612: i64 = 0;
        let mut y_6613: i64 = 0;
        let mut p_6614: i64 = 0;
        let mut o_6615: i64 = 0;
        let mut z_6616: f64 = f64::NAN;
        let mut i_3_9348: i64 = 0;
        if (mw_6609 > 0.03) {
            y_6613 = 0;;
            'l1: while (y_6613 < 33) {
                x_6612 = 30;; p_6614 = (((y_6613 * 136) + 30) + 548);; i_6610 = ((y_6613 * 128) + 30);; o_6615 = (i_6610 * 3);;
                'l2: while (x_6612 < 124) {
                    if ((l_g_MWY_5886.get(i_6610) > 0.0) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6614)) < 0.1)) {
                        self.f_blend_1003_1(o_6615, [196.0, 206.0, 255.0], ((l_g_MWY_5886.get(i_6610) * mw_6609) * (if (l_g_ZONE_130.geti(i_6610) != 0) { 0.5 } else { 1.0 })));
                    }
                    x_6612 = x_6612 + 1; p_6614 = p_6614 + 1; i_6610 = i_6610 + 1; o_6615 = (o_6615 + 3);;
                }
                y_6613 = y_6613 + 1;
            }
        }
        i_3_9348 = 0;;
        'l3: while (i_3_9348 < self.g_STR_5885.len()) {
            q_6611 = self.g_STR_5885.get(i_3_9348);;
            if ((self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(q_6611.get(0), q_6611.get(1)))) < 0.1) && (tr(q_6611.get(4)) || (((m::abs((q_6611.get(0) - self.g_SUN_5729.at(2)[0])) > 7.0) || (m::abs((q_6611.get(1) - self.g_SUN_5729.at(2)[1])) > 7.0)) && ((m::abs((q_6611.get(0) - 66.0)) > 6.0) || (q_6611.get(1) > 14.0))))) {
                z_6616 = ((a_6608 * m::min(1.0, q_6611.get(2))) * (0.86 + (0.14 * m::sin(((S_6606.T_.get() * 0.7) + q_6611.get(3))))));;
                self.f_blend_1003_3((((q_6611.get(1) * 128.0) + q_6611.get(0)) * 3.0), (if ((i_3_9348 % 5) != 0) { [240.0, 246.0, 255.0] } else { [255.0, 232.0, 206.0] }), (z_6616 * (if (l_g_ZONE_130.getif(((q_6611.get(1) * 128.0) + q_6611.get(0))) != 0) { 0.6 } else { 1.0 })));
            }
            i_3_9348 = i_3_9348 + 1;
        }
    }

    fn f_L_RIM_1048(&self, S_6649: &R<S8>, M_6650: &R<S32>, g_6651: &Arr<f64>, a_6652: f64) {
        let mut i_6653: i64 = 0;
        let mut b_6654: R<S37> = <R<S37>>::u();
        let mut x_6655: i64 = 0;
        let mut y_6656: i64 = 0;
        let mut x0_6657: i64 = 0;
        let mut x1_6658: i64 = 0;
        let mut p_6659: i64 = 0;
        let mut d_6660: f64 = f64::NAN;
        let mut l_6661: i64 = 0;
        let mut y1_6662: i64 = 0;
        l_6661 = (if (S_6649.w3_.get()[1] > S_6649.w3_.get()[2]) { (-1) } else { 0 });
        i_6653 = 0;;
        'l1: while (i_6653 < 4) {
            'c1: {
                b_6654 = S_6649.A_.r().dg(self.g_IDS_5728.get(i_6653));;
                if ((b_6654.x_.get() < -20.0) || (b_6654.x_.get() > 148.0)) {
                    break 'c1;
                }
                x0_6657 = (i32i(1.max(i64f(m::floor((b_6654.x_.get() - 20.0))))) | i32i(0));;
                x1_6658 = (i32i(126.min(i64f(m::floor((b_6654.x_.get() + 20.0))))) | i32i(0));;
                y1_6662 = (i32i((i64f(m::floor(b_6654.gyv_.get())) - 1)) | i32i(0));;
                y_6656 = (i32i(1.max((y1_6662 - 29))) | i32i(0));;
                'l2: while (y_6656 < y1_6662) {
                    x_6655 = x0_6657;; p_6659 = (((y_6656 * 136) + x0_6657) + 548);;
                    'l3: while (x_6655 < x1_6658) {
                        'c3: {
                            d_6660 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6659));;
                            if ((d_6660 < 4.15) || (d_6660 > 4.3)) {
                                break 'c3;
                            }
                            if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6659 - 136))) < 4.1) {
                                self.f_blend_1003_0((((y_6656 * 128) + x_6655) * 3), &g_6651, a_6652);
                            } else {
                                if ((l_6661 != 0) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6659 + l_6661))) < 4.1)) {
                                    self.f_blend_1003_0((((y_6656 * 128) + x_6655) * 3), &g_6651, (a_6652 * 0.7));
                                }
                            }
                        }
                        x_6655 = x_6655 + 1; p_6659 = p_6659 + 1;
                    }
                    y_6656 = y_6656 + 1;
                }
            }
            i_6653 = i_6653 + 1;
        }
    }

    fn f_L_BACK_1047(&self, S_6638: &R<S8>, M_6639: &R<S32>, w3_6640: [f64; 3]) {
        let mut i_6641: i64 = 0;
        let mut a_6642: R<S37> = <R<S37>>::u();
        let mut x_6643: i64 = 0;
        let mut y_6644: i64 = 0;
        let mut q_6645: f64 = f64::NAN;
        let mut c_6646: Arr<f64> = <Arr<f64>>::u();
        let mut d_6647: f64 = f64::NAN;
        let mut z_6648: f64 = f64::NAN;
        q_6645 = self.f_clamp_2_0(((S_6638.W_.r().get(3) * 1.3) - 0.2), 0, 1);
        c_6646 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![240.0, 228.0, 248.0]), Arr::of(vec![200.0, 216.0, 255.0])]), w3_6640);
        if (q_6645 < 0.05) {
            return;
        }
        i_6641 = 0;;
        'l1: while (i_6641 < 4) {
            'c1: {
                a_6642 = S_6638.A_.r().dg(self.g_IDS_5728.get(i_6641));;
                if (a_6642.hp_.get() >= 0.0) {
                    break 'c1;
                }
                z_6648 = (self.g_SPEC_5785.dg(a_6642.id_.get())).z_.get();;
                x_6643 = i64f(m::ceil((a_6642.x_.get() - (7.0 * z_6648))));;
                'l2: while ((x_6643 as f64) < (a_6642.x_.get() + (6.0 * z_6648))) {
                    'c2: {
                        if ((x_6643 < 0) || (x_6643 > 127)) {
                            break 'c2;
                        }
                        y_6644 = 1.max(i64f(m::round((a_6642.gyv_.get() - (24.0 * z_6648)))));;
                        'l3: while ((y_6644 as f64) < (a_6642.gyv_.get() - 3.0)) {
                            d_6647 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6643, y_6644)));;
                            if ((d_6647 >= 4.15) && (d_6647 < 4.3)) {
                                if (((y_6644 as f64) > (a_6642.hy_.get() + 4.0)) || ((((x_6643 as f64) - a_6642.hx_.get()) * a_6642.D_.get()) < -4.0)) {
                                    self.f_blend_1003_0((((y_6644 * 128) + x_6643) * 3), &c_6646, (q_6645 * 0.9));
                                    self.f_blend_1003_0(((((y_6644 + 1) * 128) + x_6643) * 3), &c_6646, (q_6645 * 0.6));
                                }
                                break 'l3;
                            }
                            y_6644 = y_6644 + 1;
                        }
                    }
                    x_6643 = x_6643 + 1;
                }
            }
            i_6641 = i_6641 + 1;
        }
    }

    fn f_L_STEAM_1049(&self, S_6663: &R<S8>, M_6664: &R<S32>, c_6665: &Arr<f64>, a_6666: f64) {
        let mut i_6667: i64 = 0;
        let mut j_6668: i64 = 0;
        let mut u_6669: f64 = f64::NAN;
        let mut x_6670: f64 = f64::NAN;
        let mut y_6671: f64 = f64::NAN;
        let mut n_6672: f64 = f64::NAN;
        i_6667 = 0;;
        'l1: while (i_6667 < 7) {
            u_6669 = (((S_6663.T_.get() * 0.07) + ((i_6667 as f64) * 0.143)) % 1.0);;
            x_6670 = (30.0 + (72.0 * self.f_hsh_84_0((((i_6667 as f64) * 3.7) + (i64f(m::floor(((S_6663.T_.get() * 0.07) + ((i_6667 as f64) * 0.143)))) as f64)))));;
            j_6668 = 0;;
            'l2: while (j_6668 < 9) {
                y_6671 = ((37.0 - (u_6669 * 13.0)) - (j_6668 as f64));;
                n_6672 = (self.f_vn_949((((j_6668 as f64) * 0.6) + ((i_6667 * 9) as f64)), (S_6663.T_.get() * 0.5)) - 0.35);;
                if (n_6672 > 0.0) {
                    self.f_dot_1006(((x_6670 + ((j_6668 as f64) * 0.7)) + (2.0 * m::sin(((((j_6668 as f64) * 0.5) + (S_6663.T_.get() * 0.6)) + (i_6667 as f64))))), y_6671, 2.05, &c_6665, (((a_6666 * n_6672) * 2.0) * m::sin((u_6669 * 3.141592653589793))));
                    self.f_dot_1006((((x_6670 + ((j_6668 as f64) * 0.7)) + 1.0) + (2.0 * m::sin(((((j_6668 as f64) * 0.5) + (S_6663.T_.get() * 0.6)) + (i_6667 as f64))))), y_6671, 2.05, &c_6665, ((a_6666 * n_6672) * m::sin((u_6669 * 3.141592653589793))));
                }
                j_6668 = j_6668 + 1;
            }
            i_6667 = i_6667 + 1;
        }
    }

    fn f_L_FOG_1020(&self, S_6380: &R<S8>, M_6381: &R<S32>, c_6382: &Arr<f64>, a_6383: f64) {
        let l_g_ALF_5855 = self.g_ALF_5855.sl();
        let l_g_ALB_5856 = self.g_ALB_5856.sl();
        let l_g_GYT_5750 = self.g_GYT_5750.sl();
        let l_g_DBC_5752 = self.g_DBC_5752.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6384: i64 = 0;
        let mut d_6385: f64 = f64::NAN;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut p_6388: i64 = 0;
        let mut o_6389: i64 = 0;
        let mut q_6390: f64 = f64::NAN;
        let mut u_6391: f64 = f64::NAN;
        let mut T_6392: f64 = f64::NAN;
        let mut br_6393: f64 = f64::NAN;
        let mut w_6394: f64 = f64::NAN;
        let mut i_2_9216: i64 = 0;
        let mut d_3_9218: i64 = 0;
        let mut d_4_9219: f64 = f64::NAN;
        T_6392 = S_6380.T_.get();
        br_6393 = (0.5 + (0.5 * m::sin(((T_6392 * 0.36) - 0.8))));
        i_6384 = 0;;
        'l1: while (i_6384 < 54) {
            d_6385 = self.g_DD_4030.r().get(i_6384);;
            l_g_ALF_5855.set(i_6384, (if (d_6385 < 0.85) { 0.0 } else { (if (d_6385 < 1.3) { 0.97 } else { (if (d_6385 < 1.75) { 0.96 } else { (if (d_6385 < 2.05) { 0.9 } else { (if (d_6385 < 2.25) { 0.72 } else { (if (d_6385 < 2.35) { 0.62 } else { (if (d_6385 < 3.0) { 0.4 } else { (if (d_6385 < 3.7) { 0.3 } else { (if (d_6385 < 4.0) { 0.12 } else { (if (d_6385 < 5.0) { 0.6 } else { 0.2 }) }) }) }) }) }) }) }) }) }));;
            l_g_ALB_5856.set(i_6384, (if (d_6385 < 1.0) { 4.4 } else { (if (d_6385 < 1.4) { (3.4 - (1.4 * br_6393)) } else { (if (d_6385 < 1.68) { (9.0 - (3.4 * br_6393)) } else { 3.0 }) }) }));;
            i_6384 = i_6384 + 1;
        }
        { let t2 = M_6381.d[15].get(); let t3 = { let t0 = M_6381.d[23].get(); let t1 = 0.5; l_g_ALF_5855.setf(t0, t1); t1 }; l_g_ALF_5855.setf(t2, t3); };
        l_g_ALF_5855.setf(M_6381.d[24].get(), 0.3);;
        l_g_ALF_5855.setf(M_6381.d[22].get(), 0.66);;
        y_6387 = 14;;
        'l2: while (y_6387 < 64) {
            u_6391 = (1.5 * m::sin((((y_6387 as f64) * 0.4) - (T_6392 * 0.3))));;
            w_6394 = (0.55 + (0.45 * m::sin(((((y_6387 - 40) as f64) * 0.34) - (T_6392 * 0.12)))));;
            x_6386 = 0;; p_6388 = ((y_6387 * 136) + 548);; i_2_9216 = (y_6387 * 128);; o_6389 = (i_2_9216 * 3);;
            'l3: while (x_6386 < 128) {
                'c3: {
                    d_3_9218 = self.g_B_4029.r().geti(p_6388);;
                    q_6390 = l_g_ALF_5855.get(d_3_9218);;
                    if (q_6390 < 0.01) {
                        break 'c3;
                    }
                    if ((self.g_DD_4030.r().get(d_3_9218) > 4.1) && (self.g_DD_4030.r().get(d_3_9218) < 5.0)) {
                        q_6390 = (0.72 * self.f_smooth01_150_2(((y_6387 as f64) + (1.2 * m::sin((((x_6386 as f64) * 0.14) + (T_6392 * 0.5))))), (l_g_GYT_5750.get((x_6386 + 40)) - 10.0), (l_g_GYT_5750.get((x_6386 + 40)) - 3.0)));;
                    } else {
                        if (q_6390 > 0.94) {
                            d_4_9219 = (((((l_g_DBC_5752.geti(i_2_9216) as f64) + (1.2 * m::sin((((x_6386 as f64) * 0.12) + (T_6392 * 0.4))))) + (u_6391 * 0.5)) / l_g_ALB_5856.get(d_3_9218)) - 0.35);;
                            if (d_4_9219 <= 0.0) {
                                break 'c3;
                            }
                            if (d_4_9219 < 1.0) {
                                q_6390 = (q_6390 * d_4_9219);;
                            }
                        } else {
                            q_6390 = (q_6390 * ((0.86 + (0.3 * w_6394)) + (0.16 * m::sin(((((x_6386 as f64) * 0.07) + ((y_6387 as f64) * 0.2)) - (T_6392 * 0.4))))));;
                            if (q_6390 > 0.96) {
                                q_6390 = 0.96;;
                            }
                        }
                    }
                    q_6390 = (q_6390 * a_6383);;
                    { let t4 = o_6389; let t5 = l_g_fb_5.geti(t4); let t6 = ((t5 as f64) + ((c_6382.get(0) - (l_g_fb_5.geti(o_6389) as f64)) * q_6390)); l_g_fb_5.set(t4, t6);  };
                    { let t7 = (o_6389 + 1); let t8 = l_g_fb_5.geti(t7); let t9 = ((t8 as f64) + ((c_6382.get(1) - (l_g_fb_5.geti((o_6389 + 1)) as f64)) * q_6390)); l_g_fb_5.set(t7, t9);  };
                    { let t10 = (o_6389 + 2); let t11 = l_g_fb_5.geti(t10); let t12 = ((t11 as f64) + ((c_6382.get(2) - (l_g_fb_5.geti((o_6389 + 2)) as f64)) * q_6390)); l_g_fb_5.set(t10, t12);  };
                }
                x_6386 = x_6386 + 1; p_6388 = p_6388 + 1; i_2_9216 = i_2_9216 + 1; o_6389 = (o_6389 + 3);;
            }
            y_6387 = y_6387 + 1;
        }
    }

    fn f_L_FRONT_1031(&self, S_6504: &R<S8>, M_6505: &R<S32>, c_6506: &Arr<f64>, a_6507: f64) {
        let mut x_6508: i64 = 0;
        let mut y_6509: i64 = 0;
        let mut u_6510: f64 = f64::NAN;
        let mut cx_6511: f64 = f64::NAN;
        let mut q_6512: f64 = f64::NAN;
        let mut p_6513: i64 = 0;
        let mut u_3_9306: f64 = f64::NAN;
        cx_6511 = ((((S_6504.T_.get() * 9.0) + 60.0) % 210.0) - 40.0);
        y_6509 = 16;;
        'l1: while (y_6509 < 48) {
            x_6508 = 0;; p_6513 = ((y_6509 * 136) + 548);;
            'l2: while (x_6508 < 128) {
                'c2: {
                    q_6512 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6513));;
                    if ((q_6512 < 0.85) || (q_6512 > 2.35)) {
                        break 'c2;
                    }
                    u_6510 = ((((x_6508 as f64) + (((y_6509 - 16) as f64) * 0.5)) - cx_6511) / 25.0);;
                    if ((u_6510 < -1.0) || (u_6510 > 1.0)) {
                        break 'c2;
                    }
                    u_3_9306 = (((1.0 - (u_6510 * u_6510)) * (0.84 + (0.16 * m::sin((((x_6508 as f64) + ((y_6509 as f64) * 0.5)) * 0.9))))) * (if (y_6509 > 38) { (1.0 - (((y_6509 - 38) as f64) / 10.0)) } else { 1.0 }));;
                    self.f_blend_1003_0((((y_6509 * 128) + x_6508) * 3), &c_6506, (a_6507 * u_3_9306));
                }
                x_6508 = x_6508 + 1; p_6513 = p_6513 + 1;
            }
            y_6509 = y_6509 + 1;
        }
    }

    fn f_L_DUST_1050(&self, S_6673: &R<S8>, M_6674: &R<S32>, c_6675: &Arr<f64>, a_6676: f64) {
        let mut x_6677: i64 = 0;
        let mut y_6678: i64 = 0;
        let mut p_6679: i64 = 0;
        let mut q_6680: f64 = f64::NAN;
        let mut v_6681: f64 = f64::NAN;
        let mut T_6682: f64 = f64::NAN;
        T_6682 = S_6673.wp_.get();
        y_6678 = 24;;
        'l1: while (y_6678 < 43) {
            x_6677 = 0;; p_6679 = ((y_6678 * 136) + 548);;
            'l2: while (x_6677 < 128) {
                'c2: {
                    q_6680 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6679));;
                    if ((q_6680 < 0.85) || (q_6680 > 2.35)) {
                        break 'c2;
                    }
                    v_6681 = (((self.f_vn_949((((x_6677 as f64) * 0.055) - (T_6682 * 1.15)), (((y_6678 as f64) * 0.3) + (0.012 * (x_6677 as f64)))) - 0.42) - (0.03 * ((y_6678 - 34).abs() as f64))) + (0.12 * m::sin((((x_6677 as f64) * 0.06) - (T_6682 * 0.9)))));;
                    if (v_6681 > 0.0) {
                        self.f_blend_1003_0((((y_6678 * 128) + x_6677) * 3), &c_6675, (a_6676 * m::min(1.0, ((i64f(m::ceil((v_6681 * 9.0))) as f64) / 3.0))));
                    }
                }
                x_6677 = x_6677 + 1; p_6679 = p_6679 + 1;
            }
            y_6678 = y_6678 + 1;
        }
    }

    fn f_L_ICE_1037(&self, S_6572: &R<S8>, M_6573: &R<S32>, w3_6574: [f64; 3]) {
        let mut i_6575: i64 = 0;
        let mut j_6576: i64 = 0;
        let mut p_6577: [f64; 3] = <[f64; 3]>::u();
        let mut c_6578: Arr<f64> = <Arr<f64>>::u();
        let mut l_6579: f64 = f64::NAN;
        c_6578 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![248.0, 255.0, 255.0]), Arr::of(vec![255.0, 232.0, 220.0]), Arr::of(vec![212.0, 236.0, 255.0])]), w3_6574);
        i_6575 = 0;;
        'l1: while (i_6575 < self.g_ICE_5881.len()) {
            p_6577 = self.g_ICE_5881.get(i_6575);;
            l_6579 = (p_6577[2] * S_6572.ice_.get());;
            j_6576 = 0;;
            'l2: while ((j_6576 as f64) < l_6579) {
                self.f_dot_1006(p_6577[0], (p_6577[1] + (j_6576 as f64)), 3.95, &c_6578, 0.8);
                j_6576 = j_6576 + 1;
            }
            i_6575 = i_6575 + 1;
        }
    }

    fn f_L_LEAF_1038(&self, S_6580: &R<S8>, M_6581: &R<S32>, dt_6582: f64, w3_6583: [f64; 3]) {
        let mut i_6584: i64 = 0;
        let mut q_6585: R<S25> = <R<S25>>::u();
        let mut n_6586: i64 = 0;
        let mut LC_6587: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_6588: Arr<f64> = <Arr<f64>>::u();
        let mut x_6589: f64 = f64::NAN;
        let mut y_6590: f64 = f64::NAN;
        let mut wd_6591: f64 = f64::NAN;
        let mut d_6592: f64 = f64::NAN;
        let mut a_6593: f64 = f64::NAN;
        let mut s_6594: f64 = f64::NAN;
        let mut j_6595: i64 = 0;
        let mut l_6596: i64 = 0;
        n_6586 = S_6580.lf_.r().len();
        wd_6591 = S_6580.wd_.get();
        if false {
            return;
        }
        LC_6587 = Arr::of([0.0, 1.0, 2.0, 3.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut i_6597: f64 = b0_;         return self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![self.g_LCOL_5883.at(0).getf(i_6597), self.g_LCOL_5883.at(1).getf(i_6597), self.g_LCOL_5883.at(2).getf(i_6597)]), w3_6583);
 });;
        i_6584 = 0;;
        'l1: while (i_6584 < n_6586) {
            'c1: {
                q_6585 = S_6580.lf_.r().get(i_6584);;
                if !q_6585.on_.get() {
                    if ((i_6584 as f64) < S_6580.lfn_.get()) {
                        q_6585.on_.set(true);;
                        {  let t0 = (if (wd_6591 > 0.3) { self.f_rR_135_0((-60), (-4)) } else { self.f_rR_135_0(90, 124) }); q_6585.x_.set(t0); };
                        {  let t1 = (if (wd_6591 > 0.3) { self.f_rR_135_0(16, 52) } else { self.f_rR_135_0(12, 18) }); q_6585.y_.set(t1); };
                    } else {
                        break 'c1;
                    }
                }
                a_6593 = S_6580.W_.r().get(9);;
                {  let t2 = q_6585.y_.get(); let t3 = (t2 + (dt_6582 * ((((4.0 + (4.0 * q_6585.v_.get())) * (1.0 - (0.55 * wd_6591))) + (20.0 * a_6593)) + ((7.0 * m::sin((((S_6580.T_.get() * 1.5) * q_6585.v_.get()) + q_6585.ph_.get()))) * wd_6591)))); q_6585.y_.set(t3);  };
                {  let t4 = q_6585.x_.get(); let t5 = (t4 + (dt_6582 * ((wd_6591 * ((32.0 + (22.0 * q_6585.v_.get())) + (12.0 * m::sin(S_6580.gu_.get())))) + ((m::sin(((S_6580.T_.get() * 1.1) + q_6585.ph_.get())) * 6.0) * (1.0 - (0.7 * a_6593)))))); q_6585.x_.set(t5);  };
                if ((q_6585.y_.get() > ((if ((i_6584 % 2) != 0) { 61 } else { 54 }) as f64)) || (q_6585.x_.get() > 136.0)) {
                    q_6585.on_.set(false);;
                    break 'c1;
                }
                x_6589 = q_6585.x_.get();;
                y_6590 = q_6585.y_.get();;
                d_6592 = 3.1;;
                s_6594 = m::sin((((S_6580.T_.get() * 2.6) * q_6585.v_.get()) + q_6585.ph_.get()));;
                if ((i_6584 % 4) == 1) {
                    l_6596 = 3;;
                    j_6595 = 0;;
                    'l2: while (j_6595 < l_6596) {
                        self.f_dot_1006(((x_6589 + (j_6595 as f64)) - 1.0), (y_6590 + ((((j_6595 - 1) as f64) * s_6594) * 0.9)), d_6592, &LC_6587.get((if ((i32i(j_6595) & i32i(1)) != 0) { 1 } else { 2 })), 0.95);
                        j_6595 = j_6595 + 1;
                    }
                } else {
                    c_6588 = LC_6587.get((if ((i_6584 % 4) == 0) { 0 } else { 3 }));;
                    self.f_dot_1006(x_6589, y_6590, d_6592, &c_6588, 0.95);
                    self.f_dot_1006((x_6589 + 1.0), (y_6590 + ((if (s_6594 > 0.3) { 1 } else { 0 }) as f64)), d_6592, &c_6588, 0.95);
                }
            }
            i_6584 = i_6584 + 1;
        }
    }

    fn f_L_FLASH_1046(&self, S_6628: &R<S8>, M_6629: &R<S32>, w3_6630: [f64; 3]) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut o_6633: i64 = 0;
        let mut p_6634: i64 = 0;
        let mut d_6635: f64 = f64::NAN;
        let mut q_6636: f64 = f64::NAN;
        let mut c_6637: Arr<f64> = <Arr<f64>>::u();
        q_6636 = S_6628.fl_.get();
        c_6637 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 240.0, 220.0]), Arr::of(vec![236.0, 240.0, 255.0])]), w3_6630);
        y_6632 = 14;;
        'l1: while (y_6632 < 62) {
            x_6631 = 1;; p_6634 = (((y_6632 * 136) + 1) + 548);; o_6633 = (((y_6632 * 128) + 1) * 3);;
            'l2: while (x_6631 < 127) {
                'c2: {
                    d_6635 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(p_6634));;
                    if (((d_6635 < 0.85) || (d_6635 > 4.6)) || (l_g_ZONE_130.geti(((y_6632 * 128) + x_6631)) != 0)) {
                        break 'c2;
                    }
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6634 - 136))) < (d_6635 - 0.25)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6634 + (if (x_6631 < 64) { 1 } else { (-1) })))) < (d_6635 - 0.4))) {
                        self.f_blend_1003_0(o_6633, &c_6637, (q_6636 * (if (d_6635 > 4.0) { 0.8 } else { 0.4 })));
                    }
                }
                x_6631 = x_6631 + 1; p_6634 = p_6634 + 1; o_6633 = (o_6633 + 3);;
            }
            y_6632 = y_6632 + 1;
        }
    }

    fn f_L_DRIP_1034(&self, S_6543: &R<S8>, M_6544: &R<S32>, dt_6545: f64, c_6546: &Arr<f64>) {
        let mut i_6547: i64 = 0;
        let mut p_6548: [f64; 3] = <[f64; 3]>::u();
        let mut y_6549: f64 = f64::NAN;
        let mut u_6550: f64 = f64::NAN;
        let mut a_6551: f64 = f64::NAN;
        a_6551 = self.f_clamp_2_0(((S_6543.wet_.get() * 1.4) - 0.2), 0, 1);
        if ((a_6551 < 0.03) || false) {
            return;
        }
        i_6547 = 0;;
        'l1: while (i_6547 < 6) {
            p_6548 = self.g_EAVE_5877.get(i_6547);;
            u_6550 = (((S_6543.dp_.get() * (0.5 + (0.1 * (i_6547 as f64)))) + ((i_6547 * 17) as f64)) % ((44 + (i_6547 * 5)) as f64));;
            y_6549 = (p_6548[1] + u_6550);;
            if (y_6549 < p_6548[2]) {
                self.f_dot_1006(p_6548[0], y_6549, 4.1, &c_6546, (0.8 * a_6551));
                self.f_dot_1006(p_6548[0], (y_6549 - 1.0), 4.1, &c_6546, (0.5 * a_6551));
            }
            i_6547 = i_6547 + 1;
        }
    }

    fn f_L_DROPS_1025(&self, S_6429: &R<S8>, dt_6430: f64, c_6431: &Arr<f64>) {
        let mut i_6432: i64 = 0;
        let mut q_6433: R<S23> = <R<S23>>::u();
        i_6432 = (S_6429.dr__.r().len() - 1);;
        'l1: while (i_6432 >= 0) {
            'c1: {
                q_6433 = S_6429.dr__.r().get(i_6432);;
                {  let t0 = q_6433.l_.get(); let t1 = (t0 + dt_6430); q_6433.l_.set(t1);  };
                {  let t2 = q_6433.vy_.get(); let t3 = (t2 + (90.0 * dt_6430)); q_6433.vy_.set(t3);  };
                {  let t4 = q_6433.x_.get(); let t5 = (t4 + (q_6433.vx_.get() * dt_6430)); q_6433.x_.set(t5);  };
                {  let t6 = q_6433.y_.get(); let t7 = (t6 + (q_6433.vy_.get() * dt_6430)); q_6433.y_.set(t7);  };
                if ((q_6433.l_.get() > 0.75) || ((q_6433.vy_.get() > 0.0) && (q_6433.y_.get() > (self.f_gyat_951_0(q_6433.x_.get()) + 1.0)))) {
                    let _ = S_6429.dr__.r().splice((i_6432 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_dot_1006(q_6433.x_.get(), q_6433.y_.get(), 9.0, &c_6431, 0.9);
                self.f_dot_1006((q_6433.x_.get() - (q_6433.vx_.get() * 0.03)), (q_6433.y_.get() - (q_6433.vy_.get() * 0.03)), 9.0, &c_6431, 0.5);
            }
            i_6432 = i_6432 - 1;
        }
    }

    fn f_L_RAIN_1033(&self, S_6527: &R<S8>, M_6528: &R<S32>, dt_6529: f64, c_6530: &Arr<f64>, w3_6531: [f64; 3]) {
        let mut i_6532: i64 = 0;
        let mut q_6533: R<S26> = <R<S26>>::u();
        let mut n_6534: i64 = 0;
        let mut want_6535: f64 = f64::NAN;
        let mut heavy_6536: f64 = f64::NAN;
        let mut v_6537: f64 = f64::NAN;
        let mut sl_6538: f64 = f64::NAN;
        let mut l_6539: i64 = 0;
        let mut j_6540: i64 = 0;
        let mut a_6541: f64 = f64::NAN;
        let mut y0_6542: f64 = f64::NAN;
        let mut j_3_9319: i64 = 0;
        n_6534 = S_6527.rn_.r().len();
        want_6535 = (S_6527.rnf_.get() * (n_6534 as f64));
        heavy_6536 = (S_6527.W_.r().get(8) + S_6527.W_.r().get(4));
        if false {
            return;
        }
        sl_6538 = (0.06 + (0.66 * S_6527.W_.r().get(4)));;
        v_6537 = ((60.0 + (44.0 * heavy_6536)) - (18.0 * S_6527.W_.r().get(10)));;
        l_6539 = i64f(m::round((2.0 + (2.6 * heavy_6536))));;
        i_6532 = 0;;
        'l1: while (i_6532 < n_6534) {
            'c1: {
                q_6533 = S_6527.rn_.r().get(i_6532);;
                if !q_6533.on_.get() {
                    if ((i_6532 as f64) < want_6535) {
                        q_6533.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-40), (-4)); q_6533.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0((-40), 132); q_6533.x_.set(t1); };
                    } else {
                        break 'c1;
                    }
                }
                y0_6542 = (50.0 + (q_6533.d_.get() * 6.0));;
                {  let t2 = q_6533.y_.get(); let t3 = (t2 + ((v_6537 * q_6533.s_.get()) * dt_6529)); q_6533.y_.set(t3);  };
                {  let t4 = q_6533.x_.get(); let t5 = (t4 + (((v_6537 * q_6533.s_.get()) * sl_6538) * dt_6529)); q_6533.x_.set(t5);  };
                if (q_6533.y_.get() > y0_6542) {
                    if ((q_6533.y_.get() < (y0_6542 + 8.0)) && ((i_6532 % 2) == 0)) {
                        j_6540 = self.g_B_4029.r().geti(self.f_pI_615_0(self.f_clamp_2_2(i64f(m::round(q_6533.x_.get())), 0, 127), 63.min(i64f(m::round(y0_6542)))));;
                        if (((j_6540 as f64) == M_6528.d[22].get()) || self.f_isG_1009_0(&M_6528, (j_6540 as f64))) {
                            self.f_dot_1006((q_6533.x_.get() - 1.0), (y0_6542 - 1.0), 9.0, &c_6530, 0.6);
                            self.f_dot_1006((q_6533.x_.get() + 1.0), (y0_6542 - 1.0), 9.0, &c_6530, 0.6);
                        }
                    }
                    if ((i_6532 as f64) >= want_6535) {
                        q_6533.on_.set(false);;
                        break 'c1;
                    }
                    {  let t6 = self.f_rR_135_0((-14), (-2)); q_6533.y_.set(t6); };
                    {  let t7 = self.f_rR_135_0((-36), 132); q_6533.x_.set(t7); };
                }
                a_6541 = (0.42 + (0.14 * q_6533.d_.get()));;
                j_3_9319 = 0;;
                'l2: while (j_3_9319 < l_6539) {
                    self.f_dot_1006((q_6533.x_.get() - ((j_3_9319 as f64) * sl_6538)), (q_6533.y_.get() - (j_3_9319 as f64)), (if (q_6533.d_.get() == 0.0) { 2.35 } else { (if (q_6533.d_.get() == 1.0) { 3.45 } else { 9.0 }) }), &c_6530, a_6541);
                    j_3_9319 = j_3_9319 + 1;
                }
            }
            i_6532 = i_6532 + 1;
        }
    }

    fn f_L_FLAKE_1035(&self, S_6552: &R<S8>, M_6553: &R<S32>, dt_6554: f64, w3_6555: [f64; 3]) {
        let mut i_6556: i64 = 0;
        let mut q_6557: R<S27> = <R<S27>>::u();
        let mut n_6558: i64 = 0;
        let mut want_6559: f64 = f64::NAN;
        let mut c_6560: Arr<f64> = <Arr<f64>>::u();
        let mut z_6561: bool = false;
        n_6558 = S_6552.sf_.r().len();
        want_6559 = (S_6552.snf_.get() * (n_6558 as f64));
        c_6560 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 240.0, 244.0]), Arr::of(vec![228.0, 236.0, 255.0])]), w3_6555);
        if false {
            return;
        }
        i_6556 = 0;;
        'l1: while (i_6556 < n_6558) {
            'c1: {
                q_6557 = S_6552.sf_.r().get(i_6556);;
                if !q_6557.on_.get() {
                    if ((i_6556 as f64) < want_6559) {
                        q_6557.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-30), (-2)); q_6557.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0((-4), 132); q_6557.x_.set(t1); };
                    } else {
                        break 'c1;
                    }
                }
                {  let t2 = q_6557.y_.get(); let t3 = (t2 + (((5.5 + (5.0 * q_6557.d_.get())) + (8.0 * S_6552.W_.r().get(10))) * dt_6554)); q_6557.y_.set(t3);  };
                {  let t4 = q_6557.x_.get(); let t5 = (t4 + ((((m::sin(((S_6552.T_.get() * 0.8) + q_6557.ph_.get())) * 2.4) + (S_6552.wd_.get() * 26.0)) + 1.0) * dt_6554)); q_6557.x_.set(t5);  };
                if (q_6557.y_.get() > 61.0) {
                    if ((i_6556 as f64) >= want_6559) {
                        q_6557.on_.set(false);;
                        break 'c1;
                    }
                    q_6557.y_.set(-2.0);;
                    {  let t6 = self.f_rR_135_0((-6), 130); q_6557.x_.set(t6); };
                }
                z_6561 = (q_6557.d_.get() > 0.6);;
                self.f_dot_1006(q_6557.x_.get(), q_6557.y_.get(), (if z_6561 { 4.1 } else { 2.35 }), &c_6560, 0.92);
                if z_6561 {
                    self.f_dot_1006((q_6557.x_.get() + 1.0), q_6557.y_.get(), 4.1, &c_6560, 0.92);
                    self.f_dot_1006(q_6557.x_.get(), (q_6557.y_.get() + 1.0), 4.1, &c_6560, 0.92);
                    self.f_dot_1006((q_6557.x_.get() + 1.0), (q_6557.y_.get() + 1.0), 4.1, &c_6560, 0.92);
                }
            }
            i_6556 = i_6556 + 1;
        }
    }

    fn f_L_HAIL_1036(&self, S_6562: &R<S8>, M_6563: &R<S32>, dt_6564: f64, w3_6565: [f64; 3]) {
        let mut i_6566: i64 = 0;
        let mut q_6567: R<S28> = <R<S28>>::u();
        let mut n_6568: i64 = 0;
        let mut want_6569: f64 = f64::NAN;
        let mut c_6570: Arr<f64> = <Arr<f64>>::u();
        let mut a_6571: f64 = f64::NAN;
        let mut a_3_9328: f64 = f64::NAN;
        n_6568 = S_6562.hl_.r().len();
        want_6569 = (S_6562.hlf_.get() * (n_6568 as f64));
        c_6570 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![255.0, 244.0, 232.0]), Arr::of(vec![232.0, 242.0, 255.0])]), w3_6565);
        if false {
            return;
        }
        i_6566 = 0;;
        'l1: while (i_6566 < n_6568) {
            'c1: {
                q_6567 = S_6562.hl_.r().get(i_6566);;
                if !q_6567.on_.get() {
                    if ((i_6566 as f64) < want_6569) {
                        q_6567.on_.set(true);;
                        {  let t0 = self.f_rR_135_0((-50), (-4)); q_6567.y_.set(t0); };
                        {  let t1 = self.f_rR_135_0(2, 126); q_6567.x_.set(t1); };
                        q_6567.v_.set(74.1);;
                        q_6567.b_.set(0.0);;
                        q_6567.vx_.set(1.1);;
                        {  let t2 = self.f_rR_135_0(46, 62); q_6567.g_.set(t2); };
                    } else {
                        break 'c1;
                    }
                }
                if tr(q_6567.b_.get()) {
                    {  let t3 = q_6567.v_.get(); let t4 = (t3 + (150.0 * dt_6564)); q_6567.v_.set(t4);  };
                }
                {  let t5 = q_6567.y_.get(); let t6 = (t5 + (q_6567.v_.get() * dt_6564)); q_6567.y_.set(t6);  };
                {  let t7 = q_6567.x_.get(); let t8 = (t7 + (q_6567.vx_.get() * dt_6564)); q_6567.x_.set(t8);  };
                a_6571 = q_6567.g_.get();;
                if ((q_6567.v_.get() > 0.0) && (q_6567.y_.get() >= a_6571)) {
                    if (q_6567.b_.get() > 2.0) {
                        q_6567.on_.set(false);;
                        break 'c1;
                    }
                    {  let t9 = q_6567.b_.get(); let n_ = t9 + 1.0; q_6567.b_.set(n_);  };
                    {  let t10 = ((-(self.f_rR_135_0(24, 40))) / q_6567.b_.get()); q_6567.v_.set(t10); };
                    {  let t11 = self.f_rR_135_0((-14), 14); q_6567.vx_.set(t11); };
                    q_6567.y_.set(a_6571);;
                }
                if (((((q_6567.x_.get() > 88.0) && !tr(q_6567.b_.get())) && (q_6567.y_.get() > 16.0)) && (q_6567.y_.get() < 20.0)) && ((i_6566 % 3) != 0)) {
                    q_6567.on_.set(false);;
                    break 'c1;
                }
                a_3_9328 = (if (q_6567.g_.get() > 58.0) { 9.0 } else { 4.1 });;
                self.f_dot_1006(q_6567.x_.get(), q_6567.y_.get(), a_3_9328, &c_6570, 0.95);
                self.f_dot_1006((q_6567.x_.get() + 1.0), q_6567.y_.get(), a_3_9328, &c_6570, 0.95);
                self.f_dot_1006(q_6567.x_.get(), (q_6567.y_.get() + 1.0), a_3_9328, &c_6570, 0.95);
                self.f_dot_1006((q_6567.x_.get() + 1.0), (q_6567.y_.get() + 1.0), a_3_9328, &c_6570, 0.95);
            }
            i_6566 = i_6566 + 1;
        }
    }

    fn f_POST_1053(&self, k_6692: &R<S12>, S_6693: &R<S8>, M_6694: &R<S32>) {
        let mut w3_6695: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6696: f64 = f64::NAN;
        let mut g_6697: Arr<f64> = <Arr<f64>>::u();
        let mut n_6698: Arr<f64> = <Arr<f64>>::u();
        let mut sk_6699: Arr<f64> = <Arr<f64>>::u();
        let mut a_6700: f64 = f64::NAN;
        let mut W__6701: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6702: f64 = f64::NAN;
        let mut pa_6703: f64 = f64::NAN;
        let mut wi_6704: f64 = f64::NAN;
        let mut sn_6705: f64 = f64::NAN;
        let mut ha_6706: f64 = f64::NAN;
        let mut li_6707: f64 = f64::NAN;
        let mut a_2_9383: f64 = f64::NAN;
        let mut a_3_9384: f64 = f64::NAN;
        let mut a_4_9385: f64 = f64::NAN;
        let mut a_5_9386: f64 = f64::NAN;
        let mut a_6_9387: Arr<f64> = <Arr<f64>>::u();
        let mut a_7_9388: f64 = f64::NAN;
        let mut a_8_9389: f64 = f64::NAN;
        let mut a_9_9390: f64 = f64::NAN;
        let mut a_10_9391: f64 = f64::NAN;
        w3_6695 = k_6692.w3_.get();
        dt_6696 = k_6692.dt_.get();
        g_6697 = self.f_SCOL_1004(Sym(105), &S_6693, w3_6695);
        n_6698 = self.f_SCOL_1004(Sym(112), &S_6693, w3_6695);
        sk_6699 = self.f_SCOL_1004(Sym(117), &S_6693, w3_6695);
        W__6701 = S_6693.W_.get();
        cl_6702 = W__6701.get(0);
        pa_6703 = W__6701.get(6);
        wi_6704 = W__6701.get(5);
        sn_6705 = W__6701.get(3);
        ha_6706 = W__6701.get(9);
        li_6707 = W__6701.get(11);
        S_6693.w3_.set(w3_6695);;
        {  let t0 = self.f_clamp_2_1(((((((((cl_6702 + pa_6703) + wi_6704) + (0.75 * ha_6706)) + (0.6 * sn_6705)) + (0.8 * li_6707)) + (0.2 * W__6701.get(7))) + (0.25 * W__6701.get(1))) + (0.2 * W__6701.get(4))), 0.0, 1.0); S_6693.eg_.set(t0); };
        self.f_L_GREEN_1018(&S_6693, &M_6694, S_6693.grn_.get(), w3_6695);
        self.f_L_WAVE_1017(&S_6693, &M_6694, &self.f_mix_4(&g_6697, &self.f_SCOL_1004(Sym(123), &S_6693, w3_6695), 0.3), ((0.14 + (0.24 * S_6693.wd_.get())) + (0.05 * cl_6702)));
        a_6700 = (w3_6695[0] * (((((0.4 * cl_6702) + (0.3 * pa_6703)) + (0.34 * wi_6704)) + (0.24 * li_6707)) + (0.14 * ha_6706)));;
        if (a_6700 > 0.02) {
            self.f_L_TREESH_1015(&S_6693, &M_6694, &n_6698, a_6700);
        }
        a_2_9383 = (w3_6695[1] * (((((((((0.8 * (cl_6702 + wi_6704)) + (0.62 * pa_6703)) + (0.5 * ha_6706)) + (0.4 * sn_6705)) + (0.62 * li_6707)) + (0.24 * W__6701.get(1))) + (0.22 * W__6701.get(4))) + (0.14 * W__6701.get(7))) + (0.12 * W__6701.get(2))));;
        if (a_2_9383 > 0.02) {
            self.f_L_LOW_1012(&S_6693, &M_6694, &g_6697, a_2_9383);
        }
        a_3_9384 = (w3_6695[2] * ((((((((((cl_6702 + (0.85 * pa_6703)) + (0.85 * wi_6704)) + (0.7 * ha_6706)) + (0.6 * sn_6705)) + (0.7 * li_6707)) + (0.35 * W__6701.get(1))) + (0.3 * W__6701.get(4))) + (0.3 * W__6701.get(2))) + (0.3 * W__6701.get(8))) + (0.35 * W__6701.get(10))));;
        if (a_3_9384 > 0.02) {
            self.f_L_MOON_1013(&S_6693, &M_6694, &g_6697, a_3_9384);
        }
        if (S_6693.cov_.get() > 0.03) {
            self.f_L_SNOW_1022(&S_6693, &M_6694, w3_6695);
        }
        if (S_6693.wet_.get() > 0.03) {
            self.f_L_WET_1032(&S_6693, &M_6694, w3_6695, &self.f_mix_4(&sk_6699, &self.f_SCOL_1004(Sym(121), &S_6693, w3_6695), 0.5), &g_6697);
        }
        a_4_9385 = (S_6693.wet_.get() * (1.0 - S_6693.cov_.get()));;
        if (a_4_9385 > 0.05) {
            self.f_L_SHINE_1030(&S_6693, &M_6694, &g_6697, a_4_9385);
        }
        a_5_9386 = (pa_6703 * (((0.26 * w3_6695[0]) + (0.24 * w3_6695[1])) + (0.3 * w3_6695[2])));;
        if (a_5_9386 > 0.02) {
            self.f_L_SHADE_1016(&S_6693, a_5_9386);
        }
        self.f_L_CAST_1014(&S_6693, &M_6694, w3_6695, &n_6698);
        self.f_L_TRACK_1023(&S_6693, &M_6694, w3_6695, dt_6696);
        a_6_9387 = self.f_CMIX_1005(&Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::of(vec![228.0, 228.0, 244.0]), Arr::of(vec![216.0, 228.0, 252.0])]), w3_6695);;
        self.f_L_FALL_1029(&S_6693, &M_6694, &self.f_mix_4(&a_6_9387, &g_6697, 0.2), &self.f_mix_4(&self.f_SCOL_1004(Sym(121), &S_6693, w3_6695), &a_6_9387, 0.35));
        if tr(S_6693.stf_.r().on_.get()) {
            self.f_L_STORM_1044(&S_6693, &M_6694, w3_6695);
        }
        if (S_6693.rb_.get() > 0.01) {
            self.f_L_BOW_1051(&S_6693, &M_6694, (S_6693.rb_.get() * w3_6695[0]));
        }
        if (S_6693.fog_.get() < 0.98) {
            self.f_L_MIRROR_1026(&S_6693, &M_6694, w3_6695);
        }
        self.f_L_WATER_1027(&S_6693, &M_6694, w3_6695, &g_6697, &sk_6699);
        self.f_L_FLOOD_1028(&S_6693, &M_6694, &self.f_mix_4(&a_6_9387, &g_6697, 0.25));
        a_7_9388 = (w3_6695[2] * (((cl_6702 + (0.75 * pa_6703)) + (0.75 * wi_6704)) + (0.3 * ha_6706)));;
        if (a_7_9388 > 0.05) {
            self.f_L_STAR_1043(&S_6693, &M_6694, a_7_9388, (w3_6695[2] * ((cl_6702 + (0.5 * wi_6704)) + (0.35 * pa_6703))));
        }
        a_8_9389 = ((w3_6695[1] + w3_6695[2]) * (0.34 + (0.4 * S_6693.eg_.get())));;
        if (a_8_9389 > 0.05) {
            self.f_L_RIM_1048(&S_6693, &M_6694, &g_6697, a_8_9389);
        }
        self.f_L_BACK_1047(&S_6693, &M_6694, w3_6695);
        a_9_9390 = (S_6693.stm_.get() * (1.0 - S_6693.rnf_.get()));;
        if (a_9_9390 > 0.03) {
            self.f_L_STEAM_1049(&S_6693, &M_6694, &self.f_mix_4(&sk_6699, &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 * w3_6695[0])), (0.7 * a_9_9390));
        }
        if (S_6693.fog_.get() > 0.02) {
            self.f_L_FOG_1020(&S_6693, &M_6694, &self.f_mix_4(&sk_6699, &g_6697, 0.12), S_6693.fog_.get());
        }
        a_10_9391 = (S_6693.rnf_.get() * (((0.75 * W__6701.get(2)) + (0.6 * W__6701.get(4))) + (0.55 * W__6701.get(8))));;
        if (a_10_9391 > 0.02) {
            self.f_L_FRONT_1031(&S_6693, &M_6694, &self.f_mix_4(&self.f_SCOL_1004(Sym(117), &S_6693, w3_6695), &n_6698, 0.2), a_10_9391);
        }
        if (wi_6704 > 0.03) {
            self.f_L_DUST_1050(&S_6693, &M_6694, &self.f_mix_4(&self.f_SCOL_1004(Sym(101), &S_6693, w3_6695), &g_6697, 0.45), (0.62 * wi_6704));
        }
        if (S_6693.ice_.get() > 0.05) {
            self.f_L_ICE_1037(&S_6693, &M_6694, w3_6695);
        }
        if ((S_6693.lfn_.get() > 0.1) || tr(S_6693.lfo_.get())) {
            self.f_L_LEAF_1038(&S_6693, &M_6694, dt_6696, w3_6695);
        }
        if (S_6693.fl_.get() > 0.03) {
            self.f_L_FLASH_1046(&S_6693, &M_6694, w3_6695);
        }
        if (S_6693.wet_.get() > 0.05) {
            self.f_L_DRIP_1034(&S_6693, &M_6694, dt_6696, &self.f_mix_4(&g_6697, &sk_6699, 0.3));
        }
        if (S_6693.dr__.r().len() != 0) {
            self.f_L_DROPS_1025(&S_6693, dt_6696, &g_6697);
        }
        if ((S_6693.rnf_.get() > 0.001) || tr(S_6693.rnn_.get())) {
            self.f_L_RAIN_1033(&S_6693, &M_6694, dt_6696, &self.f_mix_4(&self.f_mix_4(&g_6697, &sk_6699, 0.25), &Arr::of(vec![220.0, 230.0, 250.0]), (0.45 * w3_6695[1])), w3_6695);
        }
        if ((S_6693.snf_.get() > 0.001) || (S_6693.cov_.get() > 0.01)) {
            self.f_L_FLAKE_1035(&S_6693, &M_6694, dt_6696, w3_6695);
        }
        self.f_L_HAIL_1036(&S_6693, &M_6694, dt_6696, w3_6695);
    }

    fn f_anon_1062(&self, k_6820: &R<S12>, S_6821: &R<S8>, M_6822: &R<S32>) {
        self.f_POST_1053(&k_6820, &S_6821, &M_6822);
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6902: i64 = 0;
        let mut y_2_6903: i64 = 0;
        let mut c_2_6904: Arr<f64> = <Arr<f64>>::u();
        x_2_6902 = x_367;;
        y_2_6903 = y_368;;
        if (((((x_2_6902 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6902 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6903 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6903 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6904 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6903 * 128) + x_2_6902) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6904.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6904.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6904.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6904.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6904.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6904.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8251: i64 = 0;
        let mut y_2_8252: i64 = 0;
        x_2_8251 = i64f(m::floor(x_4203));;
        y_2_8252 = i64f(m::floor(y_4204));;
        if (((((x_2_8251 >= 0) && (y_2_8252 >= 0)) && (x_2_8251 < 128)) && (y_2_8252 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8251, y_2_8252)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_8251, y_2_8252, &col_4206, a_4207);
        }
    }

    fn f_pd2_648(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8362: i64 = 0;
        let mut y_2_8363: i64 = 0;
        x_2_8362 = i64f(m::floor(x_4446));;
        y_2_8363 = i64f(m::floor(y_4447));;
        if (((((x_2_8362 < 0) || (y_2_8363 < 0)) || (x_2_8362 >= 128)) || (y_2_8363 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8363 * 136) + x_2_8362) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8363 * 128) + x_2_8362) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S32>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8357: R<S20> = <R<S20>>::u();
        let mut r_2_8359: i64 = 0;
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
                q_3_8357 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8357.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8357.a_.set(t7);  };
                if (q_3_8357.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8357.a_.get() / 0.85));;
                if tr(q_3_8357.w_.get()) {
                    r_4444 = (1.0 + (q_3_8357.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625((q_3_8357.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8357.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[61].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8359 = i64f(m::round((q_3_8357.a_.get() * 4.0)));;
                    self.f_pd2_648(((q_3_8357.x_.get() - 1.0) - (r_2_8359 as f64)), ((q_3_8357.y_.get() - 2.0) + ((if (r_2_8359 > 1) { 1 } else { 0 }) as f64)), 99.0, &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.9));
                    self.f_pd2_648(((q_3_8357.x_.get() + 1.0) + (r_2_8359 as f64)), ((q_3_8357.y_.get() - 2.0) + ((if (r_2_8359 > 1) { 1 } else { 0 }) as f64)), 99.0, &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.9));
                    self.f_pd2_648(q_3_8357.x_.get(), (q_3_8357.y_.get() - 1.0), 99.0, &Arr::of(vec![230.0, 240.0, 255.0]), (a_4443 * 0.8));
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
        let mut hi_2_8343: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8343 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8343, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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

    fn f_frame_1056(&self, c_6734: &R<S9>, o_6735: &R<S0>) {
        let l_g_PQ9_6727 = self.g_PQ9_6727.sl();
        let l_g_PK9_6726 = self.g_PK9_6726.sl();
        let l_g_LUT_6717 = self.g_LUT_6717.sl();
        let l_g_RIM_6718 = self.g_RIM_6718.sl();
        let l_g_SNO_6719 = self.g_SNO_6719.sl();
        let l_g_NC_6722 = self.g_NC_6722.sl();
        let l_g_GM_6724 = self.g_GM_6724.sl();
        let l_g_D_6712 = self.g_D_6712.sl();
        let l_g_EM_6720 = self.g_EM_6720.sl();
        let l_g_DN_6713 = self.g_DN_6713.sl();
        let l_g_NS_6721 = self.g_NS_6721.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6736: R<S12> = <R<S12>>::u();
        let mut x0_6737: Sym = Sym(0);
        let mut S_6738: R<S8> = <R<S8>>::u();
        let mut dt_6739: f64 = f64::NAN;
        let mut x_6740: i64 = 0;
        let mut y_6741: i64 = 0;
        let mut i_6742: i64 = 0;
        let mut j_6743: i64 = 0;
        let mut e1_6744: f64 = f64::NAN;
        let mut wd_6745: f64 = f64::NAN;
        let mut wn_6746: f64 = f64::NAN;
        let mut w3_6747: [f64; 3] = <[f64; 3]>::u();
        let mut ew_6748: f64 = f64::NAN;
        let mut wi_6749: i64 = 0;
        let mut G_6750: R<S13> = <R<S13>>::u();
        let mut gc_6751: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_6752: f64 = f64::NAN;
        let mut vg_6753: f64 = f64::NAN;
        let mut back_6754: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6755: f64 = f64::NAN;
        let mut wr_6756: f64 = f64::NAN;
        let mut st_6757: f64 = f64::NAN;
        let mut sno_6758: f64 = f64::NAN;
        let mut wash_6759: Arr<f64> = <Arr<f64>>::u();
        let mut nt_6760: f64 = f64::NAN;
        let mut fl_6761: f64 = f64::NAN;
        let mut pa_6762: bool = false;
        let mut ph_6763: i64 = 0;
        let mut ck_6764: bool = false;
        let mut q_6765: R<S14> = <R<S14>>::u();
        let mut op_6766: R<S15> = <R<S15>>::u();
        let mut col_6767: Arr<f64> = <Arr<f64>>::u();
        let mut dd_6768: f64 = f64::NAN;
        let mut resp_6769: f64 = f64::NAN;
        let mut g1_6770: f64 = f64::NAN;
        let mut u_6771: f64 = f64::NAN;
        let mut v_6772: f64 = f64::NAN;
        let mut a_6773: f64 = f64::NAN;
        let mut p_6774: i64 = 0;
        let mut rm_6775: f64 = f64::NAN;
        let mut sn_6776: Arr<f64> = <Arr<f64>>::u();
        let mut gx_6777: f64 = f64::NAN;
        let mut gy_6778: f64 = f64::NAN;
        let mut key_6779: i64 = 0;
        let mut ss_6780: f64 = f64::NAN;
        let mut ez_6781: f64 = f64::NAN;
        let mut eg_6782: f64 = f64::NAN;
        let mut s0b_6783: f64 = f64::NAN;
        let mut rk_6784: f64 = f64::NAN;
        let mut tr_6785: [f64; 3] = <[f64; 3]>::u();
        let mut s0_6786: f64 = f64::NAN;
        let mut s1_6787: f64 = f64::NAN;
        let mut s2_6788: f64 = f64::NAN;
        let mut sa_6789: f64 = f64::NAN;
        let mut Z_6790: Ta<u8> = <Ta<u8>>::u();
        let mut m_6791: i64 = 0;
        let mut d_6792: f64 = f64::NAN;
        let mut s_6793: f64 = f64::NAN;
        let mut r_6794: f64 = f64::NAN;
        let mut g_6795: f64 = f64::NAN;
        let mut b_6796: f64 = f64::NAN;
        let mut u1_6797: f64 = f64::NAN;
        let mut l1_6798: f64 = f64::NAN;
        let mut o_2_9392: i64 = 0;
        let mut x0_3_9394: f64 = f64::NAN;
        let mut i_2_9395: i64 = 0;
        let mut i_3_9396: i64 = 0;
        let mut i_4_9397: i64 = 0;
        let mut i_5_9398: i64 = 0;
        let mut i_6_9399: i64 = 0;
        let mut i_7_9400: f64 = f64::NAN;
        let mut i_8_9401: i64 = 0;
        let mut i_9_9402: i64 = 0;
        let mut i_10_9403: i64 = 0;
        let mut i_11_9404: i64 = 0;
        let mut wash_2_9405: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9408: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9409: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9410: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9416: f64 = f64::NAN;
        let mut j_4_9417: i64 = 0;
        let mut p_3_9422: i64 = 0;
        let mut p_4_9423: f64 = f64::NAN;
        let mut p_5_9424: f64 = f64::NAN;
        let mut x_3_9426: i64 = 0;
        let mut x_4_9427: i64 = 0;
        let mut x_5_9428: i64 = 0;
        let mut y_3_9432: i64 = 0;
        let mut y_4_9433: i64 = 0;
        let mut s_3_9442: f64 = f64::NAN;
        let mut s_4_9443: i64 = 0;
        k_6736 = self.f_wk_88(&c_6734, &o_6735);
        if (self.g_def_6708.pal_.get().some() && o_6735.page_.get().some()) {
            x0_6737 = o_6735.page_.get();;
            k_6736.storm_.set((x0_6737 == Sym(134)));;
            k_6736.snow_.set((x0_6737 == Sym(135)));;
            k_6736.rain_.set((((((x0_6737 == Sym(133)) || (x0_6737 == Sym(134))) || (x0_6737 == Sym(137))) || (x0_6737 == Sym(138))) || (x0_6737 == Sym(139))));;
        }
        S_6738 = c_6734.st_.r().pc_.get();
        dt_6739 = k_6736.dt_.get();
        self.g_DD_4030.set(self.g_D_6712.clone());;
        if !S_6738.clone().some() {
            S_6738 = { let t0 = c_6734.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_6736.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_6736.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_6736.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_6736.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_6736.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_6736.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_6708.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { W_: JC::new(<Arr<f64>>::u()), w3_: Cell::new(<[f64; 3]>::u()), eg_: Cell::new(f64::NAN), grn_: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), cov_: Cell::new(f64::NAN), wet_: Cell::new(f64::NAN), T_: Cell::new(t9), rnf_: Cell::new(f64::NAN), A_: JC::new(<R<S22>>::u()), tr_: JC::new(<Arr<Arr<f64>>>::u()), wi_: Cell::new(f64::NAN), dr__: JC::new(<Arr<R<S23>>>::u()), fal_: Cell::new(f64::NAN), flo_: Cell::new(f64::NAN), stf_: JC::new(<R<S24>>::u()), rb_: Cell::new(f64::NAN), fog_: Cell::new(f64::NAN), ice_: Cell::new(f64::NAN), stm_: Cell::new(f64::NAN), lfn_: Cell::new(f64::NAN), lfo_: Cell::new(f64::NAN), lf_: JC::new(<Arr<R<S25>>>::u()), gu_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), dp_: Cell::new(f64::NAN), rnn_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S26>>>::u()), snf_: Cell::new(f64::NAN), sf_: JC::new(<Arr<R<S27>>>::u()), hl_: JC::new(<Arr<R<S28>>>::u()), hlf_: Cell::new(f64::NAN), k0_: JC::new(<R<S12>>::u()), H_: Cell::new(f64::NAN), nh_: Cell::new(f64::NAN), nt_: Cell::new(f64::NAN), sh_: Cell::new(f64::NAN), bg_: Cell::new(t16), J_: JC::new(<R<S29>>::u()), lit_: Cell::new(f64::NAN), mb_: Cell::new(f64::NAN), mw_: Cell::new(f64::NAN), md_: Cell::new(f64::NAN), mn_: Cell::new(f64::NAN), gb_: Cell::new(f64::NAN), gw_: Cell::new(f64::NAN), op_: Cell::new(f64::NAN), rbw_: Cell::new(f64::NAN), rbt_: Cell::new(f64::NAN), snh_: Cell::new(f64::NAN), gm__: Cell::new(f64::NAN), cap_: Cell::new(f64::NAN), lean_: Cell::new(f64::NAN), hurry_: Cell::new(f64::NAN), MP_: JC::new(<R<S30>>::u()), GP_: JC::new(<R<S31>>::u()), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S32>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_6738.base_.get());;
            S_6738.k0_.set(k_6736.clone());;
            S_6738.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_6738.page_.set(o_6735.page_.get());;
            S_6738.wy_.set((o_6735.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_6736, &S_6738) as f64); S_6738.wi_.set(t23); };
            S_6738.W_.r().setf(S_6738.wi_.get(), 1.0);;
            {  let t24 = S_6738.W_.r().slice(f64::NAN, f64::NAN); S_6738.W1_.set(t24); };
            {  let t25 = {  let t26 = k_6736.el_.get(); S_6738.e3_.set(t26); t26 }; S_6738.e2_.set(t25); };
            self.f_anon_1057(&self.g_M_6711);
            if self.g_def_6708.init_.get().some() {
                self.f_anon_1059(&S_6738);
            }
        }
        e1_6744 = (1.0 - m::exp(((-dt_6739) * (if self.g_def_6708.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_6738.T_.get(); let t28 = (t27 + dt_6739); S_6738.T_.set(t28);  };
        {  let t29 = S_6738.dr_.get(); let t30 = (t29 + (dt_6739 * (0.8 + (k_6736.wf_.get() * 9.0)))); S_6738.dr_.set(t30);  };
        {  let t31 = S_6738.wv_.get(); let t32 = (t31 + (dt_6739 * (1.6 + (k_6736.wf_.get() * 5.0)))); S_6738.wv_.set(t32);  };
        {  let t33 = S_6738.cx_.get(); let t34 = (t33 + (dt_6739 * (2.6 + (k_6736.wf_.get() * 9.0)))); S_6738.cx_.set(t34);  };
        {  let t35 = S_6738.la_.get(); let t36 = (t35 + ((((if (k_6736.lights_.get() || k_6736.rain_.get()) { 1 } else { 0 }) as f64) - S_6738.la_.get()) * e1_6744)); S_6738.la_.set(t36);  };
        {  let t37 = S_6738.wr_.get(); let t38 = (t37 + ((((if k_6736.rain_.get() { 1 } else { 0 }) as f64) - S_6738.wr_.get()) * e1_6744)); S_6738.wr_.set(t38);  };
        {  let t39 = S_6738.sn_.get(); let t40 = (t39 + ((((if k_6736.snow_.get() { 1 } else { 0 }) as f64) - S_6738.sn_.get()) * e1_6744)); S_6738.sn_.set(t40);  };
        {  let t41 = S_6738.cl_.get(); let t42 = (t41 + ((((if k_6736.cloudy_.get() { 1 } else { 0 }) as f64) - S_6738.cl_.get()) * e1_6744)); S_6738.cl_.set(t42);  };
        {  let t43 = S_6738.st_.get(); let t44 = (t43 + ((((if k_6736.storm_.get() { 1 } else { 0 }) as f64) - S_6738.st_.get()) * e1_6744)); S_6738.st_.set(t44);  };
        {  let t45 = S_6738.hz_.get(); let t46 = (t45 + ((k_6736.haze_.get() - S_6738.hz_.get()) * e1_6744)); S_6738.hz_.set(t46);  };
        if self.g_def_6708.pal_.get().some() {
            x0_3_9394 = (1.0 - m::exp(((-dt_6739) * 0.42)));;
            {  let t47 = S_6738.e3_.get(); let t48 = (t47 + ((k_6736.el_.get() - S_6738.e3_.get()) * x0_3_9394)); S_6738.e3_.set(t48);  };
            {  let t49 = S_6738.e2_.get(); let t50 = (t49 + ((S_6738.e3_.get() - S_6738.e2_.get()) * x0_3_9394)); S_6738.e2_.set(t50);  };
            k_6736.el_.set(S_6738.e2_.get());;
        }
        wd_6745 = self.f_clamp_2_0(((k_6736.el_.get() - 0.12) / 0.6), 0, 1);
        wn_6746 = self.f_clamp_2_0(((0.12 - k_6736.el_.get()) / 0.5), 0, 1);
        w3_6747 = [wd_6745, ((1.0 - wd_6745) - wn_6746), wn_6746];
        {  let t51 = S_6738.bt_.get(); let t52 = (t51 + dt_6739); S_6738.bt_.set(t52);  };
        if (S_6738.bt_.get() > S_6738.bg_.get()) {
            S_6738.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_6738.bg_.set(t53); };
            {  let t54 = S_6738.bi_.get(); let n_ = t54 + 1.0; S_6738.bi_.set(n_);  };
            S_6738.bp_.set(({ let t56 = self.g_def_6708.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_6738.bi_.get() % (({ let t55 = self.g_def_6708.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_6738.st_.get() * self.f_smooth01_150_2(S_6738.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150_2(S_6738.bt_.get(), 2.4, 4.2))); S_6738.bo_.set(t57); };
        ew_6748 = (1.0 - m::exp(((-dt_6739) * 0.55)));
        S_6738.page_.set(o_6735.page_.get());;
        if (o_6735.wind_.get() >= 20.0) {
            S_6738.wy_.set(true);;
        } else {
            if (o_6735.wind_.get() < 16.0) {
                S_6738.wy_.set(false);;
            }
        }
        wi_6749 = i64f({  let t58 = (self.f_wxi_638(&k_6736, &S_6738) as f64); S_6738.wi_.set(t58); t58 });;
        i_6742 = 0;;
        'l1: while (i_6742 < 12) {
            { let t59 = S_6738.W1_.get(); let t60 = i_6742; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_6742 == wi_6749) { 1 } else { 0 }) as f64) - S_6738.W1_.r().get(i_6742)) * ew_6748)); t59.set(t60, t62);  };
            { let t63 = S_6738.W_.get(); let t64 = i_6742; let t65 = t63.get(t64); let t66 = (t65 + ((S_6738.W1_.r().get(i_6742) - S_6738.W_.r().get(i_6742)) * ew_6748)); t63.set(t64, t66);  };
            i_6742 = i_6742 + 1;
        }
        k_6736.w3_.set(w3_6747);;
        S_6738.k_.set(k_6736.clone());;
        S_6738.M_.set(self.g_M_6711.clone());;
        k_6736.la_.set(S_6738.la_.get());;
        G_6750 = (if self.g_def_6708.gl_.get().some() { self.f_glowOf_640(&self.g_def_6708.gl_.get(), &S_6738.W_.get(), w3_6747) } else { self.g_def_6708.glow_.get() });
        gc_6751 = self.f_m3_628(&G_6750.c_.get(), w3_6747);
        gsr_6752 = self.f_n3_629(&G_6750.s_.get(), w3_6747);
        vg_6753 = self.f_n3_629(&{ let t67 = G_6750.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_6747);
        back_6754 = self.f_m3_628(&{ let t68 = (self.g_def_6708.mats_.r().dg(self.g_names_6709.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_6747);
        cl_6755 = S_6738.cl_.get();
        wr_6756 = S_6738.wr_.get();
        st_6757 = S_6738.st_.get();
        sno_6758 = S_6738.sn_.get();
        wash_6759 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_6708.wo_.get(); if t70.some() { t70 } else { self.g_def_6708.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_6708.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_6756) + (0.4 * st_6757))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_6758 * 0.45));
        nt_6760 = self.f_clamp_2_0((wn_6746 + (w3_6747[1] * 0.35)), 0, 1);
        if tr(self.g_def_6708.wk_.get()) {
            wash_6759 = self.f_mix_4(&wash_6759, &self.g_def_6708.wo_.get(), (self.g_def_6708.wk_.get() * (1.0 - (sno_6758 * 0.6))));;
        }
        wash_2_9405 = self.f_mix_4(&wash_6759, &self.f_mix_4(&{ let t72 = self.g_def_6708.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_6756) + (0.2 * st_6757))), nt_6760);;
        S_6738.fz_.set(({ let t73 = S_6738.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_6736.fl_.get() - { let t74 = S_6738.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_6739) * 2.6))))));;
        fl_6761 = (S_6738.fz_.get() * 0.42);
        pa_6762 = (!self.g_def_6708.pal_.get().some() || !(self.g_pkS_6728.get().same(&S_6738.clone())));
        ph_6763 = 0;
        ck_6764 = pa_6762;
        if !pa_6762 {
            self.g_pkH_6729.set(((self.g_pkH_6729.get() + 1) % 4));;
            ph_6763 = self.g_pkH_6729.get();;
        }
        if self.g_def_6708.pal_.get().some() {
            i_2_9395 = 0;;
            'l2: while (i_2_9395 < 12) {
                l_g_PQ9_6727.seti(i_2_9395, i64f(m::round((S_6738.W_.r().get(i_2_9395) * 500.0))));;
                i_2_9395 = i_2_9395 + 1;
            }
            i_3_9396 = 0;;
            'l3: while (i_3_9396 < 3) {
                l_g_PQ9_6727.seti((12 + i_3_9396), i64f(m::round((vg(&w3_6747, i_3_9396) * 500.0))));;
                i_3_9396 = i_3_9396 + 1;
            }
            l_g_PQ9_6727.seti(15, i64f(m::round((S_6738.hz_.get() * 500.0))));;
            l_g_PQ9_6727.seti(16, i64f(m::round((S_6738.la_.get() * 500.0))));;
            l_g_PQ9_6727.seti(17, i64f(m::round((S_6738.wr_.get() * 500.0))));;
            l_g_PQ9_6727.seti(18, i64f(m::round(({ let t75 = S_6738.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_6762 {
                i_4_9397 = 0;;
                'l4: while (i_4_9397 < 19) {
                    if !same(l_g_PK9_6726.get(((ph_6763 * 19) + i_4_9397)), l_g_PQ9_6727.get(i_4_9397)) {
                        ck_6764 = true;;
                    }
                    i_4_9397 = i_4_9397 + 1;
                }
            }
            if ck_6764 {
                i_5_9398 = 0;;
                'l5: while (i_5_9398 < 76) {
                    if (pa_6762 || (i64f(m::floor(((i_5_9398 as f64) / 19.0))) == ph_6763)) {
                        l_g_PK9_6726.set(i_5_9398, l_g_PQ9_6727.get((i_5_9398 % 19)));;
                    }
                    i_5_9398 = i_5_9398 + 1;
                }
            }
        }
        if ck_6764 {
            self.g_pkS_6728.set(S_6738.clone());; i_6_9399 = ph_6763;;
            'l6: while (i_6_9399 < 58) {
                q_6765 = self.g_def_6708.mats_.r().dg(self.g_names_6709.get(i_6_9399));
                op_6766 = { let t76 = q_6765._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_6767 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_6765._1_.get(), q_6765._2_.get(), q_6765._3_.get()]), w3_6747);
                dd_6768 = (1.0 - (q_6765._0_.get() / 5.25));
                resp_6769 = (if (op_6766.g_.get().is_nan()) { (0.1 + ((0.9 * dd_6768) * dd_6768)) } else { op_6766.g_.get() });
                if self.g_def_6708.pal_.get().some() {
                    col_6767 = self.f_palOf_639(&self.g_def_6708.pal_.get(), self.g_names_6709.get(i_6_9399), &q_6765, &S_6738.W_.get(), w3_6747);;
                }
                if op_6766.lm_.get().some() {
                    col_6767 = self.f_mix_4(&col_6767, &self.f_m3_628(&op_6766.lm_.get(), w3_6747), S_6738.lm_.get());;
                }
                if op_6766.off_.get().some() {
                    col_6767 = self.f_mix_4(&self.f_m3_628(&op_6766.off_.get(), w3_6747), &col_6767, S_6738.la_.get());;
                }
                if tr(op_6766.bank_.get()) {
                    col_2_9408 = self.f_mix_4(&col_6767, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_6758 * (0.42 - (0.27 * wn_6746))));;
                    col_6767 = self.f_mix_4(&self.f_scl_5(&col_2_9408, ((1.0 - (0.13 * wr_6756)) - (0.17 * st_6757))), &wash_2_9405, 0.12);;
                } else {
                    if tr(op_6766.blt_.get()) {
                        col_6767 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_6767, m::min(1.0, (S_6738.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_6766.e_.get()) && !self.g_def_6708.pal_.get().some()) {
                            col_3_9409 = self.f_mix_4(&col_6767, &wash_2_9405, m::min(0.85, (cl_6755 * (((((0.34 + (0.13 * wr_6756)) + (0.09 * st_6757)) * ({ let t77 = self.g_def_6708.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_6708.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_6768))) * (if (op_6766.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_9399 != 0) { 0.0 } else { 0.3 })))));;
                            col_6767 = self.f_scl_5(&col_3_9409, (1.0 - ((((0.05 * cl_6755) + (0.09 * wr_6756)) + (0.12 * st_6757)) * (if (op_6766.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9410 = self.f_mix_4(&col_6767, &back_6754, (if tr(op_6766.e_.get()) { 0.0 } else { ((S_6738.hz_.get() * 0.55) * (if (i_6_9399 != 0) { (0.35 + (0.65 * dd_6768)) } else { 0.0 })) }));;
                if ((fl_6761 > 0.004) && !self.g_def_6708.pal_.get().some()) {
                    col_4_9410 = self.f_mix_4(&col_4_9410, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_6761 * (0.15 + (0.85 * dd_6768))));;
                }
                g1_6770 = ((gsr_6752 * resp_6769) * (if self.g_def_6708.pal_.get().some() { (if (i_6_9399 != 0) { ((1.0 - (0.75 * w3_6747[1])) - (0.45 * w3_6747[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_6755)) - (0.1 * st_6757)) }));
                j_6743 = 0;;
                'l7: while (j_6743 < 32) {
                    u_6771 = ((j_6743 as f64) / ((32 - 1) as f64));
                    v_6772 = (if (tr(op_6766.e_.get()) || tr(op_6766.ns_.get())) { 1.0 } else { (vg_6753 + ((1.0 - vg_6753) * m::min(1.0, (u_6771 * 1.6)))) });
                    a_6773 = (((g1_6770 * u_6771) * u_6771) * (3.0 - (2.0 * u_6771)));
                    p_6774 = (((i_6_9399 * 32) + j_6743) * 3);
                    x_6740 = 0;;
                    'l8: while (x_6740 < 3) {
                        l_g_LUT_6717.set((p_6774 + x_6740), (((col_4_9410.get(x_6740) * v_6772) * (1.0 - a_6773)) + (gc_6751.get(x_6740) * a_6773)));;
                        x_6740 = x_6740 + 1;
                    }
                    j_6743 = j_6743 + 1;
                }
                rm_6775 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_6747) * (1.0 - (0.3 * wr_6756)));
                sn_6776 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9410, (0.12 + (0.42 * wn_6746)));
                x_3_9426 = 0;;
                'l9: while (x_3_9426 < 3) {
                    l_g_RIM_6718.set(((i_6_9399 * 3) + x_3_9426), ((if (x_3_9426 == 0) { 255.0 } else { ((gc_6751.get(x_3_9426) * 0.5) + 127.0) }) * rm_6775));;
                    l_g_SNO_6719.set(((i_6_9399 * 3) + x_3_9426), sn_6776.get(x_3_9426));;
                    x_3_9426 = x_3_9426 + 1;
                }
                if tr(op_6766.nr_.get()) {
                    l_g_RIM_6718.seti((i_6_9399 * 3), (-1));;
                }
                if tr(op_6766.nc_.get()) {
                    l_g_NC_6722.seti(i_6_9399, 1);;
                }
                i_6_9399 = (i_6_9399 + (if pa_6762 { 1 } else { 4 }));;
            }
        }
        gx_6777 = G_6750.x_.get();
        gy_6778 = G_6750.y_.get();
        key_6779 = ((((i64f(m::round((gx_6777 * 4.0))) * 8192) + i64f(m::round((gy_6778 * 4.0)))) * 8192) + i64f(m::round(G_6750.r_.get())));
        if ((key_6779 as f64) != self.g_gkey_6725.get()) {
            self.g_gkey_6725.set((key_6779 as f64));;
            y_6741 = 0;;
            'l10: while (y_6741 < 64) {
                x_4_9427 = 0;;
                'l11: while (x_4_9427 < 128) {
                    i_7_9400 = (((x_4_9427 as f64) - gx_6777) / G_6750.r_.get());;
                    j_3_9416 = (((y_6741 as f64) - gy_6778) / (G_6750.r_.get() * { let t79 = G_6750.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_6724.seti(((y_6741 * 128) + x_4_9427), (if (((i_7_9400 * i_7_9400) + (j_3_9416 * j_3_9416)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_9400 * i_7_9400) + (j_3_9416 * j_3_9416)))) * ((32 - 1) as f64)))) }));;
                    x_4_9427 = x_4_9427 + 1;
                }
                y_6741 = y_6741 + 1;
            }
        }
        self.g_B_4029.set(S_6738.buf_.get());;
        self.g_B_4029.r().put(&S_6738.base_.r(), f64::NAN);
        if !self.g_def_6708.noBank_.get() {
            self.f_bank_633(&k_6736, &S_6738, &self.g_M_6711, &self.g_def_6708);
        }
        if self.g_def_6708.dyn__.get().some() {
            self.f_anon_1061(&k_6736, &S_6738, &self.g_M_6711, &c_6734);
        }
        y_3_9432 = 0;;
        'l12: while (y_3_9432 < 64) {
            i_8_9401 = self.f_pI_615_0(0, y_3_9432);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_9401 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_9401 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_9401 - 3); let t82 = self.g_B_4029.r().geti(i_8_9401); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9402 = self.f_pI_615_0(127, y_3_9432);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9402 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9402 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9402 + 3); let t91 = self.g_B_4029.r().geti(i_9_9402); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9432 = y_3_9432 + 1;
        }
        j_4_9417 = 1;;
        'l13: while (j_4_9417 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_9417)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_9417)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_9417 = j_4_9417 + 1;
        }
        ss_6780 = self.f_n3_629(&(if self.g_def_6708.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_6747);
        ez_6781 = 0.0;
        rk_6784 = 1.0;
        if (self.g_def_6708.pal_.get().some() && (w3_6747[0] < 0.999)) {
            i_10_9403 = 0;;
            'l14: while (i_10_9403 < 12) {
                ez_6781 = (ez_6781 + (S_6738.W_.r().get(i_10_9403) * ((self.g_EDGE_4114.at(i_10_9403)[0] * w3_6747[1]) + (self.g_EDGE_4114.at(i_10_9403)[1] * w3_6747[2]))));;
                i_10_9403 = i_10_9403 + 1;
            }
            rk_6784 = w3_6747[0];;
        }
        tr_6785 = { let t98 = self.g_def_6708.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_6786 = (tr_6785[0] * ss_6780);
        s1_6787 = (tr_6785[1] * ss_6780);
        s2_6788 = (tr_6785[2] * ss_6780);
        sa_6789 = k_6736.sa_.get();
        Z_6790 = self.g_B_4029.get();
        y_4_9433 = 0;; o_2_9392 = 0;;
        'l15: while (y_4_9433 < 64) {
            x_5_9428 = 0;; i_11_9404 = self.f_pI_615_0(0, y_4_9433);;
            'l16: while (x_5_9428 < 128) {
                m_6791 = Z_6790.geti(i_11_9404);;
                d_6792 = l_g_D_6712.get(m_6791);;
                p_3_9422 = (((m_6791 * 32) + l_g_GM_6724.geti(((y_4_9433 * 128) + x_5_9428))) * 3);;
                r_6794 = l_g_LUT_6717.get(p_3_9422);;
                g_6795 = l_g_LUT_6717.get((p_3_9422 + 1));;
                b_6796 = l_g_LUT_6717.get((p_3_9422 + 2));;
                if !(l_g_EM_6720.geti(m_6791) != 0) {
                    u1_6797 = l_g_DN_6713.get(Z_6790.geti((i_11_9404 - 136)));;
                    l1_6798 = l_g_DN_6713.get(Z_6790.geti((i_11_9404 - 1)));;
                    if !(l_g_NS_6721.geti(m_6791) != 0) {
                        s_6793 = 0.0;;
                        if (u1_6797 > d_6792) {
                            s_6793 = 0.3;;
                        } else {
                            if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 + 136))) > d_6792) {
                                s_6793 = 0.26;;
                            } else {
                                if (l1_6798 > d_6792) {
                                    s_6793 = 0.26;;
                                } else {
                                    if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 + 1))) > d_6792) {
                                        s_6793 = 0.16;;
                                    } else {
                                        if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - (2 * 136)))) > d_6792) {
                                            s_6793 = 0.19;;
                                        } else {
                                            if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 + (2 * 136)))) > d_6792) {
                                                s_6793 = 0.16;;
                                            } else {
                                                if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - 2))) > d_6792) {
                                                    s_6793 = 0.15;;
                                                } else {
                                                    if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - (3 * 136)))) > d_6792) {
                                                        s_6793 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 + (3 * 136)))) > d_6792) {
                                                            s_6793 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - 3))) > d_6792) {
                                                                s_6793 = 0.06;;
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
                        if tr(s_6793) {
                            r_6794 = (r_6794 * (1.0 - (s_6793 * s0_6786)));;
                            g_6795 = (g_6795 * (1.0 - (s_6793 * s1_6787)));;
                            b_6796 = (b_6796 * (1.0 - (s_6793 * s2_6788)));;
                        }
                    }
                    if ((((ez_6781 > 0.02) && !(l_g_NS_6721.geti(m_6791) != 0)) && (d_6792 > 0.85)) && (l_g_RIM_6718.get((m_6791 * 3)) >= 0.0)) {
                        s_3_9442 = (d_6792 - 0.4);;
                        if ((u1_6797 < s_3_9442) || ((if ((x_5_9428 as f64) < gx_6777) { l_g_DN_6713.get(Z_6790.geti((i_11_9404 + 1))) } else { l1_6798 }) < s_3_9442)) {
                            eg_6782 = ((ez_6781 * (0.16 + (((1 * l_g_GM_6724.geti(((y_4_9433 * 128) + x_5_9428))) as f64) / ((32 - 1) as f64)))) * (if (u1_6797 < s_3_9442) { 1.0 } else { 0.8 }));;
                            if (eg_6782 > 0.9) {
                                eg_6782 = 0.9;;
                            }
                            r_6794 = (r_6794 + ((gc_6751.get(0) - r_6794) * eg_6782));;
                            g_6795 = (g_6795 + ((gc_6751.get(1) - g_6795) * eg_6782));;
                            b_6796 = (b_6796 + ((gc_6751.get(2) - b_6796) * eg_6782));;
                        }
                    }
                    s_4_9443 = (m_6791 * 3);;
                    if (l_g_RIM_6718.get(s_4_9443) >= 0.0) {
                        if (u1_6797 < d_6792) {
                            if (((sa_6789 > 0.05) && !(l_g_NS_6721.geti(m_6791) != 0)) && !(l_g_NC_6722.geti(m_6791) != 0)) {
                                r_6794 = (r_6794 + ((l_g_SNO_6719.get(s_4_9443) - r_6794) * sa_6789));;
                                g_6795 = (g_6795 + ((l_g_SNO_6719.get((s_4_9443 + 1)) - g_6795) * sa_6789));;
                                b_6796 = (b_6796 + ((l_g_SNO_6719.get((s_4_9443 + 2)) - b_6796) * sa_6789));;
                            } else {
                                r_6794 = (r_6794 + ((rk_6784 * l_g_RIM_6718.get(s_4_9443)) * (1.0 - (r_6794 / 255.0))));;
                                g_6795 = (g_6795 + ((rk_6784 * l_g_RIM_6718.get((s_4_9443 + 1))) * (1.0 - (g_6795 / 255.0))));;
                                b_6796 = (b_6796 + ((rk_6784 * l_g_RIM_6718.get((s_4_9443 + 2))) * (1.0 - (b_6796 / 255.0))));;
                            }
                        } else {
                            if (l1_6798 < d_6792) {
                                s0b_6783 = (0.5 * rk_6784);;
                                r_6794 = (r_6794 + ((l_g_RIM_6718.get(s_4_9443) * s0b_6783) * (1.0 - (r_6794 / 255.0))));;
                                g_6795 = (g_6795 + ((l_g_RIM_6718.get((s_4_9443 + 1)) * s0b_6783) * (1.0 - (g_6795 / 255.0))));;
                                b_6796 = (b_6796 + ((l_g_RIM_6718.get((s_4_9443 + 2)) * s0b_6783) * (1.0 - (b_6796 / 255.0))));;
                            } else {
                                if ((((sa_6789 > 0.4) && !(l_g_NS_6721.geti(m_6791) != 0)) && !(l_g_NC_6722.geti(m_6791) != 0)) && (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - (2 * 136)))) < d_6792)) {
                                    p_4_9423 = ((sa_6789 - 0.4) * 1.1);;
                                    r_6794 = (r_6794 + ((l_g_SNO_6719.get(s_4_9443) - r_6794) * p_4_9423));;
                                    g_6795 = (g_6795 + ((l_g_SNO_6719.get((s_4_9443 + 1)) - g_6795) * p_4_9423));;
                                    b_6796 = (b_6796 + ((l_g_SNO_6719.get((s_4_9443 + 2)) - b_6796) * p_4_9423));;
                                } else {
                                    if (((((sa_6789 > 0.7) && !(l_g_NS_6721.geti(m_6791) != 0)) && !(l_g_NC_6722.geti(m_6791) != 0)) && (d_6792 > 3.0)) && (l_g_DN_6713.get(Z_6790.geti((i_11_9404 - (3 * 136)))) < d_6792)) {
                                        p_5_9424 = 0.5;;
                                        r_6794 = (r_6794 + ((l_g_SNO_6719.get(s_4_9443) - r_6794) * p_5_9424));;
                                        g_6795 = (g_6795 + ((l_g_SNO_6719.get((s_4_9443 + 1)) - g_6795) * p_5_9424));;
                                        b_6796 = (b_6796 + ((l_g_SNO_6719.get((s_4_9443 + 2)) - b_6796) * p_5_9424));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_9392, r_6794);;
                l_g_fb_5.set((o_2_9392 + 1), g_6795);;
                l_g_fb_5.set((o_2_9392 + 2), b_6796);;
                x_5_9428 = x_5_9428 + 1; i_11_9404 = i_11_9404 + 1; o_2_9392 = (o_2_9392 + 3);;
            }
            y_4_9433 = y_4_9433 + 1;
        }
        if (!self.g_def_6708.noBank_.get() && (S_6738.bo_.get() > 0.05)) {
            self.f_warm_652((S_6738.bp_.get()[0] + 3.0), (S_6738.bp_.get()[1] + 17.0), 26, (0.24 * S_6738.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_6708.post_.get().some() {
            self.f_anon_1062(&k_6736, &S_6738, &self.g_M_6711);
        }
        if !self.g_def_6708.ownWx_.get() {
            self.f_splashes_647(&k_6736, &S_6738, &self.g_M_6711, &self.g_def_6708);
            self.f_rainStrips_645(&k_6736, &S_6738, wn_6746, 5.25);
            self.f_flakes_646(&k_6736, &S_6738, 5.25);
        }
    }

    fn f___frame_1070(&self, op_6859: f64, t_6860: f64, dt_6861: f64, tod_6862: Sym, wx_6863: Sym, wind_6864: f64, page_6865: Sym, haze_6866: f64, lights_6867: bool, k_6868: f64, tt_6869: f64, p_6870: f64) {
        let mut o_6871: R<S0> = <R<S0>>::u();
        let mut a_6872: R<S1> = <R<S1>>::u();
        let mut q_6873: R<S2> = <R<S2>>::u();
        let mut q_2_9480: R<S2> = <R<S2>>::u();
        let mut q_4_9482: R<S2> = <R<S2>>::u();
        let mut a_2_9483: R<S1> = <R<S1>>::u();
        let mut a_3_9484: R<S1> = <R<S1>>::u();
        let mut a_4_9485: R<S1> = <R<S1>>::u();
        if (op_6859 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6871 = R::new(S0 { tod_: Cell::new(tod_6862), wx_: Cell::new(wx_6863), wind_: Cell::new(wind_6864), haze_: Cell::new(haze_6866), lights_: Cell::new(lights_6867), future_: Cell::new(wx_6863), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6865) });
        self.g___c_308.t_.set(t_6860);;
        self.g___c_308.dt_.set(dt_6861);;
        if (op_6859 == 1.0) {
            q_6873 = self.f_evCtx_154(&o_6871, &self.g___c_308);;
            a_6872 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6868)), t0_: Cell::new(t_6860), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6869), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6872.clone());;
            if (a_6872.d_.r().start_.get()).some() {
                self.call0((a_6872.d_.r().start_.get()), &a_6872.clone(), &q_6873.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6872.skip_.get());;
            self.g___dur_311.set(a_6872.dur_.get());;
            if a_6872.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6859 == 2.0) {
            a_2_9483 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9483.clone().some() {
                a_2_9483.tt_.set(tt_6869);;
                a_2_9483.p_.set(p_6870);;
                if (a_2_9483.d_.r().draw_.get()).some() {
                    q_2_9480 = self.f_evCtx_154(&o_6871, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9483.d_.r().draw_.get()), &a_2_9483.clone(), &q_2_9480.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6859 == 3.0) {
            a_3_9484 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9484.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9484.d_.r().end_.get()).some() {
                    q_4_9482 = self.f_evCtx_154(&o_6871, &self.g___c_308);;
                    self.call2((a_3_9484.d_.r().end_.get()), &a_3_9484.clone(), &q_4_9482.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9485 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9485.clone().some() {
            a_4_9485.tt_.set(tt_6869);;
            a_4_9485.p_.set(p_6870);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_1056(&self.g___c_308, &o_6871);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_1(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_4(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7299: i64 = 0;
        let mut y_2_7300: i64 = 0;
        x_2_7299 = x_1316;;
        y_2_7300 = y_1317;;
        if ((((x_2_7299 < 0) || (y_2_7300 < 0)) || (x_2_7299 >= 128)) || (y_2_7300 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7300 * 128) + x_2_7299)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7299, y_2_7300, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8253: i64 = 0;
        let mut y_2_8254: i64 = 0;
        x_2_8253 = i64f(m::floor(x_4208));;
        y_2_8254 = i64f(m::floor(y_4209));;
        if (((((x_2_8253 >= 0) && (y_2_8254 >= 0)) && (x_2_8253 < 128)) && (y_2_8254 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8253, y_2_8254))) < d_4210)) {
            self.f_ep_141(x_2_8253, y_2_8254, &col_4211, a_4212);
        }
    }

    fn f_anon_1064(&self, e_6824: &R<S1>) {
        let mut a_6825: f64 = f64::NAN;
        let mut i_6826: i64 = 0;
        a_6825 = self.f_env_151(e_6824.p_.get(), 0.2, 0.6);
        i_6826 = 0;;
        'l1: while (i_6826 < 11) {
            self.f_pd_626(((92.0 - (e_6824.p_.get() * 26.0)) + (i_6826 as f64)), ((5.0 + (e_6824.p_.get() * 9.0)) - ((i_6826 as f64) * 0.4)), 0.25, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6825 * (1.0 - ((i_6826 as f64) / 11.0))));
            i_6826 = i_6826 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1064 => { self.f_anon_1064(a0_); },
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

    fn f_H1_953(&self, x_5936: f64) -> f64 {
        return (((30.4 - (3.6 * self.f_gs_624(x_5936, 4, 12))) - (3.2 * self.f_gs_624(x_5936, 122, 14))) + (0.5 * m::sin((x_5936 * 0.4))));
    }

    fn f_H2_954(&self, x_5937: f64) -> f64 {
        return (((33.0 - (2.4 * self.f_gs_624(x_5937, 16, 9))) - (3.2 * self.f_gs_624(x_5937, 110, 10))) + (0.4 * m::sin(((x_5937 * 0.33) + 2.0))));
    }

    fn f_anon_960(&self, x_5959: f64) -> f64 {
        return (((35.6 + (0.4 * m::sin((x_5959 * 0.3)))) - (0.8 * self.f_gs_624(x_5959, 0, 16))) - (0.8 * self.f_gs_624(x_5959, 122, 14)));
    }

    fn f_anon_961(&self, x_5960: f64) -> f64 {
        return (37.0 + (0.5 * m::sin(((x_5960 * 0.11) + 1.0))));
    }

    fn f_anon_962(&self, x_5961: f64) -> f64 {
        return (((44.6 + (4.6 * self.f_smooth01_150_3(x_5961, 96, 60))) - (2.0 * self.f_smooth01_150_3(x_5961, 100, 126))) + (0.5 * m::sin(((x_5961 * 0.16) + 3.0))));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            953 => self.f_H1_953(a0_),
            954 => self.f_H2_954(a0_),
            960 => self.f_anon_960(a0_),
            961 => self.f_anon_961(a0_),
            962 => self.f_anon_962(a0_),
            963 => self.f_near_963(a0_),
            _ => undef_fn(f_),
        }
    }
}
