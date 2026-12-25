// Converted from the JS world "campfireridge" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("campfireridge.bin");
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
    rn_: JC<Arr<R<S22>>>,
    hs_: JC<Arr<R<S23>>>,
    fk2_: JC<Arr<R<S24>>>,
    sp2_: JC<Arr<R<S25>>>,
    em_: JC<Arr<R<S26>>>,
    hp_: JC<Arr<[f64; 3]>>,
    Ld_: JC<Arr<f64>>,
    Gd_: JC<Arr<f64>>,
    P_: JC<Arr<f64>>,
    G_: JC<Arr<f64>>,
    lm_: Cell<f64>,
    fi_: Cell<f64>,
    smo_: Cell<f64>,
    wd_: Cell<f64>,
    lf_: Cell<f64>,
    lft_: Cell<f64>,
    lfi_: Cell<f64>,
    rbt_: Cell<f64>,
    rbv_: Cell<f64>,
    wet_: Cell<bool>,
    sunk_: Cell<f64>,
    sno_: Cell<f64>,
    fz_: Cell<f64>,
    sa2_: Cell<f64>,
    bg_: Cell<f64>,
    mi_: Cell<f64>,
    ea_: Cell<f64>,
    ss_: Cell<f64>,
    lt_: Cell<f64>,
    flr_: Cell<f64>,
    slu_: Cell<f64>,
    gu_: Cell<f64>,
    gus_: Cell<f64>,
    trx_: Cell<f64>,
    bo2_: Cell<f64>,
    bot_: Cell<f64>,
    lid_: Cell<f64>,
    swg_: Cell<f64>,
    sli_: Cell<f64>,
    tsn_: Cell<f64>,
    bou_: Cell<f64>,
    fx_: Cell<f64>,
    fxd_: Cell<f64>,
    fxt_: Cell<f64>,
    fxs_: Cell<f64>,
    fxm_: Cell<f64>,
    fxl_: Cell<f64>,
    stm_: Cell<f64>,
    puf_: Cell<f64>,
    W_: JC<Arr<f64>>,
    T_: Cell<f64>,
    wr_: Cell<f64>,
    dfa_: Cell<f64>,
    wv_: Cell<f64>,
    lx_: Cell<f64>,
    kx_: Cell<f64>,
    cl_: Cell<f64>,
    sfr_: JC<R<S27>>,
    anyf_: Cell<bool>,
    base_: JC<Ta<u8>>,
    buf_: JC<Ta<u8>>,
    la_: Cell<f64>,
    st_: Cell<f64>,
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
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { k0_: Ld::ld(r), wi_: Ld::ld(r), H_: Ld::ld(r), rn_: Ld::ld(r), hs_: Ld::ld(r), fk2_: Ld::ld(r), sp2_: Ld::ld(r), em_: Ld::ld(r), hp_: Ld::ld(r), Ld_: Ld::ld(r), Gd_: Ld::ld(r), P_: Ld::ld(r), G_: Ld::ld(r), lm_: Ld::ld(r), fi_: Ld::ld(r), smo_: Ld::ld(r), wd_: Ld::ld(r), lf_: Ld::ld(r), lft_: Ld::ld(r), lfi_: Ld::ld(r), rbt_: Ld::ld(r), rbv_: Ld::ld(r), wet_: Ld::ld(r), sunk_: Ld::ld(r), sno_: Ld::ld(r), fz_: Ld::ld(r), sa2_: Ld::ld(r), bg_: Ld::ld(r), mi_: Ld::ld(r), ea_: Ld::ld(r), ss_: Ld::ld(r), lt_: Ld::ld(r), flr_: Ld::ld(r), slu_: Ld::ld(r), gu_: Ld::ld(r), gus_: Ld::ld(r), trx_: Ld::ld(r), bo2_: Ld::ld(r), bot_: Ld::ld(r), lid_: Ld::ld(r), swg_: Ld::ld(r), sli_: Ld::ld(r), tsn_: Ld::ld(r), bou_: Ld::ld(r), fx_: Ld::ld(r), fxd_: Ld::ld(r), fxt_: Ld::ld(r), fxs_: Ld::ld(r), fxm_: Ld::ld(r), fxl_: Ld::ld(r), stm_: Ld::ld(r), puf_: Ld::ld(r), W_: Ld::ld(r), T_: Ld::ld(r), wr_: Ld::ld(r), dfa_: Ld::ld(r), wv_: Ld::ld(r), lx_: Ld::ld(r), kx_: Ld::ld(r), cl_: Ld::ld(r), sfr_: Ld::ld(r), anyf_: Ld::ld(r), base_: Ld::ld(r), buf_: Ld::ld(r), la_: Ld::ld(r), st_: Ld::ld(r), sn_: Ld::ld(r), dr_: Ld::ld(r), cx_: Ld::ld(r), hz_: Ld::ld(r), bo_: Ld::ld(r), bt_: Ld::ld(r), bi_: Ld::ld(r), bp_: Ld::ld(r), sp_: Ld::ld(r), rf_: Ld::ld(r), fk_: Ld::ld(r), page_: Ld::ld(r), wy_: Ld::ld(r), W1_: Ld::ld(r), e2_: Ld::ld(r), e3_: Ld::ld(r), k_: Ld::ld(r), M_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S42>>,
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
    e_: Cell<f64>,
    lm_: JC<Arr<Arr<f64>>>,
    off_: JC<Arr<Arr<f64>>>,
    bank_: Cell<f64>,
    blt_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { g_: Ld::ld(r), nc_: Ld::ld(r), nr_: Ld::ld(r), ns_: Ld::ld(r), e_: Ld::ld(r), lm_: Ld::ld(r), off_: Ld::ld(r), bank_: Ld::ld(r), blt_: Ld::ld(r) } } }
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
    mats_: JC<R<S31>>,
    pal_: JC<R<S32>>,
    gl_: JC<R<S29>>,
    sh_: Cell<[f64; 3]>,
    rc_: Cell<[f64; 3]>,
    build_: Cell<u16>,
    init_: Cell<u16>,
    dyn__: Cell<u16>,
    post_: Cell<u16>,
    ev_: JC<Arr<R<S43>>>,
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
    v_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    g_: Cell<f64>,
    vx_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), g_: Ld::ld(r), vx_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    t_: Cell<f64>,
    rg_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), t_: Ld::ld(r), rg_: Ld::ld(r) } } }
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    a_: Cell<f64>,
    l_: Cell<f64>,
    ph_: Cell<f64>,
    b_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), a_: Ld::ld(r), l_: Ld::ld(r), ph_: Ld::ld(r), b_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S27 {
    m_: JC<R<S38>>,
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
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S28 {
    ord: Ord_,
    /// tL tR tS pine lge gr ge gp fr mel pud flo slu sky lk fah moon mo2 co lgf cl3 cl1 cl2 ov3 of ov of2 ov2 of3 fal cab cbr cbw trn trw mi1 mi2 mi3 trk inn in2 tp pil bdr bds lpf lwl lw tF wd fls lgb lbe f1 f2 f3 iro kt ktd kth fo fw fk p1c p1d p1s p2 p2s m3 tun m4 lgs lgt mg mgl sts st th5 th4 th3 th2 th1 p1 fall trl um1 um2 um3 pp ck4 ck5 blt water
    d: [Cell<f64>; 93],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 93] = [Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(141), Sym(142), Sym(143), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(140), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 145 => Some(0), 146 => Some(1), 147 => Some(2), 148 => Some(3), 149 => Some(4), 150 => Some(5), 151 => Some(6), 152 => Some(7), 153 => Some(8), 154 => Some(9), 155 => Some(10), 156 => Some(11), 157 => Some(12), 158 => Some(13), 159 => Some(14), 160 => Some(15), 161 => Some(16), 162 => Some(17), 163 => Some(18), 164 => Some(19), 165 => Some(20), 166 => Some(21), 167 => Some(22), 168 => Some(23), 169 => Some(24), 170 => Some(25), 171 => Some(26), 172 => Some(27), 173 => Some(28), 174 => Some(29), 175 => Some(30), 176 => Some(31), 177 => Some(32), 178 => Some(33), 179 => Some(34), 180 => Some(35), 181 => Some(36), 182 => Some(37), 183 => Some(38), 184 => Some(39), 185 => Some(40), 186 => Some(41), 187 => Some(42), 188 => Some(43), 189 => Some(44), 190 => Some(45), 191 => Some(46), 192 => Some(47), 193 => Some(48), 194 => Some(49), 195 => Some(50), 196 => Some(51), 197 => Some(52), 198 => Some(53), 199 => Some(54), 200 => Some(55), 201 => Some(56), 202 => Some(57), 203 => Some(58), 204 => Some(59), 205 => Some(60), 206 => Some(61), 207 => Some(62), 208 => Some(63), 209 => Some(64), 141 => Some(65), 142 => Some(66), 143 => Some(67), 210 => Some(68), 211 => Some(69), 212 => Some(70), 213 => Some(71), 214 => Some(72), 215 => Some(73), 216 => Some(74), 217 => Some(75), 218 => Some(76), 219 => Some(77), 220 => Some(78), 221 => Some(79), 222 => Some(80), 223 => Some(81), 140 => Some(82), 224 => Some(83), 225 => Some(84), 226 => Some(85), 227 => Some(86), 228 => Some(87), 229 => Some(88), 230 => Some(89), 231 => Some(90), 232 => Some(91), 233 => Some(92), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S29 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S30>>; 12],
    x: Extra<R<S30>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 12] = [Sym(136), Sym(264), Sym(133), Sym(135), Sym(134), Sym(265), Sym(266), Sym(267), Sym(137), Sym(138), Sym(139), Sym(268)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 264 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 265 => Some(5), 266 => Some(6), 267 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 268 => Some(11), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> R<S30> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S30>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    x_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    r_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
    s_: Cell<[f64; 3]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S31 {
    /// sky mo2 moon cl3 cl1 cl2 th5 th4 th3 th2 th1 ov3 of ov of2 ov2 of3 p1 p1s p1c p1d mi1 p2 p2s fal fah mi2 m3 tun trn trw cab cbr cbw lk mi3 m4 fall pine trk trl gr ge gp fr pud flo fls slu mel inn in2 bdr bds pil tL tR tF tS tp lgs lge lgt mg mgl iro lgb lbe co f1 f2 f3 lgf st sts kt kth ktd wd lpf lw lwl fo fw fk um1 um2 um3 pp
    d: [JC<R<S14>>; 89],
    x: Extra<R<S14>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 89] = [Sym(158), Sym(162), Sym(161), Sym(165), Sym(166), Sym(167), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(140), Sym(141), Sym(208), Sym(209), Sym(180), Sym(142), Sym(143), Sym(174), Sym(160), Sym(181), Sym(210), Sym(211), Sym(178), Sym(179), Sym(175), Sym(176), Sym(177), Sym(159), Sym(182), Sym(212), Sym(224), Sym(148), Sym(183), Sym(225), Sym(150), Sym(151), Sym(152), Sym(153), Sym(155), Sym(156), Sym(195), Sym(157), Sym(154), Sym(184), Sym(185), Sym(188), Sym(189), Sym(187), Sym(145), Sym(146), Sym(193), Sym(147), Sym(186), Sym(213), Sym(149), Sym(214), Sym(215), Sym(216), Sym(201), Sym(196), Sym(197), Sym(163), Sym(198), Sym(199), Sym(200), Sym(164), Sym(218), Sym(217), Sym(202), Sym(204), Sym(203), Sym(194), Sym(190), Sym(192), Sym(191), Sym(205), Sym(206), Sym(207), Sym(226), Sym(227), Sym(228), Sym(229)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 158 => Some(0), 162 => Some(1), 161 => Some(2), 165 => Some(3), 166 => Some(4), 167 => Some(5), 219 => Some(6), 220 => Some(7), 221 => Some(8), 222 => Some(9), 223 => Some(10), 168 => Some(11), 169 => Some(12), 170 => Some(13), 171 => Some(14), 172 => Some(15), 173 => Some(16), 140 => Some(17), 141 => Some(18), 208 => Some(19), 209 => Some(20), 180 => Some(21), 142 => Some(22), 143 => Some(23), 174 => Some(24), 160 => Some(25), 181 => Some(26), 210 => Some(27), 211 => Some(28), 178 => Some(29), 179 => Some(30), 175 => Some(31), 176 => Some(32), 177 => Some(33), 159 => Some(34), 182 => Some(35), 212 => Some(36), 224 => Some(37), 148 => Some(38), 183 => Some(39), 225 => Some(40), 150 => Some(41), 151 => Some(42), 152 => Some(43), 153 => Some(44), 155 => Some(45), 156 => Some(46), 195 => Some(47), 157 => Some(48), 154 => Some(49), 184 => Some(50), 185 => Some(51), 188 => Some(52), 189 => Some(53), 187 => Some(54), 145 => Some(55), 146 => Some(56), 193 => Some(57), 147 => Some(58), 186 => Some(59), 213 => Some(60), 149 => Some(61), 214 => Some(62), 215 => Some(63), 216 => Some(64), 201 => Some(65), 196 => Some(66), 197 => Some(67), 163 => Some(68), 198 => Some(69), 199 => Some(70), 200 => Some(71), 164 => Some(72), 218 => Some(73), 217 => Some(74), 202 => Some(75), 204 => Some(76), 203 => Some(77), 194 => Some(78), 190 => Some(79), 192 => Some(80), 191 => Some(81), 205 => Some(82), 206 => Some(83), 207 => Some(84), 226 => Some(85), 227 => Some(86), 228 => Some(87), 229 => Some(88), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// clear cloudy rain snow storm windy partly fog downpour hail sleet lightning
    d: [JC<R<S33>>; 12],
    x: Extra<R<S33>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 12] = [Sym(136), Sym(264), Sym(133), Sym(135), Sym(134), Sym(265), Sym(266), Sym(267), Sym(137), Sym(138), Sym(139), Sym(268)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 264 => Some(1), 133 => Some(2), 135 => Some(3), 134 => Some(4), 265 => Some(5), 266 => Some(6), 267 => Some(7), 137 => Some(8), 138 => Some(9), 139 => Some(10), 268 => Some(11), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> R<S33> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S33>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// sky mo2 moon cl1 cl2 cl3 th5 th4 th3 th2 th1 ov ov3 ov2 of of2 of3 p2 p2s m3 m4 pine trk trl tun p1 p1s p1c p1d mi1 mi2 mi3 fal fah lk gr ge gp fr mel pud flo fls fall slu inn in2 tL tR tF tS tp iro lgs lge lgt lpf st sts wd lw bdr bds pil mg mgl lgb lbe lgf kt kth ktd co fo fw fk trn trw cab cbr cbw f1 f2 f3 lwl
    d: [JC<Arr<Arr<f64>>>; 85],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 85] = [Sym(158), Sym(162), Sym(161), Sym(166), Sym(167), Sym(165), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(170), Sym(168), Sym(172), Sym(169), Sym(171), Sym(173), Sym(142), Sym(143), Sym(210), Sym(212), Sym(148), Sym(183), Sym(225), Sym(211), Sym(140), Sym(141), Sym(208), Sym(209), Sym(180), Sym(181), Sym(182), Sym(174), Sym(160), Sym(159), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(195), Sym(224), Sym(157), Sym(184), Sym(185), Sym(145), Sym(146), Sym(193), Sym(147), Sym(186), Sym(201), Sym(213), Sym(149), Sym(214), Sym(190), Sym(218), Sym(217), Sym(194), Sym(192), Sym(188), Sym(189), Sym(187), Sym(215), Sym(216), Sym(196), Sym(197), Sym(164), Sym(202), Sym(204), Sym(203), Sym(163), Sym(205), Sym(206), Sym(207), Sym(178), Sym(179), Sym(175), Sym(176), Sym(177), Sym(198), Sym(199), Sym(200), Sym(191)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 158 => Some(0), 162 => Some(1), 161 => Some(2), 166 => Some(3), 167 => Some(4), 165 => Some(5), 219 => Some(6), 220 => Some(7), 221 => Some(8), 222 => Some(9), 223 => Some(10), 170 => Some(11), 168 => Some(12), 172 => Some(13), 169 => Some(14), 171 => Some(15), 173 => Some(16), 142 => Some(17), 143 => Some(18), 210 => Some(19), 212 => Some(20), 148 => Some(21), 183 => Some(22), 225 => Some(23), 211 => Some(24), 140 => Some(25), 141 => Some(26), 208 => Some(27), 209 => Some(28), 180 => Some(29), 181 => Some(30), 182 => Some(31), 174 => Some(32), 160 => Some(33), 159 => Some(34), 150 => Some(35), 151 => Some(36), 152 => Some(37), 153 => Some(38), 154 => Some(39), 155 => Some(40), 156 => Some(41), 195 => Some(42), 224 => Some(43), 157 => Some(44), 184 => Some(45), 185 => Some(46), 145 => Some(47), 146 => Some(48), 193 => Some(49), 147 => Some(50), 186 => Some(51), 201 => Some(52), 213 => Some(53), 149 => Some(54), 214 => Some(55), 190 => Some(56), 218 => Some(57), 217 => Some(58), 194 => Some(59), 192 => Some(60), 188 => Some(61), 189 => Some(62), 187 => Some(63), 215 => Some(64), 216 => Some(65), 196 => Some(66), 197 => Some(67), 164 => Some(68), 202 => Some(69), 204 => Some(70), 203 => Some(71), 163 => Some(72), 205 => Some(73), 206 => Some(74), 207 => Some(75), 178 => Some(76), 179 => Some(77), 175 => Some(78), 176 => Some(79), 177 => Some(80), 198 => Some(81), 199 => Some(82), 200 => Some(83), 191 => Some(84), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: JC<Arr<[f64; 2]>>,
    _5_: JC<Arr<[f64; 2]>>,
    _6_: Cell<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
pub struct S35 {
    fox0_: JC<Arr<Sym>>,
    fox1_: JC<Arr<Sym>>,
    foxf_: JC<Arr<Sym>>,
    foxsit_: JC<Arr<Sym>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { fox0_: Ld::ld(r), fox1_: Ld::ld(r), foxf_: Ld::ld(r), foxsit_: Ld::ld(r) } } }
pub struct S36 {
    /// a w h e n
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 5] = [Sym(99), Sym(121), Sym(106), Sym(103), Sym(112)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 121 => Some(1), 106 => Some(2), 103 => Some(3), 112 => Some(4), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> f64 { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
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
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S38 {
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
    en_: JC<Arr<R<S39>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S39 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S40 {
    /// rain downpour hail sleet
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S40: [Sym; 4] = [Sym(133), Sym(137), Sym(138), Sym(139)];
#[inline] fn K_S40_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 137 => Some(1), 138 => Some(2), 139 => Some(3), _ => None } }
impl S40 {
    fn dg(&self, k: Sym) -> f64 { match K_S40_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S40_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S41 {
    _0_: JC<Arr<f64>>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<f64>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S42 {
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 {  } } }
pub struct S43 {
    id_: Cell<Sym>,
    mean_: Cell<f64>,
    dur_: Cell<f64>,
    night_: Cell<bool>,
    ok_: Cell<u16>,
    draw_: Cell<u16>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { id_: Ld::ld(r), mean_: Ld::ld(r), dur_: Ld::ld(r), night_: Ld::ld(r), ok_: Ld::ld(r), draw_: Ld::ld(r) } } }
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
    g_FIRE_5733: Arr<[f64; 3]>,
    g_LAMP_5734: Arr<[f64; 3]>,
    g_SMO_5735: Arr<[f64; 3]>,
    g_WET_5736: R<S40>,
    g_LGE_5737: Arr<[f64; 2]>,
    g_AN_5739: R<S35>,
    g_mats_5745: R<S31>,
    g_pal_5746: R<S32>,
    g_SINT_5753: Ta<f32>,
    g_CLD_5758: NMap<Arr<[f64; 6]>>,
    g_CL0_5759: [f64; 6],
    g_CLP_5760: Arr<Ta<f64>>,
    g_FAIR_5763: Arr<R<S34>>,
    g_TG_5776: Arr<[f64; 4]>,
    g_TL_5777: Arr<[f64; 2]>,
    g_EDGE__5782: JC<Arr<[f64; 2]>>,
    g_CAP_5783: JC<Ta<u8>>,
    g_TENTM_5784: JC<Ta<u8>>,
    g_MW_5785: JC<Ta<f32>>,
    g_GRM_5786: JC<Ta<u8>>,
    g_RBC_5799: Arr<[f64; 3]>,
    g_FLA_5804: Arr<[f64; 4]>,
    g_SKYMASK_5807: Ta<u8>,
    g_def_5882: R<S19>,
    g_names_5883: Arr<Sym>,
    g_M_5885: R<S28>,
    g_D_5886: Ta<f32>,
    g_DN_5887: Ta<f32>,
    g_LUT_5891: Ta<f32>,
    g_RIM_5892: Ta<f32>,
    g_SNO_5893: Ta<f32>,
    g_EM_5894: Ta<u8>,
    g_NS_5895: Ta<u8>,
    g_NC_5896: Ta<u8>,
    g_GM_5898: Ta<u8>,
    g_gkey_5899: Cell<f64>,
    g_PK9_5900: Ta<f64>,
    g_PQ9_5901: Ta<f64>,
    g_pkS_5902: JC<R<S8>>,
    g_pkH_5903: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "campfireridge";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_B_4029: Ld::ld(r), g_DD_4030: Ld::ld(r), g_CE_4049: Ld::ld(r), g_WXN_4055: Ld::ld(r), g_PLAB_4057: Ld::ld(r), g_PKEY_4058: Ld::ld(r), g_TORN_4101: Ld::ld(r), g_EDGE_4114: Ld::ld(r), g_FIRE_5733: Ld::ld(r), g_LAMP_5734: Ld::ld(r), g_SMO_5735: Ld::ld(r), g_WET_5736: Ld::ld(r), g_LGE_5737: Ld::ld(r), g_AN_5739: Ld::ld(r), g_mats_5745: Ld::ld(r), g_pal_5746: Ld::ld(r), g_SINT_5753: Ld::ld(r), g_CLD_5758: Ld::ld(r), g_CL0_5759: Ld::ld(r), g_CLP_5760: Ld::ld(r), g_FAIR_5763: Ld::ld(r), g_TG_5776: Ld::ld(r), g_TL_5777: Ld::ld(r), g_EDGE__5782: Ld::ld(r), g_CAP_5783: Ld::ld(r), g_TENTM_5784: Ld::ld(r), g_MW_5785: Ld::ld(r), g_GRM_5786: Ld::ld(r), g_RBC_5799: Ld::ld(r), g_FLA_5804: Ld::ld(r), g_SKYMASK_5807: Ld::ld(r), g_def_5882: Ld::ld(r), g_names_5883: Ld::ld(r), g_M_5885: Ld::ld(r), g_D_5886: Ld::ld(r), g_DN_5887: Ld::ld(r), g_LUT_5891: Ld::ld(r), g_RIM_5892: Ld::ld(r), g_SNO_5893: Ld::ld(r), g_EM_5894: Ld::ld(r), g_NS_5895: Ld::ld(r), g_NC_5896: Ld::ld(r), g_GM_5898: Ld::ld(r), g_gkey_5899: Ld::ld(r), g_PK9_5900: Ld::ld(r), g_PQ9_5901: Ld::ld(r), g_pkS_5902: Ld::ld(r), g_pkH_5903: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1140(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_7670: i64 = 0;
        let mut k_3_7671: i64 = 0;
        let mut k_4_7672: i64 = 0;
        let mut i_2_7673: i64 = 0;
        let mut i_3_7674: i64 = 0;
        let mut i_4_7675: i64 = 0;
        let mut p_2_7680: i64 = 0;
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
        i_2_7673 = 0;;
        'l2: while (i_2_7673 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_7673 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_7673 = i_2_7673 + 1;
        }
        i_3_7674 = 0;;
        'l3: while (i_3_7674 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7674 = i_3_7674 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_7675 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_7675 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_7675 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_7675; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_7675, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_7675, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_7670 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_7675; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_7670) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_7671 = (H_3761.geti(i_4_7675) - p_3765);;
                    k_4_7672 = (if (k_3_7671 < (-1)) { 0 } else { (if (k_3_7671 < 0) { 1 } else { (if (k_3_7671 == 0) { 2 } else { (if (k_3_7671 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7680 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7675; let t6 = self.f_sym_594((4096 + (((p_2_7680 * 5) + k_4_7672) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_6524: Arr<f64> = <Arr<f64>>::u();
        c_2_6524 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6524.get(0));
        g_341 = self.f_lin_9(c_2_6524.get(1));
        b_342 = self.f_lin_9(c_2_6524.get(2));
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
        let mut l_2_6525: f64 = f64::NAN;
        let mut m_2_6526: f64 = f64::NAN;
        let mut s_2_6527: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6525 = ((l_347 * l_347) * l_347);;
        m_2_6526 = ((m_348 * m_348) * m_348);;
        s_2_6527 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6525) - (3.3077115913 * m_2_6526)) + (0.2309699292 * s_2_6527))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6525) + (2.6097574011 * m_2_6526)) - (0.3413193965 * s_2_6527))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6525) - (0.7034186147 * m_2_6526)) + (1.707614701 * s_2_6527))) as f64)]);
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
        let mut x_2_7854: i64 = 0;
        let mut y_2_7855: i64 = 0;
        x_2_7854 = x_4141;;
        y_2_7855 = y_4142;;
        if ((((x_2_7854 < 0) || (y_2_7855 < 0)) || (x_2_7854 >= 128)) || (y_2_7855 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7855 * 136) + x_2_7854) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_0(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = x_4145;;
        y_2_7857 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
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
        let mut i_2_7862: i64 = 0;
        let mut i_3_7863: i64 = 0;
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
            i_2_7862 = 0;;
            'l3: while (i_2_7862 < n_4166) {
                a_4169 = p_4161.get(i_2_7862);;
                b_4170 = p_4161.getf((((i_2_7862 + 1) as f64) % (n_4166 as f64)));;
                if ((a_4169[1] <= ((y_4167 as f64) + 0.5)) != (b_4170[1] <= ((y_4167 as f64) + 0.5))) {
                    let _ = xs_4168.push((a_4169[0] + (((((y_4167 as f64) + 0.5) - a_4169[1]) / (b_4170[1] - a_4169[1])) * (b_4170[0] - a_4169[0]))));
                }
                i_2_7862 = i_2_7862 + 1;
            }
            let _ = xs_4168.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_4172: f64 = b0_; let mut v_4173: f64 = b1_;         return (u_4172 - v_4173);
 });
            i_3_7863 = 0;;
            'l4: while ((i_3_7863 + 1) < xs_4168.len()) {
                x_4171 = i64f(m::ceil((xs_4168.get(i_3_7863) - 0.5)));;
                'l5: while ((x_4171 as f64) < ((xs_4168.get((i_3_7863 + 1)) - 0.5) + 0.001)) {
                    self.f_zs_616_0(x_4171, y_4167, m_4162);
                    x_4171 = x_4171 + 1;
                }
                i_3_7863 = (i_3_7863 + 2);;
            }
            y_4167 = y_4167 + 1;
        }
    }

    fn f_peak_1056(&self, ax_5978: i64, ay_5979: i64, lx_5980: i64, rx_5981: i64, by_5982: i64, l_5983: Sym, r_5984: Sym, cap_5985: f64, M_5973: &R<S28>) {
        let mut c_5986: f64 = f64::NAN;
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(lx_5980 as f64), (by_5982 as f64)], [((lx_5980 as f64) + (((ax_5978 - lx_5980) as f64) * 0.45)), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.36))], [((lx_5980 as f64) + (((ax_5978 - lx_5980) as f64) * 0.62)), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.66))], [(ax_5978 as f64), (ay_5979 as f64)], [((ax_5978 + 3) as f64), (by_5982 as f64)]]), M_5973.dg(l_5983));
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(ax_5978 as f64), (ay_5979 as f64)], [((ax_5978 as f64) + (((rx_5981 - ax_5978) as f64) * 0.3)), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.62))], [((ax_5978 as f64) + (((rx_5981 - ax_5978) as f64) * 0.62)), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.4))], [(rx_5981 as f64), (by_5982 as f64)], [((ax_5978 - 2) as f64), (by_5982 as f64)], [((ax_5978 + 2) as f64), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.5))], [((ax_5978 - 1) as f64), ((by_5982 as f64) - (((by_5982 - ay_5979) as f64) * 0.72))]]), M_5973.dg(r_5984));
        if tr(cap_5985) {
            c_5986 = (((by_5982 - ay_5979) as f64) * cap_5985);
            self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(ax_5978 as f64), (ay_5979 as f64)], [((ax_5978 as f64) - (c_5986 * 0.62)), ((ay_5979 as f64) + (c_5986 * 1.05))], [((ax_5978 as f64) - (c_5986 * 0.3)), ((ay_5979 as f64) + (c_5986 * 0.8))], [((ax_5978 - 1) as f64), ((ay_5979 as f64) + (c_5986 * 1.2))], [(ax_5978 as f64), ((ay_5979 as f64) + (c_5986 * 0.7))]]), M_5973.d[63].get());
            self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(ax_5978 as f64), (ay_5979 as f64)], [((ax_5978 as f64) + (c_5986 * 0.62)), ((ay_5979 as f64) + (c_5986 * 0.95))], [((ax_5978 as f64) + (c_5986 * 0.34)), ((ay_5979 as f64) + (c_5986 * 0.75))], [((ax_5978 + 1) as f64), ((ay_5979 as f64) + (c_5986 * 1.15))], [((ax_5978 as f64) - 0.5), ((ay_5979 as f64) + (c_5986 * 0.7))]]), M_5973.d[64].get());
        }
    }

    fn f_zr_617_1(&self, x_4145: i64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = x_4145;;
        y_2_7857 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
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

    fn f_zr_617_2(&self, x_4145: f64, y_4146: i64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = i64f(m::round(x_4145));;
        y_2_7857 = y_4146;;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_pinez_674(&self, cx_4605: f64, by_4606: i64, h_4607: f64, hw_4608: f64, m_4609: f64, ln_4610: f64) {
        let mut n_4612: i64 = 0;
        let mut t_4613: i64 = 0;
        let mut y0_4614: f64 = f64::NAN;
        let mut hh_4615: f64 = f64::NAN;
        let mut w_4616: f64 = f64::NAN;
        let mut q0_4617: f64 = f64::NAN;
        let mut q1_4618: f64 = f64::NAN;
        let mut ln_2_8029: f64 = f64::NAN;
        ln_2_8029 = { let t0 = ln_4610; if tr(t0) { t0 } else { 0.0 } };;
        n_4612 = (if (h_4607 < 15.0) { 1 } else { 3.max(i64f(m::round((h_4607 / 6.0)))) });
        t_4613 = 0;;
        'l1: while (t_4613 < n_4612) {
            y0_4614 = (((by_4606 as f64) - h_4607) + ((((t_4613 as f64) * h_4607) / (n_4612 as f64)) * 0.92));
            hh_4615 = ((h_4607 / (n_4612 as f64)) * 1.25);
            w_4616 = (hw_4608 * (0.42 + ((0.58 * ((t_4613 + 1) as f64)) / (n_4612 as f64))));
            q0_4617 = (ln_2_8029 * m::pow((((by_4606 as f64) - y0_4614) / h_4607), 1.6));
            q1_4618 = (ln_2_8029 * m::pow((m::max(0.0, (((by_4606 as f64) - y0_4614) - hh_4615)) / h_4607), 1.6));
            self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[((cx_4605 + 0.5) + q0_4617), y0_4614], [(((cx_4605 + w_4616) + 0.5) + q1_4618), (y0_4614 + hh_4615)], [(((cx_4605 - w_4616) + 0.5) + q1_4618), (y0_4614 + hh_4615)]]), m_4609);
            t_4613 = t_4613 + 1;
        }
        self.f_zr_617_2((cx_4605 - 0.5), (by_4606 - 2), 2, 3, m_4609);
    }

    fn f_gy_1044(&self, x_5846: f64) -> f64 {
        return (if (x_5846 < 26.0) { (56.0 + (m::sq(((26.0 - x_5846) / 5.0)) * 0.9)) } else { ((56.0 - (1.3 * m::sin(((x_5846 - 32.0) * 0.033)))) + (0.3 * m::sin((x_5846 * 0.4)))) });
    }

    fn f_zr_617_3(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = i64f(m::round(x_4145));;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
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
        let mut th_2_7868: i64 = 0;
        th_2_7868 = { let t0 = th_4179; if (t0 != 0) { t0 } else { 1 } };;
        n_4180 = 1.max(((x1_4176 - x0_4174).abs()).max((y1_4177 - y0_4175).abs()));
        o_4181 = (((th_2_7868 - 1) as f64) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + ((((x1_4176 - x0_4174) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_7868 == 1) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_1(x_4183, y_4184, th_2_7868, th_2_7868, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zr_617_4(&self, x_4145: f64, y_4146: f64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = i64f(m::round(x_4145));;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_anon_1055(&self, M_5973: &R<S28>) {
        let mut i_5974: i64 = 0;
        let mut x_5975: i64 = 0;
        let mut y_5976: i64 = 0;
        let mut x_2_8717: i64 = 0;
        self.f_zr_617_0(0, 0, 128, 64.0, M_5973.d[13].get());
        self.f_peak_1056((-4), 26, (-26), 20, 46, Sym(140), Sym(141), 0.4, &M_5973);
        self.f_peak_1056(60, 31, 46, 76, 48, Sym(140), Sym(141), 0.34, &M_5973);
        self.f_peak_1056(82, 32, 64, 100, 48, Sym(140), Sym(141), 0.32, &M_5973);
        self.f_peak_1056(38, 18, 14, 64, 48, Sym(140), Sym(141), 0.4, &M_5973);
        self.f_peak_1056(112, 19, 90, 136, 48, Sym(140), Sym(141), 0.38, &M_5973);
        self.f_zr_617_1(0, 43, 128, 21, M_5973.d[65].get());
        self.f_peak_1056(1, 36, (-14), 16, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[0.0, 50.0], [4.0, 41.0], [8.0, 38.6], [21.0, 38.0], [25.0, 41.0], [32.0, 50.0]]), M_5973.d[66].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[18.0, 38.4], [21.0, 38.0], [25.0, 41.0], [32.0, 50.0], [20.0, 50.0]]), M_5973.d[67].get());
        self.f_peak_1056(29, 34, 16, 46, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_peak_1056(50, 39, 38, 66, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_peak_1056(72, 36, 58, 90, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_peak_1056(94, 36, 80, 112, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_peak_1056(122, 34, 106, 140, 50, Sym(142), Sym(143), f64::NAN, &M_5973);
        self.f_zr_617_1(0, 46, 128, 18, M_5973.d[67].get());
        self.f_zh_622(1057, M_5973.d[68].get(), f64::NAN);
        (Arr::<[f64; 2]>::of(vec![[1.0, 5.0], [5.0, 4.0], [14.0, 5.0], [17.0, 4.0], [21.0, 5.0], [34.0, 4.0], [37.0, 6.0], [50.0, 5.0], [53.0, 6.0], [64.0, 6.0], [67.0, 5.0], [71.0, 7.0], [75.0, 5.0], [79.0, 6.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut d_5988: [f64; 2] = b0_;         self.f_pinez_674(d_5988[0], (if (d_5988[0] < 40.0) { 47 } else { 44 }), d_5988[1], 1.8, M_5973.d[68].get(), f64::NAN);
 });
        self.f_zr_617_1(0, 48, 62, 9, M_5973.d[14].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[40.0, 49.0], [47.0, 47.0], [64.0, 46.0], [64.0, 50.0], [48.0, 50.0]]), M_5973.d[68].get());
        self.f_zr_617_1(41, 44, 4, 4, M_5973.d[69].get());
        self.f_zr_617_1(42, 43, 2, 1, M_5973.d[69].get());
        self.f_zh_622(1059, M_5973.d[70].get(), f64::NAN);
        (Arr::<[f64; 2]>::of(vec![[0.0, 8.0], [4.0, 11.0], [8.0, 7.0], [12.0, 5.0], [20.0, 4.0], [24.0, 5.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut d_5990: [f64; 2] = b0_;         self.f_pinez_674(d_5990[0], 57, d_5990[1], 2.6, M_5973.d[70].get(), f64::NAN);
 });
        self.f_zh_622(1044, M_5973.d[5].get(), f64::NAN);
        x_5975 = 12;;
        'l1: while (x_5975 < 128) {
            self.f_zs_616_0(x_5975, i64f(m::round(self.f_gy_1044((x_5975 as f64)))), M_5973.d[6].get());
            x_5975 = x_5975 + 1;
        }
        self.f_zh_622(1061, M_5973.d[8].get(), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[42.0, 61.0, 6.0], [78.0, 61.0, 7.0], [97.0, 60.0, 9.0], [117.0, 60.0, 5.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut d_5992: [f64; 3] = b0_;         self.f_zr_617_3((d_5992[0] - d_5992[2]), d_5992[1], (d_5992[2] * 2.0), 1, M_5973.d[7].get());
 });
        y_5976 = 0;;
        'l2: while (y_5976 < 3) {
            x_2_8717 = 0;;
            'l3: while (x_2_8717 < (3 - (if (y_5976 > 1) { 1 } else { 0 }))) {
                i_5974 = ((80 + (x_2_8717 * 4)) + (if (y_5976 > 1) { 2 } else { 0 }));;
                self.f_zr_617_1(i_5974, (54 - (y_5976 * 3)), 4, 3, M_5973.d[71].get());
                self.f_zr_617_1(i_5974, (54 - (y_5976 * 3)), 3, 2, M_5973.d[4].get());
                self.f_zr_617_1((i_5974 + 1), (54 - (y_5976 * 3)), 1, 1, M_5973.d[72].get());
                x_2_8717 = x_2_8717 + 1;
            }
            y_5976 = y_5976 + 1;
        }
        self.f_zr_617_1(26, 52, 10, 6, M_5973.d[71].get());
        self.f_zr_617_1(25, 57, 12, 1, M_5973.d[71].get());
        self.f_zr_617_1(26, 51, 10, 2, M_5973.d[4].get());
        self.f_zr_617_1(28, 52, 5, 1, M_5973.d[72].get());
        self.f_zr_617_1(28, 54, 1, 4, M_5973.d[72].get());
        self.f_zr_617_1(32, 54, 1, 3, M_5973.d[72].get());
        self.f_zr_617_1(29, 46, 4, 5, M_5973.d[73].get());
        self.f_zr_617_1(33, 47, 1, 1, M_5973.d[73].get());
        self.f_zr_617_1(34, 47, 1, 3, M_5973.d[73].get());
        self.f_zr_617_1(33, 49, 1, 1, M_5973.d[73].get());
        self.f_zr_617_1(29, 46, 4, 1, M_5973.d[74].get());
        self.f_zr_617_1(29, 47, 1, 3, M_5973.d[74].get());
        self.f_zr_617_1(76, 29, 2, 30, M_5973.d[56].get());
        self.f_zr_617_1(67, 31, 11, 1, M_5973.d[56].get());
        self.f_zr_617_1(66, 30, 1, 2, M_5973.d[56].get());
        self.f_zl_621_0(76, 37, 71, 32, M_5973.d[56].get(), 1);
        (Arr::<[f64; 4]>::of(vec![[47.0, 57.0, 4.0, 2.0], [51.0, 58.0, 4.0, 2.0], [55.0, 58.0, 5.0, 2.0], [60.0, 58.0, 4.0, 2.0], [64.0, 57.0, 4.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut d_5993: [f64; 4] = b0_; let mut i_5994: i64 = b1_;         self.f_zr_617_4(d_5993[0], d_5993[1], d_5993[2], d_5993[3], (if ((i_5994 % 2) != 0) { M_5973.d[75].get() } else { M_5973.d[76].get() }));
 });
        self.f_zr_617_1(50, 55, 15, 3, M_5973.d[18].get());
        self.f_zr_617_1(52, 54, 11, 1, M_5973.d[18].get());
    }

    fn f_anon_1065(&self, S_5995: &R<S8>) {
        S_5995.rn_.set(Arr::<R<S22>>::of(vec![]));;
    }

    fn f_anon_1066(&self, S_5995: &R<S8>) {
        S_5995.hs_.set(Arr::<R<S23>>::of(vec![]));;
    }

    fn f_anon_1067(&self, S_5995: &R<S8>) {
        S_5995.fk2_.set(Arr::<R<S24>>::of(vec![]));;
    }

    fn f_anon_1068(&self, S_5995: &R<S8>) {
        S_5995.sp2_.set(Arr::<R<S25>>::of(vec![]));;
    }

    fn f_anon_1069(&self, S_5995: &R<S8>) {
        S_5995.em_.set(Arr::<R<S26>>::of(vec![]));;
    }

    fn f_anon_1070(&self, S_5995: &R<S8>) {
        S_5995.hp_.set(Arr::<[f64; 3]>::of(vec![]));;
    }

    fn f_anon_1071(&self, S_5995: &R<S8>) {
        S_5995.Ld_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1072(&self, S_5995: &R<S8>) {
        S_5995.Gd_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1073(&self, S_5995: &R<S8>) {
        S_5995.P_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_anon_1074(&self, S_5995: &R<S8>) {
        S_5995.G_.set(Arr::<f64>::of(vec![]));;
    }

    fn f_rR_135_1(&self, a_1307: f64, b_1308: f64) -> f64 {
        return (a_1307 + (self.f_rU_134() * (b_1308 - a_1307)));
    }

    fn f_rR_135_2(&self, a_1307: i64, b_1308: f64) -> f64 {
        return ((a_1307 as f64) + (self.f_rU_134() * (b_1308 - (a_1307 as f64))));
    }

    fn f_SPARK_1095(&self, S_6173: &R<S8>, b_6174: i64) {
        let mut i_6175: i64 = 0;
        let mut q_6176: R<S26> = <R<S26>>::u();
        i_6175 = 0;;
        'l1: while (i_6175 < 44) {
            'c1: {
                q_6176 = S_6173.em_.r().get(i_6175);;
                if (q_6176.a_.get() < q_6176.l_.get()) {
                    break 'c1;
                }
                {  let t0 = (57.0 + self.f_rR_135_0((-4), 4)); q_6176.x_.set(t0); };
                {  let t1 = (if (b_6174 != 0) { self.f_rR_135_0(44, 52) } else { (50.0 - (14.0 * m::min(1.1, S_6173.fi_.get()))) }); q_6176.y_.set(t1); };
                q_6176.a_.set(1e-7);;
                {  let t2 = (if (b_6174 != 0) { self.f_rR_135_1(2.5, 7.5) } else { self.f_rR_135_2(3, 6.5) }); q_6176.l_.set(t2); };
                {  let t3 = self.f_rR_135_0(0, 6); q_6176.ph_.set(t3); };
                {  let t4 = self.f_rU_134(); q_6176.b_.set(t4); };
                {  let t5 = (if (b_6174 != 0) { self.f_rR_135_0((-15), 15) } else { 1e-7 }); q_6176.vx_.set(t5); };
                {  let t6 = (if (b_6174 != 0) { self.f_rR_135_0((-20), (-5)) } else { 1e-7 }); q_6176.vy_.set(t6); };
                return;
            }
            i_6175 = i_6175 + 1;
        }
    }

    fn f_anon_1064(&self, S_5995: &R<S8>) {
        let mut k_5996: R<S12> = <R<S12>>::u();
        let mut h_5997: i64 = 0;
        let mut w_5998: f64 = f64::NAN;
        let mut i_5999: i64 = 0;
        let mut j_6000: f64 = f64::NAN;
        let mut r_6001: RngF = <RngF>::u();
        let mut i_2_8720: i64 = 0;
        let mut i_3_8721: i64 = 0;
        let mut i_4_8722: i64 = 0;
        let mut i_5_8723: i64 = 0;
        let mut i_6_8724: i64 = 0;
        let mut i_7_8725: i64 = 0;
        let mut j_3_8727: R<S26> = <R<S26>>::u();
        k_5996 = S_5995.k0_.get();
        h_5997 = (if (k_5996.el_.get() < (-0.08)) { 2 } else { (if (k_5996.el_.get() < 0.42) { 1 } else { 0 }) });
        w_5998 = S_5995.wi_.get();
        S_5995.H_.set((h_5997 as f64));;
        self.f_anon_1065(&S_5995); self.f_anon_1066(&S_5995); self.f_anon_1067(&S_5995); self.f_anon_1068(&S_5995); self.f_anon_1069(&S_5995); self.f_anon_1070(&S_5995); self.f_anon_1071(&S_5995); self.f_anon_1072(&S_5995); self.f_anon_1073(&S_5995); self.f_anon_1074(&S_5995);
        S_5995.lm_.set((vg(&self.g_LAMP_5734.atf(w_5998), h_5997) + 1e-7));;
        S_5995.fi_.set((vg(&self.g_FIRE_5733.atf(w_5998), h_5997) + 1e-7));;
        S_5995.smo_.set((vg(&self.g_SMO_5735.atf(w_5998), h_5997) + 1e-7));;
        {  let t0 = (self.f_clamp_2_0(((k_5996.wf_.get() - 0.32) * 2.6), 0, 1) + 1e-7); S_5995.wd_.set(t0); };
        S_5995.lf_.set(1e-7);;
        S_5995.lft_.set((2.0 + 1e-7));;
        S_5995.lfi_.set(0.0);;
        S_5995.rbt_.set((-1.0 + 1e-7));;
        S_5995.rbv_.set(1e-7);;
        S_5995.wet_.set(false);;
        S_5995.sunk_.set(1e-7);;
        S_5995.sno_.set(1e-7);;
        S_5995.fz_.set(1e-7);;
        S_5995.sa2_.set(1e-7);;
        S_5995.bg_.set(1000000000.0);;
        S_5995.mi_.set((20.0 + 1e-7));;
        S_5995.ea_.set(1e-7);;
        S_5995.ss_.set((3.0 + 1e-7));;
        S_5995.lt_.set((9.0 + 1e-7));;
        S_5995.flr_.set(1e-7);;
        S_5995.slu_.set(1e-7);;
        S_5995.gu_.set((0.5 + 1e-7));;
        S_5995.gus_.set(1e-7);;
        S_5995.trx_.set((14.0 + 1e-7));;
        S_5995.bo2_.set(1e-7);;
        S_5995.bot_.set((4.0 + 1e-7));;
        S_5995.lid_.set(1e-7);;
        S_5995.swg_.set(1e-7);;
        S_5995.sli_.set((5.0 + 1e-7));;
        S_5995.tsn_.set((1.0 - 1e-7));;
        S_5995.bou_.set((11.0 + 1e-7));;
        S_5995.fx_.set((if (((w_5998 == 3.0) || (w_5998 == 6.0)) && (h_5997 == 2)) { (88.0 + 1e-7) } else { (142.0 + 1e-7) }));;
        S_5995.fxd_.set(-1.0);;
        S_5995.fxt_.set(1e-7);;
        S_5995.fxs_.set((5.0 + 1e-7));;
        S_5995.fxm_.set(0.0);;
        S_5995.fxl_.set(1e-7);;
        S_5995.stm_.set(((if (w_5998 == 8.0) { 1.0 } else { (if (w_5998 == 2.0) { 0.7 } else { (if (w_5998 == 10.0) { 0.6 } else { 0.0 }) }) }) + 1e-7));;
        S_5995.puf_.set(1e-7);;
        i_5999 = 0;;
        'l1: while (i_5999 < 12) {
            j_6000 = (((if ((i_5999 as f64) == w_5998) { 1 } else { 0 }) as f64) + 1e-7);;
            let _ = S_5995.Ld_.r().push(j_6000);
            let _ = S_5995.Gd_.r().push(j_6000);
            let _ = S_5995.P_.r().push(j_6000);
            let _ = S_5995.G_.r().push(j_6000);
            i_5999 = i_5999 + 1;
        }
        i_2_8720 = 0;;
        'l2: while (i_2_8720 < 80) {
            let _ = S_5995.rn_.get().push({ let t1: f64 = self.f_rR_135_0((-20), 130); let t2: f64 = self.f_rR_135_0((-6), 64); let t3: bool = false; let t4: f64 = ((i_2_8720 % 3) as f64); let t5: f64 = self.f_rR_135_1(0.85, 1.15); R::new(S22 { x_: Cell::new(t1), y_: Cell::new(t2), on_: Cell::new(t3), d_: Cell::new(t4), s_: Cell::new(t5) }) });
            i_2_8720 = i_2_8720 + 1;
        }
        i_3_8721 = 0;;
        'l3: while (i_3_8721 < 48) {
            let _ = S_5995.fk2_.get().push({ let t6: f64 = self.f_rR_135_0((-6), 130); let t7: f64 = self.f_rR_135_0((-4), 64); let t8: bool = ((w_5998 == 3.0) || ((w_5998 == 10.0) && ((i_3_8721 % 3) == 0))); let t9: f64 = self.f_rU_134(); let t10: f64 = self.f_rR_135_0(0, 6); R::new(S24 { x_: Cell::new(t6), y_: Cell::new(t7), on_: Cell::new(t8), d_: Cell::new(t9), ph_: Cell::new(t10) }) });
            i_3_8721 = i_3_8721 + 1;
        }
        i_4_8722 = 0;;
        'l4: while (i_4_8722 < 18) {
            let _ = S_5995.hs_.get().push({ let t11: f64 = self.f_rR_135_0(2, 126); let t12: f64 = self.f_rR_135_0((-60), 50); let t13: f64 = (70.0 + 1e-7); let t14: f64 = 0.0; let t15: bool = (w_5998 == 9.0); let t16: f64 = self.f_rR_135_0(57, 62); let t17: f64 = 1e-7; let t18: f64 = 1e-7; R::new(S23 { x_: Cell::new(t11), y_: Cell::new(t12), v_: Cell::new(t13), b_: Cell::new(t14), on_: Cell::new(t15), g_: Cell::new(t16), vx_: Cell::new(t17), w_: Cell::new(t18) }) });
            i_4_8722 = i_4_8722 + 1;
        }
        i_5_8723 = 0;;
        'l5: while (i_5_8723 < 44) {
            let _ = S_5995.em_.r().push(R::new(S26 { x_: Cell::new(1e-7), y_: Cell::new(1e-7), a_: Cell::new((9.0 + 1e-7)), l_: Cell::new((1.0 + 1e-7)), ph_: Cell::new(1e-7), b_: Cell::new(1e-7), vx_: Cell::new(1e-7), vy_: Cell::new(1e-7) }));
            i_5_8723 = i_5_8723 + 1;
        }
        r_6001 = RngF::of(41.0);;
        i_6_8724 = 0;;
        'l6: while (i_6_8724 < 130) {
            let _ = S_5995.hp_.get().push([((i64f(m::floor((r_6001.clone().next() * 108.0))) + 20) as f64), ((57 + i64f(m::floor((r_6001.clone().next() * 7.0)))) as f64), r_6001.clone().next()]);
            i_6_8724 = i_6_8724 + 1;
        }
        if (k_5996.wf_.get() >= 0.0) {
            i_7_8725 = 0;;
            'l7: while (i_7_8725 < 16) {
                self.f_SPARK_1095(&S_5995, 0);
                j_3_8727 = S_5995.em_.r().get(i_7_8725);;
                j_3_8727.a_.set(((j_3_8727.l_.get() * (i_7_8725 as f64)) / 18.0));;
                {  let t19 = j_3_8727.y_.get(); let t20 = (t19 - (j_3_8727.a_.get() * 9.0)); j_3_8727.y_.set(t20);  };
                i_7_8725 = i_7_8725 + 1;
            }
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
        let mut a_2_6520: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6521: Arr<f64> = <Arr<f64>>::u();
        a_2_6520 = self.f_C_1(&a_324);;
        b_2_6521 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6520.get(0) + ((b_2_6521.get(0) - a_2_6520.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6520.get(1) + ((b_2_6521.get(1) - a_2_6520.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6520.get(2) + ((b_2_6521.get(2) - a_2_6520.get(2)) * t_326)))) as f64)]);
    }

    fn f_glowOf_640(&self, gl_4304: &R<S29>, w_4305: &Arr<f64>, w3_4306: [f64; 3]) -> R<S13> {
        let mut o_4307: R<S13> = <R<S13>>::u();
        let mut i_4308: i64 = 0;
        let mut j_4309: i64 = 0;
        let mut g_4310: R<S30> = <R<S30>>::u();
        let mut s_4311: f64 = f64::NAN;
        let mut j_3_7905: i64 = 0;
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
        j_3_7905 = 0;;
        'l3: while (j_3_7905 < 3) {
            { let t17 = o_4307.s_.get(); let t18 = j_3_7905; let t19 = t17.get(t18); let t20 = (t19 / s_4311); t17.set(t18, t20);  };
            j_3_7905 = j_3_7905 + 1;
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

    fn f_palOf_639(&self, pal_4290: &R<S32>, nm_4291: Sym, q_4292: &R<S14>, w_4293: &Arr<f64>, w3_4294: [f64; 3]) -> Arr<f64> {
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
        let mut c_2_6522: Arr<f64> = <Arr<f64>>::u();
        c_2_6522 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_6522.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6522.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6522.get(2) * k_328))), 0, 255) as f64)]);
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
        let mut y_2_7895: i64 = 0;
        let mut i_3_7898: i64 = 0;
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
                y_2_7895 = 55.min(i64f(m::round((base_4254 + h_4259))));;
                'l3: while (y_2_7895 >= 0) {
                    i_3_7898 = self.f_pI_615_0(x_4257, y_2_7895);;
                    if (d_4261 >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_3_7898))) {
                        self.g_B_4029.r().set(i_3_7898, m_4256);;
                    }
                    y_2_7895 = y_2_7895 - 1;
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
            self.f_bankRow_632(i_4268, ((S_4263.cx_.get() * vg(&([0.55, 1.0, 1.6]), i_4268)) + ((i_4268 * 70) as f64)), (((vg(&bk_4266, i_4268) + 5.0) + (i_4268 as f64)) + (up_4267 * (0.7 + ((i_4268 as f64) * 0.3)))), 1, M_4264.dg(self.st.cat(Sym(144), self.st.num(((i_4268 + 1) as f64)))));
            i_4268 = i_4268 + 1;
        }
        if (S_4263.wr_.get() > 0.01) {
            self.f_bankRow_632(3, ((S_4263.cx_.get() * 1.9) + 20.0), (({ let t1 = def_4265.hg_.get(); if tr(t1) { t1 } else { 2.0 } } - (24.0 * (1.0 - S_4263.wr_.get()))) + (4.0 * S_4263.st_.get())), (-1), M_4264.d[89].get());
            if (S_4263.st_.get() > 0.01) {
                self.f_bankRow_632(4, ((S_4263.cx_.get() * 1.3) + 90.0), (({ let t2 = def_4265.hg_.get(); if tr(t2) { t2 } else { 2.0 } } + 9.0) - (34.0 * (1.0 - S_4263.st_.get()))), (-1), M_4264.d[90].get());
            }
        }
        if (S_4263.bo_.get() > 0.1) {
            self.f_bolt_634(S_4263.bp_.get()[0], ((S_4263.bp_.get()[1] + 3.0) - (40.0 * (1.0 - self.f_smooth01_150(S_4263.bo_.get(), 0.05, 0.7)))), M_4264.d[91].get(), 1);
        }
    }

    fn f_hour_1047(&self, S_5861: &R<S8>, w3_5862: [f64; 3]) -> i64 {
        let mut h_5863: f64 = f64::NAN;
        h_5863 = S_5861.H_.get();
        return i64f({  let t0 = ((if (w3_5862[2] > (if (h_5863 == 2.0) { 0.35 } else { 0.45 })) { 2 } else { (if (w3_5862[0] > (if (h_5863 == 0.0) { 0.4 } else { 0.6 })) { 0 } else { 1 }) }) as f64); S_5861.H_.set(t0); t0 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ap_1043_0(&self, v_5843: f64, t_5844: f64, d_5845: f64) -> f64 {
        return (if (v_5843 < t_5844) { m::min(t_5844, (v_5843 + d_5845)) } else { m::max(t_5844, (v_5843 - d_5845)) });
    }

    fn f_CLOCKS_1087(&self, k_6094: &R<S12>, S_6095: &R<S8>) {
        let mut dt_6096: f64 = f64::NAN;
        let mut i_6097: i64 = 0;
        let mut n_6098: i64 = 0;
        dt_6096 = k_6094.dt_.get();
        {  let t0 = S_6095.gus_.get(); let t1 = (t0 + dt_6096); S_6095.gus_.set(t1);  };
        {  let t2 = self.f_smooth01_150(m::sin((((S_6095.gus_.get() * 6.283185307179586) / 9.0) - 0.6)), (-0.4), 0.8); S_6095.gu_.set(t2); };
        if ((S_6095.lt_.get() < 0.6) && (S_6095.T_.get() > 1.0)) {
            S_6095.flr_.set(m::min(1.0, (S_6095.flr_.get() + (dt_6096 * 2.0))));;
            S_6095.slu_.set(m::min(1.0, (S_6095.slu_.get() + (dt_6096 * 3.5))));;
            S_6095.puf_.set(m::min(1.0, (S_6095.puf_.get() + (dt_6096 * 2.0))));;
        } else {
            S_6095.flr_.set(m::max(1e-7, (S_6095.flr_.get() - (dt_6096 * (if (S_6095.flr_.get() > 0.6) { 0.5 } else { 0.22 })))));;
            S_6095.slu_.set(m::max(1e-7, (S_6095.slu_.get() - (dt_6096 / 15.0))));;
        }
        {  let t3 = S_6095.lt_.get(); let t4 = (t3 + (dt_6096 * (if (S_6095.fi_.get() > 0.26) { 1.0 } else { 0.3 }))); S_6095.lt_.set(t4);  };
        if (S_6095.lt_.get() > 17.0) {
            S_6095.lt_.set(1e-7);;
            if (S_6095.fi_.get() > 0.2) {
                n_6098 = i64f(m::round((12.0 + (12.0 * m::min(1.0, S_6095.fi_.get())))));;
                i_6097 = 0;;
                'l1: while (i_6097 < n_6098) {
                    self.f_SPARK_1095(&S_6095, 1);
                    i_6097 = i_6097 + 1;
                }
            }
        }
        S_6095.puf_.set(m::max(1e-7, (S_6095.puf_.get() - (dt_6096 * 0.3))));;
        {  let t5 = S_6095.bot_.get(); let t6 = (t5 + dt_6096); S_6095.bot_.set(t6);  };
        if (S_6095.bot_.get() > 14.0) {
            S_6095.bot_.set(1e-7);;
        }
        {  let t7 = ((self.f_smooth01_150(S_6095.bot_.get(), 0.0, 1.2) * (1.0 - self.f_smooth01_150(S_6095.bot_.get(), 4.5, 6.5))) * (if (S_6095.fi_.get() > 0.25) { 1.0 } else { 0.35 })); S_6095.bo2_.set(t7); };
        S_6095.trx_.set(((S_6095.trx_.get() + (dt_6096 * 6.5)) % 190.0));;
        {  let t8 = S_6095.sli_.get(); let t9 = (t8 + dt_6096); S_6095.sli_.set(t9);  };
        if (S_6095.sli_.get() > 21.0) {
            S_6095.sli_.set(1e-7);;
        }
        {  let t10 = (if (S_6095.sli_.get() < 1.6) { (1.0 - self.f_smooth01_150(S_6095.sli_.get(), 0.0, 1.2)) } else { self.f_smooth01_150(S_6095.sli_.get(), 3.0, 15.0) }); S_6095.tsn_.set(t10); };
        S_6095.bou_.set(((S_6095.bou_.get() + dt_6096) % 15.0));;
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

    fn f_SUNS_1088(&self, S_6099: &R<S8>, M_6100: &R<S28>, w3_6101: [f64; 3], Q_6102: &Arr<f64>) {
        let mut d_6103: f64 = f64::NAN;
        let mut u_6104: f64 = f64::NAN;
        let mut x_6105: f64 = f64::NAN;
        let mut y_6106: f64 = f64::NAN;
        let mut x_2_8758: f64 = f64::NAN;
        let mut y_2_8759: f64 = f64::NAN;
        d_6103 = (if (S_6099.dfa_.get().is_nan()) { 1.0 } else { S_6099.dfa_.get() });
        x_6105 = (((78.0 * w3_6101[0]) + (13.0 * w3_6101[1])) + (4.0 * w3_6101[2]));
        y_6106 = ((((12.0 * w3_6101[0]) + (34.0 * w3_6101[1])) + (66.0 * w3_6101[2])) + ((20.0 * w3_6101[1]) * ((((Q_6102.get(1) + Q_6102.get(2)) + Q_6102.get(8)) + Q_6102.get(10)) + Q_6102.get(4))));
        y_6106 = (y_6106 - (((30.0 * self.f_smooth01_150(S_6099.sunk_.get(), 0.0, 1.0)) * w3_6101[0]) + ((28.0 * w3_6101[0]) * Q_6102.get(11))));;
        u_6104 = ((((Q_6102.get(1) + Q_6102.get(2)) + Q_6102.get(4)) + Q_6102.get(8)) + Q_6102.get(10));;
        if (((((d_6103 > 0.2) && (y_6106 < 58.0)) && (y_6106 > -10.0)) && ((Q_6102.get(7) * w3_6101[0]) < 0.985)) && ((u_6104 < 0.9) || (w3_6101[0] > 0.98))) {
            self.f_ze_618(x_6105, y_6106, (9.0 * d_6103), (9.0 * d_6103), M_6100.d[17].get());
            self.f_ze_618(x_6105, y_6106, (6.0 * d_6103), (6.0 * d_6103), M_6100.d[16].get());
        }
        y_2_8759 = ((13.0 + (52.0 * (1.0 - self.f_smooth01_150(w3_6101[2], 0.45, 1.0)))) - (28.0 * Q_6102.get(11)));;
        if ((((d_6103 > 0.2) && (y_2_8759 < 58.0)) && (y_2_8759 > -10.0)) && (((u_6104 + Q_6102.get(9)) < 0.9) || (w3_6101[2] > 0.98))) {
            x_2_8758 = (73.0 + (3.0 * m::sin((S_6099.T_.get() * 0.02))));;
            self.f_ze_618(x_2_8758, y_2_8759, (9.0 * d_6103), (9.0 * d_6103), M_6100.d[17].get());
            self.f_ze_618(x_2_8758, y_2_8759, (5.6 * d_6103), (5.6 * d_6103), M_6100.d[16].get());
        }
    }

    fn f_torn_737_0(&self, x_4865: f64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: f64 = f64::NAN;
        i_4866 = i64f(m::floor(x_4865));
        f_4867 = (x_4865 - (i_4866 as f64));
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * (1.0 - f_4867)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * f_4867));
    }

    fn f_zr_617_5(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = i64f(m::round(x_4145));;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zs_616_1(&self, x_4141: i64, y_4142: i64, m_4143: i64) {
        let mut i_4144: i64 = 0;
        let mut x_2_7854: i64 = 0;
        let mut y_2_7855: i64 = 0;
        x_2_7854 = x_4141;;
        y_2_7855 = y_4142;;
        if ((((x_2_7854 < 0) || (y_2_7855 < 0)) || (x_2_7854 >= 128)) || (y_2_7855 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7855 * 136) + x_2_7854) + 548);
        if (self.g_DD_4030.r().get(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().seti(i_4144, m_4143);;
        }
    }

    fn f_zr_617_6(&self, x_4145: f64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: i64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = i64f(m::round(x_4145));;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_1((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_STEPS_1081_0(&self, X_6034: f64, Y_6035: f64, st_6036: &Arr<[f64; 2]>, m_6037: f64, mb_6038: i64, sd_6039: i64) {
        let mut i_6040: i64 = 0;
        let mut j_6041: i64 = 0;
        let mut h_6042: i64 = 0;
        let mut x_6043: f64 = f64::NAN;
        let mut h_2_8738: i64 = 0;
        x_6043 = X_6034;
        i_6040 = 0;;
        'l1: while (i_6040 < st_6036.len()) {
            j_6041 = 0;;
            'l2: while ((j_6041 as f64) < st_6036.at(i_6040)[0]) {
                'c2: {
                    if ((x_6043 < 0.0) || (x_6043 >= 128.0)) {
                        break 'c2;
                    }
                    h_6042 = 1.max(i64f(m::round((st_6036.at(i_6040)[1] + (self.f_torn_737_0((((x_6043 - X_6034) * 0.8) + (sd_6039 as f64))) * 0.45)))));;
                    self.f_zr_617_5(x_6043, (Y_6035 - (h_6042 as f64)), 1, h_6042, m_6037);
                    if (mb_6038 >= 0) {
                        h_2_8738 = (if (h_6042 > 6) { 3 } else { (if (h_6042 > 3) { 2 } else { 1 }) });;
                        self.f_zr_617_6(x_6043, ((Y_6035 - (h_2_8738 as f64)) + ((if (self.f_torn_737_0((((x_6043 - X_6034) * 0.3) + (sd_6039 as f64))) > 0.6) { 1 } else { 0 }) as f64)), 1, h_2_8738, mb_6038);
                    }
                }
                j_6041 = j_6041 + 1; x_6043 = x_6043 + 1.0;
            }
            i_6040 = i_6040 + 1;
        }
    }

    fn f_zr_617_7(&self, x_4145: i64, y_4146: f64, w_4147: i64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = x_4145;;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while (i_4151 < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_STEPS_1081_1(&self, X_6034: i64, Y_6035: f64, st_6036: &Arr<[f64; 2]>, m_6037: f64, mb_6038: f64, sd_6039: i64) {
        let mut i_6040: i64 = 0;
        let mut j_6041: i64 = 0;
        let mut h_6042: i64 = 0;
        let mut x_6043: i64 = 0;
        let mut h_2_8738: i64 = 0;
        x_6043 = X_6034;
        i_6040 = 0;;
        'l1: while (i_6040 < st_6036.len()) {
            j_6041 = 0;;
            'l2: while ((j_6041 as f64) < st_6036.at(i_6040)[0]) {
                'c2: {
                    if ((x_6043 < 0) || (x_6043 >= 128)) {
                        break 'c2;
                    }
                    h_6042 = 1.max(i64f(m::round((st_6036.at(i_6040)[1] + (self.f_torn_737_0(((((x_6043 - X_6034) as f64) * 0.8) + (sd_6039 as f64))) * 0.45)))));;
                    self.f_zr_617_7(x_6043, (Y_6035 - (h_6042 as f64)), 1, h_6042, m_6037);
                    if (mb_6038 >= 0.0) {
                        h_2_8738 = (if (h_6042 > 6) { 3 } else { (if (h_6042 > 3) { 2 } else { 1 }) });;
                        self.f_zr_617_7(x_6043, ((Y_6035 - (h_2_8738 as f64)) + ((if (self.f_torn_737_0(((((x_6043 - X_6034) as f64) * 0.3) + (sd_6039 as f64))) > 0.6) { 1 } else { 0 }) as f64)), 1, h_2_8738, mb_6038);
                    }
                }
                j_6041 = j_6041 + 1; x_6043 = x_6043 + 1;
            }
            i_6040 = i_6040 + 1;
        }
    }

    fn f_FAIRS_1082(&self, S_6044: &R<S8>, M_6045: &R<S28>) {
        let mut n_6046: i64 = 0;
        let mut d_6047: R<S34> = <R<S34>>::u();
        let mut u_6048: f64 = f64::NAN;
        let mut x_6049: i64 = 0;
        n_6046 = 0;;
        'l1: while (n_6046 < 6) {
            'c1: {
                d_6047 = self.g_FAIR_5763.get(n_6046);;
                u_6048 = S_6044.P_.r().getf(d_6047._0_.get());;
                if (u_6048 < 0.01) {
                    break 'c1;
                }
                x_6049 = i64f(m::round((((((d_6047._1_.get() + (S_6044.T_.get() * d_6047._3_.get())) + 50.0) % 192.0) - 50.0) + ((1.0 - u_6048) * ((if ((n_6046 % 3) == 0) { (-120) } else { 150 }) as f64)))));;
                if ((x_6049 > 128) || (x_6049 < (-60))) {
                    break 'c1;
                }
                self.f_STEPS_1081_0(((x_6049 as f64) + d_6047._6_.get()), (d_6047._2_.get() - 2.0), &d_6047._5_.get(), M_6045.d[20].get(), (-1), (n_6046 * 9));
                self.f_STEPS_1081_1(x_6049, d_6047._2_.get(), &d_6047._4_.get(), M_6045.d[21].get(), M_6045.d[22].get(), ((n_6046 * 7) + 2));
            }
            n_6046 = n_6046 + 1;
        }
    }

    fn f_gs_624_0(&self, x_4200: i64, c_4201: i64, w_4202: i64) -> f64 {
        return m::exp((-(m::sq((((x_4200 - c_4201) as f64) / (w_4202 as f64))))));
    }

    fn f_CLSH_1080(&self, a_6021: &Ta<f64>, dr_6022: f64, f_6023: f64, per_6024: i64, bx_6025: i64, m_6026: f64, me_6027: f64) {
        let mut x_6028: i64 = 0;
        let mut y_6029: i64 = 0;
        let mut v_6030: f64 = f64::NAN;
        let mut b_6031: i64 = 0;
        let mut i_6032: i64 = 0;
        let mut d_6033: f64 = f64::NAN;
        if (a_6021.get(0) < -9.0) {
            return;
        }
        d_6033 = self.g_DD_4030.r().getf(m_6026);
        x_6028 = 0;;
        'l1: while (x_6028 < 128) {
            v_6030 = ((x_6028 as f64) + dr_6022);;
            b_6031 = i64f(m::round(((((a_6021.get(0) + (a_6021.get(1) * ((x_6028 - 64) as f64))) + (a_6021.get(2) * (m::sin((v_6030 * f_6023)) + (0.6 * m::sin((((v_6030 * f_6023) * 2.3) + 1.0)))))) + (a_6021.get(3) * (self.f_torn_737_0((v_6030 * 0.5)) + (0.55 * self.f_torn_737_0(((v_6030 * 1.4) + (per_6024 as f64))))))) + (a_6021.get(4) * self.f_gs_624_0(x_6028, bx_6025, 24)))));;
            if (b_6031 > 63) {
                b_6031 = 63;;
            }
            y_6029 = 0;; i_6032 = self.f_pI_615_0(x_6028, 0);;
            'l2: while (y_6029 < b_6031) {
                if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6032)) <= d_6033) {
                    self.g_B_4029.r().set(i_6032, (if (y_6029 < (b_6031 - 1)) { m_6026 } else { me_6027 }));;
                }
                y_6029 = y_6029 + 1; i_6032 = (i_6032 + 136);;
            }
            x_6028 = x_6028 + 1;
        }
    }

    fn f_CLOUDS_1079(&self, Q_6013: &Arr<f64>, T_6014: f64, M_6015: &R<S28>) {
        let mut l_6016: i64 = 0;
        let mut i_6017: i64 = 0;
        let mut j_6018: i64 = 0;
        let mut a_6019: Ta<f64> = <Ta<f64>>::u();
        let mut w_6020: [f64; 6] = <[f64; 6]>::u();
        let mut j_2_8729: i64 = 0;
        l_6016 = 0;;
        'l1: while (l_6016 < 3) {
            a_6019 = self.g_CLP_5760.get(l_6016);;
            j_6018 = 0;;
            'l2: while (j_6018 < 6) {
                a_6019.seti(j_6018, 0);;
                j_6018 = j_6018 + 1;
            }
            i_6017 = 0;;
            'l3: while (i_6017 < 12) {
                w_6020 = (if (self.g_CLD_5758.get((i_6017 as f64))).some() { (self.g_CLD_5758.get((i_6017 as f64))).get(l_6016) } else { self.g_CL0_5759 });;
                j_2_8729 = 0;;
                'l4: while (j_2_8729 < 6) {
                    { let t0 = j_2_8729; let t1 = a_6019.get(t0); let t2 = (t1 + (Q_6013.get(i_6017) * vg(&w_6020, j_2_8729))); a_6019.set(t0, t2);  };
                    j_2_8729 = j_2_8729 + 1;
                }
                i_6017 = i_6017 + 1;
            }
            l_6016 = l_6016 + 1;
        }
        self.f_CLSH_1080(&self.g_CLP_5760.get(0), ((T_6014 * 0.7) + 10.0), 0.047, 41, 58, M_6015.d[23].get(), M_6015.d[24].get());
        self.f_CLSH_1080(&self.g_CLP_5760.get(1), ((T_6014 * 1.1) + 70.0), 0.061, 33, 72, M_6015.d[25].get(), M_6015.d[26].get());
        self.f_CLSH_1080(&self.g_CLP_5760.get(2), ((T_6014 * 1.6) + 150.0), 0.052, 27, 50, M_6015.d[27].get(), M_6015.d[28].get());
    }

    fn f_VALLEY_1089(&self, k_6107: &R<S12>, S_6108: &R<S8>, M_6109: &R<S28>) {
        let mut Q_6110: Arr<f64> = <Arr<f64>>::u();
        let mut G_6111: Arr<f64> = <Arr<f64>>::u();
        let mut T_6112: f64 = f64::NAN;
        let mut x_6113: i64 = 0;
        let mut y_6114: i64 = 0;
        let mut u_6115: f64 = f64::NAN;
        let mut w_6116: i64 = 0;
        let mut i_6117: i64 = 0;
        let mut v_6118: f64 = f64::NAN;
        let mut m_6119: f64 = f64::NAN;
        let mut top_6120: i64 = 0;
        let mut a_6121: i64 = 0;
        let mut w_2_8760: f64 = f64::NAN;
        let mut y_2_8761: i64 = 0;
        let mut a_3_8763: i64 = 0;
        let mut i_3_8765: i64 = 0;
        let mut i_4_8766: i64 = 0;
        let mut x_2_8767: i64 = 0;
        Q_6110 = S_6108.W_.get();
        G_6111 = S_6108.G_.get();
        T_6112 = S_6108.T_.get();
        w_6116 = i64f(m::round((((((2.0 + (1.3 * G_6111.get(2))) + (3.0 * G_6111.get(8))) + G_6111.get(4)) + (G_6111.get(10) * 0.6)) - (0.7 * G_6111.get(3)))));;
        y_6114 = 39;;
        'l1: while (y_6114 < 49) {
            a_6121 = i64f(m::round(((16.5 - ((w_6116 as f64) / 2.0)) + ((if (y_6114 > 43) { 1 } else { 0 }) as f64))));;
            self.f_zr_617_1(a_6121, y_6114, w_6116, 1, M_6109.d[29].get());
            if (G_6111.get(3) < 0.5) {
                i_6117 = 0;;
                'l2: while (i_6117 < w_6116) {
                    if ((((((((y_6114 * 1) + (i_6117 * 3)) as f64) - (T_6112 * 11.0)) % 7.0) + 7.0) % 7.0) < 2.4) {
                        self.f_zs_616_0((a_6121 + i_6117), y_6114, M_6109.d[15].get());
                    }
                    i_6117 = i_6117 + 1;
                }
            }
            y_6114 = y_6114 + 1;
        }
        self.f_zr_617_1(45, 40, 6, 3, M_6109.d[30].get());
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[44.0, 40.0], [48.0, 36.6], [52.0, 40.0]]), M_6109.d[31].get());
        self.f_zr_617_1(46, 41, 1, 1, M_6109.d[32].get());
        self.f_zr_617_1(48, 41, 2, 1, M_6109.d[32].get());
        self.f_zr_617_1(49, 36, 1, 2, M_6109.d[31].get());
        x_6113 = i64f(m::round((S_6108.trx_.get() - 30.0)));;
        if ((x_6113 > (-22)) && (x_6113 < 62)) {
            i_3_8765 = 0;;
            'l3: while (i_3_8765 < 20) {
                'c3: {
                    a_3_8763 = (x_6113 - i_3_8765);;
                    if (((a_3_8763 < 0) || (a_3_8763 > 41)) || ((i_3_8765 % 5) == 4)) {
                        break 'c3;
                    }
                    self.f_zs_616_0(a_3_8763, 46, M_6109.d[33].get());
                    self.f_zs_616_0(a_3_8763, 47, M_6109.d[33].get());
                    if (i_3_8765 < 4) {
                        if ((i_3_8765 == 1) || (i_3_8765 == 3)) {
                            self.f_zs_616_0(a_3_8763, 45, M_6109.d[33].get());
                        }
                    } else {
                        self.f_zs_616_0(a_3_8763, 46, M_6109.d[34].get());
                    }
                }
                i_3_8765 = i_3_8765 + 1;
            }
        }
        {  let t0 = S_6108.mi_.get(); let t1 = (t0 + (k_6107.dt_.get() * (2.4 + (k_6107.wf_.get() * 8.0)))); S_6108.mi_.set(t1);  };
        u_6115 = Q_6110.get(7);;
        if (u_6115 > 0.02) {
            i_4_8766 = 0;;
            'l4: while (i_4_8766 < 3) {
                m_6119 = vg(&([M_6109.d[35].get(), M_6109.d[36].get(), M_6109.d[37].get()]), i_4_8766);;
                v_6118 = vg(&([1.0, (-0.7), 1.5]), i_4_8766);;
                x_2_8767 = 0;;
                'l5: while (x_2_8767 < 128) {
                    w_2_8760 = (((x_2_8767 as f64) - (S_6108.mi_.get() * v_6118)) + ((i_4_8766 * 60) as f64));;
                    top_6120 = i64f(m::round((((((vg(&([33.0, 42.0, 50.0]), i_4_8766) - (vg(&([6.0, 4.5, 3.5]), i_4_8766) * m::sin(((T_6112 * 0.19) - ((i_4_8766 as f64) * 0.9))))) + ((1.0 - u_6115) * 26.0)) - (2.2 * m::sin((w_2_8760 * 0.052)))) - (1.4 * m::sin(((w_2_8760 * 0.113) + 1.0)))) - (0.5 * self.f_torn_737_0((w_2_8760 * 0.3))))));;
                    y_2_8761 = top_6120;;
                    'l6: while (y_2_8761 < 60) {
                        self.f_zs_616_0(x_2_8767, y_2_8761, m_6119);
                        y_2_8761 = y_2_8761 + 1;
                    }
                    x_2_8767 = x_2_8767 + 1;
                }
                i_4_8766 = i_4_8766 + 1;
            }
        }
    }

    fn f_zr_617_8(&self, x_4145: i64, y_4146: f64, w_4147: f64, h_4148: i64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = x_4145;;
        y_2_7857 = i64f(m::round(y_4146));;
        j_4150 = 0;
        'l1: while (j_4150 < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_TREES_1085(&self, S_6066: &R<S8>, M_6067: &R<S28>, u_6068: f64) {
        let mut t_6069: i64 = 0;
        let mut i_6070: i64 = 0;
        let mut n_6071: f64 = f64::NAN;
        let mut d_6072: [f64; 5] = <[f64; 5]>::u();
        let mut x_6073: i64 = 0;
        let mut y_6074: f64 = f64::NAN;
        let mut w_6075: f64 = f64::NAN;
        let mut q_6076: f64 = f64::NAN;
        let mut y_2_8746: f64 = f64::NAN;
        let mut n_3_8749: f64 = f64::NAN;
        let mut x_3_8751: f64 = f64::NAN;
        t_6069 = 0;;
        'l1: while (t_6069 < 3) {
            d_6072 = (Arr::<[f64; 5]>::of(vec![[121.0, 57.0, 50.0, 3.0, 9.0], [126.0, 58.0, 58.0, 4.0, 10.0], [113.0, 56.0, 40.0, 2.0, 7.0]])).get(t_6069);;
            q_6076 = ((u_6068 * d_6072[2]) / 50.0);;
            y_6074 = d_6072[1];;
            'l2: while (y_6074 > ((d_6072[1] - d_6072[2]) + 6.0)) {
                n_6071 = ((d_6072[1] - y_6074) / d_6072[2]);;
                x_6073 = i64f(m::round((d_6072[0] + (q_6076 * m::pow(n_6071, 1.6)))));;
                self.f_zr_617_8((x_6073 - 1), y_6074, (if (y_6074 > (d_6072[1] - (d_6072[2] * 0.6))) { d_6072[3] } else { 2.0 }), 1, M_6067.d[38].get());
                y_6074 = y_6074 - 1.0;
            }
            i_6070 = 0;;
            'l3: while (i_6070 < 7) {
                n_3_8749 = ((i_6070 as f64) / 6.0);;
                y_2_8746 = ((d_6072[1] - d_6072[2]) + (((i_6070 as f64) * d_6072[2]) * 0.105));;
                w_6075 = ((d_6072[4] * (0.3 + (0.7 * n_3_8749))) * vg(&([1.0, 0.8, 1.1, 0.78, 1.0, 0.86, 0.7]), i_6070));;
                x_3_8751 = (d_6072[0] + (q_6076 * m::pow((1.0 - ((i_6070 as f64) * 0.1)), 1.6)));;
                self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[(x_3_8751 + 0.5), (y_2_8746 - 1.0)], [((x_3_8751 + w_6075) + 0.5), (y_2_8746 + 4.6)], [(x_3_8751 + (w_6075 * 0.4)), (y_2_8746 + 4.2)], [(x_3_8751 + 0.5), (y_2_8746 + 5.6)], [(x_3_8751 - (w_6075 * 0.5)), (y_2_8746 + 4.2)], [((x_3_8751 - (w_6075 * (if ((i_6070 % 2) != 0) { 0.8 } else { 1.05 }))) + 0.5), (y_2_8746 + 5.0)]]), M_6067.d[3].get());
                i_6070 = i_6070 + 1;
            }
            t_6069 = t_6069 + 1;
        }
    }

    fn f_INSIDE_1084(&self, S_6061: &R<S8>, M_6062: &R<S28>) {
        let mut X_6063: i64 = 0;
        let mut u_6064: f64 = f64::NAN;
        let mut x_6065: i64 = 0;
        X_6063 = (-5);
        self.f_zp_619(&Arr::<[f64; 2]>::of(vec![[((X_6063 + 91) as f64), 57.0], [((X_6063 + 91) as f64), 45.0], [((X_6063 + 100) as f64), 34.0], [((X_6063 + 109) as f64), 34.0], [((X_6063 + 118) as f64), 45.0], [((X_6063 + 118) as f64), 57.0]]), M_6062.d[39].get());
        self.f_zr_617_1((X_6063 + 91), 50, 28, 7, M_6062.d[40].get());
        self.f_zr_617_1((X_6063 + 103), 30, 1, 23, M_6062.d[41].get());
        self.f_zr_617_1((X_6063 + 94), 53, 5, 3, M_6062.d[42].get());
        self.f_zr_617_1((X_6063 + 98), 53, 13, 4, M_6062.d[43].get());
        self.f_zr_617_1((X_6063 + 98), 53, 2, 4, M_6062.d[44].get());
        self.f_zr_617_1((X_6063 + 105), 53, 2, 4, M_6062.d[44].get());
        u_6064 = (m::sin((S_6061.T_.get() * 1.7)) * ((3.2 * S_6061.G_.r().get(4)) + (1.2 * S_6061.wd_.get())));;
        x_6065 = i64f(m::round((((X_6063 + 104) as f64) + u_6064)));;
        S_6061.lx_.set((x_6065 as f64));;
        self.f_zr_617_1((X_6063 + 104), 33, 1, 3, M_6062.d[45].get());
        self.f_zr_617_1((x_6065 - 1), 36, 3, 1, M_6062.d[45].get());
        self.f_zr_617_1((x_6065 - 1), 37, 3, 3, (if (S_6061.lm_.get() > 0.25) { M_6062.d[46].get() } else { M_6062.d[47].get() }));
    }

    fn f_force_1045(&self, p_5847: &Arr<[f64; 2]>, m_5848: f64) {
        let mut lo_5849: f64 = f64::NAN;
        let mut hi_5850: f64 = f64::NAN;
        let mut i_5851: i64 = 0;
        let mut n_5852: i64 = 0;
        let mut y_5853: i64 = 0;
        let mut xs_5854: Arr<f64> = <Arr<f64>>::u();
        let mut a_5855: [f64; 2] = <[f64; 2]>::u();
        let mut b_5856: [f64; 2] = <[f64; 2]>::u();
        let mut x_5857: i64 = 0;
        let mut i2_5858: i64 = 0;
        let mut i_2_8653: i64 = 0;
        let mut i_3_8654: i64 = 0;
        lo_5849 = 99.0;
        hi_5850 = -99.0;
        n_5852 = p_5847.len();
        i_5851 = 0;;
        'l1: while (i_5851 < n_5852) {
            lo_5849 = m::min(lo_5849, p_5847.at(i_5851)[1]);;
            hi_5850 = m::max(hi_5850, p_5847.at(i_5851)[1]);;
            i_5851 = i_5851 + 1;
        }
        y_5853 = 0.max(i64f(m::floor(lo_5849)));;
        'l2: while (y_5853 <= 63.min(i64f(m::ceil(hi_5850)))) {
            xs_5854 = Arr::<f64>::of(vec![]);;
            i_2_8653 = 0;;
            'l3: while (i_2_8653 < n_5852) {
                a_5855 = p_5847.get(i_2_8653);;
                b_5856 = p_5847.getf((((i_2_8653 + 1) as f64) % (n_5852 as f64)));;
                if ((a_5855[1] <= ((y_5853 as f64) + 0.5)) != (b_5856[1] <= ((y_5853 as f64) + 0.5))) {
                    let _ = xs_5854.push((a_5855[0] + (((((y_5853 as f64) + 0.5) - a_5855[1]) / (b_5856[1] - a_5855[1])) * (b_5856[0] - a_5855[0]))));
                }
                i_2_8653 = i_2_8653 + 1;
            }
            let _ = xs_5854.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut u_5859: f64 = b0_; let mut v_5860: f64 = b1_;         return (u_5859 - v_5860);
 });
            i_3_8654 = 0;;
            'l4: while ((i_3_8654 + 1) < xs_5854.len()) {
                x_5857 = 0.max(i64f(m::ceil((xs_5854.get(i_3_8654) - 0.5))));;
                'l5: while (((x_5857 as f64) < (xs_5854.get((i_3_8654 + 1)) - 0.499)) && (x_5857 < 128)) {
                    i2_5858 = self.f_pI_615_0(x_5857, y_5853);;
                    if (self.g_DD_4030.r().get(self.g_B_4029.r().geti(i2_5858)) < 4.85) {
                        self.g_B_4029.r().set(i2_5858, m_5848);;
                    }
                    x_5857 = x_5857 + 1;
                }
                i_3_8654 = (i_3_8654 + 2);;
            }
            y_5853 = y_5853 + 1;
        }
    }

    fn f_zs_616_2(&self, x_4141: f64, y_4142: i64, m_4143: f64) {
        let mut i_4144: i64 = 0;
        let mut x_2_7854: i64 = 0;
        let mut y_2_7855: i64 = 0;
        x_2_7854 = i64f(m::floor(x_4141));;
        y_2_7855 = y_4142;;
        if ((((x_2_7854 < 0) || (y_2_7855 < 0)) || (x_2_7854 >= 128)) || (y_2_7855 >= 64)) {
            return;
        }
        i_4144 = (((y_2_7855 * 136) + x_2_7854) + 548);
        if (self.g_DD_4030.r().getf(m_4143) >= self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_4144))) {
            self.g_B_4029.r().set(i_4144, m_4143);;
        }
    }

    fn f_zr_617_9(&self, x_4145: i64, y_4146: i64, w_4147: f64, h_4148: f64, m_4149: f64) {
        let mut j_4150: i64 = 0;
        let mut i_4151: i64 = 0;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        x_2_7856 = x_4145;;
        y_2_7857 = y_4146;;
        j_4150 = 0;
        'l1: while ((j_4150 as f64) < h_4148) {
            i_4151 = 0;
            'l2: while ((i_4151 as f64) < w_4147) {
                self.f_zs_616_0((x_2_7856 + i_4151), (y_2_7857 + j_4150), m_4149);
                i_4151 = i_4151 + 1;
            }
            j_4150 = j_4150 + 1;
        }
    }

    fn f_zl_621_1(&self, x0_4174: i64, y0_4175: i64, x1_4176: f64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_7868: f64 = f64::NAN;
        th_2_7868 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - (x0_4174 as f64))), ((y1_4177 - y0_4175).abs() as f64)))));
        o_4181 = ((th_2_7868 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round((((x0_4174 as f64) + (((x1_4176 - (x0_4174 as f64)) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_7868 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_9(x_4183, y_4184, th_2_7868, th_2_7868, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_2(&self, x0_4174: f64, y0_4175: i64, x1_4176: f64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_7868: f64 = f64::NAN;
        th_2_7868 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs((x1_4176 - x0_4174)), ((y1_4177 - y0_4175).abs() as f64)))));
        o_4181 = ((th_2_7868 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + (((x1_4176 - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_7868 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_9(x_4183, y_4184, th_2_7868, th_2_7868, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_zl_621_3(&self, x0_4174: f64, y0_4175: i64, x1_4176: i64, y1_4177: i64, m_4178: f64, th_4179: f64) {
        let mut n_4180: i64 = 0;
        let mut o_4181: f64 = f64::NAN;
        let mut i_4182: i64 = 0;
        let mut x_4183: i64 = 0;
        let mut y_4184: i64 = 0;
        let mut th_2_7868: f64 = f64::NAN;
        th_2_7868 = { let t0 = th_4179; if tr(t0) { t0 } else { 1.0 } };;
        n_4180 = 1.max(i64f(m::ceil(m::max(m::abs(((x1_4176 as f64) - x0_4174)), ((y1_4177 - y0_4175).abs() as f64)))));
        o_4181 = ((th_2_7868 - 1.0) / 2.0);
        i_4182 = 0;
        'l1: while (i_4182 <= n_4180) {
            x_4183 = i64f(m::round(((x0_4174 + ((((x1_4176 as f64) - x0_4174) * (i_4182 as f64)) / (n_4180 as f64))) - o_4181)));
            y_4184 = i64f(m::round((((y0_4175 as f64) + ((((y1_4177 - y0_4175) * i_4182) as f64) / (n_4180 as f64))) - o_4181)));
            if (th_2_7868 == 1.0) {
                self.f_zs_616_0(x_4183, y_4184, m_4178);
            } else {
                self.f_zr_617_9(x_4183, y_4184, th_2_7868, th_2_7868, m_4178);
            }
            i_4182 = i_4182 + 1;
        }
    }

    fn f_TENT_1083(&self, k_6050: &R<S12>, S_6051: &R<S8>, M_6052: &R<S28>) {
        let mut T_6053: f64 = f64::NAN;
        let mut w_6054: f64 = f64::NAN;
        let mut g_6055: f64 = f64::NAN;
        let mut o_6056: f64 = f64::NAN;
        let mut o2_6057: f64 = f64::NAN;
        let mut x_6058: i64 = 0;
        let mut f_6059: f64 = f64::NAN;
        let mut X_6060: i64 = 0;
        let mut x_2_8743: i64 = 0;
        T_6053 = S_6051.T_.get();
        w_6054 = (S_6051.wd_.get() * (0.75 + (0.25 * S_6051.gu_.get())));
        g_6055 = (S_6051.G_.r().get(4) * (0.7 + (0.3 * S_6051.gu_.get())));
        o_6056 = ((m::sin((T_6053 * 2.1)) * ((0.3 * w_6054) + (1.2 * g_6055))) + (w_6054 * 0.6));
        o2_6057 = (((m::sin(((T_6053 * 2.1) + 1.2)) * ((0.3 * w_6054) + (1.3 * g_6055))) + (w_6054 * 0.6)) + (g_6055 * 0.6));
        f_6059 = ((m::sin((T_6053 * 3.1)) * (w_6054 + g_6055)) * 1.4);
        X_6060 = (-5);
        self.f_force_1045(&Arr::<[f64; 2]>::of(vec![[((X_6060 + 104) as f64), 24.0], [(((X_6060 + 96) as f64) + (o_6056 * 1.2)), (34.0 - g_6055)], [(((X_6060 + 85) as f64) + o_6056), 45.0], [(((X_6060 + 85) as f64) + (o_6056 * 0.6)), 57.0], [((X_6060 + 91) as f64), 57.0], [((X_6060 + 91) as f64), 45.0], [((X_6060 + 100) as f64), 34.0], [((X_6060 + 104) as f64), 33.0]]), M_6052.d[0].get());
        self.f_force_1045(&Arr::<[f64; 2]>::of(vec![[((X_6060 as f64) + 103.6), 24.0], [((X_6060 + 104) as f64), 33.0], [((X_6060 + 109) as f64), 34.0], [((X_6060 + 118) as f64), 45.0], [((X_6060 + 118) as f64), 57.0], [(((X_6060 + 123) as f64) + (o2_6057 * 0.6)), 57.0], [(((X_6060 + 124) as f64) + o2_6057), 45.0], [(((X_6060 + 112) as f64) + (o2_6057 * 1.2)), (34.0 - g_6055)]]), M_6052.d[1].get());
        self.f_force_1045(&Arr::<[f64; 2]>::of(vec![[((X_6060 + 91) as f64), 45.0], [((X_6060 + 100) as f64), 34.0], [((X_6060 + 100) as f64), 37.0], [(((X_6060 as f64) + 93.5) + (f_6059 * 0.6)), 46.0], [(((X_6060 + 93) as f64) + f_6059), 52.0], [((X_6060 + 91) as f64), 52.0]]), M_6052.d[48].get());
        self.f_force_1045(&Arr::<[f64; 2]>::of(vec![[((X_6060 + 118) as f64), 45.0], [((X_6060 + 109) as f64), 34.0], [((X_6060 + 109) as f64), 37.0], [(((X_6060 as f64) + 115.5) + (f_6059 * 0.6)), 46.0], [(((X_6060 + 116) as f64) + f_6059), 52.0], [((X_6060 + 118) as f64), 52.0]]), M_6052.d[48].get());
        x_6058 = 86;;
        'l1: while (x_6058 < 91) {
            self.f_zs_616_2((((X_6060 + x_6058) as f64) + o_6056), 45, M_6052.d[2].get());
            x_6058 = x_6058 + 1;
        }
        x_2_8743 = 118;;
        'l2: while (x_2_8743 < 124) {
            self.f_zs_616_2((((X_6060 + x_2_8743) as f64) + o2_6057), 45, M_6052.d[2].get());
            x_2_8743 = x_2_8743 + 1;
        }
        self.f_zl_621_1((X_6060 + 104), 25, (((X_6060 + 120) as f64) + o2_6057), 45, M_6052.d[2].get(), f64::NAN);
        self.f_zl_621_2((((X_6060 + 120) as f64) + o2_6057), 45, (((X_6060 + 120) as f64) + (o2_6057 * 0.6)), 57, M_6052.d[2].get(), f64::NAN);
        self.f_zl_621_0((X_6060 + 104), 25, (X_6060 + 101), 20, M_6052.d[41].get(), 1);
        self.f_zl_621_0((X_6060 + 104), 25, (X_6060 + 107), 20, M_6052.d[41].get(), 1);
        self.f_zr_617_1((X_6060 + 103), 20, 2, 6, M_6052.d[41].get());
        self.f_zl_621_3((((X_6060 + 120) as f64) + o2_6057), 46, (X_6060 + 122), 58, M_6052.d[41].get(), f64::NAN);
        self.f_zr_617_1((X_6060 + 121), 57, 2, 4, M_6052.d[49].get());
    }

    fn f_GROUND_1090(&self, S_6122: &R<S8>, M_6123: &R<S28>, T_6124: f64) {
        let mut G_6125: Arr<f64> = <Arr<f64>>::u();
        let mut u_6126: f64 = f64::NAN;
        let mut x_6127: i64 = 0;
        let mut y_6128: f64 = f64::NAN;
        let mut i_6129: i64 = 0;
        let mut u_2_8771: f64 = f64::NAN;
        let mut u_3_8772: f64 = f64::NAN;
        let mut x_3_8774: [f64; 3] = <[f64; 3]>::u();
        let mut x_4_8775: [f64; 3] = <[f64; 3]>::u();
        let mut x_5_8776: i64 = 0;
        let mut y_3_8778: i64 = 0;
        let mut i_3_8780: i64 = 0;
        let mut i_4_8781: i64 = 0;
        let mut i_5_8782: i64 = 0;
        G_6125 = S_6122.G_.get();
        u_6126 = G_6125.get(3);;
        if (u_6126 > 0.03) {
            x_6127 = (-21);;
            'l1: while (x_6127 < 22) {
                'c1: {
                    y_6128 = ((m::sqrt((1.0 - (((x_6127 * x_6127) as f64) / 484.0))) * 4.6) * u_6126);;
                    if ((x_6127.abs() as f64) > (21.0 * u_6126)) {
                        break 'c1;
                    }
                    i_6129 = i64f(m::round(((58.0 - (y_6128 * 0.6)) + (0.4 * self.f_torn_737_0((((x_6127 as f64) * 0.6) + 40.0))))));;
                    'l2: while (i_6129 < i64f(m::round(((58.0 + y_6128) + (0.5 * self.f_torn_737_0(((x_6127 as f64) * 0.7))))))) {
                        if ((i_6129 as f64) >= self.f_gy_1044(((57 + x_6127) as f64))) {
                            self.f_zs_616_0((57 + x_6127), i_6129, M_6123.d[9].get());
                        }
                        i_6129 = i_6129 + 1;
                    }
                }
                x_6127 = x_6127 + 1;
            }
        }
        u_2_8771 = (((G_6125.get(2) * 0.8) + (G_6125.get(10) * 0.7)) + G_6125.get(8));;
        if (u_2_8771 > 0.06) {
            i_3_8780 = 0;;
            'l3: while (i_3_8780 < 5) {
                x_3_8774 = (Arr::<[f64; 3]>::of(vec![[76.0, 61.0, 7.0], [97.0, 61.0, 9.0], [57.0, 62.0, 7.0], [117.0, 60.0, 6.0], [36.0, 61.0, 6.0]])).get(i_3_8780);;
                self.f_ze_618(x_3_8774[0], x_3_8774[1], (x_3_8774[2] * u_2_8771), (1.3 * u_2_8771), M_6123.d[10].get());
                i_3_8780 = i_3_8780 + 1;
            }
        }
        if (G_6125.get(10) > 0.05) {
            i_4_8781 = 0;;
            'l4: while (i_4_8781 < 7) {
                x_4_8775 = (Arr::<[f64; 3]>::of(vec![[33.0, 60.0, 7.0], [58.0, 62.0, 8.0], [84.0, 60.0, 8.0], [97.0, 62.0, 7.0], [112.0, 60.0, 9.0], [45.0, 60.0, 5.0], [71.0, 60.0, 6.0]])).get(i_4_8781);;
                self.f_ze_618(x_4_8775[0], x_4_8775[1], (x_4_8775[2] * G_6125.get(10)), (1.2 * G_6125.get(10)), M_6123.d[12].get());
                i_4_8781 = i_4_8781 + 1;
            }
        }
        if (G_6125.get(8) > 0.03) {
            u_3_8772 = G_6125.get(8);;
            x_5_8776 = 18;;
            'l5: while (x_5_8776 < 128) {
                i_5_8782 = i64f(m::round(((3.2 + (0.7 * m::sin(((x_5_8776 as f64) * 0.13)))) * u_3_8772)));;
                if (i_5_8782 > 0) {
                    y_3_8778 = i64f(m::round(((m::max(self.f_gy_1044((x_5_8776 as f64)), 56.0) + 4.0) + m::sin(((x_5_8776 as f64) * 0.08)))));;
                    if ((y_3_8778 + i_5_8782) < 65) {
                        self.f_zr_617_1(x_5_8776, y_3_8778, 1, i_5_8782, M_6123.d[11].get());
                    }
                    if (((x_5_8776 + i64f(m::floor((T_6124 * 11.0)))) % 13) < 5) {
                        self.f_zs_616_0(x_5_8776, (y_3_8778 + ((i32f((((x_5_8776 + i64f(m::floor((T_6124 * 11.0)))) as f64) / 13.0)) | i32i(0)) % 3)), M_6123.d[50].get());
                    }
                }
                x_5_8776 = x_5_8776 + 1;
            }
        }
    }

    fn f_FIREWOOD_1091(&self, S_6130: &R<S8>, M_6131: &R<S28>) {
        let mut d_6132: i64 = 0;
        d_6132 = i64f(m::round((4.0 * self.f_smooth01_150(S_6130.slu_.get(), 0.0, 1.0))));
        self.f_zl_621_0(49, 56, 60, 50, M_6131.d[51].get(), 3);
        self.f_zl_621_0(65, 56, 54, 50, M_6131.d[51].get(), 3);
        self.f_zr_617_1(59, 49, 2, 2, M_6131.d[52].get());
        self.f_zr_617_1(53, 49, 2, 2, M_6131.d[52].get());
        self.f_zl_621_0(45, (50 + d_6132), 68, (54 - i64f(m::round(((d_6132 as f64) * 0.5)))), M_6131.d[51].get(), 3);
        self.f_zr_617_1(44, (49 + d_6132), 2, 3, M_6131.d[52].get());
        self.f_zr_617_1(68, (53 - i64f(m::round(((d_6132 as f64) * 0.5)))), 2, 3, M_6131.d[52].get());
        self.f_zr_617_1(51, 56, 13, 2, M_6131.d[19].get());
    }

    fn f_FLAME_1092(&self, k_6133: &R<S12>, S_6134: &R<S8>, M_6135: &R<S28>) {
        let mut t_6136: f64 = f64::NAN;
        let mut F_6137: f64 = f64::NAN;
        let mut wd_6138: f64 = f64::NAN;
        let mut gu_6139: f64 = f64::NAN;
        let mut HT_6140: f64 = f64::NAN;
        let mut ws_6141: f64 = f64::NAN;
        let mut be_6142: f64 = f64::NAN;
        let mut l_6143: i64 = 0;
        let mut i_6144: i64 = 0;
        let mut q_6145: [f64; 4] = <[f64; 4]>::u();
        let mut h_6146: f64 = f64::NAN;
        let mut y_6147: i64 = 0;
        let mut u_6148: f64 = f64::NAN;
        let mut c_6149: f64 = f64::NAN;
        let mut c0_6150: f64 = f64::NAN;
        let mut hw_6151: f64 = f64::NAN;
        let mut x_6152: i64 = 0;
        let mut m_6153: f64 = f64::NAN;
        let mut a_6154: i64 = 0;
        let mut b_6155: i64 = 0;
        let mut l_2_8783: i64 = 0;
        let mut m_3_8785: f64 = f64::NAN;
        let mut i_3_8787: i64 = 0;
        let mut y_3_8792: i64 = 0;
        let mut u_3_8794: f64 = f64::NAN;
        let mut c_3_8796: i64 = 0;
        t_6136 = S_6134.T_.get();
        F_6137 = (S_6134.fi_.get() * (1.0 + (0.32 * S_6134.flr_.get())));
        wd_6138 = S_6134.wd_.get();
        gu_6139 = (wd_6138 * (0.55 + (0.45 * S_6134.gu_.get())));
        HT_6140 = ((25.0 * F_6137) * (1.0 - (0.3 * gu_6139)));
        ws_6141 = (0.42 + (0.58 * m::min(1.0, F_6137)));
        be_6142 = ((k_6133.wf_.get() * 3.0) + (17.0 * gu_6139));
        if (F_6137 < 0.13) {
            return;
        }
        l_6143 = 0;;
        'l1: while (l_6143 < 3) {
            m_6153 = vg(&([M_6135.d[53].get(), M_6135.d[54].get(), M_6135.d[55].get()]), l_6143);;
            i_6144 = (if (l_6143 == 2) { 1 } else { 0 });;
            'l2: while (i_6144 < (if (l_6143 == 2) { 4 } else { 5 })) {
                'c2: {
                    q_6145 = self.g_TG_5776.get(i_6144);;
                    h_6146 = (((HT_6140 * q_6145[2]) * self.g_TL_5777.at(l_6143)[0]) * ((1.0 + (0.16 * m::sin(((t_6136 * 4.1) + q_6145[3])))) + (0.1 * m::sin(((t_6136 * 6.3) + (q_6145[3] * 2.0))))));;
                    if (h_6146 < 1.5) {
                        break 'c2;
                    }
                    c0_6150 = (57.0 + (q_6145[0] * ws_6141));;
                    y_6147 = 0;;
                    'l3: while ((y_6147 as f64) < h_6146) {
                        u_6148 = ((y_6147 as f64) / h_6146);;
                        c_6149 = ((((57.0 + ((q_6145[0] * ws_6141) * (if (l_6143 != 0) { 0.85 } else { 1.0 }))) + (((m::sin((((t_6136 * 3.0) - (u_6148 * 3.4)) + q_6145[3])) * u_6148) * 2.2) * m::min(1.0, (F_6137 + 0.2)))) + (((be_6142 * m::pow(u_6148, 1.5)) * h_6146) / 25.0)) + (if (gu_6139 > 0.3) { ((u_6148 * 4.0) * gu_6139) } else { 0.0 }));;
                        hw_6151 = ((((q_6145[1] * ws_6141) * self.g_TL_5777.at(l_6143)[1]) * m::pow((1.0 - u_6148), 0.8)) * (0.72 + m::min(0.34, (u_6148 * 1.7))));;
                        a_6154 = i64f(m::round(m::min((c_6149 - hw_6151), c0_6150)));;
                        b_6155 = i64f(m::round(m::max((c_6149 + hw_6151), c0_6150)));;
                        if ((y_6147 < 2) || (hw_6151 > 1.5)) {
                            a_6154 = i64f(m::round((c_6149 - hw_6151)));;
                            b_6155 = i64f(m::round((c_6149 + hw_6151)));;
                        }
                        x_6152 = a_6154;;
                        'l4: while (x_6152 <= b_6155) {
                            self.f_zs_616_0(x_6152, ((56 - 1) - y_6147), m_6153);
                            x_6152 = x_6152 + 1;
                        }
                        c0_6150 = c_6149;;
                        y_6147 = y_6147 + 1;
                    }
                }
                i_6144 = i_6144 + 1;
            }
            l_6143 = l_6143 + 1;
        }
        if ((F_6137 > 0.6) && (gu_6139 < 0.5)) {
            l_2_8783 = 0;;
            'l5: while (l_2_8783 < 2) {
                'c5: {
                    u_3_8794 = (((t_6136 * (0.62 + ((l_2_8783 as f64) * 0.17))) + ((l_2_8783 as f64) * 0.45)) % 1.0);;
                    i_3_8787 = i64f(m::round(((1.0 - u_3_8794) * 6.0)));;
                    if (i_3_8787 < 2) {
                        break 'c5;
                    }
                    c_3_8796 = i64f(m::round((((57.0 + vg(&([1.0, -4.0]), l_2_8783)) + (m::sin(((t_6136 * 2.0) + ((l_2_8783 * 2) as f64))) * 1.6)) + ((be_6142 * (1.0 + (u_3_8794 * 0.4))) * 0.8))));;
                    y_3_8792 = i64f(m::round(((56.0 - (HT_6140 * (1.02 - ((l_2_8783 as f64) * 0.2)))) - (u_3_8794 * 8.0))));;
                    m_3_8785 = (if (l_2_8783 != 0) { M_6135.d[54].get() } else { M_6135.d[53].get() });;
                    self.f_zr_617_1(c_3_8796, (y_3_8792 - i_3_8787), 1, i_3_8787, m_3_8785);
                    self.f_zr_617_1((c_3_8796 - 1), ((y_3_8792 - i_3_8787) + 2), 1, (i_3_8787 - 2), m_3_8785);
                    if (i_3_8787 > 4) {
                        self.f_zr_617_1((c_3_8796 + 1), ((y_3_8792 - i_3_8787) + 3), 1, (i_3_8787 - 4), m_3_8785);
                    }
                }
                l_2_8783 = l_2_8783 + 1;
            }
        }
    }

    fn f_KETTLE_1093(&self, k_6156: &R<S12>, S_6157: &R<S8>, M_6158: &R<S28>) {
        let mut s_6159: i64 = 0;
        let mut x_6160: i64 = 0;
        let mut y_6161: i64 = 0;
        let mut l_6162: i64 = 0;
        {  let t0 = S_6157.swg_.get(); let t1 = (t0 + ((((S_6157.wd_.get() * (1.4 + (1.6 * S_6157.gu_.get()))) + (m::sin((S_6157.T_.get() * 2.2)) * (0.35 + (S_6157.wd_.get() * 1.3)))) - S_6157.swg_.get()) * m::min(1.0, (k_6156.dt_.get() * 4.0)))); S_6157.swg_.set(t1);  };
        s_6159 = i64f(m::round(S_6157.swg_.get()));
        x_6160 = (69 + s_6159);
        y_6161 = 40;
        l_6162 = (if ((S_6157.bo2_.get() > 0.5) && (m::sin((S_6157.T_.get() * 9.0)) > 0.0)) { 1 } else { 0 });
        self.f_zs_616_0(69, 32, M_6158.d[56].get());
        self.f_zs_616_0(69, 33, M_6158.d[56].get());
        self.f_zs_616_0((69 + i64f(m::round(((s_6159 as f64) * 0.4)))), 34, M_6158.d[56].get());
        self.f_zs_616_0((69 + i64f(m::round(((s_6159 as f64) * 0.6)))), 35, M_6158.d[56].get());
        self.f_zr_617_1((x_6160 - 3), (y_6161 - 3), 1, 4, M_6158.d[56].get());
        self.f_zr_617_1((x_6160 + 3), (y_6161 - 3), 1, 4, M_6158.d[56].get());
        self.f_zr_617_1((x_6160 - 2), (y_6161 - 4), 5, 1, M_6158.d[56].get());
        self.f_zr_617_1((x_6160 - 2), ((y_6161 - 1) - l_6162), 5, 1, M_6158.d[57].get());
        self.f_zs_616_0(x_6160, ((y_6161 - 2) - l_6162), M_6158.d[58].get());
        self.f_zr_617_1((x_6160 - 3), y_6161, 7, 1, M_6158.d[57].get());
        self.f_zr_617_1((x_6160 - 4), (y_6161 + 1), 9, 5, M_6158.d[57].get());
        self.f_zr_617_1((x_6160 - 3), (y_6161 + 6), 7, 1, M_6158.d[58].get());
        self.f_zr_617_1((x_6160 - 4), (y_6161 + 5), 9, 1, M_6158.d[58].get());
        self.f_zr_617_1((x_6160 - 6), (y_6161 + 1), 2, 2, M_6158.d[57].get());
        self.f_zr_617_1((x_6160 - 7), y_6161, 2, 1, M_6158.d[57].get());
        self.f_zr_617_1((x_6160 - 2), (y_6161 + 2), 1, 3, M_6158.d[59].get());
        self.f_zr_617_1((x_6160 - 1), (y_6161 + 1), 2, 1, M_6158.d[59].get());
        S_6157.kx_.set((x_6160 as f64));;
    }

    fn f_zsp_623(&self, rows_4190: &Arr<Sym>, pal_4191: &R<S36>, x_4192: i64, y_4193: i64, flip_4194: bool) {
        let mut j_4195: i64 = 0;
        let mut r_4196: Sym = Sym(0);
        let mut n_4197: i64 = 0;
        let mut i_4198: i64 = 0;
        let mut ch_4199: Sym = Sym(0);
        let mut x_2_7872: i64 = 0;
        let mut y_2_7873: i64 = 0;
        x_2_7872 = x_4192;;
        y_2_7873 = y_4193;;
        j_4195 = 0;
        'l1: while (j_4195 < rows_4190.len()) {
            r_4196 = rows_4190.get(j_4195);
            n_4197 = self.st.len(r_4196);
            i_4198 = 0;
            'l2: while (i_4198 < n_4197) {
                ch_4199 = self.st.char_at(r_4196, ((if flip_4194 { ((n_4197 - 1) - i_4198) } else { i_4198 }) as f64));
                if ((ch_4199 != Sym(48)) && !(pal_4191.dg(ch_4199).is_nan())) {
                    self.f_zs_616_0((x_2_7872 + i_4198), (y_2_7873 + j_4195), pal_4191.dg(ch_4199));
                }
                i_4198 = i_4198 + 1;
            }
            j_4195 = j_4195 + 1;
        }
    }

    fn f_FOX_1094(&self, k_6163: &R<S12>, S_6164: &R<S8>, M_6165: &R<S28>) {
        let mut on_6166: bool = false;
        let mut dt_6167: f64 = f64::NAN;
        let mut r_6168: Arr<Sym> = <Arr<Sym>>::u();
        let mut x_6169: i64 = 0;
        let mut mv_6171: bool = false;
        let mut m_6172: f64 = f64::NAN;
        let mut m_2_8801: f64 = f64::NAN;
        on_6166 = (((S_6164.wi_.get() == 3.0) || (S_6164.wi_.get() == 6.0)) && (S_6164.H_.get() == 2.0));
        dt_6167 = k_6163.dt_.get();
        mv_6171 = false;
        m_6172 = S_6164.fxm_.get();
        if (!on_6166 && (S_6164.fx_.get() > 140.0)) {
            S_6164.fxm_.set(4.0);;
            S_6164.fxs_.set(20.0);;
            return;
        }
        if (m_6172 == 0.0) {
            mv_6171 = true;;
            S_6164.fx_.set(m::max(88.0, (S_6164.fx_.get() - (dt_6167 * 12.0))));;
            if (S_6164.fx_.get() <= 88.0) {
                S_6164.fxm_.set(1.0);;
                S_6164.fxs_.set((if (S_6164.T_.get() < 0.2) { 5.0 } else { 1e-7 }));;
            }
            if !on_6166 {
                S_6164.fxm_.set(2.0);;
                S_6164.fxs_.set(0.3);;
            }
        } else {
            if (m_6172 == 1.0) {
                {  let t0 = S_6164.fxs_.get(); let t1 = (t0 + dt_6167); S_6164.fxs_.set(t1);  };
                if ((S_6164.fxs_.get() > 20.0) || !on_6166) {
                    S_6164.fxm_.set(2.0);;
                    S_6164.fxs_.set(1e-7);;
                }
            } else {
                if (m_6172 == 2.0) {
                    {  let t2 = S_6164.fxs_.get(); let t3 = (t2 + dt_6167); S_6164.fxs_.set(t3);  };
                    if (S_6164.fxs_.get() > 0.75) {
                        S_6164.fxm_.set(3.0);;
                    }
                } else {
                    if (m_6172 == 3.0) {
                        mv_6171 = true;;
                        {  let t4 = S_6164.fx_.get(); let t5 = (t4 + (dt_6167 * ((if on_6166 { 13 } else { 20 }) as f64))); S_6164.fx_.set(t5);  };
                        if (S_6164.fx_.get() > 142.0) {
                            S_6164.fxm_.set(4.0);;
                            S_6164.fxs_.set(1e-7);;
                        }
                    } else {
                        {  let t6 = S_6164.fxs_.get(); let t7 = (t6 + dt_6167); S_6164.fxs_.set(t7);  };
                        if (on_6166 && (S_6164.fxs_.get() > 9.0)) {
                            S_6164.fxm_.set(0.0);;
                        }
                        return;
                    }
                }
            }
        }
        if mv_6171 {
            {  let t8 = S_6164.fxl_.get(); let t9 = (t8 + (dt_6167 * 13.0)); S_6164.fxl_.set(t9);  };
        }
        x_6169 = i64f(m::round(S_6164.fx_.get()));;
        m_2_8801 = S_6164.fxm_.get();;
        r_6168 = (if (m_2_8801 == 1.0) { (if (S_6164.fxs_.get() < 0.3) { self.g_AN_5739.fox0_.get() } else { self.g_AN_5739.foxsit_.get() }) } else { (if (m_2_8801 == 2.0) { (if (S_6164.fxs_.get() < 0.35) { self.g_AN_5739.fox0_.get() } else { self.g_AN_5739.foxf_.get() }) } else { (if ((i64f(m::floor((S_6164.fxl_.get() / 2.4))) % 2) != 0) { self.g_AN_5739.fox1_.get() } else { self.g_AN_5739.fox0_.get() }) }) });;
        self.f_zsp_623(&r_6168, &{ let t10: f64 = M_6165.d[60].get(); let t11: f64 = M_6165.d[61].get(); let t12: f64 = M_6165.d[62].get(); let t13: f64 = M_6165.d[62].get(); let t14: f64 = M_6165.d[62].get(); R::new(S36 { d: [Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }, (x_6169 - (i32i(self.st.len(r_6168.get(0))) >> (1 & 31))), ((62 - r_6168.len()) + 1), ((m_2_8801 < 3.0) && !(r_6168.clone().same(&self.g_AN_5739.foxf_.get()))));
    }

    fn f_CAMP_1086(&self, k_6077: &R<S12>, S_6078: &R<S8>, M_6079: &R<S28>) {
        let mut Q_6080: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6081: [f64; 3] = <[f64; 3]>::u();
        let mut dt_6082: f64 = f64::NAN;
        let mut T_6083: f64 = f64::NAN;
        let mut i_6084: i64 = 0;
        let mut u_6087: f64 = f64::NAN;
        let mut q_6088: i64 = 0;
        let mut off_6089: bool = false;
        let mut P_6090: Arr<f64> = <Arr<f64>>::u();
        let mut G_6091: Arr<f64> = <Arr<f64>>::u();
        let mut pg_6092: f64 = f64::NAN;
        let mut h_6093: f64 = f64::NAN;
        let mut u_2_8754: f64 = f64::NAN;
        Q_6080 = S_6078.W_.get();
        w3_6081 = k_6077.w3_.get();
        dt_6082 = k_6077.dt_.get();
        T_6083 = S_6078.T_.get();
        off_6089 = false;
        P_6090 = S_6078.P_.get();
        G_6091 = S_6078.G_.get();
        pg_6092 = S_6078.wi_.get();
        self.g_EDGE__5782.set(self.g_EDGE_4114.get());;
        self.g_EDGE_4114.set(self.g_LGE_5737.clone());;
        S_6078.sno_.set(k_6077.sa_.get());;
        u_6087 = ((0.42 * w3_6081[0]) * (1.0 - (0.3 * S_6078.wr_.get())));;
        k_6077.sa_.set((if (k_6077.sa_.get() < 0.004) { 1e-7 } else { m::min(0.69, (u_6087 + ((0.69 - u_6087) * k_6077.sa_.get()))) }));;
        let _ = self.f_hour_1047(&S_6078, w3_6081);
        h_6093 = S_6078.H_.get();;
        i_6084 = 0;;
        'l1: while (i_6084 < 12) {
            q_6088 = (if ((i_6084 as f64) == pg_6092) { 1 } else { 0 });;
            { let t0 = S_6078.Ld_.get(); let t1 = i_6084; let t2 = t0.get(t1); let t3 = (t2 + self.f_clamp_2_2(((q_6088 as f64) - S_6078.Ld_.r().get(i_6084)), ((-dt_6082) / 12.0), (dt_6082 / 12.0))); t0.set(t1, t3);  };
            { let t4 = i_6084; let t5 = self.f_smooth01_150(S_6078.Ld_.r().get(i_6084), 0.28, 1.0); P_6090.set(t4, t5); };
            { let t6 = S_6078.Gd_.get(); let t7 = i_6084; let t8 = t6.get(t7); let t9 = (t8 + self.f_clamp_2_2(((q_6088 as f64) - S_6078.Gd_.r().get(i_6084)), ((-dt_6082) / 18.0), (dt_6082 / 18.0))); t6.set(t7, t9);  };
            { let t10 = i_6084; let t11 = self.f_smooth01_150(S_6078.Gd_.r().get(i_6084), 0.3, 1.0); G_6091.set(t10, t11); };
            i_6084 = i_6084 + 1;
        }
        {  let t12 = self.f_clamp_2_0(((k_6077.wf_.get() - 0.32) * 2.6), 0, 1); S_6078.wd_.set(t12); };
        {  let t13 = self.f_ap_1043_0(S_6078.lm_.get(), vgf(&self.g_LAMP_5734.atf(pg_6092), h_6093), (dt_6082 / 4.0)); S_6078.lm_.set(t13); };
        {  let t14 = S_6078.fi_.get(); let t15 = (t14 + ((vgf(&self.g_FIRE_5733.atf(pg_6092), h_6093) - S_6078.fi_.get()) * (1.0 - m::exp(((-dt_6082) * 0.3))))); S_6078.fi_.set(t15);  };
        {  let t16 = self.f_ap_1043_0(S_6078.smo_.get(), vgf(&self.g_SMO_5735.atf(pg_6092), h_6093), (dt_6082 / 6.0)); S_6078.smo_.set(t16); };
        {  let t17 = self.f_ap_1043_0(S_6078.stm_.get(), (if (pg_6092 == 8.0) { 1.0 } else { (if (pg_6092 == 2.0) { 0.7 } else { (if (pg_6092 == 10.0) { 0.6 } else { 0.0 }) }) }), (dt_6082 / 7.0)); S_6078.stm_.set(t17); };
        self.f_CLOCKS_1087(&k_6077, &S_6078);
        self.f_SUNS_1088(&S_6078, &M_6079, w3_6081, &Q_6080);
        if !off_6089 {
            self.f_FAIRS_1082(&S_6078, &M_6079);
            self.f_CLOUDS_1079(&Q_6080, T_6083, &M_6079);
        }
        self.f_VALLEY_1089(&k_6077, &S_6078, &M_6079);
        u_2_8754 = (((m::sin((S_6078.wv_.get() * 0.5)) * (0.4 + (k_6077.wf_.get() * 1.2))) + ((k_6077.wf_.get() * 3.0) * (0.3 + (S_6078.wd_.get() * 0.7)))) + ((S_6078.wd_.get() * S_6078.gu_.get()) * 2.0));;
        self.f_TREES_1085(&S_6078, &M_6079, u_2_8754);
        self.f_INSIDE_1084(&S_6078, &M_6079);
        self.f_TENT_1083(&k_6077, &S_6078, &M_6079);
        self.f_GROUND_1090(&S_6078, &M_6079, T_6083);
        self.f_FIREWOOD_1091(&S_6078, &M_6079);
        self.f_FLAME_1092(&k_6077, &S_6078, &M_6079);
        self.f_KETTLE_1093(&k_6077, &S_6078, &M_6079);
        self.f_FOX_1094(&k_6077, &S_6078, &M_6079);
    }

    fn f_anon_1075(&self, k_6002: &R<S12>, S_6003: &R<S8>, M_6004: &R<S28>) {
        self.f_CAMP_1086(&k_6002, &S_6003, &M_6004);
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
        let mut cx_2_8004: i64 = 0;
        let mut cy_2_8005: i64 = 0;
        let mut col_2_8006: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_8009: f64 = f64::NAN;
        if (a_4490 < 0.02) {
            return;
        }
        cx_2_8004 = i64f(m::round(cx_4487));;
        cy_2_8005 = i64f(m::round(cy_4488));;
        col_2_8006 = self.f_C_1(&{ let t0 = col_4491.clone(); if t0.some() { t0 } else { Arr::of(vec![255.0, 154.0, 60.0]) } });;
        y0_4492 = 0.max((cy_2_8005 - r_4489));
        y1_4493 = 63.min((cy_2_8005 + r_4489));
        x0_4494 = 0.max((cx_2_8004 - r_4489));
        x1_4495 = 127.min((cx_2_8004 + r_4489));
        R_4496 = (col_2_8006.get(0) * a_4490);
        G_4497 = (col_2_8006.get(1) * a_4490);
        Q_4498 = (col_2_8006.get(2) * a_4490);
        r2_4503 = (r_4489 * r_4489);
        y_4500 = y0_4492;;
        'l1: while (y_4500 <= y1_4493) {
            x_4499 = x0_4494;; i_4501 = (((y_4500 * 128) + x_4499) * 3);;
            'l2: while (x_4499 <= x1_4495) {
                'c2: {
                    d_4502 = (((x_4499 - cx_2_8004) * (x_4499 - cx_2_8004)) + ((y_4500 - cy_2_8005) * (y_4500 - cy_2_8005)));;
                    if (d_4502 >= r2_4503) {
                        break 'c2;
                    }
                    d_2_8009 = (1.0 - (m::sqrt((d_4502 as f64)) / (r_4489 as f64)));;
                    l_g_fb_5.set(i_4501, m::min(255.0, ((l_g_fb_5.geti(i_4501) as f64) + (R_4496 * d_2_8009))));;
                    l_g_fb_5.set((i_4501 + 1), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 1)) as f64) + (G_4497 * d_2_8009))));;
                    l_g_fb_5.set((i_4501 + 2), m::min(255.0, ((l_g_fb_5.geti((i_4501 + 2)) as f64) + (Q_4498 * d_2_8009))));;
                }
                x_4499 = x_4499 + 1; i_4501 = (i_4501 + 3);;
            }
            y_4500 = y_4500 + 1;
        }
    }

    fn f_anon_1097(&self, M_6177: &R<S28>) {
        self.g_TENTM_5784.r().setif(M_6177.d[0].get(), 1);;
    }

    fn f_anon_1098(&self, M_6177: &R<S28>) {
        self.g_TENTM_5784.r().setif(M_6177.d[1].get(), 1);;
    }

    fn f_anon_1099(&self, M_6177: &R<S28>) {
        self.g_TENTM_5784.r().setif(M_6177.d[2].get(), 1);;
    }

    fn f_anon_1100(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[5].get(), 1);;
    }

    fn f_anon_1101(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[6].get(), 1);;
    }

    fn f_anon_1102(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[7].get(), 1);;
    }

    fn f_anon_1103(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[8].get(), 1);;
    }

    fn f_anon_1104(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[9].get(), 1);;
    }

    fn f_anon_1105(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[10].get(), 1);;
    }

    fn f_anon_1106(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[11].get(), 1);;
    }

    fn f_anon_1107(&self, M_6177: &R<S28>) {
        self.g_GRM_5786.r().setif(M_6177.d[12].get(), 1);;
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_6670: f64 = f64::NAN;
        n_2_6670 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6670 - (i64f(m::floor(n_2_6670)) as f64));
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
        let mut xf_2_6671: f64 = f64::NAN;
        let mut yf_2_6672: f64 = f64::NAN;
        xi_795 = i64f(m::floor(x_793));
        yi_796 = i64f(m::floor(y_794));
        xf_797 = (x_793 - (xi_795 as f64));
        yf_798 = (y_794 - (yi_796 as f64));
        xf_2_6671 = ((xf_797 * xf_797) * (3.0 - (2.0 * xf_797)));;
        yf_2_6672 = ((yf_798 * yf_798) * (3.0 - (2.0 * yf_798)));;
        a_799 = self.f_hsh_84_0((xi_795 + (yi_796 * 57)));
        b_800 = self.f_hsh_84_0(((xi_795 + 1) + (yi_796 * 57)));
        c_801 = self.f_hsh_84_0((xi_795 + ((yi_796 + 1) * 57)));
        d_802 = self.f_hsh_84_0(((xi_795 + 1) + ((yi_796 + 1) * 57)));
        return (((a_799 + ((b_800 - a_799) * xf_2_6671)) + ((c_801 - a_799) * yf_2_6672)) + (((((a_799 - b_800) - c_801) + d_802) * xf_2_6671) * yf_2_6672));
    }

    fn f_wfbm_86(&self, x_803: f64, y_804: f64) -> f64 {
        return (((self.f_wnoise_85(x_803, y_804) * 0.55) + (self.f_wnoise_85(((x_803 * 2.1) + 5.2), ((y_804 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_85(((x_803 * 4.3) + 9.1), ((y_804 * 4.3) + 3.7)) * 0.15));
    }

    fn f_TABLES_1096(&self, M_6177: &R<S28>) {
        let mut q_6178: Sym = Sym(0);
        let mut c_6179: R<S15> = <R<S15>>::u();
        let mut x_6180: i64 = 0;
        let mut y_6181: i64 = 0;
        let mut d_6182: f64 = f64::NAN;
        self.g_CAP_5783.set(Ta::<u8>::new(256.0));;
        self.g_TENTM_5784.set(Ta::<u8>::new(256.0));;
        self.g_GRM_5786.set(Ta::<u8>::new(256.0));;
        let t0 = M_6177.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(209), Sym(141), Sym(142), Sym(143), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(140), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            q_6178 = k_;
                if self.g_mats_5745.dg(q_6178).some() {
                    c_6179 = self.g_mats_5745.dg(q_6178)._4_.get();;
                    self.g_CAP_5783.r().setif(M_6177.dg(q_6178), (if ((tr(c_6179.nc_.get()) || tr(c_6179.ns_.get())) || tr(c_6179.e_.get())) { 0 } else { 1 }));;
                }
        }
        self.f_anon_1097(&M_6177); self.f_anon_1098(&M_6177); self.f_anon_1099(&M_6177);
        self.g_CAP_5783.r().setif(M_6177.d[3].get(), 1);;
        self.g_CAP_5783.r().setif(M_6177.d[4].get(), 1);;
        self.g_CAP_5783.r().setif(M_6177.d[2].get(), 0);;
        self.f_anon_1100(&M_6177); self.f_anon_1101(&M_6177); self.f_anon_1102(&M_6177); self.f_anon_1103(&M_6177); self.f_anon_1104(&M_6177); self.f_anon_1105(&M_6177); self.f_anon_1106(&M_6177); self.f_anon_1107(&M_6177);
        self.g_MW_5785.set(Ta::<f32>::new(((128 * 40) as f64)));;
        y_6181 = 0;;
        'l2: while (y_6181 < 40) {
            x_6180 = 0;;
            'l3: while (x_6180 < 128) {
                d_6182 = ((((x_6180 - 112) as f64) + ((y_6181 as f64) * 1.5)) / 11.0);;
                { let t1 = self.g_MW_5785.get(); let t2 = ((y_6181 * 128) + x_6180); let t3 = (m::exp(((-d_6182) * d_6182)) * (0.45 + (0.75 * self.f_wfbm_86(((x_6180 as f64) * 0.12), ((y_6181 as f64) * 0.14))))); t1.set(t2, t3); };
                x_6180 = x_6180 + 1;
            }
            y_6181 = y_6181 + 1;
        }
    }

    fn f_blend_1050(&self, o_5876: i64, c_5877: &Arr<f64>, a_5878: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = o_5876; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_5877.get(0) - (l_g_fb_5.geti(o_5876) as f64)) * a_5878)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (o_5876 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_5877.get(1) - (l_g_fb_5.geti((o_5876 + 1)) as f64)) * a_5878)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (o_5876 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_5877.get(2) - (l_g_fb_5.geti((o_5876 + 2)) as f64)) * a_5878)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_L_CAP_1108(&self, c_6183: &Arr<f64>, u_6184: f64, ts_6185: f64) {
        let mut x_6186: i64 = 0;
        let mut y_6187: i64 = 0;
        let mut i_6188: i64 = 0;
        let mut q_6189: i64 = 0;
        let mut d_6190: f64 = f64::NAN;
        let mut a_6191: f64 = f64::NAN;
        y_6187 = 1;; i_6188 = self.f_pI_615_0(0, 1);;
        'l1: while (y_6187 < 60) {
            x_6186 = 0;;
            'l2: while (x_6186 < 128) {
                'c2: {
                    q_6189 = self.g_B_4029.r().geti(i_6188);;
                    if !(self.g_CAP_5783.r().geti(q_6189) != 0) {
                        break 'c2;
                    }
                    d_6190 = self.g_DD_4030.r().get(q_6189);;
                    a_6191 = (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6188 - 136))) < d_6190) { 0.85 } else { (if (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6188 - (2 * 136)))) < d_6190) { 0.62 } else { (if ((d_6190 > 3.0) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6188 - (3 * 136)))) < d_6190)) { 0.42 } else { 0.0 }) }) });;
                    if (self.g_TENTM_5784.r().geti(q_6189) != 0) {
                        a_6191 = (a_6191 * (ts_6185 * 1.15));;
                    }
                    if tr(a_6191) {
                        self.f_blend_1050((((y_6187 * 128) + x_6186) * 3), &c_6183, m::min(0.96, (a_6191 * u_6184)));
                    }
                }
                x_6186 = x_6186 + 1; i_6188 = i_6188 + 1;
            }
            y_6187 = y_6187 + 1; i_6188 = (i_6188 + (136 - 128));;
        }
    }

    fn f_L_RIM_1109(&self, c_6192: &Arr<f64>, u_6193: f64, q1_6194: f64, q2_6195: f64, q3_6196: f64) {
        let mut x_6197: i64 = 0;
        let mut y_6198: i64 = 0;
        let mut i_6199: i64 = 0;
        let mut d_6200: f64 = f64::NAN;
        let mut a_6201: f64 = f64::NAN;
        y_6198 = 14;; i_6199 = self.f_pI_615_0(0, 14);;
        'l1: while (y_6198 < 63) {
            x_6197 = 0;;
            'l2: while (x_6197 < 128) {
                'c2: {
                    d_6200 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(i_6199));;
                    if ((d_6200 < 0.95) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((i_6199 - 136))) > (d_6200 - 0.25))) {
                        break 'c2;
                    }
                    a_6201 = (if (d_6200 < 1.9) { q1_6194 } else { (if (d_6200 < 3.9) { q2_6195 } else { q3_6196 }) });;
                    if (a_6201 > 0.01) {
                        self.f_blend_1050((((y_6198 * 128) + x_6197) * 3), &c_6192, m::min(0.9, (u_6193 * a_6201)));
                    }
                }
                x_6197 = x_6197 + 1; i_6199 = i_6199 + 1;
            }
            y_6198 = y_6198 + 1; i_6199 = (i_6199 + (136 - 128));;
        }
    }

    fn f_inZone_140(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_6924: i64 = 0;
        let mut y_2_6925: i64 = 0;
        x_2_6924 = x_1314;;
        y_2_6925 = y_1315;;
        return (((((x_2_6924 >= 0) && (y_2_6925 >= 0)) && (x_2_6924 < 128)) && (y_2_6925 < 64)) && (l_g_ZONE_130.geti(((y_2_6925 * 128) + x_2_6924)) == 1));
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6529: i64 = 0;
        let mut y_2_6530: i64 = 0;
        let mut c_2_6531: Arr<f64> = <Arr<f64>>::u();
        x_2_6529 = x_367;;
        y_2_6530 = y_368;;
        if (((((x_2_6529 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6529 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6530 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6530 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6531 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6530 * 128) + x_2_6529) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6531.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6531.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6531.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6531.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6531.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6531.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pm_625_0(&self, x_4203: i64, y_4204: i64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_7878: i64 = 0;
        let mut y_2_7879: i64 = 0;
        x_2_7878 = x_4203;;
        y_2_7879 = y_4204;;
        if (((((x_2_7878 >= 0) && (y_2_7879 >= 0)) && (x_2_7878 < 128)) && (y_2_7879 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7878, y_2_7879)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_7878, y_2_7879, &col_4206, a_4207);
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

    fn f_L_MW_1110(&self, sky_6202: f64, c_6203: &Arr<f64>, u_6204: f64) {
        let mut x_6205: i64 = 0;
        let mut y_6206: i64 = 0;
        y_6206 = 0;;
        'l1: while (y_6206 < 40) {
            x_6205 = 40;;
            'l2: while (x_6205 < 128) {
                if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_6205, y_6206)) as f64) == sky_6202) {
                    self.f_blend_1050((((y_6206 * 128) + x_6205) * 3), &c_6203, ((0.55 * u_6204) * self.g_MW_5785.r().get(((y_6206 * 128) + x_6205))));
                }
                x_6205 = x_6205 + 1;
            }
            y_6206 = y_6206 + 1;
        }
    }

    fn f_pm_625_1(&self, x_4203: f64, y_4204: f64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_7878: i64 = 0;
        let mut y_2_7879: i64 = 0;
        x_2_7878 = i64f(m::floor(x_4203));;
        y_2_7879 = i64f(m::floor(y_4204));;
        if (((((x_2_7878 >= 0) && (y_2_7879 >= 0)) && (x_2_7878 < 128)) && (y_2_7879 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7878, y_2_7879)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_7878, y_2_7879, &col_4206, a_4207);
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

    fn f_make_595(&self, c_3777: &R<S37>) -> R<S27> {
        let mut f_3778: R<S27> = <R<S27>>::u();
        f_3778 = R::new(S27 { m_: JC::new(<R<S38>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(235)) { 1.0 } else { (if (c_3777.size_.get() == Sym(236)) { 0.66 } else { (if (c_3777.size_.get() == Sym(237)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7683: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_7683 = (K_3783 - 1);;
        'l2: while (i_2_7683 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_7683) * ((i_2_7683 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_7683);;
            o_3795.set(i_2_7683, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_7683 = i_2_7683 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(238) } };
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
        let mut j_2_7667: i64 = 0;
        let mut f_2_7668: f64 = f64::NAN;
        let mut g_2_7669: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_7668 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_7669 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7667 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_7668)) + (l_g_NZ_3703.get((a_3745 + j_2_7667)) * f_2_7668)) * (1.0 - g_2_7669)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_7668)) + (l_g_NZ_3703.get((b_3746 + j_2_7667)) * f_2_7668)) * g_2_7669));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S27>) {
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
        let mut m_3824: R<S38> = <R<S38>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_7686: i64 = 0;
        let mut y_3_7687: i64 = 0;
        let mut y_4_7688: i64 = 0;
        let mut y_5_7689: i64 = 0;
        let mut y_6_7690: i64 = 0;
        let mut x_3_7692: i64 = 0;
        let mut x_4_7693: i64 = 0;
        let mut x_5_7694: i64 = 0;
        let mut d_3_7696: f64 = f64::NAN;
        let mut c_3_7698: i64 = 0;
        let mut c_4_7699: i64 = 0;
        let mut c_5_7700: i64 = 0;
        let mut b_3_7702: f64 = f64::NAN;
        let mut a_3_7704: f64 = f64::NAN;
        let mut a_4_7705: f64 = f64::NAN;
        let mut i_3_7707: i64 = 0;
        let mut i_4_7708: i64 = 0;
        let mut i_5_7709: i64 = 0;
        let mut p_3_7711: i64 = 0;
        let mut p_4_7712: f64 = f64::NAN;
        let mut j_3_7714: i64 = 0;
        let mut j_4_7715: i64 = 0;
        let mut q_3_7717: i64 = 0;
        let mut q_4_7718: f64 = f64::NAN;
        let mut g_3_7720: i64 = 0;
        let mut g_4_7721: f64 = f64::NAN;
        let mut g_5_7722: f64 = f64::NAN;
        let mut g_6_7723: f64 = f64::NAN;
        let mut g_7_7724: f64 = f64::NAN;
        let mut g_8_7725: f64 = f64::NAN;
        let mut e_3_7727: f64 = f64::NAN;
        let mut e_4_7728: R<S39> = <R<S39>>::u();
        let mut hi_3_7731: f64 = f64::NAN;
        let mut lo_3_7733: f64 = f64::NAN;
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
                g_3_7720 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_7720, (a_3813 / d_3816));;
                    H_3822.set(g_3_7720, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_7720, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_7727 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_7727 > 1.01) {
            i_3_7707 = 0;;
            'l5: while (i_3_7707 < A_3821.len()) {
                { let t0 = i_3_7707; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_7707) - 0.45) * e_3_7727)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_7707; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_7707) - 0.4) * e_3_7727)), 0, 1); U_3823.set(t2, t3); };
                i_3_7707 = i_3_7707 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S38 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S39>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_7692 = 0;;
        'l6: while (x_3_7692 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_7692; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_7692; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7686 = 0;;
            'l7: while (y_2_7686 < h_3806) {
                if (A_3821.get(((((y_2_7686 + 1) * s_3807) + x_3_7692) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_7692) < 0) {
                        m_3824.ty_.r().seti(x_3_7692, y_2_7686);;
                    }
                    m_3824.by_.r().seti(x_3_7692, y_2_7686);;
                }
                y_2_7686 = y_2_7686 + 1;
            }
            x_3_7692 = x_3_7692 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S39>>::of(vec![]));;
        i_4_7708 = 0;;
        'l8: while (i_4_7708 < 2) {
            c_3_7698 = 0;; y_3_7687 = 1;;
            'l9: while (y_3_7687 <= h_3806) {
                if (A_3821.get(((y_3_7687 * s_3807) + (if (i_4_7708 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_7698 = c_3_7698 + 1;
                }
                y_3_7687 = y_3_7687 + 1;
            }
            q_3_7717 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_7708; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_7698 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_7698 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7728 = R::new(S39 { p_: JC::new(Ta::<i32>::new(((q_3_7717 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7717 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7717 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7717 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_7728.clone());
            d_3_7696 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_7708 * 40) as f64));;
            x_4_7693 = 0;;
            'l10: while (x_4_7693 < q_3_7717) {
                u_3802 = (((x_4_7693 as f64) + 0.5) / (q_3_7717 as f64));;
                j_3_7714 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_7693 as f64) * 1.35)))));;
                if (i_4_7708 != 0) {
                    j_3_7714 = ((w_3805 - 1) - j_3_7714);;
                }
                g_4_7721 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_7704 = self.f_cl_590_1((m::pow(g_4_7721, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_7693 as f64) * 0.17) / sx_3803) + d_3_7696), 3.0) * 2.0) + self.f_nz_591(((((x_4_7693 as f64) * 0.45) / sx_3803) + d_3_7696), 9.0))))), 0.05, 1);;
                a_4_7705 = (1.0 - ((1.0 - a_3_7704) * m::min(1.0, ((x_4_7693 as f64) / 3.0))));;
                b_3_7702 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_7693 as f64) * 0.09) / sx_3803) + d_3_7696), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_7688 = (h_3806 - 1);;
                'l11: while (y_4_7688 >= 0) {
                    if (A_3821.get(((((y_4_7688 + 1) * s_3807) + j_3_7714) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_7688 as f64);;
                        }
                        lo_3826 = (y_4_7688 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_7688 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_7688 = y_4_7688 - 1;
                }
                if ((x_4_7693 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_7693 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_7728.m_.r().set(x_4_7693, (0.85 * m::min(1.0, (((x_4_7693 + 1) as f64) / 4.0))));;
                y_5_7689 = 0;;
                'l12: while (y_5_7689 < h_3806) {
                    'c12: {
                        g_5_7722 = (b_3_7702 + ((((y_5_7689 as f64) + 0.5) - b_3_7702) / (if ((y_5_7689 as f64) < b_3_7702) { a_4_7705 } else { (0.2 + (0.8 * a_4_7705)) })));;
                        p_3_7711 = i64f(m::floor(g_5_7722));;
                        if (((p_3_7711 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_7711 > (-5))) {
                            p_3_7711 = 0;;
                        }
                        c_4_7699 = ((y_5_7689 * q_3_7717) + x_4_7693);;
                        if ((p_3_7711 < 0) || (p_3_7711 >= h_3806)) {
                            e_4_7728.k_.r().seti(c_4_7699, 0);;
                            break 'c12;
                        }
                        e_4_7728.p_.r().seti(c_4_7699, ((p_3_7711 * w_3805) + j_3_7714));;
                        g_6_7723 = ((0.5 + (self.f_nz_591((((((x_4_7693 as f64) * 0.1) / sx_3803) + ((y_5_7689 as f64) * 0.05)) + d_3_7696), ((((y_5_7689 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7693 as f64) * 0.31) / sx_3803) + d_3_7696), ((((y_5_7689 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_7728.k_.get(); let t15 = c_4_7699; let t16 = self.f_cl_590_0((((g_6_7723 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7711 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_7728.k_.get(); let t18 = c_4_7699; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7693 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7724 = self.f_cl_590_0((((p_3_7711 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_7728.v_.get(); let t22 = c_4_7699; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7724)) + (0.4 * self.f_nz_591(((((x_4_7693 as f64) * 0.13) / sx_3803) + d_3_7696), ((((y_5_7689 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_7708 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7689 = y_5_7689 + 1;
                }
                x_4_7693 = x_4_7693 + 1;
            }
            i_4_7708 = i_4_7708 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_7709 = 0;;
        'l13: while (i_5_7709 < 2) {
            if !tr(m_3824.L_.r().get(i_5_7709)) {
                y_6_7690 = 0;;
                'l14: while (y_6_7690 < h_3806) {
                    'c14: {
                        x_5_7694 = 0;;
                        'l15: while ((x_5_7694 < w_3805) && (A_3821.get((((y_6_7690 + 1) * s_3807) + (if (i_5_7709 != 0) { (w_3805 - x_5_7694) } else { (x_5_7694 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_7690 * w_3805) + (if (i_5_7709 != 0) { ((w_3805 - 1) - x_5_7694) } else { x_5_7694 })), 1);;
                            x_5_7694 = x_5_7694 + 1;
                        }
                        if (x_5_7694 >= w_3805) {
                            break 'c14;
                        }
                        j_4_7715 = 0;;
                        'l16: while ((j_4_7715 < 26) && ((x_5_7694 + j_4_7715) < w_3805)) {
                            c_5_7700 = (if (i_5_7709 != 0) { (((w_3805 - 1) - x_5_7694) - j_4_7715) } else { (x_5_7694 + j_4_7715) });;
                            g_8_7725 = ((0.45 + (self.f_nz_591(((((c_5_7700 as f64) * 0.09) / sx_3803) + ((i_5_7709 * 40) as f64)), ((((y_6_7690 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7700 as f64) * 0.3) / sx_3803), ((((y_6_7690 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_7690 * w_3805) + c_5_7700); let t26 = m::max(m_3824.F_.r().get(((y_6_7690 * w_3805) + c_5_7700)), (1.0 - self.f_cl_590_0((((j_4_7715 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_7725, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7690 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_7700 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_7690 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7715 = j_4_7715 + 1;
                        }
                    }
                    y_6_7690 = y_6_7690 + 1;
                }
            }
            i_5_7709 = i_5_7709 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_7712 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_7718 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_7712) + (((v3_3801 - 0.5) * q_4_7718) * 0.4)));;
        lo_3_7733 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_7731 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_7733 = { let a_ = f_3796.rest_.get(); hi_3_7731 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_7733, hi_3_7731))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S27>, w_3831: f64, t_3832: f64) -> R<S27> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S38> = <R<S38>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_7734: f64 = f64::NAN;
        let mut p_2_7735: i64 = 0;
        let mut p_3_7736: f64 = f64::NAN;
        let mut p_4_7737: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7738: i64 = 0;
        let mut a_3_7739: f64 = f64::NAN;
        let mut u_2_7740: f64 = f64::NAN;
        let mut u_3_7741: f64 = f64::NAN;
        let mut u_4_7742: f64 = f64::NAN;
        let mut i_3_7744: i64 = 0;
        let mut k_3_7746: f64 = f64::NAN;
        let mut k_4_7747: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7734 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_7734 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7734) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_7734);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_7734);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_7734 < 0.004)) {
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
        if ((w_2_7734 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_7734 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_7738 = 0;;
            'l1: while (a_2_7738 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_7738 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_7735 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_7735 > 0) && ((p_2_7735 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_7735) - m_3838.ty_.r().geti(p_2_7735)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7738 = a_2_7738 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_7736 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_7736) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_7736) as f64)) + (((m_3838.by_.r().getif(p_3_7736) - m_3838.ty_.r().getif(p_3_7736)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_7739 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_7737 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_7737 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7744 = 0;;
            'l2: while (i_3_7744 < p_4_7737.len()) {
                'c2: {
                    u_2_7740 = (f_3830.ub_.get() - p_4_7737.at(i_3_7744)[0]);;
                    if (u_2_7740 < 0.0) {
                        break 'c2;
                    }
                    u_3_7741 = ((if (u_2_7740 < 0.07) { (u_2_7740 / 0.07) } else { m::exp(((-(u_2_7740 - 0.07)) * 4.2)) }) * p_4_7737.at(i_3_7744)[1]);;
                    if (u_3_7741 >= a_3_7739) {
                        a_3_7739 = u_3_7741;;
                        {  let t16 = ((if (((i_3_7744 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_7744) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_7744 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_7744 = i_3_7744 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_7742 = ((f_3830.ub_.get() - p_4_7737.at(1)[0]) - 0.03);;
                k_3_7746 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_7742 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_7742 < k_3_7746) { 1.0 } else { m::exp(((-(u_4_7742 - k_3_7746)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7747 = (self.f_cl_590_0(((w_2_7734 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_7739 < 0.02) { 1e-9 } else { (a_3_7739 * k_4_7747) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7747)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_PCOL_1049(&self, nm_5867: Sym, S_5868: &R<S8>, w3_5869: [f64; 3]) -> Arr<f64> {
        let mut i_5870: i64 = 0;
        let mut h_5871: i64 = 0;
        let mut r_5872: [f64; 3] = <[f64; 3]>::u();
        let mut c_5873: Arr<f64> = <Arr<f64>>::u();
        let mut s_5874: f64 = f64::NAN;
        let mut w_5875: f64 = f64::NAN;
        r_5872 = [1e-7, 1e-7, 1e-7];
        s_5874 = 1e-7;
        i_5870 = 0;;
        'l1: while (i_5870 < 12) {
            if (S_5868.W_.r().get(i_5870) > 0.02) {
                h_5871 = 0;;
                'l2: while (h_5871 < 3) {
                    'c2: {
                        w_5875 = (S_5868.W_.r().get(i_5870) * vg(&w3_5869, h_5871));;
                        if (w_5875 < 0.01) {
                            break 'c2;
                        }
                        c_5873 = self.f_C_1(&((self.g_pal_5746.dg(self.g_WXN_4055.get(i_5870))).dg(nm_5867)).get(h_5871));;
                        {  let t0 = r_5872[0]; let t1 = (t0 + (c_5873.get(0) * w_5875)); r_5872[0] = t1;  };
                        {  let t2 = r_5872[1]; let t3 = (t2 + (c_5873.get(1) * w_5875)); r_5872[1] = t3;  };
                        {  let t4 = r_5872[2]; let t5 = (t4 + (c_5873.get(2) * w_5875)); r_5872[2] = t5;  };
                        s_5874 = (s_5874 + w_5875);;
                    }
                    h_5871 = h_5871 + 1;
                }
            }
            i_5870 = i_5870 + 1;
        }
        return Arr::<f64>::of(vec![(r_5872[0] / s_5874), (r_5872[1] / s_5874), (r_5872[2] / s_5874)]);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S27>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_7764: f64 = f64::NAN;
        let mut u_4_7766: f64 = f64::NAN;
        let mut n_2_7768: i64 = 0;
        let mut n_3_7769: i64 = 0;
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
                n_2_7768 = 0;;
                'l3: while (n_2_7768 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_7768), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_7768) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_7768) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_7768) * hw_3877[2])));;
                    n_2_7768 = n_2_7768 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_7764 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_7764)) + (self.f_lum_601(&b_3886) * u_2_7764)));;
                    n_3_7769 = 0;;
                    'l4: while (n_3_7769 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_7769) * (1.0 - u_2_7764)) + (b_3886.get(n_3_7769) * u_2_7764)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_7769); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_7769))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_7769 = n_3_7769 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_7766 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_7766)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_7766)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_7766)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S27>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S38> = <R<S38>>::u();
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
        let mut q_2_7751: f64 = f64::NAN;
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
                    q_2_7751 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_7751) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_7751 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_7751 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_7751 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_7751) * a_3862) + (H_3849.getf((q_2_7751 + 1.0)) * b_3863)) + (H_3849.getf((q_2_7751 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_7751 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_7751) * a_3862) + (U_3850.getf((q_2_7751 + 1.0)) * b_3863)) + (U_3850.getf((q_2_7751 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_7751 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S27>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S27>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
        let mut m_3897: R<S38> = <R<S38>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S27>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S27>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
        let mut m_3919: R<S38> = <R<S38>>::u();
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
        let mut lean_2_7787: f64 = f64::NAN;
        let mut run_2_7788: i64 = 0;
        let mut x_3_7790: i64 = 0;
        let mut k_3_7792: i64 = 0;
        let mut k_4_7793: f64 = f64::NAN;
        let mut k_5_7794: i64 = 0;
        let mut k_6_7795: i64 = 0;
        let mut k_7_7796: i64 = 0;
        let mut y0_3_7798: f64 = f64::NAN;
        let mut g_3_7800: f64 = f64::NAN;
        let mut n_3_7802: f64 = f64::NAN;
        let mut y_3_7805: f64 = f64::NAN;
        let mut y_4_7806: i64 = 0;
        let mut v_3_7808: f64 = f64::NAN;
        let mut v_4_7809: f64 = f64::NAN;
        let mut xx_2_7810: f64 = f64::NAN;
        let mut d_2_7811: i64 = 0;
        let mut i_3_7813: i64 = 0;
        let mut bn_3_7815: i64 = 0;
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
        x_3_7790 = best_3939;;
        k_3_7792 = (x_3_7790 - X_3915);;
        y0_3_7798 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_7792) as f64));;
        g_3_7800 = self.f_gnd_603_0(&f_3914, x_3_7790);;
        f_3914.bx_.set((x_3_7790 as f64));;
        f_3914.by_.set(y0_3_7798);;
        n_3_7802 = (g_3_7800 - y0_3_7798);;
        lean_2_7787 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_7808 = 0.0;;
        run_2_7788 = 0;;
        xx_3941 = (x_3_7790 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_7805 = (y0_3_7798 - 3.0);;
        'l3: while (y_3_7805 < g_3_7800) {
            if ({ let o_ = run_2_7788; run_2_7788 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_7790 as f64))) > (3.0 + (n_3_7802 * 0.2))) { (if (xx_3941 > (x_3_7790 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_7793 = self.f_R_607(sd_3920, &r_3931);;
                v_3_7808 = (((d_3928 as f64) * (if (k_4_7793 < 0.3) { 0.2 } else { (if (k_4_7793 < 0.65) { 0.5 } else { (if (k_4_7793 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7787);;
                run_2_7788 = (if ((v_3_7808 * v_3_7808) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_7808), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_7794 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_7805, (if (y_3_7805 < y0_3_7798) { (0.35 + (0.2 * ((y_3_7805 - y0_3_7798) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_7794 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_7794 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_7794) {
                    self.f_put_606(bn_3932, y_3_7805, (if (y_3_7805 < y0_3_7798) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_7794 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_7805, v_3_7808]);
            y_3_7805 = y_3_7805 + 1.0;
        }
        bn_3_7815 = (if (n_3_7802 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_7813 = 0;;
        'l5: while (i_3_7813 < bn_3_7815) {
            'c5: {
                k_6_7795 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7813 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_7815 as f64))) * n_3_7802))));;
                if (k_6_7795 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_7795)[0];;
                by_3934 = S_3937.at(k_6_7795)[1];;
                d_2_7811 = (if ((i_3_7813 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_7811 = (-d_2_7811);;
                }
                len_3935 = m::min(((g_3_7800 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_7802)))) as f64));;
                v_4_7809 = ((d_2_7811 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_7810 = (bx_3933 + (d_2_7811 as f64));;
                y_4_7806 = 1;;
                'l6: while ((y_4_7806 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_7810)), (by_3934 + (y_4_7806 as f64)), (0.72 - ((0.5 * (y_4_7806 as f64)) / len_3935)), &f_3914);
                    k_7_7796 = i64f(m::round(xx_2_7810));;
                    xx_2_7810 = (xx_2_7810 + (v_4_7809 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_7810)) - k_7_7796)).abs() > 1) && ((y_4_7806 as f64) < len_3935)) {
                        self.f_put_606((k_7_7796 + d_2_7811), (by_3934 + (y_4_7806 as f64)), (0.66 - ((0.5 * (y_4_7806 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_7806 = y_4_7806 + 1;
                }
            }
            i_3_7813 = i_3_7813 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S27>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_6518: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_6518 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_6518; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_6518) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_6518 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_6518 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_6518 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_6518 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S27>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_7823: f64 = f64::NAN;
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
                    q_2_7823 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_7823)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_7823)), (hb_3965 + ((246.0 - hb_3965) * q_2_7823)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S27>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S38> = <R<S38>>::u();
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
        let mut E_4005: R<S39> = <R<S39>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7825: f64 = f64::NAN;
        let mut R_2_7826: f64 = f64::NAN;
        let mut x_3_7829: f64 = f64::NAN;
        let mut x_4_7830: f64 = f64::NAN;
        let mut v_3_7832: f64 = f64::NAN;
        let mut v_4_7833: f64 = f64::NAN;
        let mut v_5_7834: f64 = f64::NAN;
        let mut v_6_7835: f64 = f64::NAN;
        let mut v_7_7836: f64 = f64::NAN;
        let mut v_8_7837: f64 = f64::NAN;
        let mut y_3_7839: f64 = f64::NAN;
        let mut y_4_7840: f64 = f64::NAN;
        let mut E_2_7842: R<S39> = <R<S39>>::u();
        let mut q_2_7843: f64 = f64::NAN;
        let mut p_3_7845: f64 = f64::NAN;
        let mut j_3_7848: f64 = f64::NAN;
        let mut i_3_7852: f64 = f64::NAN;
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
            R_2_7826 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_7832 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_7826);;
                if (v_3_7832 > 0.0) {
                    v_3_7832 = (v_3_7832 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_7832) * v_3_7832)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_7839 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_7839 < h_3985) && ((y_3_7839 + Y_3987) < f_3974.y1_.get())) && ((y_3_7839 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_7839 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7829 = xa_4000;;
            'l4: while (x_3_7829 < xb_4001) {
                'c4: {
                    e_2_7825 = 0.0;;
                    if ((x_3_7829 < 0.0) || (x_3_7829 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_7829 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_7829 < 0.0) { (((y_3_7839 * L_4006) - 1.0) - x_3_7829) } else { (((y_3_7839 * M_4007) + x_3_7829) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_7825 = E_4005.m_.r().getf((if (x_3_7829 < 0.0) { (-1.0 - x_3_7829) } else { (x_3_7829 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_7839 * w_3984) + x_3_7829);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_7829 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_7829));;
                            } else {
                                if (x_3_7829 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_7829 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_7839 + Y_3987) * bw_3976) + x_3_7829) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_7833 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_7825 != 0.0) {
                        v_4_7833 = (v_4_7833 + ((E_4005.v_.r().getf(q_3997) - v_4_7833) * e_2_7825));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_7829 + 50.0)) * m_3982.gy_.r().getf(y_3_7839));;
                        v_4_7833 = (v_4_7833 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_7833))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_7834 = ((((i64f(m::floor(((v_4_7833 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_7834 > 7.99) && (F_4002 == 0.0)) {
                            v_5_7834 = 7.99;;
                        }
                        k_3996 = (v_5_7834 - ((i32f(v_5_7834) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_7834) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_7833) | i32i(0));;
                        v_4_7833 = (v_4_7833 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_7833 } else { (if (v_4_7833 > 0.68) { ((v_4_7833 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7835 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_7835 = (v_6_7835 + ((hz_4010.get(0) - v_6_7835) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_7835 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_7836 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_7836 = (v_7_7836 + ((hz_4010.get(1) - v_7_7836) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_7836 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_7837 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_7837 = (v_8_7837 + ((hz_4010.get(2) - v_8_7837) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_7837 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_7829 = x_3_7829 + 1.0;
            }
            y_3_7839 = y_3_7839 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_7840 = f_3974.y0_.get();;
            'l5: while (y_4_7840 < Y_3987) {
                x_4_7830 = f_3974.x0_.get();;
                'l6: while (x_4_7830 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_7845 = (x_4_7830 - (X_3986 as f64));;
                        if ((p_3_7845 < (-L_4006)) || (p_3_7845 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_7845 < 0.0) || (p_3_7845 >= w_3984)) {
                            E_2_7842 = m_3982.en_.r().get((if (p_3_7845 < 0.0) { 0 } else { 1 }));;
                            q_2_7843 = (if (p_3_7845 < 0.0) { (-1.0 - p_3_7845) } else { (p_3_7845 - w_3984) });;
                            if ((E_2_7842.k_.r().getf(q_2_7843) * m_3982.a_.r().get(E_2_7842.p_.r().getif(q_2_7843))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_7845) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7848 = (((y_4_7840 * bw_3976) + x_4_7830) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_7848 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_7852 = (((Y_3987 * bw_3976) + x_4_7830) * 3.0);;
                        buf_3975.setif(j_3_7848, buf_3975.getif(i_3_7852));;
                        buf_3975.setif((j_3_7848 + 1.0), buf_3975.getif((i_3_7852 + 1.0)));;
                        buf_3975.setif((j_3_7848 + 2.0), buf_3975.getif((i_3_7852 + 2.0)));;
                    }
                    x_4_7830 = x_4_7830 + 1.0;
                }
                y_4_7840 = y_4_7840 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_FRONT_1125(&self, S_6340: &R<S8>, M_6341: &R<S28>, w3_6342: [f64; 3], T_6343: f64, dt_6344: f64) {
        let l_g_SKYMASK_5807 = self.g_SKYMASK_5807.sl();
        let mut f_6345: R<S27> = <R<S27>>::u();
        let mut x_6346: i64 = 0;
        let mut y_6347: i64 = 0;
        let mut i_6348: i64 = 0;
        let mut j_6349: i64 = 0;
        let mut c_6350: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        f_6345 = { let t0 = S_6340.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S37 { id_: Cell::new(Sym(234)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(0.0), base_: Cell::new(22.0), ground_: Cell::new(31.0), light_: Cell::new(1.0), from_: Cell::new(1.0), levels_: Cell::new(6.0), haze_: Cell::new(0.0), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([20.0, 80.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(235)) })); S_6340.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_6345, self.f_smooth01_150(S_6340.Ld_.r().get(11), 0.0, 0.45), T_6343);
        {  let t2 = (if (S_6340.dfa_.get().is_nan()) { ((if tr(f_6345.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((S_6340.dfa_.get() + ((if tr(f_6345.on_.get()) { (-dt_6344) } else { dt_6344 }) / 1.5)), 0, 1) }); S_6340.dfa_.set(t2); };
        if !tr(f_6345.on_.get()) {
            return;
        }
        y_6347 = 0;; j_6349 = 0;;
        'l1: while (y_6347 < 40) {
            x_6346 = 0;; i_6348 = self.f_pI_615_0(0, y_6347);;
            'l2: while (x_6346 < 128) {
                l_g_SKYMASK_5807.seti(j_6349, (if ((self.g_B_4029.r().geti(i_6348) as f64) == M_6341.d[13].get()) { 1 } else { 0 }));;
                x_6346 = x_6346 + 1; i_6348 = i_6348 + 1; j_6349 = j_6349 + 1;
            }
            y_6347 = y_6347 + 1;
        }
        c_6350 = Arr::of([1.0, 2.0, 3.0, 4.0, 5.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_6351: f64 = b0_;         return self.f_PCOL_1049(self.st.cat(Sym(239), self.st.num(n_6351)), &S_6340, w3_6342);
 });;
        self.f_draw_610(&f_6345, &self.g_fb_5, 128.0, 64.0, w3_6342, &Arr::<Arr<f64>>::of(vec![self.f_PCOL_1049(Sym(158), &S_6340, w3_6342)]), &c_6350, &self.g_SKYMASK_5807);
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_6670: f64 = f64::NAN;
        n_2_6670 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6670 - (i64f(m::floor(n_2_6670)) as f64));
    }

    fn f_pm_625_2(&self, x_4203: f64, y_4204: i64, m_4205: f64, col_4206: &Arr<f64>, a_4207: f64) {
        let mut x_2_7878: i64 = 0;
        let mut y_2_7879: i64 = 0;
        x_2_7878 = i64f(m::floor(x_4203));;
        y_2_7879 = y_4204;;
        if (((((x_2_7878 >= 0) && (y_2_7879 >= 0)) && (x_2_7878 < 128)) && (y_2_7879 < 64)) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7878, y_2_7879)) as f64) == m_4205)) {
            self.f_px_20_0(x_2_7878, y_2_7879, &col_4206, a_4207);
        }
    }

    fn f_LAKE_1120(&self, S_6276: &R<S8>, M_6277: &R<S28>, w3_6278: [f64; 3], Q_6279: &Arr<f64>, dk_6280: f64) {
        let mut T_6281: f64 = f64::NAN;
        let mut x_6282: i64 = 0;
        let mut y_6283: i64 = 0;
        let mut i_6284: f64 = f64::NAN;
        let mut a_6285: f64 = f64::NAN;
        let mut v_6286: f64 = f64::NAN;
        let mut G_6287: Arr<f64> = <Arr<f64>>::u();
        let mut c_6288: Arr<f64> = <Arr<f64>>::u();
        let mut ice_6289: f64 = f64::NAN;
        let mut wv_6290: f64 = f64::NAN;
        let mut sp_6291: f64 = f64::NAN;
        let mut mv_6292: f64 = f64::NAN;
        let mut y_2_8859: i64 = 0;
        let mut x_3_8861: i64 = 0;
        let mut v_3_8863: f64 = f64::NAN;
        let mut v_4_8864: f64 = f64::NAN;
        let mut a_3_8866: f64 = f64::NAN;
        let mut i_3_8868: i64 = 0;
        T_6281 = S_6276.T_.get();
        G_6287 = S_6276.G_.get();
        c_6288 = self.f_C_1(&(if (w3_6278[1] > 0.5) { Arr::of(vec![255.0, 232.0, 176.0]) } else { (if (dk_6280 > 0.5) { Arr::of(vec![196.0, 220.0, 255.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }) }));
        ice_6289 = G_6287.get(3);
        wv_6290 = (((0.3 + (0.35 * S_6276.wd_.get())) + (0.25 * G_6287.get(4))) * (1.0 - (ice_6289 * 0.85)));
        sp_6291 = (w3_6278[1] * ((((Q_6279.get(0) + Q_6279.get(6)) + Q_6279.get(5)) + (Q_6279.get(9) * 0.8)) + (Q_6279.get(3) * 0.7)));
        mv_6292 = (w3_6278[2] * ((Q_6279.get(0) + Q_6279.get(6)) + Q_6279.get(5)));
        y_6283 = 48;;
        'l1: while (y_6283 < 56) {
            x_6282 = 0;;
            'l2: while (x_6282 < 62) {
                'c2: {
                    if ((self.g_B_4029.r().geti(self.f_pI_615_0(x_6282, y_6283)) as f64) != M_6277.d[14].get()) {
                        break 'c2;
                    }
                    v_6286 = (m::sin(((((x_6282 as f64) * 0.42) + ((y_6283 as f64) * 2.3)) + ((T_6281 * (0.7 + S_6276.wd_.get())) * ((if ((y_6283 % 2) != 0) { 1 } else { (-1) }) as f64)))) + m::sin(((((x_6282 as f64) * 0.17) - ((y_6283 as f64) * 1.1)) + (T_6281 * 0.4))));;
                    a_6285 = (if (v_6286 > 1.05) { wv_6290 } else { 0.0 });;
                    i_6284 = ((((x_6282 - 13).abs() as f64) - 1.5) - (((y_6283 - 48) as f64) * 0.7));;
                    if ((sp_6291 > 0.02) && (i_6284 < 1.5)) {
                        a_6285 = m::max(a_6285, ((sp_6291 * (if (i_6284 < 0.0) { 0.95 } else { 0.5 })) * (if (v_6286 > (-0.5)) { 1.0 } else { 0.35 })));;
                    }
                    if ((mv_6292 > 0.02) && (v_6286 > 0.6)) {
                        a_6285 = m::max(a_6285, (mv_6292 * 0.55));;
                    }
                    if ((ice_6289 > 0.1) && ((m::sin((((x_6282 as f64) * 0.23) + ((y_6283 as f64) * 1.9))) + m::sin((((x_6282 as f64) * 0.11) - ((y_6283 as f64) * 0.8)))) > 0.7)) {
                        a_6285 = m::max(a_6285, (ice_6289 * 0.5));;
                    }
                    if (a_6285 > 0.02) {
                        self.f_blend_1050((((y_6283 * 128) + x_6282) * 3), &c_6288, a_6285);
                    }
                }
                x_6282 = x_6282 + 1;
            }
            y_6283 = y_6283 + 1;
        }
        a_3_8866 = (((S_6276.P_.r().get(2) * 0.5) + S_6276.P_.r().get(8)) + (S_6276.P_.r().get(10) * 0.4));;
        if ((a_3_8866 > 0.05) && !false) {
            i_3_8868 = 0;;
            'l3: while ((i_3_8868 as f64) < (9.0 * a_3_8866)) {
                v_3_8863 = (((T_6281 * 1.4) + self.f_hsh_84_1(((i_3_8868 as f64) * 5.3))) % 1.0);;
                x_3_8861 = (2 + i64f(m::floor((self.f_hsh_84_1((((i_3_8868 as f64) * 2.7) + (i64f(m::floor(((T_6281 * 1.4) + self.f_hsh_84_1(((i_3_8868 as f64) * 5.3))))) as f64))) * 56.0))));;
                y_2_8859 = (49 + (i_3_8868 % 5));;
                v_4_8864 = (1.0 + (v_3_8863 * 2.0));;
                self.f_pm_625_2(((x_3_8861 as f64) - v_4_8864), y_2_8859, M_6277.d[14].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
                self.f_pm_625_2(((x_3_8861 as f64) + v_4_8864), y_2_8859, M_6277.d[14].get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
                i_3_8868 = i_3_8868 + 1;
            }
        }
    }

    fn f_pd2_648_0(&self, x_4446: i64, y_4447: i64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = x_4446;;
        y_2_7990 = y_4447;;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_PLUME_1121(&self, T_6293: f64, x0_6294: f64, y0_6295: f64, y1_6296: f64, w0_6297: f64, w1_6298: f64, a_6299: f64, bend_6300: f64, c_6301: [f64; 3], sd_6302: i64, dl_6303: f64, c2_6304: [f64; 3]) {
        let mut y_6305: i64 = 0;
        let mut u_6306: f64 = f64::NAN;
        let mut cx_6307: f64 = f64::NAN;
        let mut l_6308: f64 = f64::NAN;
        let mut r_6309: f64 = f64::NAN;
        let mut x_6310: i64 = 0;
        let mut q_6311: f64 = f64::NAN;
        let mut n_6312: f64 = f64::NAN;
        let mut f_6313: f64 = f64::NAN;
        let mut q_2_8871: f64 = f64::NAN;
        n_6312 = (y0_6295 - y1_6296);
        if ((a_6299 < 0.02) || (n_6312 < 3.0)) {
            return;
        }
        y_6305 = i64f(m::floor(y0_6295));;
        'l1: while (((y_6305 as f64) > y1_6296) && (y_6305 > (-1))) {
            u_6306 = ((y0_6295 - (y_6305 as f64)) / n_6312);;
            cx_6307 = ((x0_6294 + (m::sin((((u_6306 * 5.2) - (T_6293 * 0.75)) + (sd_6302 as f64))) * (0.3 + (u_6306 * 2.6)))) + (bend_6300 * m::pow(u_6306, 1.4)));;
            q_6311 = ((w0_6297 + ((w1_6298 - w0_6297) * u_6306)) + ((m::abs(bend_6300) / n_6312) * 0.5));;
            f_6313 = (((y_6305 as f64) * 0.42) + (T_6293 * 2.6));;
            l_6308 = (cx_6307 - (q_6311 * (1.0 + (0.28 * self.f_torn_737_0((f_6313 + ((sd_6302 * 7) as f64)))))));;
            r_6309 = (cx_6307 + (q_6311 * (1.0 + (0.28 * self.f_torn_737_0((((f_6313 * 1.1) + 50.0) + ((sd_6302 * 5) as f64)))))));;
            q_2_8871 = (((a_6299 * m::pow((1.0 - u_6306), 0.5)) * (0.8 + (0.2 * m::sin((((u_6306 * 11.0) - (T_6293 * 1.7)) + (sd_6302 as f64)))))) * m::min(1.0, ((u_6306 * 5.0) + 0.4)));;
            if ((x0_6294 < 64.0) && (y_6305 < 18)) {
                q_2_8871 = (q_2_8871 * 0.75);;
            }
            x_6310 = i64f(m::round(l_6308));;
            'l2: while (x_6310 <= i64f(m::round(r_6309))) {
                self.f_pd2_648_0(x_6310, y_6305, dl_6303, (if (c2_6304.some() && ((x_6310 as f64) > (cx_6307 + 0.3))) { c2_6304 } else { c_6301 }), (if (((x_6310 as f64) < (l_6308 + 1.0)) || ((x_6310 as f64) > (r_6309 - 1.0))) { (q_2_8871 * 0.55) } else { q_2_8871 }));
                x_6310 = x_6310 + 1;
            }
            y_6305 = y_6305 - 1;
        }
    }

    fn f_L_BEAM_1111(&self, c_6207: &Arr<f64>, u_6208: f64, T_6209: f64) {
        let mut x_6210: i64 = 0;
        let mut y_6211: i64 = 0;
        let mut d_6212: f64 = f64::NAN;
        let mut q_6213: f64 = f64::NAN;
        let mut j_6214: f64 = f64::NAN;
        let mut q_2_8817: f64 = f64::NAN;
        y_6211 = 0;;
        'l1: while (y_6211 < 58) {
            x_6210 = 0;;
            'l2: while (x_6210 < 128) {
                'c2: {
                    d_6212 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6210, y_6211)));;
                    if ((d_6212 > 3.2) || (d_6212 == 0.4)) {
                        break 'c2;
                    }
                    q_6213 = ((m::atan2(((34 - y_6211) as f64), ((x_6210 - 13) as f64)) * 5.2) + (T_6209 * 0.16));;
                    q_2_8817 = self.f_smooth01_150(m::sin(q_6213), 0.1, 0.8);;
                    if (q_2_8817 <= 0.0) {
                        break 'c2;
                    }
                    j_6214 = m::sqrt(((((x_6210 - 13) * (x_6210 - 13)) + ((y_6211 - 34) * (y_6211 - 34))) as f64));;
                    self.f_blend_1050((((y_6211 * 128) + x_6210) * 3), &c_6207, ((((u_6208 * q_2_8817) * 0.42) * self.f_clamp_2_0((j_6214 / 14.0), 0, 1)) * self.f_clamp_2_0((1.25 - (j_6214 / 110.0)), 0, 1)));
                }
                x_6210 = x_6210 + 1;
            }
            y_6211 = y_6211 + 1;
        }
    }

    fn f_SUNV_1048(&self, S_5864: &R<S8>, x_5865: i64, y_5866: i64) -> f64 {
        return self.f_smooth01_150(m::sin((((((x_5865 as f64) - (((y_5866 - 40) as f64) * 0.5)) - (S_5864.T_.get() * 7.0)) * 6.283185307179586) / 104.0)), (-0.35), 0.25);
    }

    fn f_L_SUN_1112(&self, S_6215: &R<S8>, a_6216: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6217: i64 = 0;
        let mut y_6218: i64 = 0;
        let mut o_6219: i64 = 0;
        let mut d_6220: f64 = f64::NAN;
        let mut q_6221: f64 = f64::NAN;
        y_6218 = 18;;
        'l1: while (y_6218 < 64) {
            x_6217 = 0;; o_6219 = ((y_6218 * 128) * 3);;
            'l2: while (x_6217 < 128) {
                'c2: {
                    d_6220 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6217, y_6218)));;
                    if ((d_6220 < 0.95) || ((d_6220 > 5.58) && (d_6220 < 5.63))) {
                        break 'c2;
                    }
                    q_6221 = (1.0 - (a_6216 * (1.0 - self.f_SUNV_1048(&S_6215, x_6217, y_6218))));;
                    { let t0 = o_6219; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * q_6221); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6219 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * q_6221); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6219 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * ((q_6221 * 0.6) + 0.4)); l_g_fb_5.set(t6, t8);  };
                }
                x_6217 = x_6217 + 1; o_6219 = (o_6219 + 3);;
            }
            y_6218 = y_6218 + 1;
        }
    }

    fn f_pI_615_1(&self, x_4139: f64, y_4140: f64) -> f64 {
        return (((y_4140 * 136.0) + x_4139) + 548.0);
    }

    fn f_L_VEIL_1119(&self, M_6267: &R<S28>, v_6268: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6269: i64 = 0;
        let mut y_6270: i64 = 0;
        let mut l_6271: i64 = 0;
        let mut r_6272: i64 = 0;
        let mut o_6273: i64 = 0;
        let mut i_6274: i64 = 0;
        let mut q_6275: i64 = 0;
        y_6270 = 0;;
        'l1: while (y_6270 < 26) {
            l_6271 = (((y_6270.min(14) * 128) + 63) * 3);;
            r_6272 = (l_6271 + 90);;
            x_6269 = 65;;
            'l2: while (x_6269 < 92) {
                'c2: {
                    q_6275 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6269, y_6270));;
                    if ((((q_6275 as f64) != M_6267.d[16].get()) && ((q_6275 as f64) != M_6267.d[17].get())) && ((q_6275 as f64) != M_6267.d[13].get())) {
                        break 'c2;
                    }
                    o_6273 = (((y_6270 * 128) + x_6269) * 3);;
                    i_6274 = 0;;
                    'l3: while (i_6274 < 3) {
                        { let t0 = (o_6273 + i_6274); let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((((l_g_fb_5.geti((l_6271 + i_6274)) as f64) + ((((l_g_fb_5.geti((r_6272 + i_6274)) - l_g_fb_5.geti((l_6271 + i_6274))) * (x_6269 - 63)) as f64) / 30.0)) - (l_g_fb_5.geti((o_6273 + i_6274)) as f64)) * v_6268)); l_g_fb_5.set(t0, t2);  };
                        i_6274 = i_6274 + 1;
                    }
                }
                x_6269 = x_6269 + 1;
            }
            y_6270 = y_6270 + 1;
        }
    }

    fn f_L_FOG_1113(&self, c_6222: &Arr<f64>, Q7_6223: f64, T_6224: f64) {
        let l_g_SINT_5753 = self.g_SINT_5753.sl();
        let mut x_6225: i64 = 0;
        let mut y_6226: i64 = 0;
        let mut o_6227: i64 = 0;
        let mut q_6228: i64 = 0;
        let mut d_6229: f64 = f64::NAN;
        let mut j_6230: f64 = f64::NAN;
        let mut a_6231: f64 = f64::NAN;
        y_6226 = 0;;
        'l1: while (y_6226 < 64) {
            x_6225 = 0;; o_6227 = ((y_6226 * 128) * 3);;
            'l2: while (x_6225 < 128) {
                'c2: {
                    q_6228 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6225, y_6226));;
                    d_6229 = self.g_DD_4030.r().get(q_6228);;
                    if ((d_6229 < 0.5) || (d_6229 > 5.55)) {
                        break 'c2;
                    }
                    j_6230 = ((3.0 * l_g_SINT_5753.get((i32i(i64f(m::floor((((x_6225 * 2) as f64) + (T_6224 * 5.0))))) & i32i(255)))) + (2.0 * l_g_SINT_5753.get((i32i(i64f(m::floor((((x_6225 * 5) as f64) - (T_6224 * 8.0))))) & i32i(255)))));;
                    a_6231 = (if (d_6229 < 1.4) { 0.62 } else { (if (d_6229 < 2.4) { 0.56 } else { (if (d_6229 < 3.45) { 0.5 } else { (if (d_6229 < 4.2) { 0.4 } else { (if (d_6229 < 4.45) { (0.36 + (if (y_6226 > 46) { 0.12 } else { 0.0 })) } else { (if (d_6229 < 4.7) { (0.2 + (0.24 * m::exp((-(m::sq(((((y_6226 as f64) + j_6230) - 54.0) / 5.0))))))) } else { 0.07 }) }) }) }) }) });;
                    self.f_blend_1050(o_6227, &c_6222, (a_6231 * Q7_6223));
                }
                x_6225 = x_6225 + 1; o_6227 = (o_6227 + 3);;
            }
            y_6226 = y_6226 + 1;
        }
    }

    fn f_L_FAR_1116(&self, fx_6253: f64, fy_6254: i64, col_6255: &Arr<f64>, q_6256: f64) {
        let mut x_6257: i64 = 0;
        let mut y_6258: i64 = 0;
        let mut o_6259: i64 = 0;
        let mut d_6260: f64 = f64::NAN;
        let mut u_6261: f64 = f64::NAN;
        y_6258 = 4;;
        'l1: while (y_6258 < 48) {
            x_6257 = 0;; o_6259 = ((y_6258 * 128) * 3);;
            'l2: while (x_6257 < 128) {
                'c2: {
                    d_6260 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6257, y_6258)));;
                    if ((d_6260 > 0.9) || ((d_6260 > 0.57) && (d_6260 < 0.59))) {
                        break 'c2;
                    }
                    u_6261 = (1.0 - (m::sqrt((((((x_6257 as f64) - fx_6253) * ((x_6257 as f64) - fx_6253)) * 0.6) + ((((y_6258 - fy_6254) * (y_6258 - fy_6254)) as f64) * 1.6))) / 36.0));;
                    if (u_6261 > 0.0) {
                        self.f_blend_1050(o_6259, &col_6255, (u_6261 * q_6256));
                    }
                }
                x_6257 = x_6257 + 1; o_6259 = (o_6259 + 3);;
            }
            y_6258 = y_6258 + 1;
        }
    }

    fn f_PUL_1123(&self, t_6325: f64) -> f64 {
        return m::max(((0.55 * self.f_smooth01_150(t_6325, 0.0, 0.3)) * (1.0 - self.f_smooth01_150(t_6325, 0.4, 0.8))), (self.f_smooth01_150(t_6325, 0.7, 1.1) * (1.0 - self.f_smooth01_150(t_6325, 1.2, 2.5))));
    }

    fn f_FLASH_1124(&self, S_6326: &R<S8>, M_6327: &R<S28>, dt_6328: f64, Q_6329: &Arr<f64>, w1_6330: f64) {
        let mut a_6331: f64 = f64::NAN;
        let mut q_6332: f64 = f64::NAN;
        let mut c_6333: Arr<f64> = <Arr<f64>>::u();
        let mut f_6334: [f64; 4] = <[f64; 4]>::u();
        let mut t_6335: f64 = f64::NAN;
        let mut q_2_8882: f64 = f64::NAN;
        let mut c_3_8884: Arr<f64> = <Arr<f64>>::u();
        a_6331 = (Q_6329.get(11) + (0.4 * Q_6329.get(4)));
        if (a_6331 < 0.05) {
            S_6326.lf_.set(1e-7);;
            S_6326.lfi_.set(0.0);;
            S_6326.lft_.set(2.2);;
            return;
        }
        if (S_6326.lf_.get() > 0.001) {
            {  let t0 = S_6326.lf_.get(); let t1 = (t0 + dt_6328); S_6326.lf_.set(t1);  };
            if (S_6326.lf_.get() > 3.0) {
                S_6326.lf_.set(1e-7);;
                S_6326.lfi_.set(((S_6326.lfi_.get() + 1.0) % 6.0));;
                S_6326.lft_.set((self.g_FLA_5804.atf(S_6326.lfi_.get())[2] + 1.0));;
            }
        } else {
            {  let t2 = S_6326.lft_.get(); let t3 = (t2 - dt_6328); S_6326.lft_.set(t3);  };
            if (S_6326.lft_.get() < 0.0) {
                S_6326.lf_.set(0.002);;
            }
        }
        if tr(S_6326.sfr_.r().on_.get()) {
            q_6332 = (S_6326.sfr_.r().flash_.get() * a_6331);;
            if (q_6332 > 0.02) {
                c_6333 = self.f_C_1(&(if (w1_6330 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 242.0, 255.0]) }));;
                self.f_L_FAR_1116(S_6326.sfr_.r().fx_.get(), 30, &c_6333, (q_6332 * 0.6));
                self.f_L_RIM_1109(&c_6333, (0.85 * a_6331), S_6326.sfr_.r().flash_.get(), S_6326.sfr_.r().flash_.get(), S_6326.sfr_.r().flash_.get());
            }
            return;
        }
        if (S_6326.lf_.get() < 0.001) {
            return;
        }
        t_6335 = S_6326.lf_.get();;
        q_2_8882 = (self.f_PUL_1123(t_6335) * a_6331);;
        f_6334 = self.g_FLA_5804.getf(S_6326.lfi_.get());;
        c_3_8884 = self.f_C_1(&(if (w1_6330 > 0.5) { Arr::of(vec![255.0, 240.0, 200.0]) } else { Arr::of(vec![248.0, 242.0, 255.0]) }));;
        if (q_2_8882 > 0.02) {
            self.f_L_FAR_1116(f_6334[0], 30, &c_3_8884, (q_2_8882 * 0.6));
        }
        self.f_L_RIM_1109(&c_3_8884, (0.85 * a_6331), self.f_PUL_1123(t_6335), self.f_PUL_1123((t_6335 - 0.16)), self.f_PUL_1123((t_6335 - 0.34)));
    }

    fn f_ap_1043_1(&self, v_5843: f64, t_5844: i64, d_5845: f64) -> f64 {
        return (if (v_5843 < (t_5844 as f64)) { m::min((t_5844 as f64), (v_5843 + d_5845)) } else { m::max((t_5844 as f64), (v_5843 - d_5845)) });
    }

    fn f_L_BOW_1117(&self, v_6262: f64) {
        let mut x_6263: i64 = 0;
        let mut y_6264: i64 = 0;
        let mut u_6265: f64 = f64::NAN;
        y_6264 = 6;;
        'l1: while (y_6264 < 50) {
            x_6263 = 0;;
            'l2: while (x_6263 < 80) {
                u_6265 = (m::sqrt(((((x_6263 - 34) * (x_6263 - 34)) + ((y_6264 - 60) * (y_6264 - 60))) as f64)) - 36.0);;
                if ((u_6265 >= 0.0) && (u_6265 < 12.0)) {
                    self.f_pd2_648_0(x_6263, y_6264, 1.9, self.g_RBC_5799.get(i64f(m::floor((u_6265 / 2.0)))), ((v_6262 * 0.46) * (if ((x_6263 < 62) && (y_6264 < 18)) { 0.6 } else { 1.0 })));
                }
                x_6263 = x_6263 + 1;
            }
            y_6264 = y_6264 + 1;
        }
    }

    fn f_L_CAST_1115(&self, u_6245: f64, n_6246: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6247: i64 = 0;
        let mut j_6248: i64 = 0;
        let mut x_6249: i64 = 0;
        let mut y_6250: i64 = 0;
        let mut o_6251: i64 = 0;
        let mut a_6252: f64 = f64::NAN;
        let mut x_2_8842: i64 = 0;
        let mut o_3_8846: i64 = 0;
        i_6247 = 0;;
        'l1: while (i_6247 < 17) {
            a_6252 = (u_6245 * (1.0 - ((i_6247 as f64) / 17.0)));;
            j_6248 = 0;;
            'l2: while ((j_6248 as f64) < (3.0 - ((i_6247 as f64) / 6.0))) {
                x_6249 = (24 - i_6247);;
                y_6250 = ((58 + j_6248) + i64f(m::round((((i_6247 as f64) * 0.1) + n_6246))));;
                if (((x_6249 > 14) && (y_6250 < 64)) && (self.g_GRM_5786.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_6249, y_6250))) != 0)) {
                    o_6251 = (((y_6250 * 128) + x_6249) * 3);;
                    { let t0 = o_6251; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * (1.0 - a_6252)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (o_6251 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 - a_6252)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (o_6251 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (a_6252 * 0.6))); l_g_fb_5.set(t6, t8);  };
                }
                x_2_8842 = (79 + i_6247);;
                if ((y_6250 < 64) && (self.g_GRM_5786.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_8842, y_6250))) != 0)) {
                    o_3_8846 = (((y_6250 * 128) + x_2_8842) * 3);;
                    { let t9 = o_3_8846; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) * (1.0 - a_6252)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (o_3_8846 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) * (1.0 - a_6252)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (o_3_8846 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) * (1.0 - (a_6252 * 0.6))); l_g_fb_5.set(t15, t17);  };
                }
                j_6248 = j_6248 + 1;
            }
            i_6247 = i_6247 + 1;
        }
    }

    fn f_L_FIRE_1114(&self, u_6232: f64, R_6233: f64, W0_6234: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6235: i64 = 0;
        let mut y_6236: i64 = 0;
        let mut o_6237: i64 = 0;
        let mut q_6238: i64 = 0;
        let mut d_6239: f64 = f64::NAN;
        let mut i_6240: i64 = 0;
        let mut j_6241: f64 = f64::NAN;
        let mut a_6242: f64 = f64::NAN;
        let mut p_6243: i64 = 0;
        let mut e_6244: f64 = f64::NAN;
        let mut q_2_8832: f64 = f64::NAN;
        y_6236 = 0.max((48 - i64f(m::round((R_6233 * 0.85)))));;
        'l1: while (y_6236 < 64) {
            x_6235 = 0.max((57 - i64f(m::round(R_6233))));;
            'l2: while (((x_6235 as f64) < (57.0 + R_6233)) && (x_6235 < 128)) {
                'c2: {
                    p_6243 = self.f_pI_615_0(x_6235, y_6236);;
                    q_6238 = self.g_B_4029.r().geti(p_6243);;
                    d_6239 = self.g_DD_4030.r().get(q_6238);;
                    if ((d_6239 < 0.95) || ((d_6239 > 5.58) && (d_6239 < 5.63))) {
                        break 'c2;
                    }
                    i_6240 = (x_6235 - 57);;
                    j_6241 = (((y_6236 - 49) as f64) * 1.15);;
                    a_6242 = (1.0 - (m::sqrt((((i_6240 * i_6240) as f64) + (j_6241 * j_6241))) / R_6233));;
                    if (a_6242 <= 0.0) {
                        break 'c2;
                    }
                    e_6244 = (if ((d_6239 > 4.3) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti((p_6243 + (if (i_6240 > 0) { (-1) } else { 1 })))) < (d_6239 - 0.05))) { 1.7 } else { 1.0 });;
                    if (d_6239 < 4.3) {
                        a_6242 = (a_6242 * (((a_6242 * u_6232) * W0_6234) * (if (d_6239 < 1.9) { 0.25 } else { (if (d_6239 < 3.05) { 0.45 } else { 0.75 }) })));;
                        q_2_8832 = 1.1;;
                    } else {
                        a_6242 = ((((a_6242 * (0.35 + (0.65 * a_6242))) * u_6232) * (if (d_6239 < 4.7) { 0.8 } else { 0.95 })) * e_6244);;
                        q_2_8832 = (if (d_6239 < 4.7) { 1.3 } else { 0.7 });;
                    }
                    o_6237 = (((y_6236 * 128) + x_6235) * 3);;
                    l_g_fb_5.set(o_6237, m::min(255.0, (((l_g_fb_5.geti(o_6237) as f64) * (1.0 + (q_2_8832 * a_6242))) + ((44.0 * a_6242) * e_6244))));;
                    l_g_fb_5.set((o_6237 + 1), m::min(255.0, (((l_g_fb_5.geti((o_6237 + 1)) as f64) * (1.0 + ((q_2_8832 * 0.68) * a_6242))) + ((20.0 * a_6242) * e_6244))));;
                    l_g_fb_5.set((o_6237 + 2), m::min(255.0, (((l_g_fb_5.geti((o_6237 + 2)) as f64) * (1.0 + ((q_2_8832 * 0.26) * a_6242))) + (4.0 * a_6242))));;
                }
                x_6235 = x_6235 + 1;
            }
            y_6236 = y_6236 + 1;
        }
    }

    fn f_COALS_1122(&self, S_6314: &R<S8>, M_6315: &R<S28>, T_6316: f64) {
        let mut x_6317: i64 = 0;
        let mut y_6318: i64 = 0;
        let mut v_6319: i64 = 0;
        let mut h_6320: f64 = f64::NAN;
        let mut c0_6321: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6322: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6323: Arr<f64> = <Arr<f64>>::u();
        let mut o_6324: i64 = 0;
        let mut v_2_8878: f64 = f64::NAN;
        let mut v_3_8879: R<S41> = <R<S41>>::u();
        h_6320 = m::min(1.0, (0.55 + S_6314.fi_.get()));
        c0_6321 = self.f_C_1(&Arr::of(vec![140.0, 44.0, 64.0]));
        c1_6322 = self.f_C_1(&Arr::of(vec![255.0, 100.0, 40.0]));
        c2_6323 = self.f_C_1(&Arr::of(vec![255.0, 212.0, 104.0]));
        y_6318 = 54;;
        'l1: while (y_6318 < 58) {
            x_6317 = 49;;
            'l2: while (x_6317 < 66) {
                'c2: {
                    v_6319 = self.g_B_4029.r().geti(self.f_pI_615_0(x_6317, y_6318));;
                    if (((v_6319 as f64) != M_6315.d[18].get()) && (((v_6319 as f64) != M_6315.d[19].get()) || ((((x_6317 * 5) + (y_6318 * 3)) % 7) > 2))) {
                        break 'c2;
                    }
                    v_2_8878 = self.f_clamp_2_0(((h_6320 * ((0.55 + (0.3 * m::sin(((((x_6317 as f64) * 1.3) + ((y_6318 as f64) * 2.1)) + (T_6316 * 0.8))))) + (0.3 * m::sin((((((x_6317 as f64) * 0.7) - (y_6318 as f64)) - (T_6316 * 1.1)) + 2.0))))) + (0.4 * S_6314.flr_.get())), 0, 1);;
                    v_3_8879 = (if (v_2_8878 < 0.5) { R::new(S41 { _0_: JC::new(c0_6321.clone()), _1_: JC::new(c1_6322.clone()), _2_: Cell::new((v_2_8878 * 2.0)) }) } else { R::new(S41 { _0_: JC::new(c1_6322.clone()), _1_: JC::new(c2_6323.clone()), _2_: Cell::new(((v_2_8878 * 2.0) - 1.0)) }) });;
                    x_6317 = x_6317;;
                    o_6324 = (((y_6318 * 128) + x_6317) * 3);
                    self.f_blend_1050(o_6324, &v_3_8879._0_.get(), 1.0);
                    self.f_blend_1050(o_6324, &v_3_8879._1_.get(), v_3_8879._2_.get());
                }
                x_6317 = x_6317 + 1;
            }
            y_6318 = y_6318 + 1;
        }
    }

    fn f_FIRELIGHT_1128(&self, k_6375: &R<S12>, S_6376: &R<S8>, M_6377: &R<S28>, w3_6378: [f64; 3], Q_6379: &Arr<f64>) {
        let mut T_6380: f64 = f64::NAN;
        let mut n_6381: f64 = f64::NAN;
        let mut F_6382: f64 = f64::NAN;
        let mut dk_6383: f64 = f64::NAN;
        let mut u_6384: f64 = f64::NAN;
        let mut R_6385: f64 = f64::NAN;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut c_6388: Arr<f64> = <Arr<f64>>::u();
        let mut o_6389: f64 = f64::NAN;
        let mut d_6390: f64 = f64::NAN;
        let mut a_6391: f64 = f64::NAN;
        let mut a_2_8919: f64 = f64::NAN;
        let mut y_3_8922: i64 = 0;
        let mut x_3_8924: i64 = 0;
        T_6380 = S_6376.T_.get();
        n_6381 = (((1.0 + (0.07 * m::sin((T_6380 * 1.9)))) + (0.05 * m::sin(((T_6380 * 4.3) + 1.0)))) + (0.4 * S_6376.flr_.get()));
        F_6382 = S_6376.fi_.get();
        dk_6383 = (1.0 - w3_6378[0]);
        u_6384 = ((((0.12 + m::min(1.05, F_6382)) * n_6381) * (((0.2 * w3_6378[0]) + (0.86 * w3_6378[1])) + (1.1 * w3_6378[2]))) * (1.0 - (0.3 * Q_6379.get(3))));
        R_6385 = ((34.0 + (26.0 * m::min(1.1, F_6382))) + (8.0 * S_6376.flr_.get()));
        if ((dk_6383 > 0.2) && (F_6382 > 0.2)) {
            self.f_L_CAST_1115(((0.3 * dk_6383) * m::min(1.0, F_6382)), (0.5 + (0.5 * m::sin((T_6380 * 1.9)))));
        }
        self.f_L_FIRE_1114(u_6384, R_6385, (1.0 - Q_6379.get(7)));
        self.f_warm_652((57.0 + (S_6376.wd_.get() * 6.0)), 46.0, i64f(m::round((13.0 + (13.0 * m::min(1.1, F_6382))))), (0.26 * u_6384), &Arr::of(vec![255.0, 122.0, 44.0]));
        self.f_COALS_1122(&S_6376, &M_6377, T_6380);
        a_6391 = ((Q_6379.get(7) * n_6381) * ((0.35 * w3_6378[0]) + (0.5 * dk_6383)));;
        if (a_6391 > 0.02) {
            c_6388 = self.f_C_1(&(if (w3_6378[0] > 0.5) { Arr::of(vec![255.0, 212.0, 156.0]) } else { Arr::of(vec![255.0, 180.0, 104.0]) }));;
            y_6387 = 12;;
            'l1: while (y_6387 < 62) {
                x_6386 = 26;;
                'l2: while (x_6386 < 89) {
                    'c2: {
                        d_6390 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6386, y_6387)));;
                        if (d_6390 > 4.85) {
                            break 'c2;
                        }
                        o_6389 = (1.0 - (m::sqrt(((((x_6386 - 57) * (x_6386 - 57)) + ((y_6387 - 43) * (y_6387 - 43))) as f64)) / 31.0));;
                        if (o_6389 > 0.0) {
                            self.f_blend_1050((((y_6387 * 128) + x_6386) * 3), &c_6388, (a_6391 * m::min(0.9, (if (o_6389 < 0.3) { (o_6389 * 1.3) } else { (0.2 + (o_6389 * 0.8)) }))));
                        }
                    }
                    x_6386 = x_6386 + 1;
                }
                y_6387 = y_6387 + 1;
            }
        }
        a_2_8919 = (0.3 + (0.7 * dk_6383));;
        if (S_6376.lm_.get() > 0.05) {
            self.f_warm_652(S_6376.lx_.get(), 38.0, 17, ((0.24 * S_6376.lm_.get()) * a_2_8919), &Arr::of(vec![255.0, 160.0, 64.0]));
            y_3_8922 = 57;;
            'l3: while (y_3_8922 < 64) {
                x_3_8924 = (83 - (y_3_8922 - 57));;
                'l4: while (x_3_8924 < (116 + (y_3_8922 - 57))) {
                    if (self.g_GRM_5786.r().geti(self.g_B_4029.r().geti(self.f_pI_615_0(x_3_8924, y_3_8922))) != 0) {
                        self.f_blend_1050((((y_3_8922 * 128) + x_3_8924) * 3), &Arr::<f64>::of(vec![255.0, 180.0, 90.0]), ((((S_6376.lm_.get() * 0.32) * dk_6383) * (1.0 - (((y_3_8922 - 57) as f64) / 9.0))) * self.f_clamp_2_0((1.3 - (((x_3_8924 - 99).abs() as f64) / 16.0)), 0, 1)));
                    }
                    x_3_8924 = x_3_8924 + 1;
                }
                y_3_8922 = y_3_8922 + 1;
            }
        }
    }

    fn f_w3d_1138(&self, k_6484: &R<S12>) -> f64 {
        return k_6484.w3_.get()[0];
    }

    fn f_STEAMS_1129(&self, k_6392: &R<S12>, S_6393: &R<S8>, M_6394: &R<S28>, dk_6395: f64, Q_6396: &Arr<f64>) {
        let mut T_6397: f64 = f64::NAN;
        let mut F_6398: f64 = f64::NAN;
        let mut wd_6399: f64 = f64::NAN;
        let mut c_6400: [f64; 3] = <[f64; 3]>::u();
        let mut w_6401: [f64; 3] = <[f64; 3]>::u();
        let mut st_6402: f64 = f64::NAN;
        let mut h_6403: f64 = f64::NAN;
        let mut y0_6404: f64 = f64::NAN;
        let mut b_6405: f64 = f64::NAN;
        let mut b_3_8928: f64 = f64::NAN;
        T_6397 = S_6393.T_.get();
        F_6398 = S_6393.fi_.get();
        wd_6399 = S_6393.wd_.get();
        c_6400 = (if (dk_6395 > 0.5) { (if (Q_6396.get(7) > 0.5) { [168.0, 156.0, 156.0] } else { [168.0, 164.0, 204.0] }) } else { (if (Q_6396.get(7) > 0.5) { [180.0, 188.0, 204.0] } else { [255.0, 255.0, 255.0] }) });
        w_6401 = (if (dk_6395 > 0.5) { [220.0, 220.0, 240.0] } else { [255.0, 255.0, 255.0] });
        st_6402 = S_6393.stm_.get();
        h_6403 = m::min(1.0, F_6398);
        y0_6404 = (52.0 - ((21.0 * h_6403) * (1.0 - (0.4 * wd_6399))));
        self.f_PLUME_1121(T_6397, (((57 + 1) as f64) + (wd_6399 * 12.0)), y0_6404, (if (wd_6399 > 0.4) { (y0_6404 - 20.0) } else { ((-3.0 + (12.0 * Q_6396.get(1))) + (32.0 * Q_6396.get(11))) }), ((1.1 + (0.6 * S_6393.puf_.get())) + (0.5 * self.f_w3d_1138(&k_6392))), ((4.6 + (2.0 * S_6393.puf_.get())) + (1.6 * self.f_w3d_1138(&k_6392))), (((S_6393.smo_.get() * (0.8 + (0.15 * S_6393.puf_.get()))) * (if (dk_6395 > 0.5) { 0.6 } else { 1.0 })) * (1.0 - (0.35 * wd_6399))), ((3.0 + (k_6392.wf_.get() * 14.0)) + (wd_6399 * 34.0)), c_6400, 0, 4.4, (if (dk_6395 > 0.5) { [124.0, 120.0, 168.0] } else { [168.0, 190.0, 223.0] }));
        if (st_6402 > 0.03) {
            b_6405 = (0.5 + (0.5 * m::sin((T_6397 * 0.9))));;
            self.f_PLUME_1121(T_6397, ((57 - 6) as f64), 55.0, (((55 - 18) as f64) - (12.0 * st_6402)), 1.2, 4.5, (st_6402 * (0.45 + (0.3 * b_6405))), (-3.0 + (k_6392.wf_.get() * 8.0)), w_6401, 2, 99.0, <[f64; 3]>::u());
            self.f_PLUME_1121(T_6397, ((57 + 5) as f64), 55.0, (((55 - 22) as f64) - (10.0 * st_6402)), 1.2, 5.0, (st_6402 * (0.75 - (0.3 * b_6405))), (4.0 + (k_6392.wf_.get() * 8.0)), w_6401, 5, 99.0, <[f64; 3]>::u());
        }
        b_3_8928 = S_6393.bo2_.get();;
        if ((F_6398 > 0.2) || (b_3_8928 > 0.05)) {
            self.f_PLUME_1121(T_6397, (S_6393.kx_.get() - 7.0), 39.0, (32.0 - (10.0 * b_3_8928)), (0.4 + (0.5 * b_3_8928)), (1.4 + (2.2 * b_3_8928)), (0.45 + (0.4 * b_3_8928)), (((-3.0 * (1.0 - wd_6399)) + (wd_6399 * 9.0)) - (2.0 * b_3_8928)), w_6401, 3, 99.0, <[f64; 3]>::u());
        }
        self.f_PLUME_1121(T_6397, 31.0, 46.0, 38.0, 0.3, 1.2, (0.42 * ((1.0 - (0.7 * Q_6396.get(4))) - (0.7 * Q_6396.get(8)))), (1.0 + (wd_6399 * 7.0)), w_6401, 6, 99.0, <[f64; 3]>::u());
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6529: i64 = 0;
        let mut y_2_6530: i64 = 0;
        let mut c_2_6531: Arr<f64> = <Arr<f64>>::u();
        x_2_6529 = i64f(m::floor(x_367));;
        y_2_6530 = i64f(m::floor(y_368));;
        if (((((x_2_6529 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6529 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6530 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6530 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6531 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6530 * 128) + x_2_6529) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6531.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6531.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6531.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6531.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6531.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6531.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_SPARKS_1130(&self, k_6406: &R<S12>, S_6407: &R<S8>, Q_6408: &Arr<f64>) {
        let mut dt_6409: f64 = f64::NAN;
        let mut i_6410: i64 = 0;
        let mut q_6411: R<S26> = <R<S26>>::u();
        let mut x_6412: f64 = f64::NAN;
        let mut a_6413: f64 = f64::NAN;
        let mut u_6414: Arr<f64> = <Arr<f64>>::u();
        let mut F_6415: f64 = f64::NAN;
        let mut wet_6416: f64 = f64::NAN;
        dt_6409 = k_6406.dt_.get();
        F_6415 = S_6407.fi_.get();
        wet_6416 = ((S_6407.P_.r().get(2) + S_6407.P_.r().get(8)) + S_6407.P_.r().get(10));
        {  let t0 = S_6407.ea_.get(); let t1 = (t0 + (((dt_6409 * 5.5) * m::max(0.0, (F_6415 - 0.26))) * (1.0 + (1.6 * S_6407.wd_.get())))); S_6407.ea_.set(t1);  };
        'l1: while (S_6407.ea_.get() > 1.0) {
            {  let t2 = S_6407.ea_.get(); let n_ = t2 - 1.0; S_6407.ea_.set(n_);  };
            self.f_SPARK_1095(&S_6407, 0);
        }
        i_6410 = 0;;
        'l2: while (i_6410 < 44) {
            'c2: {
                q_6411 = S_6407.em_.r().get(i_6410);;
                if (q_6411.a_.get() >= q_6411.l_.get()) {
                    break 'c2;
                }
                {  let t3 = q_6411.a_.get(); let t4 = (t3 + dt_6409); q_6411.a_.set(t4);  };
                {  let t5 = q_6411.vx_.get(); let t6 = (t5 * (1.0 - (dt_6409 * 0.9))); q_6411.vx_.set(t6);  };
                {  let t7 = q_6411.vy_.get(); let t8 = (t7 * (1.0 - (dt_6409 * 1.2))); q_6411.vy_.set(t8);  };
                {  let t9 = q_6411.y_.get(); let t10 = (t9 + ((q_6411.vy_.get() - ((6.5 + (q_6411.b_.get() * 4.0)) * (1.0 - (0.5 * S_6407.wd_.get())))) * dt_6409)); q_6411.y_.set(t10);  };
                {  let t11 = q_6411.x_.get(); let t12 = (t11 + (((q_6411.vx_.get() + (k_6406.wf_.get() * 6.0)) + (S_6407.wd_.get() * (18.0 + (16.0 * S_6407.gu_.get())))) * dt_6409)); q_6411.x_.set(t12);  };
                x_6412 = (q_6411.x_.get() + (m::sin(((q_6411.a_.get() * 1.4) + q_6411.ph_.get())) * 1.8));;
                a_6413 = m::min(1.0, ((q_6411.l_.get() - q_6411.a_.get()) * 0.9));;
                if (wet_6416 > 0.5) {
                    {  let t13 = q_6411.a_.get(); let t14 = (t13 + (dt_6409 * 0.6)); q_6411.a_.set(t14);  };
                }
                u_6414 = (if (q_6411.a_.get() < (q_6411.l_.get() * 0.45)) { Arr::of(vec![255.0, 224.0, 140.0]) } else { (if (q_6411.a_.get() < (q_6411.l_.get() * 0.75)) { Arr::of(vec![255.0, 160.0, 72.0]) } else { Arr::of(vec![240.0, 104.0, 56.0]) }) });;
                if (((x_6412 > 126.0) || (x_6412 < 1.0)) || (q_6411.y_.get() < 1.0)) {
                    q_6411.a_.set(q_6411.l_.get());;
                    break 'c2;
                }
                if ((x_6412 < 62.0) && (q_6411.y_.get() < 18.0)) {
                    a_6413 = (a_6413 * 0.6);;
                }
                self.f_px_20_1(x_6412, q_6411.y_.get(), &u_6414, a_6413);
                if (S_6407.wd_.get() > 0.3) {
                    self.f_px_20_1((x_6412 - 1.0), q_6411.y_.get(), &u_6414, (a_6413 * 0.8));
                    self.f_px_20_1((x_6412 - 2.0), q_6411.y_.get(), &u_6414, (a_6413 * 0.4));
                } else {
                    if (q_6411.b_.get() > 0.6) {
                        self.f_px_20_1(x_6412, (q_6411.y_.get() + 1.0), &u_6414, (a_6413 * 0.6));
                    }
                }
            }
            i_6410 = i_6410 + 1;
        }
    }

    fn f_pd2_648_1(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_rR_135_3(&self, a_1307: f64, b_1308: i64) -> f64 {
        return (a_1307 + (self.f_rU_134() * ((b_1308 as f64) - a_1307)));
    }

    fn f_dryAt_1131(&self, x_6417: f64, y_6418: f64) -> bool {
        return ((((y_6418 > 35.0) && (x_6417 > 86.0)) && (x_6417 < 113.0)) && (y_6418 < 57.0));
    }

    fn f_RAIN_1133(&self, S_6441: &R<S8>, dt_6442: f64, am_6443: f64, sl_6444: f64, len_6445: i64, hi_6446: &Arr<f64>, sh_6447: &Arr<f64>, P_6448: &Arr<f64>) {
        let mut i_6449: i64 = 0;
        let mut j_6450: i64 = 0;
        let mut r_6451: R<S22> = <R<S22>>::u();
        let mut x_6452: f64 = f64::NAN;
        let mut y_6453: f64 = f64::NAN;
        let mut D_6454: f64 = f64::NAN;
        let mut y_3_8960: f64 = f64::NAN;
        i_6449 = 0;;
        'l1: while (i_6449 < 80) {
            'c1: {
                r_6451 = S_6441.rn_.r().get(i_6449);;
                if ((!r_6451.on_.get() && (r_6451.y_.get() > 0.0)) && (am_6443 < 0.01)) {
                    break 'c1;
                }
                {  let t0 = r_6451.y_.get(); let t1 = (t0 + ((dt_6442 * ((62.0 + (34.0 * P_6448.get(8))) + (24.0 * P_6448.get(4)))) * r_6451.s_.get())); r_6451.y_.set(t1);  };
                {  let t2 = r_6451.x_.get(); let t3 = (t2 + ((dt_6442 * sl_6444) * 70.0)); r_6451.x_.set(t3);  };
                if (r_6451.y_.get() > 66.0) {
                    if ((r_6451.on_.get() && tr(r_6451.d_.get())) && (self.f_rU_134() < 0.7)) {
                        y_6453 = self.f_rR_135_0(57, 63);;
                        if (r_6451.x_.get() > 22.0) {
                            let _ = S_6441.sp2_.r().push(R::new(S25 { x_: Cell::new(r_6451.x_.get()), y_: Cell::new(y_6453), vx_: Cell::new(1e-7), vy_: Cell::new(1e-7), t_: Cell::new(1e-7), rg_: Cell::new(1.0) }));
                        }
                    }
                    {  let t4 = (-6.0 - (self.f_rU_134() * 10.0)); r_6451.y_.set(t4); };
                    {  let t5 = self.f_rR_135_3(((-30.0 * sl_6444) - 6.0), 130); r_6451.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6443); r_6451.on_.set(t6); };
                }
                if !r_6451.on_.get() {
                    break 'c1;
                }
                D_6454 = (if tr(r_6451.d_.get()) { 99.0 } else { 2.9 });;
                j_6450 = 0;;
                'l2: while (j_6450 < len_6445) {
                    'c2: {
                        x_6452 = (r_6451.x_.get() - (sl_6444 * (j_6450 as f64)));;
                        y_3_8960 = (r_6451.y_.get() - (j_6450 as f64));;
                        if ((D_6454 > 3.0) && self.f_dryAt_1131(x_6452, y_3_8960)) {
                            break 'c2;
                        }
                        if (((y_3_8960 < 18.0) && (x_6452 < 62.0)) && ((i_6449 % 2) != 0)) {
                            break 'c2;
                        }
                        self.f_pd2_648_1((x_6452 + 1.0), y_3_8960, D_6454, &sh_6447, 0.16);
                        self.f_pd2_648_1(x_6452, y_3_8960, D_6454, &hi_6446, ((if tr(r_6451.d_.get()) { 0.72 } else { 0.4 }) * (if (j_6450 > (len_6445 - 3)) { 0.55 } else { 1.0 })));
                    }
                    j_6450 = j_6450 + 1;
                }
            }
            i_6449 = i_6449 + 1;
        }
    }

    fn f_pd2_648_2(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_3(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SNOWF_1134(&self, k_6455: &R<S12>, S_6456: &R<S8>, am_6457: f64, T_6458: f64) {
        let mut i_6459: i64 = 0;
        let mut r_6460: R<S24> = <R<S24>>::u();
        let mut x_6461: f64 = f64::NAN;
        let mut q_6462: bool = false;
        let mut dt_6463: f64 = f64::NAN;
        let mut P_6464: Arr<f64> = <Arr<f64>>::u();
        dt_6463 = k_6455.dt_.get();
        P_6464 = S_6456.P_.get();
        if ((am_6457 < 0.005) && !S_6456.anyf_.get()) {
            return;
        }
        S_6456.anyf_.set(false);;
        i_6459 = 0;;
        'l1: while (i_6459 < 48) {
            'c1: {
                r_6460 = S_6456.fk2_.r().get(i_6459);;
                {  let t0 = r_6460.y_.get(); let t1 = (t0 + ((dt_6463 * (4.0 + (r_6460.d_.get() * 5.0))) * (1.0 + (P_6464.get(10) * 1.6)))); r_6460.y_.set(t1);  };
                {  let t2 = r_6460.x_.get(); let t3 = (t2 + (dt_6463 * ((k_6455.wf_.get() * 9.0) + (P_6464.get(10) * 4.0)))); r_6460.x_.set(t3);  };
                if (r_6460.y_.get() > 65.0) {
                    {  let t4 = (-3.0 - (self.f_rU_134() * 6.0)); r_6460.y_.set(t4); };
                    {  let t5 = self.f_rR_135_0((-10), 128); r_6460.x_.set(t5); };
                    {  let t6 = (self.f_rU_134() < am_6457); r_6460.on_.set(t6); };
                }
                if !r_6460.on_.get() {
                    break 'c1;
                }
                S_6456.anyf_.set(true);;
                x_6461 = (r_6460.x_.get() + (m::sin(((T_6458 * 0.8) + r_6460.ph_.get())) * 2.2));;
                if (self.f_dryAt_1131(x_6461, r_6460.y_.get()) || ((m::abs((x_6461 - 57.0)) < 9.0) && (r_6460.y_.get() > 26.0))) {
                    break 'c1;
                }
                q_6462 = (r_6460.d_.get() > 0.5);;
                self.f_pd2_648_2(x_6461, r_6460.y_.get(), (if q_6462 { 99.0 } else { 2.9 }), [255.0, 255.0, 255.0], 0.95);
                if q_6462 {
                    self.f_pd2_648_3((x_6461 + 1.0), r_6460.y_.get(), 99, [255.0, 255.0, 255.0], 0.95);
                    self.f_pd2_648_3(x_6461, (r_6460.y_.get() + 1.0), 99, [240.0, 244.0, 255.0], 0.9);
                    self.f_pd2_648_3((x_6461 + 1.0), (r_6460.y_.get() + 1.0), 99, [216.0, 226.0, 248.0], 0.9);
                }
            }
            i_6459 = i_6459 + 1;
        }
    }

    fn f_pd2_648_4(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_5(&self, x_4446: f64, y_4447: f64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_HAIL_1135(&self, S_6465: &R<S8>, dt_6466: f64, P_6467: &Arr<f64>, hi_6468: &Arr<f64>) {
        let mut i_6469: i64 = 0;
        let mut r_6470: R<S23> = <R<S23>>::u();
        let mut x_6471: f64 = f64::NAN;
        let mut y_6472: f64 = f64::NAN;
        let mut a_6473: f64 = f64::NAN;
        i_6469 = 0;;
        'l1: while (i_6469 < 18) {
            'c1: {
                r_6470 = S_6465.hs_.r().get(i_6469);;
                if !r_6470.on_.get() {
                    {  let t0 = r_6470.w_.get(); let t1 = (t0 - dt_6466); r_6470.w_.set(t1);  };
                    if (r_6470.w_.get() < 0.0) {
                        {  let t2 = self.f_rR_135_3(0.2, 1); r_6470.w_.set(t2); };
                        if (self.f_rU_134() < P_6467.get(9)) {
                            r_6470.on_.set(true);;
                            {  let t3 = self.f_rR_135_0((-24), (-3)); r_6470.y_.set(t3); };
                            {  let t4 = self.f_rR_135_0(18, 126); r_6470.x_.set(t4); };
                            r_6470.b_.set(0.0);;
                            r_6470.v_.set(78.0);;
                            {  let t5 = self.f_rR_135_0((-2), 5); r_6470.vx_.set(t5); };
                            a_6473 = m::abs((r_6470.x_.get() - 99.0));;
                            {  let t6 = (if (a_6473 < 19.0) { (24.0 + (a_6473 * 1.1)) } else { (if ((r_6470.x_.get() > 25.0) && (r_6470.x_.get() < 36.0)) { 50.0 } else { (if (m::abs((r_6470.x_.get() - 69.0)) < 4.0) { 38.0 } else { self.f_rR_135_0(57, 62) }) }) }); r_6470.g_.set(t6); };
                        }
                    }
                    break 'c1;
                }
                {  let t7 = r_6470.y_.get(); let t8 = (t7 + (r_6470.v_.get() * dt_6466)); r_6470.y_.set(t8);  };
                {  let t9 = r_6470.x_.get(); let t10 = (t9 + (r_6470.vx_.get() * dt_6466)); r_6470.x_.set(t10);  };
                if tr(r_6470.b_.get()) {
                    {  let t11 = r_6470.v_.get(); let t12 = (t11 + (150.0 * dt_6466)); r_6470.v_.set(t12);  };
                }
                if ((r_6470.y_.get() >= r_6470.g_.get()) && (r_6470.v_.get() > 0.0)) {
                    if ((m::abs((r_6470.x_.get() - 57.0)) < 7.0) && (r_6470.g_.get() > 55.0)) {
                        r_6470.on_.set(false);;
                        S_6465.puf_.set(m::max(S_6465.puf_.get(), 0.5));;
                        self.f_SPARK_1095(&S_6465, 1);
                        self.f_SPARK_1095(&S_6465, 1);
                        break 'c1;
                    }
                    if (r_6470.b_.get() > 1.0) {
                        r_6470.on_.set(false);;
                        break 'c1;
                    }
                    {  let t13 = r_6470.b_.get(); let n_ = t13 + 1.0; r_6470.b_.set(n_);  };
                    r_6470.v_.set(((if (r_6470.b_.get() == 1.0) { (-44) } else { (-26) }) as f64));;
                    {  let t14 = self.f_rR_135_0((-14), 16); r_6470.vx_.set(t14); };
                    r_6470.y_.set(r_6470.g_.get());;
                    if (r_6470.g_.get() < 52.0) {
                        {  let t15 = (if ((r_6470.x_.get() < 99.0) && (r_6470.x_.get() > 60.0)) { self.f_rR_135_0((-24), (-14)) } else { self.f_rR_135_0(12, 24) }); r_6470.vx_.set(t15); };
                        r_6470.g_.set(60.0);;
                        r_6470.b_.set(1.0);;
                    }
                }
                x_6471 = r_6470.x_.get();;
                y_6472 = r_6470.y_.get();;
                if (r_6470.v_.get() > 60.0) {
                    self.f_pd2_648_4(x_6471, (y_6472 - 2.0), 99, &hi_6468, 0.35);
                }
                self.f_pd2_648_5(x_6471, y_6472, 99, [255.0, 255.0, 255.0], 1);
                self.f_pd2_648_5((x_6471 + 1.0), y_6472, 99, [255.0, 255.0, 255.0], 1);
                self.f_pd2_648_5(x_6471, (y_6472 + 1.0), 99, [238.0, 246.0, 255.0], 1);
                self.f_pd2_648_5((x_6471 + 1.0), (y_6472 + 1.0), 99, [184.0, 200.0, 232.0], 1);
            }
            i_6469 = i_6469 + 1;
        }
    }

    fn f_w1c_1137(&self, k_6483: &R<S12>) -> Arr<[f64; 3]> {
        return (if (k_6483.w3_.get()[1] > 0.5) { Arr::<[f64; 3]>::of(vec![[255.0, 228.0, 200.0], [200.0, 168.0, 184.0]]) } else { (if (k_6483.w3_.get()[2] > 0.5) { Arr::<[f64; 3]>::of(vec![[220.0, 230.0, 255.0], [164.0, 180.0, 220.0]]) } else { Arr::<[f64; 3]>::of(vec![[255.0, 255.0, 255.0], [220.0, 232.0, 252.0]]) }) });
    }

    fn f_pd2_648_6(&self, x_4446: f64, y_4447: f64, d_4448: f64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = i64f(m::floor(y_4447));;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= d_4448)) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_7(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: &Arr<f64>, a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449.clone();
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = y_4447;;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449.get(0) - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449.get(1) - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449.get(2) - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pd2_648_8(&self, x_4446: f64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = i64f(m::floor(x_4446));;
        y_2_7990 = y_4447;;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1.0) {
            a_4450 = 1.0;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * a_4450)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * a_4450)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * a_4450)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_torn_737_1(&self, x_4865: i64) -> f64 {
        let l_g_TORN_4101 = self.g_TORN_4101.sl();
        let mut i_4866: i64 = 0;
        let mut f_4867: i64 = 0;
        i_4866 = x_4865;
        f_4867 = (x_4865 - i_4866);
        return ((l_g_TORN_4101.get((((i_4866 % 256) + 256) % 256)) * ((1 - f_4867) as f64)) + (l_g_TORN_4101.get(((((i_4866 + 1) % 256) + 256) % 256)) * (f_4867 as f64)));
    }

    fn f_pd2_648_9(&self, x_4446: i64, y_4447: i64, d_4448: i64, col_4449: [f64; 3], a_4450: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut col_4449 = col_4449;
        let mut a_4450 = a_4450;
        let mut i_4451: i64 = 0;
        let mut x_2_7989: i64 = 0;
        let mut y_2_7990: i64 = 0;
        x_2_7989 = x_4446;;
        y_2_7990 = y_4447;;
        if (((((x_2_7989 < 0) || (y_2_7990 < 0)) || (x_2_7989 >= 128)) || (y_2_7990 >= 64)) || (self.g_DD_4030.r().get(self.g_B_4029.r().geti((((y_2_7990 * 136) + x_2_7989) + 548))) >= (d_4448 as f64))) {
            return;
        }
        if (a_4450 > 1) {
            a_4450 = 1;;
        }
        i_4451 = (((y_2_7990 * 128) + x_2_7989) * 3);
        { let t0 = i_4451; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((col_4449[0] - (l_g_fb_5.geti(i_4451) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_4451 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((col_4449[1] - (l_g_fb_5.geti((i_4451 + 1)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_4451 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((col_4449[2] - (l_g_fb_5.geti((i_4451 + 2)) as f64)) * (a_4450 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_SLIDE_1136(&self, S_6474: &R<S8>, g_6475: f64) {
        let mut u_6476: f64 = f64::NAN;
        let mut x_6477: f64 = f64::NAN;
        let mut y_6478: f64 = f64::NAN;
        let mut i_6479: i64 = 0;
        let mut j_6480: i64 = 0;
        let mut c_6481: [f64; 3] = <[f64; 3]>::u();
        let mut d_6482: [f64; 3] = <[f64; 3]>::u();
        let mut u_2_8971: f64 = f64::NAN;
        let mut u_3_8972: f64 = f64::NAN;
        let mut u_4_8973: f64 = f64::NAN;
        let mut i_3_8975: i64 = 0;
        let mut i_4_8976: i64 = 0;
        let mut i_5_8977: i64 = 0;
        let mut x_3_8979: f64 = f64::NAN;
        let mut y_3_8981: i64 = 0;
        let mut y_4_8982: f64 = f64::NAN;
        u_6476 = (S_6474.sli_.get() / 1.6);
        c_6481 = [255.0, 255.0, 255.0];
        d_6482 = [200.0, 216.0, 248.0];
        if (u_6476 < 1.0) {
            u_2_8971 = (u_6476 * u_6476);;
            i_6479 = 0;;
            'l1: while (i_6479 < 9) {
                x_6477 = (98.0 - (((i_6479 as f64) + (u_2_8971 * 24.0)) * 0.95));;
                y_6478 = (25.0 + (((i_6479 as f64) + (u_2_8971 * 24.0)) * 1.02));;
                if (x_6477 < 80.0) {
                    x_6477 = ((79 - (i_6479 % 3)) as f64);;
                    y_6478 = ((46.0 + ((u_2_8971 - 0.55) * 30.0)) + ((i_6479 % 4) as f64));;
                }
                if (y_6478 > 58.0) {
                    y_6478 = 57.0;;
                }
                self.f_pd2_648_5(x_6477, (y_6478 - 1.0), 99, c_6481, 1);
                self.f_pd2_648_5(x_6477, y_6478, 99, c_6481, 1);
                self.f_pd2_648_5((x_6477 - 1.0), y_6478, 99, d_6482, 1);
                self.f_pd2_648_5((x_6477 + 1.0), (y_6478 - 1.0), 99, c_6481, 1);
                i_6479 = i_6479 + 1;
            }
        }
        if (S_6474.sli_.get() > 0.9) {
            u_3_8972 = (self.f_smooth01_150(S_6474.sli_.get(), 0.9, 1.6) * (1.0 - self.f_smooth01_150(S_6474.sli_.get(), 9.0, 19.0)));;
            i_3_8975 = (-5);;
            'l2: while (i_3_8975 < 6) {
                j_6480 = i64f(m::round((((3.4 - ((i_3_8975.abs() as f64) * 0.55)) + (0.4 * self.f_torn_737_1((i_3_8975 + 30)))) * u_3_8972)));;
                y_3_8981 = 0;;
                'l3: while (y_3_8981 < j_6480) {
                    self.f_pd2_648_9((80 + i_3_8975), (58 - y_3_8981), 99, (if (y_3_8981 == (j_6480 - 1)) { c_6481 } else { [228.0, 236.0, 255.0] }), 1);
                    y_3_8981 = y_3_8981 + 1;
                }
                i_3_8975 = i_3_8975 + 1;
            }
        }
        if (((S_6474.sli_.get() > 0.95) && (S_6474.sli_.get() < 1.1)) && (S_6474.sp2_.r().len() < 12)) {
            i_4_8976 = 0;;
            'l4: while (i_4_8976 < 3) {
                let _ = S_6474.sp2_.get().push({ let t0: f64 = (80.0 + self.f_rR_135_0((-4), 4)); let t1: f64 = 56.0; let t2: f64 = self.f_rR_135_0((-16), 16); let t3: f64 = self.f_rR_135_0((-26), (-8)); let t4: f64 = 1e-7; let t5: f64 = 0.0; R::new(S25 { x_: Cell::new(t0), y_: Cell::new(t1), vx_: Cell::new(t2), vy_: Cell::new(t3), t_: Cell::new(t4), rg_: Cell::new(t5) }) });
                i_4_8976 = i_4_8976 + 1;
            }
        }
        u_4_8973 = (S_6474.bou_.get() / 1.3);;
        if (u_4_8973 < 1.0) {
            i_5_8977 = 0;;
            'l5: while (i_5_8977 < 12) {
                x_3_8979 = (((117 + ((i_5_8977 * 5) % 9)) as f64) + (((i_5_8977 % 3) as f64) * u_4_8973));;
                y_4_8982 = (((22.0 + ((u_4_8973 * u_4_8973) * 36.0)) + (((i_5_8977 * 7) % 6) as f64)) - (3.0 * u_4_8973));;
                self.f_pd2_648_2(x_3_8979, y_4_8982, 4.5, c_6481, (1.0 - (u_4_8973 * 0.4)));
                self.f_pd2_648_2(x_3_8979, (y_4_8982 + 1.0), 4.5, d_6482, (1.0 - (u_4_8973 * 0.4)));
                i_5_8977 = i_5_8977 + 1;
            }
        }
    }

    fn f_FALL_1132(&self, k_6419: &R<S12>, S_6420: &R<S8>, M_6421: &R<S28>, dk_6422: f64) {
        let mut P_6423: Arr<f64> = <Arr<f64>>::u();
        let mut G_6424: Arr<f64> = <Arr<f64>>::u();
        let mut dt_6425: f64 = f64::NAN;
        let mut i_6426: i64 = 0;
        let mut j_6427: i64 = 0;
        let mut r_6428: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut x_6429: f64 = f64::NAN;
        let mut y_6430: f64 = f64::NAN;
        let mut a_6431: f64 = f64::NAN;
        let mut sl_6432: f64 = f64::NAN;
        let mut am_6433: f64 = f64::NAN;
        let mut hi_6434: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6435: Arr<f64> = <Arr<f64>>::u();
        let mut len_6436: i64 = 0;
        let mut T_6437: f64 = f64::NAN;
        let mut q_6439: f64 = f64::NAN;
        let mut off_6440: bool = false;
        let mut a_2_8933: f64 = f64::NAN;
        let mut a_3_8934: f64 = f64::NAN;
        let mut i_3_8936: i64 = 0;
        let mut i_4_8937: i64 = 0;
        let mut i_5_8938: i64 = 0;
        let mut i_6_8939: i64 = 0;
        let mut i_7_8940: i64 = 0;
        let mut x_3_8942: f64 = f64::NAN;
        let mut x_4_8943: f64 = f64::NAN;
        let mut x_5_8944: f64 = f64::NAN;
        let mut x_6_8945: f64 = f64::NAN;
        let mut q_3_8947: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_8948: f64 = f64::NAN;
        let mut q_5_8949: i64 = 0;
        let mut q_6_8950: R<S25> = <R<S25>>::u();
        let mut y_3_8952: i64 = 0;
        let mut y_4_8953: i64 = 0;
        let mut y_5_8954: i64 = 0;
        let mut r_3_8956: i64 = 0;
        P_6423 = S_6420.P_.get();
        G_6424 = S_6420.G_.get();
        dt_6425 = k_6419.dt_.get();
        sl_6432 = (((P_6423.get(4) * 0.8) + (P_6423.get(10) * 0.3)) + 0.06);
        am_6433 = ((((P_6423.get(2) * 0.42) + P_6423.get(8)) + (P_6423.get(4) * 0.85)) + (P_6423.get(10) * 0.22));
        hi_6434 = self.f_C_1(&(if (dk_6422 > 0.5) { Arr::of(vec![180.0, 212.0, 236.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));
        sh_6435 = self.f_C_1(&(if (dk_6422 > 0.5) { Arr::of(vec![12.0, 28.0, 52.0]) } else { Arr::of(vec![76.0, 108.0, 144.0]) }));
        len_6436 = i64f(m::round(((3.0 + (4.0 * P_6423.get(8))) + P_6423.get(4))));
        T_6437 = S_6420.T_.get();
        off_6440 = false;
        a_6431 = (G_6424.get(8) + (0.4 * G_6424.get(4)));;
        if (a_6431 > 0.05) {
            i_6426 = 0;;
            'l1: while (i_6426 < 8) {
                x_6429 = vg(&([6.0, 23.0, 40.0, 55.0, 68.0, 75.0, 34.0, 9.0]), i_6426);;
                q_6439 = vg(&([41.0, 41.0, 34.0, 44.0, 45.0, 45.0, 38.0, 53.0]), i_6426);;
                y_6430 = q_6439;;
                'l2: while (y_6430 < (q_6439 + vg(&([7.0, 6.0, 9.0, 4.0, 6.0, 6.0, 7.0, 6.0]), i_6426))) {
                    if ((((((y_6430 - (T_6437 * 14.0)) + ((i_6426 * 3) as f64)) % 6.0) + 6.0) % 6.0) < 3.6) {
                        self.f_pd2_648_1((x_6429 + ((if ((y_6430 - q_6439) > 3.0) { 1 } else { 0 }) as f64)), y_6430, (if (i_6426 == 7) { 4.1 } else { 3.01 }), &hi_6434, (0.75 * a_6431));
                    }
                    y_6430 = y_6430 + 1.0;
                }
                i_6426 = i_6426 + 1;
            }
        }
        if !off_6440 {
            self.f_RAIN_1133(&S_6420, dt_6425, am_6433, sl_6432, len_6436, &hi_6434, &sh_6435, &P_6423);
        }
        if !off_6440 {
            self.f_SNOWF_1134(&k_6419, &S_6420, (P_6423.get(3) + (P_6423.get(10) * 0.3)), T_6437);
        }
        if !off_6440 {
            self.f_HAIL_1135(&S_6420, dt_6425, &P_6423, &hi_6434);
        }
        if (G_6424.get(9) > 0.01) {
            r_6428 = self.f_w1c_1137(&k_6419);;
            i_3_8936 = 0;;
            'l3: while (i_3_8936 < 130) {
                'c3: {
                    q_3_8947 = S_6420.hp_.r().get(i_3_8936);;
                    x_3_8942 = (q_3_8947[0] - 57.0);;
                    if (((q_3_8947[2] > G_6424.get(9)) || (q_3_8947[1] < (self.f_gy_1044(q_3_8947[0]) + 1.0))) || ((((x_3_8942 * x_3_8942) / 130.0) + (((q_3_8947[1] - 58.0) * (q_3_8947[1] - 58.0)) / 9.0)) < 1.0)) {
                        break 'c3;
                    }
                    self.f_pd2_648_6(q_3_8947[0], q_3_8947[1], 4.75, r_6428.get(0), 1);
                    if ((i_3_8936 % 2) != 0) {
                        self.f_pd2_648_6((q_3_8947[0] + 1.0), q_3_8947[1], 4.75, r_6428.get(1), 1);
                    }
                }
                i_3_8936 = i_3_8936 + 1;
            }
        }
        a_2_8933 = ((P_6423.get(2) + (P_6423.get(10) * 0.7)) + P_6423.get(8));;
        if ((a_2_8933 > 0.1) && !off_6440) {
            i_4_8937 = 0;;
            'l4: while (i_4_8937 < 9) {
                'c4: {
                    q_4_8948 = ((T_6437 * 0.8) + self.f_hsh_84_1(((i_4_8937 as f64) * 3.7)));;
                    q_4_8948 = (q_4_8948 - (i64f(m::floor(q_4_8948)) as f64));;
                    if (self.f_hsh_84_1(((i_4_8937 as f64) * 9.1)) > a_2_8933) {
                        break 'c4;
                    }
                    x_4_8943 = (Arr::<f64>::of(vec![67.0, 73.0, 82.0, 84.0, 86.0, 113.0, 115.0, 117.0, 70.0])).get(i_4_8937);;
                    y_3_8952 = (if (i_4_8937 < 2) { 32 } else { (if (i_4_8937 == 8) { 47 } else { 46 }) });;
                    y_4_8953 = i64f(m::round(((y_3_8952 as f64) + ((q_4_8948 * q_4_8948) * ((56 - y_3_8952) as f64)))));;
                    self.f_pd2_648_7(x_4_8943, y_4_8953, 99, &hi_6434, 0.95);
                    self.f_pd2_648_7(x_4_8943, (y_4_8953 + 1), 99, &hi_6434, 0.95);
                }
                i_4_8937 = i_4_8937 + 1;
            }
        }
        if ((P_6423.get(8) > 0.05) && !off_6440) {
            i_5_8938 = 0;;
            'l5: while (i_5_8938 < 6) {
                x_5_8944 = vg(&([80.0, 82.0, 84.0, 115.0, 117.0, 119.0]), i_5_8938);;
                y_5_8954 = 46;;
                'l6: while (y_5_8954 < 58) {
                    if (((((((y_5_8954 as f64) - (T_6437 * 30.0)) + ((i_5_8938 * 4) as f64)) % 9.0) + 9.0) % 9.0) < 5.0) {
                        self.f_pd2_648_7((x_5_8944 + ((if (y_5_8954 > 51) { (if (i_5_8938 < 3) { (-1) } else { 1 }) } else { 0 }) as f64)), y_5_8954, 99, &hi_6434, (0.8 * P_6423.get(8)));
                    }
                    y_5_8954 = y_5_8954 + 1;
                }
                i_5_8938 = i_5_8938 + 1;
            }
        }
        if (G_6424.get(10) > 0.1) {
            i_6_8939 = 0;;
            'l7: while (i_6_8939 < 13) {
                x_6_8945 = (if (i_6_8939 < 4) { vg(&([67.0, 72.0, 74.0, 75.0]), i_6_8939) } else { (if (i_6_8939 < 9) { (80.0 + (((i_6_8939 - 4) as f64) * 1.6)) } else { (if (i_6_8939 < 13) { (113.0 + (((i_6_8939 - 9) as f64) * 1.7)) } else { ((66 + ((i_6_8939 - 13) * 7)) as f64) }) }) });;
                q_5_8949 = i64f(m::round((G_6424.get(10) * (1.6 + (self.f_hsh_84_1(((i_6_8939 as f64) * 3.1)) * ((if (i_6_8939 < 4) { 3 } else { 4 }) as f64))))));;
                j_6427 = 0;;
                'l8: while (j_6427 < q_5_8949) {
                    self.f_pd2_648_8(x_6_8945, ((if (i_6_8939 < 4) { 32 } else { (if (i_6_8939 < 13) { 46 } else { 47 }) }) + j_6427), 99, (if (dk_6422 > 0.5) { [204.0, 216.0, 240.0] } else { [255.0, 255.0, 255.0] }), 0.9);
                    j_6427 = j_6427 + 1;
                }
                i_6_8939 = i_6_8939 + 1;
            }
        }
        if (G_6424.get(3) > 0.5) {
            self.f_SLIDE_1136(&S_6420, G_6424.get(3));
        }
        i_7_8940 = (S_6420.sp2_.r().len() - 1);;
        'l9: while (i_7_8940 >= 0) {
            'c9: {
                q_6_8950 = S_6420.sp2_.r().get(i_7_8940);;
                {  let t0 = q_6_8950.t_.get(); let t1 = (t0 + dt_6425); q_6_8950.t_.set(t1);  };
                if tr(q_6_8950.rg_.get()) {
                    if (q_6_8950.t_.get() > 0.4) {
                        let _ = S_6420.sp2_.r().splice((i_7_8940 as f64), 1.0, vec![]);
                        break 'c9;
                    }
                    a_3_8934 = (1.0 - (q_6_8950.t_.get() / 0.4));;
                    r_3_8956 = i64f(m::round((1.0 + (q_6_8950.t_.get() * 5.0))));;
                    self.f_pd2_648_1((q_6_8950.x_.get() - (r_3_8956 as f64)), q_6_8950.y_.get(), 5.4, &hi_6434, (a_3_8934 * 0.7));
                    self.f_pd2_648_1((q_6_8950.x_.get() + (r_3_8956 as f64)), q_6_8950.y_.get(), 5.4, &hi_6434, (a_3_8934 * 0.7));
                    self.f_pd2_648_1(q_6_8950.x_.get(), (q_6_8950.y_.get() - 1.0), 5.4, &hi_6434, (a_3_8934 * 0.6));
                    break 'c9;
                }
                {  let t2 = q_6_8950.vy_.get(); let t3 = (t2 + (90.0 * dt_6425)); q_6_8950.vy_.set(t3);  };
                {  let t4 = q_6_8950.x_.get(); let t5 = (t4 + (q_6_8950.vx_.get() * dt_6425)); q_6_8950.x_.set(t5);  };
                {  let t6 = q_6_8950.y_.get(); let t7 = (t6 + (q_6_8950.vy_.get() * dt_6425)); q_6_8950.y_.set(t7);  };
                if ((q_6_8950.t_.get() > 0.8) || (q_6_8950.y_.get() > 63.0)) {
                    let _ = S_6420.sp2_.r().splice((i_7_8940 as f64), 1.0, vec![]);
                    break 'c9;
                }
                self.f_pd2_648_3(q_6_8950.x_.get(), q_6_8950.y_.get(), 99, [255.0, 255.0, 255.0], 0.9);
            }
            i_7_8940 = i_7_8940 - 1;
        }
    }

    fn f_POST_1127(&self, k_6352: &R<S12>, S_6353: &R<S8>, M_6354: &R<S28>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut Q_6355: Arr<f64> = <Arr<f64>>::u();
        let mut P_6356: Arr<f64> = <Arr<f64>>::u();
        let mut G_6357: Arr<f64> = <Arr<f64>>::u();
        let mut w3_6358: [f64; 3] = <[f64; 3]>::u();
        let mut T_6359: f64 = f64::NAN;
        let mut dt_6360: f64 = f64::NAN;
        let mut i_6361: i64 = 0;
        let mut j_6362: f64 = f64::NAN;
        let mut x_6363: f64 = f64::NAN;
        let mut y_6364: f64 = f64::NAN;
        let mut u_6365: f64 = f64::NAN;
        let mut a_6366: f64 = f64::NAN;
        let mut c_6367: Arr<f64> = <Arr<f64>>::u();
        let mut q_6368: f64 = f64::NAN;
        let mut o_6369: f64 = f64::NAN;
        let mut n_6370: i64 = 0;
        let mut dk_6371: f64 = f64::NAN;
        let mut wn_6372: f64 = f64::NAN;
        let mut w1_6373: f64 = f64::NAN;
        let mut off_6374: bool = false;
        let mut u_2_8887: f64 = f64::NAN;
        let mut u_3_8888: f64 = f64::NAN;
        let mut u_4_8889: f64 = f64::NAN;
        let mut u_5_8890: f64 = f64::NAN;
        let mut u_6_8891: f64 = f64::NAN;
        let mut u_7_8892: f64 = f64::NAN;
        let mut u_8_8893: f64 = f64::NAN;
        let mut q_3_8895: f64 = f64::NAN;
        let mut q_4_8896: f64 = f64::NAN;
        let mut q_5_8897: [f64; 3] = <[f64; 3]>::u();
        let mut q_6_8898: bool = false;
        let mut q_7_8899: bool = false;
        let mut i_3_8901: i64 = 0;
        let mut i_4_8902: i64 = 0;
        let mut a_3_8904: f64 = f64::NAN;
        let mut a_4_8905: f64 = f64::NAN;
        let mut x_3_8907: i64 = 0;
        let mut x_4_8908: i64 = 0;
        let mut x_5_8909: f64 = f64::NAN;
        let mut x_6_8910: i64 = 0;
        let mut x_7_8911: f64 = f64::NAN;
        let mut y_3_8913: i64 = 0;
        let mut y_4_8914: i64 = 0;
        let mut y_5_8915: f64 = f64::NAN;
        Q_6355 = S_6353.W_.get();
        P_6356 = S_6353.P_.get();
        G_6357 = S_6353.G_.get();
        w3_6358 = k_6352.w3_.get();
        T_6359 = S_6353.T_.get();
        dt_6360 = k_6352.dt_.get();
        dk_6371 = (1.0 - w3_6358[0]);
        wn_6372 = w3_6358[2];
        w1_6373 = w3_6358[1];
        off_6374 = false;
        self.g_EDGE_4114.set(self.g_EDGE__5782.get());;
        if !self.g_CAP_5783.get().some() {
            self.f_TABLES_1096(&M_6354);
        }
        u_6365 = self.f_smooth01_150(S_6353.sno_.get(), 0.35, 1.0);;
        if (u_6365 > 0.01) {
            self.f_L_CAP_1108(&self.f_C_1(&(if (w1_6373 > 0.5) { Arr::of(vec![236.0, 228.0, 252.0]) } else { (if (wn_6372 > 0.5) { Arr::of(vec![196.0, 212.0, 252.0]) } else { Arr::of(vec![251.0, 253.0, 255.0]) }) })), u_6365, S_6353.tsn_.get());
        }
        u_2_8887 = ((Q_6355.get(4) * w3_6358[0]) * 0.3);;
        if (u_2_8887 > 0.01) {
            self.f_L_RIM_1109(&Arr::<f64>::of(vec![255.0, 244.0, 224.0]), u_2_8887, 1.0, 1.0, 1.0);
        }
        self.f_pins_650(&k_6352, &S_6353, M_6354.d[13].get(), 60, 9, 40, &Arr::of(vec![232.0, 242.0, 255.0]));
        u_3_8888 = (Q_6355.get(0) * self.f_smooth01_150(wn_6372, 0.6, 1.0));;
        if (u_3_8888 > 0.02) {
            self.f_L_MW_1110(M_6354.d[13].get(), &Arr::<f64>::of(vec![190.0, 206.0, 255.0]), u_3_8888);
            S_6353.ss_.set(((S_6353.ss_.get() + dt_6360) % 9.0));;
            if (S_6353.ss_.get() < 1.6) {
                q_6368 = (S_6353.ss_.get() / 1.6);;
                i_6361 = 0;;
                'l1: while (i_6361 < 15) {
                    a_6366 = ((m::sin((q_6368 * 3.141592653589793)) * (1.0 - ((i_6361 as f64) / 15.0))) * u_3_8888);;
                    x_6363 = ((104.0 - (q_6368 * 34.0)) + (i_6361 as f64));;
                    y_6364 = ((4.0 + (q_6368 * 15.0)) - ((i_6361 as f64) * 0.5));;
                    self.f_pm_625_1(x_6363, y_6364, M_6354.d[13].get(), &Arr::of(vec![255.0, 255.0, 255.0]), a_6366);
                    if (i_6361 < 5) {
                        self.f_pm_625_1(x_6363, (y_6364 + 1.0), M_6354.d[13].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_6366 * 0.6));
                    }
                    i_6361 = i_6361 + 1;
                }
            }
        }
        self.f_FRONT_1125(&S_6353, &M_6354, w3_6358, T_6359, dt_6360);
        self.f_LAKE_1120(&S_6353, &M_6354, w3_6358, &Q_6355, dk_6371);
        q_3_8895 = ((T_6359 * 0.11) % 1.0);;
        u_4_8889 = (((0.25 + ((0.75 * self.f_smooth01_150(q_3_8895, 0.0, 0.15)) * (1.0 - self.f_smooth01_150(q_3_8895, 0.35, 0.6)))) * (1.0 - (G_6357.get(3) * 0.4))) * (1.0 - Q_6355.get(7)));;
        c_6367 = self.f_C_1(&(if (w1_6373 > 0.5) { Arr::of(vec![255.0, 216.0, 144.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }));;
        y_3_8913 = 39;;
        'l2: while (y_3_8913 < 50) {
            x_3_8907 = 11;;
            'l3: while (x_3_8907 < 23) {
                if (((self.g_B_4029.r().geti(self.f_pI_615_0(x_3_8907, y_3_8913)) as f64) == M_6354.d[15].get()) || ((((y_3_8913 == 48) && ((self.g_B_4029.r().geti(self.f_pI_615_0(x_3_8907, y_3_8913)) as f64) == M_6354.d[14].get())) && (x_3_8907 > 12)) && (x_3_8907 < 21))) {
                    self.f_blend_1050((((y_3_8913 * 128) + x_3_8907) * 3), &c_6367, (u_4_8889 * 0.8));
                }
                x_3_8907 = x_3_8907 + 1;
            }
            y_3_8913 = y_3_8913 + 1;
        }
        if ((dk_6371 > 0.3) && (Q_6355.get(7) < 0.5)) {
            x_4_8908 = i64f(m::round((S_6353.trx_.get() - 30.0)));;
            i_3_8901 = 5;;
            'l4: while (i_3_8901 < 20) {
                if ((((i_3_8901 % 5) != 4) && ((x_4_8908 - i_3_8901) >= 0)) && ((x_4_8908 - i_3_8901) < 42)) {
                    self.f_pm_625_0((x_4_8908 - i_3_8901), 49, M_6354.d[14].get(), &Arr::of(vec![255.0, 220.0, 144.0]), (0.55 * dk_6371));
                }
                i_3_8901 = i_3_8901 + 1;
            }
            self.f_pm_625_0(46, 51, M_6354.d[14].get(), &Arr::of(vec![255.0, 216.0, 128.0]), (0.4 * dk_6371));
        }
        x_5_8909 = (S_6353.trx_.get() - 31.0);;
        if ((x_5_8909 > 1.0) && (x_5_8909 < 41.0)) {
            self.f_PLUME_1121(T_6359, x_5_8909, 44.0, 39.0, 0.4, 1.4, 0.7, (-5.0 + (k_6352.wf_.get() * 4.0)), [255.0, 255.0, 255.0], 1, 2.9, <[f64; 3]>::u());
        }
        self.f_PLUME_1121(T_6359, 49.5, 35.0, 27.0, 0.4, 1.3, (((0.5 + (0.2 * w1_6373)) * (1.0 - Q_6355.get(7))) * (1.0 - (0.6 * G_6357.get(4)))), (1.0 + (k_6352.wf_.get() * 9.0)), (if (dk_6371 > 0.5) { [200.0, 192.0, 220.0] } else { [255.0, 255.0, 255.0] }), 4, 2.4, <[f64; 3]>::u());
        u_5_8890 = (Q_6355.get(6) * w1_6373);;
        if (u_5_8890 > 0.03) {
            self.f_L_BEAM_1111(&Arr::<f64>::of(vec![255.0, 232.0, 150.0]), u_5_8890, T_6359);
        }
        if (Q_6355.get(6) > 0.02) {
            self.f_L_SUN_1112(&S_6353, (Q_6355.get(6) * (((0.32 * w3_6358[0]) + (0.14 * w1_6373)) + (0.3 * wn_6372))));
        }
        u_6_8891 = ((Q_6355.get(1) * w3_6358[0]) * 0.3);;
        if (u_6_8891 > 0.01) {
            y_4_8914 = 24;;
            'l5: while (y_4_8914 < 50) {
                x_6_8910 = 0;;
                'l6: while (x_6_8910 < 128) {
                    'c6: {
                        q_4_8896 = self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_6_8910, y_4_8914)));;
                        if ((q_4_8896 < 0.95) || (q_4_8896 > 3.05)) {
                            break 'c6;
                        }
                        a_3_8904 = (1.0 - (m::abs((((x_6_8910 as f64) - ((((T_6359 * 5.0) + 20.0) % 190.0) - 30.0)) + (((y_4_8914 - 36) as f64) * 0.5))) / 17.0));;
                        if (a_3_8904 > 0.0) {
                            self.f_blend_1050((((y_4_8914 * 128) + x_6_8910) * 3), &Arr::<f64>::of(vec![255.0, 250.0, 226.0]), (u_6_8891 * m::min(1.0, (a_3_8904 * 2.0))));
                        }
                    }
                    x_6_8910 = x_6_8910 + 1;
                }
                y_4_8914 = y_4_8914 + 1;
            }
        }
        u_7_8892 = ((((((Q_6355.get(0) + (Q_6355.get(6) * 0.8)) + Q_6355.get(5)) + (Q_6355.get(9) * 0.7)) + Q_6355.get(3)) * w1_6373) * 0.3);;
        if (u_7_8892 > 0.02) {
            n_6370 = 0;;
            'l7: while (n_6370 < 3) {
                q_5_8897 = (Arr::<[f64; 3]>::of(vec![[31.0, 58.0, 5.0], [77.0, 58.0, 1.0], [99.0, 58.0, 15.0]])).get(n_6370);;
                i_4_8902 = 0;;
                'l8: while (i_4_8902 < 24) {
                    j_6362 = (-(q_5_8897[2]));;
                    'l9: while (j_6362 <= q_5_8897[2]) {
                        'c9: {
                            x_7_8911 = ((q_5_8897[0] + j_6362) + (i_4_8902 as f64));;
                            y_5_8915 = (q_5_8897[1] + (i64f(m::floor(((i_4_8902 as f64) * 0.16))) as f64));;
                            if (((x_7_8911 > 127.0) || (y_5_8915 > 63.0)) || !(self.g_GRM_5786.r().geti(self.g_B_4029.r().getif(self.f_pI_615_1(x_7_8911, y_5_8915))) != 0)) {
                                break 'c9;
                            }
                            if ((j_6362 > (-(q_5_8897[2]))) || (i_4_8902 == 0)) {
                                a_4_8905 = ((u_7_8892 * (1.0 - ((i_4_8902 as f64) / 26.0))) / (if (q_5_8897[2] > 3.0) { 5.0 } else { 1.6 }));;
                                o_6369 = (((y_5_8915 * 128.0) + x_7_8911) * 3.0);;
                                { let t0 = o_6369; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) * (1.0 - a_4_8905)); l_g_fb_5.setf(t0, t2);  };
                                { let t3 = (o_6369 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) * (1.0 - a_4_8905)); l_g_fb_5.setf(t3, t5);  };
                                { let t6 = (o_6369 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) * (1.0 - (a_4_8905 * 0.7))); l_g_fb_5.setf(t6, t8);  };
                            }
                        }
                        j_6362 = j_6362 + 1.0;
                    }
                    i_4_8902 = i_4_8902 + 1;
                }
                n_6370 = n_6370 + 1;
            }
        }
        u_8_8893 = (Q_6355.get(7) * w3_6358[0]);;
        if ((u_8_8893 > 0.02) && (u_8_8893 < 0.985)) {
            self.f_L_VEIL_1119(&M_6354, self.f_smooth01_150(u_8_8893, 0.0, 0.9));
        }
        if (Q_6355.get(7) > 0.02) {
            self.f_L_FOG_1113(&self.f_C_1(&self.f_PCOL_1049(Sym(180), &S_6353, w3_6358)), Q_6355.get(7), T_6359);
        }
        if !off_6374 {
            self.f_FLASH_1124(&S_6353, &M_6354, dt_6360, &Q_6355, w1_6373);
        }
        if tr(self.g_WET_5736.dg(self.g_WXN_4055.getf(S_6353.wi_.get()))) {
            if (P_6356.getf(S_6353.wi_.get()) > 0.5) {
                S_6353.wet_.set(true);;
            }
        } else {
            if (S_6353.wet_.get() && ((((P_6356.get(2) + P_6356.get(8)) + P_6356.get(9)) + P_6356.get(10)) < 0.15)) {
                S_6353.wet_.set(false);;
                if (((w3_6358[0] > 0.8) && ((S_6353.wi_.get() == 0.0) || ((S_6353.wi_.get() > 4.0) && (S_6353.wi_.get() < 7.0)))) && (S_6353.rbt_.get() < 0.0)) {
                    S_6353.rbt_.set(1e-7);;
                }
            }
        }
        q_6_8898 = ((S_6353.wet_.get() && (w3_6358[0] > 0.6)) || (S_6353.rbt_.get() >= 0.0));;
        {  let t9 = self.f_ap_1043_1(S_6353.sunk_.get(), (if q_6_8898 { 1 } else { 0 }), (dt_6360 / ((if q_6_8898 { 3 } else { 14 }) as f64))); S_6353.sunk_.set(t9); };
        if (S_6353.rbt_.get() >= 0.0) {
            {  let t10 = S_6353.rbt_.get(); let t11 = (t10 + dt_6360); S_6353.rbt_.set(t11);  };
            q_7_8899 = (!(((S_6353.wi_.get() == 0.0) || (S_6353.wi_.get() == 5.0)) || (S_6353.wi_.get() == 6.0)) || (w3_6358[0] < 0.7));;
            if q_7_8899 {
                S_6353.rbv_.set(m::max(0.0, (S_6353.rbv_.get() - (dt_6360 * 0.2))));;
            } else {
                {  let t12 = m::min((S_6353.rbv_.get() + (dt_6360 * 0.18)), (self.f_smooth01_150(S_6353.rbt_.get(), 0.0, 6.0) * (1.0 - self.f_smooth01_150(S_6353.rbt_.get(), 80.0, 90.0)))); S_6353.rbv_.set(t12); };
            }
            if ((S_6353.rbt_.get() > 91.0) || (q_7_8899 && (S_6353.rbv_.get() <= 0.0))) {
                S_6353.rbt_.set(-1.0);;
                S_6353.rbv_.set(0.0);;
            } else {
                self.f_L_BOW_1117(S_6353.rbv_.get());
            }
        }
        self.f_FIRELIGHT_1128(&k_6352, &S_6353, &M_6354, w3_6358, &Q_6355);
        self.f_STEAMS_1129(&k_6352, &S_6353, &M_6354, dk_6371, &Q_6355);
        self.f_SPARKS_1130(&k_6352, &S_6353, &Q_6355);
        self.f_FALL_1132(&k_6352, &S_6353, &M_6354, dk_6371);
    }

    fn f_anon_1076(&self, k_6005: &R<S12>, S_6006: &R<S8>, M_6007: &R<S28>) {
        self.f_POST_1127(&k_6005, &S_6006, &M_6007);
    }

    fn f_splashes_647(&self, k_4436: &R<S12>, S_4437: &R<S8>, M_4438: &R<S28>, def_4439: &R<S19>) {
        let mut L_4440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_4441: i64 = 0;
        let mut q_4442: Arr<f64> = <Arr<f64>>::u();
        let mut a_4443: f64 = f64::NAN;
        let mut r_4444: f64 = f64::NAN;
        let mut t_4445: i64 = 0;
        let mut q_3_7984: R<S20> = <R<S20>>::u();
        let mut r_2_7986: i64 = 0;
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
                q_3_7984 = S_4437.sp_.r().get(i_4441);;
                {  let t6 = q_3_7984.a_.get(); let t7 = (t6 + k_4436.dt_.get()); q_3_7984.a_.set(t7);  };
                if (q_3_7984.a_.get() > 0.85) {
                    let _ = S_4437.sp_.r().splice((i_4441 as f64), 1.0, vec![]);
                    break 'c2;
                }
                a_4443 = (1.0 - (q_3_7984.a_.get() / 0.85));;
                if tr(q_3_7984.w_.get()) {
                    r_4444 = (1.0 + (q_3_7984.a_.get() * 6.0));;
                    t_4445 = 0;
                    'l3: while (t_4445 < 14) {
                        self.f_pm_625_1((q_3_7984.x_.get() + (m::cos((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444)), (q_3_7984.y_.get() + ((m::sin((((t_4445 as f64) * 6.283185307179586) / 14.0)) * r_4444) * 0.38)), M_4438.d[92].get(), &Arr::of(vec![255.0, 255.0, 255.0]), (a_4443 * 0.85));
                        t_4445 = t_4445 + 1;
                    }
                } else {
                    r_2_7986 = i64f(m::round((q_3_7984.a_.get() * 4.0)));;
                    self.f_pd2_648_3(((q_3_7984.x_.get() - 1.0) - (r_2_7986 as f64)), ((q_3_7984.y_.get() - 2.0) + ((if (r_2_7986 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_3(((q_3_7984.x_.get() + 1.0) + (r_2_7986 as f64)), ((q_3_7984.y_.get() - 2.0) + ((if (r_2_7986 > 1) { 1 } else { 0 }) as f64)), 99, [255.0, 255.0, 255.0], (a_4443 * 0.9));
                    self.f_pd2_648_3(q_3_7984.x_.get(), (q_3_7984.y_.get() - 1.0), 99, [230.0, 240.0, 255.0], (a_4443 * 0.8));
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
        let mut hi_2_7970: Arr<f64> = <Arr<f64>>::u();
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
            hi_2_7970 = self.f_C_1(&hi_4424);;
            i_4412 = (-8);;
            'l2: while (i_4412 < 26) {
                j_4413 = 0;;
                'l3: while (j_4413 < 5) {
                    'c3: {
                        u_4417 = (((((S_4406.rf_.get() * sp_4421) + ((j_4413 * P_4420) as f64)) + ((self.f_hsh_84_1((((i_4412 as f64) * 3.7) + ((l_4414 * 9) as f64))) * (P_4420 as f64)) * 0.4)) + ((i_4412 as f64) * 6.1)) % ((P_4420 * 5) as f64));;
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
                            self.f_pd2_648_1(((x_4415 - (sl_4410 * (q_4426 as f64))) + 1.0), (y_4416 - (q_4426 as f64)), dl_4422, &sh_4425, (a_4423 * 0.38));
                            self.f_pd2_648_1((x_4415 - (sl_4410 * (q_4426 as f64))), (y_4416 - (q_4426 as f64)), dl_4422, &hi_2_7970, (a_4423 * (if (q_4426 == (L_4418 - 1)) { 0.6 } else { 1.0 })));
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
            self.f_pd2_648_2(x_4433, q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
            if (q_4432.d_.get() > 0.45) {
                self.f_pd2_648_2((x_4433 + 1.0), q_4432.y_.get(), dl_4434, [255.0, 255.0, 255.0], a_4435);
                self.f_pd2_648_2(x_4433, (q_4432.y_.get() + 1.0), dl_4434, [242.0, 246.0, 255.0], a_4435);
                self.f_pd2_648_2((x_4433 + 1.0), (q_4432.y_.get() + 1.0), dl_4434, [212.0, 222.0, 240.0], a_4435);
            }
            i_4431 = i_4431 + 1;
        }
    }

    fn f_frame_1054(&self, c_5908: &R<S9>, o_5909: &R<S0>) {
        let l_g_PQ9_5901 = self.g_PQ9_5901.sl();
        let l_g_PK9_5900 = self.g_PK9_5900.sl();
        let l_g_LUT_5891 = self.g_LUT_5891.sl();
        let l_g_RIM_5892 = self.g_RIM_5892.sl();
        let l_g_SNO_5893 = self.g_SNO_5893.sl();
        let l_g_NC_5896 = self.g_NC_5896.sl();
        let l_g_GM_5898 = self.g_GM_5898.sl();
        let l_g_D_5886 = self.g_D_5886.sl();
        let l_g_EM_5894 = self.g_EM_5894.sl();
        let l_g_DN_5887 = self.g_DN_5887.sl();
        let l_g_NS_5895 = self.g_NS_5895.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_5910: R<S12> = <R<S12>>::u();
        let mut x0_5911: Sym = Sym(0);
        let mut S_5912: R<S8> = <R<S8>>::u();
        let mut dt_5913: f64 = f64::NAN;
        let mut x_5914: i64 = 0;
        let mut y_5915: i64 = 0;
        let mut i_5916: i64 = 0;
        let mut j_5917: i64 = 0;
        let mut e1_5918: f64 = f64::NAN;
        let mut wd_5919: f64 = f64::NAN;
        let mut wn_5920: f64 = f64::NAN;
        let mut w3_5921: [f64; 3] = <[f64; 3]>::u();
        let mut ew_5922: f64 = f64::NAN;
        let mut wi_5923: i64 = 0;
        let mut G_5924: R<S13> = <R<S13>>::u();
        let mut gc_5925: Arr<f64> = <Arr<f64>>::u();
        let mut gsr_5926: f64 = f64::NAN;
        let mut vg_5927: f64 = f64::NAN;
        let mut back_5928: Arr<f64> = <Arr<f64>>::u();
        let mut cl_5929: f64 = f64::NAN;
        let mut wr_5930: f64 = f64::NAN;
        let mut st_5931: f64 = f64::NAN;
        let mut sno_5932: f64 = f64::NAN;
        let mut wash_5933: Arr<f64> = <Arr<f64>>::u();
        let mut nt_5934: f64 = f64::NAN;
        let mut fl_5935: f64 = f64::NAN;
        let mut pa_5936: bool = false;
        let mut ph_5937: i64 = 0;
        let mut ck_5938: bool = false;
        let mut q_5939: R<S14> = <R<S14>>::u();
        let mut op_5940: R<S15> = <R<S15>>::u();
        let mut col_5941: Arr<f64> = <Arr<f64>>::u();
        let mut dd_5942: f64 = f64::NAN;
        let mut resp_5943: f64 = f64::NAN;
        let mut g1_5944: f64 = f64::NAN;
        let mut u_5945: f64 = f64::NAN;
        let mut v_5946: f64 = f64::NAN;
        let mut a_5947: f64 = f64::NAN;
        let mut p_5948: i64 = 0;
        let mut rm_5949: f64 = f64::NAN;
        let mut sn_5950: Arr<f64> = <Arr<f64>>::u();
        let mut gx_5951: f64 = f64::NAN;
        let mut gy_5952: f64 = f64::NAN;
        let mut key_5953: i64 = 0;
        let mut ss_5954: f64 = f64::NAN;
        let mut ez_5955: f64 = f64::NAN;
        let mut eg_5956: f64 = f64::NAN;
        let mut s0b_5957: f64 = f64::NAN;
        let mut rk_5958: f64 = f64::NAN;
        let mut tr_5959: [f64; 3] = <[f64; 3]>::u();
        let mut s0_5960: f64 = f64::NAN;
        let mut s1_5961: f64 = f64::NAN;
        let mut s2_5962: f64 = f64::NAN;
        let mut sa_5963: f64 = f64::NAN;
        let mut Z_5964: Ta<u8> = <Ta<u8>>::u();
        let mut m_5965: i64 = 0;
        let mut d_5966: f64 = f64::NAN;
        let mut s_5967: f64 = f64::NAN;
        let mut r_5968: f64 = f64::NAN;
        let mut g_5969: f64 = f64::NAN;
        let mut b_5970: f64 = f64::NAN;
        let mut u1_5971: f64 = f64::NAN;
        let mut l1_5972: f64 = f64::NAN;
        let mut o_2_8663: i64 = 0;
        let mut x0_3_8665: f64 = f64::NAN;
        let mut i_2_8666: i64 = 0;
        let mut i_3_8667: i64 = 0;
        let mut i_4_8668: i64 = 0;
        let mut i_5_8669: i64 = 0;
        let mut i_6_8670: i64 = 0;
        let mut i_7_8671: f64 = f64::NAN;
        let mut i_8_8672: i64 = 0;
        let mut i_9_8673: i64 = 0;
        let mut i_10_8674: i64 = 0;
        let mut i_11_8675: i64 = 0;
        let mut wash_2_8676: Arr<f64> = <Arr<f64>>::u();
        let mut col_2_8679: Arr<f64> = <Arr<f64>>::u();
        let mut col_3_8680: Arr<f64> = <Arr<f64>>::u();
        let mut col_4_8681: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_8687: f64 = f64::NAN;
        let mut j_4_8688: i64 = 0;
        let mut p_3_8693: i64 = 0;
        let mut p_4_8694: f64 = f64::NAN;
        let mut p_5_8695: f64 = f64::NAN;
        let mut x_3_8697: i64 = 0;
        let mut x_4_8698: i64 = 0;
        let mut x_5_8699: i64 = 0;
        let mut y_3_8703: i64 = 0;
        let mut y_4_8704: i64 = 0;
        let mut s_3_8713: f64 = f64::NAN;
        let mut s_4_8714: i64 = 0;
        k_5910 = self.f_wk_88(&c_5908, &o_5909);
        if (self.g_def_5882.pal_.get().some() && o_5909.page_.get().some()) {
            x0_5911 = o_5909.page_.get();;
            k_5910.storm_.set((x0_5911 == Sym(134)));;
            k_5910.snow_.set((x0_5911 == Sym(135)));;
            k_5910.rain_.set((((((x0_5911 == Sym(133)) || (x0_5911 == Sym(134))) || (x0_5911 == Sym(137))) || (x0_5911 == Sym(138))) || (x0_5911 == Sym(139))));;
        }
        S_5912 = c_5908.st_.r().pc_.get();
        dt_5913 = k_5910.dt_.get();
        self.g_DD_4030.set(self.g_D_5886.clone());;
        if !S_5912.clone().some() {
            S_5912 = { let t0 = c_5908.st_.get(); let t1 = { let t2: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t3: Ta<u8> = Ta::<u8>::new(((136 * 72) as f64)); let t4: f64 = ((if k_5910.lights_.get() { 1 } else { 0 }) as f64); let t5: f64 = ((if k_5910.cloudy_.get() { 1 } else { 0 }) as f64); let t6: f64 = ((if k_5910.storm_.get() { 1 } else { 0 }) as f64); let t7: f64 = ((if k_5910.rain_.get() { 1 } else { 0 }) as f64); let t8: f64 = ((if k_5910.snow_.get() { 1 } else { 0 }) as f64); let t9: f64 = 0.0; let t10: f64 = self.f_rR_135_0(0, 60); let t11: f64 = self.f_rR_135_0(0, 190); let t12: f64 = 0.0; let t13: f64 = k_5910.haze_.get(); let t14: f64 = 0.0; let t15: f64 = 0.0; let t16: f64 = 14.0; let t17: f64 = 0.0; let t19: [f64; 2] = ({ let t18 = self.g_def_5882.bolts_.get(); if t18.some() { t18 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0]]) } }).get(0); let t20: Arr<R<S20>> = Arr::<R<S20>>::of(vec![]); let t21: f64 = 0.0; let t22: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); R::new(S8 { k0_: JC::new(<R<S12>>::u()), wi_: Cell::new(f64::NAN), H_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S22>>>::u()), hs_: JC::new(<Arr<R<S23>>>::u()), fk2_: JC::new(<Arr<R<S24>>>::u()), sp2_: JC::new(<Arr<R<S25>>>::u()), em_: JC::new(<Arr<R<S26>>>::u()), hp_: JC::new(<Arr<[f64; 3]>>::u()), Ld_: JC::new(<Arr<f64>>::u()), Gd_: JC::new(<Arr<f64>>::u()), P_: JC::new(<Arr<f64>>::u()), G_: JC::new(<Arr<f64>>::u()), lm_: Cell::new(f64::NAN), fi_: Cell::new(f64::NAN), smo_: Cell::new(f64::NAN), wd_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), lft_: Cell::new(f64::NAN), lfi_: Cell::new(f64::NAN), rbt_: Cell::new(f64::NAN), rbv_: Cell::new(f64::NAN), wet_: Cell::new(false), sunk_: Cell::new(f64::NAN), sno_: Cell::new(f64::NAN), fz_: Cell::new(f64::NAN), sa2_: Cell::new(f64::NAN), bg_: Cell::new(t16), mi_: Cell::new(f64::NAN), ea_: Cell::new(f64::NAN), ss_: Cell::new(f64::NAN), lt_: Cell::new(f64::NAN), flr_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), gu_: Cell::new(f64::NAN), gus_: Cell::new(f64::NAN), trx_: Cell::new(f64::NAN), bo2_: Cell::new(f64::NAN), bot_: Cell::new(f64::NAN), lid_: Cell::new(f64::NAN), swg_: Cell::new(f64::NAN), sli_: Cell::new(f64::NAN), tsn_: Cell::new(f64::NAN), bou_: Cell::new(f64::NAN), fx_: Cell::new(f64::NAN), fxd_: Cell::new(f64::NAN), fxt_: Cell::new(f64::NAN), fxs_: Cell::new(f64::NAN), fxm_: Cell::new(f64::NAN), fxl_: Cell::new(f64::NAN), stm_: Cell::new(f64::NAN), puf_: Cell::new(f64::NAN), W_: JC::new(<Arr<f64>>::u()), T_: Cell::new(t9), wr_: Cell::new(t7), dfa_: Cell::new(f64::NAN), wv_: Cell::new(t12), lx_: Cell::new(f64::NAN), kx_: Cell::new(f64::NAN), cl_: Cell::new(t5), sfr_: JC::new(<R<S27>>::u()), anyf_: Cell::new(false), base_: JC::new(t2), buf_: JC::new(t3), la_: Cell::new(t4), st_: Cell::new(t6), sn_: Cell::new(t8), dr_: Cell::new(t10), cx_: Cell::new(t11), hz_: Cell::new(t13), bo_: Cell::new(t14), bt_: Cell::new(t15), bi_: Cell::new(t17), bp_: Cell::new(t19), sp_: JC::new(t20), rf_: Cell::new(t21), fk_: JC::new(t22), page_: Cell::new(Sym(0)), wy_: Cell::new(false), W1_: JC::new(<Arr<f64>>::u()), e2_: Cell::new(f64::NAN), e3_: Cell::new(f64::NAN), k_: JC::new(<R<S12>>::u()), M_: JC::new(<R<S28>>::u()) }) }; t0.pc_.set(t1.clone()); t1 };;
            self.g_B_4029.set(S_5912.base_.get());;
            S_5912.k0_.set(k_5910.clone());;
            S_5912.W_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]));;
            S_5912.page_.set(o_5909.page_.get());;
            S_5912.wy_.set((o_5909.wind_.get() >= 18.0));;
            {  let t23 = (self.f_wxi_638(&k_5910, &S_5912) as f64); S_5912.wi_.set(t23); };
            S_5912.W_.r().setf(S_5912.wi_.get(), 1.0);;
            {  let t24 = S_5912.W_.r().slice(f64::NAN, f64::NAN); S_5912.W1_.set(t24); };
            {  let t25 = {  let t26 = k_5910.el_.get(); S_5912.e3_.set(t26); t26 }; S_5912.e2_.set(t25); };
            self.f_anon_1055(&self.g_M_5885);
            if self.g_def_5882.init_.get().some() {
                self.f_anon_1064(&S_5912);
            }
        }
        e1_5918 = (1.0 - m::exp(((-dt_5913) * (if self.g_def_5882.pal_.get().some() { 0.4 } else { 1.2 }))));
        {  let t27 = S_5912.T_.get(); let t28 = (t27 + dt_5913); S_5912.T_.set(t28);  };
        {  let t29 = S_5912.dr_.get(); let t30 = (t29 + (dt_5913 * (0.8 + (k_5910.wf_.get() * 9.0)))); S_5912.dr_.set(t30);  };
        {  let t31 = S_5912.wv_.get(); let t32 = (t31 + (dt_5913 * (1.6 + (k_5910.wf_.get() * 5.0)))); S_5912.wv_.set(t32);  };
        {  let t33 = S_5912.cx_.get(); let t34 = (t33 + (dt_5913 * (2.6 + (k_5910.wf_.get() * 9.0)))); S_5912.cx_.set(t34);  };
        {  let t35 = S_5912.la_.get(); let t36 = (t35 + ((((if (k_5910.lights_.get() || k_5910.rain_.get()) { 1 } else { 0 }) as f64) - S_5912.la_.get()) * e1_5918)); S_5912.la_.set(t36);  };
        {  let t37 = S_5912.wr_.get(); let t38 = (t37 + ((((if k_5910.rain_.get() { 1 } else { 0 }) as f64) - S_5912.wr_.get()) * e1_5918)); S_5912.wr_.set(t38);  };
        {  let t39 = S_5912.sn_.get(); let t40 = (t39 + ((((if k_5910.snow_.get() { 1 } else { 0 }) as f64) - S_5912.sn_.get()) * e1_5918)); S_5912.sn_.set(t40);  };
        {  let t41 = S_5912.cl_.get(); let t42 = (t41 + ((((if k_5910.cloudy_.get() { 1 } else { 0 }) as f64) - S_5912.cl_.get()) * e1_5918)); S_5912.cl_.set(t42);  };
        {  let t43 = S_5912.st_.get(); let t44 = (t43 + ((((if k_5910.storm_.get() { 1 } else { 0 }) as f64) - S_5912.st_.get()) * e1_5918)); S_5912.st_.set(t44);  };
        {  let t45 = S_5912.hz_.get(); let t46 = (t45 + ((k_5910.haze_.get() - S_5912.hz_.get()) * e1_5918)); S_5912.hz_.set(t46);  };
        if self.g_def_5882.pal_.get().some() {
            x0_3_8665 = (1.0 - m::exp(((-dt_5913) * 0.42)));;
            {  let t47 = S_5912.e3_.get(); let t48 = (t47 + ((k_5910.el_.get() - S_5912.e3_.get()) * x0_3_8665)); S_5912.e3_.set(t48);  };
            {  let t49 = S_5912.e2_.get(); let t50 = (t49 + ((S_5912.e3_.get() - S_5912.e2_.get()) * x0_3_8665)); S_5912.e2_.set(t50);  };
            k_5910.el_.set(S_5912.e2_.get());;
        }
        wd_5919 = self.f_clamp_2_0(((k_5910.el_.get() - 0.12) / 0.6), 0, 1);
        wn_5920 = self.f_clamp_2_0(((0.12 - k_5910.el_.get()) / 0.5), 0, 1);
        w3_5921 = [wd_5919, ((1.0 - wd_5919) - wn_5920), wn_5920];
        {  let t51 = S_5912.bt_.get(); let t52 = (t51 + dt_5913); S_5912.bt_.set(t52);  };
        if (S_5912.bt_.get() > S_5912.bg_.get()) {
            S_5912.bt_.set(0.0);;
            {  let t53 = self.f_rR_135_0(12, 20); S_5912.bg_.set(t53); };
            {  let t54 = S_5912.bi_.get(); let n_ = t54 + 1.0; S_5912.bi_.set(n_);  };
            S_5912.bp_.set(({ let t56 = self.g_def_5882.bolts_.get(); if t56.some() { t56 } else { Arr::<[f64; 2]>::of(vec![[44.0, 14.0], [90.0, 12.0]]) } }).getf((S_5912.bi_.get() % (({ let t55 = self.g_def_5882.bolts_.get(); if t55.some() { t55 } else { Arr::<[f64; 2]>::of(vec![<[f64; 2]>::u(), <[f64; 2]>::u()]) } }).len() as f64))));;
        }
        {  let t57 = ((S_5912.st_.get() * self.f_smooth01_150(S_5912.bt_.get(), 0.4, 1.6)) * (1.0 - self.f_smooth01_150(S_5912.bt_.get(), 2.4, 4.2))); S_5912.bo_.set(t57); };
        ew_5922 = (1.0 - m::exp(((-dt_5913) * 0.55)));
        S_5912.page_.set(o_5909.page_.get());;
        if (o_5909.wind_.get() >= 20.0) {
            S_5912.wy_.set(true);;
        } else {
            if (o_5909.wind_.get() < 16.0) {
                S_5912.wy_.set(false);;
            }
        }
        wi_5923 = i64f({  let t58 = (self.f_wxi_638(&k_5910, &S_5912) as f64); S_5912.wi_.set(t58); t58 });;
        i_5916 = 0;;
        'l1: while (i_5916 < 12) {
            { let t59 = S_5912.W1_.get(); let t60 = i_5916; let t61 = t59.get(t60); let t62 = (t61 + ((((if (i_5916 == wi_5923) { 1 } else { 0 }) as f64) - S_5912.W1_.r().get(i_5916)) * ew_5922)); t59.set(t60, t62);  };
            { let t63 = S_5912.W_.get(); let t64 = i_5916; let t65 = t63.get(t64); let t66 = (t65 + ((S_5912.W1_.r().get(i_5916) - S_5912.W_.r().get(i_5916)) * ew_5922)); t63.set(t64, t66);  };
            i_5916 = i_5916 + 1;
        }
        k_5910.w3_.set(w3_5921);;
        S_5912.k_.set(k_5910.clone());;
        S_5912.M_.set(self.g_M_5885.clone());;
        k_5910.la_.set(S_5912.la_.get());;
        G_5924 = (if self.g_def_5882.gl_.get().some() { self.f_glowOf_640(&self.g_def_5882.gl_.get(), &S_5912.W_.get(), w3_5921) } else { self.g_def_5882.glow_.get() });
        gc_5925 = self.f_m3_628(&G_5924.c_.get(), w3_5921);
        gsr_5926 = self.f_n3_629(&G_5924.s_.get(), w3_5921);
        vg_5927 = self.f_n3_629(&{ let t67 = G_5924.v_.get(); if t67.some() { t67 } else { Arr::<f64>::of(vec![0.94, 0.8, 0.62]) } }, w3_5921);
        back_5928 = self.f_m3_628(&{ let t68 = (self.g_def_5882.mats_.r().dg(self.g_names_5883.get(0))); Arr::of(vec![t68._1_.get(), t68._2_.get(), t68._3_.get()]) }, w3_5921);
        cl_5929 = S_5912.cl_.get();
        wr_5930 = S_5912.wr_.get();
        st_5931 = S_5912.st_.get();
        sno_5932 = S_5912.sn_.get();
        wash_5933 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&Arr::of(vec![166.0, 179.0, 204.0]), &{ let t69 = { let t70 = self.g_def_5882.wo_.get(); if t70.some() { t70 } else { self.g_def_5882.wc_.get() } }; if t69.some() { t69 } else { Arr::of(vec![147.0, 160.0, 184.0]) } }, { let t71 = self.g_def_5882.wm_.get(); if tr(t71) { t71 } else { 0.22 } }), &Arr::of(vec![92.0, 105.0, 143.0]), ((0.4 * wr_5930) + (0.4 * st_5931))), &Arr::of(vec![226.0, 232.0, 244.0]), (sno_5932 * 0.45));
        nt_5934 = self.f_clamp_2_0((wn_5920 + (w3_5921[1] * 0.35)), 0, 1);
        if tr(self.g_def_5882.wk_.get()) {
            wash_5933 = self.f_mix_4(&wash_5933, &self.g_def_5882.wo_.get(), (self.g_def_5882.wk_.get() * (1.0 - (sno_5932 * 0.6))));;
        }
        wash_2_8676 = self.f_mix_4(&wash_5933, &self.f_mix_4(&{ let t72 = self.g_def_5882.wn_.get(); if t72.some() { t72 } else { Arr::of(vec![57.0, 68.0, 122.0]) } }, &Arr::of(vec![30.0, 38.0, 80.0]), ((0.3 * wr_5930) + (0.2 * st_5931))), nt_5934);;
        S_5912.fz_.set(({ let t73 = S_5912.fz_.get(); if tr(t73) { t73 } else { 0.0 } } + ((k_5910.fl_.get() - { let t74 = S_5912.fz_.get(); if tr(t74) { t74 } else { 0.0 } }) * (1.0 - m::exp(((-dt_5913) * 2.6))))));;
        fl_5935 = (S_5912.fz_.get() * 0.42);
        pa_5936 = (!self.g_def_5882.pal_.get().some() || !(self.g_pkS_5902.get().same(&S_5912.clone())));
        ph_5937 = 0;
        ck_5938 = pa_5936;
        if !pa_5936 {
            self.g_pkH_5903.set(((self.g_pkH_5903.get() + 1) % 4));;
            ph_5937 = self.g_pkH_5903.get();;
        }
        if self.g_def_5882.pal_.get().some() {
            i_2_8666 = 0;;
            'l2: while (i_2_8666 < 12) {
                l_g_PQ9_5901.seti(i_2_8666, i64f(m::round((S_5912.W_.r().get(i_2_8666) * 500.0))));;
                i_2_8666 = i_2_8666 + 1;
            }
            i_3_8667 = 0;;
            'l3: while (i_3_8667 < 3) {
                l_g_PQ9_5901.seti((12 + i_3_8667), i64f(m::round((vg(&w3_5921, i_3_8667) * 500.0))));;
                i_3_8667 = i_3_8667 + 1;
            }
            l_g_PQ9_5901.seti(15, i64f(m::round((S_5912.hz_.get() * 500.0))));;
            l_g_PQ9_5901.seti(16, i64f(m::round((S_5912.la_.get() * 500.0))));;
            l_g_PQ9_5901.seti(17, i64f(m::round((S_5912.wr_.get() * 500.0))));;
            l_g_PQ9_5901.seti(18, i64f(m::round(({ let t75 = S_5912.lm_.get(); if tr(t75) { t75 } else { 0.0 } } * 500.0))));;
            if !pa_5936 {
                i_4_8668 = 0;;
                'l4: while (i_4_8668 < 19) {
                    if !same(l_g_PK9_5900.get(((ph_5937 * 19) + i_4_8668)), l_g_PQ9_5901.get(i_4_8668)) {
                        ck_5938 = true;;
                    }
                    i_4_8668 = i_4_8668 + 1;
                }
            }
            if ck_5938 {
                i_5_8669 = 0;;
                'l5: while (i_5_8669 < 76) {
                    if (pa_5936 || (i64f(m::floor(((i_5_8669 as f64) / 19.0))) == ph_5937)) {
                        l_g_PK9_5900.set(i_5_8669, l_g_PQ9_5901.get((i_5_8669 % 19)));;
                    }
                    i_5_8669 = i_5_8669 + 1;
                }
            }
        }
        if ck_5938 {
            self.g_pkS_5902.set(S_5912.clone());; i_6_8670 = ph_5937;;
            'l6: while (i_6_8670 < 89) {
                q_5939 = self.g_def_5882.mats_.r().dg(self.g_names_5883.get(i_6_8670));
                op_5940 = { let t76 = q_5939._4_.get(); if t76.some() { t76 } else { R::new(S15 { g_: Cell::new(f64::NAN), nc_: Cell::new(f64::NAN), nr_: Cell::new(f64::NAN), ns_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN), lm_: JC::new(<Arr<Arr<f64>>>::u()), off_: JC::new(<Arr<Arr<f64>>>::u()), bank_: Cell::new(f64::NAN), blt_: Cell::new(f64::NAN) }) } };
                col_5941 = self.f_m3_628(&Arr::<Arr<f64>>::of(vec![q_5939._1_.get(), q_5939._2_.get(), q_5939._3_.get()]), w3_5921);
                dd_5942 = (1.0 - (q_5939._0_.get() / 5.76));
                resp_5943 = (if (op_5940.g_.get().is_nan()) { (0.1 + ((0.9 * dd_5942) * dd_5942)) } else { op_5940.g_.get() });
                if self.g_def_5882.pal_.get().some() {
                    col_5941 = self.f_palOf_639(&self.g_def_5882.pal_.get(), self.g_names_5883.get(i_6_8670), &q_5939, &S_5912.W_.get(), w3_5921);;
                }
                if op_5940.lm_.get().some() {
                    col_5941 = self.f_mix_4(&col_5941, &self.f_m3_628(&op_5940.lm_.get(), w3_5921), S_5912.lm_.get());;
                }
                if op_5940.off_.get().some() {
                    col_5941 = self.f_mix_4(&self.f_m3_628(&op_5940.off_.get(), w3_5921), &col_5941, S_5912.la_.get());;
                }
                if tr(op_5940.bank_.get()) {
                    col_2_8679 = self.f_mix_4(&col_5941, &Arr::of(vec![238.0, 242.0, 250.0]), (sno_5932 * (0.42 - (0.27 * wn_5920))));;
                    col_5941 = self.f_mix_4(&self.f_scl_5(&col_2_8679, ((1.0 - (0.13 * wr_5930)) - (0.17 * st_5931))), &wash_2_8676, 0.12);;
                } else {
                    if tr(op_5940.blt_.get()) {
                        col_5941 = self.f_mix_4(&Arr::of(vec![168.0, 164.0, 216.0]), &col_5941, m::min(1.0, (S_5912.bo_.get() * 1.3)));;
                    } else {
                        if (!tr(op_5940.e_.get()) && !self.g_def_5882.pal_.get().some()) {
                            col_3_8680 = self.f_mix_4(&col_5941, &wash_2_8676, m::min(0.85, (cl_5929 * (((((0.34 + (0.13 * wr_5930)) + (0.09 * st_5931)) * ({ let t77 = self.g_def_5882.wf_.get(); if tr(t77) { t77 } else { 0.28 } } + ((1.1 - { let t78 = self.g_def_5882.wf_.get(); if tr(t78) { t78 } else { 0.28 } }) * dd_5942))) * (if (op_5940.g_.get() == 0.0) { 0.3 } else { 1.0 })) + (if (i_6_8670 != 0) { 0.0 } else { 0.3 })))));;
                            col_5941 = self.f_scl_5(&col_3_8680, (1.0 - ((((0.05 * cl_5929) + (0.09 * wr_5930)) + (0.12 * st_5931)) * (if (op_5940.g_.get() == 0.0) { 0.45 } else { 1.0 }))));;
                        }
                    }
                }
                col_4_8681 = self.f_mix_4(&col_5941, &back_5928, (if tr(op_5940.e_.get()) { 0.0 } else { ((S_5912.hz_.get() * 0.55) * (if (i_6_8670 != 0) { (0.35 + (0.65 * dd_5942)) } else { 0.0 })) }));;
                if ((fl_5935 > 0.004) && !self.g_def_5882.pal_.get().some()) {
                    col_4_8681 = self.f_mix_4(&col_4_8681, &Arr::of(vec![238.0, 240.0, 255.0]), (fl_5935 * (0.15 + (0.85 * dd_5942))));;
                }
                g1_5944 = ((gsr_5926 * resp_5943) * (if self.g_def_5882.pal_.get().some() { (if (i_6_8670 != 0) { ((1.0 - (0.75 * w3_5921[1])) - (0.45 * w3_5921[2])) } else { 1.0 }) } else { ((1.0 - (0.72 * cl_5929)) - (0.1 * st_5931)) }));
                j_5917 = 0;;
                'l7: while (j_5917 < 32) {
                    u_5945 = ((j_5917 as f64) / ((32 - 1) as f64));
                    v_5946 = (if (tr(op_5940.e_.get()) || tr(op_5940.ns_.get())) { 1.0 } else { (vg_5927 + ((1.0 - vg_5927) * m::min(1.0, (u_5945 * 1.6)))) });
                    a_5947 = (((g1_5944 * u_5945) * u_5945) * (3.0 - (2.0 * u_5945)));
                    p_5948 = (((i_6_8670 * 32) + j_5917) * 3);
                    x_5914 = 0;;
                    'l8: while (x_5914 < 3) {
                        l_g_LUT_5891.set((p_5948 + x_5914), (((col_4_8681.get(x_5914) * v_5946) * (1.0 - a_5947)) + (gc_5925.get(x_5914) * a_5947)));;
                        x_5914 = x_5914 + 1;
                    }
                    j_5917 = j_5917 + 1;
                }
                rm_5949 = (self.f_n3_629(&Arr::<f64>::of(vec![0.42, 0.36, 0.22]), w3_5921) * (1.0 - (0.3 * wr_5930)));
                sn_5950 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &col_4_8681, (0.12 + (0.42 * wn_5920)));
                x_3_8697 = 0;;
                'l9: while (x_3_8697 < 3) {
                    l_g_RIM_5892.set(((i_6_8670 * 3) + x_3_8697), ((if (x_3_8697 == 0) { 255.0 } else { ((gc_5925.get(x_3_8697) * 0.5) + 127.0) }) * rm_5949));;
                    l_g_SNO_5893.set(((i_6_8670 * 3) + x_3_8697), sn_5950.get(x_3_8697));;
                    x_3_8697 = x_3_8697 + 1;
                }
                if tr(op_5940.nr_.get()) {
                    l_g_RIM_5892.seti((i_6_8670 * 3), (-1));;
                }
                if tr(op_5940.nc_.get()) {
                    l_g_NC_5896.seti(i_6_8670, 1);;
                }
                i_6_8670 = (i_6_8670 + (if pa_5936 { 1 } else { 4 }));;
            }
        }
        gx_5951 = G_5924.x_.get();
        gy_5952 = G_5924.y_.get();
        key_5953 = ((((i64f(m::round((gx_5951 * 4.0))) * 8192) + i64f(m::round((gy_5952 * 4.0)))) * 8192) + i64f(m::round(G_5924.r_.get())));
        if ((key_5953 as f64) != self.g_gkey_5899.get()) {
            self.g_gkey_5899.set((key_5953 as f64));;
            y_5915 = 0;;
            'l10: while (y_5915 < 64) {
                x_4_8698 = 0;;
                'l11: while (x_4_8698 < 128) {
                    i_7_8671 = (((x_4_8698 as f64) - gx_5951) / G_5924.r_.get());;
                    j_3_8687 = (((y_5915 as f64) - gy_5952) / (G_5924.r_.get() * { let t79 = G_5924.sq_.get(); if tr(t79) { t79 } else { 0.8 } }));;
                    l_g_GM_5898.seti(((y_5915 * 128) + x_4_8698), (if (((i_7_8671 * i_7_8671) + (j_3_8687 * j_3_8687)) >= 1.0) { 0 } else { i64f(m::round(((1.0 - m::sqrt(((i_7_8671 * i_7_8671) + (j_3_8687 * j_3_8687)))) * ((32 - 1) as f64)))) }));;
                    x_4_8698 = x_4_8698 + 1;
                }
                y_5915 = y_5915 + 1;
            }
        }
        self.g_B_4029.set(S_5912.buf_.get());;
        self.g_B_4029.r().put(&S_5912.base_.r(), f64::NAN);
        if !self.g_def_5882.noBank_.get() {
            self.f_bank_633(&k_5910, &S_5912, &self.g_M_5885, &self.g_def_5882);
        }
        if self.g_def_5882.dyn__.get().some() {
            self.f_anon_1075(&k_5910, &S_5912, &self.g_M_5885);
        }
        y_3_8703 = 0;;
        'l12: while (y_3_8703 < 64) {
            i_8_8672 = self.f_pI_615_0(0, y_3_8703);;
            { let t86 = self.g_B_4029.get(); let t87 = (i_8_8672 - 1); let t88 = { let t83 = self.g_B_4029.get(); let t84 = (i_8_8672 - 2); let t85 = { let t80 = self.g_B_4029.get(); let t81 = (i_8_8672 - 3); let t82 = self.g_B_4029.r().geti(i_8_8672); t80.seti(t81, t82); t82 }; t83.seti(t84, t85); t85 }; t86.seti(t87, t88); };
            i_9_8673 = self.f_pI_615_0(127, y_3_8703);;
            { let t95 = self.g_B_4029.get(); let t96 = (i_9_8673 + 1); let t97 = { let t92 = self.g_B_4029.get(); let t93 = (i_9_8673 + 2); let t94 = { let t89 = self.g_B_4029.get(); let t90 = (i_9_8673 + 3); let t91 = self.g_B_4029.r().geti(i_9_8673); t89.seti(t90, t91); t91 }; t92.seti(t93, t94); t94 }; t95.seti(t96, t97); };
            y_3_8703 = y_3_8703 + 1;
        }
        j_4_8688 = 1;;
        'l13: while (j_4_8688 < 4) {
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (-j_4_8688)) as f64), (self.f_pI_615_0((-3), 0) as f64), (self.f_pI_615_0(131, 0) as f64));
            self.g_B_4029.r().copy_within((self.f_pI_615_0((-3), (63 + j_4_8688)) as f64), (self.f_pI_615_0((-3), 63) as f64), (self.f_pI_615_0(131, 63) as f64));
            j_4_8688 = j_4_8688 + 1;
        }
        ss_5954 = self.f_n3_629(&(if self.g_def_5882.pal_.get().some() { Arr::<f64>::of(vec![0.8, 0.3, 0.7]) } else { Arr::<f64>::of(vec![0.8, 0.95, 1.1]) }), w3_5921);
        ez_5955 = 0.0;
        rk_5958 = 1.0;
        if (self.g_def_5882.pal_.get().some() && (w3_5921[0] < 0.999)) {
            i_10_8674 = 0;;
            'l14: while (i_10_8674 < 12) {
                ez_5955 = (ez_5955 + (S_5912.W_.r().get(i_10_8674) * ((self.g_EDGE_4114.r().at(i_10_8674)[0] * w3_5921[1]) + (self.g_EDGE_4114.r().at(i_10_8674)[1] * w3_5921[2]))));;
                i_10_8674 = i_10_8674 + 1;
            }
            rk_5958 = w3_5921[0];;
        }
        tr_5959 = { let t98 = self.g_def_5882.sh_.get(); if t98.some() { t98 } else { [1.0, 1.0, 1.0] } };
        s0_5960 = (tr_5959[0] * ss_5954);
        s1_5961 = (tr_5959[1] * ss_5954);
        s2_5962 = (tr_5959[2] * ss_5954);
        sa_5963 = k_5910.sa_.get();
        Z_5964 = self.g_B_4029.get();
        y_4_8704 = 0;; o_2_8663 = 0;;
        'l15: while (y_4_8704 < 64) {
            x_5_8699 = 0;; i_11_8675 = self.f_pI_615_0(0, y_4_8704);;
            'l16: while (x_5_8699 < 128) {
                m_5965 = Z_5964.geti(i_11_8675);;
                d_5966 = l_g_D_5886.get(m_5965);;
                p_3_8693 = (((m_5965 * 32) + l_g_GM_5898.geti(((y_4_8704 * 128) + x_5_8699))) * 3);;
                r_5968 = l_g_LUT_5891.get(p_3_8693);;
                g_5969 = l_g_LUT_5891.get((p_3_8693 + 1));;
                b_5970 = l_g_LUT_5891.get((p_3_8693 + 2));;
                if !(l_g_EM_5894.geti(m_5965) != 0) {
                    u1_5971 = l_g_DN_5887.get(Z_5964.geti((i_11_8675 - 136)));;
                    l1_5972 = l_g_DN_5887.get(Z_5964.geti((i_11_8675 - 1)));;
                    if !(l_g_NS_5895.geti(m_5965) != 0) {
                        s_5967 = 0.0;;
                        if (u1_5971 > d_5966) {
                            s_5967 = 0.3;;
                        } else {
                            if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 + 136))) > d_5966) {
                                s_5967 = 0.26;;
                            } else {
                                if (l1_5972 > d_5966) {
                                    s_5967 = 0.26;;
                                } else {
                                    if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 + 1))) > d_5966) {
                                        s_5967 = 0.16;;
                                    } else {
                                        if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - (2 * 136)))) > d_5966) {
                                            s_5967 = 0.19;;
                                        } else {
                                            if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 + (2 * 136)))) > d_5966) {
                                                s_5967 = 0.16;;
                                            } else {
                                                if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - 2))) > d_5966) {
                                                    s_5967 = 0.15;;
                                                } else {
                                                    if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - (3 * 136)))) > d_5966) {
                                                        s_5967 = 0.09;;
                                                    } else {
                                                        if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 + (3 * 136)))) > d_5966) {
                                                            s_5967 = 0.08;;
                                                        } else {
                                                            if (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - 3))) > d_5966) {
                                                                s_5967 = 0.06;;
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
                        if tr(s_5967) {
                            r_5968 = (r_5968 * (1.0 - (s_5967 * s0_5960)));;
                            g_5969 = (g_5969 * (1.0 - (s_5967 * s1_5961)));;
                            b_5970 = (b_5970 * (1.0 - (s_5967 * s2_5962)));;
                        }
                    }
                    if ((((ez_5955 > 0.02) && !(l_g_NS_5895.geti(m_5965) != 0)) && (d_5966 > 0.85)) && (l_g_RIM_5892.get((m_5965 * 3)) >= 0.0)) {
                        s_3_8713 = (d_5966 - 0.4);;
                        if ((u1_5971 < s_3_8713) || ((if ((x_5_8699 as f64) < gx_5951) { l_g_DN_5887.get(Z_5964.geti((i_11_8675 + 1))) } else { l1_5972 }) < s_3_8713)) {
                            eg_5956 = ((ez_5955 * (0.16 + (((1 * l_g_GM_5898.geti(((y_4_8704 * 128) + x_5_8699))) as f64) / ((32 - 1) as f64)))) * (if (u1_5971 < s_3_8713) { 1.0 } else { 0.8 }));;
                            if (eg_5956 > 0.9) {
                                eg_5956 = 0.9;;
                            }
                            r_5968 = (r_5968 + ((gc_5925.get(0) - r_5968) * eg_5956));;
                            g_5969 = (g_5969 + ((gc_5925.get(1) - g_5969) * eg_5956));;
                            b_5970 = (b_5970 + ((gc_5925.get(2) - b_5970) * eg_5956));;
                        }
                    }
                    s_4_8714 = (m_5965 * 3);;
                    if (l_g_RIM_5892.get(s_4_8714) >= 0.0) {
                        if (u1_5971 < d_5966) {
                            if (((sa_5963 > 0.05) && !(l_g_NS_5895.geti(m_5965) != 0)) && !(l_g_NC_5896.geti(m_5965) != 0)) {
                                r_5968 = (r_5968 + ((l_g_SNO_5893.get(s_4_8714) - r_5968) * sa_5963));;
                                g_5969 = (g_5969 + ((l_g_SNO_5893.get((s_4_8714 + 1)) - g_5969) * sa_5963));;
                                b_5970 = (b_5970 + ((l_g_SNO_5893.get((s_4_8714 + 2)) - b_5970) * sa_5963));;
                            } else {
                                r_5968 = (r_5968 + ((rk_5958 * l_g_RIM_5892.get(s_4_8714)) * (1.0 - (r_5968 / 255.0))));;
                                g_5969 = (g_5969 + ((rk_5958 * l_g_RIM_5892.get((s_4_8714 + 1))) * (1.0 - (g_5969 / 255.0))));;
                                b_5970 = (b_5970 + ((rk_5958 * l_g_RIM_5892.get((s_4_8714 + 2))) * (1.0 - (b_5970 / 255.0))));;
                            }
                        } else {
                            if (l1_5972 < d_5966) {
                                s0b_5957 = (0.5 * rk_5958);;
                                r_5968 = (r_5968 + ((l_g_RIM_5892.get(s_4_8714) * s0b_5957) * (1.0 - (r_5968 / 255.0))));;
                                g_5969 = (g_5969 + ((l_g_RIM_5892.get((s_4_8714 + 1)) * s0b_5957) * (1.0 - (g_5969 / 255.0))));;
                                b_5970 = (b_5970 + ((l_g_RIM_5892.get((s_4_8714 + 2)) * s0b_5957) * (1.0 - (b_5970 / 255.0))));;
                            } else {
                                if ((((sa_5963 > 0.4) && !(l_g_NS_5895.geti(m_5965) != 0)) && !(l_g_NC_5896.geti(m_5965) != 0)) && (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - (2 * 136)))) < d_5966)) {
                                    p_4_8694 = ((sa_5963 - 0.4) * 1.1);;
                                    r_5968 = (r_5968 + ((l_g_SNO_5893.get(s_4_8714) - r_5968) * p_4_8694));;
                                    g_5969 = (g_5969 + ((l_g_SNO_5893.get((s_4_8714 + 1)) - g_5969) * p_4_8694));;
                                    b_5970 = (b_5970 + ((l_g_SNO_5893.get((s_4_8714 + 2)) - b_5970) * p_4_8694));;
                                } else {
                                    if (((((sa_5963 > 0.7) && !(l_g_NS_5895.geti(m_5965) != 0)) && !(l_g_NC_5896.geti(m_5965) != 0)) && (d_5966 > 3.0)) && (l_g_DN_5887.get(Z_5964.geti((i_11_8675 - (3 * 136)))) < d_5966)) {
                                        p_5_8695 = 0.5;;
                                        r_5968 = (r_5968 + ((l_g_SNO_5893.get(s_4_8714) - r_5968) * p_5_8695));;
                                        g_5969 = (g_5969 + ((l_g_SNO_5893.get((s_4_8714 + 1)) - g_5969) * p_5_8695));;
                                        b_5970 = (b_5970 + ((l_g_SNO_5893.get((s_4_8714 + 2)) - b_5970) * p_5_8695));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_fb_5.set(o_2_8663, r_5968);;
                l_g_fb_5.set((o_2_8663 + 1), g_5969);;
                l_g_fb_5.set((o_2_8663 + 2), b_5970);;
                x_5_8699 = x_5_8699 + 1; i_11_8675 = i_11_8675 + 1; o_2_8663 = (o_2_8663 + 3);;
            }
            y_4_8704 = y_4_8704 + 1;
        }
        if (!self.g_def_5882.noBank_.get() && (S_5912.bo_.get() > 0.05)) {
            self.f_warm_652((S_5912.bp_.get()[0] + 3.0), (S_5912.bp_.get()[1] + 17.0), 26, (0.24 * S_5912.bo_.get()), &Arr::of(vec![200.0, 192.0, 255.0]));
        }
        if self.g_def_5882.post_.get().some() {
            self.f_anon_1076(&k_5910, &S_5912, &self.g_M_5885);
        }
        if !self.g_def_5882.ownWx_.get() {
            self.f_splashes_647(&k_5910, &S_5912, &self.g_M_5885, &self.g_def_5882);
            self.f_rainStrips_645(&k_5910, &S_5912, wn_5920, 5.76);
            self.f_flakes_646(&k_5910, &S_5912, 5.76);
        }
    }

    fn f___frame_1140(&self, op_6486: f64, t_6487: f64, dt_6488: f64, tod_6489: Sym, wx_6490: Sym, wind_6491: f64, page_6492: Sym, haze_6493: f64, lights_6494: bool, k_6495: f64, tt_6496: f64, p_6497: f64) {
        let mut o_6498: R<S0> = <R<S0>>::u();
        let mut a_6499: R<S1> = <R<S1>>::u();
        let mut q_6500: R<S2> = <R<S2>>::u();
        let mut q_2_8984: R<S2> = <R<S2>>::u();
        let mut q_4_8986: R<S2> = <R<S2>>::u();
        let mut a_2_8987: R<S1> = <R<S1>>::u();
        let mut a_3_8988: R<S1> = <R<S1>>::u();
        let mut a_4_8989: R<S1> = <R<S1>>::u();
        if (op_6486 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), pc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6498 = R::new(S0 { tod_: Cell::new(tod_6489), wx_: Cell::new(wx_6490), wind_: Cell::new(wind_6491), haze_: Cell::new(haze_6493), lights_: Cell::new(lights_6494), future_: Cell::new(wx_6490), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6492) });
        self.g___c_308.t_.set(t_6487);;
        self.g___c_308.dt_.set(dt_6488);;
        if (op_6486 == 1.0) {
            q_6500 = self.f_evCtx_154(&o_6498, &self.g___c_308);;
            a_6499 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6495)), t0_: Cell::new(t_6487), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6496), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6499.clone());;
            if (a_6499.d_.r().start_.get()).some() {
                self.call0((a_6499.d_.r().start_.get()), &a_6499.clone(), &q_6500.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6499.skip_.get());;
            self.g___dur_311.set(a_6499.dur_.get());;
            if a_6499.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6486 == 2.0) {
            a_2_8987 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_8987.clone().some() {
                a_2_8987.tt_.set(tt_6496);;
                a_2_8987.p_.set(p_6497);;
                if (a_2_8987.d_.r().draw_.get()).some() {
                    q_2_8984 = self.f_evCtx_154(&o_6498, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call1((a_2_8987.d_.r().draw_.get()), &a_2_8987.clone(), &q_2_8984.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6486 == 3.0) {
            a_3_8988 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_8988.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_8988.d_.r().end_.get()).some() {
                    q_4_8986 = self.f_evCtx_154(&o_6498, &self.g___c_308);;
                    self.call2((a_3_8988.d_.r().end_.get()), &a_3_8988.clone(), &q_4_8986.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_8989 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_8989.clone().some() {
            a_4_8989.tt_.set(tt_6496);;
            a_4_8989.p_.set(p_6497);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_frame_1054(&self.g___c_308, &o_6498);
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
        let mut x_2_6926: i64 = 0;
        let mut y_2_6927: i64 = 0;
        x_2_6926 = x_1316;;
        y_2_6927 = y_1317;;
        if ((((x_2_6926 < 0) || (y_2_6927 < 0)) || (x_2_6926 >= 128)) || (y_2_6927 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_6927 * 128) + x_2_6926)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_6926, y_2_6927, &col_1318, a_1319);
    }

    fn f_pd_626(&self, x_4208: f64, y_4209: f64, d_4210: f64, col_4211: &Arr<f64>, a_4212: f64) {
        let mut x_2_7880: i64 = 0;
        let mut y_2_7881: i64 = 0;
        x_2_7880 = i64f(m::floor(x_4208));;
        y_2_7881 = i64f(m::floor(y_4209));;
        if (((((x_2_7880 >= 0) && (y_2_7881 >= 0)) && (x_2_7880 < 128)) && (y_2_7881 < 64)) && (self.g_DD_4030.r().get(self.g_B_4029.r().geti(self.f_pI_615_0(x_2_7880, y_2_7881))) < d_4210)) {
            self.f_ep_141(x_2_7880, y_2_7881, &col_4211, a_4212);
        }
    }

    fn f_anon_1078(&self, e_6009: &R<S1>) {
        let mut p_6010: f64 = f64::NAN;
        let mut a_6011: f64 = f64::NAN;
        let mut i_6012: i64 = 0;
        p_6010 = e_6009.p_.get();
        a_6011 = self.f_env_151(p_6010, 0.2, 0.6);
        i_6012 = 0;;
        'l1: while (i_6012 < 16) {
            self.f_pd_626(((92.0 - (p_6010 * 46.0)) + (i_6012 as f64)), ((8.0 + (p_6010 * 20.0)) - ((i_6012 as f64) * 0.44)), 0.9, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6011 * (1.0 - ((i_6012 as f64) / 16.0))));
            i_6012 = i_6012 + 1;
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {
            1078 => { self.f_anon_1078(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_1057(&self, x_5987: f64) -> f64 {
        return (if (x_5987 < 40.0) { (46.4 - (0.7 * m::sin((x_5987 * 0.3)))) } else { ((46.0 - (4.4 * self.f_smooth01_150(x_5987, 38.0, 50.0))) + (2.0 * self.f_smooth01_150(x_5987, 60.0, 100.0))) });
    }

    fn f_anon_1059(&self, x_5989: f64) -> f64 {
        return (((54.6 - (1.4 * m::sin(((x_5989 * 0.13) + 1.1)))) + (if (x_5989 < 14.0) { ((-(14.0 - x_5989)) * 0.32) } else { 0.0 })) - (3.0 * self.f_smooth01_150(x_5989, 60.0, 84.0)));
    }

    fn f_gs_624_1(&self, x_4200: f64, c_4201: i64, w_4202: i64) -> f64 {
        return m::exp((-(m::sq(((x_4200 - (c_4201 as f64)) / (w_4202 as f64))))));
    }

    fn f_anon_1061(&self, x_5991: f64) -> f64 {
        return (((64.0 - (4.0 * self.f_gs_624_1(x_5991, 128, 30))) + ((if (x_5991 < 30.0) { 9 } else { 0 }) as f64)) - (1.6 * self.f_gs_624_1(x_5991, 60, 22)));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            1057 => self.f_anon_1057(a0_),
            1059 => self.f_anon_1059(a0_),
            1044 => self.f_gy_1044(a0_),
            1061 => self.f_anon_1061(a0_),
            _ => undef_fn(f_),
        }
    }
}
