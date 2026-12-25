// Converted from the JS world "rooftopcats" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("rooftopcats.bin");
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
    k0_: JC<R<S12>>,
    wi_: Cell<f64>,
    H_: Cell<f64>,
    bg_: Cell<f64>,
    rn_: JC<Arr<R<S22>>>,
    fk2_: JC<Arr<R<S23>>>,
    hs_: JC<Arr<R<S24>>>,
    sp2_: JC<Arr<R<S25>>>,
    Ld_: JC<Arr<f64>>,
    Gd_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    rg_: JC<Arr<Arr<f64>>>,
    hp_: JC<Arr<[f64; 3]>>,
    lf2_: JC<Arr<R<S26>>>,
    wl_: JC<Arr<f64>>,
    prt_: JC<Arr<Arr<f64>>>,
    pg_: JC<Arr<R<S27>>>,
    wd_: Cell<f64>,
    fsh_: Cell<f64>,
    sno_: Cell<f64>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    wet_: Cell<bool>,
    dsc_: JC<Arr<f64>>,
    rnf_: Cell<f64>,
    snf_: Cell<f64>,
    hlf_: Cell<f64>,
    gst_: Cell<f64>,
    sht_: Cell<f64>,
    va_: Cell<f64>,
    lamp_: Cell<f64>,
    owl_: JC<R<S27>>,
    A_: JC<R<S28>>,
    T_: Cell<f64>,
    W_: JC<Arr<f64>>,
    cl__: JC<R<S29>>,
    sfr_: JC<R<S30>>,
    dfa_: Cell<f64>,
    k_: JC<R<S12>>,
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
    M_: JC<R<S31>>,
    fz_: Cell<f64>,
    lm_: Cell<f64>,
    sa2_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { k0_: Ld::ld(r), wi_: Ld::ld(r), H_: Ld::ld(r), bg_: Ld::ld(r), rn_: Ld::ld(r), fk2_: Ld::ld(r), hs_: Ld::ld(r), sp2_: Ld::ld(r), Ld_: Ld::ld(r), Gd_: Ld::ld(r), P_: Ld::ld(r), G_: Ld::ld(r), rg_: Ld::ld(r), hp_: Ld::ld(r), lf2_: Ld::ld(r), wl_: Ld::ld(r), prt_: Ld::ld(r), pg_: Ld::ld(r), wd_: Ld::ld(r), fsh_: Ld::ld(r), sno_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), wet_: Ld::ld(r), dsc_: Ld::ld(r), rnf_: Ld::ld(r), snf_: Ld::ld(r), hlf_: Ld::ld(r), gst_: Ld::ld(r), sht_: Ld::ld(r), va_: Ld::ld(r), lamp_: Ld::ld(r), owl_: Ld::ld(r), A_: Ld::ld(r), T_: Ld::ld(r), W_: Ld::ld(r), cl__: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), k_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), cl_: Ld::ld(r), st_: Ld::ld(r), wr_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), wv_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), M_: Ld::ld(r), fz_: Ld::ld(r), lm_: Ld::ld(r), sa2_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S59>>,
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
    mats_: JC<R<S39>>,
    pal_: JC<R<S40>>,
    gl_: JC<R<S37>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S60>>>,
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
    on_: Cell<bool>,
    d_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    c_: JC<Arr<f64>>,
    g_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    t_: Cell<f64>,
    s_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S27 {
    st_: Cell<f64>,
    t_: Cell<f64>,
    u_: Cell<f64>,
    n_: Cell<f64>,
    w_: Cell<f64>,
    s_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    ox_: Cell<f64>,
    oy_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { st_: Ld::ld(r), t_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r), w_: Ld::ld(r), s_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), ox_: Ld::ld(r), oy_: Ld::ld(r) } } }
pub struct S28 {
    /// M K
    d: [JC<R<S32>>; 2],
    x: Extra<R<S32>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 2] = [Sym(79), Sym(77)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 79 => Some(0), 77 => Some(1), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> R<S32> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S32>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    /// F M K
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 3] = [Sym(72), Sym(79), Sym(77)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 72 => Some(0), 79 => Some(1), 77 => Some(2), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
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
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S31 {
    ord: Ord_,
    /// nul sk0 sk1 sk2 sk3 sea lmp cwn cl3 cl1 cl2 ov1 ov2 vag van bth bts shd shu cF1 cF2 cF3 cF4 cF5 cF6 cF7 cF8 cF9 cM1 cM2 cM3 cM4 cM5 cM6 cM7 cM8 cM9 cK1 cK2 cK3 cK5 cK6 cK7 cK8 cK9 b1 cad lh lhr cat h2 h2r h1r h1 h4r h4 h3 h3r h3d rw rf2l rf2d rf2 std stk slb sld pot ptd rm rmd rmf pif pic pll lmk ptp pl cus cul chk hol prb prr prd rfg rfd rfl rf gut wad wal sil vnt drl drd drr th1 th2 th3 th4 th5 hw um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 111],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 111] = [Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 153 => Some(0), 154 => Some(1), 155 => Some(2), 156 => Some(3), 157 => Some(4), 158 => Some(5), 159 => Some(6), 160 => Some(7), 161 => Some(8), 162 => Some(9), 163 => Some(10), 164 => Some(11), 165 => Some(12), 166 => Some(13), 167 => Some(14), 168 => Some(15), 169 => Some(16), 170 => Some(17), 171 => Some(18), 172 => Some(19), 173 => Some(20), 174 => Some(21), 175 => Some(22), 176 => Some(23), 177 => Some(24), 178 => Some(25), 179 => Some(26), 180 => Some(27), 181 => Some(28), 182 => Some(29), 183 => Some(30), 184 => Some(31), 185 => Some(32), 186 => Some(33), 187 => Some(34), 188 => Some(35), 189 => Some(36), 190 => Some(37), 191 => Some(38), 192 => Some(39), 193 => Some(40), 194 => Some(41), 195 => Some(42), 196 => Some(43), 197 => Some(44), 198 => Some(45), 199 => Some(46), 200 => Some(47), 201 => Some(48), 202 => Some(49), 203 => Some(50), 204 => Some(51), 205 => Some(52), 206 => Some(53), 207 => Some(54), 208 => Some(55), 209 => Some(56), 210 => Some(57), 211 => Some(58), 212 => Some(59), 213 => Some(60), 214 => Some(61), 215 => Some(62), 216 => Some(63), 217 => Some(64), 218 => Some(65), 219 => Some(66), 220 => Some(67), 221 => Some(68), 222 => Some(69), 223 => Some(70), 224 => Some(71), 225 => Some(72), 226 => Some(73), 227 => Some(74), 228 => Some(75), 229 => Some(76), 230 => Some(77), 231 => Some(78), 232 => Some(79), 233 => Some(80), 234 => Some(81), 235 => Some(82), 236 => Some(83), 237 => Some(84), 238 => Some(85), 239 => Some(86), 240 => Some(87), 241 => Some(88), 242 => Some(89), 243 => Some(90), 244 => Some(91), 245 => Some(92), 246 => Some(93), 247 => Some(94), 248 => Some(95), 249 => Some(96), 250 => Some(97), 251 => Some(98), 252 => Some(99), 253 => Some(100), 254 => Some(101), 255 => Some(102), 256 => Some(103), 257 => Some(104), 258 => Some(105), 259 => Some(106), 260 => Some(107), 261 => Some(108), 262 => Some(109), 263 => Some(110), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S32 {
    sf_: Cell<f64>,
    md_: Cell<f64>,
    ls_: Cell<f64>,
    x_: Cell<f64>,
    pose_: Cell<Sym>,
    y_: Cell<f64>,
    fs_: Cell<f64>,
    hf_: Cell<f64>,
    st_: Cell<f64>,
    t_: Cell<f64>,
    ph_: Cell<f64>,
    u_: Cell<f64>,
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
    L_: JC<Arr<R<S33>>>,
    P_: JC<Ta<f64>>,
    lid_: Cell<f64>,
    bl_: Cell<f64>,
    ear_: Cell<f64>,
    hv_: Cell<f64>,
    tw_: Cell<f64>,
    tk_: Cell<f64>,
    v_: Cell<f64>,
    tx_: Cell<f64>,
    wh_: Cell<f64>,
    pr_: Cell<f64>,
    pf_: Cell<f64>,
    dv_: Cell<f64>,
    df_: Cell<f64>,
    dw_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { sf_: Ld::ld(r), md_: Ld::ld(r), ls_: Ld::ld(r), x_: Ld::ld(r), pose_: Ld::ld(r), y_: Ld::ld(r), fs_: Ld::ld(r), hf_: Ld::ld(r), st_: Ld::ld(r), t_: Ld::ld(r), ph_: Ld::ld(r), u_: Ld::ld(r), x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r), L_: Ld::ld(r), P_: Ld::ld(r), lid_: Ld::ld(r), bl_: Ld::ld(r), ear_: Ld::ld(r), hv_: Ld::ld(r), tw_: Ld::ld(r), tk_: Ld::ld(r), v_: Ld::ld(r), tx_: Ld::ld(r), wh_: Ld::ld(r), pr_: Ld::ld(r), pf_: Ld::ld(r), dv_: Ld::ld(r), df_: Ld::ld(r), dw_: Ld::ld(r) } } }
pub struct S33 {
    k_: Cell<f64>,
    x_: Cell<f64>,
    sf_: Cell<f64>,
    f_: Cell<f64>,
    p_: Cell<Sym>,
    h_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { k_: Ld::ld(r), x_: Ld::ld(r), sf_: Ld::ld(r), f_: Ld::ld(r), p_: Ld::ld(r), h_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S34 {
    /// F M K
    d: [JC<Arr<Arr<R<S33>>>>; 3],
    x: Extra<Arr<Arr<R<S33>>>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 3] = [Sym(72), Sym(79), Sym(77)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 72 => Some(0), 79 => Some(1), 77 => Some(2), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<Arr<R<S33>>> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<R<S33>>>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S34>>; 12],
    x: Extra<R<S34>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 12] = [Sym(136), Sym(296), Sym(295), Sym(294), Sym(297), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(298), Sym(134)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 296 => Some(1), 295 => Some(2), 294 => Some(3), 297 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 298 => Some(10), 134 => Some(11), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> R<S34> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S34>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    /// stand sit loaf bask curl crouch stretch wash arch paw bat gather fly land
    d: [JC<Arr<f64>>; 14],
    x: Extra<Arr<f64>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 14] = [Sym(145), Sym(143), Sym(152), Sym(150), Sym(151), Sym(360), Sym(149), Sym(146), Sym(361), Sym(148), Sym(147), Sym(144), Sym(141), Sym(142)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 145 => Some(0), 143 => Some(1), 152 => Some(2), 150 => Some(3), 151 => Some(4), 360 => Some(5), 149 => Some(6), 146 => Some(7), 361 => Some(8), 148 => Some(9), 147 => Some(10), 144 => Some(11), 141 => Some(12), 142 => Some(13), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S38>>; 12],
    x: Extra<R<S38>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 12] = [Sym(136), Sym(294), Sym(133), Sym(135), Sym(134), Sym(295), Sym(296), Sym(297), Sym(137), Sym(138), Sym(139), Sym(298)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 294 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 295 => Some(5), 296 => Some(6), 297 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 298 => Some(11), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> R<S38> { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S38>) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S39 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 sea lh lhr bts bth cat cad cwn h1 h1r h2 h2r h3 h3r h3d h4 h4r hw van vag rw rf2 rf2d rf2l stk std slb sld pot ptd rm rmd rmf pl pll ptp cus cul lmp lmk pic pif chk hol cF1 cF2 cF3 cF4 cF5 cF6 cF7 cF8 cF9 cM1 cM2 cM3 cM4 cM5 cM6 cM7 cM8 cM9 cK1 cK2 cK3 cK5 cK6 cK7 cK8 cK9 rf rfd rfl rfg gut prr prd prb wal wad sil shu shd vnt drr drd drl um1 um2 um3 pp
    d: [JC<R<S14>>; 107],
    x: Extra<R<S14>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 107] = [Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(161), Sym(162), Sym(163), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(165), Sym(164), Sym(198), Sym(158), Sym(200), Sym(201), Sym(169), Sym(168), Sym(202), Sym(199), Sym(160), Sym(206), Sym(205), Sym(203), Sym(204), Sym(209), Sym(210), Sym(211), Sym(208), Sym(207), Sym(255), Sym(167), Sym(166), Sym(212), Sym(215), Sym(214), Sym(213), Sym(217), Sym(216), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(230), Sym(227), Sym(229), Sym(231), Sym(232), Sym(159), Sym(228), Sym(226), Sym(225), Sym(233), Sym(234), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(241), Sym(239), Sym(240), Sym(238), Sym(242), Sym(236), Sym(237), Sym(235), Sym(244), Sym(243), Sym(245), Sym(171), Sym(170), Sym(246), Sym(249), Sym(248), Sym(247), Sym(256), Sym(257), Sym(258), Sym(259)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 153 => Some(0), 154 => Some(1), 155 => Some(2), 156 => Some(3), 157 => Some(4), 161 => Some(5), 162 => Some(6), 163 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 165 => Some(13), 164 => Some(14), 198 => Some(15), 158 => Some(16), 200 => Some(17), 201 => Some(18), 169 => Some(19), 168 => Some(20), 202 => Some(21), 199 => Some(22), 160 => Some(23), 206 => Some(24), 205 => Some(25), 203 => Some(26), 204 => Some(27), 209 => Some(28), 210 => Some(29), 211 => Some(30), 208 => Some(31), 207 => Some(32), 255 => Some(33), 167 => Some(34), 166 => Some(35), 212 => Some(36), 215 => Some(37), 214 => Some(38), 213 => Some(39), 217 => Some(40), 216 => Some(41), 218 => Some(42), 219 => Some(43), 220 => Some(44), 221 => Some(45), 222 => Some(46), 223 => Some(47), 224 => Some(48), 230 => Some(49), 227 => Some(50), 229 => Some(51), 231 => Some(52), 232 => Some(53), 159 => Some(54), 228 => Some(55), 226 => Some(56), 225 => Some(57), 233 => Some(58), 234 => Some(59), 172 => Some(60), 173 => Some(61), 174 => Some(62), 175 => Some(63), 176 => Some(64), 177 => Some(65), 178 => Some(66), 179 => Some(67), 180 => Some(68), 181 => Some(69), 182 => Some(70), 183 => Some(71), 184 => Some(72), 185 => Some(73), 186 => Some(74), 187 => Some(75), 188 => Some(76), 189 => Some(77), 190 => Some(78), 191 => Some(79), 192 => Some(80), 193 => Some(81), 194 => Some(82), 195 => Some(83), 196 => Some(84), 197 => Some(85), 241 => Some(86), 239 => Some(87), 240 => Some(88), 238 => Some(89), 242 => Some(90), 236 => Some(91), 237 => Some(92), 235 => Some(93), 244 => Some(94), 243 => Some(95), 245 => Some(96), 171 => Some(97), 170 => Some(98), 246 => Some(99), 249 => Some(100), 248 => Some(101), 247 => Some(102), 256 => Some(103), 257 => Some(104), 258 => Some(105), 259 => Some(106), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S41>>; 12],
    x: Extra<R<S41>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S40: [Sym; 12] = [Sym(136), Sym(294), Sym(133), Sym(135), Sym(134), Sym(295), Sym(296), Sym(297), Sym(137), Sym(138), Sym(139), Sym(298)];
#[inline] fn K_S40_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 294 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 295 => Some(5), 296 => Some(6), 297 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 298 => Some(11), _ => None } }
impl S40 {
    fn dg(&self, k: Sym) -> R<S41> { match K_S40_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S41>) { match K_S40_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S41 {
    /// nul sk0 sk1 sk2 sk3 cl1 cl3 cl2 ov1 ov2 th1 th2 th3 th4 th5 b1 sea lh lhr bts bth cat cad cwn h1 h1r h2 h2r h3 h3r h3d h4 h4r hw van vag rw rf2 rf2d rf2l stk std slb sld pot ptd rm rmd rmf pl pll ptp cus cul lmp lmk pic pif chk hol cF1 cF2 cF3 cF4 cF5 cF6 cF7 cF8 cF9 cM1 cM2 cM3 cM4 cM5 cM6 cM7 cM8 cM9 cK1 cK2 cK3 cK5 cK6 cK7 cK8 cK9 rf rfd rfl rfg gut prr prd prb wal wad sil shu shd vnt drr drd drl
    d: [JC<Arr<Arr<f64>>>; 103],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S41: [Sym; 103] = [Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(162), Sym(161), Sym(163), Sym(164), Sym(165), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(198), Sym(158), Sym(200), Sym(201), Sym(169), Sym(168), Sym(202), Sym(199), Sym(160), Sym(206), Sym(205), Sym(203), Sym(204), Sym(209), Sym(210), Sym(211), Sym(208), Sym(207), Sym(255), Sym(167), Sym(166), Sym(212), Sym(215), Sym(214), Sym(213), Sym(217), Sym(216), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(230), Sym(227), Sym(229), Sym(231), Sym(232), Sym(159), Sym(228), Sym(226), Sym(225), Sym(233), Sym(234), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(241), Sym(239), Sym(240), Sym(238), Sym(242), Sym(236), Sym(237), Sym(235), Sym(244), Sym(243), Sym(245), Sym(171), Sym(170), Sym(246), Sym(249), Sym(248), Sym(247)];
#[inline] fn K_S41_(k: Sym) -> Option<usize> { match k.0 { 153 => Some(0), 154 => Some(1), 155 => Some(2), 156 => Some(3), 157 => Some(4), 162 => Some(5), 161 => Some(6), 163 => Some(7), 164 => Some(8), 165 => Some(9), 250 => Some(10), 251 => Some(11), 252 => Some(12), 253 => Some(13), 254 => Some(14), 198 => Some(15), 158 => Some(16), 200 => Some(17), 201 => Some(18), 169 => Some(19), 168 => Some(20), 202 => Some(21), 199 => Some(22), 160 => Some(23), 206 => Some(24), 205 => Some(25), 203 => Some(26), 204 => Some(27), 209 => Some(28), 210 => Some(29), 211 => Some(30), 208 => Some(31), 207 => Some(32), 255 => Some(33), 167 => Some(34), 166 => Some(35), 212 => Some(36), 215 => Some(37), 214 => Some(38), 213 => Some(39), 217 => Some(40), 216 => Some(41), 218 => Some(42), 219 => Some(43), 220 => Some(44), 221 => Some(45), 222 => Some(46), 223 => Some(47), 224 => Some(48), 230 => Some(49), 227 => Some(50), 229 => Some(51), 231 => Some(52), 232 => Some(53), 159 => Some(54), 228 => Some(55), 226 => Some(56), 225 => Some(57), 233 => Some(58), 234 => Some(59), 172 => Some(60), 173 => Some(61), 174 => Some(62), 175 => Some(63), 176 => Some(64), 177 => Some(65), 178 => Some(66), 179 => Some(67), 180 => Some(68), 181 => Some(69), 182 => Some(70), 183 => Some(71), 184 => Some(72), 185 => Some(73), 186 => Some(74), 187 => Some(75), 188 => Some(76), 189 => Some(77), 190 => Some(78), 191 => Some(79), 192 => Some(80), 193 => Some(81), 194 => Some(82), 195 => Some(83), 196 => Some(84), 197 => Some(85), 241 => Some(86), 239 => Some(87), 240 => Some(88), 238 => Some(89), 242 => Some(90), 236 => Some(91), 237 => Some(92), 235 => Some(93), 244 => Some(94), 243 => Some(95), 245 => Some(96), 171 => Some(97), 170 => Some(98), 246 => Some(99), 249 => Some(100), 248 => Some(101), 247 => Some(102), _ => None } }
impl S41 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S41_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S41_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S42 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: JC<R<S43>>,
    _6_: JC<R<S44>>,
    _7_: JC<R<S45>>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S43 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S44 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S45 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<[f64; 2]>>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S46 {
    /// F M K
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S46: [Sym; 3] = [Sym(72), Sym(79), Sym(77)];
#[inline] fn K_S46_(k: Sym) -> Option<usize> { match k.0 { 72 => Some(0), 79 => Some(1), 77 => Some(2), _ => None } }
impl S46 {
    fn dg(&self, k: Sym) -> f64 { match K_S46_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S46_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S47 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S47 { fn ld(r: &mut Rd) -> Self { let _ = &r; S47 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S47: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S47_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S47 {
    fn dg(&self, k: Sym) -> f64 { match K_S47_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S47_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S48 {
    /// F M K
    d: [JC<R<S49>>; 3],
    x: Extra<R<S49>>,
}
impl Ld for S48 { fn ld(r: &mut Rd) -> Self { let _ = &r; S48 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S48: [Sym; 3] = [Sym(72), Sym(79), Sym(77)];
#[inline] fn K_S48_(k: Sym) -> Option<usize> { match k.0 { 72 => Some(0), 79 => Some(1), 77 => Some(2), _ => None } }
impl S48 {
    fn dg(&self, k: Sym) -> R<S49> { match K_S48_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S49>) { match K_S48_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S49 {
    z_: Cell<f64>,
    fat_: Cell<f64>,
    leg_: Cell<f64>,
    tw_: Cell<f64>,
    shag_: Cell<f64>,
    hy_: Cell<f64>,
    s_: JC<Arr<Sym>>,
    f_: JC<Arr<Sym>>,
    b_: JC<Arr<Sym>>,
}
impl Ld for S49 { fn ld(r: &mut Rd) -> Self { let _ = &r; S49 { z_: Ld::ld(r), fat_: Ld::ld(r), leg_: Ld::ld(r), tw_: Ld::ld(r), shag_: Ld::ld(r), hy_: Ld::ld(r), s_: Ld::ld(r), f_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S50 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 sea lh lhr bts bth cat cad cwn h1 h1r h2 h2r h3 h3r h3d h4 h4r hw van vag rw rf2 rf2d rf2l stk std slb sld pot ptd rm rmd rmf pl pll ptp cus cul lmp lmk pic pif chk hol cF1 cF2 cF3 cF4 cF5 cF6 cF7 cF8 cF9 cM1 cM2 cM3 cM4 cM5 cM6 cM7 cM8 cM9 cK1 cK2 cK3 cK5 cK6 cK7 cK8 cK9 rf rfd rfl rfg gut prr prd prb wal wad sil shu shd vnt drr drd drl
    d: [JC<R<S52>>; 103],
    x: Extra<R<S52>>,
}
impl Ld for S50 { fn ld(r: &mut Rd) -> Self { let _ = &r; S50 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S50: [Sym; 103] = [Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(161), Sym(162), Sym(163), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(165), Sym(164), Sym(198), Sym(158), Sym(200), Sym(201), Sym(169), Sym(168), Sym(202), Sym(199), Sym(160), Sym(206), Sym(205), Sym(203), Sym(204), Sym(209), Sym(210), Sym(211), Sym(208), Sym(207), Sym(255), Sym(167), Sym(166), Sym(212), Sym(215), Sym(214), Sym(213), Sym(217), Sym(216), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(230), Sym(227), Sym(229), Sym(231), Sym(232), Sym(159), Sym(228), Sym(226), Sym(225), Sym(233), Sym(234), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(241), Sym(239), Sym(240), Sym(238), Sym(242), Sym(236), Sym(237), Sym(235), Sym(244), Sym(243), Sym(245), Sym(171), Sym(170), Sym(246), Sym(249), Sym(248), Sym(247)];
#[inline] fn K_S50_(k: Sym) -> Option<usize> { match k.0 { 153 => Some(0), 154 => Some(1), 155 => Some(2), 156 => Some(3), 157 => Some(4), 161 => Some(5), 162 => Some(6), 163 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 165 => Some(13), 164 => Some(14), 198 => Some(15), 158 => Some(16), 200 => Some(17), 201 => Some(18), 169 => Some(19), 168 => Some(20), 202 => Some(21), 199 => Some(22), 160 => Some(23), 206 => Some(24), 205 => Some(25), 203 => Some(26), 204 => Some(27), 209 => Some(28), 210 => Some(29), 211 => Some(30), 208 => Some(31), 207 => Some(32), 255 => Some(33), 167 => Some(34), 166 => Some(35), 212 => Some(36), 215 => Some(37), 214 => Some(38), 213 => Some(39), 217 => Some(40), 216 => Some(41), 218 => Some(42), 219 => Some(43), 220 => Some(44), 221 => Some(45), 222 => Some(46), 223 => Some(47), 224 => Some(48), 230 => Some(49), 227 => Some(50), 229 => Some(51), 231 => Some(52), 232 => Some(53), 159 => Some(54), 228 => Some(55), 226 => Some(56), 225 => Some(57), 233 => Some(58), 234 => Some(59), 172 => Some(60), 173 => Some(61), 174 => Some(62), 175 => Some(63), 176 => Some(64), 177 => Some(65), 178 => Some(66), 179 => Some(67), 180 => Some(68), 181 => Some(69), 182 => Some(70), 183 => Some(71), 184 => Some(72), 185 => Some(73), 186 => Some(74), 187 => Some(75), 188 => Some(76), 189 => Some(77), 190 => Some(78), 191 => Some(79), 192 => Some(80), 193 => Some(81), 194 => Some(82), 195 => Some(83), 196 => Some(84), 197 => Some(85), 241 => Some(86), 239 => Some(87), 240 => Some(88), 238 => Some(89), 242 => Some(90), 236 => Some(91), 237 => Some(92), 235 => Some(93), 244 => Some(94), 243 => Some(95), 245 => Some(96), 171 => Some(97), 170 => Some(98), 246 => Some(99), 249 => Some(100), 248 => Some(101), 247 => Some(102), _ => None } }
impl S50 {
    fn dg(&self, k: Sym) -> R<S52> { match K_S50_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S52>) { match K_S50_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S51 {
    /// nul sk0 sk1 sk2 sk3 cl3 cl1 cl2 th1 th2 th3 th4 th5 ov2 ov1 b1 sea lh lhr bts bth cat cad cwn h1 h1r h2 h2r h3 h3r h3d h4 h4r hw van vag rw rf2 rf2d rf2l stk std slb sld pot ptd rm rmd rmf pl pll ptp cus cul lmp lmk pic pif chk hol cF1 cF2 cF3 cF4 cF5 cF6 cF7 cF8 cF9 cM1 cM2 cM3 cM4 cM5 cM6 cM7 cM8 cM9 cK1 cK2 cK3 cK5 cK6 cK7 cK8 cK9 rf rfd rfl rfg gut prr prd prb wal wad sil shu shd vnt drr drd drl
    d: [Cell<f64>; 103],
    x: Extra<f64>,
}
impl Ld for S51 { fn ld(r: &mut Rd) -> Self { let _ = &r; S51 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S51: [Sym; 103] = [Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(161), Sym(162), Sym(163), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(165), Sym(164), Sym(198), Sym(158), Sym(200), Sym(201), Sym(169), Sym(168), Sym(202), Sym(199), Sym(160), Sym(206), Sym(205), Sym(203), Sym(204), Sym(209), Sym(210), Sym(211), Sym(208), Sym(207), Sym(255), Sym(167), Sym(166), Sym(212), Sym(215), Sym(214), Sym(213), Sym(217), Sym(216), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(230), Sym(227), Sym(229), Sym(231), Sym(232), Sym(159), Sym(228), Sym(226), Sym(225), Sym(233), Sym(234), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(241), Sym(239), Sym(240), Sym(238), Sym(242), Sym(236), Sym(237), Sym(235), Sym(244), Sym(243), Sym(245), Sym(171), Sym(170), Sym(246), Sym(249), Sym(248), Sym(247)];
#[inline] fn K_S51_(k: Sym) -> Option<usize> { match k.0 { 153 => Some(0), 154 => Some(1), 155 => Some(2), 156 => Some(3), 157 => Some(4), 161 => Some(5), 162 => Some(6), 163 => Some(7), 250 => Some(8), 251 => Some(9), 252 => Some(10), 253 => Some(11), 254 => Some(12), 165 => Some(13), 164 => Some(14), 198 => Some(15), 158 => Some(16), 200 => Some(17), 201 => Some(18), 169 => Some(19), 168 => Some(20), 202 => Some(21), 199 => Some(22), 160 => Some(23), 206 => Some(24), 205 => Some(25), 203 => Some(26), 204 => Some(27), 209 => Some(28), 210 => Some(29), 211 => Some(30), 208 => Some(31), 207 => Some(32), 255 => Some(33), 167 => Some(34), 166 => Some(35), 212 => Some(36), 215 => Some(37), 214 => Some(38), 213 => Some(39), 217 => Some(40), 216 => Some(41), 218 => Some(42), 219 => Some(43), 220 => Some(44), 221 => Some(45), 222 => Some(46), 223 => Some(47), 224 => Some(48), 230 => Some(49), 227 => Some(50), 229 => Some(51), 231 => Some(52), 232 => Some(53), 159 => Some(54), 228 => Some(55), 226 => Some(56), 225 => Some(57), 233 => Some(58), 234 => Some(59), 172 => Some(60), 173 => Some(61), 174 => Some(62), 175 => Some(63), 176 => Some(64), 177 => Some(65), 178 => Some(66), 179 => Some(67), 180 => Some(68), 181 => Some(69), 182 => Some(70), 183 => Some(71), 184 => Some(72), 185 => Some(73), 186 => Some(74), 187 => Some(75), 188 => Some(76), 189 => Some(77), 190 => Some(78), 191 => Some(79), 192 => Some(80), 193 => Some(81), 194 => Some(82), 195 => Some(83), 196 => Some(84), 197 => Some(85), 241 => Some(86), 239 => Some(87), 240 => Some(88), 238 => Some(89), 242 => Some(90), 236 => Some(91), 237 => Some(92), 235 => Some(93), 244 => Some(94), 243 => Some(95), 245 => Some(96), 171 => Some(97), 170 => Some(98), 246 => Some(99), 249 => Some(100), 248 => Some(101), 247 => Some(102), _ => None } }
impl S51 {
    fn dg(&self, k: Sym) -> f64 { match K_S51_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S51_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S52 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<Sym>,
}
impl Ld for S52 { fn ld(r: &mut Rd) -> Self { let _ = &r; S52 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S53 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<R<S54>>>; 12],
    x: Extra<Arr<R<S54>>>,
}
impl Ld for S53 { fn ld(r: &mut Rd) -> Self { let _ = &r; S53 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S53: [Sym; 12] = [Sym(136), Sym(296), Sym(295), Sym(294), Sym(297), Sym(133), Sym(137), Sym(138), Sym(139), Sym(135), Sym(298), Sym(134)];
#[inline] fn K_S53_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 296 => Some(1), 295 => Some(2), 294 => Some(3), 297 => Some(4), 133 => Some(5), 137 => Some(6), 138 => Some(7), 139 => Some(8), 135 => Some(9), 298 => Some(10), 134 => Some(11), _ => None } }
impl S53 {
    fn dg(&self, k: Sym) -> Arr<R<S54>> { match K_S53_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S54>>) { match K_S53_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S54 {
    /// s g b k r c1 c2 c3 c4 c5
    d: [JC<Arr<f64>>; 10],
    x: Extra<Arr<f64>>,
    o_: JC<Arr<[f64; 3]>>,
}
impl Ld for S54 { fn ld(r: &mut Rd) -> Self { let _ = &r; S54 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), o_: Ld::ld(r) } } }
static K_S54: [Sym; 10] = [Sym(117), Sym(105), Sym(100), Sym(109), Sym(116), Sym(413), Sym(414), Sym(415), Sym(416), Sym(417)];
#[inline] fn K_S54_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 105 => Some(1), 100 => Some(2), 109 => Some(3), 116 => Some(4), 413 => Some(5), 414 => Some(6), 415 => Some(7), 416 => Some(8), 417 => Some(9), _ => None } }
impl S54 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S54_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S54_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    /// a b c d e f
    d: [Cell<[f64; 3]>; 6],
    x: Extra<[f64; 3]>,
}
impl Ld for S58 { fn ld(r: &mut Rd) -> Self { let _ = &r; S58 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S58: [Sym; 6] = [Sym(99), Sym(100), Sym(101), Sym(102), Sym(103), Sym(104)];
#[inline] fn K_S58_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), 101 => Some(2), 102 => Some(3), 103 => Some(4), 104 => Some(5), _ => None } }
impl S58 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S58_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S58_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S59 {
}
impl Ld for S59 { fn ld(r: &mut Rd) -> Self { let _ = &r; S59 {  } } }
pub struct S60 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S60 { fn ld(r: &mut Rd) -> Self { let _ = &r; S60 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_SC_5731: R<S53>,
    g_WET_5733: R<S47>,
    g_PAP_5735: R<S50>,
    g_pal_5737: R<S40>,
    g_DEP_5739: R<S51>,
    g_RBC_5740: Arr<[f64; 3]>,
    g_OV0_5741: [f64; 6],
    g_OVP_5742: Arr<Ta<f64>>,
    g_PZ_5758: R<S36>,
    g_CATS_5760: R<S48>,
    g_CLIM_5761: Cell<f64>,
    g_FDIR_5766: Cell<i64>,
    g_TFT_5767: Ta<f32>,
    g_G0Y_5773: Ta<i8>,
    g_WINS_5779: Arr<[f64; 4]>,
    g_DRY_5781: JC<Ta<u8>>,
    g_TOPY_5782: Ta<f32>,
    g_DO_5784: R<S35>,
    g_DRO_5785: Arr<Sym>,
    g_IDS_5786: Arr<Sym>,
    g_SPD_5787: R<S46>,
    g_TG_5788: Ta<f64>,
    g_LEGO_5797: [f64; 4],
    g_OVC_5800: NMap<Arr<[f64; 6]>>,
    g_CLOUDS_5801: Arr<R<S42>>,
    g_PIG_5807: R<S58>,
    g_PIH_5808: R<S58>,
    g_PII_5809: R<S58>,
    g_PGS_5810: Arr<Sym>,
    g_PGP_5811: Arr<Sym>,
    g_PGF_5812: Arr<Arr<Sym>>,
    g_OWP_5813: R<S58>,
    g_OWS_5814: Arr<Sym>,
    g_OWF_5815: Arr<Arr<Sym>>,
    g_EDGE__5819: JC<Arr<[f64; 2]>>,
    g_LGE_5820: Arr<[f64; 2]>,
    g_SKYM_5822: JC<Ta<u8>>,
    g_FGA_5823: Ta<f32>,
    g_FGF_5824: Ta<u8>,
    g_RMM_5825: JC<Ta<u8>>,
    g_RFM_5826: JC<Ta<u8>>,
    g_SNM_5827: JC<Ta<f32>>,
    g_CATM_5828: JC<Ta<u8>>,
    g_FGS_5829: Ta<f32>,
    g_LMX_5830: JC<Ta<f32>>,
    g_PER_5831: JC<Ta<u8>>,
    g_LITC_5832: JC<Ta<f32>>,
    g_WTM_5833: JC<Ta<u8>>,
    g_ICE_5834: [f64; 3],
    g_WHT_5836: Arr<f64>,
    g_STC_5837: [f64; 3],
    g_NSL_5838: [f64; 3],
    g_S_DAY_5839: Cell<f64>,
    g_SKYMASK_5849: Ta<u8>,
    g_W1C_5854: Arr<f64>,
    g_CWN_5855: Arr<[f64; 4]>,
    g_PCOLH_5858: JC<Arr<f64>>,
    g_SPT_5868: Arr<[f64; 4]>,
    g_ICX_5871: Arr<[f64; 2]>,
    g_LF1_5874: [f64; 3],
    g_LF2_5875: [f64; 3],
    g_LF3_5876: [f64; 3],
    g_LF4_5877: [f64; 3],
    g_def_5904: R<S19>,
    g_names_5905: Arr<Sym>,
    g_M_5907: R<S31>,
    g_D_5908: Ta<f32>,
    g_DN_5909: Ta<f32>,
    g_LUT_5913: Ta<f32>,
    g_RIM_5914: Ta<f32>,
    g_SNO_5915: Ta<f32>,
    g_EM_5916: Ta<u8>,
    g_NS_5917: Ta<u8>,
    g_NC_5918: Ta<u8>,
    g_GM_5920: Ta<u8>,
    g_gkey_5921: Cell<f64>,
    g_PK9_5922: Ta<f64>,
    g_PQ9_5923: Ta<f64>,
    g_pkS_5924: JC<R<S8>>,
    g_pkH_5925: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "rooftopcats";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_SC_5731: Ld::ld(r), g_WET_5733: Ld::ld(r), g_PAP_5735: Ld::ld(r), g_pal_5737: Ld::ld(r), g_DEP_5739: Ld::ld(r), g_RBC_5740: Ld::ld(r), g_OV0_5741: Ld::ld(r), g_OVP_5742: Ld::ld(r), g_PZ_5758: Ld::ld(r), g_CATS_5760: Ld::ld(r), g_CLIM_5761: Ld::ld(r), g_FDIR_5766: Ld::ld(r), g_TFT_5767: Ld::ld(r), g_G0Y_5773: Ld::ld(r), g_WINS_5779: Ld::ld(r), g_DRY_5781: Ld::ld(r), g_TOPY_5782: Ld::ld(r), g_DO_5784: Ld::ld(r), g_DRO_5785: Ld::ld(r), g_IDS_5786: Ld::ld(r), g_SPD_5787: Ld::ld(r), g_TG_5788: Ld::ld(r), g_LEGO_5797: Ld::ld(r), g_OVC_5800: Ld::ld(r), g_CLOUDS_5801: Ld::ld(r), g_PIG_5807: Ld::ld(r), g_PIH_5808: Ld::ld(r), g_PII_5809: Ld::ld(r), g_PGS_5810: Ld::ld(r), g_PGP_5811: Ld::ld(r), g_PGF_5812: Ld::ld(r), g_OWP_5813: Ld::ld(r), g_OWS_5814: Ld::ld(r), g_OWF_5815: Ld::ld(r), g_EDGE__5819: Ld::ld(r), g_LGE_5820: Ld::ld(r), g_SKYM_5822: Ld::ld(r), g_FGA_5823: Ld::ld(r), g_FGF_5824: Ld::ld(r), g_RMM_5825: Ld::ld(r), g_RFM_5826: Ld::ld(r), g_SNM_5827: Ld::ld(r), g_CATM_5828: Ld::ld(r), g_FGS_5829: Ld::ld(r), g_LMX_5830: Ld::ld(r), g_PER_5831: Ld::ld(r), g_LITC_5832: Ld::ld(r), g_WTM_5833: Ld::ld(r), g_ICE_5834: Ld::ld(r), g_WHT_5836: Ld::ld(r), g_STC_5837: Ld::ld(r), g_NSL_5838: Ld::ld(r), g_S_DAY_5839: Ld::ld(r), g_SKYMASK_5849: Ld::ld(r), g_W1C_5854: Ld::ld(r), g_CWN_5855: Ld::ld(r), g_PCOLH_5858: Ld::ld(r), g_SPT_5868: Ld::ld(r), g_ICX_5871: Ld::ld(r), g_LF1_5874: Ld::ld(r), g_LF2_5875: Ld::ld(r), g_LF3_5876: Ld::ld(r), g_LF4_5877: Ld::ld(r), g_def_5904: Ld::ld(r), g_names_5905: Ld::ld(r), g_M_5907: Ld::ld(r), g_D_5908: Ld::ld(r), g_DN_5909: Ld::ld(r), g_LUT_5913: Ld::ld(r), g_RIM_5914: Ld::ld(r), g_SNO_5915: Ld::ld(r), g_EM_5916: Ld::ld(r), g_NS_5917: Ld::ld(r), g_NC_5918: Ld::ld(r), g_GM_5920: Ld::ld(r), g_gkey_5921: Ld::ld(r), g_PK9_5922: Ld::ld(r), g_PQ9_5923: Ld::ld(r), g_pkS_5924: Ld::ld(r), g_pkH_5925: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1044(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8004: i64 = 0;
        let mut k_3_8005: i64 = 0;
        let mut k_4_8006: i64 = 0;
        let mut i_2_8007: i64 = 0;
        let mut i_3_8008: i64 = 0;
        let mut i_4_8009: i64 = 0;
        let mut p_2_8014: i64 = 0;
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
        i_2_8007 = 0;;
        'l2: while (i_2_8007 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8007 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8007 = i_2_8007 + 1;
        }
        i_3_8008 = 0;;
        'l3: while (i_3_8008 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8008 = i_3_8008 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8009 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8009 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8009 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8009; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8009, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8009, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8004 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8009; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8004) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8005 = (H_3761.geti(i_4_8009) - p_3765);;
                    k_4_8006 = (if (k_3_8005 < (-1)) { 0 } else { (if (k_3_8005 < 0) { 1 } else { (if (k_3_8005 == 0) { 2 } else { (if (k_3_8005 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8014 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8009; let t6 = self.f_sym_594((4096 + (((p_2_8014 * 5) + k_4_8006) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6858: Arr<f64> = <Arr<f64>>::u();
        c_2_6858 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6858.get(0));
        g_341 = self.f_lin_9(c_2_6858.get(1));
        b_342 = self.f_lin_9(c_2_6858.get(2));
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
        let mut l_2_6859: f64 = f64::NAN;
        let mut m_2_6860: f64 = f64::NAN;
        let mut s_2_6861: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6859 = ((l_347 * l_347) * l_347);;
        m_2_6860 = ((m_348 * m_348) * m_348);;
        s_2_6861 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6859) - (3.3077115913 * m_2_6860)) + (0.2309699292 * s_2_6861))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6859) + (2.6097574011 * m_2_6860)) - (0.3413193965 * s_2_6861))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6859) - (0.7034186147 * m_2_6860)) + (1.707614701 * s_2_6861))) as f64)]);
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

    fn f_zs_616(&self, x_4141: i64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_8188: i64 = 0;
        let mut y_2_8189: i64 = 0;
        x_2_8188 = x_4141;;
        y_2_8189 = y_4142;;
        if ((((x_2_8188 < 0) || (y_2_8189 < 0)) || (x_2_8188 >= 128)) || (y_2_8189 >= 64)) {
            return;
        }
        i_4144 = (((y_2_8189 * 136) + x_2_8188) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        x_2_8190 = x_4145;;
        y_2_8191 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616((x_2_8190 + i_4151), (y_2_8191 + j_4150), m_4149);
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
                self.f_zs_616(x_4188, y_4189, m_4186);
                y_4189 = y_4189 + 1;
            }
            x_4188 = x_4188 + 1;
        }
    }

    fn f_zr_617_1(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        x_2_8190 = x_4145;;
        y_2_8191 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616((x_2_8190 + i_4151), (y_2_8191 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zr_617_2(&self, x_4145: f64, y_4146: i64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        x_2_8190 = i64f(m::round(x_4145));;
        y_2_8191 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616((x_2_8190 + i_4151), (y_2_8191 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_GABLE_971(&self, x0_6295: i64, x1_6296: i64, yw_6297: i64, px__6298: i64, py__6299: i64, m_6300: f64, r_6301: f64) {
        let mut y_6302: i64 = 0;
        let mut x_6303: i64 = 0;
        let mut a_6304: i64 = 0;
        let mut b_6305: i64 = 0;
        let mut t_6306: f64 = f64::NAN;
        self.f_zr_617_1((x0_6295 + 1), yw_6297, ((x1_6296 - x0_6295) - 1), (64 - yw_6297), m_6300);
        y_6302 = py__6299;;
        'l1: while (y_6302 <= yw_6297) {
            t_6306 = ((((y_6302 - py__6299) as f64) + 0.4) / (((yw_6297 - py__6299) as f64) + 0.4));;
            a_6304 = i64f(m::round(((px__6298 as f64) + ((((x0_6295 - 1) - px__6298) as f64) * t_6306))));;
            b_6305 = i64f(m::round(((px__6298 as f64) + ((((x1_6296 + 1) - px__6298) as f64) * t_6306))));;
            x_6303 = a_6304;;
            'l2: while (x_6303 <= b_6305) {
                self.f_zs_616(x_6303, y_6302, (if ((x_6303 < (a_6304 + 2)) || (x_6303 > (b_6305 - 2))) { r_6301 } else { m_6300 }));
                x_6303 = x_6303 + 1;
            }
            y_6302 = y_6302 + 1;
        }
    }

    fn f_LEANR_972(&self, x0_6307: i64, x1_6308: i64, y0_6309: i64, y1_6310: i64, yb_6311: i64, r_6312: f64, d_6313: f64) {
        let mut x_6314: i64 = 0;
        let mut y_6315: i64 = 0;
        let mut t_6316: i64 = 0;
        x_6314 = x0_6307;;
        'l1: while (x_6314 <= x1_6308) {
            t_6316 = i64f(m::round(((y0_6309 as f64) + ((((y1_6310 - y0_6309) * (x_6314 - x0_6307)) as f64) / ((x1_6308 - x0_6307) as f64)))));;
            y_6315 = t_6316;;
            'l2: while (y_6315 < yb_6311) {
                self.f_zs_616(x_6314, y_6315, (if (((y_6315 - t_6316) % 3) == 2) { d_6313 } else { r_6312 }));
                y_6315 = y_6315 + 1;
            }
            x_6314 = x_6314 + 1;
        }
    }

    fn f_zr_617_3(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        x_2_8190 = i64f(m::round(x_4145));;
        y_2_8191 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616((x_2_8190 + i_4151), (y_2_8191 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_hsh_84_0(&self, n_792: f64) -> f64 {
        let mut n_2_7004: f64 = f64::NAN;
        n_2_7004 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7004 - (i64f(m::floor(n_2_7004)) as f64));
    }

    fn f_pI_615_0(&self, x_4139: i64, y_4140: i64) -> i64 {
        return (((y_4140 * 136) + x_4139) + 548);
    }

    fn f_BUILD_973(&self, M_6317: &R<S31>) {
        let l_g_G0Y_5773 = self.g_G0Y_5773.sl();
        let l_g_TOPY_5782 = self.g_TOPY_5782.sl();
        let mut x_6318: i64 = 0;
        let mut y_6319: i64 = 0;
        let mut i_6320: i64 = 0;
        let mut q_6321: i64 = 0;
        let mut a_6322: i64 = 0;
        let mut b_6323: i64 = 0;
        let mut t_6324: i64 = 0;
        let mut i_2_9130: i64 = 0;
        let mut i_3_9131: i64 = 0;
        let mut i_4_9132: i64 = 0;
        let mut i_5_9133: i64 = 0;
        let mut i_6_9134: i64 = 0;
        let mut y_2_9135: i64 = 0;
        let mut y_3_9136: i64 = 0;
        let mut y_4_9137: i64 = 0;
        let mut y_5_9138: i64 = 0;
        let mut y_6_9139: i64 = 0;
        let mut y_7_9140: i64 = 0;
        let mut y_8_9141: i64 = 0;
        let mut x_3_9143: i64 = 0;
        let mut x_4_9144: i64 = 0;
        let mut x_5_9145: i64 = 0;
        let mut x_6_9146: i64 = 0;
        let mut x_7_9147: i64 = 0;
        let mut q_3_9149: i64 = 0;
        let mut q_4_9150: i64 = 0;
        let mut q_5_9151: f64 = f64::NAN;
        let mut t_3_9153: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64.0, M_6317.d[4].get());
        self.f_zh_622(974, M_6317.d[45].get(), f64::NAN);
        self.f_zr_617_1(40, 43, 60, 12, M_6317.d[5].get());
        self.f_zr_617_1(80, 43, 9, 1, M_6317.d[46].get());
        self.f_zr_617_1(83, 35, 2, 8, M_6317.d[47].get());
        self.f_zr_617_1(83, 38, 2, 1, M_6317.d[48].get());
        self.f_zr_617_1(83, 41, 2, 1, M_6317.d[48].get());
        self.f_zr_617_1(83, 33, 2, 2, M_6317.d[16].get());
        self.f_zr_617_1(82, 32, 4, 1, M_6317.d[48].get());
        self.f_zr_617_1(89, 27, 4, 20, M_6317.d[49].get());
        self.f_zr_617_1(92, 27, 1, 20, M_6317.d[46].get());
        i_6320 = 0;;
        'l1: while (i_6320 < 8) {
            self.f_zr_617_1((91 - i64f(m::round(((i_6320 as f64) * 0.3)))), (19 + i_6320), (i64f(m::round(((i_6320 as f64) * 0.6))) + 1), 1, (if (i_6320 < 1) { M_6317.d[46].get() } else { M_6317.d[49].get() }));
            i_6320 = i_6320 + 1;
        }
        self.f_zr_617_1(99, 29, 4, 18, M_6317.d[49].get());
        self.f_zr_617_1(102, 29, 1, 18, M_6317.d[46].get());
        i_2_9130 = 0;;
        'l2: while (i_2_9130 < 7) {
            self.f_zr_617_1((101 - i64f(m::round(((i_2_9130 as f64) * 0.32)))), (22 + i_2_9130), (i64f(m::round(((i_2_9130 as f64) * 0.6))) + 1), 1, M_6317.d[49].get());
            i_2_9130 = i_2_9130 + 1;
        }
        self.f_zr_617_1(93, 34, 6, 13, M_6317.d[49].get());
        i_3_9131 = 0;;
        'l3: while (i_3_9131 < 4) {
            self.f_zr_617_2((96.0 - vg(&([1.0, 2.0, 3.0, 3.0]), i_3_9131)), (30 + i_3_9131), vg(&([2.0, 4.0, 6.0, 6.0]), i_3_9131), 1, M_6317.d[46].get());
            i_3_9131 = i_3_9131 + 1;
        }
        self.f_zr_617_1(95, 28, 2, 2, M_6317.d[49].get());
        self.f_zr_617_1(90, 30, 1, 3, M_6317.d[7].get());
        self.f_zr_617_1(100, 32, 1, 3, M_6317.d[7].get());
        self.f_zr_617_1(95, 37, 2, 2, M_6317.d[7].get());
        self.f_GABLE_971(48, 56, 45, 52, 40, M_6317.d[50].get(), M_6317.d[51].get());
        self.f_LEANR_972(66, 82, 47, 46, 50, M_6317.d[52].get(), M_6317.d[52].get());
        self.f_zr_617_1(67, 50, 15, 5, M_6317.d[53].get());
        self.f_LEANR_972(76, 90, 48, 47, 51, M_6317.d[54].get(), M_6317.d[54].get());
        self.f_zr_617_1(77, 51, 14, 5, M_6317.d[55].get());
        self.f_zr_617_1(80, 45, 2, 3, M_6317.d[55].get());
        self.f_GABLE_971(57, 69, 46, 62, 39, M_6317.d[56].get(), M_6317.d[57].get());
        self.f_zr_617_1(67, 41, 2, 5, M_6317.d[58].get());
        self.f_zr_617_1(62, 28, 1, 12, M_6317.d[14].get());
        self.f_zr_617_1(61, 37, 3, 1, M_6317.d[14].get());
        self.f_zr_617_1(61, 32, 3, 1, M_6317.d[13].get());
        self.f_LEANR_972(86, 100, 45, 44, 49, M_6317.d[57].get(), M_6317.d[58].get());
        self.f_zr_617_1(87, 49, 12, 15, M_6317.d[56].get());
        self.f_zr_617_1(87, 54, 12, 1, M_6317.d[57].get());
        self.f_zr_617_1(98, 47, 30, 17, M_6317.d[59].get());
        y_6319 = 47;;
        'l4: while (y_6319 < 57) {
            x_6318 = (98 - i64f(m::floor((((y_6319 - 47) as f64) / 4.0))));;
            'l5: while (x_6318 < 128) {
                q_6321 = ((y_6319 - 47) % 3);;
                self.f_zs_616(x_6318, y_6319, (if (y_6319 > 55) { M_6317.d[60].get() } else { (if (q_6321 == 2) { M_6317.d[61].get() } else { (if ((((x_6318 * 7) + (y_6319 * 5)) % 23) < 3) { M_6317.d[60].get() } else { M_6317.d[62].get() }) }) }));
                x_6318 = x_6318 + 1;
            }
            y_6319 = y_6319 + 1;
        }
        y_2_9135 = 34;;
        'l6: while (y_2_9135 < 50) {
            x_3_9143 = 112;;
            'l7: while (x_3_9143 < 126) {
                self.f_zs_616(x_3_9143, y_2_9135, (if (((y_2_9135 % 4) == 1) || (((x_3_9143 + ((i32i(y_2_9135) >> (2 & 31)) * 3)) % 6) == 0)) { M_6317.d[63].get() } else { M_6317.d[64].get() }));
                x_3_9143 = x_3_9143 + 1;
            }
            y_2_9135 = y_2_9135 + 1;
        }
        i_4_9132 = 0;;
        'l8: while (i_4_9132 < 4) {
            self.f_zr_617_1((112 - i_4_9132), ((34 + 3) - i_4_9132), 1, 1, M_6317.d[63].get());
            i_4_9132 = i_4_9132 + 1;
        }
        self.f_zr_617_1(105, 32, 23, 2, M_6317.d[65].get());
        self.f_zr_617_1(105, 31, 23, 1, M_6317.d[65].get());
        self.f_zr_617_1(106, 33, 22, 1, M_6317.d[66].get());
        self.f_zr_617_1(121, 23, 4, 8, M_6317.d[67].get());
        self.f_zr_617_1(124, 23, 1, 8, M_6317.d[68].get());
        self.f_zr_617_1(120, 23, 6, 2, M_6317.d[67].get());
        self.f_zr_617_1(125, 23, 1, 2, M_6317.d[68].get());
        self.f_zr_617_1(6, 27, 32, 26, M_6317.d[69].get());
        self.f_zr_617_1(6, 27, 32, 2, M_6317.d[70].get());
        self.f_zr_617_1(6, 49, 32, 4, M_6317.d[71].get());
        self.f_zr_617_1(6, 27, 1, 24, M_6317.d[70].get());
        self.f_zr_617_1(28, 34, 7, 6, M_6317.d[72].get());
        self.f_zr_617_1(29, 35, 5, 4, M_6317.d[73].get());
        self.f_zr_617_1(29, 38, 5, 1, M_6317.d[74].get());
        self.f_zr_617_1(21, 27, 1, 3, M_6317.d[75].get());
        self.f_zr_617_1(20, 30, 3, 1, M_6317.d[76].get());
        self.f_zr_617_1(19, 31, 5, 1, M_6317.d[76].get());
        self.f_zr_617_1(20, 32, 3, 1, M_6317.d[6].get());
        self.f_zr_617_1(8, 45, 5, 1, M_6317.d[76].get());
        self.f_zr_617_1(9, 46, 3, 4, M_6317.d[76].get());
        (Arr::<[f64; 3]>::of(vec![[10.0, 36.0, 9.0], [8.0, 39.0, 5.0], [12.0, 38.0, 6.0], [7.0, 41.0, 2.0], [13.0, 41.0, 2.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut l_6326: [f64; 3] = b0_; let mut i_6327: i64 = b1_;         self.f_zr_617_3(l_6326[0], l_6326[1], 1, l_6326[2], (if ((i_6327 % 2) != 0) { M_6317.d[74].get() } else { M_6317.d[77].get() }));
 });
        self.f_zr_617_1(9, 38, 1, 3, M_6317.d[74].get());
        self.f_zr_617_1(11, 40, 1, 3, M_6317.d[77].get());
        self.f_zr_617_1(17, 48, 13, 2, M_6317.d[78].get());
        self.f_zr_617_1(18, 47, 11, 1, M_6317.d[79].get());
        self.f_zr_617_1(18, 50, 11, 1, M_6317.d[78].get());
        self.f_zr_617_1(42, 28, 4, 25, M_6317.d[80].get());
        y_3_9136 = 38;;
        'l9: while (y_3_9136 < 53) {
            self.f_zr_617_1((43 - (if (y_3_9136 < 40) { 0 } else { 1 })), y_3_9136, (if (y_3_9136 < 39) { 2 } else { 4 }), 1, M_6317.d[81].get());
            y_3_9136 = y_3_9136 + 1;
        }
        i_5_9133 = 0;;
        'l10: while (i_5_9133 < 6) {
            self.f_zs_616((46 + i_5_9133), (38 - i_5_9133), M_6317.d[82].get());
            i_5_9133 = i_5_9133 + 1;
        }
        x_4_9144 = 41;;
        'l11: while (x_4_9144 < 57) {
            t_6324 = i64f(m::round((28.0 + (((x_4_9144 - 41) as f64) * 0.27))));;
            self.f_zs_616(x_4_9144, t_6324, M_6317.d[83].get());
            self.f_zs_616(x_4_9144, (t_6324 + 1), (if ((x_4_9144 % 4) == 1) { M_6317.d[84].get() } else { M_6317.d[83].get() }));
            self.f_zs_616(x_4_9144, (t_6324 + 2), M_6317.d[84].get());
            x_4_9144 = x_4_9144 + 1;
        }
        x_5_9145 = 0;;
        'l12: while (x_5_9145 < 90) {
            y_4_9137 = l_g_G0Y_5773.geti(x_5_9145);;
            'l13: while (y_4_9137 < 64) {
                'c13: {
                    if (x_5_9145 > (87 + i64f(m::floor((((y_4_9137 - 50) as f64) / 6.0))))) {
                        break 'c13;
                    }
                    q_3_9149 = (y_4_9137 - l_g_G0Y_5773.geti(x_5_9145));;
                    self.f_zs_616(x_5_9145, y_4_9137, (if (q_3_9149 == 0) { M_6317.d[85].get() } else { (if (((q_3_9149 % 4) == 3) || (((x_5_9145 + ((i32i(i64f(m::floor(((q_3_9149 as f64) / 4.0)))) & i32i(1)) * 4)) % 8) == 0)) { M_6317.d[86].get() } else { (if (self.f_hsh_84_0((((i64f(m::floor((((x_5_9145 + ((i32i(i64f(m::floor(((q_3_9149 as f64) / 4.0)))) & i32i(1)) * 4)) as f64) / 8.0))) as f64) * 3.1) + ((i64f(m::floor(((q_3_9149 as f64) / 4.0))) as f64) * 7.7))) > 0.8) { M_6317.d[87].get() } else { M_6317.d[88].get() }) }) }));
                }
                y_4_9137 = y_4_9137 + 1;
            }
            x_5_9145 = x_5_9145 + 1;
        }
        self.f_zr_617_1(0, 62, 89, 1, M_6317.d[89].get());
        y_5_9138 = 13;;
        'l14: while (y_5_9138 < 54) {
            x_6_9146 = 1;;
            'l15: while (x_6_9146 < 43) {
                'c15: {
                    if ((((x_6_9146 > 5) && (x_6_9146 < 38)) && (y_5_9138 > 27)) && (y_5_9138 < 50)) {
                        break 'c15;
                    }
                    if ((y_5_9138 < 27) && (((x_6_9146 - 21).abs() as f64) > (((y_5_9138 - 11) as f64) * 1.36))) {
                        break 'c15;
                    }
                    self.f_zs_616(x_6_9146, y_5_9138, (if ((x_6_9146 > 41) || (y_5_9138 == 27)) { M_6317.d[90].get() } else { M_6317.d[91].get() }));
                }
                x_6_9146 = x_6_9146 + 1;
            }
            y_5_9138 = y_5_9138 + 1;
        }
        self.f_zr_617_1(5, 27, 34, 1, M_6317.d[92].get());
        self.f_zr_617_1(4, 50, 36, 2, M_6317.d[92].get());
        self.f_zr_617_1(5, 28, 1, 22, M_6317.d[92].get());
        self.f_zr_617_1(38, 28, 1, 22, M_6317.d[92].get());
        self.f_zr_617_1(20, 18, 3, 1, M_6317.d[93].get());
        self.f_zr_617_1(19, 19, 5, 3, M_6317.d[93].get());
        self.f_zr_617_1(20, 22, 3, 1, M_6317.d[93].get());
        i_6_9134 = 0;;
        'l16: while (i_6_9134 < 27) {
            a_6322 = (21 - i_6_9134);;
            b_6323 = (21 + i_6_9134);;
            t_3_9153 = i64f(m::round((10.0 + ((i_6_9134 as f64) * 0.7))));;
            q_4_9150 = i64f(m::round((10.0 + ((i_6_9134 as f64) * 0.66))));;
            y_6_9139 = 0;;
            'l17: while (y_6_9139 < 4) {
                self.f_zs_616(a_6322, (t_3_9153 + y_6_9139), (if (y_6_9139 == 0) { M_6317.d[94].get() } else { (if (y_6_9139 == 3) { M_6317.d[95].get() } else { M_6317.d[96].get() }) }));
                if (i_6_9134 < 25) {
                    self.f_zs_616(b_6323, (q_4_9150 + y_6_9139), (if (y_6_9139 == 3) { M_6317.d[95].get() } else { (if (((i_6_9134 % 5) == 4) && (y_6_9139 > 0)) { M_6317.d[95].get() } else { M_6317.d[96].get() }) }));
                }
                y_6_9139 = y_6_9139 + 1;
            }
            i_6_9134 = i_6_9134 + 1;
        }
        if !self.g_DRY_5781.get().some() {
            self.g_DRY_5781.set(Ta::<u8>::new(((128 * 64) as f64)));;
            x_7_9147 = 0;;
            'l18: while (x_7_9147 < 128) {
                y_7_9140 = 0;;
                'l19: while (y_7_9140 < 63) {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_7_9147, y_7_9140))) > 2.95) {
                        break 'l19;
                    }
                    y_7_9140 = y_7_9140 + 1;
                }
                l_g_TOPY_5782.seti(x_7_9147, (if (y_7_9140 > 61) { 60 } else { y_7_9140 }));;
                y_8_9141 = 0;;
                'l20: while (y_8_9141 < 64) {
                    q_5_9151 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_7_9147, y_8_9141)));;
                    if (((((q_5_9151 >= 3.15) && (q_5_9151 < 3.32)) && (x_7_9147 < 40)) || (((((x_7_9147 > 41) && (x_7_9147 < 55)) && (y_8_9141 > 32)) && (y_8_9141 < 52)) && (q_5_9151 < 4.0))) || (((x_7_9147 > 107) && (y_8_9141 > 33)) && (y_8_9141 < 47))) {
                        self.g_DRY_5781.r().seti(((y_8_9141 * 128) + x_7_9147), 1);;
                    }
                    y_8_9141 = y_8_9141 + 1;
                }
                x_7_9147 = x_7_9147 + 1;
            }
        }
    }

    fn f_anon_925(&self, S_5995: &R<S8>) {
        S_5995.rn_.set(Arr::<R<S22>>::of(vec![]));;
    }

    fn f_anon_926(&self, S_5995: &R<S8>) {
        S_5995.fk2_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_anon_927(&self, S_5995: &R<S8>) {
        S_5995.hs_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_928(&self, S_5995: &R<S8>) {
        S_5995.sp2_.set(Arr::<R<S25>>::of(vec![]));;
    }

    fn f_anon_929(&self, S_5995: &R<S8>) {
        S_5995.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_930(&self, S_5995: &R<S8>) {
        S_5995.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_931(&self, S_5995: &R<S8>) {
        S_5995.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_932(&self, S_5995: &R<S8>) {
        S_5995.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_933(&self, S_5995: &R<S8>) {
        S_5995.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_934(&self, S_5995: &R<S8>) {
        S_5995.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_935(&self, S_5995: &R<S8>) {
        S_5995.lf2_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_936(&self, S_5995: &R<S8>) {
        S_5995.wl_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_937(&self, S_5995: &R<S8>) {
        S_5995.prt_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_anon_938(&self, S_5995: &R<S8>) {
        S_5995.pg_.set(Arr::<R<S27>>::of(vec![]));;
    }

    fn f_LAMPT_1019_0(&self, w_6614: f64, h_6615: i64) -> f64 {
        return (if (h_6615 != 0) { 1.0 } else { (Arr::<f64>::of(vec![0.12, 0.45, 0.85, 0.55, 1.0, 0.1, 0.12, 0.7, 1.0, 0.35, 0.75, 0.3])).getf(w_6614) });
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_SCRIPT_979(&self, S_6336: &R<S8>, id_6337: Sym) -> Arr<R<S33>> {
        return ((self.g_DO_5784.dg(self.g_WXN_4055.getf(S_6336.wi_.get()))).dg(id_6337)).getf(S_6336.H_.get());
    }

    fn f_POOL_978(&self, S_6335: &R<S8>) -> f64 {
        return (76.5 + (6.5 * m::sin((((S_6335.T_.get() * 6.283185307179586) / 30.0) + 0.6))));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_GROUND_970(&self, sf_6293: f64, x_6294: f64) -> i64 {
        let l_g_G0Y_5773 = self.g_G0Y_5773.sl();
        return (if (sf_6293 == 0.0) { l_g_G0Y_5773.geti(self.f_clamp_2_1(i64f(m::round(x_6294)), 0, 127)) } else { (if (sf_6293 == 1.0) { 47 } else { 31 }) });
    }

    fn f_CASTIN_980(&self, S_6338: &R<S8>) {
        S_6338.A_.set(R::new(S28 { d: [JC::new(<R<S32>>::u()), JC::new(<R<S32>>::u())], x: Default::default() }));;
        self.g_IDS_5786.clone().for_each(|b0_: Sym, b1_: i64| { let mut id_6339: Sym = b0_; let mut n_6340: i64 = b1_;         let mut L_6341: Arr<R<S33>> = <Arr<R<S33>>>::u();
        let mut g_6342: R<S33> = <R<S33>>::u();
        let mut q_6343: R<S33> = <R<S33>>::u();
        let mut x_6344: f64 = f64::NAN;
        let mut i_6345: i64 = 0;
        let mut a_6346: R<S32> = <R<S32>>::u();
        L_6341 = self.f_SCRIPT_979(&S_6338, id_6339);
        g_6342 = L_6341.get(0);
        q_6343 = L_6341.get(1);
        x_6344 = (if (g_6342.k_.get() == 2.0) { self.f_clamp_2_0((self.f_POOL_978(&S_6338) + g_6342.x_.get()), 70, 83) } else { g_6342.x_.get() });
        a_6346 = R::new(S32 { sf_: Cell::new(g_6342.sf_.get()), md_: Cell::new(0.0), ls_: Cell::new(g_6342.sf_.get()), x_: Cell::new((x_6344 + 1e-7)), pose_: Cell::new(q_6343.p_.get()), y_: Cell::new(((self.f_GROUND_970(g_6342.sf_.get(), x_6344) as f64) + 1e-7)), fs_: Cell::new((q_6343.f_.get() * (1.0 - 1e-7))), hf_: Cell::new(q_6343.f_.get()), st_: Cell::new(1.0), t_: Cell::new((((n_6340 as f64) * 1.7) + 1e-7)), ph_: Cell::new((((n_6340 as f64) * 0.3) + 1e-7)), u_: Cell::new(1e-7), x0_: Cell::new((x_6344 + 1e-7)), y0_: Cell::new(1e-7), x1_: Cell::new((x_6344 + 1e-7)), y1_: Cell::new(1e-7), L_: JC::new(L_6341.clone()), P_: JC::new(Ta::<f64>::new(28.0)), lid_: Cell::new(1e-7), bl_: Cell::new(((2.3 + ((n_6340 as f64) * 1.9)) + 1e-7)), ear_: Cell::new(1e-7), hv_: Cell::new(0.0), tw_: Cell::new(1e-7), tk_: Cell::new(((3.0 + ((n_6340 as f64) * 2.1)) + 1e-7)), v_: Cell::new(1e-7), tx_: Cell::new((x_6344 + 1e-7)), wh_: Cell::new(g_6342.sf_.get()), pr_: Cell::new((x_6344 + 1e-7)), pf_: Cell::new(1e-7), dv_: Cell::new(0.0), df_: Cell::new(1.0), dw_: Cell::new(1e-7) });
        i_6345 = 0;;
        'l1: while (i_6345 < 28) {
            a_6346.P_.r().set(i_6345, ((self.g_PZ_5758.dg(q_6343.p_.get())).get(i_6345) + 1e-7));;
            i_6345 = i_6345 + 1;
        }
        S_6338.A_.r().ds(id_6339, a_6346.clone());;
 });
    }

    fn f_anon_924(&self, S_5995: &R<S8>, M_5996: &R<S31>) {
        let mut k_5997: R<S12> = <R<S12>>::u();
        let mut h_5998: i64 = 0;
        let mut w_5999: f64 = f64::NAN;
        let mut i_6000: i64 = 0;
        let mut r_6001: f64 = f64::NAN;
        let mut i_2_9044: i64 = 0;
        let mut i_3_9045: i64 = 0;
        let mut i_4_9046: i64 = 0;
        let mut i_5_9047: i64 = 0;
        let mut i_6_9048: i64 = 0;
        let mut i_7_9049: i64 = 0;
        let mut i_8_9050: i64 = 0;
        let mut r_3_9052: RngF = <RngF>::u();
        k_5997 = S_5995.k0_.get();
        h_5998 = (if (k_5997.el_.get() < (-0.08)) { 2 } else { (if (k_5997.el_.get() < 0.42) { 1 } else { 0 }) });
        w_5999 = S_5995.wi_.get();
        S_5995.H_.set((h_5998 as f64));;
        S_5995.bg_.set(1000000000.0);;
        self.f_anon_925(&S_5995); self.f_anon_926(&S_5995); self.f_anon_927(&S_5995); self.f_anon_928(&S_5995); self.f_anon_929(&S_5995); self.f_anon_930(&S_5995); self.f_anon_931(&S_5995); self.f_anon_932(&S_5995); self.f_anon_933(&S_5995); self.f_anon_934(&S_5995); self.f_anon_935(&S_5995); self.f_anon_936(&S_5995); self.f_anon_937(&S_5995); self.f_anon_938(&S_5995);
        i_6000 = 0;;
        'l1: while (i_6000 < 12) {
            r_6001 = (if ((i_6000 as f64) == w_5999) { (1.0 - 1e-7) } else { 1e-7 });;
            let _ = S_5995.Ld_.r().push(r_6001);
            let _ = S_5995.Gd_.r().push(r_6001);
            let _ = S_5995.P_.r().push(r_6001);
            let _ = S_5995.G_.r().push(r_6001);
            i_6000 = i_6000 + 1;
        }
        S_5995.wd_.set(1e-7);;
        S_5995.fsh_.set(1e-7);;
        S_5995.sno_.set(1e-7);;
        S_5995.rbt_.set((-1.0 - 1e-7));;
        S_5995.rbv_.set(1e-7);;
        S_5995.wet_.set(false);;
        S_5995.dsc_.set(Arr::<f64>::of(vec![(74.0 + 1e-7), (24.0 + 1e-7), (1.0 - 1e-7), (70.0 + 1e-7), (1.0 - 1e-7)]));;
        {  let t0 = {  let t1 = {  let t2 = 1e-7; S_5995.hlf_.set(t2); t2 }; S_5995.snf_.set(t1); t1 }; S_5995.rnf_.set(t0); };
        S_5995.gst_.set(1e-7);;
        S_5995.sht_.set((((if (w_5999 == 4.0) { 1 } else { 0 }) as f64) + 1e-7));;
        S_5995.va_.set(1e-7);;
        {  let t3 = (self.f_LAMPT_1019_0(w_5999, h_5998) + 1e-7); S_5995.lamp_.set(t3); };
        i_2_9044 = 0;;
        'l2: while (i_2_9044 < 11) {
            let _ = S_5995.wl_.get().push((((if (h_5998 != 0) { 1 } else { (if ((self.f_LAMPT_1019_0(w_5999, 0) > 0.6) && ((i_2_9044 % 3) != 0)) { 1 } else { 0 }) }) as f64) + 1e-7));
            i_2_9044 = i_2_9044 + 1;
        }
        i_3_9045 = 0;;
        'l3: while (i_3_9045 < 3) {
            let _ = S_5995.pg_.r().push(R::new(S27 { st_: Cell::new(((if ((w_5999 == 1.0) && (h_5998 < 2)) { 2 } else { 0 }) as f64)), t_: Cell::new((1e-7 + ((i_3_9045 as f64) * 0.7))), u_: Cell::new(1e-7), n_: Cell::new((i_3_9045 as f64)), w_: Cell::new((6.0 + ((i_3_9045 as f64) * 0.6))), s_: Cell::new((15.0 + ((i_3_9045 as f64) * 0.35))), fx_: Cell::new(vg(&([132.0, 60.0, 134.0]), i_3_9045)), fy_: Cell::new(vg(&([6.0, -9.0, 20.0]), i_3_9045)), ox_: Cell::new(vg(&([52.0, 66.0, 138.0]), i_3_9045)), oy_: Cell::new(vg(&([-9.0, -12.0, -6.0]), i_3_9045)) }));
            i_3_9045 = i_3_9045 + 1;
        }
        S_5995.owl_.set(R::new(S27 { st_: Cell::new(0.0), t_: Cell::new((9.0 + 1e-7)), u_: Cell::new(1e-7), n_: Cell::new(0.0), w_: Cell::new(12.0), s_: Cell::new(16.0), fx_: Cell::new(88.0), fy_: Cell::new(-14.0), ox_: Cell::new(140.0), oy_: Cell::new(2.0) }));;
        i_4_9046 = 0;;
        'l4: while (i_4_9046 < 110) {
            let _ = S_5995.rn_.get().push({ let t4: f64 = self.f_rR_135_0((-20), 130); let t5: f64 = self.f_rR_135_0((-6), 64); let t6: bool = false; let t7: f64 = ((i_4_9046 % 3) as f64); let t8: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S22 { x_: Cell::new(t4), y_: Cell::new(t5), on_: Cell::new(t6), d_: Cell::new(t7), s_: Cell::new(t8) }) });
            i_4_9046 = i_4_9046 + 1;
        }
        i_5_9047 = 0;;
        'l5: while (i_5_9047 < 64) {
            let _ = S_5995.fk2_.get().push({ let t9: f64 = self.f_rR_135_0((-6), 130); let t10: f64 = self.f_rR_135_0((-4), 56); let t11: bool = ((w_5999 == 3.0) || ((w_5999 == 10.0) && ((i_5_9047 % 3) == 0))); let t12: f64 = self.f_rU_134(); let t13: f64 = self.f_rR_135_0(0, 6); R::new(S23 { x_: Cell::new(t9), y_: Cell::new(t10), on_: Cell::new(t11), d_: Cell::new(t12), ph_: Cell::new(t13) }) });
            i_5_9047 = i_5_9047 + 1;
        }
        i_6_9048 = 0;;
        'l6: while (i_6_9048 < 26) {
            let _ = S_5995.hs_.get().push({ let t14: f64 = self.f_rR_135_0(2, 126); let t15: f64 = self.f_rR_135_0((-60), 30); let t16: f64 = 74.001; let t17: f64 = 1.001; let t18: f64 = 0.0; let t19: bool = (w_5999 == 9.0); let t20: f64 = 1e-7; R::new(S24 { x_: Cell::new(t14), y_: Cell::new(t15), v_: Cell::new(t16), vx_: Cell::new(t17), b_: Cell::new(t18), on_: Cell::new(t19), w_: Cell::new(t20) }) });
            i_6_9048 = i_6_9048 + 1;
        }
        r_3_9052 = RngF::of(23.0);;
        i_7_9049 = 0;;
        'l7: while (i_7_9049 < 110) {
            let _ = S_5995.hp_.get().push([(i64f(m::floor((r_3_9052.clone().next() * 126.0))) as f64), r_3_9052.clone().next(), r_3_9052.clone().next()]);
            i_7_9049 = i_7_9049 + 1;
        }
        if (w_5999 == 3.0) {
            i_8_9050 = 0;;
            'l8: while (i_8_9050 < 8) {
                let _ = S_5995.prt_.r().push(Arr::<f64>::of(vec![(57.0 + ((i_8_9050 as f64) * 3.2)), 51.0, (0.3 + ((i_8_9050 as f64) * 0.06))]));
                i_8_9050 = i_8_9050 + 1;
            }
        }
        self.f_CASTIN_980(&S_5995);
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_n3_629(&self, a_4233: &Arr<f64>, w_4234: [f64; 3]) -> f64 {
        return (((a_4233.get(0) * w_4234[0]) + (a_4233.get(1) * w_4234[1])) + (a_4233.get(2) * w_4234[2]));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6854: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6855: Arr<f64> = <Arr<f64>>::u();
        a_2_6854 = self.f_C_1(&a_324);;
        b_2_6855 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6854.get(0) + ((b_2_6855.get(0) - a_2_6854.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6854.get(1) + ((b_2_6855.get(1) - a_2_6854.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6854.get(2) + ((b_2_6855.get(2) - a_2_6854.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S37>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S38> = <R<S38>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_8239: i64 = 0;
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
        j_3_8239 = 0;;
        'l3: while (j_3_8239 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_8239; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_8239 = j_3_8239 + 1;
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

    fn f_palOf_639(&self, pal_4290: &R<S40>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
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
        let mut c_2_6856: Arr<f64> = <Arr<f64>>::u();
        c_2_6856 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6856.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6856.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6856.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_bankRow_632(&self, e_4252: i64, off_4253: f64, base_4254: f64, dir_4255: i64, m_4256: f64) {
        let mut x_4257: i64 = 0;
        let mut y_4258: i64 = 0;
        let mut h_4259: f64 = f64::NAN;
        let mut i_4260: i64 = 0;
        let mut d_4261: f64 = f64::NAN;
        let mut y_2_8229: i64 = 0;
        let mut i_3_8232: i64 = 0;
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
                y_2_8229 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_8229 >= 0) {
                    i_3_8232 = self.f_pI_615_0(x_4257, y_2_8229);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_8232))) {
                        self.g_B_4029.r().set(i_3_8232, m_4256);;
                    }
                    y_2_8229 = y_2_8229 - 1;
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
        let mut i_2_8196: i64 = 0;
        let mut i_3_8197: i64 = 0;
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
            i_2_8196 = 0;;
            'l3: while (i_2_8196 < n_4166) {
                a_4169 = p_4161.get(i_2_8196);;
                b_4170 = p_4161.getf((((i_2_8196 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_8196 = i_2_8196 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_8197 = 0;;
            'l4: while ((i_3_8197 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_8197) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_8197 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_8197 = (i_3_8197 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_bolt_634(&self, x_4269: f64, y_4270: f64, m_4271: f64, z_4272: i64) {
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_4269 + 2.0), y_4270], [(x_4269 + 9.0), y_4270], [(x_4269 + 5.0), (y_4270 + 11.0)], [(x_4269 + 10.0), (y_4270 + 11.0)], [(x_4269 - 3.0), (y_4270 + 31.0)], [(x_4269 + 1.0), (y_4270 + 17.0)], [(x_4269 - 4.0), (y_4270 + 17.0)]]), m_4271);
    }

    fn f_bank_633(&self, k_4262: &R<S12>, S_4263: &R<S8>, M_4264: &R<S31>, def_4265: &R<S19>) {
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
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[107].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[108].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150_0(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[109].get(), 1);
        }
    }

    fn f_hour_944(&self, S_6016: &R<S8>, w3_6017: [f64; 3]) -> i64 {
        let mut h_6018: f64 = f64::NAN;
        h_6018 = S_6016.H_.get();
        return i64f({  let t0 = ((if (w3_6017[2] > (if (h_6018 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_6017[0] > (if (h_6018 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_6016.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_ap_943_0(&self, v_6013: f64, t_6014: i64, d_6015: f64) -> f64 {
        return (if (v_6013 < (t_6014 as f64)) { m::min((t_6014 as f64), (v_6013 + d_6015)) } else { m::max((t_6014 as f64), (v_6013 - d_6015)) });
    }

    fn f_torn_737(&self, x_4865: f64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: f64 = f64::NAN;
        i_4866 = i64f(m::floor(x_4865));
        f_4867 = (x_4865 - (i_4866 as f64));
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * (1.0 - f_4867)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * f_4867));
    }

    fn f_SKYB_989(&self, S_6405: &R<S8>, M_6406: &R<S31>) {
        let mut x_6407: i64 = 0;
        let mut y_6408: i64 = 0;
        let mut T_6409: f64 = f64::NAN;
        let mut i_6410: i64 = 0;
        let mut a_6411: i64 = 0;
        let mut b_6412: i64 = 0;
        let mut c_6413: i64 = 0;
        let mut s3_6414: f64 = f64::NAN;
        let mut m0_6415: f64 = f64::NAN;
        let mut m1_6416: f64 = f64::NAN;
        let mut m2_6417: f64 = f64::NAN;
        if (((((S_6405.W_.r().get(0) + S_6405.W_.r().get(5)) + S_6405.W_.r().get(6)) + S_6405.W_.r().get(7)) + S_6405.W_.r().get(11)) < 0.01) {
            return;
        }
        T_6409 = S_6405.T_.get();
        s3_6414 = M_6406.d[4].get();
        m0_6415 = M_6406.d[1].get();
        m1_6416 = M_6406.d[2].get();
        m2_6417 = M_6406.d[3].get();
        x_6407 = 0;;
        'l1: while (x_6407 < 128) {
            a_6411 = i64f(m::round(((9.0 + (2.6 * m::sin((((x_6407 as f64) * 0.034) + (T_6409 * 0.05))))) + (0.8 * self.f_torn_737((((x_6407 as f64) * 0.16) + (T_6409 * 0.25)))))));;
            b_6412 = i64f(m::round((((20.0 + ((x_6407 as f64) * 0.02)) + (2.4 * m::sin(((((x_6407 as f64) * 0.041) - (T_6409 * 0.04)) + 2.0)))) + (0.8 * self.f_torn_737(((((x_6407 as f64) * 0.19) + 60.0) - (T_6409 * 0.2)))))));;
            c_6413 = i64f(m::round(((31.0 + (1.8 * m::sin(((((x_6407 as f64) * 0.05) + (T_6409 * 0.03)) + 4.0)))) + (0.7 * self.f_torn_737((((x_6407 as f64) * 0.22) + 120.0))))));;
            y_6408 = a_6411;;
            'l2: while (y_6408 < 47) {
                i_6410 = self.f_pI_615_0(x_6407, y_6408);;
                if ((self.g_B_4029.r().geti(i_6410) as f64) == s3_6414) {
                    self.g_B_4029.r().set(i_6410, (if (y_6408 < b_6412) { m2_6417 } else { (if (y_6408 < c_6413) { m1_6416 } else { m0_6415 }) }));;
                }
                y_6408 = y_6408 + 1;
            }
            x_6407 = x_6407 + 1;
        }
    }

    fn f_TEAR_951(&self, x0_6041: f64, by_6042: f64, L_6043: &Arr<[f64; 2]>, sd_6044: i64, m_6045: f64, g_6046: i64) {
        let mut i_6047: i64 = 0;
        let mut j_6048: i64 = 0;
        let mut x_6049: i64 = 0;
        let mut h_6050: f64 = f64::NAN;
        let mut t_6051: f64 = f64::NAN;
        let mut b_6052: f64 = f64::NAN;
        let mut t_2_9057: i64 = 0;
        x_6049 = 0;
        h_6050 = 0.0;
        i_6047 = 0;;
        'l1: while (i_6047 < L_6043.len()) {
            j_6048 = 0;;
            'l2: while ((j_6048 as f64) < L_6043.at(i_6047)[0]) {
                t_6051 = L_6043.at(i_6047)[1];;
                h_6050 = (if (x_6049 != 0) { (h_6050 + self.f_clamp_2_0((t_6051 - h_6050), (-g_6046), g_6046)) } else { t_6051 });;
                b_6052 = (by_6042 - (i64f(m::floor((self.f_hsh_84_0((((i64f(m::floor(((x_6049 as f64) / 4.0))) as f64) * 5.1) + (sd_6044 as f64))) * 1.8))) as f64));;
                t_2_9057 = i64f(m::round((h_6050 + ((if (self.f_hsh_84_0((((i64f(m::floor(((x_6049 as f64) / 2.0))) as f64) * 3.7) + (sd_6044 as f64))) > 0.6) { 1 } else { 0 }) as f64))));;
                if (t_2_9057 > 0) {
                    self.f_zr_617_3((x0_6041 + (x_6049 as f64)), (by_6042 - (t_2_9057 as f64)), 1, m::max(1.0, ((b_6052 - by_6042) + (t_2_9057 as f64))), m_6045);
                }
                j_6048 = j_6048 + 1; x_6049 = x_6049 + 1;
            }
            i_6047 = i_6047 + 1;
        }
    }

    fn f_OVER_952(&self, S_6053: &R<S8>, T_6054: f64, M_6055: &R<S31>) {
        let mut l_6056: i64 = 0;
        let mut i_6057: i64 = 0;
        let mut j_6058: i64 = 0;
        let mut w_6059: [f64; 6] = <[f64; 6]>::u();
        let mut a_6060: Ta<f64> = <Ta<f64>>::u();
        let mut x_6061: i64 = 0;
        let mut y_6062: i64 = 0;
        let mut b_6063: i64 = 0;
        let mut v_6064: f64 = f64::NAN;
        let mut m_6065: f64 = f64::NAN;
        let mut d_6066: f64 = f64::NAN;
        let mut u_6067: f64 = f64::NAN;
        let mut hi_6068: f64 = f64::NAN;
        let mut j_2_9061: i64 = 0;
        let mut j_3_9062: i64 = 0;
        let mut i_2_9064: i64 = 0;
        let mut u_2_9072: f64 = f64::NAN;
        l_6056 = 0;;
        'l1: while (l_6056 < 2) {
            'c1: {
                a_6060 = self.g_OVP_5742.get(l_6056);;
                j_6058 = 0;;
                'l2: while (j_6058 < 6) {
                    a_6060.seti(j_6058, 0);;
                    j_6058 = j_6058 + 1;
                }
                i_6057 = 0;;
                'l3: while (i_6057 < 12) {
                    w_6059 = (if (self.g_OVC_5800.get((i_6057 as f64))).some() { (self.g_OVC_5800.get((i_6057 as f64))).get(l_6056) } else { self.g_OV0_5741 });;
                    j_2_9061 = 0;;
                    'l4: while (j_2_9061 < 6) {
                        { let t0 = j_2_9061; let t1 = a_6060.get(t0); let t2 = (t1 + (S_6053.W_.r().get(i_6057) * vg(&w_6059, j_2_9061))); a_6060.set(t0, t2);  };
                        j_2_9061 = j_2_9061 + 1;
                    }
                    i_6057 = i_6057 + 1;
                }
                hi_6068 = m::max(m::max(m::max(m::max(a_6060.get(0), a_6060.get(1)), a_6060.get(2)), a_6060.get(3)), a_6060.get(4));;
                if (hi_6068 < -6.0) {
                    break 'c1;
                }
                m_6065 = (if (l_6056 != 0) { M_6055.d[11].get() } else { M_6055.d[12].get() });;
                d_6066 = self.g_DD_4030.r().getf(m_6065);;
                x_6061 = 0;;
                'l5: while (x_6061 < 128) {
                    v_6064 = (((x_6061 as f64) + (T_6054 * (if (l_6056 != 0) { 1.6 } else { 1.0 }))) + ((l_6056 * 70) as f64));;
                    j_3_9062 = (i32i(x_6061) >> (5 & 31));;
                    u_6067 = (((x_6061 - (j_3_9062 * 32)) as f64) / 32.0);;
                    u_2_9072 = ((u_6067 * u_6067) * (3.0 - (2.0 * u_6067)));;
                    b_6063 = i64f(m::round(((a_6060.get(j_3_9062) + ((a_6060.get((j_3_9062 + 1)) - a_6060.get(j_3_9062)) * u_2_9072)) + (a_6060.get(5) * (self.f_torn_737((v_6064 * 0.42)) + (0.5 * self.f_torn_737(((v_6064 * 0.17) + 40.0))))))));;
                    if (b_6063 > 45) {
                        b_6063 = 45;;
                    }
                    y_6062 = 0;;
                    'l6: while (y_6062 < b_6063) {
                        i_2_9064 = self.f_pI_615_0(x_6061, y_6062);;
                        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_2_9064)) <= d_6066) {
                            self.g_B_4029.r().set(i_2_9064, m_6065);;
                        }
                        y_6062 = y_6062 + 1;
                    }
                    x_6061 = x_6061 + 1;
                }
            }
            l_6056 = l_6056 + 1;
        }
    }

    fn f_SKY_990(&self, S_6418: &R<S8>, M_6419: &R<S31>, Q_6420: &Arr<f64>, T_6421: f64) {
        let mut n_6422: i64 = 0;
        let mut d_6423: R<S42> = <R<S42>>::u();
        let mut u_6424: f64 = f64::NAN;
        let mut x_6425: i64 = 0;
        let mut q_6426: i64 = 0;
        q_6426 = 2;
        n_6422 = 0;;
        'l1: while (n_6422 < 5) {
            'c1: {
                d_6423 = self.g_CLOUDS_5801.get(n_6422);;
                u_6424 = S_6418.P_.r().getf(d_6423._0_.get());;
                if (u_6424 < 0.005) {
                    break 'c1;
                }
                x_6425 = i64f(m::round(((d_6423._1_.get() + (d_6423._3_.get() * m::sin(((T_6421 * 0.12) + ((n_6422 * 2) as f64))))) + (((1.0 - u_6424) * 90.0) * d_6423._4_.get()))));;
                self.f_TEAR_951(((x_6425 as f64) + d_6423._5_.r()._0_.get()), (d_6423._2_.get() + d_6423._5_.r()._1_.get()), &d_6423._5_.r()._2_.get(), ((n_6422 * 7) + 1), M_6419.d[8].get(), q_6426);
                self.f_TEAR_951(((x_6425 as f64) + d_6423._6_.r()._0_.get()), (d_6423._2_.get() + d_6423._6_.r()._1_.get()), &d_6423._6_.r()._2_.get(), ((n_6422 * 7) + 3), M_6419.d[9].get(), q_6426);
                self.f_TEAR_951(((x_6425 as f64) + d_6423._7_.r()._0_.get()), (d_6423._2_.get() + d_6423._7_.r()._1_.get()), &d_6423._7_.r()._2_.get(), ((n_6422 * 7) + 5), M_6419.d[10].get(), q_6426);
            }
            n_6422 = n_6422 + 1;
        }
        self.f_OVER_952(&S_6418, T_6421, &M_6419);
    }

    fn f_GU_988(&self, S_6402: &R<S8>, x_6403: f64) -> f64 {
        let mut u_6404: f64 = f64::NAN;
        u_6404 = (m::sin(((x_6403 * 0.045) - (S_6402.T_.get() * 1.05))) + (0.5 * m::sin(((x_6403 * 0.02) - (S_6402.T_.get() * 0.47)))));
        return self.f_clamp_2_0((u_6404 * 0.75), 0, 1);
    }

    fn f_VANE_991(&self, S_6427: &R<S8>, M_6428: &R<S31>, dt_6429: f64) {
        let mut st_6430: f64 = f64::NAN;
        let mut w_6431: f64 = f64::NAN;
        let mut tg_6432: f64 = f64::NAN;
        let mut r_6433: f64 = f64::NAN;
        let mut c_6434: f64 = f64::NAN;
        let mut n_6435: i64 = 0;
        let mut f_6436: i64 = 0;
        let mut i_6437: i64 = 0;
        let mut y_6438: i64 = 0;
        let mut u_6439: f64 = f64::NAN;
        let mut h_6440: i64 = 0;
        st_6430 = S_6427.P_.r().get(4);
        w_6431 = S_6427.P_.r().get(5);
        tg_6432 = ((0.5 * m::sin((S_6427.T_.get() * 0.23))) + (0.35 * m::sin((S_6427.T_.get() * 0.61))));
        {  let t0 = S_6427.va_.get(); let t1 = (t0 + (dt_6429 * ((5.2 * st_6430) + ((2.2 * w_6431) * self.f_smooth01_150_0(self.f_GU_988(&S_6427, 62.0), 0.35, 0.9))))); S_6427.va_.set(t1);  };
        if (st_6430 < 0.3) {
            r_6433 = (S_6427.va_.get() % 6.283185307179586);
            {  let t2 = S_6427.va_.get(); let t3 = (t2 - ((m::sin(S_6427.va_.get()) * dt_6429) * 0.7)); S_6427.va_.set(t3);  };
        }
        c_6434 = m::cos(((S_6427.va_.get() + (tg_6432 * (1.0 - st_6430))) + ((0.25 * w_6431) * m::sin((S_6427.T_.get() * 6.0)))));
        n_6435 = i64f(m::round((5.0 * m::abs(c_6434))));
        f_6436 = (if (c_6434 < 0.0) { 1 } else { (-1) });
        y_6438 = 26;
        if (n_6435 < 1) {
            self.f_zr_617_1(62, (y_6438 - 1), 1, 3, M_6428.d[13].get());
            return;
        }
        i_6437 = (-n_6435);;
        'l1: while (i_6437 <= n_6435) {
            u_6439 = ((i_6437 as f64) / (n_6435 as f64));
            h_6440 = (if (u_6439 > 0.9) { 0 } else { (if (u_6439 > (-0.45)) { 1 } else { (if (u_6439 > (-0.7)) { 0 } else { 1 }) }) });
            if ((h_6440 == 1) && (u_6439 > (-0.45))) {
                self.f_zr_617_1((62 + (i_6437 * f_6436)), (y_6438 - 1), 1, 3, M_6428.d[13].get());
            } else {
                if (h_6440 != 0) {
                    self.f_zs_616((62 + (i_6437 * f_6436)), (y_6438 - 1), M_6428.d[13].get());
                    self.f_zs_616((62 + (i_6437 * f_6436)), (y_6438 + 1), M_6428.d[13].get());
                    self.f_zs_616((62 + (i_6437 * f_6436)), y_6438, M_6428.d[13].get());
                } else {
                    self.f_zs_616((62 + (i_6437 * f_6436)), y_6438, M_6428.d[13].get());
                }
            }
            i_6437 = i_6437 + 1;
        }
        if (n_6435 > 3) {
            self.f_zs_616((62 + (i64f(m::round(((n_6435 as f64) * 0.6))) * f_6436)), y_6438, M_6428.d[14].get());
        }
    }

    fn f_BOATS_992(&self, S_6441: &R<S8>, M_6442: &R<S31>) {
        let mut x_6443: i64 = 0;
        let mut y_6444: i64 = 0;
        let mut u_6445: f64 = f64::NAN;
        let mut st_6446: f64 = f64::NAN;
        let mut i_6447: i64 = 0;
        let mut i_2_9212: i64 = 0;
        u_6445 = (((S_6441.T_.get() * 0.55) + 14.0) % 44.0);
        st_6446 = (S_6441.P_.r().get(4) + (S_6441.P_.r().get(8) * 0.5));
        x_6443 = i64f(m::round((64.0 + u_6445)));;
        y_6444 = (45 + (if (m::sin((S_6441.T_.get() * 1.3)) > 0.4) { 0 } else { 1 }));;
        if (st_6446 < 0.5) {
            self.f_zr_617_1((x_6443 - 2), y_6444, 5, 1, M_6442.d[15].get());
            i_6447 = 0;;
            'l1: while (i_6447 < 5) {
                self.f_zr_617_1((x_6443 - (if (i_6447 > 3) { 2 } else { (if (i_6447 > 1) { 1 } else { 0 }) })), ((y_6444 - 6) + i_6447), (if (i_6447 > 3) { 2 } else { (if (i_6447 > 1) { 1 } else { 1 }) }), 1, M_6442.d[16].get());
                i_6447 = i_6447 + 1;
            }
            i_2_9212 = 0;;
            'l2: while (i_2_9212 < 4) {
                self.f_zr_617_1((x_6443 + 1), ((y_6444 - 5) + i_2_9212), (1 + (i32i(i_2_9212) >> (1 & 31))), 1, M_6442.d[16].get());
                i_2_9212 = i_2_9212 + 1;
            }
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_SHUT_993(&self, S_6449: &R<S8>, M_6450: &R<S31>) {
        let mut u_6451: f64 = f64::NAN;
        let mut n_6452: i64 = 0;
        let mut i_6453: i64 = 0;
        let mut y_6454: i64 = 0;
        let mut a_6455: f64 = f64::NAN;
        let mut w_6456: i64 = 0;
        let mut dir_6457: i64 = 0;
        let mut hx__6458: i64 = 0;
        let mut i_2_9217: i64 = 0;
        let mut y_3_9220: i64 = 0;
        u_6451 = (S_6449.sht_.get() * ((0.34 + ((0.3 * m::sin((S_6449.T_.get() * 3.3))) * m::sin((S_6449.T_.get() * 0.9)))) + (0.16 * m::sin((S_6449.T_.get() * 7.4)))));
        a_6455 = (if (S_6449.sht_.get() > 0.03) { self.f_clamp_2_3(u_6451, 0, 0.55) } else { 0.0 });
        n_6452 = 0;;
        'l1: while (n_6452 < 2) {
            w_6456 = (if (a_6455 > 0.12) { i64f(m::round((7.0 * a_6455))) } else { 0 });
            dir_6457 = (if (n_6452 != 0) { (-1) } else { 1 });
            hx__6458 = (if (n_6452 != 0) { 38 } else { 5 });
            if ((S_6449.sht_.get() < 0.03) || (w_6456 == 0)) {
                i_6453 = 1;;
                'l2: while (i_6453 < 4) {
                    y_6454 = 27;;
                    'l3: while (y_6454 < 51) {
                        self.f_zs_616((hx__6458 - (dir_6457 * i_6453)), y_6454, (if (((y_6454 % 3) == 0) && (i_6453 == 2)) { M_6450.d[17].get() } else { M_6450.d[18].get() }));
                        y_6454 = y_6454 + 1;
                    }
                    i_6453 = i_6453 + 1;
                }
            } else {
                i_2_9217 = 0;;
                'l4: while (i_2_9217 <= w_6456) {
                    y_3_9220 = (27 + (i32i(i_2_9217) >> (2 & 31)));;
                    'l5: while (y_3_9220 < (51 - (i32i(i_2_9217) >> (2 & 31)))) {
                        self.f_zs_616((hx__6458 + (dir_6457 * i_2_9217)), y_3_9220, (if ((((y_3_9220 % 3) == 0) && (i_2_9217 > 0)) && (i_2_9217 < w_6456)) { M_6450.d[17].get() } else { M_6450.d[18].get() }));
                        y_3_9220 = y_3_9220 + 1;
                    }
                    i_2_9217 = i_2_9217 + 1;
                }
            }
            n_6452 = n_6452 + 1;
        }
    }

    fn f_PUFF_986(&self, S_6380: &R<S8>, x_6381: f64, y_6382: f64) {
        let mut i_6383: i64 = 0;
        i_6383 = 0;
        'l1: while (i_6383 < 4) {
            let _ = S_6380.sp2_.get().push({ let t0: f64 = (x_6381 + self.f_rR_135_0((-7), 7)); let t1: f64 = (y_6382 - 1.0); let t2: f64 = self.f_rR_135_0((-14), 14); let t3: f64 = self.f_rR_135_0((-22), (-8)); let t4: f64 = 1e-7; let t5: Arr<f64> = self.g_WHT_5836.clone(); let t6: f64 = (y_6382 + 1.0); R::new(S25 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), c_: JC::new(t5), g_: Cell::new(t6) }) });
            i_6383 = i_6383 + 1;
        }
    }

    fn f_JUMP_985(&self, S_6373: &R<S8>, a_6374: &R<S32>, dt_6375: f64) {
        let mut up_6376: f64 = f64::NAN;
        let mut h_6377: i64 = 0;
        let mut D_6378: f64 = f64::NAN;
        let mut u_6379: f64 = f64::NAN;
        up_6376 = (a_6374.y0_.get() - a_6374.y1_.get());
        h_6377 = (if (up_6376 > 8.0) { 7 } else { (if (up_6376 < -8.0) { 4 } else { 9 }) });
        D_6378 = 0.62;
        {  let t0 = a_6374.u_.get(); let t1 = (t0 + dt_6375); a_6374.u_.set(t1);  };
        u_6379 = m::min(1.0, (a_6374.u_.get() / D_6378));
        a_6374.x_.set((a_6374.x0_.get() + ((a_6374.x1_.get() - a_6374.x0_.get()) * u_6379)));;
        a_6374.y_.set(((a_6374.y0_.get() + ((a_6374.y1_.get() - a_6374.y0_.get()) * u_6379)) - ((((4 * h_6377) as f64) * u_6379) * (1.0 - u_6379))));;
        a_6374.pose_.set((if (u_6379 < 0.72) { Sym(141) } else { Sym(142) }));;
        a_6374.hv_.set(0.0);;
        if (a_6374.u_.get() > (D_6378 + 0.3)) {
            a_6374.md_.set(0.0);;
            a_6374.sf_.set(a_6374.ls_.get());;
            a_6374.x_.set(a_6374.x1_.get());;
            a_6374.y_.set(a_6374.y1_.get());;
            a_6374.t_.set(0.0);;
        } else {
            if (u_6379 >= 1.0) {
                a_6374.y_.set(a_6374.y1_.get());;
                if ((S_6373.sno_.get() > 0.3) && (a_6374.u_.get() < (D_6378 + 0.06))) {
                    self.f_PUFF_986(&S_6373, a_6374.x_.get(), a_6374.y_.get());
                }
            }
        }
    }

    fn f_FACE_984_0(&self, a_6370: &R<S32>, f_6371: i64, dt_6372: f64) -> bool {
        if ((a_6370.fs_.get() * (f_6371 as f64)) >= 0.999) {
            a_6370.fs_.set((f_6371 as f64));;
            a_6370.hf_.set((f_6371 as f64));;
            return true;
        }
        if (((a_6370.P_.r().get(1) < 5.4) && ((a_6370.fs_.get() * (f_6371 as f64)) < 0.2)) && (a_6370.P_.r().get(25) > 0.5)) {
            a_6370.hf_.set((f_6371 as f64));;
            return false;
        }
        a_6370.hf_.set((f_6371 as f64));;
        {  let t0 = self.f_clamp_2_0((a_6370.fs_.get() + (((f_6371 as f64) * dt_6372) * 3.6)), (-1), 1); a_6370.fs_.set(t0); };
        return ((m::abs(a_6370.fs_.get()) > 0.9) && ((a_6370.fs_.get() * (f_6371 as f64)) > 0.0));
    }

    fn f_FREE_982(&self, S_6347: &R<S8>, n_6348: i64, sf_6349: f64, x_6350: f64, d_6351: i64) -> bool {
        let mut a_6352: f64 = f64::NAN;
        let mut lo_6353: R<S32> = <R<S32>>::u();
        let mut hi_6354: R<S32> = <R<S32>>::u();
        let mut g_6355: f64 = f64::NAN;
        let mut a_3_9159: f64 = f64::NAN;
        let mut g_3_9161: f64 = f64::NAN;
        lo_6353 = (if (n_6348 != 0) { S_6347.A_.r().dg(self.g_IDS_5786.get((n_6348 - 1))) } else { <R<S32>>::u() });
        hi_6354 = (if (n_6348 < 2) { S_6347.A_.r().dg(self.g_IDS_5786.get((n_6348 + 1))) } else { <R<S32>>::u() });
        if ((lo_6353.clone().some() && same(lo_6353.sf_.get(), sf_6349)) && { a_6352 = (if (lo_6353.md_.get() == 2.0) { m::max(lo_6353.x0_.get(), lo_6353.x1_.get()) } else { lo_6353.x_.get() });; g_6355 = (if (x_6350 < 43.0) { 9.6 } else { ((if (x_6350 < 54.0) { 13 } else { 19 }) as f64) });; (((x_6350 - a_6352) < g_6355) && (d_6351 < 0)) }) {
            return false;
        }
        if ((hi_6354.clone().some() && same(hi_6354.sf_.get(), sf_6349)) && { a_3_9159 = (if (hi_6354.md_.get() == 2.0) { m::min(hi_6354.x0_.get(), hi_6354.x1_.get()) } else { hi_6354.x_.get() });; g_3_9161 = (if (a_3_9159 < 43.0) { 9.6 } else { ((if (a_3_9159 < 54.0) { 13 } else { 19 }) as f64) });; (((a_3_9159 - x_6350) < g_3_9161) && (d_6351 > 0)) }) {
            return false;
        }
        return true;
    }

    fn f_ap_943_1(&self, v_6013: f64, t_6014: f64, d_6015: f64) -> f64 {
        return (if (v_6013 < t_6014) { m::min(t_6014, (v_6013 + d_6015)) } else { m::max(t_6014, (v_6013 - d_6015)) });
    }

    fn f_FACE_984_1(&self, a_6370: &R<S32>, f_6371: f64, dt_6372: f64) -> bool {
        if ((a_6370.fs_.get() * f_6371) >= 0.999) {
            a_6370.fs_.set(f_6371);;
            a_6370.hf_.set(f_6371);;
            return true;
        }
        if (((a_6370.P_.r().get(1) < 5.4) && ((a_6370.fs_.get() * f_6371) < 0.2)) && (a_6370.P_.r().get(25) > 0.5)) {
            a_6370.hf_.set(f_6371);;
            return false;
        }
        a_6370.hf_.set(f_6371);;
        {  let t0 = self.f_clamp_2_0((a_6370.fs_.get() + ((f_6371 * dt_6372) * 3.6)), (-1), 1); a_6370.fs_.set(t0); };
        return ((m::abs(a_6370.fs_.get()) > 0.9) && ((a_6370.fs_.get() * f_6371) > 0.0));
    }

    fn f_THINK_983(&self, S_6356: &R<S8>, a_6357: &R<S32>, n_6358: i64, id_6359: Sym, dt_6360: f64) {
        let mut L_6361: Arr<R<S33>> = <Arr<R<S33>>>::u();
        let mut q_6362: R<S33> = <R<S33>>::u();
        let mut dir_6363: i64 = 0;
        let mut d_6364: f64 = f64::NAN;
        let mut sp_6365: f64 = f64::NAN;
        let mut hurry_6366: f64 = f64::NAN;
        let mut owl_6367: bool = false;
        let mut tgt_6368: f64 = f64::NAN;
        let mut p2_6369: R<S32> = <R<S32>>::u();
        let mut d_2_9162: f64 = f64::NAN;
        let mut dir_2_9163: i64 = 0;
        L_6361 = self.f_SCRIPT_979(&S_6356, id_6359);
        sp_6365 = self.g_SPD_5787.dg(id_6359);
        hurry_6366 = { let t0 = ((S_6356.P_.r().getf(S_6356.wi_.get()) < 0.9) as i64 as f64); if tr(t0) { { let t1 = self.g_WET_5733.dg(self.g_WXN_4055.getf(S_6356.wi_.get())); if tr(t1) { t1 } else { ((S_6356.wi_.get() == 4.0) as i64 as f64) } } } else { t0 } };
        owl_6367 = (S_6356.owl_.get().some() && (S_6356.owl_.r().st_.get() > 0.0));
        if !(a_6357.L_.get().same(&L_6361.clone())) {
            if (a_6357.md_.get() < 2.0) {
                a_6357.L_.set(L_6361.clone());;
                a_6357.st_.set(0.0);;
                a_6357.t_.set(0.0);;
            }
        }
        if (a_6357.md_.get() == 2.0) {
            self.f_JUMP_985(&S_6356, &a_6357, dt_6360);
            return;
        }
        q_6362 = a_6357.L_.r().getf(a_6357.st_.get());;
        if tr(q_6362.k_.get()) {
            a_6357.wh_.set(q_6362.sf_.get());;
            {  let t2 = (if (q_6362.k_.get() == 2.0) { self.f_clamp_2_0((self.f_POOL_978(&S_6356) + q_6362.x_.get()), 70, 83) } else { q_6362.x_.get() }); a_6357.tx_.set(t2); };
            if (((owl_6367 && (id_6359 == Sym(77))) && (a_6357.wh_.get() == 2.0)) && (a_6357.sf_.get() != 2.0)) {
                a_6357.md_.set(0.0);;
                a_6357.pose_.set(Sym(143));;
                a_6357.hv_.set(3.0);;
                let _ = self.f_FACE_984_0(&a_6357, (if (a_6357.sf_.get() == 1.0) { 1 } else { 1 }), dt_6360);
                return;
            }
            if !same(a_6357.sf_.get(), a_6357.wh_.get()) {
                tgt_6368 = ((if (a_6357.sf_.get() == 0.0) { 84 } else { (if (a_6357.sf_.get() == 1.0) { (if (a_6357.wh_.get() == 0.0) { 103 } else { 100 }) } else { 112 }) }) as f64);;
            } else {
                tgt_6368 = a_6357.tx_.get();;
            }
            d_6364 = (tgt_6368 - a_6357.x_.get());;
            dir_6363 = (if (d_6364 > 0.0) { 1 } else { (-1) });;
            a_6357.hv_.set(0.0);;
            if (m::abs(d_6364) < (if same(a_6357.sf_.get(), a_6357.wh_.get()) { 0.7 } else { 1.5 })) {
                if same(a_6357.sf_.get(), a_6357.wh_.get()) {
                    a_6357.md_.set(0.0);;
                    a_6357.st_.set(((a_6357.st_.get() + 1.0) % (a_6357.L_.r().len() as f64)));;
                    a_6357.t_.set(0.0);;
                    return;
                }
                dir_2_9163 = (if (a_6357.sf_.get() == 0.0) { 1 } else { (if (a_6357.sf_.get() == 1.0) { (if (a_6357.wh_.get() == 0.0) { (-1) } else { 1 }) } else { (-1) }) });;
                a_6357.pose_.set(Sym(144));;
                a_6357.md_.set(0.0);;
                if !self.f_FACE_984_0(&a_6357, dir_2_9163, dt_6360) {
                    a_6357.pose_.set(Sym(145));;
                    a_6357.t_.set(0.0);;
                    return;
                }
                if ((a_6357.sf_.get() == 1.0) && (a_6357.wh_.get() == 0.0)) {
                    p2_6369 = S_6356.A_.r().d[0].get();;
                    if ((p2_6369.sf_.get() == 0.0) && (p2_6369.x_.get() > 65.0)) {
                        a_6357.pose_.set(Sym(143));;
                        a_6357.t_.set(0.0);;
                        return;
                    }
                }
                {  let t3 = a_6357.t_.get(); let t4 = (t3 + dt_6360); a_6357.t_.set(t4);  };
                if (a_6357.t_.get() > 0.55) {
                    a_6357.md_.set(2.0);;
                    a_6357.u_.set(1e-7);;
                    a_6357.x0_.set(a_6357.x_.get());;
                    {  let t5 = (self.f_GROUND_970(a_6357.sf_.get(), a_6357.x_.get()) as f64); a_6357.y0_.set(t5); };
                    a_6357.ls_.set((a_6357.sf_.get() + (dir_2_9163 as f64)));;
                    a_6357.x1_.set((if (a_6357.sf_.get() == 0.0) { 103.0 } else { (if (a_6357.sf_.get() == 1.0) { (if (dir_2_9163 < 0) { 85.0 } else { 112.6 }) } else { 101.0 }) }));;
                    {  let t6 = (self.f_GROUND_970(a_6357.ls_.get(), a_6357.x1_.get()) as f64); a_6357.y1_.set(t6); };
                }
                return;
            }
            if !self.f_FACE_984_0(&a_6357, dir_6363, dt_6360) {
                a_6357.md_.set(0.0);;
                a_6357.pose_.set(Sym(145));;
                return;
            }
            if !self.f_FREE_982(&S_6356, n_6358, a_6357.sf_.get(), (a_6357.x_.get() + ((dir_6363 as f64) * 0.3)), dir_6363) {
                a_6357.md_.set(0.0);;
                a_6357.pose_.set(Sym(145));;
                a_6357.v_.set(1e-7);;
                return;
            }
            if (((a_6357.P_.r().get(1) < 6.0) && (a_6357.md_.get() == 0.0)) && !((S_6356.wi_.get() == 5.0) || ((id_6359 == Sym(77)) && (S_6356.wi_.get() == 1.0)))) {
                a_6357.pose_.set(Sym(145));;
                return;
            }
            a_6357.md_.set(1.0);;
            sp_6365 = (sp_6365 * (if (tr(hurry_6366) || (S_6356.wi_.get() == 9.0)) { 1.6 } else { (if (S_6356.wi_.get() == 10.0) { 0.55 } else { (if ((S_6356.wi_.get() == 5.0) || (S_6356.wi_.get() == 3.0)) { 0.7 } else { (if (S_6356.wi_.get() == 7.0) { 0.62 } else { 0.9 }) }) }) }));;
            {  let t7 = self.f_ap_943_1(a_6357.v_.get(), sp_6365, (dt_6360 * 26.0)); a_6357.v_.set(t7); };
            d_2_9162 = m::min(m::abs(d_6364), (a_6357.v_.get() * dt_6360));;
            {  let t8 = a_6357.x_.get(); let t9 = (t8 + ((dir_6363 as f64) * d_2_9162)); a_6357.x_.set(t9);  };
            a_6357.ph_.set(((a_6357.ph_.get() + (d_2_9162 / (9.4 * self.g_CATS_5760.dg(id_6359).z_.get()))) % 1.0));;
            {  let t10 = (self.f_GROUND_970(a_6357.sf_.get(), a_6357.x_.get()) as f64); a_6357.y_.set(t10); };
            return;
        }
        a_6357.md_.set(0.0);;
        a_6357.v_.set(1e-7);;
        if !self.f_FACE_984_1(&a_6357, q_6362.f_.get(), dt_6360) {
            a_6357.pose_.set((if ((self.g_PZ_5758.dg(a_6357.pose_.get())).get(1) < 6.0) { Sym(145) } else { a_6357.pose_.get() }));;
            return;
        }
        a_6357.pose_.set(q_6362.p_.get());;
        a_6357.hv_.set(q_6362.h_.get());;
        {  let t11 = a_6357.t_.get(); let t12 = (t11 + dt_6360); a_6357.t_.set(t12);  };
        if (((id_6359 == Sym(77)) && owl_6367) && (a_6357.sf_.get() < 2.0)) {
            a_6357.hv_.set(3.0);;
        }
        if (a_6357.t_.get() > q_6362.t_.get()) {
            a_6357.st_.set(((a_6357.st_.get() + 1.0) % (a_6357.L_.r().len() as f64)));;
            a_6357.t_.set(0.0);;
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_84_1(&self, n_792: i64) -> f64 {
        let mut n_2_7004: f64 = f64::NAN;
        n_2_7004 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7004 - (i64f(m::floor(n_2_7004)) as f64));
    }

    fn f_zk_960(&self, x_6119: i64, y_6120: i64, m_6121: f64) {
        let mut i_6122: i64 = 0;
        if ((((x_6119 < 0) || (y_6120 < 0)) || (x_6119 >= 128)) || (y_6120 >= 64)) {
            return;
        }
        i_6122 = (((y_6120 * 136) + x_6119) + 548);
        if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6122)) <= self.g_CLIM_5761.get()) {
            self.g_B_4029.r().set(i_6122, m_6121);;
        }
    }

    fn f_TAIL_966(&self, c_6199: &R<S49>, kd_6200: i64, p_6201: &Ta<f64>, m1_6202: f64, m2_6203: f64, m4_6204: f64, bx_6205: f64, by_6206: f64, x0_6207: f64, z_6208: f64, f_6209: f64, y0_6210: f64, pf_6211: f64, T_6212: f64, wd_6213: f64) {
        let l_g_TFT_5767 = self.g_TFT_5767.sl();
        let mut i_6214: i64 = 0;
        let mut n_6215: i64 = 0;
        let mut t_6216: f64 = f64::NAN;
        let mut q_6217: f64 = f64::NAN;
        let mut x_6218: f64 = f64::NAN;
        let mut y_6219: f64 = f64::NAN;
        let mut r_6220: f64 = f64::NAN;
        let mut w_6221: f64 = f64::NAN;
        let mut j_6222: i64 = 0;
        let mut k_6223: i64 = 0;
        let mut a_6224: f64 = f64::NAN;
        let mut b_6225: f64 = f64::NAN;
        let mut t1x_6226: f64 = f64::NAN;
        let mut t1y_6227: f64 = f64::NAN;
        let mut t2x_6228: f64 = f64::NAN;
        let mut t2y_6229: f64 = f64::NAN;
        let mut t3x_6230: f64 = f64::NAN;
        let mut t3y_6231: f64 = f64::NAN;
        let mut ms_6232: f64 = f64::NAN;
        n_6215 = 15;
        w_6221 = (c_6199.tw_.get() * (1.0 + (0.8 * pf_6211)));
        a_6224 = bx_6205;
        b_6225 = by_6206;
        t1x_6226 = (x0_6207 + ((p_6201.get(18) * z_6208) * f_6209));
        t1y_6227 = (y0_6210 - (p_6201.get(19) * z_6208));
        t2x_6228 = (x0_6207 + ((p_6201.get(20) * z_6208) * f_6209));
        t2y_6229 = (y0_6210 - (p_6201.get(21) * z_6208));
        t3x_6230 = (x0_6207 + ((p_6201.get(22) * z_6208) * f_6209));
        t3y_6231 = (y0_6210 - (p_6201.get(23) * z_6208));
        i_6214 = 0;;
        'l1: while (i_6214 <= n_6215) {
            t_6216 = ((i_6214 as f64) / (n_6215 as f64));;
            q_6217 = (1.0 - t_6216);;
            x_6218 = ((((((q_6217 * q_6217) * q_6217) * bx_6205) + ((((3.0 * q_6217) * q_6217) * t_6216) * t1x_6226)) + ((((3.0 * q_6217) * t_6216) * t_6216) * t2x_6228)) + (((t_6216 * t_6216) * t_6216) * t3x_6230));;
            y_6219 = ((((((q_6217 * q_6217) * q_6217) * by_6206) + ((((3.0 * q_6217) * q_6217) * t_6216) * t1y_6227)) + ((((3.0 * q_6217) * t_6216) * t_6216) * t2y_6229)) + (((t_6216 * t_6216) * t_6216) * t3y_6231));;
            r_6220 = (if (kd_6200 == 0) { (w_6221 * (0.55 + (0.75 * m::sin((3.141592653589793 * m::min(1.0, ((t_6216 * 0.86) + 0.08))))))) } else { (if (kd_6200 == 1) { (w_6221 * (1.05 - (0.25 * t_6216))) } else { (w_6221 * (0.95 - (0.2 * t_6216))) }) });;
            if (pf_6211 > 0.1) {
                r_6220 = (r_6220 + ((pf_6211 * 0.5) * l_g_TFT_5767.get((i32i((i_6214 * 5)) & i32i(63)))));;
            }
            ms_6232 = (if (kd_6200 == 1) { (if ((i_6214 % 4) < 2) { m4_6204 } else { m1_6202 }) } else { (if (kd_6200 == 0) { (if (t_6216 > 0.25) { m4_6204 } else { m1_6202 }) } else { m1_6202 }) });
            if (r_6220 < 1.2) {
                self.f_zk_960(i64f(m::round((x_6218 - 0.5))), i64f(m::round((y_6219 - 0.5))), ms_6232);
                if ((kd_6200 != 2) || (pf_6211 > 0.2)) {
                    self.f_zk_960(i64f(m::round((x_6218 - 0.5))), (i64f(m::round((y_6219 - 0.5))) + 1), ms_6232);
                } else {
                    if (i_6214 < 6) {
                        self.f_zk_960(i64f(m::round((x_6218 - 0.5))), (i64f(m::round((y_6219 - 0.5))) + 1), m2_6203);
                    }
                }
            } else {
                j_6222 = i64f(m::floor((y_6219 - r_6220)));;
                'l2: while ((j_6222 as f64) <= (y_6219 + r_6220)) {
                    k_6223 = i64f(m::floor((x_6218 - r_6220)));;
                    'l3: while ((k_6223 as f64) <= (x_6218 + r_6220)) {
                        if ((((((k_6223 as f64) + 0.5) - x_6218) * (((k_6223 as f64) + 0.5) - x_6218)) + ((((j_6222 as f64) + 0.5) - y_6219) * (((j_6222 as f64) + 0.5) - y_6219))) <= (r_6220 * r_6220)) {
                            self.f_zk_960(k_6223, j_6222, ms_6232);
                        }
                        k_6223 = k_6223 + 1;
                    }
                    j_6222 = j_6222 + 1;
                }
            }
            i_6214 = i_6214 + 1;
        }
    }

    fn f_zkl_961(&self, x0_6123: f64, y0_6124: f64, x1_6125: f64, y1_6126: f64, m_6127: f64, th_6128: f64) {
        let mut n_6129: i64 = 0;
        let mut i_6130: i64 = 0;
        let mut x_6131: i64 = 0;
        let mut y_6132: i64 = 0;
        n_6129 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6125 - x0_6123)), m::abs((y1_6126 - y0_6124))))));
        i_6130 = 0;;
        'l1: while (i_6130 <= n_6129) {
            x_6131 = i64f(m::round(((x0_6123 + (((x1_6125 - x0_6123) * (i_6130 as f64)) / (n_6129 as f64))) - ((th_6128 - 1.0) / 2.0))));;
            y_6132 = i64f(m::round(((y0_6124 + (((y1_6126 - y0_6124) * (i_6130 as f64)) / (n_6129 as f64))) - ((th_6128 - 1.0) / 2.0))));;
            self.f_zk_960(x_6131, y_6132, m_6127);
            if (th_6128 > 1.0) {
                self.f_zk_960((x_6131 + 1), y_6132, m_6127);
                self.f_zk_960(x_6131, (y_6132 + 1), m_6127);
                self.f_zk_960((x_6131 + 1), (y_6132 + 1), m_6127);
            }
            i_6130 = i_6130 + 1;
        }
    }

    fn f_LEG_962_0(&self, x0_6133: f64, y0_6134: f64, x1_6135: f64, y1_6136: f64, L_6137: f64, bend_6138: i64, m_6139: f64, mp_6140: f64, th_6141: f64) {
        let mut dx_6142: f64 = f64::NAN;
        let mut dy_6143: f64 = f64::NAN;
        let mut d_6144: f64 = f64::NAN;
        let mut h_6145: f64 = f64::NAN;
        let mut kx_6146: f64 = f64::NAN;
        let mut ky_6147: f64 = f64::NAN;
        let mut x1_2_9093: i64 = 0;
        let mut y1_2_9094: i64 = 0;
        dx_6142 = (x1_6135 - x0_6133);
        dy_6143 = (y1_6136 - y0_6134);
        d_6144 = (m::sqrt(((dx_6142 * dx_6142) + (dy_6143 * dy_6143))) + 0.001);
        h_6145 = (if (d_6144 < L_6137) { (m::sqrt(((L_6137 * L_6137) - (d_6144 * d_6144))) * 0.5) } else { 0.0 });
        kx_6146 = (((x0_6133 + x1_6135) / 2.0) - (((dy_6143 / d_6144) * h_6145) * (bend_6138 as f64)));
        ky_6147 = m::min((((y0_6134 + y1_6136) / 2.0) + (((dx_6142 / d_6144) * h_6145) * (bend_6138 as f64))), (m::max(y0_6134, y1_6136) - 1.0));
        self.f_zkl_961(x0_6133, y0_6134, kx_6146, ky_6147, m_6139, 2.0);
        self.f_zkl_961(kx_6146, ky_6147, x1_6135, (y1_6136 - 0.5), m_6139, th_6141);
        x1_2_9093 = i64f(m::round((x1_6135 - 0.5)));;
        y1_2_9094 = i64f(m::round((y1_6136 - 0.5)));;
        self.f_zk_960(x1_2_9093, y1_2_9094, mp_6140);
        self.f_zk_960((x1_2_9093 + (if ((bend_6138 < 0) || (1 != 0)) { self.g_FDIR_5766.get() } else { 0 })), y1_2_9094, mp_6140);
    }

    fn f_LEG_962_1(&self, x0_6133: f64, y0_6134: f64, x1_6135: f64, y1_6136: f64, L_6137: f64, bend_6138: f64, m_6139: f64, mp_6140: f64, th_6141: f64) {
        let mut dx_6142: f64 = f64::NAN;
        let mut dy_6143: f64 = f64::NAN;
        let mut d_6144: f64 = f64::NAN;
        let mut h_6145: f64 = f64::NAN;
        let mut kx_6146: f64 = f64::NAN;
        let mut ky_6147: f64 = f64::NAN;
        let mut x1_2_9093: i64 = 0;
        let mut y1_2_9094: i64 = 0;
        dx_6142 = (x1_6135 - x0_6133);
        dy_6143 = (y1_6136 - y0_6134);
        d_6144 = (m::sqrt(((dx_6142 * dx_6142) + (dy_6143 * dy_6143))) + 0.001);
        h_6145 = (if (d_6144 < L_6137) { (m::sqrt(((L_6137 * L_6137) - (d_6144 * d_6144))) * 0.5) } else { 0.0 });
        kx_6146 = (((x0_6133 + x1_6135) / 2.0) - (((dy_6143 / d_6144) * h_6145) * bend_6138));
        ky_6147 = m::min((((y0_6134 + y1_6136) / 2.0) + (((dx_6142 / d_6144) * h_6145) * bend_6138)), (m::max(y0_6134, y1_6136) - 1.0));
        self.f_zkl_961(x0_6133, y0_6134, kx_6146, ky_6147, m_6139, 2.0);
        self.f_zkl_961(kx_6146, ky_6147, x1_6135, (y1_6136 - 0.5), m_6139, th_6141);
        x1_2_9093 = i64f(m::round((x1_6135 - 0.5)));;
        y1_2_9094 = i64f(m::round((y1_6136 - 0.5)));;
        self.f_zk_960(x1_2_9093, y1_2_9094, mp_6140);
        self.f_zk_960((x1_2_9093 + (if ((bend_6138 < 0.0) || (1 != 0)) { self.g_FDIR_5766.get() } else { 0 })), y1_2_9094, mp_6140);
    }

    fn f_PART_964(&self, kd_6149: i64, m1_6150: f64, m2_6151: f64, m3_6152: f64, m4_6153: f64, ax_6154: f64, ay_6155: f64, ra_6156: f64, bx_6157: f64, by_6158: f64, rb_6159: f64, u0_6160: f64, u1_6161: f64, sh_6162: f64, wd_6163: f64, side_6164: f64, neck_6165: bool) {
        let l_g_TFT_5767 = self.g_TFT_5767.sl();
        let mut x0_6166: i64 = 0;
        let mut x1_6167: i64 = 0;
        let mut y0_6168: i64 = 0;
        let mut y1_6169: i64 = 0;
        let mut dx_6170: f64 = f64::NAN;
        let mut dy_6171: f64 = f64::NAN;
        let mut l2_6172: f64 = f64::NAN;
        let mut x_6173: i64 = 0;
        let mut y_6174: i64 = 0;
        let mut t_6175: f64 = f64::NAN;
        let mut px__6176: f64 = f64::NAN;
        let mut py__6177: f64 = f64::NAN;
        let mut r_6178: f64 = f64::NAN;
        let mut d_6179: f64 = f64::NAN;
        let mut u_6180: f64 = f64::NAN;
        let mut v_6181: f64 = f64::NAN;
        let mut m_6182: i64 = 0;
        let mut e_6183: f64 = f64::NAN;
        let mut sg_6184: i64 = 0;
        let mut ln_6185: f64 = f64::NAN;
        let mut t_2_9098: f64 = f64::NAN;
        let mut m_3_9104: f64 = f64::NAN;
        x0_6166 = i64f(m::floor(((m::min((ax_6154 - ra_6156), (bx_6157 - rb_6159)) - sh_6162) - 1.0)));
        x1_6167 = i64f(m::ceil(((m::max((ax_6154 + ra_6156), (bx_6157 + rb_6159)) + sh_6162) + 1.0)));
        y0_6168 = i64f(m::floor(((m::min((ay_6155 - ra_6156), (by_6158 - rb_6159)) - sh_6162) - 1.0)));
        y1_6169 = i64f(m::ceil(((m::max((ay_6155 + ra_6156), (by_6158 + rb_6159)) + sh_6162) + 1.0)));
        dx_6170 = (bx_6157 - ax_6154);
        dy_6171 = (by_6158 - ay_6155);
        l2_6172 = (((dx_6170 * dx_6170) + (dy_6171 * dy_6171)) + 0.001);
        sg_6184 = (if (dx_6170 < 0.0) { (-1) } else { 1 });
        ln_6185 = m::sqrt(l2_6172);
        y_6174 = y0_6168;;
        'l1: while (y_6174 <= y1_6169) {
            x_6173 = x0_6166;;
            'l2: while (x_6173 <= x1_6167) {
                'c2: {
                    px__6176 = (((x_6173 as f64) + 0.5) - ax_6154);;
                    py__6177 = (((y_6174 as f64) + 0.5) - ay_6155);;
                    t_6175 = (((px__6176 * dx_6170) + (py__6177 * dy_6171)) / l2_6172);;
                    t_2_9098 = (if (t_6175 < 0.0) { 0.0 } else { (if (t_6175 > 1.0) { 1.0 } else { t_6175 }) });;
                    r_6178 = (ra_6156 + ((rb_6159 - ra_6156) * t_2_9098));;
                    px__6176 = (px__6176 - (dx_6170 * t_2_9098));;
                    py__6177 = (py__6177 - (dy_6171 * t_2_9098));;
                    d_6179 = m::sqrt(((px__6176 * px__6176) + (py__6177 * py__6177)));;
                    e_6183 = r_6178;;
                    if ((sh_6162 > 0.05) && (d_6179 > (r_6178 - 0.6))) {
                        m_6182 = (i32i(i64f(m::floor((((((u0_6160 + ((u1_6161 - u0_6160) * t_2_9098)) * 13.0) + ((if (((px__6176 * dy_6171) - (py__6177 * dx_6170)) > 0.0) { 20 } else { 0 }) as f64)) + (i64f(m::floor(((px__6176 * 0.5) * ((if ((t_2_9098 == 0.0) || (t_2_9098 == 1.0)) { 1 } else { 0 }) as f64)))) as f64)) + 40.0)))) & i32i(63));;
                        e_6183 = (r_6178 + ((sh_6162 * ((l_g_TFT_5767.get(m_6182) * 1.7) - 0.45)) * (if ((wd_6163 > 0.05) && ((px__6176 * wd_6163) < 0.0)) { 0.5 } else { 1.0 })));;
                    }
                    if (d_6179 > e_6183) {
                        break 'c2;
                    }
                    u_6180 = (u0_6160 + ((u1_6161 - u0_6160) * t_2_9098));;
                    v_6181 = ((((sg_6184 as f64) * ((px__6176 * (-dy_6171)) + (py__6177 * dx_6170))) / ln_6185) / (-r_6178));;
                    if (ln_6185 < 0.5) {
                        v_6181 = ((-py__6177) / r_6178);;
                    }
                    if (kd_6149 == 1) {
                        m_3_9104 = (if (((v_6181 < (-0.62)) && !neck_6165) || ((side_6164 > 0.5) && (v_6181 < 0.05))) { m3_6152 } else { (if (((v_6181 > (if (side_6164 > 0.5) { 0.15 } else { (-0.35) })) && (((((u_6180 * 7.4) + (v_6181 * 0.35)) + 20.0) % 1.0) < 0.36)) && (u_6180 > 0.04)) { m4_6153 } else { (if (v_6181 < (-0.3)) { m2_6151 } else { m1_6150 }) }) });;
                        if (neck_6165 && (v_6181 < 0.05)) {
                            m_3_9104 = m3_6152;;
                        }
                    } else {
                        if (kd_6149 == 0) {
                            m_3_9104 = (if (v_6181 > 0.42) { m3_6152 } else { (if ((v_6181 < (-0.4)) && (side_6164 < 0.5)) { m2_6151 } else { (if (neck_6165 && (v_6181 < 0.2)) { m3_6152 } else { m1_6150 }) }) });;
                        } else {
                            m_3_9104 = (if (v_6181 > 0.5) { m3_6152 } else { (if (v_6181 < (-0.45)) { m2_6151 } else { m1_6150 }) });;
                        }
                    }
                    self.f_zk_960(x_6173, y_6174, m_3_9104);
                }
                x_6173 = x_6173 + 1;
            }
            y_6174 = y_6174 + 1;
        }
    }

    fn f_LEG_962_2(&self, x0_6133: f64, y0_6134: f64, x1_6135: f64, y1_6136: f64, L_6137: f64, bend_6138: f64, m_6139: f64, mp_6140: f64, th_6141: i64) {
        let mut dx_6142: f64 = f64::NAN;
        let mut dy_6143: f64 = f64::NAN;
        let mut d_6144: f64 = f64::NAN;
        let mut h_6145: f64 = f64::NAN;
        let mut kx_6146: f64 = f64::NAN;
        let mut ky_6147: f64 = f64::NAN;
        let mut x1_2_9093: i64 = 0;
        let mut y1_2_9094: i64 = 0;
        dx_6142 = (x1_6135 - x0_6133);
        dy_6143 = (y1_6136 - y0_6134);
        d_6144 = (m::sqrt(((dx_6142 * dx_6142) + (dy_6143 * dy_6143))) + 0.001);
        h_6145 = (if (d_6144 < L_6137) { (m::sqrt(((L_6137 * L_6137) - (d_6144 * d_6144))) * 0.5) } else { 0.0 });
        kx_6146 = (((x0_6133 + x1_6135) / 2.0) - (((dy_6143 / d_6144) * h_6145) * bend_6138));
        ky_6147 = m::min((((y0_6134 + y1_6136) / 2.0) + (((dx_6142 / d_6144) * h_6145) * bend_6138)), (m::max(y0_6134, y1_6136) - 1.0));
        self.f_zkl_961(x0_6133, y0_6134, kx_6146, ky_6147, m_6139, 2.0);
        self.f_zkl_961(kx_6146, ky_6147, x1_6135, (y1_6136 - 0.5), m_6139, (th_6141 as f64));
        x1_2_9093 = i64f(m::round((x1_6135 - 0.5)));;
        y1_2_9094 = i64f(m::round((y1_6136 - 0.5)));;
        self.f_zk_960(x1_2_9093, y1_2_9094, mp_6140);
        self.f_zk_960((x1_2_9093 + (if ((bend_6138 < 0.0) || (1 != 0)) { self.g_FDIR_5766.get() } else { 0 })), y1_2_9094, mp_6140);
    }

    fn f_HAUNCH_965(&self, kd_6186: i64, m1_6187: f64, m2_6188: f64, m3_6189: f64, m4_6190: f64, cx_6191: f64, cy_6192: f64, r_6193: f64, f_6194: f64) {
        let mut x_6195: i64 = 0;
        let mut y_6196: i64 = 0;
        let mut d_6197: f64 = f64::NAN;
        let mut u_6198: f64 = f64::NAN;
        y_6196 = i64f(m::floor((cy_6192 - r_6193)));;
        'l1: while ((y_6196 as f64) <= (cy_6192 + r_6193)) {
            x_6195 = i64f(m::floor((cx_6191 - r_6193)));;
            'l2: while ((x_6195 as f64) <= (cx_6191 + r_6193)) {
                'c2: {
                    u_6198 = ((((x_6195 as f64) + 0.5) - cx_6191) * f_6194);;
                    d_6197 = ((u_6198 * u_6198) + ((((y_6196 as f64) + 0.5) - cy_6192) * (((y_6196 as f64) + 0.5) - cy_6192)));;
                    if (d_6197 > (r_6193 * r_6193)) {
                        break 'c2;
                    }
                    self.f_zk_960(x_6195, y_6196, (if (((d_6197 > ((r_6193 - 1.05) * (r_6193 - 1.05))) && (u_6198 > 0.2)) && ((y_6196 as f64) < (cy_6192 + (r_6193 * 0.6)))) { m2_6188 } else { (if ((((kd_6186 == 1) && ((y_6196 as f64) < (cy_6192 + 1.0))) && ((i32i(i64f(m::floor((((u_6198 * 0.5) + (((y_6196 as f64) - cy_6192) * 0.5)) + 9.0)))) & i32i(1)) != 0)) && (d_6197 < ((r_6193 * r_6193) * 0.7))) { m4_6190 } else { m1_6187 }) }));
                }
                x_6195 = x_6195 + 1;
            }
            y_6196 = y_6196 + 1;
        }
    }

    fn f_HEAD_967(&self, c_6233: &R<S49>, L_6234: &Arr<f64>, x_6235: f64, y_6236: f64, f_6237: f64, view_6238: f64, lid_6239: f64, ear_6240: f64) {
        let mut R_6241: Arr<Sym> = <Arr<Sym>>::u();
        let mut h_6242: i64 = 0;
        let mut w_6243: i64 = 0;
        let mut i_6244: i64 = 0;
        let mut j_6245: i64 = 0;
        let mut ch_6246: f64 = f64::NAN;
        let mut xx_6247: i64 = 0;
        let mut yy_6248: i64 = 0;
        let mut er_6249: i64 = 0;
        let mut x_2_9118: i64 = 0;
        let mut y_2_9119: i64 = 0;
        R_6241 = (if (view_6238 == 1.0) { c_6233.f_.get() } else { (if (view_6238 == 2.0) { c_6233.b_.get() } else { c_6233.s_.get() }) });
        h_6242 = R_6241.len();
        w_6243 = self.st.len(R_6241.get(0));
        er_6249 = (if ((h_6242 == 10) && (w_6243 == 11)) { 2 } else { 3 });
        x_2_9118 = i64f(m::round((x_6235 - ((w_6243 as f64) / 2.0))));;
        y_2_9119 = i64f(m::round(((y_6236 - ((h_6242 as f64) / 2.0)) - 1.0)));;
        j_6245 = 0;;
        'l1: while (j_6245 < h_6242) {
            i_6244 = 0;;
            'l2: while (i_6244 < w_6243) {
                'c2: {
                    ch_6246 = (self.st.code_at(R_6241.get(j_6245), (i_6244 as f64)) - 48.0);;
                    if (ch_6246 < 1.0) {
                        break 'c2;
                    }
                    xx_6247 = (if (f_6237 < 0.0) { ((w_6243 - 1) - i_6244) } else { i_6244 });;
                    yy_6248 = j_6245;;
                    if ((j_6245 < er_6249) && (ear_6240 > 0.35)) {
                        if ((j_6245 < 1) || (((j_6245 == 1) && (er_6249 > 2)) && (ear_6240 > 0.7))) {
                            break 'c2;
                        }
                        if (ear_6240 > 0.7) {
                            xx_6247 = (xx_6247 + ((if (f_6237 < 0.0) { 1 } else { (-1) }) * (if ((i_6244 as f64) < ((w_6243 as f64) / 2.0)) { 1 } else { 0 })));;
                        }
                    }
                    if (((ch_6246 == 5.0) || (ch_6246 == 6.0)) && (lid_6239 > 0.3)) {
                        ch_6246 = (if (lid_6239 > 0.7) { ((if ((R_6241.get((j_6245 + 1))).some() && (((self.st.code_at(R_6241.get((j_6245 + 1)), (i_6244 as f64)) - 48.0) == 5.0) || ((self.st.code_at(R_6241.get((j_6245 + 1)), (i_6244 as f64)) - 48.0) == 6.0))) { 1 } else { 9 }) as f64) } else { (if ((R_6241.get((j_6245 + 1))).some() && ((self.st.code_at(R_6241.get((j_6245 + 1)), (i_6244 as f64)) - 48.0) == 5.0)) { 9.0 } else { ch_6246 }) });;
                    }
                    self.f_zk_960((x_2_9118 + xx_6247), (y_2_9119 + yy_6248), L_6234.getf(ch_6246));
                }
                i_6244 = i_6244 + 1;
            }
            j_6245 = j_6245 + 1;
        }
    }

    fn f_DRAWCAT_968(&self, id_6250: Sym, L_6251: &Arr<f64>, x_6252: f64, y_6253: f64, fs_6254: f64, P_6255: &Ta<f64>, lid_6256: f64, ear_6257: f64, hv_6258: f64, hf_6259: f64, pf_6260: f64, wd_6261: f64, T_6262: f64) {
        let mut c_6263: R<S49> = <R<S49>>::u();
        let mut kd_6264: i64 = 0;
        let mut z_6265: f64 = f64::NAN;
        let mut f_6266: f64 = f64::NAN;
        let mut r_6267: f64 = f64::NAN;
        let mut m1_6268: f64 = f64::NAN;
        let mut m2_6269: f64 = f64::NAN;
        let mut m3_6270: f64 = f64::NAN;
        let mut m4_6271: f64 = f64::NAN;
        let mut sh_6272: f64 = f64::NAN;
        let mut lg_6273: f64 = f64::NAN;
        let mut lf_6274: f64 = f64::NAN;
        let mut th_6275: f64 = f64::NAN;
        let mut hx_6276: f64 = f64::NAN;
        let mut hy_6277: f64 = f64::NAN;
        let mut cx_6278: f64 = f64::NAN;
        let mut cy_6279: f64 = f64::NAN;
        let mut mx_6280: f64 = f64::NAN;
        let mut my_6281: f64 = f64::NAN;
        let mut hdx_6282: f64 = f64::NAN;
        let mut hdy_6283: f64 = f64::NAN;
        let mut rh_6284: f64 = f64::NAN;
        let mut rc_6285: f64 = f64::NAN;
        let mut rm_6286: f64 = f64::NAN;
        let mut bx_6287: f64 = f64::NAN;
        let mut by_6288: f64 = f64::NAN;
        let mut leg_6289: bool = false;
        let mut mp_6290: f64 = f64::NAN;
        let mut ml_6291: f64 = f64::NAN;
        c_6263 = self.g_CATS_5760.dg(id_6250);
        kd_6264 = (if (id_6250 == Sym(72)) { 0 } else { (if (id_6250 == Sym(79)) { 1 } else { 2 }) });
        z_6265 = c_6263.z_.get();
        f_6266 = fs_6254;
        r_6267 = (z_6265 * c_6263.fat_.get());
        m1_6268 = L_6251.get(1);
        m2_6269 = L_6251.get(2);
        m3_6270 = L_6251.get(3);
        m4_6271 = L_6251.get(4);
        sh_6272 = (((c_6263.shag_.get() * z_6265) + (pf_6260 * 0.9)) + (if (wd_6261 > 0.05) { (0.35 * wd_6261) } else { 0.0 }));
        lg_6273 = (9.6 * z_6265);
        lf_6274 = (8.0 * z_6265);
        th_6275 = c_6263.leg_.get();
        hx_6276 = (x_6252 + ((P_6255.get(0) * z_6265) * f_6266));
        hy_6277 = (y_6253 - (P_6255.get(1) * z_6265));
        cx_6278 = (x_6252 + ((P_6255.get(3) * z_6265) * f_6266));
        cy_6279 = (y_6253 - (P_6255.get(4) * z_6265));
        mx_6280 = ((hx_6276 + cx_6278) / 2.0);
        my_6281 = (((hy_6277 + cy_6279) / 2.0) - (P_6255.get(6) * z_6265));
        hdx_6282 = (x_6252 + ((P_6255.get(8) * z_6265) * f_6266));
        hdy_6283 = (y_6253 - ((P_6255.get(9) + c_6263.hy_.get()) * z_6265));
        rh_6284 = (P_6255.get(2) * r_6267);
        rc_6285 = (P_6255.get(5) * r_6267);
        rm_6286 = (P_6255.get(7) * r_6267);
        bx_6287 = (hx_6276 - ((rh_6284 * 0.8) * f_6266));
        by_6288 = (hy_6277 + (rh_6284 * 0.1));
        leg_6289 = (P_6255.get(25) < 0.6);
        mp_6290 = (if (kd_6264 == 2) { m1_6268 } else { m3_6270 });
        ml_6291 = (if (kd_6264 == 0) { m4_6271 } else { m1_6268 });
        self.g_FDIR_5766.set((if (f_6266 < 0.0) { (-1) } else { 1 }));;
        if (kd_6264 == 0) {
            mp_6290 = m4_6271;;
        }
        if (P_6255.get(26) < 0.5) {
            self.f_TAIL_966(&c_6263, kd_6264, &P_6255, m1_6268, m2_6269, m4_6271, bx_6287, by_6288, x_6252, z_6265, f_6266, y_6253, pf_6260, T_6262, wd_6261);
        }
        if leg_6289 {
            self.f_LEG_962_0((hx_6276 + (1.0 * f_6266)), (hy_6277 + 1.0), (x_6252 + ((P_6255.get(16) * z_6265) * f_6266)), (y_6253 - (P_6255.get(17) * z_6265)), lg_6273, (1 * self.g_FDIR_5766.get()), m2_6269, m2_6269, th_6275);
            self.f_LEG_962_1((cx_6278 + (0.8 * f_6266)), (cy_6279 + 1.0), (x_6252 + ((P_6255.get(12) * z_6265) * f_6266)), (y_6253 - (P_6255.get(13) * z_6265)), lf_6274, ((-0.7) * (self.g_FDIR_5766.get() as f64)), m2_6269, m2_6269, th_6275);
        }
        self.f_PART_964(kd_6264, m1_6268, m2_6269, m3_6270, m4_6271, hx_6276, hy_6277, rh_6284, mx_6280, my_6281, rm_6286, 0.0, 0.5, sh_6272, wd_6261, P_6255.get(27), false);
        self.f_PART_964(kd_6264, m1_6268, m2_6269, m3_6270, m4_6271, mx_6280, my_6281, rm_6286, cx_6278, cy_6279, rc_6285, 0.5, 1.0, sh_6272, wd_6261, P_6255.get(27), false);
        self.f_PART_964(kd_6264, m1_6268, m2_6269, m3_6270, m4_6271, cx_6278, cy_6279, (rc_6285 * 0.92), (hdx_6282 - (0.8 * f_6266)), (hdy_6283 + 1.0), (2.5 * r_6267), 1.0, 1.2, (sh_6272 * 0.8), wd_6261, 0.0, true);
        if leg_6289 {
            self.f_LEG_962_2(cx_6278, (cy_6279 + 1.0), (x_6252 + ((P_6255.get(10) * z_6265) * f_6266)), (y_6253 - (P_6255.get(11) * z_6265)), lf_6274, ((-0.7) * (self.g_FDIR_5766.get() as f64)), (if (kd_6264 == 0) { m1_6268 } else { m1_6268 }), mp_6290, 2);
        }
        if (P_6255.get(27) < 0.5) {
            self.f_HAUNCH_965(kd_6264, m1_6268, m2_6269, m3_6270, m4_6271, (hx_6276 + (0.4 * f_6266)), (hy_6277 + 0.7), (P_6255.get(24) * r_6267), f_6266);
        }
        if leg_6289 {
            self.f_LEG_962_2((hx_6276 + ((if (P_6255.get(27) > 0.5) { 1.0 } else { (-0.4) }) * f_6266)), (hy_6277 + 1.6), (x_6252 + ((P_6255.get(14) * z_6265) * f_6266)), (y_6253 - (P_6255.get(15) * z_6265)), (lg_6273 * 0.92), (0.9 * (self.g_FDIR_5766.get() as f64)), m1_6268, mp_6290, 2);
        }
        if (P_6255.get(26) >= 0.5) {
            self.f_TAIL_966(&c_6263, kd_6264, &P_6255, m1_6268, m2_6269, m4_6271, bx_6287, (by_6288 + 1.0), x_6252, z_6265, f_6266, y_6253, pf_6260, T_6262, wd_6261);
        }
        self.f_HEAD_967(&c_6263, &L_6251, hdx_6282, hdy_6283, hf_6259, hv_6258, lid_6256, ear_6257);
    }

    fn f_CATS__987(&self, S_6384: &R<S8>, M_6385: &R<S31>, dt_6386: f64) {
        let l_g_TG_5788 = self.g_TG_5788.sl();
        let mut n_6387: i64 = 0;
        let mut id_6388: Sym = Sym(0);
        let mut a_6389: R<S32> = <R<S32>>::u();
        let mut i_6390: i64 = 0;
        let mut r_6391: i64 = 0;
        let mut z_6392: f64 = f64::NAN;
        let mut q_6393: Arr<f64> = <Arr<f64>>::u();
        let mut u_6394: f64 = f64::NAN;
        let mut s_6395: f64 = f64::NAN;
        let mut T_6396: f64 = f64::NAN;
        let mut W__6397: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6398: f64 = f64::NAN;
        let mut hi_6399: f64 = f64::NAN;
        let mut out_6400: bool = false;
        let mut f_6401: Sym = Sym(0);
        let mut n_2_9165: i64 = 0;
        let mut id_3_9167: Sym = Sym(0);
        let mut a_3_9169: R<S32> = <R<S32>>::u();
        let mut q_2_9171: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9173: i64 = 0;
        let mut i_3_9174: i64 = 0;
        let mut i_4_9175: i64 = 0;
        let mut i_5_9176: i64 = 0;
        let mut u_3_9181: f64 = f64::NAN;
        let mut u_4_9182: f64 = f64::NAN;
        let mut u_5_9183: f64 = f64::NAN;
        let mut u_6_9184: f64 = f64::NAN;
        let mut u_7_9185: f64 = f64::NAN;
        let mut u_8_9186: f64 = f64::NAN;
        let mut u_9_9187: f64 = f64::NAN;
        let mut u_10_9188: f64 = f64::NAN;
        let mut u_11_9189: i64 = 0;
        let mut u_12_9190: f64 = f64::NAN;
        let mut u_13_9191: i64 = 0;
        let mut s_3_9193: f64 = f64::NAN;
        let mut s_4_9194: f64 = f64::NAN;
        let mut s_5_9195: f64 = f64::NAN;
        let mut hi_3_9197: f64 = f64::NAN;
        let mut r_3_9199: f64 = f64::NAN;
        T_6396 = S_6384.T_.get();
        W__6397 = S_6384.P_.get();
        if !S_6384.cl__.get().some() {
            S_6384.cl__.set({ let t0: Arr<f64> = Arr::<f64>::of(vec![0.0, M_6385.d[19].get(), M_6385.d[20].get(), M_6385.d[21].get(), M_6385.d[22].get(), M_6385.d[23].get(), M_6385.d[24].get(), M_6385.d[25].get(), M_6385.d[26].get(), M_6385.d[27].get()]); let t1: Arr<f64> = Arr::<f64>::of(vec![0.0, M_6385.d[28].get(), M_6385.d[29].get(), M_6385.d[30].get(), M_6385.d[31].get(), M_6385.d[32].get(), M_6385.d[33].get(), M_6385.d[34].get(), M_6385.d[35].get(), M_6385.d[36].get()]); let t2: Arr<f64> = Arr::<f64>::of(vec![0.0, M_6385.d[37].get(), M_6385.d[38].get(), M_6385.d[39].get(), M_6385.d[37].get(), M_6385.d[40].get(), M_6385.d[41].get(), M_6385.d[42].get(), M_6385.d[43].get(), M_6385.d[44].get()]); R::new(S29 { d: [JC::new(t0), JC::new(t1), JC::new(t2)], x: Default::default() }) });;
        }
        self.g_CLIM_5761.set(4.3);;
        n_6387 = 0;;
        'l1: while (n_6387 < 3) {
            id_6388 = self.g_IDS_5786.get(n_6387);;
            a_6389 = S_6384.A_.r().dg(id_6388);;
            self.f_THINK_983(&S_6384, &a_6389, n_6387, id_6388, dt_6386);
            z_6392 = self.g_CATS_5760.dg(id_6388).z_.get();;
            q_6393 = self.g_PZ_5758.dg(a_6389.pose_.get());;
            i_6390 = 0;;
            'l2: while (i_6390 < 28) {
                l_g_TG_5788.set(i_6390, q_6393.get(i_6390));;
                i_6390 = i_6390 + 1;
            }
            out_6400 = ((a_6389.x_.get() > 44.0) || (a_6389.sf_.get() > 0.0));;
            wd_6398 = (if out_6400 { S_6384.gst_.get() } else { 0.0 });;
            if (a_6389.md_.get() == 1.0) {
                q_2_9171 = (if ((S_6384.wi_.get() == 5.0) || ((id_6388 == Sym(77)) && (S_6384.wi_.get() == 1.0))) { self.g_PZ_5758.d[5].get() } else { self.g_PZ_5758.d[0].get() });;
                i_2_9173 = 0;;
                'l3: while (i_2_9173 < 28) {
                    l_g_TG_5788.set(i_2_9173, q_2_9171.get(i_2_9173));;
                    i_2_9173 = i_2_9173 + 1;
                }
                i_3_9174 = 0;;
                'l4: while (i_3_9174 < 4) {
                    u_6394 = ((a_6389.ph_.get() + vg(&self.g_LEGO_5797, i_3_9174)) % 1.0);;
                    s_6395 = (if (u_6394 < 0.65) { (3.05 - ((6.1 * u_6394) / 0.65)) } else { ((-3.05) + (6.1 * self.f_smooth01_150_2(((u_6394 - 0.65) / 0.35), 0, 1))) });;
                    hi_6399 = (if (u_6394 < 0.65) { 0.0 } else { ((if ((S_6384.wi_.get() == 10.0) || (S_6384.wi_.get() == 3.0)) { 3.0 } else { 1.8 }) * m::sin(((3.141592653589793 * (u_6394 - 0.65)) / 0.35))) });;
                    r_6391 = (if (i_3_9174 < 2) { (14 + (i_3_9174 * 2)) } else { (6 + (i_3_9174 * 2)) });;
                    l_g_TG_5788.set(r_6391, ((if (i_3_9174 < 2) { (-5.4) } else { 5.2 }) + s_6395));;
                    l_g_TG_5788.set((r_6391 + 1), hi_6399);;
                    i_3_9174 = i_3_9174 + 1;
                }
                {  let t3 = l_g_TG_5788.get(1); let t4 = (t3 + (0.25 * m::sin(((a_6389.ph_.get() * 6.283185307179586) * 2.0)))); l_g_TG_5788.set(1, t4);  };
                {  let t5 = l_g_TG_5788.get(4); let t6 = (t5 - (0.25 * m::sin(((a_6389.ph_.get() * 6.283185307179586) * 2.0)))); l_g_TG_5788.set(4, t6);  };
            }
            s_3_9193 = m::sin(((T_6396 * 1.5) + ((n_6387 * 2) as f64)));;
            {  let t7 = l_g_TG_5788.get(7); let t8 = (t7 + (0.12 * s_3_9193)); l_g_TG_5788.set(7, t8);  };
            f_6401 = a_6389.pose_.get();;
            if (f_6401 == Sym(146)) {
                u_3_9181 = m::sin(((T_6396 * 4.2) + (n_6387 as f64)));;
                {  let t9 = l_g_TG_5788.get(9); let t10 = (t9 + (0.7 * u_3_9181)); l_g_TG_5788.set(9, t10);  };
                {  let t11 = l_g_TG_5788.get(8); let t12 = (t11 + (0.3 * u_3_9181)); l_g_TG_5788.set(8, t12);  };
                {  let t13 = l_g_TG_5788.get(11); let t14 = (t13 + (0.9 * u_3_9181)); l_g_TG_5788.set(11, t14);  };
            } else {
                if (f_6401 == Sym(147)) {
                    u_4_9182 = m::sin((T_6396 * 5.0));;
                    {  let t15 = l_g_TG_5788.get(10); let t16 = (t15 + (1.5 * u_4_9182)); l_g_TG_5788.set(10, t16);  };
                    {  let t17 = l_g_TG_5788.get(11); let t18 = (t17 + (2.0 * u_4_9182)); l_g_TG_5788.set(11, t18);  };
                } else {
                    if (f_6401 == Sym(148)) {
                        u_5_9183 = m::sin((T_6396 * 13.0));;
                        {  let t19 = l_g_TG_5788.get(10); let t20 = (t19 + (1.1 * u_5_9183)); l_g_TG_5788.set(10, t20);  };
                        {  let t21 = l_g_TG_5788.get(11); let t22 = (t21 + (0.5 * u_5_9183)); l_g_TG_5788.set(11, t22);  };
                    } else {
                        if (f_6401 == Sym(149)) {
                            u_6_9184 = m::sin((3.141592653589793 * m::min(1.0, (a_6389.t_.get() / 2.4))));;
                            {  let t23 = l_g_TG_5788.get(4); let t24 = (t23 - (0.7 * u_6_9184)); l_g_TG_5788.set(4, t24);  };
                            {  let t25 = l_g_TG_5788.get(10); let t26 = (t25 + u_6_9184); l_g_TG_5788.set(10, t26);  };
                            {  let t27 = l_g_TG_5788.get(0); let t28 = (t27 - u_6_9184); l_g_TG_5788.set(0, t28);  };
                        }
                    }
                }
            }
            if (a_6389.hv_.get() == 3.0) {
                {  let t29 = l_g_TG_5788.get(9); let t30 = (t29 + 0.8); l_g_TG_5788.set(9, t30);  };
                {  let t31 = l_g_TG_5788.get(8); let t32 = (t31 - 0.5); l_g_TG_5788.set(8, t32);  };
            }
            {  let t33 = a_6389.tk_.get(); let t34 = (t33 - dt_6386); a_6389.tk_.set(t34);  };
            if (a_6389.tk_.get() < 0.0) {
                {  let t35 = (3.5 + (5.0 * self.f_hsh_84_1((i64f(m::floor(T_6396)) + (n_6387 * 7))))); a_6389.tk_.set(t35); };
                a_6389.tw_.set(1.4);;
            }
            a_6389.tw_.set(m::max(0.0, (a_6389.tw_.get() - dt_6386)));;
            u_7_9185 = (if (a_6389.tw_.get() > 0.0) { m::sin(((a_6389.tw_.get() / 1.4) * 3.141592653589793)) } else { 0.0 });;
            s_4_9194 = ((0.8 * m::sin(((T_6396 * 1.2) + ((n_6387 as f64) * 2.1)))) + ((u_7_9185 * 3.0) * m::sin((a_6389.tw_.get() * 9.0))));;
            if (l_g_TG_5788.get(26) < 0.5) {
                {  let t36 = l_g_TG_5788.get(20); let t37 = (t36 + (s_4_9194 * 0.4)); l_g_TG_5788.set(20, t37);  };
                {  let t38 = l_g_TG_5788.get(22); let t39 = (t38 + s_4_9194); l_g_TG_5788.set(22, t39);  };
                {  let t40 = l_g_TG_5788.get(21); let t41 = (t40 + (m::abs(s_4_9194) * 0.3)); l_g_TG_5788.set(21, t41);  };
                {  let t42 = l_g_TG_5788.get(23); let t43 = (t42 + (if (f_6401 == Sym(150)) { 0.0 } else { (s_4_9194 * 0.5) })); l_g_TG_5788.set(23, t43);  };
            } else {
                {  let t44 = l_g_TG_5788.get(22); let t45 = (t44 + ((u_7_9185 * 1.2) * m::sin((a_6389.tw_.get() * 9.0)))); l_g_TG_5788.set(22, t45);  };
            }
            if ((wd_6398 > 0.15) && (l_g_TG_5788.get(26) < 0.5)) {
                u_8_9186 = (wd_6398 * (0.6 + (0.8 * self.f_GU_988(&S_6384, a_6389.x_.get()))));;
                {  let t46 = l_g_TG_5788.get(22); let t47 = (t46 + (((5.0 * u_8_9186) * a_6389.fs_.get()) * (if (((f_6401 == Sym(143)) || (f_6401 == Sym(145))) || (a_6389.md_.get() == 1.0)) { 1.0 } else { 0.4 }))); l_g_TG_5788.set(22, t47);  };
                {  let t48 = l_g_TG_5788.get(23); let t49 = (t48 - (3.0 * u_8_9186)); l_g_TG_5788.set(23, t49);  };
                if (l_g_TG_5788.get(23) < 1.0) {
                    l_g_TG_5788.seti(23, 1);;
                }
                {  let t50 = l_g_TG_5788.get(20); let t51 = (t50 + ((2.0 * u_8_9186) * a_6389.fs_.get())); l_g_TG_5788.set(20, t51);  };
            }
            if (((((a_6389.sf_.get() == 0.0) && (a_6389.x_.get() > 44.0)) && (a_6389.x_.get() < 64.0)) && (a_6389.md_.get() == 0.0)) && (a_6389.fs_.get() > 0.0)) {
                u_9_9187 = ((41.5 - a_6389.x_.get()) / z_6392);;
                i_4_9175 = 18;;
                'l5: while (i_4_9175 < 23) {
                    if (l_g_TG_5788.get(i_4_9175) < u_9_9187) {
                        l_g_TG_5788.set(i_4_9175, u_9_9187);;
                        { let t52 = (i_4_9175 + 1); let t53 = l_g_TG_5788.get(t52); let t54 = (t53 + 0.8); l_g_TG_5788.set(t52, t54);  };
                    }
                    i_4_9175 = (i_4_9175 + 2);;
                }
            }
            r_3_9199 = (1.0 - m::exp(((-dt_6386) * (if (a_6389.md_.get() == 2.0) { 13.0 } else { 5.5 }))));;
            u_10_9188 = (1.0 - m::exp(((-dt_6386) * 24.0)));;
            hi_3_9197 = (1.0 - m::exp(((-dt_6386) * 15.0)));;
            i_5_9176 = 0;;
            'l6: while (i_5_9176 < 28) {
                { let t55 = a_6389.P_.get(); let t56 = i_5_9176; let t57 = t55.get(t56); let t58 = (t57 + ((l_g_TG_5788.get(i_5_9176) - a_6389.P_.r().get(i_5_9176)) * (if (((i_5_9176 > 9) && (i_5_9176 < 18)) && (a_6389.md_.get() == 1.0)) { u_10_9188 } else { (if ((((i_5_9176 > 19) && (i_5_9176 < 24)) || (i_5_9176 == 10)) || (i_5_9176 == 11)) { (if (a_6389.md_.get() == 2.0) { r_3_9199 } else { hi_3_9197 }) } else { r_3_9199 }) }))); t55.set(t56, t58);  };
                i_5_9176 = i_5_9176 + 1;
            }
            {  let t59 = a_6389.bl_.get(); let t60 = (t59 - dt_6386); a_6389.bl_.set(t60);  };
            if (a_6389.bl_.get() < 0.0) {
                {  let t61 = (4.5 + (4.0 * self.f_hsh_84_1((i64f(m::floor((T_6396 * 3.0))) + n_6387)))); a_6389.bl_.set(t61); };
            }
            u_11_9189 = (if (f_6401 == Sym(151)) { (if (S_6384.wi_.get() == 4.0) { (if (a_6389.bl_.get() < 0.9) { 1 } else { 0 }) } else { 1 }) } else { (if (((f_6401 == Sym(150)) && (a_6389.t_.get() > 2.5)) || (f_6401 == Sym(146))) { 1 } else { (if ((((f_6401 == Sym(152)) && ((a_6389.t_.get() % 9.0) > 5.0)) && (S_6384.wi_.get() != 4.0)) && (S_6384.wi_.get() != 11.0)) { 1 } else { (if ((a_6389.bl_.get() < 0.9) && (a_6389.md_.get() < 2.0)) { 1 } else { 0 }) }) }) });;
            {  let t62 = self.f_ap_943_0(a_6389.lid_.get(), u_11_9189, (dt_6386 * 4.0)); a_6389.lid_.set(t62); };
            u_12_9190 = (if (out_6400 && (((((S_6384.wi_.get() == 5.0) || (S_6384.wi_.get() == 9.0)) || (S_6384.wi_.get() == 10.0)) || (S_6384.wi_.get() == 4.0)) || (S_6384.wi_.get() == 11.0))) { 1.0 } else { (if (S_6384.wi_.get() == 4.0) { 0.5 } else { 0.0 }) });;
            {  let t63 = self.f_ap_943_1(a_6389.ear_.get(), u_12_9190, (dt_6386 * 2.5)); a_6389.ear_.set(t63); };
            {  let t64 = self.f_ap_943_1(a_6389.pf_.get(), (if out_6400 { (W__6397.get(11) * (if (id_6388 == Sym(72)) { 0.8 } else { 1.0 })) } else { 0.0 }), (dt_6386 * 0.7)); a_6389.pf_.set(t64); };
            u_13_9191 = (if ((m::abs(a_6389.fs_.get()) < 0.5) || ((a_6389.hf_.get() * a_6389.fs_.get()) < 0.0)) { 1 } else { (if (a_6389.hv_.get() == 2.0) { 2 } else { 0 }) });;
            s_5_9195 = (if (((a_6389.fs_.get() * a_6389.hf_.get()) < 0.0) && (m::abs(a_6389.fs_.get()) > 0.5)) { ((if (a_6389.fs_.get() > 0.0) { 1 } else { (-1) }) as f64) } else { a_6389.hf_.get() });;
            if ((a_6389.hv_.get() == 2.0) && (a_6389.t_.get() < 0.3)) {
                u_13_9191 = 1;;
            }
            if ((((a_6389.hv_.get() == 0.0) && (a_6389.pose_.get() == Sym(143))) && ((a_6389.t_.get() % 7.0) > 5.0)) && (a_6389.md_.get() == 0.0)) {
                u_13_9191 = 1;;
            }
            if ((((S_6384.sno_.get() > 0.4) && (a_6389.md_.get() == 1.0)) && (m::abs((a_6389.x_.get() - a_6389.pr_.get())) > 3.4)) && (((a_6389.x_.get() > 56.0) && (a_6389.sf_.get() == 0.0)) || ((a_6389.sf_.get() == 1.0) && (a_6389.x_.get() < 106.0)))) {
                let _ = S_6384.prt_.get().push(Arr::<f64>::of(vec![a_6389.x_.get(), (self.f_GROUND_970(a_6389.sf_.get(), a_6389.x_.get()) as f64), (1.0 + 1e-7)]));
                a_6389.pr_.set(a_6389.x_.get());;
                if (S_6384.prt_.r().len() > 26) {
                    let _ = S_6384.prt_.r().shift();
                }
            }
            a_6389.dv_.set((u_13_9191 as f64));;
            a_6389.df_.set(s_5_9195);;
            a_6389.dw_.set(wd_6398);;
            n_6387 = n_6387 + 1;
        }
        n_2_9165 = 0;;
        'l7: while (n_2_9165 < 3) {
            id_3_9167 = self.g_DRO_5785.get(n_2_9165);;
            a_3_9169 = S_6384.A_.r().dg(id_3_9167);;
            self.f_DRAWCAT_968(id_3_9167, &S_6384.cl__.r().dg(id_3_9167), a_3_9169.x_.get(), a_3_9169.y_.get(), (if (m::abs(a_3_9169.fs_.get()) < 0.24) { (if (a_3_9169.fs_.get() < 0.0) { (-0.24) } else { 0.24 }) } else { a_3_9169.fs_.get() }), &a_3_9169.P_.get(), a_3_9169.lid_.get(), a_3_9169.ear_.get(), a_3_9169.dv_.get(), a_3_9169.df_.get(), a_3_9169.pf_.get(), a_3_9169.dw_.get(), T_6396);
            n_2_9165 = n_2_9165 + 1;
        }
    }

    fn f_TOWN_999(&self, k_6494: &R<S12>, S_6495: &R<S8>, M_6496: &R<S31>) {
        let mut Q_6497: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6498: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6499: f64 = f64::NAN;
        let mut pg_6500: f64 = f64::NAN;
        let mut i_6501: i64 = 0;
        let mut q_6502: i64 = 0;
        let mut c_6503: Arr<f64> = <Arr<f64>>::u();
        let mut u_6504: f64 = f64::NAN;
        let mut h_6505: f64 = f64::NAN;
        let mut q_3_9232: f64 = f64::NAN;
        Q_6497 = S_6495.W_.get();
        w3_6498 = k_6494.w3_.get();
        dt_6499 = k_6494.dt_.get();
        pg_6500 = S_6495.wi_.get();
        self.g_EDGE__5819.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5820.clone());;
        let _ = self.f_hour_944(&S_6495, w3_6498);
        i_6501 = 0;;
        'l1: while (i_6501 < 12) {
            q_6502 = (if ((i_6501 as f64) == pg_6500) { 1 } else { 0 });;
            { let t0 = S_6495.Ld_.get(); let t1 = i_6501; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6502 as f64) - S_6495.Ld_.r().get(i_6501)), ((-dt_6499) / 12.0), (dt_6499 / 12.0))); t0.set(t1, t3);  };
            { let t4 = S_6495.P_.get(); let t5 = i_6501; let t6 = self.f_smooth01_150_1(S_6495.Ld_.r().get(i_6501), 0.28, 1); t4.set(t5, t6); };
            { let t7 = S_6495.Gd_.get(); let t8 = i_6501; let t9 = t7.get(t8); let t10 = (t9 + self.f_clamp_2_2(((q_6502 as f64) - S_6495.Gd_.r().get(i_6501)), ((-dt_6499) / 18.0), (dt_6499 / 18.0))); t7.set(t8, t10);  };
            { let t11 = S_6495.G_.get(); let t12 = i_6501; let t13 = self.f_smooth01_150_1(S_6495.Gd_.r().get(i_6501), 0.3, 1); t11.set(t12, t13); };
            i_6501 = i_6501 + 1;
        }
        S_6495.sno_.set((S_6495.G_.r().get(3) + (0.5 * S_6495.G_.r().get(10))));;
        k_6494.sa_.set(0.001);;
        {  let t14 = self.f_clamp_2_0(((k_6494.wf_.get() - 0.32) * 2.6), 0, 1); S_6495.wd_.set(t14); };
        S_6495.gst_.set(((S_6495.P_.r().get(5) + (1.2 * S_6495.P_.r().get(4))) + 0.05));;
        {  let t15 = self.f_ap_943_0(S_6495.sht_.get(), (if (S_6495.wi_.get() == 4.0) { 1 } else { 0 }), (dt_6499 / 3.0)); S_6495.sht_.set(t15); };
        c_6503 = S_6495.P_.get();;
        u_6504 = ((((((c_6503.get(1) + c_6503.get(2)) + c_6503.get(8)) + c_6503.get(9)) + c_6503.get(10)) + c_6503.get(4)) + c_6503.get(3));;
        h_6505 = self.f_smooth01_150_0(u_6504, 0.2, 0.9);;
        q_3_9232 = self.f_smooth01_150_0(((u_6504 + c_6503.get(7)) + (c_6503.get(11) * 0.6)), 0.05, 0.8);;
        S_6495.dsc_.r().set(4, (1.0 - q_3_9232));;
        S_6495.dsc_.r().set(0, 74.0);;
        S_6495.dsc_.r().set(1, ((((24.0 * w3_6498[0]) + (34.0 * w3_6498[1])) + (84.0 * w3_6498[2])) + (((h_6505 * 24.0) + (c_6503.get(11) * 5.0)) * w3_6498[1])));;
        { let t16 = S_6495.dsc_.get(); let t17 = ((1.0 - self.f_smooth01_150_0(c_6503.get(7), 0.05, 0.8)) * (1.0 - self.f_smooth01_150_1(u_6504, 0.7, 1))); t16.set(2, t17); };
        { let t18 = S_6495.dsc_.get(); let t19 = (((24 - 1) as f64) + (56.0 * (1.0 - self.f_smooth01_150_1(w3_6498[2], 0.45, 1)))); t18.set(3, t19); };
        self.f_SKYB_989(&S_6495, &M_6496);
        if !false {
            self.f_SKY_990(&S_6495, &M_6496, &Q_6497, S_6495.T_.get());
        }
        self.f_VANE_991(&S_6495, &M_6496, dt_6499);
        self.f_BOATS_992(&S_6495, &M_6496);
        self.f_SHUT_993(&S_6495, &M_6496);
        self.f_CATS__987(&S_6495, &M_6496, dt_6499);
    }

    fn f_anon_939(&self, k_6002: &R<S12>, S_6003: &R<S8>, M_6004: &R<S31>) {
        self.f_TOWN_999(&k_6002, &S_6003, &M_6004);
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
        let mut cx_2_8338: i64 = 0;
        let mut cy_2_8339: i64 = 0;
        let mut col_2_8340: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8343: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8338 = i64f(m::round(cx_4487));;
        cy_2_8339 = i64f(m::round(cy_4488));;
        col_2_8340 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8339 - r_4489));
        y1_4493 = 63.min((cy_2_8339 + r_4489));
        x0_4494 = 0.max((cx_2_8338 - r_4489));
        x1_4495 = 127.min((cx_2_8338 + r_4489));
        R_4496 = (col_2_8340.get(0) * a_4490);
        G_4497 = (col_2_8340.get(1) * a_4490);
        Q_4498 = (col_2_8340.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8338) * (x_4499 - cx_2_8338)) + ((y_4500 - cy_2_8339) * (y_4500 - cy_2_8339)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8343 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8343))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8343))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8343))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_1001(&self, M_6506: &R<S31>) {
        self.g_SKYM_5822.r().setif(M_6506.d[0].get(), 1);;
    }

    fn f_anon_1002(&self, M_6506: &R<S31>) {
        self.g_SKYM_5822.r().setif(M_6506.d[1].get(), 1);;
    }

    fn f_anon_1003(&self, M_6506: &R<S31>) {
        self.g_SKYM_5822.r().setif(M_6506.d[2].get(), 1);;
    }

    fn f_anon_1004(&self, M_6506: &R<S31>) {
        self.g_SKYM_5822.r().setif(M_6506.d[3].get(), 1);;
    }

    fn f_anon_1005(&self, M_6506: &R<S31>) {
        self.g_SKYM_5822.r().setif(M_6506.d[4].get(), 1);;
    }

    fn f_TABLES_1000(&self, M_6506: &R<S31>) {
        let l_g_FGA_5823 = self.g_FGA_5823.sl();
        let l_g_FGF_5824 = self.g_FGF_5824.sl();
        let mut q_6507: Sym = Sym(0);
        let mut x_6508: i64 = 0;
        let mut y_6509: i64 = 0;
        let mut d_6510: f64 = f64::NAN;
        let mut c_6511: Arr<f64> = <Arr<f64>>::u();
        let mut i_6512: f64 = f64::NAN;
        let mut d_3_9236: f64 = f64::NAN;
        let mut d_4_9237: f64 = f64::NAN;
        let mut d_5_9238: f64 = f64::NAN;
        let mut y_2_9240: i64 = 0;
        let mut x_3_9242: i64 = 0;
        self.g_SKYM_5822.set(Ta::<u8>::new(256.0));;
        self.g_RMM_5825.set(Ta::<u8>::new(256.0));;
        self.g_RFM_5826.set(Ta::<u8>::new(256.0));;
        self.g_CATM_5828.set(Ta::<u8>::new(256.0));;
        self.g_PER_5831.set(Ta::<u8>::new(256.0));;
        self.g_WTM_5833.set(Ta::<u8>::new(256.0));;
        self.g_LITC_5832.set(Ta::<f32>::new(768.0));;
        self.f_anon_1001(&M_6506); self.f_anon_1002(&M_6506); self.f_anon_1003(&M_6506); self.f_anon_1004(&M_6506); self.f_anon_1005(&M_6506);
        let t0 = M_6506.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260), Sym(261), Sym(262), Sym(263)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6507 = k_;
                if self.g_PAP_5735.dg(q_6507).some() {
                    i_6512 = M_6506.dg(q_6507);;
                    d_6510 = self.g_DEP_5739.dg(q_6507);;
                    l_g_FGA_5823.setf(i_6512, (if (d_6510 < 0.4) { 0.0 } else { (if (d_6510 < 2.3) { 0.82 } else { (if (d_6510 < 2.95) { 0.6 } else { 0.0 }) }) }));;
                    l_g_FGF_5824.setif(i_6512, (if (d_6510 > 2.95) { 1 } else { 0 }));;
                    if (d_6510 == 3.7) {
                        self.g_CATM_5828.r().setif(i_6512, 1);;
                    }
                    if re_test("^(rm|rmd|rmf|pl|pll|ptp|cus|cul|lmp|lmk|pic|pif)$", &self.st.str(q_6507)) {
                        self.g_RMM_5825.r().setif(i_6512, 1);;
                    }
                    self.g_RFM_5826.r().setif(i_6512, (if re_test("^(rf|rfd|rfl|rfg)$", &self.st.str(q_6507)) { 1 } else { (if re_test("^rf2", &self.st.str(q_6507)) { 2 } else { (if re_test("^(dr[rdl]|pr[rd])$", &self.st.str(q_6507)) { 3 } else { (if re_test("^(slb)$", &self.st.str(q_6507)) { 4 } else { (if re_test("^h\\dr|^h3d$", &self.st.str(q_6507)) { 5 } else { 0 }) }) }) }) }));;
                    self.g_WTM_5833.r().setif(i_6512, (if ((self.g_RFM_5826.r().getif(i_6512) == 1) || (self.g_RFM_5826.r().getif(i_6512) == 2)) { 1 } else { 0 }));;
                    self.g_PER_5831.r().setif(i_6512, (if (d_6510 == 3.7) { 2 } else { (if (d_6510 > 2.95) { 1 } else { (if (d_6510 > 2.3) { 3 } else { 0 }) }) }));;
                    c_6511 = self.f_C_1(&{ let t1 = self.g_PAP_5735.dg(q_6507)._1_.get(); if t1.some() { t1 } else { Arr::of(vec![128.0, 128.0, 128.0]) } });;
                    self.g_LITC_5832.r().setf((i_6512 * 3.0), m::min(255.0, ((c_6511.get(0) * 1.02) + 8.0)));;
                    self.g_LITC_5832.r().setf(((i_6512 * 3.0) + 1.0), (c_6511.get(1) * 0.88));;
                    self.g_LITC_5832.r().setf(((i_6512 * 3.0) + 2.0), (c_6511.get(2) * 0.7));;
                }
        }
        self.g_SNM_5827.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6509 = 0;;
        'l2: while (y_6509 < 64) {
            x_6508 = 0;;
            'l3: while (x_6508 < 128) {
                { let t2 = self.g_SNM_5827.get(); let t3 = ((y_6509 * 128) + x_6508); let t4 = self.f_clamp_2_0((((0.5 + (0.26 * m::sin((((x_6508 as f64) * 0.29) + (2.1 * m::sin(((y_6509 as f64) * 0.8))))))) + (0.2 * m::sin((((y_6509 as f64) * 1.1) + (1.3 * m::sin((((x_6508 as f64) * 0.17) + 2.0))))))) + (0.3 * (self.f_hsh_84_0(((((i32i(x_6508) >> (1 & 31)) as f64) * 1.7) + (((i32i(y_6509) >> (1 & 31)) as f64) * 9.1))) - 0.5))), 0, 1); t2.set(t3, t4); };
                x_6508 = x_6508 + 1;
            }
            y_6509 = y_6509 + 1;
        }
        self.g_LMX_5830.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_2_9240 = 0;;
        'l4: while (y_2_9240 < 64) {
            x_3_9242 = 0;;
            'l5: while (x_3_9242 < 128) {
                d_3_9236 = self.f_clamp_2_0((1.05 - (m::sqrt((((((x_3_9242 - 24) * (x_3_9242 - 24)) as f64) * 0.55) + ((((y_2_9240 - 46) * (y_2_9240 - 46)) as f64) * 1.5))) / 25.0)), 0, 1);;
                d_4_9237 = m::max(d_3_9236, (0.9 * self.f_clamp_2_0((1.05 - (m::sqrt(((((x_3_9242 - 48) * (x_3_9242 - 48)) as f64) + ((((y_2_9240 - 44) * (y_2_9240 - 44)) as f64) * 1.3))) / 15.0)), 0, 1)));;
                d_5_9238 = m::max(d_4_9237, (0.9 * self.f_clamp_2_0((1.1 - (m::sqrt((((((x_3_9242 - 93) * (x_3_9242 - 93)) as f64) * 1.4) + ((((y_2_9240 - 63) * (y_2_9240 - 63)) as f64) * 0.7))) / 17.0)), 0, 1)));;
                self.g_LMX_5830.r().set(((y_2_9240 * 128) + x_3_9242), d_5_9238);;
                x_3_9242 = x_3_9242 + 1;
            }
            y_2_9240 = y_2_9240 + 1;
        }
    }

    fn f_MIX3_946(&self, f_6022: &FnV<dyn Fn(&W, f64, f64) -> Arr<f64> + '_>, S_6023: &R<S8>, w3_6024: [f64; 3]) -> Arr<f64> {
        let mut i_6025: i64 = 0;
        let mut h_6026: i64 = 0;
        let mut r_6027: [f64; 3] = <[f64; 3]>::u();
        let mut c_6028: Arr<f64> = <Arr<f64>>::u();
        let mut s_6029: f64 = f64::NAN;
        let mut w_6030: f64 = f64::NAN;
        r_6027 = [0.1, 0.1, 0.1];
        s_6029 = 1e-7;
        i_6025 = 0;;
        'l1: while (i_6025 < 12) {
            if (S_6023.W_.r().get(i_6025) > 0.02) {
                h_6026 = 0;;
                'l2: while (h_6026 < 3) {
                    'c2: {
                        w_6030 = (S_6023.W_.r().get(i_6025) * vg(&w3_6024, h_6026));;
                        if (w_6030 < 0.01) {
                            break 'c2;
                        }
                        c_6028 = (f_6022.f())(self, (i_6025 as f64), (h_6026 as f64));;
                        {  let t0 = r_6027[0]; let t1 = (t0 + (c_6028.get(0) * w_6030)); r_6027[0] = t1;  };
                        {  let t2 = r_6027[1]; let t3 = (t2 + (c_6028.get(1) * w_6030)); r_6027[1] = t3;  };
                        {  let t4 = r_6027[2]; let t5 = (t4 + (c_6028.get(2) * w_6030)); r_6027[2] = t5;  };
                        s_6029 = (s_6029 + w_6030);;
                    }
                    h_6026 = h_6026 + 1;
                }
            }
            i_6025 = i_6025 + 1;
        }
        return Arr::<f64>::of(vec![(r_6027[0] / s_6029), (r_6027[1] / s_6029), (r_6027[2] / s_6029)]);
    }

    fn f_SCOL_947(&self, k_6031: Sym, S_6032: &R<S8>, w3_6033: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_946(&{ let k_6031 = k_6031.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6034: f64 = a0_; let mut h_6035: f64 = a1_;         return w_.f_C_1(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6034))).atf(h_6035).dg(k_6031));
 } }); FnV::of(r_) }, &S_6032, w3_6033);
    }

    fn f_inZone_140(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7258: i64 = 0;
        let mut y_2_7259: i64 = 0;
        x_2_7258 = x_1314;;
        y_2_7259 = y_1315;;
        return (((((x_2_7258 >= 0) && (y_2_7259 >= 0)) && (x_2_7258 < 128)) && (y_2_7259 < 64)) && (l_g_ZONE_130.geti(((y_2_7259 * 128) + x_2_7258)) == 1));
    }

    fn f_blend_945_0(&self, o_6019: i64, c_6020: [f64; 3], a_6021: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6019; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6020[0] - (l_g_fb_5.geti(o_6019) as f64)) * a_6021)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6019 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6020[1] - (l_g_fb_5.geti((o_6019 + 1)) as f64)) * a_6021)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6019 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6020[2] - (l_g_fb_5.geti((o_6019 + 2)) as f64)) * a_6021)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_STARS_1012(&self, S_6563: &R<S8>, a_6564: f64) {
        let mut i_6565: i64 = 0;
        let mut r_6566: RngF = <RngF>::u();
        let mut x_6567: i64 = 0;
        let mut y_6568: i64 = 0;
        let mut b_6569: f64 = f64::NAN;
        r_6566 = RngF::of(61.0);
        i_6565 = 0;;
        'l1: while (i_6565 < 90) {
            'c1: {
                x_6567 = i64f(m::floor((r_6566.clone().next() * 128.0)));;
                y_6568 = i64f(m::floor((r_6566.clone().next() * 40.0)));;
                b_6569 = r_6566.clone().next();;
                if (((self.f_inZone_140(x_6567, y_6568) && (b_6569 < 0.55)) || (((x_6567 - 74).abs() < 16) && ((y_6568 - 24).abs() < 16))) || !(self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6567, y_6568))) != 0)) {
                    break 'c1;
                }
                self.f_blend_945_0((((y_6568 * 128) + x_6567) * 3), self.g_STC_5837, ((a_6564 * (0.4 + (0.5 * b_6569))) * (0.8 + (0.2 * m::sin(((S_6563.T_.get() * 0.7) + (b_6569 * 40.0)))))));
                if ((((b_6569 > 0.93) && !self.f_inZone_140(x_6567, y_6568)) && (x_6567 < 126)) && (self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0((x_6567 + 1), y_6568))) != 0)) {
                    self.f_blend_945_0(((((y_6568 * 128) + x_6567) + 1) * 3), self.g_STC_5837, (a_6564 * 0.5));
                }
            }
            i_6565 = i_6565 + 1;
        }
    }

    fn f_blend_945_1(&self, o_6019: i64, c_6020: &Arr<f64>, a_6021: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6019; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6020.get(0) - (l_g_fb_5.geti(o_6019) as f64)) * a_6021)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_6019 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6020.get(1) - (l_g_fb_5.geti((o_6019 + 1)) as f64)) * a_6021)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_6019 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6020.get(2) - (l_g_fb_5.geti((o_6019 + 2)) as f64)) * a_6021)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_LOW_953(&self, c_6069: &Arr<f64>, a_6070: f64, x0_6071: i64, y0_6072: i64, rx_6073: i64, ry_6074: i64) {
        let mut x_6075: i64 = 0;
        let mut y_6076: i64 = 0;
        let mut u_6077: f64 = f64::NAN;
        let mut o_6078: i64 = 0;
        y_6076 = 4;;
        'l1: while (y_6076 < 47) {
            x_6075 = 0;; o_6078 = ((y_6076 * 128) * 3);;
            'l2: while (x_6075 < 128) {
                'c2: {
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6075, y_6076))) > 0.3) {
                        break 'c2;
                    }
                    u_6077 = (1.0 - m::sqrt((((((x_6075 - x0_6071) * (x_6075 - x0_6071)) as f64) / ((rx_6073 * rx_6073) as f64)) + ((((y_6076 - y0_6072) * (y_6076 - y0_6072)) as f64) / ((ry_6074 * ry_6074) as f64)))));;
                    if (u_6077 > 0.0) {
                        self.f_blend_945_1(o_6078, &c_6069, (a_6070 * m::min(1.0, (u_6077 * 1.4))));
                    }
                }
                x_6075 = x_6075 + 1; o_6078 = (o_6078 + 3);;
            }
            y_6076 = y_6076 + 1;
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

    fn f_make_595(&self, c_3777: &R<S55>) -> R<S30> {
        let mut f_3778: R<S30> = <R<S30>>::u();
        f_3778 = R::new(S30 { m_: JC::new(<R<S56>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(265)) { 1.0 } else { (if (c_3777.size_.get() == Sym(266)) { 0.66 } else { (if (c_3777.size_.get() == Sym(267)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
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
        let mut i_2_8017: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8017 = (K_3783 - 1);;
        'l2: while (i_2_8017 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8017) * ((i_2_8017 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8017);;
            o_3795.set(i_2_8017, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8017 = i_2_8017 - 1;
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
        let mut j_2_8001: i64 = 0;
        let mut f_2_8002: f64 = f64::NAN;
        let mut g_2_8003: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8002 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8003 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8001 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8002)) + (l_g_NZ_3703.get((a_3745 + j_2_8001)) * f_2_8002)) * (1.0 - g_2_8003)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8002)) + (l_g_NZ_3703.get((b_3746 + j_2_8001)) * f_2_8002)) * g_2_8003));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S30>) {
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
        let mut y_2_8020: i64 = 0;
        let mut y_3_8021: i64 = 0;
        let mut y_4_8022: i64 = 0;
        let mut y_5_8023: i64 = 0;
        let mut y_6_8024: i64 = 0;
        let mut x_3_8026: i64 = 0;
        let mut x_4_8027: i64 = 0;
        let mut x_5_8028: i64 = 0;
        let mut d_3_8030: f64 = f64::NAN;
        let mut c_3_8032: i64 = 0;
        let mut c_4_8033: i64 = 0;
        let mut c_5_8034: i64 = 0;
        let mut b_3_8036: f64 = f64::NAN;
        let mut a_3_8038: f64 = f64::NAN;
        let mut a_4_8039: f64 = f64::NAN;
        let mut i_3_8041: i64 = 0;
        let mut i_4_8042: i64 = 0;
        let mut i_5_8043: i64 = 0;
        let mut p_3_8045: i64 = 0;
        let mut p_4_8046: f64 = f64::NAN;
        let mut j_3_8048: i64 = 0;
        let mut j_4_8049: i64 = 0;
        let mut q_3_8051: i64 = 0;
        let mut q_4_8052: f64 = f64::NAN;
        let mut g_3_8054: i64 = 0;
        let mut g_4_8055: f64 = f64::NAN;
        let mut g_5_8056: f64 = f64::NAN;
        let mut g_6_8057: f64 = f64::NAN;
        let mut g_7_8058: f64 = f64::NAN;
        let mut g_8_8059: f64 = f64::NAN;
        let mut e_3_8061: f64 = f64::NAN;
        let mut e_4_8062: R<S57> = <R<S57>>::u();
        let mut hi_3_8065: f64 = f64::NAN;
        let mut lo_3_8067: f64 = f64::NAN;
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
                g_3_8054 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8054, (a_3813 / d_3816));;
                    H_3822.set(g_3_8054, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8054, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8061 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8061 > 1.01) {
            i_3_8041 = 0;;
            'l5: while (i_3_8041 < A_3821.len()) {
                { let t0 = i_3_8041; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8041) - 0.45) * e_3_8061)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8041; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8041) - 0.4) * e_3_8061)), 0, 1); U_3823.set(t2, t3); };
                i_3_8041 = i_3_8041 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S56 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S57>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8026 = 0;;
        'l6: while (x_3_8026 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8026; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8026; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8020 = 0;;
            'l7: while (y_2_8020 < h_3806) {
                if (A_3821.get(((((y_2_8020 + 1) * s_3807) + x_3_8026) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8026) < 0) {
                        m_3824.ty_.r().seti(x_3_8026, y_2_8020);;
                    }
                    m_3824.by_.r().seti(x_3_8026, y_2_8020);;
                }
                y_2_8020 = y_2_8020 + 1;
            }
            x_3_8026 = x_3_8026 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S57>>::of(vec![]));;
        i_4_8042 = 0;;
        'l8: while (i_4_8042 < 2) {
            c_3_8032 = 0;; y_3_8021 = 1;;
            'l9: while (y_3_8021 <= h_3806) {
                if (A_3821.get(((y_3_8021 * s_3807) + (if (i_4_8042 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8032 = c_3_8032 + 1;
                }
                y_3_8021 = y_3_8021 + 1;
            }
            q_3_8051 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8042; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8032 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8032 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8062 = R::new(S57 { p_: JC::new(Ta::<i32>::new(((q_3_8051 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8051 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8051 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8051 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8062.clone());
            d_3_8030 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8042 * 40) as f64));;
            x_4_8027 = 0;;
            'l10: while (x_4_8027 < q_3_8051) {
                u_3802 = (((x_4_8027 as f64) + 0.5) / (q_3_8051 as f64));;
                j_3_8048 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8027 as f64) * 1.35)))));;
                if (i_4_8042 != 0) {
                    j_3_8048 = ((w_3805 - 1) - j_3_8048);;
                }
                g_4_8055 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8038 = self.f_cl_590_1((m::pow(g_4_8055, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8027 as f64) * 0.17) / sx_3803) + d_3_8030), 3.0) * 2.0) + self.f_nz_591(((((x_4_8027 as f64) * 0.45) / sx_3803) + d_3_8030), 9.0))))), 0.05, 1);;
                a_4_8039 = (1.0 - ((1.0 - a_3_8038) * m::min(1.0, ((x_4_8027 as f64) / 3.0))));;
                b_3_8036 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8027 as f64) * 0.09) / sx_3803) + d_3_8030), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8022 = (h_3806 - 1);;
                'l11: while (y_4_8022 >= 0) {
                    if (A_3821.get(((((y_4_8022 + 1) * s_3807) + j_3_8048) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8022 as f64);;
                        }
                        lo_3826 = (y_4_8022 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8022 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8022 = y_4_8022 - 1;
                }
                if ((x_4_8027 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8027 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8062.m_.r().set(x_4_8027, (0.85 * m::min(1.0, (((x_4_8027 + 1) as f64) / 4.0))));;
                y_5_8023 = 0;;
                'l12: while (y_5_8023 < h_3806) {
                    'c12: {
                        g_5_8056 = (b_3_8036 + ((((y_5_8023 as f64) + 0.5) - b_3_8036) / (if ((y_5_8023 as f64) < b_3_8036) { a_4_8039 } else { (0.2 + (0.8 * a_4_8039)) })));;
                        p_3_8045 = i64f(m::floor(g_5_8056));;
                        if (((p_3_8045 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8045 > (-5))) {
                            p_3_8045 = 0;;
                        }
                        c_4_8033 = ((y_5_8023 * q_3_8051) + x_4_8027);;
                        if ((p_3_8045 < 0) || (p_3_8045 >= h_3806)) {
                            e_4_8062.k_.r().seti(c_4_8033, 0);;
                            break 'c12;
                        }
                        e_4_8062.p_.r().seti(c_4_8033, ((p_3_8045 * w_3805) + j_3_8048));;
                        g_6_8057 = ((0.5 + (self.f_nz_591((((((x_4_8027 as f64) * 0.1) / sx_3803) + ((y_5_8023 as f64) * 0.05)) + d_3_8030), ((((y_5_8023 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8027 as f64) * 0.31) / sx_3803) + d_3_8030), ((((y_5_8023 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8062.k_.get(); let t15 = c_4_8033; let t16 = self.f_cl_590_0((((g_6_8057 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8045 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8062.k_.get(); let t18 = c_4_8033; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8027 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8058 = self.f_cl_590_0((((p_3_8045 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8062.v_.get(); let t22 = c_4_8033; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8058)) + (0.4 * self.f_nz_591(((((x_4_8027 as f64) * 0.13) / sx_3803) + d_3_8030), ((((y_5_8023 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8042 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8023 = y_5_8023 + 1;
                }
                x_4_8027 = x_4_8027 + 1;
            }
            i_4_8042 = i_4_8042 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8043 = 0;;
        'l13: while (i_5_8043 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8043)) {
                y_6_8024 = 0;;
                'l14: while (y_6_8024 < h_3806) {
                    'c14: {
                        x_5_8028 = 0;;
                        'l15: while ((x_5_8028 < w_3805) && (A_3821.get((((y_6_8024 + 1) * s_3807) + (if (i_5_8043 != 0) { (w_3805 - x_5_8028) } else { (x_5_8028 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8024 * w_3805) + (if (i_5_8043 != 0) { ((w_3805 - 1) - x_5_8028) } else { x_5_8028 })), 1);;
                            x_5_8028 = x_5_8028 + 1;
                        }
                        if (x_5_8028 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8049 = 0;;
                        'l16: while ((j_4_8049 < 26) && ((x_5_8028 + j_4_8049) < w_3805)) {
                            c_5_8034 = (if (i_5_8043 != 0) { (((w_3805 - 1) - x_5_8028) - j_4_8049) } else { (x_5_8028 + j_4_8049) });;
                            g_8_8059 = ((0.45 + (self.f_nz_591(((((c_5_8034 as f64) * 0.09) / sx_3803) + ((i_5_8043 * 40) as f64)), ((((y_6_8024 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8034 as f64) * 0.3) / sx_3803), ((((y_6_8024 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8024 * w_3805) + c_5_8034); let t26 = m::max(m_3824.F_.r().get(((y_6_8024 * w_3805) + c_5_8034)), (1.0 - self.f_cl_590_0((((j_4_8049 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8059, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8024 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8034 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8024 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8049 = j_4_8049 + 1;
                        }
                    }
                    y_6_8024 = y_6_8024 + 1;
                }
            }
            i_5_8043 = i_5_8043 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8046 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8052 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8046) + (((v3_3801 - 0.5) * q_4_8052) * 0.4)));;
        lo_3_8067 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8065 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8067 = { let a_ = f_3796.rest_.get(); hi_3_8065 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8067, hi_3_8065))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S30>, w_3831: f64, t_3832: f64) -> R<S30> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S56> = <R<S56>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8068: f64 = f64::NAN;
        let mut p_2_8069: i64 = 0;
        let mut p_3_8070: f64 = f64::NAN;
        let mut p_4_8071: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8072: i64 = 0;
        let mut a_3_8073: f64 = f64::NAN;
        let mut u_2_8074: f64 = f64::NAN;
        let mut u_3_8075: f64 = f64::NAN;
        let mut u_4_8076: f64 = f64::NAN;
        let mut i_3_8078: i64 = 0;
        let mut k_3_8080: f64 = f64::NAN;
        let mut k_4_8081: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8068 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8068 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8068) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8068);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8068);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8068 < 0.004)) {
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
        if ((w_2_8068 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8068 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8072 = 0;;
            'l1: while (a_2_8072 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8072 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8069 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8069 > 0) && ((p_2_8069 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8069) - m_3838.ty_.r().geti(p_2_8069)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8072 = a_2_8072 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8070 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8070) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8070) as f64)) + (((m_3838.by_.r().getif(p_3_8070) - m_3838.ty_.r().getif(p_3_8070)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8073 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8071 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8071 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8078 = 0;;
            'l2: while (i_3_8078 < p_4_8071.len()) {
                'c2: {
                    u_2_8074 = (f_3830.ub_.get() - p_4_8071.at(i_3_8078)[0]);;
                    if (u_2_8074 < 0.0) {
                        break 'c2;
                    }
                    u_3_8075 = ((if (u_2_8074 < 0.07) { (u_2_8074 / 0.07) } else { m::exp(((-(u_2_8074 - 0.07)) * 4.2)) }) * p_4_8071.at(i_3_8078)[1]);;
                    if (u_3_8075 >= a_3_8073) {
                        a_3_8073 = u_3_8075;;
                        {  let t16 = ((if (((i_3_8078 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8078) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8078 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8078 = i_3_8078 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8076 = ((f_3830.ub_.get() - p_4_8071.at(1)[0]) - 0.03);;
                k_3_8080 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8076 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8076 < k_3_8080) { 1.0 } else { m::exp(((-(u_4_8076 - k_3_8080)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8081 = (self.f_cl_590_0(((w_2_8068 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8073 < 0.02) { 1e-9 } else { (a_3_8073 * k_4_8081) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8081)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_949(&self, nm_6036: Sym, S_6037: &R<S8>, w3_6038: [f64; 3]) -> Arr<f64> {
        return self.f_MIX3_946(&{ let nm_6036 = nm_6036.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6039: f64 = a0_; let mut h_6040: f64 = a1_;         return w_.f_C_1(&((w_.g_pal_5737.dg(w_.g_WXN_4055.getf(i_6039))).dg(nm_6036)).getf(h_6040));
 } }); FnV::of(r_) }, &S_6037, w3_6038);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S30>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8098: f64 = f64::NAN;
        let mut u_4_8100: f64 = f64::NAN;
        let mut n_2_8102: i64 = 0;
        let mut n_3_8103: i64 = 0;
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
                n_2_8102 = 0;;
                'l3: while (n_2_8102 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8102), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8102) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8102) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8102) * hw_3877[2])));;
                    n_2_8102 = n_2_8102 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8098 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8098)) + (self.f_lum_601(&b_3886) * u_2_8098)));;
                    n_3_8103 = 0;;
                    'l4: while (n_3_8103 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8103) * (1.0 - u_2_8098)) + (b_3886.get(n_3_8103) * u_2_8098)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8103); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8103))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8103 = n_3_8103 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8100 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8100)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8100)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8100)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S30>, hw_3843: [f64; 3]) {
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
        let mut q_2_8085: f64 = f64::NAN;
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
                    q_2_8085 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8085) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8085 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8085 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8085 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8085) * a_3862) + (H_3849.getf((q_2_8085 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8085 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8085 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8085) * a_3862) + (U_3850.getf((q_2_8085 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8085 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8085 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S30>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S30>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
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
                    n_3911 = m::min((r_3902[2] * m_3897.sy_.get()), ((self.f_gnd_603(&f_3891, (x_3900 + X_3895)) - y_3901) + 1.0));;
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S30>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S30>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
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
        let mut lean_2_8121: f64 = f64::NAN;
        let mut run_2_8122: i64 = 0;
        let mut x_3_8124: i64 = 0;
        let mut k_3_8126: i64 = 0;
        let mut k_4_8127: f64 = f64::NAN;
        let mut k_5_8128: i64 = 0;
        let mut k_6_8129: i64 = 0;
        let mut k_7_8130: i64 = 0;
        let mut y0_3_8132: f64 = f64::NAN;
        let mut g_3_8134: f64 = f64::NAN;
        let mut n_3_8136: f64 = f64::NAN;
        let mut y_3_8139: f64 = f64::NAN;
        let mut y_4_8140: i64 = 0;
        let mut v_3_8142: f64 = f64::NAN;
        let mut v_4_8143: f64 = f64::NAN;
        let mut xx_2_8144: f64 = f64::NAN;
        let mut d_2_8145: i64 = 0;
        let mut i_3_8147: i64 = 0;
        let mut bn_3_8149: i64 = 0;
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
        x_3_8124 = best_3939;;
        k_3_8126 = (x_3_8124 - X_3915);;
        y0_3_8132 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8126) as f64));;
        g_3_8134 = self.f_gnd_603(&f_3914, x_3_8124);;
        f_3914.bx_.set((x_3_8124 as f64));;
        f_3914.by_.set(y0_3_8132);;
        n_3_8136 = (g_3_8134 - y0_3_8132);;
        lean_2_8121 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8142 = 0.0;;
        run_2_8122 = 0;;
        xx_3941 = (x_3_8124 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8139 = (y0_3_8132 - 3.0);;
        'l3: while (y_3_8139 < g_3_8134) {
            if ({ let o_ = run_2_8122; run_2_8122 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8124 as f64))) > (3.0 + (n_3_8136 * 0.2))) { (if (xx_3941 > (x_3_8124 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8127 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8142 = (((d_3928 as f64) * (if (k_4_8127 < 0.3) { 0.2 } else { (if (k_4_8127 < 0.65) { 0.5 } else { (if (k_4_8127 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8121);;
                run_2_8122 = (if ((v_3_8142 * v_3_8142) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8142), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8128 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8139, (if (y_3_8139 < y0_3_8132) { (0.35 + (0.2 * ((y_3_8139 - y0_3_8132) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8128 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8128 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8128) {
                    self.f_put_606(bn_3932, y_3_8139, (if (y_3_8139 < y0_3_8132) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8128 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8139, v_3_8142]);
            y_3_8139 = y_3_8139 + 1.0;
        }
        bn_3_8149 = (if (n_3_8136 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8147 = 0;;
        'l5: while (i_3_8147 < bn_3_8149) {
            'c5: {
                k_6_8129 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8147 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8149 as f64))) * n_3_8136))));;
                if (k_6_8129 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8129)[0];;
                by_3934 = S_3937.at(k_6_8129)[1];;
                d_2_8145 = (if ((i_3_8147 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8145 = (-d_2_8145);;
                }
                len_3935 = m::min(((g_3_8134 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8136)))) as f64));;
                v_4_8143 = ((d_2_8145 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8144 = (bx_3933 + (d_2_8145 as f64));;
                y_4_8140 = 1;;
                'l6: while ((y_4_8140 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8144)), (by_3934 + (y_4_8140 as f64)), (0.72 - ((0.5 * (y_4_8140 as f64)) / len_3935)), &f_3914);
                    k_7_8130 = i64f(m::round(xx_2_8144));;
                    xx_2_8144 = (xx_2_8144 + (v_4_8143 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8144)) - k_7_8130)).abs() > 1) && ((y_4_8140 as f64) < len_3935)) {
                        self.f_put_606((k_7_8130 + d_2_8145), (by_3934 + (y_4_8140 as f64)), (0.66 - ((0.5 * (y_4_8140 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8140 = y_4_8140 + 1;
                }
            }
            i_3_8147 = i_3_8147 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S30>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6852: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6852 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6852; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6852) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6852 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6852 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6852 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6852 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S30>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8157: f64 = f64::NAN;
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
                    q_2_8157 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8157)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8157)), (hb_3965 + ((246.0 - hb_3965) * q_2_8157)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S30>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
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
        let mut e_2_8159: f64 = f64::NAN;
        let mut R_2_8160: f64 = f64::NAN;
        let mut x_3_8163: f64 = f64::NAN;
        let mut x_4_8164: f64 = f64::NAN;
        let mut v_3_8166: f64 = f64::NAN;
        let mut v_4_8167: f64 = f64::NAN;
        let mut v_5_8168: f64 = f64::NAN;
        let mut v_6_8169: f64 = f64::NAN;
        let mut v_7_8170: f64 = f64::NAN;
        let mut v_8_8171: f64 = f64::NAN;
        let mut y_3_8173: f64 = f64::NAN;
        let mut y_4_8174: f64 = f64::NAN;
        let mut E_2_8176: R<S57> = <R<S57>>::u();
        let mut q_2_8177: f64 = f64::NAN;
        let mut p_3_8179: f64 = f64::NAN;
        let mut j_3_8182: f64 = f64::NAN;
        let mut i_3_8186: f64 = f64::NAN;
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
            R_2_8160 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8166 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8160);;
                if (v_3_8166 > 0.0) {
                    v_3_8166 = (v_3_8166 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8166) * v_3_8166)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8173 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8173 < h_3985) && ((y_3_8173 + Y_3987) < f_3974.y1_.get())) && ((y_3_8173 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8173 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8163 = xa_4000;;
            'l4: while (x_3_8163 < xb_4001) {
                'c4: {
                    e_2_8159 = 0.0;;
                    if ((x_3_8163 < 0.0) || (x_3_8163 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8163 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8163 < 0.0) { (((y_3_8173 * L_4006) - 1.0) - x_3_8163) } else { (((y_3_8173 * M_4007) + x_3_8163) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8159 = E_4005.m_.r().getf((if (x_3_8163 < 0.0) { (-1.0 - x_3_8163) } else { (x_3_8163 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8173 * w_3984) + x_3_8163);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8163 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8163));;
                            } else {
                                if (x_3_8163 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8163 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8173 + Y_3987) * bw_3976) + x_3_8163) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8167 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8159 != 0.0) {
                        v_4_8167 = (v_4_8167 + ((E_4005.v_.r().getf(q_3997) - v_4_8167) * e_2_8159));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8163 + 50.0)) * m_3982.gy_.r().getf(y_3_8173));;
                        v_4_8167 = (v_4_8167 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8167))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8168 = ((((i64f(m::floor(((v_4_8167 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8168 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8168 = 7.99;;
                        }
                        k_3996 = (v_5_8168 - ((i32f(v_5_8168) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8168) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8167) | i32i(0));;
                        v_4_8167 = (v_4_8167 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8167 } else { (if (v_4_8167 > 0.68) { ((v_4_8167 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8169 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8169 = (v_6_8169 + ((hz_4010.get(0) - v_6_8169) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8169 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8170 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8170 = (v_7_8170 + ((hz_4010.get(1) - v_7_8170) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8170 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8171 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8171 = (v_8_8171 + ((hz_4010.get(2) - v_8_8171) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8171 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8163 = x_3_8163 + 1.0;
            }
            y_3_8173 = y_3_8173 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8174 = f_3974.y0_.get();;
            'l5: while (y_4_8174 < Y_3987) {
                x_4_8164 = f_3974.x0_.get();;
                'l6: while (x_4_8164 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8179 = (x_4_8164 - (X_3986 as f64));;
                        if ((p_3_8179 < (-L_4006)) || (p_3_8179 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8179 < 0.0) || (p_3_8179 >= w_3984)) {
                            E_2_8176 = m_3982.en_.r().get((if (p_3_8179 < 0.0) { 0 } else { 1 }));;
                            q_2_8177 = (if (p_3_8179 < 0.0) { (-1.0 - p_3_8179) } else { (p_3_8179 - w_3984) });;
                            if ((E_2_8176.k_.r().getf(q_2_8177) * m_3982.a_.r().get(E_2_8176.p_.r().getif(q_2_8177))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8179) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8182 = (((y_4_8174 * bw_3976) + x_4_8164) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8182 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8186 = (((Y_3987 * bw_3976) + x_4_8164) * 3.0);;
                        buf_3975.setif(j_3_8182, buf_3975.getif(i_3_8186));;
                        buf_3975.setif((j_3_8182 + 1.0), buf_3975.getif((i_3_8186 + 1.0)));;
                        buf_3975.setif((j_3_8182 + 2.0), buf_3975.getif((i_3_8186 + 2.0)));;
                    }
                    x_4_8164 = x_4_8164 + 1.0;
                }
                y_4_8174 = y_4_8174 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1014(&self, S_6581: &R<S8>, M_6582: &R<S31>, w3_6583: [f64; 3], T_6584: f64, dt_6585: f64) {
        let l_g_SKYMASK_5849 = self.g_SKYMASK_5849.sl();
        let mut f_6586: R<S30> = <R<S30>>::u();
        let mut x_6587: i64 = 0;
        let mut y_6588: i64 = 0;
        let mut i_6589: i64 = 0;
        let mut j_6590: i64 = 0;
        let mut c_6591: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6586 = { let t0 = S_6581.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S55 { id_: Cell::new(Sym(264)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(44.0), top_: Cell::new(3.0), base_: Cell::new(30.0), ground_: Cell::new(41.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([57.0, 103.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(265)) })); S_6581.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6586, self.f_smooth01_150_3(S_6581.Ld_.r().get(11), 0, 0.45), T_6584);
        {  let t2 = (if (S_6581.dfa_.get().is_nan()) { ((if tr(f_6586.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6581.dfa_.get() + ((if tr(f_6586.on_.get()) { (-dt_6585) } else { dt_6585 }) / 1.5)), 0, 1) }); S_6581.dfa_.set(t2); };
        if !tr(f_6586.on_.get()) {
            return;
        }
        y_6588 = 0;; j_6590 = 0;;
        'l1: while (y_6588 < 44) {
            x_6587 = 0;; i_6589 = self.f_pI_615_0(0, y_6588);;
            'l2: while (x_6587 < 128) {
                l_g_SKYMASK_5849.seti(j_6590, self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(i_6589)));;
                x_6587 = x_6587 + 1; i_6589 = i_6589 + 1; j_6590 = j_6590 + 1;
            }
            y_6588 = y_6588 + 1;
        }
        c_6591 = Arr::of([5.0, 2.0, 1.0, 3.0, 4.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6592: f64 = b0_;         return self.f_PCOL_949(self.st.cat(Sym(269), self.st.num(n_6592)), &S_6581, w3_6583);
 });;
        let _ = c_6591.clone().push(self.f_mix_4(&c_6591.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        self.f_draw_610(&f_6586, &self.g_fb_5, 128.0, 64.0, w3_6583, &Arr::<Arr<f64>>::of(vec![self.f_SCOL_947(Sym(117), &S_6581, w3_6583), self.f_SCOL_947(Sym(105), &S_6581, w3_6583)]), &c_6591, &self.g_SKYMASK_5849);
    }

    fn f_L_DISC_1011(&self, cx_6550: f64, cy_6551: f64, R_6552: f64, c_6553: &Arr<f64>, h_6554: &Arr<f64>, a_6555: f64, moon_6556: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6557: i64 = 0;
        let mut y_6558: i64 = 0;
        let mut d_6559: f64 = f64::NAN;
        let mut o_6560: i64 = 0;
        let mut q_6561: i64 = 0;
        let mut y1_6562: i64 = 0;
        let mut cx_2_9263: i64 = 0;
        let mut cy_2_9264: i64 = 0;
        let mut q_3_9269: f64 = f64::NAN;
        y1_6562 = 47.min(i64f(m::ceil(((cy_6551 + R_6552) + 3.0))));
        cx_2_9263 = i64f(m::round(cx_6550));;
        cy_2_9264 = i64f(m::round(cy_6551));;
        if (a_6555 < 0.02) {
            return;
        }
        y_6558 = 0.max(i64f(m::floor((((cy_2_9264 as f64) - R_6552) - 3.0))));;
        'l1: while (y_6558 <= y1_6562) {
            x_6557 = 0.max(i64f(m::floor((((cx_2_9263 as f64) - R_6552) - 3.0))));;
            'l2: while ((x_6557 as f64) <= m::min(127.0, (((cx_2_9263 as f64) + R_6552) + 3.0))) {
                'c2: {
                    d_6559 = m::sqrt(((((x_6557 - cx_2_9263) * (x_6557 - cx_2_9263)) + ((y_6558 - cy_2_9264) * (y_6558 - cy_2_9264))) as f64));;
                    if ((d_6559 > (R_6552 + 3.0)) || !(self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6557, y_6558))) != 0)) {
                        break 'c2;
                    }
                    o_6560 = (((y_6558 * 128) + x_6557) * 3);;
                    if (d_6559 <= (R_6552 + 0.3)) {
                        self.f_blend_945_1(o_6560, &c_6553, a_6555);
                        if tr(moon_6556) {
                            q_6561 = (if ((((((((((x_6557 - cx_2_9263) + 4) * ((x_6557 - cx_2_9263) + 4)) as f64) * 0.7) + ((((y_6558 - cy_2_9264) + 3) * ((y_6558 - cy_2_9264) + 3)) as f64)) < 11.0) || (((((x_6557 - cx_2_9263) + 6) * ((x_6557 - cx_2_9263) + 6)) + (((y_6558 - cy_2_9264) - 1) * ((y_6558 - cy_2_9264) - 1))) < 5)) || (((((x_6557 - cx_2_9263) - 5) * ((x_6557 - cx_2_9263) - 5)) + (((y_6558 - cy_2_9264) + 6) * ((y_6558 - cy_2_9264) + 6))) < 4)) || (((((((x_6557 - cx_2_9263) - 1) * ((x_6557 - cx_2_9263) - 1)) as f64) * 0.5) + ((((y_6558 - cy_2_9264) - 7) * ((y_6558 - cy_2_9264) - 7)) as f64)) < 3.0)) { 1 } else { 0 });;
                            if (q_6561 != 0) {
                                self.f_blend_945_1(o_6560, &h_6554, ((0.16 * a_6555) * moon_6556));
                            }
                        } else {
                            if (d_6559 < (R_6552 - 3.5)) {
                                self.f_blend_945_1(o_6560, &self.g_WHT_5836, (0.35 * a_6555));
                            }
                        }
                    } else {
                        if (d_6559 <= (R_6552 + 1.8)) {
                            self.f_blend_945_1(o_6560, &h_6554, (a_6555 * 0.62));
                        } else {
                            q_3_9269 = (1.0 - ((0.08 * a_6555) * self.g_S_DAY_5839.get()));;
                            { let t0 = o_6560; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_3_9269); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (o_6560 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_3_9269); l_g_fb_5.set(t3, t5);  };
                        }
                    }
                }
                x_6557 = x_6557 + 1;
            }
            y_6558 = y_6558 + 1;
        }
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6863: i64 = 0;
        let mut y_2_6864: i64 = 0;
        let mut c_2_6865: Arr<f64> = <Arr<f64>>::u();
        x_2_6863 = x_367;;
        y_2_6864 = y_368;;
        if (((((x_2_6863 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6863 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6864 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6864 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6865 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6864 * 128) + x_2_6863) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6865.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6865.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6865.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6865.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6865.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6865.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625_0(&self, x_4203: f64, y_4204: i64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8212: i64 = 0;
        let mut y_2_8213: i64 = 0;
        x_2_8212 = i64f(m::floor(x_4203));;
        y_2_8213 = y_4204;;
        if (((((x_2_8212 >= 0) && (y_2_8213 >= 0)) && (x_2_8212 < 128)) && (y_2_8213 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8212, y_2_8213)) as f64) == m_4205)) {
            self.f_px_20(x_2_8212, y_2_8213, &col_4206, a_4207);
        }
    }

    fn f_SEA_1022(&self, S_6635: &R<S8>, M_6636: &R<S31>, T_6637: f64, hi_6638: &Arr<f64>, dc_6639: &Arr<f64>, w1_6640: f64, w2_6641: f64) {
        let mut i_6642: i64 = 0;
        let mut x_6643: f64 = f64::NAN;
        let mut y_6644: i64 = 0;
        let mut a_6645: f64 = f64::NAN;
        let mut w_6646: f64 = f64::NAN;
        let mut x_3_9295: f64 = f64::NAN;
        let mut y_3_9297: i64 = 0;
        a_6645 = (S_6635.dsc_.r().get(4) * ((0.5 + (0.35 * w1_6640)) + (0.2 * w2_6641)));
        i_6642 = 0;;
        'l1: while (i_6642 < 9) {
            x_6643 = (58.0 + ((((i_6642 * 11) as f64) + (T_6637 * (0.7 + (((i_6642 % 3) as f64) * 0.4)))) % 40.0));;
            y_6644 = (43 + (i_6642 % 5));;
            self.f_pm_625_0(x_6643, y_6644, M_6636.d[5].get(), &hi_6638, 0.4);
            self.f_pm_625_0((x_6643 + 1.0), y_6644, M_6636.d[5].get(), &hi_6638, 0.4);
            if ((S_6635.P_.r().get(4) + S_6635.P_.r().get(5)) > 0.2) {
                self.f_pm_625_0((x_6643 + 2.0), y_6644, M_6636.d[5].get(), &self.g_WHT_5836, 0.6);
            }
            i_6642 = i_6642 + 1;
        }
        if (a_6645 > 0.03) {
            y_3_9297 = 43;;
            'l2: while (y_3_9297 < 49) {
                w_6646 = ((4.0 + (((y_3_9297 - 43) as f64) * 0.8)) + (1.5 * m::sin((((y_3_9297 as f64) * 2.3) + (T_6637 * 1.5)))));;
                x_3_9295 = (-w_6646);;
                'l3: while (x_3_9295 <= w_6646) {
                    self.f_pm_625_0(((74.0 + x_3_9295) + m::sin((((y_3_9297 as f64) * 1.9) - T_6637))), y_3_9297, M_6636.d[5].get(), &dc_6639, a_6645);
                    x_3_9295 = x_3_9295 + 1.0;
                }
                y_3_9297 = y_3_9297 + 1;
            }
        }
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_RIMQ_1008(&self, i_6534: i64) -> bool {
        return ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6534 + 136))) < 4.6) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6534 + 136))) != 4.4));
    }

    fn f_L_SNOW_1007(&self, c_6522: &Arr<f64>, c2_6523: &Arr<f64>, u_6524: f64, sl_6525: bool) {
        let l_g_G0Y_5773 = self.g_G0Y_5773.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6526: i64 = 0;
        let mut y_6527: i64 = 0;
        let mut i_6528: i64 = 0;
        let mut z_6529: i64 = 0;
        let mut a_6530: f64 = f64::NAN;
        let mut o_6531: i64 = 0;
        let mut m_6532: f64 = f64::NAN;
        let mut uu_6533: f64 = f64::NAN;
        let mut m_3_9254: Arr<f64> = <Arr<f64>>::u();
        uu_6533 = (u_6524 * 1.45);
        y_6527 = 9;;
        'l1: while (y_6527 < 64) {
            x_6526 = 0;; i_6528 = self.f_pI_615_0(0, y_6527);; o_6531 = ((y_6527 * 128) * 3);;
            'l2: while (x_6526 < 128) {
                'c2: {
                    z_6529 = self.g_RFM_5826.r().geti(self.g_B_4029.r().geti(i_6528));;
                    if !(z_6529 != 0) {
                        break 'c2;
                    }
                    m_6532 = self.g_SNM_5827.r().get(((y_6527 * 128) + x_6526));;
                    if (z_6529 == 4) {
                        m_6532 = ((m_6532 * 0.5) + ((self.f_smooth01_150_4(x_6526, 104, 122) * 1.2) * (if (y_6527 < 32) { 1.0 } else { 1.2 })));;
                    }
                    if (z_6529 == 3) {
                        m_6532 = ((m_6532 * 0.6) + (if ((y_6527 > 31) && (x_6526 > 40)) { 0.3 } else { 0.0 }));;
                    }
                    a_6530 = ((uu_6533 - m_6532) * 4.0);;
                    if (a_6530 <= 0.0) {
                        break 'c2;
                    }
                    if (a_6530 > 1.0) {
                        a_6530 = 1.0;;
                    }
                    a_6530 = (a_6530 * (if sl_6525 { 0.82 } else { (if ((z_6529 == 1) || (z_6529 == 2)) { 0.93 } else { 0.9 }) }));;
                    m_3_9254 = (if ((((z_6529 == 1) && ((((y_6527 - l_g_G0Y_5773.geti(x_6526)) % 4) == 3) || (y_6527 > 60))) || ((z_6529 == 2) && ((y_6527 % 3) == 1))) || ((z_6529 == 3) && self.f_RIMQ_1008(i_6528))) { c2_6523.clone() } else { c_6522.clone() });;
                    { let t0 = o_6531; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((m_3_9254.get(0) - (l_g_fb_5.geti(o_6531) as f64)) * a_6530)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6531 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((m_3_9254.get(1) - (l_g_fb_5.geti((o_6531 + 1)) as f64)) * a_6530)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6531 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((m_3_9254.get(2) - (l_g_fb_5.geti((o_6531 + 2)) as f64)) * a_6530)); l_g_fb_5.set(t6, t8);  };
                }
                x_6526 = x_6526 + 1; i_6528 = i_6528 + 1; o_6531 = (o_6531 + 3);;
            }
            y_6527 = y_6527 + 1;
        }
    }

    fn f_DRIFT_1009(&self, S_6535: &R<S8>, u_6536: f64, c_6537: &Arr<f64>, c2_6538: &Arr<f64>) {
        let l_g_G0Y_5773 = self.g_G0Y_5773.sl();
        let mut x_6539: i64 = 0;
        let mut y_6540: i64 = 0;
        let mut h_6541: f64 = f64::NAN;
        let mut i_6542: i64 = 0;
        let mut g_6543: i64 = 0;
        let mut h_2_9257: i64 = 0;
        x_6539 = 43;;
        'l1: while (x_6539 < 128) {
            'c1: {
                if ((x_6539 > 87) && (x_6539 < 98)) {
                    break 'c1;
                }
                g_6543 = (if (x_6539 < 88) { l_g_G0Y_5773.geti(x_6539) } else { 47 });;
                h_6541 = ((u_6536 * ((1.3 + (0.9 * m::sin((((x_6539 as f64) * 0.21) + 1.0)))) + (0.7 * m::sin(((x_6539 as f64) * 0.47))))) * (if (x_6539 < 55) { 0.35 } else { (if (x_6539 > 107) { 0.3 } else { 1.0 }) }));;
                h_2_9257 = i64f(m::round(h_6541));;
                y_6540 = (g_6543 - h_2_9257);;
                'l2: while (y_6540 <= (g_6543 + 2)) {
                    'c2: {
                        i_6542 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6539, y_6540));;
                        if (if (self.g_CATM_5828.r().geti(i_6542) != 0) { ((y_6540 < (g_6543 - 1)) || ((y_6540 > g_6543) && (S_6535.wi_.get() != 3.0))) } else { ((y_6540 > g_6543) || (h_2_9257 < 1)) }) {
                            break 'c2;
                        }
                        self.f_blend_945_1((((y_6540 * 128) + x_6539) * 3), &(if (y_6540 == (g_6543 - h_2_9257)) { c_6537.clone() } else { c_6537.clone() }), (0.96 * m::min(1.0, (u_6536 * 2.0))));
                    }
                    y_6540 = y_6540 + 1;
                }
            }
            x_6539 = x_6539 + 1;
        }
    }

    fn f_pd2_648_0(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_PRINTS_1010(&self, S_6544: &R<S8>, dt_6545: f64, c_6546: [f64; 3]) {
        let mut i_6547: i64 = 0;
        let mut p_6548: Arr<f64> = <Arr<f64>>::u();
        let mut a_6549: f64 = f64::NAN;
        i_6547 = (S_6544.prt_.r().len() - 1);;
        'l1: while (i_6547 >= 0) {
            'c1: {
                p_6548 = S_6544.prt_.r().get(i_6547);;
                {  let t0 = p_6548.get(2); let t1 = (t0 - (dt_6545 / 34.0)); p_6548.set(2, t1);  };
                if (p_6548.get(2) <= 0.0) {
                    let _ = S_6544.prt_.r().splice((i_6547 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6549 = (m::min(0.85, (p_6548.get(2) * 1.6)) * self.f_clamp_2_0(S_6544.sno_.get(), 0, 1));;
                self.f_pd2_648_0(p_6548.get(0), ((p_6548.get(1) + 2.0) + ((i32i(i_6547) & i32i(1)) as f64)), 99, c_6546, a_6549);
                self.f_pd2_648_0((p_6548.get(0) + 1.0), ((p_6548.get(1) + 2.0) + ((i32i(i_6547) & i32i(1)) as f64)), 99, c_6546, a_6549);
            }
            i_6547 = i_6547 - 1;
        }
    }

    fn f_SHADOWS_1036(&self, S_6762: &R<S8>, w3_6763: [f64; 3]) {
        let mut i_6764: i64 = 0;
        let mut a_6765: R<S32> = <R<S32>>::u();
        let mut x_6766: i64 = 0;
        let mut y_6767: i64 = 0;
        let mut j_6768: i64 = 0;
        let mut w_6769: i64 = 0;
        let mut al_6770: f64 = f64::NAN;
        let mut xx_6771: i64 = 0;
        al_6770 = ((S_6762.dsc_.r().get(2) * S_6762.dsc_.r().get(4)) * (0.26 + (0.12 * w3_6763[1])));
        if (al_6770 < 0.03) {
            return;
        }
        i_6764 = 0;;
        'l1: while (i_6764 < 3) {
            'c1: {
                a_6765 = S_6762.A_.r().dg(self.g_IDS_5786.get(i_6764));;
                if (((a_6765.sf_.get() == 2.0) || (a_6765.md_.get() == 2.0)) || (a_6765.x_.get() < 44.0)) {
                    break 'c1;
                }
                w_6769 = (if ((self.g_PZ_5758.dg(a_6765.pose_.get())).get(8) > 6.0) { 8 } else { 5 });;
                j_6768 = 1;;
                'l2: while (j_6768 < 6) {
                    y_6767 = (self.f_GROUND_970(a_6765.sf_.get(), a_6765.x_.get()) + j_6768);;
                    x_6766 = (-w_6769);;
                    'l3: while (x_6766 <= (w_6769 - (i32i(j_6768) >> (1 & 31)))) {
                        xx_6771 = i64f(m::round(((a_6765.x_.get() + (x_6766 as f64)) + (((j_6768 as f64) * (a_6765.x_.get() - 74.0)) * 0.05))));
                        if ((((xx_6771 >= 0) && (xx_6771 < 128)) && (y_6767 < 62)) && (self.g_WTM_5833.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(xx_6771, y_6767))) != 0)) {
                            self.f_blend_945_0((((y_6767 * 128) + xx_6771) * 3), self.g_NSL_5838, (al_6770 * (1.0 - ((j_6768 as f64) / 8.0))));
                        }
                        x_6766 = x_6766 + 1;
                    }
                    j_6768 = j_6768 + 1;
                }
            }
            i_6764 = i_6764 + 1;
        }
    }

    fn f_L_POOLS_1023(&self, S_6647: &R<S8>, a_6648: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6649: i64 = 0;
        let mut y_6650: i64 = 0;
        let mut o_6651: i64 = 0;
        let mut q_6652: f64 = f64::NAN;
        let mut d_6653: f64 = f64::NAN;
        let mut p_6654: f64 = f64::NAN;
        p_6654 = (self.f_POOL_978(&S_6647) - 4.0);
        y_6650 = 26;;
        'l1: while (y_6650 < 64) {
            x_6649 = 0;; o_6651 = ((y_6650 * 128) * 3);;
            'l2: while (x_6649 < 128) {
                'c2: {
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6649, y_6650))) < 1.6) || (self.g_RMM_5825.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6649, y_6650))) != 0)) {
                        break 'c2;
                    }
                    d_6653 = m::abs((((x_6649 as f64) - p_6654) + (((y_6650 - 50) as f64) * 0.5)));;
                    q_6652 = (1.0 - (a_6648 * self.f_smooth01_150_2(d_6653, 19, 26)));;
                    { let t0 = o_6651; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6652); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6651 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6652); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6651 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6652 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                }
                x_6649 = x_6649 + 1; o_6651 = (o_6651 + 3);;
            }
            y_6650 = y_6650 + 1;
        }
    }

    fn f_L_GLOSS_1024(&self, S_6655: &R<S8>, u_6656: f64, sky_6657: [f64; 3], T_6658: f64) {
        let mut x_6659: i64 = 0;
        let mut y_6660: i64 = 0;
        let mut i_6661: i64 = 0;
        let mut g_6662: f64 = f64::NAN;
        let mut h_6663: f64 = f64::NAN;
        x_6659 = 0;;
        'l1: while (x_6659 < 128) {
            'c1: {
                h_6663 = self.f_hsh_84_0(((x_6659 as f64) * 2.3));;
                if (h_6663 < 0.45) {
                    break 'c1;
                }
                y_6660 = 52;;
                'l2: while (y_6660 < 62) {
                    'c2: {
                        i_6661 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6659, y_6660));;
                        if (!(self.g_WTM_5833.r().geti(i_6661) != 0) || (((y_6660 < 54) && (x_6659 > 71)) && (x_6659 < 81))) {
                            break 'c2;
                        }
                        g_6662 = m::sin(((((y_6660 as f64) * 0.9) + (h_6663 * 30.0)) + (T_6658 * 0.7)));;
                        if (g_6662 > 0.2) {
                            self.f_blend_945_0((((y_6660 * 128) + x_6659) * 3), sky_6657, ((u_6656 * (g_6662 - 0.2)) * (if ((x_6659 < 52) && (y_6660 > 53)) { 0.3 } else { 0.6 })));
                        }
                    }
                    y_6660 = y_6660 + 1;
                }
            }
            x_6659 = x_6659 + 1;
        }
    }

    fn f_GLARE_1037(&self, S_6772: &R<S8>, a_6773: f64) {
        let mut y_6774: i64 = 0;
        let mut x_6775: i64 = 0;
        let mut q_6776: f64 = f64::NAN;
        let mut i_6777: i64 = 0;
        q_6776 = (10.0 + ((S_6772.T_.get() * 2.2) % 40.0));
        y_6774 = 28;;
        'l1: while (y_6774 < 50) {
            i_6777 = 0;;
            'l2: while (i_6777 < 5) {
                'c2: {
                    if (i_6777 == 2) {
                        break 'c2;
                    }
                    x_6775 = i64f(m::round(((q_6776 + (i_6777 as f64)) - (((y_6774 - 28) as f64) * 0.45))));;
                    if (((x_6775 > 5) && (x_6775 < 38)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6775, y_6774))) < 4.0)) {
                        self.f_blend_945_1((((y_6774 * 128) + x_6775) * 3), &self.g_WHT_5836, a_6773);
                    }
                }
                i_6777 = i_6777 + 1;
            }
            y_6774 = y_6774 + 1;
        }
    }

    fn f_L_RIM_1016(&self, c_6593: &Arr<f64>, u_6594: f64, x0_6595: i64) {
        let mut x_6596: i64 = 0;
        let mut y_6597: i64 = 0;
        let mut i_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut e_6600: i64 = 0;
        y_6597 = 6;;
        'l1: while (y_6597 < 60) {
            x_6596 = 1;; i_6598 = self.f_pI_615_0(1, y_6597);;
            'l2: while (x_6596 < 127) {
                'c2: {
                    d_6599 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6598));;
                    if ((d_6599 < 1.25) || (self.g_RMM_5825.r().geti(self.g_B_4029.r().geti(i_6598)) != 0)) {
                        break 'c2;
                    }
                    e_6600 = (if (x_6596 < x0_6595) { 1 } else { (-1) });;
                    if ((self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6598 + e_6600))) < (d_6599 - 0.25)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6598 - 136))) < (d_6599 - 0.4))) {
                        self.f_blend_945_1((((y_6597 * 128) + x_6596) * 3), &c_6593, (u_6594 * (if (self.g_CATM_5828.r().geti(self.g_B_4029.r().geti(i_6598)) != 0) { 1.0 } else { 0.7 })));
                    }
                }
                x_6596 = x_6596 + 1; i_6598 = i_6598 + 1;
            }
            y_6597 = y_6597 + 1;
        }
    }

    fn f_FLASH_1017(&self, S_6601: &R<S8>, w1_6602: f64) {
        let mut q_6603: f64 = f64::NAN;
        let mut c_6604: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9285: f64 = f64::NAN;
        q_6603 = (if (S_6601.sfr_.get().some() && tr(S_6601.sfr_.r().on_.get())) { (S_6601.sfr_.r().flash_.get() * 0.9) } else { 0.0 });
        q_2_9285 = {  let t0 = S_6601.fsh_.get(); let t1 = (t0 + ((q_6603 - S_6601.fsh_.get()) * m::min(1.0, (S_6601.k_.r().dt_.get() * 8.0)))); S_6601.fsh_.set(t1); t1 };;
        if (q_2_9285 < 0.02) {
            return;
        }
        c_6604 = self.f_C_1(&(if (w1_6602 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 244.0, 255.0]) }));;
        self.f_L_LOW_953(&c_6604, (q_2_9285 * 0.3), 78, 38, 44, 22);
        self.f_L_RIM_1016(&c_6604, (q_2_9285 * 0.62), 78);
    }

    fn f_pd2_648_1(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_BOW_955(&self, v_6086: f64) {
        let mut x_6087: i64 = 0;
        let mut y_6088: i64 = 0;
        let mut u_6089: f64 = f64::NAN;
        y_6088 = 3;;
        'l1: while (y_6088 < 47) {
            x_6087 = 44;;
            'l2: while (x_6087 < 128) {
                u_6089 = (m::sqrt(((((x_6087 - 96) * (x_6087 - 96)) + ((y_6088 - 58) * (y_6088 - 58))) as f64)) - 40.0);;
                if ((u_6089 >= 0.0) && (u_6089 < 7.5)) {
                    self.f_pd2_648_1(x_6087, y_6088, 1.35, self.g_RBC_5740.get(i64f(m::floor((u_6089 / 1.25)))), (v_6086 * 0.6));
                }
                x_6087 = x_6087 + 1;
            }
            y_6088 = y_6088 + 1;
        }
    }

    fn f_RAINBOW_956(&self, S_6090: &R<S8>, w3_6091: [f64; 3], dt_6092: f64) {
        let mut P_6093: Arr<f64> = <Arr<f64>>::u();
        let mut q_6094: bool = false;
        let mut wi_6095: f64 = f64::NAN;
        let mut ok_6096: bool = false;
        P_6093 = S_6090.P_.get();
        wi_6095 = S_6090.wi_.get();
        ok_6096 = ((wi_6095 == 0.0) || (wi_6095 == 6.0));
        if tr(self.g_WET_5733.dg(self.g_WXN_4055.getf(wi_6095))) {
            if (P_6093.getf(wi_6095) > 0.5) {
                S_6090.wet_.set(true);;
            }
        } else {
            if (S_6090.wet_.get() && ((((P_6093.get(2) + P_6093.get(8)) + P_6093.get(9)) + P_6093.get(10)) < 0.15)) {
                S_6090.wet_.set(false);;
                if (((w3_6091[0] > 0.8) && ok_6096) && (S_6090.rbt_.get() < 0.0)) {
                    S_6090.rbt_.set(0.0);;
                }
            }
        }
        if (S_6090.rbt_.get() >= 0.0) {
            {  let t0 = S_6090.rbt_.get(); let t1 = (t0 + dt_6092); S_6090.rbt_.set(t1);  };
            q_6094 = (!ok_6096 || (w3_6091[0] < 0.7));;
            if q_6094 {
                S_6090.rbv_.set(m::max(0.0, (S_6090.rbv_.get() - (dt_6092 * 0.2))));;
            } else {
                {  let t2 = m::min((S_6090.rbv_.get() + (dt_6092 * 0.18)), (self.f_smooth01_150_2(S_6090.rbt_.get(), 0, 6) * (1.0 - self.f_smooth01_150_2(S_6090.rbt_.get(), 80, 90)))); S_6090.rbv_.set(t2); };
            }
            if ((S_6090.rbt_.get() > 91.0) || (q_6094 && (S_6090.rbv_.get() <= 0.0))) {
                S_6090.rbt_.set(-1.0);;
                S_6090.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_955(S_6090.rbv_.get());
            }
        }
    }

    fn f_pd2_648_2(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_BEACON_1021(&self, S_6625: &R<S8>, dk_6626: f64) {
        let mut a_6627: f64 = f64::NAN;
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut q_6630: f64 = f64::NAN;
        let mut p_6631: f64 = f64::NAN;
        let mut c_6632: f64 = f64::NAN;
        let mut i_6633: i64 = 0;
        let mut s_6634: i64 = 0;
        p_6631 = (S_6625.T_.get() * 0.75);
        c_6632 = m::cos(p_6631);
        if (dk_6626 < 0.1) {
            return;
        }
        a_6627 = (dk_6626 * (0.35 + (0.65 * m::max(0.0, m::sin(p_6631)))));;
        self.f_pd2_648_2(83, 33, 1.23, &self.g_W1C_5854, a_6627);
        self.f_pd2_648_2(84, 33, 1.23, &self.g_W1C_5854, a_6627);
        self.f_pd2_648_2(83, 34, 1.23, &self.g_W1C_5854, a_6627);
        self.f_pd2_648_2(84, 34, 1.23, &self.g_W1C_5854, a_6627);
        if (m::sin(p_6631) > 0.0) {
            self.f_warm_652(84.0, 34.0, 8, ((0.22 * dk_6626) * m::sin(p_6631)), &Arr::of(vec![255.0, 224.0, 152.0]));
        }
        s_6634 = (if (c_6632 > 0.0) { 1 } else { (-1) });;
        q_6630 = m::abs(c_6632);;
        i_6633 = 3;;
        'l1: while ((i_6633 as f64) < (34.0 * q_6630)) {
            x_6628 = i64f(m::round((83.5 + ((s_6634 * i_6633) as f64))));;
            if ((x_6628 < 0) || (x_6628 > 127)) {
                break 'l1;
            }
            y_6629 = i64f(m::round((33.5 - ((i_6633 as f64) * 0.07))));;
            'l2: while ((y_6629 as f64) <= (34.0 + ((i_6633 as f64) * 0.07))) {
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6628, y_6629))) < 0.95) {
                    self.f_blend_945_0((((y_6629 * 128) + x_6628) * 3), [255.0, 240.0, 190.0], (((0.34 * dk_6626) * q_6630) * (1.0 - ((i_6633 as f64) / (34.0 * q_6630)))));
                }
                y_6629 = y_6629 + 1;
            }
            i_6633 = i_6633 + 1;
        }
    }

    fn f_pd2_648_3(&self, x_4446: i64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SMOKE_1025(&self, S_6664: &R<S8>, c_6665: &Arr<f64>, a_6666: f64, x0_6667: f64, y0_6668: i64, n_6669: i64, wn_6670: f64, d_6671: f64) {
        let mut j_6672: i64 = 0;
        let mut y_6673: f64 = f64::NAN;
        let mut x_6674: i64 = 0;
        let mut w_6675: f64 = f64::NAN;
        let mut T_6676: f64 = f64::NAN;
        let mut cx_6677: f64 = f64::NAN;
        let mut h_6678: i64 = 0;
        T_6676 = S_6664.T_.get();
        j_6672 = 0;;
        'l1: while (j_6672 < n_6669) {
            y_6673 = ((y0_6668 as f64) - ((j_6672 as f64) * (1.0 - (0.5 * m::min(1.0, (S_6664.gst_.get() * S_6664.gst_.get()))))));;
            cx_6677 = ((x0_6667 + (wn_6670 * m::pow((j_6672 as f64), 1.12))) + ((0.2 + (0.07 * (j_6672 as f64))) * m::sin(((T_6676 * 1.1) - ((j_6672 as f64) * 0.42)))));;
            w_6675 = (0.8 + ((j_6672 as f64) * 0.16));;
            h_6678 = i64f(m::floor(((j_6672 as f64) - (T_6676 * 5.0))));;
            x_6674 = i64f(m::round(((cx_6677 - w_6675) - (self.f_hsh_84_0(((h_6678 as f64) * 1.7)) * 1.2))));;
            'l2: while ((x_6674 as f64) <= ((cx_6677 + w_6675) + (self.f_hsh_84_0(((h_6678 as f64) * 2.9)) * 1.2))) {
                self.f_pd2_648_3(x_6674, y_6673, d_6671, &c_6665, ((a_6666 * (1.0 - ((j_6672 as f64) / (n_6669 as f64)))) * (0.75 + (0.25 * self.f_hsh_84_0((((h_6678 as f64) * 3.1) + (x_6674 as f64)))))));
                x_6674 = x_6674 + 1;
            }
            j_6672 = j_6672 + 1;
        }
    }

    fn f_LAMPT_1019_1(&self, w_6614: f64, h_6615: f64) -> f64 {
        return (if tr(h_6615) { 1.0 } else { (Arr::<f64>::of(vec![0.12, 0.45, 0.85, 0.55, 1.0, 0.1, 0.12, 0.7, 1.0, 0.35, 0.75, 0.3])).getf(w_6614) });
    }

    fn f_L_IN_1006(&self, w_6513: f64, r_6514: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6515: i64 = 0;
        let mut y_6516: i64 = 0;
        let mut o_6517: i64 = 0;
        let mut i_6518: i64 = 0;
        let mut z_6519: i64 = 0;
        let mut q_6520: i64 = 0;
        let mut a_6521: f64 = f64::NAN;
        if ((w_6513 < 0.02) && (r_6514 < 0.02)) {
            return;
        }
        y_6516 = 14;;
        'l1: while (y_6516 < 64) {
            x_6515 = 0;; o_6517 = ((y_6516 * 128) * 3);; i_6518 = self.f_pI_615_0(0, y_6516);;
            'l2: while (x_6515 < 112) {
                'c2: {
                    q_6520 = self.g_B_4029.r().geti(i_6518);;
                    z_6519 = self.g_PER_5831.r().geti(q_6520);;
                    if !(z_6519 != 0) {
                        break 'c2;
                    }
                    if ((self.g_RMM_5825.r().geti(q_6520) != 0) || ((z_6519 == 2) && (x_6515 < 40))) {
                        a_6521 = ((r_6514 * (if (z_6519 == 2) { 0.8 } else { 1.0 })) * ((1.0 - (0.012 * ((x_6515 - 21).abs() as f64))) - (0.008 * ((y_6516 - 30) as f64))));;
                    } else {
                        a_6521 = ((self.g_LMX_5830.r().get(((y_6516 * 128) + x_6515)) * w_6513) * (if ((y_6516 > 53) && (x_6515 < 52)) { 0.7 } else { 1.0 }));;
                    }
                    if (a_6521 < 0.02) {
                        break 'c2;
                    }
                    if (a_6521 > 0.95) {
                        a_6521 = 0.95;;
                    }
                    q_6520 = (q_6520 * 3);;
                    { let t0 = o_6517; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((self.g_LITC_5832.r().get(q_6520) - (l_g_fb_5.geti(o_6517) as f64)) * a_6521)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6517 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((self.g_LITC_5832.r().get((q_6520 + 1)) - (l_g_fb_5.geti((o_6517 + 1)) as f64)) * a_6521)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6517 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((self.g_LITC_5832.r().get((q_6520 + 2)) - (l_g_fb_5.geti((o_6517 + 2)) as f64)) * a_6521)); l_g_fb_5.set(t6, t8);  };
                }
                x_6515 = x_6515 + 1; o_6517 = (o_6517 + 3);; i_6518 = i_6518 + 1;
            }
            y_6516 = y_6516 + 1;
        }
    }

    fn f_RECT_1018_0(&self, m_6605: f64, x0_6606: i64, y0_6607: i64, w_6608: i64, h_6609: i64, c_6610: &Arr<f64>, a_6611: f64) {
        let mut y_6612: i64 = 0;
        let mut x_6613: i64 = 0;
        y_6612 = y0_6607;
        'l1: while (y_6612 < (y0_6607 + h_6609)) {
            x_6613 = x0_6606;
            'l2: while (x_6613 < (x0_6606 + w_6608)) {
                if (((self.g_B_4029.r().geti(self.f_pI_615_0(x_6613, y_6612)) as f64) == m_6605) || (((m_6605 < 0.0) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6613, y_6612))) < 3.2)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6613, y_6612))) > 1.6))) {
                    self.f_blend_945_1((((y_6612 * 128) + x_6613) * 3), &c_6610, a_6611);
                }
                x_6613 = x_6613 + 1;
            }
            y_6612 = y_6612 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_blend_945_2(&self, o_6019: f64, c_6020: &Arr<f64>, a_6021: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_6019; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6020.get(0) - (l_g_fb_5.getif(o_6019) as f64)) * a_6021)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (o_6019 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6020.get(1) - (l_g_fb_5.getif((o_6019 + 1.0)) as f64)) * a_6021)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (o_6019 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6020.get(2) - (l_g_fb_5.getif((o_6019 + 2.0)) as f64)) * a_6021)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_RECT_1018_1(&self, m_6605: i64, x0_6606: f64, y0_6607: f64, w_6608: f64, h_6609: f64, c_6610: &Arr<f64>, a_6611: f64) {
        let mut y_6612: f64 = f64::NAN;
        let mut x_6613: f64 = f64::NAN;
        y_6612 = y0_6607;
        'l1: while (y_6612 < (y0_6607 + h_6609)) {
            x_6613 = x0_6606;
            'l2: while (x_6613 < (x0_6606 + w_6608)) {
                if ((self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612)) == m_6605) || (((m_6605 < 0) && (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612))) < 3.2)) && (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612))) > 1.6))) {
                    self.f_blend_945_2((((y_6612 * 128.0) + x_6613) * 3.0), &c_6610, a_6611);
                }
                x_6613 = x_6613 + 1.0;
            }
            y_6612 = y_6612 + 1.0;
        }
    }

    fn f_RECT_1018_2(&self, m_6605: f64, x0_6606: f64, y0_6607: f64, w_6608: f64, h_6609: f64, c_6610: &Arr<f64>, a_6611: f64) {
        let mut y_6612: f64 = f64::NAN;
        let mut x_6613: f64 = f64::NAN;
        y_6612 = y0_6607;
        'l1: while (y_6612 < (y0_6607 + h_6609)) {
            x_6613 = x0_6606;
            'l2: while (x_6613 < (x0_6606 + w_6608)) {
                if (((self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612)) as f64) == m_6605) || (((m_6605 < 0.0) && (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612))) < 3.2)) && (self.g_DD_4030.r().get(self.g_B_4029.r().getif(self.f_pI_615_1(x_6613, y_6612))) > 1.6))) {
                    self.f_blend_945_2((((y_6612 * 128.0) + x_6613) * 3.0), &c_6610, a_6611);
                }
                x_6613 = x_6613 + 1.0;
            }
            y_6612 = y_6612 + 1.0;
        }
    }

    fn f_LAMPS_1020(&self, k_6616: &R<S12>, S_6617: &R<S8>, M_6618: &R<S31>, dk_6619: f64, fog_6620: f64) {
        let mut i_6621: i64 = 0;
        let mut w_6622: [f64; 4] = <[f64; 4]>::u();
        let mut u_6623: f64 = f64::NAN;
        let mut g_6624: f64 = f64::NAN;
        let mut g_2_9287: i64 = 0;
        let mut g_3_9288: f64 = f64::NAN;
        let mut i_2_9289: i64 = 0;
        let mut w_3_9291: [f64; 4] = <[f64; 4]>::u();
        {  let t0 = self.f_ap_943_1(S_6617.lamp_.get(), self.f_LAMPT_1019_1(S_6617.wi_.get(), S_6617.H_.get()), (k_6616.dt_.get() / 5.0)); S_6617.lamp_.set(t0); };
        u_6623 = S_6617.lamp_.get();;
        g_6624 = (if (S_6617.P_.r().get(4) > 0.1) { (1.0 - ((0.1 * S_6617.P_.r().get(4)) * m::max(0.0, (m::sin((S_6617.T_.get() * 2.1)) * m::sin((S_6617.T_.get() * 0.7)))))) } else { 1.0 });;
        self.f_L_IN_1006((u_6623 * (0.06 + (0.62 * dk_6619))), ((u_6623 * (0.55 + (0.4 * dk_6619))) * g_6624));
        if (u_6623 > 0.2) {
            self.f_RECT_1018_0(M_6618.d[6].get(), 20, 32, 3, 1, &self.g_WHT_5836, u_6623);
            if (dk_6619 > 0.05) {
                self.f_warm_652(21.0, 33.0, 15, ((0.16 * u_6623) * dk_6619), &Arr::of(vec![255.0, 176.0, 80.0]));
            }
        }
        i_6621 = 0;;
        'l1: while (i_6621 < 11) {
            g_2_9287 = (if (S_6617.H_.get() == 0.0) { (if ((self.f_LAMPT_1019_0(S_6617.wi_.get(), 0) > 0.6) && ((i_6621 % 3) != 0)) { 1 } else { 0 }) } else { (if ((((i_6621 * 5) + i64f(m::floor((S_6617.T_.get() / 9.0)))) % 11) == 0) { 0 } else { 1 }) });;
            if (S_6617.lamp_.get() < ((0.5 * (i_6621 as f64)) / 11.0)) {
                g_2_9287 = 0;;
            }
            { let t1 = S_6617.wl_.get(); let t2 = i_6621; let t3 = self.f_ap_943_0(S_6617.wl_.r().get(i_6621), g_2_9287, (k_6616.dt_.get() / 1.4)); t1.set(t2, t3); };
            g_3_9288 = S_6617.wl_.r().get(i_6621);;
            w_6622 = self.g_WINS_5779.get(i_6621);;
            self.f_RECT_1018_1((-1), w_6622[0], w_6622[1], w_6622[2], w_6622[3], &(if (g_3_9288 > 0.02) { self.f_mix_4(&self.g_PCOLH_5858.get(), &self.g_W1C_5854, g_3_9288) } else { self.g_PCOLH_5858.get() }), (if (i_6621 < 4) { 0.9 } else { 0.8 }));
            if ((dk_6619 > 0.05) && (g_3_9288 > 0.05)) {
                self.f_warm_652((w_6622[0] + 1.0), (w_6622[1] + 1.0), 6, ((0.12 * g_3_9288) * dk_6619), &Arr::of(vec![255.0, 168.0, 72.0]));
            }
            i_6621 = i_6621 + 1;
        }
        if (dk_6619 > 0.05) {
            i_2_9289 = 0;;
            'l2: while (i_2_9289 < 3) {
                w_3_9291 = self.g_CWN_5855.get(i_2_9289);;
                self.f_RECT_1018_2(M_6618.d[7].get(), w_3_9291[0], w_3_9291[1], w_3_9291[2], w_3_9291[3], &self.g_W1C_5854, ((0.75 * dk_6619) * (1.0 - (0.6 * fog_6620))));
                i_2_9289 = i_2_9289 + 1;
            }
        }
        if (dk_6619 > 0.05) {
            self.f_warm_652(93.0, 63.0, 13, ((0.3 * u_6623) * dk_6619), &Arr::of(vec![255.0, 152.0, 56.0]));
        }
    }

    fn f_L_PATCH_954(&self, cx_6079: i64, cy_6080: i64, c_6081: &Arr<f64>, a_6082: f64) {
        let mut x_6083: i64 = 0;
        let mut y_6084: i64 = 0;
        let mut u_6085: f64 = f64::NAN;
        y_6084 = 0;;
        'l1: while (y_6084 < 46) {
            x_6083 = (cx_6079 - 26);;
            'l2: while (x_6083 < (cx_6079 + 26)) {
                u_6085 = (1.0 - (((((x_6083 - cx_6079) * (x_6083 - cx_6079)) as f64) + ((((y_6084 - cy_6080) * (y_6084 - cy_6080)) as f64) * 1.6)) / 640.0));;
                if ((u_6085 > 0.0) && (self.g_SKYM_5822.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6083, y_6084))) != 0)) {
                    self.f_blend_945_1((((y_6084 * 128) + x_6083) * 3), &c_6081, ((a_6082 * u_6085) * u_6085));
                }
                x_6083 = x_6083 + 1;
            }
            y_6084 = y_6084 + 1;
        }
    }

    fn f_L_FOG_1013(&self, c_6570: [f64; 3], v_6571: f64, T_6572: f64) {
        let l_g_FGS_5829 = self.g_FGS_5829.sl();
        let l_g_FGF_5824 = self.g_FGF_5824.sl();
        let l_g_FGA_5823 = self.g_FGA_5823.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6573: i64 = 0;
        let mut y_6574: i64 = 0;
        let mut i_6575: i64 = 0;
        let mut o_6576: i64 = 0;
        let mut a_6577: f64 = f64::NAN;
        let mut q_6578: i64 = 0;
        let mut up_6579: f64 = f64::NAN;
        let mut lv_6580: f64 = f64::NAN;
        let mut x_2_9273: i64 = 0;
        let mut a_2_9277: f64 = f64::NAN;
        lv_6580 = (45.5 + (2.6 * m::sin(((T_6572 * 0.23) + 0.6))));
        x_6573 = 0;;
        'l1: while (x_6573 < 128) {
            { let t0 = x_6573; let t1 = (((1.8 * m::sin((((x_6573 as f64) * 0.07) + (T_6572 * 0.3)))) + (1.1 * m::sin((((x_6573 as f64) * 0.15) - (T_6572 * 0.23))))) + (0.6 * self.f_torn_737((((x_6573 as f64) * 0.2) + (T_6572 * 0.6))))); l_g_FGS_5829.set(t0, t1); };
            x_6573 = x_6573 + 1;
        }
        y_6574 = 0;; o_6576 = 0;;
        'l2: while (y_6574 < 64) {
            x_2_9273 = 0;; i_6575 = self.f_pI_615_0(0, y_6574);;
            'l3: while (x_2_9273 < 128) {
                'c3: {
                    q_6578 = self.g_B_4029.r().geti(i_6575);;
                    if (l_g_FGF_5824.geti(q_6578) != 0) {
                        up_6579 = (((((y_6574 as f64) - lv_6580) + l_g_FGS_5829.get(x_2_9273)) + ((if (x_2_9273 > 98) { 3 } else { 0 }) as f64)) / 6.0);;
                        a_6577 = (if (up_6579 < 0.0) { 0.0 } else { (if (up_6579 > 1.0) { 1.0 } else { ((up_6579 * up_6579) * (3.0 - (2.0 * up_6579))) }) });;
                        a_2_9277 = (0.1 + (0.84 * a_6577));;
                        if ((self.g_RMM_5825.r().geti(q_6578) != 0) || (((x_2_9273 < 38) && (x_2_9273 > 5)) && (self.g_CATM_5828.r().geti(q_6578) != 0))) {
                            a_2_9277 = (a_2_9277 * 0.45);;
                        }
                    } else {
                        a_2_9277 = l_g_FGA_5823.get(q_6578);;
                        if (a_2_9277 == 0.0) {
                            break 'c3;
                        }
                        if ((y_6574 as f64) > (lv_6580 - 5.0)) {
                            a_2_9277 = m::min(0.96, (a_2_9277 + ((((y_6574 as f64) - lv_6580) + 5.0) * 0.04)));;
                        }
                    }
                    a_2_9277 = (a_2_9277 * v_6571);;
                    { let t2 = o_6576; let t3 = l_g_fb_5.geti(t2); let t4 = ((t3 as f64) + ((c_6570[0] - (l_g_fb_5.geti(o_6576) as f64)) * a_2_9277)); l_g_fb_5.set(t2, t4);  };
                    { let t5 = (o_6576 + 1); let t6 = l_g_fb_5.geti(t5); let t7 = ((t6 as f64) + ((c_6570[1] - (l_g_fb_5.geti((o_6576 + 1)) as f64)) * a_2_9277)); l_g_fb_5.set(t5, t7);  };
                    { let t8 = (o_6576 + 2); let t9 = l_g_fb_5.geti(t8); let t10 = ((t9 as f64) + ((c_6570[2] - (l_g_fb_5.geti((o_6576 + 2)) as f64)) * a_2_9277)); l_g_fb_5.set(t8, t10);  };
                }
                x_2_9273 = x_2_9273 + 1; i_6575 = i_6575 + 1; o_6576 = (o_6576 + 3);;
            }
            y_6574 = y_6574 + 1;
        }
    }

    fn f_pd2_648_4(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_BDR_996(&self, R_6461: &Arr<Sym>, pal_6462: &R<S58>, x_6463: f64, y_6464: f64, f_6465: i64, sc_6466: [f64; 3]) {
        let mut i_6467: i64 = 0;
        let mut j_6468: i64 = 0;
        let mut r_6469: Sym = Sym(0);
        let mut n_6470: i64 = 0;
        let mut c_6471: [f64; 3] = <[f64; 3]>::u();
        let mut x_2_9222: i64 = 0;
        let mut y_2_9223: i64 = 0;
        x_2_9222 = i64f(m::round(x_6463));;
        y_2_9223 = i64f(m::round(y_6464));;
        j_6468 = 0;;
        'l1: while (j_6468 < R_6461.len()) {
            r_6469 = R_6461.get(j_6468);; n_6470 = self.st.len(r_6469);; i_6467 = 0;;
            'l2: while (i_6467 < n_6470) {
                c_6471 = pal_6462.dg(self.st.char_at(r_6469, ((if (f_6465 < 0) { i_6467 } else { ((n_6470 - 1) - i_6467) }) as f64)));;
                if c_6471.some() {
                    self.f_pd2_648_4((x_2_9222 + i_6467), (y_2_9223 + j_6468), 99, [(c_6471[0] * sc_6466[0]), (c_6471[1] * sc_6466[1]), (c_6471[2] * sc_6466[2])], 1);
                }
                i_6467 = i_6467 + 1;
            }
            j_6468 = j_6468 + 1;
        }
    }

    fn f_BIRD_997(&self, S_6472: &R<S8>, b_6473: &R<S27>, want_6474: bool, dt_6475: f64, sc_6476: [f64; 3], pals_6477: &R<S58>, px__6478: f64, py__6479: f64, owl_6480: bool) {
        let mut u_6481: f64 = f64::NAN;
        let mut x_6482: f64 = f64::NAN;
        let mut y_6483: f64 = f64::NAN;
        let mut fr_6484: f64 = f64::NAN;
        let mut u_2_9228: f64 = f64::NAN;
        if (b_6473.st_.get() == 0.0) {
            {  let t0 = b_6473.t_.get(); let t1 = (t0 + dt_6475); b_6473.t_.set(t1);  };
            if (want_6474 && (b_6473.t_.get() > b_6473.w_.get())) {
                b_6473.st_.set(1.0);;
                b_6473.u_.set(0.0);;
            }
            return;
        }
        if (b_6473.st_.get() == 1.0) {
            {  let t2 = b_6473.u_.get(); let t3 = (t2 + (dt_6475 / 2.6)); b_6473.u_.set(t3);  };
            u_6481 = m::min(1.0, b_6473.u_.get());;
            x_6482 = (px__6478 + (((b_6473.fx_.get() - px__6478) * (1.0 - u_6481)) * (1.0 - (u_6481 * 0.2))));;
            y_6483 = ((py__6479 + (((b_6473.fy_.get() - py__6479) * (1.0 - u_6481)) * (1.0 - u_6481))) - ((5.0 * m::sin((3.141592653589793 * u_6481))) * u_6481));;
            if (u_6481 >= 1.0) {
                b_6473.st_.set(2.0);;
                b_6473.t_.set(0.0);;
            }
        } else {
            if (b_6473.st_.get() == 2.0) {
                {  let t4 = b_6473.t_.get(); let t5 = (t4 + dt_6475); b_6473.t_.set(t5);  };
                x_6482 = px__6478;;
                y_6483 = py__6479;;
                if (!want_6474 || (b_6473.t_.get() > b_6473.s_.get())) {
                    b_6473.st_.set(3.0);;
                    b_6473.u_.set(0.0);;
                }
            } else {
                {  let t6 = b_6473.u_.get(); let t7 = (t6 + (dt_6475 / 2.8)); b_6473.u_.set(t7);  };
                u_2_9228 = b_6473.u_.get();;
                x_6482 = (px__6478 + (((b_6473.ox_.get() - px__6478) * u_2_9228) * (0.4 + (0.6 * u_2_9228))));;
                y_6483 = (py__6479 + ((b_6473.oy_.get() - py__6479) * m::pow(u_2_9228, 0.8)));;
                if (u_2_9228 >= 1.0) {
                    b_6473.st_.set(0.0);;
                    b_6473.t_.set(0.0);;
                    return;
                }
            }
        }
        if (b_6473.st_.get() == 2.0) {
            if owl_6480 {
                self.f_BDR_996(&self.g_OWS_5814, &pals_6477, x_6482, y_6483, 1, sc_6476);
            } else {
                self.f_BDR_996(&(if (!owl_6480 && ((b_6473.t_.get() % (3.1 + b_6473.n_.get())) < 0.9)) { self.g_PGP_5811.clone() } else { self.g_PGS_5810.clone() }), &pals_6477, x_6482, y_6483, (if (b_6473.n_.get() == 1.0) { 1 } else { (-1) }), sc_6476);
            }
            return;
        }
        fr_6484 = vg(&([0.0, 1.0, 2.0, 1.0]), (i32i(i64f(m::floor((((S_6472.T_.get() * 2.9) + (b_6473.n_.get() * 0.3)) * 4.0)))) & i32i(3)));;
        if owl_6480 {
            fr_6484 = (if (((b_6473.st_.get() == 1.0) && (b_6473.u_.get() > 0.35)) && (b_6473.u_.get() < 0.85)) { 1.0 } else { vg(&([0.0, 1.0, 2.0, 1.0]), (i32i(i64f(m::floor(((S_6472.T_.get() * 1.8) * 4.0)))) & i32i(3))) });;
        }
        self.f_BDR_996(&(if owl_6480 { self.g_OWF_5815.getf(fr_6484) } else { self.g_PGF_5812.getf(fr_6484) }), &pals_6477, (x_6482 - ((if owl_6480 { 4 } else { 0 }) as f64)), (y_6483 + ((if owl_6480 { 1 } else { 0 }) as f64)), (if (if (b_6473.st_.get() == 1.0) { (b_6473.fx_.get() > px__6478) } else { (b_6473.ox_.get() < px__6478) }) { 1 } else { (-1) }), sc_6476);
    }

    fn f_BIRDS_998(&self, S_6485: &R<S8>, dt_6486: f64, sc_6487: [f64; 3], w3_6488: [f64; 3]) {
        let mut i_6489: i64 = 0;
        let mut b_6490: R<S27> = <R<S27>>::u();
        let mut kx_6491: R<S32> = <R<S32>>::u();
        let mut w_6492: bool = false;
        let mut P__6493: Arr<R<S58>> = <Arr<R<S58>>>::u();
        let mut w_2_9230: bool = false;
        kx_6491 = S_6485.A_.r().d[1].get();
        w_6492 = ((((S_6485.wi_.get() == 1.0) && (S_6485.P_.r().get(1) > 0.5)) && (S_6485.H_.get() < 2.0)) && !(kx_6491.sf_.get() == 2.0));
        P__6493 = Arr::<R<S58>>::of(vec![self.g_PIG_5807.clone(), self.g_PIH_5808.clone(), self.g_PII_5809.clone()]);
        i_6489 = 0;;
        'l1: while (i_6489 < 3) {
            self.f_BIRD_997(&S_6485, &S_6485.pg_.r().get(i_6489), w_6492, dt_6486, sc_6487, &P__6493.get(i_6489), vg(&([105.0, 113.0, 119.0]), i_6489), vg(&([24.0, 24.0, 16.0]), i_6489), false);
            i_6489 = i_6489 + 1;
        }
        w_2_9230 = (((((S_6485.H_.get() == 2.0) && ((S_6485.wi_.get() == 0.0) || (S_6485.wi_.get() == 6.0))) && (S_6485.P_.r().getf(S_6485.wi_.get()) > 0.5)) && (kx_6491.sf_.get() != 2.0)) && !((kx_6491.md_.get() == 2.0) && (kx_6491.ls_.get() == 2.0)));;
        b_6490 = S_6485.owl_.get();;
        self.f_BIRD_997(&S_6485, &b_6490, w_2_9230, dt_6486, [1.0, 1.0, 1.02], &self.g_OWP_5813, 110.0, 20.0, true);
    }

    fn f_pd2_648_5(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_SPL_958(&self, S_6105: &R<S8>, dt_6106: f64, hi_6107: &Arr<f64>) {
        let mut i_6108: i64 = 0;
        let mut q_6109: R<S25> = <R<S25>>::u();
        i_6108 = (S_6105.sp2_.r().len() - 1);;
        'l1: while (i_6108 >= 0) {
            'c1: {
                q_6109 = S_6105.sp2_.r().get(i_6108);;
                {  let t0 = q_6109.t_.get(); let t1 = (t0 + dt_6106); q_6109.t_.set(t1);  };
                {  let t2 = q_6109.vy_.get(); let t3 = (t2 + (70.0 * dt_6106)); q_6109.vy_.set(t3);  };
                {  let t4 = q_6109.x_.get(); let t5 = (t4 + (q_6109.vx_.get() * dt_6106)); q_6109.x_.set(t5);  };
                {  let t6 = q_6109.y_.get(); let t7 = (t6 + (q_6109.vy_.get() * dt_6106)); q_6109.y_.set(t7);  };
                if ((q_6109.t_.get() > 1.3) || (q_6109.y_.get() > { let t8 = q_6109.g_.get(); if tr(t8) { t8 } else { 57.0 } })) {
                    let _ = S_6105.sp2_.r().splice((i_6108 as f64), 1.0, vec![]);
                    break 'c1;
                }
                self.f_pd2_648_5(q_6109.x_.get(), q_6109.y_.get(), 99, &{ let t9 = q_6109.c_.get(); if t9.some() { t9 } else { hi_6107.clone() } }, (1.0 - (q_6109.t_.get() * 0.6)));
                if q_6109.c_.get().some() {
                    self.f_pd2_648_5((q_6109.x_.get() + 1.0), q_6109.y_.get(), 99, &q_6109.c_.get(), (0.9 - (q_6109.t_.get() * 0.6)));
                }
            }
            i_6108 = i_6108 - 1;
        }
    }

    fn f_F_GUT_1030(&self, S_6709: &R<S8>, dt_6710: f64, a_6711: f64, hi_6712: &Arr<f64>) {
        let mut s_6713: [f64; 4] = <[f64; 4]>::u();
        let mut n_6714: i64 = 0;
        let mut y_6715: f64 = f64::NAN;
        let mut x_6716: f64 = f64::NAN;
        let mut u_6717: f64 = f64::NAN;
        let mut T_6718: f64 = f64::NAN;
        let mut y1_6719: f64 = f64::NAN;
        let mut N_6720: i64 = 0;
        let mut n_2_9325: i64 = 0;
        let mut y_3_9329: i64 = 0;
        let mut u_3_9331: f64 = f64::NAN;
        let mut x_3_9333: i64 = 0;
        let mut x_4_9334: i64 = 0;
        T_6718 = S_6709.T_.get();
        N_6720 = (if (a_6711 > 0.6) { 6 } else { 3 });
        n_6714 = 0;;
        'l1: while (n_6714 < N_6720) {
            'c1: {
                if ((n_6714 == 3) || (n_6714 == 5)) {
                    break 'c1;
                }
                s_6713 = self.g_SPT_5868.get(n_6714);;
                y1_6719 = s_6713[3];;
                y_6715 = s_6713[1];;
                'l2: while (y_6715 < y1_6719) {
                    'c2: {
                        u_6717 = (((((y_6715 - (T_6718 * 52.0)) + ((n_6714 * 7) as f64)) % 11.0) + 11.0) % 11.0);;
                        if (u_6717 > ((9.0 * a_6711) + 1.0)) {
                            break 'c2;
                        }
                        x_6716 = (s_6713[0] + (s_6713[2] * (i64f(m::round(m::sqrt(((y_6715 - s_6713[1]) / 5.0)))) as f64)));;
                        self.f_pd2_648_5(x_6716, y_6715, 99, &hi_6712, 0.9);
                        if (u_6717 < (6.0 * a_6711)) {
                            self.f_pd2_648_5((x_6716 + { let t0 = s_6713[2]; if tr(t0) { t0 } else { 1.0 } }), y_6715, 99, &hi_6712, 0.55);
                        }
                    }
                    y_6715 = y_6715 + 1.0;
                }
                if ((y1_6719 < 60.0) && (self.f_rU_134() < ((dt_6710 * 9.0) * a_6711))) {
                    let _ = S_6709.sp2_.get().push({ let t1: f64 = (s_6713[0] + (s_6713[2] * m::sqrt(((y1_6719 - s_6713[1]) / 5.0)))); let t2: f64 = (y1_6719 - 1.0); let t3: f64 = self.f_rR_135_0((-12), 12); let t4: f64 = self.f_rR_135_0((-22), (-8)); let t5: f64 = 1e-7; let t6: f64 = y1_6719; R::new(S25 { x_: Cell::new(t1), y_: Cell::new(t2), vx_: Cell::new(t3), vy_: Cell::new(t4), t_: Cell::new(t5), c_: JC::new(<Arr<f64>>::u()), g_: Cell::new(t6) }) });
                }
            }
            n_6714 = n_6714 + 1;
        }
        n_2_9325 = 0;;
        'l3: while (n_2_9325 < 16) {
            'c3: {
                x_3_9333 = ((3 + (n_2_9325 * 8)) + ((i32i(n_2_9325) & i32i(1)) * 3));;
                if ((x_3_9333 > 126) || ((x_3_9333 > 87) && (x_3_9333 < 99))) {
                    break 'c3;
                }
                y_3_9329 = 53;;
                'l4: while (y_3_9329 < 62) {
                    u_3_9331 = ((((((y_3_9329 as f64) - (T_6718 * ((13 + ((n_2_9325 % 3) * 4)) as f64))) + ((n_2_9325 * 5) as f64)) % 9.0) + 9.0) % 9.0);;
                    if (u_3_9331 < (1.2 + (4.5 * a_6711))) {
                        self.f_pd2_648_2((x_3_9333 + (i32i((i32i(y_3_9329) >> (2 & 31))) & i32i(1))), y_3_9329, 4.05, &hi_6712, ((if (x_3_9333 < 52) { 0.3 } else { 0.62 }) * m::min(1.0, (a_6711 * 1.4))));
                    }
                    y_3_9329 = y_3_9329 + 1;
                }
            }
            n_2_9325 = n_2_9325 + 1;
        }
        x_4_9334 = 0;;
        'l5: while (x_4_9334 < 89) {
            if (self.f_hsh_84_0(((i64f(m::floor((((x_4_9334 as f64) - (T_6718 * 16.0)) / 3.0))) as f64) * 1.3)) < (0.25 + (0.6 * a_6711))) {
                self.f_pd2_648_2(x_4_9334, 62, 4.15, &hi_6712, (0.5 * m::min(1.0, (a_6711 * 1.5))));
            }
            x_4_9334 = x_4_9334 + 1;
        }
    }

    fn f_pd2_648_6(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_7(&self, x_4446: i64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = x_4446;;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_OVER_1031(&self, S_6721: &R<S8>, a_6722: f64, hi_6723: &Arr<f64>, T_6724: f64) {
        let mut x_6725: i64 = 0;
        let mut y_6726: i64 = 0;
        let mut u_6727: f64 = f64::NAN;
        let mut h_6728: f64 = f64::NAN;
        let mut x_2_9335: i64 = 0;
        let mut x_3_9336: i64 = 0;
        x_6725 = 47;;
        'l1: while (x_6725 < 57) {
            h_6728 = self.f_hsh_84_0(((x_6725 as f64) * 1.7));;
            y_6726 = (33 + i64f(m::round((((x_6725 - 47) as f64) * 0.2))));;
            'l2: while (y_6726 < 38) {
                u_6727 = ((((((y_6726 as f64) - (T_6724 * 40.0)) + (h_6728 * 30.0)) % 7.0) + 7.0) % 7.0);;
                if (u_6727 < (3.0 * a_6722)) {
                    self.f_pd2_648_2(x_6725, y_6726, 3.6, &hi_6723, 0.7);
                }
                y_6726 = y_6726 + 1;
            }
            x_6725 = (x_6725 + 3);;
        }
        x_2_9335 = 104;;
        'l3: while (x_2_9335 < 128) {
            if (self.f_hsh_84_0((((x_2_9335 as f64) * 2.9) + (i64f(m::floor((T_6724 * 5.0))) as f64))) > 0.62) {
                self.f_pd2_648_6(x_2_9335, 30, 99, &hi_6723, (0.6 * a_6722));
            }
            x_2_9335 = (x_2_9335 + 1);;
        }
        x_3_9336 = 43;;
        'l4: while (x_3_9336 < 57) {
            if (self.f_hsh_84_0((((x_3_9336 as f64) * 1.9) + (i64f(m::floor((T_6724 * 5.0))) as f64))) > 0.6) {
                self.f_pd2_648_7(x_3_9336, (27.0 + (((x_3_9336 - 41) as f64) * 0.27)), 99, &hi_6723, (0.6 * a_6722));
            }
            x_3_9336 = x_3_9336 + 1;
        }
    }

    fn f_floorAt_1027_0(&self, x_6681: f64, d_6682: f64) -> f64 {
        let l_g_TOPY_5782 = self.g_TOPY_5782.sl();
        let mut x_2_9314: i64 = 0;
        let mut d_2_9315: i64 = 0;
        x_2_9314 = self.f_clamp_2_1(i64f(m::floor(x_6681)), 0, 127);;
        d_2_9315 = i64f(m::floor(d_6682));;
        return (if (d_2_9315 < 1) { l_g_TOPY_5782.get(x_2_9314) } else { ((if (x_2_9314 < 88) { (if ((d_2_9315 as f64) > 1.5) { 59 } else { 54 }) } else { (if (x_2_9314 > 97) { (if ((d_2_9315 as f64) > 1.5) { 55 } else { 50 }) } else { 66 }) }) as f64) });
    }

    fn f_rR_135_2(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_wetp_1026(&self, x_6679: f64, y_6680: f64) -> bool {
        let mut x_2_9312: i64 = 0;
        let mut y_2_9313: i64 = 0;
        x_2_9312 = i64f(m::floor(x_6679));;
        y_2_9313 = i64f(m::floor(y_6680));;
        return (((((x_2_9312 < 0) || (y_2_9313 < 0)) || (x_2_9312 > 127)) || (y_2_9313 > 63)) || !(self.g_DRY_5781.r().geti(((y_2_9313 * 128) + x_2_9312)) != 0));
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_F_RAIN_1028(&self, k_6683: &R<S12>, S_6684: &R<S8>, sl_6685: f64, am_6686: f64, len_6687: i64, hi_6688: &Arr<f64>, shc_6689: &Arr<f64>) {
        let mut P_6690: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6691: f64 = f64::NAN;
        let mut i_6692: i64 = 0;
        let mut j_6693: i64 = 0;
        let mut r_6694: R<S22> = <R<S22>>::u();
        let mut x_6695: f64 = f64::NAN;
        let mut y_6696: f64 = f64::NAN;
        let mut D_6697: f64 = f64::NAN;
        let mut g_6698: f64 = f64::NAN;
        P_6690 = S_6684.P_.get();
        dt_6691 = k_6683.dt_.get();
        i_6692 = 0;;
        'l1: while (i_6692 < 110) {
            'c1: {
                r_6694 = S_6684.rn_.r().get(i_6692);;
                if ((!r_6694.on_.get() && (r_6694.y_.get() > 0.0)) && (am_6686 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6694.y_.get(); let t1 = (t0 + ((dt_6691 * ((62.0 + (34.0 * P_6690.get(8))) + (24.0 * P_6690.get(4)))) * r_6694.s_.get())); r_6694.y_.set(t1);  };
                {  let t2 = r_6694.x_.get(); let t3 = (t2 + ((dt_6691 * sl_6685) * 70.0)); r_6694.x_.set(t3);  };
                g_6698 = (if tr(r_6694.d_.get()) { self.f_floorAt_1027_0(r_6694.x_.get(), (r_6694.d_.get() - 1.0)) } else { 62.0 });;
                if (r_6694.y_.get() > g_6698) {
                    if ((((r_6694.on_.get() && tr(r_6694.d_.get())) && (r_6694.y_.get() > 4.0)) && (g_6698 < 62.0)) && (self.f_rU_134() < 0.8)) {
                        let _ = S_6684.rg_.r().push(Arr::<f64>::of(vec![(r_6694.x_.get() + 1e-7), m::min(62.0, g_6698), 0.0]));
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6694.y_.set(t4); };
                    {  let t5 = self.f_rR_135_2(((-30.0 * sl_6685) - 6.0), 130); r_6694.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6686); r_6694.on_.set(t6); };
                }
                if !r_6694.on_.get() {
                    break 'c1;
                }
                D_6697 = (if tr(r_6694.d_.get()) { 99.0 } else { 2.6 });;
                j_6693 = 0;;
                'l2: while (j_6693 < len_6687) {
                    'c2: {
                        x_6695 = (r_6694.x_.get() - (sl_6685 * (j_6693 as f64)));;
                        y_6696 = (r_6694.y_.get() - (j_6693 as f64));;
                        if (!self.f_wetp_1026(x_6695, y_6696) || (((y_6696 < 18.0) && (x_6695 < 62.0)) && ((i_6692 % 2) != 0))) {
                            break 'c2;
                        }
                        self.f_pd2_648_8((x_6695 + 1.0), y_6696, D_6697, &shc_6689, 0.16);
                        self.f_pd2_648_8(x_6695, y_6696, D_6697, &hi_6688, ((if tr(r_6694.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6693 > (len_6687 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6693 = j_6693 + 1;
                }
            }
            i_6692 = i_6692 + 1;
        }
    }

    fn f_F_RING_957(&self, S_6097: &R<S8>, dt_6098: f64, hi_6099: &Arr<f64>) {
        let mut i_6100: i64 = 0;
        let mut a_6101: f64 = f64::NAN;
        let mut u_6102: i64 = 0;
        let mut q_6103: Arr<f64> = <Arr<f64>>::u();
        let mut y_6104: f64 = f64::NAN;
        i_6100 = (S_6097.rg_.r().len() - 1);;
        'l1: while (i_6100 >= 0) {
            'c1: {
                q_6103 = S_6097.rg_.r().get(i_6100);;
                {  let t0 = q_6103.get(2); let t1 = (t0 + dt_6098); q_6103.set(2, t1);  };
                if (q_6103.get(2) > 0.45) {
                    let _ = S_6097.rg_.r().splice((i_6100 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_6101 = (1.0 - (q_6103.get(2) / 0.45));;
                u_6102 = (1 + i64f(m::round((q_6103.get(2) * 5.0))));;
                y_6104 = ((q_6103.get(1) - 1.0) - ((if ((q_6103.get(2) < 0.25) && (q_6103.get(1) < 58.0)) { 1 } else { 0 }) as f64));;
                self.f_pd2_648_5((q_6103.get(0) - (u_6102 as f64)), y_6104, 99, &hi_6099, (a_6101 * 0.7));
                self.f_pd2_648_5((q_6103.get(0) + (u_6102 as f64)), y_6104, 99, &hi_6099, (a_6101 * 0.7));
            }
            i_6100 = i_6100 - 1;
        }
    }

    fn f_F_SNOW_1029(&self, k_6699: &R<S12>, S_6700: &R<S8>, am_6701: f64) {
        let mut P_6702: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6703: f64 = f64::NAN;
        let mut i_6704: i64 = 0;
        let mut r_6705: R<S23> = <R<S23>>::u();
        let mut x_6706: f64 = f64::NAN;
        let mut q_6707: bool = false;
        let mut T_6708: f64 = f64::NAN;
        P_6702 = S_6700.P_.get();
        dt_6703 = k_6699.dt_.get();
        T_6708 = S_6700.T_.get();
        i_6704 = 0;;
        'l1: while (i_6704 < 60) {
            'c1: {
                r_6705 = S_6700.fk2_.r().get(i_6704);;
                if ((!r_6705.on_.get() && (r_6705.y_.get() > 0.0)) && (am_6701 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6705.y_.get(); let t1 = (t0 + ((dt_6703 * (4.0 + (r_6705.d_.get() * 5.0))) * (1.0 + (P_6702.get(10) * 1.6)))); r_6705.y_.set(t1);  };
                {  let t2 = r_6705.x_.get(); let t3 = (t2 + (dt_6703 * ((k_6699.wf_.get() * 9.0) + (P_6702.get(10) * 4.0)))); r_6705.x_.set(t3);  };
                if (r_6705.y_.get() > m::min(62.0, self.f_floorAt_1027_0(r_6705.x_.get(), (r_6705.d_.get() * 2.0)))) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6705.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6705.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6701); r_6705.on_.set(t6); };
                }
                if !r_6705.on_.get() {
                    break 'c1;
                }
                x_6706 = (r_6705.x_.get() + (m::sin(((T_6708 * 0.8) + r_6705.ph_.get())) * 2.2));;
                if (!self.f_wetp_1026(x_6706, r_6705.y_.get()) || !self.f_wetp_1026((x_6706 + 1.0), (r_6705.y_.get() + 1.0))) {
                    break 'c1;
                }
                q_6707 = (r_6705.d_.get() > 0.5);;
                self.f_pd2_648_8(x_6706, r_6705.y_.get(), (if q_6707 { 99.0 } else { 2.99 }), &self.g_WHT_5836, 0.95);
                if q_6707 {
                    self.f_pd2_648_5((x_6706 + 1.0), r_6705.y_.get(), 99, &self.g_WHT_5836, 0.95);
                    self.f_pd2_648_5(x_6706, (r_6705.y_.get() + 1.0), 99, &self.g_WHT_5836, 0.9);
                    self.f_pd2_648_0((x_6706 + 1.0), (r_6705.y_.get() + 1.0), 99, self.g_ICE_5834, 0.85);
                }
            }
            i_6704 = i_6704 + 1;
        }
    }

    fn f_floorAt_1027_1(&self, x_6681: f64, d_6682: i64) -> f64 {
        let l_g_TOPY_5782 = self.g_TOPY_5782.sl();
        let mut x_2_9314: i64 = 0;
        let mut d_2_9315: i64 = 0;
        x_2_9314 = self.f_clamp_2_1(i64f(m::floor(x_6681)), 0, 127);;
        d_2_9315 = d_6682;;
        return (if (d_2_9315 < 1) { l_g_TOPY_5782.get(x_2_9314) } else { ((if (x_2_9314 < 88) { (if ((d_2_9315 as f64) > 1.5) { 59 } else { 54 }) } else { (if (x_2_9314 > 97) { (if ((d_2_9315 as f64) > 1.5) { 55 } else { 50 }) } else { 66 }) }) as f64) });
    }

    fn f_pd2_648_9(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_10(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1035(&self, S_6751: &R<S8>, dt_6752: f64, dk_6753: f64, hi_6754: &Arr<f64>) {
        let mut i_6755: i64 = 0;
        let mut r_6756: R<S24> = <R<S24>>::u();
        let mut x_6757: f64 = f64::NAN;
        let mut y_6758: f64 = f64::NAN;
        let mut c2_6759: [f64; 3] = <[f64; 3]>::u();
        let mut am_6760: f64 = f64::NAN;
        let mut g_6761: f64 = f64::NAN;
        c2_6759 = (if (dk_6753 > 0.5) { [168.0, 188.0, 232.0] } else { [180.0, 196.0, 236.0] });
        am_6760 = S_6751.P_.r().get(9);
        i_6755 = 0;;
        'l1: while (i_6755 < 26) {
            'c1: {
                r_6756 = S_6751.hs_.r().get(i_6755);;
                if !r_6756.on_.get() {
                    {  let t0 = r_6756.w_.get(); let t1 = (t0 - dt_6752); r_6756.w_.set(t1);  };
                    if (r_6756.w_.get() <= 0.0) {
                        {  let t2 = self.f_rR_135_1(0.1, 0.9); r_6756.w_.set(t2); };
                        if (self.f_rU_134() < am_6760) {
                            r_6756.on_.set(true);;
                            r_6756.b_.set(0.0);;
                            {  let t3 = (if ((i_6755 % 3) != 0) { self.f_rR_135_0(2, 126) } else { self.f_rR_135_0(56, 108) }); r_6756.x_.set(t3); };
                            r_6756.y_.set(-4.0);;
                            r_6756.v_.set(78.0);;
                            {  let t4 = self.f_rR_135_0((-2), 5); r_6756.vx_.set(t4); };
                        }
                    }
                    break 'c1;
                }
                {  let t5 = r_6756.y_.get(); let t6 = (t5 + (r_6756.v_.get() * dt_6752)); r_6756.y_.set(t6);  };
                {  let t7 = r_6756.x_.get(); let t8 = (t7 + (r_6756.vx_.get() * dt_6752)); r_6756.x_.set(t8);  };
                if tr(r_6756.b_.get()) {
                    {  let t9 = r_6756.v_.get(); let t10 = (t9 + (150.0 * dt_6752)); r_6756.v_.set(t10);  };
                }
                if ((r_6756.x_.get() < 0.0) || (r_6756.x_.get() > 127.0)) {
                    r_6756.on_.set(false);;
                    break 'c1;
                }
                g_6761 = (self.f_floorAt_1027_1(r_6756.x_.get(), (if ((i_6755 % 2) != 0) { 1 } else { 0 })) - 1.0);;
                if ((r_6756.y_.get() >= g_6761) && (r_6756.v_.get() > 0.0)) {
                    if (((r_6756.b_.get() > 2.0) || (g_6761 > 60.0)) || ((r_6756.y_.get() > (g_6761 + 6.0)) && tr(r_6756.b_.get()))) {
                        r_6756.on_.set(false);;
                        break 'c1;
                    }
                    {  let t11 = r_6756.b_.get(); let n_ = t11 + 1.0; r_6756.b_.set(n_);  };
                    r_6756.v_.set(((if (r_6756.b_.get() == 1.0) { (-44) } else { (-26) }) as f64));;
                    {  let t12 = self.f_rR_135_0((-16), 16); r_6756.vx_.set(t12); };
                    r_6756.y_.set(g_6761);;
                }
                x_6757 = r_6756.x_.get();;
                y_6758 = r_6756.y_.get();;
                if (!self.f_wetp_1026(x_6757, y_6758) || !self.f_wetp_1026((x_6757 + 1.0), (y_6758 + 1.0))) {
                    break 'c1;
                }
                if (r_6756.v_.get() > 60.0) {
                    self.f_pd2_648_5(x_6757, (y_6758 - 2.0), 99, &hi_6754, 0.4);
                }
                self.f_pd2_648_9(x_6757, y_6758, 99, &self.g_WHT_5836, 1);
                self.f_pd2_648_9((x_6757 + 1.0), y_6758, 99, &self.g_WHT_5836, 1);
                self.f_pd2_648_9(x_6757, (y_6758 + 1.0), 99, &self.g_WHT_5836, 1);
                self.f_pd2_648_10((x_6757 + 1.0), (y_6758 + 1.0), 99, c2_6759, 1);
            }
            i_6755 = i_6755 + 1;
        }
    }

    fn f_pI_615_2(&self, x_4139: f64, y_4140: i64) -> f64 {
        return ((((y_4140 * 136) as f64) + x_4139) + 548.0);
    }

    fn f_pd2_648_11(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_12(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = y_4447;;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_H_LIE_1034(&self, S_6743: &R<S8>) {
        let l_g_G0Y_5773 = self.g_G0Y_5773.sl();
        let mut i_6744: i64 = 0;
        let mut r_6745: [f64; 3] = <[f64; 3]>::u();
        let mut x_6746: f64 = f64::NAN;
        let mut y_6747: i64 = 0;
        let mut u_6748: f64 = f64::NAN;
        let mut c1_6749: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6750: [f64; 3] = <[f64; 3]>::u();
        u_6748 = S_6743.G_.r().get(9);
        c1_6749 = self.g_WHT_5836.clone();
        c2_6750 = [176.0, 192.0, 234.0];
        i_6744 = 0;;
        'l1: while (i_6744 < 90) {
            'c1: {
                r_6745 = S_6743.hp_.r().get(i_6744);;
                if (r_6745[2] > u_6748) {
                    break 'c1;
                }
                x_6746 = r_6745[0];;
                if (x_6746 < 88.0) {
                    y_6747 = (if ((i_6744 % 3) != 0) { (61 - (i_6744 % 2)) } else { (if (x_6746 > 56.0) { (l_g_G0Y_5773.getif(x_6746) - 1) } else { 61 }) });;
                } else {
                    if (x_6746 > 97.0) {
                        y_6747 = (if (((i_6744 % 2) != 0) && (x_6746 > 105.0)) { 30 } else { (if (x_6746 > 107.0) { 56 } else { 46 }) });;
                    } else {
                        break 'c1;
                    }
                }
                if (self.g_CATM_5828.r().geti(self.g_B_4029.r().getif(self.f_pI_615_2(x_6746, y_6747))) != 0) {
                    break 'c1;
                }
                self.f_pd2_648_11(x_6746, y_6747, 99, &c1_6749, (if (x_6746 < 52.0) { 0.7 } else { 1.0 }));
                self.f_pd2_648_12((x_6746 + 1.0), y_6747, 99, c2_6750, (if (x_6746 < 52.0) { 0.7 } else { 1.0 }));
            }
            i_6744 = i_6744 + 1;
        }
    }

    fn f_F_LEAF_1033(&self, S_6737: &R<S8>, dt_6738: f64) {
        let mut a_6739: f64 = f64::NAN;
        let mut i_6740: i64 = 0;
        let mut q_6741: R<S26> = <R<S26>>::u();
        let mut y_6742: f64 = f64::NAN;
        let mut a_2_9344: bool = false;
        a_6739 = m::max(S_6737.P_.r().get(5), (S_6737.P_.r().get(4) * 0.6));
        if (((a_6739 > 0.1) && (self.f_rU_134() < ((dt_6738 * (1.4 + (3.0 * self.f_GU_988(&S_6737, 40.0)))) * a_6739))) && (S_6737.lf2_.r().len() < 13)) {
            let _ = S_6737.lf2_.get().push({ let t0: f64 = -3.0; let t1: f64 = self.f_rR_135_0(24, 48); let t2: f64 = self.f_rR_135_0(0, 5); let t3: f64 = self.f_rR_135_1(0.85, 1.35); let t4: f64 = self.f_rU_134(); R::new(S26 { x_: Cell::new(t0), y_: Cell::new(t1), t_: Cell::new(t2), s_: Cell::new(t3), c_: Cell::new(t4) }) });
        }
        i_6740 = (S_6737.lf2_.r().len() - 1);;
        'l1: while (i_6740 >= 0) {
            'c1: {
                q_6741 = S_6737.lf2_.r().get(i_6740);;
                {  let t5 = q_6741.t_.get(); let t6 = (t5 + dt_6738); q_6741.t_.set(t6);  };
                {  let t7 = q_6741.x_.get(); let t8 = (t7 + (((dt_6738 * 27.0) * q_6741.s_.get()) * (0.75 + (0.35 * m::sin((q_6741.t_.get() * 1.3)))))); q_6741.x_.set(t8);  };
                y_6742 = (q_6741.y_.get() + (4.0 * m::sin(((q_6741.t_.get() * 1.5) * q_6741.s_.get()))));;
                if (q_6741.x_.get() > 130.0) {
                    let _ = S_6737.lf2_.r().splice((i_6740 as f64), 1.0, vec![]);
                    break 'c1;
                }
                if (q_6741.x_.get() < 42.0) {
                    break 'c1;
                }
                a_2_9344 = (m::sin((q_6741.t_.get() * 4.0)) > 0.0);;
                self.f_pd2_648_10(q_6741.x_.get(), y_6742, 99, (if (q_6741.c_.get() > 0.5) { self.g_LF1_5874 } else { self.g_LF3_5876 }), 1);
                self.f_pd2_648_10((q_6741.x_.get() + 1.0), (y_6742 - ((if a_2_9344 { 1 } else { 0 }) as f64)), 99, (if (q_6741.c_.get() > 0.5) { self.g_LF2_5875 } else { self.g_LF4_5877 }), 1);
            }
            i_6740 = i_6740 - 1;
        }
    }

    fn f_F_ICE_1032(&self, S_6729: &R<S8>, a_6730: f64, hi_6731: &Arr<f64>) {
        let mut i_6732: i64 = 0;
        let mut j_6733: i64 = 0;
        let mut q_6734: i64 = 0;
        let mut u_6735: f64 = f64::NAN;
        let mut p_6736: [f64; 2] = <[f64; 2]>::u();
        i_6732 = 0;;
        'l1: while (i_6732 < self.g_ICX_5871.len()) {
            'c1: {
                p_6736 = self.g_ICX_5871.get(i_6732);;
                q_6734 = i64f(m::round((a_6730 * (1.4 + (2.4 * self.f_hsh_84_0(((i_6732 as f64) * 3.3)))))));;
                j_6733 = 0;;
                'l2: while (j_6733 < q_6734) {
                    self.f_pd2_648_0(p_6736[0], (p_6736[1] + (j_6733 as f64)), 99, (if (j_6733 < (q_6734 - 1)) { self.g_ICE_5834 } else { [200.0, 224.0, 255.0] }), 0.92);
                    j_6733 = j_6733 + 1;
                }
                if (S_6729.P_.r().get(10) < 0.3) {
                    break 'c1;
                }
                u_6735 = (((S_6729.T_.get() * 0.7) + ((i_6732 as f64) * 0.37)) % 1.0);;
                if (u_6735 < 0.5) {
                    self.f_pd2_648_5(p_6736[0], ((p_6736[1] + (q_6734 as f64)) + ((u_6735 * u_6735) * 40.0)), 99, &hi_6731, 0.8);
                }
            }
            i_6732 = i_6732 + 1;
        }
    }

    fn f_FALL_1042(&self, k_6806: &R<S12>, S_6807: &R<S8>, M_6808: &R<S31>, dk_6809: f64, hi_6810: &Arr<f64>) {
        let mut P_6811: Arr<f64> = <Arr<f64>>::u();
        let mut G_6812: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6813: f64 = f64::NAN;
        let mut am_6814: f64 = f64::NAN;
        let mut sl_6815: f64 = f64::NAN;
        let mut shc_6816: Arr<f64> = <Arr<f64>>::u();
        let mut len_6817: i64 = 0;
        let mut u_6818: f64 = f64::NAN;
        let mut u_2_9368: f64 = f64::NAN;
        let mut am_2_9369: f64 = f64::NAN;
        P_6811 = S_6807.P_.get();
        G_6812 = S_6807.G_.get();
        dt_6813 = k_6806.dt_.get();
        sl_6815 = (((P_6811.get(4) * 0.8) + (P_6811.get(10) * 0.25)) + 0.06);
        shc_6816 = self.f_C_1(&(if (dk_6809 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![60.0, 92.0, 132.0]) }));
        len_6817 = i64f(m::round(((3.0 + (4.0 * P_6811.get(8))) + P_6811.get(4))));
        self.f_F_SPL_958(&S_6807, dt_6813, &hi_6810);
        if false {
            return;
        }
        u_6818 = m::max(m::max((P_6811.get(2) * 0.5), P_6811.get(8)), (P_6811.get(4) * 0.8));;
        if (u_6818 > 0.03) {
            self.f_F_GUT_1030(&S_6807, dt_6813, u_6818, &hi_6810);
        }
        if (P_6811.get(8) > 0.05) {
            self.f_F_OVER_1031(&S_6807, P_6811.get(8), &hi_6810, S_6807.T_.get());
        }
        am_6814 = ((((P_6811.get(2) * 0.5) + P_6811.get(8)) + (P_6811.get(4) * 0.85)) + (P_6811.get(10) * 0.24));;
        S_6807.rnf_.set((if (am_6814 >= 0.01) { 3.0 } else { m::max(0.0, (S_6807.rnf_.get() - dt_6813)) }));;
        if (S_6807.rnf_.get() > 0.0) {
            self.f_F_RAIN_1028(&k_6806, &S_6807, sl_6815, am_6814, len_6817, &hi_6810, &shc_6816);
        }
        self.f_F_RING_957(&S_6807, dt_6813, &hi_6810);
        am_2_9369 = (P_6811.get(3) + (P_6811.get(10) * 0.3));;
        S_6807.snf_.set((if (am_2_9369 >= 0.01) { 18.0 } else { m::max(0.0, (S_6807.snf_.get() - dt_6813)) }));;
        if (S_6807.snf_.get() > 0.0) {
            self.f_F_SNOW_1029(&k_6806, &S_6807, am_2_9369);
        }
        S_6807.hlf_.set((if (P_6811.get(9) > 0.001) { 4.0 } else { m::max(0.0, (S_6807.hlf_.get() - dt_6813)) }));;
        if (S_6807.hlf_.get() > 0.0) {
            self.f_HAIL_1035(&S_6807, dt_6813, dk_6809, &hi_6810);
        }
        if (G_6812.get(9) > 0.01) {
            self.f_H_LIE_1034(&S_6807);
        }
        self.f_F_LEAF_1033(&S_6807, dt_6813);
        u_2_9368 = m::max(G_6812.get(10), G_6812.get(3));;
        if (u_2_9368 > 0.1) {
            self.f_F_ICE_1032(&S_6807, u_2_9368, &hi_6810);
        }
    }

    fn f_POST_1038(&self, k_6778: &R<S12>, S_6779: &R<S8>, M_6780: &R<S31>) {
        let mut Q_6781: Arr<f64> = <Arr<f64>>::u();
        let mut P_6782: Arr<f64> = <Arr<f64>>::u();
        let mut G_6783: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6784: [f64; 3] = <[f64; 3]>::u();
        let mut T_6785: f64 = f64::NAN;
        let mut dt_6786: f64 = f64::NAN;
        let mut a_6787: f64 = f64::NAN;
        let mut u_6788: f64 = f64::NAN;
        let mut c_6789: Arr<f64> = <Arr<f64>>::u();
        let mut q_6790: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6791: f64 = f64::NAN;
        let mut wn_6792: f64 = f64::NAN;
        let mut w1_6793: f64 = f64::NAN;
        let mut dc_6794: Arr<f64> = <Arr<f64>>::u();
        let mut hc_6795: Arr<f64> = <Arr<f64>>::u();
        let mut sky_6796: Arr<f64> = <Arr<f64>>::u();
        let mut x_6797: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6798: Arr<f64> = <Arr<f64>>::u();
        let mut day_6799: f64 = f64::NAN;
        let mut a_2_9362: f64 = f64::NAN;
        let mut a_3_9363: f64 = f64::NAN;
        let mut u_2_9364: f64 = f64::NAN;
        let mut u_3_9365: f64 = f64::NAN;
        let mut c_2_9366: Arr<f64> = <Arr<f64>>::u();
        Q_6781 = S_6779.W_.get();
        P_6782 = S_6779.P_.get();
        G_6783 = S_6779.G_.get();
        w3_6784 = k_6778.w3_.get();
        T_6785 = S_6779.T_.get();
        dt_6786 = k_6778.dt_.get();
        dk_6791 = (1.0 - w3_6784[0]);
        wn_6792 = w3_6784[2];
        w1_6793 = w3_6784[1];
        hi_6798 = self.f_C_1(&(if (dk_6791 > 0.5) { Arr::of(vec![196.0, 220.0, 244.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        day_6799 = w3_6784[0];
        self.g_EDGE_4114.set(self.g_EDGE__5819.get());;
        if !self.g_SKYM_5822.get().some() {
            self.f_TABLES_1000(&M_6780);
        }
        self.g_S_DAY_5839.set(day_6799);;
        dc_6794 = self.f_MIX3_946(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6800: f64 = a0_; let mut h_6801: f64 = a1_;         return (if (h_6801 == 1.0) { w_.f_mix_4(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6800))).at(1).d[1].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35) } else { (if (h_6801 == 2.0) { w_.f_mix_4(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6800))).at(2).d[1].get(), &Arr::of(vec![255.0, 251.0, 232.0]), 0.8) } else { w_.f_C_1(&Arr::of(vec![255.0, 246.0, 208.0])) }) });
 } }); FnV::of(r_) }, &S_6779, w3_6784);;
        hc_6795 = self.f_SCOL_947(Sym(105), &S_6779, w3_6784);;
        sky_6796 = self.f_SCOL_947(Sym(117), &S_6779, w3_6784);;
        a_6787 = ((((Q_6781.get(0) + (Q_6781.get(6) * 0.75)) + (Q_6781.get(5) * 0.8)) + (Q_6781.get(11) * 0.4)) * self.f_smooth01_150_1(wn_6792, 0.5, 1));;
        if (a_6787 > 0.03) {
            self.f_STARS_1012(&S_6779, a_6787);
        }
        if (w1_6793 > 0.02) {
            self.f_L_LOW_953(&hc_6795, (w1_6793 * (0.4 + (0.3 * S_6779.dsc_.r().get(4)))), 74, 42, 58, 22);
        }
        if (wn_6792 > 0.02) {
            self.f_L_LOW_953(&self.f_mix_4(&hc_6795, &Arr::of(vec![144.0, 176.0, 255.0]), 0.72), (wn_6792 * ((0.4 * (1.0 - S_6779.dsc_.r().get(4))) + 0.2)), 74, 42, 58, 16);
        }
        self.f_FRONT_1014(&S_6779, &M_6780, w3_6784, T_6785, dt_6786);
        if (S_6779.dsc_.r().get(1) < 58.0) {
            self.f_L_DISC_1011(S_6779.dsc_.r().get(0), S_6779.dsc_.r().get(1), 13.0, &dc_6794, &hc_6795, ((S_6779.dsc_.r().get(2) * S_6779.dfa_.get()) * m::min(1.0, (3.0 * (1.0 - wn_6792)))), 0.0);
        }
        if (S_6779.dsc_.r().get(3) < 50.0) {
            self.f_L_DISC_1011(74.0, S_6779.dsc_.r().get(3), 11.4, &dc_6794, &hc_6795, (S_6779.dsc_.r().get(2) * S_6779.dfa_.get()), (1.0 + 1e-7));
        }
        self.f_SEA_1022(&S_6779, &M_6780, T_6785, &hc_6795, &dc_6794, w1_6793, wn_6792);
        u_6788 = self.f_smooth01_150_0(S_6779.sno_.get(), 0.05, 0.95);;
        c_6789 = self.f_MIX3_946(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6802: f64 = a0_; let mut h_6803: f64 = a1_;         return (if (h_6803 == 0.0) { Arr::<f64>::of(vec![250.0, 252.0, 255.0]) } else { w_.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6802))).atf(h_6803).d[0].get(), (if (h_6803 == 1.0) { 0.3 } else { 0.38 })) });
 } }); FnV::of(r_) }, &S_6779, w3_6784);;
        q_6790 = Arr::<f64>::of(vec![(c_6789.get(0) * 0.86), (c_6789.get(1) * 0.89), (c_6789.get(2) * 0.98)]);;
        if (u_6788 > 0.01) {
            self.f_L_SNOW_1007(&c_6789, &q_6790, u_6788, (G_6783.get(10) > G_6783.get(3)));
            if (G_6783.get(3) > 0.05) {
                self.f_DRIFT_1009(&S_6779, G_6783.get(3), &c_6789, &q_6790);
            }
            if (S_6779.prt_.r().len() != 0) {
                self.f_PRINTS_1010(&S_6779, dt_6786, [(c_6789.get(0) * 0.52), (c_6789.get(1) * 0.6), (c_6789.get(2) * 0.84)]);
            }
        }
        self.f_SHADOWS_1036(&S_6779, w3_6784);
        if (P_6782.get(6) > 0.02) {
            self.f_L_POOLS_1023(&S_6779, (P_6782.get(6) * (((0.36 * day_6799) + (0.3 * w1_6793)) + (0.36 * wn_6792))));
        }
        a_2_9362 = ((((G_6783.get(2) + G_6783.get(8)) + (0.8 * G_6783.get(10))) + (0.4 * G_6783.get(9))) + (0.8 * G_6783.get(4)));;
        if (a_2_9362 > 0.05) {
            self.f_L_GLOSS_1024(&S_6779, m::min(1.0, a_2_9362), [m::min(255.0, (sky_6796.get(0) * 1.05)), m::min(255.0, (sky_6796.get(1) * 1.05)), sky_6796.get(2)], T_6785);
        }
        a_3_9363 = ((((Q_6781.get(0) + Q_6781.get(5)) + (Q_6781.get(6) * 0.7)) + (Q_6781.get(9) * 0.5)) * day_6799);;
        if (a_3_9363 > 0.05) {
            self.f_GLARE_1037(&S_6779, (0.3 * a_3_9363));
        }
        self.f_FLASH_1017(&S_6779, w1_6793);
        self.f_RAINBOW_956(&S_6779, w3_6784, dt_6786);
        self.f_BEACON_1021(&S_6779, ((dk_6791 * (1.0 - (0.5 * P_6782.get(7)))) * (1.0 - (0.4 * P_6782.get(8)))));
        c_2_9366 = self.f_MIX3_946(&{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> Arr<f64> { { let mut i_6804: f64 = a0_; let mut h_6805: f64 = a1_;         return (if tr(h_6805) { w_.f_mix_4(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6804))).atf(h_6805).d[1].get(), &(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6804))).atf(h_6805).d[2].get(), 0.4) } else { (if ((((((i_6804 == 0.0) || (i_6804 == 1.0)) || (i_6804 == 3.0)) || (i_6804 == 5.0)) || (i_6804 == 7.0)) || (i_6804 == 11.0)) { w_.f_mix_4(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6804))).at(0).d[2].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35) } else { w_.f_mix_4(&(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6804))).at(0).d[1].get(), &(w_.g_SC_5731.dg(w_.g_WXN_4055.getf(i_6804))).at(0).d[2].get(), 0.35) }) });
 } }); FnV::of(r_) }, &S_6779, w3_6784);;
        u_2_9364 = (((0.12 + (S_6779.wd_.get() * 1.2)) + (P_6782.get(4) * 1.2)) + (0.12 * m::sin((T_6785 * 0.3))));;
        self.f_SMOKE_1025(&S_6779, &c_2_9366, 0.8, 122.6, 22, 18, u_2_9364, 3.4);
        self.f_SMOKE_1025(&S_6779, &c_2_9366, 0.55, 80.6, 44, 10, ((u_2_9364 * 0.8) + 0.1), 2.2);
        self.g_PCOLH_5858.set(self.f_PCOL_949(Sym(255), &S_6779, w3_6784));;
        self.f_LAMPS_1020(&k_6778, &S_6779, &M_6780, dk_6791, P_6782.get(7));
        if (Q_6781.get(7) > 0.02) {
            x_6797 = self.f_PCOL_949(Sym(155), &S_6779, w3_6784);;
            self.f_L_PATCH_954(74, 24, &dc_6794, (Q_6781.get(7) * (((day_6799 * 0.8) + (w1_6793 * 0.8)) + (wn_6792 * 0.55))));
            self.f_L_FOG_1013([m::min(255.0, (x_6797.get(0) * 1.02)), m::min(255.0, (x_6797.get(1) * 1.02)), m::min(255.0, (x_6797.get(2) * 1.02))], Q_6781.get(7), T_6785);
        }
        u_3_9365 = (((0.55 * day_6799) + (0.72 * w1_6793)) + (0.62 * wn_6792));;
        self.f_BIRDS_998(&S_6779, dt_6786, (if (day_6799 > 0.5) { [1.0, 1.0, 1.0] } else { [(u_3_9365 + (0.15 * w1_6793)), u_3_9365, (u_3_9365 + (0.1 * wn_6792))] }), w3_6784);
        self.f_FALL_1042(&k_6778, &S_6779, &M_6780, dk_6791, &hi_6798);
    }

    fn f_anon_940(&self, k_6005: &R<S12>, S_6006: &R<S8>, M_6007: &R<S31>) {
        self.f_POST_1038(&k_6005, &S_6006, &M_6007);
    }

    fn f_pm_625_1(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_8212: i64 = 0;
        let mut y_2_8213: i64 = 0;
        x_2_8212 = i64f(m::floor(x_4203));;
        y_2_8213 = i64f(m::floor(y_4204));;
        if (((((x_2_8212 >= 0) && (y_2_8213 >= 0)) && (x_2_8212 < 128)) && (y_2_8213 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8212, y_2_8213)) as f64) == m_4205)) {
            self.f_px_20(x_2_8212, y_2_8213, &col_4206, a_4207);
        }
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S31>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_8318: R<S20> = <R<S20>>::u();
        let mut r_2_8320: i64 = 0;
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
                q_3_8318 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_8318.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_8318.a_.set(t7);  };
                if (q_3_8318.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_8318.a_.get() / 0.85));;
                if tr(q_3_8318.w_.get()) {
                    r_4444 = (1.0 + (q_3_8318.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625_1((q_3_8318.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_8318.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[110].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_8320 = i64f(m::round((q_3_8318.a_.get() * 4.0)));;
                    self.f_pd2_648_0(((q_3_8318.x_.get() - 1.0) - (r_2_8320 as f64)), ((q_3_8318.y_.get() - 2.0) + ((if (r_2_8320 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_0(((q_3_8318.x_.get() + 1.0) + (r_2_8320 as f64)), ((q_3_8318.y_.get() - 2.0) + ((if (r_2_8320 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_0(q_3_8318.x_.get(), (q_3_8318.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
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
        let mut hi_2_8304: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_8304 = self.f_C_1(&hi_4424);;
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
                            self.f_pd2_648_8(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648_8((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_8304, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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

    fn f_pd2_648_13(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_8323: i64 = 0;
        let mut y_2_8324: i64 = 0;
        x_2_8323 = i64f(m::floor(x_4446));;
        y_2_8324 = i64f(m::floor(y_4447));;
        if (((((x_2_8323 < 0) || (y_2_8324 < 0)) || (x_2_8323 >= 128)) || (y_2_8324 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_8324 * 136) + x_2_8323) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_8324 * 128) + x_2_8323) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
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
            self.f_pd2_648_13(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_13((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_13(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_13((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_923(&self, c_5930: &R<S9>, o_5931: &R<S0>) {
        let l_g_PQ9_5923 = self.g_PQ9_5923.sl();
        let l_g_PK9_5922 = self.g_PK9_5922.sl();
        let l_g_LUT_5913 = self.g_LUT_5913.sl();
        let l_g_RIM_5914 = self.g_RIM_5914.sl();
        let l_g_SNO_5915 = self.g_SNO_5915.sl();
        let l_g_NC_5918 = self.g_NC_5918.sl();
        let l_g_GM_5920 = self.g_GM_5920.sl();
        let l_g_D_5908 = self.g_D_5908.sl();
        let l_g_EM_5916 = self.g_EM_5916.sl();
        let l_g_DN_5909 = self.g_DN_5909.sl();
        let l_g_NS_5917 = self.g_NS_5917.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_5932: R<S12> = <R<S12>>::u();
        let mut x0_5933: Sym = Sym(0);
        let mut S_5934: R<S8> = <R<S8>>::u();
        let mut dt_5935: f64 = f64::NAN;
        let mut x_5936: i64 = 0;
        let mut y_5937: i64 = 0;
        let mut i_5938: i64 = 0;
        let mut j_5939: i64 = 0;
        let mut e1_5940: f64 = f64::NAN;
        let mut wd_5941: f64 = f64::NAN;
        let mut wn_5942: f64 = f64::NAN;
        let mut w3_5943: [f64; 3] = <[f64; 3]>::u();
        let mut ew_5944: f64 = f64::NAN;
        let mut wi_5945: i64 = 0;
        let mut G_5946: R<S13> = <R<S13>>::u();
        let mut gc_5947: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_5948: f64 = f64::NAN;
        let mut vg_5949: f64 = f64::NAN;
        let mut back_5950: Arr<f64> = <Arr<f64>>::u();
        let mut cl_5951: f64 = f64::NAN;
        let mut wr_5952: f64 = f64::NAN;
        let mut st_5953: f64 = f64::NAN;
        let mut sno_5954: f64 = f64::NAN;
        let mut wash_5955: Arr<f64> = <Arr<f64>>::u();
        let mut nt_5956: f64 = f64::NAN;
        let mut fl_5957: f64 = f64::NAN;
        let mut pa_5958: bool = false;
        let mut ph_5959: i64 = 0;
        let mut ck_5960: bool = false;
        let mut q_5961: R<S14> = <R<S14>>::u();
        let mut op_5962: R<S15> = <R<S15>>::u();
        let mut col_5963: Arr<f64> = <Arr<f64>>::u();
        let mut dd_5964: f64 = f64::NAN;
        let mut resp_5965: f64 = f64::NAN;
        let mut g1_5966: f64 = f64::NAN;
        let mut u_5967: f64 = f64::NAN;
        let mut v_5968: f64 = f64::NAN;
        let mut a_5969: f64 = f64::NAN;
        let mut p_5970: i64 = 0;
        let mut rm_5971: f64 = f64::NAN;
        let mut sn_5972: Arr<f64> = <Arr<f64>>::u();
        let mut gx_5973: f64 = f64::NAN;
        let mut gy_5974: f64 = f64::NAN;
        let mut key_5975: i64 = 0;
        let mut ss_5976: f64 = f64::NAN;
        let mut ez_5977: f64 = f64::NAN;
        let mut eg_5978: f64 = f64::NAN;
        let mut s0b_5979: f64 = f64::NAN;
        let mut rk_5980: f64 = f64::NAN;
        let mut tr_5981: [f64; 3] = <[f64; 3]>::u();
        let mut s0_5982: f64 = f64::NAN;
        let mut s1_5983: f64 = f64::NAN;
        let mut s2_5984: f64 = f64::NAN;
        let mut sa_5985: f64 = f64::NAN;
        let mut Z_5986: Ta<u8> = <Ta<u8>>::u();
        let mut m_5987: i64 = 0;
        let mut d_5988: f64 = f64::NAN;
        let mut s_5989: f64 = f64::NAN;
        let mut r_5990: f64 = f64::NAN;
        let mut g_5991: f64 = f64::NAN;
        let mut b_5992: f64 = f64::NAN;
        let mut u1_5993: f64 = f64::NAN;
        let mut l1_5994: f64 = f64::NAN;
        let mut o_2_8990: i64 = 0;
        let mut x0_3_8992: f64 = f64::NAN;
        let mut i_2_8993: i64 = 0;
        let mut i_3_8994: i64 = 0;
        let mut i_4_8995: i64 = 0;
        let mut i_5_8996: i64 = 0;
        let mut i_6_8997: i64 = 0;
        let mut i_7_8998: f64 = f64::NAN;
        let mut i_8_8999: i64 = 0;
        let mut i_9_9000: i64 = 0;
        let mut i_10_9001: i64 = 0;
        let mut i_11_9002: i64 = 0;
        let mut wash_2_9003: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_9006: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_9007: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_9008: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9014: f64 = f64::NAN;
        let mut j_4_9015: i64 = 0;
        let mut p_3_9020: i64 = 0;
        let mut p_4_9021: f64 = f64::NAN;
        let mut p_5_9022: f64 = f64::NAN;
        let mut x_3_9024: i64 = 0;
        let mut x_4_9025: i64 = 0;
        let mut x_5_9026: i64 = 0;
        let mut y_3_9030: i64 = 0;
        let mut y_4_9031: i64 = 0;
        let mut s_3_9040: f64 = f64::NAN;
        let mut s_4_9041: i64 = 0;
        k_5932 = self.f_wk_88(&c_5930, &o_5931);
        if (self.g_def_5904.pal_.get().some() && o_5931.page_.get().some()) {
            x0_5933 = o_5931.page_.get();;
            k_5932.storm_.set((x0_5933 == Sym(134)));;
            k_5932.snow_.set((x0_5933 == Sym(135)));;
            k_5932.rain_.set((((((x0_5933 == Sym(133)) || (x0_5933 == Sym(134))) || (x0_5933 == Sym(137))) || (x0_5933 == Sym(138))) || (x0_5933 == Sym(139))));;
        }
        S_5934 = c_5930.st_.r().pc_.get();
        dt_5935 = k_5932.dt_.get();
        self.g_DD_4030.set(self.g_D_5908.clone());;
        if !S_5934.clone().some() {
            S_5934 = { let t0 = c_5930.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_5932.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_5932.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_5932.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_5932.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_5932.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_5932.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_5904.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { k0_: JC::new(<R<S12>>::u()), wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), bg_: Cell::new(t16), rn_: JC::new(<Arr<R<S22>>>::u()), fk2_: JC::new(<Arr<R<S23>>>::u()), hs_: JC::new(<Arr<R<S24>>>::u()), sp2_: JC::new(<Arr<R<S25>>>::u()), Ld_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), lf2_: JC::new(<Arr<R<S26>>>::u()), wl_: JC::new(<Arr<f64>>::u()), prt_: JC::new(<Arr<Arr<f64>>>::u()), pg_: JC::new(<Arr<R<S27>>>::u()), wd_: Cell::new(f64::NAN), fsh_: Cell::new(f64::NAN), sno_: Cell::new(f64::NAN), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), wet_: Cell::new(false), dsc_: JC::new(<Arr<f64>>::u()), rnf_: Cell::new(f64::NAN), snf_: Cell::new(f64::NAN), hlf_: Cell::new(f64::NAN), gst_: Cell::new(f64::NAN), sht_: Cell::new(f64::NAN), va_: Cell::new(f64::NAN), lamp_: Cell::new(f64::NAN), owl_: JC::new(<R<S27>>::u()), A_: JC::new(<R<S28>>::u()), T_: Cell::new(t9), W_: JC::new(<Arr<f64>>::u()), cl__: JC::new(<R<S29>>::u()), sfr_: JC::new(<R<S30>>::u()), dfa_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), cl_: Cell::new(t5), st_: Cell::new(t6), wr_: Cell::new(t7), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), wv_: Cell::new(t12), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), M_: JC::new(<R<S31>>::u()), fz_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_5934.base_.get());;
            S_5934.k0_.set(k_5932.clone());;
            S_5934.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_5934.page_.set(o_5931.page_.get());;
            S_5934.wy_.set((o_5931.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_5932, &S_5934) as f64); S_5934.wi_.set(t23); };
            S_5934.W_.r().setf(S_5934.wi_.get(), 1.0);;
            {  let t24 = S_5934.W_.r().slice(f64::NAN, f64::NAN); S_5934.W1_.set(t24); };
            {  let t25 = {  let t26 = k_5932.el_.get(); S_5934.e3_.set(t26); t26 }; S_5934.e2_.set(t25); };
            self.f_BUILD_973(&self.g_M_5907);
            if self.g_def_5904.init_.get().some() {
                self.f_anon_924(&S_5934, &self.g_M_5907);
            }
        }
        e1_5940 = (1.0 - m::exp(((-dt_5935) * (if self.g_def_5904.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_5934.T_.get(); let t28 = (t27 + dt_5935); S_5934.T_.set(t28);  };
        {  let t29 = S_5934.dr_.get(); let t30 = (t29 + (dt_5935 * (0.8 + (k_5932.wf_.get() * 9.0)))); S_5934.dr_.set(t30);  };
        {  let t31 = S_5934.wv_.get(); let t32 = (t31 + (dt_5935 * (1.6 + (k_5932.wf_.get() * 5.0)))); S_5934.wv_.set(t32);  };
        {  let t33 = S_5934.cx_.get(); let t34 = (t33 + (dt_5935 * (2.6 + (k_5932.wf_.get() * 9.0)))); S_5934.cx_.set(t34);  };
        {  let t35 = S_5934.la_.get(); let t36 = (t35 + ((((if (k_5932.lights_.get() || k_5932.rain_.get()) { 1 } else { 0 }) as f64) - S_5934.la_.get()) * e1_5940)); S_5934.la_.set(t36);  };
        {  let t37 = S_5934.wr_.get(); let t38 = (t37 + ((((if k_5932.rain_.get() { 1 } else { 0 }) as f64) - S_5934.wr_.get()) * e1_5940)); S_5934.wr_.set(t38);  };
        {  let t39 = S_5934.sn_.get(); let t40 = (t39 + ((((if k_5932.snow_.get() { 1 } else { 0 }) as f64) - S_5934.sn_.get()) * e1_5940)); S_5934.sn_.set(t40);  };
        {  let t41 = S_5934.cl_.get(); let t42 = (t41 + ((((if k_5932.cloudy_.get() { 1 } else { 0 }) as f64) - S_5934.cl_.get()) * e1_5940)); S_5934.cl_.set(t42);  };
        {  let t43 = S_5934.st_.get(); let t44 = (t43 + ((((if k_5932.storm_.get() { 1 } else { 0 }) as f64) - S_5934.st_.get()) * e1_5940)); S_5934.st_.set(t44);  };
        {  let t45 = S_5934.hz_.get(); let t46 = (t45 + ((k_5932.haze_.get() - S_5934.hz_.get()) * e1_5940)); S_5934.hz_.set(t46);  };
        if self.g_def_5904.pal_.get().some() {
            x0_3_8992 = (1.0 - m::exp(((-dt_5935) * 0.42)));;
            {  let t47 = S_5934.e3_.get(); let t48 = (t47 + ((k_5932.el_.get() - S_5934.e3_.get()) * x0_3_8992)); S_5934.e3_.set(t48);  };
            {  let t49 = S_5934.e2_.get(); let t50 = (t49 + ((S_5934.e3_.get() - S_5934.e2_.get()) * x0_3_8992)); S_5934.e2_.set(t50);  };
            k_5932.el_.set(S_5934.e2_.get());;
        }
        wd_5941 = self.f_clamp_2_0(((k_5932.el_.get() - 0.12) / 0.6), 0, 1);
        wn_5942 = self.f_clamp_2_0(((0.12 - k_5932.el_.get()) / 0.5), 0, 1);
        w3_5943 = [wd_5941, ((1.0 - wd_5941) - wn_5942), wn_5942];
        {  let t51 = S_5934.bt_.get(); let t52 = (t51 + dt_5935); S_5934.bt_.set(t52);  };
        if (S_5934.bt_.get() > S_5934.bg_.get()) {
            S_5934.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_5934.bg_.set(t53); };
            {  let t54 = S_5934.bi_.get(); let n_ = t54 + 1.0; S_5934.bi_.set(n_);  };
            S_5934.bp_.set(({ let t56 = self.g_def_5904.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_5934.bi_.get() % (({ let t55 = self.g_def_5904.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_5934.st_.get() * self.f_smooth01_150_0(S_5934.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150_0(S_5934.bt_.get(), 2.4, 4.2))); S_5934.bo_.set(t57); };
        ew_5944 = (1.0 - m::exp(((-dt_5935) * 0.55)));
        S_5934.page_.set(o_5931.page_.get());;
        if (o_5931.wind_.get() >= 20.0) {
            S_5934.wy_.set(true);;
        } else {
            if (o_5931.wind_.get() < 16.0) {
                S_5934.wy_.set(false);;
            }
        }
        wi_5945 = i64f({  let t58 = (self.f_wxi_638(&k_5932, &S_5934) as f64); S_5934.wi_.set(t58); t58 });;
        i_5938 = 0;;
        'l1: while (i_5938 < 12) {
            { let t59 = S_5934.W1_.get(); let t60 = i_5938; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_5938 == wi_5945) { 1 } else { 0 }) as f64) - S_5934.W1_.r().get(i_5938)) * ew_5944)); t59.set(t60, t62);  };
            { let t63 = S_5934.W_.get(); let t64 = i_5938; let t65 = t63.get(t64); let t66 = (t65 + ((S_5934.W1_.r().get(i_5938) - S_5934.W_.r().get(i_5938)) * ew_5944)); t63.set(t64, t66);  };
            i_5938 = i_5938 + 1;
        }
        k_5932.w3_.set(w3_5943);;
        S_5934.k_.set(k_5932.clone());;
        S_5934.M_.set(self.g_M_5907.clone());;
        k_5932.la_.set(S_5934.la_.get());;
        G_5946 = (if self.g_def_5904.gl_.get().some() { self.f_glowOf_640(&self.g_def_5904.gl_.get(), &S_5934.W_.get(), w3_5943) } else { self.g_def_5904.glow_.get() });
        gc_5947 = self.f_m3_628(&G_5946.c_.get(), w3_5943);
        gsr_5948 = self.f_n3_629(&G_5946.s_.get(), w3_5943);
        vg_5949 = self.f_n3_629(&{ let t67 = G_5946.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_5943);
        back_5950 = self.f_m3_628(&{ let t68 = (self.g_def_5904.mats_.r().dg(self.g_names_5905.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_5943);
        cl_5951 = S_5934.cl_.get();
        wr_5952 = S_5934.wr_.get();
        st_5953 = S_5934.st_.get();
        sno_5954 = S_5934.sn_.get();
        wash_5955 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_5904.wo_.get(); if t70.some() { t70 } else { self.g_def_5904.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_5904.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_5952) + (0.4 * st_5953))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_5954 * 0.45));
        nt_5956 = self.f_clamp_2_0((wn_5942 + (w3_5943[1] * 0.35)), 0, 1);
        if tr(self.g_def_5904.wk_.get()) {
            wash_5955 = self.f_mix_4(&wash_5955, &self.g_def_5904.wo_.get(), (self.g_def_5904.wk_.get() * (1.0 - (sno_5954 * 0.6))));;
        }
        wash_2_9003 = self.f_mix_4(&wash_5955, &self.f_mix_4(&{ let t72 = self.g_def_5904.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_5952) + (0.2 * st_5953))), nt_5956);;
        S_5934.fz_.set(({ let t73 = S_5934.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_5932.fl_.get() - { let t74 = S_5934.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_5935) * 2.6))))));;
        fl_5957 = (S_5934.fz_.get() * 0.42);
        pa_5958 = (!self.g_def_5904.pal_.get().some() || !(self.g_pkS_5924.get().same(&S_5934.clone())));
        ph_5959 = 0;
        ck_5960 = pa_5958;
        if !pa_5958 {
            self.g_pkH_5925.set(((self.g_pkH_5925.get() + 1) % 4));;
            ph_5959 = self.g_pkH_5925.get();;
        }
        if self.g_def_5904.pal_.get().some() {
            i_2_8993 = 0;;
            'l2: while (i_2_8993 < 12) {
                l_g_PQ9_5923.seti(i_2_8993, i64f(m::round((S_5934.W_.r().get(i_2_8993) * 500.0))));;
                i_2_8993 = i_2_8993 + 1;
            }
            i_3_8994 = 0;;
            'l3: while (i_3_8994 < 3) {
                l_g_PQ9_5923.seti((12 + i_3_8994), i64f(m::round((vg(&w3_5943, i_3_8994) * 500.0))));;
                i_3_8994 = i_3_8994 + 1;
            }
            l_g_PQ9_5923.seti(15, i64f(m::round((S_5934.hz_.get() * 500.0))));;
            l_g_PQ9_5923.seti(16, i64f(m::round((S_5934.la_.get() * 500.0))));;
            l_g_PQ9_5923.seti(17, i64f(m::round((S_5934.wr_.get() * 500.0))));;
            l_g_PQ9_5923.seti(18, i64f(m::round(({ let t75 = S_5934.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_5958 {
                i_4_8995 = 0;;
                'l4: while (i_4_8995 < 19) {
                    if !same(l_g_PK9_5922.get(((ph_5959 * 19) + i_4_8995)), l_g_PQ9_5923.get(i_4_8995)) {
                        ck_5960 = true;;
                    }
                    i_4_8995 = i_4_8995 + 1;
                }
            }
            if ck_5960 {
                i_5_8996 = 0;;
                'l5: while (i_5_8996 < 76) {
                    if (pa_5958 || (i64f(m::floor(((i_5_8996 as f64) / 19.0))) == ph_5959)) {
                        l_g_PK9_5922.set(i_5_8996, l_g_PQ9_5923.get((i_5_8996 % 19)));;
                    }
                    i_5_8996 = i_5_8996 + 1;
                }
            }
        }
        if ck_5960 {
            self.g_pkS_5924.set(S_5934.clone());; i_6_8997 = ph_5959;;
            'l6: while (i_6_8997 < 107) {
                q_5961 = self.g_def_5904.mats_.r().dg(self.g_names_5905.get(i_6_8997));
                op_5962 = { let t76 = q_5961._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }) } };
                col_5963 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_5961._1_.get(), q_5961._2_.get(), q_5961._3_.get()]), w3_5943);
                dd_5964 = (1.0 - (q_5961._0_.get() / 5.0));
                resp_5965 = (if (op_5962.g_.get().is_nan()) { (0.1 + ((0.9 * dd_5964) * dd_5964)) } else { op_5962.g_.get() });
                if self.g_def_5904.pal_.get().some() {
                    col_5963 = self.f_palOf_639(&self.g_def_5904.pal_.get(), self.g_names_5905.get(i_6_8997), &q_5961, &S_5934.W_.get(), w3_5943);;
                }
                if op_5962.lm_.get().some() {
                    col_5963 = self.f_mix_4(&col_5963, &self.f_m3_628(&op_5962.lm_.get(), w3_5943), S_5934.lm_.get());;
                }
                if op_5962.off_.get().some() {
                    col_5963 = self.f_mix_4(&self.f_m3_628(&op_5962.off_.get(), w3_5943), &col_5963, S_5934.la_.get());;
                }
                if tr(op_5962.bank_.get()) {
                    col_2_9006 = self.f_mix_4(&col_5963, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_5954 * (0.42 - (0.27 * wn_5942))));;
                    col_5963 = self.f_mix_4(&self.f_scl_5(&col_2_9006, ((1.0 - (0.13 * wr_5952)) - (0.17 * st_5953))), &wash_2_9003, 0.12);;
                } else {
                    if tr(op_5962.blt_.get()) {
                        col_5963 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_5963, m::min(1.0, (S_5934.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_5962.e_.get()) && !self.g_def_5904.pal_.get().some()) {
                            col_3_9007 = self.f_mix_4(&col_5963, &wash_2_9003, m::min(0.85, (cl_5951 * (((((0.34 + (0.13 * wr_5952)) + (0.09 * st_5953)) * ({ let t77 = self.g_def_5904.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_5904.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_5964))) * (if (op_5962.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_8997 != 0) { 0.0 } else { 0.3 })))));;
                            col_5963 = self.f_scl_5(&col_3_9007, (1.0 - ((((0.05 * cl_5951) + (0.09 * wr_5952)) + (0.12 * st_5953)) * (if (op_5962.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_9008 = self.f_mix_4(&col_5963, &back_5950, (if tr(op_5962.e_.get()) { 0.0 } else { ((S_5934.hz_.get() * 0.55) * (if (i_6_8997 != 0) { (0.35 + (0.65 * dd_5964)) } else { 0.0 })) }));;
                if ((fl_5957 > 0.004) && !self.g_def_5904.pal_.get().some()) {
                    col_4_9008 = self.f_mix_4(&col_4_9008, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_5957 * (0.15 + (0.85 * dd_5964))));;
                }
                g1_5966 = ((gsr_5948 * resp_5965) * (if self.g_def_5904.pal_.get().some() { (if (i_6_8997 != 0) { ((1.0 - (0.75 * w3_5943[1])) - (0.45 * w3_5943[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_5951)) - (0.1 * st_5953)) }));
                j_5939 = 0;;
                'l7: while (j_5939 < 32) {
                    u_5967 = ((j_5939 as f64) / ((32 - 1) as f64));
                    v_5968 = (if (tr(op_5962.e_.get()) || tr(op_5962.ns_.get())) { 1.0 } else { (vg_5949 + ((1.0 - vg_5949) * m::min(1.0, (u_5967 * 1.6)))) });
                    a_5969 = (((g1_5966 * u_5967) * u_5967) * (3.0 - (2.0 * u_5967)));
                    p_5970 = (((i_6_8997 * 32) + j_5939) * 3);
                    x_5936 = 0;;
                    'l8: while (x_5936 < 3) {
                        l_g_LUT_5913.set((p_5970 + x_5936), (((col_4_9008.get(x_5936) * v_5968) * (1.0 - a_5969)) + (gc_5947.get(x_5936) * a_5969)));;
                        x_5936 = x_5936 + 1;
                    }
                    j_5939 = j_5939 + 1;
                }
                rm_5971 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_5943) * (1.0 - (0.3 * wr_5952)));
                sn_5972 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_9008, (0.12 + (0.42 * wn_5942)));
                x_3_9024 = 0;;
                'l9: while (x_3_9024 < 3) {
                    l_g_RIM_5914.set(((i_6_8997 * 3) + x_3_9024), ((if (x_3_9024 == 0) { 255.0 } else { ((gc_5947.get(x_3_9024) * 0.5) + 127.0) }) * rm_5971));;
                    l_g_SNO_5915.set(((i_6_8997 * 3) + x_3_9024), sn_5972.get(x_3_9024));;
                    x_3_9024 = x_3_9024 + 1;
                }
                if tr(op_5962.nr_.get()) {
                    l_g_RIM_5914.seti((i_6_8997 * 3), (-1));;
                }
                if tr(op_5962.nc_.get()) {
                    l_g_NC_5918.seti(i_6_8997, 1);;
                }
                i_6_8997 = (i_6_8997 + (if pa_5958 { 1 } else { 4 }));;
            }
        }
        gx_5973 = G_5946.x_.get();
        gy_5974 = G_5946.y_.get();
        key_5975 = ((((i64f(m::round((gx_5973 * 4.0))) * 8192) + i64f(m::round((gy_5974 * 4.0)))) * 8192) + i64f(m::round(G_5946.r_.get())));
        if ((key_5975 as f64) != self.g_gkey_5921.get()) {
            self.g_gkey_5921.set((key_5975 as f64));;
            y_5937 = 0;;
            'l10: while (y_5937 < 64) {
                x_4_9025 = 0;;
                'l11: while (x_4_9025 < 128) {
                    i_7_8998 = (((x_4_9025 as f64) - gx_5973) / G_5946.r_.get());;
                    j_3_9014 = (((y_5937 as f64) - gy_5974) / (G_5946.r_.get() * { let t79 = G_5946.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_5920.seti(((y_5937 * 128) + x_4_9025), (if (((i_7_8998 * i_7_8998) + (j_3_9014 * j_3_9014)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_8998 * i_7_8998) + (j_3_9014 * j_3_9014)))) * ((32 - 1) as f64)))) }));;
                    x_4_9025 = x_4_9025 + 1;
                }
                y_5937 = y_5937 + 1;
            }
        }
        self.g_B_4029.set(S_5934.buf_.get());;
        self.g_B_4029.r().put(&S_5934.base_.r(), f64::NAN);
        if !self.g_def_5904.noBank_.get() {
            self.f_bank_633(&k_5932, &S_5934, &self.g_M_5907, &self.g_def_5904);
        }
        if self.g_def_5904.dyn__.get().some() {
            self.f_anon_939(&k_5932, &S_5934, &self.g_M_5907);
        }
        y_3_9030 = 0;;
        'l12: while (y_3_9030 < 64) {
            i_8_8999 = self.f_pI_615_0(0, y_3_9030);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_8999 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_8999 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_8999 - 3); let t82 = self.g_B_4029.r().geti(i_8_8999); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_9000 = self.f_pI_615_0(127, y_3_9030);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_9000 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_9000 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_9000 + 3); let t91 = self.g_B_4029.r().geti(i_9_9000); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_9030 = y_3_9030 + 1;
        }
        j_4_9015 = 1;;
        'l13: while (j_4_9015 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_9015)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_9015)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_9015 = j_4_9015 + 1;
        }
        ss_5976 = self.f_n3_629(&(if self.g_def_5904.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_5943);
        ez_5977 = 0.0;
        rk_5980 = 1.0;
        if (self.g_def_5904.pal_.get().some() && (w3_5943[0] < 0.999)) {
            i_10_9001 = 0;;
            'l14: while (i_10_9001 < 12) {
                ez_5977 = (ez_5977 + (S_5934.W_.r().get(i_10_9001) * ((self.g_EDGE_4114.r().at(i_10_9001)[0] * w3_5943[1]) + (self.g_EDGE_4114.r().at(i_10_9001)[1] * w3_5943[2]))));;
                i_10_9001 = i_10_9001 + 1;
            }
            rk_5980 = w3_5943[0];;
        }
        tr_5981 = { let t98 = self.g_def_5904.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_5982 = (tr_5981[0] * ss_5976);
        s1_5983 = (tr_5981[1] * ss_5976);
        s2_5984 = (tr_5981[2] * ss_5976);
        sa_5985 = k_5932.sa_.get();
        Z_5986 = self.g_B_4029.get();
        y_4_9031 = 0;; o_2_8990 = 0;;
        'l15: while (y_4_9031 < 64) {
            x_5_9026 = 0;; i_11_9002 = self.f_pI_615_0(0, y_4_9031);;
            'l16: while (x_5_9026 < 128) {
                m_5987 = Z_5986.geti(i_11_9002);;
                d_5988 = l_g_D_5908.get(m_5987);;
                p_3_9020 = (((m_5987 * 32) + l_g_GM_5920.geti(((y_4_9031 * 128) + x_5_9026))) * 3);;
                r_5990 = l_g_LUT_5913.get(p_3_9020);;
                g_5991 = l_g_LUT_5913.get((p_3_9020 + 1));;
                b_5992 = l_g_LUT_5913.get((p_3_9020 + 2));;
                if !(l_g_EM_5916.geti(m_5987) != 0) {
                    u1_5993 = l_g_DN_5909.get(Z_5986.geti((i_11_9002 - 136)));;
                    l1_5994 = l_g_DN_5909.get(Z_5986.geti((i_11_9002 - 1)));;
                    if !(l_g_NS_5917.geti(m_5987) != 0) {
                        s_5989 = 0.0;;
                        if (u1_5993 > d_5988) {
                            s_5989 = 0.3;;
                        } else {
                            if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 + 136))) > d_5988) {
                                s_5989 = 0.26;;
                            } else {
                                if (l1_5994 > d_5988) {
                                    s_5989 = 0.26;;
                                } else {
                                    if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 + 1))) > d_5988) {
                                        s_5989 = 0.16;;
                                    } else {
                                        if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - (2 * 136)))) > d_5988) {
                                            s_5989 = 0.19;;
                                        } else {
                                            if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 + (2 * 136)))) > d_5988) {
                                                s_5989 = 0.16;;
                                            } else {
                                                if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - 2))) > d_5988) {
                                                    s_5989 = 0.15;;
                                                } else {
                                                    if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - (3 * 136)))) > d_5988) {
                                                        s_5989 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 + (3 * 136)))) > d_5988) {
                                                            s_5989 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - 3))) > d_5988) {
                                                                s_5989 = 0.06;;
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
                        if tr(s_5989) {
                            r_5990 = (r_5990 * (1.0 - (s_5989 * s0_5982)));;
                            g_5991 = (g_5991 * (1.0 - (s_5989 * s1_5983)));;
                            b_5992 = (b_5992 * (1.0 - (s_5989 * s2_5984)));;
                        }
                    }
                    if ((((ez_5977 > 0.02) && !(l_g_NS_5917.geti(m_5987) != 0)) && (d_5988 > 0.85)) && (l_g_RIM_5914.get((m_5987 * 3)) >= 0.0)) {
                        s_3_9040 = (d_5988 - 0.4);;
                        if ((u1_5993 < s_3_9040) || ((if ((x_5_9026 as f64) < gx_5973) { l_g_DN_5909.get(Z_5986.geti((i_11_9002 + 1))) } else { l1_5994 }) < s_3_9040)) {
                            eg_5978 = ((ez_5977 * (0.16 + (((1 * l_g_GM_5920.geti(((y_4_9031 * 128) + x_5_9026))) as f64) / ((32 - 1) as f64)))) * (if (u1_5993 < s_3_9040) { 1.0 } else { 0.8 }));;
                            if (eg_5978 > 0.9) {
                                eg_5978 = 0.9;;
                            }
                            r_5990 = (r_5990 + ((gc_5947.get(0) - r_5990) * eg_5978));;
                            g_5991 = (g_5991 + ((gc_5947.get(1) - g_5991) * eg_5978));;
                            b_5992 = (b_5992 + ((gc_5947.get(2) - b_5992) * eg_5978));;
                        }
                    }
                    s_4_9041 = (m_5987 * 3);;
                    if (l_g_RIM_5914.get(s_4_9041) >= 0.0) {
                        if (u1_5993 < d_5988) {
                            if (((sa_5985 > 0.05) && !(l_g_NS_5917.geti(m_5987) != 0)) && !(l_g_NC_5918.geti(m_5987) != 0)) {
                                r_5990 = (r_5990 + ((l_g_SNO_5915.get(s_4_9041) - r_5990) * sa_5985));;
                                g_5991 = (g_5991 + ((l_g_SNO_5915.get((s_4_9041 + 1)) - g_5991) * sa_5985));;
                                b_5992 = (b_5992 + ((l_g_SNO_5915.get((s_4_9041 + 2)) - b_5992) * sa_5985));;
                            } else {
                                r_5990 = (r_5990 + ((rk_5980 * l_g_RIM_5914.get(s_4_9041)) * (1.0 - (r_5990 / 255.0))));;
                                g_5991 = (g_5991 + ((rk_5980 * l_g_RIM_5914.get((s_4_9041 + 1))) * (1.0 - (g_5991 / 255.0))));;
                                b_5992 = (b_5992 + ((rk_5980 * l_g_RIM_5914.get((s_4_9041 + 2))) * (1.0 - (b_5992 / 255.0))));;
                            }
                        } else {
                            if (l1_5994 < d_5988) {
                                s0b_5979 = (0.5 * rk_5980);;
                                r_5990 = (r_5990 + ((l_g_RIM_5914.get(s_4_9041) * s0b_5979) * (1.0 - (r_5990 / 255.0))));;
                                g_5991 = (g_5991 + ((l_g_RIM_5914.get((s_4_9041 + 1)) * s0b_5979) * (1.0 - (g_5991 / 255.0))));;
                                b_5992 = (b_5992 + ((l_g_RIM_5914.get((s_4_9041 + 2)) * s0b_5979) * (1.0 - (b_5992 / 255.0))));;
                            } else {
                                if ((((sa_5985 > 0.4) && !(l_g_NS_5917.geti(m_5987) != 0)) && !(l_g_NC_5918.geti(m_5987) != 0)) && (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - (2 * 136)))) < d_5988)) {
                                    p_4_9021 = ((sa_5985 - 0.4) * 1.1);;
                                    r_5990 = (r_5990 + ((l_g_SNO_5915.get(s_4_9041) - r_5990) * p_4_9021));;
                                    g_5991 = (g_5991 + ((l_g_SNO_5915.get((s_4_9041 + 1)) - g_5991) * p_4_9021));;
                                    b_5992 = (b_5992 + ((l_g_SNO_5915.get((s_4_9041 + 2)) - b_5992) * p_4_9021));;
                                } else {
                                    if (((((sa_5985 > 0.7) && !(l_g_NS_5917.geti(m_5987) != 0)) && !(l_g_NC_5918.geti(m_5987) != 0)) && (d_5988 > 3.0)) && (l_g_DN_5909.get(Z_5986.geti((i_11_9002 - (3 * 136)))) < d_5988)) {
                                        p_5_9022 = 0.5;;
                                        r_5990 = (r_5990 + ((l_g_SNO_5915.get(s_4_9041) - r_5990) * p_5_9022));;
                                        g_5991 = (g_5991 + ((l_g_SNO_5915.get((s_4_9041 + 1)) - g_5991) * p_5_9022));;
                                        b_5992 = (b_5992 + ((l_g_SNO_5915.get((s_4_9041 + 2)) - b_5992) * p_5_9022));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8990, r_5990);;
                l_g_fb_5.set((o_2_8990 + 1), g_5991);;
                l_g_fb_5.set((o_2_8990 + 2), b_5992);;
                x_5_9026 = x_5_9026 + 1; i_11_9002 = i_11_9002 + 1; o_2_8990 = (o_2_8990 + 3);;
            }
            y_4_9031 = y_4_9031 + 1;
        }
        if (!self.g_def_5904.noBank_.get() && (S_5934.bo_.get() > 0.05)) {
            self.f_warm_652((S_5934.bp_.get()[0] + 3.0), (S_5934.bp_.get()[1] + 17.0), 26, (0.24 * S_5934.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_5904.post_.get().some() {
            self.f_anon_940(&k_5932, &S_5934, &self.g_M_5907);
        }
        if !self.g_def_5904.ownWx_.get() {
            self.f_splashes_647(&k_5932, &S_5934, &self.g_M_5907, &self.g_def_5904);
            self.f_rainStrips_645(&k_5932, &S_5934, wn_5942, 5);
            self.f_flakes_646(&k_5932, &S_5934, 5);
        }
    }

    fn f___frame_1044(&self, op_6820: f64, t_6821: f64, dt_6822: f64, tod_6823: Sym, wx_6824: Sym, wind_6825: f64, page_6826: Sym, haze_6827: f64, lights_6828: bool, k_6829: f64, tt_6830: f64, p_6831: f64) {
        let mut o_6832: R<S0> = <R<S0>>::u();
        let mut a_6833: R<S1> = <R<S1>>::u();
        let mut q_6834: R<S2> = <R<S2>>::u();
        let mut q_2_9370: R<S2> = <R<S2>>::u();
        let mut q_4_9372: R<S2> = <R<S2>>::u();
        let mut a_2_9373: R<S1> = <R<S1>>::u();
        let mut a_3_9374: R<S1> = <R<S1>>::u();
        let mut a_4_9375: R<S1> = <R<S1>>::u();
        if (op_6820 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6832 = R::new(S0 { tod_: Cell::new(tod_6823), wx_: Cell::new(wx_6824), wind_: Cell::new(wind_6825), haze_: Cell::new(haze_6827), lights_: Cell::new(lights_6828), future_: Cell::new(wx_6824), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6826) });
        self.g___c_308.t_.set(t_6821);;
        self.g___c_308.dt_.set(dt_6822);;
        if (op_6820 == 1.0) {
            q_6834 = self.f_evCtx_154(&o_6832, &self.g___c_308);;
            a_6833 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6829)), t0_: Cell::new(t_6821), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6830), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6833.clone());;
            if (a_6833.d_.r().start_.get()).some() {
                self.call0((a_6833.d_.r().start_.get()), &a_6833.clone(), &q_6834.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6833.skip_.get());;
            self.g___dur_311.set(a_6833.dur_.get());;
            if a_6833.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6820 == 2.0) {
            a_2_9373 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9373.clone().some() {
                a_2_9373.tt_.set(tt_6830);;
                a_2_9373.p_.set(p_6831);;
                if (a_2_9373.d_.r().draw_.get()).some() {
                    q_2_9370 = self.f_evCtx_154(&o_6832, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_9373.d_.r().draw_.get()), &a_2_9373.clone(), &q_2_9370.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6820 == 3.0) {
            a_3_9374 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9374.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9374.d_.r().end_.get()).some() {
                    q_4_9372 = self.f_evCtx_154(&o_6832, &self.g___c_308);;
                    self.call2((a_3_9374.d_.r().end_.get()), &a_3_9374.clone(), &q_4_9372.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9375 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9375.clone().some() {
            a_4_9375.tt_.set(tt_6830);;
            a_4_9375.p_.set(p_6831);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_923(&self.g___c_308, &o_6832);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_3(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_1(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7260: i64 = 0;
        let mut y_2_7261: i64 = 0;
        x_2_7260 = x_1316;;
        y_2_7261 = y_1317;;
        if ((((x_2_7260 < 0) || (y_2_7261 < 0)) || (x_2_7260 >= 128)) || (y_2_7261 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7261 * 128) + x_2_7260)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7260, y_2_7261, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_8214: i64 = 0;
        let mut y_2_8215: i64 = 0;
        x_2_8214 = i64f(m::floor(x_4208));;
        y_2_8215 = i64f(m::floor(y_4209));;
        if (((((x_2_8214 >= 0) && (y_2_8215 >= 0)) && (x_2_8214 < 128)) && (y_2_8215 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8214, y_2_8215))) < d_4210)) {
            self.f_ep_141(x_2_8214, y_2_8215, &col_4211, a_4212);
        }
    }

    fn f_anon_942(&self, e_6009: &R<S1>) {
        let mut p_6010: f64 = f64::NAN;
        let mut a_6011: f64 = f64::NAN;
        let mut i_6012: i64 = 0;
        p_6010 = e_6009.p_.get();
        a_6011 = self.f_env_151(p_6010, 0.2, 0.6);
        i_6012 = 0;;
        'l1: while (i_6012 < 12) {
            self.f_pd_626(((98.0 - (p_6010 * 34.0)) + (i_6012 as f64)), ((5.0 + (p_6010 * 9.0)) - ((i_6012 as f64) * 0.35)), 0.3, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6011 * (1.0 - ((i_6012 as f64) / 12.0))));
            i_6012 = i_6012 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            942 => { self.f_anon_942(a0_); },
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

    fn f_anon_974(&self, x_6325: f64) -> f64 {
        return (if (x_6325 < 96.0) { (((41.5 - (2.6 * self.f_gs_624(x_6325, 60, 9))) - (1.2 * self.f_gs_624(x_6325, 50, 6))) + ((if (x_6325 > 66.0) { 9 } else { 0 }) as f64)) } else { (39.0 - (3.0 * self.f_gs_624(x_6325, 112, 14))) });
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            974 => self.f_anon_974(a0_),
            _ => undef_fn(f_),
        }
    }
}
